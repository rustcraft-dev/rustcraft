//! The launcher's own updates: a newer launcher of the index is downloaded, checked (SHA-256 and
//! ed25519 signature), put in place of the running binary, and started; the running one quits
//! once the new one says it is ready, or puts itself back and refuses that version. A launcher
//! that runs from an AppImage takes the AppImage of the index and replaces its own AppImage.
//!
//! The files, in `update/` of the launcher's folder:
//!
//! - `rustcraft-launcher-<version>` and `prepared.json`: a launcher downloaded and checked while
//!   the launcher ran, put in place at the next start after a second check;
//! - `previous`: the binary before the last update, put back if the new one does not start;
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
/// secret `LAUNCHER_SIGNING_KEY` of the repository; `tools/dev/nightly_release.py` reads this line
/// to check that the two go together.
pub const PUBLIC_KEY_HEX: &str = "a595cd80cfdd30d5a37dcc005fd80afafe7fe7bc4b219bb831ca3f98f383e6c4";

/// Another public key, set when the launcher is built, for a test of the update from end to end
/// with a key of one's own (`launcher/README.md`). Read at build time only: nothing on a player's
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

/// What the CI signs for a binary (`signed_message` of `tools/dev/nightly_release.py`): its
/// version, its system and its SHA-256, so that a signed binary cannot be offered as another
/// version or for another system.
pub fn signed_message(version: &str, platform: &str, sha256: &str) -> Vec<u8> {
    format!(
        "rustcraft-launcher\n{version}\n{platform}\n{}\n",
        sha256.to_lowercase()
    )
    .into_bytes()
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
    /// changes. In an AppImage, the AppImage itself, never the binary of its read-only mount.
    pub exe: PathBuf,
    pub current: String,
    /// The key of `exe`'s kind in the index's `launcher.files`, and the system its signature names:
    /// `paths::platform_key()`, or `paths::APPIMAGE_PLATFORM` in an AppImage.
    pub platform: String,
    key: VerifyingKey,
}

impl Updater {
    pub fn new(layout: &Layout) -> Self {
        let (exe, platform) = match paths::appimage() {
            Some(image) => (image, paths::APPIMAGE_PLATFORM),
            None => (
                std::env::current_exe().unwrap_or_default(),
                paths::platform_key(),
            ),
        };
        Self {
            dir: layout.home.join("update"),
            exe,
            current: VERSION.to_string(),
            platform: platform.to_string(),
            key: public_key(),
        }
    }

    /// Whether this launcher can replace itself: an official build in a folder it can write (not
    /// Program Files or `/usr/bin`, where only the button to download it is offered).
    pub fn can_replace(&self) -> bool {
        !is_dev(&self.current) && self.exe.parent().is_some_and(writable)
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

    fn binary(&self, version: &str) -> PathBuf {
        self.dir.join(format!(
            "rustcraft-launcher-{version}{}",
            std::env::consts::EXE_SUFFIX
        ))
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
        fs::copy(&self.exe, self.previous())?;
        put_in_place(&binary, &self.exe, true)?;
        self.forget_prepared();
        Ok(())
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
            match Command::new(&self.exe).env(READY_VARIABLE, &ready).spawn() {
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
        put_in_place(&self.previous(), &self.exe, false)?;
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
            exe: dir.path().join("Rustcraft_Launcher.AppImage"),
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
        // Made by tools/dev/nightly_release.py (openssl pkeyutl -rawin) with the test key, over
        // version 0.3, linux-x86_64 and a SHA-256 of "ab" * 32
        let signature = "91b390b6dc07b9f766a9d58254af3e4c3d7d92e3864f1b6c37802f44bc7a7e3b909f2ce016ef7b071f5da098fb2ea843bc2cea77277780e2eac58daaa1caa908";
        let file = File {
            url: String::new(),
            size: 0,
            sha256: "ab".repeat(32),
            signature: Some(signature.into()),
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
}
