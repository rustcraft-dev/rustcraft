//! The chunks a client keeps of a server's world (`AuthRegisterResponse::world_cache`): told
//! which it holds and their hashes, the server sends those unchanged since as a position only
//! (`ChunksUnchanged`), and those that changed whole; one asked again comes whole.

use bevy::math::IVec3;
use shared::messages::{ClientToServerMessage, ServerToClientMessage};
use shared::world::Chunk;
use shared::{GameFolderPaths, GameServerConfig, NewWorldSettings};
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::thread;
use std::time::{Duration, Instant};

use crate::pack_harness::{TestClient, WAIT_TIMEOUT};

/// Starts a dedicated server of a generated world of `seed` in a game folder of its own, and returns the
/// folder and the address of the server. Nothing stops it: its thread lasts until the test ends.
fn start_server(world_name: &str, seed: u32) -> (tempfile::TempDir, SocketAddr) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = GameFolderPaths {
        game_folder_path: tmp.path().to_path_buf(),
        assets_folder_path: tmp.path().join("assets"),
    };
    let socket =
        server::acquire_local_ephemeral_udp_socket(IpAddr::V4(Ipv4Addr::LOCALHOST)).unwrap();
    let addr = socket.local_addr().unwrap();
    let config = GameServerConfig {
        new_world: NewWorldSettings {
            seed: Some(seed),
            ..Default::default()
        },
        ..server::testing::config(world_name, false)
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
    /// The key of the world the server gives in its answer to the join.
    fn world_key(&mut self) -> Option<u64> {
        self.wait_for("the answer to the join", |m| match m {
            ServerToClientMessage::AuthRegisterResponse(answer) => Some(answer.world_cache),
            _ => None,
        })
    }

    /// The chunks sent whole and those said unchanged, from the first one until none came for
    /// `quiet`.
    fn chunks_until_quiet(&mut self, quiet: Duration) -> (HashMap<IVec3, Chunk>, HashSet<IVec3>) {
        let start = Instant::now();
        let mut last = Instant::now();
        let (mut whole, mut unchanged) = (HashMap::new(), HashSet::new());
        while (whole.is_empty() && unchanged.is_empty()) || last.elapsed() < quiet {
            assert!(start.elapsed() < WAIT_TIMEOUT, "the chunks never stopped");
            self.pump();
            for message in std::mem::take(&mut self.inbox) {
                match message {
                    ServerToClientMessage::WorldUpdate(update) if !update.new_map.is_empty() => {
                        whole.extend(update.new_map);
                        last = Instant::now();
                    }
                    ServerToClientMessage::ChunksUnchanged(positions) => {
                        unchanged.extend(positions);
                        last = Instant::now();
                    }
                    _ => {}
                }
            }
        }
        (whole, unchanged)
    }
}

/// The chunks of varied cells of `chunks`, with their hashes.
fn varied(chunks: &HashMap<IVec3, Chunk>) -> HashMap<IVec3, u64> {
    chunks
        .iter()
        .filter(|(_, chunk)| chunk.uniform().is_none())
        .map(|(&position, chunk)| (position, chunk.content_hash()))
        .collect()
}

#[test]
fn chunks_the_client_holds_unchanged_are_sent_as_their_position() {
    let (_folder, address) = start_server("cached", 147);
    let mut first = TestClient::enter(address, "Alice", 1, true);
    let key = first.world_key();
    assert!(key.is_some(), "a dedicated server gives its world a key");
    first.send(ClientToServerMessage::CachedChunks(Vec::new()));
    let (received, unchanged) = first.chunks_until_quiet(Duration::from_millis(1500));
    assert!(unchanged.is_empty());
    first.leave();
    let held = varied(&received);
    assert!(
        held.len() >= 4,
        "only {} chunks of varied cells",
        held.len()
    );

    // the second visit holds them all, one of them changed since
    let mut positions: Vec<IVec3> = held.keys().copied().collect();
    positions.sort_by_key(|p| p.to_array());
    let changed = positions[0];
    let mut told: Vec<(IVec3, u64)> = held.iter().map(|(&p, &h)| (p, h)).collect();
    for (position, hash) in &mut told {
        if *position == changed {
            *hash ^= 1;
        }
    }
    let mut second = TestClient::enter(address, "Bob", 2, true);
    assert_eq!(second.world_key(), key, "the same world, the same key");
    second.send(ClientToServerMessage::CachedChunks(told));
    let (whole, unchanged) = second.chunks_until_quiet(Duration::from_millis(1500));
    let expected: HashSet<IVec3> = positions[1..].iter().copied().collect();
    assert_eq!(unchanged, expected);
    assert!(whole.contains_key(&changed), "the changed chunk came whole");
    assert!(
        whole.keys().all(|position| !unchanged.contains(position)),
        "a chunk came both ways"
    );
    // the varied chunks came again in all, one way or the other
    let mut again = varied(&whole).into_keys().collect::<HashSet<_>>();
    again.extend(&unchanged);
    assert!(held.keys().all(|position| again.contains(position)));

    // one asked again, which the client could not read back, comes whole
    let asked = positions[1];
    second.send(ClientToServerMessage::ResendChunks(vec![asked]));
    let (whole, _) = second.chunks_until_quiet(Duration::from_millis(1000));
    assert_eq!(
        whole.get(&asked).map(Chunk::content_hash),
        Some(held[&asked])
    );
    second.leave();
}

#[test]
fn a_client_that_never_says_what_it_holds_gets_its_chunks_all_the_same() {
    let (_folder, address) = start_server("silent", 147);
    let mut client = TestClient::enter(address, "Alice", 1, true);
    assert!(client.world_key().is_some());
    // no `CachedChunks`: the server waits a moment only
    let (whole, unchanged) = client.chunks_until_quiet(Duration::from_millis(2500));
    assert!(!varied(&whole).is_empty());
    assert!(unchanged.is_empty());
    client.leave();
}

/// An ephemeral world, as the lobby of the network, keeps its key when it starts again with
/// another seed: the chunks unchanged are used again, the others sent.
#[test]
fn an_ephemeral_world_started_again_with_another_seed_keeps_its_key() {
    let keys: Vec<Option<u64>> = [147, 148]
        .into_iter()
        .map(|seed| {
            let (_folder, address) = start_server("lobby", seed);
            let mut client = TestClient::enter(address, "Alice", 1, true);
            let key = client.world_key();
            client.leave();
            key
        })
        .collect();
    assert!(keys[0].is_some());
    assert_eq!(keys[0], keys[1]);
}
