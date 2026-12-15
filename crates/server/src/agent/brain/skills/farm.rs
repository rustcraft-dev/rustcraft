//! Farm: till a field near the body, plant it, wait for it to ripen and reap it, planting
//! again, until the body holds what it wanted. The field is chosen on the ground around the
//! body, by water if there is some (a watered crop grows twice as fast), and kept: the body
//! waits by it, then reaps each ripe crop and plants a seed back in its cell. What tills, what
//! is planted and what ripens are read from the content (`planner::crops`); the growth is the
//! world's, on its random ticks.

use bevy::math::{IVec3, Vec3};
use shared::world::growth::WATER_REACH;
use shared::world::{BlockId, ItemId, ToolKind};
use shared::DAY_DURATION_IN_TICKS;

use super::{
    block_at, break_orders, centre, count, feet_cell, go_orders, hold, idle, in_reach, is_liquid,
    is_solid, place_orders, slot_of, support_cells, walk_near, ActionGate, Hold, Ticks,
};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::BotOrders;

/// The grounds a hoe tills, the cell above them empty (`shared::players::blocks`).
pub const TILLABLE: [BlockId; 4] = [
    BlockId::Dirt,
    BlockId::Grass,
    BlockId::Podzol,
    BlockId::Peat,
];
/// How far around the body a field is laid out, in blocks.
const FIELD_REACH: i32 = 6;
/// How long a body works on one cell before it gives it up, in ticks.
const GIVE_UP_TICKS: u32 = 20 * 15;
/// How long a body walks to the drops of a crop it reaped, in ticks.
const COLLECT_TICKS: u32 = 30;
/// How long a body waits for its field to ripen with nothing to do before it gives up.
const MOST_WAIT: u32 = DAY_DURATION_IN_TICKS as u32 * 2;
/// How far from the middle of its field a body waits, in blocks.
const WAIT_NEAR: f32 = 3.0;

/// Grows `seed` in a field of `cells` cells until `count` more of `item` are held, reaping it
/// once ripe as `ripe`.
pub struct Farm {
    ripe: BlockId,
    seed: ItemId,
    item: ItemId,
    count: u32,
    cells: u32,
    /// What the inventory must hold to be done, set at the first tick.
    target: Option<u32>,
    /// The soil of the cells of the field.
    field: Vec<IVec3>,
    /// The cell worked on, and the ticks spent on it.
    working: Option<(IVec3, Ticks)>,
    /// The crop reaped last, the ticks spent walking to its drops, and what was held then.
    collecting: Option<(IVec3, Ticks, u32)>,
    /// The crop being reaped.
    reaping: Option<IVec3>,
    /// The ticks waited for the field to ripen since the last thing done.
    waited: Ticks,
    gate: ActionGate,
    held: u32,
    /// What the body did last on its field, for its progress.
    doing: &'static str,
}

impl Farm {
    pub fn new(ripe: BlockId, seed: ItemId, item: ItemId, count: u32, cells: u32) -> Self {
        Self {
            ripe,
            seed,
            item,
            count,
            cells: cells.max(1),
            target: None,
            field: Vec::new(),
            working: None,
            collecting: None,
            reaping: None,
            waited: Ticks::default(),
            gate: ActionGate::default(),
            held: 0,
            doing: "laying out",
        }
    }

    /// Whether `cell` can be a cell of the field: tillable or tilled ground, open to the air
    /// above, under none of the crop stages but this one's, and not under the body's feet.
    fn may_farm(&self, ctx: &SkillCtx, cell: IVec3, underfoot: &[IVec3]) -> bool {
        let chunks = &ctx.world_map.chunks;
        let ground = block_at(chunks, cell);
        let above = block_at(chunks, cell + IVec3::Y);
        let soil = ground
            .is_some_and(|ground| TILLABLE.contains(&ground) || ground == BlockId::TilledSoil);
        let free = above.is_none_or(|above| self.is_of_crop(above));
        soil && free && !is_solid(chunks, cell + IVec3::Y * 2) && !underfoot.contains(&cell)
    }

    /// Whether `block` is a stage of the crop, from its sprout to its ripe stage.
    fn is_of_crop(&self, block: BlockId) -> bool {
        let shared::world::ItemType::Block(sprout) = self.seed.get_default_type() else {
            return false;
        };
        let mut stage = Some(sprout);
        while let Some(at) = stage {
            if at == block {
                return true;
            }
            stage = shared::world::growth::next_stage(at);
        }
        false
    }

    /// Lays out the field around the body: the cells by water first, then the nearest.
    fn lay_out(&mut self, ctx: &SkillCtx, from: IVec3) {
        let chunks = &ctx.world_map.chunks;
        let underfoot = ctx.player().map(support_cells).unwrap_or_default();
        let mut cells: Vec<IVec3> = (-FIELD_REACH..=FIELD_REACH)
            .flat_map(|x| {
                (-2..=0).flat_map(move |y| {
                    (-FIELD_REACH..=FIELD_REACH).map(move |z| from + IVec3::new(x, y - 1, z))
                })
            })
            .filter(|cell| self.may_farm(ctx, *cell, &underfoot))
            .collect();
        let watered = |cell: &IVec3| {
            (-WATER_REACH..=WATER_REACH).any(|x| {
                (0..=1).any(|y| {
                    (-WATER_REACH..=WATER_REACH)
                        .any(|z| is_liquid(chunks, *cell + IVec3::new(x, y, z)))
                })
            })
        };
        cells.sort_by_key(|cell| {
            let crop = block_at(chunks, *cell + IVec3::Y).is_some();
            (!crop, !watered(cell), (*cell - from).length_squared())
        });
        cells.truncate(self.cells as usize);
        self.field = cells;
    }

    /// The next cell of the field to work on, and what to do there.
    fn next_work(&self, ctx: &SkillCtx, seeds: bool) -> Option<(IVec3, Work)> {
        let chunks = &ctx.world_map.chunks;
        let ripe = self
            .field
            .iter()
            .find(|cell| block_at(chunks, **cell + IVec3::Y) == Some(self.ripe));
        if let Some(cell) = ripe {
            return Some((*cell, Work::Reap));
        }
        self.field.iter().find_map(|cell| {
            let ground = block_at(chunks, *cell)?;
            let empty = block_at(chunks, *cell + IVec3::Y).is_none();
            match (ground, empty) {
                (BlockId::TilledSoil, true) if seeds => Some((*cell, Work::Plant)),
                (ground, true) if TILLABLE.contains(&ground) => Some((*cell, Work::Till)),
                _ => None,
            }
        })
    }
}

/// What a cell of the field asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Work {
    Till,
    Plant,
    Reap,
}

impl Skill for Farm {
    fn name(&self) -> String {
        "farm".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        if !self.gate.ready(ctx) {
            return idle();
        }
        let held = count(player, self.item);
        let target = *self.target.get_or_insert(held + self.count);
        self.held = held;
        let from = feet_cell(player);

        // the drops of the crop reaped last
        if let Some((cell, ticks, before)) = &mut self.collecting {
            if ticks.tick() <= COLLECT_TICKS && held <= *before {
                return Step::Orders(go_orders(centre(*cell) - Vec3::Y * 0.5, None));
            }
            self.collecting = None;
        }
        if let Some(crop) = self.reaping {
            if block_at(&ctx.world_map.chunks, crop) != Some(self.ripe) {
                self.reaping = None;
                self.collecting = Some((crop, Ticks::default(), held));
                return idle();
            }
        }
        if self.field.is_empty() {
            self.lay_out(ctx, from);
            if self.field.is_empty() {
                return Step::Failed(format!(
                    "no ground to till around {} {} {}",
                    from.x, from.y, from.z
                ));
            }
        }
        let seeds = count(player, self.seed) > 0;
        let work = self.next_work(ctx, seeds);
        // done once it holds enough and the field is planted again (what ripens is left to grow)
        if held >= target && !matches!(work, Some((_, Work::Plant))) {
            return Step::Done;
        }
        let Some((cell, work)) = work else {
            // the field grows: wait by it
            self.doing = "waiting";
            if self.waited.tick() > MOST_WAIT {
                return Step::Failed(format!(
                    "the field of {} did not ripen",
                    self.ripe.name().unwrap_or("?")
                ));
            }
            let middle = self
                .field
                .iter()
                .fold(Vec3::ZERO, |sum, cell| sum + centre(*cell))
                / self.field.len() as f32;
            let at = middle + Vec3::Y * 0.5;
            let feet = super::feet(player);
            return match feet.distance(at) > WAIT_NEAR {
                true => Step::Orders(go_orders(at, None)),
                false => idle(),
            };
        };
        self.waited.reset();
        // a cell worked on too long is left out of the field
        match &mut self.working {
            Some((at, ticks)) if *at == cell => {
                if ticks.tick() > GIVE_UP_TICKS {
                    self.field.retain(|other| *other != cell);
                    self.working = None;
                    return idle();
                }
            }
            _ => self.working = Some((cell, Ticks::default())),
        }
        let crop = cell + IVec3::Y;
        self.doing = match work {
            Work::Till => "tilling",
            Work::Plant => "planting",
            Work::Reap => "reaping",
        };
        match work {
            Work::Reap => {
                if !in_reach(player, crop) {
                    return Step::Orders(go_orders(centre(crop) - Vec3::Y * 0.5, None));
                }
                // once reaped, its drops are walked to
                self.reaping = Some(crop);
                Step::Orders(break_orders(player, crop, None))
            }
            Work::Till => {
                let Some(slot) = slot_of(
                    player,
                    |item| item.tool().is_some_and(|tool| tool.kind == ToolKind::Hoe),
                    |item| item.tool().map_or(0, |tool| i32::from(tool.speed)),
                ) else {
                    return Step::Failed("no hoe held to till the field".to_string());
                };
                let slot = match hold(slot) {
                    Hold::Slot(slot) => slot,
                    Hold::Bring(action) => {
                        self.gate.sent();
                        return Step::Actions(vec![action]);
                    }
                };
                let top = cell.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
                Step::Orders(BotOrders {
                    slot: Some(slot),
                    goal: walk_near(player, cell),
                    look_at: Some(top),
                    use_item: in_reach(player, cell),
                    ..Default::default()
                })
            }
            Work::Plant => {
                let Some(slot) = slot_of(player, |item| item == self.seed, |_| 0) else {
                    return idle();
                };
                match hold(slot) {
                    Hold::Slot(slot) => Step::Orders(place_orders(player, crop, slot)),
                    Hold::Bring(action) => {
                        self.gate.sent();
                        Step::Actions(vec![action])
                    }
                }
            }
        }
    }

    fn progress(&self) -> String {
        let name = self.item.name();
        match self.target {
            Some(target) => {
                let got = (self.held + self.count)
                    .saturating_sub(target)
                    .min(self.count);
                format!(
                    "farming {name} {got}/{}, {} on a field of {}",
                    self.count,
                    self.doing,
                    self.field.len()
                )
            }
            None => format!("farm {} {name}", self.count),
        }
    }
}
