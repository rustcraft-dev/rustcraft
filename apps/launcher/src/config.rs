//! `launcher.json`: the installations and the launcher's settings.

use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::{
    index::{Channel, Index},
    paths::{self, Layout},
};

/// Which build an installation runs.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Track {
    /// The newest stable release: the Stable shortcut, the only installation on this track.
    Stable,
    /// The newest nightly: the Nightly shortcut, the only installation on this track.
    Nightly,
    /// This version, never updated.
    Fixed(String),
}

/// Where an installation keeps its worlds and settings.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Worlds {
    /// The game's default folder: the one the game used before the launcher.
    Default,
    /// A folder of its own, under the launcher's `profiles/`.
    Own,
    /// The folder of another installation.
    SharedWith(String),
}

/// What to do before a build opens worlds saved by an older version.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorldPolicy {
    /// Ask each time.
    #[default]
    Ask,
    /// Save a copy, then play.
    Backup,
    /// Play without a copy.
    Play,
}

/// The block an installation shows in its slot.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BlockIcon {
    Grass,
    Dirt,
    Stone,
    Sand,
    Planks,
    Brick,
    Leaves,
    Ice,
    Ember,
    Crystal,
}

impl BlockIcon {
    pub const ALL: [BlockIcon; 10] = [
        BlockIcon::Grass,
        BlockIcon::Dirt,
        BlockIcon::Stone,
        BlockIcon::Sand,
        BlockIcon::Planks,
        BlockIcon::Brick,
        BlockIcon::Leaves,
        BlockIcon::Ice,
        BlockIcon::Ember,
        BlockIcon::Crystal,
    ];
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Installation {
    pub id: String,
    pub name: String,
    /// `None` in a file of a launcher older than the icons: the icon of its track.
    #[serde(default)]
    pub icon: Option<BlockIcon>,
    pub track: Track,
    pub worlds: Worlds,
    /// Seconds since 1970.
    #[serde(default)]
    pub last_played: Option<u64>,
    /// The version it ran last: what it runs without the network.
    #[serde(default)]
    pub last_version: Option<String>,
    /// More arguments for the game, separated by spaces.
    #[serde(default)]
    pub args: String,
    #[serde(default)]
    pub world_policy: WorldPolicy,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AfterLaunch {
    #[default]
    KeepOpen,
    Minimize,
    Close,
}

/// A language of the launcher: one of the files of `lang/` (`crate::i18n`). Saved by its English
/// name, as the first three were.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    English,
    French,
    Portuguese,
    Spanish,
    German,
    Italian,
    Dutch,
    Polish,
    Turkish,
    Czech,
    Swedish,
    Indonesian,
    Hungarian,
    Russian,
    Ukrainian,
    Vietnamese,
    Japanese,
    ChineseSimplified,
    ChineseTraditional,
    Korean,
}

impl Language {
    /// Every language, English first, in the order of the selector.
    pub const ALL: [Self; 20] = [
        Self::English,
        Self::French,
        Self::Portuguese,
        Self::Spanish,
        Self::German,
        Self::Italian,
        Self::Dutch,
        Self::Polish,
        Self::Turkish,
        Self::Czech,
        Self::Swedish,
        Self::Indonesian,
        Self::Hungarian,
        Self::Russian,
        Self::Ukrainian,
        Self::Vietnamese,
        Self::Japanese,
        Self::ChineseSimplified,
        Self::ChineseTraditional,
        Self::Korean,
    ];

    pub fn resolve(chosen: Option<Self>) -> Self {
        chosen.unwrap_or_else(|| {
            sys_locale::get_locale()
                .as_deref()
                .map_or(Self::English, Self::of_locale)
        })
    }

    /// The language of a locale of the system (`pt-BR`, `fr_CA.UTF-8`, `zh-Hant-TW`), English
    /// when the launcher has none of its own. Chinese is traditional in Taiwan, Hong Kong and
    /// Macao, or when the locale says so, simplified elsewhere.
    pub fn of_locale(locale: &str) -> Self {
        let locale = locale.split(['.', '@']).next().unwrap_or("");
        let mut tags = locale.split(['-', '_']);
        let code = tags.next().unwrap_or("").to_ascii_lowercase();
        if code == "zh" {
            let traditional = tags.any(|tag| {
                ["hant", "tw", "hk", "mo"]
                    .iter()
                    .any(|t| tag.eq_ignore_ascii_case(t))
            });
            return if traditional {
                Self::ChineseTraditional
            } else {
                Self::ChineseSimplified
            };
        }
        Self::ALL
            .into_iter()
            .find(|language| language.code() == code)
            .unwrap_or(Self::English)
    }

    /// The name of its file in `lang/`, as the game's (`assets/lang/`).
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::French => "fr",
            Self::Portuguese => "pt",
            Self::Spanish => "es",
            Self::German => "de",
            Self::Italian => "it",
            Self::Dutch => "nl",
            Self::Polish => "pl",
            Self::Turkish => "tr",
            Self::Czech => "cs",
            Self::Swedish => "sv",
            Self::Indonesian => "id",
            Self::Hungarian => "hu",
            Self::Russian => "ru",
            Self::Ukrainian => "uk",
            Self::Vietnamese => "vi",
            Self::Japanese => "ja",
            Self::ChineseSimplified => "zh-Hans",
            Self::ChineseTraditional => "zh-Hant",
            Self::Korean => "ko",
        }
    }

    /// Its name in itself, for the selector.
    pub fn native_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::French => "Français",
            Self::Portuguese => "Português (Brasil)",
            Self::Spanish => "Español",
            Self::German => "Deutsch",
            Self::Italian => "Italiano",
            Self::Dutch => "Nederlands",
            Self::Polish => "Polski",
            Self::Turkish => "Türkçe",
            Self::Czech => "Čeština",
            Self::Swedish => "Svenska",
            Self::Indonesian => "Bahasa Indonesia",
            Self::Hungarian => "Magyar",
            Self::Russian => "Русский",
            Self::Ukrainian => "Українська",
            Self::Vietnamese => "Tiếng Việt",
            Self::Japanese => "日本語",
            Self::ChineseSimplified => "简体中文",
            Self::ChineseTraditional => "繁體中文",
            Self::Korean => "한국어",
        }
    }

    /// Whether it writes a comma between the units and the decimals (2,5 GB).
    pub fn decimal_comma(self) -> bool {
        !matches!(
            self,
            Self::English
                | Self::Japanese
                | Self::ChineseSimplified
                | Self::ChineseTraditional
                | Self::Korean
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct Settings {
    /// Account, keys, video, sound and skin are the same in every installation.
    pub share_settings: bool,
    /// The launcher updates itself: at start, and prepares a new one for the next start while
    /// it runs. Off, a new launcher is only offered by a button. (The name of a launcher that
    /// only looked for one, kept for the files it wrote.)
    pub check_updates: bool,
    /// Download a new nightly as soon as the index has one.
    pub prefetch_nightly: bool,
    /// Remove the versions no installation runs any more.
    pub prune_unused: bool,
    pub after_launch: AfterLaunch,
    /// `None` follows the system.
    pub language: Option<Language>,
    /// Nightlies are listed in the patch notes and offered in the installation form.
    pub show_nightly: bool,
    /// No transitions: hover, pages and windows change at once.
    pub reduced_motion: bool,
    /// A launcher minimized when the game started comes back when it closes.
    pub reopen_after_game: bool,
    /// The newest stable version whose news the player has seen: a newer one marks the News.
    pub news_seen: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            share_settings: true,
            check_updates: true,
            prefetch_nightly: false,
            prune_unused: true,
            after_launch: AfterLaunch::KeepOpen,
            language: None,
            show_nightly: true,
            reduced_motion: false,
            reopen_after_game: true,
            news_seen: None,
        }
    }
}

/// How the installations are listed.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    LastPlayed,
    Name,
    /// The order of `installations`, which the player arranges by dragging.
    Custom,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Config {
    /// In the order the player gave them (`Sort::Custom`).
    pub installations: Vec<Installation>,
    #[serde(default)]
    pub selected: Option<String>,
    /// The order of the Installations tab.
    #[serde(default)]
    pub sort: Sort,
    #[serde(default)]
    pub settings: Settings,
    /// Where the window was and how big, when the launcher last closed.
    #[serde(default)]
    pub window: Option<Window>,
    /// Written by a launcher where Stable and Nightly are shortcuts: an older file is brought
    /// to them once ([`Config::adopt_shortcuts`]).
    #[serde(default)]
    pub shortcuts: bool,
}

/// The launcher's window, in points.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct Window {
    pub width: f32,
    pub height: f32,
    /// The position of its top left corner, when the system tells it (not under Wayland).
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,
    #[serde(default)]
    pub maximized: bool,
}

impl Window {
    /// The smallest window the pages are laid out for.
    pub const MIN: [f32; 2] = [960.0, 600.0];
    /// The size of the first window.
    pub const DEFAULT: [f32; 2] = [1120.0, 700.0];

    /// The size to open with: never under the smallest, nor absurdly large (a screen that
    /// went away).
    pub fn size(&self) -> [f32; 2] {
        let fit = |value: f32, min: f32, default: f32| {
            if value.is_finite() && value > 0.0 {
                value.clamp(min, 8192.0)
            } else {
                default
            }
        };
        [
            fit(self.width, Self::MIN[0], Self::DEFAULT[0]),
            fit(self.height, Self::MIN[1], Self::DEFAULT[1]),
        ]
    }

    /// The place to open at, when it was known and is not far off any screen.
    pub fn position(&self) -> Option<[f32; 2]> {
        let (x, y) = (self.x?, self.y?);
        let sane = |v: f32| v.is_finite() && (-4096.0..=16384.0).contains(&v);
        (sane(x) && sane(y)).then_some([x, y])
    }
}

impl Installation {
    /// Its icon: the one chosen, else the one of its track.
    pub fn icon(&self) -> BlockIcon {
        self.icon.unwrap_or(match self.track {
            Track::Stable => BlockIcon::Grass,
            Track::Nightly => BlockIcon::Ember,
            Track::Fixed(_) => BlockIcon::Stone,
        })
    }

    /// Whether it is the shortcut of a channel: it plays the newest build of it, through an
    /// installation fixed on that build ([`Config::pin`]).
    pub fn is_shortcut(&self) -> bool {
        matches!(self.track, Track::Stable | Track::Nightly)
    }

    /// The server it plays on: the test server for a nightly, else the official one.
    pub fn server(&self) -> crate::official::Server {
        if self.is_nightly() {
            crate::official::Server::Test
        } else {
            crate::official::Server::Official
        }
    }

    /// Whether it runs nightlies: its track, or the version it is fixed on.
    pub fn is_nightly(&self) -> bool {
        match &self.track {
            Track::Stable => false,
            Track::Nightly => true,
            Track::Fixed(version) => version.contains("nightly"),
        }
    }
}

impl Default for Config {
    /// The two shortcuts: Stable on the game's own folder, so that nothing changes for a player
    /// who had the game; Nightly on a folder of its own beside it.
    fn default() -> Self {
        let installation = |id: &str, name: &str, icon, track, worlds| Installation {
            id: id.into(),
            name: name.into(),
            icon: Some(icon),
            track,
            worlds,
            last_played: None,
            last_version: None,
            args: String::new(),
            world_policy: WorldPolicy::Ask,
        };
        Self {
            installations: vec![
                installation(
                    "stable",
                    shortcut_name(Channel::Stable),
                    BlockIcon::Grass,
                    Track::Stable,
                    Worlds::Default,
                ),
                installation(
                    "nightly",
                    shortcut_name(Channel::Nightly),
                    BlockIcon::Ember,
                    Track::Nightly,
                    Worlds::Own,
                ),
            ],
            selected: Some("stable".into()),
            sort: Sort::default(),
            settings: Settings::default(),
            window: None,
            shortcuts: true,
        }
    }
}

impl Config {
    /// The saved configuration, or the default one when there is none or it does not read.
    pub fn load(layout: &Layout) -> Self {
        let Some(mut config) = std::fs::read_to_string(layout.config())
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|mut value| {
                migrate(&mut value);
                serde_json::from_value::<Config>(value).ok()
            })
        else {
            return Self::default();
        };
        if !config.shortcuts {
            config.adopt_shortcuts(&crate::install::installed(layout));
            // Once: the installations it made are the player's from now on
            let _ = config.save(layout);
        }
        config.keep_shortcuts();
        config
    }

    /// Writes through a temporary file, so that a crash never leaves half a file.
    pub fn save(&self, layout: &Layout) -> std::io::Result<()> {
        std::fs::create_dir_all(&layout.home)?;
        let temporary = layout.home.join("launcher.json.tmp");
        std::fs::write(&temporary, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(temporary, layout.config())
    }

    pub fn get(&self, id: &str) -> Option<&Installation> {
        self.installations.iter().find(|i| i.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Installation> {
        self.installations.iter_mut().find(|i| i.id == id)
    }

    /// An id no installation has, made from `name`.
    pub fn new_id(&self, name: &str) -> String {
        let base: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let base = base.trim_matches('-');
        let base = if base.is_empty() {
            "installation"
        } else {
            base
        };
        let mut id = base.to_string();
        let mut n = 2;
        while self.get(&id).is_some() {
            id = format!("{base}-{n}");
            n += 1;
        }
        id
    }

    /// The game folder of `installation`. A chain of `SharedWith` is followed; a loop or a
    /// missing installation falls back to the installation's own folder.
    pub fn game_folder(&self, layout: &Layout, installation: &Installation) -> PathBuf {
        let mut current = installation;
        for _ in 0..self.installations.len() + 1 {
            match &current.worlds {
                Worlds::Default => return paths::default_game_folder(),
                Worlds::Own => return layout.profile(&current.id),
                Worlds::SharedWith(other) => match self.get(other) {
                    Some(next) => current = next,
                    None => break,
                },
            }
        }
        layout.profile(&installation.id)
    }

    /// The shortcut of `channel`.
    pub fn shortcut(&self, channel: Channel) -> Option<&Installation> {
        let track = shortcut_track(channel);
        self.installations.iter().find(|i| i.track == track)
    }

    /// The installation fixed on `version` that playing shortcut `shortcut` plays: the one that
    /// exists, else a new one named after the version, on the shortcut's worlds. Its id.
    pub fn pin(&mut self, shortcut: &str, version: &str) -> Option<String> {
        let wanted = Track::Fixed(version.to_string());
        if let Some(existing) = self.installations.iter().find(|i| i.track == wanted) {
            return Some(existing.id.clone());
        }
        let shortcut = self.get(shortcut)?.clone();
        let name = pinned_name(version);
        let id = self.new_id(&name);
        self.installations.push(Installation {
            id: id.clone(),
            name,
            icon: Some(shortcut.icon()),
            track: wanted,
            worlds: worlds_of_shortcut(&shortcut),
            last_played: None,
            last_version: Some(version.to_string()),
            args: shortcut.args.clone(),
            world_policy: shortcut.world_policy,
        });
        Some(id)
    }

    /// The installation of the older version `version`: the one fixed on it, else a new one
    /// named after it, in its own folder: an older version never shares its worlds or settings.
    pub fn older_installation(&mut self, version: &str) -> String {
        let wanted = Track::Fixed(version.to_string());
        if let Some(existing) = self.installations.iter().find(|i| i.track == wanted) {
            return existing.id.clone();
        }
        let name = crate::index::version_label(version);
        let id = self.new_id(&name);
        self.installations.push(Installation {
            id: id.clone(),
            name,
            icon: Some(BlockIcon::Stone),
            track: wanted,
            worlds: Worlds::Own,
            last_played: None,
            last_version: Some(version.to_string()),
            args: String::new(),
            world_policy: WorldPolicy::Ask,
        });
        id
    }

    /// The installations of nightlies not played for two weeks, `now` being the time: what the
    /// Installations tab offers to remove. Never a shortcut, one never played (made on
    /// purpose), nor one whose own folder others play in.
    pub fn stale_nightlies(&self, now: u64) -> Vec<String> {
        self.installations
            .iter()
            .filter(|i| !i.is_shortcut() && i.is_nightly())
            .filter(|i| {
                i.last_played
                    .is_some_and(|at| now.saturating_sub(at) > STALE_NIGHTLY)
            })
            .filter(|i| {
                i.worlds != Worlds::Own
                    || !self
                        .installations
                        .iter()
                        .any(|o| o.worlds == Worlds::SharedWith(i.id.clone()))
            })
            .map(|i| i.id.clone())
            .collect()
    }

    /// Brings the installations of a launcher where Stable and Nightly were installations to
    /// shortcuts. One installation per channel becomes its shortcut (the default one, else the
    /// first); if it was played on a known version, an installation fixed on that version takes
    /// over its name (when the player gave one), its games and its worlds. Any other one on a
    /// channel is fixed on that version, keeping its id and folder; one with no version goes.
    ///
    /// The version: the one it ran last, else (a launcher's "Join" does not note it) the newest
    /// of its channel in `installed`.
    pub fn adopt_shortcuts(&mut self, installed: &[String]) {
        for channel in [Channel::Stable, Channel::Nightly] {
            let track = shortcut_track(channel);
            let default_id = shortcut_id(channel);
            let ids: Vec<String> = self
                .installations
                .iter()
                .filter(|i| i.track == track)
                .map(|i| i.id.clone())
                .collect();
            let kept = ids
                .iter()
                .find(|id| *id == default_id)
                .or(ids.first())
                .cloned();
            let newest = installed
                .iter()
                .filter(|v| v.contains("nightly") == (channel == Channel::Nightly))
                .max_by(|a, b| crate::index::compare_versions(a, b))
                .cloned();
            for id in ids {
                let Some(installation) = self.get(&id).cloned() else {
                    continue;
                };
                let version = installation.last_version.clone().or(newest.clone());
                if Some(&id) != kept.as_ref() {
                    match version {
                        Some(version) => {
                            if let Some(other) = self.get_mut(&id) {
                                other.track = Track::Fixed(version);
                            }
                        }
                        None => {
                            for other in &mut self.installations {
                                if other.worlds == Worlds::SharedWith(id.clone()) {
                                    other.worlds = installation.worlds.clone();
                                }
                            }
                            self.installations.retain(|i| i.id != id);
                        }
                    }
                    continue;
                }
                if let (Some(played), Some(version)) = (installation.last_played, version) {
                    let fresh = !self
                        .installations
                        .iter()
                        .any(|i| i.track == Track::Fixed(version.clone()));
                    if let Some(pinned) = self.pin(&id, &version) {
                        if let Some(made) = self.get_mut(&pinned).filter(|_| fresh) {
                            if !is_shortcut_name(channel, &installation.name) {
                                made.name = installation.name.clone();
                            }
                            made.last_played = Some(played);
                        }
                        if self.selected.as_deref() == Some(id.as_str()) {
                            self.selected = Some(pinned);
                        }
                    }
                }
                if let Some(shortcut) = self.get_mut(&id) {
                    shortcut.name = shortcut_name(channel).into();
                    shortcut.last_played = None;
                }
            }
        }
        self.shortcuts = true;
    }

    /// Each channel has its shortcut, under its name: one removed by hand comes back.
    fn keep_shortcuts(&mut self) {
        for channel in [Channel::Stable, Channel::Nightly] {
            let track = shortcut_track(channel);
            if let Some(shortcut) = self.installations.iter_mut().find(|i| i.track == track) {
                shortcut.name = shortcut_name(channel).into();
                continue;
            }
            let id = match self.get(shortcut_id(channel)) {
                None => shortcut_id(channel).to_string(),
                Some(_) => self.new_id(shortcut_id(channel)),
            };
            let defaults = Config::default();
            let mut shortcut = defaults
                .shortcut(channel)
                .expect("the default configuration has both shortcuts")
                .clone();
            shortcut.id = id;
            let at = match channel {
                Channel::Stable | Channel::Older => 0,
                Channel::Nightly => 1.min(self.installations.len()),
            };
            self.installations.insert(at, shortcut);
        }
    }

    /// The versions some installation may run: what pruning must keep.
    pub fn versions_in_use(&self, index: Option<&Index>) -> Vec<String> {
        self.installations
            .iter()
            .flat_map(|i| [resolve(i, index), i.last_version.clone()])
            .flatten()
            .collect()
    }
}

/// Brings a `launcher.json` of an older launcher up to date, before it is read.
///
/// Launchers up to 0.1 had an "Official server" track and an installation of it by default.
/// The launcher installs versions of the game, not servers: the default installation, never
/// changed, goes; one the player made or changed becomes a Stable one, keeping its folder.
/// `selected` then falls back to the first installation.
fn migrate(config: &mut serde_json::Value) {
    const DEFAULT_NAMES: [&str; 2] = ["Serveur officiel", "Official server"];
    let Some(installations) = config
        .get_mut("installations")
        .and_then(|i| i.as_array_mut())
    else {
        return;
    };
    installations.retain_mut(|installation| {
        if installation.get("track").and_then(|t| t.as_str()) != Some("official") {
            return true;
        }
        let field = |key: &str| installation.get(key).cloned().unwrap_or_default();
        let untouched = field("id") == "official"
            && field("name")
                .as_str()
                .is_some_and(|n| DEFAULT_NAMES.contains(&n))
            && field("args").as_str().unwrap_or_default().trim().is_empty()
            && field("last_played").is_null();
        if !untouched {
            installation["track"] = "stable".into();
        }
        !untouched
    });
    let ids: Vec<String> = installations
        .iter()
        .filter_map(|i| i.get("id")?.as_str().map(String::from))
        .collect();
    let selected = config.get("selected").and_then(|s| s.as_str());
    if selected.is_some_and(|s| !ids.iter().any(|id| id == s)) {
        config["selected"] = ids.first().cloned().into();
    }
}

/// How long a nightly's installation may go unplayed before the launcher offers to remove it:
/// two weeks.
pub const STALE_NIGHTLY: u64 = 14 * 86_400;

fn shortcut_track(channel: Channel) -> Track {
    match channel {
        Channel::Stable | Channel::Older => Track::Stable,
        Channel::Nightly => Track::Nightly,
    }
}

/// The id of the shortcut of `channel` in a new configuration.
fn shortcut_id(channel: Channel) -> &'static str {
    match channel {
        Channel::Stable | Channel::Older => "stable",
        Channel::Nightly => "nightly",
    }
}

/// The name of the shortcut of `channel`, the same in every language. A shortcut cannot be
/// renamed: each load gives it this name.
fn shortcut_name(channel: Channel) -> &'static str {
    match channel {
        Channel::Stable | Channel::Older => "Latest stable",
        Channel::Nightly => "Latest nightly",
    }
}

/// Whether `name` is one the launcher gave the shortcut of `channel`: today's, or the channel's
/// alone, as launchers up to 0.17 named it. Not a name the player chose.
fn is_shortcut_name(channel: Channel, name: &str) -> bool {
    let old = match channel {
        Channel::Stable | Channel::Older => "Stable",
        Channel::Nightly => "Nightly",
    };
    name == shortcut_name(channel) || name == old
}

/// The worlds of an installation made by playing `shortcut`: its folder, shared.
fn worlds_of_shortcut(shortcut: &Installation) -> Worlds {
    match &shortcut.worlds {
        Worlds::Own => Worlds::SharedWith(shortcut.id.clone()),
        other => other.clone(),
    }
}

/// The name of an installation fixed on `version` by a shortcut: `v0.28` for a release,
/// `nightly 13/12` (its day and month) for a nightly.
pub fn pinned_name(version: &str) -> String {
    let stamp = version
        .split_once("nightly")
        .and_then(|(_, rest)| rest.rsplit('.').next())
        .filter(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()));
    match stamp {
        Some(stamp) => format!("nightly {}/{}", &stamp[6..8], &stamp[4..6]),
        None => crate::index::version_label(version),
    }
}

/// The version that speaks the protocol of `server`, whose hash is `hash`: what a friend's
/// "Join" runs. A hub that does not say its version: the newest build of the server's channel.
pub fn official_version(
    index: &Index,
    server: crate::official::Server,
    hash: Option<u64>,
) -> Option<String> {
    match hash {
        Some(hash) => index.speaking(hash),
        None => index.latest(match server {
            crate::official::Server::Official => Channel::Stable,
            crate::official::Server::Test => Channel::Nightly,
        }),
    }
    .map(|b| b.version.clone())
}

/// The version `installation` runs with `index`: the newest of its channel or its fixed one.
/// Without an index, the version it ran last.
pub fn resolve(installation: &Installation, index: Option<&Index>) -> Option<String> {
    let from_index = index.and_then(|index| match &installation.track {
        Track::Stable => index.latest(Channel::Stable).map(|b| b.version.clone()),
        Track::Nightly => index.latest(Channel::Nightly).map(|b| b.version.clone()),
        Track::Fixed(version) => Some(version.clone()),
    });
    match &installation.track {
        Track::Fixed(version) => Some(version.clone()),
        _ => from_index.or_else(|| installation.last_version.clone()),
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::tests::sample;

    #[test]
    fn locales_and_explicit_preferences_select_brazilian_portuguese() {
        for locale in ["pt", "pt-BR", "pt_BR.UTF-8", "pt-PT"] {
            assert_eq!(Language::of_locale(locale), Language::Portuguese);
        }
        assert_eq!(Language::of_locale("fr_CA.UTF-8"), Language::French);
        assert_eq!(Language::of_locale("en-US"), Language::English);
        // a language the launcher has no file for
        assert_eq!(Language::of_locale("xx-YY"), Language::English);
        assert_eq!(
            Language::resolve(Some(Language::Portuguese)),
            Language::Portuguese
        );
    }

    #[test]
    fn chinese_locales_select_the_script_of_their_region() {
        for locale in ["zh", "zh-CN", "zh_SG.UTF-8", "zh-Hans", "zh-Hans-CN"] {
            assert_eq!(
                Language::of_locale(locale),
                Language::ChineseSimplified,
                "{locale}"
            );
        }
        for locale in ["zh-TW", "zh_HK.UTF-8", "zh-MO", "zh-Hant", "zh-Hant-TW"] {
            assert_eq!(
                Language::of_locale(locale),
                Language::ChineseTraditional,
                "{locale}"
            );
        }
    }

    #[test]
    fn every_language_is_found_by_its_own_code() {
        for language in Language::ALL {
            assert_eq!(Language::of_locale(language.code()), language);
        }
    }

    #[test]
    fn a_language_saved_by_an_older_launcher_reads_back() {
        // the first three were saved by their English name
        for (saved, language) in [
            ("\"english\"", Language::English),
            ("\"french\"", Language::French),
            ("\"portuguese\"", Language::Portuguese),
        ] {
            assert_eq!(serde_json::from_str::<Language>(saved).unwrap(), language);
        }
        for language in Language::ALL {
            let saved = serde_json::to_string(&language).unwrap();
            assert_eq!(serde_json::from_str::<Language>(&saved).unwrap(), language);
        }
    }

    #[test]
    fn the_configuration_survives_a_save_and_a_load() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        let mut config = Config::default();
        let id = config.new_id("My modded 0.26!");
        config.installations.push(Installation {
            id: id.clone(),
            name: "My modded 0.26!".into(),
            icon: Some(BlockIcon::Sand),
            track: Track::Fixed("0.26.0".into()),
            worlds: Worlds::SharedWith("nightly".into()),
            last_played: Some(5),
            last_version: None,
            args: "--touch".into(),
            world_policy: WorldPolicy::Backup,
        });
        config.settings.reduced_motion = true;
        config.settings.language = Some(Language::Portuguese);
        config.save(&layout).unwrap();
        let loaded = Config::load(&layout);
        assert!(loaded.settings.reduced_motion);
        assert_eq!(loaded.settings.language, Some(Language::Portuguese));
        let installation = loaded.get(&id).unwrap();
        assert_eq!(installation.track, Track::Fixed("0.26.0".into()));
        assert_eq!(installation.worlds, Worlds::SharedWith("nightly".into()));
        assert_eq!(loaded.new_id("Stable"), "stable-2");
    }

    #[test]
    fn a_file_of_the_previous_launcher_keeps_its_installations_and_settings() {
        // Written before the icons: a picture per installation, and the evening veil
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        std::fs::write(
            layout.config(),
            r#"{"installations":[{"id":"mine","name":"Mine","image":"caves",
                "track":{"fixed":"0.26.0-nightly.20261201"},"worlds":"own"}],
               "selected":"mine",
               "settings":{"share_settings":false,"evening_veil":true,"after_launch":"close"}}"#,
        )
        .unwrap();
        let config = Config::load(&layout);
        let mine = config.get("mine").unwrap();
        assert_eq!(mine.icon, None);
        assert!(mine.is_nightly());
        assert!(!config.settings.share_settings);
        assert_eq!(config.settings.after_launch, AfterLaunch::Close);
        // A setting it did not know yet takes its default
        assert!(!config.settings.reduced_motion);
        assert_eq!(config.selected.as_deref(), Some("mine"));
    }

    #[test]
    fn the_official_server_installation_goes_or_is_kept_on_a_version() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        // A release on the disk: what the installations that never noted a version ran
        let release = "0.26.0";
        std::fs::create_dir_all(layout.version(release)).unwrap();
        std::fs::write(layout.version(release).join(".complete"), "").unwrap();
        let official = |id: &str, name: &str, played: &str| {
            format!(
                r#"{{"id":"{id}","name":"{name}","icon":null,"track":"official","worlds":"own",
                    "last_played":{played},"last_version":null,"args":"","world_policy":"ask"}}"#
            )
        };
        let file = format!(
            r#"{{"installations":[{},{},{},
                {{"id":"stable","name":"Stable","track":"stable","worlds":"default"}}],
               "selected":"official"}}"#,
            official("official", "Serveur officiel", "null"),
            official("mine", "My server build", "null"),
            official("official-2", "Serveur officiel", "1797097709"),
        );
        std::fs::write(layout.config(), file).unwrap();
        let config = Config::load(&layout);
        assert!(config.get("official").is_none());
        for kept in ["mine", "official-2"] {
            let installation = config.get(kept).unwrap();
            assert_eq!(installation.track, Track::Fixed(release.into()), "{kept}");
            assert_eq!(installation.worlds, Worlds::Own, "{kept}");
        }
        assert_eq!(config.get("stable").unwrap().worlds, Worlds::Default);
        assert_eq!(
            config.selected.as_deref(),
            Some(config.installations[0].id.as_str())
        );
    }

    /// The shortcuts of `config`, by channel.
    fn shortcuts(config: &Config) -> Vec<&Installation> {
        config
            .installations
            .iter()
            .filter(|i| i.is_shortcut())
            .collect()
    }

    #[test]
    fn playing_a_shortcut_twice_makes_one_installation_on_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        let index = Index::parse(&sample("http://x")).unwrap();
        let mut config = Config::default();
        for channel in [Channel::Stable, Channel::Nightly] {
            let shortcut = config.shortcut(channel).unwrap().clone();
            let version = resolve(&shortcut, Some(&index)).unwrap();
            let first = config.pin(&shortcut.id, &version).unwrap();
            let again = config.pin(&shortcut.id, &version).unwrap();
            assert_eq!(first, again);
            let pinned: Vec<&Installation> = config
                .installations
                .iter()
                .filter(|i| i.track == Track::Fixed(version.clone()))
                .collect();
            assert_eq!(pinned.len(), 1, "{channel:?}");
            let pinned = pinned[0];
            assert!(!pinned.is_shortcut());
            assert_eq!(pinned.is_nightly(), channel == Channel::Nightly);
            assert_eq!(pinned.name, pinned_name(&version));
            // Its worlds are the shortcut's: none is lost from one version to the next
            assert_eq!(
                config.game_folder(&layout, pinned),
                config.game_folder(&layout, &shortcut)
            );
        }
        // The shortcuts stay, one per channel
        assert_eq!(shortcuts(&config).len(), 2);
    }

    #[test]
    fn a_new_release_moves_the_shortcut_and_leaves_the_installation_of_the_old_one() {
        let index = Index::parse(&sample("http://x")).unwrap();
        let mut config = Config::default();
        let stable = config.shortcut(Channel::Stable).unwrap().clone();
        let old = resolve(&stable, Some(&index)).unwrap();
        let pinned = config.pin(&stable.id, &old).unwrap();
        config.get_mut(&pinned).unwrap().last_played = Some(5);
        let before = serde_json::to_string(config.get(&pinned).unwrap()).unwrap();

        // A newer release comes in the index
        let mut newer = index.clone();
        let mut release = index.latest(Channel::Stable).unwrap().clone();
        release.version = "99.0.0".into();
        newer.versions.insert(0, release);
        let now = resolve(&stable, Some(&newer)).unwrap();
        assert_ne!(now, old);
        assert_eq!(now, newer.latest(Channel::Stable).unwrap().version);
        let kept = config.get(&pinned).unwrap();
        assert_eq!(resolve(kept, Some(&newer)).unwrap(), old);
        assert_eq!(serde_json::to_string(kept).unwrap(), before);
        // Playing the shortcut now makes the new version's installation beside it
        let next = config.pin(&stable.id, &now).unwrap();
        assert_ne!(next, pinned);
        assert!(config.get(&pinned).is_some());
    }

    #[test]
    fn a_pinned_installation_is_named_after_its_version() {
        assert_eq!(pinned_name("0.28.0"), crate::index::version_label("0.28.0"));
        assert!(!pinned_name("0.28.0").contains("0.28.0"));
        let nightly = pinned_name("0.29.0-nightly.20261213");
        assert!(
            nightly.contains("nightly") && nightly.contains("13/12"),
            "{nightly}"
        );
    }

    #[test]
    fn stable_and_nightly_of_an_older_launcher_become_shortcuts_and_lose_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        let nightly_version = "0.27.0-nightly.20261211";
        std::fs::write(
            layout.config(),
            format!(
                r#"{{"installations":[
                {{"id":"stable","name":"My game","track":"stable","worlds":"default",
                  "last_played":100,"last_version":"0.26.0","args":"--touch"}},
                {{"id":"nightly","name":"Nightly","track":"nightly","worlds":"own",
                  "last_played":200,"last_version":"{nightly_version}"}},
                {{"id":"second","name":"Second nightly","track":"nightly","worlds":"own",
                  "last_played":50,"last_version":"0.27.0-nightly.20261201"}},
                {{"id":"empty","name":"Never ran","track":"stable","worlds":"own"}},
                {{"id":"pinned","name":"Pinned","track":{{"fixed":"0.25.0"}},"worlds":"own"}}],
               "selected":"nightly"}}"#
            ),
        )
        .unwrap();
        let config = Config::load(&layout);

        // One shortcut per channel, never played: what was played moved to installations
        let found = shortcuts(&config);
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|s| s.last_played.is_none()));
        assert_eq!(config.shortcut(Channel::Stable).unwrap().id, "stable");
        assert_eq!(config.shortcut(Channel::Nightly).unwrap().id, "nightly");

        let fixed_on = |version: &str| {
            let all: Vec<&Installation> = config
                .installations
                .iter()
                .filter(|i| i.track == Track::Fixed(version.into()))
                .collect();
            assert_eq!(all.len(), 1, "{version}");
            all[0].clone()
        };
        // Stable's game: the name the player gave, its arguments, the game's own folder
        let stable = fixed_on("0.26.0");
        assert_eq!(stable.name, "My game");
        assert_eq!(stable.args, "--touch");
        assert_eq!(stable.worlds, Worlds::Default);
        assert_eq!(stable.last_played, Some(100));
        // Nightly's game: on the nightly's folder, and still the one selected
        let nightly = fixed_on(nightly_version);
        assert_eq!(nightly.name, pinned_name(nightly_version));
        assert_eq!(
            config.game_folder(&layout, &nightly),
            layout.profile("nightly")
        );
        assert_eq!(config.selected.as_deref(), Some(nightly.id.as_str()));
        // Another nightly installation keeps its id and folder, fixed on what it ran
        let second = config.get("second").unwrap();
        assert!(!second.is_shortcut());
        assert_eq!(second.worlds, Worlds::Own);
        assert_eq!(fixed_on("0.27.0-nightly.20261201").id, "second");
        // One with nothing to run goes; a fixed one is left as it was
        assert!(config.get("empty").is_none());
        assert_eq!(fixed_on("0.25.0").id, "pinned");

        // Saved at once, and not made again at the next start
        let again = Config::load(&layout);
        assert!(again.shortcuts);
        assert_eq!(again.installations.len(), config.installations.len());
    }

    #[test]
    fn a_removed_shortcut_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        let mut config = Config::default();
        config.installations.retain(|i| i.track != Track::Nightly);
        config.save(&layout).unwrap();
        let loaded = Config::load(&layout);
        assert!(loaded.shortcut(Channel::Nightly).is_some());
        assert_eq!(shortcuts(&loaded).len(), 2);
    }

    #[test]
    fn a_shortcut_saved_under_an_older_name_loads_under_today_s() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        let mut config = Config::default();
        for shortcut in config.installations.iter_mut().filter(|i| i.is_shortcut()) {
            shortcut.name = "Named by an older launcher".into();
        }
        config.save(&layout).unwrap();
        let loaded = Config::load(&layout);
        for channel in [Channel::Stable, Channel::Nightly] {
            let shortcut = loaded.shortcut(channel).unwrap();
            assert_eq!(shortcut.name, shortcut_name(channel));
        }
    }

    #[test]
    fn nightlies_unplayed_for_two_weeks_are_offered_for_removal_and_nothing_else() {
        let now = 1_800_000_000;
        let old = now - STALE_NIGHTLY - 1;
        let recent = now - STALE_NIGHTLY / 2;
        let mut config = Config::default();
        let base = config.installations[0].clone();
        let add = |config: &mut Config, id: &str, version: &str, played: Option<u64>| {
            config.installations.push(Installation {
                id: id.into(),
                track: Track::Fixed(version.into()),
                worlds: Worlds::SharedWith("nightly".into()),
                last_played: played,
                ..base.clone()
            });
        };
        add(&mut config, "old", "0.27.0-nightly.20261101", Some(old));
        add(
            &mut config,
            "recent",
            "0.27.0-nightly.20261201",
            Some(recent),
        );
        add(&mut config, "never", "0.27.0-nightly.20261102", None);
        add(&mut config, "old-release", "0.26.0", Some(old));
        // An old nightly whose own folder another plays in: removing it is refused
        add(&mut config, "host", "0.27.0-nightly.20261103", Some(old));
        config.get_mut("host").unwrap().worlds = Worlds::Own;
        add(&mut config, "guest", "0.26.0", Some(recent));
        config.get_mut("guest").unwrap().worlds = Worlds::SharedWith("host".into());
        config.get_mut("nightly").unwrap().last_played = Some(old);

        let stale = config.stale_nightlies(now);
        assert_eq!(stale, ["old"]);
        // Two weeks later, the recent one is offered too
        let later = config.stale_nightlies(now + STALE_NIGHTLY);
        assert!(later.iter().any(|i: &String| i == "recent"));
        assert!(!later
            .iter()
            .any(|id| ["never", "old-release", "host", "nightly"].contains(&id.as_str())));
    }

    #[test]
    fn the_window_comes_back_where_it_was_and_never_too_small() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        let mut config = Config::default();
        let window = Window {
            width: Window::MIN[0] + 300.0,
            height: Window::MIN[1] + 200.0,
            x: Some(40.0),
            y: Some(80.0),
            maximized: false,
        };
        config.window = Some(window);
        config.save(&layout).unwrap();
        let loaded = Config::load(&layout).window.unwrap();
        assert_eq!(loaded, window);
        assert_eq!(loaded.size(), [window.width, window.height]);
        assert_eq!(loaded.position(), Some([40.0, 80.0]));
        // A window saved smaller than the pages allow, or broken, opens at a size that works
        let tiny = Window {
            width: 10.0,
            height: f32::NAN,
            x: Some(f32::INFINITY),
            y: Some(0.0),
            maximized: false,
        };
        let [w, h] = tiny.size();
        assert!(w >= Window::MIN[0] && h >= Window::MIN[1]);
        assert_eq!(tiny.position(), None);
    }

    #[test]
    fn a_broken_file_gives_the_default_installations() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        std::fs::write(layout.config(), "{ not json").unwrap();
        let config = Config::load(&layout);
        assert!(config
            .installations
            .iter()
            .any(|i| i.track == Track::Stable && i.worlds == Worlds::Default));
    }

    #[test]
    fn shared_worlds_follow_the_chain_and_survive_a_loop() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
        let mut config = Config::default();
        let id = config.new_id("third");
        let mut third = config.get("nightly").unwrap().clone();
        third.id = id.clone();
        third.worlds = Worlds::SharedWith("nightly".into());
        config.installations.push(third);
        let third = config.get(&id).unwrap().clone();
        assert_eq!(
            config.game_folder(&layout, &third),
            layout.profile("nightly")
        );

        config.get_mut("nightly").unwrap().worlds = Worlds::SharedWith(id.clone());
        let third = config.get(&id).unwrap().clone();
        assert_eq!(config.game_folder(&layout, &third), layout.profile(&id));
    }

    #[test]
    fn each_track_resolves_to_its_build_and_falls_back_offline() {
        let index = Index::parse(&sample("http://x")).unwrap();
        let config = Config::default();
        let nightly = config.get("nightly").unwrap();
        assert_eq!(
            resolve(nightly, Some(&index)).unwrap(),
            "0.27.0-nightly.20261211"
        );
        assert_eq!(
            official_version(&index, crate::official::Server::Test, Some(0xaa)).unwrap(),
            "0.27.0-nightly.20261210"
        );
        assert_eq!(
            official_version(&index, crate::official::Server::Official, Some(0xdead)),
            None
        );
        assert_eq!(
            official_version(&index, crate::official::Server::Test, None).unwrap(),
            "0.27.0-nightly.20261211"
        );

        let mut offline = nightly.clone();
        offline.last_version = Some("0.27.0-nightly.20261201".into());
        assert_eq!(resolve(&offline, None).unwrap(), "0.27.0-nightly.20261201");
    }

    #[test]
    fn an_older_version_gets_one_installation_of_its_own_folder() {
        let mut config = Config::default();
        let id = config.older_installation("0.7.0");
        let installation = config.get(&id).unwrap().clone();
        assert_eq!(installation.worlds, Worlds::Own);
        assert_eq!(installation.track, Track::Fixed("0.7.0".into()));
        assert!(!installation.is_shortcut());
        // Asked again, the same one; another version, another one
        assert_eq!(config.older_installation("0.7.0"), id);
        let other = config.older_installation("0.8.0");
        assert_ne!(other, id);
        let layout = crate::paths::Layout::new(std::path::Path::new("/l"));
        assert_ne!(
            config.game_folder(&layout, config.get(&other).unwrap()),
            config.game_folder(&layout, &installation)
        );
        assert_ne!(
            config.game_folder(&layout, &installation),
            config.game_folder(&layout, config.get("stable").unwrap())
        );
    }
}
