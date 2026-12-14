//! Performance telemetry: with Video → "Performance data" on, the report's recorder runs, and
//! each minute of a stay in a world (a session, from loading it to leaving it) goes to the hub
//! as a batch: the seconds in short, the minute's times of the systems, zones and passes, and
//! the events (hitches and what made them, states, settings, the window, the log's warnings and
//! errors).
//!
//! On the main thread the session only copies what the recorder added (`batch::Session`, a
//! few microseconds a frame). A thread of its own serialises and compresses each batch into the
//! spool (`spool`), another sends the spool (`send`); neither ever holds a frame back, and a hub
//! that is down only makes them wait. Off, or while the bench probe runs, nothing is recorded
//! for it, and the spool waits for the setting to be on again. "Erase my sent data" asks the hub
//! to forget the installation, then forgets the spool and the installation's key.
//!
//! When the game struggles (a frame over 250 ms, 30 s under 30 FPS) the whole report of the
//! moment goes too, as a snapshot (`snapshot`), and the report of every stay when it ends; a
//! panic spools the session's last batch before the game dies (`install_panic_hook`).
//!
//! `run` keeps what the report of a crash tells, and `consent` whether the player agreed. The
//! whole of it: `docs/reference/architecture/telemetry.md`.

pub mod consent;
#[cfg(not(target_arch = "wasm32"))]
pub mod run;
pub mod send;

use rc_perf::telemetry::mirror;
pub use rc_perf::telemetry::{batch, snapshot};
use rc_telemetry::spool::{Item, Spool};
pub use rc_telemetry::FOLDER;
use rc_telemetry::{hub, hub::HubLink, scrub};

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, Once, Weak};
use std::thread::JoinHandle;
use web_time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::{Monitor, PrimaryMonitor, PrimaryWindow};
use rustcraft_protocol::telemetry::{gzip, ClientBatch, EventKind, SessionHeader, SessionKind};
use shared::GameFolderPaths;
use uuid::Uuid;

use super::recorder::Recorder;
use super::{info, report, settings_words};
use crate::account::{Account, HubUrl};
use crate::camera::ViewSettings;
use crate::i18n::{tr, trf};
use crate::network::friends::FriendBridge;
use crate::network::session::SessionOrigin;
use crate::network::status::InFlight;
use crate::state::GameState;
use crate::ui::assets::FONT_PATH;
use crate::ui::widgets::toast::{show_toast, ToastKind};
use crate::world::clouds::mesh::CloudStyle;
use crate::world::rendering::render_distance::ServerRenderDistanceLimit;
use crate::world::{BiomeBlend, GraphicsSettings, RenderDistance};
use send::ToSend;

/// The first batch of a session goes this soon: the hub knows of a stay that a crash cuts short.
const FIRST_BATCH: Duration = Duration::from_secs(10);
/// A stay shorter than this leaves no report of its own.
pub const SHORTEST_REPORTED: f32 = 10.;
/// The reason of the snapshot of a stay that ends, beside those of `snapshot::Triggers`.
const END: &str = "end";

/// How often a batch goes, and how fast the sender may go: quicker in tests.
#[derive(Resource, Clone, Copy, Debug)]
pub struct TelemetryConfig {
    pub batch_every: Duration,
    pub limits: send::Limits,
    pub snapshots: snapshot::Caps,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            batch_every: Duration::from_secs(60),
            limits: send::Limits::default(),
            snapshots: snapshot::Caps::default(),
        }
    }
}

/// The session under way, and when its last batch went.
struct Live {
    session: batch::Session,
    last_batch: Instant,
    /// How long after the last batch the next one goes, when sooner than the others.
    sooner: Duration,
    /// The log's lines from this moment on are the next batch's.
    log_since: Instant,
    triggers: snapshot::Triggers,
}

/// The session of an app, shared with its threads.
type Shared = Arc<Mutex<Option<Live>>>;

/// What the spooling thread is given. The main thread only moves or copies what it must read
/// there (the recorder, the ECS); the thread does the rest.
enum ToSpool {
    /// What the recorder added, for the thread's copy of it (`mirror`).
    Feed(Box<mirror::Feed>),
    /// A batch to name, to complete with the log's warnings and errors written from `since` to
    /// `until`, and to spool.
    Batch {
        taken: Box<batch::Taken>,
        since: Instant,
        until: Instant,
    },
    /// A snapshot to make from the copy of the recorder.
    Snapshot(Box<SnapshotAsked>),
    Stop,
}

/// A snapshot asked for, with what the main thread read for its header.
struct SnapshotAsked {
    reason: &'static str,
    item: Item,
    parts: HeaderParts,
}

/// The threads of telemetry, made when it is first turned on.
#[derive(Resource)]
struct Threads {
    live: Shared,
    spool: Sender<ToSpool>,
    send: Sender<ToSend>,
    spooler: Option<JoinHandle<()>>,
    /// What the copy of the recorder was given already.
    follower: mirror::Follower,
    /// The snapshots taken today, as the spooling thread read them from `snapshots.ron` when
    /// it began, and those taken since.
    taken_today: Arc<AtomicU32>,
}

impl Threads {
    /// Hands the copy of the recorder what the recorder added.
    fn feed(&mut self, recorder: &Recorder) {
        let feed = self.follower.take(recorder);
        let _ = self.spool.send(ToSpool::Feed(Box::new(feed)));
    }
}

/// A request to erase the data sent, under way.
#[derive(Resource)]
struct Erasing(InFlight<Result<(), String>>);

/// Whether telemetry records and sends: on in the settings, and the bench probe not running,
/// which drains the same clocks. `RUSTCRAFT_PERF_REPORT` alone sends nothing.
pub fn active(graphics: &GraphicsSettings) -> bool {
    graphics.perf_data && !super::probe_runs()
}

pub fn plugin(app: &mut App) {
    consent::plugin(app);
    #[cfg(not(target_arch = "wasm32"))]
    run::plugin(app);
    app.init_resource::<TelemetryConfig>()
        .add_systems(
            PreUpdate,
            switch.run_if(resource_changed::<GraphicsSettings>),
        )
        .add_systems(
            Update,
            (
                tell_hub.run_if(
                    resource_exists::<Threads>
                        .and_then(resource_changed::<Account>.or_else(resource_changed::<HubUrl>)),
                ),
                tell_erased.run_if(resource_exists::<Erasing>),
            ),
        )
        .add_systems(
            Last,
            follow_session
                .after(super::sample_second)
                .run_if(resource_exists::<Recorder>.and_then(resource_exists::<Threads>)),
        )
        .add_systems(
            Last,
            end_on_exit
                .run_if(on_message::<AppExit>)
                .after(bevy::window::ExitSystems),
        );
}

fn hub_link(hub: &HubUrl, account: &Account) -> HubLink {
    let bearer = match account {
        Account::LoggedIn(file) if account.other_hub(&hub.0).is_none() => {
            Some(file.session.clone())
        }
        _ => None,
    };
    HubLink {
        url: hub.0.clone(),
        bearer,
    }
}

/// Starts the threads when telemetry is first on, and tells the sender whether it is. Off, the
/// session under way ends without a word: nothing more is sent.
fn switch(
    graphics: Res<GraphicsSettings>,
    threads: Option<ResMut<Threads>>,
    (paths, hub, account): (
        Res<GameFolderPaths>,
        Option<Res<HubUrl>>,
        Option<Res<Account>>,
    ),
    config: Res<TelemetryConfig>,
    mut commands: Commands,
) {
    let on = active(&graphics);
    match threads {
        Some(mut threads) => {
            if !on {
                threads.live.lock().unwrap().take();
                // followed again from the moment it is back on
                threads.follower = mirror::Follower::default();
            }
            let _ = threads.send.send(ToSend::Enable(on));
        }
        None if on => {
            info!("Telemetry is on: the game sends its measures to the hub");
            let link = hub
                .as_deref()
                .zip(account.as_deref())
                .map(|(hub, account)| hub_link(hub, account));
            commands.insert_resource(start_threads(&paths.game_folder_path, link, config.limits));
            // the machine is read once, off the main thread, before a session asks for it
            info::warm();
        }
        None => {}
    }
}

fn start_threads(game_folder: &Path, link: Option<HubLink>, limits: send::Limits) -> Threads {
    let folder = game_folder.join(FOLDER);
    let live = Shared::default();
    install_panic_hook();
    *PANIC_TARGET.lock().unwrap_or_else(|e| e.into_inner()) = Some(PanicTarget {
        live: Arc::downgrade(&live),
        spool: Spool::new(folder.join("spool")),
        private: scrub::private(game_folder),
    });
    let (send, commands) = channel();
    let sender_folder = folder.clone();
    let spawned = std::thread::Builder::new()
        .name("telemetry send".into())
        .spawn(move || send::run(commands, sender_folder, link, true, limits));
    if let Err(error) = spawned {
        warn!("Telemetry: cannot start its thread: {error}");
    }
    let (spool, batches) = channel::<ToSpool>();
    let wake = send.clone();
    let spool_dir = Spool::new(folder.join("spool"));
    let private = scrub::private(game_folder);
    let taken_today = Arc::new(AtomicU32::new(0));
    let taken = taken_today.clone();
    let spooler = std::thread::Builder::new()
        .name("telemetry spool".into())
        .spawn(move || {
            taken.fetch_add(
                snapshot::taken_on(&folder, &snapshot::today()),
                Ordering::Relaxed,
            );
            let mut copy: Option<Recorder> = None;
            for message in batches {
                match message {
                    ToSpool::Feed(feed) => mirror::apply(&mut copy, *feed),
                    ToSpool::Batch {
                        taken,
                        since,
                        until,
                    } => {
                        let batch = finish_batch(*taken, copy.as_ref(), since, until, &private);
                        spool_batch(&spool_dir, &batch);
                        let _ = wake.send(ToSend::Wake);
                    }
                    ToSpool::Snapshot(asked) => {
                        let Some(copy) = &copy else {
                            continue;
                        };
                        let SnapshotAsked {
                            reason,
                            item,
                            parts,
                        } = *asked;
                        let (lines, refresh_hz, kind) = parts.lines(copy);
                        let mut recording = super::snapshot(copy, reason, lines, refresh_hz);
                        anonymise(&mut recording, &kind);
                        let json =
                            scrub::scrub_json(&report::json(&recording).to_string(), &private);
                        snapshot::spool_snapshot(&spool_dir, &item, &json);
                        if reason != END {
                            snapshot::count_one(&folder, &snapshot::today());
                        }
                        let _ = wake.send(ToSend::Wake);
                    }
                    ToSpool::Stop => return,
                }
            }
        })
        .map_err(|error| warn!("Telemetry: cannot start its thread: {error}"))
        .ok();
    Threads {
        live,
        spool,
        send,
        spooler,
        follower: mirror::Follower::default(),
        taken_today,
    }
}

/// Writes `batch` compressed into the spool.
fn spool_batch(spool: &Spool, batch: &ClientBatch) {
    let written = serde_json::to_vec(batch)
        .map_err(|e| e.to_string())
        .and_then(|json| {
            spool
                .push(&Item::Batch, &gzip(&json))
                .map_err(|e| e.to_string())
        });
    if let Err(error) = written {
        warn!("Telemetry: a batch could not be spooled: {error}");
    }
}

fn tell_hub(threads: Res<Threads>, hub: Option<Res<HubUrl>>, account: Option<Res<Account>>) {
    if let (Some(hub), Some(account)) = (hub, account) {
        let _ = threads.send.send(ToSend::Hub(hub_link(&hub, &account)));
    }
}

/// What the header of a session is made of.
#[derive(SystemParam)]
struct HeaderParams<'w, 's> {
    adapter: Option<Res<'w, RenderAdapterInfo>>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    monitor: Query<'w, 's, &'static Monitor, With<PrimaryMonitor>>,
    distance: Res<'w, RenderDistance>,
    limit: Option<Res<'w, ServerRenderDistanceLimit>>,
    clouds: Res<'w, CloudStyle>,
    blend: Res<'w, BiomeBlend>,
    view: Res<'w, ViewSettings>,
    origin: Option<Res<'w, SessionOrigin>>,
    friend: Option<Res<'w, FriendBridge>>,
}

impl HeaderParams<'_, '_> {
    fn header(&self, graphics: &GraphicsSettings) -> SessionHeader {
        let refresh_hz = self
            .monitor
            .single()
            .ok()
            .and_then(|m| m.refresh_rate_millihertz)
            .map(|mhz| mhz as f32 / 1000.);
        let settings = settings_words(
            graphics,
            &self.distance,
            self.limit.as_deref(),
            *self.clouds,
            &self.blend,
            &self.view,
        )
        .into_iter()
        .map(|(name, value)| (name.replace(' ', "_").replace('\'', ""), value))
        .collect();
        let (kind, realm) = session_kind(self.origin.as_deref(), self.friend.is_some());
        let port = official_port(self.origin.as_deref());
        SessionHeader {
            build: info::build_info(),
            machine: info::machine(
                self.adapter.as_deref(),
                self.window.single().ok(),
                refresh_hz,
            ),
            kind,
            realm,
            game: None,
            port,
            settings,
        }
    }
}

impl HeaderParams<'_, '_> {
    /// What a report's header needs from the ECS, copied: the spooling thread writes it.
    fn parts(&self, graphics: &GraphicsSettings, paths: &GameFolderPaths) -> HeaderParts {
        let (kind, _) = session_kind(self.origin.as_deref(), self.friend.is_some());
        HeaderParts {
            adapter: self.adapter.as_deref().cloned(),
            window: self.window.single().ok().cloned(),
            refresh_hz: self
                .monitor
                .single()
                .ok()
                .and_then(|m| m.refresh_rate_millihertz)
                .map(|mhz| mhz as f32 / 1000.),
            settings: settings_words(
                graphics,
                &self.distance,
                self.limit.as_deref(),
                *self.clouds,
                &self.blend,
                &self.view,
            ),
            origin: self.origin.as_deref().cloned(),
            paths: paths.clone(),
            kind: format!("{kind:?}").to_lowercase(),
        }
    }
}

/// What a report's header is written from, read on the main thread.
struct HeaderParts {
    adapter: Option<RenderAdapterInfo>,
    window: Option<Window>,
    refresh_hz: Option<f32>,
    settings: Vec<(&'static str, String)>,
    origin: Option<SessionOrigin>,
    paths: GameFolderPaths,
    /// The kind of session, in a word.
    kind: String,
}

impl HeaderParts {
    /// The lines of a report's header on `recorder`, without what says who the player is: the
    /// game folder, the name of the world or of the server and its address. With the refresh
    /// rate of the screen and the kind of session.
    fn lines(self, recorder: &Recorder) -> (Vec<(&'static str, String)>, Option<f32>, String) {
        let mut lines = super::header(
            recorder,
            self.adapter.as_ref(),
            self.window.as_ref(),
            self.refresh_hz,
            self.settings,
            self.origin.as_ref(),
            &self.paths,
        );
        lines.retain(|(name, _)| *name != "game folder");
        for (name, value) in &mut lines {
            if *name == "session" {
                value.clone_from(&self.kind);
            }
        }
        (lines, self.refresh_hz, self.kind)
    }
}

/// A report without what names the world or the server: its sessions say their kind alone,
/// and the log keeps its warnings and errors only (its other lines name worlds and servers).
fn anonymise(recording: &mut report::Recording, kind: &str) {
    use super::recorder::EventKind as Recorded;
    for event in &mut recording.events {
        if let Recorded::State(text) = &mut event.kind {
            if text.starts_with(batch::SESSION_STATE) {
                *text = format!("{}{kind}", batch::SESSION_STATE);
            }
        }
    }
    recording.log.infos.clear();
}

/// Where the world of a session runs, and the realm of the hub it is, if one.
fn session_kind(origin: Option<&SessionOrigin>, friend: bool) -> (SessionKind, Option<Uuid>) {
    match origin {
        None | Some(SessionOrigin::World { .. }) => (SessionKind::Solo, None),
        Some(SessionOrigin::Server { realm, network, .. }) => {
            let kind = if network.is_some() {
                SessionKind::Official
            } else if realm.is_some() {
                SessionKind::Realm
            } else if friend {
                SessionKind::Friend
            } else {
                SessionKind::Direct
            };
            (kind, *realm)
        }
    }
}

/// The port of the server of the official network the session is on, by which the hub finds
/// its realm: the game knows only its address.
fn official_port(origin: Option<&SessionOrigin>) -> Option<u16> {
    match origin {
        Some(SessionOrigin::Server {
            address,
            network: Some(_),
            ..
        }) => Some(address.port()),
        _ => None,
    }
}

/// Begins a session when the game enters a world, takes what the recorder adds at each frame,
/// hands a batch to the spool each `batch_every`, and the last one when the player leaves. Each
/// second, hands the spooling thread what the recorder added, for the snapshots. Only what must
/// read the recorder or the ECS is done here, in copies of what is new: the batches are named,
/// the snapshots made and both written on the spooling thread.
fn follow_session(
    recorder: Res<Recorder>,
    state: Res<State<GameState>>,
    graphics: Res<GraphicsSettings>,
    config: Res<TelemetryConfig>,
    mut threads: ResMut<Threads>,
    paths: Res<GameFolderPaths>,
    header: HeaderParams,
) {
    if !active(&graphics) {
        return;
    }
    shared::perf_scope!("report.telemetry");
    let threads = &mut *threads;
    if threads.follower.due(&recorder) {
        threads.feed(&recorder);
    }
    let in_world = *state.get() != GameState::Menu;
    let live = threads.live.clone();
    let mut live = live.lock().unwrap();
    let now = Instant::now();
    match (in_world, live.as_mut()) {
        (true, None) => {
            let started_at_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as i64);
            let session = batch::Session::new(
                Uuid::new_v4(),
                &recorder,
                recorder.t(now),
                started_at_ms,
                header.header(&graphics),
            );
            tell_run(Some(session.id));
            *live = Some(Live {
                session,
                last_batch: now,
                sooner: FIRST_BATCH,
                log_since: now,
                triggers: snapshot::Triggers::new(config.snapshots),
            });
        }
        (true, Some(current)) => {
            let fresh = current.session.pull(&recorder);
            let (seconds, events) = current.session.fresh(fresh);
            let today = threads.taken_today.load(Ordering::Relaxed);
            if let Some((reason, t)) = current.triggers.check(seconds, events, today) {
                threads.taken_today.fetch_add(1, Ordering::Relaxed);
                current.session.push_at(
                    t,
                    EventKind::Snapshot {
                        reason: reason.into(),
                    },
                );
                let parts = header.parts(&graphics, &paths);
                send_snapshot(threads, &recorder, (current.session.id, t, reason), parts);
            }
            let every = config.batch_every.min(current.sooner);
            if now.saturating_duration_since(current.last_batch) >= every {
                send_batch(threads, current, &recorder, false);
                current.sooner = Duration::MAX;
            }
        }
        (false, Some(_)) => {
            let ended = live.take().expect("matched");
            end_session(threads, ended, &recorder, header.parts(&graphics, &paths));
        }
        (false, None) => {}
    }
}

/// Tells the run of this process the session under way, for a crash to be read beside it.
fn tell_run(session: Option<Uuid>) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(run) = rc_telemetry::run::current() {
        run.set_session(session);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = session;
}

/// Hands the spooling thread the last batch of a session, and its whole report unless it was
/// very short: every stay in a world sends one.
fn end_session(threads: &mut Threads, mut ended: Live, recorder: &Recorder, parts: HeaderParts) {
    ended.session.pull(recorder);
    let now = Instant::now();
    let t = ended.session.time(recorder.t(now));
    let id = ended.session.id;
    if t >= SHORTEST_REPORTED {
        let reason = END.into();
        (ended.session).push_at(t, EventKind::Snapshot { reason });
        send_snapshot(threads, recorder, (id, t, END), parts);
    }
    send_batch(threads, &mut ended, recorder, true);
    tell_run(None);
}

/// Asks the spooling thread for the report of now: of the session `id`, at its second `t`, for
/// `reason`.
fn send_snapshot(
    threads: &mut Threads,
    recorder: &Recorder,
    (session, t, reason): (Uuid, f32, &'static str),
    parts: HeaderParts,
) {
    // the copy has every frame up to this one
    threads.feed(recorder);
    let item = Item::Snapshot {
        session,
        t,
        reason: reason.into(),
    };
    let asked = SnapshotAsked {
        reason,
        item,
        parts,
    };
    let _ = threads.spool.send(ToSpool::Snapshot(Box::new(asked)));
}

/// Hands the spooling thread the batch of `live` now: what it took, moved, to be named there
/// and completed with the log's warnings and errors since the last.
fn send_batch(threads: &mut Threads, live: &mut Live, recorder: &Recorder, ended: bool) {
    let now = Instant::now();
    // the copy knows every name the batch holds
    threads.feed(recorder);
    let taken = live.session.take(ended);
    let _ = threads.spool.send(ToSpool::Batch {
        taken: Box::new(taken),
        since: live.log_since,
        until: now,
    });
    live.log_since = now;
    live.last_batch = now;
}

/// On the spooling thread: the batch `taken`, named after the copy of the recorder, with the
/// log's warnings and errors written from `since` to `until` (50 at most), their paths scrubbed.
fn finish_batch(
    mut taken: batch::Taken,
    copy: Option<&Recorder>,
    since: Instant,
    until: Instant,
    private: &scrub::Private,
) -> ClientBatch {
    let log = super::log::snapshot(since);
    let problems = log.problems.iter().filter(|p| p.last < until).take(50);
    for problem in problems {
        taken.push(
            copy.map_or(0., |copy| copy.t(problem.last)),
            EventKind::Log {
                level: problem.level.to_string(),
                target: problem.target.clone(),
                message: scrub::scrub(&problem.message, private),
            },
        );
    }
    match copy {
        Some(copy) => taken.finish(&copy.names.list, &copy.places),
        None => taken.finish(&[], &Default::default()),
    }
}

/// Where a panic spools the last batch of the session under way: the app that last turned
/// telemetry on.
struct PanicTarget {
    live: Weak<Mutex<Option<Live>>>,
    spool: Spool,
    private: scrub::Private,
}

static PANIC_TARGET: Mutex<Option<PanicTarget>> = Mutex::new(None);

/// Puts a hook before the panic hook in place: the session under way ends with the panic, its
/// last batch spooled at once, sent at the next start.
fn install_panic_hook() {
    // a test process runs many apps at once: a test's panic would end another's session
    if cfg!(test) {
        return;
    }
    static INSTALLED: Once = Once::new();
    INSTALLED.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let message = info
                .payload()
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| info.payload().downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "a panic".into());
            let location = info
                .location()
                .map(|l| format!("{}:{}", l.file(), l.line()));
            end_with(message, location);
            previous(info);
        }));
    });
}

/// Ends the session under way with what ends the game, for `reason`, as a panic does.
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
pub fn end_with_panic(reason: String) {
    end_with(reason, None);
}

/// Never blocks: a panic while the session is held lets it be.
fn end_with(message: String, location: Option<String>) {
    if let Ok(target) = PANIC_TARGET.try_lock() {
        if let Some(target) = target.as_ref() {
            spool_panic(target, message, location);
        }
    }
}

/// Ends the session of `target` with a panic, its last batch spooled.
fn spool_panic(target: &PanicTarget, message: String, location: Option<String>) {
    let Some(live) = target.live.upgrade() else {
        return;
    };
    let Ok(mut live) = live.try_lock() else {
        return;
    };
    let Some(mut ended) = live.take() else {
        return;
    };
    let batch = ended
        .session
        .panic_batch(scrub::scrub(&message, &target.private), location);
    if let Ok(json) = serde_json::to_vec(&batch) {
        let _ = target.spool.push(&Item::Batch, &gzip(&json));
    }
}

/// On exit: the last batch and the report of the session under way, spooled before the process
/// ends (the spooling thread only writes files; the sender is left to die, and the watcher of the
/// run sends what waits).
fn end_on_exit(
    recorder: Option<Res<Recorder>>,
    graphics: Res<GraphicsSettings>,
    threads: Option<ResMut<Threads>>,
    (paths, header): (Res<GameFolderPaths>, HeaderParams),
) {
    let Some(mut threads) = threads else {
        return;
    };
    let ended = threads.live.lock().unwrap().take();
    if let (Some(ended), Some(recorder), true) = (ended, recorder, active(&graphics)) {
        end_session(
            &mut threads,
            ended,
            &recorder,
            header.parts(&graphics, &paths),
        );
    }
    let _ = threads.spool.send(ToSpool::Stop);
    if let Some(spooler) = threads.spooler.take() {
        let _ = spooler.join();
    }
}

/// "Erase my sent data": asks the hub to forget this installation, on a thread.
pub fn erase_sent_data(commands: &mut Commands, paths: &GameFolderPaths, hub: &HubUrl) {
    let folder = paths.game_folder_path.join(FOLDER);
    let hub = hub.0.clone();
    commands.insert_resource(Erasing(InFlight::spawn(
        Err("no thread".into()),
        move || hub::erase(&folder, &hub),
    )));
}

/// Says how the erasing went.
fn tell_erased(erasing: Res<Erasing>, assets: Res<AssetServer>, mut commands: Commands) {
    let Some(result) = erasing.0.take() else {
        return;
    };
    commands.remove_resource::<Erasing>();
    let font = assets.load(FONT_PATH);
    match result {
        Ok(()) => {
            info!("Telemetry: the data sent was erased from the hub");
            show_toast(
                &mut commands,
                tr("video.telemetry.erased"),
                ToastKind::Info,
                font,
            );
        }
        Err(error) => {
            warn!("Telemetry: the data sent could not be erased: {error}");
            let text = trf("video.telemetry.erase_failed", &[("error", &error)]);
            show_toast(&mut commands, &text, ToastKind::Error, font);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_says_where_its_world_runs() {
        let server = |realm: Option<Uuid>| SessionOrigin::Server {
            name: "s".into(),
            ip: String::new(),
            address: "127.0.0.1:1".parse().unwrap(),
            realm,
            network: None,
        };
        let world = SessionOrigin::World { name: "w".into() };
        assert_eq!(session_kind(Some(&world), false), (SessionKind::Solo, None));
        assert_eq!(
            session_kind(Some(&server(None)), false),
            (SessionKind::Direct, None)
        );
        assert_eq!(
            session_kind(Some(&server(None)), true),
            (SessionKind::Friend, None)
        );
        let realm = Uuid::from_u128(4);
        assert_eq!(
            session_kind(Some(&server(Some(realm))), false),
            (SessionKind::Realm, Some(realm))
        );
    }

    #[test]
    fn an_official_session_tells_its_server_port_and_no_other_does() {
        use crate::network::session::{Hop, NetworkSession};
        let official = SessionOrigin::Server {
            name: "Rustcraft".into(),
            ip: "play.rustcraft.dev:25004".into(),
            address: "127.0.0.1:25004".parse().unwrap(),
            realm: None,
            network: Some(NetworkSession {
                host: "play.rustcraft.dev".into(),
                lobby: "play.rustcraft.dev:25000".into(),
                hop: Hop::Transferred,
            }),
        };
        assert_eq!(
            session_kind(Some(&official), false),
            (SessionKind::Official, None)
        );
        assert_eq!(official_port(Some(&official)), Some(25004));
        let direct = SessionOrigin::Server {
            name: "s".into(),
            ip: "example.org:4000".into(),
            address: "127.0.0.1:4000".parse().unwrap(),
            realm: None,
            network: None,
        };
        assert_eq!(official_port(Some(&direct)), None);
        assert_eq!(official_port(None), None);
    }

    #[test]
    fn a_panic_spools_the_last_batch_of_the_session() {
        use rustcraft_protocol::telemetry::gunzip_limited;
        let folder = tempfile::tempdir().unwrap();
        let recorder = Recorder::new();
        let header = SessionHeader {
            build: info::build_info(),
            machine: info::machine(None, None, None),
            kind: SessionKind::Solo,
            realm: None,
            game: None,
            port: None,
            settings: Default::default(),
        };
        let session = batch::Session::new(Uuid::from_u128(9), &recorder, 0., 0, header);
        let live: Shared = Arc::new(Mutex::new(Some(Live {
            session,
            last_batch: Instant::now(),
            sooner: FIRST_BATCH,
            log_since: Instant::now(),
            triggers: snapshot::Triggers::new(snapshot::Caps::default()),
        })));
        let target = PanicTarget {
            live: Arc::downgrade(&live),
            spool: Spool::new(folder.path().join("spool")),
            private: vec![("/home/ann".into(), "~")],
        };
        spool_panic(
            &target,
            "cannot open /home/ann/x".into(),
            Some("src/a.rs:3".into()),
        );
        assert!(live.lock().unwrap().is_none(), "the session ended");
        let files = target.spool.files();
        assert_eq!(files.len(), 1);
        let json = gunzip_limited(&std::fs::read(&files[0]).unwrap(), 1 << 20).unwrap();
        let batch: ClientBatch = serde_json::from_slice(&json).unwrap();
        assert!(batch.ended);
        assert_eq!(batch.session, Uuid::from_u128(9));
        assert_eq!(
            batch.events.last().unwrap().kind,
            EventKind::Panic {
                message: "cannot open ~/x".into(),
                location: Some("src/a.rs:3".into()),
            }
        );
        // a second panic finds no session
        spool_panic(&target, "again".into(), None);
        assert_eq!(target.spool.files().len(), 1);
    }
}

/// What telemetry costs the main thread when the recorder holds 5 minutes of play: a session's
/// start, a frame with nothing new, a frame ending a second, a snapshot, a batch. Each stays
/// under `BUDGET_MS`, as the tests build the game (opt-level 1): the work goes to the spooling
/// thread, which the test waits for.
#[cfg(test)]
mod main_thread_cost {
    use super::super::recorder::{Event, EventKind as Rec, Frame, Second, Stats};
    use super::super::systems::Place;
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use std::path::PathBuf;

    const BUDGET_MS: f64 = 5.;

    /// A frame much longer than the others, as the recorder keeps it.
    fn hitch() -> Rec {
        Rec::Hitch {
            frame: 80.,
            main: 70.,
            phases: [0.; 5],
            outside: [0.; 3],
            render: 5.,
            scopes: vec![("client.meshing", 3.); 10],
            main_scopes: vec![("client.meshing", 3.); 10],
            systems: (0..40)
                .map(|j| (format!("client::some::system_{j}"), 2., Place::Update))
                .collect(),
        }
    }

    /// A second of a busy game: 1500 systems, 50 zones, 20 passes, 30 kinds of messages.
    fn second(t: f32, ids: &[u16]) -> Second {
        Second {
            t,
            state: "Game",
            ui: "Closed",
            frame: Stats::of(&mut [16., 17., 40.]),
            systems: ids.iter().map(|&id| (id, 0.1, 60, 0.01)).collect(),
            scopes: ids[..50].iter().map(|&id| (id, 0.1, 6, 0.01)).collect(),
            passes: ids[..20].iter().map(|&id| (id, 0.1, 0.1)).collect(),
            messages: ids[..30].iter().map(|&id| (id, 4)).collect(),
            ..Default::default()
        }
    }

    /// The recorder after 5 minutes at 60 FPS, with as many hitches as it keeps.
    fn full() -> (Recorder, Vec<u16>) {
        let mut r = Recorder::new();
        r.origin = Instant::now() - Duration::from_secs(301);
        for i in 0..18_000 {
            r.keep_frame(Frame {
                t: i as f32 / 60.,
                frame: 16.,
                main: 8.,
                ..Default::default()
            });
        }
        let ids: Vec<u16> = (0..1500)
            .map(|i| r.names.id(&format!("bevy_render::system_number_{i}")))
            .collect();
        for &id in &ids {
            r.places.insert(id, Place::Update);
        }
        for t in 1..=300 {
            r.push_second(second(t as f32, &ids));
        }
        for i in 0..2000 {
            r.events.push_back(Event {
                t: i as f32 * 0.15,
                kind: hitch(),
            });
        }
        r.events_pushed = 2000;
        (r, ids)
    }

    fn ms(app: &mut App) -> f64 {
        let start = Instant::now();
        app.world_mut().run_system_once(follow_session).unwrap();
        start.elapsed().as_secs_f64() * 1e3
    }

    /// The times of: the start, a frame with nothing new, a frame ending a second, a snapshot,
    /// a batch; and the spool once the thread wrote them.
    fn measure(folder: &Path) -> ([f64; 5], Vec<PathBuf>) {
        let (recorder, ids) = full();
        let mut app = App::new();
        app.insert_resource(recorder)
            .insert_resource(State::new(GameState::Game))
            .insert_resource(GraphicsSettings {
                perf_data: true,
                ..Default::default()
            })
            .insert_resource(TelemetryConfig::default())
            .insert_resource(GameFolderPaths {
                game_folder_path: folder.to_path_buf(),
                assets_folder_path: folder.to_path_buf(),
            })
            .insert_resource(RenderDistance::default())
            .insert_resource(CloudStyle::default())
            .insert_resource(BiomeBlend::default())
            .insert_resource(ViewSettings::default())
            .insert_resource(start_threads(folder, None, send::Limits::default()));
        let start = ms(&mut app);
        let steady = ms(&mut app);
        let ends_second = |app: &mut App, kind: Rec| {
            let mut r = app.world_mut().resource_mut::<Recorder>();
            let t = r.t(Instant::now());
            r.keep_frame(Frame {
                t,
                frame: 16.,
                ..Default::default()
            });
            r.push_second(second(t, &ids));
            r.push_event(t, kind);
        };
        ends_second(&mut app, hitch());
        let second = ms(&mut app);
        ends_second(&mut app, Rec::Mark);
        let snapshot = ms(&mut app);
        app.world_mut()
            .resource_mut::<TelemetryConfig>()
            .batch_every = Duration::ZERO;
        let batch = ms(&mut app);
        // the thread did the rest
        let mut threads = app.world_mut().remove_resource::<Threads>().unwrap();
        let _ = threads.spool.send(ToSpool::Stop);
        threads.spooler.take().unwrap().join().unwrap();
        let spooled = Spool::new(folder.join(FOLDER).join("spool")).files();
        ([start, steady, second, snapshot, batch], spooled)
    }

    #[test]
    fn the_main_thread_only_copies_what_is_new() {
        let mut best = [f64::MAX; 5];
        for _ in 0..3 {
            let folder = tempfile::tempdir().unwrap();
            let (times, spooled) = measure(folder.path());
            for (best, time) in best.iter_mut().zip(times) {
                *best = best.min(time);
            }
            let names: Vec<String> = spooled
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect();
            assert_eq!(names.len(), 2, "{names:?}");
            assert!(names.iter().any(|n| n.contains(".snap.")), "{names:?}");
            assert!(names.iter().any(|n| n.ends_with(".batch.gz")), "{names:?}");
        }
        let names = ["start", "steady", "second", "snapshot", "batch"];
        println!(
            "main thread, best of 3 (ms): {:?}",
            names.iter().zip(best).collect::<Vec<_>>()
        );
        for (name, ms) in names.iter().zip(best) {
            assert!(ms < BUDGET_MS, "{name}: {ms:.2} ms");
        }
    }
}
