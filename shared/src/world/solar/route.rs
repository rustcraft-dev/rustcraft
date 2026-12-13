//! The way from a body to another of a system whose sun is one: both move while a ship flies, so
//! that it heads for where the other will be, and some days that is nearer, or not behind the
//! fire of the sun. All of it told from the middle of the sun, in the axes of space.

use bevy::math::Vec3;

use super::{Around, Solar, CRUISE_EASING, CRUISE_SPEED, SPACE_SPEED};
use crate::TICKS_PER_SECOND;

/// How many times the arrival is told again from the place of the body at the one told before.
const ROUNDS: usize = 8;
/// How far apart the departures looked at are, and how far ahead, in ticks: the planets are as
/// they were, beside one another, before that.
const DEPARTURES: f64 = 600.0;
const AHEAD: f64 = DAYS_AHEAD as f64 * crate::DAY_DURATION_IN_TICKS as f64;
/// That, in days.
pub const DAYS_AHEAD: f32 = 16.0;
/// How much longer than the shortest a flight may take to be worth leaving for.
const WORTH: f64 = 1.12;
/// How far from the sun the way around it goes, in radii of its heat.
const AROUND_IT: f32 = 1.1;

/// A flight in a straight line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Route {
    /// When it leaves and when it comes, in ticks.
    pub leaves: f64,
    pub arrives: f64,
    /// Where it leaves from, and where the body it goes to will be.
    pub from: Vec3,
    pub meets: Vec3,
    /// Whether it stays out of the heat of the sun.
    pub clear: bool,
}

impl Route {
    pub fn seconds(&self) -> f64 {
        (self.arrives - self.leaves) / TICKS_PER_SECOND as f64
    }
}

/// How long a ship takes to fly `far` blocks from a body to another, in seconds: it speeds up as
/// it leaves one, and slows down to come to the other.
fn seconds(far: f32) -> f32 {
    let speeding = (CRUISE_SPEED - SPACE_SPEED) / CRUISE_EASING;
    let room = (SPACE_SPEED + CRUISE_SPEED) * speeding;
    if far >= room {
        return 2.0 * speeding + (far - room) / CRUISE_SPEED;
    }
    // half of it speeding up: far / 2 = SPACE_SPEED t + CRUISE_EASING t² / 2
    let half = far.max(0.0) / 2.0;
    let root = (SPACE_SPEED * SPACE_SPEED + 2.0 * CRUISE_EASING * half).sqrt();
    2.0 * (root - SPACE_SPEED) / CRUISE_EASING
}

/// The point the nearest to the sun of the straight way from `from` to `to`, beside it.
fn nearest_to_the_sun(from: Vec3, to: Vec3) -> Vec3 {
    let way = to - from;
    let along = -from.dot(way) / way.length_squared().max(1.0);
    from + way * along.clamp(0.0, 1.0)
}

impl Solar {
    /// Where the planet of rank `rank`, or the Earth, is from the sun at `time`.
    pub fn from_the_sun_at(&self, rank: Option<usize>, time: f64) -> Option<Vec3> {
        let earth = self.sun?.earth.at(time);
        Some(match rank.map(|rank| &self.planets[rank]) {
            None => earth,
            Some(planet) => {
                let orbit = planet.orbit.at(time);
                match planet.around {
                    Around::Sun => orbit,
                    Around::Earth => earth + orbit,
                }
            }
        })
    }

    fn radius_of(&self, rank: Option<usize>) -> f32 {
        rank.map_or(self.earth, |rank| self.planets[rank].body.half)
    }

    /// How long a ship takes from `from` to `meets`, where the body `to` is at `arrives`, in
    /// seconds: the open space of the Earth is crossed at its own speed.
    fn flight(&self, (from, leaves): (Vec3, f64), to: Option<usize>, arrives: f64) -> Option<f32> {
        let bubble = self.sun?.bubble;
        let out = from - self.from_the_sun_at(None, leaves)?;
        let meets = self.from_the_sun_at(to, arrives)?;
        let over = meets - self.from_the_sun_at(None, arrives)?;
        let inside = |from: Vec3| (bubble - from.length()).max(0.0);
        let radius = self.radius_of(to);
        if inside(out) > 0.0 && inside(over) > 0.0 {
            return Some((out.distance(over) - radius).max(0.0) / SPACE_SPEED);
        }
        let far = (from.distance(meets) - radius).max(0.0);
        let slow = (inside(out) + inside(over)).min(far);
        Some(slow / SPACE_SPEED + seconds(far - slow))
    }

    /// The flight from `from`, beside the sun, to the planet of rank `to` or the Earth, leaving
    /// at `leaves`. None where the sun is no body.
    pub fn route(&self, from: Vec3, to: Option<usize>, leaves: f64) -> Option<Route> {
        let sun = self.sun?;
        let mut arrives = leaves;
        for _ in 0..ROUNDS {
            let seconds = self.flight((from, leaves), to, arrives)?;
            arrives = leaves + f64::from(seconds) * TICKS_PER_SECOND as f64;
        }
        let meets = self.from_the_sun_at(to, arrives)?;
        Some(Route {
            leaves,
            arrives,
            from,
            meets,
            clear: nearest_to_the_sun(from, meets).length() > sun.hot_from(),
        })
    }

    /// Where to head for from `from` to go to `to`, both beside the sun, where its heat is on
    /// the way: a point beside it.
    pub fn around_the_heat(&self, from: Vec3, to: Vec3) -> Option<Vec3> {
        let hot = self.sun?.hot_from();
        let nearest = nearest_to_the_sun(from, to);
        // who is in it, or goes there, knows
        if nearest.length() > hot || from.length() < hot || to.length() < hot {
            return None;
        }
        // in the plane of the orbits, where the maps show it, on the side the nearest to the way
        let way = to - from;
        let aside = way
            .cross(Vec3::Y)
            .try_normalize()
            .unwrap_or_else(|| way.any_orthonormal_vector());
        let side = if aside.dot(nearest) < 0.0 { -1.0 } else { 1.0 };
        Some(aside * side * hot * AROUND_IT)
    }

    /// The next good time to leave the body `from` for `to`, from `now` on: the first flight out
    /// of the heat about as short as the shortest of the days ahead.
    pub fn window(&self, from: Option<usize>, to: Option<usize>, now: f64) -> Option<Route> {
        if from == to {
            return None;
        }
        let at = |leaves: f64| self.route(self.from_the_sun_at(from, leaves)?, to, leaves);
        let flights: Vec<Route> = (0..(AHEAD / DEPARTURES) as i32)
            .filter_map(|step| at(now + f64::from(step) * DEPARTURES))
            .filter(|route| route.clear)
            .collect();
        let best = flights
            .iter()
            .map(Route::seconds)
            .fold(f64::INFINITY, f64::min);
        flights
            .into_iter()
            .find(|route| route.seconds() <= best * WORTH)
    }
}

#[cfg(test)]
mod tests {
    use super::super::sunny_test_system;
    use super::*;

    /// The bug caught: a ship sent to where the planet was as it left.
    #[test]
    fn a_route_meets_the_planet_where_it_will_be() {
        let solar = sunny_test_system();
        for now in [0.0, 70_000.0, 250_000.0] {
            let from = solar.from_the_sun_at(None, now).unwrap();
            let route = solar.route(from, Some(1), now).unwrap();
            let there = solar.from_the_sun_at(Some(1), route.arrives).unwrap();
            assert!(route.meets.distance(there) < 1.0);
            let there = solar.from_the_sun_at(Some(1), now).unwrap();
            assert!(route.meets.distance(there) > 100.0, "it did not wait");
        }
    }

    /// The bug caught: a way to the moon told as fast as around the sun.
    #[test]
    fn the_moon_is_flown_to_at_the_speed_of_the_space_of_the_earth() {
        let solar = sunny_test_system();
        let from = solar.from_the_sun_at(None, 0.0).unwrap();
        let route = solar.route(from, Some(0), 0.0).unwrap();
        let far = solar.planets[0].orbit.radius - solar.planets[0].body.half;
        assert!((route.seconds() - f64::from(far / SPACE_SPEED)).abs() < 1.0);
    }

    /// The bug caught: a ship told to go through the fire.
    #[test]
    fn the_way_around_the_sun_stays_out_of_its_heat() {
        let solar = sunny_test_system();
        let hot = solar.sun.unwrap().hot_from();
        let from = Vec3::new(20_000.0, 0.0, 300.0);
        for to in [
            Vec3::new(-12_000.0, 40.0, 0.0),
            Vec3::new(-12_000.0, 0.0, -300.0 * 0.6),
        ] {
            let by = solar.around_the_heat(from, to).expect("a way around");
            for (a, b) in [(from, by), (by, to)] {
                assert!(nearest_to_the_sun(a, b).length() > 0.95 * hot, "{to}");
            }
        }
        let beside = Vec3::new(15_000.0, 0.0, 9000.0);
        assert_eq!(solar.around_the_heat(from, beside), None);
    }

    /// The bug caught: a window through the fire of the sun, or worse than leaving at any time.
    #[test]
    fn a_window_is_ahead_out_of_the_heat_and_shorter_than_most_departures() {
        let solar = sunny_test_system();
        let mut waited = false;
        for now in (0..12).map(|day| f64::from(day) * 24_000.0) {
            let window = solar.window(None, Some(1), now).expect("a window");
            assert!(window.leaves >= now && window.clear);
            let at = |time: f64| {
                let from = solar.from_the_sun_at(None, time).unwrap();
                solar.route(from, Some(1), time).unwrap()
            };
            let longest = (0..200)
                .map(|step| at(now + f64::from(step) * 1200.0).seconds())
                .fold(0.0, f64::max);
            assert!(window.seconds() < longest);
            waited |= window.leaves > now;
        }
        assert!(waited, "some days are better than others");
    }

    #[test]
    fn a_longer_way_takes_longer() {
        let mut last = 0.0;
        for far in [10.0, 500.0, 3800.0, 3900.0, 20_000.0] {
            let now = seconds(far);
            assert!(now > last, "{far}");
            last = now;
        }
    }
}
