//! What the client does when the system sends it to the background, as Android does when the
//! player goes to another app: a phone may then kill the game without a word. The world is saved
//! (that of a solo game: a server saves only for its owner), and the sound stops until the game
//! comes back. Bevy runs one last update as the app is suspended (`AppLifecycle::Suspended`), in
//! which the request leaves.
//!
//! A phone may also lose its GPU while the game runs (its driver restarted, its memory taken back
//! by the system). Nothing is drawn any more, so the game closes and says so, once it is in front
//! of the player.

use bevy::audio::AudioSinkPlayback;
use bevy::prelude::*;
use bevy::render::error_handler::{ErrorType, RenderErrorHandler, RenderErrorPolicy};
use bevy::render::renderer::RenderDevice;
use bevy::render::settings::WgpuLimits;
use bevy::window::AppLifecycle;
use bevy_renet::RenetClient;
use rc_audio::voices::MixMaster;

use crate::network::SendGameMessageExtension;
use crate::state::GameState;

pub fn lifecycle_plugin(app: &mut App) {
    app.add_systems(Update, (follow_the_lifecycle, close_without_a_gpu));
    if crate::platform::IS_ANDROID {
        app.add_systems(PreStartup, refuse_a_gpu_that_holds_nothing);
    }
}

/// Some drivers of Android announce a Vulkan they do not fill in: their GPU is found, and takes no
/// buffer. Nothing would ever be drawn: the game ends as without a GPU, by the panic whose words
/// `crates/android` tells the player from.
fn refuse_a_gpu_that_holds_nothing(device: Option<Res<RenderDevice>>) {
    if device.is_some_and(|device| holds_nothing(&device.limits())) {
        panic!("Unable to find a GPU that can draw the game: this one holds no buffer or texture");
    }
}

fn holds_nothing(limits: &WgpuLimits) -> bool {
    limits.max_buffer_size == 0 || limits.max_texture_dimension_2d == 0
}

/// The GPU stopped answering, for this reason: nothing can be drawn until the game starts again.
#[derive(Resource)]
struct GpuLost(String);

/// What a phone does of an error of the renderer. What its GPU refuses, a pipeline or a picture,
/// is left out: phones vary more than the game is tried on, and Bevy has logged it. A lost GPU
/// draws nothing any more: the game closes (`close_without_a_gpu`).
#[cfg_attr(
    not(any(target_os = "android", target_os = "ios")),
    allow(dead_code, reason = "the desktop closes at any error, a page at none")
)]
pub fn render_error_handler() -> RenderErrorHandler {
    RenderErrorHandler(|error, main_world, _| {
        if !matches!(error.ty, ErrorType::DeviceLost) {
            return RenderErrorPolicy::Ignore;
        }
        // asked again at each frame until the game is gone
        if !main_world.contains_resource::<GpuLost>() {
            main_world.insert_resource(GpuLost(error.description.clone()));
        }
        RenderErrorPolicy::StopRendering
    })
}

/// Closes the game that lost its GPU, as an exit does: the world is saved on the way out. Not in
/// the background, where the player would find the game gone without a word: once it is back.
fn close_without_a_gpu(
    lost: Option<Res<GpuLost>>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut background: Local<bool>,
    mut closed: Local<bool>,
    mut exit: MessageWriter<AppExit>,
    #[cfg(target_os = "ios")] _main_thread: bevy::ecs::system::NonSendMarker,
) {
    if let Some(now) = lifecycle.read().last() {
        *background = matches!(now, AppLifecycle::WillSuspend | AppLifecycle::Suspended);
    }
    let Some(lost) = lost.filter(|_| !*background && !*closed) else {
        return;
    };
    *closed = true;
    let reason = format!("the renderer failed: DeviceLost: {}", lost.0);
    error!("Quitting: {reason}");
    #[cfg(not(target_arch = "wasm32"))]
    crate::perf_report::telemetry::run::ends(
        rustcraft_protocol::telemetry::Outcome::Error,
        &reason,
    );
    // Android's activity tells the player once the app has exited (`crates/android`)
    #[cfg(target_os = "ios")]
    crate::platform::alert::close_with(
        crate::i18n::tr("renderer.stopped"),
        crate::i18n::tr("home.quit"),
    );
    exit.write(AppExit::error());
}

/// Whether the game is in the background, and what it did as it went there.
#[derive(Default)]
struct Background {
    /// The world was asked to save since the app was last running.
    saved: bool,
    /// The mix was playing, and was paused.
    muted: bool,
}

fn follow_the_lifecycle(
    mut lifecycle: MessageReader<AppLifecycle>,
    mut client: Option<ResMut<RenetClient>>,
    state: Res<State<GameState>>,
    mut mix: Query<&mut AudioSink, With<MixMaster>>,
    mut background: Local<Background>,
) {
    for event in lifecycle.read() {
        match event {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => {
                if !background.saved && *state.get() == GameState::Game {
                    if let Some(client) = client.as_mut().filter(|c| c.is_connected()) {
                        client.send_game_message(
                            shared::messages::ClientToServerMessage::SaveWorldRequest,
                        );
                        background.saved = true;
                    }
                }
                for sink in &mut mix {
                    if !sink.is_paused() {
                        sink.pause();
                        background.muted = true;
                    }
                }
            }
            AppLifecycle::WillResume | AppLifecycle::Running => {
                background.saved = false;
                if std::mem::take(&mut background.muted) {
                    for sink in &mut mix {
                        sink.play();
                    }
                }
            }
            AppLifecycle::Idle => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::error_handler::RenderError;

    fn game() -> App {
        let mut app = App::new();
        app.add_message::<AppLifecycle>()
            .add_systems(Update, close_without_a_gpu);
        app
    }

    /// The renderer of `app` meets an error of this type.
    fn fail(app: &mut App, ty: ErrorType) -> RenderErrorPolicy {
        let error = RenderError {
            ty,
            description: "a test".into(),
            source: None,
        };
        (render_error_handler().0)(&error, app.world_mut(), &mut World::new())
    }

    #[test]
    fn what_a_phone_refuses_to_draw_does_not_close_the_game() {
        for ty in [
            ErrorType::Validation,
            ErrorType::Internal,
            ErrorType::OutOfMemory,
        ] {
            let mut app = game();
            assert!(matches!(fail(&mut app, ty), RenderErrorPolicy::Ignore));
            app.update();
            assert!(app.should_exit().is_none());
        }
    }

    #[test]
    #[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
    fn a_refusal_before_the_first_frame_does_not_leave_the_renderer_unprepared() {
        use bevy::app::PluginsState;
        use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
        use bevy::render::render_resource::{BufferDescriptor, BufferUsages};
        use bevy::render::renderer::RenderDevice;
        use bevy::render::settings::{InstanceFlags, RenderCreation, WgpuSettings};
        use bevy::render::{RenderApp, RenderPlugin, RenderStartup};

        #[derive(Resource)]
        struct Prepared;

        let mut app = App::new();
        app.insert_resource(render_error_handler());
        let creating_the_renderer = crate::ui::golden::RENDERER_CREATION
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        app.add_plugins(
            DefaultPlugins
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                        force_fallback_adapter: true,
                        instance_flags: InstanceFlags::empty(),
                        ..default()
                    })),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: bevy::window::ExitCondition::DontExit,
                    ..default()
                })
                .disable::<bevy::winit::WinitPlugin>()
                .disable::<bevy::audio::AudioPlugin>()
                .disable::<bevy::gilrs::GilrsPlugin>()
                .disable::<bevy::log::LogPlugin>()
                .disable::<PipelinedRenderingPlugin>(),
        );
        drop(creating_the_renderer);
        app.sub_app_mut(RenderApp)
            .add_systems(RenderStartup, |mut commands: Commands| {
                commands.insert_resource(Prepared);
            });
        while app.plugins_state() == PluginsState::Adding {
            std::thread::yield_now();
        }
        app.finish();
        app.cleanup();
        let device = app.world().resource::<RenderDevice>();
        // more than it can hold
        let _ = device.create_buffer(&BufferDescriptor {
            label: None,
            size: device.limits().max_buffer_size + 4,
            usage: BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        app.update();
        app.update();
        assert!(app
            .sub_app(RenderApp)
            .world()
            .contains_resource::<Prepared>());
    }

    #[test]
    fn a_gpu_that_holds_nothing_is_told_from_the_others() {
        assert!(!holds_nothing(&WgpuLimits::downlevel_defaults()));
        for limits in [
            WgpuLimits {
                max_buffer_size: 0,
                ..default()
            },
            WgpuLimits {
                max_texture_dimension_2d: 0,
                ..default()
            },
        ] {
            assert!(holds_nothing(&limits));
        }
    }

    #[test]
    fn a_lost_gpu_closes_the_game_on_an_error() {
        let mut app = game();
        app.update();
        let policy = fail(&mut app, ErrorType::DeviceLost);
        assert!(matches!(policy, RenderErrorPolicy::StopRendering));
        app.update();
        assert!(app.should_exit().is_some_and(|exit| exit.is_error()));
    }

    #[test]
    fn a_gpu_lost_in_the_background_closes_the_game_only_once_it_is_back() {
        for suspended_first in [true, false] {
            let mut app = game();
            if suspended_first {
                app.world_mut().write_message(AppLifecycle::Suspended);
                app.update();
                fail(&mut app, ErrorType::DeviceLost);
            } else {
                fail(&mut app, ErrorType::DeviceLost);
                app.world_mut().write_message(AppLifecycle::WillSuspend);
            }
            app.update();
            app.update();
            assert!(app.should_exit().is_none());
            app.world_mut().write_message(AppLifecycle::Running);
            app.update();
            assert!(app.should_exit().is_some());
        }
    }
}
