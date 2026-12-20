//! The launcher's own updates: a newer launcher of the index is downloaded, checked (SHA-256 and
//! ed25519 signature), put in place of the running binary, and started; the running one quits
//! once the new one says it is ready, or puts itself back and refuses that version. A launcher
//! that runs from an AppImage takes the AppImage of the index and replaces its own AppImage. On
//! macOS, the launcher's `.app` is replaced whole (its signature seals the bundle, not the
//! binary): the index's `.app.tar.gz` is unpacked beside it and swapped with it.
//!
//! The files, in `update/` of the launcher's folder:
//!
//! - `rustcraft-launcher-<version>` and `prepared.json`: a launcher downloaded and checked while
//!   the launcher ran, put in place at the next start after a second check;
//! - `previous`: the binary before the last update, put back if the new one does not start (a
//!   `.app` is kept aside beside itself instead, `.<name>.app.previous`, until the new one is
//!   ready);
//! - `ready-<version>`: written by the new launcher after its first frame;
//! - `refused.json`: the versions that did not start, never tried again.

use std::{
    cmp::Ordering,
    fs, io,
    path::{Path, PathBuf},
    process::{Child, Command},
    time::{Duration, Instant},
};

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::{
    index::{compare_versions, File, Index, LauncherEntry},
    install::{self, Progress},
    paths::{self, Layout},
};

/// This launcher's version, `0.N`: the CI builds it with `tools/dev/launcher_version.py` in
/// `RUSTCRAFT_LAUNCHER_VERSION`. A build without it (on a developer's computer) says `-dev` and
/// never updates itself.
pub const VERSION: &str = match option_env!("RUSTCRAFT_LAUNCHER_VERSION") {
    Some(version) => version,
    None => "0.2-dev",
};

/// The public key the CI's signatures are checked with (32 bytes, hex). Its private key is the
/// secret `LAUNCHER_SIGNING_KEY` of the repository; `cargo xtask ship sign --check-embedded` reads this line (`tools/xtask/src/ship/sign.rs`)
/// to check that the two go together.
pub const PUBLIC_KEY_HEX: &str = "a595cd80cfdd30d5a37dcc005fd80afafe7fe7bc4b219bb831ca3f98f383e6c4";

/// Another public key, set when the launcher is built, for a test of the update from end to end
/// with a key of one's own (`apps/launcher/README.md`). Read at build time only: nothing on a player's
/// computer can change the key of a launcher built without it, and the CI never sets it.
const PUBLIC_KEY_OVERRIDE: Option<&str> = option_env!("RUSTCRAFT_LAUNCHER_PUBLIC_KEY");

/// Given by the old launcher to the new one: the file to write once it shows its window.
pub const READY_VARIABLE: &str = "RUSTCRAFT_LAUNCHER_READY";

/// How long the old launcher waits for the new one's sign of life before it goes back.
pub const HANDOFF_WAIT: Duration = Duration::from_secs(15);

/// `v0.3`, as the interface shows a version of the launcher: the same rule as the game's
/// (`index::version_label`).
pub fn shown(version: &str) -> String {
    crate::index::version_label(version)
}

/// A build of a developer (`0.2-dev`): it never updates itself.
pub fn is_dev(version: &str) -> bool {
    version.contains('-')
}

pub fn public_key() -> VerifyingKey {
    key_from_hex(PUBLIC_KEY_OVERRIDE.unwrap_or(PUBLIC_KEY_HEX))
        .expect("the launcher's public key is 32 bytes of hex")
}

fn key_from_hex(hex: &str) -> Option<VerifyingKey> {
    let bytes: [u8; 32] = hex::decode(hex).ok()?.try_into().ok()?;
    VerifyingKey::from_bytes(&bytes).ok()
}

/// What the CI signs for a binary (`launcher_message` of `tools/xtask/src/ship/manifest.rs`): its
/// version, its system and its SHA-256, so that a signed binary cannot be offered as another
/// version or for another system.
pub fn signed_message(version: &str, platform: &str, sha256: &str) -> Vec<u8> {
    format!(
        "rustcraft-launcher\n{version}\n{platform}\n{}\n",
        sha256.to_lowercase()
    )
    .into_bytes()
}

/// What the CI signs for a manifest of the Forge (`signed_message` of
/// `tools/xtask/src/ship/manifest.rs`, docs/reference/forge.md): a first line no binary's
/// message starts with, the manifest's path under `v1/`, and the SHA-256 of its bytes.
pub fn manifest_message(path: &str, bytes: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let sha256 = hex::encode(Sha256::digest(bytes));
    format!("rustcraft-forge-manifest\n{path}\n{sha256}\n").into_bytes()
}

/// Whether `signature` (hex, as a `.sig` of the Forge holds it) is the CI's for the manifest
/// `path` whose bytes are `bytes`.
pub fn manifest_holds(key: &VerifyingKey, path: &str, bytes: &[u8], signature: &str) -> bool {
    let Some(signature) = hex::decode(signature.trim())
        .ok()
        .and_then(|bytes| Signature::from_slice(&bytes).ok())
    else {
        return false;
    };
    key.verify_strict(&manifest_message(path, bytes), &signature)
        .is_ok()
}

/// Whether `file` carries a valid signature of `version` for `platform`.
pub fn signature_holds(key: &VerifyingKey, version: &str, platform: &str, file: &File) -> bool {
    let Some(signature) = file
        .signature
        .as_deref()
        .and_then(|s| hex::decode(s).ok())
        .and_then(|bytes| Signature::from_slice(&bytes).ok())
    else {
        return false;
    };
    key.verify_strict(&signed_message(version, platform, &file.sha256), &signature)
        .is_ok()
}

/// What the launcher replaces when it updates itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A file: the bare binary, or the AppImage.
    File,
    /// A macOS `.app`, replaced whole by the one of an archive.
    Bundle,
}

/// A launcher downloaded and checked, waiting for the next start.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Prepared {
    pub version: String,
    pub file: File,
}

/// The launcher's updates, for the binary `exe` of version `current`.
#[derive(Clone, Debug)]
pub struct Updater {
    pub dir: PathBuf,
    /// The file to replace: read once at start, as on Linux the path of a replaced binary
    /// changes. In an AppImage, the AppImage itself, never the binary of its read-only mount. On
    /// macOS, the `.app` around the binary.
    pub exe: PathBuf,
    pub kind: Kind,
    /// A `.app` that macOS runs from a translocated copy or from its disk image: it cannot
    /// update itself, and asks to be moved to Applications.
    pub misplaced: bool,
    pub current: String,
    /// The key of `exe`'s kind in the index's `launcher.files`, and the system its signature names:
    /// `paths::platform_key()`, or `paths::APPIMAGE_PLATFORM` in an AppImage. A bare binary on
    /// macOS has [`MACOS_BARE_PLATFORM`], which the index never holds.
    pub platform: String,
    key: VerifyingKey,
}

impl Updater {
    pub fn new(layout: &Layout) -> Self {
        let current = std::env::current_exe().unwrap_or_default();
        let (exe, kind, platform) = if let Some(image) = paths::appimage() {
            (image, Kind::File, paths::APPIMAGE_PLATFORM)
        } else if let Some(app) = paths::app_bundle() {
            (app, Kind::Bundle, paths::MACOS_PLATFORM)
        } else if paths::Os::CURRENT == paths::Os::Mac {
            (current, Kind::File, MACOS_BARE_PLATFORM)
        } else {
            (current, Kind::File, paths::platform_key())
        };
        let misplaced = kind == Kind::Bundle
            && paths::misplaced_bundle(&exe, exe.parent().is_some_and(writable));
        Self {
            dir: layout.home.join("update"),
            exe,
            kind,
            misplaced,
            current: VERSION.to_string(),
            platform: platform.to_string(),
            key: public_key(),
        }
    }

    /// Whether this launcher can replace itself: an official build in a folder it can write (not
    /// Program Files or `/usr/bin`, where only the button to download it is offered), and on
    /// macOS a `.app` at home (not translocated, not in its disk image).
    pub fn can_replace(&self) -> bool {
        !is_dev(&self.current) && !self.misplaced && self.exe.parent().is_some_and(writable)
    }

    /// The launcher of the index when it is newer than this one, built for this system, and not
    /// one that failed to start here. A developer's build is offered none.
    pub fn offered<'a>(&self, index: &'a Index) -> Option<&'a LauncherEntry> {
        if is_dev(&self.current) {
            return None;
        }
        let refused = self.refused();
        index.launcher.as_ref().filter(|entry| {
            self.newer(&entry.version)
                && !refused.contains(&entry.version)
                && entry.files.contains_key(&self.platform)
        })
    }

    fn newer(&self, version: &str) -> bool {
        compare_versions(version, &self.current) == Ordering::Greater
    }

    fn refused_file(&self) -> PathBuf {
        self.dir.join("refused.json")
    }

    /// The versions that did not start here.
    pub fn refused(&self) -> Vec<String> {
        fs::read_to_string(self.refused_file())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn refuse(&self, version: &str) -> io::Result<()> {
        let mut refused = self.refused();
        if !refused.iter().any(|v| v == version) {
            refused.push(version.to_string());
        }
        fs::create_dir_all(&self.dir)?;
        fs::write(
            self.refused_file(),
            serde_json::to_string(&refused).unwrap_or_default(),
        )
    }

    /// The download of `version`: a binary, or the archive of a `.app`.
    fn binary(&self, version: &str) -> PathBuf {
        let suffix = match self.kind {
            Kind::File => std::env::consts::EXE_SUFFIX,
            Kind::Bundle => ".app.tar.gz",
        };
        self.dir
            .join(format!("rustcraft-launcher-{version}{suffix}"))
    }

    /// The program [`Updater::start`] runs: the binary inside a `.app`.
    fn program(&self) -> PathBuf {
        match self.kind {
            Kind::File => self.exe.clone(),
            Kind::Bundle => self.exe.join("Contents/MacOS").join(paths::BUNDLE_BINARY),
        }
    }

    /// Where the `.app` of before the update waits, hidden beside the new one (the same volume,
    /// so that renaming it back cannot fail for want of room or across disks).
    fn aside(&self) -> PathBuf {
        beside(&self.exe, "previous")
    }

    fn previous(&self) -> PathBuf {
        self.dir
            .join(format!("previous{}", std::env::consts::EXE_SUFFIX))
    }

    fn prepared_file(&self) -> PathBuf {
        self.dir.join("prepared.json")
    }

    /// Downloads `entry` into `update/` and checks it, for the next start. A launcher without a
    /// valid signature is refused before it is downloaded, and removed if its bytes differ.
    pub fn prepare(
        &self,
        entry: &LauncherEntry,
        progress: &Progress,
    ) -> Result<Prepared, install::Error> {
        let file = entry
            .files
            .get(&self.platform)
            .ok_or(install::Error::NoBuildForThisSystem)?;
        if !signature_holds(&self.key, &entry.version, &self.platform, file) {
            return Err(install::Error::Signature);
        }
        let binary = self.binary(&entry.version);
        install::download(file, &binary, progress)?;
        let prepared = Prepared {
            version: entry.version.clone(),
            file: file.clone(),
        };
        fs::write(
            self.prepared_file(),
            serde_json::to_string_pretty(&prepared).unwrap_or_default(),
        )?;
        Ok(prepared)
    }

    /// The launcher prepared, when it is still newer than this one and not refused.
    pub fn prepared(&self) -> Option<Prepared> {
        let text = fs::read_to_string(self.prepared_file()).ok()?;
        let prepared: Prepared = serde_json::from_str(&text).ok()?;
        (self.newer(&prepared.version)
            && !self.refused().contains(&prepared.version)
            && self.binary(&prepared.version).is_file())
        .then_some(prepared)
    }

    /// Checks the prepared launcher again (its bytes, its signature), keeps this binary in
    /// `previous`, and puts the new one in its place.
    pub fn install(&self, prepared: &Prepared) -> Result<(), install::Error> {
        let binary = self.binary(&prepared.version);
        let whole = install::sha256_of(&binary)?.eq_ignore_ascii_case(&prepared.file.sha256);
        if !whole {
            self.forget_prepared();
            return Err(install::Error::Checksum);
        }
        if !signature_holds(&self.key, &prepared.version, &self.platform, &prepared.file) {
            self.forget_prepared();
            return Err(install::Error::Signature);
        }
        match self.kind {
            Kind::File => {
                fs::copy(&self.exe, self.previous())?;
                put_in_place(&binary, &self.exe, true)?;
            }
            Kind::Bundle => swap_bundle(&binary, &self.exe, &self.aside())?,
        }
        self.forget_prepared();
        Ok(())
    }

    /// Once the new launcher is ready: the `.app` kept aside is no longer needed.
    pub fn settle(&self) {
        if self.kind == Kind::Bundle {
            let _ = fs::remove_dir_all(self.aside());
        }
    }

    fn forget_prepared(&self) {
        let _ = fs::remove_file(self.prepared_file());
        if let Ok(entries) = fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if name.to_string_lossy().starts_with("rustcraft-launcher-") {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }

    /// Starts the binary just put in place, which says when it is ready.
    pub fn start(&self, version: &str, wait: Duration) -> io::Result<Handoff> {
        let ready = self.dir.join(format!("ready-{version}"));
        let _ = fs::remove_file(&ready);
        // A binary just written can be busy for an instant when another thread forks
        let mut tries = 0;
        let child = loop {
            match Command::new(self.program())
                .env(READY_VARIABLE, &ready)
                .spawn()
            {
                Err(e) if cfg!(unix) && e.raw_os_error() == Some(26) && tries < 20 => {
                    tries += 1;
                    std::thread::sleep(Duration::from_millis(50));
                }
                spawned => break spawned?,
            }
        };
        Ok(Handoff {
            child,
            ready,
            deadline: Instant::now() + wait,
        })
    }

    /// Puts back the binary from before `version`, which never starts again.
    pub fn roll_back(&self, version: &str) -> io::Result<()> {
        let refused = self.refuse(version);
        match self.kind {
            Kind::File => put_in_place(&self.previous(), &self.exe, false)?,
            Kind::Bundle => {
                let aside = self.aside();
                if !aside.is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        "the previous launcher is gone",
                    ));
                }
                if self.exe.exists() {
                    fs::remove_dir_all(&self.exe)?;
                }
                fs::rename(&aside, &self.exe)?;
            }
        }
        refused
    }
}

/// The new launcher starting, watched by the old one.
#[derive(Debug)]
pub struct Handoff {
    child: Child,
    ready: PathBuf,
    deadline: Instant,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Waiting,
    /// The new launcher shows its window: the old one quits.
    Ready,
    /// It quit, or said nothing in time (it is stopped): the old one goes back.
    Failed(String),
}

impl Handoff {
    pub fn poll(&mut self, now: Instant) -> Outcome {
        if self.ready.is_file() {
            let _ = fs::remove_file(&self.ready);
            return Outcome::Ready;
        }
        match self.child.try_wait() {
            Ok(Some(status)) => Outcome::Failed(format!("it quit ({status})")),
            Err(e) => Outcome::Failed(e.to_string()),
            Ok(None) if now >= self.deadline => {
                let _ = self.child.kill();
                let _ = self.child.wait();
                Outcome::Failed("it did not start in time".into())
            }
            Ok(None) => Outcome::Waiting,
        }
    }

    #[cfg(test)]
    fn wait_exit(&mut self) {
        let _ = self.child.wait();
    }
}

/// The new launcher's side: says it is ready, once, if an old one waits for it.
pub fn signal_ready(ready: &Path) {
    let _ = fs::write(ready, VERSION);
}

/// Puts `new` in place of `target`. On Windows a running binary cannot be overwritten:
/// `self-replace` moves it aside first. Elsewhere, a copy beside it renamed over it, which a
/// running binary allows.
fn put_in_place(new: &Path, target: &Path, running: bool) -> io::Result<()> {
    #[cfg(windows)]
    if running {
        return self_replace::self_replace(new);
    }
    let _ = running;
    let mut beside = target.as_os_str().to_owned();
    beside.push(".new");
    let beside = PathBuf::from(beside);
    fs::copy(new, &beside)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&beside, fs::Permissions::from_mode(0o755))?;
    }
    fs::rename(&beside, target)
}

/// The platform of a bare launcher binary on macOS: never in the index, as only the `.app` is
/// published there. Such a launcher (a developer's) is offered no update, rather than an archive
/// it would take for a binary.
pub const MACOS_BARE_PLATFORM: &str = "macos-aarch64-binary";

/// `.<name>.<what>` in the folder of `path`: hidden in the Finder.
fn beside(path: &Path, what: &str) -> PathBuf {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{what}"))
}

/// Puts the `.app` of `archive` (a `.tar.gz` whose root is `<name>.app/`) in place of `app`:
/// unpacked beside it, then `app` renamed to `aside` and the new one renamed in its place. If the
/// second rename fails the old one is put back; nothing is ever left half replaced.
fn swap_bundle(archive: &Path, app: &Path, aside: &Path) -> Result<(), install::Error> {
    let staging = beside(app, "new");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;
    let result = (|| {
        install::unpack(archive, &staging)?;
        let new = bundle_root(&staging).ok_or_else(|| {
            install::Error::Io(io::Error::new(
                io::ErrorKind::InvalidData,
                "the archive holds no launcher .app",
            ))
        })?;
        install::clear_quarantine(&new);
        // An aside left by an update that never finished
        if aside.exists() {
            fs::remove_dir_all(aside)?;
        }
        fs::rename(app, aside)?;
        if let Err(e) = fs::rename(&new, app) {
            let _ = fs::rename(aside, app);
            return Err(e.into());
        }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&staging);
    result
}

/// The `.app` at the top of an unpacked archive, with its binary.
fn bundle_root(unpacked: &Path) -> Option<PathBuf> {
    fs::read_dir(unpacked)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            path.extension().is_some_and(|e| e == "app")
                && path
                    .join("Contents/MacOS")
                    .join(paths::BUNDLE_BINARY)
                    .is_file()
        })
}

fn writable(folder: &Path) -> bool {
    let probe = folder.join(format!(".rustcraft-launcher-{}", std::process::id()));
    let made = fs::File::create(&probe).is_ok();
    let _ = fs::remove_file(&probe);
    made
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use std::collections::BTreeMap;

    /// A key of the tests only, never the CI's.
    const TEST_SEED: &str = "b91844d853de63535e9739f79d2ea48c763b82e6d8817fdbf6e172a1525ba469";

    fn test_key() -> SigningKey {
        SigningKey::from_bytes(&hex::decode(TEST_SEED).unwrap().try_into().unwrap())
    }

    /// A launcher in a folder of its own: `exe` holds `old`, its version is `current`.
    fn updater(dir: &Path, current: &str) -> Updater {
        let exe = dir.join("bin").join("rustcraft-launcher");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, "old").unwrap();
        Updater {
            dir: dir.join("update"),
            exe,
            kind: Kind::File,
            misplaced: false,
            current: current.into(),
            platform: paths::platform_key().into(),
            key: test_key().verifying_key(),
        }
    }

    /// A launcher `version` holding `bytes`, in the folder `dir`, signed with `key`.
    fn published(dir: &Path, version: &str, bytes: &[u8], key: &SigningKey) -> LauncherEntry {
        published_for(dir, version, bytes, key, paths::platform_key())
    }

    /// The same, as the file of `platform` in the index.
    fn published_for(
        dir: &Path,
        version: &str,
        bytes: &[u8],
        key: &SigningKey,
        platform: &str,
    ) -> LauncherEntry {
        let path = dir.join(format!("published-{version}-{platform}"));
        fs::write(&path, bytes).unwrap();
        let sha256 = install::sha256_of(&path).unwrap();
        let signature = key.sign(&signed_message(version, platform, &sha256));
        LauncherEntry {
            version: version.into(),
            files: BTreeMap::from([(
                platform.to_string(),
                File {
                    url: path.to_string_lossy().into(),
                    size: bytes.len() as u64,
                    sha256,
                    signature: Some(hex::encode(signature.to_bytes())),
                    encoding: Default::default(),
                    stored_size: None,
                },
            )]),
        }
    }

    fn index_with(entry: LauncherEntry) -> Index {
        Index {
            launcher: Some(entry),
            ..Default::default()
        }
    }

    #[test]
    fn a_bare_launcher_and_an_appimage_each_take_their_own_file_of_the_index() {
        let dir = tempfile::tempdir().unwrap();
        let key = test_key();
        let mut entry = published(dir.path(), "0.3", b"bare", &key);
        let image = published_for(dir.path(), "0.3", b"image", &key, paths::APPIMAGE_PLATFORM);
        entry.files.extend(image.files);
        // An index with the AppImage reads as before: the old launchers ignore a key they do
        // not know
        let text = serde_json::to_string(&index_with(entry)).unwrap();
        let index = Index::parse(&text).unwrap();
        let progress = Progress::default();

        let bare = updater(dir.path(), "0.2");
        let offered = bare.offered(&index).unwrap();
        bare.install(&bare.prepare(offered, &progress).unwrap())
            .unwrap();
        assert_eq!(fs::read(&bare.exe).unwrap(), b"bare");

        let appimage = Updater {
            exe: dir.path().join("rustcraft_launcher.AppImage"),
            platform: paths::APPIMAGE_PLATFORM.into(),
            ..updater(dir.path(), "0.2")
        };
        fs::write(&appimage.exe, "old image").unwrap();
        let offered = appimage.offered(&index).unwrap();
        appimage
            .install(&appimage.prepare(offered, &progress).unwrap())
            .unwrap();
        assert_eq!(fs::read(&appimage.exe).unwrap(), b"image");
        assert_eq!(fs::read(appimage.previous()).unwrap(), b"old image");
        appimage.roll_back("0.3").unwrap();
        assert_eq!(fs::read(&appimage.exe).unwrap(), b"old image");

        // Without an AppImage in the index, an AppImage is offered nothing, not the bare binary
        let only_bare = index_with(published(dir.path(), "0.4", b"bare", &key));
        assert!(appimage.offered(&only_bare).is_none());
    }

    #[test]
    fn a_binary_signed_as_the_bare_launcher_is_refused_as_the_appimage() {
        let dir = tempfile::tempdir().unwrap();
        let mut entry = published(dir.path(), "0.3", b"bare", &test_key());
        let bare = entry.files.remove(paths::platform_key()).unwrap();
        entry.files.insert(paths::APPIMAGE_PLATFORM.into(), bare);
        let appimage = Updater {
            platform: paths::APPIMAGE_PLATFORM.into(),
            ..updater(dir.path(), "0.2")
        };
        assert!(matches!(
            appimage.prepare(&entry, &Progress::default()),
            Err(install::Error::Signature)
        ));
    }

    #[test]
    fn the_new_numbers_order_after_the_old_and_by_value() {
        // The launchers installed say 0.1.0: they must see 0.2
        assert_eq!(compare_versions("0.2", "0.1.0"), Ordering::Greater);
        assert_eq!(compare_versions("0.10", "0.9"), Ordering::Greater);
        assert_eq!(compare_versions("0.3", "0.3"), Ordering::Equal);
    }

    #[test]
    fn only_a_newer_launcher_is_offered_and_never_to_a_developer_build() {
        let dir = tempfile::tempdir().unwrap();
        let entry = published(dir.path(), "0.3", b"new", &test_key());
        let index = index_with(entry);
        assert!(updater(dir.path(), "0.2").offered(&index).is_some());
        assert!(updater(dir.path(), "0.3").offered(&index).is_none());
        assert!(updater(dir.path(), "0.10").offered(&index).is_none());
        assert!(updater(dir.path(), "0.2-dev").offered(&index).is_none());
        assert!(!updater(dir.path(), "0.2-dev").can_replace());
    }

    #[test]
    fn a_refused_version_is_not_offered_again_but_a_newer_one_is() {
        let dir = tempfile::tempdir().unwrap();
        let updater = updater(dir.path(), "0.2");
        updater.refuse("0.3").unwrap();
        let key = test_key();
        assert!(updater
            .offered(&index_with(published(dir.path(), "0.3", b"new", &key)))
            .is_none());
        assert!(updater
            .offered(&index_with(published(dir.path(), "0.4", b"newer", &key)))
            .is_some());
    }

    #[test]
    fn a_launcher_signed_by_another_key_or_for_another_version_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let updater = updater(dir.path(), "0.2");
        let progress = Progress::default();
        let stranger = SigningKey::from_bytes(&[7; 32]);
        let forged = published(dir.path(), "0.3", b"evil", &stranger);
        assert!(matches!(
            updater.prepare(&forged, &progress),
            Err(install::Error::Signature)
        ));
        // A signed 0.3 offered as 0.4
        let mut renamed = published(dir.path(), "0.3", b"new", &test_key());
        renamed.version = "0.4".into();
        assert!(updater.prepare(&renamed, &progress).is_err());
        // Without a signature at all
        let mut unsigned = published(dir.path(), "0.3", b"new", &test_key());
        unsigned.files.values_mut().for_each(|f| f.signature = None);
        assert!(updater.prepare(&unsigned, &progress).is_err());
        assert!(updater.prepared().is_none());
        assert_eq!(fs::read(&updater.exe).unwrap(), b"old");
    }

    #[test]
    fn the_signatures_of_openssl_are_read() {
        // Made as the CI signs (openssl pkeyutl -rawin) with the test key, over
        // version 0.3, linux-x86_64 and a SHA-256 of "ab" * 32
        let signature = "91b390b6dc07b9f766a9d58254af3e4c3d7d92e3864f1b6c37802f44bc7a7e3b909f2ce016ef7b071f5da098fb2ea843bc2cea77277780e2eac58daaa1caa908";
        let file = File {
            url: String::new(),
            size: 0,
            sha256: "ab".repeat(32),
            signature: Some(signature.into()),
            encoding: Default::default(),
            stored_size: None,
        };
        let key = key_from_hex("6eb79cb8b1304f922fbf15d2062f7e72c87eef0d01c23e445d8e65a63f49eae2")
            .unwrap();
        assert_eq!(key, test_key().verifying_key());
        assert!(signature_holds(&key, "0.3", "linux-x86_64", &file));
        assert!(!signature_holds(&key, "0.3", "windows-x86_64", &file));
        // The launcher's own key is a valid one
        public_key();
    }

    #[test]
    fn a_manifest_signed_before_the_crypto_crates_moved_still_holds() {
        // Made with ed25519-dalek 2 and sha2 0.10 from the seed [42; 32], over the manifest
        // `launcher.json` whose bytes are `{"builds":[]}`
        let signature = "53f66ae7df6eafc735668568e63aa4f7a01fd4aa73eab94f849c293229fe6f1245ecf39a201d199b7eb002981bd1f92419ab6b3fde72b33bae6b3508de893406";
        let key = key_from_hex("197f6b23e16c8532c6abc838facd5ea789be0c76b2920334039bfa8b3d368d61")
            .unwrap();
        assert_eq!(key, SigningKey::from_bytes(&[42; 32]).verifying_key());
        let bytes = br#"{"builds":[]}"#;
        assert!(manifest_holds(&key, "launcher.json", bytes, signature));
        assert!(!manifest_holds(&key, "launcher.json", b"{}", signature));
        assert_eq!(
            hex::encode(
                SigningKey::from_bytes(&[42; 32])
                    .sign(&manifest_message("launcher.json", bytes))
                    .to_bytes()
            ),
            signature
        );
    }

    #[test]
    fn a_prepared_launcher_is_put_in_place_at_the_next_start_without_downloading_again() {
        let dir = tempfile::tempdir().unwrap();
        let updater = updater(dir.path(), "0.2");
        let entry = published(dir.path(), "0.3", b"new", &test_key());
        updater.prepare(&entry, &Progress::default()).unwrap();
        // The published file is gone: the next start does not need it
        fs::remove_file(&entry.files.values().next().unwrap().url).unwrap();
        let prepared = updater.prepared().expect("prepared for the next start");
        updater.install(&prepared).unwrap();
        assert_eq!(fs::read(&updater.exe).unwrap(), b"new");
        assert_eq!(fs::read(updater.previous()).unwrap(), b"old");
        assert!(updater.prepared().is_none());
    }

    #[test]
    fn a_prepared_launcher_changed_on_disk_is_not_put_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let updater = updater(dir.path(), "0.2");
        let entry = published(dir.path(), "0.3", b"new", &test_key());
        let prepared = updater.prepare(&entry, &Progress::default()).unwrap();
        fs::write(updater.binary("0.3"), "tampered").unwrap();
        assert!(updater.install(&prepared).is_err());
        assert_eq!(fs::read(&updater.exe).unwrap(), b"old");
        // Nor is one prepared for a version this launcher already has
        let updater = Updater {
            current: "0.3".into(),
            ..updater
        };
        updater.prepare(&entry, &Progress::default()).unwrap();
        assert!(updater.prepared().is_none());
    }

    /// A launcher that is a script: `body` runs in place of its window.
    #[cfg(unix)]
    fn script(body: &str) -> Vec<u8> {
        format!("#!/bin/sh\n{body}\n").into_bytes()
    }

    #[cfg(unix)]
    fn updated_to(dir: &Path, body: &str) -> Updater {
        let updater = updater(dir, "0.2");
        let entry = published(dir, "0.3", &script(body), &test_key());
        let prepared = updater.prepare(&entry, &Progress::default()).unwrap();
        updater.install(&prepared).unwrap();
        updater
    }

    #[cfg(unix)]
    #[test]
    fn a_new_launcher_that_says_it_is_ready_takes_over() {
        let dir = tempfile::tempdir().unwrap();
        let updater = updated_to(dir.path(), r#"echo ready > "$RUSTCRAFT_LAUNCHER_READY""#);
        let mut handoff = updater.start("0.3", HANDOFF_WAIT).unwrap();
        handoff.wait_exit();
        assert_eq!(handoff.poll(Instant::now()), Outcome::Ready);
        assert!(updater.refused().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_new_launcher_that_quits_before_it_is_ready_is_rolled_back_and_refused() {
        let dir = tempfile::tempdir().unwrap();
        let updater = updated_to(dir.path(), "exit 3");
        let mut handoff = updater.start("0.3", HANDOFF_WAIT).unwrap();
        handoff.wait_exit();
        assert!(matches!(handoff.poll(Instant::now()), Outcome::Failed(_)));
        updater.roll_back("0.3").unwrap();
        assert_eq!(fs::read(&updater.exe).unwrap(), b"old");
        assert!(updater
            .offered(&index_with(published(dir.path(), "0.3", b"x", &test_key())))
            .is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_new_launcher_silent_past_the_wait_is_stopped_and_rolled_back() {
        let dir = tempfile::tempdir().unwrap();
        let updater = updated_to(dir.path(), "exec sleep 600");
        let mut handoff = updater.start("0.3", HANDOFF_WAIT).unwrap();
        // Still waiting before the end of the wait; at its end, stopped
        assert_eq!(handoff.poll(Instant::now()), Outcome::Waiting);
        let late = Instant::now() + HANDOFF_WAIT;
        assert!(matches!(handoff.poll(late), Outcome::Failed(_)));
        assert!(handoff.child.try_wait().unwrap().is_some());
        updater.roll_back("0.3").unwrap();
        assert_eq!(fs::read(&updater.exe).unwrap(), b"old");
    }

    /// A `.tar.gz` of a launcher's `.app` as the CI publishes it: `<name>.app/` at its root, the
    /// binary `binary` (executable) and a file `marker` of its own in `Contents/Resources`.
    fn app_archive(binary: &[u8], marker: &str) -> Vec<u8> {
        let encoder = flate2::write::GzEncoder::new(Vec::new(), Default::default());
        let mut tar = tar::Builder::new(encoder);
        let mut add = |name: &str, body: &[u8], mode| {
            let mut header = tar::Header::new_gnu();
            header.set_size(body.len() as u64);
            header.set_mode(mode);
            header.set_cksum();
            tar.append_data(&mut header, name, body).unwrap();
        };
        let root = "rustcraft launcher.app/Contents";
        add(&format!("{root}/MacOS/rustcraft-launcher"), binary, 0o755);
        add(&format!("{root}/Info.plist"), b"plist", 0o644);
        add(&format!("{root}/Resources/{marker}"), b"", 0o644);
        tar.into_inner().unwrap().finish().unwrap()
    }

    /// A launcher that runs from `Applications/rustcraft launcher.app`, which holds `old.txt`.
    fn bundle_updater(dir: &Path, current: &str) -> Updater {
        let app = dir.join("Applications/rustcraft launcher.app");
        let contents = app.join("Contents");
        fs::create_dir_all(contents.join("MacOS")).unwrap();
        fs::create_dir_all(contents.join("Resources")).unwrap();
        fs::write(contents.join("MacOS/rustcraft-launcher"), "old").unwrap();
        fs::write(contents.join("Resources/old.txt"), "").unwrap();
        Updater {
            exe: app,
            kind: Kind::Bundle,
            platform: paths::MACOS_PLATFORM.into(),
            ..updater(dir, current)
        }
    }

    fn bundle_binary(updater: &Updater) -> Vec<u8> {
        fs::read(updater.program()).unwrap()
    }

    /// What `Applications/` holds, hidden files included.
    fn applications(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir.join("Applications"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_macos_app_is_replaced_whole_and_put_back_whole_when_the_new_one_fails() {
        let dir = tempfile::tempdir().unwrap();
        let updater = bundle_updater(dir.path(), "0.2");
        let archive = app_archive(b"new", "new.txt");
        let entry = published_for(
            dir.path(),
            "0.3",
            &archive,
            &test_key(),
            paths::MACOS_PLATFORM,
        );
        let index = index_with(entry);
        let offered = updater
            .offered(&index)
            .expect("the .app is offered its archive");
        let prepared = updater.prepare(offered, &Progress::default()).unwrap();
        updater.install(&prepared).unwrap();
        // The whole bundle is the new one: no file of the old one stays in it
        assert_eq!(bundle_binary(&updater), b"new");
        assert!(updater.exe.join("Contents/Resources/new.txt").is_file());
        assert!(!updater.exe.join("Contents/Resources/old.txt").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(updater.program())
                .unwrap()
                .permissions()
                .mode();
            assert_ne!(mode & 0o111, 0, "the new launcher lost its execute bits");
        }
        // The binary was never put in place of the .app, nor the .app of the binary
        assert!(updater.exe.is_dir());

        updater.roll_back("0.3").unwrap();
        assert_eq!(bundle_binary(&updater), b"old");
        assert!(updater.exe.join("Contents/Resources/old.txt").is_file());
        assert!(!updater.exe.join("Contents/Resources/new.txt").exists());
        assert_eq!(applications(dir.path()), ["rustcraft launcher.app"]);
        assert!(updater.offered(&index).is_none(), "0.3 is refused now");
    }

    #[cfg(unix)]
    #[test]
    fn a_new_macos_app_that_is_ready_takes_over_and_leaves_no_old_app_behind() {
        let dir = tempfile::tempdir().unwrap();
        let updater = bundle_updater(dir.path(), "0.2");
        let body = script(r#"echo ready > "$RUSTCRAFT_LAUNCHER_READY""#);
        let archive = app_archive(&body, "new.txt");
        let entry = published_for(
            dir.path(),
            "0.3",
            &archive,
            &test_key(),
            paths::MACOS_PLATFORM,
        );
        let prepared = updater.prepare(&entry, &Progress::default()).unwrap();
        updater.install(&prepared).unwrap();
        // The binary inside the new .app is what starts
        let mut handoff = updater.start("0.3", HANDOFF_WAIT).unwrap();
        handoff.wait_exit();
        assert_eq!(handoff.poll(Instant::now()), Outcome::Ready);
        updater.settle();
        assert_eq!(applications(dir.path()), ["rustcraft launcher.app"]);
        assert!(updater.prepared().is_none());
    }

    #[test]
    fn an_archive_without_an_app_leaves_the_running_app_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let updater = bundle_updater(dir.path(), "0.2");
        // The bare binary signed as the .app: a valid signature, but no bundle in it
        let entry = published_for(
            dir.path(),
            "0.3",
            &game_like_archive(),
            &test_key(),
            paths::MACOS_PLATFORM,
        );
        let prepared = updater.prepare(&entry, &Progress::default()).unwrap();
        assert!(updater.install(&prepared).is_err());
        assert_eq!(bundle_binary(&updater), b"old");
        assert!(updater.exe.join("Contents/Resources/old.txt").is_file());
        assert_eq!(applications(dir.path()), ["rustcraft launcher.app"]);
    }

    /// A `.tar.gz` that holds files but no `.app`.
    fn game_like_archive() -> Vec<u8> {
        let encoder = flate2::write::GzEncoder::new(Vec::new(), Default::default());
        let mut tar = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.set_size(3);
        header.set_mode(0o755);
        header.set_cksum();
        tar.append_data(&mut header, "bin/rustcraft", &b"bin"[..])
            .unwrap();
        tar.into_inner().unwrap().finish().unwrap()
    }

    #[test]
    fn a_misplaced_app_or_a_bare_binary_on_macos_never_replaces_itself() {
        let dir = tempfile::tempdir().unwrap();
        let archive = app_archive(b"new", "new.txt");
        let index = index_with(published_for(
            dir.path(),
            "0.3",
            &archive,
            &test_key(),
            paths::MACOS_PLATFORM,
        ));
        let translocated = Updater {
            misplaced: true,
            ..bundle_updater(dir.path(), "0.2")
        };
        assert!(!translocated.can_replace());
        // A bare binary would take the .app's archive for a binary: it is offered nothing
        let bare = Updater {
            platform: MACOS_BARE_PLATFORM.into(),
            ..updater(dir.path(), "0.2")
        };
        assert!(bare.offered(&index).is_none());
    }

    #[test]
    fn a_manifest_signature_never_passes_for_a_launcher_or_another_manifest() {
        let key = test_key();
        let bytes = b"{\"schema\":1}";
        let signature = hex::encode(
            key.sign(&manifest_message("channels/nightly.json", bytes))
                .to_bytes(),
        );
        let public = key.verifying_key();
        assert!(manifest_holds(
            &public,
            "channels/nightly.json",
            bytes,
            &signature
        ));
        assert!(!manifest_holds(
            &public,
            "channels/stable.json",
            bytes,
            &signature
        ));
        assert!(!manifest_holds(
            &public,
            "channels/nightly.json",
            b"{}",
            &signature
        ));
        let file = File {
            url: String::new(),
            size: bytes.len() as u64,
            sha256: hex::encode(<sha2::Sha256 as sha2::Digest>::digest(bytes)),
            signature: Some(signature),
            encoding: Default::default(),
            stored_size: None,
        };
        assert!(!signature_holds(
            &public,
            "channels/nightly.json",
            "x",
            &file
        ));
    }
}
