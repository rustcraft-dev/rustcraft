//! The time of each system, from the spans Bevy opens around every run of a system (its `trace`
//! feature), and of the spans our own crates open (`info_span!` in `client`, `server`,
//! `shared`). A layer of the log adds each run's time to the span's name while the measures are
//! on (`rc_core::perf`); the report drains the totals once a second and at each frame's end.
//!
//! Every other span is refused when its call site registers: Bevy's spans of schedules, of
//! conditions cost nothing then. A system's span is made once, when the system is added, and
//! only if the report was on when the game started (`want_spans`, from `main`): otherwise Bevy
//! holds an empty span, which costs nothing. Made, a run costs its enter and exit (`span_cost`).
//!
//! A thousand systems run on the main thread each frame, and a run's enter and exit missed the
//! caches several times: their spans must not be looked up in the registry, whose slab and locks
//! miss the caches between two systems. Each thread keeps the timing of the systems' spans it
//! entered by span id, side by side (`Known`), and the timing of a span entered rides with it
//! until it is left (`Entered`). Nor do they go through the log's stack (the registry, the
//! filter, each layer): the app's systems are made under a dispatcher of ours (`SystemSpans`)
//! that times their enters and exits itself and hands everything else to the log's stack. And
//! the clock is the processor's counter where it can be (`clock`). `frame_span_cost` measures a
//! frame's worth; `bench_schedule_steps` with `BENCH_SPANS_MODES` (the client's) what the
//! spans cost the main schedule's steps, against none, in one run (`BENCH_MODE`).
//!
//! The commands a system queued are timed when they are applied, as `<system> [commands]`.
//! A system that runs a schedule (`run_fixed_main_schedule`, the state transitions) includes
//! the systems it runs.
//!
//! Where each system runs (`Place`): the step of the main schedule whose schedule holds it, the
//! render world, or elsewhere (the integrated server, our spans outside systems). Read from the
//! schedules of both worlds once they run (`learn_places`), so that the systems of a slow frame
//! are told by step. A system of the main schedule tells `rc_core::perf` while it runs, so that
//! the zones it runs count as the main schedule's.

use std::any::TypeId;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;

use bevy::app::{App, Plugin};
use bevy::ecs::schedule::Schedules;
use bevy::ecs::world::World;
use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::level_filters::LevelFilter;
use bevy::log::tracing::subscriber::Interest;
use bevy::log::tracing::{dispatcher, span, Dispatch, Event, Metadata, Subscriber};
use bevy::log::tracing_subscriber::layer::Context;
use bevy::log::tracing_subscriber::registry::LookupSpan;
use bevy::log::tracing_subscriber::{Layer, Registry};

use super::recorder::PHASE_NAMES;

/// Where a system runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Place {
    /// The steps of the main schedule, in the order of `PHASE_NAMES`.
    First = 1,
    Fixed,
    Update,
    Post,
    Last,
    /// A schedule of the main world that no step names (one a system of ours runs).
    MainOther,
    /// The extract of the render world, on the main thread between two frames.
    Extract,
    /// The render world, on its own thread beside the main schedule.
    Render,
    /// A system that runs a schedule: its time is that of the systems it runs.
    Wrapper,
    /// The integrated server, our spans outside systems, a system not seen in a schedule.
    #[default]
    Elsewhere = 10,
}

impl Place {
    const ALL: [Place; 10] = [
        Place::Elsewhere,
        Place::First,
        Place::Fixed,
        Place::Update,
        Place::Post,
        Place::Last,
        Place::MainOther,
        Place::Extract,
        Place::Render,
        Place::Wrapper,
    ];

    fn from_u8(value: u8) -> Self {
        Self::ALL
            .into_iter()
            .find(|place| *place as u8 == value)
            .unwrap_or_default()
    }

    /// Whether its systems hold the main schedule back.
    pub fn is_main(self) -> bool {
        matches!(
            self,
            Place::First
                | Place::Fixed
                | Place::Update
                | Place::Post
                | Place::Last
                | Place::MainOther
        )
    }

    /// Its name in the report: a step's (`PHASE_NAMES`), or what it is.
    pub fn name(self) -> &'static str {
        match self {
            Place::First | Place::Fixed | Place::Update | Place::Post | Place::Last => {
                PHASE_NAMES[self as usize - 1]
            }
            Place::MainOther => "main, other schedules",
            Place::Extract => "extract",
            Place::Render => "render world",
            Place::Wrapper => "schedule runners",
            Place::Elsewhere => "elsewhere",
        }
    }

    /// The place of the systems of the main world's schedule labelled `label` (its `Debug`).
    fn of_main_schedule(label: &str) -> Self {
        match label {
            "First" | "PreUpdate" | "StateTransition" | "FrameStart" => Place::First,
            "RunFixedMainLoop" | "FixedMain" | "FixedFirst" | "FixedPreUpdate" | "FixedUpdate"
            | "FixedPostUpdate" | "FixedLast" => Place::Fixed,
            "Update" | "SpawnScene" => Place::Update,
            "PostUpdate" => Place::Post,
            "Last" | "FrameEnd" => Place::Last,
            "Main" => Place::Wrapper,
            "PreStartup" | "Startup" | "PostStartup" => Place::Elsewhere,
            // the state transitions run in StateTransition
            label
                if label.starts_with("OnEnter(")
                    || label.starts_with("OnExit(")
                    || label.starts_with("OnTransition") =>
            {
                Place::First
            }
            _ => Place::MainOther,
        }
    }
}

/// Systems that run schedules: their time is that of the systems they run.
pub const WRAPPERS: [&str; 8] = [
    "run_fixed_main_schedule",
    "run_render_schedule",
    "StateTransition",
    "run_enter_schedule",
    "transitions::run_enter",
    "transitions::run_exit",
    "FixedMain::run_fixed_main",
    "Main::run_main",
];

pub fn is_wrapper(name: &str) -> bool {
    WRAPPERS.iter().any(|w| name.contains(w))
}

/// The runs of one name. Made once per name and kept for the whole run (`timing_named`).
#[derive(Default)]
struct Timing {
    name: String,
    /// A `Place` as `u8`.
    place: AtomicU8,
    /// Of a span of another app (`on_main_thread`): always `Place::Elsewhere`.
    elsewhere: bool,
    total_ns: AtomicU64,
    calls: AtomicU32,
    max_ns: AtomicU64,
    /// The time of the frame numbered in its high bits (`FrameNs`).
    frame_ns: AtomicU64,
    render_stage: Option<usize>,
}

/// The number of the frame being timed, in the low `FrameNs::FRAME_BITS` bits: a name's time in a
/// frame is kept with the frame's number, so that a new frame starts over without a write to
/// each of the thousands of names (`next_frame`), and is read only for a slow frame
/// (`take_frame`).
static FRAME: AtomicU64 = AtomicU64::new(0);

/// A name's time in a frame: the frame's number in the high bits, its ns in the low ones.
struct FrameNs;

impl FrameNs {
    /// 16.7 million frames (77 hours at 60 FPS) before a number comes again, and up to 18
    /// minutes of a name's time in one frame.
    const FRAME_BITS: u32 = 24;
    const NS_BITS: u32 = 64 - Self::FRAME_BITS;
    const NS: u64 = (1 << Self::NS_BITS) - 1;

    fn current() -> u64 {
        FRAME.load(Ordering::Relaxed) & ((1 << Self::FRAME_BITS) - 1)
    }

    /// `kept` with `ns` more in `frame`: the time of another frame is dropped.
    fn add(kept: u64, frame: u64, ns: u64) -> u64 {
        let before = if kept >> Self::NS_BITS == frame {
            kept & Self::NS
        } else {
            0
        };
        frame << Self::NS_BITS | before.saturating_add(ns).min(Self::NS)
    }

    /// The ns of `frame` in `kept`.
    fn of(kept: u64, frame: u64) -> u64 {
        if kept >> Self::NS_BITS == frame {
            kept & Self::NS
        } else {
            0
        }
    }
}

/// Whether the spans of the systems are made: set before the systems are added.
static SPANS_WANTED: AtomicBool = AtomicBool::new(false);

/// Makes the spans of the systems added from now on, to be timed.
pub fn want_spans(on: bool) {
    SPANS_WANTED.store(on, Ordering::Relaxed);
    MAIN_THREAD.with(|main| main.set(true));
    // the clock is chosen before any span is timed, not in a system's first run
    if on {
        clock::ns(0);
    }
}

/// The clock of the spans' runs: the processor's time stamp counter where the system keeps time
/// with it, and `Instant` elsewhere. A thousand systems a frame read it twice each: `Instant` on
/// Linux waits for the loads before it to complete (a fenced read of the counter, then the
/// kernel's page of time), about 20 ns and the misses of the system's last loads.
mod clock {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;
    use web_time::Instant;

    /// Nanoseconds per tick of the counter with 32 bits of fraction, when it is read; chosen once.
    static SCALE: OnceLock<Option<u64>> = OnceLock::new();
    /// Since when `Instant` counts, where the counter is not read.
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    /// `Instant` even where the counter is read: a benchmark's comparison of the two.
    #[doc(hidden)]
    pub static BENCH_INSTANT: AtomicBool = AtomicBool::new(false);

    /// The scale of the counter where it can stand for the time: invariant (its rate does not
    /// follow the cores' frequency) and the kernel's own clock source, which it is only where it
    /// found the counters of the cores in step. Measured against `Instant` over 2 ms.
    fn counter_scale() -> Option<u64> {
        #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
        #[allow(unused_unsafe)]
        {
            use std::arch::x86_64::{__cpuid, _rdtsc};
            // SAFETY: every x86_64 processor has `cpuid`, and leaves past its last read as zeros
            let invariant = unsafe {
                __cpuid(0x8000_0000).eax >= 0x8000_0007 && __cpuid(0x8000_0007).edx & (1 << 8) != 0
            };
            let source = std::fs::read_to_string(
                "/sys/devices/system/clocksource/clocksource0/current_clocksource",
            )
            .ok()?;
            if !invariant || source.trim() != "tsc" {
                return None;
            }
            let start = Instant::now();
            // SAFETY: reading the counter has no requirement
            let first = unsafe { _rdtsc() };
            while start.elapsed().as_micros() < 2_000 {
                std::hint::spin_loop();
            }
            let ns = start.elapsed().as_nanos();
            let ticks = unsafe { _rdtsc() }.wrapping_sub(first);
            (ticks > 0).then(|| ((ns << 32) / u128::from(ticks)) as u64)
        }
        #[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
        None
    }

    fn scale() -> Option<u64> {
        *SCALE.get_or_init(counter_scale)
    }

    /// Now, in ticks of the clock.
    #[inline]
    pub(super) fn now() -> u64 {
        #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
        if scale().is_some() && !BENCH_INSTANT.load(Ordering::Relaxed) {
            // SAFETY: reading the counter has no requirement
            #[allow(unused_unsafe)]
            return unsafe { std::arch::x86_64::_rdtsc() };
        }
        EPOCH.get_or_init(Instant::now).elapsed().as_nanos() as u64
    }

    /// `ticks` of the clock in nanoseconds.
    #[inline]
    pub(super) fn ns(ticks: u64) -> u64 {
        match scale() {
            Some(scale) if !BENCH_INSTANT.load(Ordering::Relaxed) => {
                ((u128::from(ticks) * u128::from(scale)) >> 32) as u64
            }
            _ => ticks,
        }
    }
}

#[doc(hidden)]
pub use clock::BENCH_INSTANT;

thread_local! {
    /// Whether this thread builds the app, its main and render worlds (the one that called
    /// `want_spans`): a system made on another thread is of another app, as the integrated
    /// server's, whose systems of Bevy bear the same names as the client's.
    static MAIN_THREAD: Cell<bool> = const { Cell::new(false) };
}

fn on_main_thread() -> bool {
    MAIN_THREAD.with(Cell::get)
}

/// Every name timed so far, and the same by name (two spans of one name share it).
static TIMINGS: Mutex<Vec<&'static Timing>> = Mutex::new(Vec::new());
/// By name, and whether made off the main thread (`on_main_thread`).
static BY_NAME: Mutex<Option<HashMap<(String, bool), &'static Timing>>> = Mutex::new(None);
/// The place of each system seen in a schedule (`learn_places`).
static PLACES: Mutex<Option<HashMap<String, Place>>> = Mutex::new(None);

/// What a span is timed as: kept in its extensions, and by the threads that enter it (`Known`).
#[derive(Clone, Copy)]
struct Timed {
    timing: &'static Timing,
    /// A system's span (`system`, `system_commands`), rather than a zone of ours or a stage of
    /// the render trace.
    system: bool,
}

thread_local! {
    /// The spans entered on this thread and not yet left, with when, and the time of the systems
    /// run inside them (ns), which is not theirs (`on_exit`); and the systems' spans this thread
    /// entered (`Known`).
    static THREAD: RefCell<(Vec<Entered>, Known)> = const {
        RefCell::new((
            Vec::new(),
            Known {
                by_id: Vec::new(),
                closed: 0,
            },
        ))
    };
}

/// A span entered on this thread (`THREAD`), with what it is timed as.
struct Entered {
    id: u64,
    timed: Option<Timed>,
    /// When, in ticks of the clock (`clock`).
    at: u64,
    nested_ns: u64,
}

/// How many of the last systems' spans closed are remembered (`CLOSED`): a thread that missed
/// more forgets every span it knew.
const CLOSED_RING: usize = 256;
/// The ids of the last systems' spans closed, the latest at `CLOSED_COUNT - 1` modulo the ring.
static CLOSED: Mutex<[u64; CLOSED_RING]> = Mutex::new([0; CLOSED_RING]);
/// How many systems' spans closed since the start, written with `CLOSED` held.
static CLOSED_COUNT: AtomicU64 = AtomicU64::new(0);

/// The systems' spans a thread entered, by id: a system's span lives as long as its system, so
/// its timing is found again on each run without a look in the registry. A span id is given
/// again once its span closed: the thread forgets the ids of those closed (`CLOSED`) before it
/// reads one. The zones of ours and the stages of the render trace, made and closed at each
/// run, are looked up each time.
///
/// They are kept by the low bits of their ids (`KNOWN_BITS`), one span each, as a cache: the
/// registry counts the ids of the spans made on a thread up from 1 in their low bits, so the
/// systems' spans, all made on the main thread, each find their own entry, beside those of the
/// systems added with them, in a line of memory or two where a table of hashes missed the caches
/// twice a run. Another span of the same low bits takes the entry; the full id tells them apart.
struct Known {
    /// The id of each span known and its timing (an id is never 0), by `KNOWN_BITS` of the id.
    by_id: Vec<(u64, Option<&'static Timing>)>,
    /// `CLOSED_COUNT` when the ids of the spans closed were last forgotten.
    closed: u64,
}

/// The low bits of a span's id that place it in `Known`: up to 16,384 spans, half a MiB.
const KNOWN_BITS: u32 = 14;

impl Known {
    fn entry(id: u64) -> usize {
        (id & ((1 << KNOWN_BITS) - 1)) as usize
    }

    fn get(&mut self, id: u64) -> Option<Timed> {
        if CLOSED_COUNT.load(Ordering::Acquire) != self.closed {
            let ring = CLOSED.lock().unwrap();
            let count = CLOSED_COUNT.load(Ordering::Relaxed);
            if count - self.closed > CLOSED_RING as u64 {
                self.by_id.clear();
            } else {
                for closed in self.closed..count {
                    self.forget(ring[closed as usize % CLOSED_RING]);
                }
            }
            self.closed = count;
        }
        match self.by_id.get(Self::entry(id)) {
            Some(&(known, Some(timing))) if known == id => Some(Timed {
                timing,
                system: true,
            }),
            _ => None,
        }
    }

    /// Keeps a system's span.
    fn insert(&mut self, id: u64, timed: Timed) {
        let entry = Self::entry(id);
        if self.by_id.len() <= entry {
            self.by_id.resize(entry + 1, (0, None));
        }
        self.by_id[entry] = (id, Some(timed.timing));
    }

    fn forget(&mut self, id: u64) {
        if let Some(known) = self
            .by_id
            .get_mut(Self::entry(id))
            .filter(|known| known.0 == id)
        {
            *known = (0, None);
        }
    }
}

/// A name's time over a second: total, runs, longest run (ms).
#[derive(Clone, Debug, PartialEq)]
pub struct SystemSecond {
    pub name: String,
    pub place: Place,
    pub total_ms: f64,
    pub calls: u32,
    pub max_ms: f64,
}

/// A name's time in a frame (ms).
pub type FrameSystem = (String, f32, Place);

/// Whether `target`, the module of a call site, is of a crate of the game.
fn is_ours(target: &str) -> bool {
    let krate = target.split("::").next().unwrap_or(target);
    ["client", "server", "shared"].contains(&krate) || krate.starts_with("rc_")
}

/// Whether the spans of this call site are timed.
fn timed(meta: &Metadata<'_>) -> bool {
    let target = meta.target();
    super::render_trace::stage(target, meta.name()).is_some()
        || (matches!(meta.name(), "system" | "system_commands") && target.starts_with("bevy_ecs"))
        || is_ours(target)
}

/// The place of the system named `name` (`<system> [commands]` is its system's) in `places`.
fn place_in(places: &HashMap<String, Place>, name: &str) -> Place {
    let system = name.strip_suffix(" [commands]").unwrap_or(name);
    places.get(system).copied().unwrap_or_default()
}

/// The timing of the spans named `name`, those of another app (`elsewhere`) apart.
fn timing_named(name: String, elsewhere: bool, render_stage: Option<usize>) -> &'static Timing {
    let mut by_name = BY_NAME.lock().unwrap();
    let by_name = by_name.get_or_insert_with(HashMap::new);
    let key = (name, elsewhere);
    if let Some(timing) = by_name.get(&key) {
        return timing;
    }
    let name = key.0.clone();
    let place = match elsewhere {
        _ if render_stage.is_some() => Place::Render,
        true => Place::Elsewhere,
        false => PLACES
            .lock()
            .unwrap()
            .as_ref()
            .map_or(Place::Elsewhere, |places| place_in(places, &name)),
    };
    let timing: &'static Timing = Box::leak(Box::new(Timing {
        name,
        place: AtomicU8::new(place as u8),
        elsewhere,
        render_stage,
        ..Default::default()
    }));
    by_name.insert(key, timing);
    TIMINGS.lock().unwrap().push(timing);
    timing
}

/// The place of every system of the schedules of `world`, added to `places`: the render
/// world's are `Place::Render` (its extract's `Place::Extract`), the main world's by the step
/// that runs their schedule. A name already there keeps its place: give the main world first.
pub fn places_of(world: &World, render: bool, places: &mut HashMap<String, Place>) {
    let Some(schedules) = world.get_resource::<Schedules>() else {
        return;
    };
    for (label, schedule) in schedules.iter() {
        let label = format!("{label:?}");
        let place = match (render, label.as_str()) {
            (true, "ExtractSchedule") => Place::Extract,
            (true, _) => Place::Render,
            (false, label) => Place::of_main_schedule(label),
        };
        let mut add = |name: String| {
            let place = if is_wrapper(&name) {
                Place::Wrapper
            } else {
                place
            };
            places.entry(name).or_insert(place);
        };
        // A schedule that ran holds its systems apart from its graph
        match schedule.systems() {
            Ok(systems) => systems.for_each(|(_, system)| add(system.name().to_string())),
            Err(_) => schedule
                .graph()
                .systems
                .iter()
                .for_each(|(_, system, _)| add(system.name().to_string())),
        }
    }
}

/// How many systems the schedules of `world` hold: they are read again when it changes.
pub fn systems_count(world: &World) -> usize {
    world.get_resource::<Schedules>().map_or(0, |schedules| {
        schedules.iter().map(|(_, s)| s.systems_len()).sum()
    })
}

/// Sets where each system runs (`places_of`), for the names timed so far and to come.
pub fn learn_places(places: HashMap<String, Place>) {
    for timing in TIMINGS
        .lock()
        .unwrap()
        .iter()
        .filter(|t| !t.elsewhere && t.render_stage.is_none())
    {
        let place = place_in(&places, &timing.name);
        timing.place.store(place as u8, Ordering::Relaxed);
    }
    *PLACES.lock().unwrap() = Some(places);
}

/// The layer, outermost of ours so that its refusals hold (`main.rs`).
pub struct SystemTimes;

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for SystemTimes {
    fn register_callsite(&self, meta: &'static Metadata<'static>) -> Interest {
        if !meta.is_span() {
            Interest::always()
        } else if timed(meta) {
            // asked at each span made: made only while wanted
            Interest::sometimes()
        } else {
            Interest::never()
        }
    }

    fn enabled(&self, meta: &Metadata<'_>, _: Context<'_, S>) -> bool {
        !meta.is_span() || (timed(meta) && SPANS_WANTED.load(Ordering::Relaxed))
    }

    fn on_new_span(&self, attrs: &span::Attributes<'_>, id: &span::Id, ctx: Context<'_, S>) {
        let meta = attrs.metadata();
        let render_stage = super::render_trace::stage(meta.target(), meta.name());
        let name = if let Some(stage) = render_stage {
            format!("wgpu.{}", super::render_trace::STAGES[stage])
        } else if matches!(meta.name(), "system" | "system_commands") {
            struct Name(Option<String>);
            impl Visit for Name {
                fn record_str(&mut self, field: &Field, value: &str) {
                    if field.name() == "name" {
                        self.0 = Some(value.to_string());
                    }
                }
                fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
                    if field.name() == "name" {
                        self.0 = Some(format!("{value:?}").trim_matches('"').to_string());
                    }
                }
            }
            let mut name = Name(None);
            attrs.record(&mut name);
            let name = name.0.unwrap_or_else(|| "system".into());
            // the commands a system queued, applied later
            if meta.name() == "system_commands" {
                format!("{name} [commands]")
            } else {
                name
            }
        } else {
            format!("{}::{}", meta.target(), meta.name())
        };
        if let Some(span) = ctx.span(id) {
            // a system is made with its app: off the main thread, in another app
            let system = matches!(meta.name(), "system" | "system_commands");
            let elsewhere = system && !on_main_thread();
            span.extensions_mut().insert(Timed {
                timing: timing_named(name, elsewhere, render_stage),
                system,
            });
        }
    }

    fn on_close(&self, id: span::Id, ctx: Context<'_, S>) {
        let system = ctx.span(&id).is_some_and(|span| {
            span.extensions()
                .get::<Timed>()
                .is_some_and(|timed| timed.system)
        });
        if system {
            // the threads that knew it forget it before its id is given again (`Known`)
            let mut ring = CLOSED.lock().unwrap();
            let count = CLOSED_COUNT.load(Ordering::Relaxed);
            ring[count as usize % CLOSED_RING] = id.into_u64();
            CLOSED_COUNT.store(count + 1, Ordering::Release);
        }
    }

    fn on_enter(&self, id: &span::Id, ctx: Context<'_, S>) {
        if !rc_core::perf::enabled() {
            return;
        }
        let id_bits = id.into_u64();
        THREAD.with_borrow_mut(|(entered, known)| {
            let timed = known.get(id_bits).or_else(|| {
                let timed = ctx
                    .span(id)
                    .and_then(|span| span.extensions().get::<Timed>().copied());
                if let Some(timed) = timed.filter(|timed| timed.system) {
                    known.insert(id_bits, timed);
                }
                timed
            });
            enter(entered, id_bits, timed);
        });
    }

    fn on_exit(&self, id: &span::Id, _: Context<'_, S>) {
        let id_bits = id.into_u64();
        let left = THREAD.with_borrow_mut(|(entered, _)| {
            let at = entered_at(entered, id_bits)?;
            Some(leave(entered, at))
        });
        if let Some((ns, timed)) = left {
            account(ns, timed);
        }
    }
}

/// Starts the timing of the span `id_bits`, timed as `timed`, entered on this thread.
fn enter(entered: &mut Vec<Entered>, id_bits: u64, timed: Option<Timed>) {
    let main = timed
        .is_some_and(|timed| Place::from_u8(timed.timing.place.load(Ordering::Relaxed)).is_main());
    rc_core::perf::enter_system(main);
    entered.push(Entered {
        id: id_bits,
        timed,
        at: clock::now(),
        nested_ns: 0,
    });
}

/// Where the span `id_bits` is in the spans entered on this thread, the latest first.
fn entered_at(entered: &[Entered], id_bits: u64) -> Option<usize> {
    match entered.last() {
        Some(last) if last.id == id_bits => Some(entered.len() - 1),
        _ => entered.iter().rposition(|entered| entered.id == id_bits),
    }
}

/// Leaves the span entered at `at` on this thread: its own time (ns) and what it is timed as.
fn leave(entered: &mut Vec<Entered>, at: usize) -> (u64, Option<Timed>) {
    // A system that waits on a task pool (a `scope`) runs other systems' tasks on its thread
    // meanwhile: their time is theirs, not the waiting system's, nor that of the spans it is
    // in. So a span's time is its own, and the span around it is told what to take off.
    let left = entered.remove(at);
    let elapsed = clock::ns(clock::now().saturating_sub(left.at));
    let own = elapsed.saturating_sub(left.nested_ns);
    let system = left.timed.is_some_and(|timed| timed.system);
    if let Some(around) = at.checked_sub(1).and_then(|at| entered.get_mut(at)) {
        around.nested_ns += if system { elapsed } else { left.nested_ns };
    }
    (own, left.timed)
}

/// Adds a run of `ns` to what the span left is timed as.
fn account(ns: u64, timed: Option<Timed>) {
    rc_core::perf::leave_system();
    if let Some(Timed { timing, .. }) = timed {
        if let Some(stage) = timing.render_stage {
            super::render_trace::add_call(stage, ns);
        }
        timing.total_ns.fetch_add(ns, Ordering::Relaxed);
        timing.calls.fetch_add(1, Ordering::Relaxed);
        // a run seldom the longest: no write then
        if ns > timing.max_ns.load(Ordering::Relaxed) {
            timing.max_ns.fetch_max(ns, Ordering::Relaxed);
        }
        let frame = FrameNs::current();
        let _ = timing
            .frame_ns
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |kept| {
                Some(FrameNs::add(kept, frame, ns))
            });
    }
}

/// The dispatcher of the thread that makes the app while the systems are timed, in front of the
/// log's (`SystemSpansPlugin`). Bevy makes a system's span with the dispatcher of the thread that
/// makes the system, and each run enters and leaves it through that dispatcher, on whatever thread
/// the system runs. Through the log's stack a run cost about 0.6 µs in a world (the registry's
/// stack of spans and its counts, the filter's lock, each layer in turn): a thousand systems a
/// frame, 1 ms of the main thread. This one times the enters and exits of the systems' spans
/// itself, and hands everything else to the log's stack as it is: every span is made, recorded,
/// cloned and closed there, with its ids, so their names, places and the forgetting of the closed
/// ones (`SystemTimes`) are as before. Only the log's stack no longer sees a system entered: a
/// line of the log does not name the system it was written in.
struct SystemSpans {
    log: Dispatch,
    max_level: LevelFilter,
}

impl SystemSpans {
    /// What the span `id` is timed as when it is a system's: known on this thread, or read once
    /// from the registry.
    fn system(&self, id: &span::Id, known: &mut Known) -> Option<Timed> {
        let id_bits = id.into_u64();
        known.get(id_bits).or_else(|| {
            let timed = self
                .log
                .downcast_ref::<Registry>()?
                .span(id)?
                .extensions()
                .get::<Timed>()
                .copied()
                .filter(|timed| timed.system)?;
            known.insert(id_bits, timed);
            Some(timed)
        })
    }
}

impl Subscriber for SystemSpans {
    fn register_callsite(&self, meta: &'static Metadata<'static>) -> Interest {
        self.log.register_callsite(meta)
    }

    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(self.max_level)
    }

    fn enabled(&self, meta: &Metadata<'_>) -> bool {
        self.log.enabled(meta)
    }

    fn new_span(&self, span: &span::Attributes<'_>) -> span::Id {
        self.log.new_span(span)
    }

    fn record(&self, span: &span::Id, values: &span::Record<'_>) {
        self.log.record(span, values);
    }

    fn record_follows_from(&self, span: &span::Id, follows: &span::Id) {
        self.log.record_follows_from(span, follows);
    }

    fn event(&self, event: &Event<'_>) {
        self.log.event(event);
    }

    fn enter(&self, id: &span::Id) {
        match BENCH_MODE.load(Ordering::Relaxed) {
            BENCH_APART => {}
            BENCH_LOG => return self.log.enter(id),
            _ => return,
        }
        let system = THREAD.with_borrow_mut(|(entered, known)| {
            let timed = self.system(id, known)?;
            if rc_core::perf::enabled() {
                enter(entered, id.into_u64(), Some(timed));
            }
            Some(())
        });
        if system.is_none() {
            self.log.enter(id);
        }
    }

    fn exit(&self, id: &span::Id) {
        match BENCH_MODE.load(Ordering::Relaxed) {
            BENCH_APART => {}
            BENCH_LOG => return self.log.exit(id),
            _ => return,
        }
        let id_bits = id.into_u64();
        let system =
            THREAD.with_borrow_mut(|(entered, known)| match entered_at(entered, id_bits) {
                Some(at) if entered[at].timed.is_some_and(|timed| timed.system) => {
                    Some(Some(leave(entered, at)))
                }
                // another span, which the log's stack entered
                Some(_) => None,
                // a system's span entered while the measures were off
                None => self.system(id, known).map(|_| None),
            });
        match system {
            Some(Some((ns, timed))) => account(ns, timed),
            Some(None) => {}
            None => self.log.exit(id),
        }
    }

    fn clone_span(&self, id: &span::Id) -> span::Id {
        self.log.clone_span(id)
    }

    fn try_close(&self, id: span::Id) -> bool {
        self.log.try_close(id)
    }

    fn current_span(&self) -> tracing_core::span::Current {
        self.log.current_span()
    }

    unsafe fn downcast_raw(&self, id: TypeId) -> Option<*const ()> {
        if id == TypeId::of::<Self>() {
            Some(self as *const Self as *const ())
        } else if id == TypeId::of::<Registry>() {
            let registry = self.log.downcast_ref::<Registry>()?;
            Some(registry as *const Registry as *const ())
        } else {
            None
        }
    }
}

/// How `SystemSpans` treats the enters and exits of the spans, which a benchmark switches between
/// frames to compare them in one run (`bench_schedule_steps`): apart (the game's), through the
/// log's stack (as without `SystemSpans`), or not at all (none is timed, as without spans).
#[doc(hidden)]
pub static BENCH_MODE: AtomicU8 = AtomicU8::new(BENCH_APART);
#[doc(hidden)]
pub const BENCH_APART: u8 = 0;
#[doc(hidden)]
pub const BENCH_LOG: u8 = 1;
#[doc(hidden)]
pub const BENCH_NONE: u8 = 2;

/// `SystemSpans` in front of this thread's dispatcher, when the systems are timed (`want_spans`)
/// and that dispatcher is the log's stack, not one already behind it.
fn systems_apart() -> Option<Dispatch> {
    if !SPANS_WANTED.load(Ordering::Relaxed) {
        return None;
    }
    let log = dispatcher::get_default(Dispatch::clone);
    if log.is::<SystemSpans>() || log.downcast_ref::<Registry>().is_none() {
        return None;
    }
    Some(Dispatch::new(SystemSpans {
        log,
        max_level: LevelFilter::current(),
    }))
}

/// Times the systems' spans apart from the log's stack (`SystemSpans`), on the thread that makes
/// the app: added right after Bevy's `LogPlugin`, which sets the stack, and before the plugins
/// that make the systems. It stays the thread's dispatcher for the rest of the run.
pub struct SystemSpansPlugin;

impl Plugin for SystemSpansPlugin {
    fn build(&self, _: &mut App) {
        // `RUSTCRAFT_EXP_SPANS_IN_LOG` leaves them to the log's stack, for an A/B of one binary
        if std::env::var_os("RUSTCRAFT_EXP_SPANS_IN_LOG").is_some() {
            return;
        }
        if let Some(apart) = systems_apart() {
            std::mem::forget(dispatcher::set_default(&apart));
        }
    }
}

/// The names that ran since the last call, and starts over.
pub fn take_seconds() -> Vec<SystemSecond> {
    let timings = TIMINGS.lock().unwrap();
    timings
        .iter()
        .filter_map(|t| {
            let calls = t.calls.swap(0, Ordering::Relaxed);
            let total = t.total_ns.swap(0, Ordering::Relaxed);
            let max = t.max_ns.swap(0, Ordering::Relaxed);
            (calls > 0).then(|| SystemSecond {
                name: t.name.clone(),
                place: Place::from_u8(t.place.load(Ordering::Relaxed)),
                total_ms: total as f64 / 1e6,
                calls,
                max_ms: max as f64 / 1e6,
            })
        })
        .collect()
}

/// Starts a new frame: the time of the names since the last call (or `take_frame`) is dropped.
pub fn next_frame() {
    FRAME.fetch_add(1, Ordering::Relaxed);
}

/// The names that took the most time since the last call (or `next_frame`), at most `count` of
/// each place, the longest first (name, ms, place), and starts over. Those that run schedules
/// are left out.
pub fn take_frame(count: usize) -> Vec<FrameSystem> {
    let frame = FrameNs::current();
    next_frame();
    let timings = TIMINGS.lock().unwrap();
    // The longest `count` of each place, the longest first, kept as the names are read: no list
    // of every name that ran, no sort of it, and only the names kept are cloned. Called for the
    // slow frames of a recording, which times thousands of names.
    let mut longest: [Vec<(u64, usize)>; 16] = Default::default();
    for (index, t) in timings.iter().enumerate() {
        let ns = FrameNs::of(t.frame_ns.load(Ordering::Relaxed), frame);
        if ns == 0 || count == 0 {
            continue;
        }
        let place = Place::from_u8(t.place.load(Ordering::Relaxed));
        if place == Place::Wrapper {
            continue;
        }
        let kept = &mut longest[place as usize];
        if kept.len() == count && kept.last().is_some_and(|&(shortest, _)| shortest >= ns) {
            continue;
        }
        let at = kept.partition_point(|&(other, _)| other >= ns);
        kept.insert(at, (ns, index));
        kept.truncate(count);
    }
    let mut frame: Vec<FrameSystem> = longest
        .iter()
        .flatten()
        .map(|&(ns, index)| {
            let t = &timings[index];
            (
                t.name.clone(),
                ns as f32 / 1e6,
                Place::from_u8(t.place.load(Ordering::Relaxed)),
            )
        })
        .collect();
    frame.sort_by(|a, b| b.1.total_cmp(&a.1));
    frame
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::log::tracing;
    use bevy::log::tracing_subscriber::layer::SubscriberExt;
    use bevy::log::tracing_subscriber::Registry;
    use web_time::Instant;

    // Running a report drains the process-wide counters. Exercise the real collector in a
    // separate process so neither this test nor a concurrent client can drain the other's data.
    #[test]
    fn the_profiler_times_and_attributes_spans() {
        const CHILD: &str = "RUSTCRAFT_TEST_SYSTEM_TIMES";
        if std::env::var_os(CHILD).is_none() {
            let name = std::thread::current().name().unwrap().to_owned();
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", &name, "--nocapture"])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }

        a_span_of_ours_is_timed_and_another_is_refused();
        a_system_run_inside_another_counts_for_itself_alone();
        the_zones_of_a_system_of_main_count_for_the_main_schedule();
        a_closed_system_span_is_forgotten_by_the_threads_that_knew_it();
        a_system_span_apart_is_timed_without_the_log_stack();
    }

    /// Two spans whose ids share the low bits that place them in `Known` are told apart.
    #[test]
    fn spans_of_the_same_entry_are_told_apart() {
        let timing = timing_named("known_entry".into(), false, None);
        let timed = Timed {
            timing,
            system: true,
        };
        let mut known = Known {
            by_id: Vec::new(),
            closed: CLOSED_COUNT.load(Ordering::Relaxed),
        };
        let (first, second) = (5, 5 + (1 << KNOWN_BITS));
        known.insert(first, timed);
        assert!(known.get(second).is_none());
        known.insert(second, timed);
        assert!(known.get(first).is_none());
        assert!(known.get(second).is_some());
        known.forget(first);
        assert!(known.get(second).is_some());
    }

    /// Runs `test` in the log's stack, then with the systems' spans apart from it
    /// (`SystemSpans`), which must time them the same.
    fn in_both_stacks(test: impl Fn()) {
        let log = tracing::Dispatch::new(Registry::default().with(SystemTimes));
        tracing::dispatcher::with_default(&log, || {
            want_spans(true);
            rc_core::perf::set_enabled(true);
            test();
            let apart = systems_apart().expect("the systems' spans apart");
            assert!(tracing::dispatcher::with_default(&apart, systems_apart).is_none());
            tracing::dispatcher::with_default(&apart, &test);
        });
    }

    /// With the systems' spans apart, the log's stack never enters them, and they are timed.
    fn a_system_span_apart_is_timed_without_the_log_stack() {
        let log = tracing::Dispatch::new(Registry::default().with(SystemTimes));
        tracing::dispatcher::with_default(&log, || {
            want_spans(true);
            rc_core::perf::set_enabled(true);
            let apart = systems_apart().expect("the systems' spans apart");
            tracing::dispatcher::with_default(&apart, || {
                take_seconds();
                let system = tracing::info_span!(target: "bevy_ecs::system::function_system", "system", name = "apart_system");
                let ours = tracing::info_span!(target: "client::test", "apart_zone");
                for _ in 0..2 {
                    let _system = system.enter();
                    assert!(tracing::Span::current().is_none());
                    let _ours = ours.enter();
                    assert_eq!(tracing::Span::current().id(), ours.id());
                }
                let seconds = take_seconds();
                let calls = |name: &str| seconds.iter().find(|s| s.name == name).map(|s| s.calls);
                assert_eq!(calls("apart_system"), Some(2));
                assert_eq!(calls("client::test::apart_zone"), Some(2));
            });
        });
    }

    fn a_span_of_ours_is_timed_and_another_is_refused() {
        in_both_stacks(|| {
            take_seconds();
            for _ in 0..3 {
                let _ours = tracing::info_span!(target: "client::test", "timed").entered();
                let _theirs = tracing::info_span!(target: "bevy_render::x", "refused").entered();
                std::thread::sleep(web_time::Duration::from_millis(1));
            }
            let seconds = take_seconds();
            let ours = seconds
                .iter()
                .find(|s| s.name == "client::test::timed")
                .expect("timed");
            assert_eq!(ours.calls, 3);
            assert!(ours.total_ms >= 3.);
            assert!(!seconds.iter().any(|s| s.name.contains("refused")));
        });
    }

    /// A system waiting on a task pool runs other systems on its thread: their time is theirs
    /// alone, not that of the waiting system nor of the span of ours it waits in.
    fn a_system_run_inside_another_counts_for_itself_alone() {
        in_both_stacks(|| {
            take_seconds();
            let system = |name: &str| tracing::info_span!(target: "bevy_ecs::system::function_system", "system", name = name);
            {
                let _waiting = system("nested_waiting").entered();
                let _ours = tracing::info_span!(target: "client::test", "nested_zone").entered();
                std::thread::sleep(web_time::Duration::from_millis(1));
                let _stolen = system("nested_stolen").entered();
                std::thread::sleep(web_time::Duration::from_millis(40));
            }
            let seconds = take_seconds();
            let ms = |name: &str| {
                seconds
                    .iter()
                    .find(|s| s.name == name)
                    .unwrap_or_else(|| panic!("{name} timed"))
                    .total_ms
            };
            assert!(ms("nested_stolen") >= 40.);
            assert!(ms("nested_waiting") < 30., "{}", ms("nested_waiting"));
            assert!(ms("client::test::nested_zone") < 30.);
            assert!(ms("client::test::nested_zone") >= 1.);
        });
    }

    #[test]
    fn the_systems_are_placed_by_the_schedule_that_runs_them() {
        use bevy::prelude::*;
        fn early() {}
        fn late() {}
        fn drawn() {}
        fn other() {}
        let mut main = App::new();
        main.add_systems(PreUpdate, early)
            .add_systems(PostUpdate, late)
            .add_systems(TestSchedule, other);
        let mut render = World::new();
        render.init_resource::<Schedules>();
        render
            .resource_mut::<Schedules>()
            .add_systems(bevy::render::Render, (drawn, late));
        let mut places = HashMap::new();
        places_of(main.world(), false, &mut places);
        places_of(&render, true, &mut places);
        let name = |system: &str| {
            places
                .iter()
                .find(|(name, _)| name.ends_with(system))
                .map(|(_, place)| *place)
        };
        assert_eq!(name("::early"), Some(Place::First));
        // in both worlds: the main one's
        assert_eq!(name("::late"), Some(Place::Post));
        assert_eq!(name("::drawn"), Some(Place::Render));
        assert_eq!(name("::other"), Some(Place::MainOther));
        assert_eq!(name("Main::run_main"), Some(Place::Wrapper));
        assert_eq!(
            place_in(
                &places,
                &format!(
                    "{} [commands]",
                    places.keys().find(|n| n.ends_with("::late")).unwrap()
                )
            ),
            Place::Post
        );
        assert_eq!(place_in(&places, "server::tick"), Place::Elsewhere);
        assert_eq!(Place::Post.name(), "post");
        assert_eq!(Place::from_u8(Place::Render as u8), Place::Render);
    }

    #[derive(bevy::ecs::schedule::ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
    struct TestSchedule;

    /// The bug caught: the time a name took in an earlier frame counted in a slow frame it did
    /// not run in, now that frames start over without zeroing each name.
    #[test]
    fn a_frame_counts_the_time_of_its_own_runs_only() {
        let wrap = 1 << FrameNs::FRAME_BITS;
        let kept = FrameNs::add(FrameNs::add(0, 7, 300), 7, 200);
        assert_eq!(FrameNs::of(kept, 7), 500);
        assert_eq!(FrameNs::of(kept, 8), 0);
        let later = FrameNs::add(kept, 9, 40);
        assert_eq!(FrameNs::of(later, 9), 40);
        assert_eq!(FrameNs::of(later, 7), 0);
        // the last frame number before they come again
        let last = FrameNs::add(0, wrap - 1, 1);
        assert_eq!(FrameNs::of(last, wrap - 1), 1);
        assert_eq!(FrameNs::of(last, 0), 0);
    }

    /// A zone run in a system of the main schedule counts as the main schedule's; one in a span
    /// of another place does not.
    fn the_zones_of_a_system_of_main_count_for_the_main_schedule() {
        in_both_stacks(|| {
            learn_places(HashMap::from([
                ("main_system".to_string(), Place::Update),
                ("render_system".to_string(), Place::Render),
            ]));
            rc_core::perf::take_frame_main_scopes(100);
            let system = |name: &str| tracing::info_span!(target: "bevy_ecs::system::function_system", "system", name = name);
            {
                let _main = system("main_system").entered();
                rc_core::perf::record("test.main_zone", 2.);
            }
            {
                let _render = system("render_system").entered();
                rc_core::perf::record("test.render_zone", 3.);
            }
            let main = rc_core::perf::take_frame_main_scopes(100);
            assert!(main.contains(&("test.main_zone", 2.)), "{main:?}");
            assert!(!main.iter().any(|(name, _)| *name == "test.render_zone"));
            let frame = take_frame(5);
            let placed = |name: &str| frame.iter().find(|s| s.0 == name).map(|s| s.2);
            assert_eq!(placed("main_system"), Some(Place::Update));
            assert_eq!(placed("render_system"), Some(Place::Render));
        });
    }

    /// A thread finds the timing of a system's span it entered again by its id: once the span
    /// closed, the id may be given to another span, which must not be timed under its name.
    fn a_closed_system_span_is_forgotten_by_the_threads_that_knew_it() {
        in_both_stacks(|| {
            let span = tracing::info_span!(target: "bevy_ecs::system::function_system", "system", name = "closed_system");
            let id = span.id().unwrap().into_u64();
            span.in_scope(|| {});
            let known = |id| THREAD.with_borrow_mut(|(_, known)| known.get(id).is_some());
            assert!(known(id));
            drop(span);
            assert!(!known(id));
        });
    }

    /// The cost of a system's span on each run, measures off and on, in a stack of layers like
    /// Bevy's: `cargo test -p client --release span_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measure, not a test"]
    fn span_cost() {
        use bevy::log::tracing_subscriber::{fmt, EnvFilter, Layer as _};
        let subscriber = Registry::default()
            .with(Some(crate::log::layer().and_then(SystemTimes)))
            .with(EnvFilter::new("info,wgpu=error"))
            .with(fmt::layer().with_writer(std::io::sink));
        tracing::subscriber::with_default(subscriber, || {
            want_spans(false);
            let unwanted = tracing::info_span!(target: "bevy_ecs::system::function_system", "system", name = "unwanted");
            assert!(unwanted.is_disabled());
            let start = Instant::now();
            for _ in 0..2_000_000 {
                let _entered = unwanted.enter();
            }
            let ns = start.elapsed().as_nanos() as f64 / 2e6;
            println!("span not made: {ns:.1} ns per run");
            want_spans(true);
            let span = tracing::info_span!(target: "bevy_ecs::system::function_system", "system", name = "bench");
            let refused =
                tracing::info_span!(target: "bevy_ecs::schedule", "schedule", name = "bench");
            assert!(refused.is_disabled());
            const RUNS: u32 = 2_000_000;
            for on in [false, true] {
                rc_core::perf::set_enabled(on);
                let start = Instant::now();
                for _ in 0..RUNS {
                    let _entered = span.enter();
                }
                let ns = start.elapsed().as_nanos() as f64 / RUNS as f64;
                println!(
                    "measures {}: {ns:.1} ns per run",
                    if on { "on" } else { "off" }
                );
            }
            rc_core::perf::set_enabled(false);
        });
    }

    /// The cost of a frame's spans: a thousand systems of the main schedule, each entered and
    /// left once, in the game's stack of layers and in parts of it, with the caches warm and with
    /// work between the systems that evicts them, as a frame's systems do:
    /// `cargo test -p rc_perf --release --lib frame_span_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measure, not a test"]
    fn frame_span_cost() {
        use bevy::log::tracing_subscriber::{fmt, EnvFilter, Layer as _};
        use std::hint::black_box;
        const SYSTEMS: usize = 1_000;
        const ROUNDS: usize = 300;
        let names: Vec<String> = (0..SYSTEMS)
            .map(|i| format!("game::module::system_{i}"))
            .collect();
        learn_places(names.iter().map(|n| (n.clone(), Place::Update)).collect());
        // the filter LogPlugin builds from the client's (`log_filter` with the spans wanted)
        let filter = || {
            EnvFilter::builder().parse_lossy(format!(
                "info,{},bevy_input_focus::tab_navigation=error,\
                 bevy_ecs::system::function_system=info,wgpu_core=info,wgpu_hal=info",
                bevy::log::DEFAULT_FILTER
            ))
        };
        // the game's custom layer: its two layers of lines (`KeepLines`, `RunLog`), then ours
        let ours = || -> Option<bevy::log::BoxedLayer> {
            Some(Box::new(
                vec![crate::log::layer(), crate::log::layer()].and_then(SystemTimes),
            ))
        };
        let sink = || fmt::layer().with_writer(std::io::sink);
        // A system's work between two spans: 32 KiB of a 16 MiB buffer, enough to evict L1 and L2
        let mut buffer = vec![0u8; 16 << 20];
        let mut offset = 0;
        let mut work = || {
            for at in (offset..offset + (32 << 10)).step_by(64) {
                buffer[at] = buffer[at].wrapping_add(1);
            }
            offset = (offset + (32 << 10)) % buffer.len();
            black_box(&buffer);
        };
        // ns per frame of a thousand systems, the caches warm then cold
        let mut frame = |cold: bool| {
            let spans: Vec<_> = names
                .iter()
                .map(|name| tracing::info_span!(target: "bevy_ecs::system::function_system", "system", name = name.as_str()))
                .collect();
            let mut frames: Vec<f64> = (0..ROUNDS)
                .map(|_| {
                    // cold, each pair is timed alone: the work between them is left out
                    let mut ns = 0;
                    let start = Instant::now();
                    for span in &spans {
                        let pair = Instant::now();
                        let entered = span.enter();
                        black_box(&entered);
                        drop(entered);
                        if cold {
                            ns += pair.elapsed().as_nanos();
                            work();
                        }
                    }
                    if cold {
                        ns as f64
                    } else {
                        start.elapsed().as_nanos() as f64
                    }
                })
                .collect();
            frames.sort_by(f64::total_cmp);
            frames[ROUNDS / 2]
        };
        let mut rows = Vec::new();
        let mut measure = |label: &str, dispatch: bevy::log::tracing::Dispatch, on: bool| {
            tracing::dispatcher::with_default(&dispatch, || {
                want_spans(label != "no spans");
                rc_core::perf::set_enabled(on);
                rows.push((label.to_string(), frame(false), frame(true)));
                rc_core::perf::set_enabled(false);
            });
        };
        use bevy::log::tracing::Dispatch;
        measure(
            "no spans",
            Dispatch::new(Registry::default().with(ours()).with(filter())),
            false,
        );
        measure("registry", Dispatch::new(Registry::default()), false);
        measure(
            "registry + filter",
            Dispatch::new(Registry::default().with(filter())),
            false,
        );
        measure(
            "registry + ours, on",
            Dispatch::new(Registry::default().with(SystemTimes)),
            true,
        );
        for on in [false, true] {
            measure(
                if on {
                    "game, measures on"
                } else {
                    "game, measures off"
                },
                Dispatch::new(Registry::default().with(ours()).with(filter()).with(sink())),
                on,
            );
        }
        // the game's stack with the systems' spans apart from it (`SystemSpansPlugin`)
        for on in [false, true] {
            let log = Dispatch::new(Registry::default().with(ours()).with(filter()).with(sink()));
            want_spans(true);
            let apart = tracing::dispatcher::with_default(&log, systems_apart).unwrap();
            measure(
                if on {
                    "game apart, on"
                } else {
                    "game apart, off"
                },
                apart,
                on,
            );
        }
        let (_, warm0, cold0) = rows[0].clone();
        println!("ns per enter/exit pair, over the frame without spans (median of {ROUNDS} frames of {SYSTEMS}):");
        for (label, warm, cold) in &rows {
            println!(
                "{label:>22}: warm {:6.1} ns, cold {:6.1} ns  (cold, 2,000 pairs: {:.3} ms)",
                (warm - warm0) / SYSTEMS as f64,
                (cold - cold0) / SYSTEMS as f64,
                (cold - cold0) / SYSTEMS as f64 * 2_000. / 1e6,
            );
        }
    }
}
