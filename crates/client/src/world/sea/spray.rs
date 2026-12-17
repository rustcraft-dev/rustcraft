//! The spray of a storm at sea (`docs/rfcs/living-sea.md`, L18): in a gale, the wind tears the
//! tops off the crests of the swell around the camera and blows them along its way, small white
//! drops that fly a few blocks and are gone. Only over the open sea where the sheet swells, and the
//! more the harder it blows (`shared::sea::storm`).

use bevy::prelude::*;
use rand::Rng;
use shared::sea::{self, SEA_SURFACE, WAVES};

use super::SeaShading;
use crate::portal::particles::spawn_particle;
use crate::portal::PortalCamera;
use crate::world::celestial::{smoothstep, sun_height};
use crate::world::time::{local_clock, ClientTime, LocalHour};
use crate::world::ClientWorldMap;

/// How near and how far from the camera the crests throw spray, in blocks (a drop thrown nearer
/// would fill the view), and the places tried a second for it in the strongest storm: most fall
/// in the troughs and throw none.
const SPRAY_NEAREST: f32 = 5.0;
const SPRAY_REACH: f32 = 28.0;
const TRIES: f32 = 1600.0;

/// The share of its height above which a crest throws spray (`Swell::height` over the amplitude
/// there), in the strongest storm and as the storm starts.
const CREST_GALE: f32 = 0.35;
const CREST_START: f32 = 0.7;

/// How fast the spray flies along the wind and up, in blocks a second, how long it lasts, in
/// seconds, and how big its drops are, in blocks.
const SPRAY_SPEED: std::ops::Range<f32> = 5.0..11.0;
const SPRAY_LIFT: std::ops::Range<f32> = 1.0..3.0;
const SPRAY_LIFE: std::ops::Range<f32> = 0.5..1.2;
const SPRAY_SIZE: std::ops::Range<f32> = 0.03..0.09;

/// The colour of the spray, and how much it glows of the grey daylight of a storm, which lights
/// it from all around rather than from the hidden sun: by day only.
const SPRAY: Color = Color::srgb(0.9, 0.93, 0.96);
const SPRAY_GLOW: f32 = 0.7;

/// The mesh and the material of the drops, made once.
#[derive(Default)]
pub(super) struct Drops(Option<(Handle<Mesh>, Handle<StandardMaterial>)>);

/// Whether the swell at a share `crest` of its height (from -1 to 1) throws spray under a storm
/// `storm` (`sea::storm`): none but in a storm, from the highest crests as it starts, from most
/// crests in the strongest.
pub(super) fn throws_spray(crest: f32, storm: f32) -> bool {
    storm > 0.0 && crest > CREST_START + (CREST_GALE - CREST_START) * storm
}

/// How much the spray glows (`SPRAY_GLOW`) at the height `sun` of the sun.
fn glow_of(sun: f32) -> f32 {
    SPRAY_GLOW * smoothstep(-0.1, 0.3, sun)
}

/// Throws the spray of the crests around the camera in a storm.
#[allow(clippy::too_many_arguments)]
pub(super) fn throw_spray(
    mut commands: Commands,
    time: Res<Time>,
    (clock, local): (Res<ClientTime>, Option<Res<LocalHour>>),
    shading: Res<SeaShading>,
    world: Res<ClientWorldMap>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut drops: Local<Drops>,
) {
    // the sheet is drawn (its radius), and the wind and the time of the swell
    let (radius, seconds, wind) = (shading.sea.z, shading.sea.w, shading.swell.x);
    let storm = sea::storm(wind);
    if radius <= 0.0 || storm <= 0.0 {
        return;
    }
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let (mesh, material) = drops
        .0
        .get_or_insert_with(|| {
            (
                meshes.add(Cuboid::from_length(1.0)),
                materials.add(StandardMaterial {
                    base_color: SPRAY,
                    perceptual_roughness: 1.0,
                    ..default()
                }),
            )
        })
        .clone();
    let glow = glow_of(sun_height(local_clock(clock.0, local.as_deref())));
    if let Some(drop) = materials.get(&material) {
        let wanted = SPRAY.to_linear() * glow;
        if drop.emissive != wanted {
            if let Some(mut drop) = materials.get_mut(&material) {
                drop.emissive = wanted;
            }
        }
    }
    let mut rng = rand::thread_rng();
    let downwind = Vec2::from(WAVES[0].direction);
    let tries = TRIES * storm * time.delta_secs();
    let tries = tries.floor() as usize + usize::from(rng.gen_range(0.0..1.0) < tries.fract());
    let amplitude = sea::amplitude(wind);
    for _ in 0..tries {
        let angle = rng.gen_range(0.0..std::f32::consts::TAU);
        let away = SPRAY_REACH * rng.gen_range(0.0f32..1.0).sqrt();
        if away < SPRAY_NEAREST {
            continue;
        }
        let at = eye.xz() + Vec2::from_angle(angle) * away;
        let column = at.floor().as_ivec2();
        let Some(depth) = sea::sea_depth(&world.blocks, column) else {
            continue;
        };
        let swell = sea::surface(at.x, at.y, seconds, wind, depth);
        let here = amplitude * sea::shoaling(depth);
        if here <= 0.0 || !throws_spray(swell.height / here, storm) {
            continue;
        }
        let flight = downwind * rng.gen_range(SPRAY_SPEED) * (0.5 + 0.5 * storm)
            + Vec2::from_angle(rng.gen_range(-0.4..0.4)).rotate(downwind) * 1.5;
        let velocity = Vec3::new(flight.x, rng.gen_range(SPRAY_LIFT), flight.y);
        let from = Vec3::new(at.x, SEA_SURFACE + swell.height + 0.05, at.y);
        let size = rng.gen_range(SPRAY_SIZE);
        let life = rng.gen_range(SPRAY_LIFE);
        commands.queue(spawn_particle(
            mesh.clone(),
            material.clone(),
            from,
            life,
            size,
            velocity,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bugs caught: spray thrown in calm weather or a rain, from the troughs, or no more from
    /// the strongest storm than from a fresh gale.
    #[test]
    fn only_the_crests_of_a_storm_throw_spray_and_more_the_harder_it_blows() {
        let crests: Vec<f32> = (-20..=20).map(|i| i as f32 / 20.0).collect();
        let thrown = |wind: f32| {
            crests
                .iter()
                .filter(|crest| throws_spray(**crest, sea::storm(wind)))
                .count()
        };
        assert_eq!(thrown(sea::wind_of(0.0, 0.0)), 0);
        assert_eq!(thrown(sea::wind_of(1.0, 0.0)), 0);
        assert!(thrown(sea::wind_of(1.0, 1.0)) > thrown(sea::wind_of(1.0, 0.5)));
        assert!(thrown(sea::wind_of(1.0, 0.5)) > 0);
        assert!(!throws_spray(0.0, 1.0) && !throws_spray(-0.5, 1.0));
    }
}
