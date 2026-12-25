//! The threads of `/claude` in a world: the conversation of the player with Claude
//! (`MAIN_THREAD`), and the agents Claude starts (`start_agent`), each a conversation of its own
//! with Claude Code (`super::claude::Talk`) that does a task in the world. Claude directs: it
//! hands the work over and ends its answer at once, so that the player can always talk to it,
//! and is told the report of each agent as it ends.
//!
//! What each thread does is told to the game as the lines of `shared::claude` (`take_news`).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::Instant;

use bevy::math::{IVec3, Vec3};
use bevy::prelude::Transform;
use serde_json::{json, Value};
use shared::claude::{
    Activity, ClaudeNews, ThreadHead, ThreadId, ThreadLine, ThreadState, MAIN_THREAD,
};

use super::activity::Place;
use super::blackbox::{request, BlackBox, Origin, Setup, Src, TurnEnd};
use super::builds::{self, Record, Zone};
use super::claude::{answer_detail, call_detail, Event, Failure, Launch, Talk, NAME};
use super::mcp::Kit;
use super::memory::{self, Interrupted, Section, Store};
use super::roles::{Role, Settings};
use super::trace::{self, Trace, TraceLog};
use super::{guide, http};

/// The most agents at work at once.
pub const MAX_AGENTS: usize = 4;
/// The longest title of an agent, in characters.
const TITLE_CHARS: usize = 40;
/// How the message that tells Claude the report of an agent starts.
const REPORT: &str = "[Agent ";
/// The longest report of an agent Claude is told, in characters.
const REPORT_CHARS: usize = 4000;
/// The rounds of corrections an inspector may send its agent.
pub const MAX_CORRECTIONS: u32 = 2;

/// Where the threads run and for whom: what starting one takes.
pub struct Desk<'a> {
    /// The player they act as, and the world.
    pub player: &'a str,
    pub world: &'a str,
    /// The folder of the bridge (`super::AGENT_DIR`), which they run in.
    pub dir: &'a Path,
    /// Where the bridge listens, and its token.
    pub url: &'a str,
    pub token: &'a str,
    /// What Claude remembers of the world, kept in its folder: none for a world with no folder.
    pub memory: Option<&'a Store>,
}

/// Where the player's body and eyes were, and where they looked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// The centre of its body, as `Player::position`.
    pub position: Vec3,
    pub camera: Transform,
}

/// Where the player stood and looked as they wrote a message: what the work of a thread is placed
/// from, whatever the player does after (`~` in its commands, `here`, `look`).
#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    pub pose: Pose,
    /// What `here` told then (`super::here_fields`).
    pub here: Value,
}

/// The fields of `here` an anchor keeps for `asked`: where the player stood, looked and aimed.
const ASKED_FIELDS: [&str; 6] = ["feet", "block", "eyes", "look", "facing", "target"];

impl Anchor {
    /// The block the player stood on.
    pub fn block(&self) -> IVec3 {
        self.pose.position.floor().as_ivec3()
    }

    /// Where the player stood, looked and aimed then, for the answer of `here`.
    pub fn asked(&self) -> Value {
        let fields = ASKED_FIELDS
            .iter()
            .filter_map(|field| Some((field.to_string(), self.here.get(*field)?.clone())));
        Value::Object(fields.collect())
    }
}

/// The folder of the MCP configurations of the threads, in that of the bridge.
pub const THREADS_DIR: &str = "threads";

/// The configuration of the MCP server of the thread `id`, in the folder `dir` of the bridge:
/// the bridge, at a path that tells it which thread calls.
pub fn mcp_config_of(dir: &Path, id: ThreadId) -> PathBuf {
    dir.join(THREADS_DIR).join(format!("{id}.json"))
}

impl Desk<'_> {
    /// Writes the MCP configuration of the thread `id`: the bridge, at the path of the kit
    /// `kit`, which serves it the tools of its part only.
    fn write_mcp_config(&self, id: ThreadId, kit: Kit) -> std::io::Result<()> {
        let url = format!("{}{}/{id}{}", self.url, http::MCP_PATH, kit.suffix());
        let config = super::mcp_config(&url, self.token).to_string();
        super::write_whole(&mcp_config_of(self.dir, id), &config, true)
    }
}

/// Why Claude answers: the player wrote to it, or it was woken by the watch, which only lets it
/// tell, or by a routine the player asked for, which lets it act (`super::watch`), or a friend of
/// the host wrote to it, whose right bounds what it does (`super::friends`) until the host or
/// another friend writes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Turn {
    #[default]
    Player,
    Watch,
    Routine(String),
    Friend(String),
}

/// The threads of the world, in the order of their ids.
#[derive(Default)]
pub struct Threads {
    threads: Vec<Thread>,
    /// What the player did past Claude, told to it with the player's next message.
    notes: Vec<String>,
    news: Vec<ClaudeNews>,
    /// The program run instead of the `claude` of the computer: a stand-in, in the tests.
    pub program: Option<PathBuf>,
    /// The agents that ended, stopped or not, whose line the journal of the memory is to get.
    journal: Vec<ThreadId>,
    /// The file of the traces of the threads, from the first thread to `stop_all`.
    log: Option<TraceLog>,
    /// The verdicts of the inspectors since the last `take_verdicts`: the agent inspected, and
    /// whether its work passed.
    verdicts: Vec<(ThreadId, bool)>,
    /// What Claude remembers of the world, which the agents interrupted as it closes are kept in.
    memory: Option<Store>,
    /// When the player last wrote to Claude in this session, Unix time (ms).
    last_asked_ms: Option<u64>,
    /// Why Claude answers now.
    turn: Turn,
    /// What the work for friends cost since the last `take_spent`: their names, and dollars.
    spent: Vec<(String, f64)>,
    /// The black box of the session: each request and what its threads did (`super::blackbox`).
    blackbox: BlackBox,
    /// The world closes: the threads stopped are interrupted, not stopped by the player.
    closing: bool,
}

/// The world closes: the agents at work are interrupted, and the file of the traces gets its
/// summaries.
impl Drop for Threads {
    fn drop(&mut self) {
        self.close();
    }
}

struct Thread {
    head: ThreadHead,
    talk: Talk,
    /// When it last started to work.
    since: Instant,
    /// What it does: the tool it called last, or the text it wrote last.
    doing: String,
    /// The last messages the player wrote to it, `ASKED_KEPT` at most: what they asked for.
    asked: VecDeque<String>,
    /// Where the player was as they asked for its work: as they wrote to Claude for Claude and
    /// the agents it starts then, as they wrote to the agent itself since.
    anchor: Option<Anchor>,
    /// What its edits laid in the world.
    built: Built,
    /// The part it plays, and the tools it is served for it.
    role: Role,
    kit: Kit,
    /// The task it was given, for an agent.
    task: String,
    /// For an agent: the inspector of its work, once one started.
    inspector: Option<ThreadId>,
    /// For an agent: the rounds of corrections its inspector sent it.
    corrections: u32,
    /// For an agent: whether its inspector looks again once it ends.
    recheck: bool,
    /// For an inspector: the agent whose work it looks at.
    inspects: Option<ThreadId>,
    /// For an inspector: whether it sent corrections in the answer under way, its verdict
    /// waiting for them.
    corrected: bool,
    /// What it has cost so far.
    trace: Trace,
    /// For an agent: the cells its edits changed since it last ended, to be undone by name.
    record: Record,
    /// For an agent: the place it builds in, which no other agent builds in while it works.
    zone: Option<Zone>,
    /// For an agent: the id of its build in the memory, once it ended once having built.
    build_id: Option<String>,
    /// For an agent: the friend of the host it was started for, whose right bounds it.
    for_friend: Option<String>,
    /// The fingerprint of its system prompt and its length, for the black box.
    prompt: (String, usize),
    /// The model it runs, none for the default of the CLI.
    model: Option<String>,
}

/// What the edits of a thread laid in the world.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Built {
    /// The edits that ended.
    pub edits: u32,
    /// The blocks they changed.
    pub blocks: u64,
    /// The box around them, both corners included.
    pub area: Option<(IVec3, IVec3)>,
}

impl Built {
    fn add(&mut self, area: Option<(IVec3, IVec3)>, blocks: u64) {
        self.edits += 1;
        self.blocks += blocks;
        if let Some((a, b)) = area {
            self.area = Some(match self.area {
                Some((min, max)) => (min.min(a), max.max(b)),
                None => (a, b),
            });
        }
    }
}

/// The part a thread served `kit` plays.
fn role_of(kit: Kit) -> Role {
    match kit {
        Kit::Claude | Kit::Director => Role::Claude,
        Kit::Builder | Kit::Body => Role::Agent,
        Kit::Inspector => Role::Inspector,
    }
}

/// How many of the player's messages a thread keeps.
const ASKED_KEPT: usize = 4;

/// The words of `text`, in lower case, for a quote of it to be found whatever its spaces.
fn words(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").to_lowercase()
}

impl Thread {
    fn is_agent(&self) -> bool {
        self.role == Role::Agent
    }

    /// Keeps `message`, which the player wrote to it.
    fn keep_asked(&mut self, message: &str) {
        if self.asked.len() == ASKED_KEPT {
            self.asked.pop_front();
        }
        self.asked.push_back(words(message));
    }
}

/// `text` cut at `chars` characters.
fn cut(text: &str, chars: usize) -> String {
    text.trim().chars().take(chars).collect()
}

/// The line of a thread of an event of its conversation, if it has one.
fn line_of(event: &Event) -> Option<ThreadLine> {
    Some(match event {
        Event::Session(_) | Event::Read(_) | Event::Failing | Event::Spent { .. } => return None,
        Event::Text(text) => ThreadLine::Said(text.clone()),
        Event::Called { tool, input } => ThreadLine::Called {
            tool: tool.clone(),
            detail: call_detail(tool, input),
        },
        Event::Answered { ok, text } => ThreadLine::Answered {
            ok: *ok,
            detail: answer_detail(text),
        },
        Event::Ended { ms, turns, .. } => ThreadLine::Ended {
            ms: *ms,
            turns: *turns,
        },
        Event::Failed(failure) => ThreadLine::Failed(failure.lang()),
    })
}

impl Threads {
    fn get(&self, id: ThreadId) -> Option<&Thread> {
        self.threads.get(id as usize)
    }

    /// Whether the thread `id` is at work.
    pub fn is_working(&self, id: ThreadId) -> bool {
        self.get(id).is_some_and(|thread| thread.talk.is_busy())
    }

    /// The conversation of the thread `id`, once Claude Code has told it.
    #[cfg(test)]
    pub fn session_of(&self, id: ThreadId) -> Option<&str> {
        self.get(id)?.talk.session()
    }

    /// Where the player was as they asked the thread `id` for its work, if it is known.
    pub fn anchor(&self, id: ThreadId) -> Option<&Anchor> {
        self.get(id)?.anchor.as_ref()
    }

    /// Whether a thread is at work.
    pub fn any_working(&self) -> bool {
        self.threads.iter().any(|thread| thread.talk.is_busy())
    }

    /// Whether the player wrote `quote` to the thread `id` in their last messages.
    pub fn was_asked(&self, id: ThreadId, quote: &str) -> bool {
        let quote = words(quote);
        !quote.is_empty()
            && self
                .get(id)
                .is_some_and(|thread| thread.asked.iter().any(|asked| asked.contains(&quote)))
    }

    /// Whether an agent is at work, but the thread `but`.
    pub fn another_agent_works(&self, but: Option<ThreadId>) -> bool {
        self.threads
            .iter()
            .any(|thread| thread.is_agent() && Some(thread.head.id) != but && thread.talk.is_busy())
    }

    /// What the game is to be told of the threads since the last call.
    pub fn take_news(&mut self) -> Vec<ClaudeNews> {
        std::mem::take(&mut self.news)
    }

    /// Tells the game that the thread `id` works at `place`.
    pub fn activity(&mut self, id: ThreadId, place: Place) {
        self.news.push(ClaudeNews::Activity(Activity {
            thread: id,
            kind: place.kind,
            at: place.at.to_array(),
            area: place.area.map(|(a, b)| (a.to_array(), b.to_array())),
        }));
    }

    fn tell(&mut self, id: ThreadId, line: ThreadLine) {
        self.news.push(ClaudeNews::Line { thread: id, line });
    }

    fn set_state(&mut self, id: ThreadId, state: ThreadState) {
        let Some(thread) = self.threads.get_mut(id as usize) else {
            return;
        };
        if thread.head.state != state {
            thread.head.state = state;
            if state == ThreadState::Working {
                thread.since = Instant::now();
                thread.doing.clear();
            }
            self.news.push(ClaudeNews::Thread(thread.head.clone()));
        }
    }

    fn add(
        &mut self,
        (title, kit): (String, Kit),
        system: String,
        (session, req): (Option<String>, Option<u32>),
        desk: &Desk,
    ) -> ThreadId {
        let id = self.threads.len() as ThreadId;
        let role = role_of(kit);
        let settings = Settings::load(desk.dir);
        let model = settings.model(role);
        let prompt = (request::fingerprint(&system), system.chars().count());
        let models = serde_json::to_value(&settings.models).unwrap_or_default();
        self.blackbox.open(desk.dir, desk.world, models);
        if let Some(req) = req {
            self.blackbox.work_on(id, req);
        }
        self.blackbox.record(
            Src::Thread,
            "started",
            Some(id),
            json!({
                "role": trace::role_name(role),
                "title": title,
                "model": model,
                "prompt": prompt.0,
                "resumes": session,
            }),
        );
        let head = ThreadHead {
            id,
            title,
            state: ThreadState::Working,
        };
        self.news.push(ClaudeNews::Thread(head.clone()));
        self.threads.push(Thread {
            head,
            talk: Talk::new(Launch {
                program: self.program.clone(),
                dir: desk.dir.to_path_buf(),
                mcp_config: mcp_config_of(desk.dir, id),
                system,
                // Claude answers at once; the agents that ended give their memory back
                stays: id == MAIN_THREAD,
                session,
                model: model.clone(),
            }),
            since: Instant::now(),
            doing: String::new(),
            asked: VecDeque::new(),
            anchor: None,
            built: Built::default(),
            role,
            kit,
            task: String::new(),
            inspector: None,
            corrections: 0,
            recheck: false,
            inspects: None,
            corrected: false,
            trace: Trace::default(),
            record: Record::default(),
            zone: None,
            build_id: None,
            for_friend: None,
            prompt,
            model,
        });
        self.log.get_or_insert_with(|| TraceLog::new(desk.dir));
        if self.memory.is_none() {
            self.memory = desk.memory.cloned();
        }
        id
    }

    /// Sends `message` to the thread `id`, which then works. A failure to start is a line of
    /// the thread too.
    fn send(&mut self, id: ThreadId, message: String, desk: &Desk) -> Result<(), Failure> {
        let Some(thread) = self.threads.get_mut(id as usize) else {
            return Ok(());
        };
        let sent = desk
            .write_mcp_config(id, thread.kit)
            .map_err(Failure::from)
            .and_then(|()| thread.talk.say(message));
        match &sent {
            Ok(()) => self.set_state(id, ThreadState::Working),
            Err(failure) => {
                self.tell(id, ThreadLine::Failed(failure.lang()));
                self.set_state(id, ThreadState::Failed);
                let why = format!("{failure:?}");
                let fields = json!({ "why": why });
                self.blackbox
                    .record(Src::Thread, "not_sent", Some(id), fields);
                let busy = self.request_busy(id);
                self.blackbox.turn_end(id, TurnEnd::Failed(why), busy);
            }
        }
        sent
    }

    /// Whether a thread is at work on the request of the thread `id`.
    fn request_busy(&self, id: ThreadId) -> bool {
        let Some(req) = self.blackbox.request_of(id) else {
            return false;
        };
        self.threads.iter().any(|thread| {
            thread.talk.is_busy() && self.blackbox.request_of(thread.head.id) == Some(req)
        })
    }

    /// A request begins on the thread `id`: `message` from `origin`, sent as `context`.
    fn begin_request(
        &mut self,
        id: ThreadId,
        (origin, message, context): (Origin, &str, &str),
        desk: &Desk,
    ) {
        let Some(thread) = self.get(id) else {
            return;
        };
        let memory_bytes = desk.memory.and_then(|store| {
            let file = store.dir.join(memory::MEMORY_FILE);
            std::fs::metadata(file).ok().map(|meta| meta.len())
        });
        let setup = Setup {
            origin,
            message: message.to_string(),
            context: context.to_string(),
            title: thread.head.title.clone(),
            memory_bytes,
            prompt: Some(thread.prompt.clone()),
            model: thread.model.clone(),
            settings: serde_json::to_value(Settings::load(desk.dir)).unwrap_or_default(),
        };
        let before = self.blackbox.request_of(id);
        self.blackbox.begin(id, setup);
        // the request the thread worked on ends there, unless another thread still works on it
        if let Some(before) = before {
            let busy = self.threads.iter().any(|thread| {
                thread.head.id != id
                    && thread.talk.is_busy()
                    && self.blackbox.request_of(thread.head.id) == Some(before)
            });
            self.blackbox.superseded(before, busy);
        }
    }

    /// The black box of the session (`super::blackbox`), for whatever else writes to it.
    pub fn blackbox(&self) -> &BlackBox {
        &self.blackbox
    }

    /// Hands Claude the message `message` of the player, who is where `anchor` tells, with what
    /// the agents do.
    pub fn ask(
        &mut self,
        message: &str,
        anchor: Option<Anchor>,
        desk: &Desk,
    ) -> Result<(), Failure> {
        self.open_claude(desk);
        self.turn = Turn::Player;
        self.ask_opened(message, None, anchor, desk)
    }

    /// Hands Claude the message `message` of the friend `name` of the host, whose right is
    /// `right`, from where `anchor` tells: Claude works for them until the host or another friend
    /// writes, and the server bounds what it does by their right.
    pub fn ask_as_friend(
        &mut self,
        (name, right): (&str, shared::claude::FriendRight),
        message: &str,
        anchor: Option<Anchor>,
        desk: &Desk,
    ) -> Result<(), Failure> {
        self.open_claude(desk);
        self.turn = Turn::Friend(name.to_string());
        self.ask_opened(message, Some((name, right)), anchor, desk)
    }

    /// The friend of the host the thread `id` works for, if it does: Claude while a friend's
    /// message is its turn, an agent started then, and the inspector of such an agent.
    pub fn for_friend(&self, id: ThreadId) -> Option<&str> {
        let thread = self.get(id)?;
        match thread.role {
            Role::Claude => match &self.turn {
                Turn::Friend(name) => Some(name.as_str()),
                _ => None,
            },
            Role::Agent => thread.for_friend.as_deref(),
            Role::Inspector => self.get(thread.inspects?)?.for_friend.as_deref(),
        }
    }

    /// What the work for friends cost since the last call: their names, and dollars.
    pub fn take_spent(&mut self) -> Vec<(String, f64)> {
        std::mem::take(&mut self.spent)
    }

    /// Whether Claude was started in this session.
    pub fn has_claude(&self) -> bool {
        !self.threads.is_empty()
    }

    /// Why Claude answers now.
    pub fn turn(&self) -> &Turn {
        &self.turn
    }

    /// Wakes Claude with `text`, for `turn`: the watch or a routine (`super::watch`). Claude is
    /// started if it was not, with what it remembers: only a routine does that.
    pub fn wake(&mut self, text: &str, turn: Turn, desk: &Desk) -> Result<(), Failure> {
        self.open_claude(desk);
        self.turn = turn;
        let mut message = String::new();
        for note in self.notes.drain(..) {
            message.push_str(&note);
            message.push('\n');
        }
        message.push_str(text);
        let origin = match &self.turn {
            Turn::Player => Origin::Player,
            Turn::Watch => Origin::Watch,
            Turn::Routine(name) => Origin::Routine(name.clone()),
            Turn::Friend(name) => Origin::Friend(name.clone()),
        };
        self.begin_request(MAIN_THREAD, (origin, text, &message), desk);
        self.send(MAIN_THREAD, message, desk)
    }

    /// Starts Claude, if it was not, with what it remembers of the world and the conversation it
    /// had in it.
    fn open_claude(&mut self, desk: &Desk) {
        if self.threads.is_empty() {
            // what Claude remembers of the world, and the conversation it had in it
            let settings = Settings::load(desk.dir);
            let mut system = guide::claude(desk.player, desk.world, settings.direct_cells);
            let remembered = desk.memory.map(Store::load).unwrap_or_default();
            if !remembered.is_empty() {
                system.push_str(&format!(
                    "\n\nWhat you remember of this world (its file, which the player may edit \
                     too; change it with `remember`):\n{}",
                    remembered.for_claude()
                ));
            }
            let interrupted = desk.memory.map(Store::interrupted).unwrap_or_default();
            if !interrupted.is_empty() {
                let agents: Vec<String> = interrupted
                    .iter()
                    .map(|agent| {
                        format!(
                            "\"{}\" (its task: {}; it was at: {}; it cost ${:.2})",
                            agent.title,
                            cut(&agent.task, REPORT_CHARS / 8),
                            agent.doing,
                            agent.cost_usd
                        )
                    })
                    .collect();
                self.notes.push(format!(
                    "[When the world closed, agents were interrupted at work: {}. Offer the \
                     player to take them up again: `start_agent` with the same `title` and \
                     `resume: true` goes on where it was]",
                    agents.join("; ")
                ));
            }
            let session = desk.memory.and_then(Store::session);
            if session.is_some() || !remembered.is_empty() {
                // what happened since the last talk, told by the game, without a call of the
                // model
                let last = desk.memory.and_then(Store::last_talk);
                self.notes
                    .push(return_note(&remembered, last, now_ms(), true));
            }
            let kit = match settings.direct_cells {
                0 => Kit::Director,
                _ => Kit::Claude,
            };
            self.add((NAME.to_string(), kit), system, (session, None), desk);
        }
    }

    fn ask_opened(
        &mut self,
        message: &str,
        friend: Option<(&str, shared::claude::FriendRight)>,
        anchor: Option<Anchor>,
        desk: &Desk,
    ) -> Result<(), Failure> {
        // back after a long time away in the same session: told what happened meanwhile, once
        let now = now_ms();
        if let Some(last) = self.last_asked_ms {
            if now.saturating_sub(last) >= RETURN_AFTER_MS {
                let remembered = desk.memory.map(Store::load).unwrap_or_default();
                self.notes
                    .push(return_note(&remembered, Some(last), now, false));
            }
        }
        self.last_asked_ms = Some(now);
        if let Some(store) = desk.memory {
            if let Err(err) = store.talked(now) {
                bevy::log::warn!("The time of the talk is not kept: {err}");
            }
        }
        let line = match friend {
            Some((by, _)) => ThreadLine::FriendAsked {
                by: by.to_string(),
                text: message.to_string(),
            },
            None => ThreadLine::Asked(message.to_string()),
        };
        self.tell(MAIN_THREAD, line);
        // the suggestions of the answer before are gone
        self.news.push(ClaudeNews::Chips {
            thread: MAIN_THREAD,
            chips: Vec::new(),
        });
        let claude = &mut self.threads[MAIN_THREAD as usize];
        // the words of the host only: a friend's never let Claude move them (`was_asked`)
        if friend.is_none() {
            claude.keep_asked(message);
        }
        // what Claude builds itself is counted from each message of the player
        claude.built = Built::default();
        let mut text = String::new();
        for note in self.notes.drain(..) {
            text.push_str(&note);
            text.push('\n');
        }
        let here = anchor.as_ref().map(|anchor| anchor.here.clone());
        let mut game = json!({ "here": here.unwrap_or_default(), "agents": self.agents() });
        if let Some((by, right)) = friend {
            let right = super::friends::right_word(right);
            game["asker"] = json!(by);
            game["right"] = json!(right);
            text.push_str(&format!("[Friend {by}, right {right}] "));
        }
        text.push_str(&format!("{message}\n[Game: {game}]"));
        self.threads[MAIN_THREAD as usize].anchor = anchor;
        let origin = match friend {
            Some((by, _)) => Origin::Friend(by.to_string()),
            None => Origin::Player,
        };
        self.begin_request(MAIN_THREAD, (origin, message, &text), desk);
        self.send(MAIN_THREAD, text, desk)
    }

    /// Tells Claude what happened in the game (`text`, between brackets), if it talks with the
    /// player: it reads it between two calls of its tools, or answers it at once.
    pub fn tell_claude(&mut self, text: &str, desk: &Desk) -> Result<(), Failure> {
        if self.threads.is_empty() {
            return Ok(());
        }
        // what answers the player's requests: Claude acts on it again, once a watch was answered
        if !self.is_working(MAIN_THREAD) {
            self.turn = Turn::Player;
        }
        self.send(MAIN_THREAD, text.to_string(), desk)
    }

    /// Tells the thread `id` what happened in the game (`text`, between brackets), if it is at
    /// work: it reads it between two calls of its tools.
    pub fn tell_thread(&mut self, id: ThreadId, text: &str, desk: &Desk) -> Result<(), Failure> {
        if !self.is_working(id) {
            return Ok(());
        }
        self.send(id, text.to_string(), desk)
    }

    /// The agents, for Claude: what each does, or how it ended.
    fn agents(&self) -> Vec<Value> {
        self.threads
            .iter()
            .filter(|thread| thread.is_agent())
            .map(|thread| {
                let mut view = json!({
                    "agent": thread.head.id,
                    "title": thread.head.title,
                    "state": state_name(thread.head.state),
                });
                if thread.head.state == ThreadState::Working {
                    view["seconds"] = json!(thread.since.elapsed().as_secs());
                    view["doing"] = json!(thread.doing);
                    if let Some((min, max)) = thread.zone {
                        view["zone"] = json!([min.to_array(), max.to_array()]);
                    }
                }
                view
            })
            .collect()
    }

    /// Shows the player Claude's plan `steps` (`super::plan`).
    pub fn plan(&mut self, steps: &[super::plan::Step]) -> Result<Value, String> {
        let agents: Vec<(ThreadId, &str)> = self
            .threads
            .iter()
            .filter(|thread| thread.is_agent())
            .map(|thread| (thread.head.id, thread.head.title.as_str()))
            .collect();
        let news = super::plan::news(steps, &agents)?;
        self.news.push(news);
        Ok(json!({}))
    }

    /// Why no more agent can start or go on, if it cannot.
    fn full(&self) -> Option<String> {
        let agents = self.threads.iter().filter(|thread| thread.is_agent());
        let working = agents.filter(|thread| thread.talk.is_busy()).count();
        (working >= MAX_AGENTS).then(|| {
            format!("{working} agents work already, the most at once: wait for one to end")
        })
    }

    /// Starts an agent on `task`, named `title`: its id. With `body`, it plays a body of its own
    /// and is served the `body_` tools; without, the tools of the work only. With `resume`, it
    /// is the agent of that title that the closing of the world interrupted, which goes on in
    /// its conversation, told `task` if any.
    pub fn start_agent(
        &mut self,
        (title, task): (&str, &str),
        (body, resume, zone): (bool, bool, Option<Zone>),
        desk: &Desk,
    ) -> Result<ThreadId, String> {
        let (title, task) = (cut(title, TITLE_CHARS), task.trim());
        if title.is_empty() || (task.is_empty() && !resume) {
            return Err("an agent takes a title and a task".into());
        }
        if let Some(full) = self.full() {
            return Err(full);
        }
        let resumed = match resume {
            true => Some(
                desk.memory
                    .and_then(|store| store.take_interrupted(&title))
                    .ok_or_else(|| format!("no agent \"{title}\" was interrupted"))?,
            ),
            false => None,
        };
        // the agent works from where the player was as they wrote to Claude
        let anchor = self.anchor(MAIN_THREAD).cloned();
        let system = guide::agent(desk.player, desk.world);
        let session = resumed.as_ref().and_then(|agent| agent.session.clone());
        let kit = match body {
            true => Kit::Body,
            false => Kit::Builder,
        };
        // it works on the request Claude answers
        let req = self.blackbox.request_of(MAIN_THREAD);
        let id = self.add((title, kit), system, (session.clone(), req), desk);
        // what it was asked: its task, and what is asked anew
        let whole = match &resumed {
            Some(agent) if !task.is_empty() => format!("{}\n{task}", agent.task),
            Some(agent) => agent.task.clone(),
            None => task.to_string(),
        };
        self.threads[id as usize].task = whole.clone();
        // started for the friend whose message Claude answers: bound by their right
        if let Turn::Friend(name) = &self.turn {
            self.threads[id as usize].for_friend = Some(name.clone());
        }
        self.threads[id as usize].zone = zone.map(|(a, b)| (a.min(b), a.max(b)));
        let task = match (&resumed, session) {
            // its conversation has its task already
            (Some(agent), Some(_)) => format!(
                "[Game: the world closed while you worked on your task, and opened again: go \
                 on where you were (you were at: {}); read what is built before you build on \
                 it]\n{task}",
                agent.doing
            ),
            _ => whole,
        };
        let task = task.trim();
        self.tell(id, ThreadLine::Asked(task.to_string()));
        let here = anchor.as_ref().map(|anchor| anchor.here.clone());
        let mut game = json!({ "here": here.unwrap_or_default() });
        // the places the player named and their tastes
        let remembered = desk.memory.map(Store::load).unwrap_or_default();
        let near = zone.map(|(a, _)| a).or(anchor.as_ref().map(Anchor::block));
        if let Some(memory) = remembered.for_agents(near.map(|at| at.to_array())) {
            game["memory"] = memory;
        }
        let text = format!("{task}\n[Game: {game}]");
        self.threads[id as usize].anchor = anchor;
        match self.send(id, text, desk) {
            Ok(()) => Ok(id),
            Err(failure) => Err(format!("the agent could not start: {failure:?}")),
        }
    }

    /// Writes `message` to the agent `id`, at work or done; `by_player` when the player does, past
    /// Claude, which is told with the player's next message, from where they are then: the
    /// agent's work is placed from there since, the message telling it (`[Game: ...]`).
    pub fn tell_agent(
        &mut self,
        id: ThreadId,
        message: &str,
        by_player: Option<Option<Anchor>>,
        desk: &Desk,
    ) -> Result<(), String> {
        self.write_agent(id, message, by_player, true, desk)
    }

    /// `tell_agent`; `for_claude` when Claude writes, the agent working on the request Claude
    /// answers from then (an inspector's corrections leave it on its own).
    fn write_agent(
        &mut self,
        id: ThreadId,
        message: &str,
        by_player: Option<Option<Anchor>>,
        for_claude: bool,
        desk: &Desk,
    ) -> Result<(), String> {
        let message = message.trim();
        let title = match self.get(id) {
            Some(thread) if thread.is_agent() => thread.head.title.clone(),
            _ => return Err(format!("no agent {id}")),
        };
        if message.is_empty() {
            return Err("the message is empty".into());
        }
        if let Some(full) = self.full().filter(|_| !self.is_working(id)) {
            return Err(full);
        }
        self.tell(id, ThreadLine::Asked(message.to_string()));
        let mut text = message.to_string();
        if let Some(anchor) = by_player {
            let thread = &mut self.threads[id as usize];
            thread.keep_asked(message);
            if let Some(anchor) = anchor {
                let game = json!({ "here": anchor.here });
                text.push_str(&format!("\n[Game: {game}]"));
                thread.anchor = Some(anchor);
            }
            self.notes.push(format!(
                "[The player wrote to agent {id} \"{title}\": {message}]"
            ));
            self.begin_request(id, (Origin::PlayerToAgent, message, &text), desk);
        } else if let Some(req) = self.blackbox.request_of(MAIN_THREAD).filter(|_| for_claude) {
            self.blackbox.work_on(id, req);
        }
        self.send(id, text, desk)
            .map_err(|failure| format!("the agent could not go on: {failure:?}"))
    }

    /// Stops the thread `id` where it is, if it is at work; `by_player` as for `tell_agent`.
    pub fn stop(&mut self, id: ThreadId, by_player: bool) -> bool {
        let rate = Trace::rate(self.threads.iter().map(|thread| &thread.trace));
        let Some(thread) = self.threads.get_mut(id as usize) else {
            return false;
        };
        if !thread.talk.is_busy() {
            return false;
        }
        let unread = thread.talk.stop();
        let line = thread.trace.stopped(rate);
        let cost_usd = line.get("cost_usd").and_then(Value::as_f64);
        let (by, end) = match (self.closing, by_player) {
            (true, _) => ("closing", TurnEnd::Closed { cost_usd }),
            (false, true) => ("player", TurnEnd::Stopped { cost_usd }),
            (false, false) => ("claude", TurnEnd::Halted { cost_usd }),
        };
        let mut fields = line.clone();
        fields["by"] = json!(by);
        fields["unread"] = json!(unread);
        if let Some(fields) = fields.as_object_mut() {
            fields.remove("event");
        }
        if let Some(log) = self.log.as_mut() {
            log.write((id, thread.role, &thread.head.title), line);
        }
        if thread.is_agent() {
            if by_player {
                let title = &thread.head.title;
                let note = format!("[The player stopped agent {id} \"{title}\"]");
                self.notes.push(note);
            }
            self.journal.push(id);
        } else {
            // what the player asked is stopped, not the reports of the agents that ended
            let reports = unread
                .into_iter()
                .filter(|text| text.starts_with(REPORT) || text.starts_with(super::BODY_NEWS));
            self.notes.extend(reports);
        }
        self.tell(id, ThreadLine::Stopped);
        self.set_state(id, ThreadState::Stopped);
        self.blackbox
            .record(Src::Claude, "stopped", Some(id), fields);
        if by_player {
            self.blackbox
                .record(Src::Player, "stop", Some(id), json!({}));
        }
        let busy = self.request_busy(id);
        self.blackbox.turn_end(id, end, busy);
        true
    }

    /// Stops every thread, and the process of Claude that waits for a message; writes the
    /// summary of each in the file of the traces, which the next thread starts anew.
    pub fn stop_all(&mut self) {
        for id in 0..self.threads.len() {
            if !self.stop(id as ThreadId, true) {
                self.threads[id].talk.stop();
            }
        }
        self.close_log();
    }

    /// The world closes, or the bridge: the agents at work are interrupted, kept in the memory of
    /// the world with their tasks, where they were, their conversations and what they cost
    /// (their last answer estimated), for Claude to be told when it opens again and to take
    /// them up; then every thread stops.
    pub fn close(&mut self) {
        self.closing = true;
        let at = memory::stamp(shared::utils::unix_time_ms());
        let working: Vec<ThreadId> = self
            .threads
            .iter()
            .filter(|thread| thread.is_agent() && thread.talk.is_busy())
            .map(|thread| thread.head.id)
            .collect();
        let mut interrupted = Vec::new();
        for &id in &working {
            self.stop(id, false);
            let thread = &self.threads[id as usize];
            interrupted.push(Interrupted {
                title: thread.head.title.clone(),
                task: thread.task.clone(),
                doing: thread.doing.clone(),
                session: thread.talk.session().map(str::to_string),
                cost_usd: thread.trace.view().cost_usd,
                at: at.clone(),
            });
        }
        // their lines of the journal tell they were interrupted; their builds are kept
        let ended = std::mem::take(&mut self.journal);
        if let Some(store) = self.memory.clone() {
            self.keep_builds(&store, &ended);
        }
        if let Some(store) = &self.memory {
            if let Err(err) = store.interrupt(interrupted) {
                bevy::log::warn!("The interrupted agents are not kept: {err}");
            }
        }
        self.stop_all();
        self.closing = false;
    }

    /// Writes the summary of each thread in the file of the traces, and closes it.
    fn close_log(&mut self) {
        if let Some(mut log) = self.log.take() {
            for thread in &self.threads {
                let line = trace::summary(&thread.trace.view());
                log.write((thread.head.id, thread.role, &thread.head.title), line);
            }
        }
        self.blackbox.close();
    }

    /// What each thread has cost so far: its id, its part, its title and its trace.
    pub fn traces(&self) -> Vec<(ThreadId, Role, String, shared::claude::ThreadTrace)> {
        let threads = self.threads.iter();
        threads
            .map(|t| (t.head.id, t.role, t.head.title.clone(), t.trace.view()))
            .collect()
    }

    /// The file the traces of this session are written to, once a thread started.
    pub fn trace_file(&self) -> Option<&Path> {
        self.log.as_ref().map(TraceLog::path)
    }

    /// Takes what the threads did since the last call, and tells Claude the reports of the
    /// agents that ended. Returns what Claude did itself, for the chat.
    pub fn poll(&mut self, desk: &Desk) -> Vec<Event> {
        let mut claude = Vec::new();
        let mut reports = Vec::new();
        for index in 0..self.threads.len() {
            let id = self.threads[index].head.id;
            let friend = self.for_friend(id).map(str::to_string);
            let thread = &mut self.threads[index];
            let role = thread.role;
            let was_busy = thread.talk.is_busy();
            let mut events = thread.talk.events();
            // the black box has them whole, before the suggestions are taken out
            let mut open = thread.trace.open_calls();
            let at = Instant::now();
            for event in &events {
                let answered = match event {
                    Event::Called { tool, .. } => {
                        open.push_back((tool.clone(), at));
                        None
                    }
                    Event::Answered { .. } => open.pop_front().map(|(tool, since)| {
                        (tool, at.saturating_duration_since(since).as_millis() as u64)
                    }),
                    Event::Ended { .. } | Event::Failed(_) => {
                        open.clear();
                        None
                    }
                    _ => None,
                };
                let answered = answered.as_ref().map(|(tool, ms)| (tool.as_str(), *ms));
                self.blackbox.claude(id, event, answered);
            }
            // the suggestions Claude ends an answer with go to the game as buttons
            let mut suggested = Vec::new();
            if id == MAIN_THREAD {
                events = events
                    .into_iter()
                    .filter_map(|event| match event {
                        Event::Text(text) => {
                            let (text, chips) = super::claude::take_chips(&text);
                            if !chips.is_empty() {
                                suggested.push(ClaudeNews::Chips { thread: id, chips });
                            }
                            (!text.trim().is_empty()).then_some(Event::Text(text))
                        }
                        event => Some(event),
                    })
                    .collect();
            }
            let ended = was_busy && !thread.talk.is_busy();
            let now = Instant::now();
            let cost_before = thread.trace.view().cost_usd;
            let mut traced = false;
            for event in &events {
                if let Some(line) = thread.trace.take(event, now) {
                    traced = true;
                    if let Some(log) = self.log.as_mut() {
                        log.write((id, role, &thread.head.title), line);
                    }
                }
            }
            if traced {
                let trace = thread.trace.view();
                if let Some(friend) = friend {
                    let spent = trace.cost_usd - cost_before;
                    if spent > 0.0 {
                        self.spent.push((friend, spent));
                    }
                }
                self.news.push(ClaudeNews::Trace { thread: id, trace });
            }
            self.news.extend(suggested);
            let thread = &mut self.threads[index];
            let mut failure = None;
            let mut words = String::new();
            for event in &events {
                match event {
                    Event::Session(session) if id == MAIN_THREAD => {
                        if let Some(store) = desk.memory {
                            if let Err(err) = store.keep_session(session) {
                                bevy::log::warn!("Claude's conversation is not kept: {err}");
                            }
                        }
                    }
                    Event::Text(text) => thread.doing.clone_from(text),
                    Event::Called { tool, input } => {
                        thread.doing = format!("{tool} {}", call_detail(tool, input));
                    }
                    Event::Ended { words: last, .. } => words.clone_from(last),
                    Event::Failed(why) => failure = Some(why.clone()),
                    _ => {}
                }
            }
            for line in events.iter().filter_map(line_of) {
                self.tell(id, line);
            }
            if ended {
                let state = match failure {
                    None => ThreadState::Done,
                    Some(_) => ThreadState::Failed,
                };
                self.set_state(id, state);
                let end = match &failure {
                    None => TurnEnd::Done,
                    Some(why) => TurnEnd::Failed(format!("{why:?}")),
                };
                let busy = self.request_busy(id);
                self.blackbox.turn_end(id, end, busy);
                let report = failure.map_or(words, |why| format!("{why:?}"));
                reports.push((id, state, report));
                if role == Role::Agent {
                    self.journal.push(id);
                }
            }
            if id == MAIN_THREAD {
                claude = events;
            }
        }
        self.write_journal(desk);
        for (id, state, report) in reports {
            let Some(thread) = self.threads.get_mut(id as usize) else {
                continue;
            };
            let title = thread.head.title.clone();
            // the verdict of an inspector that looked for good: its last word
            if thread.role == Role::Inspector && !thread.corrected {
                if let Some(agent) = thread.inspects {
                    let passed = state == ThreadState::Done && super::skills::passes(&report);
                    self.verdicts.push((agent, passed));
                }
            }
            let report = cut(&report, REPORT_CHARS);
            let text = match thread.role {
                Role::Claude => continue,
                // its agent makes its corrections: it looks again once they are made
                Role::Inspector if std::mem::take(&mut thread.corrected) => continue,
                Role::Inspector => format!(
                    "[Inspection {id} \"{title}\" of agent {} is {}. Its verdict: {report}]",
                    thread.inspects.unwrap_or_default(),
                    state_name(state),
                ),
                Role::Agent => {
                    let inspected = state == ThreadState::Done && self.inspect(id, &report, desk);
                    let mut text = format!(
                        "{REPORT}{id} \"{title}\" is {}. Its report: {report}]",
                        state_name(state),
                    );
                    if inspected {
                        text.push_str(
                            " [An inspector looks at its work and has it corrected: tell the \
                             player it is done once its verdict comes]",
                        );
                    }
                    text
                }
            };
            // Claude answers the report for the request of the agent, unless it is at another
            if let Some(req) = self.blackbox.request_of(id) {
                if !self.is_working(MAIN_THREAD) {
                    self.blackbox.work_on(MAIN_THREAD, req);
                }
            }
            self.tell(MAIN_THREAD, ThreadLine::AgentEnded { title, state });
            if let Err(failure) = self.send(MAIN_THREAD, text, desk) {
                claude.push(Event::Failed(failure));
            }
        }
        claude
    }
}

impl Threads {
    /// The verdicts of the inspectors since the last call: the agent, and whether it passed.
    pub fn take_verdicts(&mut self) -> Vec<(ThreadId, bool)> {
        std::mem::take(&mut self.verdicts)
    }

    /// Whether the thread `id` is an inspector.
    pub fn is_inspector(&self, id: ThreadId) -> bool {
        self.get(id)
            .is_some_and(|thread| thread.role == Role::Inspector)
    }

    /// The tools the thread `id` is served, if there is one.
    pub fn kit_of(&self, id: ThreadId) -> Option<Kit> {
        Some(self.get(id)?.kit)
    }

    /// The inspector of the work of the agent `id`, once one started.
    pub fn inspector_of(&self, id: ThreadId) -> Option<ThreadId> {
        self.get(id)?.inspector
    }

    /// Sends an inspector to the work of the agent `id`, which ended with `report`, when it
    /// built and the player wants it; or has its inspector look again once it made the
    /// corrections asked. Whether one looks.
    fn inspect(&mut self, id: ThreadId, report: &str, desk: &Desk) -> bool {
        let Some(agent) = self.threads.get_mut(id as usize) else {
            return false;
        };
        let built = agent.built;
        let area = match built.area {
            Some((min, max)) => format!(
                "the box from [{}, {}, {}] to [{}, {}, {}], {} blocks changed",
                min.x, min.y, min.z, max.x, max.y, max.z, built.blocks
            ),
            None => "a box the game does not know".to_string(),
        };
        if let Some(inspector) = agent.inspector {
            if !std::mem::take(&mut agent.recheck) {
                return false;
            }
            let left = MAX_CORRECTIONS.saturating_sub(agent.corrections);
            let text = format!(
                "[Agent {id} made your corrections. Its report: {report}. Its edits: {area}. Look \
                 again; {left} rounds of corrections are left, then end with your verdict]"
            );
            return self.send(inspector, text, desk).is_ok();
        }
        // a small work is not worth an inspector: its agent looked at it already
        let settings = Settings::load(desk.dir);
        if built.edits == 0 || !settings.inspection || built.blocks < settings.inspect_from {
            return false;
        }
        let title = format!("Inspection: {}", agent.head.title);
        let message = format!(
            "Inspect the work of agent {id} \"{}\".\nIts task: {}\nIts report: {report}\nIts \
             edits: {area}.",
            agent.head.title, agent.task
        );
        let anchor = agent.anchor.clone();
        let system = guide::inspector(desk.player, desk.world);
        let req = self.blackbox.request_of(id);
        let inspector = self.add((title, Kit::Inspector), system, (None, req), desk);
        self.threads[id as usize].inspector = Some(inspector);
        let mut game = json!({ "here": anchor.as_ref().map(|anchor| anchor.here.clone()) });
        let remembered = desk.memory.map(Store::load).unwrap_or_default();
        let near = built.area.map(|(min, _)| min.to_array());
        if let Some(memory) = remembered.for_agents(near) {
            game["memory"] = memory;
        }
        let thread = &mut self.threads[inspector as usize];
        thread.inspects = Some(id);
        thread.anchor = anchor;
        self.tell(inspector, ThreadLine::Asked(message.clone()));
        self.send(inspector, format!("{message}\n[Game: {game}]"), desk)
            .is_ok()
    }

    /// Sends the corrections `message` of the inspector `inspector` to the agent `agent`, which
    /// must be the one it inspects, `MAX_CORRECTIONS` times at most.
    pub fn inspector_tells(
        &mut self,
        inspector: ThreadId,
        agent: ThreadId,
        message: &str,
        desk: &Desk,
    ) -> Result<Value, String> {
        let inspects = self
            .get(inspector)
            .filter(|thread| thread.role == Role::Inspector)
            .and_then(|thread| thread.inspects);
        if inspects != Some(agent) {
            return Err(match inspects {
                Some(inspects) => format!("you inspect agent {inspects} only"),
                None => "only Claude and the inspectors write to agents".to_string(),
            });
        }
        let corrections = self.get(agent).map_or(0, |thread| thread.corrections);
        if corrections >= MAX_CORRECTIONS {
            return Err(format!(
                "{MAX_CORRECTIONS} rounds of corrections were sent already: end with your \
                 verdict for Claude, with what is still wrong"
            ));
        }
        let text = format!("[The inspector of your work: {}]", message.trim());
        self.write_agent(agent, &text, None, false, desk)?;
        let thread = &mut self.threads[agent as usize];
        thread.corrections += 1;
        thread.recheck = true;
        self.threads[inspector as usize].corrected = true;
        let left = MAX_CORRECTIONS - corrections - 1;
        Ok(json!({ "corrections_left": left }))
    }

    /// Tells the thread `id` that one of its edits ended, in `area`, changing `blocks` blocks.
    pub fn built(&mut self, id: ThreadId, area: Option<(IVec3, IVec3)>, blocks: u64) {
        if let Some(thread) = self.threads.get_mut(id as usize) {
            thread.built.add(area, blocks);
        }
    }

    /// What the edits of the thread `id` laid.
    pub fn built_by(&self, id: ThreadId) -> Built {
        self.get(id).map(|thread| thread.built).unwrap_or_default()
    }

    /// Writes in the journal of the memory a line for each agent that ended: when, its title, how
    /// it ended, the box of its work and the blocks it changed.
    fn write_journal(&mut self, desk: &Desk) {
        let ended = std::mem::take(&mut self.journal);
        let Some(store) = desk.memory else {
            return;
        };
        self.keep_builds(store, &ended);
        let lines: Vec<String> = ended
            .into_iter()
            .filter_map(|id| self.get(id))
            .map(|thread| {
                let mut line = format!(
                    "{} · {} · {}",
                    memory::stamp(shared::utils::unix_time_ms()),
                    thread.head.title,
                    state_name(thread.head.state),
                );
                let built = thread.built;
                if let Some((min, max)) = built.area {
                    line.push_str(&format!(
                        " · {} {} {} → {} {} {}",
                        min.x, min.y, min.z, max.x, max.y, max.z
                    ));
                }
                if built.edits > 0 {
                    line.push_str(&format!(" · {} blocks", built.blocks));
                }
                line
            })
            .collect();
        if lines.is_empty() {
            return;
        }
        let written = store.change(|memory| lines.iter().for_each(|line| memory.log(line)));
        if let Err(err) = written {
            bevy::log::warn!("Claude's journal is not written: {err}");
        }
    }

    /// Keeps in the memory, by its title, what each agent of `ended` built since it last ended,
    /// with its cells to undo it by name (`super::builds`): one build for an agent however many
    /// times it goes back to work.
    fn keep_builds(&mut self, store: &Store, ended: &[ThreadId]) {
        let stamp = memory::stamp(shared::utils::unix_time_ms());
        for &id in ended {
            let Some(thread) = self.threads.get_mut(id as usize) else {
                continue;
            };
            let record = std::mem::take(&mut thread.record);
            if record.is_empty() {
                continue;
            }
            let title = thread.head.title.clone();
            let known = thread.build_id.clone();
            let kept = store.change(|memory| {
                let id = known.unwrap_or_else(|| builds::next_id(&store.dir, memory));
                let mut whole = known_record(&store.dir, memory, &id);
                whole.merge(record);
                let Some(area) = whole.area() else {
                    return Ok(id);
                };
                let stamp = stamp.clone();
                let entry =
                    builds::entry(area, whole.blocks(), stamp, id.clone(), whole.can_undo());
                for gone in memory.add_build(&title, entry) {
                    let _ = builds::remove(&store.dir, &gone);
                }
                builds::save(&store.dir, &id, &whole).map(|()| id)
            });
            match kept {
                Ok(Ok(build)) => {
                    let fields = json!({ "title": title });
                    self.blackbox.note_build(&build, id, fields);
                    self.threads[id as usize].build_id = Some(build);
                }
                Ok(Err(err)) | Err(err) => bevy::log::warn!("The build {title} is not kept: {err}"),
            }
        }
    }

    /// Notes that the edits of the thread `id` changed the cells of `record`.
    pub fn record(&mut self, id: ThreadId, record: Record) {
        if let Some(thread) = self.threads.get_mut(id as usize) {
            if thread.is_agent() {
                thread.record.merge(record);
            }
        }
    }

    /// Takes `area` into the zone of the agent `id`, unless it lies in the zone of another agent
    /// at work: then why it may not build there. Claude and the player build anywhere.
    pub fn claim(&mut self, id: ThreadId, area: Zone) -> Result<(), String> {
        if !self.get(id).is_some_and(Thread::is_agent) {
            return Ok(());
        }
        let taken = self.threads.iter().find(|thread| {
            thread.head.id != id
                && thread.is_agent()
                && thread.talk.is_busy()
                && thread.zone.is_some_and(|zone| builds::overlaps(zone, area))
        });
        if let Some(other) = taken {
            let (min, max) = other.zone.unwrap_or(area);
            return Err(format!(
                "agent {} \"{}\" builds in [{} {} {}] → [{} {} {}]: build elsewhere, or tell \
                 Claude in your report",
                other.head.id, other.head.title, min.x, min.y, min.z, max.x, max.y, max.z
            ));
        }
        let thread = &mut self.threads[id as usize];
        thread.zone = Some(builds::grown(thread.zone, area));
        Ok(())
    }

    /// Whether the build of id `build` is that of an agent at work.
    pub fn builds_now(&self, build: &str) -> bool {
        self.threads
            .iter()
            .any(|thread| thread.talk.is_busy() && thread.build_id.as_deref() == Some(build))
    }

    /// Remembers what Claude asks to (`remember`), or forgets it: a place without coordinates
    /// is where the player stood as they wrote their last message.
    pub fn remember(
        &mut self,
        (section, key): (Section, &str),
        (text, at): (Option<&str>, Option<[i32; 3]>),
        forget: bool,
        desk: &Desk,
    ) -> Result<Value, String> {
        let Some(store) = desk.memory else {
            return Err("this world keeps no memory".into());
        };
        let (text, at) = match (forget, section) {
            (true, _) => (None, None),
            (false, Section::Places) => {
                let here = self.anchor(MAIN_THREAD).and_then(|anchor| {
                    serde_json::from_value::<[i32; 3]>(anchor.here.get("block")?.clone()).ok()
                });
                let at = at.or(here).ok_or("give the place its coordinates `at`")?;
                (text.or(Some("")), Some(at))
            }
            (false, _) => match text.map(str::trim).filter(|text| !text.is_empty()) {
                Some(text) => (Some(text), None),
                None => return Err("give the `text` to remember, or `forget`".into()),
            },
        };
        let done = store
            .change(|memory| memory.remember(section, key, text, at))
            .map_err(|err| format!("the memory could not be written: {err}"))??;
        let memory = store
            .try_load()
            .map_err(|err| format!("the memory could not be read: {err}"))?;
        // the files of the builds forgotten go with them
        builds::prune(&store.dir, &memory);
        Ok(json!({ "done": done, "places": memory.places_view() }))
    }
}

/// How long the player may not write to Claude before their next message tells it what
/// happened meanwhile.
pub const RETURN_AFTER_MS: u64 = 20 * 60 * 1000;

fn now_ms() -> u64 {
    shared::utils::unix_time_ms()
}

/// The record of the build `id` of `memory` kept on the disk, empty when it has none.
fn known_record(dir: &Path, memory: &memory::Memory, id: &str) -> Record {
    let known = memory.builds.iter().find(|(_, build)| build.id == id);
    match known {
        Some((_, build)) if build.undo => builds::load(dir, id).unwrap_or_default(),
        Some((_, build)) => Record::without_cells(
            (IVec3::from(build.min), IVec3::from(build.max)),
            build.blocks,
        ),
        None => Record::default(),
    }
}

/// The note that tells Claude what happened since the player last wrote at `last` (Unix ms),
/// at `now`; `reopened` when the world opened again since.
fn return_note(remembered: &memory::Memory, last: Option<u64>, now: u64, reopened: bool) -> String {
    let stamp = last.map(memory::stamp);
    let note = builds::return_note(
        remembered,
        stamp.as_deref(),
        last.map(|last| now.saturating_sub(last)),
    );
    match reopened {
        true => note.replacen("[The player is back", "[The world was opened again", 1),
        false => note,
    }
}

/// How Claude is told a state.
fn state_name(state: ThreadState) -> &'static str {
    match state {
        ThreadState::Working => "working",
        ThreadState::Done => "done",
        ThreadState::Failed => "failed",
        ThreadState::Stopped => "stopped",
    }
}
