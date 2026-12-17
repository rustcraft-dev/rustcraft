//! The currents of the sea (`shared::world::sea_currents`), as they are seen: faint streaks of
//! foam drifting with the current on the surface around the camera, and, under water, motes
//! drifting with it. Each is a small flat mesh that lives a few seconds, swelling in and out,
//! carried at the very speed of the current under it. They come only where the current is felt
//! (the open sea), a few a second, never more than `MOST` at once.

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use rand::Rng;
use shared::world::SEA_LEVEL;

use super::ClientWorldMap;
use crate::portal::PortalCamera;
use crate::state::{GameSet, GameState};

/// How many streaks and motes come a second, and the most there are at once.
const PER_SECOND: f32 = 40.0;
const MOST: usize = 220;
/// How far from the camera the streaks come on the surface, in blocks, and the motes under it.
const NEAR: f32 = 4.0;
const FAR: f32 = 36.0;
const MOTES_FAR: f32 = 10.0;
/// How long one lives, in seconds.
const LIFE: std::ops::Range<f32> = 2.5..5.0;
/// How long a streak is at its longest, in blocks, by the speed of its current in blocks per
/// second, and within what; how wide it is; a mote's size. Long and thin, a streak reads as one
/// and not as a floating scrap.
const LENGTH_BY_SPEED: f32 = 6.0;
const LENGTH: std::ops::Range<f32> = 1.2..4.0;
const WIDTH: std::ops::Range<f32> = 0.04..0.08;
const MOTE: f32 = 0.08;
/// How far over the camera's height the surface is looked for, in blocks.
const LOOK_DOWN_FROM: f32 = 2.0;

/// A streak or a mote: its age and life, in seconds, the current it drifts with, and its size at
/// its fullest along each axis.
#[derive(Component)]
pub struct CurrentFleck {
    age: f32,
    life: f32,
    drift: Vec3,
    size: Vec3,
}

/// The mesh and the materials of the flecks, made once, and the share of a fleck still owed.
#[derive(Resource, Default)]
pub struct CurrentLook {
    assets: Option<(
        Handle<Mesh>,
        Handle<StandardMaterial>,
        Handle<StandardMaterial>,
    )>,
    owed: f32,
}

pub fn sea_currents_plugin(app: &mut App) {
    app.init_resource::<CurrentLook>().add_systems(
        Update,
        (show_currents, drift_flecks)
            .chain()
            .after(GameSet::Camera)
            .run_if(in_state(GameState::Game)),
    );
}

/// Brings new streaks on the surface around the camera, or motes around it under water.
pub fn show_currents(
    mut commands: Commands,
    time: Res<Time>,
    world_map: Res<ClientWorldMap>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    flecks: Query<(), With<CurrentFleck>>,
    mut look: ResMut<CurrentLook>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(currents) = world_map.blocks.sea_currents() else {
        return;
    };
    let Ok(camera) = cameras.single() else {
        return;
    };
    look.owed = (look.owed + PER_SECOND * time.delta_secs()).min(PER_SECOND);
    let room = MOST.saturating_sub(flecks.iter().count());
    let count = (look.owed.floor() as usize).min(room);
    look.owed -= count as f32;
    if count == 0 {
        return;
    }
    let (mesh, foam, mote) = look
        .assets
        .get_or_insert_with(|| fleck_assets(&mut meshes, &mut materials))
        .clone();
    let at = camera.translation();
    let under_water = world_map
        .blocks
        .get_block(at.floor().as_ivec3())
        .is_some_and(|block| block.id.is_watery());
    let mut rng = rand::thread_rng();
    for _ in 0..count {
        let (place, drift, size, material) = if under_water {
            let place = at
                + Vec3::new(
                    rng.gen_range(-1.0..1.0),
                    rng.gen_range(-1.0..1.0),
                    rng.gen_range(-1.0..1.0),
                ) * MOTES_FAR;
            let drift = world_map.blocks.sea_current(place);
            (place, drift, Vec3::splat(MOTE), mote.clone())
        } else {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let reach = rng.gen_range(NEAR..FAR);
            let (x, z) = (at.x + angle.cos() * reach, at.z + angle.sin() * reach);
            let from = at.y.min(SEA_LEVEL as f32 + LOOK_DOWN_FROM) + LOOK_DOWN_FROM;
            let Some((surface, flow)) = currents.on_surface(&world_map.blocks, x, z, from) else {
                continue;
            };
            let drift = Vec3::new(flow.x, 0.0, flow.y);
            let length = (drift.length() * LENGTH_BY_SPEED).clamp(LENGTH.start, LENGTH.end)
                * rng.gen_range(0.7..1.3);
            let size = Vec3::new(length, 1.0, rng.gen_range(WIDTH));
            (Vec3::new(x, surface + 0.03, z), drift, size, foam.clone())
        };
        if drift == Vec3::ZERO {
            continue;
        }
        // the streak lies along its current: its mesh is long along x
        let turn = Quat::from_rotation_y((-drift.z).atan2(drift.x));
        commands.spawn((
            CurrentFleck {
                age: 0.0,
                life: rng.gen_range(LIFE),
                drift,
                size,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material),
            Transform::from_translation(place)
                .with_rotation(turn)
                .with_scale(Vec3::ZERO),
            NotShadowCaster,
            NotShadowReceiver,
            DespawnOnExit(GameState::Game),
        ));
    }
}

/// Carries each fleck with its current, swells it in and out, and lets it go at the end of its
/// life.
pub fn drift_flecks(
    mut commands: Commands,
    time: Res<Time>,
    mut flecks: Query<(Entity, &mut Transform, &mut CurrentFleck)>,
) {
    let delta = time.delta_secs();
    for (entity, mut transform, mut fleck) in &mut flecks {
        fleck.age += delta;
        if fleck.age >= fleck.life {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation += fleck.drift * delta;
        let t = fleck.age / fleck.life;
        // in, a while full, out
        let swell = (t * 4.0).min(1.0).min((1.0 - t) * 3.0);
        transform.scale = fleck.size * swell;
    }
}

/// A flat square a block wide, and the foam's and the motes' faint whites.
fn fleck_assets(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> (
    Handle<Mesh>,
    Handle<StandardMaterial>,
    Handle<StandardMaterial>,
) {
    let faint = |colour: Color| StandardMaterial {
        base_color: colour,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    (
        meshes.add(Cuboid::new(1.0, 0.02, 1.0)),
        materials.add(faint(Color::srgba(0.92, 0.97, 1.0, 0.28))),
        materials.add(faint(Color::srgba(0.85, 0.95, 0.9, 0.45))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::{BlockData, BlockDirection, BlockId, Chunk, SeaCurrents};
    use std::time::Duration;

    /// A sea `depth` deep around the origin, its surface at the level of the sea.
    fn sea(depth: i32) -> ClientWorldMap {
        let mut map = ClientWorldMap::default();
        for cx in -3..3 {
            for cz in -3..3 {
                for cy in -6..6 {
                    map.blocks
                        .insert_chunk(IVec3::new(cx, cy, cz), Chunk::new());
                }
            }
        }
        let water = BlockData::new(BlockId::Water, BlockDirection::Front);
        for x in -48..48 {
            for z in -48..48 {
                for y in SEA_LEVEL - depth..SEA_LEVEL {
                    map.blocks.set_block(IVec3::new(x, y, z), water);
                }
            }
        }
        map
    }

    fn game(map: ClientWorldMap, camera: Vec3) -> App {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<CurrentLook>()
            .insert_resource(map)
            .add_systems(Update, (show_currents, drift_flecks).chain());
        app.world_mut().spawn((
            Camera3d::default(),
            GlobalTransform::from_translation(camera),
        ));
        app
    }

    fn step(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(50));
            app.update();
        }
    }

    #[test]
    fn streaks_drift_with_the_current_of_the_open_sea_and_not_over_a_shallow_one() {
        let mut deep = sea(shared::world::sea_currents::DEEPEST);
        deep.blocks.set_sea_currents(Some(SeaCurrents::of(7)));
        let mut app = game(deep, Vec3::new(0.5, SEA_LEVEL as f32 + 3.0, 0.5));
        step(&mut app, 10);
        let mut flecks = app.world_mut().query::<(&Transform, &CurrentFleck)>();
        let world = app.world();
        assert!(flecks.iter(world).count() > 0, "no streak on the open sea");
        for (transform, fleck) in flecks.iter(world) {
            let map = &world.resource::<ClientWorldMap>().blocks;
            let current = map.sea_current(transform.translation - Vec3::Y);
            // carried along the current where it is, as fast
            assert!(
                fleck.drift.distance(current) < 0.2,
                "{} {current}",
                fleck.drift
            );
            assert!(fleck.drift.length() <= shared::world::sea_currents::MAX_SPEED + 1e-4);
        }

        let mut shallow = sea(shared::world::sea_currents::SHALLOW);
        shallow.blocks.set_sea_currents(Some(SeaCurrents::of(7)));
        let mut app = game(shallow, Vec3::new(0.5, SEA_LEVEL as f32 + 3.0, 0.5));
        step(&mut app, 10);
        let mut flecks = app.world_mut().query::<&CurrentFleck>();
        assert_eq!(
            flecks.iter(app.world()).count(),
            0,
            "streaks over the shallows"
        );
    }

    #[test]
    fn streaks_go_at_the_end_of_their_life_and_never_pass_the_most() {
        let mut deep = sea(shared::world::sea_currents::DEEPEST);
        deep.blocks.set_sea_currents(Some(SeaCurrents::of(7)));
        let mut app = game(deep, Vec3::new(0.5, SEA_LEVEL as f32 + 3.0, 0.5));
        let mut seen = Vec::new();
        for _ in 0..12 {
            step(&mut app, 10);
            let mut flecks = app.world_mut().query::<(Entity, &CurrentFleck)>();
            let now: Vec<Entity> = flecks.iter(app.world()).map(|(entity, _)| entity).collect();
            assert!(now.len() <= MOST);
            seen.push(now);
        }
        // those of the first half second are all gone once their life is over
        let longest = LIFE.end;
        assert!(12.0 * 0.5 > longest);
        assert!(seen[0].iter().all(|entity| !seen[11].contains(entity)));
    }
}
