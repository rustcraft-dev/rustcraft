//! The planner: it unrolls a goal ("have a diamond", "reach y 12", "kill a Gnawer") into the
//! steps a body plays one after the other, from the content of the game alone. What makes an
//! item comes from the data: the recipes and whether they need a crafting table, the smelting
//! and the fuels, the blocks whose drop table holds it and the tool their `needs_tool` asks,
//! the heights the ores are scattered at (`shared::world::ores`), the trees and the grounds of
//! the biomes, and what the animals of their herds drop. An item added tomorrow is planned for
//! without a line of code.
//!
//! The search runs backward from the goal. Every item first gets an estimated cost, the cheapest
//! of its sources, found by relaxing every source until nothing gets cheaper (a cycle, such as
//! a block that drops itself, never makes anything cheaper, so it ends). The plan then expands
//! the goal: what the inventory holds is used first, otherwise the cheapest source whose own
//! expansion succeeds; a source that needs an item already being made higher up is a cycle and
//! is left for the next one. The expansion keeps a simulated inventory, so that each step only
//! uses what the steps before it gave, and a tool, once made, serves every step after.
//!
//! The plan is pure: the world changing (a tool broken, a death and the inventory lost, a chest
//! found) is planned again from the new state.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use bevy::math::IVec3;
use shared::content::content;
use shared::players::{game_mode::GameMode, Inventory};
use shared::world::{
    alchemy, depths::Underground, furnace::COOK_TICKS, ores::ores, recipes, BlockId, Ingredient,
    ItemId, LootCount, MobKind, RecipeView, RequiredTool, ToolKind,
};
use shared::MAX_INVENTORY_SLOTS;

use super::memory::{MemoryKind, WorldMemory};

/// The side of the crafting grid of the inventory alone: a recipe larger needs a crafting table.
const POCKET_GRID: u32 = 2;
/// Cost of walking to a block and breaking it, before its hardness.
const BREAK_COST: f32 = 3.0;
/// Extra cost of a block that lies underground at some heights only.
const DEEP_COST: f32 = 4.0;
/// Extra cost per block a range of heights lies under `SURFACE_GUESS`.
const DEPTH_COST: f32 = 0.08;
/// The height the estimates take the surface to be at.
const SURFACE_GUESS: i32 = 64;
/// How much cheaper a block the memory knows the place of is.
const KNOWN_FACTOR: f32 = 0.5;
/// Cost of one round of crafting, and of one item smelted.
const CRAFT_COST: f32 = 1.0;
const SMELT_COST: f32 = 2.0;
/// Cost of filling a vial: walking to the water.
const FILL_COST: f32 = 4.0;
/// Cost of finding and killing an animal.
const HUNT_COST: f32 = 15.0;
/// The share of the cost of a tool or a station each use of it carries in the estimates.
const TOOL_SHARE: f32 = 0.25;
const STATION_SHARE: f32 = 0.125;
/// How deep under the height an ore turns rare it is looked for, in blocks.
const BAND_DEPTH: i32 = 6;
/// Cost of walking one block to a station the memory knows of.
const WALK_COST: f32 = 0.1;
/// How far a body walks to a station it remembers, in blocks, at most.
pub const KNOWN_STATION_REACH: i32 = 64;
/// The most rounds of relaxation of the estimates.
const MOST_ROUNDS: usize = 64;
/// The deepest the expansion goes before it calls the goal a cycle.
const DEEPEST: usize = 48;
/// How far under the surface the body has to be before a step at the surface sends it back up.
const UNDERGROUND: i32 = 4;

/// What a body is asked to reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// Hold `count` of `item`.
    Have { item: ItemId, count: u32 },
    /// Stand at the height `y`.
    ReachY(i32),
    /// Kill a mob of this kind.
    Kill(MobKind),
    /// Hold `count` of `item`, grown in a field (`Source::Farm`) rather than found.
    Farm { item: ItemId, count: u32 },
}

impl fmt::Display for Goal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Goal::Have { item, count } => write!(f, "have {count} {}", item.name()),
            Goal::ReachY(y) => write!(f, "reach y {y}"),
            Goal::Kill(mob) => write!(f, "kill a {}", mob.name()),
            Goal::Farm { item, count } => write!(f, "farm {count} {}", item.name()),
        }
    }
}

/// One step of a plan, which a skill plays.
#[derive(Debug, Clone, PartialEq)]
pub enum PlanStep {
    /// Break blocks of `block` until `count` more of `item` are held: about `breaks` of them.
    /// `tool` is what they must be broken with to drop anything.
    Gather {
        block: BlockId,
        item: ItemId,
        count: u32,
        breaks: u32,
        tool: Option<RequiredTool>,
    },
    /// Kill animals of `mob` until `count` more of `item` are held.
    Hunt {
        mob: MobKind,
        item: ItemId,
        count: u32,
    },
    /// Craft `recipe` `times` times, from `ingredients` (the items chosen for its families),
    /// at a crafting table if `table`.
    Craft {
        recipe: u16,
        item: ItemId,
        times: u32,
        ingredients: Vec<(ItemId, u32)>,
        table: bool,
    },
    /// Smelt `count` of `input` into `output` in a furnace, burning `fuel_count` of `fuel`.
    Smelt {
        input: ItemId,
        output: ItemId,
        count: u32,
        fuel: ItemId,
        fuel_count: u32,
    },
    /// Distil `count` vials of `vial` with one `ingredient` each into `output` in an alembic,
    /// burning `fuel_count` of `fuel` (`shared::world::alchemy`, `skills::brew`).
    Distil {
        vial: ItemId,
        ingredient: ItemId,
        output: ItemId,
        count: u32,
        fuel: ItemId,
        fuel_count: u32,
    },
    /// Fill `count` empty vials at a source of water.
    Fill { count: u32 },
    /// Go to the height `y`: down a staircase, or back up.
    Reach { y: i32 },
    /// Kill a mob of `mob`.
    Kill { mob: MobKind },
    /// Take `count` of `item` from the creative inventory.
    Take { item: ItemId, count: u32 },
    /// Till a field of `cells` cells, plant `seed` there, wait for it to ripen into `ripe` and
    /// reap it (planting again) until `count` more of `item` are held.
    Farm {
        ripe: BlockId,
        seed: ItemId,
        item: ItemId,
        count: u32,
        cells: u32,
    },
}

impl PlanStep {
    /// The step as a short line: "craft 4 oak planks".
    pub fn describe(&self) -> String {
        match self {
            PlanStep::Gather {
                block, item, count, ..
            } => format!(
                "gather {count} {} from {}",
                item.name(),
                block.name().unwrap_or("?")
            ),
            PlanStep::Hunt { mob, item, count } => {
                format!("hunt {} for {count} {}", mob.name(), item.name())
            }
            PlanStep::Craft {
                item, times, table, ..
            } => format!(
                "craft {} x{times}{}",
                item.name(),
                if *table { " at a crafting table" } else { "" }
            ),
            PlanStep::Smelt {
                input,
                output,
                count,
                fuel,
                ..
            } => format!(
                "smelt {count} {} into {} with {}",
                input.name(),
                output.name(),
                fuel.name()
            ),
            PlanStep::Distil {
                ingredient,
                output,
                count,
                ..
            } => format!(
                "distil {count} {} with {} in an alembic",
                output.name(),
                ingredient.name()
            ),
            PlanStep::Fill { count } => format!("fill {count} vials with water"),
            PlanStep::Reach { y } => format!("reach y {y}"),
            PlanStep::Kill { mob } => format!("kill a {}", mob.name()),
            PlanStep::Take { item, count } => format!("take {count} {}", item.name()),
            PlanStep::Farm {
                ripe,
                item,
                count,
                cells,
                ..
            } => format!(
                "farm {count} {} from a field of {cells} {}",
                item.name(),
                ripe.name().unwrap_or("?")
            ),
        }
    }

    /// The item the step gives, if it gives one.
    pub fn gives(&self) -> Option<(ItemId, u32)> {
        match self {
            PlanStep::Gather { item, count, .. }
            | PlanStep::Hunt { item, count, .. }
            | PlanStep::Take { item, count }
            | PlanStep::Farm { item, count, .. } => Some((*item, *count)),
            PlanStep::Craft { recipe, times, .. } => recipe_view(*recipe)
                .map(|recipe| (recipe.output.item_id, recipe.output.nb * *times)),
            PlanStep::Smelt { output, count, .. } | PlanStep::Distil { output, count, .. } => {
                Some((*output, *count))
            }
            PlanStep::Fill { count } => Some((ItemId::WaterVial, *count)),
            PlanStep::Reach { .. } | PlanStep::Kill { .. } => None,
        }
    }
}

/// The recipe of index `index` in the table of the content.
pub fn recipe_view(index: u16) -> Option<RecipeView> {
    recipes().find(|recipe| recipe.index == index)
}

/// Why a goal cannot be planned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// Nothing in the content makes the item: no recipe, no smelting, no block or mob drops it.
    NoSource(ItemId),
    /// Every way to make the item needs the item itself.
    Cycle(ItemId),
    /// The goal asks for nothing the planner knows how to do.
    Unsupported(String),
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::NoSource(item) => write!(
                f,
                "nothing makes {}: no recipe, no smelting, and no block or animal drops it",
                item.name()
            ),
            PlanError::Cycle(item) => write!(
                f,
                "every way to get {} needs {} first",
                item.name(),
                item.name()
            ),
            PlanError::Unsupported(what) => write!(f, "{what}"),
        }
    }
}

/// What the planner starts from: what the body holds and where, and what it knows of the world.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlanState {
    /// The items held, counted together.
    pub inventory: BTreeMap<ItemId, u32>,
    pub game_mode: GameMode,
    /// The height of the body's feet.
    pub y: i32,
    /// The height of the surface where the body is: steps at the surface send it back up.
    pub surface_y: i32,
    /// The blocks the memory knows the place of: cheaper to gather.
    pub known_blocks: BTreeSet<BlockId>,
    /// The blocks the body sees or remembers within reach of where it stands: an ore of them in
    /// its range is mined there, without going down for it.
    pub near_blocks: BTreeSet<BlockId>,
    /// The blocks the body looked for and did not find: not gathered.
    pub missing: BTreeSet<BlockId>,
    /// Whether the body is under a roof of rock, the sky out of sight: a step at the surface
    /// sends it back up even when it is only a little under it.
    pub roofed: bool,
    /// The underground of the world: where its ores lie.
    pub underground: Underground,
    /// The stations the memory knows of, by the item that lays them: how far the nearest
    /// stands, in blocks. One near enough is walked to rather than made.
    pub stations: BTreeMap<ItemId, i32>,
}

impl PlanState {
    /// The state of a body holding `inventory` (its slots, not its crafting grid), its feet at
    /// `y`, in `game_mode`, the surface taken to be where it stands.
    pub fn new(inventory: &Inventory, game_mode: GameMode, y: i32) -> Self {
        let mut held = BTreeMap::new();
        for (slot, stack) in &inventory.inner {
            if *slot < MAX_INVENTORY_SLOTS {
                *held.entry(stack.item_id).or_insert(0) += stack.nb;
            }
        }
        Self {
            inventory: held,
            game_mode,
            y,
            surface_y: y,
            known_blocks: BTreeSet::new(),
            near_blocks: BTreeSet::new(),
            missing: BTreeSet::new(),
            roofed: false,
            underground: Underground::default(),
            stations: BTreeMap::new(),
        }
    }

    /// Adds the stations the memory knows of within `KNOWN_STATION_REACH` of `feet`.
    pub fn with_stations(mut self, memory: &WorldMemory, feet: IVec3) -> Self {
        for thing in memory.near(Some(MemoryKind::Station), feet, KNOWN_STATION_REACH as f32) {
            let Some(item) = content()
                .block_named(&thing.what)
                .and_then(|block| block.picked_item())
            else {
                continue;
            };
            let distance = thing.pos().as_vec3().distance(feet.as_vec3()).round() as i32;
            let nearest = self.stations.entry(item).or_insert(distance);
            *nearest = (*nearest).min(distance);
        }
        self
    }

    /// Adds the blocks of ore the memory knows the place of.
    pub fn with_memory(mut self, memory: &WorldMemory) -> Self {
        self.known_blocks.extend(
            memory
                .iter()
                .filter(|thing| thing.kind == MemoryKind::Ore)
                .filter_map(|thing| content().block_named(&thing.what)),
        );
        self
    }

    pub fn count(&self, item: ItemId) -> u32 {
        self.inventory.get(&item).copied().unwrap_or(0)
    }

    fn add(&mut self, item: ItemId, count: u32) {
        if count > 0 {
            *self.inventory.entry(item).or_insert(0) += count;
        }
    }

    fn take(&mut self, item: ItemId, count: u32) {
        if let Some(held) = self.inventory.get_mut(&item) {
            *held = held.saturating_sub(count);
            if *held == 0 {
                self.inventory.remove(&item);
            }
        }
    }

    /// Whether a held tool of `kind` reaches `level`.
    pub fn has_tool(&self, required: RequiredTool) -> bool {
        self.inventory
            .keys()
            .any(|item| tool_reaches(*item, required))
    }
}

/// Whether `item` is a tool that harvests a block asking `required`.
pub fn tool_reaches(item: ItemId, required: RequiredTool) -> bool {
    item.tool().is_some_and(|tool| {
        tool.kind == required.kind && tool.tier.mining_level() >= required.level
    })
}

/// A plan: the goal and the steps, in the order they are played.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub goal: Goal,
    pub steps: Vec<PlanStep>,
}

/// Plans `goal` from `state`.
pub fn plan(goal: Goal, state: &PlanState) -> Result<Plan, PlanError> {
    let estimates = Estimates::new(&state.known_blocks, &state.missing, state.underground);
    let mut planner = Planner {
        estimates: &estimates,
        state: state.clone(),
        steps: Vec::new(),
        making: Vec::new(),
        no_farm: false,
    };
    match goal {
        Goal::Have { item, count } if state.game_mode == GameMode::Creative => {
            let lacking = count.saturating_sub(state.count(item));
            if lacking > 0 {
                planner.steps.push(PlanStep::Take {
                    item,
                    count: lacking,
                });
            }
        }
        Goal::Have { item, count } => planner.obtain(item, count)?,
        Goal::Farm { item, count } => {
            let lacking = count.saturating_sub(state.count(item));
            let field = estimates
                .sources
                .get(&item)
                .into_iter()
                .flatten()
                .copied()
                .filter(|source| matches!(source, Source::Farm { .. }))
                .min_by(|a, b| {
                    estimates
                        .source_cost(*a)
                        .total_cmp(&estimates.source_cost(*b))
                })
                .ok_or(PlanError::Unsupported(format!(
                    "{} grows in no field",
                    item.name()
                )))?;
            if lacking > 0 {
                planner.making.push(item);
                planner.expand(item, lacking, field)?;
            }
        }
        Goal::ReachY(y) => planner.steps.push(PlanStep::Reach { y }),
        Goal::Kill(mob) => {
            // a hostile is met with a sword if one can be had
            if mob.hunt().is_some() && state.game_mode != GameMode::Creative {
                let sword = RequiredTool {
                    kind: ToolKind::Sword,
                    level: 0,
                };
                let saved = (planner.steps.len(), planner.state.clone());
                if planner.ensure_tool(sword).is_err() {
                    planner.steps.truncate(saved.0);
                    planner.state = saved.1;
                }
            }
            planner.steps.push(PlanStep::Kill { mob });
        }
    }
    Ok(Plan {
        goal,
        steps: merged(planner.steps),
    })
}

/// The steps with each run of gathers of the same item from the same block made one.
fn merged(steps: Vec<PlanStep>) -> Vec<PlanStep> {
    let mut out: Vec<PlanStep> = Vec::with_capacity(steps.len());
    for step in steps {
        if let (
            Some(PlanStep::Gather {
                block: last_block,
                item: last_item,
                count: last_count,
                breaks: last_breaks,
                ..
            }),
            PlanStep::Gather {
                block,
                item,
                count,
                breaks,
                ..
            },
        ) = (out.last_mut(), &step)
        {
            if last_block == block && last_item == item {
                *last_count += count;
                *last_breaks += breaks;
                continue;
            }
        }
        out.push(step);
    }
    out
}

/// One way to get an item.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Source {
    /// Break `block`, which drops `per_break` of the item on average.
    Gather { block: BlockId, per_break: f32 },
    /// Craft the recipe of this index.
    Craft(u16),
    /// Smelt this item.
    Smelt(ItemId),
    /// Distil `vial` with `ingredient` in an alembic.
    Distil { vial: ItemId, ingredient: ItemId },
    /// Fill an empty vial at a source of water.
    Fill,
    /// Kill `mob`, which drops `per_kill` of the item on average.
    Hunt { mob: MobKind, per_kill: f32 },
    /// Grow `seed` in a field until it ripens into `ripe`, which drops `per_harvest` of the
    /// item when reaped.
    Farm {
        ripe: BlockId,
        seed: ItemId,
        per_harvest: f32,
    },
}

/// A crop a body grows: the item planted, the sprout it plants, and the ripe stage reaped, with
/// the stages between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crop {
    pub seed: ItemId,
    pub sprout: BlockId,
    pub ripe: BlockId,
    pub stages: u32,
}

/// The crops of the content: every item that plants a block growing, stage after stage
/// (`growth::next_stage`), into one that is reaped back to it (`growth::reaped`).
pub fn crops() -> Vec<Crop> {
    use shared::world::growth::{next_stage, reaped};
    ItemId::all()
        .filter_map(|seed| {
            let shared::world::ItemType::Block(sprout) = seed.get_default_type() else {
                return None;
            };
            let mut ripe = sprout;
            let mut stages = 0;
            while let Some(next) = next_stage(ripe) {
                ripe = next;
                stages += 1;
                if stages > 16 {
                    return None;
                }
            }
            (stages > 0 && reaped(ripe) == Some(sprout)).then_some(Crop {
                seed,
                sprout,
                ripe,
                stages,
            })
        })
        .collect()
}

/// The tool that tills the ground for a field.
pub const HOE: RequiredTool = RequiredTool {
    kind: ToolKind::Hoe,
    level: 0,
};
/// The most cells of a field a body tills for one step.
pub const FIELD: u32 = 9;
/// What waiting for a field to ripen costs, against breaking a block: the minutes it takes.
const FARM_COST: f32 = 60.0;

/// The blocks a world makes by itself, and the heights of those found only at some: the grounds
/// of the biomes, their trees and plants, the rock and the ores.
fn natural_blocks(underground: Underground) -> HashMap<BlockId, Option<(i32, i32)>> {
    let mut blocks: HashMap<BlockId, Option<(i32, i32)>> = HashMap::new();
    let content = content();
    let mut surface = |block: BlockId| {
        blocks.entry(block).or_insert(None);
    };
    surface(BlockId::Stone);
    for tree in &content.trees {
        surface(tree.log);
        surface(tree.leaves);
    }
    for biome in &content.biomes {
        let ground = &biome.ground;
        surface(ground.surface);
        surface(ground.sub_surface);
        for patch in &ground.patches {
            surface(patch.surface);
            if let Some(sub) = patch.sub_surface {
                surface(sub);
            }
        }
        for stratum in &ground.strata {
            surface(stratum.block);
        }
        if let Some(slope) = ground.slope {
            surface(slope);
        }
        for plant in &biome.flora.plants {
            surface(plant.block);
        }
        if biome.flora.tall_grass.heart > 0.0 || biome.flora.tall_grass.edge > 0.0 {
            surface(BlockId::TallGrass);
        }
    }
    for ore in ores(underground) {
        // above the height it turns rare, an ore is not worth looking for; under it, it is as
        // common all the way down, and looked for at the top of that band, the nearest
        let (lowest, highest) = if ore.chance.rare < ore.chance.below {
            let top = ore.highest.min(ore.chance.rare_above);
            ((top - BAND_DEPTH).max(ore.lowest), top)
        } else {
            (ore.lowest, ore.highest)
        };
        blocks.insert(ore.block, Some((lowest, highest.max(lowest))));
    }
    // the magma of the shores of the lakes of lava, and of their crust
    let lava = shared::world::depths::Underground::Deep.lava_level();
    blocks.insert(
        BlockId::Magma,
        Some((lava, lava + crate::world::generation::caverns::BAKED_SHORE)),
    );
    blocks
}

/// The blocks a body finds at the surface: the grounds, trees and plants of the biomes.
fn surface_blocks() -> BTreeSet<BlockId> {
    let content = content();
    let mut blocks = BTreeSet::new();
    for tree in &content.trees {
        blocks.insert(tree.log);
        blocks.insert(tree.leaves);
    }
    for biome in &content.biomes {
        blocks.insert(biome.ground.surface);
        blocks.extend(biome.ground.patches.iter().map(|patch| patch.surface));
        blocks.extend(biome.flora.plants.iter().map(|plant| plant.block));
        if biome.flora.tall_grass.heart > 0.0 || biome.flora.tall_grass.edge > 0.0 {
            blocks.insert(BlockId::TallGrass);
        }
    }
    blocks
}

/// The average of a count of loot.
fn average(count: LootCount) -> f32 {
    match count {
        LootCount::Range(min, max) => (min + max) as f32 / 2.0,
        LootCount::Odds(n, d) if d > 0 => n as f32 / d as f32,
        LootCount::Odds(..) => 0.0,
        LootCount::Chance(chance) => chance as f32,
    }
}

/// The estimated cost of every item, and its sources.
struct Estimates {
    sources: HashMap<ItemId, Vec<Source>>,
    cost: HashMap<ItemId, f32>,
    heights: HashMap<BlockId, Option<(i32, i32)>>,
    surface: BTreeSet<BlockId>,
    known: BTreeSet<BlockId>,
    /// Whether the cheapest way to get an item goes underground.
    deep: HashMap<ItemId, bool>,
    tools: Vec<ItemId>,
}

impl Estimates {
    fn new(
        known: &BTreeSet<BlockId>,
        missing: &BTreeSet<BlockId>,
        underground: Underground,
    ) -> Self {
        let heights = natural_blocks(underground);
        let mut sources: HashMap<ItemId, Vec<Source>> = HashMap::new();
        for recipe in recipes() {
            sources
                .entry(recipe.output.item_id)
                .or_default()
                .push(Source::Craft(recipe.index));
        }
        for &(input, output) in &content().crafting.smelting {
            sources
                .entry(output)
                .or_default()
                .push(Source::Smelt(input));
        }
        // the alembic, and the water the vials are filled with
        for (vial, ingredient, output) in alchemy::RECIPES {
            sources
                .entry(output)
                .or_default()
                .push(Source::Distil { vial, ingredient });
        }
        sources
            .entry(ItemId::WaterVial)
            .or_default()
            .push(Source::Fill);
        // the blocks a world has, and those the memory saw
        let gatherable = heights
            .keys()
            .chain(known.iter())
            .copied()
            .filter(|block| !missing.contains(block));
        for block in gatherable.collect::<BTreeSet<_>>() {
            let table = block.get_drop_table();
            let total: u32 = table.iter().map(|(chance, ..)| chance).sum();
            if total == 0 {
                continue;
            }
            let mut per_item: BTreeMap<ItemId, f32> = BTreeMap::new();
            for (chance, item, nb) in &table {
                *per_item.entry(*item).or_insert(0.0) += (*chance * *nb) as f32 / total as f32;
            }
            for (item, per_break) in per_item {
                sources
                    .entry(item)
                    .or_default()
                    .push(Source::Gather { block, per_break });
            }
        }
        // the crops, grown in a field
        for crop in crops() {
            let table = crop.ripe.get_drop_table();
            let total: u32 = table.iter().map(|(chance, ..)| chance).sum();
            if total == 0 {
                continue;
            }
            let mut per_item: BTreeMap<ItemId, f32> = BTreeMap::new();
            for (chance, item, nb) in &table {
                *per_item.entry(*item).or_insert(0.0) += (*chance * *nb) as f32 / total as f32;
            }
            for (item, per_harvest) in per_item {
                sources.entry(item).or_default().push(Source::Farm {
                    ripe: crop.ripe,
                    seed: crop.seed,
                    per_harvest,
                });
            }
        }
        // the animals of the herds
        let herds: BTreeSet<usize> = content()
            .biomes
            .iter()
            .flat_map(|biome| biome.herds.iter().map(|herd| herd.kind.index()))
            .collect();
        for mob in MobKind::ALL
            .into_iter()
            .filter(|mob| herds.contains(&mob.index()))
        {
            let mut per_item: BTreeMap<ItemId, f32> = BTreeMap::new();
            for line in mob.loot() {
                *per_item.entry(line.item).or_insert(0.0) += average(line.count);
            }
            for (item, per_kill) in per_item {
                sources
                    .entry(item)
                    .or_default()
                    .push(Source::Hunt { mob, per_kill });
            }
        }
        let tools = ItemId::all().filter(|item| item.tool().is_some()).collect();
        let mut estimates = Self {
            sources,
            cost: HashMap::new(),
            heights,
            surface: surface_blocks(),
            known: known.clone(),
            deep: HashMap::new(),
            tools,
        };
        estimates.relax();
        estimates.find_deep();
        estimates
    }

    fn cost(&self, item: ItemId) -> f32 {
        self.cost.get(&item).copied().unwrap_or(f32::INFINITY)
    }

    /// The cheapest member of a family, or the item.
    fn ingredient_cost(&self, ingredient: Ingredient) -> f32 {
        ingredient
            .members()
            .iter()
            .map(|item| self.cost(*item))
            .fold(f32::INFINITY, f32::min)
    }

    /// The cheapest tool that harvests a block asking `required`.
    fn cheapest_tool(&self, required: RequiredTool) -> Option<(ItemId, f32)> {
        self.tools
            .iter()
            .filter(|item| tool_reaches(**item, required))
            .map(|item| (*item, self.cost(*item)))
            .filter(|(_, cost)| cost.is_finite())
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// The cheapest fuel, by the cost of smelting one item with it.
    fn cheapest_fuel(&self) -> Option<(ItemId, f32)> {
        content()
            .crafting
            .fuels
            .iter()
            .map(|&(fuel, ticks)| {
                let share = f32::from(COOK_TICKS) / f32::from(ticks.max(1));
                (fuel, self.cost(fuel) * share)
            })
            .filter(|(_, cost)| cost.is_finite())
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// What one of the item costs from `source`, with the costs known so far.
    fn source_cost(&self, source: Source) -> f32 {
        match source {
            Source::Gather { block, per_break } => {
                let mut cost = BREAK_COST + block.get_hardness().unwrap_or(f32::INFINITY);
                if let Some(Some((_, highest))) = self.heights.get(&block) {
                    cost += DEEP_COST + (SURFACE_GUESS - highest).max(0) as f32 * DEPTH_COST;
                }
                if self.known.contains(&block) {
                    cost *= KNOWN_FACTOR;
                }
                if let Some(required) = block.get_required_tool() {
                    cost += self
                        .cheapest_tool(required)
                        .map_or(f32::INFINITY, |(_, tool)| tool * TOOL_SHARE);
                }
                cost / per_break.max(f32::EPSILON)
            }
            Source::Craft(index) => {
                let Some(recipe) = recipe_view(index) else {
                    return f32::INFINITY;
                };
                let ingredients: f32 = recipe
                    .ingredients()
                    .into_iter()
                    .map(|(ingredient, count)| self.ingredient_cost(ingredient) * count as f32)
                    .sum();
                let table = if recipe.fits(POCKET_GRID) {
                    0.0
                } else {
                    self.cost(ItemId::CraftingTable) * STATION_SHARE
                };
                (CRAFT_COST + ingredients + table) / recipe.output.nb.max(1) as f32
            }
            Source::Smelt(input) => {
                self.cost(input)
                    + SMELT_COST
                    + self.cheapest_fuel().map_or(f32::INFINITY, |(_, cost)| cost)
                    + self.cost(ItemId::Furnace) * STATION_SHARE
            }
            Source::Distil { vial, ingredient } => {
                let share = f32::from(alchemy::DISTILL_TICKS) / f32::from(COOK_TICKS);
                self.cost(vial)
                    + self.cost(ingredient)
                    + SMELT_COST * share
                    + self
                        .cheapest_fuel()
                        .map_or(f32::INFINITY, |(_, cost)| cost * share)
                    + self.cost(ItemId::Alembic) * STATION_SHARE
            }
            Source::Fill => self.cost(ItemId::GlassVial) + FILL_COST,
            Source::Hunt { per_kill, .. } => HUNT_COST / per_kill.max(f32::EPSILON),
            Source::Farm {
                seed, per_harvest, ..
            } => {
                let hoe = self
                    .cheapest_tool(HOE)
                    .map_or(f32::INFINITY, |(_, tool)| tool * TOOL_SHARE);
                // a seed planted once gives a harvest after harvest
                let seed = if self.cost(seed).is_finite() {
                    self.cost(seed) * STATION_SHARE
                } else {
                    f32::INFINITY
                };
                (FARM_COST + hoe + seed) / per_harvest.max(f32::EPSILON)
            }
        }
    }

    /// Lowers the cost of every item to its cheapest source until nothing gets cheaper.
    fn relax(&mut self) {
        for _ in 0..MOST_ROUNDS {
            let mut changed = false;
            for (item, sources) in &self.sources {
                let best = sources
                    .iter()
                    .map(|source| self.source_cost(*source))
                    .fold(f32::INFINITY, f32::min);
                if best < self.cost(*item) - 1e-4 {
                    self.cost.insert(*item, best);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// The sources of `item`, the cheapest first, those that cannot be had left out.
    fn ranked(&self, item: ItemId) -> Vec<Source> {
        let mut ranked: Vec<(Source, f32)> = self
            .sources
            .get(&item)
            .into_iter()
            .flatten()
            .map(|source| (*source, self.source_cost(*source)))
            .filter(|(_, cost)| cost.is_finite())
            .collect();
        ranked.sort_by(|a, b| a.1.total_cmp(&b.1));
        ranked.into_iter().map(|(source, _)| source).collect()
    }

    /// Marks the items whose cheapest way goes underground.
    fn find_deep(&mut self) {
        let items: Vec<ItemId> = self.sources.keys().copied().collect();
        for item in items {
            let mut seen = BTreeSet::new();
            let deep = self.is_deep(item, &mut seen);
            self.deep.insert(item, deep);
        }
    }

    fn is_deep(&self, item: ItemId, seen: &mut BTreeSet<ItemId>) -> bool {
        if let Some(deep) = self.deep.get(&item) {
            return *deep;
        }
        if !seen.insert(item) {
            return false;
        }
        match self.ranked(item).first() {
            Some(Source::Gather { block, .. }) => {
                matches!(self.heights.get(block), Some(Some(_)))
                    || block.get_required_tool().is_some_and(|required| {
                        self.cheapest_tool(required)
                            .is_some_and(|(tool, _)| self.is_deep(tool, seen))
                    })
            }
            Some(Source::Craft(index)) => recipe_view(*index).is_some_and(|recipe| {
                recipe.ingredients().into_iter().any(|(ingredient, _)| {
                    self.cheapest_member(ingredient)
                        .is_some_and(|member| self.is_deep(member, seen))
                })
            }),
            Some(Source::Smelt(input)) => self.is_deep(*input, seen),
            Some(Source::Distil { vial, ingredient }) => {
                self.is_deep(*vial, seen) || self.is_deep(*ingredient, seen)
            }
            Some(Source::Hunt { .. } | Source::Farm { .. } | Source::Fill) | None => false,
        }
    }

    fn cheapest_member(&self, ingredient: Ingredient) -> Option<ItemId> {
        ingredient
            .members()
            .iter()
            .copied()
            .filter(|item| self.cost(*item).is_finite())
            .min_by(|a, b| self.cost(*a).total_cmp(&self.cost(*b)))
    }

    fn deep(&self, item: ItemId) -> bool {
        self.deep.get(&item).copied().unwrap_or(false)
    }
}

/// The expansion of a goal into steps, over a simulated inventory.
struct Planner<'a> {
    estimates: &'a Estimates,
    state: PlanState,
    steps: Vec<PlanStep>,
    /// The items being made, from the goal down: one met again is a cycle.
    making: Vec<ItemId>,
    /// Whether the items are had otherwise than from a field: the seeds of a field.
    no_farm: bool,
}

impl Planner<'_> {
    /// Makes the simulated inventory hold at least `count` of `item`, adding the steps that give
    /// what it lacks. Nothing is taken: the caller takes what it uses.
    fn obtain(&mut self, item: ItemId, count: u32) -> Result<(), PlanError> {
        let lacking = count.saturating_sub(self.state.count(item));
        if lacking == 0 {
            return Ok(());
        }
        // a station the body knows of is walked to, when that costs less than making one
        if count == 1 && self.walks_to_station(item) {
            return Ok(());
        }
        if self.making.contains(&item) || self.making.len() >= DEEPEST {
            return Err(PlanError::Cycle(item));
        }
        let mut sources = self.estimates.ranked(item);
        if self.no_farm {
            sources.retain(|source| !matches!(source, Source::Farm { .. }));
        }
        if sources.is_empty() {
            return Err(PlanError::NoSource(item));
        }
        self.making.push(item);
        let mut last_error = PlanError::NoSource(item);
        for source in sources {
            let saved = (self.steps.len(), self.state.clone());
            match self.expand(item, lacking, source) {
                Ok(()) => {
                    self.making.pop();
                    return Ok(());
                }
                Err(error) => {
                    self.steps.truncate(saved.0);
                    self.state = saved.1;
                    last_error = error;
                }
            }
        }
        self.making.pop();
        // a cycle on the item itself means no way out: say it plainly
        Err(match last_error {
            PlanError::Cycle(other) if other == item => PlanError::Cycle(item),
            other => other,
        })
    }

    /// Adds the steps that give `count` more of `item` from `source`.
    fn expand(&mut self, item: ItemId, count: u32, source: Source) -> Result<(), PlanError> {
        match source {
            Source::Gather { block, per_break } => {
                if let Some(required) = block.get_required_tool() {
                    self.ensure_tool(required)?;
                }
                self.go_to_height_of(block);
                let breaks = (count as f32 / per_break.max(f32::EPSILON)).ceil() as u32;
                self.steps.push(PlanStep::Gather {
                    block,
                    item,
                    count,
                    breaks,
                    tool: block.get_required_tool(),
                });
                self.state.add(item, count);
            }
            Source::Farm {
                ripe,
                seed,
                per_harvest,
            } => {
                self.ensure_tool(HOE)?;
                self.go_up_if_underground();
                let cells = (count as f32 / per_harvest.max(f32::EPSILON))
                    .ceil()
                    .clamp(1.0, FIELD as f32) as u32;
                // the seeds come from elsewhere than a field; a crop that is its own seed (rye)
                // is had once first, from where it grows wild
                let own = (seed == item).then(|| self.making.pop()).flatten();
                let was = std::mem::replace(&mut self.no_farm, true);
                let got = self.obtain(seed, cells);
                self.no_farm = was;
                self.making.extend(own);
                got?;
                self.state.take(seed, cells);
                // the seeds planted come back with the harvest
                let count = if seed == item { count + cells } else { count };
                self.steps.push(PlanStep::Farm {
                    ripe,
                    seed,
                    item,
                    count,
                    cells,
                });
                self.state.add(item, count);
            }
            Source::Hunt { mob, .. } => {
                self.go_up_if_underground();
                self.steps.push(PlanStep::Hunt { mob, item, count });
                self.state.add(item, count);
            }
            Source::Craft(index) => {
                let recipe = recipe_view(index).ok_or(PlanError::NoSource(item))?;
                let times = count.div_ceil(recipe.output.nb.max(1));
                // what lies at the surface first, before a descent
                let mut ingredients = recipe.ingredients();
                ingredients.sort_by_key(|(ingredient, _)| {
                    self.estimates
                        .cheapest_member(*ingredient)
                        .is_some_and(|member| self.estimates.deep(member))
                });
                let table = !recipe.fits(POCKET_GRID);
                if table {
                    self.ensure_station(ItemId::CraftingTable)?;
                }
                let mut chosen = Vec::new();
                for (ingredient, per_round) in ingredients {
                    let needed = per_round * times;
                    let member = self.choose_member(ingredient, needed, item)?;
                    self.obtain(member, needed)?;
                    self.state.take(member, needed);
                    chosen.push((member, needed));
                }
                for (member, needed) in &chosen {
                    if let Some(remains) = member.crafting_remains() {
                        self.state.add(remains, *needed);
                    }
                }
                self.steps.push(PlanStep::Craft {
                    recipe: index,
                    item,
                    times,
                    ingredients: chosen,
                    table,
                });
                self.state.add(item, recipe.output.nb * times);
            }
            Source::Smelt(input) => {
                let (fuel, fuel_count) = self.choose_fuel(count, item)?;
                // the furnace, the fuel and the input, what lies at the surface first
                let mut parts = [
                    (ItemId::Furnace, 1, false),
                    (fuel, fuel_count, true),
                    (input, count, true),
                ];
                parts.sort_by_key(|(part, ..)| self.estimates.deep(*part));
                for (part, needed, used_up) in parts {
                    self.obtain(part, needed)?;
                    if used_up {
                        self.state.take(part, needed);
                    }
                }
                self.steps.push(PlanStep::Smelt {
                    input,
                    output: item,
                    count,
                    fuel,
                    fuel_count,
                });
                self.state.add(item, count);
            }
            Source::Distil { vial, ingredient } => {
                // the fuel of as many distillings, counted in smeltings
                // and one more: the fuel burns on while the vials are swapped
                let smeltings =
                    (count * u32::from(alchemy::DISTILL_TICKS)).div_ceil(u32::from(COOK_TICKS)) + 1;
                let (fuel, fuel_count) = self.choose_fuel(smeltings, item)?;
                // the vials (a potion is made of the base, made of the water) and the rest, what
                // lies at the surface first; but a body already down there takes what lies
                // there first, before it goes up for the water
                let underground =
                    self.state.roofed || self.state.y < self.state.surface_y - UNDERGROUND;
                let ingredient_first = underground && self.estimates.deep(ingredient);
                if ingredient_first {
                    self.obtain(ingredient, count)?;
                }
                let mut parts = [
                    (ItemId::Alembic, 1, false),
                    (fuel, fuel_count, true),
                    (ingredient, count, true),
                ];
                parts.sort_by_key(|(part, ..)| self.estimates.deep(*part));
                self.obtain(vial, count)?;
                self.state.take(vial, count);
                for (part, needed, used_up) in parts {
                    self.obtain(part, needed)?;
                    if used_up {
                        self.state.take(part, needed);
                    }
                }
                self.steps.push(PlanStep::Distil {
                    vial,
                    ingredient,
                    output: item,
                    count,
                    fuel,
                    fuel_count,
                });
                self.state.add(item, count);
            }
            Source::Fill => {
                self.obtain(ItemId::GlassVial, count)?;
                self.state.take(ItemId::GlassVial, count);
                // the water is looked for at the surface, but where some is near
                if !self.state.near_blocks.contains(&BlockId::Water) {
                    self.go_up_if_underground();
                }
                self.steps.push(PlanStep::Fill { count });
                self.state.add(item, count);
            }
        }
        Ok(())
    }

    /// The item of `ingredient` a craft uses: one held in number, else the cheapest that is not
    /// the item being made.
    fn choose_member(
        &self,
        ingredient: Ingredient,
        needed: u32,
        making: ItemId,
    ) -> Result<ItemId, PlanError> {
        let members = ingredient.members();
        if let Some(held) = members
            .iter()
            .copied()
            .filter(|member| self.state.count(*member) >= needed)
            .max_by_key(|member| self.state.count(*member))
        {
            return Ok(held);
        }
        members
            .iter()
            .copied()
            .filter(|member| *member != making && !self.making.contains(member))
            .filter(|member| self.estimates.cost(*member).is_finite())
            .min_by(|a, b| self.estimates.cost(*a).total_cmp(&self.estimates.cost(*b)))
            .ok_or_else(|| match members.first() {
                Some(first) if members.len() == 1 && self.making.contains(first) => {
                    PlanError::Cycle(*first)
                }
                Some(first) => PlanError::NoSource(*first),
                None => PlanError::NoSource(making),
            })
    }

    /// The fuel that smelts `count` items, and how many of it: a fuel held in number first,
    /// else the cheapest, never the item being smelted for.
    fn choose_fuel(&self, count: u32, making: ItemId) -> Result<(ItemId, u32), PlanError> {
        let needed = |ticks: u16| (u32::from(COOK_TICKS) * count).div_ceil(u32::from(ticks.max(1)));
        let fuels = &content().crafting.fuels;
        let usable = || {
            fuels
                .iter()
                .filter(move |(fuel, _)| *fuel != making && !self.making.contains(fuel))
        };
        if let Some(&(fuel, ticks)) = usable()
            .filter(|(fuel, ticks)| self.state.count(*fuel) >= needed(*ticks))
            .min_by_key(|(_, ticks)| std::cmp::Reverse(*ticks))
        {
            return Ok((fuel, needed(ticks)));
        }
        usable()
            .map(|&(fuel, ticks)| (fuel, needed(ticks)))
            .filter(|(fuel, _)| self.estimates.cost(*fuel).is_finite())
            .min_by(|a, b| {
                (self.estimates.cost(a.0) * a.1 as f32)
                    .total_cmp(&(self.estimates.cost(b.0) * b.1 as f32))
            })
            .ok_or(PlanError::NoSource(making))
    }

    /// Makes sure a tool that harvests a block asking `required` is held: the cheapest is made
    /// if none is. A tool is kept, not used up.
    fn ensure_tool(&mut self, required: RequiredTool) -> Result<(), PlanError> {
        if self.state.has_tool(required) {
            return Ok(());
        }
        let (tool, _) = self
            .estimates
            .cheapest_tool(required)
            .filter(|(tool, _)| !self.making.contains(tool))
            .ok_or(PlanError::Unsupported(format!(
                "no tool can be made that harvests blocks asking a {:?} of level {}",
                required.kind, required.level
            )))?;
        self.obtain(tool, 1)
    }

    /// Makes sure a station (a crafting table, a furnace) is held, to lay down where it is
    /// needed and pick up after.
    /// Whether a station of `item` the memory knows of is nearer, in what walking to it costs,
    /// than making one.
    fn walks_to_station(&self, item: ItemId) -> bool {
        self.state
            .stations
            .get(&item)
            .is_some_and(|distance| *distance as f32 * WALK_COST < self.estimates.cost(item))
    }

    fn ensure_station(&mut self, station: ItemId) -> Result<(), PlanError> {
        self.obtain(station, 1)
    }

    /// Sends the body to the heights `block` is found at, or back up for a block of the surface.
    /// A block of the depths none of which is known is looked for underground, under the
    /// surface: the range of heights of an ore may hold the surface (iron is found up to the
    /// hills), but the ore there is buried out of sight, and a body walking the ground for it
    /// never finds it.
    fn go_to_height_of(&mut self, block: BlockId) {
        match self.estimates.heights.get(&block) {
            Some(Some((lowest, highest))) => {
                let (lowest, highest) = (*lowest, *highest);
                let in_range = (lowest..=highest).contains(&self.state.y);
                let underground =
                    self.state.roofed || self.state.y <= self.state.surface_y - UNDERGROUND;
                // known far away is not enough: the body does not walk across the world to it
                let near = self.state.near_blocks.contains(&block);
                if in_range && (underground || near) {
                    return;
                }
                let Some(y) = ore_depth(lowest, highest, self.state.surface_y) else {
                    return;
                };
                if y == self.state.y {
                    return;
                }
                self.steps.push(PlanStep::Reach { y });
                self.state.y = y;
                self.state.roofed = true;
            }
            _ if self.estimates.surface.contains(&block) => self.go_up_if_underground(),
            _ => {}
        }
    }

    fn go_up_if_underground(&mut self) {
        let below = self.state.y < self.state.surface_y - UNDERGROUND;
        let roofed = self.state.roofed && self.state.y < self.state.surface_y;
        if below || roofed {
            let y = self.state.surface_y;
            self.steps.push(PlanStep::Reach { y });
            self.state.y = y;
        }
        self.state.roofed = false;
    }
}

/// The height a body goes to for an ore found from `lowest` to `highest`: a third of the way up
/// from the bottom, clear of the lowest layers.
pub fn target_height(lowest: i32, highest: i32) -> i32 {
    lowest + (highest - lowest) / 3
}

/// How far under the surface a body digs at least to look for an ore none of which it knows.
pub const DIG_UNDER: i32 = 8;

/// The height a body digs down to for an ore found from `lowest` to `highest`, the surface at
/// `surface`: `target_height`, and always `DIG_UNDER` under the surface, never under the ore's
/// lowest layer. None when the ore lies only above that: it is found at the surface, if at all.
pub fn ore_depth(lowest: i32, highest: i32, surface: i32) -> Option<i32> {
    let y = target_height(lowest, highest).min(surface - DIG_UNDER);
    (y >= lowest).then_some(y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays a plan over a simulated inventory, failing at the first step that uses what the
    /// steps before it did not give, or gathers without the tool its block asks.
    fn play(state: &PlanState, plan: &Plan) -> PlanState {
        let mut state = state.clone();
        for (index, step) in plan.steps.iter().enumerate() {
            match step {
                PlanStep::Gather {
                    item, count, tool, ..
                } => {
                    if let Some(required) = tool {
                        assert!(
                            state.has_tool(*required),
                            "step {index} ({}) gathers without a tool that harvests it",
                            step.describe()
                        );
                    }
                    state.add(*item, *count);
                }
                PlanStep::Craft {
                    recipe,
                    times,
                    ingredients,
                    table,
                    ..
                } => {
                    let view = recipe_view(*recipe).expect("the recipe exists");
                    for (ingredient, per_round) in view.ingredients() {
                        let used = ingredients
                            .iter()
                            .find(|(item, _)| ingredient.matches(*item))
                            .unwrap_or_else(|| panic!("step {index} fills a cell with nothing"));
                        assert_eq!(used.1, per_round * times, "step {index} counts its cells");
                    }
                    if *table {
                        assert!(
                            state.count(ItemId::CraftingTable) > 0,
                            "step {index}: no table"
                        );
                    }
                    for (item, count) in ingredients {
                        assert!(
                            state.count(*item) >= *count,
                            "step {index} ({}) uses {count} {} that the steps before did not give",
                            step.describe(),
                            item.name()
                        );
                        state.take(*item, *count);
                    }
                    let (item, count) = step.gives().expect("a craft gives");
                    state.add(item, count);
                }
                PlanStep::Smelt {
                    input,
                    output,
                    count,
                    fuel,
                    fuel_count,
                } => {
                    assert!(state.count(*input) >= *count, "step {index}: no input");
                    assert!(state.count(*fuel) >= *fuel_count, "step {index}: no fuel");
                    assert!(state.count(ItemId::Furnace) > 0, "step {index}: no furnace");
                    state.take(*input, *count);
                    state.take(*fuel, *fuel_count);
                    state.add(*output, *count);
                }
                PlanStep::Distil {
                    vial,
                    ingredient,
                    output,
                    count,
                    fuel,
                    fuel_count,
                } => {
                    assert!(state.count(*vial) >= *count, "step {index}: no vials");
                    assert!(
                        state.count(*ingredient) >= *count,
                        "step {index}: no ingredient"
                    );
                    assert!(state.count(*fuel) >= *fuel_count, "step {index}: no fuel");
                    assert!(state.count(ItemId::Alembic) > 0, "step {index}: no alembic");
                    state.take(*vial, *count);
                    state.take(*ingredient, *count);
                    state.take(*fuel, *fuel_count);
                    state.add(*output, *count);
                }
                PlanStep::Fill { count } => {
                    assert!(
                        state.count(ItemId::GlassVial) >= *count,
                        "step {index}: no empty vials"
                    );
                    state.take(ItemId::GlassVial, *count);
                    state.add(ItemId::WaterVial, *count);
                }
                PlanStep::Hunt { item, count, .. } | PlanStep::Take { item, count } => {
                    state.add(*item, *count)
                }
                PlanStep::Reach { y } => state.y = *y,
                PlanStep::Kill { .. } => {}
                PlanStep::Farm {
                    seed,
                    item,
                    count,
                    cells,
                    ..
                } => {
                    assert!(state.has_tool(HOE), "step {index}: no hoe to till");
                    assert!(
                        state.count(*seed) >= *cells,
                        "step {index}: {cells} cells and fewer seeds"
                    );
                    state.take(*seed, *cells);
                    state.add(*item, *count);
                }
            }
        }
        state
    }

    /// The bug caught: a crop of the content no plan could grow (its seeds or the hoe never
    /// planned, a crop that is its own seed taken for a cycle). For every crop, a field of it
    /// is planned from an empty inventory, its steps each using only what the steps before gave.
    #[test]
    fn every_crop_of_the_content_is_farmed_from_nothing() {
        let crops = crops();
        assert!(!crops.is_empty(), "the content has crops");
        for crop in crops {
            let (_, item, _) = crop.ripe.get_drop_table()[0];
            let goal = Goal::Farm { item, count: 4 };
            let state = empty();
            let plan = plan(goal, &state).unwrap_or_else(|why| panic!("{goal}: {why}"));
            assert!(
                plan.steps
                    .iter()
                    .any(|step| matches!(step, PlanStep::Farm { .. })),
                "{goal}: no field in {:?}",
                plan.steps
            );
            let after = play(&state, &plan);
            assert!(after.count(item) >= 4, "{goal}: not enough grown");
        }
    }

    fn empty() -> PlanState {
        PlanState {
            y: SURFACE_GUESS + 6,
            surface_y: SURFACE_GUESS + 6,
            ..Default::default()
        }
    }

    fn diamond() -> Goal {
        Goal::Have {
            item: ItemId::Diamond,
            count: 1,
        }
    }

    #[test]
    fn a_diamond_from_nothing_makes_a_pickaxe_that_harvests_its_ore_before_mining_it() {
        let state = empty();
        let plan = plan(diamond(), &state).expect("a diamond can be planned");
        let mining = plan
            .steps
            .iter()
            .position(
                |step| matches!(step, PlanStep::Gather { item, .. } if *item == ItemId::Diamond),
            )
            .expect("the plan mines what drops a diamond");
        let PlanStep::Gather {
            tool: Some(required),
            ..
        } = plan.steps[mining]
        else {
            // a source of diamonds that asks no tool needs no pickaxe
            return;
        };
        let made_before = plan.steps[..mining].iter().any(
            |step| matches!(step, PlanStep::Craft { item, .. } if tool_reaches(*item, required)),
        );
        assert!(
            made_before,
            "no tool that harvests it is crafted first: {plan:#?}"
        );
        let end = play(&state, &plan);
        assert!(end.count(ItemId::Diamond) >= 1);
    }

    #[test]
    fn every_step_of_a_plan_from_nothing_uses_only_what_the_steps_before_gave() {
        let state = empty();
        // the tools of every kind and tier the content has, and the diamond
        let goals = ItemId::all()
            .filter(|item| item.tool().is_some())
            .map(|item| Goal::Have { item, count: 1 })
            .chain([diamond()]);
        let mut planned = 0;
        for goal in goals {
            let Ok(plan) = plan(goal, &state) else {
                continue;
            };
            let end = play(&state, &plan);
            if let Goal::Have { item, count } = goal {
                assert!(
                    end.count(item) >= count,
                    "{goal} ends without it: {plan:#?}"
                );
            }
            planned += 1;
        }
        assert!(planned > 0, "no tool can be planned at all");
    }

    #[test]
    fn a_tool_already_held_is_not_crafted_again() {
        let state = empty();
        let first = plan(diamond(), &state).expect("a diamond can be planned");
        let tool = first
            .steps
            .iter()
            .find_map(|step| match step {
                PlanStep::Craft { item, .. } if item.tool().is_some() => Some(*item),
                _ => None,
            })
            .expect("the plan of a diamond crafts a tool");
        let mut holding = state.clone();
        holding.add(tool, 1);
        let second = plan(diamond(), &holding).expect("still plannable");
        assert!(
            !second
                .steps
                .iter()
                .any(|step| matches!(step, PlanStep::Craft { item, .. } if *item == tool)),
            "{} is crafted again: {second:#?}",
            tool.name()
        );
        assert!(second.steps.len() < first.steps.len());
    }

    #[test]
    fn what_is_held_is_used_and_not_gathered_again() {
        let state = empty();
        let first = plan(diamond(), &state).expect("a diamond can be planned");
        // the first thing the plan gathers, held from the start in plenty
        let Some((gathered, _)) = first.steps.iter().find_map(|step| match step {
            PlanStep::Gather { item, count, .. } => Some((*item, *count)),
            _ => None,
        }) else {
            return;
        };
        let mut holding = state.clone();
        holding.add(gathered, gathered.get_max_stack() * 4);
        let second = plan(diamond(), &holding).expect("still plannable");
        let gathers_it = |plan: &Plan| {
            plan.steps
                .iter()
                .filter(|step| matches!(step, PlanStep::Gather { item, .. } if *item == gathered))
                .count()
        };
        assert!(gathers_it(&second) < gathers_it(&first));
    }

    #[test]
    fn an_item_nothing_makes_is_refused_with_its_name() {
        let estimates = Estimates::new(&BTreeSet::new(), &BTreeSet::new(), Underground::default());
        let Some(orphan) = ItemId::all().find(|item| estimates.ranked(*item).is_empty()) else {
            return;
        };
        let error = plan(
            Goal::Have {
                item: orphan,
                count: 1,
            },
            &empty(),
        )
        .expect_err("nothing makes it");
        assert_eq!(error, PlanError::NoSource(orphan));
        assert!(error.to_string().contains(&orphan.name()));
    }

    #[test]
    fn an_ore_found_deep_is_mined_after_going_down_to_its_heights() {
        let state = empty();
        let plan = plan(diamond(), &state).expect("a diamond can be planned");
        let mut y = state.y;
        for step in &plan.steps {
            match step {
                PlanStep::Reach { y: to } => y = *to,
                PlanStep::Gather { block, .. } => {
                    if let Some(ore) = ores(Underground::default())
                        .iter()
                        .find(|ore| ore.block == *block)
                    {
                        assert!(
                            (ore.lowest..=ore.highest).contains(&y),
                            "{} is mined at y {y}",
                            step.describe()
                        );
                    }
                }
                _ => {}
            }
        }
    }

    /// The bug caught: iron is found up to the hills, so a body on the ground was "at its
    /// heights" and walked the surface for an ore buried out of sight. An ore none of which is
    /// known is looked for under the surface, wherever the surface stands in its range.
    #[test]
    fn an_ore_none_of_which_is_known_near_is_looked_for_under_the_surface() {
        for ore in ores(Underground::default()).iter() {
            let item = ore.block.get_drop_table().first().map(|(_, item, _)| *item);
            let Some(item) = item else { continue };
            // the surface inside the range of the ore, high enough to dig under
            let surface = (ore.highest - 1).max(ore.lowest + DIG_UNDER + 1);
            if !(ore.lowest..=ore.highest).contains(&surface) {
                continue;
            }
            // remembered somewhere far away: not where it stands
            let mut state = PlanState {
                y: surface,
                surface_y: surface,
                ..Default::default()
            };
            state.known_blocks.insert(ore.block);
            let Ok(plan) = plan(Goal::Have { item, count: 1 }, &state) else {
                continue;
            };
            let mut y = state.y;
            for step in &plan.steps {
                match step {
                    PlanStep::Reach { y: to } => y = *to,
                    PlanStep::Gather { block, .. } if *block == ore.block => {
                        assert!(
                            y <= surface - DIG_UNDER,
                            "{} is looked for at y {y}, the surface at {surface}: {:#?}",
                            step.describe(),
                            plan.steps
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    /// The same body, once it knows where such an ore lies near, mines it where it stands.
    #[test]
    fn an_ore_the_body_knows_of_in_its_range_is_mined_without_going_down() {
        let iron = ores(Underground::default())
            .iter()
            .find(|ore| ore.highest - ore.lowest > DIG_UNDER * 2)
            .expect("an ore with a wide range");
        let Some((_, item, _)) = iron.block.get_drop_table().first().copied() else {
            return;
        };
        let surface = iron.highest - 1;
        let mut state = PlanState {
            y: surface,
            surface_y: surface,
            ..Default::default()
        };
        state.known_blocks.insert(iron.block);
        state.near_blocks.insert(iron.block);
        let plan = plan(Goal::Have { item, count: 1 }, &state).expect("a plan");
        let before_it = plan.steps.iter().take_while(
            |step| !matches!(step, PlanStep::Gather { block, .. } if *block == iron.block),
        );
        assert!(
            !before_it
                .clone()
                .any(|step| matches!(step, PlanStep::Reach { y } if *y < surface)),
            "{:#?}",
            plan.steps
        );
    }

    #[test]
    fn in_creative_an_item_is_taken_not_made() {
        let state = PlanState {
            game_mode: GameMode::Creative,
            ..empty()
        };
        let plan = plan(diamond(), &state).expect("plannable");
        assert!(plan
            .steps
            .iter()
            .all(|step| matches!(step, PlanStep::Take { .. })));
    }

    /// The bug caught: a body a few blocks under the surface, in a tunnel, sent to fell a tree
    /// it can never reach from there. Under a roof of rock, a step at the surface starts by
    /// going back up, however little it is under the surface.
    #[test]
    fn a_body_under_a_roof_goes_back_up_before_a_step_at_the_surface() {
        let tree = content().trees.first().expect("a tree");
        let (_, log, _) = tree.log.get_drop_table()[0];
        let surface = SURFACE_GUESS + 6;
        let state = PlanState {
            y: surface - 2,
            roofed: true,
            ..empty()
        };
        let plan = plan(
            Goal::Have {
                item: log,
                count: 1,
            },
            &state,
        )
        .expect("a plan");
        assert_eq!(
            plan.steps.first(),
            Some(&PlanStep::Reach { y: surface }),
            "{:?}",
            plan.steps
        );
    }

    /// The bug caught: "nothing makes fire_resistance_potion", the planner blind to the alembic.
    /// Every potion of `alchemy::RECIPES` is planned from what the world gives, through vials
    /// filled with water and distilled in an alembic, and the plan plays over the inventory.
    #[test]
    fn every_potion_of_the_alembic_is_planned_from_water_and_its_ingredients() {
        let state = PlanState {
            y: SURFACE_GUESS,
            surface_y: SURFACE_GUESS,
            ..Default::default()
        };
        for (_, ingredient, potion) in alchemy::RECIPES {
            if potion.potion().is_none() {
                continue;
            }
            let goal = Goal::Have {
                item: potion,
                count: 2,
            };
            let Ok(plan) = plan(goal, &state) else {
                // an ingredient no block, crop or herd of the world gives
                assert!(
                    plan(
                        Goal::Have {
                            item: ingredient,
                            count: 1
                        },
                        &state
                    )
                    .is_err(),
                    "{} not planned, though its {} is",
                    potion.name(),
                    ingredient.name()
                );
                continue;
            };
            assert!(
                plan.steps
                    .iter()
                    .any(|step| matches!(step, PlanStep::Fill { .. })),
                "{}: no vial filled",
                potion.name()
            );
            let played = play(&state, &plan);
            assert!(played.count(potion) >= 2, "{}: not made", potion.name());
        }
        // the potion of the route is among those planned
        plan(
            Goal::Have {
                item: ItemId::FireResistancePotion,
                count: 2,
            },
            &state,
        )
        .expect("the potion of fire resistance is planned");
    }
}
