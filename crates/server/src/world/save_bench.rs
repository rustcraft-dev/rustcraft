//! A benchmark of an autosave of a saved world, as a flight makes it: thousands of chunks
//! dirty, the mobs and the vehicles of the world. It times the save's work on the tick
//! (`save_world_system`) and the writer's, and beside the writer a thread that stands for the
//! client's main thread of a solo world: 8 ms of work every 16.7 ms. `cargo test` skips it; run
//! it in release, with the game folder that holds the world and its name:
//!
//! ```sh
//! RUSTCRAFT_BENCH_GAME=<game folder> RUSTCRAFT_BENCH_WORLD=<world> \
//!   cargo test -p server --release --lib bench_autosave -- --ignored --nocapture
//! ```
//!
//! The world is written: give it a copy. `BENCH_CHUNKS` sets the chunks dirty (8192, as
//! `MOST_DIRTY_CHUNKS` queues a save in flight), `BENCH_ROUNDS` the saves (4), and
//! `BENCH_NICE` the nice value of the writer's threads one save in two (0), to compare the
//! thread beside it when they give way and when they do not.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::prelude::Transform;
use shared::messages::PlayerId;
use shared::players::Player;
use shared::NewWorldSettings;

use super::*;
use crate::world::chunk_files::{read_region_chunks, CHUNKS_DIR};
use crate::world::data::world_dir;

fn env_or(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// Rounds of a loop of arithmetic that take about `ms` on this thread.
fn calibrate(ms: f64) -> u64 {
    let rounds = 1_000_000;
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        std::hint::black_box(work(rounds));
        best = best.min(start.elapsed().as_secs_f64() * 1e3);
    }
    (rounds as f64 * ms / best) as u64
}

fn work(rounds: u64) -> u64 {
    let mut x = 1u64;
    for i in 0..rounds {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(i);
    }
    x
}

/// The TLB shootdowns of the machine so far, from `/proc/interrupts`.
fn tlb_shootdowns() -> u64 {
    let interrupts = std::fs::read_to_string("/proc/interrupts").unwrap_or_default();
    interrupts
        .lines()
        .find(|line| line.trim_start().starts_with("TLB:"))
        .map(|line| {
            line.split_whitespace()
                .skip(1)
                .filter_map(|n| n.parse::<u64>().ok())
                .sum()
        })
        .unwrap_or(0)
}

fn spread(samples: &mut [f64]) -> String {
    if samples.is_empty() {
        return "none".into();
    }
    samples.sort_by(f64::total_cmp);
    let at = |q: f64| samples[((samples.len() - 1) as f64 * q) as usize];
    format!(
        "n {}, p50 {:.2}, p95 {:.2}, max {:.2}",
        samples.len(),
        at(0.5),
        at(0.95),
        at(1.0)
    )
}

/// The world named by the environment, with `count` of its saved chunks, those of the regions
/// nearest the densest place, loaded and dirty.
fn dirty_world(count: usize) -> Option<(ServerWorldMap, WorldSeed, ServerTime, ServerWeather)> {
    let game = std::env::var("RUSTCRAFT_BENCH_GAME").ok()?;
    let world = std::env::var("RUSTCRAFT_BENCH_WORLD").ok()?;
    let paths = shared::paths::GameFolderPaths {
        game_folder_path: game.into(),
        assets_folder_path: shared::paths::source_assets(),
    };
    let (mut map, seed, _, tick, weather, _) =
        crate::init::load_world(&world, &paths, &NewWorldSettings::default(), false).ok()?;
    let chunks_dir = world_dir(&paths, &world).ok()?.join(CHUNKS_DIR);
    let mut regions: Vec<IVec3> = std::fs::read_dir(&chunks_dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let name = name.strip_suffix(".region")?;
            let mut parts = name.split('_').map(|n| n.parse::<i32>().ok());
            Some(IVec3::new(parts.next()??, parts.next()??, parts.next()??))
        })
        .collect();
    let mut sorted = regions.clone();
    sorted.sort_by_key(|r| (r.x, r.z));
    let middle = sorted[sorted.len() / 2];
    regions.sort_by_key(|r| (*r - middle).length_squared());
    let mut loaded = 0;
    for region in regions {
        for (pos, chunk) in read_region_chunks(&chunks_dir, region) {
            map.chunks.insert_chunk(pos, chunk);
            map.dirty_chunks.insert(pos);
            loaded += 1;
        }
        if loaded >= count {
            break;
        }
    }
    map.chunks.take_changed_blocks();
    Some((map, seed, ServerTime(tick), weather))
}

/// A writer into `dir`, whose jobs after the first are written at the nice value `BENCH_NICE`
/// (0) one in two, as an integrated server's give way to the client's: each on a thread of its
/// own, as a thread may not take back the priority it gave.
fn writer(dir: std::path::PathBuf) -> WorldWriter {
    let nice = env_or("BENCH_NICE", 0) as i32;
    let mut jobs = 0;
    WorldWriter::spawn_with(move |job| {
        jobs += 1;
        let nice = if jobs % 2 == 1 { 0 } else { nice };
        println!("  writing at nice {nice}");
        std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    let thread = rustix::thread::gettid();
                    rustix::process::setpriority_process(Some(thread), nice).unwrap();
                    crate::world::writer::write_job(&dir, job).failed_chunks
                })
                .join()
                .unwrap()
        })
    })
    .unwrap()
}

/// The times of 8 ms of work every 16.7 ms on a thread, while `busy` holds.
fn frames_while(rounds: u64, mut busy: impl FnMut() -> bool) -> Vec<f64> {
    let stop = Arc::new(AtomicBool::new(false));
    let frames = Arc::new(Mutex::new(Vec::new()));
    let main_thread = {
        let (stop, frames) = (stop.clone(), frames.clone());
        std::thread::spawn(move || {
            let period = Duration::from_micros(16_667);
            while !stop.load(Ordering::Relaxed) {
                let start = Instant::now();
                std::hint::black_box(work(rounds));
                frames
                    .lock()
                    .unwrap()
                    .push(start.elapsed().as_secs_f64() * 1e3);
                std::thread::sleep(period.saturating_sub(start.elapsed()));
            }
        })
    };
    while busy() {
        std::thread::sleep(Duration::from_millis(1));
    }
    stop.store(true, Ordering::Relaxed);
    main_thread.join().unwrap();
    let frames = std::mem::take(&mut *frames.lock().unwrap());
    frames
}

#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_autosave() {
    let count = env_or("BENCH_CHUNKS", MOST_DIRTY_CHUNKS);
    let Some((map, seed, time, weather)) = dirty_world(count) else {
        println!("set RUSTCRAFT_BENCH_GAME and RUSTCRAFT_BENCH_WORLD");
        return;
    };
    let dir = map.saved.clone().expect("a saved world");
    println!(
        "{} chunks dirty, {} mobs, {} vehicles, {} players",
        map.dirty_chunks.len(),
        map.mobs.len(),
        map.chunks.vehicles().len(),
        map.players.len()
    );
    shared::perf::set_enabled(true);
    let mut app = App::new();
    app.add_message::<SaveRequestEvent>()
        .insert_resource(map)
        .insert_resource(seed)
        .insert_resource(ServerTime(time.0))
        .insert_resource(weather)
        .insert_resource(writer(dir))
        .insert_resource(Autosave {
            last_save_tick: time.0,
        })
        .add_systems(Update, save_world_system);

    let rounds = calibrate(8.0);
    for round in 0..env_or("BENCH_ROUNDS", 4) {
        if round > 0 {
            // the same chunks dirty again, as the next part of the flight makes others
            let world = app.world_mut();
            let mut map = world.resource_mut::<ServerWorldMap>();
            let all: Vec<IVec3> = map.chunks.chunk_positions().collect();
            map.dirty_chunks.extend(all);
        }
        let _ = shared::perf::take_scopes();
        app.world_mut().write_message(SaveRequestEvent::World);
        let tick = Instant::now();
        app.update();
        let tick_ms = tick.elapsed().as_secs_f64() * 1e3;

        // the client's main thread while the writer writes, and for as long with no save
        let tlb = tlb_shootdowns();
        let write = Instant::now();
        let mut frames = frames_while(rounds, || !app.world().resource::<WorldWriter>().is_idle());
        let write_ms = write.elapsed().as_secs_f64() * 1e3;
        let tlb = tlb_shootdowns() - tlb;
        let quiet = Instant::now();
        let mut quiet_frames =
            frames_while(rounds, || quiet.elapsed().as_secs_f64() * 1e3 < write_ms);

        let mut zones: Vec<_> = shared::perf::take_scopes()
            .into_iter()
            .filter(|s| s.name.starts_with("server.save"))
            .map(|s| format!("{} {:.1} (max {:.1})", s.name, s.total_ms, s.max_ms))
            .collect();
        zones.sort();
        println!(
            "round {round}: tick {tick_ms:.1} ms, writer {write_ms:.0} ms, TLB shootdowns {tlb}, \
             8 ms frames beside it {}, without it {}\n  zones: {}",
            spread(&mut frames),
            spread(&mut quiet_frames),
            zones.join(", ")
        );
    }
}

/// The unload of the chunks a flight leaves behind, once they are saved: those of the world
/// loaded as `bench_autosave` loads them, the player 32 chunks away from them all but a band, at
/// a render distance of 32. Run it as `bench_autosave`, `bench_unload_saved_chunks`.
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_unload_saved_chunks() {
    let count = env_or("BENCH_CHUNKS", 4 * MOST_DIRTY_CHUNKS);
    for round in 0..3 {
        let Some((mut map, ..)) = dirty_world(count) else {
            println!("set RUSTCRAFT_BENCH_GAME and RUSTCRAFT_BENCH_WORLD");
            return;
        };
        map.dirty_chunks.clear();
        // what a flight leaves in the logs of the blocks changed and not sent
        let loaded = map.chunks.chunk_positions().count();
        let positions: Vec<IVec3> = map.chunks.chunk_positions().collect();
        let min_x = positions.iter().map(|p| p.x).min().unwrap();
        let max_x = positions.iter().map(|p| p.x).max().unwrap();
        // the player keeps the band of the last 8 columns of chunks along x
        let id = PlayerId::default();
        let at = Vec3::new(((max_x + 32 - 8) * 16) as f32, 80.0, 0.0);
        let z = positions.iter().map(|p| p.z).sum::<i32>() / positions.len() as i32;
        let at = Vec3::new(at.x, 80.0, (z * 16) as f32);
        map.players.insert(
            id,
            Player::new(id, "bench".into(), at, Transform::default()),
        );
        map.render_distances.set(id, 32, 32);
        let start = Instant::now();
        let unloaded = crate::world::unload::unload_far_chunks(&mut map);
        let ms = start.elapsed().as_secs_f64() * 1e3;
        let start = Instant::now();
        drop(map);
        println!(
            "round {round}: {loaded} loaded (x {min_x}..{max_x}), {unloaded} unloaded in {ms:.1} \
             ms; the map dropped in {:.0} ms",
            start.elapsed().as_secs_f64() * 1e3
        );
    }
}
