//! What the HUD asks, in each frame, of the parts of the vehicle at the helm: whether it has jets,
//! wheels, ballast tanks, motors, tanks of ergol, a burner. Each answer walks every block of the
//! vehicle, and the line of the driver, the flight panel, its ribbon and the cockpit asked them
//! several times a frame: they are read once for each version of its blocks (`Vehicle::revision`),
//! as the schematic and the wind rose read theirs.

use bevy::prelude::*;
use shared::vehicles::parts::PartKind;
use shared::vehicles::{ergol, fuel, submarine, Vehicle, VehicleId};
use shared::world::BlockId;

use crate::ui::hud::flight::has_jets;

/// The parts of a vehicle the HUD asks about: they depend on its blocks only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parts {
    /// `has_jets`: it flies as a ship, with its own panel.
    pub jets: bool,
    /// It has a wheel, so that a hull on the ground drags it.
    pub wheels: bool,
    /// `submarine::has_tanks`: it dives.
    pub ballast: bool,
    /// It has an electric motor or a part fed with power, which lack power while the vehicle is
    /// not `powered` (`lacks_power`).
    pub fed: bool,
    /// `ergol::capacity`.
    pub ergol_capacity: f32,
    /// `fuel::burns_fuel`.
    pub burner: bool,
}

impl Parts {
    /// Reads the parts of `vehicle` from its blocks.
    pub fn of(vehicle: &Vehicle) -> Self {
        Self {
            jets: has_jets(vehicle),
            wheels: vehicle
                .blocks()
                .any(|(_, block)| block.id == BlockId::VehicleWheel),
            ballast: submarine::has_tanks(vehicle),
            fed: vehicle.blocks().any(|(_, block)| {
                PartKind::of(block.id).is_some_and(|kind| kind == PartKind::Motor || kind.is_fed())
            }),
            ergol_capacity: ergol::capacity(vehicle),
            burner: fuel::burns_fuel(vehicle),
        }
    }

    /// Whether its electric motors and the parts fed with power got less than half of what they
    /// asked at the last world tick (`Vehicle::powered`).
    pub fn lacks_power(&self, vehicle: &Vehicle) -> bool {
        !vehicle.powered && self.fed
    }
}

/// The parts of the last vehicle asked about, with its id, the version of its blocks and their
/// count, which tell when they must be read again.
#[derive(Resource, Default)]
pub struct HelmParts(Option<((VehicleId, u64, usize), Parts)>);

impl HelmParts {
    /// The parts of `vehicle`, whose id is `id`, read again only when its blocks changed.
    pub fn of(&mut self, id: VehicleId, vehicle: &Vehicle) -> Parts {
        let key = (id, vehicle.revision(), vehicle.len());
        match self.0 {
            Some((known, parts)) if known == key => parts,
            _ => {
                let parts = Parts::of(vehicle);
                self.0 = Some((key, parts));
                parts
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::vehicles::VehiclePose;
    use shared::world::{BlockData, BlockDirection};

    /// The bug caught: a vehicle built on after its parts were read keeps the answers of its
    /// old blocks, and the driver is never told of the wheel or the motor put on.
    #[test]
    fn the_parts_are_read_again_once_a_block_is_put_on() {
        let mut vehicle = Vehicle::new(VehiclePose::default());
        let mut parts = HelmParts::default();
        let id = VehicleId(1);
        assert_eq!(parts.of(id, &vehicle), Parts::of(&vehicle));
        for block in [BlockId::VehicleWheel, BlockId::ElectricMotor] {
            let cell = IVec3::new(vehicle.len() as i32, 0, 0);
            vehicle
                .set_block(cell, Some(BlockData::new(block, BlockDirection::Front)))
                .unwrap();
            assert_eq!(parts.of(id, &vehicle), Parts::of(&vehicle));
        }
        assert!(parts.of(id, &vehicle).wheels && parts.of(id, &vehicle).fed);
    }
}
