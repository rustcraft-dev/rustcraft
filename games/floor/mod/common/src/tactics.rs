//! What the bots of Collapse weigh: the snow about them as they read it once a thought (`View`),
//! the dangers of the round (`Danger`), and what they do of it (`choose`): walk on where the
//! snow leaves a way out, stand in the hole of a wall that comes, go down on purpose over sound
//! snow before their floor falls, or leave a shred of snow with the rocket shovel.

use crate::{Ember, Sweep, WALL_GAP, WALL_STEP_TICKS};

/// How far a bot reads the snow about it, in blocks, and the side of what it reads.
pub const SEEN: i32 = 7;
const SIDE: usize = (2 * SEEN + 1) as usize;
/// How far its next cell may be.
const REACH: f32 = 5.5;

/// The floor about a bot: which cells hold for a while.
#[derive(Clone, Debug)]
pub struct View {
    pub here: [i32; 2],
    sound: [[bool; SIDE]; SIDE],
    /// The number of its patch of sound snow each cell is in, and the size of each patch.
    patch: [[usize; SIDE]; SIDE],
    sizes: Vec<usize>,
}

impl View {
    /// What `sound` tells of the cells about `here`.
    pub fn read(here: [i32; 2], mut sound: impl FnMut([i32; 2]) -> bool) -> View {
        let mut view = View {
            here,
            sound: [[false; SIDE]; SIDE],
            patch: [[0; SIDE]; SIDE],
            sizes: vec![0],
        };
        for i in 0..SIDE {
            for j in 0..SIDE {
                view.sound[i][j] = sound(view.cell(i, j));
            }
        }
        for i in 0..SIDE {
            for j in 0..SIDE {
                if view.sound[i][j] && view.patch[i][j] == 0 {
                    view.fill(i, j);
                }
            }
        }
        view
    }

    fn cell(&self, i: usize, j: usize) -> [i32; 2] {
        [
            self.here[0] + i as i32 - SEEN,
            self.here[1] + j as i32 - SEEN,
        ]
    }

    fn index(&self, [x, z]: [i32; 2]) -> Option<(usize, usize)> {
        let at = |v: i32, here: i32| usize::try_from(v - here + SEEN).ok().filter(|&i| i < SIDE);
        Some((at(x, self.here[0])?, at(z, self.here[1])?))
    }

    /// Numbers the patch of the cell `(i, j)`.
    fn fill(&mut self, i: usize, j: usize) {
        let number = self.sizes.len();
        self.sizes.push(0);
        self.patch[i][j] = number;
        let mut open = vec![(i, j)];
        while let Some((i, j)) = open.pop() {
            self.sizes[number] += 1;
            let next = [
                (i.wrapping_sub(1), j),
                (i + 1, j),
                (i, j.wrapping_sub(1)),
                (i, j + 1),
            ];
            for (i, j) in next {
                if i < SIDE && j < SIDE && self.sound[i][j] && self.patch[i][j] == 0 {
                    self.patch[i][j] = number;
                    open.push((i, j));
                }
            }
        }
    }

    pub fn sound(&self, cell: [i32; 2]) -> bool {
        self.index(cell).is_some_and(|(i, j)| self.sound[i][j])
    }

    /// How many sound cells hold together about `cell`, 0 when it is not sound.
    pub fn room(&self, cell: [i32; 2]) -> usize {
        self.index(cell)
            .map_or(0, |(i, j)| self.sizes[self.patch[i][j]])
    }

    /// The snow a bot can still walk to: the largest patch touching the cell it stands on, which
    /// crumbles already.
    pub fn way_out(&self) -> usize {
        (-1..=1)
            .flat_map(|dx| (-1..=1).map(move |dz| [dx, dz]))
            .map(|[dx, dz]| self.room([self.here[0] + dx, self.here[1] + dz]))
            .max()
            .unwrap_or(0)
    }

    fn around(&self, [x, z]: [i32; 2]) -> usize {
        [[1, 0], [-1, 0], [0, 1], [0, -1]]
            .iter()
            .filter(|[dx, dz]| self.sound([x + dx, z + dz]))
            .count()
    }

    fn cells(&self) -> impl Iterator<Item = [i32; 2]> + '_ {
        (0..SIDE).flat_map(move |i| (0..SIDE).map(move |j| self.cell(i, j)))
    }
}

fn far(a: [i32; 2], b: [i32; 2]) -> f32 {
    ((a[0] - b[0]) as f32).hypot((a[1] - b[1]) as f32)
}

/// The dangers of the round on the floor of a bot that it has noticed.
#[derive(Clone, Debug, Default)]
pub struct Danger {
    pub embers: Vec<[i32; 2]>,
    pub sweep: Option<Sweep>,
}

impl Danger {
    /// The embers and the wall over the floor `floor`.
    pub fn on(floor: usize, embers: &[Ember], sweeps: &[Sweep]) -> Danger {
        Danger {
            embers: embers
                .iter()
                .filter(|e| e.floor == floor)
                .map(|e| [e.x, e.z])
                .collect(),
            sweep: sweeps.iter().find(|s| s.floor == floor).copied(),
        }
    }

    /// Whether an ember lands on `cell` or next to it.
    fn burns(&self, cell: [i32; 2]) -> bool {
        self.embers
            .iter()
            .any(|e| (e[0] - cell[0]).abs() <= 2 && (e[1] - cell[1]).abs() <= 2)
    }

    /// The rows the wall has yet to cross before `z`; none past it, or without one.
    fn rows(&self, z: i32) -> Option<i32> {
        self.sweep
            .map(|s| (z - s.z) * s.dir)
            .filter(|&rows| rows >= 0)
    }

    /// Whether it is time to move, whatever the bot was doing.
    pub fn presses(&self, here: [i32; 2]) -> bool {
        let wall = self
            .rows(here[1])
            .is_some_and(|rows| rows <= 12 && !self.sweep.is_some_and(|s| s.in_gap(here[0])));
        wall || self.burns(here)
    }

    /// What a cell costs by the wall that comes: how far it is from its hole, the more the
    /// nearer the wall.
    fn wall_cost(&self, [x, z]: [i32; 2]) -> f32 {
        let (Some(sweep), Some(rows)) = (self.sweep, self.rows(z)) else {
            return 0.0;
        };
        let off = (x - (sweep.gap + WALL_GAP / 2)).abs() as f32;
        // the blocks it can still walk across before the wall: past that, nothing helps
        let left = (rows as u64 * WALL_STEP_TICKS) as f32 * 0.2;
        off * 3.0 + if off > left + 1.0 { 10.0 } else { 0.0 }
    }
}

/// The manner of a bot: how much it keeps to the middle, and how much chance weighs against
/// what it sees.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    pub fear: f32,
    pub blur: f32,
}

/// The state of its floor, and what it could do besides walking.
#[derive(Clone, Copy, Debug)]
pub struct Exit<'a> {
    /// The floor under its own, none on the last.
    pub below: Option<&'a View>,
    /// Whether its floor falls soon enough to leave it now.
    pub falling: bool,
    /// Whether it holds a rocket shovel ready.
    pub rocket: bool,
}

/// What a bot does next, on a cell of its floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Walk([i32; 2]),
    /// Walks there and digs the snow under itself, down to the next floor.
    Down([i32; 2]),
    /// Launches itself there.
    Rocket([i32; 2]),
}

/// The snow left to a bot under which it looks for another way than walking.
const CORNERED: usize = 6;
/// The room a landing must have, and how far a launch takes (`rocket`: 11 up and 7 along).
const LANDING: usize = 8;
const LAUNCH: (f32, f32) = (3.0, 6.0);

/// What a bot does next, `chance` drawing a number in `0.0..1.0` for a cell.
pub fn choose(
    view: &View,
    danger: &Danger,
    exit: &Exit,
    manner: Manner,
    mut chance: impl FnMut([i32; 2]) -> f32,
) -> Option<Move> {
    let cornered = view.way_out() < CORNERED;
    if cornered && exit.rocket {
        let launch = view
            .cells()
            .filter(|&c| (LAUNCH.0..=LAUNCH.1).contains(&far(c, view.here)))
            .filter(|&c| view.room(c) >= LANDING && !danger.burns(c))
            .max_by_key(|&c| (view.around(c), view.room(c)));
        if let Some(cell) = launch {
            return Some(Move::Rocket(cell));
        }
    }
    if let Some(below) = exit.below.filter(|_| cornered || exit.falling) {
        // the nearest cell over sound snow, itself or one it can walk to
        let down = view
            .cells()
            .filter(|&c| c == view.here || view.sound(c))
            .filter(|&c| below.room(c) >= LANDING && below.around(c) >= 2)
            .min_by(|&a, &b| far(a, view.here).total_cmp(&far(b, view.here)));
        if let Some(cell) = down {
            return Some(Move::Down(cell));
        }
    }
    let mut best: Option<(f32, [i32; 2])> = None;
    for cell in view.cells() {
        let away = far(cell, view.here);
        if !(2.0..=REACH).contains(&away) || !view.sound(cell) {
            continue;
        }
        let room = view.room(cell).min(30) as f32 / 30.0;
        let edge = (cell[0] as f32).hypot(cell[1] as f32);
        let score = room * 8.0 + view.around(cell) as f32 * 2.0
            - edge * manner.fear
            - danger.wall_cost(cell)
            - if danger.burns(cell) { 12.0 } else { 0.0 }
            + chance(cell) * manner.blur;
        if best.is_none_or(|(most, _)| score > most) {
            best = Some((score, cell));
        }
    }
    best.map(|(_, cell)| Move::Walk(cell))
}

/// The cell a bot digs to trap a player whose feet are at `feet`, looking along `look`: under
/// it, or the next on its way for one that sees ahead.
pub fn trap(feet: [f32; 2], look: [f32; 2], ahead: bool) -> [i32; 2] {
    let length = look[0].hypot(look[1]);
    let lead = if ahead && length > 0.1 {
        1.3 / length
    } else {
        0.0
    };
    [0, 1].map(|i| (feet[i] + look[i] * lead).floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{on_disk_of, FLOORS};

    const CALM: Manner = Manner {
        fear: 0.35,
        blur: 0.0,
    };
    const NO_EXIT: Exit = Exit {
        below: None,
        falling: false,
        rocket: false,
    };

    fn whole(here: [i32; 2]) -> View {
        View::read(here, |[x, z]| on_disk_of(x, z, 8))
    }

    #[test]
    fn it_walks_where_the_snow_leaves_a_way_out() {
        // a shred of three cells on one side, a field on the other
        let shred = [[3, 0], [4, 0], [5, 0]];
        let view = View::read([0, 0], |c| c[0] <= -1 || shred.contains(&c));
        assert!(view.room([-3, 0]) > view.room([4, 0]));
        let Some(Move::Walk(cell)) = choose(&view, &Danger::default(), &NO_EXIT, CALM, |_| 0.0)
        else {
            panic!("no way");
        };
        assert!(cell[0] < 0, "{cell:?}");
    }

    #[test]
    fn it_leaves_the_landing_of_an_ember() {
        let danger = Danger {
            embers: vec![[1, 0]],
            sweep: None,
        };
        assert!(danger.presses([0, 0]) && !danger.presses([6, 6]));
        let Some(Move::Walk(cell)) = choose(&whole([0, 0]), &danger, &NO_EXIT, CALM, |_| 0.0)
        else {
            panic!("no way");
        };
        assert!(!danger.burns(cell), "{cell:?}");
    }

    #[test]
    fn it_reaches_the_hole_of_a_wall_before_it_comes() {
        for gap in -6..=3 {
            let mut sweep = Sweep::new(0, 1, gap, 8);
            let mut me = [0i32, 2];
            for _ in 0..40 {
                let danger = Danger::on(0, &[], &[sweep]);
                if danger.presses(me) {
                    if let Some(Move::Walk(to)) =
                        choose(&whole(me), &danger, &NO_EXIT, CALM, |_| 0.0)
                    {
                        // a step of the wall is a quarter of a second: a block walked
                        let step = [to[0] - me[0], to[1] - me[1]];
                        let axis = usize::from(step[0] == 0);
                        me[axis] += step[axis].signum();
                    }
                }
                sweep.advance();
                let y = FLOORS[0] as f32 + 1.0;
                let feet = [me[0] as f32 + 0.5, y, me[1] as f32 + 0.5];
                assert!(sweep.push(feet).is_none(), "gap {gap}: caught at {me:?}");
            }
        }
    }

    #[test]
    fn it_goes_down_over_sound_snow_only_once_its_floor_goes() {
        let view = whole([0, 0]);
        let below = View::read([0, 0], |c| c[0] >= 3);
        let exit = |falling| Exit {
            below: Some(&below),
            falling,
            rocket: false,
        };
        let go = |falling| choose(&view, &Danger::default(), &exit(falling), CALM, |_| 0.0);
        assert!(matches!(go(false), Some(Move::Walk(_))));
        let Some(Move::Down(cell)) = go(true) else {
            panic!("it stays");
        };
        assert!(below.sound(cell), "{cell:?}");
    }

    #[test]
    fn cornered_with_a_rocket_it_launches_itself_onto_a_field() {
        let view = View::read([0, 0], |c| c[0] >= 4 || c == [0, 1]);
        let exit = Exit {
            rocket: true,
            ..NO_EXIT
        };
        let next = choose(&view, &Danger::default(), &exit, CALM, |_| 0.0);
        let Some(Move::Rocket(cell)) = next else {
            panic!("{next:?}");
        };
        assert!(cell[0] >= 4);
        // on a whole floor it keeps it
        let whole = choose(&whole([0, 0]), &Danger::default(), &exit, CALM, |_| 0.0);
        assert!(matches!(whole, Some(Move::Walk(_))));
    }

    #[test]
    fn a_trap_is_dug_ahead_of_a_runner() {
        assert_eq!(trap([0.5, 0.5], [0.0, 0.0], true), [0, 0]);
        assert_eq!(trap([0.5, 0.5], [1.0, 0.0], true), [1, 0]);
        assert_eq!(trap([0.5, 0.5], [1.0, 0.0], false), [0, 0]);
    }
}
