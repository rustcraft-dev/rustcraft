//! A benchmark of the game's own systems in a world: the time `Update` and `PostUpdate` take in
//! a frame, without drawing it. `cargo test` skips it; run it in release:
//!
//! ```sh
//! cargo test -p client --release e2e::bench -- --ignored --nocapture --test-threads 1
//! ```

use std::hint::black_box;
use web_time::Instant;

use accesskit::Role;
use bevy::{input::mouse::MouseMotion, prelude::*};

use super::game::enter_world;
use super::harness::{SCREEN, SERVER};
use super::helpers::{ctrl, is_in};
use super::locator::Locator as L;
use super::seed::GameFolder;
use crate::state::GameState;
use crate::ui::menus::pause::WORLD_SAVED;
use crate::ui::menus::MenuState;

#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_game_systems() {
    let mut h = enter_world(GameFolder::new().with_world("Bench"), "Bench");
    // The render distance arrives and is meshed
    h.frames(200);
    let mut samples = Vec::new();
    for _ in 0..2000 {
        let start = Instant::now();
        h.world_mut().run_schedule(Update);
        h.world_mut().run_schedule(PostUpdate);
        samples.push(start.elapsed().as_secs_f64() * 1e6);
    }
    samples.sort_by(f64::total_cmp);
    println!(
        "game systems (Update + PostUpdate): median {:.1} µs, p95 {:.1} µs per frame",
        samples[samples.len() / 2],
        samples[samples.len() * 95 / 100]
    );
}

/// A player enters a world: the chunks of its render distance arrive from the integrated server
/// and are meshed. Counts the meshes started until none has been for two seconds.
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_join_meshing() {
    use crate::world::rendering::render::MESHES_STARTED;
    use crate::world::ClientWorldMap;
    use std::sync::atomic::Ordering;

    let mut h = enter_world(GameFolder::new().with_world("Join"), "Join");
    let start = Instant::now();
    let mut last_change = Instant::now();
    let mut last = (usize::MAX, usize::MAX);
    while last_change.elapsed().as_secs_f64() < 2. && start.elapsed().as_secs() < 120 {
        h.frames(1);
        let now = (
            MESHES_STARTED.load(Ordering::Relaxed),
            h.world()
                .resource::<ClientWorldMap>()
                .blocks
                .chunk_positions()
                .count(),
        );
        if now != last {
            last = now;
            last_change = Instant::now();
        }
    }
    let (meshes, chunks) = last;
    let drawn = h
        .world()
        .resource::<ClientWorldMap>()
        .render
        .values()
        .filter(|r| r.has_solid() || r.liquid.is_some())
        .count();
    println!(
        "join meshing: {chunks} chunks, {drawn} drawn, {meshes} meshes started ({:.2} a chunk)",
        meshes as f64 / chunks as f64
    );
}

/// The life of a world as a player meets it: Ctrl+Enter on the main menu, the game, every chunk
/// of the render distance received and drawn, Save and quit to title; then the same world opened
/// again, Save now, and Save and quit. Times each step, the loads from the press of Ctrl+Enter,
/// and the longest frames while the chunks come in.
///
/// `BENCH_WORLD` is the folder of a saved world to copy and play, as the player `BENCH_PLAYER`
/// (default `PlayerOne`); without it, a new world is generated. The render distance is 8.
/// `BENCH_DISK` is the folder to put the game folder in: by default it is in the temporary
/// folder, often in memory, where syncing a file costs nothing.
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_world_lifecycle() {
    use super::harness::{Options, STARTUP};

    let folder = match std::env::var_os("BENCH_DISK") {
        Some(disk) => GameFolder::new_in(std::path::Path::new(&disk)),
        None => GameFolder::new(),
    }
    .with_file("video.ron", "(render_distance: 8)");
    let (folder, world) = match std::env::var("BENCH_WORLD") {
        Ok(source) => (
            folder.with_world_copy("Saved", std::path::Path::new(&source)),
            "Saved",
        ),
        Err(_) => (folder.with_world("New"), "New"),
    };
    // The copy is on the disk before the world opens, as a world saved long ago
    let _ = std::process::Command::new("sync").status();
    let player = std::env::var("BENCH_PLAYER").unwrap_or_else(|_| "PlayerOne".to_string());
    let mut h = super::harness::Harness::start(
        folder,
        Options {
            width: 1920,
            height: 1080,
            player_name: Some(player),
            ..Options::default()
        },
    );
    h.wait_for(&L::lang("home.singleplayer"), STARTUP);
    h.frames(10);

    let first = load_with_ctrl_enter(&mut h);
    let first_quit = save_and_quit(&mut h);
    h.frames(10);
    let again = load_with_ctrl_enter(&mut h);
    let still = frame_times(&mut h, 300, |_| {});
    h.key_down(KeyCode::KeyW);
    let walking = frame_times(&mut h, 600, |h| {
        h.world_mut().write_message(MouseMotion {
            delta: Vec2::new(4.0, 0.0),
        });
    });
    h.key_up(KeyCode::KeyW);

    h.press(KeyCode::Escape);
    h.wait_for(&L::role(Role::Button, "Save now"), SCREEN);
    let save = Instant::now();
    h.click(&L::role(Role::Button, "Save now"));
    h.wait_for(&L::role_lang(Role::Status, WORLD_SAVED), SERVER);
    let save_now = save.elapsed().as_secs_f64();
    let quit_after_save = save_and_quit(&mut h);

    let result = serde_json::json!({
        "world": world,
        "first": first,
        "save_and_quit_s": first_quit,
        "again": again,
        "save_now_s": save_now,
        "save_and_quit_after_save_now_s": quit_after_save,
        "still": still,
        "walking": walking,
    });
    println!("BENCH_RESULT {result}");
}

/// Presses Ctrl+Enter on the main menu, and times the game, the first mesh shown, every chunk of
/// the render distance (8) held, and the last mesh shown before none is for 1.5 s.
fn load_with_ctrl_enter(h: &mut super::harness::Harness) -> serde_json::Value {
    use std::sync::atomic::Ordering;

    use crate::network::session::{ConnectStep, ConnectWatch};
    use crate::player::CurrentPlayerMarker;
    use crate::world::rendering::render::MESHES_SHOWN;
    use crate::world::ClientWorldMap;
    use shared::world::world_position_to_chunk_position;

    const RADIUS: i32 = 8;
    let shown_before = MESHES_SHOWN.load(Ordering::Relaxed);
    let start = Instant::now();
    ctrl(h, KeyCode::Enter);
    // The steps of the connecting card, as they change
    let mut steps: Vec<(String, f64)> = Vec::new();
    h.wait_until("the game", SERVER, |w| {
        let step = w
            .get_resource::<ConnectWatch>()
            .map(|watch| match watch.step {
                ConnectStep::LoadingChunks { .. } => "LoadingChunks".to_string(),
                step => format!("{step:?}"),
            });
        if let Some(step) = step {
            if steps.last().is_none_or(|(last, _)| *last != step) {
                steps.push((step, start.elapsed().as_secs_f64()));
            }
        }
        is_in(w, GameState::Game)
    });
    let in_game = start.elapsed().as_secs_f64();

    let wanted = (2 * RADIUS + 1).pow(3) as usize;
    let mut all_chunks = None;
    let mut last = (usize::MAX, usize::MAX);
    let mut last_change = start.elapsed().as_secs_f64();
    let mut frames = Vec::new();
    let mut first_mesh = None;
    loop {
        let frame = Instant::now();
        h.frames(1);
        frames.push(frame.elapsed().as_secs_f64() * 1e3);
        let now = start.elapsed().as_secs_f64();
        let world = h.world_mut();
        let center = world
            .query_filtered::<&Transform, With<CurrentPlayerMarker>>()
            .single(world)
            .map(|t| world_position_to_chunk_position(t.translation))
            .unwrap_or_default();
        let held = world
            .resource::<ClientWorldMap>()
            .blocks
            .chunk_positions()
            .filter(|c| (*c - center).abs().max_element() <= RADIUS)
            .count();
        let shown = MESHES_SHOWN.load(Ordering::Relaxed) - shown_before;
        if shown > 0 && first_mesh.is_none() {
            first_mesh = Some(now);
        }
        if held >= wanted && all_chunks.is_none() {
            all_chunks = Some(now);
        }
        if (held, shown) != last {
            last = (held, shown);
            last_change = now;
        }
        if (all_chunks.is_some() && now - last_change > 1.5) || now > 120. {
            break;
        }
    }
    let (held, shown) = last;
    frames.sort_by(f64::total_cmp);
    let percentile = |p: f64| frames[((frames.len() - 1) as f64 * p) as usize];
    serde_json::json!({
        "steps": steps,
        "in_game_s": in_game,
        "first_mesh_s": first_mesh,
        "all_chunks_s": all_chunks,
        "all_drawn_s": last_change,
        "chunks": held,
        "meshes_shown": shown,
        "frames": frames.len(),
        "frame_ms_p50": percentile(0.5),
        "frame_ms_p99": percentile(0.99),
        "frame_ms_max": percentile(1.0),
    })
}

/// Times `count` frames, each after `before` acted on the game: their median, 99th percentile
/// and longest, and how many there are per second.
fn frame_times(
    h: &mut super::harness::Harness,
    count: usize,
    mut before: impl FnMut(&mut super::harness::Harness),
) -> serde_json::Value {
    let start = Instant::now();
    let mut frames: Vec<f64> = (0..count)
        .map(|_| {
            before(h);
            let frame = Instant::now();
            h.frames(1);
            frame.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    let fps = count as f64 / start.elapsed().as_secs_f64();
    frames.sort_by(f64::total_cmp);
    let percentile = |p: f64| frames[((frames.len() - 1) as f64 * p) as usize];
    serde_json::json!({
        "fps": fps,
        "frame_ms_p50": percentile(0.5),
        "frame_ms_p99": percentile(0.99),
        "frame_ms_max": percentile(1.0),
    })
}

/// Opens the pause menu unless it is open, clicks Save and quit to title, and times it until the
/// main menu.
fn save_and_quit(h: &mut super::harness::Harness) -> f64 {
    if !h.is_visible(&L::role(Role::Button, "Save and quit to title")) {
        h.press(KeyCode::Escape);
    }
    h.wait_for(&L::role(Role::Button, "Save and quit to title"), SCREEN);
    let quit = Instant::now();
    h.click(&L::role(Role::Button, "Save and quit to title"));
    h.wait_until("the main menu", SERVER, |w| {
        is_in(w, GameState::Menu) && *w.resource::<State<MenuState>>().get() == MenuState::Main
    });
    quit.elapsed().as_secs_f64()
}

/// A new world played at the render distance `BENCH_RD` (default 8): Ctrl+Enter, then every
/// chunk received and drawn, then frames looking ahead and frames walking, which brings new
/// chunks in, then Save and quit to title. Says how long the world took to be drawn, how many
/// chunks, entities and triangles it holds, the memory of the process, the frame times, and
/// how long the quit took. `BENCH_DISK` is as in `bench_world_lifecycle`.
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_render_distance() {
    use std::sync::atomic::Ordering;

    use super::harness::{Options, STARTUP};
    use crate::world::rendering::render::{MESHES_SHOWN, MESHES_STARTED};
    use crate::world::ClientWorldMap;

    let radius: u32 = std::env::var("BENCH_RD")
        .ok()
        .and_then(|rd| rd.parse().ok())
        .unwrap_or(8);
    let folder = match std::env::var_os("BENCH_DISK") {
        Some(disk) => GameFolder::new_in(std::path::Path::new(&disk)),
        None => GameFolder::new(),
    }
    .with_file("video.ron", &format!("(render_distance: {radius})"))
    .with_world("Far");
    let mut h = super::harness::Harness::start(
        folder,
        Options {
            width: 1920,
            height: 1080,
            player_name: Some("PlayerOne".to_string()),
            ..Options::default()
        },
    );
    h.wait_for(&L::lang("home.singleplayer"), STARTUP);
    h.frames(10);

    let start = Instant::now();
    ctrl(&mut h, KeyCode::Enter);
    h.wait_for_game_state(GameState::Game, SERVER);
    let in_game = start.elapsed().as_secs_f64();

    // Drawn once neither the chunks held nor the meshes shown changed for two seconds
    let shown_before = MESHES_SHOWN.load(Ordering::Relaxed);
    let started_before = MESHES_STARTED.load(Ordering::Relaxed);
    let mut last = (usize::MAX, usize::MAX);
    let mut last_change = start.elapsed().as_secs_f64();
    let mut loading = Vec::new();
    // The chunks held and the meshes shown every quarter of a second
    let mut curve = Vec::new();
    loop {
        let frame = Instant::now();
        h.frames(1);
        loading.push(frame.elapsed().as_secs_f64() * 1e3);
        let now = start.elapsed().as_secs_f64();
        let held = h
            .world()
            .resource::<ClientWorldMap>()
            .blocks
            .chunk_positions()
            .count();
        let shown = MESHES_SHOWN.load(Ordering::Relaxed) - shown_before;
        if (held, shown) != last {
            last = (held, shown);
            last_change = now;
        }
        if now >= curve.len() as f64 * 0.25 {
            curve.push(serde_json::json!([now, held, shown]));
        }
        if now - last_change > 2. || now > 600. {
            break;
        }
    }
    let mut drawn = scene_stats(&mut h);
    drawn["meshes_started"] = (MESHES_STARTED.load(Ordering::Relaxed) - started_before).into();
    // A picture of the world drawn, for a human to look at the horizon
    h.snapshot(&format!("rd{radius}"));
    phase("still");
    let still = frame_times(&mut h, 600, |_| {});
    phase("walking");
    let walking = walk_for(&mut h, 10.);
    phase("quit");
    let after_walk = scene_stats(&mut h);
    let memory = memory();
    let quit = save_and_quit(&mut h);

    let result = serde_json::json!({
        "radius": radius,
        "in_game_s": in_game,
        "all_drawn_s": last_change,
        "loading": percentiles(&mut loading),
        "loading_curve": curve,
        "drawn": drawn,
        "still": still,
        "walking": walking,
        "after_walk": after_walk,
        "memory": memory,
        "save_and_quit_s": quit,
    });
    println!("BENCH_RESULT {result}");
}

/// Says when a phase of a benchmark starts, in ms since the Unix epoch, to find it in a profile.
fn phase(name: &str) {
    let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH);
    println!("BENCH_PHASE {name} {}", now.unwrap_or_default().as_millis());
}

/// The chunks the client holds, the chunk entities and the triangles of their meshes.
fn scene_stats(h: &mut super::harness::Harness) -> serde_json::Value {
    use crate::world::ClientWorldMap;

    let map = h.world().resource::<ClientWorldMap>();
    let renders = map.render.values();
    let liquid_entities = map
        .liquids
        .values()
        .filter(|liquids| liquids.entity.is_some())
        .count();
    let entities = renders
        .clone()
        .map(|r| r.solid_entities().count())
        .sum::<usize>()
        + liquid_entities;
    let triangles: usize = renders
        .map(|render| render.triangles.iter().sum::<usize>())
        .sum();
    serde_json::json!({
        "chunks": map.blocks.chunk_positions().count(),
        "entities": entities,
        "liquid_entities": liquid_entities,
        "triangles": triangles,
    })
}

/// The images of the main world that go to the GPU, by owner: the folder of the file loaded, or
/// for an image made at run time its label, else its size and format. Each is one texture of
/// wgpu once uploaded. Those read on the CPU only are counted apart.
fn texture_census(h: &mut super::harness::Harness) -> serde_json::Value {
    use bevy::asset::RenderAssetUsages;
    use std::collections::BTreeMap;

    let world = h.world();
    let server = world.resource::<AssetServer>();
    let mut owners: BTreeMap<String, usize> = BTreeMap::new();
    let mut cpu_only = 0;
    for (id, image) in world.resource::<Assets<Image>>().iter() {
        if !image.asset_usage.contains(RenderAssetUsages::RENDER_WORLD) {
            cpu_only += 1;
            continue;
        }
        let descriptor = &image.texture_descriptor;
        let owner = match server.get_path(id) {
            Some(path) => {
                let path = path.path().to_string_lossy().into_owned();
                match path.rsplit_once('/') {
                    Some((folder, _)) => format!("file {folder}/"),
                    None => format!("file {path}"),
                }
            }
            None => match descriptor.label {
                Some(label) => format!("label {label}"),
                None => format!(
                    "made {}x{}x{} {:?} mips {}",
                    descriptor.size.width,
                    descriptor.size.height,
                    descriptor.size.depth_or_array_layers,
                    descriptor.format,
                    descriptor.mip_level_count,
                ),
            },
        };
        *owners.entry(owner).or_default() += 1;
    }
    let mut owners: Vec<_> = owners.into_iter().collect();
    owners.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    serde_json::json!({
        "images": owners.iter().map(|(_, count)| count).sum::<usize>(),
        "cpu_only": cpu_only,
        "owners": owners
            .into_iter()
            .map(|(owner, count)| serde_json::json!([owner, count]))
            .collect::<Vec<_>>(),
    })
}

/// What a change of the look of the chunks costs the frames that draw it, at the render distance
/// `BENCH_RD` (default 8), once every chunk is drawn: a change of their materials, as the zones,
/// the night vision and the brightness made before (Bevy prepares, specializes and bins every
/// chunk drawn again), against a change of `ChunkLook`, as they make now, and frames with no
/// change. Each sample is the time of the `AFTER` frames that follow the change.
///
/// ```sh
/// BENCH_RD=8 cargo test -p client --release e2e::bench::bench_chunk_look_change -- --ignored \
///     --nocapture
/// ```
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_chunk_look_change() {
    use crate::world::rendering::render::MeshTriangles;
    use crate::world::{ChunkLook, ChunkMaterial, ClientWorldMap, MaterialResource};

    const AFTER: usize = 3;
    const SAMPLES: usize = 40;
    let radius: u32 = std::env::var("BENCH_RD")
        .ok()
        .and_then(|rd| rd.parse().ok())
        .unwrap_or(8);
    let folder = GameFolder::new()
        .with_file("video.ron", &format!("(render_distance: {radius})"))
        .with_world("Look");
    let refused = super::harness::RefusedPipelines::default();
    let mut h = super::game::enter_world_with(
        folder,
        "Look",
        super::harness::Options {
            refused_pipelines: Some(refused.clone()),
            ..default()
        },
    );
    // Drawn once the chunks held did not change for two seconds
    let mut last = (usize::MAX, Instant::now());
    while last.1.elapsed().as_secs_f64() < 2. {
        h.frames(1);
        let held = h
            .world()
            .resource::<ClientWorldMap>()
            .blocks
            .chunk_positions()
            .count();
        if held != last.0 {
            last = (held, Instant::now());
        }
    }
    // As many entities drawn with the chunk materials as the owner's render distance of 32
    // has (`BENCH_ENTITIES`, 15,700 by default): copies of the smallest mesh of a chunk, shrunk
    // to cover few pixels, the software renderer's cost being the pixels it fills
    let entities: usize = std::env::var("BENCH_ENTITIES")
        .ok()
        .and_then(|count| count.parse().ok())
        .unwrap_or(15_700);
    let world = h.world_mut();
    let smallest = {
        let mut chunks = world.query::<(
            &Mesh3d,
            &MeshMaterial3d<ChunkMaterial>,
            &GlobalTransform,
            &MeshTriangles,
        )>();
        chunks
            .iter(world)
            .min_by_key(|(.., triangles)| triangles.0)
            .map(|(mesh, material, at, _)| (mesh.clone(), material.clone(), at.translation()))
    };
    let (mesh, material, at) = smallest.expect("a chunk drawn");
    let shown = world
        .query::<&MeshMaterial3d<ChunkMaterial>>()
        .iter(world)
        .count();
    for i in 0..entities.saturating_sub(shown) {
        let step = Vec3::new(
            (i % 100) as f32,
            (i / 100 % 100) as f32,
            (i / 10_000) as f32,
        );
        world.spawn((
            mesh.clone(),
            material.clone(),
            Transform::from_translation(at + step * 0.2).with_scale(Vec3::splat(0.01)),
        ));
    }
    h.frames(30);
    let mut drawn = scene_stats(&mut h);
    let world = h.world_mut();
    drawn["chunk_material_entities"] = world
        .query::<&MeshMaterial3d<ChunkMaterial>>()
        .iter(world)
        .count()
        .into();
    // The numbers are worth nothing if the chunks' pipelines were refused
    let refused = refused.lock().unwrap().clone();
    assert!(refused.is_empty(), "pipelines refused: {refused:#?}");

    // The three in turn, so that a drift of the machine weighs on each alike
    let mut times = [Vec::new(), Vec::new(), Vec::new()];
    for i in 0..SAMPLES {
        for (kind, times) in times.iter_mut().enumerate() {
            let world = h.world_mut();
            match kind {
                0 => {}
                1 => {
                    let handles: Vec<_> = world
                        .resource::<MaterialResource>()
                        .chunk_materials
                        .values()
                        .cloned()
                        .collect();
                    let mut materials = world.resource_mut::<Assets<ChunkMaterial>>();
                    for handle in handles {
                        if let Some(material) = materials.get_mut(&handle) {
                            material.into_inner();
                        }
                    }
                }
                _ => world.resource_mut::<ChunkLook>().night_vision = (i % 2) as f32,
            }
            let start = Instant::now();
            h.frames(AFTER);
            times.push(start.elapsed().as_secs_f64() * 1e3);
        }
    }
    let [quiet, material, look] = times.map(|mut times| percentiles(&mut times));

    let result = serde_json::json!({
        "radius": radius,
        "drawn": drawn,
        "frames_per_sample": AFTER,
        "quiet": quiet,
        "material_changed": material,
        "look_changed": look,
    });
    println!("BENCH_RESULT {result}");
}

/// A picture of the horizon at the render distance `BENCH_RD` (default 8), for a human to look
/// at: the player of a new world flies up to y = 150 and looks ahead and a little down, once
/// every chunk is drawn. Saved with `UI_SNAPSHOTS=1`, as `horizon_rd{distance}`.
#[test]
#[ignore = "a picture for a human: run it in release with --ignored and UI_SNAPSHOTS=1"]
fn snapshot_the_horizon() {
    use super::harness::{Options, STARTUP};
    use crate::player::CurrentPlayerMarker;
    use crate::world::ClientWorldMap;

    let radius: u32 = std::env::var("BENCH_RD")
        .ok()
        .and_then(|rd| rd.parse().ok())
        .unwrap_or(8);
    let folder = GameFolder::new()
        .with_file("video.ron", &format!("(render_distance: {radius})"))
        .with_world("Far");
    let mut h = super::harness::Harness::start(
        folder,
        Options {
            width: 1920,
            height: 1080,
            player_name: Some("PlayerOne".to_string()),
            ..Options::default()
        },
    );
    h.wait_for(&L::lang("home.singleplayer"), STARTUP);
    h.frames(10);
    ctrl(&mut h, KeyCode::Enter);
    h.wait_for_game_state(GameState::Game, SERVER);

    h.key_down(KeyCode::KeyF);
    h.frames(2);
    h.key_up(KeyCode::KeyF);
    h.key_down(KeyCode::Space);
    h.wait_until("the player up in the air", SERVER, |w| {
        let mut players = w
            .try_query_filtered::<&Transform, With<CurrentPlayerMarker>>()
            .unwrap();
        players.iter(w).any(|player| player.translation.y > 150.)
    });
    h.key_up(KeyCode::Space);
    h.world_mut().write_message(MouseMotion {
        delta: Vec2::new(0., 40.),
    });

    // Drawn once the chunks held did not change for two seconds
    let mut last = (usize::MAX, Instant::now());
    while last.1.elapsed().as_secs_f64() < 2. {
        h.frames(1);
        let held = h
            .world()
            .resource::<ClientWorldMap>()
            .blocks
            .chunk_positions()
            .count();
        if held != last.0 {
            last = (held, Instant::now());
        }
    }
    h.frames(30);
    h.snapshot(&format!("horizon_rd{radius}"));
}

/// Walks ahead for `seconds`, turning slowly, and times the frames.
fn walk_for(h: &mut super::harness::Harness, seconds: f64) -> serde_json::Value {
    h.key_down(KeyCode::KeyW);
    let start = Instant::now();
    let mut frames = Vec::new();
    while start.elapsed().as_secs_f64() < seconds {
        h.world_mut().write_message(MouseMotion {
            delta: Vec2::new(0.5, 0.0),
        });
        let frame = Instant::now();
        h.frames(1);
        frames.push(frame.elapsed().as_secs_f64() * 1e3);
    }
    h.key_up(KeyCode::KeyW);
    let fps = frames.len() as f64 / start.elapsed().as_secs_f64();
    let mut result = percentiles(&mut frames);
    result["fps"] = fps.into();
    result
}

/// The median, 99th percentile and longest of `frames`, in ms, and how many there are.
fn percentiles(frames: &mut [f64]) -> serde_json::Value {
    frames.sort_by(f64::total_cmp);
    let percentile = |p: f64| frames[((frames.len() - 1) as f64 * p) as usize];
    serde_json::json!({
        "frames": frames.len(),
        "frame_ms_p50": percentile(0.5),
        "frame_ms_p99": percentile(0.99),
        "frame_ms_max": percentile(1.0),
    })
}

/// The resident memory of the process and its peak, in MiB.
fn memory() -> serde_json::Value {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|rest| rest.trim().trim_end_matches(" kB").parse::<f64>().ok())
            .map(|kib| kib / 1024.)
    };
    serde_json::json!({ "rss_mib": field("VmRSS:"), "peak_mib": field("VmHWM:") })
}

/// A flight over new land, as the owner's worst report: a creative player flies straight on at
/// sprint, the chunks it meets arrive from the integrated server and are meshed and shown, and
/// those it leaves behind are unloaded. The performance report records it, the systems timed
/// (`BENCH_SYSTEMS`), and is written once the flight ends; its main lines are printed.
///
/// ```sh
/// BENCH_SYSTEMS=1 BENCH_RD=16 BENCH_SECONDS=30 cargo test -p client --release \
///     e2e::bench::bench_flight -- --ignored --nocapture --test-threads 1
/// ```
///
/// `BENCH_RD` is the render distance (12 by default), `BENCH_SECONDS` the flight (20 s),
/// `BENCH_OUT` the folder the report is copied to (`target/bench`), as `flight-<BENCH_LABEL>.txt`
/// and `.json`. `BENCH_DISASTERS` (0 s by default) lets a tornado, an eruption and a tsunami
/// change the blocks around the player for that long before the flight, which then leaves those
/// chunks behind, with the world map open for the last `BENCH_MAP` seconds of it (0 s).
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_flight() {
    use super::harness::{Harness, Options};
    use crate::perf_report::recorder::Recorder;
    use crate::perf_report::{WriteReport, REPORTS_FOLDER};
    use crate::world::ClientWorldMap;
    use shared::players::game_mode::GameMode;
    use web_time::Duration;

    let env = |name: &str, default: f64| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let render = env("BENCH_RD", 12.) as u32;
    let seconds = env("BENCH_SECONDS", 20.);
    let folder = GameFolder::new()
        .with_file(
            "video.ron",
            &format!("(render_distance: {render}, perf_data: true)"),
        )
        .with_seeded_world("Flight", 7, 0, Duration::ZERO)
        .with_player("Flight", "Tester", |player| {
            player.position = Vec3::new(0., 140., 0.);
            player.game_mode = GameMode::Creative;
            player.is_flying = true;
        });
    // the performance data goes to the hub too: to one that answers nothing, not the real one
    let hub = crate::account::test_hub::TestHub::routes(Vec::new());
    let mut h = Harness::start(
        folder,
        Options {
            width: 640,
            height: 360,
            hub: Some(hub.url.clone()),
            ..Options::default()
        },
    );
    h.wait_for(&L::lang("home.singleplayer"), super::harness::STARTUP);
    h.click(&L::lang("home.singleplayer"));
    h.play_world("Flight");
    h.wait_for_game_state(GameState::Game, SERVER);

    // The chunks around the start arrive and are shown
    let start = Instant::now();
    let mut last = (usize::MAX, Instant::now());
    while last.1.elapsed().as_secs_f64() < 3. && start.elapsed().as_secs() < 180 {
        h.frames(1);
        let held = h.world().resource::<ClientWorldMap>().blocks.chunk_count();
        if held != last.0 {
            last = (held, Instant::now());
        }
    }
    let settled = start.elapsed().as_secs_f64();

    let disasters = env("BENCH_DISASTERS", 0.);
    if disasters > 0. {
        for disaster in ["tornado 5 40", "eruption 5 60", "tsunami 5 50"] {
            h.command(&format!("/disaster {disaster}"));
        }
        let map = env("BENCH_MAP", 0.).min(disasters);
        let calm = Instant::now();
        while calm.elapsed().as_secs_f64() < disasters - map {
            h.frames(1);
        }
        if map > 0. {
            h.press(KeyCode::KeyM);
            let open = Instant::now();
            while open.elapsed().as_secs_f64() < map {
                h.frames(1);
            }
            h.press(KeyCode::KeyM);
        }
        h.command("/disaster stop");
    }

    let flight_from = {
        let recorder = h.world().resource::<Recorder>();
        recorder.t(Instant::now())
    };

    h.key_down(KeyCode::ControlLeft);
    h.key_down(KeyCode::KeyW);
    let mut frames = Vec::new();
    let flight = Instant::now();
    while flight.elapsed().as_secs_f64() < seconds {
        let frame = Instant::now();
        h.frames(1);
        frames.push(frame.elapsed().as_secs_f64() * 1e3);
    }
    h.key_up(KeyCode::KeyW);
    h.key_up(KeyCode::ControlLeft);

    // The phases of the frames of the flight, as the report measured them
    let recorder = h.world().resource::<Recorder>();
    let flown: Vec<_> = recorder
        .frames
        .iter()
        .filter(|f| f.t >= flight_from)
        .copied()
        .collect();
    let phase = |i: usize| {
        let mut values: Vec<f64> = flown.iter().map(|f| f.phases[i] as f64).collect();
        let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
        let mut result = percentiles(&mut values);
        result["mean"] = mean.into();
        result
    };
    let hitches = recorder
        .events
        .iter()
        .filter(|e| {
            e.t >= flight_from
                && matches!(
                    e.kind,
                    crate::perf_report::recorder::EventKind::Hitch { .. }
                )
        })
        .count();
    let chunks = h.world().resource::<ClientWorldMap>().blocks.chunk_count();
    let result = serde_json::json!({
        "render_distance": render,
        "settled_s": settled,
        "chunks_at_end": chunks,
        "hitches": hitches,
        "frames": percentiles(&mut frames),
        "first": phase(0),
        "update": phase(2),
        "post": phase(3),
    });
    println!("BENCH_RESULT {result}");

    h.world_mut().trigger(WriteReport("the flight ended"));
    let written = h.folder().join(REPORTS_FOLDER);
    h.wait_until("the report written", SERVER, |_| {
        std::fs::read_dir(&written).is_ok_and(|mut d| d.next().is_some())
    });
    // its thread writes it
    h.frames(30);
    let out = std::env::var("BENCH_OUT").map_or_else(
        |_| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/bench"),
        std::path::PathBuf::from,
    );
    std::fs::create_dir_all(&out).unwrap();
    let label = std::env::var("BENCH_LABEL").unwrap_or_else(|_| "run".into());
    // the text and its JSON for the viewer
    for report in std::fs::read_dir(&written)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
    {
        let extension = report.extension().unwrap().to_string_lossy();
        let copy = out.join(format!("flight-{label}.{extension}"));
        std::fs::copy(&report, &copy).unwrap();
        println!("report: {}", copy.display());
    }
}

/// What a chunk mesh shown costs the main thread. The player jumps far (`/tp`) and stands still
/// while the chunks of the new place arrive and are shown, `BENCH_JUMPS` times (4), with the
/// minimap on and the shadows as the owner plays; each frame's main schedule is timed, and, with
/// the systems timed (`BENCH_SYSTEMS`), each main-world system's time in a frame is regressed on
/// the chunk meshes shown in it: the systems whose time grows with them are printed, with the ms
/// per 100 meshes shown in one frame. The UI's changes that would force Bevy's layout
/// (`ui::widgets::layout_gate`) are counted in the frames with and without meshes shown.
///
/// ```sh
/// BENCH_SYSTEMS=1 BENCH_RD=16 cargo test -p client --release --lib \
///     e2e::bench::bench_mesh_shown -- --ignored --nocapture --test-threads 1
/// ```
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_mesh_shown() {
    use std::collections::HashMap;

    use bevy::app::MainScheduleOrder;
    use bevy::ecs::schedule::Schedules;
    use bevy::ui::{ComputedUiRenderTargetInfo, ContentSize};

    use super::harness::{Harness, Options};
    use crate::perf_report::systems::Place;
    use crate::world::{ClientWorldMap, MeshTriangles};
    use shared::players::game_mode::GameMode;

    /// The chunk meshes shown in the frame, and the UI's entities whose change forces a layout.
    #[derive(Resource, Default)]
    struct Shown {
        meshes: u32,
        laid_out: Vec<(&'static str, Entity)>,
    }

    #[allow(clippy::type_complexity)]
    fn count_shown(
        mut shown: ResMut<Shown>,
        meshes: Query<(), (With<MeshTriangles>, Changed<Mesh3d>)>,
        node: Query<Entity, (With<Node>, Changed<Node>)>,
        added: Query<Entity, (With<Node>, Added<ComputedNode>)>,
        parent: Query<Entity, (With<Node>, Changed<ChildOf>)>,
        children: Query<Entity, (With<Node>, Changed<Children>)>,
        content: Query<Entity, (With<Node>, Changed<ContentSize>)>,
        scroll: Query<Entity, (With<Node>, Changed<ScrollPosition>)>,
        transform: Query<Entity, (With<Node>, Changed<UiTransform>)>,
        target: Query<Entity, (With<Node>, Changed<ComputedUiRenderTargetInfo>)>,
        mut removed: RemovedComponents<Node>,
    ) {
        shown.meshes = meshes.iter().count() as u32;
        let mut laid_out = Vec::new();
        for (kind, entities) in [
            ("Node", node.iter().collect::<Vec<_>>()),
            ("ComputedNode added", added.iter().collect()),
            ("ChildOf", parent.iter().collect()),
            ("Children", children.iter().collect()),
            ("ContentSize", content.iter().collect()),
            ("ScrollPosition", scroll.iter().collect()),
            ("UiTransform", transform.iter().collect()),
            ("render target", target.iter().collect()),
            ("Node removed", removed.read().collect()),
        ] {
            laid_out.extend(entities.into_iter().map(|e| (kind, e)));
        }
        shown.laid_out = laid_out;
    }

    let env = |name: &str, default: f64| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let render = env("BENCH_RD", 16.) as u32;
    let jumps = env("BENCH_JUMPS", 4.) as u32;
    let fly = env("BENCH_FLY", 0.);
    let folder = GameFolder::new()
        .with_file(
            "video.ron",
            &format!("(render_distance: {render}, shadows: true)"),
        )
        .with_file(
            "interface.ron",
            "(hints: Off, minimap: On, fps_counter: Number)",
        );
    // `BENCH_WORLD`: a copy of that saved world (a round one), joined as `BENCH_PLAYER`, flying
    let source = std::env::var("BENCH_WORLD").ok();
    let folder = match &source {
        Some(source) => folder.with_world_copy("Shown", std::path::Path::new(source)),
        None => folder
            .with_seeded_world("Shown", 7, 0, web_time::Duration::ZERO)
            .with_player("Shown", "Tester", |player| {
                player.position = Vec3::new(0., 140., 0.);
                player.game_mode = GameMode::Creative;
                player.is_flying = true;
            }),
    };
    let mut h = Harness::start(
        folder,
        Options {
            width: 1280,
            height: 720,
            player_name: source.and(std::env::var("BENCH_PLAYER").ok()),
            ..Options::default()
        },
    );
    h.wait_for(&L::lang("home.singleplayer"), super::harness::STARTUP);
    h.click(&L::lang("home.singleplayer"));
    h.play_world("Shown");
    h.wait_for_game_state(GameState::Game, SERVER);

    /// Runs frames until the chunks held stop changing for 3 s, at most `limit` s.
    fn settle(h: &mut Harness, limit: f64, mut each: impl FnMut(&mut Harness)) {
        let start = Instant::now();
        let mut last = (usize::MAX, Instant::now());
        while last.1.elapsed().as_secs_f64() < 3. && start.elapsed().as_secs_f64() < limit {
            each(h);
            let held = h.world().resource::<ClientWorldMap>().blocks.chunk_count();
            if held != last.0 {
                last = (held, Instant::now());
            }
        }
    }
    settle(&mut h, 180., |h| h.frames(1));
    h.world_mut().init_resource::<Shown>();
    h.world_mut()
        .resource_mut::<Schedules>()
        .add_systems(Last, count_shown);
    h.frames(2);

    let timed = std::env::var_os("BENCH_SYSTEMS").is_some();
    shared::perf::set_enabled(timed);
    crate::perf_report::systems::take_seconds();
    // by frame: the meshes shown, the main schedule's wall time (ms), each system's time (ms)
    let mut frames: Vec<(u32, f64, HashMap<String, f64>)> = Vec::new();
    // the UI's changes forcing a layout, by kind and entity, in frames with and without meshes
    let mut ui: [HashMap<(&'static str, String), u32>; 2] = Default::default();
    // by frames with and without meshes: the frames, those the UI was laid out in (with the
    // systems timed), those the player moved in
    let mut ui_frames = [[0u32; 3]; 2];
    let mut was = None;
    let mut frame = |h: &mut Harness| {
        let world = h.app.world_mut();
        let start = Instant::now();
        world.resource_scope(|world, order: Mut<MainScheduleOrder>| {
            for &label in &order.labels {
                let _ = world.try_run_schedule(label);
            }
        });
        let main = start.elapsed().as_secs_f64() * 1e3;
        let apps = h.app.sub_apps_mut();
        for sub_app in apps.sub_apps.values_mut() {
            sub_app.extract(apps.main.world_mut());
            sub_app.update();
        }
        apps.main.world_mut().clear_trackers();
        let shown = std::mem::take(&mut *h.world_mut().resource_mut::<Shown>());
        let with = (shown.meshes > 0) as usize;
        let world = h.world_mut();
        let at = world
            .query_filtered::<&Transform, With<crate::player::CurrentPlayerMarker>>()
            .single(world)
            .ok()
            .map(|t| t.translation);
        let moved = std::mem::replace(&mut was, at) != at;
        for (kind, entity) in shown.laid_out {
            let what = describe(h.world(), entity);
            *ui[with].entry((kind, what)).or_default() += 1;
        }
        let systems: HashMap<String, f64> = crate::perf_report::systems::take_seconds()
            .into_iter()
            .filter(|s| !matches!(s.place, Place::Render | Place::Wrapper | Place::Elsewhere))
            .map(|s| (format!("{:?} {}", s.place, s.name), s.total_ms))
            .collect();
        let laid_out = systems
            .keys()
            .any(|name| name.ends_with("ui_layout_system"));
        for (count, add) in ui_frames[with].iter_mut().zip([true, laid_out, moved]) {
            *count += add as u32;
        }
        frames.push((shown.meshes, main, systems));
    };
    if fly > 0. {
        // `BENCH_FLY`: seconds of a flight straight on at sprint, the chunks streaming in
        super::portal_far_shot::look_along(&mut h, Vec3::new(1.0, 0.0, 0.0));
        h.key_down(KeyCode::ControlLeft);
        h.key_down(KeyCode::KeyW);
        let start = Instant::now();
        while start.elapsed().as_secs_f64() < fly {
            frame(&mut h);
        }
        h.key_up(KeyCode::KeyW);
        h.key_up(KeyCode::ControlLeft);
    } else {
        for jump in 0..jumps {
            let x = 3000. * (jump + 1) as f32;
            h.command(&format!("/tp {x} 140 0"));
            settle(&mut h, 120., &mut frame);
        }
    }

    // The main schedule's time by the meshes shown in the frame
    let n = frames.len() as f64;
    println!("{} frames at RD {render}", frames.len());
    for (lo, hi) in [(0, 0), (1, 9), (10, 29), (30, 99), (100, u32::MAX)] {
        let mut times: Vec<f64> = frames
            .iter()
            .filter(|(m, ..)| (lo..=hi).contains(m))
            .map(|(_, t, _)| *t)
            .collect();
        if times.is_empty() {
            continue;
        }
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        let meshes: f64 = frames
            .iter()
            .filter(|(m, ..)| (lo..=hi).contains(m))
            .map(|(m, ..)| *m as f64)
            .sum::<f64>()
            / times.len() as f64;
        println!(
            "  {lo:>3}..{hi:<10} meshes shown: {:>5} frames, {meshes:>6.1} meshes, main schedule \
             mean {mean:.2} ms, {}",
            times.len(),
            percentiles(&mut times)
        );
    }
    let regress = |ys: &dyn Fn(usize) -> f64| {
        let mx = frames.iter().map(|f| f.0 as f64).sum::<f64>() / n;
        let my = (0..frames.len()).map(ys).sum::<f64>() / n;
        let (mut sxy, mut sxx) = (0.0, 0.0);
        for (i, f) in frames.iter().enumerate() {
            let dx = f.0 as f64 - mx;
            sxy += dx * (ys(i) - my);
            sxx += dx * dx;
        }
        (sxy / sxx.max(1e-9), my)
    };
    let (slope, mean) = regress(&|i| frames[i].1);
    println!(
        "Main schedule: {:.3} ms per 100 meshes shown in a frame (mean {mean:.2} ms per frame)",
        slope * 100.
    );

    // The UI's changes that force a layout, with and without meshes shown in the frame
    for (with, what) in [(1, "with meshes shown"), (0, "without")] {
        let [all, laid, moved] = ui_frames[with];
        println!(
            "UI laid out in {laid} of {all} frames {what} (the player moved in {moved}); the \
             changes the layout reads, per frame:"
        );
        let mut by_label: HashMap<String, u32> = HashMap::new();
        for ((kind, entity), count) in &ui[with] {
            *by_label.entry(format!("{kind:<18} {entity}")).or_default() += count;
        }
        let mut by_label: Vec<_> = by_label.into_iter().collect();
        by_label.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        for (what, count) in by_label.into_iter().take(15) {
            println!("  {:>6.3}  {what}", count as f64 / all.max(1) as f64);
        }
    }
    if !timed {
        println!("Systems not timed: set BENCH_SYSTEMS=1");
        return;
    }
    let mut names: Vec<String> = frames
        .iter()
        .flat_map(|f| f.2.keys().cloned())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    names.sort();
    let mut slopes: Vec<(f64, f64, &String)> = names
        .iter()
        .map(|name| {
            let (slope, mean) = regress(&|i| frames[i].2.get(name).copied().unwrap_or(0.0));
            (slope * 100., mean, name)
        })
        .collect();
    slopes.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("Main-world systems, ms per 100 meshes shown in a frame / mean ms per frame:");
    for (slope, mean, name) in slopes.iter().take(30) {
        println!("  {slope:>7.3} / {mean:>6.3}  {name}");
    }
}

/// The render thread of a player standing still, once the chunks of its render distance are all
/// shown, with the shaders High as the owner plays: the performance report records the systems
/// of the render world (`BENCH_SYSTEMS`) for `BENCH_SECONDS` (20 s) and is copied to `BENCH_OUT`
/// (`target/bench`) as `render-<BENCH_LABEL>.txt` and `.json`; the render world's heaviest
/// systems are printed.
///
/// ```sh
/// BENCH_SYSTEMS=1 BENCH_RD=24 cargo test -p client --release --lib \
///     e2e::bench::bench_render_thread -- --ignored --nocapture --test-threads 1
/// ```
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_render_thread() {
    use super::harness::{Harness, Options};
    use crate::perf_report::{WriteReport, REPORTS_FOLDER};
    use crate::world::ClientWorldMap;
    use crate::world::ShaderQuality;
    use shared::players::game_mode::GameMode;
    use web_time::Duration;

    let env = |name: &str, default: f64| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let render = env("BENCH_RD", 24.) as u32;
    let seconds = env("BENCH_SECONDS", 20.);
    let folder = GameFolder::new()
        .with_file(
            "video.ron",
            &format!("(render_distance: {render}, perf_data: true)"),
        )
        .with_seeded_world("Still", 7, 0, Duration::ZERO)
        .with_player("Still", "Tester", |player| {
            player.position = Vec3::new(0., 140., 0.);
            player.camera_transform = Transform::from_rotation(Quat::from_rotation_x(-0.3));
            player.game_mode = GameMode::Creative;
            player.is_flying = true;
        });
    let hub = crate::account::test_hub::TestHub::routes(Vec::new());
    let refused = super::harness::RefusedPipelines::default();
    let census = super::harness::ViewCensus::default();
    let mut h = Harness::start(
        folder,
        Options {
            width: 640,
            height: 360,
            shaders: Some(ShaderQuality::High),
            hub: Some(hub.url.clone()),
            refused_pipelines: Some(refused.clone()),
            view_census: Some(census.clone()),
            game_mesh_slabs: true,
            ..Options::default()
        },
    );
    h.wait_for(&L::lang("home.singleplayer"), super::harness::STARTUP);
    h.click(&L::lang("home.singleplayer"));
    h.play_world("Still");
    h.wait_for_game_state(GameState::Game, SERVER);
    // The sun stands still: at the second a frame lavapipe takes, it would turn far enough
    // between two frames for the map of the sky to be made again on each, which at 60 FPS it
    // turns in a hundred
    h.command("/gamerule daylight_cycle false");
    // At the hour the world starts at, whatever the time the join took: at dusk the light fades
    // and the clouds move on with each second, so two runs would not show the same picture
    h.command("/time set dusk");

    // The chunks around the player arrive and are shown
    let start = Instant::now();
    let mut last = (usize::MAX, Instant::now());
    while last.1.elapsed().as_secs_f64() < 5. && start.elapsed().as_secs() < 300 {
        h.frames(1);
        let held = h.world().resource::<ClientWorldMap>().blocks.chunk_count();
        if held != last.0 {
            last = (held, Instant::now());
        }
    }
    let settled = start.elapsed().as_secs_f64();
    // `BENCH_EXTRA_TEXTURES` textures more, alive but never drawn: what the count of textures
    // alone costs the render thread
    let extra = env("BENCH_EXTRA_TEXTURES", 0.) as usize;
    let _extra: Vec<Handle<Image>> = (0..extra)
        .map(|_| {
            h.world_mut()
                .resource_mut::<Assets<Image>>()
                .add(Image::default())
        })
        .collect();
    // The player's camera draws into the image of the screen: a window without a surface draws
    // nothing
    let image = bevy::camera::RenderTarget::Image(h.target.clone().into());
    h.set_camera_targets(image);
    h.frames(20);
    // The report covers only the frames standing still
    {
        let mut recorder = h
            .world_mut()
            .resource_mut::<crate::perf_report::recorder::Recorder>();
        recorder.seconds.clear();
        recorder.frames.clear();
        recorder.events.clear();
    }
    let still = Instant::now();
    let mut frames = Vec::new();
    while still.elapsed().as_secs_f64() < seconds {
        let frame = Instant::now();
        h.frames(1);
        frames.push(frame.elapsed().as_secs_f64() * 1e3);
    }
    let result = serde_json::json!({
        "render_distance": render,
        "settled_s": settled,
        "extra_textures": extra,
        "chunks": h.world().resource::<ClientWorldMap>().blocks.chunk_count(),
        "drawn": scene_stats(&mut h),
        "frames": percentiles(&mut frames),
        "views": census_of_the_views(&mut h, &census),
        "textures": texture_census(&mut h),
    });
    println!("BENCH_RESULT {result}");
    // The numbers are worth nothing if a pipeline was refused: what it draws is missing
    let refused = refused.lock().unwrap().clone();
    assert!(refused.is_empty(), "pipelines refused: {refused:?}");

    h.world_mut().trigger(WriteReport("standing still ended"));
    let written = h.folder().join(REPORTS_FOLDER);
    h.wait_until("the report written", SERVER, |_| {
        std::fs::read_dir(&written).is_ok_and(|d| {
            d.filter_map(Result::ok)
                .any(|e| e.path().extension().is_some_and(|e| e == "json"))
        })
    });
    h.frames(30);
    let out = std::env::var("BENCH_OUT").map_or_else(
        |_| std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/bench"),
        std::path::PathBuf::from,
    );
    std::fs::create_dir_all(&out).unwrap();
    let label = std::env::var("BENCH_LABEL").unwrap_or_else(|_| "run".into());
    for report in std::fs::read_dir(&written)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
    {
        let extension = report.extension().unwrap().to_string_lossy();
        let copy = out.join(format!("render-{label}.{extension}"));
        std::fs::copy(&report, &copy).unwrap();
        if extension == "txt" {
            let text = std::fs::read_to_string(&copy).unwrap();
            for line in text
                .lines()
                .filter(|l| l.contains("render world") || l.contains("run_render_schedule"))
            {
                println!("{line}");
            }
        }
        println!("report: {}", copy.display());
    }
    // The picture, to compare the frames of two builds
    let shot = out.join(format!("render-{label}.png"));
    h.screenshot().save(&shot).unwrap();
    println!("picture: {}", shot.display());
}

/// What the render world draws, counted in one of its frames after the frames timed.
fn census_of_the_views(
    h: &mut super::harness::Harness,
    census: &super::harness::ViewCensus,
) -> serde_json::Value {
    *census.lock().unwrap() = Some(serde_json::Value::Null);
    h.frames(3);
    census.lock().unwrap().take().unwrap_or_default()
}

/// The views of the render world in the last frame (the cameras, the shadow maps' views, the
/// others), and for each binned phase the views it was drawn in and its draws: the batch sets
/// drawn by one multi-draw each, and the bins drawn one by one.
pub(super) fn view_census(world: &mut World) -> serde_json::Value {
    use bevy::core_pipeline::core_3d::{AlphaMask3d, Opaque3d};
    use bevy::core_pipeline::prepass::{AlphaMask3dPrepass, Opaque3dPrepass};
    use bevy::pbr::{Shadow, ShadowView};
    use bevy::render::camera::ExtractedCamera;
    use bevy::render::render_phase::{BinnedPhaseItem, ViewBinnedRenderPhases};
    use bevy::render::view::ExtractedView;

    fn phase<P: BinnedPhaseItem>(world: &World) -> serde_json::Value {
        let Some(phases) = world.get_resource::<ViewBinnedRenderPhases<P>>() else {
            return serde_json::Value::Null;
        };
        let drawn: Vec<_> = phases
            .values()
            .filter(|phase| !phase.is_empty())
            .map(|phase| {
                phase.multidrawable_meshes.len()
                    + phase.batchable_meshes.len()
                    + phase.unbatchable_meshes.len()
                    + phase.non_mesh_items.len()
            })
            .collect();
        serde_json::json!({ "views": drawn.len(), "draws": drawn })
    }
    let views = world.query::<&ExtractedView>().iter(world).count();
    let cameras = world
        .query_filtered::<(), (With<ExtractedView>, With<ExtractedCamera>)>()
        .iter(world)
        .count();
    let shadows = world
        .query_filtered::<(), (With<ExtractedView>, With<ShadowView>)>()
        .iter(world)
        .count();
    let images = world
        .resource::<bevy::render::render_asset::RenderAssets<bevy::render::texture::GpuImage>>()
        .iter()
        .count();
    // The GPU's objects alive: wgpu tracks every buffer and texture of each pass and command
    // buffer in tables as long as their count
    let live = world
        .resource::<bevy::render::renderer::RenderInstance>()
        .generate_report()
        .map(|report| {
            let hub = report.hub;
            serde_json::json!({
                "buffers": hub.buffers.num_kept_from_user,
                "textures": hub.textures.num_kept_from_user,
                "texture_views": hub.texture_views.num_kept_from_user,
                "bind_groups": hub.bind_groups.num_kept_from_user,
            })
        });
    serde_json::json!({
        "gpu_objects": live,
        "mesh_slabs": mesh_slabs(world),
        "images": images,
        "views": views,
        "cameras": cameras,
        "shadow_views": shadows,
        "opaque": phase::<Opaque3d>(world),
        "alpha_mask": phase::<AlphaMask3d>(world),
        "opaque_prepass": phase::<Opaque3dPrepass>(world),
        "alpha_mask_prepass": phase::<AlphaMask3dPrepass>(world),
        "shadow": phase::<Shadow>(world),
    })
}

/// The buffers Bevy packs the meshes into (its slabs), by layout of their elements: for each, the
/// slabs, their MiB and the meshes in them, the most used first. A binned phase draws the meshes
/// of each slab apart, in each view: each slab of a layout drawn is a batch set more, with the
/// buffers written and the bind group made for it on every frame.
fn mesh_slabs(world: &World) -> serde_json::Value {
    use bevy::platform::collections::HashMap;
    use bevy::render::mesh::allocator::{ElementClass, MeshAllocator};

    let allocator = world.resource::<MeshAllocator>();
    let mut meshes = HashMap::<_, usize>::default();
    for slab in allocator.key_to_slab.values() {
        *meshes.entry(*slab).or_default() += 1;
    }
    let mut layouts = HashMap::<_, (&str, usize, u64, usize)>::default();
    for (id, slab) in &allocator.slabs {
        let class = allocator
            .key_to_slab
            .iter()
            .find(|(_, s)| *s == id)
            .map_or("", |(key, _)| match key.class {
                ElementClass::Vertex => "vertex",
                ElementClass::Index => "index",
                _ => "other",
            });
        let entry = layouts
            .entry(*slab.element_layout())
            .or_insert((class, 0, 0, 0));
        entry.1 += 1;
        entry.2 += slab.buffer_size();
        entry.3 += meshes.get(id).copied().unwrap_or(0);
    }
    let mut layouts: Vec<_> = layouts.into_values().collect();
    layouts.sort_by_key(|(_, _, _, meshes)| std::cmp::Reverse(*meshes));
    serde_json::json!({
        "slabs": allocator.slabs.len(),
        "mib": allocator.slabs_size() >> 20,
        "layouts": layouts
            .iter()
            .map(|(class, slabs, bytes, meshes)| {
                serde_json::json!({
                    "class": class,
                    "slabs": slabs,
                    "mib": bytes >> 20,
                    "meshes": meshes,
                })
            })
            .collect::<Vec<_>>(),
    })
}

/// The spread of `samples` (ms): their count, mean, median, 90th and 99th percentiles, longest.
fn spread(samples: &mut [f64]) -> serde_json::Value {
    if samples.is_empty() {
        return serde_json::Value::Null;
    }
    samples.sort_by(f64::total_cmp);
    let at = |p: f64| samples[((samples.len() - 1) as f64 * p) as usize];
    let mean = samples.iter().sum::<f64>() / samples.len() as f64;
    serde_json::json!({
        "n": samples.len(),
        "mean": (mean * 1e3).round() / 1e3,
        "p50": (at(0.5) * 1e3).round() / 1e3,
        "p90": (at(0.9) * 1e3).round() / 1e3,
        "p99": (at(0.99) * 1e3).round() / 1e3,
        "max": (at(1.0) * 1e3).round() / 1e3,
    })
}

/// Times `count` frames, each after `before` acted on the game: on the wall, on the GPU
/// (`BENCH_GPU_TIMES`).
fn far_frames(
    h: &mut super::harness::Harness,
    count: usize,
    mut before: impl FnMut(&mut super::harness::Harness, usize),
) -> serde_json::Value {
    use crate::world::rendering::bench::GPU_FRAMES_MS;
    // the player's camera draws into the image of the screen: a window without a surface draws
    // nothing
    let image = bevy::camera::RenderTarget::Image(h.target.clone().into());
    h.set_camera_targets(image);
    h.frames(20);
    GPU_FRAMES_MS.lock().unwrap().clear();
    crate::local_server::take_perf();
    let mut wall = Vec::new();
    for i in 0..count {
        before(h, i);
        let frame = Instant::now();
        h.frames(1);
        wall.push(frame.elapsed().as_secs_f64() * 1e3);
    }
    let mut gpu: Vec<f64> = GPU_FRAMES_MS.lock().unwrap().drain(..).collect();
    let perf = crate::local_server::take_perf();
    let mut ticks: Vec<f64> = perf
        .fixed_ticks_ms
        .iter()
        .map(|&ms| f64::from(ms))
        .collect();
    serde_json::json!({
        "wall_ms": spread(&mut wall),
        "gpu_ms": spread(&mut gpu),
        "server_tick_ms": spread(&mut ticks),
        "server_chunks": perf.chunks_loaded,
    })
}

/// The far trace of a shot and the outline of the gun's aim, from the eye of the player's
/// camera along `way`, timed as the client makes them (`portal::shot`, `outline_aimed_block`),
/// and how long the path is.
fn far_aim_costs(h: &mut super::harness::Harness, way: Vec3) -> serde_json::Value {
    use crate::camera::CameraController;
    use crate::world::rendering::climate::WorldBiomes;
    use crate::world::solar::SolarSight;
    use crate::world::ClientWorldMap;
    use shared::world::portal_far;

    super::portal_far_shot::look_along(h, way);
    h.frames(5);
    let w = h.world_mut();
    let eye = w
        .query_filtered::<&Transform, With<CameraController>>()
        .single(w)
        .unwrap()
        .translation;
    let map = &w.resource::<ClientWorldMap>().blocks;
    let sight = w.get_resource::<SolarSight>().and_then(|s| s.0.clone());
    let terrain = w
        .get_resource::<WorldBiomes>()
        .map(|biomes| biomes.0.clone())
        .filter(|terrain| !terrain.is_void());
    let surface = terrain
        .as_ref()
        .map(|terrain| move |x: i32, z: i32| terrain.column_shape(x, z).height);
    let sight = portal_far::Sight {
        world: map,
        time: sight.as_ref().map_or(0.0, |sight| sight.time),
        anchor: sight.as_ref().map_or(IVec2::ZERO, |sight| sight.anchor),
        surface: surface
            .as_ref()
            .map(|surface| surface as &dyn Fn(i32, i32) -> i32),
    };
    let mut traces = Vec::new();
    let mut traced = None;
    for _ in 0..20 {
        let start = Instant::now();
        traced = Some(portal_far::trace(&sight, eye, way));
        traces.push(start.elapsed().as_secs_f64() * 1e3);
    }
    let traced = traced.unwrap();
    let mut outlines = Vec::new();
    let mut outlined = None;
    for _ in 0..200 {
        let start = Instant::now();
        outlined = portal_far::aimed(map, eye, way, 4096.0);
        outlines.push(start.elapsed().as_secs_f64() * 1e3);
    }
    // a read of the ground past the loaded chunks, as the trace makes them (1 024 at the most)
    let column_us = surface.as_ref().map(|surface| {
        let start = Instant::now();
        for k in 0..1024 {
            let at = eye + way * (100. + 7. * k as f32);
            black_box(surface(at.x.floor() as i32, at.z.floor() as i32));
        }
        start.elapsed().as_secs_f64() * 1e6 / 1024.
    });
    serde_json::json!({
        "ground_read_us": column_us.map(|us| (us * 100.).round() / 100.),
        "length": traced.length.round(),
        "end": match &traced.end {
            Ok(portal_far::FarEnd::Face { .. }) => "face".to_string(),
            Ok(portal_far::FarEnd::Ground { .. }) => "ground".to_string(),
            Err(refusal) => format!("{refusal:?}"),
        },
        "trace_ms": spread(&mut traces),
        "outline_hit": outlined.map(|hit| (hit.position.as_vec3() - eye).length().round()),
        "outline_ms": spread(&mut outlines),
    })
}

/// What the portal gun past its near reach costs (`docs/rfcs/portal-far.md`), in the pack of
/// Space at render distance 4: the far trace and the outline of the far aim, timed alone for a
/// steep, a grazing and a level aim over the Earth and one into the sky; the frames with the gun
/// aimed far, its aim sweeping and still; and the frames
/// looking through a pair of portals in one world (on a planet) and from the same place into
/// another (the Earth), against looking away. The GPU's times need it idle:
///
/// ```sh
/// BENCH_GPU=1 BENCH_GPU_TIMES=1 cargo test --profile play -p client --lib \
///     e2e::bench::bench_portal_far -- --ignored --nocapture
/// ```
#[test]
#[ignore = "benchmark: run it in the play profile with --ignored"]
fn bench_portal_far() {
    use super::portal_far_shot::look_along;
    use super::portal_worlds::{shoot_a_portal, space_world_with_the_gun, stand_over_the_ground};
    use super::space_living::local_player;
    use crate::camera::CameraController;
    use crate::portal::PortalCamera;
    use crate::world::ClientWorldMap;
    use shared::world::PortalColor;

    shared::perf::set_enabled(true);
    let mut results = serde_json::Map::new();
    let sweep = |h: &mut super::harness::Harness, i: usize| {
        let w = h.world_mut();
        let mut controller = w.query::<&mut CameraController>().single_mut(w).unwrap();
        let back_and_forth = if (i / 100).is_multiple_of(2) { 1. } else { -1. };
        controller.angle_x += 0.002 * back_and_forth;
    };
    let still = |_: &mut super::harness::Harness, _: usize| {};
    let grazing = Vec3::new(0., -0.04, -1.).normalize();
    let aims = [
        ("steep", Vec3::new(0., -0.25, -1.)),
        ("grazing", Vec3::new(0., -0.04, -1.)),
        ("level", Vec3::new(0., 0.0, -1.)),
        ("sky", Vec3::new(0.2, 0.5, -1.)),
    ];

    // A plain world of the game, render distance 12, 60 blocks over its ground
    {
        let name = "BenchFarPlain";
        let folder = GameFolder::new()
            .with_file(
                crate::constants::VIDEO_SETTINGS_PATH,
                "(render_distance: 12, clouds: Off)",
            )
            .with_seeded_world(name, 42, shared::NOON_IN_DAY, std::time::Duration::ZERO)
            .with_player(name, "Tester", |player| {
                player.position = Vec3::new(0.5, 140.9, 0.5);
                player.game_mode = shared::players::game_mode::GameMode::Creative;
                player.is_flying = true;
                player.inventory.inner.insert(
                    0,
                    shared::world::ItemStack {
                        item_id: shared::world::ItemId::PortalGun,
                        item_type: shared::world::ItemId::PortalGun.get_default_type(),
                        nb: 1,
                    },
                );
            });
        let mut h = enter_world(folder, name);
        h.resize(1920, 1080);
        h.hide_the_view_model();
        let start = local_player(h.world()).position;
        stand_over_the_ground(&mut h, start.x, start.y, start.z);
        let feet = local_player(h.world()).position;
        h.command(&format!("/tp {} {} {}", feet.x, feet.y + 60., feet.z));
        h.wait_until("high", SERVER, |w| {
            local_player(w).position.y > feet.y + 55.
        });
        super::places::settle(&mut h);
        for (name, way) in aims {
            let costs = far_aim_costs(&mut h, way.normalize());
            println!("BENCH_FAR plain aim {name}: {costs}");
            results.insert(format!("plain_aim_{name}"), costs);
        }
        look_along(&mut h, grazing);
        let sweeping = far_frames(&mut h, 600, sweep);
        println!("BENCH_FAR plain frames aimed_sweeping: {sweeping}");
        results.insert("plain_aimed_sweeping".into(), sweeping);
    }

    let mut h = space_world_with_the_gun("BenchFar");
    h.resize(1920, 1080);
    h.hide_the_view_model();

    // Over the Earth, 60 blocks over the ground
    let start = local_player(h.world()).position;
    stand_over_the_ground(&mut h, start.x, start.y, start.z);
    let feet = local_player(h.world()).position;
    h.command(&format!("/tp {} {} {}", feet.x, feet.y + 60., feet.z));
    h.wait_until("high", SERVER, |w| {
        local_player(w).position.y > feet.y + 55.
    });
    super::places::settle(&mut h);
    for (name, way) in aims {
        let costs = far_aim_costs(&mut h, way.normalize());
        println!("BENCH_FAR aim {name}: {costs}");
        results.insert(format!("aim_{name}"), costs);
    }

    // The gun aimed far, grazing, the aim sweeping a little each frame and still
    look_along(&mut h, grazing);
    for (name, frames) in [
        ("sweeping", far_frames(&mut h, 600, sweep)),
        ("still", far_frames(&mut h, 600, still)),
    ] {
        println!("BENCH_FAR frames aimed_{name}: {frames}");
        results.insert(format!("aimed_{name}"), frames);
    }

    // A far shot, grazing: traced by the server, flown, its chunks made, its portal opened
    look_along(&mut h, grazing);
    h.frames(20);
    shared::perf::keep_samples("server.portal_far.trace");
    shared::perf::take_samples("server.portal_far.trace");
    crate::local_server::take_perf();
    let fired = Instant::now();
    super::game::hold_click(
        &mut h,
        &L::marker::<crate::ui::hud::hotbar::Hotbar>(),
        MouseButton::Left,
        3,
    );
    h.wait_until("the far portal", SERVER, |w| {
        super::portals::own_portal(w, PortalColor::Blue).is_some()
    });
    let opened_ms = fired.elapsed().as_secs_f64() * 1e3;
    let perf = crate::local_server::take_perf();
    let mut ticks: Vec<f64> = perf
        .fixed_ticks_ms
        .iter()
        .map(|&ms| f64::from(ms))
        .collect();
    let mut traced = shared::perf::take_samples("server.portal_far.trace");
    let portal = super::portals::own_portal(h.world(), PortalColor::Blue).unwrap();
    let shot = serde_json::json!({
        "fired_to_open_ms": opened_ms.round(),
        "distance": Vec3::from(portal.frame().translation).distance(feet).round(),
        "server_trace_ms": spread(&mut traced),
        "server_tick_ms": spread(&mut ticks),
        "chunks_generated": perf.chunks_generated,
    });
    println!("BENCH_FAR shot: {shot}");
    results.insert("far_shot".into(), shot);

    // A pair of portals on the planet of sheets, 100 blocks apart, looked through from the first
    let sheets = {
        let map = h.world().resource::<ClientWorldMap>();
        let solar = map.blocks.solar().expect("the pack tells its system");
        let planet = solar.planets.iter().find(|planet| planet.sheets.is_some());
        planet.expect("a planet of sheets").sheets.unwrap()
    };
    let (x, z) = (sheets.middle.x as f32 + 0.5, sheets.middle.y as f32 + 0.5);
    stand_over_the_ground(&mut h, x, (sheets.top - 40) as f32, z);
    shoot_a_portal(&mut h, PortalColor::Blue);
    let here = local_player(h.world()).position;
    stand_over_the_ground(&mut h, x + 100., here.y + 20., z);
    shoot_a_portal(&mut h, PortalColor::Orange);
    let look_at_blue = |h: &mut super::harness::Harness, away: bool| {
        h.command(&format!("/tp {} {} {}", here.x, here.y, here.z));
        h.wait_until("back by the blue portal", SERVER, |w| {
            local_player(w).position.distance(here) < 2.
        });
        let blue = super::portals::own_portal(h.world(), PortalColor::Blue).unwrap();
        let target = Vec3::from(blue.frame().translation);
        let eye = {
            let w = h.world_mut();
            w.query_filtered::<&Transform, With<CameraController>>()
                .single(w)
                .unwrap()
                .translation
        };
        let way = (target - eye).normalize();
        look_along(h, if away { -way } else { way });
        super::places::settle(h);
        h.frames(60);
    };
    let active_portal_cameras = |h: &mut super::harness::Harness| {
        let w = h.world_mut();
        w.query::<(&PortalCamera, &Camera, Has<crate::portal::camera::Dormant>)>()
            .iter(w)
            .filter(|(_, camera, dormant)| camera.is_active && !dormant)
            .count()
    };
    for (name, away) in [("same_world_through", false), ("same_world_away", true)] {
        look_at_blue(&mut h, away);
        let mut frames = far_frames(&mut h, 600, still);
        frames["portal_cameras"] = active_portal_cameras(&mut h).into();
        println!("BENCH_FAR frames {name}: {frames}");
        results.insert(name.into(), frames);
    }
    // The orange one on the Earth: the blue one looks into another world
    let earth = start;
    stand_over_the_ground(&mut h, earth.x + 20., earth.y, earth.z);
    shoot_a_portal(&mut h, PortalColor::Orange);
    for (name, away) in [("other_world_through", false), ("other_world_away", true)] {
        look_at_blue(&mut h, away);
        let mut frames = far_frames(&mut h, 600, still);
        frames["portal_cameras"] = active_portal_cameras(&mut h).into();
        frames["other_views"] = h
            .world()
            .resource::<crate::portal::elsewhere::OtherViews>()
            .0
            .iter()
            .filter(|view| view.is_some())
            .count()
            .into();
        println!("BENCH_FAR frames {name}: {frames}");
        results.insert(name.into(), frames);
    }
    println!("BENCH_RESULT {}", serde_json::Value::Object(results));
}

/// The cost of the UI in a world with no menu open: the UI nodes (all, those under
/// `Display::None`, which Bevy still visits, and those hidden by `Visibility` only, which it lays
/// out), the nodes whose `Node`, text or colours some system wrote in each frame, and the time of
/// Bevy's UI systems and of the HUD's. `cargo test` skips it; run it in release, with the systems
/// timed:
///
/// ```sh
/// BENCH_SYSTEMS=1 cargo test -p client --release --lib e2e::bench::bench_hud_ui -- --ignored --nocapture
/// ```
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_hud_ui() {
    use std::collections::HashMap;

    use bevy::ecs::schedule::Schedules;
    use bevy::text::{EditableText, TextColor, TextSpan};
    use bevy::ui::{ComputedUiRenderTargetInfo, ContentSize};

    use super::game::enter_world_with;
    use super::harness::{Harness, Options};

    /// The nodes changed in each frame, by kind, counted by `count_changes`.
    #[derive(Resource, Default)]
    struct Changes {
        frames: u32,
        by_kind: HashMap<&'static str, HashMap<Entity, u32>>,
    }

    #[allow(clippy::type_complexity)]
    fn count_changes(
        mut changes: ResMut<Changes>,
        node: Query<Entity, (Changed<Node>, With<Node>)>,
        content: Query<Entity, (Changed<ContentSize>, With<Node>)>,
        text: Query<Entity, Or<(Changed<Text>, Changed<TextSpan>)>>,
        color: Query<Entity, (Changed<TextColor>, With<Node>)>,
        background: Query<Entity, (Changed<BackgroundColor>, With<Node>)>,
        image: Query<Entity, (Changed<ImageNode>, With<Node>)>,
        visibility: Query<Entity, (Changed<Visibility>, With<Node>)>,
        transform: Query<Entity, (Changed<UiTransform>, With<Node>)>,
        editable: Query<Entity, Or<(Changed<EditableText>, Changed<TextFont>)>>,
        target: Query<Entity, (Changed<ComputedUiRenderTargetInfo>, With<Node>)>,
    ) {
        changes.frames += 1;
        let kinds = [
            ("Node", node.iter().collect::<Vec<_>>()),
            ("ContentSize", content.iter().collect()),
            ("Text", text.iter().collect()),
            ("TextColor", color.iter().collect()),
            ("BackgroundColor", background.iter().collect()),
            ("ImageNode", image.iter().collect()),
            ("Visibility", visibility.iter().collect()),
            ("UiTransform", transform.iter().collect()),
            ("EditableText/TextFont", editable.iter().collect()),
            ("RenderTargetInfo", target.iter().collect()),
        ];
        for (kind, entities) in kinds {
            let counts = changes.by_kind.entry(kind).or_default();
            for entity in entities {
                *counts.entry(entity).or_default() += 1;
            }
        }
    }

    let mut h = enter_world_with(
        GameFolder::new().with_world("Ui"),
        "Ui",
        Options {
            width: 1920,
            height: 1080,
            ..Options::default()
        },
    );
    /// Whether a timed system is one of the UI's: Bevy's UI and text, and the UI's extraction.
    fn is_ui(name: &str) -> bool {
        name.starts_with("bevy_ui::")
            || name.starts_with("bevy_text::")
            || name.contains("extract_ui")
    }

    /// Runs `step` and returns its wall time and that of the UI's systems in it, in ms (the
    /// latter 0 unless the systems are timed, `BENCH_SYSTEMS`).
    fn time_step(h: &mut Harness, step: impl FnOnce(&mut Harness)) -> (f64, f64) {
        crate::perf_report::systems::take_seconds();
        let start = Instant::now();
        step(h);
        let wall = start.elapsed().as_secs_f64() * 1e3;
        let ui = crate::perf_report::systems::take_seconds()
            .into_iter()
            .filter(|second| is_ui(&second.name))
            .map(|second| second.total_ms)
            .sum();
        (wall, ui)
    }

    /// Prints the UI nodes and the medians of the wall and UI times of `frames` frames.
    fn print_steady(h: &mut Harness, what: &str, frames: usize) {
        let world = h.world_mut();
        let nodes = world.query_filtered::<(), With<Node>>().iter(world).count();
        let mut times: Vec<(f64, f64)> =
            (0..frames).map(|_| time_step(h, |h| h.frames(1))).collect();
        times.sort_by(|a, b| a.0.total_cmp(&b.0));
        let wall = times[frames / 2].0;
        times.sort_by(|a, b| a.1.total_cmp(&b.1));
        let ui = times[frames / 2].1;
        println!("{what}: {nodes} UI nodes; median frame {wall:.2} ms, UI systems {ui:.3} ms");
    }

    // The render distance arrives and the HUD settles
    h.frames(300);
    shared::perf::set_enabled(true);
    print_steady(&mut h, "HUD before the inventory ever opened", 300);
    // Review pictures of the HUD (`UI_SNAPSHOTS=1`); each panel is closed again before measuring
    h.snapshot("hud");
    for (key, name) in [(KeyCode::KeyE, "inventory"), (KeyCode::F3, "debug")] {
        h.press(key);
        h.frames(10);
        h.snapshot(name);
        h.press(key);
        h.frames(10);
    }

    // The nodes, by root
    let world = h.world_mut();
    let mut nodes = world.query_filtered::<Entity, With<Node>>();
    let nodes: Vec<Entity> = nodes.iter(world).collect();
    let world = h.world();
    let is_node = |e: Entity| world.get::<Node>(e).is_some();
    let parent = |e: Entity| {
        world
            .get::<ChildOf>(e)
            .map(ChildOf::parent)
            .filter(|p| is_node(*p))
    };
    let mut roots: HashMap<Entity, (usize, usize, usize)> = HashMap::new();
    let (mut under_none, mut hidden_laid_out) = (0, 0);
    for &entity in &nodes {
        let mut root = entity;
        let mut none = false;
        let mut at = Some(entity);
        while let Some(e) = at {
            none |= world.get::<Node>(e).unwrap().display == Display::None;
            root = e;
            at = parent(e);
        }
        let hidden = !none
            && world
                .get::<InheritedVisibility>(entity)
                .is_some_and(|v| !v.get());
        under_none += none as usize;
        hidden_laid_out += hidden as usize;
        let counts = roots.entry(root).or_default();
        counts.0 += 1;
        counts.1 += none as usize;
        counts.2 += hidden as usize;
    }
    println!(
        "UI nodes: {} in {} roots; {under_none} under Display::None, {hidden_laid_out} hidden by \
         Visibility only (laid out)",
        nodes.len(),
        roots.len()
    );
    let mut roots: Vec<_> = roots.into_iter().collect();
    roots.sort_by_key(|(_, (all, ..))| std::cmp::Reverse(*all));
    for (root, (all, none, hidden)) in roots.iter().take(30) {
        println!(
            "  root {:<50} {all:>5} nodes, {none:>5} under None, {hidden:>5} hidden laid out",
            label(world, *root)
        );
    }

    // The largest subtrees out of the layout: the topmost nodes with `Display::None`
    let mut parked: Vec<(Entity, usize)> = Vec::new();
    for &entity in &nodes {
        let none = |e: Entity| world.get::<Node>(e).unwrap().display == Display::None;
        let mut above = parent(entity);
        let mut under_none = false;
        while let Some(e) = above {
            under_none |= none(e);
            above = parent(e);
        }
        if none(entity) && !under_none {
            let mut size = 0;
            let mut stack = vec![entity];
            while let Some(e) = stack.pop() {
                size += 1;
                if let Some(children) = world.get::<Children>(e) {
                    stack.extend(children.iter().filter(|c| is_node(*c)));
                }
            }
            parked.push((entity, size));
        }
    }
    parked.sort_by_key(|(_, size)| std::cmp::Reverse(*size));
    println!("The largest subtrees under Display::None:");
    for (entity, size) in parked.iter().take(15) {
        println!(
            "  {size:>5} nodes  {} ({:?})",
            label(world, *entity),
            world.get::<Visibility>(*entity)
        );
    }

    // The nodes written in each frame
    h.world_mut().init_resource::<Changes>();
    h.world_mut()
        .resource_mut::<Schedules>()
        .add_systems(Last, count_changes);
    h.frames(2);
    *h.world_mut().resource_mut::<Changes>() = Changes::default();
    crate::perf_report::systems::take_seconds();
    // The time of each system in each frame, when timed (`BENCH_SYSTEMS`): its median over the
    // frames is little moved by the other work of a busy machine
    let frames = 600;
    let mut samples: HashMap<String, Vec<f64>> = HashMap::new();
    let start = Instant::now();
    for frame in 0..frames {
        h.frames(1);
        for second in crate::perf_report::systems::take_seconds() {
            let times = samples.entry(second.name).or_default();
            times.resize(frame, 0.0);
            times.push(second.total_ms);
        }
    }
    let wall = start.elapsed().as_secs_f64() * 1e3 / frames as f64;
    let changes = std::mem::take(&mut *h.world_mut().resource_mut::<Changes>());
    let world = h.world();
    println!("Changed nodes per frame, over {} frames:", changes.frames);
    let mut kinds: Vec<_> = changes.by_kind.iter().collect();
    kinds.sort_by_key(|(kind, _)| *kind);
    for (kind, counts) in kinds {
        let total: u32 = counts.values().sum();
        println!(
            "  {kind:<16} {:.1} per frame ({} entities)",
            total as f64 / changes.frames as f64,
            counts.len()
        );
        let mut by_label: HashMap<String, u32> = HashMap::new();
        for (entity, count) in counts {
            *by_label.entry(label(world, *entity)).or_default() += count;
        }
        let mut by_label: Vec<_> = by_label.into_iter().collect();
        by_label.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        for (label, count) in by_label.into_iter().take(12) {
            println!(
                "    {:>6.2} per frame  {label}",
                count as f64 / changes.frames as f64
            );
        }
    }

    // The frames of an opening of the inventory, until its catalog is full, then the HUD once it
    // closed again
    let mut opening = vec![time_step(&mut h, |h| h.key_down(KeyCode::KeyE))];
    opening.push(time_step(&mut h, |h| h.key_up(KeyCode::KeyE)));
    opening.extend((0..60).map(|_| time_step(&mut h, |h| h.frames(1))));
    h.snapshot("inventory_full");
    let (worst, (worst_wall, worst_ui)) = opening
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
        .unwrap();
    println!(
        "Opening the inventory: first frame {:.2} ms (UI {:.3}), longest frame {worst_wall:.2} ms \
         (UI {worst_ui:.3}) at frame {worst}, {:.1} ms over {} frames",
        opening[0].0,
        opening[0].1,
        opening.iter().map(|t| t.0).sum::<f64>(),
        opening.len()
    );
    h.press(KeyCode::KeyE);
    h.frames(10);
    print_steady(&mut h, "HUD after a full opening", 300);

    // The time of the systems: the mean and the median of each frame
    println!("Frame: {wall:.2} ms of wall time");
    if samples.is_empty() {
        println!("Systems not timed: set BENCH_SYSTEMS=1");
        return;
    }
    let median = |times: &[f64]| {
        let mut times = times.to_vec();
        times.resize(frames, 0.0);
        times.sort_by(f64::total_cmp);
        times[frames / 2]
    };
    let mean = |times: &[f64]| times.iter().sum::<f64>() / frames as f64;
    let sum_of = |keep: &dyn Fn(&str) -> bool| {
        let mut sum = vec![0.0; frames];
        for (_, times) in samples.iter().filter(|(name, _)| keep(name)) {
            for (frame, time) in times.iter().enumerate() {
                sum[frame] += time;
            }
        }
        sum
    };
    let is_hud = |name: &str| name.starts_with("client::ui::");
    for (what, keep) in [
        (
            "bevy_ui + bevy_text + UI extract",
            &is_ui as &dyn Fn(&str) -> bool,
        ),
        ("client::ui", &is_hud),
    ] {
        let sum = sum_of(keep);
        println!(
            "{what}: mean {:.3}, median {:.3} ms/frame in {} systems",
            mean(&sum),
            median(&sum),
            samples.keys().filter(|name| keep(name)).count()
        );
    }
    let mut systems: Vec<_> = samples.iter().collect();
    systems.sort_by(|a, b| mean(b.1).total_cmp(&mean(a.1)));
    println!("UI systems, mean / median ms per frame:");
    for (name, times) in systems.iter().filter(|(name, _)| is_ui(name)).take(20) {
        println!("  {:.3} / {:.3}  {name}", mean(times), median(times));
    }
    println!("client::ui, the longest, mean / median ms per frame:");
    for (name, times) in systems.iter().filter(|(name, _)| is_hud(name)).take(25) {
        println!("  {:.3} / {:.3}  {name}", mean(times), median(times));
    }
}

/// The main schedule's steps in a world, standing still with the HUD shown and no menu open: the
/// median time of each step (`First`, `PreUpdate`, `Update`...) over the frames, and, with the
/// systems timed (`BENCH_SYSTEMS`), how many systems ran in a frame in each step and which ran
/// the most often (the run conditions are counted under `Elsewhere`, out of every step). A frame runs the steps of `Main` one by one, as Bevy's `Main::run_main`
/// does, then the render world. `cargo test` skips it; run it in release:
///
/// ```sh
/// cargo test -p client --release --lib e2e::bench::bench_schedule_steps -- --ignored --nocapture
/// ```
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_schedule_steps() {
    use std::collections::HashMap;

    use bevy::app::MainScheduleOrder;
    use bevy::ecs::schedule::ScheduleLabel;

    use super::game::enter_world_with;
    use super::harness::Options;
    use crate::perf_report::systems::Place;

    // `BENCH_WORLD`: a copy of that saved world instead of a new one, joined as `BENCH_PLAYER`;
    // `BENCH_RD`: the render distance, with the shadows and the minimap on, as the owner plays; `BENCH_SETTLE`: the frames before
    // the measure (900); `BENCH_FRAMES`: the frames measured (1000)
    let env = |name: &str| std::env::var(name).ok();
    let mut folder = GameFolder::new();
    if let Some(render) = env("BENCH_RD") {
        folder = folder
            .with_file(
                "video.ron",
                &format!("(render_distance: {render}, shadows: true)"),
            )
            .with_file(
                "interface.ron",
                "(hints: Off, minimap: On, fps_counter: Number)",
            );
    }
    let folder = match env("BENCH_WORLD") {
        Some(source) => folder.with_world_copy("Steps", std::path::Path::new(&source)),
        None => folder.with_world("Steps"),
    };
    let mut h = enter_world_with(
        folder,
        "Steps",
        Options {
            width: 1920,
            height: 1080,
            player_name: env("BENCH_PLAYER"),
            ..Options::default()
        },
    );
    // The render distance arrives, is meshed, and the HUD settles
    h.frames(env("BENCH_SETTLE").map_or(900, |frames| frames.parse().unwrap()));
    // `BENCH_FLY`: a flying player flies straight on at sprint, a little upward, while measured
    let flying = env("BENCH_FLY").is_some();
    if flying {
        super::portal_far_shot::look_along(&mut h, Vec3::new(1.0, 0.1, 0.0).normalize());
        h.key_down(KeyCode::ControlLeft);
        h.key_down(KeyCode::KeyW);
        h.frames(60);
    }
    let timed = std::env::var_os("BENCH_SYSTEMS").is_some();
    shared::perf::set_enabled(timed);
    crate::perf_report::systems::take_seconds();

    // `BENCH_SPANS_MODES` (with `BENCH_SYSTEMS`): the systems' spans are timed apart from the log's
    // stack, apart with `Instant` for clock, through the log's stack, or not at all, in turns of ten
    // frames (`systems::BENCH_MODE`, `BENCH_INSTANT`), and the main schedule's steps are told by
    // mode: the cost of each in one run, under the same load
    use crate::perf_report::systems::{
        BENCH_APART, BENCH_INSTANT, BENCH_LOG, BENCH_MODE, BENCH_NONE,
    };
    const APART_INSTANT: u8 = 3;
    let modes = timed && std::env::var_os("BENCH_SPANS_MODES").is_some();
    let frames = if modes {
        4000
    } else {
        env("BENCH_FRAMES").map_or(1000, |frames| frames.parse().unwrap())
    };
    // by mode: the Update step's and all the steps' wall and CPU times (ms)
    let mut by_mode: HashMap<u8, [Vec<f64>; 4]> = HashMap::new();
    // each step's wall time and the main thread's time on the CPU (ms)
    let mut steps: Vec<(String, Vec<f64>, Vec<f64>)> = Vec::new();
    let mut calls: HashMap<(String, Place), (u64, f64)> = HashMap::new();
    for frame in 0..frames {
        let mode = [BENCH_APART, BENCH_LOG, BENCH_NONE, APART_INSTANT][frame / 10 % 4];
        if modes {
            let relaxed = std::sync::atomic::Ordering::Relaxed;
            let apart = if mode == APART_INSTANT {
                BENCH_APART
            } else {
                mode
            };
            BENCH_MODE.store(apart, relaxed);
            BENCH_INSTANT.store(mode == APART_INSTANT, relaxed);
        }
        let (mut update, mut all) = ((0.0, 0.0), (0.0, 0.0));
        let world = h.app.world_mut();
        world.resource_scope(|world, order: Mut<MainScheduleOrder>| {
            for (index, &label) in order.labels.iter().enumerate() {
                let start = Instant::now();
                let cpu = thread_cpu_ms();
                let _ = world.try_run_schedule(label);
                let cpu = thread_cpu_ms() - cpu;
                let ms = start.elapsed().as_secs_f64() * 1e3;
                if steps.len() <= index {
                    steps.push((format!("{label:?}"), Vec::new(), Vec::new()));
                }
                steps[index].1.push(ms);
                steps[index].2.push(cpu);
                if label == Update.intern() {
                    update = (ms, cpu);
                }
                all = (all.0 + ms, all.1 + cpu);
            }
        });
        // the first frame of a turn is left out: the mode changed on its way
        if modes && frame % 10 != 0 {
            let times = by_mode.entry(mode).or_default();
            for (times, value) in times.iter_mut().zip([update.0, update.1, all.0, all.1]) {
                times.push(value);
            }
        }
        let apps = h.app.sub_apps_mut();
        for sub_app in apps.sub_apps.values_mut() {
            sub_app.extract(apps.main.world_mut());
            sub_app.update();
        }
        apps.main.world_mut().clear_trackers();
        for second in crate::perf_report::systems::take_seconds() {
            let entry = calls.entry((second.name, second.place)).or_default();
            entry.0 += u64::from(second.calls);
            entry.1 += second.total_ms;
        }
    }

    if flying {
        h.key_up(KeyCode::KeyW);
        h.key_up(KeyCode::ControlLeft);
    }
    let median = |times: &mut Vec<f64>| {
        times.sort_by(f64::total_cmp);
        times[times.len() / 2]
    };
    let mut total = 0.0;
    for (label, times, cpu) in &mut steps {
        let mean = times.iter().sum::<f64>() / times.len() as f64;
        total += mean;
        println!(
            "step {label:<20} median {:.3} ms, mean {mean:.3} ms, main thread's CPU median {:.3} ms",
            median(times),
            median(cpu)
        );
    }
    println!("steps: mean {total:.3} ms per frame in all");
    if modes {
        BENCH_MODE.store(BENCH_APART, std::sync::atomic::Ordering::Relaxed);
        BENCH_INSTANT.store(false, std::sync::atomic::Ordering::Relaxed);
        for (mode, name) in [
            (BENCH_NONE, "none"),
            (BENCH_LOG, "log"),
            (APART_INSTANT, "apart, Instant"),
            (BENCH_APART, "apart"),
        ] {
            let [update, update_cpu, all, all_cpu] = by_mode.get_mut(&mode).unwrap();
            println!(
                "spans {name:<14}: Update median {:.3} ms, CPU {:.3} ms; all steps median {:.3} ms, CPU {:.3} ms",
                median(update),
                median(update_cpu),
                median(all),
                median(all_cpu)
            );
        }
    }
    if !timed {
        println!("Systems not counted: set BENCH_SYSTEMS=1");
        return;
    }
    let per_frame = |n: u64| n as f64 / frames as f64;
    let mut by_place: HashMap<Place, (u64, usize, f64)> = HashMap::new();
    for ((_, place), (n, ms)) in &calls {
        let entry = by_place.entry(*place).or_default();
        entry.0 += n;
        entry.1 += 1;
        entry.2 += ms;
    }
    let mut places: Vec<_> = by_place.into_iter().collect();
    places.sort_by_key(|(place, _)| *place);
    for (place, (n, names, ms)) in places {
        println!(
            "ran in {place:?}: {:.1} calls per frame, {names} names, {:.3} ms per frame",
            per_frame(n),
            ms / frames as f64
        );
    }
    let mut names: Vec<_> = calls.into_iter().collect();
    names.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
    println!("The names that ran the most, calls per frame:");
    for ((name, place), (n, _)) in names.iter().take(40) {
        println!("  {:>7.2}  {place:?}  {name}", per_frame(*n));
    }
    names.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1));
    for (step, place) in [("Update", Place::Update), ("PostUpdate", Place::Post)] {
        println!("The longest in {step}, ms per frame:");
        for ((name, _), (n, ms)) in names.iter().filter(|((_, at), _)| *at == place).take(40) {
            println!(
                "  {:>7.3}  {:>5.2} calls  {name}",
                ms / frames as f64,
                per_frame(*n)
            );
        }
    }
    let world = h.app.world_mut();
    let entities = world.entities().len();
    let meshes = world.query::<&Mesh3d>().iter(world).count();
    let casters = world
        .query_filtered::<(), (With<Mesh3d>, Without<bevy::light::NotShadowCaster>)>()
        .iter(world)
        .count();
    let transforms = world.query::<&Transform>().iter(world).count();
    let archetypes = world.archetypes().len();
    println!(
        "{entities} entities, {archetypes} archetypes, {meshes} meshes ({casters} cast shadows), \
         {transforms} transforms"
    );
    print_world_changes(&mut h, 100);
}

/// What the game changes in each frame that Bevy's `PostUpdate` reads, counted over `frames`
/// frames: the transforms and visibilities written (which the propagations walk), and the meshes
/// and materials added or modified (each such frame, every specialization check looks up the
/// mesh and material of every entity that draws one).
fn print_world_changes(h: &mut super::harness::Harness, frames: usize) {
    use std::collections::HashMap;

    use bevy::asset::AssetEvent;

    use crate::world::ChunkMaterial;

    #[derive(Resource, Default)]
    struct WorldChanges {
        by_kind: HashMap<&'static str, HashMap<Entity, u32>>,
        /// Frames with a mesh, a standard material, a chunk material added or modified.
        assets: [u32; 3],
        /// The meshes and the standard materials added or modified.
        meshes: HashMap<AssetId<Mesh>, u32>,
        standard: HashMap<AssetId<StandardMaterial>, u32>,
        /// Frames with a change of something Bevy's walks of the UI read.
        ui_frames: u32,
    }

    #[allow(clippy::type_complexity)]
    fn count_world_changes(
        mut changes: ResMut<WorldChanges>,
        transform: Query<Entity, Changed<Transform>>,
        global: Query<Entity, Changed<GlobalTransform>>,
        visibility: Query<Entity, Changed<Visibility>>,
        mesh: Query<Entity, Changed<Mesh3d>>,
        mut meshes: MessageReader<AssetEvent<Mesh>>,
        mut standard: MessageReader<AssetEvent<StandardMaterial>>,
        mut chunk: MessageReader<AssetEvent<ChunkMaterial>>,
    ) {
        fn changed<A: Asset>(event: &AssetEvent<A>) -> bool {
            matches!(
                event,
                AssetEvent::Added { .. } | AssetEvent::Modified { .. }
            )
        }
        for (kind, entities) in [
            ("Transform", transform.iter().collect::<Vec<_>>()),
            ("GlobalTransform", global.iter().collect()),
            ("Visibility", visibility.iter().collect()),
            ("Mesh3d", mesh.iter().collect()),
        ] {
            let counts = changes.by_kind.entry(kind).or_default();
            for entity in entities {
                *counts.entry(entity).or_default() += 1;
            }
        }
        let mut any_mesh = false;
        for event in meshes.read() {
            if let AssetEvent::Added { id } | AssetEvent::Modified { id } = event {
                any_mesh = true;
                *changes.meshes.entry(*id).or_default() += 1;
            }
        }
        changes.assets[0] += any_mesh as u32;
        let mut any_standard = false;
        for event in standard.read() {
            if let AssetEvent::Added { id } | AssetEvent::Modified { id } = event {
                any_standard = true;
                *changes.standard.entry(*id).or_default() += 1;
            }
        }
        changes.assets[1] += any_standard as u32;
        changes.assets[2] += chunk.read().any(changed) as u32;
    }

    // what Bevy's walks of the UI read (`ui_layout_system`, `ui_stack_system`,
    // `measure_text_system`): a change of any of them in a frame makes the UI's layout work
    #[allow(clippy::type_complexity)]
    fn count_ui_changes(
        mut changes: ResMut<WorldChanges>,
        node: Query<Entity, Changed<Node>>,
        added: Query<Entity, Added<Node>>,
        content: Query<Entity, Changed<bevy::ui::ContentSize>>,
        target: Query<Entity, Changed<bevy::ui::ComputedUiRenderTargetInfo>>,
        transform: Query<Entity, Changed<UiTransform>>,
        children: Query<Entity, (Changed<Children>, With<Node>)>,
        parent: Query<Entity, (Changed<ChildOf>, With<Node>)>,
        z: Query<Entity, Or<(Changed<ZIndex>, Changed<GlobalZIndex>)>>,
        text: Query<Entity, Changed<Text>>,
        scroll: Query<Entity, Changed<ScrollPosition>>,
        mut removed: RemovedComponents<Node>,
        parents: Query<&ChildOf>,
    ) {
        let mut any = false;
        // the roots whose trees hold a change, which their layout walks
        let mut roots: Vec<Entity> = node
            .iter()
            .chain(&content)
            .chain(&target)
            .chain(&transform)
            .chain(&children)
            .chain(&parent)
            .map(|e| parents.iter_ancestors(e).last().unwrap_or(e))
            .collect();
        roots.sort();
        roots.dedup();
        let counts = changes.by_kind.entry("ui roots dirtied").or_default();
        for root in roots {
            *counts.entry(root).or_default() += 1;
        }
        for (kind, entities) in [
            ("ui Node", node.iter().collect::<Vec<_>>()),
            ("ui Node added", added.iter().collect()),
            ("ui ContentSize", content.iter().collect()),
            ("ui target info", target.iter().collect()),
            ("ui UiTransform", transform.iter().collect()),
            ("ui Children", children.iter().collect()),
            ("ui ChildOf", parent.iter().collect()),
            ("ui ZIndex", z.iter().collect()),
            ("ui Text", text.iter().collect()),
            ("ui ScrollPosition", scroll.iter().collect()),
            ("ui Node removed", removed.read().collect()),
        ] {
            any |= !entities.is_empty();
            let counts = changes.by_kind.entry(kind).or_default();
            for entity in entities {
                *counts.entry(entity).or_default() += 1;
            }
        }
        changes.ui_frames += any as u32;
    }

    h.world_mut().init_resource::<WorldChanges>();
    h.world_mut()
        .resource_mut::<Schedules>()
        .add_systems(Last, (count_world_changes, count_ui_changes));
    h.frames(2);
    *h.world_mut().resource_mut::<WorldChanges>() = WorldChanges::default();
    h.frames(frames);
    let changes = std::mem::take(&mut *h.world_mut().resource_mut::<WorldChanges>());
    let world = h.world_mut();
    let [meshes, standard, chunk] = changes.assets;
    println!(
        "Frames of {frames} with an asset added or modified: meshes {meshes}, standard materials \
         {standard}, chunk materials {chunk}"
    );
    println!(
        "Frames of {frames} with a change Bevy's layout or stack of the UI reads: {}",
        changes.ui_frames
    );
    // the entities that draw the meshes changed the most often
    let mut drawn: HashMap<AssetId<Mesh>, Entity> = HashMap::new();
    for (entity, mesh) in world.query::<(Entity, &Mesh3d)>().iter(world) {
        drawn.insert(mesh.id(), entity);
    }
    let mut by_label: HashMap<String, u32> = HashMap::new();
    for (id, count) in &changes.meshes {
        let what = drawn
            .get(id)
            .map_or_else(|| "not drawn".to_string(), |e| label(world, *e));
        *by_label.entry(what).or_default() += count;
    }
    let mut by_label: Vec<_> = by_label.into_iter().collect();
    by_label.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    for (what, count) in by_label.into_iter().take(12) {
        println!(
            "    {:>8.2} meshes per frame  {what}",
            count as f64 / frames as f64
        );
    }
    // the entities drawn with the standard materials changed the most often
    let mut drawn: HashMap<AssetId<StandardMaterial>, (Entity, u32)> = HashMap::new();
    for (entity, material) in world
        .query::<(Entity, &MeshMaterial3d<StandardMaterial>)>()
        .iter(world)
    {
        let entry = drawn.entry(material.id()).or_insert((entity, 0));
        entry.1 += 1;
    }
    let mut standard: Vec<_> = changes.standard.iter().collect();
    standard.sort_by_key(|(_, count)| std::cmp::Reverse(**count));
    for (id, count) in standard.into_iter().take(12) {
        let (what, users) = drawn.get(id).map_or_else(
            || ("not drawn".to_string(), 0),
            |(entity, users)| (label(world, *entity), *users),
        );
        println!(
            "    {:>8.2} standard materials per frame  {what} ({users} entities draw it)",
            *count as f64 / frames as f64
        );
    }
    let bodies = world
        .query_filtered::<(), (Without<ChildOf>, With<Transform>, With<Visibility>)>()
        .iter(world)
        .count();
    println!("{bodies} roots with a transform and a visibility (bodies bent over a round world)");
    let mut kinds: Vec<_> = changes.by_kind.iter().collect();
    kinds.sort_by_key(|(kind, _)| *kind);
    for (kind, counts) in kinds {
        let total: u32 = counts.values().sum();
        println!(
            "  {kind:<16} {:.1} changed per frame ({} entities)",
            total as f64 / frames as f64,
            counts.len()
        );
        let mut by_label: HashMap<String, u32> = HashMap::new();
        for (entity, count) in counts {
            *by_label.entry(label(world, *entity)).or_default() += count;
        }
        let mut by_label: Vec<_> = by_label.into_iter().collect();
        by_label.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        for (label, count) in by_label.into_iter().take(12) {
            println!(
                "    {:>8.2} per frame  {label}",
                count as f64 / frames as f64
            );
        }
    }
}

/// The entity's `Name`, else that of its nearest named ancestor, with the first component of ours
/// on the entity or an ancestor.
fn label(world: &World, entity: Entity) -> String {
    let mut name = None;
    let mut ours = None;
    let mut at = Some(entity);
    while let Some(e) = at {
        if name.is_none() {
            name = world.get::<Name>(e).map(|n| n.as_str().to_string());
        }
        if ours.is_none() {
            ours = world.inspect_entity(e).ok().and_then(|mut infos| {
                infos
                    .find(|(_, info)| info.name().to_string().starts_with("client::"))
                    .map(|(_, info)| info.name().shortname().to_string())
            });
        }
        if name.is_some() && ours.is_some() {
            break;
        }
        at = world.get::<ChildOf>(e).map(ChildOf::parent);
    }
    format!(
        "{} / {}",
        name.unwrap_or_else(|| "?".into()),
        ours.unwrap_or_else(|| "?".into())
    )
}

/// The entity's `label`, or, with no name and no component of ours on it or above, its components.
fn describe(world: &World, entity: Entity) -> String {
    let named = label(world, entity);
    if named != "? / ?" {
        return named;
    }
    world.inspect_entity(entity).map_or_else(
        |_| "despawned".to_string(),
        |infos| {
            let names: Vec<String> = infos
                .map(|(_, info)| info.name().shortname().to_string())
                .filter(|name| !name.starts_with("Computed") && !name.contains("Transform"))
                .take(8)
                .collect();
            names.join(", ")
        },
    )
}

/// The time this thread spent on the CPU (ms): that of a serial schedule, which the other
/// processes of a busy machine stretch less than its wall time.
fn thread_cpu_ms() -> f64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `time` is a valid `timespec` for the call to write
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut time) };
    time.tv_sec as f64 * 1e3 + time.tv_nsec as f64 / 1e6
}

/// What a system that has nothing to do costs a serial schedule (`SingleThreadedExecutor`, as
/// `Update` runs on, `app.rs`), with no span: run, skipped by a condition of its own, or skipped
/// by the condition of its set, evaluated once for all. `cargo test` skips it; run it in release:
///
/// ```sh
/// cargo test -p client --release --lib e2e::bench::bench_system_dispatch -- --ignored --nocapture
/// ```
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_system_dispatch() {
    use bevy::ecs::schedule::{Schedule, ScheduleLabel, SingleThreadedExecutor, SystemSet};

    #[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
    struct Bench;
    #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
    struct Gated;
    #[derive(Component)]
    struct Absent;
    #[derive(Resource)]
    struct On(bool);

    fn idle(query: Query<&Absent>) {
        black_box(query.iter().count());
    }
    fn idle_with_commands(query: Query<&Absent>, mut commands: Commands) {
        for _ in &query {
            commands.spawn_empty();
        }
    }
    fn on(on: Res<On>) -> bool {
        on.0
    }

    const SYSTEMS: usize = 500;
    let time = |name: &str, build: &dyn Fn(&mut Schedule), on_value: bool| {
        let mut world = World::new();
        world.insert_resource(On(on_value));
        let mut schedule = Schedule::new(Bench);
        schedule.set_executor(SingleThreadedExecutor::new());
        build(&mut schedule);
        schedule.run(&mut world);
        let rounds = 2000;
        let start = Instant::now();
        for _ in 0..rounds {
            schedule.run(&mut world);
        }
        let ns = start.elapsed().as_secs_f64() * 1e9 / (rounds * SYSTEMS) as f64;
        println!("{name:<48} {ns:>6.1} ns a system");
    };
    time(
        "run, a query",
        &|s| {
            for _ in 0..SYSTEMS {
                s.add_systems(idle);
            }
        },
        true,
    );
    time(
        "run, a query and commands",
        &|s| {
            for _ in 0..SYSTEMS {
                s.add_systems(idle_with_commands);
            }
        },
        true,
    );
    time(
        "run, a condition of its own (true)",
        &|s| {
            for _ in 0..SYSTEMS {
                s.add_systems(idle.run_if(on));
            }
        },
        true,
    );
    time(
        "skipped by a condition of its own",
        &|s| {
            for _ in 0..SYSTEMS {
                s.add_systems(idle.run_if(on));
            }
        },
        false,
    );
    time(
        "run, in a set whose condition is true",
        &|s| {
            s.configure_sets(Gated.run_if(on));
            for _ in 0..SYSTEMS {
                s.add_systems(idle.in_set(Gated));
            }
        },
        true,
    );
    time(
        "skipped by its set's condition",
        &|s| {
            s.configure_sets(Gated.run_if(on));
            for _ in 0..SYSTEMS {
                s.add_systems(idle_with_commands.in_set(Gated));
            }
        },
        false,
    );
}

/// The inventory opened with the item browser docked beside it, held open and closed, over the
/// whole catalog. For each phase, the time of the main thread's frame (from `First` to `Last`,
/// the drawing left out): its median, mean and longest, and the most UI nodes there were.
/// `closed` is the game with the inventory closed, `alone` the inventory with the browser put
/// away as a closed drawer, in a narrower window.
#[test]
#[ignore = "benchmark: run it in release with --ignored"]
fn bench_item_browser() {
    use super::harness::Harness;
    use crate::ui::hud::item_browser::layout::BrowserLayout;

    #[derive(Resource, Default)]
    struct MainFrame {
        start: Option<Instant>,
        ms: f64,
    }

    fn run(h: &mut Harness, frames: usize) -> (Vec<f64>, usize) {
        let (mut times, mut nodes) = (Vec::new(), 0);
        for _ in 0..frames {
            h.frames(1);
            let world = h.world_mut();
            times.push(world.resource::<MainFrame>().ms);
            nodes = nodes.max(world.query::<&Node>().iter(world).count());
        }
        (times, nodes)
    }
    fn say(phase: &str, (mut times, nodes): (Vec<f64>, usize)) {
        times.sort_by(f64::total_cmp);
        println!(
            "BENCH_RESULT {phase:>8}: median {:5.2} ms, mean {:5.2}, longest {:5.2}, {nodes} nodes",
            times[times.len() / 2],
            times.iter().sum::<f64>() / times.len() as f64,
            times[times.len() - 1],
        );
    }
    /// Toggles the inventory: the frame of the press, then `frames` more. Says the first four.
    fn toggle(h: &mut Harness, frames: usize) -> (Vec<f64>, usize) {
        h.key_down(KeyCode::KeyE);
        let pressed = h.world().resource::<MainFrame>().ms;
        let (mut times, nodes) = run(h, frames);
        times.insert(0, pressed);
        println!("BENCH_RESULT    first frames: {:.2?} ms", &times[..4]);
        h.key_up(KeyCode::KeyE);
        (times, nodes)
    }

    let mut h = enter_world(GameFolder::new().with_world("Browser"), "Browser");
    let world = h.world_mut();
    world.init_resource::<MainFrame>();
    let mut schedules = world.resource_mut::<Schedules>();
    schedules.add_systems(First, |mut frame: ResMut<MainFrame>| {
        frame.start = Some(Instant::now());
    });
    schedules.add_systems(Last, |mut frame: ResMut<MainFrame>| {
        frame.ms = frame
            .start
            .map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e3);
    });
    // Alone first: the first opening of the inventory's own panel is not the browser's
    h.resize(700, 1080);
    h.frames(200);
    say("alone", toggle(&mut h, 25));
    assert!(h.world().resource::<BrowserLayout>().compact);
    say("alone", run(&mut h, 60));
    toggle(&mut h, 10);
    h.resize(1920, 1080);
    h.frames(20);
    say("closed", run(&mut h, 100));
    for _ in 0..4 {
        say("opening", toggle(&mut h, 25));
        assert!(!h.world().resource::<BrowserLayout>().compact);
        say("held", run(&mut h, 60));
        say("closing", toggle(&mut h, 10));
        h.frames(20);
    }
}
