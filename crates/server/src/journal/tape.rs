//! The tape of a server: what it heard from outside, tick by tick. A tick is a pure function of
//! the world, of the dice (`shared::dice`) and of what [`heard`] returns, so each question asked
//! outside the simulation (the network, the hub, a clock, a thread that makes chunks) goes through
//! it: a server that keeps a journal writes the answers down, and a rerun reads them back instead
//! of asking.
//!
//! The tape is that of the thread of the server, as its dice: a question asked from another
//! thread, or from a server that keeps no journal, is simply asked.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use bevy::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use shared::{dice, REALTIME_TICKS_PER_SECOND};

use super::file::Entry;
use super::Fingerprint;
use crate::init::RealtimeTick;
use crate::world::data::ServerWorldMap;

/// The real-time ticks between two fingerprints of the world: a second.
const FINGERPRINT_EVERY: u64 = REALTIME_TICKS_PER_SECOND;

/// Whom the simulation asks. A new one goes last: the journals keep their numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Source {
    /// The clients that came and went.
    Connections,
    /// What the clients sent.
    Messages,
    /// The clients being sent away, whom a clock lets go.
    Dismissals,
    /// The account of a client that joins, or why it is refused.
    Proof,
    /// The round trips renet measured.
    RoundTrips,
    /// The chunks the pool finished.
    Chunks,
    /// Whether an order of chunks sorted aside is ready.
    Sorted,
    /// Whether the writer of the world is done.
    Writer,
    /// How many threads make chunks.
    Threads,
    /// The clock of the machine, as a mod reads it.
    Clock,
    /// Whether the clock lets a player speak, or run a command.
    Rate,
    /// Whether the clock leaves time for more of an edit of the world.
    EditTime,
    /// The hub, to the mods.
    Hub,
    /// The habitants the hub allows.
    Habitants,
    /// The hub, about the groups of the players.
    Parties,
    /// The hub, about this realm.
    Realm,
    /// The hub, about the player an operator named.
    Lookup,
    /// The files of the player beside the worlds: the blueprints.
    Files,
}

/// What a real-time tick heard, and what it came to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Frame {
    /// The answers, in the order they came: whose, the how-manieth question of the tick to it,
    /// and what it said. A question answered by nothing (the default of its type) is left out.
    pub heard: Vec<(Source, u32, Vec<u8>)>,
    /// The draws since the server started, at the end of the tick.
    pub drawn: u64,
    /// The world, at the end of one tick a second.
    pub world: Option<Fingerprint>,
    /// Whether the tick came to its end: the last of a server that crashed did not.
    pub ended: bool,
}

/// Where a rerun left what was recorded, first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parting {
    /// The real-time tick at whose end the two were seen to differ.
    pub tick: u64,
    /// What differs, in words.
    pub what: String,
}

enum Tape {
    /// No journal: the questions are asked.
    Off,
    Writing {
        frame: Frame,
        asked: Asked,
        to: Sender<Entry>,
        /// Where the ticks so far are to be copied, once this one ends.
        copy_to: Option<PathBuf>,
    },
    Reading {
        frames: Box<dyn Iterator<Item = Frame>>,
        /// The tick being played; none past the end.
        frame: Option<Frame>,
        asked: Asked,
        /// How many of the answers of the frame were given back.
        given: usize,
        read: Read,
        /// Whether the players of the server recorded left with tokens.
        tokens: bool,
    },
}

/// What a tape read back came to.
#[derive(Default)]
pub(super) struct Read {
    pub played: u64,
    pub parting: Option<Parting>,
    /// Whether the tick it stopped in is one the server recorded crashed in.
    pub crash_recorded: bool,
}

/// How many questions of the tick each source was asked.
#[derive(Default)]
struct Asked(Vec<u32>);

impl Asked {
    /// The number of a new question to `source`, from 0.
    fn next(&mut self, source: Source) -> u32 {
        let at = source as usize;
        if self.0.len() <= at {
            self.0.resize(at + 1, 0);
        }
        self.0[at] += 1;
        self.0[at] - 1
    }
}

thread_local! {
    static TAPE: RefCell<Tape> = const { RefCell::new(Tape::Off) };
}

/// Writes what this thread hears to `to` from now on.
pub(super) fn write(to: Sender<Entry>) {
    TAPE.set(Tape::Writing {
        frame: Frame::default(),
        asked: Asked::default(),
        to,
        copy_to: None,
    });
}

/// Plays `frames` to this thread from now on.
pub(super) fn read(mut frames: Box<dyn Iterator<Item = Frame>>, tokens: bool) {
    let frame = frames.next();
    TAPE.set(Tape::Reading {
        frames,
        frame,
        asked: Asked::default(),
        given: 0,
        read: Read::default(),
        tokens,
    });
}

/// Ends the tape of this thread. What the tick under way heard is written, without its end, when
/// it `crashed`: the server is rerun into it.
pub(super) fn stop(crashed: bool) -> Option<Read> {
    match TAPE.replace(Tape::Off) {
        Tape::Off => None,
        Tape::Writing { frame, to, .. } => {
            if crashed {
                let _ = to.send(Entry::Tick(frame));
            }
            None
        }
        Tape::Reading { frame, read, .. } => Some(Read {
            crash_recorded: frame.is_some_and(|frame| !frame.ended),
            ..read
        }),
    }
}

/// Whether this thread writes a tape.
pub(super) fn writing() -> bool {
    TAPE.with_borrow(|tape| matches!(tape, Tape::Writing { .. }))
}

/// Copies the journal, its world with it, into `folder` once the tick under way ends. Whether this
/// thread writes one.
pub(super) fn copy_to(folder: &Path) -> bool {
    TAPE.with_borrow_mut(|tape| match tape {
        Tape::Writing { copy_to, .. } => {
            *copy_to = Some(folder.to_path_buf());
            true
        }
        _ => false,
    })
}

/// Whether the players of the server recorded left with tokens.
pub(super) fn with_tokens() -> bool {
    TAPE.with_borrow(|tape| matches!(tape, Tape::Reading { tokens: true, .. }))
}

/// Whether this thread plays a journal back: nothing it asks outside is answered but by the tape.
pub(crate) fn rerunning() -> bool {
    TAPE.with_borrow(|tape| matches!(tape, Tape::Reading { .. }))
}

/// What `source` answers to `ask`, a question asked outside the simulation; from the tape in a
/// rerun, where `ask` is not called. The answers are written as bincode: `heard_as_text` for the
/// types that need the names of their fields.
pub(crate) fn heard<T>(source: Source, ask: impl FnOnce() -> T) -> T
where
    T: Serialize + DeserializeOwned + Default,
{
    heard_with(
        source,
        ask,
        |said| bincode::serialize(said).ok(),
        |bytes| bincode::deserialize(bytes).ok(),
    )
}

/// `heard`, the answer written as JSON: the types of the hub's API skip their empty fields.
pub(crate) fn heard_as_text<T>(source: Source, ask: impl FnOnce() -> T) -> T
where
    T: Serialize + DeserializeOwned + Default,
{
    heard_with(
        source,
        ask,
        |said| serde_json::to_vec(said).ok(),
        |bytes| serde_json::from_slice(bytes).ok(),
    )
}

fn heard_with<T: Default>(
    source: Source,
    ask: impl FnOnce() -> T,
    encode: impl Fn(&T) -> Option<Vec<u8>>,
    decode: impl Fn(&[u8]) -> Option<T>,
) -> T {
    let number = TAPE.with_borrow_mut(|tape| match tape {
        Tape::Off => None,
        Tape::Writing { asked, .. } | Tape::Reading { asked, .. } => Some(asked.next(source)),
    });
    let Some(number) = number else {
        return ask();
    };
    if rerunning() {
        return TAPE.with_borrow_mut(|tape| given(tape, source, number, decode));
    }
    let said = ask();
    if let Some(bytes) = encode(&said) {
        if encode(&T::default()).as_ref() != Some(&bytes) {
            TAPE.with_borrow_mut(|tape| {
                if let Tape::Writing { frame, .. } = tape {
                    frame.heard.push((source, number, bytes));
                }
            });
        }
    }
    said
}

/// The answer of `source` to its question `number` of the tick, on a tape being read.
fn given<T: Default>(
    tape: &mut Tape,
    source: Source,
    number: u32,
    decode: impl Fn(&[u8]) -> Option<T>,
) -> T {
    let Tape::Reading {
        frame: Some(frame),
        given,
        ..
    } = tape
    else {
        return T::default();
    };
    let answer = (frame.heard.iter())
        .find(|(from, at, _)| *from == source && *at == number)
        .and_then(|(_, _, bytes)| decode(bytes));
    *given += usize::from(answer.is_some());
    answer.unwrap_or_default()
}

/// Closes the real-time tick that ended: writes it down, or compares it with the one recorded, and
/// ends the server past the last. After every system of the tick.
pub(crate) fn end_tick_system(
    tick: Res<RealtimeTick>,
    world_map: Res<ServerWorldMap>,
    mut exit: MessageWriter<AppExit>,
) {
    TAPE.with_borrow_mut(|tape| match tape {
        Tape::Off => {}
        Tape::Writing {
            frame,
            asked,
            to,
            copy_to,
        } => {
            frame.drawn = dice::drawn();
            frame.ended = true;
            if tick.0.is_multiple_of(FINGERPRINT_EVERY) {
                frame.world = Some(Fingerprint::of(&world_map));
            }
            *asked = Asked::default();
            // a journal that cannot be written ends, not the server
            let _ = to.send(Entry::Tick(std::mem::take(frame)));
            if let Some(folder) = copy_to.take() {
                let _ = to.send(Entry::CopyTo(folder));
            }
        }
        Tape::Reading {
            frames,
            frame,
            asked,
            given,
            read,
            ..
        } => {
            if let Some(recorded) = frame.as_ref() {
                read.played += 1;
                if read.parting.is_none() {
                    let what = difference(recorded, *given, &world_map);
                    if let Some(what) = what {
                        warn!(
                            "The rerun parts from the journal at tick {}: {what}",
                            tick.0
                        );
                        read.parting = Some(Parting { tick: tick.0, what });
                    }
                }
            }
            *asked = Asked::default();
            *given = 0;
            *frame = frames.next();
            if frame.is_none() {
                exit.write(AppExit::Success);
            }
        }
    });
}

/// How the tick that ended differs from the one `recorded`, `given` of whose answers were asked
/// for again.
fn difference(recorded: &Frame, given: usize, world_map: &ServerWorldMap) -> Option<String> {
    let mut what = Vec::new();
    if !recorded.ended {
        what.push("the server recorded crashed in this tick, this one did not".to_string());
    }
    if let Some(world) = &recorded.world {
        let parts = Fingerprint::of(world_map).parted_from(world);
        if !parts.is_empty() {
            what.push(format!("the {} are not the same", parts.join(", the ")));
        }
    }
    if recorded.ended && recorded.drawn != dice::drawn() {
        let (then, now) = (recorded.drawn, dice::drawn());
        what.push(format!("the dice were drawn {now} times, {then} then"));
    }
    if given < recorded.heard.len() {
        let mut unasked: Vec<String> = (recorded.heard.iter())
            .map(|(source, _, _)| format!("{source:?}"))
            .collect();
        unasked.dedup();
        let (all, unasked) = (recorded.heard.len(), unasked.join(", "));
        what.push(format!(
            "{given} of its {all} answers were asked for ({unasked})"
        ));
    }
    (!what.is_empty()).then(|| what.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{channel, Receiver};

    fn end(tape: &mut Tape) {
        match tape {
            Tape::Writing {
                frame, asked, to, ..
            } => {
                *asked = Asked::default();
                to.send(Entry::Tick(std::mem::take(frame))).unwrap();
            }
            Tape::Reading {
                frames,
                frame,
                asked,
                ..
            } => {
                *asked = Asked::default();
                *frame = frames.next();
            }
            Tape::Off => {}
        }
    }

    fn ticks(entries: &Receiver<Entry>) -> Vec<Frame> {
        let tick = |entry| match entry {
            Entry::Tick(frame) => Some(frame),
            Entry::CopyTo(_) => None,
        };
        entries.iter().filter_map(tick).collect()
    }

    /// The answers of three ticks, two questions to the same source in each.
    fn ask(mut answers: impl FnMut() -> u32) -> Vec<[u32; 2]> {
        (0..3)
            .map(|_| {
                let said = [0; 2].map(|_| heard(Source::Clock, &mut answers));
                TAPE.with_borrow_mut(end);
                said
            })
            .collect()
    }

    #[test]
    fn a_tape_gives_each_question_of_each_tick_its_answer_and_asks_nothing() {
        let (to, frames) = channel();
        write(to);
        // 0, nothing, is not written: the answer after it must not take its place
        let mut said = [0, 5, 7, 0, 0, 0].into_iter();
        let first = ask(|| said.next().unwrap());
        stop(false);
        let frames = ticks(&frames);
        assert_eq!(frames.iter().map(|f| f.heard.len()).sum::<usize>(), 2);

        read(Box::new(frames.into_iter()), false);
        assert!(rerunning());
        let again = ask(|| panic!("asked again"));
        stop(false);
        assert_eq!(first, again);
        assert!(!rerunning());
    }

    #[test]
    fn what_the_tick_of_a_crash_heard_is_written_as_not_ended() {
        let (to, frames) = channel();
        write(to);
        heard(Source::Clock, || 3u32);
        stop(true);
        let frames = ticks(&frames);
        assert_eq!(frames.len(), 1);
        assert!(!frames[0].ended);
    }
}
