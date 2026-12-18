//! Claude holds the hand of the local player (`ClaudeNews::Piloting`), in a world of the player's
//! own: each fixed step plays the inputs of the last frame Claude sent (`ClaudeNews::Pilot`) in
//! place of the keys and the mouse, the camera turning as Claude looks and the hotbar following,
//! and a banner says so at the top of the screen.
//!
//! The input the client simulates is the one it sends, with its own numbers and times (`seq`,
//! `time_ms`, `sim_tick`...): the prediction plays Claude's moves as it plays the player's, with
//! no correction. What a frame does once (the inventory actions, a cast, the presses of `Glide`
//! and `ToggleFlyMode`) is played once, in the first step after it came; when no frame came for
//! `STALE_STEPS` steps, the player stands still rather than go on holding keys.
//!
//! The player takes the hand back on purpose only, sent as `ClaudeOrder::TakeBack` and applied
//! at once, without waiting for the server (`takes_back`):
//! - a key of movement (`MOVE_ACTIONS`) held for `HOLD_SECS` over the game, or a mouse button
//!   clicked over the game;
//! - never the mouse moved nor the wheel turned, nor any other key: the keys that open Claude's
//!   drawer and the chat, Escape, the hotbar... The player may watch, look around, open the
//!   drawer and write to Claude while it plays;
//! - nor anything while a dialog is open or a text field has the focus (`UIMode` not `Closed`, in
//!   this frame or the one before): the keys type and the clicks go to the dialog.
//!
//! The server tells Claude, which takes the hand again when the player asks it to go on: the
//! goal under way was kept and goes on where it was.

use bevy::ecs::system::SystemParam;
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy_renet::RenetClient;
use shared::claude::ClaudeOrder;
use shared::messages::{NetworkAction, PlayerFrameInput};
use shared::players::inventory::InventoryAction;
use shared::players::movement::Look;
use shared::players::spells::SpellCast;
use shared::players::ViewMode;

use super::builders::CLAUDE_ORANGE;
use super::text;
use crate::camera::frame_look;
use crate::camera::CameraController;
use crate::i18n::tr;
use crate::input::data::GameAction;
use crate::network::buffered_client::CurrentFrameInputs;
use crate::player::sim_clock::SimClock;
use crate::state::{GameSet, GameState, KeyMap};
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::hotbar::Hotbar;
use crate::ui::hud::UIMode;
use crate::ui::theme;

/// The steps a frame of Claude's is played for, when no other came after it, before the player
/// stands still: a little more than the jitter of the frames, one per tick of the server.
pub const STALE_STEPS: u32 = 3;
/// How long a key of movement is held over the game before it takes the hand back: a press on
/// purpose, not a key brushed.
pub const HOLD_SECS: f32 = 0.3;

/// The actions of a frame that happen on a press, played once.
const PRESSES: [NetworkAction; 2] = [NetworkAction::Glide, NetworkAction::ToggleFlyMode];

/// The keys of movement, which take the hand back once held (`HOLD_SECS`).
const MOVE_ACTIONS: [GameAction; 5] = [
    GameAction::MoveForward,
    GameAction::MoveBackward,
    GameAction::MoveLeft,
    GameAction::MoveRight,
    GameAction::Jump,
];

/// Whether Claude holds the hand of the local player, and the last frame it played.
#[derive(Resource, Debug, Default)]
pub struct ClaudePilot {
    holds: bool,
    /// The last frame, without what it does once.
    last: Option<PlayerFrameInput>,
    /// What the frames since the last step do once.
    once: Once,
    /// The steps played since the last frame came.
    idle_steps: u32,
    /// Whether the last frame came after the last step: no step played it yet.
    unplayed: bool,
    /// Whether the player took the hand back (`take_back`), rather than Claude giving it.
    taken_back: bool,
    /// What the frames did since the black box last read it (`take_counts`).
    counts: FrameCounts,
}

/// What came of Claude's frames over a while: the black box of the client writes them once a
/// second while Claude holds the hand (`blackbox`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FrameCounts {
    /// The frames that came while Claude held the hand.
    pub received: u32,
    /// The steps that played a frame for the first time.
    pub played: u32,
    /// The steps that played a frame again, none newer having come.
    pub replayed: u32,
    /// The steps that stood still, no frame having come for `STALE_STEPS` steps.
    pub stale: u32,
    /// The frames that a newer one replaced before any step played them: their held keys and
    /// look were never played (what they did once was).
    pub lost: u32,
}

impl FrameCounts {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// What the frames of Claude do once, until a step plays it.
#[derive(Debug, Default)]
struct Once {
    presses: HashSet<NetworkAction>,
    inventory_actions: Vec<InventoryAction>,
    cast: Option<SpellCast>,
}

/// What a step plays of Claude's hand.
#[derive(Debug, Clone, PartialEq)]
pub struct Piloted {
    /// The actions held, and those that happen once with this step.
    pub inputs: HashSet<NetworkAction>,
    /// Where Claude looks, as the rotation of the look; none before its first frame.
    pub look: Option<Quat>,
    /// The hotbar slot; none before its first frame.
    pub hotbar_slot: Option<u32>,
    pub inventory_actions: Vec<InventoryAction>,
    pub cast: Option<SpellCast>,
}

impl ClaudePilot {
    /// Whether Claude holds the hand.
    pub fn holds(&self) -> bool {
        self.holds
    }

    /// Claude takes the hand (`true`) or gives it back.
    pub fn set(&mut self, holds: bool) {
        if holds != self.holds {
            let counts = self.counts;
            *self = Self {
                holds,
                counts,
                ..default()
            };
        }
    }

    /// Whether the player took the hand back, the last time Claude stopped holding it.
    pub fn taken_back(&self) -> bool {
        self.taken_back
    }

    /// What the frames did since the last call.
    pub fn take_counts(&mut self) -> FrameCounts {
        std::mem::take(&mut self.counts)
    }

    /// Takes a frame of Claude's, ignored unless it holds the hand.
    pub fn receive(&mut self, mut frame: PlayerFrameInput) {
        if !self.holds {
            return;
        }
        for press in PRESSES {
            if frame.inputs.remove(&press) {
                self.once.presses.insert(press);
            }
        }
        self.once
            .inventory_actions
            .append(&mut frame.inventory_actions);
        // a cast not played yet stays the one played
        self.once.cast = self.once.cast.take().or(frame.cast.take());
        self.last = Some(frame);
        self.idle_steps = 0;
        self.counts.received += 1;
        if self.unplayed {
            self.counts.lost += 1;
        }
        self.unplayed = true;
    }

    /// The player takes the hand back: the frames are no longer played, from now.
    pub fn take_back(&mut self) {
        self.set(false);
        self.taken_back = true;
    }

    /// What the frame of the game, which runs `steps` fixed steps, plays of Claude's hand; none
    /// when Claude does not hold it. What happens once is given once.
    pub fn step(&mut self, steps: u32) -> Option<Piloted> {
        if !self.holds {
            return None;
        }
        let fresh = self.idle_steps < STALE_STEPS;
        let once = std::mem::take(&mut self.once);
        let mut inputs = match &self.last {
            Some(last) if fresh => last.inputs.clone(),
            // no frame yet, or none for a while: the player stands still
            _ => HashSet::default(),
        };
        inputs.extend(once.presses);
        let steps = steps.max(1);
        match (&self.last, fresh) {
            (Some(_), true) => {
                let first = u32::from(std::mem::take(&mut self.unplayed));
                self.counts.played += first;
                self.counts.replayed += steps - first;
            }
            _ => self.counts.stale += steps,
        }
        self.idle_steps = self.idle_steps.saturating_add(steps);
        Some(Piloted {
            inputs,
            look: self.last.as_ref().map(|last| last.camera.rotation),
            hotbar_slot: self.last.as_ref().map(|last| last.hotbar_slot),
            inventory_actions: once.inventory_actions,
            cast: once.cast,
        })
    }
}

/// What the player did with its keys and mouse in a frame, as far as taking the hand back goes.
#[derive(Debug, Default, Clone, Copy)]
pub struct OwnInput {
    /// Whether no dialog was open nor any text field focused, in this frame and the one before.
    pub over_the_game: bool,
    /// How long a key of movement (`MOVE_ACTIONS`) has been held over the game, in seconds.
    pub moving_secs: f32,
    /// Whether a mouse button was pressed.
    pub click: bool,
}

/// Whether the player's own input takes the hand back from Claude.
pub fn takes_back(own: OwnInput) -> bool {
    own.over_the_game && (own.click || own.moving_secs >= HOLD_SECS)
}

/// The banner shown while Claude holds the hand.
#[derive(Component)]
pub struct PilotBanner;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ClaudePilot>()
        .add_systems(OnExit(GameState::Game), |mut pilot: ResMut<ClaudePilot>| {
            pilot.set(false);
        })
        .add_systems(
            Update,
            (
                take_back_on_own_input
                    .after(super::receive_news)
                    .before(crate::player::update_frame_inputs_system),
                play_the_hand
                    .after(crate::player::update_frame_inputs_system)
                    .run_if(crate::player::local_player_is_simulated),
            )
                .in_set(GameSet::Input)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            Update,
            show_banner
                .after(take_back_on_own_input)
                .run_if(in_state(GameState::Game)),
        );
}

/// The keys and buttons of the player.
#[derive(SystemParam)]
struct Hands<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    buttons: Res<'w, ButtonInput<MouseButton>>,
    key_map: Res<'w, KeyMap>,
    ui_mode: Res<'w, UIMode>,
    time: Res<'w, Time>,
}

/// Sends `ClaudeOrder::TakeBack` and stops playing Claude's frames at the first input of the
/// player's own (`takes_back`).
fn take_back_on_own_input(
    hands: Hands,
    mut pilot: ResMut<ClaudePilot>,
    mut client: Option<ResMut<RenetClient>>,
    mut closed_before: Local<bool>,
    mut moving_secs: Local<f32>,
) {
    let closed = *hands.ui_mode == UIMode::Closed;
    let over_the_game = closed && *closed_before;
    *closed_before = closed;
    let moving = MOVE_ACTIONS
        .iter()
        .filter_map(|action| hands.key_map.map.get(action))
        .flatten()
        .any(|key| hands.keys.pressed(*key));
    *moving_secs = match (pilot.holds() && over_the_game, moving) {
        (true, true) => *moving_secs + hands.time.delta_secs(),
        _ => 0.0,
    };
    if !pilot.holds() {
        return;
    }
    let own = OwnInput {
        over_the_game,
        moving_secs: *moving_secs,
        click: hands.buttons.get_just_pressed().next().is_some(),
    };
    if takes_back(own) {
        pilot.take_back();
        *moving_secs = 0.0;
        super::send_order(client.as_deref_mut(), &ClaudeOrder::TakeBack);
    }
}

/// Puts Claude's hand in the input of the frame, in place of the player's keys (which
/// `player_movement_system` and `handle_block_interactions` leave out while it holds it), and
/// turns the camera and the hotbar as it does.
fn play_the_hand(
    mut pilot: ResMut<ClaudePilot>,
    mut frame_inputs: ResMut<CurrentFrameInputs>,
    clock: Option<Res<SimClock>>,
    mut cameras: Query<(&mut CameraController, &mut Transform), With<Camera>>,
    mut hotbars: Query<&mut Hotbar>,
    view_mode: Res<ViewMode>,
) {
    let steps = clock.map_or(1, |clock| clock.steps().max(1));
    let Some(hand) = pilot.step(steps) else {
        return;
    };
    let input = &mut frame_inputs.0;
    input.inputs = hand.inputs;
    input.inventory_actions.extend(hand.inventory_actions);
    if hand.cast.is_some() {
        input.cast = hand.cast;
    }
    if let Some(look) = hand.look {
        // the camera stays where the player's eyes are; it looks where Claude does
        input.camera.rotation = look;
        let upright = Look::upright(look, false);
        for (mut controller, mut camera) in &mut cameras {
            let turned = frame_look(controller.gravity, upright);
            controller.angle_x = turned.yaw;
            controller.angle_y = turned.pitch;
            // the aim of this frame reads the camera before `camera_control_system` places it
            camera.rotation = view_mode.look(&Transform::from_rotation(look)).rotation;
        }
    }
    if let Some(slot) = hand.hotbar_slot {
        input.hotbar_slot = slot;
        for mut hotbar in &mut hotbars {
            if hotbar.selected != slot {
                hotbar.selected = slot;
            }
        }
    }
}

/// Shows the banner while Claude holds the hand, and takes it away once it gave it back.
fn show_banner(
    pilot: Res<ClaudePilot>,
    banners: Query<Entity, With<PilotBanner>>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    match (pilot.holds(), banners.iter().next()) {
        (true, None) => spawn_banner(&mut commands, &assets),
        (false, Some(_)) => {
            for banner in &banners {
                commands.entity(banner).despawn();
            }
        }
        _ => {}
    }
}

fn spawn_banner(commands: &mut Commands, assets: &AssetServer) {
    let font: Handle<Font> = assets.load(FONT_PATH);
    // across the top of the screen, clear of the badges at the right
    let holder = commands
        .spawn((
            Pickable::IGNORE,
            DespawnOnExit(GameState::Game),
            PilotBanner,
            Node {
                position_type: PositionType::Absolute,
                top: px(theme::space_l() * 2.0),
                width: percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .id();
    let banner = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                padding: UiRect::axes(px(theme::space_m()), px(theme::space_s())),
                column_gap: px(theme::space_s()),
                align_items: AlignItems::Center,
                border: UiRect::left(px(3.0)),
                ..default()
            },
            BackgroundColor(theme::panel().with_alpha(0.85)),
            BorderColor::all(CLAUDE_ORANGE),
            ChildOf(holder),
        ))
        .id();
    commands.spawn((
        Pickable::IGNORE,
        Node {
            width: px(10.0),
            height: px(10.0),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(CLAUDE_ORANGE),
        ChildOf(banner),
    ));
    let words = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(2.0),
                ..default()
            },
            ChildOf(banner),
        ))
        .id();
    commands.spawn((
        Pickable::IGNORE,
        text(
            tr("claude.pilot.title"),
            font.clone(),
            theme::font_s(),
            theme::text(),
        ),
        ChildOf(words),
    ));
    commands.spawn((
        Pickable::IGNORE,
        text(
            tr("claude.pilot.take_back"),
            font,
            theme::font_s() * 0.85,
            theme::muted(),
        ),
        ChildOf(words),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(actions: &[NetworkAction], yaw: f32, slot: u32) -> PlayerFrameInput {
        PlayerFrameInput {
            inputs: actions.iter().cloned().collect(),
            camera: Transform::from_rotation(Quat::from_rotation_y(yaw)),
            hotbar_slot: slot,
            ..default()
        }
    }

    fn holding() -> ClaudePilot {
        let mut pilot = ClaudePilot::default();
        pilot.set(true);
        pilot
    }

    #[test]
    fn frames_are_played_only_while_claude_holds_the_hand() {
        let mut pilot = ClaudePilot::default();
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.0, 0));
        assert_eq!(pilot.step(1), None, "a frame before the hand is ignored");

        pilot.set(true);
        pilot.receive(frame(&[NetworkAction::MoveForward], 1.0, 3));
        let hand = pilot.step(1).unwrap();
        assert!(hand.inputs.contains(&NetworkAction::MoveForward));
        assert_eq!(hand.look, Some(Quat::from_rotation_y(1.0)));
        assert_eq!(hand.hotbar_slot, Some(3));

        pilot.set(false);
        assert_eq!(pilot.step(1), None);
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.0, 0));
        pilot.set(true);
        let hand = pilot.step(1).unwrap();
        assert!(hand.inputs.is_empty(), "a frame given back is forgotten");
    }

    #[test]
    fn what_a_frame_does_once_is_played_once() {
        let mut pilot = holding();
        let mut first = frame(&[NetworkAction::MoveForward, NetworkAction::Glide], 0.0, 0);
        first.inventory_actions = vec![InventoryAction::Close];
        pilot.receive(first);
        let hand = pilot.step(1).unwrap();
        assert!(hand.inputs.contains(&NetworkAction::Glide));
        assert_eq!(hand.inventory_actions.len(), 1);

        let again = pilot.step(1).unwrap();
        assert!(again.inputs.contains(&NetworkAction::MoveForward), "held");
        assert!(!again.inputs.contains(&NetworkAction::Glide));
        assert!(again.inventory_actions.is_empty());
    }

    #[test]
    fn the_inventory_actions_of_frames_between_two_steps_are_all_played() {
        let mut pilot = holding();
        for _ in 0..2 {
            let mut f = frame(&[], 0.0, 0);
            f.inventory_actions = vec![InventoryAction::Close];
            pilot.receive(f);
        }
        assert_eq!(pilot.step(1).unwrap().inventory_actions.len(), 2);
    }

    #[test]
    fn the_player_stands_still_when_the_frames_stop() {
        let mut pilot = holding();
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.5, 2));
        for _ in 0..STALE_STEPS {
            assert!(!pilot.step(1).unwrap().inputs.is_empty());
        }
        let stale = pilot.step(1).unwrap();
        assert!(stale.inputs.is_empty(), "no key held without frames");
        assert_eq!(
            stale.look,
            Some(Quat::from_rotation_y(0.5)),
            "it keeps looking"
        );

        // and moves again with the next frame
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.5, 2));
        assert!(!pilot.step(1).unwrap().inputs.is_empty());
    }

    #[test]
    fn a_frame_of_several_steps_counts_them_all_towards_standing_still() {
        let mut pilot = holding();
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.0, 0));
        assert!(!pilot.step(STALE_STEPS).unwrap().inputs.is_empty());
        assert!(pilot.step(1).unwrap().inputs.is_empty());
    }

    #[test]
    fn the_player_stands_still_before_the_first_frame() {
        let mut pilot = holding();
        let hand = pilot.step(1).unwrap();
        assert!(hand.inputs.is_empty());
        assert_eq!(hand.look, None, "the camera stays the player's");
    }

    #[test]
    fn taking_the_hand_back_stops_the_frames_at_once() {
        let mut pilot = holding();
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.0, 0));
        pilot.take_back();
        assert!(!pilot.holds());
        assert_eq!(pilot.step(1), None);
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.0, 0));
        assert_eq!(pilot.step(1), None, "frames still on the way are ignored");
    }

    /// The bug caught (15/12): the hand taken back by a nudge of the mouse, a turn of the wheel
    /// or a key brushed, Claude told nothing and the goal lost. Only a key of movement held, or a
    /// click, over the game takes it back.
    #[test]
    fn only_a_move_key_held_or_a_click_over_the_game_takes_the_hand_back() {
        let over = OwnInput {
            over_the_game: true,
            ..default()
        };
        assert!(!takes_back(over), "nothing done");
        assert!(takes_back(OwnInput {
            click: true,
            ..over
        }));
        assert!(takes_back(OwnInput {
            moving_secs: HOLD_SECS * 2.0,
            ..over
        }));
        assert!(
            !takes_back(OwnInput {
                moving_secs: HOLD_SECS / 4.0,
                ..over
            }),
            "a key of movement brushed"
        );
        // typing in a field, or clicking in a dialog
        let in_a_dialog = OwnInput {
            over_the_game: false,
            moving_secs: HOLD_SECS * 2.0,
            click: true,
        };
        assert!(!takes_back(in_a_dialog));
    }

    /// The bug caught: the key that opens Claude's drawer or the chat took the hand back, as the
    /// player only wanted to write to Claude. The keys of movement are bound, and none of them
    /// is one of those.
    #[test]
    fn the_keys_of_claude_and_of_the_chat_are_no_keys_of_movement() {
        let map = crate::input::keyboard::default_bindings();
        let moves: Vec<KeyCode> = MOVE_ACTIONS
            .iter()
            .filter_map(|action| map.map.get(action))
            .flatten()
            .copied()
            .collect();
        for action in MOVE_ACTIONS {
            assert!(map.map.get(&action).is_some_and(|keys| !keys.is_empty()));
        }
        for action in [
            GameAction::TalkToClaude,
            GameAction::OpenThreads,
            GameAction::OpenChat,
        ] {
            let keys = map.map.get(&action).cloned().unwrap_or_default();
            assert!(
                keys.iter().all(|key| !moves.contains(key)),
                "{action:?} is bound to a key of movement"
            );
        }
    }

    #[test]
    fn the_frames_are_counted_as_played_replayed_lost_and_stale() {
        let mut pilot = holding();
        // two frames before a step: the first is lost
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.0, 0));
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.0, 0));
        pilot.step(1);
        // a frame of the game that runs two steps plays it, then plays it again
        pilot.receive(frame(&[NetworkAction::MoveForward], 0.0, 0));
        pilot.step(2);
        for _ in 0..STALE_STEPS {
            pilot.step(1);
        }
        let counts = pilot.take_counts();
        assert_eq!(counts.received, 3);
        assert_eq!(counts.lost, 1);
        assert_eq!(counts.played, 2);
        assert_eq!(
            counts.played + counts.replayed + counts.stale,
            1 + 2 + STALE_STEPS,
            "each step counted once"
        );
        assert!(counts.stale >= 1, "the frames stopped");
        assert!(pilot.take_counts().is_empty(), "read once");
    }

    #[test]
    fn the_counts_outlive_the_hand_given_back_and_say_who_ended_it() {
        let mut pilot = holding();
        pilot.receive(frame(&[], 0.0, 0));
        pilot.take_back();
        assert!(pilot.taken_back());
        assert_eq!(pilot.take_counts().received, 1);
        pilot.set(true);
        pilot.set(false);
        assert!(!pilot.taken_back(), "Claude gave it back");
        // frames after the hand went are not counted
        pilot.receive(frame(&[], 0.0, 0));
        assert!(pilot.take_counts().is_empty());
    }
}
