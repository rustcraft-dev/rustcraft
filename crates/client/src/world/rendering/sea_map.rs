//! The sea map, socket S1 of the living sea (`docs/rfcs/living-sea.md`): for each column around
//! the player, how deep its water is and how far it lies from the shore, read from the blocks of
//! the loaded chunks, any water of any world (the sea, a lake, a pool a player dug).
//!
//! Its texels lie as those of the climate map (`climate.rs`): one per column, wrapped around, the
//! chunk columns of a round world laid by the way the chart gives them, and copied into its
//! texture by the render world one chunk column at a time (`ClimateWrites`). Each texel holds:
//!
//! - red: the blocks of water (or of the plants of the water) from the surface down to the
//!   floor, the first block under it that is not seen through (`seen_through`: flowers, glass);
//!   0 on land. Clamped to 255, and to the water seen where the chunks under it are not loaded;
//! - green: how far the column lies from the nearest column of land, in blocks, at most
//!   `SHORE_REACH`, 0 on land; plus `OPEN_SEA` where its top is the sea at its height, open to
//!   the sky (`SeaColumn::open`), which the sea sheet is drawn over (`world/sea`);
//! - blue and alpha: the height of the surface, the top of the water or of the ground, plus
//!   `SURFACE_OFFSET`, high byte then low byte. All four are 0 for a column not known.
//!
//! `chunk.wesl` reads it (`sea_column`) to colour the water by its depth, to light what lies
//! under it, to ride the sea sheet on the swell and to hide the top faces under it; the code reads
//! it through `SeaColumns`. A chunk column is scanned again when one of
//! its chunks comes or goes or one of its blocks changes, on the task pool, and the distances to
//! the shore of the chunk columns around it are worked out again once it is on the map.

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::{block_on, futures_lite::future};
use shared::world::cartography::seen_through;
use shared::world::liquid::{surface_height, SOURCE_LEVEL};
use shared::world::{
    BlockData, BlockId, Chunk, ChunkMap, Seam, MAX_VERTICAL_RENDER_DISTANCE, SEA_LEVEL,
};
use shared::CHUNK_SIZE;

use super::climate::{column_rows, laid, ClimateWrites, WorldBiomes, CLIMATE_MAP_SIZE};
use crate::frame_work::{self, Work};
use crate::portal::PortalCamera;
use crate::world::chart::WorldChart;
use crate::world::precipitation::occlusion::stops_rain;
use crate::world::{BlockChanged, ChunkLoadEvent, ClientWorldMap, MaterialResource};

/// The farthest distance to the shore the map tells apart, in blocks: farther water is as far.
pub const SHORE_REACH: i32 = 16;

/// What is added to the height of a surface to keep it in two bytes.
const SURFACE_OFFSET: i32 = 32768;

/// The bit of the green of a texel set where the column is the open sea (`SeaColumn::open`), above
/// the distance to the shore.
const OPEN_SEA: u8 = 0x80;

/// The chunks of a column looked down through, above and below the camera's: those the server
/// sends, and a few more being unloaded.
const VERTICAL_REACH: i32 = MAX_VERTICAL_RENDER_DISTANCE + 2;

/// The chunk columns scanned at once at most, the nearest first: entering a world brings
/// thousands.
const SCANS_IN_FLIGHT: usize = 64;

/// The chunk columns whose distances to the shore are worked out again in a frame at most.
const SHORES_PER_FRAME: usize = 24;

/// What the sea map holds of a column (`SeaColumns::at`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeaColumn {
    /// The height of the top of its water, or of its ground on land.
    pub surface: i32,
    /// The blocks of water over its floor, 0 on land (`is_water`).
    pub depth: u32,
    /// How far it lies from the nearest column of land, in blocks: 0 on land, `SHORE_REACH` at
    /// most.
    pub shore: u32,
    /// Whether its top is the sea at its height, open to the sky: a source of water (or a plant
    /// of the water) at `SEA_LEVEL` under nothing but decorations. Not a lake higher up, water
    /// under a roof or flowing away. The sea sheet is drawn over it (`world/sea`).
    pub open: bool,
}

impl SeaColumn {
    /// Whether the column is water at its top.
    #[allow(
        dead_code,
        reason = "for the foam and the sound of the sea (lots L3, L4)"
    )]
    pub fn is_water(&self) -> bool {
        self.depth > 0
    }

    /// The height of its floor: the top of the first block under its water.
    #[allow(
        dead_code,
        reason = "for the foam and the sound of the sea (lots L3, L4)"
    )]
    pub fn floor(&self) -> i32 {
        self.surface - self.depth as i32
    }
}

/// A column as a scan of its blocks found it: the height of its surface and the depth of its
/// water.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Scanned {
    surface: i32,
    depth: u32,
    open: bool,
}

/// The texel of a column scanned, its distance to the shore not known yet; of zeros for a column
/// not known.
fn texel(scanned: Option<Scanned>) -> [u8; 4] {
    let Some(Scanned {
        surface,
        depth,
        open,
    }) = scanned
    else {
        return [0; 4];
    };
    let height = (surface + SURFACE_OFFSET).clamp(1, u16::MAX as i32) as u16;
    let [high, low] = height.to_be_bytes();
    let open = if open && depth > 0 { OPEN_SEA } else { 0 };
    [depth.min(255) as u8, open, high, low]
}

/// The column of `texel`, if known.
fn column_of(texel: [u8; 4]) -> Option<SeaColumn> {
    let height = u16::from_be_bytes([texel[2], texel[3]]);
    (height != 0).then(|| SeaColumn {
        surface: i32::from(height) - SURFACE_OFFSET,
        depth: u32::from(texel[0]),
        shore: u32::from(texel[1] & !OPEN_SEA),
        open: texel[1] & OPEN_SEA != 0,
    })
}

/// A new sea map, where no column is known yet.
pub fn new_sea_map() -> Image {
    Image::new_fill(
        Extent3d {
            width: CLIMATE_MAP_SIZE,
            height: CLIMATE_MAP_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 4],
        // Not sRGB: the texels are numbers
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::default(),
    )
}

/// The start of the texel of the column `(x, z)` in the data of `map`, wrapped around.
fn texel_start(map: &Image, x: i32, z: i32) -> usize {
    let size = map.width() as i32;
    ((z.rem_euclid(size) * size + x.rem_euclid(size)) * 4) as usize
}

/// What the sea map `map` holds of the column `(x, z)` of the maps (the place of the world as
/// the chart lays it, the same on flat land), `None` while it is not known.
#[allow(
    dead_code,
    reason = "for the foam and the sound of the sea (lots L3, L4)"
)]
pub fn sea_column_at(map: &Image, x: i32, z: i32) -> Option<SeaColumn> {
    let start = texel_start(map, x, z);
    let texel = map.data.as_ref()?.get(start..start + 4)?;
    column_of(texel.try_into().ok()?)
}

/// What the sea map holds of the columns around the player, for the systems that read it (the
/// foam on the shore, the sound of the surf): see `SeaColumn`.
#[derive(SystemParam)]
#[allow(
    dead_code,
    reason = "for the foam and the sound of the sea (lots L3, L4)"
)]
pub struct SeaColumns<'w> {
    materials: Res<'w, MaterialResource>,
    images: Res<'w, Assets<Image>>,
}

#[allow(
    dead_code,
    reason = "for the foam and the sound of the sea (lots L3, L4)"
)]
impl SeaColumns<'_> {
    /// The column `(x, z)` of the maps, `None` while it is not known.
    pub fn at(&self, x: i32, z: i32) -> Option<SeaColumn> {
        sea_column_at(self.images.get(&self.materials.sea_map)?, x, z)
    }
}

/// What a scan meets in a cell: water (or a plant of the water), what it looks through (air,
/// plants, glass), or what stops it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Meets {
    Water,
    Through,
    Floor,
}

/// Whether the first block met from the top of a column, `block` at the height `y`, is the open
/// sea (`SeaColumn::open`), or `None` if the sky passes it (air, decorations).
fn open_sea(block: Option<BlockData>, y: i32) -> Option<bool> {
    let block = block?;
    if block.id.is_watery() {
        let source = block.id != BlockId::Water
            || surface_height(block.level) == surface_height(SOURCE_LEVEL);
        return Some(y == SEA_LEVEL && source);
    }
    stops_rain(block.id).then_some(false)
}

fn meets(id: Option<BlockId>) -> Meets {
    match id {
        None => Meets::Through,
        Some(id) if id.is_watery() => Meets::Water,
        Some(id) if seen_through(id) => Meets::Through,
        Some(_) => Meets::Floor,
    }
}

/// The surface and the water of the column `local` (x, z in its chunk) looking down through
/// `chunks`, the loaded chunks of its column from the top, with their heights: the first water
/// or block not seen through from the top, then the water down to the first block under it that
/// is neither water nor seen through. `None` where nothing is loaded but air. With it, the height
/// of the floor it stopped at, the lowest block it read, `None` if it read every chunk.
fn scan_column(chunks: &[(i32, Chunk)], local: IVec2) -> (Option<Scanned>, Option<i32>) {
    let mut surface = None;
    let mut lowest = None;
    // whether the top is the open sea, once a block the sky does not pass is met
    let mut open = None;
    // the top of the cell `y` stops the scan
    let floor = |surface: Option<i32>, top: i32, open: Option<bool>| match surface {
        Some(surface) => Scanned {
            surface,
            depth: (surface - top) as u32,
            open: open == Some(true),
        },
        None => Scanned {
            surface: top,
            depth: 0,
            open: false,
        },
    };
    for (chunk_y, chunk) in chunks {
        let bottom = chunk_y * CHUNK_SIZE;
        if let Some(cell) = chunk.uniform() {
            open = open.or_else(|| open_sea(cell.copied(), bottom + CHUNK_SIZE - 1));
            match meets(cell.map(|block| block.id)) {
                Meets::Floor => {
                    let top = bottom + CHUNK_SIZE;
                    return (Some(floor(surface, top, open)), Some(top - 1));
                }
                Meets::Water => {
                    surface.get_or_insert(bottom + CHUNK_SIZE);
                }
                Meets::Through => {}
            }
            if surface.is_some() {
                lowest = Some(bottom);
            }
            continue;
        }
        for local_y in (0..CHUNK_SIZE).rev() {
            let y = bottom + local_y;
            let block = chunk.get(IVec3::new(local.x, local_y, local.y)).copied();
            open = open.or_else(|| open_sea(block, y));
            match meets(block.map(|block| block.id)) {
                Meets::Floor => return (Some(floor(surface, y + 1, open)), Some(y)),
                Meets::Water => {
                    surface.get_or_insert(y + 1);
                }
                Meets::Through => {}
            }
            if surface.is_some() {
                lowest = Some(y);
            }
        }
    }
    // Water over chunks that are not loaded: as deep as it is seen
    let scanned = surface.map(|surface| Scanned {
        surface,
        depth: (surface - lowest.unwrap_or(surface)) as u32,
        open: open == Some(true),
    });
    (scanned, None)
}

/// The texels of the chunk column whose loaded chunks are `chunks`, from the top, by `x * 16 +
/// z`, their distances to the shore not known yet; and the lowest floor its columns stopped at,
/// `None` if one of them read every chunk (`Read::floor`).
fn scan_chunk_column(chunks: &[(i32, Chunk)]) -> (Vec<[u8; 4]>, Option<i32>) {
    let mut floor = Some(i32::MAX);
    let texels = (0..CHUNK_SIZE * CHUNK_SIZE)
        .map(|index| {
            let local = IVec2::new(index / CHUNK_SIZE, index % CHUNK_SIZE);
            let (scanned, stopped_at) = scan_column(chunks, local);
            floor = floor.zip(stopped_at).map(|(lowest, y)| lowest.min(y));
            texel(scanned)
        })
        .collect();
    (texels, floor)
}

/// The columns along a side of the window `shore_distances` reads: those of a chunk column and
/// those within `SHORE_REACH` of it.
const WINDOW: usize = (CHUNK_SIZE + 2 * SHORE_REACH) as usize;

/// Works out again the distances to the shore of the columns of the chunk column `place` of
/// `map`, from the columns of `map` within `SHORE_REACH` of them: the straight distance to the
/// nearest known column of land, at least 1 in the water. Returns its texels, by `x * 16 + z`,
/// if one of them changed. A column that is not water keeps 0, which it always holds.
fn shore_distances(map: &mut Image, place: IVec2) -> Option<Vec<[u8; 4]>> {
    let reach = SHORE_REACH as usize;
    let side = CHUNK_SIZE as usize;
    let corner = place * CHUNK_SIZE - SHORE_REACH;
    let size = map.texture_descriptor.size.width as i32;
    let data = map.data.as_mut()?;
    // The start of the texel of the column (i, j) of the window, wrapped around
    let xs: [usize; WINDOW] =
        std::array::from_fn(|i| ((corner.x + i as i32).rem_euclid(size) * 4) as usize);
    let zs: [usize; WINDOW] =
        std::array::from_fn(|j| ((corner.y + j as i32).rem_euclid(size) * size * 4) as usize);
    let at = |i: usize, j: usize| zs[j] + xs[i];
    let water = |data: &[u8], i: usize, j: usize| data[at(i, j)] > 0;
    if !(reach..reach + side).any(|i| (reach..reach + side).any(|j| water(data, i, j))) {
        return None;
    }
    let mut land = [false; WINDOW * WINDOW];
    for i in 0..WINDOW {
        for j in 0..WINDOW {
            let start = at(i, j);
            // known (a height) and not water
            land[i * WINDOW + j] = data[start] == 0 && (data[start + 2] | data[start + 3]) != 0;
        }
    }
    // For each row of the window along z, and each column of the chunk along x, the square of
    // the distance to the nearest land along x
    let far = (SHORE_REACH * SHORE_REACH + 1) as u32;
    let mut along_x = [far; WINDOW * CHUNK_SIZE as usize];
    if land.contains(&true) {
        for j in 0..WINDOW {
            for x in 0..side {
                let i = x + reach;
                along_x[j * side + x] = (0..=reach)
                    .find(|&d| land[(i - d) * WINDOW + j] || land[(i + d) * WINDOW + j])
                    .map_or(far, |d| (d * d) as u32);
            }
        }
    }
    let mut changed = false;
    let mut texels = Vec::with_capacity(side * side);
    for x in 0..side {
        for z in 0..side {
            let j = z + reach;
            let start = at(x + reach, j);
            let texel = &mut data[start..start + 4];
            if texel[0] > 0 {
                let squared = (0..=2 * reach)
                    .map(|k| {
                        along_x[(j + k - reach) * side + x]
                            + ((k as i32 - SHORE_REACH).pow(2) as u32)
                    })
                    .min()
                    .unwrap_or(far);
                let shore = ((squared as f32).sqrt().round() as i32).clamp(1, SHORE_REACH) as u8;
                let green = shore | (texel[1] & OPEN_SEA);
                changed |= texel[1] != green;
                texel[1] = green;
            }
            texels.push(<[u8; 4]>::try_from(&*texel).unwrap());
        }
    }
    changed.then_some(texels)
}

/// What laying a scan on the map changed of a chunk column (`lay_scan`), the least first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Change {
    Nothing,
    /// Depths, surfaces or the open sea, which leave every distance to the shore as it was.
    Texels,
    /// Which columns are water, but not which are land: its own distances to the shore.
    Water,
    /// Which columns are land: the distances of the chunk columns around it as well.
    Land,
}

/// Writes the texels of a scan of the chunk column `place` on `map`, by `x * 16 + z`, keeping
/// the distance to the shore of each column that was water and still is, and says what changed.
fn lay_scan(map: &mut Image, place: IVec2, texels: &[[u8; 4]]) -> Change {
    let size = map.width() as i32;
    let Some(data) = map.data.as_mut() else {
        return Change::Nothing;
    };
    // (the depth of a column known is never 0 in the water, nor its height anywhere)
    let water = |texel: [u8; 4]| texel[0] > 0;
    let land = |texel: [u8; 4]| texel[0] == 0 && (texel[2] | texel[3]) != 0;
    // the map's side is a number of chunk columns
    let corner = (place * CHUNK_SIZE).rem_euclid(IVec2::splat(size));
    let mut change = Change::Nothing;
    for (index, texel) in texels.iter().enumerate() {
        let local = IVec2::new(index as i32 / CHUNK_SIZE, index as i32 % CHUNK_SIZE);
        let at = corner + local;
        let start = ((at.y * size + at.x) * 4) as usize;
        let old: [u8; 4] = data[start..start + 4].try_into().unwrap();
        let mut new = *texel;
        if water(old) && water(new) {
            new[1] |= old[1] & !OPEN_SEA;
        }
        if new != old {
            change = change.max(if land(old) != land(new) {
                Change::Land
            } else if water(old) != water(new) {
                Change::Water
            } else {
                Change::Texels
            });
            data[start..start + 4].copy_from_slice(&new);
        }
    }
    change
}

/// The texels of the chunk column `place` of `map`, by `x * 16 + z`.
fn column_texels(map: &Image, place: IVec2) -> Vec<[u8; 4]> {
    (0..CHUNK_SIZE * CHUNK_SIZE)
        .map(|index| {
            let local = IVec2::new(index / CHUNK_SIZE, index % CHUNK_SIZE);
            let start = texel_start(
                map,
                place.x * CHUNK_SIZE + local.x,
                place.y * CHUNK_SIZE + local.y,
            );
            map.data.as_ref().unwrap()[start..start + 4]
                .try_into()
                .unwrap()
        })
        .collect()
}

/// The chunk columns being scanned, and those whose shore is to be worked out again.
#[derive(Resource, Default)]
pub struct SeaMap {
    /// The chunk columns to scan, of the world's chunks (not of the maps).
    dirty: HashSet<IVec2>,
    /// The scans being done, with the way their column goes on the maps and what they read.
    tasks: HashMap<IVec2, (Seam, Read, Work<(Vec<[u8; 4]>, Option<i32>)>)>,
    /// What the last scan laid of each chunk column read, while it is neither dirty nor being
    /// scanned: a chunk coming or going that it did not read leaves it as it is (`Read`).
    read: HashMap<IVec2, Read>,
    /// The chunk columns of the maps whose distances to the shore are to be worked out again.
    shores: HashSet<IVec2>,
    /// The way to the maps from each sheet of the round world around, if any.
    ways: [Seam; 6],
    /// The chunk columns of the maps holding a column of the open sea (`SeaColumn::open`).
    open: HashSet<IVec2>,
}

/// The chunks a scan of a chunk column read: in a flight, most chunks that come and go lie in
/// the sky (air, which `column_chunks` leaves out) or under the sea floor and the ground, where
/// no scan of their column reads, and scanning each column again for each of its chunks cost
/// 0.26 ms of every frame of the main thread at a render distance of 32.
#[derive(Clone, Copy, Debug)]
struct Read {
    /// The chunk the camera was in, whose height sets the chunks looked down through
    /// (`VERTICAL_REACH`).
    eye_chunk: i32,
    /// The chunks it read, by height from `eye_chunk - VERTICAL_REACH`, a bit each: those of
    /// `column_chunks`.
    chunks: u32,
    /// The lowest floor its columns stopped at: under it, no block was read. `None` if a column
    /// found no floor in the chunks loaded, which a chunk under them may give it.
    floor: Option<i32>,
}

impl Read {
    fn new(eye_chunk: i32, chunks: &[(i32, Chunk)]) -> Self {
        let bottom = eye_chunk - VERTICAL_REACH;
        Self {
            eye_chunk,
            chunks: chunks
                .iter()
                .fold(0, |bits, (y, _)| bits | (1 << (y - bottom))),
            floor: None,
        }
    }

    /// Whether a scan of the column made now, the camera in the chunk `eye_chunk`, could find
    /// another thing than this one did after `chunk` of its column came or went, `map` holding
    /// it now or not: the chunks over its floor that it read must be those a scan would read.
    /// (A block changed marks the column apart.)
    fn changed_by(&self, map: &ChunkMap, chunk: IVec3, eye_chunk: i32) -> bool {
        if eye_chunk != self.eye_chunk {
            return true;
        }
        let bottom = eye_chunk - VERTICAL_REACH;
        if !(bottom..=eye_chunk + VERTICAL_REACH).contains(&chunk.y) {
            return false;
        }
        if self
            .floor
            .is_some_and(|floor| (chunk.y + 1) * CHUNK_SIZE <= floor)
        {
            return false;
        }
        let read = self.chunks & (1 << (chunk.y - bottom)) != 0;
        // (`column_chunks` reads it if it is held and not of air)
        let readable = map
            .chunk(chunk)
            .is_some_and(|chunk| chunk.uniform() != Some(None));
        read || readable
    }
}

impl SeaMap {
    /// Marks the chunk column of `chunk` to scan again as the chunk came or went, unless the
    /// last scan laid of it read nothing it changed (`Read::changed_by`).
    fn chunk_moved(&mut self, map: &ChunkMap, chunk: IVec3, eye_chunk: Option<i32>) {
        let column = chunk.xz();
        if !self.dirty.contains(&column) && !self.tasks.contains_key(&column) {
            if let (Some(read), Some(eye_chunk)) = (self.read.get(&column), eye_chunk) {
                if !read.changed_by(map, chunk, eye_chunk) {
                    return;
                }
            }
        }
        self.read.remove(&column);
        self.dirty.insert(column);
    }

    /// Whether a column of the open sea lies within `reach` chunk columns of the chunk column
    /// `place` of the maps, along x and z.
    pub fn open_sea_near(&self, place: IVec2, reach: i32) -> bool {
        (-reach..=reach)
            .any(|dx| (-reach..=reach).any(|dz| self.open.contains(&(place + IVec2::new(dx, dz)))))
    }
}

/// Keeps the sea map up to date with the chunks: scans the chunk columns whose chunks came,
/// went or changed, lays what the scans found on the map, and works out the distances to the
/// shore around them. A new world empties it, and the columns held are scanned again.
#[allow(clippy::too_many_arguments)]
pub fn update_sea_map_system(
    mut sea: ResMut<SeaMap>,
    biomes: Option<Res<WorldBiomes>>,
    mut chunk_loads: MessageReader<ChunkLoadEvent>,
    mut block_changes: MessageReader<BlockChanged>,
    world_map: Res<ClientWorldMap>,
    materials: Res<MaterialResource>,
    mut images: ResMut<Assets<Image>>,
    mut writes: ResMut<ClimateWrites>,
    chart: Option<Res<WorldChart>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
) {
    if !writes.sea_columns.is_empty() {
        writes.sea_columns.clear();
    }
    let ways = chart
        .as_ref()
        .map_or([Seam::IDENTITY; 6], |chart| chart.maps());
    let new_world = biomes.is_some_and(|biomes| biomes.is_changed());
    let sea = &mut *sea;
    if new_world || sea.ways != ways {
        *sea = SeaMap { ways, ..default() };
        if new_world {
            // emptied where it is, as the climate map: a new map of 17 MB is slow to make
            if let Some(mut image) = images.get_mut(&materials.sea_map) {
                match image.data.as_mut() {
                    Some(data) => data.fill(0),
                    None => *image = new_sea_map(),
                }
            }
        }
        sea.dirty
            .extend(world_map.blocks.chunk_positions().map(|chunk| chunk.xz()));
    }
    let eye_chunk = |camera: &GlobalTransform| {
        let eye = camera.translation().floor().as_ivec3();
        eye.y.div_euclid(CHUNK_SIZE)
    };
    let eye = cameras.iter().next().map(eye_chunk);
    for load in chunk_loads.read() {
        let (ChunkLoadEvent::Loaded(chunk) | ChunkLoadEvent::Unloaded { chunk, .. }) = *load;
        sea.chunk_moved(&world_map.blocks, chunk, eye);
    }
    for change in block_changes.read() {
        let column = change.position.xz().div_euclid(IVec2::splat(CHUNK_SIZE));
        sea.read.remove(&column);
        sea.dirty.insert(column);
    }
    let way_of = |column: IVec2| {
        let middle = (column.as_vec2() + 0.5) * CHUNK_SIZE as f32;
        chart.as_ref().map_or(Seam::IDENTITY, |chart| {
            chart.on_the_maps(middle.x, middle.y)
        })
    };

    // The scans done go on the map
    let mut done = Vec::new();
    let SeaMap { tasks, read, .. } = &mut *sea;
    tasks.retain(
        |column, (way, chunks, task)| match block_on(future::poll_once(task)) {
            Some((texels, floor)) => {
                // (a column of no chunk held keeps nothing: those of a flight go behind it)
                if chunks.chunks != 0 {
                    read.insert(*column, Read { floor, ..*chunks });
                }
                done.push(laid(*column, way, texels));
                false
            }
            None => true,
        },
    );
    if let Some(image) = images.get_mut_untracked(&materials.sea_map) {
        if image.width() == CLIMATE_MAP_SIZE {
            let size = image.width() as i32;
            // the nearest to the camera first
            let centre = cameras.iter().next().map_or(IVec2::ZERO, |camera| {
                let at = camera.translation().floor().as_ivec3();
                at.xz().div_euclid(IVec2::splat(CHUNK_SIZE))
            });
            for (place, texels) in lay_scans(sea, image, done, centre) {
                writes.sea_map = materials.sea_map.id();
                writes.sea_columns.push(column_rows(place, &texels, size));
            }
        }
    }

    // New scans, the nearest first
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let centre = camera
        .translation()
        .floor()
        .as_ivec3()
        .xz()
        .div_euclid(IVec2::splat(CHUNK_SIZE));
    let eye_chunk = eye_chunk(camera);
    let free = SCANS_IN_FLIGHT.saturating_sub(sea.tasks.len());
    if free == 0 || sea.dirty.is_empty() {
        return;
    }
    let mut nearest: Vec<IVec2> = sea.dirty.iter().copied().collect();
    let count = nearest.len().min(free);
    let distance = |column: &IVec2| (*column - centre).length_squared();
    if count < nearest.len() {
        nearest.select_nth_unstable_by_key(count - 1, distance);
    }
    nearest.truncate(count);
    nearest.sort_unstable_by_key(distance);
    for column in nearest {
        sea.dirty.remove(&column);
        sea.read.remove(&column);
        let chunks = column_chunks(
            &world_map.blocks,
            column,
            eye_chunk + VERTICAL_REACH,
            eye_chunk - VERTICAL_REACH,
        );
        let read = Read::new(eye_chunk, &chunks);
        // (a scan of it under way is dropped, which cancels it)
        let task = frame_work::spawn(async move { scan_chunk_column(&chunks) });
        sea.tasks.insert(column, (way_of(column), read, task));
    }
}

/// Lays the scans `done` on `image`, works out the distances to the shore around them, and
/// those of the chunk columns waiting nearest to `centre`. Returns the chunk columns of the maps
/// written, with their texels, for the texture.
fn lay_scans(
    sea: &mut SeaMap,
    image: &mut Image,
    done: Vec<(IVec2, Vec<[u8; 4]>)>,
    centre: IVec2,
) -> Vec<(IVec2, Vec<[u8; 4]>)> {
    let mut written = Vec::new();
    let mut changes = Vec::with_capacity(done.len());
    for (place, texels) in &done {
        changes.push((*place, lay_scan(image, *place, texels)));
        if texels.iter().any(|texel| texel[1] & OPEN_SEA != 0) {
            sea.open.insert(*place);
        } else {
            sea.open.remove(place);
        }
    }
    // Their shores at once, after every scan is laid, those around a change of the land after:
    // the window of a chunk column's distances (`shore_distances`) holds the chunk columns
    // around it and no more.
    for (place, change) in &changes {
        if *change == Change::Land {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if (dx, dz) != (0, 0) {
                        sea.shores.insert(*place + IVec2::new(dx, dz));
                    }
                }
            }
        }
    }
    for (place, change) in changes {
        if change >= Change::Water {
            sea.shores.remove(&place);
            shore_distances(image, place);
        }
        if change > Change::Nothing {
            written.push((place, column_texels(image, place)));
        }
    }
    // the nearest to the camera first
    if !sea.shores.is_empty() {
        let mut shores: Vec<IVec2> = sea.shores.iter().copied().collect();
        let count = shores.len().min(SHORES_PER_FRAME);
        if count < shores.len() {
            shores
                .select_nth_unstable_by_key(count - 1, |place| (*place - centre).length_squared());
        }
        for place in &shores[..count] {
            sea.shores.remove(place);
            if let Some(texels) = shore_distances(image, *place) {
                written.push((*place, texels));
            }
        }
    }
    written
}

/// The chunks of the chunk column `column` held in `map` from `top` down to `bottom`, with their
/// heights, but those of air.
fn column_chunks(map: &ChunkMap, column: IVec2, top: i32, bottom: i32) -> Vec<(i32, Chunk)> {
    (bottom..=top)
        .rev()
        .filter_map(|y| Some((y, map.chunk(IVec3::new(column.x, y, column.y))?.clone())))
        .filter(|(_, chunk)| chunk.uniform() != Some(None))
        .collect()
}

/// Numbers drawn at random from `seed`, each under the bound it is asked with.
#[cfg(test)]
pub(crate) fn random_below(mut seed: u64) -> impl FnMut(u64) -> u64 {
    move |below| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    }
}

/// A chunk of air, of stone, of water, or of a floor at a height of its own in each column with
/// water over it, `on_the_floor` between the two or air a few blocks up.
#[cfg(test)]
pub(crate) fn random_chunk(random: &mut dyn FnMut(u64) -> u64, on_the_floor: BlockId) -> Chunk {
    let block = |id| BlockData::new(id, shared::world::BlockDirection::Front);
    match random(5) {
        0 => Chunk::new(),
        1 => Chunk::filled(block(BlockId::Stone)),
        2 => Chunk::filled(block(BlockId::Water)),
        kind => {
            let mut chunk = Chunk::new();
            for x in 0..CHUNK_SIZE {
                for z in 0..CHUNK_SIZE {
                    let floor = random(CHUNK_SIZE as u64) as i32;
                    for y in 0..CHUNK_SIZE {
                        let id = match y.cmp(&floor) {
                            std::cmp::Ordering::Less => BlockId::Stone,
                            std::cmp::Ordering::Equal if kind == 3 => on_the_floor,
                            _ if kind == 4 && y > floor + 4 => continue,
                            _ => BlockId::Water,
                        };
                        chunk.set(IVec3::new(x, y, z), block(id));
                    }
                }
            }
            chunk
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::climate::write_column;
    use super::*;
    use shared::world::BlockDirection;

    fn block(id: BlockId) -> BlockData {
        BlockData::new(id, BlockDirection::Front)
    }

    /// A sea over a chunk column at 0, 0: stone up to `floor(x)` (its top), water up to
    /// `SEA_LEVEL` (its surface a block higher), air above, in chunks 0 to 4.
    fn sea(floor: impl Fn(i32) -> i32) -> ChunkMap {
        let mut map = ChunkMap::default();
        for y in 0..5 {
            map.insert_chunk(IVec3::new(0, y, 0), Chunk::new());
        }
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                for y in 0..=SEA_LEVEL {
                    let id = if y < floor(x) {
                        BlockId::Stone
                    } else {
                        BlockId::Water
                    };
                    map.set_block(IVec3::new(x, y, z), block(id));
                }
            }
        }
        map
    }

    fn scanned(map: &ChunkMap, x: i32, z: i32) -> Option<SeaColumn> {
        let chunks = column_chunks(map, IVec2::ZERO, 6, -2);
        let (texels, _) = scan_chunk_column(&chunks);
        column_of(texels[(x * CHUNK_SIZE + z) as usize])
    }

    #[test]
    fn the_map_gives_a_greater_depth_over_a_deeper_floor() {
        // the floor falls away along x
        let map = sea(|x| 58 - 3 * x);
        let shallow = scanned(&map, 1, 4).unwrap();
        let deep = scanned(&map, 12, 4).unwrap();
        assert!(shallow.is_water() && deep.is_water());
        assert_eq!(shallow.surface, deep.surface, "one sea, one surface");
        assert!(deep.depth > shallow.depth, "{shallow:?}, {deep:?}");
        // the floor is the top of the stone
        assert_eq!(deep.floor(), 58 - 3 * 12);
    }

    #[test]
    fn plants_in_the_water_are_water_and_a_cave_under_the_floor_is_not() {
        let mut map = sea(|_| 40);
        // seagrass on the floor, and a cave under it, open to nothing
        map.set_block(IVec3::new(3, 40, 3), block(BlockId::Seagrass));
        for y in 30..36 {
            map.set_block(IVec3::new(3, y, 3), block(BlockId::Water));
        }
        let open = scanned(&map, 4, 4).unwrap();
        let over_the_cave = scanned(&map, 3, 3).unwrap();
        assert_eq!(over_the_cave, open);
    }

    /// `sea_light` in `chunk.wesl` lights a face under the water as the sky would through the
    /// water of its column from the floor up, and from the light levels of the cells below the
    /// floor: a cave sealed under the floor of a sea deeper than the light levels reach stays
    /// dark.
    #[test]
    fn a_cave_sealed_under_a_deep_sea_floor_stays_dark() {
        use super::super::lighting::{LightVolume, TerrainPrior};
        let mut map = sea(|_| 24);
        // a cave under the floor, closed on every side
        for x in 5..9 {
            for z in 5..9 {
                for y in 16..20 {
                    map.remove_block(IVec3::new(x, y, z));
                }
            }
        }
        let column = scanned(&map, 6, 6).unwrap();
        assert!(column.depth > u32::from(super::super::lighting::MAX_LIGHT));
        // the cave lies under the floor, out of the water the sky lights through
        assert!(column.floor() > 19);
        let chunks: Vec<IVec3> = (0..5).map(|y| IVec3::new(0, y, 0)).collect();
        let volume = LightVolume::of_chunks(&map, &chunks, &mut TerrainPrior::new(None));
        assert_eq!(volume.light(IVec3::new(6, 17, 6)).sky, 0);
    }

    #[test]
    fn a_column_of_land_has_no_water_even_by_the_sea() {
        let mut map = sea(|x| if x < 4 { 70 } else { 40 });
        // a pool on the land's top is water
        for x in 0..4 {
            for y in 62..70 {
                for z in 0..CHUNK_SIZE {
                    map.set_block(IVec3::new(x, y, z), block(BlockId::Stone));
                }
            }
        }
        map.set_block(IVec3::new(1, 69, 1), block(BlockId::Water));
        let land = scanned(&map, 0, 5).unwrap();
        assert!(!land.is_water());
        assert_eq!(land.surface, 70);
        let pool = scanned(&map, 1, 1).unwrap();
        assert!(
            pool.is_water() && pool.surface == 70 && pool.depth == 1,
            "{pool:?}"
        );
        // nothing loaded, nothing known
        assert_eq!(scanned(&ChunkMap::default(), 0, 0), None);
    }

    #[test]
    fn the_water_is_farther_from_the_shore_the_farther_out_it_lies() {
        // land along x below 4, sea beyond, across two chunk columns side by side
        let mut image = new_sea_map();
        for column in [IVec2::ZERO, IVec2::X] {
            let texels: Vec<[u8; 4]> = (0..CHUNK_SIZE * CHUNK_SIZE)
                .map(|index| {
                    let x = column.x * CHUNK_SIZE + index / CHUNK_SIZE;
                    let depth = if x < 4 { 0 } else { 10 };
                    texel(Some(Scanned {
                        surface: 62,
                        depth,
                        open: depth > 0,
                    }))
                })
                .collect();
            write_column(&mut image, column, &texels);
        }
        shore_distances(&mut image, IVec2::ZERO);
        shore_distances(&mut image, IVec2::X);
        let shore = |x: i32| sea_column_at(&image, x, 7).unwrap().shore;
        assert_eq!(shore(2), 0, "land");
        assert!(shore(4) >= 1);
        for x in 4..30 {
            assert!(
                shore(x + 1) >= shore(x),
                "{x}: {} then {}",
                shore(x),
                shore(x + 1)
            );
        }
        assert!(shore(10) > shore(5));
        assert_eq!(shore(31), SHORE_REACH as u32, "as far as the map tells");
        // the distances leave alone whether the water is the open sea
        assert!((4..32).all(|x| sea_column_at(&image, x, 7).unwrap().open));
        assert!(!sea_column_at(&image, 2, 7).unwrap().open);
    }

    /// A chunk coming or going that the last scan of its column did not read, as `Read` tells,
    /// leaves the column as a new scan finds it: chunks of air, of stone, of water, of a sea
    /// floor with plants at any height, loaded, replaced and unloaded at random, under a camera
    /// moving up and down.
    #[test]
    fn a_chunk_the_last_scan_did_not_read_changes_nothing_a_scan_finds() {
        let mut random = random_below(0x9e37_79b9_7f4a_7c15_u64);
        let (mut skipped, mut events) = (0, 0);
        for _ in 0..60 {
            let mut map = ChunkMap::default();
            for y in -14..14 {
                if random(3) > 0 {
                    map.insert_chunk(
                        IVec3::new(0, y, 0),
                        random_chunk(&mut random, BlockId::Seagrass),
                    );
                }
            }
            let mut eye = random(10) as i32 - 5;
            let scan = |map: &ChunkMap, eye: i32| {
                let chunks =
                    column_chunks(map, IVec2::ZERO, eye + VERTICAL_REACH, eye - VERTICAL_REACH);
                let (texels, floor) = scan_chunk_column(&chunks);
                (
                    texels,
                    Read {
                        floor,
                        ..Read::new(eye, &chunks)
                    },
                )
            };
            let (mut texels, mut read) = scan(&map, eye);
            for _ in 0..40 {
                if random(8) == 0 {
                    eye += random(3) as i32 - 1;
                }
                let at = IVec3::new(0, random(28) as i32 - 14, 0);
                if random(3) == 0 {
                    map.remove_chunk(at);
                } else {
                    map.insert_chunk(at, random_chunk(&mut random, BlockId::Seagrass));
                }
                events += 1;
                if read.changed_by(&map, at, eye) {
                    (texels, read) = scan(&map, eye);
                } else {
                    skipped += 1;
                    assert_eq!(
                        scan(&map, eye).0,
                        texels,
                        "chunk {at} under the camera at {eye}"
                    );
                }
            }
        }
        // (the test sees both)
        assert!(
            skipped > events / 10 && skipped < events,
            "{skipped} of {events}"
        );
    }

    #[test]
    fn a_column_is_read_back_as_it_was_written_also_below_the_sea_and_west_of_the_origin() {
        let mut image = new_sea_map();
        let deep = Scanned {
            surface: -300,
            depth: 400,
            open: false,
        };
        let texels = vec![texel(Some(deep)); (CHUNK_SIZE * CHUNK_SIZE) as usize];
        write_column(&mut image, IVec2::new(-2, -1), &texels);
        let column = sea_column_at(&image, -20, -3).unwrap();
        assert_eq!(column.surface, -300);
        assert_eq!(column.depth, 255, "as deep as a byte tells");
        assert_eq!(sea_column_at(&image, 20, 3), None);
    }

    #[test]
    fn the_open_sea_is_the_sea_at_its_height_over_any_floor() {
        let mut map = sea(|_| SEA_LEVEL - 19);
        let deep = scanned(&map, 3, 3).unwrap();
        assert!(deep.open, "{deep:?}");
        // shallower over a reef
        map.set_block(IVec3::new(5, SEA_LEVEL - 4, 5), block(BlockId::Stone));
        let shallow = scanned(&map, 5, 5).unwrap();
        assert!(shallow.open && shallow.depth < deep.depth, "{shallow:?}");
        // a plant of the sea fills its cell with water, and grass over it lets the sky through
        map.set_block(IVec3::new(6, SEA_LEVEL, 6), block(BlockId::Seagrass));
        map.set_block(IVec3::new(7, SEA_LEVEL + 1, 7), block(BlockId::TallGrass));
        for (x, z) in [(6, 6), (7, 7)] {
            assert!(scanned(&map, x, z).unwrap().open, "{x} {z}");
        }
    }

    /// The sea sheet is drawn over the open sea alone, and the top faces of the water are hidden
    /// under it: over land, a roof or a lake higher up it would hide what is there.
    #[test]
    fn land_a_roof_water_higher_up_or_flowing_away_are_not_the_open_sea() {
        let mut map = sea(|_| SEA_LEVEL - 19);
        // a beach at the height of the sea
        map.set_block(IVec3::new(1, SEA_LEVEL, 1), block(BlockId::Sand));
        // a roof over the water, of planks or of glass
        map.set_block(IVec3::new(2, SEA_LEVEL + 5, 2), block(BlockId::OakPlanks));
        map.set_block(IVec3::new(5, SEA_LEVEL + 3, 5), block(BlockId::Glass));
        // a pool above the sea
        map.set_block(IVec3::new(3, SEA_LEVEL + 1, 3), block(BlockId::Water));
        // the water that flows away has a lower surface than the sea's
        map.set_block(
            IVec3::new(4, SEA_LEVEL, 4),
            BlockData {
                level: 3,
                ..block(BlockId::Water)
            },
        );
        for (x, z) in [(1, 1), (2, 2), (5, 5), (3, 3), (4, 4)] {
            assert!(!scanned(&map, x, z).unwrap().open, "{x} {z}");
        }
        // the water under the glass is still water, coloured by its depth
        assert!(scanned(&map, 5, 5).unwrap().is_water());
        // nor is a lake whose top lies under the height of the sea
        let mut lake = sea(|_| 40);
        for x in 0..CHUNK_SIZE {
            for z in 0..CHUNK_SIZE {
                lake.remove_block(IVec3::new(x, SEA_LEVEL, z));
            }
        }
        let lake = scanned(&lake, 8, 8).unwrap();
        assert!(lake.is_water() && !lake.open, "{lake:?}");
    }

    #[test]
    fn the_shader_reads_the_sea_map_as_it_is_written() {
        let source = include_str!("chunk.wesl");
        assert_eq!(
            crate::world::wgsl_constant(source, "SEA_SURFACE_OFFSET"),
            SURFACE_OFFSET as f32
        );
        assert_eq!(
            crate::world::wgsl_constant(source, "SEA_OPEN"),
            f32::from(OPEN_SEA)
        );
        assert_eq!(
            crate::world::wgsl_constant(source, "SEA_SHORE_REACH"),
            SHORE_REACH as f32
        );
        // the open sea's bit lies above every distance to the shore
        assert!(SHORE_REACH < i32::from(OPEN_SEA));
    }

    /// The distances to the shore worked out again only where a scan changed which columns are
    /// land or water must end, once every chunk column waiting is worked out, as they are worked
    /// out from nothing over the last scans of every column: the land rising and sinking, the
    /// water seen deeper, chunk columns dropped, several in a frame or one.
    #[test]
    fn the_shores_worked_out_where_scans_change_them_are_those_worked_out_from_nothing() {
        let mut sea = SeaMap::default();
        let mut image = new_sea_map();
        let mut last: HashMap<IVec2, Vec<[u8; 4]>> = HashMap::default();
        let mut random = random_below(0x2545_f491_4f6c_dd1d_u64);
        let side = 6;
        for frame in 0..400 {
            let batch: Vec<(IVec2, Vec<[u8; 4]>)> = (0..random(8))
                .map(|_| {
                    let place = IVec2::new(random(side) as i32 - 2, random(side) as i32 - 2);
                    let texels = match random(6) {
                        0 => vec![[0; 4]; (CHUNK_SIZE * CHUNK_SIZE) as usize],
                        kind => coast_scan(place, 4 * kind as u32, random(9) as i32 * 4 - 16),
                    };
                    last.insert(place, texels.clone());
                    (place, texels)
                })
                .collect();
            let centre = IVec2::new(frame % 5, 0);
            lay_scans(&mut sea, &mut image, batch, centre);
        }
        while !sea.shores.is_empty() {
            lay_scans(&mut sea, &mut image, Vec::new(), IVec2::ZERO);
        }

        let scanned = |x: i32, z: i32| {
            let place = IVec2::new(x, z).div_euclid(IVec2::splat(CHUNK_SIZE));
            let local = IVec2::new(x, z) - place * CHUNK_SIZE;
            last.get(&place).map_or([0; 4], |texels| {
                texels[(local.x * CHUNK_SIZE + local.y) as usize]
            })
        };
        let land = |x: i32, z: i32| column_of(scanned(x, z)).is_some_and(|c| !c.is_water());
        let blocks = -3 * CHUNK_SIZE..(side as i32 - 1) * CHUNK_SIZE;
        for x in blocks.clone() {
            for z in blocks.clone() {
                let mut expected = scanned(x, z);
                if expected[0] > 0 {
                    let reach = -SHORE_REACH..=SHORE_REACH;
                    let squared = reach
                        .clone()
                        .flat_map(|dx| reach.clone().map(move |dz| (dx, dz)))
                        .filter(|(dx, dz)| land(x + dx, z + dz))
                        .map(|(dx, dz)| dx * dx + dz * dz)
                        .min()
                        .unwrap_or(SHORE_REACH * SHORE_REACH + 1);
                    expected[1] |=
                        ((squared as f32).sqrt().round() as i32).clamp(1, SHORE_REACH) as u8;
                }
                let start = texel_start(&image, x, z);
                assert_eq!(
                    image.data.as_ref().unwrap()[start..start + 4],
                    expected,
                    "{x} {z}"
                );
            }
        }
    }

    /// The texels of a scan of the chunk column `column` of a world of coasts and islands: the
    /// ground at `ground(x, z)` raised by `rise`, the sea up to `SEA_LEVEL` over it, its water
    /// seen `seen` blocks deep at most (the chunks under it not loaded yet).
    fn coast_scan(column: IVec2, seen: u32, rise: i32) -> Vec<[u8; 4]> {
        let ground = |x: i32, z: i32| {
            let (x, z) = (x as f32, z as f32);
            rise + (SEA_LEVEL as f32 - 12.0
                + 30.0 * (x / 37.0).sin() * (z / 53.0).cos()
                + 8.0 * ((x + z) / 11.0).sin()) as i32
        };
        (0..CHUNK_SIZE * CHUNK_SIZE)
            .map(|index| {
                let (x, z) = (
                    column.x * CHUNK_SIZE + index / CHUNK_SIZE,
                    column.y * CHUNK_SIZE + index % CHUNK_SIZE,
                );
                let top = ground(x, z);
                let surface = SEA_LEVEL + 1;
                texel(Some(if top < surface {
                    Scanned {
                        surface,
                        depth: ((surface - top) as u32).min(seen),
                        open: true,
                    }
                } else {
                    Scanned {
                        surface: top,
                        depth: 0,
                        open: false,
                    }
                }))
            })
            .collect()
    }

    /// The time `update_sea_map_system` spends on the main thread laying scans and working out
    /// shores, at a render distance of 32 over a coast: scans of columns already known (chunks
    /// coming under or over them), then a flight where each new chunk column is scanned as its
    /// chunks arrive and the columns left behind are dropped.
    ///
    /// ```sh
    /// cargo test -p client --lib --release -- --ignored --nocapture bench_sea_map
    /// ```
    #[test]
    #[ignore = "a benchmark: run it in release"]
    fn bench_sea_map_lay_scans() {
        use std::time::{Duration, Instant};
        const RD: i32 = 32;
        let mut sea = SeaMap::default();
        let mut image = new_sea_map();
        let around = |centre: IVec2| {
            (-RD..=RD).flat_map(move |dx| (-RD..=RD).map(move |dz| centre + IVec2::new(dx, dz)))
        };
        let mut centre = IVec2::ZERO;
        // settled
        let all: Vec<(IVec2, Vec<[u8; 4]>)> =
            around(centre).map(|c| (c, coast_scan(c, 255, 0))).collect();
        for batch in all.chunks(SCANS_IN_FLIGHT) {
            lay_scans(&mut sea, &mut image, batch.to_vec(), centre);
        }
        while !sea.shores.is_empty() {
            lay_scans(&mut sea, &mut image, Vec::new(), centre);
        }

        // known columns scanned again, 64 a frame
        let frames = 200;
        let mut spent = Duration::ZERO;
        let mut written = 0;
        for frame in 0..frames {
            let batch: Vec<_> = all
                .iter()
                .cycle()
                .skip(frame * SCANS_IN_FLIGHT)
                .take(SCANS_IN_FLIGHT)
                .cloned()
                .collect();
            let start = Instant::now();
            written += lay_scans(&mut sea, &mut image, batch, centre).len();
            spent += start.elapsed();
        }
        let rescans = spent.as_secs_f64() * 1e3 / frames as f64;
        println!(
            "rescans of known columns: {rescans:.3} ms/frame, {:.1} columns written/frame",
            written as f64 / frames as f64
        );
        while !sea.shores.is_empty() {
            lay_scans(&mut sea, &mut image, Vec::new(), centre);
        }

        // a flight along x, a chunk column each 32 frames (30 blocks/s at 60 frames/s): the new
        // columns scanned 6 times as their chunks come, deeper each time, those behind dropped
        let mut waiting: std::collections::VecDeque<(IVec2, Vec<[u8; 4]>)> = default();
        let steps = 12;
        let mut spent = Duration::ZERO;
        let mut written = 0;
        let mut frames = 0;
        for _ in 0..steps {
            centre.x += 1;
            for dz in -RD..=RD {
                waiting.push_back((centre + IVec2::new(-RD - 1, dz), vec![[0; 4]; 256]));
            }
            for pass in 0..6 {
                for dz in -RD..=RD {
                    let column = centre + IVec2::new(RD, dz);
                    waiting.push_back((column, coast_scan(column, 4 + 16 * pass, 0)));
                }
            }
            for _ in 0..32 {
                let take = waiting.len().min(SCANS_IN_FLIGHT);
                let batch: Vec<_> = waiting.drain(..take).collect();
                let start = Instant::now();
                written += lay_scans(&mut sea, &mut image, batch, centre).len();
                spent += start.elapsed();
                frames += 1;
            }
        }
        let flight = spent.as_secs_f64() * 1e3 / frames as f64;
        println!(
            "flight: {flight:.3} ms/frame, {:.1} columns written/frame",
            written as f64 / frames as f64
        );
    }
}
