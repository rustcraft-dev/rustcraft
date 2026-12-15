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
use super::skills::is_solid;
use super::skills::tests::{play_brain, End};
use super::Brain;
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
    /// Where the body started, and where it ended.
    from: IVec3,
    to: IVec3,
}

impl Summary {
    fn print(&self) {
        println!(
            "ARENA {}: {} in {} ticks ({:.1} days), {} deaths, food {}, health {}, steps {}/{}, from {} {} {} to {} {} {} ({:.0} blocks across), last: {}",
            self.name,
            if self.reached { "reached" } else { "not reached" },
            self.ticks,
            self.ticks as f32 / DAY_DURATION_IN_TICKS as f32,
            self.deaths,
            self.food,
            self.health,
            self.done,
            self.steps,
            self.from.x,
            self.from.y,
            self.from.z,
            self.to.x,
            self.to.y,
            self.to.z,
            (self.to - self.from).with_y(0).as_vec3().length(),
            self.last,
        );
    }
}

/// Where a challenge starts.
#[derive(Clone, Copy)]
enum Start {
    /// At the origin of the world of `SEED`.
    Origin,
    /// On the sandy islet out at sea the bench of /claude starts from (`bench::dry_spot` on the
    /// seed of the bench), no tree within a hundred blocks.
    Islet,
}

/// A world generated around `start`, in survival at `difficulty`, at the tick `time`; a bot
/// played exactly standing on its ground there.
fn arena_at(start: Start, difficulty: Difficulty, time: u64) -> (App, PlayerId) {
    crate::testing::generation_at_full_priority();
    let (seed, (cx, cz)) = match start {
        Start::Origin => (SEED, (0, 0)),
        Start::Islet => {
            let seed = crate::agent::bench::SEED;
            (
                seed,
                crate::agent::bench::dry_spot(&WorldGenerator::new(seed)),
            )
        }
    };
    let generator = Arc::new(WorldGenerator::new(seed));
    let mut chunks = ChunkMap::default();
    let bottom = shared::world::depths::WORLD_BOTTOM.div_euclid(CHUNK_SIZE);
    let top = 160 / CHUNK_SIZE;
    for x in cx - READY_CHUNKS..cx + READY_CHUNKS {
        for z in cz - READY_CHUNKS..cz + READY_CHUNKS {
            for y in bottom..=top {
                let at = IVec3::new(x, y, z);
                chunks.insert_chunk(at, generator.generate_chunk(at));
            }
        }
    }
    let (x0, z0) = (cx * CHUNK_SIZE, cz * CHUNK_SIZE);
    let ground = (bottom * CHUNK_SIZE..(top + 1) * CHUNK_SIZE)
        .rev()
        .find(|y| is_solid(&chunks, IVec3::new(x0, *y, z0)))
        .expect("ground at the start");
    let mut world_map = ServerWorldMap {
        name: "arena".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty,
        ..Default::default()
    };
    let feet = Vec3::new(x0 as f32 + 0.5, ground as f32 + 1.0, z0 as f32 + 0.5);
    world_map.spawn = feet + Vec3::Y * shared::players::PLAYER_HEIGHT / 2.0;
    let id = bots::spawn(&mut world_map, "Claude", feet).expect("a bot");
    world_map.bots.set_style(id, BotStyle::exact());
    let mut app = tick_app(world_map, time);
    app.insert_resource(WorldSeed(seed))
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
    challenge_at(name, Start::Origin, goal, (difficulty, time), most)
}

/// Plays `goal` from `start`, as `challenge`: through the brain of the body, its instincts
/// first (it fights, flees, swims and eats as a body of Claude does).
fn challenge_at(
    name: &'static str,
    start: Start,
    goal: Goal,
    (difficulty, time): (Difficulty, u64),
    most: u64,
) -> (Summary, End) {
    let (mut app, id) = arena_at(start, difficulty, time);
    let from = super::skills::feet_cell(&app.world().resource::<ServerWorldMap>().players[&id]);
    let board = SharedBoard::default();
    let pursue = Pursue::new(goal, board.clone());
    let mut brain = Brain::default();
    brain.push_back(Box::new(pursue));
    let mut deaths = 0;
    let mut was_dead = false;
    let mut tick = time;
    let end = play_brain(&mut app, id, &mut brain, most as u32, |world_map| {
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
    // read before the board is locked: the progress of the goal locks it too
    let last = brain
        .current_progress()
        .or_else(|| brain.last().map(|ended| ended.told.clone()))
        .unwrap_or_default();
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
        from,
        to: super::skills::feet_cell(player),
        last,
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

/// A pickaxe from nothing, from the sandy islet out at sea of the bench of /claude: the body has
/// to cross the sea to the nearest wooded coast, living through its Drowners, and come back to
/// the stone.
#[test]
#[ignore = "arena: run by `just arena`"]
fn arena_a_first_pickaxe_from_an_islet() {
    let pickaxe = shared::world::ItemId::all()
        .filter(|item| item.tool().is_some())
        .filter(|item| {
            BlockId::Stone
                .get_required_tool()
                .is_none_or(|required| super::planner::tool_reaches(*item, required))
        })
        .min_by_key(|item| item.tool().map(|tool| tool.tier.mining_level()))
        .expect("a tool harvests stone");
    let (summary, _) = challenge_at(
        "pickaxe-islet",
        Start::Islet,
        Goal::Have {
            item: pickaxe,
            count: 1,
        },
        (Difficulty::Normal, NOON),
        DAY_DURATION_IN_TICKS,
    );
    assert!(summary.reached, "no pickaxe");
}

/// A field from nothing: a hoe, seeds, a field tilled and planted, its crop waited for and
/// reaped, within two days.
#[test]
#[ignore = "arena: two days, run by `just arena`"]
fn arena_a_field_from_nothing() {
    let crop = super::planner::crops()
        .into_iter()
        .next()
        .expect("the content has a crop");
    let (_, item, _) = crop.ripe.get_drop_table()[0];
    let (summary, _) = challenge(
        "field",
        Goal::Farm { item, count: 8 },
        (Difficulty::Normal, NOON),
        DAY_DURATION_IN_TICKS * 2,
    );
    assert!(summary.reached, "no harvest");
}

/// The request of the bench of /claude: a pickaxe made of stone, the tier over the first, from
/// the islet out at sea.
#[test]
#[ignore = "arena: run by `just arena`"]
fn arena_a_stone_pickaxe_from_an_islet() {
    let tier = |item: &shared::world::ItemId| item.tool().map(|tool| tool.tier.mining_level());
    let pickaxes: Vec<shared::world::ItemId> = shared::world::ItemId::all()
        .filter(|item| {
            item.tool()
                .is_some_and(|tool| tool.kind == shared::world::ToolKind::Pickaxe)
        })
        .collect();
    let first = pickaxes.iter().filter_map(tier).min().expect("a pickaxe");
    let pickaxe = *pickaxes
        .iter()
        .filter(|item| tier(item) > Some(first))
        .min_by_key(|item| tier(item))
        .expect("a pickaxe over the first");
    let (summary, _) = challenge_at(
        "stone-pickaxe-islet",
        Start::Islet,
        Goal::Have {
            item: pickaxe,
            count: 1,
        },
        (Difficulty::Normal, NOON),
        DAY_DURATION_IN_TICKS,
    );
    assert!(summary.reached, "no pickaxe");
}
