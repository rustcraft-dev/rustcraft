//! The diving bell (`docs/rfcs/ship-modules.md`, Under the sea): a bell of iron open underneath,
//! three blocks a side, hung from a davit out of a boat's transom. Used, it goes down on its
//! cable to a block over the bottom under it (`MOST_DEPTH` at most); used again, it comes back
//! up. The air in it stays there whatever the depth (`air`): the holds of its vehicle count it
//! as sealed air (`holds`), so that a player who swims up into it breathes.
//!
//! The bell is in its vehicle's grid where it hangs, its cable a column of `CompanionLadder`
//! between the arm of its davit and the top of the bell: it holds the grid together, and a player
//! climbs it. The core of the davit keeps how far the bell is lowered in the bits of its `level`
//! a livery takes on the painted modules, and the next two (`DEPTH_BITS`).

use bevy::math::{IVec3, Vec3};

use super::modules::{self, Box3, Module};
use super::{Vehicle, VehicleId};
use crate::world::{BlockData, BlockId, ChunkMap};

/// The bits of the `level` of a davit's core that hold how many blocks its bell is lowered.
const DEPTH_BITS: u8 = 0b1_1111;
/// How far a bell goes down at most, in blocks: the length of its cable.
pub const MOST_DEPTH: i32 = 24;
/// How far the arm of the davit reaches out, where the cable hangs, in the module's `y`, clear
/// of a screw under the transom; how high it is over the deck, in its `z`. Raised, the bell's
/// crown is level with the deck and its wall in the water, where it weighs next to nothing.
const ARM: i32 = 3;
const ARM_HEIGHT: i32 = 2;

/// How many blocks the bell of the davit `block` is lowered: 0 raised.
pub fn depth_of(block: &BlockData) -> i32 {
    if block.id == BlockId::DivingBell {
        i32::from(block.level & DEPTH_BITS)
    } else {
        0
    }
}

/// The top of the bell lowered `depth` blocks, in the module's `z`.
fn top(depth: i32) -> i32 {
    -depth
}

/// The cells of the bell lowered `depth` blocks, in the module's axes: its crown, and its wall
/// two blocks high around the air under it (`walls`).
pub fn body(depth: i32) -> Vec<Box3> {
    let z = top(depth);
    let mut body = vec![([-1, ARM - 1, z], [1, ARM + 1, z])];
    body.extend(walls(depth));
    body
}

/// The cells of the wall of the bell lowered `depth` blocks: cast iron, which weighs it down
/// against the air it holds (`modules`), so that it hangs on its cable neither sinking nor
/// floating.
pub fn walls(depth: i32) -> Vec<Box3> {
    let z = top(depth);
    vec![
        ([-1, ARM - 1, z - 2], [1, ARM - 1, z - 1]),
        ([-1, ARM + 1, z - 2], [1, ARM + 1, z - 1]),
        ([-1, ARM, z - 2], [-1, ARM, z - 1]),
        ([1, ARM, z - 2], [1, ARM, z - 1]),
    ]
}

/// The cells of its cable, from under the arm down to the crown of the bell: a block of it
/// with the bell raised.
pub fn cable(depth: i32) -> Vec<Box3> {
    vec![([0, ARM, top(depth) + 1], [0, ARM, ARM_HEIGHT - 1])]
}

/// The air in the bell, under its crown.
fn inside(depth: i32) -> Box3 {
    let z = top(depth);
    ([0, ARM, z - 2], [0, ARM, z - 1])
}

/// The cells of air of the bells of `vehicle`, in its grid: the water that comes in under a bell
/// does not rise into them.
pub fn air(vehicle: &Vehicle) -> Vec<IVec3> {
    let mut cells = Vec::new();
    for (at, block) in vehicle.blocks() {
        if block.id != BlockId::DivingBell {
            continue;
        }
        let (lo, hi) = inside(depth_of(&block));
        let turn = modules::axes(&block);
        for z in lo[2]..=hi[2] {
            let local = Vec3::new(lo[0] as f32, lo[1] as f32, z as f32);
            let cell = at + (turn * local).round().as_ivec3();
            if vehicle.block(cell).is_none() {
                cells.push(cell);
            }
        }
    }
    cells
}

/// Why a bell does not move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BellRefusal {
    /// Too little water under it to go down in.
    NoWater,
    /// A block of its vehicle stands where it goes.
    InTheWay,
    /// Its davit is broken down (`modules::FAULT`).
    Broken,
    /// No such bell.
    Gone,
}

/// Lowers the bell whose davit's core is at `at` of the vehicle `id` of `world` to a block over
/// the bottom under it, or raises it: how many blocks it is lowered now.
pub fn swing(world: &mut ChunkMap, id: VehicleId, at: IVec3) -> Result<i32, BellRefusal> {
    let vehicle = world.vehicles().get(id).ok_or(BellRefusal::Gone)?;
    let core = *vehicle
        .block(at)
        .filter(|block| block.id == BlockId::DivingBell)
        .ok_or(BellRefusal::Gone)?;
    if modules::is_faulty(&core) {
        return Err(BellRefusal::Broken);
    }
    let depth = if depth_of(&core) > 0 {
        0
    } else {
        let water = water_under(world, vehicle, at, &core);
        // a block of water left between the rim and the bottom
        let depth = (water - 1).min(MOST_DEPTH);
        if depth < 2 {
            return Err(BellRefusal::NoWater);
        }
        depth
    };
    let turned = BlockData {
        level: (core.level & !DEPTH_BITS) | depth as u8,
        ..core
    };
    if !has_room(vehicle, at, &core, &turned) {
        return Err(BellRefusal::InTheWay);
    }
    let vehicle = world.vehicles_mut().get_mut(id).ok_or(BellRefusal::Gone)?;
    vehicle
        .set_block(at, Some(turned))
        .map_err(|_| BellRefusal::InTheWay)?;
    Ok(depth)
}

/// How many blocks of water of `world` there are under the rim of the bell of the davit `core`
/// at `at` of `vehicle`, raised, down to the bottom or the length of its cable.
fn water_under(world: &ChunkMap, vehicle: &Vehicle, at: IVec3, core: &BlockData) -> i32 {
    let (lo, _) = inside(0);
    let local = Vec3::new(lo[0] as f32, lo[1] as f32, (lo[2] - 1) as f32);
    let rim = at.as_vec3() + Vec3::splat(0.5) + modules::axes(core) * local;
    let under = vehicle.pose.to_world(rim);
    (0..=MOST_DEPTH + 1)
        .take_while(|down| {
            let cell = (under - Vec3::Y * *down as f32).floor().as_ivec3();
            world.get_block(cell).is_some_and(|b| b.id.is_watery())
        })
        .count() as i32
}

/// Whether the cells the bell takes as `to` are free of other blocks than its own as `from`.
fn has_room(vehicle: &Vehicle, at: IVec3, from: &BlockData, to: &BlockData) -> bool {
    let Some(module) = Module::of(to.id) else {
        return false;
    };
    let own = module.cells_at(at, from);
    module
        .cells_at(at, to)
        .into_iter()
        .all(|cell| own.contains(&cell) || vehicle.block(cell).is_none())
}
