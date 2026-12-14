//! The trains (`docs/rfcs/trains.md`): what makes a vehicle a railway car (`CarShape`), where a
//! car stands on its track, and what the clients are told of the trains (`TrainMsg`). A car is an
//! ordinary vehicle (`vehicles`) whose bogies stand on a track (`world::track`): the server leads
//! it along (`server::trains`), and the clients draw it and walk in it as any vehicle.

use bevy::math::{IVec3, Mat3, Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::features::FeatureCodec;
use crate::vehicles::{parts::facing, Vehicle, VehicleId, VehiclePose};
use crate::world::track::{Section, TrackPoint};
use crate::world::BlockId;

/// How high over the track the bottom of a bogie is: the wheels, drawn under it, stand on the
/// rails.
pub const LIFT: f32 = 0.1;
/// The notches of the throttle: forward, and back.
pub const NOTCHES: i8 = 4;
pub const BACK_NOTCHES: i8 = 2;
/// The speed a notch holds, in blocks/s: 24 at the last, which a curve of 48 blocks allows.
pub const NOTCH_SPEED: f32 = 6.0;
/// How much faster than a curve allows a train leaves the rails.
pub const DERAILS: f32 = 1.25;

/// What of a vehicle's blocks makes a car of it. A car lies along its grid's Z axis, its front
/// toward -Z; its places are Z coordinates of the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarShape {
    /// The middle of its front bogie and of its back one: the same when it has one.
    pub bogies: [f32; 2],
    /// Where the middle and the bottom of its bogies are.
    pub x: f32,
    pub y: f32,
    /// Where it couples: the middle of its coupler in front, and behind.
    pub couplers: [Option<f32>; 2],
    /// Its two ends.
    pub ends: [f32; 2],
    /// How many boilers it has.
    pub boilers: u32,
}

impl CarShape {
    /// The shape of `vehicle`: none without a bogie. Its bogies are those in line with the first,
    /// the lowest of them.
    pub fn of(vehicle: &Vehicle) -> Option<Self> {
        let bogies = cells(vehicle, BlockId::Bogie);
        let first = *bogies.iter().min_by_key(|cell| (cell.y, cell.z, cell.x))?;
        let in_line = |cell: &&IVec3| cell.x == first.x && cell.y == first.y;
        let middle = |cell: &IVec3| cell.z as f32 + 0.5;
        let line = || bogies.iter().filter(in_line).map(middle);
        let front = line().fold(f32::INFINITY, f32::min);
        let back = line().fold(f32::NEG_INFINITY, f32::max);
        let (lo, hi) = vehicle.bounds()?;
        let mut couplers = [None; 2];
        for cell in cells(vehicle, BlockId::Coupler).iter().filter(in_line) {
            let at = middle(cell);
            if at < front && cell.z == lo.z {
                couplers[0] = Some(at);
            } else if at > back && cell.z == hi.z {
                couplers[1] = Some(at);
            }
        }
        Some(Self {
            bogies: [front, back],
            x: first.x as f32 + 0.5,
            y: first.y as f32,
            couplers,
            ends: [lo.z as f32, hi.z as f32 + 1.0],
            boilers: cells(vehicle, BlockId::SteamBoiler).len() as u32,
        })
    }

    /// The pose of the car whose front bogie stands at `front` and its back one at `back`, both
    /// seen from one sheet; `ahead` is the way its front looks.
    pub fn pose(&self, front: Vec3, back: Vec3, ahead: Vec3) -> VehiclePose {
        let aft = (back - front).try_normalize().unwrap_or(-ahead);
        let right = Vec3::Y.cross(aft).normalize_or(Vec3::X);
        let up = aft.cross(right);
        let rotation = Quat::from_mat3(&Mat3::from_cols(right, up, aft)).normalize();
        let held = Vec3::new(self.x, self.y, self.bogies[0]);
        VehiclePose {
            translation: front + up * LIFT - rotation * held,
            rotation,
        }
    }
}

/// The cells of `vehicle` where a block `id` is.
pub fn cells(vehicle: &Vehicle, id: BlockId) -> Vec<IVec3> {
    vehicle
        .blocks()
        .filter(|(_, block)| block.id == id)
        .map(|(cell, _)| cell)
        .collect()
}

/// 1 when the helm at `at` of `vehicle` looks to the front of the car, -1 to its back.
pub fn helm_way(vehicle: &Vehicle, at: IVec3) -> i8 {
    match vehicle.block(at).map(facing) {
        Some(IVec3::Z) => -1,
        _ => 1,
    }
}

/// The cars a world ships with, by name: their blocks (`assets/trains/*.ron`).
pub const READY_CARS: [(&str, BlockId); 4] = [
    ("locomotive", BlockId::LocomotiveCrate),
    ("coach", BlockId::CoachCrate),
    ("sleeping_car", BlockId::SleepingCarCrate),
    ("freight_car", BlockId::FreightCarCrate),
];

/// The names of `READY_CARS`.
pub const CAR_NAMES: [&str; 4] = {
    let [a, b, c, d] = READY_CARS;
    [a.0, b.0, c.0, d.0]
};

/// A train as the clients are told of it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TrainView {
    /// Its cars from its head, and whether the front of each is toward the head.
    pub cars: Vec<(VehicleId, bool)>,
    /// The notch of its throttle, forward toward its head.
    pub notch: i8,
    /// The speed its track allows here and ahead, in blocks/s: none for as fast as it goes.
    pub limit: Option<u8>,
    /// How full of steam its boilers are, in hundredths, and whether one has fuel.
    pub pressure: u8,
    pub fired: bool,
    /// The way its driver chose at the next switch: -1 left, 1 right, 0 straight on.
    pub switch: i8,
    pub braking: bool,
    pub whistling: bool,
}

/// A train as it is saved, with the world's metadata.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SavedTrain {
    pub cars: Vec<SavedCar>,
    /// The sections under it from its tail, and whether it goes along each from its first end.
    pub route: Vec<(Section, bool)>,
    pub speed: f32,
    pub notch: i8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SavedCar {
    pub id: VehicleId,
    pub at: f32,
    pub ahead: bool,
    pub pressure: f32,
}

/// A message of the trains.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum TrainMsg {
    /// Server to client: every train of the world, at join and when one changes.
    All(Vec<TrainView>),
}

impl FeatureCodec for TrainMsg {
    const FEATURE: &'static str = "rustcraft:engineering/trains";
}

/// How far aside of the way `along` the point `at` is from `from`: right is above 0.
pub fn aside(from: TrackPoint, at: Vec3) -> f32 {
    (at - from.at).dot(from.along.cross(Vec3::Y).normalize_or(Vec3::X))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BlockData, BlockDirection};

    fn car(blocks: &[(IVec3, BlockId)]) -> Vehicle {
        let blocks = blocks
            .iter()
            .map(|&(cell, id)| (cell, BlockData::new(id, BlockDirection::Front)));
        Vehicle::from_blocks(blocks, VehiclePose::default())
    }

    /// The bug caught: a car put on its track back to front, aside of it, or leaning.
    #[test]
    fn a_car_stands_with_its_bogies_on_the_track_and_its_front_ahead() {
        let car = car(&[
            (IVec3::new(2, 0, 3), BlockId::Bogie),
            (IVec3::new(2, 0, 12), BlockId::Bogie),
            (IVec3::new(2, 0, 0), BlockId::Coupler),
            (IVec3::new(0, 1, 15), BlockId::Stone),
        ]);
        let shape = CarShape::of(&car).unwrap();
        assert_eq!(shape.couplers, [Some(0.5), None]);
        for ahead in [Vec3::X, Vec3::NEG_Z, Vec3::new(0.6, 0.03, 0.8).normalize()] {
            let front = Vec3::new(100.0, 64.0, -30.0);
            let pose = shape.pose(front, front - ahead * 9.0, ahead);
            for (z, at) in shape.bogies.iter().zip([front, front - ahead * 9.0]) {
                let bottom = pose.to_world(Vec3::new(shape.x, shape.y, *z));
                assert!((bottom.distance(at) - LIFT).abs() < 1e-3);
            }
            assert!(pose.dir_to_world(Vec3::NEG_Z).dot(ahead) > 0.999);
            assert!(pose.dir_to_world(Vec3::Y).y > 0.99);
        }
        assert_eq!(
            CarShape::of(&self::car(&[(IVec3::ZERO, BlockId::Stone)])),
            None
        );
    }
}
