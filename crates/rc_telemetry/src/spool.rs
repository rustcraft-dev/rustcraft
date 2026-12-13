//! What waits to be sent: the reports of the runs, the batches and the snapshots, compressed, as
//! files of `<game folder>/telemetry/spool/`, named so that their order is the order they were made
//! in. The runs, which say why the game crashed, go first and are kept longest; the snapshots, the
//! largest, go last. Past `cap` bytes in all, the oldest of the least needed go. They stay across
//! launches: what could not be sent goes at the next one.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use web_time::{SystemTime, UNIX_EPOCH};

use uuid::Uuid;

/// The most the spool holds, in bytes.
pub const SPOOL_CAP: u64 = 200 * 1024 * 1024;

/// What a file of the spool holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// A `RunReport`, JSON compressed with gzip.
    Run,
    /// A `ClientBatch`, JSON compressed with gzip.
    Batch,
    /// A full report of a moment of a session, JSON compressed with gzip: at `t` (seconds of
    /// the session), for `reason` (a word: `mark`, `frame`…).
    Snapshot {
        session: Uuid,
        t: f32,
        reason: String,
    },
}

impl Item {
    /// How soon it goes: the least first, and dropped last.
    fn rank(&self) -> u8 {
        match self {
            Item::Run => 0,
            Item::Batch => 1,
            Item::Snapshot { .. } => 2,
        }
    }

    /// The end of a file's name: `run.gz`, `batch.gz`, `snap.<session>.<t in ms>.<reason>.gz`.
    fn suffix(&self) -> String {
        match self {
            Item::Run => "run.gz".into(),
            Item::Batch => "batch.gz".into(),
            Item::Snapshot { session, t, reason } => {
                let reason: String = reason
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                format!("snap.{session}.{}.{reason}.gz", (t * 1000.).round() as u64)
            }
        }
    }

    /// The item a file of the spool holds, by its name.
    pub fn of(path: &Path) -> Option<Item> {
        let name = path.file_name()?.to_str()?;
        let mut parts = name.split('.');
        let _order = parts.next()?;
        match parts.next()? {
            "run" => Some(Item::Run),
            "batch" => Some(Item::Batch),
            "snap" => {
                let session = parts.next()?.parse().ok()?;
                let t = parts.next()?.parse::<u64>().ok()? as f32 / 1000.;
                let reason = parts.next()?.to_string();
                Some(Item::Snapshot { session, t, reason })
            }
            _ => None,
        }
    }
}

pub struct Spool {
    pub dir: PathBuf,
    pub cap: u64,
}

/// Tells apart the files made in the same millisecond.
static MADE: AtomicU32 = AtomicU32::new(0);

impl Spool {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            cap: SPOOL_CAP,
        }
    }

    /// Adds a file holding `bytes`, then drops the oldest past the cap.
    pub fn push(&self, item: &Item, bytes: &[u8]) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(&self.dir)?;
        let ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let n = MADE.fetch_add(1, Ordering::Relaxed) % 1_000_000;
        let path = self.dir.join(format!("{ms:015}{n:06}.{}", item.suffix()));
        crate::write_atomically(&path, bytes)?;
        self.keep_under_cap();
        Ok(path)
    }

    /// The files waiting, in the order they go: by kind, then oldest first.
    pub fn files(&self) -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "gz") && Item::of(p).is_some())
            .collect();
        files.sort_by_cached_key(|p| (Item::of(p).map(|item| item.rank()), p.clone()));
        files
    }

    pub fn next(&self) -> Option<PathBuf> {
        self.files().into_iter().next()
    }

    /// Drops the oldest snapshots, then batches, then runs, until the others hold `cap` bytes at
    /// most.
    fn keep_under_cap(&self) {
        let mut files: Vec<(PathBuf, u64)> = self
            .files()
            .into_iter()
            .map(|p| {
                let size = std::fs::metadata(&p).map_or(0, |m| m.len());
                (p, size)
            })
            .collect();
        files.sort_by_cached_key(|(p, _)| {
            let rank = Item::of(p).map_or(0, |item| item.rank());
            (std::cmp::Reverse(rank), p.clone())
        });
        let mut total: u64 = files.iter().map(|(_, size)| size).sum();
        for (path, size) in files {
            if total <= self.cap {
                break;
            }
            if std::fs::remove_file(&path).is_ok() {
                total -= size;
            }
        }
    }

    /// Removes every file, and the folder.
    pub fn clear(&self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crash_goes_first_and_is_never_dropped_for_a_snapshot() {
        let folder = tempfile::tempdir().unwrap();
        let spool = Spool {
            dir: folder.path().join("spool"),
            cap: 3500,
        };
        assert_eq!(spool.next(), None);
        let snapshot = Item::Snapshot {
            session: Uuid::from_u128(7),
            t: 12.5,
            reason: "frame".into(),
        };
        let first = spool.push(&snapshot, &[1; 1000]).unwrap();
        assert_eq!(Item::of(&first), Some(snapshot.clone()));
        let batch = spool.push(&Item::Batch, &[2; 1000]).unwrap();
        let run = spool.push(&Item::Run, &[3; 1000]).unwrap();
        assert_eq!(spool.files(), [run.clone(), batch.clone(), first.clone()]);
        // past the cap, the oldest snapshot goes, though the batch is nearly as old
        let second = spool.push(&snapshot, &[4; 1000]).unwrap();
        assert_eq!(spool.files(), [run.clone(), batch, second]);
        for _ in 0..5 {
            spool.push(&Item::Batch, &[5; 1000]).unwrap();
        }
        assert_eq!(spool.next(), Some(run));
        // a file left half written is not sent
        std::fs::write(spool.dir.join("x.batch.gz.tmp"), b"half").unwrap();
        assert_eq!(spool.files().len(), 3);
        spool.clear();
        assert!(spool.files().is_empty());
    }

    #[test]
    fn many_files_made_at_once_keep_their_order() {
        let folder = tempfile::tempdir().unwrap();
        let spool = Spool::new(folder.path().to_path_buf());
        let made: Vec<PathBuf> = (0..50)
            .map(|i| spool.push(&Item::Batch, &[i]).unwrap())
            .collect();
        assert_eq!(spool.files(), made);
    }
}
