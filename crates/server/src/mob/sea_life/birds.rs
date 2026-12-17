//! The birds of the sea (`MobKind::is_sea_bird`, `docs/rfcs/living-sea.md`, L13), which fly
//! without gravity (`behavior::floats`) and move themselves:
//!
//! - the gull circles in a flock (`flock`) over the coast around a centre that drifts along
//!   (`MobAction::Walk` toward `MobTarget::Position` of the centre, its height the flight's),
//!   glides in now and then to land on a beach, a rock or the water (`MobAction::Flee` toward a
//!   `MobTarget::Position`), rests there (`MobAction::Idle`) and takes off again, or when a
//!   player comes near;
//! - the gannet flies over the open sea in a line (`flock`: each follows the one ahead of it),
//!   spots a fish below (`super::hunt`, its `ServerMob::prey`), or now and then a patch of water,
//!   flies over it and plunges straight down into the water (`MobAction::Chase`), eats the fish
//!   it reaches, comes up, sits on the water a while (`MobAction::Idle`) and flies off.
//!
//! Struck, a bird flies up and away from who struck it (`MobAction::Flee` from a
//! `MobTarget::Player`), then flies on.

use std::f32::consts::TAU;
use std::ops::Range;

use bevy::math::{ops::atan2, IVec3, Quat, Vec3};
use bevy::platform::collections::HashMap;
use rand::Rng;
use shared::{
    messages::PlayerId,
    players::Player,
    world::{BlockHitbox, ChunkMap, Globes, MobAction, MobId, MobKind, MobTarget, ServerMob},
    TICKS_PER_SECOND,
};

use super::super::behavior::may_move_to;
use super::super::giants::whale::water_column;
use super::super::sleep::AwakeMobs;
use super::{threat, ticks, yaw_of};

/// How fast each flies about, glides in to land and flies away, in blocks per second.
const GULL_SPEED: f32 = 4.0;
const GULL_GLIDE: f32 = 3.5;
const GULL_FLEE: f32 = 7.0;
const GANNET_SPEED: f32 = 6.0;
const GANNET_FLEE: f32 = 8.0;
/// How fast a gannet plunges through the air and goes on through the water, and how fast it
/// comes back up, in blocks per second.
const DIVE_SPEED: f32 = 14.0;
const DIVE_WATER_SPEED: f32 = 6.0;
const RISE_SPEED: f32 = 2.5;
/// How deep a gannet plunges at most under the surface, in blocks.
const DIVE_DEPTH: f32 = 4.0;

/// The gull: the radius of its circles, how high over the ground or the water it circles, how
/// far its centre drifts at each leg, how long a leg lasts, the chance a leg ends in a landing,
/// how long it rests, and how near a player makes it take off.
const CIRCLE_RADIUS: Range<f32> = 5.0..10.0;
const GULL_HEIGHT: Range<f32> = 6.0..12.0;
const DRIFT: Range<f32> = 6.0..14.0;
const GULL_LEG: Range<u32> = ticks(12.0)..ticks(25.0);
const LANDING_CHANCE: f64 = 0.35;
const LANDING_REACH: f32 = 14.0;
const REST: Range<u32> = ticks(8.0)..ticks(25.0);
const TAKE_OFF_DISTANCE: f32 = 4.0;

/// The gannet: how high it flies over the sea, how far a leg goes, the chance a leg ends in a
/// dive with no fish seen, how long it sits on the water after a dive, and where it keeps
/// behind the one it follows in its line.
const GANNET_HEIGHT: Range<f32> = 10.0..16.0;
const GANNET_LEG: f32 = 20.0;
const BLIND_DIVE_CHANCE: f64 = 0.3;
const SIT: Range<u32> = ticks(2.0)..ticks(5.0);
const LINE_BEHIND: f32 = 3.0;
const LINE_ASIDE: f32 = 1.5;
/// How far a bird looks down for the ground or the water, in blocks.
const LOOK_DOWN: i32 = 48;

/// One step of a bird of the sea.
pub fn act(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    delta: f32,
    rng: &mut impl Rng,
) {
    mob.velocity = Vec3::ZERO;
    if mob.action == MobAction::Flee && matches!(mob.target, MobTarget::Player(_)) {
        let speed = if mob.kind == MobKind::Gannet {
            GANNET_FLEE
        } else {
            GULL_FLEE
        };
        if flee(mob, chunks, players, speed, delta) {
            return;
        }
        mob.prey = None;
        take_off(mob, chunks, rng);
        return;
    }
    match mob.kind {
        MobKind::Gull => gull(mob, chunks, players, delta, rng),
        MobKind::Gannet => gannet(mob, chunks, delta, rng),
        _ => {}
    }
}

/// What lies under `at`: the height of the top of the first block met looking down, and
/// whether it is water; none within `LOOK_DOWN`.
fn under(chunks: &ChunkMap, at: Vec3) -> Option<(f32, bool)> {
    let cell = at.floor().as_ivec3();
    (0..LOOK_DOWN).find_map(|down| {
        let at = cell - IVec3::Y * down;
        let block = chunks.get_block(at)?;
        if block.id.is_watery() {
            return Some((at.y as f32 + 1.0, true));
        }
        (!matches!(block.id.get_hitbox(), BlockHitbox::None)).then_some((at.y as f32 + 1.0, false))
    })
}

/// Flies `distance` toward `to`, turned its way and pitched with its climb, or straight up
/// when its way is shut. Returns whether it moved.
fn fly_to(mob: &mut ServerMob, chunks: &ChunkMap, to: Vec3, distance: f32) -> bool {
    let towards = to - mob.position;
    if towards.length_squared() < 1e-6 {
        return false;
    }
    let step = towards.normalize() * distance.min(towards.length());
    for step in [step, Vec3::Y * distance] {
        let moved = mob.position + step;
        if !may_move_to(mob, chunks, moved) {
            continue;
        }
        mob.position = moved;
        let level = step.with_y(0.0).length();
        if level > 1e-4 {
            let yaw = atan2(step.x, step.z);
            let pitch = atan2(step.y, level).clamp(-0.5, 0.5);
            mob.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
        }
        return true;
    }
    false
}

/// One step of a bird flying from its threat, up and away, for its `action_ticks`; returns
/// whether it still flees.
fn flee(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    speed: f32,
    delta: f32,
) -> bool {
    mob.action_ticks = mob.action_ticks.saturating_sub(1);
    let Some(threat) = threat(mob, players).filter(|_| mob.action_ticks > 0) else {
        return false;
    };
    let away = (mob.position - threat).with_y(0.0).normalize_or(Vec3::Z);
    let to = mob.position + away * 4.0 + Vec3::Y * 2.0;
    fly_to(mob, chunks, to, speed * delta);
    true
}

/// Sends a bird up into the air from where it is: a gull to circle around a centre above it,
/// a gannet on along its way.
fn take_off(mob: &mut ServerMob, chunks: &ChunkMap, rng: &mut impl Rng) {
    mob.prey = None;
    match mob.kind {
        MobKind::Gull => {
            let centre =
                mob.position + Vec3::new(rng.gen_range(-3.0..3.0), 0.0, rng.gen_range(-3.0..3.0));
            let centre = at_height(chunks, centre, rng.gen_range(GULL_HEIGHT));
            circle_around(mob, centre, rng);
        }
        _ => {
            let yaw = yaw_of(mob) + rng.gen_range(-0.6..0.6);
            let ahead = mob.position + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * GANNET_LEG;
            let ahead = at_height(chunks, ahead, rng.gen_range(GANNET_HEIGHT));
            head_for(mob, ahead);
        }
    }
}

/// `at` raised to `height` over what lies under it, or kept where nothing does.
pub(super) fn at_height(chunks: &ChunkMap, at: Vec3, height: f32) -> Vec3 {
    match under(chunks, at + Vec3::Y * 2.0) {
        Some((top, _)) => at.with_y(top + height),
        None => at,
    }
}

/// Sends a gull circling around `centre`, for a leg.
fn circle_around(mob: &mut ServerMob, centre: Vec3, rng: &mut impl Rng) {
    mob.action = MobAction::Walk;
    mob.target = MobTarget::Position(centre);
    mob.action_ticks = rng.gen_range(GULL_LEG);
}

/// Sends a gannet flying to `spot`.
fn head_for(mob: &mut ServerMob, spot: Vec3) {
    mob.action = MobAction::Walk;
    mob.target = MobTarget::Position(spot);
    mob.action_ticks = ticks(GANNET_LEG / GANNET_SPEED * 1.5);
}

/// Whether a bird resting at its place still rests on something: the ground or the water just
/// under its feet.
fn resting(mob: &ServerMob, chunks: &ChunkMap) -> bool {
    let feet = mob.position - Vec3::Y * (mob.height / 2.0);
    under(chunks, feet + Vec3::Y * 0.5).is_some_and(|(top, _)| (feet.y - top).abs() < 0.5)
}

/// The nearest living player within `within` of `mob`.
fn player_within(mob: &ServerMob, players: &HashMap<PlayerId, Player>, within: f32) -> bool {
    players
        .values()
        .filter(|player| !player.is_dead() && !player.game_mode.is_spectator())
        .any(|player| player.position.distance(mob.position) < within)
}

// The gull

fn gull(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    delta: f32,
    rng: &mut impl Rng,
) {
    match (mob.action, mob.target) {
        // gliding in to land
        (MobAction::Flee, MobTarget::Position(spot)) => {
            if spot.distance(mob.position) < 0.3 || mob.action_ticks == 0 {
                if spot.distance(mob.position) < 1.0 {
                    land(mob, spot, rng);
                } else {
                    take_off(mob, chunks, rng);
                }
                return;
            }
            mob.action_ticks -= 1;
            if !fly_to(mob, chunks, spot, GULL_GLIDE * delta) {
                take_off(mob, chunks, rng);
            }
        }
        (MobAction::Walk, MobTarget::Position(centre)) => {
            mob.action_ticks = mob.action_ticks.saturating_sub(1);
            if mob.action_ticks == 0 {
                return next_leg(mob, chunks, centre, rng);
            }
            let to = on_circle(mob.position, centre, GULL_SPEED * delta);
            if !fly_to(mob, chunks, to, GULL_SPEED * delta) {
                // something in its way: a centre higher up
                circle_around(mob, centre + Vec3::Y * 3.0, rng);
            }
        }
        _ => {
            // resting: until its time is up, a player comes near, or the ground goes
            mob.action_ticks = mob.action_ticks.saturating_sub(1);
            if mob.action != MobAction::Idle
                || mob.action_ticks == 0
                || !resting(mob, chunks)
                || player_within(mob, players, TAKE_OFF_DISTANCE)
            {
                take_off(mob, chunks, rng);
            }
        }
    }
}

/// The point a bird circling `centre` (its height that of the flight) at `from` flies toward,
/// `step` along its circle, counter-clockwise seen from above, and drawn back to a radius
/// within `CIRCLE_RADIUS`.
pub fn on_circle(from: Vec3, centre: Vec3, step: f32) -> Vec3 {
    let out = (from - centre).with_y(0.0);
    let radius = out.length();
    let way = if radius < 1e-3 { Vec3::X } else { out / radius };
    let held = radius.clamp(CIRCLE_RADIUS.start, CIRCLE_RADIUS.end);
    // along the circle, and toward the radius it keeps
    let along = Vec3::new(-way.z, 0.0, way.x);
    let toward = (centre + way * held - from).with_y(0.0);
    let ahead = from + along * step * 4.0 + toward;
    ahead.with_y(from.y + (centre.y - from.y).clamp(-step, step))
}

/// A gull at the end of a leg: lands now and then on a spot near its centre, else drifts its
/// centre on.
fn next_leg(mob: &mut ServerMob, chunks: &ChunkMap, centre: Vec3, rng: &mut impl Rng) {
    if rng.gen_bool(LANDING_CHANCE) {
        if let Some(spot) = landing_spot(mob, chunks, centre, rng) {
            mob.action = MobAction::Flee;
            mob.target = MobTarget::Position(spot);
            mob.action_ticks = ticks(spot.distance(mob.position) / GULL_GLIDE * 2.0 + 2.0);
            return;
        }
    }
    // a few ways on, the coast first, then the sea
    let on = (0..4)
        .map(|_| {
            let angle = rng.gen_range(0.0..TAU);
            centre + Vec3::new(angle.sin(), 0.0, angle.cos()) * rng.gen_range(DRIFT)
        })
        .max_by_key(|&at| coastal(chunks, at))
        .unwrap_or(centre);
    let on = at_height(chunks, on, rng.gen_range(GULL_HEIGHT));
    circle_around(mob, on, rng);
}

/// How a gull likes the sky over `at`: 2 over a coast, water and land within `COAST` of it; 1
/// over the open water; 0 inland, or where nothing is known.
fn coastal(chunks: &ChunkMap, at: Vec3) -> u8 {
    const COAST: f32 = 8.0;
    let (mut water, mut land) = (false, false);
    for way in [Vec3::ZERO, Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        match under(chunks, at + way * COAST) {
            Some((_, true)) => water = true,
            Some((_, false)) => land = true,
            None => {}
        }
    }
    match (water, land) {
        (true, true) => 2,
        (true, false) => 1,
        _ => 0,
    }
}

/// A spot near `centre` a gull may land on: the top of a block with room above it, or the
/// water, open to the sky, if one is found in a few tries.
fn landing_spot(
    mob: &ServerMob,
    chunks: &ChunkMap,
    centre: Vec3,
    rng: &mut impl Rng,
) -> Option<Vec3> {
    (0..8).find_map(|_| {
        let angle = rng.gen_range(0.0..TAU);
        let at =
            centre + Vec3::new(angle.sin(), 0.0, angle.cos()) * rng.gen_range(0.0..LANDING_REACH);
        let (top, water) = under(chunks, at)?;
        let x = at.x.floor() + 0.5;
        let z = at.z.floor() + 0.5;
        // it sits in the water to its middle
        let sink = if water { mob.height * 0.4 } else { 0.0 };
        let spot = Vec3::new(x, top + mob.height / 2.0 + 0.01 - sink, z);
        let probe = ServerMob {
            position: spot,
            ..mob.clone()
        };
        may_move_to(&probe, chunks, spot).then_some(spot)
    })
}

/// A gull come down on its spot rests there.
fn land(mob: &mut ServerMob, spot: Vec3, rng: &mut impl Rng) {
    mob.position = spot;
    mob.action = MobAction::Idle;
    mob.target = MobTarget::None;
    mob.action_ticks = rng.gen_range(REST);
    mob.rotation = Quat::from_rotation_y(yaw_of(mob));
}

// The gannet

fn gannet(mob: &mut ServerMob, chunks: &ChunkMap, delta: f32, rng: &mut impl Rng) {
    match (mob.action, mob.target) {
        (MobAction::Chase, MobTarget::Position(bottom)) => plunge(mob, chunks, bottom, delta, rng),
        (MobAction::Walk, MobTarget::Position(spot)) => {
            mob.action_ticks = mob.action_ticks.saturating_sub(1);
            // over the fish it saw: down
            if mob.prey.is_some() {
                if spot.with_y(0.0).distance(mob.position.with_y(0.0)) < 1.0 {
                    return start_plunge(mob, chunks, Some(spot.y), rng);
                }
                let over = spot.with_y(mob.position.y);
                if !fly_to(mob, chunks, over, GANNET_SPEED * delta) {
                    mob.prey = None;
                }
                return;
            }
            if mob.action_ticks == 0 || spot.distance(mob.position) < 1.0 {
                // now and then a dive with no fish seen, over the water
                if rng.gen_bool(BLIND_DIVE_CHANCE)
                    && under(chunks, mob.position).is_some_and(|(_, water)| water)
                {
                    return start_plunge(mob, chunks, None, rng);
                }
                return next_way(mob, chunks, rng);
            }
            if !fly_to(mob, chunks, spot, GANNET_SPEED * delta) {
                next_way(mob, chunks, rng);
            }
        }
        _ => sit_and_rise(mob, chunks, delta, rng),
    }
}

/// A gannet's next leg: on ahead, bending its way, over the water if it finds some.
fn next_way(mob: &mut ServerMob, chunks: &ChunkMap, rng: &mut impl Rng) {
    let yaw = yaw_of(mob);
    let turns = [0.0, 0.5, -0.5, 1.2, -1.2, std::f32::consts::PI];
    let bend = rng.gen_range(-0.4..0.4);
    let way = turns
        .into_iter()
        .map(|turn| {
            let yaw = yaw + bend + turn;
            mob.position + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * GANNET_LEG
        })
        .find(|&at| under(chunks, at.with_y(mob.position.y)).is_some_and(|(_, water)| water))
        .unwrap_or_else(|| {
            let yaw = yaw + std::f32::consts::PI;
            mob.position + Vec3::new(yaw.sin(), 0.0, yaw.cos()) * GANNET_LEG
        });
    let way = at_height(
        chunks,
        way.with_y(mob.position.y),
        rng.gen_range(GANNET_HEIGHT),
    );
    head_for(mob, way);
}

/// Starts the plunge of a gannet straight down from where it is, into the water under it, to
/// `depth` (that of its fish), at most `DIVE_DEPTH` under the surface and over the floor.
fn start_plunge(mob: &mut ServerMob, chunks: &ChunkMap, depth: Option<f32>, rng: &mut impl Rng) {
    let Some((surface, true)) = under(chunks, mob.position) else {
        mob.prey = None;
        return next_way(mob, chunks, rng);
    };
    let floor = water_column(chunks, mob.position.with_y(surface - 0.5), surface - 0.5)
        .map_or(surface - 1.0, |(_, floor)| floor);
    let lowest = (surface - DIVE_DEPTH).max(floor + mob.height / 2.0 + 0.1);
    let bottom = depth
        .unwrap_or(lowest)
        .clamp(lowest, surface - mob.height / 2.0);
    mob.action = MobAction::Chase;
    mob.target = MobTarget::Position(mob.position.with_y(bottom));
    mob.action_ticks = ticks(4.0);
}

/// One step of a gannet's plunge: down, nose first, toward its fish if it has one
/// (`super::hunt` keeps `bottom` on it), slower once in the water, until it is as deep as it
/// goes; then it comes back up.
fn plunge(mob: &mut ServerMob, chunks: &ChunkMap, bottom: Vec3, delta: f32, rng: &mut impl Rng) {
    mob.rotation = Quat::from_rotation_y(yaw_of(mob)) * Quat::from_rotation_x(1.5);
    mob.action_ticks = mob.action_ticks.saturating_sub(1);
    let in_water = chunks
        .get_block(mob.position.floor().as_ivec3())
        .is_some_and(|block| block.id.is_watery());
    let speed = if in_water {
        DIVE_WATER_SPEED
    } else {
        DIVE_SPEED
    };
    // straight down, a little aside to its fish
    let fall = speed * delta;
    let aside = (bottom - mob.position)
        .with_y(0.0)
        .clamp_length_max(fall * 0.3);
    let down = (mob.position + aside).with_y((mob.position.y - fall).max(bottom.y));
    let stopped = !may_move_to(mob, chunks, down);
    if !stopped {
        mob.position = down;
    }
    if stopped || mob.position.y <= bottom.y + 1e-3 || mob.action_ticks == 0 {
        mob.prey = None;
        mob.action = MobAction::Idle;
        mob.target = MobTarget::None;
        mob.action_ticks = rng.gen_range(SIT);
        mob.rotation = Quat::from_rotation_y(yaw_of(mob));
    }
}

/// A gannet after its plunge: it comes back up to the surface, sits there a while, then flies
/// off; one resting in the air flies on at once.
fn sit_and_rise(mob: &mut ServerMob, chunks: &ChunkMap, delta: f32, rng: &mut impl Rng) {
    mob.rotation = Quat::from_rotation_y(yaw_of(mob));
    let column = water_column(chunks, mob.position, mob.position.y);
    let Some((surface, _)) = column else {
        return take_off(mob, chunks, rng);
    };
    // it floats with its back out of the water
    let afloat = surface - mob.height * 0.1;
    if mob.position.y < afloat - 1e-3 {
        let up = mob
            .position
            .with_y((mob.position.y + RISE_SPEED * delta).min(afloat));
        if may_move_to(mob, chunks, up) {
            mob.position = up;
            return;
        }
    }
    mob.action_ticks = mob.action_ticks.saturating_sub(1);
    if mob.action_ticks == 0 {
        take_off(mob, chunks, rng);
    }
}

// The flocks

/// Keeps the birds of the sea together: a gull picking a new centre takes the middle of the
/// centres of the gulls around it, so that a flock circles together; a gannet flying with no
/// fish in sight follows the nearest one ahead of it, behind it and to its side, so that they
/// fly in a line. Only the awake ones are looked at.
pub fn flock(mobs: &mut HashMap<MobId, ServerMob>, awake: &AwakeMobs, globes: &Globes) {
    let birds: Vec<(MobId, MobKind, Vec3, Vec3, MobAction, MobTarget, u32)> = awake
        .iter(mobs)
        .filter(|(_, mob)| mob.kind.is_sea_bird())
        .map(|(id, mob)| {
            let forward = (mob.rotation * Vec3::Z).with_y(0.0).normalize_or(Vec3::Z);
            (
                id,
                mob.kind,
                mob.position,
                forward,
                mob.action,
                mob.target,
                mob.action_ticks,
            )
        })
        .collect();
    for &(id, kind, position, forward, action, target, left) in &birds {
        match (kind, action, target) {
            // a gull circling: its centre goes to that of its flock now and then
            (MobKind::Gull, MobAction::Walk, MobTarget::Position(centre))
                if left % TICKS_PER_SECOND as u32 == 0 =>
            {
                let others: Vec<Vec3> = birds
                    .iter()
                    .filter(|other| other.0 != id && other.1 == MobKind::Gull)
                    .filter(|other| other.4 == MobAction::Walk)
                    .filter_map(|other| match other.5 {
                        MobTarget::Position(at) => Some(globes.nearest(position, at)),
                        _ => None,
                    })
                    .filter(|at| at.distance(centre) < 32.0)
                    .collect();
                if others.is_empty() {
                    continue;
                }
                let middle = others.iter().sum::<Vec3>() / others.len() as f32;
                if let Some(mob) = mobs.get_mut(&id) {
                    // a step toward it, keeping its own height
                    let to = centre + (middle - centre).with_y(0.0) * 0.25;
                    mob.target = MobTarget::Position(to);
                }
            }
            // a gannet on its way, no fish in sight: behind the one ahead of it
            (MobKind::Gannet, MobAction::Walk, MobTarget::Position(_)) if left % 5 == 0 => {
                let ahead = birds
                    .iter()
                    .filter(|other| other.0 != id && other.1 == MobKind::Gannet)
                    .filter(|other| other.4 == MobAction::Walk)
                    .map(|other| (other, globes.nearest(position, other.2)))
                    .filter(|(_, at)| {
                        let to = (*at - position).with_y(0.0);
                        to.length() < 20.0 && to.dot(forward) > 0.5
                    })
                    .min_by(|a, b| a.1.distance(position).total_cmp(&b.1.distance(position)));
                let Some((leader, at)) = ahead else {
                    continue;
                };
                let Some(mob) = mobs.get_mut(&id) else {
                    continue;
                };
                if mob.prey.is_some() {
                    continue;
                }
                let side = Vec3::new(leader.3.z, 0.0, -leader.3.x);
                let side = if side.dot(position - at) >= 0.0 {
                    side
                } else {
                    -side
                };
                let to = at - leader.3 * LINE_BEHIND + side * LINE_ASIDE;
                mob.target = MobTarget::Position(to);
                mob.action_ticks = mob.action_ticks.max(ticks(2.0));
            }
            _ => {}
        }
    }
}
