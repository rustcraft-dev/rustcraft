//! The watcher: a process of the game's own binary (`client --watch-run <folder>`) that does
//! nothing but wait for the game to end, whatever ends it, then sends the report of its run at
//! once. It also tells the hub of a panic the game goes on after, and of a game that hangs.
//!
//! The game holds the other end of its standard input: it writes a line a second there, and the
//! system closes it when the game dies.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;

use rustcraft_protocol::telemetry::{Outcome, RunReport};

use crate::hub::{self, HubLink, Verdict};
use crate::run::{self, Run};
use crate::spool::Item;
use crate::{consent, notice, scrub, FOLDER};

/// The first argument of the watcher, followed by the folder of the run.
pub const ARGUMENT: &str = "--watch-run";
/// The seconds in a row a game with the focus says nothing before it hangs.
const HANGS_AFTER: u32 = 20;
/// The waits between the tries to send the last report; then the game's next start sends it.
const TRIES: [u64; 4] = [0, 5, 20, 60];

/// Runs the watcher when this process was started as one: true once it is over, for `main` to
/// return. To be called first.
pub fn ran() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_none_or(|first| first != ARGUMENT) {
        return false;
    }
    if let Some(dir) = args.next() {
        watch(&PathBuf::from(dir));
    }
    true
}

/// Starts the watcher of `run`. A phone has none: an app starts no process there.
pub fn start(run: &Run) {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        return;
    }
    let Ok(binary) = std::env::current_exe() else {
        return;
    };
    let mut command = Command::new(binary);
    command
        .arg(ARGUMENT)
        .arg(&run.dir)
        .env_remove(run::RUN_VARIABLE)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        // Ctrl+C in the game's terminal is not for it
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    if let Ok(mut child) = command.spawn() {
        *run.watcher.lock().unwrap() = child.stdin.take();
        // it outlives the game, which never waits for it
        std::thread::spawn(move || child.wait());
    }
}

/// The game folder of the run kept in `dir`: `<game folder>/telemetry/runs/<run>`.
fn game_folder(dir: &Path) -> Option<&Path> {
    dir.parent()?.parent()?.parent()
}

fn watch(dir: &Path) {
    let Some(game_folder) = game_folder(dir) else {
        return;
    };
    let info: Option<run::Info> = std::fs::read(dir.join("info.json"))
        .ok()
        .and_then(|json| serde_json::from_slice(&json).ok());
    let Some(info) = info else {
        return;
    };
    let (heard, words) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(std::io::stdin()).lines() {
            let Ok(line) = line else { break };
            if heard.send(line).is_err() {
                break;
            }
        }
    });
    let mut busy = false;
    let mut silent = 0;
    loop {
        // seconds waited one by one: a machine that slept did not hang
        match words.recv_timeout(Duration::from_secs(1)) {
            Ok(word) => {
                if silent >= HANGS_AFTER {
                    // it answers again: what ends it later is not this
                    let _ = std::fs::rename(dir.join("hang"), dir.join("hung"));
                }
                silent = 0;
                match word.as_str() {
                    "panic" => send_running(dir, game_folder, &info),
                    word => busy = word == "busy",
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                silent += 1;
                if busy && silent == HANGS_AFTER {
                    let _ = std::fs::write(dir.join("hang"), b"");
                    // once a run: a game that hangs again and again says it at its end
                    if !dir.join("hung").exists() {
                        send_running(dir, game_folder, &info);
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // at once, beside the report, which may take minutes to send
    let shown = run::notice(dir)
        .map(|notice| std::thread::spawn(move || notice::show(&notice.title, &notice.text)));
    report_end(dir, game_folder, &info);
    if let Some(shown) = shown {
        let _ = shown.join();
    }
}

/// Sends the report of the run of `dir`, now over, and what else the game left.
fn report_end(dir: &Path, game_folder: &Path, info: &run::Info) {
    let Some(mut report) = run::take_ended(dir, game_folder) else {
        return;
    };
    send(&report, game_folder, &info.hub, &TRIES);
    send_the_rest(game_folder, &info.hub);
    // what the system made of it takes it a moment: the report goes again with it
    if report.signal.is_some() || matches!(report.outcome, Outcome::Lost | Outcome::Hang) {
        if let Some(text) = os_report(info, report.outcome) {
            report.os_report = scrub::scrub(&text, &scrub::private(game_folder));
            send(&report, game_folder, &info.hub, &TRIES);
        }
    }
}

/// Sends what is known of a run under way; the next report of the run replaces it.
fn send_running(dir: &Path, game_folder: &Path, info: &run::Info) {
    if !consent::granted(game_folder) {
        return;
    }
    if let Some(report) = run::report(dir, game_folder, true) {
        send(&report, game_folder, &info.hub, &TRIES[..1]);
    }
}

fn send(report: &RunReport, game_folder: &Path, hub: &str, tries: &[u64]) {
    let Some(bytes) = run::packed(report) else {
        return;
    };
    let folder = game_folder.join(FOLDER);
    for wait in tries {
        std::thread::sleep(Duration::from_secs(*wait));
        let link = HubLink::of(hub, game_folder);
        match hub::send_now(&folder, &link, &Item::Run, &bytes) {
            Verdict::Accepted => {
                forget_spooled(report, &folder);
                return;
            }
            Verdict::Drop => return,
            _ => {}
        }
    }
}

/// Sends what the game had no time to: the last batch of its stay in a world, and its report.
/// Stops at the first file the hub does not take: the next start of the game sends the others.
fn send_the_rest(game_folder: &Path, hub: &str) {
    let folder = game_folder.join(FOLDER);
    let spool = crate::spool::Spool::new(folder.join("spool"));
    let link = HubLink::of(hub, game_folder);
    for file in spool.files() {
        let (Some(item), Ok(bytes)) = (Item::of(&file), std::fs::read(&file)) else {
            continue;
        };
        match hub::send_now(&folder, &link, &item, &bytes) {
            Verdict::Accepted | Verdict::Drop => {
                let _ = std::fs::remove_file(&file);
            }
            _ => return,
        }
    }
}

/// Takes the report `sent` out of the spool, where `run::take` put it.
fn forget_spooled(sent: &RunReport, folder: &Path) {
    let spool = crate::spool::Spool::new(folder.join("spool"));
    for file in spool.files() {
        if Item::of(&file) != Some(Item::Run) {
            continue;
        }
        let run = std::fs::read(&file)
            .ok()
            .and_then(|bytes| {
                rustcraft_protocol::telemetry::gunzip_limited(&bytes, 16 * 1024 * 1024).ok()
            })
            .and_then(|json| serde_json::from_slice::<RunReport>(&json).ok());
        if run.is_some_and(|run| run.run == sent.run) {
            let _ = std::fs::remove_file(file);
        }
    }
}

/// The report macOS writes of a crash, `<binary>-<date>.ips`, which comes some seconds after it.
#[cfg(target_os = "macos")]
fn os_report(info: &run::Info, _: Outcome) -> Option<String> {
    let home = std::env::var_os("HOME")?;
    let folder = PathBuf::from(home).join("Library/Logs/DiagnosticReports");
    let pid = format!("\"pid\" : {},", info.pid);
    for _ in 0..30 {
        std::thread::sleep(Duration::from_secs(2));
        for entry in std::fs::read_dir(&folder).ok()?.filter_map(Result::ok) {
            let path = entry.path();
            let recent = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|at| at.elapsed().ok())
                .is_some_and(|age| age < Duration::from_secs(300));
            if !recent || path.extension().is_none_or(|e| e != "ips") {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let text = String::from_utf8_lossy(&bytes);
            if text.contains(&pid) {
                return Some(text.chars().take(MAX_OS_REPORT).collect());
            }
        }
    }
    None
}

/// The stacks of every thread, from the core systemd kept, where it keeps them; for a game that
/// ended with no word, the line of the kernel that killed it for want of memory.
#[cfg(target_os = "linux")]
fn os_report(info: &run::Info, outcome: Outcome) -> Option<String> {
    if outcome == Outcome::Lost {
        let output = Command::new("journalctl")
            .args(["--dmesg", "--no-pager", "--output=cat", "--since=-5min"])
            .stdin(Stdio::null())
            .output()
            .ok()?;
        return killed_for_memory(&String::from_utf8_lossy(&output.stdout), info.pid);
    }
    if outcome != Outcome::Signal {
        return None;
    }
    for _ in 0..15 {
        std::thread::sleep(Duration::from_secs(2));
        let output = Command::new("coredumpctl")
            .args(["info", "--no-pager", &info.pid.to_string()])
            .stdin(Stdio::null())
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        // what comes before names the machine and the command
        if let Some(at) = text.find("Stack trace of") {
            return Some(text[at..].chars().take(MAX_OS_REPORT).collect());
        }
    }
    None
}

/// The line of the kernel's log `log` that says it killed the process `pid` for want of memory.
#[cfg(target_os = "linux")]
fn killed_for_memory(log: &str, pid: u32) -> Option<String> {
    let killed = format!("Killed process {pid} ");
    let line = log.lines().find(|line| line.contains(&killed))?;
    Some(line.chars().take(MAX_OS_REPORT).collect())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn os_report(_: &run::Info, _: Outcome) -> Option<String> {
    None
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
const MAX_OS_REPORT: usize = 1024 * 1024;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn a_game_the_kernel_killed_for_memory_is_told_from_another_process() {
        let log = "usb 1-2: new device\n\
            Out of memory: Killed process 4242 (client) total-vm:9kB, anon-rss:8kB\n";
        assert!(killed_for_memory(log, 4242).unwrap().contains("anon-rss"));
        assert_eq!(killed_for_memory(log, 42), None);
    }
}
