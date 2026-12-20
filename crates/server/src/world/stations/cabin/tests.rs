use bevy::prelude::*;
use shared::messages::{NetworkAction, PlayerFrameInput};
use shared::players::game_mode::{GameMode, MAX_HEALTH};
use shared::world::solar::station::{alcove_cell, End, OrbitKind, StationMsg, ThreadRefusal};
use shared::world::solar::{test_system, Frame};
use shared::world::{BlockData, BlockDirection, BlockId, Bodies};

use super::*;
use std::sync::Arc;

use crate::world::generation::WorldGenerator;
use bevy_renet::RenetServer;
use shared::features::FeatureCodec;
use shared::messages::ServerToClientMessage;

use crate::testing::{connect_local, send_input, tick_app};
use crate::world::data::ServerWorldMap;
use crate::world::simulation::LoadedGenerator;
use crate::world::stations::found_station;

/// The cell of the ground anchor of the tests.
const GROUND: IVec3 = IVec3::new(37, 70, -21);
/// Who calls the cabin, who stands by, who stands farther, and who waits in the station.
const RIDER: PlayerId = 1;
const MATE: PlayerId = 2;
const BYSTANDER: PlayerId = 3;
const KEEPER: PlayerId = 4;
const TICK_MS: u64 = 1000 / shared::WORLD_TICKS_PER_SECOND;
/// The most world ticks a ride takes in the tests.
const MOST_TICKS: u32 = 300 * shared::WORLD_TICKS_PER_SECOND as u32;

/// A world with a fixed station over `GROUND`, a floor of stone around the ground anchor laid
/// on it, an orbital anchor in the station, its thread linked if `linked` (else held by the
/// ground anchor only), and the players
/// of the tests standing there: the map and the cell of the orbital anchor.
fn world(linked: bool) -> (ServerWorldMap, IVec3) {
    let mut chunks =
        ChunkMap::with_loaded_region(GROUND - IVec3::splat(32), GROUND + IVec3::splat(32));
    let solar = test_system();
    let (lowest, highest) = solar.station_radii();
    let way = (solar.earth_point(GROUND.as_vec3() + 0.5, 0.0) - solar.centre).normalize();
    chunks.set_bodies(Bodies::default().with_solar(Some(solar.clone())));
    let mut world_map = ServerWorldMap {
        chunks,
        ..Default::default()
    };
    let at = solar.centre + way * (lowest + highest) / 2.0;
    let station = found_station(&mut world_map, "Spire", OrbitKind::Fixed, at).expect("founded");
    let orbital = alcove_cell(station.alcove) + IVec3::new(5, -9, 2);
    world_map
        .chunks
        .load_region(orbital - IVec3::splat(16), orbital + IVec3::splat(16));
    world_map.chunks.fill_box(
        GROUND - IVec3::new(8, 1, 8),
        GROUND + IVec3::new(8, -1, 8),
        BlockId::Stone,
    );
    for (end, cell) in [(End::Ground, GROUND), (End::Orbital, orbital)] {
        let block = end.block().expect("the anchors of the pack space");
        world_map
            .chunks
            .set_block(cell, BlockData::new(block, BlockDirection::Front));
        if linked || end == End::Ground {
            world_map.stations.list[0].thread.set(end, Some(cell));
        }
    }
    world_map.chunks.set_stations(&world_map.stations.list);
    let stand = |cell: IVec3| cell.as_vec3() + Vec3::new(0.5, 0.9 + 1e-3, 0.5);
    for (id, at, mode) in [
        (RIDER, stand(GROUND + IVec3::Y), GameMode::Survival),
        (
            MATE,
            stand(GROUND + IVec3::new(2, 0, -1)),
            GameMode::Survival,
        ),
        (
            BYSTANDER,
            stand(GROUND + IVec3::new(7, 0, 0)),
            GameMode::Survival,
        ),
        (
            KEEPER,
            stand(orbital + IVec3::new(3, 1, 0)),
            GameMode::Creative,
        ),
    ] {
        let mut player = Player::new(id, format!("p{id}"), at, Transform::from_translation(at));
        player.game_mode = mode;
        player.on_ground = true;
        world_map.players.insert(id, player);
    }
    (world_map, orbital)
}

/// One world tick: the rider presses `keys`, looking straight down at what it stands on, the
/// mate and the bystander press nothing.
fn tick(app: &mut App, time_ms: &mut u64, keys: &[NetworkAction]) {
    *time_ms += TICK_MS;
    for id in [RIDER, MATE, BYSTANDER] {
        let player = player(app, id);
        let eye = player.position + Vec3::Y * 0.7;
        let input = PlayerFrameInput {
            time_ms: *time_ms,
            delta_ms: TICK_MS,
            inputs: if id == RIDER {
                keys.iter().cloned().collect()
            } else {
                Default::default()
            },
            camera: Transform::from_translation(eye).looking_to(Vec3::NEG_Y, Vec3::Z),
            ..Default::default()
        };
        send_input(app, id, input);
    }
    app.update();
}

/// The server of the tests, its generator made already: one made at the first input would give
/// the map the bodies of the mods, none here, in place of the solar system of the tests.
fn app_of(world_map: ServerWorldMap) -> App {
    let mut app = tick_app(world_map, 0);
    app.insert_resource(LoadedGenerator(Arc::new(WorldGenerator::flat(1))));
    app
}

fn player(app: &App, id: PlayerId) -> Player {
    app.world().resource::<ServerWorldMap>().players[&id].clone()
}

fn frame_of(app: &App, at: Vec3) -> Option<Frame> {
    let map = app.world().resource::<ServerWorldMap>();
    map.chunks.solar().map(|solar| solar.frame_of(at))
}

/// The bugs caught: a linked anchor that takes nobody, a rider left falling midway, set down
/// off the far anchor or hurt by the ride, a mate standing by left behind, or someone farther
/// taken along.
#[test]
fn a_linked_anchor_takes_its_rider_and_the_players_by_it_up_to_the_orbital_anchor_unhurt() {
    let (world_map, orbital) = world(true);
    let mut app = app_of(world_map);
    let mut time_ms = 0;
    tick(&mut app, &mut time_ms, &[NetworkAction::RightClick]);
    assert!(
        player(&app, RIDER).footwork.cabin.is_some(),
        "the rider rides"
    );
    assert!(
        player(&app, MATE).footwork.cabin.is_some(),
        "the mate goes along"
    );
    assert!(player(&app, BYSTANDER).footwork.cabin.is_none());
    let mut ticks = 0;
    while [RIDER, MATE]
        .iter()
        .any(|id| player(&app, *id).footwork.cabin.is_some())
    {
        tick(&mut app, &mut time_ms, &[]);
        ticks += 1;
        assert!(
            ticks < MOST_TICKS,
            "never came: {}",
            player(&app, RIDER).position
        );
    }
    // a few more ticks, standing there
    for _ in 0..10 {
        tick(&mut app, &mut time_ms, &[]);
    }
    let top = orbital.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
    for id in [RIDER, MATE] {
        let rider = player(&app, id);
        assert_eq!(frame_of(&app, rider.position), Some(Frame::Station(0)));
        let feet = rider.position - Vec3::Y * (rider.height / 2.0);
        assert!((feet.y - top.y).abs() < 0.05, "{id}: feet at {feet}");
        assert!(
            (feet - top).with_y(0.0).length() < 1.5,
            "{id}: on or beside the anchor, at {feet}"
        );
        assert_eq!(rider.health, MAX_HEALTH, "{id} hurt");
    }
    let rider = player(&app, RIDER);
    assert!((rider.position - Vec3::Y * (rider.height / 2.0)).distance(top) < 0.05);
    let bystander = player(&app, BYSTANDER);
    assert_eq!(frame_of(&app, bystander.position), Some(Frame::Earth));
}

/// The bug caught: a cabin that leaves from an anchor whose thread is not linked, or a player
/// not told why nothing happens.
#[test]
fn an_unlinked_anchor_takes_nobody_and_tells_why() {
    let (world_map, _) = world(false);
    let mut app = app_of(world_map);
    let mut client = connect_local(&mut app, RIDER);
    let mut time_ms = 0;
    let before = player(&app, RIDER).position;
    tick(&mut app, &mut time_ms, &[NetworkAction::RightClick]);
    for id in [RIDER, MATE] {
        assert!(player(&app, id).footwork.cabin.is_none());
    }
    assert!(player(&app, RIDER).position.distance(before) < 0.1);
    let mut told = Vec::new();
    for packet in app
        .world_mut()
        .resource_mut::<RenetServer>()
        .get_packets_to_send(RIDER)
        .unwrap()
    {
        client.process_packet(&packet);
    }
    for channel in shared::STC_CHANNELS {
        while let Some(payload) = client.receive_message(channel) {
            if let Ok(ServerToClientMessage::Feature(msg)) =
                shared::payload_to_game_message(&payload)
            {
                told.extend(StationMsg::decode(&msg).ok());
            }
        }
    }
    assert!(
        told.contains(&StationMsg::ThreadRefused(ThreadRefusal::Unlinked)),
        "{told:?}"
    );
}
