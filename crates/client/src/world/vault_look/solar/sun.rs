//! The sun of a solar system where it is a body (`Solar::sun`): its ball of fire at its true
//! place and size, the glow around it and the arches of fire that rise from it (`sun.wgsl`), in
//! place of the square the sky of the other worlds has (`celestial`).

use std::f32::consts::PI;

use bevy::asset::{embedded_path, RenderAssetUsages};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;

use super::ball::{unit_ball, FARTHER};
use super::sky::{Sky, SolarSky};
use crate::portal::PortalCamera;
use crate::shader_assets::embedded_shader;
use crate::state::GameState;
use crate::world::celestial::{air_tint, smoothstep};
use crate::world::overcast::Overcast;
use crate::world::rendering::shaders::ShaderFeatures;
use crate::world::solar::SolarSight;
use crate::world::vault_look::far_bodies::draw;
use crate::world::vault_look::{horizon_dip, VaultRise};
use crate::world::weather::ClientWeather;
use crate::world::{GraphicsSettings, MaterialResource};

/// How many squares a face of the mesh of its ball has along each side.
const CELLS: usize = 48;
/// How many arches it has, of how many cubes, and the side of a cube in radii.
const ARCHES: u64 = 16;
const CUBES: u64 = 52;
const CUBE: f32 = 0.022;
/// How bright it is on screen with the physical sky, and without it, where 1 is white.
const BRIGHT: f32 = 4.5;
const PLAIN_BRIGHT: f32 = 1.1;
/// How many times a second it turns on itself.
const SPIN: f32 = 1. / 1800.;

/// `Sun` in `sun.wgsl`.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct SunParams {
    ball: Vec4,
    turn: Vec4,
    tint: Vec4,
    haze: Vec4,
    horizon: f32,
    open: f32,
    farther: f32,
    pub(crate) kind: u32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(SunPart)]
pub struct SunMaterial {
    #[uniform(100)]
    pub(crate) params: SunParams,
    #[storage(107, read_only)]
    weather: Handle<ShaderBuffer>,
    part: SunPart,
}

impl From<&SunMaterial> for SunPart {
    fn from(material: &SunMaterial) -> Self {
        material.part
    }
}

/// What of the sun an entity draws, its number the `kind` of `sun.wgsl`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[require(crate::world::chart::Unbent, crate::world::celestial::WorldSky)]
pub struct SunPart(u32);

const BALL: SunPart = SunPart(0);
const GLOW: SunPart = SunPart(1);
const ARCH: SunPart = SunPart(2);

impl Material for SunMaterial {
    fn vertex_shader() -> ShaderRef {
        embedded_shader(embedded_path!("sun.wgsl"))
    }

    fn fragment_shader() -> ShaderRef {
        embedded_shader(embedded_path!("sun.wgsl"))
    }

    fn alpha_mode(&self) -> AlphaMode {
        match self.part {
            GLOW => AlphaMode::Add,
            _ => AlphaMode::Opaque,
        }
    }

    /// After the stars, before the ring and the clouds (`celestial`, `belt`).
    fn depth_bias(&self) -> f32 {
        match self.part {
            GLOW => -3e6,
            _ => 0.,
        }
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
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
        ])?];
        // the far side of its glow alone, which its ball hides but past its limb
        descriptor.primitive.cull_mode = match key.bind_group_data {
            GLOW => Some(Face::Front),
            ARCH => None,
            _ => Some(Face::Back),
        };
        Ok(())
    }
}

/// The ball and the glow, as the arches are told to the shader.
fn ball_mesh() -> Mesh {
    let ball = unit_ball(CELLS);
    let count = ball.count_vertices();
    ball.with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0., 0.]; count])
}

/// The arches of fire: each a row of cubes from a foot on its ground to another, at rest on it.
/// The normal of a vertex is the way it rises, its UV how high, and which arch it is of.
fn arches_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut ups = Vec::new();
    let mut rises = Vec::new();
    let mut indices = Vec::new();
    for arch in 0..ARCHES {
        let next = |k: u64| draw(0x50_1A2, arch * 8 + k);
        // even over the ball
        let height = 1. - 2. * (arch as f32 + 0.5) / ARCHES as f32;
        let around = arch as f32 * PI * (3. - 5f32.sqrt()) + next(0);
        let flat = (1. - height * height).sqrt();
        let up = Vec3::new(flat * around.cos(), height, flat * around.sin());
        let aside = Quat::from_axis_angle(up, next(1) * PI) * up.any_orthonormal_vector();
        let half = 0.1 + 0.16 * next(2);
        let high = half * (0.8 + 1.1 * next(3));
        for cube in 0..CUBES {
            let turn = PI * cube as f32 / (CUBES - 1) as f32;
            let foot = (up - aside * half * turn.cos()).normalize();
            let side = CUBE * (0.7 + 0.6 * turn.sin());
            let first = positions.len() as u32;
            for corner in 0..8u32 {
                let at = |bit: u32| if corner >> bit & 1 == 1 { 0.5 } else { -0.5 };
                let (x, y, z) = (aside, up, up.cross(aside));
                let off = (x * at(0) + y * at(1) + z * at(2)) * side;
                positions.push((foot + off).to_array());
                ups.push(up.to_array());
                rises.push([high * turn.sin(), arch as f32 * 0.618]);
            }
            indices.extend(
                [
                    0, 2, 1, 1, 2, 3, 4, 5, 6, 5, 7, 6, 0, 1, 4, 1, 5, 4, 2, 6, 3, 3, 6, 7, 0, 4,
                    2, 2, 4, 6, 1, 3, 5, 3, 7, 5,
                ]
                .map(|corner: u32| first + corner),
            );
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, ups)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, rises)
    .with_inserted_indices(Indices::U32(indices))
}

/// How the sun of `sky` is drawn, `time` seconds into the stay in the world.
pub(crate) fn params(
    sky: &Sky,
    physical: bool,
    hidden: f32,
    behind: Vec3,
    rise: f32,
    time: f32,
) -> SunParams {
    let spin = Quat::from_rotation_y(-time * SPIN * 2. * PI);
    let bright = if physical { BRIGHT } else { PLAIN_BRIGHT };
    SunParams {
        ball: sky.ball,
        turn: (spin * sky.turn.inverse()).into(),
        tint: air_tint(sky).extend(bright),
        haze: behind.extend(hidden),
        horizon: horizon_dip(rise),
        open: sky.open,
        farther: FARTHER.lerp(1., smoothstep(0., 1., sky.open)),
        kind: 0,
    }
}

/// The parts of a sun drawn as `now` says: its ball, its glow and its arches, each with its mesh
/// and its material.
pub(crate) fn parts_of(
    now: SunParams,
    weather: &Handle<ShaderBuffer>,
    meshes: &mut Assets<Mesh>,
) -> [(SunPart, Handle<Mesh>, SunMaterial); 3] {
    let ball = meshes.add(ball_mesh());
    let arches = meshes.add(arches_mesh());
    [(BALL, ball.clone()), (GLOW, ball), (ARCH, arches)].map(|(part, mesh)| {
        let material = SunMaterial {
            params: SunParams {
                kind: part.0,
                ..now
            },
            weather: weather.clone(),
            part,
        };
        (part, mesh, material)
    })
}

type SunQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static SunPart,
        &'static MeshMaterial3d<SunMaterial>,
        &'static mut Transform,
    ),
>;

/// Draws the sun of the system where the camera sees it.
#[allow(clippy::too_many_arguments)]
pub fn sun_system(
    (sight, sky): (Res<SolarSight>, Res<SolarSky>),
    (graphics, weather): (Option<Res<GraphicsSettings>>, Option<Res<ClientWeather>>),
    (rise, time): (Option<Res<VaultRise>>, Res<Time>),
    cameras: Query<&Camera, (With<Camera3d>, Without<PortalCamera>)>,
    resources: Option<Res<MaterialResource>>,
    mut parts: SunQuery,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SunMaterial>>,
    mut commands: Commands,
) {
    let sky = sky.0.filter(|sky| sight.0.is_some() && sky.ball.w > 0.);
    let Some((sky, resources)) = sky.zip(resources) else {
        for (entity, ..) in &parts {
            commands.entity(entity).despawn();
        }
        return;
    };
    let behind = match cameras.iter().next().map(|camera| &camera.clear_color) {
        Some(ClearColorConfig::Custom(color)) => color.to_linear(),
        _ => LinearRgba::BLACK,
    };
    let now = params(
        &sky,
        graphics.is_some_and(|graphics| ShaderFeatures::of(graphics.shaders).sky),
        1. - Overcast::current(weather.as_deref()).celestial_visibility(),
        Vec3::new(behind.red, behind.green, behind.blue),
        rise.map_or(0., |rise| rise.0),
        time.elapsed_secs_wrapped(),
    );
    let at = Transform::from_translation(now.ball.truncate());
    if parts.is_empty() {
        for (part, mesh, material) in parts_of(now, &resources.weather, &mut meshes) {
            commands.spawn((
                part,
                Mesh3d(mesh),
                MeshMaterial3d(materials.add(material)),
                at,
                Visibility::default(),
                NotShadowCaster,
                NotShadowReceiver,
                // Thousands of blocks off, past the far plane of the culling
                NoFrustumCulling,
                DespawnOnExit(GameState::Game),
            ));
        }
        return;
    }
    for (_, part, handle, mut transform) in &mut parts {
        transform.set_if_neq(at);
        let now = SunParams {
            kind: part.0,
            ..now
        };
        let stale = materials.get(handle).is_some_and(|m| m.params != now);
        if let Some(mut material) = stale.then(|| materials.get_mut(handle)).flatten() {
            material.params = now;
        }
    }
}
