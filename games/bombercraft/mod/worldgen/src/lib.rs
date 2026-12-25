//! Bombercraft's worldgen, as the pack's `worldgen.wasm`: lays the largest arena
//! (`common::world_block`) in the chunks of a void world: its checkerboard floor, its outer wall
//! and its pillars, and the glass gallery over its middle. The gameplay lays the crates of each
//! round, and a smaller arena inside it.

use rustcraft_modapi::prelude::*;

/// The blocks of the arena, by their names in `common`.
struct Arena {
    names: Vec<&'static str>,
    ids: Vec<BlockId>,
}

impl Arena {
    fn id(&self, name: &str) -> Option<BlockId> {
        let index = self.names.iter().position(|&known| known == name)?;
        Some(self.ids[index])
    }
}

impl Worldgen for Arena {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::region());
        let names: Vec<&'static str> = common::FLOOR_BLOCKS
            .into_iter()
            .chain([
                common::WALL_BLOCK,
                common::PILLAR_BLOCK,
                common::GLASS_BLOCK,
            ])
            .collect();
        let ids = names.iter().map(|&name| block(name)).collect();
        (Arena { names, ids }, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            common::world_block(x, y, z).and_then(|name| self.id(name))
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Arena);
