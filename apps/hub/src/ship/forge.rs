//! The Forge as the web admin's Ship pages read it: its public manifests
//! (`docs/reference/forge.md`), read over HTTP and never written, their signatures checked with
//! the key every launcher embeds. A channel is read again at each look (it is the only file that
//! changes); a release never changes once published, so it is read once and kept.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    time::Duration,
};

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;

/// The Forge of the official network.
pub const DEFAULT_URL: &str = "https://dl.rustcraft.dev";
/// The key the manifests are signed with: `PUBLIC_KEY_HEX` of `apps/launcher/src/selfupdate.rs`
/// (a test checks they are the same).
pub const PUBLIC_KEY_HEX: &str = "a595cd80cfdd30d5a37dcc005fd80afafe7fe7bc4b219bb831ca3f98f383e6c4";
/// The channels, as the Forge names them.
pub const CHANNELS: [&str; 2] = ["stable", "nightly"];
/// How long a nightly stays in its channel after a newer day (`NIGHTLY_KEEP_DAYS` of
/// `tools/xtask/src/ship/manifest.rs`).
pub const NIGHTLY_KEEP_DAYS: u64 = 14;
/// A nightly this close to leaving its channel is `expiring`.
const EXPIRING_WITHIN: u64 = 3 * 86_400;
/// The most releases read: a channel keeps 15 nightlies, and the stables.
const MAX_RELEASES: usize = 60;
/// How long the Forge may take for one manifest.
const TIMEOUT: Duration = Duration::from_secs(10);
/// The largest manifest read: a release lists every file of every platform.
const MAX_MANIFEST: usize = 16 * 1024 * 1024;

/// A channel, as the Forge page shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChannelView {
    pub name: String,
    /// Its first release, the one a launcher installs; none in an empty channel.
    pub version: Option<String>,
    pub published_at: Option<u64>,
    /// Whether its signature holds.
    pub signed: bool,
    pub platforms: Vec<String>,
    /// `forever` (stable) or `14 days` (nightly).
    pub keeps: String,
    #[serde(skip)]
    pub releases: Vec<String>,
    #[serde(skip)]
    pub withdrawn: Vec<String>,
}

/// A release, as the Forge page lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ReleaseView {
    pub version: String,
    pub channel: String,
    pub sha: String,
    pub published_at: u64,
    /// What its blobs take, stored.
    pub bytes: u64,
    /// What its blobs take that the release before it in its channel did not cite; none for
    /// the oldest one read.
    pub new_bytes: Option<u64>,
    /// `current`, `kept`, `withdrawn` or `expiring`.
    pub state: String,
    pub expires_at: Option<u64>,
    pub platforms: Vec<String>,
    /// From its manifest: none when the build did not tell.
    pub protocol: Option<ProtocolView>,
    pub world_format: Option<u64>,
    /// The launcher built with it (`0.8`).
    pub launcher: Option<String>,
    /// Its notes, Markdown.
    pub notes: Option<String>,
    /// The archive of each platform.
    pub downloads: Vec<Download>,
}

/// The protocol of a build: `PROTOCOL_ID`, and `PROTOCOL_HASH` in hex when known.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolView {
    pub id: u64,
    #[serde(default)]
    pub hash: Option<String>,
}

impl ProtocolView {
    /// Whether two builds speak the same protocol: by their hash when both have one.
    pub fn same(&self, other: &ProtocolView) -> bool {
        match (&self.hash, &other.hash) {
            (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
            _ => self.id == other.id,
        }
    }
}

/// The archive of a platform, as a browser downloads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Download {
    /// The key of the platform: `linux-x86_64`.
    pub platform: String,
    pub name: String,
    /// `<forge>/v1/files/<sha256>/<name>`; none for a file the Forge keeps only compressed.
    pub url: Option<String>,
    pub size: u64,
}

/// What the Forge holds, as read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ForgeView {
    pub url: String,
    /// Whether a channel could be read at all.
    pub reachable: bool,
    pub channels: Vec<ChannelView>,
    /// Newest first.
    pub releases: Vec<ReleaseView>,
    /// What the releases of each channel take, their blobs counted once.
    #[serde(skip)]
    pub stable_bytes: u64,
    #[serde(skip)]
    pub nightly_bytes: u64,
}

impl ForgeView {
    /// The channel `name`, when the Forge has it.
    pub fn channel(&self, name: &str) -> Option<&ChannelView> {
        self.channels.iter().find(|channel| channel.name == name)
    }

    /// Whether `commit` (full or short) is the commit of a release still in a channel.
    pub fn has_commit(&self, commit: &str) -> bool {
        self.releases
            .iter()
            .any(|release| release.state != "withdrawn" && same_commit(&release.sha, commit))
    }

    /// Whether a nightly of `commit` was ever published (withdrawn included).
    pub fn has_nightly_of(&self, commit: &str) -> bool {
        self.releases
            .iter()
            .any(|release| release.channel == "nightly" && same_commit(&release.sha, commit))
    }
}

/// Whether two commits, one of them perhaps short, are the same.
pub fn same_commit(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    short.len() >= 7 && long.starts_with(short)
}

/// A release read once, with what the views need of it.
#[derive(Clone, Debug)]
struct Kept {
    commit: String,
    built_at: u64,
    platforms: Vec<String>,
    /// The blobs it cites and their stored size.
    blobs: BTreeMap<String, u64>,
    protocol: Option<ProtocolView>,
    world_format: Option<u64>,
    launcher: Option<String>,
    notes: Option<String>,
    /// `(platform, name, sha256, size, served whole)` of each archive.
    archives: Vec<(String, String, String, u64, bool)>,
    /// As `archives`, the launcher's files (`launcher-<key>`) and installers (`installer-<key>`).
    launcher_files: Vec<(String, String, String, u64, bool)>,
}

/// Reads the Forge.
pub struct Forge {
    /// Its address, without a trailing `/`; none and nothing is read (tests).
    url: Option<String>,
    client: reqwest::Client,
    key: VerifyingKey,
    releases: Mutex<HashMap<String, Kept>>,
}

/// The Forge did not answer.
#[derive(Debug)]
struct Silent;

impl Forge {
    pub fn new(url: Option<String>) -> Self {
        let key = hex::decode(PUBLIC_KEY_HEX)
            .ok()
            .and_then(|bytes| <[u8; 32]>::try_from(bytes).ok())
            .and_then(|bytes| VerifyingKey::from_bytes(&bytes).ok())
            .expect("the launcher's public key is a key");
        Self::with_key(url, key)
    }

    /// As [`Forge::new`], whose manifests are signed with `key`: a test's Forge.
    pub fn with_key(url: Option<String>, key: VerifyingKey) -> Self {
        let client = reqwest::Client::builder()
            .user_agent(concat!("rustcraft-hub/", env!("CARGO_PKG_VERSION")))
            .timeout(TIMEOUT)
            .build()
            .expect("a client of default TLS builds");
        Self {
            url: url.map(|url| url.trim_end_matches('/').to_owned()),
            client,
            key,
            releases: Mutex::new(HashMap::new()),
        }
    }

    pub fn url(&self) -> &str {
        self.url.as_deref().unwrap_or(DEFAULT_URL)
    }

    /// `path` under `v1/`: its bytes, and whether its `.sig` holds; none when the Forge does not
    /// hold it, and an error when it did not answer.
    async fn manifest(&self, path: &str) -> Result<Option<(Vec<u8>, bool)>, Silent> {
        let Some(base) = self.url.as_ref() else {
            return Err(Silent);
        };
        let url = format!("{base}/v1/{path}");
        let Some(bytes) = self.download(&url).await? else {
            return Ok(None);
        };
        let signed = match self.download(&format!("{url}.sig")).await {
            Ok(Some(signature)) => verify(&self.key, path, &bytes, &signature),
            _ => false,
        };
        Ok(Some((bytes, signed)))
    }

    /// The bytes at `url`; none when the Forge answered without them (a 404: an empty Forge
    /// answers so), an error when it did not answer at all.
    async fn download(&self, url: &str) -> Result<Option<Vec<u8>>, Silent> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .inspect_err(|error| tracing::debug!(%error, url, "the Forge did not answer"))
            .map_err(|_| Silent)?;
        if !response.status().is_success() {
            return Ok(None);
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_MANIFEST as u64)
        {
            return Ok(None);
        }
        let Ok(bytes) = response.bytes().await else {
            return Err(Silent);
        };
        Ok((bytes.len() <= MAX_MANIFEST).then(|| bytes.to_vec()))
    }

    /// The release `version`, read once and kept: a release never changes. One whose signature
    /// does not hold is not kept, and read again next time.
    async fn release(&self, version: &str) -> Option<Kept> {
        self.signed_release(version).await.map(|(kept, _)| kept)
    }

    /// As [`Forge::release`], with whether its signature holds.
    async fn signed_release(&self, version: &str) -> Option<(Kept, bool)> {
        if let Some(kept) = self.releases.lock().await.get(version) {
            return Some((kept.clone(), true));
        }
        let (bytes, signed) = self
            .manifest(&format!("releases/{version}.json"))
            .await
            .ok()
            .flatten()?;
        let release: ReleaseJson = serde_json::from_slice(&bytes).ok()?;
        let kept = release.kept()?;
        if signed {
            let mut releases = self.releases.lock().await;
            if releases.len() < 4 * MAX_RELEASES {
                releases.insert(version.to_owned(), kept.clone());
            }
        }
        Some((kept, signed))
    }

    /// The link of the file of `platform` in the release `version` (`docs/reference/forge.md`):
    /// the game's archive by the platform's key (`linux-x86_64`), a launcher's file by
    /// `launcher-<key>`, an installer by `installer-<key>`. None when the release does not have
    /// it, or not as a browser can take it, or when its signature does not hold.
    pub async fn link(&self, version: &str, platform: &str) -> Option<String> {
        if !valid_version(version) {
            return None;
        }
        let (kept, signed) = self.signed_release(version).await?;
        if !signed {
            return None;
        }
        downloads(self.url(), &kept.archives)
            .into_iter()
            .chain(downloads(self.url(), &kept.launcher_files))
            .find(|download| download.platform == platform)
            .and_then(|download| download.url)
    }

    /// What the Forge holds now, at `now` (Unix seconds).
    pub async fn look(&self, now: u64) -> ForgeView {
        let mut view = ForgeView {
            url: self.url().to_owned(),
            ..ForgeView::default()
        };
        if self.url.is_none() {
            return view;
        }
        let mut releases: Vec<ReleaseView> = Vec::new();
        for name in CHANNELS {
            let Ok(read) = self.manifest(&format!("channels/{name}.json")).await else {
                continue;
            };
            // it answered, if only that it holds no such channel yet
            view.reachable = true;
            let Some((bytes, signed)) = read else {
                continue;
            };
            let Ok(channel) = serde_json::from_slice::<ChannelJson>(&bytes) else {
                continue;
            };
            let mut channel_blobs = BTreeMap::new();
            // newest first: the one after each is the one before it
            let mut listed: Vec<(ReleaseView, BTreeMap<String, u64>)> = Vec::new();
            let versions = channel
                .releases
                .iter()
                .map(|entry| (entry.version.as_str(), false))
                .chain(
                    channel
                        .withdrawn
                        .iter()
                        .map(|version| (version.as_str(), true)),
                );
            for (at, (version, withdrawn)) in versions.enumerate() {
                if releases.len() + listed.len() >= MAX_RELEASES || !valid_version(version) {
                    continue;
                }
                let Some(kept) = self.release(version).await else {
                    continue;
                };
                // it leaves once a nightly of a day more than NIGHTLY_KEEP_DAYS newer is published
                let expires_at = (name == "nightly" && !withdrawn)
                    .then(|| (kept.built_at / 86_400 + NIGHTLY_KEEP_DAYS + 1) * 86_400);
                let state = if withdrawn {
                    "withdrawn"
                } else if at == 0 {
                    "current"
                } else if expires_at
                    .is_some_and(|expires| expires.saturating_sub(now) < EXPIRING_WITHIN)
                {
                    "expiring"
                } else {
                    "kept"
                };
                if !withdrawn {
                    channel_blobs.extend(kept.blobs.iter().map(|(sha, size)| (sha.clone(), *size)));
                }
                listed.push((
                    ReleaseView {
                        version: version.to_owned(),
                        channel: name.to_owned(),
                        sha: kept.commit.clone(),
                        published_at: kept.built_at,
                        bytes: kept.blobs.values().sum(),
                        new_bytes: None,
                        state: state.to_owned(),
                        expires_at,
                        platforms: kept.platforms.clone(),
                        protocol: kept.protocol.clone(),
                        world_format: kept.world_format,
                        launcher: kept.launcher.clone(),
                        notes: kept.notes.clone(),
                        downloads: downloads(self.url(), &kept.archives),
                    },
                    kept.blobs,
                ));
            }
            // what each release adds to the one before it, by date
            let mut by_date: Vec<usize> = (0..listed.len()).collect();
            by_date.sort_by_key(|&index| listed[index].0.published_at);
            for pair in by_date.windows(2) {
                let (before, after) = (pair[0], pair[1]);
                let fresh = listed[after]
                    .1
                    .iter()
                    .filter(|(sha, _)| !listed[before].1.contains_key(*sha))
                    .map(|(_, size)| size)
                    .sum();
                listed[after].0.new_bytes = Some(fresh);
            }
            let total: u64 = channel_blobs.values().sum();
            match name {
                "stable" => view.stable_bytes = total,
                _ => view.nightly_bytes = total,
            }
            let first = listed
                .iter()
                .find(|(release, _)| release.state == "current");
            view.channels.push(ChannelView {
                name: name.to_owned(),
                version: first.map(|(release, _)| release.version.clone()),
                published_at: first.map(|(release, _)| release.published_at),
                signed,
                platforms: first
                    .map(|(release, _)| release.platforms.clone())
                    .unwrap_or_default(),
                keeps: if name == "stable" {
                    "forever".to_owned()
                } else {
                    format!("{NIGHTLY_KEEP_DAYS} days")
                },
                releases: channel
                    .releases
                    .iter()
                    .map(|entry| entry.version.clone())
                    .collect(),
                withdrawn: channel.withdrawn.clone(),
            });
            releases.extend(listed.into_iter().map(|(release, _)| release));
        }
        releases.sort_by(|a, b| (b.published_at, &b.version).cmp(&(a.published_at, &a.version)));
        view.releases = releases;
        view
    }
}

/// The links of the archives of a release: only those a browser can take as they are stored.
fn downloads(base: &str, archives: &[(String, String, String, u64, bool)]) -> Vec<Download> {
    archives
        .iter()
        .map(|(platform, name, sha, size, whole)| Download {
            platform: platform.clone(),
            name: name.clone(),
            url: (*whole && file_name(name) && sha.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| format!("{base}/v1/files/{sha}/{name}")),
            size: *size,
        })
        .collect()
}

/// Whether `name` may end an address as it is: a file's name, without a path.
fn file_name(name: &str) -> bool {
    (1..=200).contains(&name.len())
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+'))
}

/// Whether `version` is one the Forge may name in a path (`check_version` of the xtask).
pub fn valid_version(version: &str) -> bool {
    (1..=64).contains(&version.len())
        && !version.starts_with(['.', '-'])
        && version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
}

/// Whether `signature` (hex, then a line feed) is the Forge's over `bytes` served at `path`.
fn verify(key: &VerifyingKey, path: &str, bytes: &[u8], signature: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(signature) else {
        return false;
    };
    let Some(signature) = hex::decode(text.trim())
        .ok()
        .and_then(|bytes| <[u8; 64]>::try_from(bytes).ok())
    else {
        return false;
    };
    let message = format!(
        "rustcraft-forge-manifest\n{path}\n{}\n",
        hex::encode(Sha256::digest(bytes))
    );
    key.verify_strict(message.as_bytes(), &Signature::from_bytes(&signature))
        .is_ok()
}

/// Unix seconds of a time `YYYY-MM-DDTHH:MM:SSZ`.
fn seconds(text: &str) -> Option<u64> {
    let at =
        time::OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339).ok()?;
    u64::try_from(at.unix_timestamp()).ok()
}

/// The system of a platform key (`linux-x86_64-appimage` → `linux`).
fn system(key: &str) -> String {
    key.split('-').next().unwrap_or(key).to_owned()
}

#[derive(Deserialize)]
struct ChannelJson {
    #[serde(default)]
    releases: Vec<EntryJson>,
    #[serde(default)]
    withdrawn: Vec<String>,
}

#[derive(Deserialize)]
struct EntryJson {
    version: String,
}

#[derive(Deserialize)]
struct BlobJson {
    sha256: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    stored_size: Option<u64>,
    #[serde(default)]
    name: Option<String>,
    /// `identity` or `zstd`: how the blob is stored.
    #[serde(default)]
    encoding: Option<String>,
    /// A copy is kept whole, for a browser (`v1/whole/<sha256>`).
    #[serde(default)]
    whole: bool,
}

impl BlobJson {
    fn stored(&self) -> u64 {
        self.stored_size.unwrap_or(self.size)
    }

    /// Whether a browser can download it as it is served: stored as it is, or kept whole too.
    fn served_whole(&self) -> bool {
        self.whole
            || self
                .encoding
                .as_deref()
                .is_none_or(|encoding| encoding == "identity")
    }
}

#[derive(Deserialize)]
struct PlatformJson {
    archive: BlobJson,
    #[serde(default)]
    files: Option<Vec<BlobJson>>,
}

#[derive(Deserialize, Default)]
struct LauncherJson {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    files: BTreeMap<String, BlobJson>,
    #[serde(default)]
    installers: BTreeMap<String, BlobJson>,
}

#[derive(Deserialize)]
struct ReleaseJson {
    commit: String,
    built_at: String,
    #[serde(default)]
    platforms: BTreeMap<String, PlatformJson>,
    #[serde(default)]
    launcher: Option<LauncherJson>,
    #[serde(default)]
    protocol: Option<ProtocolView>,
    #[serde(default)]
    world_format: Option<u64>,
    #[serde(default)]
    notes: Option<String>,
}

impl ReleaseJson {
    fn kept(self) -> Option<Kept> {
        let mut blobs = BTreeMap::new();
        let mut add = |blob: &BlobJson| {
            blobs.insert(blob.sha256.clone(), blob.stored());
        };
        for platform in self.platforms.values() {
            add(&platform.archive);
            for file in platform.files.iter().flatten() {
                add(file);
            }
        }
        if let Some(launcher) = &self.launcher {
            launcher
                .files
                .values()
                .chain(launcher.installers.values())
                .for_each(&mut add);
        }
        let platforms: BTreeSet<String> = self.platforms.keys().map(|key| system(key)).collect();
        let archives = self
            .platforms
            .iter()
            .map(|(key, platform)| {
                let archive = &platform.archive;
                (
                    key.clone(),
                    archive
                        .name
                        .clone()
                        .unwrap_or_else(|| format!("rustcraft-{key}")),
                    archive.sha256.clone(),
                    archive.size,
                    archive.served_whole(),
                )
            })
            .collect();
        let whole = |prefix: &str, files: &BTreeMap<String, BlobJson>| {
            files
                .iter()
                .filter_map(|(key, blob)| {
                    Some((
                        format!("{prefix}-{key}"),
                        blob.name.clone()?,
                        blob.sha256.clone(),
                        blob.size,
                        blob.served_whole(),
                    ))
                })
                .collect::<Vec<_>>()
        };
        let launcher_files = self
            .launcher
            .as_ref()
            .map(|launcher| {
                let mut files = whole("launcher", &launcher.files);
                files.extend(whole("installer", &launcher.installers));
                files
            })
            .unwrap_or_default();
        Some(Kept {
            commit: self.commit,
            built_at: seconds(&self.built_at)?,
            platforms: platforms.into_iter().collect(),
            blobs,
            protocol: self.protocol,
            world_format: self.world_format,
            launcher: self.launcher.and_then(|launcher| launcher.version),
            notes: self.notes,
            archives,
            launcher_files,
        })
    }
}

#[cfg(test)]
mod tests {
    use ed25519_dalek::{Signer, SigningKey};

    use super::*;

    #[test]
    fn the_key_is_the_one_every_launcher_embeds() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../launcher/src/selfupdate.rs");
        let text = std::fs::read_to_string(path).expect("the launcher is in the checkout");
        assert!(
            text.contains(&format!(
                "pub const PUBLIC_KEY_HEX: &str = \"{PUBLIC_KEY_HEX}\";"
            )),
            "ship::forge::PUBLIC_KEY_HEX differs from the launcher's"
        );
    }

    #[test]
    fn a_signature_holds_for_its_path_and_its_bytes_only() {
        let secret = SigningKey::from_bytes(&[7; 32]);
        let key = secret.verifying_key();
        let bytes = br#"{"kind":"channel"}"#;
        let message = format!(
            "rustcraft-forge-manifest\nchannels/nightly.json\n{}\n",
            hex::encode(Sha256::digest(bytes))
        );
        let signature = format!(
            "{}\n",
            hex::encode(secret.sign(message.as_bytes()).to_bytes())
        );
        assert!(verify(
            &key,
            "channels/nightly.json",
            bytes,
            signature.as_bytes()
        ));
        // the stable channel cannot be served the nightly's signature, nor other bytes
        assert!(!verify(
            &key,
            "channels/stable.json",
            bytes,
            signature.as_bytes()
        ));
        assert!(!verify(
            &key,
            "channels/nightly.json",
            b"{}",
            signature.as_bytes()
        ));
        assert!(!verify(&key, "channels/nightly.json", bytes, b"not hex"));
    }

    #[test]
    fn only_a_version_of_the_forge_goes_into_a_path() {
        assert!(valid_version("0.30.0-nightly.20261215"));
        assert!(valid_version("0.29.0"));
        assert!(!valid_version("../channels/stable"));
        assert!(!valid_version("-rf"));
        assert!(!valid_version(""));
        assert!(!valid_version("0.29 0"));
    }

    #[test]
    fn a_release_counts_each_blob_once_and_names_its_systems() {
        let release: ReleaseJson = serde_json::from_value(serde_json::json!({
            "channel": "nightly", "commit": "abcdef1234567", "built_at": "2026-12-15T01:12:09Z",
            "platforms": {
                "linux-x86_64": {"archive": {"sha256": "a", "size": 10, "stored_size": 8},
                                 "files": [{"sha256": "d", "size": 5, "stored_size": 2}]},
                "windows-x86_64": {"archive": {"sha256": "b", "size": 10, "stored_size": 9},
                                   "files": [{"sha256": "d", "size": 5, "stored_size": 2}]}
            },
            "launcher": {"files": {"linux-x86_64-appimage": {"sha256": "c", "size": 3}}}
        }))
        .unwrap();
        let kept = release.kept().unwrap();
        assert_eq!(kept.blobs.len(), 4);
        assert_eq!(kept.blobs.values().sum::<u64>(), 8 + 2 + 9 + 3);
        assert_eq!(kept.platforms, ["linux", "windows"]);
    }

    #[test]
    fn only_an_archive_a_browser_can_take_gets_a_link() {
        let release: ReleaseJson = serde_json::from_value(serde_json::json!({
            "commit": "abcdef1234567", "built_at": "2026-12-15T01:12:09Z",
            "protocol": {"id": 218, "hash": "0x1b9bec6e9ab5d655"}, "world_format": 11,
            "platforms": {
                "linux-x86_64": {"archive": {"name": "rustcraft-linux.tar.gz", "sha256": "aa", "size": 10, "encoding": "identity"}},
                "windows-x86_64": {"archive": {"name": "rustcraft-windows.zip", "sha256": "bb", "size": 10, "encoding": "zstd"}},
                "macos-aarch64": {"archive": {"name": "rustcraft-macos.tar.gz", "sha256": "cc", "size": 10, "encoding": "zstd", "whole": true}},
                "ios-aarch64": {"archive": {"name": "../evil", "sha256": "dd", "size": 10}}
            },
            "launcher": {"version": "0.8"}
        }))
        .unwrap();
        let kept = release.kept().unwrap();
        assert_eq!(kept.launcher.as_deref(), Some("0.8"));
        assert!(kept.protocol.is_some());
        let links = downloads("https://dl", &kept.archives);
        let url = |key: &str| {
            links
                .iter()
                .find(|link| link.platform == key)
                .unwrap()
                .url
                .clone()
        };
        assert!(url("linux-x86_64")
            .unwrap()
            .ends_with("/v1/files/aa/rustcraft-linux.tar.gz"));
        assert_eq!(url("windows-x86_64"), None);
        assert!(url("macos-aarch64").is_some());
        assert_eq!(url("ios-aarch64"), None);
    }

    #[test]
    fn two_builds_speak_the_same_protocol_by_their_hash() {
        let a = ProtocolView {
            id: 1,
            hash: Some("0xab".into()),
        };
        assert!(a.same(&ProtocolView {
            id: 2,
            hash: Some("0xAB".into())
        }));
        assert!(!a.same(&ProtocolView {
            id: 1,
            hash: Some("0xac".into())
        }));
        assert!(a.same(&ProtocolView { id: 1, hash: None }));
    }

    #[test]
    fn a_short_commit_is_the_same_as_its_full_one() {
        assert!(same_commit("adf98445", "adf98445aaaaaaaaaaaa"));
        assert!(!same_commit("adf98445", "adf98446aaaaaaaaaaaa"));
        assert!(!same_commit("adf", "adf98445"));
    }

    #[tokio::test]
    async fn an_offline_forge_holds_nothing() {
        let view = Forge::new(None).look(0).await;
        assert!(!view.reachable);
        assert!(view.channels.is_empty());
    }

    #[tokio::test]
    async fn an_empty_forge_is_reachable_and_a_silent_one_is_not() {
        // a server that holds nothing: every path is a 404, as the Forge before its first release
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let empty = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, axum::Router::new()).await });
        let view = Forge::new(Some(empty)).look(0).await;
        assert!(view.reachable);
        assert!(view.channels.is_empty());
        // nothing listens on the discard port
        let view = Forge::new(Some("http://127.0.0.1:9".into())).look(0).await;
        assert!(!view.reachable);
    }
}
