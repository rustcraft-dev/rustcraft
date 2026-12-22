use bevy::math::{IVec3, Vec3};
use bevy::transform::components::Transform;

use super::*;
use crate::messages::NetworkAction;
use crate::players::blocks::{simulate_player_block_interactions, CallerType};
use crate::players::movement::simulate_player_movement;
use crate::world::solar::station::{alcove_cell, OrbitKind, Thread};
use crate::world::solar::{round_test_system, test_system, PlanetClock};
use crate::world::{BlockData, BlockDirection, BlockId, Bodies, ItemId, ItemStack};

/// The cell of the ground anchor of the tests, in the middle of the first sheet of a round
/// Earth.
const GROUND: IVec3 = IVec3::new(37, 70, -21);
/// The real-time tick the rides of the tests start at.
const START: u64 = 4_000;
/// An input a real-time tick long.
const DELTA_MS: u64 = 1000 / crate::REALTIME_TICKS_PER_SECOND;

/// A world of `solar` with a fixed station over `GROUND`, its thread linked from an anchor on
/// `GROUND` to one in its alcove, the chunks around both anchors loaded, and its clock running:
/// the map and the cell of the orbital anchor.
fn world(solar: Solar) -> (ChunkMap, IVec3) {
    let mut chunks = ChunkMap::default();
    chunks.set_planet_clock(PlanetClock::running(9000, 50));
    let time = chunks.planet_clock().at(START as f64);
    let (lowest, highest) = solar.station_radii();
    let way = (solar.earth_point(GROUND.as_vec3() + 0.5, time) - solar.centre).normalize();
    let at = solar.centre + way * (lowest + highest) / 2.0;
    let mut station = solar
        .found_station((0, "Spire"), OrbitKind::Fixed, at, (time, 0))
        .expect("a fixed station over the ground");
    let orbital = alcove_cell(station.alcove) + IVec3::new(12, -7, 30);
    station.thread = Thread {
        orbital: Some(orbital),
        ground: Some(GROUND),
    };
    let mut solar = solar;
    solar.stations.push(station);
    for anchor in [GROUND, orbital] {
        chunks.load_region(anchor - IVec3::splat(8), anchor + IVec3::splat(8));
    }
    for (end, at) in [(End::Ground, GROUND), (End::Orbital, orbital)] {
        let block = end.block().expect("the anchors of the pack space");
        chunks.set_block(at, BlockData::new(block, BlockDirection::Front));
    }
    chunks.set_earth(solar.land);
    chunks.set_bodies(Bodies::default().with_solar(Some(solar)));
    (chunks, orbital)
}

/// A player standing on the top of the anchor at `anchor`.
fn standing_on_anchor(anchor: IVec3) -> Player {
    let at = standing_on(anchor + IVec3::Y, crate::players::PLAYER_HEIGHT);
    let mut player = Player::new(1, "rider".into(), at, Transform::from_translation(at));
    player.sky_anchor = Solar::anchor_of(at.x, at.z);
    player
}

/// One input of `player` at the real-time tick `tick`, with the keys `keys` held.
fn step(player: &mut Player, world: &ChunkMap, tick: u64, keys: &[NetworkAction]) {
    let input = PlayerFrameInput {
        delta_ms: DELTA_MS,
        inputs: keys.iter().cloned().collect(),
        camera: player.camera_transform,
        sim_tick: Some(tick),
        ..Default::default()
    };
    simulate_player_movement(player, world, &input);
}

/// Where the point `at` of the map is in space at `time`.
fn in_space(solar: &Solar, at: Vec3, time: f64) -> Vec3 {
    match solar.frame_of(at) {
        Frame::Earth => solar.earth_point(at, time),
        _ => solar.view(at, time, Solar::anchor_of(at.x, at.z)).at,
    }
}

/// What a ride did: the inputs it took, and the frames it went through, in order.
struct Ride {
    inputs: u64,
    frames: Vec<Frame>,
}

/// Rides the cabin `player` boarded at the tick `START`, every key that would let a walker go
/// held by turns, until it is set down: the ride never jumps in space by more than the cabin
/// and the frames move in an input.
fn ride(player: &mut Player, world: &ChunkMap) -> Ride {
    let solar = world.solar().expect("a solar system").clone();
    let clock = world.planet_clock();
    let keys = [
        NetworkAction::JumpOrFlyUp,
        NetworkAction::SneakOrFlyDown,
        NetworkAction::ToggleFlyMode,
        NetworkAction::Glide,
        NetworkAction::MoveForward,
    ];
    let mut frames = vec![solar.frame_of(player.position)];
    let mut tick = START;
    let cabin = player.footwork.cabin.expect("boarded");
    let anchors = |time: f64| {
        let ground = solar.earth_point(cabin.ground.as_vec3(), time);
        let station = &solar.stations[usize::from(cabin.station)];
        (ground, solar.station_place(station, time))
    };
    while player.footwork.cabin.is_some() {
        let before = in_space(&solar, player.position, clock.at(tick as f64));
        let moved_before = anchors(clock.at(tick as f64));
        tick += 1;
        let pressed = &keys[(tick as usize / 30) % keys.len()..][..1];
        step(player, world, tick, pressed);
        let time = clock.at(tick as f64);
        let moved_after = anchors(time);
        let frames_moved = moved_before
            .0
            .distance(moved_after.0)
            .max(moved_before.1.distance(moved_after.1));
        let jump = before.distance(in_space(&solar, player.position, time));
        let most = 2.0 * CABIN_SPEED * DELTA_MS as f32 / 1000.0 + frames_moved + 0.5;
        assert!(
            player.footwork.cabin.is_none() || jump <= most,
            "jumped {jump} at {} in {:?}",
            player.position,
            solar.frame_of(player.position)
        );
        let frame = solar.frame_of(player.position);
        if frames.last() != Some(&frame) {
            frames.push(frame);
        }
        assert!(
            tick < START + 600 * crate::REALTIME_TICKS_PER_SECOND,
            "never came"
        );
    }
    Ride {
        inputs: tick - START,
        frames,
    }
}

/// The bugs caught: a cabin that jumps or stops where it changes frames, that lets its rider go
/// on a key, that sets it down off its far anchor, falling, or in the wrong frame, or a ride
/// down that takes longer than up.
#[test]
fn a_cabin_rides_unbroken_through_the_frames_and_sets_its_rider_down_on_the_far_anchor() {
    for solar in [test_system(), round_test_system()] {
        let round = solar.land.is_some();
        let (world, orbital) = world(solar);
        let solar = world.solar().expect("a solar system").clone();
        let time = world.planet_clock().at(START as f64);

        let mut player = standing_on_anchor(GROUND);
        board(&mut player, &world, GROUND, 0, time).expect("a linked thread");
        let up = ride(&mut player, &world);
        assert_eq!(
            (up.frames.first(), up.frames.last()),
            (Some(&Frame::Earth), Some(&Frame::Station(0))),
            "round {round}"
        );
        assert!(up.frames.contains(&Frame::Space), "round {round}");
        let top = standing_on(orbital + IVec3::Y, player.height);
        assert!(player.position.distance(top) < 1e-3, "{}", player.position);
        assert_eq!(player.velocity, Vec3::ZERO);
        assert_eq!(player.fall_distance, 0.0);
        assert!(!player.is_flying);

        let time = world.planet_clock().at(START as f64);
        board(&mut player, &world, orbital, 0, time).expect("a linked thread");
        let down = ride(&mut player, &world);
        assert_eq!(
            (down.frames.first(), down.frames.last()),
            (Some(&Frame::Station(0)), Some(&Frame::Earth)),
            "round {round}"
        );
        let foot = standing_on(GROUND + IVec3::Y, player.height);
        assert!(player.position.distance(foot) < 1e-3, "{}", player.position);
        // standing on the anchor, it stays there
        for tick in 0..20 {
            step(&mut player, &world, START + tick, &[]);
        }
        assert!(player.on_ground && player.position.distance(foot) < 0.01);
        assert_eq!(player.fall_distance, 0.0);

        let (slow, fast) = (up.inputs.max(down.inputs), up.inputs.min(down.inputs));
        assert!(
            slow - fast <= slow / 20,
            "up {} down {}",
            up.inputs,
            down.inputs
        );
        // the cabin goes faster than a walk: the climb takes less than its length at the speed
        // of a cabin's slowest
        let length = Route::of(&solar, &player_cabin(GROUND, orbital), time)
            .expect("a path")
            .length();
        let slowest = length / CABIN_SLOW * crate::REALTIME_TICKS_PER_SECOND as f32;
        assert!((up.inputs as f32) < slowest, "{} inputs", up.inputs);
    }
}

/// The bug caught: a rider drawn through the cable, which runs up the middle of the cabin, or
/// two riders of one cabin in each other.
#[test]
fn no_seat_of_a_cabin_is_on_its_cable_nor_on_another_seat() {
    let player = standing_on_anchor(GROUND);
    for solar in [test_system(), round_test_system()] {
        let (world, orbital) = world(solar);
        let solar = world.solar().expect("a solar system").clone();
        let time = world.planet_clock().at(START as f64);
        let route = Route::of(&solar, &player_cabin(GROUND, orbital), time).expect("a path");
        for leg in 0..3 {
            let seats: Vec<Vec3> = (0..MAX_RIDERS).map(|seat| route.seat(leg, seat)).collect();
            for (rank, seat) in seats.iter().enumerate() {
                // across the cable, clear of it by the half of a body
                assert!(
                    seat.dot(route.ways[leg]).abs() < 1e-4,
                    "seat {rank} of leg {leg}"
                );
                assert!(
                    seat.length() > player.width / 2.0,
                    "seat {rank} of leg {leg}"
                );
                // and of every other seat by a whole body
                for other in &seats[rank + 1..] {
                    assert!(
                        seat.distance(*other) > player.width,
                        "seat {rank} of leg {leg}"
                    );
                }
            }
        }
    }
}

/// The bug caught: a rider set down on the top of the far anchor, in the cable that rises from
/// it, when there is a floor beside it to stand on.
#[test]
fn a_rider_is_set_down_beside_the_far_anchor_where_a_floor_holds_it() {
    let (mut world, orbital) = world(test_system());
    let floor = orbital + IVec3::X;
    world.set_block(floor, BlockData::new(BlockId::Stone, BlockDirection::Front));
    let time = world.planet_clock().at(START as f64);
    let mut player = standing_on_anchor(GROUND);
    board(&mut player, &world, GROUND, 0, time).expect("a linked thread");
    ride(&mut player, &world);
    let beside = standing_on(floor + IVec3::Y, player.height);
    assert!(
        player.position.distance(beside) < 1e-3,
        "{}",
        player.position
    );
}

fn player_cabin(ground: IVec3, orbital: IVec3) -> Cabin {
    Cabin {
        station: 0,
        ground,
        orbital,
        up: true,
        leg: 0,
        seat: 0,
        along: 0.0,
    }
}

/// The bug caught: a ride whose state is not all in the movement state the server sends, which
/// a client resuming from it (`MovementState`, as a replay does) would ride otherwise, corrected
/// at each state.
#[test]
fn a_ride_resumed_from_the_movement_state_goes_on_as_it_was_predicted() {
    for solar in [test_system(), round_test_system()] {
        let (world, _) = world(solar);
        let time = world.planet_clock().at(START as f64);
        let mut player = standing_on_anchor(GROUND);
        board(&mut player, &world, GROUND, 2, time).expect("a linked thread");
        let mut tick = START;
        let mut resumed = 0;
        while player.footwork.cabin.is_some() {
            tick += 1;
            if tick.is_multiple_of(97) {
                let state = player.movement_state();
                let mut other = standing_on_anchor(GROUND);
                other.set_movement_state(state);
                other.camera_transform = player.camera_transform;
                step(&mut other, &world, tick, &[]);
                step(&mut player, &world, tick, &[]);
                assert!(
                    other.movement_state().approx_eq(&player.movement_state()),
                    "{:?} for {:?}",
                    other.movement_state(),
                    player.movement_state()
                );
                resumed += 1;
            } else {
                step(&mut player, &world, tick, &[]);
            }
        }
        assert!(resumed > 10);
    }
}

/// The bugs caught: a cabin that leaves from an anchor whose thread has no other end, or from
/// a block of an anchor that holds no thread (put by a command).
#[test]
fn no_cabin_leaves_from_an_anchor_without_a_linked_thread() {
    let (mut world, _) = world(test_system());
    let time = world.planet_clock().at(START as f64);
    let lone = GROUND + IVec3::new(3, 0, 0);
    let block = End::Ground.block().expect("the anchors of the pack space");
    world.set_block(lone, BlockData::new(block, BlockDirection::Front));
    let mut player = standing_on_anchor(lone);
    assert_eq!(
        board(&mut player, &world, lone, 0, time),
        Err(ThreadRefusal::NoThread)
    );
    let mut solar = (**world.solar().expect("a solar system")).clone();
    solar.stations[0].thread.orbital = None;
    world.set_bodies(Bodies::default().with_solar(Some(solar)));
    let mut player = standing_on_anchor(GROUND);
    assert_eq!(
        board(&mut player, &world, GROUND, 0, time),
        Err(ThreadRefusal::Unlinked)
    );
    assert_eq!(player.footwork.cabin, None);
}

/// The bug caught: the right button held a moment too long (200 ms) on laying the second anchor
/// of a thread, which the same press then used: the cabin took the player away to the other end.
#[test]
fn the_press_that_lays_an_anchor_does_not_call_its_cabin() {
    let (mut world, orbital) = world(test_system());
    let link = |world: &mut ChunkMap, ground: Option<IVec3>| {
        let mut solar = (**world.solar().expect("a solar system")).clone();
        solar.stations[0].thread = Thread {
            orbital: Some(orbital),
            ground,
        };
        world.set_bodies(Bodies::default().with_solar(Some(solar)));
    };
    link(&mut world, None);
    world.remove_block(GROUND);
    let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
    world.set_block(GROUND - IVec3::Y, stone);

    let mut player = standing_on_anchor(GROUND + IVec3::new(2, -1, 0));
    let item = ItemId::from_name(End::Ground.block_name()).expect("the anchors of the pack space");
    player.inventory.inner.insert(
        0,
        ItemStack {
            item_id: item,
            item_type: item.get_default_type(),
            nb: 1,
        },
    );
    let eye = player.standing_eyes();
    let top = GROUND.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
    let camera = Transform::from_translation(eye).looking_at(top, Vec3::Y);
    let mut tick = START;
    let mut hold = |player: &mut Player, world: &mut ChunkMap, keys: &[NetworkAction]| {
        tick += 1;
        let input = PlayerFrameInput {
            delta_ms: DELTA_MS,
            inputs: keys.iter().cloned().collect(),
            camera,
            sim_tick: Some(tick),
            ..Default::default()
        };
        simulate_player_block_interactions(player, world, &input, CallerType::Server);
    };
    let press = [NetworkAction::RightClick];

    hold(&mut player, &mut world, &press);
    let laid = world.get_block(GROUND).and_then(|block| End::of(block.id));
    assert_eq!(laid, Some(End::Ground), "the anchor laid");
    // the server links the thread
    link(&mut world, Some(GROUND));
    for _ in 0..crate::REALTIME_TICKS_PER_SECOND {
        hold(&mut player, &mut world, &press);
        assert_eq!(player.footwork.cabin, None, "taken away by the same press");
    }
    // released and pressed again, it is called
    hold(&mut player, &mut world, &[]);
    hold(&mut player, &mut world, &press);
    assert!(player.footwork.cabin.is_some(), "the cabin called");
}
