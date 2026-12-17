//! The wakes on the sea (`docs/rfcs/living-sea.md`, L3): the boats and the swimmers moving at its
//! surface leave points behind them, each the birth of a ring of foam that widens and fades
//! (`shared::sea::wake`); the newest `WAKE_POINTS` are told to the shaders (`WeatherShading::wakes`),
//! which draw them on the sea.

use std::collections::VecDeque;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::players::Player;
use shared::players::PLAYER_HEIGHT;
use shared::sea::{SEA_SURFACE, WAKE_SECS};
use shared::vehicles::VehicleId;
use shared::world::{ChunkMap, SEA_LEVEL};

use super::SHEET_RADIUS;
use crate::portal::PortalCamera;
use crate::world::ClientWorldMap;

/// The points of the wakes the shaders know at most (`wakes` of `Weather` in `weather.wgsl`).
pub const WAKE_POINTS: usize = 24;

/// A mover leaves a point every this many blocks of its way.
const WAKE_STEP: f32 = 1.0;

/// Slower than this, in blocks a second, a mover leaves no wake; as fast as `FULL_SPEED` and
/// faster, the strongest.
const QUIET_SPEED: f32 = 0.8;
const FULL_SPEED: f32 = 8.0;

/// What leaves a wake.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Mover {
    Player(Entity),
    Vehicle(VehicleId),
}

/// Where a mover passed, when, and as hard as what.
#[derive(Clone, Copy, Debug, PartialEq)]
struct WakePoint {
    at: Vec2,
    born: f64,
    strength: f32,
}

/// The points of the wakes, the oldest first, and where and when each mover at the surface left
/// its last.
#[derive(Resource, Default)]
pub struct Wakes {
    points: VecDeque<WakePoint>,
    last: HashMap<Mover, (Vec2, f64)>,
}

/// How hard a mover at `speed` blocks a second stirs the sea, from 0 to 1.
fn strength_at(speed: f32) -> f32 {
    if speed < QUIET_SPEED {
        return 0.0;
    }
    0.3 + 0.7 * ((speed - QUIET_SPEED) / (FULL_SPEED - QUIET_SPEED)).clamp(0.0, 1.0)
}

impl Wakes {
    /// `mover` is at `at` of the flat land, on the surface of the sea, at `now` seconds: it leaves
    /// a point if it went `WAKE_STEP` since its last, as hard as it went fast.
    fn passing(&mut self, mover: Mover, at: Vec2, now: f64) {
        let Some(&(last, then)) = self.last.get(&mover) else {
            self.last.insert(mover, (at, now));
            return;
        };
        let way = at.distance(last);
        if way < WAKE_STEP {
            return;
        }
        self.last.insert(mover, (at, now));
        let speed = way / (now - then).max(1e-3) as f32;
        let strength = strength_at(speed);
        if strength > 0.0 {
            self.points.push_back(WakePoint {
                at,
                born: now,
                strength,
            });
        }
    }

    /// Forgets the points whose foam is gone at `now`, and those past the newest `WAKE_POINTS`.
    fn forget_old(&mut self, now: f64) {
        while self
            .points
            .front()
            .is_some_and(|point| now - point.born >= WAKE_SECS as f64)
        {
            self.points.pop_front();
        }
        while self.points.len() > WAKE_POINTS {
            self.points.pop_front();
        }
    }

    /// What the shaders are told at `now`: the newest point first, each one's place along x and
    /// z, its age in seconds and its strength, then 0 for no point.
    pub fn shading(&self, now: f64) -> [Vec4; WAKE_POINTS] {
        let mut shading = [Vec4::ZERO; WAKE_POINTS];
        for (slot, point) in shading.iter_mut().zip(self.points.iter().rev()) {
            *slot = Vec4::new(
                point.at.x,
                point.at.y,
                (now - point.born) as f32,
                point.strength,
            );
        }
        shading
    }
}

/// Whether a body from `bottom` up `height` blocks is at the surface of the sea: in the water of
/// a column of the sea, through its surface.
fn at_the_surface(world: &ChunkMap, bottom: Vec3, height: f32) -> bool {
    let sea = IVec3::new(bottom.x.floor() as i32, SEA_LEVEL, bottom.z.floor() as i32);
    world
        .get_block(sea)
        .is_some_and(|block| block.id.is_watery())
        && bottom.y < SEA_SURFACE
        && bottom.y + height > SEA_SURFACE
}

/// How far from the camera the vehicles leave wakes, in blocks: as far as the sheet is drawn.
const WAKE_REACH: f32 = SHEET_RADIUS;

/// How far below its centre of mass a vehicle floating on the sea reaches, and above, in blocks:
/// a boat's hull through the surface.
const HULL_BELOW: f32 = 2.0;
const HULL_ABOVE: f32 = 4.0;

/// Leaves the points of the wakes of the players and the vehicles moving at the surface of the
/// sea, and forgets those whose foam is gone.
pub fn leave_wakes(
    mut wakes: ResMut<Wakes>,
    real: Res<Time<Real>>,
    world: Res<ClientWorldMap>,
    players: Query<(Entity, &Transform), With<Player>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    mut seen: Local<Vec<Mover>>,
) {
    let now = real.elapsed_secs_f64();
    seen.clear();
    for (entity, transform) in &players {
        let mover = Mover::Player(entity);
        // its position is the middle of its body
        let centre = transform.translation;
        let feet = centre - Vec3::Y * (PLAYER_HEIGHT / 2.0);
        if at_the_surface(&world.blocks, feet, PLAYER_HEIGHT) {
            wakes.passing(mover, centre.xz(), now);
            seen.push(mover);
        }
    }
    if let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) {
        for (id, vehicle) in world.blocks.vehicles().near(eye, WAKE_REACH) {
            let mover = Mover::Vehicle(id);
            let centre = vehicle.centre_of_mass();
            let bottom = centre - Vec3::Y * HULL_BELOW;
            if at_the_surface(&world.blocks, bottom, HULL_BELOW + HULL_ABOVE) {
                wakes.passing(mover, centre.xz(), now);
                seen.push(mover);
            }
        }
    }
    // a mover out of the water, or gone, starts a new wake when it is back
    let seen = &*seen;
    wakes.last.retain(|mover, _| seen.contains(mover));
    wakes.forget_old(now);
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::sea::wake;

    /// The foam the shaders would draw at `at` from the points `shading` tells.
    fn foam_at(shading: &[Vec4; WAKE_POINTS], at: Vec2) -> f32 {
        shading
            .iter()
            .filter(|point| point.w > 0.0)
            .map(|point| wake(at.distance(point.xy()), point.z, point.w))
            .fold(0.0, f32::max)
    }

    #[test]
    fn a_swimmer_leaves_a_wake_that_fades_away_once_it_stops() {
        let mut wakes = Wakes::default();
        let swimmer = Mover::Player(Entity::from_raw_u32(7).unwrap());
        // 3 blocks a second along x for 4 seconds, a frame each 1/20 s
        for frame in 0..80 {
            let now = frame as f64 / 20.0;
            wakes.passing(swimmer, Vec2::new(frame as f32 * 0.15, 0.0), now);
            wakes.forget_old(now);
        }
        let behind = Vec2::new(10.0, 0.0);
        let fresh = foam_at(&wakes.shading(4.0), behind);
        assert!(fresh > 0.0);
        // it stops: the foam fades, then is gone
        let later = foam_at(&wakes.shading(5.0), behind);
        assert!(later < fresh, "{fresh} then {later}");
        wakes.forget_old(4.0 + f64::from(WAKE_SECS) + 0.5);
        assert!(wakes.points.is_empty());
        assert_eq!(foam_at(&wakes.shading(9.0), behind), 0.0);
    }

    #[test]
    fn standing_still_or_drifting_leaves_no_wake_and_a_boat_stirs_more_than_a_swimmer() {
        let mut wakes = Wakes::default();
        let floating = Mover::Player(Entity::from_raw_u32(1).unwrap());
        for frame in 0..200 {
            let now = frame as f64 / 20.0;
            wakes.passing(floating, Vec2::new(frame as f32 * 0.01, 0.0), now);
        }
        assert!(wakes.points.is_empty());
        assert!(strength_at(3.0) < strength_at(FULL_SPEED));
        assert_eq!(strength_at(0.0), 0.0);
    }

    #[test]
    fn the_shaders_are_told_the_newest_points_and_no_more() {
        let mut wakes = Wakes::default();
        let boat = Mover::Vehicle(VehicleId(3));
        // faster than the points the shaders know last
        for frame in 0..(4 * WAKE_POINTS) {
            let now = frame as f64 * 0.05;
            wakes.passing(boat, Vec2::new(frame as f32 * 1.5, 0.0), now);
            wakes.forget_old(now);
        }
        assert!(wakes.points.len() <= WAKE_POINTS);
        let now = (4 * WAKE_POINTS) as f64 * 0.05;
        let shading = wakes.shading(now);
        // where the boat is now has foam, where it passed long ago none
        let newest = wakes.points.back().unwrap().at;
        assert!(foam_at(&shading, newest) > 0.0);
        assert!(shading.iter().all(|point| point.z < WAKE_SECS));
    }

    #[test]
    fn the_shaders_hold_as_many_points_as_they_are_told() {
        let weather = include_str!("../rendering/weather.wgsl");
        assert!(weather.contains(&format!("wakes: array<vec4<f32>, {WAKE_POINTS}>,")));
        let chunk = include_str!("../rendering/chunk.wgsl");
        assert!(chunk.contains(&format!("const WAKE_POINTS: u32 = {WAKE_POINTS}u;")));
    }
}
