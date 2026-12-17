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
//! `chunk.wgsl` reads it (`sea_column`) to colour the water by its depth, to light what lies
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

use super::climate::{
    column_rows, laid, write_column, ClimateWrites, WorldBiomes, CLIMATE_MAP_SIZE,
};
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
#[allow(
    dead_code,
    reason = "for the foam and the sound of the sea (lots L3, L4)"
)]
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
/// is neither water nor seen through. `None` where nothing is loaded but air.
fn scan_column(chunks: &[(i32, Chunk)], local: IVec2) -> Option<Scanned> {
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
                Meets::Floor => return Some(floor(surface, bottom + CHUNK_SIZE, open)),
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
                Meets::Floor => return Some(floor(surface, y + 1, open)),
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
    let surface = surface?;
    Some(Scanned {
        surface,
        depth: (surface - lowest.unwrap_or(surface)) as u32,
        open: open == Some(true),
    })
}

/// The texels of the chunk column whose loaded chunks are `chunks`, from the top, by `x * 16 +
/// z`, their distances to the shore not known yet.
fn scan_chunk_column(chunks: &[(i32, Chunk)]) -> Vec<[u8; 4]> {
    (0..CHUNK_SIZE * CHUNK_SIZE)
        .map(|index| {
            let local = IVec2::new(index / CHUNK_SIZE, index % CHUNK_SIZE);
            texel(scan_column(chunks, local))
        })
        .collect()
}

/// Works out again the distances to the shore of the columns of the chunk column `place` of
/// `map`, from the columns of `map` within `SHORE_REACH` of them: the straight distance to the
/// nearest known column of land, at least 1 in the water. Returns its texels, by `x * 16 + z`.
fn shore_distances(map: &mut Image, place: IVec2) -> Vec<[u8; 4]> {
    let reach = SHORE_REACH as usize;
    let window = CHUNK_SIZE as usize + 2 * reach;
    let corner = place * CHUNK_SIZE - SHORE_REACH;
    let Some(data) = map.data.as_ref() else {
        return Vec::new();
    };
    let size = map.texture_descriptor.size.width as i32;
    let at = |x: i32, z: i32| ((z.rem_euclid(size) * size + x.rem_euclid(size)) * 4) as usize;
    let land: Vec<bool> = (0..window * window)
        .map(|index| {
            let (i, j) = ((index / window) as i32, (index % window) as i32);
            let start = at(corner.x + i, corner.y + j);
            column_of(data[start..start + 4].try_into().unwrap())
                .is_some_and(|column| !column.is_water())
        })
        .collect();
    // For each row of the window along z, and each column of the chunk along x, the square of
    // the distance to the nearest land along x
    let far = (SHORE_REACH * SHORE_REACH + 1) as u32;
    let side = CHUNK_SIZE as usize;
    let mut along_x = vec![far; window * side];
    for j in 0..window {
        for x in 0..side {
            let i = x + reach;
            along_x[j * side + x] = (0..=reach)
                .find(|&d| land[(i - d) * window + j] || land[(i + d) * window + j])
                .map_or(far, |d| (d * d) as u32);
        }
    }
    let mut texels = Vec::with_capacity(side * side);
    let data = map.data.as_mut().unwrap();
    for x in 0..side {
        for z in 0..side {
            let j = z + reach;
            let squared = (0..=2 * reach)
                .map(|k| {
                    along_x[(j + k - reach) * side + x] + ((k as i32 - SHORE_REACH).pow(2) as u32)
                })
                .min()
                .unwrap_or(far);
            let start = at(corner.x + (x + reach) as i32, corner.y + j as i32);
            let texel = &mut data[start..start + 4];
            let is_water = texel[0] > 0;
            let shore = if is_water {
                ((squared as f32).sqrt().round() as i32).clamp(1, SHORE_REACH) as u8
            } else {
                0
            };
            texel[1] = shore | (texel[1] & OPEN_SEA);
            texels.push(<[u8; 4]>::try_from(&*texel).unwrap());
        }
    }
    texels
}

/// The chunk columns being scanned, and those whose shore is to be worked out again.
#[derive(Resource, Default)]
pub struct SeaMap {
    /// The chunk columns to scan, of the world's chunks (not of the maps).
    dirty: HashSet<IVec2>,
    /// The scans being done, with the way their column goes on the maps.
    tasks: HashMap<IVec2, (Seam, Work<Vec<[u8; 4]>>)>,
    /// The chunk columns of the maps whose distances to the shore are to be worked out again.
    shores: HashSet<IVec2>,
    /// The way to the maps from each sheet of the round world around, if any.
    ways: [Seam; 6],
    /// The chunk columns of the maps holding a column of the open sea (`SeaColumn::open`).
    open: HashSet<IVec2>,
}

impl SeaMap {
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
    for load in chunk_loads.read() {
        let (ChunkLoadEvent::Loaded(chunk) | ChunkLoadEvent::Unloaded { chunk, .. }) = *load;
        sea.dirty.insert(chunk.xz());
    }
    for change in block_changes.read() {
        sea.dirty
            .insert(change.position.xz().div_euclid(IVec2::splat(CHUNK_SIZE)));
    }
    let way_of = |column: IVec2| {
        let middle = (column.as_vec2() + 0.5) * CHUNK_SIZE as f32;
        chart.as_ref().map_or(Seam::IDENTITY, |chart| {
            chart.on_the_maps(middle.x, middle.y)
        })
    };

    // The scans done go on the map
    let mut done = Vec::new();
    sea.tasks.retain(
        |column, (way, task)| match block_on(future::poll_once(task)) {
            Some(texels) => {
                done.push(laid(*column, way, texels));
                false
            }
            None => true,
        },
    );
    if let Some(image) = images.get_mut_untracked(&materials.sea_map) {
        if image.width() == CLIMATE_MAP_SIZE {
            let size = image.width() as i32;
            for (place, texels) in &done {
                write_column(image, *place, texels);
                if texels.iter().any(|texel| texel[1] & OPEN_SEA != 0) {
                    sea.open.insert(*place);
                } else {
                    sea.open.remove(place);
                }
            }
            // their shores at once, those around them after
            for (place, _) in &done {
                let texels = shore_distances(image, *place);
                writes.sea_map = materials.sea_map.id();
                writes.sea_columns.push(column_rows(*place, &texels, size));
                for dx in -1..=1 {
                    for dz in -1..=1 {
                        if (dx, dz) != (0, 0) {
                            sea.shores.insert(*place + IVec2::new(dx, dz));
                        }
                    }
                }
            }
            // the nearest to the camera first
            let centre = cameras.iter().next().map_or(IVec2::ZERO, |camera| {
                let at = camera.translation().floor().as_ivec3();
                at.xz().div_euclid(IVec2::splat(CHUNK_SIZE))
            });
            let mut shores: Vec<IVec2> = sea.shores.iter().copied().collect();
            shores.sort_by_key(|place| (*place - centre).length_squared());
            for place in shores.into_iter().take(SHORES_PER_FRAME) {
                sea.shores.remove(&place);
                let texels = shore_distances(image, place);
                writes.sea_map = materials.sea_map.id();
                writes.sea_columns.push(column_rows(place, &texels, size));
            }
        }
    }

    // New scans, the nearest first
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let eye = camera.translation().floor().as_ivec3();
    let centre = eye.xz().div_euclid(IVec2::splat(CHUNK_SIZE));
    let eye_chunk = eye.y.div_euclid(CHUNK_SIZE);
    let free = SCANS_IN_FLIGHT.saturating_sub(sea.tasks.len());
    if free == 0 || sea.dirty.is_empty() {
        return;
    }
    let mut nearest: Vec<IVec2> = sea.dirty.iter().copied().collect();
    nearest.sort_by_key(|column| (*column - centre).length_squared());
    for column in nearest.into_iter().take(free) {
        sea.dirty.remove(&column);
        let chunks = column_chunks(
            &world_map.blocks,
            column,
            eye_chunk + VERTICAL_REACH,
            eye_chunk - VERTICAL_REACH,
        );
        // (a scan of it under way is dropped, which cancels it)
        let task = frame_work::spawn(async move { scan_chunk_column(&chunks) });
        sea.tasks.insert(column, (way_of(column), task));
    }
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

#[cfg(test)]
mod tests {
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
        let texels = scan_chunk_column(&chunks);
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

    /// `sea_light` in `chunk.wgsl` lights a face under the water as the sky would through the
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
        let source = include_str!("chunk.wgsl");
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
}
