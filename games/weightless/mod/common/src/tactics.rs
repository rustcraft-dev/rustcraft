//! Whom a bot of the room shoots (`gameplay`): a foe it sees, nothing of the room between them,
//! the nearest first; and a frozen one about to thaw, whom it waits for with its bow drawn. And
//! where it flies with its jetpack: from a post to another, against a wall or beside the cover,
//! and aside when a foe aims at it.

use std::sync::OnceLock;

use crate::{cell, Cell, CENTRE, COVER, DRAW_TICKS, HALF};

/// How much nearer a foe about to thaw seems, in blocks: it comes back weaponless a moment.
const PRESS: f32 = 8.0;

/// A foe as a bot sees it: its middle, and the ticks before it thaws (0: not frozen).
#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub at: [f32; 3],
    pub thaws_in: u64,
}

/// Whether nothing of the room (its cover, its core) stands on the line from `from` to `to`.
pub fn sees(from: [f32; 3], to: [f32; 3]) -> bool {
    let d: [f32; 3] = std::array::from_fn(|k| to[k] - from[k]);
    let length = d.iter().map(|v| v * v).sum::<f32>().sqrt();
    let steps = (length / 0.25).ceil().max(1.0) as i32;
    (0..=steps).all(|i| {
        let t = i as f32 / steps as f32;
        let [x, y, z] = std::array::from_fn(|k| (from[k] + d[k] * t).floor() as i32);
        cell(x, y, z) == Cell::Air
    })
}

/// The index in `foes` of the one a bot at `from` draws at, `press` (0 to 1) being how much it
/// looks for those coming back: none while no foe worth an arrow is in sight.
pub fn prey(from: [f32; 3], foes: &[Foe], press: f32) -> Option<usize> {
    let far = |foe: &Foe| {
        let d: [f32; 3] = std::array::from_fn(|k| foe.at[k] - from[k]);
        let length = d.iter().map(|v| v * v).sum::<f32>().sqrt();
        length - PRESS * press * f32::from(u8::from(foe.thaws_in > 0))
    };
    foes.iter()
        .enumerate()
        .filter(|(_, foe)| foe.thaws_in <= DRAW_TICKS && sees(from, foe.at))
        .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
        .map(|(index, _)| index)
}

/// How far from a wall or from the cover the middle of a bot at its post is.
const OFF: f32 = 1.6;
/// The posts of a wall, each way from its middle.
const ON_WALL: [f32; 5] = [-15.0, -7.5, 0.0, 7.5, 15.0];
/// How near and how far a bot flies in one go, and the posts it thinks of each time: a person
/// does not weigh the whole room.
const HOP: std::ops::RangeInclusive<f32> = 5.0..=18.0;
const THOUGHT_OF: usize = 24;
/// The range a bot likes to shoot from, and how far it goes aside from an arrow.
const LIKED_RANGE: f32 = 13.0;
const ASIDE: f32 = 4.0;
/// How near the line of a foe's look to a bot is, as the cosine of the angle, for it to be
/// aimed at.
const AIMED_COS: f32 = 0.99;

/// The posts of the room: against each of its six walls, and at each side of the cover.
pub fn posts() -> &'static [[f32; 3]] {
    static POSTS: OnceLock<Vec<[f32; 3]>> = OnceLock::new();
    POSTS.get_or_init(|| {
        let mut posts = Vec::new();
        let out = HALF as f32 - OFF;
        for axis in 0..3 {
            for side in [-out, out] {
                for a in ON_WALL {
                    for b in ON_WALL {
                        let mut at = CENTRE;
                        at[axis] += side;
                        at[(axis + 1) % 3] += a;
                        at[(axis + 2) % 3] += b;
                        posts.push(at);
                    }
                }
            }
        }
        for ((low, high), _) in COVER {
            // Braise's, and its mirror
            for (x0, x1) in [(low[0], high[0]), (-1 - high[0], -1 - low[0])] {
                let low = [x0, low[1], low[2]].map(|v| v as f32);
                let high = [x1, high[1], high[2]].map(|v| v as f32 + 1.0);
                for axis in 0..3 {
                    for end in [low[axis] - OFF, high[axis] + OFF] {
                        let mut at: [f32; 3] = std::array::from_fn(|k| (low[k] + high[k]) / 2.0);
                        at[axis] = end;
                        posts.push(at);
                    }
                }
            }
        }
        posts.retain(|&at| corners(at).iter().all(|&c| in_air(c)));
        posts
    })
}

fn in_air(at: [f32; 3]) -> bool {
    let [x, y, z] = at.map(|v| v.floor() as i32);
    crate::inside(x, y, z) && cell(x, y, z) == Cell::Air
}

/// The corners of the box of a player whose middle is at `at`, a little wide.
fn corners([x, y, z]: [f32; 3]) -> [[f32; 3]; 8] {
    std::array::from_fn(|i| {
        let to = |bit: usize, half: f32| if i & bit == 0 { -half } else { half };
        [x + to(1, 0.5), y + to(2, 1.0), z + to(4, 0.5)]
    })
}

/// Whether a player whose middle is at `from` flies straight to `to` without meeting the room.
pub fn flies_straight(from: [f32; 3], to: [f32; 3]) -> bool {
    let way: [f32; 3] = std::array::from_fn(|k| to[k] - from[k]);
    sees(from, to)
        && corners(from)
            .into_iter()
            // against a wall, a corner of the wide box is in it: it leaves with the others
            .filter(|&corner| in_air(corner))
            .all(|corner| sees(corner, std::array::from_fn(|k| corner[k] + way[k])))
}

fn length(d: [f32; 3]) -> f32 {
    d.iter().map(|v| v * v).sum::<f32>().sqrt()
}

/// The post a bot at `from` flies to next, among a few it thinks of (`draw`, from 0 to 1 for the
/// index it is given): one it flies straight to, that sees one of the `foes` at a good range and
/// is hidden from the others, the more so the more careful it is (`caution`, 0 to 1).
pub fn next_post(
    from: [f32; 3],
    foes: &[[f32; 3]],
    caution: f32,
    draw: impl Fn(u64) -> f32,
) -> Option<[f32; 3]> {
    let gap = |a: [f32; 3], b: [f32; 3]| length(std::array::from_fn(|k| a[k] - b[k]));
    let mut near: Vec<(f32, [f32; 3])> = posts()
        .iter()
        .enumerate()
        .filter(|&(_, &post)| HOP.contains(&gap(from, post)))
        .map(|(i, &post)| (draw(i as u64), post))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter()
        .take(THOUGHT_OF)
        .filter(|&(_, post)| flies_straight(from, post))
        .map(|(whim, post)| {
            let seen: Vec<f32> = foes
                .iter()
                .filter(|&&foe| sees(post, foe))
                .map(|&foe| gap(post, foe))
                .collect();
            let range = seen.iter().copied().fold(f32::MAX, f32::min);
            let cost = match seen.len() {
                // from there it would shoot no one
                0 => 20.0,
                n => (range - LIKED_RANGE).abs() + (4.0 + 12.0 * caution) * (n - 1) as f32,
            };
            (cost + 6.0 * whim, post)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, post)| post)
}

/// Whether a foe at `foe` that looks along `look` aims at `at`, and sees it.
pub fn aimed_at(foe: [f32; 3], look: [f32; 3], at: [f32; 3]) -> bool {
    let to: [f32; 3] = std::array::from_fn(|k| at[k] - foe[k]);
    let dot: f32 = (0..3).map(|k| to[k] * look[k]).sum();
    dot >= AIMED_COS * length(to) * length(look) && sees(foe, at)
}

/// Where a bot at `at` slips aside from the arrow of a foe at `foe`: across the line between them,
/// to the side `pick` draws first; none where the room leaves it no way.
pub fn aside(at: [f32; 3], foe: [f32; 3], pick: u64) -> Option<[f32; 3]> {
    let line = std::array::from_fn(|k| foe[k] - at[k]);
    if length(line) < 1e-3 {
        return None;
    }
    let (u, w) = crate::across(crate::unit(line));
    (0..4u64)
        .map(|i| match (pick.wrapping_add(i)) % 4 {
            0 => u,
            1 => w,
            2 => u.map(|v| -v),
            _ => w.map(|v| -v),
        })
        .map(|way| std::array::from_fn(|k| at[k] + way[k] * ASIDE))
        .find(|&to| corners(to).iter().all(|&c| in_air(c)) && flies_straight(at, to))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Beside the core, `dx` along x and `dz` along z from the middle of the room.
    fn at(dx: f32, dz: f32) -> [f32; 3] {
        [CENTRE[0] + dx, CENTRE[1], CENTRE[2] + dz]
    }

    #[test]
    fn a_bot_shoots_no_foe_hidden_behind_the_core() {
        let bot = at(-6.0, 0.0);
        let hidden = Foe {
            at: at(6.0, 0.0),
            thaws_in: 0,
        };
        let seen = Foe {
            at: at(-6.0, HALF as f32 - 2.0),
            thaws_in: 0,
        };
        assert!(!sees(bot, hidden.at) && sees(bot, seen.at));
        assert_eq!(prey(bot, &[hidden], 1.0), None);
        // farther, but in sight
        assert_eq!(prey(bot, &[hidden, seen], 1.0), Some(1));
    }

    #[test]
    fn a_bot_waits_for_a_foe_about_to_thaw_not_for_one_just_frozen() {
        let bot = at(-6.0, 0.0);
        let near = |thaws_in| Foe {
            at: at(-6.0, 8.0),
            thaws_in,
        };
        let free = Foe {
            at: at(-6.0, -6.0),
            thaws_in: 0,
        };
        assert_eq!(prey(bot, &[near(DRAW_TICKS + 1), free], 1.0), Some(1));
        assert_eq!(prey(bot, &[near(DRAW_TICKS), free], 1.0), Some(0));
        // one who does not think of it takes the nearest
        assert_eq!(prey(bot, &[near(DRAW_TICKS), free], 0.0), Some(1));
    }

    /// From a start of either side, and from post to post after it, there is always a way on: a
    /// bot never stays at a wall for want of a post, and no way crosses the room's blocks.
    #[test]
    fn a_bot_goes_from_post_to_post_all_over_the_room() {
        for side in 0..2 {
            let (feet, _) = crate::spawn(side, 0);
            let mut at = [feet[0], feet[1] + crate::PLAYER_HEIGHT / 2.0, feet[2]];
            let foe = [-at[0], at[1], at[2]];
            let mut met: Vec<[f32; 3]> = Vec::new();
            for hop in 0..30u64 {
                let draw = |i: u64| ((i * 7919 + hop * 104_729) % 1000) as f32 / 1000.0;
                let to = next_post(at, &[foe], 0.5, draw).expect("a post to go to");
                assert!(sees(at, to), "{at:?} to {to:?}");
                if !met.contains(&to) {
                    met.push(to);
                }
                at = to;
            }
            assert!(met.len() > 5, "{met:?}");
        }
    }

    /// Between a post one foe sees and one all see, a careful bot prefers the first.
    #[test]
    fn a_careful_bot_shows_itself_to_fewer_foes() {
        let from = at(0.0, -10.0);
        let foes = [at(-14.0, 14.0), at(14.0, 14.0), at(0.0, 16.0)];
        let shown = |caution| -> usize {
            (0..40u64)
                .filter_map(|round| {
                    let draw = |i: u64| ((i * 7919 + round * 104_729) % 1000) as f32 / 1000.0;
                    next_post(from, &foes, caution, draw)
                })
                .map(|post| foes.iter().filter(|&&foe| sees(post, foe)).count())
                .sum()
        };
        assert!(shown(1.0) < shown(0.0), "{} {}", shown(1.0), shown(0.0));
    }

    /// A step aside leaves the line of the arrow by more than a body, whichever side it draws.
    #[test]
    fn a_bot_aimed_at_slips_out_of_the_line() {
        let (me, foe) = (at(-8.0, 0.0), at(-8.0, -14.0));
        let look = std::array::from_fn(|k| me[k] - foe[k]);
        assert!(aimed_at(foe, look, me));
        for pick in 0..4 {
            let to = aside(me, foe, pick).expect("room to slip");
            assert!(!aimed_at(foe, look, to), "{to:?}");
            assert!(!crate::tests::arrow_meets(foe, me, to), "{to:?}");
        }
        // one who looks elsewhere is no danger
        assert!(!aimed_at(foe, [0.0, 1.0, 0.0], me));
    }
}
