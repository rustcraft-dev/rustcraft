//! The sea wind as the client shows it (`shared::vehicles::naval`): where it blows to and how
//! hard, found from the world's clock and the weather the server tells, as the server finds it
//! for the sails, and the streaks it draws on the water around the camera, the more and the
//! faster as it freshens.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use rand::Rng;
use shared::vehicles::naval::sea_wind_in;
use shared::world::liquid::liquid_height;
use shared::world::{BlockId, ChunkMap, WeatherKind};

use crate::state::GameState;
use crate::world::solar::SolarClock;
use crate::world::weather::ClientWeather;
use crate::world::ClientWorldMap;

/// How fast the sea wind blows at a strength of 1, in blocks/s: what the helmsman reads, what
/// the streaks drift at, and what a pennant streams in.
pub const WIND_SPEED: f32 = 8.0;

/// Streaks a second at a strength of 1, the most at once, how far around the camera they are
/// drawn, and how far below it the sea is looked for, in blocks.
const STREAK_RATE: f32 = 45.0;
const MOST_STREAKS: usize = 160;
const STREAK_REACH: f32 = 30.0;
const SEA_BELOW: i32 = 16;
/// How long a streak lives, in seconds, and how long and wide it is at a strength of 1, in
/// blocks.
const STREAK_LIFE: std::ops::Range<f32> = 1.6..3.2;
const STREAK_LENGTH: std::ops::Range<f32> = 1.2..3.0;
const STREAK_WIDTH: f32 = 0.06;

/// The sea wind now: where it blows to (a unit across the world's up) and how hard.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct SeaWind {
    pub to: Vec3,
    pub strength: f32,
}

impl Default for SeaWind {
    fn default() -> Self {
        let (to, strength) = sea_wind_in(0.0, WeatherKind::Clear);
        Self { to, strength }
    }
}

/// Finds the sea wind of the world's time and weather.
pub fn blow(
    clock: Option<Res<SolarClock>>,
    weather: Option<Res<ClientWeather>>,
    mut wind: ResMut<SeaWind>,
) {
    let time = clock.map_or(0.0, |clock| clock.time);
    let kind = weather.map_or(WeatherKind::Clear, |weather| weather.kind);
    let (to, strength) = sea_wind_in(time, kind);
    wind.set_if_neq(SeaWind { to, strength });
}

/// A streak of wind on the water: it drifts downwind, stretches and fades.
#[derive(Component)]
pub struct Streak {
    age: f32,
    life: f32,
    length: f32,
    velocity: Vec3,
}

/// The mesh and the material of the streaks, made once.
#[derive(Default)]
pub struct StreakLook(Option<(Handle<Mesh>, Handle<StandardMaterial>)>);

/// Where the open water is under `at`, if it is within `SEA_BELOW` blocks: the height of its
/// surface. None over the ground, or for a camera under water.
fn sea_under(world: &ChunkMap, at: Vec3) -> Option<f32> {
    let top = at.y.floor() as i32;
    for y in (top - SEA_BELOW..=top).rev() {
        let cell = IVec3::new(at.x.floor() as i32, y, at.z.floor() as i32);
        let Some(block) = world.get_block(cell) else {
            continue;
        };
        if block.id != BlockId::Water {
            return None;
        }
        return (y < top)
            .then(|| liquid_height(world, cell))
            .flatten()
            .map(|height| y as f32 + height);
    }
    None
}

/// Drifts the streaks, and draws new ones on the water around the camera, as many and as fast
/// as the wind is strong.
#[allow(clippy::too_many_arguments)]
pub fn streak_the_water(
    mut commands: Commands,
    time: Res<Time>,
    wind: Res<SeaWind>,
    world: Res<ClientWorldMap>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut streaks: Query<(Entity, &mut Streak, &mut Transform)>,
    mut look: Local<StreakLook>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let dt = time.delta_secs();
    let mut alive = 0;
    for (entity, mut streak, mut transform) in &mut streaks {
        streak.age += dt;
        if streak.age >= streak.life {
            commands.entity(entity).despawn();
            continue;
        }
        alive += 1;
        transform.translation += streak.velocity * dt;
        let shown = (std::f32::consts::PI * streak.age / streak.life).sin();
        transform.scale = Vec3::new(STREAK_WIDTH * shown, 0.02, streak.length * shown);
    }
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    // only near the water: a camera over the ground, or under the surface, draws none
    if sea_under(&world.blocks, eye).is_none() {
        return;
    }
    let (mesh, material) = look
        .0
        .get_or_insert_with(|| {
            let mesh = meshes.add(Cuboid::from_length(1.0));
            let material = materials.add(StandardMaterial {
                base_color: Color::srgba(0.95, 0.98, 1.0, 0.34),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            });
            (mesh, material)
        })
        .clone();
    let mut rng = rand::thread_rng();
    let strength = wind.strength;
    let expected = STREAK_RATE * strength * strength * dt;
    let count = expected.floor() as usize + usize::from(rng.gen_range(0.0..1.0) < expected.fract());
    let drift = wind.to * (WIND_SPEED * strength * 0.6);
    for _ in 0..count.min(MOST_STREAKS.saturating_sub(alive)) {
        let angle = rng.gen_range(0.0..std::f32::consts::TAU);
        let reach = STREAK_REACH * rng.gen_range(0.0f32..1.0).sqrt();
        let at = eye + Vec3::new(angle.cos(), 0.0, angle.sin()) * reach;
        let Some(surface) = sea_under(&world.blocks, at) else {
            continue;
        };
        let at = at.with_y(surface + 0.03);
        commands.spawn((
            Streak {
                age: 0.0,
                life: rng.gen_range(STREAK_LIFE),
                length: rng.gen_range(STREAK_LENGTH) * strength,
                velocity: drift * rng.gen_range(0.8..1.2),
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(at)
                .looking_to(wind.to, Vec3::Y)
                .with_scale(Vec3::ZERO),
            NotShadowCaster,
            DespawnOnExit(GameState::Game),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bugs caught: streaks drawn over the land, or none over the open sea.
    #[test]
    fn the_sea_is_found_under_the_camera_over_water_and_not_over_the_ground() {
        let mut world = ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(15));
        world.fill_box(
            IVec3::new(-16, -8, -16),
            IVec3::new(15, -5, 15),
            BlockId::Stone,
        );
        world.fill_box(
            IVec3::new(0, -4, -16),
            IVec3::new(15, 0, 15),
            BlockId::Water,
        );
        world.fill_box(
            IVec3::new(-16, -4, -16),
            IVec3::new(-1, 0, 15),
            BlockId::Dirt,
        );
        let over_the_sea = sea_under(&world, Vec3::new(5.5, 6.0, 0.5));
        assert!(over_the_sea.is_some_and(|surface| (0.0..=1.0).contains(&surface)));
        assert_eq!(sea_under(&world, Vec3::new(-5.5, 6.0, 0.5)), None);
        assert_eq!(
            sea_under(&world, Vec3::new(5.5, -2.5, 0.5)),
            None,
            "under it"
        );
    }
}
