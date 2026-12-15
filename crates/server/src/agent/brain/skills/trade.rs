//! Trade: walk to a villager of a trade and take one of its offers, `times` times, paying what it
//! costs, as a player does on the screen of a trade. The offers, their costs and their stock are
//! the villager's (`shared::world::trade`): an offer sold out for the day, or one the body cannot
//! pay, ends the skill with why.

use bevy::math::Vec3;
use shared::world::trade::{offers, Goods, TRADE_DISTANCE};
use shared::world::{MobId, MobKind};

use super::{count, go_orders, idle, ActionGate, SIGHT};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};

/// How near a villager a body walks to trade, within the reach of a trade, in blocks.
const TRADE_NEAR: f32 = TRADE_DISTANCE - 2.0;
/// How many ticks a body waits for an offer taken to be made before it calls it refused.
const ANSWER_TICKS: u32 = 10;
/// How long a body walks to its villager before it gives up, in ticks.
const MOST_WALK: u32 = 20 * 60;

/// Takes the offer `offer` of a villager of `kind` `times` times.
pub struct Trade {
    kind: MobKind,
    offer: u8,
    times: u32,
    /// The trades made.
    made: u32,
    /// What the goods held were when the offer was last taken, and the ticks since.
    asked: Option<(u32, u32)>,
    walked: u32,
    gate: ActionGate,
}

impl Trade {
    pub fn new(kind: MobKind, offer: u8, times: u32) -> Self {
        Self {
            kind,
            offer,
            times: times.max(1),
            made: 0,
            asked: None,
            walked: 0,
            gate: ActionGate::default(),
        }
    }

    /// The nearest villager of its kind in sight.
    fn villager(&self, ctx: &SkillCtx, at: Vec3) -> Option<(MobId, Vec3)> {
        ctx.world_map
            .mobs
            .iter()
            .filter(|(_, mob)| mob.kind == self.kind && mob.villager.is_some())
            .map(|(id, mob)| (*id, mob.position))
            .filter(|(_, position)| position.distance(at) <= SIGHT as f32)
            .min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at)))
    }
}

impl Skill for Trade {
    fn name(&self) -> String {
        "trade".to_string()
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
        let Some(offer) = offers(self.kind).get(usize::from(self.offer)).copied() else {
            return Step::Failed(format!("a {} has no such offer", self.kind.name()));
        };
        let Goods::Items(goods, nb) = offer.goods else {
            return Step::Failed("that offer gives no item".to_string());
        };
        let held = count(player, goods);
        // the offer taken last: made once the goods came
        if let Some((before, waited)) = &mut self.asked {
            if held >= *before + nb {
                self.made += 1;
                self.asked = None;
            } else if *waited >= ANSWER_TICKS {
                return Step::Failed(format!(
                    "the {} did not trade: sold out for the day, or not yet offered",
                    self.kind.name()
                ));
            } else {
                *waited += 1;
                return idle();
            }
        }
        if self.made >= self.times {
            return Step::Done;
        }
        let (cost, price) = offer.cost;
        if count(player, cost) < price {
            return Step::Failed(format!(
                "{price} {} to pay, {} held",
                cost.name(),
                count(player, cost)
            ));
        }
        let Some((mob, at)) = self.villager(ctx, player.position) else {
            return Step::Failed(format!("no {} in sight", self.kind.name()));
        };
        if player.position.distance(at) > TRADE_NEAR {
            self.walked += 1;
            if self.walked > MOST_WALK {
                return Step::Failed(format!("the {} was not reached", self.kind.name()));
            }
            return Step::Orders(go_orders(at - Vec3::Y * 0.9, None));
        }
        self.asked = Some((held, 0));
        Step::Trade {
            mob,
            offer: self.offer,
        }
    }

    fn progress(&self) -> String {
        format!(
            "trading with a {} {}/{}",
            self.kind.name(),
            self.made,
            self.times
        )
    }
}
