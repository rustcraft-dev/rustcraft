//! The time of day of a place of the round Earth (`globe`): each place has its own, the hour of
//! the sun over it, as on the real Earth.
//!
//! The world's clock (`ServerTime`) tells the hour over the middle of the first sheet, where the
//! sky is `solar::sky_turn` of the clock. The Earth turns about `solar::sky_axis`, so a place
//! further east around that axis sees the sun rise sooner: its hour is the clock's turned back
//! by the angle between the two places about the axis. With no tilt of that axis on the Earth's
//! orbit, every place has the same half day of daylight; only the height of the sun changes with
//! the latitude, low near the poles.
//!
//! `local_tick` is the tick of the clock whose hour is that of a place: what every rule that
//! asks whether it is night, or how high the sun is, reads there. A flat world and the places off
//! the Earth (the planets, space) keep the clock's hour.

use std::f64::consts::TAU;

use bevy::math::{DVec3, Vec3};

use super::globe::Sheets;
use super::solar::sky_axis;
use crate::DAY_DURATION_IN_TICKS;

/// The ticks the hour of the place of the ball toward `out` (a unit, from its middle, in the axes
/// of its sheets: `Sheets::out`) is behind the clock's, from half a day ahead to half a day
/// behind: 0 for the places at the longitude of the middle of the first sheet, and for the
/// poles.
pub fn hour_lag_toward(out: DVec3) -> i64 {
    let axis = sky_axis().as_dvec3();
    let across = |way: DVec3| way - axis * way.dot(axis);
    let (top, here) = (across(DVec3::Y), across(out));
    if here.length_squared() < 1e-12 {
        return 0;
    }
    // how far the place is turned from the top about the axis the sky turns around
    let angle = axis.dot(top.cross(here)).atan2(top.dot(here));
    (angle / TAU * DAY_DURATION_IN_TICKS as f64).round() as i64
}

/// `hour_lag_toward` of the column of the map under `at`, on the sheets `land`, past an edge or
/// not.
pub fn hour_lag(land: &Sheets, at: Vec3) -> i64 {
    let at = land.seam(at.x, at.z).map_or(at, |seam| seam.point(at));
    hour_lag_toward(land.out(f64::from(at.x), f64::from(at.z)))
}

/// The tick of the clock whose hour is that of a place `lag` ticks behind it, at the clock's tick
/// `tick`: the days go on counting with the clock, but at its very start.
pub fn local_tick(tick: u64, lag: i64) -> u64 {
    let local = tick as i64 - lag;
    if local >= 0 {
        local as u64
    } else {
        local.rem_euclid(DAY_DURATION_IN_TICKS as i64) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::globe::Sheets;
    use crate::world::hostiles::is_night;
    use crate::world::solar::sky_turn;
    use bevy::math::{DQuat, IVec2};

    /// Columns spread over every sheet of `land`, off its edges.
    fn columns(land: &Sheets) -> Vec<(f64, f64)> {
        let half = f64::from(land.half()) * 0.9;
        (0..6)
            .flat_map(|face| {
                let centre = land.centre(face).as_dvec2();
                (-3..=3).flat_map(move |i| {
                    (-3..=3).map(move |j| {
                        let at = centre + bevy::math::DVec2::new(i as f64, j as f64) * half / 3.0;
                        (at.x, at.y)
                    })
                })
            })
            .collect()
    }

    /// The bug caught: a place where the sun is down while its rules count the day, or the other
    /// way round: the hours of a place out of step with the sun seen over it.
    #[test]
    fn it_is_night_at_a_place_while_its_sun_is_under_its_horizon() {
        let land = Sheets::earth();
        let day = DAY_DURATION_IN_TICKS;
        let mut checked = 0;
        for (x, z) in columns(&land) {
            let out = land.out(x, z);
            let lag = hour_lag(&land, Vec3::new(x as f32, 70.0, z as f32));
            for step in 0..48 {
                let tick = 3 * day + step * day / 48 + 7;
                // the sun over the place, as its sky shows it: the sky of the clock over the
                // middle of the first sheet, seen from the place
                let sun = sky_turn(tick as f64).as_dquat() * DVec3::Z;
                let height = sun.dot(out);
                // too near the horizon, or a pole, to tell
                if height.abs() < 0.02 {
                    continue;
                }
                let night = is_night(local_tick(tick, lag));
                assert_eq!(night, height < 0.0, "({x}, {z}) at {tick}: {height}");
                checked += 1;
            }
        }
        assert!(checked > 1000);
    }

    #[test]
    fn the_middle_of_the_first_sheet_keeps_the_hour_of_the_clock() {
        let land = Sheets::earth();
        let middle = land.centre(0).as_vec2();
        assert_eq!(hour_lag(&land, Vec3::new(middle.x, 70.0, middle.y)), 0);
        for tick in [0, 5, DAY_DURATION_IN_TICKS * 3 + 11] {
            assert_eq!(local_tick(tick, 0), tick);
        }
    }

    /// The bug caught: the hour jumping as one walks over the edge of a sheet.
    #[test]
    fn the_hour_does_not_jump_over_the_edge_of_a_sheet() {
        let land = Sheets::earth();
        let half = land.half() as f32;
        for face in 0..6 {
            let centre = land.centre(face).as_vec2();
            for way in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                let way = way.as_vec2();
                let at = |by: f32| {
                    let at = centre + way * (half + by);
                    Vec3::new(at.x, 70.0, at.y)
                };
                let (inside, past) = (hour_lag(&land, at(-1.0)), hour_lag(&land, at(1.0)));
                let gap = (inside - past).rem_euclid(DAY_DURATION_IN_TICKS as i64);
                let gap = gap.min(DAY_DURATION_IN_TICKS as i64 - gap);
                assert!(gap < 20, "face {face} toward {way}: {inside} then {past}");
            }
        }
    }

    #[test]
    fn a_place_east_of_another_sees_the_sun_rise_first() {
        // east is where the sky turns from: a place turned a quarter of a turn from the top
        // about the axis is a quarter of a day ahead or behind
        let axis = sky_axis().as_dvec3();
        let quarter = DQuat::from_axis_angle(axis, TAU / 4.0) * DVec3::Y;
        assert_eq!(hour_lag_toward(quarter), DAY_DURATION_IN_TICKS as i64 / 4);
    }
}
