//! What the player chose of the touch controls, on the Touch tab of the settings, saved with the
//! interface settings.

use serde::{Deserialize, Serialize};

use crate::i18n::tr;

/// What a finger on the world aims at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TouchScheme {
    /// What the crosshair is on, wherever the finger lands.
    #[default]
    Crosshair,
    /// With a tool, a block or an empty hand, the block under the finger; the weapons keep the
    /// crosshair, which the thumb would hide the target of.
    Finger,
}

impl TouchScheme {
    pub const ALL: [TouchScheme; 2] = [TouchScheme::Crosshair, TouchScheme::Finger];

    pub fn label(self) -> &'static str {
        match self {
            TouchScheme::Crosshair => tr("touch.scheme.crosshair"),
            TouchScheme::Finger => tr("touch.scheme.finger"),
        }
    }
}

/// The bounds of the sensitivity of the look, of the size of the buttons and of their opacity.
pub const SENSITIVITY: (f32, f32) = (0.4, 2.5);
pub const BUTTON_SIZE: (f32, f32) = (0.8, 1.3);
pub const OPACITY: (f32, f32) = (0.2, 1.0);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchSettings {
    pub scheme: TouchScheme,
    /// How fast the view turns under a finger, beside the mouse sensitivity, which it leaves out.
    pub sensitivity: f32,
    pub button_size: f32,
    pub opacity: f32,
    /// The joystick at the right, the buttons at the left.
    pub left_handed: bool,
    /// Whether a block a step high is climbed without a jump while the fingers play.
    pub auto_step: bool,
    /// Whether the view turns slower while the crosshair is on a creature, never on a player.
    pub aim_help: bool,
    pub vibration: bool,
}

impl Default for TouchSettings {
    fn default() -> Self {
        Self {
            scheme: TouchScheme::default(),
            sensitivity: 1.0,
            button_size: 1.0,
            opacity: 0.6,
            left_handed: false,
            auto_step: true,
            aim_help: true,
            vibration: true,
        }
    }
}

impl TouchSettings {
    /// The settings within their bounds, whatever the file says.
    pub fn bounded(mut self) -> Self {
        let within = |value: f32, (min, max): (f32, f32), default: f32| {
            if value.is_finite() {
                value.clamp(min, max)
            } else {
                default
            }
        };
        let default = Self::default();
        self.sensitivity = within(self.sensitivity, SENSITIVITY, default.sensitivity);
        self.button_size = within(self.button_size, BUTTON_SIZE, default.button_size);
        self.opacity = within(self.opacity, OPACITY, default.opacity);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_out_of_bounds_in_the_file_still_leave_buttons_to_press() {
        let broken: TouchSettings =
            ron::from_str("(sensitivity: NaN, button_size: 0.0, opacity: -3.0)").unwrap();
        let bounded = broken.bounded();
        assert_eq!(bounded.sensitivity, TouchSettings::default().sensitivity);
        assert_eq!(bounded.button_size, BUTTON_SIZE.0);
        assert_eq!(bounded.opacity, OPACITY.0);
    }
}
