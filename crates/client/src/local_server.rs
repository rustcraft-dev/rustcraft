//! The server a solo world runs on, in a thread of the game's process. The client does not depend
//! on the `server` crate: the game's binary (`crates/game`) hands its functions over before the
//! game starts (`install`). So the client builds beside the server rather than after it, and an
//! edit of the server does not rebuild the client. What they exchange besides is in `shared`:
//! the server's config (`GameServerConfig`), its measures (`shared::perf::server`) and the files
//! of a world (`shared::world::meta`).
//!
//! The client's tests take the `server` crate as a dev-dependency and install it themselves.

use std::net::UdpSocket;
use std::sync::{Mutex, OnceLock};

use shared::perf::server::{ServerPerf, ServerThreads, SlowLoop, SlowTick};
use shared::{GameFolderPaths, GameServerConfig, ServerPark};

/// The functions of the server the game embeds.
pub struct LocalServer {
    /// Runs a server on `socket` until it stops (`server::init`).
    pub run: fn(UdpSocket, GameServerConfig, GameFolderPaths) -> Result<(), String>,
    /// Runs a server prepared before its player chose to play (`server::init_parked`): it waits
    /// for `ServerPark::claim` before it writes or ticks, and stops on `ServerPark::discard`.
    pub run_parked:
        fn(UdpSocket, GameServerConfig, GameFolderPaths, ServerPark) -> Result<(), String>,
    /// Runs a server of the bench on `socket` for a game until it stops (`server::bench::run`).
    pub run_bench: fn(UdpSocket, GameServerConfig, GameFolderPaths, &str) -> Result<(), String>,
    /// What it measured since the last call (`server::perf::take`).
    pub take_perf: fn() -> ServerPerf,
    /// Its slow ticks and loops not taken yet (`server::perf::pending_slow_samples`).
    pub pending_slow_samples: fn() -> (Vec<SlowTick>, Vec<SlowLoop>),
    /// The threads of its pools (`server::perf::threads`).
    pub threads: fn() -> ServerThreads,
}

static LOCAL_SERVER: OnceLock<LocalServer> = OnceLock::new();

/// Hands the client the server it runs solo worlds on: once, before `crate::run`.
pub fn install(server: LocalServer) {
    if LOCAL_SERVER.set(server).is_err() {
        panic!("the local server is installed once");
    }
}

fn get() -> &'static LocalServer {
    #[cfg(test)]
    return LOCAL_SERVER.get_or_init(|| LocalServer {
        run: server::init,
        run_parked: server::init_parked,
        run_bench: server::bench::run,
        take_perf: server::perf::take,
        pending_slow_samples: server::perf::pending_slow_samples,
        threads: server::perf::threads,
    });
    #[cfg(not(test))]
    LOCAL_SERVER
        .get()
        .expect("the game's binary installs the local server (crates/game)")
}

/// Runs a server on `socket` until it stops, on the calling thread.
pub fn run(
    socket: UdpSocket,
    config: GameServerConfig,
    paths: GameFolderPaths,
) -> Result<(), String> {
    (get().run)(socket, config, paths)
}

/// Runs a server on `socket` that waits for its park (`ServerPark`) to be claimed, on the
/// calling thread.
pub fn run_parked(
    socket: UdpSocket,
    config: GameServerConfig,
    paths: GameFolderPaths,
    park: ServerPark,
) -> Result<(), String> {
    (get().run_parked)(socket, config, paths, park)
}

/// Runs a server of the bench on `socket` for the network pack `game` until it stops, on the
/// calling thread.
pub fn run_bench(
    socket: UdpSocket,
    config: GameServerConfig,
    paths: GameFolderPaths,
    game: &str,
) -> Result<(), String> {
    (get().run_bench)(socket, config, paths, game)
}

/// What the server measured since the last call of the performance report, and of the
/// end-to-end benches.
pub fn take_perf() -> ServerPerf {
    take_perf_for(PerfReader::Report)
}

/// What the server measured since the last call of the perf probe (`perf_probe`).
pub fn take_probe_perf() -> ServerPerf {
    take_perf_for(PerfReader::Probe)
}

/// The readers of the server's measures. Each gets all of them: the server's are drained by the
/// first to read, which keeps a copy for the other. The report and the probe of a bench both
/// read them once a second, and each got only the part of a second since the other's read: the
/// report told 14 ticks a second of a server that ran 60.
#[derive(Clone, Copy)]
enum PerfReader {
    Report,
    Probe,
}

/// The measures drained from the server that each reader has not read yet, once it read once.
static UNREAD: Mutex<[Option<ServerPerf>; 2]> = Mutex::new([None, None]);

/// Beyond this many loop runs kept for a reader that stopped reading, its copy starts over.
const MOST_UNREAD_RUNS: usize = 10_000;

fn take_perf_for(reader: PerfReader) -> ServerPerf {
    let drained = (get().take_perf)();
    read(&mut UNREAD.lock().unwrap(), reader, drained)
}

/// What `reader` gets of the measures `drained` from the server, and of those `unread` keeps
/// for it.
fn read(
    unread: &mut [Option<ServerPerf>; 2],
    reader: PerfReader,
    drained: ServerPerf,
) -> ServerPerf {
    let other = &mut unread[1 - reader as usize];
    if let Some(other) = other {
        if other.runs.len() > MOST_UNREAD_RUNS {
            *other = ServerPerf::default();
        }
        absorb(other, drained.clone());
    }
    let mut own = unread[reader as usize]
        .replace(ServerPerf::default())
        .unwrap_or_default();
    absorb(&mut own, drained);
    own
}

/// Adds `newer`, drained from the server after `perf`, to `perf`: its samples and counters
/// added, its gauges in place of the older ones.
fn absorb(perf: &mut ServerPerf, newer: ServerPerf) {
    perf.runs.extend(newer.runs);
    perf.fixed_ticks_ms.extend(newer.fixed_ticks_ms);
    perf.slow_ticks_count += newer.slow_ticks_count;
    perf.slow_ticks.extend(newer.slow_ticks);
    perf.slow_loops.extend(newer.slow_loops);
    perf.mob_messages += newer.mob_messages;
    perf.mob_bytes += newer.mob_bytes;
    perf.motion_messages += newer.motion_messages;
    perf.motion_bytes += newer.motion_bytes;
    perf.chunks_generated += newer.chunks_generated;
    perf.chunks_read += newer.chunks_read;
    perf.chunks_dropped += newer.chunks_dropped;
    perf.chunks_sent += newer.chunks_sent;
    perf.chunk_bytes_sent += newer.chunk_bytes_sent;
    for (sum, newer) in perf.tick_work.iter_mut().zip(newer.tick_work) {
        sum.total_ms += newer.total_ms;
        sum.runs += newer.runs;
        sum.max_ms = sum.max_ms.max(newer.max_ms);
    }
    perf.mobs = newer.mobs;
    perf.awake_mobs = newer.awake_mobs;
    perf.clients = newer.clients;
    perf.bytes_sent_per_second = newer.bytes_sent_per_second;
    perf.chunks_loaded = newer.chunks_loaded;
    perf.dirty_chunks = newer.dirty_chunks;
    perf.generation_in_flight = newer.generation_in_flight;
    perf.generation_threads = newer.generation_threads;
    perf.generation_queue_limit = newer.generation_queue_limit;
}

/// The slow ticks and loops of the server not taken yet.
pub fn pending_slow_samples() -> (Vec<SlowTick>, Vec<SlowLoop>) {
    (get().pending_slow_samples)()
}

/// The threads of the server's pools.
pub fn threads() -> ServerThreads {
    (get().threads)()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drained(ms: f64, ticks: u32) -> ServerPerf {
        ServerPerf {
            runs: vec![(ms, ticks)],
            chunks_sent: u64::from(ticks),
            mobs: ticks as usize,
            ..ServerPerf::default()
        }
    }

    #[test]
    fn the_report_and_the_probe_each_get_every_tick_of_the_server() {
        let mut unread = [None, None];
        // both read once, as they start
        read(&mut unread, PerfReader::Report, ServerPerf::default());
        read(&mut unread, PerfReader::Probe, ServerPerf::default());
        // the probe drains the first run, the report the second
        let probe = read(&mut unread, PerfReader::Probe, drained(1., 1));
        let report = read(&mut unread, PerfReader::Report, drained(2., 2));
        assert_eq!(report.runs, [(1., 1), (2., 2)]);
        assert_eq!(report.chunks_sent, 3);
        assert_eq!(report.mobs, 2, "the gauges are the last ones");
        let probe_rest = read(&mut unread, PerfReader::Probe, ServerPerf::default());
        let probe_runs: Vec<_> = probe.runs.iter().chain(&probe_rest.runs).collect();
        assert_eq!(probe_runs, [&(1., 1), &(2., 2)]);
    }
}
