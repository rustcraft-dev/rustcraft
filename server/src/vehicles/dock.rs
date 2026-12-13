//! The docking ports (`docs/rfcs/ship-modules.md`, Stations): a ship that comes slowly with its
//! port against that of an anchored vehicle, a station, is drawn into line and held to it, as by
//! a landing gear: any throttle lets go. Held, its batteries and its tanks fill from those of the
//! station, and its crew walks through the two ports.

use std::collections::HashMap;

use bevy::math::{Mat3, Quat, Vec3};
use shared::vehicles::parts::{Part, PartKind};
use shared::vehicles::{ergol, modules, Vehicle, VehicleId, VehiclePose};
use shared::world::power::PowerKind;
use shared::world::ChunkMap;

/// How near the mouths of two ports draw each other, in blocks, how well they must face each
/// other (the cosine of their angle) and how slowly they must meet, in blocks a second.
const REACH: f32 = 2.2;
const FACING: f32 = 0.9;
const SPEED: f32 = 4.0;
/// How far a ship that undocked goes before its port draws another again.
const CLEAR: f32 = 5.0;
/// How long two ports take to line up, in steps, and how much of the gap they close at each.
const LINING_UP: u32 = 45;
const CLOSING: f32 = 0.12;
/// What a docked ship takes of its station at each world tick: energy, in mJ (40 kW), and ergol.
const ENERGY_PER_TICK: u64 = 2_000_000;
const ERGOL_PER_TICK: f32 = 5.0;

/// A port of a vehicle: the middle of its mouth and its axes (`x` across, `y` out, `z` up), in
/// the grid.
#[derive(Clone, Copy, Debug)]
struct Port {
    cell: bevy::math::IVec3,
    mouth: Vec3,
    axes: Mat3,
}

impl Port {
    fn of(vehicle: &Vehicle, part: &Part) -> Option<Self> {
        let axes = modules::axes(vehicle.block(part.cell)?);
        Some(Self {
            cell: part.cell,
            mouth: part.centre() + axes * Vec3::new(0.0, 1.5, 2.0),
            axes,
        })
    }
}

/// The docking of the ships of a world: those whose ports draw each other, for how long, and
/// those that just left one.
#[derive(Default)]
pub struct Docking {
    lining_up: HashMap<VehicleId, u32>,
    leaving: HashMap<VehicleId, Vec3>,
}

/// The pose of a ship whose port `own` is held against the port `to` of a vehicle at `station`,
/// turned about their axis by the quarter nearest to how it is at `pose`.
fn docked_pose(pose: &VehiclePose, own: &Port, station: &VehiclePose, to: &Port) -> VehiclePose {
    let out = -station.dir_to_world(to.axes.y_axis);
    let up = pose.dir_to_world(own.axes.z_axis);
    let theirs = station.dir_to_world(to.axes.z_axis);
    let across = station.dir_to_world(to.axes.x_axis);
    let up = [theirs, -theirs, across, -across]
        .into_iter()
        .max_by(|a, b| a.dot(up).total_cmp(&b.dot(up)))
        .unwrap_or(theirs);
    let wanted = Mat3::from_cols(out.cross(up), out, up);
    let rotation = Quat::from_mat3(&(wanted * own.axes.transpose())).normalize();
    VehiclePose {
        translation: station.to_world(to.mouth) - rotation * own.mouth,
        rotation,
    }
}

/// A step of the docking of the vehicles of `chunks`, whose parts `parts` gives: the ships whose
/// pose it sets, to move their bodies with them.
pub fn step(
    docking: &mut Docking,
    chunks: &mut ChunkMap,
    parts: &dyn Fn(VehicleId) -> Vec<Part>,
) -> Vec<VehicleId> {
    let mut ports: Vec<(VehicleId, Vec<Port>)> = Vec::new();
    for (id, vehicle) in chunks.vehicles().iter() {
        let found: Vec<Port> = parts(id)
            .iter()
            .filter(|part| part.kind == PartKind::Dock)
            .filter_map(|part| Port::of(vehicle, part))
            .collect();
        if !found.is_empty() {
            ports.push((id, found));
        }
    }
    // the ships let go: by their throttle, their hand or the loss of their station
    for (id, vehicle) in chunks.vehicles().iter() {
        if let Some((station, own, _)) = vehicle.docked {
            let gone = !ports.iter().any(|(other, _)| *other == station);
            if !vehicle.anchored || gone {
                let at = vehicle.pose.to_world(own.as_vec3());
                docking.leaving.insert(id, at);
            }
        }
    }
    let leaving: Vec<VehicleId> = docking.leaving.keys().copied().collect();
    for id in leaving {
        match chunks.vehicles_mut().get_mut(id) {
            None => {
                docking.leaving.remove(&id);
            }
            Some(vehicle) => {
                if vehicle.docked.take().is_some() && vehicle.gear_held {
                    vehicle.anchored = false;
                    vehicle.gear_held = false;
                }
                let from = docking.leaving[&id];
                let near =
                    |port: &Port| vehicle.pose.to_world(port.cell.as_vec3()).distance(from) < CLEAR;
                let still = ports
                    .iter()
                    .find(|(other, _)| *other == id)
                    .is_some_and(|(_, ports)| ports.iter().any(near));
                if !still {
                    docking.leaving.remove(&id);
                }
            }
        }
    }
    let mut moved = Vec::new();
    let mut held = Vec::new();
    for (id, own) in &ports {
        let Some(ship) = chunks.vehicles().get(*id) else {
            continue;
        };
        if ship.anchored || !ship.controls.is_idle() || docking.leaving.contains_key(id) {
            continue;
        }
        let met = ports
            .iter()
            .filter(|(other, _)| other != id)
            .filter_map(|(other, ports)| {
                let station = chunks.vehicles().get(*other)?;
                (station.anchored && station.docked.is_none()).then_some((other, station, ports))
            })
            .flat_map(|(other, station, theirs)| {
                theirs
                    .iter()
                    .flat_map(move |to| own.iter().map(move |own| (*other, station, *own, *to)))
            })
            .find(|(_, station, own, to)| {
                let mouth = ship.pose.to_world(own.mouth);
                let out = ship.pose.dir_to_world(own.axes.y_axis);
                mouth.distance(station.pose.to_world(to.mouth)) < REACH
                    && out.dot(station.pose.dir_to_world(to.axes.y_axis)) < -FACING
                    && ship.velocity.length() < SPEED
            });
        let Some((station, at, own, to)) = met else {
            continue;
        };
        let pose = docked_pose(&ship.pose, &own, &at.pose, &to);
        held.push(*id);
        moved.push((*id, station, own.cell, to.cell, pose));
    }
    docking.lining_up.retain(|id, _| held.contains(id));
    let mut set = Vec::new();
    for (id, station, own, to, pose) in moved {
        let Some(ship) = chunks.vehicles_mut().get_mut(id) else {
            continue;
        };
        let steps = docking.lining_up.entry(id).or_insert(0);
        *steps += 1;
        ship.velocity = Vec3::ZERO;
        ship.spin = Vec3::ZERO;
        if *steps >= LINING_UP {
            ship.pose = pose;
            ship.anchored = true;
            ship.gear_held = true;
            ship.docked = Some((station, own, to));
            docking.lining_up.remove(&id);
        } else {
            ship.pose.translation = ship.pose.translation.lerp(pose.translation, CLOSING);
            ship.pose.rotation = ship.pose.rotation.slerp(pose.rotation, CLOSING);
        }
        set.push(id);
    }
    set
}

/// The energy the batteries of `vehicle` hold and the most they hold, in mJ.
fn stored(vehicle: &Vehicle) -> (u64, u64) {
    batteries(vehicle)
        .iter()
        .fold((0, 0), |(held, most), &(cell, capacity)| {
            let energy = vehicle
                .grid
                .power_cell(cell)
                .map_or(0, |state| state.energy);
            (held + energy.min(capacity), most + capacity)
        })
}

fn batteries(vehicle: &Vehicle) -> Vec<(bevy::math::IVec3, u64)> {
    vehicle
        .blocks()
        .filter(|(_, block)| {
            block.id.power() == Some(PowerKind::Battery) && !modules::is_faulty(block)
        })
        .map(|(cell, block)| (cell, block.id.power_props().capacity))
        .collect()
}

/// Gives `energy` to the batteries of `vehicle` (takes it when negative), the first first.
fn pour(vehicle: &mut Vehicle, energy: i64) {
    let mut left = energy;
    for (cell, capacity) in batteries(vehicle) {
        let mut state = vehicle.grid.power_cell(cell).copied().unwrap_or_default();
        let held = state.energy as i64;
        let after = (held + left).clamp(0, capacity as i64);
        left -= after - held;
        state.energy = after as u64;
        vehicle.grid.insert_power_cell(cell, state);
    }
}

/// A world tick of what the docked ships take of their stations.
pub fn refill(chunks: &mut ChunkMap) {
    let docked: Vec<(VehicleId, VehicleId)> = chunks
        .vehicles()
        .iter()
        .filter_map(|(id, vehicle)| Some((id, vehicle.docked?.0)))
        .collect();
    for (ship_id, station_id) in docked {
        let Some((ship, station)) = chunks
            .vehicles()
            .get(ship_id)
            .zip(chunks.vehicles().get(station_id))
        else {
            continue;
        };
        let ((held, most), (spare, _)) = (stored(ship), stored(station));
        let energy = (most - held).min(spare).min(ENERGY_PER_TICK);
        let room = ergol::capacity(ship) - ship.ergol();
        let poured = room.min(station.ergol()).clamp(0.0, ERGOL_PER_TICK);
        for (id, sign) in [(ship_id, 1.0), (station_id, -1.0)] {
            if let Some(vehicle) = chunks.vehicles_mut().get_mut(id) {
                if energy > 0 {
                    pour(vehicle, energy as i64 * sign as i64);
                }
                if poured > 0.0 {
                    vehicle.set_ergol(vehicle.ergol() + poured * sign);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::IVec3;
    use shared::vehicles::parts::{facing_block, parts_of};
    use shared::vehicles::Controls;
    use shared::world::BlockId;

    const SHIP: VehicleId = VehicleId(1);
    const STATION: VehicleId = VehicleId(2);

    /// A port on a tank and a service section.
    fn craft(pose: VehiclePose) -> Vehicle {
        Vehicle::from_blocks(
            [
                (
                    IVec3::ZERO,
                    facing_block(BlockId::ServiceSection, IVec3::NEG_Z),
                ),
                (
                    IVec3::new(0, 0, 4),
                    facing_block(BlockId::TankSection, IVec3::NEG_Z),
                ),
                (
                    IVec3::new(0, -2, -3),
                    facing_block(BlockId::DockingPort, IVec3::NEG_Z),
                ),
            ],
            pose,
        )
    }

    fn near() -> ChunkMap {
        let mut chunks = ChunkMap::default();
        let mut station = craft(VehiclePose::default());
        station.anchored = true;
        station.set_ergol(f32::INFINITY);
        pour(&mut station, i64::MAX / 4);
        // before it, the other way round, a little off and askew
        let turn = Quat::from_rotation_y(std::f32::consts::PI + 0.1);
        let ship = craft(VehiclePose {
            translation: Vec3::new(1.6, 0.4, -9.6),
            rotation: turn,
        });
        chunks.vehicles_mut().insert(STATION, station);
        chunks.vehicles_mut().insert(SHIP, ship);
        chunks
    }

    fn run(docking: &mut Docking, chunks: &mut ChunkMap, steps: usize) {
        for _ in 0..steps {
            let parts: HashMap<VehicleId, Vec<Part>> = chunks
                .vehicles()
                .iter()
                .map(|(id, vehicle)| (id, parts_of(vehicle.blocks())))
                .collect();
            step(docking, chunks, &|id| parts[&id].clone());
        }
    }

    /// The bug caught: two ports held askew, apart or one in the other, or a ship its throttle
    /// does not free, or that is caught again as it leaves.
    #[test]
    fn a_ship_at_rest_before_a_port_docks_in_line_and_leaves_by_its_throttle() {
        let (mut docking, mut chunks) = (Docking::default(), near());
        run(&mut docking, &mut chunks, LINING_UP as usize + 1);
        let vehicles = chunks.vehicles();
        let (ship, station) = (vehicles.get(SHIP).unwrap(), vehicles.get(STATION).unwrap());
        let (found, own, to) = ship.docked.expect("docked");
        assert_eq!(found, STATION);
        assert!(ship.anchored);
        let port = |vehicle: &Vehicle, cell| {
            let parts = parts_of(vehicle.blocks());
            let part = *parts.iter().find(|part| part.cell == cell).unwrap();
            Port::of(vehicle, &part).unwrap()
        };
        let (own, to) = (port(ship, own), port(station, to));
        assert!(
            ship.pose
                .to_world(own.mouth)
                .distance(station.pose.to_world(to.mouth))
                < 1e-3
        );
        let ship = chunks.vehicles_mut().get_mut(SHIP).unwrap();
        // what the gear does when a throttle opens
        ship.controls = Controls {
            rise: 1.0,
            ..Controls::IDLE
        };
        (ship.anchored, ship.gear_held) = (false, false);
        run(&mut docking, &mut chunks, 1);
        assert!(chunks.vehicles().get(SHIP).unwrap().docked.is_none());
        chunks.vehicles_mut().get_mut(SHIP).unwrap().controls = Controls::IDLE;
        run(&mut docking, &mut chunks, LINING_UP as usize + 1);
        assert!(
            chunks.vehicles().get(SHIP).unwrap().docked.is_none(),
            "not caught again as it leaves"
        );
    }

    #[test]
    fn a_docked_ship_fills_from_its_station_and_nothing_is_made_or_lost() {
        let (mut docking, mut chunks) = (Docking::default(), near());
        run(&mut docking, &mut chunks, LINING_UP as usize + 1);
        let total = |chunks: &ChunkMap| {
            chunks
                .vehicles()
                .iter()
                .fold((0, 0.0), |(energy, ergol), (_, vehicle)| {
                    (energy + stored(vehicle).0, ergol + vehicle.ergol())
                })
        };
        let before = total(&chunks);
        for _ in 0..50 {
            refill(&mut chunks);
        }
        let after = total(&chunks);
        assert_eq!(before.0, after.0);
        assert!((before.1 - after.1).abs() < 0.1);
        let ship = chunks.vehicles().get(SHIP).unwrap();
        assert!(stored(ship).0 > 0 && ship.ergol() > 0.0);
    }
}
