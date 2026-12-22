//! The instincts of a body: a pyramid weighed at every tick, before its queue of tasks.
//!
//! 1. Survive: health under the threshold of retreat with a hostile near: up on a pillar of
//!    three blocks if it holds blocks (out of the reach of what strikes in melee), else away at
//!    a run; up there it eats, and stays while hostiles are near until its health is back;
//!    then it comes down, breaking its pillar under its feet, and picks its blocks up.
//! 2. Defend: a hostile hunts the body or a person it protects, within the distance of
//!    engagement or less than two seconds away: the best weapon in hand, at it, a blow as soon
//!    as it is in reach, a step back after each blow. Against a pack (two or more hunting it),
//!    its back to a wall; against one that keeps its distance (it throws), the distance closed
//!    in zigzags. No blow while a player or a tamed animal stands in its line or where the
//!    sweep of the blow would touch it: the body steps aside first.
//! 3. Get ready: a hostile seen further off: the weapon put on the hotbar, and a look at it
//!    between two gestures of the task.
//! 4. The task: the queue of skills, put on hold (never dropped) while an instinct acts, picked
//!    up where it was.
//! 5. Eat: hungry and nothing to do, or very hungry.
//!
//! In the water a body fights nothing: a grab there drags it under (the Drowner's). It swims
//! away at the surface from what hunts it, on toward where its task went when it can, and on
//! land it never runs after a hostile that keeps to the water.
//!
//! What a hostile does is read from the content (`MobKind::hunt`, `MobKind::strike`) and from
//! what it does (whom it hunts, how near it comes), never from a list of kinds. The sight is
//! honest in survival: a hostile behind a wall is not seen. A body never strikes a player, a
//! tamed animal or a peaceful one: only the hostiles, and not those of `never_hit`.

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared::players::hunger::MAX_FOOD;
use shared::players::inventory::InventoryAction;
use shared::players::Player;
use shared::world::hostiles::line_of_sight;
use shared::world::{BlockHitbox, ChunkMap, ItemId, MobId, MobTarget, ServerMob};
use shared::{HOTBAR_SLOTS, TICKS_PER_SECOND};

use super::events::BodyEvent;
use super::skill::SkillCtx;
use super::tasks::Played;
use crate::bots::{BotOrders, STRIKE_REACH};

/// How far a body sees a hostile, in blocks.
const SIGHT: f32 = 24.0;
/// How near a hostile is near enough to flee from, low on health, in blocks.
const DANGER: f32 = 8.0;
/// The ticks a body steps back after a blow.
const BACK_OFF_TICKS: u32 = 6;
/// The ticks a body holds the button to eat.
const EAT_TICKS: u32 = TICKS_PER_SECOND as u32 * 2;
/// The ticks between two turns of a zigzag.
const ZIG_TICKS: u64 = 15;
/// How high a pillar of retreat is, in blocks: a hostile that strikes in melee reaches a body
/// two blocks up, not three.
const RETREAT_PILLAR: i32 = 3;
/// How much health over the threshold of retreat a body on its pillar waits for before it
/// comes down while hostiles are near.
pub(crate) const RECOVERY: u32 = 8;
/// How long a body healing on its pillar sees no hostile near before it comes down unhealed, in
/// ticks: long, as those at the foot of the pillar are hidden by its edge (it would come down
/// into them).
const CALM_TICKS: u32 = TICKS_PER_SECOND as u32 * 30;
/// The most health of a player.
const MAX_HEALTH: u32 = 20;
/// How many hostiles hunting a body at once are a pack: it does not fight one down to its
/// threshold of retreat, it retreats while it still has health to climb (`RECOVERY` over the
/// threshold), as the blows of a pack fall faster than a body heals.
pub const PACK: usize = 3;
/// How near to the line of a blow a player or a tamed animal stops it, in blocks.
const LINE_OF_FIRE: f32 = 0.8;
/// How far a body steps aside to clear its line of fire, in blocks.
const STEP_ASIDE: f32 = 1.5;
/// How often a body looks at the armour it holds to put it on, in ticks.
const DRESS_EVERY: u64 = 20;
/// The hotbar slot a weapon or a food taken from the backpack goes to.
const WEAPON_SLOT: u32 = 0;
const FOOD_SLOT: u32 = HOTBAR_SLOTS - 2;
/// The hotbar slot the blocks of a pillar taken from the backpack go to.
const BLOCK_SLOT: u32 = HOTBAR_SLOTS - 3;

/// How a body meets the hostiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Posture {
    /// It fights those that come at it or at those it protects.
    #[default]
    Defend,
    /// It runs from them.
    Flee,
    /// It goes on with its task (it still saves its life, low on health).
    Ignore,
}

/// What a body does once a fight is over, or once it came back after it died.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum After {
    /// It picks its task up where it was.
    #[default]
    Resume,
    /// It waits for Claude to tell it to go on (after a death, whatever it was doing waits).
    Ask,
}

/// How a body fights, flees and eats, set by Claude (`body_doctrine`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Doctrine {
    pub posture: Posture,
    /// The players it protects, by name: it fights what hunts them.
    pub protect: Vec<String>,
    /// How near a hostile that hunts it comes before it fights, in blocks.
    pub engage: f32,
    /// The health under which it retreats (of 20).
    pub retreat: u32,
    /// The food under which it eats when it has nothing else to do (of 20); at half of it, it
    /// eats at once.
    pub eat: u8,
    /// The weapon it fights with, if it holds one; the best it holds otherwise.
    pub weapon: Option<ItemId>,
    /// The kinds of mobs it never strikes, by name, beside the players, the tamed animals and
    /// all that are not hostile, which it never strikes.
    pub never_hit: Vec<String>,
    pub after: After,
}

impl Default for Doctrine {
    fn default() -> Self {
        Self {
            posture: Posture::Defend,
            protect: Vec::new(),
            engage: 8.0,
            retreat: 6,
            eat: 14,
            weapon: None,
            never_hit: Vec::new(),
            after: After::Resume,
        }
    }
}

impl Doctrine {
    pub fn view(&self) -> Value {
        json!({
            "posture": self.posture,
            "protect": self.protect,
            "engage": self.engage,
            "retreat": self.retreat,
            "eat": self.eat,
            "weapon": self.weapon.map(|item| item.name()),
            "never_hit": self.never_hit,
            "after": self.after,
        })
    }
}

/// What the instincts make of a tick.
pub enum Reaction {
    /// They act: the queue is on hold.
    Act(Played),
    /// The queue plays, the body looking at this point between two gestures.
    Glance(Vec3),
    /// The queue plays.
    Nothing,
}

/// A fight under way: against what, since when, and the health then.
#[derive(Debug, Clone)]
struct Fight {
    started: u64,
    health: u32,
    /// The hostiles it fought, by id, and their kinds.
    foes: Vec<(MobId, String)>,
}

/// The state of the instincts of a body from a tick to the next.
#[derive(Debug, Clone, Default)]
pub struct Instincts {
    fight: Option<Fight>,
    /// The ticks it still steps back.
    back_off: u32,
    /// The hurt ticks of its target at the last tick: they rise as a blow lands.
    target_hurt: u32,
    /// The ticks it still holds the button to eat, and its food then.
    eating: Option<(u32, u8)>,
    /// Whether it waits for Claude after a fight (`After::Ask`).
    pub held: bool,
    /// The height of the feet where it started its last pillar, while it stands on it.
    pillar_base: Option<i32>,
    /// Whether it went up its pillar to heal: it stays until healed or out of danger.
    up_to_heal: bool,
    /// The ticks no hostile was seen near while it heals up there: those at the foot of the
    /// pillar are hidden by its edge, so it comes down only once none was seen for a while.
    calm_ticks: u32,
    /// Whether it comes down its pillar: once begun, it goes down to the ground (a body two
    /// blocks up is in the reach of what strikes in melee).
    descending: bool,
    /// Whether it went up its pillar before a pack: healed, it still waits for the pack to go
    /// (coming down into it, it would be worn down again and again).
    from_pack: bool,
    /// Where the task last walked to: a body fleeing in the water swims on that way when it
    /// can, rather than back where it came from.
    pub way: Option<Vec3>,
}

/// A hostile a body sees.
struct Foe<'a> {
    id: MobId,
    mob: &'a ServerMob,
    distance: f32,
    /// Whether it hunts the body or a person it protects.
    hunting: bool,
}

impl Instincts {
    /// The orders that raise `player` on a pillar `high` blocks above where it started it,
    /// jumping and laying a block under its feet; none once up there, or with no block.
    fn pillar_up(&mut self, player: &Player, high: i32) -> Option<BotOrders> {
        let feet = feet_of(player);
        let cell = (feet + Vec3::Y * 0.01).floor().as_ivec3();
        let base = *self.pillar_base.get_or_insert(cell.y);
        if cell.y >= base + high {
            return None;
        }
        let slot = block_slot(player)?;
        // in the air above its cell, the block goes under it: the hand lays it once the ray
        // meets the face below
        Some(BotOrders {
            slot: Some(slot),
            jump: true,
            place: Some(cell),
            look_at: Some(cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5)),
            ..Default::default()
        })
    }

    /// Whether it stands up on a pillar it raised.
    fn on_pillar(&self, player: &Player) -> bool {
        let cell = (feet_of(player) + Vec3::Y * 0.01).floor().as_ivec3();
        self.pillar_base.is_some_and(|base| cell.y > base)
    }

    /// The orders of a body low on health with `foe` near: up a pillar if it can, else away;
    /// up there, it eats.
    fn retreat(&mut self, player: &Player, foe: &Foe) -> Played {
        // the blocks picked up from the last pillar may have gone to the backpack
        if !self.on_pillar(player) || self.pillar_base.is_some() {
            if let Some(actions) = blocks_to_hotbar(player) {
                return Played {
                    orders: BotOrders::default(),
                    actions,
                    trades: Vec::new(),
                };
            }
        }
        if let Some(orders) = self.pillar_up(player, RETREAT_PILLAR) {
            self.up_to_heal = true;
            self.descending = false;
            return Played {
                orders,
                actions: Vec::new(),
                trades: Vec::new(),
            };
        }
        if self.on_pillar(player) {
            self.calm_ticks = 0;
            return self.wait_up(player, Some(foe.mob.position));
        }
        self.pillar_base = None;
        flee(player, foe.mob.position)
    }

    /// The orders of a body up on its pillar while a hostile waits below (at `foe`, if seen):
    /// it eats, and watches it.
    fn wait_up(&mut self, player: &Player, foe: Option<Vec3>) -> Played {
        if player.food < MAX_FOOD {
            if let Some(played) = self.eat(player) {
                return played;
            }
        }
        Played {
            orders: BotOrders {
                look_at: foe,
                ..Default::default()
            },
            actions: Vec::new(),
            trades: Vec::new(),
        }
    }

    /// The orders of a body that comes down its pillar: it breaks the block under its feet,
    /// and falls on the next one; its blocks drop, and it picks them up as it lands.
    fn descend(&mut self, player: &Player) -> Played {
        self.eating = None;
        let cell = (feet_of(player) + Vec3::Y * 0.01).floor().as_ivec3();
        let under = cell - IVec3::Y;
        Played {
            orders: BotOrders {
                mine: Some(under),
                ..Default::default()
            },
            actions: Vec::new(),
            trades: Vec::new(),
        }
    }

    /// Forgets the life that ended: its fight, its meal and its pillar, which the body that comes
    /// back elsewhere does not stand on (over its foot, it would dig down to it).
    pub fn died(&mut self) {
        *self = Self {
            held: self.held,
            ..Default::default()
        };
    }

    /// Lets the queue go on after a fight Claude was asked about.
    pub fn release(&mut self) {
        self.held = false;
    }

    /// Whether a fight is under way.
    pub fn fighting(&self) -> bool {
        self.fight.is_some()
    }

    /// What the instincts do this tick, `progress` being where the queue is.
    pub fn react(
        &mut self,
        ctx: &SkillCtx,
        doctrine: &Doctrine,
        progress: Option<String>,
        events: &mut Vec<BodyEvent>,
    ) -> Reaction {
        let Some(player) = ctx.player() else {
            return Reaction::Nothing;
        };
        if player.is_dead() {
            self.fight = None;
            self.eating = None;
            return Reaction::Nothing;
        }
        let chunks = &ctx.world_map.chunks;
        let wet = swims(chunks, player);
        let foes = seen_foes(ctx, player, doctrine);
        // on land, what keeps to the water is no fight: it is stepped away from, never chased
        let (threats, from_water): (Vec<&Foe>, Vec<&Foe>) = foes
            .iter()
            .filter(|foe| foe.hunting && is_threat(foe, doctrine))
            .partition(|foe| wet || !in_water(chunks, foe.mob.position));
        let foes: Vec<&Foe> = foes
            .iter()
            .filter(|foe| wet || !in_water(chunks, foe.mob.position))
            .collect();

        // a fight that ended
        if threats.is_empty() || doctrine.posture != Posture::Defend {
            if let Some(fight) = self.fight.take() {
                events.push(BodyEvent::Fought {
                    summary: summary(&fight, ctx, player, progress.as_deref(), doctrine),
                });
                if doctrine.after == After::Ask && progress.is_some() {
                    self.held = true;
                    events.push(BodyEvent::NeedsChoice {
                        question: "the fight is over: the task waits; give an order, or \
                                   `body_control` `resume`"
                            .to_string(),
                    });
                }
            }
        }

        // 1. survive
        let danger = foes
            .iter()
            .copied()
            .filter(|foe| foe.distance <= DANGER)
            .min_by(|a, b| a.distance.total_cmp(&b.distance));
        let pack = threats.len() >= PACK;
        let pack_retreat = (doctrine.retreat + RECOVERY).min(MAX_HEALTH - 1);
        let low = player.health <= doctrine.retreat || (pack && player.health <= pack_retreat);
        // in the water: no pillar, no fight; away at the surface
        if wet && doctrine.posture != Posture::Ignore {
            if let Some(foe) = threats
                .iter()
                .copied()
                .min_by(|a, b| a.distance.total_cmp(&b.distance))
            {
                self.eating = None;
                return Reaction::Act(swim_away(player, foe.mob.position, self.way));
            }
        }
        if let (true, Some(foe)) = (low, danger) {
            if wet {
                return Reaction::Act(swim_away(player, foe.mob.position, self.way));
            }
            self.from_pack |= pack;
            // a meal begun up the pillar goes on there
            if !self.on_pillar(player) {
                self.eating = None;
            }
            return Reaction::Act(self.retreat(player, foe));
        }
        // up its pillar to heal: it stays while hostiles are near, until healed; then down
        if self.up_to_heal && self.on_pillar(player) {
            self.calm_ticks = match danger {
                Some(_) => 0,
                None => self.calm_ticks + 1,
            };
            let healed = player.health >= (doctrine.retreat + RECOVERY).min(MAX_HEALTH);
            // before a pack, healed is not enough: it waits for the pack to be gone a while
            self.descending |= (healed && !self.from_pack) || self.calm_ticks >= CALM_TICKS;
            if !self.descending {
                return Reaction::Act(self.wait_up(player, danger.map(|foe| foe.mob.position)));
            }
            return Reaction::Act(self.descend(player));
        }
        // off any pillar: the next one starts where it stands then
        if !self.on_pillar(player) {
            self.pillar_base = None;
            self.up_to_heal = false;
            self.descending = false;
            self.from_pack = false;
        }
        // a grab from the water within its reach: a step back from the edge
        if let Some(foe) = from_water.iter().find(|foe| within_its_reach(foe, player)) {
            return Reaction::Act(flee(player, foe.mob.position));
        }
        if !threats.is_empty() && doctrine.posture == Posture::Flee {
            let nearest = nearest(&threats);
            return Reaction::Act(flee(player, nearest.mob.position));
        }

        // 2. defend
        if !threats.is_empty() && doctrine.posture == Posture::Defend {
            self.eating = None;
            let target = nearest(&threats);
            let fight = self.fight.get_or_insert_with(|| Fight {
                started: ctx.now,
                health: player.health,
                foes: Vec::new(),
            });
            for foe in &threats {
                if !fight.foes.iter().any(|(id, _)| *id == foe.id) {
                    fight.foes.push((foe.id, foe.mob.kind.name()));
                }
            }
            return Reaction::Act(self.defend(ctx, player, target, threats.len(), doctrine));
        }

        // after a fight Claude was asked about, the task waits
        if self.held {
            return Reaction::Act(Played::default());
        }

        // 3.-5. eat, very hungry or idle; else get ready and let the task play
        let hungry = player.food <= doctrine.eat.min(MAX_FOOD - 1);
        let starving = player.food <= doctrine.eat / 2;
        if self.eating.is_some() || (hungry && (starving || progress.is_none())) {
            if let Some(played) = self.eat(player) {
                return Reaction::Act(played);
            }
        }
        // the best armour held is worn, and a shield taken in the off hand
        if foes.is_empty() && ctx.now.is_multiple_of(DRESS_EVERY) {
            if let Some(actions) = dress(player) {
                return Reaction::Act(Played {
                    orders: BotOrders::default(),
                    actions,
                    trades: Vec::new(),
                });
            }
        }
        if doctrine.posture == Posture::Defend {
            if let Some(foe) = foes
                .iter()
                .copied()
                .min_by(|a, b| a.distance.total_cmp(&b.distance))
            {
                if let Some(actions) = weapon_to_hotbar(player, doctrine) {
                    return Reaction::Act(Played {
                        orders: BotOrders::default(),
                        actions,
                        trades: Vec::new(),
                    });
                }
                return Reaction::Glance(foe.mob.position);
            }
        }
        Reaction::Nothing
    }

    /// The orders of a body that fights `target`, `hunting` hostiles hunting it.
    fn defend(
        &mut self,
        ctx: &SkillCtx,
        player: &Player,
        target: &Foe,
        hunting: usize,
        doctrine: &Doctrine,
    ) -> Played {
        let mut played = Played::default();
        match best_weapon(player, doctrine) {
            Some(slot) if slot < HOTBAR_SLOTS => played.orders.slot = Some(slot),
            Some(slot) => {
                played.actions = vec![InventoryAction::SwapWithHotbar {
                    slot,
                    hotbar: WEAPON_SLOT,
                }];
                return played;
            }
            None => {}
        }
        let feet = feet_of(player);
        let chunks = &ctx.world_map.chunks;
        let mob = target.mob;
        let eyes = player.standing_eyes();
        let at = mob.position;
        played.orders.look_at = Some(at);
        let in_reach = eyes.distance(at) <= STRIKE_REACH;
        // no blow through a player or a tamed animal: a step aside first
        if let Some(other) = in_the_line(ctx, eyes, at) {
            let along = (at - eyes).with_y(0.0).normalize_or_zero();
            let side = Vec3::new(-along.z, 0.0, along.x);
            let away = if (other - eyes).dot(side) > 0.0 {
                -side
            } else {
                side
            };
            played.orders.goal = Some(feet + away * STEP_ASIDE);
            return played;
        }
        played.orders.strike = in_reach;
        // a blow landed: a step back
        if mob.hurt_ticks > self.target_hurt {
            self.back_off = BACK_OFF_TICKS;
        }
        self.target_hurt = mob.hurt_ticks;
        let away = (player.position - at).with_y(0.0).normalize_or_zero();
        let keeps_off = mob
            .kind
            .strike()
            .is_none_or(|strike| strike.reach > STRIKE_REACH);
        let pinned = hunting >= 2 && against_wall(chunks, feet);
        if self.back_off > 0 {
            self.back_off -= 1;
            if !pinned {
                played.orders.goal = Some(feet + away * 2.0);
            }
        } else if !in_reach && !pinned {
            let mob_feet = at - Vec3::Y * mob.height / 2.0;
            played.orders.goal = Some(if keeps_off {
                // it throws: in zigzags
                let side = Vec3::new(-away.z, 0.0, away.x);
                let turn = if (ctx.now / ZIG_TICKS).is_multiple_of(2) {
                    1.5
                } else {
                    -1.5
                };
                mob_feet + side * turn
            } else {
                mob_feet
            });
            played.orders.sprint = true;
        }
        played
    }

    /// The orders of a body that eats, if it holds food.
    fn eat(&mut self, player: &Player) -> Option<Played> {
        if let Some((left, food)) = self.eating {
            if left == 0 || player.food > food {
                self.eating = None;
                return None;
            }
            self.eating = Some((left - 1, food));
            let slot = food_slot(player).filter(|slot| *slot < HOTBAR_SLOTS)?;
            return Some(Played {
                orders: BotOrders {
                    slot: Some(slot),
                    use_item: true,
                    ..Default::default()
                },
                actions: Vec::new(),
                trades: Vec::new(),
            });
        }
        let slot = food_slot(player)?;
        if slot >= HOTBAR_SLOTS {
            return Some(Played {
                orders: BotOrders::default(),
                actions: vec![InventoryAction::SwapWithHotbar {
                    slot,
                    hotbar: FOOD_SLOT,
                }],
                trades: Vec::new(),
            });
        }
        self.eating = Some((EAT_TICKS, player.food));
        Some(Played {
            orders: BotOrders {
                slot: Some(slot),
                use_item: true,
                ..Default::default()
            },
            actions: Vec::new(),
            trades: Vec::new(),
        })
    }
}

fn feet_of(player: &Player) -> Vec3 {
    player.position - Vec3::Y * player.height / 2.0
}

fn nearest<'a>(foes: &[&'a Foe<'a>]) -> &'a Foe<'a> {
    foes.iter()
        .min_by(|a, b| a.distance.total_cmp(&b.distance))
        .copied()
        .expect("one at least")
}

/// Whether a hostile that hunts is near enough to fight: within the distance of engagement,
/// or less than two seconds away at its speed.
fn is_threat(foe: &Foe, doctrine: &Doctrine) -> bool {
    let speed = foe.mob.kind.hunt().map_or(0.0, |hunt| hunt.speed);
    foe.distance <= doctrine.engage || foe.distance <= speed * 2.0
}

/// The hostiles `player` sees: in survival, only those a ray from its eyes reaches.
fn seen_foes<'a>(ctx: &'a SkillCtx, player: &Player, doctrine: &Doctrine) -> Vec<Foe<'a>> {
    let world_map = ctx.world_map;
    let eyes = player.standing_eyes();
    let honest = !player.game_mode.is_creative();
    let protected: Vec<_> = world_map
        .players
        .iter()
        .filter(|(_, other)| {
            doctrine
                .protect
                .iter()
                .any(|name| name.eq_ignore_ascii_case(&other.name))
        })
        .map(|(id, _)| *id)
        .collect();
    world_map
        .mobs
        .iter()
        .filter(|(_, mob)| {
            mob.kind.is_hostile()
                && !mob.kind.is_projectile()
                && mob.owner.is_none()
                && !doctrine
                    .never_hit
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(&mob.kind.name()))
        })
        .filter_map(|(id, mob)| {
            let distance = mob.position.distance(player.position);
            if distance > SIGHT {
                return None;
            }
            if honest && !line_of_sight(&world_map.chunks, eyes, mob.position) {
                return None;
            }
            let hunting = match mob.target {
                MobTarget::Player(prey) => prey == ctx.id || protected.contains(&prey),
                _ => false,
            };
            Some(Foe {
                id: *id,
                mob,
                distance,
                hunting,
            })
        })
        .collect()
}

/// The slot of the weapon `player` fights with: that of the doctrine, else the item that deals
/// the most damage in a second (`damage_per_second`: a slow axe that strikes hard loses to a
/// quick sword), if it deals more than a hand.
fn best_weapon(player: &Player, doctrine: &Doctrine) -> Option<u32> {
    use super::skills::{damage_per_second, hand_per_second};
    let hand = hand_per_second();
    let mut slots: Vec<(&u32, &shared::world::ItemStack)> = player
        .inventory
        .inner
        .iter()
        .filter(|(slot, _)| **slot < shared::MAX_INVENTORY_SLOTS)
        .collect();
    slots.sort_by_key(|(slot, _)| **slot);
    if let Some(weapon) = doctrine.weapon {
        if let Some((slot, _)) = slots.iter().find(|(_, stack)| stack.item_id == weapon) {
            return Some(**slot);
        }
    }
    slots
        .iter()
        .filter(|(_, stack)| damage_per_second(stack.item_id) > hand)
        .max_by_key(|(slot, stack)| {
            (
                (damage_per_second(stack.item_id) * 100.0) as u32,
                std::cmp::Reverse(**slot),
            )
        })
        .map(|(slot, _)| **slot)
}

/// The actions that put on a piece of armour held that gives more points than the one worn in
/// its slot (taking that one off first), or a shield in a free off hand: one piece at a time.
fn dress(player: &Player) -> Option<Vec<InventoryAction>> {
    use shared::players::inventory::OFFHAND_SLOT;
    let inner = &player.inventory.inner;
    for (slot, stack) in inner
        .iter()
        .filter(|(slot, _)| **slot < shared::MAX_INVENTORY_SLOTS)
    {
        if let Some(armour) = stack.item_id.armour() {
            let worn_slot = armour.piece.slot();
            let worn = inner.get(&worn_slot).and_then(|worn| worn.item_id.armour());
            match worn {
                None => return Some(vec![InventoryAction::QuickMoveSlot(*slot)]),
                Some(worn) if worn.points() < armour.points() => {
                    return Some(vec![
                        InventoryAction::QuickMoveSlot(worn_slot),
                        InventoryAction::QuickMoveSlot(*slot),
                    ])
                }
                Some(_) => {}
            }
        } else if stack.item_id == ItemId::Shield && !inner.contains_key(&OFFHAND_SLOT) {
            return Some(vec![InventoryAction::QuickMoveSlot(*slot)]);
        }
    }
    None
}

/// The action that puts the weapon on the hotbar, if it is in the backpack.
fn weapon_to_hotbar(player: &Player, doctrine: &Doctrine) -> Option<Vec<InventoryAction>> {
    let slot = best_weapon(player, doctrine).filter(|slot| *slot >= HOTBAR_SLOTS)?;
    Some(vec![InventoryAction::SwapWithHotbar {
        slot,
        hotbar: WEAPON_SLOT,
    }])
}

/// The slot of the food `player` eats first: the one that feeds most.
fn food_slot(player: &Player) -> Option<u32> {
    let mut slots: Vec<_> = player
        .inventory
        .inner
        .iter()
        .filter(|(slot, _)| **slot < shared::MAX_INVENTORY_SLOTS)
        .filter_map(|(slot, stack)| {
            let (food, _) = stack.item_id.food_value()?;
            // what poisons is left alone
            stack
                .item_id
                .food_effect()
                .is_none()
                .then_some((*slot, food))
        })
        .collect();
    slots.sort_by_key(|(slot, food)| (std::cmp::Reverse(*food), *slot));
    slots.first().map(|(slot, _)| *slot)
}

fn is_solid(chunks: &ChunkMap, cell: IVec3) -> bool {
    chunks
        .get_block(cell)
        .is_some_and(|block| !matches!(block.id.get_hitbox(), BlockHitbox::None))
}

/// Whether a solid block stands beside the feet: its back to a wall.
fn against_wall(chunks: &ChunkMap, feet: Vec3) -> bool {
    let cell = (feet + Vec3::Y * 0.01).floor().as_ivec3();
    [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
        .into_iter()
        .any(|side| is_solid(chunks, cell + side) && is_solid(chunks, cell + side + IVec3::Y))
}

/// Where a player or a tamed animal stands that a blow from `eyes` at a hostile at `at` would
/// touch: in the line of the blow, before the hostile, or where its sweep reaches.
fn in_the_line(ctx: &SkillCtx, eyes: Vec3, at: Vec3) -> Option<Vec3> {
    let world_map = ctx.world_map;
    let players = world_map
        .players
        .iter()
        .filter(|(id, other)| **id != ctx.id && !other.is_dead())
        .map(|(_, other)| other.position);
    let tamed = world_map
        .mobs
        .values()
        .filter(|mob| mob.owner.is_some())
        .map(|mob| mob.position);
    let line = at - eyes;
    let length = line.length();
    players.chain(tamed).find(|&other| {
        let along = (other - eyes).dot(line) / length.max(f32::EPSILON);
        let off = (other - eyes - line / length.max(f32::EPSILON) * along).length();
        let in_line = along > 0.0 && along < length + LINE_OF_FIRE && off < LINE_OF_FIRE;
        in_line || shared::players::melee::in_sweep(eyes, line, at, other)
    })
}

/// The action that puts blocks of the backpack on the hotbar, when the hotbar holds none.
fn blocks_to_hotbar(player: &Player) -> Option<Vec<InventoryAction>> {
    if block_slot(player).is_some() {
        return None;
    }
    let mut slots: Vec<u32> = player
        .inventory
        .inner
        .iter()
        .filter(|(slot, stack)| {
            (HOTBAR_SLOTS..shared::MAX_INVENTORY_SLOTS).contains(slot) && is_block(stack.item_id)
        })
        .map(|(slot, _)| *slot)
        .collect();
    slots.sort();
    let slot = *slots.first()?;
    Some(vec![InventoryAction::SwapWithHotbar {
        slot,
        hotbar: BLOCK_SLOT,
    }])
}

/// Whether `item` lays a full block a body may stand on.
fn is_block(item: ItemId) -> bool {
    matches!(
        item.get_default_type(),
        shared::world::ItemType::Block(block)
            if matches!(block.get_hitbox(), BlockHitbox::FullBlock)
    )
}

/// The hotbar slot of a block `player` can lay.
fn block_slot(player: &Player) -> Option<u32> {
    (0..HOTBAR_SLOTS).find(|slot| {
        player
            .inventory
            .inner
            .get(slot)
            .is_some_and(|stack| is_block(stack.item_id))
    })
}

/// Whether the body of `player` is in a liquid: it swims.
pub(crate) fn swims(chunks: &ChunkMap, player: &Player) -> bool {
    shared::players::collision::is_player_in_liquid(&player.position, player, chunks)
}

/// Whether the cell of `at` holds a liquid.
fn in_water(chunks: &ChunkMap, at: Vec3) -> bool {
    super::skills::is_liquid(chunks, at.floor().as_ivec3())
}

/// Whether `foe` is near enough to `player` to strike it, give or take a step.
fn within_its_reach(foe: &Foe, player: &Player) -> bool {
    let reach = foe.mob.kind.strike().map_or(0.0, |strike| strike.reach);
    foe.mob.position.distance(player.position) <= reach + 1.5
}

/// The orders of a body that swims away from `from` (its pilot swims at the surface, faster
/// than what hunts it there): on along `way`, where its task went, when that does not lead
/// toward `from`; across it otherwise, on the side of `way`.
fn swim_away(player: &Player, from: Vec3, way: Option<Vec3>) -> Played {
    let away = (player.position - from).with_y(0.0).normalize_or(Vec3::X);
    let heading = match way.map(|way| (way - player.position).with_y(0.0).normalize_or_zero()) {
        Some(on) if on != Vec3::ZERO && on.dot(away) >= -0.2 => (on + away).normalize_or(away),
        Some(on) if on != Vec3::ZERO => {
            let side = Vec3::new(-away.z, 0.0, away.x);
            let side = if side.dot(on) >= 0.0 { side } else { -side };
            (side * 2.0 + away).normalize_or(away)
        }
        _ => away,
    };
    Played {
        orders: BotOrders {
            goal: Some(feet_of(player) + heading * 10.0),
            sprint: true,
            jump: true,
            ..Default::default()
        },
        actions: Vec::new(),
        trades: Vec::new(),
    }
}

/// The orders of a body that runs from `from`.
fn flee(player: &Player, from: Vec3) -> Played {
    let away = (player.position - from).with_y(0.0).normalize_or(Vec3::X);
    Played {
        orders: BotOrders {
            goal: Some(feet_of(player) + away * 10.0),
            sprint: true,
            ..Default::default()
        },
        actions: Vec::new(),
        trades: Vec::new(),
    }
}

/// The line a fight is summed up in: "gnawer killed in 1.0 s, -2 health, resumed: building
/// 143/250".
fn summary(
    fight: &Fight,
    ctx: &SkillCtx,
    player: &Player,
    progress: Option<&str>,
    doctrine: &Doctrine,
) -> String {
    let seconds = (ctx.now.saturating_sub(fight.started)) as f32 / TICKS_PER_SECOND as f32;
    let (killed, left): (Vec<_>, Vec<_>) = fight
        .foes
        .iter()
        .partition(|(id, _)| !ctx.world_map.mobs.contains_key(id));
    let names = |foes: &[&(MobId, String)]| {
        foes.iter()
            .map(|(_, kind)| kind.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut parts = Vec::new();
    if !killed.is_empty() {
        parts.push(format!("{} killed", names(&killed)));
    }
    if !left.is_empty() {
        parts.push(format!("{} left or out of sight", names(&left)));
    }
    parts.push(format!("in {seconds:.1} s"));
    let lost = fight.health as i64 - player.health as i64;
    parts.push(format!("{:+} health", -lost));
    parts.push(match (progress, doctrine.after) {
        (Some(progress), After::Resume) => format!("resumed: {progress}"),
        (Some(progress), After::Ask) => format!("on hold: {progress}"),
        (None, _) => "nothing to resume".to_string(),
    });
    parts.join(", ")
}
