//! What each agent built, cell by cell: for each cell its work changed, the block before and the
//! block after, kept in the folder of the memory of the world (`builds/<id>.bin`, the id of its
//! line in the section `Builds` of `memory.md`), so that Claude can undo one build by its name,
//! however long after and whatever was built since (`undo_build`).
//!
//! Undoing puts back the block before only where the block after is still there: a cell the
//! player or another agent changed since is left as it is, and counted. The undo is one edit of
//! the player, which their own `undo` takes back. The things in a chest the build filled do not
//! come back, nor the mobs it summoned: only the blocks.
//!
//! Beside it, the zones the agents at work build in (`overlaps`, `grown`): two agents never build
//! in the same place.

use std::path::{Path, PathBuf};

use bevy::math::IVec3;
use bevy::platform::collections::HashMap;
use serde::{Deserialize, Serialize};
use shared::world::{BlockData, ChunkMap};

use super::memory::{Build, Memory};
use crate::world_edit::CellEdit;

/// The folder of the files of the builds, in that of the memory.
pub const BUILDS_DIR: &str = "builds";
/// The most cells a build keeps to be undone: past them, it is remembered without its undo
/// (a file of about 3 MB at most).
pub const BUILD_CELLS: usize = 1 << 18;
/// How far around its edits the zone of an agent reaches, in blocks.
pub const ZONE_MARGIN: i32 = 4;
/// The format of the files: one more when it changes.
const VERSION: u32 = 1;
/// The largest file read back, once uncompressed.
const MOST_BYTES: usize = 64 << 20;

/// A box, both corners included.
pub type Zone = (IVec3, IVec3);

/// Whether the boxes `a` and `b` share a cell.
pub fn overlaps(a: Zone, b: Zone) -> bool {
    a.0.cmple(b.1).all() && b.0.cmple(a.1).all()
}

/// The zone `zone` grown to hold `area` and `ZONE_MARGIN` blocks around it.
pub fn grown(zone: Option<Zone>, area: Zone) -> Zone {
    let margin = IVec3::splat(ZONE_MARGIN);
    let (low, high) = (area.0 - margin, area.1 + margin);
    match zone {
        Some((min, max)) => (min.min(low), max.max(high)),
        None => (low, high),
    }
}

/// A block as an edit compares it: without its cracks.
fn plain(block: Option<BlockData>) -> Option<BlockData> {
    block.map(|block| BlockData {
        breaking_progress: 0,
        ..block
    })
}

/// The cells a work changed, each with its block before and after it (none for air).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Record {
    cells: HashMap<IVec3, (Option<BlockData>, Option<BlockData>)>,
    /// Whether it went past `BUILD_CELLS`: its cells are no longer kept.
    too_large: bool,
    /// The box of its cells, kept when they no longer are.
    area: Option<Zone>,
    /// The cells it changed once too large: those kept before, and each change since.
    blocks: u64,
}

impl Record {
    /// Notes that `at` held `before` and now holds `after`: the block before is the first one
    /// noted, the block after the last.
    pub fn add(&mut self, at: IVec3, before: Option<BlockData>, after: Option<BlockData>) {
        self.area = Some(match self.area {
            Some((min, max)) => (min.min(at), max.max(at)),
            None => (at, at),
        });
        if self.too_large {
            self.blocks += 1;
            return;
        }
        let (before, after) = (plain(before), plain(after));
        self.cells.entry(at).or_insert((before, after)).1 = after;
        if self.cells.len() > BUILD_CELLS {
            self.forget_cells();
        }
    }

    fn forget_cells(&mut self) {
        if !self.too_large {
            self.blocks = self.cells.len() as u64;
        }
        self.too_large = true;
        self.cells = HashMap::default();
    }

    /// A record too large to be undone, of `blocks` blocks in `area`: what a build remembered
    /// without its undo is read back as.
    pub fn without_cells(area: Zone, blocks: u64) -> Self {
        Self {
            too_large: true,
            area: Some(area),
            blocks,
            ..Default::default()
        }
    }

    /// Adds `newer`, noted after it.
    pub fn merge(&mut self, newer: Record) {
        if newer.too_large {
            self.forget_cells();
            self.blocks += newer.blocks;
            if let Some((min, max)) = newer.area {
                self.add(min, None, None);
                self.add(max, None, None);
                self.blocks -= 2;
            }
        }
        for (at, (before, after)) in newer.cells {
            self.add(at, before, after);
        }
    }

    /// The blocks it changed, counted once each while it keeps its cells.
    pub fn blocks(&self) -> u64 {
        match self.too_large {
            true => self.blocks,
            false => self.cells.len() as u64,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty() && !self.too_large
    }

    /// Whether it can be undone: it kept its cells.
    pub fn can_undo(&self) -> bool {
        !self.too_large
    }

    /// The box of its cells.
    pub fn area(&self) -> Option<Zone> {
        self.area
    }

    /// The edit that undoes it in `chunks`: the block before put back in each cell that still
    /// holds the block after. With the cells it puts back, and those it leaves, changed since.
    pub fn undo_edit(&self, chunks: &ChunkMap) -> (CellEdit, usize, usize) {
        let mut edit = CellEdit::default();
        let (mut restored, mut kept) = (0, 0);
        for (at, (before, after)) in &self.cells {
            if before == after {
                continue;
            }
            let now = plain(chunks.get_block(*at).copied());
            if now == *after {
                edit.put(*at, *before);
                restored += 1;
            } else if now != *before {
                kept += 1;
            }
        }
        (edit, restored, kept)
    }
}

/// A record on the disk: its blocks by name (in JSON, which names them), its cells by number
/// in that palette, 0 for air.
#[derive(Serialize, Deserialize)]
struct File {
    version: u32,
    palette: String,
    cells: Vec<(i32, i32, i32, u32, u32)>,
}

/// The file of the build `id` in the folder `memory_dir` of the memory.
pub fn file_of(memory_dir: &Path, id: &str) -> PathBuf {
    memory_dir.join(BUILDS_DIR).join(format!("{id}.bin"))
}

/// Writes `record` as the build `id`; nothing for a record too large to be undone.
pub fn save(memory_dir: &Path, id: &str, record: &Record) -> std::io::Result<()> {
    if !record.can_undo() {
        return remove(memory_dir, id);
    }
    let mut palette: Vec<BlockData> = Vec::new();
    let mut number = |block: Option<BlockData>| -> u32 {
        let Some(block) = block else {
            return 0;
        };
        let index = palette.iter().position(|known| *known == block);
        let index = index.unwrap_or_else(|| {
            palette.push(block);
            palette.len() - 1
        });
        index as u32 + 1
    };
    let mut cells: Vec<(i32, i32, i32, u32, u32)> = record
        .cells
        .iter()
        .map(|(at, (before, after))| (at.x, at.y, at.z, number(*before), number(*after)))
        .collect();
    // the same record writes the same file
    cells.sort_unstable();
    let palette = serde_json::to_string(&palette).map_err(std::io::Error::other)?;
    let file = File {
        version: VERSION,
        palette,
        cells,
    };
    let bytes = shared::codec::encode_stored(&file);
    super::write_whole(&file_of(memory_dir, id), bytes, false)
}

/// Reads back the build `id`: none when it has no file, or one the game cannot read.
pub fn load(memory_dir: &Path, id: &str) -> Option<Record> {
    let bytes = std::fs::read(file_of(memory_dir, id)).ok()?;
    let file: File = shared::codec::decode_stored_limited(&bytes, MOST_BYTES).ok()?;
    if file.version != VERSION {
        return None;
    }
    let palette: Vec<BlockData> = serde_json::from_str(&file.palette).ok()?;
    let block = |number: u32| -> Option<Option<BlockData>> {
        match number {
            0 => Some(None),
            n => palette.get(n as usize - 1).copied().map(Some),
        }
    };
    let mut record = Record::default();
    for (x, y, z, before, after) in file.cells {
        record.add(IVec3::new(x, y, z), block(before)?, block(after)?);
    }
    Some(record)
}

/// Takes away the file of the build `id`, if it has one.
pub fn remove(memory_dir: &Path, id: &str) -> std::io::Result<()> {
    match std::fs::remove_file(file_of(memory_dir, id)) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err),
        _ => Ok(()),
    }
}

/// Takes away the files of the builds `memory` no longer has (forgotten, gone past the bound,
/// or taken off the file by the player).
pub fn prune(memory_dir: &Path, memory: &Memory) {
    let Ok(files) = std::fs::read_dir(memory_dir.join(BUILDS_DIR)) else {
        return;
    };
    for file in files.flatten() {
        let path = file.path();
        let id = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default();
        let known = memory.builds.iter().any(|(_, build)| build.id == id);
        if !known && path.extension().is_some_and(|ext| ext == "bin") {
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// An id no build of `memory` nor file of `memory_dir` has: `b` and a number.
pub fn next_id(memory_dir: &Path, memory: &Memory) -> String {
    let number = |id: &str| id.strip_prefix('b').and_then(|n| n.parse::<u64>().ok());
    let in_memory = memory
        .builds
        .iter()
        .filter_map(|(_, build)| number(&build.id));
    let files = std::fs::read_dir(memory_dir.join(BUILDS_DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|file| {
            let path = file.path();
            number(path.file_stem()?.to_str()?)
        });
    let last = in_memory.chain(files).max().unwrap_or(0);
    format!("b{}", last + 1)
}

/// The line of the section `Builds` of a work: its box, its blocks, when, its id.
pub fn entry(area: Zone, blocks: u64, stamp: String, id: String, undo: bool) -> Build {
    Build {
        min: area.0.to_array(),
        max: area.1.to_array(),
        blocks,
        stamp,
        id,
        undo,
    }
}

/// How long ago `ms` milliseconds is, in a few words: `3 h`, `2 days`.
pub fn ago(ms: u64) -> String {
    let minutes = ms / 60_000;
    match minutes {
        0..=1 => "a minute".to_string(),
        2..=119 => format!("{minutes} min"),
        120..=2879 => format!("{} h", minutes / 60),
        _ => format!("{} days", minutes / 1440),
    }
}

/// The journal lines kept in the note of a return, the last.
const RETURN_LINES: usize = 4;

/// What Claude is told as the player comes back, the last talk `since_ms` ago (none when it is
/// not known) at `last` (as `memory::stamp` writes it): the builds and the lines of the journal
/// written since. Made by the game, without a call of the model.
pub fn return_note(memory: &Memory, last: Option<&str>, since_ms: Option<u64>) -> String {
    let newer = |stamp: &str| last.is_none_or(|last| stamp > last);
    let builds: Vec<&str> = memory
        .builds
        .iter()
        .filter(|(_, build)| newer(&build.stamp))
        .map(|(name, _)| name.as_str())
        .collect();
    let lines: Vec<&String> = memory
        .journal
        .iter()
        .filter(|line| newer(line.get(..super::memory::STAMP_CHARS).unwrap_or(line)))
        .collect();
    let lines = &lines[lines.len().saturating_sub(RETURN_LINES)..];
    let mut since = Vec::new();
    if !builds.is_empty() {
        since.push(format!("builds {}", builds.join(", ")));
    }
    if !lines.is_empty() {
        let lines: Vec<&str> = lines.iter().map(|line| line.as_str()).collect();
        since.push(format!("journal: {}", lines.join(" | ")));
    }
    let ongoing: Vec<&str> = memory.ongoing.iter().map(|(key, _)| key.as_str()).collect();
    if !ongoing.is_empty() {
        since.push(format!("ongoing: {}", ongoing.join(", ")));
    }
    let when = since_ms.map_or_else(String::new, |ms| {
        format!("; you last talked {} ago", ago(ms))
    });
    let since = match since.is_empty() {
        true => String::new(),
        false => format!(". Since: {}", since.join("; ")),
    };
    format!(
        "[The player is back{when}{since}. If it helps them, recall where things stand in one \
         sentence, from this and your memory]"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::{BlockDirection, BlockId};

    fn block(id: BlockId) -> Option<BlockData> {
        Some(BlockData::new(id, BlockDirection::Front))
    }

    fn chunks() -> ChunkMap {
        ChunkMap::with_loaded_region(IVec3::new(-16, -16, -16), IVec3::new(15, 15, 15))
    }

    /// Builds `cells` as an agent would: notes what each held and puts the block.
    fn build(chunks: &mut ChunkMap, record: &mut Record, cells: &[(IVec3, Option<BlockData>)]) {
        for (at, to) in cells {
            let before = chunks.get_block(*at).copied();
            match to {
                Some(block) => chunks.set_block(*at, *block),
                None => {
                    chunks.remove_block(*at);
                }
            }
            record.add(*at, before, *to);
        }
    }

    fn apply(chunks: &mut ChunkMap, edit: &CellEdit) {
        for (at, to) in edit.cells() {
            match to {
                Some(block) => chunks.set_block(at, block),
                None => {
                    chunks.remove_block(at);
                }
            }
        }
    }

    /// The bugs caught: undoing a build put back air over what the player built since, or left
    /// some of the build; a build read back from its file was not the one written.
    #[test]
    fn undoing_a_build_restores_what_was_there_and_keeps_what_changed_since() {
        let dir = tempfile::tempdir().unwrap();
        let mut chunks = chunks();
        let ground = IVec3::new(0, 0, 0);
        chunks.set_block(ground, block(BlockId::Dirt).unwrap());
        let mut record = Record::default();
        let tower: Vec<(IVec3, Option<BlockData>)> = (0..4)
            .map(|y| (IVec3::new(0, y, 0), block(BlockId::Stone)))
            .collect();
        build(&mut chunks, &mut record, &tower);
        save(dir.path(), "b1", &record).unwrap();
        let record = load(dir.path(), "b1").expect("read back");
        assert_eq!(record.blocks(), tower.len() as u64);

        // the player changes a cell of the tower since
        let changed = IVec3::new(0, 2, 0);
        chunks.set_block(changed, block(BlockId::Glass).unwrap());
        let (edit, restored, kept) = record.undo_edit(&chunks);
        assert_eq!((restored, kept), (tower.len() - 1, 1));
        apply(&mut chunks, &edit);
        assert_eq!(
            chunks.get_block(changed).map(|b| b.id),
            Some(BlockId::Glass)
        );
        assert_eq!(chunks.get_block(ground).map(|b| b.id), Some(BlockId::Dirt));
        for (at, _) in tower
            .iter()
            .filter(|(at, _)| *at != changed && *at != ground)
        {
            assert_eq!(chunks.get_block(*at), None, "{at}");
        }
    }

    /// The bug caught: a huge work kept every cell in memory and on the disk.
    #[test]
    fn a_build_too_large_is_kept_without_its_undo() {
        let dir = tempfile::tempdir().unwrap();
        let mut record = Record::default();
        let side = (BUILD_CELLS as f64).sqrt() as i32 + 2;
        for x in 0..side {
            for z in 0..side {
                record.add(IVec3::new(x, 0, z), None, block(BlockId::Stone));
            }
        }
        assert!(!record.can_undo());
        assert!(!record.is_empty());
        assert!(record.blocks() as usize > BUILD_CELLS);
        assert!(record.area().is_some());
        save(dir.path(), "b1", &record).unwrap();
        assert!(load(dir.path(), "b1").is_none());
        assert!(!file_of(dir.path(), "b1").exists());
    }

    /// The bug caught: past the limit, a build stopped counting its blocks and growing its box,
    /// and the first build of an agent, taken in whole, had no box and was not remembered.
    #[test]
    fn a_build_too_large_still_counts_its_blocks_and_grows_its_box() {
        let corner = IVec3::new(3, 4, 5);
        let mut record = Record::without_cells((IVec3::ZERO, corner), 1000);
        let far = IVec3::new(90, 0, 0);
        record.add(far, None, block(BlockId::Stone));
        let area = Some((IVec3::ZERO, IVec3::new(90, 4, 5)));
        assert_eq!((record.blocks(), record.area()), (1001, area));
        let mut whole = Record::default();
        whole.merge(record);
        assert_eq!((whole.blocks(), whole.area()), (1001, area));
    }

    /// The bug caught: two agents told to build side by side were held apart, or two in the same
    /// place were not.
    #[test]
    fn zones_overlap_only_when_they_share_a_cell() {
        let a = (IVec3::ZERO, IVec3::splat(4));
        assert!(overlaps(a, (IVec3::splat(4), IVec3::splat(9))));
        assert!(!overlaps(a, (IVec3::new(5, 0, 0), IVec3::splat(9))));
        let zone = grown(None, a);
        assert!(overlaps(zone, (IVec3::new(5, 0, 0), IVec3::splat(9))));
        assert!(overlaps(
            grown(Some(a), (IVec3::splat(20), IVec3::splat(21))),
            a
        ));
    }

    /// The bug caught: a new build took the id of one whose file was still there.
    #[test]
    fn a_new_id_is_none_already_written() {
        let dir = tempfile::tempdir().unwrap();
        let mut record = Record::default();
        record.add(IVec3::ZERO, None, block(BlockId::Stone));
        save(dir.path(), "b3", &record).unwrap();
        let id = next_id(dir.path(), &Memory::default());
        assert_ne!(id, "b3");
        assert!(!file_of(dir.path(), &id).exists());
    }

    /// The bug caught: the note of a return told the builds of before the last talk too, or
    /// left out those made since.
    #[test]
    fn the_return_note_tells_the_builds_done_since_the_last_talk() {
        let mut memory = Memory::default();
        let old = super::super::memory::stamp(1_000_000);
        let new = super::super::memory::stamp(9_000_000_000);
        let area = (IVec3::ZERO, IVec3::ONE);
        memory.add_build("Old shed", entry(area, 4, old.clone(), "b1".into(), true));
        memory.add_build("Lake house", entry(area, 9, new.clone(), "b2".into(), true));
        let last = super::super::memory::stamp(5_000_000_000);
        let note = return_note(&memory, Some(&last), Some(3_600_000));
        assert!(note.contains("Lake house"), "{note}");
        assert!(!note.contains("Old shed"), "{note}");
        // without a last talk, all of them
        let note = return_note(&memory, None, None);
        assert!(
            note.contains("Old shed") && note.contains("Lake house"),
            "{note}"
        );
    }
}
