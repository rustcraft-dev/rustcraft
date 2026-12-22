//! Ships in the frame of an orbital station, the shipyard (`docs/rfcs/orbital-stations.md`, 9,
//! L7): weightless there, out into the open space and back, docked at a port or a connector laid
//! in its blocks, saved and loaded back in it.

use bevy::math::{IVec2, IVec3, Quat, Vec3};
use shared::vehicles::blueprint::Blueprint;
use shared::vehicles::flight::{reference_velocity, Flight, Lock};
use shared::vehicles::parts::facing_block;
use shared::vehicles::{gravity_at, Controls, Vehicle, VehicleId, VehiclePose};
use shared::world::solar::station::{OrbitKind, STATION_DOMAIN};
use shared::world::solar::{test_system, Frame, PlanetClock};
use shared::world::{
    world_position_to_chunk_position, BlockId, Bodies, Chunk, ChunkMap, Solar, Vault,
};

use super::physics::{step, VehiclePhysics};

const SHIP: VehicleId = VehicleId(1);
const SECOND: u64 = shared::REALTIME_TICKS_PER_SECOND;
/// Where the station was founded from: the way out of the Earth's middle.
const WAY: Vec3 = Vec3::new(0.6, 0.0, 0.8);

/// The solar system of the tests with a station on a low orbit, and a world under it whose
/// chunks are loaded, empty, within `radius` chunks of the station's middle.
pub(super) fn station_world(radius: i32) -> (Solar, ChunkMap) {
    let clock = PlanetClock::running(9000, 0);
    let time = clock.at(0.0);
    let mut solar = test_system();
    let (lowest, highest) = solar.station_radii();
    let at = solar.centre + WAY * (lowest + highest) / 2.0;
    let founded = solar.found_station((0, "Yard"), OrbitKind::Low, at, (time, time as u64));
    solar.stations.push(founded.expect("founded"));
    let mut chunks = ChunkMap::default();
    chunks.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
    chunks.set_vault(Vault::new(400, 1500));
    chunks.set_planet_clock(clock);
    load_around(&mut chunks, solar.stations[0].middle(), radius);
    (solar, chunks)
}

/// Loads the chunks within `radius` chunks of `at`, empty.
fn load_around(chunks: &mut ChunkMap, at: Vec3, radius: i32) {
    let middle = world_position_to_chunk_position(at);
    for x in -radius..=radius {
        for y in -radius..=radius {
            for z in -radius..=radius {
                chunks.insert_chunk(middle + IVec3::new(x, y, z), Chunk::new());
            }
        }
    }
}

/// The Sparrow at `at`, its tanks full and its batteries charged.
fn sparrow(chunks: &mut ChunkMap, at: Vec3) {
    let text = include_str!("../../../../assets/vehicles/sparrow.ron");
    let blocks = Blueprint::parse(text).unwrap().blocks().unwrap();
    let mut vehicle = Vehicle::from_blocks(blocks, VehiclePose::at(at));
    vehicle.set_ergol(f32::INFINITY);
    super::command::charge_batteries(&mut vehicle);
    chunks.vehicles_mut().insert(SHIP, vehicle);
}

fn the_ship(chunks: &ChunkMap) -> &Vehicle {
    chunks.vehicles().get(SHIP).expect("the ship")
}

/// Steps of the physics over `ticks`, with a world tick of the networks aboard when it is due:
/// what the batteries give the maneuvering rings.
fn run(chunks: &mut ChunkMap, physics: &mut VehiclePhysics, ticks: std::ops::Range<u64>) {
    let mut sims = std::collections::HashMap::new();
    for tick in ticks {
        step(physics, chunks, tick);
        if tick.is_multiple_of(shared::WORLD_TICK_RATIO) {
            let context = shared::world::power::PowerContext {
                tick: tick / shared::WORLD_TICK_RATIO,
                day: 0,
                daylight: 0,
                weather: shared::world::WeatherKind::Clear,
                shields: Vec::new(),
                drilling: true,
                sockets: Default::default(),
            };
            crate::world::power::aboard::step_vehicles(&mut sims, chunks, &context, &[]);
        }
    }
}

/// The bugs caught: a ship pulled down in a station, as if on the Earth at its height, or whose
/// dampeners, the station locked, leave it drifting or stop it beside something else.
#[test]
fn a_ship_left_in_a_station_floats_where_it_is_and_its_dampeners_stop_a_drift() {
    let (solar, mut chunks) = station_world(2);
    let middle = solar.stations[0].middle();
    assert_eq!(solar.frame_of(middle), Frame::Station(0));
    assert!(gravity_at(&chunks, middle).length() < 1e-6, "no pull");
    sparrow(&mut chunks, middle);
    let start = the_ship(&chunks).centre_of_mass();
    let mut physics = VehiclePhysics::default();
    run(&mut chunks, &mut physics, 0..4 * SECOND);
    let ship = the_ship(&chunks);
    let moved = ship.centre_of_mass().distance(start);
    assert!(moved < 0.05, "it floats where it was left: {moved}");

    // a drift, which the dampeners stop beside the station locked
    let time = chunks.planet_clock().at((4 * SECOND) as f64);
    let lock = Some(Lock::Station(0));
    let beside = reference_velocity(&chunks, middle, (time, true), IVec2::ZERO, lock);
    let beside = beside.expect("the station");
    assert!(beside.length() < 1e-3, "still in its frame: {beside}");
    let ship = chunks.vehicles_mut().get_mut(SHIP).unwrap();
    ship.velocity = Vec3::new(2.0, -1.0, 1.5);
    ship.reference = beside;
    ship.controls = Controls {
        flight: Some(Flight {
            attitude: ship.pose.rotation,
            dampeners: true,
            lock,
        }),
        ..Controls::IDLE
    };
    // the bodies take the velocity of the vehicles when they are made
    let mut physics = VehiclePhysics::default();
    run(&mut chunks, &mut physics, 4 * SECOND..10 * SECOND);
    let velocity = the_ship(&chunks).velocity;
    assert!(velocity.length() < 0.1, "stopped: {velocity}");
    let at = the_ship(&chunks).centre_of_mass();
    assert!(at.distance(start) > 0.1, "it drifted before it stopped");
    assert_eq!(solar.frame_of(at), Frame::Station(0));
}

/// The bug caught: a ship that leaves a station and comes back losing its speed beside it, or
/// thrown off as it crosses back into its frame.
#[test]
fn a_ship_flies_out_of_a_station_into_open_space_and_back_keeping_its_speed() {
    let (solar, mut chunks) = station_world(0);
    let station = &solar.stations[0];
    // near the edge of its domain, going out at 20 blocks a second
    let near_the_edge = station.middle() + WAY * (STATION_DOMAIN - 8.0);
    load_around(&mut chunks, near_the_edge, 2);
    let out = WAY * 20.0;
    sparrow(&mut chunks, near_the_edge);
    chunks.vehicles_mut().get_mut(SHIP).unwrap().velocity = out;
    let mut physics = VehiclePhysics::default();
    let frame = |chunks: &ChunkMap| solar.frame_of(the_ship(chunks).centre_of_mass());
    let mut tick = 0;
    while frame(&chunks) != Frame::Space {
        step(&mut physics, &mut chunks, tick);
        tick += 1;
        assert!(tick < 4 * SECOND, "it never left the station");
    }
    let time = chunks.planet_clock().at(tick as f64);
    let goes = solar.carried(station.middle(), time, true, IVec2::ZERO);
    let velocity = the_ship(&chunks).velocity;
    assert!(
        velocity.distance(goes + out) < 1.0,
        "out with the station's motion: {velocity}, {goes} + {out}"
    );

    // a turn back: it comes into the station again at its speed beside it
    for _ in 0..SECOND / 2 {
        step(&mut physics, &mut chunks, tick);
        tick += 1;
    }
    chunks.vehicles_mut().get_mut(SHIP).unwrap().velocity -= 2.0 * out;
    // the bodies take the velocity of the vehicles when they are made
    physics = VehiclePhysics::default();
    let came_back = tick;
    while frame(&chunks) == Frame::Space {
        step(&mut physics, &mut chunks, tick);
        tick += 1;
        assert!(tick < came_back + 4 * SECOND, "it never came back");
    }
    let velocity = the_ship(&chunks).velocity;
    assert!(
        velocity.distance(-out) < 1.0,
        "back in at its own speed: {velocity}, {}",
        -out
    );
    let at = the_ship(&chunks).centre_of_mass();
    assert!(at.distance(near_the_edge) < STATION_DOMAIN * 0.1, "{at}");
}

/// A ship of a service section, a tank and a port at `own` (a docking port or a connector),
/// its mouth facing `-Z`, as the docking tests make one.
fn craft(own: BlockId, pose: VehiclePose) -> Vehicle {
    let mut vehicle = Vehicle::from_blocks(
        [
            (
                IVec3::ZERO,
                facing_block(BlockId::ServiceSection, IVec3::NEG_Z),
            ),
            (
                IVec3::new(0, 0, 4),
                facing_block(BlockId::TankSection, IVec3::NEG_Z),
            ),
            (IVec3::new(0, -2, -3), facing_block(own, IVec3::NEG_Z)),
        ],
        pose,
    );
    vehicle.set_ergol(f32::INFINITY);
    vehicle
}

/// The bug caught: a port or a connector laid in the blocks of a station that founds no anchored
/// vehicle there, or that a ship coming to it in the station's frame never docks at.
#[test]
fn a_ship_docks_at_a_port_or_a_connector_laid_in_a_station() {
    use shared::vehicles::links::mouth;
    for (port, locks) in [(BlockId::DockingPort, false), (BlockId::Connector, true)] {
        let (solar, mut chunks) = station_world(2);
        let middle = solar.stations[0].middle().floor().as_ivec3();
        // laid in the world, its mouth toward +Z
        chunks.set_block(middle, facing_block(port, IVec3::Z));
        super::helm::found_on_cores(&mut chunks, &[middle], IVec2::ZERO);
        let (base, laid) = chunks
            .vehicles()
            .iter()
            .find(|(_, vehicle)| vehicle.anchored)
            .map(|(id, vehicle)| (id, vehicle.clone()))
            .unwrap_or_else(|| panic!("{port:?} founds an anchored vehicle"));
        let theirs = laid
            .pose
            .to_world(mouth(&laid, IVec3::ZERO).expect("a mouth").0);

        // a ship at rest a block before it, its own port facing it
        let mut ship = craft(port, VehiclePose::default());
        let own = mouth(&ship, IVec3::new(0, -2, -3)).expect("its mouth").0;
        ship.pose.translation = theirs + Vec3::Z * 1.0 - own;
        chunks.vehicles_mut().insert(SHIP, ship);
        let mut physics = VehiclePhysics::default();
        let mut tick = 0;
        while the_ship(&chunks).docked.is_none() {
            // its pilot locks a connector once it draws the ship, as the key does
            if locks && the_ship(&chunks).pulled.is_some() {
                super::links::couple(&mut chunks, SHIP);
            }
            step(&mut physics, &mut chunks, tick);
            tick += 1;
            assert!(tick < 4 * SECOND, "{port:?}: it never docked");
        }
        let (to, _, _) = the_ship(&chunks).docked.unwrap();
        assert_eq!(to, base, "{port:?}");
        // held there, in the station
        run(&mut chunks, &mut physics, tick..tick + SECOND);
        let ship = the_ship(&chunks);
        assert!(ship.docked.is_some(), "{port:?}");
        assert_eq!(solar.frame_of(ship.centre_of_mass()), Frame::Station(0));
        let gap = ship.pose.to_world(own).distance(theirs);
        assert!(gap < 0.1, "{port:?}: mouths {gap} apart");
    }
}

/// The bug caught: a ship parked in a station that is not there once the world is opened again,
/// or that leaves it then.
#[test]
fn a_ship_parked_in_a_station_is_saved_and_loaded_back_in_it() {
    use super::save::{load_vehicles, save_vehicles};
    use crate::world::block_numbers::SavedNumbers;
    let (solar, mut chunks) = station_world(2);
    let middle = solar.stations[0].middle();
    let at = middle + Vec3::new(12.25, -3.0, 7.5);
    sparrow(&mut chunks, at);
    let ship = chunks.vehicles_mut().get_mut(SHIP).unwrap();
    ship.pose.rotation = Quat::from_rotation_y(0.7);
    let saved = ship.clone();
    let tmp = tempfile::tempdir().unwrap();
    let numbers = SavedNumbers::open(None, None);
    save_vehicles(Some(tmp.path()), &chunks, &numbers.blocks);

    let (_, mut opened) = station_world(2);
    load_vehicles(tmp.path(), &mut opened, &numbers.blocks).unwrap();
    let loaded = the_ship(&opened);
    assert_eq!(loaded.pose, saved.pose);
    assert_eq!(loaded.len(), saved.len());
    let mut physics = VehiclePhysics::default();
    run(&mut opened, &mut physics, 0..2 * SECOND);
    let ship = the_ship(&opened);
    assert_eq!(solar.frame_of(ship.centre_of_mass()), Frame::Station(0));
    let moved = ship.centre_of_mass().distance(saved.centre_of_mass());
    assert!(moved < 0.05, "it stays where it was parked: {moved}");
}
