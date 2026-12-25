//! The stages of the route to the Ember Mother (`assets/codex/guides/progression.fr.md`), each a
//! challenge from a saved state: the body starts with what the stages before it gave, where they
//! leave it, and plays the goals that end its stage. A stage that fails tells where the route
//! breaks; `finish` plays them all in one world from nothing.
//!
//! Every item, tool and height is read from the content: the pickaxe that harvests an ore, the
//! heights of the depth tiers, the lair of the world.

use bevy::math::IVec3;
use shared::world::depths::{DepthTier, Underground};
use shared::world::hostiles::Difficulty;
use shared::world::{BlockId, ItemId, ToolKind};
use shared::DAY_DURATION_IN_TICKS;

use super::super::goal::finish::POTIONS;
use super::super::planner::Goal;
use super::super::skill::Skill;
use super::super::skills::boss::FightTheMother;
use super::super::skills::lair::{at_door, ToTheLair, DOOR};
use super::{kit, lair_of, play_skill, run, tool_for, Height, Outcome, Saved, Spot, NOON, SEED};
use crate::world::data::ServerWorldMap;

/// A stage of the route.
pub(super) struct Stage {
    pub name: &'static str,
    /// What the body holds and where it stands when the stage begins.
    pub saved: fn() -> Saved,
    /// The goals that end it, in order.
    pub goals: fn() -> Vec<Goal>,
    /// The skill that ends it past its goals, as the goal `finish` plays it.
    pub skill: Option<fn() -> Box<dyn Skill>>,
    /// The most ticks each goal is given.
    pub most: u64,
}

/// The first pickaxe: the one that harvests stone.
fn wooden_pickaxe() -> ItemId {
    tool_for(ToolKind::Pickaxe, BlockId::Stone)
}

/// The pickaxe that harvests iron: of stone.
fn stone_pickaxe() -> ItemId {
    tool_for(ToolKind::Pickaxe, BlockId::IronOre)
}

/// The pickaxe that harvests diamond: of iron.
fn iron_pickaxe() -> ItemId {
    tool_for(ToolKind::Pickaxe, BlockId::DiamondOre)
}

fn diamond() -> ItemId {
    BlockId::DiamondOre.get_drop_table()[0].1
}

/// The height under which the cells are in `tier`, in a new world.
fn top_of(tier: DepthTier) -> i32 {
    Underground::Deep.top(tier)
}

/// What the stages before the lair gave: the iron kit, a diamond, gold, the compass, potions.
fn ready_for_the_lair() -> Vec<(ItemId, u32)> {
    let mut kit = kit(iron_pickaxe());
    kit.extend([
        (ItemId::DepthsCompass, 1),
        (ItemId::FireResistancePotion, POTIONS),
        (ItemId::IronHelmet, 1),
        (ItemId::IronChestplate, 1),
        (ItemId::IronLeggings, 1),
        (ItemId::IronBoots, 1),
        (ItemId::Shield, 1),
    ]);
    kit
}

/// The nine stages of the route, in order (the iron is cut in two: the pickaxe, then the rest of
/// the gear).
pub(super) const STAGES: [Stage; 10] = [
    Stage {
        name: "wood",
        saved: || Saved::at(Spot::Origin),
        goals: || {
            vec![Goal::Have {
                item: wooden_pickaxe(),
                count: 1,
            }]
        },
        skill: None,
        most: DAY_DURATION_IN_TICKS / 2,
    },
    Stage {
        name: "stone",
        saved: || {
            Saved::at(Spot::Origin).holding(vec![(wooden_pickaxe(), 1), (ItemId::CraftingTable, 1)])
        },
        goals: || {
            vec![
                Goal::Have {
                    item: stone_pickaxe(),
                    count: 1,
                },
                Goal::Have {
                    item: ItemId::Furnace,
                    count: 1,
                },
            ]
        },
        skill: None,
        most: DAY_DURATION_IN_TICKS / 2,
    },
    Stage {
        name: "bronze",
        saved: || Saved::at(Spot::Origin).holding(kit(stone_pickaxe())),
        goals: || {
            vec![Goal::Have {
                item: ItemId::BronzeIngot,
                count: 1,
            }]
        },
        skill: None,
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "iron",
        saved: || Saved::at(Spot::Origin).holding(kit(stone_pickaxe())),
        goals: || {
            vec![Goal::Have {
                item: iron_pickaxe(),
                count: 1,
            }]
        },
        skill: None,
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "iron-gear",
        saved: || {
            let mut kit = kit(stone_pickaxe());
            kit.push((iron_pickaxe(), 1));
            Saved::at(Spot::Origin).holding(kit)
        },
        goals: || {
            [
                ItemId::IronHelmet,
                ItemId::IronChestplate,
                ItemId::IronLeggings,
                ItemId::IronBoots,
                ItemId::Shield,
                ItemId::Bucket,
            ]
            .into_iter()
            .map(|item| Goal::Have { item, count: 1 })
            .collect()
        },
        skill: None,
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "depths",
        saved: || Saved::at(Spot::Origin).holding(kit(iron_pickaxe())),
        goals: || vec![Goal::ReachY(top_of(DepthTier::Furnace) - 1)],
        skill: None,
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "diamond",
        saved: || {
            Saved::at(Spot::Origin)
                .holding(kit(iron_pickaxe()))
                .height(Height::Pocket(top_of(DepthTier::Depths)))
        },
        goals: || {
            vec![Goal::Have {
                item: diamond(),
                count: 1,
            }]
        },
        skill: None,
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "compass",
        saved: || {
            let mut kit = kit(iron_pickaxe());
            kit.push((diamond(), 1));
            Saved::at(Spot::Origin)
                .holding(kit)
                .height(Height::Pocket(top_of(DepthTier::Depths)))
        },
        goals: || {
            vec![Goal::Have {
                item: ItemId::DepthsCompass,
                count: 1,
            }]
        },
        skill: None,
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "potions",
        saved: || {
            // the iron stages leave ingots and sticks over: a worn pickaxe is made again there
            let mut kit = kit(iron_pickaxe());
            kit.extend([
                (ItemId::DepthsCompass, 1),
                (ItemId::IronIngot, 3),
                (ItemId::Stick, 2),
            ]);
            Saved::at(Spot::Origin)
                .holding(kit)
                .height(Height::Pocket(top_of(DepthTier::Depths)))
        },
        goals: || {
            vec![Goal::Have {
                item: ItemId::FireResistancePotion,
                count: POTIONS,
            }]
        },
        skill: None,
        // up to the sand and the water, down to the magma of the lava: two days
        most: DAY_DURATION_IN_TICKS * 2,
    },
    Stage {
        name: "lair",
        // far enough off the lair to have to look for it, in the Depths
        saved: || {
            Saved::at(Spot::Lair { off: (-96, 0) })
                .holding(ready_for_the_lair())
                .height(Height::Pocket(top_of(DepthTier::Depths) - 20))
        },
        goals: Vec::new,
        skill: Some(|| Box::new(ToTheLair::new())),
        most: DAY_DURATION_IN_TICKS,
    },
];

/// The boss, after the stages: ready at the door of her lair, in a pocket at the height of its
/// ground outside its walls, as the stage of the lair leaves the body.
pub(super) const BOSS: Stage = Stage {
    name: "boss",
    saved: || {
        Saved::at(Spot::Lair {
            off: (shared::world::lair::REACH + DOOR as i32, 0),
        })
        .holding(ready_for_the_lair())
        .height(Height::Pocket(Underground::Deep.lava_level() + 1))
    },
    goals: Vec::new,
    skill: Some(|| Box::new(FightTheMother::default())),
    most: DAY_DURATION_IN_TICKS / 2,
};

/// The stage named `name`.
fn stage(name: &str) -> &'static Stage {
    STAGES
        .iter()
        .chain([&BOSS])
        .find(|stage| stage.name == name)
        .expect("a stage of that name")
}

/// Plays the stage `name` from its saved state: its goals, then its skill.
fn play(name: &str) -> (Outcome, bevy::prelude::App, shared::messages::PlayerId) {
    let stage = stage(name);
    play_from(stage, (stage.saved)())
}

/// Plays `stage` from `saved`: its goals, then its skill.
fn play_from(
    stage: &Stage,
    saved: Saved,
) -> (Outcome, bevy::prelude::App, shared::messages::PlayerId) {
    let (mut outcome, mut app, id) = run(stage.name, &saved, &(stage.goals)(), stage.most);
    if let Some(skill) = stage.skill {
        if outcome.reached {
            play_skill(stage.name, &mut app, id, skill(), stage.most, &mut outcome);
        }
    }
    (outcome, app, id)
}

/// Whether the body of `id` stands in the lair of the world of the arena.
fn in_the_lair(world_map: &ServerWorldMap, id: shared::messages::PlayerId) -> bool {
    let centre = lair_of(SEED);
    world_map
        .players
        .get(&id)
        .is_some_and(|player| shared::world::lair::holds(centre, player.position))
}

/// The bug caught: a body given an empty inventory in the woods that never makes its first
/// pickaxe (logs, planks, a table, sticks).
#[test]
fn arena_stage_wood_makes_the_first_pickaxe() {
    let (outcome, ..) = play("wood");
    assert!(outcome.reached, "no first pickaxe");
}

/// The bug caught: a body with a wooden pickaxe that never makes the tools of stone and the
/// furnace (the stone mined with what it holds, the table it holds laid down).
#[test]
fn arena_stage_stone_makes_the_stone_pickaxe_and_a_furnace() {
    let (outcome, ..) = play("stone");
    assert!(outcome.reached, "no stone pickaxe or furnace");
}

/// The bug caught (17/12): a body with the tools of stone that never alloyed bronze (copper and
/// tin mined, smelted, mixed in the grid): its pickaxe worn out underground, it looked for logs
/// in the rock for a spare, or was left with none to climb back up. With no hostile about, which
/// spawn at random: one that kills the body takes all it holds, and the rest of the day is too
/// short to start again from nothing (`arena_finish_the_game_from_nothing` plays it with them).
#[test]
fn arena_stage_bronze_alloys_bronze() {
    let stage = stage("bronze");
    let saved = (stage.saved)().when((Difficulty::Peaceful, NOON));
    let (outcome, ..) = play_from(stage, saved);
    assert!(outcome.reached, "no bronze");
}

/// The bug caught (12/12): a body with the tools of stone at the surface that looked for iron on
/// the ground, or could no longer lay its table, and never made the iron pickaxe.
#[test]
fn arena_stage_iron_makes_the_iron_pickaxe() {
    let (outcome, ..) = play("iron");
    assert!(outcome.reached, "no iron pickaxe");
}

/// The bug caught: a body with an iron pickaxe that never makes the rest of the iron gear the
/// guide asks (the armour, a shield, a bucket).
#[test]
#[ignore = "defect: the iron ore of six pieces is mined in branches too slowly to make them in a day"]
fn arena_stage_iron_gear_makes_the_armour_a_shield_and_a_bucket() {
    let (outcome, ..) = play("iron-gear");
    assert!(outcome.reached, "the iron gear is not whole");
}

/// The bug caught (17/12): a body with the iron tools at the surface that never got down to the
/// Furnace, the tier of the diamond and of the lair: no sticks taken down for a spare pickaxe,
/// and a staircase shut by the water behind the rock, which it neither plugged nor went round.
#[test]
#[ignore = "arena: its outcome varies with the load of the machine (the chunks of the depths come from the generation threads, at a tick that depends on them), run by `just arena stage_depths`"]
fn arena_stage_depths_goes_down_to_the_furnace() {
    let (outcome, ..) = play("depths");
    assert!(outcome.reached, "not down to the Furnace");
}

/// The bug caught (17/12): a body with the iron tools in the Depths that never found a diamond:
/// it looked for them at the heights of a shallow world, or so deep under the band where they
/// are common that its pickaxe wore out on the way down.
#[test]
fn arena_stage_diamond_mines_a_diamond() {
    let (outcome, ..) = play("diamond");
    assert!(outcome.reached, "no diamond");
}

/// The bug caught: a body with a diamond in the Depths that never makes the compass of the
/// depths (the gold mined deeper, smelted, crafted round the diamond).
#[test]
#[ignore = "defect: no gold found in a day of branches at y -18, and a spare pickaxe is made from logs looked for underground"]
fn arena_stage_compass_makes_the_compass_of_the_depths() {
    let (outcome, ..) = play("compass");
    assert!(outcome.reached, "no compass of the depths");
}

/// The bug caught: a body that goes down into the Furnace without the potions of fire
/// resistance the guide asks for (an alembic, its ingredients, the brewing).
#[test]
#[ignore = "defect: the magma of the shore of the lava is gathered (on the second try, once the arena gives the goal again), but its crafting table is lost on the way and the spare iron pickaxe then wanted is made from logs looked for underground: the body wanders the Depths and never brews"]
fn arena_stage_potions_brews_two_potions_of_fire_resistance() {
    let (outcome, ..) = play("potions");
    assert!(outcome.reached, "no potions of fire resistance");
}

/// The bug caught: a body holding the compass of the depths, ready, that never finds the lair,
/// or walks in and wakes her before it means to. It follows the compass down through the rock to
/// the door of the lair, and stops there.
#[test]
#[ignore = "arena: plays a day of the world, run by `just arena stage_`"]
fn arena_stage_lair_follows_the_compass_to_the_door_of_the_lair() {
    let (outcome, app, id) = play("lair");
    let world_map = app.world().resource::<ServerWorldMap>();
    let feet = super::super::skills::feet(&world_map.players[&id]);
    assert!(outcome.reached, "the compass not followed to the lair");
    assert!(at_door(lair_of(SEED), feet), "not at the door of the lair");
}

/// The bug caught: a body ready at the door of the lair that does not beat the Ember Mother
/// (drinks no potion, leaves the lair and lets her heal, or strikes her while she cannot be
/// hurt).
#[test]
#[ignore = "defect: wins few of its fights (2 of the last 9 runs, none of 3 since the rebase on the gear of phase 2): the fury, entered whole, takes 20 health in a few seconds, and on the ring out of her reach her embers eat what comes back; no potion of healing is brewed yet (apples grow only on trees from a sapling)"]
fn arena_stage_boss_beats_the_ember_mother() {
    let (outcome, app, id) = play("boss");
    let world_map = app.world().resource::<ServerWorldMap>();
    assert!(outcome.reached, "the Ember Mother lives");
    assert!(world_map.boss.defeated, "the Ember Mother lives");
    assert!(in_the_lair(world_map, id), "won from outside the lair");
}

/// The saved states of the stages stand where they say: in a world of the arena, on ground or
/// in their pocket, the lair's in the lair's columns. The bug caught: a harness that drops the
/// body in the air, in rock or in lava, so that a stage fails for the harness and not for the
/// brain.
#[test]
#[ignore = "arena: generates the world of every stage, run by `just arena stage_`"]
fn arena_stages_start_on_their_feet() {
    for stage in STAGES.iter().chain([&BOSS]) {
        let saved = (stage.saved)();
        let (app, id) = super::arena(&saved);
        let world_map = app.world().resource::<ServerWorldMap>();
        let player = &world_map.players[&id];
        let feet = super::super::skills::feet_cell(player);
        let chunks = &world_map.chunks;
        assert!(
            super::is_solid(chunks, feet - IVec3::Y),
            "{}: nothing under the feet at {feet}",
            stage.name
        );
        for cell in [feet, feet + IVec3::Y] {
            assert!(
                !super::is_solid(chunks, cell),
                "{}: in rock at {cell}",
                stage.name
            );
            assert_ne!(
                super::super::skills::block_at(chunks, cell),
                Some(BlockId::Lava),
                "{}: in lava at {cell}",
                stage.name
            );
        }
        if let super::Height::Pocket(y) = saved.height {
            assert_eq!(feet.y, y, "{}: not at the height of its pocket", stage.name);
        }
        for (item, count) in &saved.inventory {
            assert!(
                super::super::skills::count(player, *item) >= *count || item.worn_piece().is_some(),
                "{}: {} not held",
                stage.name,
                item.name()
            );
        }
    }
}
