//! The camera of a replay that places itself (`Eyes::Auto`).
//!
//! A replay is whole on its reel before its first picture: the way of the camera is made for a
//! whole pass at once, so that it leaves before what it goes to see. Every `STEP` seconds of the
//! window, places all about the action are given a cost (`Scene::cost`): a player hidden behind a
//! block or another player, a wall at the camera, the line a player runs along. The way is the
//! cheapest one through all the steps, what it moves by counted in, so that the camera never
//! jumps from a good place to another. It is then smoothed on both sides of each moment, with no
//! lag, and kept out of the blocks.
//!
//! Each pass has an angle of its own (`ANGLES`): from afar, near, then from the other side. The
//! blocks are those the map had at each moment (`Blocks`), whatever the map holds now.

use std::f32::consts::TAU;

use bevy::math::bounding::Aabb3d;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::gravity::Gravity;
use shared::messages::{PlayerId, ServerToClientMessage};
use shared::world::{BlockData, BlockHitbox, BlockTransparency, ChunkMap};

use super::tape::{Reel, DOUBLE};
use crate::camera::CAMERA_CLEARANCE;

/// The seconds of the round between two steps of the way.
const STEP: f64 = 0.2;
/// The seconds of the round between two points of the way once smoothed.
const FINE_STEP: f64 = 0.05;
/// The places about the action at each step: how many around it, how high over it, in degrees, and
/// how far, as a share of the distance that shows it whole, with the cost of each.
const AROUND: usize = 24;
const HEIGHTS: [f32; 3] = [12.0, 24.0, 40.0];
const REACHES: [(f32, f32); 3] = [(0.55, 0.6), (1.0, 0.0), (1.4, 0.35)];
/// How far from the action the camera is at least, in blocks, and how much farther for each block
/// what it shows is spread over, through a lens of `LENS`, as a tangent of half its angle.
const NEAREST: f32 = 4.2;
const PER_SPREAD: f32 = 1.15;
const LENS: f32 = 0.55;
/// How far under the action the camera aims, as a share of its distance: the panel is at the
/// bottom of the screen.
const OVER_THE_PANEL: f32 = 0.17;
/// How long before it goes there the camera looks where a player goes, in seconds.
const AHEAD: f64 = 0.8;
/// How far from the player shown first another is of the action, in blocks, and no more.
const MET: f32 = 9.0;
const APART: f32 = 15.0;
/// The most other players the camera frames with the first.
const MOST_OTHERS: usize = 3;
/// How long a player that died is still of the action, in seconds.
const MOURNED: f64 = 1.0;
/// How far the camera goes down after a player that falls, in blocks, below where it was
/// `FALL_SECONDS` before.
const FALL_FOLLOWED: f32 = 6.0;
const FALL_SECONDS: f64 = 1.2;
/// The costs: a player whole hidden, one behind another, a block at the camera, a player that runs
/// straight to or from the camera, the side the first pass had, and a move of a block between two
/// steps, squared.
const HIDDEN: f32 = 6.0;
const BEHIND_ANOTHER: f32 = 4.0;
const IN_A_WALL: f32 = 50.0;
const ALONG_THE_RUN: f32 = 1.6;
const SAME_SIDE: f32 = 1.8;
const MOVE: f32 = 0.55;
/// How much of the move of the action the camera is asked to follow.
const FOLLOWED: f32 = 0.7;
/// How wide the way is smoothed, in seconds of the round: that of the camera, that of its aim.
const SMOOTH_WAY: f64 = 0.34;
const SMOOTH_AIM: f64 = 0.22;
/// The half width of the body of a player that hides another, and the half height.
const BODY: Vec2 = Vec2::new(0.42, 0.95);

/// The angle of a pass: how far the camera is, as a share of the usual, how high, in degrees, and
/// whether it stays on the other side of the action than the first pass.
struct Angle {
    reach: f32,
    height: f32,
    other_side: bool,
}

const ANGLES: [Angle; 3] = [
    Angle {
        reach: 1.2,
        height: 28.0,
        other_side: false,
    },
    Angle {
        reach: 0.82,
        height: 17.0,
        other_side: false,
    },
    Angle {
        reach: 1.0,
        height: 24.0,
        other_side: true,
    },
];

/// The way of the camera over a pass, and what is up for it.
#[derive(Clone, Debug)]
pub struct Way {
    start: f64,
    /// The places of the camera and what it looks at, each `FINE_STEP` after the one before.
    points: Vec<(Vec3, Vec3)>,
    up: Vec3,
    /// The way from the action to the camera at each step, before it is smoothed.
    sides: Vec<Vec3>,
}

impl Way {
    /// The camera at `at` seconds of the reel.
    pub fn pose(&self, at: f64) -> Transform {
        let (place, aim) = self.seen_from(at);
        Transform::from_translation(place).looking_at(aim, self.up)
    }

    /// Where the camera is at `at` seconds of the reel, and what it looks at.
    fn seen_from(&self, at: f64) -> (Vec3, Vec3) {
        let along = ((at - self.start) / FINE_STEP).clamp(0.0, (self.points.len() - 1) as f64);
        let index = along as usize;
        let from = self.points[index];
        let to = self.points.get(index + 1).copied().unwrap_or(from);
        let t = along.fract() as f32;
        (from.0.lerp(to.0, t), from.1.lerp(to.1, t))
    }
}

/// The ways of the camera over the passes of a replay, each made as its pass starts.
#[derive(Default)]
pub struct Ways {
    ways: [Option<Way>; ANGLES.len()],
    /// The one given last.
    last: usize,
}

impl Ways {
    /// The way of the pass `pass`. `focus` are the players it shows first, `lens` the tangent of
    /// half the smallest angle of view.
    pub fn of(
        &mut self,
        pass: u32,
        reel: &Reel,
        focus: &[PlayerId],
        map: &ChunkMap,
        lens: f32,
    ) -> Option<&Way> {
        let angle = pass as usize % ANGLES.len();
        self.last = angle;
        if ANGLES[angle].other_side && self.ways[0].is_none() {
            self.ways[0] =
                Scene::new(reel, focus, map).map(|scene| scene.way(&ANGLES[0], lens, &[]));
        }
        if self.ways[angle].is_none() {
            let first = (self.ways[0].as_ref()).filter(|_| ANGLES[angle].other_side);
            let avoided = first.map_or(Vec::new(), |way| way.sides.clone());
            self.ways[angle] =
                Scene::new(reel, focus, map).map(|scene| scene.way(&ANGLES[angle], lens, &avoided));
        }
        self.ways[angle].as_ref()
    }

    /// What is up for the way given last.
    pub fn up(&self) -> Option<Vec3> {
        Some(self.ways[self.last].as_ref()?.up)
    }

    /// What the way given last looks at, at `at` seconds of the reel.
    pub fn aim(&self, at: f64) -> Option<Vec3> {
        Some(self.ways[self.last].as_ref()?.seen_from(at).1)
    }
}

/// The blocks as they were at each frame of a reel, whatever frame the map is at.
struct Blocks<'a> {
    map: &'a ChunkMap,
    /// The changes of each cell, in order: the frame, what was there before and after.
    changes: HashMap<IVec3, Vec<(usize, Option<BlockData>, Option<BlockData>)>>,
}

impl<'a> Blocks<'a> {
    fn new(reel: &Reel, map: &'a ChunkMap) -> Self {
        let mut changes: HashMap<_, Vec<_>> = HashMap::new();
        for (index, frame) in reel.frames.iter().enumerate() {
            for change in &frame.map.blocks {
                let of_cell = changes.entry(change.at).or_default();
                of_cell.push((index, change.before, change.after));
            }
        }
        Self { map, changes }
    }

    fn get(&self, cell: IVec3, frame: usize) -> Option<BlockData> {
        let Some(changes) = self.changes.get(&cell) else {
            return self.map.get_block(cell).copied();
        };
        match changes.iter().rfind(|change| change.0 <= frame) {
            Some(change) => change.2,
            None => changes[0].1,
        }
    }

    /// Whether a camera at `at` would be in a block, or too near one.
    fn touch(&self, at: Vec3, frame: usize, movers: Option<f64>) -> bool {
        let low = (at - CAMERA_CLEARANCE).floor().as_ivec3();
        let high = (at + CAMERA_CLEARANCE).floor().as_ivec3();
        let solid = |cell| {
            let block = self.get(cell, frame);
            block.is_some_and(|block| !matches!(block.get_hitbox(), BlockHitbox::None))
        };
        let cells = (low.x..=high.x).flat_map(|x| {
            (low.y..=high.y).flat_map(move |y| (low.z..=high.z).map(move |z| IVec3::new(x, y, z)))
        });
        let around = Aabb3d::new(at, Vec3::splat(CAMERA_CLEARANCE));
        cells.into_iter().any(solid)
            || movers.is_some_and(|tick| self.map.movers().overlaps(&around, tick as u64))
    }

    /// Whether a block stands between `from` and `to`, their own cells left out.
    fn hide(&self, from: Vec3, to: Vec3, frame: usize) -> bool {
        let way = to - from;
        let (mut cell, last) = (from.floor().as_ivec3(), to.floor().as_ivec3());
        let step = way.signum().as_ivec3();
        let per_cell = way.abs().recip();
        let edge = cell.as_vec3() + step.max(IVec3::ZERO).as_vec3();
        // an axis the way does not go along is never the next one
        let mut next = Vec3::select(way.cmpeq(Vec3::ZERO), Vec3::INFINITY, (edge - from) / way);
        for _ in 0..(last - cell).abs().element_sum() {
            let axis = next.min_position();
            cell[axis] += step[axis];
            next[axis] += per_cell[axis];
            if cell == last {
                return false;
            }
            let block = self.get(cell, frame);
            if block.is_some_and(|block| {
                block.id.get_visibility() == BlockTransparency::Solid
                    && matches!(block.get_hitbox(), BlockHitbox::FullBlock)
            }) {
                return true;
            }
        }
        false
    }
}

/// What is to be seen at a step.
struct Seen {
    at: Vec3,
    weight: f32,
    /// Whether it is a player, which nothing is to hide, rather than where one goes.
    player: bool,
}

/// A place of the camera at a step.
#[derive(Clone, Copy)]
struct Place {
    at: Vec3,
    cost: f32,
    side: Vec3,
}

struct Step {
    aim: Vec3,
    places: Vec<Place>,
}

/// What a reel shows, for the camera.
struct Scene<'a> {
    reel: &'a Reel,
    blocks: Blocks<'a>,
    /// The other players: where each was told to be, by tick.
    others: HashMap<PlayerId, Vec<(f64, Vec3)>>,
    /// When each player died, in seconds of the reel.
    died: HashMap<PlayerId, f64>,
    /// The players the replay shows first: the first of them leads the camera.
    focus: Vec<PlayerId>,
    up: Vec3,
}

impl<'a> Scene<'a> {
    /// None when no player is on the reel.
    fn new(reel: &'a Reel, focus: &[PlayerId], map: &'a ChunkMap) -> Option<Self> {
        let mut others: HashMap<PlayerId, Vec<(f64, Vec3)>> = HashMap::new();
        let mut died = HashMap::new();
        let mut gravity = HashMap::new();
        for (&id, seen) in &reel.opening.players {
            if let Some((tick, motion)) = seen.motion.filter(|_| id != reel.own) {
                others.insert(id, vec![(tick as f64, motion.position)]);
                gravity.insert(id, motion.pose.gravity);
            }
        }
        let first = reel.window().0;
        for frame in &reel.frames[..reel.end] {
            for message in &frame.messages {
                match message {
                    ServerToClientMessage::PlayerSnapshot(snapshot) => {
                        for motion in &snapshot.others {
                            let told = others.entry(motion.id).or_default();
                            // an older state than the last is dropped, as the game does
                            if told.last().is_none_or(|last| last.0 < snapshot.tick as f64) {
                                told.push((snapshot.tick as f64, motion.position));
                            }
                            if frame.at <= first {
                                gravity.insert(motion.id, motion.pose.gravity);
                            }
                        }
                    }
                    ServerToClientMessage::PlayerSlain(slain) => {
                        died.entry(slain.id).or_insert(frame.at);
                    }
                    _ => {}
                }
            }
        }
        let own = reel.frames[reel.start].own;
        if let Some(own) = own {
            gravity.insert(reel.own, own.motion.pose.gravity);
        }
        let there = |id: &PlayerId| others.contains_key(id) || (*id == reel.own && own.is_some());
        let own_id = |id: &PlayerId| if *id == DOUBLE { reel.own } else { *id };
        let mut focus: Vec<PlayerId> = focus.iter().map(own_id).filter(there).collect();
        if focus.is_empty() {
            let any = own.map(|_| reel.own);
            focus.push(any.or_else(|| others.keys().min().copied())?);
        }
        let gravity = gravity.get(&focus[0]).copied().unwrap_or(Gravity::Down);
        Some(Self {
            reel,
            blocks: Blocks::new(reel, map),
            others,
            died,
            focus,
            up: gravity.to_world(Vec3::Y),
        })
    }

    /// Where the middle of the body of `id` is at `at` seconds of the reel, where it died from
    /// then on.
    fn place(&self, id: PlayerId, at: f64) -> Option<Vec3> {
        let (start, end) = self.reel.window();
        let at = at.clamp(start, end);
        let at = self.died.get(&id).map_or(at, |&died| at.min(died));
        let picture = self.reel.picture(at);
        if id == self.reel.own {
            return Some(picture.own?.position);
        }
        let told = self.others.get(&id)?;
        let tick = picture.drawn.unwrap_or(self.reel.from as f64);
        let after = told.partition_point(|state| state.0 <= tick);
        let from = told.get(after.saturating_sub(1))?;
        let to = told.get(after).unwrap_or(from);
        let t = (tick - from.0) / (to.0 - from.0).max(1e-9);
        Some(from.1.lerp(to.1, t.clamp(0.0, 1.0) as f32))
    }

    /// What is to be seen at `at`: the player shown first, those it meets, and where it goes.
    fn seen(&self, at: f64) -> Vec<Seen> {
        let Some(lead) = self.place(self.focus[0], at) else {
            return Vec::new();
        };
        let mut seen = vec![Seen {
            at: lead,
            weight: 1.0,
            player: true,
        }];
        let mut met: Vec<Seen> = (self.others.keys().copied())
            .chain([self.reel.own])
            .filter(|id| *id != self.focus[0])
            .filter_map(|id| {
                let place = self.place(id, at)?;
                let apart = place.distance(lead);
                // a player of the moment is of the action from farther
                let far = if self.focus.contains(&id) { 1.6 } else { 1.0 };
                let near = ((APART * far - apart) / (APART - MET)).clamp(0.0, 1.0);
                let since = self.died.get(&id).map_or(0.0, |died| (at - died).max(0.0));
                let mourned = (1.0 - since / MOURNED).max(0.0) as f32;
                let weight = 0.8 * near * mourned;
                (weight > 0.02).then_some(Seen {
                    at: place,
                    weight,
                    player: true,
                })
            })
            .collect();
        met.sort_by(|a, b| {
            b.weight
                .total_cmp(&a.weight)
                .then(a.at.x.total_cmp(&b.at.x))
        });
        met.truncate(MOST_OTHERS);
        seen.extend(met);
        if let Some(next) = self.place(self.focus[0], at + AHEAD) {
            let next = self.held_up(next, at);
            seen.push(Seen {
                at: next,
                weight: 0.6 * (next.distance(lead) / 4.0).min(1.0),
                player: false,
            });
        }
        seen
    }

    /// `place`, no lower than the camera follows the fall of the first player.
    fn held_up(&self, place: Vec3, at: f64) -> Vec3 {
        let before = self.place(self.focus[0], at - FALL_SECONDS);
        let lowest = before.map_or(f32::MIN, |before| before.dot(self.up) - FALL_FOLLOWED);
        place + self.up * (lowest - place.dot(self.up)).max(0.0)
    }

    /// The frame drawn at `at`, whose changes the map holds then.
    fn frame(&self, at: f64) -> usize {
        let frames = &self.reel.frames[..self.reel.end];
        (frames.partition_point(|frame| frame.at <= at + 1e-6)).saturating_sub(1)
    }

    /// The cost of a place of the camera at `at`, of what it is there alone.
    fn cost(&self, place: Vec3, seen: &[Seen], frame: usize, movers: Option<f64>) -> f32 {
        if self.blocks.touch(place, frame, movers) {
            return IN_A_WALL;
        }
        let mut cost = 0.0;
        for (index, one) in seen.iter().enumerate().filter(|(_, one)| one.player) {
            let points = [one.at, one.at + self.up * 0.6];
            let hidden = points.map(|point| self.blocks.hide(place, point, frame));
            let part = hidden.iter().filter(|hidden| **hidden).count() as f32 / 2.0;
            cost += HIDDEN * one.weight * part;
            let way = one.at - place;
            let behind = seen.iter().enumerate().any(|(other, body)| {
                let along = (body.at - place).dot(way) / way.length_squared();
                let off = place + way * along - body.at;
                let height = off.dot(self.up);
                body.player
                    && other != index
                    && (0.05..0.95).contains(&along)
                    && (off - self.up * height).length() < BODY.x
                    && height.abs() < BODY.y
            });
            if behind {
                cost += BEHIND_ANOTHER * one.weight;
            }
        }
        cost
    }

    fn step(&self, at: f64, angle: &Angle, lens: f32, avoided: Option<Vec3>) -> Step {
        let seen = self.seen(at);
        let weights: f32 = seen.iter().map(|one| one.weight).sum();
        let aim = (seen.iter().map(|one| one.at * one.weight)).sum::<Vec3>() / weights.max(1e-3);
        let aim = self.held_up(aim, at);
        let spread = (seen.iter())
            .map(|one| one.at.distance(aim) * (one.weight * 1.6).min(1.0))
            .fold(0.0, f32::max)
            .min(APART);
        let usual = (NEAREST + spread * PER_SPREAD) * angle.reach * LENS / lens;
        let run = match (
            self.place(self.focus[0], at - 0.15),
            self.place(self.focus[0], at + 0.15),
        ) {
            (Some(from), Some(to)) => (to - from).reject_from_normalized(self.up),
            _ => Vec3::ZERO,
        };
        let runs = (run.length() / 0.6).min(1.0);
        let run = run.normalize_or_zero();
        let frame = self.frame(at);
        let movers = self.reel.picture(at).movers;
        let level = self.up.any_orthonormal_vector();
        let mut places = Vec::with_capacity(AROUND * HEIGHTS.len() * REACHES.len());
        for around in 0..AROUND {
            let turn = Quat::from_axis_angle(self.up, TAU * around as f32 / AROUND as f32);
            for height in HEIGHTS {
                let (sin, cos) = height.to_radians().sin_cos();
                let side = turn * level * cos + self.up * sin;
                for (reach, far) in REACHES {
                    let place = aim + side * usual * reach;
                    let mut cost = far + ((height - angle.height) / 22.0).powi(2) * 0.5;
                    let along = (side.dot(run).abs() - 0.55).max(0.0) / 0.45;
                    cost += ALONG_THE_RUN * runs * along;
                    if let Some(avoided) = avoided {
                        let flat = avoided.reject_from_normalized(self.up).normalize_or_zero();
                        cost += SAME_SIDE * (side.dot(flat) + 0.1).max(0.0);
                    }
                    cost += self.cost(place, &seen, frame, movers);
                    places.push(Place {
                        at: place,
                        cost,
                        side,
                    });
                }
            }
        }
        Step { aim, places }
    }

    /// The way of the camera over the window, on another side than `avoided`, if any.
    fn way(&self, angle: &Angle, lens: f32, avoided: &[Vec3]) -> Way {
        let (start, end) = self.reel.window();
        let count = ((end - start) / STEP).ceil() as usize + 1;
        let steps: Vec<Step> = (0..count)
            .map(|i| {
                let at = (start + i as f64 * STEP).min(end);
                self.step(at, angle, lens, avoided.get(i).copied())
            })
            .collect();
        let taken = cheapest(&steps);
        let way: Vec<Vec3> = taken.iter().map(|place| place.at).collect();
        let aims: Vec<Vec3> = steps.iter().map(|step| step.aim).collect();
        let fine = ((end - start) / FINE_STEP).ceil() as usize + 1;
        let points = (0..fine)
            .map(|i| {
                let along = i as f64 * FINE_STEP;
                let mut place = smooth(&way, along, SMOOTH_WAY);
                let aim = smooth(&aims, along, SMOOTH_AIM);
                let at = (start + along).min(end);
                let (frame, movers) = (self.frame(at), self.reel.picture(at).movers);
                for _ in 0..24 {
                    if !self.blocks.touch(place, frame, movers) {
                        break;
                    }
                    place = place.lerp(aim, 0.05) + self.up * 0.06;
                }
                let under = place.distance(aim) * OVER_THE_PANEL * lens / LENS;
                (place, aim - self.up * under)
            })
            .collect();
        Way {
            start,
            points,
            up: self.up,
            sides: taken.iter().map(|place| place.side).collect(),
        }
    }
}

/// The places of the cheapest way through `steps`, one of each: the costs of the places, and those
/// of going from each to the next (Viterbi).
fn cheapest(steps: &[Step]) -> Vec<Place> {
    let mut costs: Vec<f32> = steps[0].places.iter().map(|place| place.cost).collect();
    let mut from: Vec<Vec<usize>> = Vec::with_capacity(steps.len());
    for pair in steps.windows(2) {
        let moved = (pair[1].aim - pair[0].aim) * FOLLOWED;
        let (next, before) = (pair[1].places.iter())
            .map(|to| {
                let start = to.at - moved;
                let (best, cost) = (pair[0].places.iter().zip(&costs).enumerate())
                    .map(|(i, (place, cost))| (i, cost + MOVE * place.at.distance_squared(start)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .expect("places at each step");
                (cost + to.cost, best)
            })
            .unzip();
        costs = next;
        from.push(before);
    }
    let mut at = (costs.iter().enumerate())
        .min_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(i, _)| i);
    let mut taken = vec![steps[steps.len() - 1].places[at]];
    for (step, from) in steps.iter().zip(&from).rev() {
        at = from[at];
        taken.push(step.places[at]);
    }
    taken.reverse();
    taken
}

/// The mean of `points`, each `STEP` after the one before, about `along` seconds, those nearer
/// counting more (a Gaussian of `width`): the first and the last go on before and after.
fn smooth(points: &[Vec3], along: f64, width: f64) -> Vec3 {
    let reach = (4.0 * width / STEP).ceil() as isize;
    let middle = (along / STEP).round() as isize;
    let (mut sum, mut weights) = (Vec3::ZERO, 0.0);
    for i in middle - reach..=middle + reach {
        let off = (i as f64 * STEP - along) / width;
        let weight = (-0.5 * off * off).exp() as f32;
        sum += points[i.clamp(0, points.len() as isize - 1) as usize] * weight;
        weights += weight;
    }
    sum / weights
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::tape::tests::own_at;
    use crate::replay::tape::{Change, Frame, MapChanges, Replica};
    use shared::messages::mob::PackedRotation;
    use shared::messages::{PlayerMotion, PlayerSnapshot};
    use shared::world::{BlockDirection, BlockId};

    /// The player that keeps the tape and the one it fights.
    const OWN: PlayerId = 1;
    const OTHER: PlayerId = 2;
    const FRAMES: usize = 360;

    fn stone() -> BlockData {
        BlockData::new(BlockId::Stone, BlockDirection::Front)
    }

    /// Where both are at a frame: they run at each other along a corridor, then turn about each
    /// other.
    fn fighters(frame: usize) -> (Vec3, Vec3) {
        let t = frame as f32 / 60.0;
        let apart = (14.0 - 5.0 * t).max(2.5);
        let turn = (t - 2.5).max(0.0) * 1.5;
        let off = Vec3::new(turn.cos(), 0.0, turn.sin()) * apart / 2.0;
        let middle = Vec3::new(20.5, 1.9, 8.5);
        (middle - off, middle + off)
    }

    /// A corridor of stone with a roof over a part of it, and a pillar in it, as the map is at
    /// the end of the round: a wall laid there at the frame 200, another one broken at the 260th.
    fn duel() -> (Reel, ChunkMap) {
        let mut map = ChunkMap::with_loaded_region(IVec3::ZERO, IVec3::new(39, 15, 16));
        for x in 0..40 {
            for z in 0..17 {
                map.set_block(IVec3::new(x, 0, z), stone());
                if z == 0 || z == 16 {
                    (1..8).for_each(|y| map.set_block(IVec3::new(x, y, z), stone()));
                }
                if (10..14).contains(&x) {
                    map.set_block(IVec3::new(x, 6, z), stone());
                }
            }
        }
        (1..6).for_each(|y| map.set_block(IVec3::new(17, y, 5), stone()));
        let wall = |z| (14..28).flat_map(move |x| (1..5).map(move |y| IVec3::new(x, y, z)));
        wall(12).for_each(|at| map.set_block(at, stone()));
        let changes = |z, before, after| MapChanges {
            blocks: wall(z).map(|at| Change { at, before, after }).collect(),
            ..Default::default()
        };
        let frames = (0..FRAMES)
            .map(|index| {
                let (own, other) = fighters(index);
                let mut seen = own_at(0.0);
                seen.position = own;
                let motion = PlayerMotion {
                    id: OTHER,
                    position: other,
                    orientation: PackedRotation::of(Quat::IDENTITY),
                    teleport_epoch: 0,
                    pose: Default::default(),
                };
                Frame {
                    at: index as f64 / 60.0,
                    tick: index as u64,
                    drawn: Some(index as f64),
                    messages: vec![ServerToClientMessage::PlayerSnapshot(PlayerSnapshot {
                        tick: index as u64,
                        own: None,
                        others: vec![motion],
                    })],
                    map: match index {
                        200 => changes(12, None, Some(stone())),
                        260 => changes(4, Some(stone()), None),
                        _ => MapChanges::default(),
                    },
                    own: Some(seen),
                    ..Default::default()
                }
            })
            .collect();
        let reel = Reel {
            own: OWN,
            from: 60,
            to: FRAMES as u64 - 1,
            opening: Replica::default(),
            frames,
            start: 60,
            end: FRAMES,
            closing: Replica::default(),
        };
        (reel, map)
    }

    /// The camera at each frame of the window, in each pass.
    fn filmed(reel: &Reel, map: &ChunkMap) -> Vec<Vec<(usize, Transform)>> {
        let mut ways = Ways::default();
        (0..ANGLES.len() as u32)
            .map(|pass| {
                let way = ways.of(pass, reel, &[OTHER, OWN], map, LENS).unwrap();
                let frames = reel.start..reel.end;
                (frames.map(|frame| (frame, way.pose(reel.frames[frame].at)))).collect()
            })
            .collect()
    }

    #[test]
    fn the_blocks_are_those_of_the_moment_whatever_the_map_holds() {
        let (reel, map) = duel();
        let blocks = Blocks::new(&reel, &map);
        let (laid, broken) = (IVec3::new(20, 2, 12), IVec3::new(20, 2, 4));
        let there = |cell, frame| blocks.get(cell, frame).is_some();
        assert!(!there(laid, 199) && there(laid, 200));
        assert!(there(broken, 259) && !there(broken, 260));
    }

    #[test]
    fn the_camera_is_never_in_a_block() {
        let (reel, map) = duel();
        let blocks = Blocks::new(&reel, &map);
        for (pass, way) in filmed(&reel, &map).iter().enumerate() {
            for (frame, camera) in way {
                let at = camera.translation;
                let cell = blocks.get(at.floor().as_ivec3(), *frame);
                assert!(cell.is_none(), "pass {pass}, frame {frame}: {at}");
            }
        }
    }

    #[test]
    fn both_fighters_are_seen_nearly_all_along() {
        let (reel, map) = duel();
        let blocks = Blocks::new(&reel, &map);
        for (pass, way) in filmed(&reel, &map).iter().enumerate() {
            let seen = (way.iter())
                .filter(|(frame, camera)| {
                    let (own, other) = fighters(*frame);
                    [own, other].into_iter().all(|player| {
                        let way = player - camera.translation;
                        let ahead = way.dot(*camera.forward());
                        let aside = [camera.right(), camera.up()].map(|side| way.dot(*side).abs());
                        // as a screen of 16 by 9 shows
                        ahead > 0.0
                            && aside[0] < ahead * LENS * 16.0 / 9.0
                            && aside[1] < ahead * LENS
                            && !blocks.hide(camera.translation, player, *frame)
                    })
                })
                .count();
            let part = seen as f32 / way.len() as f32;
            assert!(part > 0.9, "pass {pass}: both seen {part} of the time");
        }
    }

    #[test]
    fn the_camera_never_jumps() {
        let (reel, map) = duel();
        for (pass, way) in filmed(&reel, &map).iter().enumerate() {
            for pair in way.windows(2) {
                let ((frame, from), (_, to)) = (pair[0], pair[1]);
                let moved = from.translation.distance(to.translation) * 60.0;
                let turned = from.rotation.angle_between(to.rotation) * 60.0;
                assert!(
                    moved < 30.0,
                    "pass {pass}, {frame}: {moved} blocks a second"
                );
                assert!(
                    turned < 3.0,
                    "pass {pass}, {frame}: {turned} radians a second"
                );
            }
        }
    }

    #[test]
    fn the_last_pass_is_from_the_other_side() {
        let (reel, map) = duel();
        let filmed = filmed(&reel, &map);
        let opposite = (filmed[0].iter().zip(&filmed[2]))
            .filter(|((_, first), (_, last))| first.forward().xz().dot(last.forward().xz()) < 0.0)
            .count();
        assert!(opposite > filmed[0].len() / 2, "{opposite} frames");
    }

    #[test]
    fn a_replay_of_no_player_has_no_way() {
        let (mut reel, map) = duel();
        for frame in &mut reel.frames {
            frame.own = None;
            frame.messages.clear();
        }
        assert!(Ways::default().of(0, &reel, &[], &map, LENS).is_none());
    }
}
