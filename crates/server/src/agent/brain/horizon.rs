//! What a body sees of the land far off, past the blocks it sees one by one: where the land
//! lies and where it is wooded, as a player on a shore sees a coast and its trees on the
//! horizon. Near it, the world as loaded, column by column; farther, the lie of the land the
//! world is generated from (`TerrainNoises`), when the server has one.
//!
//! A body that sees no tree goes for the wooded land the cheapest to reach, a block of water
//! costing `WATER_COST` blocks of land: from an islet, the near coast before the far forest.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use bevy::math::{IVec2, IVec3};
use shared::content::content;
use shared::world::{
    global_block_to_chunk_pos, BlockId, BlockTransparency, ChunkMap, TerrainNoises, SEA_LEVEL,
};

/// How far a body looks for land, in blocks along each axis.
pub const FAR: i32 = 320;
/// The columns it reads, one every this many blocks.
const STEP: i32 = 8;
/// What a block of water costs on the way, in blocks of land: swimming is slow and the
/// water has its hunters.
pub const WATER_COST: u32 = 3;
/// The chance of a tree on a column over which the land counts as wooded.
const WOODED: f32 = 0.005;
/// How far above and below the body the column of a loaded chunk is read.
const ABOVE: i32 = 40;
const BELOW: i32 = 24;

/// A column seen from afar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column {
    /// The height of its top block.
    pub top: i32,
    /// Whether that block is a liquid.
    pub water: bool,
    /// Whether trees grow there.
    pub wooded: bool,
}

/// The column `(x, z)` as a body at the height `y` sees it: its blocks if loaded, the lie of
/// the land otherwise; none if neither is known.
pub fn column(
    chunks: &ChunkMap,
    terrain: Option<&TerrainNoises>,
    x: i32,
    z: i32,
    y: i32,
) -> Option<Column> {
    let top = y + ABOVE;
    if chunks.is_chunk_loaded(global_block_to_chunk_pos(&IVec3::new(x, y, z))) {
        let trees = &content().trees;
        return (y - BELOW..=top).rev().find_map(|at| {
            let block = chunks.get_block(IVec3::new(x, at, z))?.id;
            let of_tree = trees
                .iter()
                .any(|tree| tree.log == block || tree.leaves == block);
            Some(Column {
                top: at,
                water: block.get_visibility() == BlockTransparency::Liquid,
                wooded: of_tree,
            })
        });
    }
    let terrain = terrain.filter(|terrain| !terrain.is_void())?;
    let shape = terrain.column_shape(x, z);
    let water = shape.height < SEA_LEVEL;
    let biome = terrain.biomes().get(shape.biome);
    let trees: f32 = biome
        .flora
        .trees
        .iter()
        .map(|(_, chance)| chance.at(shape.depth_in_biome))
        .sum();
    Some(Column {
        top: shape.height.max(SEA_LEVEL),
        water,
        wooded: !water && trees >= WOODED,
    })
}

/// The cell to walk to, on the ground of the nearest column `wanted` takes, more than `beyond`
/// blocks off: the nearest by the cost of the way there (`WATER_COST`), never through what is
/// not known.
pub fn nearest(
    chunks: &ChunkMap,
    terrain: Option<&TerrainNoises>,
    from: IVec3,
    beyond: i32,
    wanted: impl Fn(&Column) -> bool,
) -> Option<IVec3> {
    let reach = FAR / STEP;
    let origin = IVec2::new(from.x, from.z);
    let mut seen: HashMap<IVec2, Option<Column>> = HashMap::new();
    let mut read = |at: IVec2| -> Option<Column> {
        *seen.entry(at).or_insert_with(|| {
            let world = origin + at * STEP;
            column(chunks, terrain, world.x, world.y, from.y)
        })
    };
    let mut best: HashMap<IVec2, u32> = HashMap::new();
    let mut open = BinaryHeap::new();
    best.insert(IVec2::ZERO, 0);
    open.push(Reverse((0u32, 0i32, 0i32)));
    while let Some(Reverse((cost, x, z))) = open.pop() {
        let at = IVec2::new(x, z);
        if best.get(&at).is_some_and(|known| *known < cost) {
            continue;
        }
        let Some(here) = read(at) else { continue };
        let off = at * STEP;
        if off.length_squared() > beyond * beyond && wanted(&here) {
            let world = origin + off;
            return Some(IVec3::new(world.x, here.top + 1, world.y));
        }
        for dx in -1..=1 {
            for dz in -1..=1 {
                let next = at + IVec2::new(dx, dz);
                if (dx, dz) == (0, 0) || next.x.abs() > reach || next.y.abs() > reach {
                    continue;
                }
                let Some(there) = read(next) else { continue };
                let length = if dx != 0 && dz != 0 { 14 } else { 10 };
                let per = if there.water { WATER_COST } else { 1 };
                let cost = cost + length * per * STEP as u32 / 10;
                if best.get(&next).is_none_or(|known| cost < *known) {
                    best.insert(next, cost);
                    open.push(Reverse((cost, next.x, next.y)));
                }
            }
        }
    }
    None
}

/// Whether `block` is of a tree: what a body looks for on the horizon to gather it.
pub fn of_tree(block: BlockId) -> bool {
    content()
        .trees
        .iter()
        .any(|tree| tree.log == block || tree.leaves == block)
}

/// The tag of the biomes of the sea, whose floor reaches the shores.
const SEA: &str = "ocean";

/// Whether `block` is the ground of the biomes of the sea: found on the shores, by the water,
/// where a body looking for it on the horizon goes.
pub fn of_shore(block: BlockId) -> bool {
    content().biomes.iter().any(|biome| {
        biome.tags.iter().any(|tag| tag == SEA)
            && (biome.ground.surface == block || biome.ground.sub_surface == block)
    })
}
