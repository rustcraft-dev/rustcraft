//! The rare wonders of the seas of the Atlas (lot L17 of the Living Sea,
//! `docs/rfcs/living-sea.md`), each a few kilometres apart at most, the rarer the more
//! majestic:
//!
//! - the drowned towns: the ruins of a town on the shelf, its streets, its houses, its columns, a
//!   temple and a tower, grown over with corals or kelp, with chests in the rubble;
//! - the ship graveyards: wrecks of every size heaped on a shoal, heeled over, broken in two;
//! - the sargasso seas: mats of sargassum floating on the open warm sea, fish under them;
//! - the blue holes and the barrier reefs, which the terrain shapes
//!   (`shared::world::terrain::wonders`), and whose corals grow here.
//!
//! As the wrecks are, each is decided from the seed and a square of the map that holds one at
//! most, wholly inside it, at the first of a few places it tries that suits it: only the worlds
//! of the Atlas whose sea floor goes deep have them (`TerrainNoises::has_sea_relief`).

use std::f32::consts::TAU;
use std::sync::Arc;

use bevy::prelude::*;
use noise::NoiseFn;
use shared::world::simplex::SuperSimplex;
use shared::world::{
    splitmix64, structure_loot, tags, BlockData, BlockDirection, BlockId, Chunk, ColumnShape,
    Container, ItemId, ItemStack, ItemType, MobKind, Seabed, ServerMob, TerrainNoises,
    BARRIER_REEF_CELL, BLUE_HOLE_CELL, CHEST_SLOTS, SEA_LEVEL,
};
use shared::CHUNK_SIZE;

use super::ocean::treasure_of;
use super::structure::{fill_container, rotate, rotate_direction, StructureBlocks};
use super::{named_block, ChunkColumns, Column, OnceMap, PositionRandom};

/// The wonders, as `/locate` names them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WonderKind {
    DrownedTown,
    ShipGraveyard,
    BlueHole,
    BarrierReef,
    SargassoSea,
}

impl WonderKind {
    pub const ALL: [WonderKind; 5] = [
        Self::DrownedTown,
        Self::ShipGraveyard,
        Self::BlueHole,
        Self::BarrierReef,
        Self::SargassoSea,
    ];

    /// Its name in commands: `drowned_town`.
    pub fn name(self) -> &'static str {
        match self {
            Self::DrownedTown => "drowned_town",
            Self::ShipGraveyard => "ship_graveyard",
            Self::BlueHole => "blue_hole",
            Self::BarrierReef => "barrier_reef",
            Self::SargassoSea => "sargasso_sea",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The side of the squares of the map that hold one each at most.
    pub fn cell(self) -> i32 {
        match self {
            Self::DrownedTown => TOWN_CELL,
            Self::ShipGraveyard => GRAVEYARD_CELL,
            Self::BlueHole => BLUE_HOLE_CELL,
            Self::BarrierReef => BARRIER_REEF_CELL,
            Self::SargassoSea => SARGASSO_CELL,
        }
    }
}

/// A drowned town may lie in each square of `TOWN_CELL` blocks, by `TOWN_CHANCE`, at the first of
/// `TOWN_TRIES` places on the shelf or the slope whose water is `TOWN_DEPTH` deep over its
/// middle and at least `TOWN_LEAST_DEPTH` over all of it, its ground rising and falling by
/// `TOWN_UNEVEN` at most; it spans `TOWN_HALF` blocks each way from its middle.
const TOWN_CELL: i32 = 2560;
const TOWN_CHANCE: f32 = 0.8;
const TOWN_TRIES: u64 = 160;
const TOWN_DEPTH: std::ops::RangeInclusive<i32> = 14..=35;
const TOWN_LEAST_DEPTH: i32 = 9;
const TOWN_UNEVEN: i32 = 14;
const TOWN_HALF: i32 = 36;
/// A ship graveyard may lie in each square of `GRAVEYARD_CELL` blocks, by `GRAVEYARD_CHANCE`, at
/// the first of `GRAVEYARD_TRIES` places on a shoal or a shelf `GRAVEYARD_DEPTH` deep: between
/// `GRAVEYARD_WRECKS` wrecks within `GRAVEYARD_REACH` blocks of it, `GRAVEYARD_MAPS` of them with
/// a treasure map.
const GRAVEYARD_CELL: i32 = 2048;
const GRAVEYARD_CHANCE: f32 = 0.8;
const GRAVEYARD_TRIES: u64 = 60;
const GRAVEYARD_DEPTH: std::ops::RangeInclusive<i32> = 12..=30;
const GRAVEYARD_WRECKS: (u64, u64) = (8, 12);
const GRAVEYARD_REACH: f32 = 34.0;
const GRAVEYARD_MAPS: usize = 2;
/// A wreck of a graveyard needs this much water over its keel.
const WRECK_ROOM: i32 = 8;
/// A sargasso sea may float in each square of `SARGASSO_CELL` blocks, by `SARGASSO_CHANCE`, at the
/// first of `SARGASSO_TRIES` places of the open warm sea (over `SARGASSO_WARM`) at least
/// `SARGASSO_DEPTH` deep, `SARGASSO_RADIUS` blocks wide; its mats in windrows along the wind, of
/// `SARGASSO_WINDROWS` blocks along it and across, thicker toward its middle.
const SARGASSO_CELL: i32 = 2048;
const SARGASSO_CHANCE: f32 = 0.8;
const SARGASSO_TRIES: u64 = 40;
const SARGASSO_WARM: f64 = 0.15;
const SARGASSO_DEPTH: i32 = 40;
const SARGASSO_RADIUS: (f32, f32) = (90.0, 150.0);
const SARGASSO_WINDROWS: (f64, f64) = (70.0, 10.0);
/// Under a sargasso sea a shoal swims in this share of the columns of chunks, of between
/// `SARGASSO_SHOAL` fish, in the `SARGASSO_SHOAL_DEPTH` blocks under the surface.
const SARGASSO_SHOAL_CHANCE: f32 = 0.7;
const SARGASSO_SHOAL: (u64, u64) = (5, 10);
const SARGASSO_SHOAL_DEPTH: i32 = 10;
/// What grows on the crest of a reef and the rim of a blue hole (`Seabed::Reef`): a coral in this
/// share of its columns, a sea pickle in `REEF_PICKLES` of them.
const REEF_CORALS: f32 = 0.55;
const REEF_PICKLES: f32 = 0.03;

/// How far from the place a barrier reef runs past its crest is looked for.
const CREST_SEARCH: i32 = 240;

const SALT_TOWN: u64 = 0x4400;
const SALT_GRAVEYARD: u64 = 0x4500;
const SALT_SARGASSO: u64 = 0x4600;
const SALT_REEF_CORAL: u64 = 0x4610;
const SALT_MATS: u64 = 0x4620;

/// A structure of the wonders, laid out: its blocks, its middle and the columns it covers.
pub struct Placed {
    pub middle: IVec3,
    low: IVec2,
    high: IVec2,
    blocks: StructureBlocks,
}

impl Placed {
    fn touches(&self, low: IVec2, high: IVec2) -> bool {
        self.low.cmple(high).all() && low.cmple(self.high).all()
    }
}

/// A sargasso sea.
#[derive(Debug, Clone, Copy)]
pub struct Sargasso {
    pub middle: IVec2,
    radius: f32,
    /// The way the wind lays its windrows, in radians.
    wind: f32,
}

/// The wonders of the seas of a world.
pub struct Wonders {
    seed: u32,
    towns: OnceMap<IVec2, Option<Arc<Placed>>>,
    graveyards: OnceMap<IVec2, Option<Arc<Placed>>>,
    sargassos: OnceMap<IVec2, Option<Sargasso>>,
    mats: [SuperSimplex; 2],
}

/// The column of `terrain` at `at` and whether it is of the open water of a sea biome.
fn sea_column(terrain: &TerrainNoises, at: IVec2) -> (ColumnShape, bool) {
    let shape = terrain.column_shape(at.x, at.y);
    let def = terrain.biomes().get(shape.biome);
    let ocean = def.has_tag(tags::OCEAN) && !def.ground.frozen;
    (shape, ocean)
}

/// The `attempt`th place a square `cell` of `side` blocks tries, `margin` inside it.
fn place_in(
    random: &PositionRandom<2>,
    salt: u64,
    cell: IVec2,
    side: i32,
    margin: i32,
    attempt: u64,
) -> IVec2 {
    let span = (side - 2 * margin) as u64;
    let salt = salt + 8 + 2 * attempt;
    cell * side
        + IVec2::new(
            margin + random.below(salt, span),
            margin + random.below(salt + 1, span),
        )
}

impl Wonders {
    pub fn new(seed: u32) -> Self {
        let hash = splitmix64(u64::from(seed) ^ SALT_MATS);
        Self {
            seed,
            towns: OnceMap::default(),
            graveyards: OnceMap::default(),
            sargassos: OnceMap::default(),
            mats: [
                SuperSimplex::new(hash as u32),
                SuperSimplex::new((hash >> 32) as u32),
            ],
        }
    }

    fn random(&self, cell: IVec2) -> PositionRandom<2> {
        PositionRandom {
            seed: self.seed,
            coords: [cell.x, cell.y],
        }
    }

    /// Where the wonder `kind` of the square `cell` (of `kind.cell()` blocks) lies, if it holds
    /// one: the middle of a town, of a graveyard, of a blue hole's floor, of a sargasso sea at
    /// the surface, or the place on the shelf a barrier reef runs past.
    pub fn site(&self, terrain: &TerrainNoises, kind: WonderKind, cell: IVec2) -> Option<IVec3> {
        let column = |(x, z): (f64, f64)| IVec2::new(x as i32, z as i32);
        match kind {
            WonderKind::DrownedTown => self.town(terrain, cell).map(|town| town.middle),
            WonderKind::ShipGraveyard => self.graveyard(terrain, cell).map(|yard| yard.middle),
            WonderKind::SargassoSea => self
                .sargasso(terrain, cell)
                .map(|sea| sea.middle.extend(SEA_LEVEL).xzy()),
            WonderKind::BlueHole => terrain.blue_hole_of(cell).map(|hole| {
                let at = column(hole.middle);
                at.extend(terrain.column_shape(at.x, at.y).height).xzy()
            }),
            WonderKind::BarrierReef => terrain.barrier_reef_of(cell).map(|reef| {
                let at = column(reef.anchor);
                at.extend(terrain.column_shape(at.x, at.y).height).xzy()
            }),
        }
    }

    /// The column of the crest of a barrier reef nearest to `anchor`, within
    /// `CREST_SEARCH` blocks, on its surface.
    pub fn reef_crest_near(&self, terrain: &TerrainNoises, anchor: IVec2) -> Option<IVec3> {
        let mut nearest: Option<(i32, IVec3)> = None;
        for dz in (-CREST_SEARCH..=CREST_SEARCH).step_by(4) {
            for dx in (-CREST_SEARCH..=CREST_SEARCH).step_by(4) {
                let at = anchor + IVec2::new(dx, dz);
                let shape = terrain.column_shape(at.x, at.y);
                let crest = shape.seabed == Some(Seabed::Reef) && SEA_LEVEL - shape.height <= 4;
                let distance = dx * dx + dz * dz;
                if crest && nearest.is_none_or(|(best, _)| distance < best) {
                    nearest = Some((distance, at.extend(shape.height).xzy()));
                }
            }
        }
        nearest.map(|(_, at)| at)
    }

    /// The drowned town of the square `cell`, if it holds one.
    pub fn town(&self, terrain: &TerrainNoises, cell: IVec2) -> Option<Arc<Placed>> {
        self.towns.get_or_make(cell, || {
            let middle = self.town_site(terrain, cell)?;
            Some(Arc::new(town::lay_out(self.seed, terrain, middle)))
        })
    }

    fn town_site(&self, terrain: &TerrainNoises, cell: IVec2) -> Option<IVec2> {
        let random = self.random(cell);
        if !terrain.has_sea_relief() || random.unit(SALT_TOWN) >= TOWN_CHANCE {
            return None;
        }
        let reach = TOWN_HALF + 8;
        (0..TOWN_TRIES).find_map(|attempt| {
            let middle = place_in(&random, SALT_TOWN, cell, TOWN_CELL, reach + 16, attempt);
            if !terrain.may_build(middle - reach, middle + reach) {
                return None;
            }
            let (shape, ocean) = sea_column(terrain, middle);
            let floor =
                |shape: &ColumnShape| matches!(shape.seabed, Some(Seabed::Shelf | Seabed::Slope));
            if !ocean || !floor(&shape) || !TOWN_DEPTH.contains(&(SEA_LEVEL - shape.height)) {
                return None;
            }
            let mut heights = Vec::new();
            for j in -2..=2 {
                for i in -2..=2 {
                    let at = middle + IVec2::new(i, j) * TOWN_HALF / 2;
                    let (shape, ocean) = sea_column(terrain, at);
                    if !ocean || !floor(&shape) || SEA_LEVEL - shape.height < TOWN_LEAST_DEPTH {
                        return None;
                    }
                    heights.push(shape.height);
                }
            }
            let (low, high) = (heights.iter().min()?, heights.iter().max()?);
            (high - low <= TOWN_UNEVEN).then_some(middle)
        })
    }

    /// The ship graveyard of the square `cell`, if it holds one.
    pub fn graveyard(&self, terrain: &TerrainNoises, cell: IVec2) -> Option<Arc<Placed>> {
        self.graveyards.get_or_make(cell, || {
            let random = self.random(cell);
            if !terrain.has_sea_relief() || random.unit(SALT_GRAVEYARD) >= GRAVEYARD_CHANCE {
                return None;
            }
            let reach = GRAVEYARD_REACH as i32 + 16;
            let treasure = super::ocean::TREASURE_REACH;
            let middle = (0..GRAVEYARD_TRIES).find_map(|attempt| {
                let middle = place_in(
                    &random,
                    SALT_GRAVEYARD,
                    cell,
                    GRAVEYARD_CELL,
                    reach + treasure + 16,
                    attempt,
                );
                if !terrain.may_build(middle - reach - treasure, middle + reach + treasure) {
                    return None;
                }
                let (shape, ocean) = sea_column(terrain, middle);
                let shoal = matches!(
                    shape.seabed,
                    Some(Seabed::Shelf | Seabed::Seamount | Seabed::Reef)
                );
                (ocean && shoal && GRAVEYARD_DEPTH.contains(&(SEA_LEVEL - shape.height)))
                    .then_some(middle.extend(shape.height).xzy())
            })?;
            Some(Arc::new(graveyard::lay_out(self.seed, terrain, middle)))
        })
    }

    /// The sargasso sea of the square `cell`, if it holds one.
    pub fn sargasso(&self, terrain: &TerrainNoises, cell: IVec2) -> Option<Sargasso> {
        self.sargassos.get_or_make(cell, || {
            let random = self.random(cell);
            if !terrain.has_sea_relief() || random.unit(SALT_SARGASSO) >= SARGASSO_CHANCE {
                return None;
            }
            let radius = SARGASSO_RADIUS.0
                + (SARGASSO_RADIUS.1 - SARGASSO_RADIUS.0) * random.unit(SALT_SARGASSO + 1);
            let reach = radius as i32 + 24;
            (0..SARGASSO_TRIES).find_map(|attempt| {
                let middle = place_in(&random, SALT_SARGASSO, cell, SARGASSO_CELL, reach, attempt);
                let warm = terrain.climate_at(middle.x, middle.y).temperature > SARGASSO_WARM;
                if !warm || !terrain.may_build(middle - reach, middle + reach) {
                    return None;
                }
                // open sea at its middle and all around it
                let open = |at: IVec2| {
                    let (shape, ocean) = sea_column(terrain, at);
                    ocean && SEA_LEVEL - shape.height >= SARGASSO_DEPTH
                };
                let around = (0..8).all(|k| {
                    let way = Vec2::from_angle(TAU * k as f32 / 8.0) * radius;
                    open(middle + way.as_ivec2())
                });
                (open(middle) && around).then_some(Sargasso {
                    middle,
                    radius,
                    wind: TAU * random.unit(SALT_SARGASSO + 2),
                })
            })
        })
    }

    /// The sargasso sea over the column of chunks `chunk_column`, if any.
    pub(super) fn sargasso_over(
        &self,
        terrain: &TerrainNoises,
        chunk_column: IVec2,
    ) -> Option<Sargasso> {
        if !terrain.has_sea_relief() {
            return None;
        }
        let middle = chunk_column * CHUNK_SIZE + CHUNK_SIZE / 2;
        let cell = middle.div_euclid(IVec2::splat(SARGASSO_CELL));
        let reach = |sea: &Sargasso| sea.radius * 1.3 + CHUNK_SIZE as f32;
        self.sargasso(terrain, cell)
            .filter(|sea| (middle - sea.middle).as_vec2().length() < reach(sea))
    }

    /// Whether a mat of the sargasso sea `sea` floats over the column `(x, z)`: in windrows along
    /// its wind, thicker toward its middle, ragged at its edge.
    fn mat(&self, sea: &Sargasso, x: i32, z: i32) -> bool {
        let offset = IVec2::new(x, z) - sea.middle;
        let (sin, cos) = sea.wind.sin_cos();
        let (along, across) = (
            f64::from(offset.x as f32 * cos + offset.y as f32 * sin),
            f64::from(offset.y as f32 * cos - offset.x as f32 * sin),
        );
        let [rows, detail] = &self.mats;
        let row = rows.get([along / SARGASSO_WINDROWS.0, across / SARGASSO_WINDROWS.1]);
        let fray = detail.get([f64::from(offset.x) / 7.0, f64::from(offset.y) / 7.0]);
        let edge = 1.0 + 0.25 * detail.get([along / 60.0, across / 60.0]);
        let reach = f64::from(offset.as_vec2().length() / sea.radius) / edge;
        let thick = 1.0 - reach * reach;
        thick > 0.0 && row + 0.3 * fray > 0.55 - 0.75 * thick
    }

    /// Grows the corals of the reefs of `column` and the mats of the sargasso sea over it,
    /// `sargasso`, in the chunk at `chunk_origin`.
    pub(super) fn decorate(
        &self,
        sargasso: Option<&Sargasso>,
        chunk: &mut Chunk,
        chunk_origin: IVec3,
        column: &Column,
    ) {
        if column.seabed.is_none() || column.ice.is_some() {
            return;
        }
        let depth = SEA_LEVEL - column.height;
        let mut set = |y: i32, id: BlockId| {
            let local = IVec3::new(column.x, y, column.z) - chunk_origin;
            let water = chunk
                .get(local)
                .is_some_and(|cell| cell.id == BlockId::Water);
            if Chunk::contains(local) && (water || y > SEA_LEVEL) {
                chunk.set(local, BlockData::new(id, BlockDirection::Front));
            }
        };
        if column.seabed == Some(Seabed::Reef) && depth >= 2 {
            let random = super::random_of(self.seed, column);
            let roll = random.unit(SALT_REEF_CORAL);
            if roll < REEF_PICKLES {
                set(
                    column.height + 1,
                    named_block("sea_pickle", BlockId::Seagrass),
                );
            } else if roll < REEF_CORALS {
                let corals = ["tube_coral", "branching_coral", "fan_coral", "soft_coral"];
                let coral = corals[random.below(SALT_REEF_CORAL + 1, corals.len() as u64) as usize];
                set(column.height + 1, named_block(coral, BlockId::Seagrass));
            }
        }
        if let Some(sea) = sargasso.filter(|_| depth > SARGASSO_SHOAL_DEPTH) {
            let random = super::random_of(self.seed, column);
            if self.mat(sea, column.x, column.z) {
                set(SEA_LEVEL + 1, named_block("sargassum", BlockId::Seagrass));
                // fronds hanging under it
                let hanging = random.below(SALT_MATS, 4);
                for dy in 0..hanging {
                    set(SEA_LEVEL - dy, BlockId::Kelp);
                }
            }
        }
    }

    /// The fish born with the chunk at `chunk_pos` under a sargasso sea: a shoal near the
    /// surface in most of its columns of chunks.
    pub(super) fn chunk_fish(
        &self,
        terrain: &TerrainNoises,
        chunk_pos: IVec3,
        columns: &ChunkColumns,
    ) -> Vec<ServerMob> {
        let random = PositionRandom {
            seed: self.seed,
            coords: [chunk_pos.x, chunk_pos.z],
        };
        let surface = SEA_LEVEL.div_euclid(CHUNK_SIZE);
        let under = (SEA_LEVEL - SARGASSO_SHOAL_DEPTH).div_euclid(CHUNK_SIZE);
        if !(under..=surface).contains(&chunk_pos.y) || !terrain.has_sea_relief() {
            return Vec::new();
        }
        let centre = columns.at(CHUNK_SIZE / 2, CHUNK_SIZE / 2);
        let over = self
            .sargasso_over(terrain, chunk_pos.xz())
            .is_some_and(|sea| {
                (IVec2::new(centre.x, centre.z) - sea.middle)
                    .as_vec2()
                    .length()
                    < sea.radius
            });
        if SEA_LEVEL - centre.height < SARGASSO_DEPTH / 2
            || !over
            || random.unit(SALT_SARGASSO + 3) >= SARGASSO_SHOAL_CHANCE
        {
            return Vec::new();
        }
        let size = SARGASSO_SHOAL.0
            + random.below(SALT_SARGASSO + 4, SARGASSO_SHOAL.1 - SARGASSO_SHOAL.0 + 1) as u64;
        let y = SEA_LEVEL - 2 - random.below(SALT_SARGASSO + 5, (SARGASSO_SHOAL_DEPTH - 3) as u64);
        if y.div_euclid(CHUNK_SIZE) != chunk_pos.y {
            return Vec::new();
        }
        let kind = if random.unit(SALT_SARGASSO + 6) < 0.7 {
            MobKind::Glintfin
        } else {
            MobKind::Shoalback
        };
        (0..size)
            .map(|i| {
                let salt = SALT_SARGASSO + 16 + 4 * i;
                let offset = Vec3::new(
                    random.unit(salt) * 6.0 - 3.0,
                    random.unit(salt + 1) - 0.5,
                    random.unit(salt + 2) * 6.0 - 3.0,
                );
                let position =
                    Vec3::new(centre.x as f32 + 0.5, y as f32 + 0.5, centre.z as f32 + 0.5)
                        + offset;
                ServerMob {
                    rotation: Quat::from_rotation_y(random.unit(salt + 3) * TAU),
                    action_ticks: 1 + i as u32 * 7,
                    ..ServerMob::new(kind, position)
                }
            })
            .collect()
    }

    /// The towns and the graveyards whose blocks may fall in the column of chunks `chunk_column`.
    pub(super) fn near(&self, terrain: &TerrainNoises, chunk_column: IVec2) -> Vec<Arc<Placed>> {
        if !terrain.has_sea_relief() {
            return Vec::new();
        }
        let low = chunk_column * CHUNK_SIZE;
        let high = low + CHUNK_SIZE - 1;
        let town = self.town(terrain, low.div_euclid(IVec2::splat(TOWN_CELL)));
        let yard = self.graveyard(terrain, low.div_euclid(IVec2::splat(GRAVEYARD_CELL)));
        town.into_iter()
            .chain(yard)
            .filter(|placed| placed.touches(low, high))
            .collect()
    }
}

impl Placed {
    /// Places its blocks that fall in the chunk at `chunk_pos`.
    pub fn place_blocks(&self, chunk: &mut Chunk, chunk_pos: IVec3) {
        self.blocks.place(chunk, chunk_pos);
    }

    /// What its chests in the chunk at `chunk_pos` hold, by their position in the chunk.
    pub fn chunk_containers(
        &self,
        chunk_pos: IVec3,
    ) -> impl Iterator<Item = (IVec3, Container)> + '_ {
        self.blocks.chunk_containers(chunk_pos)
    }
}

/// Blocks being laid out, and the containers among them.
#[derive(Default)]
struct Layout {
    blocks: Vec<(IVec3, Option<BlockData>)>,
    /// The blocks of the chests, placed after the others: nothing laid out later lies over them.
    chests: Vec<(IVec3, Option<BlockData>)>,
    containers: Vec<(IVec3, Container)>,
}

impl Layout {
    fn set(&mut self, at: IVec3, id: BlockId) {
        self.blocks
            .push((at, Some(BlockData::new(id, BlockDirection::Front))));
    }

    fn set_facing(&mut self, at: IVec3, id: BlockId, facing: BlockDirection) {
        self.blocks.push((at, Some(BlockData::new(id, facing))));
    }

    /// A chest at `at`, facing `facing`, holding `container`.
    fn chest(&mut self, at: IVec3, facing: BlockDirection, container: Container) {
        self.chests
            .push((at, Some(BlockData::new(BlockId::Chest, facing))));
        self.containers.push((at, container));
    }

    fn placed(mut self, middle: IVec3) -> Placed {
        self.blocks.append(&mut self.chests);
        let mut low = middle.xz();
        let mut high = middle.xz();
        for (at, _) in &self.blocks {
            low = low.min(at.xz());
            high = high.max(at.xz());
        }
        Placed {
            middle,
            low,
            high,
            blocks: StructureBlocks::new(self.blocks, self.containers),
        }
    }
}

/// A treasure map to `treasure` in a free slot of `container`, drawn by `random`.
pub(super) fn add_map(
    container: &mut Container,
    treasure: IVec3,
    random: &PositionRandom<3>,
    salt: u64,
) {
    let slots = CHEST_SLOTS as usize;
    let start = random.below(salt, CHEST_SLOTS as u64) as usize;
    if let Some(slot) = (0..slots)
        .map(|k| (start + k) % slots)
        .find(|&slot| container.slots[slot].is_none())
    {
        container.slots[slot] = Some(ItemStack {
            item_id: ItemId::TreasureMap,
            item_type: ItemType::Treasure { at: treasure },
            nb: 1,
        });
    }
}

mod graveyard;
mod town;

#[cfg(test)]
mod tests;
