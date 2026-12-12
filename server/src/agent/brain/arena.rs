//! The arena of the bodies: whole games a body plays by itself, headless, on a world generated
//! from a fixed seed, under the rules of survival (hostile mobs at night, hunger, death and
//! respawn). Each challenge sums itself up in one line, `ARENA <name>: ...` (reached or not, the
//! ticks it took, the deaths, the food and health at the end, the steps done), which
//! `just arena` prints. Long, and ignored by the CI: nothing in them is frozen, they tell how
//! well the brain plays a real world. How to run them: `docs/how-to/run-the-arena.md`.

use std::sync::Arc;

use bevy::math::{IVec3, Vec3};
use bevy::prelude::App;
use shared::messages::PlayerId;
use shared::players::game_mode::GameMode;
use shared::world::hostiles::Difficulty;
use shared::world::{BlockId, ChunkMap, WorldSeed};
use shared::{CHUNK_SIZE, DAY_DURATION_IN_TICKS};

use super::goal::{lock, Pursue, SharedBoard};
use super::planner::Goal;
use super::skill::Skill;
use super::skills::is_solid;
use super::skills::tests::{play, End};
use crate::bots::{self, BotStyle};
use crate::testing::tick_app;
use crate::world::data::ServerWorldMap;
use crate::world::generation::WorldGenerator;
use crate::world::simulation::LoadedGenerator;

/// The seed of the world of the arena.
const SEED: u32 = 20_261_212;
/// The chunks generated before the body arrives, around the origin: the others come as it
/// walks, as for a player.
const READY_CHUNKS: i32 = 3;
/// The sunset: the night is the first half of the cycle of a day.
const DUSK: u64 = 0;
/// Noon.
const NOON: u64 = DAY_DURATION_IN_TICKS * 3 / 4;

/// How a challenge went.
struct Summary {
    name: &'static str,
    reached: bool,
    ticks: u64,
    deaths: u32,
    food: u8,
    health: u32,
    done: usize,
    steps: usize,
    last: String,
}

impl Summary {
    fn print(&self) {
        println!(
            "ARENA {}: {} in {} ticks ({:.1} days), {} deaths, food {}, health {}, steps {}/{}, last: {}",
            self.name,
            if self.reached { "reached" } else { "not reached" },
            self.ticks,
            self.ticks as f32 / DAY_DURATION_IN_TICKS as f32,
            self.deaths,
            self.food,
            self.health,
            self.done,
            self.steps,
            self.last,
        );
    }
}

/// A world generated from `SEED` around the origin, in survival at `difficulty`, at the tick
/// `time`; a bot played exactly standing on its ground at the origin.
fn arena(difficulty: Difficulty, time: u64) -> (App, PlayerId) {
    crate::testing::generation_at_full_priority();
    let generator = Arc::new(WorldGenerator::new(SEED));
    let mut chunks = ChunkMap::default();
    let bottom = shared::world::depths::WORLD_BOTTOM.div_euclid(CHUNK_SIZE);
    let top = 160 / CHUNK_SIZE;
    for x in -READY_CHUNKS..READY_CHUNKS {
        for z in -READY_CHUNKS..READY_CHUNKS {
            for y in bottom..=top {
                let at = IVec3::new(x, y, z);
                chunks.insert_chunk(at, generator.generate_chunk(at));
            }
        }
    }
    let ground = (bottom * CHUNK_SIZE..(top + 1) * CHUNK_SIZE)
        .rev()
        .find(|y| is_solid(&chunks, IVec3::new(0, *y, 0)))
        .expect("ground at the origin");
    let mut world_map = ServerWorldMap {
        name: "arena".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty,
        ..Default::default()
    };
    let feet = Vec3::new(0.5, ground as f32 + 1.0, 0.5);
    world_map.spawn = feet + Vec3::Y * shared::players::PLAYER_HEIGHT / 2.0;
    let id = bots::spawn(&mut world_map, "Claude", feet).expect("a bot");
    world_map.bots.set_style(id, BotStyle::exact());
    let mut app = tick_app(world_map, time);
    app.insert_resource(WorldSeed(SEED))
        .insert_resource(LoadedGenerator(generator));
    (app, id)
}

/// Plays `goal` from an empty inventory for at most `most` ticks from `time`, and sums it up.
fn challenge(
    name: &'static str,
    goal: Goal,
    (difficulty, time): (Difficulty, u64),
    most: u64,
) -> (Summary, End) {
    let (mut app, id) = arena(difficulty, time);
    let board = SharedBoard::default();
    let mut pursue = Pursue::new(goal, board.clone());
    let mut deaths = 0;
    let mut was_dead = false;
    let mut tick = time;
    let end = play(&mut app, id, &mut pursue, most as u32, |world_map| {
        // the goal sees the night come, as the bridge tells it
        lock(&board).day_tick = Some(world_map.day_tick(tick));
        tick += 1;
        if (tick - time).is_multiple_of(2000) {
            let board = lock(&board);
            eprintln!(
                "{name}: tick {}, done {}, step {:?}, detour {:?}",
                tick - time,
                board.done.len(),
                board.current,
                board.detour
            );
        }
        let dead = world_map
            .players
            .get(&id)
            .is_some_and(|player| player.is_dead());
        if dead && !was_dead {
            deaths += 1;
        }
        was_dead = dead;
    });
    let world_map = app.world().resource::<ServerWorldMap>();
    let player = &world_map.players[&id];
    let board = lock(&board);
    let summary = Summary {
        name,
        reached: end == End::Done,
        ticks: tick - time,
        deaths,
        food: player.food,
        health: player.health,
        done: board.done.len(),
        steps: board.done.len() + board.steps.len(),
        last: pursue.progress(),
    };
    summary.print();
    (summary, end)
}

/// From an empty inventory to a diamond, in a generated world with its nights and its mobs.
#[test]
#[ignore = "arena: a whole game, run by `just arena`"]
fn arena_a_diamond_from_nothing() {
    let diamond = BlockId::DiamondOre.get_drop_table()[0].1;
    let (summary, _) = challenge(
        "diamond",
        Goal::Have {
            item: diamond,
            count: 1,
        },
        (Difficulty::Normal, NOON),
        DAY_DURATION_IN_TICKS * 4,
    );
    assert!(summary.reached, "no diamond");
}

/// Three nights from an empty inventory, the body busy with a long goal: it eats, fights or
/// shelters, and does not die.
#[test]
#[ignore = "arena: three days and nights, run by `just arena`"]
fn arena_three_nights() {
    let diamond = BlockId::DiamondOre.get_drop_table()[0].1;
    let (summary, _) = challenge(
        "three-nights",
        Goal::Have {
            item: diamond,
            count: 64,
        },
        (Difficulty::Normal, DUSK),
        DAY_DURATION_IN_TICKS * 3,
    );
    assert_eq!(summary.deaths, 0, "the body died");
}

/// A pickaxe from nothing, the shortest game: a quick look at the arena.
#[test]
#[ignore = "arena: run by `just arena`"]
fn arena_a_first_pickaxe() {
    let pickaxe = shared::world::ItemId::all()
        .filter(|item| item.tool().is_some())
        .filter(|item| {
            BlockId::Stone
                .get_required_tool()
                .is_none_or(|required| super::planner::tool_reaches(*item, required))
        })
        .min_by_key(|item| item.tool().map(|tool| tool.tier.mining_level()))
        .expect("a tool harvests stone");
    let (summary, _) = challenge(
        "first-pickaxe",
        Goal::Have {
            item: pickaxe,
            count: 1,
        },
        (Difficulty::Normal, NOON),
        DAY_DURATION_IN_TICKS,
    );
    assert!(summary.reached, "no pickaxe");
}
