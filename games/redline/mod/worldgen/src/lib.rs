//! La Ligne Rouge's worldgen, as the pack's `worldgen.wasm`: lays the map of `common`, the glass
//! box at the spawn and every lane of every circuit, in the chunks of a void world, each gate
//! closed; the gameplay opens and closes the gates of the lanes in play.

use common::{Block, Cell, Map};
use rustcraft_modapi::prelude::*;

/// The map, and the blocks it is made of.
struct Lanes {
    map: Map,
    glass: BlockId,
    floor: BlockId,
    edge: BlockId,
    pad: BlockId,
    gold: BlockId,
    wall: BlockId,
    frame: BlockId,
    gate: BlockId,
}

impl Worldgen for Lanes {
    fn init() -> (Self, Vec<Region>) {
        let map = Map::new();
        // the box, and a region a lane: only the chunks a player comes near are made
        let regions = map.regions().into_iter().map(Region::from).collect();
        let lanes = Self {
            map,
            glass: block("glass"),
            floor: block("white_concrete"),
            edge: block("red_concrete"),
            pad: block("light_blue_wool"),
            gold: block("gold_block"),
            wall: block("black_concrete"),
            frame: block("black_concrete"),
            gate: block("red_wool"),
        };
        (lanes, regions)
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match self.map.cell(x, y, z) {
                Cell::Air => return None,
                Cell::Glass => self.glass,
                Cell::Block(block) => match block {
                    Block::Floor => self.floor,
                    Block::Edge => self.edge,
                    Block::Pad => self.pad,
                    Block::Gold => self.gold,
                    Block::Wall => self.wall,
                    Block::Frame => self.frame,
                    Block::Gate => self.gate,
                },
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        self.map.surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Lanes);
