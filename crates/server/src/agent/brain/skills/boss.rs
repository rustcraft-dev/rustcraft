//! The fight with the Ember Mother (`mob::boss`, `assets/codex/guides/ember-mother.fr.md`), by
//! the tactics of the guide:
//!
//! - it goes in only ready: a potion of fire resistance, food, a weapon; it drinks the potion at
//!   the door, and again before it wears off;
//! - it keeps to the shore of the lake, off the causeway, between her and the walls;
//! - a Cinderling near is struck first, before the next one joins it;
//! - while she hovers away and throws her embers, the body waits on the shore, its shield up in
//!   its off hand, facing her; she is struck when she comes down: at rest in the first phase
//!   (she stays still), as she charges in the second (she comes within reach);
//! - it heals in the lair, for going out heals her whole: a potion of healing if it has one,
//!   else on the ring between the end of her arena and the walls, out of her reach but inside,
//!   where its health comes back while it is fed, its shield up against her embers; it brings
//!   her into her fury only whole, and goes back to that ring whenever her blows bring it low.
//!   Only with no food left does it fall back to the door.

use bevy::math::{IVec3, Vec3};
use shared::players::effects::EffectKind;
use shared::players::hunger::{EAT_MS, MAX_FOOD, REGENERATION_MIN_FOOD};
use shared::players::inventory::{InventoryAction, OFFHAND_SLOT};
use shared::players::{game_mode::MAX_HEALTH, Player};
use shared::world::lair::{heart, holds, LAKE, REACH};
use shared::world::{hostiles::line_of_sight, ItemId, MobId, MobKind, ServerMob};

use super::lair::{at_door, door};
use super::{
    count, feet, go_orders, hold, idle, is_solid, slot_of, weapon, ActionGate, Hold, Ticks,
};
use crate::agent::brain::skill::{Skill, SkillCtx, Step};
use crate::bots::{BotOrders, STRIKE_REACH};

/// How far from the middle of the lair the body keeps, on the shore: out of the lake, with room.
const SHORE: f32 = LAKE as f32 + 6.0;
/// A potion of fire resistance is drunk again when it has fewer seconds left than this.
const DRINK_AGAIN_SECS: u32 = 20;
/// The share of its health under which it heals in the lair, and under which it falls back.
const HEAL_UNDER: f32 = 0.6;
const FALL_BACK_UNDER: f32 = 0.2;
/// The share of its health it comes back in with, once healed at the door.
const BACK_IN_AT: f32 = 0.9;
/// How near a Cinderling must be for the body to turn on it, in blocks.
const CINDERLING_NEAR: f32 = 7.0;
/// How far the body runs at her when she comes down, in blocks.
const CHARGE: f32 = 12.0;
/// How long the button is held for a bite, in ticks.
const EAT_TICKS: u32 = EAT_MS / 50 + 10;
/// The share of her health under which a blow or two sends her into her fury: the body brings
/// her there only whole.
const NEAR_FURY: f32 = 0.6;
/// The share of its health the body goes into her fury with, healed on the shore before.
const WHOLE: f32 = 0.95;
/// How long its health may stay still on the ring before it goes back at her: 20 s.
const STALLED_TICKS: u32 = 20 * 20;
/// The share of its health it goes back at her with from the ring.
const RECOVERED: f32 = 0.75;
/// The share of its health under which the body leaves her for the ring to heal.
const RECOVER_UNDER: f32 = 0.6;
/// The share of her health under which the body finishes her, whatever its own.
const FINISH_UNDER: f32 = 0.1;
/// How far from the ring the body sees a Cinderling throw at it, and hunts it, in blocks.
const CINDERLING_FAR: f32 = 20.0;
/// How far past the end of her arena and her reach the ring is, in blocks.
const RING_MARGIN: f32 = 4.0;
/// How many directions around the lair the body looks in for a spot of the ring.
const RING_TURNS: usize = 32;
/// How many ticks she must stay still to be resting, on the ground.
const STILL_TICKS: u32 = 4;
/// How far she may move in a tick and be still, in blocks.
const STILL: f32 = 0.05;
/// The most times it falls back before it gives up.
const MOST_FALLS: u32 = 4;

/// Where the fight is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Walking to the door, ready, and drinking there.
    Door,
    /// In the lair.
    Fight,
    /// Fallen back to the door, healing.
    Heal,
}

/// Fights the Ember Mother until she is beaten.
pub struct FightTheMother {
    phase: Phase,
    gate: ActionGate,
    /// The button of use, held a while then let go: a potion is drunk on a press.
    press: Ticks,
    eating: Ticks,
    falls: u32,
    ticks: Ticks,
    waited: Ticks,
    /// The spot of the shore it waits on.
    spot: Option<Vec3>,
    /// Where she was at the last tick, and for how many ticks she has stayed still.
    her_last: Option<Vec3>,
    still: u32,
    /// Whether it heals on the ring, out of her reach, until whole.
    recovering: bool,
    /// The most health it had healing on the ring, and the ticks since it had more.
    best: u32,
    stalled: u32,
    /// Whether it leads the fight itself, rather than the instincts: in her fury, or healing.
    leading: bool,
    /// The spot of the ring it heals on, found once.
    ring_at: Option<Option<Vec3>>,
}

impl FightTheMother {
    pub fn new() -> Self {
        Self {
            phase: Phase::Door,
            gate: ActionGate::default(),
            press: Ticks::default(),
            eating: Ticks::default(),
            falls: 0,
            ticks: Ticks::default(),
            waited: Ticks::default(),
            spot: None,
            her_last: None,
            still: 0,
            recovering: false,
            ring_at: None,
            leading: false,
            best: 0,
            stalled: 0,
        }
    }
}

impl Default for FightTheMother {
    fn default() -> Self {
        Self::new()
    }
}

/// What a body lacks to go in: none when it is ready.
pub fn lacks(player: &Player) -> Vec<String> {
    let mut lacks = Vec::new();
    if count(player, ItemId::FireResistancePotion) == 0
        && player.effects.get(EffectKind::FireResistance).is_none()
    {
        lacks.push("a potion of fire resistance".to_string());
    }
    if slot_of(player, |item| item.food_value().is_some(), |_| 0).is_none() {
        lacks.push("food".to_string());
    }
    if weapon(player).is_none() {
        lacks.push("a weapon".to_string());
    }
    lacks
}

/// The Ember Mother of the lair around `centre`, if she is there.
fn mother<'a>(ctx: &'a SkillCtx, centre: IVec3) -> Option<(MobId, &'a ServerMob)> {
    let middle = heart(centre);
    ctx.world_map
        .mobs
        .iter()
        .filter(|(_, mob)| mob.kind == MobKind::EmberMother)
        .min_by(|a, b| {
            a.1.position
                .distance(middle)
                .total_cmp(&b.1.position.distance(middle))
        })
        .map(|(id, mob)| (*id, mob))
}

/// The nearest Cinderling within `CINDERLING_NEAR` of the body, in sight.
fn cinderling<'a>(ctx: &'a SkillCtx, player: &Player) -> Option<&'a ServerMob> {
    cinderling_within(ctx, player, CINDERLING_NEAR)
}

/// The nearest Cinderling within `near` of the body, in sight.
fn cinderling_within<'a>(ctx: &'a SkillCtx, player: &Player, near: f32) -> Option<&'a ServerMob> {
    let eyes = player.standing_eyes();
    ctx.world_map
        .mobs
        .values()
        .filter(|mob| mob.kind == MobKind::Cinderling && mob.damage < mob.max_health())
        .filter(|mob| mob.position.distance(eyes) <= near)
        .filter(|mob| line_of_sight(&ctx.world_map.chunks, eyes, mob.position))
        .min_by(|a, b| {
            a.position
                .distance(eyes)
                .total_cmp(&b.position.distance(eyes))
        })
}

/// The orders that strike `mob` holding `slot`, walking to it when out of reach.
fn strike(player: &Player, mob: &ServerMob, slot: Option<u32>) -> BotOrders {
    let eyes = player.standing_eyes();
    let mob_feet = mob.position - Vec3::Y * mob.height / 2.0;
    BotOrders {
        look_at: Some(mob.position),
        strike: true,
        goal: (eyes.distance(mob.position) > STRIKE_REACH - 0.5).then_some(mob_feet),
        sprint: true,
        slot,
        ..Default::default()
    }
}

/// The spot of the shore to wait on: off the causeway, which crosses the lake east to west, on
/// the north or the south shore, on the side of the body.
fn shore_spot(centre: IVec3, feet: Vec3) -> Vec3 {
    let middle = heart(centre);
    let side = |along: f32| if along < 0.0 { -1.0 } else { 1.0 };
    let toward = Vec3::new(
        0.5 * side(feet.x - middle.x),
        0.0,
        0.9 * side(feet.z - middle.z),
    )
    .normalize();
    middle + toward * SHORE
}

/// The spot of the ring out of her reach, inside the lair (`ring`), the nearest to `feet`
/// where a body stands: the cave of the lair wavers, its wall nearer than the ring in places.
fn ring_spot(chunks: &shared::world::ChunkMap, centre: IVec3, feet: Vec3) -> Option<Vec3> {
    let middle = heart(centre);
    let from = (feet - middle).with_y(0.0);
    let angle = from.z.atan2(from.x);
    let floor = feet.y.floor() as i32;
    (0..RING_TURNS)
        .flat_map(|turn| {
            // the side of the body first, then farther around both ways
            let off = (turn as f32 / 2.0).ceil() * if turn % 2 == 0 { 1.0 } else { -1.0 };
            let angle = angle + off * std::f32::consts::TAU / RING_TURNS as f32;
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            let ring = ring();
            (0..=(REACH as f32 - 1.0 - ring) as i32)
                .map(move |more| middle + out * (ring + more as f32))
        })
        .find_map(|spot| {
            (-3..=3).find_map(|dy| {
                let cell = spot.floor().as_ivec3().with_y(floor + dy);
                let stands = !is_solid(chunks, cell)
                    && !is_solid(chunks, cell + IVec3::Y)
                    && is_solid(chunks, cell - IVec3::Y);
                stands.then(|| cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5))
            })
        })
}

/// How far from the middle of the lair she cannot reach the body: past her arena by her reach
/// and a margin, within the walls.
fn ring() -> f32 {
    let reach = MobKind::EmberMother
        .strike()
        .map_or(STRIKE_REACH, |strike| strike.reach);
    (crate::mob::boss::ARENA + reach + RING_MARGIN).min(REACH as f32 - 1.0)
}

/// A slot of the hotbar to hold while the shield is up, when no weapon is left (worn out):
/// an empty hand or a melee weapon, never food, which keeps the button.
fn free_hand(player: &Player) -> Option<u32> {
    (0..shared::HOTBAR_SLOTS).find(|slot| {
        let item = player.inventory.inner.get(slot).map(|stack| stack.item_id);
        shared::players::melee::WeaponClass::of(item).melee() || item.is_none()
    })
}

/// Whether its fire resistance wears off soon with no potion left to drink again.
fn fire_running_out(player: &Player) -> bool {
    count(player, ItemId::FireResistancePotion) == 0
        && player
            .effects
            .get(EffectKind::FireResistance)
            .is_none_or(|effect| effect.seconds_left() < DRINK_AGAIN_SECS * 2)
}

/// Whether the body holds its shield in its off hand.
fn shielded(player: &Player) -> bool {
    player
        .inventory
        .inner
        .get(&OFFHAND_SLOT)
        .is_some_and(|stack| stack.item_id == ItemId::Shield)
}

/// The share of its health the body has.
fn share(player: &Player) -> f32 {
    player.health as f32 / MAX_HEALTH as f32
}

impl FightTheMother {
    /// Drinks the potion of the item `item`: the step, or none when none is held.
    fn drink(&mut self, player: &Player, item: ItemId) -> Option<Step> {
        let slot = slot_of(player, |held| held == item, |_| 0)?;
        Some(match hold(slot) {
            Hold::Slot(slot) => {
                Step::Orders(BotOrders {
                    use_item: super::brew::pressed(&mut self.press),
                    slot: Some(slot),
                    // looking down, at nothing to use
                    facing: Some((0.0, 1.2)),
                    ..Default::default()
                })
            }
            Hold::Bring(action) => {
                self.gate.sent();
                Step::Actions(vec![action])
            }
        })
    }

    /// Eats the most nourishing food held, the button held for a bite: none when the body is fed
    /// or holds no food.
    fn eat(&mut self, player: &Player, mut orders: BotOrders) -> Option<Step> {
        if player.food >= MAX_FOOD {
            return None;
        }
        let nourishing = |item: ItemId| item.food_value().map_or(0, |(food, _)| i32::from(food));
        let slot = slot_of(player, |item| item.food_value().is_some(), nourishing)?;
        Some(match hold(slot) {
            Hold::Slot(slot) => {
                // a bite, then the button let go a tick
                let held = self.eating.tick() <= EAT_TICKS;
                if !held {
                    self.eating.reset();
                }
                orders.use_item = held;
                orders.slot = Some(slot);
                orders.strike = false;
                orders.look_at = None;
                Step::Orders(orders)
            }
            Hold::Bring(action) => {
                self.gate.sent();
                Step::Actions(vec![action])
            }
        })
    }

    /// The fire resistance drunk, or kept up: the step that drinks, if it must.
    fn keep_fire_off(&mut self, player: &Player) -> Option<Step> {
        let left = player
            .effects
            .get(EffectKind::FireResistance)
            .map_or(0, |effect| effect.seconds_left());
        (left < DRINK_AGAIN_SECS)
            .then(|| self.drink(player, ItemId::FireResistancePotion))
            .flatten()
    }
}

impl Skill for FightTheMother {
    fn name(&self) -> String {
        "fight the ember mother".to_string()
    }

    fn tick(&mut self, ctx: &SkillCtx) -> Step {
        let Some(player) = ctx.player() else {
            return Step::Failed("the body is not in the world".to_string());
        };
        if player.is_dead() {
            return Step::Failed("the body died".to_string());
        }
        if ctx.world_map.boss.defeated {
            return Step::Done;
        }
        if !self.gate.ready(ctx) {
            return idle();
        }
        let centre = match super::lair::compass_points(ctx, &mut self.waited) {
            Ok(Some(centre)) => centre,
            Ok(None) => return idle(),
            Err(why) => return Step::Failed(why),
        };
        let feet = feet(player);
        let inside = holds(centre, feet);
        let her = mother(ctx, centre);
        let weapon_slot = match weapon(player).map(hold) {
            Some(Hold::Slot(slot)) => Some(slot),
            Some(Hold::Bring(action)) => {
                self.gate.sent();
                return Step::Actions(vec![action]);
            }
            None => None,
        };
        match self.phase {
            Phase::Door => {
                let lacks = lacks(player);
                if !lacks.is_empty() {
                    return Step::Failed(format!("not ready for her: no {}", lacks.join(", no ")));
                }
                if !at_door(centre, feet) {
                    return Step::Orders(go_orders(door(centre, feet), None));
                }
                if let Some(step) = self.keep_fire_off(player) {
                    return step;
                }
                // the shield in the off hand, the weapon in the main one
                if let Some(slot) = slot_of(player, |item| item == ItemId::Shield, |_| 0)
                    .filter(|slot| *slot != OFFHAND_SLOT)
                {
                    self.gate.sent();
                    return Step::Actions(vec![
                        InventoryAction::LeftClickSlot(slot),
                        InventoryAction::LeftClickSlot(OFFHAND_SLOT),
                        InventoryAction::LeftClickSlot(slot),
                    ]);
                }
                self.phase = Phase::Fight;
                idle()
            }
            Phase::Heal => {
                // out of the lair, she heals and sleeps: the body heals too, then goes back
                if !at_door(centre, feet) || inside {
                    return Step::Orders(go_orders(door(centre, feet), None));
                }
                if let Some(step) = self.eat(player, BotOrders::default()) {
                    return step;
                }
                if share(player) >= BACK_IN_AT {
                    self.phase = Phase::Door;
                    return idle();
                }
                if self.ticks.tick() > 20 * 120 && player.food < MAX_FOOD {
                    return Step::Failed(
                        "fell back from her, and no food to heal with".to_string(),
                    );
                }
                idle()
            }
            Phase::Fight => {
                // out of the lair and away from its door (it came back from a death): from the
                // door again, ready or not
                if !inside && !at_door(centre, feet) {
                    self.phase = Phase::Door;
                    return idle();
                }
                if let Some(step) = self.keep_fire_off(player) {
                    return step;
                }
                // too low to go on: back to the door, she heals and so does the body; but never
                // in her fury, when she outruns it ("finish her", says the guide)
                let furious = her.is_some_and(|(_, mob)| mob.damage * 2 >= mob.max_health());
                let fed = slot_of(player, |item| item.food_value().is_some(), |_| 0).is_some();
                if share(player) <= FALL_BACK_UNDER
                    && count(player, ItemId::HealingPotion) == 0
                    && !fed
                    && !furious
                {
                    self.falls += 1;
                    if self.falls > MOST_FALLS {
                        return Step::Failed(format!(
                            "fell back from her {MOST_FALLS} times: too strong for this gear"
                        ));
                    }
                    self.phase = Phase::Heal;
                    self.ticks.reset();
                    return Step::Orders(go_orders(door(centre, feet), None));
                }
                if share(player) <= HEAL_UNDER {
                    if let Some(step) = self.drink(player, ItemId::HealingPotion) {
                        return step;
                    }
                }
                // low: to the ring, out of her reach, until whole again
                // on the ring, its health stalls when her embers eat what comes back: past a
                // while without a point more, it goes at her with what it has
                if self.recovering && player.health > self.best {
                    self.best = player.health;
                    self.stalled = 0;
                } else if self.recovering {
                    self.stalled += 1;
                }
                if share(player) <= RECOVER_UNDER && !self.recovering {
                    self.recovering = true;
                    (self.best, self.stalled) = (player.health, 0);
                } else if share(player) >= RECOVERED
                    || fire_running_out(player)
                    || (self.recovering && self.stalled > STALLED_TICKS)
                {
                    // healed enough: her embers keep it from whole on the ring; and with its
                    // last potion wearing off, it is now or never
                    self.recovering = false;
                }
                self.leading = self.recovering || furious;
                let nearly_slain = her.is_some_and(|(_, mob)| {
                    mob.max_health().saturating_sub(mob.damage) as f32
                        <= mob.max_health() as f32 * FINISH_UNDER
                });
                if self.recovering && !nearly_slain {
                    // a Cinderling come within reach is struck where the body stands; else
                    // the shield is held up toward her and the nearest Cinderling at once (it
                    // parries all that comes from its front half), against their embers
                    let near = cinderling_within(ctx, player, CINDERLING_FAR);
                    let her_reach = MobKind::EmberMother
                        .strike()
                        .map_or(STRIKE_REACH, |strike| strike.reach);
                    // one in reach, or come out of hers, is hunted
                    if let Some(cinderling) = near.filter(|mob| {
                        mob.position.distance(player.standing_eyes()) <= STRIKE_REACH + 0.5
                            || her.is_none_or(|(_, mother)| {
                                mother.position.distance(mob.position) > her_reach + RING_MARGIN
                            })
                    }) {
                        return Step::Orders(strike(player, cinderling, weapon_slot));
                    }
                    let eyes = player.standing_eyes();
                    let toward = |at: Vec3| (at - eyes).with_y(0.0).normalize_or_zero();
                    let facing = her.map(|(_, mob)| toward(mob.position)).unwrap_or_default()
                        + near.map(|mob| toward(mob.position)).unwrap_or_default();
                    // looked at far, over the open floor of her arena: a near point may be the
                    // wall of the cave, and a press on a block raises no shield
                    let far = her.map_or(CINDERLING_FAR, |(_, mob)| mob.position.distance(eyes));
                    let look_at = (facing != Vec3::ZERO).then(|| eyes + facing.normalize() * far);
                    let orders = BotOrders {
                        goal: *self
                            .ring_at
                            .get_or_insert_with(|| ring_spot(&ctx.world_map.chunks, centre, feet)),
                        look_at,
                        slot: weapon_slot.or_else(|| free_hand(player)),
                        ..Default::default()
                    };
                    if player.food <= REGENERATION_MIN_FOOD {
                        if let Some(step) = self.eat(player, orders.clone()) {
                            return step;
                        }
                    }
                    return Step::Orders(BotOrders {
                        use_item: shielded(player) && her.is_some(),
                        ..orders
                    });
                }
                let her_at = her.map(|(_, mob)| mob.position);
                let wait = *self.spot.get_or_insert_with(|| shore_spot(centre, feet));
                // she rests when she stays still
                match (her_at, self.her_last) {
                    (Some(now), Some(last)) if now.distance(last) <= STILL => self.still += 1,
                    _ => self.still = 0,
                }
                self.her_last = her_at;
                // a Cinderling near, first
                if let Some(cinderling) = cinderling(ctx, player) {
                    return Step::Orders(strike(player, cinderling, weapon_slot));
                }
                if let Some((_, mob)) = her {
                    let near = mob.position.distance(player.standing_eyes());
                    // never into the lake: she is struck on the shore, where she rests and
                    // charges (asleep on her island, nothing hurts her)
                    let on_shore =
                        (mob.position - heart(centre)).with_y(0.0).length() > LAKE as f32 + 1.5;
                    let resting = self.still >= STILL_TICKS;
                    // her fury outruns a body that goes into it hurt: near it, the body heals on
                    // the shore first (its health comes back while it is fed), then brings her
                    // there whole
                    let left = 1.0 - mob.damage as f32 / mob.max_health().max(1) as f32;
                    let ready = furious || left > NEAR_FURY || share(player) >= WHOLE;
                    if ready
                        && on_shore
                        && (near <= STRIKE_REACH + 0.5 || (resting && near <= CHARGE))
                    {
                        return Step::Orders(strike(player, mob, weapon_slot));
                    }
                }
                // she hovers away: heal if it must, else the shield up, facing her
                let orders = BotOrders {
                    goal: Some(wait),
                    look_at: her_at,
                    slot: weapon_slot.or_else(|| free_hand(player)),
                    ..Default::default()
                };
                // fed, its health comes back by itself: it eats as it heals
                if !furious && share(player) < 1.0 && player.food <= REGENERATION_MIN_FOOD {
                    if let Some(step) = self.eat(player, orders.clone()) {
                        return step;
                    }
                }
                Step::Orders(BotOrders {
                    use_item: shielded(player) && her_at.is_some(),
                    ..orders
                })
            }
        }
    }

    fn leads_the_fight(&self) -> bool {
        // in her fury, and on the ring, the instincts would retreat up a pillar or eat in her
        // reach: the skill leads; before, they strike the Cinderlings and feed the body
        self.leading
    }

    fn progress(&self) -> String {
        match self.phase {
            Phase::Door => "the ember mother: at the door of her lair".to_string(),
            Phase::Fight => "the ember mother: fighting her".to_string(),
            Phase::Heal => format!("the ember mother: fell back to heal ({})", self.falls),
        }
    }
}
