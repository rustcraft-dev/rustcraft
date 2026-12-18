//! The gravity generator (`shared::world::gravity_generator`, `server::world::gravity_rooms`) on
//! a server without a network (`server::testing`), high in the void of a vault, where the world
//! weighs nothing as in a station: what it asks follows its room, and a player in the room of a
//! fed one falls to its floor, where one in the room of an unfed one floats.

use bevy::math::{IVec3, Vec3};
use bevy::prelude::{App, Transform};
use std::sync::Arc;

use server::mods::Mods;
use server::testing::{send_input, tick_app_with_mods};
use server::{ServerWorldMap, WorldGenerator};
use shared::fixed_step_ms;
use shared::messages::PlayerFrameInput;
use shared::players::{Player, PLAYER_HEIGHT};
use shared::world::power::PowerCell;
use shared::world::{BlockData, BlockDirection, BlockId, ChunkMap, Vault};

const ID: u64 = 1;
/// The bottom of the void of the vault: nothing weighs above it.
const VOID: i32 = 1500;
/// The lowest corner of the walls of the room: its floor's top is a block above.
const MIN: IVec3 = IVec3::new(0, VOID + 10, 0);
/// The height of the room inside.
const HIGH: i32 = 5;

fn generator_id() -> BlockId {
    BlockId::from_name("gravity_generator").expect("the gravity generator of the pack space")
}

/// A room of stone `side` cells across and `HIGH` high inside, from `MIN`, in the void, its
/// generator in its -X wall facing in, with a full battery behind it when `fed`, and a player
/// floating still in its middle, half way up: the world, the generator's place and the battery's.
fn room(side: i32, fed: bool) -> (ServerWorldMap, IVec3, IVec3) {
    let max = MIN + IVec3::new(side + 1, HIGH + 1, side + 1);
    let mut chunks = ChunkMap::with_loaded_region(MIN - IVec3::splat(20), max + IVec3::splat(20));
    chunks.set_vault(Vault::new(VOID - 1100, VOID));
    for x in MIN.x..=max.x {
        for y in MIN.y..=max.y {
            for z in MIN.z..=max.z {
                let pos = IVec3::new(x, y, z);
                if pos.cmpeq(MIN).any() || pos.cmpeq(max).any() {
                    chunks.set_block(pos, BlockData::new(BlockId::Stone, BlockDirection::Front));
                }
            }
        }
    }
    let at = MIN + IVec3::new(0, 2, side / 2 + 1);
    chunks.set_block(at, BlockData::new(generator_id(), BlockDirection::Right));
    chunks.insert_power_cell(at, PowerCell::default());
    let battery = at - IVec3::X;
    if fed {
        chunks.set_block(
            battery,
            BlockData::new(BlockId::Battery, BlockDirection::Front),
        );
        chunks.insert_power_cell(
            battery,
            PowerCell {
                energy: BlockId::Battery.power_props().capacity,
                ..Default::default()
            },
        );
    }
    let mut world_map = ServerWorldMap {
        name: "gravity".into(),
        chunks,
        ..Default::default()
    };
    let middle = MIN.as_vec3() + Vec3::new(side as f32 / 2.0 + 1.0, 0.0, side as f32 / 2.0 + 1.0);
    let centre = middle + Vec3::Y * (1.0 + HIGH as f32 / 2.0 + PLAYER_HEIGHT / 2.0);
    let player = Player::new(ID, "Ada".into(), centre, Transform::default());
    world_map.players.insert(ID, player);
    (world_map, at, battery)
}

/// A server of `world_map`, its generator made already: one made at the first input would give
/// the map the vault of its mods, none.
fn server(world_map: ServerWorldMap) -> App {
    let generator = Arc::new(WorldGenerator::flat(1));
    tick_app_with_mods(
        world_map,
        1,
        Mods::start(None, Default::default()),
        generator,
    )
}

fn player(app: &App) -> &Player {
    &app.world().resource::<ServerWorldMap>().players[&ID]
}

/// Runs `ticks` world ticks, the player sending an input that does nothing at each.
fn ticks(app: &mut App, ticks: u32) {
    for _ in 0..ticks {
        let seq = player(app).last_input_seq + 1;
        send_input(
            app,
            ID,
            PlayerFrameInput {
                seq,
                delta_ms: fixed_step_ms(u64::from(seq)),
                ..Default::default()
            },
        );
        app.update();
    }
}

/// What the battery behind the generator of a room `side` cells across gave in a few seconds.
fn drawn(side: i32) -> u64 {
    let (world_map, _, battery) = room(side, true);
    let mut app = server(world_map);
    let energy = |app: &App| {
        app.world()
            .resource::<ServerWorldMap>()
            .chunks
            .power_cell(battery)
            .map_or(0, |cell| cell.energy)
    };
    let before = energy(&app);
    ticks(&mut app, 60);
    before - energy(&app)
}

/// The bug caught: a generator that asks as much for any room, or nothing.
#[test]
fn the_power_a_generator_asks_grows_with_its_room() {
    let (small, large) = (drawn(4), drawn(9));
    assert!(small > 0, "it asks for its room");
    assert!(large > small, "{large} for {small}");
}

/// The bugs caught: a generator's room in which a player does not fall, falls through the floor,
/// or falls where the generator is not fed.
#[test]
fn a_player_in_the_room_of_a_fed_generator_falls_to_its_floor_and_one_unfed_floats() {
    let floor = (MIN.y + 1) as f32;
    let (world_map, ..) = room(6, true);
    let mut app = server(world_map);
    let start = player(&app).position;
    let mut landed = false;
    for _ in 0..200 {
        ticks(&mut app, 1);
        if player(&app).on_ground {
            landed = true;
            break;
        }
    }
    let me = player(&app);
    assert!(landed, "it lands, at {}", me.position);
    assert!(me.position.y < start.y);
    let feet = me.position.y - PLAYER_HEIGHT / 2.0;
    assert!(
        (feet - floor).abs() < 0.05,
        "its feet at {feet}, on {floor}"
    );
    assert_eq!(me.weight, 1.0, "it weighs as on the ground");

    let (world_map, ..) = room(6, false);
    let mut app = server(world_map);
    ticks(&mut app, 60);
    let me = player(&app);
    assert!(!me.on_ground);
    assert!((me.position.y - start.y).abs() < 0.01, "it floats");
}
