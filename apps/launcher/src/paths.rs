//! Where the launcher keeps what it installs, and where the game keeps its saves.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// Overrides the launcher's folder: the tests and a portable install use it.
pub const HOME_VARIABLE: &str = "RUSTCRAFT_LAUNCHER_HOME";

/// The systems the launcher knows: what decides its folders and the builds it takes. A function
/// that depends on it takes one, so that the tests check every system on any machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Linux,
    Windows,
    Mac,
}

impl Os {
    /// The system this launcher was built for.
    pub const CURRENT: Os = if cfg!(windows) {
        Os::Windows
    } else if cfg!(target_os = "macos") {
        Os::Mac
    } else {
        Os::Linux
    };
}

/// The key of macOS in the index: Apple silicon only. In `launcher.files`, the file is the
/// launcher's `.app` in a `.tar.gz` (`rustcraft-launcher-macos-aarch64.app.tar.gz`).
pub const MACOS_PLATFORM: &str = "macos-aarch64";

/// The builds of the CI this launcher can run: an archive is published for each.
pub fn platform_key() -> &'static str {
    platform_key_for(Os::CURRENT)
}

fn platform_key_for(os: Os) -> &'static str {
    match os {
        Os::Linux => "linux-x86_64",
        Os::Windows => "windows-x86_64",
        Os::Mac => MACOS_PLATFORM,
    }
}

/// The key of the launcher's own file in the index when it runs from an AppImage: the AppImage is
/// published and signed apart from the bare binary of `linux-x86_64`, and replaces itself whole.
pub const APPIMAGE_PLATFORM: &str = "linux-x86_64-appimage";

/// The AppImage this launcher runs from, when it does: `$APPIMAGE`, which the AppImage's runtime
/// sets, if the running binary is inside its mount (`$APPDIR`). A bare launcher started from a
/// program that runs in an AppImage inherits the two variables, but runs from elsewhere.
pub fn appimage() -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    appimage_with(|name| std::env::var_os(name), &exe)
}

fn appimage_with(env: impl Fn(&str) -> Option<OsString>, exe: &Path) -> Option<PathBuf> {
    let var = |key: &str| env(key).filter(|v| !v.is_empty()).map(PathBuf::from);
    let (image, mount) = (var("APPIMAGE")?, var("APPDIR")?);
    (image.is_absolute() && image.is_file() && exe.starts_with(&mount)).then_some(image)
}

/// The name of the launcher's binary inside its `.app`: `Contents/MacOS/rustcraft-launcher`.
pub const BUNDLE_BINARY: &str = "rustcraft-launcher";

/// The `.app` this launcher runs from, on macOS: the bundle around `Contents/MacOS/<binary>`. A
/// bare binary (a developer's build) has none.
pub fn app_bundle() -> Option<PathBuf> {
    if Os::CURRENT != Os::Mac {
        return None;
    }
    bundle_of(&std::env::current_exe().ok()?)
}

/// The `<X>.app` of a binary at `<X>.app/Contents/MacOS/<binary>`.
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    let is_app = app
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("app"));
    (macos.file_name()? == "MacOS" && contents.file_name()? == "Contents" && is_app)
        .then(|| app.to_path_buf())
}

/// Whether macOS runs the `.app` from a place that is not its home: a copy App Translocation
/// made at a random read-only path (an app opened from Downloads under quarantine), or the disk
/// image it came in (`/Volumes/...`, read-only). The launcher cannot update itself there, and
/// asks to be dragged into Applications. A `.app` kept on an external disk it can write is at home.
pub fn misplaced_bundle(app: &Path, folder_writable: bool) -> bool {
    let translocated = app
        .components()
        .any(|part| part.as_os_str() == "AppTranslocation");
    translocated || (app.starts_with("/Volumes") && !folder_writable)
}

/// Keeps the descriptors this process inherited from the processes it starts (close on exec).
///
/// The AppImage's runtime keeps its mount while a pipe it gave the launcher is open somewhere: a new
/// AppImage the launcher starts when it updates itself, or a game, would inherit it and keep the
/// mount of the old AppImage (deleted once replaced) and its runtime alive as long as they run,
/// one more at each update. The launcher's own descriptors are opened close on exec already.
#[cfg(target_os = "linux")]
pub fn keep_inherited_descriptors() {
    let Ok(entries) = std::fs::read_dir("/proc/self/fd") else {
        return;
    };
    let inherited: Vec<i32> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .filter(|fd| *fd > 2)
        .collect();
    for fd in inherited {
        // SAFETY: fcntl on a number that may not be an open descriptor (that of the folder read
        // above, closed since) only fails
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFD);
            if flags >= 0 {
                libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
            }
        }
    }
}

/// The launcher's own folder: `~/.local/share/rustcraft-launcher` on Linux,
/// `%APPDATA%\rustcraft-launcher` on Windows, `~/Library/Application Support/rustcraft-launcher`
/// on macOS.
pub fn launcher_home() -> PathBuf {
    home_with(
        |name| std::env::var_os(name),
        Os::CURRENT,
        "rustcraft-launcher",
    )
}

/// The folder the game uses when it is given none (`crates/rc_core/src/paths.rs`): Stable's, so
/// that a player who had the game before the launcher keeps worlds and settings.
pub fn default_game_folder() -> PathBuf {
    home_with(|name| std::env::var_os(name), Os::CURRENT, "rustcraft")
}

fn home_with(env: impl Fn(&str) -> Option<OsString>, os: Os, name: &str) -> PathBuf {
    let var = |key: &str| {
        env(key)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    if name == "rustcraft-launcher" {
        if let Some(home) = var(HOME_VARIABLE) {
            return home;
        }
    }
    let base = match os {
        Os::Windows => var("APPDATA"),
        // Not XDG_DATA_HOME, which the game does not read on macOS either
        Os::Mac => var("HOME").map(|home| home.join("Library/Application Support")),
        Os::Linux => {
            var("XDG_DATA_HOME").or_else(|| var("HOME").map(|home| home.join(".local/share")))
        }
    };
    base.unwrap_or_default().join(name)
}

/// The folders under the launcher's home.
#[derive(Clone, Debug)]
pub struct Layout {
    pub home: PathBuf,
}

impl Layout {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }

    pub fn config(&self) -> PathBuf {
        self.home.join("launcher.json")
    }
    /// One folder per installed version, the archive unpacked.
    pub fn versions(&self) -> PathBuf {
        self.home.join("versions")
    }
    pub fn version(&self, version: &str) -> PathBuf {
        self.versions().join(version)
    }
    /// Archives being downloaded, kept between two starts to resume them.
    pub fn downloads(&self) -> PathBuf {
        self.home.join("downloads")
    }
    /// The game folders of the installations that have their own.
    pub fn profile(&self, id: &str) -> PathBuf {
        self.home.join("profiles").join(id)
    }
    /// The settings every installation shares (account, keys, video, sound...).
    pub fn shared(&self) -> PathBuf {
        self.home.join("shared")
    }
    pub fn logs(&self) -> PathBuf {
        self.home.join("logs")
    }
    pub fn backups(&self) -> PathBuf {
        self.home.join("backups")
    }
    pub fn cache(&self) -> PathBuf {
        self.home.join("cache")
    }
    /// The files of the versions installed from the Forge, each once, by the SHA-256 of its
    /// content: what every version shares is downloaded and kept once.
    pub fn blobs(&self) -> PathBuf {
        self.home.join("blobs")
    }
}

/// The game's binary in an unpacked archive.
pub fn game_binary(install: &Path) -> PathBuf {
    install.join("bin").join(if cfg!(windows) {
        "rustcraft.exe"
    } else {
        "rustcraft"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(vars: &[(&str, &str)], name: &str) -> PathBuf {
        with_on(Os::Linux, vars, name)
    }

    fn with_on(os: Os, vars: &[(&str, &str)], name: &str) -> PathBuf {
        home_with(
            |key| {
                vars.iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| OsString::from(v))
            },
            os,
            name,
        )
    }

    #[test]
    fn the_override_moves_the_launcher_but_not_the_game() {
        let vars = [
            (HOME_VARIABLE, "/portable"),
            ("HOME", "/home/a"),
            ("APPDATA", "C:/a"),
        ];
        assert_eq!(
            with(&vars, "rustcraft-launcher"),
            PathBuf::from("/portable")
        );
        assert_ne!(with(&vars, "rustcraft"), PathBuf::from("/portable"));
    }

    #[test]
    fn only_a_launcher_inside_the_mount_of_its_appimage_takes_it_for_itself() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("rustcraft.AppImage");
        std::fs::write(&image, "image").unwrap();
        let mount = dir.path().join(".mount_rustcr");
        let vars = |image: &Path| {
            let image = image.to_string_lossy().into_owned();
            let mount = mount.to_string_lossy().into_owned();
            move |key: &str| match key {
                "APPIMAGE" => Some(OsString::from(&image)),
                "APPDIR" => Some(OsString::from(&mount)),
                _ => None,
            }
        };
        let inside = mount.join("usr/bin/rustcraft-launcher");
        assert_eq!(appimage_with(vars(&image), &inside), Some(image.clone()));
        // A bare launcher that inherited the variables of an AppImage
        let bare = dir.path().join("rustcraft-launcher");
        assert_eq!(appimage_with(vars(&image), &bare), None);
        // An AppImage gone, or no AppImage at all
        assert_eq!(appimage_with(vars(&dir.path().join("gone")), &inside), None);
        assert_eq!(appimage_with(|_| None, &inside), None);
    }

    #[test]
    fn the_game_folder_is_the_games_own_default() {
        let vars = [("HOME", "/home/a")];
        assert_eq!(
            with(&vars, "rustcraft"),
            PathBuf::from("/home/a/.local/share/rustcraft")
        );
        let vars = [("HOME", "/home/a"), ("XDG_DATA_HOME", "/data")];
        assert_eq!(with(&vars, "rustcraft"), PathBuf::from("/data/rustcraft"));
    }

    #[test]
    fn on_macos_both_folders_are_in_application_support_whatever_xdg_says() {
        let vars = [("HOME", "/Users/a"), ("XDG_DATA_HOME", "/data")];
        let support = PathBuf::from("/Users/a/Library/Application Support");
        assert_eq!(
            with_on(Os::Mac, &vars, "rustcraft"),
            support.join("rustcraft")
        );
        assert_eq!(
            with_on(Os::Mac, &vars, "rustcraft-launcher"),
            support.join("rustcraft-launcher")
        );
        // The override still moves the launcher there
        let vars = [(HOME_VARIABLE, "/portable"), ("HOME", "/Users/a")];
        assert_eq!(
            with_on(Os::Mac, &vars, "rustcraft-launcher"),
            PathBuf::from("/portable")
        );
    }

    #[test]
    fn each_system_takes_its_own_build_of_the_index() {
        let keys = [Os::Linux, Os::Windows, Os::Mac].map(platform_key_for);
        assert_eq!(platform_key_for(Os::Mac), MACOS_PLATFORM);
        assert!(keys.iter().all(|k| *k != APPIMAGE_PLATFORM));
        assert!(keys[0] != keys[1] && keys[1] != keys[2] && keys[0] != keys[2]);
    }

    #[test]
    fn only_a_binary_in_contents_macos_of_an_app_has_a_bundle() {
        let app = Path::new("/Applications/rustcraft launcher.app");
        let exe = app.join("Contents/MacOS").join(BUNDLE_BINARY);
        assert_eq!(bundle_of(&exe), Some(app.to_path_buf()));
        assert_eq!(
            bundle_of(Path::new("/usr/local/bin/rustcraft-launcher")),
            None
        );
        // A folder named like a bundle's, but not in an .app
        assert_eq!(
            bundle_of(Path::new("/Users/a/Contents/MacOS/rustcraft-launcher")),
            None
        );
        assert_eq!(bundle_of(Path::new("rustcraft-launcher")), None);
    }

    #[test]
    fn a_translocated_app_or_one_run_from_its_disk_image_is_misplaced() {
        let translocated = Path::new(
            "/private/var/folders/x1/abc/T/AppTranslocation/1F2E/d/rustcraft launcher.app",
        );
        assert!(misplaced_bundle(translocated, false));
        assert!(misplaced_bundle(translocated, true));
        let image = Path::new("/Volumes/rustcraft launcher/rustcraft launcher.app");
        assert!(misplaced_bundle(image, false));
        // On an external disk the player writes to, it updates itself
        assert!(!misplaced_bundle(image, true));
        let home = Path::new("/Applications/rustcraft launcher.app");
        assert!(!misplaced_bundle(home, true));
        assert!(!misplaced_bundle(
            Path::new("/Users/a/Applications/rustcraft launcher.app"),
            true
        ));
    }
}
