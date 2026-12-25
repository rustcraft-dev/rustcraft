//! The schools of fish of the seas (`docs/rfcs/living-sea.md`, socket S5).
//!
//! A school is one mob of a fish kind, on the server and on the wire, that carries a `School`
//! (`ServerMob::school`): how many fish it has, the seed of their looks and of where they start,
//! and the middle of the water it wanders in. The server moves its position, the middle of the
//! school, as one point (`server::mob::school`), with no work for each fish; each client
//! animates the fish around that point (`Shoal`): boids kept apart from and aligned with their
//! neighbours, drawn to the middle, wheeling slowly around it, scattering from a swimmer and
//! gathering again, never leaving the water (`WaterCells`). Only the middle is shared: two
//! clients may see the fish a little differently, which nobody can tell.

use std::f32::consts::TAU;
use std::ops::RangeInclusive;

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};

use super::splitmix64;

/// What a fish mob that stands for a whole school carries: saved and sent with it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct School {
    /// How many fish it has, within `SIZES`.
    pub size: u16,
    /// The seed of the looks of its fish and of where they start.
    pub seed: u64,
    /// The middle of the water it wanders in, within `HOME_RANGE`.
    pub home: Vec3,
}

impl School {
    /// How many fish a school has, at the least and at the most.
    pub const SIZES: RangeInclusive<u16> = 50..=300;
    /// How far from its home the middle of a school wanders, in blocks.
    pub const HOME_RANGE: f32 = 20.0;
    /// How much flatter than wide the ball of a school is.
    pub const FLAT: f32 = 0.55;

    /// The radius of the ball of its fish across, in blocks: wider for more fish.
    pub fn radius(&self) -> f32 {
        0.45 * f32::from(self.size).cbrt() + 0.8
    }

    /// Half the height of the ball of its fish, in blocks.
    pub fn half_height(&self) -> f32 {
        self.radius() * Self::FLAT
    }
}

/// The cells of water around a point, `HALF` blocks each way, that the fish of a school swim
/// in: the fish never move into a cell that is not water, nor out of the box.
#[derive(Clone, Debug)]
pub struct WaterCells {
    min: IVec3,
    bits: Vec<u64>,
}

impl WaterCells {
    /// How far the box reaches from its middle along each axis, in blocks.
    pub const HALF: i32 = 8;
    const SIDE: i32 = 2 * Self::HALF + 1;

    /// The cells around the cell `middle` that `is_water` says hold water.
    pub fn around(middle: IVec3, mut is_water: impl FnMut(IVec3) -> bool) -> Self {
        let min = middle - IVec3::splat(Self::HALF);
        let side = Self::SIDE;
        let mut bits = vec![0u64; ((side * side * side) as usize).div_ceil(64)];
        for x in 0..side {
            for y in 0..side {
                for z in 0..side {
                    if is_water(min + IVec3::new(x, y, z)) {
                        let index = ((x * side + y) * side + z) as usize;
                        bits[index / 64] |= 1 << (index % 64);
                    }
                }
            }
        }
        Self { min, bits }
    }

    /// The middle of the box.
    pub fn middle(&self) -> IVec3 {
        self.min + IVec3::splat(Self::HALF)
    }

    /// Whether `at` is in a cell of water of the box.
    #[inline]
    pub fn holds(&self, at: Vec3) -> bool {
        let cell = at.floor().as_ivec3() - self.min;
        let side = Self::SIDE;
        if cell.cmplt(IVec3::ZERO).any() || cell.cmpge(IVec3::splat(side)).any() {
            return false;
        }
        let index = ((cell.x * side + cell.y) * side + cell.z) as usize;
        self.bits[index / 64] >> (index % 64) & 1 == 1
    }
}

/// How fast a fish swims, in blocks a second: at the least, at the most when calm, and at the
/// most when it darts away from a swimmer.
pub const SLOWEST: f32 = 1.0;
pub const FASTEST: f32 = 2.4;
pub const DART: f32 = 6.0;

/// How far a fish sees its neighbours, and how near it lets them come, in blocks.
pub const SIGHT: f32 = 1.0;
pub const ROOM: f32 = 0.45;
/// How many neighbours a fish heeds at the most: in a dense ball, those of the cells nearest it.
const MOST_NEIGHBOURS: usize = 6;

/// How strongly a fish keeps its room, swims as its neighbours do, comes back inside the ball
/// (past `INNER` of its radius), wheels around the middle and levels its swim.
const SEPARATION: f32 = 4.0;
const ALIGNMENT: f32 = 2.0;
const COHESION: f32 = 9.0;
const INNER: f32 = 0.6;
const WHEEL: f32 = 1.0;
const LEVEL: f32 = 2.0;

/// How fast the fish wheel around the middle, in blocks a second, and how long the school takes
/// to wheel one way and then the other, in seconds.
const WHEEL_SPEED: f32 = 1.8;
const WHEEL_PERIOD: f32 = 50.0;

/// How near a swimmer scares a fish, in blocks, how hard it darts away, and how fast its fright
/// fades, a share a second: it gathers again with the others as it calms.
pub const SCARE: f32 = 4.0;
const SCATTER: f32 = 30.0;
const CALMING: f32 = 0.5;

/// How far a fish leans into its turns, in radians for a radian a second of turn, at the most,
/// and how fast it eases to it.
const BANKING: f32 = 0.35;
const MOST_BANK: f32 = 1.1;
const BANK_EASE: f32 = 6.0;

/// The step of the swim, in seconds: the fish swim 30 times a second whatever the frame rate,
/// and are drawn on along their velocity between two steps (`Shoal::drawn_at`). The most
/// steps in one call: a long frame is not swum whole.
pub const STEP: f32 = 1.0 / 30.0;
const MOST_STEPS: usize = 3;

/// The cells the neighbours of the fish are sorted in, `CELL` blocks wide (`SIGHT`), `GRID`
/// along each axis around the middle; a fish beyond is in the cell at the edge.
const CELL: f32 = SIGHT;
const GRID: i32 = 12;

/// A fish of a school: where it is, its velocity, how far it leans into its turn (radians, to
/// its right for a turn to the left), and how scared it is, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fish {
    pub at: Vec3,
    pub velocity: Vec3,
    pub bank: f32,
    pub fright: f32,
}

/// The fish of a school as a client animates them, around the middle the server moves. Only the
/// first `active` swim and are drawn: fewer for a school seen from far.
#[derive(Clone, Debug)]
pub struct Shoal {
    pub fish: Vec<Fish>,
    active: usize,
    radius: f32,
    half_height: f32,
    /// The seconds swum, which turn the wheeling.
    time: f32,
    /// The seconds since the last step, less than a `STEP`.
    pending: f32,
    /// When the wheeling turns, in radians.
    phase: f32,
    seed: u64,
    /// The fish as they were at the start of the step.
    before: Vec<Fish>,
    /// The cell of each fish, then the fish sorted by cell, and where the cells end in it.
    cells: Vec<u16>,
    order: Vec<u16>,
    ends: Vec<u16>,
}

/// A number in `[0, 1)` from the state `rng`, which it moves on.
pub fn unit(rng: &mut u64) -> f32 {
    *rng = splitmix64(*rng);
    (*rng >> 40) as f32 / (1u64 << 24) as f32
}

/// A number in `[-1, 1)` from `rng`.
pub fn signed(rng: &mut u64) -> f32 {
    2.0 * unit(rng) - 1.0
}

/// The cell of the grid of a fish at `local` from the middle, and the neighbouring cell along
/// each axis on the side of the cell the fish is nearest to (-1 or 1).
#[inline]
fn grid_cell(local: Vec3) -> (IVec3, IVec3) {
    let q = local / CELL + Vec3::splat(GRID as f32 / 2.0);
    let cell = q
        .floor()
        .as_ivec3()
        .clamp(IVec3::ZERO, IVec3::splat(GRID - 1));
    let frac = q - q.floor();
    let side = IVec3::new(
        if frac.x < 0.5 { -1 } else { 1 },
        if frac.y < 0.5 { -1 } else { 1 },
        if frac.z < 0.5 { -1 } else { 1 },
    );
    (cell, side)
}

#[inline]
fn cell_index(cell: IVec3) -> usize {
    ((cell.x * GRID + cell.y) * GRID + cell.z) as usize
}

impl Shoal {
    /// The fish of `school` around `middle`, all from its seed, in the cells of water of `water`.
    pub fn new(school: &School, middle: Vec3, water: &WaterCells) -> Self {
        let mut rng = splitmix64(school.seed);
        let radius = school.radius();
        let half_height = school.half_height();
        let fish = (0..school.size)
            .map(|_| {
                let at = (0..8)
                    .map(|_| {
                        let offset =
                            Vec3::new(signed(&mut rng), signed(&mut rng), signed(&mut rng));
                        middle + offset * Vec3::new(radius, half_height, radius) * 0.8
                    })
                    .find(|at| water.holds(*at))
                    .unwrap_or(middle);
                let heading = unit(&mut rng) * TAU;
                Fish {
                    at,
                    velocity: Vec3::new(heading.cos(), 0.0, heading.sin()) * SLOWEST,
                    bank: 0.0,
                    fright: 0.0,
                }
            })
            .collect::<Vec<_>>();
        let phase = unit(&mut rng) * TAU;
        Self {
            active: fish.len(),
            fish,
            radius,
            half_height,
            time: 0.0,
            pending: 0.0,
            phase,
            seed: school.seed,
            before: Vec::new(),
            cells: Vec::new(),
            order: Vec::new(),
            ends: vec![0; (GRID * GRID * GRID) as usize],
        }
    }

    /// The fish that swim and are drawn.
    pub fn active(&self) -> &[Fish] {
        &self.fish[..self.active]
    }

    /// Lets the first `count` fish swim, at least one: those woken again start beside those
    /// that swam, as they do, so that the school does not jump.
    pub fn set_active(&mut self, count: usize) {
        let count = count.clamp(1, self.fish.len());
        for i in self.active..count {
            let mut rng = splitmix64(self.seed ^ (i as u64).wrapping_mul(0x9E37_79B9));
            let beside = self.fish[i % self.active];
            let offset = Vec3::new(signed(&mut rng), signed(&mut rng), signed(&mut rng)) * 0.3;
            self.fish[i] = Fish {
                at: beside.at + offset,
                ..beside
            };
        }
        self.active = count;
    }

    /// Swims the fish for `secs` seconds around `middle`, in steps of `STEP`, `MOST_STEPS` at
    /// the most, fleeing the swimmers at `threats`. A fish never moves into a cell that `water`
    /// does not hold; one that is in none (the water changed) swims back to the middle.
    pub fn step(&mut self, secs: f32, middle: Vec3, threats: &[Vec3], water: &WaterCells) {
        self.pending += secs.max(0.0);
        let mut steps = 0;
        while self.pending >= STEP && steps < MOST_STEPS {
            self.step_once(STEP, middle, threats, water);
            self.time += STEP;
            self.pending -= STEP;
            steps += 1;
        }
        self.pending = self.pending.min(STEP * 0.999);
    }

    /// Where `fish` is drawn: on from where it was at the last step, along its velocity.
    #[inline]
    pub fn drawn_at(&self, fish: &Fish) -> Vec3 {
        fish.at + fish.velocity * self.pending
    }

    /// The seconds swum.
    pub fn time(&self) -> f32 {
        self.time + self.pending
    }

    /// Sorts the fish that swim by their cell of the grid around `middle`: the cell `c` holds
    /// `order[ends[c - 1]..ends[c]]`.
    fn sort(&mut self, middle: Vec3) {
        let n = self.active;
        self.cells.clear();
        self.ends.fill(0);
        for fish in &self.before {
            let cell = cell_index(grid_cell(fish.at - middle).0);
            self.cells.push(cell as u16);
            self.ends[cell] += 1;
        }
        // where each cell starts, then filled up to where it ends
        let mut start = 0;
        for end in &mut self.ends {
            let count = *end;
            *end = start;
            start += count;
        }
        self.order.clear();
        self.order.resize(n, 0);
        for (i, &cell) in self.cells.iter().enumerate() {
            let at = &mut self.ends[usize::from(cell)];
            self.order[usize::from(*at)] = i as u16;
            *at += 1;
        }
    }

    fn step_once(&mut self, dt: f32, middle: Vec3, threats: &[Vec3], water: &WaterCells) {
        let n = self.active;
        self.before.clear();
        self.before.extend_from_slice(&self.fish[..n]);
        self.sort(middle);
        let wheel = (self.time * TAU / WHEEL_PERIOD + self.phase).sin();
        let ball = Vec3::new(1.0 / self.radius, 1.0 / self.half_height, 1.0 / self.radius);
        for i in 0..n {
            let me = self.before[i];
            let local = me.at - middle;
            // the neighbours, in the cell of the fish and those it is nearest to
            let (cell, side) = grid_cell(local);
            let (mut apart, mut heading, mut seen) = (Vec3::ZERO, Vec3::ZERO, 0usize);
            'cells: for dx in [0, side.x] {
                for dy in [0, side.y] {
                    for dz in [0, side.z] {
                        let near = cell + IVec3::new(dx, dy, dz);
                        if near.cmplt(IVec3::ZERO).any() || near.cmpge(IVec3::splat(GRID)).any() {
                            continue;
                        }
                        let c = cell_index(near);
                        let start = if c == 0 { 0 } else { self.ends[c - 1] };
                        for &j in &self.order[usize::from(start)..usize::from(self.ends[c])] {
                            let j = usize::from(j);
                            if j == i {
                                continue;
                            }
                            let other = &self.before[j];
                            let offset = me.at - other.at;
                            let d2 = offset.length_squared();
                            if d2 > SIGHT * SIGHT {
                                continue;
                            }
                            heading += other.velocity;
                            if d2 < ROOM * ROOM {
                                apart += offset / d2.max(0.01);
                            }
                            seen += 1;
                            if seen >= MOST_NEIGHBOURS {
                                break 'cells;
                            }
                        }
                    }
                }
            }
            let calm = 1.0 - me.fright;
            let mut push = apart * SEPARATION;
            if seen > 0 {
                push += (heading / seen as f32 - me.velocity) * ALIGNMENT;
            }
            // back inside the ball, a flattened one
            let out = (local * ball).length();
            if out > INNER {
                push -= local.normalize_or_zero() * (COHESION * (out - INNER) * calm);
            }
            // wheeling around the middle, one way, then slowly the other
            let around = Vec3::new(-local.z, 0.0, local.x).normalize_or_zero() * WHEEL_SPEED;
            push += (around * wheel - me.velocity.with_y(0.0)) * (WHEEL * wheel.abs() * calm);
            push.y -= me.velocity.y * LEVEL;
            // darting from the swimmers near
            let mut fright = (me.fright - dt * CALMING).max(0.0);
            for &threat in threats {
                let away = me.at - threat;
                let distance = away.length();
                if distance < SCARE {
                    let near = 1.0 - distance / SCARE;
                    push += away / distance.max(0.1) * (SCATTER * near);
                    fright = fright.max(near);
                }
            }
            let mut velocity = me.velocity + push * dt;
            let speed = velocity
                .length()
                .clamp(SLOWEST, FASTEST + (DART - FASTEST) * fright);
            velocity = velocity.normalize_or(Vec3::X) * speed;
            let mut at = me.at + velocity * dt;
            if !water.holds(at) {
                if !water.holds(me.at) {
                    // out of the water it knows: back to the middle, through anything
                    velocity = (middle - me.at).normalize_or(Vec3::Y) * FASTEST;
                    at = me.at + velocity * dt;
                } else {
                    let flat = velocity.with_y(0.0).normalize_or_zero() * speed;
                    if flat != Vec3::ZERO && water.holds(me.at + flat * dt) {
                        velocity = flat;
                        at = me.at + flat * dt;
                    } else {
                        // turned back, where it came from
                        velocity = -velocity;
                        at = me.at;
                    }
                }
            }
            // leaning into the turn
            let (was, is) = (me.velocity.with_y(0.0), velocity.with_y(0.0));
            let turn = was.cross(is).y / (was.length() * is.length()).max(1e-3) / dt;
            let lean = (turn * BANKING).clamp(-MOST_BANK, MOST_BANK);
            let bank = me.bank + (lean - me.bank) * (dt * BANK_EASE).min(1.0);
            self.fish[i] = Fish {
                at,
                velocity,
                bank,
                fright,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHOOL: School = School {
        size: 200,
        seed: 7,
        home: Vec3::ZERO,
    };

    /// Water from y 0 to 11 (a floor under it, air over it), a pillar of rock through it.
    fn sea(at: IVec3) -> bool {
        (0..12).contains(&at.y) && !(at.x == 3 && at.z == 2)
    }

    fn water(middle: Vec3) -> WaterCells {
        WaterCells::around(middle.floor().as_ivec3(), sea)
    }

    /// Runs `seconds` of frames of 60 Hz of `shoal` around `middle`, the swimmers at `threats`,
    /// checking `each` after each frame.
    fn swim(
        shoal: &mut Shoal,
        seconds: f32,
        middle: impl Fn(f32) -> Vec3,
        threats: &[Vec3],
        mut each: impl FnMut(&Shoal),
    ) {
        let frames = (seconds * 60.0) as usize;
        let mut cells = water(middle(0.0));
        for frame in 0..frames {
            let at = middle(frame as f32 / 60.0);
            if (at.floor().as_ivec3() - cells.middle()).abs().max_element() > 3 {
                cells = water(at);
            }
            shoal.step(1.0 / 60.0, at, threats, &cells);
            each(shoal);
        }
    }

    fn mean_distance(fish: &[Fish], from: Vec3) -> f32 {
        fish.iter().map(|f| f.at.distance(from)).sum::<f32>() / fish.len() as f32
    }

    #[test]
    fn a_fish_never_leaves_the_water() {
        // the middle wanders from the floor to the surface and around the pillar
        let middle = |t: f32| {
            Vec3::new(
                3.5 + 4.0 * (t * 0.3).cos(),
                6.0 + 5.0 * (t * 0.2).sin(),
                2.5,
            )
        };
        for seed in 0..4 {
            let school = School { seed, ..SCHOOL };
            let mut shoal = Shoal::new(&school, middle(0.0), &water(middle(0.0)));
            for fish in shoal.active() {
                assert!(
                    sea(fish.at.floor().as_ivec3()),
                    "seed {seed}: starts at {fish:?}"
                );
            }
            swim(&mut shoal, 30.0, middle, &[], |shoal| {
                for fish in shoal.active() {
                    assert!(sea(fish.at.floor().as_ivec3()), "seed {seed}: {fish:?}");
                }
            });
        }
    }

    #[test]
    fn the_fish_keep_apart_and_stay_near_the_middle() {
        let middle = Vec3::new(0.5, 6.0, 0.5);
        let mut shoal = Shoal::new(&SCHOOL, middle, &water(middle));
        swim(&mut shoal, 20.0, |_| middle, &[], |_| {});
        let fish = shoal.active();
        let near = fish
            .iter()
            .filter(|f| f.at.distance(middle) < SCHOOL.radius() * 1.5)
            .count();
        assert!(near * 10 >= fish.len() * 9, "{near} of {} near", fish.len());
        // each fish's nearest neighbour is more often beyond half its room than within
        let crowded = fish
            .iter()
            .enumerate()
            .filter(|(i, f)| {
                fish.iter()
                    .enumerate()
                    .any(|(j, g)| j != *i && f.at.distance(g.at) < ROOM / 2.0)
            })
            .count();
        assert!(
            crowded * 2 < fish.len(),
            "{crowded} of {} crowded",
            fish.len()
        );
    }

    #[test]
    fn a_swimmer_scatters_the_fish_and_they_gather_again() {
        let middle = Vec3::new(0.5, 6.0, 0.5);
        let mut shoal = Shoal::new(&SCHOOL, middle, &water(middle));
        swim(&mut shoal, 10.0, |_| middle, &[], |_| {});
        let gathered = mean_distance(shoal.active(), middle);
        // a swimmer in the middle of the school
        swim(&mut shoal, 1.5, |_| middle, &[middle], |_| {});
        let scattered = mean_distance(shoal.active(), middle);
        assert!(scattered > gathered * 1.3, "{gathered} then {scattered}");
        assert!(shoal.active().iter().any(|f| f.fright > 0.0));
        // gone: they gather again
        swim(&mut shoal, 15.0, |_| middle, &[], |_| {});
        let again = mean_distance(shoal.active(), middle);
        assert!(again < scattered, "{scattered} then {again}");
        assert!(again < gathered * 1.3, "{gathered}, again {again}");
    }

    #[test]
    fn a_school_swims_the_same_from_the_same_seed() {
        let middle = Vec3::new(0.5, 6.0, 0.5);
        let run = |seed| {
            let school = School { seed, ..SCHOOL };
            let mut shoal = Shoal::new(&school, middle, &water(middle));
            swim(&mut shoal, 3.0, |t| middle + Vec3::X * t, &[], |_| {});
            shoal.fish
        };
        assert_eq!(run(3), run(3));
        assert_ne!(run(3), run(4));
    }

    #[test]
    fn fish_woken_again_start_beside_those_that_swam() {
        let middle = Vec3::new(0.5, 6.0, 0.5);
        let mut shoal = Shoal::new(&SCHOOL, middle, &water(middle));
        let awake = usize::from(SCHOOL.size) / 2;
        shoal.set_active(awake);
        swim(&mut shoal, 5.0, |t| middle + Vec3::X * t, &[], |_| {});
        assert_eq!(shoal.active().len(), awake);
        let swum = middle + Vec3::X * 5.0;
        shoal.set_active(usize::MAX);
        assert_eq!(shoal.active().len(), usize::from(SCHOOL.size));
        let far = shoal
            .active()
            .iter()
            .filter(|f| f.at.distance(swum) > SCHOOL.radius() * 2.0)
            .count();
        assert_eq!(far, 0, "woken far from the school");
    }

    /// What swimming 1000 fish, five schools of 200, takes a frame: `cargo test -p shared --lib
    /// bench_a_thousand_fish -- --ignored --nocapture` (`shared` is built optimised for its
    /// tests too). The budget of the schools is 0.2 ms a frame for 1000 fish, drawing included
    /// (the client's `mob::school` bench).
    #[test]
    #[ignore = "bench: prints the time a frame takes"]
    fn bench_a_thousand_fish() {
        let middle = Vec3::new(0.5, 6.0, 0.5);
        let cells = water(middle);
        let mut shoals: Vec<Shoal> = (0..5)
            .map(|seed| Shoal::new(&School { seed, ..SCHOOL }, middle, &cells))
            .collect();
        let frames = 2000;
        let start = std::time::Instant::now();
        for frame in 0..frames {
            let threat = [middle + Vec3::X * (frame as f32 * 0.01).sin() * 6.0];
            for shoal in &mut shoals {
                shoal.step(1.0 / 60.0, middle, &threat, &cells);
            }
        }
        let per_frame = start.elapsed().as_secs_f64() * 1000.0 / f64::from(frames);
        eprintln!("1000 fish: {per_frame:.4} ms a frame");
    }
}
