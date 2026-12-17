//! What the bodies of Claude have seen of a world: the ores, chests, lava, water and mouths of
//! caves near them, the base, where a body died and what fell there. Honest: a body remembers
//! only what it saw (in survival, never through walls). Shared by every body of Claude in a world
//! and saved with it.

use std::collections::HashMap;
use std::path::Path;

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use shared::world::decor::BED_HEAD;
use shared::world::items::ItemCategory;
use shared::world::raycast::raycast_colliding_face;
use shared::world::{global_block_to_chunk_pos, BlockHitbox, BlockId, ChunkMap};

/// The file of the memory of the bodies, in the folder of what Claude remembers of the world
/// (`super::super::memory::MEMORY_DIR`).
pub const WORLD_MEMORY_FILE: &str = "bodies.json";
/// How far a body sees what it remembers, in blocks.
pub const SIGHT: i32 = 8;
/// How near to a cave already remembered another mouth is the same cave, in blocks.
const SAME_CAVE: f32 = 8.0;
/// How far apart the beds and stations of one village stand at most, in blocks.
const VILLAGE_SPAN: f32 = 24.0;
/// How many other beds or stations a bed needs near it to be in a village.
const VILLAGE_SIGNS: usize = 2;
/// How close two villages are taken to be one, in blocks.
const SAME_VILLAGE: f32 = 48.0;
/// The most things remembered: past them, those seen longest ago go.
const MOST_THINGS: usize = 4096;

/// The kinds of things a body remembers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    /// A block of ore (its block's name in `what`).
    Ore,
    /// A chest or another container.
    Chest,
    Lava,
    Water,
    /// The mouth of a cave: open air under the ground, reached from where the body was.
    Cave,
    /// The base of the bodies: where they come back to.
    Base,
    /// Where a body died, and what it dropped there (in `what`).
    Death,
    /// A station to work at (its block's name in `what`): a crafting table, a furnace, an anvil,
    /// an alembic, an engraving table.
    Station,
    /// A bed to sleep in.
    Bed,
    /// A village: beds and stations together, out of any base.
    Village,
}

impl MemoryKind {
    /// The name of the kind, as the tools write it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Ore => "ore",
            Self::Chest => "chest",
            Self::Lava => "lava",
            Self::Water => "water",
            Self::Cave => "cave",
            Self::Base => "base",
            Self::Death => "death",
            Self::Station => "station",
            Self::Bed => "bed",
            Self::Village => "village",
        }
    }
}

/// One thing remembered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Remembered {
    pub kind: MemoryKind,
    /// Where it is.
    pub pos: [i32; 3],
    /// What it is: the name of a block, what was dropped, a note.
    pub what: String,
    /// The tick of the world when it was last seen.
    pub seen_at: u64,
}

impl Remembered {
    pub fn pos(&self) -> IVec3 {
        IVec3::from_array(self.pos)
    }
}

/// What the bodies of Claude have seen of a world, by place and kind.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldMemory {
    things: HashMap<String, Remembered>,
}

/// The key of a thing: one per place and kind.
fn key(kind: MemoryKind, pos: IVec3) -> String {
    format!("{} {} {} {}", kind.name(), pos.x, pos.y, pos.z)
}

impl WorldMemory {
    /// Remembers `what` of `kind` at `pos`, seen at tick `now`, in place of what was there.
    pub fn remember(&mut self, kind: MemoryKind, pos: IVec3, what: impl Into<String>, now: u64) {
        let thing = Remembered {
            kind,
            pos: pos.to_array(),
            what: what.into(),
            seen_at: now,
        };
        self.things.insert(key(kind, pos), thing);
    }

    /// Forgets the thing of `kind` at `pos` (an ore mined, lava gone).
    pub fn forget(&mut self, kind: MemoryKind, pos: IVec3) -> Option<Remembered> {
        self.things.remove(&key(kind, pos))
    }

    /// Everything remembered.
    pub fn iter(&self) -> impl Iterator<Item = &Remembered> {
        self.things.values()
    }

    /// The things of `kind` (every kind if none) within `within` blocks of `from`, the nearest
    /// first.
    pub fn near(&self, kind: Option<MemoryKind>, from: IVec3, within: f32) -> Vec<&Remembered> {
        let mut found: Vec<(f32, &Remembered)> = self
            .things
            .values()
            .filter(|thing| kind.is_none_or(|kind| thing.kind == kind))
            .map(|thing| (thing.pos().as_vec3().distance(from.as_vec3()), thing))
            .filter(|(distance, _)| *distance <= within)
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.into_iter().map(|(_, thing)| thing).collect()
    }

    /// The nearest thing of `kind` to `from`, if any.
    pub fn nearest(&self, kind: MemoryKind, from: IVec3) -> Option<&Remembered> {
        self.near(Some(kind), from, f32::INFINITY)
            .into_iter()
            .next()
    }

    /// Looks around from `eyes`, `SIGHT` blocks around: remembers the ores, containers, lava,
    /// water and mouths of caves it sees, and forgets what is no longer where it was. With
    /// `honest` (survival), only what a ray from the eyes reaches, never through a wall.
    /// Whether it changed.
    pub fn look_around(&mut self, chunks: &ChunkMap, eyes: Vec3, honest: bool, now: u64) -> bool {
        let centre = eyes.floor().as_ivec3();
        let mut changed = false;
        for dx in -SIGHT..=SIGHT {
            for dy in -SIGHT..=SIGHT {
                for dz in -SIGHT..=SIGHT {
                    let offset = IVec3::new(dx, dy, dz);
                    if offset.length_squared() > SIGHT * SIGHT {
                        continue;
                    }
                    let cell = centre + offset;
                    // an unloaded cell is unknown, not empty
                    if !chunks.is_chunk_loaded(global_block_to_chunk_pos(&cell)) {
                        continue;
                    }
                    let seen = kind_of(chunks, cell);
                    let remembered = self.at(cell);
                    if seen.is_none() && remembered.is_empty() {
                        continue;
                    }
                    if honest && !in_sight(chunks, eyes, cell) {
                        continue;
                    }
                    // what is gone is forgotten
                    for kind in remembered {
                        if seen.as_ref().is_none_or(|(seen, _)| *seen != kind) {
                            self.forget(kind, cell);
                            changed = true;
                        }
                    }
                    let Some((kind, what)) = seen else { continue };
                    if kind == MemoryKind::Cave
                        && self
                            .near(Some(MemoryKind::Cave), cell, SAME_CAVE)
                            .iter()
                            .any(|cave| cave.pos() != cell)
                    {
                        continue;
                    }
                    let fresh = self
                        .things
                        .get(&key(kind, cell))
                        .is_none_or(|thing| thing.what != what);
                    self.remember(kind, cell, what, now);
                    changed |= fresh;
                }
            }
        }
        changed |= self.note_villages(now);
        self.keep_bounded();
        changed
    }

    /// Remembers a village where beds and stations stand together, `VILLAGE_SPAN` blocks apart
    /// at most, out of the bases: the houses of a village, never the bed of a base. One village
    /// per `SAME_VILLAGE` blocks. Whether one was new.
    fn note_villages(&mut self, now: u64) -> bool {
        let beds: Vec<IVec3> = self
            .things
            .values()
            .filter(|thing| thing.kind == MemoryKind::Bed)
            .map(Remembered::pos)
            .collect();
        let mut changed = false;
        for bed in beds {
            if !self
                .near(Some(MemoryKind::Village), bed, SAME_VILLAGE)
                .is_empty()
                || !self
                    .near(Some(MemoryKind::Base), bed, SAME_VILLAGE)
                    .is_empty()
            {
                continue;
            }
            let others = self
                .near(None, bed, VILLAGE_SPAN)
                .iter()
                .filter(|thing| matches!(thing.kind, MemoryKind::Bed | MemoryKind::Station))
                .filter(|thing| thing.pos() != bed)
                .count();
            if others >= VILLAGE_SIGNS {
                self.remember(MemoryKind::Village, bed, "village", now);
                changed = true;
            }
        }
        changed
    }

    /// The kinds remembered at `cell` that a look can see come and go (not the base, nor a
    /// death).
    fn at(&self, cell: IVec3) -> Vec<MemoryKind> {
        [
            MemoryKind::Ore,
            MemoryKind::Chest,
            MemoryKind::Lava,
            MemoryKind::Water,
            MemoryKind::Cave,
            MemoryKind::Station,
            MemoryKind::Bed,
        ]
        .into_iter()
        .filter(|kind| self.things.contains_key(&key(*kind, cell)))
        .collect()
    }

    /// Forgets those seen longest ago past `MOST_THINGS`, never the base nor a death.
    fn keep_bounded(&mut self) {
        if self.things.len() <= MOST_THINGS {
            return;
        }
        let mut old: Vec<(u64, String)> = self
            .things
            .iter()
            .filter(|(_, thing)| !matches!(thing.kind, MemoryKind::Base | MemoryKind::Death))
            .map(|(key, thing)| (thing.seen_at, key.clone()))
            .collect();
        old.sort();
        let extra = self.things.len() - MOST_THINGS;
        for (_, key) in old.into_iter().take(extra) {
            self.things.remove(&key);
        }
    }

    /// The memory saved in the folder `dir`, or an empty one.
    pub fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join(WORLD_MEMORY_FILE))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Saves the memory in the folder `dir`, through a file renamed over the last one.
    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let text = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let file = dir.join(WORLD_MEMORY_FILE);
        let partial = file.with_extension("partial");
        std::fs::write(&partial, text)?;
        std::fs::rename(partial, file)
    }

    pub fn len(&self) -> usize {
        self.things.len()
    }

    pub fn is_empty(&self) -> bool {
        self.things.is_empty()
    }
}

/// Whether `block` is a station a body works at: what the planner may walk to rather than make.
pub fn is_station(block: BlockId) -> bool {
    block == BlockId::CraftingTable
        || block.is_furnace()
        || matches!(
            block,
            BlockId::Anvil | BlockId::Alembic | BlockId::EngravingTable
        )
}

/// What a look remembers of the block at `cell`, if anything: its kind and name.
fn kind_of(chunks: &ChunkMap, cell: IVec3) -> Option<(MemoryKind, String)> {
    let Some(block) = chunks.get_block(cell) else {
        return is_cave_mouth(chunks, cell).then(|| (MemoryKind::Cave, "cave".to_string()));
    };
    let name = || crate::network::names::agent_name(block);
    if block.id == BlockId::Lava {
        return Some((MemoryKind::Lava, name()));
    }
    if block.id == BlockId::Water {
        return Some((MemoryKind::Water, name()));
    }
    if block.id.is_container() {
        return Some((MemoryKind::Chest, name()));
    }
    if is_station(block.id) {
        return Some((MemoryKind::Station, name()));
    }
    // a bed is two cells: its head stands for it
    if block.id.is_bedroll() && block.level & BED_HEAD != 0 {
        return Some((MemoryKind::Bed, name()));
    }
    let ore = block
        .id
        .picked_item()
        .is_some_and(|item| item.category() == ItemCategory::Ores);
    ore.then(|| (MemoryKind::Ore, name()))
}

/// Whether the empty cell `cell` is the inside of a cave: under a roof of solid blocks at least
/// three deep, with room to stand (an empty cell above, a solid one under) and open air on
/// two sides at least.
fn is_cave_mouth(chunks: &ChunkMap, cell: IVec3) -> bool {
    let solid = |cell: IVec3| {
        chunks
            .get_block(cell)
            .is_some_and(|block| !matches!(block.id.get_hitbox(), BlockHitbox::None))
    };
    let empty = |cell: IVec3| chunks.get_block(cell).is_none();
    if !empty(cell + IVec3::Y) || !solid(cell - IVec3::Y) {
        return false;
    }
    // a roof above the room, three blocks of it
    let roof = (2..12)
        .map(|up| cell + IVec3::Y * up)
        .find(|above| solid(*above));
    let Some(roof) = roof else { return false };
    if !(1..=3).all(|deep| solid(roof + IVec3::Y * deep)) {
        return false;
    }
    let open = [IVec3::X, -IVec3::X, IVec3::Z, -IVec3::Z]
        .into_iter()
        .filter(|side| empty(cell + *side) && empty(cell + *side + IVec3::Y))
        .count();
    open >= 2
}

/// Whether a ray from `eyes` reaches `cell` without a solid block before it.
fn in_sight(chunks: &ChunkMap, eyes: Vec3, cell: IVec3) -> bool {
    let target = cell.as_vec3() + Vec3::splat(0.5);
    let to = target - eyes;
    let distance = to.length();
    if distance < 1.0 {
        return true;
    }
    match raycast_colliding_face(chunks, eyes, to, distance) {
        None => true,
        Some((hit, _, _)) => hit == cell,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor of stone, its top at y = 0, the air above it loaded.
    fn floor() -> ChunkMap {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-16, -16, -16), IVec3::new(15, 15, 15));
        chunks.fill_box(
            IVec3::new(-16, -16, -16),
            IVec3::new(15, 0, 15),
            BlockId::Stone,
        );
        chunks
    }

    fn an_ore() -> BlockId {
        // read from the content: any block whose item is an ore
        shared::world::ores::ORES[0].block
    }

    /// The bug caught: a body in survival remembered an ore it could not see, through the
    /// stone, or kept remembering one that was mined. It remembers the ore on the floor in front
    /// of it, not the one buried in the floor, and forgets the first once it is gone.
    #[test]
    fn an_honest_look_remembers_what_it_sees_and_forgets_what_is_gone() {
        let mut chunks = floor();
        let open = IVec3::new(3, 1, 0);
        let buried = IVec3::new(2, -3, 1);
        chunks.fill_box(open, open, an_ore());
        chunks.fill_box(buried, buried, an_ore());
        let eyes = Vec3::new(0.5, 2.6, 0.5);
        let mut memory = WorldMemory::default();
        assert!(memory.look_around(&chunks, eyes, true, 1));
        let ores: Vec<IVec3> = memory
            .near(Some(MemoryKind::Ore), IVec3::ZERO, 100.0)
            .iter()
            .map(|thing| thing.pos())
            .collect();
        assert!(ores.contains(&open), "{ores:?}");
        assert!(!ores.contains(&buried), "seen through the stone: {ores:?}");

        // without honesty (creative), the buried one is seen too
        let mut all_seeing = WorldMemory::default();
        all_seeing.look_around(&chunks, eyes, false, 1);
        assert!(all_seeing
            .nearest(MemoryKind::Ore, buried)
            .is_some_and(|ore| ore.pos() == buried));

        chunks.remove_block(open);
        assert!(memory.look_around(&chunks, eyes, true, 2));
        assert!(
            memory.nearest(MemoryKind::Ore, open).is_none(),
            "the ore mined is forgotten"
        );
    }

    /// The bug caught: what the bodies saw was lost when the world closed.
    #[test]
    fn the_memory_is_loaded_back_as_it_was_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut memory = WorldMemory::default();
        memory.remember(MemoryKind::Base, IVec3::new(1, 2, 3), "base", 4);
        memory.remember(MemoryKind::Death, IVec3::new(-5, 6, 7), "3 dirt", 8);
        memory.save(dir.path()).unwrap();
        assert_eq!(WorldMemory::load(dir.path()), memory);
        assert!(WorldMemory::load(&dir.path().join("none")).is_empty());
    }
}
