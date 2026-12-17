//! Processes that really die, each its own way, and what their watcher tells a stand-in for the
//! hub: no crash may be missed, nor told as another. This binary is the test, the process that
//! dies and its watcher in turn.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use rc_telemetry::consent::{Choice, Consent};
use rc_telemetry::{run, watcher};
use rustcraft_protocol::telemetry::{gunzip_limited, Build, Outcome, RunReport};

fn main() {
    if watcher::ran() {
        return;
    }
    let args: Vec<String> = std::env::args().collect();
    if let [_, mode, how, folder, hub] = args.as_slice() {
        if mode == "die" {
            die(how, Path::new(folder), hub);
            return;
        }
    }
    let mut deaths = vec![
        ("panic", Outcome::Panic),
        ("thread-panic-then-quit", Outcome::Quit),
        ("exit", Outcome::Quit),
        ("error", Outcome::Error),
    ];
    if cfg!(unix) {
        deaths.extend([
            ("segfault", Outcome::Signal),
            ("thread-segfault", Outcome::Signal),
            ("abort", Outcome::Signal),
            ("stack-overflow", Outcome::Signal),
            ("trap", Outcome::Signal),
            ("sent-segfault", Outcome::Signal),
            ("kill", Outcome::Lost),
            ("kill-while-closing", Outcome::Quit),
            ("terminal-closed", Outcome::Quit),
        ]);
    }
    for (how, outcome) in deaths {
        let report = report_of(how);
        println!("{how}: {:?}, {}", report.outcome, report.reason);
        // Cranelift, which builds our crates here, has no unwinding: any panic is the end there
        let aborted = how == "thread-panic-then-quit" && report.signal.is_some();
        let outcome = if aborted { Outcome::Panic } else { outcome };
        assert_eq!(report.outcome, outcome, "{how}: {report:#?}");
        assert!(report.log.contains("about to die"), "{how}");
        assert_eq!(report.context["state"], "Dying", "{how}");
        match how {
            "panic" => {
                let panic = &report.panics[0];
                assert!(panic.backtrace.contains("die"), "{}", panic.backtrace);
                assert!(panic.location.is_some());
            }
            "thread-panic-then-quit" => assert_eq!(report.panics[0].thread, "worker"),
            "segfault" | "thread-segfault" | "abort" => {
                let frames = report.signal.unwrap().frames;
                assert!(
                    frames.iter().any(|f| f.contains("deaths::die")),
                    "{how}: {frames:#?}"
                );
            }
            _ => {}
        }
    }
    nothing_goes_without_the_players_agreement();
}

fn die(how: &str, folder: &Path, hub: &str) {
    let build = Build {
        version: "1".into(),
        commit: "c".into(),
        dirty: false,
        profile: "test".into(),
    };
    let run = run::start(folder, hub, build).unwrap();
    watcher::start(run);
    run.beat(true);
    run.log("about to die");
    run.tell([("state", "Dying".to_string())]);
    match how {
        "panic" => panic!("boom"),
        "thread-panic-then-quit" => {
            let worker = std::thread::Builder::new().name("worker".into());
            let _ = worker.spawn(|| panic!("in a thread")).unwrap().join();
            run.end(Outcome::Quit, "asked");
        }
        "exit" => std::process::exit(0),
        "error" => {
            run.end(Outcome::Error, "the GPU was lost");
            std::process::exit(1);
        }
        // SAFETY: none, it is the point: this process must die of it
        "segfault" => unsafe { std::ptr::write_volatile(std::ptr::without_provenance_mut(8), 1) },
        "thread-segfault" => {
            // SAFETY: as above
            let worker = std::thread::spawn(|| unsafe {
                std::ptr::write_volatile(std::ptr::without_provenance_mut(8), 1)
            });
            let _ = worker.join();
        }
        "abort" => std::process::abort(),
        "stack-overflow" => {
            std::hint::black_box(deeper(1));
        }
        "kill" | "kill-while-closing" | "terminal-closed" | "trap" | "sent-segfault" => {
            if how == "kill-while-closing" {
                run.closing();
            }
            let pid = std::process::id().to_string();
            let signal = match how {
                "kill" | "kill-while-closing" => "-KILL",
                "terminal-closed" => "-HUP",
                "trap" => "-TRAP",
                _ => "-SEGV",
            };
            Command::new("kill").args([signal, &pid]).status().unwrap();
            std::thread::sleep(Duration::from_secs(10));
        }
        how => unreachable!("{how}"),
    }
}

#[allow(unconditional_recursion)]
fn deeper(n: u64) -> u64 {
    let room = std::hint::black_box([n; 512]);
    deeper(n + 1) + room[(n % 512) as usize]
}

/// Runs a process that dies `how`, and gives its last report.
fn report_of(how: &str) -> RunReport {
    let folder = tempfile::tempdir().unwrap();
    let consent = Consent {
        choice: Choice::On,
        account: None,
        ..Default::default()
    };
    consent.save(folder.path()).unwrap();
    let (hub, runs) = hub();
    start(how, folder.path(), &hub);
    loop {
        let report = runs
            .recv_timeout(Duration::from_secs(60))
            .unwrap_or_else(|_| panic!("{how}: no report came"));
        if report.outcome != Outcome::Running {
            return report;
        }
    }
}

fn start(how: &str, folder: &Path, hub: &str) {
    Command::new(std::env::current_exe().unwrap())
        .args(["die", how])
        .arg(folder)
        .arg(hub)
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
}

fn nothing_goes_without_the_players_agreement() {
    let folder = tempfile::tempdir().unwrap();
    let (hub, runs) = hub();
    start("panic", folder.path(), &hub);
    // the watcher deletes the run, which tells it is done
    let left = folder.path().join("telemetry/runs");
    let mut tries = 0;
    while std::fs::read_dir(&left).unwrap().next().is_some() {
        tries += 1;
        assert!(tries < 300, "the run is still there");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(runs.try_recv().is_err());
    assert!(!folder.path().join("telemetry/spool").exists());
}

/// A stand-in for the hub, and the runs it is sent.
fn hub() -> (String, Receiver<RunReport>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (send, runs) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut bytes = Vec::new();
            let mut part = [0; 65536];
            let (head, length) = loop {
                let read = stream.read(&mut part).unwrap_or(0);
                bytes.extend_from_slice(&part[..read]);
                if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&bytes[..end]).to_lowercase();
                    let length = head
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length: "))
                        .map_or(0, |n| n.trim().parse::<usize>().unwrap());
                    bytes.drain(..end + 4);
                    break (head, length);
                }
                if read == 0 {
                    break (String::new(), 0);
                }
            };
            while bytes.len() < length {
                let read = stream.read(&mut part).unwrap_or(0);
                if read == 0 {
                    break;
                }
                bytes.extend_from_slice(&part[..read]);
            }
            let body = r#"{"id":"00000000-0000-0000-0000-000000000007","key":"k"}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            if head.starts_with("post /v1/telemetry/runs") {
                let json = gunzip_limited(&bytes, 1 << 24).unwrap();
                if send.send(serde_json::from_slice(&json).unwrap()).is_err() {
                    return;
                }
            }
        }
    });
    (url, runs)
}
