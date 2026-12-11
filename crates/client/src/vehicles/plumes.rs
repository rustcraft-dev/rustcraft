//! The fire of the engines drawn by a model (`shared::vehicles::modules`): a plume marched by a shader out of
//! each mouth (`plume.wesl`), the light it throws on the blocks around, the clods and the embers it
//! throws, and the shake of the camera near it. Its smoke is `smoke`'s.

use bevy::asset::embedded_path;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use rand::Rng;
use shared::vehicles::modules;
use shared::vehicles::parts::PartKind;
use shared::world::BlockId;

use super::modules::{ground_along, ShipModule};
use super::smoke::{Jet, Jets};
use crate::portal::PortalCamera;
use crate::shader_assets::{embed_shader, embedded_shader};
use crate::state::GameState;
use crate::ui::hud::minimap::colors::MinimapColors;
use crate::world::tnt::CameraShake;
use crate::world::{ClientWorldMap, GraphicsSettings, ShaderQuality};

/// The fire of a kind of engine.
#[derive(Clone, Copy, Debug)]
struct Fire {
    /// How far from its foot its mouth is, and its radius, in blocks.
    mouth: f32,
    radius: f32,
    /// How long its plume is at full throttle, and half the width and the height of its box.
    length: f32,
    half_width: f32,
    height: f32,
    style: Style,
}

/// What a plume is made of, as `plume.wesl` numbers it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Style {
    Flame = 0,
    /// The beam of an ion drive.
    Beam = 1,
    /// The thick fire of a solid booster.
    Solid = 2,
    /// The pale hydrogen of a nuclear engine.
    Hydrogen = 3,
}

impl Fire {
    fn of(kind: PartKind) -> Option<Self> {
        Some(match kind {
            PartKind::HeavyEngine => Self {
                mouth: 6.7,
                radius: 2.1,
                length: 27.0,
                half_width: 13.0,
                height: 32.0,
                style: Style::Flame,
            },
            PartKind::MainEngine => Self {
                mouth: 3.85,
                radius: 1.2,
                length: 15.0,
                half_width: 7.0,
                height: 18.0,
                style: Style::Flame,
            },
            PartKind::IonDrive => Self {
                mouth: 2.6,
                radius: 1.15,
                length: 12.0,
                half_width: 2.4,
                height: 12.5,
                style: Style::Beam,
            },
            PartKind::NuclearEngine => Self {
                mouth: 8.7,
                radius: 2.0,
                length: 34.0,
                half_width: 12.0,
                height: 38.0,
                style: Style::Hydrogen,
            },
            PartKind::Booster => Self {
                mouth: 8.9,
                radius: 1.0,
                length: 19.0,
                half_width: 7.0,
                height: 22.0,
                style: Style::Solid,
            },
            PartKind::Nozzle => Self {
                mouth: 0.97,
                radius: 0.42,
                length: 6.0,
                half_width: 2.6,
                height: 7.2,
                style: Style::Flame,
            },
            PartKind::Maneuvering => Self {
                mouth: 0.72,
                radius: 0.22,
                length: 2.2,
                half_width: 1.2,
                height: 2.8,
                style: Style::Flame,
            },
            PartKind::IonThruster => Self {
                mouth: 0.9,
                radius: 0.36,
                length: 4.2,
                half_width: 0.8,
                height: 4.4,
                style: Style::Beam,
            },
            _ => return None,
        })
    }
}

/// Whether an engine of this kind has a plume here.
pub(super) fn has_plume(kind: PartKind) -> bool {
    Fire::of(kind).is_some()
}

/// How fast the flash of an ignition dies, a share a second.
const FLASH_DECAY: f32 = 1.8;
/// Puffs a second the biggest plume raises off the ground, and leaves in the air behind it.
const GROUND_PUFFS: f32 = 110.0;
const TRAIL_PUFFS: f32 = 45.0;
/// How far from the camera an engine smokes and throws puffs, in blocks, and the most puffs at
/// once.
const SMOKES_WITHIN: f32 = 400.0;
const THROWS_WITHIN: f32 = 120.0;
const MOST_PUFFS: usize = 500;
/// The greys of the smoke, the last one the steam nearest the fire.
const SMOKE: [[u8; 3]; 3] = [[168, 164, 160], [206, 203, 198], [236, 233, 228]];
/// The colours of a puff as it leaves the fire, and how old it is when it turns to smoke.
const EMBER: [[u8; 3]; 2] = [[255, 150, 60], [255, 104, 30]];
const EMBERS_FOR: f32 = 0.22;
/// How far around, in blocks over the radius of its mouth, an engine shakes a camera, and how
/// much at most.
const SHAKES_WITHIN: f32 = 22.0;
const SHAKE: f32 = 0.42;

/// The steps of the beam of a maneuvering ring, whose box is hardly wider than it.
const BEAM_STEPS: f32 = 16.0;

/// What a plume is drawn with (`plume.wesl`, which says what each number is).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PlumeMaterial {
    #[uniform(0)]
    params: PlumeParams,
}

#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
struct PlumeParams {
    shape: Vec4,
    state: Vec4,
    look: Vec4,
}

impl PlumeMaterial {
    /// The beam of a mouth of `radius`, `length` long at full throttle, in a box `half_width` to
    /// each side, as `bright` as it pushes hard.
    pub(super) fn beam(
        radius: f32,
        length: f32,
        half_width: f32,
        throttle: f32,
        bright: f32,
    ) -> Self {
        Self {
            params: PlumeParams {
                // nothing stops it: what is before it hides it
                shape: Vec4::new(radius, length, 1e4, half_width),
                state: Vec4::new(throttle, 1.0, 0.0, Style::Beam as u8 as f32),
                look: Vec4::new(bright, BEAM_STEPS, 0.0, length),
            },
        }
    }
}

impl Material for PlumeMaterial {
    fn vertex_shader() -> ShaderRef {
        embedded_shader(embedded_path!("plume.wesl"))
    }

    fn fragment_shader() -> ShaderRef {
        embedded_shader(embedded_path!("plume.wesl"))
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // from inside its box, the far sides are drawn
        descriptor.primitive.cull_mode = None;
        descriptor.vertex.buffers = vec![layout
            .0
            .get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?];
        Ok(())
    }
}

/// The light the plumes throw on the blocks: where each is and how bright, as the held lights
/// (`world::held_lights`), which the chunk shader reads with them.
#[derive(Resource, Default, Debug)]
pub struct EngineLights(pub Vec<Vec4>);

/// The fire of a module, which its entity carries.
#[derive(Component)]
pub(super) struct Plume {
    fire: Fire,
    flash: f32,
    burning: bool,
    sheet: Entity,
    glow: Entity,
    material: Handle<PlumeMaterial>,
}

/// A puff of smoke: it swells, drifts, and shrinks away.
#[derive(Component)]
pub(super) struct Puff {
    age: f32,
    life: f32,
    size: f32,
    velocity: Vec3,
    /// How fast it rises once it slowed down.
    rise: f32,
    /// What it turns into once out of the fire.
    cools: Option<Handle<StandardMaterial>>,
}

pub(super) fn plumes_plugin(app: &mut App) {
    embed_shader!(app, "plume.wesl");
    app.add_plugins(MaterialPlugin::<PlumeMaterial>::default())
        .init_resource::<EngineLights>()
        .add_systems(OnExit(GameState::Game), forget_lights);
}

fn forget_lights(mut lights: ResMut<EngineLights>) {
    lights.0.clear();
}

/// Gives the big engines their plumes.
pub(super) fn light_plumes(
    mut commands: Commands,
    engines: Query<(Entity, &ShipModule), Without<Plume>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PlumeMaterial>>,
) {
    for (entity, module) in &engines {
        let Some(fire) = Fire::of(module.part.kind) else {
            continue;
        };
        let across = fire.half_width * 2.0;
        let mesh = Mesh::from(Cuboid::new(across, fire.height, across))
            .translated_by(Vec3::Y * fire.height / 2.0);
        let material = materials.add(PlumeMaterial {
            params: PlumeParams::default(),
        });
        let mouth = Transform::from_translation(Vec3::Y * fire.mouth);
        let sheet = commands
            .spawn((
                Name::new("Engine plume"),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                mouth,
                Visibility::Hidden,
                NotShadowCaster,
                ChildOf(entity),
            ))
            .id();
        let glow = commands
            .spawn((
                PointLight {
                    color: match fire.style {
                        Style::Beam => Color::srgb(0.4, 0.9, 1.0),
                        Style::Hydrogen => Color::srgb(0.7, 0.72, 1.0),
                        Style::Flame | Style::Solid => Color::srgb(1.0, 0.62, 0.3),
                    },
                    intensity: 0.0,
                    range: fire.radius * 12.0,
                    radius: fire.radius * 0.5,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(Vec3::Y * (fire.mouth + fire.radius * 1.6)),
                ChildOf(entity),
            ))
            .id();
        commands.entity(entity).insert(Plume {
            fire,
            flash: 0.0,
            burning: false,
            sheet,
            glow,
            material,
        });
    }
}

/// The meshes and materials of the smoke, made once.
#[derive(Default)]
pub(super) struct Smoke {
    cube: Option<Handle<Mesh>>,
    colours: bevy::platform::collections::HashMap<[u8; 3], Handle<StandardMaterial>>,
}

impl Smoke {
    fn cube(&mut self, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        self.cube
            .get_or_insert_with(|| meshes.add(Cuboid::from_length(1.0)))
            .clone()
    }

    fn colour(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        [r, g, b]: [u8; 3],
    ) -> Handle<StandardMaterial> {
        self.colours
            .entry([r, g, b])
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color: Color::srgb_u8(r, g, b),
                    perceptual_roughness: 1.0,
                    reflectance: 0.0,
                    emissive: if EMBER.contains(&[r, g, b]) {
                        Color::srgb_u8(r, g, b).to_linear() * 9.0
                    } else {
                        LinearRgba::BLACK
                    },
                    ..default()
                })
            })
            .clone()
    }
}

/// A way in the plane across `out`, at random.
fn aside(out: Vec3, rng: &mut impl Rng) -> Vec3 {
    let (a, b) = out.any_orthonormal_pair();
    let (sin, cos) = rng.gen_range(0.0..std::f32::consts::TAU).sin_cos();
    a * cos + b * sin
}

/// How many to throw this frame at `rate` a second, by chance for the part left.
fn count(rate: f32, secs: f32, rng: &mut impl Rng) -> usize {
    let expected = (rate * secs).max(0.0);
    expected.floor() as usize + usize::from(rng.gen_range(0.0..1.0) < expected.fract())
}

/// Burns the big engines: their plumes, their light, their smoke and the shake near them.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn burn_plumes(
    mut commands: Commands,
    time: Res<Time>,
    (world, settings, colours): (
        Res<ClientWorldMap>,
        Res<GraphicsSettings>,
        Option<Res<MinimapColors>>,
    ),
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    mut engines: Query<(&ShipModule, &mut Plume)>,
    mut sheets: Query<&mut Visibility>,
    mut glows: Query<&mut PointLight>,
    puffs: Query<(), With<Puff>>,
    (mut plume_looks, mut materials, mut meshes): (
        ResMut<Assets<PlumeMaterial>>,
        ResMut<Assets<StandardMaterial>>,
        ResMut<Assets<Mesh>>,
    ),
    (mut lights, mut shake, mut jets): (ResMut<EngineLights>, ResMut<CameraShake>, ResMut<Jets>),
    mut smoke: Local<Smoke>,
) {
    lights.0.clear();
    jets.0.clear();
    let dt = time.delta_secs();
    let mut rng = rand::thread_rng();
    let eye = cameras.iter().next().map(GlobalTransform::translation);
    let quality = settings.shaders;
    let steps = match quality {
        ShaderQuality::Off => 16.0,
        ShaderQuality::Low => 20.0,
        ShaderQuality::Medium => 28.0,
        ShaderQuality::High => 40.0,
        ShaderQuality::Ultra => 56.0,
    };
    let bright = if quality == ShaderQuality::Off {
        0.35
    } else {
        1.0
    };
    let mut room = MOST_PUFFS.saturating_sub(puffs.iter().len());
    for (module, mut plume) in &mut engines {
        let fire = plume.fire;
        let throttle = module.throttle;
        let burning = throttle > 0.01;
        if burning && !plume.burning {
            plume.flash = 1.0;
        }
        plume.burning = burning;
        plume.flash = (plume.flash - FLASH_DECAY * dt).max(0.0);
        if let Ok(mut visibility) = sheets.get_mut(plume.sheet) {
            visibility.set_if_neq(if burning {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        let flicker = 0.92 + 0.08 * (time.elapsed_secs() * 47.0).sin();
        if let Ok(mut glow) = glows.get_mut(plume.glow) {
            glow.intensity = if burning {
                throttle * flicker * fire.radius * fire.radius * 1_500_000.0
            } else {
                0.0
            };
        }
        if !burning {
            continue;
        }
        let Some((vehicle, block)) = world
            .blocks
            .vehicles()
            .get(module.vehicle)
            .and_then(|vehicle| Some((vehicle, vehicle.block(module.part.cell)?)))
        else {
            continue;
        };
        let axes = modules::axes(block);
        let out = vehicle.pose.dir_to_world(axes.y_axis);
        let mouth = vehicle
            .pose
            .to_world(module.part.centre() + axes.y_axis * (fire.mouth - 0.5));
        let air = world.blocks.air_at(mouth).clamp(0.0, 1.0);
        let reach = ground_along(&world.blocks, mouth, out, fire.height as i32);
        if let Some(mut look) = plume_looks.get_mut(&plume.material) {
            look.params = PlumeParams {
                shape: Vec4::new(
                    fire.radius,
                    fire.length,
                    reach.unwrap_or(1e4),
                    fire.half_width,
                ),
                state: Vec4::new(throttle, air, plume.flash, fire.style as u8 as f32),
                look: Vec4::new(
                    bright,
                    steps,
                    (module.part.cell.x * 7 + module.part.cell.z * 13) as f32 * 0.37,
                    fire.height,
                ),
            };
        }
        let level = if fire.style == Style::Beam {
            8.0 + fire.radius * 4.5
        } else {
            9.0 + fire.radius * 8.0
        };
        let at = mouth + out * fire.radius * 1.5;
        lights
            .0
            .push(at.extend(level * (0.5 + 0.5 * throttle) * flicker));
        let Some(eye) = eye else { continue };
        let distance = eye.distance(mouth);
        if fire.style == Style::Beam || distance > SMOKES_WITHIN {
            continue;
        }
        let long = fire.length * (0.3 + 0.7 * throttle);
        jets.0.push(Jet {
            vehicle: module.vehicle,
            side: module.part.facing,
            out,
            mouth,
            radius: fire.radius,
            length: long,
            ground: reach.filter(|reach| *reach < long),
            throttle,
            air,
            smoky: match fire.style {
                Style::Solid => 2.2,
                Style::Hydrogen => 0.35,
                _ => 1.0,
            },
        });
        if distance > THROWS_WITHIN {
            continue;
        }
        let near = (1.0 - distance / (fire.radius * SHAKES_WITHIN)).clamp(0.0, 1.0);
        let wanted = SHAKE
            * near
            * (fire.radius / 1.2).min(1.0)
            * (0.6 * throttle + 0.8 * plume.flash)
            * (0.3 + 0.7 * air);
        shake.trauma = shake.trauma.max(wanted);

        let size = fire.radius / 2.1;
        let cube = smoke.cube(&mut meshes);
        let mut puff = |commands: &mut Commands, material, at: Vec3, puff: Puff| {
            if room == 0 {
                return;
            }
            room -= 1;
            commands.spawn((
                puff,
                Mesh3d(cube.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(at)
                    .with_rotation(Quat::from_rotation_y(rng_turn(at)))
                    .with_scale(Vec3::ZERO),
                NotShadowCaster,
                DespawnOnExit(GameState::Game),
            ));
        };
        // the ground it blows on: steam and dust of its colour, thrown all around
        if let Some(reach) = reach.filter(|reach| *reach < fire.length) {
            let ground = world
                .blocks
                .get_block((mouth + out * (reach + 0.1)).floor().as_ivec3())
                .map_or(BlockId::Dirt, |block| block.id);
            let close = 1.0 - reach / fire.length;
            let rate = GROUND_PUFFS * size * close * (0.35 + 0.65 * throttle);
            for _ in 0..count(rate, dt, &mut rng) {
                let way = aside(out, &mut rng);
                let colour = match rng.gen_range(0..5) {
                    0 => colours
                        .as_deref()
                        .map_or([150, 130, 110], |colours| colours.get(ground)),
                    n => SMOKE[n % 3],
                };
                let speed = rng.gen_range(12.0..48.0) * size * (0.5 + close);
                let at = mouth + out * (reach - 0.7) + way * fire.radius * rng.gen_range(1.2..2.6);
                puff(
                    &mut commands,
                    smoke.colour(&mut materials, colour),
                    at,
                    Puff {
                        age: 0.0,
                        life: rng.gen_range(0.8..2.2),
                        size: rng.gen_range(0.2..0.75) * size,
                        velocity: way * speed - out * rng.gen_range(0.5..9.0),
                        rise: rng.gen_range(0.4..2.0),
                        cools: None,
                    },
                );
            }
        }
        // the trail it leaves in the air, where its fire ends
        let end = fire.length * (0.3 + 0.7 * throttle) * 0.8;
        if air > 0.05 && reach.is_none_or(|reach| reach > end) {
            for _ in 0..count(TRAIL_PUFFS * size * throttle * air, dt, &mut rng) {
                let way = aside(out, &mut rng);
                let colour = SMOKE[rng.gen_range(0..3)];
                let at = mouth + out * end * rng.gen_range(0.7..1.15) + way * fire.radius * 0.5;
                let ember = EMBER[rng.gen_range(0..2)];
                let cools = smoke.colour(&mut materials, colour);
                puff(
                    &mut commands,
                    smoke.colour(&mut materials, ember),
                    at,
                    Puff {
                        age: 0.0,
                        life: rng.gen_range(0.5..1.3),
                        size: rng.gen_range(0.15..0.5) * size,
                        velocity: out * rng.gen_range(6.0..16.0) + way * rng.gen_range(0.5..3.0),
                        rise: rng.gen_range(0.0..0.6),
                        cools: Some(cools),
                    },
                );
            }
        }
    }
}

/// A turn of its own for a puff born at `at`: a quarter of the full circle is all a cube has.
fn rng_turn(at: Vec3) -> f32 {
    (at.x * 12.9 + at.z * 78.2).sin() * std::f32::consts::FRAC_PI_4
}

/// Swells and drifts the puffs of smoke, and takes away the old ones.
pub(super) fn drift_puffs(
    mut commands: Commands,
    time: Res<Time>,
    mut puffs: Query<(
        Entity,
        &mut Puff,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    let dt = time.delta_secs();
    for (entity, mut puff, mut transform, mut material) in &mut puffs {
        puff.age += dt;
        let t = puff.age / puff.life;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if puff.age > EMBERS_FOR {
            if let Some(smoke) = puff.cools.take() {
                material.0 = smoke;
            }
        }
        puff.velocity *= (-2.4 * dt).exp();
        transform.translation += (puff.velocity + Vec3::Y * puff.rise) * dt;
        let swell = (t * 5.0).min(1.0) * (1.0 - t * t);
        transform.scale = Vec3::splat(puff.size * swell);
    }
}
