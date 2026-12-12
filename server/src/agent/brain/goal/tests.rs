//! The tests of the goals: a body given a goal from nothing plays its whole plan, asks when a
//! step keeps failing, and its goal is told stopped once another order replaced it.

use bevy::math::{IVec3, Vec3};
use bevy::prelude::App;
use shared::messages::PlayerId;
use shared::players::game_mode::GameMode;
use shared::world::hostiles::Difficulty;
use shared::world::{BlockId, ChunkMap, MobKind};

use super::{lock, GoalState, Goals, Pursue, SharedBoard, WakeMe};
use crate::agent::body::{Bodies, Body};
use crate::agent::brain::events::BodyEvent;
use crate::agent::brain::planner::Goal;
use crate::agent::brain::skill::Skill;
use crate::agent::brain::skills::count;
use crate::agent::brain::skills::tests::{a_tree, map, play, stone_pickaxe, End, NOON};
use crate::bots::{self, BotStyle};
use crate::testing::tick_app;
use crate::world::data::ServerWorldMap;

/// Rock from y `-24` up to `surface` over x, z in -24..24, the air above loaded, in survival
/// with no hostile; `build` done to it; a bot standing on the rock at the origin.
fn surface_world(surface: i32, build: impl FnOnce(&mut ChunkMap)) -> (App, PlayerId) {
    let mut chunks =
        ChunkMap::with_loaded_region(IVec3::new(-32, -32, -32), IVec3::new(31, surface + 24, 31));
    chunks.fill_box(
        IVec3::new(-24, -24, -24),
        IVec3::new(24, surface, 24),
        BlockId::Stone,
    );
    build(&mut chunks);
    chunks.take_changed_blocks();
    let mut world_map = ServerWorldMap {
        name: "goals".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty: Difficulty::Peaceful,
        ..Default::default()
    };
    let feet = Vec3::new(0.5, surface as f32 + 1.0, 0.5);
    let id = bots::spawn(&mut world_map, "Claude", feet).expect("a bot");
    world_map.bots.set_style(id, BotStyle::exact());
    (tick_app(world_map, NOON), id)
}

/// Lays a tree of the content with its trunk foot at `foot`.
fn plant(chunks: &mut ChunkMap, foot: IVec3) {
    let (log, leaves, _) = a_tree();
    chunks.fill_box(foot, foot + IVec3::Y * 4, log);
    chunks.fill_box(
        foot + IVec3::new(-2, 3, -2),
        foot + IVec3::new(2, 5, 2),
        leaves,
    );
}

fn board() -> SharedBoard {
    SharedBoard::default()
}

/// The bug caught: a goal that stops after its first step, or plays its steps out of order (a
/// craft before its ingredients, a pickaxe before the table). From an empty inventory beside
/// trees, a body given the goal of the first pickaxe that harvests stone ends holding it.
#[test]
fn a_goal_from_nothing_ends_holding_its_item() {
    let (mut app, id) = surface_world(0, |chunks| {
        plant(chunks, IVec3::new(4, 1, 2));
        plant(chunks, IVec3::new(-3, 1, 5));
    });
    let pickaxe = stone_pickaxe();
    let board = board();
    let mut goal = Pursue::new(
        Goal::Have {
            item: pickaxe,
            count: 1,
        },
        board.clone(),
    );
    let end = play(&mut app, id, &mut goal, 20 * 600, |_| {});
    assert_eq!(end, End::Done, "{}", goal.progress());
    assert!(count(&map(&app).players[&id], pickaxe) >= 1);
    let board = lock(&board);
    assert_eq!(board.state, GoalState::Reached);
    assert!(
        board.done.len() > 1,
        "several steps were played: {:?}",
        board.done
    );
}

/// The bug caught: a goal that fails a step forever, or gives up without a word. A goal whose
/// step cannot be played (no such mob in sight) plans again, then, failing again, waits and asks
/// Claude to choose.
#[test]
fn a_step_failing_again_and_again_asks_for_a_choice() {
    let (mut app, id) = surface_world(0, |_| {});
    // a mob that does not hunt players: killing it asks for no weapon first
    let mob = MobKind::ALL
        .iter()
        .copied()
        .find(|mob| mob.hunt().is_none())
        .expect("a mob that hunts nobody");
    let board = board();
    lock(&board).wake_me = WakeMe::Replan;
    let mut goal = Pursue::new(Goal::Kill(mob), board.clone());
    let end = play(&mut app, id, &mut goal, 200, |_| {});
    assert_eq!(end, End::TimedOut, "the body waits for the choice");
    let board = lock(&board);
    assert!(
        matches!(board.state, GoalState::Choice(_)),
        "{:?}",
        board.state
    );
    assert!(board
        .events
        .iter()
        .any(|event| matches!(event, BodyEvent::NeedsChoice { .. })));
}

/// The bug caught: a goal replaced by another order still shown under way on the quest card.
/// Once the skill of a goal is dropped, the bridge tells its goal stopped.
#[test]
fn a_goal_another_order_replaced_is_told_stopped() {
    let mut goals = Goals::default();
    goals.boards.insert(Body::Claude, board());
    let shared = goals.boards[&Body::Claude].clone();
    let goal = Pursue::new(Goal::ReachY(4), shared);
    let mut bodies = Bodies::default();
    goals.tick(&mut bodies, NOON);
    assert_eq!(goals.board_copy(Body::Claude).unwrap().state, GoalState::Working);
    drop(goal);
    goals.tick(&mut bodies, NOON);
    assert_eq!(goals.board_copy(Body::Claude).unwrap().state, GoalState::Stopped);
}

/// The whole game of the goal of a diamond, from an empty inventory in survival: wood, a table,
/// tools, stone, a furnace, iron smelted, down a staircase to the diamonds. Long: it plays tens
/// of thousands of ticks.
#[test]
#[ignore = "long: a whole game from nothing to a diamond (cargo test -- --ignored)"]
fn a_body_from_nothing_mines_a_diamond() {
    let (mut app, id) = surface_diamond_world();
    let board = board();
    let diamond = diamond_item();
    let mut goal = Pursue::new(
        Goal::Have {
            item: diamond,
            count: 1,
        },
        board.clone(),
    );
    // where it is, now and then: a long game that stalls says where
    let started = std::time::Instant::now();
    let mut tick = 0u32;
    let watched = board.clone();
    let end = play(&mut app, id, &mut goal, 20 * 60 * 40, |_| {
        tick += 1;
        if tick.is_multiple_of(1000) {
            let board = lock(&watched);
            eprintln!(
                "tick {tick} ({:.0} s): done {}, step {:?}, detour {:?}",
                started.elapsed().as_secs_f32(),
                board.done.len(),
                board.current,
                board.detour
            );
        }
    });
    let board = lock(&board);
    assert_eq!(end, End::Done, "{}: done {:?}", goal.progress(), board.done);
    assert!(count(&map(&app).players[&id], diamond) >= 1);
}

/// What diamond ore drops.
pub(crate) fn diamond_item() -> shared::world::ItemId {
    BlockId::DiamondOre.get_drop_table()[0].1
}

/// A small world for the goal of a diamond: rock up to the height of the ores' scattering,
/// trees on it, iron ore and diamond ore sprinkled in the layers where they are found.
pub(crate) fn surface_diamond_world() -> (App, PlayerId) {
    let ores = shared::world::ores::ORES;
    let highest = |block: BlockId| {
        ores.iter()
            .filter(|ore| ore.block == block)
            .map(|ore| (ore.lowest, ore.highest))
            .next()
            .expect("the ore is scattered")
    };
    let (iron_low, iron_high) = highest(BlockId::IronOre);
    let (diamond_low, diamond_high) = highest(BlockId::DiamondOre);
    let surface = iron_high.min(40);
    surface_world(surface, |chunks| {
        plant(chunks, IVec3::new(4, surface + 1, 2));
        plant(chunks, IVec3::new(-4, surface + 1, -3));
        plant(chunks, IVec3::new(2, surface + 1, -6));
        // a grid of ore, every 3 blocks, in a layer of each
        for (block, low, high) in [
            (BlockId::IronOre, iron_low.max(surface - 20), surface - 2),
            (BlockId::DiamondOre, diamond_low, diamond_high),
        ] {
            for y in (low..=high).step_by(2) {
                for x in (-21..=21).step_by(3) {
                    for z in (-21..=21).step_by(3) {
                        let cell = IVec3::new(x + (y % 3), y, z);
                        if cell.x.abs() > 1 || cell.z.abs() > 1 {
                            chunks.fill_box(cell, cell, block);
                        }
                    }
                }
            }
        }
    })
}
