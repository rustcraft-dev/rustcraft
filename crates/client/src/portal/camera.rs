//! The camera of an open portal: it stands where the player's camera would be if the space in
//! front of the portal went on behind its twin (`Portals::through`), and draws into an image the
//! size of the window, which the portal shows where it is on the screen. It draws only the part
//! of the image its opening covers on the screen (`opening_rect`, `draw_only`), and stays ready,
//! drawing nothing, for a few seconds after the opening leaves the screen (`Dormant`), so that
//! looking back at it costs no new pipelines, bins or textures.

use bevy::{
    asset::RenderAssetUsages,
    camera::{
        primitives::{Aabb, Frustum},
        visibility::RenderLayers,
        CameraProjection, Hdr, RenderTarget, SubCameraView, Viewport,
    },
    core_pipeline::tonemapping::Tonemapping,
    light::{cluster::ClusterConfig, ClusteredDecal, LightProbe, RectLight},
    prelude::*,
    render::{
        extract_component::ExtractComponent,
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    },
    shape::ViewFrustum,
    window::PrimaryWindow,
};
use shared::world::{
    vertical_render_distance, within_render_distance, world_position_to_chunk_position, Portal,
    PORTAL_HEIGHT, PORTAL_WIDTH,
};
use shared::CHUNK_SIZE;
use std::f32::consts::FRAC_PI_2;

use super::elsewhere::{with_sky_layer, Elsewhere};
use super::held::HeldAreas;
use super::material::PortalMaterial;
use super::projection::portal_projection;
use super::shot::ShownPortals;
use super::{
    camera_layers, DrawnPortals, OwnView, PortalCamera, PortalRecursion, PORTAL_RECURSION,
};
use crate::camera::{CameraController, SKY_COLOR};
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::world::clouds::veil_render::VeilView;
use crate::world::overcast::Overcast;
use crate::world::precipitation::render::PrecipitationView;
use crate::world::render_scale::scaled_size;
use crate::world::weather::ClientWeather;
use crate::world::{
    granted_render_distance, ClientWorldMap, GraphicsSettings, RenderDistance,
    ServerRenderDistanceLimit,
};

/// An image a portal camera can draw into and a material can read, `size` in pixels. In 16-bit
/// floats: with the physical sky of the shaders, it holds colours brighter than white, before
/// the tonemapping of the player's camera (`shaders.rs`).
///
/// It has no pixels on the CPU, only a texture on the GPU: `Image::new_target_texture` fills
/// its pixels with zeros, 30 MB at 2560x1440, which the extraction copies to the render world
/// and the render thread uploads, a spike of tens of milliseconds on the main thread and on
/// the render thread for each image of each portal placed.
pub(super) fn portal_image(size: UVec2) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    image
}

/// The size of the images of the portal cameras for `window`: that of the picture of the
/// player's camera, the window's at the render scale of `graphics` (`render_scale.rs`).
pub(super) fn portal_image_size(window: &Window, graphics: Option<&GraphicsSettings>) -> UVec2 {
    let window = window.physical_size().max(UVec2::ONE);
    graphics
        .and_then(|graphics| scaled_size(window, graphics.render_scale))
        .unwrap_or(window)
}

/// Spawns the camera of `level` of `portal`, drawing into `image`. It starts inactive:
/// `place_portal_cameras` turns it on when the portal is in view at that level.
pub(super) fn spawn_portal_camera(
    commands: &mut Commands,
    portal: &Portal,
    level: usize,
    image: Handle<Image>,
) -> Entity {
    commands
        .spawn((
            Camera3d {
                // Read by the passes of the rain and of the bolts, as the player's camera's is,
                // and copied by the pass of the seas of the veils
                depth_texture_usages: (TextureUsages::RENDER_ATTACHMENT
                    | TextureUsages::TEXTURE_BINDING
                    | TextureUsages::COPY_SRC)
                    .into(),
                ..default()
            },
            // The rain, the snow and the bolts around it, as around the player's camera
            PrecipitationView,
            // and the seas of the veils
            VeilView,
            Camera {
                // Before the level above, which shows its image the same frame, the player's
                // camera, of order 0, last
                order: -(level as isize),
                is_active: false,
                clear_color: ClearColorConfig::Custom(SKY_COLOR),
                ..default()
            },
            RenderTarget::Image(image.into()),
            // Set with the portals drawn by `place_portal_cameras`
            RenderLayers::none(),
            // The main camera's, set by `place_portal_cameras`
            Tonemapping::None,
            Projection::Perspective(default()),
            PortalCamera {
                owner: portal.owner,
                color: portal.color,
                level,
            },
            FogReach::default(),
            DrawnAt::default(),
            DespawnOnExit(GameState::Game),
        ))
        .id()
}

/// Whether the camera at `transform`, of projection `projection`, sees the front of `portal`:
/// it is in front of the portal's plane, and the box of the portal is in its frustum.
pub(super) fn sees(transform: &Transform, projection: &Projection, portal: &Portal) -> bool {
    let half = Vec3::new(PORTAL_WIDTH as f32 / 2.0, PORTAL_HEIGHT as f32 / 2.0, 0.5);
    let opening = Aabb {
        center: Vec3::new(0.0, 0.0, -0.5).into(),
        half_extents: half.into(),
    };
    portal.signed_distance(transform.translation) > 0.0
        && projection
            .compute_frustum(&GlobalTransform::from(*transform))
            .intersects_obb(&opening, &portal.frame(), true, false)
}

/// Whether some of the opening of `portal` lies in front of the plane of `twin`, which is the
/// near plane of the cameras of the portal: what lies behind it, they do not draw. (Bevy's
/// frustum leaves the oblique near plane out.)
pub(super) fn in_front_of_twin(portal: &Portal, twin: &Portal) -> bool {
    let half = Vec2::new(PORTAL_WIDTH as f32, PORTAL_HEIGHT as f32) / 2.0;
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .into_iter()
        .map(|(x, y)| {
            portal
                .frame()
                .transform_point3(Vec3::new(x * half.x, y * half.y, 0.0))
        })
        .any(|corner| twin.signed_distance(corner) > 0.0)
}

/// How many pixels a portal camera draws past the opening of its portal on every side: the
/// surface showing its image reads it with linear filtering, and the player's camera jitters
/// its view by under a pixel with TAA.
const OPENING_MARGIN: f32 = 4.0;

/// The grid a portal camera's part of its image is rounded out to, in pixels, so that it changes
/// only every few pixels the portal moves on the screen.
const OPENING_GRID: u32 = 16;

/// The part of an image of `size` pixels in which the camera at `transform`, of projection
/// `projection`, drawing into an image of that size, can show `portal`: the bounds of its box
/// on the screen, with `OPENING_MARGIN` around, rounded out to `OPENING_GRID`, within `within`
/// (the part the camera itself draws). The box is all a camera sees of a portal's view: the wall
/// hides the rest. `None` when it is not on the screen; `within` whole when a corner of the box
/// is not in front of the camera, which then stands in the opening or beside it.
pub(super) fn opening_rect(
    transform: &Transform,
    projection: &Projection,
    portal: &Portal,
    size: UVec2,
    within: URect,
) -> Option<URect> {
    let clip_from_world = projection.get_clip_from_view() * transform.compute_affine().inverse();
    let half = Vec2::new(PORTAL_WIDTH as f32, PORTAL_HEIGHT as f32) / 2.0;
    let frame = portal.frame();
    let mut low = Vec2::INFINITY;
    let mut high = Vec2::NEG_INFINITY;
    for (x, y, z) in [-1.0, 1.0]
        .into_iter()
        .flat_map(|x| [-1.0, 1.0].map(|y| (x, y)))
        .flat_map(|(x, y)| [0.0, -super::BOX_DEPTH].map(|z| (x, y, z)))
    {
        let corner = frame.transform_point3(Vec3::new(x * half.x, y * half.y, z));
        let clip = clip_from_world * corner.extend(1.0);
        if clip.w < 1e-3 {
            return Some(within);
        }
        let ndc = clip.xy() / clip.w;
        // Pixels from the top left
        let pixel = Vec2::new(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * size.as_vec2();
        low = low.min(pixel);
        high = high.max(pixel);
    }
    let grid = OPENING_GRID as f32;
    let low = ((low - OPENING_MARGIN) / grid).floor() * grid;
    let high = ((high + OPENING_MARGIN) / grid).ceil() * grid;
    let rect = URect::from_corners(
        low.clamp(Vec2::ZERO, size.as_vec2()).as_uvec2(),
        high.clamp(Vec2::ZERO, size.as_vec2()).as_uvec2(),
    )
    .intersect(within);
    (!rect.is_empty()).then_some(rect)
}

/// Draws the camera of a portal only in `rect` of its image of `size` pixels, as it would draw
/// it into the whole image (`opening_rect`): its viewport, and the same part of its view.
fn draw_only(camera: &mut Camera, size: UVec2, rect: URect) {
    let (viewport, sub_view) = if rect == URect::from_corners(UVec2::ZERO, size) {
        (None, None)
    } else {
        (
            Some(Viewport {
                physical_position: rect.min,
                physical_size: rect.size(),
                ..default()
            }),
            Some(SubCameraView {
                full_size: size,
                offset: rect.min.as_vec2(),
                size: rect.size(),
            }),
        )
    };
    let place = |viewport: &Option<Viewport>| {
        viewport
            .as_ref()
            .map(|viewport| (viewport.physical_position, viewport.physical_size))
    };
    if place(&camera.viewport) != place(&viewport) {
        camera.viewport = viewport;
    }
    if camera.sub_camera_view != sub_view {
        camera.sub_camera_view = sub_view;
    }
}

/// Puts back what Bevy changes of a portal camera that draws only a part of its image
/// (`draw_only`), once it computed its projection, and before its frustum and the sun's
/// cascades are used: Bevy gives its projection the shape of the part, as if the camera drew a
/// view of that shape, which would cut the cascades of the sun's shadows to it, centred; they
/// keep those of the whole view. Its matrix becomes the whole view's cropped to the part
/// (`cropped_clip_from_view`). The frustum it culls with is that of the part.
pub(super) fn fit_portal_views(
    mut cameras: Query<
        (&mut Camera, &GlobalTransform, &mut Projection, &mut Frustum),
        With<PortalCamera>,
    >,
) {
    for (mut camera, transform, mut projection, mut frustum) in &mut cameras {
        let Some(sub_view) = camera.sub_camera_view.filter(|_| camera.is_active) else {
            continue;
        };
        if let Projection::Perspective(perspective) = &mut *projection {
            perspective.aspect_ratio = sub_view.full_size.x as f32 / sub_view.full_size.y as f32;
            camera.computed.clip_from_view = cropped_clip_from_view(perspective, &sub_view);
        }
        let clip_from_world = camera.clip_from_view() * transform.affine().inverse();
        *frustum = Frustum(ViewFrustum::from_clip_from_world_custom_far(
            &clip_from_world,
            &transform.translation(),
            &transform.back(),
            projection.far(),
        ));
    }
}

/// The matrix of the whole view of `perspective`, its oblique near plane included, cropped to
/// the part `sub_view`: a pixel of the part gets the depth and the ray it has in the whole view.
/// Bevy's own matrix for a part tilts the far plane of an oblique projection (Lengyel's) through
/// a corner of the part rather than of the whole view, which changes the depths of the part,
/// and with them the rays of the haze (`volumetric_fog.rs`) through the portal.
fn cropped_clip_from_view(perspective: &PerspectiveProjection, sub_view: &SubCameraView) -> Mat4 {
    let plain = PerspectiveProjection {
        near_clip_plane: Vec4::new(0.0, 0.0, -1.0, -perspective.near),
        ..perspective.clone()
    };
    let crop = plain.get_clip_from_view_for_sub(sub_view) * plain.get_clip_from_view().inverse();
    crop * perspective.get_clip_from_view()
}

/// How far from its centre a portal's opening reaches: half its diagonal.
pub(super) const OPENING_REACH: f32 = 1.81;

/// Whether `portal` is wholly beyond the end of the fog `fog` of a camera at `eye`, where
/// nothing of it can be seen.
pub(super) fn beyond_fog(eye: Vec3, fog: Option<&DistanceFog>, portal: &Portal) -> bool {
    let Some(FogFalloff::Linear { end, .. }) = fog.map(|fog| &fog.falloff) else {
        return false;
    };
    eye.distance(portal.frame().translation.into()) - OPENING_REACH > *end
}

/// Hides the portals wholly beyond the fog of the player's camera: drawn unfogged, they would
/// show on the sky. A portal camera beyond it then does not see them either, which only matters
/// for a portal far from the player near the twin of another.
pub(super) fn hide_portals_beyond_the_fog(
    drawn: Res<DrawnPortals>,
    main: Query<(&Transform, Option<&DistanceFog>), With<CameraController>>,
    mut roots: Query<&mut Visibility>,
) {
    let Ok((main_transform, main_fog)) = main.single() else {
        return;
    };
    for drawn in drawn.0.values() {
        let Ok(mut visibility) = roots.get_mut(drawn.root) else {
            continue;
        };
        let shown = if beyond_fog(main_transform.translation, main_fog, &drawn.portal) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        visibility.set_if_neq(shown);
    }
}

/// What a camera that portal cameras are placed after is: the player's camera, or a portal
/// camera of the level above.
struct Eye {
    transform: Transform,
    projection: Projection,
    fog: Option<DistanceFog>,
    /// Whether its near plane is the twin's plane: a portal camera's is.
    behind_twin: bool,
    /// The part of its image it draws (`opening_rect`), in pixels.
    rect: URect,
}

/// How long the camera of a portal that went out of sight stays ready to draw again, in
/// seconds: active, but not drawn (`Dormant`).
pub(super) const DORMANT_FOR: f32 = 3.0;

/// A portal camera that does not draw, kept active for `DORMANT_FOR` seconds after it last drew
/// (`DrawnAt`), so that a portal coming back into sight is drawn at once. Bevy keeps everything
/// it prepared for an active camera's view, its shadows' views and its textures, and throws it
/// all away when the camera turns inactive: a portal coming back into sight had all of it made
/// again, every mesh in view specialized and sorted for the view and its four cascades, a hitch
/// of tens of milliseconds of the render thread. The render world prepares a dormant camera's
/// view as any other's but does not draw it (`skip_dormant_portal_views`).
#[derive(Component, Clone, Copy, Debug, Default, ExtractComponent)]
#[extract_app(bevy::render::RenderApp)]
pub struct Dormant;

/// When the portal camera last drew, in seconds of the game's clock.
#[derive(Component, Default)]
pub(super) struct DrawnAt(f32);

/// Places the cameras of each open portal, level after level, each behind the twin of the
/// portal, where the camera of the level above would be through the portal (the player's
/// camera for level 1), with the twin's plane as its near plane, the sky and the tonemapping of
/// the player's camera (none with HDR, where the player's camera tonemaps the portals), and its
/// fog (`portal_fog`). A camera draws when the camera of the level
/// above draws (the player's always does) and sees the front of the portal, within its fog and
/// in front of its near plane; and its level is drawn (`PortalRecursion`). A camera sees its
/// own portal one level deeper when that level draws, else in its colour, or not at all beyond
/// its fog (`camera_layers`).
pub(super) fn place_portal_cameras(
    world_map: Res<ClientWorldMap>,
    shown: Res<ShownPortals>,
    drawn: Res<DrawnPortals>,
    recursion: Res<PortalRecursion>,
    main: Query<
        (
            &Transform,
            &Projection,
            &Camera,
            &Tonemapping,
            Has<Hdr>,
            Option<&DistanceFog>,
        ),
        (With<CameraController>, Without<PortalCamera>),
    >,
    mut cameras: Query<
        (
            Entity,
            &mut Transform,
            &mut Projection,
            &mut Camera,
            &mut Tonemapping,
            Option<&mut DistanceFog>,
            &mut RenderLayers,
            &mut FogReach,
            Option<&Elsewhere>,
            &mut DrawnAt,
            Has<Dormant>,
        ),
        (With<PortalCamera>, Without<CameraController>),
    >,
    images: Res<Assets<Image>>,
    held: Res<HeldAreas>,
    time: Res<Time>,
    player: Query<&Transform, (With<CurrentPlayerMarker>, Without<PortalCamera>)>,
    render_distance: Option<Res<RenderDistance>>,
    server_limit: Option<Res<ServerRenderDistanceLimit>>,
    weather: Option<Res<ClientWeather>>,
    mut commands: Commands,
) {
    let Ok((main_transform, main_projection, main_camera, main_tonemapping, main_hdr, main_fog)) =
        main.single()
    else {
        return;
    };
    let overcast = Overcast::current(weather.as_deref());
    // The player's own chunks, as the server sends them (`ChunkReach`), from its predicted
    // position: crossing a chunk border, they may be one chunk ahead of those sent for a few
    // frames, as the player's own fog is
    let player_chunks = player
        .single()
        .ok()
        .zip(render_distance)
        .map(|(player, render)| {
            let distance = granted_render_distance(Some(&render), server_limit.as_deref());
            (
                world_position_to_chunk_position(player.translation),
                distance as i32,
            )
        });
    let portals = shown.get(world_map.blocks.portals());
    let depth = recursion.0.clamp(1, PORTAL_RECURSION);
    let slots: Vec<usize> = drawn.0.values().map(|drawn| drawn.slot).collect();
    for drawn in drawn.0.values() {
        let Some(views) = &drawn.views else {
            continue;
        };
        // The size of the images, the player's camera's picture's
        let Some(size) = images.get(&views.images[0]).map(Image::size) else {
            continue;
        };
        let open = portals
            .get(drawn.portal.owner, drawn.portal.color)
            .and_then(|portal| Some((portal, portals.twin(portal)?, portals.through(portal)?)));
        // Where each level's camera stands, if it draws, the player's camera first
        let mut eyes = vec![Some(Eye {
            transform: *main_transform,
            projection: main_projection.clone(),
            fog: main_fog.cloned(),
            behind_twin: false,
            rect: URect::from_corners(UVec2::ZERO, size),
        })];
        for (index, entity) in views.cameras.iter().enumerate() {
            let level = index + 1;
            let Ok((
                entity,
                mut transform,
                mut projection,
                mut camera,
                mut tonemapping,
                fog,
                _,
                mut fog_reach,
                _,
                mut drawn_at,
                dormant,
            )) = cameras.get_mut(*entity)
            else {
                eyes.push(None);
                continue;
            };
            let seen = match (&eyes[index], open) {
                (Some(eye), Some((portal, twin, through))) if level <= depth => {
                    (sees(&eye.transform, &eye.projection, portal)
                        && (!eye.behind_twin || in_front_of_twin(portal, twin))
                        && !beyond_fog(eye.transform.translation, eye.fog.as_ref(), portal))
                    .then_some((eye, portal, twin, through))
                }
                _ => None,
            };
            // and only where its portal is on the screen of the camera above, within what that
            // one draws: a portal seen through another only through a part of its opening off
            // that one's is not drawn
            let seen = seen.and_then(|(eye, portal, twin, through)| {
                let rect = opening_rect(&eye.transform, &eye.projection, portal, size, eye.rect)?;
                Some((eye, portal, twin, through, rect))
            });
            let now = time.elapsed_secs();
            if seen.is_some() {
                drawn_at.0 = now;
            }
            // Out of sight, it stays ready to draw a while, its portal still open at a level drawn
            let ready = seen.is_none()
                && camera.is_active
                && open.is_some()
                && level <= depth
                && now - drawn_at.0 < DORMANT_FOR;
            let active = seen.is_some() || ready;
            if camera.is_active != active {
                camera.is_active = active;
            }
            if ready != dormant {
                if ready {
                    commands.entity(entity).insert(Dormant);
                } else {
                    commands.entity(entity).remove::<Dormant>();
                }
            }
            let Some((above, portal, twin, through, rect)) = seen else {
                fog_reach.0 = None;
                eyes.push(None);
                continue;
            };
            draw_only(&mut camera, size, rect);
            *transform =
                Transform::from_matrix(Mat4::from(through * above.transform.compute_affine()));
            if let Projection::Perspective(perspective) = main_projection {
                *projection =
                    Projection::Perspective(portal_projection(perspective, &transform, twin));
            }
            camera.clear_color = main_camera.clear_color;
            // Without HDR, each material tonemaps what it draws, and the portal only copies its
            // image: the image must be tonemapped already, as the rest of the screen is. With
            // HDR, the main camera tonemaps the whole screen, the portals included, once
            tonemapping.set_if_neq(if main_hdr {
                Tonemapping::None
            } else {
                *main_tonemapping
            });
            // The fog depends on how far the camera is from the twin and on where it looks, which
            // change as the player moves: it is set on every frame the camera draws
            let behind = above
                .transform
                .translation
                .distance(portal.frame().translation.into());
            let new_fog = main_fog.map(|main_fog| {
                let wide = match main_projection {
                    Projection::Perspective(perspective) => half_diagonal(perspective),
                    _ => FRAC_PI_2,
                };
                let key = (twin.chunk(), twin.normal().round().as_ivec3());
                let shells = held.shells(key.0, key.1);
                let target = held_reach(twin, *transform.forward(), wide, player_chunks, shells);
                let reach = fog_reach.ease(key, target, time.delta_secs());
                portal_fog(main_fog, behind, reach, overcast)
            });
            match (&new_fog, fog) {
                (Some(new_fog), Some(mut fog)) => *fog = new_fog.clone(),
                (Some(new_fog), None) => {
                    commands.entity(entity).insert(new_fog.clone());
                }
                (None, Some(_)) => {
                    commands.entity(entity).remove::<DistanceFog>();
                }
                (None, None) => {}
            }
            eyes.push(Some(Eye {
                transform: *transform,
                projection: projection.clone(),
                fog: new_fog,
                behind_twin: true,
                rect,
            }));
        }

        // What each camera that draws sees of its own portal: the level below if it draws
        for (index, entity) in views.cameras.iter().enumerate() {
            let level = index + 1;
            let (Some(eye), Ok((.., mut layers, _, elsewhere, _, _))) =
                (&eyes[level], cameras.get_mut(*entity))
            else {
                continue;
            };
            let deeper = eyes.get(level + 1).is_some_and(Option::is_some);
            let own = if deeper {
                OwnView::Deeper(level)
            } else if beyond_fog(eye.transform.translation, eye.fog.as_ref(), &drawn.portal) {
                OwnView::Hidden
            } else {
                OwnView::Colour
            };
            // and, seeing another world, its sky (`elsewhere`)
            let own = camera_layers(drawn.slot, own, slots.iter().copied());
            layers.set_if_neq(with_sky_layer(&own, elsewhere.copied()));
        }
    }
}

/// Has the portal cameras sort nothing into the clusters of their views (`ClusterConfig::None`)
/// while the world has nothing Bevy clusters: no point, spot or rect light, light probe or
/// decal (the sun is not clustered, nor the environment map a camera holds). The 4,096
/// clusters of each portal camera's view were made empty, extracted and written to the GPU
/// every frame, for nothing. Once a point light is about (an explosion's flash, a spell, an
/// engine's glow), they cluster again as Bevy's default does.
#[allow(clippy::type_complexity)]
pub(super) fn cluster_portal_views_with_lights(
    lights: Query<
        (),
        Or<(
            With<PointLight>,
            With<SpotLight>,
            With<RectLight>,
            With<LightProbe>,
            With<ClusteredDecal>,
        )>,
    >,
    cameras: Query<(Entity, Has<ClusterConfig>), With<PortalCamera>>,
    mut commands: Commands,
) {
    let lit = !lights.is_empty();
    for (camera, unclustered) in &cameras {
        if lit && unclustered {
            commands.entity(camera).remove::<ClusterConfig>();
        } else if !lit && !unclustered {
            commands.entity(camera).insert(ClusterConfig::None);
        }
    }
}

/// Gives the open portals new images when the size of the window or the render scale changed,
/// to their cameras and the surfaces showing their views.
pub(super) fn resize_portal_images(
    windows: Query<&Window, With<PrimaryWindow>>,
    graphics: Option<Res<GraphicsSettings>>,
    mut drawn: ResMut<DrawnPortals>,
    mut targets: Query<&mut RenderTarget, With<PortalCamera>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<PortalMaterial>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let size = portal_image_size(window, graphics.as_deref());
    for views in drawn
        .0
        .values_mut()
        .filter_map(|drawn| drawn.views.as_mut())
    {
        if images.get(&views.images[0]).map(Image::size) == Some(size) {
            continue;
        }
        views.images = [(); 2].map(|_| images.add(portal_image(size)));
        for level in 1..=PORTAL_RECURSION {
            let image = views.image(level).clone();
            if let Ok(mut target) = targets.get_mut(views.cameras[level - 1]) {
                *target = RenderTarget::Image(image.clone().into());
            }
            if let Some(mut material) = materials.get_mut(&views.materials[level - 1]) {
                material.image = Some(image);
            }
        }
    }
}

/// The angle from the axis of the view of `projection` to its corners.
pub(super) fn half_diagonal(projection: &PerspectiveProjection) -> f32 {
    let tan = (projection.fov / 2.0).tan();
    (tan * (1.0 + projection.aspect_ratio * projection.aspect_ratio).sqrt()).atan()
}

/// How far past the middle of `twin` the chunks the client holds reach, in blocks, as a camera
/// looking out of it `forward`, its view `half_diagonal` wide, can see them. The client holds
/// the chunks the server sends around the twin, of which it shows `held` shells whole
/// (`held::HeldArea::shells`: the view radius, or the player's render distance once the portal
/// is approached, and fewer while they come), and, when the twin is among them, the player's
/// own: those within its render distance of the chunk `player.0`, `player.1`. Each is a box of
/// chunks, `vertical_render_distance` high, whose reach is that of its nearest face, and is the
/// larger of the two. A face is as far as the view can see it: its distance over the cosine of
/// the smallest angle between the view and the way to the face, so that a side the view can
/// never point at counts for more, and one it cannot turn to at all, or that lies behind the
/// twin, where nothing is drawn, not at all. The top and bottom of the player's box, and of the
/// box around the twin once it is as high, count only nearer than they are to the player at
/// most (`vertical_render_distance` chunks), which the player's own fog does not count either
/// (`underwater.rs`): a level view through a close twin, or through the render distance of an
/// approached one, is not clamped by them, as the player's is not. A box reaching the bedrock,
/// at y = 0, has no bottom: nothing is seen under it. A ray crosses the opening up to
/// `OPENING_REACH` from its middle, so each face counts that much nearer. Through a close twin,
/// or the whole render distance of an approached one, the reach is the player's render
/// distance or more, and the portal camera gets the player's fog (`portal_fog`). With nothing
/// held, it is 0: the view is fog.
pub(super) fn held_reach(
    twin: &Portal,
    forward: Vec3,
    half_diagonal: f32,
    player: Option<(IVec3, i32)>,
    held: Option<i32>,
) -> f32 {
    let middle = Vec3::from(twin.frame().translation);
    let player_height = |distance: i32| (vertical_render_distance(distance) * CHUNK_SIZE) as f32;
    let sent = held.map(|shells| {
        let uncounted_from = match player {
            Some((_, distance))
                if vertical_render_distance(shells) >= vertical_render_distance(distance) =>
            {
                player_height(distance)
            }
            _ => f32::INFINITY,
        };
        (twin.chunk(), shells, uncounted_from)
    });
    let own = player
        .filter(|&(center, distance)| within_render_distance(twin.chunk(), center, distance))
        .map(|(center, distance)| (center, distance, player_height(distance)));
    [sent, own]
        .into_iter()
        .flatten()
        .map(|(center, radius, uncounted_from)| {
            let vertical = vertical_render_distance(radius);
            let reach = IVec3::new(radius, vertical, radius);
            let low = ((center - reach) * CHUNK_SIZE).as_vec3();
            let high = ((center + reach + 1) * CHUNK_SIZE).as_vec3();
            let counted = |distance: f32| {
                if distance < uncounted_from {
                    distance
                } else {
                    f32::INFINITY
                }
            };
            // Under the bedrock nothing is seen: a box reaching it has no bottom
            let below = if low.y > 0.0 {
                counted(middle.y - low.y)
            } else {
                f32::INFINITY
            };
            [
                (Vec3::NEG_X, middle.x - low.x),
                (Vec3::X, high.x - middle.x),
                (Vec3::NEG_Z, middle.z - low.z),
                (Vec3::Z, high.z - middle.z),
                (Vec3::NEG_Y, below),
                (Vec3::Y, counted(high.y - middle.y)),
            ]
            .into_iter()
            .filter(|(outward, _)| outward.dot(twin.normal()) > -0.5)
            .map(|(outward, distance)| {
                let off = (forward.angle_between(outward) - half_diagonal).max(0.0);
                if off < FRAC_PI_2 {
                    (distance - OPENING_REACH).max(0.0) / off.cos()
                } else {
                    f32::INFINITY
                }
            })
            .fold(f32::INFINITY, f32::min)
        })
        .fold(0.0, f32::max)
}

/// How fast the reach of a portal camera's fog grows as the chunks around the twin come, in
/// blocks a second: the view opens over a second or two instead of jumping a chunk at a time.
pub(super) const FOG_GROWTH: f32 = 96.0;

/// The reach of a portal camera's fog (`held_reach`) `dt` seconds after it was `previous`, now
/// that the chunks held reach `target`: it grows towards it at `FOG_GROWTH`, never popping out,
/// and closes in at once, never showing a hole. A camera that starts drawing (`previous` is
/// `None`) takes it at once: nothing was seen of it.
pub(super) fn eased_reach(previous: Option<f32>, target: f32, dt: f32) -> f32 {
    match previous {
        Some(previous) if previous < target => (previous + FOG_GROWTH * dt).min(target),
        _ => target,
    }
}

/// The reach of the fog of a portal camera while it draws (`eased_reach`), with the twin it
/// looks out of, by its chunk and facing: out of another twin, it starts anew.
#[derive(Component, Default)]
pub(super) struct FogReach(Option<((IVec3, IVec3), f32)>);

impl FogReach {
    /// The reach of the fog out of the twin `twin` (its chunk and facing), `dt` seconds on, the
    /// chunks held reaching `target` (`eased_reach`).
    pub(super) fn ease(&mut self, twin: (IVec3, IVec3), target: f32, dt: f32) -> f32 {
        let previous = self
            .0
            .and_then(|(from, reach)| (from == twin).then_some(reach));
        let reach = eased_reach(previous, target, dt);
        self.0 = Some((twin, reach));
        reach
    }
}

/// The fog of the camera of a portal whose player's camera, of fog `main`, stands `behind` blocks
/// from the portal, which puts the portal camera as far from the twin: it ends and starts behind
/// the twin as the player's does under `overcast` with the chunks shown up to `reach`, where the
/// chunks held around the twin end (`held_reach`): at `reach` under a clear sky, nearer in rain.
/// Never farther than the player's: a player sees no farther through a portal than around
/// itself, and under water the fog of the water, between the eye and the portal, stays as near.
pub(super) fn portal_fog(
    main: &DistanceFog,
    behind: f32,
    reach: f32,
    overcast: Overcast,
) -> DistanceFog {
    let (fog_start, fog_end) = overcast.fog_range(reach);
    let falloff = match main.falloff {
        FogFalloff::Linear { start, end } => FogFalloff::Linear {
            start: start.min(behind + fog_start),
            end: end.min(behind + fog_end),
        },
        ref other => other.clone(),
    };
    DistanceFog {
        falloff,
        ..main.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLEAR: Overcast = Overcast {
        level: 0.,
        storm: 0.,
    };
    use shared::world::{FaceDirection, PortalColor, PORTAL_VIEW_RADIUS};

    /// The chunks sent around a twin while its portal is not approached, all held.
    const SENT: Option<i32> = Some(PORTAL_VIEW_RADIUS);

    /// A portal's image is a texture of the GPU only, the window's size, which a camera draws
    /// into and a material reads: no pixels to copy to the render world and upload.
    #[test]
    fn a_portal_image_has_no_pixels_on_the_cpu() {
        let image = portal_image(UVec2::new(2560, 1440));
        assert!(image.data.is_none());
        assert_eq!(image.size(), UVec2::new(2560, 1440));
        assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba16Float);
        let usage = image.texture_descriptor.usage;
        assert!(usage.contains(TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING));
        // The main world keeps it, whose size `resize_portal_images` reads
        assert!(image.asset_usage.contains(RenderAssetUsages::MAIN_WORLD));
    }

    fn linear(color: Color, start: f32, end: f32) -> DistanceFog {
        DistanceFog {
            color,
            falloff: FogFalloff::Linear { start, end },
            ..default()
        }
    }

    fn falloff(fog: &DistanceFog) -> (f32, f32) {
        let FogFalloff::Linear { start, end } = fog.falloff else {
            panic!("a linear fog");
        };
        (start, end)
    }

    /// A twin on the west face of a wall at x = 20, opening onto the chunk (1, 0, 0): the
    /// chunks sent around it reach x = -48 to the west, z = -64 and 80 to the sides.
    fn twin() -> Portal {
        Portal {
            owner: 1,
            color: PortalColor::Orange,
            anchor: IVec3::new(20, 10, 5),
            face: FaceDirection::MinusX,
            up: FaceDirection::PlusY,
        }
    }

    /// How far the middle of the twin is from z = 144, the south edge of the player's chunks
    /// around the chunk (0, 0, 0) with a render distance of 8.
    fn to_the_south_edge() -> f32 {
        144.0 - twin().frame().translation.z
    }

    /// The half-diagonal of the view of the player's camera on a 16:9 screen.
    fn wide() -> f32 {
        half_diagonal(&PerspectiveProjection {
            fov: 60f32.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            ..default()
        })
    }

    fn assert_near(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-3, "{a} against {b}");
    }

    /// The player's camera looking north (-Z) from `eye`, on a 16:9 screen.
    fn looking_north(eye: Vec3) -> (Transform, Projection) {
        (
            Transform::from_translation(eye),
            Projection::Perspective(PerspectiveProjection {
                fov: 60f32.to_radians(),
                aspect_ratio: 16.0 / 9.0,
                ..default()
            }),
        )
    }

    /// A portal facing south (+Z) on a wall at z = 0, its middle at (1, 11.5, 0).
    fn facing_south() -> Portal {
        Portal {
            owner: 1,
            color: PortalColor::Blue,
            anchor: IVec3::new(0, 10, -1),
            face: FaceDirection::PlusZ,
            up: FaceDirection::PlusY,
        }
    }

    const SCREEN: UVec2 = UVec2::new(1600, 900);

    fn screen() -> URect {
        URect::from_corners(UVec2::ZERO, SCREEN)
    }

    #[test]
    fn a_portal_camera_draws_the_part_of_the_screen_its_opening_covers() {
        let portal = facing_south();
        let middle = Vec3::from(portal.frame().translation);
        let (transform, projection) = looking_north(middle + Vec3::new(0.0, 0.0, 20.0));
        let rect = opening_rect(&transform, &projection, &portal, SCREEN, screen()).unwrap();
        // Straight ahead, in the middle of the screen, far smaller than it
        assert!(rect.contains(SCREEN / 2), "{rect:?}");
        assert!(
            rect.size().x * rect.size().y * 10 < SCREEN.x * SCREEN.y,
            "{rect:?}"
        );
        // Every corner of the opening, seen from there, is inside it
        let clip_from_world =
            projection.get_clip_from_view() * transform.compute_affine().inverse();
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = portal.frame().transform_point3(Vec3::new(
                x * PORTAL_WIDTH as f32 / 2.0,
                y * PORTAL_HEIGHT as f32 / 2.0,
                0.0,
            ));
            let clip = clip_from_world * corner.extend(1.0);
            let ndc = clip.xy() / clip.w;
            let pixel = Vec2::new(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * SCREEN.as_vec2();
            assert!(rect.as_rect().contains(pixel), "{pixel} out of {rect:?}");
        }
        // Within the part the camera above draws, if it draws only a part
        let left = URect::from_corners(UVec2::ZERO, UVec2::new(800, 900));
        let within = opening_rect(&transform, &projection, &portal, SCREEN, left).unwrap();
        assert_eq!(within, rect.intersect(left));
        // and not at all if that part is off the opening
        let corner = URect::from_corners(UVec2::ZERO, UVec2::new(100, 100));
        assert_eq!(
            opening_rect(&transform, &projection, &portal, SCREEN, corner),
            None
        );
    }

    #[test]
    fn a_portal_off_the_screen_is_drawn_nowhere_and_one_around_the_eye_everywhere() {
        let portal = facing_south();
        let middle = Vec3::from(portal.frame().translation);
        // Far to the side of the view
        let (transform, projection) = looking_north(middle + Vec3::new(60.0, 0.0, 20.0));
        assert_eq!(
            opening_rect(&transform, &projection, &portal, SCREEN, screen()),
            None
        );
        // The eye in the opening, passing through: the whole of what the camera above draws
        let (transform, projection) = looking_north(middle + Vec3::new(0.0, 0.0, 0.05));
        assert_eq!(
            opening_rect(&transform, &projection, &portal, SCREEN, screen()),
            Some(screen())
        );
    }

    /// A camera that draws a part of its view under an oblique near plane, a portal camera's,
    /// gives each point of the part the depth and the pixel the whole view gives it.
    #[test]
    fn a_part_of_an_oblique_view_has_the_depths_of_the_whole() {
        let perspective = PerspectiveProjection {
            fov: 60f32.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            near_clip_plane: Vec3::new(0.3, -0.2, -1.0).normalize().extend(-2.0),
            near: 2.0,
            ..default()
        };
        let sub_view = SubCameraView {
            full_size: SCREEN,
            offset: Vec2::new(400.0, 200.0),
            size: UVec2::new(480, 320),
        };
        let whole = perspective.get_clip_from_view();
        let part = cropped_clip_from_view(&perspective, &sub_view);
        let pixel = |ndc: Vec3, size: Vec2| Vec2::new(ndc.x + 1.0, 1.0 - ndc.y) * 0.5 * size;
        for point in [
            Vec3::new(0.5, 0.2, -10.0),
            Vec3::new(-1.0, 0.8, -40.0),
            Vec3::new(2.0, -0.5, -300.0),
        ] {
            let (whole, part) = (whole.project_point3(point), part.project_point3(point));
            assert!((whole.z - part.z).abs() < 1e-6, "{whole} against {part}");
            let (in_whole, in_part) = (
                pixel(whole, SCREEN.as_vec2()),
                sub_view.offset + pixel(part, sub_view.size.as_vec2()),
            );
            assert!(
                in_whole.distance(in_part) < 1e-2,
                "{in_whole} against {in_part}"
            );
        }
    }

    #[test]
    fn the_half_diagonal_of_a_view_reaches_its_corners() {
        // tan 30° · √(1 + (16/9)²) = tan 49.66°
        assert!((wide().to_degrees() - 49.66).abs() < 0.01, "{}", wide());
    }

    #[test]
    fn through_a_far_twin_the_chunks_end_where_those_sent_around_it_end() {
        let twin = twin();
        assert_eq!(twin.chunk(), IVec3::new(1, 0, 0));
        // Looking west out of it, the west edge of the chunks sent, 68 blocks away, comes
        // first: the sides, some 70 and 75 blocks away, are only seen askew
        assert_near(
            held_reach(&twin, Vec3::NEG_X, wide(), None, SENT),
            68.0 - OPENING_REACH,
        );
        // The player is too far for its own chunks to be around the twin
        let far = Some((IVec3::new(20, 0, 0), 8));
        assert_near(
            held_reach(&twin, Vec3::NEG_X, wide(), far, SENT),
            68.0 - OPENING_REACH,
        );
    }

    #[test]
    fn through_a_close_twin_the_chunks_are_the_players_own() {
        // The player's own chunks, within its render distance of 8 of the chunk (0, 0, 0),
        // reach x = -128 to the west, z = -128 and 144 to the sides, which the view sees no more
        // directly than 40° off
        let own = Some((IVec3::ZERO, 8));
        let reach = held_reach(&twin(), Vec3::NEG_X, wide(), own, SENT);
        assert_near(reach, 148.0 - OPENING_REACH);
        // The player's fog reaches no farther: the portal camera gets it as it is
        let main = linear(SKY_COLOR, 0.6 * 128.0, 128.0);
        assert_eq!(
            falloff(&portal_fog(&main, 0.05, reach, CLEAR)),
            (0.6 * 128.0, 128.0)
        );
    }

    #[test]
    fn a_side_of_the_chunks_counts_as_much_as_the_view_can_turn_to_it() {
        let own = Some((IVec3::ZERO, 8));
        // Looking out of the twin 60° to the south, the wide view reaches straight south
        let askew = Vec3::new(-0.5, 0.0, 3f32.sqrt() / 2.0);
        assert_near(
            held_reach(&twin(), askew, wide(), own, SENT),
            to_the_south_edge() - OPENING_REACH,
        );
        // A view 10° wide sees the south no more directly than 20° off
        let narrow = 10f32.to_radians();
        assert_near(
            held_reach(&twin(), askew, narrow, own, SENT),
            (to_the_south_edge() - OPENING_REACH) / 20f32.to_radians().cos(),
        );
    }

    #[test]
    fn the_edge_of_the_chunks_behind_the_twin_is_never_seen() {
        // The player's chunks end 12 blocks behind the twin, at x = 32: a view all but along
        // the twin could turn to that edge, but nothing behind the twin is drawn
        let own = Some((IVec3::new(-7, 0, 0), 8));
        let along = Vec3::new(-0.05, 0.0, 1.0).normalize();
        assert_near(
            held_reach(&twin(), along, wide(), own, SENT),
            to_the_south_edge() - OPENING_REACH,
        );
    }

    /// A twin on a ceiling at `y`, opening down.
    fn ceiling(y: i32) -> Portal {
        Portal {
            owner: 1,
            color: PortalColor::Orange,
            anchor: IVec3::new(0, y, 0),
            face: FaceDirection::MinusY,
            up: FaceDirection::PlusZ,
        }
    }

    #[test]
    fn looking_down_out_of_a_far_ceiling_twin_the_chunks_end_at_the_bottom_of_those_sent() {
        // Its plane y = 150, opening onto the chunk (0, 9, 0): the chunks sent around it reach
        // y = 80 below, 70 blocks under its middle
        let ceiling = ceiling(150);
        assert_eq!(ceiling.chunk(), IVec3::new(0, 9, 0));
        assert_near(ceiling.frame().translation.y, 150.0);
        // The bottom, straight ahead, comes before the sides, some 65 blocks away but askew
        assert_near(
            held_reach(&ceiling, Vec3::NEG_Y, wide(), None, SENT),
            70.0 - OPENING_REACH,
        );
    }

    #[test]
    fn chunks_down_to_the_bedrock_have_no_bottom_to_see() {
        // Its plane y = 40: the chunks sent reach y = -32, under the bedrock at y = 0, which
        // closes the world. Only the sides count, 64 and more blocks away, seen 40° off at most
        let reach = held_reach(&ceiling(40), Vec3::NEG_Y, wide(), None, SENT);
        assert!(
            reach > (64.0 - OPENING_REACH) / 40f32.to_radians().cos(),
            "{reach}"
        );
    }

    #[test]
    fn the_bottom_of_the_players_chunks_counts_where_it_is_nearer_than_around_the_player() {
        // A render distance of 8 around the chunk (0, 10, 0) reaches y = 32: 118 blocks under
        // the twin, nearer than the 128 the player's own fog takes for granted, and farther
        // than the chunks sent
        let deep = Some((IVec3::new(0, 10, 0), 8));
        assert_near(
            held_reach(&ceiling(150), Vec3::NEG_Y, wide(), deep, SENT),
            118.0 - OPENING_REACH,
        );
        // Around the chunk (0, 14, 0), it reaches y = 96, 54 blocks under: the chunks sent
        // reach farther
        let shallow = Some((IVec3::new(0, 14, 0), 8));
        assert_near(
            held_reach(&ceiling(150), Vec3::NEG_Y, wide(), shallow, SENT),
            70.0 - OPENING_REACH,
        );
    }

    #[test]
    fn the_top_and_bottom_of_the_players_chunks_clamp_no_level_view() {
        // A render distance of 12 reaches 8 chunks up and down, 128 blocks: the twin in the
        // player's chunk has them 132.5 and 139.5 blocks away, which the player's own fog does
        // not count either. The west edge, 212 blocks away, is the reach
        let own = Some((IVec3::ZERO, 12));
        assert_near(
            held_reach(&twin(), Vec3::NEG_X, wide(), own, SENT),
            212.0 - OPENING_REACH,
        );
    }

    #[test]
    fn a_portal_cameras_fog_ends_where_the_chunks_held_end_behind_the_twin() {
        let main = linear(SKY_COLOR, 0.6 * 384.0, 384.0);
        let fog = portal_fog(&main, 5.0, 68.0, CLEAR);
        assert_eq!(fog.color, SKY_COLOR);
        assert_eq!(falloff(&fog), (5.0 + 0.6 * 68.0, 5.0 + 68.0));
    }

    #[test]
    fn in_rain_a_portal_cameras_fog_closes_in_behind_the_twin_as_the_players_does() {
        let rain = Overcast {
            level: 1.,
            storm: 0.,
        };
        // The player's fog in rain, with a render distance of 24 chunks
        let (start, end) = rain.fog_range(384.0);
        let main = linear(SKY_COLOR, start, end);
        let (twin_start, twin_end) = rain.fog_range(68.0);
        assert!(twin_end < 68.0 && twin_start < 0.6 * twin_end);
        assert_eq!(
            falloff(&portal_fog(&main, 5.0, 68.0, rain)),
            (5.0 + twin_start, 5.0 + twin_end)
        );
        // Through a close twin, the player's own
        assert_eq!(falloff(&portal_fog(&main, 0.05, 400.0, rain)), (start, end));
    }

    #[test]
    fn under_water_or_with_a_short_render_distance_a_portal_cameras_fog_is_the_players() {
        let water = linear(Color::srgb_u8(30, 62, 130), 2.0, 16.0);
        assert_eq!(falloff(&portal_fog(&water, 5.0, 68.0, CLEAR)), (2.0, 16.0));
        let short = linear(SKY_COLOR, 0.6 * 32.0, 32.0);
        assert_eq!(
            falloff(&portal_fog(&short, 5.0, 68.0, CLEAR)),
            (0.6 * 32.0, 32.0)
        );
    }

    #[test]
    fn through_a_twin_partly_held_the_fog_ends_where_the_shells_shown_end() {
        // Two shells shown around the twin's chunk (1, 0, 0): they end at x = -16, 36 blocks
        // west of it, nearer than the view radius's 68
        assert_near(
            held_reach(&twin(), Vec3::NEG_X, wide(), None, Some(2)),
            36.0 - OPENING_REACH,
        );
        // Nothing shown: the view is fog
        assert_eq!(held_reach(&twin(), Vec3::NEG_X, wide(), None, None), 0.0);
        // The player's own chunks around a close twin count all the same
        let own = Some((IVec3::ZERO, 8));
        assert_near(
            held_reach(&twin(), Vec3::NEG_X, wide(), own, None),
            148.0 - OPENING_REACH,
        );
    }

    #[test]
    fn through_the_render_distance_of_an_approached_twin_the_fog_is_the_players() {
        // The player 19 chunks away, its render distance of 8 shown around the twin: the west
        // edge is 132 blocks away; the top, 132.5 blocks above, is as high as the player's own,
        // which its fog does not count either
        let far = Some((IVec3::new(20, 0, 0), 8));
        let reach = held_reach(&twin(), Vec3::NEG_X, wide(), far, Some(8));
        assert_near(reach, 132.0 - OPENING_REACH);
        let main = linear(SKY_COLOR, 0.6 * 128.0, 128.0);
        assert_eq!(
            falloff(&portal_fog(&main, 0.05, reach, CLEAR)),
            (0.6 * 128.0, 128.0)
        );
        // At 12, 196 blocks west, the top 8 chunks up still not counted
        let far = Some((IVec3::new(30, 0, 0), 12));
        let reach = held_reach(&twin(), Vec3::NEG_X, wide(), far, Some(12));
        assert_near(reach, 196.0 - OPENING_REACH);
        // Seven shells of it, not as high yet as the player's: their top counts
        let reach = held_reach(&twin(), Vec3::NEG_X, wide(), far, Some(7));
        assert!(reach < 7.0 * 16.0 + 20.0, "{reach}");
    }

    #[test]
    fn a_portal_cameras_fog_opens_smoothly_and_closes_at_once() {
        // Starting to draw, at once
        assert_eq!(eased_reach(None, 130.0, 0.016), 130.0);
        // Growing, at FOG_GROWTH a second, up to the chunks held
        assert_near(eased_reach(Some(36.0), 130.0, 0.1), 36.0 + FOG_GROWTH * 0.1);
        assert_eq!(eased_reach(Some(129.0), 130.0, 0.1), 130.0);
        // A frame never grows it by more than a few blocks
        let mut reach = Some(0.0);
        let mut frames = 0;
        while reach < Some(130.0) {
            let next = eased_reach(reach, 130.0, 1.0 / 60.0);
            assert!(next - reach.unwrap() <= FOG_GROWTH / 60.0 + 1e-3);
            reach = Some(next);
            frames += 1;
        }
        assert!(frames > 60, "{frames}");
        // Closing in, at once
        assert_eq!(eased_reach(Some(130.0), 36.0, 0.016), 36.0);
    }

    #[test]
    fn out_of_another_twin_the_fog_starts_anew() {
        let (a, b) = ((IVec3::ZERO, IVec3::X), (IVec3::new(9, 0, 0), IVec3::X));
        let mut fog = FogReach::default();
        assert_eq!(fog.ease(a, 36.0, 0.1), 36.0);
        // Out of the same twin, it grows
        assert_near(fog.ease(a, 130.0, 0.1), 36.0 + FOG_GROWTH * 0.1);
        // Out of another, it takes what that one's chunks reach at once
        assert_eq!(fog.ease(b, 130.0, 0.1), 130.0);
    }
}
