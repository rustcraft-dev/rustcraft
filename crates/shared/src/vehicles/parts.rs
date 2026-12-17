//! The blocks of a vehicle that put forces on it (`docs/rfcs/vehicles.md`, Parts and
//! channels), and which way each faces.
//!
//! A part faces one of six ways: its block's `BlockDirection` for the four sides, or the bits
//! `FACING_UP` and `FACING_DOWN` of its `level`. A part placed against a block faces away from
//! it: a propeller put on a stern faces back.

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};

use super::modules::Module;
use crate::world::{BlockData, BlockDirection, BlockId};

/// The bit of a part's `level` that turns it to face up.
pub const FACING_UP: u8 = 1 << 6;
/// The bit of a part's `level` that turns it to face down.
pub const FACING_DOWN: u8 = 1 << 7;

/// What a block does for its vehicle.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PartKind {
    Core,
    Helm,
    Engine,
    Propeller,
    Wheel,
    Wing,
    Flap,
    Balloon,
    Thruster,
    Gyroscope,
    /// A rocket nozzle: a thruster burning ergol, in any air (`docs/rfcs/space-living.md`, 5.2).
    Nozzle,
    /// A maneuvering thruster: a small nozzle, put on a ship's sides to push it every way.
    Maneuvering,
    /// An ergol tank (`ergol`).
    Tank,
    /// The magnetic landing gear: anchors its vehicle where it touches a block, at rest.
    Gear,
    Parachute,
    /// An electric motor: an engine run by its vehicle's power networks, which burns nothing
    /// (`docs/rfcs/electricity-aboard.md`, A9).
    Motor,
    /// An ion thruster: a thruster run by its vehicle's power networks, in any air and in the
    /// Void, burning nothing (`docs/rfcs/electricity-aboard.md`, A10).
    IonThruster,
    /// A ship plug: plugged while its vehicle rests with its front against a shore socket
    /// (`docs/rfcs/electricity-aboard.md`, A11).
    Plug,
    /// The big engines (`modules`): they burn ergol, which their pumps take to the fire on the
    /// power of the vehicle's networks. Without the one or the other, they push nothing.
    HeavyEngine,
    MainEngine,
    /// The ion drive (`modules`): an ion thruster of 27 blocks.
    IonDrive,
    /// The nuclear engine (`modules`): a big engine that burns little ergol and heats its ship.
    NuclearEngine,
    /// A solid booster (`modules`, `stages`): it pushes once lit, until it is burnt out.
    Booster,
    /// What cuts a ship in two when a stage is dropped (`stages`).
    Decoupler,
    /// A docking port (`modules`).
    Dock,
    /// A panel that cools its ship.
    Radiator,
    /// A landing leg (`modules`): its foot anchors its vehicle as the landing gear does.
    Leg,
    /// A maneuvering ring (`modules`): it pushes all six ways, on the power of its vehicle's
    /// networks.
    Ring,
    /// A connector (`modules`, `links`).
    Connector,
    /// An outboard motor (`modules`, `naval`): an engine and its propeller in one, on the fuel of
    /// its vehicle, which swivels with `turn` to steer.
    Outboard,
    /// A ship's screw (`modules`, `naval`): a propeller the engines aboard drive, and the rudder
    /// behind it, which `turn` swings.
    Screw,
    /// A mast and its sail (`modules`, `naval`): the wind drives it, as much as it is set.
    Sail,
    /// A module that only faces a way: a section, a nose, a wing.
    Frame,
}

impl PartKind {
    /// The part a block is, none for an ordinary block.
    pub fn of(id: BlockId) -> Option<Self> {
        Some(match id {
            // the windlass of a boat lifts and drops the anchor as the Core does
            BlockId::VehicleCore | BlockId::AnchorWinch => Self::Core,
            // a cockpit is a helm, sealed (`is_cockpit`)
            BlockId::VehicleHelm | BlockId::VehicleCockpit => Self::Helm,
            BlockId::VehicleEngine => Self::Engine,
            BlockId::VehiclePropeller => Self::Propeller,
            BlockId::VehicleWheel => Self::Wheel,
            BlockId::VehicleWing => Self::Wing,
            BlockId::VehicleFlap => Self::Flap,
            BlockId::VehicleBalloon => Self::Balloon,
            BlockId::VehicleThruster => Self::Thruster,
            BlockId::VehicleGyroscope => Self::Gyroscope,
            BlockId::RocketNozzle => Self::Nozzle,
            BlockId::ManeuveringThruster => Self::Maneuvering,
            BlockId::ErgolTank => Self::Tank,
            BlockId::LandingGear => Self::Gear,
            BlockId::VehicleParachute => Self::Parachute,
            BlockId::ElectricMotor => Self::Motor,
            BlockId::IonThruster => Self::IonThruster,
            BlockId::ShipPlug => Self::Plug,
            BlockId::HeavyEngine => Self::HeavyEngine,
            BlockId::MainEngine => Self::MainEngine,
            BlockId::IonDrive => Self::IonDrive,
            BlockId::NuclearEngine => Self::NuclearEngine,
            BlockId::SolidBooster => Self::Booster,
            BlockId::Decoupler | BlockId::SlimDecoupler => Self::Decoupler,
            BlockId::DockingPort => Self::Dock,
            BlockId::Radiator => Self::Radiator,
            BlockId::LandingLeg => Self::Leg,
            BlockId::TankSection | BlockId::SlimTank => Self::Tank,
            BlockId::ManeuveringRing | BlockId::SlimManeuveringRing => Self::Ring,
            BlockId::Connector => Self::Connector,
            BlockId::ServiceSection => Self::Gyroscope,
            BlockId::Capsule
            | BlockId::CockpitNose
            | BlockId::HelmSeat
            | BlockId::Wheelhouse
            | BlockId::ShipWheel
            | BlockId::ShipBridge => Self::Helm,
            BlockId::OutboardMotor => Self::Outboard,
            // a submarine's stern turns its screw on its own electric drive (`worth`)
            BlockId::ShipScrew | BlockId::PressureStern => Self::Screw,
            BlockId::SailMast | BlockId::Foresail => Self::Sail,
            // the marine diesel (`worth`)
            BlockId::ShipFunnel => Self::Engine,
            BlockId::NoseCone
            | BlockId::SweptWing
            | BlockId::SolarWing
            | BlockId::SolarArray
            | BlockId::Corridor
            | BlockId::Junction
            | BlockId::Airlock
            | BlockId::Dome
            | BlockId::Habitat
            | BlockId::CargoHold
            | BlockId::Truss
            | BlockId::SmallBow
            | BlockId::SmallHull
            | BlockId::SmallStern
            | BlockId::HullBow
            | BlockId::HullSection
            | BlockId::Stern
            | BlockId::LargeBow
            | BlockId::LargeHull
            | BlockId::LargeStern
            | BlockId::HollowHull
            | BlockId::HullCompanion
            | BlockId::HullBulkhead
            | BlockId::LargeHollowHull
            | BlockId::LargeCompanion
            | BlockId::LargeBulkhead
            | BlockId::GreatBow
            | BlockId::GreatHull
            | BlockId::GreatStern
            | BlockId::GreatHollowHull
            | BlockId::GreatCompanion
            | BlockId::GreatBulkhead
            | BlockId::PassengerDeck
            | BlockId::DeckCrane
            | BlockId::SternRamp
            | BlockId::TrawlWinch
            | BlockId::PressureBow
            | BlockId::PressureHull
            | BlockId::PortholeHull
            | BlockId::BallastTank
            | BlockId::ConningTower
            | BlockId::Searchlight
            | BlockId::DivingBell
            | BlockId::Cabin
            | BlockId::Lifeboat => Self::Frame,
            _ => return None,
        })
    }

    /// Whether the part faces six ways (else it faces the four sides, as most blocks).
    pub fn faces_six_ways(self) -> bool {
        matches!(
            self,
            Self::Propeller
                | Self::Thruster
                | Self::Wing
                | Self::Flap
                | Self::Wheel
                | Self::Nozzle
                | Self::Maneuvering
                | Self::Gear
                | Self::Parachute
                | Self::IonThruster
                | Self::Plug
        )
    }

    /// Whether the part is a jet that the power aboard feeds: the ion thrusters, and the big
    /// engines, whose pumps it turns.
    pub fn is_fed(self) -> bool {
        matches!(
            self,
            Self::IonThruster
                | Self::IonDrive
                | Self::HeavyEngine
                | Self::MainEngine
                | Self::NuclearEngine
                | Self::Ring
        )
    }

    /// Whether the physics leaves the part out of the vehicle's collider: a wheel or a
    /// propeller would scrape the ground with a whole cube.
    pub fn is_out_of_collider(self) -> bool {
        matches!(self, Self::Propeller | Self::Wheel)
    }
}

/// Whether the block `id` is a cockpit: a helm whose seat is sealed, where its pilot breathes
/// whatever the air outside (`aboard::in_sealed_cockpit`).
pub fn is_cockpit(id: BlockId) -> bool {
    matches!(
        id,
        BlockId::VehicleCockpit | BlockId::Capsule | BlockId::CockpitNose
    )
}

/// Whether a block `id` faces six ways: its part does, or it is a module, which goes out of any
/// face.
pub fn faces_six_ways(id: BlockId) -> bool {
    Module::of(id).is_some() || PartKind::of(id).is_some_and(PartKind::faces_six_ways)
}

/// How many blocks of its kind a part counts for: a module holds as much ergol as many tanks, or
/// as many gyroscopes.
pub fn worth(id: BlockId) -> f32 {
    match id {
        BlockId::TankSection => 24.0,
        BlockId::SlimTank => 8.0,
        BlockId::ServiceSection => 30.0,
        // a ship's diesel drives as three engines, and burns as much
        BlockId::ShipFunnel => 3.0,
        // and a submarine's drive as many, on its batteries
        BlockId::PressureStern => 3.0,
        _ => 1.0,
    }
}

/// The grid direction a block faces: up or down by its level's bits, else its direction.
pub fn facing(block: &BlockData) -> IVec3 {
    if block.level & FACING_UP != 0 {
        IVec3::Y
    } else if block.level & FACING_DOWN != 0 {
        IVec3::NEG_Y
    } else {
        block.direction.offset()
    }
}

/// A part's block facing `toward` (a unit grid step).
pub fn facing_block(id: BlockId, toward: IVec3) -> BlockData {
    let mut block = BlockData::new(id, BlockDirection::Front);
    match toward {
        IVec3::Y => block.level |= FACING_UP,
        IVec3::NEG_Y => block.level |= FACING_DOWN,
        side => block.direction = BlockDirection::toward(side).unwrap_or(BlockDirection::Front),
    }
    block
}

/// The horizontal grid step nearest to `look`, along x or z.
fn horizontal_step(look: Vec3) -> IVec3 {
    if look.x.abs() > look.z.abs() {
        IVec3::new(look.x.signum() as i32, 0, 0)
    } else {
        IVec3::new(0, 0, if look.z < 0.0 { -1 } else { 1 })
    }
}

/// The direction and the level of a part of `kind` placed by hand against the face `face` of a
/// block (the face's outward normal, toward the new cell) by a player looking along `look`
/// (`docs/rfcs/space-living.md`, 5.1): a helm faces the way the player looks, a six-way part
/// faces away from the block it is placed against, up from a floor and down from a ceiling (a
/// plate there stands across the player's look), and any other part faces away from a side it
/// is placed against, or the player from a floor or a ceiling, as a furnace does.
pub fn placed(id: BlockId, kind: PartKind, face: IVec3, look: Vec3) -> (BlockDirection, u8) {
    let ahead = horizontal_step(look);
    let toward = |step: IVec3| BlockDirection::toward(step).unwrap_or(BlockDirection::Front);
    if kind == PartKind::Helm && Module::of(id).is_none() {
        return (toward(ahead), 0);
    }
    if face.y == 0 {
        return (toward(face), 0);
    }
    if !faces_six_ways(id) {
        return (toward(-ahead), 0);
    }
    let level = if face.y > 0 { FACING_UP } else { FACING_DOWN };
    let across = IVec3::new(ahead.z, 0, -ahead.x);
    let direction = if matches!(kind, PartKind::Wing | PartKind::Flap) {
        toward(across)
    } else {
        toward(ahead)
    };
    (direction, level)
}

/// A part of a vehicle, as the physics and the visuals use it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub id: BlockId,
    pub kind: PartKind,
    pub cell: IVec3,
    /// The grid direction it faces.
    pub facing: IVec3,
    /// The side its block's direction gives: the normal of a plate standing vertical.
    pub side: IVec3,
}

impl Part {
    /// The centre of its cell, in grid coordinates.
    pub fn centre(&self) -> Vec3 {
        self.cell.as_vec3() + Vec3::splat(0.5)
    }

    /// The normal of a plate (a wing, a flap): placed against a side, it faces that way and
    /// stands horizontal; placed against a top or a bottom, it stands vertical, across its
    /// block's direction.
    pub fn plate_normal(&self) -> IVec3 {
        if self.facing.y != 0 {
            self.side
        } else {
            IVec3::Y
        }
    }
}

/// The parts among these blocks, in their order.
pub fn parts_of(blocks: impl IntoIterator<Item = (IVec3, BlockData)>) -> Vec<Part> {
    blocks
        .into_iter()
        .filter_map(|(cell, block)| {
            let kind = PartKind::of(block.id)?;
            Some(Part {
                id: block.id,
                kind,
                cell,
                facing: facing(&block),
                side: block.direction.offset(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_faces_each_of_the_six_ways_it_is_given() {
        for toward in [
            IVec3::X,
            IVec3::NEG_X,
            IVec3::Y,
            IVec3::NEG_Y,
            IVec3::Z,
            IVec3::NEG_Z,
        ] {
            let block = facing_block(BlockId::VehiclePropeller, toward);
            assert_eq!(facing(&block), toward);
        }
    }
}
