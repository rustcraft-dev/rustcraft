//! The water under the boats: where the top of the water is under or around a place
//! (`water_top`), and how open it is (`openness`), for the trades that want the sea and not a
//! lake (`trawl`). The swell they float on is the living sea's (`crate::sea`, `docs/rfcs/
//! living-sea.md` S2), the one the sea sheet draws: `surface` reads it over a place of the world.
//!
//! A boat floats on the swell because its buoyancy reads the height of the surface over each of
//! its cells (`server::vehicles::forces`): a boat shorter than the waves rides each of them, and
//! pitches and rolls with their slopes; a long ship spans several, whose rises and falls cancel
//! out along its hull, and barely moves.

use bevy::math::{IVec2, IVec3, Vec2, Vec3, Vec3Swizzles};

use crate::sea::{self, Swell};
use crate::world::ChunkMap;

/// The depth of water under the surface, in blocks, under which the water is not open at all
/// (`openness`), and from which it is wholly.
pub const SHALLOW: f32 = 2.0;
pub const OPEN: f32 = 10.0;
/// How far around a place the water is sounded for its openness (`openness`), in blocks: a basin
/// or a lake narrower than this is open in part only, a pond not at all.
pub const FETCH: f32 = 24.0;

/// The skin of the sea over `at` at `seconds` of the swell's loop (`sea::swell_seconds`) under
/// the wind `wind` (`sea::wind_of`), and the depth of the sea there: `None` off the open sea
/// (`sea::sea_depth`), whose water does not swell.
pub fn surface(world: &ChunkMap, at: Vec3, seconds: f32, wind: f32) -> Option<(Swell, f32)> {
    let depth = sea::sea_depth(world, at.xz().floor().as_ivec2())?;
    Some((sea::surface(at.x, at.z, seconds, wind, depth), depth))
}

/// Whether the world cell `cell` holds water: water, or a plant of the sea floor in it.
pub(super) fn is_water(world: &ChunkMap, cell: IVec3) -> bool {
    world
        .get_block(cell)
        .is_some_and(|block| block.id.is_watery())
}

/// The top cell of the water under or around `at`, looked for within `reach` blocks up and
/// down: the cell of water with no water over it. `None` when there is no water there, or when
/// it is deeper than that under `at`.
pub fn water_top(world: &ChunkMap, at: Vec3, reach: i32) -> Option<IVec3> {
    let cell = at.floor().as_ivec3();
    if !is_water(world, cell) {
        let below = (1..=reach)
            .map(|down| cell - IVec3::Y * down)
            .find(|below| world.get_block(*below).is_some())?;
        if !is_water(world, below) {
            return None;
        }
        return Some(below);
    }
    let top = climb(world, cell, reach);
    (!is_water(world, top + IVec3::Y)).then_some(top)
}

/// The cell of water reached from `cell` up through the water, `reach` blocks at most.
pub(super) fn climb(world: &ChunkMap, cell: IVec3, reach: i32) -> IVec3 {
    let up = (1..=reach)
        .take_while(|up| is_water(world, cell + IVec3::Y * *up))
        .count();
    cell + IVec3::Y * up as i32
}

/// How many blocks of water there are in the column `column` from the height `top` down, up to
/// `most`.
pub(super) fn depth(world: &ChunkMap, column: IVec2, top: i32, most: i32) -> f32 {
    (0..most)
        .take_while(|down| is_water(world, IVec3::new(column.x, top - down, column.y)))
        .count() as f32
}

/// How open water `depth` blocks deep is, from 0 to 1.
fn shoaling(depth: f32) -> f32 {
    sea::smoothstep(SHALLOW, OPEN, depth)
}

/// How open the water at `at` is, from 0 to 1: how deep it is there and all around within
/// `FETCH`, so that the open sea is wholly, a lake or a basin in part, and a pond, a river or
/// the shallows near a shore not at all. 0 with no water under `at` within a few blocks.
pub fn openness(world: &ChunkMap, at: Vec3) -> f32 {
    let Some(top) = water_top(world, at, 4) else {
        return 0.0;
    };
    let centre = IVec2::new(top.x, top.z);
    let most = OPEN.ceil() as i32;
    let here = shoaling(depth(world, centre, top.y, most));
    if here <= 0.0 {
        return 0.0;
    }
    let around: f32 = (0..8)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::FRAC_PI_4;
            let offset = Vec2::from_angle(angle) * FETCH;
            let column = centre + offset.round().as_ivec2();
            shoaling(depth(world, column, top.y, most))
        })
        .sum();
    here * (here + around) / 9.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::BlockId;

    fn water(chunks: &mut ChunkMap, lo: IVec3, hi: IVec3) {
        chunks.fill_box(lo, hi, BlockId::Water);
    }

    /// The bug caught: a pond or the shallows taken for the open sea, or the open sea for a pond.
    #[test]
    fn the_open_sea_swells_a_pond_does_not_and_a_basin_a_little() {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-96, -32, -96), IVec3::new(95, 31, 95));
        chunks.fill_box(
            IVec3::new(-96, -24, -96),
            IVec3::new(95, -1, 95),
            BlockId::Stone,
        );
        // the open sea, deep and wide, to the west
        let sea_floor = -(OPEN as i32) - 4;
        water(
            &mut chunks,
            IVec3::new(-96, sea_floor, -96),
            IVec3::new(-1, -1, 95),
        );
        // a pond, two blocks deep, and a deep basin, narrower than the fetch, to the east
        water(
            &mut chunks,
            IVec3::new(20, -2, -40),
            IVec3::new(26, -1, -34),
        );
        chunks.fill_box(
            IVec3::new(30, -12, 10),
            IVec3::new(45, -1, 25),
            BlockId::Water,
        );
        let at = |x: f32, z: f32| Vec3::new(x, -0.1, z);
        let open = openness(&chunks, at(-48.0, 0.0));
        let pond = openness(&chunks, at(23.0, -37.0));
        let basin = openness(&chunks, at(37.0, 17.0));
        let land = openness(&chunks, Vec3::new(60.0, 1.0, 60.0));
        assert!(open > 0.99, "{open}");
        assert_eq!(pond, 0.0);
        assert_eq!(land, 0.0);
        assert!(0.0 < basin && basin < open * 0.5, "{basin}");
    }
}
