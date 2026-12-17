//! The holds of a vehicle: the empty cells of its grid that the water cannot reach (the bowl test
//! of `docs/rfcs/vehicles.md`). The water comes in from the sides and from below, and rises, but
//! never pours down into a hold: a hatch on a deck lets none in, a hole under the waterline
//! does. The server floats a hull on them (`server::vehicles::forces`); the game keeps the water
//! of the world out of them, for the eyes of who stands there (`liquid::eye_liquid`) and for the
//! picture (the client's chunk shader). The air under a diving bell is one too, though the water
//! comes up under it: it has nowhere to go (`bell::air`).

use std::collections::VecDeque;

use bevy::math::{IVec3, Vec3};

use super::Vehicle;

/// The most cells a grid's box may hold for its holds to be found.
const MOST_CELLS: usize = 1 << 19;

/// The holds of a grid, found once a change of its blocks (`Vehicle::holds`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holds {
    /// The cells of sealed air, sorted.
    cells: Vec<IVec3>,
    /// The box of each run of them that touch by a face: its lowest and its highest cell.
    boxes: Vec<(IVec3, IVec3)>,
}

impl Holds {
    /// The holds of the blocks of `vehicle`.
    pub fn of(vehicle: &Vehicle) -> Self {
        let cells = sealed_air(vehicle);
        let boxes = runs(&cells);
        Self { cells, boxes }
    }

    /// The empty cells the water cannot reach, sorted.
    pub fn cells(&self) -> &[IVec3] {
        &self.cells
    }

    /// The boxes of the holds, each from its lowest cell to its highest, both in it.
    pub fn boxes(&self) -> &[(IVec3, IVec3)] {
        &self.boxes
    }

    /// Whether the point `at` of the grid is in the box of a hold: dry, whatever the water of
    /// the world around it.
    pub fn holds(&self, at: Vec3) -> bool {
        self.box_at(at).is_some()
    }

    /// The box of the hold the point `at` of the grid is in, if any.
    pub fn box_at(&self, at: Vec3) -> Option<(IVec3, IVec3)> {
        self.boxes.iter().copied().find(|(lo, hi)| {
            at.cmpge(lo.as_vec3()).all() && at.cmplt((*hi + IVec3::ONE).as_vec3()).all()
        })
    }
}

/// The empty cells of the box of `vehicle`'s blocks that the water cannot reach, sorted. None in a
/// box too large to search.
fn sealed_air(vehicle: &Vehicle) -> Vec<IVec3> {
    let Some((lo, hi)) = vehicle.bounds() else {
        return Vec::new();
    };
    // the box and a shell of a cell around it, through which the water comes
    let (lo, hi) = (lo - IVec3::ONE, hi + IVec3::ONE);
    let size = (hi - lo + IVec3::ONE).as_uvec3();
    let count = (size.x * size.y * size.z) as usize;
    if count > MOST_CELLS {
        return Vec::new();
    }
    let index = |cell: IVec3| {
        let d = (cell - lo).as_uvec3();
        (d.x + size.x * (d.y + size.y * d.z)) as usize
    };
    let inside = |cell: IVec3| cell.cmpge(lo).all() && cell.cmple(hi).all();
    // 0: not reached, 1: a block, 2: reached by the water, 3: the air of a bell
    let mut state = vec![0u8; count];
    for (cell, _) in vehicle.blocks() {
        state[index(cell)] = 1;
    }
    for cell in super::bell::air(vehicle) {
        if inside(cell) {
            state[index(cell)] = 3;
        }
    }
    let mut queue = VecDeque::new();
    for x in lo.x..=hi.x {
        for y in lo.y..=hi.y {
            for z in lo.z..=hi.z {
                let on_shell =
                    x == lo.x || x == hi.x || y == lo.y || y == hi.y || z == lo.z || z == hi.z;
                let cell = IVec3::new(x, y, z);
                if on_shell && state[index(cell)] == 0 {
                    state[index(cell)] = 2;
                    queue.push_back(cell);
                }
            }
        }
    }
    while let Some(cell) = queue.pop_front() {
        for step in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z, IVec3::Y] {
            let next = cell + step;
            if inside(next) && state[index(next)] == 0 {
                state[index(next)] = 2;
                queue.push_back(next);
            }
        }
    }
    let mut air = Vec::new();
    for x in lo.x..=hi.x {
        for y in lo.y..=hi.y {
            for z in lo.z..=hi.z {
                let cell = IVec3::new(x, y, z);
                if matches!(state[index(cell)], 0 | 3) {
                    air.push(cell);
                }
            }
        }
    }
    air
}

/// The boxes of the runs of `cells` (sorted) that touch by a face.
fn runs(cells: &[IVec3]) -> Vec<(IVec3, IVec3)> {
    let mut seen = vec![false; cells.len()];
    let mut boxes = Vec::new();
    for start in 0..cells.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut run = (cells[start], cells[start]);
        let mut queue = VecDeque::from([cells[start]]);
        while let Some(cell) = queue.pop_front() {
            run = (run.0.min(cell), run.1.max(cell));
            for step in super::FACES {
                if let Ok(next) = cells.binary_search_by(|other| cmp(*other, cell + step)) {
                    if !seen[next] {
                        seen[next] = true;
                        queue.push_back(cells[next]);
                    }
                }
            }
        }
        boxes.push(run);
    }
    boxes
}

/// The order of `sealed_air`'s cells: by `x`, then `y`, then `z`.
fn cmp(a: IVec3, b: IVec3) -> std::cmp::Ordering {
    a.to_array().cmp(&b.to_array())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::VehiclePose;
    use crate::world::{BlockData, BlockDirection, BlockId};

    /// Two bowls side by side, a wall between them, and a hole at `hole` if any.
    fn bowls(hole: Option<IVec3>) -> Vehicle {
        let mut blocks = Vec::new();
        for x in 0..9 {
            for y in 0..3 {
                for z in 0..5 {
                    let wall = y == 0 || x == 0 || z == 0 || x == 4 || x == 8 || z == 4;
                    let cell = IVec3::new(x, y, z);
                    if wall && Some(cell) != hole {
                        blocks.push((cell, BlockData::new(BlockId::Stone, BlockDirection::Front)));
                    }
                }
            }
        }
        Vehicle::from_blocks(blocks, VehiclePose::default())
    }

    #[test]
    fn each_hold_has_its_box_and_a_hole_under_its_rim_lets_the_water_into_that_one_only() {
        let holds = Holds::of(&bowls(None));
        assert_eq!(holds.boxes().len(), 2, "{holds:?}");
        assert!(holds.holds(Vec3::new(2.5, 1.5, 2.5)));
        assert!(holds.holds(Vec3::new(6.5, 1.5, 2.5)));
        assert!(!holds.holds(Vec3::new(4.5, 1.5, 2.5)), "the wall between");
        assert!(!holds.holds(Vec3::new(2.5, 3.5, 2.5)), "over the rim");
        let holed = Holds::of(&bowls(Some(IVec3::new(0, 1, 2))));
        assert_eq!(holed.boxes().len(), 1);
        assert!(!holed.holds(Vec3::new(2.5, 1.5, 2.5)), "the holed one");
        assert!(holed.holds(Vec3::new(6.5, 1.5, 2.5)));
    }
}
