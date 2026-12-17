//! The stern ramp of the big ships (`docs/rfcs/ship-modules.md`, Big ships): a hinge plate at the
//! deck's row aft of a transom and a flap on it. Raised, the flap stands over the plate as a door,
//! in the grid. Lowered, it lies out aft, from the top of the deck down onto what is under its
//! end (a quay, a beach), by as much as `MOST_DROP`: then it is not in the grid, but a plate of
//! the ship's body that the vehicles drive up and down (`server::vehicles::physics`), and the
//! client draws it at the same slope.
//!
//! Its core keeps the state in its `level`: `LOWERED`, and the drop of the flap's end under the
//! deck in quarters of a block in the bits a livery takes on the painted modules (a ramp is not
//! painted).

use std::f32::consts::FRAC_PI_2;

use bevy::math::{IVec3, Vec3};

use super::modules::{self, Module};
use super::{Vehicle, VehicleId};
use crate::world::{BlockData, BlockHitbox, BlockId, ChunkMap};

/// The bit of the `level` of a ramp's core that tells it is lowered.
pub const LOWERED: u8 = 1 << 3;
/// The bits that hold how far the end of its flap is under the deck, in quarters of a block.
const DROP_BITS: u8 = 0b111;
/// How far a flap drops at most, in quarters of a block: one lowered over deeper water hangs at
/// that slope.
const MOST_DROP: u8 = 7;
/// How long the flap is past its hinge, how wide, half of it, and how thick, in blocks.
pub const FLAP_LENGTH: f32 = 4.0;
pub const FLAP_HALF_WIDTH: f32 = 3.5;
pub const FLAP_THICKNESS: f32 = 0.25;

/// Whether `block` is a stern ramp lowered.
pub fn is_lowered(block: &BlockData) -> bool {
    block.id == BlockId::SternRamp && block.level & LOWERED != 0
}

/// How far under the deck the end of the flap of `block` is, in blocks: none raised.
pub fn drop_of(block: &BlockData) -> f32 {
    if is_lowered(block) {
        f32::from(block.level & DROP_BITS) / 4.0
    } else {
        0.0
    }
}

/// How far the flap of `block` is turned up from level about its hinge, in radians: straight up
/// raised, down to its quay lowered.
pub fn flap_angle(block: &BlockData) -> f32 {
    if is_lowered(block) {
        -(drop_of(block) / FLAP_LENGTH).asin()
    } else {
        FRAC_PI_2
    }
}

/// The flap of a ramp in its grid: its hinge, at the aft edge of the top of its plate, the way it
/// goes out along it, and the way the face it is driven on looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flap {
    pub hinge: Vec3,
    pub along: Vec3,
    pub up: Vec3,
}

/// The flap of the ramp whose core is `block` at `at` (`flap_angle`).
pub fn flap(at: IVec3, block: &BlockData) -> Flap {
    // its axes: `x` across, `y` aft out of the transom, `z` up
    let axes = modules::axes(block);
    let angle = flap_angle(block);
    Flap {
        hinge: at.as_vec3() + Vec3::splat(0.5) + axes * Vec3::new(0.0, 0.5, 0.5),
        along: axes * Vec3::new(0.0, angle.cos(), angle.sin()),
        up: axes * Vec3::new(0.0, -angle.sin(), angle.cos()),
    }
}

/// Why a ramp does not move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RampRefusal {
    /// Something stands where the raised flap goes.
    InTheWay,
    /// The ramp is broken down (`modules::FAULT`).
    Broken,
    /// No such ramp.
    Gone,
}

/// Lowers the ramp whose core is at `at` of the vehicle `id` of `world` onto what is under the
/// end of its flap, or raises it: whether it is lowered now.
pub fn swing(world: &mut ChunkMap, id: VehicleId, at: IVec3) -> Result<bool, RampRefusal> {
    let vehicle = world.vehicles().get(id).ok_or(RampRefusal::Gone)?;
    let core = *vehicle
        .block(at)
        .filter(|block| block.id == BlockId::SternRamp)
        .ok_or(RampRefusal::Gone)?;
    if modules::is_faulty(&core) {
        return Err(RampRefusal::Broken);
    }
    let turned = if is_lowered(&core) {
        let raised = BlockData {
            level: core.level & !(LOWERED | DROP_BITS),
            ..core
        };
        if !has_room(vehicle, at, &core, &raised) {
            return Err(RampRefusal::InTheWay);
        }
        raised
    } else {
        let drop = drop_onto(world, vehicle, at, &core);
        BlockData {
            level: (core.level & !DROP_BITS) | LOWERED | drop,
            ..core
        }
    };
    let vehicle = world.vehicles_mut().get_mut(id).ok_or(RampRefusal::Gone)?;
    vehicle
        .set_block(at, Some(turned))
        .map_err(|_| RampRefusal::InTheWay)?;
    Ok(is_lowered(&turned))
}

/// Whether the cells the ramp takes as `to` are free of other blocks than its own as `from`.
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

/// How far down the flap of the ramp `core` at `at` of `vehicle` goes to rest on the ground under
/// its end, in quarters of a block: the top of the highest block of `world` there, between the
/// deck and `MOST_DROP` under it; `MOST_DROP` over water or the void.
fn drop_onto(world: &ChunkMap, vehicle: &Vehicle, at: IVec3, core: &BlockData) -> u8 {
    let level = BlockData {
        level: (core.level & !DROP_BITS) | LOWERED,
        ..*core
    };
    let flap = flap(at, &level);
    let hinge = vehicle.pose.to_world(flap.hinge);
    let end = vehicle
        .pose
        .to_world(flap.hinge + flap.along * (FLAP_LENGTH - 0.25));
    let lowest = hinge.y - f32::from(MOST_DROP) / 4.0;
    let mut y = hinge.y.floor() as i32;
    while y as f32 + 1.0 > lowest {
        let cell = IVec3::new(end.x.floor() as i32, y, end.z.floor() as i32);
        let solid = world
            .get_block(cell)
            .is_some_and(|block| block.get_hitbox() != BlockHitbox::None);
        if solid {
            let drop = ((hinge.y - (y as f32 + 1.0)) * 4.0).round();
            return drop.clamp(0.0, f32::from(MOST_DROP)) as u8;
        }
        y -= 1;
    }
    MOST_DROP
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::parts::facing_block;
    use crate::vehicles::VehiclePose;
    use crate::world::BlockDirection;

    /// A hull section and the ramp out of its end, toward +Z, in a world with ground `quay`
    /// blocks under the deck's top behind it, if any.
    fn ship(quay: Option<i32>) -> (ChunkMap, VehicleId, IVec3) {
        let mut world =
            ChunkMap::with_loaded_region(IVec3::new(-16, -16, -16), IVec3::new(15, 15, 31));
        let hull = facing_block(BlockId::GreatHull, IVec3::Z);
        let ramp = facing_block(BlockId::SternRamp, IVec3::Z);
        let at = IVec3::new(0, 0, 4);
        let vehicle = Vehicle::from_blocks(
            [(IVec3::ZERO, hull), (at, ramp)],
            VehiclePose::at(Vec3::ZERO),
        );
        if let Some(under) = quay {
            // the deck's top is at 1: the quay's at 1 - under
            world.fill_box(
                IVec3::new(-8, -8, 5),
                IVec3::new(8, -under, 20),
                BlockId::Stone,
            );
        }
        let id = VehicleId(1);
        world.vehicles_mut().insert(id, vehicle);
        (world, id, at)
    }

    fn ramp(world: &ChunkMap, id: VehicleId, at: IVec3) -> BlockData {
        *world.vehicles().get(id).unwrap().block(at).unwrap()
    }

    /// The bugs caught: a ramp that does not come down to the quay under its end, that hangs
    /// over it or sinks into it, or that leaves its door standing in the grid once lowered.
    #[test]
    fn a_ramp_lowered_rests_its_end_on_the_quay_and_raised_stands_as_a_door() {
        for under in 0..=1 {
            let (mut world, id, at) = ship(Some(under));
            let before = world.vehicles().get(id).unwrap().len();
            assert_eq!(swing(&mut world, id, at), Ok(true));
            let block = ramp(&world, id, at);
            let flap = flap(at, &block);
            let end = flap.hinge + flap.along * FLAP_LENGTH;
            let quay = 1.0 - under as f32;
            assert!(
                (end.y - quay).abs() < 0.3,
                "its end at {end} on a quay at {quay}"
            );
            let lowered = world.vehicles().get(id).unwrap().len();
            assert!(lowered < before, "its door left the grid");
            assert_eq!(swing(&mut world, id, at), Ok(false));
            assert_eq!(world.vehicles().get(id).unwrap().len(), before);
            assert!(!is_lowered(&ramp(&world, id, at)));
        }
    }

    /// The bug caught: a ramp lowered over the water that stands level in the air, or one raised
    /// through a block that stands in its way.
    #[test]
    fn a_ramp_hangs_down_over_water_and_is_not_raised_through_a_block() {
        let (mut world, id, at) = ship(None);
        assert_eq!(swing(&mut world, id, at), Ok(true));
        assert!(flap_angle(&ramp(&world, id, at)) < -0.2, "it hangs down");
        let over = at + IVec3::Y * 2;
        let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
        let vehicle = world.vehicles_mut().get_mut(id).unwrap();
        vehicle.set_block(over, Some(stone)).unwrap();
        assert_eq!(swing(&mut world, id, at), Err(RampRefusal::InTheWay));
        assert!(is_lowered(&ramp(&world, id, at)));
        let vehicle = world.vehicles().get(id).unwrap();
        assert_eq!(
            vehicle.block(over).map(|block| block.id),
            Some(BlockId::Stone)
        );
    }
}
