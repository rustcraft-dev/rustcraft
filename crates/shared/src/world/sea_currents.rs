//! The currents of the open sea (`docs/rfcs/living-sea.md`, L14): wide, slow streams and
//! gyres that drift the swimmers, the boats and the things in the water a little, never faster
//! than `MAX_SPEED`, which a swimmer always beats. They are placed by the seed of the world alone,
//! a pure function of it and of the position, with no time and no randomness at run time, so that
//! the client (prediction, streaks) and the server find the very same currents. As the wind
//! rivers (`super::wind`), they are made of arithmetic only, no `sin` nor `exp`, which may round
//! differently on another machine.
//!
//! The flow is the curl of a smooth stream function, two octaves of value noise: it has no
//! sources nor sinks, so the water goes round in wide loops and long streams rather than
//! gathering anywhere. It is felt only in the sea (water whose surface is at the level of the
//! sea, open to the sky), fading in from `SHALLOW` to `OPEN` blocks of depth, so that it never
//! pulls at the beaches, and growing again to its whole strength in the deepest water, from
//! `DEEP` to `DEEPEST`, the trenches and the deep straits.

use bevy::math::{IVec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::world::{ChunkMap, SEA_LEVEL};

/// The fastest a current flows, in blocks per second.
pub const MAX_SPEED: f32 = 0.9;
/// How fast a current flows where its stream function is steepest on average, in blocks per
/// second: about half of it is below, a few spots reach `MAX_SPEED`.
const STRENGTH: f32 = 0.42;
/// The size of the gyres and of the eddies over them, in blocks, and how much the eddies add.
const GYRE: f32 = 360.0;
const EDDY: f32 = 96.0;
const EDDY_SHARE: f32 = 0.35;
/// The depths of water, in blocks, from which a current starts to be felt, is whole in the
/// open sea (`OPEN_SHARE` of its strength), and grows to its whole strength in the deepest
/// water.
pub const SHALLOW: i32 = 8;
pub const OPEN: i32 = 24;
pub const DEEP: i32 = 32;
pub const DEEPEST: i32 = 48;
const OPEN_SHARE: f32 = 0.7;
/// How far above a point the surface of its sea may be, in blocks.
const LOOK_UP: i32 = 128;

/// The currents of a world: the seed they are placed by. `ChunkMap::sea_currents`, set by the
/// server and the client from the world's seed when it has a sea (not in a void world).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SeaCurrents {
    seed: u32,
}

impl SeaCurrents {
    pub fn of(seed: u32) -> Self {
        Self { seed }
    }

    /// The flow of the deep sea at `(x, z)`, in blocks per second along the level, before the
    /// depth of the water weakens it: the curl of the stream function, at most `MAX_SPEED`.
    pub fn flow(&self, x: f32, z: f32) -> Vec2 {
        let (gx, gz) = gradient(self.seed, x / GYRE, z / GYRE);
        let (ex, ez) = gradient(self.seed ^ 0x9e37_79b9, x / EDDY, z / EDDY);
        // the stream function GYRE·n(x/GYRE) + EDDY_SHARE·EDDY·n(x/EDDY): its gradient is that of
        // each noise in its own units, and its curl has no divergence
        let (dx, dz) = (gx + EDDY_SHARE * ex, gz + EDDY_SHARE * ez);
        (Vec2::new(dz, -dx) * STRENGTH).clamp_length_max(MAX_SPEED)
    }

    /// The current felt at `at` in `world`, in blocks per second along the level: the flow by
    /// how deep the sea is there (`strength`); none out of the sea.
    pub fn at(&self, world: &ChunkMap, at: Vec3) -> Vec3 {
        match sea_column(world, at) {
            Some((_, depth)) => {
                let flow = self.flow(at.x, at.z) * strength(depth);
                Vec3::new(flow.x, 0.0, flow.y)
            }
            None => Vec3::ZERO,
        }
    }

    /// The surface of the sea over the column of `(x, z)`, looked for down from `from_y`, and the
    /// current there: for the streaks the client draws on it.
    pub fn on_surface(&self, world: &ChunkMap, x: f32, z: f32, from_y: f32) -> Option<(f32, Vec2)> {
        let start = IVec3::new(x.floor() as i32, from_y.floor() as i32, z.floor() as i32);
        let water = (0..8)
            .map(|down| start - IVec3::Y * down)
            .find(|&cell| watery(world, cell))?;
        let (surface, depth) = sea_column(world, water.as_vec3() + Vec3::splat(0.5))?;
        let flow = self.flow(x, z) * strength(depth);
        (flow != Vec2::ZERO).then_some((surface as f32, flow))
    }
}

/// How much of the flow the sea `depth` blocks deep carries: nothing to `SHALLOW`, `OPEN_SHARE`
/// from `OPEN`, all from `DEEPEST`, eased between.
pub fn strength(depth: i32) -> f32 {
    let ramp = |from: i32, to: i32| {
        let t = ((depth - from) as f32 / (to - from) as f32).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    ramp(SHALLOW, OPEN) * OPEN_SHARE + ramp(DEEP, DEEPEST) * (1.0 - OPEN_SHARE)
}

fn watery(world: &ChunkMap, cell: IVec3) -> bool {
    world
        .get_block(cell)
        .is_some_and(|block| block.id.is_watery())
}

/// The sea around `at`, if it is in it: the height of its surface (the first cell over the
/// water) and its depth under that surface, counted to `DEEPEST` at most. Water whose surface is
/// not at the level of the sea (a lake up a hill, a flooded cave) or is roofed over is no sea.
fn sea_column(world: &ChunkMap, at: Vec3) -> Option<(i32, i32)> {
    let cell = at.floor().as_ivec3();
    if !watery(world, cell) {
        return None;
    }
    let up = (1..=LOOK_UP).find(|&dy| !watery(world, cell + IVec3::Y * dy))?;
    let surface = cell.y + up;
    if !(SEA_LEVEL - 2..=SEA_LEVEL + 2).contains(&surface) {
        return None;
    }
    let over = IVec3::new(cell.x, surface, cell.z);
    if world
        .get_block(over)
        .is_some_and(|block| !matches!(block.id.get_hitbox(), crate::world::BlockHitbox::None))
    {
        return None;
    }
    let depth = (1..=DEEPEST)
        .find(|&down| !watery(world, over - IVec3::Y * down))
        .map_or(DEEPEST, |down| down - 1);
    Some((surface, depth))
}

/// The value noise of `seed` at `(x, z)` and its gradient, in the units of its lattice: a value
/// in [-1, 1] at each corner, eased between with the quintic fade, whose slope is known.
fn gradient(seed: u32, x: f32, z: f32) -> (f32, f32) {
    let (ix, iz) = (x.floor(), z.floor());
    let (fx, fz) = (x - ix, z - iz);
    let (ix, iz) = (ix as i32, iz as i32);
    let a = corner(seed, ix, iz);
    let b = corner(seed, ix + 1, iz);
    let c = corner(seed, ix, iz + 1);
    let d = corner(seed, ix + 1, iz + 1);
    let (u, v) = (fade(fx), fade(fz));
    let (du, dv) = (fade_slope(fx), fade_slope(fz));
    let k = a - b - c + d;
    (du * ((b - a) + k * v), dv * ((c - a) + k * u))
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn fade_slope(t: f32) -> f32 {
    30.0 * t * t * (t - 1.0) * (t - 1.0)
}

/// The value at a corner of the lattice, in [-1, 1].
fn corner(seed: u32, x: i32, z: i32) -> f32 {
    let mut h = seed ^ (x as u32).wrapping_mul(0x27d4_eb2d) ^ (z as u32).wrapping_mul(0x1656_67b1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    (h & 0xffff) as f32 / 32767.5 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::BlockId;

    /// A sea over a floor at `SEA_LEVEL - depth`, its surface at `SEA_LEVEL`, around the origin.
    fn sea(depth: i32) -> ChunkMap {
        let mut world = ChunkMap::with_loaded_region(
            IVec3::new(-8, SEA_LEVEL - DEEPEST - 8, -8),
            IVec3::new(8, SEA_LEVEL + 8, 8),
        );
        world.fill_box(
            IVec3::new(-8, SEA_LEVEL - depth - 2, -8),
            IVec3::new(8, SEA_LEVEL - depth - 1, 8),
            BlockId::Stone,
        );
        world.fill_box(
            IVec3::new(-8, SEA_LEVEL - depth, -8),
            IVec3::new(8, SEA_LEVEL - 1, 8),
            BlockId::Water,
        );
        world
    }

    fn samples() -> impl Iterator<Item = (f32, f32)> {
        (-40..40).flat_map(|i| (-40..40).map(move |j| (i as f32 * 37.3, j as f32 * 41.9)))
    }

    #[test]
    fn a_current_never_flows_faster_than_a_swimmer_beats() {
        let currents = SeaCurrents::of(42);
        let fastest = samples()
            .map(|(x, z)| currents.flow(x, z).length())
            .fold(0.0, f32::max);
        assert!(fastest <= MAX_SPEED + 1e-6, "{fastest}");
        // the slowest a player swims, walking in the water
        let walk =
            crate::players::constants::SPEED * crate::players::constants::WATER_SPEED_MULTIPLIER;
        assert!(MAX_SPEED < walk / 2.0);
    }

    #[test]
    fn the_currents_flow_somewhere_and_change_with_the_seed() {
        let (one, two) = (SeaCurrents::of(1), SeaCurrents::of(2));
        let moving = samples()
            .filter(|&(x, z)| one.flow(x, z).length() > MAX_SPEED / 4.0)
            .count();
        assert!(moving > samples().count() / 4, "{moving}");
        assert!(samples().any(|(x, z)| one.flow(x, z) != two.flow(x, z)));
        assert!(samples().all(|(x, z)| one.flow(x, z) == SeaCurrents::of(1).flow(x, z)));
    }

    #[test]
    fn the_flow_is_smooth_and_goes_round_without_gathering() {
        let currents = SeaCurrents::of(7);
        let step = 1.0;
        for (x, z) in samples().step_by(97) {
            let here = currents.flow(x, z);
            // a block away it has hardly changed
            assert!(here.distance(currents.flow(x + step, z)) < 0.05);
            // and no water gathers nor leaves: what flows in flows out
            let divergence = (currents.flow(x + step, z).x - currents.flow(x - step, z).x
                + currents.flow(x, z + step).y
                - currents.flow(x, z - step).y)
                / (2.0 * step);
            assert!(divergence.abs() < 2e-3, "{divergence} at {x} {z}");
        }
    }

    #[test]
    fn the_shallows_have_no_current_and_the_deep_sea_the_most() {
        assert_eq!(strength(0), 0.0);
        assert_eq!(strength(SHALLOW), 0.0);
        assert!(strength(OPEN) > strength(SHALLOW + 1));
        assert!(strength(DEEPEST) > strength(OPEN));
        assert!((0..=DEEPEST + 10).all(|depth| strength(depth) <= strength(depth + 1)));
        // in the world: a swimmer of the shallows feels nothing, one of the deep sea its flow
        let currents = SeaCurrents::of(42);
        let shallow = sea(SHALLOW);
        let deep = sea(DEEPEST);
        let near = Vec3::new(0.5, SEA_LEVEL as f32 - 1.5, 0.5);
        let flow = currents.flow(near.x, near.z);
        assert_eq!(currents.at(&shallow, near), Vec3::ZERO);
        let felt = currents.at(&deep, near);
        assert!((Vec2::new(felt.x, felt.z) - flow).length() < 1e-5);
    }

    #[test]
    fn no_current_out_of_the_sea() {
        let currents = SeaCurrents::of(42);
        let deep = sea(DEEPEST);
        // in the air over it
        assert_eq!(
            currents.at(&deep, Vec3::new(0.5, SEA_LEVEL as f32 + 1.5, 0.5)),
            Vec3::ZERO
        );
        // in a lake up a hill: water whose surface is far above the sea's
        let mut lake = ChunkMap::with_loaded_region(
            IVec3::new(-8, SEA_LEVEL, -8),
            IVec3::new(8, SEA_LEVEL + DEEPEST + 40, 8),
        );
        let top = SEA_LEVEL + DEEPEST + 30;
        lake.fill_box(
            IVec3::new(-8, top - DEEPEST, -8),
            IVec3::new(8, top - 1, 8),
            BlockId::Water,
        );
        assert_eq!(
            currents.at(&lake, Vec3::new(0.5, top as f32 - 1.5, 0.5)),
            Vec3::ZERO
        );
        // under a roof
        let mut roofed = sea(DEEPEST);
        roofed.fill_box(
            IVec3::new(-8, SEA_LEVEL, -8),
            IVec3::new(8, SEA_LEVEL, 8),
            BlockId::Stone,
        );
        assert_eq!(
            currents.at(&roofed, Vec3::new(0.5, SEA_LEVEL as f32 - 1.5, 0.5)),
            Vec3::ZERO
        );
    }
}
