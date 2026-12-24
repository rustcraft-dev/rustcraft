//! The black box of `/claude`: what each request of the player to Claude did, written as it
//! happens so that it can be read back after a game, whatever went wrong
//! (`rapports/a-venir/claude-boite-noire/plan.md` of the owner, `docs/how-to/` once it has a
//! reader).
//!
//! A session of the threads (from the first thread of `/claude` to the world closing) is a
//! folder, `<game folder>/agent/sessions/<date>-<world>/`:
//!
//! - `session.json`: the build, the world (seed, mode, difficulty), the models, and once it
//!   closed, what writing cost (`cost`);
//! - `timeline.jsonl`: every line of the session, its long strings cut at `TIMELINE_STRING`;
//! - `requests/<NNNN>/request.json`: a request (`request::Request`), rewritten at each end of a
//!   turn;
//! - `requests/<NNNN>/<src>.jsonl`: the lines of the request from the source `src`, whole
//!   (`claude.jsonl` has every event of Claude Code, arguments and answers of the tools whole).
//!
//! A line is a JSON object: `{"t_ms", "tick", "day", "req", "thread", "src", "ev", ...}`, its
//! own fields after (`req` and `thread` absent when there are none). Lines are written when
//! something happens, never once a tick.
//!
//! The API for the other parts of the server is [`BlackBox`]: a handle, cheap to clone, shared
//! by the threads (`Threads::blackbox`, `AgentBridge::blackbox`) and kept as a resource of the
//! app. [`BlackBox::record`] writes a line for a thread, under the request it works on;
//! [`BlackBox::request_of`] tells that request. Nothing is written while no session is open,
//! and a session that cannot write says so once in the log and writes nothing more.

pub mod effects;
pub mod incident;
pub mod request;
pub mod signals;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, VecDeque};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use bevy::prelude::Resource;
use serde_json::{json, Map, Value};
use shared::claude::ThreadId;

use super::claude::Event;
pub use request::{Origin, Outcome, Request, Setup, TurnEnd};

/// The folder of the sessions, in that of the bridge (`super::AGENT_DIR`).
pub const SESSIONS_DIR: &str = "sessions";
/// The file that tells a session.
pub const SESSION_FILE: &str = "session.json";
/// The file of every line of a session.
pub const TIMELINE_FILE: &str = "timeline.jsonl";
/// The folder of the requests, in that of a session.
pub const REQUESTS_DIR: &str = "requests";
/// The file that tells a request, in its folder.
pub const REQUEST_FILE: &str = "request.json";
/// The sessions kept: the oldest are removed as one starts.
pub const KEPT_SESSIONS: usize = 30;
/// The most bytes the sessions kept may weigh, the one that starts aside.
pub const KEPT_BYTES: u64 = 300 * 1024 * 1024;
/// The longest string of a line in `timeline.jsonl`, in bytes; the files of the requests have
/// them whole.
pub const TIMELINE_STRING: usize = 2048;
/// The files of the requests kept open at once.
const OPEN_FILES: usize = 16;

/// Where a line comes from: the name of its file in the folder of its request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Src {
    /// The request itself: asked, followed, ended.
    Request,
    /// Claude Code: what it read, said, called and was answered, what it cost.
    Claude,
    /// What a tool did besides its answer: its effects on the world.
    Tool,
    /// The world changed.
    World,
    /// What the player did about it.
    Player,
    /// A thread started or stopped.
    Thread,
    /// The brain of a body: goals, plans, needs, targets.
    Brain,
    /// The legs of a body: paths asked, found and refused.
    Legs,
    /// The state of a body: life, food, inventory, damage.
    Body,
    /// The game of the player.
    Client,
}

impl Src {
    pub fn name(self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Claude => "claude",
            Self::Tool => "tool",
            Self::World => "world",
            Self::Player => "player",
            Self::Thread => "thread",
            Self::Brain => "brain",
            Self::Legs => "legs",
            Self::Body => "body",
            Self::Client => "client",
        }
    }
}

/// A line noted where no black box is at hand (a skill, the legs of a body), for the bridge to
/// write under the thread of its body: its source, its event and its fields.
pub type Note = (Src, &'static str, Value);

/// What a session tells of its world, set by the server before it opens.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldInfo {
    pub seed: Option<u32>,
    pub mode: String,
    pub difficulty: String,
    pub solo: bool,
}

/// What writing cost so far in a session: what the server's ticks paid for the black box.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Cost {
    /// The world ticks the session saw (`BlackBox::clock`).
    pub ticks: u64,
    /// The time spent writing, all lines and files.
    pub spent: Duration,
    pub lines: u64,
    pub bytes: u64,
}

impl Cost {
    /// The mean time writing took a tick, in milliseconds.
    pub fn ms_per_tick(&self) -> f64 {
        match self.ticks {
            0 => 0.0,
            ticks => self.spent.as_secs_f64() * 1000.0 / ticks as f64,
        }
    }
}

/// The black box: a handle on the recorder of the session, shared by whatever writes to it.
#[derive(Resource, Clone, Default)]
pub struct BlackBox(Arc<Mutex<Recorder>>);

impl BlackBox {
    fn lock(&self) -> MutexGuard<'_, Recorder> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Writes the line `ev` of `src` for the thread `thread` (none for the server itself), under
    /// the request it works on, if any. `fields` is an object of the line's own fields (another
    /// value is kept as `value`). Nothing when no session is open.
    pub fn record(&self, src: Src, ev: &str, thread: Option<ThreadId>, fields: Value) {
        self.lock().record(src, ev, None, thread, fields);
    }

    /// `record` under the request `req`, whichever thread works on what now: an effect told of
    /// the request that made it (an edit undone later, for one).
    pub fn record_in(
        &self,
        src: Src,
        ev: &str,
        (req, thread): (Option<u32>, Option<ThreadId>),
        fields: Value,
    ) {
        self.lock().record(src, ev, Some(req), thread, fields);
    }

    /// The request the thread `thread` works on, if any.
    pub fn request_of(&self, thread: ThreadId) -> Option<u32> {
        self.lock().session.as_ref()?.current.get(&thread).copied()
    }

    /// The folder of the request `req`, created, for the files that are no lines (pictures):
    /// none when no session is open or it cannot be made.
    pub fn request_dir(&self, req: u32) -> Option<PathBuf> {
        let recorder = self.lock();
        let dir = recorder.session.as_ref()?.request_dir(req);
        std::fs::create_dir_all(&dir).ok().map(|()| dir)
    }

    /// The folder of the session open, if one is.
    pub fn session_dir(&self) -> Option<PathBuf> {
        Some(self.lock().session.as_ref()?.dir.clone())
    }

    pub fn is_open(&self) -> bool {
        self.lock().session.is_some()
    }

    /// The world tick `tick` and the time of the world in days `day` (`ServerTime` over
    /// `DAY_DURATION_IN_TICKS`): the clock of the next lines. Told once a world tick.
    pub fn clock(&self, tick: u64, day: f64) {
        let mut recorder = self.lock();
        if recorder.clock.0 != tick {
            if let Some(session) = recorder.session.as_mut() {
                session.cost.ticks += 1;
            }
        }
        recorder.clock = (tick, day);
    }

    /// The world tick of the next lines.
    pub fn tick(&self) -> u64 {
        self.lock().clock.0
    }

    /// Whether the world of the next session is known.
    pub fn knows_world(&self) -> bool {
        self.lock().world.is_some()
    }

    /// What the next sessions tell of their world.
    pub fn set_world(&self, world: WorldInfo) {
        self.lock().world = Some(world);
    }

    /// What writing cost so far in the session open.
    pub fn cost(&self) -> Option<Cost> {
        Some(self.lock().session.as_ref()?.cost)
    }

    /// The request `req` as told in its file.
    pub fn request(&self, req: u32) -> Option<Request> {
        self.lock().session.as_ref()?.requests.get(&req).cloned()
    }

    /// Opens a session in the folder `bridge_dir` of the bridge for the world `world`, unless
    /// one is open; the oldest sessions kept are removed first (`KEPT_SESSIONS`, `KEPT_BYTES`).
    /// `models` are the models of the parts, as `roles::Models` tells them.
    pub fn open(&self, bridge_dir: &Path, world: &str, models: Value) {
        let mut recorder = self.lock();
        if recorder.session.is_some() || recorder.broken {
            return;
        }
        let root = bridge_dir.join(SESSIONS_DIR);
        prune(&root, KEPT_SESSIONS.saturating_sub(1), KEPT_BYTES);
        let now = shared::utils::unix_time_ms();
        let dir = free_dir(&root, &session_name(now, world));
        let (version, commit, dirty) = crate::perf::telemetry::build();
        let info = recorder.world.clone().unwrap_or_default();
        let head = json!({
            "format": 1,
            "started_at": super::memory::stamp(now),
            "started_unix_ms": now,
            "version": version,
            "commit": commit,
            "dirty": dirty,
            "world": world,
            "seed": info.seed,
            "mode": info.mode,
            "difficulty": info.difficulty,
            "solo": info.solo,
            "models": models,
        });
        let session = Session::new(dir, head);
        recorder.session = Some(session);
        recorder.write_session();
    }

    /// Closes the session open: its file tells when it ended and what writing cost.
    pub fn close(&self) {
        let mut recorder = self.lock();
        let Some(session) = recorder.session.as_mut() else {
            return;
        };
        session.head["ended_at"] = json!(super::memory::stamp(shared::utils::unix_time_ms()));
        recorder.write_session();
        recorder.session = None;
    }

    /// A request begins on the thread `thread`, which works on it from now: its number. `setup`
    /// tells where it comes from and what Claude is sent. A message of the player (or of the
    /// same friend) soon after the last one, or that corrects it (`request::is_follow_up`),
    /// follows it: that one is then corrected.
    pub fn begin(&self, thread: ThreadId, setup: Setup) -> Option<u32> {
        self.lock().begin(thread, setup)
    }

    /// The thread `thread` works on the request `req` from now (an agent started for it).
    pub fn work_on(&self, thread: ThreadId, req: u32) {
        let mut recorder = self.lock();
        let Some(session) = recorder.session.as_mut() else {
            return;
        };
        session.current.insert(thread, req);
        let Some(request) = session.requests.get_mut(&req) else {
            return;
        };
        let new = !request.threads.contains(&thread);
        if new {
            request.threads.push(thread);
        }
        let woken = !std::mem::replace(&mut request.running, true);
        if new || woken {
            recorder.writing(|session| session.write_request(req));
        }
    }

    /// Writes the event `event` of Claude Code in the thread `thread` (`claude.jsonl`); `answered`
    /// is the tool an answer answers and the milliseconds it took. Its cost counts in its
    /// request.
    pub fn claude(&self, thread: ThreadId, event: &Event, answered: Option<(&str, u64)>) {
        let mut recorder = self.lock();
        let Some(session) = recorder.session.as_mut() else {
            return;
        };
        if let Some(request) = session
            .current
            .get(&thread)
            .and_then(|req| session.requests.get_mut(req))
        {
            request.take(event);
        }
        // what a tool that acts did, beside its answer: the call and the answer together
        let acted = match event {
            Event::Called { tool, input } => {
                let calls = session.calls.entry(thread).or_default();
                calls.push_back((tool.clone(), input.clone()));
                None
            }
            Event::Answered { ok, text } => {
                let call = session.calls.get_mut(&thread).and_then(VecDeque::pop_front);
                let request = session
                    .current
                    .get(&thread)
                    .and_then(|req| session.requests.get_mut(req));
                if let (Some((tool, input)), Some(request), false) = (&call, request, *ok) {
                    request.signs.failed(tool, input, text);
                }
                call.filter(|(tool, _)| request::ANSWER_EFFECTS.contains(&tool.as_str()))
                    .map(|(tool, input)| request::answer_effect(&tool, input, *ok, text))
            }
            Event::Ended { .. } | Event::Failed(_) => {
                session.calls.remove(&thread);
                None
            }
            _ => None,
        };
        let (ev, fields) = request::claude_line(event, answered);
        recorder.record(Src::Claude, ev, None, Some(thread), fields);
        if let Some(fields) = acted {
            recorder.record(Src::Tool, "effect", None, Some(thread), fields);
        }
    }

    /// The build `build` of the memory was kept for the request of the thread `thread`, which
    /// its undo later belongs to.
    pub fn note_build(&self, build: &str, thread: ThreadId, fields: Value) {
        let mut recorder = self.lock();
        let Some(session) = recorder.session.as_mut() else {
            return;
        };
        let Some(&req) = session.current.get(&thread) else {
            return;
        };
        session.builds.insert(build.to_string(), req);
        let mut fields = fields;
        fields["build"] = json!(build);
        recorder.record(Src::World, "build_kept", None, Some(thread), fields);
    }

    /// Keeps the incident `kind` of the request of the thread `thread` in
    /// `incidents/NN-<kind>/`: `incident.json` from `incident`, which it completes with the
    /// request and the time, and `cells.ron` (`incident::cells_ron`). None past
    /// `incident::MOST` incidents of a request, or with no request.
    pub fn incident(&self, thread: ThreadId, kind: &str, incident: Value, cells: &str) {
        let mut recorder = self.lock();
        let Some(session) = recorder.session.as_mut() else {
            return;
        };
        let Some(&req) = session.current.get(&thread) else {
            return;
        };
        let t_ms = session.t_ms();
        let Some(request) = session.requests.get_mut(&req) else {
            return;
        };
        if request.signs.incidents >= incident::MOST {
            return;
        }
        request.signs.incidents += 1;
        let name = format!("{:02}-{kind}", request.signs.incidents);
        let dir = session.request_dir(req).join("incidents").join(&name);
        let mut incident = incident;
        incident["req"] = json!(req);
        incident["t_ms"] = json!(t_ms);
        let text = serde_json::to_string_pretty(&incident).unwrap_or_default();
        let bytes = (text.len() + cells.len()) as u64;
        recorder.writing(|session| {
            write_whole(&dir.join("incident.json"), &text)?;
            write_whole(&dir.join("cells.ron"), cells)?;
            session.cost.bytes += bytes;
            Ok(())
        });
        let fields = json!({ "type": kind, "dir": format!("incidents/{name}") });
        recorder.record(Src::Request, "incident", None, Some(thread), fields);
    }

    /// The request that kept the build `build`, if it was kept in this session.
    pub fn build_request(&self, build: &str) -> Option<u32> {
        self.lock().session.as_ref()?.builds.get(build).copied()
    }

    /// Whether the request `req` still runs, and when a turn of it last ended: what `request`
    /// tells, without its copy.
    pub fn request_end(&self, req: u32) -> Option<(bool, Option<u64>)> {
        let recorder = self.lock();
        let request = recorder.session.as_ref()?.requests.get(&req)?;
        Some((request.running, request.end_ms))
    }

    /// A new request took the thread off the request `req`, which ends there unless `busy`, a
    /// thread still at work on it.
    pub fn superseded(&self, req: u32, busy: bool) {
        let mut recorder = self.lock();
        let Some(session) = recorder.session.as_mut() else {
            return;
        };
        let t_ms = session.t_ms();
        let Some(request) = session.requests.get_mut(&req) else {
            return;
        };
        if !request.running || busy {
            return;
        }
        request.running = false;
        request.end_ms = Some(t_ms);
        recorder.writing(|session| session.write_request(req));
    }

    /// The turn of the thread `thread` ended as `end`; `busy` whether a thread still works on its
    /// request. Its request is written again.
    pub fn turn_end(&self, thread: ThreadId, end: TurnEnd, busy: bool) {
        self.lock().turn_end(thread, end, busy);
    }
}

/// What the black box holds: the session open, and what the next one takes.
#[derive(Default)]
struct Recorder {
    session: Option<Session>,
    world: Option<WorldInfo>,
    /// The world tick and the day of the next lines.
    clock: (u64, f64),
    /// A session could not be written: told once in the log, nothing more is.
    broken: bool,
}

struct Session {
    dir: PathBuf,
    start: Instant,
    /// What `session.json` tells.
    head: Value,
    timeline: Option<BufWriter<File>>,
    /// The files of the requests open, the last written last.
    files: VecDeque<((u32, Src), BufWriter<File>)>,
    next_req: u32,
    /// The request each thread works on.
    current: BTreeMap<ThreadId, u32>,
    requests: BTreeMap<u32, Request>,
    cost: Cost,
    /// The request that kept each build of the memory, by its id.
    builds: BTreeMap<String, u32>,
    /// The calls of each thread not answered yet, the oldest first: their tools and arguments.
    calls: BTreeMap<ThreadId, VecDeque<(String, Value)>>,
}

impl Session {
    fn new(dir: PathBuf, head: Value) -> Self {
        Self {
            dir,
            start: Instant::now(),
            head,
            timeline: None,
            files: VecDeque::new(),
            next_req: 1,
            current: BTreeMap::new(),
            requests: BTreeMap::new(),
            cost: Cost::default(),
            builds: BTreeMap::new(),
            calls: BTreeMap::new(),
        }
    }

    fn request_dir(&self, req: u32) -> PathBuf {
        self.dir.join(REQUESTS_DIR).join(format!("{req:04}"))
    }

    fn t_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    /// The file of the lines of `src` in the request `req`, opened if it was not.
    fn file(&mut self, req: u32, src: Src) -> std::io::Result<&mut BufWriter<File>> {
        let key = (req, src);
        if let Some(at) = self.files.iter().position(|(k, _)| *k == key) {
            let entry = self.files.remove(at).expect("found above");
            self.files.push_back(entry);
        } else {
            let dir = self.request_dir(req);
            std::fs::create_dir_all(&dir)?;
            let path = dir.join(format!("{}.jsonl", src.name()));
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?;
            if self.files.len() == OPEN_FILES {
                self.files.pop_front();
            }
            self.files.push_back((key, BufWriter::new(file)));
        }
        Ok(&mut self.files.back_mut().expect("pushed above").1)
    }

    fn timeline(&mut self) -> std::io::Result<&mut BufWriter<File>> {
        if self.timeline.is_none() {
            std::fs::create_dir_all(&self.dir)?;
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(self.dir.join(TIMELINE_FILE))?;
            self.timeline = Some(BufWriter::new(file));
        }
        Ok(self.timeline.as_mut().expect("opened above"))
    }

    /// Writes `line` to the file of its request, whole, and to the timeline, its long strings
    /// cut; flushed at once, for a crash to lose nothing.
    fn write(&mut self, line: &Value, req: Option<u32>, src: Src) -> std::io::Result<()> {
        let text = line.to_string();
        // a signal raised after the request ended (an undo, a later stop) rewrites it
        let mut raised = false;
        if let Some(request) = req.and_then(|req| self.requests.get_mut(&req)) {
            let before = request.signals();
            request.signs.observe(src, line);
            raised = !request.running && request.signals() != before;
        }
        if let Some(req) = req {
            let file = self.file(req, src)?;
            writeln!(file, "{text}")?;
            file.flush()?;
            if raised {
                self.write_request(req)?;
            }
        }
        let short = cut_strings(line.clone(), TIMELINE_STRING).to_string();
        let timeline = self.timeline()?;
        writeln!(timeline, "{short}")?;
        timeline.flush()?;
        self.cost.lines += 1;
        self.cost.bytes += (text.len() + short.len() + 2) as u64;
        Ok(())
    }

    fn write_request(&mut self, req: u32) -> std::io::Result<()> {
        self.weigh(req);
        let Some(request) = self.requests.get(&req) else {
            return Ok(());
        };
        let text = serde_json::to_string_pretty(&request.view()).unwrap_or_default();
        let dir = self.request_dir(req);
        write_whole(&dir.join(REQUEST_FILE), &text)?;
        self.cost.bytes += text.len() as u64;
        Ok(())
    }
}

impl Session {
    /// Tells whether the time or the cost of the request `req`, once ended, is far over those of
    /// the other ended requests of its kind (`signals::over_median`).
    fn weigh(&mut self, req: u32) {
        let Some(request) = self.requests.get(&req).filter(|request| !request.running) else {
            return;
        };
        let kind = request.kind();
        let ms = request
            .end_ms
            .map(|end| end.saturating_sub(request.start_ms));
        let cost = request.cost_usd;
        let others: Vec<&Request> = self
            .requests
            .values()
            .filter(|other| other.req != req && !other.running && other.kind() == kind)
            .collect();
        let times = others
            .iter()
            .filter_map(|other| other.end_ms.map(|end| end.saturating_sub(other.start_ms)))
            .map(|ms| ms as f64)
            .collect();
        let costs = others.iter().map(|other| other.cost_usd).collect();
        let outlier = ms.is_some_and(|ms| signals::over_median(ms as f64, times))
            || signals::over_median(cost, costs);
        if let Some(request) = self.requests.get_mut(&req) {
            request.outlier = outlier;
        }
    }
}

impl Recorder {
    /// Runs `write` on the session open, timed in its cost; a failure breaks the black box.
    fn writing(&mut self, write: impl FnOnce(&mut Session) -> std::io::Result<()>) {
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let start = Instant::now();
        let written = write(session);
        session.cost.spent += start.elapsed();
        if let Err(err) = written {
            bevy::log::warn!(
                "The black box of Claude is not written ({}): {err}",
                session.dir.display()
            );
            self.session = None;
            self.broken = true;
        }
    }

    fn record(
        &mut self,
        src: Src,
        ev: &str,
        req: Option<Option<u32>>,
        thread: Option<ThreadId>,
        fields: Value,
    ) {
        let (tick, day) = self.clock;
        self.writing(|session| {
            let req =
                req.unwrap_or_else(|| thread.and_then(|id| session.current.get(&id).copied()));
            let mut line = Map::new();
            line.insert("t_ms".into(), json!(session.t_ms()));
            line.insert("tick".into(), json!(tick));
            line.insert("day".into(), json!((day * 1000.0).round() / 1000.0));
            if let Some(req) = req {
                line.insert("req".into(), json!(req));
            }
            if let Some(thread) = thread {
                line.insert("thread".into(), json!(thread));
            }
            line.insert("src".into(), json!(src.name()));
            line.insert("ev".into(), json!(ev));
            match fields {
                Value::Object(fields) => {
                    for (key, value) in fields {
                        line.entry(key).or_insert(value);
                    }
                }
                Value::Null => {}
                value => {
                    line.insert("value".into(), value);
                }
            }
            session.write(&Value::Object(line), req, src)
        });
    }

    fn write_session(&mut self) {
        self.writing(|session| {
            let cost = session.cost;
            session.head["cost"] = json!({
                "ticks": cost.ticks,
                "write_ms": cost.spent.as_secs_f64() * 1000.0,
                "ms_per_tick": cost.ms_per_tick(),
                "lines": cost.lines,
                "bytes": cost.bytes,
            });
            session.head["requests"] = json!(session.requests.len());
            let text = serde_json::to_string_pretty(&session.head).unwrap_or_default();
            write_whole(&session.dir.join(SESSION_FILE), &text)
        });
    }

    fn begin(&mut self, thread: ThreadId, setup: Setup) -> Option<u32> {
        let session = self.session.as_mut()?;
        let req = session.next_req;
        session.next_req += 1;
        let t_ms = session.t_ms();
        // the last request of the same asker, which this one may follow
        let last = session
            .requests
            .values()
            .rev()
            .find(|request| request.origin.same_asker(&setup.origin));
        let follows = last
            .filter(|last| {
                let since = (!last.running).then(|| t_ms.saturating_sub(last.last_ms()));
                request::is_follow_up(since, &setup.message)
            })
            .map(|last| last.req);
        let request = Request::new(req, thread, t_ms, setup, follows);
        session.requests.insert(req, request);
        session.current.insert(thread, req);
        let mut fields = json!({
            "origin": session.requests[&req].origin.view(),
            "message": session.requests[&req].message,
        });
        if let Some(follows) = follows {
            fields["follows"] = json!(follows);
            if let Some(last) = session.requests.get_mut(&follows) {
                last.corrected_by = Some(req);
            }
        }
        self.record(Src::Request, "asked", Some(Some(req)), Some(thread), fields);
        if let Some(follows) = follows {
            self.writing(|session| session.write_request(follows));
        }
        self.writing(|session| session.write_request(req));
        self.write_session();
        Some(req)
    }

    fn turn_end(&mut self, thread: ThreadId, end: TurnEnd, busy: bool) {
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let Some(&req) = session.current.get(&thread) else {
            return;
        };
        let t_ms = session.t_ms();
        let Some(request) = session.requests.get_mut(&req) else {
            return;
        };
        request.end_turn(&end, t_ms, busy);
        let fields = json!({ "end": end.name(), "outcome": request.outcome().name() });
        self.record(
            Src::Request,
            "turn_ended",
            Some(Some(req)),
            Some(thread),
            fields,
        );
        self.writing(|session| session.write_request(req));
    }
}

/// The name of the folder of a session started at `ms` (Unix) in the world `world`.
pub(crate) fn session_name(ms: u64, world: &str) -> String {
    let stamp = super::memory::stamp(ms);
    let date: String = stamp
        .trim_end_matches(" UTC")
        .chars()
        .map(|c| if c.is_ascii_digit() { c } else { '-' })
        .collect();
    let world: String = world
        .chars()
        .map(|c| match c.is_alphanumeric() || c == '-' || c == '_' {
            true => c,
            false => '-',
        })
        .take(40)
        .collect();
    match world.trim_matches('-') {
        "" => date,
        world => format!("{date}-{world}"),
    }
}

/// `root/name`, or `root/name-2`... when it is taken.
fn free_dir(root: &Path, name: &str) -> PathBuf {
    let mut dir = root.join(name);
    let mut again = 1;
    while dir.exists() {
        again += 1;
        dir = root.join(format!("{name}-{again}"));
    }
    dir
}

/// Removes from `root` the oldest sessions (by name, which starts with their date) past the
/// `keep` newest, then while they weigh more than `bytes`.
fn prune(root: &Path, keep: usize, bytes: u64) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut sessions: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    sessions.sort();
    let mut sizes: VecDeque<(PathBuf, u64)> = sessions
        .into_iter()
        .map(|dir| {
            let size = weight(&dir);
            (dir, size)
        })
        .collect();
    let mut total: u64 = sizes.iter().map(|(_, size)| size).sum();
    while sizes.len() > keep || (total > bytes && !sizes.is_empty()) {
        let (dir, size) = sizes.pop_front().expect("not empty");
        if let Err(err) = std::fs::remove_dir_all(&dir) {
            bevy::log::warn!(
                "An old session of Claude is not removed ({}): {err}",
                dir.display()
            );
        }
        total = total.saturating_sub(size);
    }
}

/// What the files under `dir` weigh, in bytes.
fn weight(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .filter_map(|entry| entry.ok())
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => weight(&entry.path()),
            _ => entry.metadata().map_or(0, |meta| meta.len()),
        })
        .sum()
}

/// Writes `text` to `file` through a file beside it renamed over it: never read half written.
fn write_whole(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let partial = file.with_extension("partial");
    std::fs::write(&partial, text)?;
    std::fs::rename(&partial, file)
}

/// `value` with each string longer than `most` bytes cut, saying how long it was.
pub fn cut_strings(value: Value, most: usize) -> Value {
    match value {
        Value::String(text) if text.len() > most => {
            let mut end = most;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            Value::String(format!("{}… [{} bytes]", &text[..end], text.len()))
        }
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|item| cut_strings(item, most))
                .collect(),
        ),
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(key, value)| (key, cut_strings(value, most)))
                .collect(),
        ),
        value => value,
    }
}
