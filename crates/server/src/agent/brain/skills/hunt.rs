//! Hunt and fight. A hunt strikes the grown animals of one kind the body sees, its best
//! weapon in hand, walks to where each fell to pick up its drops, until it holds what it came
//! for. A fight strikes one mob until it is dead.

use bevy::math::Vec3;
use shared::world::{hostiles::line_of_sight, ItemId, MobId, MobKind};

use super::{count, feet, go_orders, idle, in_hand, weapon, ActionGate, Ticks, ACROSS, SIGHT};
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

/// The nearest mob of `kind` the body sees (in sight, `SIGHT` around), grown for an animal, and
/// not in `refused`.
fn nearest_mob(ctx: &SkillCtx, kind: MobKind, grown: bool, refused: &[MobId]) -> Option<MobId> {
    let player = ctx.player();
    let eyes = player.standing_eyes();
    ctx.world_map
        .mobs
        .iter()
        .filter(|(_, mob)| mob.kind == kind && !(grown && mob.is_young()))
        .filter(|(id, _)| !refused.contains(id))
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
    let player = ctx.player();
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
    let player = ctx.player();
    weapon(player).map(|slot| in_hand(gate, slot)).transpose()
}

/// Hunts animals of `mob` until `count` more of `item` are held.
pub struct Hunt {
    mob: MobKind,
    item: ItemId,
    count: u32,
    target: Option<u32>,
    prey: Option<MobId>,
    /// Where the feet of the prey were last: its drops fall there.
    last_seen: Option<Vec3>,
    chasing: Ticks,
    /// The animals it could not get to.
    refused: Vec<MobId>,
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
            last_seen: None,
            chasing: Ticks::default(),
            refused: Vec::new(),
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
        let player = ctx.player();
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
        if let Some(prey) = self.prey {
            let Some(mob) = ctx.world_map.mobs.get(&prey) else {
                // it fell: to its drops
                self.collecting = self.last_seen.take().map(|at| (at, Ticks::default()));
                self.prey = None;
                return idle();
            };
            self.last_seen = Some(mob.position - Vec3::Y * mob.height / 2.0);
            if self.chasing.tick() > CHASE_TICKS {
                self.refused.push(prey);
                self.prey = None;
                return idle();
            }
            if let Some(orders) = strike_orders(ctx, prey, slot) {
                return Step::Orders(orders);
            }
        }
        if let Some(prey) = nearest_mob(ctx, self.mob, true, &self.refused) {
            self.prey = Some(prey);
            self.last_seen = None;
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
        nearest_mob(ctx, kind, false, &[]).map(Self::new)
    }
}

impl Skill for Fight {
    fn name(&self) -> String {
        "fight".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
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
