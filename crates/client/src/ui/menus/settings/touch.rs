//! The Controls tab of the settings while the fingers play: what the touch controls aim at, how
//! they look and what they help with; each saved as soon as it is set.

use bevy::{prelude::*, ui_widgets::ValueChange};
use shared::GameFolderPaths;

use super::interface::spawn_row;
use crate::i18n::tr;
use crate::input::touch::settings::{
    TouchScheme, TouchSettings, BUTTON_SIZE, OPACITY, SENSITIVITY,
};
use crate::ui::settings::{write_interface_settings, InterfaceSettings};
use crate::ui::theme;
use crate::ui::widgets::list::spawn_scroll_page;
use crate::ui::widgets::segmented::{spawn_segmented, SegmentChange, Segmented};
use crate::ui::widgets::slider::{percent_label, spawn_slider, SliderField, SliderScale};

/// A slider of the tab.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TouchSlider {
    Sensitivity,
    ButtonSize,
    Opacity,
}

impl TouchSlider {
    const ALL: [Self; 3] = [Self::Sensitivity, Self::ButtonSize, Self::Opacity];

    fn label(self) -> &'static str {
        match self {
            Self::Sensitivity => tr("touch.settings.sensitivity"),
            Self::ButtonSize => tr("touch.settings.button_size"),
            Self::Opacity => tr("touch.settings.opacity"),
        }
    }

    fn bounds(self) -> (f32, f32) {
        match self {
            Self::Sensitivity => SENSITIVITY,
            Self::ButtonSize => BUTTON_SIZE,
            Self::Opacity => OPACITY,
        }
    }

    fn value(self, settings: &mut TouchSettings) -> &mut f32 {
        match self {
            Self::Sensitivity => &mut settings.sensitivity,
            Self::ButtonSize => &mut settings.button_size,
            Self::Opacity => &mut settings.opacity,
        }
    }
}

/// A switch of the tab, on first.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TouchSwitch {
    AutoStep,
    AimHelp,
    Vibration,
    LeftHanded,
}

impl TouchSwitch {
    const ALL: [Self; 4] = [
        Self::AutoStep,
        Self::AimHelp,
        Self::Vibration,
        Self::LeftHanded,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::AutoStep => tr("touch.settings.auto_step"),
            Self::AimHelp => tr("touch.settings.aim_help"),
            Self::Vibration => tr("touch.settings.vibration"),
            Self::LeftHanded => tr("touch.settings.left_handed"),
        }
    }

    fn value(self, settings: &mut TouchSettings) -> &mut bool {
        match self {
            Self::AutoStep => &mut settings.auto_step,
            Self::AimHelp => &mut settings.aim_help,
            Self::Vibration => &mut settings.vibration,
            Self::LeftHanded => &mut settings.left_handed,
        }
    }
}

/// Spawns the tab under `panel`.
pub fn spawn_touch_tab(
    commands: &mut Commands,
    panel: Entity,
    settings: TouchSettings,
    font: Handle<Font>,
) {
    let mut settings = settings.bounded();
    let (frame, page) = spawn_scroll_page(commands, theme::space_m());
    commands.entity(frame).insert(ChildOf(panel));

    let row = spawn_row(commands, page, tr("touch.settings.scheme"), &font);
    let labels = TouchScheme::ALL.map(TouchScheme::label);
    let segmented = Segmented {
        label: tr("touch.settings.scheme"),
        options: &labels,
        selected: usize::from(settings.scheme == TouchScheme::Finger),
    };
    let group = spawn_segmented(commands, &segmented, font.clone());
    commands
        .entity(group)
        .insert(ChildOf(row))
        .observe(choose_scheme);
    commands.spawn((
        Text::new(tr("touch.settings.scheme.note")),
        TextFont {
            font: font.clone().into(),
            font_size: px(theme::font_s()).into(),
            ..default()
        },
        TextColor(theme::muted()),
        ChildOf(page),
    ));

    for kind in TouchSlider::ALL {
        let (min, max) = kind.bounds();
        let field = SliderField {
            label: kind.label(),
            value: *kind.value(&mut settings),
            scale: SliderScale {
                min,
                max,
                step: 0.05,
                whole: false,
                readout: percent_label,
            },
        };
        let parts = spawn_slider(commands, &field, font.clone());
        commands.entity(parts.root).insert(ChildOf(page));
        commands
            .entity(parts.slider)
            .insert(kind)
            .observe(set_slider)
            .observe(save_on_release);
    }
    for kind in TouchSwitch::ALL {
        let row = spawn_row(commands, page, kind.label(), &font);
        let segmented = Segmented {
            label: kind.label(),
            options: &[tr("common.on"), tr("common.off")],
            selected: usize::from(!*kind.value(&mut settings)),
        };
        let group = spawn_segmented(commands, &segmented, font.clone());
        commands
            .entity(group)
            .insert((kind, ChildOf(row)))
            .observe(choose_switch);
    }
}

fn choose_scheme(
    change: On<SegmentChange>,
    mut settings: ResMut<InterfaceSettings>,
    paths: Res<GameFolderPaths>,
) {
    settings.touch.scheme = TouchScheme::ALL[change.index];
    write_interface_settings(&settings, &paths);
}

/// Sets what the slider is for, and saves it once the player is done with it.
fn set_slider(
    change: On<ValueChange<f32>>,
    sliders: Query<&TouchSlider>,
    mut settings: ResMut<InterfaceSettings>,
    paths: Res<GameFolderPaths>,
) {
    let Ok(kind) = sliders.get(change.source) else {
        return;
    };
    // whole percents: the arrows add up rounding errors
    *kind.value(&mut settings.touch) = (change.value * 100.0).round() / 100.0;
    if change.is_final {
        write_interface_settings(&settings, &paths);
    }
}

/// Saves the sliders when the finger leaves one: a tap on the track sets a value that the widget
/// never reports as final.
fn save_on_release(
    _: On<Pointer<Release>>,
    settings: Res<InterfaceSettings>,
    paths: Res<GameFolderPaths>,
) {
    write_interface_settings(&settings, &paths);
}

fn choose_switch(
    change: On<SegmentChange>,
    switches: Query<&TouchSwitch>,
    mut settings: ResMut<InterfaceSettings>,
    paths: Res<GameFolderPaths>,
) {
    let Ok(kind) = switches.get(change.entity) else {
        return;
    };
    *kind.value(&mut settings.touch) = change.index == 0;
    write_interface_settings(&settings, &paths);
}
