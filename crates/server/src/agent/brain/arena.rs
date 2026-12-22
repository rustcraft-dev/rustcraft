//! The arena of the bodies: whole games a body plays by itself, headless, on a world generated
//! from a fixed seed, under the rules of survival (hostile mobs at night, hunger, death and
//! respawn). Each challenge sums itself up in one line, `ARENA <name>: ...` (reached or not, the
//! ticks it took, the deaths, the food and health at the end, the steps done), which
//! `just arena` prints. Long, and ignored by the CI: nothing in them is frozen, they tell how
//! well the brain plays a real world. How to run them: `docs/how-to/run-the-arena.md`.
//!
//! A challenge starts from a saved state ([`Saved`]): the world (a seed, a world built for it,
//! a seed with something built over it, or a region saved by a game), where the body stands and
//! how high, what it holds, its life, the hour. [`run`] plays goals from there to a cap of ticks and tells how it went
//! ([`Outcome`]): reached or not, the ticks, the deaths, the times the body got stuck and where,
//! the steps played. The stages of the route to the Ember Mother are challenges of their own
//! (`stages`), and the whole game from nothing, stage after stage (`finish`). A moment of a real
//! game that went wrong is replayed as a trial (`trials`), written in a `trial.ron`.

mod finish;
mod stages;
mod trials;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use bevy::math::{IVec3, Vec3};
use bevy::prelude::App;
use shared::messages::PlayerId;
use shared::players::game_mode::GameMode;
use shared::world::hostiles::Difficulty;
use shared::world::{BlockId, ChunkMap, ItemId, ItemStack, ToolKind, WorldSeed};
use shared::{CHUNK_SIZE, DAY_DURATION_IN_TICKS};

use super::goal::{lock, GoalState, Pursue, SharedBoard};
use super::planner::Goal;
use super::skills::is_solid;
use super::skills::tests::{play_brain_watched, End};
use super::{BodyEvent, Brain};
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

/// The world of a saved state.
#[derive(Clone)]
enum World {
    /// Generated from a seed around a column (`Spot`); `build`, if any, done over it before the
    /// body arrives, given the cell of its feet.
    Seed {
        spot: Spot,
        build: Option<fn(&mut ChunkMap, IVec3)>,
    },
    /// Built for the challenge, with nothing generated: a loaded region the function fills, and
    /// the cell the feet of the body stand in.
    Built(fn() -> (ChunkMap, IVec3)),
    /// The chunks a game saved (the `chunks/` of a world, its regions or its files) around
    /// `feet`, those it did not save generated from `seed`, as the rest of the world as the body
    /// walks; with no seed, only what was saved.
    Region {
        chunks: PathBuf,
        seed: Option<u32>,
        feet: IVec3,
    },
}

/// Where the body stands in a generated world: a column, and a ceiling to look for its ground
/// under (the lair is under the ground of the surface).
#[derive(Clone, Copy)]
enum Spot {
    /// At the origin of the world of `SEED`.
    Origin,
    /// On the sandy islet out at sea the bench of /claude starts from (`bench::dry_spot` on the
    /// seed of the bench), no tree within a hundred blocks.
    Islet,
    /// Off the middle of the lair of the Ember Mother of the world of `SEED`, by `off` blocks
    /// across, the ground looked for under its roof.
    Lair { off: (i32, i32) },
    /// A column of the world of any seed: where a player stood in a game.
    At { seed: u32, column: (i32, i32) },
}

/// How high the body stands in its column.
#[derive(Clone, Copy)]
enum Height {
    /// On the highest ground of the column (under the ceiling of the spot), under the trees.
    Ground,
    /// On whatever is highest in the column, the top of a tree as well.
    Top,
    /// In a pocket of air dug for it at this height, on rock, shut in from what flows: a body
    /// left underground as by a mine.
    Pocket(i32),
    /// Its feet in the cell at this height, as it stood in a game: nothing dug, nothing looked
    /// for.
    Feet(i32),
}

/// How far under the surface of its column a body must be put for it to come back at the
/// surface when it dies.
const UNDERGROUND: f32 = 4.0;

/// A state a challenge starts from.
#[derive(Clone)]
struct Saved {
    world: World,
    height: Height,
    /// What the body holds: armour is worn, the rest put in its inventory.
    inventory: Vec<(ItemId, u32)>,
    difficulty: Difficulty,
    /// The tick of the world at the start.
    time: u64,
    /// Its health and its food, full for none.
    health: Option<u32>,
    food: Option<u8>,
}

impl Saved {
    /// On the ground of `spot`, holding nothing, at noon, in Normal.
    fn at(spot: Spot) -> Self {
        Self {
            world: World::Seed { spot, build: None },
            height: Height::Ground,
            inventory: Vec::new(),
            difficulty: Difficulty::Normal,
            time: NOON,
            health: None,
            food: None,
        }
    }

    fn height(mut self, height: Height) -> Self {
        self.height = height;
        self
    }

    fn holding(mut self, inventory: Vec<(ItemId, u32)>) -> Self {
        self.inventory = inventory;
        self
    }

    fn when(mut self, (difficulty, time): (Difficulty, u64)) -> Self {
        self.difficulty = difficulty;
        self.time = time;
        self
    }
}

/// The world of `saved`, in survival, at its hour; a bot played exactly standing where it says,
/// holding what it says.
fn arena(saved: &Saved) -> (App, PlayerId) {
    crate::testing::generation_at_full_priority();
    let (mut chunks, feet, generated) = match &saved.world {
        World::Seed { spot, build } => {
            let (seed, chunks, column, ceiling) = generated(*spot);
            let mut chunks = chunks;
            let feet = feet_in(&mut chunks, column, ceiling, saved.height);
            if let Some(build) = build {
                build(&mut chunks, feet);
            }
            (chunks, feet, Some(seed))
        }
        World::Built(build) => {
            let (mut chunks, feet) = build();
            if let Height::Pocket(y) = saved.height {
                dig_pocket(&mut chunks, feet.with_y(y));
            }
            let feet = match saved.height {
                Height::Pocket(y) | Height::Feet(y) => feet.with_y(y),
                Height::Ground | Height::Top => feet,
            };
            (chunks, feet, None)
        }
        World::Region { chunks, seed, feet } => {
            let mut chunks = region(chunks, *seed, *feet);
            let feet = match saved.height {
                Height::Pocket(y) => {
                    dig_pocket(&mut chunks, feet.with_y(y));
                    feet.with_y(y)
                }
                Height::Feet(y) => feet.with_y(y),
                Height::Ground | Height::Top => *feet,
            };
            (chunks, feet, *seed)
        }
    };
    chunks.take_changed_blocks();
    let mut world_map = ServerWorldMap {
        name: "arena".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty: saved.difficulty,
        ..Default::default()
    };
    let feet = feet.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
    // a body put underground (a pocket, the lair) comes back at the surface over it, as a
    // player who never slept there: never in its pocket or in the lair
    let comes_back = match generated {
        Some(seed) => {
            let top = WorldGenerator::new(seed)
                .terrain()
                .column_shape(feet.x.floor() as i32, feet.z.floor() as i32)
                .height as f32
                + 1.0;
            if feet.y + UNDERGROUND < top {
                feet.with_y(top)
            } else {
                feet
            }
        }
        None => feet,
    };
    world_map.spawn = comes_back + Vec3::Y * shared::players::PLAYER_HEIGHT / 2.0;
    let id = bots::spawn(&mut world_map, "Claude", feet).expect("a bot");
    world_map.bots.set_style(id, BotStyle::exact());
    // the legs of a body of Claude, as the game gives them (`agent::body`)
    world_map.bots.give_legs(id);
    let player = world_map.players.get_mut(&id).expect("the bot");
    for (item, count) in &saved.inventory {
        hold(&mut player.inventory, *item, *count);
    }
    if let Some(health) = saved.health {
        player.health = health;
    }
    if let Some(food) = saved.food {
        player.food = food;
    }
    let mut app = tick_app(world_map, saved.time);
    if let Some(seed) = generated {
        app.insert_resource(WorldSeed(seed))
            .insert_resource(LoadedGenerator(Arc::new(WorldGenerator::new(seed))));
    }
    (app, id)
}

/// Puts `count` of `item` in `inventory`: a piece of armour on, if its slot is free.
fn hold(inventory: &mut shared::players::Inventory, item: ItemId, count: u32) {
    let stack = |nb| ItemStack {
        item_id: item,
        item_type: item.get_default_type(),
        nb,
    };
    let mut left = count;
    if let Some(piece) = item.worn_piece() {
        if left > 0 && !inventory.inner.contains_key(&piece.slot()) {
            inventory.inner.insert(piece.slot(), stack(1));
            left -= 1;
        }
    }
    while left > 0 {
        let nb = left.min(item.get_max_stack());
        inventory.add_item_to_inventory(stack(nb));
        left -= nb;
    }
}

/// The chunks generated around the column of `spot` before the body arrives (the others come
/// as it walks, as for a player): the seed, the chunks, the column and the ceiling to look for
/// the ground under.
fn generated(spot: Spot) -> (u32, ChunkMap, (i32, i32), Option<i32>) {
    let (seed, column, ceiling) = match spot {
        Spot::Origin => (SEED, (0, 0), None),
        Spot::Islet => {
            let seed = crate::agent::bench::SEED;
            let (cx, cz) = crate::agent::bench::dry_spot(&WorldGenerator::new(seed));
            (seed, (cx * CHUNK_SIZE, cz * CHUNK_SIZE), None)
        }
        Spot::At { seed, column } => (seed, column, None),
        Spot::Lair { off: (dx, dz) } => {
            let centre = lair_of(SEED);
            (
                SEED,
                (centre.x + dx, centre.z + dz),
                Some(centre.y + shared::world::lair::HEIGHT),
            )
        }
    };
    let generator = WorldGenerator::new(seed);
    let mut chunks = ChunkMap::default();
    let bottom = shared::world::depths::WORLD_BOTTOM.div_euclid(CHUNK_SIZE);
    let top = 160 / CHUNK_SIZE;
    let (cx, cz) = (
        column.0.div_euclid(CHUNK_SIZE),
        column.1.div_euclid(CHUNK_SIZE),
    );
    for x in cx - READY_CHUNKS..cx + READY_CHUNKS {
        for z in cz - READY_CHUNKS..cz + READY_CHUNKS {
            for y in bottom..=top {
                let at = IVec3::new(x, y, z);
                chunks.insert_chunk(at, generator.generate_chunk(at));
            }
        }
    }
    (seed, chunks, column, ceiling)
}

/// The chunks saved in `dir` around `feet`, as many as `generated` makes ready; those not saved
/// generated from `seed`, if any.
fn region(dir: &std::path::Path, seed: Option<u32>, feet: IVec3) -> ChunkMap {
    let generator = seed.map(WorldGenerator::new);
    let mut chunks = ChunkMap::default();
    let bottom = shared::world::depths::WORLD_BOTTOM.div_euclid(CHUNK_SIZE);
    let top = 160 / CHUNK_SIZE;
    let (cx, cz) = (feet.x.div_euclid(CHUNK_SIZE), feet.z.div_euclid(CHUNK_SIZE));
    for x in cx - READY_CHUNKS..cx + READY_CHUNKS {
        for z in cz - READY_CHUNKS..cz + READY_CHUNKS {
            for y in bottom..=top {
                let at = IVec3::new(x, y, z);
                let chunk = crate::world::chunk_files::read_chunk(dir, at).or_else(|| {
                    generator
                        .as_ref()
                        .map(|generator| generator.generate_chunk(at))
                });
                if let Some(chunk) = chunk {
                    chunks.insert_chunk(at, chunk);
                }
            }
        }
    }
    chunks
}

/// The middle block of the ground of the lair of the world of `seed`.
fn lair_of(seed: u32) -> IVec3 {
    WorldGenerator::new(seed)
        .lair()
        .expect("a deep world has a lair")
        .centre
}

/// The cell the feet stand in, in `column`, at `height`, under `ceiling`; a pocket dug there for
/// a body underground.
fn feet_in(
    chunks: &mut ChunkMap,
    (x, z): (i32, i32),
    ceiling: Option<i32>,
    height: Height,
) -> IVec3 {
    match height {
        Height::Ground | Height::Top => {
            let bottom = shared::world::depths::WORLD_BOTTOM;
            let top = ceiling.unwrap_or(160 + CHUNK_SIZE);
            let trees = &shared::content::content().trees;
            let of_a_tree = |cell: IVec3| {
                super::skills::block_at(chunks, cell).is_some_and(|block| {
                    trees
                        .iter()
                        .any(|tree| tree.log == block || tree.leaves == block)
                })
            };
            // the highest solid cell with room over it for the body, the trees passed through
            let open = |cell: IVec3| !is_solid(chunks, cell) || of_a_tree(cell);
            let ground = (bottom..top)
                .rev()
                .find(|y| {
                    let cell = IVec3::new(x, *y, z);
                    match height {
                        Height::Top => {
                            is_solid(chunks, cell)
                                && !is_solid(chunks, cell + IVec3::Y)
                                && !is_solid(chunks, cell + IVec3::Y * 2)
                        }
                        _ => {
                            is_solid(chunks, cell)
                                && !of_a_tree(cell)
                                && open(cell + IVec3::Y)
                                && open(cell + IVec3::Y * 2)
                        }
                    }
                })
                .expect("ground at the start");
            let feet = IVec3::new(x, ground + 1, z);
            // room for the body where a trunk or leaves stood
            let cleared: Vec<IVec3> = [feet, feet + IVec3::Y]
                .into_iter()
                .filter(|cell| matches!(height, Height::Ground) && of_a_tree(*cell))
                .collect();
            for cell in cleared {
                chunks.remove_block(cell);
            }
            feet
        }
        Height::Pocket(y) => {
            let feet = IVec3::new(x, y, z);
            dig_pocket(chunks, feet);
            feet
        }
        Height::Feet(y) => IVec3::new(x, y, z),
    }
}

/// Digs a pocket of air three blocks across and two high around `feet`, on rock, and turns what
/// flows around it (water, lava) to rock.
fn dig_pocket(chunks: &mut ChunkMap, feet: IVec3) {
    let around = |dy: std::ops::RangeInclusive<i32>| {
        (-2..=2).flat_map(move |dx| {
            let dy = dy.clone();
            (-2..=2).flat_map(move |dz| dy.clone().map(move |y| IVec3::new(dx, y, dz)))
        })
    };
    for off in around(-1..=2) {
        let cell = feet + off;
        let flows = chunks
            .get_block(cell)
            .is_some_and(|block| block.id.is_watery() || block.id == BlockId::Lava);
        if flows {
            chunks.fill_box(cell, cell, BlockId::Stone);
        }
    }
    for dx in -1..=1 {
        for dz in -1..=1 {
            let floor = feet + IVec3::new(dx, -1, dz);
            if !is_solid(chunks, floor) {
                chunks.fill_box(floor, floor, BlockId::Stone);
            }
            for dy in 0..=1 {
                chunks.remove_block(feet + IVec3::new(dx, dy, dz));
            }
        }
    }
}

/// What `player` holds, stack by stack: the items and their counts, the most first.
fn holding(player: &shared::players::Player) -> String {
    let mut held = std::collections::BTreeMap::<String, u32>::new();
    for stack in player.inventory.inner.values() {
        *held.entry(stack.item_id.name()).or_default() += stack.nb;
    }
    let mut held: Vec<_> = held.into_iter().collect();
    held.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    held.iter()
        .map(|(item, nb)| format!("{item} {nb}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// How a challenge went.
#[derive(Debug, Clone, Default)]
struct Outcome {
    name: String,
    /// Whether every goal was reached.
    reached: bool,
    /// The goals reached, of those given.
    goals_reached: usize,
    goals: usize,
    ticks: u64,
    /// The time it took on the machine: never asserted, it tells what the CI can afford.
    seconds: f32,
    deaths: u32,
    /// The times the body got stuck, and where its feet stood then, with what it did.
    stuck: Vec<(IVec3, String)>,
    /// The steps the goals played, in order, and those that failed and why.
    done: Vec<String>,
    failed: Vec<String>,
    /// The events of the body that would have woken Claude: what it answers (an end, a
    /// failure, a choice), the dangers left out.
    wakes: u32,
    replans: u32,
    food: u8,
    health: u32,
    /// What the body did last: the step under way, or how the last one ended.
    last: String,
    /// Where the body started, and where it ended.
    from: IVec3,
    to: IVec3,
    /// What the body stood in at the end: on the ground or not, the blocks under its feet, at
    /// its feet and its head.
    standing: String,
}

impl Outcome {
    fn print(&self) {
        let stuck_at = self
            .stuck
            .last()
            .map(|(at, what)| format!(", last stuck at {} {} {} ({what})", at.x, at.y, at.z))
            .unwrap_or_default();
        println!(
            "ARENA {}: {} ({}/{} goals) in {} ticks ({:.1} days, {:.0} s here), {} deaths, {} stuck{}, {} wakes, {} replans, food {}, health {}, steps done {}, from {} {} {} to {} {} {} ({:.0} blocks across), last: {}",
            self.name,
            if self.reached { "reached" } else { "not reached" },
            self.goals_reached,
            self.goals,
            self.ticks,
            self.ticks as f32 / DAY_DURATION_IN_TICKS as f32,
            self.seconds,
            self.deaths,
            self.stuck.len(),
            stuck_at,
            self.wakes,
            self.replans,
            self.food,
            self.health,
            self.done.len(),
            self.from.x,
            self.from.y,
            self.from.z,
            self.to.x,
            self.to.y,
            self.to.z,
            (self.to - self.from).with_y(0).as_vec3().length(),
            self.last,
        );
        if !self.done.is_empty() {
            println!("ARENA {}: steps: {}", self.name, self.done.join(" | "));
        }
        for failed in self.failed.iter().rev().take(5).rev() {
            println!("ARENA {}: failed: {failed}", self.name);
        }
        if !self.reached {
            println!("ARENA {}: at the end: {}", self.name, self.standing);
        }
    }
}

/// How many times the arena, as Claude, gives a goal stuck again before it stops it.
const MOST_ANSWERS: u32 = 2;

/// Plays `goals` one after the other on the body of `app`, each for at most `most` ticks,
/// through its brain as a body of Claude plays it (its instincts first: it fights, flees, swims
/// and eats by itself), and tells how it went. It stops at the first goal not reached.
fn play_goals(
    name: &str,
    app: &mut App,
    id: PlayerId,
    goals: &[Goal],
    most: u64,
    outcome: &mut Outcome,
) {
    let started = Instant::now();
    let time = app.world().resource::<crate::init::ServerTime>().0;
    let mut tick = time;
    let mut was_dead = false;
    outcome.goals += goals.len();
    for goal in goals {
        let board = SharedBoard::default();
        let mut brain = Brain::default();
        brain.push_back(Box::new(Pursue::new(*goal, board.clone())));
        let goal_started = tick;
        let mut stuck = Vec::new();
        let mut events = Vec::new();
        let mut answers = 0;
        let end = play_brain_watched(app, id, &mut brain, most as u32, |world_map, brain| {
            // the goal sees the night come, as the bridge tells it, and hands its events over
            let mut asked = None;
            {
                let mut board = lock(&board);
                board.day_tick = Some(world_map.day_tick(tick));
                for event in board.take_events() {
                    if let BodyEvent::NeedsChoice { question } = &event {
                        asked = Some(question.clone());
                    }
                    brain.emit(event);
                }
            }
            // a goal stuck asks Claude: it gives the goal again, as the question offers, and
            // stops it after that
            if let Some(question) = asked {
                eprintln!("{name}: asked: {question}");
                brain.stop(&question);
                if answers < MOST_ANSWERS {
                    answers += 1;
                    lock(&board).state = GoalState::Working;
                    brain.push_back(Box::new(Pursue::new(*goal, board.clone())));
                }
            }
            let feet = world_map
                .players
                .get(&id)
                .map(super::skills::feet_cell)
                .unwrap_or_default();
            for event in brain.take_events() {
                if let BodyEvent::Stuck { what } = &event {
                    stuck.push((feet, what.clone()));
                }
                events.push(event);
            }
            tick += 1;
            if (tick - goal_started).is_multiple_of(500) {
                let board = lock(&board);
                let tables = world_map.players.get(&id).map_or(0, |player| {
                    super::skills::count(player, ItemId::CraftingTable)
                });
                eprintln!(
                    "{name}: {goal}: tick {}, at {feet}, {tables} tables, done {}, step {:?}, detour {:?}, failed {:?}",
                    tick - goal_started,
                    board.done.len(),
                    board.current,
                    board.detour,
                    board.failed
                );
            }
            let player = world_map.players.get(&id);
            let dead = player.is_some_and(|player| player.is_dead());
            if dead && !was_dead {
                outcome.deaths += 1;
                eprintln!(
                    "{name}: died at tick {}, at {feet}: {:?}",
                    tick - goal_started,
                    player.and_then(|player| player.death_cause)
                );
            }
            was_dead = dead;
        });
        // read before the board is locked: the progress of the goal locks it too
        outcome.last = brain
            .current_progress()
            .or_else(|| brain.last().map(|ended| ended.told.clone()))
            .unwrap_or_default();
        events.extend(lock(&board).take_events());
        events.extend(brain.take_events());
        let board = lock(&board);
        // what the body holds at the end of each goal, so that a failure further on reads
        if let Some(player) = app.world().resource::<ServerWorldMap>().players.get(&id) {
            eprintln!(
                "{name}: {goal}: ended {}, holding {}",
                match &end {
                    End::Done => "done",
                    End::Failed(_) => "failed",
                    End::TimedOut => "timed out",
                },
                holding(player)
            );
        }
        outcome.done.extend(board.done.iter().cloned());
        outcome.replans += board.replans;
        outcome.stuck.extend(stuck);
        for event in &events {
            if event.answers() {
                outcome.wakes += 1;
            }
            if let BodyEvent::Failed { what, why, .. } = event {
                outcome.failed.push(format!("{goal}: {what}: {why}"));
            }
        }
        match end {
            End::Done => outcome.goals_reached += 1,
            End::Failed(why) => {
                outcome.failed.push(format!("{goal}: {why}"));
                break;
            }
            End::TimedOut => {
                outcome.failed.push(format!(
                    "{goal}: not reached in {most} ticks, at step {:?}",
                    board.current
                ));
                break;
            }
        }
    }
    let world_map = app.world().resource::<ServerWorldMap>();
    let player = &world_map.players[&id];
    outcome.ticks += tick - time;
    outcome.seconds += started.elapsed().as_secs_f32();
    outcome.food = player.food;
    outcome.health = player.health;
    outcome.to = super::skills::feet_cell(player);
    outcome.standing = standing(&world_map.chunks, player);
    outcome.reached = outcome.goals_reached == outcome.goals;
}

/// Plays `skill` (that of a stage past its goals: the lair, the boss) for at most `most` ticks,
/// counted in `outcome` as one goal more; prints how it went.
fn play_skill(
    name: &str,
    app: &mut App,
    id: PlayerId,
    skill: Box<dyn super::skill::Skill>,
    most: u64,
    outcome: &mut Outcome,
) {
    let started = Instant::now();
    let mut tick = 0u64;
    let mut was_dead = false;
    let label = skill.name();
    outcome.goals += 1;
    let mut brain = Brain::default();
    brain.push_back(skill);
    let mut events = Vec::new();
    let end = play_brain_watched(app, id, &mut brain, most as u32, |world_map, brain| {
        let player = world_map.players.get(&id);
        events.extend(brain.take_events());
        tick += 1;
        if tick.is_multiple_of(200) || (tick < 1500 && tick.is_multiple_of(40)) {
            let her = world_map
                .mobs
                .values()
                .find(|mob| mob.kind == shared::world::MobKind::EmberMother)
                .map(|mob| {
                    format!(
                        "her health {}/{} at {:.0}",
                        mob.max_health().saturating_sub(mob.damage),
                        mob.max_health(),
                        mob.position
                    )
                })
                .unwrap_or_default();
            let eyes = player.map(|player| player.position).unwrap_or_default();
            let cinderlings: Vec<String> = world_map
                .mobs
                .values()
                .filter(|mob| mob.kind == shared::world::MobKind::Cinderling)
                .map(|mob| format!("{:.0}", mob.position.distance(eyes)))
                .collect();
            eprintln!(
                "{name}: {label}: tick {tick}, shield {:?}, cinderlings at {cinderlings:?}, at {}, health {}, food {}, hit by {:?}, fire resistance {}s, {her}, step {:?}",
                player.map(|player| (player.shield_ms, player.shield_disabled_ms, player.parries, player.hotbar_slot, super::skills::weapon(player).is_some(), player.inventory.inner.get(&shared::players::inventory::OFFHAND_SLOT).map(|stack| stack.item_id))),
                player.map(super::skills::feet_cell).unwrap_or_default(),
                player.map_or(0, |player| player.health),
                player.map_or(0, |player| player.food),
                player.and_then(|player| player.last_mob_hit),
                player
                    .and_then(|player| player
                        .effects
                        .get(shared::players::effects::EffectKind::FireResistance))
                    .map_or(0, |effect| effect.seconds_left()),
                brain.current_progress()
            );
        }
        let dead = player.is_some_and(|player| player.is_dead());
        if dead && !was_dead {
            outcome.deaths += 1;
            eprintln!(
                "{name}: died at tick {tick}: {:?}",
                player.and_then(|player| player.death_cause)
            );
        }
        was_dead = dead;
    });
    outcome.last = brain
        .current_progress()
        .or_else(|| brain.last().map(|ended| ended.told.clone()))
        .unwrap_or_default();
    events.extend(brain.take_events());
    outcome.wakes += events.iter().filter(|event| event.answers()).count() as u32;
    match end {
        End::Done => outcome.goals_reached += 1,
        End::Failed(why) => outcome.failed.push(format!("{label}: {why}")),
        End::TimedOut => outcome.failed.push(format!(
            "{label}: not done in {most} ticks, at {}",
            outcome.last
        )),
    }
    let world_map = app.world().resource::<ServerWorldMap>();
    let player = &world_map.players[&id];
    outcome.ticks += tick;
    outcome.seconds += started.elapsed().as_secs_f32();
    outcome.food = player.food;
    outcome.health = player.health;
    outcome.to = super::skills::feet_cell(player);
    outcome.standing = standing(&world_map.chunks, player);
    outcome.reached = outcome.goals_reached == outcome.goals;
    outcome.print();
}

/// What `player` stands in: on the ground or not, the blocks under its feet, at them and at its
/// head.
fn standing(chunks: &ChunkMap, player: &shared::players::Player) -> String {
    let feet = super::skills::feet_cell(player);
    let name = |cell: IVec3| {
        super::skills::block_at(chunks, cell)
            .and_then(|block| block.name())
            .unwrap_or("air")
            .to_string()
    };
    format!(
        "{}, position {:.2} {:.2} {:.2}, under {}, feet {}, head {}, around the feet {}",
        if player.on_ground {
            "on the ground"
        } else {
            "not on the ground"
        },
        player.position.x,
        player.position.y,
        player.position.z,
        name(feet - IVec3::Y),
        name(feet),
        name(feet + IVec3::Y),
        [IVec3::X, -IVec3::X, IVec3::Z, -IVec3::Z]
            .map(|side| name(feet + side))
            .join("/"),
    )
}

/// Plays `goals` from `saved`, each for at most `most` ticks, prints how it went, and gives it
/// with the world at the end.
fn run(name: &str, saved: &Saved, goals: &[Goal], most: u64) -> (Outcome, App, PlayerId) {
    let (mut app, id) = arena(saved);
    let from = super::skills::feet_cell(&app.world().resource::<ServerWorldMap>().players[&id]);
    let mut outcome = Outcome {
        name: name.to_string(),
        from,
        ..Default::default()
    };
    play_goals(name, &mut app, id, goals, most, &mut outcome);
    outcome.print();
    (outcome, app, id)
}

/// Plays `goal` from an empty inventory at the origin for at most `most` ticks from `time`.
fn challenge(name: &'static str, goal: Goal, when: (Difficulty, u64), most: u64) -> Outcome {
    challenge_at(name, Spot::Origin, goal, when, most)
}

/// Plays `goal` from an empty inventory on the ground of `spot`, as `challenge`.
fn challenge_at(
    name: &'static str,
    spot: Spot,
    goal: Goal,
    when: (Difficulty, u64),
    most: u64,
) -> Outcome {
    run(name, &Saved::at(spot).when(when), &[goal], most).0
}

/// The tool of `kind` of the lowest tier that harvests `block`, from the data.
fn tool_for(kind: ToolKind, block: BlockId) -> ItemId {
    let required = block.get_required_tool();
    ItemId::all()
        .filter(|item| item.tool().is_some_and(|tool| tool.kind == kind))
        .filter(|item| {
            required.is_none_or(|required| super::planner::tool_reaches(*item, required))
        })
        .min_by_key(|item| item.tool().map(|tool| tool.tier.mining_level()))
        .expect("a tool harvests the block")
}

/// The tool of `kind` of the tier of `like`.
fn same_tier(kind: ToolKind, like: ItemId) -> Option<ItemId> {
    let tier = like.tool()?.tier;
    ItemId::all().find(|item| {
        item.tool()
            .is_some_and(|tool| tool.kind == kind && tool.tier == tier)
    })
}

/// The food that feeds the most with no effect, from the data.
fn best_food() -> ItemId {
    ItemId::all()
        .filter(|item| item.food_effect().is_none())
        .filter_map(|item| item.food_value().map(|(food, _)| (item, food)))
        .max_by_key(|(_, food)| *food)
        .map(|(item, _)| item)
        .expect("the content has food")
}

/// What the body of the route holds from the tools of the tier of `pickaxe` on: the pickaxe, a
/// sword and an axe of its tier, a table, a furnace, fuel, torches and food for the way.
fn kit(pickaxe: ItemId) -> Vec<(ItemId, u32)> {
    let mut kit = vec![(pickaxe, 1)];
    kit.extend(
        [ToolKind::Sword, ToolKind::Axe, ToolKind::Shovel]
            .into_iter()
            .filter_map(|kind| same_tier(kind, pickaxe))
            .map(|tool| (tool, 1)),
    );
    kit.extend([
        (ItemId::CraftingTable, 1),
        (ItemId::Furnace, 1),
        (ItemId::Coal, 16),
        (ItemId::Torch, 16),
        (best_food(), 16),
    ]);
    kit
}

/// Rock from y -24 to 0 over x, z in -24..24, the air above loaded; the feet at the origin.
fn quarry() -> (ChunkMap, IVec3) {
    let mut chunks =
        ChunkMap::with_loaded_region(IVec3::new(-32, -32, -32), IVec3::new(31, 31, 31));
    chunks.fill_box(
        IVec3::new(-24, -24, -24),
        IVec3::new(24, 0, 24),
        BlockId::Stone,
    );
    (chunks, IVec3::new(0, 1, 0))
}

/// The bug caught: a harness that loses what a saved state says (the body put back on the
/// ground, its inventory empty), so that a stage measures the stage before it. In rock with no
/// tree, the body left in its pocket with its pickaxe mines the stone it is asked for; without
/// them it could not.
#[test]
fn a_saved_state_is_played_from_where_it_stands_and_what_it_holds() {
    let pickaxe = tool_for(ToolKind::Pickaxe, BlockId::Stone);
    let depth = -8;
    let saved = Saved {
        world: World::Built(quarry),
        height: Height::Pocket(depth),
        inventory: vec![(pickaxe, 1)],
        difficulty: Difficulty::Peaceful,
        time: NOON,
        health: None,
        food: None,
    };
    let stone = BlockId::Stone.get_drop_table()[0].1;
    let (outcome, ..) = run(
        "saved-state",
        &saved,
        &[Goal::Have {
            item: stone,
            count: 4,
        }],
        DAY_DURATION_IN_TICKS / 4,
    );
    assert_eq!(outcome.from.y, depth, "not started in its pocket");
    assert!(
        outcome.reached,
        "the stone is not mined: {:?}",
        outcome.failed
    );
    assert_eq!(outcome.deaths, 0);
}

/// The bug caught (seen on the stages of bronze, of the iron gear and of the depths, which all
/// started there before the arena put the body on the ground): a staircase begun on the top of
/// a tree that never digs, its body standing still on the leaves, and that never says it is
/// stuck.
#[test]
#[ignore = "defect: a staircase begun on leaves never digs, and no Stuck event tells it"]
fn arena_a_staircase_begun_on_a_tree_top_gets_down() {
    let pickaxe = tool_for(ToolKind::Pickaxe, BlockId::IronOre);
    let saved = Saved::at(Spot::Origin)
        .height(Height::Top)
        .holding(kit(pickaxe));
    let (outcome, ..) = run(
        "tree-top",
        &saved,
        &[Goal::ReachY(shared::world::depths::CAVE_HEIGHT - 1)],
        DAY_DURATION_IN_TICKS / 4,
    );
    assert!(
        outcome.reached || !outcome.stuck.is_empty(),
        "stood still on the leaves and never said so"
    );
    assert!(outcome.reached, "not down under the leaves");
}

/// From an empty inventory to a diamond, in a generated world with its nights and its mobs.
#[test]
#[ignore = "arena: a whole game, run by `just arena`"]
fn arena_a_diamond_from_nothing() {
    let diamond = BlockId::DiamondOre.get_drop_table()[0].1;
    let summary = challenge(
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
    let summary = challenge(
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
    let summary = challenge(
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
    let summary = challenge_at(
        "pickaxe-islet",
        Spot::Islet,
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
    let summary = challenge(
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
    let summary = challenge_at(
        "stone-pickaxe-islet",
        Spot::Islet,
        Goal::Have {
            item: pickaxe,
            count: 1,
        },
        (Difficulty::Normal, NOON),
        DAY_DURATION_IN_TICKS,
    );
    assert!(summary.reached, "no pickaxe");
}

/// The bug caught: a helper of the tests that counts a world tick twice (its own and the
/// server's), so that the time runs at double speed and every rule that comes each so many ticks
/// (the health that comes back to a fed body) may never come.
#[test]
fn a_tick_played_by_the_brain_is_one_tick_of_the_world() {
    let (mut app, id) = super::skills::tests::world(|_| {});
    let time = |app: &App| app.world().resource::<crate::init::ServerTime>().0;
    let before = time(&app);
    let mut brain = Brain::default();
    brain.push_back(Box::new(Pursue::new(
        Goal::ReachY(i32::MIN),
        SharedBoard::default(),
    )));
    let ticks = 10;
    play_brain_watched(&mut app, id, &mut brain, ticks, |_, _| {});
    assert_eq!(time(&app) - before, u64::from(ticks));
}
