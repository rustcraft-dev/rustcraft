//! The picture of a station from afar (`docs/rfcs/orbital-stations.md`, section 7): a cell for
//! every `CELL` × `CELL` × `CELL` blocks of the cube one builds in, of the solid block most
//! common there. The server makes it from the chunks of its alcove and sends it; the clients
//! colour each cell from the map colour of its block and draw it at the station's place, from
//! wherever they see it.
//!
//! A cell lies in one chunk: the cube starts on a multiple of `CELL` (its middle is on the grid
//! of the alcoves, `STATION_BUILD` blocks from its corners), and so does every chunk.

use std::collections::HashMap;

use bevy::math::{IVec2, IVec3, Vec3};
use serde::{Deserialize, Serialize};

use super::{build_cube, STATION_BUILD};
use crate::world::{BlockData, BlockHitbox, BlockId, Chunk};
use crate::CHUNK_SIZE;

/// The side of a cell of the picture, in blocks.
pub const CELL: i32 = 4;
/// How many cells lie along a side of the cube one builds in.
pub const SIDE: i32 = 2 * STATION_BUILD / CELL;

const _: () = assert!(STATION_BUILD % CELL == 0 && CHUNK_SIZE % CELL == 0 && SIDE <= 256);

/// The picture of a station: each cell that shows, its place in the cube and its block.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    /// The blocks the cells show.
    pub palette: Vec<BlockId>,
    /// Each cell that shows: where it lies in the cube, in cells from its lowest corner, and the
    /// rank of its block in `palette`.
    pub cells: Vec<([u8; 3], u16)>,
}

impl Picture {
    /// The picture of the cells `cells` of a cube, by their places in it: those hidden by a cell
    /// on each of their six sides are left out, which nothing sees from afar.
    pub fn of(cells: &HashMap<IVec3, BlockId>) -> Self {
        let hidden = |cell: IVec3| {
            [
                IVec3::X,
                IVec3::NEG_X,
                IVec3::Y,
                IVec3::NEG_Y,
                IVec3::Z,
                IVec3::NEG_Z,
            ]
            .iter()
            .all(|side| cells.contains_key(&(cell + *side)))
        };
        let mut shown: Vec<(IVec3, BlockId)> = cells
            .iter()
            .filter(|(cell, _)| !hidden(**cell))
            .map(|(cell, block)| (*cell, *block))
            .collect();
        shown.sort_by_key(|(cell, _)| (cell.x, cell.y, cell.z));
        let mut palette: Vec<BlockId> = Vec::new();
        let cells = shown
            .into_iter()
            .filter(|(cell, _)| {
                cell.cmpge(IVec3::ZERO).all() && cell.cmplt(IVec3::splat(SIDE)).all()
            })
            .map(|(cell, block)| {
                let rank = palette.iter().position(|b| *b == block).unwrap_or_else(|| {
                    palette.push(block);
                    palette.len() - 1
                });
                (cell.to_array().map(|c| c as u8), rank as u16)
            })
            .collect();
        Self { palette, cells }
    }

    /// Each cell that shows, with its block: a rank out of the palette is none.
    pub fn cells(&self) -> impl Iterator<Item = (IVec3, BlockId)> + '_ {
        self.cells.iter().filter_map(|(at, rank)| {
            let block = *self.palette.get(usize::from(*rank))?;
            Some((IVec3::from_array(at.map(i32::from)), block))
        })
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
}

/// The cell of the cube of `alcove` that the block at `at` lies in; none out of the cube.
pub fn cell_of(alcove: IVec2, at: IVec3) -> Option<IVec3> {
    let (low, high) = build_cube(alcove);
    (at.cmpge(low).all() && at.cmple(high).all()).then(|| (at - low).div_euclid(IVec3::splat(CELL)))
}

/// Where the middle of the cell `cell` of a cube lies from the middle of its alcove, in blocks.
pub fn cell_offset(cell: IVec3) -> Vec3 {
    // the middle of the alcove is that of its middle block, `STATION_BUILD` blocks from the
    // lowest corner of the cube and a half
    (cell * CELL).as_vec3() + (CELL as f32 / 2.0) - (STATION_BUILD as f32 + 0.5)
}

/// The chunks the cube of `alcove` reaches into, lowest and highest, both included.
pub fn cube_chunks(alcove: IVec2) -> (IVec3, IVec3) {
    let (low, high) = build_cube(alcove);
    let size = IVec3::splat(CHUNK_SIZE);
    (low.div_euclid(size), high.div_euclid(size))
}

/// The cells of the cube of `alcove` that lie in the chunk at `chunk_pos`.
pub fn cells_in_chunk(alcove: IVec2, chunk_pos: IVec3) -> impl Iterator<Item = IVec3> {
    let per = CHUNK_SIZE / CELL;
    let corner = chunk_pos * CHUNK_SIZE;
    (0..per * per * per).filter_map(move |i| {
        let local = IVec3::new(i / (per * per), i / per % per, i % per) * CELL;
        cell_of(alcove, corner + local)
    })
}

/// Whether a block counts in the picture: one with a body, not air, a liquid, a flower or a
/// torch.
fn is_solid(block: &BlockData) -> bool {
    !matches!(block.id.get_hitbox(), BlockHitbox::None)
}

/// The cells of the cube of `alcove` that lie in the chunk `chunk` at `chunk_pos`, each with the
/// solid block most common in it (of two as common, the lower id); none for a cell of no solid
/// block.
pub fn chunk_cells(alcove: IVec2, chunk_pos: IVec3, chunk: &Chunk) -> Vec<(IVec3, BlockId)> {
    if chunk.is_empty() {
        return Vec::new();
    }
    let corner = chunk_pos * CHUNK_SIZE;
    let filled = match chunk.uniform() {
        Some(Some(block)) if is_solid(block) => Some(block.id),
        Some(_) => return Vec::new(),
        None => None,
    };
    let per = CHUNK_SIZE / CELL;
    let mut found = Vec::new();
    for i in 0..per * per * per {
        let local = IVec3::new(i / (per * per), i / per % per, i % per) * CELL;
        let Some(cell) = cell_of(alcove, corner + local) else {
            continue;
        };
        if let Some(block) = filled {
            found.push((cell, block));
            continue;
        }
        let mut counts: Vec<(BlockId, u32)> = Vec::new();
        for j in 0..CELL * CELL * CELL {
            let at = local + IVec3::new(j / (CELL * CELL), j / CELL % CELL, j % CELL);
            let Some(block) = chunk.get(at).filter(|block| is_solid(block)) else {
                continue;
            };
            match counts.iter_mut().find(|(id, _)| *id == block.id) {
                Some((_, count)) => *count += 1,
                None => counts.push((block.id, 1)),
            }
        }
        let most = counts
            .into_iter()
            .max_by(|(a, n), (b, m)| n.cmp(m).then(b.cmp(a)))
            .map(|(id, _)| id);
        if let Some(block) = most {
            found.push((cell, block));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::solar::station::{alcove_cell, alcove_middle};
    use crate::world::{global_block_to_chunk_pos, to_local_pos, BlockDirection};

    fn block(id: BlockId) -> BlockData {
        BlockData::new(id, BlockDirection::Front)
    }

    /// The cells of the chunks holding `blocks` in the cube of `alcove`.
    fn cells_of(alcove: IVec2, blocks: &[(IVec3, BlockId)]) -> HashMap<IVec3, BlockId> {
        let mut chunks: HashMap<IVec3, Chunk> = HashMap::new();
        for (at, id) in blocks {
            chunks
                .entry(global_block_to_chunk_pos(at))
                .or_default()
                .set(to_local_pos(at), block(*id));
        }
        chunks
            .iter()
            .flat_map(|(pos, chunk)| chunk_cells(alcove, *pos, chunk))
            .collect()
    }

    /// The bug caught: a picture with a cell where the station has no block, none where it has
    /// one, or one at the wrong place, so that it is drawn askew from afar.
    #[test]
    fn a_picture_has_a_cell_where_blocks_are_and_none_elsewhere() {
        let alcove = IVec2::new(-1, 2);
        let middle = alcove_cell(alcove);
        let (low, high) = build_cube(alcove);
        let blocks = [
            (middle, BlockId::Stone),
            (middle + IVec3::X, BlockId::Stone),
            (middle + IVec3::Y, BlockId::Glass),
            (low, BlockId::OakPlanks),
            (high, BlockId::Cobblestone),
            // not solid
            (middle + IVec3::new(40, 0, 0), BlockId::Water),
            // out of the cube
            (high + IVec3::X, BlockId::Stone),
        ];
        let cells = cells_of(alcove, &blocks);
        let picture = Picture::of(&cells);
        let shown: HashMap<IVec3, BlockId> = picture.cells().collect();
        let of = |at: IVec3| cell_of(alcove, at).unwrap();
        assert_eq!(
            shown.get(&of(middle)),
            Some(&BlockId::Stone),
            "the most common"
        );
        assert_eq!(shown.get(&of(low)), Some(&BlockId::OakPlanks));
        assert_eq!(shown.get(&of(high)), Some(&BlockId::Cobblestone));
        assert_eq!(shown.len(), 3, "nothing where no solid block is: {shown:?}");
        // where they are drawn: around their blocks, from the middle of the alcove
        let middle_at = alcove_middle(alcove);
        for at in [middle, low, high] {
            let drawn = middle_at + cell_offset(of(at));
            let block = at.as_vec3() + 0.5;
            assert!(
                (drawn - block).abs().max_element() < CELL as f32,
                "{at}: {drawn}"
            );
        }
    }

    /// The bug caught: the cells hidden inside a full station sent for nothing, or a cell that
    /// shows left out.
    #[test]
    fn a_picture_leaves_out_only_the_cells_hidden_on_every_side() {
        let mut cells = HashMap::new();
        for x in 0..3 {
            for y in 0..3 {
                for z in 0..3 {
                    cells.insert(IVec3::new(x, y, z), BlockId::Stone);
                }
            }
        }
        let shown: Vec<IVec3> = Picture::of(&cells).cells().map(|(at, _)| at).collect();
        assert!(
            !shown.contains(&IVec3::ONE),
            "the one in the middle is hidden"
        );
        assert_eq!(shown.len(), cells.len() - 1);
    }

    #[test]
    fn every_cell_of_a_chunk_of_the_cube_is_in_it_once() {
        let alcove = IVec2::new(3, -4);
        let (low, high) = cube_chunks(alcove);
        let mut seen = std::collections::HashSet::new();
        for x in low.x..=high.x {
            for y in low.y..=high.y {
                for z in [low.z, high.z] {
                    for cell in cells_in_chunk(alcove, IVec3::new(x, y, z)) {
                        assert!(
                            cell.cmpge(IVec3::ZERO).all() && cell.cmplt(IVec3::splat(SIDE)).all()
                        );
                        assert!(seen.insert(cell), "{cell} twice");
                    }
                }
            }
        }
        // the two slices of a chunk at the faces of the cube along z, whole
        assert_eq!(seen.len() as i32, 2 * (CHUNK_SIZE / CELL) * SIDE * SIDE);
    }
}
