//! The solar system over the world (`docs/rfcs/solar-system.md`): the Earth as a ball, the moon
//! and the planets on their orbits around it, and the frames one moves in.
//!
//! The blocks of a chunk map do not move, so a planet's blocks lie at a fixed place of the map,
//! its home, and what moves is the frame of that home. A point of the map lies in one `Frame`,
//! told by its coordinates alone:
//!
//! - `Frame::Earth`: the world, flat, up to its `ceiling`;
//! - `Frame::Planet`: around the home of a planet, as far as its domain;
//! - `Frame::Space`: the open space, a ball of the map high over the homes, where the Earth
//!   stands still at `centre`, and the planets pass by on their orbits, with no block there;
//! - `Frame::Sun`: in a system with a `Sun`, the space around it, higher yet, where the sun stands
//!   still, and the Earth, with its open space about it, and the other planets go around it.
//!
//! Going from a frame to another (`Solar::crossing`) is a jump of the map from a point to the
//! one that is the same place of space at that time, keeping the motion seen from there: with
//! the sky drawn from `Solar::view`, nothing is seen of it. Only the Earth's frame is turned:
//! its flat land is wrapped around the ball (`Solar::view`), so one who comes back over another
//! side of the Earth comes down on other land, its down the ball's middle.
//!
//! The ground of a round world (`globe`) is in six sheets in place of a ball: the round Earth's
//! (`Solar::land`) and the moon's (`Planet::sheets`). Their places of the ball are those of the
//! sheets, one for all, the axes of the map lying on the ball as the sheets do, and the height
//! goes up as `Sheets::swell`, so that what is seen of them is the same on both sides of a
//! crossing.
//!
//! Without a sun the Earth does not turn, and the sun is a way of the sky (`sky_axis`) that goes
//! around it in a day. With one, the Earth turns about itself so that the same sun goes over its
//! ground at the same hours (`Solar::earth_turn`), and the other planets turn too. The places of
//! space are told in the axes of the open space of the Earth, which do not turn, from any frame
//! (`Solar::place`, `View::at`).
//!
//! Time is the world's clock, in ticks and parts of a tick: the moon keeps the pace of the sun.

use std::f32::consts::{PI, TAU};

use bevy::math::{IVec2, IVec3, Mat3, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::gravity::{Gravity, Pull};
use crate::world::globe::{Sheets, WIDEST};
use crate::world::{BlockId, Body, SEA_LEVEL};
use crate::{CHUNK_SIZE, TICKS_PER_SECOND, WORLD_TICK_RATIO};

pub mod route;
pub mod station;

pub use station::{Motion, OrbitKind, Station};

/// How far past the field of a planet its domain goes: one comes into its frame that far from
/// its ground, where none of its chunks shows yet.
const DOMAIN_MARGIN: f32 = 120.0;
/// How much farther than where one comes into a frame one must go to leave it, so that nobody
/// goes to and fro at its edge.
const HYSTERESIS: f32 = 16.0;
/// How far past its domain the map around a home is still its frame: a crossing too late by a
/// tick or a few is still the crossing of that planet.
const SLACK: f32 = 64.0;
/// The side of a square of the land whose travellers share a same Earth (`Solar::anchor_of`).
pub const ANCHOR: i32 = 2048;
/// How far the ground of a planet may rise over its body (rims, dunes, spires).
pub const RELIEF: f32 = 32.0;
/// The fastest a vehicle goes in the open space, in blocks per second; among the asteroids and
/// in the air, `MAX_VEHICLE_SPEED`.
pub const SPACE_SPEED: f32 = 120.0;
/// The fastest a vehicle goes around the sun, far from any planet.
pub const CRUISE_SPEED: f32 = 360.0;
/// How hard one is slowed down, in blocks per second squared, toward a planet at the cruise
/// speed: less than `EASING`, so that it is never too late.
const CRUISE_EASING: f32 = 30.0;
/// How hard one who goes too fast for where it is is braked, in blocks per second squared
/// (`Solar::eased`).
const EASING: f32 = 60.0;
/// How far over the Earth's frame the open space slows one down for it.
const EARTH_APPROACH: f32 = 240.0;
/// The push back inward past the edge of the open space (`Solar::push_back`): what it gains per
/// block, its most, in blocks per second squared, and the speed inward from which it stops.
pub const EDGE_PUSH: f32 = 0.2;
const EDGE_MOST: f32 = 80.0;
const EDGE_SPEED: f32 = 20.0;
/// How far over the floor of the open space its edge starts: a traveller at `SPACE_SPEED` is
/// stopped before the heights of the planets' homes, which are another place.
const FLOOR_MARGIN: f32 = 400.0;
/// How far over the ground of the Earth its turn is still shared by who measures itself against
/// it, going to none (`Solar::beside`).
const TURNS_ALONG: f32 = 900.0;
/// How many times farther from its middle than its ground the sun starts to heat, and starts to
/// burn.
const HOT_FROM: f32 = 3.0;
const BURNS_FROM: f32 = 2.0;
/// The most the sun pulls, as a share of the weight on the Earth.
const SUN_WEIGHT: f32 = 0.2;
/// The most light there is near the sun, against that on the Earth.
const MOST_LIGHT: f32 = 4.0;
/// How far from the place a traveller was last seen at `crossing_between` takes it to have
/// crossed.
pub(crate) const CROSSED_NEAR: f32 = 200.0;

/// The time of the planets at a real-time tick: that of the server's world, and parts of a tick
/// of it. Kept by the map (`ChunkMap::planet_clock`) and sent when it changes, so that the
/// client finds the planets where the server does, at the tick it simulates or draws.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanetClock {
    /// The day stands still at this tick of the world.
    Still(u64),
    /// The day goes: the time is `(tick + shift) / WORLD_TICK_RATIO`.
    Running { shift: i64 },
}

impl Default for PlanetClock {
    fn default() -> Self {
        Self::Running { shift: 0 }
    }
}

impl PlanetClock {
    /// The clock of a world whose world tick `world` runs at the real-time tick `tick`.
    pub fn running(world: u64, tick: u64) -> Self {
        Self::Running {
            shift: world as i64 * WORLD_TICK_RATIO as i64 - tick as i64,
        }
    }

    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running { .. })
    }

    /// The time at the real-time tick `tick`, or at a part of one.
    pub fn at(&self, tick: f64) -> f64 {
        match *self {
            Self::Still(world) => world as f64,
            Self::Running { shift } => (tick + shift as f64) / WORLD_TICK_RATIO as f64,
        }
    }
}

/// A circle around the Earth: its `radius` in blocks, the `axis` it turns around (a unit, the
/// right-hand way), the ticks of a turn, and the share of a turn it has made at tick 0.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    pub radius: f32,
    pub axis: Vec3,
    pub period: i64,
    pub phase: f32,
}

impl Orbit {
    /// Where on it one is at `time`, from the middle of the Earth.
    pub fn at(&self, time: f64) -> Vec3 {
        self.turned(time) * (Vec3::Z * self.radius)
    }

    /// How fast one goes on it at `time`, in blocks per second of a running clock.
    pub fn velocity(&self, time: f64) -> Vec3 {
        let rate = TAU * TICKS_PER_SECOND as f32 / self.period as f32;
        self.axis.cross(self.at(time)) * rate
    }

    /// How far it goes under what it is around, on a circle across its axis.
    fn lowest(&self) -> f32 {
        self.radius * (1.0 - self.axis.y * self.axis.y).max(0.0).sqrt()
    }

    fn turned(&self, time: f64) -> Quat {
        let turns = (time / self.period as f64).rem_euclid(1.0) as f32 + self.phase;
        Quat::from_rotation_arc(Vec3::X, self.axis) * Quat::from_rotation_x(turns * TAU)
    }
}

/// What a planet goes around.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Around {
    #[default]
    Earth,
    Sun,
}

/// The sun as a body: a ball of fire at the middle of a space of its own (`Frame::Sun`), that the
/// Earth goes around.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub radius: f32,
    /// Its middle, in the map.
    pub centre: Vec3,
    /// How far from it its space goes, over which height of the map; as high over it as under.
    pub edge: f32,
    pub floor: i32,
    /// The orbit of the Earth around it.
    pub earth: Orbit,
    /// How far from the middle of the Earth its own open space (`Frame::Space`) goes.
    pub bubble: f32,
}

impl Sun {
    /// How much it heats at `distance` from its middle: none from afar, 1 where it starts to burn,
    /// more the nearer.
    pub fn heat(&self, distance: f32) -> f32 {
        let (from, burns) = (HOT_FROM * self.radius, BURNS_FROM * self.radius);
        ((from - distance) / (from - burns)).max(0.0)
    }

    /// How far over and under its middle one goes before being pushed back.
    fn depth(&self) -> f32 {
        self.centre.y - self.floor as f32 - FLOOR_MARGIN
    }

    /// How far from its middle its heat starts.
    pub fn hot_from(&self) -> f32 {
        HOT_FROM * self.radius
    }

    /// How far from its middle it burns.
    pub fn burns_from(&self) -> f32 {
        BURNS_FROM * self.radius
    }
}

/// How the surface of a planet is painted from afar.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Terrain {
    /// Bowls with raised rims (the moon).
    Craters,
    /// Long dunes and canyons.
    Dunes,
    /// Cracked plates.
    Cracks,
}

/// A planet, or the moon: its body where its blocks are, and its orbit.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Planet {
    /// Its name: `planet.<id>` in the languages.
    pub id: String,
    /// Its ball and its gravity, at its home.
    pub body: Body,
    pub orbit: Orbit,
    /// What its orbit is around.
    #[serde(default)]
    pub around: Around,
    /// The ticks it takes to turn about itself among the stars, the way it goes on its orbit: as
    /// many as its orbit's, it always shows the same side to what it goes around. 0 for one that
    /// does not turn.
    #[serde(default)]
    pub spin: i64,
    /// The density of the air on its ground (1 the Earth's), thinning to none at the end of its
    /// field.
    pub air: f32,
    /// The blocks whose map colours paint it from afar: its ground, its patches, its poles.
    pub ground: BlockId,
    pub patches: BlockId,
    pub poles: BlockId,
    pub terrain: Terrain,
    /// Its ground, where it is six sheets in place of a ball of blocks (`globe`): `body` then
    /// only says how large it is seen and how it pulls.
    #[serde(default)]
    pub sheets: Option<Sheets>,
}

/// How far under the top of a planet's sheets one leaves them for space.
const SHEETS_SLACK: f32 = 32.0;
/// The height over the ground of a planet of sheets up to which it pulls whole.
const SHEETS_WHOLE: f32 = 48.0;

impl Planet {
    /// How far from its middle its frame goes.
    pub fn domain(&self) -> f32 {
        match &self.sheets {
            Some(sheets) => widest(sheets, self.body.half, self.ceiling(sheets)),
            None => self.body.reach() + DOMAIN_MARGIN,
        }
    }

    /// The box of the map its home is in.
    fn home_box(&self) -> (Vec3, Vec3) {
        if let Some(sheets) = &self.sheets {
            let reach = sheets.pitch as f32 * 1.5;
            let corner = |by: f32, y: i32| {
                Vec3::new(
                    sheets.middle.x as f32 + by,
                    y as f32,
                    sheets.middle.y as f32 + by,
                )
            };
            return (corner(-reach, sheets.bottom), corner(reach, sheets.top));
        }
        let (middle, size) = (self.body.middle(), self.domain() + SLACK);
        (middle - size, middle + size)
    }

    /// The height over which one leaves its sheets for space.
    pub(crate) fn ceiling(&self, sheets: &Sheets) -> f32 {
        sheets.top as f32 - SHEETS_SLACK - HYSTERESIS
    }

    /// Whether the point `at` of the map is around its home.
    fn holds(&self, at: Vec3) -> bool {
        match &self.sheets {
            Some(sheets) => sheets.holds(at),
            None => {
                let reach = self.domain() + SLACK;
                self.body.middle().distance_squared(at) < reach * reach
            }
        }
    }

    /// How high `point` is over its ground, in blocks, and how high its field ends.
    fn height(&self, point: Vec3) -> (f32, f32) {
        match &self.sheets {
            Some(sheets) => {
                let sea = sheets.sea as f32;
                (point.y - sea, self.ceiling(sheets) - sea)
            }
            None => (
                self.body.norm(point) - self.body.half,
                self.body.reach() - self.body.half,
            ),
        }
    }

    /// The density of its air at `point`, near its home.
    pub fn air_at(&self, point: Vec3) -> f32 {
        let (high, thick) = self.height(point);
        self.air * (1.0 - high / thick).clamp(0.0, 1.0)
    }

    /// What pulls a body at `point` over its sheets, if it has some and `point` is there: down,
    /// as strongly everywhere on its ground, then fading until its field ends.
    pub fn sheets_pull(&self, point: Vec3) -> Option<Pull> {
        self.sheets.filter(|sheets| sheets.holds(point))?;
        let (high, thick) = self.height(point);
        let fade = ((thick - high) / (thick - SHEETS_WHOLE)).clamp(0.0, 1.0);
        Some(Pull {
            gravity: Gravity::Down,
            weight: self.body.strength * fade,
        })
    }
}

/// How far from the middle of a ball of radius `radius`, whose ground is `sheets`, the height `y`
/// of the map lies at most.
fn widest(sheets: &Sheets, radius: f32, y: f32) -> f32 {
    radius * sheets.swell(f64::from(y), WIDEST) as f32
}

/// Where the point `at` of the map of `sheets` is on a ball of radius `radius`, from its middle,
/// and how its axes lie there.
fn on_ball(sheets: &Sheets, radius: f32, at: Vec3) -> (Vec3, Quat) {
    let (from, turn, _) = sheets.on_ball(at);
    let size = f64::from(radius) / sheets.radius();
    ((from * size).as_vec3(), turn.as_quat())
}

/// The other way round: the point of the map of `sheets` at `from` from the middle of a ball of
/// radius `radius`.
fn off_ball(sheets: &Sheets, radius: f32, from: Vec3) -> Vec3 {
    sheets.off_ball(from.as_dvec3() * (sheets.radius() / f64::from(radius)))
}

/// A ring of asteroids around the Earth: between two distances from its middle, and within
/// `half_width` of the plane across `axis` (a unit).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Belt {
    pub inner: f32,
    pub outer: f32,
    pub half_width: f32,
    pub axis: Vec3,
}

impl Belt {
    /// Whether a ball of radius `margin` around `from`, from the middle of the Earth, may hold
    /// some of it.
    pub fn near(&self, from: Vec3, margin: f32) -> bool {
        let aside = from.dot(self.axis);
        let out = (from - self.axis * aside).length();
        aside.abs() <= self.half_width + margin
            && out >= self.inner - margin
            && out <= self.outer + margin
    }
}

/// Which frame a point of the map lies in. Sent with the path of a far shot of the portal gun
/// (`portal_far::FarLeg`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Frame {
    Earth,
    Space,
    /// Around the sun, out of the open space of the Earth.
    Sun,
    /// Around the planet of that rank in `Solar::planets`.
    Planet(usize),
    /// In the alcove of the station of that rank in `Solar::stations`
    /// (`docs/rfcs/orbital-stations.md`).
    Station(usize),
}

/// The solar system of a world, as a worldgen pack declares it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Solar {
    /// The radius of the ball of the Earth at the level of the sea.
    pub earth: f32,
    /// The height over which one leaves the world for the open space, and the one under which
    /// the sky is the one everybody sees from the ground: between them, it turns (`view`).
    pub ceiling: i32,
    pub sky: i32,
    /// The middle of the Earth in the open space, in the map.
    pub centre: Vec3,
    /// How far from it the open space goes.
    pub edge: f32,
    /// The height of the map over which the open space is.
    pub floor: i32,
    pub planets: Vec<Planet>,
    pub belt: Option<Belt>,
    /// The sheets of the ground of the Earth, in a round world (`WorldGenSettings::round`): the
    /// server sets it. Flat without: its land is then wrapped around the ball from a point of
    /// its own for each traveller (`anchor_of`).
    #[serde(default)]
    pub land: Option<Sheets>,
    /// The sun, where it is a body.
    #[serde(default)]
    pub sun: Option<Sun>,
    /// The orbital stations, founded as the world goes (`station`): the server keeps them, and
    /// tells the clients.
    #[serde(default)]
    pub stations: Vec<Station>,
}

/// How a body, or the frame of one, is at a time, in the axes of the open space of the Earth: its
/// middle, how its ground is turned, how fast it goes and how fast it turns (the axis by the
/// radians a second).
#[derive(Clone, Copy, Debug)]
struct Stance {
    at: Vec3,
    turn: Quat,
    goes: Vec3,
    spin: Vec3,
}

impl Stance {
    /// The velocity of what is still in its frame at `place`.
    fn velocity(&self, place: Vec3) -> Vec3 {
        self.goes + self.spin.cross(place - self.at)
    }
}

/// The turn that takes the ways `a` and `b` (units, across one another) to `to_a` and `to_b`.
fn taking((a, b): (Vec3, Vec3), (to_a, to_b): (Vec3, Vec3)) -> Quat {
    let axes = |a: Vec3, b: Vec3| Mat3::from_cols(a, b, a.cross(b));
    Quat::from_mat3(&(axes(to_a, to_b) * axes(a, b).transpose())).normalize()
}

/// How much of a disc of angle `seen` one of angle `by` hides, `apart` from it.
pub fn hidden_share(seen: f32, by: f32, apart: f32) -> f32 {
    let most = (by / seen.max(1e-6)).min(1.0).powi(2);
    let (none, all) = (seen + by, (seen - by).abs());
    most * ((none - apart) / (none - all).max(1e-6)).clamp(0.0, 1.0)
}

/// Where a point of the map is in space: its place in the coordinates of the open space of the
/// Earth, which go on past its edge, and
/// how the axes of its frame are turned there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub at: Vec3,
    pub turn: Quat,
}

impl View {
    /// Where the point `place` of space is seen from `eye`, a point of the map whose
    /// view this is.
    pub fn seen(&self, eye: Vec3, place: Vec3) -> Vec3 {
        eye + self.turn.inverse() * (place - self.at)
    }

    /// A direction of space, in the frame of the point.
    pub fn direction(&self, way: Vec3) -> Vec3 {
        self.turn.inverse() * way
    }
}

/// The jump from a frame to another: what was at `from` goes to `to`, turned by `turn`, and
/// `boost` is added to its velocity, turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    pub from: Vec3,
    pub to: Vec3,
    pub turn: Quat,
    pub boost: Vec3,
}

impl Crossing {
    pub fn point(&self, at: Vec3) -> Vec3 {
        self.to + self.turn * (at - self.from)
    }

    pub fn velocity(&self, velocity: Vec3) -> Vec3 {
        self.turn * velocity + self.boost
    }

    /// The way back.
    pub fn inverse(&self) -> Self {
        let turn = self.turn.inverse();
        Self {
            from: self.to,
            to: self.from,
            turn,
            boost: turn * -self.boost,
        }
    }
}

impl Solar {
    /// Why this system does not hold together, if it does not: a number that is none, frames
    /// that meet, a planet whose orbit leaves the open space or goes through the Earth.
    pub fn check(&self) -> Result<(), String> {
        let sound = |numbers: &[f32]| numbers.iter().all(|n| n.is_finite());
        if !sound(&[self.earth, self.edge]) || !self.centre.is_finite() || self.earth < 100.0 {
            return Err("its Earth is no ball".into());
        }
        if self.sky >= self.ceiling - 50 || self.ceiling <= SEA_LEVEL {
            return Err(format!(
                "its ceiling {} is not well over its sky {}",
                self.ceiling, self.sky
            ));
        }
        let floor = self.floor as f32;
        if self.centre.y - self.shell() <= floor {
            return Err(format!("its Earth is under its open space, at {floor}"));
        }
        for (rank, planet) in self.planets.iter().enumerate() {
            let told = |why: &str| Err(format!("its planet {} {why}", planet.id));
            let orbit = planet.orbit;
            if !sound(&[orbit.radius, orbit.phase, planet.air]) || orbit.period < 1 {
                return told("has no orbit");
            }
            let size = planet.domain() + SLACK;
            if let Some(sheets) = &planet.sheets {
                if let Err(why) = sheets.check() {
                    return told(&format!("has no ground: {why}"));
                }
                if (planet.body.half - sheets.radius() as f32).abs() > 1.0 {
                    return told("is not as large as its sheets");
                }
                let tall = (sheets.top - sheets.sea) as f32;
                if tall <= SHEETS_WHOLE + SHEETS_SLACK + HYSTERESIS || tall > 1024.0 {
                    return told("has its ground too near its ceiling, or too far");
                }
            }
            let around_sun = planet.around == Around::Sun;
            if planet.spin < 0 {
                return told("turns in no time");
            }
            let (low, high) = planet.home_box();
            if high.y >= floor || low.y <= self.ceiling as f32 + HYSTERESIS {
                return told("has its home out of the heights between the ceiling and the space");
            }
            let (inner, outer, deep) = match (planet.around, &self.sun) {
                (Around::Earth, None) => (self.shell(), self.edge, self.centre.y - floor),
                (Around::Earth, Some(sun)) => {
                    (self.shell(), sun.bubble, self.centre.y - self.lowest())
                }
                (Around::Sun, Some(sun)) => {
                    (sun.burns_from(), sun.edge, sun.centre.y - sun.floor as f32)
                }
                (Around::Sun, None) => return told("goes around no sun"),
            };
            if orbit.radius + size > outer || orbit.radius - size < inner {
                return told("goes out of the open space, or through what it goes around");
            }
            // the lowest it goes on a circle across its axis
            let lowest = orbit.lowest();
            if lowest + size >= deep {
                return told("goes under the open space");
            }
            for other in &self.planets[rank + 1..] {
                let apart = size + other.domain() + SLACK;
                let (other_low, other_high) = other.home_box();
                let meet = low.cmple(other_high).all() && other_low.cmple(high).all();
                if meet {
                    return told(&format!("has its home in that of {}", other.id));
                }
                let same = other.around == planet.around;
                if same && (other.orbit.radius - orbit.radius).abs() < apart {
                    return told(&format!("may meet {} on its orbit", other.id));
                }
            }
            if let Some(sun) = self.sun.filter(|_| around_sun) {
                if (orbit.radius - sun.earth.radius).abs() < size + sun.bubble {
                    return told("may meet the Earth on its orbit");
                }
            }
        }
        self.sun.map_or(Ok(()), |sun| self.check_sun(&sun))
    }

    fn check_sun(&self, sun: &Sun) -> Result<(), String> {
        let told = |why: &str| Err(format!("its sun {why}"));
        let numbers = [sun.radius, sun.edge, sun.bubble, sun.earth.radius];
        if !numbers.iter().all(|n| n.is_finite() && *n > 0.0) || !sun.centre.is_finite() {
            return told("is no ball");
        }
        if sun.earth.period < 1 || !sun.earth.phase.is_finite() {
            return told("has no Earth around it");
        }
        if self.centre.y + sun.bubble >= sun.floor as f32 {
            return told("has its space in that of the Earth");
        }
        if sun.bubble <= self.shell() + 2.0 * HYSTERESIS
            || self.centre.y - self.shell() <= self.lowest()
        {
            return told("leaves the Earth no space of its own");
        }
        if self
            .belt
            .is_some_and(|belt| belt.outer + belt.half_width >= sun.bubble)
        {
            return told("leaves the belt out of the space of the Earth");
        }
        let deep = sun.centre.y - sun.floor as f32;
        if sun.earth.radius + sun.bubble > sun.edge
            || sun.earth.radius - sun.bubble < sun.hot_from()
            || sun.earth.lowest() + sun.bubble >= deep
        {
            return told("has the Earth out of its space, or in its fire");
        }
        Ok(())
    }

    /// The frame the point `at` of the map lies in.
    pub fn frame_of(&self, at: Vec3) -> Frame {
        if self.sun.is_some_and(|sun| at.y >= sun.floor as f32) {
            return Frame::Sun;
        }
        if at.y >= self.floor as f32 {
            return Frame::Space;
        }
        if let Some(home) = self.planets.iter().position(|planet| planet.holds(at)) {
            return Frame::Planet(home);
        }
        let alcove = self.stations.iter().position(|station| station.holds(at));
        alcove.map_or(Frame::Earth, Frame::Station)
    }

    pub fn planet(&self, frame: Frame) -> Option<&Planet> {
        match frame {
            Frame::Planet(rank) => self.planets.get(rank),
            _ => None,
        }
    }

    /// The middle of a planet at `time`, in the coordinates of the open space of the Earth.
    pub fn place(&self, planet: &Planet, time: f64) -> Vec3 {
        let around = match planet.around {
            Around::Earth => self.centre,
            Around::Sun => self.sun_place(time).unwrap_or(self.centre),
        };
        around + planet.orbit.at(time)
    }

    /// The middle of the sun at `time`, where it is a body, in those coordinates.
    pub fn sun_place(&self, time: f64) -> Option<Vec3> {
        Some(self.centre - self.sun?.earth.at(time))
    }

    /// The way to the sun from `place`, in the axes of space, at `time`.
    pub fn sun_way(&self, place: Vec3, time: f64) -> Vec3 {
        match self.sun_place(time) {
            Some(sun) => (sun - place).normalize_or(Vec3::Y),
            None => sky_turn(time) * Vec3::Z,
        }
    }

    /// How the ground of the Earth is turned in space at `time`: so that its sun is where that of
    /// a world without one is (`sky_turn`).
    pub fn earth_turn(&self, time: f64) -> Quat {
        let Some(sun) = self.sun else {
            return Quat::IDENTITY;
        };
        // its year goes the way its days do: the other way round than the sky
        let toward = -sun.earth.at(time) / sun.earth.radius;
        taking(
            (sky_axis(), sky_turn(time) * Vec3::Z),
            (-sun.earth.axis, toward),
        )
    }

    /// How the ground of `planet` is turned in space at `time`. What it goes around is the highest
    /// over the top of its home at the time 0, and for good if it always shows the same side.
    pub fn planet_turn(planet: &Planet, time: f64) -> Quat {
        if planet.spin == 0 {
            return Quat::IDENTITY;
        }
        let axis = planet.orbit.axis;
        let turns = (time / planet.spin as f64).rem_euclid(1.0) as f32;
        let toward = Quat::from_axis_angle(axis, turns * TAU)
            * -(planet.orbit.at(0.0) / planet.orbit.radius);
        let ground = sky_axis();
        let top = (Vec3::Y - ground * ground.y).normalize();
        taking((ground, top), (axis, toward))
    }

    /// How `frame` is at `time`, still if the clock is (`running`).
    fn stance(&self, frame: Frame, time: f64, running: bool) -> Stance {
        let rate = |period: i64| TAU * TICKS_PER_SECOND as f32 / period as f32;
        let mut stance = match (frame, &self.sun) {
            (Frame::Earth, Some(sun)) => Stance {
                at: self.centre,
                turn: self.earth_turn(time),
                goes: Vec3::ZERO,
                spin: sun.earth.axis
                    * (rate(sun.earth.period) + rate(crate::DAY_DURATION_IN_TICKS as i64)),
            },
            (Frame::Sun, Some(sun)) => Stance {
                at: self.centre - sun.earth.at(time),
                turn: Quat::IDENTITY,
                goes: -sun.earth.velocity(time),
                spin: Vec3::ZERO,
            },
            (Frame::Planet(rank), sun) => {
                let planet = &self.planets[rank];
                let around = match (planet.around, sun) {
                    (Around::Sun, Some(sun)) => -sun.earth.velocity(time),
                    _ => Vec3::ZERO,
                };
                Stance {
                    at: self.place(planet, time),
                    turn: Self::planet_turn(planet, time),
                    goes: around + planet.orbit.velocity(time),
                    spin: match planet.spin {
                        0 => Vec3::ZERO,
                        spin => planet.orbit.axis * rate(spin),
                    },
                }
            }
            (Frame::Station(rank), _) => self.station_stance(&self.stations[rank], time),
            _ => Stance {
                at: self.centre,
                turn: Quat::IDENTITY,
                goes: Vec3::ZERO,
                spin: Vec3::ZERO,
            },
        };
        if !running {
            stance.goes = Vec3::ZERO;
            stance.spin = Vec3::ZERO;
        }
        stance
    }

    /// The velocity in space of what is still at the point `at` of the map, in the axes of
    /// space, beside the middle of the Earth.
    pub fn carried(&self, at: Vec3, time: f64, running: bool, anchor: IVec2) -> Vec3 {
        let frame = self.frame_of(at);
        let place = self.view(at, time, anchor).at;
        self.stance(frame, time, running).velocity(place)
    }

    /// The velocity, as `carried`, of what keeps still beside the Earth, or the planet of that
    /// rank, from `place` in space: near its ground it turns along with it, far from it it goes
    /// as its middle does.
    pub fn beside(&self, rank: Option<usize>, place: Vec3, time: f64, running: bool) -> Vec3 {
        let (frame, reach) = match rank {
            Some(rank) => (Frame::Planet(rank), self.planets[rank].domain()),
            None => (Frame::Earth, self.shell()),
        };
        let stance = self.stance(frame, time, running);
        let high = place.distance(stance.at) - reach;
        let along = (1.0 - high / TURNS_ALONG).clamp(0.0, 1.0);
        stance.goes + stance.spin.cross(place - stance.at) * along
    }

    /// The light of the sun at `place` in space, against that on the Earth: less from farther,
    /// and none in the shadow of a planet. 1 where the sun is no body.
    pub fn sunlight(&self, place: Vec3, time: f64) -> f32 {
        self.sun_power(place, time) * (1.0 - self.eclipse(place, time))
    }

    /// That light where nothing hides the sun.
    pub fn sun_power(&self, place: Vec3, time: f64) -> f32 {
        let Some((sun, at)) = self.sun.zip(self.sun_place(time)) else {
            return 1.0;
        };
        let far = at.distance(place).max(sun.radius);
        (sun.earth.radius / far).min(MOST_LIGHT)
    }

    /// The velocity of the middle of the sun in space, as `carried`: none where it is no body.
    pub fn sun_velocity(&self, time: f64, running: bool) -> Option<Vec3> {
        self.sun?;
        Some(self.stance(Frame::Sun, time, running).goes)
    }

    /// How much of the sun the Earth and the planets hide from `place` in space.
    pub fn eclipse(&self, place: Vec3, time: f64) -> f32 {
        let Some((sun, at)) = self.sun.zip(self.sun_place(time)) else {
            return 0.0;
        };
        let to = at - place;
        let far = to.length().max(1.0);
        let seen = (sun.radius / far).min(1.0).asin();
        let balls = self
            .planets
            .iter()
            .map(|planet| (self.place(planet, time), planet.body.half))
            .chain([(self.centre, self.earth)]);
        balls
            .map(|(middle, radius)| {
                let way = middle - place;
                let off = way.length().max(1.0);
                if off >= far {
                    return 0.0;
                }
                let wide = (radius / off).min(1.0).asin();
                hidden_share(seen, wide, way.angle_between(to))
            })
            .fold(0.0, f32::max)
    }

    /// What the sun pulls at the point `at` of the map, as a share of the weight on the Earth:
    /// toward it, weakly, and only where it heats.
    pub fn sun_pull(&self, at: Vec3) -> Vec3 {
        let Some(sun) = self.sun.filter(|_| self.frame_of(at) == Frame::Sun) else {
            return Vec3::ZERO;
        };
        let to = sun.centre - at;
        let weight = SUN_WEIGHT * sun.heat(to.length()).min(1.0);
        to.normalize_or_zero() * weight
    }

    /// How much the sun heats at the point `at` of the map (`Sun::heat`): not in the shadow of a
    /// planet, and only around it.
    pub fn heat_at(&self, at: Vec3, time: f64) -> f32 {
        let Some(sun) = self.sun.filter(|_| self.frame_of(at) == Frame::Sun) else {
            return 0.0;
        };
        let heat = sun.heat(at.distance(sun.centre));
        if heat <= 0.0 {
            return 0.0;
        }
        let place = self.view(at, time, IVec2::ZERO).at;
        heat * (1.0 - self.eclipse(place, time))
    }

    /// The square of the land around the column `(x, z)`, that the Earth is wrapped from for
    /// who leaves it there: its middle is the top of the ball. A traveller keeps it until it
    /// leaves the Earth again.
    pub fn anchor_of(x: f32, z: f32) -> IVec2 {
        (Vec2::new(x, z) / ANCHOR as f32).round().as_ivec2()
    }

    /// The way from the middle of the Earth to the column `(x, z)` for a traveller of `anchor`:
    /// the land is wrapped around the ball from the top, a block of the sea a block of the ball.
    pub fn way_to_column(&self, column: Vec2, anchor: IVec2) -> Vec3 {
        self.wrapped(column, anchor, 1.0) * Vec3::Y
    }

    /// The column under the way `way` (a unit) from the middle of the Earth: the other way
    /// round.
    pub fn column_under(&self, way: Vec3, anchor: IVec2) -> Vec2 {
        let aside = Vec2::new(way.x, way.z);
        let angle = aside.length().atan2(way.y);
        let toward = aside.try_normalize().unwrap_or(Vec2::X);
        (anchor * ANCHOR).as_vec2() + toward * (angle * self.earth)
    }

    /// How the land at `column` is turned on the ball, `share` of the whole way.
    fn wrapped(&self, column: Vec2, anchor: IVec2, share: f32) -> Quat {
        let aside = column - (anchor * ANCHOR).as_vec2();
        let Some(toward) = aside.try_normalize() else {
            return Quat::IDENTITY;
        };
        // what lies toward +x leans toward +x: a turn around -z
        let axis = Vec3::new(toward.y, 0.0, -toward.x);
        Quat::from_axis_angle(axis, aside.length() / self.earth * share)
    }

    /// How much of its turn on the ball the sky of the Earth at the height `y` has made: none up
    /// to `sky`, all of it from a little under the ceiling.
    pub fn wrapping(&self, y: f32) -> f32 {
        let (low, high) = (self.sky as f32, self.ceiling as f32 - 50.0);
        let t = ((y - low) / (high - low)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Where the point `at` of the map is in space at `time`, for a traveller of `anchor`. On a
    /// round Earth, the sky over that land, from the ground up. On a flat one, from the ground,
    /// all see the sky from the top of the ball; climbing, it turns until it is the one over that
    /// land.
    pub fn view(&self, at: Vec3, time: f64, anchor: IVec2) -> View {
        match self.frame_of(at) {
            Frame::Space => View {
                at,
                turn: Quat::IDENTITY,
            },
            Frame::Sun => View {
                at: self.beside_the_sun(at, time),
                turn: Quat::IDENTITY,
            },
            Frame::Station(rank) => {
                let station = &self.stations[rank];
                View {
                    at: self.station_place(station, time) + (at - station.middle()),
                    turn: Quat::IDENTITY,
                }
            }
            Frame::Planet(rank) => {
                let planet = &self.planets[rank];
                let turned = Self::planet_turn(planet, time);
                let (from, turn) = match &planet.sheets {
                    Some(sheets) => on_ball(sheets, planet.body.half, at),
                    None => (at - planet.body.middle(), Quat::IDENTITY),
                };
                View {
                    at: self.place(planet, time) + turned * from,
                    turn: turned * turn,
                }
            }
            Frame::Earth => {
                let turned = self.earth_turn(time);
                if let Some(land) = &self.land {
                    // the sky over that land, from the ground up: its own hour (`local_time`)
                    let (from, turn) = on_ball(land, self.earth, at);
                    return View {
                        at: self.centre + turned * from,
                        turn: turned * turn,
                    };
                }
                let turn = self.wrapped(Vec2::new(at.x, at.z), anchor, self.wrapping(at.y));
                let high = self.earth + at.y - SEA_LEVEL as f32;
                View {
                    at: self.centre + turned * turn * (Vec3::Y * high),
                    turn: turned * turn,
                }
            }
        }
    }

    /// The point `at` of the space around the sun, in the coordinates of that of the Earth.
    fn beside_the_sun(&self, at: Vec3, time: f64) -> Vec3 {
        match (self.sun, self.sun_place(time)) {
            (Some(sun), Some(place)) => place + (at - sun.centre),
            _ => at,
        }
    }

    /// The height of the map under which one leaves the open space of the Earth for that of the
    /// sun.
    pub(crate) fn lowest(&self) -> f32 {
        self.floor as f32 + 0.5 * FLOOR_MARGIN
    }

    /// Whether `place` is in the open space of the Earth of a system with a sun, `margin` from its
    /// edge.
    pub(crate) fn in_bubble(&self, sun: &Sun, place: Vec3, margin: f32) -> bool {
        place.distance(self.centre) < sun.bubble - margin && place.y > self.lowest() + margin
    }

    /// The distance from the middle of the Earth at which its frame ends: a round one's, the
    /// farthest, over the middle of a sheet.
    pub(crate) fn shell(&self) -> f32 {
        if let Some(land) = &self.land {
            return widest(land, self.earth, self.ceiling as f32);
        }
        self.earth + (self.ceiling - SEA_LEVEL) as f32
    }

    /// The farthest from the middle of a round Earth one comes out of it: whoever was higher than
    /// its ceiling (teleported) leaves from there too.
    fn out_most(&self) -> f32 {
        self.shell() + 2.0 * HYSTERESIS
    }

    /// The jump to another frame that a traveller at `at` makes at `time`, if it left its own.
    /// `running` is whether the clock goes: in a world whose day stands still, so do the
    /// planets. `anchor` is its Earth, the one of the land under it while it is under the
    /// heights where the sky turns: changed any higher, the sky would jump.
    pub fn crossing(
        &self,
        at: Vec3,
        time: f64,
        running: bool,
        anchor: &mut IVec2,
    ) -> Option<Crossing> {
        let frame = self.frame_of(at);
        if frame == Frame::Earth {
            let column = Vec2::new(at.x, at.z);
            // or teleported up there from afar
            let far = || column.distance((*anchor * ANCHOR).as_vec2()) > PI * self.earth;
            if at.y <= self.sky as f32 || far() {
                *anchor = Self::anchor_of(at.x, at.z);
            }
        }
        let (place, turn) = self.leaves(frame, at, time, *anchor)?;
        let (to_frame, to, to_turn) = self.comes_to(frame, place, time, *anchor)?;
        let (from, into) = (
            self.stance(frame, time, running),
            self.stance(to_frame, time, running),
        );
        let back = to_turn.inverse();
        Some(Crossing {
            from: at,
            to,
            turn: (back * turn).normalize(),
            boost: back * (from.velocity(place) - into.velocity(place)),
        })
    }

    /// Where in space is who goes out of `frame` at the point `at` of the map, and how the axes of
    /// the frame lie there; none who stays in it. From the space around a planet, that is told by
    /// what it would come to (`comes_to`).
    fn leaves(&self, frame: Frame, at: Vec3, time: f64, anchor: IVec2) -> Option<(Vec3, Quat)> {
        match frame {
            Frame::Earth => {
                if at.y < self.ceiling as f32 + HYSTERESIS {
                    return None;
                }
                let (from, turn) = match &self.land {
                    Some(land) => {
                        let (from, turn) = on_ball(land, self.earth, at);
                        (from.clamp_length_max(self.out_most()), turn)
                    }
                    // whoever was higher (the old asteroids) leaves from the ceiling too
                    None => {
                        let turn = self.wrapped(Vec2::new(at.x, at.z), anchor, 1.0);
                        (turn * (Vec3::Y * (self.shell() + HYSTERESIS)), turn)
                    }
                };
                let turned = self.earth_turn(time);
                Some((self.centre + turned * from, turned * turn))
            }
            Frame::Planet(rank) => {
                let planet = &self.planets[rank];
                let stays = match &planet.sheets {
                    Some(sheets) => at.y < planet.ceiling(sheets) + HYSTERESIS,
                    None => at.distance(planet.body.middle()) < planet.domain() + HYSTERESIS,
                };
                let view = self.view(at, time, anchor);
                (!stays).then_some((view.at, view.turn))
            }
            Frame::Station(rank) => {
                let station = &self.stations[rank];
                let out = at - station.middle();
                let stays = out.length() < station::STATION_DOMAIN + HYSTERESIS;
                let place = self.station_place(station, time) + out;
                (!stays).then_some((place, Quat::IDENTITY))
            }
            Frame::Space => Some((at, Quat::IDENTITY)),
            Frame::Sun => Some((self.beside_the_sun(at, time), Quat::IDENTITY)),
        }
    }

    /// The frame who was in `from` is in at `place` in space, its point of the map there, and how
    /// its axes lie; none who is still in its own.
    fn comes_to(
        &self,
        from: Frame,
        place: Vec3,
        time: f64,
        anchor: IVec2,
    ) -> Option<(Frame, Vec3, Quat)> {
        let around = match from {
            // a station goes around the Earth, in its open space
            Frame::Earth | Frame::Station(_) => return Some((Frame::Space, place, Quat::IDENTITY)),
            Frame::Planet(rank) => {
                return match (self.planets[rank].around, &self.sun) {
                    (Around::Sun, Some(sun)) => Some(self.about_the_sun(sun, place, time)),
                    _ => Some((Frame::Space, place, Quat::IDENTITY)),
                }
            }
            Frame::Space => Around::Earth,
            Frame::Sun => Around::Sun,
        };
        match (around, &self.sun) {
            (Around::Earth, _) if place.distance(self.centre) < self.shell() => {
                let out = place - self.centre;
                let turned = self.earth_turn(time);
                let (to, turn) = self.over_the_earth(turned.inverse() * out, anchor)?;
                return Some((Frame::Earth, to, turned * turn));
            }
            (Around::Earth, Some(sun)) if !self.in_bubble(sun, place, 0.0) => {
                return Some(self.about_the_sun(sun, place, time));
            }
            (Around::Sun, Some(sun)) if self.in_bubble(sun, place, HYSTERESIS) => {
                return Some((Frame::Space, place, Quat::IDENTITY));
            }
            _ => {}
        }
        let near = |planet: &Planet| {
            let domain = planet.domain();
            planet.around == around
                && self.place(planet, time).distance_squared(place) < domain * domain
        };
        let Some(rank) = self.planets.iter().position(near) else {
            return self.station_around(around, place, time);
        };
        let planet = &self.planets[rank];
        let turned = Self::planet_turn(planet, time);
        let out = turned.inverse() * (place - self.place(planet, time));
        let (to, turn) = match &planet.sheets {
            Some(sheets) => {
                let to = off_ball(sheets, planet.body.half, out);
                if to.y >= planet.ceiling(sheets) {
                    return None;
                }
                (to, on_ball(sheets, planet.body.half, to).1)
            }
            None => (planet.body.middle() + out, Quat::IDENTITY),
        };
        Some((Frame::Planet(rank), to, turned * turn))
    }

    /// The station whose domain holds `place` of the open space of the Earth, its point of the map
    /// there, and how its axes lie; none out of every domain.
    fn station_around(
        &self,
        around: Around,
        place: Vec3,
        time: f64,
    ) -> Option<(Frame, Vec3, Quat)> {
        if around != Around::Earth {
            return None;
        }
        let near = |station: &Station| {
            let domain = station::STATION_DOMAIN;
            self.station_place(station, time).distance_squared(place) < domain * domain
        };
        let rank = self.stations.iter().position(near)?;
        let station = &self.stations[rank];
        let to = station.middle() + (place - self.station_place(station, time));
        Some((Frame::Station(rank), to, Quat::IDENTITY))
    }

    /// `place` in the space around the sun.
    fn about_the_sun(&self, sun: &Sun, place: Vec3, time: f64) -> (Frame, Vec3, Quat) {
        let out = place - (self.centre - sun.earth.at(time));
        (Frame::Sun, sun.centre + out, Quat::IDENTITY)
    }

    /// The point of the world at `out` from the middle of the Earth, in the axes of its ground,
    /// and how its axes lie there; none over its ceiling.
    pub(crate) fn over_the_earth(&self, out: Vec3, anchor: IVec2) -> Option<(Vec3, Quat)> {
        if let Some(land) = &self.land {
            let to = off_ball(land, self.earth, out);
            let turn = on_ball(land, self.earth, to).1;
            return (to.y < self.ceiling as f32).then_some((to, turn));
        }
        let column = self.column_under(out.normalize_or(Vec3::Y), anchor);
        let y = SEA_LEVEL as f32 + out.length().max(self.earth) - self.earth;
        let to = Vec3::new(column.x, y, column.y);
        Some((to, self.wrapped(column, anchor, 1.0)))
    }

    /// The crossing by which a traveller seen about to be at `before` is at `after`, in another
    /// frame, at `time`, as one who was told only of the two places finds it: none where no
    /// crossing leads there, but a teleport.
    pub fn crossing_between(
        &self,
        before: Vec3,
        after: Vec3,
        time: f64,
        running: bool,
    ) -> Option<Crossing> {
        let (left, come) = (self.frame_of(before), self.frame_of(after));
        // one comes into a planet from what it goes around, and out of it to there
        let home = |rank: usize, other: Frame| match self.planets[rank].around {
            Around::Earth => other == Frame::Space,
            Around::Sun => other == Frame::Sun,
        };
        let beside = match (left, come) {
            (Frame::Planet(rank), other) | (other, Frame::Planet(rank)) => home(rank, other),
            (a, b) => a != b && (a == Frame::Space || b == Frame::Space),
        };
        if !beside {
            return None;
        }
        let (from_stance, to_stance) = (
            self.stance(left, time, running),
            self.stance(come, time, running),
        );
        // the turn of the flat land under the way `out` from the middle of the Earth
        let turned = |out: Vec3| Quat::from_rotation_arc(Vec3::Y, out.normalize_or(Vec3::Y));
        let flat = self.land.is_none();
        let (place, from, from_turn, to_turn) = if flat && come == Frame::Earth {
            let ground = to_stance.turn;
            let out = ground.inverse() * (before - self.centre);
            let high = self.earth + after.y - SEA_LEVEL as f32;
            let place = self.centre + ground * (out.normalize_or(Vec3::Y) * high);
            (place, place, Quat::IDENTITY, ground * turned(out))
        } else {
            let there = self.view_whole(come, after, time);
            let (from, turn) = match left {
                Frame::Earth if flat => {
                    let out = from_stance.turn.inverse() * (there.at - self.centre);
                    let y = SEA_LEVEL as f32 + out.length() - self.earth;
                    (before.with_y(y), from_stance.turn * turned(out))
                }
                _ => self.back_to(left, there.at, time),
            };
            (there.at, from, turn, there.turn)
        };
        let back = to_turn.inverse();
        // one leaves the Earth, and comes to it, at its ceiling
        let earth = [(from, before), (after, after)]
            .into_iter()
            .find(|(_, at)| self.frame_of(*at) == Frame::Earth);
        let near = from.distance(before) < CROSSED_NEAR
            && earth.is_none_or(|(at, _)| (at.y - self.ceiling as f32).abs() < CROSSED_NEAR);
        near.then_some(Crossing {
            from,
            to: after,
            turn: (back * from_turn).normalize(),
            boost: back * (from_stance.velocity(place) - to_stance.velocity(place)),
        })
    }

    /// The view from the point `at` of `frame`, its axes as they lie on its ball, not as the sky
    /// is seen from the ground.
    fn view_whole(&self, frame: Frame, at: Vec3, time: f64) -> View {
        match (frame, &self.land) {
            (Frame::Earth, Some(land)) => {
                let turned = self.earth_turn(time);
                let (from, turn) = on_ball(land, self.earth, at);
                View {
                    at: self.centre + turned * from,
                    turn: turned * turn,
                }
            }
            _ => self.view(at, time, IVec2::ZERO),
        }
    }

    /// The point of the map of `frame` that is at `place` in space, and how its axes lie there.
    pub(crate) fn back_to(&self, frame: Frame, place: Vec3, time: f64) -> (Vec3, Quat) {
        let of_sheets = |sheets: &Sheets, radius: f32, turned: Quat, out: Vec3| {
            let at = off_ball(sheets, radius, turned.inverse() * out);
            (at, turned * on_ball(sheets, radius, at).1)
        };
        match (frame, &self.land, &self.sun) {
            (Frame::Earth, Some(land), _) => {
                of_sheets(land, self.earth, self.earth_turn(time), place - self.centre)
            }
            (Frame::Planet(rank), ..) => {
                let planet = &self.planets[rank];
                let (turned, out) = (
                    Self::planet_turn(planet, time),
                    place - self.place(planet, time),
                );
                match &planet.sheets {
                    Some(sheets) => of_sheets(sheets, planet.body.half, turned, out),
                    None => (planet.body.middle() + turned.inverse() * out, turned),
                }
            }
            (Frame::Sun, _, Some(sun)) => (self.about_the_sun(sun, place, time).1, Quat::IDENTITY),
            (Frame::Station(rank), ..) => {
                let station = &self.stations[rank];
                let out = place - self.station_place(station, time);
                (station.middle() + out, Quat::IDENTITY)
            }
            _ => (place, Quat::IDENTITY),
        }
    }

    /// The push back inward, in blocks per second squared, on what goes at `velocity` at `at`
    /// past the edge of the open space: the sphere around the Earth, and the floor under it.
    pub fn push_back(&self, at: Vec3, velocity: Vec3) -> Vec3 {
        let push = |way: Vec3, past: f32| {
            if past <= 0.0 || velocity.dot(way) <= -EDGE_SPEED {
                return Vec3::ZERO;
            }
            -way * (past * EDGE_PUSH).min(EDGE_MOST)
        };
        match (self.frame_of(at), self.sun) {
            (Frame::Space, None) => {
                let out = at - self.centre;
                push(out.normalize_or(Vec3::Y), out.length() - self.edge)
                    + push(Vec3::NEG_Y, self.floor as f32 + FLOOR_MARGIN - at.y)
            }
            (Frame::Sun, Some(sun)) => {
                let out = at - sun.centre;
                let way = out.normalize_or(Vec3::Y);
                // and out of its fire, for who is not burnt by it
                let within = push(-way, (sun.radius - out.length()) * 4.0);
                push(way, out.length() - sun.edge)
                    + push(Vec3::Y * out.y.signum(), out.y.abs() - sun.depth())
                    + within
            }
            _ => Vec3::ZERO,
        }
    }

    /// `velocity` at `at` after `delta` seconds, brought down toward `speed_limit` where it is
    /// over it.
    pub fn eased(&self, at: Vec3, velocity: Vec3, slow: f32, delta: f32, time: f64) -> Vec3 {
        let speed = velocity.length();
        let limit = self.speed_limit(at, slow, time);
        if speed <= limit {
            return velocity;
        }
        velocity * ((speed - EASING * delta).max(limit) / speed)
    }

    /// The density of the air at `at`, where a planet has some; none out of the planets' homes.
    pub fn planet_air(&self, at: Vec3) -> Option<f32> {
        let planet = self.planet(self.frame_of(at))?;
        Some(planet.air_at(at))
    }

    /// Whether nothing was ever generated in the chunk at `chunk` (in chunks): open space far
    /// from the asteroids, or the space around a planet. A ship flies through it without
    /// waiting for it.
    pub fn is_open(&self, chunk: IVec3) -> bool {
        let size = CHUNK_SIZE as f32;
        let middle = (chunk.as_vec3() + 0.5) * size;
        let half_diagonal = size * 0.5 * 3f32.sqrt();
        match self.frame_of(middle) {
            Frame::Earth => middle.y > self.ceiling as f32 - size,
            Frame::Sun => true,
            // its chunks are the ground's
            Frame::Station(_) => false,
            Frame::Space => self
                .belt
                .is_none_or(|belt| !belt.near(middle - self.centre, half_diagonal + 32.0)),
            Frame::Planet(rank) => {
                let planet = &self.planets[rank];
                if let Some(sheets) = &planet.sheets {
                    let high = middle.y - half_diagonal - sheets.sea as f32;
                    return high > 2.0 * RELIEF || middle.y < sheets.bottom as f32;
                }
                let body = &planet.body;
                body.middle().distance(middle) > body.half + RELIEF + half_diagonal
            }
        }
    }

    /// How far the point `at` of the space around the sun is from the frame of the nearest planet,
    /// the Earth's, from the fire of the sun and from the edge of its space.
    fn room_about_the_sun(&self, at: Vec3, time: f64) -> f32 {
        let Some(sun) = self.sun else {
            return 0.0;
        };
        let place = self.beside_the_sun(at, time);
        let planets = self.planets.iter().filter(|p| p.around == Around::Sun);
        planets
            .map(|planet| place.distance(self.place(planet, time)) - planet.domain())
            .chain([
                place.distance(self.centre) - sun.bubble,
                at.distance(sun.centre) - sun.burns_from(),
                sun.edge - at.distance(sun.centre),
                sun.depth() - (at.y - sun.centre.y).abs(),
            ])
            .fold(f32::MAX, f32::min)
            .max(0.0)
    }

    /// The fastest a vehicle goes at `at`, at `time`: `slow` in the world, near a planet's ground and among
    /// the asteroids, whose chunks must load in time, `SPACE_SPEED` in the open, and up to
    /// `CRUISE_SPEED` around the sun.
    pub fn speed_limit(&self, at: Vec3, slow: f32, time: f64) -> f32 {
        let room = match self.frame_of(at) {
            // the chunks of a station load as the ground's
            Frame::Earth | Frame::Station(_) => 0.0,
            Frame::Sun => {
                let room = self.room_about_the_sun(at, time);
                let fastest = (SPACE_SPEED.powi(2) + 2.0 * CRUISE_EASING * room).sqrt();
                return fastest.min(CRUISE_SPEED).max(slow);
            }
            Frame::Space => {
                let out = at - self.centre;
                let earth = ((out.length() - self.shell()) / EARTH_APPROACH).clamp(0.0, 1.0);
                match &self.belt {
                    Some(belt) if belt.near(out, 64.0) => 0.0,
                    Some(belt) if belt.near(out, 192.0) => earth * 0.5,
                    _ => earth,
                }
            }
            Frame::Planet(rank) => {
                let planet = &self.planets[rank];
                if planet.sheets.is_some() {
                    // the chunks of its ground load far under
                    let (high, thick) = planet.height(at);
                    let room = (high - 0.75 * thick) / (0.25 * thick);
                    return slow + (SPACE_SPEED - slow).max(0.0) * 0.5 * room.clamp(0.0, 1.0);
                }
                let high = planet.body.middle().distance(at) - planet.body.reach();
                (high / DOMAIN_MARGIN).clamp(0.0, 1.0)
            }
        };
        slow + (SPACE_SPEED - slow).max(0.0) * room
    }
}

/// The orbit of a moon that shares the path of the sun across the sky (`sky_axis`), full on the
/// first day, and that falls behind it by a turn every `days` days: its phases are those of a
/// moon lit by the sun.
pub fn moon_orbit(radius: f32, days: u32) -> Orbit {
    let day = crate::DAY_DURATION_IN_TICKS as f64;
    let days = f64::from(days.max(2));
    Orbit {
        radius,
        axis: sky_axis(),
        period: (day * days / (days - 1.0)).round() as i64,
        phase: 0.5,
    }
}

/// How far the path of the sun leans toward -X.
pub const SKY_TILT_DEGREES: f32 = 30.0;

/// How the sky of a world whose sun is no body is turned at `time`: the sun is at `Z` of it.
pub fn sky_turn(time: f64) -> Quat {
    let turns = (time / crate::DAY_DURATION_IN_TICKS as f64).rem_euclid(1.0) as f32;
    Quat::from_rotation_z(SKY_TILT_DEGREES.to_radians()) * Quat::from_rotation_x(turns * TAU)
}

/// The axis the sky turns around: the sun is at `Z` at tick 0.
pub fn sky_axis() -> Vec3 {
    Quat::from_rotation_z(SKY_TILT_DEGREES * PI / 180.0) * Vec3::X
}

/// A solar system for the tests of what lives in it: the Earth, a moon going by and another
/// planet afar, with a ring between them.
#[doc(hidden)]
pub fn test_system() -> Solar {
    let planet = |id: &str, centre: IVec3, half: f32, orbit: Orbit| Planet {
        id: id.into(),
        body: Body {
            centre,
            half,
            strength: 0.4,
            round: true,
        },
        orbit,
        around: Around::Earth,
        spin: 0,
        air: 0.0,
        ground: BlockId::Stone,
        patches: BlockId::Stone,
        poles: BlockId::Ice,
        terrain: Terrain::Craters,
        sheets: None,
    };
    Solar {
        earth: 1600.0,
        ceiling: 1600,
        sky: 400,
        centre: Vec3::new(0.0, 10_450.0, 0.0),
        edge: 12_800.0,
        floor: 4800,
        planets: vec![
            planet(
                "moon",
                IVec3::new(258, 4200, -757),
                192.0,
                moon_orbit(5200.0, 8),
            ),
            planet(
                "far",
                IVec3::new(-4000, 4100, 3000),
                240.0,
                Orbit {
                    radius: 7600.0,
                    axis: Vec3::Y,
                    period: 48_000,
                    phase: 0.2,
                },
            ),
        ],
        belt: Some(Belt {
            inner: 3700.0,
            outer: 4500.0,
            half_width: 250.0,
            axis: Vec3::Z,
        }),
        land: None,
        sun: None,
        stations: Vec::new(),
    }
}

/// `test_system` with its sun a body: the Earth and the far planet around it, all of them
/// turning, the moon always showing the same side.
#[doc(hidden)]
pub fn sunny_test_system() -> Solar {
    let day = crate::DAY_DURATION_IN_TICKS as i64;
    let mut solar = test_system();
    solar.sun = Some(Sun {
        radius: 1800.0,
        centre: Vec3::new(0.0, 25_000.0, 0.0),
        edge: 31_500.0,
        floor: 18_000,
        earth: Orbit {
            radius: 20_000.0,
            axis: Vec3::Y,
            period: 12 * day,
            phase: 0.0,
        },
        bubble: 6400.0,
    });
    let moon = &mut solar.planets[0];
    moon.orbit = Orbit {
        radius: 5200.0,
        axis: Vec3::Y,
        period: 24 * day / 5,
        phase: 0.0,
    };
    moon.spin = moon.orbit.period;
    let far = &mut solar.planets[1];
    far.around = Around::Sun;
    far.orbit = Orbit {
        radius: 12_000.0,
        axis: Vec3::new(0.05, 1.0, -0.03).normalize(),
        period: 134_000,
        phase: 0.2,
    };
    far.spin = day;
    solar
}

/// `test_system` in a round world: the Earth and the moon of sheets.
#[doc(hidden)]
pub fn round_test_system() -> Solar {
    let mut solar = test_system();
    solar.land = Some(Sheets::earth());
    let ground = Sheets {
        side: 320,
        pitch: 576,
        middle: IVec2::ZERO,
        sea: 2700,
        bottom: 2560,
        top: 2912,
        corner: 5.0,
    };
    let moon = &mut solar.planets[0];
    moon.sheets = Some(ground);
    moon.body.half = ground.radius() as f32;
    solar
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_DAY: f64 = crate::DAY_DURATION_IN_TICKS as f64;

    fn solar() -> Solar {
        test_system()
    }

    /// Where `at` is in space, exactly.
    fn in_space(solar: &Solar, at: Vec3, time: f64, anchor: IVec2) -> Vec3 {
        solar.view(at, time, anchor).at
    }

    #[test]
    fn a_system_whose_frames_meet_is_refused() {
        assert_eq!(solar().check(), Ok(()));
        let refused = |change: fn(&mut Solar)| {
            let mut changed = solar();
            change(&mut changed);
            changed.check().is_err()
        };
        assert!(refused(|solar| solar.planets[1].body.centre.y = 4700));
        assert!(refused(
            |solar| solar.planets[1].body.centre = solar.planets[0].body.centre
        ));
        assert!(refused(|solar| solar.planets[0].orbit.radius = 1700.0));
        assert!(refused(|solar| solar.planets[0].orbit.radius = 7500.0));
        assert!(refused(|solar| solar.planets[0].orbit.period = 0));
        assert!(refused(|solar| solar.planets[0].orbit.radius = f32::NAN));
        assert!(refused(|solar| solar.floor = 9000));
    }

    #[test]
    fn a_crossing_leads_to_the_same_place_of_space_and_is_not_undone_at_once() {
        let solar = solar();
        let time = 7_300.25;
        let moon = solar.planets[0].clone();
        let around = |distance: f32| moon.body.middle() + Vec3::new(0.6, 0.0, 0.8) * distance;
        let toward =
            |distance: f32| solar.place(&moon, time) + Vec3::new(0.48, -0.6, 0.64) * distance;
        for at in [
            Vec3::new(700.0, 1620.0, -900.0),
            around(moon.domain() + 20.0),
            toward(moon.domain() - 2.0),
            solar.centre + Vec3::new(0.6, 0.8, 0.0) * (solar.shell() - 2.0),
            solar.centre + Vec3::new(0.0, -0.8, 0.6) * (solar.shell() - 2.0),
        ] {
            let mut anchor = IVec2::ZERO;
            let crossing = solar
                .crossing(at, time, true, &mut anchor)
                .unwrap_or_else(|| panic!("{at} stays"));
            let after = crossing.point(at);
            assert_ne!(solar.frame_of(at), solar.frame_of(after), "{at}");
            let (before_there, after_there) = (
                in_space(&solar, at, time, anchor),
                in_space(&solar, after, time, anchor),
            );
            assert!(
                before_there.distance(after_there) < 5.0,
                "{at}: {before_there} then {after_there}"
            );
            let again = solar.crossing(after, time, true, &mut anchor);
            assert_eq!(again, None, "{at} comes back at once");
        }
    }

    #[test]
    fn the_round_worlds_are_left_and_come_to_at_the_same_place_of_their_ground() {
        let solar = round_test_system();
        assert_eq!(solar.check(), Ok(()));
        let time = 7_300.25;
        let moon = &solar.planets[0];
        let star = Vec3::new(0.3, 0.9, -0.2).normalize();
        let way = |x: f32, y: f32, z: f32| Vec3::new(x, y, z).normalize();
        let (earth, pale) = (solar.centre, solar.place(moon, time));
        // just under the ceiling of a round world, from its middle
        let under = |sheets: &Sheets, radius: f32, ceiling: f32, way: Vec3| {
            let column = off_ball(sheets, radius, way * radius);
            on_ball(sheets, radius, column.with_y(ceiling - 2.0)).0
        };
        let land = |way: Vec3| {
            let sheets = solar.land.as_ref().unwrap();
            earth + under(sheets, solar.earth, solar.ceiling as f32, way)
        };
        let sheets = moon.sheets.as_ref().unwrap();
        for at in [
            Vec3::new(3000.0, 1620.0, -2500.0),
            Vec3::new(10_240.0, 1617.0, -3000.0),
            land(way(0.6, -0.8, 0.1)),
            land(way(-0.2, 0.1, -0.9)),
            Vec3::new(40.0, 2881.0, 100.0),
            Vec3::new(576.0, 2881.0, 620.0),
            pale + under(
                sheets,
                moon.body.half,
                moon.ceiling(sheets),
                way(0.1, -0.9, 0.5),
            ),
        ] {
            let mut anchor = IVec2::ZERO;
            let crossing = solar
                .crossing(at, time, true, &mut anchor)
                .unwrap_or_else(|| panic!("{at} stays"));
            let after = crossing.point(at);
            assert_ne!(solar.frame_of(at), solar.frame_of(after), "{at}");
            let (before, there) = (
                solar.view(at, time, anchor),
                solar.view(after, time, anchor),
            );
            assert!(before.at.distance(there.at) < 1.0, "{at} {after}");
            let seen = crossing.turn * before.direction(star);
            assert!(seen.distance(there.direction(star)) < 1e-2, "{at}");
            assert_eq!(solar.crossing(after, time, true, &mut anchor), None, "{at}");
            let told = solar.crossing_between(at, after, time, true).expect("told");
            assert!(told.point(at).distance(after) < 4.0, "{at}");
            assert!(told.turn.angle_between(crossing.turn) < 1e-2, "{at}");
            assert!(told.boost.distance(crossing.boost) < 1e-2, "{at}");
        }
    }

    #[test]
    fn the_moon_of_sheets_pulls_down_everywhere_on_its_ground() {
        let solar = round_test_system();
        let sheets = solar.planets[0].sheets.unwrap();
        for face in 0..6 {
            let at = |aside: f32, high: f32| {
                let centre = sheets.centre(face).as_vec2();
                Vec3::new(centre.x + aside, sheets.sea as f32 + high, centre.y - aside)
            };
            let weight = |at: Vec3| {
                let pull = solar.planets[0].sheets_pull(at).expect("pulled");
                assert_eq!(pull.gravity, Gravity::Down);
                pull.weight
            };
            let ground = weight(at(0.0, 2.0));
            assert_eq!(weight(at(155.0, 20.0)), ground);
            assert!(weight(at(0.0, 120.0)) < ground);
        }
    }

    #[test]
    fn the_stars_stand_still_through_every_crossing() {
        let solar = solar();
        let mut anchor = IVec2::ZERO;
        let star = Vec3::new(0.3, 0.9, -0.2).normalize();
        for at in [
            Vec3::new(-900.0, 1620.0, 400.0),
            solar.centre + Vec3::new(1.0, -0.3, 0.4).normalize() * (solar.shell() - 1.0),
        ] {
            let crossing = solar.crossing(at, 0.0, true, &mut anchor).expect("crosses");
            let before = solar.view(at, 0.0, anchor).direction(star);
            let after = solar.view(crossing.point(at), 0.0, anchor).direction(star);
            // what turned with the traveller sees it at the same place
            assert!((crossing.turn * before).distance(after) < 0.01, "{at}");
        }
    }

    #[test]
    fn the_land_left_straight_up_is_the_land_one_comes_back_to() {
        let solar = solar();
        for column in [
            Vec2::new(12.0, -40.0),
            Vec2::new(900.0, 1000.0),
            Vec2::new(-20_300.0, 9_700.0),
        ] {
            let mut anchor = IVec2::ZERO;
            let up = Vec3::new(column.x, 1617.0, column.y);
            let out = solar.crossing(up, 0.0, true, &mut anchor).unwrap();
            let out = out.point(up);
            let down = out - (out - solar.centre).normalize() * 40.0;
            let back = solar.crossing(down, 0.0, true, &mut anchor).unwrap();
            let back = back.point(down);
            let back = Vec2::new(back.x, back.z);
            assert!(back.distance(column) < 1.0, "{column} then {back}");
        }
    }

    /// The bug caught: the sky jumping as one leaves the Earth far from where it took off, its
    /// Earth wrapped anew from the land under it there.
    #[test]
    fn the_sky_goes_on_turning_smoothly_from_the_ground_to_the_open_space() {
        let solar = solar();
        let star = Vec3::new(0.4, 0.2, 0.7).normalize();
        let mut anchor = IVec2::ZERO;
        let mut at = Vec3::new(900.0, 70.0, 300.0);
        let mut seen = solar.view(at, 0.0, anchor).direction(star);
        loop {
            // it goes 3000 blocks aside as it climbs
            at += Vec3::new(2.0, 1.0, 0.0);
            let crossing = solar.crossing(at, 0.0, true, &mut anchor);
            let now = solar.view(at, 0.0, anchor).direction(star);
            assert!(now.distance(seen) < 0.02, "the sky jumps at {at}");
            seen = now;
            let Some(crossing) = crossing else { continue };
            let after = solar.view(crossing.point(at), 0.0, anchor).direction(star);
            assert!((crossing.turn * now).distance(after) < 0.01);
            break;
        }
    }

    #[test]
    fn a_crossing_is_found_again_from_where_it_led() {
        let solar = solar();
        let time = 7_300.25;
        let moon = solar.planets[0].clone();
        let out = Vec3::new(0.48, -0.6, 0.64);
        for at in [
            Vec3::new(700.0, 1620.0, -900.0),
            moon.body.middle() + out * (moon.domain() + 20.0),
            solar.place(&moon, time) + out * (moon.domain() - 2.0),
            solar.centre + out * (solar.shell() - 2.0),
        ] {
            let mut anchor = IVec2::ZERO;
            let made = solar.crossing(at, time, true, &mut anchor).unwrap();
            let after = made.point(at);
            let found = solar.crossing_between(at, after, time, true);
            let found = found.unwrap_or_else(|| panic!("{at} not found"));
            let beside = at + Vec3::new(3.0, -2.0, 4.0);
            assert!(found.point(beside).distance(made.point(beside)) < 5.0);
            assert!(found.turn.angle_between(made.turn) < 0.01, "{at}");
            assert!(found.boost.distance(made.boost) < 0.01, "{at}");
            let back = found.inverse();
            assert!(back.point(found.point(beside)).distance(beside) < 0.01);
            let going = Vec3::new(30.0, -8.0, 12.0);
            assert!(back.velocity(found.velocity(going)).distance(going) < 0.01);
            // a teleport is none
            let middle = match solar.frame_of(after) {
                Frame::Space => solar.centre,
                _ => after + Vec3::Y,
            };
            let away = after + (after - middle).normalize() * 500.0;
            assert_eq!(solar.crossing_between(away, at, time, true), None);
        }
    }

    #[test]
    fn past_the_edge_one_is_brought_back_without_being_thrown() {
        let solar = solar();
        let mut at = solar.centre + Vec3::X * (solar.edge - 10.0);
        let mut velocity = Vec3::X * SPACE_SPEED;
        let delta = 1.0 / 60.0;
        let mut farthest: f32 = 0.0;
        for _ in 0..60 * 120 {
            velocity += solar.push_back(at, velocity) * delta;
            at += velocity * delta;
            farthest = farthest.max(at.distance(solar.centre));
        }
        assert!(farthest < solar.edge + 600.0, "as far as {farthest}");
        assert!(at.distance(solar.centre) < solar.edge);
        assert!(velocity.length() < 30.0, "thrown back at {velocity}");
    }

    #[test]
    fn the_clock_of_the_planets_is_the_worlds_and_goes_between_its_ticks() {
        // the world tick 500 ran at the real-time tick 3000
        let clock = PlanetClock::running(500, 3000);
        assert_eq!(clock.at(3000.0), 500.0);
        assert_eq!(clock.at(3003.0), 501.0);
        assert!((clock.at(3001.5) - 500.5).abs() < 1e-9);
        assert_eq!(clock, PlanetClock::running(501, 3003), "it does not change");
        assert_eq!(PlanetClock::Still(77).at(9.0), 77.0);
    }

    #[test]
    fn falling_toward_the_earth_from_any_side_is_falling_down() {
        let solar = solar();
        let mut anchor = IVec2::new(2, -1);
        for way in [Vec3::Y, Vec3::X, Vec3::NEG_Z, Vec3::new(0.2, -0.9, 0.3)] {
            let way = way.normalize();
            let at = solar.centre + way * (solar.shell() - 1.0);
            let crossing = solar.crossing(at, 0.0, true, &mut anchor).unwrap();
            let fall = crossing.velocity(-way * 50.0);
            assert!(fall.distance(Vec3::NEG_Y * 50.0) < 0.1, "{way}: {fall}");
        }
    }

    #[test]
    fn one_who_lands_on_a_moving_planet_goes_along_with_it() {
        let solar = solar();
        let time = 31_000.5;
        let moon = &solar.planets[0];
        let mut anchor = IVec2::ZERO;
        let still = solar.place(moon, time) + Vec3::X * (moon.domain() - 1.0);
        let crossing = solar.crossing(still, time, true, &mut anchor).unwrap();
        let orbital = moon.orbit.velocity(time);
        assert!(orbital.length() > 5.0);
        assert!(crossing.velocity(orbital).length() < 0.01, "at rest on it");
        // the velocity is the way it goes
        let second = TICKS_PER_SECOND as f64;
        let moved = solar.place(moon, time + second * 0.5) - solar.place(moon, time - second * 0.5);
        assert!(moved.distance(orbital) < 0.1, "{moved} for {orbital}");
        // in a world whose day stands still, it does not move
        let crossing = solar.crossing(still, time, false, &mut anchor).unwrap();
        assert_eq!(crossing.boost, Vec3::ZERO);
    }

    #[test]
    fn the_moon_is_full_on_the_first_day_and_new_halfway_through_its_days() {
        let orbit = moon_orbit(5200.0, 8);
        let sun = |time: f64| {
            let turns = (time / ONE_DAY).fract() as f32;
            Quat::from_axis_angle(sky_axis(), turns * TAU)
                * Quat::from_rotation_arc(Vec3::X, sky_axis())
                * Vec3::Z
        };
        let facing = |time: f64| orbit.at(time).normalize().dot(sun(time));
        assert!(facing(0.0) < -0.999, "full");
        assert!(facing(4.0 * ONE_DAY) > 0.999, "new");
        assert!(facing(8.0 * ONE_DAY) < -0.999, "full again");
    }

    #[test]
    fn from_the_ground_everybody_sees_the_same_sky() {
        let solar = solar();
        let here = solar.view(Vec3::new(0.0, 70.0, 0.0), 0.0, IVec2::ZERO);
        let there = solar.view(Vec3::new(40_000.0, 70.0, -900.0), 0.0, IVec2::ZERO);
        assert_eq!(here, there);
    }

    #[test]
    fn a_ship_waits_for_the_chunks_of_the_asteroids_and_of_the_planets_only() {
        let solar = solar();
        let chunk = |at: Vec3| (at / CHUNK_SIZE as f32).floor().as_ivec3();
        let open = |at: Vec3| solar.is_open(chunk(at));
        let moon = solar.planets[0].body.middle();
        assert!(open(solar.centre + Vec3::X * 3300.0));
        assert!(!open(solar.centre + Vec3::X * 4100.0), "in the ring");
        assert!(!open(moon + Vec3::X * 190.0), "its ground");
        assert!(open(moon + Vec3::X * 300.0));
        assert!(!open(Vec3::new(0.0, 100.0, 0.0)), "the world");
        // and never goes fast there
        let slow = 60.0;
        assert_eq!(solar.speed_limit(moon + Vec3::X * 200.0, slow, 0.0), slow);
        assert_eq!(
            solar.speed_limit(solar.centre + Vec3::X * 4100.0, slow, 0.0),
            slow
        );
        assert!(solar.speed_limit(solar.centre + Vec3::X * 3300.0, slow, 0.0) > slow);
    }

    /// `sunny_test_system`, its Earth and its moon flat and round or of sheets.
    fn sunny_systems() -> [Solar; 2] {
        let flat = sunny_test_system();
        let mut round = round_test_system();
        round.sun = flat.sun;
        for (planet, sunny) in round.planets.iter_mut().zip(&flat.planets) {
            (planet.orbit, planet.around, planet.spin) = (sunny.orbit, sunny.around, sunny.spin);
        }
        [flat, round]
    }

    /// Points of the map about to leave their frame at `time`, each way there is.
    fn leaving(solar: &Solar, time: f64) -> Vec<Vec3> {
        let sun = solar.sun.unwrap();
        let way = |x: f32, y: f32, z: f32| Vec3::new(x, y, z).normalize();
        let mut at = vec![Vec3::new(700.0, 1620.0, -900.0)];
        for out in [
            way(0.6, 0.1, -0.7),
            way(-0.4, 0.9, 0.2),
            way(0.1, -0.5, 0.8),
        ] {
            // just under the ceiling of the world
            let ground = out * solar.earth;
            let under = match &solar.land {
                Some(land) => {
                    let column = off_ball(land, solar.earth, ground);
                    let ceiling = solar.ceiling as f32 - 2.0;
                    on_ball(land, solar.earth, column.with_y(ceiling)).0
                }
                None => out * (solar.shell() - 2.0),
            };
            at.push(solar.centre + solar.earth_turn(time) * under);
            at.push(solar.centre + out * (sun.bubble + 3.0));
            let helio = |place: Vec3| solar.about_the_sun(&sun, place, time).1;
            at.push(helio(solar.centre + out * (sun.bubble - HYSTERESIS - 3.0)));
            for planet in &solar.planets {
                let place = solar.place(planet, time) + out * (planet.body.half + 20.0);
                at.push(match planet.around {
                    Around::Earth => place,
                    Around::Sun => helio(place),
                });
                match &planet.sheets {
                    Some(sheets) => {
                        let column = off_ball(sheets, planet.body.half, out * planet.body.half);
                        at.push(column.with_y(planet.ceiling(sheets) + 20.0));
                    }
                    None => at.push(planet.body.middle() + out * (planet.domain() + 20.0)),
                }
            }
        }
        at
    }

    /// The bugs caught: a ship thrown aside, turned about or carried elsewhere as it leaves a
    /// body that turns and goes; or whose crossing the client finds otherwise than the server.
    #[test]
    fn around_the_sun_a_crossing_keeps_the_place_the_sky_and_the_motion() {
        for solar in sunny_systems() {
            assert_eq!(solar.check(), Ok(()));
            let time = 91_700.25;
            let star = Vec3::new(0.3, 0.9, -0.2).normalize();
            for at in leaving(&solar, time) {
                let mut anchor = IVec2::ZERO;
                let crossing = solar
                    .crossing(at, time, true, &mut anchor)
                    .unwrap_or_else(|| panic!("{at} stays"));
                let after = crossing.point(at);
                let (left, come) = (solar.frame_of(at), solar.frame_of(after));
                assert_ne!(left, come, "{at}");
                let was = solar.view_whole(left, at, time);
                let is = solar.view_whole(come, after, time);
                // (the flat land is let go of at its ceiling)
                assert!(was.at.distance(is.at) < 5.0, "{left:?} {come:?} {at}");
                let seen = crossing.turn * was.direction(star);
                assert!(
                    seen.distance(is.direction(star)) < 0.01,
                    "{left:?} {come:?}"
                );
                assert_eq!(solar.crossing(after, time, true, &mut anchor), None);
                // what is still where it was goes on as it did: seen a moment later
                let second = 0.5 * TICKS_PER_SECOND as f64;
                let place = |time: f64| solar.view_whole(left, at, time).at;
                let goes = place(time + second) - place(time - second);
                let turned = is.turn * crossing.velocity(Vec3::ZERO)
                    + solar.stance(come, time, true).velocity(is.at);
                assert!(
                    goes.distance(turned) < 0.15,
                    "{left:?} {come:?}: {goes} {turned}"
                );
                let told = solar.crossing_between(at, after, time, true).expect("told");
                assert!(told.point(at).distance(after) < 5.0, "{left:?} {come:?}");
                assert!(told.turn.angle_between(crossing.turn) < 0.01);
                assert!(told.boost.distance(crossing.boost) < 0.05);
            }
        }
    }

    /// The bug caught: the hours of the day, the crops, the beds and the monsters out of step with
    /// the sun one sees, in a world whose sun became a body.
    #[test]
    fn from_the_ground_the_sun_and_the_moon_go_over_as_without_a_body() {
        let before = {
            let mut solar = test_system();
            solar.planets[0].orbit = moon_orbit(5200.0, 8);
            solar
        };
        let after = sunny_test_system();
        for hour in 0..24 * 12 {
            let time = f64::from(hour) * ONE_DAY / 24.0 + 0.5;
            let ground = Vec3::new(0.0, 70.0, 0.0);
            let seen = |solar: &Solar| {
                let view = solar.view(ground, time, IVec2::ZERO);
                let moon = solar.place(&solar.planets[0], time) - solar.centre;
                (
                    view.direction(solar.sun_way(solar.centre, time)),
                    view.direction(moon.normalize()),
                )
            };
            let ((sun, moon), (same_sun, same_moon)) = (seen(&before), seen(&after));
            assert!(sun.angle_between(same_sun) < 0.01, "{sun} {same_sun}");
            assert!(moon.angle_between(same_moon) < 0.01, "{moon} {same_moon}");
        }
    }

    #[test]
    fn the_moon_always_shows_the_earth_the_same_side_and_the_earth_stands_over_its_top() {
        let solar = sunny_test_system();
        let moon = &solar.planets[0];
        let top = moon.body.middle() + Vec3::Y * moon.body.half;
        let earth = |time: f64| {
            let view = solar.view(top, time, IVec2::ZERO);
            view.direction((solar.centre - solar.place(moon, time)).normalize())
        };
        let first = earth(0.0);
        assert!(first.y > 0.5, "up in its sky: {first}");
        for part in 1..40 {
            let time = moon.orbit.period as f64 * f64::from(part) / 13.0;
            assert!(earth(time).angle_between(first) < 0.01);
        }
    }

    #[test]
    fn the_sun_gives_less_light_from_farther_and_none_behind_a_planet() {
        let solar = sunny_test_system();
        let time = 40_000.0;
        let sun = solar.sun_place(time).unwrap();
        let far = &solar.planets[1];
        let planet = solar.place(far, time);
        let out = (planet - sun).normalize();
        let by_day = solar.sunlight(planet - out * (far.body.half + 2.0), time);
        let by_night = solar.sunlight(planet + out * (far.body.half + 2.0), time);
        assert!(by_day > 1.0 && by_night == 0.0, "{by_day} {by_night}");
        assert!(solar.sunlight(sun + out * 25_000.0 + Vec3::Y * 3000.0, time) < 1.0);
        // and the space around it is only hot near it
        let centre = solar.sun.unwrap().centre;
        let heat = |distance: f32| solar.heat_at(centre + Vec3::Z * distance, time);
        assert_eq!(heat(9000.0), 0.0);
        assert!(heat(2500.0) > heat(4000.0) && heat(4000.0) > 0.0);
    }

    /// The bug caught: a ship at its cruise speed that meets a planet's frame faster than its
    /// chunks load, or that is braked at once there.
    #[test]
    fn one_who_cruises_is_slowed_down_before_the_planet_it_goes_to() {
        let solar = sunny_test_system();
        let sun = solar.sun.unwrap();
        let time = 40_000.0;
        let far = &solar.planets[1];
        let planet = solar.about_the_sun(&sun, solar.place(far, time), time).1;
        let way = Vec3::new(0.4, 0.2, 0.8).normalize();
        let mut at = planet - way * 6000.0;
        let mut velocity = way * 10.0;
        let (slow, delta) = (60.0, 1.0 / 60.0);
        let mut fastest = 0f32;
        while at.distance(planet) > far.domain() {
            let before = velocity.length();
            let pushes = before < solar.speed_limit(at, slow, time);
            let push = way * if pushes { 30.0 } else { 0.0 };
            velocity = solar.eased(at, velocity + push * delta, slow, delta, time);
            assert!(velocity.length() - before > -EASING * delta * 1.1);
            fastest = fastest.max(velocity.length());
            at += velocity * delta;
        }
        assert!(fastest > 2.0 * SPACE_SPEED, "{fastest}");
        assert!(velocity.length() < SPACE_SPEED * 1.05, "{velocity}");
    }

    #[test]
    fn past_the_edge_of_the_space_of_the_sun_one_is_brought_back() {
        let solar = sunny_test_system();
        let sun = solar.sun.unwrap();
        for way in [Vec3::X, Vec3::Y, Vec3::NEG_Y] {
            let room = if way == Vec3::X {
                sun.edge
            } else {
                sun.depth()
            };
            let mut at = sun.centre + way * (room - 2500.0);
            let mut velocity = way * CRUISE_SPEED;
            let delta = 1.0 / 60.0;
            for _ in 0..60 * 60 {
                velocity += solar.push_back(at, velocity) * delta;
                velocity = solar.eased(at, velocity, 60.0, delta, 0.0);
                at += velocity * delta;
                assert!(at.abs().max_element() < 32_768.0, "{at}");
                assert_eq!(solar.frame_of(at), Frame::Sun);
            }
            assert!(velocity.dot(way) < 0.0, "back: {velocity}");
        }
    }
}
