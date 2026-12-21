//! A benchmark of `vehicle_physics_system` over the vehicles of a saved world, as they rest
//! there. `cargo test` skips it; run it in release, with the game folder that holds the world
//! and its name:
//!
//! ```sh
//! RUSTCRAFT_BENCH_GAME=<game folder> RUSTCRAFT_BENCH_WORLD=<world> \
//!   cargo test -p server --release --lib bench_resting_vehicles -- --ignored --nocapture
//! ```
//!
//! The world is read, never written: give it a copy all the same.

use std::time::Instant;

use bevy::math::{IVec3, Vec3};
use bevy::prelude::Transform;
use shared::messages::PlayerId;
use shared::players::Player;
use shared::world::global_block_to_chunk_pos;
use shared::NewWorldSettings;

use super::*;
use crate::world::chunk_files::read_chunk;
use crate::world::data::world_dir;

/// How far around each vehicle the chunks of the world are loaded, in chunks, as the render
/// distance of a player standing among them loads them.
const LOADED_AROUND: i32 = 3;

/// The world named by the environment, its chunks around its vehicles loaded from its files, and
/// one player standing beside its first vehicle, or far from them all when `player_far`.
fn saved_world(player_far: bool) -> Option<ServerWorldMap> {
    let game = std::env::var("RUSTCRAFT_BENCH_GAME").ok()?;
    let world = std::env::var("RUSTCRAFT_BENCH_WORLD").ok()?;
    let paths = shared::paths::GameFolderPaths {
        game_folder_path: game.into(),
        assets_folder_path: shared::paths::source_assets(),
    };
    let (mut map, ..) =
        crate::init::load_world(&world, &paths, &NewWorldSettings::default(), false).ok()?;
    let chunks_dir = world_dir(&paths, &world).ok()?.join("chunks");
    let centres: Vec<Vec3> = map
        .chunks
        .vehicles()
        .iter()
        .map(|(_, vehicle)| vehicle.centre_of_mass())
        .collect();
    let mut wanted = std::collections::BTreeSet::new();
    for at in &centres {
        let centre = global_block_to_chunk_pos(&at.floor().as_ivec3());
        let r = LOADED_AROUND;
        for x in -r..=r {
            for y in -r..=r {
                for z in -r..=r {
                    wanted.insert((centre + IVec3::new(x, y, z)).to_array());
                }
            }
        }
    }
    for pos in wanted {
        let pos = IVec3::from_array(pos);
        if let Some(chunk) = read_chunk(&chunks_dir, pos) {
            map.chunks.insert_chunk(pos, chunk);
        }
    }
    map.chunks.take_changed_blocks();
    let at = if player_far {
        Vec3::new(100_000.0, 80.0, 100_000.0)
    } else {
        centres.first().copied().unwrap_or_default() + Vec3::new(4.0, 2.0, 4.0)
    };
    let id = PlayerId::default();
    map.players.insert(
        id,
        Player::new(id, "bench".into(), at, Transform::default()),
    );
    Some(map)
}

fn print_world(map: &ServerWorldMap, physics: &VehiclePhysics) {
    let vehicles = map.chunks.vehicles();
    let blocks: usize = vehicles.iter().map(|(_, v)| v.blocks().count()).sum();
    let anchored = vehicles.iter().filter(|(_, v)| v.anchored).count();
    let rails = vehicles.iter().filter(|(_, v)| v.on_rails).count();
    let resting = vehicles
        .iter()
        .filter(|(id, _)| physics.is_resting(*id))
        .count();
    println!(
        "{} vehicles ({blocks} blocks, {anchored} anchored, {rails} on rails, {resting} resting), \
         {} terrain chunks solid",
        vehicles.len(),
        physics.terrain_chunks()
    );
}

/// The cost of a tick of the system once the vehicles settled where they were saved: what a
/// world whose vehicles are all parked costs every tick.
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_resting_vehicles() {
    for player_far in [false, true] {
        let Some(map) = saved_world(player_far) else {
            println!("set RUSTCRAFT_BENCH_GAME and RUSTCRAFT_BENCH_WORLD");
            return;
        };
        let mut app = bevy::app::App::new();
        app.insert_resource(map);
        app.insert_resource(VehiclePhysics::default());
        app.insert_resource(RealtimeTick(0));
        app.add_systems(bevy::app::Update, vehicle_physics_system);
        // settles: bodies made, terrain made solid, those at rest fall asleep
        for tick in 0..600 {
            app.world_mut().resource_mut::<RealtimeTick>().0 = tick;
            app.update();
        }
        print_world(
            app.world().resource::<ServerWorldMap>(),
            app.world().resource::<VehiclePhysics>(),
        );
        let ticks = 600;
        let mut samples = Vec::new();
        for tick in 600..600 + ticks {
            app.world_mut().resource_mut::<RealtimeTick>().0 = tick;
            let start = Instant::now();
            app.update();
            samples.push(start.elapsed().as_secs_f64() * 1e3);
        }
        let total: f64 = samples.iter().sum();
        samples.sort_by(f64::total_cmp);
        println!(
            "player {}: {:.3} ms a tick on average (median {:.3}, max {:.3}): {:.1} ms a second at 60 Hz",
            if player_far { "far" } else { "among them" },
            total / ticks as f64,
            samples[samples.len() / 2],
            samples[samples.len() - 1],
            total / ticks as f64 * 60.0,
        );
        print_world(
            app.world().resource::<ServerWorldMap>(),
            app.world().resource::<VehiclePhysics>(),
        );
    }
}
