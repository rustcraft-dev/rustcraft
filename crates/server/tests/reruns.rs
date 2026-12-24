//! The journal of a server and its rerun (`docs/rfcs/reruns.md`): a real server plays a game of
//! the network, or a solo world, with a client over UDP, its chunks made on threads, its hub
//! answering when it does; the journal it leaves is played again without any of them, and comes
//! out the same at every tick. Its mods are built by `just build-mods`.

use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use server::journal::{journals, rerun};
use shared::bug::{BugKept, BUG_REPORTS_DIR};
use shared::features::FeatureCodec;
use shared::messages::{ChatMessageRequest, ClientToServerMessage, ServerToClientMessage};
use shared::{GameFolderPaths, GameServerConfig, REALTIME_TICKS_PER_SECOND};

use crate::determinism::wander;
use crate::pack_harness::TestClient;

/// How long a game of the network is played, on the clock of the machine: past the waiting room,
/// whose countdown is of ten seconds, and into the round.
const A_ROUND: Duration = Duration::from_secs(25);
/// How long a solo world is: past its first chunks, and an autosave.
const A_WALK: Duration = Duration::from_secs(12);

fn paths(game_folder: &tempfile::TempDir) -> GameFolderPaths {
    GameFolderPaths {
        game_folder_path: game_folder.path().to_path_buf(),
        assets_folder_path: shared::paths::source_assets(),
    }
}

fn config(world: &str) -> GameServerConfig {
    GameServerConfig {
        world_name: world.to_string(),
        is_solo: true,
        solo_host: None,
        saves: None,
        max_render_distance: 6,
        max_players: shared::MAX_PLAYERS,
        new_world: Default::default(),
        auth: Default::default(),
        content: shared::ContentSource::Files,
        mods: shared::ModSource::Packs,
    }
}

/// Plays for the time `played` on the server that `serve` runs, and returns the journal it left.
fn play(
    played: Duration,
    paths: &GameFolderPaths,
    serve: impl FnOnce(UdpSocket, GameFolderPaths) -> Result<(), String> + Send + 'static,
) -> PathBuf {
    let before = journals(paths);
    let socket =
        server::acquire_local_ephemeral_udp_socket(IpAddr::V4(Ipv4Addr::LOCALHOST)).unwrap();
    let address = socket.local_addr().unwrap();
    let server = {
        let paths = paths.clone();
        thread::spawn(move || serve(socket, paths).unwrap())
    };
    let mut client = TestClient::join(address, "Ann");
    client.send(ClientToServerMessage::ChatMessage(ChatMessageRequest {
        content: "/start".to_string(),
    }));
    let start = Instant::now();
    let inputs = wander(1, played.as_secs() * REALTIME_TICKS_PER_SECOND);
    let mut sent = 0;
    while sent < inputs.len() {
        let due = (start.elapsed().as_secs_f64() * REALTIME_TICKS_PER_SECOND as f64) as usize;
        let due = due.min(inputs.len());
        if due > sent {
            let inputs = inputs[sent..due].to_vec();
            client.send(ClientToServerMessage::PlayerInputs(inputs));
            sent = due;
        }
        client.pump();
        client.inbox.clear();
    }
    // the bug a player reports, at the end of what it saw
    client.send(ClientToServerMessage::ChatMessage(ChatMessageRequest {
        content: "/bug a wall that is not there".to_string(),
    }));
    client.wait_for("the report kept", |message| match message {
        ServerToClientMessage::Feature(told) => BugKept::decode(told).ok(),
        _ => None,
    });
    client.exit(server);
    (journals(paths).into_iter())
        .find(|journal| !before.contains(journal))
        .expect("the server left a journal")
}

/// Reruns `journal`, which must come out as it was played.
fn same_again(what: &str, journal: &Path, paths: &GameFolderPaths) {
    let rerun = rerun(journal, &paths.assets_folder_path).unwrap();
    assert!(rerun.is_the_same(), "{what}: {rerun:?}");
    let least = A_WALK.as_secs() * REALTIME_TICKS_PER_SECOND / 2;
    assert!(rerun.ticks > least, "{what}: {} ticks played", rerun.ticks);
}

#[test]
fn every_game_of_the_network_reruns_as_it_was_played() {
    server::testing::generation_at_full_priority();
    let folder = tempfile::tempdir().unwrap();
    let games = server::bench::bench_games(&paths(&folder));
    assert!(games.len() > 1);
    // each on threads of its own; a panic of one is told once the others ended
    thread::scope(|scope| {
        for game in games.into_keys() {
            scope.spawn(move || {
                server::mods::testing::assert_built(shared::paths::source_games().join(&game));
                let folder = tempfile::tempdir().unwrap();
                let paths = paths(&folder);
                let journal = {
                    let game = game.clone();
                    play(A_ROUND, &paths, move |socket, paths| {
                        server::bench::run(socket, config(""), paths, &game)
                    })
                };
                same_again(&game, &journal, &paths);
            });
        }
    });
}

#[test]
fn a_solo_world_reruns_from_what_it_was_when_opened() {
    server::testing::generation_at_full_priority();
    let folder = tempfile::tempdir().unwrap();
    let paths = paths(&folder);
    let open = |socket, paths| server::init(socket, config("home"), paths);
    let first = play(A_WALK, &paths, open);
    let second = play(A_WALK, &paths, open);
    // the world was saved over since each of them started
    same_again("the new world", &first, &paths);
    same_again("the world opened again", &second, &paths);
    // a report holds each of them up to its moment, in the folder of its minute
    let reports = paths.game_folder_path.join(BUG_REPORTS_DIR);
    for journal in [&first, &second] {
        let name = journal.file_name().unwrap();
        let reported = (std::fs::read_dir(&reports).unwrap())
            .map(|folder| folder.unwrap().path().join(name))
            .find(|copy| copy.exists())
            .expect("the journal is in a report");
        same_again("the report", &reported, &paths);
    }
}
