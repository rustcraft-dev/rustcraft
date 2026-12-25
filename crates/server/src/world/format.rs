//! What is written to a world's folder and how: the atomic write every file goes through, and
//! the types of `world.ron`. The files of the chunks are in `chunk_files`, those of the
//! players in `save`.

use bevy::log::{debug, error, warn};
use bevy::math::IVec3;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use shared::world::{Chunk, Container, MobId, ServerMob, WorldGenSettings, WorldSeed};
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

// What the client reads and writes of a world's folder too (its list of worlds), in `shared` so
// that the client does not depend on the server.
pub use shared::world::meta::{
    meta_text, write_atomically, write_meta, SavedWeather, WorldMeta, FORMAT_VERSION,
    TEMPORARY_SUFFIX, WORLD_FILE,
};

/// A whole world as it is loaded: the metadata and every chunk.
pub struct WorldData {
    pub map: HashMap<IVec3, Chunk>,
    /// The contents of the chests, by global position.
    pub containers: HashMap<IVec3, Container>,
    /// Its `format_version` is the one it was read in: that of the process for a new world.
    pub meta: WorldMeta,
}

impl From<&WorldData> for WorldMeta {
    fn from(world: &WorldData) -> Self {
        Self {
            format_version: FORMAT_VERSION,
            ..world.meta.clone()
        }
    }
}

/// The world of `meta`, without its chunks.
impl From<WorldMeta> for WorldData {
    fn from(meta: WorldMeta) -> Self {
        Self {
            map: HashMap::new(),
            containers: HashMap::new(),
            meta,
        }
    }
}

/// The `world.ron` of the single-file format that stored the chunks as sequences of cells.
#[derive(Serialize, Deserialize)]
pub(super) struct SingleFileWorld {
    pub map: HashMap<IVec3, Chunk>,
    pub mobs: HashMap<MobId, ServerMob>,
    pub seed: WorldSeed,
    pub name: String,
    pub time: u64,
}

impl From<SingleFileWorld> for WorldData {
    fn from(world: SingleFileWorld) -> Self {
        Self {
            map: world.map,
            ..WorldMeta {
                format_version: 0,
                generation: WorldGenSettings::single_file(),
                ..WorldMeta::new(world.name, world.seed, world.time, world.mobs)
            }
            .into()
        }
    }
}

/// Writes `world.ron` of the world stored in `world_dir` as a file to commit.
pub fn write_meta_pending(
    world_dir: &Path,
    meta: &WorldMeta,
) -> Result<PendingFile, Box<dyn std::error::Error>> {
    let serialized = meta_text(meta)?;
    Ok(write_pending(
        &world_dir.join(WORLD_FILE),
        serialized.as_bytes(),
    )?)
}

/// A file written to `<path>.tmp`, neither synced nor in place yet: `commit` makes a batch of
/// them durable, then puts each in place.
pub struct PendingFile {
    tmp: PathBuf,
    path: PathBuf,
}

impl PendingFile {
    /// The file it replaces once committed.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Writes `contents` to `<path>.tmp`, to be committed with others.
pub fn write_pending(path: &Path, contents: &[u8]) -> io::Result<PendingFile> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(TEMPORARY_SUFFIX);
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, contents)?;
    Ok(PendingFile {
        tmp,
        path: path.to_owned(),
    })
}

/// Whether a file could not be read because of what it holds, truncated or not decoded, rather
/// than of the disk, which may give it at the next try.
fn is_damage(err: &io::Error) -> bool {
    matches!(
        err.kind(),
        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
    )
}

/// Copies the damaged file at `path` beside it, before a save writes over it: to
/// `<name>.corrupt`, or `.corrupt2` and on when another damaged file is kept there already.
pub(super) fn keep_damaged(path: &Path) -> io::Result<()> {
    // the chunks of a region are read by several threads
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let damaged = std::fs::read(path)?;
    let mut nb = 1;
    loop {
        let mut copy = path.as_os_str().to_owned();
        copy.push(".corrupt");
        if nb > 1 {
            copy.push(nb.to_string());
        }
        let copy = PathBuf::from(copy);
        match std::fs::read(&copy) {
            Ok(kept) if kept == damaged => return Ok(()),
            Ok(_) => nb += 1,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                write_atomically(&copy, &damaged)?;
                error!(
                    "{} is damaged: it is kept as {}",
                    path.display(),
                    copy.display()
                );
                return Ok(());
            }
            Err(err) => return Err(err),
        }
    }
}

/// What was `read` of the file at `path`, `None` without the file. A damaged one is kept aside
/// (`keep_damaged`) and holds nothing, `lost` saying what that means. Any other error is
/// returned, as one of a damaged file that cannot be kept: what the file holds must not be
/// taken for gone, or the next save would write over it.
pub fn or_keep_damaged<T>(path: &Path, read: io::Result<T>, lost: &str) -> io::Result<Option<T>> {
    match read {
        Ok(value) => Ok(Some(value)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) if is_damage(&err) => {
            keep_damaged(path)?;
            warn!(
                "Skipping the damaged file {}, {lost}: {err}",
                path.display()
            );
            Ok(None)
        }
        Err(err) => Err(err),
    }
}

/// What the RON file at `path` holds, the default without the file. One that cannot be read is set
/// aside as `<name>.ron.corrupt`: the next change would write over it.
pub fn read_ron_or_set_aside<T: DeserializeOwned + Default>(path: &Path) -> T {
    let read = match std::fs::read_to_string(path) {
        Ok(text) => ron::de::from_str(&text).map_err(|err| err.to_string()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => return T::default(),
        Err(err) => Err(err.to_string()),
    };
    read.unwrap_or_else(|err| {
        error!("Could not read {}: {err}", path.display());
        let _ = std::fs::rename(path, path.with_extension("ron.corrupt"));
        T::default()
    })
}

/// Up to this many files, `commit` syncs each of them rather than the file system, which also
/// waits for whatever other programs wrote to it: tens of milliseconds for the two files of a
/// save without changed chunks.
const SYNCED_ONE_BY_ONE: usize = 16;

/// How many threads sync the files one by one: the syncs of a file system wait on each other
/// less than on the disk.
const SYNC_THREADS: usize = 8;

/// Syncs the files of `pending`, all on the file system of `dir`, then renames each over the
/// file it replaces, in order: as with `write_atomically`, a crash leaves either the old file or
/// the new one, never a truncated one. On Linux a large batch takes one sync of the file system,
/// where syncing each file costs milliseconds. The result of each file, in order.
pub fn commit(dir: &Path, pending: Vec<PendingFile>) -> Vec<io::Result<()>> {
    let all_synced = pending.len() > SYNCED_ONE_BY_ONE
        && sync_file_system(dir)
            .inspect_err(|err| debug!("Syncing the files one by one: {err}"))
            .is_ok();
    let synced: Vec<io::Result<()>> = if all_synced {
        pending.iter().map(|_| Ok(())).collect()
    } else {
        sync_each(&pending)
    };
    pending
        .into_iter()
        .zip(synced)
        .map(|(file, synced)| {
            synced?;
            std::fs::rename(&file.tmp, &file.path)
        })
        .collect()
}

/// Syncs each file of `pending` on `SYNC_THREADS` threads. The result of each file, in order.
fn sync_each(pending: &[PendingFile]) -> Vec<io::Result<()>> {
    let sync = |file: &PendingFile| OpenOptions::new().write(true).open(&file.tmp)?.sync_all();
    let per_thread = pending.len().div_ceil(SYNC_THREADS).max(1);
    std::thread::scope(|scope| {
        let threads: Vec<_> = pending
            .chunks(per_thread)
            .map(|part| scope.spawn(move || part.iter().map(sync).collect::<Vec<_>>()))
            .collect();
        threads
            .into_iter()
            .flat_map(|thread| thread.join().expect("syncing a file panicked"))
            .collect()
    })
}

/// Writes to disk everything written to the file system of `dir`.
#[cfg(target_os = "linux")]
fn sync_file_system(dir: &Path) -> io::Result<()> {
    rustix::fs::syncfs(std::fs::File::open(dir)?)?;
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn sync_file_system(_: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::players::game_mode::GameMode;
    use shared::world::hostiles::Difficulty;
    use shared::world::power::PowerLine;
    use shared::world::WeatherKind;

    #[test]
    fn write_atomically_creates_then_replaces_the_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("data.ron");

        write_atomically(&path, b"first").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"first");

        write_atomically(&path, b"second, longer").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"second, longer");
        assert!(!tmp.path().join("data.ron.tmp").exists());
    }

    /// The bug caught: a file that is no text taken for absent, and written over by the next
    /// change.
    #[test]
    fn a_file_beside_the_world_that_is_no_text_is_set_aside() {
        type Load = fn(&Path);
        let loaders: [(&str, Load); 3] = [
            ("places", |dir| drop(super::super::home::Places::load(dir))),
            ("stations", |dir| {
                drop(super::super::stations::Stations::load(dir))
            }),
            ("disasters", |dir| {
                drop(super::super::disasters::record::load(dir))
            }),
        ];
        for (name, load) in loaders {
            let tmp = tempfile::tempdir().unwrap();
            let path = tmp.path().join(name).with_extension("ron");
            std::fs::write(&path, b"(\xff").unwrap();
            load(tmp.path());
            assert!(!path.exists(), "{name}");
            let aside = std::fs::read(path.with_extension("ron.corrupt")).unwrap();
            assert_eq!(aside, b"(\xff", "{name}");
        }
    }

    #[test]
    fn pending_files_replace_theirs_only_once_committed() {
        let tmp = tempfile::tempdir().unwrap();
        let (first, second) = (tmp.path().join("a.bin"), tmp.path().join("b.bin"));
        write_atomically(&first, b"old").unwrap();

        let pending = vec![
            write_pending(&first, b"new").unwrap(),
            write_pending(&second, b"added").unwrap(),
        ];
        assert_eq!(std::fs::read(&first).unwrap(), b"old");
        assert!(!second.exists());

        assert!(commit(tmp.path(), pending).iter().all(Result::is_ok));
        assert_eq!(std::fs::read(&first).unwrap(), b"new");
        assert_eq!(std::fs::read(&second).unwrap(), b"added");
        let names: Vec<_> = std::fs::read_dir(tmp.path()).unwrap().collect();
        assert_eq!(names.len(), 2, "a temporary file is left: {names:?}");
    }

    #[test]
    fn a_batch_too_large_to_sync_file_by_file_is_committed_whole() {
        let tmp = tempfile::tempdir().unwrap();
        let paths: Vec<_> = (0..=SYNCED_ONE_BY_ONE)
            .map(|i| tmp.path().join(format!("{i}.bin")))
            .collect();
        let pending = paths
            .iter()
            .map(|path| write_pending(path, b"x").unwrap())
            .collect();

        assert!(commit(tmp.path(), pending).iter().all(Result::is_ok));
        assert!(paths
            .iter()
            .all(|path| std::fs::read(path).unwrap() == b"x"));
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), paths.len());
    }

    #[test]
    fn failed_write_leaves_the_previous_file_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("data.ron");
        write_atomically(&path, b"precious").unwrap();

        // A directory squatting on the temporary name makes the new write fail early.
        std::fs::create_dir(tmp.path().join("data.ron.tmp")).unwrap();
        assert!(write_atomically(&path, b"lost").is_err());

        assert_eq!(std::fs::read(&path).unwrap(), b"precious");
    }

    #[test]
    fn the_dropped_items_are_saved_and_read_back_and_default_to_none() {
        use shared::world::{stack, DroppedItem, ItemId};
        let dirt = stack(ItemId::Dirt, 3);
        let item = DroppedItem::new(
            dirt,
            bevy::math::Vec3::new(1.0, 64.5, 2.0),
            Default::default(),
        );
        let meta = WorldMeta {
            dropped_items: vec![item.clone()],
            ..WorldMeta::new("w".into(), WorldSeed(1), 0, HashMap::new())
        };
        let read: WorldMeta = ron::de::from_str(&ron::ser::to_string(&meta).unwrap()).unwrap();
        assert_eq!(read.dropped_items, vec![item]);

        let before: WorldMeta =
            ron::de::from_str(r#"(format_version: 2, name: "w", seed: (1), time: 0, mobs: {})"#)
                .unwrap();
        assert!(before.dropped_items.is_empty());
    }

    /// The overhead lines are saved and read back; a world saved before them, or without any,
    /// has none, and one without any is written as before them.
    #[test]
    fn the_power_lines_are_saved_and_read_back_and_default_to_none() {
        use bevy::math::IVec3;
        let line = PowerLine::new(IVec3::new(3, 70, -2), IVec3::new(-9, 72, 5));
        let meta = WorldMeta {
            power_lines: vec![line],
            ..WorldMeta::new("w".into(), WorldSeed(1), 0, HashMap::new())
        };
        let read: WorldMeta = ron::de::from_str(&ron::ser::to_string(&meta).unwrap()).unwrap();
        assert_eq!(read.power_lines, vec![line]);
        // and through the world loaded from it
        let world = WorldData::from(read);
        assert_eq!(world.meta.power_lines, vec![line]);
        assert_eq!(WorldMeta::from(&world).power_lines, vec![line]);

        let before: WorldMeta =
            ron::de::from_str(r#"(format_version: 5, name: "w", seed: (1), time: 0, mobs: {})"#)
                .unwrap();
        assert!(before.power_lines.is_empty());
        let none = WorldMeta::new("w".into(), WorldSeed(1), 0, HashMap::new());
        assert!(!ron::ser::to_string(&none).unwrap().contains("power_lines"));
    }

    #[test]
    fn the_weather_is_saved_and_read_back_and_defaults_to_none() {
        let weather = SavedWeather {
            kind: WeatherKind::Thunder,
            ticks_left: 1234,
        };
        let meta = WorldMeta {
            weather: Some(weather),
            ..WorldMeta::new("w".into(), WorldSeed(1), 0, HashMap::new())
        };
        let read: WorldMeta = ron::de::from_str(&ron::ser::to_string(&meta).unwrap()).unwrap();
        assert_eq!(read.weather, Some(weather));
        // and through the world loaded from it
        let world = WorldData::from(read);
        assert_eq!(world.meta.weather, Some(weather));
        assert_eq!(WorldMeta::from(&world).weather, Some(weather));

        let before: WorldMeta =
            ron::de::from_str(r#"(format_version: 5, name: "w", seed: (1), time: 0, mobs: {})"#)
                .unwrap();
        assert_eq!(before.weather, None);
    }

    #[test]
    fn the_difficulty_is_saved_and_read_back_and_defaults_to_normal() {
        let meta = WorldMeta {
            difficulty: Difficulty::Peaceful,
            game_mode: GameMode::Creative,
            ..WorldMeta::new("w".into(), WorldSeed(1), 0, HashMap::new())
        };
        let read: WorldMeta = ron::de::from_str(&ron::ser::to_string(&meta).unwrap()).unwrap();
        assert_eq!(read.difficulty, Difficulty::Peaceful);
        assert_eq!(read.game_mode, GameMode::Creative);
        // and through the world loaded from it
        let world = WorldData::from(read);
        assert_eq!(world.meta.difficulty, Difficulty::Peaceful);
        assert_eq!(WorldMeta::from(&world).difficulty, Difficulty::Peaceful);
        assert_eq!(WorldMeta::from(&world).game_mode, GameMode::Creative);

        let before: WorldMeta =
            ron::de::from_str(r#"(format_version: 5, name: "w", seed: (1), time: 0, mobs: {})"#)
                .unwrap();
        assert_eq!(before.difficulty, Difficulty::Normal);
        assert_eq!(before.game_mode, GameMode::Survival);
    }

    #[test]
    fn a_mob_saved_by_a_former_version_is_still_read() {
        use shared::world::MobKind;
        let fox = ServerMob {
            depth: 1.5,
            action_ticks: 3,
            ..ServerMob::new(MobKind::Fox, Default::default())
        };
        let meta = WorldMeta::new("w".into(), WorldSeed(1), 0, HashMap::from([(7, fox)]));
        let saved = ron::ser::to_string(&meta).unwrap();
        assert!(saved.contains("depth:1.5"), "{saved}");
        assert!(saved.contains(",action_ticks:3"), "{saved}");

        // with the former name of the depth, and without the ticks of the action
        let former = saved
            .replace("depth:", "deepth:")
            .replace(",action_ticks:3", "");
        let read: WorldMeta = ron::de::from_str(&former).unwrap();
        assert_eq!(read.mobs[&7].depth, 1.5);
        assert_eq!(read.mobs[&7].action_ticks, 0);
    }

    #[test]
    fn a_tamed_mob_of_a_pack_keeps_its_owner_through_a_save() {
        use shared::world::MobKind;
        // a wyvern a mod tamed (`mobs::tame`): its owner rides it after a restart
        // and one hatched from a spawn egg still lives where it was put
        let wyvern = ServerMob {
            owner: Some("Ann".into()),
            hatched: Some(bevy::math::Vec3::new(1.0, 2.0, 3.0)),
            ..ServerMob::new(MobKind::Pack(0), Default::default())
        };
        let meta = WorldMeta::new("w".into(), WorldSeed(1), 0, HashMap::from([(7, wyvern)]));
        let saved = ron::ser::to_string(&meta).unwrap();
        let read: WorldMeta = ron::de::from_str(&saved).unwrap();
        assert_eq!(read.mobs[&7].kind, MobKind::Pack(0));
        assert_eq!(read.mobs[&7].owner.as_deref(), Some("Ann"));
        assert_eq!(
            read.mobs[&7].hatched,
            Some(bevy::math::Vec3::new(1.0, 2.0, 3.0))
        );
    }
}
