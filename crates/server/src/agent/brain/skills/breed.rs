//! Breed: feed two adult animals of a kind their food, one after the other, so that they want a
//! mate and give birth (`mob::breeding`), until the body sees as many more young ones of the kind
//! as it wanted. What a kind eats is read from the content (`MobKind::eats`); a fed pair walks to
//! each other by itself, and the body waits by them. Never a blow: it only feeds.

use bevy::math::Vec3;
use shared::world::{ItemId, MobId, MobKind, ServerMob};

use super::{count, hold, idle, slot_of, ActionGate, Hold, Ticks, SIGHT};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::BotOrders;

/// How near an animal a body stands to feed it, from its eyes to the animal, in blocks.
const FEED_REACH: f32 = 2.5;
/// How long a body gives the young to be born once its pair is fed, in ticks.
const BIRTH_TICKS: u32 = 20 * 60;
/// How long a body tries to feed one animal before it leaves it for another, in ticks.
const GIVE_UP_TICKS: u32 = 20 * 20;

/// Feeds adults of `kind` with `food` until `count` more young ones of the kind are in sight.
pub struct Breed {
    kind: MobKind,
    food: ItemId,
    count: u32,
    /// The young in sight at the first tick.
    before: Option<usize>,
    /// The animal being fed, and the ticks spent on it.
    feeding: Option<(MobId, Ticks)>,
    /// Those given up.
    refused: Vec<MobId>,
    /// The ticks waited since the last animal was fed.
    waited: Ticks,
    gate: ActionGate,
    born: usize,
}

impl Breed {
    pub fn new(kind: MobKind, food: ItemId, count: u32) -> Self {
        Self {
            kind,
            food,
            count: count.max(1),
            before: None,
            feeding: None,
            refused: Vec::new(),
            waited: Ticks::default(),
            gate: ActionGate::default(),
            born: 0,
        }
    }

    /// The animals of the kind in sight of the body, wild ones and its own.
    fn in_sight<'a>(&self, ctx: &'a SkillCtx, at: Vec3) -> Vec<(MobId, &'a ServerMob)> {
        let mut seen: Vec<(MobId, &ServerMob)> = ctx
            .world_map
            .mobs
            .iter()
            .filter(|(_, mob)| mob.kind == self.kind)
            .filter(|(_, mob)| mob.position.distance(at) <= SIGHT as f32)
            .map(|(id, mob)| (*id, mob))
            .collect();
        seen.sort_by(|a, b| {
            a.1.position
                .distance(at)
                .total_cmp(&b.1.position.distance(at))
        });
        seen
    }
}

impl Skill for Breed {
    fn name(&self) -> String {
        "breed".to_string()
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
        let at = player.position;
        let animals = self.in_sight(ctx, at);
        let young = animals.iter().filter(|(_, mob)| mob.is_young()).count();
        let before = *self.before.get_or_insert(young);
        self.born = young.saturating_sub(before);
        if self.born >= self.count as usize {
            return Step::Done;
        }
        let adults: Vec<&(MobId, &ServerMob)> =
            animals.iter().filter(|(_, mob)| !mob.is_young()).collect();
        if adults.len() < 2 {
            return Step::Failed(format!(
                "fewer than two adult {} in sight",
                self.kind.name()
            ));
        }
        // the next to feed: an adult that would eat, the one under way first
        let hungry = |mob: &ServerMob| mob.in_love == 0 && mob.breed_wait == 0;
        let next = self
            .feeding
            .as_ref()
            .and_then(|(id, _)| {
                adults
                    .iter()
                    .find(|(other, mob)| other == id && hungry(mob))
            })
            .or_else(|| {
                adults
                    .iter()
                    .find(|(id, mob)| hungry(mob) && !self.refused.contains(id))
            });
        // fed enough to pair: wait for the birth
        let wanting = adults.iter().filter(|(_, mob)| mob.in_love > 0).count();
        let Some((id, mob)) = next.map(|found| **found).filter(|_| wanting < 2) else {
            self.feeding = None;
            if self.waited.tick() > BIRTH_TICKS {
                return Step::Failed(format!("no young {} was born", self.kind.name()));
            }
            return idle();
        };
        self.waited.reset();
        if count(player, self.food) == 0 {
            return Step::Failed(format!("no {} held to feed them", self.food.name()));
        }
        match &mut self.feeding {
            Some((feeding, ticks)) if *feeding == id => {
                if ticks.tick() > GIVE_UP_TICKS {
                    self.refused.push(id);
                    self.feeding = None;
                    return idle();
                }
            }
            _ => self.feeding = Some((id, Ticks::default())),
        }
        let Some(slot) = slot_of(player, |item| item == self.food, |_| 0) else {
            return idle();
        };
        let slot = match hold(slot) {
            Hold::Slot(slot) => slot,
            Hold::Bring(action) => {
                self.gate.sent();
                return Step::Actions(vec![action]);
            }
        };
        let eyes = player.standing_eyes();
        let near = eyes.distance(mob.position) <= FEED_REACH;
        let mob_feet = mob.position - Vec3::Y * mob.height / 2.0;
        Step::Orders(BotOrders {
            slot: Some(slot),
            goal: (!near).then_some(mob_feet),
            look_at: Some(mob.position),
            use_item: near,
            ..Default::default()
        })
    }

    fn progress(&self) -> String {
        format!(
            "breeding {} {}/{}",
            self.kind.name(),
            self.born.min(self.count as usize),
            self.count
        )
    }
}
