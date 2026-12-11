//! The colour of the light of the blocks around the camera: crystals light the rock around them
//! in their own colour (`BlockProps::light_color`), lava in its red, and the others as a flame.
//!
//! The level of that light is worked out in each cell as the chunks are meshed (`lighting.rs`),
//! and packed in the vertices, which have no bit left for a colour. The colour is rather read by
//! the chunk shader in a coarse grid around the camera (`light_hue` in `chunk.wesl`): each cell
//! of the grid, `CELL` blocks wide, holds the mean colour of what shines around it, and how much
//! of the light there has a colour at all. Only the hue of a light already there changes, so
//! that a colour that leaks through a thin wall shows nowhere dark.

use std::collections::HashMap;

use bevy::prelude::*;
use shared::world::{BlockId, Chunk};
use shared::CHUNK_SIZE;

use crate::portal::PortalCamera;
use crate::state::GameState;
use crate::world::{BlockChanged, ChunkLoadEvent, ClientWorldMap};

/// The side of a cell of the grid, in blocks. Keep it in sync with `HUE_CELL` in `chunk.wesl`.
pub const CELL: i32 = 4;
/// How many cells the grid has along each axis, whole chunks. Keep it in sync with `HUE_GRID`.
pub const GRID: IVec3 = IVec3::new(32, 20, 32);
pub const CELLS: usize = (GRID.x * GRID.y * GRID.z) as usize;
const CELLS_OF_CHUNK: i32 = CHUNK_SIZE / CELL;
const CHUNKS: IVec3 = IVec3::new(
    GRID.x / CELLS_OF_CHUNK,
    GRID.y / CELLS_OF_CHUNK,
    GRID.z / CELLS_OF_CHUNK,
);
/// How many cells the colour of a light spreads to, one at each pass.
const SPREAD: usize = 3;
/// Over how many cells the colours fade out at the edge of the grid.
const EDGE: f32 = 3.0;
/// How much white is mixed in the colours, so that a coloured light still shows the colours of
/// what it lights.
const PALENESS: f32 = 0.16;
/// Frames between two changes of the grid: the chunks come in by the dozen.
const PACE: u32 = 8;

/// What shines in a cell: its colour, as much as it shines, and the same for what has none.
type Shine = Vec4;
/// What shines in each cell of a chunk, `None` where nothing does.
type ChunkShine = Option<Box<[Shine; CELLS_OF_CHUNK.pow(3) as usize]>>;

/// The grid, as the shader reads it.
#[derive(Resource)]
pub struct LightHues {
    /// The lowest block of the grid.
    pub corner: IVec3,
    /// The colour of each cell times how much of the light has one, in the low three bytes, and
    /// that share in the fourth (`unpack4x8unorm`): x first, then z, then y.
    pub cells: Vec<u32>,
    /// One more at each change.
    pub version: u32,
    /// Those of the grid, by their own place, those not loaded as if nothing shone in them.
    chunks: HashMap<IVec3, ChunkShine>,
    stale: bool,
    frames: u32,
}

impl Default for LightHues {
    fn default() -> Self {
        Self {
            corner: IVec3::ZERO,
            cells: vec![0; CELLS],
            version: 0,
            chunks: HashMap::new(),
            stale: true,
            frames: 0,
        }
    }
}

impl LightHues {
    /// The colour of the light around `at`, and how much of it has one.
    pub fn at(&self, at: Vec3) -> (Vec3, f32) {
        let cell = (at.floor().as_ivec3() - self.corner).div_euclid(IVec3::splat(CELL));
        if cell.cmplt(IVec3::ZERO).any() || cell.cmpge(GRID).any() {
            return (Vec3::ONE, 0.);
        }
        let [r, g, b, share] = self.cells[index(cell)]
            .to_le_bytes()
            .map(|c| f32::from(c) / 255.);
        (Vec3::new(r, g, b) / share.max(1. / 255.), share)
    }
}

fn index(cell: IVec3) -> usize {
    ((cell.y * GRID.z + cell.z) * GRID.x + cell.x) as usize
}

/// The colour of the light of `block`, linear, its brightest channel at 1; `None` as a flame.
pub fn light_color(block: BlockId) -> Option<Vec3> {
    let [r, g, b] = block.props().light_color?;
    let color = Color::srgb_u8(r, g, b).to_linear();
    let color = Vec3::new(color.red, color.green, color.blue);
    Some((color / color.max_element().max(1e-3)).lerp(Vec3::ONE, PALENESS))
}

/// What shines in each cell of `chunk`.
fn shine_of(chunk: &Chunk) -> ChunkShine {
    if !chunk.may_hold(|block| block.is_some_and(|block| block.id.light_emission() > 0)) {
        return None;
    }
    let mut cells = Box::new([Shine::ZERO; CELLS_OF_CHUNK.pow(3) as usize]);
    for (local, block) in chunk.iter() {
        let level = block.id.light_emission();
        if level == 0 {
            continue;
        }
        let weight = (f32::from(level) / 15.).powi(2);
        let at = local / CELL;
        let cell = &mut cells[((at.y * CELLS_OF_CHUNK + at.z) * CELLS_OF_CHUNK + at.x) as usize];
        *cell += match light_color(block.id) {
            // `w` is all the light, the colour that of the part that has one
            Some(color) => (color * weight).extend(weight),
            None => Vec4::ZERO.with_w(weight) * UNCOLOURED,
        };
    }
    // a lake of lava does not drown the crystals on its shore
    for cell in cells.iter_mut() {
        *cell /= 1. + cell.w * 0.25;
    }
    Some(cells)
}

/// The weight of a light without a colour against that of one that has.
const UNCOLOURED: f32 = 1.0;

/// `cells` each mixed with the two beside it along the axis of stride `stride` and length
/// `length`.
fn blur(cells: &[Vec4], stride: usize, length: usize) -> Vec<Vec4> {
    cells
        .iter()
        .enumerate()
        .map(|(i, cell)| {
            let along = i / stride % length;
            let mut sum = *cell * 0.5;
            if along > 0 {
                sum += cells[i - stride] * 0.25;
            }
            if along + 1 < length {
                sum += cells[i + stride] * 0.25;
            }
            sum
        })
        .collect()
}

/// Follows the camera and the blocks that shine around it.
#[allow(clippy::too_many_arguments)]
pub fn light_hues_system(
    world_map: Res<ClientWorldMap>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    mut loads: MessageReader<ChunkLoadEvent>,
    mut changes: MessageReader<BlockChanged>,
    mut hues: ResMut<LightHues>,
) {
    let hues = hues.bypass_change_detection();
    for load in loads.read() {
        let (ChunkLoadEvent::Loaded(chunk) | ChunkLoadEvent::Unloaded { chunk, .. }) = *load;
        // one out of the grid is read when it comes in it
        hues.stale |= hues.chunks.remove(&chunk).is_some();
    }
    for change in changes.read() {
        let shines = |block: &Option<shared::world::BlockData>| {
            block.is_some_and(|block| block.id.light_emission() > 0)
        };
        if shines(&change.before) || shines(&change.after) {
            let chunk = change.position.div_euclid(IVec3::splat(CHUNK_SIZE));
            hues.stale |= hues.chunks.remove(&chunk).is_some();
        }
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let chunk = (camera.translation() / CHUNK_SIZE as f32)
        .round()
        .as_ivec3();
    let corner = (chunk - CHUNKS / 2) * CHUNK_SIZE;
    hues.frames += 1;
    if corner == hues.corner && !hues.stale || hues.frames < PACE {
        return;
    }
    shared::perf_scope!("client.light_hues");
    hues.frames = 0;
    hues.stale = false;
    hues.corner = corner;
    let first = corner / CHUNK_SIZE;
    let mut known = std::mem::take(&mut hues.chunks);
    let blocks = &world_map.blocks;
    let mut cells = vec![Vec4::ZERO; CELLS];
    let mut any = false;
    for y in 0..CHUNKS.y {
        for z in 0..CHUNKS.z {
            for x in 0..CHUNKS.x {
                let at = IVec3::new(x, y, z);
                // past an edge of a round world, it is on another sheet
                let seam = blocks.globes().seam_of_chunk(first + at);
                let own = seam.map_or(first + at, |seam| seam.chunk(first + at));
                let shine = hues.chunks.entry(own).or_insert_with(|| {
                    known
                        .remove(&own)
                        .unwrap_or_else(|| blocks.chunk(own).and_then(shine_of))
                });
                let Some(shine) = shine else {
                    continue;
                };
                any = true;
                let side = CELLS_OF_CHUNK;
                for (i, cell) in shine.iter().enumerate() {
                    let i = i as i32;
                    let local = IVec3::new(i % side, i / (side * side), i / side % side);
                    let local = seam.map_or(local, |seam| {
                        let back = seam.inverse().cell(own * CHUNK_SIZE + local * CELL);
                        back.div_euclid(IVec3::splat(CELL)) - (first + at) * side
                    });
                    cells[index(at * side + local)] = *cell;
                }
            }
        }
    }
    if any {
        for _ in 0..SPREAD {
            cells = blur(&cells, 1, GRID.x as usize);
            cells = blur(&cells, GRID.x as usize, GRID.z as usize);
            cells = blur(&cells, (GRID.x * GRID.z) as usize, GRID.y as usize);
        }
    }
    let packed: Vec<u32> = cells
        .iter()
        .enumerate()
        .map(|(i, cell)| {
            let i = i as i32;
            let at = IVec3::new(i % GRID.x, i / (GRID.x * GRID.z), i / GRID.x % GRID.z);
            let edge = at.min(GRID - 1 - at).min_element() as f32 / EDGE;
            packed(*cell, edge.min(1.))
        })
        .collect();
    if packed != hues.cells || any {
        hues.cells = packed;
        hues.version = hues.version.wrapping_add(1);
    }
}

/// A cell as the shader reads it, its colour fading out by `edge`.
fn packed(shine: Shine, edge: f32) -> u32 {
    let color = shine.truncate();
    let coloured = color.max_element();
    if coloured <= 1e-5 {
        return 0;
    }
    // under a faint light too, whose level says how faint it is
    let share = edge * (coloured / shine.w.max(coloured)) * (coloured / 2e-3).min(1.);
    let rgb = (color / coloured * share * 255.).round();
    u32::from_le_bytes([
        rgb.x as u8,
        rgb.y as u8,
        rgb.z as u8,
        (share * 255.).round() as u8,
    ])
}

/// Keeps the grid, before the held lights write it in their buffer.
pub fn light_hues_plugin(app: &mut App) {
    app.init_resource::<LightHues>().add_systems(
        PostUpdate,
        light_hues_system
            .after(TransformSystems::Propagate)
            .before(super::held_lights::held_lights_system)
            .run_if(in_state(GameState::Game)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::{BlockData, BlockDirection};

    fn chunk_with(blocks: &[(IVec3, BlockId)]) -> Chunk {
        let mut chunk = Chunk::new();
        for (at, id) in blocks {
            chunk.set(*at, BlockData::new(*id, BlockDirection::Front));
        }
        chunk
    }

    #[test]
    fn a_chunk_without_a_light_keeps_nothing() {
        assert!(shine_of(&chunk_with(&[(IVec3::ONE, BlockId::Stone)])).is_none());
    }

    #[test]
    fn a_light_with_a_colour_gives_it_and_a_flame_leaves_the_light_as_it_is() {
        let crystal = shine_of(&chunk_with(&[(IVec3::ZERO, BlockId::Glowcrystal)])).unwrap();
        let [r, g, b, share] = packed(crystal[0], 1.).to_le_bytes();
        assert_eq!(share, u8::MAX);
        assert_eq!(r.max(g).max(b), u8::MAX, "its hue, not its brightness");
        assert!(g < b, "violet");
        let torch = shine_of(&chunk_with(&[(IVec3::ZERO, BlockId::Torch)])).unwrap();
        assert_eq!(packed(torch[0], 1.), 0);
    }
}
