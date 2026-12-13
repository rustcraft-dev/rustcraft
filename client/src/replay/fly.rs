//! The free camera of a replay (`Eyes::Free`): a player that moves, or drags over the scene,
//! takes the camera from where it is and flies it through the scene, through the blocks too,
//! until it gives it back (`hud::ReplayButton::View`).
//!
//! It goes at the clock of the player, not at that of the scene, which is slowed. The player's own
//! view and body do not turn nor move: the panel is a dialog, and only this reads the mouse. The
//! cursor is held meanwhile (`holds_the_cursor`), unless the fingers play: a drag looks then, and a
//! stick flies.

use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;

use super::{Eyes, Playing, Replays};
use crate::camera::staging::flight;
use crate::camera::ViewSettings;
use crate::input::data::GameAction;
use crate::input::keyboard::{is_action_just_pressed, is_action_pressed};
use crate::input::touch::ActiveInput;
use crate::state::{GameState, KeyMap};
use crate::ui::hud::UIMode;
use crate::ui::menus::pause::PauseMenu;
use crate::ui::theme;

/// How long the scene plays before the player can take the camera, in seconds of the player: the
/// keys of the fight it was in are not for the camera.
const SETTLED: f64 = 1.0;
/// How far a drag goes before it takes the camera, in logical pixels.
const DRAGGED: f32 = 4.0;
/// How far from the action the camera flies, in blocks: the chunks farther may not be there.
const FARTHEST: f32 = 64.0;
/// The most the camera looks up or down, in radians.
const MAX_PITCH: f32 = 1.55;
/// The stick of the fingers, its ring and its knob, in pixels.
const RING: f32 = 120.0;
const KNOB: f32 = 48.0;
/// Over the world and the cover of a cut, under the panel.
const SURFACE: i32 = -1;

/// What hears the drags over the scene, the whole screen under the panel.
#[derive(Component)]
pub struct DragSurface;

/// The stick the fingers fly the camera with.
#[derive(Component)]
pub struct FlyStick;

#[derive(Component)]
pub(super) struct FlyKnob;

impl Playing {
    /// Whether the player can take the camera: it has seen the scene for a moment.
    fn settled(&self) -> bool {
        let played = (self.at - self.reel.window().0) / self.speed();
        self.shown.is_some() && (self.pass > 0 || (!self.covered() && played >= SETTLED))
    }

    /// Gives the player the camera, from where it is.
    fn take_the_camera(&mut self) {
        if self.eyes != Eyes::Free && self.settled() {
            self.eyes = Eyes::Free;
        }
    }
}

/// Whether the mouse looks around with the free camera of a replay: its cursor is held, though
/// the panel is a dialog.
pub fn holds_the_cursor(
    replays: Option<Res<Replays>>,
    ui_mode: Res<UIMode>,
    paused: Query<(), With<PauseMenu>>,
) -> bool {
    let free = (replays.as_ref())
        .and_then(|replays| replays.playing.as_ref())
        .is_some_and(|playing| playing.eyes == Eyes::Free);
    free && *ui_mode == UIMode::Opened && paused.is_empty()
}

/// Takes the camera when the player moves, and flies it.
#[allow(clippy::too_many_arguments)]
pub(super) fn fly_the_camera(
    mut replays: ResMut<Replays>,
    (keys, key_map): (Res<ButtonInput<KeyCode>>, Res<KeyMap>),
    mut mouse: MessageReader<MouseMotion>,
    settings: Res<ViewSettings>,
    active: Res<ActiveInput>,
    ui_mode: Res<UIMode>,
    paused: Query<(), With<PauseMenu>>,
    time: Res<Time<Real>>,
) {
    let looked: Vec2 = mouse.read().map(|motion| motion.delta).sum();
    let Some(playing) = replays.playing.as_mut() else {
        return;
    };
    if *ui_mode == UIMode::Typing || !paused.is_empty() {
        return;
    }
    let moves = [
        GameAction::MoveForward,
        GameAction::MoveBackward,
        GameAction::MoveLeft,
        GameAction::MoveRight,
    ];
    // a key held since before does not take it
    if (moves.into_iter()).any(|action| is_action_just_pressed(action, &keys, &key_map)) {
        playing.take_the_camera();
    }
    if playing.eyes != Eyes::Free {
        return;
    }
    if !active.is_touch() {
        playing.look_around(looked * settings.radians_per_pixel());
    }
    let up = playing.up();
    let Some(shown) = playing.shown.as_mut() else {
        return;
    };
    let pressed = |action| is_action_pressed(action, &keys, &key_map);
    let stick = playing.stick.x * shown.right() - playing.stick.y * shown.forward();
    let way = flight(shown, up, pressed) + stick * crate::camera::staging::FREE_SPEED;
    shown.translation += way * time.delta_secs().min(0.1);
    if let Some(action) = playing.ways.aim(playing.at) {
        shown.translation = action + (shown.translation - action).clamp_length_max(FARTHEST);
    }
}

impl Playing {
    /// What is up for the cameras that place themselves and that fly.
    fn up(&self) -> Vec3 {
        self.ways.up().unwrap_or(Vec3::Y)
    }

    /// Turns the free camera by `by`, in radians: to the right and down.
    fn look_around(&mut self, by: Vec2) {
        let level = Quat::from_rotation_arc(Vec3::Y, self.up());
        let Some(shown) = self.shown.as_mut() else {
            return;
        };
        let forward = level.inverse() * shown.forward();
        let yaw = f32::atan2(-forward.x, -forward.z) - by.x;
        let pitch = forward.y.clamp(-1.0, 1.0).asin() - by.y;
        shown.rotation = level
            * Quat::from_rotation_y(yaw)
            * Quat::from_rotation_x(pitch.clamp(-MAX_PITCH, MAX_PITCH));
    }
}

/// A drag over the scene takes the camera; a finger looks around with it.
fn drag_the_scene(
    drag: On<Pointer<Drag>>,
    mut replays: ResMut<Replays>,
    settings: Res<ViewSettings>,
    active: Res<ActiveInput>,
) {
    let Some(playing) = replays.playing.as_mut() else {
        return;
    };
    if drag.distance.length() > DRAGGED {
        playing.take_the_camera();
    }
    if playing.eyes == Eyes::Free && active.is_touch() {
        playing.look_around(drag.delta * settings.radians_per_pixel());
    }
}

fn push_the_stick(drag: On<Pointer<Drag>>, mut replays: ResMut<Replays>) {
    if let Some(playing) = replays.playing.as_mut() {
        playing.take_the_camera();
        playing.stick = (drag.distance / (RING / 2.0)).clamp_length_max(1.0);
    }
}

fn leave_the_stick(_: On<Pointer<DragEnd>>, mut replays: ResMut<Replays>) {
    if let Some(playing) = replays.playing.as_mut() {
        playing.stick = Vec2::ZERO;
    }
}

/// Lays what hears the drags over the scene while a replay plays, with the stick while the
/// fingers do, and puts its knob where it is pushed.
pub(super) fn lay_the_drag_surface(
    replays: Res<Replays>,
    active: Res<ActiveInput>,
    surfaces: Query<Entity, With<DragSurface>>,
    sticks: Query<Entity, With<FlyStick>>,
    mut knobs: Query<&mut Node, With<FlyKnob>>,
    mut commands: Commands,
) {
    let playing = replays.playing.as_ref();
    if playing.is_some() && surfaces.is_empty() {
        commands
            .spawn((
                DragSurface,
                Name::new("Replay scene"),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                ZIndex(SURFACE),
                DespawnOnExit(GameState::Game),
            ))
            .observe(drag_the_scene);
    } else if playing.is_none() {
        for surface in &surfaces {
            commands.entity(surface).despawn();
        }
    }
    let knob_at = |pushed: Vec2| {
        let middle = (RING - KNOB) / 2.0;
        (
            px(middle + pushed.x * middle),
            px(middle + pushed.y * middle),
        )
    };
    if playing.is_some() && active.is_touch() && sticks.is_empty() {
        let round = |side: f32| Node {
            position_type: PositionType::Absolute,
            width: px(side),
            height: px(side),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        let (left, top) = knob_at(Vec2::ZERO);
        commands
            .spawn((
                FlyStick,
                Name::new("Replay stick"),
                Node {
                    left: px(theme::space_xl()),
                    bottom: percent(30),
                    ..round(RING)
                },
                BackgroundColor(theme::panel().with_alpha(0.4)),
                DespawnOnExit(GameState::Game),
            ))
            .observe(push_the_stick)
            .observe(leave_the_stick)
            .with_child((
                FlyKnob,
                Node {
                    left,
                    top,
                    ..round(KNOB)
                },
                BackgroundColor(theme::text().with_alpha(0.6)),
                Pickable::IGNORE,
            ));
    } else if playing.is_none() || !active.is_touch() {
        for stick in &sticks {
            commands.entity(stick).despawn();
        }
    }
    if let Some(playing) = playing {
        for mut knob in &mut knobs {
            let (left, top) = knob_at(playing.stick);
            if (knob.left, knob.top) != (left, top) {
                (knob.left, knob.top) = (left, top);
            }
        }
    }
}
