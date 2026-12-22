//! What the game says of its run as it goes (`rc_telemetry::run`): the lines of its log, what it
//! does, that it is alive, and how it ends, for the report of a crash to tell what the game was
//! doing. The watcher (`rc_telemetry::watcher`) sends it once the game is gone.

use std::fmt::{Debug, Write};
use std::sync::Once;

use bevy::app::AppExit;
use bevy::log::tracing::field::{Field, Visit};
use bevy::log::tracing::{Event, Subscriber};
use bevy::log::tracing_subscriber::{layer::Context, Layer};
use bevy::log::BoxedLayer;
use bevy::prelude::*;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use bevy::render::error_handler::{ErrorType, RenderErrorHandler, RenderErrorPolicy};
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::{Monitor, PrimaryMonitor, PrimaryWindow, WindowCloseRequested};
use rc_telemetry::run::{self, Run};
use rustcraft_protocol::telemetry::Outcome;
use shared::GameFolderPaths;
use web_time::Instant;

use super::super::{info, settings_words, ui_words};
use super::session_kind;
use crate::camera::{CameraController, ViewSettings};
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use crate::i18n::tr;
use crate::network::friends::FriendBridge;
use crate::network::session::SessionOrigin;
use crate::state::GameState;
use crate::ui::hud::UIMode;
use crate::world::clouds::mesh::CloudStyle;
use crate::world::rendering::render_distance::ServerRenderDistanceLimit;
use crate::world::rendering::video_memory::{self, VideoMemory};
use crate::world::{BiomeBlend, GraphicsSettings, RenderDistance};

/// A line of the log is cut beyond this many characters.
const MAX_LINE: usize = 4000;

/// Begins the run of this process, with its watcher, and takes up the runs that ended before
/// without a report. First thing of the game: what fails after it is told.
pub fn start(paths: &GameFolderPaths, hub: &str) {
    let folder = &paths.game_folder_path;
    let Some(run) = run::start(folder, hub, info::build_info()) else {
        return;
    };
    rc_telemetry::watcher::start(run);
    // reading the logs of the last runs takes a while
    let folder = folder.clone();
    std::thread::spawn(move || run::sweep(&folder));
}

/// Says how the run ended, `exit` being what the app returned.
pub fn ended(exit: &AppExit) {
    let Some(run) = run::current() else {
        return;
    };
    match exit {
        AppExit::Success => run.end(Outcome::Quit, "the app exited"),
        AppExit::Error(code) => {
            run.end(Outcome::Error, &format!("the app exited with error {code}"));
        }
    }
}

/// Says why the run ends, before it does.
pub fn ends(outcome: Outcome, reason: &str) {
    if let Some(run) = run::current() {
        run.end(outcome, reason);
    }
}

/// The log layer that keeps every line of the log with the run.
pub fn layer() -> BoxedLayer {
    Box::new(RunLog)
}

struct RunLog;

impl<S: Subscriber> Layer<S> for RunLog {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let Some(run) = run::current() else {
            return;
        };
        struct Line(String);
        impl Visit for Line {
            fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
                let _ = if field.name() == "message" {
                    write!(self.0, " {value:?}")
                } else {
                    write!(self.0, " {}={value:?}", field.name())
                };
            }
        }
        let meta = event.metadata();
        let now = chrono::Utc::now().format("%H:%M:%S%.3f");
        let mut line = Line(format!("{now} {} {}:", meta.level(), meta.target()));
        event.record(&mut line);
        let text = match line.0.char_indices().nth(MAX_LINE) {
            Some((end, _)) => &line.0[..end],
            None => &line.0,
        };
        run.log(text);
        if meta.target() == "bevy_render::error_handler" && text.contains("Out of Memory") {
            static TOLD: Once = Once::new();
            TOLD.call_once(|| video_memory_full(run));
        }
    }
}

/// Why the renderer fails once an allocation did.
const VIDEO_MEMORY_FULL: &str = "the renderer failed: the video memory is full";

/// An allocation on the graphics card failed, as Bevy logs at once, which ends the game: by the
/// handler of the errors of the renderer (`render_error_handler`), or before it by a panic of wgpu
/// on the buffer that is not there. Either way the run and the player know why.
fn video_memory_full(run: &Run) {
    run.end(Outcome::Error, VIDEO_MEMORY_FULL);
    let memory = video_memory::last();
    if let Some(memory) = memory {
        run.tell([("video memory", memory.words())]);
    }
    let (title, text) = video_memory::closed_notice(memory);
    run.explain(&title, &text);
}

/// What the desktop does of an error of the renderer: the game ends, as Bevy has it by default,
/// once the run, the player and the session under way know why. Bevy writes the exit between two frames, and
/// the app may leave before another one could tell it.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn render_error_handler() -> RenderErrorHandler {
    RenderErrorHandler(|error, main_world, _| {
        let reason = match error.ty {
            ErrorType::OutOfMemory => VIDEO_MEMORY_FULL.to_string(),
            _ => format!("the renderer failed: {:?}: {}", error.ty, error.description),
        };
        error!("Quitting: {reason}");
        ends(Outcome::Error, &reason);
        // a full card was told as it was logged (`video_memory_full`)
        if !matches!(error.ty, ErrorType::OutOfMemory) {
            if let Some(run) = run::current() {
                run.explain(tr("renderer.closed.title"), tr("renderer.closed"));
            }
        }
        super::end_with_panic(reason);
        main_world.write_message(AppExit::error());
        RenderErrorPolicy::StopRendering
    })
}

pub fn plugin(app: &mut App) {
    let Some(run) = run::current() else {
        return;
    };
    app.insert_resource(Told {
        run,
        machine: false,
        second: Instant::now(),
        frames: 0,
        words: Vec::new(),
        memory: default(),
    })
    .add_systems(Update, (note_close_requests, note_machine))
    .add_systems(Last, (tell, note_exit));
}

/// What the run was told last.
#[derive(Resource)]
struct Told {
    run: &'static Run,
    machine: bool,
    second: Instant,
    frames: u32,
    words: Vec<(&'static str, String)>,
    memory: info::MemorySampler,
}

fn note_close_requests(mut closes: MessageReader<WindowCloseRequested>) {
    if closes.read().count() > 0 {
        info!("The window was asked to close");
    }
}

/// The app was asked to quit: what is left is to close, which takes it seconds.
fn note_exit(told: Res<Told>, mut exits: MessageReader<AppExit>) {
    if exits.read().any(AppExit::is_success) {
        told.run.closing();
    }
}

/// Tells the machine once its GPU is known, off the main thread: reading it takes a while.
fn note_machine(
    mut told: ResMut<Told>,
    adapter: Option<Res<RenderAdapterInfo>>,
    window: Query<&Window, With<PrimaryWindow>>,
    monitor: Query<&Monitor, With<PrimaryMonitor>>,
) {
    let (false, Some(adapter)) = (told.machine, adapter) else {
        return;
    };
    told.machine = true;
    let (run, adapter, window) = (told.run, adapter.clone(), window.single().ok().cloned());
    let refresh_hz = (monitor.single().ok())
        .and_then(|m| m.refresh_rate_millihertz)
        .map(|mhz| mhz as f32 / 1000.);
    std::thread::spawn(move || {
        run.set_machine(info::machine(Some(&adapter), window.as_ref(), refresh_hz));
    });
}

/// Each frame, that the game is alive; each second, what it does, when that changed.
#[allow(clippy::too_many_arguments)]
fn tell(
    mut told: ResMut<Told>,
    state: Res<State<GameState>>,
    ui: Option<Res<UIMode>>,
    (graphics, distance, limit, clouds, blend, view): (
        Res<GraphicsSettings>,
        Res<RenderDistance>,
        Option<Res<ServerRenderDistanceLimit>>,
        Res<CloudStyle>,
        Res<BiomeBlend>,
        Res<ViewSettings>,
    ),
    (origin, friend): (Option<Res<SessionOrigin>>, Option<Res<FriendBridge>>),
    video_memory: Option<Res<VideoMemory>>,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<&Transform, With<CameraController>>,
) {
    let window = window.single().ok();
    told.run.beat(window.is_some_and(|w| w.focused));
    told.frames += 1;
    let seconds = told.second.elapsed().as_secs_f32();
    if seconds < 1. {
        return;
    }
    let fps = (told.frames as f32 / seconds).round();
    told.second = Instant::now();
    told.frames = 0;

    let mut words = settings_words(
        &graphics,
        &distance,
        limit.as_deref(),
        *clouds,
        &blend,
        &view,
    );
    words.push(("state", format!("{:?}", state.get())));
    words.push(("interface", ui.as_deref().map_or("Closed", ui_words).into()));
    words.push(("fps", format!("{fps}")));
    words.push(("memory", told.memory.words()));
    if let Some(memory) = video_memory {
        words.push(("video memory", memory.words()));
    }
    let session = match origin.as_deref() {
        None => "none".into(),
        origin => format!("{:?}", session_kind(origin, friend.is_some()).0),
    };
    words.push(("session", session));
    if let Some(window) = window {
        let size = window.physical_size();
        let focus = if window.focused { "" } else { ", not focused" };
        let text = format!(
            "{}x{} at {}, {:?}{focus}",
            size.x,
            size.y,
            window.scale_factor(),
            window.mode
        );
        words.push(("window", text));
    }
    if let Ok(camera) = camera.single() {
        let at = camera.translation.round();
        words.push(("camera", format!("{} {} {}", at.x, at.y, at.z)));
    }
    if words != told.words {
        told.run.tell(words.iter().cloned());
        told.words = words;
    }
}
