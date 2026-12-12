//! The instincts of a body: a pyramid weighed at every tick, before its queue of tasks.
//!
//! 1. Survive: health under the threshold of retreat with a hostile near: up on a pillar of
//!    three blocks if it holds blocks, else away at a run; it eats once out of reach.
//! 2. Defend: a hostile hunts the body or a person it protects, within the distance of
//!    engagement or less than two seconds away: the best weapon in hand, at it, a blow as soon
//!    as it is in reach, a step back after each blow. Against a pack (two or more hunting it),
//!    its back to a wall, or up on a pillar of two blocks; against one that keeps its distance
//!    (it throws), the distance closed in zigzags.
//! 3. Get ready: a hostile seen further off: the weapon put on the hotbar, and a look at it
//!    between two gestures of the task.
//! 4. The task: the queue of skills, put on hold (never dropped) while an instinct acts, picked
//!    up where it was.
//! 5. Eat: hungry and nothing to do, or very hungry.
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
/// How high a pillar of retreat is, and one against a pack, in blocks.
const RETREAT_PILLAR: i32 = 3;
const PACK_PILLAR: i32 = 2;
/// The hotbar slot a weapon or a food taken from the backpack goes to.
const WEAPON_SLOT: u32 = 0;
const FOOD_SLOT: u32 = HOTBAR_SLOTS - 2;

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

/// What a body does once a fight is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum After {
    /// It picks its task up where it was.
    #[default]
    Resume,
    /// It waits for Claude to tell it to go on.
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
        if let Some(orders) = self.pillar_up(player, RETREAT_PILLAR) {
            return Played {
                orders,
                actions: Vec::new(),
            };
        }
        if self.on_pillar(player) {
            let food = food_slot(player).filter(|slot| *slot < HOTBAR_SLOTS);
            return Played {
                orders: BotOrders {
                    slot: food,
                    use_item: food.is_some() && player.food < MAX_FOOD,
                    look_at: Some(foe.mob.position),
                    ..Default::default()
                },
                actions: Vec::new(),
            };
        }
        self.pillar_base = None;
        flee(player, foe.mob.position)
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
        let foes = seen_foes(ctx, player, doctrine);
        let threats: Vec<&Foe> = foes
            .iter()
            .filter(|foe| foe.hunting && is_threat(foe, doctrine))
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
            .filter(|foe| foe.distance <= DANGER)
            .min_by(|a, b| a.distance.total_cmp(&b.distance));
        let low = player.health <= doctrine.retreat;
        if let (true, Some(foe)) = (low, danger) {
            self.eating = None;
            return Reaction::Act(self.retreat(player, foe));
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

        // no danger: the next pillar starts where it stands then
        if !self.on_pillar(player) {
            self.pillar_base = None;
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
        if doctrine.posture == Posture::Defend {
            if let Some(foe) = foes.iter().min_by(|a, b| a.distance.total_cmp(&b.distance)) {
                if let Some(actions) = weapon_to_hotbar(player, doctrine) {
                    return Reaction::Act(Played {
                        orders: BotOrders::default(),
                        actions,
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
        // against a pack: its back to a wall, or up on a pillar
        if hunting >= 2 && !against_wall(chunks, feet) {
            if let Some(pillar) = self.pillar_up(player, PACK_PILLAR) {
                played.orders = pillar;
                return played;
            }
        }
        let mob = target.mob;
        let eyes = player.standing_eyes();
        let at = mob.position;
        played.orders.look_at = Some(at);
        let in_reach = eyes.distance(at) <= STRIKE_REACH;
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
        let pinned = hunting >= 2 && (against_wall(chunks, feet) || self.on_pillar(player));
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

/// The slot of the weapon `player` fights with: that of the doctrine, else the item that
/// strikes hardest, if it strikes harder than a hand.
fn best_weapon(player: &Player, doctrine: &Doctrine) -> Option<u32> {
    let hand = ItemId::attack_damage(&ItemId::Dirt);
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
        .filter(|(_, stack)| stack.item_id.attack_damage() > hand)
        .max_by_key(|(slot, stack)| (stack.item_id.attack_damage(), std::cmp::Reverse(**slot)))
        .map(|(slot, _)| **slot)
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

/// The hotbar slot of a block `player` can lay.
fn block_slot(player: &Player) -> Option<u32> {
    (0..HOTBAR_SLOTS).find(|slot| {
        player.inventory.inner.get(slot).is_some_and(|stack| {
            matches!(
                stack.item_id.get_default_type(),
                shared::world::ItemType::Block(_)
            )
        })
    })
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
