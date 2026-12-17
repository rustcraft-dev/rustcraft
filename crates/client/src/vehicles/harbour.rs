//! The harbour as the client draws it (`docs/rfcs/ship-modules.md`, Harbour): the mooring lines
//! of the boats near the camera, each a rope from its cleat to its post hanging as slack as the
//! server let it (`shared::vehicles::mooring::sag`), taut and straight once the boat leans on it;
//! the floats of the mooring buoys, riding the swell over their blocks (the blocks themselves are
//! drawn as the water they stand in); and the beams of the lighthouse lanterns, which sweep round
//! by night and fade at dawn.
//!
//! The buoys and lanterns near the camera are looked for once a second, through the palettes of
//! the chunks (`Chunk::may_hold`); the ropes are pooled segments, laid again each frame.

use std::f32::consts::{PI, TAU};

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::vehicles::mooring::{cleat_point, point_on, post_point, sag, surface_over};
use shared::world::{global_block_to_chunk_pos, BlockId, ChunkMap};
use shared::CHUNK_SIZE;

use super::sea::SeaNow;
use crate::state::GameState;
use crate::world::rendering::graphics::daylight;
use crate::world::time::{local_clock, ClientTime, LocalHour};
use crate::world::ClientWorldMap;

/// How far from the camera the ropes, floats and beams are drawn, in blocks.
const SEEN_FROM: f32 = 128.0;
/// How often the buoys and lanterns near the camera are looked for, in seconds.
const LOOK_EVERY: f32 = 1.0;
/// How thick a rope is, and how many segments it is drawn with.
const ROPE_THICKNESS: f32 = 0.07;
const ROPE_SEGMENTS: usize = 12;
/// How long a lighthouse beam reaches, in blocks, how wide it opens at its far end, and how long
/// it takes to sweep round once, in seconds.
const BEAM_REACH: f32 = 48.0;
const BEAM_WIDTH: f32 = 5.0;
const SWEEP_SECONDS: f32 = 8.0;
/// The colour of a beam, and how bright it is at its lamp in the dark of night.
const BEAM_COLOR: Color = Color::srgb(1.0, 0.9, 0.65);
const BEAM_STRENGTH: f32 = 0.3;
/// Under this share of darkness the beams are not drawn.
const DARK_ENOUGH: f32 = 0.05;
/// How far below the surface the float of a buoy sits, in blocks, and how much of the swell it
/// rides: a little less than all, as it lags it.
const FLOAT_DRAFT: f32 = 0.15;
const FLOAT_RIDES: f32 = 0.9;

pub fn harbour_plugin(app: &mut App) {
    app.init_resource::<Harbour>()
        .add_systems(
            Update,
            (look_for_posts, float_buoys, sweep_beams, lay_ropes)
                .chain()
                .after(super::pose_vehicles)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(OnExit(GameState::Game), forget_the_harbour);
}

/// What is drawn of the harbour near the camera.
#[derive(Resource, Default)]
struct Harbour {
    /// When the buoys and lanterns were last looked for, in seconds.
    looked_at: Option<f32>,
    /// The float of each buoy near the camera, by its cell.
    floats: HashMap<IVec3, Entity>,
    /// The beams of each lantern near the camera, by its cell.
    beams: HashMap<IVec3, Entity>,
    /// The segments of the ropes, the unused ones hidden.
    segments: Vec<Entity>,
    looks: Option<Looks>,
}

/// The meshes and materials of the harbour.
struct Looks {
    segment: Handle<Mesh>,
    rope: Handle<StandardMaterial>,
    float: Handle<Mesh>,
    band: Handle<Mesh>,
    ring: Handle<Mesh>,
    red: Handle<StandardMaterial>,
    white: Handle<StandardMaterial>,
    iron: Handle<StandardMaterial>,
    beam: Handle<Mesh>,
    light: Handle<StandardMaterial>,
}

impl Looks {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let plain = |color: Color, roughness: f32| StandardMaterial {
            base_color: color,
            perceptual_roughness: roughness,
            ..default()
        };
        Self {
            segment: meshes.add(Cuboid::from_length(1.0)),
            rope: materials.add(plain(Color::srgb(0.62, 0.5, 0.33), 0.95)),
            float: meshes.add(Cylinder::new(0.34, 0.6)),
            band: meshes.add(Cylinder::new(0.36, 0.14)),
            ring: meshes.add(Torus::new(0.06, 0.14)),
            red: materials.add(plain(Color::srgb(0.78, 0.13, 0.1), 0.6)),
            white: materials.add(plain(Color::srgb(0.92, 0.92, 0.88), 0.6)),
            iron: materials.add(StandardMaterial {
                metallic: 0.6,
                ..plain(Color::srgb(0.35, 0.36, 0.38), 0.5)
            }),
            beam: meshes.add(beam_mesh()),
            light: materials.add(StandardMaterial {
                base_color: BEAM_COLOR.with_alpha(0.0),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
        }
    }
}

/// A beam of light: two crossed wedges from a point at the lantern out to `BEAM_REACH` along
/// +X, opening to `BEAM_WIDTH`, with its twin the other way (a lighthouse turns two lamps back to
/// back).
fn beam_mesh() -> Mesh {
    let half = BEAM_WIDTH / 2.0;
    let (mut positions, mut colors) = (Vec::new(), Vec::new());
    // the light is strongest at the lamp and along the middle of the beam, and fades toward its
    // far end and its edges
    let (lamp, middle, edge) = ([1.0; 4], [1.0, 1.0, 1.0, 0.25], [1.0, 1.0, 1.0, 0.0]);
    for side in [1.0, -1.0] {
        let far = Vec3::X * BEAM_REACH * side;
        for across in [Vec3::Z, Vec3::Y] {
            for edge_side in [1.0, -1.0] {
                positions.extend([Vec3::ZERO, far, far + across * half * edge_side]);
                colors.extend([lamp, middle, edge]);
            }
        }
    }
    let count = positions.len();
    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; count])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// The cells holding `id` in the chunks within `reach` of `eye`.
pub(crate) fn cells_of(world: &ChunkMap, id: BlockId, eye: Vec3, reach: f32) -> Vec<IVec3> {
    let size = CHUNK_SIZE;
    let middle = global_block_to_chunk_pos(&eye.floor().as_ivec3());
    let chunks = (reach / size as f32).ceil() as i32;
    let mut found = Vec::new();
    for x in -chunks..=chunks {
        for y in -chunks..=chunks {
            for z in -chunks..=chunks {
                let at = middle + IVec3::new(x, y, z);
                let Some(chunk) = world.chunk(at) else {
                    continue;
                };
                if !chunk.may_hold(|block| block.is_some_and(|block| block.id == id)) {
                    continue;
                }
                found.extend(
                    (chunk.iter())
                        .filter(|(_, block)| block.id == id)
                        .map(|(local, _)| at * size + local)
                        .filter(|cell| cell.as_vec3().distance(eye) <= reach),
                );
            }
        }
    }
    found
}

/// Looks for the buoys and lanterns near the camera once a second: gives each a float or beams,
/// and lets go of those of the ones gone.
fn look_for_posts(
    time: Res<Time<Real>>,
    world: Res<ClientWorldMap>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut harbour: ResMut<Harbour>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let now = time.elapsed_secs();
    if harbour.looked_at.is_some_and(|at| now - at < LOOK_EVERY) {
        return;
    }
    harbour.looked_at = Some(now);
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let buoys = cells_of(&world.blocks, BlockId::MooringBuoy, eye, SEEN_FROM);
    let lanterns = cells_of(&world.blocks, BlockId::LighthouseLantern, eye, SEEN_FROM);
    let Harbour {
        floats,
        beams,
        looks,
        ..
    } = &mut *harbour;
    let looks = looks.get_or_insert_with(|| Looks::new(&mut meshes, &mut materials));
    floats.retain(|cell, entity| {
        let kept = buoys.contains(cell);
        if !kept {
            commands.entity(*entity).despawn();
        }
        kept
    });
    beams.retain(|cell, entity| {
        let kept = lanterns.contains(cell);
        if !kept {
            commands.entity(*entity).despawn();
        }
        kept
    });
    for cell in buoys {
        floats
            .entry(cell)
            .or_insert_with(|| spawn_float(&mut commands, looks));
    }
    for cell in lanterns {
        beams.entry(cell).or_insert_with(|| {
            commands
                .spawn((
                    Name::new("Lighthouse beam"),
                    Mesh3d(looks.beam.clone()),
                    MeshMaterial3d(looks.light.clone()),
                    Transform::from_translation(cell.as_vec3() + Vec3::splat(0.5)),
                    Visibility::Hidden,
                    NotShadowCaster,
                    NotShadowReceiver,
                    DespawnOnExit(GameState::Game),
                ))
                .id()
        });
    }
}

/// The float of a buoy: a red body banded with white, an iron ring on top for the lines.
fn spawn_float(commands: &mut Commands, looks: &Looks) -> Entity {
    commands
        .spawn((
            Name::new("Buoy float"),
            Mesh3d(looks.float.clone()),
            MeshMaterial3d(looks.red.clone()),
            Transform::default(),
            Visibility::default(),
            DespawnOnExit(GameState::Game),
        ))
        .with_children(|float| {
            float.spawn((
                Mesh3d(looks.band.clone()),
                MeshMaterial3d(looks.white.clone()),
                Transform::from_xyz(0.0, 0.12, 0.0),
            ));
            float.spawn((
                Mesh3d(looks.ring.clone()),
                MeshMaterial3d(looks.iron.clone()),
                Transform::from_xyz(0.0, 0.32, 0.0).with_rotation(Quat::from_rotation_x(PI / 2.0)),
            ));
        })
        .id()
}

/// Where the float of the buoy at `cell` rides now: on the surface over it, risen and fallen
/// with the swell, and the rise of its ring over that.
fn float_at(world: &ChunkMap, sea: &SeaNow, cell: IVec3) -> Vec3 {
    let middle = cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
    let swell = sea
        .swell_at(world, middle)
        .map_or(0.0, |swell| swell.height)
        * FLOAT_RIDES;
    middle.with_y(surface_over(world, cell) + swell)
}

/// Rides each float on the swell over its buoy, rocking a little with it.
fn float_buoys(
    world: Res<ClientWorldMap>,
    sea: Res<SeaNow>,
    harbour: Res<Harbour>,
    mut floats: Query<&mut Transform>,
) {
    for (cell, entity) in &harbour.floats {
        let Ok(mut transform) = floats.get_mut(*entity) else {
            continue;
        };
        let at = float_at(&world.blocks, &sea, *cell);
        let lean = sea
            .swell_at(&world.blocks, at)
            .map_or(0.0, |swell| swell.rise)
            * 0.15;
        transform.translation = at + Vec3::Y * (0.3 - FLOAT_DRAFT);
        transform.rotation = Quat::from_rotation_x(lean) * Quat::from_rotation_z(lean * 0.6);
    }
}

/// Turns the beams of the lanterns, and shows them as bright as it is dark.
fn sweep_beams(
    time: Res<Time<Real>>,
    clock: Res<ClientTime>,
    local: Option<Res<LocalHour>>,
    harbour: Res<Harbour>,
    mut beams: Query<(&mut Transform, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(looks) = &harbour.looks else {
        return;
    };
    let dark = 1.0 - daylight(local_clock(clock.0, local.as_deref()));
    if let Some(mut light) = materials.get_mut(&looks.light) {
        let strength = dark.clamp(0.0, 1.0) * BEAM_STRENGTH;
        if (light.base_color.alpha() - strength).abs() > 1e-3 {
            light.base_color = BEAM_COLOR.with_alpha(strength);
        }
    }
    let angle = (time.elapsed_secs() / SWEEP_SECONDS * TAU) % TAU;
    for entity in harbour.beams.values() {
        let Ok((mut transform, mut visibility)) = beams.get_mut(*entity) else {
            continue;
        };
        transform.rotation = Quat::from_rotation_y(angle);
        visibility.set_if_neq(if dark > DARK_ENOUGH {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Lays the ropes of the boats moored near the camera, from each cleat to its post, hanging as
/// slack as its line is.
fn lay_ropes(
    world: Res<ClientWorldMap>,
    sea: Res<SeaNow>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut harbour: ResMut<Harbour>,
    mut commands: Commands,
    mut segments: Query<(&mut Transform, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let mut laid = Vec::new();
    for (_, vehicle) in world.blocks.vehicles().near(eye, SEEN_FROM) {
        for line in &vehicle.moorings {
            let cleat = cleat_point(vehicle, line.cleat);
            let post = match world.blocks.get_block(line.post).map(|block| block.id) {
                // the ring of the float, as it rides the swell
                Some(BlockId::MooringBuoy) => {
                    float_at(&world.blocks, &sea, line.post) + Vec3::Y * (0.62 - FLOAT_DRAFT)
                }
                _ => post_point(&world.blocks, line.post),
            };
            let hang = sag(line.length, cleat, post);
            let points: Vec<Vec3> = (0..=ROPE_SEGMENTS)
                .map(|i| {
                    point_on(
                        cleat,
                        post,
                        hang,
                        Vec3::NEG_Y,
                        i as f32 / ROPE_SEGMENTS as f32,
                    )
                })
                .collect();
            laid.extend(points.windows(2).map(|pair| segment(pair[0], pair[1])));
        }
    }
    let Harbour {
        segments: pool,
        looks,
        ..
    } = &mut *harbour;
    let looks = looks.get_or_insert_with(|| Looks::new(&mut meshes, &mut materials));
    while pool.len() < laid.len() {
        pool.push(
            commands
                .spawn((
                    Name::new("Mooring rope"),
                    Mesh3d(looks.segment.clone()),
                    MeshMaterial3d(looks.rope.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                    NotShadowCaster,
                    DespawnOnExit(GameState::Game),
                ))
                .id(),
        );
    }
    for (i, entity) in pool.iter().enumerate() {
        // a segment spawned this frame is laid the next
        let Ok((mut transform, mut visibility)) = segments.get_mut(*entity) else {
            continue;
        };
        match laid.get(i) {
            Some(laid) => {
                *transform = *laid;
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// A segment of rope from `from` to `to`: a thin box along it.
fn segment(from: Vec3, to: Vec3) -> Transform {
    let along = to - from;
    Transform::from_translation((from + to) / 2.0)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::Z,
            along.normalize_or(Vec3::Z),
        ))
        .with_scale(Vec3::new(
            ROPE_THICKNESS,
            ROPE_THICKNESS,
            along.length() + 0.02,
        ))
}

/// Forgets what was drawn of the harbour, whose entities went with the game.
fn forget_the_harbour(mut harbour: ResMut<Harbour>) {
    *harbour = Harbour::default();
}
