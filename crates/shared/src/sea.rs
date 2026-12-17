//! The swell of the sea (`docs/rfcs/living-sea.md`, socket S2): the height of its skin over each
//! column at each moment, as a sum of Gerstner waves of a few directions and lengths, higher the
//! more the wind blows and lower over shallow water. A pure function of the place, of the server's
//! clock and of the wind, so that every client draws the same wave at the same instant and the
//! server can float a boat on it (D8). Collisions stay on the block grid (D1): only what is drawn
//! moves.
//!
//! The client draws it (`world/sea/swell.wgsl`, a copy of the constants held to these by a test).

use bevy::math::{Vec2, Vec3};

use crate::world::SEA_LEVEL;

/// The height of the surface of the sea at rest: the top of the water of a source at
/// `SEA_LEVEL` (`surface_height`), held to it by a test.
pub const SEA_SURFACE: f32 = SEA_LEVEL as f32 + 8.0 / 9.0;

/// The waves come back to where they were every this many seconds: each turns a whole number of
/// times in it (`Wave::cycles`), so that the clock is wrapped around it (`swell_seconds`) with no
/// jump, and kept small enough for an `f32` on the GPU.
pub const LOOP_SECS: f64 = 600.0;

/// The height of the swell, from its trough to its rest, in blocks: with no wind, and in the
/// strongest storm (D1, 1.5 blocks at the most). Every wave together reaches it at the most.
pub const CALM_AMPLITUDE: f32 = 0.35;
pub const STORM_AMPLITUDE: f32 = 1.5;

/// How sharp the crests are, the `Q` of Gerstner's waves: 0 for sines, 1 for crests that would
/// fold at the highest wave; the waves never fold at this one (a test).
pub const STEEPNESS: f32 = 0.9;

/// What is left of the swell over shallow water, by the depth of water under the surface in
/// blocks: `SHOAL_LEAST` of it at `SHOAL_FROM` and less, all of it from `SHOAL_FULL`.
pub const SHOAL_LEAST: f32 = 0.1;
pub const SHOAL_FROM: f32 = 1.0;
pub const SHOAL_FULL: f32 = 10.0;

/// One of the waves of the swell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wave {
    /// The way it runs, along x and z, of length 1.
    pub direction: [f32; 2],
    /// From a crest to the next, in blocks.
    pub wavelength: f32,
    /// The times it rises and falls in `LOOP_SECS`, a whole number.
    pub cycles: f32,
    /// Its part of the amplitude: they sum to 1.
    pub share: f32,
    /// Its phase at the origin at the start of the loop, in radians.
    pub phase: f32,
}

/// The waves of the swell, the longest first: a long swell from the west, the way the clouds drift
/// (`overcast.rs`), crossed by shorter ones.
pub const WAVES: [Wave; 4] = [
    Wave {
        direction: [0.980_581, 0.196_116],
        wavelength: 34.0,
        cycles: 100.0,
        share: 0.4,
        phase: 0.0,
    },
    Wave {
        direction: [0.8, -0.6],
        wavelength: 23.0,
        cycles: 120.0,
        share: 0.28,
        phase: 1.7,
    },
    Wave {
        direction: [0.6, 0.8],
        wavelength: 15.0,
        cycles: 150.0,
        share: 0.2,
        phase: 4.1,
    },
    Wave {
        direction: [0.96, -0.28],
        wavelength: 9.5,
        cycles: 188.0,
        share: 0.12,
        phase: 2.9,
    },
];

/// The skin of the sea over a point at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swell {
    /// How far above its rest (`SEA_SURFACE`) the skin is, in blocks; below it if negative.
    pub height: f32,
    /// How far along x and z the point of the skin resting over the point has moved, in blocks:
    /// the crests gather the skin, the troughs spread it. The skin over a place is that over the
    /// place less this, close enough to read the height at a place directly.
    pub shift: Vec2,
    /// The normal of the skin there, of length 1.
    pub normal: Vec3,
}

/// How hard the wind blows over the sea, from 0, calm, to 1, the strongest storm, from the rain
/// and thunder levels of the weather (`ClientWeather`): a rain freshens it, a thunderstorm makes
/// it a gale.
pub fn wind_of(rain: f32, thunder: f32) -> f32 {
    (0.4 * rain.clamp(0.0, 1.0) + 0.6 * thunder.clamp(0.0, 1.0)).clamp(0.0, 1.0)
}

/// The amplitude of the whole swell under the wind `wind` (`wind_of`), over deep water.
pub fn amplitude(wind: f32) -> f32 {
    let wind = wind.clamp(0.0, 1.0);
    CALM_AMPLITUDE + (STORM_AMPLITUDE - CALM_AMPLITUDE) * wind * wind.sqrt()
}

/// The part of the swell left over `depth` blocks of water.
pub fn shoaling(depth: f32) -> f32 {
    SHOAL_LEAST + (1.0 - SHOAL_LEAST) * smoothstep(SHOAL_FROM, SHOAL_FULL, depth)
}

/// The time of the swell at the server's tick `tick` (the clock every client shares,
/// `RemoteClock`), in seconds within the loop.
pub fn swell_seconds(tick: f64) -> f32 {
    (tick / crate::REALTIME_TICKS_PER_SECOND as f64).rem_euclid(LOOP_SECS) as f32
}

/// The skin of the sea over the point at rest `(x, z)` at `seconds` of the loop
/// (`swell_seconds`), under the wind `wind` (`wind_of`), over `depth` blocks of water.
pub fn swell(x: f32, z: f32, seconds: f32, wind: f32, depth: f32) -> Swell {
    let amplitude = amplitude(wind) * shoaling(depth);
    let mut height = 0.0;
    let mut shift = Vec2::ZERO;
    // how the skin goes along x and along z, from the point at rest
    let mut along_x = Vec3::X;
    let mut along_z = Vec3::Z;
    for wave in WAVES {
        let direction = Vec2::from(wave.direction);
        let k = std::f32::consts::TAU / wave.wavelength;
        let omega = std::f32::consts::TAU * wave.cycles / LOOP_SECS as f32;
        let a = amplitude * wave.share;
        let theta = k * direction.dot(Vec2::new(x, z)) - omega * seconds + wave.phase;
        let (sin, cos) = theta.sin_cos();
        height += a * sin;
        shift += direction * (STEEPNESS * a * cos);
        let rise = k * a * cos;
        let gather = STEEPNESS * k * a * sin;
        along_x += Vec3::new(
            -gather * direction.x * direction.x,
            rise * direction.x,
            -gather * direction.x * direction.y,
        );
        along_z += Vec3::new(
            -gather * direction.x * direction.y,
            rise * direction.y,
            -gather * direction.y * direction.y,
        );
    }
    Swell {
        height,
        shift,
        normal: along_z.cross(along_x).normalize(),
    }
}

/// GLSL's and WGSL's `smoothstep`.
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::liquid::{surface_height, SOURCE_LEVEL};

    const DEEP: f32 = 40.0;

    /// The places and moments a swell is looked at: a grid of 40 by 40 blocks, at 13 moments.
    fn samples() -> impl Iterator<Item = (f32, f32, f32)> {
        (0..13).flat_map(|t| {
            (0..20).flat_map(move |i| {
                (0..20).map(move |j| {
                    (
                        i as f32 * 2.1 - 700.0,
                        j as f32 * 1.9 + 300.0,
                        t as f32 * 7.3,
                    )
                })
            })
        })
    }

    /// The highest the skin rises or falls over the samples.
    fn highest(wind: f32, depth: f32) -> f32 {
        samples()
            .map(|(x, z, t)| swell(x, z, t, wind, depth).height.abs())
            .fold(0.0, f32::max)
    }

    #[test]
    fn the_sea_at_rest_is_the_top_of_a_source_of_water_at_sea_level() {
        assert_eq!(SEA_SURFACE, SEA_LEVEL as f32 + surface_height(SOURCE_LEVEL));
    }

    #[test]
    fn a_rain_freshens_the_wind_and_a_thunderstorm_makes_it_the_strongest() {
        let calm = wind_of(0.0, 0.0);
        let rain = wind_of(1.0, 0.0);
        let storm = wind_of(1.0, 1.0);
        assert_eq!(calm, 0.0);
        assert!(calm < rain && rain < storm, "{calm} {rain} {storm}");
        assert_eq!(storm, 1.0);
    }

    #[test]
    fn more_wind_raises_a_higher_swell() {
        let winds = [0.0, 0.25, 0.5, 0.75, 1.0];
        let heights: Vec<f32> = winds.iter().map(|&wind| highest(wind, DEEP)).collect();
        assert!(heights[0] > 0.0, "a calm sea still swells");
        assert!(
            heights.windows(2).all(|pair| pair[0] < pair[1]),
            "{heights:?}"
        );
    }

    #[test]
    fn the_swell_never_rises_past_the_highest_of_a_storm() {
        for wind in [0.0, 0.5, 1.0, 3.0] {
            assert!(highest(wind, DEEP) <= STORM_AMPLITUDE, "{wind}");
        }
        // and a storm reaches well into it
        assert!(highest(1.0, DEEP) > 0.5 * STORM_AMPLITUDE);
    }

    #[test]
    fn the_swell_is_calmer_over_shallow_water() {
        for wind in [0.0, 1.0] {
            let shore = highest(wind, 0.5);
            let shelf = highest(wind, 4.0);
            let open = highest(wind, DEEP);
            assert!(
                shore < shelf && shelf < open,
                "{wind}: {shore} {shelf} {open}"
            );
            assert!(shore < 0.2 * open, "{wind}: {shore} against {open}");
        }
    }

    #[test]
    fn every_client_sees_the_same_wave_at_the_same_tick() {
        let tick = 123_456_789.0;
        let a = swell(812.5, -44.25, swell_seconds(tick), 0.4, 12.0);
        let b = swell(812.5, -44.25, swell_seconds(tick), 0.4, 12.0);
        assert_eq!(a, b);
        // and the waves move
        let later = swell(812.5, -44.25, swell_seconds(tick + 30.0), 0.4, 12.0);
        assert_ne!(a.height, later.height);
    }

    #[test]
    fn the_clock_of_the_swell_wraps_around_without_a_jump() {
        let ticks_per_loop = LOOP_SECS * crate::REALTIME_TICKS_PER_SECOND as f64;
        // one tick before the wrap and one after: the waves are where they would have been
        let before = swell_seconds(5.0 * ticks_per_loop - 1.0);
        let after = swell_seconds(5.0 * ticks_per_loop + 1.0);
        assert!(before > after);
        let unwrapped = after + LOOP_SECS as f32;
        for (x, z) in [(0.0, 0.0), (37.0, -12.0), (-900.0, 410.0)] {
            let just_before = swell(x, z, before, 1.0, DEEP);
            let just_after = swell(x, z, after, 1.0, DEEP);
            let as_if_unwrapped = swell(x, z, unwrapped, 1.0, DEEP);
            assert!((just_after.height - as_if_unwrapped.height).abs() < 1e-3);
            assert!((just_after.height - just_before.height).abs() < 0.2);
        }
    }

    #[test]
    fn the_normal_follows_the_slope_of_the_skin() {
        let (t, wind) = (41.0, 1.0);
        // the point of the skin over the point at rest `(x, z)`
        let skin = |x: f32, z: f32| {
            let s = swell(x, z, t, wind, DEEP);
            Vec3::new(x + s.shift.x, s.height, z + s.shift.y)
        };
        let e = 0.01;
        for (x, z) in [(3.0, 4.0), (-120.5, 77.0), (640.0, -15.0)] {
            let along_x = skin(x + e, z) - skin(x - e, z);
            let along_z = skin(x, z + e) - skin(x, z - e);
            let expected = along_z.cross(along_x).normalize();
            let normal = swell(x, z, t, wind, DEEP).normal;
            assert!(normal.dot(expected) > 0.999, "{normal} against {expected}");
        }
    }

    #[test]
    fn the_strongest_swell_never_folds_over_itself() {
        let folding: f32 = WAVES
            .iter()
            .map(|wave| {
                std::f32::consts::TAU / wave.wavelength * amplitude(1.0) * wave.share * STEEPNESS
            })
            .sum();
        assert!(folding < 1.0, "{folding}");
        assert!(samples().all(|(x, z, t)| swell(x, z, t, 1.0, DEEP).normal.y > 0.0));
    }

    #[test]
    fn the_waves_are_whole_and_share_the_whole_amplitude() {
        let shares: f32 = WAVES.iter().map(|wave| wave.share).sum();
        assert!((shares - 1.0).abs() < 1e-6, "{shares}");
        for wave in WAVES {
            assert_eq!(wave.cycles.fract(), 0.0, "{wave:?}");
            assert!(
                (Vec2::from(wave.direction).length() - 1.0).abs() < 1e-5,
                "{wave:?}"
            );
        }
    }
}
