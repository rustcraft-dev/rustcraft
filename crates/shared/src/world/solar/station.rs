//! The orbital stations (`docs/rfcs/orbital-stations.md`): planets without ground. A station's
//! blocks lie in an **alcove**, a fixed box of the map between the Earth's ceiling and the open
//! space, and its frame (`Frame::Station`) goes on an orbit around the Earth. One comes into it
//! from the open space as one lands on a moving moon: a crossing that keeps the place in space
//! and the motion seen from there.
//!
//! The Earth pulls nothing in the open space, so a station's orbit is written, not simulated: a
//! circle through the place it was founded at (`OrbitKind::Low`, `OrbitKind::Polar`), or the turn
//! of the Earth, over the same place of its ground (`OrbitKind::Fixed`). Its axes are those of
//! space: its frame only moves, and never turns.

use std::f32::consts::TAU;

use bevy::math::{IVec2, IVec3, Quat, Vec3};
use serde::{Deserialize, Serialize};

use super::{Frame, Orbit, Solar, Stance, FLOOR_MARGIN, SLACK};

/// Half the side of the cube one may build in around the middle of an alcove, in blocks.
pub const STATION_BUILD: i32 = 256;
/// The radius of the ball around the middle of an alcove where one comes into its frame from
/// space: it holds the cube one builds in.
pub const STATION_DOMAIN: f32 = 450.0;
/// The step between the middles of two alcoves along x and along z.
pub const ALCOVE_PITCH: i32 = 1040;
/// The height of the middles of the alcoves.
pub const ALCOVE_HEIGHT: i32 = 3500;
/// How many alcoves lie on each side of the one over the origin, along x and along z.
pub const ALCOVE_CELLS: i32 = 12;
/// How high over the ball of the Earth its ground may rise, seen from space: a station's domain
/// keeps over it.
const GROUND_CLEARANCE: f32 = 300.0;
/// The radius of the orbit whose period is a sidereal day (`Solar::station_period`).
const SIDEREAL_RADIUS: f32 = 3000.0;

/// How a station goes around the Earth.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// On a circle around the middle of the Earth.
    Circle(Orbit),
    /// Turning with the Earth, over the same place of its ground: `from` its middle, in the axes
    /// of its ground. Still where the Earth does not turn (no sun).
    Fixed { from: Vec3 },
}

/// The orbits a station may be founded on.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OrbitKind {
    /// The circle through its place the least leant on the Earth's equator, going the way the
    /// Earth turns.
    Low,
    /// The circle through its place and the Earth's poles.
    Polar,
    /// Over the same place of the ground, at its height.
    Fixed,
}

/// A station: its blocks in its alcove, its frame on its orbit.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Station {
    /// Stable, never given again in a world.
    pub id: u32,
    pub name: String,
    /// Its cell of the grid of the alcoves (`alcove_cell`).
    pub alcove: IVec2,
    pub motion: Motion,
    /// The world tick it was founded at.
    pub founded: u64,
}

/// Why a station cannot be founded at a place.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The world has no solar system.
    NoSystem,
    /// The place is not in the open space of the Earth.
    NotInOpenSpace,
    /// Its domain would reach the ground of the Earth.
    TooLow,
    /// Its domain would reach the belt, a planet or the edge of the open space.
    TooHigh,
    /// Every alcove is taken.
    NoAlcove,
}

/// The block at the middle of the alcove `alcove`.
pub fn alcove_cell(alcove: IVec2) -> IVec3 {
    IVec3::new(
        alcove.x * ALCOVE_PITCH,
        ALCOVE_HEIGHT,
        alcove.y * ALCOVE_PITCH,
    )
}

/// The middle of the alcove `alcove`: that of its middle block.
pub fn alcove_middle(alcove: IVec2) -> Vec3 {
    alcove_cell(alcove).as_vec3() + 0.5
}

/// The cells of the cube one may build in in the alcove `alcove`, lowest and highest, both
/// included.
pub fn build_cube(alcove: IVec2) -> (IVec3, IVec3) {
    let middle = alcove_cell(alcove);
    (middle - STATION_BUILD, middle + (STATION_BUILD - 1))
}

/// The box of the map that is the frame of the alcove `alcove`: as far as its domain, and
/// `SLACK` past it, so that a crossing late by a tick is still that of its station.
fn alcove_box(alcove: IVec2) -> (Vec3, Vec3) {
    let (middle, reach) = (alcove_middle(alcove), STATION_DOMAIN + SLACK);
    (middle - reach, middle + reach)
}

/// Every alcove of the grid, the nearest to the one over the origin first, then by x and z.
pub fn alcoves() -> impl Iterator<Item = IVec2> {
    let side = -ALCOVE_CELLS..=ALCOVE_CELLS;
    let mut all: Vec<IVec2> = side
        .clone()
        .flat_map(|x| side.clone().map(move |z| IVec2::new(x, z)))
        .collect();
    all.sort_by_key(|cell| (cell.length_squared(), cell.x, cell.y));
    all.into_iter()
}

impl Station {
    /// The middle of its alcove.
    pub fn middle(&self) -> Vec3 {
        alcove_middle(self.alcove)
    }

    /// Whether the point `at` of the map is in the box of its alcove.
    pub(super) fn holds(&self, at: Vec3) -> bool {
        let (low, high) = alcove_box(self.alcove);
        at.cmpge(low).all() && at.cmplt(high).all()
    }

    /// Whether its numbers are numbers and its alcove is on the grid.
    pub fn is_sound(&self) -> bool {
        let on_grid = self.alcove.abs().max_element() <= ALCOVE_CELLS;
        let motion = match self.motion {
            Motion::Circle(orbit) => {
                orbit.period >= 1
                    && orbit.radius.is_finite()
                    && orbit.phase.is_finite()
                    && orbit.axis.is_normalized()
            }
            Motion::Fixed { from } => from.is_finite(),
        };
        on_grid && motion
    }
}

impl Solar {
    /// The station of `frame`, if it is one's.
    pub fn station(&self, frame: Frame) -> Option<&Station> {
        match frame {
            Frame::Station(rank) => self.stations.get(rank),
            _ => None,
        }
    }

    /// The middle of the alcove of `station` at `time`, in the coordinates of the open space of
    /// the Earth.
    pub fn station_place(&self, station: &Station, time: f64) -> Vec3 {
        match station.motion {
            Motion::Circle(orbit) => self.centre + orbit.at(time),
            Motion::Fixed { from } => self.centre + self.earth_turn(time) * from,
        }
    }

    /// How the frame of `station` is at `time`: at its place, going on its orbit, never turned.
    pub(super) fn station_stance(&self, station: &Station, time: f64) -> Stance {
        let at = self.station_place(station, time);
        let goes = match station.motion {
            Motion::Circle(orbit) => orbit.velocity(time),
            Motion::Fixed { .. } => {
                let earth = self.stance(Frame::Earth, time, true);
                earth.velocity(at)
            }
        };
        Stance {
            at,
            turn: Quat::IDENTITY,
            goes,
            spin: Vec3::ZERO,
        }
    }

    /// The radii of the orbits a station may go on, from the middle of the Earth: its domain
    /// clear of the ground of the Earth, of the belt, of the planets that go around the Earth
    /// and of the edge of the open space, and its middle out of the frame of the Earth (which
    /// reaches farther than that ground around a flat Earth). The lowest over the highest where
    /// none is.
    pub fn station_radii(&self) -> (f32, f32) {
        let lowest =
            (self.earth + GROUND_CLEARANCE + STATION_DOMAIN).max(self.shell() + super::HYSTERESIS);
        let edge = self.sun.map_or(self.edge, |sun| sun.bubble);
        let under = self.centre.y - self.floor as f32 - FLOOR_MARGIN;
        let belt = self.belt.map(|belt| belt.inner);
        let planets = self
            .planets
            .iter()
            .filter(|planet| planet.around == super::Around::Earth)
            .map(|planet| planet.orbit.radius - planet.domain());
        let highest = planets
            .chain(belt)
            .chain([edge, under])
            .fold(f32::MAX, f32::min);
        (lowest, highest - STATION_DOMAIN)
    }

    /// Whether the alcove `alcove` may hold a station: on the grid, between the ceiling of the
    /// Earth and the open space, and meeting the home of no planet.
    pub fn alcove_fits(&self, alcove: IVec2) -> bool {
        if alcove.abs().max_element() > ALCOVE_CELLS {
            return false;
        }
        let (low, high) = alcove_box(alcove);
        let between = low.y > self.ceiling as f32 + super::HYSTERESIS && high.y < self.floor as f32;
        between
            && self.planets.iter().all(|planet| {
                let (home_low, home_high) = planet.home_box();
                !(low.cmple(home_high).all() && home_low.cmple(high).all())
            })
    }

    /// The free alcove nearest to the one over the origin, if one is.
    pub fn free_alcove(&self) -> Option<IVec2> {
        alcoves().find(|alcove| {
            self.alcove_fits(*alcove) && self.stations.iter().all(|s| s.alcove != *alcove)
        })
    }

    /// The ticks of a turn of the Earth among the stars: those of a day and of its year together,
    /// a day where it goes around no sun.
    pub fn sidereal_day(&self) -> f64 {
        let day = crate::DAY_DURATION_IN_TICKS as f64;
        match self.sun {
            Some(sun) => {
                let year = sun.earth.period as f64;
                day * year / (day + year)
            }
            None => day,
        }
    }

    /// The ticks of a turn of a station on a circle of `radius`: a sidereal day at 3 000 blocks,
    /// longer higher, as the third law of Kepler has it.
    pub fn station_period(&self, radius: f32) -> i64 {
        let ratio = f64::from(radius / SIDEREAL_RADIUS);
        ((self.sidereal_day() * ratio.powf(1.5)).round() as i64).max(1)
    }

    /// The way the Earth turns about, in the axes of space: up where it does not turn.
    fn earth_axis(&self) -> Vec3 {
        self.sun.map_or(Vec3::Y, |sun| sun.earth.axis)
    }

    /// The motion of a station of `kind` that is at `place` in space at `time`.
    pub fn station_motion(&self, kind: OrbitKind, place: Vec3, time: f64) -> Motion {
        let out = place - self.centre;
        let way = out.normalize_or(Vec3::Y);
        let poles = self.earth_axis();
        let axis = match kind {
            OrbitKind::Fixed => {
                return Motion::Fixed {
                    from: self.earth_turn(time).inverse() * out,
                }
            }
            OrbitKind::Low => {
                let east = poles
                    .cross(way)
                    .try_normalize()
                    .unwrap_or_else(|| way.any_orthonormal_vector());
                way.cross(east)
            }
            // going north
            OrbitKind::Polar => way
                .cross(poles)
                .try_normalize()
                .unwrap_or_else(|| way.any_orthonormal_vector()),
        };
        Motion::Circle(circle_through(
            out,
            axis.normalize(),
            self.station_period(out.length()),
            time,
        ))
    }

    /// The station `id` named `name`, of `kind`, founded at the point `at` of the map at `time`
    /// (the world tick `founded`), in the free alcove nearest to the origin: refused out of the
    /// open space, or out of `station_radii`.
    pub fn found_station(
        &self,
        (id, name): (u32, &str),
        kind: OrbitKind,
        at: Vec3,
        (time, founded): (f64, u64),
    ) -> Result<Station, Refusal> {
        if self.frame_of(at) != Frame::Space {
            return Err(Refusal::NotInOpenSpace);
        }
        let place = self.view(at, time, IVec2::ZERO).at;
        let radius = place.distance(self.centre);
        let (lowest, highest) = self.station_radii();
        if radius < lowest {
            return Err(Refusal::TooLow);
        }
        if radius > highest {
            return Err(Refusal::TooHigh);
        }
        let alcove = self.free_alcove().ok_or(Refusal::NoAlcove)?;
        Ok(Station {
            id,
            name: name.to_string(),
            alcove,
            motion: self.station_motion(kind, place, time),
            founded,
        })
    }
}

/// The circle around the middle of the Earth across `axis` (a unit, across `out`) of `period`
/// ticks, that goes through `out` from that middle at `time`.
fn circle_through(out: Vec3, axis: Vec3, period: i64, time: f64) -> Orbit {
    let radius = out.length();
    // `Orbit::at`: the turn from x to its axis, after one about x from z
    let local = Quat::from_rotation_arc(Vec3::X, axis).inverse() * (out / radius);
    let turns = (-local.y).atan2(local.z) / TAU;
    let gone = (time / period as f64).rem_euclid(1.0) as f32;
    Orbit {
        radius,
        axis,
        period,
        phase: (turns - gone).rem_euclid(1.0),
    }
}

#[cfg(test)]
mod tests;
