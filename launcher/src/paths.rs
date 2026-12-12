//! Where the launcher keeps what it installs, and where the game keeps its saves.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// Overrides the launcher's folder: the tests and a portable install use it.
pub const HOME_VARIABLE: &str = "RUSTCRAFT_LAUNCHER_HOME";

/// The builds of the CI this launcher can run: an archive is published for each.
pub fn platform_key() -> &'static str {
    if cfg!(windows) {
        "windows-x86_64"
    } else {
        "linux-x86_64"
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
/// `%APPDATA%\rustcraft-launcher` on Windows.
pub fn launcher_home() -> PathBuf {
    home_with(|name| std::env::var_os(name), "rustcraft-launcher")
}

/// The folder the game uses when it is given none: Stable's, so that a player who had the game
/// before the launcher keeps worlds and settings.
pub fn default_game_folder() -> PathBuf {
    home_with(|name| std::env::var_os(name), "rustcraft")
}

fn home_with(env: impl Fn(&str) -> Option<OsString>, name: &str) -> PathBuf {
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
    let base = if cfg!(windows) {
        var("APPDATA")
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|home| home.join(".local/share")))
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
        home_with(
            |key| {
                vars.iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| OsString::from(v))
            },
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
        let image = dir.path().join("Rustcraft.AppImage");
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

    #[cfg(not(windows))]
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
}
