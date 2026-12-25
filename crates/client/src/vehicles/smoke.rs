//! The smoke of the engines (`plumes`), as volumes the pass of the disasters marches through
//! (`world::disasters::volumes`): the cloud a fire rolls over the ground it meets, which stays a
//! while once the ship is gone, and the trail a ship leaves in the air, a line of points that
//! drift, widen and thin out.

use std::collections::VecDeque;

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::vehicles::VehicleId;

use crate::world::disasters::volumes::{MoreVolumes, Volume, PAD_CLOUD, TRAIL};

/// How long the smoke of a trail lasts, in seconds, and how often it gets a point.
const TRAIL_LIFE: f32 = 5.5;
const POINT_EVERY: f32 = 0.75;
/// How fast the smoke leaves the end of the fire, in blocks a second, and how fast it stops.
const THROWN: f32 = 13.0;
const STOPS: f32 = 1.4;
/// How long a cloud over a pad takes to thicken and to thin out, in seconds.
const CLOUD_RISE: f32 = 0.8;
const CLOUD_FALL: f32 = 6.0;
/// How much of the light the smoke stops, per block.
const THICK: f32 = 0.42;
/// The light of the fire on the smoke, and the smoke's own colour.
const LIT: Vec3 = Vec3::new(1.0, 0.36, 0.08);
const PALE: Vec3 = Vec3::new(0.9, 0.885, 0.87);

/// The fire of an engine this frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct Jet {
    pub vehicle: VehicleId,
    /// The way it goes out, in the grid and in the world.
    pub side: IVec3,
    pub out: Vec3,
    pub mouth: Vec3,
    pub radius: f32,
    /// How long its fire is now, and how far the ground is if that stops it.
    pub length: f32,
    pub ground: Option<f32>,
    /// How hard it burns, and how much air there is for its smoke.
    pub throttle: f32,
    pub air: f32,
    /// How much smoke it makes, over that of a fire of ergol.
    pub smoky: f32,
}

/// The fires of the engines this frame.
#[derive(Resource, Default, Debug)]
pub(super) struct Jets(pub Vec<Jet>);

#[derive(Clone, Copy, Debug)]
struct Point {
    at: Vec3,
    velocity: Vec3,
    age: f32,
    width: f32,
    thick: f32,
}

impl Point {
    fn radius(&self) -> f32 {
        self.width * (0.9 + 0.85 * self.age.sqrt())
    }

    fn density(&self) -> f32 {
        let left = (1.0 - self.age / TRAIL_LIFE).max(0.0);
        THICK * self.thick * left * left.sqrt() * self.width / self.radius()
    }
}

#[derive(Default, Debug)]
struct Trail {
    /// The newest first.
    points: VecDeque<Point>,
    since: f32,
}

#[derive(Debug)]
struct Cloud {
    vehicle: VehicleId,
    at: Vec3,
    size: f32,
    age: f32,
    thick: f32,
    lit: f32,
}

/// The smoke there is.
#[derive(Resource, Default)]
pub(super) struct Smoking {
    trails: HashMap<(VehicleId, IVec3), Trail>,
    clouds: Vec<Cloud>,
}

/// Where the fires `jets` are together, how far from there the farthest is, and what they
/// measure across as one, over two.
fn gathered<'a>(
    jets: impl Iterator<Item = &'a Jet> + Clone,
    of: fn(&Jet) -> Vec3,
) -> (Vec3, f32, f32) {
    let area: f32 = jets.clone().map(|jet| jet.radius * jet.radius).sum();
    let sum: Vec3 = jets
        .clone()
        .map(|jet| of(jet) * jet.radius * jet.radius)
        .sum();
    let middle = sum / area.max(1e-3);
    let spread = jets.map(|jet| of(jet).distance(middle)).fold(0.0, f32::max);
    (middle, spread, area.sqrt())
}

pub(super) fn clear_smoke(
    mut more: ResMut<MoreVolumes>,
    mut jets: ResMut<Jets>,
    mut smoking: ResMut<Smoking>,
) {
    more.0.clear();
    jets.0.clear();
    *smoking = default();
}

/// Feeds the smoke with the fires of this frame, and tells the pass its volumes.
pub(super) fn smoke(
    time: Res<Time>,
    jets: Res<Jets>,
    mut smoking: ResMut<Smoking>,
    mut more: ResMut<MoreVolumes>,
) {
    let dt = time.delta_secs();
    let Smoking { trails, clouds } = &mut *smoking;

    for cloud in clouds.iter_mut() {
        cloud.age += dt;
        cloud.lit = (cloud.lit - 2.5 * dt).max(0.0);
        cloud.thick -= dt / CLOUD_FALL;
    }
    let mut ends: HashMap<(VehicleId, IVec3), Vec<&Jet>> = HashMap::default();
    for jet in &jets.0 {
        let Some(reach) = jet.ground else {
            ends.entry((jet.vehicle, jet.side)).or_default().push(jet);
            continue;
        };
        let grounded = jets
            .0
            .iter()
            .filter(|other| other.vehicle == jet.vehicle && other.ground.is_some());
        let foot = |jet: &Jet| jet.mouth + jet.out * jet.ground.unwrap_or(0.0);
        let (at, spread, across) = gathered(grounded, foot);
        // many small fires roll one cloud
        let size = 1.3 * jet.radius.max(0.4 * across + 0.25 * spread);
        let near = clouds.iter_mut().find(|cloud| {
            cloud.vehicle == jet.vehicle && cloud.at.distance(at) < cloud.size * 5.0 + 6.0
        });
        let close = 1.0 - reach / jet.length.max(0.1);
        let cloud = match near {
            Some(cloud) => cloud,
            None => {
                clouds.push(Cloud {
                    vehicle: jet.vehicle,
                    at,
                    size: 0.0,
                    age: 0.0,
                    thick: 0.0,
                    lit: 0.0,
                });
                clouds.last_mut().unwrap()
            }
        };
        if size > cloud.size {
            cloud.size = size;
            cloud.at = at;
        }
        let fed = (dt / CLOUD_FALL) + dt / CLOUD_RISE * (0.3 + jet.throttle) * jet.air;
        cloud.thick = (cloud.thick + fed).min(1.0);
        cloud.lit = cloud.lit.max(jet.throttle * (0.3 + 0.7 * close));
    }
    clouds.retain(|cloud| cloud.thick > 0.0);

    let mut volumes = Vec::new();
    for cloud in clouds.iter() {
        let grown = 1.0 - (-cloud.age / 2.2).exp();
        let radius = cloud.size * (3.6 + 7.4 * grown);
        let height = cloud.size * (1.7 + 2.3 * (1.0 - (-cloud.age / 2.4).exp()));
        volumes.push(Volume {
            base: cloud.at - Vec3::Y * 0.5,
            kind: PAD_CLOUD,
            color: PALE,
            density: THICK * cloud.thick.min(1.0),
            emission: LIT * 2.4,
            height,
            radii: Vec4::new(radius, cloud.size * 3.4, 0.0, cloud.at.x.rem_euclid(17.0)),
            extra: Vec4::new(cloud.age, cloud.lit, 0.0, 0.0),
            bound: Vec4::new(cloud.at.x, cloud.at.z, radius * 1.15, 0.0),
        });
    }

    for trail in trails.values_mut() {
        for point in &mut trail.points {
            point.age += dt;
            point.velocity *= (-STOPS * dt).exp();
            point.at += (point.velocity + Vec3::Y * 0.5) * dt;
        }
        trail.points.retain(|point| point.age < TRAIL_LIFE);
        trail.since += dt;
    }
    for (key, jets) in ends {
        let (end, spread, across) = gathered(jets.iter().copied(), |jet| {
            jet.mouth + jet.out * jet.length * 0.8
        });
        let (out, air) = (jets[0].out, jets[0].air);
        let throttle = jets.iter().map(|jet| jet.throttle).fold(0.0, f32::max);
        let smoky = jets.iter().map(|jet| jet.smoky).fold(0.0, f32::max);
        let head = Point {
            at: end,
            velocity: out * THROWN,
            age: 0.0,
            width: across * 1.15,
            thick: throttle * air * smoky,
        };
        if head.thick < 0.03 {
            continue;
        }
        let trail = trails.entry(key).or_default();
        if trail.points.is_empty() || trail.since >= POINT_EVERY {
            trail.since = 0.0;
            trail.points.push_front(head);
        } else if let Some(first) = trail.points.front() {
            // between fires apart from one another, its head is not in the fire
            let lit = throttle * (1.0 - spread / (2.0 * across)).clamp(0.0, 1.0);
            volumes.extend(length_of_trail(&head, first, lit));
        }
    }
    trails.retain(|_, trail| !trail.points.is_empty());
    for trail in trails.values() {
        let points = trail.points.iter().zip(trail.points.iter().skip(1));
        volumes.extend(points.filter_map(|(newer, older)| length_of_trail(newer, older, 0.0)));
    }
    if !(volumes.is_empty() && more.0.is_empty()) {
        more.0 = volumes;
    }
}

/// The volume between two points of a trail, its newer end lit by the fire as much as `lit`.
fn length_of_trail(newer: &Point, older: &Point, lit: f32) -> Option<Volume> {
    let (from, to) = (newer.radius(), older.radius());
    let along = older.at - newer.at;
    let density = newer.density();
    if along.length() < 0.2 || density < 1e-3 {
        return None;
    }
    let wide = from.max(to);
    let low = newer.at.y.min(older.at.y) - wide;
    let middle = (newer.at + older.at) / 2.0;
    Some(Volume {
        base: Vec3::new(newer.at.x, low, newer.at.z),
        kind: TRAIL,
        color: PALE,
        density,
        emission: LIT,
        height: along.y.abs() + wide * 2.0,
        radii: Vec4::new(from, to, older.density() / density, 0.0),
        extra: along.extend(newer.at.y - low),
        bound: Vec4::new(middle.x, middle.z, along.xz().length() / 2.0 + wide, lit),
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// The bug caught: the cloud of a take-off left behind with its world, drawn again at the
    /// same place of the next one.
    #[test]
    fn the_smoke_of_a_world_left_is_not_in_the_next_one() {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<MoreVolumes>();
        world.init_resource::<Smoking>();
        world.insert_resource(Jets(vec![Jet {
            vehicle: VehicleId(1),
            side: IVec3::NEG_Y,
            out: Vec3::NEG_Y,
            mouth: Vec3::Y * 3.0,
            radius: 1.0,
            length: 8.0,
            ground: Some(3.0),
            throttle: 1.0,
            air: 1.0,
            smoky: 1.0,
        }]));
        let burn = world.register_system(smoke);
        let volumes = |world: &mut World| {
            let mut time = world.resource_mut::<Time>();
            time.advance_by(Duration::from_millis(50));
            world.run_system(burn).unwrap();
            world.resource::<MoreVolumes>().0.len()
        };
        assert_eq!(volumes(&mut world), 1);
        // it stays a while once the fire is out
        world.resource_mut::<Jets>().0.clear();
        assert_eq!(volumes(&mut world), 1);

        let leave = world.register_system(clear_smoke);
        world.run_system(leave).unwrap();
        assert_eq!(volumes(&mut world), 0);
    }
}
