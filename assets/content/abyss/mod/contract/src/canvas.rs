//! The cells of a chunk as a quarter changes them.

use common::{Box3, Site};
use rustcraft_modapi::{cell_index, BlockId, BlockPos, Cells, Way, AIR};

use crate::Volume;

/// The cells of a chunk that a quarter changes, by their position around the abyss: as the
/// engine, then the abyss, left them. A cell out of the chunk is another chunk's: writing it does
/// nothing, so a quarter draws what meets the chunk without cutting it itself. A cell out of the
/// volume of the quarter is never written.
pub struct Canvas<'a> {
    cells: &'a mut Cells,
    volume: &'static Volume,
    bounds: Box3,
    changed: bool,
    stray: Option<[i32; 3]>,
}

impl<'a> Canvas<'a> {
    /// The cells `cells` of the chunk at `chunk` (in chunks of the world), for the quarter whose
    /// volume is `volume`.
    pub fn new(site: Site, volume: &'static Volume, chunk: BlockPos, cells: &'a mut Cells) -> Self {
        Self {
            cells,
            volume,
            bounds: chunk_box(site, chunk),
            changed: false,
            stray: None,
        }
    }

    /// The box of the chunk's cells: a quarter looks at what meets it, and nothing else.
    pub fn bounds(&self) -> Box3 {
        self.bounds
    }

    /// The block at `at` so far, [`AIR`] for none; `None` out of the chunk.
    pub fn get(&self, at: [i32; 3]) -> Option<BlockId> {
        self.index(at).map(|index| self.cells[index])
    }

    /// Puts `block` at `at`, a source if it is a liquid.
    pub fn set(&mut self, at: [i32; 3], block: BlockId) {
        self.write(at, |cells, index| {
            cells[index] = block;
            // the level the abyss gave the liquid that was there
            cells.set_level(index, 0);
        });
    }

    /// Empties the cell `at`.
    pub fn clear(&mut self, at: [i32; 3]) {
        self.set(at, AIR);
    }

    /// Puts the liquid `block` at `at`, of the level `level` ([`Cells::set_level`]).
    pub fn set_liquid(&mut self, at: [i32; 3], block: BlockId, level: u8) {
        self.write(at, |cells, index| {
            cells[index] = block;
            cells.set_level(index, level);
        });
    }

    /// Puts `block` at `at`, facing `way` ([`Cells::set_facing`]).
    pub fn set_facing(&mut self, at: [i32; 3], block: BlockId, way: Way) {
        self.write(at, |cells, index| {
            cells[index] = block;
            cells.set_level(index, 0);
            cells.set_facing(index, way);
        });
    }

    /// Whether the quarter wrote a cell.
    pub fn changed(&self) -> bool {
        self.changed
    }

    /// A cell of the chunk the quarter tried to write out of its volume, if it did: a fault of
    /// the quarter, which its tests look for.
    pub fn stray(&self) -> Option<[i32; 3]> {
        self.stray
    }

    fn write(&mut self, at: [i32; 3], f: impl FnOnce(&mut Cells, usize)) {
        let Some(index) = self.index(at) else {
            return;
        };
        if !self.volume.holds(at) {
            self.stray = Some(at);
            return;
        }
        f(self.cells, index);
        self.changed = true;
    }

    fn index(&self, at: [i32; 3]) -> Option<usize> {
        let min = self.bounds.0;
        let [x, y, z]: [usize; 3] = [0, 1, 2].map(|k| (at[k] - min[k]) as usize);
        (x < 16 && y < 16 && z < 16).then(|| cell_index(x, y, z))
    }
}

/// The box of the cells of the chunk at `chunk` (in chunks of the world), around `site`.
pub(crate) fn chunk_box(site: Site, chunk: BlockPos) -> Box3 {
    let min = [chunk.x * 16 - site.x, chunk.y * 16, chunk.z * 16 - site.z];
    (min, min.map(|m| m + 15))
}
