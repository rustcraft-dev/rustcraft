//! Overload's worldgen, as the pack's `worldgen.wasm`: lays the arena of `common` (the hub, the
//! ring of islands, their campfires and chimneys, the upper islands, the crown, the bridges and
//! the arches) and the glass box where the players wait, in the chunks of a void world.

use std::collections::HashMap;

use rustcraft_modapi::prelude::*;

/// The arena, cell by cell, and the blocks of the content it is made of.
struct Overload {
    map: common::Map,
    blocks: HashMap<common::Block, BlockId>,
}

impl Worldgen for Overload {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::region());
        let blocks = common::Block::ALL
            .into_iter()
            .map(|kind| (kind, block(kind.name())))
            .collect();
        let overload = Self {
            map: common::map(),
            blocks,
        };
        (overload, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            self.map.get([x, y, z]).map(|kind| self.blocks[&kind])
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        self.map.surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Overload);
