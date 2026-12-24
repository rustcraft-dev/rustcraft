//! A server given the same seed for its dice (`shared::dice`), the same world and the same inputs
//! plays the same game, tick for tick: what the journal of a server and its rerun stand on
//! (`docs/rfcs/reruns.md`). A new source of chance or of order in the simulation (the machine's
//! dice, the hasher of a `std` map gone through, a clock) makes these fail, and says at which
//! tick and in which part of the world.

use std::sync::Arc;

use bevy::math::{IVec3, Quat, Vec3};
use bevy::prelude::{App, Transform};
use rand::{rngs::StdRng, Rng, SeedableRng};
use server::journal::Fingerprint;
use server::mods::Mods;
use server::testing::{load_chunks, on_one_thread, push_inputs, tick_app_with_mods};
use server::{ServerWorldMap, WorldGenerator};
use shared::messages::{NetworkAction, PlayerFrameInput};
use shared::players::Player;
use shared::world::{hostiles::Difficulty, ItemId, ItemStack, MobKind, ServerMob};
use shared::{dice, fixed_step_ms, CHUNK_SIZE, TICKS_PER_SECOND, WORLD_TICK_RATIO};

const SEED: u32 = 147;
/// The chunks laid before the first tick around the spawn: further than the players walk.
const REACH: i32 = 6;
/// Long enough for the players to meet mobs, dig, and fight, and for the hostiles to come.
const SECONDS: u64 = 60;

/// The inputs of a player who walks, runs, jumps, turns as a hand does and digs, for `ticks`
/// real-time ticks.
pub(crate) fn wander(player: u64, ticks: u64) -> Vec<PlayerFrameInput> {
    let mut rng = StdRng::seed_from_u64(900 + player);
    let (mut yaw, mut pitch, mut spin) = (player as f32, -0.4f32, 0.0f32);
    let mut held = Vec::new();
    (1..=ticks)
        .map(|n| {
            let digs = (n / 400) % 2 == 1;
            if digs && n % 400 == 1 {
                (held, spin, pitch) = (vec![NetworkAction::LeftClick], 0.0, -1.2);
            } else if !digs && n % 40 == 1 {
                held = [
                    (NetworkAction::MoveForward, 0.8),
                    (NetworkAction::Sprint, 0.4),
                    (NetworkAction::JumpOrFlyUp, 0.3),
                    (NetworkAction::LeftClick, 0.5),
                ]
                .into_iter()
                .filter_map(|(key, often)| rng.gen_bool(often).then_some(key))
                .collect();
                spin = rng.gen_range(-0.04..0.04);
            }
            if !digs {
                yaw += spin;
                pitch = (pitch + rng.gen_range(-0.01..0.01)).clamp(-1.3, 0.2);
            }
            PlayerFrameInput {
                seq: n as u32,
                time_ms: n * 1000 / 60,
                delta_ms: fixed_step_ms(n),
                inputs: held.iter().cloned().collect(),
                camera: Transform::from_rotation(
                    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch),
                ),
                interpolation_ms: 33,
                ..Default::default()
            }
        })
        .collect()
}

/// A night in the wild for two players with pickaxes, among animals and a few hostiles.
fn night() -> App {
    let generator = Arc::new(WorldGenerator::new(SEED));
    let spawn = generator.spawn_position();
    let mut map = ServerWorldMap {
        spawn,
        difficulty: Difficulty::Normal,
        ..Default::default()
    };
    for id in 1..=2u64 {
        let at = spawn + Vec3::X * id as f32;
        let mut player = Player::new(id, format!("p{id}"), at, Transform::default());
        let pickaxe = ItemStack {
            item_id: ItemId::IronPickaxe,
            item_type: ItemId::IronPickaxe.get_default_type(),
            nb: 1,
        };
        player.inventory.inner.insert(0, pickaxe);
        map.players.insert(id, player);
    }
    let kinds = [MobKind::Sheep, MobKind::Gnawer, MobKind::Stumpling];
    for (i, kind) in kinds.into_iter().cycle().take(9).enumerate() {
        let at = spawn + Vec3::new(3.0 + i as f32 * 2.0, 1.0, 3.0);
        map.mobs.insert(i as u128 + 1, ServerMob::new(kind, at));
    }
    let mods = Mods::start(None, Default::default());
    // 6000: midnight
    let mut app = tick_app_with_mods(map, 6000, mods, generator);
    on_one_thread(&mut app);
    let chunk = (spawn / CHUNK_SIZE as f32).floor().as_ivec3();
    load_chunks(
        &mut app,
        IVec3::new(chunk.x - REACH, 0, chunk.z - REACH),
        IVec3::new(chunk.x + REACH, 8, chunk.z + REACH),
    );
    app
}

/// The world at each world tick of a night played with `inputs`, and the draws made by then.
fn play(inputs: &[Vec<PlayerFrameInput>]) -> Vec<(Fingerprint, u64)> {
    dice::seed(Some(5));
    let mut app = night();
    let step = WORLD_TICK_RATIO as usize;
    let mut told = Vec::new();
    for at in (0..inputs[0].len()).step_by(step) {
        for (i, inputs) in inputs.iter().enumerate() {
            let inputs = inputs[at..at + step].iter().cloned();
            push_inputs(&mut app, i as u64 + 1, inputs);
        }
        app.update();
        let world = app.world().resource::<ServerWorldMap>();
        told.push((Fingerprint::of(world), dice::drawn()));
    }
    told
}

#[test]
fn a_night_played_twice_with_the_same_inputs_is_the_same_night() {
    let ticks = SECONDS * TICKS_PER_SECOND * WORLD_TICK_RATIO;
    let inputs = [wander(1, ticks), wander(2, ticks)];
    let (first, again) = (play(&inputs), play(&inputs));
    let (start, end) = (first[0].0, first[first.len() - 1].0);
    assert_eq!(
        end.parted_from(&start),
        ["players", "mobs", "items", "blocks"],
        "the night has everything happen in it"
    );
    for (tick, (first, again)) in first.iter().zip(&again).enumerate() {
        let parted = first.0.parted_from(&again.0);
        assert!(
            parted.is_empty() && first.1 == again.1,
            "the {parted:?} part at the world tick {tick}, after {} draws and {}",
            first.1,
            again.1
        );
    }
}
