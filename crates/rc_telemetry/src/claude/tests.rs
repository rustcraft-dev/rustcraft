use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{channel, Receiver};

use super::*;

/// Now, in the tests: well after the requests of `session`.
const NOW: i64 = 1_797_541_380_000 + 60 * 60 * 1000;
const STARTED: i64 = 1_797_541_380_000;

fn build() -> Build {
    Build {
        version: "v0.30".into(),
        commit: "abc".into(),
        dirty: false,
        profile: "release".into(),
    }
}

/// A game folder with a session of the black box, its requests given as `request.json`
/// (with `claude.jsonl` lines each).
struct Game {
    dir: tempfile::TempDir,
}

impl Game {
    fn new(closed: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let session = dir.path().join("agent/sessions/2026-12-17-21-03-my-world");
        std::fs::create_dir_all(&session).unwrap();
        let mut head = json!({
            "format": 1, "started_unix_ms": STARTED, "world": "my-world", "seed": 42,
            "mode": "survival", "difficulty": "normal", "models": {"claude": "opus"},
        });
        if closed {
            head["ended_at"] = json!("2026-12-17 21:30 UTC");
        }
        std::fs::write(session.join("session.json"), head.to_string()).unwrap();
        let game = Self { dir };
        // on since before the session: what it asked goes
        let on = State {
            active_since: Some(STARTED),
            ..State::default()
        };
        on.save(&game.folders()).unwrap();
        game
    }

    fn folders(&self) -> Folders {
        Folders::new(self.dir.path())
    }

    fn session(&self) -> PathBuf {
        self.dir
            .path()
            .join("agent/sessions/2026-12-17-21-03-my-world")
    }

    fn request(&self, record: Value, claude: &[Value]) {
        let n = record["req"].as_u64().unwrap();
        let dir = self.session().join(format!("requests/{n:04}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("request.json"), record.to_string()).unwrap();
        let lines: String = claude.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(dir.join("claude.jsonl"), lines).unwrap();
        let mut timeline =
            std::fs::read_to_string(self.session().join("timeline.jsonl")).unwrap_or_default();
        for line in claude {
            timeline.push_str(&format!("{line}\n"));
        }
        std::fs::write(self.session().join("timeline.jsonl"), timeline).unwrap();
    }

    fn outbox(&self) -> Vec<Value> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(self.folders().outbox())
            .map(|entries| entries.filter_map(Result::ok).map(|e| e.path()).collect())
            .unwrap_or_default();
        files.retain(|path| path.to_string_lossy().ends_with(".json.gz"));
        files.sort();
        files
            .iter()
            .map(|path| {
                let json = gunzip_limited(&std::fs::read(path).unwrap(), 1 << 26).unwrap();
                serde_json::from_slice(&json).unwrap()
            })
            .collect()
    }
}

fn record(n: u64, outcome: &str, end_ms: i64) -> Value {
    json!({
        "req": n, "origin": {"kind": "player"}, "thread": 0, "follows": null,
        "corrected_by": null, "message": format!("build me a hut {n}"), "lang": "en",
        "context": format!("build me a hut {n}\n[Game: {{\"day\": 3}}]"), "outcome": outcome,
        "start_ms": end_ms - 5000, "end_ms": end_ms, "ms": 5000, "turns": 1, "cost_usd": 0.1,
        "model": "opus", "prompt": {"fingerprint": "f00d", "chars": 10, "version": "v0.30"},
        "signals": [],
    })
}

fn line(n: u64, ev: &str, fields: Value) -> Value {
    let mut line = json!({"t_ms": 1000, "tick": 1, "day": 1.0, "req": n, "thread": 0, "src": "claude", "ev": ev});
    line.as_object_mut()
        .unwrap()
        .extend(fields.as_object().unwrap().clone());
    line
}

#[test]
fn a_finished_request_is_packed_once_and_a_running_one_waits() {
    let game = Game::new(false);
    game.request(
        record(1, "done", 10_000),
        &[line(1, "called", json!({"tool": "build", "input": {}}))],
    );
    game.request(record(2, "running", 20_000), &[]);
    assert_eq!(pack(&game.folders(), "account", &build(), NOW).unwrap(), 1);
    let packed = game.outbox();
    assert_eq!(packed.len(), 1);
    assert_eq!(packed[0]["request"]["n"], 1);
    assert_eq!(
        pack(&game.folders(), "account", &build(), NOW).unwrap(),
        0,
        "packed once"
    );
}

#[test]
fn a_request_that_a_message_may_still_correct_waits_until_its_session_closes() {
    let game = Game::new(false);
    let just_ended = NOW - STARTED - FOLLOW_MS / 2;
    game.request(record(1, "done", just_ended), &[]);
    assert_eq!(pack(&game.folders(), "account", &build(), NOW).unwrap(), 0);
    assert_eq!(
        pack(&game.folders(), "account", &build(), NOW + FOLLOW_MS).unwrap(),
        1
    );

    let closed = Game::new(true);
    closed.request(record(1, "done", just_ended), &[]);
    assert_eq!(
        pack(&closed.folders(), "account", &build(), NOW).unwrap(),
        1
    );
}

#[test]
fn a_request_written_again_is_packed_again_in_the_same_session() {
    let game = Game::new(true);
    game.request(record(1, "done", 10_000), &[]);
    pack(&game.folders(), "account", &build(), NOW).unwrap();
    let mut corrected = record(1, "corrected", 10_000);
    corrected["corrected_by"] = json!(2);
    game.request(corrected, &[]);
    assert_eq!(pack(&game.folders(), "account", &build(), NOW).unwrap(), 1);
    let packed = game.outbox();
    let ids: Vec<&Value> = packed.iter().map(|r| &r["session"]["id"]).collect();
    assert!(
        ids.windows(2).all(|w| w[0] == w[1]),
        "one id a session: {ids:?}"
    );
    // the same file: the hub keeps the last report of a request
    assert_eq!(packed.len(), 1);
    assert_eq!(packed[0]["request"]["outcome"], "corrected");
}

#[test]
fn a_report_follows_the_contract_and_never_names_the_world() {
    let game = Game::new(true);
    game.request(
        record(1, "done", 10_000),
        &[
            line(
                1,
                "called",
                json!({"tool": "build", "input": {"name": "hut"}}),
            ),
            line(
                1,
                "answered",
                json!({"tool": "build", "ok": true, "text": "96 blocks"}),
            ),
        ],
    );
    pack(&game.folders(), "on", &build(), NOW).unwrap();
    let report = &game.outbox()[0];
    assert_eq!(report["schema"], SCHEMA);
    assert_eq!(report["consent"], "on");
    assert!(uuid::Uuid::parse_str(report["session"]["id"].as_str().unwrap()).is_ok());
    assert_eq!(report["session"]["seed"], 42);
    assert_eq!(
        report["request"]["outcome"], "succeeded",
        "done is succeeded"
    );
    assert_eq!(report["request"]["kind"], "build");
    assert_eq!(report["request"]["started_at_ms"], STARTED + 5000);
    assert!(report["request"]["record"].is_object());
    assert_eq!(report["claude"].as_array().unwrap().len(), 2);
    assert_eq!(report["timeline"].as_array().unwrap().len(), 2);
    assert!(
        !report.to_string().contains("my-world"),
        "the world is never named"
    );
}

#[test]
fn a_friend_s_message_leaves_as_a_message_from_a_friend_wherever_it_is_written() {
    let game = Game::new(true);
    let mut friend = record(1, "done", 10_000);
    friend["origin"] = json!({"kind": "friend", "name": "Bob"});
    friend["message"] = json!("meet me at my secret base");
    friend["context"] = json!("Bob says: meet me at my secret base\n[Game: {}]");
    game.request(
        friend,
        &[line(
            1,
            "read",
            json!({"text": "Bob says: meet me at my secret base"}),
        )],
    );
    pack(&game.folders(), "account", &build(), NOW).unwrap();
    let report = &game.outbox()[0];
    let text = report.to_string();
    assert!(!text.contains("secret base"), "{text}");
    assert_eq!(report["request"]["message"], FRIEND_MESSAGE);
    assert_eq!(report["request"]["record"]["message"], FRIEND_MESSAGE);
}

#[test]
fn what_looks_like_a_key_or_names_the_player_is_taken_out() {
    let game = Game::new(true);
    let folder = game.dir.path().display().to_string();
    let mut asked = record(1, "done", 10_000);
    asked["message"] = json!("use sk-ant-api03-AbC_d-9xyz please");
    game.request(
        asked,
        &[line(1, "answered", json!({"tool": "read", "ok": false, "text": format!("cannot read {folder}/account.ron")}))],
    );
    pack(&game.folders(), "account", &build(), NOW).unwrap();
    let text = game.outbox()[0].to_string();
    assert!(!text.contains("sk-ant-api03"), "{text}");
    assert!(!text.contains("AbC_d"), "{text}");
    assert!(text.contains("please"), "the words around a key stay");
    assert!(!text.contains(&folder), "{text}");
}

#[test]
fn keys_are_cut_at_their_end() {
    assert_eq!(
        without_keys("a sk-ant-x_y-1 b sk-ant-2."),
        "a <key> b <key>."
    );
    assert_eq!(without_keys("no key"), "no key");
}

#[test]
fn base64_is_the_standard_one() {
    assert_eq!(base64(b""), "");
    assert_eq!(base64(b"f"), "Zg==");
    assert_eq!(base64(b"fo"), "Zm8=");
    assert_eq!(base64(b"foo"), "Zm9v");
    assert_eq!(base64(b"foobar"), "Zm9vYmFy");
}

#[test]
fn only_jpeg_pictures_go_and_the_blocks_of_an_incident_stay() {
    let game = Game::new(true);
    game.request(record(1, "done", 10_000), &[]);
    let dir = game.session().join("requests/0001");
    std::fs::write(dir.join("before.jpg"), [0xFF, 0xD8, 0xFF, 0xD9]).unwrap();
    std::fs::write(dir.join("after.jpg"), b"not a jpeg").unwrap();
    let incident = dir.join("incidents/01-stuck");
    std::fs::create_dir_all(&incident).unwrap();
    std::fs::write(
        incident.join("incident.json"),
        r#"{"type":"stuck","goal":"coal","reason":"shaft"}"#,
    )
    .unwrap();
    std::fs::write(incident.join("cells.ron"), "(cells: [])").unwrap();
    std::fs::write(incident.join("trial.ron"), "(goal: Coal)").unwrap();
    pack(&game.folders(), "account", &build(), NOW).unwrap();
    let report = &game.outbox()[0];
    let images = report["images"].as_array().unwrap();
    assert_eq!(images.len(), 1);
    assert_eq!(images[0]["kind"], "before");
    assert_eq!(report["incidents"][0]["goal"], "coal");
    assert_eq!(report["incidents"][0]["trial"], "(goal: Coal)");
    assert!(
        !report.to_string().contains("cells"),
        "the blocks stay on the machine"
    );
}

/// A stand-in for the hub: registers, answers `status` to each report, and tells what it got.
fn hub(status: u16) -> (String, Receiver<(String, Value)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tell, told) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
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
            let (code, body) = if head.starts_with("post /v1/telemetry/installations") {
                (
                    200,
                    r#"{"id":"00000000-0000-0000-0000-000000000007","key":"k"}"#.to_string(),
                )
            } else {
                let json = gunzip_limited(&bytes, 1 << 26).unwrap();
                let _ = tell.send((head.clone(), serde_json::from_slice(&json).unwrap()));
                (status, "{}".to_string())
            };
            let _ = write!(
                stream,
                "HTTP/1.1 {code} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (url, told)
}

fn packed_game() -> Game {
    let game = Game::new(true);
    game.request(record(1, "done", 10_000), &[]);
    game.request(record(2, "failed", 20_000), &[]);
    pack(&game.folders(), "account", &build(), NOW).unwrap();
    game
}

fn link(url: &str) -> HubLink {
    HubLink {
        url: url.into(),
        bearer: Some("session".into()),
    }
}

#[test]
fn what_the_hub_takes_leaves_the_outbox_and_the_last_is_kept_in_clear() {
    let game = packed_game();
    let (url, told) = hub(200);
    assert_eq!(send(&game.folders(), &link(&url), NOW), Sent::Empty);
    assert!(game.outbox().is_empty());
    let got: Vec<(String, Value)> = told.try_iter().collect();
    assert_eq!(got.len(), 2);
    for (head, report) in &got {
        assert!(head.starts_with("post /v1/telemetry/claude"), "{head}");
        assert!(head.contains("authorization: bearer session"), "{head}");
        assert!(head.contains(&TELEMETRY_HEADER.to_lowercase()), "{head}");
        assert_eq!(report["schema"], SCHEMA);
    }
    let kept: Value =
        serde_json::from_slice(&std::fs::read(game.folders().sent().join(LAST_SENT)).unwrap())
            .unwrap();
    assert_eq!(&kept, &got.last().unwrap().1);
}

#[test]
fn a_hub_that_fails_keeps_the_reports_for_later() {
    let game = packed_game();
    let (url, _told) = hub(503);
    assert!(matches!(
        send(&game.folders(), &link(&url), NOW),
        Sent::Later(_)
    ));
    assert_eq!(game.outbox().len(), 2);
}

#[test]
fn a_refused_consent_drops_the_report_and_stops() {
    let game = packed_game();
    let (url, told) = hub(403);
    assert_eq!(send(&game.folders(), &link(&url), NOW), Sent::Refused);
    assert_eq!(told.try_iter().count(), 1, "nothing more is sent");
    assert_eq!(game.outbox().len(), 1);
}

#[test]
fn the_bytes_of_a_day_are_bounded_and_the_next_day_sends_again() {
    let game = packed_game();
    let full = State {
        day: day_of(NOW),
        sent_bytes: DAY_BYTES,
        ..State::load(&game.folders())
    };
    full.save(&game.folders()).unwrap();
    let (url, told) = hub(200);
    assert_eq!(send(&game.folders(), &link(&url), NOW), Sent::DayFull);
    assert_eq!(told.try_iter().count(), 0);
    let tomorrow = NOW + 24 * 60 * 60 * 1000;
    assert_eq!(send(&game.folders(), &link(&url), tomorrow), Sent::Empty);
    assert!(game.outbox().is_empty());
}

/// Copies the folder `from` into `to`, files and folders.
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn every_finished_request_of_the_reader_s_example_session_packs_to_the_contract() {
    let example =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/dev/tests/claude-sessions");
    let game = tempfile::tempdir().unwrap();
    copy_dir(&example, &game.path().join("agent/sessions"));
    let folders = Folders::new(game.path());
    let on = State {
        active_since: Some(0),
        ..State::default()
    };
    on.save(&folders).unwrap();
    let packed = pack(
        &folders,
        "account",
        &build(),
        NOW + 365 * 24 * 60 * 60 * 1000,
    )
    .unwrap();
    let records: Vec<Value> =
        std::fs::read_dir(example.join("2026-12-17-21-03-test-world/requests"))
            .unwrap()
            .map(|entry| read_json(&entry.unwrap().path().join("request.json")))
            .filter(|record| record["outcome"] != "running")
            .collect();
    assert_eq!(packed, records.len());
    let game = Game { dir: game };
    for report in game.outbox() {
        for key in [
            "session",
            "request",
            "claude",
            "timeline",
            "effects",
            "incidents",
            "images",
        ] {
            assert!(!report[key].is_null(), "{key}");
        }
        if std::env::var_os("SHOW_REPORT").is_some() {
            println!("{}", serde_json::to_string_pretty(&report).unwrap());
        }
    }
}

#[test]
fn turned_on_the_reports_never_send_a_request_begun_before() {
    let game = Game::new(true);
    std::fs::remove_file(game.folders().outbox().join(STATE_FILE)).unwrap();
    // begun 10 s into the session, then turned on at 20 s
    game.request(record(1, "done", 15_000), &[]);
    let turned_on = STARTED + 20_000;
    assert_eq!(
        pack(&game.folders(), "account", &build(), turned_on).unwrap(),
        0
    );
    let mut after = record(2, "done", 40_000);
    after["start_ms"] = json!(25_000);
    game.request(after, &[]);
    assert_eq!(pack(&game.folders(), "account", &build(), NOW).unwrap(), 1);
    let packed = game.outbox();
    assert_eq!(packed.len(), 1);
    assert_eq!(packed[0]["request"]["n"], 2);

    // turned off, then on again: from the new date
    turned_off(&game.folders()).unwrap();
    let mut meanwhile = record(3, "done", 60_000);
    meanwhile["start_ms"] = json!(50_000);
    game.request(meanwhile, &[]);
    assert_eq!(
        pack(&game.folders(), "account", &build(), STARTED + 70_000).unwrap(),
        0
    );
    assert_eq!(
        State::load(&game.folders()).active_since,
        Some(STARTED + 70_000)
    );
}
