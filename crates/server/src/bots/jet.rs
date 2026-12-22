//! The jetpack of a bot: where nothing weighs, no way over the ground leads to a goal, so a bot
//! that wears one flies straight at it, by the keys a player holds
//! (`shared::players::space_moves`). It speeds up toward the goal, brakes in time to stop there,
//! and takes back the drift aside on the way.

use bevy::prelude::*;
use shared::players::accessories::AccessoryMove;
use shared::players::constants::{DRIFT_WEIGHT, JETPACK_FUEL_MS, JETPACK_THRUST};
use shared::players::{space_moves, Player};

/// The fastest it flies, in blocks per second: slow enough to turn, as a person who keeps control.
const CRUISE: f32 = 8.0;
/// The part of the jetpack's thrust it counts on to brake: the keys do not always point right
/// against its way.
const BRAKING: f32 = 0.6;
/// The gap between its speed and the one it wants under which it lets go of the keys, in blocks per
/// second.
const SLACK: f32 = 0.7;

/// The keys held, each axis at -1, 0 or 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct JetKeys {
    /// Forward along the look, or back.
    pub ahead: i8,
    /// To the right of the look, or the left.
    pub aside: i8,
    /// Up its gravity (jump), or down (sneak).
    pub up: i8,
}

/// Whether the jetpack of `player` pushes it when it holds the keys in the air: worn and let by
/// the rules, with fuel, where it weighs little.
pub(super) fn flies(player: &Player) -> bool {
    space_moves::weighs_little(player)
        && player.footwork.jet_spent_ms < JETPACK_FUEL_MS
        && player.may(AccessoryMove::Jetpack)
}

/// Whether `player` weighs nothing: no way over the ground is of use to it.
pub(super) fn drifts(player: &Player) -> bool {
    player.weight <= DRIFT_WEIGHT
}

/// The keys that take a player going at `velocity` to `way` from where it is and stop it there,
/// its camera at `camera`, not looking straight up or down, and `up` the up of its gravity.
pub(super) fn keys(velocity: Vec3, way: Vec3, camera: &Transform, up: Vec3) -> JetKeys {
    let far = way.length();
    let speed = (2.0 * BRAKING * JETPACK_THRUST * far).sqrt().min(CRUISE);
    let push = way.normalize_or_zero() * speed - velocity;
    if push.length() < SLACK {
        return JetKeys::default();
    }
    // each key held adds its own whole direction, and they are not square to each other when it
    // looks up or down: of all the keys, those that lead nearest to the push
    let (ahead, aside) = (camera.forward().as_vec3(), camera.right().as_vec3());
    let push = push.normalize();
    let mut best = (0.0, JetKeys::default());
    for a in -1..=1i8 {
        for b in -1..=1i8 {
            for c in -1..=1i8 {
                let led = ahead * f32::from(a) + aside * f32::from(b) + up * f32::from(c);
                let score = led.normalize_or_zero().dot(push);
                if score > best.0 {
                    best = (
                        score,
                        JetKeys {
                            ahead: a,
                            aside: b,
                            up: c,
                        },
                    );
                }
            }
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flies by the keys from rest or a drift, looking wherever it looks.
    #[test]
    fn the_keys_bring_it_to_its_goal_and_stop_it_there() {
        let dt = 1.0 / 60.0;
        for goal in [
            Vec3::new(0.0, 12.0, 0.0),
            Vec3::new(9.0, -5.0, 3.0),
            Vec3::new(-4.0, 0.0, 14.0),
        ] {
            for look in [Vec3::NEG_Z, Vec3::new(1.0, 0.9, 0.2)] {
                for drift in [Vec3::ZERO, Vec3::new(5.0, -3.0, 2.0)] {
                    let camera = Transform::default().looking_to(look, Vec3::Y);
                    let (mut at, mut velocity) = (Vec3::ZERO, drift);
                    for _ in 0..8 * 60 {
                        let held = keys(velocity, goal - at, &camera, Vec3::Y);
                        let way = camera.forward() * f32::from(held.ahead)
                            + camera.right() * f32::from(held.aside)
                            + Vec3::Y * f32::from(held.up);
                        let full = JETPACK_THRUST * dt;
                        velocity += match way.try_normalize() {
                            Some(way) => way * full,
                            // the dampeners
                            None => -velocity.clamp_length_max(full),
                        };
                        at += velocity * dt;
                    }
                    let left = at.distance(goal);
                    assert!(left < 1.0, "{goal} by {look} from {drift}: {left} away");
                    assert!(velocity.length() < 2.0, "still going at {velocity}");
                }
            }
        }
    }
}
