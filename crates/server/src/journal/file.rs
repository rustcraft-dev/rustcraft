//! The file of a journal, `<game folder>/journals/<date>-<world>.rcjournal`: a line that names the
//! format, a line of JSON that says how the server started ([`Header`]), then the ticks, one
//! deflate stream of bincode [`Frame`]s each after its length. The stream is flushed every second,
//! so that a server killed at once leaves all but its last second.
//!
//! A saved world goes with its journal, as it was when it opened: `<the journal>.world/`
//! ([`copy_world`]).

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use bevy::log::{info, warn};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use shared::REALTIME_TICKS_PER_SECOND;

use super::tape::Frame;
use super::Header;
use crate::world::chunk_files::CHUNKS_DIR;
use crate::world::container_files::{CONTAINERS_DIR, FURNACES_DIR, POWER_DIR};

/// The folder of the journals, in the game folder of the server.
pub const JOURNALS_DIR: &str = "journals";
/// The extension of a journal.
pub const JOURNAL_EXTENSION: &str = "rcjournal";
/// The first line of a journal: another number is another layout.
const FORMAT: &str = "rustcraft journal 1";
/// The ticks between two flushes of a journal: a second.
const FLUSH_EVERY: u64 = REALTIME_TICKS_PER_SECOND;
/// The longest frame read back: a length past it is not one.
const MAX_FRAME: usize = 256 * 1024 * 1024;

/// The folders of a world whose files are written aside then renamed, never written in place
/// (`world::format::commit`): the thousands of files of a world. A link to one keeps what it holds.
const LINKED_DIRS: [&str; 4] = [CHUNKS_DIR, CONTAINERS_DIR, FURNACES_DIR, POWER_DIR];
/// What a file linked to that of the world is counted for, in bytes: nearly nothing, but a world
/// has thousands.
const LINK_BYTES: u64 = 4096;

/// What the journals of a folder are kept to: the oldest are removed as a new one starts.
#[derive(Clone, Copy, Debug)]
pub struct Keep {
    pub bytes: u64,
    pub age: Option<Duration>,
}

impl Keep {
    /// On the computer of a player.
    pub const PLAYER: Self = Self {
        bytes: 2 * 1024 * 1024 * 1024,
        age: None,
    };
    /// On a server, which many play on.
    pub const SERVER: Self = Self {
        bytes: 10 * 1024 * 1024 * 1024,
        age: Some(Duration::from_secs(7 * 24 * 3600)),
    };
}

/// What a tape hands the thread that writes it.
pub(super) enum Entry {
    /// A tick that ended, or that the server crashed in.
    Tick(Frame),
    /// The ticks so far go to this folder too, with the world they started from.
    CopyTo(PathBuf),
}

/// Starts the journal `path` of the server started as `header` says: where to send its ticks, and
/// the thread that writes them, which ends once the sender is dropped. The thread first removes
/// the journals beside it that are past `keep`.
pub(super) fn create(
    path: &Path,
    header: &Header,
    keep: Keep,
) -> io::Result<(Sender<Entry>, JoinHandle<()>)> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut file = File::create_new(path)?;
    writeln!(file, "{FORMAT}")?;
    writeln!(file, "{}", serde_json::to_string(header)?)?;
    let (to, entries) = channel::<Entry>();
    let path = path.to_path_buf();
    let writer = std::thread::Builder::new()
        .name("journal".to_string())
        .spawn(move || {
            if let Some(dir) = path.parent() {
                sweep(dir, keep, &path);
            }
            let mut out = DeflateEncoder::new(file, Compression::default());
            let mut ticks = 0u64;
            for entry in entries {
                let written = match entry {
                    Entry::Tick(frame) => {
                        ticks += 1;
                        write_frame(&mut out, &frame).and_then(|()| {
                            let due = ticks.is_multiple_of(FLUSH_EVERY) || !frame.ended;
                            if due {
                                out.flush()
                            } else {
                                Ok(())
                            }
                        })
                    }
                    Entry::CopyTo(folder) => out.flush().map(|()| {
                        if let Err(err) = copy_journal(&path, &folder) {
                            warn!("No journal in {}: {err}", folder.display());
                        }
                    }),
                };
                if let Err(err) = written {
                    warn!("The journal {} ends here: {err}", path.display());
                    return;
                }
            }
            if let Err(err) = out.finish() {
                warn!("The journal {} lacks its end: {err}", path.display());
            }
        })?;
    Ok((to, writer))
}

/// Copies the journal `path`, as it is, and its world into `folder`, over an earlier copy.
fn copy_journal(path: &Path, folder: &Path) -> io::Result<()> {
    let copy = folder.join(path.file_name().unwrap_or_default());
    if copy.exists() {
        remove(&copy)?;
    }
    fs::copy(path, &copy)?;
    let world = world_of(path);
    match world.is_dir() {
        true => copy_world(&world, &world_of(&copy)),
        false => Ok(()),
    }
}

fn write_frame(out: &mut impl Write, frame: &Frame) -> io::Result<()> {
    let bytes = bincode::serialize(frame).map_err(io::Error::other)?;
    out.write_all(&(bytes.len() as u32).to_le_bytes())?;
    out.write_all(&bytes)
}

/// Opens the journal `path`: how its server started, and its ticks, up to the last one whole.
pub(super) fn open(path: &Path) -> Result<(Header, impl Iterator<Item = Frame>), String> {
    let told = |err: &dyn std::fmt::Display| format!("{}: {err}", path.display());
    let mut file = BufReader::new(File::open(path).map_err(|err| told(&err))?);
    let mut line = String::new();
    file.read_line(&mut line).map_err(|err| told(&err))?;
    if line.trim_end() != FORMAT {
        return Err(told(&format!("not a journal of this game ({FORMAT})")));
    }
    line.clear();
    file.read_line(&mut line).map_err(|err| told(&err))?;
    let header = serde_json::from_str(&line).map_err(|err| told(&err))?;
    let mut ticks = BufReader::new(DeflateDecoder::new(file));
    Ok((header, std::iter::from_fn(move || read_frame(&mut ticks))))
}

/// The next frame of `ticks`; none at the end, or where a killed server left off.
fn read_frame(ticks: &mut impl Read) -> Option<Frame> {
    let mut length = [0; 4];
    ticks.read_exact(&mut length).ok()?;
    let length = u32::from_le_bytes(length) as usize;
    if length > MAX_FRAME {
        return None;
    }
    let mut bytes = vec![0; length];
    ticks.read_exact(&mut bytes).ok()?;
    bincode::deserialize(&bytes).ok()
}

/// A path for a new journal of the world `world` in `dir`, named after the time and the world.
pub(super) fn new_path(dir: &Path, world: &str) -> PathBuf {
    let name = crate::agent::blackbox::session_name(shared::utils::unix_time_ms(), world);
    let at = |name: &str| dir.join(format!("{name}.{JOURNAL_EXTENSION}"));
    (2..)
        .map(|n| at(&format!("{name}-{n}")))
        .find(|path| !path.exists())
        .filter(|_| at(&name).exists())
        .unwrap_or_else(|| at(&name))
}

/// Where the world of the journal `path` is, as it was when the server opened it.
pub(super) fn world_of(path: &Path) -> PathBuf {
    path.with_extension("world")
}

/// Copies the folder `from` of a world to `to`, which does not exist. The files of
/// [`LINKED_DIRS`] are links where the disk has them: the copy of a world of a gigabyte is made at
/// once, and takes room only for what the world changes afterwards.
pub(super) fn copy_world(from: &Path, to: &Path) -> io::Result<()> {
    copy_folder(from, to, false)
}

fn copy_folder(from: &Path, to: &Path, link: bool) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let (path, name) = (entry.path(), entry.file_name());
        let target = to.join(&name);
        if entry.file_type()?.is_dir() {
            let link = link || LINKED_DIRS.iter().any(|dir| name == *dir);
            copy_folder(&path, &target, link)?;
        } else if !link || fs::hard_link(&path, &target).is_err() {
            fs::copy(&path, &target)?;
        }
    }
    Ok(())
}

/// The bytes the folder `dir` takes, less those it shares with the world it is a copy of.
fn folder_bytes(dir: &Path) -> u64 {
    let entries = fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            Some(match meta.is_dir() {
                true => folder_bytes(&entry.path()),
                false if is_shared(&meta) => LINK_BYTES,
                false => meta.len(),
            })
        })
        .sum()
}

#[cfg(unix)]
fn is_shared(meta: &fs::Metadata) -> bool {
    std::os::unix::fs::MetadataExt::nlink(meta) > 1
}

/// Whether a file has other names is not told here: it counts for all it holds.
#[cfg(not(unix))]
fn is_shared(_: &fs::Metadata) -> bool {
    false
}

/// The journals of `dir`, the last written first, with when.
fn dated(dir: &Path) -> Vec<(SystemTime, PathBuf)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut journals: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|entry| {
            let path = entry.path();
            path.extension().is_some_and(|ext| ext == JOURNAL_EXTENSION)
        })
        .filter_map(|entry| {
            let meta = entry.metadata().ok().filter(fs::Metadata::is_file)?;
            Some((meta.modified().ok()?, entry.path()))
        })
        .collect();
    journals.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    journals
}

/// The journals of `dir`, the last written first.
pub(super) fn list(dir: &Path) -> Vec<PathBuf> {
    dated(dir).into_iter().map(|(_, path)| path).collect()
}

/// Removes the journals of `dir` past `keep`, the oldest first, but `new`. Nothing else is
/// touched.
fn sweep(dir: &Path, keep: Keep, new: &Path) {
    let now = SystemTime::now();
    let mut kept = 0;
    for (at, path) in dated(dir) {
        kept += fs::metadata(&path).map_or(0, |meta| meta.len()) + folder_bytes(&world_of(&path));
        let old = keep
            .age
            .is_some_and(|age| now.duration_since(at).is_ok_and(|since| since > age));
        if (kept <= keep.bytes && !old) || path == new {
            continue;
        }
        match remove(&path) {
            Ok(()) => info!("Removed the old journal {}", path.display()),
            Err(err) => warn!("Could not remove {}: {err}", path.display()),
        }
    }
}

/// Removes the journal `path`, and the world that goes with it.
pub(super) fn remove(path: &Path) -> io::Result<()> {
    fs::remove_file(path)?;
    match fs::remove_dir_all(world_of(path)) {
        Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(count: u64) -> Vec<Frame> {
        (0..count)
            .map(|drawn| Frame {
                drawn,
                ended: true,
                ..Frame::default()
            })
            .collect()
    }

    #[test]
    fn a_journal_cut_short_gives_the_ticks_before_the_cut() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cut.rcjournal");
        let (to, writer) = create(&path, &Header::default(), Keep::PLAYER).unwrap();
        let all = frames(10 * FLUSH_EVERY);
        for frame in &all {
            to.send(Entry::Tick(frame.clone())).unwrap();
        }
        drop(to);
        writer.join().unwrap();
        let (header, read) = open(&path).unwrap();
        assert_eq!(header, Header::default());
        assert_eq!(read.collect::<Vec<_>>(), all);

        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes[..bytes.len() - bytes.len() / 5]).unwrap();
        let cut: Vec<_> = open(&path).unwrap().1.collect();
        assert!(!cut.is_empty() && cut.len() < all.len());
        assert_eq!(cut, all[..cut.len()]);
    }

    #[test]
    fn the_oldest_journals_go_first_and_nothing_else_does() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str, hours: u64| {
            let path = dir.path().join(name);
            fs::write(&path, [0; 100]).unwrap();
            let at = SystemTime::now() - Duration::from_secs(hours * 3600);
            File::options()
                .write(true)
                .open(&path)
                .and_then(|file| file.set_modified(at))
                .unwrap();
            path
        };
        let [new, old, older] = [("a", 1), ("b", 2), ("c", 30)]
            .map(|(name, hours)| file(&format!("{name}.rcjournal"), hours));
        fs::create_dir(world_of(&old)).unwrap();
        let other = file("notes.txt", 500);
        let none = dir.path().join("none");
        let keep = |bytes, hours: Option<u64>| Keep {
            bytes,
            age: hours.map(|hours| Duration::from_secs(hours * 3600)),
        };
        sweep(dir.path(), keep(1000, Some(24)), &none);
        assert!(new.exists() && old.exists() && !older.exists());
        sweep(dir.path(), keep(150, None), &none);
        assert!(new.exists() && !old.exists() && other.exists());
        assert!(!world_of(&old).exists());
        sweep(dir.path(), keep(0, None), &new);
        assert!(new.exists(), "the one just started stays");
    }

    #[test]
    fn the_copy_of_a_world_keeps_what_the_world_saves_over() {
        let dir = tempfile::tempdir().unwrap();
        let (world, copy) = (dir.path().join("world"), dir.path().join("copy"));
        let [chunk, meta] = ["chunks/0_0_0.region", "world.ron"];
        fs::create_dir_all(world.join(CHUNKS_DIR)).unwrap();
        for file in [chunk, meta] {
            fs::write(world.join(file), "then").unwrap();
        }
        copy_world(&world, &copy).unwrap();
        // as a save does: a chunk aside then renamed, another file in place
        fs::write(world.join("aside"), "now").unwrap();
        fs::rename(world.join("aside"), world.join(chunk)).unwrap();
        fs::write(world.join(meta), "now").unwrap();
        for file in [chunk, meta] {
            assert_eq!(fs::read_to_string(copy.join(file)).unwrap(), "then");
        }
    }
}
