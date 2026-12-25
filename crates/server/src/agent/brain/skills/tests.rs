//! The tests of the skills, in small worlds built for them: a server of a tick (`tick_app`), a
//! bot played exactly, and a skill driving it as a brain would.

use std::collections::HashSet;

use bevy::math::{IVec3, Vec3};
use bevy::prelude::App;
use shared::content::content;
use shared::messages::PlayerId;
use shared::players::game_mode::GameMode;
use shared::world::hostiles::Difficulty;
use shared::world::loot::{Loot, LootCount, LootWhen};
use shared::world::{BlockId, ChunkMap, ItemId, MobKind, ServerMob, ToolKind};

use super::craft::{Craft, Smelt};
use super::gather::Gather;
use super::home::{kept_by_default, Shelter, Store};
use super::hunt::Hunt;
use super::stairs::{BranchMine, Staircase};
use super::{block_at, count, feet_cell, is_solid};
use crate::agent::brain::goal::finish::tool_for;
use crate::agent::brain::memory::WorldMemory;
use crate::agent::brain::planner::{plan, Goal, PlanState, PlanStep};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::{self, BotStyle};
use crate::testing::tick_app;
use crate::world::data::ServerWorldMap;

/// The middle of the day: the night is the first half of the cycle.
pub(crate) const NOON: u64 = shared::DAY_DURATION_IN_TICKS * 3 / 4;

/// Rock from y -24 to 0 over x, z in -24..24, the air above loaded, in survival with no hostile;
/// a bot standing at the origin; and `build` done to the world first.
pub(crate) fn world(build: impl FnOnce(&mut ChunkMap)) -> (App, PlayerId) {
    let mut chunks =
        ChunkMap::with_loaded_region(IVec3::new(-32, -32, -32), IVec3::new(31, 31, 31));
    chunks.fill_box(
        IVec3::new(-24, -24, -24),
        IVec3::new(24, 0, 24),
        BlockId::Stone,
    );
    build(&mut chunks);
    chunks.take_changed_blocks();
    let mut world_map = ServerWorldMap {
        name: "skills".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty: Difficulty::Peaceful,
        ..Default::default()
    };
    let id = bots::spawn(&mut world_map, "Claude", Vec3::new(0.5, 1.0, 0.5)).expect("a bot");
    world_map.bots.set_style(id, BotStyle::exact());
    let app = tick_app(world_map, NOON);
    (app, id)
}

pub(crate) fn map(app: &App) -> &ServerWorldMap {
    app.world().resource::<ServerWorldMap>()
}

pub(crate) fn give(app: &mut App, id: PlayerId, item: ItemId, nb: u32) {
    let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
    let player = world_map.players.get_mut(&id).expect("the bot");
    let mut left = nb;
    while left > 0 {
        let stack = left.min(item.get_max_stack());
        player
            .inventory
            .add_item_to_inventory(shared::world::stack(item, stack));
        left -= stack;
    }
}

/// What a skill did once played to its end, or to `most` ticks.
#[derive(Debug, PartialEq)]
pub(crate) enum End {
    Done,
    Failed(String),
    TimedOut,
}

/// Plays `skill` on the bot `id` as a brain does, one world tick at a time, calling `watch`
/// before each tick.
pub(crate) fn play(
    app: &mut App,
    id: PlayerId,
    skill: &mut dyn Skill,
    most: u32,
    mut watch: impl FnMut(&ServerWorldMap),
) -> End {
    let mut memory = WorldMemory::default();
    let watch = |world_map: &ServerWorldMap, _: &mut WorldMemory, _| watch(world_map);
    play_remembering(app, id, skill, &mut memory, most, watch)
}

/// `play` with what the body remembers in `memory`, `watch` seeing it and the tick too.
pub(crate) fn play_remembering(
    app: &mut App,
    id: PlayerId,
    skill: &mut dyn Skill,
    memory: &mut WorldMemory,
    most: u32,
    mut watch: impl FnMut(&ServerWorldMap, &mut WorldMemory, u64),
) -> End {
    for now in 0..u64::from(most) {
        watch(map(app), memory, now);
        let step = {
            let world_map = map(app);
            let generator = app
                .world()
                .get_resource::<crate::world::simulation::LoadedGenerator>();
            let ctx = SkillCtx {
                world_map,
                id,
                memory,
                now,
                horizon: generator.map(|generator| generator.0.terrain().as_ref()),
                notes: None,
            };
            skill.tick(&ctx)
        };
        {
            let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
            match step {
                Step::Orders(orders) => {
                    world_map.bots.drive(id, orders);
                }
                Step::Actions(actions) => {
                    world_map.bots.queue_actions(id, actions);
                }
                Step::Trade { mob, offer } => {
                    crate::agent::body::take_offers(&mut world_map, id, &[(mob, offer)]);
                }
                Step::Done => return End::Done,
                Step::Failed(why) => return End::Failed(why),
            }
        }
        // the update is a world tick: it counts its own
        app.update();
    }
    End::TimedOut
}

/// Plays `brain` on the bot `id` as the bridge does, instincts first, one world tick at a time,
/// calling `watch` before each tick, until its queue ran dry or `most` ticks went by.
pub(crate) fn play_brain(
    app: &mut App,
    id: PlayerId,
    brain: &mut crate::agent::brain::Brain,
    most: u32,
    mut watch: impl FnMut(&ServerWorldMap),
) -> End {
    play_brain_watched(app, id, brain, most, |world_map, _| watch(world_map))
}

/// `play_brain`, `watch` seeing the brain too, before each tick (the arena takes its events).
pub(crate) fn play_brain_watched(
    app: &mut App,
    id: PlayerId,
    brain: &mut crate::agent::brain::Brain,
    most: u32,
    mut watch: impl FnMut(&ServerWorldMap, &mut crate::agent::brain::Brain),
) -> End {
    use crate::agent::brain::tasks::Outcome;
    // the body remembers what it sees as it goes, as in the game
    let mut memory = WorldMemory::default();
    for now in 0..u64::from(most) {
        watch(map(app), brain);
        if now.is_multiple_of(crate::agent::body::LOOK_TICKS) {
            let world_map = map(app);
            if let Some(player) = world_map.players.get(&id) {
                let honest = !player.game_mode.is_creative();
                memory.look_around(&world_map.chunks, player.standing_eyes(), honest, now);
            }
        }
        let played = {
            let world_map = map(app);
            let generator = app
                .world()
                .get_resource::<crate::world::simulation::LoadedGenerator>();
            let ctx = SkillCtx {
                world_map,
                id,
                memory: &memory,
                now,
                horizon: generator.map(|generator| generator.0.terrain().as_ref()),
                notes: None,
            };
            brain.play(&ctx)
        };
        if !brain.is_busy() {
            return match brain.last().map(|ended| &ended.outcome) {
                Some(Outcome::Failed(why)) => End::Failed(why.clone()),
                _ => End::Done,
            };
        }
        {
            let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
            if !played.actions.is_empty() {
                world_map.bots.queue_actions(id, played.actions);
            }
            crate::agent::body::take_offers(&mut world_map, id, &played.trades);
            world_map.bots.drive(id, played.orders);
        }
        // the update is a world tick: it counts its own
        app.update();
    }
    End::TimedOut
}

/// A tool that harvests stone, the lowest that does, from the data.
pub(crate) fn stone_pickaxe() -> ItemId {
    tool_for(ToolKind::Pickaxe, BlockId::Stone).expect("a tool harvests stone")
}

pub(crate) fn feet_of(app: &App, id: PlayerId) -> IVec3 {
    feet_cell(&map(app).players[&id])
}

/// The bug caught: a staircase begun in the water, where the brain keeps the body afloat, that
/// waited there for ground underfoot and never dug (a shelter for the night on a beach). It
/// swims to dry ground first, then digs down from there.
#[test]
fn a_staircase_begun_in_the_water_swims_ashore_and_digs() {
    let (mut app, id) = world(|chunks| {
        chunks.fill_box(
            IVec3::new(-24, -5, -24),
            IVec3::new(6, 0, 24),
            BlockId::Water,
        );
    });
    give(&mut app, id, stone_pickaxe(), 1);
    let bottom = -4;
    let mut brain = crate::agent::brain::Brain::default();
    brain.push_back(Box::new(Staircase::new(bottom)));
    let end = play_brain(&mut app, id, &mut brain, 20 * 240, |_| {});
    assert_eq!(end, End::Done, "the staircase got down");
    let feet = feet_of(&app, id);
    assert_eq!(feet.y, bottom);
    assert!(
        feet.x > 6,
        "dug from the dry ground past the water, not at {feet}"
    );
}

/// The bug caught: a staircase that broke the block under the body (a fall into what is under
/// it) or opened a cell onto lava. Down to a height past a pocket of lava on its first way, it
/// never breaks the block it stands on, leaves the lava shut in, and gets there by another way;
/// then it goes back up.
#[test]
fn a_staircase_never_breaks_the_block_underfoot_and_keeps_away_from_lava() {
    // lava on the way the staircase digs first, two steps down
    let lava = IVec3::new(3, -2, 0);
    let (mut app, id) = world(|chunks| {
        chunks.fill_box(lava, lava, BlockId::Lava);
    });
    let pickaxe = stone_pickaxe();
    give(&mut app, id, pickaxe, 1);
    let bottom = -8;
    let mut stairs = Staircase::new(bottom);
    let mut broken_underfoot = Vec::new();
    // the cells under the box of the body a tick ago that were solid then
    let mut last_under: Vec<IVec3> = Vec::new();
    let end = play(&mut app, id, &mut stairs, 20 * 240, |world_map| {
        let chunks = &world_map.chunks;
        for cell in &last_under {
            if !is_solid(chunks, *cell) {
                broken_underfoot.push(*cell);
            }
        }
        let player = &world_map.players[&id];
        // the only cell holding up a body standing on the ground
        last_under = super::support_cells(player)
            .into_iter()
            .filter(|cell| is_solid(chunks, *cell))
            .collect();
        if last_under.len() > 1 || !player.on_ground {
            // on the edge of two cells, either may go as it steps off
            last_under.clear();
        }
    });
    assert_eq!(end, End::Done, "the staircase got down");
    assert_eq!(feet_of(&app, id).y, bottom);
    assert!(
        broken_underfoot.is_empty(),
        "broke underfoot: {broken_underfoot:?}"
    );
    let chunks = &map(&app).chunks;
    assert_eq!(
        block_at(chunks, lava),
        Some(BlockId::Lava),
        "the lava stayed where it was"
    );
    for face in super::FACES {
        assert!(
            is_solid(chunks, lava + face),
            "the lava was opened at {}",
            lava + face
        );
    }

    let mut up = Staircase::new(1);
    let end = play(&mut app, id, &mut up, 20 * 240, |_| {});
    assert_eq!(end, End::Done, "the staircase got back up");
    assert_eq!(feet_of(&app, id).y, 1);
}

/// The first tree of the content, its log and what the log drops.
pub(crate) fn a_tree() -> (BlockId, BlockId, ItemId) {
    let tree = content().trees.first().expect("the content has a tree");
    let (_, drop, _) = tree.log.get_drop_table()[0];
    (tree.log, tree.leaves, drop)
}

/// The bug caught: logs felled but never picked up, or a trunk left half felled. A body felling
/// a trunk ends holding the logs it wanted.
#[test]
fn felling_a_tree_picks_up_its_logs() {
    let (log, leaves, item) = a_tree();
    let trunk = IVec3::new(3, 1, 2);
    let (mut app, id) = world(|chunks| {
        chunks.fill_box(trunk, trunk + IVec3::Y * 3, log);
        chunks.fill_box(
            trunk + IVec3::new(-1, 4, -1),
            trunk + IVec3::new(1, 4, 1),
            leaves,
        );
    });
    let wanted = 3;
    let mut gather = Gather::new(log, item, wanted);
    let end = play(&mut app, id, &mut gather, 20 * 120, |_| {});
    assert_eq!(end, End::Done);
    assert!(count(&map(&app).players[&id], item) >= wanted);
}

/// The crafts that make a pickaxe from the logs the body holds: the pickaxe of the lowest level
/// whose plan is made of crafts only, and the plan.
pub(crate) fn a_pickaxe_from_logs(app: &App, id: PlayerId) -> (ItemId, Vec<PlanStep>) {
    let mut state = PlanState::new(
        &map(app).players[&id].inventory,
        GameMode::Survival,
        feet_of(app, id).y,
    );
    state.surface_y = state.y;
    state.roofed = false;
    ItemId::all()
        .filter(|item| {
            item.tool()
                .is_some_and(|tool| tool.kind == shared::world::ToolKind::Pickaxe)
        })
        .filter_map(|pickaxe| {
            let plan = plan(
                Goal::Have {
                    item: pickaxe,
                    count: 1,
                },
                &state,
            )
            .ok()?;
            // a pickaxe already held needs no craft: not the one to make
            (!plan.steps.is_empty()
                && plan
                    .steps
                    .iter()
                    .all(|step| matches!(step, PlanStep::Craft { .. })))
            .then_some((pickaxe, plan.steps))
        })
        .min_by_key(|(_, steps)| steps.len())
        .expect("a pickaxe is crafted from logs")
}

/// Plays the crafts of `steps`, each to its end.
fn play_crafts(app: &mut App, id: PlayerId, steps: Vec<PlanStep>) {
    for step in steps {
        let PlanStep::Craft {
            recipe,
            times,
            table,
            ..
        } = step
        else {
            unreachable!()
        };
        let mut craft = Craft::new(recipe, times, table);
        let end = play(app, id, &mut craft, 20 * 60, |_| {});
        assert_eq!(end, End::Done, "{}", craft.progress());
    }
}

/// The bug caught: a craft that needs a crafting table done without one, or a table laid and
/// left behind. From logs alone, the crafts of the plan of a pickaxe make it, laying a table
/// for the recipes that need one and picking it up after.
#[test]
fn crafting_a_pickaxe_from_logs_lays_a_table_and_makes_it() {
    let (_, _, item) = a_tree();
    let (mut app, id) = world(|_| {});
    give(&mut app, id, item, 16);
    let (pickaxe, steps) = a_pickaxe_from_logs(&app, id);
    assert!(
        steps
            .iter()
            .any(|step| matches!(step, PlanStep::Craft { table: true, .. })),
        "a pickaxe needs a crafting table"
    );
    play_crafts(&mut app, id, steps);
    let player = &map(&app).players[&id];
    assert!(count(player, pickaxe) >= 1, "the pickaxe is held");
    assert!(
        count(player, ItemId::CraftingTable) >= 1,
        "the table was picked up"
    );
    let around: HashSet<BlockId> = (-4..=4)
        .flat_map(|x| (-4..=4).map(move |z| IVec3::new(x, 1, z)))
        .filter_map(|cell| block_at(&map(&app).chunks, cell))
        .collect();
    assert!(
        !around.contains(&BlockId::CraftingTable),
        "no table left behind"
    );
}

/// The bug caught: deep in a mine, "no crafting_table could be laid near the body": the body
/// in a corridor of rock, or at the bottom of a pit with no room at all around it, found no
/// cell for its table, or one it could not lay in, and the goal stalled there. Wherever it
/// stands underground, it lays its table (digging a niche for it if it must), crafts, and
/// takes the table back.
#[test]
fn a_crafting_table_is_laid_in_a_corridor_and_at_the_bottom_of_a_pit() {
    let (_, _, item) = a_tree();
    // a dead end of a corridor of one by two, and a pit of one cell
    for (name, dig) in [
        (
            "corridor",
            (-6..=0)
                .flat_map(|x| [IVec3::new(x, -10, 0), IVec3::new(x, -9, 0)])
                .collect::<Vec<_>>(),
        ),
        ("pit", vec![IVec3::new(0, -10, 0), IVec3::new(0, -9, 0)]),
    ] {
        let (mut app, id) = world(|chunks| {
            for cell in &dig {
                chunks.remove_block(*cell);
            }
        });
        {
            let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
            let player = world_map.players.get_mut(&id).expect("the bot");
            player.position = Vec3::new(0.5, -10.0 + player.height / 2.0, 0.5);
        }
        app.update();
        give(&mut app, id, item, 16);
        // the plan before the pickaxe that digs a niche: with it held, any pickaxe is had
        let (pickaxe, steps) = a_pickaxe_from_logs(&app, id);
        give(&mut app, id, stone_pickaxe(), 1);
        let held = count(&map(&app).players[&id], pickaxe);
        play_crafts(&mut app, id, steps);
        let player = &map(&app).players[&id];
        assert!(count(player, pickaxe) > held, "{name}: the pickaxe is made");
        assert!(
            count(player, ItemId::CraftingTable) >= 1,
            "{name}: the table was taken back"
        );
    }
}

/// The bug caught: a furnace loaded with all the fuel held, or what it made left in it. A body
/// smelting lays its furnace, burns only the fuel it was told, and takes out what it made.
#[test]
fn smelting_burns_only_the_fuel_it_was_told_and_takes_out_what_it_made() {
    // the first input of the content that smelts, and a fuel that is not it
    let &(input, output) = content()
        .crafting
        .smelting
        .first()
        .expect("something smelts");
    let &(fuel, fuel_ticks) = content()
        .crafting
        .fuels
        .iter()
        .find(|(fuel, _)| *fuel != input && *fuel != output)
        .expect("a fuel");
    let smelted = 2;
    let fuel_count =
        (u32::from(shared::world::furnace::COOK_TICKS) * smelted).div_ceil(u32::from(fuel_ticks));
    let spare = 5;
    let (mut app, id) = world(|_| {});
    give(&mut app, id, ItemId::Furnace, 1);
    give(&mut app, id, input, smelted);
    give(&mut app, id, fuel, fuel_count + spare);
    let pickaxe = tool_for(ToolKind::Pickaxe, BlockId::Furnace).expect("a tool breaks a furnace");
    give(&mut app, id, pickaxe, 1);
    let mut smelt = Smelt::new(input, output, smelted, fuel, fuel_count);
    let end = play(&mut app, id, &mut smelt, 20 * 120, |_| {});
    assert_eq!(end, End::Done, "{}", smelt.progress());
    let player = &map(&app).players[&id];
    assert!(count(player, output) >= smelted, "what it made is held");
    assert!(count(player, fuel) >= spare, "the spare fuel was not burnt");
}

/// The bugs caught: a miner that walked past the ores in the walls of its corridor, and one that
/// dug out the pockets of plain rock it met. Mining in branches underground, a body takes an ore
/// it sees in a wall, and leaves slate and limestone where they are.
#[test]
fn mining_in_branches_takes_an_ore_seen_in_a_wall() {
    // an ore a pickaxe of the lowest level harvests, from the scattering of the ores
    let ore = shared::world::ores::ORES
        .iter()
        .map(|ore| ore.block)
        .find(|block| {
            block
                .get_required_tool()
                .is_some_and(|tool| tool.level == 0)
                && block.get_drop_table().len() == 1
        })
        .expect("an ore a first pickaxe harvests");
    let (_, item, _) = ore.get_drop_table()[0];
    let wall = IVec3::new(4, 2, 1);
    let rocks = [
        (IVec3::new(1, 2, 1), BlockId::Slate),
        (IVec3::new(1, 2, -1), BlockId::Limestone),
    ];
    let (mut app, id) = world(|chunks| {
        // underground: rock up to y 4, a pocket for the body
        chunks.fill_box(
            IVec3::new(-24, 1, -24),
            IVec3::new(24, 4, 24),
            BlockId::Stone,
        );
        chunks.remove_block(IVec3::new(0, 1, 0));
        chunks.remove_block(IVec3::new(0, 2, 0));
        chunks.fill_box(wall, wall, ore);
        for (cell, rock) in rocks {
            chunks.fill_box(cell, cell, rock);
        }
    });
    let pickaxe = tool_for(ToolKind::Pickaxe, ore).expect("a pickaxe");
    give(&mut app, id, pickaxe, 1);
    let mut mine = BranchMine::new(1, IVec3::X, Some((item, 1)));
    let end = play(&mut app, id, &mut mine, 20 * 240, |_| {});
    assert_eq!(end, End::Done, "{}", mine.progress());
    assert!(count(&map(&app).players[&id], item) >= 1);
    for (cell, rock) in rocks {
        assert_eq!(block_at(&map(&app).chunks, cell), Some(rock));
    }
}

/// The bug caught: a body that stored in a chest put away every block it could build with, and
/// could no longer close a shelter or cross a gap. It keeps one stack, the rest in the chest.
#[test]
fn storing_in_a_chest_keeps_a_stack_to_build_with() {
    let chest = IVec3::new(2, 1, 0);
    let (mut app, id) = world(|chunks| chunks.fill_box(chest, chest, BlockId::Chest));
    let rock = BlockId::Stone.get_drop_table()[0].1;
    give(&mut app, id, rock, rock.get_max_stack());
    give(&mut app, id, ItemId::Dirt, 8);
    let mut store = Store::new(kept_by_default);
    let end = play(&mut app, id, &mut store, 20 * 10, |_| {});
    assert_eq!(end, End::Done);
    let player = &map(&app).players[&id];
    assert_eq!(count(player, rock), rock.get_max_stack());
    assert_eq!(count(player, ItemId::Dirt), 0);
}

/// An animal hunted for an item that each one drops, and the item.
fn game() -> (MobKind, ItemId) {
    let sure = |line: &Loot| matches!(line.count, LootCount::Range(least, _) if least > 0);
    MobKind::ALL
        .into_iter()
        .filter(|kind| !kind.is_hostile() && kind.hunt().is_none() && kind.shy().is_none())
        .filter(|kind| !kind.is_tameable())
        .find_map(|kind| {
            let line = kind.loot().iter().find(|line| sure(line))?;
            (line.when == LootWhen::Always).then_some((kind, line.item))
        })
        .expect("an animal that always drops something")
}

/// Puts a `kind` one blow from its death standing at `feet`.
fn weak_animal(app: &mut App, id: u128, kind: MobKind, feet: Vec3) {
    let mut mob = ServerMob::new(kind, feet);
    mob.position.y += mob.height / 2.0;
    mob.damage = mob.max_health() - 1;
    let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
    world_map.mobs.insert(id, mob);
}

/// The bug caught: a hunter that walked off to the next animal before the drops of the one it
/// killed could reach it. It goes to where its prey fell, and holds what it came for.
#[test]
fn a_hunter_goes_to_where_its_prey_fell() {
    let (kind, item) = game();
    let (mut app, id) = world(|_| {});
    weak_animal(&mut app, 1, kind, Vec3::new(-4.5, 1.0, 0.5));
    let mut hunt = Hunt::new(kind, item, 1);
    let end = play(&mut app, id, &mut hunt, 20 * 60, |_| {});
    assert_eq!(end, End::Done, "{}", hunt.progress());
}

/// The bug caught: a hunter that chased for good the nearest animal, which it could not get to.
/// It gives it up, and hunts another, farther off.
#[test]
fn a_hunter_leaves_an_animal_it_cannot_reach_for_another() {
    let (kind, item) = game();
    // a ledge past a chasm nothing crosses: no block held to bridge it, no rock to dig
    let (mut app, id) = world(|chunks| {
        chunks.fill_box(
            IVec3::new(-24, -24, -24),
            IVec3::new(24, 0, 24),
            BlockId::Bedrock,
        );
        for x in 4..=14 {
            for y in -24..=0 {
                for z in -24..=24 {
                    chunks.remove_block(IVec3::new(x, y, z));
                }
            }
        }
    });
    weak_animal(&mut app, 1, kind, Vec3::new(16.5, 1.0, 0.5));
    weak_animal(&mut app, 2, kind, Vec3::new(-20.5, 1.0, 0.5));
    let mut hunt = Hunt::new(kind, item, 1);
    let end = play(&mut app, id, &mut hunt, 20 * 120, |_| {});
    assert_eq!(end, End::Done, "{}", hunt.progress());
    assert!(map(&app).mobs.contains_key(&1));
}

/// The bug caught: a shelter left open on a side, or a body walled in for good. Sheltering
/// closes every side and the roof around the body, then opens a way out.
#[test]
fn a_shelter_closes_around_the_body_then_opens_a_way_out() {
    let (mut app, id) = world(|_| {});
    // what broken rock gives, which a digger always has
    let (_, filler, _) = BlockId::Stone.get_drop_table()[0];
    give(&mut app, id, filler, 16);
    give(&mut app, id, stone_pickaxe(), 1);
    let wait = 40;
    let mut shelter = Shelter::new(wait);
    let mut closed_at = None;
    let mut tick = 0;
    let end = play(&mut app, id, &mut shelter, 20 * 60, |world_map| {
        tick += 1;
        let player = &world_map.players[&id];
        let here = feet_cell(player);
        let walls = super::ACROSS
            .iter()
            .flat_map(|side| [here + *side, here + *side + IVec3::Y])
            .chain([here + IVec3::Y * 2]);
        if closed_at.is_none()
            && walls
                .into_iter()
                .all(|cell| is_solid(&world_map.chunks, cell))
        {
            closed_at = Some(tick);
        }
    });
    assert_eq!(end, End::Done, "{}", shelter.progress());
    assert!(closed_at.is_some(), "the shelter was never closed");
    let here = feet_of(&app, id);
    // a way out: a side open at the feet and the head, or a step up open over it
    let chunks = &map(&app).chunks;
    let clear = |cells: [IVec3; 2]| cells.iter().all(|cell| !is_solid(chunks, *cell));
    let open = super::ACROSS.iter().any(|side| {
        clear([here + *side, here + *side + IVec3::Y])
            || clear([here + *side + IVec3::Y, here + *side + IVec3::Y * 2])
    });
    assert!(open, "no way out");
}

/// The bug caught: the weapon chosen by the damage of one blow, so that a heavy axe that strikes
/// hard and slowly was taken over a quick blade that deals more in a second, and a pack wore
/// the body down. Of two items held, the one that deals more in a second is the weapon.
#[test]
fn the_weapon_is_the_item_that_deals_the_most_in_a_second() {
    use super::{damage_per_second, weapon};
    let weapons: Vec<ItemId> = ItemId::all()
        .filter(|item| item.get_max_stack() == 1 && item.attack_damage() > 1)
        .collect();
    // a pair where the hardest blow is not the most in a second
    let (slower, quicker) = weapons
        .iter()
        .flat_map(|a| weapons.iter().map(move |b| (*a, *b)))
        .find(|(a, b)| {
            a.attack_damage() > b.attack_damage() && damage_per_second(*a) < damage_per_second(*b)
        })
        .expect("a heavy weapon slower than a lighter one");
    let (mut app, id) = world(|_| {});
    give(&mut app, id, slower, 1);
    give(&mut app, id, quicker, 1);
    let player = &map(&app).players[&id];
    let slot = weapon(player).expect("a weapon is held");
    assert_eq!(
        player.inventory.inner[&slot].item_id,
        quicker,
        "{} ({} a second) was taken over {} ({} a second)",
        slower.name(),
        damage_per_second(slower),
        quicker.name(),
        damage_per_second(quicker)
    );
}

/// The bug caught: a body on an islet with no tree in sight walked about into the sea, waded on
/// its bottom out of air, fought the Drowner that hunts there with its bare hands, and died. With
/// a Drowner in the strait, it swims at the surface to the wooded coast across, away from the
/// Drowner, and fells a tree there, alive.
#[test]
fn a_body_on_an_islet_swims_to_the_wooded_coast_and_lives_through_the_drowner() {
    use shared::world::{MobKind, MobTarget, ServerMob};
    let (log, leaves, item) = a_tree();
    let mut chunks =
        ChunkMap::with_loaded_region(IVec3::new(-48, -32, -176), IVec3::new(47, 31, 31));
    chunks.fill_box(
        IVec3::new(-40, -24, -168),
        IVec3::new(40, -9, 24),
        BlockId::Stone,
    );
    chunks.fill_box(
        IVec3::new(-40, -8, -168),
        IVec3::new(40, 0, 24),
        BlockId::Water,
    );
    // the islet, and the coast past a strait too wide to wade across on one breath, its tree
    // out of sight from the islet
    chunks.fill_box(IVec3::new(-2, -8, -2), IVec3::new(2, 0, 2), BlockId::Sand);
    chunks.fill_box(
        IVec3::new(-40, -8, -168),
        IVec3::new(40, 0, -140),
        BlockId::Stone,
    );
    let trunk = IVec3::new(0, 1, -144);
    chunks.fill_box(trunk, trunk + IVec3::Y * 3, log);
    chunks.fill_box(
        trunk + IVec3::new(-1, 4, -1),
        trunk + IVec3::new(1, 4, 1),
        leaves,
    );
    chunks.take_changed_blocks();
    let mut world_map = ServerWorldMap {
        name: "islet".into(),
        chunks,
        game_mode: GameMode::Survival,
        difficulty: Difficulty::Normal,
        ..Default::default()
    };
    let id = bots::spawn(&mut world_map, "Claude", Vec3::new(0.5, 1.0, 0.5)).expect("a bot");
    world_map.bots.set_style(id, BotStyle::exact());
    let mut drowner = ServerMob::new(MobKind::Drowner, Vec3::new(0.5, -6.0, -40.5));
    drowner.target = MobTarget::Player(id);
    world_map.mobs.insert(1, drowner);
    let mut app = tick_app(world_map, NOON);
    // no other hostile comes
    app.insert_resource(shared::world::WorldRules {
        mob_spawning: false,
        ..Default::default()
    });
    let mut brain = crate::agent::brain::Brain::default();
    brain.push_back(Box::new(Gather::new(log, item, 2)));
    let mut died = false;
    let end = play_brain(&mut app, id, &mut brain, 20 * 240, |world_map| {
        died |= world_map.players[&id].is_dead();
    });
    let player = &map(&app).players[&id];
    assert!(!died, "the body died (health {})", player.health);
    assert_eq!(end, End::Done, "at {}", feet_cell(player));
    assert!(count(player, item) >= 2);
}

/// The bug caught: a field tilled and left bare, a ripe crop left standing, or a cell reaped and
/// not planted again. A body with a hoe and a few seeds tills a field on the grass by water,
/// plants it, reaps it once ripe (ripened here by hand, not by the luck of the random ticks)
/// until it holds what it wanted, and leaves its field planted again.
#[test]
fn tilled_soil_gets_planted_and_a_ripe_crop_is_reaped() {
    use super::farm::Farm;
    use crate::agent::brain::planner::crops;
    let crop = crops().into_iter().next().expect("the content has a crop");
    let hoe = ItemId::all()
        .filter(|item| {
            item.tool()
                .is_some_and(|tool| tool.kind == shared::world::ToolKind::Hoe)
        })
        .min_by_key(|item| item.tool().map(|tool| tool.tier.mining_level()))
        .expect("a hoe");
    let (_, item, _) = crop.ripe.get_drop_table()[0];
    let (mut app, id) = world(|chunks| {
        chunks.fill_box(IVec3::new(-5, 0, -5), IVec3::new(5, 0, 5), BlockId::Grass);
        chunks.fill_box(IVec3::new(3, 0, 0), IVec3::new(3, 0, 0), BlockId::Water);
    });
    give(&mut app, id, hoe, 1);
    give(&mut app, id, crop.seed, 2);
    let held = count(&map(&app).players[&id], item);
    let wanted = 4;
    let mut farm = Farm::new(crop.ripe, crop.seed, item, wanted, 2);
    let mut end = End::TimedOut;
    for _ in 0..20 * 120 {
        end = play(&mut app, id, &mut farm, 1, |_| {});
        if end != End::TimedOut {
            break;
        }
        // what was planted ripens at once
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        let planted: Vec<IVec3> = (-6..=6)
            .flat_map(|x| (-6..=6).map(move |z| IVec3::new(x, 1, z)))
            .filter(|cell| {
                block_at(&world_map.chunks, *cell)
                    .is_some_and(|block| shared::world::growth::next_stage(block).is_some())
            })
            .collect();
        for cell in planted {
            world_map.chunks.fill_box(cell, cell, crop.ripe);
        }
    }
    assert_eq!(end, End::Done, "{}", farm.progress());
    let world_map = map(&app);
    assert!(count(&world_map.players[&id], item) >= held + wanted);
    let replanted = (-6..=6)
        .flat_map(|x| (-6..=6).map(move |z| IVec3::new(x, 0, z)))
        .any(|cell| {
            block_at(&world_map.chunks, cell) == Some(BlockId::TilledSoil)
                && block_at(&world_map.chunks, cell + IVec3::Y)
                    .is_some_and(|block| block == crop.sprout || block == crop.ripe)
        });
    assert!(replanted, "the field was left bare");
}

/// The bug caught: a body that struck the animals it was to breed, fed only one of a pair, or
/// fed one again and again. With two adults of a kind that breeds beside it and their food in
/// hand, a body feeds both and a young one is born.
#[test]
fn two_fed_adults_give_a_young_one() {
    use super::breed::Breed;
    use shared::world::{MobKind, ServerMob};
    // a kind that breeds with its own, and a food it eats, from the data
    let (kind, food) = MobKind::ALL
        .into_iter()
        .filter(|kind| {
            !kind.is_hostile()
                && !kind.is_tameable()
                && kind.hunt().is_none()
                && kind.shy().is_none()
                && content()
                    .biomes
                    .iter()
                    .any(|biome| biome.herds.iter().any(|herd| herd.kind == *kind))
                && crate::mob::breeding::young_kind(*kind, *kind) == Some(*kind)
        })
        .find_map(|kind| {
            ItemId::all()
                .find(|item| kind.eats(*item))
                .map(|food| (kind, food))
        })
        .expect("an animal that breeds and its food");
    let (mut app, id) = world(|_| {});
    give(&mut app, id, food, 8);
    {
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        for (n, x) in [3.5_f32, 4.5].into_iter().enumerate() {
            let mut mob = ServerMob::new(kind, Vec3::new(x, 1.0, 2.5));
            mob.position.y += mob.height / 2.0;
            world_map.mobs.insert(n as u128 + 1, mob);
        }
    }
    let mut breed = Breed::new(kind, food, 1);
    let end = play(&mut app, id, &mut breed, 20 * 120, |_| {});
    assert_eq!(end, End::Done, "{}", breed.progress());
    let world_map = map(&app);
    assert!(world_map
        .mobs
        .values()
        .any(|mob| mob.kind == kind && mob.is_young()));
    assert!(
        world_map
            .mobs
            .values()
            .filter(|mob| mob.kind == kind)
            .all(|mob| mob.damage == 0),
        "an animal was struck"
    );
}

/// The bug caught: a body that could not trade (the offers of a villager are taken on the screen
/// of a client, which a body has none of), or one paid without its goods. A body holding what an
/// offer of a villager beside it costs takes it: it holds the goods, and paid their cost.
#[test]
fn a_trade_asked_by_a_body_gives_the_goods_and_takes_the_cost() {
    use super::trade::Trade;
    use shared::world::trade::{offers, Goods};
    use shared::world::{MobKind, ServerMob};
    // an offer of the first level that gives an item, from the data
    let (kind, index, offer) = MobKind::ALL
        .into_iter()
        .filter(|kind| kind.is_villager())
        .find_map(|kind| {
            offers(kind)
                .iter()
                .enumerate()
                .find(|(_, offer)| {
                    offer.level <= shared::world::Villager::default().level()
                        && matches!(offer.goods, Goods::Items(..))
                })
                .map(|(index, offer)| (kind, index as u8, *offer))
        })
        .expect("a villager sells an item from the first level");
    let Goods::Items(goods, _) = offer.goods else {
        unreachable!()
    };
    let (cost, price) = offer.cost;
    let (mut app, id) = world(|_| {});
    give(&mut app, id, cost, price);
    {
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        let mut villager = ServerMob::new(kind, Vec3::new(2.5, 1.0, 0.5));
        villager.position.y += villager.height / 2.0;
        world_map.mobs.insert(1, villager);
    }
    let before = count(&map(&app).players[&id], goods);
    let mut trade = Trade::new(kind, index, 1);
    let end = play(&mut app, id, &mut trade, 20 * 30, |_| {});
    assert_eq!(end, End::Done, "{}", trade.progress());
    let player = &map(&app).players[&id];
    assert!(count(player, goods) > before, "the goods are held");
    if goods != cost {
        assert!(count(player, cost) < price, "the cost was paid");
    }
}

/// The bug caught: a body that made or found armour and a shield kept them in its bag and
/// fought without them. With nothing else to do, it puts on each piece, the stronger of two of
/// one slot, and takes the shield in its off hand.
#[test]
fn a_body_puts_on_the_best_armour_it_holds_and_its_shield() {
    let (mut app, id) = world(|_| {});
    let helmets: Vec<ItemId> = ItemId::all()
        .filter(|item| {
            item.armour()
                .is_some_and(|armour| armour.piece == shared::players::armour::ArmourPiece::Helmet)
        })
        .collect();
    let weakest = *helmets
        .iter()
        .min_by_key(|item| item.armour().map(|armour| armour.points()))
        .expect("a helmet");
    let strongest = *helmets
        .iter()
        .max_by_key(|item| item.armour().map(|armour| armour.points()))
        .expect("a helmet");
    assert_ne!(
        weakest.armour().map(|armour| armour.points()),
        strongest.armour().map(|armour| armour.points())
    );
    give(&mut app, id, weakest, 1);
    give(&mut app, id, strongest, 1);
    give(&mut app, id, ItemId::Shield, 1);
    // a task under way: the body dresses between its steps
    give(&mut app, id, stone_pickaxe(), 1);
    let mut brain = crate::agent::brain::Brain::default();
    brain.push_back(Box::new(Staircase::new(feet_of(&app, id).y - 6)));
    play_brain(&mut app, id, &mut brain, 20 * 10, |_| {});
    let player = &map(&app).players[&id];
    let worn = player.inventory.worn().0;
    assert!(worn.contains(&Some(strongest)), "worn: {worn:?}");
    assert!(
        player
            .inventory
            .inner
            .get(&shared::players::inventory::OFFHAND_SLOT)
            .is_some_and(|stack| stack.item_id == ItemId::Shield),
        "no shield in the off hand"
    );
}
