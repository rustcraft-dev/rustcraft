//! The Maze's worldgen, as the pack's `worldgen.wasm`: lays the map of `common`, the glass box at
//! the spawn and the course, in the chunks of a void world.

use common::{Cell, Maze};
use rustcraft_modapi::prelude::*;

/// The map, and the blocks it is made of.
struct Map {
    maze: Maze,
    glass: BlockId,
    gold: BlockId,
    checkpoint: BlockId,
    /// The platforms of the normal lines of each section, easy to hard: green, yellow, orange,
    /// red.
    steps: [BlockId; 4],
    /// The blocks of the expert lines.
    expert: BlockId,
}

impl Worldgen for Map {
    fn init() -> (Self, Vec<Region>) {
        let maze = Maze::new();
        // the box and the course, a region each: only the chunks a player comes near are made
        let regions = maze.regions().into_iter().map(Region::from).collect();
        let map = Self {
            maze,
            glass: block("glass"),
            gold: block("gold_block"),
            checkpoint: block("light_blue_wool"),
            steps: [
                block("lime_wool"),
                block("yellow_wool"),
                block("orange_wool"),
                block("red_wool"),
            ],
            expert: block("purple_concrete"),
        };
        (map, regions)
    }

    fn generate(&mut self, chunk: BlockPos, cells: &mut Cells) -> bool {
        cells.lay(chunk, |x, y, z| {
            Some(match self.maze.cell(x, y, z) {
                Cell::Air => return None,
                Cell::Glass => self.glass,
                Cell::Gold => self.gold,
                Cell::Checkpoint => self.checkpoint,
                Cell::Step(level) => self.steps[usize::from(level).min(3)],
                Cell::Expert => self.expert,
            })
        })
    }

    fn surface(&self, x: i32, z: i32) -> Option<i32> {
        self.maze.surface(x, z)
    }
}

rustcraft_modapi::worldgen!(Map);
