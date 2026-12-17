//! The Forge, rustcraft's own release server (`docs/reference/forge.md`): the channels list the
//! releases, a release lists the files of each platform, and every file is a blob at the address
//! of the SHA-256 of its content. Every manifest is read only once its signature, made with the
//! key the launcher embeds, holds; the blobs are checked against their hash once decoded.

use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
};

use ed25519_dalek::VerifyingKey;
use serde::Deserialize;

use crate::{
    index::{Build, Channel, File, Index, LauncherEntry, Protocol},
    net,
};

/// The address of the Forge.
pub const FORGE_URL: &str = "https://dl.rustcraft.dev";
/// Reads another Forge instead (a try under `test/`, a mirror): its address, or a folder.
pub const FORGE_VARIABLE: &str = "RUSTCRAFT_LAUNCHER_FORGE";
/// The version of the layout the launcher reads.
const ROOT: &str = "v1";
/// The newest schema of a manifest the launcher reads.
const SCHEMA: u32 = 1;
/// What a build's `notes_url` starts with when its notes are in its release on the Forge.
pub const NOTES_SCHEME: &str = "forge-release:";
/// The largest manifest read: a release lists some 8000 files, about 1.5 MB.
const MANIFEST_LIMIT: u64 = 32 * 1024 * 1024;

/// How a blob is stored on the Forge.
#[derive(Clone, Copy, Debug, Default, Deserialize, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Encoding {
    #[default]
    Identity,
    Zstd,
}

/// A file of a manifest: the SHA-256 and size of its content, and how it is stored.
#[derive(Clone, Debug, Deserialize)]
pub struct Blob {
    pub sha256: String,
    pub size: u64,
    #[serde(default)]
    pub encoding: Encoding,
    pub stored_size: u64,
}

/// A file of an installation.
#[derive(Clone, Debug, Deserialize)]
pub struct InstalledFile {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    #[serde(default)]
    pub executable: bool,
    #[serde(default)]
    pub encoding: Encoding,
    pub stored_size: u64,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Platform {
    /// Absent for a platform installed whole only; its archive is in the channel's entry.
    #[serde(default)]
    pub files: Option<Vec<InstalledFile>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LauncherFile {
    #[serde(flatten)]
    pub blob: Blob,
    #[serde(default)]
    pub signature: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ReleaseLauncher {
    pub version: String,
    #[serde(default)]
    pub files: BTreeMap<String, LauncherFile>,
}

/// `v1/releases/<version>.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct Release {
    pub schema: u32,
    pub kind: String,
    pub version: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub platforms: BTreeMap<String, Platform>,
    #[serde(default)]
    pub launcher: Option<ReleaseLauncher>,
    /// How an older version starts.
    #[serde(default)]
    pub launch: Option<crate::index::Launch>,
}

/// An entry of a channel.
#[derive(Clone, Debug, Deserialize)]
pub struct Entry {
    pub version: String,
    #[serde(default)]
    pub built_at: String,
    #[serde(default)]
    pub commit: String,
    #[serde(default)]
    pub protocol: Option<Protocol>,
    #[serde(default)]
    pub world_format: Option<u32>,
    #[serde(default)]
    pub archives: BTreeMap<String, Blob>,
    /// How an older version starts, when the channel says it (else its release does).
    #[serde(default)]
    pub launch: Option<crate::index::Launch>,
}

/// `v1/channels/<channel>.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct ChannelManifest {
    pub schema: u32,
    pub kind: String,
    pub channel: Channel,
    #[serde(default)]
    pub releases: Vec<Entry>,
}

/// The key the manifests are checked with: the launcher's, or in a test the key it set.
fn launcher_key() -> VerifyingKey {
    #[cfg(test)]
    if let Some(key) = tests::KEY.with(|key| key.get()) {
        return key;
    }
    crate::selfupdate::public_key()
}

/// Whether `error` is the Forge's answer that it does not hold a file.
fn is_missing(error: &net::Error) -> bool {
    matches!(
        error.downcast_ref::<ureq::Error>(),
        Some(ureq::Error::StatusCode(404))
    ) || error
        .downcast_ref::<io::Error>()
        .is_some_and(|e| e.kind() == io::ErrorKind::NotFound)
}

fn error(message: impl Into<String>) -> net::Error {
    io::Error::other(message.into()).into()
}

/// A Forge, read through a cache of the manifests it served: the releases never change, so a
/// release read once is never downloaded again; a channel is, at each start.
#[derive(Clone)]
pub struct Forge {
    pub base: String,
    cache: PathBuf,
    key: VerifyingKey,
}

impl Forge {
    pub fn new(base: &str, cache: &Path, key: VerifyingKey) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            cache: cache.join("forge"),
            key,
        }
    }

    /// The Forge this launcher reads: FORGE_VARIABLE's, else the official one.
    pub fn official(cache: &Path) -> Self {
        let base = std::env::var(FORGE_VARIABLE).unwrap_or_else(|_| FORGE_URL.to_string());
        Self::new(&base, cache, launcher_key())
    }

    /// The Forge a build of it was listed by.
    pub fn of(build: &Build, cache: &Path) -> Option<Self> {
        let base = build.forge.as_deref()?;
        Some(Self::new(base, cache, launcher_key()))
    }

    pub fn blob_url(&self, sha256: &str) -> String {
        format!("{}/{ROOT}/blobs/{}", self.base, sha256.to_lowercase())
    }

    fn url(&self, path: &str) -> String {
        format!("{}/{ROOT}/{path}", self.base)
    }

    /// The bytes of the manifest `path` (under `v1/`), its signature checked. `cached_first`:
    /// a copy that holds is taken without asking the Forge (a release never changes). `online`
    /// false: only the copy.
    fn manifest(&self, path: &str, cached_first: bool, online: bool) -> net::Result<Vec<u8>> {
        let copy = self.cache.join(path);
        let signature_copy = self.cache.join(format!("{path}.sig"));
        let cached = || -> Option<Vec<u8>> {
            let bytes = fs::read(&copy).ok()?;
            let signature = fs::read_to_string(&signature_copy).ok()?;
            crate::selfupdate::manifest_holds(&self.key, path, &bytes, &signature).then_some(bytes)
        };
        if cached_first || !online {
            if let Some(bytes) = cached() {
                return Ok(bytes);
            }
        }
        if !online {
            let message = format!("{path}: no copy that holds, and no network");
            return Err(io::Error::new(io::ErrorKind::NotFound, message).into());
        }
        let bytes = net::get_bytes(&self.url(path), MANIFEST_LIMIT)?;
        let signature =
            String::from_utf8_lossy(&net::get_bytes(&format!("{}.sig", self.url(path)), 1024)?)
                .into_owned();
        if !crate::selfupdate::manifest_holds(&self.key, path, &bytes, &signature) {
            return Err(error(format!("{path}: its signature is not the Forge's")));
        }
        if let Some(folder) = copy.parent() {
            let _ = fs::create_dir_all(folder);
        }
        let _ = fs::write(&copy, &bytes);
        let _ = fs::write(&signature_copy, &signature);
        Ok(bytes)
    }

    pub fn channel(&self, channel: &str, online: bool) -> net::Result<ChannelManifest> {
        let path = format!("channels/{channel}.json");
        let manifest: ChannelManifest =
            serde_json::from_slice(&self.manifest(&path, false, online)?)?;
        if manifest.schema > SCHEMA || manifest.kind != "channel" {
            return Err(error(format!(
                "{path}: a manifest this launcher cannot read"
            )));
        }
        Ok(manifest)
    }

    pub fn release(&self, version: &str, online: bool) -> net::Result<Release> {
        let path = format!("releases/{version}.json");
        let release: Release = serde_json::from_slice(&self.manifest(&path, true, online)?)?;
        if release.schema > SCHEMA || release.kind != "release" || release.version != version {
            return Err(error(format!(
                "{path}: a manifest this launcher cannot read"
            )));
        }
        Ok(release)
    }

    /// The release of `version` when a copy of it is cached: never the network.
    pub fn cached_release(&self, version: &str) -> Option<Release> {
        self.release(version, false).ok()
    }

    fn file(&self, blob: &Blob, signature: Option<String>) -> File {
        File {
            url: self.blob_url(&blob.sha256),
            size: blob.size,
            sha256: blob.sha256.clone(),
            signature,
            encoding: blob.encoding,
            stored_size: Some(blob.stored_size),
        }
    }

    /// The index of the channels of the Forge, as the launcher has always read one: a build per
    /// release, its archives as its files. `online` false: from the copies kept.
    pub fn index(&self, online: bool) -> net::Result<Index> {
        let mut versions = Vec::new();
        let mut newest: Vec<Entry> = Vec::new();
        let mut failure = None;
        for channel in ["nightly", "stable"] {
            match self.channel(channel, online) {
                Ok(manifest) => {
                    newest.extend(manifest.releases.first().cloned());
                    for entry in manifest.releases {
                        versions.push(self.build(manifest.channel, entry));
                    }
                }
                // a channel with no release yet is not there; any other failure ends the try
                Err(e) if is_missing(&e) => failure = Some(e),
                Err(e) => return Err(e),
            }
        }
        // the older versions never keep the others from being read
        if !versions.is_empty() {
            match self.channel("older", online) {
                Ok(manifest) => versions.extend(self.older_builds(manifest, online)),
                Err(e) if is_missing(&e) => {}
                Err(e) => eprintln!("the older versions: {e}"),
            }
        }
        if versions.is_empty() {
            return Err(failure.unwrap_or_else(|| error("the Forge lists no release")));
        }
        // the newest release of each channel, read now (and kept) so that what installing it
        // downloads is known; the launcher of the first that has one, the nightly's first
        let releases: Vec<Release> = newest
            .iter()
            .filter_map(|entry| self.release(&entry.version, online).ok())
            .collect();
        let launcher = releases.into_iter().find_map(|release| {
            let launcher = release.launcher?;
            let files = launcher
                .files
                .into_iter()
                .map(|(key, file)| (key, self.file(&file.blob, file.signature)))
                .collect();
            Some(LauncherEntry {
                version: launcher.version,
                files,
            })
        });
        let generated_at = versions
            .iter()
            .map(|b: &Build| b.built_at.clone())
            .max()
            .unwrap_or_default();
        let mut index = Index {
            schema: 1,
            generated_at,
            repository: "rustcraft-dev/rustcraft".into(),
            launcher,
            versions,
        };
        index.sort();
        Ok(index)
    }

    /// The builds of the older channel, each with how it starts: the channel's word, else its
    /// release's (read once, then kept). One whose release cannot be read yet starts as today's.
    fn older_builds(&self, manifest: ChannelManifest, online: bool) -> Vec<Build> {
        manifest
            .releases
            .into_iter()
            .map(|mut entry| {
                if entry.launch.is_none() {
                    entry.launch = self
                        .release(&entry.version, online)
                        .ok()
                        .and_then(|release| release.launch);
                }
                self.build(Channel::Older, entry)
            })
            .collect()
    }

    fn build(&self, channel: Channel, entry: Entry) -> Build {
        let page_url = (channel != Channel::Nightly).then(|| {
            format!(
                "https://rustcraft.dev/changelog/#{}",
                crate::index::version_label(&entry.version).trim_start_matches('v')
            )
        });
        Build {
            notes_url: Some(format!("{NOTES_SCHEME}{}", self.base)),
            page_url,
            files: entry
                .archives
                .iter()
                .map(|(key, blob)| (key.clone(), self.file(blob, None)))
                .collect(),
            forge: Some(self.base.clone()),
            version: entry.version,
            channel,
            commit: entry.commit,
            built_at: entry.built_at,
            protocol: entry.protocol,
            world_format: entry.world_format,
            launch: entry.launch,
        }
    }
}

/// Decodes the blob `input`, stored as `encoding`, into `output`.
pub fn decode(encoding: Encoding, input: impl Read, output: &mut impl Write) -> io::Result<u64> {
    match encoding {
        Encoding::Identity => {
            let mut input = input;
            io::copy(&mut input, output)
        }
        Encoding::Zstd => {
            // one frame after the other, as `zstd` may write several
            let mut input = BufReader::new(input);
            let mut written = 0;
            while !input.fill_buf()?.is_empty() {
                let mut frame = ruzstd::decoding::StreamingDecoder::new(&mut input)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
                written += io::copy(&mut frame, output)?;
            }
            Ok(written)
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::cell::Cell;

    use ed25519_dalek::{Signer, SigningKey};
    use serde_json::{json, Value};
    use sha2::{Digest, Sha256};

    use super::*;

    thread_local! {
        /// The key `Forge::official` and `Forge::of` check with in this test's thread.
        pub static KEY: Cell<Option<VerifyingKey>> = const { Cell::new(None) };
    }

    /// `data` compressed in one zstd frame, as the Forge stores a blob.
    pub fn zstd(data: &[u8]) -> Vec<u8> {
        ruzstd::encoding::compress_to_vec(data, ruzstd::encoding::CompressionLevel::Fastest)
    }

    /// A Forge in a folder, its manifests signed with a key of the tests, which the Forges of
    /// this thread check with.
    pub struct TestForge {
        pub root: PathBuf,
        key: SigningKey,
    }

    impl TestForge {
        pub fn new(root: &Path) -> Self {
            let key = SigningKey::from_bytes(&[7; 32]);
            KEY.with(|k| k.set(Some(key.verifying_key())));
            fs::create_dir_all(root.join("v1/blobs")).unwrap();
            Self {
                root: root.to_path_buf(),
                key,
            }
        }

        pub fn base(&self) -> String {
            self.root.to_string_lossy().into_owned()
        }

        pub fn forge(&self, cache: &Path) -> Forge {
            Forge::new(&self.base(), cache, self.key.verifying_key())
        }

        /// Stores `content` as a blob, compressed when `compress`; its JSON as a manifest
        /// lists it.
        pub fn blob(&self, content: &[u8], compress: bool) -> Value {
            let sha256 = hex::encode(Sha256::digest(content));
            let stored = if compress {
                zstd(content)
            } else {
                content.to_vec()
            };
            fs::write(self.root.join("v1/blobs").join(&sha256), &stored).unwrap();
            json!({
                "sha256": sha256,
                "size": content.len(),
                "encoding": if compress { "zstd" } else { "identity" },
                "stored_size": stored.len(),
            })
        }

        /// Writes the manifest `path` (under `v1/`) and its signature.
        pub fn publish(&self, path: &str, manifest: &Value) {
            let bytes = serde_json::to_vec_pretty(manifest).unwrap();
            let file = self.root.join("v1").join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            let signature = self
                .key
                .sign(&crate::selfupdate::manifest_message(path, &bytes));
            fs::write(&file, &bytes).unwrap();
            fs::write(
                format!("{}.sig", file.display()),
                format!("{}\n", hex::encode(signature.to_bytes())),
            )
            .unwrap();
        }

        /// Publishes the release `version` of `channel` for this platform, with `files`
        /// (path, content, compressed, executable) and an archive, and lists it in its channel
        /// after the releases already there.
        pub fn release(&self, channel: &str, version: &str, files: &[(&str, &[u8], bool, bool)]) {
            let platform = crate::paths::platform_key();
            let archive = self.blob(format!("archive of {version}").as_bytes(), false);
            let installed: Vec<Value> = files
                .iter()
                .map(|(path, content, compress, executable)| {
                    let mut file = self.blob(content, *compress);
                    file["path"] = json!(path);
                    file["executable"] = json!(executable);
                    file
                })
                .collect();
            let mut archive_entry = archive.clone();
            archive_entry["name"] = json!(format!("rustcraft-{channel}-{platform}.tar.gz"));
            self.publish(
                &format!("releases/{version}.json"),
                &json!({
                    "schema": 1, "kind": "release", "version": version, "channel": channel,
                    "notes": format!("notes of {version}"),
                    "platforms": {platform: {"archive": archive_entry, "files": installed}},
                    "launcher": {"version": "0.9", "files": {platform: self.blob(b"launcher", false)}},
                }),
            );
            let path = self.root.join(format!("v1/channels/{channel}.json"));
            let mut releases: Vec<Value> = fs::read(&path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
                .map(|channel| channel["releases"].as_array().cloned().unwrap_or_default())
                .unwrap_or_default();
            releases.insert(
                0,
                json!({
                    "version": version, "built_at": format!("2026-12-{:02}T03:00:00Z", releases.len() + 1),
                    "commit": "c0ffee", "protocol": {"id": 198, "hash": "0x01"}, "world_format": 10,
                    "archives": {platform: archive_entry},
                }),
            );
            self.publish(
                &format!("channels/{channel}.json"),
                &json!({"schema": 1, "kind": "channel", "channel": channel, "releases": releases}),
            );
        }
    }

    #[test]
    fn several_zstd_frames_decode_one_after_the_other() {
        let mut two = zstd(b"first ");
        two.extend(zstd(b"second"));
        let mut out = Vec::new();
        decode(Encoding::Zstd, &two[..], &mut out).unwrap();
        assert_eq!(out, b"first second");
        let mut out = Vec::new();
        assert!(decode(Encoding::Zstd, &b"not zstd"[..], &mut out).is_err());
    }

    #[test]
    fn the_releases_of_the_forge_are_listed_as_builds_and_kept_for_offline() {
        let dir = tempfile::tempdir().unwrap();
        let test = TestForge::new(&dir.path().join("forge"));
        test.release(
            "nightly",
            "0.29.0-nightly.20261214",
            &[("bin/rustcraft", b"game", true, true)],
        );
        test.release(
            "stable",
            "0.28.0",
            &[("bin/rustcraft", b"old game", false, true)],
        );
        let cache = dir.path().join("cache");
        let forge = test.forge(&cache);

        let index = forge.index(true).unwrap();
        assert_eq!(index.versions.len(), 2);
        for build in &index.versions {
            assert_eq!(build.forge.as_deref(), Some(test.base().as_str()));
            let file = build.file().expect("the archive of this platform");
            assert_eq!(file.url, forge.blob_url(&file.sha256));
        }
        let launcher = index.launcher.expect("the launcher of the newest release");
        assert!(launcher.files.contains_key(crate::paths::platform_key()));

        // the Forge gone, the copies kept answer, and the release read already is known
        fs::remove_dir_all(&test.root).unwrap();
        assert_eq!(forge.index(false).unwrap().versions.len(), 2);
        assert!(forge.cached_release("0.28.0").is_some());
        assert!(forge.index(true).is_err());
    }

    #[test]
    fn a_manifest_whose_signature_fails_is_refused_and_never_kept() {
        let dir = tempfile::tempdir().unwrap();
        let test = TestForge::new(&dir.path().join("forge"));
        test.release(
            "nightly",
            "0.29.0-nightly.20261214",
            &[("bin/rustcraft", b"game", true, true)],
        );
        let channel = test.root.join("v1/channels/nightly.json");
        let text = fs::read_to_string(&channel).unwrap();
        fs::write(&channel, text.replace("c0ffee", "decade")).unwrap();
        let cache = dir.path().join("cache");
        let forge = test.forge(&cache);

        let error = forge.index(true).unwrap_err();
        assert!(!is_missing(&error), "a forged channel is no missing one");
        assert!(forge.index(false).is_err(), "nothing of it was kept");

        // a manifest signed for another path does not hold either
        let release = test.root.join("v1/releases/0.29.0-nightly.20261214.json");
        let other = test.root.join("v1/releases/0.29.0-nightly.20261215.json");
        fs::copy(&release, &other).unwrap();
        fs::copy(
            format!("{}.sig", release.display()),
            format!("{}.sig", other.display()),
        )
        .unwrap();
        assert!(forge.release("0.29.0-nightly.20261215", true).is_err());
    }

    #[test]
    fn a_channel_with_no_release_yet_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let test = TestForge::new(&dir.path().join("forge"));
        test.release(
            "nightly",
            "0.29.0-nightly.20261214",
            &[("bin/rustcraft", b"game", true, true)],
        );
        let index = test.forge(&dir.path().join("cache")).index(true).unwrap();
        assert!(index.versions.iter().all(|b| b.channel == Channel::Nightly));
        assert!(!index.versions.is_empty());
    }

    /// Publishes the fixtures of the older versions (`tests/fixtures/older/`) in `test`.
    fn publish_older(test: &TestForge) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/older");
        for folder in ["channels", "releases"] {
            for entry in fs::read_dir(root.join(folder)).unwrap().flatten() {
                let value: Value =
                    serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
                let name = entry.file_name().to_string_lossy().into_owned();
                test.publish(&format!("{folder}/{name}"), &value);
            }
        }
    }

    #[test]
    fn the_older_versions_are_listed_with_how_each_one_starts() {
        let dir = tempfile::tempdir().unwrap();
        let test = TestForge::new(&dir.path().join("forge"));
        test.release(
            "stable",
            "0.29.0",
            &[("bin/rustcraft", b"game", false, true)],
        );
        publish_older(&test);
        let index = test.forge(&dir.path().join("cache")).index(true).unwrap();
        let older: Vec<&Build> = index
            .versions
            .iter()
            .filter(|b| b.channel == Channel::Older)
            .collect();
        assert!(!older.is_empty());
        // Each one has its launch block, read from its release
        assert!(older.iter().all(|b| b.launch.is_some()));
        assert!(older.iter().all(|b| index.is_older(b)));
        assert!(index
            .versions
            .iter()
            .filter(|b| b.channel != Channel::Older)
            .all(|b| !index.is_older(b)));
        // An older version is never what joins a server, whatever it speaks
        for build in &older {
            if let Some(hash) = build.protocol.as_ref().and_then(Protocol::hash_value) {
                assert!(index
                    .speaking(hash)
                    .is_none_or(|b| b.channel != Channel::Older));
            }
        }
    }

    #[test]
    fn a_forge_without_older_versions_or_with_a_broken_list_still_lists_the_others() {
        let dir = tempfile::tempdir().unwrap();
        let test = TestForge::new(&dir.path().join("forge"));
        test.release(
            "stable",
            "0.29.0",
            &[("bin/rustcraft", b"game", false, true)],
        );
        let forge = test.forge(&dir.path().join("cache"));
        assert!(forge.index(true).unwrap().older().is_empty());
        // a list whose signature does not hold is left out, the others stay
        fs::create_dir_all(test.root.join("v1/channels")).unwrap();
        fs::write(test.root.join("v1/channels/older.json"), b"{}").unwrap();
        fs::write(test.root.join("v1/channels/older.json.sig"), b"00\n").unwrap();
        let index = forge.index(true).unwrap();
        assert!(index.older().is_empty());
        assert!(index.latest(Channel::Stable).is_some());
    }

    #[test]
    fn a_stable_before_the_newest_is_an_older_version() {
        let dir = tempfile::tempdir().unwrap();
        let test = TestForge::new(&dir.path().join("forge"));
        test.release(
            "stable",
            "0.29.0",
            &[("bin/rustcraft", b"old", false, true)],
        );
        test.release(
            "stable",
            "0.30.0",
            &[("bin/rustcraft", b"new", false, true)],
        );
        let index = test.forge(&dir.path().join("cache")).index(true).unwrap();
        let newest = index.latest(Channel::Stable).unwrap();
        assert!(!index.is_older(newest));
        let before = index.find("0.29.0").unwrap();
        assert!(index.is_older(before));
        assert!(index.older().iter().any(|b| b.version == before.version));
    }
}
