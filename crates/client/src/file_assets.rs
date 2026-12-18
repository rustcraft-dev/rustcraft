//! Direct filesystem [`AssetReader`] for native platforms.
//!
//! Bevy's multi-threaded `FileAssetReader` reads every file through `async_fs::File`, which wraps
//! `blocking::Unblock::new` and allocates an 8 MiB (`8 * 1024 * 1024` bytes) `piper` ring buffer
//! per open file on its first read. On Unix Bevy caps concurrent open files with
//! `OPEN_FILE_LIMITER` (512 on Linux/Android, 128 on macOS/iOS), which still reserves gigabytes of
//! virtual address space hidden only by OS overcommit. On Windows `OPEN_FILE_LIMITER` is omitted
//! completely, and Windows commits heap allocations up front: when `setup_materials` and
//! `load_sound_library` queue ~1,700 asset loads at launch, hundreds of 8 MiB pipes are allocated
//! at once (10+ GiB of commit charge), aborting with `memory allocation of 8388608 bytes failed`.
//!
//! Reading with `std::fs` directly on Bevy's dedicated `IoTaskPool` (1–4 threads) allocates only
//! the file's actual size (typically ~1 KiB for a block texture), spawns no `blocking` thread
//! pool, and bounds concurrent open files to the IO pool's threads. On Android it also replaces
//! `AndroidAssetReader`, since `crates/android` unpacks `data/` onto the filesystem.

use std::path::{Path, PathBuf};

use bevy::app::App;
use bevy::asset::io::{
    file::FileAssetReader, AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId,
    PathStream, Reader, VecReader,
};
use bevy::asset::AssetApp;
use bevy::tasks::futures_lite::stream;

/// Reads assets directly from the local filesystem with `std::fs`, allocating only each file's
/// size rather than `blocking::Unblock`'s 8 MiB pipe buffer.
pub struct DirectFileAssetReader {
    root_path: PathBuf,
}

impl DirectFileAssetReader {
    /// Creates a reader rooted at `path`, resolved relative to Bevy's asset base path (the same
    /// base as `FileAssetReader::new`).
    pub fn new(path: impl AsRef<Path>) -> Self {
        let root_path = FileAssetReader::get_base_path().join(path.as_ref());
        Self { root_path }
    }

    /// Creates a reader rooted at the exact folder `root_path`.
    #[cfg(test)]
    pub fn at_root(root_path: PathBuf) -> Self {
        Self { root_path }
    }
}

impl AssetReader for DirectFileAssetReader {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let full_path = self.root_path.join(path);
        std::fs::read(&full_path)
            .map(VecReader::new)
            .map_err(|err| io_error(err, full_path))
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let full_path = self.root_path.join(meta_path(path));
        std::fs::read(&full_path)
            .map(VecReader::new)
            .map_err(|err| io_error(err, full_path))
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        let full_path = self.root_path.join(path);
        let entries = std::fs::read_dir(&full_path).map_err(|err| io_error(err, full_path))?;
        let paths: Vec<PathBuf> = entries
            .filter_map(|entry| {
                let entry_path = entry.ok()?.path();
                // Sidecar `.meta` files are not assets themselves.
                if entry_path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("meta"))
                {
                    return None;
                }
                // Hidden dotfiles are omitted from directory listings, as in Bevy's file reader.
                if entry_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with('.'))
                {
                    return None;
                }
                Some(
                    entry_path
                        .strip_prefix(&self.root_path)
                        .unwrap_or(&entry_path)
                        .to_path_buf(),
                )
            })
            .collect();
        Ok(Box::new(stream::iter(paths)))
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        let full_path = self.root_path.join(path);
        let metadata = std::fs::metadata(&full_path)
            .map_err(|_| AssetReaderError::NotFound(path.to_path_buf()))?;
        Ok(metadata.file_type().is_dir())
    }
}

/// Registers [`DirectFileAssetReader`] as Bevy's default asset source while keeping the platform's
/// default writer and file watcher (for `dev` hot-reloading). Must be called before `AssetPlugin`
/// is added.
pub fn register_default_source(app: &mut App, path: impl Into<String>) {
    let path = path.into();
    let root = path.clone();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::platform_default(&path, None)
            .with_reader(move || Box::new(DirectFileAssetReader::new(&root))),
    );
}

/// The `.meta` sidecar path for `path`, matching Bevy's `get_meta_path`: `foo` -> `foo.meta`,
/// `foo.png` -> `foo.png.meta`.
fn meta_path(path: &Path) -> PathBuf {
    let mut meta = path.to_path_buf();
    let mut extension = path.extension().unwrap_or_default().to_os_string();
    if !extension.is_empty() {
        extension.push(".");
    }
    extension.push("meta");
    meta.set_extension(extension);
    meta
}

fn io_error(err: std::io::Error, path: PathBuf) -> AssetReaderError {
    if err.kind() == std::io::ErrorKind::NotFound {
        AssetReaderError::NotFound(path)
    } else {
        err.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::io::Reader;
    use bevy::asset::{AssetPlugin, AssetServer, Assets, UnapprovedPathMode};
    use bevy::image::Image;
    use bevy::prelude::*;
    use bevy::tasks::futures_lite::{future::block_on, StreamExt};

    fn read_all(reader: &DirectFileAssetReader, path: &Path) -> Result<Vec<u8>, AssetReaderError> {
        block_on(async {
            let mut r = reader.read(path).await?;
            let mut bytes = Vec::new();
            r.read_to_end(&mut bytes).await.unwrap();
            Ok(bytes)
        })
    }

    fn read_all_meta(
        reader: &DirectFileAssetReader,
        path: &Path,
    ) -> Result<Vec<u8>, AssetReaderError> {
        block_on(async {
            let mut r = reader.read_meta(path).await?;
            let mut bytes = Vec::new();
            r.read_to_end(&mut bytes).await.unwrap();
            Ok(bytes)
        })
    }

    #[test]
    fn meta_sidecar_appends_meta_to_any_extension() {
        assert_eq!(meta_path(Path::new("stone")), Path::new("stone.meta"));
        assert_eq!(
            meta_path(Path::new("blocks/stone.png")),
            Path::new("blocks/stone.png.meta")
        );
    }

    #[test]
    fn reads_relative_and_absolute_files_sidecar_meta_and_directories() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();

        let sub = root.path().join("textures");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("stone.png"), b"stone-bytes").unwrap();
        std::fs::write(sub.join("stone.png.meta"), b"meta-bytes").unwrap();
        std::fs::write(sub.join(".hidden"), b"secret").unwrap();
        let external = outside.path().join("custom.png");
        std::fs::write(&external, b"external-bytes").unwrap();

        let reader = DirectFileAssetReader::at_root(root.path().to_path_buf());

        // Relative path under root
        assert_eq!(
            read_all(&reader, Path::new("textures/stone.png")).unwrap(),
            b"stone-bytes"
        );
        // Absolute path outside root (as `setup_materials` passes with `--assets-folder-path`)
        assert_eq!(read_all(&reader, &external).unwrap(), b"external-bytes");
        // Missing file maps to NotFound
        assert!(matches!(
            read_all(&reader, Path::new("textures/missing.png")),
            Err(AssetReaderError::NotFound(_))
        ));

        // Sidecar `.meta` present and absent
        assert_eq!(
            read_all_meta(&reader, Path::new("textures/stone.png")).unwrap(),
            b"meta-bytes"
        );
        assert!(matches!(
            read_all_meta(&reader, &external),
            Err(AssetReaderError::NotFound(_))
        ));

        // Directory checks and listing (excludes `.meta` and dotfiles)
        assert!(block_on(reader.is_directory(Path::new("textures"))).unwrap());
        assert!(!block_on(reader.is_directory(Path::new("textures/stone.png"))).unwrap());
        assert!(matches!(
            block_on(reader.is_directory(Path::new("textures/missing"))),
            Err(AssetReaderError::NotFound(_))
        ));
        let listed: Vec<PathBuf> = block_on(async {
            let mut stream = reader.read_directory(Path::new("textures")).await.unwrap();
            let mut out = Vec::new();
            while let Some(path) = stream.next().await {
                out.push(path);
            }
            out
        });
        assert_eq!(listed, vec![PathBuf::from("textures/stone.png")]);
    }

    #[test]
    fn default_source_loads_relative_and_absolute_images_through_direct_reader() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();

        let mut png = Vec::new();
        image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 0, 128, 255]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        std::fs::write(root.path().join("rel.png"), &png).unwrap();
        let abs_path = outside.path().join("abs.png");
        std::fs::write(&abs_path, &png).unwrap();

        let mut app = App::new();
        register_default_source(&mut app, root.path().to_string_lossy().into_owned());
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin {
                file_path: root.path().to_string_lossy().into_owned(),
                unapproved_path_mode: UnapprovedPathMode::Allow,
                watch_for_changes_override: Some(false),
                ..default()
            },
            bevy::image::ImagePlugin::default_nearest(),
        ))
        .register_asset_loader(bevy::image::ImageLoader::new(
            bevy::image::CompressedImageFormats::empty(),
        ));

        app.finish();
        app.cleanup();

        let server = app.world().resource::<AssetServer>();
        let rel: Handle<Image> = server.load("rel.png");
        let abs: Handle<Image> = server.load(abs_path.to_string_lossy().into_owned());

        for _ in 0..50_000 {
            app.update();
            let server = app.world().resource::<AssetServer>();
            let rel_state = server.get_load_state(&rel);
            let abs_state = server.get_load_state(&abs);
            if matches!(
                (&rel_state, &abs_state),
                (
                    Some(bevy::asset::LoadState::Loaded),
                    Some(bevy::asset::LoadState::Loaded)
                )
            ) {
                break;
            }
            if matches!(rel_state, Some(bevy::asset::LoadState::Failed(_)))
                || matches!(abs_state, Some(bevy::asset::LoadState::Failed(_)))
            {
                panic!("asset load failed: rel={rel_state:?}, abs={abs_state:?}");
            }
            std::thread::yield_now();
        }

        let server = app.world().resource::<AssetServer>();
        let rel_state = server.get_load_state(&rel);
        let abs_state = server.get_load_state(&abs);
        let images = app.world().resource::<Assets<Image>>();
        assert_eq!(
            images
                .get(&rel)
                .unwrap_or_else(|| panic!("relative image not loaded: {rel_state:?}"))
                .size(),
            UVec2::splat(2)
        );
        assert_eq!(
            images
                .get(&abs)
                .unwrap_or_else(|| panic!("absolute image not loaded: {abs_state:?}"))
                .size(),
            UVec2::splat(2)
        );
    }
}
