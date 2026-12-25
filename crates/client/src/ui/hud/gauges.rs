//! Whether a gauge of the HUD may show: the player did not hide it on the HUD tab of the
//! settings (`HudGaugeSettings`), and its module is on in the world (`ActiveFeatures`).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::ActiveFeatures;

use crate::ui::settings::{HudGauge, InterfaceSettings};
use crate::ui::theme;

/// What the update systems of the gauges ask before they show one. Every gauge shows when
/// neither resource is there, as in the tests that spawn the HUD alone.
#[derive(SystemParam)]
pub struct HudGate<'w> {
    settings: Option<Res<'w, InterfaceSettings>>,
    features: Option<Res<'w, ActiveFeatures>>,
}

impl HudGate<'_> {
    /// Whether `gauge` may show.
    pub fn shown(&self, gauge: HudGauge) -> bool {
        gauge.shown(
            self.settings.as_deref().map(|settings| &settings.hud),
            self.features.as_deref(),
        )
    }
}

/// The end of the hotbar the row of a gauge starts from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RowSide {
    Left,
    Right,
}

/// The row of a gauge over the `hotbar`, from its `side`, above the `band` px that the gauges
/// under it take; hidden until its gauge shows. `label` is what the accessibility tree reads.
pub fn gauge_row(
    hotbar: Entity,
    side: RowSide,
    band: f32,
    name: Name,
    label: AccessibleLabel,
) -> impl Bundle {
    let (left, right, flex_direction) = match side {
        RowSide::Left => (px(0.), auto(), FlexDirection::Row),
        RowSide::Right => (auto(), px(0.), FlexDirection::RowReverse),
    };
    (
        name,
        label,
        Node {
            position_type: PositionType::Absolute,
            left,
            right,
            bottom: percent(100.),
            margin: UiRect::bottom(px(band + theme::space_xs())),
            flex_direction,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(hotbar),
    )
}

/// Spawns in `row` an icon of `size` for each of `fills`: `empty`, and over it `full`, the fill.
pub fn spawn_icons<F: Component>(
    commands: &mut Commands,
    row: Entity,
    size: f32,
    [empty, full]: [Handle<Image>; 2],
    fills: impl Iterator<Item = F>,
) {
    for fill in fills {
        commands.spawn((
            ImageNode::new(empty.clone()),
            Node {
                width: px(size),
                height: px(size),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(row),
            children![(
                fill,
                ImageNode::new(full.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100.),
                    height: percent(100.),
                    ..default()
                },
                Pickable::IGNORE,
            )],
        ));
    }
}
