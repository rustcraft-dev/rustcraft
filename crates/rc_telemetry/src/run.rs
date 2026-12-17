//! What the game keeps of its run as it goes, in a folder of its own,
//! `<game folder>/telemetry/runs/<run>/`: who it is, what it does, its log, its panics, the signal
//! that killed it and how it ended. Every line is handed to the system as it is written, so it
//! outlives the process whatever kills it. Once the process is gone, its watcher (`watcher`) makes
//! the report of the run from the folder and sends it; failing that (no watcher on a phone, the
//! machine went down), the next start of the game does (`sweep`).
//!
//! The lock of the folder, held by the process until its end, tells a run under way from one that
//! is over. The folder is written whether the player agreed to telemetry or not, which may only be
//! known later; without their agreement it is deleted, never sent.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use rustcraft_protocol::telemetry::{
    gzip, Build, Machine, Outcome, PanicReport, RunReport, SignalReport, TELEMETRY_SCHEMA,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::spool::{Item, Spool};
use crate::{consent, native, now_ms, scrub, FOLDER};

/// The variable by which the launcher names the run it starts, to complete its report with what it
/// alone sees (the exit code).
pub const RUN_VARIABLE: &str = "RUSTCRAFT_RUN";

/// The first bytes of the log kept whatever its length: the machine, the settings, the start.
const LOG_HEAD: u64 = 64 * 1024;
/// The last bytes of the log kept at least; twice as many at most.
const LOG_TAIL: u64 = 384 * 1024;
/// The panics of a run kept, and those kept with their stack: one that comes back each frame must
/// not fill the disk.
const MAX_PANICS: u32 = 40;
const MAX_STACKS: u32 = 8;
const MAX_STACK_CHARS: usize = 64 * 1024;

/// Who the run is, written at its start.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Info {
    pub run: Uuid,
    pub pid: u32,
    pub started_at_ms: i64,
    pub hub: String,
    pub build: Build,
    pub platform: String,
}

/// How the run ended, written by the process itself when it can.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct End {
    at_ms: i64,
    outcome: Outcome,
    reason: String,
    /// The panics there had been by then.
    #[serde(default)]
    panics: u32,
}

/// What the player is shown once the run is over (`Run::explain`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Notice {
    pub title: String,
    pub text: String,
}

const NOTICE: &str = "notice.json";

#[derive(Default)]
struct Log {
    head: u64,
    tail: u64,
    file: Option<File>,
}

/// The run of this process.
pub struct Run {
    pub dir: PathBuf,
    pub info: Info,
    /// Locked until the process ends.
    _lock: File,
    log: Mutex<Log>,
    context: Mutex<Context>,
    panics: AtomicU32,
    /// The standard input of the watcher.
    pub(crate) watcher: Mutex<Option<std::process::ChildStdin>>,
    /// The second of the last beat.
    beats: AtomicU64,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Context {
    machine: Option<Machine>,
    session: Option<Uuid>,
    words: BTreeMap<String, String>,
}

static RUN: OnceLock<Run> = OnceLock::new();

/// The run of this process, once `start` made it.
pub fn current() -> Option<&'static Run> {
    RUN.get()
}

fn runs(game_folder: &Path) -> PathBuf {
    game_folder.join(FOLDER).join("runs")
}

/// Begins the run of this process: from here on, its panics and the signals that kill it are
/// written. The second call of a process, or one whose folder cannot be made, does nothing.
pub fn start(game_folder: &Path, hub: &str, build: Build) -> Option<&'static Run> {
    if RUN.get().is_some() {
        return None;
    }
    let run = std::env::var(RUN_VARIABLE)
        .ok()
        .and_then(|run| Uuid::parse_str(&run).ok())
        // a game started by this one is another run
        .filter(|run| !runs(game_folder).join(run.to_string()).exists())
        .unwrap_or_else(Uuid::new_v4);
    let info = Info {
        run,
        pid: std::process::id(),
        started_at_ms: now_ms(),
        hub: hub.into(),
        build,
        platform: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
    };
    let made = Run::new(&runs(game_folder), info).ok()?;
    let _ = RUN.set(made);
    let run = RUN.get()?;
    let _ = native::install(&run.dir.join("signal"));
    install_panic_hook();
    note_exits();
    Some(run)
}

/// `exit()` called by what is not ours (a library, macOS's Quit): the run ended as asked, with no
/// word of the game.
fn note_exits() {
    #[cfg(unix)]
    {
        extern "C" fn at_exit() {
            if let Some(run) = current() {
                let _ = std::fs::write(run.dir.join("exit"), b"");
            }
        }
        // SAFETY: `at_exit` is a function of this program that does not unwind
        unsafe {
            libc::atexit(at_exit);
        }
    }
}

/// Writes each panic of this process, with its stack, before the hook in place tells it.
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(run) = current() {
            let payload = info.payload();
            let message = payload
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "a panic".into());
            let location = info
                .location()
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()));
            run.panicked(message, location, || {
                std::backtrace::Backtrace::force_capture().to_string()
            });
        }
        previous(info);
    }));
}

impl Run {
    fn new(runs: &Path, info: Info) -> std::io::Result<Self> {
        let dir = runs.join(info.run.to_string());
        std::fs::create_dir_all(&dir)?;
        let lock = File::create(dir.join("lock"))?;
        lock.try_lock().map_err(std::io::Error::other)?;
        crate::write_atomically(&dir.join("info.json"), &serde_json::to_vec(&info)?)?;
        Ok(Self {
            dir,
            info,
            _lock: lock,
            log: Mutex::default(),
            context: Mutex::default(),
            panics: AtomicU32::new(0),
            watcher: Mutex::default(),
            beats: AtomicU64::new(0),
        })
    }

    /// Keeps a line of the log.
    pub fn log(&self, line: &str) {
        let Ok(mut log) = self.log.lock() else {
            return;
        };
        let len = line.len() as u64 + 1;
        let (name, count) = if log.head < LOG_HEAD {
            ("log.head", &mut log.head)
        } else {
            ("log.tail", &mut log.tail)
        };
        // a new file: the first one, the tail after the head, or a tail that is full
        let fresh = *count == 0;
        *count += len;
        if fresh {
            log.file = File::create(self.dir.join(name)).ok();
        } else if log.tail > LOG_TAIL {
            log.file = None;
            let tail = self.dir.join("log.tail");
            let _ = std::fs::rename(&tail, self.dir.join("log.before"));
            log.file = File::create(tail).ok();
            log.tail = len;
        }
        if let Some(file) = &mut log.file {
            // one write: a line is whole or not there
            let _ = file.write_all(format!("{line}\n").as_bytes());
        }
    }

    fn change(&self, change: impl FnOnce(&mut Context)) {
        let Ok(mut context) = self.context.lock() else {
            return;
        };
        change(&mut context);
        // renamed over the last, not synced: the system has it once written, which is enough for
        // a process that dies
        if let Ok(json) = serde_json::to_vec(&*context) {
            let tmp = self.dir.join("context.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(tmp, self.dir.join("context.json"));
            }
        }
    }

    /// Says what the game does, by name: what it said under these names before goes.
    pub fn tell<'a>(&self, words: impl IntoIterator<Item = (&'a str, String)>) {
        self.change(|context| {
            for (name, value) in words {
                context.words.insert(name.into(), value);
            }
        });
    }

    pub fn set_machine(&self, machine: Machine) {
        self.change(|context| context.machine = Some(machine));
    }

    /// The telemetry session under way.
    pub fn set_session(&self, session: Option<Uuid>) {
        self.change(|context| context.session = session);
    }

    fn panicked(&self, message: String, location: Option<String>, stack: impl FnOnce() -> String) {
        let n = self.panics.fetch_add(1, Ordering::SeqCst);
        if n >= MAX_PANICS {
            return;
        }
        let thread = std::thread::current();
        let mut report = PanicReport {
            at_ms: now_ms(),
            thread: thread.name().unwrap_or("unnamed").into(),
            message,
            location,
            backtrace: String::new(),
        };
        let path = self.dir.join(format!("panic-{n:03}.json"));
        let write = |report: &PanicReport| {
            if let Ok(json) = serde_json::to_vec(report) {
                let _ = crate::write_atomically(&path, &json);
            }
        };
        // before its stack, which takes a while to name and may itself fail
        write(&report);
        if n < MAX_STACKS {
            report.backtrace = stack().chars().take(MAX_STACK_CHARS).collect();
            write(&report);
        }
        self.word("panic");
    }

    /// Says how the run ends. The first word counts.
    pub fn end(&self, outcome: Outcome, reason: &str) {
        let path = self.dir.join("end.json");
        if path.exists() {
            return;
        }
        let end = End {
            at_ms: now_ms(),
            outcome,
            reason: reason.into(),
            panics: self.panics.load(Ordering::SeqCst),
        };
        if let Ok(json) = serde_json::to_vec(&end) {
            let _ = crate::write_atomically(&path, &json);
        }
    }

    /// Says that the game was asked to quit and closes, which takes it seconds: what ends it from
    /// here on, with no crash and no word of `end`, is the quit asked for.
    pub fn closing(&self) {
        let _ = std::fs::write(self.dir.join("closing"), b"");
    }

    /// Has the watcher show `text` to the player in a window of its own once the game is gone: why
    /// it closed, which a game that dies can show no longer.
    pub fn explain(&self, title: &str, text: &str) {
        let notice = Notice {
            title: title.into(),
            text: text.into(),
        };
        if let Ok(json) = serde_json::to_vec(&notice) {
            let _ = crate::write_atomically(&self.dir.join(NOTICE), &json);
        }
    }

    /// The game is alive, once a second at most: `busy` when it must answer (its window has the
    /// focus), as one hidden may be held by the system.
    pub fn beat(&self, busy: bool) {
        let second = (now_ms() / 1000) as u64;
        if self.beats.swap(second, Ordering::Relaxed) != second {
            self.word(if busy { "busy" } else { "idle" });
        }
    }

    /// Writes a line to the watcher. Never waits for it: a pipe holds thousands of them, and a
    /// watcher that died closes it.
    fn word(&self, word: &str) {
        if let Ok(mut watcher) = self.watcher.try_lock() {
            if let Some(pipe) = watcher.as_mut() {
                if writeln!(pipe, "{word}").is_err() {
                    *watcher = None;
                }
            }
        }
    }
}

/// The text of a file of a run, whatever is in it.
fn text(dir: &Path, name: &str) -> Option<String> {
    let bytes = std::fs::read(dir.join(name)).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn json<T: serde::de::DeserializeOwned>(dir: &Path, name: &str) -> Option<T> {
    serde_json::from_slice(&std::fs::read(dir.join(name)).ok()?).ok()
}

/// When a file of the run was written last, in ms.
fn written_ms(dir: &Path, name: &str) -> Option<i64> {
    let at = std::fs::metadata(dir.join(name)).ok()?.modified().ok()?;
    let since = at.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(since.as_millis() as i64)
}

/// The report of the run kept in `dir`, over or `running`, without what says who the player is.
pub fn report(dir: &Path, game_folder: &Path, running: bool) -> Option<RunReport> {
    let info: Info = json(dir, "info.json")?;
    let private = scrub::private(game_folder);
    let clean = |text: &str| scrub::scrub(text, &private);
    let context: Context = json(dir, "context.json").unwrap_or_default();

    let mut panics: Vec<PanicReport> = (0..MAX_PANICS)
        .map_while(|n| json(dir, &format!("panic-{n:03}.json")))
        .collect();
    for panic in &mut panics {
        panic.message = clean(&panic.message);
        panic.backtrace = clean(&panic.backtrace);
    }
    let signal = text(dir, "signal").and_then(|text| {
        let mut lines = text.lines().map(str::to_string);
        let name = lines.next().filter(|name| !name.is_empty())?;
        let frames: Vec<String> = lines.collect();
        Some(SignalReport {
            name,
            frames: native::name_frames(&frames),
        })
    });
    let end: Option<End> = json(dir, "end.json");
    let hung = dir.join("hang").exists();

    let panicked = panics.last().map(|panic| panic.message.clone());
    let (outcome, reason) = if running {
        let why = if hung {
            "the game no longer answers".into()
        } else {
            panicked.unwrap_or_default()
        };
        (Outcome::Running, why)
    } else {
        match (&signal, &end, panicked) {
            // Rust aborts on a panic it cannot unwind
            (Some(signal), _, Some(panic)) if signal.name.starts_with("SIGABRT") => {
                (Outcome::Panic, panic)
            }
            (Some(signal), _, _) if signal.name.starts_with("SIGTERM") => {
                (Outcome::Lost, "SIGTERM: the system ended it".into())
            }
            (Some(signal), _, _) if signal.name.starts_with("SIGHUP") => {
                (Outcome::Quit, "SIGHUP: its terminal was closed".into())
            }
            (Some(signal), _, _) => (Outcome::Signal, signal.name.clone()),
            // what panics once the game ended on an error comes of that error
            (None, Some(end), Some(_)) if end.outcome == Outcome::Error && end.panics == 0 => {
                (end.outcome, end.reason.clone())
            }
            // the render thread panicked: the game ended on an error
            (None, Some(end), Some(panic)) if end.outcome == Outcome::Error => {
                (Outcome::Panic, panic)
            }
            (None, Some(end), _) => (end.outcome, end.reason.clone()),
            (None, None, Some(panic)) => (Outcome::Panic, panic),
            (None, None, None) if hung => (
                Outcome::Hang,
                "the game no longer answered, then ended".into(),
            ),
            (None, None, None) if dir.join("closing").exists() => (
                Outcome::Quit,
                "asked to quit, then ended before it was done closing".into(),
            ),
            (None, None, None) if dir.join("exit").exists() => (
                Outcome::Quit,
                "the process exited, with no word of the game".into(),
            ),
            (None, None, None) => (
                Outcome::Lost,
                "ended with no word: killed, out of memory or the machine went down".into(),
            ),
        }
    };

    let ended_at_ms = match &end {
        _ if running => now_ms(),
        Some(end) => end.at_ms,
        None => ["signal", "context.json", "log.tail", "log.head", "exit"]
            .iter()
            .filter_map(|name| written_ms(dir, name))
            .chain(panics.last().map(|panic| panic.at_ms))
            .max()
            .unwrap_or(info.started_at_ms),
    };
    let mut words = context.words;
    if hung || dir.join("hung").exists() {
        words.insert("hung".into(), "yes".into());
    }
    let mut log = text(dir, "log.head").unwrap_or_default();
    let before = text(dir, "log.before");
    if before.is_some() {
        log += "[... lines left out ...]\n";
    }
    log += &before.unwrap_or_default();
    log += &text(dir, "log.tail").unwrap_or_default();

    Some(RunReport {
        schema: TELEMETRY_SCHEMA,
        run: info.run,
        reporter: "game".into(),
        started_at_ms: info.started_at_ms,
        ended_at_ms,
        outcome,
        reason: clean(&reason),
        build: Some(info.build),
        platform: info.platform,
        machine: context.machine,
        session: context.session,
        context: (words.into_iter())
            .map(|(name, value)| (name, clean(&value)))
            .collect(),
        panics,
        signal,
        exit_code: None,
        os_report: String::new(),
        log: clean(&log),
    })
}

/// What the run kept in `dir` wants shown to the player now that it is over (`Run::explain`).
pub(crate) fn notice(dir: &Path) -> Option<Notice> {
    json(dir, NOTICE)
}

/// A report as it is sent.
pub fn packed(report: &RunReport) -> Option<Vec<u8>> {
    serde_json::to_vec(report).ok().map(|json| gzip(&json))
}

/// Takes the run kept in `dir` when its process is gone: its report, spooled, or none without
/// the player's agreement. The folder is deleted. None too while the process lives, or when
/// another one takes it.
fn take(dir: &Path, game_folder: &Path) -> Option<RunReport> {
    let lock = File::options().write(true).open(dir.join("lock")).ok()?;
    lock.try_lock().ok()?;
    if !dir.join("info.json").exists()
        && written_ms(dir, "lock").is_some_and(|at| now_ms() - at < 60_000)
    {
        // a game that starts this very moment
        return None;
    }
    let report = report(dir, game_folder, false);
    let granted = consent::granted(game_folder);
    // spooled before the folder goes: one or the other always holds the crash
    let kept = match &report {
        Some(report) if granted => {
            let spool = Spool::new(game_folder.join(FOLDER).join("spool"));
            packed(report).is_some_and(|bytes| spool.push(&Item::Run, &bytes).is_ok())
        }
        _ => true,
    };
    // Windows deletes no open file
    drop(lock);
    if kept {
        let _ = std::fs::remove_dir_all(dir);
    }
    report.filter(|_| granted)
}

/// Takes the run of `dir`, waiting a little for its process to let it go.
pub fn take_ended(dir: &Path, game_folder: &Path) -> Option<RunReport> {
    for _ in 0..100 {
        if !dir.exists() {
            return None;
        }
        if let Some(report) = take(dir, game_folder) {
            return Some(report);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    None
}

/// Takes the runs whose process is gone and that no watcher took: their reports go to the spool.
/// How many were.
pub fn sweep(game_folder: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(runs(game_folder)) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| take(&entry.path(), game_folder).is_some())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consent::{Choice, Consent};

    fn agreed() -> tempfile::TempDir {
        let folder = tempfile::tempdir().unwrap();
        Consent {
            choice: Choice::On,
            account: None,
            ..Default::default()
        }
        .save(folder.path())
        .unwrap();
        folder
    }

    fn begin(folder: &Path) -> Run {
        let info = Info {
            run: Uuid::new_v4(),
            pid: 1,
            started_at_ms: now_ms(),
            hub: "https://hub".into(),
            build: Build {
                version: "1".into(),
                commit: "c".into(),
                dirty: false,
                profile: "play".into(),
            },
            platform: "linux x86_64".into(),
        };
        Run::new(&runs(folder), info).unwrap()
    }

    /// The report of `run` once its process is gone.
    fn ended(folder: &Path, run: Run) -> RunReport {
        let dir = run.dir.clone();
        assert!(take(&dir, folder).is_none(), "not while it runs");
        assert!(dir.exists());
        drop(run);
        let report = take(&dir, folder).unwrap();
        assert!(!dir.exists());
        report
    }

    #[test]
    fn a_run_killed_with_no_word_leaves_its_log_and_what_it_did() {
        let folder = agreed();
        let run = begin(folder.path());
        run.log(&format!("reading {}/saves", folder.path().display()));
        run.tell([("state", "Menu".to_string())]);
        run.tell([("state", "Game".to_string())]);
        let report = ended(folder.path(), run);
        assert_eq!(report.outcome, Outcome::Lost);
        assert_eq!(report.log, "reading <game folder>/saves\n");
        assert_eq!(report.context["state"], "Game");
        // it waits to be sent
        let spool = Spool::new(folder.path().join(FOLDER).join("spool"));
        assert_eq!(Item::of(&spool.next().unwrap()), Some(Item::Run));
    }

    #[test]
    fn what_ended_a_run_is_told_apart() {
        let folder = agreed();
        let outcome = |leave: &dyn Fn(&Run)| {
            let run = begin(folder.path());
            leave(&run);
            let report = ended(folder.path(), run);
            (report.outcome, report.reason)
        };
        let panic = |run: &Run| run.panicked("boom".into(), None, || "stack".into());
        let signal = |run: &Run, text: &str| std::fs::write(run.dir.join("signal"), text).unwrap();

        let (quit, reason) = outcome(&|run| run.end(Outcome::Quit, "the window was closed"));
        assert_eq!(quit, Outcome::Quit);
        assert_eq!(reason, "the window was closed");
        assert_eq!(outcome(&panic).0, Outcome::Panic);
        // a panic the game went on after, then quit
        assert_eq!(
            outcome(&|run| {
                panic(run);
                run.end(Outcome::Quit, "");
            })
            .0,
            Outcome::Quit
        );
        // the thread that draws panicked, which ends the game on an error
        let (drawn, reason) = outcome(&|run| {
            panic(run);
            run.end(Outcome::Error, "exit 1");
        });
        assert_eq!((drawn, reason.as_str()), (Outcome::Panic, "boom"));
        assert_eq!(
            outcome(&|run| signal(run, "SIGSEGV at 0x0\nlib+0x1\n")),
            (Outcome::Signal, "SIGSEGV at 0x0".into())
        );
        // an error that ended the game, then what panicked of it as the game went down
        let (full, reason) = outcome(&|run| {
            run.end(Outcome::Error, "no memory left");
            panic(run);
        });
        assert_eq!((full, reason.as_str()), (Outcome::Error, "no memory left"));
        // killed while it closes, as asked
        assert_eq!(outcome(&|run| run.closing()).0, Outcome::Quit);
        assert_eq!(
            outcome(&|run| {
                run.closing();
                signal(run, "SIGSEGV at 0x0\n");
            })
            .0,
            Outcome::Signal
        );
        // the terminal it runs in was closed
        assert_eq!(outcome(&|run| signal(run, "SIGHUP\n")).0, Outcome::Quit);
        // a crash while quitting is one
        assert_eq!(
            outcome(&|run| {
                run.end(Outcome::Quit, "");
                signal(run, "SIGSEGV at 0x0\n");
            })
            .0,
            Outcome::Signal
        );
        assert_eq!(
            outcome(&|run| {
                panic(run);
                signal(run, "SIGABRT\n");
            })
            .0,
            Outcome::Panic
        );
    }

    #[test]
    fn a_long_log_keeps_its_first_lines_and_its_last() {
        let folder = agreed();
        let run = begin(folder.path());
        let filler = "x".repeat(1000);
        run.log("the first");
        for n in 0..3000 {
            run.log(&format!("{n} {filler}"));
        }
        run.log("the last");
        let log = ended(folder.path(), run).log;
        assert!(log.starts_with("the first\n"));
        assert!(log.ends_with(&format!("2999 {filler}\nthe last\n")));
        assert!((log.len() as u64) < LOG_HEAD + 2 * LOG_TAIL + 8192);
        assert!(log.contains("2700 "), "a full tail is kept");
    }

    #[test]
    fn without_the_players_agreement_nothing_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let run = begin(folder.path());
        run.log("mine");
        let dir = run.dir.clone();
        drop(run);
        assert_eq!(sweep(folder.path()), 0);
        assert!(!dir.exists());
        let spool = Spool::new(folder.path().join(FOLDER).join("spool"));
        assert!(spool.files().is_empty());
    }
}
