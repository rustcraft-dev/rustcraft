//! The index of the builds the CI published: the channels of the Forge (`forge.rs`), else the copy
//! of them kept in the cache. GitHub's releases are an archive, read no more
//! (`docs/reference/forge.md`).

use std::{cmp::Ordering, collections::BTreeMap, path::Path};

use serde::{Deserialize, Serialize};

use crate::net;

/// Reads an index in the format of `index.json` from this address or file instead of the Forge: a
/// mirror, or a test.
pub const INDEX_VARIABLE: &str = "RUSTCRAFT_LAUNCHER_INDEX";

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Index {
    #[serde(default)]
    pub schema: u32,
    #[serde(default)]
    pub generated_at: String,
    #[serde(default)]
    pub repository: String,
    #[serde(default)]
    pub launcher: Option<LauncherEntry>,
    #[serde(default)]
    pub versions: Vec<Build>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct File {
    pub url: String,
    pub size: u64,
    pub sha256: String,
    /// The ed25519 signature of a launcher's binary, in hex (`selfupdate::signed_message`); the
    /// archives of the game have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// How the file is stored where `url` points: compressed on the Forge, as it is on GitHub.
    /// `size` and `sha256` are those of the content, once decoded.
    #[serde(default, skip_serializing_if = "is_identity")]
    pub encoding: crate::forge::Encoding,
    /// The size of what is downloaded, when it differs from `size`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stored_size: Option<u64>,
}

fn is_identity(encoding: &crate::forge::Encoding) -> bool {
    *encoding == crate::forge::Encoding::Identity
}

impl File {
    /// What downloading it takes.
    pub fn download_size(&self) -> u64 {
        self.stored_size.unwrap_or(self.size)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct LauncherEntry {
    pub version: String,
    #[serde(default)]
    pub files: BTreeMap<String, File>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    Stable,
    Nightly,
    /// The older versions of the game (`v1/channels/older.json`): played alone, each in its own
    /// folder.
    Older,
}

/// How an older version starts, from the `launch` block of its release manifest
/// (`docs/reference/forge.md`): its binary, how it is told its folders, and whether it runs.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Launch {
    /// The binary, relative to the version's folder, without `.exe`: `bin/minecraft-rust`.
    pub binary: String,
    /// `cwd`: the game runs in its game folder and takes no flag; else the flag that names the
    /// game folder (`--game-folder-path`).
    #[serde(default = "Launch::cwd")]
    pub game_folder: String,
    /// The flag that names the data folder, when the version takes one.
    #[serde(default)]
    pub assets_folder: Option<String>,
    #[serde(default = "Launch::yes")]
    pub solo_only: bool,
    #[serde(default)]
    pub state: LaunchState,
    /// Why it does not run, in English, when it does not.
    #[serde(default)]
    pub reason: Option<String>,
    /// The patches it was built with, to make it build or start again.
    #[serde(default)]
    pub patches: Vec<String>,
}

impl Launch {
    fn cwd() -> String {
        "cwd".into()
    }
    fn yes() -> bool {
        true
    }
    /// Whether the game folder is the directory it runs in rather than a flag.
    pub fn in_cwd(&self) -> bool {
        !self.game_folder.starts_with("--")
    }
    /// The binary in `install`, `None` when its path leaves the folder.
    pub fn binary_in(&self, install: &Path) -> Option<std::path::PathBuf> {
        let mut relative = std::path::PathBuf::new();
        for part in self.binary.split(['/', '\\']) {
            match part {
                "" | "." => {}
                ".." => return None,
                part if part.contains(':') => return None,
                part => relative.push(part),
            }
        }
        if relative.as_os_str().is_empty() {
            return None;
        }
        if cfg!(windows) && relative.extension().is_none_or(|e| e != "exe") {
            relative.set_extension("exe");
        }
        Some(install.join(relative))
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LaunchState {
    #[default]
    Ok,
    Unavailable,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Protocol {
    pub id: u64,
    /// `0x` and 16 hexadecimal digits, as `cargo xtask protocol --print` writes it.
    pub hash: String,
}

impl Protocol {
    pub fn hash_value(&self) -> Option<u64> {
        u64::from_str_radix(self.hash.trim_start_matches("0x"), 16).ok()
    }
}

/// One version of the game the CI built.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Build {
    pub version: String,
    pub channel: Channel,
    #[serde(default)]
    pub commit: String,
    #[serde(default)]
    pub built_at: String,
    #[serde(default)]
    pub protocol: Option<Protocol>,
    #[serde(default)]
    pub world_format: Option<u32>,
    #[serde(default)]
    pub notes_url: Option<String>,
    #[serde(default)]
    pub page_url: Option<String>,
    #[serde(default)]
    pub files: BTreeMap<String, File>,
    /// The address of the Forge that lists it, which installs it file by file; none for a
    /// build of GitHub's index, installed from its archive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forge: Option<String>,
    /// How an older version starts; none for a build that starts as today's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch: Option<Launch>,
}

impl Build {
    pub fn file(&self) -> Option<&File> {
        self.files.get(crate::paths::platform_key())
    }
    /// `20261211` of `0.27.0-nightly.20261211`, as `2026-12-11`; else the day it was built.
    pub fn day(&self) -> String {
        if let Some(stamp) = self.version.rsplit('.').next().filter(|s| s.len() == 8) {
            if stamp.bytes().all(|b| b.is_ascii_digit()) {
                return format!("{}-{}-{}", &stamp[..4], &stamp[4..6], &stamp[6..]);
            }
        }
        self.built_at.chars().take(10).collect()
    }
    /// When it was built, in seconds since 1970: its `built_at`, else the day of its version.
    pub fn time(&self) -> Option<u64> {
        crate::i18n::parse_time(&self.built_at).or_else(|| crate::i18n::parse_time(&self.day()))
    }
    /// Whether it is played on a folder of its own only: an older version, whose worlds and
    /// settings had other formats.
    pub fn keeps_apart(&self) -> bool {
        self.channel == Channel::Older || self.launch.is_some()
    }
}

impl Index {
    pub fn parse(text: &str) -> Result<Self, serde_json::Error> {
        let mut index: Index = serde_json::from_str(text)?;
        index.sort();
        Ok(index)
    }

    /// Newest version first.
    pub fn sort(&mut self) {
        self.versions
            .sort_by(|a, b| compare_versions(&b.version, &a.version));
    }

    /// The newest build of `channel` this platform can run.
    pub fn latest(&self, channel: Channel) -> Option<&Build> {
        self.versions
            .iter()
            .find(|b| b.channel == channel && b.file().is_some())
    }

    pub fn find(&self, version: &str) -> Option<&Build> {
        self.versions.iter().find(|b| b.version == version)
    }

    /// The newest build whose protocol hash is `hash`: the one that can join a server of it.
    /// Never an older version: they play alone.
    pub fn speaking(&self, hash: u64) -> Option<&Build> {
        self.versions.iter().find(|b| {
            b.file().is_some()
                && !self.is_older(b)
                && b.protocol.as_ref().and_then(Protocol::hash_value) == Some(hash)
        })
    }

    /// Whether `build` is an older version of the game: one of the older channel, or a stable
    /// before the newest one.
    pub fn is_older(&self, build: &Build) -> bool {
        match build.channel {
            Channel::Older => true,
            Channel::Nightly => false,
            Channel::Stable => self
                .versions
                .iter()
                .find(|b| b.channel == Channel::Stable)
                .is_some_and(|newest| newest.version != build.version),
        }
    }

    /// The older versions, newest first: the stables before the newest one, then the older
    /// channel, each version once.
    pub fn older(&self) -> Vec<&Build> {
        let mut seen = std::collections::HashSet::new();
        self.versions
            .iter()
            .filter(|b| self.is_older(b))
            .filter(|b| seen.insert(version_label(&b.version)))
            .collect()
    }
}

/// Fetches the index, and keeps a copy in `cache` to start without the network. Without it, the
/// copy is returned with `offline` set. The Forge, then the copy of its channels; INDEX_VARIABLE
/// alone reads that index only (a mirror, a test).
pub fn fetch(cache: &Path) -> Result<(Index, bool), net::Error> {
    if let Ok(url) = std::env::var(INDEX_VARIABLE) {
        if std::env::var(crate::forge::FORGE_VARIABLE).is_err() {
            return fetch_from(&url, cache);
        }
    }
    fetch_through(&crate::forge::Forge::official(cache))
}

/// The index of `forge`, else the copy of its channels it kept; whether it is a copy.
fn fetch_through(forge: &crate::forge::Forge) -> Result<(Index, bool), net::Error> {
    match forge.index(true) {
        Ok(index) => Ok((index, false)),
        Err(error) => {
            eprintln!("the Forge: {error}; the copy of its channels instead");
            forge
                .index(false)
                .map(|index| (index, true))
                .map_err(|_| error)
        }
    }
}

fn fetch_from(url: &str, cache: &Path) -> Result<(Index, bool), net::Error> {
    let copy = cache.join("index.json");
    match net::get_text(url).and_then(|text| Ok((Index::parse(&text)?, text))) {
        Ok((index, text)) => {
            let _ = std::fs::create_dir_all(cache);
            let _ = std::fs::write(&copy, text);
            Ok((index, false))
        }
        Err(error) => match std::fs::read_to_string(&copy) {
            Ok(text) => Ok((Index::parse(&text)?, true)),
            Err(_) => Err(error),
        },
    }
}

/// A version as the interface shows it, as the game does: `v0.28` for `0.28.0`, the patch only
/// when there is one (`v0.27.1`), and a pre-release without the `.0` of its core
/// (`v0.29-nightly.20261212`). Only for the eyes: keys, folders and comparisons keep the version
/// of the index.
pub fn version_label(version: &str) -> String {
    let version = version.trim_start_matches('v');
    let (core, pre) = match version.find('-') {
        Some(at) => version.split_at(at),
        None => (version, ""),
    };
    let core = match core.strip_suffix(".0") {
        Some(short) if core.split('.').count() == 3 => short,
        _ => core,
    };
    format!("v{core}{pre}")
}

/// Orders versions as semantic versions: `0.27.0-nightly.20261211` comes before `0.27.0`,
/// after `0.26.0`, and nightlies order by their day. A leading `v` is ignored.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn split(version: &str) -> (Vec<u64>, Option<&str>) {
        let version = version.trim_start_matches('v');
        let (core, pre) = match version.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (version, None),
        };
        let mut numbers: Vec<u64> = core.split('.').map(|n| n.parse().unwrap_or(0)).collect();
        numbers.resize(3, 0);
        (numbers, pre)
    }
    fn compare_pre(a: &str, b: &str) -> Ordering {
        for (x, y) in a.split('.').zip(b.split('.')) {
            let order = match (x.parse::<u64>(), y.parse::<u64>()) {
                (Ok(x), Ok(y)) => x.cmp(&y),
                (Ok(_), Err(_)) => Ordering::Less,
                (Err(_), Ok(_)) => Ordering::Greater,
                (Err(_), Err(_)) => x.cmp(y),
            };
            if order != Ordering::Equal {
                return order;
            }
        }
        a.split('.').count().cmp(&b.split('.').count())
    }
    let (core_a, pre_a) = split(a);
    let (core_b, pre_b) = split(b);
    core_a.cmp(&core_b).then_with(|| match (pre_a, pre_b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => compare_pre(a, b),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An index with a stable and two nightlies, for this platform, at `base`.
    pub fn sample(base: &str) -> String {
        let key = crate::paths::platform_key();
        let file =
            |name: &str| format!(r#"{{"{key}":{{"url":"{base}/{name}","size":3,"sha256":"00"}}}}"#);
        format!(
            r#"{{"schema":1,"generated_at":"2026-12-11T18:00:00Z","repository":"rustcraft-dev/rustcraft",
            "launcher":{{"version":"0.2.0","files":{}}},
            "versions":[
              {{"version":"0.27.0-nightly.20261210","channel":"nightly","commit":"aaaaaaaaaa","built_at":"2026-12-10T03:40:00Z","protocol":{{"id":165,"hash":"0x00000000000000aa"}},"world_format":9,"files":{}}},
              {{"version":"0.26.0","channel":"stable","commit":"cccccccccc","built_at":"2026-11-01T10:00:00Z","protocol":{{"id":120,"hash":"0x00000000000000cc"}},"world_format":8,"files":{}}},
              {{"version":"0.27.0-nightly.20261211","channel":"nightly","commit":"bbbbbbbbbb","built_at":"2026-12-11T17:56:00Z","protocol":{{"id":166,"hash":"0x1b9bec6e9ab5d655"}},"world_format":9,"files":{},"future_field":true}}
            ]}}"#,
            file("launcher"),
            file("n10"),
            file("s26"),
            file("n11"),
        )
    }

    #[test]
    fn a_version_is_shown_without_a_zero_patch_like_the_game_does() {
        for (raw, shown) in [
            ("0.28.0", "v0.28"),
            ("0.27.1", "v0.27.1"),
            ("0.29.0-nightly.20261212", "v0.29-nightly.20261212"),
            ("0.28.0-rc1", "v0.28-rc1"),
            ("0.28.1-rc1", "v0.28.1-rc1"),
            ("0.10.0", "v0.10"),
            ("v0.28.0", "v0.28"),
            ("0.2", "v0.2"),
            ("0.2-dev", "v0.2-dev"),
        ] {
            assert_eq!(version_label(raw), shown, "{raw}");
        }
    }

    #[test]
    fn nightlies_come_before_their_release_and_after_the_last() {
        let mut versions = vec![
            "0.27.0",
            "0.27.0-nightly.20261211",
            "v0.26",
            "0.27.0-nightly.20261209",
        ];
        versions.sort_by(|a, b| compare_versions(a, b));
        assert_eq!(
            versions,
            [
                "v0.26",
                "0.27.0-nightly.20261209",
                "0.27.0-nightly.20261211",
                "0.27.0"
            ]
        );
    }

    #[test]
    fn the_index_gives_the_newest_of_each_channel_and_ignores_unknown_fields() {
        let index = Index::parse(&sample("http://x")).unwrap();
        assert_eq!(
            index.latest(Channel::Nightly).unwrap().version,
            "0.27.0-nightly.20261211"
        );
        assert_eq!(index.latest(Channel::Stable).unwrap().version, "0.26.0");
        assert_eq!(index.versions[0].day(), "2026-12-11");
    }

    #[test]
    fn a_server_is_matched_to_the_build_of_its_protocol() {
        let index = Index::parse(&sample("http://x")).unwrap();
        assert_eq!(
            index.speaking(0x1b9bec6e9ab5d655).unwrap().version,
            "0.27.0-nightly.20261211"
        );
        assert_eq!(index.speaking(0xcc).unwrap().channel, Channel::Stable);
        assert!(index.speaking(0xdead).is_none());
    }

    #[test]
    fn without_the_network_the_last_copy_is_used() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("index.json"), sample("http://x")).unwrap();
        let missing = dir.path().join("missing.json");
        let (index, offline) = fetch_from(missing.to_str().unwrap(), dir.path()).unwrap();
        assert!(offline);
        assert_eq!(index.versions.len(), 3);
    }

    #[test]
    fn a_forge_that_fails_its_signature_is_never_trusted_online() {
        let dir = tempfile::tempdir().unwrap();
        let test = crate::forge::tests::TestForge::new(&dir.path().join("forge"));
        test.release(
            "nightly",
            "0.29.0-nightly.20261214",
            &[("bin/rustcraft", b"game", false, true)],
        );
        let cache = dir.path().join("cache");
        let forge = test.forge(&cache);

        let (index, copy) = fetch_through(&forge).unwrap();
        assert!(!copy);
        assert!(index.versions.iter().all(|b| b.forge.is_some()));

        // a bad signature online: the copy checked before, never the bad channel
        let signature = test.root.join("v1/channels/nightly.json.sig");
        std::fs::write(&signature, format!("{}\n", "00".repeat(64))).unwrap();
        let (index, copy) = fetch_through(&forge).unwrap();
        assert!(copy);
        assert!(!index.versions.is_empty());
    }

    #[test]
    fn without_the_forge_nor_a_copy_the_fetch_fails() {
        let dir = tempfile::tempdir().unwrap();
        let test = crate::forge::tests::TestForge::new(&dir.path().join("forge"));
        let forge = test.forge(&dir.path().join("cache"));
        assert!(fetch_through(&forge).is_err());
    }
}
