//! A small link to a page of the web, in the muted text of the menus and lighter under the
//! cursor or the focus: a button that opens its page in the browser (`open_on_the_web`).

use bevy::{
    input_focus::{tab_navigation::TabIndex, InputFocus},
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{observe, Activate, Button as UiButton},
};

use super::focus::FocusRing;
use crate::ui::hud::codex::text::open_on_the_web;
use crate::ui::theme;

/// The invitation to the official Discord server that the game gives, wherever it shows one.
pub const DISCORD_INVITE: &str = "https://discord.gg/NaSJ75hk7y";

/// The label of the link to the Discord server.
pub const DISCORD_LINK: &str = "discord.link";

/// A link, and the page it opens.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WebLink(pub &'static str);

/// The text of a link.
#[derive(Component)]
pub struct WebLinkLabel;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, light_the_links);
}

/// A link labelled `label` that opens `url`, in the small font.
pub fn web_link(label: &str, url: &'static str, font: Handle<Font>) -> impl Bundle {
    (
        UiButton,
        AccessibleLabel::new(label.to_string()),
        TabIndex(0),
        Hovered::default(),
        FocusRing,
        WebLink(url),
        Node {
            align_items: AlignItems::Center,
            ..default()
        },
        observe(|event: On<Activate>, links: Query<&WebLink>| {
            if let Ok(link) = links.get(event.entity) {
                open_on_the_web(link.0);
            }
        }),
        children![(
            WebLinkLabel,
            Text::new(label),
            TextFont {
                font: font.into(),
                font_size: px(theme::font_s()).into(),
                ..default()
            },
            TextColor(theme::muted()),
        )],
    )
}

/// A link lightens under the cursor or the focus: it is a button.
fn light_the_links(
    links: Query<(Entity, &Hovered, &Children), With<WebLink>>,
    focus: Res<InputFocus>,
    mut labels: Query<&mut TextColor, With<WebLinkLabel>>,
) {
    for (link, hovered, children) in &links {
        let lit = hovered.0 || focus.get() == Some(link);
        let color = if lit { theme::text() } else { theme::muted() };
        for child in children {
            if let Ok(mut text) = labels.get_mut(*child) {
                if text.0 != color {
                    text.0 = color;
                }
            }
        }
    }
}
