//! The road of Footprints: three lanes of snow laid from base to base at each point, but for the
//! gold at the middle. A block a player stands on cracks, falls `FUSE_TICKS` later, and the snow
//! comes back `REGROW_TICKS` after it fell. The wool a player lays falls the same way, and does
//! not come back. `Road` holds what cracks and what fell, and says what to change each tick; the
//! blocks are the game's to set.

use serde::{Deserialize, Serialize};

use crate::{
    in_zone, keystone, Variant, Zone, BASE_NEAR, CORRIDOR_U, FLOOR_Y, PLAYER_HEIGHT,
    TICKS_PER_SECOND,
};

/// What the road is made of, and what a block becomes while it cracks: the first half of its
/// fuse, then the second, darker. Dark from the first: the snow itself is grey in the shade.
pub const SNOW_BLOCK: &str = "snow";
pub const CRACK_BLOCKS: [&str; 2] = ["gray_concrete", "black_concrete"];
/// The half width of the road: three lanes.
pub const ROAD_HALF_Z: i32 = 1;
/// The ticks from the first step on a block to its fall, and from its fall to the snow's return.
pub const FUSE_TICKS: u64 = TICKS_PER_SECOND;
pub const REGROW_TICKS: u64 = 4 * TICKS_PER_SECOND;
/// The half width of a player (`shared::players::PLAYER_WIDTH`).
const PLAYER_HALF_WIDTH: f32 = 0.4;

/// A cell of the world.
pub type Cell = [i32; 3];

/// The road whole, the gold at its middle included, which is laid over it.
pub fn area() -> Zone {
    (
        [-CORRIDOR_U, FLOOR_Y, -ROAD_HALF_Z],
        [CORRIDOR_U, FLOOR_Y, ROAD_HALF_Z],
    )
}

/// Whether `cell` is one of the road's, of snow: the gold at its middle is not.
pub fn on_road(cell: Cell) -> bool {
    in_zone(area(), cell) && !in_zone(keystone(Variant::Footprints), cell)
}

/// The cells under the feet `feet` of a player: one, or up to four over the edges of blocks.
/// They are air for a player off the ground.
pub fn cells_under(feet: [f32; 3]) -> Vec<Cell> {
    // a little narrower than the body, so that a block barely brushed does not crack
    let half = PLAYER_HALF_WIDTH - 0.05;
    let y = (feet[1] - 0.05).floor() as i32;
    let mut cells = Vec::with_capacity(4);
    for dx in [-half, half] {
        for dz in [-half, half] {
            let cell = [
                (feet[0] + dx).floor() as i32,
                y,
                (feet[2] + dz).floor() as i32,
            ];
            if !cells.contains(&cell) {
                cells.push(cell);
            }
        }
    }
    cells
}

/// Whether the body of a player whose feet are at `feet` is in `cell`: snow does not come back
/// in it.
pub fn body_in(feet: [f32; 3], cell: Cell) -> bool {
    let [x, y, z] = cell.map(|c| c as f32);
    let across =
        |at: f32, low: f32| at + PLAYER_HALF_WIDTH > low && at - PLAYER_HALF_WIDTH < low + 1.0;
    across(feet[0], x) && across(feet[2], z) && feet[1] < y + 1.0 && feet[1] + PLAYER_HEIGHT > y
}

/// What becomes of a cell in a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// It shows the crack of this index of `CRACK_BLOCKS`.
    Cracks(usize),
    /// It falls: air.
    Falls,
    /// The snow is back.
    Returns,
}

/// What cracks and what fell. Empty, every cell of the road is sound.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Road {
    /// The cells that crack, with the tick of the first step on each and the crack it shows.
    cracking: Vec<(Cell, u64, Option<usize>)>,
    /// The cells of the road that fell, with the tick their snow comes back at.
    holes: Vec<(Cell, u64)>,
}

impl Road {
    /// A player stands on the block of `cell` at `now`: it cracks, unless it does already.
    pub fn step(&mut self, cell: Cell, now: u64) {
        if !self.cracking.iter().any(|(other, ..)| *other == cell) {
            self.cracking.push((cell, now, None));
        }
    }

    /// The block of `cell` is gone at `now`, fallen or broken: if it is the road's, its snow
    /// comes back later.
    pub fn gone(&mut self, cell: Cell, now: u64) {
        self.cracking.retain(|(other, ..)| *other != cell);
        self.holes.retain(|(other, _)| *other != cell);
        if on_road(cell) {
            self.holes.push((cell, now + REGROW_TICKS));
        }
    }

    /// What changes at `now`. The snow does not come back where `taken` says something is (wool,
    /// a player): it waits.
    pub fn tick(&mut self, now: u64, taken: impl Fn(Cell) -> bool) -> Vec<(Cell, Change)> {
        let mut changes = Vec::new();
        let mut fallen = Vec::new();
        for (cell, since, shown) in &mut self.cracking {
            let age = now.saturating_sub(*since);
            if age >= FUSE_TICKS {
                fallen.push(*cell);
                continue;
            }
            let stage = (age * CRACK_BLOCKS.len() as u64 / FUSE_TICKS) as usize;
            if *shown != Some(stage) {
                *shown = Some(stage);
                changes.push((*cell, Change::Cracks(stage)));
            }
        }
        for cell in fallen {
            self.gone(cell, now);
            changes.push((cell, Change::Falls));
        }
        self.holes.retain(|&(cell, at)| {
            if now < at || taken(cell) {
                return true;
            }
            changes.push((cell, Change::Returns));
            false
        });
        changes
    }

    /// Whether `cell` is a hole of the road.
    pub fn is_hole(&self, cell: Cell) -> bool {
        self.holes.iter().any(|(other, _)| *other == cell)
    }

    /// Whether the floor holds at `(x, z)` at the tick `at`, as far as the steps taken until now
    /// say: the road's cells, the gold and the front edge of the bases; nothing aside.
    pub fn holds_at(&self, (x, z): (i32, i32), at: u64) -> bool {
        if x.abs() > BASE_NEAR || z.abs() > ROAD_HALF_Z {
            return false;
        }
        let cell = [x, FLOOR_Y, z];
        if !on_road(cell) {
            return true;
        }
        if let Some((_, back)) = self.holes.iter().find(|(other, _)| *other == cell) {
            return at >= *back;
        }
        self.cracking
            .iter()
            .find(|(other, ..)| *other == cell)
            .is_none_or(|(_, since, _)| at < since + FUSE_TICKS)
    }

    /// The quickest way along the road from `from` at `now` to a cell `to` takes, the first cell
    /// `from` itself: a step at a time, straight or aside, or a jump over one or two holes, each
    /// cell holding when a sprint gets there; never through a cell `shut` (a wall on it). Of two
    /// as quick, the one in the lane `lane`.
    pub fn way(
        &self,
        from: (i32, i32),
        now: u64,
        lane: i32,
        to: impl Fn((i32, i32)) -> bool,
        shut: impl Fn((i32, i32)) -> bool,
    ) -> Option<Vec<(i32, i32)>> {
        // a cell reached: where, when, its cost, the one before, and whether it was gone on from
        struct Reached {
            cell: (i32, i32),
            ticks: u64,
            cost: u64,
            before: Option<usize>,
            done: bool,
        }
        let mut reached = vec![Reached {
            cell: from,
            ticks: 0,
            cost: 0,
            before: None,
            done: false,
        }];
        loop {
            let at = (0..reached.len())
                .filter(|&i| !reached[i].done)
                .min_by_key(|&i| reached[i].cost)?;
            reached[at].done = true;
            let Reached {
                cell: (x, z),
                ticks,
                cost,
                ..
            } = reached[at];
            if to((x, z)) {
                let mut way = vec![(x, z)];
                let mut last = at;
                while let Some(before) = reached[last].before {
                    way.push(reached[before].cell);
                    last = before;
                }
                way.reverse();
                return Some(way);
            }
            let steps = [(0, -1), (0, 1)]
                .into_iter()
                .chain([1, 2, 3].into_iter().flat_map(|far| [(far, 0), (-far, 0)]));
            for (dx, dz) in steps {
                let next = (x + dx, z + dz);
                let far = (dx.abs() + dz.abs()) as u64;
                let ticks = ticks + far * STEP_TICKS;
                // it holds when the feet come, and as long as they take to leave it
                if !self.holds_at(next, now + ticks)
                    || !self.holds_at(next, now + ticks + STEP_TICKS)
                    || (1..=dx.abs()).any(|i| shut((x + i * dx.signum(), next.1)))
                    || (dz != 0 && shut(next))
                {
                    continue;
                }
                // a jump is a risk, and another lane than its own a little longer
                let cost = cost
                    + 4 * far * STEP_TICKS
                    + if far > 1 { 4 * STEP_TICKS } else { 0 }
                    + u64::from(next.1 != lane);
                match reached.iter_mut().find(|r| r.cell == next) {
                    Some(known) if known.cost <= cost => {}
                    Some(known) => {
                        (known.ticks, known.cost, known.before) = (ticks, cost, Some(at));
                        known.done = false;
                    }
                    None => reached.push(Reached {
                        cell: next,
                        ticks,
                        cost,
                        before: Some(at),
                        done: false,
                    }),
                }
            }
        }
    }
}

/// The cells the body goes through along `way` (`Road::way`): its own, and those its jumps pass
/// over, where a wall stops it as well.
pub fn passed(way: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut cells: Vec<(i32, i32)> = way.first().copied().into_iter().collect();
    for step in way.windows(2) {
        let [(x, z), (to_x, to_z)] = [step[0], step[1]];
        let far = (to_x - x).abs().max((to_z - z).abs());
        let side = ((to_x - x).signum(), (to_z - z).signum());
        cells.extend((1..=far).map(|i| (x + i * side.0, z + i * side.1)));
    }
    cells
}

/// The ticks a sprint takes from a cell to the next, rounded up.
const STEP_TICKS: u64 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: fn(Cell) -> bool = |_| false;
    const OPEN: fn((i32, i32)) -> bool = |_| false;

    #[test]
    fn the_road_joins_the_bases_around_a_gold_middle_that_never_falls() {
        for x in -BASE_NEAR..=BASE_NEAR {
            for z in -ROAD_HALF_Z..=ROAD_HALF_Z {
                let cell = [x, FLOOR_Y, z];
                let gold = in_zone(keystone(Variant::Footprints), cell);
                let base = x.abs() == BASE_NEAR;
                assert_eq!(on_road(cell), !gold && !base, "{cell:?}");
                assert!(Road::default().holds_at((x, z), 0), "{cell:?}");
            }
        }
        assert!(!on_road([5, FLOOR_Y + 1, 0]) && !on_road([5, FLOOR_Y, ROAD_HALF_Z + 1]));
        // gone, the gold would not be a hole that snow fills
        let mut road = Road::default();
        road.gone([0, FLOOR_Y, 0], 0);
        assert_eq!(road, Road::default());
    }

    #[test]
    fn a_block_stepped_on_cracks_falls_once_and_comes_back_however_often_it_is_trodden() {
        let cell = [5, FLOOR_Y, 0];
        let mut road = Road::default();
        let mut seen = Vec::new();
        for now in 100..100 + FUSE_TICKS + REGROW_TICKS + 1 {
            // trodden at each tick it is there: the first step alone counts
            if now < 100 + FUSE_TICKS {
                road.step(cell, now);
            }
            for (at, change) in road.tick(now, FREE) {
                assert_eq!(at, cell);
                seen.push((now - 100, change));
            }
            let holds = !(FUSE_TICKS..FUSE_TICKS + REGROW_TICKS).contains(&(now - 100));
            assert_eq!(!road.is_hole(cell), holds, "{now}");
        }
        let cracks = seen
            .iter()
            .filter(|(_, change)| matches!(change, Change::Cracks(_)))
            .count();
        assert_eq!(cracks, CRACK_BLOCKS.len(), "each crack once: {seen:?}");
        assert_eq!(seen[0], (0, Change::Cracks(0)), "seen at once");
        assert_eq!(
            seen[cracks..],
            [
                (FUSE_TICKS, Change::Falls),
                (FUSE_TICKS + REGROW_TICKS, Change::Returns),
            ]
        );
        assert_eq!(road, Road::default(), "sound again");
    }

    #[test]
    fn the_snow_waits_to_come_back_while_something_is_in_its_place() {
        let cell = [5, FLOOR_Y, 0];
        let mut road = Road::default();
        road.gone(cell, 0);
        assert!(road.tick(REGROW_TICKS + 50, |at| at == cell).is_empty());
        assert!(road.is_hole(cell));
        assert_eq!(
            road.tick(REGROW_TICKS + 51, FREE),
            [(cell, Change::Returns)]
        );
        // wool laid in a hole falls under the feet, and the snow takes as long again
        road.gone(cell, 1000);
        road.step(cell, 1010);
        let falls = 1010 + FUSE_TICKS;
        assert!(road.tick(falls, FREE).contains(&(cell, Change::Falls)));
        assert!(road.tick(falls + REGROW_TICKS - 1, FREE).is_empty());
        assert_eq!(
            road.tick(falls + REGROW_TICKS, FREE),
            [(cell, Change::Returns)]
        );
        // wool off the road falls, and leaves no hole for snow to fill
        let aside = [5, FLOOR_Y + 2, 4];
        road.step(aside, 0);
        assert_eq!(road.tick(FUSE_TICKS, FREE), [(aside, Change::Falls)]);
        assert_eq!(road, Road::default());
    }

    #[test]
    fn the_feet_crack_what_they_stand_on_and_a_jump_nothing() {
        let top = FLOOR_Y as f32 + 1.0;
        assert_eq!(cells_under([5.5, top, 0.5]), [[5, FLOOR_Y, 0]]);
        let edge = cells_under([6.0, top, 0.5]);
        assert!(edge.contains(&[5, FLOOR_Y, 0]) && edge.contains(&[6, FLOOR_Y, 0]));
        assert!(cells_under([5.5, top + 0.5, 0.5])
            .iter()
            .all(|cell| cell[1] > FLOOR_Y));
        // a body standing on a cell is not in it, one falling through it is
        assert!(!body_in([5.5, top, 0.5], [5, FLOOR_Y, 0]));
        assert!(body_in([5.5, top - 0.8, 0.5], [5, FLOOR_Y, 0]));
        assert!(body_in([5.5, top - 2.0, 0.5], [5, FLOOR_Y, 0]), "its head");
        assert!(!body_in([5.5, top - 4.0, 0.5], [5, FLOOR_Y, 0]), "past it");
    }

    #[test]
    fn a_way_along_the_road_goes_around_a_trail_and_waits_when_there_is_none() {
        let there = |(x, _): (i32, i32)| x == BASE_NEAR;
        let from = (-BASE_NEAR, 0);
        let mut road = Road::default();
        // sound, straight on in its lane, whichever
        for lane in -ROAD_HALF_Z..=ROAD_HALF_Z {
            let way = road.way((-BASE_NEAR, lane), 0, lane, there, OPEN).unwrap();
            assert!(way.iter().all(|&(_, z)| z == lane), "{way:?}");
            assert_eq!(way.len() as i32, 2 * BASE_NEAR + 1);
        }
        // the middle lane trodden: another one, over no hole
        for x in 3..=9 {
            road.gone([x, FLOOR_Y, 0], 0);
        }
        let way = road.way(from, 0, 0, there, OPEN).unwrap();
        for &(x, z) in &way {
            assert!(!road.is_hole([x, FLOOR_Y, z]), "{way:?}");
        }
        // a wall on one of the two left: the other
        let shut = |cell: (i32, i32)| cell == (5, 1);
        let way = road.way(from, 0, 0, there, shut).unwrap();
        assert!(!way.contains(&(5, 1)), "{way:?}");
        // every lane fallen: no way until the snow is back
        for z in [-1, 1] {
            for x in 3..=9 {
                road.gone([x, FLOOR_Y, z], 0);
            }
        }
        assert_eq!(road.way((1, 0), 0, 0, there, OPEN), None);
        assert!(road.way((1, 0), REGROW_TICKS, 0, there, OPEN).is_some());
    }

    #[test]
    fn a_wall_past_a_hole_is_on_the_way_that_jumps_over_both() {
        let mut road = Road::default();
        for z in -ROAD_HALF_Z..=ROAD_HALF_Z {
            road.gone([2, FLOOR_Y, z], 0);
        }
        let there = |(x, _): (i32, i32)| x == BASE_NEAR;
        // whichever cells the jump lands on, the wall at 3 is seen in each lane, then shuts it
        let mut shut: Vec<(i32, i32)> = Vec::new();
        while let Some(way) = road.way((1, 0), 0, 0, there, |cell| shut.contains(&cell)) {
            let wall = passed(&way).into_iter().find(|&(x, _)| x == 3);
            shut.push(wall.expect("the way goes through the wall"));
        }
        assert_eq!(shut.len() as i32, 2 * ROAD_HALF_Z + 1, "{shut:?}");
    }

    #[test]
    fn a_way_does_not_count_on_a_cell_that_falls_before_the_feet_come() {
        let mut road = Road::default();
        for z in -ROAD_HALF_Z..=ROAD_HALF_Z {
            for x in 4..=9 {
                road.step([x, FLOOR_Y, z], 0);
            }
        }
        let there = |(x, _): (i32, i32)| x == BASE_NEAR;
        // at hand it still holds; from the other base it is long gone
        assert!(road.way((7, 0), 0, 0, there, OPEN).is_some());
        assert!(road.way((-BASE_NEAR, 0), 0, 0, there, OPEN).is_none());
    }
}
