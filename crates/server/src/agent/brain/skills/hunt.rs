//! Hunt, fight and eat. A hunt strikes the grown animals of one kind the body sees, its best
//! weapon in hand, walks to where each fell to pick up its drops, until it holds what it came
//! for. A fight strikes one mob until it is dead. A meal eats the most nourishing food held
//! until the body is fed.

use bevy::math::Vec3;
use shared::players::hunger::{EAT_MS, MAX_FOOD};
use shared::world::{hostiles::line_of_sight, ItemId, MobId, MobKind};

use super::{
    count, feet, go_orders, hold, idle, slot_of, weapon, ActionGate, Hold, Ticks, ACROSS, SIGHT,
};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::{BotOrders, STRIKE_REACH};

/// How long a body walks to the drops of a mob it killed, in ticks.
const COLLECT_TICKS: u32 = 40;
/// How long a body chases one mob before it gives it up, in ticks.
const CHASE_TICKS: u32 = 20 * 30;
/// How long a body walks to look for animals, in ticks, and how far.
const SEARCH_TICKS: u32 = 20 * 15;
const SEARCH_STEP: f32 = 20.0;
const SEARCHES: usize = 4;
/// How long a body holds the button to eat, in ticks: a bite and a little more.
const EAT_TICKS: u32 = EAT_MS / 50 + 10;

/// The nearest mob of `kind` the body sees (in sight, `SIGHT` around), grown for an animal.
fn nearest_mob(ctx: &SkillCtx, kind: MobKind, grown: bool) -> Option<MobId> {
    let player = ctx.player()?;
    let eyes = player.standing_eyes();
    ctx.world_map
        .mobs
        .iter()
        .filter(|(_, mob)| mob.kind == kind && !(grown && mob.is_young()))
        .filter(|(_, mob)| mob.position.distance(eyes) <= SIGHT as f32)
        .filter(|(_, mob)| line_of_sight(&ctx.world_map.chunks, eyes, mob.position))
        .min_by(|a, b| {
            a.1.position
                .distance(eyes)
                .total_cmp(&b.1.position.distance(eyes))
        })
        .map(|(id, _)| *id)
}

/// The orders that strike `mob`, walking to it when out of reach.
fn strike_orders(ctx: &SkillCtx, mob: MobId, slot: Option<u32>) -> Option<BotOrders> {
    let player = ctx.player()?;
    let mob = ctx.world_map.mobs.get(&mob)?;
    let eyes = player.standing_eyes();
    let mob_feet = mob.position - Vec3::Y * mob.height / 2.0;
    Some(BotOrders {
        look_at: Some(mob.position),
        strike: true,
        goal: (eyes.distance(mob.position) > STRIKE_REACH - 0.5).then_some(mob_feet),
        slot,
        ..Default::default()
    })
}

/// The slot of the best weapon, held: the step that brings it to the hotbar if it is in the
/// backpack.
fn armed(ctx: &SkillCtx, gate: &mut ActionGate) -> Result<Option<u32>, Step> {
    let player = ctx.player().ok_or(Step::Failed("no body".to_string()))?;
    match weapon(player).map(hold) {
        Some(Hold::Slot(slot)) => Ok(Some(slot)),
        Some(Hold::Bring(action)) => {
            gate.sent();
            Err(Step::Actions(vec![action]))
        }
        None => Ok(None),
    }
}

/// Hunts animals of `mob` until `count` more of `item` are held.
pub struct Hunt {
    mob: MobKind,
    item: ItemId,
    count: u32,
    target: Option<u32>,
    prey: Option<MobId>,
    chasing: Ticks,
    /// Where the last prey fell, and the ticks spent walking there.
    collecting: Option<(Vec3, Ticks)>,
    searches: usize,
    searching: Option<(Vec3, Ticks)>,
    gate: ActionGate,
    held: u32,
}

impl Hunt {
    pub fn new(mob: MobKind, item: ItemId, count: u32) -> Self {
        Self {
            mob,
            item,
            count,
            target: None,
            prey: None,
            chasing: Ticks::default(),
            collecting: None,
            searches: 0,
            searching: None,
            gate: ActionGate::default(),
            held: 0,
        }
    }
}

impl Skill for Hunt {
    fn name(&self) -> String {
        "hunt".to_string()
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
        self.held = held;
        let target = *self.target.get_or_insert(held + self.count);
        if held >= target {
            return Step::Done;
        }
        if let Some((at, ticks)) = &mut self.collecting {
            if ticks.tick() <= COLLECT_TICKS {
                return Step::Orders(go_orders(*at, None));
            }
            self.collecting = None;
        }
        let slot = match armed(ctx, &mut self.gate) {
            Ok(slot) => slot,
            Err(step) => return step,
        };
        // the prey fell: its drops
        if let Some(prey) = self.prey {
            match ctx.world_map.mobs.get(&prey) {
                None => {
                    self.prey = None;
                    return idle();
                }
                Some(mob) => {
                    let at = mob.position - Vec3::Y * mob.height / 2.0;
                    if mob.damage >= mob.max_health() || self.chasing.tick() > CHASE_TICKS {
                        self.collecting = Some((at, Ticks::default()));
                        self.prey = None;
                        return idle();
                    }
                    // the drops fall where it dies: remember the place as it goes
                    self.collecting = None;
                    if let Some(orders) = strike_orders(ctx, prey, slot) {
                        return Step::Orders(orders);
                    }
                }
            }
        }
        if let Some(prey) = nearest_mob(ctx, self.mob, true) {
            self.prey = Some(prey);
            self.chasing.reset();
            self.searches = 0;
            return idle();
        }
        // none in sight: walk about to look
        if let Some((to, ticks)) = &mut self.searching {
            if ticks.tick() <= SEARCH_TICKS && feet(player).distance(*to) > 1.5 {
                return Step::Orders(go_orders(*to, slot));
            }
            self.searching = None;
        }
        if self.searches < SEARCHES {
            let side = ACROSS[self.searches % ACROSS.len()].as_vec3();
            self.searches += 1;
            self.searching = Some((feet(player) + side * SEARCH_STEP, Ticks::default()));
            return idle();
        }
        Step::Failed(format!("no {} in sight", self.mob.name()))
    }

    fn progress(&self) -> String {
        match self.target {
            Some(target) => {
                let got = (self.held + self.count)
                    .saturating_sub(target)
                    .min(self.count);
                format!(
                    "hunting {} for {} {got}/{}",
                    self.mob.name(),
                    self.item.name(),
                    self.count
                )
            }
            None => format!(
                "hunt {} for {} {}",
                self.mob.name(),
                self.count,
                self.item.name()
            ),
        }
    }
}

/// Fights one mob until it is dead, or gone.
pub struct Fight {
    mob: MobId,
    ticks: Ticks,
    gate: ActionGate,
}

impl Fight {
    pub fn new(mob: MobId) -> Self {
        Self {
            mob,
            ticks: Ticks::default(),
            gate: ActionGate::default(),
        }
    }

    /// A fight with the nearest mob of `kind` in sight, if any.
    pub fn nearest(ctx: &SkillCtx, kind: MobKind) -> Option<Self> {
        nearest_mob(ctx, kind, false).map(Self::new)
    }
}

impl Skill for Fight {
    fn name(&self) -> String {
        "fight".to_string()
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
        let alive = ctx
            .world_map
            .mobs
            .get(&self.mob)
            .is_some_and(|mob| mob.damage < mob.max_health());
        if !alive {
            return Step::Done;
        }
        if self.ticks.tick() > CHASE_TICKS {
            return Step::Failed("the mob got away".to_string());
        }
        let slot = match armed(ctx, &mut self.gate) {
            Ok(slot) => slot,
            Err(step) => return step,
        };
        strike_orders(ctx, self.mob, slot).map_or_else(idle, Step::Orders)
    }

    fn progress(&self) -> String {
        format!("fighting mob {}", self.mob)
    }
}

/// Eats the most nourishing food held until the food bar is full or no food is left.
pub struct Eat {
    /// The ticks the button has been held for the food in hand.
    eating: Ticks,
    /// The food when the bite started, to see it went up.
    before: Option<u8>,
    gate: ActionGate,
    bites: u32,
}

impl Eat {
    pub fn new() -> Self {
        Self {
            eating: Ticks::default(),
            before: None,
            gate: ActionGate::default(),
            bites: 0,
        }
    }
}

impl Default for Eat {
    fn default() -> Self {
        Self::new()
    }
}

/// The most bites a meal takes before it stops.
const MOST_BITES: u32 = 8;

impl Skill for Eat {
    fn name(&self) -> String {
        "eat".to_string()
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
        if player.food >= MAX_FOOD || self.bites >= MOST_BITES {
            return Step::Done;
        }
        let food = |item: ItemId| item.food_value().is_some();
        let nourishing = |item: ItemId| item.food_value().map_or(0, |(food, _)| i32::from(food));
        let Some(slot) = slot_of(player, food, nourishing) else {
            return match self.bites {
                0 => Step::Failed("no food held".to_string()),
                _ => Step::Done,
            };
        };
        let slot = match hold(slot) {
            Hold::Slot(slot) => slot,
            Hold::Bring(action) => {
                self.gate.sent();
                return Step::Actions(vec![action]);
            }
        };
        let before = *self.before.get_or_insert(player.food);
        if player.food > before || self.eating.tick() > EAT_TICKS * 2 {
            // a bite done (or one that would not go): the next
            self.bites += 1;
            self.before = None;
            self.eating.reset();
            return Step::Orders(BotOrders {
                slot: Some(slot),
                ..Default::default()
            });
        }
        Step::Orders(BotOrders {
            use_item: true,
            slot: Some(slot),
            ..Default::default()
        })
    }

    fn progress(&self) -> String {
        format!("eating ({} bites)", self.bites)
    }
}
