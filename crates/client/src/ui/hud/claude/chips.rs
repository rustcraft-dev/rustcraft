//! The suggestions Claude ends its last answer with (`ClaudeNews::Chips`): buttons under the
//! transcript, over the field that writes to Claude. A click sends one as the player's message,
//! as if typed, and they go; the next message of the player clears them too.

use bevy::prelude::*;
use bevy::ui_widgets::{observe, Activate};
use bevy_renet::RenetClient;
use shared::claude::{ClaudeOrder, MAIN_THREAD};

use super::panel::ClaudePanel;
use super::send_order;
use super::threads::{ClaudeThreads, View};
use crate::ui::assets::FONT_PATH;
use crate::ui::theme;
use crate::ui::widgets::button::{small_button, ButtonVariant};

/// The row of the suggestions, over the field that writes to Claude.
#[derive(Component, Default)]
pub struct ChipsRow {
    /// The suggestions it shows.
    shown: Vec<String>,
}

/// A suggestion of Claude: a click sends it.
#[derive(Component)]
pub struct Chip(pub String);

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        fill_chips
            .after(super::panel::show_panel)
            .run_if(any_with_component::<ChipsRow>),
    );
}

/// Spawns the row of the suggestions in `panel`, empty until they come.
pub(super) fn spawn_chips_row(commands: &mut Commands, panel: Entity) {
    commands.spawn((
        ChipsRow::default(),
        Name::new("claude chips"),
        Node {
            display: Display::None,
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(theme::space_xs()),
            row_gap: px(theme::space_xs()),
            flex_shrink: 0.0,
            ..default()
        },
        ChildOf(panel),
    ));
}

/// Shows in each row the suggestions of Claude's last answer.
fn fill_chips(
    threads: Res<ClaudeThreads>,
    mut rows: Query<(Entity, &mut ChipsRow, &mut Node)>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    for (row, mut chips, mut node) in &mut rows {
        if chips.shown == threads.chips {
            continue;
        }
        chips.shown.clone_from(&threads.chips);
        commands.entity(row).despawn_related::<Children>();
        node.display = if chips.shown.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        let font = assets.load(FONT_PATH);
        for chip in &chips.shown {
            let button = small_button(&mut commands, chip, ButtonVariant::Default, &font);
            commands
                .entity(button)
                .insert((Chip(chip.clone()), ChildOf(row), observe(send_chip)));
        }
    }
}

/// Sends the suggestion clicked to Claude, as a message of the player, and shows Claude's
/// thread, where the answer comes.
fn send_chip(
    activate: On<Activate>,
    chips: Query<&Chip>,
    mut threads: ResMut<ClaudeThreads>,
    panels: Query<&ClaudePanel>,
    mut client: Option<ResMut<RenetClient>>,
) {
    let Ok(Chip(message)) = chips.get(activate.entity) else {
        return;
    };
    let order = ClaudeOrder::Tell {
        thread: MAIN_THREAD,
        message: message.clone(),
    };
    send_order(client.as_deref_mut(), &order);
    threads.chips.clear();
    if panels.iter().any(|panel| panel.view == View::List) {
        threads.show = Some(View::Thread(MAIN_THREAD));
    }
}
