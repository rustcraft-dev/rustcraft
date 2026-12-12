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
    /// The newest stable release.
    Stable,
    /// The newest nightly.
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

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    English,
    French,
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
    /// Stable on the game's own folder, so that nothing changes for a player who had the game;
    /// Nightly beside it.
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
                    "Stable",
                    BlockIcon::Grass,
                    Track::Stable,
                    Worlds::Default,
                ),
                installation(
                    "nightly",
                    "Nightly",
                    BlockIcon::Ember,
                    Track::Nightly,
                    Worlds::Own,
                ),
            ],
            selected: Some("stable".into()),
            sort: Sort::default(),
            settings: Settings::default(),
            window: None,
        }
    }
}

impl Config {
    /// The saved configuration, or the default one when there is none or it does not read.
    pub fn load(layout: &Layout) -> Self {
        std::fs::read_to_string(layout.config())
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|mut value| {
                migrate(&mut value);
                serde_json::from_value(value).ok()
            })
            .unwrap_or_default()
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

    /// The versions some installation may run: what pruning must keep.
    pub fn versions_in_use(&self, index: Option<&Index>) -> Vec<String> {
        self.installations
            .iter()
            .flat_map(|i| [resolve(i, index), i.last_version.clone()])
            .flatten()
            .collect()
    }
}

/// The installed versions nothing needs: no installation runs them or ran them last, no game
/// plays them (`running`) and none is downloading (`downloading`). Only these may be removed:
/// their folders hold the game, never the worlds, which live in the game folders.
pub fn unused_versions(
    config: &Config,
    index: Option<&Index>,
    installed: &[String],
    running: &[String],
    downloading: &[String],
) -> Vec<String> {
    let mut keep = config.versions_in_use(index);
    keep.extend(running.iter().cloned());
    keep.extend(downloading.iter().cloned());
    installed
        .iter()
        .filter(|v| !keep.contains(v))
        .cloned()
        .collect()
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

/// The version that speaks the protocol of the official server, whose hash is `official`: what
/// a friend's "Join" runs. A hub that does not say its version runs main: the nightly is the
/// nearest build.
pub fn official_version(index: &Index, official: Option<u64>) -> Option<String> {
    match official {
        Some(hash) => index.speaking(hash),
        None => index.latest(Channel::Nightly),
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
        config.save(&layout).unwrap();
        let loaded = Config::load(&layout);
        assert!(loaded.settings.reduced_motion);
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
    fn the_official_server_installation_goes_or_becomes_stable() {
        let dir = tempfile::tempdir().unwrap();
        let layout = Layout::new(dir.path());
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
            assert_eq!(installation.track, Track::Stable, "{kept}");
            assert_eq!(installation.worlds, Worlds::Own, "{kept}");
        }
        assert_eq!(config.get("stable").unwrap().worlds, Worlds::Default);
        assert_eq!(
            config.selected.as_deref(),
            Some(config.installations[0].id.as_str())
        );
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
    fn removing_unused_versions_spares_every_version_in_use() {
        let index = Index::parse(&sample("http://x")).unwrap();
        let mut config = Config::default();
        // Stable and Nightly run the newest of their channel; one installation is pinned
        let mut pinned = config.get("nightly").unwrap().clone();
        pinned.id = "pinned".into();
        pinned.track = Track::Fixed("0.25.0".into());
        config.installations.push(pinned);
        config.get_mut("stable").unwrap().last_version = Some("0.24.0".into());
        let in_use: Vec<String> = config.versions_in_use(Some(&index));
        let installed: Vec<String> = [
            "0.27.0-nightly.20261211",
            "0.27.0-nightly.20261210",
            "0.26.0",
            "0.25.0",
            "0.24.0",
            "0.23.0",
            "0.22.0",
        ]
        .map(String::from)
        .to_vec();
        let running = vec!["0.23.0".to_string()];
        let unused = unused_versions(&config, Some(&index), &installed, &running, &[]);
        for version in &unused {
            assert!(installed.contains(version));
            assert!(!in_use.contains(version), "{version} is in use");
            assert!(!running.contains(version), "{version} is running");
        }
        // What nothing needs goes
        assert!(unused.contains(&"0.22.0".to_string()));
        assert!(unused.contains(&"0.27.0-nightly.20261210".to_string()));
        // Offline, an installation keeps what it ran last
        let offline = unused_versions(&config, None, &installed, &[], &installed[..1]);
        assert!(!offline.contains(&"0.24.0".to_string()));
        assert!(!offline.contains(&installed[0]));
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
            official_version(&index, Some(0xaa)).unwrap(),
            "0.27.0-nightly.20261210"
        );
        assert_eq!(official_version(&index, Some(0xdead)), None);
        assert_eq!(
            official_version(&index, None).unwrap(),
            "0.27.0-nightly.20261211"
        );

        let mut offline = nightly.clone();
        offline.last_version = Some("0.27.0-nightly.20261201".into());
        assert_eq!(resolve(&offline, None).unwrap(), "0.27.0-nightly.20261201");
    }
}
