//! What a vehicle stands of a shock (`docs/rfcs/vehicles.md`, Damage). The shock of a crash is
//! the speed it took from the vehicle, in blocks per second: never more than it went at. The
//! server breaks by it (`server::vehicles::crash`), and the clients show and fear it.

use super::{parts, parts::PartKind, Vehicle};
use crate::world::BlockId;

/// A shock up to this does nothing: a landing, a bump.
pub const SAFE: f32 = 12.0;
/// What a block stands beyond `SAFE`, per point of its hardness.
const PER_HARDNESS: f32 = 4.0;
/// The share of what it stands from which a module breaks down, before it comes off.
pub const FAULTS_FROM: f32 = 0.6;
/// How many times what it stands bursts a module into plates, rather than taking it off whole.
pub const BURSTS_FROM: f32 = 2.0;
/// From this shock a tank touched blows up with its ergol, and the ground is dug.
pub const BLOWS_FROM: f32 = 35.0;
/// What its landing legs take of a shock, when it comes down on them.
pub const LEGS_TAKE: f32 = 8.0;
/// The shock from which those aboard are hurt, and the health they lose per point beyond: one of
/// 50 kills a player.
const CREW_SAFE: f32 = 16.0;
const CREW_HURT: f32 = 0.6;

/// The shock that takes off a part of a vehicle whose hardness is `hardness`.
pub fn stands(hardness: f32) -> f32 {
    SAFE + PER_HARDNESS * hardness
}

/// The health a shock takes from each player aboard.
pub fn crew_damage(shock: f32) -> u32 {
    ((shock - CREW_SAFE) * CREW_HURT).max(0.0) as u32
}

/// Whether `vehicle` is the wreck of another, or a part cut off one: it has no Core and no helm,
/// nor a bogie, as the coaches of a train.
pub fn is_wreck(vehicle: &Vehicle) -> bool {
    !vehicle.blocks().any(|(_, block)| {
        matches!(
            parts::PartKind::of(block.id),
            Some(PartKind::Core | PartKind::Helm)
        ) || block.id == BlockId::Bogie
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::players::game_mode::MAX_HEALTH;
    use crate::vehicles::VehiclePose;
    use crate::world::{BlockData, BlockDirection};
    use bevy::math::IVec3;

    #[test]
    fn a_coach_without_a_helm_is_no_wreck() {
        let of = |id| {
            let block = BlockData::new(id, BlockDirection::Front);
            Vehicle::from_blocks([(IVec3::ZERO, block)], VehiclePose::default())
        };
        assert!(!is_wreck(&of(BlockId::Bogie)));
        assert!(is_wreck(&of(BlockId::OakPlanks)));
    }

    #[test]
    fn a_crew_is_unhurt_by_what_breaks_nothing_and_dies_before_the_fastest_crash() {
        assert_eq!(crew_damage(SAFE), 0);
        assert!(crew_damage(30.0) > 0 && crew_damage(30.0) < MAX_HEALTH);
        assert!(crew_damage(crate::vehicles::MAX_VEHICLE_SPEED) >= MAX_HEALTH);
    }
}
