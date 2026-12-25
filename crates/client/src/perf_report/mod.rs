//! The performance report: with "Performance data" on in the Video settings
//! (`GraphicsSettings::perf_data`), the game keeps the last 5 minutes of its measures
//! (`recorder`) and writes them as a text file meant for a person or an agent who will make it
//! faster (`report`) when the player leaves a world or quits, and `telemetry` sends what it holds
//! to the hub. Nothing asks for it by hand.
//!
//! What records, times and words it is `crates/rc_perf`, which knows nothing of the client; here is
//! what reads the game for it, and the toasts.
//!
//! Off, the `Recorder` is absent, `shared::perf` is off, and the systems here and in `timing`
//! do nothing but check that. `RUSTCRAFT_PERF_REPORT` records and writes the report whatever the
//! setting, without sending anything. The bench probe (`perf_probe.rs`) drains the same clocks,
//! so the report and telemetry stay off while it runs.

pub mod info;
pub mod telemetry;

pub use rc_perf::{log, minimap, recorder, systems, timing};
use rc_perf::{render_trace, report, report_file::write_file};

use std::any::TypeId;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::thread::JoinHandle;
use web_time::Instant;

use bevy::camera::visibility::VisibleEntities;
use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::diagnostic::RenderDiagnosticsPlugin;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::{Monitor, PrimaryMonitor, PrimaryWindow, WindowFocused, WindowResized};
use bevy_renet::RenetClient;
use shared::messages::ServerToClientMessage;
use shared::players::Player;
use shared::GameFolderPaths;

use crate::camera::{CameraController, ViewSettings};
use crate::i18n::trf;
use crate::mob::MobRoot;
use crate::network::session::SessionOrigin;
use crate::network::DecodingChunkMessages;
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::ui::hud::UIMode;
use crate::ui::widgets::toast::{show_toast, ToastKind};
use crate::world::clouds::mesh::CloudStyle;
use crate::world::rendering::render::{
    take_mesh_uploads, MeshTriangles, MESHES_SHOWN, MESHES_STARTED,
};
use crate::world::rendering::render_distance::ServerRenderDistanceLimit;
use crate::world::time::ClientTime;
use crate::world::weather::ClientWeather;
use crate::world::{BiomeBlend, ClientWorldMap, GraphicsSettings, MeshBacklog, RenderDistance};

use recorder::{
    EventKind, Frame, NetSecond, PlayerSecond, Recorder, RenderLoad, Second, ServerSecond, Stats,
    OUTSIDE, PHASES,
};
use timing::{FrameEnd, FrameStamps, FrameStart};

/// The folder of the reports, in the game folder.
pub const REPORTS_FOLDER: &str = "perf-reports";

/// The messages received from the server since the last second, by kind, and the chunks they
/// brought.
static MESSAGES: Mutex<Option<HashMap<String, u32>>> = Mutex::new(None);
static CHUNKS_RECEIVED: AtomicU32 = AtomicU32::new(0);

/// Counts a message received from the server, while the measures are on.
pub fn count_message(message: &ServerToClientMessage) {
    if !shared::perf::enabled() {
        return;
    }
    if let ServerToClientMessage::WorldUpdate(update) = message {
        CHUNKS_RECEIVED.fetch_add(update.new_map.len() as u32, Ordering::Relaxed);
    }
    let name = shared::perf::variant_name(message);
    *MESSAGES
        .lock()
        .unwrap()
        .get_or_insert_with(HashMap::new)
        .entry(name)
        .or_default() += 1;
}

/// Asks for a report, for this reason ("left the world").
#[derive(Event, Clone, Debug)]
pub struct WriteReport(pub &'static str);

/// The reports being written on their threads.
#[derive(Resource, Default)]
struct Writing(Vec<JoinHandle<Result<PathBuf, String>>>);

/// Whether the bench probe runs: it drains the same clocks, the report stays off. Unless
/// `RUSTCRAFT_PERF_REPORT` is set, which records the report whatever the setting, to measure
/// its cost with the probe (the probe's frame times stay right, its render and GPU times go
/// partly to the report).
fn probe_runs() -> bool {
    crate::perf_probe::enabled() && !forced()
}

pub(crate) fn forced() -> bool {
    std::env::var_os("RUSTCRAFT_PERF_REPORT").is_some()
}

/// Whether reports are written: the performance data is on, or forced.
pub fn reports(graphics: &GraphicsSettings) -> bool {
    graphics.perf_data || forced()
}

/// Whether the recorder runs: for the report and telemetry.
fn recording(graphics: &GraphicsSettings) -> bool {
    reports(graphics) && !probe_runs()
}

pub fn plugin(app: &mut App) {
    timing::plugin(app);
    telemetry::plugin(app);
    let on_at_start = app
        .world()
        .get_resource::<GraphicsSettings>()
        .is_some_and(|g| g.perf_data)
        || forced();
    // The time of each render pass needs Bevy's diagnostics from the start; the probe adds
    // them itself
    if on_at_start
        && !probe_runs()
        && !app.is_plugin_added::<RenderDiagnosticsPlugin>()
        && app.get_sub_app(bevy::render::RenderApp).is_some()
    {
        app.add_plugins(RenderDiagnosticsPlugin);
    }
    app.init_resource::<Writing>()
        .init_resource::<minimap::MinimapWork>()
        .add_observer(write_report)
        .add_systems(
            PreUpdate,
            switch_recording.run_if(resource_changed::<GraphicsSettings>),
        )
        .add_systems(FrameStart, frame_start.run_if(resource_exists::<Recorder>))
        .add_systems(FrameEnd, frame_end.run_if(resource_exists::<Recorder>))
        .add_systems(
            Update,
            (
                watch_changes.run_if(resource_exists::<Recorder>),
                tell_written_reports,
            ),
        )
        .add_systems(Last, sample_second.run_if(resource_exists::<Recorder>))
        .add_systems(
            OnExit(GameState::Game),
            (|mut commands: Commands| commands.trigger(WriteReport("left the world")))
                .run_if(resource_exists::<Recorder>),
        )
        .add_systems(
            Last,
            write_on_exit
                .run_if(on_message::<AppExit>)
                .after(bevy::window::ExitSystems),
        );
}

/// Starts or stops the recording as the setting says.
fn switch_recording(
    graphics: Res<GraphicsSettings>,
    recorder: Option<Res<Recorder>>,
    mut commands: Commands,
) {
    let on = recording(&graphics);
    match (on, recorder.is_some()) {
        (true, false) => {
            info!("The performance measures record");
            shared::perf::set_enabled(true);
            info::warm();
            let mut recorder = Recorder::new();
            // the first second counts from here, not from the start of the game
            let (started, shown) = meshes_made();
            recorder.second_from = (started, shown, None);
            take_mesh_uploads();
            recorder.push_event(0., EventKind::State("the recording begins".into()));
            commands.insert_resource(recorder);
        }
        (false, true) => {
            info!("The performance measures stop recording");
            if !crate::perf_probe::enabled() {
                shared::perf::set_enabled(false);
            }
            commands.remove_resource::<Recorder>();
        }
        _ => {}
    }
}

/// The time the thread that reads it waited for a core so far, from Linux's `schedstat` of that
/// thread: ready to run while the OS ran another thread on its core. A system that takes
/// milliseconds in one frame and microseconds in the others may have waited so: the time of a
/// system is its wall time.
#[derive(Default)]
struct CoreWaits {
    #[cfg(target_os = "linux")]
    file: Option<std::fs::File>,
    last_ns: Option<u64>,
}

impl CoreWaits {
    /// The time waited since the last call (ms): none off Linux, or at the first call.
    fn since_last(&mut self) -> Option<f32> {
        let now = self.read()?;
        let before = self.last_ns.replace(now)?;
        Some(now.saturating_sub(before) as f32 / 1e6)
    }

    /// The second field of the thread's `schedstat`: the time it waited on a run queue (ns).
    #[cfg(target_os = "linux")]
    fn read(&mut self) -> Option<u64> {
        use std::os::unix::fs::FileExt;
        if self.file.is_none() {
            // `thread-self` is the thread that opens it, the one that reads it at each frame
            self.file = std::fs::File::open("/proc/thread-self/schedstat").ok();
        }
        let mut text = [0u8; 64];
        let read = self.file.as_ref()?.read_at(&mut text, 0).ok()?;
        std::str::from_utf8(&text[..read])
            .ok()?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()
    }

    #[cfg(not(target_os = "linux"))]
    fn read(&mut self) -> Option<u64> {
        None
    }
}

/// Ends the frame before, which ends where this one begins, and starts this one.
fn frame_start(
    mut recorder: ResMut<Recorder>,
    mut stamps: ResMut<FrameStamps>,
    mut minimap: ResMut<minimap::MinimapWork>,
    state: Res<State<GameState>>,
    (mut core_waits, _on_the_main_thread): (Local<CoreWaits>, bevy::ecs::system::NonSendMarker),
) {
    shared::perf_scope!("report.frame");
    let now = Instant::now();
    let main_waited = core_waits.since_last();
    let scopes: Vec<(&'static str, f32)> = shared::perf::take_frame_scopes(3)
        .into_iter()
        .map(|(name, ms)| (name, ms as f32))
        .collect();
    let main_scopes: Vec<(&'static str, f32)> = shared::perf::take_frame_main_scopes(4)
        .into_iter()
        .map(|(name, ms)| (name, ms as f32))
        .collect();
    let minimap = std::mem::take(&mut *minimap);
    // the systems of the frame, read for a hitch only: thousands of names
    let mut systems_read = false;
    if let Some(start) = recorder.frame_start.take() {
        let (main, phases) = recorder.frame_main.take().unwrap_or((0., [0.; PHASES]));
        let frame_ms = now.saturating_duration_since(start).as_secs_f32() * 1e3;
        let ms = |a: Instant, b: Instant| b.saturating_duration_since(a).as_secs_f32() * 1e3;
        // after main: the wait for the render world, the extract, then the rest
        let outside = match (stamps.end, stamps.extract) {
            (Some(end), Some((from, to))) if from >= end => {
                [ms(end, from), ms(from, to), ms(to, now)]
            }
            (Some(end), _) => [0., 0., ms(end, now)],
            _ => [0., 0., (frame_ms - main).max(0.)],
        };
        let frame = Frame {
            t: recorder.t(start),
            frame: frame_ms,
            main,
            phases,
            outside,
            render: timing::last_render_ms(),
            minimap,
            preceding_render_id: stamps.preceding_render_id.take(),
            main_waited,
        };
        if recorder.push_frame(frame) {
            systems_read = true;
            recorder.push_event(
                frame.t,
                EventKind::Hitch {
                    frame: frame.frame,
                    main,
                    phases,
                    outside,
                    render: frame.render,
                    scopes,
                    main_scopes,
                    systems: systems::take_frame(5),
                },
            );
        }
        if *state.get() == GameState::Game {
            recorder.dirty = true;
        }
    }
    if !systems_read {
        systems::next_frame();
    }
    recorder.frame_start = Some(now);
    stamps.start = Some(now);
    stamps.marks = [None; PHASES - 1];
    stamps.end = None;
    stamps.extract = None;
}

/// Ends the main schedule of the frame: its time and its steps'.
fn frame_end(mut recorder: ResMut<Recorder>, mut stamps: ResMut<FrameStamps>) {
    let now = Instant::now();
    recorder.frame_main = stamps.phases(now);
    stamps.end = Some(now);
}

/// The settings that weigh on the performance.
#[derive(SystemParam)]
struct Settings<'w> {
    graphics: Res<'w, GraphicsSettings>,
    distance: Res<'w, RenderDistance>,
    limit: Option<Res<'w, ServerRenderDistanceLimit>>,
    clouds: Res<'w, CloudStyle>,
    blend: Res<'w, BiomeBlend>,
    view: Res<'w, ViewSettings>,
}

impl Settings<'_> {
    fn is_changed(&self) -> bool {
        self.graphics.is_changed()
            || self.distance.is_changed()
            || self.limit.as_ref().is_some_and(|l| l.is_changed())
            || self.clouds.is_changed()
            || self.blend.is_changed()
            || self.view.is_changed()
    }

    /// Each one by name, to tell which changed.
    fn words(&self) -> Vec<(&'static str, String)> {
        let (graphics, view) = (&self.graphics, &self.view);
        vec![
            ("render distance", self.distance.distance.to_string()),
            (
                "server's render distance limit",
                (self.limit.as_ref()).map_or("none".into(), |l| l.0.to_string()),
            ),
            ("shaders", format!("{:?}", graphics.shaders)),
            ("shadows", on_off(graphics.shadows)),
            ("smooth lighting", on_off(graphics.smooth_lighting)),
            ("effects", on_off(graphics.effects)),
            ("brightness", format!("{:.2}", graphics.brightness)),
            ("vsync", format!("{:?}", graphics.vsync)),
            ("clouds", format!("{:?}", *self.clouds)),
            ("biome blend", self.blend.radius.to_string()),
            ("fov", format!("{:.0}", view.fov)),
            ("fullscreen", on_off(view.fullscreen)),
        ]
    }
}

/// The refresh rate of the primary screen (Hz), when known.
fn refresh_hz(monitor: &Query<&Monitor, With<PrimaryMonitor>>) -> Option<f32> {
    let mhz = monitor.single().ok()?.refresh_rate_millihertz?;
    Some(mhz as f32 / 1000.)
}

fn on_off(on: bool) -> String {
    if on { "on" } else { "off" }.into()
}

/// The settings, the state of the game, the session and the window, as events when they
/// change.
#[allow(clippy::too_many_arguments)]
fn watch_changes(
    mut recorder: ResMut<Recorder>,
    state: Res<State<GameState>>,
    ui: Option<Res<UIMode>>,
    origin: Option<Res<SessionOrigin>>,
    settings: Settings,
    (mut resized, mut focused): (MessageReader<WindowResized>, MessageReader<WindowFocused>),
    mut before: Local<Option<(Vec<(&'static str, String)>, Option<String>)>>,
    mut last_ui: Local<Option<&'static str>>,
) {
    shared::perf_scope!("report.watch");
    let t = recorder.t(Instant::now());
    if state.is_changed() {
        recorder.push_event(t, EventKind::State(format!("game state {:?}", state.get())));
    }
    // the mode is written at every frame: only a new one is an event
    let ui = ui.as_deref().map_or("Closed", ui_words);
    if *last_ui != Some(ui) {
        recorder.push_event(t, EventKind::State(format!("interface {ui}")));
        *last_ui = Some(ui);
    }
    let session = origin.as_deref().map(session_words);
    let (old_settings, old_session) = before.get_or_insert_with(|| (Vec::new(), None));
    if session != *old_session {
        let text = session.clone().unwrap_or_else(|| "no session".into());
        recorder.push_event(
            t,
            EventKind::State(format!("{}{text}", telemetry::batch::SESSION_STATE)),
        );
        *old_session = session;
    }
    if settings.is_changed() || old_settings.is_empty() {
        let now = settings.words();
        for ((name, old), (_, new)) in old_settings.iter().zip(&now) {
            if old != new {
                recorder.push_event(t, EventKind::Setting(format!("{name}: {old} -> {new}")));
            }
        }
        *old_settings = now;
    }
    for event in resized.read() {
        let text = format!("resized to {:.0}x{:.0}", event.width, event.height);
        // a drag of the window's edge resizes it at every frame: one event for it
        let last_resize = recorder.events.back().is_some_and(|e| {
            t - e.t < 1. && matches!(&e.kind, EventKind::Window(w) if w.starts_with("resized"))
        });
        if last_resize {
            recorder.events.pop_back();
        }
        recorder.push_event(t, EventKind::Window(text));
    }
    for event in focused.read() {
        let text = if event.focused {
            "got the focus"
        } else {
            "lost the focus (the game may run slower in the background)"
        };
        recorder.push_event(t, EventKind::Window(text.into()));
    }
}

fn ui_words(ui: &UIMode) -> &'static str {
    match ui {
        UIMode::Opened => "Opened",
        UIMode::Typing => "Typing",
        UIMode::Closed => "Closed",
    }
}

fn session_words(origin: &SessionOrigin) -> String {
    match origin {
        SessionOrigin::World { name } => format!("solo world \"{name}\" (integrated server)"),
        SessionOrigin::Server { name, ip, .. } => format!("server \"{name}\" ({ip})"),
    }
}

/// The chunk meshes started and shown since the game began.
fn meshes_made() -> (usize, usize) {
    (
        MESHES_STARTED.load(Ordering::Relaxed),
        MESHES_SHOWN.load(Ordering::Relaxed),
    )
}

/// Once a second, what the second was: its frames, the render thread's and the GPU's times,
/// the timed zones, the world, the player, the integrated server and the network.
#[allow(clippy::too_many_arguments)]
fn sample_second(
    mut recorder: ResMut<Recorder>,
    (state, ui, store): (
        Res<State<GameState>>,
        Option<Res<UIMode>>,
        Option<Res<DiagnosticsStore>>,
    ),
    (map, backlog, pending, distance, time, weather): (
        Option<Res<ClientWorldMap>>,
        Option<Res<MeshBacklog>>,
        Option<Res<DecodingChunkMessages>>,
        Option<Res<RenderDistance>>,
        Option<Res<ClientTime>>,
        Option<Res<ClientWeather>>,
    ),
    entities: Query<()>,
    mobs: Query<(), With<MobRoot>>,
    player: Query<(&Transform, &Player), With<CurrentPlayerMarker>>,
    camera: Query<&Transform, With<CameraController>>,
    client: Option<Res<RenetClient>>,
    (cameras, chunk_meshes): (
        Query<&VisibleEntities, With<CameraController>>,
        Query<&MeshTriangles>,
    ),
    mut usage: Local<info::UsageSampler>,
) {
    let now = Instant::now();
    let elapsed = now.saturating_duration_since(recorder.second_started);
    if elapsed.as_secs_f32() < 1. {
        return;
    }
    shared::perf_scope!("report.second");
    let secs = elapsed.as_secs_f32();
    recorder.second_started = now;
    let t = recorder.t(now);

    let mut frames = std::mem::take(&mut recorder.second_frames);
    let mut mains = std::mem::take(&mut recorder.second_mains);
    let count = frames.len().max(1) as f32;
    let phases_mean =
        std::mem::replace(&mut recorder.second_phases, [0.; PHASES]).map(|p| p / count);
    let outside_mean =
        std::mem::replace(&mut recorder.second_outside, [0.; OUTSIDE]).map(|p| p / count);
    let (waited, waits) = std::mem::take(&mut recorder.second_main_waited);
    let main_waited_mean = (waits > 0).then_some(waited / waits as f32);
    let hitches = std::mem::take(&mut recorder.second_hitches);
    let minimap = std::mem::take(&mut recorder.second_minimap);

    let render: Vec<[f64; 3]> = std::mem::take(&mut *timing::RENDER_TIMES.lock().unwrap());
    let column = |i: usize| -> Vec<f32> { render.iter().map(|r| r[i] as f32).collect() };
    let mut gpu: Vec<f32> = std::mem::take(&mut *timing::GPU_FRAMES.lock().unwrap())
        .into_iter()
        .map(|ms| ms as f32)
        .collect();

    let since = now - elapsed;
    let mut passes: Vec<(u16, f32, f32)> = Vec::new();
    if let Some(store) = store {
        let mut by_pass: HashMap<String, (f32, f32)> = HashMap::new();
        for diagnostic in store.iter() {
            let path = diagnostic.path().as_str();
            let Some(rest) = path.strip_prefix("render/") else {
                continue;
            };
            let (pass, gpu_side) = if let Some(pass) = rest.strip_suffix("/elapsed_gpu") {
                (pass, true)
            } else if let Some(pass) = rest.strip_suffix("/elapsed_cpu") {
                (pass, false)
            } else {
                continue;
            };
            let values: Vec<f64> = diagnostic
                .measurements()
                .filter(|m| m.time >= since)
                .map(|m| m.value)
                .collect();
            if values.is_empty() {
                continue;
            }
            let mean = (values.iter().sum::<f64>() / values.len() as f64) as f32;
            let entry = by_pass.entry(pass.to_string()).or_default();
            if gpu_side {
                entry.0 = mean;
            } else {
                entry.1 = mean;
            }
        }
        for (pass, (gpu_ms, cpu_ms)) in by_pass {
            let id = recorder.names.id(&pass);
            passes.push((id, gpu_ms, cpu_ms));
        }
    }
    let scopes: Vec<(u16, f32, u32, f32)> = shared::perf::take_scopes()
        .into_iter()
        .map(|s| {
            (
                recorder.names.id(s.name),
                s.total_ms as f32,
                s.calls,
                s.max_ms as f32,
            )
        })
        .collect();
    let systems: Vec<(u16, f32, u32, f32)> = systems::take_seconds()
        .into_iter()
        .map(|s| {
            let id = recorder.names.id(&s.name);
            recorder.places.insert(id, s.place);
            (id, s.total_ms as f32, s.calls, s.max_ms as f32)
        })
        .collect();
    let messages: Vec<(u16, u32)> = MESSAGES
        .lock()
        .unwrap()
        .take()
        .unwrap_or_default()
        .into_iter()
        .map(|(name, n)| (recorder.names.id(&name), n))
        .collect();

    let (started, shown) = meshes_made();
    let position = player
        .single()
        .ok()
        .map(|(transform, _)| transform.translation);
    let (last_started, last_shown, last_position) =
        std::mem::replace(&mut recorder.second_from, (started, shown, position));
    let player = player.single().ok().map(|(transform, player)| {
        let forward = camera.single().map(|c| *c.forward()).unwrap_or(Vec3::NEG_Z);
        PlayerSecond {
            position: transform.translation,
            yaw: forward.x.atan2(-forward.z).to_degrees().rem_euclid(360.),
            pitch: forward.y.clamp(-1., 1.).asin().to_degrees(),
            speed: last_position.map_or(0., |p| p.distance(transform.translation) / secs),
            flying: player.is_flying,
        }
    });

    let mut server = crate::local_server::take_perf();
    let slow_ticks = std::mem::take(&mut server.slow_ticks);
    let slow_loops = std::mem::take(&mut server.slow_loops);
    let fixed_ticks = Stats::of(&mut server.fixed_ticks_ms);
    let server = (!server.runs.is_empty() || fixed_ticks.is_some()).then(|| {
        let ticks: u32 = server.runs.iter().map(|r| r.1).sum();
        let mut ticking: Vec<f32> = server
            .runs
            .iter()
            .filter(|r| r.1 > 0)
            .map(|r| r.0 as f32)
            .collect();
        let busy: f64 = server.runs.iter().map(|r| r.0).sum();
        let per_second = |count: u64| count as f32 / secs;
        ServerSecond {
            runs: server.runs.len() as u32,
            ticks,
            tick_runs: Stats::of(&mut ticking),
            fixed_ticks,
            slow_ticks_count: server.slow_ticks_count,
            busy: (busy / (secs as f64 * 1e3)) as f32,
            mobs: server.mobs as u32,
            awake_mobs: server.awake_mobs as u32,
            clients: server.clients as u32,
            sent_kib_s: (server.bytes_sent_per_second / 1024.) as f32,
            mob_messages: server.mob_messages as u32,
            chunks_loaded: server.chunks_loaded as u32,
            dirty_chunks: server.dirty_chunks as u32,
            generation_queue: server.generation_in_flight as u32,
            generation_threads: server.generation_threads as u32,
            generation_queue_limit: server.generation_queue_limit as u32,
            generated_s: per_second(server.chunks_generated),
            read_s: per_second(server.chunks_read),
            dropped_s: per_second(server.chunks_dropped),
            sent_chunks_s: per_second(server.chunks_sent),
            sent_chunk_kib_s: per_second(server.chunk_bytes_sent) / 1024.,
        }
    });
    let net = client.filter(|c| c.is_connected()).map(|client| {
        let info = client.network_info();
        NetSecond {
            // renet gives the round trip in seconds
            rtt_ms: (info.rtt * 1e3) as f32,
            loss: info.packet_loss as f32,
            sent_kib_s: (info.bytes_sent_per_second / 1024.) as f32,
            received_kib_s: (info.bytes_received_per_second / 1024.) as f32,
        }
    });
    let (chunks_pending, messages_decoding) = pending.map_or((0, 0), |p| p.backlog());
    let info::Usage {
        cpu_busy,
        cpu_game,
        rss_mib,
        peak_mib,
    } = usage.sample();

    let second = Second {
        t,
        state: match state.get() {
            GameState::Menu => "Menu",
            GameState::PreGameLoading => "PreGameLoading",
            GameState::Game => "Game",
        },
        ui: ui.as_deref().map_or("Closed", ui_words),
        frame: Stats::of(&mut frames),
        main: Stats::of(&mut mains),
        phases_mean,
        outside_mean,
        main_waited_mean,
        render_prepare: Stats::of(&mut column(0)),
        render_graph: Stats::of(&mut column(1)),
        render_total: Stats::of(&mut column(2)),
        gpu: Stats::of(&mut gpu),
        passes,
        scopes,
        systems,
        hitches,
        minimap,
        chunks: map.as_ref().map_or(0, |m| m.blocks.chunk_count() as u32),
        groups: map.as_ref().map_or(0, |m| m.render.len() as u32),
        backlog: backlog.map_or(0, |b| b.0 as u32),
        meshes_started: started.saturating_sub(last_started) as u32,
        meshes_shown: shown.saturating_sub(last_shown) as u32,
        chunks_received: CHUNKS_RECEIVED.swap(0, Ordering::Relaxed),
        chunks_pending: chunks_pending as u32,
        messages_decoding: messages_decoding as u32,
        entities: entities.iter().count() as u32,
        render_load: render_load(&cameras, &chunk_meshes),
        mobs: mobs.iter().count() as u32,
        rss_mib,
        peak_mib,
        cpu_busy,
        cpu_game,
        player,
        day_tick: time.map(|t| t.0),
        weather: weather.map(|w| w.kind.name()),
        render_distance: distance.map_or(0, |d| d.distance),
        server,
        slow_ticks,
        slow_loops,
        net,
        messages,
    };
    recorder.push_second(second);
}

/// What the GPU was given to draw (`RenderLoad`): read from the player camera's view, the chunk
/// meshes and the meshes sent since the last call. None without a camera.
fn render_load(
    cameras: &Query<&VisibleEntities, With<CameraController>>,
    chunk_meshes: &Query<&MeshTriangles>,
) -> Option<RenderLoad> {
    let (uploads, upload_bytes) = take_mesh_uploads();
    let visible = cameras.iter().next()?.get(TypeId::of::<Mesh3d>());
    let (mut visible_chunks, mut visible_triangles) = (0, 0);
    for triangles in chunk_meshes.iter_many(visible).matched() {
        visible_chunks += 1;
        visible_triangles += triangles.0 as u64;
    }
    Some(RenderLoad {
        visible_meshes: visible.len() as u32,
        visible_chunks,
        visible_triangles,
        chunk_meshes: chunk_meshes.iter().len() as u32,
        uploads,
        upload_bytes,
    })
}

/// The threads of each pool: Bevy's (the compute pool runs the systems, the async compute pool
/// the meshing, the IO pool the decoding of the large chunk messages), and with an integrated
/// server, the server's own (`server::perf::threads`).
fn threads_words(integrated: bool) -> String {
    use bevy::tasks::{AsyncComputeTaskPool, ComputeTaskPool, IoTaskPool};
    let count = |threads: Option<usize>| threads.map_or("none".to_string(), |n| n.to_string());
    let mut words = format!(
        "Bevy compute {}, async compute {}, io {}",
        count(ComputeTaskPool::try_get().map(|p| p.thread_num())),
        count(AsyncComputeTaskPool::try_get().map(|p| p.thread_num())),
        count(IoTaskPool::try_get().map(|p| p.thread_num())),
    );
    if integrated {
        let server = crate::local_server::threads();
        words += &format!(
            "; integrated server: generation {} (nice 10 on Linux), encode {}, save writer {}",
            server.generation, server.encode, server.save_writer
        );
    }
    let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
    words + format!(" ({cores} logical cores)").as_str()
}

/// The lines of the session: build, system, GPU, window, settings, world.
#[allow(clippy::too_many_arguments)]
fn header(
    recorder: &Recorder,
    adapter: Option<&RenderAdapterInfo>,
    window: Option<&Window>,
    refresh_hz: Option<f32>,
    settings: Vec<(&'static str, String)>,
    origin: Option<&SessionOrigin>,
    paths: &GameFolderPaths,
) -> Vec<(&'static str, String)> {
    let mut lines = vec![
        ("build", info::build()),
        ("system", info::system()),
        (
            "gpu",
            adapter.map_or("unknown".into(), |a| {
                format!(
                    "{} ({:?}, {:?}), driver {} {}",
                    a.name, a.device_type, a.backend, a.driver, a.driver_info
                )
            }),
        ),
        (
            "gpu timing",
            if timing::gpu_timing() {
                "frame times on (timestamp queries)".into()
            } else {
                "off: the adapter has no timestamp queries".to_string()
            },
        ),
        (
            "window",
            window.map_or("none".into(), |w| {
                format!(
                    "{}x{} px (scale {:.2}), {:?}, present mode {:?}, screen {}",
                    w.physical_width(),
                    w.physical_height(),
                    w.scale_factor(),
                    w.mode,
                    w.present_mode,
                    refresh_hz.map_or("rate unknown".into(), |hz| format!("{hz:.0} Hz")),
                )
            }),
        ),
    ];
    let settings: Vec<String> = settings
        .into_iter()
        .map(|(name, value)| format!("{name} {value}"))
        .collect();
    lines.push(("settings", settings.join(", ")));
    lines.push((
        "session",
        origin.map_or("none (menus)".into(), session_words),
    ));
    lines.push((
        "threads",
        threads_words(matches!(origin, Some(SessionOrigin::World { .. }))),
    ));
    lines.push((
        "RUST_LOG",
        std::env::var("RUST_LOG").unwrap_or_else(|_| "unset (the game's default)".into()),
    ));
    lines.push(("game folder", paths.game_folder_path.display().to_string()));
    lines.push((
        "recording",
        format!(
            "since {}, {} frames, {} seconds, {} events kept",
            recorder.started_at.format("%H:%M:%S"),
            recorder.frames.len(),
            recorder.seconds.len(),
            recorder.events.len()
        ),
    ));
    lines
}

/// Writes a report from the recording: copied here, put in words and written on a thread of
/// its own. On exit, at once.
#[allow(clippy::too_many_arguments)]
fn write_report(
    event: On<WriteReport>,
    recorder: Option<ResMut<Recorder>>,
    mut writing: ResMut<Writing>,
    adapter: Option<Res<RenderAdapterInfo>>,
    window: Query<&Window, With<PrimaryWindow>>,
    monitor: Query<&Monitor, With<PrimaryMonitor>>,
    settings: Settings,
    origin: Option<Res<SessionOrigin>>,
    paths: Res<GameFolderPaths>,
) {
    let Some(mut recorder) = recorder else {
        return;
    };
    // recording for telemetry only
    if !reports(&settings.graphics) {
        return;
    }
    let reason = event.event().0;
    let refresh_hz = refresh_hz(&monitor);
    let recording = snapshot(
        &recorder,
        reason,
        header(
            &recorder,
            adapter.as_deref(),
            window.single().ok(),
            refresh_hz,
            settings.words(),
            origin.as_deref(),
            &paths,
        ),
        refresh_hz,
    );
    recorder.dirty = false;
    let t = recorder.t(Instant::now());
    recorder.push_event(t, EventKind::Report(reason.into()));
    let folder = paths.game_folder_path.join(REPORTS_FOLDER);
    writing
        .0
        .push(std::thread::spawn(move || write_file(&folder, &recording)));
}

fn snapshot(
    recorder: &Recorder,
    reason: &str,
    header: Vec<(&'static str, String)>,
    refresh_hz: Option<f32>,
) -> report::Recording {
    let now = Instant::now();
    let from = now
        .checked_sub(web_time::Duration::from_secs_f32(recorder::WINDOW_SECS))
        .unwrap_or(recorder.origin);
    let (pending_ticks, pending_loops) = crate::local_server::pending_slow_samples();
    report::Recording {
        written_at: chrono::Local::now(),
        started_at: recorder.started_at,
        origin: recorder.origin,
        now: recorder.t(now),
        render_traces: render_trace::snapshot(recorder.origin, from),
        pending_ticks,
        pending_loops,
        reason: reason.into(),
        header,
        refresh_hz,
        gpu_timing: timing::gpu_timing(),
        debug_build: cfg!(debug_assertions),
        frames: recorder.frames.iter().copied().collect(),
        seconds: recorder.seconds.iter().cloned().collect(),
        events: recorder.events.iter().cloned().collect(),
        names: recorder.names.list.clone(),
        places: recorder.places.clone(),
        log: log::snapshot(recorder.origin.max(from)),
    }
}

/// Says in a toast where each report finished writing went.
fn tell_written_reports(mut writing: ResMut<Writing>, mut commands: Commands) {
    if writing.0.is_empty() || !writing.0.iter().any(|h| h.is_finished()) {
        return;
    }
    let (done, pending): (Vec<_>, Vec<_>) = writing.0.drain(..).partition(|h| h.is_finished());
    writing.0 = pending;
    for handle in done {
        match handle.join() {
            Ok(Ok(path)) => {
                info!("Performance report written to {}", path.display());
                let text = trf("perf_report.written", &[("path", &path.display())]);
                show_toast(&mut commands, &text, ToastKind::Info);
            }
            Ok(Err(error)) => {
                error!("The performance report could not be written: {error}");
                let text = trf("perf_report.failed", &[("error", &error)]);
                show_toast(&mut commands, &text, ToastKind::Error);
            }
            Err(_) => {
                error!("The performance report's thread panicked");
            }
        }
    }
}

/// On exit: a report of what was played since the last one, and the reports being written
/// finished before the process ends.
fn write_on_exit(world: &mut World) {
    let dirty = world.get_resource::<Recorder>().is_some_and(|r| r.dirty)
        && world
            .get_resource::<GraphicsSettings>()
            .is_some_and(reports);
    if dirty {
        world.trigger(WriteReport("the game quit"));
    }
    let handles = std::mem::take(&mut world.resource_mut::<Writing>().0);
    for handle in handles {
        match handle.join() {
            Ok(Ok(path)) => info!("Performance report written to {}", path.display()),
            Ok(Err(error)) => error!("The performance report could not be written: {error}"),
            Err(_) => error!("The performance report's thread panicked"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn a_recording_begun_late_does_not_count_the_meshes_made_before_it() {
        const BEFORE: usize = 1_000_000;
        MESHES_STARTED.fetch_add(BEFORE, Ordering::Relaxed);
        MESHES_SHOWN.fetch_add(BEFORE, Ordering::Relaxed);
        let mut world = World::new();
        world.insert_resource(State::new(GameState::Game));
        world.insert_resource(GraphicsSettings {
            perf_data: true,
            ..default()
        });
        world.run_system_once(switch_recording).unwrap();
        world.resource_mut::<Recorder>().second_started -= web_time::Duration::from_secs(2);
        world.run_system_once(sample_second).unwrap();
        let second = &world.resource::<Recorder>().seconds[0];
        // other tests of the same process may make some meanwhile
        assert!((second.meshes_started as usize) < BEFORE);
        assert!((second.meshes_shown as usize) < BEFORE);
    }
}
