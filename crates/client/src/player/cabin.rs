//! The cabins of the threads, as every client draws them (`shared::players::cabin`): around
//! each player riding a thread, in the frame the camera is in, a cabin of white posts and roof
//! over a graphite floor, an orange band under its roof, its up along the thread. The riders of
//! one cabin share it: one is drawn where their floors meet.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::players::cabin::{CABIN_HEIGHT, CABIN_WIDTH};
use shared::players::Player;

use crate::state::GameState;
use crate::world::solar::SolarSight;

/// A cabin drawn by `draw_cabins`, which keeps as many as there are cabins riding.
#[derive(Component)]
pub struct CabinModel;

/// How thick the floor, the roof and the posts are, and how tall the band, in blocks.
const SLAB: f32 = 0.15;
const POST: f32 = 0.16;
const BAND: f32 = 0.22;
/// How near the floors of two riders are for them to share one cabin, in blocks.
const SHARED: f32 = 1.0;
const WHITE: Color = Color::srgb(0.92, 0.93, 0.95);
const ORANGE: Color = Color::srgb(0.95, 0.45, 0.1);
const GRAPHITE: Color = Color::srgb(0.17, 0.18, 0.2);

/// The middle of the floor of each cabin riding in the frame of the camera, and its turn.
fn cabins(sight: &crate::world::solar::Sight, riders: &[(Vec3, &Player)]) -> Vec<(Vec3, Quat)> {
    let mut cabins: Vec<(Vec3, Quat)> = Vec::new();
    for (drawn, player) in riders {
        let Some(cabin) = player.footwork.cabin.filter(|_| !player.is_dead()) else {
            continue;
        };
        if sight.solar.frame_of(*drawn) != sight.frame {
            continue;
        }
        let Some((floor, turn)) = cabin.pose(&sight.solar, *drawn, player.height, sight.time)
        else {
            continue;
        };
        let floor = *drawn + floor;
        if cabins
            .iter()
            .all(|(other, _)| other.distance(floor) > SHARED)
        {
            cabins.push((floor, turn));
        }
    }
    cabins
}

/// Spawns one cabin, its parts children of it, hidden until placed.
fn spawn_cabin(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let material = |materials: &mut Assets<StandardMaterial>, color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.6,
            ..default()
        })
    };
    let (white, orange, graphite) = (
        material(materials, WHITE),
        material(materials, ORANGE),
        material(materials, GRAPHITE),
    );
    let half = CABIN_WIDTH / 2.0;
    let mut parts = vec![
        (
            Cuboid::new(CABIN_WIDTH, SLAB, CABIN_WIDTH),
            Vec3::Y * (-SLAB / 2.0),
            graphite,
        ),
        (
            Cuboid::new(CABIN_WIDTH, SLAB, CABIN_WIDTH),
            Vec3::Y * (CABIN_HEIGHT + SLAB / 2.0),
            white.clone(),
        ),
        (
            Cuboid::new(CABIN_WIDTH + 0.04, BAND, CABIN_WIDTH + 0.04),
            Vec3::Y * (CABIN_HEIGHT - BAND / 2.0),
            orange,
        ),
    ];
    for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let corner = Vec3::new(
            x * (half - POST / 2.0),
            CABIN_HEIGHT / 2.0,
            z * (half - POST / 2.0),
        );
        parts.push((Cuboid::new(POST, CABIN_HEIGHT, POST), corner, white.clone()));
    }
    commands
        .spawn((
            CabinModel,
            Transform::default(),
            Visibility::Hidden,
            DespawnOnExit(GameState::Game),
        ))
        .with_children(|cabin| {
            for (shape, at, material) in parts {
                cabin.spawn((
                    Mesh3d(meshes.add(shape)),
                    MeshMaterial3d(material),
                    Transform::from_translation(at),
                    NotShadowCaster,
                ));
            }
        });
}

/// Draws a cabin around the riders of each thread: those kept placed again, hidden when unused,
/// one more made at each frame while some are missing.
pub fn draw_cabins(
    mut commands: Commands,
    sight: Res<SolarSight>,
    players: Query<(&Player, &Transform), Without<CabinModel>>,
    mut drawn: Query<(&mut Transform, &mut Visibility), With<CabinModel>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let riders: Vec<(Vec3, &Player)> = players
        .iter()
        .filter(|(player, _)| player.footwork.cabin.is_some())
        .map(|(player, drawn)| (drawn.translation, player))
        .collect();
    let mut wanted = match sight.0.as_ref() {
        Some(sight) if !riders.is_empty() => cabins(sight, &riders),
        _ => Vec::new(),
    };
    for (mut transform, mut visibility) in &mut drawn {
        match wanted.pop() {
            Some((floor, turn)) => {
                *transform = Transform::from_translation(floor).with_rotation(turn);
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
    if wanted.is_empty() {
        return;
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        return;
    };
    spawn_cabin(&mut commands, &mut meshes, &mut materials);
}
