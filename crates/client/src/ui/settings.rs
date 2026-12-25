//! The interface settings the player chose, saved in `interface.ron` in the game folder.

use bevy::prelude::*;
use ron::from_str;
use serde::{Deserialize, Serialize};
use shared::GameFolderPaths;

use crate::constants::INTERFACE_SETTINGS_PATH;
use crate::i18n::{tr, Language};
use crate::input::touch::settings::TouchSettings;

/// The UI scale the player asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiScaleChoice {
    /// Follows the height of the window.
    #[default]
    Auto,
    X1,
    X1_25,
    X1_5,
    X2,
    X3,
}

impl UiScaleChoice {
    pub const ALL: [UiScaleChoice; 6] = [
        UiScaleChoice::Auto,
        UiScaleChoice::X1,
        UiScaleChoice::X1_25,
        UiScaleChoice::X1_5,
        UiScaleChoice::X2,
        UiScaleChoice::X3,
    ];

    pub fn label(self) -> &'static str {
        match self {
            UiScaleChoice::Auto => tr("interface.ui_scale.auto"),
            UiScaleChoice::X1 => "1",
            UiScaleChoice::X1_25 => "1.25",
            UiScaleChoice::X1_5 => "1.5",
            UiScaleChoice::X2 => "2",
            UiScaleChoice::X3 => "3",
        }
    }

    /// The scale asked for, or `None` when the window height decides.
    pub fn factor(self) -> Option<f32> {
        match self {
            UiScaleChoice::Auto => None,
            UiScaleChoice::X1 => Some(1.0),
            UiScaleChoice::X1_25 => Some(1.25),
            UiScaleChoice::X1_5 => Some(1.5),
            UiScaleChoice::X2 => Some(2.0),
            UiScaleChoice::X3 => Some(3.0),
        }
    }
}

/// What the FPS counter in the top-right corner of the game shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FpsCounterChoice {
    Off,
    /// The frame rate alone: what a first start shows.
    #[default]
    Number,
    /// The frame rate, over a graph of the frame times of the last seconds.
    Graph,
}

impl FpsCounterChoice {
    pub const ALL: [FpsCounterChoice; 3] = [
        FpsCounterChoice::Off,
        FpsCounterChoice::Number,
        FpsCounterChoice::Graph,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FpsCounterChoice::Off => tr("common.off"),
            FpsCounterChoice::Number => tr("interface.fps.number"),
            FpsCounterChoice::Graph => tr("interface.fps.graph"),
        }
    }

    /// The choice after this one, back to `Off` after the last.
    pub fn next(self) -> FpsCounterChoice {
        let index = FpsCounterChoice::ALL.iter().position(|&c| c == self);
        FpsCounterChoice::ALL[index.map_or(0, |i| (i + 1) % FpsCounterChoice::ALL.len())]
    }
}

/// The choice of a setting that is on unless the player turns it off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnOff {
    Off,
    #[default]
    On,
}

impl OnOff {
    pub const ALL: [OnOff; 2] = [OnOff::Off, OnOff::On];

    pub fn label(self) -> &'static str {
        match self {
            OnOff::Off => tr("common.off"),
            OnOff::On => tr("common.on"),
        }
    }
}

/// Which gauges of the HUD show, chosen on the HUD tab of the settings. A gauge whose module is
/// off in the world never shows, whatever this says (`hud::gauge_shown`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HudGaugeSettings {
    pub hearts: bool,
    pub armour: bool,
    pub hunger: bool,
    pub air: bool,
    pub experience: bool,
    pub ether: bool,
    pub wings: bool,
    pub ice_axes: bool,
    pub rocket_fuel: bool,
    pub jetpack_fuel: bool,
    /// The bottle of air of the space suit (`hud::bottle`).
    pub bottle: bool,
    pub accessory: bool,
    pub grapple_hint: bool,
    pub posture: bool,
}

impl Default for HudGaugeSettings {
    fn default() -> Self {
        Self::all_on()
    }
}

impl HudGaugeSettings {
    /// Every gauge shown.
    pub fn all_on() -> Self {
        Self {
            hearts: true,
            armour: true,
            hunger: true,
            air: true,
            experience: true,
            ether: true,
            wings: true,
            ice_axes: true,
            rocket_fuel: true,
            jetpack_fuel: true,
            bottle: true,
            accessory: true,
            grapple_hint: true,
            posture: true,
        }
    }

    /// The bars of survival only: hearts, armour, hunger, air and experience; the gauges of the
    /// moves, the accessories, magic and combat hidden.
    pub fn compact() -> Self {
        Self {
            ether: false,
            wings: false,
            ice_axes: false,
            rocket_fuel: false,
            jetpack_fuel: false,
            accessory: false,
            grapple_hint: false,
            posture: false,
            ..Self::all_on()
        }
    }
}

/// A gauge of the HUD the player may hide (`HudGaugeSettings`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudGauge {
    Hearts,
    Armour,
    Hunger,
    Air,
    Experience,
    Ether,
    Wings,
    IceAxes,
    RocketFuel,
    JetpackFuel,
    Bottle,
    Accessory,
    GrappleHint,
    Posture,
}

impl HudGauge {
    #[cfg(test)]
    pub const ALL: [HudGauge; 14] = [
        HudGauge::Hearts,
        HudGauge::Armour,
        HudGauge::Hunger,
        HudGauge::Air,
        HudGauge::Experience,
        HudGauge::Ether,
        HudGauge::Wings,
        HudGauge::IceAxes,
        HudGauge::RocketFuel,
        HudGauge::JetpackFuel,
        HudGauge::Bottle,
        HudGauge::Accessory,
        HudGauge::GrappleHint,
        HudGauge::Posture,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HudGauge::Hearts => tr("settings.hud.hearts"),
            HudGauge::Armour => tr("settings.hud.armour"),
            HudGauge::Hunger => tr("settings.hud.hunger"),
            HudGauge::Air => tr("settings.hud.air"),
            HudGauge::Experience => tr("settings.hud.experience"),
            HudGauge::Ether => tr("settings.hud.ether"),
            HudGauge::Wings => tr("settings.hud.wings"),
            HudGauge::IceAxes => tr("settings.hud.ice_axes"),
            HudGauge::RocketFuel => tr("settings.hud.rocket_fuel"),
            HudGauge::JetpackFuel => tr("settings.hud.jetpack_fuel"),
            HudGauge::Bottle => tr("settings.hud.bottle"),
            HudGauge::Accessory => tr("settings.hud.accessory"),
            HudGauge::GrappleHint => tr("settings.hud.grapple_hint"),
            HudGauge::Posture => tr("settings.hud.posture"),
        }
    }

    /// The official module the gauge belongs to: off in the world, the gauge never shows.
    /// `None` for the gauges of the core.
    pub fn module(self) -> Option<&'static str> {
        use shared::features::ids;
        match self {
            HudGauge::Hearts
            | HudGauge::Armour
            | HudGauge::Air
            | HudGauge::Experience
            | HudGauge::Accessory => None,
            HudGauge::Hunger => Some(ids::SURVIVAL),
            HudGauge::Ether => Some(ids::MAGIC),
            HudGauge::Wings | HudGauge::RocketFuel | HudGauge::JetpackFuel => {
                Some(ids::AIR_MOBILITY)
            }
            HudGauge::IceAxes | HudGauge::GrappleHint => Some(ids::TRAVERSAL),
            HudGauge::Bottle => Some(ids::SPACE_LIVING),
            HudGauge::Posture => Some(ids::COMBAT),
        }
    }

    /// Whether the player shows the gauge.
    pub fn get(self, hud: &HudGaugeSettings) -> bool {
        let mut copy = *hud;
        *self.field(&mut copy)
    }

    /// Shows or hides the gauge.
    pub fn set(self, hud: &mut HudGaugeSettings, shown: bool) {
        *self.field(hud) = shown;
    }

    fn field(self, hud: &mut HudGaugeSettings) -> &mut bool {
        match self {
            HudGauge::Hearts => &mut hud.hearts,
            HudGauge::Armour => &mut hud.armour,
            HudGauge::Hunger => &mut hud.hunger,
            HudGauge::Air => &mut hud.air,
            HudGauge::Experience => &mut hud.experience,
            HudGauge::Ether => &mut hud.ether,
            HudGauge::Wings => &mut hud.wings,
            HudGauge::IceAxes => &mut hud.ice_axes,
            HudGauge::RocketFuel => &mut hud.rocket_fuel,
            HudGauge::JetpackFuel => &mut hud.jetpack_fuel,
            HudGauge::Bottle => &mut hud.bottle,
            HudGauge::Accessory => &mut hud.accessory,
            HudGauge::GrappleHint => &mut hud.grapple_hint,
            HudGauge::Posture => &mut hud.posture,
        }
    }

    /// Whether the gauge may show: the player did not hide it (`hud`, all shown when absent),
    /// and its module is on in the world (`features`, all on when absent).
    pub fn shown(
        self,
        hud: Option<&HudGaugeSettings>,
        features: Option<&shared::ActiveFeatures>,
    ) -> bool {
        hud.is_none_or(|hud| self.get(hud))
            && self
                .module()
                .is_none_or(|module| features.is_none_or(|features| features.is_enabled(module)))
    }
}

/// A language as the settings saved it before the languages were files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LanguageOfBefore {
    English,
    French,
    Portuguese,
}

impl LanguageOfBefore {
    pub fn language(self) -> Language {
        Language::of_saved(match self {
            LanguageOfBefore::English => "English",
            LanguageOfBefore::French => "French",
            LanguageOfBefore::Portuguese => "Portuguese",
        })
    }
}

/// The interface settings, saved in `interface.ron`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfaceSettings {
    pub ui_scale: UiScaleChoice,
    pub fps_counter: FpsCounterChoice,
    /// Whether the minimap shows in the top-right corner of the game.
    pub minimap: OnOff,
    /// Whether the hints of the first minutes show (`hud::first_steps`).
    pub hints: OnOff,
    /// Whether the Mouse Tweaks gestures work in the inventory: Shift+drag quick-moves every cell
    /// the pointer enters, and a notch of the wheel over a stack moves one item of it. Chosen on
    /// the Controls tab.
    pub inventory_tweaks: OnOff,
    /// Whether the way a press of jump would let the grapple's chain go along is drawn while the
    /// player hangs from it (`hud::grapple_mark`).
    pub grapple_preview: OnOff,
    /// Whether the work of Claude shows in the world: its spark, the builders of its agents, their
    /// beams and sites, their marks on the minimap and their sounds (`hud::claude::scene`).
    pub claude_in_world: OnOff,
    /// Whether the profile of the player on Discord says that they play rustcraft, while Discord
    /// runs on the computer (`crate::discord_presence`).
    pub discord_status: OnOff,
    /// The language of the game; that of the system until the player chooses one. Saved by its
    /// code, `language_code: Some("fr")`.
    #[serde(rename = "language_code")]
    pub language: Option<Language>,
    /// The language as a file of before saved it, `language: Some(French)`: read, never written,
    /// and taken as `language` when the file has no code (`load_interface_settings`).
    #[serde(rename = "language", skip_serializing)]
    pub saved_language_of_before: Option<LanguageOfBefore>,
    /// Whether a friend coming online goes without a toast; chosen in the settings of the
    /// friends' screen (`crate::friends`).
    pub mute_friends_online: bool,
    /// Which gauges of the HUD show; all of them until the player hides some.
    pub hud: HudGaugeSettings,
    /// Whether the tools of those who build the game show (the mini-game bench); chosen on the
    /// Interface tab. Read it with `developer_mode`.
    pub developer_mode: bool,
    /// The touch controls, chosen on the Touch tab.
    pub touch: TouchSettings,
}

/// Whether the work of Claude shows in the world: a run condition.
pub fn claude_in_world(settings: Res<InterfaceSettings>) -> bool {
    settings.claude_in_world == OnOff::On
}

/// Whether the developer mode is on: a run condition, for what only shows or works in it.
pub fn developer_mode(settings: Res<InterfaceSettings>) -> bool {
    settings.developer_mode
}

impl InterfaceSettings {
    /// The language the game is in: the one chosen, while its file is there, or that of the
    /// system. The tests run in English whatever the system.
    pub fn language(&self) -> Language {
        let chosen = self.language.filter(|language| language.is_available());
        if cfg!(test) {
            return chosen.unwrap_or_default();
        }
        chosen.unwrap_or_else(Language::of_system)
    }
}

/// The saved settings, or the default ones when none were saved or the file cannot be read.
pub fn load_interface_settings(paths: &GameFolderPaths) -> InterfaceSettings {
    let path = paths.game_folder_path.join(INTERFACE_SETTINGS_PATH);
    let mut settings: InterfaceSettings = crate::storage::read_to_string(&path)
        .ok()
        .and_then(|content| from_str(&content).ok())
        .unwrap_or_default();
    if settings.language.is_none() {
        settings.language = settings
            .saved_language_of_before
            .map(LanguageOfBefore::language);
    }
    settings.saved_language_of_before = None;
    settings
}

/// Writes the settings to `interface.ron` in the game folder.
pub fn write_interface_settings(settings: &InterfaceSettings, paths: &GameFolderPaths) {
    let path = paths.game_folder_path.join(INTERFACE_SETTINGS_PATH);
    crate::storage::save_ron(&path, settings, "interface settings");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::temp_paths;
    use std::fs;

    #[test]
    fn the_interface_settings_are_saved_and_loaded_back() {
        let paths = temp_paths("interface-roundtrip");
        let settings = InterfaceSettings {
            ui_scale: UiScaleChoice::X1_5,
            fps_counter: FpsCounterChoice::Graph,
            minimap: OnOff::Off,
            hints: OnOff::Off,
            inventory_tweaks: OnOff::Off,
            grapple_preview: OnOff::Off,
            claude_in_world: OnOff::Off,
            discord_status: OnOff::Off,
            language: Some(Language::new("zh-Hant")),
            saved_language_of_before: None,
            mute_friends_online: true,
            hud: HudGaugeSettings::compact(),
            developer_mode: true,
            touch: TouchSettings {
                left_handed: true,
                ..default()
            },
        };
        write_interface_settings(&settings, &paths);
        let reloaded = load_interface_settings(&paths);
        fs::remove_dir_all(&paths.game_folder_path).unwrap();
        assert_eq!(reloaded, settings);
    }

    #[test]
    fn the_language_saved_before_the_languages_were_files_reads_back() {
        let paths = temp_paths("interface-language-of-before");
        let file = paths.game_folder_path.join(INTERFACE_SETTINGS_PATH);
        for (content, code) in [
            ("(language: Some(French), ui_scale: X2)", Some("fr")),
            ("(language: Some(Portuguese))", Some("pt")),
            ("(language_code: Some(\"zh-Hans\"))", Some("zh-Hans")),
            // the code wins over the setting of before
            (
                "(language: Some(French), language_code: Some(\"pt\"))",
                Some("pt"),
            ),
            ("(language: None)", None),
        ] {
            fs::write(&file, content).unwrap();
            let read = load_interface_settings(&paths);
            assert_eq!(read.language.map(Language::code), code, "{content}");
        }
        // the rest of a file of before reads as well
        fs::write(&file, "(language: Some(French), ui_scale: X2)").unwrap();
        assert_eq!(load_interface_settings(&paths).ui_scale, UiScaleChoice::X2);
        // and it is saved by its code alone
        let read = load_interface_settings(&paths);
        write_interface_settings(&read, &paths);
        let written = fs::read_to_string(&file).unwrap();
        assert!(written.contains("language_code"), "{written}");
        assert_eq!(
            load_interface_settings(&paths).language,
            Some(Language::FRENCH)
        );
        fs::remove_dir_all(&paths.game_folder_path).unwrap();
    }

    #[test]
    fn a_missing_or_unreadable_interface_file_gives_auto() {
        let paths = temp_paths("interface-unreadable");
        let file = paths.game_folder_path.join(INTERFACE_SETTINGS_PATH);
        assert_eq!(
            load_interface_settings(&paths).ui_scale,
            UiScaleChoice::Auto
        );
        for (content, expected) in [
            ("garbage", UiScaleChoice::Auto),
            ("()", UiScaleChoice::Auto),
            ("(ui_scale: X2)", UiScaleChoice::X2),
        ] {
            fs::write(&file, content).unwrap();
            assert_eq!(
                load_interface_settings(&paths).ui_scale,
                expected,
                "{content}"
            );
        }
        fs::remove_dir_all(&paths.game_folder_path).unwrap();
    }

    #[test]
    fn every_hud_gauge_shows_unless_saved_off() {
        let old: InterfaceSettings = from_str("(ui_scale: X2, minimap: Off)").unwrap();
        assert_eq!(
            old.hud,
            HudGaugeSettings::all_on(),
            "a file saved before the gauges"
        );
        let some: InterfaceSettings = from_str("(hud: (ether: false))").unwrap();
        assert_eq!(
            some.hud,
            HudGaugeSettings {
                ether: false,
                ..HudGaugeSettings::all_on()
            }
        );
        let compact = HudGaugeSettings::compact();
        assert!(compact.hearts && compact.armour && compact.hunger && compact.air);
        assert!(compact.experience && !compact.wings && !compact.ether && !compact.posture);
    }

    #[test]
    fn a_gauge_shows_unless_hidden_or_its_module_is_off() {
        let all = HudGaugeSettings::all_on();
        for gauge in HudGauge::ALL {
            assert!(gauge.shown(None, None), "{gauge:?}");
            assert!(gauge.shown(Some(&all), None), "{gauge:?}");
            let mut hidden = all;
            gauge.set(&mut hidden, false);
            assert!(!gauge.get(&hidden) && !gauge.shown(Some(&hidden), None));
        }
        let mut features = shared::ActiveFeatures::all_default();
        assert!(HudGauge::Ether.shown(Some(&all), Some(&features)));
        features
            .enabled_modules
            .remove(shared::features::ids::MAGIC);
        assert!(!HudGauge::Ether.shown(Some(&all), Some(&features)));
        assert!(HudGauge::Hearts.shown(Some(&all), Some(&features)));
    }

    #[test]
    fn the_fps_counter_choices_go_round() {
        use FpsCounterChoice::*;
        assert_eq!(Off.next(), Number);
        assert_eq!(Number.next(), Graph);
        assert_eq!(Graph.next(), Off);
    }

    /// The names of the fields are those of the files players have.
    #[test]
    fn a_choice_reads_as_saved_and_as_its_default_in_a_file_without_it() {
        let choices = |content: &str| {
            let read: InterfaceSettings = from_str(content).unwrap();
            let on_off = (read.minimap, read.inventory_tweaks);
            (on_off, read.fps_counter, read.developer_mode)
        };
        assert_eq!(
            choices(
                "(minimap: Off, inventory_tweaks: Off, fps_counter: Graph, developer_mode: true)"
            ),
            ((OnOff::Off, OnOff::Off), FpsCounterChoice::Graph, true)
        );
        assert_eq!(
            choices("(ui_scale: X2)"),
            ((OnOff::On, OnOff::On), FpsCounterChoice::Number, false)
        );
    }
}
