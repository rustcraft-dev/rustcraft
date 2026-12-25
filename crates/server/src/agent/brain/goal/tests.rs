//! The tests of the goals: a body given a goal from nothing plays its whole plan, asks when a
//! step keeps failing, and its goal is told stopped once another order replaced it.

use bevy::math::{IVec3, Vec3};
use bevy::prelude::App;
use shared::messages::PlayerId;
use shared::players::game_mode::GameMode;
use shared::world::hostiles::Difficulty;
use shared::world::{BlockId, ChunkMap, ItemId, MobKind};

use super::{lock, GoalState, Goals, Pursue, SharedBoard, WakeMe};
use crate::agent::body::{Bodies, Body};
use crate::agent::brain::events::BodyEvent;
use crate::agent::brain::planner::Goal;
use crate::agent::brain::skill::Skill;
use crate::agent::brain::skills::count;
use crate::agent::brain::skills::tests::{
    a_tree, give, map, play, play_brain, stone_pickaxe, End, NOON,
};
use crate::agent::brain::Brain;
use crate::bots::{self, BotStyle};
use crate::testing::tick_app;
use crate::world::data::ServerWorldMap;

/// Rock from y `-24` up to `surface` over x, z in -40..40 (wider than a body walks to look for
/// a block), the air above loaded, in survival with no hostile; `build` done to it; a bot
/// standing on the rock at the origin, where it comes back if it dies.
fn surface_world(surface: i32, build: impl FnOnce(&mut ChunkMap)) -> (App, PlayerId) {
    let mut chunks =
        ChunkMap::with_loaded_region(IVec3::new(-48, -32, -48), IVec3::new(47, surface + 24, 47));
    chunks.fill_box(
        IVec3::new(-40, -24, -40),
        IVec3::new(40, surface, 40),
        BlockId::Stone,
    );
    build(&mut chunks);
    chunks.take_changed_blocks();
    let feet = Vec3::new(0.5, surface as f32 + 1.0, 0.5);
    let mut world_map = ServerWorldMap {
        name: "goals".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty: Difficulty::Peaceful,
        // the spawn is where the centre of a player stands
        spawn: feet + Vec3::Y * shared::players::PLAYER_HEIGHT / 2.0,
        ..Default::default()
    };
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

/// The bug caught: a body that died goes on with the plan it had, whose steps count on what it
/// lost. Back with nothing, it plans what a body with nothing does.
#[test]
fn a_body_back_from_the_dead_plans_from_what_it_holds_then() {
    let (mut app, id) = surface_world(0, |chunks| plant(chunks, IVec3::new(4, 1, 2)));
    let mut brain = Brain::default();
    let planned = |app: &mut App, brain: &mut Brain| {
        let board = board();
        let goal = Goal::Have {
            item: stone_pickaxe(),
            count: 1,
        };
        brain.replace(Box::new(Pursue::new(goal, board.clone())));
        play_brain(app, id, brain, 2, |_| {});
        let steps = lock(&board).steps.clone();
        (board, steps)
    };
    let (_, from_nothing) = planned(&mut app, &mut brain);
    give(&mut app, id, ItemId::Cobblestone, 8);
    give(&mut app, id, a_tree().2, 16);
    let (board, with_materials) = planned(&mut app, &mut brain);
    assert_ne!(with_materials, from_nothing);

    let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
    world_map.players.get_mut(&id).unwrap().health = 0;
    while map(&app).players[&id].is_dead() {
        play_brain(&mut app, id, &mut brain, 1, |_| {});
        // what it dropped is not there to be picked up
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        world_map.dropped_items = Default::default();
    }
    play_brain(&mut app, id, &mut brain, 2, |_| {});
    assert_eq!(lock(&board).steps, from_nothing);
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
    assert_eq!(
        goals.board_copy(Body::Claude).unwrap().state,
        GoalState::Working
    );
    drop(goal);
    goals.tick(&mut bodies, NOON);
    assert_eq!(
        goals.board_copy(Body::Claude).unwrap().state,
        GoalState::Stopped
    );
}

/// The bug caught: a body that never got a diamond, stalled on the way (no descent to an ore it
/// saw no more, the leaves of a grove taken for a roof of rock, a table it could not lay). The
/// whole game of the goal of a diamond, from an empty inventory in survival: wood, a table,
/// tools, stone, a furnace, iron smelted, down a staircase to the diamonds.
#[test]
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
    let end = play(&mut app, id, &mut goal, 20 * 60 * 40, |world_map| {
        tick += 1;
        if tick.is_multiple_of(250) {
            let feet = crate::agent::brain::skills::feet_cell(&world_map.players[&id]);
            let player = &world_map.players[&id];
            eprintln!(
                "tick {tick}: feet {feet}, health {}, food {}, step {:?}",
                player.health,
                player.food,
                lock(&watched).current
            );
        }
        if tick.is_multiple_of(1000) {
            let board = lock(&watched);
            eprintln!(
                "tick {tick} ({:.0} s): done {}, step {:?}, detour {:?}, failed {:?}",
                started.elapsed().as_secs_f32(),
                board.done.len(),
                board.current,
                board.detour,
                board.failed
            );
        }
    });
    // the progress first: it locks the board itself
    let progress = goal.progress();
    let done = lock(&board).done.clone();
    assert_eq!(end, End::Done, "{progress}: done {done:?}");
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
        // its ores lie at the heights of a shallow world: the planner reads them from there
        chunks.set_underground(shared::world::depths::Underground::Shallow);
        // a grove: the plan of a diamond burns and crafts a lot of wood
        for x in (-18..=18).step_by(6) {
            for z in (-18..=18).step_by(6) {
                if x != 0 || z != 0 {
                    plant(chunks, IVec3::new(x, surface + 1, z));
                }
            }
        }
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

/// The bug caught: a body at the bottom of the staircase it dug, under the open sky, taken for
/// one on the surface, whose plan then looks for trees down there. The bottom of a shaft is not
/// the ground of the surface; the ground beside it is.
#[test]
fn the_bottom_of_a_shaft_open_to_the_sky_is_not_the_surface() {
    let mut chunks = ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(31));
    chunks.fill_box(IVec3::new(-8, -8, -8), IVec3::new(8, 0, 8), BlockId::Stone);
    // a shaft of one cell, from the surface down to y -6
    for y in -6..=0 {
        chunks.remove_block(IVec3::new(0, y, 0));
    }
    assert!(super::on_open_ground(&chunks, IVec3::new(4, 1, 4)));
    assert!(!super::on_open_ground(&chunks, IVec3::new(0, -6, 0)));
}

/// The bug caught: a body in a grove taken for one underground, the leaves over its head for a
/// roof of rock, whose plan then looked for iron where it stood, on the surface, and never dug
/// down to it. Leaves are no roof; rock is.
#[test]
fn the_leaves_of_a_tree_over_a_body_are_no_roof() {
    let mut chunks = ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(31));
    chunks.fill_box(IVec3::new(-8, -8, -8), IVec3::new(8, 0, 8), BlockId::Stone);
    plant(&mut chunks, IVec3::new(0, 1, 0));
    // under the leaves, beside the trunk
    assert!(!super::under_a_roof(&chunks, IVec3::new(1, 1, 1)));
    // under a slab of rock
    chunks.fill_box(IVec3::new(4, 4, 4), IVec3::new(6, 4, 6), BlockId::Stone);
    assert!(super::under_a_roof(&chunks, IVec3::new(5, 1, 5)));
}

/// The bug caught: a black box that says a body made torches without saying why, so a body
/// taken for one underground under the open sky cannot be told from one rightly deep in the
/// rock. A body deep in a chamber of rock with no torch raises the need of torches, and the line
/// it notes holds what made it underground and the torches it held.
#[test]
fn a_need_raised_notes_the_values_that_raised_it() {
    use crate::agent::brain::memory::WorldMemory;
    use crate::agent::brain::skill::SkillCtx;

    // a chamber of rock, its floor 12 blocks under the surface
    let (mut app, id) = surface_world(0, |chunks| {
        for x in -3..=3 {
            for z in -3..=3 {
                for y in -12..=-10 {
                    chunks.remove_block(IVec3::new(x, y, z));
                }
            }
        }
    });
    {
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        let player = world_map.players.get_mut(&id).expect("the body");
        player.position = Vec3::new(0.5, -12.0 + shared::players::PLAYER_HEIGHT / 2.0, 0.5);
    }
    give(&mut app, id, stone_pickaxe(), 1);
    // what torches are made of, for the need to have a way to be met
    give(&mut app, id, shared::world::ItemId::Coal, 4);
    give(&mut app, id, shared::world::ItemId::Stick, 4);
    let mut goal = Pursue::new(
        Goal::Have {
            item: stone_pickaxe(),
            count: 2,
        },
        board(),
    );
    // the surface it last saw under the sky, before it went down
    goal.surface_y = Some(0);
    let memory = WorldMemory::default();
    let noted = std::cell::RefCell::new(Vec::new());
    for now in 0..4 {
        let ctx = SkillCtx {
            world_map: map(&app),
            id,
            memory: &memory,
            now,
            horizon: None,
            notes: Some(&noted),
        };
        goal.tick(&ctx);
    }
    let noted = noted.into_inner();
    let raised = noted
        .iter()
        .find(|(_, ev, fields)| *ev == "need_raised" && fields["need"] == "torches")
        .unwrap_or_else(|| panic!("no need of torches raised: {noted:?}"));
    let fields = &raised.2;
    assert_eq!(fields["underground"], true, "{fields}");
    assert!(fields["by"].is_string(), "{fields}");
    assert!(
        fields["feet_y"].as_i64() < fields["surface_y"].as_i64(),
        "{fields}"
    );
    assert_eq!(fields["torches"], 0, "{fields}");
    assert!(fields["thresholds"]["few_torches"].is_number(), "{fields}");
}
