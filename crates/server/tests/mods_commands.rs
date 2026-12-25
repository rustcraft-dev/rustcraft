//! The commands of the mods, through a real server: a solo server on a temporary assets folder
//! that holds the content files of the game and the probe pack (`fixtures/packs/probe`), whose
//! `gameplay.wasm` answers `/probe`. Every test installs the same content (the game's and
//! `probe.ron`), so that they can share their process.

use std::path::Path;
use std::thread;

use bevy::math::IVec3;
use server::mods::testing;
use shared::messages::ServerToClientMessage;
use shared::world::BlockId;
use shared::{GameFolderPaths, GameServerConfig, ModSource};

use crate::pack_harness::{probe_folder, serve, solo_config, TestClient};

/// Starts a solo server of `paths`, which reads its content files and runs its packs' mods.
fn start_server(paths: &GameFolderPaths) -> (std::net::SocketAddr, thread::JoinHandle<()>) {
    let config = GameServerConfig {
        mods: ModSource::Packs,
        ..solo_config("probed")
    };
    serve(paths, config)
}

#[test]
fn a_mod_command_answers_and_changes_the_world() {
    let (_tmp, paths) = probe_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");

    let at: Vec<i32> = client
        .ask("/probe where")
        .split_whitespace()
        .map(|word| word.parse().unwrap())
        .collect();
    let at = IVec3::new(at[0], at[1], at[2]);
    // two blocks above the head, in a chunk the player is in or next to
    let cell = at + IVec3::new(0, 3, 0);
    let set = format!("/probe set {} {} {} probe_block", cell.x, cell.y, cell.z);
    assert_eq!(client.ask(&set), "ok");
    let probe_block = BlockId::from_name("probe_block").expect("the probe pack's block");
    client.wait_for("the probe block", |m| match m {
        ServerToClientMessage::BlockUpdates(updates) => updates
            .updates
            .iter()
            .any(|u| u.position == cell && u.block.map(|b| b.id) == Some(probe_block))
            .then_some(()),
        _ => None,
    });
    assert_eq!(client.ask("/probe count"), "3");
    client.exit(server);
}

#[test]
fn a_pack_with_sources_and_no_wasm_is_told_to_the_operator() {
    let (_tmp, paths) = probe_folder();
    let ghost = paths.assets_folder_path.join("content/ghost/mod");
    std::fs::create_dir_all(&ghost).unwrap();
    std::fs::write(ghost.join("Cargo.toml"), "[workspace]\n").unwrap();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");

    let told = client.wait_for_chat();
    assert!(
        told.contains("ghost") && told.contains("just build-mods ghost"),
        "the pack and the command that builds it: {told}"
    );
    // the other packs run
    assert_eq!(client.ask("/probe count"), "1");
    client.exit(server);
}

#[test]
fn a_mod_built_for_another_version_of_the_api_is_told_to_be_rebuilt() {
    let (_tmp, paths) = probe_folder();
    std::fs::copy(
        testing::fixture("probe", "gameplay_old_api.wasm"),
        paths.assets_folder_path.join("content/probe/gameplay.wasm"),
    )
    .unwrap();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");

    let told = client.wait_for_chat();
    assert!(
        told.contains("not loaded") && told.contains("just build-mods probe"),
        "the pack is not loaded, and the command that rebuilds it: {told}"
    );
    assert_eq!(client.ask("/probe count"), "Unknown command: /probe count");
    client.exit(server);
}

#[test]
fn the_packs_of_a_folder_with_a_gameplay_wasm_are_loaded() {
    let tmp = tempfile::tempdir().unwrap();
    testing::copy_mod("probe", tmp.path());
    std::fs::create_dir_all(tmp.path().join("empty")).unwrap();
    let mods = server::mods::Mods::start(
        Some(Path::new(tmp.path())),
        server::mods::ModLimits::default(),
    );
    assert_eq!(mods.command_names(), ["probe", "probe-open"]);
}

/// The mods of the probe pack alone, and a world of 8 chunks with a player at (1.5, 2.2, 3.5).
fn probe_and_world() -> (server::mods::Mods, server::ServerWorldMap) {
    let dir = testing::fixture("probe", "gameplay.wasm");
    let mut mods = server::mods::Mods::start(None, Default::default());
    mods.load_pack("probe", dir.parent().unwrap()).unwrap();
    let mut world_map = server::ServerWorldMap {
        chunks: shared::world::ChunkMap::with_loaded_region(IVec3::ZERO, IVec3::new(8, 8, 8)),
        ..Default::default()
    };
    let player = shared::players::Player::new(
        1,
        "steve".into(),
        bevy::math::Vec3::new(1.5, 2.2, 3.5),
        Default::default(),
    );
    world_map.players.insert(1, player);
    (mods, world_map)
}

#[test]
fn a_mod_reads_the_block_a_player_is_in_and_fills_boxes_from_it() {
    let (mut mods, mut world_map) = probe_and_world();
    assert_eq!(
        mods.run_command("probe where", 1, &mut world_map)
            .as_deref(),
        Some("1 2 3")
    );

    let answer = mods.run_command(
        "probe fill 2 0 0 2 1 0 stone 0 3 -1 0 3 -1 sand",
        1,
        &mut world_map,
    );

    assert_eq!(answer.as_deref(), Some("ok"));
    let block = |x, y, z| {
        world_map
            .chunks
            .get_block(IVec3::new(x, y, z))
            .map(|b| b.id)
    };
    assert_eq!(block(3, 2, 3), Some(BlockId::Stone));
    assert_eq!(block(3, 3, 3), Some(BlockId::Stone));
    assert_eq!(block(3, 4, 3), None);
    assert_eq!(block(1, 5, 2), Some(BlockId::Sand));
    assert_eq!(
        mods.run_command("castle", 1, &mut world_map),
        None,
        "a command no mod has is the game's"
    );
}
