//! The swell of open water under the boats (`docs/rfcs/ship-modules.md`, The moving sea): the
//! height of the water's surface over a place at a moment, as a sum of a few long waves, higher
//! the harder the weather blows and none on sheltered water. A pure function of the place, of
//! the server's clock and of the weather, so that the server floats the boats on it and every
//! client times the spray and the sounds of a hull on the same waves without being told.
//!
//! A boat floats on the swell because its buoyancy reads the height of the surface over each of
//! its cells (`server::vehicles::forces`): a boat shorter than the waves rides each of them, and
//! pitches and rolls with their slopes; a long ship spans several, whose rises and falls cancel
//! out along its hull, and barely moves.
//!
//! The water drawn stays the blocks' (their tops are merged into rectangles up to 16 blocks wide,
//! which cannot bend into waves): the moving skin of the sea is the living sea's sheet
//! (`docs/rfcs/living-sea.md`, S2 and S3), whose swell this one stands for until it lands.

use bevy::math::{IVec2, IVec3, Vec2, Vec3};

use crate::world::{ChunkMap, WeatherKind};

/// The waves come back to where they were every this many seconds: each rises and falls a whole
/// number of times in it (`Wave::cycles`), so that the clock wraps around it (`seconds`) with no
/// jump, and stays small enough for an `f32`.
pub const LOOP_SECS: f64 = 600.0;

/// The height of the swell over open water, from its rest to the highest crest of all its waves
/// together, in blocks: in fair weather, and in the strongest storm.
pub const FAIR_AMPLITUDE: f32 = 0.3;
pub const STORM_AMPLITUDE: f32 = 1.2;

/// The depth of water under the surface, in blocks, at which the swell starts (none over
/// shallower water) and at which it is whole.
pub const SHALLOW: f32 = 2.0;
pub const OPEN: f32 = 10.0;
/// How far around a place the water is sounded for its openness (`openness`), in blocks: a basin
/// or a lake narrower than this keeps a part of the swell only, a pond none.
pub const FETCH: f32 = 24.0;

/// How fast the weather's wind over the sea follows its kind, a share a second (`Sea::follow`).
const WIND_FOLLOWS: f32 = 1.0 / 30.0;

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

/// The waves of the swell, the longest first: a long swell from the west, crossed by shorter
/// ones. The longest are longer than the biggest ships, the shortest about a raft's length.
pub const WAVES: [Wave; 4] = [
    Wave {
        direction: [0.980_581, 0.196_116],
        wavelength: 36.0,
        cycles: 100.0,
        share: 0.4,
        phase: 0.0,
    },
    Wave {
        direction: [0.8, -0.6],
        wavelength: 22.0,
        cycles: 125.0,
        share: 0.28,
        phase: 1.7,
    },
    Wave {
        direction: [0.6, 0.8],
        wavelength: 14.0,
        cycles: 160.0,
        share: 0.2,
        phase: 4.1,
    },
    Wave {
        direction: [0.950_255, -0.311_399],
        wavelength: 9.0,
        cycles: 200.0,
        share: 0.12,
        phase: 2.9,
    },
];

/// The surface of the swell over a place at a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swell {
    /// How far above its rest the surface is, in blocks; below it if negative.
    pub height: f32,
    /// How fast it rises, in blocks a second; falls if negative.
    pub rise: f32,
}

/// How hard the wind blows over the sea, from 0, fair, to 1, the strongest storm, from how much
/// it rains and how stormy it is, each from 0 to 1 (`ClientWeather::rain`, `thunder`).
pub fn wind_of(rain: f32, thunder: f32) -> f32 {
    (0.4 * rain.clamp(0.0, 1.0) + 0.6 * thunder.clamp(0.0, 1.0)).clamp(0.0, 1.0)
}

/// The rain and the thunder a weather of `kind` brings, once it has set in.
pub fn rain_and_thunder(kind: WeatherKind) -> (f32, f32) {
    match kind {
        WeatherKind::Clear => (0.0, 0.0),
        WeatherKind::Rain => (1.0, 0.0),
        WeatherKind::Thunder => (1.0, 1.0),
    }
}

/// The amplitude of the swell under the wind `wind` (`wind_of`), over open water.
pub fn amplitude(wind: f32) -> f32 {
    let wind = wind.clamp(0.0, 1.0);
    FAIR_AMPLITUDE + (STORM_AMPLITUDE - FAIR_AMPLITUDE) * wind * wind.sqrt()
}

/// The time of the swell at the server's tick `tick` (the clock the clients share,
/// `RemoteClock::render_tick`), in seconds within the loop.
pub fn seconds(tick: f64) -> f32 {
    (tick / crate::REALTIME_TICKS_PER_SECOND as f64).rem_euclid(LOOP_SECS) as f32
}

/// The surface over `(x, z)` at `seconds` of the loop (`seconds`), of a swell of `amplitude`
/// (`amplitude` times the `openness` of the water there).
pub fn swell(x: f32, z: f32, seconds: f32, amplitude: f32) -> Swell {
    if amplitude <= 0.0 {
        return Swell::default();
    }
    let mut out = Swell::default();
    for wave in WAVES {
        let k = std::f32::consts::TAU / wave.wavelength;
        let omega = std::f32::consts::TAU * wave.cycles / LOOP_SECS as f32;
        let a = amplitude * wave.share;
        let theta =
            k * Vec2::from(wave.direction).dot(Vec2::new(x, z)) - omega * seconds + wave.phase;
        let (sin, cos) = theta.sin_cos();
        out.height += a * sin;
        out.rise -= a * omega * cos;
    }
    out
}

/// The weather over the sea as the swell feels it: how hard the wind blows (`wind_of`), which
/// follows the weather's kind over half a minute rather than jumping with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sea {
    pub rain: f32,
    pub thunder: f32,
    /// Whether there is a swell at all: none in the tests that float boats on still water, and
    /// in a world with no weather of its own.
    pub swells: bool,
}

impl Sea {
    /// Still water, with no swell.
    pub const STILL: Self = Self {
        rain: 0.0,
        thunder: 0.0,
        swells: false,
    };

    /// The sea once a weather of `kind` has set in.
    pub fn settled(kind: WeatherKind) -> Self {
        let (rain, thunder) = rain_and_thunder(kind);
        Self {
            rain,
            thunder,
            swells: true,
        }
    }

    /// The sea `secs` later under a weather of `kind`.
    pub fn follow(&mut self, kind: WeatherKind, secs: f32) {
        let (rain, thunder) = rain_and_thunder(kind);
        let step = WIND_FOLLOWS * secs;
        self.rain += (rain - self.rain).clamp(-step, step);
        self.thunder += (thunder - self.thunder).clamp(-step, step);
        self.swells = true;
    }

    /// The amplitude of its swell over open water.
    pub fn amplitude(&self) -> f32 {
        if self.swells {
            amplitude(wind_of(self.rain, self.thunder))
        } else {
            0.0
        }
    }
}

impl Default for Sea {
    fn default() -> Self {
        Self::STILL
    }
}

/// Whether the world cell `cell` holds water: water, or a plant of the sea floor in it.
fn is_water(world: &ChunkMap, cell: IVec3) -> bool {
    world
        .get_block(cell)
        .is_some_and(|block| block.id.is_watery())
}

/// The top cell of the water under or around `at`, looked for within `reach` blocks up and
/// down: the cell of water with no water over it. `None` when there is no water there, or when
/// it is deeper than that under `at`.
pub fn water_top(world: &ChunkMap, at: Vec3, reach: i32) -> Option<IVec3> {
    let mut cell = at.floor().as_ivec3();
    if !is_water(world, cell) {
        let below = (1..=reach)
            .map(|down| cell - IVec3::Y * down)
            .find(|below| world.get_block(*below).is_some())?;
        if !is_water(world, below) {
            return None;
        }
        return Some(below);
    }
    for _ in 0..reach {
        if !is_water(world, cell + IVec3::Y) {
            return Some(cell);
        }
        cell += IVec3::Y;
    }
    (!is_water(world, cell + IVec3::Y)).then_some(cell)
}

/// How many blocks of water there are in the column `column` from the height `top` down, up to
/// `OPEN`.
fn depth(world: &ChunkMap, column: IVec2, top: i32) -> f32 {
    let most = OPEN.ceil() as i32;
    (0..most)
        .take_while(|down| is_water(world, IVec3::new(column.x, top - down, column.y)))
        .count() as f32
}

/// The part of the swell that water `depth` blocks deep keeps.
fn shoaling(depth: f32) -> f32 {
    let t = ((depth - SHALLOW) / (OPEN - SHALLOW)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The part of the swell of the open sea that reaches the water at `at`, from 0 to 1: the
/// shoaling of its depth there and all around within `FETCH`, so that the open sea has all of
/// it, a lake or a basin a part, and a pond, a river or the shallows near a shore none. 0 with
/// no water under `at` within a few blocks.
pub fn openness(world: &ChunkMap, at: Vec3) -> f32 {
    let Some(top) = water_top(world, at, 4) else {
        return 0.0;
    };
    let centre = IVec2::new(top.x, top.z);
    let here = shoaling(depth(world, centre, top.y));
    if here <= 0.0 {
        return 0.0;
    }
    let around: f32 = (0..8)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::FRAC_PI_4;
            let offset = Vec2::from_angle(angle) * FETCH;
            let column = centre + offset.round().as_ivec2();
            shoaling(depth(world, column, top.y))
        })
        .sum();
    here * (here + around) / 9.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::BlockId;

    /// The bug caught: waves whose shares do not sum to one, which would make the swell higher
    /// or lower than its amplitude says; or a wave that does not come back to where it was at the
    /// end of the loop, which would jump each `LOOP_SECS`.
    #[test]
    fn the_waves_sum_to_the_amplitude_and_loop_without_a_jump() {
        let shares: f32 = WAVES.iter().map(|wave| wave.share).sum();
        assert!((shares - 1.0).abs() < 1e-4, "{shares}");
        for wave in WAVES {
            assert_eq!(wave.cycles.fract(), 0.0, "{wave:?}");
            assert!((Vec2::from(wave.direction).length() - 1.0).abs() < 1e-4);
        }
        let amplitude = amplitude(1.0);
        for (x, z) in [(0.0, 0.0), (13.0, -40.0), (-250.0, 77.0)] {
            let start = swell(x, z, 0.0, amplitude);
            let end = swell(x, z, LOOP_SECS as f32, amplitude);
            assert!(
                (start.height - end.height).abs() < 1e-2,
                "{start:?} {end:?}"
            );
            assert!(start.height.abs() <= amplitude);
        }
    }

    /// The bug caught: a rise that is not the speed of the height, which would drag a boat
    /// against the water instead of with it.
    #[test]
    fn the_rise_is_how_fast_the_height_changes() {
        let amplitude = amplitude(0.5);
        let dt = 1e-2;
        for (x, z, t) in [(0.0, 0.0, 3.0), (20.0, 5.0, 100.0), (-7.0, 31.0, 400.0)] {
            let before = swell(x, z, t - dt, amplitude).height;
            let after = swell(x, z, t + dt, amplitude).height;
            let rise = swell(x, z, t, amplitude).rise;
            let measured = (after - before) / (2.0 * dt);
            assert!((rise - measured).abs() < 0.02, "{rise} {measured}");
        }
    }

    /// The bug caught: a storm no rougher than fair weather, or a sea that jumps to the storm's
    /// swell the moment the weather turns.
    #[test]
    fn a_storm_swell_is_higher_than_a_fair_one_and_grows_into_it() {
        let fair = Sea::settled(WeatherKind::Clear).amplitude();
        let rain = Sea::settled(WeatherKind::Rain).amplitude();
        let storm = Sea::settled(WeatherKind::Thunder).amplitude();
        assert!(
            0.0 < fair && fair < rain && rain < storm,
            "{fair} {rain} {storm}"
        );
        assert_eq!(Sea::STILL.amplitude(), 0.0);

        let mut sea = Sea::settled(WeatherKind::Clear);
        sea.follow(WeatherKind::Thunder, 1.0);
        let a_second = sea.amplitude();
        assert!(fair < a_second && a_second < storm, "{a_second}");
        for _ in 0..120 {
            sea.follow(WeatherKind::Thunder, 1.0);
        }
        assert_eq!(sea.amplitude(), storm);
    }

    fn water(chunks: &mut ChunkMap, lo: IVec3, hi: IVec3) {
        chunks.fill_box(lo, hi, BlockId::Water);
    }

    /// The bug caught: a swell on a pond or in the shallows, or none on the open sea.
    #[test]
    fn the_open_sea_swells_a_pond_does_not_and_a_basin_a_little() {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-96, -32, -96), IVec3::new(95, 31, 95));
        chunks.fill_box(
            IVec3::new(-96, -24, -96),
            IVec3::new(95, -1, 95),
            BlockId::Stone,
        );
        // the open sea, deep and wide, to the west
        let sea_floor = -(OPEN as i32) - 4;
        water(
            &mut chunks,
            IVec3::new(-96, sea_floor, -96),
            IVec3::new(-1, -1, 95),
        );
        // a pond, two blocks deep, and a deep basin, narrower than the fetch, to the east
        water(
            &mut chunks,
            IVec3::new(20, -2, -40),
            IVec3::new(26, -1, -34),
        );
        chunks.fill_box(
            IVec3::new(30, -12, 10),
            IVec3::new(45, -1, 25),
            BlockId::Water,
        );
        let at = |x: f32, z: f32| Vec3::new(x, -0.1, z);
        let open = openness(&chunks, at(-48.0, 0.0));
        let pond = openness(&chunks, at(23.0, -37.0));
        let basin = openness(&chunks, at(37.0, 17.0));
        let land = openness(&chunks, Vec3::new(60.0, 1.0, 60.0));
        assert!(open > 0.99, "{open}");
        assert_eq!(pond, 0.0);
        assert_eq!(land, 0.0);
        assert!(0.0 < basin && basin < open * 0.5, "{basin}");
    }
}
