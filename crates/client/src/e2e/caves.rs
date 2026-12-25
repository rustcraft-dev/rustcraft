//! Pictures of a closed cave dug deep under the ground, which neither the sky nor a block lights,
//! at noon and at midnight, at each end of the brightness and in its middle: dark, but its walls
//! can be made out, as bright by night as by day (#195). Saved with `UI_SNAPSHOTS=1`, as
//! `cave_*`.

use web_time::{Duration, Instant};

use bevy::prelude::*;
use shared::players::game_mode::GameMode;
use shared::world::{BlockData, BlockDirection, BlockId};

use super::disasters::refresh_the_fog;
use super::game::enter_world;
use super::harness::{scaled, Harness};
use super::seed::GameFolder;
use super::shaders::{hour, looking, surface};
use crate::world::time::ClientTime;
use crate::world::{BlockChanged, ClientWorldMap, GraphicsSettings, WorldRenderRequestUpdateEvent};

/// Sets `blocks` in the world the client holds, `None` for air, and meshes their chunks again.
pub(super) fn place(h: &mut Harness, blocks: Vec<(IVec3, Option<BlockData>)>) {
    let world = h.world_mut();
    let mut chunks = Vec::new();
    for (position, block) in blocks {
        let mut map = world.resource_mut::<ClientWorldMap>();
        let before = map.blocks.get_block(position).copied();
        match block {
            Some(block) => map.blocks.set_block(position, block),
            None => {
                map.blocks.remove_block(position);
            }
        }
        world.write_message(BlockChanged {
            position,
            before,
            after: block,
            by_local_player: false,
        });
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let near = position + IVec3::new(dx, dy, dz);
                    chunks.push(near.div_euclid(IVec3::splat(shared::CHUNK_SIZE)));
                }
            }
        }
    }
    chunks.sort_by_key(|chunk| chunk.to_array());
    chunks.dedup();
    for chunk in chunks {
        world.write_message(WorldRenderRequestUpdateEvent::ChunkToReload(chunk));
    }
    h.frames(30);
}

/// A world of the seed 42 entered, its camera placed by hand, once its chunks came in, without
/// the UI and the body of the player in the pictures.
pub(super) fn settled_world() -> (Harness, Entity) {
    // in creative: it does not die while the pictures are taken
    let folder = GameFolder::new()
        .with_world("Caves")
        .with_player("Caves", "Tester", |player| {
            player.position = Vec3::new(0.5, 110., 0.5);
            player.game_mode = GameMode::Creative;
        });
    let mut h = enter_world(folder, "Caves");
    let camera = h.take_the_camera();
    // Drawn once the chunks held did not change for two seconds
    let mut last = (usize::MAX, Instant::now());
    // and the ground under the player came in
    let grounded = |h: &Harness| surface(h.world().resource::<ClientWorldMap>(), 0, 0).is_some();
    let start = Instant::now();
    while last.1.elapsed().as_secs_f64() < 2. || !grounded(&h) {
        assert!(
            start.elapsed() < scaled(Duration::from_secs(120)),
            "the ground never came in"
        );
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
    h.hide_the_ui_and_the_players();
    (h, camera)
}

/// Points `camera` from `from` at `to` at the hour `tick`, with the sky of that hour.
pub(super) fn shoot(h: &mut Harness, camera: Entity, from: Vec3, to: Vec3, tick: u64) {
    let world = h.world_mut();
    world.resource_mut::<ClientTime>().0 = tick;
    *world.get_mut::<Transform>(camera).unwrap() =
        Transform::from_translation(from).with_rotation(looking(from, to));
    refresh_the_fog(h, camera);
    // Long enough for effects that accumulate over frames to settle
    h.frames(10);
}

#[test]
#[ignore = "pictures for a human: UI_SNAPSHOTS=1 cargo test -p client e2e::caves -- --ignored"]
fn snapshot_a_dark_cave() {
    let (mut h, camera) = settled_world();
    // A room 9 blocks wide, 4 high and 13 long, 24 blocks under the ground, walled with two
    // blocks of stone, a few other blocks on its floor and its walls
    let ground = surface(h.world().resource::<ClientWorldMap>(), 0, 0)
        .expect("the ground")
        .0;
    let floor = ground - 24;
    let block = |id| Some(BlockData::new(id, BlockDirection::Front));
    let mut blocks = Vec::new();
    for x in -6i32..=6 {
        for z in -6i32..=10 {
            for y in floor - 2..=floor + 5 {
                let inside = (-4..=4).contains(&x) && (-4..=8).contains(&z) && y >= floor;
                let inside = inside && y < floor + 4;
                let id = match (x, y - floor, z) {
                    _ if inside => None,
                    (_, -1, z) if z.rem_euclid(3) == 0 => block(BlockId::Gravel),
                    (_, -1, _) if x.rem_euclid(4) == 1 => block(BlockId::Dirt),
                    (-5 | 5, _, z) if (z + y).rem_euclid(5) == 0 => block(BlockId::CoalOre),
                    (-5 | 5, _, z) if (z - y).rem_euclid(7) == 0 => block(BlockId::IronOre),
                    _ => block(BlockId::Stone),
                };
                blocks.push((IVec3::new(x, y, z), id));
            }
        }
    }
    place(&mut h, blocks);
    let eye = Vec3::new(0.5, floor as f32 + 1.6, -3.5);
    let ahead = Vec3::new(1.5, floor as f32 + 0.5, 8.0);
    for (brightness, level) in [(0.0, "moody"), (0.5, "default"), (1.0, "bright")] {
        h.world_mut()
            .resource_mut::<GraphicsSettings>()
            .set_brightness(brightness);
        for (tick, hour_name) in [(hour(0.75), "noon"), (hour(0.25), "midnight")] {
            shoot(&mut h, camera, eye, ahead, tick);
            h.snapshot(&format!("cave_{level}_{hour_name}"));
        }
    }
}
