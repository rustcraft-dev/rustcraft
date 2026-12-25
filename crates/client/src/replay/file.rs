//! The replays saved to the game folder (`replays/`), to watch them again later: a file holds
//! a mark, the version of its format, then the replay (`SavedReplay`) in bincode.
//!
//! A file of a version the game does not read is listed, and said so, never read as another
//! one: the version changes whenever `SavedReplay` or what it holds changes, as the messages of
//! the protocol do.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use shared::messages::{ReplayView, ServerToClientMessage, WorldUpdate};
use shared::world::{ChunkMap, Crack};
use shared::CHUNK_SIZE;
use std::collections::{HashMap, HashSet};

use super::tape::Reel;
use super::Playing;

/// The folder of the saved replays, in the game folder.
pub const REPLAYS_FOLDER: &str = "replays";

/// The extension of a saved replay.
pub const EXTENSION: &str = "rcreplay";

/// What a saved replay starts with.
const MARK: &[u8; 8] = b"RCREPLAY";

/// The version of what a file holds besides the messages of the protocol (`SavedReplay`, `Reel`):
/// one more at each change.
const FORMAT: u64 = 4;

/// The version of the format this game writes and reads. It follows the protocol too: a file
/// written by another protocol is not read.
pub fn version() -> u64 {
    (rustcraft_protocol::PROTOCOL_ID << 16) | FORMAT
}

/// A replay as a file holds it: what the server said of it, its reel, and the chunks around
/// its players with the cracks in their blocks, as the map held them when it was saved, with the
/// changes of the first `turned` frames.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedReplay {
    /// When it was saved, in seconds since 1970.
    pub saved_at: u64,
    pub view: ReplayView,
    pub reel: Reel,
    pub chunks: WorldUpdate,
    pub cracks: Vec<(IVec3, Crack)>,
    pub turned: usize,
}

/// How far around a player of a replay its chunks are saved, in chunks.
const SAVED_REACH: i32 = 5;

/// The positions of the players of `reel`, each where its window starts, then where they go.
fn places(reel: &Reel) -> impl Iterator<Item = Vec3> + '_ {
    let window = &reel.frames[reel.start..reel.end];
    let own = window.iter().filter_map(|frame| Some(frame.own?.position));
    let others = (window.iter().flat_map(|frame| &frame.messages))
        .filter_map(|message| match message {
            ServerToClientMessage::PlayerSnapshot(snapshot) => Some(&snapshot.others),
            _ => None,
        })
        .flatten()
        .map(|motion| motion.position);
    own.chain(others)
}

/// The chunks of `map` around the players of `reel`.
fn chunks_around(reel: &Reel, map: &ChunkMap) -> WorldUpdate {
    let mut new_map = HashMap::new();
    let centers: HashSet<IVec3> = places(reel)
        .map(|place| (place / CHUNK_SIZE as f32).floor().as_ivec3())
        .collect();
    for center in centers {
        for x in -SAVED_REACH..=SAVED_REACH {
            for z in -SAVED_REACH..=SAVED_REACH {
                for y in -SAVED_REACH..=SAVED_REACH {
                    let at = center + IVec3::new(x, y, z);
                    if new_map.contains_key(&at) {
                        continue;
                    }
                    if let Some(chunk) = map.chunk(at) {
                        new_map.insert(at, chunk.clone());
                    }
                }
            }
        }
    }
    WorldUpdate {
        tick: 0,
        time: 0,
        new_map,
        mobs: HashMap::new(),
        generation: 0,
    }
}

/// Where the first player of `reel` is as its window starts.
pub fn first_place(reel: &Reel) -> Option<Vec3> {
    places(reel).next()
}

impl SavedReplay {
    /// The replay of `reel` seen as `view` says, saved now: `map` holds the changes of its first
    /// `turned` frames.
    pub fn of(reel: Reel, view: ReplayView, turned: usize, map: &ChunkMap) -> Self {
        Self {
            saved_at: now(),
            view,
            chunks: chunks_around(&reel, map),
            cracks: map.cracks().iter().collect(),
            turned,
            reel,
        }
    }

    /// Where a viewer watches it from: above its first player.
    pub fn place(&self) -> Option<Vec3> {
        first_place(&self.reel).map(|at| at + Vec3::Y * 4.0)
    }

    /// How long a pass lasts, in seconds.
    pub fn seconds(&self) -> f32 {
        let (start, end) = self.reel.window();
        (end - start) as f32 / self.view.speed.max(0.05)
    }
}

/// Why a file could not be read or written.
#[derive(Debug)]
pub enum FileError {
    Io(std::io::Error),
    /// Not a saved replay.
    NotAReplay,
    /// A replay of another version of the format.
    Version(u64),
    Format(bincode::Error),
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::NotAReplay => write!(f, "not a replay"),
            Self::Version(version) => write!(f, "a replay of version {version}"),
            Self::Format(error) => write!(f, "{error}"),
        }
    }
}

impl From<std::io::Error> for FileError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<bincode::Error> for FileError {
    fn from(error: bincode::Error) -> Self {
        Self::Format(error)
    }
}

/// Writes `replay` to `writer`.
pub fn write(replay: &SavedReplay, mut writer: impl Write) -> Result<(), FileError> {
    writer.write_all(MARK)?;
    writer.write_all(&version().to_le_bytes())?;
    bincode::serialize_into(&mut writer, replay)?;
    Ok(())
}

/// Reads a replay from `reader`.
pub fn read(mut reader: impl Read) -> Result<SavedReplay, FileError> {
    let mut mark = [0; 8];
    reader
        .read_exact(&mut mark)
        .map_err(|_| FileError::NotAReplay)?;
    if &mark != MARK {
        return Err(FileError::NotAReplay);
    }
    let mut version_bytes = [0; 8];
    reader.read_exact(&mut version_bytes)?;
    let version_read = u64::from_le_bytes(version_bytes);
    if version_read != version() {
        return Err(FileError::Version(version_read));
    }
    let replay: SavedReplay = bincode::deserialize_from(reader)?;
    let reel = &replay.reel;
    let frames = reel.frames.len();
    let in_order = reel.frames.is_sorted_by(|a, b| a.at <= b.at)
        && reel.frames.iter().all(|frame| frame.at.is_finite());
    if reel.start >= reel.end
        || reel.end > frames
        || replay.turned > frames
        || !in_order
        || !replay.view.speed.is_finite()
    {
        return Err(FileError::NotAReplay);
    }
    Ok(replay)
}

/// The seconds since 1970.
fn now() -> u64 {
    // not the clock of std, which panics in a browser
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Saves the replay that plays in `<game folder>/replays/`, under a name of its date that no
/// other file has, and gives its path.
pub fn save(playing: &Playing, map: &ChunkMap, game_folder: &Path) -> Result<PathBuf, FileError> {
    let folder = game_folder.join(REPLAYS_FOLDER);
    std::fs::create_dir_all(&folder)?;
    let replay = SavedReplay::of(
        playing.reel.clone(),
        playing.view.clone(),
        playing.turned,
        map,
    );
    let saved_at = replay.saved_at;
    let stamp = chrono::DateTime::from_timestamp(saved_at as i64, 0)
        .map(|at| at.format("%Y-%m-%d_%H-%M-%S").to_string())
        .unwrap_or_else(|| saved_at.to_string());
    let mut path = folder.join(format!("{stamp}.{EXTENSION}"));
    let mut copy = 1;
    while path.exists() {
        copy += 1;
        path = folder.join(format!("{stamp}_{copy}.{EXTENSION}"));
    }
    write_to(&replay, &path)?;
    Ok(path)
}

/// Writes `replay` to the file `path`, beside it first, then moved: a file half written is never
/// listed.
pub fn write_to(replay: &SavedReplay, path: &Path) -> Result<(), FileError> {
    let partial = path.with_extension("part");
    {
        let file = std::fs::File::create(&partial)?;
        let mut writer = std::io::BufWriter::new(file);
        write(replay, &mut writer)?;
        writer.flush()?;
    }
    std::fs::rename(&partial, path)?;
    Ok(())
}

/// A file of the folder of the replays: its path, and the replay or why it cannot be read.
pub struct Listed {
    pub path: PathBuf,
    pub replay: Result<SavedReplay, FileError>,
}

/// The saved replays of `game_folder`, the newest first.
pub fn list(game_folder: &Path) -> Vec<Listed> {
    let Ok(entries) = std::fs::read_dir(game_folder.join(REPLAYS_FOLDER)) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == EXTENSION))
        .collect();
    paths.sort();
    paths.reverse();
    paths
        .into_iter()
        .map(|path| {
            let replay = std::fs::File::open(&path)
                .map_err(FileError::from)
                .and_then(|file| read(std::io::BufReader::new(file)));
            Listed { path, replay }
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::replay::tape::{Frame, Replica};
    use shared::messages::LangText;

    pub(crate) fn a_replay() -> SavedReplay {
        let frames = [3, 6, 9]
            .into_iter()
            .map(|tick| Frame {
                at: tick as f64 / 60.0,
                tick,
                messages: vec![ServerToClientMessage::ChestLids(Vec::new())],
                ..Frame::default()
            })
            .collect();
        let reel = Reel {
            own: 0,
            from: 3,
            to: 9,
            opening: Replica::default(),
            frames,
            start: 0,
            end: 3,
            closing: Replica::default(),
        };
        SavedReplay {
            chunks: chunks_around(&reel, &ChunkMap::default()),
            cracks: Vec::new(),
            turned: reel.frames.len(),
            saved_at: 1,
            view: ReplayView {
                from: 3,
                to: 9,
                speed: 0.5,
                focus: vec![4],
                passes: 3,
                votes: 0,
                voters: 0,
                voted: false,
                caption: LangText::default(),
            },
            reel,
        }
    }

    #[test]
    fn a_saved_replay_reads_back_as_it_was_written() {
        let replay = a_replay();
        let mut bytes = Vec::new();
        write(&replay, &mut bytes).expect("written");
        let back = read(bytes.as_slice()).expect("read back");
        assert_eq!(back.view, replay.view);
        assert_eq!(
            (back.reel.from, back.reel.to),
            (replay.reel.from, replay.reel.to)
        );
        assert_eq!(back.reel.frames.len(), replay.reel.frames.len());
    }

    #[test]
    fn a_replay_of_another_version_or_another_file_is_refused() {
        let mut bytes = Vec::new();
        write(&a_replay(), &mut bytes).expect("written");
        let mut other = bytes.clone();
        other[MARK.len()] ^= 1;
        assert!(matches!(read(other.as_slice()), Err(FileError::Version(_))));
        assert!(matches!(
            read(&b"PNG and more bytes"[..]),
            Err(FileError::NotAReplay)
        ));
    }
}
