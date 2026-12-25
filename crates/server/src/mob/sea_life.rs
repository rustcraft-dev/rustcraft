//! The creatures of the living sea (`MobKind::is_sea_creature`, `docs/rfcs/living-sea.md`, L12),
//! each with a few readable habits rather than a simulation:
//!
//! - the dolphin cruises near the surface in pods (`gather`), leaps out of the water in arcs,
//!   and for a while escorts a player swimming or in a boat (`MobAction::Chase`), then goes its
//!   way and rests from escorting (`ESCORT_REST`); struck, it swims away, never at the striker;
//! - the sea turtle glides slowly over the floor of the shallows, and comes up to breathe at
//!   the surface every minute or so (`BREATH_EVERY`), its countdown in `attack_wait`;
//! - the manta ray glides through the mid water in long legs, beating its wings slowly;
//! - the stingray lies flat on the floor, shuffles a little now and then, and darts away from
//!   a player who comes close;
//! - the jellyfish drifts slowly, pulsing, and stings lightly who touches it (`STING`): a small
//!   hurt, no knock back;
//! - the octopus sits still on the floor, where the clients blend it to the colour of the
//!   floor, crawls a little now and then, and jets away, the clients drawing its ink, from a
//!   player who comes close or fast, or who strikes it.
//!
//! The crab, the one that walks, lives as the other animals do (`behavior`), but sideways
//! (`sidle`), on the sea floor as well as on the beach (`floor_under`), and pinches who strikes it (`MobKind::strikes_back`, its numbers in `mobs.ron`).
//!
//! The birds of the sea, the gull and the gannet, fly by themselves (`birds`); the shark, a
//! predator of the deep open water only, has a mind of its own (`shark`); the gannet and the
//! shark go after the fish (`hunt`).
//!
//! Out of the water a swimmer flops toward it (`swim::flop`), but a dolphin in mid leap, which
//! flies on along its arc (`leap_on`).
//!
//! The wild ones come by themselves (`spawning_system`): every `SPAWN_INTERVAL_TICKS`, each
//! player has a chance of a group of the kind that suits a spot of the ring around it
//! (`suited`, by the depth of the water, the floor and the temperature), under the caps of the
//! zone and of the world, and they go once every player is far (`DESPAWN_DISTANCE`), unless
//! hatched from an egg or summoned (`ServerMob::hatched`).

use std::f32::consts::{FRAC_PI_2, TAU};
use std::ops::Range;

use bevy::math::{ops::atan2, IVec3, Quat, Vec3};
use bevy::platform::collections::HashMap;
use bevy_ecs::system::{Res, ResMut};
use rand::Rng;
use shared::{
    messages::PlayerId,
    players::{movement::is_terrain_loaded, Player},
    world::{
        hostiles::{is_night, Difficulty, Strike},
        BlockHitbox, BlockId, ChunkMap, Globes, MobAction, MobId, MobKind,
        MobKind::*,
        MobTarget, ServerMob, SEA_LEVEL,
    },
    TICKS_PER_SECOND,
};

use super::behavior::may_move_to;
use super::giants::whale::water_column;
use super::sleep::AwakeMobs;
use crate::init::ServerTime;
use crate::world::{data::ServerWorldMap, simulation::LoadedGenerator};

const fn ticks(seconds: f32) -> u32 {
    (seconds * TICKS_PER_SECOND as f32) as u32
}

/// How fast each swims about, and flees, in blocks per second.
const DOLPHIN_SPEED: f32 = 4.5;
const DOLPHIN_FLEE: f32 = 7.0;
const TURTLE_SPEED: f32 = 1.0;
const TURTLE_FLEE: f32 = 2.5;
const MANTA_SPEED: f32 = 2.0;
const MANTA_FLEE: f32 = 4.5;
const STINGRAY_SPEED: f32 = 1.0;
const STINGRAY_FLEE: f32 = 4.0;
const JELLY_SPEED: f32 = 0.35;
const OCTOPUS_SPEED: f32 = 0.8;
const OCTOPUS_FLEE: f32 = 5.0;
/// A creature fleeing calms down once its threat is this far, in blocks.
const CALM_DISTANCE: f32 = 14.0;
/// A creature within this of its spot is there.
const ARRIVED: f32 = 0.6;
/// The longest a creature swims toward one spot, before it picks another.
const LEG_TICKS: u32 = ticks(12.0);

/// The dolphins: how far a pod keeps together, how far a dolphin sees a swimmer or a boat it
/// escorts, how long it escorts one, how far it lets it go before it gives up, and how long it
/// goes its way before it escorts again.
const POD_DISTANCE: f32 = 24.0;
const POD_SPREAD: f32 = 4.0;
const ESCORT_SIGHT: f32 = 20.0;
const ESCORT_TICKS: Range<u32> = ticks(20.0)..ticks(40.0);
const ESCORT_LOST: f32 = 40.0;
const ESCORT_REST: Range<u32> = ticks(40.0)..ticks(90.0);
/// The fastest a dolphin keeps up with whom it escorts, in blocks per second.
const ESCORT_SPEED: f32 = 8.0;
/// The chance, each tick near the surface, that a dolphin swimming leaps: about every 6 s.
const LEAP_CHANCE: f64 = 1.0 / 120.0;
/// How fast it leaves the water, up and forward, in blocks per second: an arc about 1.7 blocks
/// high and 4 long.
const LEAP_RISE: f32 = 10.0;
const LEAP_FORWARD: f32 = 6.0;

/// The sea turtle: the seconds between two breaths, and how long it stays at the surface.
const BREATH_EVERY: Range<u32> = ticks(40.0)..ticks(90.0);
const BREATHING: u32 = ticks(3.0);

/// The stingray and the octopus: how long they rest on the floor between two moves, how near a
/// player frightens them, and, for the octopus, how near a player coming fast does, and how
/// fast that is, in blocks per second.
const REST_TICKS: Range<u32> = ticks(8.0)..ticks(25.0);
const STINGRAY_SCARE: f32 = 3.0;
const OCTOPUS_SCARE: f32 = 2.5;
const OCTOPUS_RUSH_SCARE: f32 = 7.0;
const RUSH_SPEED: f32 = 4.0;
/// How long a fright makes them dart away.
const DART_TICKS: u32 = ticks(2.5);

/// The jellyfish's sting: a small hurt to who touches it, without knock back, its reach beyond
/// the side of its box.
const STING: Strike = Strike {
    damage: 1,
    reach: 0.15,
    cooldown: ticks(1.0),
    knock_back: 0.0,
};

/// One step of a creature of the sea that swims (`MobKind::is_aquatic`, not the crab).
pub fn act(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &mut HashMap<PlayerId, Player>,
    difficulty: Difficulty,
    delta: f32,
    rng: &mut impl Rng,
) {
    let Some(water) = water_column(chunks, mob.position, mob.position.y) else {
        if mob.kind == Dolphin && !mob.on_ground {
            return leap_on(mob, chunks, delta);
        }
        return super::swim::flop(mob, chunks, rng);
    };
    mob.velocity = Vec3::ZERO;
    let water = Water::of(mob, water);
    match mob.kind {
        Dolphin => dolphin(mob, chunks, players, water, delta, rng),
        SeaTurtle => turtle(mob, chunks, players, water, delta, rng),
        MantaRay => manta(mob, chunks, players, water, delta, rng),
        Stingray => stingray(mob, chunks, players, water, delta, rng),
        Jellyfish => jellyfish(mob, chunks, players, difficulty, delta, rng),
        Octopus => octopus(mob, chunks, players, water, delta, rng),
        Shark => shark::act(mob, chunks, players, difficulty, water, delta, rng),
        _ => {}
    }
}

/// The water a creature swims in: where its centre may go, from lying on the floor to just
/// under the surface.
#[derive(Clone, Copy, Debug)]
struct Water {
    /// The heights of the centre of the creature lying on the floor and just under the surface.
    low: f32,
    high: f32,
}

impl Water {
    fn of(mob: &ServerMob, (surface, floor): (f32, f32)) -> Self {
        let half = mob.height / 2.0 + 0.02;
        Self {
            low: floor + half,
            high: (surface - half).max(floor + half),
        }
    }

    /// The height `share` of the way from the floor to the surface.
    fn at(self, share: f32) -> f32 {
        self.low + (self.high - self.low) * share.clamp(0.0, 1.0)
    }
}

/// A spot around `from` within `reach` along the level, in water that lets a creature of
/// `mob`'s box swim there, at the height `band` picks in its water, if one is found in a few
/// tries.
fn spot_around(
    mob: &ServerMob,
    chunks: &ChunkMap,
    from: Vec3,
    reach: Range<f32>,
    band: impl Fn(Water, &mut dyn FnMut(Range<f32>) -> f32) -> f32,
    rng: &mut impl Rng,
) -> Option<Vec3> {
    (0..6).find_map(|_| {
        let angle = rng.gen_range(0.0..TAU);
        let at = from + Vec3::new(angle.sin(), 0.0, angle.cos()) * rng.gen_range(reach.clone());
        let column = water_column(chunks, at, mob.position.y)
            .or_else(|| water_column(chunks, at, from.y))?;
        let water = Water::of(mob, column);
        let y = band(water, &mut |range: Range<f32>| {
            if range.is_empty() {
                range.start
            } else {
                rng.gen_range(range)
            }
        });
        Some(at.with_y(y))
    })
}

/// Swims `distance` toward `to`, if the water lets it, turned its way and pitched with its
/// climb (but a `flat` one, which stays level); along the level, or up or down only, when that
/// way is shut. Returns whether it moved.
fn swim_to(mob: &mut ServerMob, chunks: &ChunkMap, to: Vec3, distance: f32, flat: bool) -> bool {
    let towards = to - mob.position;
    if towards.length_squared() < 1e-6 {
        return false;
    }
    let step = towards.normalize() * distance.min(towards.length());
    for step in [step, step.with_y(0.0), Vec3::Y * step.y] {
        if step.length_squared() < 1e-8 {
            continue;
        }
        let moved = mob.position + step;
        if super::swim::in_water_at(mob, chunks, moved) && may_move_to(mob, chunks, moved) {
            mob.position = moved;
            if step.x != 0.0 || step.z != 0.0 {
                let yaw = atan2(step.x, step.z);
                let pitch = if flat {
                    0.0
                } else {
                    atan2(step.y, step.with_y(0.0).length()).clamp(-0.6, 0.6)
                };
                mob.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
            }
            return true;
        }
    }
    false
}

/// The yaw `mob` faces.
fn yaw_of(mob: &ServerMob) -> f32 {
    let forward = mob.rotation * Vec3::Z;
    atan2(forward.x, forward.z)
}

/// The player `mob` flees, while it is near.
fn threat(mob: &ServerMob, players: &HashMap<PlayerId, Player>) -> Option<Vec3> {
    let MobTarget::Player(id) = mob.target else {
        return None;
    };
    players
        .get(&id)
        .map(|player| player.position)
        .filter(|at| at.distance(mob.position) < CALM_DISTANCE)
}

/// One step of a creature fleeing its threat, at `speed`, in its water, for its `action_ticks`
/// if it has any; returns whether it still flees.
fn flee(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    water: Water,
    speed: f32,
    delta: f32,
    rng: &mut impl Rng,
) -> bool {
    let Some(threat) = threat(mob, players) else {
        return false;
    };
    if mob.action_ticks > 0 {
        mob.action_ticks -= 1;
        if mob.action_ticks == 0 {
            return false;
        }
    }
    let away = (mob.position - threat).with_y(0.0).normalize_or_zero();
    let away = if away == Vec3::ZERO {
        Vec3::new(rng.gen_range(-1.0..1.0), 0.0, rng.gen_range(-1.0..1.0)).normalize_or_zero()
    } else {
        away
    };
    let to = (mob.position + away * 4.0).with_y(mob.position.y.clamp(water.low, water.high));
    let flat = matches!(mob.kind, Stingray | SeaTurtle | MantaRay);
    if !swim_to(mob, chunks, to, speed * delta, flat) {
        // cornered: anywhere else
        let aside = Vec3::new(rng.gen_range(-1.0..1.0), 0.0, rng.gen_range(-1.0..1.0));
        swim_to(mob, chunks, mob.position + aside * 4.0, speed * delta, flat);
    }
    true
}

/// Sends `mob` on its way to `spot`, for `LEG_TICKS` at most.
fn head_for(mob: &mut ServerMob, spot: Option<Vec3>) {
    match spot {
        Some(spot) => {
            mob.action = MobAction::Walk;
            mob.target = MobTarget::Position(spot);
            mob.action_ticks = LEG_TICKS;
        }
        None => {
            mob.action = MobAction::Idle;
            mob.target = MobTarget::None;
            mob.action_ticks = ticks(1.0);
        }
    }
}

/// One step toward the spot of a creature on its way (`head_for`), at `speed`; returns whether
/// it is still on its way, not there nor stopped.
fn go_on(mob: &mut ServerMob, chunks: &ChunkMap, speed: f32, delta: f32, flat: bool) -> bool {
    let MobTarget::Position(spot) = mob.target else {
        return false;
    };
    mob.action_ticks = mob.action_ticks.saturating_sub(1);
    if mob.action_ticks == 0 || spot.distance(mob.position) < ARRIVED {
        return false;
    }
    swim_to(mob, chunks, spot, speed * delta, flat)
}

// The dolphin

fn dolphin(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    water: Water,
    delta: f32,
    rng: &mut impl Rng,
) {
    let near_surface = |share: &mut dyn FnMut(Range<f32>) -> f32, w: Water| {
        share(w.at(0.75).max(w.high - 2.5)..w.high)
    };
    // Back from a leap, its back is still above the surface, where no step of the swim fits it:
    // it sinks to the depth it swims at, or it would lie there until its next leap
    if mob.position.y > water.high {
        let sunk = mob
            .position
            .with_y((mob.position.y - DOLPHIN_SPEED * delta).max(water.high));
        if may_move_to(mob, chunks, sunk) {
            mob.position = sunk;
        }
    }
    if mob.action == MobAction::Flee {
        if flee(mob, chunks, players, water, DOLPHIN_FLEE, delta, rng) {
            return;
        }
        let spot = spot_around(
            mob,
            chunks,
            mob.position,
            8.0..16.0,
            |w, r| near_surface(r, w),
            rng,
        );
        return head_for(mob, spot);
    }
    // a swimmer or a boat near catches its eye, when it is not resting from the last
    if mob.action != MobAction::Chase && mob.attack_wait == 0 {
        if let Some(id) = escorted(mob, chunks, players) {
            mob.action = MobAction::Chase;
            mob.target = MobTarget::Player(id);
            mob.action_ticks = rng.gen_range(ESCORT_TICKS);
        }
    }
    let speed = if mob.action == MobAction::Chase {
        match escort(mob, players, water) {
            Some((to, speed)) => {
                swim_to(mob, chunks, to, speed * delta, false);
                speed
            }
            None => {
                mob.attack_wait = rng.gen_range(ESCORT_REST);
                let spot = spot_around(
                    mob,
                    chunks,
                    mob.position,
                    10.0..18.0,
                    |w, r| near_surface(r, w),
                    rng,
                );
                head_for(mob, spot);
                return;
            }
        }
    } else {
        if !go_on(mob, chunks, DOLPHIN_SPEED, delta, false) {
            // on ahead, bending its way
            let yaw = yaw_of(mob) + rng.gen_range(-1.0..1.0);
            let ahead = mob.position + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * 8.0;
            let spot = spot_around(mob, chunks, ahead, 2.0..8.0, |w, r| near_surface(r, w), rng);
            head_for(mob, spot);
            if mob.action == MobAction::Idle {
                mob.action = MobAction::Walk;
            }
        }
        DOLPHIN_SPEED
    };
    // leaps from just under the surface, swimming fast
    if speed >= DOLPHIN_SPEED * 0.8
        && water.high - mob.position.y < 1.0
        && rng.gen_bool(LEAP_CHANCE)
    {
        leap(mob, chunks, water);
    }
}

/// The player `mob` would escort: the nearest one within `ESCORT_SIGHT` swimming or in a boat.
fn escorted(
    mob: &ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
) -> Option<PlayerId> {
    players
        .values()
        .filter(|player| !player.is_dead() && !player.game_mode.is_spectator())
        .filter(|player| player.position.distance(mob.position) < ESCORT_SIGHT)
        .filter(|player| {
            player.riding.is_some_and(|riding| riding.kind == Boat)
                || super::behavior::is_in_water(chunks, player.position)
        })
        .min_by(|a, b| {
            a.position
                .distance(mob.position)
                .total_cmp(&b.position.distance(mob.position))
        })
        .map(|player| player.id)
}

/// Where a dolphin escorting its player swims to, and how fast: beside it, a little ahead,
/// on its side of it, just under the surface; none once the escort is over or the player gone.
fn escort(
    mob: &mut ServerMob,
    players: &HashMap<PlayerId, Player>,
    water: Water,
) -> Option<(Vec3, f32)> {
    mob.action_ticks = mob.action_ticks.saturating_sub(1);
    let MobTarget::Player(id) = mob.target else {
        return None;
    };
    let player = players.get(&id).filter(|player| !player.is_dead())?;
    let distance = player.position.distance(mob.position);
    if mob.action_ticks == 0 || distance > ESCORT_LOST {
        return None;
    }
    let heading = player.velocity.with_y(0.0).normalize_or(Vec3::Z);
    let side = heading.cross(Vec3::Y);
    // each dolphin of a pod on its own side, by the side it came from
    let flank = if side.dot(mob.position - player.position) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let to = player.position + heading * 2.0 + side * flank * 3.0;
    let to = to.with_y(to.y.clamp(water.low, water.high).max(water.high - 2.0));
    let speed = (to.distance(mob.position) * 1.5).clamp(2.0, ESCORT_SPEED);
    Some((to, speed))
}

/// The dolphin `mob`, just under the surface, leaps: it rises out of the water fast, which its
/// fall then brings it back into (`leap_on`).
fn leap(mob: &mut ServerMob, chunks: &ChunkMap, water: Water) {
    let out = mob.position.with_y(water.high + mob.height / 2.0 + 0.1);
    if !may_move_to(mob, chunks, out) {
        return;
    }
    mob.position = out;
    mob.velocity.y = LEAP_RISE;
    mob.on_ground = false;
    mob.rotation = Quat::from_rotation_y(yaw_of(mob)) * Quat::from_rotation_x(-0.7);
}

/// A dolphin in mid leap flies on along its arc, its nose following it, until it is back in the
/// water; its fall is the mobs' gravity (`behavior::apply_gravity`).
fn leap_on(mob: &mut ServerMob, chunks: &ChunkMap, delta: f32) {
    let yaw = yaw_of(mob);
    let forward = Vec3::new(yaw.sin(), 0.0, yaw.cos());
    let moved = mob.position + forward * LEAP_FORWARD * delta;
    if may_move_to(mob, chunks, moved) {
        mob.position = moved;
    }
    let pitch = atan2(mob.velocity.y, LEAP_FORWARD).clamp(-1.2, 1.2);
    mob.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
}

/// Keeps the dolphins of each pod together: a dolphin cruising on its own (`MobAction::Walk`)
/// farther than `POD_SPREAD` from the middle of the dolphins around it heads back there. Only
/// the awake ones are looked at, every second of each, in loaded terrain (as in `swim::school`).
pub fn gather(mobs: &mut HashMap<MobId, ServerMob>, awake: &AwakeMobs, chunks: &ChunkMap) {
    let dolphins: Vec<(MobId, Vec3, bool)> = awake
        .iter(mobs)
        .filter(|(_, mob)| mob.kind == Dolphin)
        .map(|(id, mob)| {
            let choosing = mob.action == MobAction::Walk
                && mob.action_ticks % TICKS_PER_SECOND as u32 == 0
                && is_terrain_loaded(mob.position, chunks);
            (id, mob.position, choosing)
        })
        .collect();
    for &(id, position, choosing) in &dolphins {
        if !choosing {
            continue;
        }
        let pod: Vec<Vec3> = dolphins
            .iter()
            .filter(|&&(other, ..)| other != id)
            .map(|&(_, at, _)| chunks.globes().nearest(position, at))
            .filter(|at| at.distance(position) < POD_DISTANCE)
            .collect();
        if pod.is_empty() {
            continue;
        }
        let middle = pod.iter().sum::<Vec3>() / pod.len() as f32;
        if middle.with_y(0.0).distance(position.with_y(0.0)) < POD_SPREAD * 2.0 {
            continue;
        }
        if let Some(mob) = mobs.get_mut(&id) {
            // on ahead of the pod, at its own depth
            let ahead = (middle - position).with_y(0.0).normalize_or_zero() * POD_SPREAD;
            mob.target = MobTarget::Position((middle + ahead).with_y(position.y));
            mob.action_ticks = LEG_TICKS / 2;
        }
    }
}

// The sea turtle

fn turtle(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    water: Water,
    delta: f32,
    rng: &mut impl Rng,
) {
    if mob.action == MobAction::Flee {
        if flee(mob, chunks, players, water, TURTLE_FLEE, delta, rng) {
            return;
        }
        mob.action = MobAction::Idle;
        mob.action_ticks = 1;
    }
    // time to breathe: up to the surface, its head out, a while
    if mob.attack_wait == 0 {
        if mob.position.y < water.high - 0.15 {
            let yaw = yaw_of(mob);
            let up = mob.position.with_y(water.high) + Vec3::new(yaw.sin(), 0.0, yaw.cos());
            mob.action = MobAction::Walk;
            mob.target = MobTarget::Position(up);
            if !swim_to(mob, chunks, up, TURTLE_SPEED * 1.5 * delta, false) {
                // nothing above: it breathes another time
                mob.attack_wait = rng.gen_range(BREATH_EVERY);
            }
            return;
        }
        if mob.action != MobAction::Idle || mob.action_ticks == 0 {
            mob.action = MobAction::Idle;
            mob.target = MobTarget::None;
            mob.action_ticks = BREATHING;
            mob.rotation = Quat::from_rotation_y(yaw_of(mob));
            return;
        }
        mob.action_ticks -= 1;
        if mob.action_ticks == 0 {
            mob.attack_wait = rng.gen_range(BREATH_EVERY);
            let spot = spot_around(
                mob,
                chunks,
                mob.position,
                4.0..10.0,
                |w, r| r(w.at(0.0)..w.at(0.25)),
                rng,
            );
            head_for(mob, spot);
        }
        return;
    }
    if mob.action == MobAction::Walk && go_on(mob, chunks, TURTLE_SPEED, delta, false) {
        return;
    }
    if mob.action == MobAction::Idle && mob.action_ticks > 1 {
        mob.action_ticks -= 1;
        return;
    }
    // glides on over the floor, now and then a pause
    if rng.gen_bool(0.2) {
        mob.action = MobAction::Idle;
        mob.target = MobTarget::None;
        mob.action_ticks = rng.gen_range(ticks(2.0)..ticks(5.0));
        return;
    }
    let spot = spot_around(
        mob,
        chunks,
        mob.position,
        5.0..12.0,
        |w, r| r(w.at(0.0) + 0.5..w.at(0.3)),
        rng,
    );
    head_for(mob, spot);
}

// The manta ray

fn manta(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    water: Water,
    delta: f32,
    rng: &mut impl Rng,
) {
    if mob.action == MobAction::Flee {
        if flee(mob, chunks, players, water, MANTA_FLEE, delta, rng) {
            return;
        }
        mob.action = MobAction::Idle;
    }
    if mob.action == MobAction::Walk && go_on(mob, chunks, MANTA_SPEED, delta, false) {
        return;
    }
    // a long leg on, bending gently, through the mid water
    let yaw = yaw_of(mob) + rng.gen_range(-0.8..0.8);
    let ahead = mob.position + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * 14.0;
    let spot = spot_around(
        mob,
        chunks,
        ahead,
        0.0..6.0,
        |w, r| r(w.at(0.3)..w.at(0.7)),
        rng,
    )
    .or_else(|| {
        spot_around(
            mob,
            chunks,
            mob.position,
            6.0..14.0,
            |w, r| r(w.at(0.3)..w.at(0.7)),
            rng,
        )
    });
    head_for(mob, spot);
    if mob.action == MobAction::Idle {
        mob.action = MobAction::Walk;
    }
}

// The stingray

fn stingray(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    water: Water,
    delta: f32,
    rng: &mut impl Rng,
) {
    if mob.action != MobAction::Flee {
        if let Some(id) = nearest_within(mob, players, STINGRAY_SCARE) {
            (mob.action, mob.target, mob.action_ticks) =
                (MobAction::Flee, MobTarget::Player(id), DART_TICKS);
        }
    }
    if mob.action == MobAction::Flee {
        if flee(mob, chunks, players, water, STINGRAY_FLEE, delta, rng) {
            settle(mob, chunks, water, delta);
            return;
        }
        (mob.action, mob.target, mob.action_ticks) = (MobAction::Idle, MobTarget::None, 1);
    }
    lie_and_shuffle(mob, chunks, water, STINGRAY_SPEED, delta, rng);
}

/// The nearest living player within `within` of `mob`.
pub(super) fn nearest_within(
    mob: &ServerMob,
    players: &HashMap<PlayerId, Player>,
    within: f32,
) -> Option<PlayerId> {
    players
        .values()
        .filter(|player| !player.is_dead() && !player.game_mode.is_spectator())
        .map(|player| (player.id, player.position.distance(mob.position)))
        .filter(|&(_, distance)| distance < within)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// Sinks `mob` toward the floor, a little each step.
fn settle(mob: &mut ServerMob, chunks: &ChunkMap, water: Water, delta: f32) {
    if mob.position.y > water.low + 0.01 {
        let down = mob.position.with_y((mob.position.y - delta).max(water.low));
        if super::swim::in_water_at(mob, chunks, down) && may_move_to(mob, chunks, down) {
            mob.position = down;
        }
    }
}

/// A creature of the floor rests on it a while (`REST_TICKS`), then crawls a few blocks along
/// it at `speed`.
fn lie_and_shuffle(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    water: Water,
    speed: f32,
    delta: f32,
    rng: &mut impl Rng,
) {
    if mob.action == MobAction::Walk {
        if go_on(mob, chunks, speed, delta, true) {
            return;
        }
        (mob.action, mob.target) = (MobAction::Idle, MobTarget::None);
        mob.action_ticks = rng.gen_range(REST_TICKS);
    }
    settle(mob, chunks, water, delta);
    mob.action_ticks = mob.action_ticks.saturating_sub(1);
    if mob.action_ticks == 0 {
        let spot = spot_around(
            mob,
            chunks,
            mob.position,
            2.0..5.0,
            |w, r| r(w.low..w.low + 0.01),
            rng,
        );
        head_for(mob, spot);
        if mob.action == MobAction::Idle {
            mob.action_ticks = rng.gen_range(REST_TICKS);
        }
    }
}

// The jellyfish

fn jellyfish(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &mut HashMap<PlayerId, Player>,
    difficulty: Difficulty,
    delta: f32,
    rng: &mut impl Rng,
) {
    // who touches it is stung, once a second at most
    if difficulty.has_hostiles() && mob.attack_wait == 0 {
        let sting = Strike {
            damage: difficulty.strike_damage(STING.damage),
            reach: mob.width / 2.0 + STING.reach,
            ..STING
        };
        let touched = players
            .values_mut()
            .filter(|player| !player.is_dead() && !player.game_mode.is_spectator())
            .find(|player| super::hostile::distance(mob, player) <= sting.reach);
        if let Some(player) = touched {
            super::hostile::strike_in_reach(mob, player, &sting);
        }
    }
    if mob.action == MobAction::Attack {
        if mob.action_ticks > 1 {
            mob.action_ticks -= 1;
            return;
        }
        head_for(mob, None);
    }
    // nothing frightens it, nor a blow: it drifts on
    if mob.action == MobAction::Flee {
        head_for(mob, None);
    }
    if mob.action == MobAction::Walk {
        // it keeps its own way up, never turning
        let rotation = mob.rotation;
        let on = go_on(mob, chunks, JELLY_SPEED, delta, true);
        mob.rotation = rotation;
        if on {
            return;
        }
    }
    let spot = spot_around(
        mob,
        chunks,
        mob.position,
        0.5..3.0,
        |w, r| r(w.at(0.2)..w.at(0.9)),
        rng,
    );
    head_for(mob, spot);
}

// The octopus

fn octopus(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    water: Water,
    delta: f32,
    rng: &mut impl Rng,
) {
    if mob.action != MobAction::Flee {
        if let Some(id) = frightens_octopus(mob, players) {
            (mob.action, mob.target, mob.action_ticks) =
                (MobAction::Flee, MobTarget::Player(id), DART_TICKS);
        }
    }
    if mob.action == MobAction::Flee {
        // it jets away, up off the floor
        let lifted = Water {
            low: water.at(0.3).min(water.high),
            ..water
        };
        if flee(mob, chunks, players, lifted, OCTOPUS_FLEE, delta, rng) {
            return;
        }
        let spot = spot_around(
            mob,
            chunks,
            mob.position,
            1.0..4.0,
            |w, r| r(w.low..w.low + 0.01),
            rng,
        );
        head_for(mob, spot);
    }
    lie_and_shuffle(mob, chunks, water, OCTOPUS_SPEED, delta, rng);
}

/// The player who frightens an octopus: one very near, or one coming fast nearer than
/// `OCTOPUS_RUSH_SCARE`.
fn frightens_octopus(mob: &ServerMob, players: &HashMap<PlayerId, Player>) -> Option<PlayerId> {
    nearest_within(mob, players, OCTOPUS_SCARE).or_else(|| {
        players
            .values()
            .filter(|player| !player.is_dead() && !player.game_mode.is_spectator())
            .filter(|player| player.position.distance(mob.position) < OCTOPUS_RUSH_SCARE)
            .find(|player| {
                let towards = (mob.position - player.position).normalize_or_zero();
                player.velocity.dot(towards) > RUSH_SPEED
            })
            .map(|player| player.id)
    })
}

// The crab

/// Turns a crab walking or fleeing side on to its way, as a crab goes.
pub fn sidle(mob: &mut ServerMob) {
    let way = mob.velocity.with_y(0.0);
    if matches!(mob.action, MobAction::Walk | MobAction::Flee) && way.length() > 0.05 {
        mob.rotation = Quat::from_rotation_y(atan2(way.x, way.z) + FRAC_PI_2);
    }
}

/// The height of the floor a crab whose feet are in the cell at height `feet` would walk to at
/// `(x, z)`, water or not: the highest block with a hitbox from one block above its feet down to
/// `drop` below them, with room above it. None over a wall or a deeper drop.
pub fn floor_under(chunks: &ChunkMap, x: f32, z: f32, feet: i32, drop: i32) -> Option<f32> {
    let (x, z) = (x.floor() as i32, z.floor() as i32);
    let solid = |y: i32| {
        chunks
            .get_block(IVec3::new(x, y, z))
            .is_some_and(|block| !matches!(block.id.get_hitbox(), BlockHitbox::None))
    };
    (feet - drop..=feet + 1)
        .rev()
        .find(|&y| solid(y))
        .filter(|&y| !solid(y + 1) && !solid(y + 2))
        .map(|y| y as f32 + 1.0)
}

// The wild ones

/// Ticks between two looks for creatures around each player, and for wild ones to take away.
pub const SPAWN_INTERVAL_TICKS: u64 = 10 * TICKS_PER_SECOND;
/// The chance a player is brought a group at each look, if the spot suits one.
const SPAWN_CHANCE: f64 = 0.5;
/// How far from the player, along the level, a group comes, in blocks: never nearer any player.
const SPAWN_RING: Range<f32> = 24.0..64.0;
/// How high over and under the player the spot's column is looked at, in blocks.
const SPAWN_SCAN: i32 = 32;
/// The creatures of the sea within `ZONE_RADIUS` of a spot past which none comes there, and no
/// group comes within `KIND_SPACING` of one of its kind.
pub const ZONE_CAP: usize = 10;
pub const ZONE_RADIUS: f32 = 48.0;
const KIND_SPACING: f32 = 32.0;
/// The most wild creatures of the sea in a world.
pub const WORLD_CAP: usize = 80;
/// A wild one this far from every player goes, in blocks.
pub const DESPAWN_DISTANCE: f32 = 112.0;

/// The least depth of water a shark comes to, in blocks; the depth from which a spot is a
/// trench, where it may come whatever the shores; and how far every shore must be from a spot
/// of the open sea, in blocks.
pub const SHARK_DEPTH: i32 = 20;
const TRENCH_DEPTH: i32 = 40;
pub const OPEN_SEA_REACH: f32 = 48.0;

/// Whether the column of `(x, z)`, whose water's surface is at `surface` and `depth` deep, is out
/// in the open sea: over a trench, or water all around it out to `OPEN_SEA_REACH`, as far as the
/// loaded chunks tell (a spot near chunks not loaded is not).
pub fn offshore(chunks: &ChunkMap, x: i32, surface: i32, z: i32, depth: i32) -> bool {
    if depth >= TRENCH_DEPTH {
        return true;
    }
    let ways = 12;
    (1..=3).all(|ring| {
        let reach = OPEN_SEA_REACH * ring as f32 / 3.0;
        (0..ways).all(|n| {
            let angle = TAU * n as f32 / ways as f32;
            let at = IVec3::new(
                x + (angle.sin() * reach).round() as i32,
                surface - 1,
                z + (angle.cos() * reach).round() as i32,
            );
            chunks
                .get_block(at)
                .is_some_and(|block| block.id.is_watery())
                && chunks
                    .get_block(at - IVec3::Y * 3)
                    .is_some_and(|block| block.id.is_watery())
        })
    })
}

/// What the column of a spot is, as the creatures choose it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// The water over the floor, in blocks; 0 on dry land.
    pub depth: i32,
    /// The block of the floor: under the water, or the ground of the shore.
    pub floor: BlockId,
    /// From cold (-1) to hot (1), as the climate of the world says (`ClimatePoint::temperature`).
    pub temperature: f64,
    /// Whether it is a beach: dry sand or gravel at the level of the sea, with water near.
    pub beach: bool,
    /// Whether the sun is up there: the birds come by day only, the sharks more by night.
    pub day: bool,
    /// Whether it is out in the open sea, far from every shore, or over a trench
    /// (`offshore`): the sharks come there only.
    pub offshore: bool,
}

/// Whether `block` is a rocky floor, where the octopus hides.
fn rocky(block: BlockId) -> bool {
    matches!(
        block,
        BlockId::Stone
            | BlockId::Gravel
            | BlockId::Cobblestone
            | BlockId::Basalt
            | BlockId::AzureReef
            | BlockId::RoseReef
            | BlockId::AmberReef
    )
}

fn reef(block: BlockId) -> bool {
    matches!(
        block,
        BlockId::AzureReef | BlockId::RoseReef | BlockId::AmberReef
    )
}

/// The kinds that may come to `place`, each with its weight in the draw: none on dry land but a
/// beach, nor in water too cold for them.
pub fn suited(place: &Place) -> Vec<(MobKind, u32)> {
    let Place {
        depth,
        floor,
        temperature,
        beach,
        day,
        offshore,
    } = *place;
    // the bands of the climate (`biome::vanilla`): cold under -0.45, hot from 0.2
    let temperate = temperature > -0.45;
    let warm = temperature > 0.2;
    let sandy = matches!(floor, BlockId::Sand | BlockId::Gravel);
    let mut kinds = Vec::new();
    if beach {
        if temperate && sandy {
            kinds.push((Crab, 4));
        }
        if day {
            kinds.push((Gull, 3));
        }
        return kinds;
    }
    if depth <= 0 {
        return kinds;
    }
    // the gulls over the coasts and the harbours, the gannets over the open sea
    if day && depth <= 12 {
        kinds.push((Gull, 2));
    }
    if day && temperature > -0.8 && depth >= 8 {
        kinds.push((Gannet, 2));
    }
    if temperate && depth >= 8 {
        kinds.push((Dolphin, 3));
    }
    if warm && (3..=14).contains(&depth) && (floor == BlockId::Sand || reef(floor)) {
        kinds.push((SeaTurtle, 3));
    }
    if warm && depth >= 12 {
        kinds.push((MantaRay, 2));
    }
    if temperature > -0.2 && (2..=8).contains(&depth) && floor == BlockId::Sand {
        kinds.push((Stingray, 3));
    }
    if temperature > -0.8 && depth >= 6 {
        kinds.push((Jellyfish, 3));
    }
    if temperate && depth <= 4 && sandy {
        kinds.push((Crab, 2));
    }
    if temperate && (3..=24).contains(&depth) && rocky(floor) {
        kinds.push((Octopus, 3));
    }
    // never on the shelf nor near the beaches (D6), and livelier at night
    if temperate && offshore && depth >= SHARK_DEPTH {
        kinds.push((Shark, if day { 1 } else { 3 }));
    }
    kinds
}

/// How many of `kind` come in a group.
fn group_size(kind: MobKind, rng: &mut impl Rng) -> usize {
    match kind {
        Dolphin | Jellyfish | Gull => rng.gen_range(3..=6),
        Gannet => rng.gen_range(3..=5),
        Shark => 1 + usize::from(rng.gen_ratio(1, 4)),
        MantaRay | Stingray => rng.gen_range(1..=2),
        Crab => rng.gen_range(1..=3),
        _ => 1,
    }
}

/// The column at `(x, z)`, looked at from `top` down: its surface (the top of the first block met,
/// water or ground) and the `Place` it is, if the first block met is water or ground.
fn place_at(chunks: &ChunkMap, x: i32, top: i32, z: i32, temperature: f64) -> Option<(i32, Place)> {
    let block = |y: i32| chunks.get_block(IVec3::new(x, y, z)).map(|block| block.id);
    let first = (top - 2 * SPAWN_SCAN..=top)
        .rev()
        .find_map(|y| block(y).map(|id| (y, id)))?;
    let (y, id) = first;
    if !id.is_watery() {
        // dry land: a beach is sand or gravel at the level of the sea, with water beside it
        let shore = (SEA_LEVEL - 1..=SEA_LEVEL + 1).contains(&y);
        let water_near = [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
            .into_iter()
            .any(|way| {
                (1..=6).any(|n| {
                    let at = IVec3::new(x, y, z) + way * n;
                    [at, at - IVec3::Y].into_iter().any(|cell| {
                        chunks
                            .get_block(cell)
                            .is_some_and(|b| b.id == BlockId::Water)
                    })
                })
            });
        let beach = shore && water_near && block(y + 1).is_none() && block(y + 2).is_none();
        return Some((
            y + 1,
            Place {
                depth: 0,
                floor: id,
                temperature,
                beach,
                day: false,
                offshore: false,
            },
        ));
    }
    let floor = (1..=96)
        .map(|down| y - down)
        .find(|&y| !block(y).is_some_and(|id| id.is_watery()))?;
    Some((
        y + 1,
        Place {
            depth: y - floor,
            floor: block(floor)?,
            temperature,
            beach: false,
            day: false,
            offshore: false,
        },
    ))
}

/// Every `SPAWN_INTERVAL_TICKS`, the wild creatures of the sea far from every player go, and
/// each player has a chance of a group that suits a spot of the ring around it, unless the
/// world's rule `mob_spawning` is off.
pub fn spawning_system(
    mut world_map: ResMut<ServerWorldMap>,
    time: Res<ServerTime>,
    rules: Option<Res<shared::world::WorldRules>>,
    generator: Option<Res<LoadedGenerator>>,
) {
    if !time.0.is_multiple_of(SPAWN_INTERVAL_TICKS) {
        return;
    }
    shared::perf_scope!("server.mobs.sea_life");
    let spawning = crate::world::rules::rules_of(rules.as_deref()).mob_spawning;
    let map = world_map.as_mut();
    despawn_far(map);
    if spawning {
        let temperature = |x: i32, z: i32| {
            generator.as_ref().map_or(0.0, |generator| {
                generator.0.terrain().climate_at(x, z).temperature
            })
        };
        let day_tick = map.day_tick(time.0);
        let globes = map.chunks.globes().clone();
        let day = |at: Vec3| !is_night(globes.local_tick(day_tick, at));
        spawn_around_players(map, temperature, day, &mut shared::dice::rng());
    }
}

/// Takes away the wild creatures of the sea (not hatched nor summoned: `ServerMob::hatched`)
/// farther than `DESPAWN_DISTANCE` from every player.
fn despawn_far(map: &mut ServerWorldMap) {
    let globes = map.chunks.globes();
    let players: Vec<Vec3> = map.players.values().map(|player| player.position).collect();
    map.mobs.retain(|_, mob| {
        !mob.kind.is_sea_creature()
            || mob.hatched.is_some()
            || players
                .iter()
                .any(|&player| globes.distance(mob.position, player) <= DESPAWN_DISTANCE)
    });
}

/// Whether a group of `kind` may come at `spot`: no player nearer than the start of the ring,
/// fewer than `ZONE_CAP` creatures of the sea around it and none of its kind within
/// `KIND_SPACING`, and fewer than `WORLD_CAP` wild ones in the world.
pub fn may_come_at(
    spot: Vec3,
    kind: MobKind,
    players: impl IntoIterator<Item = Vec3>,
    creatures: &[(MobKind, Vec3)],
    wild: usize,
) -> bool {
    let flat = |at: Vec3| at.with_y(0.0);
    wild < WORLD_CAP
        && players
            .into_iter()
            .all(|player| flat(player).distance(flat(spot)) >= SPAWN_RING.start)
        && creatures
            .iter()
            .filter(|(_, at)| at.distance(spot) < ZONE_RADIUS)
            .count()
            < ZONE_CAP
        && creatures
            .iter()
            .all(|&(other, at)| other != kind || at.distance(spot) >= KIND_SPACING)
}

/// Gives each player its chance of a group (`spawning_system`), `day` telling where the sun is
/// up.
pub fn spawn_around_players(
    map: &mut ServerWorldMap,
    temperature: impl Fn(i32, i32) -> f64,
    day: impl Fn(Vec3) -> bool,
    rng: &mut impl Rng,
) {
    let mut ids: Vec<PlayerId> = map.players.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        if !rng.gen_bool(SPAWN_CHANCE) {
            continue;
        }
        let Some(player) = map.players.get(&id).filter(|player| !player.is_dead()) else {
            continue;
        };
        let angle = rng.gen_range(0.0..TAU);
        let spot =
            player.position + Vec3::new(angle.sin(), 0.0, angle.cos()) * rng.gen_range(SPAWN_RING);
        let (x, z) = (spot.x.floor() as i32, spot.z.floor() as i32);
        let top = player.position.y as i32 + SPAWN_SCAN;
        let Some((surface, mut place)) = place_at(&map.chunks, x, top, z, temperature(x, z)) else {
            continue;
        };
        place.day = day(spot);
        place.offshore =
            place.depth >= SHARK_DEPTH && offshore(&map.chunks, x, surface, z, place.depth);
        let Some(kind) = pick(&suited(&place), rng) else {
            continue;
        };
        let spot = Vec3::new(x as f32 + 0.5, surface as f32, z as f32 + 0.5);
        let globes = map.chunks.globes();
        let creatures: Vec<(MobKind, Vec3)> = map
            .mobs
            .values()
            .filter(|mob| mob.kind.is_sea_creature())
            .map(|mob| (mob.kind, globes.nearest(spot, mob.position)))
            .collect();
        let wild = map
            .mobs
            .values()
            .filter(|mob| mob.kind.is_sea_creature() && mob.hatched.is_none())
            .count();
        let players = map
            .players
            .values()
            .map(|player| globes.nearest(spot, player.position));
        if !may_come_at(spot, kind, players, &creatures, wild) {
            continue;
        }
        let room = ZONE_CAP
            - creatures
                .iter()
                .filter(|(_, at)| at.distance(spot) < ZONE_RADIUS)
                .count();
        for creature in group(
            &map.chunks,
            kind,
            spot,
            group_size(kind, rng).min(room),
            rng,
        ) {
            super::add_mob(&mut map.mobs, &mut map.changed_mobs, creature);
        }
    }
}

/// The kind a roll picks among `kinds`, by their weights.
fn pick(kinds: &[(MobKind, u32)], rng: &mut impl Rng) -> Option<MobKind> {
    let total: u32 = kinds.iter().map(|&(_, weight)| weight).sum();
    if total == 0 {
        return None;
    }
    let mut roll = rng.gen_range(0..total);
    kinds.iter().find_map(|&(kind, weight)| {
        if roll < weight {
            Some(kind)
        } else {
            roll -= weight;
            None
        }
    })
}

/// A group of `size` of `kind` around the column of `spot` (whose y is its surface): each where
/// its kind lives in the water of its own column (on the floor, in mid water, near the surface),
/// or a crab on the ground; those whose box would not fit are left out.
pub fn group(
    chunks: &ChunkMap,
    kind: MobKind,
    spot: Vec3,
    size: usize,
    rng: &mut impl Rng,
) -> Vec<ServerMob> {
    let mut group = Vec::new();
    for _ in 0..size {
        let at = spot + Vec3::new(rng.gen_range(-3.0..3.0), 0.0, rng.gen_range(-3.0..3.0));
        let probe = ServerMob::new(kind, at);
        let position = if kind.is_sea_bird() {
            // in the air over the spot
            let height = match kind {
                Gull => rng.gen_range(5.0..10.0),
                _ => rng.gen_range(8.0..13.0),
            };
            Some(at.with_y(spot.y + height))
        } else if kind == Crab {
            standing(chunks, &probe, at)
        } else {
            water_column(chunks, at, spot.y - 1.0).map(|column| {
                let water = Water::of(&probe, column);
                let share = match kind {
                    Dolphin => rng.gen_range(0.8..1.0),
                    SeaTurtle => rng.gen_range(0.0..0.3),
                    MantaRay | Shark => rng.gen_range(0.3..0.7),
                    Jellyfish => rng.gen_range(0.2..0.9),
                    _ => 0.0,
                };
                at.with_y(water.at(share))
            })
        };
        let Some(position) = position else {
            continue;
        };
        let mut mob = ServerMob::new(kind, position);
        if !may_move_to(&mob, chunks, position)
            || kind.is_aquatic() && !super::swim::in_water_at(&mob, chunks, position)
        {
            continue;
        }
        mob.rotation = Quat::from_rotation_y(rng.gen_range(0.0..TAU));
        mob.action_ticks = rng.gen_range(1..40);
        if kind.is_sea_bird() {
            // on the wing: a flock round the same centre, a line on the same way
            mob.action = MobAction::Walk;
            mob.target = MobTarget::Position(match kind {
                Gull => spot.with_y(position.y),
                _ => position + Vec3::Z * 20.0,
            });
            mob.rotation = Quat::IDENTITY;
        }
        // a turtle just come breathes some time later
        mob.attack_wait = rng.gen_range(0..BREATH_EVERY.end);
        group.push(mob);
    }
    group
}

/// Where `probe` stands on the ground of the column of `at`, from the surface of `at` down.
fn standing(chunks: &ChunkMap, probe: &ServerMob, at: Vec3) -> Option<Vec3> {
    let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
    (0..SPAWN_SCAN).find_map(|down| {
        let y = at.y as i32 + 1 - down;
        let ground = chunks.get_block(IVec3::new(x, y - 1, z))?;
        let solid = !ground.id.is_watery();
        solid.then(|| ServerMob::standing_at(probe.kind, at.x, y as f32, at.z))
    })
}

// The hunters

/// How far a gannet sees a fish below it, along the level, and how far down; how near it or a
/// shark comes to a fish to eat it, in blocks.
const GANNET_SIGHT: f32 = 24.0;
const GANNET_SIGHT_DOWN: f32 = 28.0;
const EAT_REACH: f32 = 1.5;
/// How far a shark sees a fish, in blocks.
const SHARK_SIGHT: f32 = 16.0;

/// The hunters of the sea after the fish (`MobKind::is_fish`): a gannet flying with no prey
/// and rested (`ServerMob::attack_wait`) picks the nearest fish it sees below it, which it then
/// flies over and plunges at (`birds`); a shark cruising picks the nearest one within
/// `SHARK_SIGHT`, which it swims at (`shark`); a hunter that comes within `EAT_REACH` of its
/// prey eats it, which is gone. A school (`ServerMob::is_school`) is one mob for hundreds of
/// fish: a gannet plunges at its middle and leaves it whole, a shark lets it be. Returns the
/// fish eaten. Only the awake ones are looked at.
pub fn hunt(
    mobs: &mut HashMap<MobId, ServerMob>,
    awake: &AwakeMobs,
    globes: &Globes,
) -> Vec<MobId> {
    let fish: Vec<(MobId, Vec3, bool)> = awake
        .iter(mobs)
        .filter(|(_, mob)| mob.kind.is_fish())
        .map(|(id, mob)| (id, mob.position, mob.is_school()))
        .collect();
    let hunters: Vec<MobId> = awake
        .iter(mobs)
        .filter(|(_, mob)| matches!(mob.kind, Gannet | Shark))
        .map(|(id, _)| id)
        .collect();
    let mut eaten = Vec::new();
    for id in hunters {
        let Some(mob) = mobs.get_mut(&id) else {
            continue;
        };
        if let Some(prey) = mob.prey {
            let Some(&(_, at, school)) = fish
                .iter()
                .find(|(fish, ..)| *fish == prey && !eaten.contains(fish))
            else {
                mob.prey = None;
                continue;
            };
            let at = globes.nearest(mob.position, at);
            if at.distance(mob.position) < EAT_REACH {
                if !school {
                    eaten.push(prey);
                }
                mob.prey = None;
                continue;
            }
            match (mob.action, mob.target) {
                // it follows its fish from above
                (MobAction::Walk, _) => mob.target = MobTarget::Position(at),
                // and plunging, aims at it, no deeper than it dives
                (MobAction::Chase, MobTarget::Position(bottom)) => {
                    mob.target = MobTarget::Position(at.with_y(bottom.y));
                }
                _ => {}
            }
            continue;
        }
        let looks = match mob.kind {
            Gannet => mob.action == MobAction::Walk && mob.attack_wait == 0,
            _ => matches!(mob.action, MobAction::Walk | MobAction::Idle),
        } && mob.action_ticks.is_multiple_of(TICKS_PER_SECOND as u32 / 2);
        if !looks {
            continue;
        }
        let kind = mob.kind;
        let sees = |from: Vec3, at: Vec3| match kind {
            Gannet => {
                let below = from.y - at.y;
                (0.0..GANNET_SIGHT_DOWN).contains(&below)
                    && at.with_y(0.0).distance(from.with_y(0.0)) < GANNET_SIGHT
            }
            _ => at.distance(from) < SHARK_SIGHT,
        };
        let seen = fish
            .iter()
            .filter(|(fish, _, school)| !eaten.contains(fish) && (kind == Gannet || !school))
            .map(|&(fish, at, _)| (fish, globes.nearest(mob.position, at)))
            .filter(|&(_, at)| sees(mob.position, at))
            .min_by(|a, b| {
                a.1.distance(mob.position)
                    .total_cmp(&b.1.distance(mob.position))
            });
        if let Some((fish, at)) = seen {
            mob.prey = Some(fish);
            mob.target = MobTarget::Position(at);
            mob.action = MobAction::Walk;
        }
    }
    for id in &eaten {
        mobs.remove(id);
    }
    eaten
}

pub mod birds;
pub mod shark;
#[cfg(test)]
mod tests;
