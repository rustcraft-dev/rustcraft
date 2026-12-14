//! The bogies drawn: under the block of one, a frame of iron and four wheels that stand on the
//! rails and roll with the car. The mesh of the car leaves their cells out
//! (`vehicles::moving::moving_cells`).

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::prelude::*;
use shared::trains::LIFT;
use shared::vehicles::VehicleId;

use crate::vehicles::moving::rolling;
use crate::world::tracks::{Bars, GAUGE, RAILHEAD};
use crate::world::ClientWorldMap;

/// The radius of a wheel, how wide it is, and how far from the middle its axle is along the car.
const WHEEL: f32 = 0.4;
const WHEEL_WIDTH: f32 = 0.16;
const AXLE: f32 = 0.62;
const IRON: Color = Color::srgb(0.13, 0.13, 0.145);

/// The meshes and the materials of the bogies, made once.
pub struct BogieLooks {
    frame: Handle<Mesh>,
    wheel: Handle<Mesh>,
    spoke: Handle<Mesh>,
    iron: Handle<StandardMaterial>,
    steel: Handle<StandardMaterial>,
}

/// A wheel of a car, a child of its entity.
#[derive(Component, Debug)]
pub struct BogieWheel {
    car: VehicleId,
    centre: Vec3,
    angle: f32,
}

impl BogieWheel {
    fn rotation(&self) -> Quat {
        Quat::from_rotation_x(self.angle)
    }
}

impl BogieLooks {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut frame = Bars::default();
        // a beam outside the wheels on each side, the bolster that bears the car, and its springs
        for side in [-1.0, 1.0] {
            let x = side * (GAUGE / 2.0 + 0.22);
            let end = |z: f32| Vec3::new(x, 0.0, z);
            frame.add(end(-1.0), end(1.0), 0.6, 0.14, 0.22, IRON);
            for z in [-AXLE, AXLE] {
                frame.add(end(z - 0.13), end(z + 0.13), 0.42, 0.2, 0.3, IRON);
            }
            frame.add(end(-0.22), end(0.22), 0.82, 0.2, 0.18, IRON);
        }
        let across = |x: f32, z: f32| Vec3::new(x, 0.0, z);
        frame.add(across(-1.25, 0.0), across(1.25, 0.0), 0.68, 0.5, 0.32, IRON);
        for z in [-AXLE, AXLE] {
            let axle = RAILHEAD - LIFT + WHEEL - 0.05;
            frame.add(across(-1.0, z), across(1.0, z), axle, 0.1, 0.1, IRON);
        }
        let mut material = |base_color, metallic| {
            materials.add(StandardMaterial {
                base_color,
                metallic,
                perceptual_roughness: 0.6,
                ..default()
            })
        };
        Self {
            frame: meshes.add(frame.mesh()),
            wheel: meshes.add(
                Cylinder::new(WHEEL, WHEEL_WIDTH)
                    .mesh()
                    .resolution(16)
                    .build()
                    .rotated_by(Quat::from_rotation_z(FRAC_PI_2)),
            ),
            spoke: meshes.add(Cuboid::new(WHEEL_WIDTH + 0.03, 0.1, 1.5 * WHEEL)),
            // white, for the colours of the frame
            iron: material(Color::WHITE, 0.1),
            steel: material(Color::srgb(0.3, 0.3, 0.32), 0.4),
        }
    }

    /// Draws the bogie at `cell` of the car `car`, whose entity is `root`.
    pub fn spawn(
        &self,
        car: VehicleId,
        cell: IVec3,
        root: Entity,
        commands: &mut Commands,
    ) -> Vec<Entity> {
        let bottom = cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
        let mut spawned = vec![commands
            .spawn((
                Name::new("Bogie"),
                Transform::from_translation(bottom),
                Visibility::Inherited,
                Mesh3d(self.frame.clone()),
                MeshMaterial3d(self.iron.clone()),
                ChildOf(root),
            ))
            .id()];
        for x in [-0.5, 0.5] {
            for z in [-AXLE, AXLE] {
                let centre = bottom + Vec3::new(x * GAUGE, RAILHEAD - LIFT + WHEEL, z);
                let wheel = BogieWheel {
                    car,
                    centre,
                    angle: 0.0,
                };
                spawned.push(
                    commands
                        .spawn((
                            Name::new("Bogie wheel"),
                            wheel,
                            Transform::from_translation(centre),
                            Visibility::Inherited,
                            Mesh3d(self.wheel.clone()),
                            MeshMaterial3d(self.steel.clone()),
                            ChildOf(root),
                            children![(
                                Transform::default(),
                                Visibility::Inherited,
                                Mesh3d(self.spoke.clone()),
                                MeshMaterial3d(self.iron.clone()),
                            )],
                        ))
                        .id(),
                );
            }
        }
        spawned
    }
}

/// Rolls the wheels with the speed of their car.
pub(super) fn roll_wheels(
    time: Res<Time<Real>>,
    world: Res<ClientWorldMap>,
    mut wheels: Query<(&mut BogieWheel, &mut Transform)>,
) {
    for (mut wheel, mut transform) in &mut wheels {
        let Some(car) = world.blocks.vehicles().get(wheel.car) else {
            continue;
        };
        let turning = rolling(car, wheel.centre, Vec3::X, WHEEL);
        if turning != 0.0 {
            wheel.angle = (wheel.angle + turning * time.delta_secs()).rem_euclid(TAU);
            transform.rotation = wheel.rotation();
        }
    }
}
