//! Claude's initiative: what the server watches in the world by itself (`Kind`), and the
//! routines the player asked for (`Routine`, "each evening, light the torches around the base").
//!
//! The simple events (night falling, the player hurt) are told by the server itself, a line of
//! the chat in the player's language (`Said`), without waking a model. Claude is woken only for
//! what needs its judgement (a hostile near the base, a visitor, a rare ore, what befell a body),
//! with `[Watch: ...]`: it may write one sentence to the player or nothing (`—`), and may not act
//! in the world in that turn (`super::threads::Turn`, the guard of `agent_requests_system`). A
//! routine acts: Claude is woken with `[Routine "name": ...]` and does what the player asked.
//!
//! The server, not the model, bounds it, counting the ticks of the world (never the clock of the
//! machine): one line of the server every `PROACTIVE_GAP` at most, one message to Claude every
//! `watch_minutes` of the settings (`State::gap`), the events of a gap told together at the next; a routine once per `ROUTINE_GAP`; nothing while the player just wrote
//! or a thread works on what they asked. A watch never starts Claude: it tells only a Claude the
//! player talked to in the session. A routine may, since the player asked for it.
//!
//! The routines and the watches turned off are kept in the folder of the memory of the world
//! (`claude/routines.json`), which the player may read.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use shared::world::ores::ORES;
use shared::world::{BlockId, ChunkMap, MobId, MobKind};
use shared::{DAY_DURATION_IN_TICKS, TICKS_PER_SECOND};

use super::memory::one_line;

/// The ticks of the world in a minute.
const MINUTE: u64 = 60 * TICKS_PER_SECOND;
/// The fewest ticks between two lines the server tells of the watch: 5 minutes.
pub const PROACTIVE_GAP: u64 = 5 * MINUTE;

/// The ticks of `minutes` minutes of the world, for `State::gap`.
pub const fn minutes(minutes: u64) -> u64 {
    minutes * MINUTE
}
/// The fewest ticks between two runs of one routine.
pub const ROUTINE_GAP: u64 = MINUTE;
/// A routine that could not run (Claude busy) is given up past this many ticks.
pub const ROUTINE_EXPIRES: u64 = 2 * ROUTINE_GAP;
/// The ticks between two looks of the watch at the world.
pub const WATCH_EVERY: u64 = 20;
/// How long after a message of the player nothing is told, in ticks.
pub const QUIET_AFTER_PLAYER: u64 = 30 * TICKS_PER_SECOND;
/// How long before nightfall it is told.
pub const NIGHT_NOTICE: u64 = MINUTE;
/// The health at or under which the player's being hurt is told.
pub const HURT_BELOW: u32 = shared::players::game_mode::MAX_HEALTH * 3 / 5;
/// How near the base a hostile mob is told, in blocks.
pub const MOB_NEAR_BASE: f32 = 24.0;
/// How near the player an exposed rare ore is told, in blocks.
pub const ORE_REACH: i32 = 6;
/// The most routines kept.
pub const MOST_ROUTINES: usize = 8;
/// The longest text of a routine, in characters.
const ROUTINE_CHARS: usize = 400;
/// The file of the routines, in the folder of the memory.
pub const ROUTINES_FILE: &str = "routines.json";
/// The names of the place of the memory that is the base, whatever the language.
const BASE_NAMES: [&str; 5] = ["base", "home", "maison", "camp", "chez"];

/// What the watch looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Night falls soon.
    Night,
    /// The player took damage, and has little health left.
    Hurt,
    /// A hostile mob is near the base.
    MobNearBase,
    /// A rare ore lies bare near the player.
    RareOre,
    /// Another player came into the world.
    Visitor,
    /// What happened to a body of Claude that answers no task: attacked, a fight, health low.
    Body,
}

impl Kind {
    /// The key of the line the server tells itself of it, for a simple event that needs no
    /// judgement: none for those Claude is woken for.
    pub fn said(self) -> Option<&'static str> {
        match self {
            Kind::Night => Some("claude.watch.night"),
            Kind::Hurt => Some("claude.watch.hurt"),
            _ => None,
        }
    }

    pub const ALL: [Kind; 6] = [
        Kind::Night,
        Kind::Hurt,
        Kind::MobNearBase,
        Kind::RareOre,
        Kind::Visitor,
        Kind::Body,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Night => "night",
            Kind::Hurt => "hurt",
            Kind::MobNearBase => "mob_near_base",
            Kind::RareOre => "rare_ore",
            Kind::Visitor => "visitor",
            Kind::Body => "body",
        }
    }
}

/// A routine the player asked for: when it runs, what Claude does then, and the player's words.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Routine {
    pub name: String,
    pub when: Kind,
    #[serde(rename = "do")]
    pub act: String,
    pub asked: String,
}

/// What `routines.json` keeps.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub routines: Vec<Routine>,
    /// The watches the player turned off.
    pub off: Vec<Kind>,
}

/// What the watch sees of the world at a look.
#[derive(Debug, Default, Clone)]
pub struct Seen {
    /// The tick of the day of the world (`ServerWorldMap::day_tick`).
    pub day_tick: u64,
    /// The player Claude works for: their health and where they are.
    pub health: Option<u32>,
    pub position: Option<Vec3>,
    /// The base, from the places of the memory: its name and where it is.
    pub base: Option<(String, IVec3)>,
    /// The hostile mobs, with where they are.
    pub hostiles: Vec<(MobId, MobKind, Vec3)>,
    /// The rare ores bare near the player.
    pub ores: Vec<(IVec3, BlockId)>,
    /// The other players in the world, by id, with their names.
    pub others: Vec<(u64, String)>,
}

/// What the game is doing, which tells whether the watch may speak.
#[derive(Debug, Clone, Copy, Default)]
pub struct State {
    /// Whether the player talked to Claude in this session: only then is it told of the watch.
    pub claude_started: bool,
    /// Whether Claude or an agent works.
    pub busy: bool,
    /// `initiative` and `routines` of the settings (`super::roles::Settings`).
    pub initiative: bool,
    pub routines: bool,
    /// The fewest ticks between two messages of the watch to Claude (`watch_minutes`).
    pub gap: u64,
}

/// A line the server tells the player itself: a key of the language files and its arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    pub key: &'static str,
    pub args: Vec<String>,
}

/// What wakes Claude.
#[derive(Debug, Clone, PartialEq)]
pub enum Wake {
    /// The events of the watch: a message that only tells.
    Watch(String),
    /// A routine, which acts: its name, and the message.
    Routine(String, String),
}

/// What the server watches, and when it last told Claude.
#[derive(Debug, Default)]
pub struct Watcher {
    /// The ticks it counted.
    now: u64,
    kept: Kept,
    /// The file it keeps them in, once the folder of the world is known.
    file: Option<PathBuf>,
    /// When the watch last told Claude, and the player.
    last_told: Option<u64>,
    last_said: Option<u64>,
    /// The lines of the simple events waiting for the next line of the server.
    said: BTreeMap<Kind, (u64, Said)>,
    /// The events waiting for the next message, the last of each kind, with their tick.
    pending: BTreeMap<Kind, (u64, String)>,
    /// When each routine last ran, and when one last did.
    routine_ran: HashMap<String, u64>,
    last_routine: Option<u64>,
    /// The routines whose time came, waiting for Claude to be free, with their tick.
    routine_pending: Vec<(String, u64, String)>,
    /// When the player last wrote to Claude.
    last_player: Option<u64>,
    /// The night already told: its number.
    night_told: Option<u64>,
    last_health: Option<u32>,
    /// The hostiles told near the base, while they stay.
    mobs_told: HashSet<MobId>,
    /// The ores told.
    ores_told: HashSet<IVec3>,
    /// The other players in the world at the last look.
    visitors: HashSet<u64>,
}

/// The blocks of the ores rarer than most: fewer attempts per chunk than the median ore.
pub fn rare_ores() -> Vec<BlockId> {
    let mut attempts: Vec<u64> = ORES.iter().map(|ore| ore.attempts).collect();
    attempts.sort_unstable();
    let median = attempts[attempts.len() / 2];
    ORES.iter()
        .filter(|ore| ore.attempts < median)
        .map(|ore| ore.block)
        .collect()
}

fn at(position: Vec3) -> String {
    let at = position.floor().as_ivec3();
    format!("{} {} {}", at.x, at.y, at.z)
}

/// The base among `places` of the memory: the first whose name says so.
pub fn base_of(places: &[(String, super::memory::Place)]) -> Option<(String, IVec3)> {
    places.iter().find_map(|(name, place)| {
        let lower = name.to_lowercase();
        BASE_NAMES
            .iter()
            .any(|base| lower.contains(base))
            .then(|| (name.clone(), IVec3::from(place.at)))
    })
}

impl Watcher {
    /// Reads the routines and the watches turned off of the folder `memory_dir`, once.
    pub fn attach(&mut self, memory_dir: Option<&Path>) {
        let file = memory_dir.map(|dir| dir.join(ROUTINES_FILE));
        if file == self.file {
            return;
        }
        self.kept = file.as_deref().map(super::load_json).unwrap_or_default();
        self.file = file;
    }

    fn save(&self) -> Result<(), String> {
        let Some(file) = &self.file else {
            return Err("this world keeps no memory".into());
        };
        let text = serde_json::to_string_pretty(&self.kept).map_err(|err| err.to_string())?;
        super::write_whole(file, &text, true).map_err(|err| err.to_string())
    }

    /// The routines the player asked for.
    pub fn routines(&self) -> &[Routine] {
        &self.kept.routines
    }

    /// Whether the watch `kind` is on.
    pub fn is_on(&self, kind: Kind) -> bool {
        !self.kept.off.contains(&kind)
    }

    /// The ticks it counted.
    pub fn now(&self) -> u64 {
        self.now
    }

    /// A tick of the world went by.
    pub fn tick(&mut self) {
        self.now += 1;
    }

    /// Whether it is time to look at the world.
    pub fn looks_now(&self) -> bool {
        self.now.is_multiple_of(WATCH_EVERY)
    }

    /// The player wrote to Claude.
    pub fn player_wrote(&mut self) {
        self.last_player = Some(self.now);
    }

    /// Keeps `routine`, in place of the one of the same name; or forgets the routine `name`.
    pub fn set_routine(&mut self, name: &str, routine: Option<Routine>) -> Result<Value, String> {
        let name = one_line(name, 60);
        if name.is_empty() {
            return Err("give the routine a `name`".into());
        }
        let known = self
            .kept
            .routines
            .iter()
            .position(|old| old.name.eq_ignore_ascii_case(&name));
        let done = match (known, routine) {
            (Some(index), None) => {
                self.kept.routines.remove(index);
                "forgotten"
            }
            (None, None) => return Err(format!("no routine is named \"{name}\"")),
            (known, Some(routine)) => {
                let routine = Routine {
                    name: name.clone(),
                    act: one_line(&routine.act, ROUTINE_CHARS),
                    asked: one_line(&routine.asked, ROUTINE_CHARS),
                    ..routine
                };
                if routine.act.is_empty() {
                    return Err("say what to `do` then".into());
                }
                match known {
                    Some(index) => self.kept.routines[index] = routine,
                    None if self.kept.routines.len() >= MOST_ROUTINES => {
                        return Err(format!(
                            "{MOST_ROUTINES} routines are kept already, the most: forget one first"
                        ))
                    }
                    None => self.kept.routines.push(routine),
                }
                "kept"
            }
        };
        self.routine_pending
            .retain(|(pending, _, _)| !pending.eq_ignore_ascii_case(&name));
        self.save()?;
        Ok(json!({ "done": done, "routines": self.view()["routines"] }))
    }

    /// Turns the watches `on` on and `off` off.
    pub fn set_watches(&mut self, on: &[Kind], off: &[Kind]) -> Result<Value, String> {
        self.kept.off.retain(|kind| !on.contains(kind));
        for kind in off {
            if !self.kept.off.contains(kind) {
                self.kept.off.push(*kind);
            }
            self.pending.remove(kind);
            self.said.remove(kind);
        }
        self.kept.off.sort_unstable();
        self.save()?;
        Ok(self.view())
    }

    /// The watches on and off and the routines, for Claude.
    pub fn view(&self) -> Value {
        let names = |on: bool| -> Vec<&str> {
            Kind::ALL
                .iter()
                .filter(|kind| self.is_on(**kind) == on)
                .map(|kind| kind.name())
                .collect()
        };
        let routines: Vec<Value> = self
            .kept
            .routines
            .iter()
            .map(|routine| json!({ "name": routine.name, "when": routine.when.name(), "do": routine.act }))
            .collect();
        json!({ "on": names(true), "off": names(false), "routines": routines })
    }

    /// Looks at the world, `seen`, and notes what is worth telling.
    pub fn look(&mut self, seen: &Seen) {
        let mut events: Vec<(Kind, String)> = Vec::new();
        let near_base = |position: Vec3| {
            seen.base
                .as_ref()
                .map(|(name, base)| (name, position.distance(base.as_vec3())))
        };
        // night soon: told once per dusk
        let day = seen.day_tick / DAY_DURATION_IN_TICKS;
        let phase = seen.day_tick % DAY_DURATION_IN_TICKS;
        let left = DAY_DURATION_IN_TICKS - phase;
        if left <= NIGHT_NOTICE && self.night_told != Some(day + 1) {
            self.night_told = Some(day + 1);
            let mut text = format!("night falls in {} s", left / TICKS_PER_SECOND);
            if let Some(position) = seen.position {
                text.push_str(&format!("; the player is at {}", at(position)));
                if let Some((name, far)) = near_base(position) {
                    text.push_str(&format!(", {far:.0} blocks from {name}"));
                }
            }
            let args = vec![(left / TICKS_PER_SECOND).to_string()];
            self.note_simple(Kind::Night, text, args);
        }
        // hurt: health lost since the last look, and little left
        if let Some(health) = seen.health {
            let lost = self.last_health.is_some_and(|last| health < last);
            if lost && health <= HURT_BELOW {
                let near = seen.position.and_then(|position| {
                    let nearest = seen
                        .hostiles
                        .iter()
                        .min_by(|a, b| a.2.distance(position).total_cmp(&b.2.distance(position)))?;
                    (nearest.2.distance(position) < 8.0).then(|| nearest.1.name())
                });
                let mut text = format!("the player was hurt, health {health}/20");
                if let Some(near) = near {
                    text.push_str(&format!(", a {near} beside them"));
                }
                self.note_simple(Kind::Hurt, text, vec![health.to_string()]);
            }
            self.last_health = Some(health);
        }
        // a hostile near the base, once while it stays near
        if let Some((name, base)) = &seen.base {
            let near: Vec<&(MobId, MobKind, Vec3)> = seen
                .hostiles
                .iter()
                .filter(|(_, _, position)| position.distance(base.as_vec3()) <= MOB_NEAR_BASE)
                .collect();
            let near_ids: HashSet<MobId> = near.iter().map(|(id, _, _)| *id).collect();
            self.mobs_told.retain(|id| near_ids.contains(id));
            let new: Vec<&&(MobId, MobKind, Vec3)> = near
                .iter()
                .filter(|(id, _, _)| !self.mobs_told.contains(id))
                .collect();
            if let Some((_, kind, position)) = new.first() {
                let far = position.distance(base.as_vec3());
                let mut text = format!("a {} is {far:.0} blocks from {name}", kind.name());
                if new.len() > 1 {
                    text.push_str(&format!(" ({} hostiles near it)", near.len()));
                }
                events.push((Kind::MobNearBase, text));
            }
            self.mobs_told.extend(near_ids);
        }
        // a rare ore bare near the player, once
        let new: Vec<&(IVec3, BlockId)> = seen
            .ores
            .iter()
            .filter(|(cell, _)| !self.ores_told.contains(cell))
            .collect();
        if let Some((cell, block)) = new.first() {
            let name = block.name().unwrap_or("ore");
            let text = format!(
                "{name} lies bare at {} {} {}, near the player",
                cell.x, cell.y, cell.z
            );
            events.push((Kind::RareOre, text));
        }
        self.ores_told
            .extend(seen.ores.iter().map(|(cell, _)| *cell));
        // a visitor
        let others: HashSet<u64> = seen.others.iter().map(|(id, _)| *id).collect();
        let came: Vec<&str> = seen
            .others
            .iter()
            .filter(|(id, _)| !self.visitors.contains(id))
            .map(|(_, name)| name.as_str())
            .collect();
        if !came.is_empty() {
            events.push((
                Kind::Visitor,
                format!("{} came into the world", came.join(", ")),
            ));
        }
        self.visitors = others;
        for (kind, text) in events {
            self.note(kind, text);
        }
    }

    /// Notes the simple event `kind`, told as `text` to the routines it runs and as its line
    /// with `args` to the player (`Kind::said`), never to Claude.
    pub fn note_simple(&mut self, kind: Kind, text: String, args: Vec<String>) {
        self.run_routines(kind, &text);
        if let (Some(key), true) = (kind.said(), self.is_on(kind)) {
            self.said.insert(kind, (self.now, Said { key, args }));
        }
    }

    /// Notes the event `kind`, told as `text`: for the routines it runs, and for the watch, which
    /// wakes Claude for it.
    pub fn note(&mut self, kind: Kind, text: String) {
        self.run_routines(kind, &text);
        if self.is_on(kind) {
            self.pending.insert(kind, (self.now, text));
        }
    }

    /// The routines `kind` runs, `text` telling what happened.
    fn run_routines(&mut self, kind: Kind, text: &str) {
        let now = self.now;
        for routine in &self.kept.routines {
            if routine.when != kind {
                continue;
            }
            let recent = self
                .routine_ran
                .get(&routine.name)
                .is_some_and(|ran| now.saturating_sub(*ran) < ROUTINE_GAP);
            let waiting = self
                .routine_pending
                .iter()
                .any(|(name, _, _)| *name == routine.name);
            if recent || waiting {
                continue;
            }
            let message = format!(
                "[Routine \"{}\": {text}. Do, as the player asked (\"{}\"): {}]",
                routine.name, routine.asked, routine.act
            );
            self.routine_pending
                .push((routine.name.clone(), now, message));
        }
    }

    /// The lines the server tells the player itself now, of the simple events: all of them in
    /// one go, `PROACTIVE_GAP` after the last, never while the player just wrote.
    pub fn take_said(&mut self, state: State) -> Vec<Said> {
        let now = self.now;
        self.said
            .retain(|_, (since, _)| now.saturating_sub(*since) <= PROACTIVE_GAP);
        if !state.initiative || !state.claude_started {
            self.said.clear();
        }
        let quiet = self
            .last_player
            .is_some_and(|last| now.saturating_sub(last) < QUIET_AFTER_PLAYER);
        let gap = self
            .last_said
            .is_none_or(|last| now.saturating_sub(last) >= PROACTIVE_GAP);
        if quiet || !gap || self.said.is_empty() {
            return Vec::new();
        }
        self.last_said = Some(now);
        std::mem::take(&mut self.said)
            .into_values()
            .map(|(_, said)| said)
            .collect()
    }

    /// What wakes Claude now, if something does: a routine whose time came first, then the
    /// events of the watch, one message for all of them, `State::gap` after the last.
    pub fn next(&mut self, state: State) -> Option<Wake> {
        let now = self.now;
        self.routine_pending
            .retain(|(_, since, _)| now.saturating_sub(*since) <= ROUTINE_EXPIRES);
        self.pending
            .retain(|_, (since, _)| now.saturating_sub(*since) <= 2 * state.gap);
        if !state.routines {
            self.routine_pending.clear();
        }
        if !state.initiative || !state.claude_started {
            self.pending.clear();
        }
        let quiet = self
            .last_player
            .is_some_and(|last| now.saturating_sub(last) < QUIET_AFTER_PLAYER);
        if state.busy || quiet {
            return None;
        }
        // one routine a `ROUTINE_GAP` at most, whatever their number
        let routine_gap = self
            .last_routine
            .is_none_or(|last| now.saturating_sub(last) >= ROUTINE_GAP);
        if !self.routine_pending.is_empty() && routine_gap {
            let (name, _, message) = self.routine_pending.remove(0);
            self.routine_ran.insert(name.clone(), now);
            self.last_routine = Some(now);
            return Some(Wake::Routine(name, message));
        }
        let gap = self
            .last_told
            .is_none_or(|last| now.saturating_sub(last) >= state.gap);
        if self.pending.is_empty() || !gap {
            return None;
        }
        let texts: Vec<String> = std::mem::take(&mut self.pending)
            .into_values()
            .map(|(_, text)| text)
            .collect();
        self.last_told = Some(now);
        Some(Wake::Watch(format!(
            "[Watch: {}. You may tell the player in one sentence if it matters to them, or \
             answer — alone to say nothing; you may not act in the world for a watch]",
            texts.join("; ")
        )))
    }
}

/// The hostile mobs among `mobs`, for `Watcher::look`.
pub fn hostiles_of<'a>(
    mobs: impl Iterator<Item = (&'a MobId, &'a shared::world::ServerMob)>,
) -> Vec<(MobId, MobKind, Vec3)> {
    mobs.filter(|(_, mob)| mob.kind.is_hostile())
        .map(|(id, mob)| (*id, mob.kind, mob.position))
        .collect()
}

/// The bare rare ores within `ORE_REACH` of `position`.
pub fn ores_near(chunks: &ChunkMap, position: Vec3, rare: &[BlockId]) -> Vec<(IVec3, BlockId)> {
    let from = position.floor().as_ivec3();
    super::brain::skills::seen_blocks(chunks, from, ORE_REACH, |id| rare.contains(&id))
        .into_iter()
        .filter_map(|cell| Some((cell, chunks.get_block(cell)?.id)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn awake() -> State {
        State {
            claude_started: true,
            busy: false,
            initiative: true,
            routines: true,
            gap: minutes(super::super::roles::Settings::default().watch_minutes),
        }
    }

    /// Counts `ticks` ticks, waking Claude at each as the server would: the wakes.
    fn run(watcher: &mut Watcher, ticks: u64, state: State) -> Vec<Wake> {
        let mut wakes = Vec::new();
        for _ in 0..ticks {
            watcher.tick();
            wakes.extend(watcher.next(state));
        }
        wakes
    }

    /// Counts `ticks` ticks, the server telling its lines at each: the lines, and the wakes.
    fn run_both(watcher: &mut Watcher, ticks: u64, state: State) -> (Vec<Said>, Vec<Wake>) {
        let (mut said, mut wakes) = (Vec::new(), Vec::new());
        for _ in 0..ticks {
            watcher.tick();
            said.extend(watcher.take_said(state));
            wakes.extend(watcher.next(state));
        }
        (said, wakes)
    }

    fn hurt(watcher: &mut Watcher, health: u32) {
        let seen = Seen {
            health: Some(health),
            ..Default::default()
        };
        watcher.look(&seen);
    }

    /// The bug caught: two things that happened close together each woke Claude, past the cap.
    #[test]
    fn two_events_inside_the_gap_make_one_message_and_the_second_waits() {
        let gap = awake().gap;
        let mut watcher = Watcher::default();
        watcher.note(Kind::Visitor, "Alice came".into());
        let first = run(&mut watcher, 1, awake());
        assert_eq!(first.len(), 1);
        watcher.note(Kind::Visitor, "Bob came".into());
        watcher.note(Kind::RareOre, "ore".into());
        let inside = run(&mut watcher, gap - 2, awake());
        assert!(inside.is_empty(), "{inside:?}");
        let after = run(&mut watcher, 2, awake());
        assert_eq!(after.len(), 1, "{after:?}");
        let Wake::Watch(text) = &after[0] else {
            panic!("{after:?}");
        };
        assert!(text.contains("Bob") && text.contains("ore"), "{text}");
        // whatever happens, never more than one message per gap
        let mut watcher = Watcher::default();
        let mut told = 0;
        for tick in 0..gap * 3 {
            watcher.note(Kind::Visitor, format!("player {tick}"));
            watcher.tick();
            told += watcher.next(awake()).iter().count();
        }
        assert!(told <= 3, "{told}");
    }

    /// The bug caught: Claude was woken, which costs, for what the server can say itself; or
    /// the line of the server named a key the languages do not have.
    #[test]
    fn simple_events_are_said_by_the_server_and_never_wake_claude() {
        let lang = |name: &str| {
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/lang");
            std::fs::read_to_string(dir.join(name)).unwrap()
        };
        let (en, fr) = (lang("en.ron"), lang("fr.ron"));
        let mut watcher = Watcher::default();
        hurt(&mut watcher, 20);
        hurt(&mut watcher, 2);
        watcher.look(&Seen {
            day_tick: DAY_DURATION_IN_TICKS - NIGHT_NOTICE / 2,
            ..Default::default()
        });
        let (said, wakes) = run_both(&mut watcher, awake().gap * 2, awake());
        assert!(wakes.is_empty(), "{wakes:?}");
        let keys: HashSet<&str> = said.iter().map(|said| said.key).collect();
        assert_eq!(keys.len(), 2, "{said:?}");
        for said in &said {
            let key = format!("\"{}\"", said.key);
            assert!(en.contains(&key) && fr.contains(&key), "{key}");
            assert!(!said.args.is_empty());
        }
        // told together, then not again within the gap of the server's lines
        let mut watcher = Watcher::default();
        let mut lines = 0;
        for health in (1..=20).rev().cycle().take(PROACTIVE_GAP as usize * 2) {
            hurt(&mut watcher, health);
            watcher.tick();
            lines += watcher.take_said(awake()).len();
        }
        assert!(lines <= 2, "{lines}");
        // the server speaks more often than Claude may be woken
        assert!(PROACTIVE_GAP <= awake().gap);
    }

    /// The bug caught: the night was told at each look while it was falling.
    #[test]
    fn night_is_told_once_per_dusk_not_at_every_tick() {
        let mut watcher = Watcher::default();
        let dusk = DAY_DURATION_IN_TICKS * 3 - NIGHT_NOTICE / 2;
        for tick in 0..NIGHT_NOTICE {
            watcher.look(&Seen {
                day_tick: dusk + tick,
                ..Default::default()
            });
        }
        let (said, _) = run_both(&mut watcher, 1, awake());
        assert_eq!(said.len(), 1);
        let (again, _) = run_both(&mut watcher, PROACTIVE_GAP * 2, awake());
        assert!(again.is_empty(), "{again:?}");
        // and the next dusk is told again
        watcher.look(&Seen {
            day_tick: dusk + DAY_DURATION_IN_TICKS,
            ..Default::default()
        });
        assert_eq!(run_both(&mut watcher, 1, awake()).0.len(), 1);
    }

    /// The bug caught: a watch the player turned off was still told.
    #[test]
    fn a_watch_turned_off_is_never_told() {
        let dir = tempfile::tempdir().unwrap();
        let mut watcher = Watcher::default();
        watcher.attach(Some(dir.path()));
        watcher
            .set_watches(&[], &[Kind::Hurt, Kind::Visitor])
            .unwrap();
        hurt(&mut watcher, 20);
        hurt(&mut watcher, 2);
        watcher.note(Kind::Visitor, "Alice came".into());
        let (said, wakes) = run_both(&mut watcher, awake().gap, awake());
        assert!(said.is_empty() && wakes.is_empty(), "{said:?} {wakes:?}");
        // kept for the next time the world opens
        let mut again = Watcher::default();
        again.attach(Some(dir.path()));
        assert!(!again.is_on(Kind::Hurt));
        assert!(again.is_on(Kind::Night));
    }

    /// The bug caught: a line that waited for the gap was told after its watch was turned off.
    #[test]
    fn a_line_that_waits_is_dropped_with_its_watch() {
        let dir = tempfile::tempdir().unwrap();
        let mut watcher = Watcher::default();
        watcher.attach(Some(dir.path()));
        watcher.note_simple(Kind::Night, "night falls".into(), Vec::new());
        assert_eq!(run_both(&mut watcher, 1, awake()).0.len(), 1);
        run(&mut watcher, PROACTIVE_GAP / 2, awake());
        hurt(&mut watcher, 20);
        hurt(&mut watcher, 2);
        watcher.set_watches(&[], &[Kind::Hurt]).unwrap();
        let (said, _) = run_both(&mut watcher, PROACTIVE_GAP, awake());
        assert!(said.is_empty(), "{said:?}");
    }

    /// The bug caught: a routine forgotten under another case than its own still ran once.
    #[test]
    fn a_routine_forgotten_while_it_waits_does_not_run() {
        let dir = tempfile::tempdir().unwrap();
        let mut watcher = Watcher::default();
        watcher.attach(Some(dir.path()));
        let routine = Routine {
            name: "Torches".into(),
            when: Kind::Night,
            act: "light the torches".into(),
            asked: "each evening light the torches".into(),
        };
        watcher.set_routine("Torches", Some(routine)).unwrap();
        watcher.note_simple(Kind::Night, "night falls".into(), Vec::new());
        watcher.set_routine("torches", None).unwrap();
        let wakes = run(&mut watcher, 1, awake());
        assert!(wakes.is_empty(), "{wakes:?}");
    }

    /// The bug caught: a common ore was taken for a rare one.
    #[test]
    fn a_rare_ore_is_one_rarer_than_most_ores() {
        let rare = rare_ores();
        for block in &rare {
            let ore = ORES.iter().find(|ore| ore.block == *block).unwrap();
            let commoner = ORES
                .iter()
                .filter(|other| other.attempts > ore.attempts)
                .count();
            assert!(commoner * 2 >= ORES.len(), "{block:?}");
        }
        assert!(rare.len() < ORES.len());
    }

    /// The bug caught: Claude was woken while the player talked to it or a thread worked, or
    /// while the player had never started it (a wake costs).
    #[test]
    fn nothing_is_told_while_the_player_just_wrote_or_a_thread_works() {
        let mut watcher = Watcher::default();
        watcher.player_wrote();
        watcher.note(Kind::Visitor, "Alice came".into());
        assert!(run(&mut watcher, QUIET_AFTER_PLAYER - 1, awake()).is_empty());
        let busy = State {
            busy: true,
            ..awake()
        };
        assert!(run(&mut watcher, 10, busy).is_empty());
        assert_eq!(run(&mut watcher, 1, awake()).len(), 1);

        let mut cold = Watcher::default();
        cold.note(Kind::Visitor, "Alice came".into());
        hurt(&mut cold, 20);
        hurt(&mut cold, 2);
        let never = State {
            claude_started: false,
            ..awake()
        };
        let (said, wakes) = run_both(&mut cold, awake().gap * 2, never);
        assert!(said.is_empty() && wakes.is_empty());
        let off = State {
            initiative: false,
            ..awake()
        };
        cold.note(Kind::Visitor, "Bob came".into());
        assert!(run(&mut cold, awake().gap * 2, off).is_empty());
    }

    /// The bug caught: a routine waited behind the cap of the watch, or ran at every look.
    #[test]
    fn a_routine_runs_once_per_event_and_past_the_watchs_gap() {
        let dir = tempfile::tempdir().unwrap();
        let mut watcher = Watcher::default();
        watcher.attach(Some(dir.path()));
        let routine = Routine {
            name: "Torches".into(),
            when: Kind::Night,
            act: "light the torches around the base".into(),
            asked: "each evening light the torches".into(),
        };
        watcher.set_routine("Torches", Some(routine)).unwrap();
        watcher.note(Kind::Visitor, "Alice came".into());
        assert!(matches!(
            run(&mut watcher, 1, awake())[..],
            [Wake::Watch(_)]
        ));
        watcher.note_simple(Kind::Night, "night falls".into(), Vec::new());
        watcher.note_simple(Kind::Night, "night falls".into(), Vec::new());
        let wakes = run(&mut watcher, ROUTINE_GAP / 2, awake());
        assert!(
            matches!(&wakes[..], [Wake::Routine(name, _)] if name == "Torches"),
            "{wakes:?}"
        );
        // even with the watch off, and without a Claude started: the player asked for it
        let cold = State {
            claude_started: false,
            initiative: false,
            ..awake()
        };
        run(&mut watcher, ROUTINE_GAP, cold);
        watcher.note_simple(Kind::Night, "night falls".into(), Vec::new());
        assert_eq!(run(&mut watcher, 1, cold).len(), 1);
        // kept for the next time the world opens
        let mut again = Watcher::default();
        again.attach(Some(dir.path()));
        assert_eq!(again.routines().len(), 1);
    }
}
