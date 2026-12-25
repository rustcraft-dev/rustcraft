//! The swell of the sea (`docs/rfcs/living-sea.md`, socket S2): the height of its skin over each
//! column at each moment, as a sum of Gerstner waves of a few directions and lengths, higher the
//! more the wind blows and lower over shallow water. A pure function of the place, of the server's
//! clock and of the wind, so that every client draws the same wave at the same instant and the
//! server can float a boat on it (D8). Collisions stay on the block grid (D1): only what is drawn
//! moves.
//!
//! The foam of the sea is a function of the same kind (lot L3): the surf on the shore, timed by
//! the longest wave, the whitecaps on the crests of a windy sea, and the wakes of what moves at
//! its surface.
//!
//! The client draws them (`world/sea/swell.wesl`, a copy of the constants held to these by a
//! test). The server floats the boats on the same skin (`surface`, over the columns of the open
//! sea, `sea_depth`), under the same wind (`SeaWeather`), so that a boat rides the waves its
//! players see.

use bevy::math::{IVec2, IVec3, Vec2, Vec3};

use crate::world::liquid::{surface_height, SOURCE_LEVEL};
use crate::world::{BlockId, ChunkMap, WeatherKind, SEA_LEVEL};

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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swell {
    /// How far above its rest (`SEA_SURFACE`) the skin is, in blocks; below it if negative.
    pub height: f32,
    /// How far along x and z the point of the skin resting over the point has moved, in blocks:
    /// the crests gather the skin, the troughs spread it. The skin over a place is that over the
    /// place less this, close enough to read the height at a place directly.
    pub shift: Vec2,
    /// The normal of the skin there, of length 1.
    pub normal: Vec3,
    /// How fast the skin there rises, in blocks a second; falls if negative.
    pub rise: f32,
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
    let mut rise = 0.0;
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
        rise -= a * omega * cos;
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
        rise,
    }
}

/// How many steps `surface` takes back to the point at rest under a place: each one divides the
/// error by more than two, the crests never folding (`STEEPNESS`).
const TO_REST_STEPS: usize = 3;

/// The skin of the sea over the place `(x, z)`, where `swell` gives that over a point at rest: the
/// skin over the point at rest that the swell moved there, found back in a few steps. `shift` is
/// the way from that point at rest to the place. What floats on the sea reads this one.
pub fn surface(x: f32, z: f32, seconds: f32, wind: f32, depth: f32) -> Swell {
    let place = Vec2::new(x, z);
    let mut rest = place;
    for _ in 0..TO_REST_STEPS {
        rest = place - swell(rest.x, rest.y, seconds, wind, depth).shift;
    }
    swell(rest.x, rest.y, seconds, wind, depth)
}

/// How deep the open sea is under the column `column`, in blocks, counted down to `SHOAL_FULL`
/// at the most (the swell is whole from there): `None` where the top of its water is not the sea
/// at its height (`SEA_LEVEL`, a source or a plant of the sea), as on land, a lake or a river.
/// What the sea sheet swells over (`SeaColumn::open` of the client's sea map, which also wants
/// it open to the sky).
pub fn sea_depth(world: &ChunkMap, column: IVec2) -> Option<f32> {
    let top = IVec3::new(column.x, SEA_LEVEL, column.y);
    let block = world.get_block(top)?;
    let source =
        block.id != BlockId::Water || surface_height(block.level) == surface_height(SOURCE_LEVEL);
    let watery = |cell: IVec3| world.get_block(cell).is_some_and(|b| b.id.is_watery());
    if !block.id.is_watery() || !source || watery(top + IVec3::Y) {
        return None;
    }
    let deepest = SHOAL_FULL.ceil() as i32;
    let depth = (0..deepest)
        .take_while(|down| watery(top - IVec3::Y * *down))
        .count();
    Some(depth as f32)
}

/// How long the rain and the thunder take to come all the way in, or to go, in seconds: those the
/// clients show (`ClientWeather`) and those whose wind the server's boats feel (`SeaWeather`)
/// follow the weather as fast.
pub const WEATHER_SECS: f32 = 20.0;

/// The rain and the thunder a weather of `kind` brings once it has set in, each from 0 to 1.
pub fn rain_and_thunder(kind: WeatherKind) -> (f32, f32) {
    match kind {
        WeatherKind::Clear => (0.0, 0.0),
        WeatherKind::Rain => (1.0, 0.0),
        WeatherKind::Thunder => (1.0, 1.0),
    }
}

/// The weather over the sea as the server's boats feel it: the rain and the thunder, which follow
/// the weather's kind as the clients' do (`WEATHER_SECS`, on a smoothstep), and the wind they
/// raise (`wind_of`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeaWeather {
    /// What the rain and the thunder follow, moving at 1 / `WEATHER_SECS` a second.
    rain_ramp: f32,
    thunder_ramp: f32,
    /// Whether there is a swell at all: none in the tests that float boats on still water, nor
    /// in a world with no weather of its own.
    pub swells: bool,
}

impl SeaWeather {
    /// Still water, with no swell.
    pub const STILL: Self = Self {
        rain_ramp: 0.0,
        thunder_ramp: 0.0,
        swells: false,
    };

    /// The sea once a weather of `kind` has set in.
    pub fn settled(kind: WeatherKind) -> Self {
        let (rain_ramp, thunder_ramp) = rain_and_thunder(kind);
        Self {
            rain_ramp,
            thunder_ramp,
            swells: true,
        }
    }

    /// The sea `secs` later under a weather of `kind`.
    pub fn follow(&mut self, kind: WeatherKind, secs: f32) {
        let (rain, thunder) = rain_and_thunder(kind);
        let step = secs / WEATHER_SECS;
        self.rain_ramp += (rain - self.rain_ramp).clamp(-step, step);
        self.thunder_ramp += (thunder - self.thunder_ramp).clamp(-step, step);
        self.swells = true;
    }

    /// The wind over the sea (`wind_of`).
    pub fn wind(&self) -> f32 {
        wind_of(
            smoothstep(0.0, 1.0, self.rain_ramp),
            smoothstep(0.0, 1.0, self.thunder_ramp),
        )
    }

    /// The amplitude of its swell over the deep open sea: none on still water.
    pub fn amplitude(&self) -> f32 {
        if self.swells {
            amplitude(self.wind())
        } else {
            0.0
        }
    }
}

impl Default for SeaWeather {
    fn default() -> Self {
        Self::STILL
    }
}

/// The surf comes in once a period of the longest wave of the swell (`WAVES[0]`): when its crest
/// reaches the shore.
pub const SURF_WAVE: usize = 0;

/// How far offshore the surf breaks, in blocks from the waterline: in calm weather, and in the
/// strongest storm.
pub const SURF_REACH_CALM: f32 = 3.0;
pub const SURF_REACH_STORM: f32 = 5.0;

/// How wide the white water behind the front of the surf is, in blocks.
pub const SURF_TRAIL: f32 = 1.5;

/// The surf runs over water this many blocks deep and shallower, all of it, and none over twice
/// as deep: off a cliff or around a rock in deep water, only the fringe foams.
pub const SURF_DEPTH: f32 = 2.5;

/// The foam always along the waterline, of the shore and of every block standing out of the sea:
/// how far out it reaches, in blocks, and how much of the surface it covers at the waterline.
pub const FRINGE: f32 = 1.0;
pub const FRINGE_WHITE: f32 = 0.65;

/// How white the surf is in calm weather, of what it is in the strongest storm.
pub const SURF_CALM: f32 = 0.7;

/// The wind from which the crests of the swell break into whitecaps, and the share of the height
/// of the swell over which they do: at that wind, and in the strongest storm.
pub const WHITECAP_WIND: f32 = 0.3;
pub const WHITECAP_CREST_LOW: f32 = 0.85;
pub const WHITECAP_CREST_GALE: f32 = 0.35;

/// The wind from which a storm blows over the sea (`wind_of`): a thunderstorm, not a rain alone.
/// The crests break all along, the gale tears streaks of foam and spray off them, the water
/// darkens and roars, more and more up to the strongest.
pub const STORM_WIND: f32 = 0.5;

/// How much of a storm blows under the wind `wind`, from 0 under `STORM_WIND` to 1 in the
/// strongest.
pub fn storm(wind: f32) -> f32 {
    smoothstep(STORM_WIND, 1.0, wind)
}

/// How long the foam left behind a boat or a swimmer lasts, in seconds, how fast its ring widens,
/// in blocks a second, and how wide the ring is when it is born.
pub const WAKE_SECS: f32 = 4.0;
pub const WAKE_SPREAD: f32 = 1.4;
pub const WAKE_WIDTH: f32 = 0.35;

/// The phase of the surf at the point at rest `(x, z)` at `seconds` of the loop, from 0 to 1: 0
/// when the crest of the longest wave passes over it, then rising until the next.
pub fn surf_phase(x: f32, z: f32, seconds: f32) -> f32 {
    let wave = WAVES[SURF_WAVE];
    let k = std::f32::consts::TAU / wave.wavelength;
    let omega = std::f32::consts::TAU * wave.cycles / LOOP_SECS as f32;
    let theta = k * Vec2::from(wave.direction).dot(Vec2::new(x, z)) - omega * seconds + wave.phase;
    (0.25 - theta / std::f32::consts::TAU).rem_euclid(1.0)
}

/// How much of the surface of the sea is the foam of the surf, from 0 to 1, at the phase `phase`
/// of the surf (`surf_phase`), `shore` blocks from the waterline, over `depth` blocks of water,
/// under the wind `wind` (`wind_of`): a band of white water born where the crest of the swell
/// reaches shallow water, that runs up to the waterline and thins out, and a fringe of foam all
/// along it.
pub fn surf(phase: f32, shore: f32, depth: f32, wind: f32) -> f32 {
    let wind = wind.clamp(0.0, 1.0);
    let reach = SURF_REACH_CALM + (SURF_REACH_STORM - SURF_REACH_CALM) * wind;
    // the front runs from the reach to the waterline, slower and slower up the beach
    let run = 1.0 - (1.0 - phase) * (1.0 - phase);
    let front = reach * (1.0 - run);
    let behind = shore - front;
    let band = smoothstep(-0.3, 0.1, behind)
        * (1.0 - smoothstep(0.0, SURF_TRAIL, behind))
        * (1.0 - 0.5 * phase);
    let breaks = 1.0 - smoothstep(SURF_DEPTH, 2.0 * SURF_DEPTH, depth);
    let fringe = FRINGE_WHITE * (1.0 - smoothstep(0.2 * FRINGE, FRINGE, shore));
    let white = SURF_CALM + (1.0 - SURF_CALM) * wind;
    (band * breaks).max(fringe) * white
}

/// How much of the surface is the foam of a whitecap, from 0 to 1, where the swell is `crest` of
/// its whole height above its rest (from -1 to 1), under the wind `wind`: none in calm weather,
/// on the highest crests in a fresh wind, on most crests in a storm.
pub fn whitecaps(crest: f32, wind: f32) -> f32 {
    let gale = smoothstep(WHITECAP_WIND, 1.0, wind);
    let low = WHITECAP_CREST_LOW + (WHITECAP_CREST_GALE - WHITECAP_CREST_LOW) * gale;
    gale * smoothstep(low, low + 0.3, crest)
}

/// How much of the surface is the foam of a wake, from 0 to 1, `distance` blocks from where a
/// boat or a swimmer passed `age` seconds ago as hard as `strength` (from 0 to 1): a ring that
/// widens and fades, the rings of the points of a way drawing a V behind it, and the churned
/// water where it passed.
pub fn wake(distance: f32, age: f32, strength: f32) -> f32 {
    if !(0.0..WAKE_SECS).contains(&age) {
        return 0.0;
    }
    let left = 1.0 - age / WAKE_SECS;
    let radius = WAKE_SPREAD * age;
    let width = WAKE_WIDTH * (1.0 + age);
    let ring = 1.0 - smoothstep(0.0, width, (distance - radius).abs());
    let churned = 1.0 - smoothstep(0.2, 0.7 + 0.2 * age, distance);
    strength.clamp(0.0, 1.0) * left * left * ring.max(churned)
}

/// GLSL's and WGSL's `smoothstep`.
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// The mean of the surf over a whole period of it.
    fn mean_surf(shore: f32, depth: f32, wind: f32) -> f32 {
        (0..200)
            .map(|i| surf(i as f32 / 200.0, shore, depth, wind))
            .sum::<f32>()
            / 200.0
    }

    #[test]
    fn the_surf_foams_the_more_the_nearer_the_shore() {
        let far = SURF_REACH_STORM + SURF_TRAIL + 1.0;
        for wind in [0.0, 0.5, 1.0] {
            let at = |shore| mean_surf(shore, 1.0, wind);
            assert!(at(0.1) > at(1.5), "{wind}: {} {}", at(0.1), at(1.5));
            assert!(at(1.5) > 0.0, "{wind}");
            assert_eq!(at(far), 0.0, "{wind}");
        }
    }

    #[test]
    fn a_wind_breaks_the_surf_farther_out_and_whiter() {
        let out = SURF_REACH_CALM + SURF_TRAIL + 0.3;
        assert_eq!(mean_surf(out, 1.0, 0.0), 0.0);
        assert!(mean_surf(out, 1.0, 1.0) > 0.0);
        // the foam of the whole surf, from the waterline out
        let whole = |wind| {
            (0..200)
                .map(|i| mean_surf(i as f32 * 0.05, 1.0, wind))
                .sum::<f32>()
        };
        assert!(whole(1.0) > whole(0.5) && whole(0.5) > whole(0.0));
        assert!(mean_surf(0.1, 1.0, 1.0) > mean_surf(0.1, 1.0, 0.0));
    }

    #[test]
    fn the_surf_runs_toward_the_land() {
        // where the band of white water is, past the fringe, along a period
        let band = |phase: f32| {
            (0..200)
                .map(|i| FRINGE + i as f32 * 0.05)
                .max_by(|a, b| surf(phase, *a, 1.0, 0.5).total_cmp(&surf(phase, *b, 1.0, 0.5)))
                .unwrap()
        };
        let (early, middle, late) = (band(0.05), band(0.4), band(0.7));
        assert!(early > middle && middle > late, "{early} {middle} {late}");
    }

    #[test]
    fn the_surf_comes_in_with_each_crest_of_the_longest_wave() {
        let wave = WAVES[SURF_WAVE];
        let period = LOOP_SECS as f32 / wave.cycles;
        for (x, z) in [(0.0, 0.0), (812.5, -44.0), (-3_000.0, 1_200.0)] {
            let t = 41.0;
            let now = surf_phase(x, z, t);
            let later = surf_phase(x, z, t + 0.1 * period);
            assert!(
                ((later - now).rem_euclid(1.0) - 0.1).abs() < 1e-3,
                "{now} {later}"
            );
            let next = surf_phase(x, z, t + period);
            let gap = (next - now).abs();
            assert!(gap.min(1.0 - gap) < 1e-3, "{now} {next}");
        }
        // the phase starts where the crest is: the highest of the longest wave
        let k = std::f32::consts::TAU / wave.wavelength;
        let crest = (std::f32::consts::FRAC_PI_2 - wave.phase) / k;
        let at = Vec2::from(wave.direction) * crest;
        let phase = surf_phase(at.x, at.y, 0.0);
        assert!(phase.min(1.0 - phase) < 1e-3, "{phase}");
    }

    #[test]
    fn a_rock_in_deep_water_foams_at_its_foot_alone() {
        assert!(mean_surf(0.1, DEEP, 1.0) > 0.0);
        assert_eq!(mean_surf(2.0, DEEP, 1.0), 0.0);
        // the same distance from a beach does
        assert!(mean_surf(2.0, 1.0, 1.0) > 0.0);
    }

    /// The share of the samples of the swell under `wind` that are whitecaps.
    fn capped(wind: f32) -> f32 {
        let (mut capped, mut all) = (0, 0);
        for (x, z, t) in samples() {
            let crest = swell(x, z, t, wind, DEEP).height / amplitude(wind);
            all += 1;
            if whitecaps(crest, wind) > 0.0 {
                capped += 1;
            }
        }
        capped as f32 / all as f32
    }

    #[test]
    fn a_calm_sea_has_no_whitecaps_and_a_storm_the_most() {
        for crest in [-1.0, 0.0, 0.5, 0.9, 1.0] {
            assert_eq!(whitecaps(crest, 0.0), 0.0, "{crest}");
            assert_eq!(whitecaps(crest, wind_of(0.0, 0.0)), 0.0, "{crest}");
        }
        let (fresh, storm) = (capped(0.6), capped(1.0));
        assert!(fresh > 0.0 && storm > fresh, "{fresh} {storm}");
        // never in the troughs
        assert_eq!(whitecaps(-0.2, 1.0), 0.0);
    }

    /// The whitest foam of a wake `age` seconds old within 10 blocks of where it was left.
    fn wake_foam(age: f32) -> f32 {
        (0..400)
            .map(|i| wake(i as f32 * 0.025, age, 1.0))
            .fold(0.0, f32::max)
    }

    #[test]
    fn a_wake_widens_fades_and_is_gone() {
        let ages = [0.0, 0.5, 1.5, 3.0];
        let foam: Vec<f32> = ages.iter().map(|&age| wake_foam(age)).collect();
        assert!(foam[0] > 0.0);
        assert!(foam.windows(2).all(|pair| pair[1] < pair[0]), "{foam:?}");
        assert!(wake_foam(WAKE_SECS * 0.95) < 0.1 * foam[1], "{foam:?}");
        assert_eq!(wake_foam(WAKE_SECS), 0.0);
        // its ring moves out
        let ring = |age: f32| {
            (40..400)
                .map(|i| i as f32 * 0.025)
                .max_by(|a, b| wake(*a, age, 1.0).total_cmp(&wake(*b, age, 1.0)))
                .unwrap()
        };
        assert!(ring(1.0) < ring(2.0) && ring(2.0) < ring(3.0));
        // a swimmer stirs less than a boat
        assert!(wake(0.5, 1.0, 0.3) < wake(0.5, 1.0, 1.0));
    }

    /// The bug caught: a rise that is not the speed of the skin, which would drag a boat against
    /// the water instead of with it.
    #[test]
    fn the_rise_is_how_fast_the_skin_moves_up() {
        let dt = 1e-2;
        for (x, z, t) in [(0.0, 0.0, 3.0), (20.0, 5.0, 100.0), (-7.0, 31.0, 400.0)] {
            let before = swell(x, z, t - dt, 0.5, DEEP).height;
            let after = swell(x, z, t + dt, 0.5, DEEP).height;
            let rise = swell(x, z, t, 0.5, DEEP).rise;
            let measured = (after - before) / (2.0 * dt);
            assert!((rise - measured).abs() < 0.02, "{rise} {measured}");
        }
    }

    /// The bug caught: a boat floating on the height over its place read as if it were a point at
    /// rest, off the crest it is drawn on by as much as the crests gather the skin.
    #[test]
    fn the_skin_over_a_place_is_the_one_the_swell_moved_there() {
        for (x, z, t) in samples().step_by(37) {
            let over = surface(x, z, t, 1.0, DEEP);
            let rest = Vec2::new(x, z) - over.shift;
            let moved = swell(rest.x, rest.y, t, 1.0, DEEP);
            let lands = rest + moved.shift;
            assert!(
                lands.distance(Vec2::new(x, z)) < 0.05,
                "{x} {z} {t}: lands at {lands}"
            );
            assert!((moved.height - over.height).abs() < 0.05);
        }
    }

    fn sea_of(floor: i32) -> ChunkMap {
        let mut chunks = ChunkMap::with_loaded_region(
            IVec3::new(-16, SEA_LEVEL - 32, -16),
            IVec3::new(15, SEA_LEVEL + 15, 15),
        );
        chunks.fill_box(
            IVec3::new(-16, SEA_LEVEL - 32, -16),
            IVec3::new(15, SEA_LEVEL + 4, 15),
            BlockId::Stone,
        );
        chunks.fill_box(
            IVec3::new(-16, floor, -16),
            IVec3::new(-1, SEA_LEVEL, 15),
            BlockId::Water,
        );
        chunks
    }

    /// The bugs caught: a swell under a boat on land, a lake or a river, which the sheet does not
    /// draw; or a sea read shallower or deeper than it is.
    #[test]
    fn only_the_open_sea_swells_and_as_deep_as_it_is() {
        let shallow = sea_of(SEA_LEVEL - 2);
        let deep = sea_of(SEA_LEVEL - 30);
        let sea = IVec2::new(-8, 0);
        let land = IVec2::new(8, 0);
        let (shallow_depth, deep_depth) = (
            sea_depth(&shallow, sea).unwrap(),
            sea_depth(&deep, sea).unwrap(),
        );
        assert!(shallow_depth < deep_depth, "{shallow_depth} {deep_depth}");
        assert!(shoaling(deep_depth) > 0.99);
        assert_eq!(sea_depth(&deep, land), None);
        // a lake a block above the sea, and the sea under a block of water poured over it
        let mut lake = sea_of(SEA_LEVEL - 30);
        lake.fill_box(
            IVec3::new(6, SEA_LEVEL + 1, -2),
            IVec3::new(10, SEA_LEVEL + 1, 2),
            BlockId::Water,
        );
        assert_eq!(sea_depth(&lake, land), None);
        lake.fill_box(
            IVec3::new(-10, SEA_LEVEL + 1, -2),
            IVec3::new(-6, SEA_LEVEL + 1, 2),
            BlockId::Water,
        );
        assert_eq!(sea_depth(&lake, sea), None);
    }

    /// The bugs caught: a rain taken for a storm (whose spray, streaks and roar are a
    /// thunderstorm's), or a thunderstorm that is not the strongest.
    #[test]
    fn a_rain_alone_is_no_storm_and_a_thunderstorm_the_strongest() {
        assert_eq!(storm(wind_of(0.0, 0.0)), 0.0);
        assert_eq!(storm(wind_of(1.0, 0.0)), 0.0);
        assert!(storm(wind_of(1.0, 0.5)) > 0.0);
        assert_eq!(storm(wind_of(1.0, 1.0)), 1.0);
    }

    /// The bugs caught: boats that feel a storm before the players see it come, or after; a sea
    /// that jumps to the storm's swell the moment the weather turns.
    #[test]
    fn the_wind_of_the_boats_follows_the_weather_as_the_clients_do() {
        let calm = SeaWeather::settled(WeatherKind::Clear);
        let rain = SeaWeather::settled(WeatherKind::Rain);
        let storm = SeaWeather::settled(WeatherKind::Thunder);
        assert_eq!(calm.wind(), wind_of(0.0, 0.0));
        assert_eq!(rain.wind(), wind_of(1.0, 0.0));
        assert_eq!(storm.wind(), wind_of(1.0, 1.0));
        assert_eq!(SeaWeather::STILL.amplitude(), 0.0);

        let mut sea = calm;
        sea.follow(WeatherKind::Thunder, WEATHER_SECS / 2.0);
        assert!(calm.wind() < sea.wind() && sea.wind() < storm.wind());
        sea.follow(WeatherKind::Thunder, WEATHER_SECS / 2.0);
        assert_eq!(sea.wind(), storm.wind());
    }
}
