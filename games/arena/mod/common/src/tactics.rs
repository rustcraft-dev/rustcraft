//! What the bots of The Cage decide: the kit they take, and how they fight with it. A blow throws
//! its target away from the one who strikes, farther at each hit, so a fight is won by standing
//! between the foe and the middle, and lost with one's back to the rim. Pure decisions on what a
//! bot sees, tested natively; the gameplay gives the orders.
//!
//! The points are flat, `[x, z]`, in blocks from the middle of the floor.

use crate::{knock, Kit, DASH, DASH_UP, EMBER_REACH, FROST_REACH, HALF, KITS};

pub type Flat = [f32; 2];

/// The pull of the ground on a player, in blocks a second squared (`shared::players::constants`).
const GRAVITY: f32 = 30.0;
/// How far from its foe a bot goes round it.
const ROUND: f32 = 2.8;
/// The distances an archer keeps: it backs off from nearer than the first, and comes closer from
/// farther than the second.
const ARCHER: (f32, f32) = (5.5, 13.0);

fn minus(a: Flat, b: Flat) -> Flat {
    [a[0] - b[0], a[1] - b[1]]
}

fn length(v: Flat) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

fn unit(v: Flat) -> Flat {
    let l = length(v);
    if l < 1e-3 {
        [0.0, 0.0]
    } else {
        [v[0] / l, v[1] / l]
    }
}

fn along(a: Flat, way: Flat, far: f32) -> Flat {
    [a[0] + way[0] * far, a[1] + way[1] * far]
}

/// How far `at` is from the edge of the floor, along `way` (a unit vector): infinite for none.
pub fn run_out(at: Flat, way: Flat) -> f32 {
    let half = HALF as f32 + 0.5;
    (0..2)
        .filter(|&i| way[i].abs() > 1e-3)
        .map(|i| ((half * way[i].signum() - at[i]) / way[i]).max(0.0))
        .fold(f32::INFINITY, f32::min)
}

/// How far a blow throws a player that took `hits` before it.
pub fn thrown(hits: u32) -> f32 {
    let [push, lift, _] = knock(hits + 1, [1.0, 0.0, 0.0], Some([0.0; 3]));
    push * 2.0 * lift / GRAVITY
}

/// Whether a blow from `foe` may throw the one at `me`, which took `hits`, off the cage.
pub fn in_danger(me: Flat, foe: Flat, hits: u32) -> bool {
    run_out(me, unit(minus(me, foe))) < thrown(hits)
}

/// A dash's length along the floor, and a step more to stop in.
fn dash() -> f32 {
    DASH * 2.0 * DASH_UP / GRAVITY + 1.5
}

/// What a bot in the fight sees of itself and its foe.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub me: Flat,
    pub my_hits: u32,
    pub kit: Kit,
    /// Whether the item of its kit (the frost, the ember, the bow) is recharged.
    pub ready: bool,
    pub foe: Flat,
    pub foe_hits: u32,
    /// How much of the centre another side holds, and whether that foe stands in it (0 without a
    /// centre, under the rules Duel).
    pub their_centre: f32,
    /// How soon it minds losing the centre: the share it lets go.
    pub patience: f32,
    /// Whether it thinks of where it stands before it strikes: a rash or weak one runs straight
    /// at its foe.
    pub places: bool,
}

/// What a bot does in the fight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    /// It goes at its foe and strikes it.
    Strike,
    /// It goes to a point, striking on its way: round its foe, or away from it.
    Go(Flat),
    /// It uses the item of its kit looking at a point.
    Cast(Flat),
    /// It shoots at its foe.
    Shoot,
    /// It goes to the centre, to take it back.
    Contest,
}

/// The next step round `foe` from `me` to the side of the middle: the point a bot wants to strike
/// from, or one on the way there that does not cross the foe. None when it is there already.
pub fn inside(me: Flat, foe: Flat) -> Option<Flat> {
    let to_middle = unit([-foe[0], -foe[1]]);
    let to_me = unit(minus(me, foe));
    if length(foe) < 2.0 || to_middle[0] * to_me[0] + to_middle[1] * to_me[1] > 0.5 {
        return None;
    }
    // a sixth of a turn at a time, the short way round
    let turn = to_me[0] * to_middle[1] - to_me[1] * to_middle[0];
    let (sin, cos) = (std::f32::consts::FRAC_PI_3 * if turn < 0.0 { -1.0 } else { 1.0 }).sin_cos();
    let way = [
        to_me[0] * cos - to_me[1] * sin,
        to_me[0] * sin + to_me[1] * cos,
    ];
    Some(on_floor(along(foe, way, ROUND)))
}

/// `at` brought back a step inside the rim.
fn on_floor(at: Flat) -> Flat {
    let room = HALF as f32 - 0.5;
    at.map(|v| v.clamp(-room, room))
}

/// Where an archer goes from a foe too near: the point of a ring round the middle that is far
/// from the foe without passing by it.
fn apart(me: Flat, foe: Flat) -> Flat {
    let away = unit(minus(me, foe));
    let points = (0..8).map(|i| {
        let (sin, cos) = (std::f32::consts::FRAC_PI_4 * i as f32).sin_cos();
        [cos * 5.5, sin * 5.5]
    });
    let worth = |at: Flat| {
        let way = unit(minus(at, me));
        length(minus(at, foe)) + 3.0 * (way[0] * away[0] + way[1] * away[1])
    };
    points
        .max_by(|&a, &b| worth(a).total_cmp(&worth(b)))
        .unwrap_or([0.0, 0.0])
}

/// What the bot does now.
pub fn choose(view: View) -> Move {
    let View { me, foe, kit, .. } = view;
    let far = length(minus(me, foe));
    let toward = unit(minus(foe, me));
    // the centre about to be lost is the round about to be lost
    if view.their_centre > view.patience {
        return if far < 3.0 {
            Move::Strike
        } else {
            Move::Contest
        };
    }
    // its back to the rim: out of there first
    if far < 5.0 && in_danger(me, foe, view.my_hits) {
        let middle = unit([-me[0], -me[1]]);
        match kit {
            Kit::Ember if view.ready && length(me) > 3.0 => {
                return Move::Cast(along(me, middle, 4.0));
            }
            Kit::Frost if view.ready => return Move::Cast(foe),
            _ => {}
        }
        if let Some(at) = inside(me, foe).filter(|_| view.places) {
            return Move::Go(at);
        }
    }
    match kit {
        Kit::Bow if far < ARCHER.0 => {
            // caught, it draws its dagger
            return if far < 2.5 {
                Move::Strike
            } else {
                Move::Go(apart(me, foe))
            };
        }
        Kit::Bow if far > ARCHER.1 => return Move::Go(along(me, toward, 3.0)),
        Kit::Bow if view.ready => return Move::Shoot,
        // between two arrows it moves round, still out of reach
        Kit::Bow => return Move::Go(on_floor(along(me, [-toward[1], toward[0]], 2.0))),
        // the burst slows a foe that the next blows can throw off
        Kit::Frost
            if view.ready
                && far < FROST_REACH - 1.0
                && run_out(foe, toward) < 2.0 + thrown(view.foe_hits) =>
        {
            return Move::Cast(foe);
        }
        // the dash burns those it starts from, and closes in on those farther, never off the cage
        Kit::Ember
            if view.ready
                && (far < EMBER_REACH - 0.5 || (4.5..9.0).contains(&far))
                && run_out(me, toward) > dash() =>
        {
            return Move::Cast(foe);
        }
        _ => {}
    }
    match inside(me, foe).filter(|_| view.places && far < 6.0) {
        Some(at) => Move::Go(at),
        None => Move::Strike,
    }
}

/// The kit a bot takes for a round: by its taste (`taste`, 0–1 for each of `KITS`), a careful one
/// (`caution`, 0–1) leaning to the shield and the bow, a bold one to the blade and the ember; and
/// seldom the one it has just been put out with (`lost`).
pub fn choose_kit(taste: [f32; 5], caution: f32, lost: Option<Kit>) -> Kit {
    let worth = |i: usize| {
        let bent = match KITS[i] {
            Kit::Blade | Kit::Ember => 0.5 - caution,
            Kit::Bow | Kit::Shield => caution - 0.5,
            Kit::Frost => 0.0,
        };
        let sore = if lost == Some(KITS[i]) { 0.5 } else { 0.0 };
        taste[i] + 0.6 * bent - sore
    };
    let best = (0..KITS.len()).max_by(|&a, &b| worth(a).total_cmp(&worth(b)));
    KITS[best.unwrap_or(0)]
}

/// An arrow at full draw, in blocks a second, and its fall (`shared::players::bow::ARROW_SPEED`,
/// the server's `ARROW_GRAVITY`).
const ARROW_SPEED: f32 = 42.0;
const ARROW_GRAVITY: f32 = 16.0;
/// The ticks a bot holds its bow, a little past the full draw, and those it keeps its aim for
/// once it let go, its hand late.
pub const DRAW_TICKS: u64 = 24;
pub const LOOSE_TICKS: u64 = 8;

/// Where a bot whose eyes are at `eyes` aims at a body centred at `at`: over it by the fall of
/// the arrow, and off it by its hand, `off` (each -1 to 1) across and up, less the better it
/// shoots (`hand`, 0–1). It aims where the foe is, not where it will be: moving dodges.
pub fn aim(eyes: [f32; 3], at: [f32; 3], hand: f32, off: [f32; 2]) -> [f32; 3] {
    let (dx, dz) = (at[0] - eyes[0], at[2] - eyes[2]);
    let far = (dx * dx + dz * dz).sqrt().max(0.1);
    let time = far / ARROW_SPEED;
    let spread = (0.3 + 1.1 * (1.0 - hand.clamp(0.0, 1.0))) * far / 12.0;
    let across = off[0] * spread;
    [
        at[0] - dz / far * across,
        at[1] + 0.5 * ARROW_GRAVITY * time * time + off[1] * 0.6 * spread,
        at[2] + dx / far * across,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(kit: Kit, me: Flat, foe: Flat) -> View {
        View {
            me,
            my_hits: 0,
            kit,
            ready: true,
            foe,
            foe_hits: 0,
            their_centre: 0.0,
            patience: 0.5,
            places: true,
        }
    }

    #[test]
    fn a_fighter_goes_round_its_foe_until_its_blows_throw_it_outward() {
        for foe in [[6.0, 0.0], [-4.0, 5.0], [0.0, -7.0]] {
            // from the rim side of the foe
            let mut me = along(foe, unit(foe), 1.4);
            let mut steps = 0;
            while let Some(next) = inside(me, foe) {
                assert!(
                    length(minus(next, foe)) > 0.9,
                    "it does not walk through its foe"
                );
                me = next;
                steps += 1;
                assert!(steps < 8, "it never gets there: {me:?} of {foe:?}");
            }
            let out = run_out(foe, unit(minus(foe, me)));
            let back = run_out(foe, unit(minus(me, foe)));
            assert!(out < back, "the short way off is ahead of its blows");
        }
    }

    #[test]
    fn a_fighter_minds_the_rim_the_more_it_was_hit() {
        let (me, foe) = ([5.0, 0.0], [3.0, 0.0]);
        assert!(!in_danger(me, foe, 0), "a first blow stays within the rim");
        assert!(in_danger(me, foe, 12));
        assert!(!in_danger([-6.0, 0.0], [-7.0, 0.0], 3), "thrown inward");
        let hurt = View {
            my_hits: 12,
            ..view(Kit::Blade, me, foe)
        };
        assert!(matches!(choose(hurt), Move::Go(_)), "{:?}", choose(hurt));
    }

    #[test]
    fn an_ember_never_dashes_off_the_cage() {
        for x in -8..=8 {
            for z in -8..=8 {
                for foe in [[0.0, 0.0], [7.0, 7.0], [-7.0, 2.0]] {
                    for my_hits in [0, 8] {
                        let me = [x as f32, z as f32];
                        let seen = View {
                            my_hits,
                            ..view(Kit::Ember, me, foe)
                        };
                        if let Move::Cast(at) = choose(seen) {
                            let left = run_out(me, unit(minus(at, me)));
                            assert!(left > DASH * 2.0 * DASH_UP / GRAVITY, "{me:?} {at:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn an_archer_shoots_from_afar_and_leaves_a_foe_who_comes() {
        let far = view(Kit::Bow, [-5.0, 0.0], [4.0, 0.0]);
        assert_eq!(choose(far), Move::Shoot);
        let near = view(Kit::Bow, [0.0, 0.0], [3.5, 0.0]);
        let Move::Go(to) = choose(near) else {
            panic!("{:?}", choose(near));
        };
        assert!(length(minus(to, near.foe)) > ARCHER.0, "{to:?}");
    }

    #[test]
    fn every_kit_leaves_its_fight_for_a_centre_about_to_be_lost() {
        for kit in KITS {
            let lost = View {
                their_centre: 0.8,
                ..view(kit, [7.0, 0.0], [0.0, 0.0])
            };
            assert_eq!(choose(lost), Move::Contest);
        }
    }

    #[test]
    fn every_kit_is_somebody_s_and_a_kit_that_lost_is_left() {
        for (i, &kit) in KITS.iter().enumerate() {
            let mut taste = [0.3; 5];
            taste[i] = 0.7;
            assert_eq!(choose_kit(taste, 0.5, None), kit);
            assert_ne!(choose_kit(taste, 0.5, Some(kit)), kit);
        }
    }
}
