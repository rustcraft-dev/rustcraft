use bevy::prelude::*;

use crate::replay::fly::holds_the_cursor;
use crate::state::GameSet;

pub mod data;
pub mod key_names;
pub mod keyboard;
pub mod mouse;
pub mod touch;

pub use mouse::*;

/// Mouse and keyboard handling that is not tied to one domain (the key bindings are a resource).
pub fn input_plugin(app: &mut App) {
    // in every state: out of the game, the cursor is freed (`handle_mouse_system`)
    app.add_systems(
        Update,
        holds_the_cursor
            .pipe(handle_mouse_system)
            .after(GameSet::UiMode),
    )
    .add_plugins((key_names::key_names_plugin, touch::touch_plugin));
}
