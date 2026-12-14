//! The background of the menus: the flat brown ground of Braise, lit a little from the top; the
//! main menu shows the panorama of a world instead (`panorama`), darkened in brown.

use bevy::prelude::*;

use super::panorama::{PanoramaBackground, PanoramaTurns};
use crate::ui::theme;
use crate::ui::widgets::safe_area::KeepClear;

/// A background over the whole window: the flat ground, a little lighter at the top. Spawn the
/// screen's content as its children.
pub fn menu_background(_assets: &AssetServer) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: percent(100),
            ..default()
        },
        KeepClear::Content,
        children![ground()],
    )
}

/// The flat ground of the menus. On a node of its own: it stops at the borders of its node, which
/// the screen leaves beside a notch.
fn ground() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(theme::ground()),
        BackgroundGradient::from(RadialGradient {
            position: UiPosition::TOP,
            shape: RadialGradientShape::FarthestCorner,
            stops: vec![
                ColorStop::percent(theme::raise(), 0),
                ColorStop::percent(theme::ground(), 60),
            ],
            ..default()
        }),
        KeepClear::Beneath,
        Pickable::IGNORE,
    )
}

/// A background over the whole window for the main menu: the panorama of a world (`panorama`),
/// black until it is ready, and the vignette over it. Spawn the screen's content as its children.
pub fn panorama_background() -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        PanoramaBackground,
        PanoramaTurns,
        KeepClear::Content,
        children![vignette()],
    )
}

/// The vignette over the panorama: the whole of it darkened in brown, more toward the edges of
/// the window, so that the logo and the buttons read over any world.
fn vignette() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundGradient::from(RadialGradient {
            position: UiPosition::anchor(Vec2::new(0.0, -0.08)),
            stops: vec![
                ColorStop::percent(theme::ground().with_alpha(0.3), 0),
                ColorStop::percent(theme::ground().with_alpha(0.65), 70),
                ColorStop::percent(theme::ground().with_alpha(0.93), 100),
            ],
            ..default()
        }),
        KeepClear::Beneath,
        Pickable::IGNORE,
    )
}
