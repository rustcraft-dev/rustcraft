//! The Space pack (`assets/content/space`) on a new world: its worldgen gives the map the vault
//! and the solar system, and lays the planets' ground at their homes and the asteroids in their
//! ring, through the generator the server makes. The `.wasm` is built by `just build-mods space`, which `just test` and
//! `just check` run first.

use std::collections::HashMap;

use bevy::math::{IVec3, Vec3};
use shared::content::{install, Content};
use shared::gravity::Gravity;
use shared::world::{BlockData, BlockDirection, BlockId, Chunk, ChunkMap, WorldSeed};

use crate::pack_harness::*;

const SEED: u32 = 7;

/// A game folder with Space, whose world was never started, its content installed in this
/// process (the pack's mod names its blocks).
fn space() -> (tempfile::TempDir, shared::GameFolderPaths) {
    let (tmp, paths) = game_folder(&source_content().join("space"), "space");
    let content = paths.assets_folder_path.join("content");
    let (loaded, ..) = Content::load_packs(&content.join("rustcraft"), None).unwrap();
    install(loaded);
    (tmp, paths)
}

/// The block at `at` of the chunks of `generator`, `None` for air, each chunk made once.
fn block(
    generator: &server::WorldGenerator,
    chunks: &mut HashMap<IVec3, Chunk>,
    at: IVec3,
) -> Option<BlockId> {
    let chunk = chunks
        .entry(at.div_euclid(IVec3::splat(16)))
        .or_insert_with_key(|pos| generator.generate_chunk(*pos));
    chunk.get(at.rem_euclid(IVec3::splat(16))).map(|b| b.id)
}

/// A worldgen saved while the server runs brings its planets, as it brings the rest.
#[test]
fn a_worldgen_reloaded_brings_its_solar_system() {
    let (tmp, paths) = space();
    let built = paths.assets_folder_path.join("content/space/worldgen.wasm");
    let aside = tmp.path().join("worldgen.wasm");
    std::fs::rename(&built, &aside).unwrap();
    let (_generator, mut mods) = generator_and_mods(&paths, SEED);
    let mut world_map = server::ServerWorldMap::default();
    mods.set_worldgen_on(&mut world_map.chunks);
    assert_eq!(world_map.chunks.solar(), None);

    std::fs::rename(&aside, &built).unwrap();
    mods.reload_saved(&mut world_map);
    let solar = world_map.chunks.solar();
    assert!(solar.is_some_and(|solar| !solar.planets.is_empty()));
}

#[test]
fn a_world_with_space_has_its_vault_and_planets_whose_ground_never_turns_the_gravity() {
    let (_tmp, paths) = space();
    let (generator, mods) = generator_and_mods(&paths, SEED);
    let mut map = ChunkMap::default();
    mods.set_worldgen_on(&mut map);

    let vault = map.vault().expect("the vault of the pack");
    let weight = |y: i32| map.world_pull(y as f32).weight;
    assert!(weight(vault.void_bottom + 1) < weight(0));
    let solar = map.solar().expect("the solar system of the pack").clone();
    assert_eq!(solar.check(), Ok(()));
    assert!(solar.planets.len() > 1, "{:?}", solar.planets);
    let mut chunks = HashMap::new();
    for planet in &solar.planets {
        let sheets = planet.sheets;
        let sheets = sheets.unwrap_or_else(|| panic!("{}: a ball of six ways down", planet.id));
        let mut ground = |x: i32, z: i32| {
            (sheets.bottom..sheets.sea + 100)
                .rev()
                .find(|&y| block(&generator, &mut chunks, IVec3::new(x, y, z)).is_some())
                .unwrap_or_else(|| panic!("{}: no ground at {x} {z}", planet.id))
        };
        for face in 0..6 {
            let centre = sheets.centre(face);
            let top = ground(centre.x, centre.y);
            let feet = Vec3::new(centre.x as f32, top as f32 + 2.0, centre.y as f32);
            // from its middle to its edges and its corners, whatever pulled before
            let aside = sheets.half() as f32 - 6.0;
            for (x, z) in [(0.0, 0.0), (aside, 0.0), (0.0, -aside), (-aside, aside)] {
                for before in Gravity::ALL {
                    let pull = map.bodies().pull(feet + Vec3::new(x, 0.0, z), before);
                    let pull = pull.unwrap_or_else(|| panic!("{}: no pull", planet.id));
                    assert_eq!(pull.gravity, Gravity::Down, "{}", planet.id);
                    assert!(pull.weight > 0.0);
                }
            }
            assert!(!solar.is_open(feet.as_ivec3().div_euclid(IVec3::splat(16))));
            // its land goes on over an edge: no step there but the relief's
            for along in [-90, -20, 45, 100] {
                let here = IVec3::new(centre.x + sheets.half() - 1, top, centre.y + along);
                let past = map.globes().cell(here + IVec3::X);
                assert_ne!(past, here + IVec3::X);
                let step = (ground(here.x, here.z) - ground(past.x, past.z)).abs();
                assert!(step <= 4, "{}: {step} at {here} then {past}", planet.id);
            }
        }
    }
}

#[test]
fn the_open_space_is_empty_but_for_the_ring_of_asteroids() {
    let (_tmp, paths) = space();
    let (generator, mods) = generator_and_mods(&paths, SEED);
    let solar = mods.solar().expect("the solar system of the pack");
    let belt = solar.belt.expect("the ring");
    let chunk_at = |at: Vec3| at.floor().as_ivec3().div_euclid(IVec3::splat(16));
    let empty = |chunk: IVec3| generator.generate_chunk(chunk).is_empty();
    // what the ships fly through without waiting for it holds nothing
    for k in 0..40 {
        let turn = bevy::math::Quat::from_rotation_z(k as f32 * 0.9);
        let out = [belt.inner - 200.0, belt.outer + 200.0][k % 2];
        let chunk = chunk_at(solar.centre + turn * (Vec3::X * out));
        assert!(solar.is_open(chunk), "{chunk}");
        assert!(empty(chunk), "{chunk}");
    }
    // and the ring holds some
    let middle = (belt.inner + belt.outer) / 2.0;
    let rocks = (0..400)
        .map(|k| {
            chunk_at(
                solar.centre
                    + Vec3::new(
                        k as f32 * 16.0 % 320.0,
                        middle,
                        (k / 20) as f32 * 16.0 - 160.0,
                    ),
            )
        })
        .filter(|&chunk| !empty(chunk))
        .count();
    assert!(rocks > 0);
}

/// The bugs caught: the moon of a world saved when it was a ball without the base built there,
/// or with a hole where somebody had once flown, and the player who had gone to sleep on it left
/// in the void.
#[test]
fn a_base_of_the_moon_of_an_older_world_is_found_on_its_new_ground_with_who_was_there() {
    let (_tmp, paths) = space();
    const OLD_SEED: u32 = 42;
    let (_, mods) = generator_and_mods(&paths, OLD_SEED);
    let moon = mods.solar().expect("the solar system of the pack").planets[0].clone();
    let sheets = moon.sheets.expect("the sheets of the moon");
    // where the released game hung it in a world of this seed
    let floor = IVec3::new(258, 4200 + 197, -757);
    let world = paths.game_folder_path.join("saves").join(WORLD);
    let chunks = world.join("chunks");
    std::fs::create_dir_all(&chunks).unwrap();
    let mut saved: HashMap<IVec3, Chunk> = HashMap::new();
    for (x, z) in (-2..=2).flat_map(|x| (-2..=2).map(move |z| (x, z))) {
        let cell = floor + IVec3::new(x, 0, z);
        let chunk = saved.entry(cell.div_euclid(IVec3::splat(16))).or_default();
        let planks = BlockData::new(BlockId::OakPlanks, BlockDirection::Front);
        chunk.set(cell.rem_euclid(IVec3::splat(16)), planks);
    }
    // the air somebody flew through where its ground is now
    saved.insert(IVec3::new(2, sheets.sea / 16 - 1, 2), Chunk::default());
    for (at, chunk) in &saved {
        server::write_chunk_in_region(&chunks, *at, chunk).unwrap();
    }
    let mut meta = server::WorldMeta::new(WORLD.into(), WorldSeed(OLD_SEED), 0, HashMap::new());
    meta.format_version = 9;
    server::write_meta(&world, &meta).unwrap();

    let bed = floor.as_vec3() + Vec3::new(0.5, 2.0, 0.5);
    let (mut client, server) = join_at(&paths, OLD_SEED, bed);
    let at = client.wait_for_player("its place on the new moon", |player| {
        Some(player.movement.position).filter(|at| sheets.holds(*at))
    });
    let under = at.floor().as_ivec3();
    client.wait_for_world("the floor of the base", |world| {
        (1..6).any(|by| block_of(world, under - IVec3::Y * by) == Some(BlockId::OakPlanks))
    });
    let dug = IVec3::new(40, sheets.sea - 12, 40);
    client.wait_for_world("the ground where one flew", |world| {
        block_of(world, dug).is_some()
    });
    client.exit(server);
}

/// The bug caught: an alcove of the orbital stations that meets the home of a planet, or that
/// the worldgen fills, where a station would lose its blocks or find others'.
#[test]
fn every_alcove_of_the_stations_is_free_and_generated_empty() {
    use shared::world::solar::station::{alcoves, build_cube};
    let (_tmp, paths) = space();
    let (generator, mods) = generator_and_mods(&paths, SEED);
    let solar = mods.solar().expect("the solar system of the pack");
    for alcove in alcoves() {
        assert!(solar.alcove_fits(alcove), "{alcove}");
        // the chunks of its middle and of the corners of the cube one builds in
        let (low, high) = build_cube(alcove);
        let corners =
            (0..8).map(|i| low + (high - low) * IVec3::new(i & 1, i >> 1 & 1, i >> 2 & 1));
        for cell in corners.chain([(low + high) / 2]) {
            let chunk = generator.generate_chunk(cell.div_euclid(IVec3::splat(16)));
            assert!(chunk.is_empty(), "{alcove}: the chunk of {cell}");
        }
    }
}

/// The bug caught: stations lost when their world opens, or a client that is not told of them
/// and throws its player out of one's frame.
#[test]
fn a_joining_player_is_sent_the_stations_its_world_kept() {
    use server::stations::{found_station, Stations};
    use shared::messages::ServerToClientMessage;
    use shared::world::solar::station::OrbitKind;
    use shared::world::Bodies;
    let (_tmp, paths) = space();
    let (_, mods) = generator_and_mods(&paths, SEED);
    let world = paths.game_folder_path.join("saves").join(WORLD);
    let mut chunks = ChunkMap::default();
    chunks.set_bodies(Bodies::default().with_solar(mods.solar()));
    let mut world_map = server::ServerWorldMap {
        saved: Some(world.clone()),
        chunks,
        ..Default::default()
    };
    let solar = world_map.chunks.solar().unwrap().clone();
    let (lowest, highest) = solar.station_radii();
    let at = solar.centre + Vec3::new(0.6, 0.0, 0.8) * (lowest + highest) / 2.0;
    let station = found_station(&mut world_map, "Halo", OrbitKind::Fixed, at).expect("founded");
    assert_eq!(
        Stations::load(&world).list(),
        std::slice::from_ref(&station)
    );

    let (mut client, server) = join_at(&paths, SEED, Vec3::new(0.5, 300.0, 0.5));
    let given = client.wait_for("the answer to the join", |m| match m {
        ServerToClientMessage::AuthRegisterResponse(answer) => answer.solar.clone(),
        _ => None,
    });
    assert_eq!(given.stations, std::slice::from_ref(&station));
    let sent = client.wait_for("the stations", |m| match m {
        ServerToClientMessage::Stations(stations) => Some(stations.clone()),
        _ => None,
    });
    assert_eq!(sent, std::slice::from_ref(&station));
    // and its picture from afar, of no block: none was built in it
    let picture = client.wait_for("the picture of the station", |m| match m {
        ServerToClientMessage::StationPicture { id, picture } => {
            (*id == station.id).then(|| picture.clone())
        }
        _ => None,
    });
    assert!(picture.is_empty(), "{picture:?}");
    client.exit(server);
}

/// The bug caught: the thread of a station lost when its world opens, or not told to a joining
/// client, which would draw no cable and let its player lay a second one.
#[test]
fn a_joining_player_is_sent_the_thread_its_world_kept() {
    use server::stations::{found_station, lay_anchors, Stations};
    use shared::messages::ServerToClientMessage;
    use shared::world::solar::station::{alcove_cell, End, OrbitKind, StationMsg};
    use shared::world::Bodies;
    let (_tmp, paths) = space();
    let (_, mods) = generator_and_mods(&paths, SEED);
    let world = paths.game_folder_path.join("saves").join(WORLD);
    let mut chunks = ChunkMap::default();
    chunks.set_bodies(Bodies::default().with_solar(mods.solar()));
    let mut world_map = server::ServerWorldMap {
        saved: Some(world.clone()),
        chunks,
        ..Default::default()
    };
    // founded straight over the ground anchor to be
    let ground = IVec3::new(100, 80, -50);
    let solar = world_map.chunks.solar().unwrap().clone();
    let (lowest, highest) = solar.station_radii();
    let time = world_map
        .chunks
        .planet_clock()
        .at(world_map.realtime as f64);
    let way = (solar.earth_point(ground.as_vec3() + 0.5, time) - solar.centre).normalize();
    let at = solar.centre + way * (lowest + highest) / 2.0;
    let station = found_station(&mut world_map, "Spire", OrbitKind::Fixed, at).expect("founded");
    let aboard = alcove_cell(station.alcove) + IVec3::new(3, -4, 6);
    for (end, cell) in [(End::Ground, ground), (End::Orbital, aboard)] {
        world_map.chunks.load_region(cell, cell);
        let block = end.block().expect("the anchors of the pack");
        world_map
            .chunks
            .set_block(cell, BlockData::new(block, BlockDirection::Front));
        world_map.anchors_laid.push((1, cell));
    }
    let told = lay_anchors(&mut world_map);
    assert!(
        matches!(
            told.last(),
            Some((1, StationMsg::Anchored { linked: true, .. }))
        ),
        "{told:?}"
    );
    let kept = Stations::load(&world).list()[0].thread;
    assert!(kept.is_linked());
    assert_eq!((kept.ground, kept.orbital), (Some(ground), Some(aboard)));

    let (mut client, server) = join_at(&paths, SEED, Vec3::new(0.5, 300.0, 0.5));
    let given = client.wait_for("the answer to the join", |m| match m {
        ServerToClientMessage::AuthRegisterResponse(answer) => answer.solar.clone(),
        _ => None,
    });
    assert_eq!(given.stations[0].thread, kept);
    let sent = client.wait_for("the stations", |m| match m {
        ServerToClientMessage::Stations(stations) => Some(stations.clone()),
        _ => None,
    });
    assert_eq!(sent[0].thread, kept);
    client.exit(server);
}
