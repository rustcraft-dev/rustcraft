//! Runs an installed build on an installation's game folder, and watches it.

use std::{
    ffi::{OsStr, OsString},
    fs,
    io::{self, BufRead, BufReader, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
};

use uuid::Uuid;

use crate::{
    index::Launch,
    paths::{self, Layout},
};

/// The files of the game folder every installation shares when the setting is on: account,
/// keys, video, sound, skin, telemetry's consent and the list of servers. Worlds stay apart.
pub const SHARED_FILES: [&str; 10] = [
    "account.ron",
    "video.ron",
    "interface.ron",
    "keybindings.ron",
    "audio.ron",
    "player.ron",
    "skin.ron",
    "servers.ron",
    "key_names.ron",
    rc_telemetry::consent::FILE,
];

/// How a game ended.
#[derive(Clone, Debug)]
pub struct Exit {
    pub success: bool,
    /// The exit code, `None` when a signal killed it.
    pub code: Option<i32>,
    pub log: PathBuf,
    pub seconds: u64,
    /// The name the game gave its run in its telemetry.
    pub run: Uuid,
}

/// A game that runs: `finished` receives its end once.
pub struct Running {
    pub finished: mpsc::Receiver<Exit>,
}

/// What a game is started with: the program, its arguments, and the variables of the
/// launcher's environment it must not inherit.
#[derive(Debug, PartialEq)]
pub struct Plan {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub env_removed: Vec<OsString>,
    /// The directory it runs in: the version's folder, or the game folder for an older version
    /// that keeps its files in the directory it runs in.
    pub current_dir: PathBuf,
    /// The folders of the version (`data/`...) that such a version looks for in the directory
    /// it runs in: linked (else copied) into the game folder before it starts.
    pub beside: Vec<PathBuf>,
    /// The binary of the version that such a version runs a copy of from the game folder
    /// (`program`): v0.6 and v0.7 keep their worlds beside their binary, which must not be the
    /// version's folder, removed with the version.
    pub copied_from: Option<PathBuf>,
}

/// A variable that would send the game to the wrong folder for its data. Bevy reads the base of
/// its assets from `BEVY_ASSET_ROOT`, then `CARGO_MANIFEST_DIR`, before the binary's folder, so a
/// launcher started with `cargo run` would hand the game the launcher's sources as its data. The
/// other `CARGO*` variables describe the launcher's build, never the game's; those of an
/// AppImage's runtime describe the launcher's AppImage, which the game is not.
fn leaks_into_the_game(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    name == "CARGO"
        || name.starts_with("CARGO_")
        || name == "BEVY_ASSET_ROOT"
        || ["APPIMAGE", "APPDIR", "ARGV0", "OWD"].contains(&name.as_ref())
}

/// The plan of `bin/rustcraft --game-folder-path <game folder> [--assets-folder-path
/// <install>/data] args... extra...`, `env` being the launcher's variables; for an older
/// version, what the `launch` block of its build (kept in its folder) says.
pub fn plan(
    install: &Path,
    game_folder: &Path,
    args: &str,
    extra: &[String],
    env: impl IntoIterator<Item = OsString>,
) -> Plan {
    let launch = crate::install::build_in(install).and_then(|b| b.launch);
    plan_with(launch.as_ref(), install, game_folder, args, extra, env)
}

/// [`plan`] with the `launch` block of the version, the adapter of each era: the binary's
/// name, and how the game folder and the data are given (a flag, or the directory it runs in).
pub fn plan_with(
    launch: Option<&Launch>,
    install: &Path,
    game_folder: &Path,
    args: &str,
    extra: &[String],
    env: impl IntoIterator<Item = OsString>,
) -> Plan {
    let data = install.join("data");
    let mut all: Vec<OsString> = Vec::new();
    let mut current_dir = install.to_path_buf();
    let mut beside = Vec::new();
    let mut copied_from = None;
    let (folder_flag, data_flag) = match launch {
        None => (Some("--game-folder-path"), Some("--assets-folder-path")),
        Some(launch) => (
            (!launch.in_cwd()).then_some(launch.game_folder.as_str()),
            launch
                .assets_folder
                .as_deref()
                .filter(|flag| flag.starts_with("--")),
        ),
    };
    match folder_flag {
        Some(flag) => {
            all.push(flag.into());
            all.push(game_folder.into());
        }
        None => {
            current_dir = game_folder.to_path_buf();
            beside = folders_of(install);
            copied_from = launch.and_then(|launch| launch.binary_in(install));
        }
    }
    // Said explicitly, so that the game finds its data whatever its environment; a player's own
    // `--assets-folder-path` in the arguments comes after and wins
    if let Some(flag) = data_flag.filter(|_| data.is_dir()) {
        all.push(flag.into());
        all.push(data.into());
    }
    all.extend(args.split_whitespace().map(OsString::from));
    all.extend(extra.iter().map(OsString::from));
    let mut env_removed: Vec<OsString> = env
        .into_iter()
        .filter(|name| leaks_into_the_game(name))
        .collect();
    env_removed.sort();
    let in_folder = launch.and_then(|launch| launch.binary_in(game_folder));
    Plan {
        program: match (&copied_from, in_folder) {
            (Some(_), Some(copy)) => copy,
            _ => launch
                .and_then(|launch| launch.binary_in(install))
                .unwrap_or_else(|| paths::game_binary(install)),
        },
        args: all,
        env_removed,
        current_dir,
        beside,
        copied_from,
    }
}

/// The folders in `parent` but `bin/`: the data that an older version run in its game folder
/// looks for there, or beside its binary.
fn folders_of(parent: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n != "bin" && !n.starts_with('.'))
        })
        .collect();
    folders.sort();
    folders
}

/// Copies the binary of a version to `copy` in the game folder, when it is not there already:
/// a copy, not a link, as the game finds its folder from its own path once links are followed.
fn copy_binary(source: &Path, copy: &Path) -> io::Result<()> {
    let same = |a: &Path, b: &Path| -> bool {
        match (fs::metadata(a), fs::metadata(b)) {
            (Ok(a), Ok(b)) => a.len() == b.len() && a.modified().ok() <= b.modified().ok(),
            _ => false,
        }
    };
    if same(source, copy) {
        return Ok(());
    }
    if let Some(parent) = copy.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(source, copy).map(|_| ())
}

/// Puts `folder` of a version into `game_folder` under its name: a link, else a copy, never
/// over something of the player's. A link to another version of `versions` is replaced; one to
/// this version, or a copy of before, is left as it is.
fn place_beside(folder: &Path, game_folder: &Path, versions: &Path) -> io::Result<()> {
    let Some(name) = folder.file_name() else {
        return Ok(());
    };
    let target = game_folder.join(name);
    if fs::read_link(&target).is_ok_and(|to| to != folder && to.starts_with(versions)) {
        // On Windows a link to a folder is removed as a folder
        if cfg!(windows) {
            fs::remove_dir(&target)?;
        } else {
            fs::remove_file(&target)?;
        }
    }
    if target.symlink_metadata().is_ok() {
        return Ok(());
    }
    #[cfg(unix)]
    if std::os::unix::fs::symlink(folder, &target).is_ok() {
        return Ok(());
    }
    #[cfg(windows)]
    if std::os::windows::fs::symlink_dir(folder, &target).is_ok() {
        return Ok(());
    }
    copy_tree(folder, &target)
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            copy_tree(&path, &to.join(entry.file_name()))?;
        } else {
            fs::copy(&path, to.join(entry.file_name()))?;
        }
    }
    Ok(())
}

/// Starts the build in `install` on `game_folder` (see [`plan`]), its output in a log of
/// `logs/`. `args` are added, separated by spaces, then `extra`, each one a single argument.
pub fn launch(
    layout: &Layout,
    install: &Path,
    game_folder: &Path,
    installation_id: &str,
    args: &str,
    extra: &[String],
) -> io::Result<Running> {
    fs::create_dir_all(game_folder)?;
    fs::create_dir_all(layout.logs())?;
    prune_logs(&layout.logs(), installation_id, 10);
    let log = layout
        .logs()
        .join(format!("{installation_id}-{}.log", crate::config::now()));
    let output = fs::File::create(&log)?;
    let plan = plan(
        install,
        game_folder,
        args,
        extra,
        std::env::vars_os().map(|(name, _)| name),
    );
    for folder in &plan.beside {
        place_beside(folder, game_folder, &layout.versions())?;
    }
    if let Some(source) = &plan.copied_from {
        copy_binary(source, &plan.program)?;
        // v0.4 and v0.5 look for their `assets/` beside the binary that runs
        if let (Some(bin), Some(beside_copy)) = (source.parent(), plan.program.parent()) {
            for folder in folders_of(bin) {
                place_beside(&folder, beside_copy, &layout.versions())?;
            }
        }
    }
    let mut command = Command::new(&plan.program);
    command.args(&plan.args);
    for name in &plan.env_removed {
        command.env_remove(name);
    }
    let run = Uuid::new_v4();
    command.env(rc_telemetry::run::RUN_VARIABLE, run.to_string());
    let mut child = command
        .current_dir(&plan.current_dir)
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(output)
        .spawn()
        .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", plan.program.display())))?;
    let (sender, finished) = mpsc::channel();
    let started = std::time::Instant::now();
    thread::spawn(move || {
        let status = child.wait();
        let (success, code) = match status {
            Ok(status) => (status.success(), status.code()),
            Err(_) => (false, None),
        };
        let _ = sender.send(Exit {
            success,
            code,
            log,
            seconds: started.elapsed().as_secs(),
            run,
        });
    });
    Ok(Running { finished })
}

/// How long a game that ends by itself counts as one that could not start.
pub const QUICK_EXIT_SECONDS: u64 = 15;

/// Whether an end is a failure the player must see: a code other than 0, or an end within
/// seconds whose log ends on an error. Builds up to 0.27 return 0 when their data cannot be
/// read, after logging the error.
pub fn failed(exit: &Exit, tail: &[String]) -> bool {
    !exit.success
        || (exit.seconds < QUICK_EXIT_SECONDS
            && tail
                .iter()
                .any(|line| line.contains(" ERROR ") || line.contains("panicked")))
}

/// Keeps the `keep` newest logs of an installation.
fn prune_logs(logs: &Path, installation_id: &str, keep: usize) {
    let prefix = format!("{installation_id}-");
    let mut found: Vec<PathBuf> = fs::read_dir(logs)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_prefix(&prefix)?.strip_suffix(".log"))
                .is_some_and(|time| time.bytes().all(|b| b.is_ascii_digit()))
        })
        .collect();
    found.sort();
    let excess = found.len().saturating_sub(keep.saturating_sub(1));
    for old in found.into_iter().take(excess) {
        let _ = fs::remove_file(old);
    }
}

/// The last `lines` lines of a log, read from its end.
pub fn tail(log: &Path, lines: usize) -> Vec<String> {
    let all = read_end(log);
    all[all.len().saturating_sub(lines)..].to_vec()
}

/// What a crash report shows of a log: its last `lines` lines, after the panics above them. The
/// game can log much once it has panicked, as Bevy does when its systems are dropped.
pub fn crash_lines(log: &Path, lines: usize) -> Vec<String> {
    /// The first panics tell the cause, the next ones mostly follow from them
    const PANICS: usize = 3;
    /// Where it panicked, then its message
    const PANIC_LINES: usize = 5;
    let all = read_end(log);
    let (above, end) = all.split_at(all.len().saturating_sub(lines));
    let mut shown = Vec::new();
    let mut next = 0;
    for _ in 0..PANICS {
        let Some(found) = above[next..].iter().position(|l| l.contains("panicked at")) else {
            break;
        };
        let start = next + found;
        next = (start + PANIC_LINES).min(above.len());
        shown.extend_from_slice(&above[start..next]);
        shown.push("[...]".to_string());
    }
    shown.extend_from_slice(end);
    shown
}

/// The lines of the last 256 KiB of a log.
pub fn read_end(log: &Path) -> Vec<String> {
    let Ok(mut file) = fs::File::open(log) else {
        return Vec::new();
    };
    let length = file.metadata().map(|m| m.len()).unwrap_or(0);
    let _ = file.seek(SeekFrom::Start(length.saturating_sub(256 * 1024)));
    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .map(|line| without_colours(&line))
        .collect()
}

/// `line` without the ANSI colour codes the game's log writes even into a file.
fn without_colours(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // ESC [ parameters, up to the letter that ends it
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Before a launch: copies the shared settings into the game folder. The first time, the
/// shared settings are taken from `seed` (the game's default folder), so that a player keeps
/// the settings they had.
pub fn settings_in(shared: &Path, seed: &Path, game_folder: &Path) -> io::Result<()> {
    if !shared.exists() {
        fs::create_dir_all(shared)?;
        copy_settings(seed, shared)?;
    }
    if shared != game_folder {
        fs::create_dir_all(game_folder)?;
        copy_settings(shared, game_folder)?;
    }
    Ok(())
}

/// After a game ended: what it changed in its settings becomes the shared settings.
pub fn settings_out(shared: &Path, game_folder: &Path) -> io::Result<()> {
    fs::create_dir_all(shared)?;
    copy_settings(game_folder, shared)
}

fn copy_settings(from: &Path, to: &Path) -> io::Result<()> {
    for name in SHARED_FILES {
        let source = from.join(name);
        if source.is_file() {
            let target = to.join(name);
            if fs::read(&source).ok() != fs::read(&target).ok() {
                fs::copy(&source, &target)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_settings_are_seeded_then_carried_between_installations() {
        let dir = tempfile::tempdir().unwrap();
        let (shared, default, nightly) = (
            dir.path().join("shared"),
            dir.path().join("rustcraft"),
            dir.path().join("profiles/nightly"),
        );
        fs::create_dir_all(&default).unwrap();
        fs::write(default.join("keybindings.ron"), "jump: Space").unwrap();
        fs::create_dir_all(default.join("saves/home")).unwrap();

        settings_in(&shared, &default, &nightly).unwrap();
        assert_eq!(
            fs::read_to_string(nightly.join("keybindings.ron")).unwrap(),
            "jump: Space"
        );
        assert!(!nightly.join("saves").exists());

        fs::write(nightly.join("keybindings.ron"), "jump: KeyJ").unwrap();
        settings_out(&shared, &nightly).unwrap();
        settings_in(&shared, &default, &default).unwrap();
        assert_eq!(
            fs::read_to_string(default.join("keybindings.ron")).unwrap(),
            "jump: KeyJ"
        );
    }

    #[test]
    fn pruning_the_logs_of_an_installation_keeps_those_of_another_whose_id_starts_the_same() {
        let dir = tempfile::tempdir().unwrap();
        let logs_of = |id: &str| -> Vec<PathBuf> {
            (0..5)
                .map(|n| dir.path().join(format!("{id}-{}.log", 1_700_000_000 + n)))
                .collect()
        };
        let (own, other) = (logs_of("v0-28"), logs_of("v0-28-1"));
        for log in own.iter().chain(&other) {
            fs::write(log, "").unwrap();
        }
        prune_logs(dir.path(), "v0-28", 3);
        assert!(other.iter().all(|log| log.exists()));
        assert!(!own[0].exists(), "the oldest goes");
        assert!(own[4].exists(), "the newest stays");
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_played_with_another_version_gets_the_data_of_that_version() {
        let dir = tempfile::tempdir().unwrap();
        let versions = dir.path().join("versions");
        let game = dir.path().join("profile");
        fs::create_dir_all(&game).unwrap();
        for version in ["0.7.0", "0.6.0"] {
            let data = versions.join(version).join("data");
            fs::create_dir_all(&data).unwrap();
            fs::write(data.join("version.txt"), version).unwrap();
            place_beside(&data, &game, &versions).unwrap();
            assert_eq!(
                fs::read_to_string(game.join("data/version.txt")).unwrap(),
                version
            );
        }

        // the version it was played with last is gone
        fs::remove_dir_all(versions.join("0.6.0")).unwrap();
        let data = versions.join("0.7.0/data");
        place_beside(&data, &game, &versions).unwrap();
        assert!(game.join("data/version.txt").is_file());

        // a link the player made is theirs
        let theirs = dir.path().join("theirs");
        fs::create_dir_all(&theirs).unwrap();
        fs::remove_file(game.join("data")).unwrap();
        std::os::unix::fs::symlink(&theirs, game.join("data")).unwrap();
        place_beside(&data, &game, &versions).unwrap();
        assert_eq!(fs::read_link(game.join("data")).unwrap(), theirs);
    }

    #[test]
    fn the_tail_gives_the_last_lines() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("a.log");
        let text: String = (0..500).map(|n| format!("line {n}\n")).collect();
        fs::write(
            &log,
            text + "\u{1b}[2m19:21Z\u{1b}[0m \u{1b}[32m INFO\u{1b}[0m client\n",
        )
        .unwrap();
        assert_eq!(tail(&log, 2), ["line 499", "19:21Z  INFO client"]);
    }

    #[test]
    fn a_crash_shows_the_panic_the_log_buried() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("a.log");
        let panic = "thread 'main' panicked at src/lib.rs:403:9:\nonly on the main thread\n";
        let after: String = (0..100).map(|n| format!("warning {n}\n")).collect();
        fs::write(&log, format!("started\n{panic}{after}")).unwrap();
        assert_eq!(
            crash_lines(&log, 2),
            [
                "thread 'main' panicked at src/lib.rs:403:9:",
                "only on the main thread",
                "warning 0",
                "warning 1",
                "warning 2",
                "[...]",
                "warning 98",
                "warning 99",
            ]
        );
        // a panic among the last lines is there already
        fs::write(&log, format!("started\n{panic}")).unwrap();
        assert_eq!(crash_lines(&log, 2), tail(&log, 2));
    }

    fn names(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn the_variables_of_the_launchers_build_and_appimage_never_reach_the_game() {
        let dir = tempfile::tempdir().unwrap();
        let env = names(&[
            "HOME",
            "CARGO",
            "CARGO_MANIFEST_DIR",
            "CARGO_MANIFEST_PATH",
            "CARGO_PKG_NAME",
            "CARGO_PRIMARY_PACKAGE",
            "BEVY_ASSET_ROOT",
            "WAYLAND_DISPLAY",
            "CARGOX",
            "APPIMAGE",
            "APPDIR",
        ]);
        let plan = plan(dir.path(), dir.path(), "", &[], env);
        for kept in ["HOME", "WAYLAND_DISPLAY", "CARGOX"] {
            assert!(!plan.env_removed.contains(&kept.into()), "{kept}");
        }
        for removed in [
            "CARGO",
            "CARGO_MANIFEST_DIR",
            "CARGO_MANIFEST_PATH",
            "BEVY_ASSET_ROOT",
            "APPIMAGE",
            "APPDIR",
        ] {
            assert!(plan.env_removed.contains(&removed.into()), "{removed}");
        }
    }

    #[test]
    fn the_game_is_told_where_its_data_is_and_the_player_can_override_it() {
        let dir = tempfile::tempdir().unwrap();
        let (install, folder) = (dir.path().join("versions/x"), dir.path().join("game"));
        let without = plan(&install, &folder, "", &[], []);
        assert!(!without.args.contains(&"--assets-folder-path".into()));

        fs::create_dir_all(install.join("data")).unwrap();
        let args = plan(&install, &folder, "--assets-folder-path /mine", &[], []).args;
        let given: Vec<_> = args
            .iter()
            .enumerate()
            .filter(|(_, a)| *a == "--assets-folder-path")
            .map(|(n, _)| args[n + 1].clone())
            .collect();
        assert_eq!(
            given,
            [install.join("data").into_os_string(), "/mine".into()]
        );
        assert_eq!(args[1], folder.into_os_string());
    }

    #[test]
    fn a_quick_end_on_an_error_is_a_failure_even_with_code_0() {
        let exit = |success, seconds| Exit {
            run: Uuid::nil(),
            success,
            code: Some(if success { 0 } else { 1 }),
            log: PathBuf::new(),
            seconds,
        };
        let error = ["2026-12-12T17:48:29Z ERROR client: The content files cannot be read".into()];
        let fine = ["2026-12-12T17:48:29Z  INFO client: bye".to_string()];
        assert!(failed(&exit(true, 0), &error));
        assert!(!failed(&exit(true, 0), &fine));
        assert!(!failed(&exit(true, QUICK_EXIT_SECONDS * 20), &error));
        assert!(failed(&exit(false, QUICK_EXIT_SECONDS * 20), &fine));
    }

    #[cfg(unix)]
    #[test]
    fn a_game_is_run_on_its_folder_and_its_crash_is_seen() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let install = dir.path().join("versions/x");
        fs::create_dir_all(install.join("bin")).unwrap();
        let binary = paths::game_binary(&install);
        fs::write(&binary, "#!/bin/sh\necho \"folder $2 then $3\"\nexit 3\n").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        let layout = Layout::new(dir.path());
        let folder = dir.path().join("game");

        let running = launch(&layout, &install, &folder, "nightly", "--touch", &[]).unwrap();
        let exit = running.finished.recv().unwrap();
        assert!(!exit.success);
        assert_eq!(exit.code, Some(3));
        let last = tail(&exit.log, 1);
        assert_eq!(last, [format!("folder {} then --touch", folder.display())]);
    }

    /// The `launch` block of the fixture of `version` (`tests/fixtures/older/releases/`).
    fn fixture_launch(version: &str) -> Launch {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/older/releases")
            .join(format!("{version}.json"));
        let release: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        serde_json::from_value(release["launch"].clone()).unwrap()
    }

    fn flag_value(plan: &Plan, flag: &str) -> Option<OsString> {
        let at = plan.args.iter().position(|a| a == flag)?;
        plan.args.get(at + 1).cloned()
    }

    #[test]
    fn each_era_of_the_game_is_told_its_folders_its_own_way() {
        let dir = tempfile::tempdir().unwrap();
        let (install, folder) = (dir.path().join("versions/x"), dir.path().join("game"));
        fs::create_dir_all(install.join("bin")).unwrap();
        fs::create_dir_all(install.join("data")).unwrap();

        // Today's game, and a version that takes both flags: the folder and the data by flag
        let today = plan_with(None, &install, &folder, "", &[], []);
        let flags = plan_with(
            Some(&fixture_launch("0.28.0")),
            &install,
            &folder,
            "",
            &[],
            [],
        );
        for plan in [&today, &flags] {
            assert_eq!(
                flag_value(plan, "--game-folder-path"),
                Some(folder.clone().into())
            );
            assert_eq!(
                flag_value(plan, "--assets-folder-path"),
                Some(install.join("data").into())
            );
            assert_eq!(plan.current_dir, install);
            assert!(plan.beside.is_empty());
        }

        // A version that knew the folder's flag only is not given the data's
        let folder_only = plan_with(
            Some(&fixture_launch("0.8.0")),
            &install,
            &folder,
            "",
            &[],
            [],
        );
        assert_eq!(
            flag_value(&folder_only, "--game-folder-path"),
            Some(folder.clone().into())
        );
        assert!(!folder_only.args.contains(&"--assets-folder-path".into()));

        // One that keeps its files where it runs: run in the game folder, told nothing, its
        // data beside it, its binary of then
        let launch = fixture_launch("0.7.0");
        let cwd = plan_with(Some(&launch), &install, &folder, "--x", &[], []);
        assert_eq!(cwd.current_dir, folder);
        assert!(!cwd.args.contains(&"--game-folder-path".into()));
        assert!(!cwd.args.contains(&"--assets-folder-path".into()));
        assert!(cwd.args.contains(&"--x".into()));
        assert_eq!(cwd.beside, [install.join("data")]);
        // run from a copy in the game folder: its worlds stay there, not with the version
        assert_eq!(cwd.copied_from, launch.binary_in(&install));
        assert_eq!(Some(cwd.program), launch.binary_in(&folder));
    }

    #[test]
    fn the_binary_of_an_older_version_never_leaves_its_folder() {
        let install = Path::new("/versions/x");
        let launch = |binary: &str| Launch {
            binary: binary.into(),
            ..fixture_launch("0.7.0")
        };
        assert!(launch("bin/minecraft-rust")
            .binary_in(install)
            .is_some_and(|p| p.starts_with(install)));
        for escaping in ["../../bin/sh", "", "C:/Windows/x"] {
            assert_eq!(launch(escaping).binary_in(install), None, "{escaping}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_version_run_in_its_game_folder_finds_its_data_there_and_the_players_files_stay() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let install = dir.path().join("versions/0.7.0");
        fs::create_dir_all(install.join("bin")).unwrap();
        fs::create_dir_all(install.join("data")).unwrap();
        fs::write(install.join("data/blocks.txt"), "stone").unwrap();
        let binary = install.join("bin/minecraft-rust");
        fs::write(&binary, "#!/bin/sh\npwd\ncat data/blocks.txt\n").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        let build = serde_json::json!({
            "version": "0.7.0", "channel": "older", "launch": fixture_launch("0.7.0"),
        });
        fs::write(install.join("build.json"), build.to_string()).unwrap();
        let layout = Layout::new(dir.path());
        let folder = dir.path().join("profiles/v0.7");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("world_save.ron"), "mine").unwrap();

        let running = launch(&layout, &install, &folder, "v0.7", "", &[]).unwrap();
        let exit = running.finished.recv().unwrap();
        assert!(exit.success);
        let lines = tail(&exit.log, 2);
        assert_eq!(
            Path::new(&lines[0]).canonicalize().unwrap(),
            folder.canonicalize().unwrap()
        );
        assert_eq!(lines[1], "stone");
        assert_eq!(
            fs::read_to_string(folder.join("world_save.ron")).unwrap(),
            "mine"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_version_that_keeps_its_assets_beside_its_binary_finds_them_beside_the_copy() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let install = dir.path().join("versions/0.5.0");
        fs::create_dir_all(install.join("bin/assets")).unwrap();
        fs::write(install.join("bin/assets/stone.txt"), "stone").unwrap();
        let block = fixture_launch("0.7.0");
        let binary = block.binary_in(&install).unwrap();
        fs::write(&binary, "#!/bin/sh\ncat \"${0%/*}/assets/stone.txt\"\n").unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
        let build = serde_json::json!({
            "version": "0.5.0", "channel": "older", "launch": block,
        });
        fs::write(install.join("build.json"), build.to_string()).unwrap();
        let layout = Layout::new(dir.path());
        let folder = dir.path().join("profiles/v0.5");

        let running = launch(&layout, &install, &folder, "v0.5", "", &[]).unwrap();
        let exit = running.finished.recv().unwrap();
        assert!(exit.success);
        assert_eq!(tail(&exit.log, 1), ["stone"]);
    }
}
