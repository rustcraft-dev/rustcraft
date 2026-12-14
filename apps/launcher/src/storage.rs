//! The parts of the launcher's folder the Settings show beside the versions: the cache, which
//! can be emptied, and the backups of worlds, listed world by world (measured with the rest in
//! `ui::disk`). Worlds are never touched here: they live in the game folders (`profiles/`, the
//! game's own folder) and in `backups/`, which only the player removes.

use std::{fs, io, path::Path};

use crate::{install, paths::Layout};

/// The copies of one world, kept before a newer version opened it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    pub installation: String,
    pub world: String,
    pub copies: usize,
    pub size: u64,
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// The copies of each world kept in `root` (`backups/<installation>/<world>/<copy>`).
pub fn backups(root: &Path) -> Vec<Backup> {
    names(root)
        .into_iter()
        .flat_map(|installation| {
            let folder = root.join(&installation);
            names(&folder).into_iter().map(move |world| {
                let path = folder.join(&world);
                Backup {
                    installation: installation.clone(),
                    copies: names(&path).len(),
                    size: install::size_of(&path),
                    world,
                }
            })
        })
        .collect()
}

/// What the cache and the unfinished downloads take.
pub fn cache_size(layout: &Layout) -> u64 {
    install::size_of(&layout.cache()) + install::size_of(&layout.downloads())
}

/// Empties the cache (the index and the notes, read again when needed) and, unless a download
/// is under way, the unfinished downloads. Nothing else of the launcher's folder.
pub fn clear_cache(layout: &Layout, downloads_too: bool) -> io::Result<()> {
    let mut folders = vec![layout.cache()];
    if downloads_too {
        folders.push(layout.downloads());
    }
    for folder in folders {
        if folder.exists() {
            fs::remove_dir_all(&folder)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A launcher's folder with two versions, a world in a profile, a backup and a cache.
    fn sample(dir: &Path) -> Layout {
        let layout = Layout::new(dir);
        for version in ["0.26.0", "0.27.0"] {
            let folder = layout.version(version);
            fs::create_dir_all(folder.join("bin")).unwrap();
            fs::write(folder.join("bin/rustcraft"), vec![0; 1000]).unwrap();
            fs::write(folder.join(".complete"), "00").unwrap();
        }
        let world = layout.profile("nightly").join("saves/Home");
        fs::create_dir_all(&world).unwrap();
        fs::write(world.join("level.ron"), "world").unwrap();
        let backup = layout.backups().join("nightly/Home/1797000000");
        fs::create_dir_all(&backup).unwrap();
        fs::write(backup.join("level.ron"), "world").unwrap();
        fs::create_dir_all(layout.cache()).unwrap();
        fs::write(layout.cache().join("index.json"), "{}").unwrap();
        fs::create_dir_all(layout.downloads()).unwrap();
        fs::write(layout.downloads().join("part"), vec![0; 50]).unwrap();
        layout
    }

    #[test]
    fn every_world_backup_and_the_cache_are_measured() {
        let dir = tempfile::tempdir().unwrap();
        let layout = sample(dir.path());
        assert!(cache_size(&layout) > 0);
        let found = backups(&layout.backups());
        let backup = &found[0];
        assert_eq!(
            (backup.installation.as_str(), backup.world.as_str()),
            ("nightly", "Home")
        );
        assert_eq!(backup.copies, 1);
        assert!(backup.size > 0);
        // No backups yet: nothing, not an error
        assert!(backups(&dir.path().join("missing")).is_empty());
    }

    #[test]
    fn removing_a_version_or_the_cache_never_touches_the_worlds() {
        let dir = tempfile::tempdir().unwrap();
        let layout = sample(dir.path());
        install::remove(&layout, "0.26.0").unwrap();
        assert_eq!(install::installed(&layout), ["0.27.0"]);
        clear_cache(&layout, false).unwrap();
        assert!(!layout.cache().exists());
        // A download under way keeps its part
        assert!(layout.downloads().join("part").exists());
        clear_cache(&layout, true).unwrap();
        assert!(!layout.downloads().exists());
        // The worlds and their backups are all there
        assert!(layout
            .profile("nightly")
            .join("saves/Home/level.ron")
            .is_file());
        assert!(layout
            .backups()
            .join("nightly/Home/1797000000/level.ron")
            .is_file());
        assert_eq!(backups(&layout.backups()).len(), 1);
    }
}
