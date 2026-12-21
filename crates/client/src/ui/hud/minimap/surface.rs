//! The loaded world seen from above, as the minimap draws it: the top visible block of each
//! column, kept per column of chunks and scanned again when its chunks or its blocks change.
//!
//! On a round world (`shared::world::globe`) it is the land of the sheet of the player unfolded
//! over its edges: the columns of the sheets beside it are kept where they go on from it, turned
//! as they are seen from there (`stand_at`).

use std::collections::BTreeSet;

use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
pub use shared::world::cartography::{scan_cell, Surface, MAX_WATER_DEPTH};
use shared::world::{BlockId, Chunk, ChunkMap, Globes, Seam};
use shared::CHUNK_SIZE;

/// The columns of chunks scanned in a frame at most, so that entering a world, which brings
/// hundreds of chunks at once, never makes a frame stutter.
pub const COLUMNS_PER_FRAME: usize = 8;

pub(super) const TILE_CELLS: usize = (CHUNK_SIZE * CHUNK_SIZE) as usize;

/// The surface of a column of chunks.
struct ColumnTile {
    /// The column of chunks of the map it shows, and the way from there to where it is shown:
    /// none where it is.
    from: IVec2,
    seam: Option<Seam>,
    /// The heights of the chunks of the column that are loaded.
    chunks: BTreeSet<i32>,
    /// Indexed by `x * CHUNK_SIZE + z`, in local coordinates. `None` for a column with no
    /// visible block, or not scanned yet. Boxed: the map of tiles moves each of them as it
    /// grows, and kilobytes held inline made every growth at a large render distance move tens
    /// of megabytes in one frame.
    cells: Box<[Option<Surface>; TILE_CELLS]>,
    /// The `revision` its cells last changed at, or past the revision it came at: what the world
    /// map draws again (`compose_changes`).
    changed: u64,
    /// What its last scan read, while it is not dirty: the heights of the chunks it read
    /// (`column_chunks`), and the lowest floor its columns stopped at, `None` if one of them
    /// found none (`floor_read`). A chunk coming or going that it did not read leaves its cells
    /// as they are (`reads_the_same`): in a flight, most chunks lie in the sky or under the
    /// ground, and each one scanned its whole column again.
    read: Vec<i32>,
    floor: Option<i32>,
}

impl ColumnTile {
    /// Whether a scan of its column would find its cells as they are after its chunk at the
    /// height `chunk_y` came or went, `readable()` if a scan would read it now (`column_chunks`
    /// reads a chunk held that is not of air), asked last, as it looks the chunk up in the map.
    fn reads_the_same(&self, chunk_y: i32, readable: impl FnOnce() -> bool) -> bool {
        let under_the_floor = self
            .floor
            .is_some_and(|floor| (chunk_y + 1) * CHUNK_SIZE <= floor);
        under_the_floor || (!self.read.contains(&chunk_y) && !readable())
    }
}

/// The lowest block the scan of a column read, from what it found (`scan_cell`): its floor, or
/// `None` where it read every chunk, finding water without a floor (as deep as the map tells,
/// or at the depth it gives up at) or nothing.
fn floor_read(surface: Option<Surface>) -> Option<i32> {
    surface
        .filter(|surface| surface.block != BlockId::Water)
        .map(|surface| surface.y - i32::from(surface.water_depth))
}

/// The lowest of the floors read in the columns `cells` (`floor_read`), `None` if one of them
/// has none.
fn lowest_floor(cells: &[Option<Surface>]) -> Option<i32> {
    cells.iter().try_fold(i32::MAX, |lowest, cell| {
        Some(lowest.min(floor_read(*cell)?))
    })
}

/// The surface of every column of chunks the client holds.
#[derive(Resource, Default)]
pub struct MinimapSurface {
    tiles: HashMap<IVec2, ColumnTile>,
    /// The columns of chunks to scan again, as their chunks changed.
    dirty: HashSet<IVec2>,
    /// The round worlds of the map, and where the player stands: the land is unfolded from the
    /// sheet it is on.
    globes: Globes,
    from: Vec3,
    /// Changes whenever what the map shows changes, so that it is drawn again.
    pub revision: u64,
    /// Changes whenever what the map shows changes near the player, within the reach given to
    /// `scan_dirty`: the minimap shows no more, and the far columns of a large render distance,
    /// scanned a few a frame, would draw it again on every frame.
    pub near_revision: u64,
}

/// The column of chunks of a position, and the index of its cell in the tile.
fn split(x: i32, z: i32) -> (IVec2, usize) {
    let column = IVec2::new(x.div_euclid(CHUNK_SIZE), z.div_euclid(CHUNK_SIZE));
    let cell = x.rem_euclid(CHUNK_SIZE) * CHUNK_SIZE + z.rem_euclid(CHUNK_SIZE);
    (column, cell as usize)
}

fn split_at(at: IVec2) -> (IVec2, usize) {
    split(at.x, at.y)
}

/// The column `at`, taken the way `seam`.
fn onto(seam: Option<Seam>, at: IVec2) -> IVec2 {
    seam.map_or(at, |seam| seam.cell(IVec3::new(at.x, 0, at.y)).xz())
}

/// The loaded chunks of the column of chunks `column` at the heights `chunks`, from the top, with
/// their heights, but those of air: they are found once for the cells of the column.
fn column_chunks<'a>(
    map: &'a ChunkMap,
    column: IVec2,
    chunks: &BTreeSet<i32>,
) -> Vec<(i32, &'a Chunk)> {
    chunks
        .iter()
        .rev()
        .filter_map(|&y| Some((y, map.chunk(IVec3::new(column.x, y, column.y))?)))
        // Most chunks above the ground: nothing to see, and water above them is as deep as the
        // map tells below
        .filter(|(_, chunk)| chunk.uniform() != Some(None))
        .collect()
}

impl MinimapSurface {
    /// A surface for the chunks of `map`, all to scan.
    pub fn of(map: &ChunkMap) -> Self {
        let mut surface = Self {
            globes: map.globes().clone(),
            ..default()
        };
        for chunk in map.chunk_positions() {
            surface.chunk_loaded(map, chunk);
        }
        surface
    }

    /// The player stands at `at`: the land is unfolded from its sheet, if it changed.
    pub fn stand_at(&mut self, at: Vec3) {
        let before = std::mem::replace(&mut self.from, at);
        let sheet = |at: Vec3| {
            let sheets = self.globes.at(at)?;
            Some((sheets.middle, sheets.sea, sheets.face_of(at.x, at.z)))
        };
        if sheet(before) == sheet(at) {
            return;
        }
        let dirty = std::mem::take(&mut self.dirty);
        self.revision += 1;
        self.near_revision += 1;
        for (shown, tile) in std::mem::take(&mut self.tiles) {
            let y = tile.chunks.first().copied().unwrap_or_default();
            let (column, seam) = self.place(tile.from.extend(y).xzy());
            let mut cells = Box::new([None; TILE_CELLS]);
            for (cell, surface) in tile.cells.iter().enumerate() {
                let local = IVec2::new(cell as i32 / CHUNK_SIZE, cell as i32 % CHUNK_SIZE);
                let here = onto(
                    tile.seam.map(|seam| seam.inverse()),
                    shown * CHUNK_SIZE + local,
                );
                let (_, there) = split_at(onto(seam, here));
                cells[there] = *surface;
            }
            if dirty.contains(&shown) {
                self.dirty.insert(column);
            }
            let moved = ColumnTile {
                from: tile.from,
                seam,
                chunks: tile.chunks,
                cells,
                changed: self.revision,
                read: tile.read,
                floor: tile.floor,
            };
            self.tiles.insert(column, moved);
        }
    }

    /// Where the column of chunks of `chunk` is shown, and the way there.
    fn place(&self, chunk: IVec3) -> (IVec2, Option<Seam>) {
        let middle = (chunk * CHUNK_SIZE + CHUNK_SIZE / 2).as_vec3();
        let seam = self.globes.unfolding(self.from, middle);
        (seam.map_or(chunk, |seam| seam.chunk(chunk)).xz(), seam)
    }

    /// Where the point `at` of the map is shown.
    pub fn shown(&self, at: Vec3) -> Vec3 {
        self.globes.nearest(self.from, at)
    }

    /// The place in the world of the cell `at` shown.
    pub fn place_shown(&self, at: IVec3) -> IVec3 {
        self.globes.cell(at)
    }

    /// What the map shows at `x`, `z`: `None` where nothing is loaded or seen.
    pub fn get(&self, x: i32, z: i32) -> Option<Surface> {
        let (column, cell) = split(x, z);
        self.tiles.get(&column)?.cells[cell]
    }

    /// The cells of the column of chunks `column`, indexed by `x * CHUNK_SIZE + z`.
    pub fn tile(&self, column: IVec2) -> Option<&[Option<Surface>; TILE_CELLS]> {
        self.tiles.get(&column).map(|tile| &*tile.cells)
    }

    /// Every column of chunks held, with its cells.
    pub fn tiles(&self) -> impl Iterator<Item = (IVec2, &[Option<Surface>; TILE_CELLS])> {
        self.tiles
            .iter()
            .map(|(column, tile)| (*column, &*tile.cells))
    }

    /// Whether the column of chunks `column` is held.
    pub fn holds(&self, column: IVec2) -> bool {
        self.tiles.contains_key(&column)
    }

    /// The column of chunks of the map the column `shown` shows, and the way from there to where
    /// it is shown.
    pub fn source(&self, shown: IVec2) -> Option<(IVec2, Option<Seam>)> {
        let tile = self.tiles.get(&shown)?;
        Some((tile.from, tile.seam))
    }

    /// The way from the point `at` of the map to where it is shown: none where it is.
    pub fn way_shown(&self, at: Vec3) -> Option<Seam> {
        self.globes.unfolding(self.from, at)
    }

    /// Every column of chunks held, with the `revision` its cells last changed at: those of a
    /// column that came in since a revision count as changed since then.
    pub fn changes(&self) -> impl Iterator<Item = (IVec2, u64)> + '_ {
        self.tiles
            .iter()
            .map(|(column, tile)| (*column, tile.changed))
    }

    /// The first and the last columns of chunks held, along x and z, or `None` when none is.
    pub fn bounds(&self) -> Option<(IVec2, IVec2)> {
        let mut columns = self.tiles.keys();
        let first = *columns.next()?;
        Some(columns.fold((first, first), |(min, max), column| {
            (min.min(*column), max.max(*column))
        }))
    }

    /// A chunk came into `map`: its column is scanned again, unless its last scan read nothing
    /// it changed (`ColumnTile::reads_the_same`).
    pub fn chunk_loaded(&mut self, map: &ChunkMap, chunk: IVec3) {
        let (column, seam) = self.place(chunk);
        let mut new = false;
        let tile = self.tiles.entry(column).or_insert_with(|| {
            new = true;
            ColumnTile {
                from: chunk.xz(),
                seam,
                chunks: BTreeSet::new(),
                cells: Box::new([None; TILE_CELLS]),
                changed: self.revision + 1,
                read: Vec::new(),
                floor: None,
            }
        });
        tile.chunks.insert(chunk.y);
        let readable = || {
            map.chunk(chunk)
                .is_some_and(|chunk| chunk.uniform() != Some(None))
        };
        if new || !tile.reads_the_same(chunk.y, readable) {
            self.dirty.insert(column);
        }
    }

    /// A chunk went: its column is scanned again, unless its last scan did not read it, or
    /// forgotten with its last chunk. A column forgotten within `reach` columns of the column
    /// `near` moves `near_revision` too.
    pub fn chunk_unloaded(&mut self, chunk: IVec3, near: IVec2, reach: i32) {
        let (column, _) = self.place(chunk);
        let Some(tile) = self.tiles.get_mut(&column) else {
            return;
        };
        tile.chunks.remove(&chunk.y);
        if tile.chunks.is_empty() {
            self.tiles.remove(&column);
            self.dirty.remove(&column);
            self.revision += 1;
            if (column - near).abs().max_element() <= reach {
                self.near_revision += 1;
            }
        } else if !tile.reads_the_same(chunk.y, || false) {
            self.dirty.insert(column);
        }
    }

    /// The block at `position` changed in `map`: its cell is scanned again, unless its whole
    /// column is about to be. A cell changed within `reach` columns of the column `near` moves
    /// `near_revision` too.
    pub fn block_changed(
        &mut self,
        map: &ChunkMap,
        position: IVec3,
        near: IVec2,
        reach: i32,
    ) -> bool {
        let chunk = position.div_euclid(IVec3::splat(CHUNK_SIZE));
        let (column, seam) = self.place(chunk);
        let (_, cell) = split_at(onto(seam, position.xz()));
        if self.dirty.contains(&column) {
            return false;
        }
        let Some(tile) = self.tiles.get_mut(&column) else {
            return false;
        };
        let chunks = column_chunks(map, tile.from, &tile.chunks);
        let surface = scan_cell(&chunks, position.x, position.z);
        // the cell may read deeper, and through chunks the last scan of the column did not
        tile.read = chunks.iter().map(|(y, _)| *y).collect();
        tile.floor = tile.floor.zip(floor_read(surface)).map(|(a, b)| a.min(b));
        if tile.cells[cell] != surface {
            tile.cells[cell] = surface;
            self.revision += 1;
            tile.changed = self.revision;
            if (column - near).abs().max_element() <= reach {
                self.near_revision += 1;
            }
        }
        true
    }

    /// Scans again at most `budget` dirty columns, the nearest to the column `near` first. Those
    /// within `reach` columns of it move `near_revision` too.
    pub fn scan_dirty(&mut self, map: &ChunkMap, near: IVec2, reach: i32, budget: usize) {
        let dirty = self.select_dirty(near, budget);
        self.scan_columns(map, near, reach, dirty);
    }

    pub(super) fn dirty_count(&self) -> usize {
        self.dirty.len()
    }

    pub(super) fn select_dirty(&self, near: IVec2, budget: usize) -> Vec<IVec2> {
        let mut dirty: Vec<IVec2> = self.dirty.iter().copied().collect();
        let distance = |column: &IVec2| (*column - near).abs().max_element();
        // The nearest `budget`, without sorting the thousands of a large render distance
        if budget < dirty.len() {
            dirty.select_nth_unstable_by_key(budget, distance);
            dirty.truncate(budget);
        }
        dirty.sort_by_key(distance);
        dirty
    }

    pub(super) fn scan_columns(
        &mut self,
        map: &ChunkMap,
        near: IVec2,
        reach: i32,
        dirty: Vec<IVec2>,
    ) {
        for column in dirty {
            self.dirty.remove(&column);
            let Some(tile) = self.tiles.get_mut(&column) else {
                continue;
            };
            let origin = column * CHUNK_SIZE;
            let chunks = column_chunks(map, tile.from, &tile.chunks);
            let back = tile.seam.map(|seam| seam.inverse());
            let mut changed = false;
            for (cell, surface) in tile.cells.iter_mut().enumerate() {
                let local = IVec2::new(cell as i32 / CHUNK_SIZE, cell as i32 % CHUNK_SIZE);
                let at = onto(back, origin + local);
                let scanned = scan_cell(&chunks, at.x, at.y);
                changed |= *surface != scanned;
                *surface = scanned;
            }
            tile.floor = lowest_floor(&*tile.cells);
            tile.read = chunks.iter().map(|(y, _)| *y).collect();
            if changed {
                self.revision += 1;
                tile.changed = self.revision;
                if (column - near).abs().max_element() <= reach {
                    self.near_revision += 1;
                }
            }
        }
    }

    /// Whether some columns wait to be scanned.
    pub fn has_dirty(&self) -> bool {
        !self.dirty.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use shared::world::{BlockData, BlockDirection, BlockId, Chunk};

    use super::*;

    fn block(id: BlockId) -> BlockData {
        BlockData::new(id, BlockDirection::Front)
    }

    /// A map holding `blocks`, with every chunk they fall in.
    fn map_of(blocks: &[(IVec3, BlockId)]) -> ChunkMap {
        let mut map = ChunkMap::default();
        for &(position, id) in blocks {
            let chunk = position.div_euclid(IVec3::splat(CHUNK_SIZE));
            if !map.is_chunk_loaded(chunk) {
                map.insert_chunk(chunk, Chunk::new());
            }
            map.set_block(position, block(id));
        }
        map
    }

    /// The surface of `map`, fully scanned.
    fn scanned(map: &ChunkMap) -> MinimapSurface {
        let mut surface = MinimapSurface::of(map);
        surface.scan_dirty(map, IVec2::ZERO, i32::MAX, usize::MAX);
        surface
    }

    fn solid(block: BlockId, y: i32) -> Option<Surface> {
        Some(Surface {
            block,
            y,
            water_depth: 0,
        })
    }

    /// The bugs caught: the map black past the edge of a sheet, or the land there turned or
    /// shifted, and all of it wrong once the player walked over.
    #[test]
    fn the_land_past_the_edge_of_a_sheet_goes_on_from_it_on_both_sides() {
        let sheets = shared::world::Sheets {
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
        for face in 0..6 {
            for way in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
                let mut map = map.clone();
                let middle = sheets.centre(face);
                let centre = IVec3::new(middle.x, 70, middle.y);
                let edge = centre + way * (sheets.half() - 8) + way.zxy().abs() * 5;
                // a line of stone over the edge, its end of sand
                let line: Vec<IVec3> = (0..16).map(|k| edge + way * k).collect();
                for &cell in &line {
                    let chunk = cell.div_euclid(IVec3::splat(CHUNK_SIZE));
                    if !map.is_chunk_loaded(chunk) {
                        map.insert_chunk(map.globes().chunk(chunk), Chunk::new());
                    }
                    map.set_block(cell, block(BlockId::Stone));
                }
                map.set_block(line[15], block(BlockId::Sand));
                let mut surface = MinimapSurface::of(&map);
                surface.stand_at(line[0].as_vec3());
                surface.scan_dirty(&map, IVec2::ZERO, i32::MAX, usize::MAX);
                let seen = |surface: &MinimapSurface, cells: &[IVec3]| {
                    let of = |cell: &IVec3| surface.get(cell.x, cell.z).map(|seen| seen.block);
                    cells.iter().map(of).collect::<Vec<_>>()
                };
                let mut wanted = vec![Some(BlockId::Stone); 15];
                wanted.push(Some(BlockId::Sand));
                assert_eq!(seen(&surface, &line), wanted, "{face} {way}");

                // walked to its end, nothing scanned again
                let end = map.globes().cell(line[15]);
                surface.stand_at(end.as_vec3());
                let from_there: Vec<IVec3> = line
                    .iter()
                    .map(|cell| map.globes().nearest_cell(end, map.globes().cell(*cell)))
                    .collect();
                assert_eq!(
                    seen(&surface, &from_there),
                    wanted,
                    "{face} {way} from the end"
                );
                let dug = map.globes().cell(line[3]);
                map.set_block(dug, block(BlockId::Glass));
                surface.block_changed(&map, dug, IVec2::ZERO, i32::MAX);
                wanted[3] = None;
                assert_eq!(seen(&surface, &from_there), wanted, "{face} {way} dug");
            }
        }
    }

    #[test]
    fn the_top_block_of_a_column_is_its_surface() {
        let map = map_of(&[
            (IVec3::new(3, 60, 5), BlockId::Stone),
            (IVec3::new(3, 61, 5), BlockId::Grass),
        ]);
        let surface = scanned(&map);
        assert_eq!(surface.get(3, 5), solid(BlockId::Grass, 61));
        // a column of air in a loaded chunk shows nothing
        assert_eq!(surface.get(4, 5), None);
        // nor does a column of chunks never loaded
        assert_eq!(surface.get(100, 5), None);
    }

    #[test]
    fn glass_and_plants_are_seen_through_and_leaves_are_not() {
        let map = map_of(&[
            (IVec3::new(0, 10, 0), BlockId::Grass),
            (IVec3::new(0, 11, 0), BlockId::TallGrass),
            (IVec3::new(1, 10, 0), BlockId::Sand),
            (IVec3::new(1, 12, 0), BlockId::Glass),
            (IVec3::new(2, 10, 0), BlockId::Grass),
            (IVec3::new(2, 14, 0), BlockId::OakLeaves),
        ]);
        let surface = scanned(&map);
        assert_eq!(surface.get(0, 0), solid(BlockId::Grass, 10));
        assert_eq!(surface.get(1, 0), solid(BlockId::Sand, 10));
        assert_eq!(surface.get(2, 0), solid(BlockId::OakLeaves, 14));
    }

    #[test]
    fn water_keeps_its_depth_down_to_its_floor_or_to_the_deepest_told() {
        let mut blocks = vec![(IVec3::new(0, 5, 0), BlockId::Sand)];
        blocks.extend((6..=8).map(|y| (IVec3::new(0, y, 0), BlockId::Water)));
        // deeper than the map tells apart, across two chunks
        blocks.push((IVec3::new(1, -10, 0), BlockId::Dirt));
        blocks.extend((-9..=12).map(|y| (IVec3::new(1, y, 0), BlockId::Water)));
        let map = map_of(&blocks);
        let surface = scanned(&map);
        let water = |block, y, water_depth| {
            Some(Surface {
                block,
                y,
                water_depth,
            })
        };
        assert_eq!(surface.get(0, 0), water(BlockId::Sand, 8, 3));
        assert_eq!(
            surface.get(1, 0),
            water(BlockId::Water, 12, MAX_WATER_DEPTH)
        );
    }

    #[test]
    fn a_column_reads_its_chunks_from_the_top_and_negative_positions_their_own_cells() {
        let map = map_of(&[
            (IVec3::new(-1, 3, -17), BlockId::Stone),
            (IVec3::new(-1, 40, -17), BlockId::Snow),
            (IVec3::new(-16, -30, -1), BlockId::Dirt),
        ]);
        let surface = scanned(&map);
        assert_eq!(surface.get(-1, -17), solid(BlockId::Snow, 40));
        assert_eq!(surface.get(-16, -1), solid(BlockId::Dirt, -30));
        assert_eq!(surface.get(-2, -17), None);
    }

    #[test]
    fn a_changed_block_rescans_its_cell_only_and_the_revision_moves() {
        let mut map = map_of(&[
            (IVec3::new(0, 10, 0), BlockId::Grass),
            (IVec3::new(1, 10, 0), BlockId::Grass),
        ]);
        let mut surface = scanned(&map);
        let revision = surface.revision;

        map.set_block(IVec3::new(0, 11, 0), block(BlockId::Cobblestone));
        // changed in the map but not told: the other cell keeps what was scanned
        map.set_block(IVec3::new(1, 11, 0), block(BlockId::Cobblestone));
        surface.block_changed(&map, IVec3::new(0, 11, 0), IVec2::ZERO, i32::MAX);
        assert_eq!(surface.get(0, 0), solid(BlockId::Cobblestone, 11));
        assert_eq!(surface.get(1, 0), solid(BlockId::Grass, 10));
        assert!(surface.revision > revision);

        // a change under the surface changes nothing
        let revision = surface.revision;
        map.set_block(IVec3::new(0, 2, 0), block(BlockId::Stone));
        surface.block_changed(&map, IVec3::new(0, 2, 0), IVec2::ZERO, i32::MAX);
        assert_eq!(surface.revision, revision);
    }

    #[test]
    fn an_unloaded_chunk_takes_its_blocks_away_and_the_last_one_its_column() {
        let mut map = map_of(&[
            (IVec3::new(0, 20, 0), BlockId::Snow),
            (IVec3::new(0, 2, 0), BlockId::Stone),
        ]);
        let mut surface = scanned(&map);
        assert_eq!(surface.get(0, 0), solid(BlockId::Snow, 20));

        map.remove_chunk(IVec3::new(0, 1, 0));
        surface.chunk_unloaded(IVec3::new(0, 1, 0), IVec2::ZERO, i32::MAX);
        // shown until the column is scanned again
        assert!(surface.has_dirty());
        surface.scan_dirty(&map, IVec2::ZERO, i32::MAX, 1);
        assert_eq!(surface.get(0, 0), solid(BlockId::Stone, 2));

        let revision = surface.revision;
        map.remove_chunk(IVec3::ZERO);
        surface.chunk_unloaded(IVec3::ZERO, IVec2::ZERO, i32::MAX);
        assert_eq!(surface.get(0, 0), None);
        assert!(surface.revision > revision);
        assert!(!surface.has_dirty());
    }

    /// A chunk coming or going that the last scan of its column did not read, as the tile tells,
    /// leaves the column as a new scan finds it: chunks of air, of stone, of water, of land and
    /// shallow water at any height, loaded, replaced and unloaded at random, and blocks changed.
    #[test]
    fn a_chunk_the_last_scan_did_not_read_changes_nothing_a_scan_finds() {
        let mut seed = 0x2545_f491_4f6c_dd1d_u64;
        let mut random = |below: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % below
        };
        let chunk_of = |random: &mut dyn FnMut(u64) -> u64| match random(5) {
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
                                std::cmp::Ordering::Equal if kind == 3 => BlockId::Glass,
                                _ if kind == 4 && y > floor + 4 => continue,
                                _ => BlockId::Water,
                            };
                            chunk.set(IVec3::new(x, y, z), block(id));
                        }
                    }
                }
                chunk
            }
        };
        let cells = |surface: &MinimapSurface| *surface.tile(IVec2::ZERO).unwrap();
        let (mut kept, mut events) = (0, 0);
        for _ in 0..60 {
            let mut map = ChunkMap::default();
            map.insert_chunk(IVec3::ZERO, chunk_of(&mut random));
            for y in -6..6 {
                if random(3) > 0 {
                    map.insert_chunk(IVec3::new(0, y, 0), chunk_of(&mut random));
                }
            }
            let mut surface = scanned(&map);
            for _ in 0..40 {
                let at = IVec3::new(0, random(12) as i32 - 6, 0);
                match random(4) {
                    // (one chunk stays, for the column to)
                    0 if at.y != 0 => {
                        map.remove_chunk(at);
                        surface.chunk_unloaded(at, IVec2::ZERO, i32::MAX);
                    }
                    1 if map.is_chunk_loaded(at) => {
                        let cell = at * CHUNK_SIZE
                            + IVec3::new(random(16) as i32, random(16) as i32, random(16) as i32);
                        let id =
                            [BlockId::Stone, BlockId::Water, BlockId::Glass][random(3) as usize];
                        map.set_block(cell, block(id));
                        surface.block_changed(&map, cell, IVec2::ZERO, i32::MAX);
                    }
                    _ => {
                        map.insert_chunk(at, chunk_of(&mut random));
                        surface.chunk_loaded(&map, at);
                    }
                }
                events += 1;
                if surface.has_dirty() {
                    surface.scan_dirty(&map, IVec2::ZERO, i32::MAX, usize::MAX);
                } else {
                    kept += 1;
                    assert_eq!(cells(&scanned(&map)), cells(&surface), "after chunk {at}");
                }
            }
        }
        // (the test sees both)
        assert!(kept > events / 10 && kept < events, "{kept} of {events}");
    }

    #[test]
    fn the_dirty_columns_nearest_to_the_player_are_scanned_first_within_the_budget() {
        let far = IVec3::new(5 * CHUNK_SIZE, 0, 0);
        let near = IVec3::new(CHUNK_SIZE, 0, 0);
        let map = map_of(&[(far, BlockId::Stone), (near, BlockId::Stone)]);
        let mut surface = MinimapSurface::of(&map);
        surface.scan_dirty(&map, IVec2::ZERO, i32::MAX, 1);
        assert_eq!(surface.get(near.x, 0), solid(BlockId::Stone, 0));
        assert_eq!(surface.get(far.x, 0), None);
        surface.scan_dirty(&map, IVec2::ZERO, i32::MAX, 1);
        assert_eq!(surface.get(far.x, 0), solid(BlockId::Stone, 0));
        assert!(!surface.has_dirty());
    }

    #[test]
    fn a_column_beyond_the_reach_moves_the_revision_but_not_the_near_one() {
        let far = IVec3::new(5 * CHUNK_SIZE, 0, 0);
        let near = IVec3::new(CHUNK_SIZE, 0, 0);
        let mut map = map_of(&[(far, BlockId::Stone), (near, BlockId::Stone)]);
        let mut surface = MinimapSurface::of(&map);

        surface.scan_dirty(&map, IVec2::ZERO, 2, 1);
        let (revision, near_revision) = (surface.revision, surface.near_revision);
        assert!(near_revision > 0);
        surface.scan_dirty(&map, IVec2::ZERO, 2, 1);
        assert!(surface.revision > revision);
        assert_eq!(surface.near_revision, near_revision);

        // Nor does a block changed there, nor its column forgotten
        let revision = surface.revision;
        map.set_block(far + IVec3::Y, block(BlockId::Stone));
        surface.block_changed(&map, far + IVec3::Y, IVec2::ZERO, 2);
        assert!(surface.revision > revision);
        let revision = surface.revision;
        surface.chunk_unloaded(IVec3::new(5, 0, 0), IVec2::ZERO, 2);
        assert!(surface.revision > revision);
        assert_eq!(surface.near_revision, near_revision);
        // Near the player, both move it
        map.set_block(near + IVec3::Y, block(BlockId::Stone));
        surface.block_changed(&map, near + IVec3::Y, IVec2::ZERO, 2);
        assert!(surface.near_revision > near_revision);
        let near_revision = surface.near_revision;
        surface.chunk_unloaded(IVec3::new(1, 0, 0), IVec2::ZERO, 2);
        assert!(surface.near_revision > near_revision);
    }
    /// The columns of a render distance of 64 coming in, then the player walking across the
    /// world, the far edge coming in and the back edge going: the worst call and the total time
    /// of `chunk_loaded` and `chunk_unloaded`. Run it in release:
    ///
    /// ```sh
    /// cargo test -p client --release --lib bench_minimap_churn -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "benchmark"]
    fn bench_minimap_churn() {
        use std::hint::black_box;
        use web_time::{Duration, Instant};

        const RADIUS: i32 = 64;
        const STEPS: i32 = 128;
        const ROUNDS: usize = 5;
        let mut worst = Duration::ZERO;
        let mut total = Duration::ZERO;
        let mut timed = |f: &mut dyn FnMut()| {
            let start = Instant::now();
            f();
            let spent = start.elapsed();
            worst = worst.max(spent);
            total += spent;
        };
        let map = ChunkMap::default();
        for _ in 0..ROUNDS {
            let mut surface = MinimapSurface::default();
            for x in -RADIUS..=RADIUS {
                for z in -RADIUS..=RADIUS {
                    timed(&mut || surface.chunk_loaded(&map, IVec3::new(x, 0, z)));
                }
            }
            for step in 0..STEPS {
                for z in -RADIUS..=RADIUS {
                    timed(&mut || surface.chunk_loaded(&map, IVec3::new(step + RADIUS + 1, 0, z)));
                    timed(&mut || {
                        surface.chunk_unloaded(IVec3::new(step - RADIUS, 0, z), IVec2::ZERO, 0)
                    });
                }
            }
            black_box(&surface);
        }
        let side = (2 * RADIUS + 1) as usize;
        println!(
            "bench_minimap_churn: {} columns, {ROUNDS} rounds: worst call {:.3} ms, total {:.1} ms",
            side * side,
            worst.as_secs_f64() * 1e3,
            total.as_secs_f64() * 1e3,
        );
    }
}
