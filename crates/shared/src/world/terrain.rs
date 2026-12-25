use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use crate::world::simplex::SuperSimplex;
use bevy::math::{DVec3, IVec2};
use noise::NoiseFn;
use serde::{Deserialize, Serialize};

pub use super::biome::vanilla::{COAST, HIGH_MOUNTAIN_FROM, MOUNTAIN_FROM};
use super::{
    splitmix64, BiomeId, BiomeSet, Biomes, Carve, ClimatePoint, Pick, Relief, Sheets, Spires,
    SEA_DEPTH_SPAN,
};

mod coast;
mod islands;
mod wonders;

use coast::{square_hash, unit, CoastNoises, COAST_GRID, SHELF_BLOCKS, SHORE_OUT};
#[cfg(test)]
use islands::SEAMOUNT_CELL;
use islands::{terrain_number, GREEN_LINE, ISLES_WAVELENGTH};
use wonders::WonderNoises;
pub use wonders::{BarrierReef, BlueHole, BARRIER_REEF_CELL, BLUE_HOLE_CELL};

/// Water fills every column up to this height.
pub const SEA_LEVEL: i32 = 62;

/// From this height the mountains are snowy, give or take a few blocks from a column to the
/// next, and what falls from the sky is snow: the server's generation, the client's sounds and
/// its shaders (`chunk.wesl`, `precipitation.wesl`, held to it by a test) all go by it.
pub const SNOW_LINE: i32 = 122;
/// From this height, or that of the snow, the ground is bare stone.
pub const STONE_LINE: i32 = 104;

/// The climate parameters: their distance from one extreme to the other, which sets the size of
/// the biomes, and their octaves. Each is spread evenly over `[-1, 1]` (`Remap`).
const TEMPERATURE_WAVELENGTH: f64 = 3600.0;
const HUMIDITY_WAVELENGTH: f64 = 2800.0;
const CONTINENTALNESS_WAVELENGTH: f64 = 3600.0;
const EROSION_WAVELENGTH: f64 = 1400.0;
const WEIRDNESS_WAVELENGTH: f64 = 1000.0;
/// The weight of each octave of a parameter against the previous one. The temperature and the
/// humidity keep to the usual half, so that the climate changes over large regions; the others
/// take more, so that their fine octaves fray the borders of the biomes they set.
const CLIMATE_PERSISTENCE: f64 = 0.5;
const SHAPE_PERSISTENCE: f64 = 0.6;

/// Shares the climates several biomes claim between them (`Biomes::pick`), in patches this wide.
const SELECTOR_WAVELENGTH: f64 = 600.0;
/// Picks the sub-biomes, in patches this wide, deep enough inside their parent.
const PATCHES_WAVELENGTH: f64 = 90.0;
/// How deep inside its parent a column must be for a sub-biome to take it.
const SUB_BIOME_DEPTH: f32 = 0.6;
/// How far inside a biome its heart starts, in units of the parameters: `depth_in_biome` grows
/// from 0 on its border to 1 there.
const HEART_MARGIN: f64 = 0.15;

/// The climate is read away from the column, moved by three layers of warp, the coarsest
/// first, each read where the previous one led: (wavelength, amplitude in blocks, octaves). The
/// coarse layers bend whole biomes into arms and bays, the fine one frays their borders.
const WARPS: [(f64, f64, u64); 3] = [(1600.0, 320.0, 3), (250.0, 60.0, 3), (48.0, 8.0, 2)];
/// The climate is computed on the corners of cells of this many blocks, and interpolated
/// within them: it changes over tens of blocks at least, and the warps and the parameters are
/// most of the cost of a column.
const CLIMATE_CELL: i32 = 4;
/// The climate a biome is picked by is moved by up to this much, by a white noise, on each
/// parameter but the continentalness: across a border, columns of either biome mingle.
const DITHER: f64 = 0.02;

/// Height of the land around which the hills rise and sink, and how far it rises from there
/// far inland.
const LAND_HEIGHT: f64 = 67.0;
const INLAND_RISE: f64 = 6.0;
const HILLS_WAVELENGTH: f64 = 180.0;
/// How far the hills rise above and sink below the land, where the erosion is highest and where
/// it is lowest.
const HILLS_FLAT: f64 = 4.0;
const HILLS_ROUGH: f64 = 16.0;

/// Where the mountain ranges stand: along the lines where a slow noise crosses zero, so that
/// they form long winding chains. `RANGES_FROM` and `RANGES_FULL` are values of
/// `1 - |noise|`: they set how wide a chain is. The ranges stay inland, fading out toward the
/// coast, and sink where the land is eroded.
const RANGES_WAVELENGTH: f64 = 1600.0;
const RANGES_FROM: f64 = 0.76;
const RANGES_FULL: f64 = 0.93;
/// The ranges fade in over this much continentalness from the coast inland.
const RANGES_INLAND: (f64, f64) = (0.1, 0.35);
/// The ranges are whole up to the first erosion and gone from the second.
const RANGES_EROSION: (f64, f64) = (0.1, 0.75);
/// Height by which a whole range lifts the land, then height of its ridges above that.
const RANGES_LIFT: f64 = 14.0;
const RIDGES_HEIGHT: f64 = 80.0;
const RIDGES_WAVELENGTH: f64 = 320.0;

/// Rivers run along the lines where a noise crosses zero, `|noise|` measuring how far a
/// column is from one: below `RIVER_BED` the bed lies `RIVER_DEPTH` under the sea level, and
/// the banks rise evenly to just above the sea at `RIVER_BANK`. Beyond, the land may rise no higher
/// than `VALLEY_SLOPE` per unit of that measure: high land is cut by a wide valley, low land
/// keeps its shape. Their water is the sea's: it stays at the sea level.
const RIVERS_WAVELENGTH: f64 = 500.0;
const RIVER_BED: f64 = 0.010;
const RIVER_BANK: f64 = 0.030;
const RIVER_DEPTH: f64 = 4.0;
const VALLEY_SLOPE: f64 = 300.0;

/// Lakes fill bowls around the peaks of a noise: `LAKE_DEPTH` under the sea level where it
/// reaches `LAKES_FULL`, the land around rising no higher than `LAKE_SLOPE` per unit of it
/// below, and the bed sinking `LAKE_DEEPENING` per unit of it above, so that the middle of a
/// big lake is deep. A bowl dug in high land stays dry, a smooth hollow.
const LAKES_WAVELENGTH: f64 = 200.0;
const LAKES_FULL: f64 = 0.55;
const LAKE_DEPTH: f64 = 5.0;
const LAKE_SLOPE: f64 = 150.0;
const LAKE_DEEPENING: f64 = 80.0;

/// Ground under the water rises and sinks by up to `BED_ROUGHNESS` with a noise, fully once it
/// lies `BED_ROUGHNESS_FROM` under the sea level and less above, so that no bed is flat and
/// no bump reaches the surface.
const BED_WAVELENGTH: f64 = 40.0;
const BED_ROUGHNESS: f64 = 5.0;
const BED_ROUGHNESS_FROM: f64 = 10.0;

/// The sea floor sinks from just below the sea at the coast to this depth below it, as the
/// continentalness falls from the coast to its lowest.
const OCEAN_DEPTH: f64 = 28.0;
/// Continentalness over which the land slopes down into the sea, on each side of the coast.
const COAST_WIDTH: f64 = 0.05;

/// The sea floor of the worlds of the Atlas biomes (`SeaRelief`), a continental margin, by the
/// continentalness under the coast: the shelf falls gently from the coast to `SHELF_DEPTH`
/// under the sea at its edge, `SHELF_WIDTH` under the coast give or take `SHELF_WANDER` (a
/// noise of `SHELF_WAVELENGTH`), then the slope falls steeply across `SLOPE_WIDTH` to the
/// abyssal plain, around `PLAIN_FLOOR`, which rolls by up to `PLAIN_ROLL` over
/// `PLAIN_WAVELENGTH`.
const SHELF_DEPTH: f64 = 20.0;
const SHELF_WIDTH: f64 = 0.22;
const SHELF_WANDER: f64 = 0.06;
const SHELF_WAVELENGTH: f64 = 900.0;
const SLOPE_WIDTH: f64 = 0.08;
const PLAIN_FLOOR: f64 = -20.0;
const PLAIN_ROLL: f64 = 4.0;
/// The seamounts rise from the plain, the slope and the outer shelf, from `MOUNTS_FROM` under
/// the coast in continentalness: the narrow seas have their islands too.
const MOUNTS_FROM: f64 = 0.1;
const PLAIN_WAVELENGTH: f64 = 300.0;
/// Canyons cut the shelf's edge and the slope along the lines where a noise of this wavelength
/// crosses zero, as the canyons of the land do (`CANYON_BLOCKS`), `SEA_CANYON_WIDTH` wide and
/// down to `SEA_CANYON_DEPTH` deeper, never under the plain, where a noise of
/// `GATES_WAVELENGTH` lets them.
const SEA_CANYONS_WAVELENGTH: f64 = 640.0;
const SEA_CANYON_WIDTH: f64 = 40.0;
const SEA_CANYON_DEPTH: f64 = 30.0;
/// Trenches follow the lines of a noise of this wavelength in the deep ocean, from
/// `TRENCH_FROM` of continentalness under the coast, where a noise of `GATES_WAVELENGTH` lets
/// them: `TRENCH_WIDTH` wide, down to `TRENCH_FLOOR`.
const TRENCHES_WAVELENGTH: f64 = 2400.0;
const TRENCH_FROM: f64 = 0.42;
const TRENCH_WIDTH: f64 = 70.0;
const TRENCH_FLOOR: f64 = -46.0;
const GATES_WAVELENGTH: f64 = 2400.0;
/// The continentalness the land of the islands and the top of the cliffs of the Atlas is given
/// its biome by: that of the land just behind the shores, whose biomes stand on the water.
const COAST_LAND: f64 = COAST + 0.05;
/// And the continentalness the water of the coves cut into the land is given its biome by: that
/// of the sea just off the coast.
const COAST_SEA: f64 = COAST - 0.01;

/// No surface of a world of the Atlas biomes lies lower than this: the floor of a trench, with
/// its bed lowered by the whole roughness. It lies over the lakes of lava of the caves and
/// over the bedrock (`depths`), checked where the server makes the chunks.
pub const LOWEST_SEA_FLOOR: i32 = (TRENCH_FLOOR - BED_ROUGHNESS) as i32;

/// How far the archipelago shifts the continentalness down, toward the sea.
const ARCHIPELAGO_SHIFT: f64 = 0.35;
/// How much larger the biomes of the large biomes are.
const LARGE_BIOMES_SCALE: f64 = 2.0;

/// The reliefs of the biomes (`Relief`) are read on the corners of cells of this many blocks,
/// every fourth corner of the climate's: each corner holds the relief of the biome its climate
/// picks there (with its border and sub-biomes, before rivers and altitude). A column blends the
/// reliefs of the corners within `RELIEF_REACH` of it along each axis, each weighing less the
/// farther it is: across a border the relief fades in over `RELIEF_CELL + RELIEF_REACH` blocks,
/// by a thirty-second of its rise per block at most, a slope and never a wall.
const RELIEF_CELL: i32 = 16;
const RELIEF_REACH: i32 = 2 * RELIEF_CELL;
/// Relief corners a world keeps once computed, each read by every column within its reach.
const KEPT_RELIEF_CORNERS: usize = 1 << 18;
/// Dunes run across the wind of the world, their crests moved by up to this many of their
/// wavelengths by a noise this wide, and lowered by up to `DUNE_UNEVEN` of their height by a
/// noise this wide. A dune rises over `DUNE_WINDWARD` of its wavelength and falls over the rest.
const DUNE_BEND: f64 = 1.5;
const DUNE_BEND_WAVELENGTH: f64 = 360.0;
const DUNE_UNEVEN: f64 = 0.4;
const DUNE_CREST_WAVELENGTH: f64 = 150.0;
const DUNE_WINDWARD: f64 = 0.7;
/// Canyons follow the lines where a noise of this wavelength crosses zero, a column lying
/// `CANYON_BLOCKS` blocks away from one per unit of `|noise|` (its mean slope there, measured),
/// their floor spanning this share of their width.
const CANYONS_WAVELENGTH: f64 = 480.0;
const CANYON_BLOCKS: f64 = 200.0;
const CANYON_FLOOR_SHARE: f64 = 0.6;
/// A spire's radius and height are its relief's times `0.6` to `1`, its sides bulged in three
/// lobes by up to this share of its radius.
const SPIRE_LOBES: f64 = 0.3;

/// On the ball of a round world the noises are read in three dimensions, whose SuperSimplex is
/// flatter and wider than that of the plane: raised and tightened by these, measured, it spreads
/// and slopes as much, and what is tuned on flat land (the width of a river, of a range) holds.
const BALL_AMPLITUDE: f64 = 1.24;
const BALL_FREQUENCY: f64 = 1.126;
/// The parameters of a round world are measured on a grid of this many columns along each side
/// of each of its sheets (`Remap::over`).
const BALL_SAMPLES: i32 = 40;

/// Around the corners of the sheets, where the Bounds stand, the land sinks into the deep sea:
/// wholly nearer than the first, not farther than the second, in blocks.
const BOUNDS_SEA: (f64, f64) = (260.0, 640.0);
/// How far from a corner whatever is built stays, at least.
const BOUNDS_CLEAR: f32 = 420.0;

/// No surface lies lower than this: every noise is within `[-1, 1]`, and the deepest ground is
/// the middle of a lake at the peak of its noise, with its bed lowered by the whole roughness.
/// The sea floor and the river beds stop higher (`surface_bounds_hold` checks them all).
pub const LOWEST_SURFACE: i32 =
    (SEA_LEVEL as f64 - LAKE_DEPTH - LAKE_DEEPENING * (1.0 - LAKES_FULL) - BED_ROUGHNESS) as i32;
/// No surface lies higher than this: the highest hill of the roughest land far inland, under a
/// mountain range at its fullest, on its highest ridge. Rivers, lakes and the sea only lower
/// the land.
pub const HIGHEST_SURFACE: i32 =
    (LAND_HEIGHT + INLAND_RISE + HILLS_ROUGH + RANGES_LIFT + RIDGES_HEIGHT) as i32;

// Salts: each noise of a world takes its seed from `(seed, salt, octave)`.
const SALT_TEMPERATURE: u64 = 1;
const SALT_HUMIDITY: u64 = 2;
const SALT_HILLS: u64 = 5;
const SALT_RANGES: u64 = 7;
const SALT_RIDGES: u64 = 8;
const SALT_RIVERS: u64 = 9;
const SALT_LAKES: u64 = 10;
const SALT_BEDS: u64 = 11;
const SALT_CONTINENTALNESS: u64 = 12;
const SALT_EROSION: u64 = 13;
const SALT_WEIRDNESS: u64 = 14;
const SALT_SELECTOR: u64 = 15;
const SALT_PATCHES: u64 = 16;
/// Each layer of warp takes two salts from here, one per axis.
const SALT_WARP: u64 = 20;
const SALT_DITHER: u64 = 30;
const SALT_DUNE_BEND: u64 = 40;
const SALT_DUNE_CREST: u64 = 41;
const SALT_CANYONS: u64 = 42;
const SALT_SPIRES: u64 = 43;
const SALT_WIND: u64 = 44;
const SALT_SHELF: u64 = 45;
const SALT_PLAIN: u64 = 46;
const SALT_SEA_CANYONS: u64 = 47;
const SALT_SEA_CANYON_GATE: u64 = 48;
const SALT_TRENCHES: u64 = 49;
const SALT_TRENCH_GATE: u64 = 50;
const SALT_SEAMOUNTS: u64 = 51;
const SALT_ISLES: u64 = 59;

/// How the world of a seed is shaped beyond its seed: chosen when it is created, saved with it,
/// and sent to the clients that join it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldGenSettings {
    pub preset: WorldPreset,
    /// Whether villages are built in the world. A new world has them; a world saved before
    /// they were has not, so that none is cut by the chunks it already holds.
    #[serde(default)]
    pub villages: bool,
    /// Whether dungeons are built in the world, likewise.
    #[serde(default)]
    pub dungeons: bool,
    /// Whether the underground goes down to -64 (`depths::Underground`), likewise: a world
    /// saved before keeps its bedrock at 0, so that what it generates meets what it holds.
    #[serde(default)]
    pub deep: bool,
    /// Where the great structures (a buried temple, a fallen fortress, a sunken city) are kept
    /// from: the regions of the dungeons, as `[x, z]`, that already held chunks when a game
    /// that knew them first loaded the world, so that none is cut by a chunk generated before.
    /// A new world keeps none; a world saved before them has `None` until its server measures
    /// it, and has no great structure meanwhile.
    #[serde(default)]
    pub great_structures: Option<Vec<[i32; 2]>>,
    /// The set of biomes the world is generated with: the Atlas set for a new world, the Classic
    /// set for a world saved before the sets, so that what it generates meets what it holds.
    #[serde(default = "BiomeSet::legacy")]
    pub biomes: BiomeSet,
    /// Whether the Earth is round (`globe`): its ground is then the six sheets of `land`. A new
    /// world is; a world saved before keeps its flat land, that nothing in it moves.
    #[serde(default)]
    pub round: bool,
}

impl Default for WorldGenSettings {
    /// The settings of a new world of the default type.
    fn default() -> Self {
        Self {
            preset: WorldPreset::default(),
            villages: true,
            dungeons: true,
            deep: true,
            great_structures: Some(Vec::new()),
            biomes: BiomeSet::Atlas,
            round: true,
        }
    }
}

impl WorldGenSettings {
    /// The settings of a world of the default type whose land is flat, as that of the worlds made
    /// before the round ones: the tests and the benches know places of its seeds.
    pub fn flat() -> Self {
        Self {
            round: false,
            ..Self::default()
        }
    }

    /// The settings of a world saved before its generation settings were: the default type,
    /// without villages nor dungeons, shallow, its great structures to be measured, of the
    /// Classic biomes.
    pub fn legacy() -> Self {
        Self {
            villages: false,
            dungeons: false,
            deep: false,
            great_structures: None,
            biomes: BiomeSet::legacy(),
            round: false,
            ..Self::default()
        }
    }

    /// The settings of a world of the single-file formats: the default type, shallow, its
    /// great structures to be measured, of the Classic biomes.
    pub fn single_file() -> Self {
        Self {
            deep: false,
            great_structures: None,
            biomes: BiomeSet::legacy(),
            round: false,
            ..Self::default()
        }
    }

    /// The sheets of the Earth, where it is round: never in the void, whose maps are flat.
    pub fn land(&self) -> Option<crate::world::Sheets> {
        (self.round && self.preset != WorldPreset::Void).then(crate::world::Sheets::earth)
    }

    /// How deep the underground of the world goes.
    pub fn underground(&self) -> crate::world::depths::Underground {
        crate::world::depths::Underground::of(self.deep)
    }

    /// The wind rivers of the sky of the world of `seed`: every kind of world has them but the
    /// void, whose maps (the official network's) have a sky of their own.
    pub fn wind_rivers(&self, seed: u32) -> Option<crate::world::WindRivers> {
        (self.preset != WorldPreset::Void)
            .then(|| crate::world::WindRivers::of(seed).over(self.land()))
    }

    /// The currents of the sea of the world of `seed`: every kind of world has them but the
    /// void, whose maps have no sea of their own.
    pub fn sea_currents(&self, seed: u32) -> Option<crate::world::SeaCurrents> {
        (self.preset != WorldPreset::Void).then(|| crate::world::SeaCurrents::of(seed))
    }
}

/// The kinds of worlds.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum WorldPreset {
    #[default]
    Default,
    /// Biomes twice as large, and continents with them.
    LargeBiomes,
    /// Islands scattered over a wide sea.
    Archipelago,
    /// One biome everywhere, by its key.
    SingleBiome(String),
    /// No terrain at all: the engine makes empty chunks, which the worldgen mods fill (the
    /// maps of the official network). Neither villages, dungeons nor animals.
    Void,
}

impl WorldPreset {
    /// The names a world type is typed as: `single_biome` is followed by `:<biome>`.
    pub const NAMES: [&'static str; 5] = [
        "default",
        "large_biomes",
        "archipelago",
        "single_biome",
        "void",
    ];

    /// `default`, `large_biomes`, `archipelago`, `single_biome:<biome>` or `void`.
    pub fn name(&self) -> String {
        match self {
            WorldPreset::Default => "default".into(),
            WorldPreset::LargeBiomes => "large_biomes".into(),
            WorldPreset::Archipelago => "archipelago".into(),
            WorldPreset::SingleBiome(key) => format!("single_biome:{key}"),
            WorldPreset::Void => "void".into(),
        }
    }

    /// The preset named `name`, as `name` writes it; the biome of a single biome is checked
    /// against the biomes of the world when it is built.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim() {
            "" | "default" => Some(WorldPreset::Default),
            "large_biomes" => Some(WorldPreset::LargeBiomes),
            "archipelago" => Some(WorldPreset::Archipelago),
            "void" => Some(WorldPreset::Void),
            other => other
                .strip_prefix("single_biome:")
                .filter(|key| !key.is_empty())
                .map(|key| WorldPreset::SingleBiome(key.to_string())),
        }
    }
}

/// What the noises decide for one world column, before it is filled with blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnShape {
    /// Height of the surface block.
    pub height: i32,
    pub biome: BiomeId,
    /// How far the column lies inside its biome, in `[0, 1]`: 0 at its border, 1 at its heart.
    pub depth_in_biome: f32,
    /// The part of the sea floor the column is, on the sea side of the coast of a world of the
    /// Atlas biomes (`SeaRelief`), or of its cliffs on either side: its ground and its life
    /// follow it. `None` elsewhere.
    pub seabed: Option<Seabed>,
    /// The cells of the column left open under its surface, if any: an arch through a sea
    /// stack, a sea cave in a cliff (`Hollow`).
    pub hollow: Option<Hollow>,
}

/// The cells of a column from `from` to `to`, both included, left open under its surface: water
/// up to the sea level, air over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hollow {
    pub from: i16,
    pub to: i16,
}

impl Hollow {
    /// Whether the cell at height `y` is open.
    pub fn contains(&self, y: i32) -> bool {
        (i32::from(self.from)..=i32::from(self.to)).contains(&y)
    }
}

/// The parts of the sea floor of a world of the Atlas biomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seabed {
    /// The gentle shallows along the coasts, down to the edge of the shelf.
    Shelf,
    /// The steep fall from the edge of the shelf to the abyssal plain, and the canyons cut in it.
    Slope,
    /// The abyssal plain.
    Plain,
    /// A seamount rising from the plain, under the sea or out of it as an island, or an islet of
    /// an archipelago.
    Seamount,
    /// A trench sunk into the plain.
    Trench,
    /// A sea cliff: its top, its face, the shingle at its foot and the rocks under it, its
    /// stacks and arches.
    Cliff,
    /// The beach of a cove between the headlands of the cliffs, and the sand under its water.
    Cove,
    /// A volcanic island: its cone of bare rock, its black beaches, the pillows of basalt under
    /// the sea.
    Volcano,
    /// The middle of the floor of a volcano's crater, a pool of lava.
    Crater,
    /// An islet of sand on the ring of an atoll.
    Atoll,
    /// The crest of coral of a barrier reef, or the rim of a blue hole (`wonders`).
    Reef,
    /// The shaft of a blue hole, its walls and its floor.
    BlueHole,
}

impl Seabed {
    /// Whether a column of this part keeps the biome of its sea above the water: the islets of
    /// an atoll, of the warm sea around them; the land of the others takes the biome of the
    /// coast of its climate.
    fn keeps_sea_biome(self) -> bool {
        self == Seabed::Atoll
    }
}

/// Where a noise is read: at a place of flat land, or at a point of the ball of a round world, in
/// blocks from its middle.
#[derive(Debug, Clone, Copy)]
enum Spot {
    Flat(f64, f64),
    Ball(DVec3),
}

impl std::ops::Mul<f64> for Spot {
    type Output = Spot;

    fn mul(self, by: f64) -> Spot {
        match self {
            Spot::Flat(x, z) => Spot::Flat(x * by, z * by),
            Spot::Ball(at) => Spot::Ball(at * by),
        }
    }
}

/// Octaves of SuperSimplex noise, each with twice the frequency of the previous one and
/// `persistence` times its weight, averaged so that the sum stays within `[-1, 1]`.
struct Fractal {
    /// Each octave and the offset of its coordinates: a noise is zero at its origin whatever
    /// its seed, which would make the origin of every world alike.
    octaves: Vec<(SuperSimplex, [f64; 3])>,
    frequency: f64,
    persistence: f64,
}

impl Fractal {
    fn new(seed: u32, salt: u64, octaves: u64, wavelength: f64) -> Self {
        Self::with_persistence(seed, salt, octaves, wavelength, 0.5)
    }

    fn with_persistence(
        seed: u32,
        salt: u64,
        octaves: u64,
        wavelength: f64,
        persistence: f64,
    ) -> Self {
        let octaves = (0..octaves)
            .map(|octave| {
                let hash = splitmix64(splitmix64(splitmix64(seed as u64) ^ salt) ^ octave);
                // two offsets in [0, 1024) from the low bits, which the noise seed leaves aside
                let offset = |bits: u64| (bits & 0xffff) as f64 / 64.0;
                let offset = [offset(hash), offset(hash >> 16), offset(splitmix64(hash))];
                (SuperSimplex::new((hash >> 32) as u32), offset)
            })
            .collect();
        Self {
            octaves,
            frequency: 1.0 / wavelength,
            persistence,
        }
    }

    /// The value of `octave` at `spot`, in `[-1, 1]`.
    #[inline(always)]
    fn octave((noise, [dx, dz, dy]): &(SuperSimplex, [f64; 3]), spot: Spot, by: f64) -> f64 {
        match spot {
            Spot::Flat(x, z) => noise.get([x * by + dx, z * by + dz]),
            Spot::Ball(at) => {
                let at = at * (by * BALL_FREQUENCY);
                let value = noise.get([at.x + dx, at.y + dy, at.z + dz]);
                (BALL_AMPLITUDE * value).clamp(-1.0, 1.0)
            }
        }
    }

    fn get(&self, spot: Spot) -> f64 {
        let (mut sum, mut total) = (0.0, 0.0);
        let (mut weight, mut frequency) = (1.0, self.frequency);
        for octave in &self.octaves {
            sum += weight * Self::octave(octave, spot, frequency);
            total += weight;
            weight *= self.persistence;
            frequency *= 2.0;
        }
        sum / total
    }

    /// Like `get`, but each octave folded into ridges: `(1 - |noise|)²`, highest where the
    /// noise crosses zero. In `[0, 1]`.
    fn ridged(&self, spot: Spot) -> f64 {
        let (mut sum, mut total) = (0.0, 0.0);
        let (mut weight, mut frequency) = (1.0, self.frequency);
        for octave in &self.octaves {
            let ridge = 1.0 - Self::octave(octave, spot, frequency).abs();
            sum += weight * ridge * ridge;
            total += weight;
            weight *= self.persistence;
            frequency *= 2.0;
        }
        sum / total
    }
}

/// Quantiles of the values of a `Fractal` of some octaves and persistence: a sum of octaves
/// crowds around 0, this spreads it evenly over `[-1, 1]`. The quantiles are those of any seed.
struct Remap {
    quantiles: Vec<f64>,
}

/// Steps of `Remap::quantiles`.
const QUANTILES: usize = 128;

impl Remap {
    /// The remap of the fractals of `octaves` and `persistence`, measured once per process.
    fn of(octaves: u64, persistence: f64) -> Arc<Remap> {
        type Cache = Mutex<HashMap<(u64, u64), Arc<Remap>>>;
        static CACHE: OnceLock<Cache> = OnceLock::new();
        let cache = CACHE.get_or_init(Mutex::default);
        let key = (octaves, persistence.to_bits());
        if let Some(remap) = cache.lock().unwrap().get(&key) {
            return remap.clone();
        }
        let remap = Arc::new(Remap::measure(octaves, persistence));
        cache.lock().unwrap().insert(key, remap.clone());
        remap
    }

    fn measure(octaves: u64, persistence: f64) -> Remap {
        let fractal = Fractal::with_persistence(0, 0xCDF, octaves, 1.0, persistence);
        // points far enough apart, in wavelengths, for their values to be unrelated
        let values = (0..256 * 256)
            .map(|i| fractal.get(Spot::Flat((i % 256) as f64 * 3.71, (i / 256) as f64 * 2.93)))
            .collect();
        Self::from_values(values)
    }

    /// The remap of `fractal` over a whole round world, at `spots` of it. A ball is a few
    /// wavelengths of a climate around, too few for the quantiles of any seed to be its own:
    /// with those measured on it, each has its share of the sea and of every climate.
    fn over(fractal: &Fractal, spots: &[Spot]) -> Arc<Remap> {
        let values = spots.iter().map(|&spot| fractal.get(spot)).collect();
        Arc::new(Self::from_values(values))
    }

    fn from_values(mut values: Vec<f64>) -> Remap {
        values.sort_by(f64::total_cmp);
        let last = values.len() - 1;
        let quantiles = (0..=QUANTILES)
            .map(|k| values[k * last / QUANTILES])
            .collect();
        Remap { quantiles }
    }

    /// `value` of a fractal, spread over `[-1, 1]`.
    fn apply(&self, value: f64) -> f64 {
        let q = &self.quantiles;
        let above = q.partition_point(|&quantile| quantile < value);
        let t = if above == 0 {
            0.0
        } else if above > QUANTILES {
            QUANTILES as f64
        } else {
            let (low, high) = (q[above - 1], q[above]);
            let within = if high > low {
                (value - low) / (high - low)
            } else {
                0.0
            };
            (above - 1) as f64 + within
        };
        -1.0 + 2.0 * t / QUANTILES as f64
    }
}

/// A fractal spread evenly over `[-1, 1]`.
struct Parameter {
    fractal: Fractal,
    remap: Arc<Remap>,
}

impl Parameter {
    /// `ball` are the spots of a round world it is measured at, none for flat land.
    fn new(
        seed: u32,
        salt: u64,
        octaves: u64,
        wavelength: f64,
        persistence: f64,
        ball: &[Spot],
    ) -> Self {
        let fractal = Fractal::with_persistence(seed, salt, octaves, wavelength, persistence);
        let remap = if ball.is_empty() {
            Remap::of(octaves, persistence)
        } else {
            Remap::over(&fractal, ball)
        };
        Self { fractal, remap }
    }

    fn get(&self, spot: Spot) -> f64 {
        self.remap.apply(self.fractal.get(spot))
    }

    /// The value in `[0, 1]`.
    fn unit(&self, spot: Spot) -> f64 {
        (0.5 + 0.5 * self.get(spot)).clamp(0.0, 0.999_999)
    }
}

/// `0` up to `edge0`, `1` from `edge1`, and a smooth S-curve in between; the other way round
/// when `edge1` is below `edge0`.
#[inline]
pub fn smoothstep(edge0: f64, edge1: f64, value: f64) -> f64 {
    let t = ((value - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The climate of the column `(x, z)`, interpolated between the corners of its cell, which
/// `corner` gives by their place on the grid of cells. A corner that weighs nothing is not
/// read, so a column on a corner reads only that one. `middle` is where a column is read within
/// its block (`TerrainNoises::middle`).
fn interpolated(
    x: i32,
    z: i32,
    middle: f64,
    corner: impl Fn(i32, i32) -> ClimatePoint,
) -> ClimatePoint {
    let (gx, gz) = (x.div_euclid(CLIMATE_CELL), z.div_euclid(CLIMATE_CELL));
    let cell = f64::from(CLIMATE_CELL);
    let (tx, tz) = (
        (f64::from(x.rem_euclid(CLIMATE_CELL)) + middle) / cell,
        (f64::from(z.rem_euclid(CLIMATE_CELL)) + middle) / cell,
    );
    let row = |gz: i32| {
        let near = corner(gx, gz);
        if tx == 0.0 {
            near
        } else {
            mix(&near, &corner(gx + 1, gz), tx)
        }
    };
    let near = row(gz);
    if tz == 0.0 {
        near
    } else {
        mix(&near, &row(gz + 1), tz)
    }
}

/// `a` moved toward `b` by `t`, parameter by parameter.
fn mix(a: &ClimatePoint, b: &ClimatePoint, t: f64) -> ClimatePoint {
    ClimatePoint {
        temperature: lerp(a.temperature, b.temperature, t),
        humidity: lerp(a.humidity, b.humidity, t),
        continentalness: lerp(a.continentalness, b.continentalness, t),
        erosion: lerp(a.erosion, b.erosion, t),
        weirdness: lerp(a.weirdness, b.weirdness, t),
        depth: lerp(a.depth, b.depth, t),
    }
}

#[inline]
pub fn lerp(from: f64, to: f64, t: f64) -> f64 {
    from + (to - from) * t
}

/// Spots spread over the whole of the round world `land`, as its columns are.
fn ball_spots(land: &Sheets) -> Vec<Spot> {
    let step = f64::from(land.side) / f64::from(BALL_SAMPLES);
    let along = |k: i32| (f64::from(k) + 0.5) * step - f64::from(land.half());
    (0..6)
        .flat_map(|face| {
            let centre = land.centre(face).as_dvec2();
            (0..BALL_SAMPLES * BALL_SAMPLES).map(move |k| {
                let (x, z) = (along(k % BALL_SAMPLES), along(k / BALL_SAMPLES));
                Spot::Ball(land.ground(centre.x + x, centre.y + z))
            })
        })
        .collect()
}

/// The height of a column, and whether a river runs over it.
struct Ground {
    height: f64,
    /// The height its altitude variants go by: the lower of its height and the one it would have
    /// without the relief of its biome, so that a relief that lifts the land (a plateau, a spire)
    /// keeps its biome, and one that sinks it (a canyon, a flat swamp over a range) leaves the
    /// lowlands' biome there.
    altitude: f64,
    river: bool,
    seabed: Option<Seabed>,
    /// The cells left open under its surface (`ColumnShape::hollow`).
    hollow: Option<Hollow>,
    /// How deep the water over its sea floor of the Atlas is (`ClimatePoint::depth`), before the
    /// roughness of its bed, so that the biomes of the sea do not follow its bumps: 0 elsewhere.
    depth: f64,
}

/// The noises of the sea floor of a world of the Atlas biomes (`SHELF_DEPTH` and the rest).
struct SeaRelief {
    coast: CoastNoises,
    /// The noise that rags the coasts of the islands and lays out the islets of the atolls.
    isles: Fractal,
    shelf: Fractal,
    plain: Fractal,
    canyons: Fractal,
    canyon_gate: Fractal,
    trenches: Fractal,
    trench_gate: Fractal,
    wonders: WonderNoises,
}

impl SeaRelief {
    fn new(seed: u32) -> Self {
        Self {
            coast: CoastNoises::new(seed),
            isles: Fractal::new(seed, SALT_ISLES, 2, ISLES_WAVELENGTH),
            shelf: Fractal::new(seed, SALT_SHELF, 3, SHELF_WAVELENGTH),
            plain: Fractal::new(seed, SALT_PLAIN, 2, PLAIN_WAVELENGTH),
            canyons: Fractal::new(seed, SALT_SEA_CANYONS, 2, SEA_CANYONS_WAVELENGTH),
            canyon_gate: Fractal::new(seed, SALT_SEA_CANYON_GATE, 2, GATES_WAVELENGTH),
            trenches: Fractal::new(seed, SALT_TRENCHES, 2, TRENCHES_WAVELENGTH),
            trench_gate: Fractal::new(seed, SALT_TRENCH_GATE, 2, GATES_WAVELENGTH),
            wonders: WonderNoises::new(seed),
        }
    }
}

/// How close to the line where `noise`, of two octaves of `wavelength`, crosses zero the place
/// it is read at lies, in `[0, 1]`: 1 on the line, 0 from `width / 2` blocks away, a hollow
/// whose floor spans `floor` of its width. As the canyons of the land are measured
/// (`CANYON_BLOCKS`), a unit of `|noise|` is that many blocks per `CANYONS_WAVELENGTH`.
fn along_zero(noise: f64, wavelength: f64, width: f64, floor: f64) -> f64 {
    let distance = noise.abs() * CANYON_BLOCKS * wavelength / CANYONS_WAVELENGTH;
    let half = width / 2.0;
    smoothstep(half, floor * half, distance)
}

/// The continentalness of the corners of the grid of `COAST_GRID` blocks the columns of an area
/// read (`TerrainNoises::coast_corner`), each computed once, when first read; those of a column
/// read past an edge of the sheets, at its one place, are computed each time.
struct CoastGrid<'a> {
    terrain: &'a TerrainNoises,
    first: IVec2,
    side: IVec2,
    corners: Vec<Cell<f64>>,
}

impl<'a> CoastGrid<'a> {
    /// The grid of the `width` by `depth` columns from `(x0, z0)` of `terrain`: the corners of
    /// their squares, and one more around them, which their slopes read.
    fn new(terrain: &'a TerrainNoises, (x0, z0): (i32, i32), width: i32, depth: i32) -> Self {
        let first = IVec2::new(x0, z0).div_euclid(IVec2::splat(COAST_GRID)) - 1;
        let last =
            IVec2::new(x0 + width - 1, z0 + depth - 1).div_euclid(IVec2::splat(COAST_GRID)) + 2;
        let side = last - first + 1;
        Self {
            terrain,
            first,
            side,
            corners: vec![Cell::new(f64::NAN); (side.x * side.y) as usize],
        }
    }

    fn get(&self, i: i32, j: i32) -> f64 {
        let at = IVec2::new(i, j) - self.first;
        if at.cmplt(IVec2::ZERO).any() || at.cmpge(self.side).any() {
            return self.terrain.coast_corner(i, j);
        }
        let corner = &self.corners[(at.y * self.side.x + at.x) as usize];
        if corner.get().is_nan() {
            corner.set(self.terrain.coast_corner(i, j));
        }
        corner.get()
    }
}

/// The reliefs that shape a column (by their place in `TerrainNoises::reliefs`, plus one) and
/// their weights, the neutral ones left out: those of the relief corners around it.
#[derive(Default)]
struct ReliefMix {
    parts: [(u16, f64); 16],
    len: usize,
}

impl ReliefMix {
    /// The mix of the column `(x, z)`, the relief of each corner given by `corner`, each corner
    /// weighing its share along x times its share along z. The corners are read in the same
    /// order whatever asks, so that the sums are the same to the bit.
    fn of(x: i32, z: i32, middle: f64, corner: impl Fn(i32, i32) -> u16) -> Self {
        let cell = f64::from(RELIEF_CELL);
        // the corners `RELIEF_REACH` around, each weighing `1 - distance / RELIEF_REACH`, out
        // of a total of 2 along each axis
        let shares = |v: i32| {
            let within = f64::from(v.rem_euclid(RELIEF_CELL)) + middle;
            [cell - within, 2.0 * cell - within, cell + within, within]
                .map(|weight| weight / (4.0 * cell))
        };
        const _: () = assert!(RELIEF_REACH == 2 * RELIEF_CELL);
        let (along_x, along_z) = (shares(x), shares(z));
        let (i0, j0) = (x.div_euclid(RELIEF_CELL) - 1, z.div_euclid(RELIEF_CELL) - 1);
        let mut mix = ReliefMix::default();
        for (j, wz) in (j0..).zip(along_z) {
            for (i, wx) in (i0..).zip(along_x) {
                if wx == 0.0 || wz == 0.0 {
                    continue;
                }
                let relief = corner(i, j);
                if relief == 0 {
                    continue;
                }
                let weight = wx * wz;
                match mix.parts[..mix.len].iter_mut().find(|(r, _)| *r == relief) {
                    Some(part) => part.1 += weight,
                    None => {
                        mix.parts[mix.len] = (relief, weight);
                        mix.len += 1;
                    }
                }
            }
        }
        mix
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// The relief corners `(i, j)` of a window, row by row along `i`.
struct CornerWindow {
    first: (i32, i32),
    width: i32,
    reliefs: Vec<u16>,
}

impl CornerWindow {
    fn at(&self, i: i32, j: i32) -> u16 {
        self.reliefs[((j - self.first.1) * self.width + i - self.first.0) as usize]
    }

    /// Whether every corner is of a neutral relief.
    fn is_neutral(&self) -> bool {
        self.reliefs.iter().all(|&relief| relief == 0)
    }
}

/// The lowest and the highest the land may lie once `relief` shapes it, wherever its biome
/// stands (on the plains or under a mountain range, where the relief fades out), before the
/// rivers, the lakes and the sea carve it, which only bring it nearer to the sea.
pub fn relief_bounds(relief: &Relief) -> (f64, f64) {
    const RANGE_STEPS: u32 = 10;
    const LAND_STEP: f64 = 0.5;
    let sea = SEA_LEVEL as f64;
    let raised = Carve {
        dune: 1.0,
        canyon: 0.0,
        spire: 1.0,
    };
    let sunk = Carve {
        canyon: 1.0,
        ..Carve::default()
    };
    let (mut lowest, mut highest) = (f64::MAX, f64::MIN);
    for step in 0..=RANGE_STEPS {
        let range = f64::from(step) / f64::from(RANGE_STEPS);
        for rise in [0.0, 0.5, 1.0] {
            let base = LAND_HEIGHT + INLAND_RISE * rise;
            let high = base + HILLS_ROUGH + range * (RANGES_LIFT + RIDGES_HEIGHT);
            let mut land = base - HILLS_ROUGH + range * RANGES_LIFT;
            while land <= high {
                for carve in [raised, sunk] {
                    let shaped = relief.shape(land, base, sea, carve);
                    let height = land + (1.0 - range) * (shaped - land);
                    lowest = lowest.min(height);
                    highest = highest.max(height);
                }
                land += LAND_STEP;
            }
        }
    }
    (lowest, highest)
}

/// Whether `relief` makes a relief that keeps every surface within `LOWEST_SURFACE` and
/// `HIGHEST_SURFACE`, and why not.
pub fn relief_fits(relief: &Relief) -> Result<(), String> {
    if relief.is_neutral() {
        return Ok(());
    }
    if let Some(flaw) = relief.flaw() {
        return Err(flaw);
    }
    let (lowest, highest) = relief_bounds(relief);
    // the beds under the water sink by their roughness below the land
    let floor = f64::from(LOWEST_SURFACE) + BED_ROUGHNESS;
    if lowest < floor {
        return Err(format!(
            "it may sink the land to {lowest:.1}, below {floor}, the lowest ground less the roughness of the beds"
        ));
    }
    if highest > f64::from(HIGHEST_SURFACE) {
        return Err(format!(
            "it may raise the land to {highest:.1}, above the highest ground, {HIGHEST_SURFACE}"
        ));
    }
    Ok(())
}

/// How many corners of the climate and of the coast each thread keeps for `column_shape`, by the
/// slot their place hashes to. A column reads 4 corners of the climate and 12 of the coast, which
/// its neighbours read too: the land painted around the player of a round Earth reads them a
/// row of columns after the other, and the light of the meshing a chunk column after the other.
const KEPT_CORNERS: usize = 4096;

thread_local! {
    /// The climate of the corners read last, by terrain and corner (`corner_climate`).
    static CLIMATE_CORNERS: RefCell<Vec<(u64, i32, i32, ClimatePoint)>> =
        const { RefCell::new(Vec::new()) };
    /// The continentalness of the corners of the coast read last (`coast_corner`).
    static COAST_CORNERS: RefCell<Vec<(u64, i32, i32, f64)>> = const { RefCell::new(Vec::new()) };
}

/// The value of the corner `(i, j)` of the terrain numbered `number`, kept in `kept` by this
/// thread, or `make` gives it and it is kept. Every value kept is a pure function of the terrain
/// and the corner, so a column reads the same as without them.
fn kept_corner<T: Copy>(
    kept: &'static std::thread::LocalKey<RefCell<Vec<(u64, i32, i32, T)>>>,
    number: u64,
    (i, j): (i32, i32),
    make: impl FnOnce() -> T,
) -> T {
    let place = (i as u32 as u64) << 32 | j as u32 as u64;
    let slot = (splitmix64(number ^ splitmix64(place)) % KEPT_CORNERS as u64) as usize;
    let found = kept.with(|kept| {
        kept.borrow()
            .get(slot)
            .filter(|(of, x, z, _)| (*of, *x, *z) == (number, i, j))
            .map(|(.., value)| *value)
    });
    found.unwrap_or_else(|| {
        let value = make();
        kept.with(|kept| {
            let mut kept = kept.borrow_mut();
            if kept.is_empty() {
                kept.resize(KEPT_CORNERS, (u64::MAX, 0, 0, value));
            }
            kept[slot] = (number, i, j, value);
        });
        value
    })
}

/// Every noise the shape of a world depends on, built once from its seed, its settings and its
/// biomes. The server generates the terrain with them; the client, given the same, finds the
/// biome the player is in and the colour of the grass.
pub struct TerrainNoises {
    seed: u32,
    /// A number of its own, which the caches of its threads tell it by.
    number: u64,
    /// The sheets of a round world: its noises are read on their ball, its columns hashed at
    /// their one place, and a column past an edge is the one it is an alias of.
    land: Option<Sheets>,
    temperature: Parameter,
    humidity: Parameter,
    continentalness: Parameter,
    erosion: Parameter,
    weirdness: Parameter,
    selector: Parameter,
    patches: Parameter,
    warps: Vec<(Fractal, Fractal, f64)>,
    hills: Fractal,
    ranges: Fractal,
    ridges: Fractal,
    rivers: Fractal,
    lakes: Fractal,
    beds: Fractal,
    dune_bend: Fractal,
    dune_crest: Fractal,
    canyons: Fractal,
    /// The direction the wind blows the dunes along, `(cos, sin)` of its angle from x.
    wind: (f64, f64),
    /// That direction on the ball, toward one of its corners: where it would turn on itself no
    /// dune stands.
    ball_wind: DVec3,
    biomes: Arc<Biomes>,
    /// The reliefs of the biomes that have one, and the place of each biome's in it plus one, 0
    /// for none, by id: a world whose biomes have none never reads a relief corner.
    reliefs: Vec<Relief>,
    relief_of: Vec<u16>,
    /// The relief of each relief corner computed so far, by `(i, j)`.
    relief_corners: Mutex<HashMap<(i32, i32), u16>>,
    /// The climate is read at the coordinates times this.
    climate_scale: f64,
    continentalness_shift: f64,
    /// The one biome of a single biome world.
    single: Option<BiomeId>,
    river: Option<BiomeId>,
    /// Whether the world is a `WorldPreset::Void`: the engine makes no ground from the noises.
    void: bool,
    /// The noises of the sea floor of a world of the Atlas biomes that goes deep
    /// (`WorldGenSettings::deep`); the others keep the sea floor of before, by the D2 of the
    /// Living Sea (`docs/rfcs/living-sea.md`).
    sea: Option<SeaRelief>,
}

impl TerrainNoises {
    /// The noises of a new default world, of the Atlas biomes.
    pub fn new(seed: u32) -> Self {
        let settings = WorldGenSettings::default();
        Self::with(seed, &settings, Biomes::of(settings.biomes))
    }

    /// The noises of a flat world otherwise like a new one (`WorldGenSettings::flat`).
    pub fn flat(seed: u32) -> Self {
        let settings = WorldGenSettings::flat();
        Self::with(seed, &settings, Biomes::of(settings.biomes))
    }

    /// The noises of the world of `seed` and `settings`, whose biomes are `biomes`. A single
    /// biome of a key not among them falls back to the default world.
    pub fn with(seed: u32, settings: &WorldGenSettings, biomes: Arc<Biomes>) -> Self {
        let warps = WARPS
            .iter()
            .enumerate()
            .map(|(i, &(wavelength, amplitude, octaves))| {
                let salt = SALT_WARP + 2 * i as u64;
                (
                    Fractal::new(seed, salt, octaves, wavelength),
                    Fractal::new(seed, salt + 1, octaves, wavelength),
                    amplitude,
                )
            })
            .collect();
        let single = match &settings.preset {
            WorldPreset::SingleBiome(key) => biomes.id(key),
            _ => None,
        };
        let mut reliefs: Vec<Relief> = Vec::new();
        let relief_of = biomes
            .defs()
            .iter()
            .map(|def| {
                if def.relief.is_neutral() {
                    return 0;
                }
                let found = reliefs.iter().position(|relief| *relief == def.relief);
                let index = found.unwrap_or_else(|| {
                    reliefs.push(def.relief.clone());
                    reliefs.len() - 1
                });
                index as u16 + 1
            })
            .collect();
        let wind = std::f64::consts::TAU * (splitmix64(seed as u64 ^ SALT_WIND) >> 11) as f64
            / (1u64 << 53) as f64;
        let toward = |bit: u32| {
            if splitmix64(seed as u64 ^ SALT_WIND) >> bit & 1 == 0 {
                1.0
            } else {
                -1.0
            }
        };
        let ball_wind = DVec3::new(toward(0), toward(1), toward(2)).normalize();
        let land = settings.land();
        let climate_scale = if settings.preset == WorldPreset::LargeBiomes {
            1.0 / LARGE_BIOMES_SCALE
        } else {
            1.0
        };
        let spots: Vec<Spot> = land.iter().flat_map(ball_spots).collect();
        let scaled: Vec<Spot> = spots.iter().map(|&spot| spot * climate_scale).collect();
        Self {
            seed,
            number: terrain_number(),
            land,
            temperature: Parameter::new(
                seed,
                SALT_TEMPERATURE,
                4,
                TEMPERATURE_WAVELENGTH,
                CLIMATE_PERSISTENCE,
                &scaled,
            ),
            humidity: Parameter::new(
                seed,
                SALT_HUMIDITY,
                4,
                HUMIDITY_WAVELENGTH,
                CLIMATE_PERSISTENCE,
                &scaled,
            ),
            continentalness: Parameter::new(
                seed,
                SALT_CONTINENTALNESS,
                5,
                CONTINENTALNESS_WAVELENGTH,
                SHAPE_PERSISTENCE,
                &scaled,
            ),
            erosion: Parameter::new(
                seed,
                SALT_EROSION,
                4,
                EROSION_WAVELENGTH,
                SHAPE_PERSISTENCE,
                &scaled,
            ),
            weirdness: Parameter::new(
                seed,
                SALT_WEIRDNESS,
                4,
                WEIRDNESS_WAVELENGTH,
                SHAPE_PERSISTENCE,
                &scaled,
            ),
            selector: Parameter::new(seed, SALT_SELECTOR, 3, SELECTOR_WAVELENGTH, 0.5, &scaled),
            patches: Parameter::new(seed, SALT_PATCHES, 3, PATCHES_WAVELENGTH, 0.5, &spots),
            warps,
            hills: Fractal::new(seed, SALT_HILLS, 4, HILLS_WAVELENGTH),
            ranges: Fractal::new(seed, SALT_RANGES, 2, RANGES_WAVELENGTH),
            ridges: Fractal::new(seed, SALT_RIDGES, 4, RIDGES_WAVELENGTH),
            rivers: Fractal::new(seed, SALT_RIVERS, 3, RIVERS_WAVELENGTH),
            lakes: Fractal::new(seed, SALT_LAKES, 2, LAKES_WAVELENGTH),
            beds: Fractal::new(seed, SALT_BEDS, 3, BED_WAVELENGTH),
            dune_bend: Fractal::new(seed, SALT_DUNE_BEND, 2, DUNE_BEND_WAVELENGTH),
            dune_crest: Fractal::new(seed, SALT_DUNE_CREST, 2, DUNE_CREST_WAVELENGTH),
            canyons: Fractal::new(seed, SALT_CANYONS, 2, CANYONS_WAVELENGTH),
            wind: (wind.cos(), wind.sin()),
            ball_wind,
            river: biomes.id("rustcraft:river"),
            biomes,
            reliefs,
            relief_of,
            relief_corners: Mutex::default(),
            climate_scale,
            continentalness_shift: if settings.preset == WorldPreset::Archipelago {
                ARCHIPELAGO_SHIFT
            } else {
                0.0
            },
            single,
            void: settings.preset == WorldPreset::Void,
            sea: (settings.biomes == BiomeSet::Atlas && settings.deep)
                .then(|| SeaRelief::new(seed)),
        }
    }

    /// Whether the sea floor is that of the worlds of the Atlas biomes (`SeaRelief`), whose
    /// columns of the sea know their `Seabed`.
    pub fn has_sea_relief(&self) -> bool {
        self.sea.is_some()
    }

    /// No surface of the world lies lower than this: `LOWEST_SURFACE`, or `LOWEST_SEA_FLOOR`
    /// under the seas of the Atlas biomes.
    pub fn lowest_surface(&self) -> i32 {
        if self.sea.is_some() {
            LOWEST_SEA_FLOOR
        } else {
            LOWEST_SURFACE
        }
    }

    /// Whether the world is a `WorldPreset::Void`: no ground is made from these noises, which
    /// still give the biomes (the colours of the grass, the climate).
    pub fn is_void(&self) -> bool {
        self.void
    }

    /// The biomes of the world.
    pub fn biomes(&self) -> &Arc<Biomes> {
        &self.biomes
    }

    /// The sheets of a round world.
    pub fn land(&self) -> Option<&Sheets> {
        self.land.as_ref()
    }

    /// Whether something may be built on the columns from `min` to `max`, both included: always
    /// on flat land; in a round world, where they are all of one sheet and clear of the Bounds.
    pub fn may_build(&self, min: IVec2, max: IVec2) -> bool {
        self.land.as_ref().is_none_or(|land| {
            let middle = (min + max).as_vec2() / 2.0;
            land.keeps(min, max) && land.corner_gap(middle.x, middle.y).0 > BOUNDS_CLEAR
        })
    }

    /// Where a column is read within its block: at its lowest corner on flat land, at its middle
    /// in a round world, which is its middle from past an edge too.
    fn middle(&self) -> f64 {
        if self.land.is_some() {
            0.5
        } else {
            0.0
        }
    }

    /// Where the noises are read for the place `(x, z)` of the map.
    fn spot(&self, x: f64, z: f64) -> Spot {
        match &self.land {
            Some(land) => Spot::Ball(land.ground(x, z)),
            None => Spot::Flat(x, z),
        }
    }

    /// Where the noises are read for the column `(x, z)`.
    fn column_spot(&self, x: i32, z: i32) -> Spot {
        let middle = self.middle();
        self.spot(f64::from(x) + middle, f64::from(z) + middle)
    }

    /// The shape of the world column `(x, z)`: a pure function of the seed, the settings, the
    /// biomes and the coordinates. `column_shapes` gives the same for many columns at once,
    /// faster.
    pub fn column_shape(&self, x: i32, z: i32) -> ColumnShape {
        let climate = interpolated(x, z, self.middle(), |gx, gz| {
            kept_corner(&CLIMATE_CORNERS, self.number, (gx, gz), || {
                self.corner_climate(gx, gz)
            })
        });
        let relief = self
            .corner_window((x, z), 1, 1)
            .map(|window| ReliefMix::of(x, z, self.middle(), |i, j| window.at(i, j)));
        self.shape(x, z, &climate, relief.as_ref(), &|i, j| {
            kept_corner(&COAST_CORNERS, self.number, (i, j), || {
                self.coast_corner(i, j)
            })
        })
    }

    /// The shapes of the `width` by `depth` columns from `(x0, z0)`, row by row along x: those
    /// `column_shape` gives, the climate of the corners of their cells computed once.
    pub fn column_shapes(&self, (x0, z0): (i32, i32), width: i32, depth: i32) -> Vec<ColumnShape> {
        self.over_area((x0, z0), width, depth, |x, z, climate, relief, coast| {
            self.shape(x, z, climate, relief, coast)
        })
    }

    /// The heights of the surfaces of the same columns, as `column_shapes` gives them, without
    /// their biomes.
    pub fn column_heights(&self, (x0, z0): (i32, i32), width: i32, depth: i32) -> Vec<i32> {
        self.over_area((x0, z0), width, depth, |x, z, climate, relief, coast| {
            self.height(x, z, climate, relief, coast)
        })
    }

    /// `each` of the `width` by `depth` columns from `(x0, z0)`, row by row along x, given their
    /// climate, relief and coast as `column_shapes` reads them.
    fn over_area<T>(
        &self,
        (x0, z0): (i32, i32),
        width: i32,
        depth: i32,
        each: impl Fn(i32, i32, &ClimatePoint, Option<&ReliefMix>, &dyn Fn(i32, i32) -> f64) -> T,
    ) -> Vec<T> {
        if width <= 0 || depth <= 0 {
            return Vec::new();
        }
        let first = IVec2::new(x0, z0).div_euclid(IVec2::splat(CLIMATE_CELL));
        let last =
            IVec2::new(x0 + width - 1, z0 + depth - 1).div_euclid(IVec2::splat(CLIMATE_CELL));
        // one more corner past the last cell, which the columns of its far edge read
        let side = last - first + 2;
        let corners: Vec<ClimatePoint> = (0..side.x * side.y)
            .map(|i| self.corner_climate(first.x + i % side.x, first.y + i / side.x))
            .collect();
        let corner = |gx: i32, gz: i32| corners[((gz - first.y) * side.x + gx - first.x) as usize];
        let window = self.corner_window((x0, z0), width, depth);
        let coast = CoastGrid::new(self, (x0, z0), width, depth);
        let coast = |i: i32, j: i32| coast.get(i, j);
        (z0..z0 + depth)
            .flat_map(|z| (x0..x0 + width).map(move |x| (x, z)))
            .map(|(x, z)| {
                let relief = window
                    .as_ref()
                    .map(|window| ReliefMix::of(x, z, self.middle(), |i, j| window.at(i, j)));
                let climate = interpolated(x, z, self.middle(), corner);
                each(x, z, &climate, relief.as_ref(), &coast)
            })
            .collect()
    }

    /// The relief corners the columns of the `width` by `depth` area from `(x0, z0)` read, or
    /// `None` when none of them has a relief, which a world whose biomes have none knows without
    /// computing them.
    fn corner_window(&self, (x0, z0): (i32, i32), width: i32, depth: i32) -> Option<CornerWindow> {
        if self.reliefs.is_empty() {
            return None;
        }
        let first = (
            x0.div_euclid(RELIEF_CELL) - 1,
            z0.div_euclid(RELIEF_CELL) - 1,
        );
        let last = (
            (x0 + width - 1).div_euclid(RELIEF_CELL) + 2,
            (z0 + depth - 1).div_euclid(RELIEF_CELL) + 2,
        );
        let side = (last.0 - first.0 + 1, last.1 - first.1 + 1);
        let key = |k: i32| (first.0 + k % side.0, first.1 + k / side.0);
        let count = side.0 * side.1;
        let mut reliefs: Vec<Option<u16>> = {
            let kept = self.relief_corners.lock().unwrap();
            (0..count).map(|k| kept.get(&key(k)).copied()).collect()
        };
        // computed out of the lock: another thread may compute the same meanwhile, to the same
        let mut made = Vec::new();
        for (k, relief) in (0..count).zip(&mut reliefs) {
            if relief.is_none() {
                let (i, j) = key(k);
                let computed = self.relief_corner(i, j);
                *relief = Some(computed);
                made.push(((i, j), computed));
            }
        }
        if !made.is_empty() {
            let mut kept = self.relief_corners.lock().unwrap();
            if kept.len() + made.len() > KEPT_RELIEF_CORNERS {
                kept.clear();
            }
            kept.extend(made);
        }
        let window = CornerWindow {
            first,
            width: side.0,
            reliefs: reliefs.into_iter().map(Option::unwrap_or_default).collect(),
        };
        (!window.is_neutral()).then_some(window)
    }

    /// The relief (by its place in `reliefs` plus one, 0 for none) of the biome the climate
    /// picks at the relief corner `(i, j)`, without its dithering, rivers and altitude.
    fn relief_corner(&self, i: i32, j: i32) -> u16 {
        let biome = match self.single {
            Some(single) => single,
            None => {
                let (x, z) = (i * RELIEF_CELL, j * RELIEF_CELL);
                let cells = RELIEF_CELL / CLIMATE_CELL;
                let climate = self.corner_climate(i * cells, j * cells);
                let spot = self.spot(f64::from(x), f64::from(z));
                let selector = self.selector.unit(spot * self.climate_scale);
                self.local_biome(spot, self.biomes.pick(&climate, selector))
                    .0
            }
        };
        self.relief_of[biome.0 as usize]
    }

    /// The climate of the column `(x, z)`, as its biome is picked by.
    pub fn climate_at(&self, x: i32, z: i32) -> ClimatePoint {
        interpolated(x, z, self.middle(), |gx, gz| self.corner_climate(gx, gz))
    }

    /// The climate of the corner `(gx, gz)` of the cells of `CLIMATE_CELL` blocks.
    fn corner_climate(&self, gx: i32, gz: i32) -> ClimatePoint {
        let cell = f64::from(CLIMATE_CELL);
        self.climate(f64::from(gx) * cell, f64::from(gz) * cell)
    }

    /// The height of the surface of the column `(x, z)`, as `shape` gives it.
    fn height(
        &self,
        x: i32,
        z: i32,
        climate: &ClimatePoint,
        relief: Option<&ReliefMix>,
        coast: &dyn Fn(i32, i32) -> f64,
    ) -> i32 {
        let spot = self.column_spot(x, z);
        let IVec2 { x, y: z } = self
            .land
            .as_ref()
            .map_or(IVec2::new(x, z), |land| land.column(IVec2::new(x, z)));
        let ground = self.ground((x, z), spot, climate, relief, coast);
        ground.height.round() as i32
    }

    /// The shape of the column `(x, z)` of climate `climate` and relief `relief`; `coast` gives
    /// the continentalness of the corners of the grid the coasts are measured on
    /// (`TerrainNoises::coast_corner`).
    fn shape(
        &self,
        x: i32,
        z: i32,
        climate: &ClimatePoint,
        relief: Option<&ReliefMix>,
        coast: &dyn Fn(i32, i32) -> f64,
    ) -> ColumnShape {
        let spot = self.column_spot(x, z);
        // the column by its one place, which its hashes are of
        let IVec2 { x, y: z } = self
            .land
            .as_ref()
            .map_or(IVec2::new(x, z), |land| land.column(IVec2::new(x, z)));
        let ground = self.ground((x, z), spot, climate, relief, coast);
        let height = ground.height.round() as i32;
        // the same without a relief, as in most columns: not rounded twice
        let altitude = if ground.altitude == ground.height {
            height
        } else {
            ground.altitude.round() as i32
        };
        // the sea floor of the Atlas lies as deep as its water; the land of its islands and the
        // top of its cliffs are of the coast's land, and the water of the coves cut into the
        // land of the sea
        let continentalness = match ground.seabed {
            Some(part) if !part.keeps_sea_biome() && height >= SEA_LEVEL + 2 => {
                climate.continentalness.max(COAST_LAND)
            }
            Some(_) if height < SEA_LEVEL => climate.continentalness.min(COAST_SEA),
            _ => climate.continentalness,
        };
        let climate = &ClimatePoint {
            depth: ground.depth,
            continentalness,
            ..*climate
        };
        let (biome, depth_in_biome) = self.biome((x, z), spot, climate, altitude, ground.river);
        ColumnShape {
            height,
            biome,
            depth_in_biome,
            seabed: ground.seabed,
            hollow: ground.hollow,
        }
    }

    /// Where the climate noises are read for the place `(x, z)` of the map, moved by the warps.
    fn warped(&self, x: f64, z: f64) -> Spot {
        let mut spot = self.spot(x, z) * self.climate_scale;
        for (warp_x, warp_z, amplitude) in &self.warps {
            let (dx, dz) = (amplitude * warp_x.get(spot), amplitude * warp_z.get(spot));
            spot = match spot {
                Spot::Flat(x, z) => Spot::Flat(x + dx, z + dz),
                // out of the ball where they do not run along it: the noises are read there as well
                Spot::Ball(at) => Spot::Ball(at + DVec3::new(dx, 0.0, dz)),
            };
        }
        spot
    }

    /// The continentalness of the place `(x, z)` of the map, read at `spot` (`warped`).
    fn continentalness_in(&self, spot: Spot, x: f64, z: f64) -> f64 {
        let continentalness =
            (self.continentalness.get(spot) - self.continentalness_shift).clamp(-1.0, 1.0);
        let sunk = self.land.as_ref().map_or(0.0, |land| {
            let gap = land.corner_gap(x as f32, z as f32).0;
            smoothstep(BOUNDS_SEA.1, BOUNDS_SEA.0, f64::from(gap))
        });
        lerp(continentalness, -1.0, sunk)
    }

    fn climate(&self, x: f64, z: f64) -> ClimatePoint {
        let spot = self.warped(x, z);
        ClimatePoint {
            temperature: self.temperature.get(spot),
            humidity: self.humidity.get(spot),
            continentalness: self.continentalness_in(spot, x, z),
            erosion: self.erosion.get(spot),
            weirdness: self.weirdness.get(spot),
            depth: 0.0,
        }
    }

    /// The biome of the column `(x, z)` and how deep inside it the column is: the biome its
    /// climate falls in, its border or one of its sub-biomes, then the river over it or the
    /// variant of its altitude.
    fn biome(
        &self,
        (x, z): (i32, i32),
        spot: Spot,
        climate: &ClimatePoint,
        height: i32,
        river: bool,
    ) -> (BiomeId, f32) {
        if let Some(single) = self.single {
            return (single, 1.0);
        }
        let biomes = &self.biomes;
        let selector = self.selector.unit(spot * self.climate_scale);
        let plain = biomes.pick(climate, selector);
        let dithered = biomes.pick(&self.dithered(x, z, climate), selector);
        let dither = |pick: &super::Pick| biomes.get(pick.biome).dither;
        let pick = if dither(&plain) && dither(&dithered) {
            dithered
        } else {
            plain
        };
        let (mut biome, depth) = self.local_biome(spot, pick);
        if river && !biomes.get(biome).ground.frozen {
            if let Some(river) = self.river {
                return (river, depth);
            }
        }
        while let Some(&(_, variant)) = biomes
            .altitude_variants(biome)
            .iter()
            .find(|(from, _)| height >= *from)
        {
            biome = variant;
        }
        (biome, depth)
    }

    /// The biome of the column read at `spot` where its climate falls in `pick`, and how deep
    /// inside it the column is: the biome picked, its border or one of its sub-biomes.
    #[inline(always)]
    fn local_biome(&self, spot: Spot, pick: Pick) -> (BiomeId, f32) {
        let biomes = &self.biomes;
        let depth = smoothstep(0.0, HEART_MARGIN, pick.margin) as f32;
        let mut biome = pick.biome;
        if let Some((border, _)) = biomes
            .border(biome)
            .filter(|(_, w)| pick.border_margin < *w)
        {
            biome = border;
        } else if depth >= SUB_BIOME_DEPTH && !biomes.sub_biomes(biome).is_empty() {
            let patch = self.patches.unit(spot);
            let mut start = 0.0;
            for &(sub_biome, share) in biomes.sub_biomes(biome) {
                start += share;
                if patch < start {
                    biome = sub_biome;
                    break;
                }
            }
        }
        (biome, depth)
    }

    /// `climate`, moved on each parameter but the continentalness by a white noise of the
    /// column, up to `DITHER`.
    fn dithered(&self, x: i32, z: i32, climate: &ClimatePoint) -> ClimatePoint {
        let hash = square_hash(self.seed, SALT_DITHER, x, z);
        let jitter = |shift: u32| DITHER * ((hash >> shift & 0xffff) as f64 / 32767.5 - 1.0);
        ClimatePoint {
            temperature: climate.temperature + jitter(0),
            humidity: climate.humidity + jitter(16),
            erosion: climate.erosion + jitter(32),
            weirdness: climate.weirdness + jitter(48),
            ..*climate
        }
    }

    /// The land, made of hills over the continents, sinks smoothly into the sea floor across the
    /// coast, so that the ground never steps at the border of two biomes.
    fn ground(
        &self,
        column: (i32, i32),
        spot: Spot,
        climate: &ClimatePoint,
        relief: Option<&ReliefMix>,
        grid: &dyn Fn(i32, i32) -> f64,
    ) -> Ground {
        let continentalness = climate.continentalness;
        let rough = smoothstep(0.55, -0.55, climate.erosion);
        let hills = self.hills.get(spot);
        let base = LAND_HEIGHT + INLAND_RISE * smoothstep(0.1, 1.0, continentalness);
        let mut land = base + hills * lerp(HILLS_FLAT, HILLS_ROUGH, rough);

        let inland = smoothstep(
            COAST + RANGES_INLAND.0,
            COAST + RANGES_INLAND.1,
            continentalness,
        );
        let uneroded = smoothstep(RANGES_EROSION.1, RANGES_EROSION.0, climate.erosion);
        let chain = 1.0 - self.ranges.get(spot).abs();
        let range = smoothstep(RANGES_FROM, RANGES_FULL, chain) * inland * uneroded;
        if range > 0.0 {
            land += range * (RANGES_LIFT + RIDGES_HEIGHT * self.ridges.ridged(spot));
        }
        let bare = land;
        if let Some(relief) = relief.filter(|relief| !relief.is_empty()) {
            land = self.relieved(column, spot, land, base, range, relief);
        }

        // Rivers and lakes sink the land, fading out as it rises into the mountains
        let lowland = 1.0 - range;
        let sea = SEA_LEVEL as f64;
        let river = self.rivers.get(spot).abs();
        let valley = if river < RIVER_BANK {
            let bank = ((river - RIVER_BED) / (RIVER_BANK - RIVER_BED)).clamp(0.0, 1.0);
            lerp(sea - RIVER_DEPTH, sea + 1.0, bank)
        } else {
            sea + 1.0 + VALLEY_SLOPE * (river - RIVER_BANK)
        };
        let lake = LAKES_FULL - self.lakes.get(spot);
        let bowl = sea - LAKE_DEPTH
            + lake
                * if lake > 0.0 {
                    LAKE_SLOPE
                } else {
                    LAKE_DEEPENING
                };
        let coast = smoothstep(COAST + COAST_WIDTH, COAST - COAST_WIDTH, continentalness);
        // how far from the coast, in blocks, and its cliffs, in the worlds of the Atlas
        let shore = self
            .sea
            .as_ref()
            .and_then(|relief| self.shore(&relief.coast, column, spot, climate, grid));
        let cliff = shore.as_ref().and_then(|shore| shore.cliff.as_ref());
        let (sea_floor, seabed) = match &self.sea {
            None => {
                let depth = smoothstep(COAST, -1.0, continentalness);
                (sea - 2.0 - OCEAN_DEPTH * depth + 3.0 * hills, None)
            }
            // read only where it shapes the column
            Some(_) if coast == 0.0 && cliff.is_none() => (sea, None),
            Some(relief) => {
                let out = shore.as_ref().map(|shore| -shore.distance);
                let (floor, seabed) = self.sea_floor(
                    relief,
                    column,
                    spot,
                    climate,
                    (COAST - continentalness, out),
                    hills,
                );
                (floor, (continentalness < COAST).then_some(seabed))
            }
        };
        // the land carved by the rivers, the lakes and the sea, or by the cliffs; the higher the
        // land, the higher what is left of it: the ground, the same before the roughness of its
        // bed, and the part of the cliff it is
        let carved = |mut land: f64| {
            if let Some(cliff) = cliff {
                land = cliff.raised(land);
            }
            land = lerp(land, land.min(valley), lowland);
            land = lerp(land, land.min(bowl), lowland);
            let mut ground = lerp(land, sea_floor, coast);
            let mut part = None;
            if let Some(cliff) = cliff {
                let (sheer, of_cliff) = cliff.ground(land, sea_floor);
                ground = lerp(ground, sheer, cliff.weight);
                part = of_cliff;
            }
            let depth = sea - ground;
            if depth > 0.0 {
                let roughness = BED_ROUGHNESS * smoothstep(0.0, BED_ROUGHNESS_FROM, depth);
                (ground + roughness * self.beds.get(spot), ground, part)
            } else {
                (ground, ground, part)
            }
        };
        let (mut height, mut smooth, of_cliff) = carved(land);
        let mut seabed = of_cliff.or(seabed);
        let mut altitude = if bare < land { carved(bare).0 } else { height };
        // the stacks and the arches off the cliffs, and the caves in them
        let mut hollow = None;
        if let (Some(shore), Some(cliff)) = (&shore, cliff) {
            let base = base + hills * lerp(HILLS_FLAT, HILLS_ROUGH, rough);
            if let Some(stack) = self.stacks(column, shore.inland, cliff, base, height) {
                (height, smooth, altitude) = (stack.height, stack.height, stack.height);
                hollow = stack.hollow;
                seabed = Some(Seabed::Cliff);
            } else {
                hollow = self.sea_cave(column, shore.inland, cliff, height);
            }
        }
        // the volcanoes of the islands: forest on their lower flanks, bare rock above
        if seabed == Some(Seabed::Volcano) && height > sea + 1.5 {
            let green = lerp(GREEN_LINE.0, GREEN_LINE.1, 0.5 + 0.5 * self.beds.get(spot));
            if height < sea + green {
                seabed = Some(Seabed::Seamount);
            }
        }
        Ground {
            height,
            altitude,
            river: river < RIVER_BANK && coast < 0.5 && height.round() < sea,
            seabed,
            hollow: hollow.and_then(|(from, to): (f64, f64)| {
                let (from, to) = (from.round(), to.round());
                (from <= to && to < height.round()).then_some(Hollow {
                    from: from as i16,
                    to: to as i16,
                })
            }),
            depth: if seabed.is_some() {
                ((sea - smooth) / SEA_DEPTH_SPAN).clamp(0.0, 1.0)
            } else {
                0.0
            },
        }
    }

    /// The height of the sea floor of the column `(x, z)` read at `spot`, `under` the coast in
    /// continentalness, by `relief` (`SHELF_DEPTH` and the rest), before the roughness of its
    /// bed, and the part of it the column is.
    fn sea_floor(
        &self,
        relief: &SeaRelief,
        (x, z): (i32, i32),
        spot: Spot,
        climate: &ClimatePoint,
        (under, out): (f64, Option<f64>),
        hills: f64,
    ) -> (f64, Seabed) {
        let sea = SEA_LEVEL as f64;
        let edge = SHELF_WIDTH + SHELF_WANDER * relief.shelf.get(spot);
        // at least `SHELF_BLOCKS` of shelf where the continentalness falls fast, as far out as
        // the coasts are measured
        let under = match out {
            Some(out) if under > 0.0 => lerp(
                under.min(out * edge / SHELF_BLOCKS),
                under,
                smoothstep(SHORE_OUT - 0.1, SHORE_OUT, under),
            ),
            _ => under,
        };
        let foot = edge + SLOPE_WIDTH;
        let shelf =
            sea - 2.0 - (SHELF_DEPTH - 2.0) * (under.max(0.0) / edge).min(1.0) + 3.0 * hills;
        let plain = PLAIN_FLOOR + PLAIN_ROLL * relief.plain.get(spot);
        let down = smoothstep(edge, foot, under);
        let mut floor = lerp(shelf, plain, down);
        let mut seabed = if down < 0.1 {
            Seabed::Shelf
        } else if down < 0.9 {
            Seabed::Slope
        } else {
            Seabed::Plain
        };
        // the canyons, from a little before the edge of the shelf to a little past the foot of
        // the slope
        let across = smoothstep(edge - 0.06, edge, under) * smoothstep(foot + 0.04, foot, under);
        if across > 0.0 {
            let gate = smoothstep(0.0, 0.25, relief.canyon_gate.get(spot));
            if gate > 0.0 {
                let canyon = relief.canyons.get(spot);
                let cut = across
                    * gate
                    * along_zero(canyon, SEA_CANYONS_WAVELENGTH, SEA_CANYON_WIDTH, 0.3);
                if cut > 0.0 {
                    floor = (floor - SEA_CANYON_DEPTH * cut).max(plain.min(floor));
                    if cut > 0.3 {
                        seabed = Seabed::Slope;
                    }
                }
            }
        }
        let deep = smoothstep(TRENCH_FROM, TRENCH_FROM + 0.06, under);
        if deep > 0.0 {
            let gate = smoothstep(0.1, 0.35, relief.trench_gate.get(spot));
            if gate > 0.0 {
                let trench = relief.trenches.get(spot);
                let sink = deep * gate * along_zero(trench, TRENCHES_WAVELENGTH, TRENCH_WIDTH, 0.2);
                if sink > 0.0 {
                    floor = lerp(floor, TRENCH_FLOOR, sink);
                    if sink > 0.25 {
                        seabed = Seabed::Trench;
                    }
                }
            }
        }
        let rising = smoothstep(MOUNTS_FROM, MOUNTS_FROM + 0.06, under);
        if rising > 0.0 {
            if let Some((peak, part)) = self.seamount(relief, (x, z), spot, plain, rising) {
                if peak > floor {
                    floor = peak;
                    seabed = part;
                }
            }
        }
        self.sea_wonders(
            relief,
            (x, z),
            spot,
            climate,
            (under, out, edge),
            floor,
            seabed,
        )
    }

    /// The land `land` of the column `(x, z)`, whose base height is `base`, shaped by the
    /// reliefs of `relief` by their weights, each the height it gives less the land: they fade
    /// out where a mountain range rises (`range`), which keeps its own shape.
    fn relieved(
        &self,
        (x, z): (i32, i32),
        spot: Spot,
        land: f64,
        base: f64,
        range: f64,
        relief: &ReliefMix,
    ) -> f64 {
        let lowland = 1.0 - range;
        if lowland <= 0.0 {
            return land;
        }
        let sea = SEA_LEVEL as f64;
        let mut rise = 0.0;
        for &(place, weight) in &relief.parts[..relief.len] {
            let relief = &self.reliefs[place as usize - 1];
            let carve = Carve {
                dune: relief
                    .dunes
                    .map_or(0.0, |dunes| self.dune(spot, dunes.wavelength)),
                canyon: relief
                    .canyons
                    .map_or(0.0, |canyons| self.canyon(spot, canyons.width)),
                spire: relief
                    .spires
                    .map_or(0.0, |spires| self.spire(x, z, &spires)),
            };
            rise += weight * (relief.shape(land, base, sea, carve) - land);
        }
        land + lowland * rise
    }

    /// How high the dunes of `wavelength` stand at `spot`, in `[0, 1]`: ridges
    /// across the wind, rising gently on the side it blows from and falling steeply on the other.
    fn dune(&self, spot: Spot, wavelength: f64) -> f64 {
        let (cos, sin) = self.wind;
        let downwind = match spot {
            Spot::Flat(x, z) => x * cos + z * sin,
            Spot::Ball(at) => at.dot(self.ball_wind),
        };
        let along = downwind / wavelength + DUNE_BEND * self.dune_bend.get(spot);
        let within = along.rem_euclid(1.0);
        let rise = if within < DUNE_WINDWARD {
            within / DUNE_WINDWARD
        } else {
            (1.0 - within) / (1.0 - DUNE_WINDWARD)
        };
        let crest = 1.0 - DUNE_UNEVEN * (0.5 + 0.5 * self.dune_crest.get(spot)).clamp(0.0, 1.0);
        smoothstep(0.0, 1.0, rise) * crest
    }

    /// How deep the canyons `width` wide cut the land at `spot`, in `[0, 1]`.
    fn canyon(&self, spot: Spot, width: f64) -> f64 {
        let distance = self.canyons.get(spot).abs() * CANYON_BLOCKS;
        let half = width / 2.0;
        smoothstep(half, CANYON_FLOOR_SHARE * half, distance)
    }

    /// How high the spire of `spires` over the column `(x, z)` stands there, in `[0, 1]`: one
    /// may stand in each square of `4 * radius` blocks, wholly inside it; none in a square an
    /// edge of the sheets cuts.
    fn spire(&self, x: i32, z: i32, spires: &Spires) -> f64 {
        let cell = (4.0 * spires.radius).ceil() as i32;
        let (cx, cz) = (x.div_euclid(cell), z.div_euclid(cell));
        let hash = square_hash(self.seed, SALT_SPIRES, cx, cz);
        if unit(hash, 0) >= spires.chance {
            return 0.0;
        }
        let square = IVec2::new(cx, cz) * cell;
        if let Some(land) = &self.land {
            if !land.keeps(square, square + cell - 1) {
                return 0.0;
            }
        }
        let more = splitmix64(hash);
        let radius = spires.radius;
        // its middle, `radius` at least from the sides of the square
        let middle = (
            f64::from(cx * cell) + radius * (1.0 + 2.0 * unit(hash, 16)),
            f64::from(cz * cell) + radius * (1.0 + 2.0 * unit(hash, 32)),
        );
        let (dx, dz) = (f64::from(x) + 0.5 - middle.0, f64::from(z) + 0.5 - middle.1);
        let own = radius * (0.6 + 0.4 * unit(more, 0));
        let lobes = 1.0
            + SPIRE_LOBES
                * 0.5
                * (1.0 + (3.0 * dz.atan2(dx) + std::f64::consts::TAU * unit(more, 16)).sin());
        let reach = (dx * dx + dz * dz).sqrt() * lobes / own;
        if reach >= 1.0 {
            return 0.0;
        }
        (1.0 - reach.powi(4)) * (0.6 + 0.4 * unit(more, 32))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{tags, vanilla::*};
    use super::*;

    /// The noises of the world of `seed` of the Classic biomes, which the tests that name them
    /// read.
    fn classic(seed: u32) -> TerrainNoises {
        let settings = WorldGenSettings {
            biomes: BiomeSet::Classic,
            round: false,
            ..Default::default()
        };
        TerrainNoises::with(seed, &settings, Biomes::classic())
    }

    /// The columns just within each edge of each sheet of `land` every `step` blocks, `Bounds`
    /// apart, and the step out over it.
    fn edges(land: &Sheets, step: i32) -> Vec<(IVec2, IVec2)> {
        let (half, clear) = (land.half(), BOUNDS_SEA.1 as i32);
        (0..6)
            .flat_map(|face| {
                let centre = land.centre(face);
                [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
                    .into_iter()
                    .flat_map(move |out| {
                        (clear - half..half - clear)
                            .step_by(step as usize)
                            .map(move |along| {
                                // the columns of a sheet go from -half to half - 1
                                let edge = if out.max_element() > 0 {
                                    half - 1
                                } else {
                                    -half
                                };
                                (centre + out.abs() * edge + out.perp().abs() * along, out)
                            })
                    })
            })
            .collect()
    }

    #[test]
    fn the_land_of_a_round_world_goes_on_over_its_edges() {
        let terrain = TerrainNoises::new(42);
        let land = *terrain.land().expect("a new world is round");
        // between a column and the next: how often the biome differs, and how much the height
        let (mut over, mut within) = ([0; 3], [0; 3]);
        let count = |of: &mut [i32; 3], a: ColumnShape, b: ColumnShape| {
            of[0] += 1;
            of[1] += (a.height - b.height).abs();
            of[2] += i32::from(a.biome != b.biome);
        };
        for (edge, out) in edges(&land, 7) {
            let shape = |by: i32| {
                let at = edge + out * by;
                terrain.column_shape(at.x, at.y)
            };
            assert_eq!(land.column(edge), edge);
            let there = land.column(edge + out);
            assert_ne!(there, edge + out);
            // an alias is the column it is one of, but for the rounding of the noises read
            // from either place, which may move how deep in its biome it lies by a hair
            let (alias, past) = (terrain.column_shape(there.x, there.y), shape(1));
            assert_eq!(
                (alias.height, alias.biome, alias.seabed),
                (past.height, past.biome, past.seabed),
                "{edge}"
            );
            assert!(
                (alias.depth_in_biome - past.depth_in_biome).abs() < 1e-5,
                "{edge}"
            );
            let step = (shape(0).height - shape(1).height).abs();
            let around = (shape(-1).height - shape(0).height).abs()
                + (shape(1).height - shape(2).height).abs();
            assert!(step <= 4 + 2 * around, "{edge} {out}: a step of {step}");
            count(&mut over, shape(0), shape(1));
            count(&mut within, shape(-9), shape(-8));
        }
        let [(over_step, over_border), (step, border)] =
            [over, within].map(|[n, steps, borders]| {
                (
                    f64::from(steps) / f64::from(n),
                    f64::from(borders) / f64::from(n),
                )
            });
        assert!(over_step < 1.15 * step, "{over_step:.3} against {step:.3}");
        assert!(
            over_border < 1.3 * border,
            "{over_border:.3} against {border:.3}"
        );
    }

    #[test]
    fn an_area_over_an_edge_is_that_of_its_columns() {
        let terrain = TerrainNoises::new(42);
        let land = *terrain.land().unwrap();
        // but for the last bit of the depth, read from either side of the cells of the climate
        let same = |a: &ColumnShape, b: &ColumnShape| {
            (a.height, a.biome) == (b.height, b.biome)
                && (a.depth_in_biome - b.depth_in_biome).abs() < 1e-5
        };
        for (edge, _) in edges(&land, 1500) {
            let (x0, z0) = (edge.x - 7, edge.y - 6);
            for (i, shape) in terrain.column_shapes((x0, z0), 15, 13).iter().enumerate() {
                let at = IVec2::new(x0 + i as i32 % 15, z0 + i as i32 / 15);
                assert!(same(shape, &terrain.column_shape(at.x, at.y)), "{at}");
                let on = land.column(at);
                assert!(same(shape, &terrain.column_shape(on.x, on.y)), "{at} {on}");
            }
        }
    }

    /// The bug caught: a seed whose ball is nearly all sea, or without one of the climates.
    #[test]
    fn every_round_world_has_its_share_of_sea_and_every_biome() {
        for seed in [1, 42, 77] {
            let terrain = TerrainNoises::new(seed);
            let land = *terrain.land().unwrap();
            let biomes = terrain.biomes().clone();
            let mut seen = vec![0; biomes.defs().len()];
            let (mut wet, mut total) = (0, 0);
            for face in 0..6 {
                let low = land.centre(face) - land.half();
                for k in 0..land.side * land.side / 1024 {
                    let row = land.side / 32;
                    let at = low + IVec2::new(k % row, k / row) * 32 + 16;
                    let shape = terrain.column_shape(at.x, at.y);
                    let bounds = terrain.lowest_surface()..=HIGHEST_SURFACE;
                    assert!(bounds.contains(&shape.height));
                    seen[shape.biome.0 as usize] += 1;
                    total += 1;
                    wet += i32::from(shape.height < SEA_LEVEL);
                }
            }
            let share = f64::from(wet) / f64::from(total);
            assert!((0.25..0.5).contains(&share), "{seed}: {share:.2} of water");
            for (def, seen) in biomes.defs().iter().zip(seen) {
                assert!(seen > 0, "{seed}: no {}", def.key);
            }
        }
    }

    #[test]
    fn the_bounds_stand_in_the_deep_sea() {
        let terrain = TerrainNoises::new(42);
        let land = *terrain.land().unwrap();
        for face in 0..6 {
            for corner in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let corner = IVec2::from(corner);
                let at = land.centre(face) + corner * (land.half() - 100);
                assert!(
                    terrain.column_shape(at.x, at.y).height < SEA_LEVEL - 15,
                    "{at}"
                );
                assert!(!terrain.may_build(at - 5, at + 5));
            }
            let middle = land.centre(face);
            assert!(terrain.may_build(middle - 100, middle + 100));
            let edge = middle + IVec2::X * land.half();
            assert!(!terrain.may_build(edge - 5, edge + 5));
        }
    }

    #[test]
    fn the_shapes_of_an_area_are_those_of_its_columns() {
        let terrain = TerrainNoises::flat(42);
        // across the origin, over cells cut by the edges of the area
        let (x0, z0, width, depth) = (-7, -10, 13, 9);
        let shapes = terrain.column_shapes((x0, z0), width, depth);
        assert_eq!(shapes.len(), (width * depth) as usize);
        for (i, shape) in shapes.iter().enumerate() {
            let (x, z) = (x0 + i as i32 % width, z0 + i as i32 / width);
            assert_eq!(*shape, terrain.column_shape(x, z), "({x}, {z})");
        }
        assert!(terrain.column_shapes((0, 0), 0, 5).is_empty());
    }

    /// The bug caught: the heights read without the biomes are not those of the shapes, on a
    /// flat world or on a round one, across the edges of its sheets.
    #[test]
    fn the_heights_of_an_area_are_those_of_its_columns() {
        for seed in [1, 42, 77] {
            for terrain in [TerrainNoises::flat(seed), TerrainNoises::new(seed)] {
                let mut corners = vec![IVec2::new(-7, -10), IVec2::new(1000, -3000)];
                if let Some(land) = terrain.land() {
                    let edges = edges(land, 2000).into_iter().map(|(edge, _)| edge - 8);
                    corners.extend(edges.step_by(5));
                }
                for corner in corners {
                    let heights = terrain.column_heights((corner.x, corner.y), 16, 16);
                    for (i, height) in heights.iter().enumerate() {
                        let at = corner + IVec2::new(i as i32 % 16, i as i32 / 16);
                        let shape = terrain.column_shape(at.x, at.y);
                        assert_eq!(*height, shape.height, "seed {seed} at {at}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_climate_of_a_corner_is_its_own_and_moves_smoothly_between() {
        let terrain = TerrainNoises::flat(42);
        let cell = CLIMATE_CELL as f64;
        assert_eq!(terrain.climate_at(-8, 12), terrain.climate(-8.0, 12.0));
        assert_eq!(terrain.climate_at(-8, 12), terrain.corner_climate(-2, 3));
        let (a, b) = (terrain.climate_at(-8, 12), terrain.climate_at(-4, 12));
        let half = terrain.climate_at(-6, 12);
        assert!((half.temperature - (a.temperature + b.temperature) / 2.0).abs() < 1e-12);
        // the interpolated climate stays near the one of the column itself
        for x in -40..40 {
            let (between, exact) = (terrain.climate_at(x, 7), terrain.climate(x as f64, 7.0));
            let error = (between.temperature - exact.temperature).abs();
            assert!(error < 0.02 * cell, "{x}: {error}");
        }
    }

    #[test]
    fn the_shape_of_a_column_depends_only_on_the_seed_and_the_coordinates() {
        let first = TerrainNoises::flat(42);
        let second = TerrainNoises::flat(42);
        for (x, z) in [(0, 0), (37, -91), (-1500, -1056), (1_000_000, -1_000_000)] {
            assert_eq!(first.column_shape(x, z), second.column_shape(x, z));
        }
    }

    #[test]
    fn every_climate_parameter_is_spread_evenly() {
        let terrain = TerrainNoises::flat(42);
        let mut counts = [[0usize; 4]; 5];
        let mut samples = 0;
        for z in (-20_000..20_000).step_by(397) {
            for x in (-20_000..20_000).step_by(401) {
                let axes = terrain.climate_at(x, z).axes();
                for (parameter, count) in counts.iter_mut().enumerate() {
                    let quarter = (((axes[parameter] + 1.0) * 2.0) as usize).min(3);
                    count[quarter] += 1;
                }
                samples += 1;
            }
        }
        for (parameter, count) in counts.iter().enumerate() {
            for quarter in count {
                let share = *quarter as f64 / samples as f64;
                assert!(
                    (0.17..0.33).contains(&share),
                    "parameter {parameter}: {count:?}"
                );
            }
        }
    }

    /// The biome `id` belongs to: its parent for a sub-biome or a border, itself otherwise.
    fn parent(biomes: &Biomes, id: BiomeId) -> BiomeId {
        biomes
            .ids()
            .find(|&parent| {
                biomes.sub_biomes(parent).iter().any(|(sub, _)| *sub == id)
                    || biomes
                        .border(parent)
                        .is_some_and(|(border, _)| border == id)
            })
            .unwrap_or(id)
    }

    /// The width of the biome each column stands in, along lines of `length` blocks every
    /// `spacing`, averaged over the columns: the thin bands where two biomes meet weigh as
    /// little as they cover. Sub-biomes and borders count as their parent; rivers and mountains,
    /// which cross the biomes, as nothing; the seas as one if `one_sea`, for a set whose biomes
    /// of the sea follow the depth of their water, which the relief of the sea floor sets, as
    /// much as the climate.
    fn biome_width(terrain: &TerrainNoises, length: i32, spacing: i32, one_sea: bool) -> f64 {
        let biomes = terrain.biomes();
        let (mut squares, mut total) = (0.0, 0.0);
        for line in 0..4 {
            let z = line * spacing;
            let row: Vec<Option<BiomeId>> = (-length / 2..length / 2)
                .map(|x| parent(biomes, terrain.column_shape(x, z).biome))
                .filter(|&biome| {
                    let def = biomes.get(biome);
                    !def.has_tag(tags::RIVER) && !def.has_tag(tags::MOUNTAIN)
                })
                .map(|biome| (!one_sea || !biomes.get(biome).has_tag(tags::OCEAN)).then_some(biome))
                .collect();
            for run in row.chunk_by(|a, b| a == b) {
                squares += (run.len() as f64).powi(2);
                total += run.len() as f64;
            }
        }
        squares / total
    }

    #[test]
    fn a_biome_spans_several_hundred_blocks() {
        let width = biome_width(&TerrainNoises::flat(42), 12_000, 1500, true);
        assert!((350.0..900.0).contains(&width), "{width:.0} blocks");
    }

    #[test]
    fn the_large_biomes_are_larger() {
        let settings = WorldGenSettings {
            preset: WorldPreset::LargeBiomes,
            round: false,
            ..Default::default()
        };
        let large = TerrainNoises::with(42, &settings, Biomes::classic());
        let (large, default) = (
            biome_width(&large, 12_000, 1500, false),
            biome_width(&classic(42), 12_000, 1500, false),
        );
        // the mountains and the rivers, which are not scaled, cut the biomes as much
        assert!(large > 1.3 * default, "{large:.0} against {default:.0}");
    }

    #[test]
    fn the_borders_of_the_biomes_are_ragged() {
        // Along each border met on lines across the world, the length of the border within a
        // window of 64 blocks, against the side of the window: a straight one is 1
        let terrain = TerrainNoises::flat(42);
        let biome = |x, z| terrain.column_shape(x, z).biome;
        let (mut length, mut windows) = (0, 0);
        for z0 in (-6000..6000).step_by(1000) {
            let row: Vec<BiomeId> = (-6000..6000).map(|x| biome(x, z0)).collect();
            for (i, pair) in row.windows(2).enumerate().step_by(7) {
                if pair[0] == pair[1] || windows >= 60 {
                    continue;
                }
                let x0 = -6000 + i as i32;
                // the border cells of the window: a cell whose right or lower neighbour differs
                let mut cells = 0;
                for dz in -32..32 {
                    for dx in -32..32 {
                        let (x, z) = (x0 + dx, z0 + dz);
                        let here = biome(x, z);
                        if here != biome(x + 1, z) || here != biome(x, z + 1) {
                            cells += 1;
                        }
                    }
                }
                length += cells;
                windows += 1;
            }
        }
        assert!(windows >= 20, "{windows} borders");
        let ratio = length as f64 / (64.0 * windows as f64);
        assert!(ratio > 1.5, "{ratio:.2}");
    }

    #[test]
    fn the_ground_never_steps_at_the_border_of_two_biomes() {
        // only the mountains may be steeper
        let terrain = TerrainNoises::flat(42);
        for z in (-1024..1024).step_by(64) {
            let heights: Vec<i32> = (-1024..1024)
                .map(|x| terrain.column_shape(x, z).height)
                .collect();
            for (x, pair) in (-1024..).zip(heights.windows(2)) {
                // the slopes, canyons, trenches and seamounts of the sea floor have their cliffs
                let sea_floor = [x, x + 1]
                    .iter()
                    .any(|&x| terrain.column_shape(x, z).seabed.is_some());
                if pair[0].max(pair[1]) < MOUNTAIN_FROM && !sea_floor {
                    assert!((pair[0] - pair[1]).abs() <= 4, "({x}, {z}): {pair:?}");
                }
            }
        }
    }

    #[test]
    fn mountains_rise_far_above_the_plains_and_are_named_by_their_altitude() {
        let terrain = TerrainNoises::flat(42);
        let biomes = terrain.biomes().clone();
        let mut highest = i32::MIN;
        for z in (-2048..2048).step_by(8) {
            for x in (-2048..2048).step_by(8) {
                let shape = terrain.column_shape(x, z);
                highest = highest.max(shape.height);
                let mountain = biomes.get(shape.biome).has_tag(tags::MOUNTAIN);
                assert_eq!(
                    mountain,
                    shape.height >= MOUNTAIN_FROM,
                    "({x}, {z}): {shape:?}"
                );
                if shape.height >= HIGH_MOUNTAIN_FROM {
                    assert_eq!(shape.biome, HIGH_MOUNTAIN_GRASS);
                }
            }
        }
        assert!(highest >= 140, "the highest column is at {highest}");
    }

    #[test]
    fn surface_bounds_hold() {
        let sea = SEA_LEVEL as f64;
        let deepest_sea_floor = sea - 2.0 - OCEAN_DEPTH - 3.0 - BED_ROUGHNESS;
        let deepest_river = sea - RIVER_DEPTH - BED_ROUGHNESS;
        let lowest_hill = LAND_HEIGHT - HILLS_ROUGH;
        for lowest in [deepest_sea_floor, deepest_river, lowest_hill] {
            assert!(LOWEST_SURFACE as f64 <= lowest, "{lowest}");
        }
        // the sea floor of the Atlas: a trench at its deepest, or the foot of a canyon or of the
        // slope at the lowest of the plain
        let plain = PLAIN_FLOOR - PLAIN_ROLL - BED_ROUGHNESS;
        assert!(LOWEST_SEA_FLOOR as f64 <= plain.min(TRENCH_FLOOR - BED_ROUGHNESS));
        const { assert!(LOWEST_SEA_FLOOR <= LOWEST_SURFACE) };
        for terrain in [classic(42), TerrainNoises::flat(42)] {
            let (mut lowest, mut highest) = (i32::MAX, i32::MIN);
            for z in (-4096..4096).step_by(8) {
                for x in (-4096..4096).step_by(8) {
                    let height = terrain.column_shape(x, z).height;
                    lowest = lowest.min(height);
                    highest = highest.max(height);
                }
            }
            let bounds = terrain.lowest_surface()..=HIGHEST_SURFACE;
            assert!(
                bounds.contains(&lowest) && bounds.contains(&highest),
                "{lowest} to {highest}"
            );
        }
    }

    /// The shapes of the columns of the sea of `terrain`, under the sea level where the
    /// continentalness is under the coast, every `step` blocks over a square of `side` blocks
    /// around the origin.
    fn sea_columns(terrain: &TerrainNoises, step: usize, side: i32) -> Vec<ColumnShape> {
        let mut columns = Vec::new();
        for z in (-side / 2..side / 2).step_by(step) {
            for x in (-side / 2..side / 2).step_by(step) {
                if terrain.climate_at(x, z).continentalness < COAST {
                    columns.push(terrain.column_shape(x, z));
                }
            }
        }
        columns
    }

    /// The value below which `share` of `values` lie.
    fn quantile(mut values: Vec<i32>, share: f64) -> i32 {
        values.sort_unstable();
        values[((values.len() - 1) as f64 * share) as usize]
    }

    /// The bug caught: the sea floor of the Atlas left as shallow as the Classic one, or the
    /// Classic one changed with it (D2 of the Living Sea).
    #[test]
    fn the_seas_of_the_atlas_are_far_deeper_than_the_classic_ones() {
        let classic = sea_columns(&classic(42), 64, 16_384);
        let atlas = sea_columns(&TerrainNoises::flat(42), 64, 16_384);
        assert!(classic.iter().all(|shape| shape.seabed.is_none()));
        assert!(atlas.iter().all(|shape| shape.seabed.is_some()));
        let deepest_classic = classic.iter().map(|shape| shape.height).min().unwrap();
        let heights: Vec<i32> = atlas.iter().map(|shape| shape.height).collect();
        // most of the Atlas's sea lies deeper than the deepest of the Classic
        let median = quantile(heights.clone(), 0.5);
        assert!(
            median < deepest_classic,
            "{median} against {deepest_classic}"
        );
        assert!(*heights.iter().min().unwrap() >= LOWEST_SEA_FLOOR);
    }

    /// The bug caught: the parts of the sea floor out of order, a shelf as deep as the plain, a
    /// trench over it.
    #[test]
    fn the_sea_deepens_from_the_shelf_down_the_slope_to_the_plain_and_its_trenches() {
        let atlas = sea_columns(&TerrainNoises::flat(42), 32, 16_384);
        let depths = |part: Seabed| -> Vec<i32> {
            atlas
                .iter()
                .filter(|shape| shape.seabed == Some(part))
                .map(|shape| SEA_LEVEL - shape.height)
                .collect()
        };
        let (shelf, slope, plain) = (
            depths(Seabed::Shelf),
            depths(Seabed::Slope),
            depths(Seabed::Plain),
        );
        assert!(!shelf.is_empty() && !slope.is_empty() && !plain.is_empty());
        assert!(quantile(shelf.clone(), 0.9) < quantile(plain.clone(), 0.1));
        assert!(quantile(shelf, 0.5) < quantile(slope.clone(), 0.5));
        assert!(quantile(slope, 0.5) < quantile(plain.clone(), 0.5));
        let trench = depths(Seabed::Trench);
        assert!(!trench.is_empty(), "no trench in the sample");
        assert!(quantile(trench, 0.5) > quantile(plain, 0.9));
    }

    /// The bug caught: no seamount ever reaching the surface (no volcanic island), or all of
    /// them doing so.
    #[test]
    fn some_seamounts_break_the_surface_and_others_stay_under_it() {
        let terrain = TerrainNoises::flat(42);
        let (mut islands, mut sunk) = (0, 0);
        for cz in -24..24 {
            for cx in -24..24 {
                let Some(mount) = terrain.seamount_of(cx, cz) else {
                    continue;
                };
                let (x, z) = (mount.middle.0 as i32, mount.middle.1 as i32);
                let shape = terrain.column_shape(x, z);
                if shape.seabed == Some(Seabed::Seamount) {
                    if shape.height >= SEA_LEVEL {
                        islands += 1;
                    } else {
                        sunk += 1;
                    }
                }
            }
        }
        assert!(
            islands > 0 && sunk > 0,
            "{islands} islands, {sunk} under the sea"
        );
    }

    /// Where the column `(x, z)` of `terrain`, a world of the Atlas, lies from the coast, as
    /// its shape reads it.
    fn shore_of(terrain: &TerrainNoises, x: i32, z: i32) -> Option<coast::Shore> {
        let relief = terrain.sea.as_ref().expect("a world of the Atlas");
        let climate = terrain.climate_at(x, z);
        terrain.shore(
            &relief.coast,
            (x, z),
            terrain.column_spot(x, z),
            &climate,
            &|i, j| terrain.coast_corner(i, j),
        )
    }

    /// The bug caught: a coast falling straight from the beach into the deep, as the shelf
    /// measured by the continentalness alone does where it falls fast; or the cliffs, which may,
    /// never doing it.
    #[test]
    fn most_coasts_keep_a_shelf_and_only_the_cliffs_drop_deep() {
        let terrain = TerrainNoises::flat(42);
        let shelf_floor = SEA_LEVEL as f64 - SHELF_DEPTH - BED_ROUGHNESS;
        let (mut shelves, mut drops, mut cliffs, mut deep_cliffs) = (0, 0, 0, 0);
        for z in (-8192..8192).step_by(24) {
            for x in (-8192..8192).step_by(24) {
                // off the coast, where the land no longer mingles with the sea floor
                if terrain.climate_at(x, z).continentalness >= COAST - COAST_WIDTH {
                    continue;
                }
                let Some(shore) = shore_of(&terrain, x, z) else {
                    continue;
                };
                let out = -shore.distance;
                if !(8.0..=SHELF_BLOCKS / 3.0).contains(&out) {
                    continue;
                }
                let height = f64::from(terrain.column_shape(x, z).height);
                match &shore.cliff {
                    None => {
                        shelves += 1;
                        drops += i32::from(height < shelf_floor);
                    }
                    Some(cliff) if cliff.weight >= 1.0 && cliff.beach == 0.0 => {
                        cliffs += 1;
                        deep_cliffs += i32::from(height < SEA_LEVEL as f64 - SHELF_DEPTH / 2.0);
                    }
                    Some(_) => {}
                }
            }
        }
        assert!(
            shelves > 0 && cliffs > 0,
            "{shelves} shelves, {cliffs} cliffs"
        );
        // but where the continentalness falls so fast that the deep comes within the reach of
        // the coast
        assert!(
            f64::from(drops) < 0.02 * f64::from(shelves),
            "{drops} drops from {shelves} shelves"
        );
        assert!(deep_cliffs > 0, "no deep water under {cliffs} cliffs");
    }

    /// The columns of `terrain` around the column `(x, z)`, `reach` blocks on each side.
    fn around(
        terrain: &TerrainNoises,
        (x, z): (i32, i32),
        reach: i32,
    ) -> Vec<(IVec2, ColumnShape)> {
        let side = 2 * reach + 1;
        let shapes = terrain.column_shapes((x - reach, z - reach), side, side);
        (0..side * side)
            .map(|i| IVec2::new(x - reach + i % side, z - reach + i / side))
            .zip(shapes)
            .collect()
    }

    /// The bug caught: cliffs without their stacks, arches or caves; an arch or a cave closed
    /// at the waterline or open to the sky; the shapes of an area of the cliffs not those of
    /// its columns, which the coasts measure on a grid of their own.
    #[test]
    fn the_cliffs_have_stacks_and_hollows_open_at_the_waterline_under_rock() {
        let terrain = TerrainNoises::flat(42);
        let mut tops = Vec::new();
        for z in (-8192..8192).step_by(32) {
            for x in (-8192..8192).step_by(32) {
                let shape = terrain.column_shape(x, z);
                if shape.seabed == Some(Seabed::Cliff) && shape.height > SEA_LEVEL + 8 {
                    tops.push((x, z));
                }
            }
        }
        assert!(!tops.is_empty(), "no cliff");
        let (mut stacks, mut hollows) = (0, 0);
        for &(x, z) in tops.iter().step_by(tops.len().div_ceil(24)) {
            let columns = around(&terrain, (x, z), 40);
            for (at, shape) in &columns {
                if at.x % 7 == 0 && at.y % 7 == 0 {
                    assert_eq!(*shape, terrain.column_shape(at.x, at.y), "{at}");
                }
                let Some(hollow) = shape.hollow else {
                    // a rock over the water, with the sea all around it some way out
                    let stack = shape.seabed == Some(Seabed::Cliff)
                        && shape.height > SEA_LEVEL + 4
                        && [(6, 0), (-6, 0), (0, 6), (0, -6)].iter().all(|(dx, dz)| {
                            terrain.column_shape(at.x + dx, at.y + dz).height < SEA_LEVEL
                        });
                    stacks += i32::from(stack);
                    continue;
                };
                // up to the waterline at least, under rock; from under it but at the dry end of a
                // cave
                let (from, to) = (i32::from(hollow.from), i32::from(hollow.to));
                assert!(to >= SEA_LEVEL, "{at}: {hollow:?}");
                assert!(to < shape.height, "{at}: {hollow:?} under {}", shape.height);
                hollows += i32::from(from <= SEA_LEVEL);
            }
        }
        assert!(
            stacks > 0 && hollows > 0,
            "{stacks} stacks, {hollows} wet hollows"
        );
    }

    /// The highest of the columns of `terrain` of the seamount `mount`, on rings around its
    /// middle out to its foot, and the shape of its middle.
    fn highest_of(terrain: &TerrainNoises, mount: &islands::Seamount) -> (i32, ColumnShape) {
        let middle = (mount.middle.0 as i32, mount.middle.1 as i32);
        let mut highest = i32::MIN;
        for ring in 0..12 {
            let radius = mount.foot * f64::from(ring) / 12.0;
            for k in 0..24 {
                let angle = std::f64::consts::TAU * f64::from(k) / 24.0;
                let (x, z) = (
                    middle.0 + (radius * angle.cos()) as i32,
                    middle.1 + (radius * angle.sin()) as i32,
                );
                let shape = terrain.column_shape(x, z);
                // of the mount, not of a coast its foot comes near
                let of_mount = matches!(
                    shape.seabed,
                    Some(Seabed::Seamount | Seabed::Volcano | Seabed::Crater | Seabed::Atoll)
                );
                if of_mount {
                    highest = highest.max(shape.height);
                }
            }
        }
        (highest, terrain.column_shape(middle.0, middle.1))
    }

    /// The bug caught: a kind of seamount never made, or made without its shape: a volcano
    /// without its crater of lava, an atoll without its lagoon under a ring out of the water, an
    /// archipelago of one island, an island under the sea, a sunk seamount out of it.
    #[test]
    fn every_kind_of_seamount_rises_with_its_shape() {
        use islands::Kind;
        let terrain = TerrainNoises::flat(42);
        let mut seen = Vec::new();
        for cz in -40..40 {
            for cx in -40..40 {
                let Some(mount) = terrain.seamount_of(cx, cz) else {
                    continue;
                };
                let (highest, middle) = highest_of(&terrain, &mount);
                // on the plain, out of reach of the coasts, not lowered by the slope of a
                // continent
                let (x, z) = (mount.middle.0 as i32, mount.middle.1 as i32);
                if terrain.climate_at(x, z).continentalness >= COAST - SHORE_OUT
                    || middle
                        .seabed
                        .is_none_or(|part| matches!(part, Seabed::Plain | Seabed::Slope))
                {
                    continue;
                }
                let at = (mount.middle.0, mount.middle.1);
                match mount.kind {
                    Kind::Sunk => assert!(highest < SEA_LEVEL, "{at:?}"),
                    Kind::Island => assert!(middle.height > SEA_LEVEL, "{at:?}"),
                    Kind::Volcano => {
                        assert_eq!(middle.seabed, Some(Seabed::Crater), "{at:?}");
                        assert!(
                            middle.height > SEA_LEVEL && highest > middle.height,
                            "{at:?}"
                        );
                    }
                    Kind::Atoll => {
                        assert!(middle.height < SEA_LEVEL && highest >= SEA_LEVEL, "{at:?}");
                    }
                    Kind::Archipelago => {
                        let reach = mount.foot as i32;
                        let low = (mount.middle.0 as i32 - reach, mount.middle.1 as i32 - reach);
                        let land: Vec<bool> = terrain
                            .column_shapes(low, 2 * reach, 2 * reach)
                            .iter()
                            .map(|shape| shape.height >= SEA_LEVEL)
                            .collect();
                        assert!(islets(&land, 2 * reach as usize) >= 2, "{at:?}");
                    }
                }
                if !seen.contains(&mount.kind) {
                    seen.push(mount.kind);
                }
            }
        }
        for kind in [
            Kind::Sunk,
            Kind::Island,
            Kind::Volcano,
            Kind::Atoll,
            Kind::Archipelago,
        ] {
            assert!(seen.contains(&kind), "no {kind:?} in {seen:?}");
        }
    }

    /// How many islands the cells `land` of a square `side` wide make, row by row: groups of
    /// cells of land touching by a side.
    fn islets(land: &[bool], side: usize) -> usize {
        let mut seen = vec![false; land.len()];
        let mut count = 0;
        for start in 0..land.len() {
            if !land[start] || seen[start] {
                continue;
            }
            count += 1;
            let mut stack = vec![start];
            seen[start] = true;
            while let Some(i) = stack.pop() {
                let (x, z) = (i % side, i / side);
                let next = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < side).then(|| i + 1),
                    (z > 0).then(|| i - side),
                    (z + 1 < side).then(|| i + side),
                ];
                for j in next.into_iter().flatten() {
                    if land[j] && !seen[j] {
                        seen[j] = true;
                        stack.push(j);
                    }
                }
            }
        }
        count
    }

    /// The bug caught: islands too rare to be found from a boat: fewer than one in each square
    /// of `SQUARE` blocks of open sea, out of the reach of the coasts.
    #[test]
    fn an_island_stands_in_every_three_kilometres_of_open_sea_or_so() {
        const SQUARE: f64 = 3072.0;
        let terrain = TerrainNoises::flat(42);
        let (side, step) = (40 * SEAMOUNT_CELL, 32_i32);
        let open = |x: i32, z: i32| terrain.climate_at(x, z).continentalness < COAST - SHORE_OUT;
        let mut area = 0.0;
        for z in (-side / 2..side / 2).step_by(step as usize) {
            for x in (-side / 2..side / 2).step_by(step as usize) {
                area += f64::from(i32::from(open(x, z)) * step * step);
            }
        }
        let cells = side / SEAMOUNT_CELL;
        let islands = (0..cells * cells)
            .filter_map(|k| terrain.seamount_of(k % cells - cells / 2, k / cells - cells / 2))
            .filter(|mount| open(mount.middle.0 as i32, mount.middle.1 as i32))
            .filter(|mount| highest_of(&terrain, mount).0 >= SEA_LEVEL)
            .count();
        assert!(area > 0.0, "no open sea in the sample");
        let squares = area / (SQUARE * SQUARE);
        assert!(
            islands as f64 >= squares,
            "{islands} islands in {squares:.1} squares"
        );
    }

    /// Columns of the seed 42 every `step` blocks over a square of `side` blocks around the
    /// origin, with their climate and shape.
    fn sample(step: usize, side: i32) -> Vec<(ClimatePoint, ColumnShape)> {
        let terrain = classic(42);
        let mut columns = Vec::new();
        for z in (-side / 2..side / 2).step_by(step) {
            for x in (-side / 2..side / 2).step_by(step) {
                columns.push((terrain.climate_at(x, z), terrain.column_shape(x, z)));
            }
        }
        columns
    }

    #[test]
    fn the_sea_covers_about_a_third_of_the_world_and_its_biomes_lie_under_water() {
        let biomes = Biomes::classic();
        let columns = sample(64, 24_000);
        let mut sea = 0;
        for (climate, shape) in &columns {
            if biomes.get(shape.biome).has_tag(tags::OCEAN) {
                sea += 1;
                assert!(climate.continentalness < COAST, "{climate:?}");
                if climate.continentalness < COAST - 2.0 * COAST_WIDTH {
                    assert!(shape.height < SEA_LEVEL, "{climate:?}: {shape:?}");
                }
            }
        }
        let share = sea as f64 / columns.len() as f64;
        assert!((0.2..0.4).contains(&share), "{:.1} %", 100.0 * share);
    }

    #[test]
    fn the_jungle_lies_only_where_hot_and_wet_on_low_coastal_land() {
        let mut jungle = 0;
        for (climate, shape) in sample(32, 8192) {
            if [JUNGLE, JUNGLE_EDGE].contains(&shape.biome) {
                jungle += 1;
                // the dithering moves the climate a little
                assert!(climate.temperature > 0.2 - DITHER, "{climate:?}");
                assert!(climate.humidity > 0.2 - DITHER, "{climate:?}");
                assert!(
                    (COAST..0.3).contains(&climate.continentalness),
                    "{climate:?}"
                );
                assert!(shape.height < MOUNTAIN_FROM);
            }
        }
        assert!(jungle > 100, "{jungle} jungle columns");
    }

    #[test]
    fn the_jungle_covers_a_few_percent_of_the_world() {
        let columns = sample(64, 24_000);
        let jungle = columns
            .iter()
            .filter(|(_, shape)| [JUNGLE, JUNGLE_EDGE].contains(&shape.biome))
            .count();
        let share = jungle as f64 / columns.len() as f64;
        assert!((0.03..0.08).contains(&share), "{:.1} %", 100.0 * share);
    }

    #[test]
    fn every_classic_biome_is_somewhere() {
        let mut seen: Vec<BiomeId> = sample(32, 24_000).iter().map(|(_, s)| s.biome).collect();
        seen.sort();
        seen.dedup();
        let missing: Vec<&str> = Biomes::classic()
            .ids()
            .filter(|id| !seen.contains(id))
            .map(|id| KEYS[id.0 as usize])
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    /// Within a day's walk of the origin: `/locate` would look no farther.
    #[test]
    fn every_atlas_biome_is_somewhere_near() {
        let terrain = TerrainNoises::flat(42);
        let mut seen = vec![false; terrain.biomes().defs().len()];
        for z in (-6000..6000).step_by(32) {
            for x in (-6000..6000).step_by(32) {
                seen[terrain.column_shape(x, z).biome.0 as usize] = true;
            }
        }
        for (def, seen) in terrain.biomes().defs().iter().zip(seen) {
            assert!(seen, "{}", def.key);
        }
    }

    /// The bug caught: the biomes of the seas of the Atlas picked without the depth of their
    /// water, so that a reef of the shallows covers the abyssal plain, or the other way round.
    #[test]
    fn the_biomes_of_the_seas_of_the_atlas_follow_the_depth_of_their_water() {
        let terrain = TerrainNoises::flat(42);
        let mut waters: HashMap<BiomeId, (i32, i32)> = HashMap::new();
        for z in (-6000..6000).step_by(48) {
            for x in (-6000..6000).step_by(48) {
                let shape = terrain.column_shape(x, z);
                if shape.seabed.is_none() || shape.height >= SEA_LEVEL {
                    continue;
                }
                let water = SEA_LEVEL - shape.height;
                let range = waters.entry(shape.biome).or_insert((water, water));
                *range = (range.0.min(water), range.1.max(water));
            }
        }
        // the shallowest water of a biome of the deep floor lies under the deepest of a biome
        // of the shelf
        let deepest_of_the_shallowest = waters.values().map(|range| range.1).min().unwrap();
        let shallowest_of_the_deepest = waters.values().map(|range| range.0).max().unwrap();
        assert!(
            deepest_of_the_shallowest < shallowest_of_the_deepest,
            "{waters:?}"
        );
    }

    #[test]
    fn a_biome_deepens_from_its_border_to_its_heart() {
        let terrain = TerrainNoises::flat(42);
        let (mut borders, mut deepest) = (0, 0.0f32);
        for z in (-4096..4096).step_by(256) {
            let shapes: Vec<ColumnShape> =
                (-4096..4096).map(|x| terrain.column_shape(x, z)).collect();
            for pair in shapes.windows(2) {
                for shape in pair {
                    assert!((0.0..=1.0).contains(&shape.depth_in_biome), "{shape:?}");
                    deepest = deepest.max(shape.depth_in_biome);
                }
                let land = |shape: &ColumnShape| {
                    let def = terrain.biomes().get(shape.biome);
                    !def.has_tag(tags::OCEAN)
                        && !def.has_tag(tags::RIVER)
                        && !def.has_tag(tags::MOUNTAIN)
                };
                let biomes = terrain.biomes();
                let (a, b) = (pair[0].biome, pair[1].biome);
                let inside = |part, whole| {
                    biomes.sub_biomes(whole).iter().any(|(id, _)| *id == part)
                        || biomes.border(whole).is_some_and(|(id, _)| id == part)
                };
                // the border of a sub-biome lies inside its parent, as that of a fringe
                let apart = a != b && !inside(a, b) && !inside(b, a);
                if apart && land(&pair[0]) && land(&pair[1]) {
                    borders += 1;
                    let shallow = pair[0].depth_in_biome.min(pair[1].depth_in_biome);
                    assert!(shallow < 0.3, "{pair:?}");
                }
            }
        }
        assert!(borders > 20, "{borders} borders");
        assert_eq!(deepest, 1.0);
    }

    #[test]
    fn rivers_are_a_biome_of_their_own_but_freeze_in_the_cold() {
        let mut rivers = 0;
        for (_, shape) in sample(4, 2048) {
            if shape.biome == RIVER {
                rivers += 1;
                assert!(shape.height < SEA_LEVEL, "{shape:?}");
            }
        }
        assert!(rivers > 20, "{rivers} river columns");
    }

    #[test]
    fn a_single_biome_world_has_that_biome_everywhere() {
        let settings = WorldGenSettings {
            preset: WorldPreset::SingleBiome("desert".into()),
            biomes: BiomeSet::Classic,
            round: false,
            ..Default::default()
        };
        let terrain = TerrainNoises::with(42, &settings, Biomes::classic());
        for (x, z) in [(0, 0), (500, -300), (-4000, 2500)] {
            assert_eq!(terrain.column_shape(x, z).biome, DESERT);
        }
        // the land keeps its shape
        assert_eq!(
            terrain.column_shape(123, 456).height,
            classic(42).column_shape(123, 456).height
        );
    }

    #[test]
    fn the_archipelago_has_more_sea() {
        let settings = WorldGenSettings {
            preset: WorldPreset::Archipelago,
            round: false,
            ..Default::default()
        };
        let terrain = TerrainNoises::with(42, &settings, Biomes::classic());
        let default = classic(42);
        let wet = |terrain: &TerrainNoises| {
            (0..1600)
                .filter(|i| terrain.column_shape(i % 40 * 300, i / 40 * 300).height < SEA_LEVEL)
                .count() as f64
        };
        let (archipelago, default) = (wet(&terrain), wet(&default));
        assert!(
            archipelago > 1.25 * default,
            "{archipelago} against {default}"
        );
    }

    #[test]
    fn a_world_saved_before_the_biome_sets_keeps_the_classic_one_and_a_new_world_has_the_atlas() {
        let before: WorldGenSettings =
            ron::from_str("(preset: Default, villages: true, dungeons: true, deep: true)").unwrap();
        assert_eq!(before.biomes, BiomeSet::Classic);
        assert_eq!(WorldGenSettings::legacy().biomes, BiomeSet::Classic);
        assert_eq!(WorldGenSettings::single_file().biomes, BiomeSet::Classic);
        let new = WorldGenSettings::default();
        assert_eq!(new.biomes, BiomeSet::Atlas);
        let saved = ron::to_string(&new).unwrap();
        assert_eq!(ron::from_str::<WorldGenSettings>(&saved).unwrap(), new);
    }

    #[test]
    fn presets_are_named_and_read_back() {
        for preset in [
            WorldPreset::Default,
            WorldPreset::LargeBiomes,
            WorldPreset::Archipelago,
            WorldPreset::SingleBiome("rustcraft:jungle".into()),
            WorldPreset::Void,
        ] {
            assert_eq!(WorldPreset::from_name(&preset.name()), Some(preset));
        }
        assert_eq!(WorldPreset::from_name(""), Some(WorldPreset::Default));
        assert_eq!(WorldPreset::from_name("single_biome:"), None);
        assert_eq!(WorldPreset::from_name("flat"), None);
    }

    #[test]
    fn neighbouring_seeds_give_unrelated_worlds() {
        // the noises of seed n + 1 must not be those of seed n with another salt or octave
        let first = TerrainNoises::flat(42);
        let second = TerrainNoises::flat(43);
        let same = (0..1000)
            .filter(|i| {
                let (x, z) = (i * 37 % 2000, i * 91 % 2000);
                first.column_shape(x, z).height == second.column_shape(x, z).height
            })
            .count();
        assert!(same < 300, "{same} of 1000 columns have the same height");
    }

    #[test]
    fn the_remap_is_monotonic_and_spans_the_range() {
        let remap = Remap::of(5, SHAPE_PERSISTENCE);
        let mut last = -1.0;
        for i in -100..=100 {
            let value = remap.apply(i as f64 / 100.0);
            assert!(
                value >= last && (-1.0..=1.0).contains(&value),
                "{i}: {value}"
            );
            last = value;
        }
        assert_eq!(remap.apply(-1.0), -1.0);
        assert_eq!(remap.apply(1.0), 1.0);
    }

    use super::super::relief::PLATEAU_KEEP;
    use super::super::{Canyons, Dunes, Plateau, Terraces};

    /// The Classic biomes, the reliefs `reliefs` given to the biomes of their ids.
    fn with_reliefs(reliefs: &[(BiomeId, Relief)]) -> Arc<Biomes> {
        let mut defs = definitions();
        for (id, relief) in reliefs {
            defs[id.0 as usize].relief = relief.clone();
        }
        Arc::new(Biomes::from_defs(defs).unwrap())
    }

    /// The world of the seed 42 of `biomes`, of the type `preset`.
    fn world(biomes: Arc<Biomes>, preset: WorldPreset) -> TerrainNoises {
        let settings = WorldGenSettings {
            preset,
            biomes: BiomeSet::Classic,
            round: false,
            ..Default::default()
        };
        TerrainNoises::with(42, &settings, biomes)
    }

    /// A world of the one biome `key` and `relief`, and the same world without its relief.
    fn single(key: &str, id: BiomeId, relief: Relief) -> (TerrainNoises, TerrainNoises) {
        let preset = WorldPreset::SingleBiome(key.into());
        (
            world(with_reliefs(&[(id, relief)]), preset.clone()),
            world(Biomes::classic(), preset),
        )
    }

    /// The heights of the square of `side` from `(x0, z0)` in `shaped` and in `bare`, for the
    /// columns of dry land away from the mountain ranges in `bare`, where a relief has its whole
    /// effect.
    fn lowland_heights(
        shaped: &TerrainNoises,
        bare: &TerrainNoises,
        (x0, z0): (i32, i32),
        side: i32,
    ) -> Vec<(i32, i32)> {
        let (a, b) = (
            shaped.column_shapes((x0, z0), side, side),
            bare.column_shapes((x0, z0), side, side),
        );
        a.iter()
            .zip(&b)
            .filter(|(_, b)| (SEA_LEVEL + 3..MOUNTAIN_FROM - 8).contains(&b.height))
            .map(|(a, b)| (a.height, b.height))
            .collect()
    }

    /// The corner of the square of `side` blocks with the most dry land below the mountains
    /// in `terrain`, among those of a grid around the origin.
    fn driest_square(terrain: &TerrainNoises, side: i32) -> (i32, i32) {
        let candidates = (-8..8).flat_map(|j| (-8..8).map(move |i| (i * side, j * side)));
        let dry = |&(x0, z0): &(i32, i32)| {
            (0..side)
                .step_by(64)
                .flat_map(|dz| (0..side).step_by(64).map(move |dx| (x0 + dx, z0 + dz)))
                .filter(|&(x, z)| {
                    let height = terrain.column_shape(x, z).height;
                    (SEA_LEVEL + 3..MOUNTAIN_FROM - 8).contains(&height)
                })
                .count()
        };
        candidates.max_by_key(dry).unwrap()
    }

    /// Every relief the tests give, each operator at least once.
    fn test_reliefs() -> Vec<(BiomeId, Relief)> {
        vec![
            (
                DESERT,
                Relief {
                    dunes: Some(Dunes {
                        height: 16.0,
                        wavelength: 48.0,
                    }),
                    ..Relief::default()
                },
            ),
            (
                SAVANNA,
                Relief {
                    plateau: Some(Plateau {
                        from: 70.0,
                        height: 90.0,
                    }),
                    ..Relief::default()
                },
            ),
            (
                JUNGLE,
                Relief {
                    spires: Some(Spires {
                        chance: 0.5,
                        height: 40.0,
                        radius: 6.0,
                    }),
                    ..Relief::default()
                },
            ),
            (
                PLAINS,
                Relief {
                    canyons: Some(Canyons {
                        depth: 18.0,
                        width: 24.0,
                    }),
                    terraces: Some(Terraces {
                        step: 6.0,
                        sharpness: 1.0,
                    }),
                    ..Relief::default()
                },
            ),
            (
                ICE_PLAIN,
                Relief {
                    amplitude: 0.3,
                    offset: -4.0,
                    ..Relief::default()
                },
            ),
            (
                FOREST,
                Relief {
                    amplitude: 1.5,
                    offset: 6.0,
                    ..Relief::default()
                },
            ),
        ]
    }

    #[test]
    fn a_world_without_reliefs_computes_no_relief_corner() {
        let terrain = classic(42);
        terrain.column_shapes((-40, -40), 80, 80);
        terrain.column_shape(1000, -1000);
        assert!(terrain.reliefs.is_empty());
        assert!(terrain.relief_corners.lock().unwrap().is_empty());
    }

    #[test]
    fn a_relief_changes_only_the_columns_within_reach_of_its_biome() {
        let shaped = world(
            with_reliefs(&[(
                DESERT,
                Relief {
                    offset: 12.0,
                    ..Relief::default()
                },
            )]),
            WorldPreset::Default,
        );
        let bare = classic(42);
        let (mut changed, mut kept_near) = (0, 0);
        for z in (-4096..4096).step_by(24) {
            for x in (-4096..4096).step_by(24) {
                let near = shaped.corner_window((x, z), 1, 1).is_some();
                let (a, b) = (shaped.column_shape(x, z), bare.column_shape(x, z));
                if a != b {
                    changed += 1;
                    assert!(near, "({x}, {z}): {a:?} against {b:?}");
                } else if near {
                    kept_near += 1;
                }
            }
        }
        assert!(
            changed > 1000,
            "{changed} columns changed, {kept_near} kept"
        );
    }

    #[test]
    fn the_land_climbs_onto_a_relief_as_a_slope_not_a_wall() {
        // a desert lifted, a forest lifted and roughened: no step between two columns is
        // steeper than the plains, the relief rising by a thirty-second at most per block
        let shaped = world(
            with_reliefs(&[
                (
                    DESERT,
                    Relief {
                        offset: 30.0,
                        ..Relief::default()
                    },
                ),
                (
                    FOREST,
                    Relief {
                        amplitude: 1.5,
                        offset: 12.0,
                        ..Relief::default()
                    },
                ),
            ]),
            WorldPreset::Default,
        );
        let bare = classic(42);
        let mut lifted = 0;
        for z in (-3072..3072).step_by(64) {
            let a = shaped.column_shapes((-3072, z), 6144, 1);
            let b = bare.column_shapes((-3072, z), 6144, 1);
            for i in 1..a.len() {
                let ranges = b[i].height.max(b[i - 1].height) >= MOUNTAIN_FROM - 8;
                if ranges {
                    continue;
                }
                let (step, bare_step) = (
                    (a[i].height - a[i - 1].height).abs(),
                    (b[i].height - b[i - 1].height).abs(),
                );
                assert!(
                    step <= bare_step.max(4) + 2,
                    "({}, {z}): {} to {} against {} to {}",
                    i as i32 - 3072,
                    a[i - 1].height,
                    a[i].height,
                    b[i - 1].height,
                    b[i].height
                );
                if a[i].height >= b[i].height + 25 {
                    lifted += 1;
                }
            }
        }
        assert!(lifted > 1000, "{lifted} columns lifted");
    }

    #[test]
    fn dunes_rise_and_fall_by_about_their_height() {
        let height = 16.0;
        let dunes = Relief {
            dunes: Some(Dunes {
                height,
                wavelength: 48.0,
            }),
            ..Relief::default()
        };
        let (shaped, bare) = single("desert", DESERT, dunes);
        // in windows of two dune wavelengths, the sand rises and falls by most of their height
        let mut spreads = Vec::new();
        let (x0, z0) = driest_square(&bare, 1024);
        {
            for window in 0..100 {
                let corner = (x0 + window % 10 * 96, z0 + window / 10 * 96);
                let rises: Vec<i32> = lowland_heights(&shaped, &bare, corner, 96)
                    .iter()
                    .map(|(a, b)| a - b)
                    .collect();
                if rises.len() < 96 * 96 / 2 {
                    continue;
                }
                let (low, high) = (rises.iter().min().unwrap(), rises.iter().max().unwrap());
                assert!(
                    *low >= 0 && f64::from(*high) <= height + 1.0,
                    "{low} to {high}"
                );
                spreads.push(high - low);
            }
        }
        assert!(spreads.len() >= 20, "{} windows", spreads.len());
        spreads.sort();
        let median = f64::from(spreads[spreads.len() / 2]);
        assert!(median >= 0.6 * height, "{spreads:?}");
    }

    #[test]
    fn terraces_lay_the_land_in_flat_steps() {
        let step = 6;
        let terraces = Relief {
            terraces: Some(Terraces {
                step: f64::from(step),
                sharpness: 1.0,
            }),
            ..Relief::default()
        };
        let (shaped, bare) = single("plains", PLAINS, terraces);
        let heights = lowland_heights(&shaped, &bare, driest_square(&bare, 1024), 1024);
        let on_a_tread = |height: i32| (height - SEA_LEVEL).rem_euclid(step) == 0;
        let share = |of: &dyn Fn(&(i32, i32)) -> i32| {
            heights.iter().filter(|h| on_a_tread(of(h))).count() as f64 / heights.len() as f64
        };
        let (terraced, natural) = (share(&|h| h.0), share(&|h| h.1));
        assert!(
            terraced > 0.5 && natural < 0.3,
            "{terraced:.2} against {natural:.2}"
        );
    }

    #[test]
    fn a_plateau_lifts_the_land_onto_tables_that_keep_their_biome() {
        let plateau = Plateau {
            from: 70.0,
            height: 90.0,
        };
        let relief = Relief {
            plateau: Some(plateau),
            ..Relief::default()
        };
        // tables at its height, which keep a little of the land's rise
        let (shaped, bare) = single("savanna", SAVANNA, relief.clone());
        let heights = lowland_heights(&shaped, &bare, driest_square(&bare, 1024), 1024);
        let top = plateau.height as i32;
        let tables = heights.iter().filter(|(a, _)| *a >= top).count();
        assert!(tables > 10_000, "{tables} columns on the tables");
        let highest = top + (PLATEAU_KEEP * f64::from(MOUNTAIN_FROM - plateau.from as i32)) as i32;
        assert!(heights.iter().all(|(a, _)| *a <= highest + 1));
        // the tables rise above the mountains' height but stay savanna
        let shaped = world(with_reliefs(&[(SAVANNA, relief)]), WorldPreset::Default);
        let bare = classic(42);
        let mut raised = 0;
        for z in (-6000..6000).step_by(16) {
            for x in (-6000..6000).step_by(16) {
                let (a, b) = (shaped.column_shape(x, z), bare.column_shape(x, z));
                if a.height >= MOUNTAIN_FROM && b.height < MOUNTAIN_FROM {
                    raised += 1;
                    let def = shaped.biomes().get(a.biome);
                    assert!(!def.has_tag(tags::MOUNTAIN), "({x}, {z}): {a:?}");
                }
            }
        }
        assert!(raised > 100, "{raised} columns raised");
    }

    #[test]
    fn spires_stand_about_their_height_above_the_land() {
        let height = 40.0;
        let relief = Relief {
            spires: Some(Spires {
                chance: 0.5,
                height,
                radius: 6.0,
            }),
            ..Relief::default()
        };
        let (shaped, bare) = single("jungle", JUNGLE, relief);
        let rises: Vec<i32> = lowland_heights(&shaped, &bare, driest_square(&bare, 1024), 1024)
            .iter()
            .map(|(a, b)| a - b)
            .collect();
        let highest = f64::from(*rises.iter().max().unwrap());
        assert!(
            (0.8 * height..=height + 1.0).contains(&highest),
            "{highest}"
        );
        // towers, rare among the columns
        let towers = rises.iter().filter(|rise| **rise > 2).count() as f64;
        assert!(
            towers > 0.0 && towers < 0.2 * rises.len() as f64,
            "{towers}"
        );
    }

    #[test]
    fn canyons_cut_narrow_valleys_whose_floor_stays_dry() {
        let depth = 18.0;
        let relief = Relief {
            canyons: Some(Canyons { depth, width: 24.0 }),
            ..Relief::default()
        };
        let (shaped, bare) = single("plains", PLAINS, relief);
        let heights = lowland_heights(&shaped, &bare, driest_square(&bare, 2048), 2048);
        let cut = heights.iter().filter(|(a, b)| a < b).count() as f64;
        assert!(
            cut > 0.0 && cut < 0.25 * heights.len() as f64,
            "{cut} of {}",
            heights.len()
        );
        for (a, b) in &heights {
            assert!(*a >= (*b - depth as i32).min(SEA_LEVEL + 2), "{a} {b}");
        }
        // down to their floor, or to the sea
        let floor = |b: i32| (b - depth as i32).max(SEA_LEVEL + 2);
        assert!(heights
            .iter()
            .any(|(a, b)| *b > SEA_LEVEL + 8 && *a <= floor(*b) + 1));
    }

    #[test]
    fn a_column_shaped_by_reliefs_is_the_same_whatever_asks_for_it() {
        let biomes = with_reliefs(&test_reliefs());
        let terrain = world(biomes.clone(), WorldPreset::Default);
        // areas cut across relief cells and chunks, asked in different orders by different
        // threads of a world that keeps their corners, and one at a time by another
        let areas = [
            (-37, 21, 50, 33),
            (-2000, 1500, 70, 40),
            (990, -1210, 33, 61),
        ];
        std::thread::scope(|scope| {
            for &(x0, z0, width, depth) in &areas {
                let terrain = &terrain;
                let biomes = biomes.clone();
                scope.spawn(move || {
                    let fresh = world(biomes, WorldPreset::Default);
                    let shapes = terrain.column_shapes((x0, z0), width, depth);
                    for (i, shape) in shapes.iter().enumerate() {
                        let (x, z) = (x0 + i as i32 % width, z0 + i as i32 / width);
                        assert_eq!(*shape, fresh.column_shape(x, z), "({x}, {z})");
                    }
                    let half = fresh.column_shapes((x0 + width / 2, z0), width - width / 2, depth);
                    for (i, shape) in half.iter().enumerate() {
                        let row = i as i32 / (width - width / 2);
                        let column = width / 2 + i as i32 % (width - width / 2);
                        assert_eq!(*shape, shapes[(row * width + column) as usize]);
                    }
                });
            }
        });
    }

    #[test]
    fn the_surfaces_of_reliefs_that_fit_stay_within_the_bounds() {
        let terrain = world(with_reliefs(&test_reliefs()), WorldPreset::Default);
        for z in (-4096..4096).step_by(8) {
            let row = terrain.column_shapes((-4096, z), 8192, 1);
            for (x, shape) in (-4096..).zip(row).step_by(4) {
                assert!(
                    (LOWEST_SURFACE..=HIGHEST_SURFACE).contains(&shape.height),
                    "({x}, {z}): {shape:?}"
                );
            }
        }
        for (_, relief) in test_reliefs() {
            let (lowest, highest) = relief_bounds(&relief);
            assert!(lowest >= f64::from(LOWEST_SURFACE) && highest <= f64::from(HIGHEST_SURFACE));
        }
    }

    #[test]
    fn a_relief_that_could_leave_the_bounds_does_not_fit() {
        let fits = |relief: Relief| relief_fits(&relief);
        assert!(fits(Relief::default()).is_ok());
        let too_high = [
            Relief {
                offset: 120.0,
                ..Relief::default()
            },
            Relief {
                plateau: Some(Plateau {
                    from: 60.0,
                    height: 200.0,
                }),
                ..Relief::default()
            },
            Relief {
                spires: Some(Spires {
                    chance: 0.1,
                    height: 130.0,
                    radius: 4.0,
                }),
                ..Relief::default()
            },
        ];
        for relief in too_high {
            let error = fits(relief.clone()).unwrap_err();
            assert!(error.contains("raise"), "{relief:?}: {error}");
        }
        for relief in [
            Relief {
                offset: -60.0,
                ..Relief::default()
            },
            Relief {
                amplitude: 3.0,
                ..Relief::default()
            },
        ] {
            let error = fits(relief).unwrap_err();
            assert!(error.contains("sink"), "{error}");
        }
        let mut defs = definitions();
        defs[DESERT.0 as usize].relief.offset = 150.0;
        let error = Biomes::from_defs(defs).unwrap_err();
        assert!(error.contains("rustcraft:desert"), "{error}");
    }

    /// The squares of `cell` blocks of the flat world of the Atlas of seed 42 within `reach`
    /// squares of its middle.
    fn squares(reach: i32) -> impl Iterator<Item = IVec2> {
        (-reach..reach).flat_map(move |z| (-reach..reach).map(move |x| IVec2::new(x, z)))
    }

    /// The bug caught: a blue hole never sunk, or sunk as a mere dip, or into a deep sea where it
    /// does not show, without its rim of coral near the surface, or its shaft a slope.
    #[test]
    fn a_blue_hole_drops_from_a_rim_of_coral_in_the_shallows_into_deep_water() {
        let terrain = TerrainNoises::flat(42);
        let mut found = 0;
        for cell in squares(12) {
            let Some(hole) = terrain.blue_hole_of(cell) else {
                continue;
            };
            found += 1;
            let column = |distance: f64, angle: f64| {
                let (x, z) = (
                    hole.middle.0 + distance * angle.cos(),
                    hole.middle.1 + distance * angle.sin(),
                );
                terrain.column_shape(x.floor() as i32, z.floor() as i32)
            };
            let middle = column(0.0, 0.0);
            let shelf_depth = SHELF_DEPTH as i32;
            assert_eq!(middle.seabed, Some(Seabed::BlueHole), "{hole:?}");
            assert!(
                SEA_LEVEL - middle.height > 3 * shelf_depth,
                "{hole:?}: {middle:?}"
            );
            // out from the shaft, nearly all around, a rim near the surface over a sheer wall
            let samples = 24;
            let mut rim = 0;
            for k in 0..samples {
                let angle = std::f64::consts::TAU * f64::from(k) / f64::from(samples);
                let mut distance = hole.radius * 0.5;
                let mut shaft = column(distance, angle);
                assert_eq!(shaft.seabed, Some(Seabed::BlueHole), "{hole:?} at {angle}");
                let mut out = shaft;
                while out.seabed == Some(Seabed::BlueHole) {
                    shaft = out;
                    distance += 1.0;
                    out = column(distance, angle);
                }
                assert!(
                    out.height - shaft.height > 2 * shelf_depth,
                    "{hole:?} at {angle}"
                );
                if out.seabed == Some(Seabed::Reef) && SEA_LEVEL - out.height < shelf_depth {
                    rim += 1;
                }
            }
            assert!(
                rim * 4 >= samples * 3,
                "{hole:?}: rim at {rim} of {samples}"
            );
        }
        assert!(found > 0);
    }

    /// The bug caught: barrier reefs never raised, or raised as a few mounds, or standing out of
    /// the sea, or with no lagoon behind them. A reef here and there is broken by a ragged coast:
    /// most must be whole.
    #[test]
    fn a_barrier_reef_runs_near_the_surface_for_hundreds_of_blocks_before_a_lagoon() {
        let terrain = TerrainNoises::flat(42);
        let (mut found, mut whole) = (0, 0);
        for cell in squares(8) {
            let Some(reef) = terrain.barrier_reef_of(cell) else {
                continue;
            };
            let reach = reef.reach as i32;
            let low = (reef.anchor.0 as i32 - reach, reef.anchor.1 as i32 - reach);
            let step = 9;
            let mut crest: Vec<IVec2> = Vec::new();
            for j in (0..2 * reach).step_by(step) {
                for i in (0..2 * reach).step_by(step) {
                    let at = IVec2::new(low.0 + i, low.1 + j);
                    let shape = terrain.column_shape(at.x, at.y);
                    if shape.seabed != Some(Seabed::Reef) {
                        continue;
                    }
                    assert!(shape.height < SEA_LEVEL, "{at}: {shape:?}");
                    if SEA_LEVEL - shape.height <= 3 {
                        crest.push(at);
                    }
                }
            }
            found += 1;
            let longest = crest
                .iter()
                .flat_map(|a| crest.iter().map(move |b| (*a - *b).as_vec2().length()))
                .fold(0.0, f32::max);
            // shallower on its shoreward side than on its seaward side, most of the way along
            let mut lagoons = 0;
            for &at in &crest {
                let continentalness = |at: IVec2| terrain.climate_at(at.x, at.y).continentalness;
                let sides =
                    [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y].map(|way| at + way * 40);
                let shore = sides
                    .iter()
                    .max_by(|a, b| continentalness(**a).total_cmp(&continentalness(**b)));
                let open = sides
                    .iter()
                    .min_by(|a, b| continentalness(**a).total_cmp(&continentalness(**b)));
                let depth = |at: &IVec2| SEA_LEVEL - terrain.column_shape(at.x, at.y).height;
                if depth(shore.unwrap()) < depth(open.unwrap()) {
                    lagoons += 1;
                }
            }
            let long = longest > reef.reach as f32;
            whole += i32::from(long && lagoons * 3 >= crest.len() * 2);
        }
        assert!(
            found > 0 && whole * 4 >= found * 3,
            "{whole} whole of {found}"
        );
    }
}
