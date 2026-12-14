//! What the launcher's files take on the disk: each version, each game folder and its worlds,
//! the backups. Measuring walks whole folders, so it runs on a thread and the window shows the
//! last result: asked again after a change (a download, a game that ended, versions removed)
//! and every few minutes.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use super::{App, Job};
use crate::{install, paths::Layout, storage, worlds};

/// How often the sizes are measured again without a change the launcher made.
const STALE: Duration = Duration::from_secs(300);

/// A game folder: its size, and its worlds.
#[derive(Clone, Debug, Default)]
pub struct Folder {
    pub size: u64,
    pub worlds: Vec<worlds::World>,
}

impl Folder {
    /// What its worlds take.
    pub fn worlds_size(&self) -> u64 {
        self.worlds.iter().map(|w| w.size).sum()
    }
}

/// The sizes measured.
#[derive(Clone, Debug, Default)]
pub struct Usage {
    pub versions: HashMap<String, u64>,
    pub folders: HashMap<PathBuf, Folder>,
    pub backups: u64,
    /// The backups world by world, for the Settings.
    pub backup_worlds: Vec<storage::Backup>,
    /// The cache and the unfinished downloads.
    pub cache: u64,
}

impl Usage {
    pub fn folder(&self, path: &Path) -> Option<&Folder> {
        self.folders.get(path)
    }

    pub fn versions_size(&self) -> u64 {
        self.versions.values().sum()
    }

    /// What the worlds of every game folder take, each folder once.
    pub fn worlds_size(&self) -> u64 {
        self.folders.values().map(Folder::worlds_size).sum()
    }
}

/// The measures, and the one under way.
#[derive(Default)]
pub struct Disk {
    pub usage: Option<Usage>,
    job: Option<Job<Usage>>,
    measured: Option<Instant>,
    /// A change came while a measure ran: measure again after it.
    again: bool,
}

impl Disk {
    /// Measures again at the next frame: something changed on the disk.
    pub fn changed(&mut self) {
        if self.job.is_some() {
            self.again = true;
        } else {
            self.measured = None;
        }
    }

    pub fn measuring(&self) -> bool {
        self.job.is_some()
    }
}

/// What is measured: the versions installed, the game folders of the installations, the backups
/// and the cache of `layout`.
fn measure(versions: Vec<(String, PathBuf)>, folders: Vec<PathBuf>, layout: &Layout) -> Usage {
    let backups = layout.backups();
    Usage {
        versions: versions
            .into_iter()
            .map(|(version, path)| (version, install::size_of(&path)))
            .collect(),
        folders: folders
            .into_iter()
            .map(|path| {
                let folder = Folder {
                    size: install::size_of(&path),
                    worlds: worlds::scan(&path),
                };
                (path, folder)
            })
            .collect(),
        backups: install::size_of(&backups),
        backup_worlds: storage::backups(&backups),
        cache: storage::cache_size(layout),
    }
}

/// To call each frame: takes a measure that ended, and starts one when due.
pub fn poll(app: &mut App, ctx: &egui::Context) {
    if let Some(usage) = app.disk.job.as_ref().and_then(Job::poll) {
        app.disk.usage = Some(usage);
        app.disk.job = None;
        app.disk.measured = Some(Instant::now());
        if std::mem::take(&mut app.disk.again) {
            app.disk.measured = None;
        }
    }
    let due = app.disk.measured.is_none_or(|at| at.elapsed() > STALE);
    if app.disk.job.is_some() || !due {
        return;
    }
    let versions = app
        .installed
        .iter()
        .map(|v| (v.clone(), app.layout.version(v)))
        .collect();
    let mut folders: Vec<PathBuf> = app
        .config
        .installations
        .iter()
        .map(|i| app.config.game_folder(&app.layout, i))
        .collect();
    folders.sort();
    folders.dedup();
    let layout = app.layout.clone();
    app.disk.job = Some(Job::spawn(ctx, move || measure(versions, folders, &layout)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_measure_counts_each_version_folder_and_world() {
        let dir = tempfile::tempdir().unwrap();
        let version = dir.path().join("versions/1");
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("bin"), [0u8; 300]).unwrap();
        let game = dir.path().join("game");
        let world = game.join("saves/Home");
        std::fs::create_dir_all(&world).unwrap();
        std::fs::write(world.join("world.ron"), "(format_version: 3)").unwrap();
        std::fs::write(world.join("region"), [0u8; 500]).unwrap();
        std::fs::write(game.join("settings.ron"), [0u8; 40]).unwrap();
        let usage = measure(
            vec![("1".into(), version)],
            vec![game.clone(), dir.path().join("missing")],
            &Layout::new(dir.path()),
        );
        assert!(usage.versions["1"] >= 300);
        let folder = usage.folder(&game).unwrap();
        assert_eq!(folder.worlds.len(), 1);
        assert_eq!(folder.worlds[0].format, Some(3));
        // The folder holds its worlds and more
        assert!(folder.size > folder.worlds_size());
        assert!(folder.worlds_size() >= 500);
        // A folder not made yet is empty, not an error
        assert_eq!(usage.folder(&dir.path().join("missing")).unwrap().size, 0);
        assert_eq!(usage.backups, 0);
        assert!(usage.backup_worlds.is_empty());
    }
}
