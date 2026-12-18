//! The trials of the legs of the bodies of Claude (`crate::bots::legs`): each a thing a body
//! could not do before, in a small world built for it, with a ceiling in ticks. The houses are
//! those the villages lay (`village::stamp`), the village one the generator lays.

use bevy::math::{IVec2, IVec3, Vec2, Vec3};
use bevy::prelude::App;
use shared::messages::PlayerId;
use shared::players::game_mode::GameMode;
use shared::world::hostiles::Difficulty;
use shared::world::{BlockId, ChunkMap, ItemId, VillageStyle};
use shared::CHUNK_SIZE;

use super::tests::{a_pickaxe_from_logs, a_tree, give, map, play, stone_pickaxe, End, NOON};
use super::{block_at, count, feet_cell};
use crate::agent::brain::goal::{Pursue, SharedBoard};
use crate::agent::brain::memory::{MemoryKind, WorldMemory};
use crate::agent::brain::planner::{Goal, PlanStep};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::{self, BotOrders, BotStyle};
use crate::init::ServerTime;
use crate::testing::tick_app;
use crate::world::data::ServerWorldMap;
use crate::world::generation::village::{self, PieceKind};

/// Ticks in a second.
const SECOND: u32 = shared::TICKS_PER_SECOND as u32;

/// A world of `chunks` in survival with no hostile, and a body of Claude, its legs given, with
/// its feet at `feet`.
fn world_of(chunks: ChunkMap, feet: Vec3) -> (App, PlayerId) {
    world_styled(chunks, feet, BotStyle::exact())
}

/// `world_of` with a body of the hand of `style`.
fn world_styled(chunks: ChunkMap, feet: Vec3, style: BotStyle) -> (App, PlayerId) {
    let mut chunks = chunks;
    chunks.take_changed_blocks();
    let mut world_map = ServerWorldMap {
        name: "legs".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty: Difficulty::Peaceful,
        ..Default::default()
    };
    let id = bots::spawn(&mut world_map, "Claude", feet).expect("a body");
    world_map.bots.set_style(id, style);
    assert!(world_map.bots.give_legs(id));
    (tick_app(world_map, NOON), id)
}

/// A floor of stone up to y = 0 over x, z in -40..40, loaded around, and `build` done to it.
fn flat(build: impl FnOnce(&mut ChunkMap)) -> ChunkMap {
    let mut chunks =
        ChunkMap::with_loaded_region(IVec3::new(-48, -32, -48), IVec3::new(47, 31, 47));
    chunks.fill_box(
        IVec3::new(-40, -8, -40),
        IVec3::new(40, 0, 40),
        BlockId::Stone,
    );
    build(&mut chunks);
    chunks
}

/// How a walk ended: the ticks it took, and whether the legs ever said they were stuck.
#[derive(Debug)]
// `ticks` and `at` are read in the messages of the failures
#[allow(dead_code)]
struct Walk {
    ticks: u32,
    arrived: bool,
    stuck: Option<IVec3>,
    at: Vec3,
}

/// Sends the body `id` to `goal` (its feet) and plays the ticks until it gets there, or `most`.
fn walk(app: &mut App, id: PlayerId, goal: Vec3, most: u32) -> Walk {
    let orders = BotOrders {
        goal: Some(goal),
        ..Default::default()
    };
    app.world_mut()
        .resource_mut::<ServerWorldMap>()
        .bots
        .drive(id, orders);
    let mut stuck = None;
    for tick in 0..most {
        app.world_mut().resource_mut::<ServerTime>().0 += 1;
        app.update();
        let world_map = map(app);
        let status = world_map.bots.driver(id).expect("the body").status;
        stuck = stuck.or(status.stuck_at);
        let player = &world_map.players[&id];
        let feet = player.position - Vec3::Y * player.height / 2.0;
        let across = Vec2::new(goal.x - feet.x, goal.z - feet.z).length();
        if status.arrived && across < 0.6 && (goal.y - feet.y).abs() < 1.0 {
            return Walk {
                ticks: tick,
                arrived: true,
                stuck,
                at: feet,
            };
        }
    }
    let player = &map(app).players[&id];
    Walk {
        ticks: most,
        arrived: false,
        stuck,
        at: player.position - Vec3::Y * player.height / 2.0,
    }
}

/// The cell, on the ground, of the feet of the body.
fn feet_of(app: &App, id: PlayerId) -> IVec3 {
    feet_cell(&map(app).players[&id])
}

/// The cells of `laid` that hold `id`.
fn cells_of(laid: &[(IVec3, BlockId)], id: BlockId) -> Vec<IVec3> {
    laid.iter()
        .filter(|(_, block)| *block == id)
        .map(|(at, _)| *at)
        .collect()
}

/// The bug caught: the owner's body never went into a house of a village to use its crafting
/// table: to the walker of the bots a closed door is a wall. The body goes in by the door, which
/// it opens and shuts behind it, and crafts at the table inside, never laying its own; with the
/// hand of a machine, and with the hand of a person the bodies of Claude play with, which turns
/// late and past its aim.
#[test]
fn a_body_goes_into_a_closed_house_and_crafts_at_its_table() {
    house_trial(BotStyle::exact());
    house_trial(crate::agent::body::Bodies::default().style);
}

fn house_trial(style: BotStyle) {
    let door = IVec3::new(0, 1, 6);
    let mut laid = Vec::new();
    let chunks = flat(|chunks| {
        laid = village::stamp(chunks, PieceKind::SmallHouse, VillageStyle::Plains, door);
    });
    let table = cells_of(&laid, BlockId::CraftingTable);
    assert!(!table.is_empty(), "a small house holds a crafting table");
    assert!(
        chunks
            .get_block(door)
            .is_some_and(|block| block.id.door().is_some()),
        "the house has a door"
    );
    let (mut app, id) = world_styled(chunks, Vec3::new(0.5, 1.0, 0.5), style);
    let (_, _, log) = a_tree();
    give(&mut app, id, log, 16);
    let (pickaxe, steps) = a_pickaxe_from_logs(&app, id);
    // inside: the floor beside the table
    let inside = table
        .iter()
        .flat_map(|at| super::ACROSS.map(|step| *at + step))
        .find(|cell| map(&app).chunks.get_block(*cell).is_none() && cell.z > door.z)
        .expect("room beside the table");
    let went = walk(
        &mut app,
        id,
        inside.as_vec3() + Vec3::new(0.5, 0.0, 0.5),
        30 * SECOND,
    );
    assert!(went.arrived, "{went:?}");
    assert_eq!(went.stuck, None);
    // the door shut behind, once the legs are told to stand
    for _ in 0..2 * SECOND {
        app.world_mut().resource_mut::<ServerTime>().0 += 1;
        app.update();
    }
    let shut = map(&app)
        .chunks
        .get_block(door)
        .is_some_and(|block| block.id == BlockId::Door);
    assert!(shut, "the door was shut behind the body");

    // the crafts, the crafting table aside: it is in the house
    for step in steps {
        let PlanStep::Craft {
            recipe,
            times,
            table,
            item,
            ..
        } = step
        else {
            unreachable!()
        };
        if item == ItemId::CraftingTable {
            continue;
        }
        let mut craft = super::craft::Craft::new(recipe, times, table);
        let end = play(&mut app, id, &mut craft, 20 * SECOND, |_| {});
        assert_eq!(end, End::Done, "{item:?}");
    }
    let player = &map(&app).players[&id];
    assert!(count(player, pickaxe) >= 1, "the pickaxe was crafted");
    assert_eq!(
        count(player, ItemId::CraftingTable),
        0,
        "no table of its own"
    );
    for at in table {
        assert_eq!(
            block_at(&map(&app).chunks, at),
            Some(BlockId::CraftingTable)
        );
    }
}

/// The bug caught: a body sent across a village (farther than a bot's search goes) stopped at
/// the first wall, said it was stuck, and jumped there for ever. From one side of a village the
/// generator laid to the other, it goes round the houses and the pens without a stop.
#[test]
fn a_body_crosses_a_village_without_getting_stuck() {
    let generator = crate::world::generation::WorldGenerator::flat(42);
    let plan = (-2..=2)
        .flat_map(|x| (-2..=2).map(move |z| IVec2::new(x, z)))
        .find_map(|region| generator.village(region))
        .expect("a village near the origin");
    let floor = plan.pieces[0].floor;
    // from beyond its west side to beyond its east side, through the middle
    let (west, east) = (plan.min.x - 3, plan.max.x + 3);
    let z = plan.centre.y;
    assert!(east - west >= 64, "a village wider than a bot's search");
    // the chunks of a band along the way
    let mut chunks = ChunkMap::default();
    let low = IVec3::new(west - 8, floor - 16, z - 24).div_euclid(IVec3::splat(CHUNK_SIZE));
    let high = IVec3::new(east + 8, floor + 24, z + 24).div_euclid(IVec3::splat(CHUNK_SIZE));
    for x in low.x..=high.x {
        for y in low.y..=high.y {
            for cz in low.z..=high.z {
                let at = IVec3::new(x, y, cz);
                chunks.insert_chunk(at, generator.generate_chunk(at));
            }
        }
    }
    // the ground of a column: the first cell with room above solid ground
    let ground = |chunks: &ChunkMap, x: i32| -> Vec3 {
        let y = (floor - 8..floor + 16)
            .find(|&y| {
                let at = IVec3::new(x, y, z);
                super::is_solid(chunks, at - IVec3::Y)
                    && !super::is_solid(chunks, at)
                    && !super::is_solid(chunks, at + IVec3::Y)
            })
            .unwrap_or_else(|| {
                panic!(
                    "ground at {x}: floor {floor}, column {:?}",
                    (floor - 40..floor + 40)
                        .filter(|&y| chunks.get_block(IVec3::new(x, y, z)).is_some())
                        .max()
                )
            });
        Vec3::new(x as f32 + 0.5, y as f32, z as f32 + 0.5)
    };
    let (start, goal) = (ground(&chunks, west), ground(&chunks, east));
    let (mut app, id) = world_of(chunks, start);
    // a walk of a little more than 4 blocks a second, and some way round
    let across = (east - west) as u32;
    let went = walk(&mut app, id, goal, across * SECOND / 2);
    assert!(went.arrived, "{went:?}");
    assert_eq!(went.stuck, None, "{went:?}");
    let legs = map(&app).bots.legs(id).expect("legs");
    assert!(legs.expanded > 0);
}

/// The bug caught: a body at the bottom of a shaft waited there: no step to jump up, and no
/// search out of it. Holding blocks, it rises on pillars; holding a pickaxe and none, it breaks
/// steps up the rock.
#[test]
fn a_body_climbs_out_of_a_pit_five_deep() {
    for blocks in [true, false] {
        let chunks = flat(|chunks| {
            for y in -4..=0 {
                chunks.remove_block(IVec3::new(0, y, 0));
            }
        });
        let (mut app, id) = world_of(chunks, Vec3::new(0.5, -4.0, 0.5));
        if blocks {
            give(&mut app, id, ItemId::Dirt, 16);
        } else {
            give(&mut app, id, stone_pickaxe(), 1);
        }
        let goal = Vec3::new(4.5, 1.0, 0.5);
        let went = walk(&mut app, id, goal, 120 * SECOND);
        assert!(went.arrived, "blocks: {blocks}: {went:?}");
        assert_eq!(went.stuck, None, "blocks: {blocks}");
        assert_eq!(feet_of(&app, id).y, 1);
    }
}

/// The bug caught: water was a wall to the walker of the bots, and a river cut every way. The
/// body swims across and climbs out on the far bank.
#[test]
fn a_body_swims_across_a_river() {
    let chunks = flat(|chunks| {
        chunks.fill_box(IVec3::new(4, -2, -40), IVec3::new(8, 0, 40), BlockId::Water);
    });
    let (mut app, id) = world_of(chunks, Vec3::new(0.5, 1.0, 0.5));
    let went = walk(&mut app, id, Vec3::new(12.5, 1.0, 0.5), 40 * SECOND);
    assert!(went.arrived, "{went:?}");
    assert_eq!(went.stuck, None);
    assert!(!map(&app).players[&id].is_dead());
}

/// The bug caught: the walker knew no ladder, and the floor upstairs was out of reach. Into a
/// big house of a village, by its closed door, the body climbs the ladder to the floor above.
#[test]
fn a_body_climbs_the_ladder_of_a_house_to_the_floor_above() {
    let door = IVec3::new(0, 1, 6);
    let mut laid = Vec::new();
    let chunks = flat(|chunks| {
        laid = village::stamp(chunks, PieceKind::BigHouse, VillageStyle::Plains, door);
    });
    let ladder = cells_of(&laid, BlockId::Ladder);
    let top = ladder
        .iter()
        .copied()
        .max_by_key(|at| at.y)
        .expect("a big house has a ladder");
    // upstairs: a cell of the floor above with room, beside the top of the ladder
    let upstairs = (1..=3)
        .flat_map(|d| super::ACROSS.map(|step| top + IVec3::Y + step * d))
        .find(|cell| {
            super::is_solid(&chunks, *cell - IVec3::Y)
                && chunks.get_block(*cell).is_none()
                && chunks.get_block(*cell + IVec3::Y).is_none()
        })
        .expect("a floor upstairs");
    let (mut app, id) = world_of(chunks, Vec3::new(0.5, 1.0, 0.5));
    let went = walk(
        &mut app,
        id,
        upstairs.as_vec3() + Vec3::new(0.5, 0.0, 0.5),
        60 * SECOND,
    );
    assert!(went.arrived, "to {upstairs}: {went:?}");
    assert_eq!(went.stuck, None);
    assert!(feet_of(&app, id).y > door.y + 2, "upstairs");
    // nothing of the house broken on the way
    for (at, id) in laid {
        assert_eq!(
            block_at(&map(&app).chunks, at).map(|block| block == id || block.door().is_some()),
            Some(true),
            "{at}"
        );
    }
}

/// Plays `skill` on the body `id` as `play` does, the body looking around as it goes and
/// remembering what it sees in `memory`, until it ends or `most` ticks went by.
fn play_remembering(
    app: &mut App,
    id: PlayerId,
    skill: &mut dyn Skill,
    memory: &mut WorldMemory,
    most: u32,
) -> End {
    for now in 0..u64::from(most) {
        if now % u64::from(SECOND) == 0 {
            let world_map = map(app);
            let eyes = world_map.players[&id].standing_eyes();
            memory.look_around(&world_map.chunks, eyes, true, now);
        }
        let step = {
            let ctx = SkillCtx {
                world_map: map(app),
                id,
                memory,
                now,
                horizon: None,
                notes: None,
            };
            skill.tick(&ctx)
        };
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        match step {
            Step::Orders(orders) => {
                world_map.bots.drive(id, orders);
            }
            Step::Actions(actions) => {
                world_map.bots.queue_actions(id, actions);
            }
            Step::Done => return End::Done,
            Step::Failed(why) => return End::Failed(why),
            Step::Trade { .. } => {}
        }
        app.world_mut().resource_mut::<ServerTime>().0 += 1;
        app.update();
    }
    End::TimedOut
}

/// The bug caught: a body that knew of the crafting table of a house made one of its own all
/// the same, its planks spent on it. In a generated village, a body that saw the table of a
/// house in passing walks back to it to craft, rather than make one.
#[test]
fn a_body_works_at_the_table_of_a_village_house_rather_than_make_one() {
    let generator = crate::world::generation::WorldGenerator::flat(42);
    let plan = (-2..=2)
        .flat_map(|x| (-2..=2).map(move |z| IVec2::new(x, z)))
        .find_map(|region| generator.village(region))
        .expect("a village near the origin");
    let floor = plan.pieces[0].floor;
    let mut chunks = ChunkMap::default();
    let low = IVec3::new(plan.min.x - 24, floor - 16, plan.min.y - 24)
        .div_euclid(IVec3::splat(CHUNK_SIZE));
    let high = IVec3::new(plan.max.x + 24, floor + 24, plan.max.y + 24)
        .div_euclid(IVec3::splat(CHUNK_SIZE));
    for x in low.x..=high.x {
        for y in low.y..=high.y {
            for z in low.z..=high.z {
                let at = IVec3::new(x, y, z);
                chunks.insert_chunk(at, generator.generate_chunk(at));
            }
        }
    }
    let tables = |chunks: &ChunkMap| -> Vec<IVec3> {
        let mut found = Vec::new();
        for x in plan.min.x - 2..=plan.max.x + 2 {
            for z in plan.min.y - 2..=plan.max.y + 2 {
                for y in floor - 4..floor + 12 {
                    let at = IVec3::new(x, y, z);
                    if block_at(chunks, at) == Some(BlockId::CraftingTable) {
                        found.push(at);
                    }
                }
            }
        }
        found
    };
    let in_village = tables(&chunks);
    let table = *in_village.first().expect("a house with a crafting table");
    // the ground some way off the table, out of the sight of a station at hand
    let ground = |chunks: &ChunkMap, x: i32, z: i32| -> Option<Vec3> {
        (floor - 8..floor + 16)
            .find(|&y| {
                let at = IVec3::new(x, y, z);
                super::is_solid(chunks, at - IVec3::Y)
                    && !super::is_solid(chunks, at)
                    && !super::is_solid(chunks, at + IVec3::Y)
            })
            .map(|y| Vec3::new(x as f32 + 0.5, y as f32, z as f32 + 0.5))
    };
    let start = [IVec2::X, -IVec2::X, IVec2::Y, -IVec2::Y]
        .into_iter()
        .find_map(|side| {
            let off = IVec2::new(table.x, table.z) + side * 16;
            ground(&chunks, off.x, off.y)
        })
        .expect("ground beside the village");
    // it saw the table from its door
    let mut memory = WorldMemory::default();
    memory.look_around(
        &chunks,
        table.as_vec3() + Vec3::new(0.5, 1.5, 0.5),
        false,
        0,
    );
    assert!(
        !memory
            .near(Some(MemoryKind::Station), table, 1.0)
            .is_empty(),
        "the table seen is not remembered"
    );
    let (mut app, id) = world_of(chunks, start);
    // planks enough for a table and the pickaxe both, so that walking is a choice
    give(&mut app, id, ItemId::OakPlanks, 12);
    let pickaxe = stone_pickaxe();
    let mut goal = Pursue::new(
        Goal::Have {
            item: pickaxe,
            count: 1,
        },
        SharedBoard::default(),
    );
    let end = play_remembering(&mut app, id, &mut goal, &mut memory, 90 * SECOND);
    assert_eq!(end, End::Done, "{}", goal.progress());
    let world_map = map(&app);
    let player = &world_map.players[&id];
    assert!(count(player, pickaxe) >= 1);
    // the house's table used, or carried away: never a second one made
    let held = count(player, ItemId::CraftingTable);
    let standing = tables(&world_map.chunks).len() as u32;
    assert_eq!(
        held + standing,
        in_village.len() as u32,
        "a table was made: {held} held, {standing} standing"
    );
}

/// The bug caught: a body that knew of a bed lived the night through in a hole it dug, the
/// night not skipped. At night, a body sent to the bed of a house goes in, its door opened
/// and shut, and lies down in it.
#[test]
fn a_body_sleeps_the_night_in_the_bed_of_a_house() {
    let door = IVec3::new(0, 1, 6);
    let mut laid = Vec::new();
    let chunks = flat(|chunks| {
        laid = village::stamp(chunks, PieceKind::SmallHouse, VillageStyle::Plains, door);
    });
    let beds = cells_of(&laid, BlockId::Bedroll);
    let bed = *beds
        .iter()
        .find(|at| {
            chunks
                .get_block(**at)
                .is_some_and(|block| block.level & shared::world::decor::BED_HEAD != 0)
        })
        .expect("a small house holds a bed");
    let mut chunks = chunks;
    chunks.take_changed_blocks();
    let mut world_map = ServerWorldMap {
        name: "bed".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty: Difficulty::Peaceful,
        ..Default::default()
    };
    let id = bots::spawn(&mut world_map, "Claude", Vec3::new(0.5, 1.0, 0.5)).expect("a body");
    assert!(world_map.bots.give_legs(id));
    // midnight: half a day after noon
    let midnight = NOON + shared::DAY_DURATION_IN_TICKS / 2;
    let mut app = tick_app(world_map, midnight);
    let mut sleep = super::home::Sleep::new(bed, shared::DAY_DURATION_IN_TICKS as u32 / 2);
    let mut lay = false;
    play(&mut app, id, &mut sleep, 60 * SECOND, |world_map| {
        lay |= world_map.players[&id].sleeping.is_some();
    });
    assert!(lay, "never lay in the bed: {}", sleep.progress());
}
