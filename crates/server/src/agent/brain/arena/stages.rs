//! The stages of the route to the Ember Mother (`assets/codex/guides/progression.fr.md`), each a
//! challenge from a saved state: the body starts with what the stages before it gave, where they
//! leave it, and plays the goals that end its stage. A stage that fails tells where the route
//! breaks; `finish` plays them all in one world from nothing.
//!
//! Every item, tool and height is read from the content: the pickaxe that harvests an ore, the
//! heights of the depth tiers, the lair of the world.

use bevy::math::IVec3;
use shared::world::depths::{DepthTier, Underground};
use shared::world::mobs::MobKind;
use shared::world::{BlockId, ItemId, ToolKind};
use shared::DAY_DURATION_IN_TICKS;

use super::super::planner::Goal;
use super::{kit, lair_of, run, tool_for, Height, Outcome, Saved, Spot, SEED};
use crate::world::data::ServerWorldMap;

/// A stage of the route.
pub(super) struct Stage {
    pub name: &'static str,
    /// What the body holds and where it stands when the stage begins.
    pub saved: fn() -> Saved,
    /// The goals that end it, in order; none where no goal of the brain plays it yet.
    pub goals: fn() -> Vec<Goal>,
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
        (ItemId::FireResistancePotion, 2),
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
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "depths",
        saved: || Saved::at(Spot::Origin).holding(kit(iron_pickaxe())),
        goals: || vec![Goal::ReachY(top_of(DepthTier::Furnace) - 1)],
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
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "potions",
        saved: || {
            let mut kit = kit(iron_pickaxe());
            kit.push((ItemId::DepthsCompass, 1));
            Saved::at(Spot::Origin)
                .holding(kit)
                .height(Height::Pocket(top_of(DepthTier::Depths)))
        },
        goals: || {
            vec![Goal::Have {
                item: ItemId::FireResistancePotion,
                count: 2,
            }]
        },
        most: DAY_DURATION_IN_TICKS,
    },
    Stage {
        name: "lair",
        // far enough off the lair to have to look for it, in the Depths
        saved: || {
            Saved::at(Spot::Lair { off: (-96, 0) })
                .holding(ready_for_the_lair())
                .height(Height::Pocket(top_of(DepthTier::Depths) - 20))
        },
        // no goal walks to a place, or follows the compass
        goals: Vec::new,
        most: DAY_DURATION_IN_TICKS,
    },
];

/// The boss, after the stages: ready on the ground of her lair, off its island.
pub(super) const BOSS: Stage = Stage {
    name: "boss",
    saved: || {
        Saved::at(Spot::Lair {
            off: (shared::world::lair::RADIUS - 6, 0),
        })
        .holding(ready_for_the_lair())
    },
    goals: || vec![Goal::Kill(MobKind::EmberMother)],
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

/// Plays the stage `name` from its saved state.
fn play(name: &str) -> (Outcome, bevy::prelude::App, shared::messages::PlayerId) {
    let stage = stage(name);
    run(stage.name, &(stage.saved)(), &(stage.goals)(), stage.most)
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

/// The bug caught: a body with the tools of stone that never alloys bronze (copper and tin
/// mined, smelted, mixed in the grid).
#[test]
#[ignore = "defect: the tin is looked for in branches that find none, and a spare stone pickaxe is made from logs looked for underground"]
fn arena_stage_bronze_alloys_bronze() {
    let (outcome, ..) = play("bronze");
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

/// The bug caught: a body with the iron tools at the surface that never gets down to the
/// Furnace, the tier of the diamond and of the lair.
#[test]
#[ignore = "defect: a spare iron pickaxe is made from logs looked for underground, and the body is stuck there"]
fn arena_stage_depths_goes_down_to_the_furnace() {
    let (outcome, ..) = play("depths");
    assert!(outcome.reached, "not down to the Furnace");
}

/// The bug caught: a body with the iron tools in the Depths that never finds a diamond.
#[test]
#[ignore = "defect: diamonds are looked for in branches at the top of the Depths, from the heights of a shallow world, and a spare pickaxe from logs underground"]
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
#[ignore = "defect: no skill brews at an alembic, the planner has no way to a potion"]
fn arena_stage_potions_brews_two_potions_of_fire_resistance() {
    let (outcome, ..) = play("potions");
    assert!(outcome.reached, "no potions of fire resistance");
}

/// The bug caught: a body holding the compass of the depths that never finds the lair.
#[test]
#[ignore = "defect: no goal walks to a place or follows the compass of the depths"]
fn arena_stage_lair_follows_the_compass_into_the_lair() {
    let stage = stage("lair");
    let (_, app, id) = run(stage.name, &(stage.saved)(), &(stage.goals)(), stage.most);
    let world_map = app.world().resource::<ServerWorldMap>();
    assert!(in_the_lair(world_map, id), "not in the lair");
}

/// The bug caught: a body ready in front of the Ember Mother that does not beat her.
#[test]
#[ignore = "defect: no skill fights the Ember Mother (her phases, the Cinderlings, the causeway)"]
fn arena_stage_boss_beats_the_ember_mother() {
    let (outcome, app, id) = play("boss");
    let world_map = app.world().resource::<ServerWorldMap>();
    assert!(outcome.reached, "the Ember Mother lives");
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
