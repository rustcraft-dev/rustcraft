//! The tests of the skills, in small worlds built for them: a server of a tick (`tick_app`), a
//! bot played exactly, and a skill driving it as a brain would.

use std::collections::HashSet;

use bevy::math::{IVec3, Vec3};
use bevy::prelude::App;
use shared::content::content;
use shared::messages::PlayerId;
use shared::players::game_mode::GameMode;
use shared::players::hunger::MAX_FOOD;
use shared::world::hostiles::Difficulty;
use shared::world::{BlockId, ChunkMap, ItemId, ItemStack, ItemType};

use super::craft::{Craft, Smelt};
use super::gather::Gather;
use super::home::Shelter;
use super::hunt::Eat;
use super::stairs::{BranchMine, Staircase};
use super::{block_at, count, feet_cell, is_solid};
use crate::agent::brain::memory::WorldMemory;
use crate::agent::brain::planner::{plan, Goal, PlanState, PlanStep};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::{self, BotStyle};
use crate::init::ServerTime;
use crate::testing::tick_app;
use crate::world::data::ServerWorldMap;

/// The middle of the day: the night is the first half of the cycle.
pub(crate) const NOON: u64 = shared::DAY_DURATION_IN_TICKS * 3 / 4;

/// Rock from y -24 to 0 over x, z in -24..24, the air above loaded, in survival with no hostile;
/// a bot standing at the origin; and `build` done to the world first.
fn world(build: impl FnOnce(&mut ChunkMap)) -> (App, PlayerId) {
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
        player.inventory.add_item_to_inventory(ItemStack {
            item_id: item,
            item_type: item.get_default_type(),
            nb: stack,
        });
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
    let memory = WorldMemory::default();
    for now in 0..u64::from(most) {
        watch(map(app));
        let step = {
            let world_map = map(app);
            let ctx = SkillCtx {
                world_map,
                id,
                memory: &memory,
                now,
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
                Step::Done => return End::Done,
                Step::Failed(why) => return End::Failed(why),
            }
        }
        app.world_mut().resource_mut::<ServerTime>().0 += 1;
        app.update();
    }
    End::TimedOut
}

/// A tool that harvests stone, the lowest that does, from the data.
pub(crate) fn stone_pickaxe() -> ItemId {
    let required = BlockId::Stone.get_required_tool();
    ItemId::all()
        .filter(|item| item.tool().is_some())
        .filter(|item| {
            required
                .is_none_or(|required| crate::agent::brain::planner::tool_reaches(*item, required))
        })
        .min_by_key(|item| item.tool().map(|tool| tool.tier.mining_level()))
        .expect("a tool harvests stone")
}

pub(crate) fn feet_of(app: &App, id: PlayerId) -> IVec3 {
    feet_cell(&map(app).players[&id])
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
fn a_pickaxe_from_logs(app: &App, id: PlayerId) -> (ItemId, Vec<PlanStep>) {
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
    let (_, _, log_item) = a_tree();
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
    let pickaxe = ItemId::all()
        .find(|item| {
            let furnace = match ItemId::Furnace.get_default_type() {
                ItemType::Block(block) => block,
                _ => return false,
            };
            furnace
                .get_required_tool()
                .is_none_or(|required| crate::agent::brain::planner::tool_reaches(*item, required))
                && item.tool().is_some()
        })
        .expect("a tool breaks a furnace");
    give(&mut app, id, pickaxe, 1);
    let _ = log_item;
    let mut smelt = Smelt::new(input, output, smelted, fuel, fuel_count);
    let end = play(&mut app, id, &mut smelt, 20 * 120, |_| {});
    assert_eq!(end, End::Done, "{}", smelt.progress());
    let player = &map(&app).players[&id];
    assert!(count(player, output) >= smelted, "what it made is held");
    assert!(count(player, fuel) >= spare, "the spare fuel was not burnt");
}

/// The bug caught: a body that held food and stayed hungry. A meal raises the food of a hungry
/// body that holds some.
#[test]
fn a_meal_feeds_a_hungry_body() {
    let food = ItemId::all()
        .filter(|item| item.food_effect().is_none() && item.eaten_remains().is_none())
        .find(|item| item.food_value().is_some_and(|(food, _)| food > 0))
        .expect("a plain food");
    let (mut app, id) = world(|_| {});
    give(&mut app, id, food, 8);
    {
        let mut world_map = app.world_mut().resource_mut::<ServerWorldMap>();
        world_map.players.get_mut(&id).unwrap().food = MAX_FOOD / 4;
    }
    let mut meal = Eat::new();
    let end = play(&mut app, id, &mut meal, 20 * 60, |_| {});
    assert_eq!(end, End::Done);
    assert!(map(&app).players[&id].food > MAX_FOOD / 4);
}

/// The bug caught: a miner that walked past the ores in the walls of its corridor. Mining in
/// branches underground, a body takes an ore it sees in a wall.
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
    });
    let pickaxe = ItemId::all()
        .find(|item| {
            crate::agent::brain::planner::tool_reaches(*item, ore.get_required_tool().unwrap())
        })
        .expect("a pickaxe");
    give(&mut app, id, pickaxe, 1);
    let mut mine = BranchMine::new(1, IVec3::X, Some((item, 1)));
    let end = play(&mut app, id, &mut mine, 20 * 240, |_| {});
    assert_eq!(end, End::Done, "{}", mine.progress());
    assert!(count(&map(&app).players[&id], item) >= 1);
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
    // a pair where the hardest blow is not the most in a second, if the content has one; else
    // any two that differ
    let pair = weapons
        .iter()
        .flat_map(|a| weapons.iter().map(move |b| (*a, *b)))
        .find(|(a, b)| {
            a.attack_damage() > b.attack_damage() && damage_per_second(*a) < damage_per_second(*b)
        })
        .or_else(|| {
            weapons
                .iter()
                .flat_map(|a| weapons.iter().map(move |b| (*a, *b)))
                .find(|(a, b)| damage_per_second(*a) < damage_per_second(*b))
        });
    let Some((slower, quicker)) = pair else {
        return;
    };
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
