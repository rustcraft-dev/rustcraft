//! The reports of `/claude` sent to the hub, on the player's consent (`Consent::claude_on`):
//! each finished request of the black box (`<game folder>/agent/sessions/`, written by the
//! server, `crates/server/src/agent/blackbox/`) is packed into `agent/outbox/`, filtered, then
//! sent to `POST /v1/telemetry/claude`, 20 MB a day at most; the last one sent is kept in clear
//! in `agent/sent/` for the curious player. The contract: `docs/reference/architecture/
//! telemetry.md`, "Claude reports".
//!
//! Only the requests begun after the reports were turned on go (`State::active_since`), and a
//! request is packed once it ended (its `outcome` is no longer `running`) and no message may
//! follow it any more (`FOLLOW_MS` after its end, or its session closed), and again when its
//! `request.json` changes after (a later lot of the black box writes its signals): the hub keeps
//! the last report of a request.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use rustcraft_protocol::telemetry::{gunzip_limited, gzip, TELEMETRY_HEADER};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use web_time::Duration;

use crate::hub::{self, HubLink, Installation};
use crate::scrub::{self, Private};

/// The folder of the bridge of `/claude` in the game folder (`server::agent::AGENT_DIR`).
pub const AGENT_DIR: &str = "agent";
/// The sessions of the black box, in `AGENT_DIR`.
pub const SESSIONS_DIR: &str = "sessions";
/// The reports packed and not sent yet, in `AGENT_DIR`.
pub const OUTBOX_DIR: &str = "outbox";
/// The copy of the last report sent, in `AGENT_DIR`.
pub const SENT_DIR: &str = "sent";
/// The name of that copy.
pub const LAST_SENT: &str = "last-report.json";
/// What the outbox remembers: the id of each session, what was packed of it, what went today.
const STATE_FILE: &str = "state.json";
/// The schema of the reports.
pub const SCHEMA: u64 = 1;
/// The text a friend's message is sent as.
pub const FRIEND_MESSAGE: &str = "message from a friend";
/// How long after a request ended the next message of its asker may still correct it
/// (`server::agent::blackbox::request::FOLLOW_MS`): its outcome is known after.
pub const FOLLOW_MS: i64 = 2 * 60 * 1000;
/// The most bytes sent in a day (UTC).
pub const DAY_BYTES: u64 = 20_000_000;
/// The most lines of each array of a report.
const MAX_LINES: usize = 5000;
/// The most bytes of an image sent.
const MAX_IMAGE: usize = 512 * 1024;
/// The most bytes of a report as sent (the hub takes 4 MiB).
const MAX_REPORT: usize = 4 * 1024 * 1024;
/// What a key of an API is replaced by.
const KEY: &str = "<key>";

/// The folders of the reports of a game folder.
#[derive(Clone, Debug)]
pub struct Folders {
    pub game: PathBuf,
}

impl Folders {
    pub fn new(game_folder: &Path) -> Self {
        Self {
            game: game_folder.to_path_buf(),
        }
    }

    pub fn agent(&self) -> PathBuf {
        self.game.join(AGENT_DIR)
    }

    pub fn sessions(&self) -> PathBuf {
        self.agent().join(SESSIONS_DIR)
    }

    pub fn outbox(&self) -> PathBuf {
        self.agent().join(OUTBOX_DIR)
    }

    pub fn sent(&self) -> PathBuf {
        self.agent().join(SENT_DIR)
    }

    /// The folder of telemetry, which keeps the installation.
    pub fn telemetry(&self) -> PathBuf {
        self.game.join(crate::FOLDER)
    }
}

/// What the outbox remembers, in `state.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// By the folder of a session: the id it is sent with, and the fingerprint of each request
    /// packed (of its `request.json`).
    pub sessions: BTreeMap<String, SessionState>,
    /// The day (since the epoch, UTC) of `sent_bytes`.
    pub day: i64,
    /// The bytes sent that day.
    pub sent_bytes: u64,
    /// Since when the reports go (ms since the epoch): the first packing after the player and
    /// the account agreed, forgotten when they no longer do (`turned_off`). Only the requests
    /// begun since go: turning them on never sends the past.
    pub active_since: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionState {
    pub id: String,
    pub packed: BTreeMap<String, String>,
}

impl State {
    pub fn load(folders: &Folders) -> Self {
        std::fs::read(folders.outbox().join(STATE_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, folders: &Folders) -> io::Result<()> {
        let json = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        crate::write_atomically(&folders.outbox().join(STATE_FILE), &json)
    }

    /// The bytes that may still go today, `now_ms` being now.
    pub fn room_today(&self, now_ms: i64) -> u64 {
        if self.day == day_of(now_ms) {
            DAY_BYTES.saturating_sub(self.sent_bytes)
        } else {
            DAY_BYTES
        }
    }

    fn spend(&mut self, bytes: u64, now_ms: i64) {
        let day = day_of(now_ms);
        if self.day != day {
            self.day = day;
            self.sent_bytes = 0;
        }
        self.sent_bytes += bytes;
    }
}

fn day_of(ms: i64) -> i64 {
    ms.div_euclid(24 * 60 * 60 * 1000)
}

/// What a report says of the game that sends it.
pub use rustcraft_protocol::telemetry::Build;

/// Packs into the outbox each finished request not packed yet (or changed since), with the
/// consent `consent` (`account` or `on`); `now_ms` is now. Returns how many were packed.
pub fn pack(folders: &Folders, consent: &str, build: &Build, now_ms: i64) -> io::Result<usize> {
    let Ok(entries) = std::fs::read_dir(folders.sessions()) else {
        return Ok(0);
    };
    let mut sessions: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    sessions.sort();
    let mut state = State::load(folders);
    let since = *state.active_since.get_or_insert(now_ms);
    let private = scrub::private(&folders.game);
    let mut packed = 0;
    for dir in sessions {
        let name = dir
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let head = read_json(&dir.join("session.json"));
        let closed = head.get("ended_at").is_some_and(|at| !at.is_null());
        let started = head.get("started_unix_ms").and_then(Value::as_i64);
        let Ok(requests) = std::fs::read_dir(dir.join("requests")) else {
            continue;
        };
        let mut requests: Vec<PathBuf> = requests
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.join("request.json").is_file())
            .collect();
        requests.sort();
        for request_dir in requests {
            let Ok(text) = std::fs::read(request_dir.join("request.json")) else {
                continue;
            };
            let Ok(record) = serde_json::from_slice::<Value>(&text) else {
                continue;
            };
            if !finished(&record, closed, started, now_ms) || !begun_since(&record, started, since)
            {
                continue;
            }
            let Some(n) = record.get("req").and_then(Value::as_u64) else {
                continue;
            };
            let fingerprint = fingerprint(&text);
            let session = state.sessions.entry(name.clone()).or_default();
            if session.packed.get(&n.to_string()) == Some(&fingerprint) {
                continue;
            }
            if session.id.is_empty() {
                session.id = uuid::Uuid::new_v4().to_string();
            }
            let id = session.id.clone();
            let report = report(&dir, &request_dir, &head, record, &id, consent, build);
            let report = filtered(report, &private);
            let bytes = gzip(&serde_json::to_vec(&report).map_err(io::Error::other)?);
            if bytes.len() <= MAX_REPORT {
                crate::write_atomically(
                    &folders.outbox().join(format!("{id}-{n}.json.gz")),
                    &bytes,
                )?;
                packed += 1;
            }
            session.packed.insert(n.to_string(), fingerprint);
        }
    }
    state.save(folders)?;
    Ok(packed)
}

/// Forgets since when the reports go, the player or the account no longer agreeing: the next
/// time they do, only the requests begun after go.
pub fn turned_off(folders: &Folders) -> io::Result<()> {
    let mut state = State::load(folders);
    if state.active_since.take().is_none() {
        return Ok(());
    }
    state.save(folders)
}

/// Whether the request of `record` began at `since` or after; one whose session tells not when
/// it began never goes.
fn begun_since(record: &Value, started: Option<i64>, since: i64) -> bool {
    let start = record.get("start_ms").and_then(Value::as_i64);
    started
        .zip(start)
        .is_some_and(|(started, start)| started + start >= since)
}

/// Whether the request of `record` ended and its outcome is known: no message may correct it
/// any more.
fn finished(record: &Value, closed: bool, started: Option<i64>, now_ms: i64) -> bool {
    let outcome = record
        .get("outcome")
        .and_then(Value::as_str)
        .unwrap_or("running");
    if outcome == "running" {
        return false;
    }
    if closed || record.get("corrected_by").is_some_and(|by| !by.is_null()) {
        return true;
    }
    let end = record.get("end_ms").and_then(Value::as_i64);
    match (started, end) {
        (Some(started), Some(end)) => now_ms - (started + end) >= FOLLOW_MS,
        // a session that says not when: once it is closed
        _ => false,
    }
}

fn fingerprint(bytes: &[u8]) -> String {
    // FNV-1a: enough to see that a file changed
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn read_json(path: &Path) -> Value {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Value::Null)
}

/// The JSON lines of `path`, those that are objects, `MAX_LINES` at most.
fn read_lines(path: &Path, keep: impl Fn(&Value) -> bool) -> Vec<Value> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line.is_object() && keep(line))
        .take(MAX_LINES)
        .collect()
}

/// The report of the request of `request_dir`, in the session of `session_dir`, unfiltered.
pub fn report(
    session_dir: &Path,
    request_dir: &Path,
    head: &Value,
    record: Value,
    id: &str,
    consent: &str,
    build: &Build,
) -> Value {
    let n = record.get("req").and_then(Value::as_u64).unwrap_or(0);
    let claude = read_lines(&request_dir.join("claude.jsonl"), |_| true);
    let timeline = read_lines(&session_dir.join("timeline.jsonl"), |line| {
        line.get("req").and_then(Value::as_u64) == Some(n)
    });
    let mut effects = read_lines(&request_dir.join("tool.jsonl"), |line| {
        line.get("ev").and_then(Value::as_str) == Some("effect")
    });
    effects.extend(read_lines(&request_dir.join("world.jsonl"), |_| true));
    effects.extend(read_lines(&request_dir.join("edits.jsonl"), |_| true));
    effects.truncate(MAX_LINES);
    let changed = effects.iter().any(changes_world);

    let started_at = head.get("started_unix_ms").and_then(Value::as_i64);
    let field = |key: &str| record.get(key).cloned().unwrap_or(Value::Null);
    let origin = record
        .pointer("/origin/kind")
        .and_then(Value::as_str)
        .unwrap_or("player");
    let origin = match origin {
        "player_to_agent" => "player",
        other => other,
    };
    let prompt = record
        .get("prompt")
        .filter(|p| p.is_object())
        .map(|prompt| {
            let part = |key| prompt.get(key).and_then(Value::as_str).unwrap_or_default();
            format!("{} {}", part("version"), part("fingerprint"))
                .trim()
                .to_string()
        });
    let signals: Vec<Value> = (record.get("signals").and_then(Value::as_array))
        .map(|signals| {
            signals
                .iter()
                .filter_map(|s| s.as_str().or_else(|| s.get("name").and_then(Value::as_str)))
                .take(16)
                .map(|s| json!(s))
                .collect()
        })
        .unwrap_or_default();
    let request = json!({
        "n": n,
        "follows": field("follows"),
        "thread": field("thread"),
        "origin": origin,
        "kind": kind(&claude, origin, changed),
        "message": field("message"),
        "language": field("lang"),
        "context": field("context"),
        "outcome": outcome(record.get("outcome").and_then(Value::as_str)),
        "started_at_ms": started_at.zip(record.get("start_ms").and_then(Value::as_i64)).map(|(a, b)| a + b),
        "duration_ms": field("ms"),
        "cost_usd": field("cost_usd"),
        "turns": field("turns"),
        "model": field("model"),
        "prompt": prompt,
        "signals": signals,
        "record": record,
    });
    let models = head.get("models").cloned().unwrap_or(json!({}));
    json!({
        "schema": SCHEMA,
        "consent": consent,
        "session": {
            "id": id,
            "started_at_ms": started_at,
            "build": {
                "version": build.version,
                "commit": build.commit,
                "dirty": build.dirty,
                "profile": build.profile,
            },
            "platform": std::env::consts::OS,
            "seed": head.get("seed").cloned().unwrap_or(Value::Null),
            "mode": head.get("mode").cloned().unwrap_or(Value::Null),
            "difficulty": head.get("difficulty").cloned().unwrap_or(Value::Null),
            "models": models,
        },
        "request": request,
        "claude": claude,
        "timeline": timeline,
        "effects": effects,
        "incidents": incidents(request_dir),
        "images": images(request_dir),
    })
}

/// The outcome of the reports for that of `request.json`.
fn outcome(written: Option<&str>) -> &'static str {
    match written {
        Some("done" | "succeeded") => "succeeded",
        Some("corrected") => "corrected",
        Some("failed") => "failed",
        Some("abandoned" | "interrupted") => "abandoned",
        _ => "running",
    }
}

/// The tools that change the world.
const WORLD_TOOLS: [&str; 9] = [
    "build",
    "furnish",
    "terraform",
    "path",
    "scatter",
    "copy_style",
    "undo",
    "undo_build",
    "redo",
];

fn changes_world(effect: &Value) -> bool {
    if effect.get("src").and_then(Value::as_str) == Some("world") {
        return effect.get("ev").and_then(Value::as_str) != Some("edit_undone");
    }
    ["laid", "placed", "changed", "removed"]
        .iter()
        .any(|key| effect.get(*key).and_then(Value::as_u64).unwrap_or(0) > 0)
}

/// The kind of a request, from what its threads called (the contract's order): `play` when
/// Claude took a body, `script`, `propose`, `build` when it changed the world (or called a tool
/// that does), `routine` for a routine or the watch, else `question`.
fn kind(claude: &[Value], origin: &str, changed: bool) -> &'static str {
    let calls: Vec<(&str, &Value)> = claude
        .iter()
        .filter(|line| line.get("ev").and_then(Value::as_str) == Some("called"))
        .map(|line| {
            let tool = line.get("tool").and_then(Value::as_str).unwrap_or_default();
            (tool.rsplit("__").next().unwrap_or(tool), &line["input"])
        })
        .collect();
    let plays = calls.iter().any(|(tool, input)| {
        matches!(*tool, "take_hand" | "body_goal")
            || input.get("op").and_then(Value::as_str) == Some("body_goal")
            || input.get("action").and_then(Value::as_str) == Some("take_hand")
    });
    if plays {
        "play"
    } else if calls.iter().any(|(tool, _)| *tool == "run_script") {
        "script"
    } else if calls.iter().any(|(tool, _)| *tool == "propose") {
        "propose"
    } else if changed || calls.iter().any(|(tool, _)| WORLD_TOOLS.contains(tool)) {
        "build"
    } else if matches!(origin, "routine" | "watch") {
        "routine"
    } else {
        "question"
    }
}

/// The incidents of a request: each `incidents/*/incident.json`, with its `trial.ron` when there
/// is one. Their blocks and their picture stay on the machine.
fn incidents(request_dir: &Path) -> Vec<Value> {
    let Ok(entries) = std::fs::read_dir(request_dir.join("incidents")) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    dirs.sort();
    dirs.into_iter()
        .filter_map(|dir| {
            let mut incident = read_json(&dir.join("incident.json"));
            let fields = incident.as_object_mut()?;
            if let Ok(trial) = std::fs::read_to_string(dir.join("trial.ron")) {
                fields.insert("trial".into(), json!(trial));
            }
            Some(incident)
        })
        .take(MAX_LINES)
        .collect()
}

/// `before.jpg` and `after.jpg` of a request (or of its `world/`), JPEG and small enough.
fn images(request_dir: &Path) -> Vec<Value> {
    ["before", "after"]
        .iter()
        .filter_map(|kind| {
            let bytes = [
                request_dir.join(format!("{kind}.jpg")),
                request_dir.join("world").join(format!("{kind}.jpg")),
            ]
            .iter()
            .find_map(|path| std::fs::read(path).ok())?;
            (bytes.len() <= MAX_IMAGE && bytes.starts_with(&[0xFF, 0xD8, 0xFF]))
                .then(|| json!({ "kind": kind, "jpeg": base64(&bytes) }))
        })
        .collect()
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].iter().enumerate() {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// `report` as it may leave the game: a friend's message replaced wherever it is written
/// (`FRIEND_MESSAGE`), the keys of an API (`sk-ant-…`) and what names the player (their folders,
/// the session of their account: `scrub::private`) taken out of every text.
pub fn filtered(mut report: Value, private: &Private) -> Value {
    let friend = report.pointer("/request/origin").and_then(Value::as_str) == Some("friend");
    let message = report
        .pointer("/request/message")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|message| friend && !message.trim().is_empty());
    walk(&mut report, &mut |text| {
        let mut text = match &message {
            Some(message) => text.replace(message.as_str(), FRIEND_MESSAGE),
            None => text.to_string(),
        };
        text = without_keys(&text);
        scrub::scrub(&text, private)
    });
    if friend {
        report["request"]["message"] = json!(FRIEND_MESSAGE);
        report["request"]["record"]["message"] = json!(FRIEND_MESSAGE);
    }
    report
}

fn walk(value: &mut Value, change: &mut impl FnMut(&str) -> String) {
    match value {
        Value::String(text) => *text = change(text),
        Value::Array(items) => items.iter_mut().for_each(|item| walk(item, change)),
        Value::Object(fields) => {
            let old = std::mem::take(fields);
            *fields = old
                .into_iter()
                .map(|(key, mut item)| {
                    walk(&mut item, change);
                    (change(&key), item)
                })
                .collect::<Map<String, Value>>();
        }
        _ => {}
    }
}

/// `text` without what looks like a key of an API: `sk-ant-` and what follows it of letters,
/// digits, `-` and `_`.
pub fn without_keys(text: &str) -> String {
    const PREFIX: &str = "sk-ant-";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(PREFIX) {
        out.push_str(&rest[..at]);
        let after = &rest[at + PREFIX.len()..];
        let end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .unwrap_or(after.len());
        out.push_str(KEY);
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// What became of a try at sending the outbox.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// Nothing waits any more.
    Empty,
    /// Some wait for tomorrow: the day's bytes are spent.
    DayFull,
    /// The hub did not take them this time: try again later, at least this late.
    Later(Option<Duration>),
    /// The hub refused the consent (403): ask the account again before sending more.
    Refused,
}

/// Sends what the outbox holds, oldest first, with the account of `link`; `now_ms` is now.
pub fn send(folders: &Folders, link: &HubLink, now_ms: i64) -> Sent {
    let Ok(entries) = std::fs::read_dir(folders.outbox()) else {
        return Sent::Empty;
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.to_string_lossy().ends_with(".json.gz"))
        .map(|path| {
            let at = std::fs::metadata(&path)
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            (at, path)
        })
        .collect();
    files.sort();
    let agent = hub::agent();
    let mut state = State::load(folders);
    let mut result = Sent::Empty;
    for (_, file) in files {
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        if bytes.len() as u64 > state.room_today(now_ms) {
            result = Sent::DayFull;
            break;
        }
        match post(&agent, folders, link, &bytes) {
            Posted::Taken => {
                state.spend(bytes.len() as u64, now_ms);
                keep_sent(folders, &bytes);
                let _ = std::fs::remove_file(&file);
            }
            Posted::Drop => {
                let _ = std::fs::remove_file(&file);
            }
            Posted::Refused => {
                let _ = std::fs::remove_file(&file);
                result = Sent::Refused;
                break;
            }
            Posted::Later(after) => {
                result = Sent::Later(after);
                break;
            }
        }
    }
    let _ = state.save(folders);
    result
}

enum Posted {
    Taken,
    Drop,
    Refused,
    Later(Option<Duration>),
}

fn post(agent: &ureq::Agent, folders: &Folders, link: &HubLink, bytes: &[u8]) -> Posted {
    let telemetry = folders.telemetry();
    for _ in 0..2 {
        let installation = match Installation::load(&telemetry, &link.url) {
            Some(installation) => installation,
            None => match hub::register(agent, &telemetry, &link.url) {
                Ok(installation) => installation,
                Err(_) => return Posted::Later(None),
            },
        };
        let mut request = agent
            .post(format!(
                "{}/v1/telemetry/claude",
                rustcraft_protocol::hub_base(&link.url)
            ))
            .header(
                TELEMETRY_HEADER,
                format!("{}:{}", installation.id, installation.key),
            )
            .header("Content-Encoding", "gzip")
            .header("Content-Type", "application/json");
        if let Some(bearer) = &link.bearer {
            request = request.header("Authorization", format!("Bearer {bearer}"));
        }
        let response = match request.send(bytes) {
            Ok(response) => response,
            Err(_) => return Posted::Later(None),
        };
        let retry_after = response
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse::<u64>().ok())
            .map(Duration::from_secs);
        match response.status().as_u16() {
            200..=299 => return Posted::Taken,
            401 => Installation::forget(&telemetry),
            403 => return Posted::Refused,
            400 | 413 | 415 | 422 => return Posted::Drop,
            _ => return Posted::Later(retry_after),
        }
    }
    Posted::Later(None)
}

/// Keeps the report sent in clear in `agent/sent/`, for the player to read.
fn keep_sent(folders: &Folders, bytes: &[u8]) {
    let Ok(json) = gunzip_limited(bytes, 64 * 1024 * 1024) else {
        return;
    };
    let pretty = serde_json::from_slice::<Value>(&json)
        .ok()
        .and_then(|value| serde_json::to_vec_pretty(&value).ok())
        .unwrap_or(json);
    let _ = crate::write_atomically(&folders.sent().join(LAST_SENT), &pretty);
}

#[cfg(test)]
mod tests;
