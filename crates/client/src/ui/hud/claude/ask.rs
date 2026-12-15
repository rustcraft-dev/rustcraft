//! A word to Claude: its key (`GameAction::TalkToClaude`) opens the drawer of the threads over the
//! game, on the list, with the field that writes to Claude ready for the keys. The pause menu is
//! not needed for it, and the world goes on behind.
//!
//! The server takes where the player stands and aims as it receives the message (its anchor,
//! `server::agent::threads::Anchor`).

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use super::panel::ClaudePanel;
use super::threads::{ClaudeThreads, View};
use crate::input::data::GameAction;
use crate::input::keyboard::is_action_just_pressed;
use crate::network::session::SessionOrigin;
use crate::state::{GameSet, GameState, KeyMap};
use crate::ui::hud::UIMode;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        open_to_write
            .after(GameSet::UiMode)
            .before(super::panel::show_panel)
            .run_if(in_state(GameState::Game)),
    );
}

/// The key opens the drawer over the game, in a world of the player's own, ready to write. A press
/// that gives `/` opens the chat instead (`chat::open_chat_on_slash`): AZERTY gives it on the key
/// of `.`, with Shift.
fn open_to_write(
    mut typed: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    key_map: Res<KeyMap>,
    ui_mode: Option<Res<UIMode>>,
    origin: Option<Res<SessionOrigin>>,
    panels: Query<(), With<ClaudePanel>>,
    mut threads: ResMut<ClaudeThreads>,
) {
    let slash = typed
        .read()
        .any(|key| key.state.is_pressed() && key.logical_key == Key::Character("/".into()));
    if slash
        || !panels.is_empty()
        || !is_action_just_pressed(GameAction::TalkToClaude, &keys, &key_map)
    {
        return;
    }
    // Claude plays in the worlds of this computer only, and over the game alone
    let own_world = origin.as_deref().is_none_or(SessionOrigin::is_world);
    if !own_world || ui_mode.is_none_or(|mode| *mode != UIMode::Closed) {
        return;
    }
    threads.show = Some(View::List);
    threads.opener = None;
    threads.write = true;
}
