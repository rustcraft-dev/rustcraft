//! What the boats' modules share between the server's forces and the client's drawing
//! (`docs/rfcs/ship-modules.md`, Boats): the sea wind that fills the sails, how much a sail
//! draws on each point of sail, and how far an outboard swivels and a rudder swings.

use std::f32::consts::PI;
use std::f64::consts::TAU;

use bevy::math::Vec3;

use crate::world::BlockId;
use crate::DAY_DURATION_IN_TICKS;

/// The most an outboard motor swivels to steer, and a rudder swings, in radians.
pub const OUTBOARD_SWIVEL: f32 = 35.0 * PI / 180.0;
pub const RUDDER_ANGLE: f32 = 30.0 * PI / 180.0;

/// The days the sea wind takes to go round once, about.
const WIND_TURN_DAYS: f64 = 3.0;

/// Whether `id` is the core of a module of the boats.
pub fn is_naval(id: BlockId) -> bool {
    (BlockId::SmallBow.index()..=BlockId::AnchorWinch.index()).contains(&id.index())
}

/// The sea wind at the world time `time` (in ticks of the world, `PlanetClock::at`): where it
/// blows to, a unit across the world's up, and how hard, from 0.5 to 1. It turns slowly, a full
/// turn in a few days, veering and backing on the way; the client and the server find the same.
pub fn sea_wind(time: f64) -> (Vec3, f32) {
    let day = time / DAY_DURATION_IN_TICKS as f64;
    let angle = TAU * day / WIND_TURN_DAYS
        + 0.7 * (TAU * day / 0.9).sin()
        + 0.25 * (TAU * day / 0.27 + 1.3).sin();
    let strength =
        0.75 + 0.15 * (TAU * day / 0.55 + 0.4).sin() + 0.1 * (TAU * day / 0.17 + 2.1).sin();
    (
        Vec3::new(angle.cos() as f32, 0.0, angle.sin() as f32),
        strength as f32,
    )
}

/// How much of its push a sail gives `off` radians off the wind: 0 when the boat goes where the
/// wind blows to, π when it goes right into it. Most on a beam reach, a little less running
/// before it, half close-hauled, and nothing in irons.
pub fn point_of_sail(off: f32) -> f32 {
    // the angle off the wind, in degrees, and the share
    const POINTS: [(f32, f32); 6] = [
        (0.0, 0.8),
        (45.0, 0.9),
        (90.0, 1.0),
        (120.0, 0.8),
        (135.0, 0.5),
        (145.0, 0.0),
    ];
    let degrees = off.abs().to_degrees();
    POINTS
        .windows(2)
        .find(|pair| degrees <= pair[1].0)
        .map_or(0.0, |pair| {
            let ((a, from), (b, to)) = (pair[0], pair[1]);
            from + (to - from) * ((degrees - a) / (b - a)).clamp(0.0, 1.0)
        })
}

/// Which way a part steering at `centre` swings for the same turn: a rudder or an outboard
/// behind the centre of mass `middle` one way, one ahead of it the other, so that both turn the
/// boat where its driver steers.
pub fn steer_sign(centre: Vec3, middle: Vec3, forward: Vec3) -> f32 {
    if (centre - middle).dot(forward) > 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// How far a part swings for `turn`, its `sign` (`steer_sign`) and the most it swings, in radians:
/// about the boat's up, a positive angle taking the thrust of an outboard, and the back edge of a
/// rudder, to the boat's right.
pub fn swing(turn: f32, sign: f32, most: f32) -> f32 {
    turn.clamp(-1.0, 1.0) * sign * most
}

/// The thrust of an outboard swivelled by `angle` (`swing`), `forward` and `right` the boat's.
pub fn swivelled(forward: Vec3, right: Vec3, angle: f32) -> Vec3 {
    forward * angle.cos() - right * angle.sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a wind that a client and the server see apart, or that blows up or down,
    /// or out of its strengths.
    #[test]
    fn the_sea_wind_is_level_bounded_and_turns_all_round() {
        let mut seen = [false; 4];
        for step in 0..2000 {
            let time = step as f64 * 97.0;
            let (to, strength) = sea_wind(time);
            assert_eq!(sea_wind(time), (to, strength));
            assert!((to.length() - 1.0).abs() < 1e-4 && to.y == 0.0, "{to}");
            assert!((0.5..=1.0).contains(&strength), "{strength}");
            let quarter = (to.z.atan2(to.x) / (PI / 2.0)).floor().rem_euclid(4.0) as usize;
            seen[quarter] = true;
        }
        assert_eq!(seen, [true; 4], "it blows every way in time");
    }

    /// The bug caught: a sail that draws into the wind, or best before it.
    #[test]
    fn a_sail_draws_most_on_a_reach_and_nothing_in_irons() {
        let at = |degrees: f32| point_of_sail(degrees.to_radians());
        assert!(at(90.0) > at(0.0) && at(0.0) > at(135.0) && at(135.0) > 0.0);
        assert_eq!(at(160.0), 0.0);
        assert_eq!(at(180.0), 0.0);
        assert_eq!(at(-90.0), at(90.0));
    }
}
