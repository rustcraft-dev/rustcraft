//! Telemetry of the servers of the hub: a server with a realm link (a hosted world, a lobby or a
//! game of the official network) keeps its measures on (`shared::perf`) unless
//! `RUSTCRAFT_TELEMETRY=0`, and sends the hub a `ServerBatch` each minute with its realm's token
//! (`POST /v1/telemetry/server-batches`): its seconds (ticks, load, players, chunks), its slow
//! ticks with their work, and the minute's time of each part of a tick and of each hook of each
//! mod. A session is one run of the server.
//!
//! Each second the loop's measures are drained (`super::take`) into a `Collector`, plain data;
//! a thread of its own compresses and sends the batches, keeping 10 at most while the hub cannot
//! take them, and waiting longer after each failure. Nothing goes to disk.
//!
//! A panic goes at once, with its stack (`POST /v1/telemetry/server-runs`), from the hook that
//! tells it: the process may end right after.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use rc_telemetry::hub::{verdict, Verdict};
use rustcraft_protocol::telemetry::{
    gzip, Build, Measure, Outcome, PanicReport, RunReport, ServerBatch, ServerHeader,
    ServerMinuteSample, ServerSecondSample, SlowTickSample, TELEMETRY_SCHEMA,
};
use shared::utils::unix_time_ms;
use uuid::Uuid;

use super::{ServerPerf, SlowTick, WorkSum, TICK_PART_NAMES, TICK_WORK_NAMES};
use crate::hub::RealmLink;

/// How often a batch goes.
const BATCH_EVERY: Duration = Duration::from_secs(60);
/// The batches kept while the hub cannot take them; the oldest go first.
const QUEUE: usize = 10;
/// The slow ticks a minute keeps, the slowest.
const SLOW_TICKS: usize = 64;
const BACKOFF_FIRST: Duration = Duration::from_secs(30);
const BACKOFF_MAX: Duration = Duration::from_secs(600);
const RATE_LIMITED_WAIT: Duration = Duration::from_secs(60);
/// How long the last batch may take to go when the server stops.
const LAST_BATCH_WAIT: Duration = Duration::from_secs(3);

/// How long a panic holds its thread for the hub to take it.
const PANIC_WAIT: Duration = Duration::from_secs(5);
/// The panics of a run sent: one that comes back each tick must not hold them all.
const MAX_PANICS: usize = 8;

/// Whether a server with a realm link sends its telemetry: unless `RUSTCRAFT_TELEMETRY=0`.
pub fn wanted() -> bool {
    std::env::var("RUSTCRAFT_TELEMETRY").map_or(true, |v| v.trim() != "0")
}

fn merge(into: &mut WorkSum, sum: &WorkSum) {
    into.total_ms += sum.total_ms;
    into.runs += sum.runs;
    into.max_ms = into.max_ms.max(sum.max_ms);
}

fn measures(sums: HashMap<String, WorkSum>) -> Vec<Measure> {
    let mut measures: Vec<Measure> = sums
        .into_iter()
        .map(|(name, sum)| Measure {
            name,
            place: None,
            total_ms: sum.total_ms,
            runs: sum.runs,
            max_ms: sum.max_ms,
        })
        .collect();
    measures.sort_by(|a, b| b.total_ms.total_cmp(&a.total_ms));
    measures
}

/// A run of the server, as telemetry sends it: what it measured since the last batch.
pub struct Collector {
    pub session: Uuid,
    started_at_ms: i64,
    origin: Instant,
    seq: u32,
    header: Option<ServerHeader>,
    seconds: Vec<ServerSecondSample>,
    /// The start of the minute summed, in seconds of the session.
    minute: f32,
    work: HashMap<String, WorkSum>,
    mods: HashMap<String, WorkSum>,
    slow_ticks: Vec<SlowTickSample>,
}

impl Collector {
    pub fn new(header: ServerHeader, origin: Instant, started_at_ms: i64) -> Self {
        Self {
            session: Uuid::new_v4(),
            started_at_ms,
            origin,
            seq: 0,
            header: Some(header),
            seconds: Vec::new(),
            minute: 0.,
            work: HashMap::new(),
            mods: HashMap::new(),
            slow_ticks: Vec::new(),
        }
    }

    fn t(&self, at: Instant) -> f32 {
        at.saturating_duration_since(self.origin).as_secs_f32()
    }

    /// Adds the second that ends at `now`, `secs` long: the loop's measures (`super::take`)
    /// and the time of each hook of the mods (`super::take_mod_times`).
    pub fn add_second(
        &mut self,
        mut perf: ServerPerf,
        mods: &[(String, WorkSum)],
        now: Instant,
        secs: f32,
    ) {
        let t = self.t(now);
        let ticks = Stats::of(&mut perf.fixed_ticks_ms);
        let busy: f64 = perf.runs.iter().map(|r| r.0).sum();
        let per_second = |count: u64| count as f32 / secs.max(1e-3);
        self.seconds.push(ServerSecondSample {
            t,
            ticks: perf.runs.iter().map(|r| r.1).sum(),
            tick_p50: ticks.p50,
            tick_p95: ticks.p95,
            tick_max: ticks.max,
            busy: (busy / (secs.max(1e-3) as f64 * 1e3)) as f32,
            slow_ticks: perf.slow_ticks_count,
            players: perf.clients as u32,
            mobs: perf.mobs as u32,
            chunks_loaded: perf.chunks_loaded as u32,
            generation_queue: perf.generation_in_flight as u32,
            generated_s: per_second(perf.chunks_generated),
            read_s: per_second(perf.chunks_read),
            sent_kib_s: (perf.bytes_sent_per_second / 1024.) as f32,
        });
        for (name, sum) in TICK_PART_NAMES.iter().zip(&perf.tick_work) {
            if sum.runs > 0 {
                merge(self.work.entry(name.to_string()).or_default(), sum);
            }
        }
        for (name, sum) in mods {
            merge(self.mods.entry(name.clone()).or_default(), sum);
        }
        for tick in &perf.slow_ticks {
            let sample = self.slow_tick(tick);
            self.slow_ticks.push(sample);
        }
        if self.slow_ticks.len() > SLOW_TICKS {
            self.slow_ticks.sort_by(|a, b| b.ms.total_cmp(&a.ms));
            self.slow_ticks.truncate(SLOW_TICKS);
            self.slow_ticks.sort_by(|a, b| a.t.total_cmp(&b.t));
        }
    }

    fn slow_tick(&self, tick: &SlowTick) -> SlowTickSample {
        let mut work: Vec<(String, f32)> = [
            ("receive", tick.receive_ms),
            ("simulate", tick.simulate_ms),
            ("broadcast", tick.broadcast_ms),
            ("save", tick.save_ms),
        ]
        .into_iter()
        .chain(TICK_WORK_NAMES.iter().copied().zip(tick.work_ms))
        .filter(|(_, ms)| *ms > 0.)
        .map(|(name, ms)| (name.to_string(), ms))
        .collect();
        work.sort_by(|a, b| b.1.total_cmp(&a.1));
        SlowTickSample {
            t: self.t(tick.start),
            ms: tick.total_ms,
            work,
        }
    }

    /// The report of this run, to which its panics are added.
    fn run_report(&self) -> RunReport {
        let header = self.header.as_ref();
        RunReport {
            schema: TELEMETRY_SCHEMA,
            run: self.session,
            reporter: "server".into(),
            started_at_ms: self.started_at_ms,
            ended_at_ms: self.started_at_ms,
            build: header.map(|h| h.build.clone()),
            platform: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
            session: Some(self.session),
            context: header
                .and_then(|h| h.game.clone())
                .map(|game| ("game".to_string(), game))
                .into_iter()
                .collect(),
            ..Default::default()
        }
    }

    /// The batch of what was added since the last one.
    pub fn batch(&mut self, ended: bool) -> ServerBatch {
        let summed = !self.work.is_empty() || !self.mods.is_empty() || !self.slow_ticks.is_empty();
        let minutes = if summed {
            vec![ServerMinuteSample {
                t: self.minute,
                work: measures(std::mem::take(&mut self.work)),
                mods: measures(std::mem::take(&mut self.mods)),
                slow_ticks: std::mem::take(&mut self.slow_ticks),
            }]
        } else {
            Vec::new()
        };
        self.minute = self.seconds.last().map_or(self.minute, |s| s.t);
        let batch = ServerBatch {
            schema: TELEMETRY_SCHEMA,
            session: self.session,
            seq: self.seq,
            started_at_ms: self.started_at_ms,
            header: self.header.take(),
            seconds: std::mem::take(&mut self.seconds),
            minutes,
            ended,
        };
        self.seq += 1;
        batch
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Stats {
    p50: f32,
    p95: f32,
    max: f32,
}

impl Stats {
    fn of(values: &mut [f32]) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        values.sort_by(f32::total_cmp);
        let at = |q: f32| values[((values.len() - 1) as f32 * q).round() as usize];
        Self {
            p50: at(0.5),
            p95: at(0.95),
            max: at(1.),
        }
    }
}

/// `run` with one more panic, as it is sent.
fn with_panic(run: &mut RunReport, panic: PanicReport) -> Vec<u8> {
    run.ended_at_ms = panic.at_ms;
    run.reason = panic.message.clone();
    // the server ends with its main thread; the rest goes on
    run.outcome = if panic.thread == "main" {
        Outcome::Panic
    } else {
        Outcome::Running
    };
    run.panics.push(panic);
    gzip(&serde_json::to_vec(run).unwrap_or_default())
}

/// From here on, sends the hub each panic of this process, after the hook in place told it.
fn send_panics(link: RealmLink, run: RunReport) {
    let run = Mutex::new(run);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous(info);
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "a panic".into());
        let panic = PanicReport {
            at_ms: unix_time_ms() as i64,
            thread: std::thread::current().name().unwrap_or("unnamed").into(),
            message,
            location: info.location().map(|l| l.to_string()),
            backtrace: std::backtrace::Backtrace::force_capture().to_string(),
        };
        let body = {
            let mut run = run.lock().unwrap_or_else(|e| e.into_inner());
            if run.panics.len() >= MAX_PANICS {
                return;
            }
            with_panic(&mut run, panic)
        };
        let (done, sent) = channel();
        let link = link.clone();
        let spawned = std::thread::Builder::new()
            .name("panic send".into())
            .spawn(move || {
                crate::hub::send_run_report(&link, body);
                let _ = done.send(());
            });
        if spawned.is_ok() {
            let _ = sent.recv_timeout(PANIC_WAIT);
        }
    }));
}

/// The cargo profile of the binary run: `target/<profile>/server`, or `unknown` (a release in
/// its Docker image).
fn profile() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            let dir = exe.parent()?;
            let dir = match dir.file_name() {
                Some(name) if name == "deps" => dir.parent()?,
                _ => dir,
            };
            Some(dir.file_name()?.to_string_lossy().into_owned())
        })
        .filter(|dir| ["debug", "release", "dist", "play", "bench"].contains(&dir.as_str()))
        .unwrap_or_else(|| "unknown".into())
}

/// The version of the server, the commit it was built from and whether its tree had changes, told
/// once at the start by the binary run (`set_build`).
static BUILD: std::sync::OnceLock<(&str, &str, bool)> = std::sync::OnceLock::new();

/// Tells the version the server names itself (`0.26.0`, `0.27.0-nightly.20261210`), the commit it
/// was built from (its short hash, `unknown` without git) and whether its tree had changes: the
/// binaries embed them (`crates/game/build.rs`, `src/main.rs`), not this library, which a commit
/// would rebuild. Only the first call counts. Without it (the tests), the version is the crate's
/// and the commit `dev`.
pub fn set_build(version: &'static str, commit: &'static str, dirty: bool) {
    let _ = BUILD.set((version, commit, dirty));
}

/// The version of the server, its commit and whether its tree had changes (`set_build`).
pub fn build() -> (&'static str, &'static str, bool) {
    BUILD
        .get()
        .copied()
        .unwrap_or((env!("CARGO_PKG_VERSION"), "dev", false))
}

/// The server's build and machine, for the first batch.
pub fn header(game: Option<String>) -> ServerHeader {
    let (version, commit, dirty) = build();
    let (os, cpu, cores, ram_mib) = machine();
    ServerHeader {
        build: Build {
            version: version.into(),
            commit: commit.into(),
            dirty,
            profile: profile(),
        },
        game,
        os,
        cpu,
        cores,
        ram_mib,
    }
}

/// The OS, the CPU, its threads and the memory (MiB) of the machine.
#[cfg(not(target_os = "ios"))]
fn machine() -> (String, String, u32, u32) {
    use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};
    let system = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::nothing())
            .with_memory(MemoryRefreshKind::nothing().with_ram()),
    );
    let os = System::long_os_version()
        .or_else(System::name)
        .unwrap_or_else(|| std::env::consts::OS.into());
    let cpu = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .filter(|brand| !brand.is_empty())
        .unwrap_or_else(|| std::env::consts::ARCH.into());
    let cores = system.cpus().len().max(1) as u32;
    (
        os,
        cpu,
        cores,
        (system.total_memory() / (1024 * 1024)) as u32,
    )
}

/// iOS: sysinfo does not build there; the OS and the threads only.
#[cfg(target_os = "ios")]
fn machine() -> (String, String, u32, u32) {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as u32;
    ("iOS".into(), std::env::consts::ARCH.into(), cores, 0)
}

/// What the sending thread is given.
enum ToSend {
    Batch(Box<ServerBatch>),
    /// The server stops: the last batches go, then the thread says so.
    Flush(Sender<()>),
}

/// The collector of the server and the way to its sending thread.
#[derive(Resource)]
struct Telemetry {
    collector: Collector,
    send: Sender<ToSend>,
    last_second: Instant,
    last_batch: Instant,
}

/// Turns telemetry on for the server of the realm `link`, of the game `game` of the network.
pub fn plugin(app: &mut App, link: RealmLink, game: Option<String>) {
    shared::perf::set_enabled(true);
    let now = Instant::now();
    let collector = Collector::new(header(game), now, unix_time_ms() as i64);
    send_panics(link.clone(), collector.run_report());
    let (send, batches) = channel();
    let spawned = std::thread::Builder::new()
        .name("telemetry send".into())
        .spawn(move || run(batches, &link));
    if let Err(error) = spawned {
        warn!("Telemetry: cannot start its thread: {error}");
        return;
    }
    info!("Telemetry: the server sends its measures to its hub each minute");
    app.insert_resource(Telemetry {
        collector,
        send,
        last_second: now,
        last_batch: now,
    })
    .add_systems(Last, collect)
    .add_systems(
        Last,
        send_last_batch.run_if(on_message::<AppExit>).after(collect),
    );
}

/// Once a second, drains the measures into the collector; once a minute, hands a batch over.
fn collect(mut telemetry: ResMut<Telemetry>) {
    let now = Instant::now();
    let elapsed = now.saturating_duration_since(telemetry.last_second);
    if elapsed < Duration::from_secs(1) {
        return;
    }
    telemetry.last_second = now;
    let perf = super::take();
    let mods = super::take_mod_times();
    telemetry
        .collector
        .add_second(perf, &mods, now, elapsed.as_secs_f32());
    if now.saturating_duration_since(telemetry.last_batch) >= BATCH_EVERY {
        telemetry.last_batch = now;
        let batch = telemetry.collector.batch(false);
        let _ = telemetry.send.send(ToSend::Batch(Box::new(batch)));
    }
}

/// When the server stops: its last batch, given a few seconds to go.
fn send_last_batch(mut telemetry: ResMut<Telemetry>) {
    let batch = telemetry.collector.batch(true);
    let _ = telemetry.send.send(ToSend::Batch(Box::new(batch)));
    let (done, flushed) = channel();
    if telemetry.send.send(ToSend::Flush(done)).is_ok() {
        let _ = flushed.recv_timeout(LAST_BATCH_WAIT);
    }
}

/// The batches that wait to go, the oldest first.
#[derive(Default)]
struct Queue {
    batches: VecDeque<ServerBatch>,
    /// The header of a batch dropped: only the first batch of a session has one, which tells the
    /// hub its build and its machine, so it goes with the next batch.
    header: Option<ServerHeader>,
}

impl Queue {
    fn push(&mut self, batch: ServerBatch) {
        if self.batches.len() >= QUEUE {
            self.drop_first();
        }
        self.batches.push_back(batch);
    }

    /// The batch to send, if any.
    fn first(&mut self) -> Option<&ServerBatch> {
        let first = self.batches.front_mut()?;
        if first.header.is_none() {
            first.header = self.header.take();
        }
        Some(first)
    }

    /// Forgets the first batch, which the hub did not take.
    fn drop_first(&mut self) {
        let dropped = self.batches.pop_front();
        self.header = dropped
            .and_then(|batch| batch.header)
            .or(self.header.take());
    }
}

/// The sending thread: the oldest batch first, waiting longer after each failure.
fn run(batches: Receiver<ToSend>, link: &RealmLink) {
    let mut queue = Queue::default();
    let mut not_before: Option<Instant> = None;
    let mut failures = 0u32;
    let mut warned: Option<Instant> = None;
    let mut flush: Option<Sender<()>> = None;
    loop {
        let wait = match not_before {
            // when stopping, the batches are tried once each, without waiting
            _ if flush.is_some() => Duration::ZERO,
            _ if queue.batches.is_empty() => Duration::from_secs(3600),
            Some(at) => at.saturating_duration_since(Instant::now()),
            None => Duration::ZERO,
        };
        match batches.recv_timeout(wait) {
            Ok(ToSend::Batch(batch)) => {
                queue.push(*batch);
                continue;
            }
            Ok(ToSend::Flush(done)) => {
                flush = Some(done);
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {}
            // the server is gone without a word: what is left is lost
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let Some(batch) = queue.first() else {
            if let Some(done) = flush.take() {
                let _ = done.send(());
                return;
            }
            continue;
        };
        let body = match serde_json::to_vec(batch) {
            Ok(json) => gzip(&json),
            Err(_) => {
                queue.drop_first();
                continue;
            }
        };
        let (status, retry_after) = crate::hub::send_telemetry(link, body);
        let now = Instant::now();
        match verdict(status) {
            Verdict::Accepted => {
                queue.batches.pop_front();
                failures = 0;
                not_before = None;
                if warned.take().is_some() {
                    info!("Telemetry: the hub takes the server's data again");
                }
            }
            Verdict::Drop => {
                queue.drop_first();
                warn!(
                    "Telemetry: the hub refused a batch ({}), dropped",
                    status.unwrap_or_default()
                );
            }
            Verdict::RateLimited => {
                not_before = Some(now + retry_after.unwrap_or(RATE_LIMITED_WAIT).min(BACKOFF_MAX));
            }
            // a token refused, a hub down or older than telemetry: later
            Verdict::Retry | Verdict::Unauthorized => {
                failures += 1;
                let wait = (BACKOFF_FIRST * 2u32.pow((failures - 1).min(16))).min(BACKOFF_MAX);
                not_before = Some(now + wait);
                if warned
                    .is_none_or(|at| now.saturating_duration_since(at) >= Duration::from_secs(60))
                {
                    warned = Some(now);
                    warn!(
                        "Telemetry: the hub did not take the server's data ({}), trying again in {} s",
                        status.map_or("no answer".to_string(), |s| s.to_string()),
                        wait.as_secs()
                    );
                }
            }
        }
        if flush.is_some() && not_before.is_some() {
            // stopping: what the hub did not take now is lost
            if let Some(done) = flush.take() {
                let _ = done.send(());
            }
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustcraft_protocol::telemetry::gunzip_limited;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn header() -> ServerHeader {
        ServerHeader {
            build: Build {
                version: "0.26.0".into(),
                commit: "abcdef1".into(),
                dirty: false,
                profile: "release".into(),
            },
            game: Some("lobby".into()),
            os: "Linux".into(),
            cpu: "CPU".into(),
            cores: 4,
            ram_mib: 8000,
        }
    }

    fn slow(start: Instant, ms: f32) -> SlowTick {
        SlowTick {
            start,
            total_ms: ms,
            receive_ms: 1.,
            simulate_ms: ms - 2.,
            broadcast_ms: 1.,
            save_ms: 0.,
            work_ms: [ms - 10., 0., 0., 0., 2., 0.],
            generation_before: 0,
            generation_after: 0,
            generated_in_background: 0,
            read_in_background: 0,
            chunks_queued_for_send: 0,
            peak_chunk_channel_bytes: 0,
        }
    }

    #[test]
    fn the_report_of_a_panic_keeps_those_before_it() {
        let collector = Collector::new(header(), Instant::now(), 5);
        let mut run = collector.run_report();
        let panic = |thread: &str| PanicReport {
            at_ms: 9,
            thread: thread.into(),
            message: "boom".into(),
            location: None,
            backtrace: "stack".into(),
        };
        let read = |body: &[u8]| -> RunReport {
            serde_json::from_slice(&gunzip_limited(body, 1 << 20).unwrap()).unwrap()
        };
        let first = read(&with_panic(&mut run, panic("world gen")));
        assert_eq!(first.outcome, Outcome::Running, "the server goes on");
        let second = read(&with_panic(&mut run, panic("main")));
        assert_eq!(second.outcome, Outcome::Panic);
        assert_eq!((second.run, second.panics.len()), (first.run, 2));
        assert_eq!(second.build, Some(header().build));
    }

    #[test]
    fn a_batch_holds_the_seconds_the_minute_s_work_and_its_slow_ticks() {
        let origin = Instant::now();
        let mut collector = Collector::new(header(), origin, 1_000);
        for second in 1..=3u64 {
            let now = origin + Duration::from_secs(second);
            let mut perf = ServerPerf {
                runs: vec![(10., 1), (20., 1), (5., 0)],
                fixed_ticks_ms: vec![8., 9., 60.],
                slow_ticks_count: 1,
                slow_ticks: vec![slow(now - Duration::from_millis(500), 60.)],
                clients: 3,
                mobs: 12,
                chunks_loaded: 500,
                chunks_generated: 40,
                bytes_sent_per_second: 2048.,
                ..ServerPerf::default()
            };
            perf.tick_work[4] = WorkSum {
                total_ms: 30.,
                runs: 20,
                max_ms: 5.,
            };
            collector.add_second(
                perf,
                &[(
                    "abyss.tick".into(),
                    WorkSum {
                        total_ms: 2.,
                        runs: 20,
                        max_ms: 0.5,
                    },
                )],
                now,
                1.,
            );
        }
        let batch = collector.batch(false);
        assert_eq!(batch.seq, 0);
        assert!(batch.header.is_some());
        assert_eq!(batch.seconds.len(), 3);
        let first = &batch.seconds[0];
        assert_eq!(first.t, 1.);
        assert_eq!(first.ticks, 2);
        assert_eq!((first.tick_p50, first.tick_max), (9., 60.));
        assert_eq!(first.busy, 0.035);
        assert_eq!(
            (first.players, first.mobs, first.chunks_loaded),
            (3, 12, 500)
        );
        assert_eq!(first.generated_s, 40.);
        assert_eq!(first.sent_kib_s, 2.);
        let minute = &batch.minutes[0];
        assert_eq!(minute.work[0].name, "collect_ready");
        assert_eq!((minute.work[0].total_ms, minute.work[0].runs), (90., 60));
        assert_eq!(minute.mods[0].name, "abyss.tick");
        assert_eq!(minute.slow_ticks.len(), 3);
        assert_eq!(minute.slow_ticks[0].t, 0.5);
        assert_eq!(minute.slow_ticks[0].work[0], ("simulate".to_string(), 58.));
        assert_eq!(
            minute.slow_ticks[0].work[1],
            ("collect_ready".to_string(), 50.)
        );

        let next = collector.batch(true);
        assert_eq!(next.seq, 1);
        assert!(next.header.is_none() && next.seconds.is_empty() && next.minutes.is_empty());
        assert!(next.ended);
    }

    /// The bug caught: the hub never told the build and the machine of a server whose first
    /// batches it could not take.
    #[test]
    fn the_header_of_a_batch_dropped_goes_with_the_next_one() {
        let mut collector = Collector::new(header(), Instant::now(), 5);
        let mut queue = Queue::default();
        // the hub is down until the first batch makes room for the last
        for _ in 0..=QUEUE {
            queue.push(collector.batch(false));
        }
        let first = queue.first().unwrap();
        assert!(first.seq > 0, "the first batch was dropped");
        assert_eq!(first.header, Some(header()));
        // the hub refuses all of them
        for _ in 0..QUEUE {
            queue.drop_first();
        }
        assert!(queue.first().is_none());
        queue.push(collector.batch(false));
        assert_eq!(queue.first().unwrap().header, Some(header()));
    }

    #[test]
    fn the_hub_s_answer_says_whether_a_batch_goes_waits_or_is_dropped() {
        assert_eq!(verdict(Some(200)), Verdict::Accepted);
        assert_eq!(verdict(Some(400)), Verdict::Drop);
        assert_eq!(verdict(Some(413)), Verdict::Drop);
        assert_eq!(verdict(Some(429)), Verdict::RateLimited);
        assert_eq!(verdict(Some(401)), Verdict::Unauthorized);
        assert_eq!(verdict(Some(503)), Verdict::Retry);
        assert_eq!(verdict(None), Verdict::Retry);
    }

    /// A stand-in for the hub that answers 200 to one request and hands it over.
    fn fake_hub() -> (String, std::sync::mpsc::Receiver<(String, Vec<u8>)>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut data = Vec::new();
            let mut chunk = [0u8; 4096];
            let head_end = loop {
                let n = stream.read(&mut chunk).unwrap();
                data.extend_from_slice(&chunk[..n]);
                if let Some(at) = data.windows(4).position(|w| w == b"\r\n\r\n") {
                    break at;
                }
            };
            let head = String::from_utf8_lossy(&data[..head_end]).to_string();
            let length: usize = head
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    k.eq_ignore_ascii_case("content-length")
                        .then(|| v.trim().parse().ok())?
                })
                .unwrap_or(0);
            let mut body = data[head_end + 4..].to_vec();
            while body.len() < length {
                let n = stream.read(&mut chunk).unwrap();
                body.extend_from_slice(&chunk[..n]);
            }
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();
            tx.send((head, body)).unwrap();
        });
        (url, rx)
    }

    #[test]
    fn a_batch_goes_to_the_hub_with_the_realm_s_token() {
        let (url, received) = fake_hub();
        let realm = Uuid::from_u128(5);
        let link = RealmLink::new(&url, realm, "realm-token".into());
        let (send, batches) = channel();
        std::thread::spawn(move || run(batches, &link));
        let mut collector = Collector::new(header(), Instant::now(), 0);
        collector.add_second(ServerPerf::default(), &[], Instant::now(), 1.);
        send.send(ToSend::Batch(Box::new(collector.batch(false))))
            .unwrap();
        let (head, body) = received.recv_timeout(Duration::from_secs(10)).unwrap();
        assert!(
            head.starts_with("POST /v1/telemetry/server-batches "),
            "{head}"
        );
        let head = head.to_ascii_lowercase();
        assert!(
            head.contains(&format!(
                "authorization: {} realm-token",
                rustcraft_protocol::REALM_AUTH_SCHEME.to_ascii_lowercase()
            )),
            "{head}"
        );
        assert!(head.contains("content-encoding: gzip"), "{head}");
        let batch: ServerBatch =
            serde_json::from_slice(&gunzip_limited(&body, 1 << 20).unwrap()).unwrap();
        assert_eq!(batch.header.unwrap().game.as_deref(), Some("lobby"));
        assert_eq!(batch.seconds.len(), 1);
    }
}
