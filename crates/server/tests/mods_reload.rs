//! The reload of the mods, through a real server: a solo server that watches a temporary assets
//! folder holding the content files of the game and the probe pack (`fixtures/packs/probe`).
//! A test puts another build of the probe in place of its `gameplay.wasm`, as
//! `tools/dev/build-mods.sh` does, and the server loads it with the state of the one it replaces.
//! The state is also kept with the world, across a restart.

use std::path::{Path, PathBuf};
use std::thread;

use server::mods::testing;
use shared::messages::ServerToClientMessage;
use shared::{ContentSource, GameFolderPaths, GameServerConfig, ModSource};

use crate::pack_harness::{probe_folder, serve, serve_with, solo_config, TestClient};

impl TestClient {
    /// Sends `line`, and returns the answer: the next chat message of the server, those that
    /// came before it left aside.
    fn ask_anew(&mut self, line: &str) -> String {
        self.inbox
            .retain(|m| !matches!(m, ServerToClientMessage::ChatMessage(_)));
        self.ask(line)
    }
}

/// A game folder of `probe_folder`, and the folder of the probe in it.
fn game_folder() -> (tempfile::TempDir, GameFolderPaths, PathBuf) {
    let (tmp, paths) = probe_folder();
    let probe = paths.assets_folder_path.join("content/probe");
    (tmp, paths, probe)
}

/// A solo server of the world `world`, which watches its content files and runs its packs' mods.
fn watching_config(world: &str) -> GameServerConfig {
    GameServerConfig {
        content: ContentSource::WatchedFiles,
        mods: ModSource::Packs,
        ..solo_config(world)
    }
}

fn start_server(paths: &GameFolderPaths) -> (std::net::SocketAddr, thread::JoinHandle<()>) {
    serve(paths, watching_config("reloaded"))
}

/// Puts `bytes` in place of the `gameplay.wasm` of `pack` at once, as `build-mods.sh` does:
/// written aside, then renamed.
fn replace_wasm(pack: &Path, bytes: &[u8]) {
    let tmp = pack.join("gameplay.wasm.tmp");
    std::fs::write(&tmp, bytes).unwrap();
    std::fs::rename(&tmp, pack.join("gameplay.wasm")).unwrap();
}

/// The bytes of the build `file` of the probe.
fn build(file: &str) -> Vec<u8> {
    std::fs::read(testing::fixture("probe", file)).unwrap()
}

#[test]
fn a_new_wasm_replaces_the_old_and_keeps_its_state() {
    let (_tmp, paths, probe) = game_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");
    for count in 1..=3 {
        assert_eq!(client.ask_anew("/probe count"), count.to_string());
    }
    assert_eq!(client.ask_anew("/probe version"), "1");

    replace_wasm(&probe, &build("gameplay_v2.wasm"));

    client.answer("Mod probe reloaded");
    assert_eq!(client.ask_anew("/probe version"), "2");
    assert_eq!(client.ask_anew("/probe count"), "4");
    client.exit(server);
}

#[test]
fn a_broken_wasm_keeps_the_old_instance() {
    let (_tmp, paths, probe) = game_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");
    assert_eq!(client.ask_anew("/probe count"), "1");

    // saved half-written, then something that is no component at all
    let v2 = build("gameplay_v2.wasm");
    for broken in [&v2[..v2.len() / 2], &[0x5a; 100][..]] {
        std::fs::write(probe.join("gameplay.wasm"), broken).unwrap();
        let told = client.answer("Mod probe");
        assert!(told.starts_with("Mod probe not reloaded: "), "{told}");
    }

    assert_eq!(client.ask_anew("/probe version"), "1");
    assert_eq!(client.ask_anew("/probe count"), "2");
    client.exit(server);
}

#[test]
fn a_state_the_new_mod_cannot_read_is_dropped_not_fatal() {
    let (_tmp, paths, probe) = game_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");
    assert_eq!(client.ask_anew("/probe count"), "1");
    assert_eq!(client.ask_anew("/probe count"), "2");

    replace_wasm(&probe, &build("gameplay_v3.wasm"));

    let warning = client.answer("Mod probe: ");
    assert!(
        warning.starts_with("Mod probe: the state was dropped: it does not decode"),
        "{warning}"
    );
    client.answer("Mod probe reloaded");
    assert_eq!(client.ask_anew("/probe version"), "3");
    assert_eq!(client.ask_anew("/probe count"), "1", "from init");
    client.exit(server);
}

#[test]
fn the_state_survives_a_restart_of_the_server() {
    let (_tmp, paths, _) = game_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");
    assert_eq!(client.ask_anew("/probe count"), "1");
    assert_eq!(client.ask_anew("/probe count"), "2");
    client.exit(server);
    let state = paths
        .game_folder_path
        .join("saves/reloaded/mods/probe.state");
    assert!(state.is_file(), "{} is saved", state.display());

    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");
    assert_eq!(client.ask_anew("/probe count"), "3");
    client.exit(server);
}

#[test]
fn a_disabled_mod_starts_again_on_reload() {
    let (_tmp, paths, _) = game_folder();
    let (addr, server) = start_server(&paths);
    let mut client = TestClient::join(addr, "prober");
    assert_eq!(client.ask_anew("/probe count"), "1");
    let told = client.ask_anew("/probe panic");
    assert!(told.starts_with("Mod probe disabled: "), "{told}");

    client.ask_anew("/reload");

    client.answer("Mod probe reloaded");
    assert_eq!(
        client.ask_anew("/probe count"),
        "1",
        "from init, without its state"
    );
    client.exit(server);
}

/// The mods of a folder holding the probe pack alone, the folder of the probe, and a world.
fn probe_mods() -> (
    tempfile::TempDir,
    server::mods::Mods,
    PathBuf,
    server::ServerWorldMap,
) {
    let tmp = tempfile::tempdir().unwrap();
    testing::copy_mod("probe", tmp.path());
    let mods = server::mods::Mods::start(Some(tmp.path()), Default::default());
    let probe = tmp.path().join("probe");
    (tmp, mods, probe, Default::default())
}

/// A `save-state` that fails leaves an instance that cannot be entered again: the mod is
/// disabled with the reason, on a reload as on a save of the world.
#[test]
fn a_mod_whose_save_state_fails_is_disabled_with_its_reason() {
    for on_reload in [true, false] {
        let (_tmp, mut mods, probe, mut world_map) = probe_mods();
        let answer = mods.run_command("probe panic-on-save", 1, &mut world_map);
        assert_eq!(answer.as_deref(), Some("ok"));

        if on_reload {
            replace_wasm(&probe, &build("gameplay_v2.wasm"));
            mods.reload_all(&mut world_map);
        } else {
            assert!(mods.save_states(&mut world_map).is_empty());
        }

        let told: Vec<String> = mods.take_notices().into_iter().map(|n| n.text).collect();
        let disabled = "Mod probe disabled: its save-state failed: probe panicked in save";
        assert!(told.iter().any(|t| t.starts_with(disabled)), "{told:?}");
        if on_reload {
            let not_reloaded = "Mod probe not reloaded: its save-state failed: ";
            assert!(told.iter().any(|t| t.starts_with(not_reloaded)), "{told:?}");
        }
        assert_eq!(told.len(), 1 + on_reload as usize, "{told:?}");
        assert!(mods.is_disabled("probe"));
        assert!(
            mods.save_states(&mut world_map).is_empty(),
            "not called again"
        );
        assert!(mods.take_notices().is_empty());
    }
}

/// A saved `.wasm` starts a disabled mod again only when it is its own and changed, while
/// `/reload` starts it again whatever changed.
#[test]
fn a_disabled_mod_starts_again_on_a_save_of_its_own_wasm_alone() {
    let (_tmp, mut mods, probe, mut world_map) = probe_mods();
    let disable = |mods: &mut server::mods::Mods, world_map: &mut server::ServerWorldMap| {
        mods.run_command("probe panic", 1, world_map);
        assert!(mods.is_disabled("probe"));
        mods.take_notices();
    };
    disable(&mut mods, &mut world_map);

    // a `.wasm` of another pack, or this one saved with the same bytes
    mods.reload_saved(&mut world_map);
    assert!(mods.is_disabled("probe"), "not started again");
    assert!(mods.take_notices().is_empty());

    replace_wasm(&probe, &build("gameplay_v2.wasm"));
    mods.reload_saved(&mut world_map);
    assert!(!mods.is_disabled("probe"));
    let told: Vec<String> = mods.take_notices().into_iter().map(|n| n.text).collect();
    assert_eq!(told, ["Mod probe reloaded"]);

    disable(&mut mods, &mut world_map);
    mods.reload_all(&mut world_map);
    assert!(!mods.is_disabled("probe"), "/reload starts it again");
}

#[test]
fn a_network_pack_on_the_bench_is_swapped_when_saved() {
    let (_tmp, paths, probe) = game_folder();
    // the probe as the game of the bench: a network pack, beside the content, which stays that of
    // the servers of the other tests
    std::fs::remove_file(probe.join("gameplay.wasm")).unwrap();
    let network = paths.assets_folder_path.join("network");
    testing::copy_mod("probe", &network);
    let (addr, server) = serve_with(&paths, watching_config("solo"), |socket, config, paths| {
        server::bench::run(socket, config, paths, "probe").unwrap()
    });
    let mut client = TestClient::join(addr, "prober");
    for count in 1..=2 {
        assert_eq!(client.ask_anew("/probe count"), count.to_string());
    }

    replace_wasm(&network.join("probe"), &build("gameplay_v2.wasm"));

    client.answer("Mod probe reloaded");
    assert_eq!(client.ask_anew("/probe version"), "2");
    assert_eq!(client.ask_anew("/probe count"), "3");
    client.exit(server);
}
