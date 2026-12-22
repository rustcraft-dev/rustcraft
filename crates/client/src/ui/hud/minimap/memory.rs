//! The land the player saw, remembered by the map of each world and server: four blocks by four
//! to a colour, kept in the player's game folder (`maps/`) and drawn under the world loaded
//! (`world_map`). A page, whose storage is small, remembers it until it closes.

use std::path::PathBuf;

use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::render_resource::Extent3d;
use serde::{Deserialize, Serialize};
use shared::world::{BlockId, Seam, SEA_LEVEL};
use shared::{decode_stored_limited, encode_stored, GameFolderPaths, CHUNK_SIZE};
use web_time::Duration;

use super::colors::MinimapColors;
use super::compose::shade;
use super::face::MinimapFace;
use super::surface::{MinimapSurface, Surface};
use crate::network::session::SessionOrigin;
use crate::player::CurrentPlayerMarker;

/// The blocks a cell of the memory is wide, and the cells of a column of chunks along a side.
pub const CELL: i32 = 4;
const SIDE: i32 = CHUNK_SIZE / CELL;
const CELLS: usize = (SIDE * SIDE) as usize;
/// The folder of the memories, in the game folder.
const FOLDER: &str = "maps";
/// The version of their files: one of another version is forgotten.
const FORMAT: u32 = 1;
/// The most columns of chunks kept for a world, some 9 MB: the farthest from the player go first.
const MOST_COLUMNS: usize = 200_000;
const MOST_BYTES: usize = 32 * 1024 * 1024;
/// How often what changed is remembered, and how often it is written to disk, in seconds.
const REMEMBER_EVERY: f32 = 1.0;
const KEEP_EVERY: f32 = 120.0;
/// The columns of chunks remembered in a frame at most: a flight brings hundreds a second, some
/// 20 µs each.
const COLUMNS_PER_FRAME: usize = 32;
/// How often the open map shows what was remembered since, and how far around the player, in
/// cells.
const SHOW_EVERY: Duration = Duration::from_secs(4);
const FAR: i32 = 1024;

/// The colours of the cells of a column of chunks, by `x * SIDE + z`, five bits a channel with
/// the first bit set: 0 for one never seen.
type Column = [u16; CELLS];

fn pack([r, g, b]: [u8; 3]) -> u16 {
    let five = |channel: u8| u16::from(channel >> 3);
    1 << 15 | five(r) << 10 | five(g) << 5 | five(b)
}

fn unpack(cell: u16) -> [u8; 3] {
    let eight = |five: u16| {
        let five = five as u8 & 31;
        five << 3 | five >> 2
    };
    [eight(cell >> 10), eight(cell >> 5), eight(cell)]
}

/// The world or the server the maps remember, by what tells it from the others.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LandKey(pub u64);

impl LandKey {
    /// That of the world of seed `seed` played from `origin`, whose server gave its chunks the
    /// key `cache`: none for a server that keeps none.
    pub fn of(origin: Option<&SessionOrigin>, seed: u32, cache: Option<u64>) -> Option<Self> {
        use std::hash::{Hash, Hasher};
        match origin {
            Some(SessionOrigin::World { name }) => {
                let mut hasher = std::hash::DefaultHasher::new();
                (name, seed).hash(&mut hasher);
                Some(Self(hasher.finish()))
            }
            _ => cache.map(Self),
        }
    }
}

/// The land seen in the world of the session.
#[derive(Resource, Default)]
pub struct LandMemory {
    /// By the land (`MinimapFace::land`) and the column of chunks of the map.
    columns: HashMap<(u32, IVec2), Column>,
    /// Grows as it does.
    revision: u64,
    /// The revision on disk, and where that is.
    kept: u64,
    file: Option<PathBuf>,
    /// The revision of the surface remembered, but for the columns of `pending`.
    seen: u64,
    /// The columns shown on the map still to remember, and the land they are of.
    pending: (u32, Vec<IVec2>),
    since: f32,
    since_kept: f32,
}

#[derive(Serialize, Deserialize)]
struct Stored {
    format: u32,
    columns: Vec<(u32, IVec2, Column)>,
}

impl LandMemory {
    fn read(bytes: &[u8]) -> HashMap<(u32, IVec2), Column> {
        decode_stored_limited::<Stored>(bytes, MOST_BYTES)
            .ok()
            .filter(|stored| stored.format == FORMAT)
            .map(|stored| {
                let columns = stored.columns.into_iter();
                columns
                    .map(|(land, at, cells)| ((land, at), cells))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn stored(&self) -> Stored {
        let columns = self.columns.iter();
        Stored {
            format: FORMAT,
            columns: columns
                .map(|(&(land, at), &cells)| (land, at, cells))
                .collect(),
        }
    }

    /// Has what `surface` shows of the land `land` that changed since the last time remembered
    /// (`remember`).
    fn look_at(&mut self, surface: &MinimapSurface, land: u32) {
        let since = std::mem::replace(&mut self.seen, surface.revision);
        let changes = surface.changes();
        let changed = changes.filter(|(_, at)| *at > since || since == 0);
        self.pending = (land, changed.map(|(shown, _)| shown).collect());
    }

    /// Remembers at most `budget` of the columns that wait for it, as `surface` shows them.
    fn remember(&mut self, surface: &MinimapSurface, colors: &MinimapColors, budget: usize) {
        let (land, waiting) = &mut self.pending;
        let land = *land;
        let left = waiting.len().saturating_sub(budget);
        let mut changed = false;
        for shown in waiting.drain(left..) {
            let Some((column, cells)) = seen_column(surface, colors, shown) else {
                continue;
            };
            let kept = self.columns.entry((land, column)).or_default();
            for (kept, cell) in kept.iter_mut().zip(cells) {
                // what is no longer seen, its chunk dug or gone, stays as it was
                if cell != 0 && *kept != cell {
                    *kept = cell;
                    changed = true;
                }
            }
        }
        if changed {
            self.revision += 1;
        }
    }

    /// Forgets the columns the farthest from `near`, past the most kept.
    fn forget_the_farthest(&mut self, near: IVec2) {
        let over = self.columns.len().saturating_sub(MOST_COLUMNS);
        if over == 0 {
            return;
        }
        let mut far: Vec<(u32, IVec2)> = self.columns.keys().copied().collect();
        let last = far.len() - over;
        far.select_nth_unstable_by_key(last, |(_, at)| (*at - near).as_i64vec2().length_squared());
        for gone in &far[last..] {
            self.columns.remove(gone);
        }
    }
}

/// The colours of the column of chunks `shown` on the map, in the axes of the column of the map
/// it shows, and which that is. None while nothing of it is seen.
fn seen_column(
    surface: &MinimapSurface,
    colors: &MinimapColors,
    shown: IVec2,
) -> Option<(IVec2, Column)> {
    let cells = surface.tile(shown)?;
    let (from, seam) = surface.source(shown)?;
    let back = seam.map(|seam| seam.inverse());
    let water = colors.get(BlockId::Water);
    let mut sums = [(UVec3::ZERO, 0u32); CELLS];
    for (index, here) in cells.iter().enumerate() {
        let Some(here) = *here else {
            continue;
        };
        let local = IVec2::new(index as i32 / CHUNK_SIZE, index as i32 % CHUNK_SIZE);
        let north = (local.y > 0).then(|| cells[index - 1]).flatten();
        let [r, g, b] = shaded(colors, water, here, north);
        let at = onto(back, shown * CHUNK_SIZE + local) - from * CHUNK_SIZE;
        let at = at / CELL;
        let sum = &mut sums[(at.x * SIDE + at.y) as usize];
        sum.0 += UVec3::new(r.into(), g.into(), b.into());
        sum.1 += 1;
    }
    let column = sums.map(|(sum, count)| {
        if count == 0 {
            return 0;
        }
        let mean = sum / count;
        pack([mean.x as u8, mean.y as u8, mean.z as u8])
    });
    column
        .iter()
        .any(|cell| *cell != 0)
        .then_some((from, column))
}

fn shaded(
    colors: &MinimapColors,
    water: [u8; 3],
    here: Surface,
    north: Option<Surface>,
) -> [u8; 3] {
    shade(colors.get(here.block), water, here, north)
}

fn onto(seam: Option<Seam>, at: IVec2) -> IVec2 {
    seam.map_or(at, |seam| seam.cell(IVec3::new(at.x, 0, at.y)).xz())
}

/// Reads what was remembered of the world the player enters.
pub fn recall_the_land(
    key: Option<Res<LandKey>>,
    paths: Option<Res<GameFolderPaths>>,
    mut memory: ResMut<LandMemory>,
) {
    *memory = LandMemory::default();
    // a page has no files
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let (Some(key), Some(paths)) = (key, paths) else {
        return;
    };
    let folder = paths.game_folder_path.join(FOLDER);
    let file = folder.join(format!("{:016x}.bin", key.0));
    if let Ok(bytes) = std::fs::read(&file) {
        memory.columns = LandMemory::read(&bytes);
    }
    memory.file = Some(file);
}

/// Remembers what changed of the land around the player, a few columns a frame, and writes it now
/// and then.
pub fn remember_the_land(
    time: Res<Time>,
    surface: Option<Res<MinimapSurface>>,
    colors: Option<Res<MinimapColors>>,
    face: Res<MinimapFace>,
    player: Query<&Transform, With<CurrentPlayerMarker>>,
    mut memory: ResMut<LandMemory>,
) {
    memory.since += time.delta_secs();
    memory.since_kept += time.delta_secs();
    let due = memory.since >= REMEMBER_EVERY;
    if !due && memory.pending.1.is_empty() {
        return;
    }
    let (Some(surface), Some(colors), Ok(player)) = (surface, colors, player.single()) else {
        return;
    };
    if !memory.pending.1.is_empty() {
        memory.remember(&surface, &colors, COLUMNS_PER_FRAME);
        return;
    }
    memory.since = 0.0;
    if let Some(land) = face.land().filter(|_| memory.seen != surface.revision) {
        memory.look_at(&surface, land);
    }
    if memory.since_kept > KEEP_EVERY && memory.kept != memory.revision {
        let near = player.translation.xz().as_ivec2() / CHUNK_SIZE;
        memory.forget_the_farthest(near);
        write_the_land(&mut memory);
    }
}

/// Writes what was remembered as the player leaves the world, or quits from it.
pub fn keep_the_land(quits: MessageReader<AppExit>, mut memory: ResMut<LandMemory>) {
    if memory.kept == memory.revision {
        return;
    }
    let writing = write_the_land(&mut memory);
    if let Some(writing) = writing.filter(|_| !quits.is_empty()) {
        // the game would end before it
        let _ = writing.join();
    }
}

/// Writes the memory to its file, on another thread: a world walked for hours is megabytes.
fn write_the_land(memory: &mut LandMemory) -> Option<std::thread::JoinHandle<()>> {
    memory.kept = memory.revision;
    memory.since_kept = 0.0;
    // none in a page
    let file = memory.file.clone()?;
    let stored = memory.stored();
    let write = move || {
        let folder = file.parent().unwrap_or(&file);
        let written = crate::storage::create_dir_all(folder)
            .and_then(|()| crate::storage::write_atomically(&file, &encode_stored(&stored), false));
        if let Err(error) = written {
            warn!("The land of the map was not kept: {error}");
        }
    };
    let thread = std::thread::Builder::new().name("map memory".into());
    thread
        .spawn(write)
        .inspect_err(|error| warn!("The land of the map was not kept: {error}"))
        .ok()
}

/// The land remembered around the player as the world map shows it, a pixel a cell.
#[derive(Default)]
pub struct FarLand {
    /// The cell (x, z) of its first pixel, and its size.
    corner: IVec2,
    size: UVec2,
    /// RGBA, nothing where nothing was seen.
    pixels: Vec<u8>,
    /// What it was drawn of, and when.
    land: Option<u32>,
    revision: u64,
    at: Duration,
}

impl FarLand {
    pub fn is_stale(&self, memory: &LandMemory, land: Option<u32>, now: Duration) -> bool {
        self.land != land
            || self.revision != memory.revision && now.saturating_sub(self.at) > SHOW_EVERY
    }

    /// The land `land` of `memory` around `player`, unfolded as `surface` is.
    pub fn of(
        memory: &LandMemory,
        surface: &MinimapSurface,
        land: Option<u32>,
        player: Vec3,
        now: Duration,
    ) -> Self {
        let mut far = Self {
            land,
            revision: memory.revision,
            at: now,
            ..default()
        };
        let Some(land) = land else {
            return far;
        };
        let middle = player.xz().as_ivec2().div_euclid(IVec2::splat(CELL));
        let near = |cell: IVec2| (cell - middle).abs().max_element() < FAR;
        let mut cells: Vec<(IVec2, u16)> = Vec::new();
        for (&(_, column), kept) in memory.columns.iter().filter(|((at, _), _)| *at == land) {
            let corner = column * CHUNK_SIZE;
            let centre = (corner + CHUNK_SIZE / 2).as_vec2();
            let height = player.y.max(SEA_LEVEL as f32);
            let way = surface.way_shown(Vec3::new(centre.x, height, centre.y));
            for (index, &cell) in kept.iter().enumerate().filter(|(_, cell)| **cell != 0) {
                let local = IVec2::new(index as i32 / SIDE, index as i32 % SIDE) * CELL;
                let at = onto(way, corner + local + CELL / 2);
                let at = at.div_euclid(IVec2::splat(CELL));
                if near(at) {
                    cells.push((at, cell));
                }
            }
        }
        let Some(&(first, _)) = cells.first() else {
            return far;
        };
        let (low, high) = cells.iter().fold((first, first), |(low, high), (at, _)| {
            (low.min(*at), high.max(*at))
        });
        far.corner = low;
        far.size = (high - low + IVec2::ONE).as_uvec2();
        far.pixels = vec![0; (far.size.x * far.size.y * 4) as usize];
        for (at, cell) in cells {
            let at = (at - low).as_uvec2();
            let index = (at.y * far.size.x + at.x) as usize * 4;
            let [r, g, b] = unpack(cell);
            far.pixels[index..index + 4].copy_from_slice(&[r, g, b, 255]);
        }
        far
    }

    pub fn is_empty(&self) -> bool {
        self.size == UVec2::ZERO
    }

    /// The blocks it shows.
    pub fn rect(&self) -> Rect {
        let corner = (self.corner * CELL).as_vec2();
        Rect::from_corners(corner, corner + (self.size * CELL as u32).as_vec2())
    }

    pub fn paint(&self, image: &mut Image) {
        if self.is_empty() {
            return;
        }
        image.resize(Extent3d {
            width: self.size.x,
            height: self.size.y,
            depth_or_array_layers: 1,
        });
        if let Some(data) = image.data.as_mut() {
            data.copy_from_slice(&self.pixels);
        }
    }

    /// Whether the cell `cell` was seen.
    fn knows(&self, cell: IVec2) -> bool {
        let at = cell - self.corner;
        at.cmpge(IVec2::ZERO).all()
            && at.cmplt(self.size.as_ivec2()).all()
            && self.pixels[(at.y as u32 * self.size.x + at.x as u32) as usize * 4 + 3] != 0
    }

    /// Clears from `pixels`, the image of the loaded world from the column `corner`, what it
    /// shows of the columns of chunks `surface` does not hold and that were seen.
    pub fn let_through(
        &self,
        surface: &MinimapSurface,
        corner: IVec2,
        size: UVec2,
        pixels: &mut [u8],
    ) {
        if self.is_empty() {
            return;
        }
        let columns = size.as_ivec2() / CHUNK_SIZE;
        let loaded: HashSet<IVec2> = surface.changes().map(|(column, _)| column).collect();
        for index in 0..columns.x * columns.y {
            let column = IVec2::new(index % columns.x, index / columns.x);
            let first = corner + column * CHUNK_SIZE;
            if loaded.contains(&first.div_euclid(IVec2::splat(CHUNK_SIZE))) {
                continue;
            }
            for cell in 0..SIDE * SIDE {
                let cell = IVec2::new(cell % SIDE, cell / SIDE);
                if !self.knows((first + cell * CELL).div_euclid(IVec2::splat(CELL))) {
                    continue;
                }
                for block in 0..CELL * CELL {
                    let at =
                        column * CHUNK_SIZE + cell * CELL + IVec2::new(block % CELL, block / CELL);
                    let index = (at.y as u32 * size.x + at.x as u32) as usize * 4;
                    pixels[index + 3] = 0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use shared::world::{BlockData, BlockDirection, Chunk, ChunkMap, Sheets};

    use super::*;

    const STONE: [u8; 3] = [0x88, 0x90, 0x98];
    const SAND: [u8; 3] = [0xD8, 0xC8, 0x90];

    fn colors() -> MinimapColors {
        MinimapColors::of([(BlockId::Stone, STONE), (BlockId::Sand, SAND)])
    }

    /// A column of chunks of stone, its corner cell of sand.
    fn lay(map: &mut ChunkMap, column: IVec2) {
        map.insert_chunk(IVec3::new(column.x, 4, column.y), Chunk::new());
        for index in 0..CHUNK_SIZE * CHUNK_SIZE {
            let local = IVec2::new(index / CHUNK_SIZE, index % CHUNK_SIZE);
            let block = if local.max_element() < CELL {
                BlockId::Sand
            } else {
                BlockId::Stone
            };
            let at = column * CHUNK_SIZE + local;
            map.set_block(
                IVec3::new(at.x, 70, at.y),
                BlockData::new(block, BlockDirection::Front),
            );
        }
    }

    fn surface_of(map: &ChunkMap, from: Vec3) -> MinimapSurface {
        let mut surface = MinimapSurface::of(map);
        surface.stand_at(from);
        surface.scan_dirty(map, IVec2::ZERO, i32::MAX, usize::MAX);
        surface
    }

    fn color_at(far: &FarLand, block: IVec2) -> Option<[u8; 3]> {
        let cell = block.div_euclid(IVec2::splat(CELL));
        far.knows(cell).then(|| {
            let at = (cell - far.corner).as_uvec2();
            let index = (at.y * far.size.x + at.x) as usize * 4;
            [0, 1, 2].map(|channel| far.pixels[index + channel])
        })
    }

    fn close(a: [u8; 3], b: [u8; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 8)
    }

    /// The bugs caught: the land forgotten as its chunks go or as the game is left, or the one of
    /// a planet shown on another.
    #[test]
    fn the_land_seen_stays_on_the_map_once_gone_and_after_a_return() {
        let mut map = ChunkMap::default();
        let there = IVec2::new(-3, 5);
        lay(&mut map, there);
        let mut memory = LandMemory::default();
        let surface = surface_of(&map, Vec3::ZERO);
        memory.look_at(&surface, 0);
        memory.remember(&surface, &colors(), usize::MAX);
        let mut back = LandMemory {
            columns: LandMemory::read(&encode_stored(memory.stored())),
            ..default()
        };

        // its chunks are gone, others are there
        let mut map = ChunkMap::default();
        lay(&mut map, IVec2::ZERO);
        let surface = surface_of(&map, Vec3::ZERO);
        back.seen = 0;
        back.look_at(&surface, 0);
        back.remember(&surface, &colors(), usize::MAX);
        let shown = |land| FarLand::of(&back, &surface, Some(land), Vec3::ZERO, Duration::ZERO);
        let far = shown(0);
        let corner = there * CHUNK_SIZE;
        assert!(close(color_at(&far, corner).expect("the sand"), SAND));
        assert!(close(color_at(&far, corner + 9).expect("the stone"), STONE));
        assert!(color_at(&far, IVec2::splat(5)).is_some());
        assert_eq!(color_at(&far, IVec2::new(40, 40)), None);
        assert!(shown(1).is_empty(), "nothing was seen of that planet");

        // the image of the loaded world lets it show where it holds nothing
        let size = UVec2::splat(CHUNK_SIZE as u32);
        let mut pixels = vec![255; (size.x * size.y * 4) as usize];
        far.let_through(&surface, corner, size, &mut pixels);
        assert!(pixels.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 0));
        let mut pixels = vec![255; (size.x * size.y * 4) as usize];
        far.let_through(&surface, IVec2::ZERO, size, &mut pixels);
        assert!(pixels.iter().all(|byte| *byte == 255), "what is loaded");
    }

    /// The bug caught: columns left out as the land is remembered a few at a time.
    #[test]
    fn the_land_remembered_a_few_columns_at_a_time_is_all_there() {
        let mut map = ChunkMap::default();
        let columns: Vec<IVec2> = (-2..=2)
            .flat_map(|x| (-2..=2).map(move |z| IVec2::new(x, z)))
            .collect();
        for &column in &columns {
            lay(&mut map, column);
        }
        let surface = surface_of(&map, Vec3::ZERO);
        let mut memory = LandMemory::default();
        memory.look_at(&surface, 0);
        while !memory.pending.1.is_empty() {
            let before = memory.columns.len();
            memory.remember(&surface, &colors(), 3);
            assert!(memory.columns.len() <= before + 3, "a few at a time");
        }
        let kept = |column: &IVec2| memory.columns.contains_key(&(0, *column));
        assert!(columns.iter().all(kept));
    }

    /// The bug caught: the land past the edge of a sheet of a round world shown elsewhere, or
    /// turned, from the other side.
    #[test]
    fn the_land_past_an_edge_is_remembered_where_it_is_seen() {
        let sheets = Sheets {
            side: 128,
            pitch: 192,
            middle: IVec2::ZERO,
            sea: 63,
            bottom: -64,
            top: 1000,
            corner: 4.0,
        };
        let mut map = ChunkMap::default();
        map.set_earth(Some(sheets));
        // columns by each edge of each sheet
        let half = sheets.half() / CHUNK_SIZE;
        for face in 0..6 {
            let middle = sheets.centre(face).div_euclid(IVec2::splat(CHUNK_SIZE));
            for (x, z) in [(half - 1, 1), (-half, 1), (1, half - 1), (1, -half)] {
                lay(&mut map, middle + IVec2::new(x, z));
            }
        }
        let mut memory = LandMemory::default();
        for face in 0..6 {
            let centre = sheets.centre(face).as_vec2();
            let from = Vec3::new(centre.x, 70.0, centre.y);
            let surface = surface_of(&map, from);
            if face == 0 {
                memory.look_at(&surface, 0);
                memory.remember(&surface, &colors(), usize::MAX);
            }
            let far = FarLand::of(&memory, &surface, Some(0), from, Duration::ZERO);
            for (shown, cells) in surface.tiles() {
                for (index, cell) in cells.iter().enumerate() {
                    let Some(cell) = cell else { continue };
                    let local = IVec2::new(index as i32 / CHUNK_SIZE, index as i32 % CHUNK_SIZE);
                    let at = shown * CHUNK_SIZE + local;
                    let color = color_at(&far, at).expect("seen");
                    let wanted = if cell.block == BlockId::Sand {
                        SAND
                    } else {
                        STONE
                    };
                    assert!(close(color, wanted), "sheet {face}, {at}");
                }
            }
        }
    }
}
