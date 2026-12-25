//! A server of the official network (`--ephemeral --world-type void`): it writes nothing but its
//! journal, and a player joins it with nothing, however often it comes back.

use shared::players::Inventory;
use shared::world::{WorldGenSettings, WorldPreset};
use shared::{GameFolderPaths, GameServerConfig, ModSource, NewWorldSettings, ServerAuth};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::pack_harness::{TestClient, WAIT_TIMEOUT};

/// Every file and folder under `dir`, sorted, but for the journals, which an ephemeral server keeps
/// (`docs/rfcs/reruns.md`, D1).
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut left = vec![dir.to_path_buf()];
    while let Some(dir) = left.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.ends_with("journals") {
                continue;
            }
            if path.is_dir() {
                left.push(path.clone());
            }
            found.push(path);
        }
    }
    found.sort();
    found
}

/// Starts an ephemeral void server whose operators are `ops` in a game folder of its own, and
/// returns that folder and the address of the server. Nothing stops it: its thread lasts until
/// the test ends.
fn start_server(ops: &str) -> (tempfile::TempDir, SocketAddr) {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join(server::OPS_FILE), ops).unwrap();
    let paths = GameFolderPaths {
        game_folder_path: tmp.path().to_path_buf(),
        assets_folder_path: tmp.path().join("assets"),
    };
    let socket =
        server::acquire_local_ephemeral_udp_socket(IpAddr::V4(Ipv4Addr::LOCALHOST)).unwrap();
    let addr = socket.local_addr().unwrap();
    let config = GameServerConfig {
        world_name: "lobby".to_string(),
        is_solo: false,
        solo_host: None,
        saves: None,
        max_render_distance: shared::DEFAULT_MAX_RENDER_DISTANCE,
        max_players: shared::MAX_PLAYERS,
        new_world: NewWorldSettings {
            seed: Some(1),
            generation: Some(WorldGenSettings {
                preset: WorldPreset::Void,
                villages: false,
                dungeons: false,
                ..Default::default()
            }),
            ..Default::default()
        },
        auth: ServerAuth::Offline,
        content: Default::default(),
        mods: ModSource::Off,
    };
    let options = server::ServerOptions {
        ephemeral: true,
        ..Default::default()
    };
    thread::spawn(move || {
        server::init_with_options(socket, None, config, paths, None, options).unwrap()
    });
    (tmp, addr)
}

impl TestClient {
    /// The next inventory of its player the server tells it of.
    fn next_inventory(&mut self) -> Inventory {
        self.wait_for_player("the inventory", |update| update.inventory.clone())
    }
}

#[test]
fn an_ephemeral_server_writes_nothing_and_a_player_comes_back_with_nothing() {
    let (game_folder, address) = start_server(r#"["Alice"]"#);
    let before = files_under(game_folder.path());
    assert_eq!(before, [game_folder.path().join(server::OPS_FILE)]);

    let mut alice = TestClient::enter(address, "Alice", 1, false);
    assert!(alice.next_inventory().inner.is_empty());
    alice.chat("/give dirt 5");
    alice.answer("Gave");
    let start = Instant::now();
    while alice.next_inventory().inner.is_empty() {
        assert!(start.elapsed() < WAIT_TIMEOUT, "the dirt never came");
    }
    // a whole world of rules for the network, and the mode of its maps
    alice.chat("/gamerule hunger false");
    assert_eq!(alice.answer("hunger"), "hunger set to false");
    alice.chat("/gamemode adventure");
    assert_eq!(alice.answer("Game mode"), "Game mode set to adventure");
    // leaving saves the world and the player, which an ephemeral server drops
    alice.leave();

    let mut alice = TestClient::enter(address, "Alice", 1, false);
    let inventory = alice.next_inventory();
    assert!(
        inventory.inner.is_empty(),
        "the player came back with {:?}",
        inventory.inner
    );
    alice.leave();
    // the writer had the time to write, had it been one
    thread::sleep(Duration::from_millis(500));
    assert_eq!(files_under(game_folder.path()), before);
}
