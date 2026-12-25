//! The other views of the world map, where the world has a solar system
//! (`docs/rfcs/solar-system.md`): the system from over its plane, its bodies on their orbits, the
//! heat of the sun and the way to the body chosen, on the day a slider says; and the ball of that
//! body, which a drag turns. They lie over the plan (`world_map`), under the same title.

use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::render::render_resource::Extent3d;
use bevy::ui::UiGlobalTransform;
use bevy::ui_widgets::{Activate, SliderValue, ValueChange};
use shared::vehicles::flight::Lock;
use shared::world::solar::route::{Route, DAYS_AHEAD};
use shared::world::solar::{Around, Frame, Orbit, Solar};
use shared::DAY_DURATION_IN_TICKS;

use super::cartography::{marks_of, Cartography, Mark};
use super::compose::UNLOADED;
use super::face::{paint_stars, to_ground, Axes, Canvas, Grounds};
use super::readout::distance_short;
use super::world_map::{from_view_centre, map_image, view_size, WorldMapRoot};
use crate::i18n::{tr, trf};
use crate::player::CurrentPlayerMarker;
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::flight::{body_of, name_of};
use crate::ui::hud::mount::decimal;
use crate::ui::theme;
use crate::ui::widgets::button::{set_label, small_button, ButtonVariant};
use crate::ui::widgets::segmented::{spawn_segmented, SegmentChange, Segmented};
use crate::ui::widgets::set_display;
use crate::ui::widgets::slider::{spawn_slider, SliderField, SliderScale};
use crate::vehicles::pilot::Pilot;
use crate::world::solar::{Sight, SolarSight};
use crate::world::vault_look::solar::ball::BallBakes;
use crate::world::ClientWorldMap;

const DAY: f64 = DAY_DURATION_IN_TICKS as f64;
/// How many days pass in a second as the slider plays.
const DAYS_A_SECOND: f64 = 0.5;
/// The logical px a pixel of the picture takes, and how often it is drawn again at most, in
/// seconds.
const PIXEL: f32 = 2.0;
const REDRAW_EVERY: f32 = 1.0 / 30.0;
/// How much a step of the wheel zooms, and the most it does, on the system and on a ball.
const ZOOM_STEP: f32 = 1.25;
const MOST_ZOOM: f32 = 40.0;
const MOST_BALL_ZOOM: f32 = 4.0;
/// The parts of the view the panels take, on the right and at the foot.
const ROOM: Vec2 = Vec2::new(0.22, 0.17);
/// How near a body a click chooses it, over its own size, in logical px.
const CLICK_REACH: f32 = 22.0;
/// The width of the panel of the body chosen, in logical px.
const PANEL: f32 = 232.0;
/// How many waypoints the panel names.
const NAMED: usize = 5;

const ORBITS: [u8; 3] = [0x46, 0x56, 0x70];
const FIRE: [u8; 3] = [0xFF, 0x6A, 0x1E];
const WAY: [u8; 3] = [0xFF, 0xD9, 0x5A];
const YOU: [u8; 3] = [0xFF, 0xFF, 0xFF];
/// The colour of the marks of the stations, and the px they keep off the ball of the Earth, which
/// they would be lost on.
const STATION: [u8; 3] = [0x7F, 0xE8, 0xFF];
const OFF_THE_EARTH: f32 = 5.0;

/// What the world map shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MapView {
    System,
    Globe,
    #[default]
    Plan,
}

impl MapView {
    const ALL: [Self; 3] = [Self::System, Self::Globe, Self::Plan];

    fn key(self) -> &'static str {
        match self {
            Self::System => "map.view.system",
            Self::Globe => "map.view.globe",
            Self::Plan => "map.view.plan",
        }
    }
}

/// How the player looks at the system.
#[derive(Resource)]
pub struct SystemMap {
    handle: Handle<Image>,
    pub view: MapView,
    pub chosen: Lock,
    /// How far ahead of now the bodies are shown, in ticks, and whether it goes on by itself.
    pub ahead: f64,
    pub plays: bool,
    /// The zoom of the system, and the point of its plane in the middle of the view, beside the
    /// sun.
    zoom: f32,
    middle: Vec2,
    /// The turn from the picture of the ball to its ground, and its zoom.
    turn: Mat3,
    near: f32,
    dragged: bool,
    since: f32,
    /// The next good departure, and what it was looked for: from, to and when.
    window: Option<(Lock, Lock, i64, Option<Route>)>,
}

/// The views over the plan, hidden with it; and their parts.
#[derive(Component)]
pub struct SystemPane;
#[derive(Component)]
pub struct SystemPicture;
#[derive(Component)]
pub struct SystemLabels;
#[derive(Component)]
pub struct SystemLabel;
/// The name of the station of that id, over its mark.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemStationLabel(pub u32);
#[derive(Component)]
pub struct SystemTitle;
#[derive(Component)]
pub struct SystemFacts;
/// The row of the days ahead, for the system and the ball.
#[derive(Component)]
pub struct SystemSlider;
/// The buttons, by what they do.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemButton {
    Lock,
    Window,
    Play,
    Now,
}

/// The rank of the planet `lock`, none for the Earth; nothing for what has no orbit.
fn rank_of(lock: Lock) -> Option<Option<usize>> {
    match lock {
        Lock::Earth => Some(None),
        Lock::Planet(rank) => Some(Some(usize::from(rank))),
        Lock::Sun | Lock::Vehicle(_) | Lock::Station(_) => None,
    }
}

/// The body whose ground `frame` is over, if any.
fn home_of(frame: Frame) -> Option<Lock> {
    let afloat = matches!(frame, Frame::Space | Frame::Sun | Frame::Station(_));
    (!afloat).then(|| body_of(frame))
}

/// Where the body `lock` is at `time`, from what is in the middle: the sun, or the Earth where
/// the sun is no body.
fn place_of(solar: &Solar, lock: Lock, time: f64) -> Vec3 {
    if let Lock::Station(rank) = lock {
        let earth = place_of(solar, Lock::Earth, time);
        let station = solar.stations.get(usize::from(rank));
        return station.map_or(earth, |station| {
            earth + solar.station_place(station, time) - solar.centre
        });
    }
    match rank_of(lock) {
        None => Vec3::ZERO,
        Some(rank) => solar.from_the_sun_at(rank, time).unwrap_or_else(|| {
            rank.map_or(Vec3::ZERO, |rank| {
                solar.place(&solar.planets[rank], time) - solar.centre
            })
        }),
    }
}

/// The body the player goes along with, if any: that of its ground, or the Earth in its space.
fn followed(sight: &Sight) -> Option<Lock> {
    (sight.frame != Frame::Sun).then(|| body_of(sight.frame))
}

/// Where the player is at `time`, from the same middle: beside the body it goes along with, or
/// where it is now around the sun.
fn own_place(sight: &Sight, time: f64) -> Vec3 {
    let Some(body) = followed(sight) else {
        let middle = sight.solar.sun_place(sight.time);
        return sight.view.at - middle.unwrap_or(sight.solar.centre);
    };
    let aside = match sight.frame {
        Frame::Space => sight.view.at - sight.solar.centre,
        Frame::Station(rank) => {
            let station = &sight.solar.stations[rank];
            sight.view.at - sight.solar.station_place(station, sight.time)
        }
        _ => Vec3::ZERO,
    };
    place_of(&sight.solar, body, time) + aside
}

fn bodies(solar: &Solar) -> impl Iterator<Item = Lock> + '_ {
    let sun = solar.sun.map(|_| Lock::Sun);
    let planets = (0..solar.planets.len()).map(|rank| Lock::Planet(rank as u8));
    sun.into_iter().chain([Lock::Earth]).chain(planets)
}

fn radius_of(solar: &Solar, lock: Lock) -> f32 {
    match lock {
        Lock::Sun => solar.sun.map_or(0.0, |sun| sun.radius),
        Lock::Planet(rank) => solar.planets[usize::from(rank)].body.half,
        _ => solar.earth,
    }
}

/// The plane of the system in the picture: the middle of the view, from the sun, and the px a
/// block takes. East is on the right and the south at the foot, as seen from over it.
#[derive(Clone, Copy, Debug)]
struct Chart {
    middle: Vec2,
    scale: f32,
    size: Vec2,
}

impl Chart {
    fn of(map: &SystemMap, solar: &Solar, size: Vec2) -> Self {
        Self {
            middle: map.middle,
            scale: map.zoom * (size * (Vec2::ONE - ROOM)).min_element() * 0.49 / farthest(solar),
            size,
        }
    }

    fn at(&self, place: Vec3) -> Vec2 {
        (place.xz() - self.middle) * self.scale + middle_of(self.size)
    }

    /// How large `lock` is drawn: none so small that it does not show.
    fn radius(&self, solar: &Solar, lock: Lock) -> f32 {
        let least = match lock {
            Lock::Sun => 7.0,
            Lock::Earth => 4.5,
            _ => 3.0,
        };
        (radius_of(solar, lock) * self.scale).max(least)
    }
}

/// The middle of what the panels leave of a view of `view` px.
fn middle_of(view: Vec2) -> Vec2 {
    view * (Vec2::ONE - ROOM) / 2.0
}

/// How far the farthest body goes from the middle.
fn farthest(solar: &Solar) -> f32 {
    let earth = solar.sun.map_or(0.0, |sun| sun.earth.radius);
    solar
        .planets
        .iter()
        .map(|planet| match planet.around {
            Around::Sun => planet.orbit.radius,
            Around::Earth => earth + planet.orbit.radius,
        })
        .fold(earth.max(1.0), f32::max)
}

#[cfg(test)]
impl SystemMap {
    /// Where the system shows `lock` in a view of `view` px.
    pub fn shown_at(&self, sight: &Sight, view: Vec2, lock: Lock) -> Vec2 {
        let place = place_of(&sight.solar, lock, sight.time + self.ahead);
        Chart::of(self, &sight.solar, view).at(place)
    }

    /// Zooms `zoom` times on `lock`, as the wheel would over it.
    pub fn zoom_on(&mut self, sight: &Sight, lock: Lock, zoom: f32) {
        self.middle = place_of(&sight.solar, lock, sight.time + self.ahead).xz();
        self.zoom = zoom.clamp(1.0, MOST_ZOOM);
        self.since = f32::MAX;
    }
}

/// The image of the views, drawn while they show.
pub fn start_system_map(mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    commands.insert_resource(SystemMap {
        handle: images.add(map_image(1, UNLOADED)),
        view: MapView::default(),
        chosen: Lock::Earth,
        ahead: 0.0,
        plays: false,
        zoom: 1.0,
        middle: Vec2::ZERO,
        turn: Mat3::IDENTITY,
        near: 1.0,
        dragged: false,
        since: 0.0,
        window: None,
    });
}

/// The turn from a picture of the ball `lock` to its ground: that of the plan of the land under
/// the player, or with its home in the middle.
fn turn_to(sight: &Sight, lock: Lock) -> Mat3 {
    if home_of(sight.frame) == Some(lock) {
        let up = match rank_of(lock).flatten() {
            Some(rank) if sight.solar.planets[rank].sheets.is_none() => {
                (sight.eye - sight.planet(&sight.solar.planets[rank])).normalize_or(Vec3::Y)
            }
            _ => Vec3::Y,
        };
        return to_ground(sight, &Axes::north_up(up), lock);
    }
    let axes = Axes::north_up(Vec3::Y);
    Mat3::from_cols(axes.right, axes.top, axes.out)
}

/// Puts the views over the world map that opens, in a world with a solar system: on the plan
/// where there is land to show, else on the system.
pub fn open_system_map(
    mut commands: Commands,
    roots: Query<Entity, Added<WorldMapRoot>>,
    sight: Option<Res<SolarSight>>,
    pilot: Option<Res<Pilot>>,
    map: Option<ResMut<SystemMap>>,
    assets: Option<Res<AssetServer>>,
) {
    let sight = sight.as_ref().and_then(|sight| sight.0.as_ref());
    let (Ok(root), Some(sight), Some(mut map), Some(assets)) = (roots.single(), sight, map, assets)
    else {
        return;
    };
    let home = home_of(sight.frame);
    map.ahead = 0.0;
    map.plays = false;
    map.zoom = 1.0;
    map.middle = Vec2::ZERO;
    map.near = 1.0;
    map.since = f32::MAX;
    map.chosen = pilot
        .and_then(|pilot| pilot.lock)
        .filter(|lock| !matches!(lock, Lock::Vehicle(_) | Lock::Station(_)))
        .or(home)
        .unwrap_or(Lock::Earth);
    map.turn = turn_to(sight, map.chosen);
    if home.is_none() && map.view == MapView::Plan {
        map.view = MapView::System;
    }
    spawn_views(&mut commands, &assets, &map, root);
}

fn spawn_views(commands: &mut Commands, assets: &AssetServer, map: &SystemMap, root: Entity) {
    let font: Handle<Font> = assets.load(FONT_PATH);
    let text = |size: f32, colour: Color| {
        (
            Text::default(),
            TextFont {
                font: font.clone().into(),
                font_size: px(size).into(),
                ..default()
            },
            TextColor(colour),
            Pickable::IGNORE,
        )
    };
    let pane = commands
        .spawn((
            SystemPane,
            Name::new("System map"),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                overflow: Overflow::clip(),
                display: Display::None,
                ..default()
            },
            BackgroundColor(theme::slot()),
            ChildOf(root),
        ))
        .observe(drag_the_views)
        .observe(zoom_the_views)
        .observe(|_: On<PointerPress>, mut map: ResMut<SystemMap>| map.dragged = false)
        .observe(choose_on_click)
        .id();
    commands.spawn((
        SystemPicture,
        ImageNode::new(map.handle.clone()),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(pane),
    ));

    // what is written over it, under the panels
    commands.spawn((
        SystemLabels,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(pane),
    ));

    // the body chosen, on the right
    let panel = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(theme::space_l()),
                top: px(4.0 * theme::space_l()),
                width: px(PANEL),
                flex_direction: FlexDirection::Column,
                row_gap: px(theme::space_s()),
                padding: UiRect::all(px(theme::space_m())),
                border: UiRect::all(px(theme::bevel_width())),
                ..default()
            },
            BackgroundColor(theme::panel()),
            theme::panel_border(),
            ChildOf(pane),
        ))
        .id();
    commands.spawn((
        SystemTitle,
        text(theme::font_m(), theme::accent()),
        ChildOf(panel),
    ));
    commands.spawn((
        SystemFacts,
        text(theme::font_s(), theme::text()),
        ChildOf(panel),
    ));

    // the days ahead, at the foot
    let foot = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(theme::space_l()),
                bottom: px(theme::space_l()),
                align_items: AlignItems::Center,
                column_gap: px(theme::space_m()),
                padding: UiRect::axes(px(theme::space_m()), px(theme::space_s())),
                border: UiRect::all(px(theme::bevel_width())),
                ..default()
            },
            BackgroundColor(theme::panel()),
            theme::panel_border(),
            ChildOf(pane),
        ))
        .id();
    for (kind, label, parent) in [
        (SystemButton::Lock, "map.system.lock", panel),
        (SystemButton::Window, "map.system.window", panel),
        (SystemButton::Play, "map.system.play", foot),
        (SystemButton::Now, "map.system.now", foot),
    ] {
        let button = small_button(commands, tr(label), ButtonVariant::Default, &font);
        commands
            .entity(button)
            .insert((kind, ChildOf(parent)))
            .observe(press);
    }
    let field = SliderField {
        label: tr("map.system.days"),
        value: 0.0,
        scale: SliderScale {
            min: 0.0,
            max: DAYS_AHEAD,
            step: 0.25,
            whole: false,
            // as wide as the readout at most
            readout: |days| {
                let days = if days < 9.95 {
                    decimal(days)
                } else {
                    format!("{days:.0}")
                };
                trf("map.system.in_days", &[("days", &days)])
            },
        },
    };
    let slider = spawn_slider(commands, &field, font.clone());
    commands.entity(slider.root).insert(ChildOf(foot));
    commands.entity(slider.slider).insert(SystemSlider).observe(
        |change: On<ValueChange<f32>>, mut map: ResMut<SystemMap>| {
            map.ahead = f64::from(change.value) * DAY;
            map.plays = false;
            map.since = f32::MAX;
        },
    );

    // the views, over the pane and the plan
    let labels = MapView::ALL.map(|view| tr(view.key()));
    let views = Segmented {
        label: tr("map.views"),
        options: &labels,
        selected: MapView::ALL
            .iter()
            .position(|&view| view == map.view)
            .unwrap_or_default(),
    };
    let views = spawn_segmented(commands, &views, font);
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(theme::space_l()),
                top: px(theme::space_l()),
                ..default()
            },
            ChildOf(root),
        ))
        .add_child(views);
    commands.entity(views).observe(
        |change: On<SegmentChange>, sight: Res<SolarSight>, mut map: ResMut<SystemMap>| {
            map.view = MapView::ALL[change.index];
            map.since = f32::MAX;
            if let Some(sight) = sight.0.as_ref().filter(|_| map.view == MapView::Globe) {
                map.turn = turn_to(sight, map.chosen);
            }
        },
    );
}

/// What a button of the views does.
fn press(
    pressed: On<Activate>,
    buttons: Query<&SystemButton>,
    sight: Res<SolarSight>,
    pilot: Option<ResMut<Pilot>>,
    mut map: ResMut<SystemMap>,
) {
    let Ok(button) = buttons.get(pressed.entity) else {
        return;
    };
    map.since = f32::MAX;
    match button {
        SystemButton::Lock => {
            if let Some(mut pilot) = pilot {
                let chosen = Some(map.chosen);
                pilot.lock = if pilot.lock == chosen { None } else { chosen };
            }
        }
        SystemButton::Window => {
            if let (Some((.., Some(route))), Some(sight)) = (&map.window, &sight.0) {
                map.ahead = (route.leaves - sight.time).clamp(0.0, f64::from(DAYS_AHEAD) * DAY);
                map.plays = false;
            }
        }
        SystemButton::Play => {
            map.plays = !map.plays;
            if map.plays && map.ahead >= f64::from(DAYS_AHEAD) * DAY {
                map.ahead = 0.0;
            }
        }
        SystemButton::Now => {
            map.ahead = 0.0;
            map.plays = false;
        }
    }
}

/// A drag moves the plane of the system, or turns the ball under the cursor.
fn drag_the_views(
    drag: On<PointerDrag>,
    ui_scale: Res<UiScale>,
    views: Query<&ComputedNode, With<SystemPane>>,
    sight: Res<SolarSight>,
    mut map: ResMut<SystemMap>,
) {
    let (Some(sight), Some(view)) = (&sight.0, view_size(views.single().ok())) else {
        return;
    };
    if drag.button != PointerButton::Primary {
        return;
    }
    map.dragged = true;
    map.since = f32::MAX;
    let moved = drag.delta / ui_scale.0;
    if map.view == MapView::Globe {
        let by = moved / (ball_radius(view, map.near));
        let turn = Mat3::from_quat(Quat::from_rotation_y(by.x) * Quat::from_rotation_x(by.y));
        // back to a turn, which the many small ones of a drag wear off
        let turned = map.turn * turn.transpose();
        map.turn = Mat3::from_quat(Quat::from_mat3(&turned).normalize());
        return;
    }
    let chart = Chart::of(&map, &sight.solar, view);
    let far = farthest(&sight.solar);
    map.middle = (map.middle - moved / chart.scale).clamp(Vec2::splat(-far), Vec2::splat(far));
}

/// The radius of the ball in a view of `view` px.
fn ball_radius(view: Vec2, near: f32) -> f32 {
    (view * (Vec2::ONE - ROOM)).min_element() * 0.47 * near
}

/// The wheel zooms around the cursor.
fn zoom_the_views(
    scroll: On<PointerScroll>,
    ui_scale: Res<UiScale>,
    views: Query<(&ComputedNode, &UiGlobalTransform), With<SystemPane>>,
    sight: Res<SolarSight>,
    mut map: ResMut<SystemMap>,
) {
    let node = views.single().ok();
    let (Some(sight), Some(view)) = (&sight.0, view_size(node.map(|(node, _)| node))) else {
        return;
    };
    let steps = match scroll.unit {
        MouseScrollUnit::Line => scroll.y,
        MouseScrollUnit::Pixel => scroll.y / 40.0,
    };
    let by = ZOOM_STEP.powf(steps.clamp(-4.0, 4.0));
    map.since = f32::MAX;
    if map.view == MapView::Globe {
        map.near = (map.near * by).clamp(1.0, MOST_BALL_ZOOM);
        return;
    }
    let from_middle =
        from_view_centre(scroll.pointer.position, node, &ui_scale) + view / 2.0 - middle_of(view);
    let before = Chart::of(&map, &sight.solar, view).scale;
    map.zoom = (map.zoom * by).clamp(1.0, MOST_ZOOM);
    let after = Chart::of(&map, &sight.solar, view).scale;
    map.middle += from_middle / before - from_middle / after;
}

/// A click on a body of the system chooses it.
fn choose_on_click(
    click: On<PointerClick>,
    ui_scale: Res<UiScale>,
    views: Query<(&ComputedNode, &UiGlobalTransform), With<SystemPane>>,
    sight: Res<SolarSight>,
    mut map: ResMut<SystemMap>,
) {
    let node = views.single().ok();
    let (Some(sight), Some(view)) = (&sight.0, view_size(node.map(|(node, _)| node))) else {
        return;
    };
    if map.dragged || map.view != MapView::System || click.button != PointerButton::Primary {
        return;
    }
    let at = from_view_centre(click.pointer.position, node, &ui_scale) + view / 2.0;
    if let Some(lock) = body_at(&map, sight, view, at) {
        map.chosen = lock;
        map.since = f32::MAX;
    }
}

/// The body drawn the nearest to `at` in a view of `view` px, within reach of a click.
fn body_at(map: &SystemMap, sight: &Sight, view: Vec2, at: Vec2) -> Option<Lock> {
    let solar = &sight.solar;
    let chart = Chart::of(map, solar, view);
    bodies(solar)
        .map(|lock| {
            let place = place_of(solar, lock, sight.time + map.ahead);
            let far = chart.at(place).distance(at) - chart.radius(solar, lock);
            (lock, far)
        })
        .filter(|(_, far)| *far < CLICK_REACH)
        .min_by(|(_, a), (_, b)| a.total_cmp(b))
        .map(|(lock, _)| lock)
}

/// The days go by while the player lets them, and the parts of the views follow: which shows, and
/// the slider.
#[allow(clippy::type_complexity)]
pub fn run_the_days(
    time: Res<Time>,
    map: Option<ResMut<SystemMap>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut panes: Query<&mut Node, With<SystemPane>>,
    sliders: Query<(Entity, &SliderValue), With<SystemSlider>>,
    mut commands: Commands,
) {
    let Some(mut map) = map else {
        return;
    };
    for mut pane in &mut panes {
        set_display(&mut pane, map.view != MapView::Plan);
    }
    if panes.is_empty() || map.view == MapView::Plan {
        return;
    }
    map.since += time.delta_secs();
    if keys.just_pressed(KeyCode::Space) {
        (map.middle, map.zoom, map.near) = (Vec2::ZERO, 1.0, 1.0);
    }
    if map.plays {
        let most = f64::from(DAYS_AHEAD) * DAY;
        map.ahead = (map.ahead + time.delta_secs_f64() * DAYS_A_SECOND * DAY).min(most);
        map.plays = map.ahead < most;
    }
    let days = (map.ahead / DAY) as f32;
    for (slider, value) in &sliders {
        if (value.0 - days).abs() > 1e-3 {
            commands.entity(slider).insert(SliderValue(days));
        }
    }
}

/// A text over the picture, at a place of it in px of the picture: the name of the station of
/// that id, or another.
struct Label {
    text: String,
    at: Vec2,
    colour: Color,
    station: Option<u32>,
}

/// The flight to the body chosen, leaving when the map shows: none to where one is.
fn route_shown(map: &SystemMap, sight: &Sight) -> Option<Route> {
    if home_of(sight.frame) == Some(map.chosen) {
        return None;
    }
    let leaves = sight.time + map.ahead;
    let from = own_place(sight, leaves);
    sight.solar.route(from, rank_of(map.chosen)?, leaves)
}

/// Draws the view that shows, at most every `REDRAW_EVERY`, and what is written over it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn paint_system_map(
    mut commands: Commands,
    map: Option<ResMut<SystemMap>>,
    sight: Res<SolarSight>,
    (bakes, world, cartography): (
        Option<Res<BallBakes>>,
        Res<ClientWorldMap>,
        Option<Res<Cartography>>,
    ),
    mut images: ResMut<Assets<Image>>,
    (panes, layers): (
        Query<&ComputedNode, With<SystemPane>>,
        Query<Entity, With<SystemLabels>>,
    ),
    mut labels: Query<(Entity, &mut Text, &mut Node, &mut TextColor), With<SystemLabel>>,
    assets: Res<AssetServer>,
) {
    let (Some(mut map), Some(sight), Some(bakes), Ok(node), Ok(layer)) =
        (map, &sight.0, bakes, panes.single(), layers.single())
    else {
        return;
    };
    let Some(view) = view_size(Some(node)).filter(|_| map.view != MapView::Plan) else {
        return;
    };
    if map.since < REDRAW_EVERY {
        return;
    }
    map.since = 0.0;
    let size = (view / PIXEL).ceil().as_uvec2().max(UVec2::ONE);
    let Some(mut image) = images.get_mut(&map.handle) else {
        return;
    };
    if image.size() != size {
        image.resize(Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        });
    }
    let Some(pixels) = image.data.as_mut() else {
        return;
    };
    let mut canvas = Canvas { size, pixels };
    canvas.fill(UNLOADED);
    paint_stars(&mut canvas);
    let mut written = match map.view {
        MapView::Globe => {
            let marks = cartography
                .and_then(|cartography| cartography.waypoints.as_ref().map(marks_of))
                .unwrap_or_default();
            paint_ball(&mut canvas, &map, sight, &bakes, marks)
        }
        _ => paint_system(&mut canvas, &map, sight, &bakes, |lock| {
            name_of(&world.blocks, lock)
        }),
    };
    written
        .retain(|label| label.at.cmpge(Vec2::ZERO).all() && label.at.cmple(size.as_vec2()).all());
    let place = |node: &mut Mut<Node>, at: Vec2| {
        let at = (at * PIXEL).round();
        if (node.left, node.top) != (px(at.x), px(at.y)) {
            (node.left, node.top) = (px(at.x), px(at.y));
        }
    };
    let mut written = written.into_iter();
    for (entity, mut text, mut node, mut colour) in &mut labels {
        let Some(label) = written.next() else {
            commands.entity(entity).despawn();
            continue;
        };
        if text.0 != label.text {
            text.0 = label.text;
        }
        colour.set_if_neq(TextColor(label.colour));
        place(&mut node, label.at);
        match label.station {
            Some(id) => commands.entity(entity).insert(SystemStationLabel(id)),
            None => commands.entity(entity).remove::<SystemStationLabel>(),
        };
    }
    for label in written {
        let at = label.at * PIXEL;
        let mut spawned = commands.spawn((
            SystemLabel,
            Text::new(label.text),
            TextFont {
                font: assets.load(FONT_PATH).into(),
                font_size: px(theme::font_s()).into(),
                ..default()
            },
            TextColor(label.colour),
            TextLayout::no_wrap(),
            Node {
                position_type: PositionType::Absolute,
                left: px(at.x),
                top: px(at.y),
                ..default()
            },
            UiTransform::from_translation(Val2::percent(-50., 0.)),
            Pickable::IGNORE,
            ChildOf(layer),
        ));
        if let Some(id) = label.station {
            spawned.insert(SystemStationLabel(id));
        }
    }
}

/// Draws the orbit `orbit` around the place `around`.
fn paint_orbit(canvas: &mut Canvas, chart: &Chart, orbit: &Orbit, around: Vec3, share: f32) {
    const PARTS: i32 = 96;
    let at = |part: i32| {
        let time = orbit.period as f64 * f64::from(part) / f64::from(PARTS);
        chart.at(around + orbit.at(time))
    };
    for part in 0..PARTS {
        canvas.line(at(part), at(part + 1), 1.0, ORBITS, share);
    }
}

/// Draws the system from over its plane, as it is at the time shown.
fn paint_system(
    canvas: &mut Canvas,
    map: &SystemMap,
    sight: &Sight,
    bakes: &BallBakes,
    name: impl Fn(Lock) -> String,
) -> Vec<Label> {
    let solar = &sight.solar;
    let time = sight.time + map.ahead;
    let size = canvas.size.as_vec2();
    let chart = Chart::of(map, solar, size);
    let earth = place_of(solar, Lock::Earth, time);
    if let Some(sun) = &solar.sun {
        // its heat, deeper where it burns
        let middle = chart.at(Vec3::ZERO);
        for (from, share) in [(sun.hot_from(), 0.10), (sun.burns_from(), 0.22)] {
            let radius = from * chart.scale;
            for (at, _) in canvas.disc(middle, radius).collect::<Vec<_>>() {
                canvas.lay(at, FIRE, share);
            }
            canvas.ring(middle, radius, FIRE, 0.45);
        }
        paint_orbit(canvas, &chart, &sun.earth, Vec3::ZERO, 0.9);
        canvas.ring(chart.at(earth), sun.bubble * chart.scale, ORBITS, 0.35);
    }
    if let Some(belt) = &solar.belt {
        let mut far = belt.inner;
        while far <= belt.outer {
            canvas.ring(chart.at(earth), far * chart.scale, [0x8A, 0x7A, 0x66], 0.25);
            far += (belt.outer - belt.inner).max(1.0) / 3.0;
        }
    }
    for planet in &solar.planets {
        let around = match planet.around {
            Around::Sun => Vec3::ZERO,
            Around::Earth => earth,
        };
        paint_orbit(canvas, &chart, &planet.orbit, around, 0.9);
    }

    // the way there, and where the body will be
    let mut labels = Vec::new();
    if let Some(route) = route_shown(map, sight) {
        let by = solar.around_the_heat(route.from, route.meets);
        let mut from = route.from;
        for to in by.into_iter().chain([route.meets]) {
            canvas.line(chart.at(from), chart.at(to), 3.0, WAY, 1.0);
            from = to;
        }
        let at = chart.at(route.meets);
        let radius = chart.radius(solar, map.chosen) + 1.0;
        canvas.ring(at, radius, WAY, 0.8);
        // told apart from the body where it stands now
        let now = chart.at(place_of(solar, map.chosen, time));
        if now.distance(at) > 12.0 {
            labels.push(Label {
                text: tr("map.system.arrival").to_string(),
                at: at + Vec2::Y * (radius + 1.0),
                colour: theme::accent(),
                station: None,
            });
        }
    }

    let from_over = Axes::north_up(Vec3::Y);
    for lock in bodies(solar) {
        let place = place_of(solar, lock, time);
        let (at, radius) = (chart.at(place), chart.radius(solar, lock));
        let (turn, sun) = match rank_of(lock) {
            None => (Mat3::IDENTITY, None),
            Some(rank) => {
                let turned = ground_turn(solar, rank, time).inverse();
                let axes = [from_over.right, from_over.top, from_over.out];
                let [right, top, out] = axes.map(|axis| turned * axis);
                let sun = from_over.of(sun_way(solar, rank, time));
                (Mat3::from_cols(right, top, out), Some(sun))
            }
        };
        canvas.ball(at, radius, &Grounds::of(bakes, lock), turn, sun);
        if lock == map.chosen {
            canvas.ring(at, radius + 2.5, WAY, 0.9);
        }
        labels.push(Label {
            text: name(lock),
            at: at + Vec2::Y * (radius + 3.0),
            colour: if lock == map.chosen {
                theme::accent()
            } else {
                theme::text()
            },
            station: None,
        });
    }
    labels.extend(paint_stations(canvas, &chart, sight, time));

    let kept = apart(labels);

    // the player, on its body or in the open
    let own = match home_of(sight.frame) {
        Some(home) => {
            let top = Vec2::NEG_Y * (chart.radius(solar, home) + 4.0);
            chart.at(place_of(solar, home, time)) + top
        }
        None => chart.at(own_place(sight, time)),
    };
    for (row, half) in [(-2, 2), (-1, 1), (0, 0)] {
        for aside in -half..=half {
            let at = own.floor().as_ivec2() + IVec2::new(aside, row);
            canvas.lay(at, YOU, 1.0);
        }
    }
    kept
}

/// Draws the stations around the Earth at `time`, a square each, off its ball where they would
/// be lost on it, and gives their names.
fn paint_stations(canvas: &mut Canvas, chart: &Chart, sight: &Sight, time: f64) -> Vec<Label> {
    let solar = &sight.solar;
    let earth = chart.at(place_of(solar, Lock::Earth, time));
    let ball = chart.radius(solar, Lock::Earth) + OFF_THE_EARTH;
    let mut labels = Vec::new();
    for (rank, station) in solar.stations.iter().enumerate() {
        let mut at = chart.at(place_of(solar, Lock::Station(rank as u16), time));
        let off = at - earth;
        if off.length() < ball {
            at = earth + off.try_normalize().unwrap_or(Vec2::NEG_Y) * ball;
        }
        let corner = at.floor().as_ivec2();
        for y in -2..=2 {
            for x in -2..=2 {
                let edge = x == -2 || x == 2 || y == -2 || y == 2;
                let colour = if edge { STATION } else { [0x10, 0x30, 0x40] };
                canvas.lay(corner + IVec2::new(x, y), colour, 1.0);
            }
        }
        labels.push(Label {
            text: station.name.clone(),
            at: name_over(at),
            colour: theme::text(),
            station: Some(station.id),
        });
    }
    labels
}

/// The names of `labels` that can be read: of two over one another, that of the body chosen,
/// else of the first; the name of a station goes under its square where another is over it.
fn apart(mut labels: Vec<Label>) -> Vec<Label> {
    let mut kept: Vec<Label> = Vec::new();
    labels.sort_by_key(|label| label.colour != theme::accent());
    for mut label in labels {
        let clear = |at: Vec2| {
            kept.iter().all(|other| {
                let off = (at - other.at).abs();
                off.y * PIXEL > theme::font_s() || off.x * PIXEL > 4.0 * theme::font_s()
            })
        };
        let under = label.station.map(|_| name_under(label.at));
        if let Some(at) = std::iter::once(label.at).chain(under).find(|at| clear(*at)) {
            label.at = at;
            kept.push(label);
        }
    }
    kept
}

/// Where the name of a station goes over its square at `square`.
fn name_over(square: Vec2) -> Vec2 {
    square - Vec2::Y * (theme::font_s() / PIXEL + 3.0)
}

/// Where the name `name_over` put at `over` goes under the square instead.
fn name_under(over: Vec2) -> Vec2 {
    over + Vec2::Y * (theme::font_s() / PIXEL + 9.0)
}

/// How the ground of the planet of rank `rank`, or of the Earth, is turned at `time`.
fn ground_turn(solar: &Solar, rank: Option<usize>, time: f64) -> Quat {
    match rank {
        Some(rank) => Solar::planet_turn(&solar.planets[rank], time),
        None => solar.earth_turn(time),
    }
}

/// The way to the sun from that body, in the axes of space.
fn sun_way(solar: &Solar, rank: Option<usize>, time: f64) -> Vec3 {
    let place = match rank {
        Some(rank) => solar.place(&solar.planets[rank], time),
        None => solar.centre,
    };
    solar.sun_way(place, time)
}

/// The way of the point `at` of the map from the middle of the ball `lock` it is on the ground
/// of, in the axes of that ground.
fn way_on(solar: &Solar, lock: Lock, at: Vec3) -> Option<Vec3> {
    if home_of(solar.frame_of(at)) != Some(lock) {
        return None;
    }
    let sheets = match rank_of(lock)? {
        Some(rank) => {
            let planet = &solar.planets[rank];
            if planet.sheets.is_none() {
                return (at - planet.body.middle()).try_normalize();
            }
            planet.sheets.as_ref()
        }
        None => solar.land.as_ref(),
    };
    sheets.map(|sheets| sheets.out(f64::from(at.x), f64::from(at.z)).as_vec3())
}

/// Draws the ball of the body chosen, with the places named on it and the player.
fn paint_ball(
    canvas: &mut Canvas,
    map: &SystemMap,
    sight: &Sight,
    bakes: &BallBakes,
    marks: Vec<Mark>,
) -> Vec<Label> {
    let size = canvas.size.as_vec2();
    let (middle, radius) = (middle_of(size), ball_radius(size, map.near));
    let to_picture = map.turn.transpose();
    let solar = &sight.solar;
    let sun = rank_of(map.chosen).map(|rank| {
        let time = sight.time + map.ahead;
        let way = ground_turn(solar, rank, time).inverse() * sun_way(solar, rank, time);
        to_picture * way
    });
    let grounds = Grounds::of(bakes, map.chosen);
    canvas.ring(middle, radius + 1.0, ORBITS, 0.8);
    canvas.ball(middle, radius, &grounds, map.turn, sun);
    let mut labels = Vec::new();
    let you = (sight.eye, tr("map.system.you").to_string(), theme::accent());
    let marks = marks
        .into_iter()
        .map(|mark| (mark.at, mark.label, mark.color));
    for (at, text, colour) in marks.chain([you]) {
        let Some(way) = way_on(solar, map.chosen, at).map(|way| to_picture * way) else {
            continue;
        };
        if way.z <= 0.0 {
            continue;
        }
        let at = middle + Vec2::new(way.x, -way.y) * radius;
        let [r, g, b, _] = colour.to_srgba().to_u8_array();
        for side in 0..9 {
            let by = IVec2::new(side % 3 - 1, side / 3 - 1);
            canvas.lay(at.floor().as_ivec2() + by, [r, g, b], 1.0);
        }
        canvas.ring(at, 3.0, [0; 3], 0.6);
        labels.push(Label {
            text,
            at: at + Vec2::Y * 3.0,
            colour,
            station: None,
        });
    }
    labels
}

/// How long `seconds` is, in words.
pub fn duration(seconds: f64) -> String {
    let seconds = seconds.round().max(0.0) as i64;
    if seconds < 60 {
        trf("map.system.seconds", &[("seconds", &seconds)])
    } else {
        let parts: [(&str, &dyn std::fmt::Display); 2] =
            [("minutes", &(seconds / 60)), ("seconds", &(seconds % 60))];
        trf("map.system.minutes", &parts)
    }
}

/// What the panel says of the body chosen, a line each.
fn facts(map: &SystemMap, sight: &Sight, places: &[String]) -> Vec<String> {
    let solar = &sight.solar;
    let line = |key: &str, value: &dyn std::fmt::Display| trf(key, &[("value", value)]);
    let mut lines = Vec::new();
    let home = home_of(sight.frame);
    if home == Some(map.chosen) {
        lines.push(tr("map.system.here").to_string());
    } else {
        let time = sight.time + map.ahead;
        let place = place_of(solar, map.chosen, time);
        let far = own_place(sight, time).distance(place) - radius_of(solar, map.chosen);
        lines.push(line("map.system.distance", &distance_short(far.max(0.0))));
    }
    let radius = radius_of(solar, map.chosen);
    lines.push(line("map.system.radius", &distance_short(radius)));
    match map.chosen {
        Lock::Planet(rank) => {
            let planet = &solar.planets[usize::from(rank)];
            lines.push(line("map.system.gravity", &decimal(planet.body.strength)));
            lines.push(if planet.air > 0.0 {
                let percent = (planet.air * 100.0).round() as i32;
                line("map.system.air", &percent)
            } else {
                tr("map.system.no_air").to_string()
            });
            if planet.spin != 0 {
                let days = planet.spin.abs() as f32 / DAY as f32;
                lines.push(line("map.system.day", &decimal(days)));
            }
        }
        Lock::Sun => lines.push(tr("map.system.burns").to_string()),
        _ => {}
    }
    if let Some(sun) = solar.sun.filter(|_| map.chosen != Lock::Sun) {
        let time = sight.time + map.ahead;
        if let Some(rank) = rank_of(map.chosen) {
            let place = match rank {
                Some(rank) => solar.place(&solar.planets[rank], time),
                None => solar.centre,
            };
            let light = (solar.sun_power(place, time) * 100.0).round() as i32;
            lines.push(line("map.system.light", &light));
        }
        let heat = sun.heat(place_of(solar, map.chosen, time).length());
        if heat > 0.0 {
            lines.push(tr("map.system.hot").to_string());
        }
    }
    if let Some(route) = route_shown(map, sight) {
        lines.push(line("map.system.flight", &duration(route.seconds())));
        if !route.clear {
            lines.push(tr("map.system.through_the_heat").to_string());
        }
    }
    if let Some((.., Some(route))) = &map.window {
        let wait = (route.leaves - sight.time) / DAY;
        lines.push(if wait < 0.1 {
            tr("map.system.window_now").to_string()
        } else {
            let wait = decimal(wait as f32);
            let flight = duration(route.seconds());
            let parts: [(&str, &dyn std::fmt::Display); 2] = [("days", &wait), ("flight", &flight)];
            trf("map.system.window_in", &parts)
        });
    }
    if !places.is_empty() {
        lines.push(line("map.system.places", &places.join(", ")));
    }
    lines
}

/// Writes the panel of the body chosen, and what its buttons do now.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn tell_the_body(
    mut commands: Commands,
    map: Option<ResMut<SystemMap>>,
    sight: Res<SolarSight>,
    world: Res<ClientWorldMap>,
    (pilot, cartography): (Option<Res<Pilot>>, Option<Res<Cartography>>),
    mut texts: Query<(&mut Text, Has<SystemTitle>), Or<(With<SystemTitle>, With<SystemFacts>)>>,
    mut buttons: Query<(Entity, &SystemButton, &mut Node)>,
    added: Query<(), Added<SystemButton>>,
    mut said: Local<Option<(bool, bool)>>,
    player: Query<(), With<CurrentPlayerMarker>>,
) {
    let (Some(mut map), Some(sight)) = (map, &sight.0) else {
        return;
    };
    // the buttons of a map opened again say what they were spawned with
    if !added.is_empty() {
        *said = None;
    }
    if texts.is_empty() || player.is_empty() {
        *said = None;
        return;
    }
    let solar = &sight.solar;
    // the next good departure, looked for again as the day goes
    let home = home_of(sight.frame);
    let hour = (sight.time / 200.0) as i64;
    let asked = followed(sight).map(|from| (from, map.chosen, hour));
    let known = map
        .window
        .as_ref()
        .map(|&(from, to, hour, _)| (from, to, hour));
    if asked != known {
        map.window = asked.map(|(from, to, hour)| {
            let window = rank_of(from)
                .zip(rank_of(to))
                .and_then(|(from, to)| solar.window(from, to, sight.time));
            (from, to, hour, window)
        });
    }
    let places: Vec<String> = cartography
        .and_then(|cartography| cartography.waypoints.as_ref().map(marks_of))
        .unwrap_or_default()
        .into_iter()
        .filter(|mark| home_of(solar.frame_of(mark.at)) == Some(map.chosen))
        .map(|mark| mark.label)
        .take(NAMED)
        .collect();
    let facts = facts(&map, sight, &places).join("\n");
    let title = name_of(&world.blocks, map.chosen);
    for (mut text, titles) in &mut texts {
        let wanted = if titles { &title } else { &facts };
        if text.0 != *wanted {
            text.0.clone_from(wanted);
        }
    }
    let locked = pilot.is_some_and(|pilot| pilot.lock == Some(map.chosen));
    let now = (locked, map.plays);
    for (entity, button, mut node) in &mut buttons {
        let shows = match button {
            SystemButton::Lock => home != Some(map.chosen),
            SystemButton::Window => matches!(
                &map.window,
                Some((.., Some(route))) if route.leaves - sight.time > 0.1 * DAY
            ),
            _ => true,
        };
        set_display(&mut node, shows);
        if *said == Some(now) {
            continue;
        }
        let label = match (button, now) {
            (SystemButton::Lock, (true, _)) => "map.system.unlock",
            (SystemButton::Lock, _) => "map.system.lock",
            (SystemButton::Play, (_, true)) => "map.system.pause",
            (SystemButton::Play, _) => "map.system.play",
            _ => continue,
        };
        commands.entity(entity).queue(set_label(tr(label)));
    }
    if !buttons.is_empty() {
        *said = Some(now);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use shared::world::solar::sunny_test_system;

    use super::*;

    fn sight(time: f64, eye: Vec3) -> Sight {
        let solar = Arc::new(sunny_test_system());
        Sight {
            frame: solar.frame_of(eye),
            view: solar.view(eye, time, IVec2::ZERO),
            solar,
            eye,
            time,
            running: true,
            anchor: IVec2::ZERO,
            zoom: 1.0,
        }
    }

    fn map(ahead: f64) -> SystemMap {
        SystemMap {
            handle: Handle::default(),
            view: MapView::System,
            chosen: Lock::Planet(1),
            ahead,
            plays: false,
            zoom: 1.0,
            middle: Vec2::ZERO,
            turn: Mat3::IDENTITY,
            near: 1.0,
            dragged: false,
            since: 0.0,
            window: None,
        }
    }

    /// The bugs caught: a body one cannot click where it is drawn, or only where it is today.
    #[test]
    fn a_click_chooses_the_body_drawn_there_on_the_day_shown() {
        let sight = sight(1000.0, Vec3::new(0.0, 70.0, 0.0));
        let view = Vec2::new(900.0, 500.0);
        for ahead in [0.0, 3.0 * DAY, 9.5 * DAY] {
            let map = map(ahead);
            let chart = Chart::of(&map, &sight.solar, view);
            for lock in bodies(&sight.solar) {
                let at = chart.at(place_of(&sight.solar, lock, sight.time + ahead));
                assert!(
                    at.cmpge(Vec2::ZERO).all() && at.cmple(view).all(),
                    "{lock:?}"
                );
                assert_eq!(body_at(&map, &sight, view, at), Some(lock));
            }
            assert_eq!(body_at(&map, &sight, view, Vec2::ZERO), None);
        }
    }

    /// The bug caught: the map opened again on a body locked says "Lock", and the button unlocks.
    #[test]
    fn the_button_of_a_locked_body_says_so_each_time_the_map_opens() {
        let mut world = World::new();
        let locked = map(0.0);
        let mut pilot = Pilot::default();
        pilot.lock = Some(locked.chosen);
        world.insert_resource(pilot);
        world.insert_resource(locked);
        world.insert_resource(SolarSight(Some(sight(0.0, Vec3::new(0.0, 70.0, 0.0)))));
        world.init_resource::<ClientWorldMap>();
        world.spawn((CurrentPlayerMarker {}, Transform::default()));
        let tell = world.register_system(tell_the_body);
        for opened in ["first", "again"] {
            let title = world.spawn((SystemTitle, Text::default())).id();
            let lock = small_button(
                &mut world.commands(),
                tr("map.system.lock"),
                ButtonVariant::Default,
                &Handle::default(),
            );
            world.flush();
            world.entity_mut(lock).insert(SystemButton::Lock);
            world.run_system(tell).unwrap();
            let label = world.get::<Children>(lock).unwrap()[0];
            assert_eq!(
                world.get::<Text>(label).unwrap().0,
                tr("map.system.unlock"),
                "{opened}"
            );
            // closed: the system does not run meanwhile
            world.despawn(title);
            world.despawn(lock);
        }
    }

    /// The bug caught: the stations missing from the system, or lost on the ball of the Earth
    /// they go around.
    #[test]
    fn each_station_is_marked_with_its_name_off_the_earth() {
        use shared::world::solar::OrbitKind;
        let mut solar = sunny_test_system();
        let (lowest, highest) = solar.station_radii();
        for (id, way) in [Vec3::X, Vec3::new(0.0, 0.6, -0.8)].into_iter().enumerate() {
            let at = solar.centre + way * (lowest + highest) / 2.0;
            let name = format!("Station {id}");
            let station = solar
                .found_station((id as u32, &name), OrbitKind::Low, at, (0.0, 0))
                .unwrap();
            solar.stations.push(station);
        }
        let sight = Sight {
            solar: Arc::new(solar),
            ..sight(1000.0, Vec3::new(0.0, 70.0, 0.0))
        };
        let size = UVec2::new(450, 250);
        let mut pixels = vec![0; (size.x * size.y * 4) as usize];
        let mut canvas = Canvas {
            size,
            pixels: &mut pixels,
        };
        let map = map(0.0);
        let chart = Chart::of(&map, &sight.solar, size.as_vec2());
        let labels = paint_stations(&mut canvas, &chart, &sight, sight.time);
        let earth = chart.at(place_of(&sight.solar, Lock::Earth, sight.time));
        for station in &sight.solar.stations {
            let label = labels
                .iter()
                .find(|label| label.station == Some(station.id))
                .expect("named");
            assert_eq!(label.text, station.name);
            let off = label.at.distance(earth);
            assert!(
                off > chart.radius(&sight.solar, Lock::Earth),
                "on the Earth"
            );
        }
    }

    /// The bug caught: the name of a station lost under the name of the Earth it is drawn by.
    #[test]
    fn the_name_of_a_station_makes_way_for_that_of_the_earth() {
        let label = |text: &str, at: Vec2, station: Option<u32>| Label {
            text: text.to_string(),
            at,
            colour: theme::text(),
            station,
        };
        let earth = label("Earth", Vec2::new(100.0, 100.0), None);
        let square = earth.at + Vec2::Y * 4.0;
        let station = label("Halo", name_over(square), Some(7));
        let kept = apart(vec![earth, station]);
        let named = kept.iter().find(|label| label.station == Some(7));
        let named = named.expect("the station keeps its name");
        assert!(named.at.y > square.y, "under its square");
        assert_eq!(kept.len(), 2, "the Earth keeps its name");
    }

    /// The bug caught: a way drawn from elsewhere than the player, who is on the Earth whatever
    /// the day shown, or in the open where it floats.
    #[test]
    fn the_way_starts_from_the_player() {
        let ground = sight(1000.0, Vec3::new(0.0, 70.0, 0.0));
        let ahead = 2.0 * DAY;
        let route = route_shown(&map(ahead), &ground).expect("a way");
        let earth = place_of(&ground.solar, Lock::Earth, 1000.0 + ahead);
        assert!(route.from.distance(earth) < 1.0);

        let sun = ground.solar.sun.unwrap();
        let beside = Vec3::new(9000.0, 0.0, 2000.0);
        let afloat = sight(1000.0, sun.centre + beside);
        assert_eq!(afloat.frame, Frame::Sun);
        let route = route_shown(&map(0.0), &afloat).expect("a way");
        assert!(route.from.distance(beside) < 2.0, "{route:?}");
        // no way to where one is
        let mut here = map(0.0);
        here.chosen = Lock::Earth;
        assert_eq!(route_shown(&here, &ground), None);
    }
}
