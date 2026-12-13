//! The connectors (`docs/rfcs/ship-modules.md`, Connectors): what joins a ship to a base or to
//! another ship, through which their power, their ergol and their items go, and the pipes that
//! take these from the connector of a base to its chests and its batteries.

use std::collections::BTreeSet;

use bevy::math::{IVec3, Vec3};

use super::flight::{Axes, Way};
use super::parts::parts_of;
use super::{modules, Vehicle, VehicleId, FACES};
use crate::world::{large_chest, logistics::container_slots, BlockId, ChunkMap, CHEST_SLOTS};

/// How near the mouths of two connectors draw each other, in blocks, and how well they must face
/// each other: the cosine of their angle.
pub const REACH: f32 = 4.0;
pub const FACING: f32 = 0.8;
/// The most pipes a connector's line goes through.
pub const MOST_PIPES: usize = 512;

/// What a port or a connector holds to: the other vehicle, the cell of its own, that of the other's.
pub type Link = (VehicleId, IVec3, IVec3);

/// Whether the pipe at `pos` takes to the block at `pos + step`: another pipe, any electrical
/// block, or one that holds items.
pub fn pipe_takes_to(world: &ChunkMap, pos: IVec3, step: IVec3) -> bool {
    world
        .get_block(pos + step)
        .is_some_and(|block| block.id.power().is_some() || block.id.is_container())
}

/// Whether the pipe at `pos` is drawn reaching out toward `pos + step`: to what it takes to, and
/// the end of a line straight on, to the connector that may be there.
pub fn pipe_reaches(world: &ChunkMap, pos: IVec3, step: IVec3) -> bool {
    let takes = |step: IVec3| pipe_takes_to(world, pos, step);
    takes(step) || takes(-step) && FACES.iter().filter(|side| takes(**side)).count() == 1
}

/// The middle of the mouth of the connector, or of the docking port, whose core is at `at`, and the
/// way it faces, in the grid of its vehicle.
pub fn mouth(vehicle: &Vehicle, at: IVec3) -> Option<(Vec3, Vec3)> {
    let block = vehicle.block(at)?;
    let axes = modules::axes(block);
    let off = if block.id == BlockId::DockingPort {
        // the opening of a port is over its core, two blocks out
        Vec3::new(0.0, 1.5, 2.0)
    } else {
        Vec3::new(0.0, 0.5, 0.0)
    };
    Some((at.as_vec3() + 0.5 + axes * off, axes.y_axis))
}

/// How far a pilot is told of the port, or of the connector, it may come to, in blocks.
pub const SIGHT: f32 = 60.0;

/// How a ship stands before the port, or the connector, nearest to one of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Approach {
    pub to: VehicleId,
    pub connector: bool,
    /// How far it has to go each way for the two mouths to meet, in blocks: across as its pilot sees
    /// it on a sight (to the right, then up), then out of its own mouth.
    pub across: [(Way, f32); 2],
    pub out: (Way, f32),
    /// How far the mouths are from facing each other, in radians.
    pub askew: f32,
    /// How fast they near, in blocks/s.
    pub closing: f32,
}

/// How the ship `id` stands before the nearest port it may come to, within `SIGHT`.
pub fn approach(world: &ChunkMap, id: VehicleId) -> Option<Approach> {
    let vehicles = world.vehicles();
    let ship = vehicles.get(id).filter(|ship| ship.docked.is_none())?;
    let ports = |vehicle: &Vehicle| -> Vec<(IVec3, BlockId)> {
        let is_port = |id| matches!(id, BlockId::Connector | BlockId::DockingPort);
        let found = vehicle.blocks().filter(|(_, block)| is_port(block.id));
        found.map(|(cell, block)| (cell, block.id)).collect()
    };
    let in_use: Vec<(VehicleId, IVec3)> = vehicles
        .iter()
        .filter_map(|(_, vehicle)| vehicle.docked.map(|(to, _, theirs)| (to, theirs)))
        .collect();
    let own = ports(ship);
    let at = ship.centre_of_mass();
    // the ship is told of mouths, not of middles: its own size and the other's come on top
    let near = vehicles.iter().filter(|(other, vehicle)| {
        *other != id && !own.is_empty() && vehicle.centre_of_mass().distance(at) < 2.0 * SIGHT
    });
    let (to, station, own, theirs, kind, _) = near
        .flat_map(|(other, station)| {
            let theirs = ports(station).into_iter();
            theirs
                .filter(|(cell, _)| !in_use.contains(&(other, *cell)))
                .flat_map(|(cell, kind)| {
                    let own = own.iter().filter(move |(_, own)| *own == kind);
                    own.map(move |(own, _)| (*own, cell, kind))
                })
                .filter_map(|(own, cell, kind)| {
                    let from = ship.pose.to_world(mouth(ship, own)?.0);
                    let to = station.pose.to_world(mouth(station, cell)?.0);
                    Some((other, station, own, cell, kind, from.distance(to)))
                })
                .collect::<Vec<_>>()
        })
        .filter(|(.., apart)| *apart < SIGHT)
        .min_by(|a, b| a.5.total_cmp(&b.5))?;
    let (own_mouth, own_out) = mouth(ship, own)?;
    let (their_mouth, their_out) = mouth(station, theirs)?;
    let gap = ship.pose.to_local(station.pose.to_world(their_mouth)) - own_mouth;
    let facing = ship.pose.dir_to_world(own_out);
    let axes = Axes::of(&parts_of(ship.blocks()));
    let along = |axis: Vec3| own_out.dot(axis).abs() > 0.5;
    // aside, what a pilot pushes: up and across, or ahead where the mouth looks that way
    let up = if along(axes.up) { Way::Ahead } else { Way::Up };
    let right = if along(axes.right) {
        Way::Ahead
    } else {
        Way::Right
    };
    let signed = |way: Way| {
        let far = gap.dot(axes.toward(way));
        (way, far)
    };
    let out = Way::ALL
        .into_iter()
        .max_by(|a, b| {
            let a = axes.toward(*a).dot(own_out);
            a.total_cmp(&axes.toward(*b).dot(own_out))
        })
        .map(signed)?;
    Some(Approach {
        to,
        connector: kind == BlockId::Connector,
        across: [signed(right), signed(up)],
        out,
        askew: facing.angle_between(-station.pose.dir_to_world(their_out)),
        closing: (ship.velocity - station.velocity).dot(facing),
    })
}

/// The cores of the connectors of `vehicle`, in order.
pub fn connectors(vehicle: &Vehicle) -> Vec<IVec3> {
    let mut found: Vec<IVec3> = vehicle
        .blocks()
        .filter(|(_, block)| block.id == BlockId::Connector)
        .map(|(cell, _)| cell)
        .collect();
    found.sort_by_key(|cell| cell.to_array());
    found
}

/// Whether `vehicle` is locked to another by its connector, not by a docking port.
pub fn is_coupled(vehicle: &Vehicle) -> bool {
    vehicle.docked.is_some_and(|(_, own, _)| {
        vehicle
            .block(own)
            .is_some_and(|b| b.id == BlockId::Connector)
    })
}

/// The link the vehicle `id` is in by a connector, as the ship that came (`Vehicle::docked`) or as
/// the one it came to: the ship first.
pub fn coupling_of(world: &ChunkMap, id: VehicleId) -> Option<(VehicleId, Link)> {
    let vehicles = world.vehicles();
    let own = vehicles.get(id).filter(|v| is_coupled(v));
    if let Some(link) = own.and_then(|vehicle| vehicle.docked) {
        return Some((id, link));
    }
    vehicles
        .iter()
        .find(|(_, v)| is_coupled(v) && v.docked.is_some_and(|(other, ..)| other == id))
        .and_then(|(ship, v)| Some((ship, v.docked?)))
}

/// The ship whose connector is drawn by another, that of the vehicle `id` or by it.
pub fn drawn_to(world: &ChunkMap, id: VehicleId) -> Option<VehicleId> {
    world
        .vehicles()
        .iter()
        .find(|(ship, vehicle)| {
            vehicle
                .pulled
                .is_some_and(|(to, ..)| to == id || *ship == id)
        })
        .map(|(ship, _)| ship)
}

/// Where a container is: a cell of the world, or of the grid of a vehicle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    World(IVec3),
    Aboard(VehicleId, IVec3),
}

impl Place {
    /// The blocks this is a cell of, and the cell.
    pub fn of<'a>(&self, world: &'a ChunkMap) -> Option<(&'a ChunkMap, IVec3)> {
        match *self {
            Self::World(at) => Some((world, at)),
            Self::Aboard(id, at) => Some((&world.vehicles().get(id)?.grid, at)),
        }
    }

    /// `of`, to change.
    pub fn of_mut<'a>(&self, world: &'a mut ChunkMap) -> Option<(&'a mut ChunkMap, IVec3)> {
        match *self {
            Self::World(at) => Some((world, at)),
            Self::Aboard(id, at) => Some((&mut world.vehicles_mut().get_mut(id)?.grid, at)),
        }
    }
}

/// What is on one side of a link: everything aboard its vehicle and, for a base, what the pipes
/// that touch its connector take to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Side {
    /// The vehicles whose batteries and tanks are its own, the one of the connector first.
    pub vehicles: Vec<VehicleId>,
    /// The containers of items.
    pub stores: Vec<Place>,
    /// The batteries of the world its pipes touch.
    pub batteries: Vec<IVec3>,
}

/// Whether a container `id` gives and takes through a connector: a chest, not a machine.
fn is_store(id: BlockId) -> bool {
    id.is_container() && container_slots(id) == CHEST_SLOTS as usize
}

/// The side of the vehicle `id`, by its connector at `at`; the pipes never take to `other`, the
/// vehicle across.
pub fn side_of(world: &ChunkMap, id: VehicleId, at: IVec3, other: VehicleId) -> Side {
    let mut side = Side::default();
    let Some(vehicle) = world.vehicles().get(id) else {
        return side;
    };
    side.vehicles.push(id);
    for pipe in pipes_from(world, vehicle, at) {
        for step in FACES {
            let cell = pipe + step;
            let Some(block) = world.get_block(cell) else {
                let touched = vehicle_at(world, cell).filter(|&found| {
                    found != other && world.vehicles().get(found).is_some_and(|v| v.anchored)
                });
                if let Some(found) = touched.filter(|found| !side.vehicles.contains(found)) {
                    side.vehicles.push(found);
                }
                continue;
            };
            if block.id.power() == Some(crate::world::power::PowerKind::Battery) {
                if !side.batteries.contains(&cell) {
                    side.batteries.push(cell);
                }
            } else if is_store(block.id) {
                let halves = large_chest(world, cell).map_or([cell; 2], |(a, b)| [a, b]);
                for half in halves.map(Place::World) {
                    if !side.stores.contains(&half) {
                        side.stores.push(half);
                    }
                }
            }
        }
    }
    for &id in &side.vehicles {
        let Some(vehicle) = world.vehicles().get(id) else {
            continue;
        };
        side.stores.extend(
            super::cargo::stores(vehicle)
                .into_iter()
                .filter(|cell| vehicle.block(*cell).is_some_and(|b| is_store(b.id)))
                .map(|cell| Place::Aboard(id, cell)),
        );
    }
    side
}

/// The pipes of the world that touch the connector at `at` of `vehicle`, and those joined to them:
/// none for a vehicle that moves.
fn pipes_from(world: &ChunkMap, vehicle: &Vehicle, at: IVec3) -> Vec<IVec3> {
    let is_pipe = |cell: IVec3| {
        world
            .get_block(cell)
            .is_some_and(|block| block.id == BlockId::Pipe)
    };
    let Some((block, module)) = vehicle
        .block(at)
        .and_then(|block| Some((block, modules::Module::of(block.id)?)))
        .filter(|_| vehicle.anchored)
    else {
        return Vec::new();
    };
    let mut seen = BTreeSet::new();
    let mut found: Vec<IVec3> = Vec::new();
    for cell in module.cells_at(at, block) {
        for step in FACES {
            let beside = (cell + step).as_vec3() + 0.5;
            let beside = vehicle.pose.to_world(beside).floor().as_ivec3();
            if is_pipe(beside) && seen.insert(beside.to_array()) {
                found.push(beside);
            }
        }
    }
    let mut next = 0;
    while next < found.len() && found.len() < MOST_PIPES {
        let pipe = found[next];
        next += 1;
        for step in FACES {
            let beside = pipe + step;
            if is_pipe(beside) && seen.insert(beside.to_array()) {
                found.push(beside);
            }
        }
    }
    found
}

/// The vehicle with a block at the middle of the cell `cell` of the world.
fn vehicle_at(world: &ChunkMap, cell: IVec3) -> Option<VehicleId> {
    let at = cell.as_vec3() + 0.5;
    world
        .vehicles()
        .iter()
        .find(|(_, vehicle)| {
            vehicle
                .world_box()
                .is_some_and(|(lo, hi)| at.cmpge(lo).all() && at.cmple(hi).all())
                && vehicle
                    .block(vehicle.pose.to_local(at).floor().as_ivec3())
                    .is_some()
        })
        .map(|(id, _)| id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::parts::facing_block;
    use crate::vehicles::VehiclePose;

    /// The bug caught: a sight that sends its pilot the wrong way: each key it names, pressed for
    /// as far as it says, must bring the mouths together, whichever way the ship is turned and its
    /// connector looks.
    #[test]
    fn the_way_told_to_a_pilot_brings_its_connector_to_the_other() {
        for out in [IVec3::NEG_Y, IVec3::X, IVec3::Z] {
            let (ship, station) = (VehicleId(1), VehicleId(2));
            let pose = VehiclePose {
                translation: Vec3::new(3.0, 70.0, -8.0),
                rotation: bevy::math::Quat::from_rotation_y(0.7),
            };
            let blocks = [
                (
                    IVec3::ZERO,
                    facing_block(BlockId::VehicleCockpit, IVec3::NEG_Z),
                ),
                (out * 2, facing_block(BlockId::Connector, out)),
            ];
            let mut world = ChunkMap::default();
            let flown = Vehicle::from_blocks(blocks, pose);
            let base = [(IVec3::ZERO, facing_block(BlockId::Connector, -out))];
            let mut base = Vehicle::from_blocks(base, VehiclePose::at(Vec3::new(9.0, 62.0, 4.0)));
            base.anchored = true;
            world.vehicles_mut().insert(ship, flown);
            world.vehicles_mut().insert(station, base);
            let told = approach(&world, ship).expect("in sight");
            assert_eq!(told.to, station);
            let flown = world.vehicles_mut().get_mut(ship).unwrap();
            let axes = Axes::default();
            for (way, far) in told.across.into_iter().chain([told.out]) {
                flown.pose.translation += pose.dir_to_world(axes.toward(way)) * far;
            }
            let there = approach(&world, ship).expect("still in sight");
            let left = there.across.into_iter().chain([there.out]);
            assert!(left.into_iter().all(|(_, far)| far.abs() < 1e-3), "{out}");
        }
    }
}
