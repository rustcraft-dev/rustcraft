//! The steam of the locomotives: a puff up the chimney at each stroke of the pistons while the
//! throttle is open, with its sound, and wisps of smoke while the fire burns. The chimney is the
//! highest column of blocks of the car, the first from its front.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use rand::Rng;
use shared::trains::CarShape;
use shared::vehicles::{Vehicle, VehicleId};

use super::Trains;
use crate::audio::{PlaySound, Sound};
use crate::camera::CameraController;
use crate::portal::particles::spawn_particle;
use crate::world::ClientWorldMap;

/// How far from the camera a chimney smokes, in blocks.
const SEEN_FROM: f32 = 160.0;
/// The blocks a train goes between two puffs, and the least time between them, in seconds.
const STROKE: f32 = 1.4;
const LEAST: f32 = 0.16;
/// The specks of a puff, and the wisps a second of a fire at rest.
const PUFF: u32 = 9;
const WISPS: f32 = 3.0;

/// What is known of a car with a boiler: the revision it was read at, the top of its chimney, if
/// it has a boiler, and how much of the next puff is ready, from 0 to 1.
#[derive(Default)]
pub struct Chimney {
    revision: Option<u64>,
    top: Option<Vec3>,
    next: f32,
}

fn chimney_of(vehicle: &Vehicle) -> Option<Vec3> {
    CarShape::of(vehicle).filter(|shape| shape.boilers > 0)?;
    let top = vehicle
        .blocks()
        .map(|(cell, _)| cell)
        .min_by_key(|cell| (-cell.y, cell.z, cell.x))?;
    Some(top.as_vec3() + Vec3::new(0.5, 1.0, 0.5))
}

/// Lets the steam and the smoke of the trains out.
#[allow(clippy::too_many_arguments)]
pub(super) fn puff(
    time: Res<Time>,
    trains: Res<Trains>,
    world: Res<ClientWorldMap>,
    camera: Query<&Transform, With<CameraController>>,
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    mut looks: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    mut chimneys: Local<HashMap<VehicleId, Chimney>>,
    mut sounds: MessageWriter<PlaySound>,
) {
    let vehicles = world.blocks.vehicles();
    chimneys.retain(|id, _| vehicles.contains(*id));
    let Ok(camera) = camera.single() else {
        return;
    };
    let (cube, steam) = looks.get_or_insert_with(|| {
        let steam = materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.86, 0.85),
            perceptual_roughness: 1.0,
            ..default()
        });
        (meshes.add(Cuboid::from_length(1.0)), steam)
    });
    let mut rng = rand::thread_rng();
    let secs = time.delta_secs();
    for train in trains
        .0
        .iter()
        .filter(|train| train.fired || train.pressure > 0)
    {
        for (id, _) in &train.cars {
            let Some(vehicle) = vehicles.get(*id) else {
                continue;
            };
            let chimney = chimneys.entry(*id).or_default();
            if chimney.revision != Some(vehicle.revision()) {
                chimney.revision = Some(vehicle.revision());
                chimney.top = chimney_of(vehicle);
            }
            let Some(top) = chimney.top.map(|top| vehicle.pose.to_world(top)) else {
                continue;
            };
            let top = world.blocks.globes().nearest(camera.translation, top);
            if top.distance(camera.translation) > SEEN_FROM {
                continue;
            }
            let up = vehicle.pose.dir_to_world(Vec3::Y);
            let speed = vehicle.velocity.length();
            let pulls = train.notch != 0 && train.pressure > 0 && !train.braking;
            if pulls && speed > 0.1 {
                chimney.next += secs / (STROKE / speed).max(LEAST);
            }
            let mut thrown = |count: u32, size: f32, force: f32| {
                for _ in 0..count {
                    let spread = Vec3::new(rng.gen_range(-1.0..1.0), 0.0, rng.gen_range(-1.0..1.0));
                    commands.queue(spawn_particle(
                        cube.clone(),
                        steam.clone(),
                        top + spread * 0.25,
                        rng.gen_range(1.2..2.4),
                        size * rng.gen_range(0.6..1.2),
                        up * force * rng.gen_range(0.7..1.2)
                            + spread * 0.6
                            + vehicle.velocity * 0.25,
                    ));
                }
            };
            if chimney.next >= 1.0 {
                chimney.next = 0.0;
                thrown(PUFF, 0.75, 4.5);
                sounds.write(PlaySound::at(Sound::TrainChuff, top));
            } else if train.fired && !pulls {
                thrown(u32::from(rand::random::<f32>() < WISPS * secs), 0.4, 1.4);
            }
        }
    }
}
