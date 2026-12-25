//! The Orb's worldgen, as the pack's `worldgen.wasm`: lays the stadium (`common::cell`) in the
//! chunks of a void world: the pitch, its walls and goals, and the gallery over its north wall.

use std::collections::HashMap;

use common::Cell;
use rustcraft_modapi::prelude::*;

/// The blocks of the stadium's cells, resolved by their names as they are first met.
#[derive(Default)]
struct Stadium {
    blocks: HashMap<Cell, BlockId>,
}

impl Stadium {
    fn block_of(&mut self, cell: Cell) -> Option<BlockId> {
        let name = cell.block()?;
        Some(*self.blocks.entry(cell).or_insert_with(|| block(name)))
    }
}

impl Worldgen for Stadium {
    fn init() -> (Self, Vec<Region>) {
        (Stadium::default(), vec![Region::from(common::region())])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| self.block_of(common::cell(x, y, z)))
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Stadium);
