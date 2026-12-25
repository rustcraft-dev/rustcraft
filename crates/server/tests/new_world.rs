//! Runs the built `server` binary with the options of a new world and reads the `world.ron`
//! it writes when it is stopped.

#![cfg(unix)]

use shared::status::{StatusReply, StatusRequest};
use std::net::UdpSocket;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

/// What a wait gives up after: a hang, never a loaded machine, is that slow
/// (`docs/how-to/run-the-tests.md`, "A loaded machine").
pub const TIMEOUT: Duration = Duration::from_secs(60);
const WORLD_NAME: &str = "new-world-test";

/// Kills the child at the end of the test, whatever happened.
pub struct KillOnDrop(pub Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What the status port at `port` answers a request, if it does.
fn status(port: u16) -> Option<StatusReply> {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.connect(("127.0.0.1", port)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_millis(200)))
        .unwrap();
    socket.send(&StatusRequest { nonce: 1 }.encode()).unwrap();
    let mut buffer = [0; 64];
    let len = socket.recv(&mut buffer).ok()?;
    StatusReply::decode(&buffer[..len])
}

/// Starts the server of `world` in `folder` with `options`, and waits until its status answers.
pub fn start_server(folder: &Path, world: &str, options: &[&str]) -> (KillOnDrop, StatusReply) {
    let (game, status_socket) =
        server::acquire_local_socket_pair("127.0.0.1".parse().unwrap()).unwrap();
    let port = game.local_addr().unwrap().port();
    let status_port = status_socket.local_addr().unwrap().port();
    drop((game, status_socket));

    let child = Command::new(env!("CARGO_BIN_EXE_server"))
        .args(["--port", &port.to_string(), "--world", world])
        .arg("--game-folder-path")
        .arg(folder)
        .args(options)
        .spawn()
        .unwrap();
    let mut child = KillOnDrop(child);

    let start = Instant::now();
    loop {
        if let Some(reply) = status(status_port) {
            return (child, reply);
        }
        assert!(start.elapsed() < TIMEOUT, "the server did not start");
        assert!(child.0.try_wait().unwrap().is_none(), "the server exited");
    }
}

/// Runs the server in `folder` with `options`, until its status answers, and returns what the
/// status says of its places, after stopping it with SIGTERM.
fn run_server(folder: &Path, options: &[&str]) -> u32 {
    let (mut child, reply) = start_server(folder, WORLD_NAME, options);

    assert_eq!(unsafe { libc::kill(child.0.id() as i32, libc::SIGTERM) }, 0);
    let start = Instant::now();
    while child.0.try_wait().unwrap().is_none() {
        assert!(start.elapsed() < TIMEOUT, "the server did not exit");
        std::thread::sleep(Duration::from_millis(20));
    }
    reply.max_players
}

fn world_file(folder: &Path) -> String {
    std::fs::read_to_string(folder.join("saves").join(WORLD_NAME).join("world.ron")).unwrap()
}

#[test]
fn a_new_world_gets_the_options_of_the_command_line() {
    let folder = tempfile::tempdir().unwrap();

    let max_players = run_server(
        folder.path(),
        &[
            "--seed",
            "2024",
            "--world-type",
            "single-biome",
            "--biome",
            "plains",
            "--game-mode",
            "creative",
            "--difficulty",
            "hard",
            "--max-players",
            "7",
        ],
    );

    let world = world_file(folder.path());
    assert!(world.contains("seed: (2024)"), "{world}");
    assert!(world.contains("SingleBiome(\"plains\")"), "{world}");
    assert!(world.contains("game_mode: Creative"), "{world}");
    assert!(world.contains("difficulty: Hard"), "{world}");
    assert_eq!(max_players, 7);
}

#[test]
fn a_world_that_exists_keeps_its_own_options() {
    let folder = tempfile::tempdir().unwrap();
    run_server(folder.path(), &["--seed", "11", "--difficulty", "easy"]);

    run_server(
        folder.path(),
        &[
            "--seed",
            "22",
            "--game-mode",
            "creative",
            "--difficulty",
            "hard",
        ],
    );

    let after = world_file(folder.path());
    assert!(after.contains("seed: (11)"), "{after}");
    assert!(after.contains("difficulty: Easy"), "{after}");
    assert!(after.contains("game_mode: Survival"), "{after}");
}
