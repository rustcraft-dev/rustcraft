//! The view through a portal into another world (`docs/rfcs/portal-far.md`, section 5): a portal
//! camera whose eye is in another frame of the solar system than the player's camera (a portal on
//! Rouille whose twin is on the Earth) draws the twin's place as it is there.
//!
//! - **Its sky.** Each other frame seen gets a view (`OtherViews`, up to `OTHER_VIEWS`): where its
//!   camera of the first level is in space (`Sight`), and its sky (`sky_of`). The meshes of the
//!   player's sky (`WorldSky`) are taken out of what its cameras see (`hide_the_world_sky`), and a
//!   sky of its own is drawn on a layer only they see (`sky_layer`): the sun, the stars, the balls
//!   of the planets and of the Earth, the sun as a body, placed from its eye.
//! - **Its light.** A light of its own, from its sun or its light of the night, on its layer and
//!   shadowing the meshes the player's does, with near shadows only. Bevy gives a view every
//!   directional light one of whose layers it has; for the time it lists the lights of the views
//!   (`prepare_lights`), each view is given its sky's layer alone (`swap_light_layers`): the
//!   player's sky light has a layer of its own (`SKY_LIGHT_LAYER`) for that.
//! - **Its air.** The colour of its sky and of its fog, its ambient light, as without the physical
//!   sky: Bevy's atmosphere is one for all the cameras, around the player, and it is not drawn for
//!   these (`forget_their_atmosphere`), nor do they get the map of the player's sky.
//! - **Its ground.** A round world is drawn through a chart found at its eye (`WorldChart::twins`).
//!
//! Cameras of the player's own frame are as they were: nothing of this runs for them, and in a
//! world without a solar system nothing does.

use bevy::camera::visibility::{
    NoFrustumCulling, RenderLayers, VisibilitySystems, VisibleEntities,
};
use bevy::camera::Exposure;
use bevy::light::{CascadeShadowConfigBuilder, NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::sync_world::RenderEntity;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use shared::players::Player;
use shared::world::solar::{Frame, Solar};
use shared::DAY_DURATION_IN_TICKS;
use std::f32::consts::PI;

use super::PortalCamera;
use crate::camera::{open_sky_color, sky_fog_color, CameraController, EyesInLiquid, ToneCurve};
use crate::player::CurrentPlayerMarker;
use crate::render_layers::{FIRST_OTHER_SKY_LAYER, LIT_LAYERS, SKY_LIGHT_LAYER};
use crate::state::GameState;
use crate::world::celestial::{
    celestial_params, solar_light, CelestialKind, CelestialMaterial, CelestialParams, OtherSky,
    WorldSky, LIGHT_STEP_TICKS,
};
use crate::world::celestial::{light_rotation, CELESTIAL_DISTANCE, SUN_RADIUS};
use crate::world::chart::{WorldChart, TWIN_CHARTS};
use crate::world::overcast::Overcast;
use crate::world::rendering::graphics::plain_ambient;
use crate::world::solar::{hour_lag_of, Sight, SolarClock, SolarSight};
use crate::world::time::{local_clock, ClientTime, LocalHour};
use crate::world::under_veil::{sky_tick, UnderVeil};
use crate::world::vault_look::rise_at;
use crate::world::vault_look::solar::ball::{
    earth_params, planet_params, unit_ball, BallBakes, BallMaterial, Lighting, CELLS,
};
use crate::world::vault_look::solar::sky::{sky_of, Sky};
use crate::world::vault_look::solar::sun::{self, SunMaterial};
use crate::world::weather::ClientWeather;
use crate::world::{
    granted_render_distance, ClientWorldMap, GraphicsSettings, MaterialResource, RenderDistance,
    ServerRenderDistanceLimit,
};

/// How many other frames can be seen through portals at once: one chart each, at most.
pub const OTHER_VIEWS: usize = TWIN_CHARTS;

/// How far the shadows of the light of another world reach, in blocks: the view through a portal
/// is small and seldom deep, and the light costs a pass of shadows of its own.
const NEAR_SHADOWS: f32 = 48.;

/// The layer of the sky and of the light of the view into another world of slot `slot`.
pub fn sky_layer(slot: usize) -> usize {
    FIRST_OTHER_SKY_LAYER + slot
}

/// `layers`, with the layer of the sky of the view `view` and without that of any other.
pub fn with_sky_layer(layers: &RenderLayers, view: Option<Elsewhere>) -> RenderLayers {
    let mut layers = (0..OTHER_VIEWS).fold(layers.clone(), |layers, slot| {
        layers.without(sky_layer(slot))
    });
    if let Some(view) = view {
        layers = layers.with(sky_layer(view.0));
    }
    layers
}

/// A portal camera that sees another frame than the player's camera: that of the view of slot
/// `0` (`OtherViews`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Elsewhere(pub usize);

/// The view into another frame of the solar system, from where its camera of the first level is.
#[derive(Clone, Debug)]
pub struct OtherView {
    pub sight: Sight,
    pub sky: Sky,
    /// The time of day of the place it looks at (`hour_lag_of`): the Earth's lands each have
    /// their own.
    hour: LocalHour,
    /// Where its light comes from, held by steps as the player's is (`LIGHT_STEP_TICKS`).
    held: [Vec3; 2],
}

/// The views into other frames, by slot.
#[derive(Resource, Default)]
pub struct OtherViews(pub [Option<OtherView>; OTHER_VIEWS]);

impl OtherViews {
    /// The slot of the view into `frame`.
    fn slot_of(&self, frame: Frame) -> Option<usize> {
        self.0
            .iter()
            .position(|view| view.as_ref().is_some_and(|view| view.sight.frame == frame))
    }
}

/// The frames other than `main` the cameras at `eyes`, each with its level, see, and the eye of
/// the camera of the lowest level of each, kept in the slots they had in `before` and else in the
/// free ones: no more than `OTHER_VIEWS`.
pub fn assign_views(
    before: [Option<Frame>; OTHER_VIEWS],
    main: Frame,
    eyes: impl IntoIterator<Item = (Frame, usize, Vec3)>,
) -> [Option<(Frame, Vec3)>; OTHER_VIEWS] {
    let mut seen: Vec<(Frame, usize, Vec3)> = Vec::new();
    for (frame, level, eye) in eyes {
        if frame == main {
            continue;
        }
        match seen.iter_mut().find(|(seen, ..)| *seen == frame) {
            Some(seen) if level < seen.1 => *seen = (frame, level, eye),
            Some(_) => {}
            None => seen.push((frame, level, eye)),
        }
    }
    let mut slots = [None; OTHER_VIEWS];
    for (slot, frame) in before.iter().enumerate() {
        if let Some(at) = seen.iter().position(|(seen, ..)| Some(*seen) == *frame) {
            let (frame, _, eye) = seen.remove(at);
            slots[slot] = Some((frame, eye));
        }
    }
    for (frame, _, eye) in seen {
        if let Some(free) = slots.iter().position(Option::is_none) {
            slots[free] = Some((frame, eye));
        }
    }
    slots
}

/// The anchor of the sky of a camera at `eye` (`Solar::view`) seen from the frame `seen_from`:
/// on the Earth's ground, that of the land under it, as the player's camera has, and so over it
/// from a planet, as the player coming out of the portal has (`world::solar::sight_anchor`);
/// elsewhere the player's.
fn anchor_at(solar: &Solar, eye: Vec3, seen_from: Frame, player: IVec2) -> IVec2 {
    let over_land = eye.y < solar.sky as f32 || matches!(seen_from, Frame::Planet(_));
    if solar.frame_of(eye) == Frame::Earth && over_land {
        Solar::anchor_of(eye.x, eye.z)
    } else {
        player
    }
}

/// Finds the views into other frames from where the portal cameras that draw now stand, marks
/// those cameras (`Elsewhere`), and gives each round world seen a chart at its view's eye.
#[allow(clippy::too_many_arguments)]
pub(super) fn find_other_views(
    map: Res<ClientWorldMap>,
    (sight, clock): (Res<SolarSight>, Res<SolarClock>),
    (time, under_veil): (Res<ClientTime>, Option<Res<UnderVeil>>),
    player: Query<&Player, With<CurrentPlayerMarker>>,
    mut cameras: Query<(
        Entity,
        &PortalCamera,
        &Camera,
        &Transform,
        Option<&Elsewhere>,
        &mut RenderLayers,
    )>,
    mut views: ResMut<OtherViews>,
    mut chart: ResMut<WorldChart>,
    mut commands: Commands,
) {
    let solar = map.blocks.solar();
    let (Some(main), Some(solar)) = (sight.0.as_ref(), solar) else {
        if views.0.iter().any(Option::is_some) {
            views.0 = default();
            chart.look_from_twins(map.blocks.globes(), [None; TWIN_CHARTS]);
        }
        for (entity, _, _, _, marked, mut layers) in &mut cameras {
            if marked.is_some() {
                commands.entity(entity).remove::<Elsewhere>();
                layers.set_if_neq(with_sky_layer(&layers, None));
            }
        }
        return;
    };
    let drawing = cameras
        .iter()
        .filter(|(_, _, camera, ..)| camera.is_active)
        .map(|(_, portal, _, at, ..)| {
            (solar.frame_of(at.translation), portal.level, at.translation)
        });
    let before = views
        .0
        .each_ref()
        .map(|view| view.as_ref().map(|view| view.sight.frame));
    let slots = assign_views(before, main.frame, drawing);
    let tick = sky_tick(time.0, under_veil.as_deref());
    let anchor = player
        .single()
        .map_or(IVec2::ZERO, |player| player.sky_anchor);
    let step = 2. * PI * LIGHT_STEP_TICKS as f32 / DAY_DURATION_IN_TICKS as f32;
    let mut eyes = [None; TWIN_CHARTS];
    for (slot, wanted) in slots.into_iter().enumerate() {
        let Some((frame, eye)) = wanted else {
            views.0[slot] = None;
            continue;
        };
        eyes[slot] = Some(eye);
        let sight = Sight::new(
            solar.clone(),
            eye,
            &clock,
            anchor_at(solar, eye, main.frame, anchor),
        );
        let sky = sky_of(&sight, tick);
        let mut held = [sky.sun, sky.night];
        if let Some(before) = views.0[slot]
            .as_ref()
            .filter(|view| view.sight.frame == frame)
        {
            for (held, before) in held.iter_mut().zip(before.held) {
                if held.distance(before) <= step {
                    *held = before;
                }
            }
        }
        let hour = LocalHour(hour_lag_of(&sight, map.blocks.globes()));
        views.0[slot] = Some(OtherView {
            sight,
            sky,
            hour,
            held,
        });
    }
    for (entity, _, camera, at, marked, mut layers) in &mut cameras {
        // (one that does not draw keeps what it had: nothing of it is seen)
        if !camera.is_active {
            continue;
        }
        let wanted = views.slot_of(solar.frame_of(at.translation)).map(Elsewhere);
        if marked.copied() != wanted {
            match wanted {
                Some(wanted) => commands.entity(entity).insert(wanted),
                None => commands.entity(entity).remove::<Elsewhere>(),
            };
            layers.set_if_neq(with_sky_layer(&layers, wanted));
        }
    }
    chart.look_from_twins(map.blocks.globes(), eyes);
}

/// The weather of `frame`: the world's on the Earth, a clear sky elsewhere.
fn weather_of(frame: Frame, weather: Option<&ClientWeather>) -> Overcast {
    match frame {
        Frame::Earth => Overcast::current(weather),
        _ => Overcast {
            level: 0.,
            storm: 0.,
        },
    }
}

impl OtherView {
    /// The tick of the clock whose time of day is the one of the place seen, the clock being at
    /// `tick`: what the colours of its sky are read at.
    fn local_tick(&self, tick: u64, under_veil: Option<&UnderVeil>) -> u64 {
        sky_tick(local_clock(tick, Some(&self.hour)), under_veil)
    }
}

/// The colour of the sky of `view`, at its own time of day `tick` (`OtherView::local_tick`), as
/// without the physical sky.
fn sky_color_of(
    view: &OtherView,
    tick: u64,
    map: &ClientWorldMap,
    weather: Option<&ClientWeather>,
) -> Color {
    let overcast = weather_of(view.sight.frame, weather);
    let rise = rise_at(map.blocks.vault(), view.sight.eye.y);
    open_sky_color(tick, overcast, 0., rise, None, Some(&view.sky))
}

/// Gives the cameras of the views into other frames the colour of their sky, of their fog and
/// their ambient light, as without the physical sky, and the exposure that goes with it; and
/// takes the map of the player's sky from them. Under water, the player's fog, between its eye
/// and the portal, stays the water's.
#[allow(clippy::too_many_arguments)]
pub(super) fn dress_the_views_elsewhere(
    views: Res<OtherViews>,
    map: Res<ClientWorldMap>,
    (time, under_veil): (Res<ClientTime>, Option<Res<UnderVeil>>),
    weather: Option<Res<ClientWeather>>,
    curve: Option<Res<ToneCurve>>,
    in_liquid: Query<(), (With<CameraController>, With<EyesInLiquid>)>,
    mut cameras: Query<(
        Entity,
        &Elsewhere,
        &mut Camera,
        Option<&mut DistanceFog>,
        Option<&mut AmbientLight>,
        Option<&mut Exposure>,
        Has<EnvironmentMapLight>,
    )>,
    mut left: RemovedComponents<Elsewhere>,
    mut commands: Commands,
) {
    for camera in left.read() {
        if let Ok(mut entity) = commands.get_entity(camera) {
            entity.remove::<AmbientLight>();
        }
    }
    let under = under_veil.as_deref().map_or(0., |under| under.0);
    let in_water = !in_liquid.is_empty();
    for (entity, slot, mut camera, fog, ambient, exposure, mapped) in &mut cameras {
        let Some(view) = views.0[slot.0].as_ref() else {
            continue;
        };
        let tick = view.local_tick(time.0, under_veil.as_deref());
        let sky = sky_color_of(view, tick, &map, weather.as_deref());
        camera.clear_color = ClearColorConfig::Custom(sky);
        if let Some(mut fog) = fog.filter(|_| !in_water) {
            fog.color = sky_fog_color(sky, curve.as_deref());
        }
        let overcast = weather_of(view.sight.frame, weather.as_deref());
        let brightness = plain_ambient(view.sky.height, overcast, 0., under, Some(&view.sky));
        let light = AmbientLight {
            color: overcast.ambient_color(Color::WHITE),
            brightness,
            affects_lightmapped_meshes: true,
        };
        match ambient {
            Some(mut ambient) => *ambient = light,
            None => {
                commands.entity(entity).insert(light);
            }
        }
        match exposure {
            Some(mut exposure) if exposure.ev100 != Exposure::BLENDER.ev100 => {
                *exposure = Exposure::BLENDER
            }
            Some(_) => {}
            None => {
                commands.entity(entity).insert(Exposure::BLENDER);
            }
        }
        if mapped {
            commands.entity(entity).remove::<EnvironmentMapLight>();
        }
    }
}

/// Takes the meshes of the player's sky out of what the cameras of the views into other frames
/// see: they stand where the player sees them.
pub(super) fn hide_the_world_sky(
    mut cameras: Query<&mut VisibleEntities, With<Elsewhere>>,
    sky: Query<(), With<WorldSky>>,
) {
    for mut visible in &mut cameras {
        for list in visible.entities.values_mut() {
            list.retain(|entity| !sky.contains(*entity));
        }
    }
}

/// What is drawn of the sky of the view into another frame of slot `0`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
#[require(crate::world::chart::Unbent, OtherSky)]
pub struct OtherSkyOf(pub usize);

/// The anchor of the sun and the stars of a view, at its eye, turned as its sky.
#[derive(Component)]
pub(super) struct OtherSkyRoot;

/// The light of the sky of a view.
#[derive(Component)]
pub(super) struct OtherSkyLight;

/// The sun or the stars of the sky of a view.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct OtherCelestial(CelestialKind);

/// A ball of the sky of a view: the Earth (`None`) or the planet of that rank.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct OtherBall(Option<usize>);

/// A part of the sun of the sky of a view, where it is a body.
#[derive(Component)]
pub(super) struct OtherSun;

/// Draws the sky of each view into another frame, from its eye, on its own layer: its sun, its
/// stars and its light, the sun where it is a body, and the balls of the planets and of the Earth
/// whose grounds are baked.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_the_other_skies(
    views: Res<OtherViews>,
    map: Res<ClientWorldMap>,
    (graphics, weather): (Option<Res<GraphicsSettings>>, Option<Res<ClientWeather>>),
    (time, under_veil, clock): (Res<ClientTime>, Option<Res<UnderVeil>>, Res<Time>),
    (distance, limit): (
        Option<Res<RenderDistance>>,
        Option<Res<ServerRenderDistanceLimit>>,
    ),
    (bakes, resources, chart): (
        Res<BallBakes>,
        Option<Res<MaterialResource>>,
        Res<WorldChart>,
    ),
    parts: Query<(Entity, &OtherSkyOf)>,
    mut roots: Query<(&OtherSkyOf, &mut Transform), With<OtherSkyRoot>>,
    mut lights: Query<
        (&OtherSkyOf, &mut Transform, &mut DirectionalLight),
        (With<OtherSkyLight>, Without<OtherSkyRoot>),
    >,
    mut celestials: Query<
        (
            &OtherSkyOf,
            &OtherCelestial,
            &MeshMaterial3d<CelestialMaterial>,
            &mut Transform,
            &mut Visibility,
        ),
        (Without<OtherSkyRoot>, Without<OtherSkyLight>),
    >,
    mut suns: Query<
        (&OtherSkyOf, &MeshMaterial3d<SunMaterial>, &mut Transform),
        (
            With<OtherSun>,
            Without<OtherSkyRoot>,
            Without<OtherSkyLight>,
            Without<OtherCelestial>,
        ),
    >,
    mut balls: Query<
        (
            &OtherSkyOf,
            &OtherBall,
            &MeshMaterial3d<BallMaterial>,
            &mut Transform,
        ),
        (
            Without<OtherSkyRoot>,
            Without<OtherSkyLight>,
            Without<OtherCelestial>,
            Without<OtherSun>,
        ),
    >,
    mut assets: (
        ResMut<Assets<Mesh>>,
        ResMut<Assets<CelestialMaterial>>,
        ResMut<Assets<SunMaterial>>,
        ResMut<Assets<BallMaterial>>,
    ),
    (mut ball_shape, mut drawn_of): (
        Local<Option<Handle<Mesh>>>,
        Local<[Option<Frame>; OTHER_VIEWS]>,
    ),
    mut commands: Commands,
) {
    let (meshes, celestial_materials, sun_materials, ball_materials) = &mut assets;
    // what is drawn of the skies no longer seen, or seen of another frame, goes
    let frames = views
        .0
        .each_ref()
        .map(|view| view.as_ref().map(|view| view.sight.frame));
    let mut drawn = [false; OTHER_VIEWS];
    for (entity, of) in &parts {
        if frames[of.0].is_none() || frames[of.0] != drawn_of[of.0] {
            commands.entity(entity).despawn();
        } else {
            drawn[of.0] = true;
        }
    }
    *drawn_of = frames;
    let mut balls_drawn: Vec<(usize, Option<usize>)> = balls
        .iter()
        .filter(|(of, ..)| drawn[of.0])
        .map(|(of, ball, ..)| (of.0, ball.0))
        .collect();
    let Some(resources) = resources else {
        return;
    };
    let tick = sky_tick(time.0, under_veil.as_deref());
    let shadows = graphics.as_deref().is_none_or(|graphics| graphics.shadows);
    let chunks = granted_render_distance(distance.as_deref(), limit.as_deref()) as f32;
    for (slot, view) in views.0.iter().enumerate() {
        let Some(view) = view else {
            continue;
        };
        let layer = RenderLayers::layer(sky_layer(slot));
        let overcast = weather_of(view.sight.frame, weather.as_deref());
        let sky = &view.sky;
        // the colours of the time of day of the place seen, the sky turned by the clock
        let local = view.local_tick(time.0, under_veil.as_deref());
        let behind = sky_color_of(view, local, &map, weather.as_deref()).to_linear();
        let rise = rise_at(map.blocks.vault(), view.sight.eye.y);
        let day = sky.turn * light_rotation(tick);
        let (rotation, illuminance, color) = solar_light(sky, view.held, day, overcast.sun());
        let celestial = |kind: CelestialKind, before: CelestialParams| {
            celestial_params(
                CelestialParams {
                    kind: kind as u32,
                    ..before
                },
                kind == CelestialKind::Stars,
                local,
                Some(sky),
                false,
                overcast.celestial_visibility(),
                rise,
            )
        };
        let sun_now = sun::params(
            sky,
            false,
            1. - overcast.celestial_visibility(),
            Vec3::new(behind.red, behind.green, behind.blue),
            rise,
            clock.elapsed_secs_wrapped(),
        );
        let lighting = Lighting {
            physical: false,
            overcast: 1. - overcast.celestial_visibility(),
            behind: Vec3::new(behind.red, behind.green, behind.blue),
            chunks: Vec2::splat(chunks * shared::CHUNK_SIZE as f32),
            ..Lighting::of(None)
        };
        let twin_chart = chart.twin(slot + 1);
        let ball_params = |ball: Option<usize>, texel: f32| match ball {
            None => earth_params(&view.sight, sky, lighting, texel),
            Some(rank) => planet_params(&view.sight, sky, lighting, rank, texel, twin_chart),
        };
        let maps = |ball: Option<usize>| match ball {
            None => bakes.earth.as_ref(),
            Some(rank) => bakes.planet(rank),
        };
        // the Earth from elsewhere, and every planet
        let wanted_balls = (view.sight.frame != Frame::Earth)
            .then_some(None)
            .into_iter()
            .chain((0..view.sight.solar.planets.len()).map(Some));
        if !drawn[slot] {
            spawn_other_sky(
                slot,
                view,
                &layer,
                shadows,
                (rotation, illuminance, color),
                meshes,
                celestial_materials,
                &celestial,
                &mut commands,
            );
            if sky.ball.w > 0. {
                for (_, mesh, material) in sun::parts_of(sun_now, &resources.weather, meshes) {
                    commands.spawn((
                        OtherSkyOf(slot),
                        OtherSun,
                        Mesh3d(mesh),
                        MeshMaterial3d(sun_materials.add(material)),
                        Transform::from_translation(sky.ball.truncate()),
                        layer.clone(),
                        NotShadowCaster,
                        NotShadowReceiver,
                        NoFrustumCulling,
                        DespawnOnExit(GameState::Game),
                    ));
                }
            }
        }
        // each ball once its ground is baked
        let shape = ball_shape
            .get_or_insert_with(|| meshes.add(unit_ball(CELLS)))
            .clone();
        for ball in wanted_balls {
            if balls_drawn.contains(&(slot, ball)) {
                continue;
            }
            let Some(maps) = maps(ball) else {
                continue;
            };
            balls_drawn.push((slot, ball));
            {
                let params = ball_params(ball, maps.texel);
                commands.spawn((
                    OtherSkyOf(slot),
                    OtherBall(ball),
                    Mesh3d(shape.clone()),
                    MeshMaterial3d(ball_materials.add(BallMaterial {
                        params,
                        surface: maps.surface.clone(),
                        height: maps.height.clone(),
                        clouds: bakes.clouds.clone(),
                        detail_surface: None,
                        detail_height: None,
                        weather: resources.weather.clone(),
                    })),
                    Transform::from_translation(params.centre.truncate()),
                    layer.clone(),
                    NotShadowCaster,
                    NotShadowReceiver,
                    NoFrustumCulling,
                    DespawnOnExit(GameState::Game),
                ));
            }
        }
        if !drawn[slot] {
            continue;
        }
        for (of, mut at) in &mut roots {
            if of.0 == slot {
                at.set_if_neq(Transform::from_translation(view.sight.eye).with_rotation(sky.face));
            }
        }
        for (of, mut at, mut light) in &mut lights {
            if of.0 != slot {
                continue;
            }
            at.set_if_neq(Transform::from_rotation(rotation));
            light.illuminance = illuminance;
            light.color = color;
            if light.shadow_maps_enabled != shadows {
                light.shadow_maps_enabled = shadows;
            }
        }
        for (of, kind, handle, mut at, mut shown) in &mut celestials {
            if of.0 != slot {
                continue;
            }
            if kind.0 == CelestialKind::Stars {
                at.set_if_neq(Transform::from_rotation(sky.face.inverse() * sky.stars));
            }
            let Some(material) = celestial_materials.get(handle) else {
                continue;
            };
            let (params, wanted) = celestial(kind.0, material.params);
            if let Some(wanted) = wanted {
                shown.set_if_neq(wanted);
            }
            if params != material.params {
                if let Some(mut material) = celestial_materials.get_mut(handle) {
                    material.params = params;
                }
            }
        }
        for (of, handle, mut at) in &mut suns {
            if of.0 != slot {
                continue;
            }
            at.set_if_neq(Transform::from_translation(sky.ball.truncate()));
            let Some(material) = sun_materials.get(handle) else {
                continue;
            };
            let mut now = sun_now;
            now.kind = material.params.kind;
            if material.params != now {
                if let Some(mut material) = sun_materials.get_mut(handle) {
                    material.params = now;
                }
            }
        }
        for (of, ball, handle, mut at) in &mut balls {
            if of.0 != slot {
                continue;
            }
            let Some(maps) = maps(ball.0) else {
                continue;
            };
            let params = ball_params(ball.0, maps.texel);
            at.set_if_neq(Transform::from_translation(params.centre.truncate()));
            let stale = ball_materials
                .get(handle)
                .is_some_and(|material| material.params != params);
            if let Some(mut material) = stale.then(|| ball_materials.get_mut(handle)).flatten() {
                material.params = params;
            }
        }
    }
}

/// Spawns the anchor of the sun and the stars of the view of slot `slot`, and its light.
#[allow(clippy::too_many_arguments)]
fn spawn_other_sky(
    slot: usize,
    view: &OtherView,
    layer: &RenderLayers,
    shadows: bool,
    (rotation, illuminance, color): (Quat, f32, Color),
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<CelestialMaterial>,
    params: &impl Fn(CelestialKind, CelestialParams) -> (CelestialParams, Option<Visibility>),
    commands: &mut Commands,
) {
    let base = CelestialParams {
        visibility: 1.,
        intensity: 1.,
        color: Vec4::ONE,
        ..default()
    };
    let sun = {
        let (now, _) = params(CelestialKind::Sun, base);
        let quad = meshes.add(Rectangle::new(
            8. * SUN_RADIUS * CELESTIAL_DISTANCE,
            8. * SUN_RADIUS * CELESTIAL_DISTANCE,
        ));
        commands
            .spawn((
                OtherSkyOf(slot),
                OtherCelestial(CelestialKind::Sun),
                Mesh3d(quad),
                MeshMaterial3d(materials.add(CelestialMaterial { params: now })),
                Transform::from_translation(Vec3::new(0., 0., CELESTIAL_DISTANCE))
                    .looking_at(Vec3::ZERO, Vec3::Y),
                layer.clone(),
                NotShadowCaster,
                NotShadowReceiver,
                NoFrustumCulling,
            ))
            .id()
    };
    let stars = {
        let (now, shown) = params(CelestialKind::Stars, base);
        let sphere = meshes.add(Sphere::new(CELESTIAL_DISTANCE).mesh().ico(4).unwrap());
        commands
            .spawn((
                OtherSkyOf(slot),
                OtherCelestial(CelestialKind::Stars),
                Mesh3d(sphere),
                MeshMaterial3d(materials.add(CelestialMaterial { params: now })),
                Transform::from_rotation(view.sky.face.inverse() * view.sky.stars),
                shown.unwrap_or_default(),
                layer.clone(),
                NotShadowCaster,
                NotShadowReceiver,
                NoFrustumCulling,
            ))
            .id()
    };
    commands
        .spawn((
            OtherSkyOf(slot),
            OtherSkyRoot,
            Transform::from_translation(view.sight.eye).with_rotation(view.sky.face),
            Visibility::default(),
            DespawnOnExit(GameState::Game),
        ))
        .add_children(&[sun, stars]);
    let cascades = CascadeShadowConfigBuilder {
        num_cascades: 2,
        first_cascade_far_bound: NEAR_SHADOWS / 4.,
        maximum_distance: NEAR_SHADOWS,
        ..default()
    }
    .build();
    commands.spawn((
        OtherSkyOf(slot),
        OtherSkyLight,
        DirectionalLight {
            illuminance,
            color,
            shadow_maps_enabled: shadows,
            ..default()
        },
        cascades,
        // the meshes the player's light shadows, and the layer that tells it from that light
        RenderLayers::from_layers(&LIT_LAYERS).with(sky_layer(slot)),
        Transform::from_rotation(rotation),
        DespawnOnExit(GameState::Game),
    ));
}

/// In the render world, the slot of the view into another frame a camera draws.
#[derive(Component, Clone, Copy, Debug)]
struct ElsewhereView(usize);

/// Tells the render world which cameras draw views into other frames.
fn extract_elsewhere(
    cameras: Extract<Query<(RenderEntity, Option<&Elsewhere>), With<Camera3d>>>,
    mut commands: Commands,
) {
    for (entity, elsewhere) in &cameras {
        let Ok(mut entity) = commands.get_entity(entity) else {
            continue;
        };
        match elsewhere {
            Some(elsewhere) => entity.insert(ElsewhereView(elsewhere.0)),
            None => entity.remove::<ElsewhereView>(),
        };
    }
}

/// The layers of the views, as they were before `swap_light_layers`.
#[derive(Resource, Default)]
struct SwappedLayers(Vec<(Entity, RenderLayers)>);

/// The layers a view has while Bevy lists its lights, so that it gets those of its sky alone:
/// those of the sky of its other frame, or the player's.
fn light_layers(view: Option<usize>) -> RenderLayers {
    match view {
        Some(slot) => RenderLayers::layer(sky_layer(slot)),
        None => RenderLayers::layer(SKY_LIGHT_LAYER),
    }
}

/// While a sky of another frame has a light, gives each view the layer of its sky's light alone
/// for the time Bevy lists the lights of the views (`prepare_lights`): both shadow the same
/// meshes, so their layers share those of the world.
fn swap_light_layers(
    lights: Query<&RenderLayers, With<bevy::pbr::ExtractedDirectionalLight>>,
    mut views: Query<
        (Entity, &mut RenderLayers, Option<&ElsewhereView>),
        (
            With<Camera3d>,
            Without<bevy::pbr::ExtractedDirectionalLight>,
        ),
    >,
    mut swapped: ResMut<SwappedLayers>,
) {
    swapped.0.clear();
    let other = (0..OTHER_VIEWS).map(|slot| RenderLayers::layer(sky_layer(slot)));
    let others: Vec<RenderLayers> = other.collect();
    if !lights
        .iter()
        .any(|layers| others.iter().any(|other| layers.intersects(other)))
    {
        return;
    }
    for (entity, mut layers, view) in &mut views {
        let wanted = light_layers(view.map(|view| view.0));
        swapped
            .0
            .push((entity, std::mem::replace(&mut *layers, wanted)));
    }
}

/// Gives the views their layers back once their lights are listed.
fn restore_light_layers(mut views: Query<&mut RenderLayers>, mut swapped: ResMut<SwappedLayers>) {
    for (entity, layers) in swapped.0.drain(..) {
        if let Ok(mut now) = views.get_mut(entity) {
            *now = layers;
        }
    }
}

/// Takes from the cameras of the views into other frames the atmosphere Bevy extracted for them
/// (Bevy 0.19.1 draws one atmosphere for every camera with `AtmosphereSettings`, which a portal
/// camera keeps: taken from it, Bevy would keep the one it last extracted), so that neither the
/// sky nor the tables of the player's air are drawn for them; their sky is their clear colour.
fn forget_their_atmosphere(
    views: Query<Entity, (With<ElsewhereView>, With<bevy::pbr::ExtractedAtmosphere>)>,
    mut commands: Commands,
) {
    for view in &views {
        commands.entity(view).remove::<(
            bevy::pbr::ExtractedAtmosphere,
            bevy::pbr::GpuAtmosphereSettings,
            bevy::pbr::resources::AtmosphereTransformsOffset,
        )>();
    }
}

/// The views through portals into other frames.
pub(super) fn elsewhere_plugin(app: &mut App) {
    app.init_resource::<OtherViews>()
        .add_systems(
            PostUpdate,
            hide_the_world_sky
                .after(VisibilitySystems::CheckVisibility)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(OnExit(GameState::Game), |mut views: ResMut<OtherViews>| {
            views.0 = default();
        });
    if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
        render_app
            .init_resource::<SwappedLayers>()
            .add_systems(ExtractSchedule, extract_elsewhere)
            .add_systems(
                Render,
                (
                    forget_their_atmosphere
                        .in_set(RenderSystems::PrepareAssets)
                        .before(bevy::pbr::check_views_need_specialization),
                    swap_light_layers
                        .in_set(RenderSystems::CreateViews)
                        .before(bevy::pbr::prepare_lights),
                    restore_light_layers
                        .in_set(RenderSystems::CreateViews)
                        .after(bevy::pbr::prepare_lights),
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLANET: Frame = Frame::Planet(1);

    #[test]
    fn each_other_frame_seen_gets_a_view_from_its_nearest_camera_and_keeps_its_slot() {
        let (a, b, c) = (Vec3::X, Vec3::Y, Vec3::Z);
        // the player's frame gets none; of the cameras of a frame, the one of the lowest level
        let slots = assign_views(
            [None; OTHER_VIEWS],
            Frame::Earth,
            [(Frame::Earth, 1, a), (PLANET, 2, b), (PLANET, 1, c)],
        );
        assert_eq!(slots[0], Some((PLANET, c)));
        assert!(slots[1..].iter().all(Option::is_none));
        // a frame seen before keeps its slot, a new one takes a free one
        let slots = assign_views(
            [None, Some(PLANET)],
            Frame::Earth,
            [(Frame::Space, 1, a), (PLANET, 1, b)],
        );
        assert_eq!(slots[1], Some((PLANET, b)));
        assert_eq!(slots[0], Some((Frame::Space, a)));
        // more frames than slots: the last ones go without
        let slots = assign_views(
            [None; OTHER_VIEWS],
            Frame::Earth,
            [
                (Frame::Space, 1, a),
                (PLANET, 1, b),
                (Frame::Planet(0), 1, c),
                (Frame::Sun, 1, a),
            ],
        );
        assert!(slots.iter().all(Option::is_some));
    }

    #[test]
    fn a_view_gets_the_light_of_its_own_sky_alone() {
        // the player's light, and that of each other sky, have the layers of the world and one
        // of their own
        let player = RenderLayers::from_layers(&LIT_LAYERS).with(SKY_LIGHT_LAYER);
        let others: Vec<RenderLayers> = (0..OTHER_VIEWS)
            .map(|slot| RenderLayers::from_layers(&LIT_LAYERS).with(sky_layer(slot)))
            .collect();
        let lit = |view: Option<usize>| {
            let layers = light_layers(view);
            let mut lights = std::iter::once(&player)
                .chain(&others)
                .enumerate()
                .filter(|(_, light)| light.intersects(&layers))
                .map(|(index, _)| index);
            let one = lights.next();
            assert!(lights.next().is_none());
            one
        };
        assert_eq!(lit(None), Some(0));
        for slot in 0..OTHER_VIEWS {
            assert_eq!(lit(Some(slot)), Some(slot + 1));
        }
    }
}
