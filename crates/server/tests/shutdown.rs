//! Runs the built `server` binary and stops it with SIGTERM, as `docker stop` does.

#![cfg(unix)]

use std::time::{Duration, Instant};

use crate::new_world::{start_server, TIMEOUT};

const WORLD_NAME: &str = "shutdown-test";

#[test]
fn a_dedicated_server_saves_the_world_and_exits_on_sigterm() {
    let folder = tempfile::tempdir().unwrap();
    let world_dir = folder.path().join("saves").join(WORLD_NAME);
    std::fs::create_dir_all(&world_dir).unwrap();
    let world_file = world_dir.join("world.ron");
    std::fs::write(
        &world_file,
        format!(r#"(format_version: 2, name: "{WORLD_NAME}", seed: (147), time: 0, mobs: {{}})"#),
    )
    .unwrap();
    let before = std::fs::read(&world_file).unwrap();

    let (mut child, _) = start_server(folder.path(), WORLD_NAME, &[]);

    // Well within the 60 s of the autosave: only the signal can have the world saved
    assert_eq!(std::fs::read(&world_file).unwrap(), before);
    assert_eq!(unsafe { libc::kill(child.0.id() as i32, libc::SIGTERM) }, 0);

    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            break status;
        }
        assert!(
            start.elapsed() < TIMEOUT,
            "the server did not exit on SIGTERM"
        );
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success(), "the server exited with {status}");
    assert_ne!(
        std::fs::read(&world_file).unwrap(),
        before,
        "the world was not saved"
    );
}
