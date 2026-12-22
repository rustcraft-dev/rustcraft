//! What the bots of The Pass decide: who of a side attacks and who defends, what a defender does
//! about a foe who comes, in which lane a bot builds, when it feints with a bridge it will not
//! finish, and where it aims its bow. Pure decisions on what a bot sees, tested natively; the
//! gameplay looks at the world and gives the orders.
//!
//! The distances are in blocks along the corridor. "Our edge" is the front edge of the base of
//! the side that decides, "their edge" that of the other.

use serde::{Deserialize, Serialize};

use crate::{x_of, BASE_NEAR, CORRIDOR_HALF_Z, FLOOR_Y};

/// What a player of a side is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    /// It builds to the other base and runs for its goal.
    #[default]
    Attack,
    /// It keeps the foes off its own base.
    Defend,
}

/// How a member of a side plays (`bot_ai::Temper`), and how far it is from their edge.
#[derive(Clone, Copy, Debug)]
pub struct Mate {
    pub caution: f32,
    pub to_theirs: f32,
}

/// What a side sees of a point.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// Its goals more than the other side's.
    pub lead: i32,
    /// How far from our edge the foe who came the farthest is, 0 or less on our base; none while
    /// all of them are on theirs, or out.
    pub threat: Option<f32>,
    /// The ticks the one who looks has defended without a break.
    pub guarded: u64,
}

/// How long a player defends before it goes for the goal anyway: a foe who waits on its
/// bridge must not hold the game.
pub const GUARD_TICKS: u64 = 12 * 20;

/// The roles of the members `mates` of a side, in their order. One defends only against a foe closer
/// to our goal than it is to theirs, sooner when it leads, and never for long: a side that always
/// kept someone home would shut its goal, and no one would score. Of two and more, only the most
/// careful one does, and a second once they lead by two.
pub fn roles(seen: Seen, mates: &[Mate]) -> Vec<Role> {
    let keepers = match mates.len() {
        0..=2 => 1,
        _ => 1 + usize::from(seen.lead >= 2),
    };
    let mut by_caution: Vec<usize> = (0..mates.len()).collect();
    by_caution.sort_by(|&a, &b| mates[b].caution.total_cmp(&mates[a].caution));
    let mut roles = vec![Role::Attack; mates.len()];
    for &keeper in by_caution.iter().take(keepers) {
        let mate = mates[keeper];
        let bar = 13.0 + 8.0 * mate.caution + 3.0 * seen.lead.clamp(-2, 2) as f32;
        let defends = seen.guarded < GUARD_TICKS
            && seen
                .threat
                .is_some_and(|far| far < bar && far < mate.to_theirs);
        if defends {
            roles[keeper] = Role::Defend;
        }
    }
    roles
}

/// What a defender sees of the foe who comes.
#[derive(Clone, Copy, Debug)]
pub struct Threat {
    /// How far the foe is from our edge, 0 or less on our base, and from the defender.
    pub to_ours: f32,
    pub to_me: f32,
    /// Whether a bridge joins our base in the foe's lane.
    pub joined: bool,
    /// Whether a wall already stands across that lane.
    pub walled: bool,
    pub wool: u32,
    pub lead: i32,
}

/// What a defender does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    /// It goes at the foe with its sword.
    Meet,
    /// It walls the foe's lane at our edge (`wall`).
    Wall,
    /// It breaks the end of the foe's bridge (`cut`).
    Cut,
    /// It waits at our edge, in the foe's lane.
    Watch,
}

/// The wool a wall takes at most, and what a defender keeps for its own bridge.
pub const WALL_WOOL: u32 = 9;
const BRIDGE_WOOL: u32 = 2 * BASE_NEAR as u32;

/// What a defender does about the foe it sees, its bow aside: its sword once it is near; before
/// that it takes the end of the bridge away, or walls the lane when its side
/// leads and it has the wool: the time is with it then.
pub fn guard(seen: Threat) -> Guard {
    if seen.to_ours <= 2.5 || seen.to_me <= 4.0 {
        return Guard::Meet;
    }
    if seen.walled || !seen.joined {
        return Guard::Watch;
    }
    if seen.lead > 0 && seen.wool >= WALL_WOOL + BRIDGE_WOOL {
        Guard::Wall
    } else {
        Guard::Cut
    }
}

/// The cells of a wall across the lane `lane` at the edge of the base of `side`, in the order
/// they are laid: the lane first, then its sides, each column from the floor's height up, two over
/// it, past what a player jumps.
pub fn wall(side: usize, lane: i32) -> Vec<[i32; 3]> {
    [lane, lane - 1, lane + 1]
        .into_iter()
        .filter(|z| z.abs() < CORRIDOR_HALF_Z)
        .flat_map(|z| (0..=2).map(move |up| [x_of(side, BASE_NEAR - 1), FLOOR_Y + up, z]))
        .collect()
}

/// How many cells of a bridge a defender breaks from our edge: more than a running jump.
const CUT_CELLS: i32 = 4;

/// The next cell (x, z) a defender breaks of the bridge in the lane `lane` or beside it: the one
/// nearest the base of `side` first, which its eyes meet first; none once the gap is wide enough.
pub fn cut(side: usize, lane: i32, solid: impl Fn(i32, i32) -> bool) -> Option<(i32, i32)> {
    (1..=CUT_CELLS).find_map(|out| {
        let x = x_of(side, BASE_NEAR - out);
        [lane, lane - 1, lane + 1]
            .into_iter()
            .find(|&z| solid(x, z))
            .map(|z| (x, z))
    })
}

/// The lanes a bot builds in: the middle, where the keystone saves a block, and each side.
pub const LANES: [i32; 3] = [0, -3, 3];

/// A lane as a bot sees it before it builds.
#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub z: i32,
    /// The cells of its bridge to lay, and those a wall stands on.
    pub holes: u32,
    pub walls: u32,
    /// Whether a foe stands in it.
    pub held: bool,
    /// How little the bot feels like it, 0–1: so that two bots, or two tries, differ.
    pub whim: f32,
}

/// The lane a bot builds in: the one that takes the fewest blocks, off the walls and the foes.
pub fn choose_lane(lanes: &[Lane]) -> i32 {
    let cost = |lane: &Lane| {
        lane.holes as f32
            + 3.0 * lane.walls as f32
            + if lane.held { 6.0 } else { 0.0 }
            + 4.0 * lane.whim
    };
    lanes
        .iter()
        .min_by(|a, b| cost(a).total_cmp(&cost(b)))
        .map_or(0, |lane| lane.z)
}

/// The cells of a feint: enough to be believed, few enough to lose.
pub const FEINT_CELLS: usize = 3;

/// The lane a bot feints in before it builds in `lane`, if it does: a foe must be at home to
/// believe it, and the bot must have the wool of both. The better it plays the more often
/// (`roll`, 0–1).
pub fn feint(lane: i32, foe_at_home: bool, wool: u32, skill: f32, roll: f32) -> Option<i32> {
    let enough = wool >= BRIDGE_WOOL + FEINT_CELLS as u32;
    let feints = foe_at_home && enough && roll < 0.1 + 0.35 * skill;
    feints.then_some(if lane > 0 { -3 } else { 3 })
}

/// An arrow at full draw: its speed, in blocks a second, and its fall
/// (`shared::players::bow::ARROW_SPEED`, the server's `ARROW_GRAVITY`).
const ARROW_SPEED: f32 = 42.0;
const ARROW_GRAVITY: f32 = 16.0;
/// The ticks a bot holds its bow, a little past the full draw, and those it keeps its aim for
/// once it let go, its hand late.
pub const DRAW_TICKS: u64 = 24;
pub const LOOSE_TICKS: u64 = 10;
/// How near and how far a bot shoots.
pub const BOW_REACH: std::ops::RangeInclusive<f32> = 6.0..=20.0;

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
    use crate::{can_build, Variant};

    const SEEN: Seen = Seen {
        lead: 0,
        threat: None,
        guarded: 0,
    };

    fn mate(caution: f32, to_theirs: f32) -> Mate {
        Mate { caution, to_theirs }
    }

    #[test]
    fn one_alone_attacks_until_a_foe_is_closer_to_a_goal_than_it_is() {
        let me = [mate(0.5, 20.0)];
        assert_eq!(roles(SEEN, &me), [Role::Attack], "nobody comes");
        let near = Seen {
            threat: Some(5.0),
            ..SEEN
        };
        assert_eq!(roles(near, &me), [Role::Defend]);
        // it is about to score: it goes on
        assert_eq!(roles(near, &[mate(0.5, 2.0)]), [Role::Attack]);
        // and a foe who only waits does not hold it for ever
        let long = Seen {
            guarded: GUARD_TICKS,
            ..near
        };
        assert_eq!(roles(long, &me), [Role::Attack]);
    }

    #[test]
    fn a_side_of_several_keeps_someone_home_only_while_a_foe_comes_and_not_for_ever() {
        for count in 2..=4 {
            for lead in -3..=3 {
                let mates: Vec<Mate> = (0..count).map(|i| mate(i as f32 * 0.2, 20.0)).collect();
                let calm = Seen { lead, ..SEEN };
                let near = Seen {
                    threat: Some(3.0),
                    ..calm
                };
                let long = Seen {
                    guarded: GUARD_TICKS,
                    ..near
                };
                let pressed = roles(near, &mates);
                assert!(pressed.contains(&Role::Attack), "{count} {lead}");
                assert_eq!(pressed[count - 1], Role::Defend, "the most careful");
                // or no one would ever score
                for seen in [calm, long] {
                    assert!(!roles(seen, &mates).contains(&Role::Defend), "{seen:?}");
                }
            }
        }
    }

    #[test]
    fn a_defender_walls_only_when_its_side_leads_and_fights_at_arm_s_length() {
        let seen = Threat {
            to_ours: 5.0,
            to_me: 6.0,
            joined: true,
            walled: false,
            wool: 64,
            lead: 1,
        };
        assert_eq!(guard(seen), Guard::Wall);
        assert_eq!(guard(Threat { lead: 0, ..seen }), Guard::Cut);
        assert_eq!(guard(Threat { wool: 5, ..seen }), Guard::Cut);
        assert_eq!(guard(Threat { to_me: 2.0, ..seen }), Guard::Meet);
    }

    #[test]
    fn a_wall_and_a_feint_stay_where_the_players_build() {
        for side in 0..2 {
            for lane in LANES {
                let wall = wall(side, lane);
                assert!(wall.len() as u32 <= WALL_WOOL);
                for [x, y, z] in wall {
                    assert!(can_build(Variant::Classic, x, y, z), "{x} {y} {z}");
                }
                let other = feint(lane, true, 64, 1.0, 0.0).unwrap();
                assert!(LANES.contains(&other) && other != lane);
            }
        }
        assert_eq!(feint(0, false, 64, 1.0, 0.0), None, "nobody to believe it");
        assert_eq!(feint(0, true, 10, 1.0, 0.0), None, "no wool to lose");
    }

    #[test]
    fn a_cut_goes_from_the_base_out_and_leaves_a_gap_no_jump_crosses() {
        for side in 0..2 {
            let mut bridge: Vec<(i32, i32)> = crate::bridge(1 - side, 0, None);
            let mut last = 0;
            while let Some(at) = cut(side, 0, |x, z| bridge.contains(&(x, z))) {
                let out = BASE_NEAR - crate::u_of(side, at.0);
                assert!(out > last, "farther each time");
                last = out;
                bridge.retain(|&cell| cell != at);
            }
            assert!(last >= 4);
            assert!(!bridge.is_empty(), "it does not take the whole bridge");
        }
    }

    #[test]
    fn a_lane_already_bridged_is_taken_again_unless_it_is_held_or_walled() {
        let lane = |z, holes| Lane {
            z,
            holes,
            walls: 0,
            held: false,
            whim: 0.0,
        };
        let lanes = [lane(0, 12), lane(-3, 1), lane(3, 23)];
        assert_eq!(choose_lane(&lanes), -3);
        let mut lanes = lanes;
        lanes[1].walls = 3;
        lanes[1].held = true;
        assert_eq!(choose_lane(&lanes), 0);
    }

    #[test]
    fn a_steady_hand_hits_what_it_aims_at() {
        // the arrow flown as the server does, in small steps
        let (eyes, body) = ([0.0, 66.0, 0.0], [15.0, 65.0, 4.0]);
        let to = aim(eyes, body, 1.0, [0.0, 0.0]);
        let d: Vec<f32> = (0..3).map(|i| to[i] - eyes[i]).collect();
        let length = d.iter().map(|v| v * v).sum::<f32>().sqrt();
        let mut at = eyes;
        let mut v: Vec<f32> = d.iter().map(|c| c / length * ARROW_SPEED).collect();
        let mut nearest = f32::MAX;
        for _ in 0..1000 {
            v[1] -= ARROW_GRAVITY * 0.001;
            for i in 0..3 {
                at[i] += v[i] * 0.001;
            }
            let off: f32 = (0..3).map(|i| (at[i] - body[i]).powi(2)).sum();
            nearest = nearest.min(off.sqrt());
        }
        assert!(nearest < 0.4, "{nearest}");
    }
}
