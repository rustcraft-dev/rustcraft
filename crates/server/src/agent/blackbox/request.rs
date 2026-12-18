//! A request: what the player (a friend, the watch, a routine) asked of `/claude`, and how it
//! went, as `request.json` tells it.

use serde_json::{json, Value};
use shared::claude::ThreadId;

use super::super::claude::{Event, Usage};
use super::signals::Signs;

/// Where a request comes from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Origin {
    /// A message of the player to Claude.
    #[default]
    Player,
    /// A message of the player to an agent, past Claude.
    PlayerToAgent,
    /// A message of a friend of the host, by name.
    Friend(String),
    /// The watch woke Claude.
    Watch,
    /// A routine the player asked for woke Claude, by name.
    Routine(String),
}

impl Origin {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::PlayerToAgent => "player_to_agent",
            Self::Friend(_) => "friend",
            Self::Watch => "watch",
            Self::Routine(_) => "routine",
        }
    }

    pub fn view(&self) -> Value {
        match self {
            Self::Friend(name) | Self::Routine(name) => {
                json!({ "kind": self.kind(), "name": name })
            }
            _ => json!({ "kind": self.kind() }),
        }
    }

    /// Whether a request from `other` may follow one from here: the player's messages follow
    /// each other (to Claude or to an agent), a friend's those of the same friend; the watch and
    /// the routines follow nothing.
    pub fn same_asker(&self, other: &Origin) -> bool {
        match (self, other) {
            (Self::Player | Self::PlayerToAgent, Self::Player | Self::PlayerToAgent) => true,
            (Self::Friend(a), Self::Friend(b)) => a == b,
            _ => false,
        }
    }
}

/// What a request is asked with: told by the threads as it begins.
#[derive(Debug, Clone, Default)]
pub struct Setup {
    pub origin: Origin,
    /// The message, whole.
    pub message: String,
    /// What Claude (or the agent) was sent, whole: the notes, the message and `[Game: …]`.
    pub context: String,
    /// The title of the thread asked.
    pub title: String,
    /// The bytes of the memory of the world, as its file weighs.
    pub memory_bytes: Option<u64>,
    /// The system prompt of the thread asked: its fingerprint and its length.
    pub prompt: Option<(String, usize)>,
    /// The model of the thread asked, none for the default of the CLI.
    pub model: Option<String>,
    /// The settings of `/claude` (`roles::Settings`).
    pub settings: Value,
}

/// How a turn of a thread ended.
#[derive(Debug, Clone, PartialEq)]
pub enum TurnEnd {
    /// It ended its answer.
    Done,
    /// Claude Code failed, and why.
    Failed(String),
    /// The player stopped it, with what its answer cost, estimated.
    Stopped { cost_usd: Option<f64> },
    /// The world closed on it, with what its answer cost, estimated.
    Closed { cost_usd: Option<f64> },
    /// Claude stopped it (an agent), with what its answer cost, estimated: no outcome of the
    /// request.
    Halted { cost_usd: Option<f64> },
}

impl TurnEnd {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Failed(_) => "failed",
            Self::Stopped { .. } => "stopped",
            Self::Closed { .. } => "closed",
            Self::Halted { .. } => "halted",
        }
    }
}

/// How a request went, as far as the black box knows it: a later lot tells it better with the
/// signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// A thread still works on it.
    Running,
    /// Its threads ended their answers.
    Succeeded,
    /// The next message of the same asker followed it (`is_follow_up`).
    Corrected,
    /// Claude Code failed on it.
    Failed,
    /// The player stopped it, or the world closed while it ran.
    Abandoned,
}

impl Outcome {
    pub fn name(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Corrected => "corrected",
            Self::Failed => "failed",
            Self::Abandoned => "abandoned",
        }
    }
}

/// A request, as written in `request.json`.
#[derive(Debug, Clone)]
pub struct Request {
    pub req: u32,
    pub origin: Origin,
    pub message: String,
    pub context: String,
    /// The thread it was asked of, then those that worked on it.
    pub threads: Vec<ThreadId>,
    pub follows: Option<u32>,
    pub corrected_by: Option<u32>,
    setup: Setup,
    /// When it began and when a turn of it last ended, from the start of the session.
    pub start_ms: u64,
    pub end_ms: Option<u64>,
    pub running: bool,
    failed: Option<String>,
    stopped: bool,
    closed: bool,
    /// What its answers used and cost, and how many turns they took.
    pub answers: u32,
    pub turns: u32,
    pub usage: Usage,
    pub cost_usd: f64,
    pub estimated: bool,
    /// The calls of its threads, and those refused.
    pub calls: u32,
    pub refused: u32,
    /// What its lines showed, for its signals, and whether its time or cost is far over those
    /// of its kind (`signals`).
    pub signs: Signs,
    pub outlier: bool,
}

impl Request {
    pub fn new(
        req: u32,
        thread: ThreadId,
        start_ms: u64,
        setup: Setup,
        follows: Option<u32>,
    ) -> Self {
        Self {
            req,
            origin: setup.origin.clone(),
            message: setup.message.clone(),
            context: setup.context.clone(),
            threads: vec![thread],
            follows,
            corrected_by: None,
            setup,
            start_ms,
            end_ms: None,
            running: true,
            failed: None,
            stopped: false,
            closed: false,
            answers: 0,
            turns: 0,
            usage: Usage::default(),
            cost_usd: 0.0,
            estimated: false,
            calls: 0,
            refused: 0,
            signs: Signs::default(),
            outlier: false,
        }
    }

    /// When it was last heard of: its last end, else its start.
    pub fn last_ms(&self) -> u64 {
        self.end_ms.unwrap_or(self.start_ms)
    }

    pub fn outcome(&self) -> Outcome {
        if self.corrected_by.is_some() {
            Outcome::Corrected
        } else if self.stopped {
            Outcome::Abandoned
        } else if self.failed.is_some() {
            Outcome::Failed
        } else if self.running {
            Outcome::Running
        } else if self.closed {
            Outcome::Abandoned
        } else {
            Outcome::Succeeded
        }
    }

    /// Counts what the event `event` of one of its threads tells.
    pub fn take(&mut self, event: &Event) {
        match event {
            Event::Called { .. } => self.calls += 1,
            Event::Answered { ok: false, .. } => self.refused += 1,
            Event::Ended { turns, usage, .. } => {
                self.answers += 1;
                self.turns += turns;
                self.usage.input += usage.input;
                self.usage.cache_read += usage.cache_read;
                self.usage.cache_write += usage.cache_write;
                self.usage.output += usage.output;
                self.cost_usd += usage.cost_usd;
            }
            _ => {}
        }
    }

    /// A turn of one of its threads ended as `end` at `t_ms`; `busy` whether one still works on
    /// it.
    pub fn end_turn(&mut self, end: &TurnEnd, t_ms: u64, busy: bool) {
        self.end_ms = Some(t_ms);
        self.running = busy;
        match end {
            TurnEnd::Done => {}
            TurnEnd::Failed(why) => self.failed = Some(why.clone()),
            TurnEnd::Stopped { cost_usd }
            | TurnEnd::Closed { cost_usd }
            | TurnEnd::Halted { cost_usd } => {
                if let Some(cost) = cost_usd {
                    self.cost_usd += cost;
                    self.estimated = true;
                }
                match end {
                    TurnEnd::Stopped { .. } => self.stopped = true,
                    TurnEnd::Closed { .. } => self.closed = true,
                    _ => {}
                }
            }
        }
    }

    /// The names of its signals (`signals`).
    pub fn signals(&self) -> Vec<&'static str> {
        let ended = !self.running && self.failed.is_none() && !self.closed && !self.stopped;
        self.signs.names(
            &self.origin,
            self.corrected_by.is_some(),
            self.stopped,
            ended,
            self.outlier,
        )
    }

    /// Its kind, as the reports name it (`Signs::kind`).
    pub fn kind(&self) -> &'static str {
        self.signs.kind(&self.origin)
    }

    /// What `request.json` tells.
    pub fn view(&self) -> Value {
        let setup = &self.setup;
        json!({
            "req": self.req,
            "origin": self.origin.view(),
            "thread": self.threads.first(),
            "threads": self.threads,
            "title": setup.title,
            "follows": self.follows,
            "corrected_by": self.corrected_by,
            "message": self.message,
            "lang": guess_lang(&self.message),
            "context": self.context,
            "memory_bytes": setup.memory_bytes,
            "prompt": setup.prompt.as_ref().map(|(fingerprint, chars)| json!({
                "fingerprint": fingerprint,
                "chars": chars,
                "version": crate::perf::telemetry::build().0,
                "commit": crate::perf::telemetry::build().1,
            })),
            "model": setup.model,
            "settings": setup.settings,
            "outcome": self.outcome().name(),
            "failure": self.failed,
            "start_ms": self.start_ms,
            "end_ms": self.end_ms,
            "ms": self.end_ms.map(|end| end.saturating_sub(self.start_ms)),
            "answers": self.answers,
            "turns": self.turns,
            "calls": self.calls,
            "refused": self.refused,
            "input_tokens": self.usage.input,
            "cache_read_tokens": self.usage.cache_read,
            "cache_write_tokens": self.usage.cache_write,
            "output_tokens": self.usage.output,
            "cost_usd": self.cost_usd,
            "cost_estimated": self.estimated,
            "signals": self.signals(),
        })
    }
}

/// How long after the last request of the same asker ended a message follows it, in ms.
pub const FOLLOW_MS: u64 = 2 * 60 * 1000;
/// How a message that corrects the last one starts, in lower case.
const FOLLOW_WORDS: [&str; 12] = [
    "non",
    "plutôt",
    "plutot",
    "encore",
    "il manque",
    "no",
    "nope",
    "rather",
    "instead",
    "again",
    "still",
    "missing",
];

/// Whether `message` follows the last request of its asker, which ended `since` ms ago (none
/// while it still runs): soon after, while it runs, or with words that correct it. A simple
/// heuristic: a new question asked within `FOLLOW_MS` follows too.
pub fn is_follow_up(since: Option<u64>, message: &str) -> bool {
    if since.is_none_or(|since| since <= FOLLOW_MS) {
        return true;
    }
    let message = message.trim().to_lowercase();
    FOLLOW_WORDS.iter().any(|word| {
        message
            .strip_prefix(word)
            .is_some_and(|rest| rest.chars().next().is_none_or(|c| !c.is_alphanumeric()))
    })
}

/// The language of `message`, guessed from a few words and letters: `fr`, `en`, or none. A
/// heuristic: the server is not told the language of the player's game.
pub fn guess_lang(message: &str) -> Option<&'static str> {
    const FR: [&str; 24] = [
        "le",
        "la",
        "les",
        "un",
        "une",
        "des",
        "du",
        "de",
        "je",
        "tu",
        "moi",
        "fais",
        "construis",
        "et",
        "est",
        "pas",
        "avec",
        "pour",
        "non",
        "oui",
        "plus",
        "ici",
        "mais",
        "dans",
    ];
    const EN: [&str; 14] = [
        "the", "a", "an", "is", "me", "make", "build", "and", "with", "for", "it", "you", "my",
        "please",
    ];
    let lower = message.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let count = |list: &[&str]| words.iter().filter(|word| list.contains(word)).count();
    let accents = lower.chars().any(|c| "éèêàùçôîâœ".contains(c));
    let (fr, en) = (count(&FR) + 2 * usize::from(accents), count(&EN));
    match fr.cmp(&en) {
        std::cmp::Ordering::Greater => Some("fr"),
        std::cmp::Ordering::Less => Some("en"),
        std::cmp::Ordering::Equal => None,
    }
}

/// The fingerprint of a text: its 64-bit FNV-1a hash, in hexadecimal. Stable from a build to
/// the next, for two requests to tell whether they had the same system prompt.
pub fn fingerprint(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// The line of `claude.jsonl` of the event `event`: its name and its fields, whole; `answered`
/// the tool an answer answers and the milliseconds it took.
pub fn claude_line(event: &Event, answered: Option<(&str, u64)>) -> (&'static str, Value) {
    let tokens = |usage: &Usage| {
        json!({
            "input_tokens": usage.input,
            "cache_read_tokens": usage.cache_read,
            "cache_write_tokens": usage.cache_write,
            "output_tokens": usage.output,
        })
    };
    match event {
        Event::Session(session) => ("session", json!({ "session": session })),
        Event::Read(text) => ("read", json!({ "text": text })),
        Event::Text(text) => ("text", json!({ "text": text })),
        Event::Called { tool, input } => ("called", json!({ "tool": tool, "input": input })),
        Event::Answered { ok, text } => {
            let mut fields = json!({ "ok": ok, "text": text });
            if let Some((tool, ms)) = answered {
                fields["tool"] = json!(tool);
                fields["ms"] = json!(ms);
            }
            ("answered", fields)
        }
        Event::Spent { message, usage } => {
            let mut fields = tokens(usage);
            fields["message"] = json!(message);
            ("spent", fields)
        }
        Event::Ended {
            ms,
            turns,
            words,
            usage,
        } => {
            let mut fields = tokens(usage);
            fields["ms"] = json!(ms);
            fields["turns"] = json!(turns);
            fields["words"] = json!(words);
            fields["cost_usd"] = json!(usage.cost_usd);
            fields["total_cost_usd"] = json!(usage.told.usd);
            ("ended", fields)
        }
        Event::Failing => ("failing", json!({})),
        Event::Failed(failure) => {
            let lang = failure.lang();
            let fields =
                json!({ "why": format!("{failure:?}"), "key": lang.key, "args": lang.args });
            ("failed", fields)
        }
    }
}

/// The tools that act whose effect is told by their answer (those that edit the world are told
/// by their edit, `effects`).
pub const ANSWER_EFFECTS: [&str; 7] = [
    "command",
    "teleport",
    "run_script",
    "invent",
    "uninvent",
    "remember",
    "act",
];

/// The effect of a call of `tool` with `input`, answered `ok` with `text`: the call and its
/// answer whole, and for a script its error and the line of it, when its answer tells them.
pub fn answer_effect(tool: &str, input: Value, ok: bool, text: &str) -> Value {
    let mut fields = json!({ "tool": tool, "ok": ok, "input": input, "output": text });
    if let Ok(Value::Object(answer)) = serde_json::from_str::<Value>(text) {
        for key in ["error", "line", "created", "removed", "done"] {
            if let Some(value) = answer.get(key) {
                fields[key] = value.clone();
            }
        }
    }
    fields
}
