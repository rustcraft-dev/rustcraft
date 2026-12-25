//! The Orb's worldgen, as the pack's `worldgen.wasm`: lays the stadium (`common::cell`) in the
//! chunks of a void world: the pitch, its walls and goals, and the gallery over its north wall.

use common::Cell;
use rustcraft_modapi::prelude::*;

/// The blocks of the stadium, by the cells of `common`.
struct Stadium {
    grass: BlockId,
    dirt: BlockId,
    bedrock: BlockId,
    line: BlockId,
    rune: BlockId,
    wall: BlockId,
    glass: BlockId,
    gold: BlockId,
    sides: [BlockId; 2],
    nets: [BlockId; 2],
}

impl Stadium {
    fn block_of(&self, cell: Cell) -> Option<BlockId> {
        Some(match cell {
            Cell::Air => return None,
            Cell::Grass => self.grass,
            Cell::Dirt => self.dirt,
            Cell::Bedrock => self.bedrock,
            Cell::Line => self.line,
            Cell::Rune => self.rune,
            Cell::Wall => self.wall,
            Cell::Glass => self.glass,
            Cell::Gold => self.gold,
            Cell::Side(side) => self.sides[side % 2],
            Cell::Net(side) => self.nets[side % 2],
        })
    }
}

impl Worldgen for Stadium {
    fn init() -> (Self, Vec<Region>) {
        let region = Region::from(common::region());
        let stadium = Stadium {
            grass: block(common::GRASS_BLOCK),
            dirt: block(common::DIRT_BLOCK),
            bedrock: block(common::BEDROCK_BLOCK),
            line: block(common::LINE_BLOCK),
            rune: block(common::RUNE_BLOCK),
            wall: block(common::WALL_BLOCK),
            glass: block(common::GLASS_BLOCK),
            gold: block(common::GOLD_BLOCK),
            sides: common::SIDE_BLOCKS.map(block),
            nets: common::NET_BLOCKS.map(block),
        };
        (stadium, vec![region])
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| self.block_of(common::cell(x, y, z)))
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        common::surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Stadium);
