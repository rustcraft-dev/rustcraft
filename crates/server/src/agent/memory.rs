//! What Claude remembers of a world from a session to the next: a Markdown file in the folder of
//! the world (`claude/memory.md`), which the player reads and edits as they like, with the places
//! they named (and their coordinates), their tastes, what is under way and a journal of the work
//! of the agents, which writes itself. Beside it, `claude/session.json` keeps the conversation of
//! Claude (`super::threads::MAIN_THREAD`), which the first `/claude` after the world opened again
//! resumes.
//!
//! The file is read again before each change, so that what the player wrote in it meanwhile is
//! kept, and written whole through a file renamed over it. Its size is bounded: a section keeps
//! `MOST_ENTRIES` entries, the journal its last `JOURNAL_LINES` lines.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The folder of a world that holds what Claude remembers of it.
pub const MEMORY_DIR: &str = "claude";
/// The file of the memory, in that folder.
pub const MEMORY_FILE: &str = "memory.md";
/// The file that keeps the conversation of Claude, in that folder.
pub const SESSION_FILE: &str = "session.json";
/// The file that keeps the agents the closing of the world interrupted, in that folder.
pub const INTERRUPTED_FILE: &str = "interrupted.json";
/// The most interrupted agents kept: past them, the oldest goes.
const MOST_INTERRUPTED: usize = 8;

/// An agent at work when the world closed: what Claude is told when it opens again, and what
/// takes it up again (`start_agent` with `resume`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interrupted {
    pub title: String,
    pub task: String,
    /// What it did last: the tool it called, or what it wrote.
    pub doing: String,
    /// Its conversation, which it goes on in.
    pub session: Option<String>,
    /// What it cost, its last answer estimated (`trace::Trace::stopped`).
    pub cost_usd: f64,
    /// When the world closed.
    pub at: String,
}
/// The lines the journal keeps, the last ones.
pub const JOURNAL_LINES: usize = 40;
/// The entries a section keeps: past them, the oldest goes.
pub const MOST_ENTRIES: usize = 40;
/// The longest name of an entry, in characters.
const KEY_CHARS: usize = 60;
/// The longest text of an entry, in characters.
const TEXT_CHARS: usize = 240;
/// The most characters of the memory Claude is given as its conversation starts.
pub const PROMPT_CHARS: usize = 8_000;

/// A section of the memory that Claude writes (`remember`); the journal writes itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Section {
    /// The places the player named, with their coordinates.
    Places,
    /// What the player likes: styles, materials, habits.
    Tastes,
    /// The work under way or planned.
    Ongoing,
    /// What the agents built, by name: written by the game as each ends, renamed or forgotten
    /// by Claude (`super::builds`).
    Builds,
}

const HEADINGS: [(&str, Option<Section>); 5] = [
    ("Places", Some(Section::Places)),
    ("Tastes", Some(Section::Tastes)),
    ("Ongoing", Some(Section::Ongoing)),
    ("Builds", Some(Section::Builds)),
    ("Journal", None),
];

/// How far from where an agent works the builds it is told of lie, in blocks.
pub const NEAR_BUILDS: i32 = 64;

/// A place the player named.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub at: [i32; 3],
    pub note: String,
}

/// A work an agent built, named: its box, the blocks it changed, when it ended, and the id of
/// its file of cells (`super::builds`), for it to be undone by its name.
#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub blocks: u64,
    /// When it ended, as the journal writes it (`stamp`).
    pub stamp: String,
    /// Its id, `b7`: what names its file, whatever its name becomes.
    pub id: String,
    /// Whether it can be undone by its name: false when it changed too many cells to be kept.
    pub undo: bool,
}

impl Build {
    /// Whether its box lies within `reach` blocks of `at`.
    pub fn is_near(&self, at: [i32; 3], reach: i32) -> bool {
        (0..3).all(|axis| at[axis] >= self.min[axis] - reach && at[axis] <= self.max[axis] + reach)
    }

    /// The line of the file after its name: `-120 64 30 → -108 72 41 · 1532 blocks · <stamp> · b7`.
    fn text(&self) -> String {
        let ([a, b, c], [x, y, z]) = (self.min, self.max);
        let mut text = format!(
            "{a} {b} {c} → {x} {y} {z} · {} blocks · {} · {}",
            self.blocks, self.stamp, self.id
        );
        if !self.undo {
            text.push_str(" · no undo");
        }
        text
    }

    /// Reads back `text`, as `text` wrote it.
    fn parse(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split(" · ").map(str::trim).collect();
        let (corners, blocks, stamp, id) =
            (parts.first()?, parts.get(1)?, parts.get(2)?, parts.get(3)?);
        let (min, max) = corners.split_once('→')?;
        let (min, rest) = coordinates(min)?;
        let (max, after) = coordinates(max)?;
        if !rest.is_empty() || !after.is_empty() {
            return None;
        }
        let blocks = blocks.strip_suffix("blocks")?.trim().parse().ok()?;
        if id.is_empty() || id.contains(char::is_whitespace) {
            return None;
        }
        Some(Self {
            min,
            max,
            blocks,
            stamp: stamp.to_string(),
            id: id.to_string(),
            undo: parts.get(4) != Some(&"no undo"),
        })
    }
}

/// What Claude remembers of a world.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Memory {
    pub places: Vec<(String, Place)>,
    pub tastes: Vec<(String, String)>,
    pub ongoing: Vec<(String, String)>,
    pub builds: Vec<(String, Build)>,
    /// The lines under `Builds` the game cannot read as a build (the player wrote them): kept
    /// as they are.
    pub build_notes: Vec<String>,
    pub journal: VecDeque<String>,
}

/// `text` on one line, trimmed and cut at `chars` characters.
fn one_line(text: &str, chars: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").chars().take(chars).collect()
}

/// The name of an entry as it is written: one line, without the `:` that ends it.
fn key_of(key: &str) -> String {
    one_line(&key.replace(':', " "), KEY_CHARS)
}

/// Whether two names are those of the same entry, whatever their case.
fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Keeps the last `most` entries of `entries`.
fn bound<T>(entries: &mut Vec<T>, most: usize) {
    if entries.len() > most {
        entries.drain(..entries.len() - most);
    }
}

/// Sets, or takes away when `value` is none, the entry `key` of `entries`: what was done.
fn set<T>(
    entries: &mut Vec<(String, T)>,
    key: String,
    value: Option<T>,
) -> Result<&'static str, String> {
    let found = entries.iter().position(|(name, _)| same(name, &key));
    let done = match (found, value) {
        (Some(index), None) => {
            entries.remove(index);
            "forgotten"
        }
        (None, None) => return Err(format!("nothing is remembered as \"{key}\"")),
        (Some(index), Some(value)) => {
            entries[index] = (key, value);
            "changed"
        }
        (None, Some(value)) => {
            entries.push((key, value));
            "added"
        }
    };
    bound(entries, MOST_ENTRIES);
    Ok(done)
}

/// The coordinates at the start of `text`, and what follows them.
fn coordinates(text: &str) -> Option<([i32; 3], &str)> {
    let mut rest = text.trim_start();
    let mut at = [0; 3];
    for value in &mut at {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        *value = rest[..end].trim_end_matches(',').parse().ok()?;
        rest = rest[end..].trim_start();
    }
    Some((at, rest))
}

impl Memory {
    /// Whether it remembers nothing.
    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
            && self.tastes.is_empty()
            && self.ongoing.is_empty()
            && self.builds.is_empty()
            && self.journal.is_empty()
    }

    /// Reads the file `text`: the lines `- name: text` under each heading of a section, the lines
    /// `- text` of the journal. Anything else is left out.
    pub fn parse(text: &str) -> Self {
        let mut memory = Self::default();
        let mut section: Option<Option<Section>> = None;
        for line in text.lines().map(str::trim) {
            if let Some(heading) = line.strip_prefix("## ") {
                section = HEADINGS
                    .iter()
                    .find(|(name, _)| same(name, heading.trim()))
                    .map(|(_, section)| *section);
                continue;
            }
            let Some(entry) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) else {
                continue;
            };
            let Some(section) = section else {
                continue;
            };
            let Some(section) = section else {
                memory.journal.push_back(one_line(entry, TEXT_CHARS));
                continue;
            };
            let Some((key, text)) = entry.split_once(':') else {
                if section == Section::Builds {
                    memory.build_notes.push(one_line(entry, TEXT_CHARS));
                }
                continue;
            };
            let key = key_of(key);
            if key.is_empty() {
                continue;
            }
            match section {
                Section::Places => {
                    if let Some((at, note)) = coordinates(text) {
                        let note = note.trim_start_matches(['—', '-']);
                        let note = one_line(note, TEXT_CHARS);
                        memory.places.push((key, Place { at, note }));
                    }
                }
                Section::Tastes => memory.tastes.push((key, one_line(text, TEXT_CHARS))),
                Section::Ongoing => memory.ongoing.push((key, one_line(text, TEXT_CHARS))),
                Section::Builds => match Build::parse(text) {
                    Some(build) => memory.builds.push((key, build)),
                    None => memory.build_notes.push(one_line(entry, TEXT_CHARS)),
                },
            }
        }
        bound(&mut memory.places, MOST_ENTRIES);
        bound(&mut memory.tastes, MOST_ENTRIES);
        bound(&mut memory.ongoing, MOST_ENTRIES);
        bound(&mut memory.builds, MOST_ENTRIES);
        bound(&mut memory.build_notes, MOST_ENTRIES);
        while memory.journal.len() > JOURNAL_LINES {
            memory.journal.pop_front();
        }
        memory
    }

    /// The file, as `parse` reads it back.
    pub fn render(&self, world: &str) -> String {
        let mut text = format!(
            "# What Claude remembers of \"{world}\"\n\n\
             Edit it freely: keep the headings, one line \"- name: text\" per entry (a place: \
             \"- name: x y z note\"). The builds and the journal write themselves; rename a \
             build freely, its id (\"b7\") at the end of its line names its undo.\n"
        );
        self.render_sections(&mut text, self.journal.len());
        text
    }

    /// Writes the sections in `text`, with the last `journal` lines of the journal.
    fn render_sections(&self, text: &mut String, journal: usize) {
        text.push_str("\n## Places\n");
        for (key, place) in &self.places {
            let [x, y, z] = place.at;
            let note = match place.note.is_empty() {
                true => String::new(),
                false => format!(" — {}", place.note),
            };
            text.push_str(&format!("- {key}: {x} {y} {z}{note}\n"));
        }
        for (heading, entries) in [("Tastes", &self.tastes), ("Ongoing", &self.ongoing)] {
            text.push_str(&format!("\n## {heading}\n"));
            for (key, value) in entries {
                text.push_str(&format!("- {key}: {value}\n"));
            }
        }
        text.push_str("\n## Builds\n");
        for (key, build) in &self.builds {
            text.push_str(&format!("- {key}: {}\n", build.text()));
        }
        for note in &self.build_notes {
            text.push_str(&format!("- {note}\n"));
        }
        text.push_str("\n## Journal\n");
        let skip = self.journal.len().saturating_sub(journal);
        for line in self.journal.iter().skip(skip) {
            text.push_str(&format!("- {line}\n"));
        }
    }

    /// The memory as Claude is given it, `PROMPT_CHARS` at most: the oldest lines of the journal
    /// go first.
    pub fn for_claude(&self) -> String {
        let mut journal = self.journal.len();
        loop {
            let mut text = String::new();
            self.render_sections(&mut text, journal);
            if text.chars().count() <= PROMPT_CHARS {
                return text.trim().to_string();
            }
            if journal == 0 {
                return text.chars().take(PROMPT_CHARS).collect();
            }
            journal -= 1;
        }
    }

    /// What an agent is given: the places, the tastes, and the builds within `NEAR_BUILDS` of
    /// where it works (`near`), if there are some.
    pub fn for_agents(&self, near: Option<[i32; 3]>) -> Option<Value> {
        let builds: Vec<Value> = match near {
            Some(at) => self
                .builds
                .iter()
                .filter(|(_, build)| build.is_near(at, NEAR_BUILDS))
                .map(|(key, build)| json!({ "name": key, "min": build.min, "max": build.max }))
                .collect(),
            None => Vec::new(),
        };
        if self.places.is_empty() && self.tastes.is_empty() && builds.is_empty() {
            return None;
        }
        let tastes: Vec<String> = self
            .tastes
            .iter()
            .map(|(key, text)| format!("{key}: {text}"))
            .collect();
        let mut view = json!({ "places": self.places_view(), "tastes": tastes });
        if !builds.is_empty() {
            view["builds"] = Value::Array(builds);
        }
        Some(view)
    }

    /// The build named `name`, whatever its case.
    pub fn build(&self, name: &str) -> Option<&Build> {
        let name = key_of(name);
        let found = self.builds.iter().find(|(key, _)| same(key, &name));
        found.map(|(_, build)| build)
    }

    /// Writes `build` as `name`, in place of the build of the same id (which keeps the name the
    /// player gave it) or of the same name; a name taken by another build gets its id after it.
    /// The ids of the builds that went past `MOST_ENTRIES`, whose files are to go.
    pub fn add_build(&mut self, name: &str, build: Build) -> Vec<String> {
        if let Some(entry) = self.builds.iter_mut().find(|(_, old)| old.id == build.id) {
            entry.1 = build;
            return Vec::new();
        }
        let mut key = key_of(name);
        if self.builds.iter().any(|(old, _)| same(old, &key)) {
            key = key_of(&format!("{key} {}", build.id));
        }
        self.builds.push((key, build));
        let past = self.builds.len().saturating_sub(MOST_ENTRIES);
        let gone = self.builds.drain(..past);
        gone.map(|(_, build)| build.id).collect()
    }

    /// The places, for the tools: `name`, `at` and `note`.
    pub fn places_view(&self) -> Value {
        let places = self.places.iter().map(|(key, place)| {
            let mut view = json!({ "name": key, "at": place.at });
            if !place.note.is_empty() {
                view["note"] = json!(place.note);
            }
            view
        });
        Value::Array(places.collect())
    }

    /// Remembers `text` as the entry `key` of `section`, or forgets the entry when `text` is
    /// none or empty. A place is kept at `at`, its note being `text`; it is forgotten only when
    /// neither is given. What was done: `added`, `changed` or `forgotten`.
    pub fn remember(
        &mut self,
        section: Section,
        key: &str,
        text: Option<&str>,
        at: Option<[i32; 3]>,
    ) -> Result<&'static str, String> {
        let key = key_of(key);
        if key.is_empty() {
            return Err("give the entry a `key`".into());
        }
        let text = text
            .map(|text| one_line(text, TEXT_CHARS))
            .filter(|text| !text.is_empty());
        match section {
            Section::Places => {
                let place = match (at, text) {
                    (None, None) => None,
                    (Some(at), note) => Some(Place {
                        at,
                        note: note.unwrap_or_default(),
                    }),
                    (None, Some(note)) => {
                        let known = self.places.iter().find(|(name, _)| same(name, &key));
                        match known {
                            Some((_, place)) => Some(Place { at: place.at, note }),
                            None => return Err("a new place takes its coordinates `at`".into()),
                        }
                    }
                };
                set(&mut self.places, key, place)
            }
            Section::Tastes => set(&mut self.tastes, key, text),
            Section::Ongoing => set(&mut self.ongoing, key, text),
            // the game writes the builds: Claude renames them (`text` the new name) or forgets
            // them
            Section::Builds => {
                let found = self.builds.iter().position(|(name, _)| same(name, &key));
                let Some(index) = found else {
                    return Err(format!("no build is remembered as \"{key}\""));
                };
                match text {
                    None => {
                        self.builds.remove(index);
                        Ok("forgotten")
                    }
                    Some(name) => {
                        let name = key_of(&name);
                        let taken = self.builds.iter().enumerate();
                        if taken
                            .into_iter()
                            .any(|(at, (old, _))| at != index && same(old, &name))
                        {
                            return Err(format!("another build is named \"{name}\""));
                        }
                        self.builds[index].0 = name;
                        Ok("renamed")
                    }
                }
            }
        }
    }

    /// Adds `line` to the journal, which keeps its last `JOURNAL_LINES` lines.
    pub fn log(&mut self, line: &str) {
        self.journal.push_back(one_line(line, TEXT_CHARS));
        while self.journal.len() > JOURNAL_LINES {
            self.journal.pop_front();
        }
    }
}

/// The memory of a world on the disk: its folder (`MEMORY_DIR` in that of the world).
#[derive(Debug, Clone)]
pub struct Store {
    pub dir: PathBuf,
    pub world: String,
}

impl Store {
    pub fn new(dir: PathBuf, world: &str) -> Self {
        Self {
            dir,
            world: world.to_string(),
        }
    }

    fn file(&self) -> PathBuf {
        self.dir.join(MEMORY_FILE)
    }

    /// What is remembered, as the file now reads: nothing when there is none, nor, told in the
    /// log, when it cannot be read.
    pub fn load(&self) -> Memory {
        self.try_load().unwrap_or_else(|err| {
            bevy::log::warn!("Claude's memory cannot be read: {err}");
            Memory::default()
        })
    }

    /// `load`, but the error of a file that is there and cannot be read (saved by an editor in
    /// another encoding than UTF-8): what is remembered is unknown then, not empty.
    pub fn try_load(&self) -> std::io::Result<Memory> {
        match std::fs::read_to_string(self.file()) {
            Ok(text) => Ok(Memory::parse(&text)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Memory::default()),
            Err(err) => Err(err),
        }
    }

    /// Writes `memory` over the file.
    pub fn save(&self, memory: &Memory) -> std::io::Result<()> {
        super::write_private(&self.file(), &memory.render(&self.world))
    }

    /// Changes what is remembered as the file now reads, and writes it back: a file that cannot
    /// be read is left as it is.
    pub fn change<T>(&self, change: impl FnOnce(&mut Memory) -> T) -> std::io::Result<T> {
        let mut memory = self.try_load()?;
        let done = change(&mut memory);
        self.save(&memory)?;
        Ok(done)
    }

    /// The conversation of Claude to resume, if one was kept.
    pub fn session(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.dir.join(SESSION_FILE)).ok()?;
        let value: Value = serde_json::from_str(&text).ok()?;
        let session = value["session"].as_str()?.trim();
        (!session.is_empty()).then(|| session.to_string())
    }

    /// The file of the conversation as it reads: an object, empty when there is none.
    fn session_fields(&self) -> serde_json::Map<String, Value> {
        let text = std::fs::read_to_string(self.dir.join(SESSION_FILE)).unwrap_or_default();
        match serde_json::from_str(&text) {
            Ok(Value::Object(fields)) => fields,
            _ => serde_json::Map::new(),
        }
    }

    fn write_session_field(&self, field: &str, value: Value) -> std::io::Result<()> {
        let mut fields = self.session_fields();
        fields.insert(field.to_string(), value);
        let text = Value::Object(fields).to_string();
        super::write_private(&self.dir.join(SESSION_FILE), &text)
    }

    /// Keeps the conversation `session` of Claude, for the next time the world opens.
    pub fn keep_session(&self, session: &str) -> std::io::Result<()> {
        self.write_session_field("session", json!(session))
    }

    /// When the player last wrote to Claude, in Unix time (ms), if it is known.
    pub fn last_talk(&self) -> Option<u64> {
        self.session_fields().get("last_talk_ms")?.as_u64()
    }

    /// Keeps that the player wrote to Claude at `ms`, Unix time.
    pub fn talked(&self, ms: u64) -> std::io::Result<()> {
        self.write_session_field("last_talk_ms", json!(ms))
    }

    /// The agents the closing of the world interrupted, not taken up again, the oldest first.
    pub fn interrupted(&self) -> Vec<Interrupted> {
        let text = std::fs::read_to_string(self.dir.join(INTERRUPTED_FILE)).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    fn keep_interrupted(&self, agents: &[Interrupted]) -> std::io::Result<()> {
        let file = self.dir.join(INTERRUPTED_FILE);
        if agents.is_empty() {
            return match std::fs::remove_file(file) {
                Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err),
                _ => Ok(()),
            };
        }
        let text = serde_json::to_string_pretty(agents).map_err(std::io::Error::other)?;
        super::write_private(&file, &text)
    }

    /// Keeps the agents `agents`, interrupted, with those kept before, and writes a line of the
    /// journal for each.
    pub fn interrupt(&self, agents: Vec<Interrupted>) -> std::io::Result<()> {
        if agents.is_empty() {
            return Ok(());
        }
        self.change(|memory| {
            for agent in &agents {
                let mut line = format!(
                    "{} · {} · interrupted: the world closed",
                    agent.at, agent.title
                );
                if !agent.doing.is_empty() {
                    line.push_str(&format!(" · it was at: {}", agent.doing));
                }
                memory.log(&line);
            }
        })?;
        let mut kept = self.interrupted();
        // an agent interrupted again, once taken up, is kept once
        kept.retain(|old| !agents.iter().any(|new| new.title == old.title));
        kept.extend(agents);
        let past = kept.len().saturating_sub(MOST_INTERRUPTED);
        kept.drain(..past);
        self.keep_interrupted(&kept)
    }

    /// Takes the interrupted agent `title` off those kept, to take it up again.
    pub fn take_interrupted(&self, title: &str) -> Option<Interrupted> {
        let mut kept = self.interrupted();
        let index = kept.iter().position(|agent| agent.title == title)?;
        let agent = kept.remove(index);
        if let Err(err) = self.keep_interrupted(&kept) {
            bevy::log::warn!("The interrupted agents are not written: {err}");
        }
        Some(agent)
    }
}

/// The characters of a time as `stamp` writes it, which start each line of the journal.
pub const STAMP_CHARS: usize = "2026-12-12 14:03 UTC".len();

/// The date and time of the Unix time `ms` (UTC), as the journal writes it: `2026-12-12 14:03`.
pub fn stamp(ms: u64) -> String {
    let minutes = ms / 60_000;
    let days = (minutes / 1440) as i64;
    let (hour, minute) = ((minutes % 1440) / 60, minutes % 60);
    // days since 1970-01-01 to a civil date (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

/// The folder of the memory of the world in `world_dir`.
pub fn dir_of(world_dir: &Path) -> PathBuf {
    world_dir.join(MEMORY_DIR)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn remembered() -> Memory {
        let mut memory = Memory::default();
        memory
            .remember(
                Section::Places,
                "my base",
                Some("the stone house"),
                Some([12, 64, -30]),
            )
            .unwrap();
        memory
            .remember(Section::Places, "north tower", None, Some([0, 70, -200]))
            .unwrap();
        memory
            .remember(
                Section::Tastes,
                "style",
                Some("oak and stone, steep roofs"),
                None,
            )
            .unwrap();
        memory
            .remember(Section::Ongoing, "village", Some("two houses left"), None)
            .unwrap();
        memory.log("2026-12-12 14:03 UTC · House · done · 1 2 3 → 4 5 6 · 300 blocks");
        let build = Build {
            min: [1, 2, 3],
            max: [4, 5, 6],
            blocks: 300,
            stamp: stamp(0),
            id: "b1".into(),
            undo: true,
        };
        memory.add_build("House", build);
        memory
    }

    fn a_build(id: &str) -> Build {
        Build {
            min: [-120, 64, 30],
            max: [-108, 72, 41],
            blocks: 1532,
            stamp: stamp(1_000),
            id: id.into(),
            undo: true,
        }
    }

    /// The bugs caught: a build written and read back lost its box or its id; a build the
    /// player renamed in the file lost its undo; a line of theirs the game cannot read was lost.
    #[test]
    fn a_build_is_written_read_back_and_renamed_by_the_player() {
        let mut memory = remembered();
        let mut large = a_build("b7");
        large.undo = false;
        memory.add_build("Lake house", large.clone());
        let text = memory.render("w");
        assert_eq!(Memory::parse(&text), memory);

        let text = text.replace("- Lake house:", "- Maison du lac:");
        let text = text.replace(
            "## Builds\n",
            "## Builds\n- the shed by the well, I think\n",
        );
        let read = Memory::parse(&text);
        assert_eq!(read.build("maison du lac"), Some(&large));
        assert!(read.build("Lake house").is_none());
        assert!(Memory::parse(&read.render("w"))
            .render("w")
            .contains("the shed by the well"));

        // Claude renames and forgets, but never makes one
        let mut memory = read;
        let renamed = memory.remember(Section::Builds, "maison du lac", Some("Villa"), None);
        assert_eq!(renamed, Ok("renamed"));
        assert_eq!(
            memory.build("villa").map(|build| &build.id),
            Some(&large.id)
        );
        assert!(memory
            .remember(Section::Builds, "new", Some("x"), None)
            .is_err());
        let forgotten = memory.remember(Section::Builds, "villa", None, None);
        assert_eq!(forgotten, Ok("forgotten"));
        assert!(memory.build("villa").is_none());
    }

    /// The bug caught: the section of the builds grew without end, and the files of the builds
    /// that went with it.
    #[test]
    fn a_section_of_builds_is_bounded_like_the_others() {
        let mut memory = Memory::default();
        let mut gone = Vec::new();
        for n in 0..MOST_ENTRIES + 3 {
            gone.extend(memory.add_build("Tower", a_build(&format!("b{n}"))));
        }
        assert!(memory.builds.len() <= MOST_ENTRIES);
        assert!(gone.iter().any(|i: &String| i == "b0"), "{gone:?}");
        assert!(gone
            .iter()
            .all(|id| memory.builds.iter().all(|(_, b)| &b.id != id)));
        // a build ended again keeps its place and its name
        let names: Vec<String> = memory.builds.iter().map(|(key, _)| key.clone()).collect();
        let last = memory.builds.last().unwrap().1.clone();
        memory.add_build("Other", Build { blocks: 1, ..last });
        let again: Vec<String> = memory.builds.iter().map(|(key, _)| key.clone()).collect();
        assert_eq!(names, again);
        // names stay unique
        let mut unique = again.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), again.len());
    }

    /// The bug caught: an agent was told of every build of the world, or not of the one beside it.
    #[test]
    fn an_agent_is_told_the_builds_near_its_work_only() {
        let mut memory = Memory::default();
        memory.add_build("Lake house", a_build("b1"));
        let beside = [-100, 64, 30];
        let far = [-100 + NEAR_BUILDS * 4, 64, 30];
        let told = memory.for_agents(Some(beside)).unwrap();
        assert!(told.to_string().contains("Lake house"));
        assert!(memory.for_agents(Some(far)).is_none());
    }

    /// The bug caught: something remembered was lost or changed by writing the file and reading
    /// it back.
    #[test]
    fn a_memory_written_reads_back_the_same() {
        let memory = remembered();
        assert_eq!(Memory::parse(&memory.render("w")), memory);
    }

    /// The bug caught: the journal grew without end, in the file and in what Claude reads.
    #[test]
    fn the_journal_keeps_only_its_last_lines() {
        let mut memory = Memory::default();
        let lines = JOURNAL_LINES * 2 + 1;
        for line in 0..lines {
            memory.log(&format!("line {line}"));
        }
        assert!(memory.journal.len() <= JOURNAL_LINES);
        let last = format!("line {}", lines - 1);
        assert_eq!(memory.journal.back(), Some(&last));
        assert!(!memory.journal.iter().any(|i: &String| i == "line 0"));

        // a file the player made longer is read back within the bound too
        let mut text = memory.render("w");
        for line in 0..lines {
            text.push_str(&format!("- more {line}\n"));
        }
        assert!(Memory::parse(&text).journal.len() <= JOURNAL_LINES);
    }

    /// The bug caught: a full memory made a system prompt past its bound.
    #[test]
    fn what_claude_is_given_stays_within_its_bound_and_keeps_the_last_work() {
        let mut memory = Memory::default();
        let long = "word ".repeat(TEXT_CHARS);
        for entry in 0..MOST_ENTRIES * 2 {
            let key = format!("entry {entry}");
            for section in [Section::Tastes, Section::Ongoing] {
                memory.remember(section, &key, Some(&long), None).unwrap();
            }
            let at = Some([entry as i32, 0, 0]);
            memory
                .remember(Section::Places, &key, Some(&long), at)
                .unwrap();
            memory.log(&format!("{entry} {long}"));
        }
        assert!(memory.places.len() <= MOST_ENTRIES);
        assert!(memory.for_claude().chars().count() <= PROMPT_CHARS);

        let mut small = remembered();
        small.log("the last work");
        assert!(small.for_claude().contains("the last work"));
    }

    /// The bug caught: a place named again kept its old coordinates, or one forgotten stayed.
    #[test]
    fn a_place_named_again_moves_and_one_forgotten_goes() {
        let mut memory = remembered();
        let done = memory.remember(Section::Places, "My Base", None, Some([1, 2, 3]));
        assert_eq!(done, Ok("changed"));
        let bases: Vec<&Place> = memory
            .places
            .iter()
            .filter(|(name, _)| name.eq_ignore_ascii_case("my base"))
            .map(|(_, place)| place)
            .collect();
        assert_eq!(bases.len(), 1);
        assert_eq!(bases[0].at, [1, 2, 3]);

        assert_eq!(
            memory.remember(Section::Places, "my base", None, None),
            Ok("forgotten")
        );
        assert!(memory.places.iter().all(|(name, _)| !same(name, "my base")));
        assert!(memory
            .remember(Section::Places, "my base", None, None)
            .is_err());
        // a new place needs where it is
        assert!(memory
            .remember(Section::Places, "lake", Some("blue"), None)
            .is_err());
    }

    /// The bug caught: a change of Claude wrote over what the player had written in the file.
    #[test]
    fn a_change_keeps_what_the_player_wrote_in_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join(MEMORY_DIR), "w");
        store.save(&remembered()).unwrap();
        let file = store.dir.join(MEMORY_FILE);
        let text = std::fs::read_to_string(&file).unwrap();
        let text = text.replace("## Tastes\n", "## Tastes\n- colour: blue everywhere\n");
        std::fs::write(&file, text).unwrap();

        store
            .change(|memory| memory.remember(Section::Ongoing, "bridge", Some("half"), None))
            .unwrap()
            .unwrap();
        let memory = store.load();
        assert!(memory.tastes.iter().any(|(key, _)| key == "colour"));
        assert!(memory.ongoing.iter().any(|(key, _)| key == "bridge"));
    }

    /// The bug caught: a file saved in another encoding read as an empty memory, which the next
    /// change wrote over it.
    #[test]
    fn a_change_leaves_a_file_it_cannot_read_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join(MEMORY_DIR), "w");
        // no file yet is an empty memory, which a change begins
        store.change(|memory| memory.log("begun")).unwrap();
        let file = store.dir.join(MEMORY_FILE);
        let mut latin = std::fs::read(&file).unwrap();
        latin.extend(b"- caf\xe9\n");
        std::fs::write(&file, &latin).unwrap();

        assert!(store.change(|memory| memory.log("lost")).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), latin);
    }

    #[test]
    fn a_kept_conversation_is_found_again() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join(MEMORY_DIR), "w");
        assert_eq!(store.session(), None);
        store.keep_session("abc").unwrap();
        assert_eq!(store.session().as_deref(), Some("abc"));
    }

    #[test]
    fn the_journal_dates_in_order() {
        let day = 86_400_000;
        assert!(stamp(0) < stamp(day));
        assert!(stamp(day * 365) < stamp(day * 366));
        assert!(stamp(0).starts_with("1970-01-01"));
    }
}
