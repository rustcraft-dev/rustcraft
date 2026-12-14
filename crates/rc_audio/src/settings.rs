//! The volumes the player chose. The client saves them (`crates/client/src/audio/settings.rs`).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// A volume the player sets. Every sound plays on `Effects`, `Interface` or `Weather`, and the
/// music on `Music`, scaled by `Master`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Master,
    Effects,
    Interface,
    /// The rain, the wind and the thunder: long and loud, so they have a volume of their own.
    Weather,
    /// The pieces of music (`audio::music`).
    Music,
}

impl Channel {
    pub const ALL: [Channel; 5] = [
        Channel::Master,
        Channel::Effects,
        Channel::Interface,
        Channel::Weather,
        Channel::Music,
    ];

    /// The key of its name in the language files.
    pub fn lang_key(self) -> &'static str {
        match self {
            Channel::Master => "audio.master",
            Channel::Effects => "audio.effects",
            Channel::Interface => "audio.interface",
            Channel::Weather => "audio.weather",
            Channel::Music => "audio.music",
        }
    }
}

/// Volumes from 0 (muted) to 1 (as the file is), as the sliders show them. The music's slider
/// spans a quieter range: see [`MUSIC_GAIN_AT_FULL`].
#[derive(Resource, Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(from = "SavedAudioSettings")]
pub struct AudioSettings {
    pub master: f32,
    pub effects: f32,
    pub interface: f32,
    pub weather: f32,
    /// The music's slider. Saved as `music_level`: the older `music` held the gain itself.
    #[serde(rename = "music_level")]
    pub music: f32,
}

/// The gain of the music when its slider is full. The music's slider used to give the gain
/// itself, and the music was too loud: what its 15 % gave is now its 50 %.
pub const MUSIC_GAIN_AT_FULL: f32 = 0.3;

/// The master volume before the player sets one: a little under full, so that the player can
/// still raise the game over the other sounds of the machine.
pub const DEFAULT_MASTER_VOLUME: f32 = 0.7;

/// The music's slider before the player sets it: half, behind the sounds of the world.
pub const DEFAULT_MUSIC_VOLUME: f32 = 0.5;

/// `audio.ron` as it is read: the files saved before `music_level` have `music`, the gain the
/// music played at, which converts to the slider that gives the same gain.
#[derive(Deserialize)]
#[serde(default)]
struct SavedAudioSettings {
    master: f32,
    effects: f32,
    interface: f32,
    weather: f32,
    #[serde(deserialize_with = "present")]
    music_level: Option<f32>,
    #[serde(deserialize_with = "present")]
    music: Option<f32>,
}

/// A field written in the file, as a plain value: RON would read an `Option` as `Some(...)`.
fn present<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<f32>, D::Error> {
    f32::deserialize(deserializer).map(Some)
}

impl Default for SavedAudioSettings {
    fn default() -> Self {
        let settings = AudioSettings::default();
        Self {
            master: settings.master,
            effects: settings.effects,
            interface: settings.interface,
            weather: settings.weather,
            music_level: None,
            music: None,
        }
    }
}

impl From<SavedAudioSettings> for AudioSettings {
    fn from(saved: SavedAudioSettings) -> Self {
        let music = match (saved.music_level, saved.music) {
            (Some(level), _) => level,
            (None, Some(gain)) => gain / MUSIC_GAIN_AT_FULL,
            (None, None) => DEFAULT_MUSIC_VOLUME,
        };
        Self {
            master: saved.master,
            effects: saved.effects,
            interface: saved.interface,
            weather: saved.weather,
            music: music.clamp(0.0, 1.0),
        }
    }
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master: DEFAULT_MASTER_VOLUME,
            effects: 1.0,
            interface: 1.0,
            weather: 1.0,
            music: DEFAULT_MUSIC_VOLUME,
        }
    }
}

impl AudioSettings {
    pub fn get(&self, channel: Channel) -> f32 {
        match channel {
            Channel::Master => self.master,
            Channel::Effects => self.effects,
            Channel::Interface => self.interface,
            Channel::Weather => self.weather,
            Channel::Music => self.music,
        }
    }

    /// The volume a sound of `channel` plays at.
    pub fn volume_of(&self, channel: Channel) -> f32 {
        let gain = match channel {
            Channel::Music => self.music * MUSIC_GAIN_AT_FULL,
            _ => self.get(channel),
        };
        self.master * gain
    }

    /// Sets the volume of `channel`, within 0 and 1.
    pub fn set(&mut self, channel: Channel, volume: f32) {
        let slot = match channel {
            Channel::Master => &mut self.master,
            Channel::Effects => &mut self.effects,
            Channel::Interface => &mut self.interface,
            Channel::Weather => &mut self.weather,
            Channel::Music => &mut self.music,
        };
        *slot = volume.clamp(0.0, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_channel_is_scaled_by_the_master_volume() {
        let settings = AudioSettings {
            master: 0.5,
            effects: 0.4,
            interface: 1.0,
            weather: 0.6,
            music: 0.8,
        };
        assert!((settings.volume_of(Channel::Effects) - 0.2).abs() < 1e-6);
        assert!((settings.volume_of(Channel::Music) - 0.4 * MUSIC_GAIN_AT_FULL).abs() < 1e-6);
        assert_eq!(settings.volume_of(Channel::Interface), 0.5);
        assert!((settings.volume_of(Channel::Weather) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn setting_a_volume_clamps_it() {
        let mut settings = AudioSettings::default();
        for (volume, expected) in [(1.4, 1.0), (-0.1, 0.0), (0.55, 0.55)] {
            settings.set(Channel::Effects, volume);
            assert_eq!(settings.effects, expected);
            settings.set(Channel::Weather, volume);
            assert_eq!(settings.weather, expected);
            settings.set(Channel::Music, volume);
            assert_eq!(settings.music, expected);
        }
    }

    #[test]
    fn the_music_plays_quieter_than_its_slider_shows() {
        let settings = AudioSettings {
            master: 1.0,
            ..AudioSettings::default()
        };
        assert!(settings.volume_of(Channel::Music) < settings.get(Channel::Music));
        assert!(settings.volume_of(Channel::Music) < settings.volume_of(Channel::Effects));
    }
}
