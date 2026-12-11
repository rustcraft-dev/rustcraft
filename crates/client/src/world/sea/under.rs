//! The sea seen from under its surface (`docs/rfcs/living-sea.md`, L5): the shafts of the sun
//! slanting down through the water from its surface, drawn for the camera of the player while its
//! eye is in the water, with the effects on.
//!
//! A pass of its own draws them (`under.wesl`), as the rain's does its drops
//! (`precipitation/render.rs`): no mesh, a triangle over the screen placed by the vertex shader,
//! in Bevy's `Core3d` schedule after the TAA and before the bloom and the tonemapping, reading the
//! depth of the view to stop at the world. Each pixel marches its ray through the water near the
//! eye and gathers the light of the beams that the waves of the surface focus, from where the
//! light of each point came in through the surface, along the sun bent by the water: none where a
//! roof hides the surface from the sky (the occlusion map of the rain, `precipitation/occlusion.rs`),
//! less the deeper and the farther, more looking toward the sun. Their colour is the water's
//! around the eye, the fog's (`underwater_fog_system`).
//!
//! The same pass then draws, as sprites facing the eye and hidden by the world, the life in the
//! water (L6): the specks of marine snow drifting down around the eye, more of them the deeper it
//! is, and the bubbles of the puffs that the swimmers breathe out and the bodies falling into the
//! water burst out (`bubbles.rs`).

use bevy::anti_alias::taa::temporal_anti_alias;
use bevy::asset::load_embedded_asset;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::prelude::*;
use bevy::render::{
    camera::ExtractedCamera,
    extract_component::{ExtractComponent, ExtractComponentPlugin},
    extract_resource::{ExtractResource, ExtractResourcePlugin},
    globals::GlobalsBuffer,
    render_asset::RenderAssets,
    render_resource::{
        binding_types::{
            texture_2d, texture_depth_2d, texture_depth_2d_multisampled, uniform_buffer,
        },
        BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BlendState,
        CachedRenderPipelineId, ColorTargetState, ColorWrites, FragmentState, PipelineCache,
        PrimitiveState, RenderPassDescriptor, RenderPipelineDescriptor, ShaderStages, ShaderType,
        SpecializedRenderPipeline, SpecializedRenderPipelines, TextureFormat, TextureSampleType,
        UniformBuffer, VertexState,
    },
    renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery},
    texture::GpuImage,
    view::{
        ExtractedView, Msaa, ViewDepthStencilTexture, ViewTarget, ViewUniformOffset, ViewUniforms,
    },
    GpuResourceAppExt, Render, RenderApp, RenderSystems,
};
use bevy::shader::Shader;
use shared::world::liquid::eye_liquid;
use shared::world::{BlockId, Seam};

use super::bubbles::{Bubbles, BUBBLES, PUFFS};
use crate::camera::{eye_depth, underwater_fog_system, CameraController};
use crate::portal::PortalCamera;
use crate::shader_assets::embed_shader;
use crate::state::{GameSet, GameState};
use crate::world::celestial::{sky_rotation, smoothstep};
use crate::world::chart::{way, WorldChart};
use crate::world::overcast::Overcast;
use crate::world::precipitation::occlusion::OcclusionMap;
use crate::world::time::{local_clock, ClientTime, LocalHour};
use crate::world::under_veil::{sky_tick, UnderVeil};
use crate::world::weather::ClientWeather;
use crate::world::{ClientWorldMap, GraphicsSettings, ShaderQuality};

/// The index of refraction of the water: the light under it is steeper than over it
/// (`WATER_INDEX` in `chunk.wesl`).
pub const WATER_INDEX: f32 = 1.333;

/// The way toward a light along `to_light` (out of the water, unit) from under the surface of the
/// water: bent toward the vertical, as Snell's law says.
pub fn under_the_surface(to_light: Vec3) -> Vec3 {
    let across = Vec2::new(to_light.x, to_light.z) / WATER_INDEX;
    Vec3::new(
        across.x,
        (1.0 - across.length_squared()).max(0.0).sqrt(),
        across.y,
    )
}

/// How bright the shafts of the sun are under the water, from 0 to 1, with the sun at
/// `sun_height` (the sine of its height) under an overcast of `overcast`: none at night, faint
/// while the sun is low, most at noon under a clear sky, little under a grey one.
pub fn shaft_light(sun_height: f32, overcast: f32) -> f32 {
    smoothstep(0.02, 0.45, sun_height) * (1.0 - 0.85 * overcast.clamp(0.0, 1.0))
}

/// The specks of marine snow drifting around the eye under water.
const SPECKS: u32 = 700;

/// How many steps each pixel marches the shafts in, at `quality`.
fn shaft_steps(quality: ShaderQuality) -> u32 {
    match quality {
        ShaderQuality::Off | ShaderQuality::Low => 8,
        ShaderQuality::Medium => 12,
        ShaderQuality::High => 16,
        ShaderQuality::Ultra => 24,
    }
}

/// The uniforms of `under.wesl`.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct UnderSeaParams {
    /// The colour of the water around the eye, the fog's, in linear RGB, and in `w` the height of
    /// its surface over the eye.
    pub water: Vec4,
    /// The way toward the sun under the surface (`under_the_surface`), and in `w` how bright its
    /// shafts are (`shaft_light`).
    pub sun: Vec4,
    /// The way to the maps from the land around the camera (`WorldChart::home`).
    pub home: Vec4,
    /// The puffs of bubbles (`Bubbles::shading`): each one's place and age, then its look.
    pub puffs: [Vec4; PUFFS],
    pub puff_looks: [Vec4; PUFFS],
    /// How many steps the shafts are marched in, 0 for none.
    pub steps: u32,
    /// How many specks of marine snow drift around the eye.
    pub specks: u32,
}

/// Marks the camera of the player while its eye is under water with the effects on: the pass
/// draws the sea around it.
#[derive(Component, Clone, Copy, Default, ExtractComponent)]
#[extract_app(bevy::render::RenderApp)]
pub struct UnderSeaView;

/// What the pass draws with: the occlusion map and its uniforms, `None` while nothing is drawn.
#[derive(Resource, Clone, Default, ExtractResource)]
#[extract_app(bevy::render::RenderApp)]
pub struct UnderSeaDraw(pub Option<UnderSeaSources>);

#[derive(Clone, Debug, PartialEq)]
pub struct UnderSeaSources {
    pub occlusion: Handle<Image>,
    pub params: UnderSeaParams,
}

/// The sea seen from under its surface.
pub fn under_the_sea_plugin(app: &mut App) {
    embed_shader!(app, "under.wesl");
    app.init_resource::<UnderSeaDraw>()
        .add_plugins((
            ExtractResourcePlugin::<UnderSeaDraw>::default(),
            ExtractComponentPlugin::<UnderSeaView>::default(),
        ))
        .add_systems(
            Update,
            look_under_the_sea
                .after(underwater_fog_system)
                .after(GameSet::Camera)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(OnExit(GameState::Game), |mut draw: ResMut<UnderSeaDraw>| {
            draw.0 = None
        });
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app
        .init_gpu_resource::<SpecializedRenderPipelines<UnderSeaPipeline>>()
        .init_gpu_resource::<UnderSeaPipeline>()
        .init_resource::<UnderSeaUniforms>()
        .add_systems(
            Render,
            (
                prepare_under_sea_pipelines.in_set(RenderSystems::Prepare),
                prepare_under_sea_bind_groups.in_set(RenderSystems::PrepareBindGroups),
            ),
        )
        .add_systems(
            Core3d,
            draw_under_the_sea
                .after(temporal_anti_alias)
                .in_set(Core3dSystems::EarlyPostProcess),
        );
}

/// Marks the camera of the player while its eye is in the water, the effects on, and tells the
/// pass what to draw around it.
#[allow(clippy::too_many_arguments)]
fn look_under_the_sea(
    world_map: Res<ClientWorldMap>,
    graphics: Res<GraphicsSettings>,
    time: Res<ClientTime>,
    (under_veil, local): (Option<Res<UnderVeil>>, Option<Res<LocalHour>>),
    weather: Option<Res<ClientWeather>>,
    occlusion: Res<OcclusionMap>,
    chart: Option<Res<WorldChart>>,
    (bubbles, real): (Res<Bubbles>, Res<Time<Real>>),
    cameras: Query<
        (
            Entity,
            &Transform,
            &DistanceFog,
            Has<UnderSeaView>,
            Has<CameraController>,
        ),
        (With<Camera3d>, Without<PortalCamera>),
    >,
    mut draw: ResMut<UnderSeaDraw>,
    mut commands: Commands,
) {
    // the camera of the player: the one it controls, or the one of the world drawn without it (a
    // shot of the places)
    let player = cameras
        .iter()
        .max_by_key(|(.., controlled)| *controlled)
        .map(|(camera, ..)| camera);
    let mut sources = None;
    for (camera, transform, fog, marked, _) in &cameras {
        let eye = transform.translation;
        let in_water = graphics.effects
            && Some(camera) == player
            && eye_liquid(&world_map.blocks, eye).is_some_and(|liquid| liquid != BlockId::Lava);
        if in_water != marked {
            if in_water {
                commands.entity(camera).insert(UnderSeaView);
            } else {
                commands.entity(camera).remove::<UnderSeaView>();
            }
        }
        if !in_water {
            continue;
        }
        let tick = sky_tick(local_clock(time.0, local.as_deref()), under_veil.as_deref());
        let sun = sky_rotation(tick) * Vec3::Z;
        let overcast = Overcast::current(weather.as_deref());
        let water = Vec3::from_array(fog.color.to_linear().to_f32_array_no_alpha());
        let (puffs, puff_looks) = bubbles.shading(real.elapsed_secs_f64());
        sources = Some(UnderSeaSources {
            occlusion: occlusion.image.clone(),
            params: UnderSeaParams {
                water: water.extend(eye_depth(&world_map.blocks, eye)),
                sun: under_the_surface(sun).extend(shaft_light(sun.y, overcast.level)),
                home: way(&chart.as_ref().map_or(Seam::IDENTITY, |chart| chart.home())),
                steps: shaft_steps(graphics.shaders),
                puffs,
                puff_looks,
                specks: SPECKS,
            },
        });
    }
    if draw.0 != sources {
        draw.0 = sources;
    }
}

/// The layouts of the bind group of the pass, with the depth of a view drawn without MSAA and
/// with it, and the pipelines made from them.
#[derive(Resource)]
pub struct UnderSeaPipeline {
    layout: BindGroupLayoutDescriptor,
    multisampled_layout: BindGroupLayoutDescriptor,
    shader: Handle<Shader>,
}

impl FromWorld for UnderSeaPipeline {
    fn from_world(world: &mut World) -> Self {
        let layout = |multisampled: bool| {
            let depth = if multisampled {
                texture_depth_2d_multisampled()
            } else {
                texture_depth_2d()
            };
            BindGroupLayoutDescriptor::new(
                "under_sea_bind_group_layout",
                &BindGroupLayoutEntries::sequential(
                    ShaderStages::VERTEX_FRAGMENT,
                    (
                        uniform_buffer::<bevy::render::view::ViewUniform>(true),
                        uniform_buffer::<bevy::render::globals::GlobalsUniform>(false),
                        uniform_buffer::<UnderSeaParams>(false),
                        texture_2d(TextureSampleType::Float { filterable: false }),
                        depth,
                    ),
                ),
            )
        };
        Self {
            layout: layout(false),
            multisampled_layout: layout(true),
            shader: load_embedded_asset!(world, "under.wesl"),
        }
    }
}

/// What makes two pipelines of the pass differ.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct UnderSeaKey {
    format: TextureFormat,
    multisampled: bool,
}

impl SpecializedRenderPipeline for UnderSeaPipeline {
    type Key = UnderSeaKey;

    fn specialize(&self, key: Self::Key) -> RenderPipelineDescriptor {
        let (layout, shader_defs) = if key.multisampled {
            (
                self.multisampled_layout.clone(),
                vec!["MULTISAMPLED".into()],
            )
        } else {
            (self.layout.clone(), vec![])
        };
        RenderPipelineDescriptor {
            label: Some("under_sea_pipeline".into()),
            layout: vec![layout],
            vertex: VertexState {
                shader: self.shader.clone(),
                shader_defs: shader_defs.clone(),
                entry_point: Some("vertex".into()),
                constants: Vec::new(),
                buffers: vec![],
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                shader_defs,
                entry_point: Some("fragment".into()),
                constants: Vec::new(),
                targets: vec![Some(ColorTargetState {
                    format: key.format,
                    // light added to the frame (an alpha of 0), or veils over it, premultiplied
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: ColorWrites::COLOR,
                })],
            }),
            primitive: PrimitiveState {
                cull_mode: None,
                ..default()
            },
            ..default()
        }
    }
}

#[derive(Component)]
pub struct UnderSeaPipelineId(CachedRenderPipelineId);

fn prepare_under_sea_pipelines(
    mut commands: Commands,
    pipeline_cache: Res<PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<UnderSeaPipeline>>,
    pipeline: Res<UnderSeaPipeline>,
    views: Query<(Entity, &ExtractedView, &Msaa), With<UnderSeaView>>,
) {
    for (entity, view, msaa) in &views {
        let id = pipelines.specialize(
            &pipeline_cache,
            &pipeline,
            UnderSeaKey {
                format: view.target_format,
                multisampled: msaa.samples() > 1,
            },
        );
        commands.entity(entity).insert(UnderSeaPipelineId(id));
    }
}

/// The uniforms of the pass, on the GPU.
#[derive(Resource, Default)]
pub struct UnderSeaUniforms(UniformBuffer<UnderSeaParams>);

#[derive(Component)]
pub struct UnderSeaBindGroup {
    bind_group: BindGroup,
    vertices: u32,
}

/// The vertices the pass draws for `params`: a triangle over the screen for the shafts, then six
/// for each speck of marine snow and for each bubble a puff may hold (`under.wesl`).
fn vertices(params: &UnderSeaParams) -> u32 {
    3 + 6 * params.specks + 6 * PUFFS as u32 * BUBBLES
}

#[allow(clippy::too_many_arguments)]
fn prepare_under_sea_bind_groups(
    mut commands: Commands,
    draw: Option<Res<UnderSeaDraw>>,
    pipeline: Res<UnderSeaPipeline>,
    pipeline_cache: Res<PipelineCache>,
    mut uniforms: ResMut<UnderSeaUniforms>,
    view_uniforms: Res<ViewUniforms>,
    globals: Res<GlobalsBuffer>,
    images: Res<RenderAssets<GpuImage>>,
    render_device: Res<RenderDevice>,
    render_queue: Res<RenderQueue>,
    views: Query<(Entity, &ViewDepthStencilTexture, &Msaa), With<UnderSeaView>>,
    stale: Query<Entity, (With<UnderSeaBindGroup>, Without<UnderSeaView>)>,
) {
    // a view no longer under the sea is not drawn with its last bind group
    for view in &stale {
        commands.entity(view).remove::<UnderSeaBindGroup>();
    }
    let sources = draw.as_ref().and_then(|draw| draw.0.as_ref());
    for (entity, depth, msaa) in &views {
        let resources = sources.and_then(|sources| {
            Some((
                sources,
                images.get(&sources.occlusion)?,
                view_uniforms.uniforms.binding()?,
                globals.buffer.binding()?,
            ))
        });
        let Some((sources, occlusion, view, globals)) = resources else {
            commands.entity(entity).remove::<UnderSeaBindGroup>();
            continue;
        };
        let count = vertices(&sources.params);
        uniforms.0.set(sources.params);
        uniforms.0.write_buffer(&render_device, &render_queue);
        let Some(params) = uniforms.0.binding() else {
            commands.entity(entity).remove::<UnderSeaBindGroup>();
            continue;
        };
        let layout = if msaa.samples() > 1 {
            &pipeline.multisampled_layout
        } else {
            &pipeline.layout
        };
        let bind_group = render_device.create_bind_group(
            "under_sea_bind_group",
            &pipeline_cache.get_bind_group_layout(layout),
            &BindGroupEntries::sequential((
                view,
                globals,
                params,
                &occlusion.texture_view,
                depth.attachment.depth_stencil_views().attachment_view(),
            )),
        );
        commands.entity(entity).insert(UnderSeaBindGroup {
            bind_group,
            vertices: count,
        });
    }
}

/// Draws the sea around the eye over the frame, after the TAA.
fn draw_under_the_sea(
    view: ViewQuery<(
        &ExtractedCamera,
        &ViewTarget,
        &ViewUniformOffset,
        &UnderSeaPipelineId,
        &UnderSeaBindGroup,
    )>,
    pipeline_cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (camera, target, offset, pipeline, bind_group) = view.into_inner();
    let Some(pipeline) = pipeline_cache.get_render_pipeline(pipeline.0) else {
        return;
    };
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("under_sea"),
        color_attachments: &[Some(target.get_unsampled_color_attachment())],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &bind_group.bind_group, &[offset.offset]);
    if let Some(viewport) = camera.viewport.as_ref() {
        pass.set_camera_viewport(viewport);
    }
    pass.draw(0..bind_group.vertices, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::wgsl_constant;

    #[test]
    fn the_light_under_the_water_is_steeper_than_over_it_and_still_toward_the_sun() {
        for to_light in [
            Vec3::new(0.7, 0.3, 0.2),
            Vec3::new(-0.2, 0.9, 0.4),
            Vec3::new(0.0, 0.05, -1.0),
        ] {
            let to_light = to_light.normalize();
            let under = under_the_surface(to_light);
            assert!((under.length() - 1.0).abs() < 1e-5, "{under}");
            assert!(under.y > to_light.y, "{to_light} -> {under}");
            // the same way along the ground
            assert!(Vec2::new(under.x, under.z).dot(Vec2::new(to_light.x, to_light.z)) >= 0.0);
        }
        // a sun on the horizon still comes down at the critical angle, not along the surface
        let grazing = under_the_surface(Vec3::X);
        assert!(grazing.y > 0.6, "{grazing}");
    }

    #[test]
    fn the_shafts_shine_by_day_and_most_at_noon_under_a_clear_sky() {
        assert_eq!(shaft_light(-0.3, 0.0), 0.0);
        assert_eq!(shaft_light(0.0, 0.0), 0.0);
        assert!(shaft_light(0.1, 0.0) < shaft_light(0.9, 0.0));
        assert!(shaft_light(0.9, 1.0) < shaft_light(0.9, 0.0));
        assert!(shaft_light(0.9, 1.0) > 0.0);
    }

    fn app(eye: Vec3) -> (App, Entity) {
        use shared::world::{BlockData, BlockDirection};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .insert_resource(ClientTime(shared::NOON_IN_DAY))
            .init_resource::<GraphicsSettings>()
            .init_resource::<ClientWorldMap>()
            .init_resource::<OcclusionMap>()
            .init_resource::<Bubbles>()
            .init_resource::<UnderSeaDraw>()
            .add_systems(Update, look_under_the_sea);
        let mut map = app.world_mut().resource_mut::<ClientWorldMap>();
        map.blocks
            .insert_chunk(IVec3::new(0, 3, 0), shared::world::Chunk::new());
        for y in 50..60 {
            map.blocks.set_block(
                IVec3::new(0, y, 0),
                BlockData::new(BlockId::Water, BlockDirection::Front),
            );
        }
        let camera = app
            .world_mut()
            .spawn((
                Camera3d::default(),
                Transform::from_translation(eye),
                DistanceFog::default(),
                CameraController::default(),
            ))
            .id();
        app.update();
        (app, camera)
    }

    fn drawn(app: &App) -> Option<UnderSeaParams> {
        app.world()
            .resource::<UnderSeaDraw>()
            .0
            .as_ref()
            .map(|sources| sources.params)
    }

    #[test]
    fn the_sea_is_drawn_around_an_eye_under_water_with_the_effects_on_only() {
        let (mut app, camera) = app(Vec3::new(0.5, 55.5, 0.5));
        let params = drawn(&app).expect("drawn under water");
        assert!(app.world().entity(camera).contains::<UnderSeaView>());
        // at noon the sun shines down through the surface over the eye
        assert!(params.sun.w > 0.0 && params.water.w > 0.0, "{params:?}");
        assert!(vertices(&params) > 3);

        // the effects off, nothing
        app.world_mut().resource_mut::<GraphicsSettings>().effects = false;
        app.update();
        assert_eq!(drawn(&app), None);
        assert!(!app.world().entity(camera).contains::<UnderSeaView>());

        // out of the water, nothing either
        app.world_mut().resource_mut::<GraphicsSettings>().effects = true;
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation
            .y = 61.5;
        app.update();
        assert_eq!(drawn(&app), None);
        assert!(!app.world().entity(camera).contains::<UnderSeaView>());
    }

    #[test]
    fn the_shaders_bend_the_light_as_the_game_does() {
        for source in [
            include_str!("under.wesl"),
            include_str!("../rendering/chunk.wesl"),
        ] {
            assert_eq!(wgsl_constant(source, "WATER_INDEX"), WATER_INDEX);
        }
    }
}
