//! Over the edge of a sheet of a round Earth (`docs/rfcs/round-earth.md`), in the game as it is
//! played: nothing of it is seen nor felt.

use bevy::prelude::*;
use shared::players::game_mode::GameMode;
use shared::world::{BiomeSet, Sheets, WorldGenSettings};

use super::harness::Harness;
use super::mobs::look_at;
use super::places::{enter_generated, flat_world, settle};
use super::space_living::local_player;
use crate::camera::CameraController;
use crate::world::chart::WorldChart;
use crate::world::ClientWorldMap;

/// A game in Creative, flying from `stand`, in a world round or not.
fn flying_from(name: &str, round: bool, render: u32, stand: Vec3) -> Harness {
    let generation = WorldGenSettings {
        round,
        ..flat_world(BiomeSet::Atlas)
    };
    let mut h = enter_generated(name, 42, &[], generation, render, None, &[], |player| {
        player.position = stand;
        player.game_mode = GameMode::Creative;
        player.is_flying = true;
    });
    settle(&mut h);
    h
}

/// Where the places `marks` of the map are from the eyes, turned as the view is.
fn seen(w: &World, marks: &[Vec3]) -> Vec<Vec3> {
    let eye = w
        .try_query_filtered::<&Transform, With<CameraController>>()
        .unwrap()
        .single(w)
        .unwrap();
    let chart = w
        .resource::<WorldChart>()
        .seen_from(eye.translation)
        .expect("on a round Earth");
    let turn = eye.rotation.inverse();
    marks
        .iter()
        .map(|mark| turn * (chart.point(*mark) - eye.translation))
        .collect()
}

/// The bug caught: a frame at the edge with the camera on one side and the land on the other,
/// or the player turned, stopped or sent back there.
#[test]
#[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
fn flying_over_an_edge_moves_nothing_before_the_eyes_but_as_one_flies() {
    let land = Sheets::earth();
    let edge = land.half() as f32;
    let mut h = flying_from("Edge", true, 4, Vec3::new(edge - 12., 150., 40.));
    let globes = h.world().resource::<ClientWorldMap>().blocks.globes();
    // land on both sides, all around the way
    let marks: Vec<Vec3> = [-60., -20., 20., 60., 90.]
        .into_iter()
        .flat_map(|x| [-40., 0., 30.].map(|z| Vec3::new(edge + x, 80., 40. + z)))
        .map(|mark| globes.point(mark))
        .collect();
    look_at(&mut h, Vec3::new(edge + 60., 120., 45.));
    h.frames(5);
    let face = |w: &World| {
        let at = local_player(w).position;
        (land.face_of(at.x, at.z), at)
    };
    let (from, start) = face(h.world());
    h.key_down(KeyCode::KeyW);
    let mut last = seen(h.world(), &marks);
    let mut beyond = 0;
    let mut flown = 0f32;
    let mut was = start;
    while beyond < 60 {
        h.frames(1);
        let now = seen(h.world(), &marks);
        let (face, at) = face(h.world());
        let globes = h.world().resource::<ClientWorldMap>().blocks.globes();
        let moved = globes.distance(was, at);
        flown += moved;
        was = at;
        // as far as one flew, the view leaning as one sets off
        for ((mark, last), now) in marks.iter().zip(&last).zip(&now) {
            let most = moved + 0.5 + 0.03 * now.length();
            assert!(
                last.distance(*now) < most,
                "{mark} went from {last} to {now} before the eyes, the player at {at}, moved by {moved}"
            );
        }
        last = now;
        beyond += usize::from(face != from);
        assert!(flown < 400., "the edge is never crossed: at {at}");
    }
    h.key_up(KeyCode::KeyW);
    assert!(flown > 12., "{flown}");
}

/// A flight at 16 chunks of render distance over flat land and over a round Earth, and the
/// frames of each, for a human to compare: BENCH_GPU=1 cargo test --release -p client
/// e2e::edges::bench -- --ignored --nocapture
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_a_flight_over_flat_and_round_land() {
    // each twice, in turn: a machine busy for a while slows one of them only
    for (name, round) in [("Flat", false), ("Round", true)].repeat(2) {
        let mut h = flying_from(name, round, 16, Vec3::new(3900., 330., 40.));
        look_at(&mut h, Vec3::new(4200., 250., 45.));
        for (what, flies) in [("still", false), ("flying", true)] {
            if flies {
                h.key_down(KeyCode::ControlLeft);
                h.key_down(KeyCode::KeyW);
            }
            let start = web_time::Instant::now();
            let mut frames = Vec::new();
            while start.elapsed().as_secs() < 20 {
                let frame = web_time::Instant::now();
                h.frames(1);
                frames.push(frame.elapsed().as_secs_f64() * 1e3);
            }
            frames.sort_by(f64::total_cmp);
            let at = |share: f64| frames[(share * (frames.len() - 1) as f64) as usize];
            println!(
                "BENCH_RESULT {name} {what}: {} frames, median {:.2} ms, p95 {:.2}, p99 {:.2}, \
                 at {}",
                frames.len(),
                at(0.5),
                at(0.95),
                at(0.99),
                local_player(h.world()).position
            );
        }
    }
}
