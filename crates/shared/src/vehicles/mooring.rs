//! The mooring lines (`docs/rfcs/ship-modules.md`, Harbour): a rope from a cell of a boat, its
//! cleat, to a bollard or a mooring buoy of the world. The server holds the boat by it as by a
//! spring that is slack until the rope is taut, then pulls, damped (`tension`); the client draws
//! it sagging by its slack. A line is part of its vehicle (`Vehicle::moorings`): saved and sent
//! with it.

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};

use super::{Vehicle, VehiclePose};
use crate::world::liquid::surface_height;
use crate::world::{BlockId, ChunkMap};

/// The longest a mooring line is, in blocks: a player makes one fast to a post within this of
/// the boat.
pub const LONGEST: f32 = 24.0;
/// The slack a line is given over the distance it is made fast at, in blocks.
pub const SLACK: f32 = 0.6;
/// How much further than its length a line is pulled before it parts, in blocks: only a boat
/// carried off by more than the water and its engines (a blast, a command) parts its lines.
pub const PARTS_AT: f32 = 10.0;
/// The most lines a vehicle is moored by.
pub const MOST_LINES: usize = 8;
/// How stiff a taut line is, and how much it damps its stretching, for each unit of the mass of
/// its boat: a spring of a period of about a second, a little under critically damped, so that
/// a boat held against a wind or its engines comes to rest on its lines, stretched by a hand's
/// breadth, without bouncing.
const STIFFNESS: f32 = 36.0;
const DAMPING: f32 = 10.0;
/// How far over the water the ring of a buoy's float is, in blocks.
const FLOAT_RING: f32 = 0.45;
/// How far over the foot of a bollard a line is made fast, in blocks.
const BOLLARD_HEAD: f32 = 0.55;
/// How far up a buoy looks for the surface of its water, in blocks.
const SURFACE_REACH: i32 = 12;

/// A mooring line of a vehicle.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Mooring {
    /// The cell of the vehicle's grid the line is made fast to.
    pub cleat: IVec3,
    /// The bollard or the buoy of the world it is made fast to.
    pub post: IVec3,
    /// How long it is, in blocks.
    pub length: f32,
}

/// What using a mooring line did, which its player is told.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// It was made fast to a boat: a post is to come.
    Fast,
    /// It moors the boat to the post.
    Moored,
    /// A line was cast off, and taken back.
    CastOff,
    /// The post is out of the reach of a line from the boat.
    TooFar,
    /// It was used on a post before any boat.
    NoBoat,
    /// The boat has all the lines it takes (`MOST_LINES`).
    Full,
}

impl Note {
    /// The key of its text in the languages.
    pub fn key(self) -> &'static str {
        match self {
            Self::Fast => "hud.mooring.fast",
            Self::Moored => "hud.mooring.moored",
            Self::CastOff => "hud.mooring.cast_off",
            Self::TooFar => "hud.mooring.too_far",
            Self::NoBoat => "hud.mooring.no_boat",
            Self::Full => "hud.mooring.full",
        }
    }

    /// Whether it tells of something refused.
    pub fn refused(self) -> bool {
        matches!(self, Self::TooFar | Self::NoBoat | Self::Full)
    }
}

/// Whether a mooring line is made fast to a block of `id`.
pub fn is_post(id: BlockId) -> bool {
    matches!(id, BlockId::Bollard | BlockId::MooringBuoy)
}

/// Where a line made fast to the cell `cleat` of `vehicle` leaves it: the middle of the top of
/// the cell.
pub fn cleat_point(vehicle: &Vehicle, cleat: IVec3) -> Vec3 {
    cleat_at(&vehicle.pose, cleat)
}

/// `cleat_point` of a vehicle at `pose`.
pub fn cleat_at(pose: &VehiclePose, cleat: IVec3) -> Vec3 {
    pose.to_world(cleat.as_vec3() + Vec3::new(0.5, 1.0, 0.5))
}

/// The top of the water over the buoy at `post`: the height of its surface at rest. The buoy's
/// own cell when no water is over it.
pub fn surface_over(world: &ChunkMap, post: IVec3) -> f32 {
    let watery = |cell: IVec3| world.get_block(cell).is_some_and(|b| b.id.is_watery());
    let mut top = post;
    for _ in 0..SURFACE_REACH {
        if !watery(top + IVec3::Y) {
            break;
        }
        top += IVec3::Y;
    }
    top.y as f32 + surface_height(0)
}

/// Where a line made fast to the post at `post` is held: the head of a bollard, or the ring of
/// the float of a buoy, on the surface over it (as at rest: the client rocks it on the swell).
pub fn post_point(world: &ChunkMap, post: IVec3) -> Vec3 {
    let middle = post.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
    match world.get_block(post).map(|block| block.id) {
        Some(BlockId::MooringBuoy) => middle.with_y(surface_over(world, post) + FLOAT_RING),
        _ => bollard_point(post),
    }
}

/// Where a line made fast to the bollard at `post` is held: its head.
pub fn bollard_point(post: IVec3) -> Vec3 {
    post.as_vec3() + Vec3::new(0.5, BOLLARD_HEAD, 0.5)
}

/// The pull of a line of `length` on its boat of `mass`, at its cleat `cleat` moving at
/// `velocity`, toward its post at `post`: none while the line is slack, then as a spring as
/// stiff as the boat is heavy, damped, which never pushes.
pub fn tension(length: f32, cleat: Vec3, post: Vec3, velocity: Vec3, mass: f32) -> Vec3 {
    let span = post - cleat;
    let distance = span.length();
    let stretch = distance - length;
    if stretch <= 0.0 || distance <= f32::EPSILON {
        return Vec3::ZERO;
    }
    let along = span / distance;
    // how fast the line stretches
    let stretching = -velocity.dot(along);
    let pull = mass * (STIFFNESS * stretch + DAMPING * stretching);
    along * pull.max(0.0)
}

/// How far a line of `length` from `cleat` to `post` hangs in its middle, in blocks: the slack
/// it has over the span, hanging as a parabola of its length.
pub fn sag(length: f32, cleat: Vec3, post: Vec3) -> f32 {
    let span = cleat.distance(post);
    let slack = (length - span).max(0.0);
    (3.0 * span * slack / 8.0).sqrt()
}

/// The point at `t` (0 at the cleat, 1 at the post) of a line hanging `sag` in its middle,
/// `down` being down.
pub fn point_on(cleat: Vec3, post: Vec3, sag: f32, down: Vec3, t: f32) -> Vec3 {
    cleat.lerp(post, t) + down * (sag * 4.0 * t * (1.0 - t))
}

/// The length a line made fast from `cleat` to `post` takes: their distance and some slack;
/// none past `LONGEST`.
pub fn length_for(cleat: Vec3, post: Vec3) -> Option<f32> {
    let distance = cleat.distance(post);
    (distance <= LONGEST).then_some(distance + SLACK)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a slack line that pulls, a taut one that does not pull toward its post,
    /// or a line that pushes the boat away while it springs back.
    #[test]
    fn a_line_pulls_its_boat_toward_its_post_only_once_taut_and_never_pushes() {
        let post = Vec3::new(10.0, 0.0, 0.0);
        let slack = tension(12.0, Vec3::ZERO, post, Vec3::ZERO, 100.0);
        assert_eq!(slack, Vec3::ZERO);
        let taut = tension(8.0, Vec3::ZERO, post, Vec3::ZERO, 100.0);
        assert!(taut.x > 0.0 && taut.y == 0.0 && taut.z == 0.0, "{taut}");
        let more = tension(8.0, Vec3::new(-1.0, 0.0, 0.0), post, Vec3::ZERO, 100.0);
        assert!(more.x > taut.x, "a line stretched further pulls harder");
        let heavier = tension(8.0, Vec3::ZERO, post, Vec3::ZERO, 400.0);
        assert!(heavier.x > taut.x, "a heavier boat is held as firmly");
        // coming back toward the post fast, the damping never turns into a push
        let back = tension(8.0, Vec3::ZERO, post, Vec3::new(50.0, 0.0, 0.0), 100.0);
        assert_eq!(back, Vec3::ZERO);
        let away = tension(8.0, Vec3::ZERO, post, Vec3::new(-2.0, 0.0, 0.0), 100.0);
        assert!(away.x > taut.x, "a line stretching is damped");
    }

    /// The bug caught: a taut line drawn hanging, or a slack one drawn straight.
    #[test]
    fn a_slack_line_hangs_and_a_taut_one_runs_straight() {
        let (cleat, post) = (Vec3::ZERO, Vec3::new(6.0, 0.0, 0.0));
        assert_eq!(sag(6.0, cleat, post), 0.0);
        assert_eq!(sag(4.0, cleat, post), 0.0);
        let hangs = sag(7.0, cleat, post);
        assert!(hangs > 0.0);
        assert!(sag(9.0, cleat, post) > hangs);
        let middle = point_on(cleat, post, hangs, Vec3::NEG_Y, 0.5);
        assert!(middle.y < 0.0);
        assert_eq!(point_on(cleat, post, hangs, Vec3::NEG_Y, 0.0), cleat);
        assert_eq!(point_on(cleat, post, hangs, Vec3::NEG_Y, 1.0), post);
    }

    /// The bug caught: a line made fast farther than a line reaches, or with no slack.
    #[test]
    fn a_line_is_made_fast_with_some_slack_within_its_reach_only() {
        let near = length_for(Vec3::ZERO, Vec3::X * 5.0).unwrap();
        assert!(near > 5.0);
        assert!(length_for(Vec3::ZERO, Vec3::X * (LONGEST + 1.0)).is_none());
    }
}
