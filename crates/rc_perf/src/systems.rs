//! The time of each system, and of the spans our own crates open (`info_span!` in `client`,
//! `server`, `shared`), while the measures are on (`rc_core::perf`). The report drains the totals
//! once a second and at each frame's end.
//!
//! The systems are timed by the executor of their schedule (`ScheduleTimer`, which our copy of
//! `bevy_ecs` adds: `vendor/bevy_ecs/README.rustcraft.md`), given to every schedule by
//! `rc_core::perf::one_system_at_a_time` when the report was on as the game started
//! (`want_spans`). A thousand systems run on the main thread each frame, most of a few
//! microseconds: the spans Bevy opens around each, through the log, took a tenth of the frame.
//! Here a run costs one reading of the processor's counter (`clock`) and three writes, side by
//! side with those of the systems run before and after it (`Slot`).
//!
//! The commands a system queued are timed when they are applied, as `<system> [commands]`, and the
//! conditions of a schedule's systems together, as `<schedule> [conditions]`. A system that runs a
//! schedule (`run_fixed_main_schedule`, the state transitions) counts for its own time alone. What
//! an observer does counts for the system or the commands that triggered it.
//!
//! Where each system runs (`Place`): the step of the main schedule whose schedule holds it, the
//! render world, or elsewhere (the integrated server). The main schedule tells `rc_core::perf`
//! while it runs, so that the zones it runs count as its own.
//!
//! The spans are timed by a layer of the log (`SystemTimes`), which refuses every other span when
//! its call site registers: Bevy's, of the systems and the schedules, cost nothing then. It also
//! times the stages of the render trace (`render_trace`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use bevy::ecs::schedule::ScheduleTimer;
use bevy::log::tracing::subscriber::Interest;
use bevy::log::tracing::{span, Metadata, Subscriber};
use bevy::log::tracing_subscriber::layer::Context;
use bevy::log::tracing_subscriber::registry::LookupSpan;
use bevy::log::tracing_subscriber::Layer;
use bevy::utils::prelude::DebugName;
use rc_core::perf::Side;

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
    /// A system that runs a schedule, which times its own systems.
    Wrapper,
    /// The integrated server, our spans.
    #[default]
    Elsewhere = 10,
}

impl Place {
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

/// Systems that run schedules, which time their own systems.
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

/// The runs of one name in one place. Made once and kept for the whole run (`timing_named`).
struct Timing {
    name: String,
    place: Place,
    total_ns: AtomicU64,
    calls: AtomicU32,
    max_ns: AtomicU64,
    /// The time of the frame numbered in its high bits (`FrameNs`).
    frame_ns: AtomicU64,
    render_stage: Option<usize>,
}

impl Timing {
    fn add(&self, ns: u64, calls: u32, max_ns: u64) {
        self.total_ns.fetch_add(ns, Ordering::Relaxed);
        self.calls.fetch_add(calls, Ordering::Relaxed);
        self.max_ns.fetch_max(max_ns, Ordering::Relaxed);
    }

    fn add_to_frame(&self, frame: u64, ns: u64) {
        let _ = self
            .frame_ns
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |kept| {
                Some(FrameNs::add(kept, frame, ns))
            });
    }
}

/// The number of the frame being timed, in the low `FrameNs::FRAME_BITS` bits: a name's time in a
/// frame is kept with the frame's number, so that a new frame starts over without a write to
/// each of the thousands of names (`next_frame`), and is read only for a slow frame
/// (`take_frame`).
static FRAME: AtomicU64 = AtomicU64::new(0);

/// A name's time in a frame: the frame's number in the high bits, its ns (its ticks of the clock
/// in a `Slot`) in the low ones.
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

/// Whether the systems and the spans are timed: set before the schedules are.
static SPANS_WANTED: AtomicBool = AtomicBool::new(false);

/// Times the systems of the schedules set up from now on, and the spans made from now on.
pub fn want_spans(on: bool) {
    SPANS_WANTED.store(on, Ordering::Relaxed);
    rc_core::perf::time_systems(on.then_some(timer));
    // the clock is chosen before anything is timed, not in a system's first run
    if on {
        clock::ns(0);
    }
}

/// The clock of the systems' runs: the processor's time stamp counter where the system keeps time
/// with it, and `Instant` elsewhere. A thousand systems a frame each read it: `Instant` on
/// Linux waits for the loads before it to complete (a fenced read of the counter, then the
/// kernel's page of time), about 20 ns and the misses of the system's last loads.
mod clock {
    use std::sync::OnceLock;
    use web_time::Instant;

    /// Nanoseconds per tick of the counter with 32 bits of fraction, when it is read; chosen once.
    static SCALE: OnceLock<Option<u64>> = OnceLock::new();
    /// Since when `Instant` counts, where the counter is not read.
    static EPOCH: OnceLock<Instant> = OnceLock::new();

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
        if scale().is_some() {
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
            Some(scale) => ((u128::from(ticks) * u128::from(scale)) >> 32) as u64,
            None => ticks,
        }
    }
}

/// Every name timed so far.
static TIMINGS: Mutex<Vec<&'static Timing>> = Mutex::new(Vec::new());
/// The same by name and place (two systems of one name in one place share it).
static BY_NAME: Mutex<Option<HashMap<(String, Place), &'static Timing>>> = Mutex::new(None);
/// What the systems of each schedule add up (`Slots`), drained by `timings_read`.
static SCHEDULES: Mutex<Vec<TimedSchedule>> = Mutex::new(Vec::new());

/// The runs of one system of one schedule since it was built, which only the thread that runs the
/// schedule adds to: plain writes, no locked ones. In ticks of the clock.
#[derive(Default)]
struct Slot {
    total: AtomicU64,
    /// Zeroed by the reader, as `frame`. A run ending at that very moment may count again: not
    /// worth a locked write at each run.
    max: AtomicU64,
    /// The time of the frame numbered in its high bits (`FrameNs`).
    frame: AtomicU64,
    calls: AtomicU32,
}

impl Slot {
    #[inline]
    fn add(&self, ticks: u64) {
        const RELAXED: Ordering = Ordering::Relaxed;
        self.total.store(self.total.load(RELAXED) + ticks, RELAXED);
        self.calls
            .store(self.calls.load(RELAXED).wrapping_add(1), RELAXED);
        if ticks > self.max.load(RELAXED) {
            self.max.store(ticks, RELAXED);
        }
        let frame = FrameNs::add(self.frame.load(RELAXED), FrameNs::current(), ticks);
        self.frame.store(frame, RELAXED);
    }
}

/// The slots of a schedule: its conditions', its systems' in the order they run, then those of
/// the commands of the systems that queue some.
type Slots = Arc<[Slot]>;

/// A schedule being timed, as the reader sees it.
struct TimedSchedule {
    slots: Slots,
    /// What each slot is timed as, and its total and its runs when last read.
    read: Vec<(&'static Timing, u64, u32)>,
}

impl TimedSchedule {
    /// Adds what its systems ran since last read to their names.
    fn drain(&mut self, frame: u64) {
        const RELAXED: Ordering = Ordering::Relaxed;
        for (slot, (timing, total, calls)) in self.slots.iter().zip(&mut self.read) {
            let calls_now = slot.calls.load(RELAXED);
            if calls_now == *calls {
                continue;
            }
            let total_now = slot.total.load(RELAXED);
            timing.add(
                clock::ns(total_now - *total),
                calls_now.wrapping_sub(*calls),
                clock::ns(slot.max.swap(0, RELAXED)),
            );
            (*total, *calls) = (total_now, calls_now);
            let ticks = FrameNs::of(slot.frame.swap(0, RELAXED), frame);
            if ticks > 0 {
                timing.add_to_frame(frame, clock::ns(ticks));
            }
        }
    }
}

/// Every name timed so far, with what the systems ran up to now.
fn timings_read() -> MutexGuard<'static, Vec<&'static Timing>> {
    let frame = FrameNs::current();
    SCHEDULES.lock().unwrap().retain_mut(|schedule| {
        // asked first: a schedule let go of right after is drained whole the next time
        let timed = Arc::strong_count(&schedule.slots) > 1;
        schedule.drain(frame);
        timed
    });
    TIMINGS.lock().unwrap()
}

thread_local! {
    /// The time of every system this thread ran, since it started (in ticks of the clock): what it
    /// grew by during a system or a span is the time of the systems run inside.
    static SYSTEMS_TICKS: Cell<u64> = const { Cell::new(0) };
    /// The spans entered on this thread and not yet left.
    static SPANS: RefCell<Vec<Entered>> = const { RefCell::new(Vec::new()) };
}

/// Times the systems of a schedule.
struct Timer {
    label: String,
    place: Place,
    slots: Slots,
    /// The slot of the commands of each system that queues some.
    commands: Vec<u32>,
    /// When the last stretch of time ended, and `SYSTEMS_TICKS` then.
    at: u64,
    systems: u64,
}

fn timer(side: Side, label: &str) -> Box<dyn ScheduleTimer> {
    Box::new(Timer {
        // (a name of the report has one place: the client has schedules of the same names)
        label: match side {
            Side::Server => format!("server {label}"),
            _ => label.to_string(),
        },
        place: match (side, label) {
            (Side::Main, label) => Place::of_main_schedule(label),
            (Side::Render, "ExtractSchedule") => Place::Extract,
            (Side::Render, _) => Place::Render,
            (Side::Server, _) => Place::Elsewhere,
        },
        slots: Slots::default(),
        commands: Vec::new(),
        at: 0,
        systems: 0,
    })
}

impl Timer {
    /// Gives the time since the last stretch ended to `slot`, less that of the systems of the
    /// schedules run meanwhile.
    #[inline]
    fn end_stretch(&mut self, slot: usize) {
        let now = clock::now();
        let nested = SYSTEMS_TICKS.get() - self.systems;
        let own = now.saturating_sub(self.at).saturating_sub(nested);
        self.systems = SYSTEMS_TICKS.get() + own;
        SYSTEMS_TICKS.set(self.systems);
        self.at = now;
        self.slots[slot].add(own);
    }
}

impl ScheduleTimer for Timer {
    fn init(&mut self, systems: &mut dyn Iterator<Item = (DebugName, bool)>) {
        let conditions = format!("{} [conditions]", self.label);
        let mut read = vec![timing_named(conditions, self.place, None)];
        let mut commands = Vec::new();
        self.commands.clear();
        for (name, queues_commands) in systems {
            let name = name.to_string();
            let place = if is_wrapper(&name) && self.place != Place::Elsewhere {
                Place::Wrapper
            } else {
                self.place
            };
            self.commands.push(commands.len() as u32);
            if queues_commands {
                commands.push(timing_named(format!("{name} [commands]"), self.place, None));
            }
            read.push(timing_named(name, place, None));
        }
        for slot in &mut self.commands {
            *slot += read.len() as u32;
        }
        read.append(&mut commands);
        self.slots = read.iter().map(|_| Slot::default()).collect();
        SCHEDULES.lock().unwrap().push(TimedSchedule {
            slots: self.slots.clone(),
            read: read.into_iter().map(|timing| (timing, 0, 0)).collect(),
        });
    }

    fn start(&mut self) -> bool {
        if !rc_core::perf::enabled() {
            return false;
        }
        rc_core::perf::enter_schedule(self.place.is_main());
        self.systems = SYSTEMS_TICKS.get();
        self.at = clock::now();
        true
    }

    fn conditions(&mut self) {
        self.end_stretch(0);
    }

    fn ran(&mut self, system: usize) {
        self.end_stretch(1 + system);
    }

    fn applied(&mut self, system: usize) {
        self.end_stretch(self.commands[system] as usize);
    }

    fn end(&mut self) {
        self.end_stretch(0);
        rc_core::perf::leave_schedule();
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
    super::render_trace::stage(meta.target(), meta.name()).is_some() || is_ours(meta.target())
}

/// The timing of the runs named `name` in `place`.
fn timing_named(name: String, place: Place, render_stage: Option<usize>) -> &'static Timing {
    let mut by_name = BY_NAME.lock().unwrap();
    let by_name = by_name.get_or_insert_with(HashMap::new);
    let key = (name, place);
    if let Some(timing) = by_name.get(&key) {
        return timing;
    }
    let timing: &'static Timing = Box::leak(Box::new(Timing {
        name: key.0.clone(),
        place,
        total_ns: AtomicU64::new(0),
        calls: AtomicU32::new(0),
        max_ns: AtomicU64::new(0),
        frame_ns: AtomicU64::new(0),
        render_stage,
    }));
    by_name.insert(key, timing);
    TIMINGS.lock().unwrap().push(timing);
    timing
}

/// A span entered on this thread (`SPANS`).
struct Entered {
    id: u64,
    timing: &'static Timing,
    /// When, in ticks of the clock, and `SYSTEMS_TICKS` then.
    at: u64,
    systems: u64,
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
        let stage = super::render_trace::stage(meta.target(), meta.name());
        let timing = match stage {
            Some(index) => {
                let name = format!("wgpu.{}", super::render_trace::STAGES[index]);
                timing_named(name, Place::Render, stage)
            }
            None => {
                let name = format!("{}::{}", meta.target(), meta.name());
                timing_named(name, Place::Elsewhere, None)
            }
        };
        if let Some(span) = ctx.span(id) {
            span.extensions_mut().insert(timing);
        }
    }

    fn on_enter(&self, id: &span::Id, ctx: Context<'_, S>) {
        if !rc_core::perf::enabled() {
            return;
        }
        let timing = ctx
            .span(id)
            .and_then(|span| span.extensions().get::<&'static Timing>().copied());
        if let Some(timing) = timing {
            SPANS.with_borrow_mut(|spans| {
                spans.push(Entered {
                    id: id.into_u64(),
                    timing,
                    at: clock::now(),
                    systems: SYSTEMS_TICKS.get(),
                });
            });
        }
    }

    fn on_exit(&self, id: &span::Id, _: Context<'_, S>) {
        let id = id.into_u64();
        let Some(left) = SPANS.with_borrow_mut(|spans| {
            let at = spans.iter().rposition(|entered| entered.id == id)?;
            Some(spans.remove(at))
        }) else {
            return;
        };
        let nested = SYSTEMS_TICKS.get() - left.systems;
        let ns = clock::ns(clock::now().saturating_sub(left.at).saturating_sub(nested));
        if let Some(stage) = left.timing.render_stage {
            super::render_trace::add_call(stage, ns);
        }
        left.timing.add(ns, 1, ns);
        left.timing.add_to_frame(FrameNs::current(), ns);
    }
}

/// The names that ran since the last call, and starts over.
pub fn take_seconds() -> Vec<SystemSecond> {
    let timings = timings_read();
    timings
        .iter()
        .filter_map(|t| {
            let calls = t.calls.swap(0, Ordering::Relaxed);
            let total = t.total_ns.swap(0, Ordering::Relaxed);
            let max = t.max_ns.swap(0, Ordering::Relaxed);
            (calls > 0).then(|| SystemSecond {
                name: t.name.clone(),
                place: t.place,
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
    let timings = timings_read();
    next_frame();
    // The longest `count` of each place, the longest first, kept as the names are read: no list
    // of every name that ran, no sort of it, and only the names kept are cloned. Called for the
    // slow frames of a recording, which times thousands of names.
    let mut longest: [Vec<(u64, usize)>; 16] = Default::default();
    for (index, t) in timings.iter().enumerate() {
        let ns = FrameNs::of(t.frame_ns.load(Ordering::Relaxed), frame);
        if ns == 0 || count == 0 {
            continue;
        }
        let place = t.place;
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
            (t.name.clone(), ns as f32 / 1e6, t.place)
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
    use bevy::prelude::*;
    use web_time::{Duration, Instant};

    // Running a report drains the process-wide counters. Exercise the real collector in a
    // separate process so neither this test nor a concurrent client can drain the other's data.
    #[test]
    fn the_profiler_times_and_attributes_systems_and_spans() {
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

        want_spans(true);
        rc_core::perf::set_enabled(true);
        let log = tracing::Dispatch::new(Registry::default().with(SystemTimes));
        tracing::dispatcher::with_default(&log, || {
            a_span_of_ours_is_timed_and_another_is_refused();
            a_schedule_run_inside_a_system_counts_for_its_own_systems_alone();
            the_commands_of_a_system_are_timed_apart();
            the_systems_are_placed_by_the_schedule_that_runs_them();
            the_zones_of_a_system_of_main_count_for_the_main_schedule();
            every_run_counts_once_when_a_schedule_is_built_again();
            nothing_is_timed_while_the_measures_are_off();
        });
    }

    #[derive(bevy::ecs::schedule::ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
    struct TestSchedule;

    /// A world whose schedules are timed as those of `side`, set up by `add`.
    fn timed_world(side: Side, add: impl FnOnce(&mut Schedules)) -> World {
        let mut world = World::new();
        let mut schedules = Schedules::default();
        add(&mut schedules);
        world.insert_resource(schedules);
        rc_core::perf::one_system_at_a_time(&mut world, side);
        world
    }

    /// What ran since the last call under the name that ends so.
    fn second(seconds: &[SystemSecond], name: &str) -> SystemSecond {
        seconds
            .iter()
            .find(|s| s.name.ends_with(name))
            .unwrap_or_else(|| panic!("{name} timed: {seconds:?}"))
            .clone()
    }

    fn a_span_of_ours_is_timed_and_another_is_refused() {
        take_seconds();
        for _ in 0..3 {
            let _ours = tracing::info_span!(target: "client::test", "timed").entered();
            let _theirs = tracing::info_span!(target: "bevy_render::x", "refused").entered();
            std::thread::sleep(Duration::from_millis(1));
        }
        let seconds = take_seconds();
        let ours = second(&seconds, "client::test::timed");
        assert_eq!(ours.calls, 3);
        assert!(ours.total_ms >= 3.);
        assert!(!seconds.iter().any(|s| s.name.contains("refused")));
    }

    fn a_schedule_run_inside_a_system_counts_for_its_own_systems_alone() {
        fn nested_inner() {
            std::thread::sleep(Duration::from_millis(40));
        }
        fn nested_outer(world: &mut World) {
            let _ours = tracing::info_span!(target: "client::test", "nested_zone").entered();
            std::thread::sleep(Duration::from_millis(1));
            world.run_schedule(TestSchedule);
        }
        take_seconds();
        timed_world(Side::Main, |schedules| {
            schedules.add_systems(Update, nested_outer);
            schedules.add_systems(TestSchedule, nested_inner);
        })
        .run_schedule(Update);
        let seconds = take_seconds();
        assert!(second(&seconds, "::nested_inner").total_ms >= 40.);
        for outer in ["::nested_outer", "client::test::nested_zone"] {
            let ms = second(&seconds, outer).total_ms;
            assert!((1. ..30.).contains(&ms), "{outer}: {ms} ms");
        }
    }

    fn the_commands_of_a_system_are_timed_apart() {
        fn queues_commands(mut commands: Commands) {
            commands.queue(|_: &mut World| std::thread::sleep(Duration::from_millis(40)));
        }
        take_seconds();
        timed_world(Side::Main, |schedules| {
            schedules.add_systems(Update, queues_commands);
        })
        .run_schedule(Update);
        let seconds = take_seconds();
        assert!(second(&seconds, "::queues_commands [commands]").total_ms >= 40.);
        assert!(second(&seconds, "::queues_commands").total_ms < 30.);
    }

    /// The same system in both worlds is told apart.
    fn the_systems_are_placed_by_the_schedule_that_runs_them() {
        fn placed() {}
        fn run_fixed_main_schedule() {}
        take_seconds();
        let mut conditions = Vec::new();
        for (side, expected) in [
            (Side::Main, Place::Post),
            (Side::Render, Place::Render),
            (Side::Server, Place::Elsewhere),
        ] {
            timed_world(side, |schedules| {
                schedules.add_systems(PostUpdate, placed);
            })
            .run_schedule(PostUpdate);
            let seconds = take_seconds();
            assert_eq!(second(&seconds, "::placed").place, expected);
            conditions.extend(
                seconds
                    .into_iter()
                    .map(|s| s.name)
                    .filter(|name| name.ends_with("[conditions]")),
            );
        }
        // the report keeps one place by name
        let server = conditions.pop().expect("the server's conditions");
        assert!(!conditions.contains(&server), "{server}");
        timed_world(Side::Main, |schedules| {
            schedules.add_systems(TestSchedule, (placed, run_fixed_main_schedule));
        })
        .run_schedule(TestSchedule);
        let seconds = take_seconds();
        assert_eq!(second(&seconds, "::placed").place, Place::MainOther);
        assert_eq!(
            second(&seconds, "::run_fixed_main_schedule").place,
            Place::Wrapper
        );
    }

    /// A zone run in a system of the main schedule counts as the main schedule's; one of the
    /// render world does not.
    fn the_zones_of_a_system_of_main_count_for_the_main_schedule() {
        fn main_system() {
            rc_core::perf::record("test.main_zone", 2.);
        }
        fn render_system() {
            rc_core::perf::record("test.render_zone", 3.);
        }
        next_frame();
        rc_core::perf::take_frame_main_scopes(100);
        timed_world(Side::Main, |schedules| {
            schedules.add_systems(Update, main_system);
        })
        .run_schedule(Update);
        timed_world(Side::Render, |schedules| {
            schedules.add_systems(bevy::render::Render, render_system);
        })
        .run_schedule(bevy::render::Render);
        let main = rc_core::perf::take_frame_main_scopes(100);
        assert!(main.contains(&("test.main_zone", 2.)), "{main:?}");
        assert!(!main.iter().any(|(name, _)| *name == "test.render_zone"));
        let frame = take_frame(5);
        let placed = |name: &str| frame.iter().find(|s| s.0.ends_with(name)).map(|s| s.2);
        assert_eq!(placed("::main_system"), Some(Place::Update));
        assert_eq!(placed("::render_system"), Some(Place::Render));
        assert!(take_frame(5).is_empty());
    }

    /// A system added to a schedule that ran gives every system a new slot.
    fn every_run_counts_once_when_a_schedule_is_built_again() {
        fn kept() {}
        fn added() {}
        take_seconds();
        let mut world = timed_world(Side::Main, |schedules| {
            schedules.add_systems(Update, kept);
        });
        world.run_schedule(Update);
        world.run_schedule(Update);
        world.resource_mut::<Schedules>().add_systems(Update, added);
        world.run_schedule(Update);
        let seconds = take_seconds();
        assert_eq!(second(&seconds, "::kept").calls, 3);
        assert_eq!(second(&seconds, "::added").calls, 1);
        world.run_schedule(Update);
        assert_eq!(second(&take_seconds(), "::kept").calls, 1);
        drop(world);
        take_seconds();
        assert!(SCHEDULES.lock().unwrap().is_empty());
    }

    fn nothing_is_timed_while_the_measures_are_off() {
        fn untimed() {}
        take_seconds();
        rc_core::perf::set_enabled(false);
        timed_world(Side::Main, |schedules| {
            schedules.add_systems(Update, untimed);
        })
        .run_schedule(Update);
        rc_core::perf::set_enabled(true);
        assert!(take_seconds().is_empty());
    }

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

    /// What timing a schedule of a thousand empty systems costs each of them:
    /// `cargo test -p rc_perf --release --lib timing_cost -- --ignored --nocapture`.
    #[test]
    #[ignore = "a measure, not a test"]
    fn timing_cost() {
        const SYSTEMS: usize = 1_000;
        const ROUNDS: usize = 2_000;
        let ns = |timed: bool, on: bool| {
            want_spans(timed);
            rc_core::perf::set_enabled(on);
            let mut world = timed_world(Side::Main, |schedules| {
                for system in 0..SYSTEMS {
                    schedules.add_systems(Update, move || {
                        std::hint::black_box(system);
                    });
                }
            });
            world.run_schedule(Update);
            let mut runs: Vec<f64> = (0..ROUNDS)
                .map(|_| {
                    let start = Instant::now();
                    world.run_schedule(Update);
                    start.elapsed().as_nanos() as f64 / SYSTEMS as f64
                })
                .collect();
            runs.sort_by(f64::total_cmp);
            runs[ROUNDS / 2]
        };
        for (label, timed, on) in [
            ("no timer", false, false),
            ("measures off", true, false),
            ("measures on", true, true),
        ] {
            println!("{label:>14}: {:.1} ns per system", ns(timed, on));
        }
    }
}
