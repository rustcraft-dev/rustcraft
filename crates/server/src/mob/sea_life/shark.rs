//! The shark (`docs/rfcs/living-sea.md`, L14, decision D6: a danger chosen, not suffered): a
//! predator of the deep open water that never comes into the shallows. It cruises through the
//! mid water (`MobAction::Walk`) and goes after the fish it sees (`super::hunt`, its
//! `ServerMob::prey`). A player swimming near it, not in a boat, it stalks: it circles them at
//! the surface, its dorsal fin out of the water, for a while (`MobAction::Chase`, the time left
//! in `ServerMob::attack_wait`), then lunges (`MobAction::Attack`) and bites once, and swims
//! off to rest (`attack_wait` again) before it may stalk anyone again. Struck, it turns on who
//! struck it, until it is hurt enough (`FLEES_HURT`), when it flees.
//!
//! It keeps to water deeper than `SHALLOW` blocks: a way that leads into shallower water is
//! shut to it (`swim`), and it turns back, giving up its prey.

use std::ops::Range;

use bevy::math::Vec3;
use bevy::platform::collections::HashMap;
use rand::Rng;
use shared::{
    messages::PlayerId,
    players::Player,
    world::{
        hostiles::{Difficulty, Strike},
        ChunkMap, MobAction, MobTarget, ServerMob,
    },
};

use super::super::giants::whale::water_column;
use super::{go_on, head_for, spot_around, swim_to, ticks, Water};

/// The deepest water a shark never goes into, in blocks: it keeps to deeper.
pub const SHALLOW: f32 = 8.0;
/// How fast it cruises, goes after a fish, circles its prey, lunges and flees, in blocks per
/// second.
const CRUISE: f32 = 2.5;
const HUNT: f32 = 5.0;
const CIRCLE: f32 = 4.0;
const LUNGE: f32 = 7.5;
const FLEE: f32 = 7.0;
/// How far it sees a swimmer, and how far one gets before it gives up.
pub const SIGHT: f32 = 20.0;
const LOST: f32 = 32.0;
/// The radius of its circles around its prey, in blocks, and how long it circles before its
/// lunge: a lap takes about 7 s.
const CIRCLE_RADIUS: f32 = 4.5;
pub const CIRCLING: Range<u32> = ticks(10.0)..ticks(16.0);
/// The longest a lunge lasts before it gives up, and how long it rests after a bite or a miss
/// before it may stalk again.
const LUNGE_TICKS: u32 = ticks(3.0);
const REST: Range<u32> = ticks(15.0)..ticks(30.0);
/// Its bite: a hurt a player feels, a short push.
pub const BITE: Strike = Strike {
    damage: 4,
    reach: 0.5,
    cooldown: ticks(1.0),
    knock_back: 3.0,
};
/// The share of its health it loses before it flees rather than turning on who struck it.
const FLEES_HURT: f32 = 0.5;

/// One step of a shark in the water.
pub(super) fn act(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &mut HashMap<PlayerId, Player>,
    difficulty: Difficulty,
    water: Water,
    delta: f32,
    rng: &mut impl Rng,
) {
    // struck: it turns on who struck it, or flees once hurt enough
    if mob.action == MobAction::Flee {
        let hurt = mob.damage as f32 >= mob.max_health() as f32 * FLEES_HURT;
        if !hurt && difficulty.has_hostiles() {
            if let MobTarget::Player(id) = mob.target {
                mob.prey = None;
                return lunge_at(mob, id);
            }
        }
        if super::flee(mob, chunks, players, deep(water), FLEE, delta, rng) {
            return;
        }
        return rest_away(mob, chunks, None, rng);
    }
    match (mob.action, mob.target) {
        (MobAction::Chase, MobTarget::Player(id)) => {
            circle(mob, chunks, players, id, water, delta, rng)
        }
        (MobAction::Attack, MobTarget::Player(id)) => {
            lunge(mob, chunks, players, difficulty, id, water, delta, rng)
        }
        _ => cruise(mob, chunks, players, difficulty, delta, rng),
    }
}

/// The water of a shark kept off the floor.
fn deep(water: Water) -> Water {
    Water {
        low: water.at(0.15),
        ..water
    }
}

/// Whether the water at `at` is deeper than `SHALLOW`.
pub fn deep_enough(chunks: &ChunkMap, at: Vec3) -> bool {
    water_column(chunks, at, at.y).is_some_and(|(surface, floor)| surface - floor > SHALLOW)
}

/// Swims `distance` toward `to`, as every creature of the sea (`super::swim_to`), but never
/// into water as shallow as `SHALLOW`. Returns whether it moved.
fn swim(mob: &mut ServerMob, chunks: &ChunkMap, to: Vec3, distance: f32) -> bool {
    let towards = (to - mob.position).normalize_or_zero();
    let ahead = mob.position + towards * (distance + mob.width);
    if !deep_enough(chunks, ahead) {
        return false;
    }
    swim_to(mob, chunks, to, distance, false)
}

/// The player `mob` would stalk: the nearest one within `SIGHT` swimming in deep water, not in a
/// boat, who may be hurt.
fn prey_near(
    mob: &ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
) -> Option<PlayerId> {
    players
        .values()
        .filter(|player| is_prey(player, chunks))
        .map(|player| (player.id, player.position.distance(mob.position)))
        .filter(|&(_, distance)| distance < SIGHT)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// Whether a shark may go after `player`: alive, not a spectator nor in creative, in the water
/// and in water deep enough for a shark, and not riding (a boat keeps one safe).
pub fn is_prey(player: &Player, chunks: &ChunkMap) -> bool {
    !player.is_dead()
        && !player.game_mode.is_spectator()
        && player.game_mode.takes_damage()
        && player.riding.is_none()
        && deep_enough(chunks, player.position)
}

/// Cruising: after its fish if it has one, else on through the mid water of the deep sea; a
/// swimmer seen, once it is rested, it starts to stalk.
fn cruise(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    difficulty: Difficulty,
    delta: f32,
    rng: &mut impl Rng,
) {
    if difficulty.has_hostiles() && mob.attack_wait == 0 {
        if let Some(id) = prey_near(mob, chunks, players) {
            mob.prey = None;
            mob.action = MobAction::Chase;
            mob.target = MobTarget::Player(id);
            mob.attack_wait = rng.gen_range(CIRCLING);
            return;
        }
    }
    if mob.prey.is_some() {
        if let MobTarget::Position(fish) = mob.target {
            mob.action = MobAction::Walk;
            if !swim(mob, chunks, fish, HUNT * delta) {
                mob.prey = None;
                return rest_away(mob, chunks, None, rng);
            }
            return;
        }
    }
    if mob.action == MobAction::Walk && cruise_on(mob, chunks, delta) {
        return;
    }
    let band = |w: Water, r: &mut dyn FnMut(Range<f32>) -> f32| r(w.at(0.3)..w.at(0.8));
    let spot = (0..3)
        .filter_map(|_| spot_around(mob, chunks, mob.position, 8.0..18.0, band, rng))
        .find(|&spot| deep_enough(chunks, spot));
    head_for(mob, spot);
}

/// One step on its way while cruising, kept out of the shallows; whether it is still on its way.
fn cruise_on(mob: &mut ServerMob, chunks: &ChunkMap, delta: f32) -> bool {
    let MobTarget::Position(spot) = mob.target else {
        return false;
    };
    let towards = (spot - mob.position).normalize_or_zero();
    if !deep_enough(
        chunks,
        mob.position + towards * (CRUISE * delta + mob.width),
    ) {
        return false;
    }
    go_on(mob, chunks, CRUISE, delta, false)
}

/// Circling its prey at the surface, the fin out, until the time of its circling is out
/// (`attack_wait`): then it lunges. It gives up a prey that left the deep water or the water,
/// boarded a boat or got away.
#[allow(clippy::too_many_arguments)]
fn circle(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    id: PlayerId,
    water: Water,
    delta: f32,
    rng: &mut impl Rng,
) {
    let Some(player) = players
        .get(&id)
        .filter(|player| is_prey(player, chunks))
        .filter(|player| player.position.distance(mob.position) < LOST)
    else {
        return rest_away(mob, chunks, None, rng);
    };
    if mob.attack_wait == 0 {
        return lunge_at(mob, id);
    }
    let centre = player.position.with_y(water.high);
    let to = super::birds::on_circle(mob.position.with_y(water.high), centre, CIRCLE * delta)
        .with_y(water.high);
    let to = around(to, centre, CIRCLE_RADIUS);
    if !swim(mob, chunks, to, CIRCLE * delta) {
        // its circle runs into the shallows: it gives up
        rest_away(mob, chunks, Some(player.position), rng);
    }
}

/// `at` brought to `radius` of `centre` along the level.
fn around(at: Vec3, centre: Vec3, radius: f32) -> Vec3 {
    let out = (at - centre).with_y(0.0);
    let held = out.length().clamp(radius * 0.8, radius * 1.2);
    centre + out.normalize_or(Vec3::X) * held + Vec3::Y * (at.y - centre.y)
}

/// Starts the lunge of `mob` at the player `id`.
fn lunge_at(mob: &mut ServerMob, id: PlayerId) {
    mob.action = MobAction::Attack;
    mob.target = MobTarget::Player(id);
    mob.action_ticks = LUNGE_TICKS;
    mob.attack_wait = 0;
}

/// The lunge: straight at its prey, fast, and a bite once in reach; then it swims off to rest,
/// as after a miss.
#[allow(clippy::too_many_arguments)]
fn lunge(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &mut HashMap<PlayerId, Player>,
    difficulty: Difficulty,
    id: PlayerId,
    water: Water,
    delta: f32,
    rng: &mut impl Rng,
) {
    mob.action_ticks = mob.action_ticks.saturating_sub(1);
    let Some(player) = players
        .get_mut(&id)
        .filter(|player| !player.is_dead() && player.riding.is_none())
    else {
        return rest_away(mob, chunks, None, rng);
    };
    let at = player.position;
    let bite = Strike {
        damage: difficulty.strike_damage(BITE.damage),
        reach: BITE.reach,
        ..BITE
    };
    if difficulty.has_hostiles()
        && super::super::hostile::distance(mob, player) <= bite.reach + mob.width / 2.0
    {
        let bite = Strike {
            reach: bite.reach + mob.width / 2.0,
            ..bite
        };
        mob.attack_wait = 0;
        super::super::hostile::strike_in_reach(mob, player, &bite);
        return rest_away(mob, chunks, Some(at), rng);
    }
    let to = at.with_y(at.y.clamp(water.low, water.high));
    if mob.action_ticks == 0 || !swim(mob, chunks, to, LUNGE * delta) {
        rest_away(mob, chunks, Some(at), rng);
    }
}

/// Sends `mob` off through the deep water, away from `from` if given, and rests it from
/// stalking a while.
fn rest_away(mob: &mut ServerMob, chunks: &ChunkMap, from: Option<Vec3>, rng: &mut impl Rng) {
    mob.prey = None;
    mob.attack_wait = rng.gen_range(REST);
    let away = from
        .map(|from| (mob.position - from).with_y(0.0).normalize_or_zero())
        .unwrap_or(Vec3::ZERO);
    let band = |w: Water, r: &mut dyn FnMut(Range<f32>) -> f32| r(w.at(0.3)..w.at(0.7));
    let spot = (0..4)
        .filter_map(|_| {
            spot_around(
                mob,
                chunks,
                mob.position + away * 12.0,
                2.0..10.0,
                band,
                rng,
            )
        })
        .find(|&spot| deep_enough(chunks, spot));
    head_for(mob, spot);
    if mob.action == MobAction::Idle {
        mob.target = MobTarget::None;
    }
}
