//! The whale (`MobKind::Whale`, `docs/rfcs/living-sea.md`, L11): a giant of the sea, about 30
//! blocks long, that glides through the open deep water in long arcs, comes up now and then to
//! breathe (its back and blowhole out of the water, a spout at each blow: `GiantPose::Spout`),
//! sometimes leaps clear of the water first (`GiantPose::Breach`, `WHALE_BREACH`), and dives
//! again. A calf, a whale smaller than `CALF_BELOW`, swims at its mother's side, a few blocks
//! from her flank, and breathes with her.
//!
//! It never fights nor breaks the world. It keeps to water deep enough for it (`needed`): it
//! looks ahead along its way and turns away from shallows and from what it cannot see (chunks not
//! loaded), and a whale put in the shallows looks around for deeper water and swims there. It
//! gives the players and the boats near its way a berth; a blow sends it away, diving.
//!
//! The wild whales come by themselves to the open sea around the players (`spawning_system`):
//! rarely, a mother and her calf, sometimes one alone, never near another whale, and they go
//! once no player is near. The ones hatched or summoned stay.
//!
//! Its numbers, at its native size (30 blocks long: `mobs.ron`), are a first guess for the play
//! test, all here. The times of its breach are its clip's (`WHALE_BREACH`).

use std::f32::consts::{PI, TAU};
use std::ops::Range;

use bevy::math::{IVec3, Quat, Vec3, Vec3Swizzles};
use bevy::platform::collections::HashMap;
use bevy::prelude::{Res, ResMut};
use rand::Rng;
use shared::messages::PlayerId;
use shared::players::Player;
use shared::world::giants::{Giant, GiantPose, WHALE_BREACH};
use shared::world::{ChunkMap, MobId, MobKind, MobTarget, ServerMob};
use shared::WORLD_TICKS_PER_SECOND;

use super::fight::{self, Act, Around, Dying, FallClip, Fight};
use super::{wrap, yaw_of};
use crate::init::ServerTime;
use crate::world::data::ServerWorldMap;

/// The size of a calf born with its mother (`spawning_system`) or summoned as a baby, in
/// blocks long.
pub const CALF_SIZE: f32 = 13.0;
/// A whale shorter than this is a calf: it follows a grown whale, never breaches, and is never
/// alone in the wild.
pub const CALF_BELOW: f32 = 20.0;

// How it swims, at its native size.

/// The depth of water over its back while it cruises, in blocks.
const CRUISE_DEPTH: f32 = 6.0;
/// The least water it keeps under its belly, in blocks.
const CLEARANCE: f32 = 2.0;
/// The least depth of water it swims into, surface to floor, in blocks, at its native size;
/// a calf, half as much (`needed`).
const SWIM_DEPTH: f32 = 12.0;
/// How far ahead it looks for shallows, in blocks at its native size.
const LOOK_AHEAD: f32 = 22.0;
/// How far it swims at once before it picks a new way, in blocks.
const LEG: Range<f32> = 60.0..160.0;
/// How far it bends its way at each new leg, in radians either side: long arcs.
const BEND: f32 = 1.1;
/// How fast it turns, in radians a second, at its native size; a calf twice as fast.
const TURN_RATE: f32 = 0.2;
/// How fast it pitches up or down, in radians a second, and the most it pitches as it rises or
/// dives.
const PITCH_RATE: f32 = 0.45;
const MOST_PITCH: f32 = 0.5;
/// How fast it rises and dives, in blocks a second, at its native size.
const CLIMB_SPEED: f32 = 1.6;
/// How it goes as it breathes at the surface and as it flees a blow, against its cruise.
const BREATHING_SPEED: f32 = 0.4;
const FLEE_SPEED: f32 = 2.0;
/// How long it flees a blow, in seconds.
const FLEE_SECONDS: f32 = 10.0;
/// How far from its way a player or a boat makes it turn aside, in blocks, and its size.
const BERTH: f32 = 6.0;

// How it breathes.

/// Seconds between two breaths, at the surface.
const BREATH_EVERY: Range<f32> = 45.0..110.0;
/// Seconds before the first breath of a whale just come (spawned, hatched or loaded): soon, so
/// that its spout shows the players around that it is there.
const FIRST_BREATH: Range<f32> = 4.0..15.0;
/// How much of its back shows over the water as it breathes, in blocks.
const SHOWS: f32 = 0.7;
/// How many blows a breath, and the seconds between two.
const BLOWS: Range<u32> = 3..6;
const BLOW_SECONDS: f32 = 4.0;
/// The chance that a grown whale leaps out of the water before it breathes.
const BREACH_CHANCE: f64 = 0.2;
/// The pull that brings a breaching whale back down, in blocks a second squared.
const BREACH_GRAVITY: f32 = 12.0;
/// How steep it leaves the water and comes back into it, in radians.
const BREACH_PITCH: f32 = 1.15;
const BREACH_LANDS_PITCH: f32 = -0.45;
/// How fast it goes forward through its breach, against its cruise.
const BREACH_SPEED: f32 = 1.3;

/// How a dead whale rolls over: its clip's length, in seconds at its native tempo.
const FALL: FallClip = FallClip {
    length: 3.0,
    crash: 1.0,
};

// The calf.

/// Where a calf swims against its mother: beside her flank, toward her head, in blocks at her
/// native size (her left, up, her front), and the blocks between their flanks.
const CALF_SIDE: f32 = 3.5;
const CALF_FORWARD: f32 = 4.0;
const CALF_GAP: f32 = 1.5;
/// How fast a calf catches up with its place, in blocks a second a block away, and the most it
/// goes, against its mother's cruise.
const CALF_PULL: f32 = 0.6;
const CALF_MOST_SPEED: f32 = 1.8;
/// How fast a calf turns to its place, against a grown whale, and how it goes while it turns
/// round, against its speed straight on.
const CALF_TURNS: f32 = 4.0;
const CALF_TURNING_SPEED: f32 = 0.2;
/// How far a calf without a mother looks for a grown whale to follow, in blocks.
const ADOPT_DISTANCE: f32 = 64.0;

/// What the server keeps of a whale from one tick to the next: neither saved nor sent, a whale
/// loaded starts cruising.
#[derive(Clone, Debug, Default)]
pub struct Mind {
    pub phase: Phase,
    /// Ticks left before it comes up to breathe; 0 until it first thinks.
    pub breath: u32,
    /// Where it swims to, along the level.
    pub goal: Option<Vec3>,
    /// Ticks into its phase.
    pub clock: u32,
    /// Its pitch, in radians, nose up.
    pub pitch: f32,
    /// How fast it goes now, in blocks a second.
    pub speed: f32,
    /// The mother a calf follows.
    pub mother: Option<MobId>,
    /// The blows of its mother a calf last saw (`Giant::poses`).
    pub mother_poses: u8,
    /// Ticks before it looks again for a berth to give.
    pub look: u32,
}

/// What a whale does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Phase {
    /// It swims at its depth.
    #[default]
    Cruise,
    /// It comes up to breathe.
    Rise,
    /// At the surface, it blows `blows` more times.
    Breathe { blows: u32 },
    /// It goes back down to its depth.
    Dive,
    /// It leaps out of the water, from `from` blocks under the surface.
    Breach { from: f32, surface: f32 },
    /// It swims away from where it was struck, deeper.
    Flee { from: Vec3 },
}

/// A whale as the others see it this tick, from the last.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub id: MobId,
    pub position: Vec3,
    pub rotation: Quat,
    pub size: f32,
    pub height: f32,
    pub pose: GiantPose,
    pub poses: u8,
    pub breathing: bool,
    pub speed: f32,
    pub dead: bool,
}

/// What the whales see of the sea around them: one another, and the boats.
#[derive(Default)]
pub struct Sea {
    pub whales: Vec<Seen>,
    pub boats: Vec<Vec3>,
}

impl Sea {
    /// The whales and the boats of `mobs`, and what each whale was doing (`minds`).
    pub fn of(mobs: &HashMap<MobId, ServerMob>, minds: &HashMap<MobId, Mind>) -> Self {
        let mut sea = Sea::default();
        for (&id, mob) in mobs {
            if mob.kind == MobKind::Boat {
                sea.boats.push(mob.position);
            }
            let Some(giant) = mob.giant.as_ref().filter(|_| mob.kind.is_sea_giant()) else {
                continue;
            };
            let mind = minds.get(&id);
            sea.whales.push(Seen {
                id,
                position: mob.position,
                rotation: mob.rotation,
                size: giant.size,
                height: mob.height,
                pose: giant.pose,
                poses: giant.poses,
                breathing: mind
                    .is_some_and(|mind| matches!(mind.phase, Phase::Rise | Phase::Breathe { .. })),
                speed: mind.map_or(0.0, |mind| mind.speed),
                dead: mob.damage >= mob.max_health(),
            });
        }
        sea
    }

    fn whale(&self, id: MobId) -> Option<&Seen> {
        self.whales.iter().find(|whale| whale.id == id)
    }
}

/// Whether a whale of `size` is a calf.
pub fn is_calf(size: f32) -> bool {
    size < CALF_BELOW
}

/// The least depth of water, surface to floor, a whale of `scale` swims into.
fn needed(scale: f32) -> f32 {
    SWIM_DEPTH * scale.max(0.5)
}

/// The water of the column of `at` (x and z) around the height `y`: the height of its surface
/// (the top of its highest cell) and of its floor (the top of the block under its lowest cell).
/// None where the cell at `y` is not water, or not loaded.
pub fn water_column(chunks: &ChunkMap, at: Vec3, y: f32) -> Option<(f32, f32)> {
    const UP: i32 = 96;
    const DOWN: i32 = 192;
    let cell = IVec3::new(at.x.floor() as i32, y.floor() as i32, at.z.floor() as i32);
    let watery = |cell: IVec3| {
        chunks
            .get_block(cell)
            .is_some_and(|block| block.id.is_watery())
    };
    if !watery(cell) {
        return None;
    }
    let up = (1..=UP)
        .find(|&dy| !watery(cell + IVec3::Y * dy))
        .unwrap_or(UP);
    let down = (1..=DOWN)
        .find(|&dy| !watery(cell - IVec3::Y * dy))
        .unwrap_or(DOWN);
    Some(((cell.y + up) as f32, (cell.y - down + 1) as f32))
}

/// Whether the water at `at` (x and z), around `y`, is deep enough for a whale of `scale`.
fn deep(chunks: &ChunkMap, at: Vec3, y: f32, scale: f32) -> bool {
    water_column(chunks, at, y).is_some_and(|(surface, floor)| surface - floor >= needed(scale))
}

/// The way along the level at `yaw`.
fn ahead(yaw: f32) -> Vec3 {
    Vec3::new(yaw.sin(), 0.0, yaw.cos())
}

/// Whether the way from `from` along `yaw` is open water for a whale of `scale`: deep enough
/// at half its look ahead and at the end of it.
fn open_way(chunks: &ChunkMap, from: Vec3, yaw: f32, scale: f32) -> bool {
    let look = LOOK_AHEAD * scale.max(0.6);
    [0.5, 1.0]
        .into_iter()
        .all(|part| deep(chunks, from + ahead(yaw) * look * part, from.y, scale))
}

/// The open way nearest to `yaw` (`open_way`), trying ever farther either side; none if all
/// are shut.
fn way_out(chunks: &ChunkMap, from: Vec3, yaw: f32, scale: f32) -> Option<f32> {
    const TRIES: i32 = 8;
    (0..=TRIES)
        .flat_map(|k| [k, -k])
        .map(|k| yaw + k as f32 * PI / TRIES as f32)
        .find(|&way| open_way(chunks, from, way, scale))
}

/// The rotation of a whale of `yaw` and `pitch` (nose up).
fn turned(yaw: f32, pitch: f32) -> Quat {
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch)
}

/// `value` moved toward `to` by at most `step`.
fn toward(value: f32, to: f32, step: f32) -> f32 {
    value + (to - value).clamp(-step, step)
}

fn ticks(seconds: f32) -> u32 {
    (seconds * WORLD_TICKS_PER_SECOND as f32).round() as u32
}

/// The next breath of a whale.
fn next_breath(rng: &mut impl Rng) -> u32 {
    ticks(rng.gen_range(BREATH_EVERY))
}

/// One tick of the whale `mob` (`giants::step`): returns whether its death is over, and it is
/// to be taken out of the world.
pub(super) fn step(
    mob: &mut ServerMob,
    giant: &mut Giant,
    mind: &mut Mind,
    fight: &mut Fight,
    around: &mut Around,
    sea: &Sea,
    rng: &mut impl Rng,
) -> bool {
    let delta = around.delta;
    if mob.damage >= mob.max_health() {
        mind.speed = 0.0;
        mob.velocity = Vec3::ZERO;
        // it rolls over and is gone
        return fight::dying(mob, giant, fight, &FALL) == Dying::Over;
    }
    if fight.act != Act::Calm {
        fight.act = Act::Calm;
    }
    let kind = mob.kind;
    let scale = giant.scale(kind);
    let cruise = kind.walk_speed() * scale.max(0.1).powf(0.4);
    let yaw = yaw_of(mob.rotation);
    if mind.breath == 0 {
        mind.breath = ticks(rng.gen_range(FIRST_BREATH));
    }
    // a blow sends it away, deeper; it never strikes back
    if let MobTarget::Player(striker) = mob.target {
        mob.target = MobTarget::None;
        let from = around
            .players
            .get(&striker)
            .map_or(mob.position, |player| player.position);
        if !matches!(mind.phase, Phase::Breach { .. }) {
            mind.phase = Phase::Flee { from };
            mind.clock = 0;
        }
    }

    if let Phase::Breach { from, surface } = mind.phase {
        mind.clock += 1;
        breach(mob, giant, mind, around, (from, surface, cruise), rng);
        return false;
    }

    // out of the water: down into it if it is under, else it lies where it is
    let Some((surface, floor)) = water_column(around.chunks, mob.position, mob.position.y) else {
        mind.speed = 0.0;
        giant.take_pose(GiantPose::Idle);
        let below = mob.position - Vec3::Y * (mob.height / 2.0 + 0.5);
        let free = around.chunks.get_block(below.floor().as_ivec3()).is_none()
            && around
                .chunks
                .is_chunk_loaded(shared::world::global_block_to_chunk_pos(
                    &below.floor().as_ivec3(),
                ));
        if free {
            mob.position.y -= 4.0 * delta;
        }
        mob.velocity = Vec3::ZERO;
        return false;
    };

    let half = mob.height / 2.0;
    let breathing_y = surface - half + SHOWS * scale.max(0.5);
    // at its depth, or as deep as it can over a shallow floor, but never out of the water
    let cruise_y = (surface - CRUISE_DEPTH * scale - half)
        .max(floor + CLEARANCE * scale + half)
        .min(breathing_y);
    let calf = is_calf(giant.size);

    // a calf follows its mother, or finds one
    if calf {
        let mother = mind
            .mother
            .and_then(|id| sea.whale(id))
            .filter(|whale| !whale.dead)
            .or_else(|| {
                sea.whales
                    .iter()
                    .filter(|whale| !is_calf(whale.size) && !whale.dead)
                    .map(|whale| (whale, whale.position.distance(mob.position)))
                    .filter(|(_, distance)| *distance <= ADOPT_DISTANCE)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(whale, _)| whale)
            })
            .copied();
        mind.mother = mother.map(|whale| whale.id);
        if let Some(mother) = mother {
            follow(
                mob,
                giant,
                mind,
                around,
                &mother,
                (surface, cruise_y, breathing_y),
            );
            return false;
        }
    }

    let mut speed = cruise;
    let mut target_y = cruise_y;
    let mut pitch_to = None;
    mind.clock += 1;
    match mind.phase {
        Phase::Cruise => {
            mind.breath = mind.breath.saturating_sub(1);
            if mind.breath == 0 {
                let room = surface - floor;
                let breaches = !calf
                    && rng.gen_bool(BREACH_CHANCE)
                    && room >= needed(scale) + 2.0 * scale
                    && mob.position.y <= surface - half - 2.0 * scale;
                mind.phase = if breaches {
                    giant.take_pose(GiantPose::Breach);
                    Phase::Breach {
                        from: surface - mob.position.y,
                        surface,
                    }
                } else {
                    Phase::Rise
                };
                mind.clock = 0;
            }
        }
        Phase::Rise => {
            target_y = breathing_y;
            speed = cruise * 0.7;
            if (mob.position.y - breathing_y).abs() < 0.3 {
                mind.phase = Phase::Breathe {
                    blows: rng.gen_range(BLOWS),
                };
                mind.clock = 0;
            }
        }
        Phase::Breathe { blows } => {
            target_y = breathing_y;
            speed = cruise * BREATHING_SPEED;
            if mind.clock == 1 {
                giant.take_pose(GiantPose::Spout);
            }
            if mind.clock >= ticks(BLOW_SECONDS) {
                mind.clock = 0;
                mind.phase = match blows.saturating_sub(1) {
                    0 => Phase::Dive,
                    blows => Phase::Breathe { blows },
                };
            }
        }
        Phase::Dive => {
            pitch_to = Some(-MOST_PITCH);
            if mob.position.y <= cruise_y + 0.5 {
                mind.phase = Phase::Cruise;
                mind.breath = next_breath(rng);
                mind.clock = 0;
            }
        }
        // taken before (`breach`)
        Phase::Breach { .. } => {}
        Phase::Flee { from } => {
            speed = cruise * FLEE_SPEED;
            target_y = (cruise_y - 4.0 * scale)
                .max(floor + CLEARANCE * scale + half)
                .min(cruise_y);
            let away = (mob.position - from).xz();
            if away.length_squared() > 1e-4 {
                let way = away.x.atan2(away.y);
                mind.goal = Some(mob.position + ahead(way) * 64.0);
            }
            if mind.clock >= ticks(FLEE_SECONDS) {
                mind.phase = Phase::Cruise;
                mind.clock = 0;
            }
        }
    }

    // its way: a long arc to its goal, away from the shallows, the players and the boats
    let mut yaw_to = match mind.goal {
        Some(goal) if (goal - mob.position).xz().length() > 8.0 => {
            let to = (goal - mob.position).xz();
            to.x.atan2(to.y)
        }
        _ => {
            let way = yaw + rng.gen_range(-BEND..BEND);
            mind.goal = Some(mob.position + ahead(way) * rng.gen_range(LEG) * scale.max(0.5));
            way
        }
    };
    mind.look = mind.look.saturating_sub(1);
    if mind.look == 0 {
        mind.look = ticks(1.0);
        if let Some(away) = berth(mob, giant.size, around.players, &sea.boats) {
            yaw_to = away;
            mind.goal = Some(mob.position + ahead(away) * 48.0);
        }
    }
    if !open_way(around.chunks, mob.position, yaw_to, scale)
        || !open_way(around.chunks, mob.position, yaw, scale)
    {
        match way_out(around.chunks, mob.position, yaw_to, scale) {
            Some(way) => {
                yaw_to = way;
                mind.goal = Some(mob.position + ahead(way) * 48.0 * scale.max(0.5));
            }
            // shut in: it turns where it is, looking for a way
            None => {
                speed = 0.0;
                yaw_to = yaw + PI / 2.0;
                mind.goal = None;
            }
        }
        // it does not swim on into the shallows while it turns
        if !open_way(around.chunks, mob.position, yaw, scale) {
            speed = speed.min(cruise * 0.25);
        }
    }

    // it turns slowly, and slows down while it turns hard
    let off = wrap(yaw_to - yaw);
    let most = TURN_RATE / scale.max(0.25).sqrt() * delta;
    let yaw = yaw + off.clamp(-most, most);
    let speed = speed * (1.0 - (off.abs() / PI).min(1.0) * 0.6);
    mind.speed = toward(mind.speed, speed, cruise * delta);
    swim(
        mob,
        mind,
        around.chunks,
        (yaw, target_y, pitch_to),
        (scale, delta),
    );
    let moving = mind.speed > 0.3;
    if !matches!(mind.phase, Phase::Breathe { .. }) || giant.pose != GiantPose::Spout {
        giant.take_pose(if moving {
            GiantPose::Walk
        } else {
            GiantPose::Idle
        });
    }
    false
}

/// Moves a whale along `yaw` at its speed, its centre eased toward `target_y`, pitched as it
/// rises or dives (or toward `pitch_to`): it never leaves the water, and never goes into a
/// block.
fn swim(
    mob: &mut ServerMob,
    mind: &mut Mind,
    chunks: &ChunkMap,
    (yaw, target_y, pitch_to): (f32, f32, Option<f32>),
    (scale, delta): (f32, f32),
) {
    let climb = CLIMB_SPEED * scale.max(0.5).sqrt();
    let dy = (target_y - mob.position.y).clamp(-climb * delta, climb * delta);
    let forward = ahead(yaw) * mind.speed * delta;
    // straight on; else sliding along what stops it; else only up or down; all in the water
    let next = [
        forward,
        forward.with_z(0.0),
        forward.with_x(0.0),
        Vec3::ZERO,
    ]
    .into_iter()
    .map(|step| mob.position + step + Vec3::Y * dy)
    .find(|next| water_column(chunks, *next, next.y).is_some())
    .unwrap_or(mob.position);
    mob.velocity = (next - mob.position) / delta.max(1e-4);
    mob.position = next;
    let level = mob.velocity.xz().length().max(0.5);
    let pitch = pitch_to.unwrap_or_else(|| (mob.velocity.y / level).atan().clamp(-0.35, 0.35));
    mind.pitch = toward(
        mind.pitch,
        pitch.clamp(-MOST_PITCH, MOST_PITCH),
        PITCH_RATE * delta,
    );
    mob.rotation = turned(yaw, mind.pitch);
}

/// The way away from the nearest player or boat in the way of `mob`, a whale of `size`, if one
/// is: in front of it or beside it, within its berth.
fn berth(
    mob: &ServerMob,
    size: f32,
    players: &HashMap<PlayerId, Player>,
    boats: &[Vec3],
) -> Option<f32> {
    let reach = BERTH + size * 0.5;
    let near = players
        .values()
        .filter(|player| !player.is_dead())
        .map(|player| player.position)
        .chain(boats.iter().copied())
        .filter(|at| (at.y - mob.position.y).abs() <= size * 0.4 + BERTH)
        .map(|at| (at, (at - mob.position).xz().length()))
        .filter(|&(_, distance)| distance <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    let away = (mob.position - near.0).xz();
    let away = if away.length_squared() < 1e-4 {
        ahead(yaw_of(mob.rotation)).xz()
    } else {
        away
    };
    Some(away.x.atan2(away.y))
}

/// One tick of a breach: it rises fast from `from` blocks under the `surface`, leaves the water
/// at `WHALE_BREACH.leaves`, flies and falls back into it at `lands`, and comes level at its
/// depth by `length` (times its tempo), then breathes.
fn breach(
    mob: &mut ServerMob,
    giant: &mut Giant,
    mind: &mut Mind,
    around: &Around,
    (from, surface, cruise): (f32, f32, f32),
    rng: &mut impl Rng,
) {
    let delta = around.delta;
    let tempo = giant.tempo(mob.kind);
    let t = mind.clock as f32 * delta / tempo;
    let half = mob.height / 2.0;
    let (leaves, lands, length) = (WHALE_BREACH.leaves, WHALE_BREACH.lands, WHALE_BREACH.length);
    // the times are its clip's: in the world they last `tempo` times longer
    let air = (lands - leaves) * tempo;
    let rise = BREACH_GRAVITY * air / 2.0;
    let start = surface - from;
    let (y, pitch) = if t <= leaves {
        // from rest at its depth to the surface at the speed of its leap: a cubic
        let s = t / leaves;
        let (h00, h01, h11) = (
            2.0 * s * s * s - 3.0 * s * s + 1.0,
            -2.0 * s * s * s + 3.0 * s * s,
            s * s * s - s * s,
        );
        let y = h00 * start + h01 * surface + h11 * leaves * tempo * rise;
        (y, BREACH_PITCH * s * s * (3.0 - 2.0 * s))
    } else if t <= lands {
        let flown = (t - leaves) * tempo;
        let y = surface + rise * flown - BREACH_GRAVITY * flown * flown / 2.0;
        let s = (t - leaves) / (lands - leaves);
        (y, BREACH_PITCH + (BREACH_LANDS_PITCH - BREACH_PITCH) * s)
    } else {
        let after = (t - lands) * tempo;
        let depth = from * (1.0 - (-rise / from.max(1.0) * after).exp());
        let s = ((t - lands) / (length - lands)).min(1.0);
        (surface - depth, BREACH_LANDS_PITCH * (1.0 - s))
    };
    let y = y.max(start.min(surface - half));
    let yaw = yaw_of(mob.rotation);
    let forward = ahead(yaw) * cruise * BREACH_SPEED * delta;
    let mut next = mob.position + forward;
    // over the shallows it goes up and down only
    if !deep(around.chunks, next, start, giant.scale(mob.kind)) {
        next = mob.position;
    }
    next.y = y;
    mob.velocity = (next - mob.position) / delta.max(1e-4);
    mob.position = next;
    mind.pitch = pitch;
    mind.speed = cruise * BREACH_SPEED;
    mob.rotation = turned(yaw, pitch);
    if t >= length {
        mind.phase = Phase::Breathe {
            blows: rng.gen_range(BLOWS.start..BLOWS.end - 1),
        };
        mind.clock = 0;
    }
}

/// One tick of a calf beside its `mother`: it swims to its place at her side, as fast as it
/// must, at her depth (its back as high as hers) unless she leaps, and blows when she does.
fn follow(
    mob: &mut ServerMob,
    giant: &mut Giant,
    mind: &mut Mind,
    around: &Around,
    mother: &Seen,
    (surface, cruise_y, breathing_y): (f32, f32, f32),
) {
    let delta = around.delta;
    let kind = mob.kind;
    let scale = giant.scale(kind);
    let mother_scale = mother.size / kind.native_size().unwrap_or(mother.size).max(1.0);
    let half = mob.height / 2.0;
    // by her flank toward her head, on her left, else on her right, else behind her, where the
    // water is deep enough for it
    let side = CALF_SIDE * mother_scale + mob.width / 2.0 + CALF_GAP;
    let mother_yaw = yaw_of(mother.rotation);
    let along = CALF_FORWARD * mother_scale;
    let places = [
        Vec3::new(side, 0.0, along),
        Vec3::new(-side, 0.0, along),
        Vec3::new(0.0, 0.0, -side - along),
    ]
    .map(|offset| mother.position + Quat::from_rotation_y(mother_yaw) * offset);
    let place = places
        .into_iter()
        .find(|place| deep(around.chunks, *place, mob.position.y, scale))
        .unwrap_or(mother.position);
    // its back as high as hers, under the water, unless she leaps or it would go aground
    let mother_top = mother.position.y + mother.height / 2.0;
    let mut target_y = if mother.pose == GiantPose::Breach {
        cruise_y
    } else if mother.breathing {
        breathing_y
    } else {
        (mother_top - half).min(surface - half - 1.0)
    };
    if let Some((_, floor)) = water_column(around.chunks, mob.position, mob.position.y) {
        target_y = target_y
            .max(floor + CLEARANCE * scale + half)
            .min(breathing_y);
    }
    let to = (place - mob.position).xz();
    let cruise = kind.walk_speed();
    let speed = (mother.speed + to.length() * CALF_PULL).min(cruise * CALF_MOST_SPEED);
    let yaw = yaw_of(mob.rotation);
    let yaw_to = if to.length() > 1.5 {
        to.x.atan2(to.y)
    } else {
        mother_yaw
    };
    let off = wrap(yaw_to - yaw);
    let most = CALF_TURNS * TURN_RATE / scale.max(0.25).sqrt() * delta;
    let yaw = yaw + off.clamp(-most, most);
    // it slows down while it turns round, else it would go in circles around its place
    let speed = speed * off.cos().max(CALF_TURNING_SPEED);
    // close to its place it goes at her pace, straight
    mind.speed = if to.length() > 1.5 {
        toward(mind.speed, speed, cruise * 2.0 * delta)
    } else {
        mother.speed
    };
    swim(
        mob,
        mind,
        around.chunks,
        (yaw, target_y, None),
        (scale, delta),
    );
    // it blows as she does, once its back is out
    let out = mob.position.y + half >= surface - 0.5;
    if mother.poses != mind.mother_poses {
        mind.mother_poses = mother.poses;
        if mother.pose == GiantPose::Spout && out {
            giant.take_pose(GiantPose::Spout);
            return;
        }
    }
    if giant.pose != GiantPose::Spout || !out {
        giant.take_pose(if mind.speed > 0.3 {
            GiantPose::Walk
        } else {
            GiantPose::Idle
        });
    }
}

// The wild whales.

/// Ticks between two looks for a whale around each player: a minute.
pub const SPAWN_INTERVAL_TICKS: u64 = 60 * WORLD_TICKS_PER_SECOND;
/// The chance a player at sea is brought whales at each look.
const SPAWN_CHANCE: f64 = 0.25;
/// The chance the whales brought are a mother and her calf rather than one alone.
const PAIR_CHANCE: f64 = 0.7;
/// How far from the player, along the level, the whales come, in blocks.
const SPAWN_RING: Range<f32> = 64.0..112.0;
/// The least depth of the water they come in, surface to floor, in blocks, and how far around
/// it must be deep too (`open_sea`).
pub const SPAWN_DEPTH: f32 = 15.0;
const OPEN_RADIUS: f32 = 32.0;
const OPEN_DEPTH: f32 = 10.0;
/// No whale comes within this of another, in blocks: the whales of a sea stay few.
pub const SPACING: f32 = 256.0;
/// The most wild whales in a world.
pub const WORLD_CAP: usize = 8;
/// A wild whale this far from every player goes, in blocks: past what any player sees.
pub const DESPAWN_DISTANCE: f32 = (super::GIANT_VIEW_MAX * shared::CHUNK_SIZE) as f32;

/// Whether the water at `at` (x and z) is open sea: deep (`SPAWN_DEPTH`) under `at`, and deep
/// all around it within `OPEN_RADIUS`. Returns the surface and the floor under `at`.
pub fn open_sea(chunks: &ChunkMap, at: Vec3) -> Option<(f32, f32)> {
    // the surface of the water under the point, looked for from its height down
    let top = (0..64)
        .map(|down| at.y - down as f32)
        .find(|&y| water_column(chunks, at, y).is_some())?;
    let (surface, floor) = water_column(chunks, at, top)?;
    if surface - floor < SPAWN_DEPTH {
        return None;
    }
    let probe = surface - 1.5;
    let all_round = (0..8).all(|k| {
        let way = k as f32 * TAU / 8.0;
        water_column(chunks, at + ahead(way) * OPEN_RADIUS, probe)
            .is_some_and(|(_, floor)| surface - floor >= OPEN_DEPTH)
    });
    all_round.then_some((surface, floor))
}

/// Whether wild whales may come at `spot`: no whale within `SPACING`, fewer than `WORLD_CAP`
/// wild ones in the world, and no player nearer than the start of the ring.
pub fn may_come_at(
    spot: Vec3,
    players: impl IntoIterator<Item = Vec3>,
    whales: &[Vec3],
    wild: usize,
) -> bool {
    let flat = |at: Vec3| at.with_y(0.0);
    wild < WORLD_CAP
        && whales
            .iter()
            .all(|whale| flat(*whale).distance(flat(spot)) >= SPACING)
        && players
            .into_iter()
            .all(|player| flat(player).distance(flat(spot)) >= SPAWN_RING.start)
}

/// The whales that come at `spot`, in open sea of `surface` and `floor`: a grown whale at its
/// depth, and, if `pair`, its calf at its side.
pub fn pod(
    spot: Vec3,
    (surface, floor): (f32, f32),
    pair: bool,
    rng: &mut impl Rng,
) -> Vec<ServerMob> {
    let kind = MobKind::Whale;
    let native = kind.native_size().unwrap_or(30.0);
    let height = kind.size().y;
    let feet_y = (surface - CRUISE_DEPTH - height).max(floor + CLEARANCE);
    let yaw = rng.gen_range(0.0..TAU);
    let mut mother = ServerMob::new_giant(kind, spot.with_y(feet_y), native);
    mother.rotation = Quat::from_rotation_y(yaw);
    let mut pod = vec![mother];
    if pair {
        let side = Quat::from_rotation_y(yaw) * Vec3::X * (CALF_SIDE + 4.0);
        let mut calf = ServerMob::new_giant(kind, spot.with_y(feet_y + 1.0) + side, CALF_SIZE);
        calf.rotation = Quat::from_rotation_y(yaw);
        pod.push(calf);
    }
    pod
}

/// Every `SPAWN_INTERVAL_TICKS`, the wild whales far from every player go, and each player
/// over the open sea has a chance of whales coming in the ring around it (`open_sea`,
/// `may_come_at`), unless the world's rule `mob_spawning` is off.
pub fn spawning_system(
    mut world_map: ResMut<ServerWorldMap>,
    time: Res<ServerTime>,
    rules: Option<Res<shared::world::WorldRules>>,
) {
    if !time.0.is_multiple_of(SPAWN_INTERVAL_TICKS) {
        return;
    }
    shared::perf_scope!("server.mobs.whales");
    let spawning = crate::world::rules::rules_of(rules.as_deref()).mob_spawning;
    let map = world_map.as_mut();
    despawn_far(map);
    if spawning {
        spawn_around_players(map, &mut shared::dice::rng());
    }
}

/// Takes away the wild whales (not hatched nor summoned: `ServerMob::hatched`) farther than
/// `DESPAWN_DISTANCE` from every player.
fn despawn_far(map: &mut ServerWorldMap) {
    let globes = map.chunks.globes();
    let players: Vec<Vec3> = map.players.values().map(|player| player.position).collect();
    map.mobs.retain(|_, mob| {
        !mob.kind.is_sea_giant()
            || mob.hatched.is_some()
            || players
                .iter()
                .any(|&player| globes.distance(mob.position, player) <= DESPAWN_DISTANCE)
    });
}

/// Gives each player its chance of whales (`spawning_system`).
pub fn spawn_around_players(map: &mut ServerWorldMap, rng: &mut impl Rng) {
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
        let spot = player.position + ahead(angle) * rng.gen_range(SPAWN_RING);
        let Some(water) = open_sea(&map.chunks, spot.with_y(player.position.y + 16.0)) else {
            continue;
        };
        let globes = map.chunks.globes();
        let whales: Vec<Vec3> = map
            .mobs
            .values()
            .filter(|mob| mob.kind.is_sea_giant())
            .map(|mob| globes.nearest(spot, mob.position))
            .collect();
        let wild = map
            .mobs
            .values()
            .filter(|mob| mob.kind.is_sea_giant() && mob.hatched.is_none())
            .count();
        let players = map
            .players
            .values()
            .map(|player| globes.nearest(spot, player.position));
        if !may_come_at(spot, players, &whales, wild) {
            continue;
        }
        for whale in pod(spot, water, rng.gen_bool(PAIR_CHANCE), rng) {
            crate::mob::add_mob(&mut map.mobs, &mut map.changed_mobs, whale);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::World;
    use shared::world::{BlockData, BlockDirection, BlockId, WorldRules};

    /// The sea's surface: its top water cells are at `SURFACE - 1`.
    const SURFACE: i32 = 64;
    /// The deep water spans x and z within `DEEP` of the origin, its floor at `FLOOR`; around
    /// it a shelf of `SHALLOW` blocks of water out to `SHELF`, then land.
    const DEEP: i32 = 56;
    const FLOOR: i32 = SURFACE - 30;
    const SHELF: i32 = 72;
    const SHALLOW: i32 = 4;

    fn block(id: BlockId) -> BlockData {
        BlockData::new(id, BlockDirection::Front)
    }

    /// A deep sea ringed by shallows and land, with `whales` in it.
    fn sea(whales: Vec<ServerMob>) -> ServerWorldMap {
        let r = SHELF + 8;
        let mut chunks = ChunkMap::with_loaded_region(
            IVec3::new(-r - 16, FLOOR - 16, -r - 16),
            IVec3::new(r + 16, SURFACE + 32, r + 16),
        );
        for x in -r..=r {
            for z in -r..=r {
                let edge = x.abs().max(z.abs());
                let floor = if edge < DEEP {
                    FLOOR
                } else if edge < SHELF {
                    SURFACE - SHALLOW
                } else {
                    SURFACE + 2
                };
                for y in FLOOR - 2..floor {
                    chunks.set_block(IVec3::new(x, y, z), block(BlockId::Sand));
                }
                for y in floor..SURFACE {
                    chunks.set_block(IVec3::new(x, y, z), block(BlockId::Water));
                }
            }
        }
        let mobs = whales
            .into_iter()
            .enumerate()
            .map(|(id, whale)| (id as MobId + 1, whale))
            .collect();
        ServerWorldMap {
            chunks,
            mobs,
            ..Default::default()
        }
    }

    fn whale_at(x: f32, z: f32, size: f32) -> ServerMob {
        let height = MobKind::Whale.size().y * size / MobKind::Whale.native_size().unwrap();
        let feet = Vec3::new(x, (SURFACE as f32) - CRUISE_DEPTH - height, z);
        ServerMob::new_giant(MobKind::Whale, feet, size)
    }

    fn run(
        map: ServerWorldMap,
        ticks: u32,
        mut each: impl FnMut(&ServerWorldMap),
    ) -> ServerWorldMap {
        let mut world = World::new();
        world.insert_resource(map);
        world.insert_resource(WorldRules::default());
        for _ in 0..ticks {
            world.run_system_once(super::super::giants_system).unwrap();
            each(world.resource::<ServerWorldMap>());
        }
        world.remove_resource::<ServerWorldMap>().unwrap()
    }

    fn seconds(seconds: f32) -> u32 {
        ticks(seconds)
    }

    fn adult() -> f32 {
        MobKind::Whale.native_size().unwrap()
    }

    #[test]
    fn a_whale_keeps_to_the_deep_water_and_never_strands() {
        // headed straight for the shore, it turns away from the shallows
        let mut whale = whale_at(0.5, 0.5, adult());
        whale.rotation = Quat::from_rotation_y(PI / 2.0);
        let map = run(sea(vec![whale]), seconds(240.0), |map| {
            let whale = &map.mobs[&1];
            // the water under it: its middle is out of it through a breach
            let probe = whale.position.y.min(SURFACE as f32 - 1.5);
            let column = water_column(&map.chunks, whale.position, probe);
            let (surface, floor) = column.expect("in the water");
            assert!(
                surface - floor >= needed(1.0),
                "over the shallows at {}",
                whale.position
            );
            assert!(
                whale.position.y - whale.height / 2.0 >= floor,
                "in the floor"
            );
        });
        let whale = &map.mobs[&1];
        assert!(whale.position.xz().length() > 1.0, "it swam");
    }

    #[test]
    fn a_whale_put_in_the_shallows_swims_out_to_the_deep() {
        let mut whale = whale_at(0.5, 0.5, adult());
        let shallow = (DEEP + SHELF) as f32 / 2.0;
        whale.position = Vec3::new(shallow, SURFACE as f32 - 2.0, 0.5);
        whale.rotation = Quat::from_rotation_y(PI / 2.0);
        let map = run(sea(vec![whale]), seconds(60.0), |_| {});
        let whale = &map.mobs[&1];
        assert!(
            whale.position.x < DEEP as f32,
            "still over the shallows: {}",
            whale.position
        );
    }

    #[test]
    fn a_whale_struck_swims_away_and_never_strikes_back() {
        use shared::players::Player;
        let mut map = sea(vec![whale_at(0.5, 0.5, adult())]);
        let player = Player {
            id: 7,
            position: Vec3::new(0.5, SURFACE as f32 - 8.0, -6.0),
            ..Default::default()
        };
        let health = player.health;
        map.players.insert(player.id, player);
        let whale = map.mobs.get_mut(&1).unwrap();
        crate::mob::combat::wound(whale, 7, 1, Vec3::ZERO);
        let start = map.mobs[&1].position;
        let map = run(map, seconds(20.0), |map| {
            assert_eq!(map.players[&7].health, health, "it hurt the player");
            assert!(
                !matches!(map.mobs[&1].target, MobTarget::Player(_)),
                "it hunts the player"
            );
        });
        let whale = &map.mobs[&1];
        let player = map.players[&7].position;
        assert!(
            whale.position.distance(player) > start.distance(player),
            "it stayed by who struck it"
        );
    }

    #[test]
    fn a_calf_stays_by_its_mother() {
        let mother = whale_at(0.5, 0.5, adult());
        let calf = whale_at(12.0, 0.5, CALF_SIZE);
        let mut farthest: f32 = 0.0;
        let reach = adult();
        run(sea(vec![mother, calf]), seconds(300.0), |map| {
            let (mother, calf) = (&map.mobs[&1], &map.mobs[&2]);
            farthest = farthest.max(mother.position.distance(calf.position));
            assert!(
                farthest < reach,
                "the calf strayed {farthest} blocks from its mother"
            );
        });
        assert!(farthest > 0.0);
    }

    #[test]
    fn a_whale_comes_up_to_breathe_and_blows() {
        let whale = whale_at(0.5, 0.5, adult());
        let mut blew = false;
        let mut back_out = false;
        let longest = BREATH_EVERY.end + 30.0;
        run(sea(vec![whale]), seconds(longest), |map| {
            let whale = &map.mobs[&1];
            let giant = whale.giant.as_ref().unwrap();
            blew |= giant.pose == GiantPose::Spout;
            back_out |= whale.position.y + whale.height / 2.0 > SURFACE as f32;
        });
        assert!(blew, "it never blew");
        assert!(back_out, "its back never came out of the water");
    }

    #[test]
    fn whales_come_only_to_open_deep_sea_far_from_players_and_other_whales() {
        let map = sea(Vec::new());
        let high = SURFACE as f32 + 10.0;
        assert!(open_sea(&map.chunks, Vec3::new(0.5, high, 0.5)).is_some());
        let shelf = (DEEP + SHELF) as f32 / 2.0;
        assert!(open_sea(&map.chunks, Vec3::new(shelf, high, 0.5)).is_none());
        // near the edge of the deep: not open all round
        let edge = DEEP as f32 - OPEN_RADIUS / 2.0;
        assert!(open_sea(&map.chunks, Vec3::new(edge, high, 0.5)).is_none());
        let spot = Vec3::ZERO;
        let far = Vec3::new(SPAWN_RING.end, 0.0, 0.0);
        assert!(may_come_at(spot, [far], &[], 0));
        assert!(!may_come_at(spot, [Vec3::X * 10.0], &[], 0));
        assert!(!may_come_at(spot, [far], &[Vec3::X * 50.0], 0));
        assert!(may_come_at(spot, [far], &[Vec3::X * (SPACING + 1.0)], 0));
        assert!(!may_come_at(spot, [far], &[], WORLD_CAP));
    }

    #[test]
    fn a_pod_is_a_grown_whale_and_its_calf_in_the_water() {
        let map = sea(Vec::new());
        let water = open_sea(&map.chunks, Vec3::new(0.5, 80.0, 0.5)).unwrap();
        let pod = pod(
            Vec3::new(0.5, 0.0, 0.5),
            water,
            true,
            &mut shared::dice::rng(),
        );
        let sizes: Vec<f32> = pod
            .iter()
            .map(|whale| whale.giant.as_ref().unwrap().size)
            .collect();
        assert!(sizes.iter().any(|size| !is_calf(*size)));
        assert!(sizes.iter().any(|size| is_calf(*size)));
        for whale in &pod {
            assert!(water_column(&map.chunks, whale.position, whale.position.y).is_some());
        }
    }

    #[test]
    fn wild_whales_far_from_every_player_go_and_hatched_ones_stay() {
        let mut map = sea(vec![
            whale_at(0.5, 0.5, adult()),
            whale_at(30.0, 0.5, adult()),
        ]);
        map.mobs.get_mut(&2).unwrap().hatched = Some(Vec3::ZERO);
        let player = shared::players::Player {
            position: Vec3::new(DESPAWN_DISTANCE * 2.0, 70.0, 0.0),
            ..Default::default()
        };
        map.players.insert(player.id, player);
        despawn_far(&mut map);
        assert!(!map.mobs.contains_key(&1));
        assert!(map.mobs.contains_key(&2));
    }
}
