//! The whales as the client shows them (`MobKind::is_sea_giant`, `docs/rfcs/living-sea.md`,
//! L11), beside what every giant has (`super::giants`): the plume of spray of each blow
//! (`GiantPose::Spout`) rising from the blowhole with its whoosh, and the sheets of spray of a
//! breach (`GiantPose::Breach`) as the whale leaves the water and as it falls back into it, with
//! their splash, at the times of `WHALE_BREACH`.

use bevy::prelude::*;
use rand::Rng;
use shared::world::giants::{model_point, GiantPose, WHALE_BLOWHOLE, WHALE_BREACH};

use super::giants::{far_sound, VOICE_REACH};
use super::Mob;
use crate::audio::PlayNamedSound;
use crate::portal::particles::spawn_particle;
use crate::portal::PortalCamera;

/// How long a blow throws spray, in seconds, and the drops a second, at the native size.
const PLUME_SECONDS: f32 = 1.1;
const DROPS_PER_SECOND: f32 = 110.0;
/// How fast its drops leave the blowhole, in blocks a second, at the native size: they slow
/// down four times their speed a second (`spawn_particle`), so they rise about a quarter of it.
const PLUME_SPEED: std::ops::Range<f32> = 18.0..30.0;
/// The drops of each sheet of spray of a breach, at the native size.
const SPLASH_DROPS: f32 = 260.0;
/// The farthest the spray is thrown for the eyes, in blocks: farther it would not be seen.
const SPRAY_DISTANCE: f32 = 320.0;

/// What a whale threw last: the blows it had started (`Giant::poses`) when last seen, the
/// seconds its plume still throws spray and the drops it owes, and the seconds into its breach.
#[derive(Component)]
pub struct Spray {
    poses: u8,
    plume: f32,
    owed: f32,
    breach: Option<f32>,
}

/// The cube and the spray of the whales, made once.
#[derive(Resource, Default)]
pub struct SprayLook(
    Option<(
        Handle<Mesh>,
        Handle<StandardMaterial>,
        Handle<StandardMaterial>,
    )>,
);

type Eyes<'w, 's> =
    Query<'w, 's, &'static GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>;

/// The spout of each whale's blow and the splashes of its breach, seen and heard.
#[allow(clippy::too_many_arguments)]
pub fn whale_spray(
    mut commands: Commands,
    time: Res<Time>,
    mut whales: Query<(Entity, &Mob, &Transform, Option<&mut Spray>)>,
    eyes: Eyes,
    mut look: ResMut<SprayLook>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sounds: MessageWriter<PlayNamedSound>,
) {
    let dt = time.delta_secs();
    let ears = eyes.iter().next().map(GlobalTransform::translation);
    let mut rng = rand::thread_rng();
    for (entity, mob, transform, spray) in &mut whales {
        if !mob.kind.is_sea_giant() {
            continue;
        }
        let Some(giant) = &mob.giant else {
            continue;
        };
        let Some(mut spray) = spray else {
            commands.entity(entity).insert(Spray {
                poses: giant.poses,
                plume: 0.0,
                owed: 0.0,
                breach: None,
            });
            continue;
        };
        let scale = giant.scale(mob.kind);
        let reach = giant.size * VOICE_REACH;
        let heard = |at: Vec3| ears.and_then(|ears| far_sound(ears, at, reach));
        let feet = transform.translation - Vec3::Y * mob.kind.size().y * mob.scale / 2.0;
        let blowhole = model_point(feet, transform.rotation, scale, WHALE_BLOWHOLE);
        if spray.poses != giant.poses {
            spray.poses = giant.poses;
            match giant.pose {
                GiantPose::Spout => {
                    spray.plume = PLUME_SECONDS;
                    if let Some((at, volume)) = heard(blowhole) {
                        sounds.write(PlayNamedSound {
                            name: "giant/spout".to_string(),
                            at: Some(at),
                            volume,
                            pitch: Some(pitch(scale) * rng.gen_range(0.95..1.05)),
                        });
                    }
                }
                GiantPose::Breach => spray.breach = Some(0.0),
                _ => {}
            }
        }
        let seen = ears.is_some_and(|ears| ears.distance(transform.translation) <= SPRAY_DISTANCE);
        let assets = look
            .0
            .get_or_insert_with(|| spray_assets(&mut meshes, &mut materials))
            .clone();
        let grown = scale.max(0.2).sqrt();
        // the plume: a column of spray out of the blowhole, leaning a little with the whale
        if spray.plume > 0.0 {
            spray.plume -= dt;
            spray.owed += DROPS_PER_SECOND * grown * dt;
            let lean = transform.rotation * Vec3::Z * 1.5;
            while spray.owed >= 1.0 {
                spray.owed -= 1.0;
                if !seen {
                    continue;
                }
                let jitter = Vec3::new(rng.gen_range(-1.0..1.0), 0.0, rng.gen_range(-1.0..1.0));
                let up = rng.gen_range(PLUME_SPEED) * grown;
                let mist = rng.gen_bool(0.3);
                commands.queue(spawn_particle(
                    assets.0.clone(),
                    if mist {
                        assets.2.clone()
                    } else {
                        assets.1.clone()
                    },
                    blowhole + jitter * 0.3 * grown,
                    rng.gen_range(0.9..1.6),
                    rng.gen_range(0.25..0.6) * grown * if mist { 2.0 } else { 1.0 },
                    Vec3::Y * up + (jitter * 2.5 + lean) * grown,
                ));
            }
        } else {
            spray.owed = 0.0;
        }
        // the breach: a sheet of spray as it leaves the water, a bigger one as it falls back
        let Some(clock) = spray.breach else {
            continue;
        };
        let tempo = giant.tempo(mob.kind);
        let now = clock + dt;
        spray.breach =
            (giant.pose == GiantPose::Breach && now < WHALE_BREACH.length * tempo).then_some(now);
        for (at, big) in [(WHALE_BREACH.leaves, false), (WHALE_BREACH.lands, true)] {
            let at = at * tempo;
            if clock >= at || now < at {
                continue;
            }
            let centre = transform.translation;
            if let Some((sound_at, volume)) = heard(centre) {
                sounds.write(PlayNamedSound {
                    name: "giant/breach".to_string(),
                    at: Some(sound_at),
                    volume: if big { volume } else { volume * 0.5 },
                    pitch: Some(pitch(scale)),
                });
            }
            if !seen {
                continue;
            }
            let drops = SPLASH_DROPS * grown * if big { 1.0 } else { 0.4 };
            let ring = 3.0 * grown;
            for _ in 0..drops as u32 {
                let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                let out = Vec3::new(angle.cos(), 0.0, angle.sin());
                let rise = rng.gen_range(14.0..34.0) * grown * if big { 1.0 } else { 0.6 };
                let mist = rng.gen_bool(0.25);
                commands.queue(spawn_particle(
                    assets.0.clone(),
                    if mist {
                        assets.2.clone()
                    } else {
                        assets.1.clone()
                    },
                    centre + out * ring * rng.gen_range(0.4..1.2),
                    rng.gen_range(1.0..2.0),
                    rng.gen_range(0.3..0.8) * grown * if mist { 2.0 } else { 1.0 },
                    out * rng.gen_range(6.0..16.0) * grown + Vec3::Y * rise,
                ));
            }
        }
    }
}

/// How deep the sounds of a whale of `scale` play: deeper the bigger.
fn pitch(scale: f32) -> f32 {
    scale.max(0.1).powf(-0.25).clamp(0.7, 1.3)
}

/// The cube, the drops and the mist of the spray.
fn spray_assets(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> (
    Handle<Mesh>,
    Handle<StandardMaterial>,
    Handle<StandardMaterial>,
) {
    let spray = |alpha: f32| StandardMaterial {
        base_color: Color::srgba(0.93, 0.97, 1.0, alpha),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    };
    (
        meshes.add(Cuboid::from_length(1.0)),
        materials.add(spray(0.85)),
        materials.add(spray(0.4)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_calf_sounds_higher_than_its_mother_within_bounds() {
        assert!(pitch(13.0 / 30.0) > pitch(1.0));
        for scale in [0.0, 0.01, 100.0] {
            assert!((0.7..=1.3).contains(&pitch(scale)), "{scale}");
        }
    }
}
