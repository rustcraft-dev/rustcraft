//! Where a bot dives (`gameplay`'s `bots.rs`): over which spot of the next stratum it steers its
//! fall, and whether a slam from there is safe. A slam goes through every glass under it without
//! stopping (`plunge`), so that a diver looks at the strata past the next one: the better it is,
//! the farther down (`Fall::view`). In a hurry it takes the way that stops it the least and
//! costs the least steering; greedy, it goes for the ember hearts, the rings and the targets on
//! the ledges, which grow the combo.

use crate::{shatter_cells, under_box, Layout, Stratum, Tile, BOTTOM_Y};

/// What a slam ends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// A ledge or the gold of a ring: the diver stands on it.
    Ledge,
    Magma,
    /// Farther than the diver looks, or the bottom.
    Clear,
}

/// Where a slam straight down from `(x, z)`, the feet at height `y`, leads through the next
/// `view` strata: how many floors of glass it breaks, and what it ends on.
pub fn plunge(layout: &Layout, x: f32, y: f32, z: f32, view: usize) -> (u32, End) {
    let columns = under_box([x, y, z]);
    let mut broken = 0;
    let under = layout.strata.iter().filter(|s| (s.y as f32) < y - 0.5);
    for stratum in under.take(view) {
        let tiles: Vec<Tile> = columns.iter().map(|&(x, z)| stratum.tile(x, z)).collect();
        if tiles.contains(&Tile::Magma) {
            return (broken, End::Magma);
        }
        if tiles.iter().any(|tile| !tile.passage()) {
            return (broken, End::Ledge);
        }
        broken += u32::from(tiles.iter().any(|tile| tile.fragile()));
    }
    (broken, End::Clear)
}

/// A diver in the air, as it chooses its way.
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub feet: [f32; 3],
    /// How far across it can still steer before the next stratum, in blocks.
    pub reach: f32,
    /// How many strata down it looks, one at least.
    pub view: usize,
    /// How much it plays for the points rather than for the bottom, 0 to 1.
    pub greed: f32,
}

/// The spot the diver steers to over the next stratum, and why.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub x: f32,
    pub z: f32,
    /// A target of the layout stands there, to slam on.
    pub target: Option<usize>,
}

/// How far across a fall of `drop` blocks begun at `speed` blocks a second lets a diver steer.
pub fn reach(drop: f32, speed: f32) -> f32 {
    const GRAVITY: f32 = 30.0;
    const STEERING: f32 = 4.5;
    let speed = speed.max(0.0);
    let secs = ((speed * speed + 2.0 * GRAVITY * drop.max(0.0)).sqrt() - speed) / GRAVITY;
    0.5 + STEERING * secs
}

/// The ticks a diver takes to see where it goes over a new stratum before it slams: never none,
/// more for a weak one (`skill` from 0 to 1), and never quite the same (`noise`).
pub fn reaction(skill: f32, noise: u64) -> u64 {
    const LEAST: u64 = 4;
    const SLOWER: f32 = 8.0;
    LEAST + (SLOWER * (1.0 - skill.clamp(0.0, 1.0))) as u64 + noise % LEAST
}

/// How much the diver plays for the points: all in a round for points (`score`), hardly in a
/// race, and less and less as the ceiling comes within `gap` blocks of its head. `boldness`
/// (0 to 1) is what it dares.
pub fn greed(score: bool, gap: f32, boldness: f32) -> f32 {
    let wish = if score { 1.0 } else { 0.25 * boldness };
    let safe = 30.0 - 14.0 * boldness;
    wish * ((gap - safe / 2.0) / safe).clamp(0.0, 1.0)
}

/// What the next stratum and those under it are worth to a slam from `(x, z)`.
fn worth(layout: &Layout, next: &Stratum, fall: &Fall, x: f32, z: f32) -> f32 {
    let (broken, end) = plunge(layout, x, fall.feet[1], z, fall.view);
    let speed = broken as f32
        + match end {
            End::Magma => -40.0,
            End::Ledge => -4.0,
            End::Clear => 1.0,
        };
    let embers = shatter_cells(x, z, next.y)
        .iter()
        .filter(|&&[cx, _, cz]| next.tile(cx, cz) == Tile::Ember)
        .count() as f32;
    let ring = layout.rings.iter().any(|&[rx, ry, rz]| {
        let (dx, dz) = (rx as f32 + 0.5 - x, rz as f32 + 0.5 - z);
        ry == next.y && dx.abs() <= 1.1 && dz.abs() <= 1.1
    });
    let prizes = 2.5 * embers + 6.0 * f32::from(u8::from(ring));
    speed + fall.greed * (prizes + broken as f32)
}

/// The way of a diver in `fall` through the next stratum under it; none past the last one.
/// `standing` are the targets not crushed yet, by index of the layout's.
pub fn way(layout: &Layout, fall: &Fall, standing: &[usize]) -> Option<Way> {
    let [x, y, z] = fall.feet;
    let next = layout.strata.iter().find(|s| (s.y as f32) < y - 0.5)?;
    if next.y <= BOTTOM_Y {
        return None;
    }
    // a spot out of reach is hardly better than none: the diver lands on its way there
    let steering = |wx: f32, wz: f32| {
        let far = ((wx - x).powi(2) + (wz - z).powi(2)).sqrt();
        0.3 * far + 6.0 * (far - fall.reach).max(0.0)
    };
    let gaps = Stratum::cells()
        .filter(|&(cx, cz)| {
            [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|&(dx, dz)| {
                crate::inside(cx + dx, cz + dz) && next.tile(cx + dx, cz + dz).passage()
            })
        })
        .map(|(cx, cz)| {
            let (wx, wz) = (cx as f32 + 1.0, cz as f32 + 1.0);
            let way = Way {
                x: wx,
                z: wz,
                target: None,
            };
            (way, worth(layout, next, fall, wx, wz) - steering(wx, wz))
        });
    let targets = standing.iter().filter_map(|&index| {
        let &[tx, ty, tz] = layout.targets.get(index)?;
        let (wx, wz) = (tx as f32 + 0.5, tz as f32 + 0.5);
        let way = Way {
            x: wx,
            z: wz,
            target: Some(index),
        };
        (ty == next.y + 1).then_some((way, 9.0 * fall.greed - 4.0 - steering(wx, wz)))
    });
    gaps.chain(targets)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(way, _)| way)
}

/// Whether a fall straight down from `feet` ends on the magma of the next stratum: time for a
/// gust.
pub fn over_magma(layout: &Layout, [x, y, z]: [f32; 3]) -> bool {
    plunge(layout, x, y, z, 1).1 == End::Magma
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{layout, Kind};

    fn falls(greed: f32) -> impl Iterator<Item = (Layout, Fall)> {
        (0..40).flat_map(move |seed| {
            let layout = layout(seed);
            let tops: Vec<i32> = layout.strata.iter().map(|s| s.y + 7).collect();
            tops.into_iter().map(move |y| {
                let fall = Fall {
                    feet: [0.5, y as f32, 0.5],
                    reach: 30.0,
                    view: 2,
                    greed,
                };
                (layout.clone(), fall)
            })
        })
    }

    /// With time to steer, a diver never picks a spot whose slam ends on the magma of the next
    /// stratum.
    #[test]
    fn a_diver_with_time_to_steer_never_dives_onto_magma() {
        for greed in [0.0, 1.0] {
            for (layout, fall) in falls(greed) {
                let way = way(&layout, &fall, &[]).expect("a way down");
                assert!(!over_magma(&layout, [way.x, fall.feet[1], way.z]));
            }
        }
    }

    /// For points a diver goes for the targets and the rings; in a race it lets the targets be.
    #[test]
    fn points_draw_a_diver_to_the_prizes_and_a_race_does_not() {
        let hunted = |greed: f32| {
            let mut on_targets = 0;
            let mut in_rings = 0;
            for (layout, fall) in falls(greed) {
                let all: Vec<usize> = (0..layout.targets.len()).collect();
                let way = way(&layout, &fall, &all).expect("a way down");
                on_targets += usize::from(way.target.is_some());
                let next = fall.feet[1] as i32 - 7;
                in_rings += usize::from(layout.rings.iter().any(|&[x, y, z]| {
                    y == next && (x as f32 - way.x).abs() < 2.0 && (z as f32 - way.z).abs() < 2.0
                }));
            }
            (on_targets, in_rings)
        };
        let (greedy, racing) = (hunted(1.0), hunted(0.0));
        assert_eq!(racing.0, 0, "a target stops a racer");
        assert!(greedy.0 > 0 && greedy.1 > racing.1, "{greedy:?} {racing:?}");
    }

    /// The points are forgotten once the ceiling is on a diver's heels.
    #[test]
    fn the_ceiling_makes_every_diver_hurry() {
        for boldness in [0.0, 0.5, 1.0] {
            assert_eq!(greed(true, 2.0, boldness), 0.0);
            assert!(greed(true, 80.0, boldness) > greed(false, 80.0, boldness));
        }
    }

    /// A slam goes through floor after floor of glass, and the farther a diver looks the sooner
    /// it sees the magma at the end.
    #[test]
    fn looking_farther_down_finds_the_magma_a_slam_ends_on() {
        let mut layout = Layout::default();
        for (y, tile) in [(100, Tile::Glass(0)), (92, Tile::Magma)] {
            let mut stratum = Stratum::empty(y, Kind::Shatter);
            stratum.rect(-8, -8, 17, 17, tile);
            layout.strata.push(stratum);
        }
        assert_eq!(plunge(&layout, 0.5, 108.0, 0.5, 1), (1, End::Clear));
        assert_eq!(plunge(&layout, 0.5, 108.0, 0.5, 2), (1, End::Magma));
    }

    /// No diver slams the moment it comes over a stratum, and a weak one takes longer than the
    /// best.
    #[test]
    fn a_diver_never_slams_at_once_and_a_weak_one_later() {
        for noise in 0..20 {
            assert!(reaction(1.0, noise) > 0);
            assert!(reaction(0.0, noise) > reaction(1.0, noise));
        }
    }

    /// The nearer the next stratum and the faster the fall, the less a diver can steer.
    #[test]
    fn a_fast_fall_leaves_less_time_to_steer() {
        assert!(reach(10.0, 0.0) > reach(10.0, 20.0));
        assert!(reach(10.0, 10.0) > reach(3.0, 10.0));
    }
}
