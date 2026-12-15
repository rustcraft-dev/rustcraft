//! The scope of the portal gun (`docs/rfcs/portal-far.md`, section 6, decision D3). Seen from
//! afar, a pixel of the screen covers tens of blocks: a far shot cannot be aimed to the block. While
//! the player holds the zoom key with the gun and aims past its near reach, a viewfinder opens in
//! the middle of the screen: a camera stands `SCOPE_BACK` blocks back from where the far trace
//! ends, looking down the ray, and shows the true blocks there, whose chunks the server sends
//! (`ChunkReach::aiming`). It stays put while the aim moves, a reticle following the aim in it,
//! and moves to the new end once the aim rests `REST_SECS`.
//!
//! The face under the reticle, among the chunks the client holds, is the one picked: each input
//! carries it with where the viewfinder looks (`PlayerFrameInput::scope`), and the server lands
//! a far shot on it if it is near the end of its own trace (`FarTrace::picked`).
//!
//! The camera is a portal camera of the first level with no portal of its own: it gets the sky,
//! the bending of a round world and the view into another world (`elsewhere`) as one does. A
//! touch screen has no zoom key: the scope never opens there.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use shared::messages::PlayerId;
use shared::players::blocks::PORTAL_GUN_REACH;
use shared::players::{Player, ViewMode};
use shared::world::portal_far::{self, FarEnd, ScopeAim, ScopePick, PICK_REACH};
use shared::world::{
    aim_ray, world_position_to_chunk_position, FaceDirectionExt, Globes, ItemId, PortalColor,
    SCOPE_RADIUS,
};
use shared::CHUNK_SIZE;

use super::approach::Approach;
use super::camera::{portal_image, portal_image_size};
use super::elsewhere::{with_sky_layer, Elsewhere};
use super::{camera_layers, DrawnPortals, OwnView, PortalCamera};
use crate::camera::{CameraController, Zoom};
use crate::network::buffered_client::CurrentFrameInputs;
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::ui::hud::hotbar::Hotbar;
use crate::ui::hud::UIMode;
use crate::world::rendering::climate::WorldBiomes;
use crate::world::solar::SolarSight;
use crate::world::{ClientWorldMap, GraphicsSettings};

/// How far back from where it looks the camera of the viewfinder stands, in blocks.
pub const SCOPE_BACK: f32 = 40.0;
/// The field of view of the viewfinder, in degrees: some 11 blocks across where it looks.
const SCOPE_FOV_DEGREES: f32 = 16.0;
/// How long the aim rests before the viewfinder moves to where it ends, in seconds.
pub const REST_SECS: f32 = 0.3;
/// The most the aim turns in a frame while it rests, in radians: under a pixel of the zoomed view.
const REST_TURN: f32 = 2.5e-4;
/// How far the end of the aim must be from where the viewfinder looks for it to move, in blocks.
const MOVE_SLACK: f32 = 1.5;
/// How often the far trace is traced again while the aim does not move, in seconds: the planets
/// move, and the chunks come.
const RETRACE_SECS: f32 = 0.25;
/// How often it is traced at most while the aim moves, in seconds: a trace grazing a plain reads
/// hundreds of columns of the generation, some milliseconds.
const MOVING_RETRACE_SECS: f32 = 0.1;
/// The share of the height of the window the viewfinder takes.
const INSET_SHARE: f32 = 0.42;
/// The ring around the viewfinder and the bars of its reticle, in logical px.
const RING: f32 = 3.0;
const BAR_LENGTH: f32 = 14.0;
const BAR_THICKNESS: f32 = 2.0;
/// How far behind where it looks the chunks around it end, as the server sends them
/// (`SCOPE_RADIUS`), at the least: the fog of the viewfinder ends there.
const HELD_BEYOND: f32 = (SCOPE_RADIUS * CHUNK_SIZE) as f32 - CHUNK_SIZE as f32 / 2.0;

/// The owner of the camera of the viewfinder, as a portal camera: no player's.
const SCOPE_OWNER: PlayerId = PlayerId::MAX;

/// What the scope of the local player's portal gun sees and aims at.
#[derive(Resource, Default, Debug)]
pub struct Scope {
    /// The end of the far trace under the crosshair, in the map, and the way of the ray there:
    /// none while the gun aims within its near reach or at nothing.
    pub aim: Option<(Vec3, Vec3)>,
    /// Where the viewfinder looks, and the way it looks: the end of the trace the aim rested
    /// on. None while the scope is closed.
    pub view: Option<(Vec3, Vec3)>,
    /// Where the aim is in the viewfinder, from -1 to 1 across its width, up positive: none
    /// when it is out of it.
    pub reticle: Option<Vec2>,
    /// The face under the reticle, among the chunks the client holds.
    pub pick: Option<ScopePick>,
    /// How long the aim has rested, and the ray it rests on.
    rest: f32,
    ray: Option<(Vec3, Vec3)>,
    /// The ray last traced, and how long ago.
    traced: Option<(Vec3, Vec3)>,
    since_traced: f32,
}

/// The camera of the viewfinder.
#[derive(Component)]
pub struct ScopeCamera;

/// The viewfinder on the screen, and its reticle.
#[derive(Component)]
pub struct ScopeInset;
#[derive(Component)]
pub struct ScopeReticle;

/// The way from `eye` to `at`, both points of the map, as a way of the map at `eye`: straight in
/// the picture of a round world (`Sheets::on_ball`), as what is drawn is seen and as the rays of
/// `portal_far::aimed` go.
pub fn way_between(globes: &Globes, eye: Vec3, at: Vec3) -> Vec3 {
    let way = match globes.at(eye) {
        Some(sheets) if sheets.holds(at) => {
            let (from, turn, _) = sheets.on_ball(eye);
            let (to, _, _) = sheets.on_ball(at);
            (turn.inverse() * (to - from)).as_vec3()
        }
        _ => at - eye,
    };
    way.normalize_or_zero()
}

/// Where the camera of the viewfinder looking at `at` along `way` stands, and how it is turned.
pub fn scope_pose(globes: &Globes, (at, way): (Vec3, Vec3)) -> Transform {
    let eye = at - way * SCOPE_BACK;
    let forward = Some(way_between(globes, eye, at))
        .filter(|forward| *forward != Vec3::ZERO)
        .unwrap_or(way);
    let up = if forward.y.abs() > 0.99 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    Transform::from_translation(eye).looking_to(forward, up)
}

/// Where the way `way` from the eye of `pose` is in the viewfinder, from -1 to 1 across it, up
/// positive: none behind it.
fn in_viewfinder(pose: &Transform, way: Vec3) -> Option<Vec2> {
    let ahead = way.dot(*pose.forward());
    if ahead <= 0.0 {
        return None;
    }
    let tan = (SCOPE_FOV_DEGREES.to_radians() / 2.0).tan();
    Some(Vec2::new(way.dot(*pose.right()), way.dot(*pose.up())) / (ahead * tan))
}

/// The end of a far trace, and the way of the ray there.
fn end_of(end: &FarEnd) -> (Vec3, Vec3) {
    match end {
        FarEnd::Face { hit, direction, .. } => (*hit, *direction),
        FarEnd::Ground { at, direction, .. } => (*at, *direction),
    }
}

/// The face a ray from `eye` along `way` meets within the chunks held, past the viewfinder's
/// camera as far as `PICK_REACH` beyond where it looks.
fn pick_along(map: &ClientWorldMap, eye: Vec3, way: Vec3) -> Option<ScopePick> {
    let response = portal_far::aimed(&map.blocks, eye, way, SCOPE_BACK + PICK_REACH)?;
    let normal = response.face.to_ivec3();
    let axis = normal.abs().max_position();
    let plane = (response.position[axis] + normal[axis].max(0)) as f32;
    let hit = if way[axis].abs() > 1e-6 {
        eye + way * (plane - eye[axis]) / way[axis]
    } else {
        response.position.as_vec3() + 0.5 + normal.as_vec3() * 0.5
    };
    Some(ScopePick {
        cell: response.position,
        face: response.face,
        hit,
        direction: way,
    })
}

/// Follows the aim of the local player's portal gun while the zoom key is held, traces it far,
/// moves the viewfinder once it rests, picks the face under the reticle, and tells the server of
/// them with the input of the frame (`PlayerFrameInput::scope`). Closed out of the zoom, of the
/// gun, behind a menu, and while the gun aims within its near reach with no viewfinder open.
#[allow(clippy::too_many_arguments)]
pub fn aim_the_scope(
    zoom: Res<Zoom>,
    ui_mode: Res<UIMode>,
    view_mode: Res<ViewMode>,
    time: Res<Time>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
    hotbar: Query<&Hotbar>,
    camera: Query<&Transform, With<CameraController>>,
    world_map: Res<ClientWorldMap>,
    (sight, biomes): (Option<Res<SolarSight>>, Option<Res<WorldBiomes>>),
    mut frame_inputs: ResMut<CurrentFrameInputs>,
    mut approach: ResMut<Approach>,
    mut scope: ResMut<Scope>,
    mut gizmos: Gizmos,
) {
    let gun = player
        .single()
        .ok()
        .zip(hotbar.single().ok())
        .filter(|(player, hotbar)| {
            let held = player.inventory.inner.get(&hotbar.selected);
            held.is_some_and(|stack| stack.item_id == ItemId::PortalGun)
        })
        .map(|(player, _)| player);
    let (Some(player), Ok(camera), true, UIMode::Closed) =
        (gun, camera.single(), zoom.held, *ui_mode)
    else {
        if scope.view.is_some() || scope.ray.is_some() {
            *scope = Scope::default();
        }
        if approach.scope.is_some() {
            approach.scope = None;
        }
        return;
    };
    let dt = time.delta_secs();
    let ray = aim_ray(&view_mode.look(camera), &player.position, *view_mode);
    // how long the aim rests
    let still = scope.ray.is_some_and(|(origin, way)| {
        origin.distance(ray.0) < 0.05 && way.angle_between(ray.1) < REST_TURN
    });
    scope.rest = if still { scope.rest + dt } else { 0.0 };
    scope.ray = Some(ray);
    // the far trace, again when the aim moved, at most every `MOVING_RETRACE_SECS`, or a while
    // after
    scope.since_traced += dt;
    let moved = scope.traced.is_none_or(|(origin, way)| {
        origin.distance(ray.0) > 0.01 || way.angle_between(ray.1) > REST_TURN / 8.0
    });
    let due = if moved {
        MOVING_RETRACE_SECS
    } else {
        RETRACE_SECS
    };
    if scope.traced.is_none() || scope.since_traced >= due {
        shared::perf_scope!("client.portal_far.scope");
        let sight = sight.as_deref().and_then(|sight| sight.0.as_ref());
        let terrain = biomes
            .as_deref()
            .map(|biomes| &biomes.0)
            .filter(|terrain| !terrain.is_void());
        let surface =
            terrain.map(|terrain| move |x: i32, z: i32| terrain.column_shape(x, z).height);
        let trace = portal_far::trace(
            &portal_far::Sight {
                world: &world_map.blocks,
                time: sight.map_or(0.0, |sight| sight.time),
                anchor: sight.map_or(IVec2::ZERO, |sight| sight.anchor),
                surface: surface
                    .as_ref()
                    .map(|surface| surface as &dyn Fn(i32, i32) -> i32),
            },
            ray.0,
            ray.1,
        );
        scope.aim = trace
            .end
            .as_ref()
            .ok()
            .filter(|_| trace.length > PORTAL_GUN_REACH)
            .map(end_of);
        scope.traced = Some(ray);
        scope.since_traced = 0.0;
    }
    // the viewfinder opens where the aim ends, and moves there once it rests
    let globes = world_map.blocks.globes();
    match (scope.view, scope.aim) {
        (None, Some(aim)) => scope.view = Some(aim),
        (Some(view), Some(aim))
            if scope.rest >= REST_SECS && view.0.distance(aim.0) > MOVE_SLACK =>
        {
            scope.view = Some(aim);
        }
        _ => {}
    }
    let (reticle, pick) = match (scope.view, scope.aim) {
        (Some(view), Some((end, _))) => {
            let pose = scope_pose(globes, view);
            let way = way_between(globes, pose.translation, end);
            let reticle = in_viewfinder(&pose, way).filter(|at| at.length() <= 1.0);
            let pick = reticle.and_then(|_| pick_along(&world_map, pose.translation, way));
            (reticle, pick)
        }
        _ => (None, None),
    };
    scope.reticle = reticle;
    scope.pick = pick;
    if let Some(pick) = pick {
        gizmos.cube(
            Transform::from_translation(pick.cell.as_vec3() + 0.5).with_scale(Vec3::splat(1.002)),
            Color::WHITE,
        );
    }
    let looked_at = scope
        .view
        .map(|(at, _)| world_position_to_chunk_position(at));
    if approach.scope != looked_at {
        approach.scope = looked_at;
    }
    frame_inputs.0.scope = scope.view.map(|(at, _)| ScopeAim { at, pick });
}

/// The camera of the viewfinder and the image it draws into, while it is open.
#[derive(Resource, Default)]
pub(super) struct Viewfinder(Option<(Entity, Entity, Handle<Image>)>);

/// Opens the viewfinder where the scope looks, and closes it once the scope closes: places its
/// camera, as the portal cameras are, with the layers, the tonemapping and the sky of the player's
/// camera, its fog ending where the chunks sent around where it looks end, and the reticle where
/// the aim is in it.
#[allow(clippy::too_many_arguments)]
pub(super) fn place_the_viewfinder(
    scope: Res<Scope>,
    world_map: Res<ClientWorldMap>,
    drawn: Res<DrawnPortals>,
    windows: Query<&Window, With<PrimaryWindow>>,
    graphics: Option<Res<GraphicsSettings>>,
    main: Query<
        (&Projection, &Camera, &Tonemapping, Option<&DistanceFog>),
        (With<CameraController>, Without<ScopeCamera>),
    >,
    mut cameras: Query<
        (
            &mut Transform,
            &mut Projection,
            &mut Camera,
            &mut Tonemapping,
            Option<&mut DistanceFog>,
            &mut RenderLayers,
            &mut RenderTarget,
            Option<&Elsewhere>,
        ),
        (With<ScopeCamera>, Without<CameraController>),
    >,
    mut reticle: Query<(&mut Node, &mut Visibility), With<ScopeReticle>>,
    mut insets: Query<&mut ImageNode, With<ScopeInset>>,
    mut viewfinder: ResMut<Viewfinder>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let (Some(view), Ok((main_projection, main_camera, main_tonemapping, main_fog))) =
        (scope.view, main.single())
    else {
        if let Some((camera, inset, _)) = viewfinder.0.take() {
            commands.entity(camera).despawn();
            commands.entity(inset).despawn();
        }
        return;
    };
    let side = windows.single().map_or(UVec2::splat(256), |window| {
        let size = portal_image_size(window, graphics.as_deref());
        UVec2::splat(((size.y as f32 * INSET_SHARE).round() as u32).max(1))
    });
    let (entity, image) = match &viewfinder.0 {
        Some((camera, _, image)) => (*camera, image.clone()),
        None => {
            let image = images.add(portal_image(side));
            let camera = commands
                .spawn((
                    Camera3d::default(),
                    Camera {
                        order: -1,
                        clear_color: main_camera.clear_color,
                        ..default()
                    },
                    RenderTarget::Image(image.clone().into()),
                    RenderLayers::none(),
                    *main_tonemapping,
                    Projection::Perspective(default()),
                    scope_pose(world_map.blocks.globes(), view),
                    PortalCamera {
                        owner: SCOPE_OWNER,
                        color: PortalColor::Blue,
                        level: 1,
                    },
                    ScopeCamera,
                    DespawnOnExit(GameState::Game),
                ))
                .id();
            let inset = spawn_inset(&mut commands, image.clone());
            viewfinder.0 = Some((camera, inset, image.clone()));
            (camera, image)
        }
    };
    // a new image when the window changed
    if images.get(&image).map(Image::size) != Some(side) {
        let new = images.add(portal_image(side));
        if let Some((_, _, held)) = viewfinder.0.as_mut() {
            *held = new.clone();
        }
        if let Ok((.., mut target, _)) = cameras.get_mut(entity) {
            *target = RenderTarget::Image(new.clone().into());
        }
        for mut inset in &mut insets {
            inset.image = new.clone();
        }
    }
    let Ok((
        mut transform,
        mut projection,
        mut camera,
        mut tonemapping,
        fog,
        mut layers,
        _,
        elsewhere,
    )) = cameras.get_mut(entity)
    else {
        return;
    };
    *transform = scope_pose(world_map.blocks.globes(), view);
    let far = match main_projection {
        Projection::Perspective(perspective) => perspective.far,
        _ => PerspectiveProjection::default().far,
    };
    *projection = Projection::Perspective(PerspectiveProjection {
        fov: SCOPE_FOV_DEGREES.to_radians(),
        aspect_ratio: 1.0,
        near: 0.1,
        far,
        ..default()
    });
    camera.clear_color = main_camera.clear_color;
    tonemapping.set_if_neq(*main_tonemapping);
    // the fog ends where the chunks sent around where it looks end, as the player's at most
    let new_fog = main_fog.map(|main_fog| {
        let falloff = match main_fog.falloff {
            FogFalloff::Linear { start, end } => FogFalloff::Linear {
                start: start.min(SCOPE_BACK + 0.6 * HELD_BEYOND),
                end: end.min(SCOPE_BACK + HELD_BEYOND),
            },
            ref other => other.clone(),
        };
        DistanceFog {
            falloff,
            ..main_fog.clone()
        }
    });
    match (new_fog, fog) {
        (Some(new_fog), Some(mut fog)) => {
            // (the colour of another world's air is its own: `elsewhere`)
            fog.falloff = new_fog.falloff;
        }
        (Some(new_fog), None) => {
            commands.entity(entity).insert(new_fog);
        }
        (None, Some(_)) => {
            commands.entity(entity).remove::<DistanceFog>();
        }
        (None, None) => {}
    }
    let slots = drawn.0.values().map(|drawn| drawn.slot);
    let own = camera_layers(usize::MAX, OwnView::Hidden, slots);
    layers.set_if_neq(with_sky_layer(&own, elsewhere.copied()));
    if !camera.is_active {
        camera.is_active = true;
    }
    for (mut node, mut visibility) in &mut reticle {
        match scope.reticle {
            Some(at) => {
                node.left = Val::Percent(50.0 + 50.0 * at.x);
                node.top = Val::Percent(50.0 - 50.0 * at.y);
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

/// A bar of the reticle, `width` by `height` px, centred on its node.
fn bar(width: f32, height: f32, color: Color) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(width),
            height: Val::Px(height),
            left: Val::Px(-width / 2.0),
            top: Val::Px(-height / 2.0),
            ..default()
        },
        BackgroundColor(color),
        Pickable::IGNORE,
    )
}

/// Spawns the viewfinder in the middle of the screen, a round window showing `image`, ringed,
/// with its reticle.
fn spawn_inset(commands: &mut Commands, image: Handle<Image>) -> Entity {
    let half = INSET_SHARE * 50.0;
    let (light, dark) = (crate::ui::theme::reticle(), crate::ui::theme::bevel_lo());
    commands
        .spawn((
            ScopeInset,
            Name::new("Scope viewfinder"),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Vh(2.0 * half),
                height: Val::Vh(2.0 * half),
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                margin: UiRect {
                    left: Val::Vh(-half),
                    top: Val::Vh(-half),
                    ..default()
                },
                border: UiRect::all(Val::Px(RING)),
                border_radius: BorderRadius::MAX,
                overflow: Overflow::clip(),
                ..default()
            },
            BorderColor::all(dark),
            ImageNode::new(image),
            Pickable::IGNORE,
            DespawnOnExit(GameState::Game),
        ))
        .with_children(|inset| {
            inset
                .spawn((
                    ScopeReticle,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(50.0),
                        top: Val::Percent(50.0),
                        ..default()
                    },
                    Visibility::Hidden,
                    Pickable::IGNORE,
                ))
                .with_children(|reticle| {
                    let long = BAR_LENGTH + 2.0;
                    let thick = BAR_THICKNESS + 2.0;
                    reticle.spawn(bar(long, thick, dark));
                    reticle.spawn(bar(thick, long, dark));
                    reticle.spawn(bar(BAR_LENGTH, BAR_THICKNESS, light));
                    reticle.spawn(bar(BAR_THICKNESS, BAR_LENGTH, light));
                });
        })
        .id()
}

/// The scope of the portal gun.
pub(super) fn scope_plugin(app: &mut App) {
    app.init_resource::<Scope>()
        .init_resource::<Viewfinder>()
        .add_systems(
            OnExit(GameState::Game),
            |mut scope: ResMut<Scope>, mut viewfinder: ResMut<Viewfinder>| {
                // their entities go with the game
                *scope = Scope::default();
                viewfinder.0 = None;
            },
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_viewfinder_looks_at_where_it_aims_from_behind_along_the_ray() {
        let at = Vec3::new(3000.5, 64.0, -20.5);
        for way in [
            Vec3::new(0.3, -0.4, -0.8).normalize(),
            Vec3::NEG_Y,
            Vec3::new(1.0, 0.0, 0.0),
        ] {
            let pose = scope_pose(&Globes::default(), (at, way));
            assert!((pose.translation.distance(at) - SCOPE_BACK).abs() < 1e-3);
            assert!(pose.forward().dot(way) > 0.9999, "{way}");
            // where it looks is in the middle of it
            let middle = in_viewfinder(&pose, (at - pose.translation).normalize()).unwrap();
            assert!(middle.length() < 1e-3, "{middle}");
        }
    }

    #[test]
    fn an_aim_aside_is_aside_in_the_viewfinder_and_out_of_it_past_its_edge() {
        let at = Vec3::new(0.5, 64.0, -3000.5);
        let pose = scope_pose(&Globes::default(), (at, Vec3::NEG_Z));
        let seen = |point: Vec3| in_viewfinder(&pose, (point - pose.translation).normalize());
        let right = seen(at + Vec3::X * 2.0).unwrap();
        assert!(right.x > 0.0 && right.y.abs() < 1e-4, "{right}");
        let up = seen(at + Vec3::Y * 2.0).unwrap();
        assert!(up.y > 0.0 && up.x.abs() < 1e-4, "{up}");
        // far aside, out of its round window; behind, nowhere
        assert!(seen(at + Vec3::X * 40.0).unwrap().length() > 1.0);
        assert_eq!(seen(pose.translation + Vec3::Z), None);
    }
}
