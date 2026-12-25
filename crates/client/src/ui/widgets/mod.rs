//! The widgets of the UI. Each widget file has a `pub(super) fn plugin(app: &mut App)`, which
//! `widgets_plugin` adds.

use bevy::prelude::*;

use crate::ui::settings::InterfaceSettings;
use crate::ui::theme;

pub mod button;
pub mod corner_button;
pub mod dev_pill;
pub mod dialog;
pub mod drawer;
pub mod focus;
pub mod friends_button;
pub mod hints;
pub mod layout_gate;
pub mod list;
pub mod parked;
pub mod progress;
pub mod safe_area;
pub mod scale;
pub mod scroll;
pub mod segmented;
pub mod shortened;
pub mod slider;
pub mod slot;
pub mod soft_keyboard;
pub mod switch;
pub mod tabs;
pub mod text_field;
pub mod toast;
pub mod tooltip;
pub mod ui_targets;
pub mod web_link;

/// The border of a raised surface, a panel: `theme::panel_border`.
pub(super) fn raised_bevel() -> BorderColor {
    theme::panel_border()
}

/// The border of a recessed surface, a field or a slot: `theme::sunken_border`.
pub(super) fn sunken_bevel() -> BorderColor {
    theme::sunken_border()
}

/// Shows `node`, or takes it out of the layout.
pub(crate) fn set_display(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

pub fn widgets_plugin(app: &mut App) {
    // `add_client` inserts the saved settings; this is for apps that do not
    app.init_resource::<InterfaceSettings>();
    button::plugin(app);
    dev_pill::plugin(app);
    crate::ui::fonts::plugin(app);
    dialog::plugin(app);
    drawer::plugin(app);
    focus::plugin(app);
    friends_button::plugin(app);
    layout_gate::plugin(app);
    ui_targets::plugin(app);
    list::plugin(app);
    parked::plugin(app);
    progress::plugin(app);
    safe_area::plugin(app);
    scale::plugin(app);
    segmented::plugin(app);
    shortened::plugin(app);
    slider::plugin(app);
    slot::plugin(app);
    soft_keyboard::plugin(app);
    switch::plugin(app);
    tabs::plugin(app);
    text_field::plugin(app);
    toast::plugin(app);
    tooltip::plugin(app);
    web_link::plugin(app);
    app.add_systems(
        PostUpdate,
        roots_fit_in_the_window.in_set(bevy::ui::UiSystems::Prepare),
    );
}

/// Gives the roots of the UI no minimum size of their content: Bevy lays out each root in a cell
/// of a grid that fits the window, and since Taffy 0.14 that cell grows to the content of a root
/// whose minimum size is `auto`, so that a screen with `height: 100%` grew taller than the window
/// instead of scrolling its list.
pub(crate) fn roots_fit_in_the_window(
    mut roots: Query<&mut Node, (Changed<Node>, Without<ChildOf>)>,
) {
    for mut node in &mut roots {
        if node.min_width == Val::Auto || node.min_height == Val::Auto {
            let node = &mut *node;
            for min in [&mut node.min_width, &mut node.min_height] {
                if *min == Val::Auto {
                    *min = Val::ZERO;
                }
            }
        }
    }
}
