//! The submarines (`docs/rfcs/ship-modules.md`, Under the sea): what the server's forces and the
//! client's drawing share of them.
//!
//! - **Ballast**: the cells of its ballast tanks (`BlockId::BallastTank`) take the sea in, a block
//!   of water a cell, as the pilot floods them (Sneak) and blow it out as the pilot rises (Jump):
//!   `Vehicle::ballast` is how full they are. Full, a submarine is heavier than the water it
//!   displaces and dives; empty, it floats. Let go under the surface, it keeps its depth (`trim`):
//!   its tanks go to the fill that makes it as heavy as the water it displaces, and its planes
//!   (a push of a share of its tanks at most) hold it at the height it was let go at.
//! - **Hatch**: the hatch of a conning tower (`HATCH_OPEN` in its core's `level`) opens in its
//!   deck, over the ladder down into the room. It does not open under the water, and its tanks do
//!   not flood while it is open.
//! - **Searchlight**: it shines ahead of it while its boat is under way, unless switched off
//!   (`LAMP_OFF`).

use bevy::math::{IVec3, Vec3};

use super::modules::{axes, Module};
use super::{Vehicle, VehicleId};
use crate::world::liquid::{eye_in_liquid, liquid_height, surface_height};
use crate::world::{BlockData, BlockId, ChunkMap};

/// The bit of the `level` of a conning tower's core that tells its hatch is open.
pub const HATCH_OPEN: u8 = 1 << 3;
/// The bit of the `level` of a searchlight that tells it is switched off.
pub const LAMP_OFF: u8 = 1 << 3;
/// The hatch of a conning tower in its module's axes: in its deck, aft of the sail, to a side.
const HATCH: IVec3 = IVec3::new(-1, 2, 0);
/// How much of its tanks a submarine floods or blows a second, at full key.
pub const FLOOD_RATE: f32 = 0.12;
/// The most its planes push to hold its depth, as a share of the weight of its tanks full; how
/// stiffly they bring it back to its depth, a second squared, and how hard they damp its climb,
/// a second.
const TRIM_SHARE: f32 = 0.35;
const TRIM_STIFFNESS: f32 = 0.6;
const TRIM_DAMPING: f32 = 1.6;
/// How much faster than a key the trim floods or blows its tanks toward the neutral fill.
const TRIM_PACE: f32 = 2.0;
/// How much of a key is no key.
const DEAD_KEY: f32 = 0.1;
/// How far up the water is looked through for its surface, in blocks.
const DEPTH_REACH: i32 = 128;

/// The ballast tanks of a grid: the water they hold full, in blocks, and its centre, in grid
/// coordinates. A capacity of 0 without any.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tanks {
    pub capacity: f32,
    pub centre: Vec3,
}

impl Tanks {
    /// The tanks among `blocks`: each cell of a ballast tank holds a block of water.
    pub fn of(blocks: impl IntoIterator<Item = (IVec3, BlockData)>) -> Self {
        let (mut capacity, mut sum) = (0.0, Vec3::ZERO);
        for (at, block) in blocks {
            if block.id != BlockId::BallastTank {
                continue;
            }
            let Some(module) = Module::of(block.id) else {
                continue;
            };
            for cell in module.cells_at(at, &block) {
                capacity += 1.0;
                sum += cell.as_vec3() + Vec3::splat(0.5);
            }
        }
        Self {
            capacity,
            centre: if capacity > 0.0 {
                sum / capacity
            } else {
                Vec3::ZERO
            },
        }
    }
}

/// Whether `vehicle` has ballast tanks.
pub fn has_tanks(vehicle: &Vehicle) -> bool {
    vehicle
        .blocks()
        .any(|(_, block)| block.id == BlockId::BallastTank)
}

/// The cell of the hatch of the conning tower whose core is `block` at `at`, in the grid.
pub fn hatch_cell(at: IVec3, block: &BlockData) -> IVec3 {
    at + (axes(block) * HATCH.as_vec3()).round().as_ivec3()
}

/// Whether the conning tower `block` has its hatch open.
pub fn is_open(block: &BlockData) -> bool {
    block.id == BlockId::ConningTower && block.level & HATCH_OPEN != 0
}

/// The cell of the hatch of the conning tower `block` at `at`, if it is open.
pub fn open_hatch(at: IVec3, block: &BlockData) -> Option<IVec3> {
    is_open(block).then(|| hatch_cell(at, block))
}

/// Whether a hatch of `vehicle` is open.
pub fn hatch_open(vehicle: &Vehicle) -> bool {
    vehicle.blocks().any(|(_, block)| is_open(&block))
}

/// Why a hatch does not open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatchRefusal {
    /// The sea is over it.
    UnderWater,
    /// Its conning tower is broken down (`modules::FAULT`).
    Broken,
    /// No such conning tower.
    Gone,
}

/// Opens the hatch of the conning tower whose core is at `at` of the vehicle `id` of `world`, or
/// shuts it: whether it is open now. It does not open with the sea over it.
pub fn swing_hatch(world: &mut ChunkMap, id: VehicleId, at: IVec3) -> Result<bool, HatchRefusal> {
    let vehicle = world.vehicles().get(id).ok_or(HatchRefusal::Gone)?;
    let core = *vehicle
        .block(at)
        .filter(|block| block.id == BlockId::ConningTower)
        .ok_or(HatchRefusal::Gone)?;
    if super::modules::is_faulty(&core) {
        return Err(HatchRefusal::Broken);
    }
    let hatch = hatch_cell(at, &core);
    let open = !is_open(&core);
    if open && sea_over(world, vehicle, hatch) {
        return Err(HatchRefusal::UnderWater);
    }
    let turned = BlockData {
        level: core.level ^ HATCH_OPEN,
        ..core
    };
    let filling = if open {
        BlockId::CompanionLadder
    } else {
        BlockId::ModuleFrame
    };
    let vehicle = world.vehicles_mut().get_mut(id).ok_or(HatchRefusal::Gone)?;
    vehicle.grid.set_block(at, turned);
    let lid = BlockData {
        id: filling,
        ..*vehicle.block(hatch).ok_or(HatchRefusal::Gone)?
    };
    vehicle.grid.set_block(hatch, lid);
    vehicle.take_in_edits();
    Ok(open)
}

/// Whether the sea of `world` is over the cell `hatch` of `vehicle`: at the top of its deck.
pub fn sea_over(world: &ChunkMap, vehicle: &Vehicle, hatch: IVec3) -> bool {
    let over = vehicle
        .pose
        .to_world(hatch.as_vec3() + Vec3::new(0.5, 1.05, 0.5));
    eye_in_liquid(world, over)
}

/// Whether the searchlight `block` is switched on.
pub fn is_lit(block: &BlockData) -> bool {
    block.id == BlockId::Searchlight && block.level & LAMP_OFF == 0
}

/// Switches the searchlight at `at` of the vehicle `id` of `world` on or off: whether it is on
/// now. None when there is no such searchlight.
pub fn switch_lamp(world: &mut ChunkMap, id: VehicleId, at: IVec3) -> Option<bool> {
    let vehicle = world.vehicles_mut().get_mut(id)?;
    let lamp = *vehicle
        .block(at)
        .filter(|block| block.id == BlockId::Searchlight)?;
    let switched = BlockData {
        level: lamp.level ^ LAMP_OFF,
        ..lamp
    };
    vehicle.grid.set_block(at, switched);
    vehicle.take_in_edits();
    Some(is_lit(&switched))
}

/// How deep `at` is under the surface of the water of `world`, in blocks: none out of the water.
pub fn depth_at(world: &ChunkMap, at: Vec3) -> Option<f32> {
    let watery = |cell: IVec3| world.get_block(cell).is_some_and(|b| b.id.is_watery());
    let mut top = at.floor().as_ivec3();
    if !watery(top) {
        return None;
    }
    for _ in 0..DEPTH_REACH {
        if !watery(top + IVec3::Y) {
            break;
        }
        top += IVec3::Y;
    }
    let surface = top.y as f32 + liquid_height(world, top).unwrap_or(surface_height(0));
    Some((surface - at.y).max(0.0))
}

/// What the trim of a submarine reads at a step: its pilot's `rise` (Sneak floods, Jump blows),
/// whether its tanks may take the sea in (they are in it, and its hatches are shut), whether
/// it is wholly under the surface, its height along the world's up and how fast it climbs, and
/// the fill of its tanks at which it weighs what the water it displaces weighs once under.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub rise: f32,
    pub may_flood: bool,
    pub under: bool,
    pub height: f32,
    pub climb: f32,
    pub neutral: f32,
}

/// One step of `seconds` of the ballast of a submarine whose tanks are `fill` full, holding the
/// height `hold` if any: its fill and the height it holds after. A key floods or blows its tanks
/// and lets go of its depth; let go under the surface, it holds the height it is at, its tanks
/// going toward the neutral fill. At the surface its tanks stay as they are.
pub fn trim(fill: f32, hold: Option<f32>, reading: Reading, seconds: f32) -> (f32, Option<f32>) {
    let step = FLOOD_RATE * seconds;
    if reading.rise < -DEAD_KEY {
        let flooded = if reading.may_flood {
            fill + step * -reading.rise
        } else {
            fill
        };
        return (flooded.clamp(0.0, 1.0), None);
    }
    if reading.rise > DEAD_KEY {
        return ((fill - step * reading.rise).clamp(0.0, 1.0), None);
    }
    if !reading.under || fill <= 0.0 {
        return (fill, None);
    }
    let wanted = reading.neutral.clamp(0.0, 1.0);
    let wanted = if reading.may_flood {
        wanted
    } else {
        wanted.min(fill)
    };
    let pace = step * TRIM_PACE;
    let fill = fill + (wanted - fill).clamp(-pace, pace);
    (fill, Some(hold.unwrap_or(reading.height)))
}

/// The push of the planes of a submarine holding the height `hold`, at `height` and climbing at
/// `climb`: up along the world's up, for a body of `mass` whose tanks hold `capacity` blocks of
/// water, under a gravity of `g`. As much as brings it back to its height without overshooting
/// it, up to a share of the weight of its tanks.
pub fn planes(hold: f32, height: f32, climb: f32, mass: f32, capacity: f32, g: f32) -> f32 {
    let wanted = (hold - height) * TRIM_STIFFNESS - climb * TRIM_DAMPING;
    let most = TRIM_SHARE * capacity * g;
    (wanted * mass).clamp(-most, most)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(rise: f32, under: bool) -> Reading {
        Reading {
            rise,
            may_flood: true,
            under,
            height: 10.0,
            climb: 0.0,
            neutral: 0.5,
        }
    }

    #[test]
    fn sneak_floods_the_tanks_jump_blows_them_and_both_let_go_of_the_depth() {
        let (flooded, hold) = trim(0.3, Some(4.0), reading(-1.0, true), 1.0);
        assert!(flooded > 0.3 && hold.is_none());
        let (blown, hold) = trim(0.3, Some(4.0), reading(1.0, true), 1.0);
        assert!(blown < 0.3 && hold.is_none());
        let (shut, _) = trim(
            0.3,
            None,
            Reading {
                may_flood: false,
                ..reading(-1.0, true)
            },
            1.0,
        );
        assert_eq!(shut, 0.3, "a hatch open: no sea comes in");
    }

    #[test]
    fn let_go_under_the_surface_it_holds_its_height_and_trims_toward_neutral() {
        let mut fill = 0.9;
        let mut hold = None;
        for _ in 0..200 {
            (fill, hold) = trim(fill, hold, reading(0.0, true), 0.05);
        }
        assert_eq!(hold, Some(10.0));
        assert!((fill - 0.5).abs() < 1e-3, "{fill}");
        // at the surface, its tanks stay as they are
        let (still, hold) = trim(0.9, None, reading(0.0, false), 1.0);
        assert_eq!((still, hold), (0.9, None));
    }

    #[test]
    fn the_planes_push_back_toward_the_depth_held_and_against_the_climb() {
        assert!(planes(10.0, 8.0, 0.0, 100.0, 50.0, 30.0) > 0.0, "too deep");
        assert!(planes(10.0, 12.0, 0.0, 100.0, 50.0, 30.0) < 0.0, "too high");
        assert!(planes(10.0, 10.0, 1.0, 100.0, 50.0, 30.0) < 0.0, "rising");
        let most = planes(10.0, -1000.0, 0.0, 100.0, 50.0, 30.0);
        assert!(most < 50.0 * 30.0, "bounded: {most}");
    }
}
