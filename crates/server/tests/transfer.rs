//! A player sent from one server to another (`ServerToClientMessage::Transfer`): two dedicated
//! servers, a client of the first one told by `/transfer` to go to the second one, which it
//! joins and plays on, as the game's client does in a session of the official network.

use shared::messages::ServerToClientMessage;
use std::net::SocketAddr;

use crate::pack_harness::{paths_in, serve, TestClient};

/// A seed whose terrain is bare and level around the spawn column.
const FLAT_SPAWN_SEED: u32 = 147;

/// Starts a dedicated server whose operators are `ops` (a RON list of names) on a loopback
/// port, and returns its address. Nothing stops it: its thread lasts until the test ends.
fn start_server(world_name: &str, ops: &str) -> (tempfile::TempDir, SocketAddr) {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join(server::OPS_FILE), ops).unwrap();
    let world_dir = tmp.path().join("saves").join(world_name);
    std::fs::create_dir_all(&world_dir).unwrap();
    std::fs::write(
        world_dir.join("world.ron"),
        format!(
            r#"(format_version: 2, name: "{world_name}", seed: ({FLAT_SPAWN_SEED}), time: 0, mobs: {{}})"#
        ),
    )
    .unwrap();
    let config = server::testing::config(world_name, false);
    let (addr, _) = serve(&paths_in(tmp.path()), config);
    (tmp, addr)
}

/// Joins as `username` and waits for the chunks: the player is in the game, as the game's client
/// enters it once the chunks around the spawn are in.
fn enter(server_addr: SocketAddr, username: &str, client_id: u64) -> TestClient {
    let mut client = TestClient::enter(server_addr, username, client_id, false);
    client.wait_for("the chunks of the spawn", |m| match m {
        ServerToClientMessage::WorldUpdate(update) if !update.new_map.is_empty() => Some(()),
        _ => None,
    });
    client
}

#[test]
fn a_player_transferred_by_an_operator_joins_the_other_server_and_plays_there() {
    let (_lobby_dir, lobby) = start_server("lobby", r#"["Alice"]"#);
    let (_game_dir, game) = start_server("game", "[]");

    let mut alice = enter(lobby, "Alice", 1);
    let mut bob = enter(lobby, "Bob", 2);

    // only an operator sends players away, and only those online
    bob.chat(&format!("/transfer Alice {game}"));
    assert_eq!(
        bob.answer("You must"),
        "You must be an operator to use /transfer"
    );
    alice.chat(&format!("/transfer Nobody {game}"));
    assert_eq!(alice.answer("Nobody"), "Nobody is not online");
    alice.chat("/transfer Alice");
    assert_eq!(
        alice.answer("Usage"),
        "Usage: /transfer <player> <host:port>"
    );

    alice.chat(&format!("/transfer alice {game}"));
    assert_eq!(alice.answer("Sending"), format!("Sending Alice to {game}"));
    let address = alice.wait_for("Transfer", |m| match m {
        ServerToClientMessage::Transfer { address, .. } => Some(address.clone()),
        _ => None,
    });
    assert_eq!(address, game.to_string());
    // Bob stays where he is
    for _ in 0..20 {
        bob.pump();
    }
    assert!(!bob
        .inbox
        .iter()
        .any(|m| matches!(m, ServerToClientMessage::Transfer { .. })));

    // the client leaves the first server and joins the second one at the address it was given
    alice.leave();
    let mut alice = enter(address.parse().unwrap(), "Alice", 1);
    alice.chat("/list");
    assert_eq!(alice.answer("1 player"), "1 player online: Alice");
}
