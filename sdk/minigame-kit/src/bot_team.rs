//! What the bots of a team share beyond each one's memory ([`bot_ai`](crate::bot_ai)): the roles a
//! plan deals them ([`deal_roles`]), a construction laid from a blueprint, a brick at a time, from
//! where a body can stand and see ([`Brick`], [`next_brick`]), the place to stand to lay or to break
//! a block ([`stand_to_lay`], [`stand_to_break`]), where to flee a danger ([`stand_away`]), and a watch
//! over a bot that no longer gets on ([`Watch`]).
//!
//! A game says what its plans and its roles are, and what each cell of the world is to a body
//! ([`Footing`]); nothing here reads the world itself, so all of it is tested natively. The searches
//! are bounded (`most` cells) and meant for the ticks a bot thinks at, not for every tick: a game
//! keeps what they found.

use std::collections::{HashSet, VecDeque};

use rustcraft_modapi::PlayerId;
use serde::{Deserialize, Serialize};

/// A cell of the world.
pub type Cell = [i32; 3];

/// The height of the eyes of a body over its feet, standing.
pub const EYES: f32 = 1.62;
/// How far from its eyes to the middle of a block a bot lays or breaks it: a little within the
/// server's reach (4.5), since it stops short of the middle of the cell it stands in.
pub const REACH: f32 = 4.1;

/// What a cell is to a body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Footing {
    /// Nothing in the way.
    Open,
    /// A block to stand on.
    Solid,
    /// A block too tall to step onto: a fence, a low wall.
    Tall,
}

/// The six ways out of a cell, the one down first.
const SIDES: [Cell; 6] = [
    [0, -1, 0],
    [1, 0, 0],
    [-1, 0, 0],
    [0, 0, 1],
    [0, 0, -1],
    [0, 1, 0],
];

fn add(a: Cell, b: Cell) -> Cell {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn centre(cell: Cell) -> [f32; 3] {
    cell.map(|v| v as f32 + 0.5)
}

fn far(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The eyes of a body standing in the middle of the cell `stand`.
pub fn eyes_at(stand: Cell) -> [f32; 3] {
    [
        stand[0] as f32 + 0.5,
        stand[1] as f32 + EYES,
        stand[2] as f32 + 0.5,
    ]
}

/// The first cell that `blocks` along the segment from `from` to `to`, the cell of `from` left
/// out, with the cell the ray came from; none when the way is free.
pub fn first_hit(
    from: [f32; 3],
    to: [f32; 3],
    mut blocks: impl FnMut(Cell) -> bool,
) -> Option<(Cell, Cell)> {
    let way = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let mut cell = from.map(|v| v.floor() as i32);
    let mut next = [f32::INFINITY; 3];
    let mut every = [f32::INFINITY; 3];
    for axis in 0..3 {
        if way[axis].abs() > 1e-6 {
            every[axis] = 1.0 / way[axis].abs();
            let edge = if way[axis] > 0.0 {
                cell[axis] as f32 + 1.0 - from[axis]
            } else {
                from[axis] - cell[axis] as f32
            };
            next[axis] = edge * every[axis];
        }
    }
    loop {
        let axis = (0..3).min_by(|&a, &b| next[a].total_cmp(&next[b]))?;
        if next[axis] > 1.0 {
            return None;
        }
        let before = cell;
        cell[axis] += way[axis].signum() as i32;
        next[axis] += every[axis];
        if blocks(cell) {
            return Some((cell, before));
        }
    }
}

/// Whether eyes at `eyes` see a face of a block beside the empty cell `cell` to lay a block against,
/// as the server aims a bot: the ray to the middle of that face meets it first.
pub fn sees_to_lay(eyes: [f32; 3], cell: Cell, mut at: impl FnMut(Cell) -> Footing) -> bool {
    SIDES.into_iter().any(|side| {
        let block = add(cell, side);
        if at(block) == Footing::Open {
            return false;
        }
        let face = [0, 1, 2].map(|i| centre(cell)[i] + side[i] as f32 * 0.5);
        // from behind a face, the ray meets another one of its block
        let before: f32 = (0..3).map(|i| (eyes[i] - face[i]) * side[i] as f32).sum();
        if before >= -0.05 {
            return false;
        }
        // a little into the block, for the ray to meet it
        let into = [0, 1, 2].map(|i| face[i] + side[i] as f32 * 0.05);
        first_hit(eyes, into, |c| at(c) != Footing::Open) == Some((block, cell))
    })
}

/// The block that eyes at `eyes` have to break first to reach the block `goal`: `goal` itself once
/// they see it, else the one before it, whose own middle they see. None when that is not settled
/// in a few looks.
pub fn first_to_break(
    eyes: [f32; 3],
    goal: Cell,
    mut at: impl FnMut(Cell) -> Footing,
) -> Option<Cell> {
    let mut target = goal;
    for _ in 0..5 {
        let (hit, _) = first_hit(eyes, centre(target), |c| at(c) != Footing::Open)?;
        if hit == target {
            return Some(target);
        }
        target = hit;
    }
    None
}

/// The cells a body whose feet are in `from` walks to, the nearest first, `most` of them at most: a
/// step up of a block, a drop of three, never across a corner. Each is given to `keep`, which stops
/// the search by saying true: that cell.
pub fn walk(
    from: Cell,
    most: usize,
    mut at: impl FnMut(Cell) -> Footing,
    mut keep: impl FnMut(Cell, &mut dyn FnMut(Cell) -> Footing) -> bool,
) -> Option<Cell> {
    let mut seen = HashSet::from([from]);
    let mut open = VecDeque::from([from]);
    let mut left = most;
    while let Some(feet) = open.pop_front() {
        if keep(feet, &mut at) {
            return Some(feet);
        }
        left = left.checked_sub(1)?;
        for side in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
            let beside = add(feet, side);
            let fits = |at: &mut dyn FnMut(Cell) -> Footing, c: Cell| {
                at(c) == Footing::Open && at(add(c, [0, 1, 0])) == Footing::Open
            };
            let next = if fits(&mut at, beside) {
                // on the level, or down a ledge
                let mut down = beside;
                for _ in 0..3 {
                    if at(add(down, [0, -1, 0])) == Footing::Open {
                        down[1] -= 1;
                    }
                }
                (at(add(down, [0, -1, 0])) == Footing::Solid).then_some(down)
            } else {
                let up = add(beside, [0, 1, 0]);
                let steps = at(beside) == Footing::Solid
                    && at(add(feet, [0, 2, 0])) == Footing::Open
                    && fits(&mut at, up);
                steps.then_some(up)
            };
            if let Some(next) = next.filter(|&next| seen.insert(next)) {
                open.push_back(next);
            }
        }
    }
    None
}

/// Whether a body standing in `stand` is in the cell `cell`.
fn in_body(stand: Cell, cell: Cell) -> bool {
    cell == stand || cell == add(stand, [0, 1, 0])
}

/// The nearest cell to stand in, from the feet in `from`, to lay a block in the empty cell `cell`,
/// out of the cells `avoid` says to keep out of if there is one.
pub fn stand_to_lay(
    from: Cell,
    cell: Cell,
    most: usize,
    mut at: impl FnMut(Cell) -> Footing,
    mut avoid: impl FnMut(Cell) -> bool,
) -> Option<Cell> {
    let mut second = None;
    let fits = |stand: Cell, at: &mut dyn FnMut(Cell) -> Footing| {
        !in_body(stand, cell)
            && far(eyes_at(stand), centre(cell)) <= REACH
            && sees_to_lay(eyes_at(stand), cell, at)
    };
    let first = walk(from, most, &mut at, |stand, at| {
        if !fits(stand, at) {
            return false;
        }
        second = second.or(Some(stand));
        !avoid(stand)
    });
    first.or(second)
}

/// A place to break a block from: where to stand, the blocks to break in order, the last the goal,
/// and what it costs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breach {
    pub stand: Cell,
    pub cost: u32,
}

/// The cheapest place to break the block `goal` from, walking from `from`: the walk (`STEP_COST` a
/// cell across) and what `cost` says each block before it, and itself, takes to break; a block
/// whose cost is none cannot be broken.
pub fn stand_to_break(
    from: Cell,
    goal: Cell,
    most: usize,
    mut at: impl FnMut(Cell) -> Footing,
    mut cost: impl FnMut(Cell) -> Option<u32>,
) -> Option<Breach> {
    let mut best: Option<Breach> = None;
    walk(from, most, &mut at, |stand, at| {
        let eyes = eyes_at(stand);
        if far(eyes, centre(goal)) > REACH {
            return false;
        }
        let steps = ((stand[0] - from[0]).abs() + (stand[2] - from[2]).abs()) as u32;
        let mut total = steps * STEP_COST;
        // each block of the way through, as if the ones before were gone
        let mut gone: Vec<Cell> = Vec::new();
        loop {
            let solid = |c: Cell| at(c) != Footing::Open && !gone.contains(&c);
            let Some(next) = first_to_break(eyes, goal, {
                let mut solid = solid;
                move |c| {
                    if solid(c) {
                        Footing::Solid
                    } else {
                        Footing::Open
                    }
                }
            }) else {
                return false;
            };
            let Some(more) = cost(next) else {
                return false;
            };
            total += more;
            if best.as_ref().is_some_and(|best| best.cost <= total) {
                return false;
            }
            if next == goal {
                break;
            }
            gone.push(next);
            if gone.len() > 8 {
                return false;
            }
        }
        best = Some(Breach { stand, cost: total });
        false
    });
    best
}

/// What a cell walked costs in [`stand_to_break`], in ticks.
pub const STEP_COST: u32 = 5;

/// The nearest cell to stand in, from the feet in `from`, at least `distance` from `danger`; the
/// farthest from it the search met when none is.
pub fn stand_away(
    from: Cell,
    danger: [f32; 3],
    distance: f32,
    most: usize,
    at: impl FnMut(Cell) -> Footing,
) -> Cell {
    let mut best = (0.0, from);
    walk(from, most, at, |stand, _| {
        let away = far(centre(stand), danger);
        if away > best.0 {
            best = (away, stand);
        }
        away >= distance
    })
    .unwrap_or(best.1)
}

/// A block of a construction: its cell, and what it is made of, a number of the game's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Brick {
    pub cell: Cell,
    pub stuff: u8,
}

/// The next brick of `blueprint` to lay, in its order, that `wants` (its cell empty, its stuff in
/// hand, nobody in it...), and where to stand to lay it, from the feet in `from`. The cells still to
/// fill are stood in only when there is no other place. At most `tries` bricks are looked at.
pub fn next_brick(
    blueprint: &[Brick],
    from: Cell,
    most: usize,
    tries: usize,
    mut at: impl FnMut(Cell) -> Footing,
    mut wants: impl FnMut(&Brick) -> bool,
) -> Option<(Brick, Cell)> {
    let left: Vec<Brick> = blueprint
        .iter()
        .copied()
        .filter(|brick| at(brick.cell) == Footing::Open)
        .collect();
    let in_way = |stand: Cell| left.iter().any(|brick| in_body(stand, brick.cell));
    let wanted: Vec<Brick> = left.iter().copied().filter(|brick| wants(brick)).collect();
    wanted.into_iter().take(tries).find_map(|brick| {
        let stand = stand_to_lay(from, brick.cell, most, &mut at, in_way)?;
        Some((brick, stand))
    })
}

/// Deals the roles of `plan`, the first the most needed, to `members`, in their order: a member
/// whose role (`had`) is still one to fill keeps it, so that nobody changes its mind for nothing; the
/// others take what is left. Past the last role, the members take the roles again from the first.
pub fn deal_roles<R: Copy + PartialEq>(
    plan: &[R],
    members: &[PlayerId],
    had: impl Fn(PlayerId) -> Option<R>,
) -> Vec<(PlayerId, R)> {
    if plan.is_empty() {
        return Vec::new();
    }
    let mut left: Vec<R> = plan.iter().copied().cycle().take(members.len()).collect();
    let mut dealt: Vec<(PlayerId, Option<R>)> = members.iter().map(|&m| (m, None)).collect();
    for (member, role) in &mut dealt {
        if let Some(i) = had(*member).and_then(|had| left.iter().position(|&r| r == had)) {
            *role = Some(left.remove(i));
        }
    }
    dealt
        .into_iter()
        .filter_map(|(member, role)| {
            let role = match role {
                Some(role) => role,
                None if left.is_empty() => return None,
                None => left.remove(0),
            };
            Some((member, role))
        })
        .collect()
}

/// A watch over a bot's moves: how long it stayed about the same place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Watch {
    at: [f32; 3],
    since: u64,
}

impl Watch {
    /// How far a body goes for it to be getting on.
    const MOVED: f32 = 1.2;

    /// The ticks the bot, at `at` at the tick `now`, has stayed about there.
    pub fn still(&mut self, at: [f32; 3], now: u64) -> u64 {
        if far(self.at, at) > Self::MOVED || now < self.since {
            *self = Watch { at, since: now };
        }
        now - self.since
    }

    /// Starts the watch again: the bot has a reason to be where it is.
    pub fn rest(&mut self, now: u64) {
        self.since = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor under `y` 0, with the blocks `built`.
    fn world(built: &HashSet<Cell>) -> impl FnMut(Cell) -> Footing + '_ {
        |c| {
            if c[1] < 0 || built.contains(&c) {
                Footing::Solid
            } else {
                Footing::Open
            }
        }
    }

    #[test]
    fn a_ray_stops_at_the_first_block_and_tells_the_cell_before_it() {
        let wall = HashSet::from([[3, 1, 0], [5, 1, 0]]);
        let hit = first_hit([0.5, 1.5, 0.5], [8.5, 1.5, 0.5], |c| wall.contains(&c));
        assert_eq!(hit, Some(([3, 1, 0], [2, 1, 0])));
        assert_eq!(first_hit([0.5, 1.5, 0.5], [2.5, 1.5, 0.5], |_| false), None);
    }

    /// A mound laid brick by brick, each from where a body stands and sees: it is finished, and the
    /// builder is not shut in it.
    #[test]
    fn a_mound_is_laid_whole_and_its_builder_ends_outside() {
        let mut blueprint = Vec::new();
        for far in 0..=2i32 {
            for y in 0..=2 {
                for x in -2i32..=2 {
                    for z in -2i32..=2 {
                        if x.abs() + z.abs() + y == far {
                            let cell = [x, y, z];
                            blueprint.push(Brick { cell, stuff: 0 });
                        }
                    }
                }
            }
        }
        let mut built = HashSet::new();
        let mut feet = [5, 0, 5];
        while built.len() < blueprint.len() {
            let (brick, stand) =
                next_brick(&blueprint, feet, 400, 4, world(&built), |_| true).expect("a brick");
            assert!(!in_body(stand, brick.cell));
            built.insert(brick.cell);
            feet = stand;
        }
        let out = walk(feet, 400, world(&built), |c, _| c == [5, 0, 5]);
        assert_eq!(out, Some([5, 0, 5]));
    }

    #[test]
    fn a_block_behind_a_wall_is_reached_through_the_thinnest_side() {
        // the goal under a shell, one side of which is a block that takes long
        let goal = [0, 0, 0];
        let hard = [1, 0, 0];
        let shell = HashSet::from([goal, hard, [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]]);
        let cost = |c: Cell| Some(if c == hard { 500 } else { 10 });
        let breach = stand_to_break([4, 0, 0], goal, 400, world(&shell), cost).expect("a way in");
        assert!(breach.cost < 500, "round the hard side: {breach:?}");
        let first = first_to_break(eyes_at(breach.stand), goal, world(&shell)).unwrap();
        assert!(first != hard && first != goal);
        // nothing breaks: no way in
        assert_eq!(
            stand_to_break([4, 0, 0], goal, 400, world(&shell), |c| (c == goal)
                .then_some(1)),
            None
        );
    }

    #[test]
    fn a_body_flees_out_of_reach_of_a_danger_and_never_off_a_ledge() {
        let island = |c: Cell| match c {
            [x, y, z] if y < 0 && x.abs() <= 9 && z.abs() <= 9 && y > -3 => Footing::Solid,
            _ => Footing::Open,
        };
        let stand = stand_away([1, 0, 0], [0.5, 0.5, 0.5], 7.0, 600, island);
        assert!(far(centre(stand), [0.5, 0.5, 0.5]) >= 7.0);
        assert_eq!(island(add(stand, [0, -1, 0])), Footing::Solid);
    }

    #[test]
    fn a_member_keeps_its_role_while_the_plan_has_it_and_the_first_roles_are_filled() {
        let plan = ['a', 'b', 'c'];
        let had = |m: PlayerId| (m == 2).then_some('a');
        assert_eq!(deal_roles(&plan, &[1, 2], had), [(1, 'b'), (2, 'a')]);
        // more members than roles: every one has something to do
        let dealt = deal_roles(&plan, &[1, 2, 3, 4, 5], |_| None);
        assert_eq!(dealt.len(), 5);
        assert!(plan.iter().all(|role| dealt.iter().any(|(_, r)| r == role)));
    }

    #[test]
    fn a_watch_tells_how_long_a_body_has_not_got_on() {
        let mut watch = Watch::default();
        assert_eq!(watch.still([50.0, 0.0, 0.0], 100), 0);
        assert_eq!(watch.still([50.4, 0.0, 0.0], 160), 60);
        assert_eq!(watch.still([54.0, 0.0, 0.0], 170), 0);
    }
}
