//! The connectors (`docs/rfcs/ship-modules.md`, Connectors): what joins a ship to a base or to
//! another ship, through which their power, their ergol and their items go, and the pipes that
//! take these from the connector of a base to its chests and its batteries.

use std::collections::BTreeSet;

use bevy::math::{IVec3, Vec3};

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

/// The middle of the mouth of the connector whose core is at `at`, and the way it faces, in the
/// grid of its vehicle.
pub fn mouth(vehicle: &Vehicle, at: IVec3) -> Option<(Vec3, Vec3)> {
    let out = modules::axes(vehicle.block(at)?).y_axis;
    Some((at.as_vec3() + 0.5 + out * 0.5, out))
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
