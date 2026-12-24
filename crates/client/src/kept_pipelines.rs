//! The pipelines the graphics driver compiled, kept on disk under the game folder
//! (`cache/pipelines/`) from one launch to the next. The terrain's take the driver about 2 s
//! each: the first world entered waited for them under the loading card. The drivers keep a
//! cache of their own, but one for all the programs of the computer: NVIDIA's holds 1 GB, and
//! kept nothing more of the game once full.
//!
//! Vulkan alone has such a cache (`wgpu::Features::PIPELINE_CACHE`): elsewhere nothing is kept.

use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::renderer::{RenderAdapterInfo, RenderDevice};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::tasks::IoTaskPool;

/// Where the pipelines are kept, in the game folder.
const FOLDER: &str = "cache/pipelines";

/// Past this size the file is started again: the driver takes nothing out of it, and each
/// version of a shader adds its own.
const MAX_BYTES: u64 = 128 * 1024 * 1024;

/// How many frames in a row with no pipeline being made before those made since the last time
/// are written.
const QUIET_FRAMES: u32 = 120;

/// The file of the pipelines of this computer's graphics card.
#[derive(Resource)]
struct KeptPipelines {
    folder: PathBuf,
    file: Option<PathBuf>,
    /// How many pipelines had been made when the file was last written.
    written: usize,
    quiet: u32,
}

/// Keeps the pipelines in the game folder `game_folder`.
pub fn keep_pipelines(app: &mut App, game_folder: &Path) {
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app
        .insert_resource(KeptPipelines {
            folder: game_folder.join(FOLDER),
            file: None,
            written: 0,
            quiet: 0,
        })
        .add_systems(RenderStartup, read_pipelines)
        .add_systems(Render, write_pipelines.in_set(RenderSystems::Cleanup));
}

/// Gives the driver the pipelines kept, before the first is made.
fn read_pipelines(
    device: Res<RenderDevice>,
    adapter: Res<RenderAdapterInfo>,
    mut kept: ResMut<KeptPipelines>,
    mut cache: ResMut<PipelineCache>,
) {
    let key = wgpu::util::pipeline_cache_key(&adapter);
    let (true, Some(key)) = (
        device.features().contains(wgpu::Features::PIPELINE_CACHE),
        key,
    ) else {
        return;
    };
    let file = kept.folder.join(key);
    let data = read(&file);
    info!(
        "{} KiB of pipelines kept from the last launch",
        data.as_ref().map_or(0, Vec::len) / 1024
    );
    // SAFETY: the data was given by `get_data`: `read` checks that it is whole and unchanged. wgpu
    // and the driver check that they come from the same card and the same driver.
    let driver_cache = unsafe {
        device
            .wgpu_device()
            .create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
                label: Some("kept pipelines"),
                data: data.as_deref(),
                fallback: true,
            })
    };
    cache.set_driver_cache(driver_cache);
    kept.file = Some(file);
}

/// Writes the pipelines, on another thread, once those made since the last time are all made.
fn write_pipelines(cache: Res<PipelineCache>, mut kept: ResMut<KeptPipelines>) {
    let made = cache.pipelines().count();
    if made == kept.written {
        return;
    }
    if cache.waiting_pipelines().next().is_some() {
        kept.quiet = 0;
        return;
    }
    kept.quiet += 1;
    if kept.quiet < QUIET_FRAMES {
        return;
    }
    kept.quiet = 0;
    kept.written = made;
    let (Some(file), Some(driver_cache)) = (kept.file.clone(), cache.driver_cache().cloned())
    else {
        return;
    };
    IoTaskPool::get()
        .spawn(async move {
            let Some(data) = driver_cache.get_data() else {
                return;
            };
            if let Err(err) = write(&file, &data) {
                warn!("The pipelines cannot be kept in {}: {err}", file.display());
            }
        })
        .detach();
}

fn hash_of(data: &[u8]) -> [u8; 8] {
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    hasher.finish().to_le_bytes()
}

/// The data kept in `file`, unless it is missing, too large, or not what was written.
fn read(file: &Path) -> Option<Vec<u8>> {
    if fs::metadata(file).ok()?.len() > MAX_BYTES {
        return None;
    }
    let mut data = fs::read(file).ok()?;
    let hash = data.split_off(data.len().checked_sub(8)?);
    (hash == hash_of(&data)).then_some(data)
}

/// Writes `data` and its hash in `file`, whole or not at all.
fn write(file: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let being_written = file.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&being_written, [data, &hash_of(data)].concat())?;
    fs::rename(&being_written, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The driver trusts the data it is given: a file cut short or changed is not given to it.
    #[test]
    fn pipelines_damaged_on_disk_are_not_given_to_the_driver() {
        let folder = std::env::temp_dir().join(format!("kept-pipelines-{}", std::process::id()));
        let file = folder.join("card");
        assert_eq!(read(&file), None);
        write(&file, b"compiled").unwrap();
        assert_eq!(read(&file).as_deref(), Some(&b"compiled"[..]));

        let whole = fs::read(&file).unwrap();
        for len in 0..whole.len() {
            fs::write(&file, &whole[..len]).unwrap();
            assert_eq!(read(&file), None, "cut at {len} bytes");
        }
        let mut changed = whole;
        changed[2] ^= 1;
        fs::write(&file, changed).unwrap();
        assert_eq!(read(&file), None);
        fs::remove_dir_all(folder).unwrap();
    }
}
