//! Claude's wand (`claude_wand`, `assets/content/rustcraft/claude.ron`): in hand, in a world of the
//! player's own, a left click sets a corner and a second one the other, which makes a box, drawn
//! in the world; a right click then opens Claude's actions on it in a wheel (describe, build
//! here, clear, copy the style, variants, undo the build), and a right click without a box drops
//! the corner. The action chosen goes to Claude as a message of the player with the box
//! (`ClaudeOrder::Ask`), which "this" and "here" of the message name; "Build here…" opens the
//! field that writes to Claude, whose next message carries the box.
//!
//! While the wand is in hand the clicks are its own: it breaks, places and uses nothing, as the
//! Architect mode takes them (`world_edit::take_input`), which wins when it is on.

use bevy::input::InputSystems;
use bevy::prelude::*;
use bevy::ui_widgets::{observe, Activate};
use bevy_renet::RenetClient;
use shared::claude::{ClaudeOrder, Selection};
use shared::content::content;
use shared::players::blocks::held_item;
use shared::players::{Player, ViewMode};
use shared::world::raycast_far;

use super::send_order;
use super::threads::{ClaudeThreads, View};
use crate::camera::CameraController;
use crate::i18n::tr;
use crate::network::buffered_client::CurrentFrameInputs;
use crate::network::session::SessionOrigin;
use crate::player::CurrentPlayerMarker;
use crate::state::{GameSet, GameState};
use crate::ui::assets::load_font;
use crate::ui::hud::{UIMode, UiDialog};
use crate::ui::theme;
use crate::ui::widgets::button::{small_button, ButtonVariant};
use crate::ui::widgets::toast::{show_toast, ToastKind};
use crate::world::ClientWorldMap;
use crate::world_edit::Architect;

/// The name of the wand in the content.
pub const WAND: &str = "claude_wand";
/// How far from the middle of the screen the actions of the wheel stand, in pixels.
const WHEEL_RADIUS: f32 = 150.0;

/// The box between the corners `a` and `b`, both included, whatever their order.
pub fn box_between(a: IVec3, b: IVec3) -> (IVec3, IVec3) {
    (a.min(b), a.max(b))
}

/// What the wand drew.
#[derive(Resource, Default)]
pub struct ClaudeWand {
    /// The first corner, until the second is clicked.
    pub first: Option<IVec3>,
    /// The box drawn, its corners in order.
    pub selection: Option<(IVec3, IVec3)>,
    /// The clicks of the frame the wand took from the game.
    clicks: Vec<MouseButton>,
}

impl ClaudeWand {
    /// Takes a click: the left one sets a corner, then the other, which makes a box; the right
    /// one asks for the wheel when there is a box, and drops the corner set else. Returns whether
    /// the wheel is to open.
    pub fn click(&mut self, button: MouseButton, aimed: Option<IVec3>) -> bool {
        match button {
            MouseButton::Left => {
                let Some(aimed) = aimed else {
                    return false;
                };
                match self.first.take() {
                    Some(first) => self.selection = Some(box_between(first, aimed)),
                    None => self.first = Some(aimed),
                }
                false
            }
            MouseButton::Right if self.selection.is_some() => true,
            _ => {
                self.first = None;
                false
            }
        }
    }

    /// The box, as the server is told it.
    pub fn told(&self) -> Option<Selection> {
        self.selection
            .map(|(min, max)| (min.to_array(), max.to_array()))
    }
}

/// An action of the wheel.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum WandAction {
    Describe,
    BuildHere,
    Clear,
    CopyStyle,
    Variants,
    Undo,
}

impl WandAction {
    pub const ALL: [Self; 6] = [
        Self::Describe,
        Self::BuildHere,
        Self::Clear,
        Self::CopyStyle,
        Self::Variants,
        Self::Undo,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Describe => "claude.wand.describe",
            Self::BuildHere => "claude.wand.build_here",
            Self::Clear => "claude.wand.clear",
            Self::CopyStyle => "claude.wand.copy_style",
            Self::Variants => "claude.wand.variants",
            Self::Undo => "claude.wand.undo",
        }
    }

    /// The message it sends Claude, in the player's language; none for "Build here…", which the
    /// player writes.
    fn message(self) -> Option<String> {
        (self != Self::BuildHere).then(|| tr(&format!("{}.ask", self.key())).to_string())
    }
}

/// On the root of the wheel of the wand.
#[derive(Component)]
pub struct WandWheel;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ClaudeWand>()
        .add_systems(OnExit(GameState::Game), |mut commands: Commands| {
            commands.insert_resource(ClaudeWand::default());
        })
        .add_systems(
            PreUpdate,
            take_clicks
                .after(InputSystems)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            Update,
            (use_wand.after(GameSet::UiMode), draw_selection).run_if(in_state(GameState::Game)),
        );
}

/// Whether the player of this game holds the wand, in a world of their own.
fn holds_wand(
    player: &Player,
    inputs: &CurrentFrameInputs,
    origin: Option<&SessionOrigin>,
) -> bool {
    let own_world = origin.is_none_or(SessionOrigin::is_world);
    let wand = content().item_named(WAND);
    own_world && wand.is_some() && held_item(player, &inputs.0) == wand
}

/// While the wand is in hand and nothing else takes the mouse, takes the clicks of the left and
/// right buttons from the game.
fn take_clicks(
    mut wand: ResMut<ClaudeWand>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    (ui_mode, architect): (Res<UIMode>, Option<Res<Architect>>),
    player: Query<&Player, With<CurrentPlayerMarker>>,
    (inputs, origin): (Res<CurrentFrameInputs>, Option<Res<SessionOrigin>>),
) {
    let Ok(player) = player.single() else {
        return;
    };
    let architect_on = architect.is_some_and(|architect| architect.on);
    if *ui_mode != UIMode::Closed || architect_on || !holds_wand(player, &inputs, origin.as_deref())
    {
        return;
    }
    for button in [MouseButton::Left, MouseButton::Right] {
        if mouse.just_pressed(button) {
            wand.clicks.push(button);
        }
        mouse.reset(button);
    }
}

/// Sets the corners where the clicks aim, and opens the wheel on the box.
#[allow(clippy::too_many_arguments)]
fn use_wand(
    mut wand: ResMut<ClaudeWand>,
    world_map: Res<ClientWorldMap>,
    view_mode: Res<ViewMode>,
    player: Query<&Transform, With<CurrentPlayerMarker>>,
    camera: Query<&Transform, (With<CameraController>, Without<CurrentPlayerMarker>)>,
    wheels: Query<(), With<WandWheel>>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    let clicks = std::mem::take(&mut wand.clicks);
    if clicks.is_empty() || !wheels.is_empty() {
        return;
    }
    let (Ok(player), Ok(camera)) = (player.single(), camera.single()) else {
        return;
    };
    let look = view_mode.look(camera);
    let target = raycast_far(&world_map.blocks, &look, &player.translation, *view_mode);
    let aimed = target.map(|target| target.position);
    for button in clicks {
        let had = wand.selection;
        if wand.click(button, aimed) {
            spawn_wheel(&mut commands, &assets);
        } else if wand.selection != had {
            let words = tr("claude.wand.selected");
            show_toast(&mut commands, words, ToastKind::Info);
        } else if wand.first.is_some() && button == MouseButton::Left {
            let words = tr("claude.wand.first");
            show_toast(&mut commands, words, ToastKind::Info);
        }
    }
}

/// Draws the box of the wand in the world, and its first corner.
fn draw_selection(wand: Res<ClaudeWand>, mut gizmos: Gizmos) {
    let colour = theme::accent();
    let cuboid = |gizmos: &mut Gizmos, min: IVec3, max: IVec3| {
        let size = (max - min + IVec3::ONE).as_vec3();
        let centre = min.as_vec3() + size / 2.0;
        // a hair larger than the blocks, so that their faces do not hide it
        gizmos.cube(
            Transform::from_translation(centre).with_scale(size + Vec3::splat(0.02)),
            colour,
        );
    };
    if let Some((min, max)) = wand.selection {
        cuboid(&mut gizmos, min, max);
    }
    if let Some(first) = wand.first {
        cuboid(&mut gizmos, first, first);
    }
}

/// Spawns the wheel of the actions over the game, which frees the cursor.
fn spawn_wheel(commands: &mut Commands, assets: &Res<AssetServer>) {
    let font = load_font(assets);
    let root = commands
        .spawn((
            WandWheel,
            UiDialog,
            DespawnOnExit(GameState::Game),
            Visibility::Visible,
            Name::new("claude wand wheel"),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            // a click beside the actions closes it
            bevy::ui_widgets::Button,
            observe(
                |activate: On<Activate>,
                 wheels: Query<(), With<WandWheel>>,
                 mut commands: Commands| {
                    if wheels.contains(activate.entity) {
                        commands.entity(activate.entity).despawn();
                    }
                },
            ),
        ))
        .id();
    let count = WandAction::ALL.len() as f32;
    for (index, action) in WandAction::ALL.into_iter().enumerate() {
        // the first at the top, then clockwise
        let angle = std::f32::consts::TAU * index as f32 / count;
        let (x, y) = (angle.sin() * WHEEL_RADIUS, -angle.cos() * WHEEL_RADIUS);
        let holder = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(50),
                    top: percent(50),
                    margin: UiRect::new(px(x), px(0), px(y), px(0)),
                    // centred on its place
                    width: px(0),
                    height: px(0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    overflow: Overflow::visible(),
                    ..default()
                },
                ChildOf(root),
            ))
            .id();
        let button = small_button(commands, tr(action.key()), ButtonVariant::Default, &font);
        commands.entity(button).insert((
            action,
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            ChildOf(holder),
            observe(choose),
        ));
    }
}

/// Sends the action chosen to Claude with the box, or opens the field for "Build here…", and
/// closes the wheel.
fn choose(
    activate: On<Activate>,
    actions: Query<&WandAction>,
    wheels: Query<Entity, With<WandWheel>>,
    wand: Res<ClaudeWand>,
    mut threads: ResMut<ClaudeThreads>,
    mut client: Option<ResMut<RenetClient>>,
    mut commands: Commands,
) {
    let Ok(&action) = actions.get(activate.entity) else {
        return;
    };
    for wheel in &wheels {
        commands.entity(wheel).despawn();
    }
    let selection = wand.told();
    match action.message() {
        Some(message) => {
            send_order(
                client.as_deref_mut(),
                &ClaudeOrder::Ask { message, selection },
            );
            threads.chips.clear();
        }
        None => {
            threads.selection = selection;
            threads.show = Some(View::Thread(shared::claude::MAIN_THREAD));
            threads.opener = None;
            threads.write = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: the wheel stayed over the menus when the session ended with it open.
    #[test]
    fn the_wheel_goes_with_the_game() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
        ))
        .init_asset::<Font>()
        .insert_state(GameState::Game)
        .add_systems(
            Startup,
            |mut commands: Commands, assets: Res<AssetServer>| spawn_wheel(&mut commands, &assets),
        );
        app.update();
        let wheels = |app: &mut App| {
            let mut wheels = app.world_mut().query::<&WandWheel>();
            wheels.iter(app.world()).count()
        };
        assert_eq!(wheels(&mut app), 1);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Menu);
        app.update();
        assert_eq!(wheels(&mut app), 0);
    }

    #[test]
    fn two_clicks_make_the_box_between_them_whatever_their_order() {
        let (a, b) = (IVec3::new(5, 2, -3), IVec3::new(-1, 7, 4));
        for (first, second) in [(a, b), (b, a)] {
            let mut wand = ClaudeWand::default();
            assert!(!wand.click(MouseButton::Left, Some(first)));
            assert_eq!(wand.selection, None, "one corner makes no box");
            assert!(!wand.click(MouseButton::Left, Some(second)));
            let (min, max) = wand.selection.expect("a box");
            assert!(min.cmple(max).all());
            for corner in [first, second] {
                assert!(corner.cmpge(min).all() && corner.cmple(max).all());
            }
            // the box made, a right click opens the wheel
            assert!(wand.click(MouseButton::Right, None));
        }
        // a right click without a box drops the corner set
        let mut wand = ClaudeWand::default();
        wand.click(MouseButton::Left, Some(a));
        assert!(!wand.click(MouseButton::Right, None));
        assert_eq!(wand.first, None);
    }
}
