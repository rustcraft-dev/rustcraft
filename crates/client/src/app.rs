//! The client app, built in one place for the game and for the end-to-end tests.

use bevy::app::{TaskPoolOptions, TaskPoolThreadAssignmentPolicy};
use bevy::prelude::*;
use shared::GameFolderPaths;

use crate::account::DEFAULT_PLAYER_NAME;
use crate::account::{account_plugin, Account, ExplicitPlayerName, HubUrl};
use crate::audio::{self, settings::load_audio_settings};
use crate::camera::load_view_settings;
use crate::game;
use crate::input::keyboard::get_bindings;
use crate::network;
use crate::player::skin::ChosenSkin;
use crate::state::{GameState, PlayerNameSupplied, TexturePath};
use crate::ui::menus::{self, solo::SelectedWorld};
use crate::ui::quit::quit_plugin;
use crate::ui::rebuild::rebuild_plugin;
use crate::ui::settings::load_interface_settings;
use crate::ui::widgets::widgets_plugin;
use crate::world::load_video_settings;
use crate::world::ClientWorldMap;

/// How much the threads of the async compute pool give way to the others (their nice value on
/// Linux): the meshing of a flight keeps them all busy, and the main thread and the render
/// thread, which make each frame, are to run first when they are ready.
#[cfg(target_os = "linux")]
const ASYNC_COMPUTE_NICE: i32 = 4;

/// The stack of the threads that load the assets (the IO pool), in bytes: only what is used of it
/// takes memory. While a model of several textures waits for them, its thread begins the next
/// model of the queue on top of it, and so on: the models of the mobs, the ships and the giants
/// may all lie on one stack, at some 20 KiB each, and the 2 MiB of a thread overflow at a hundred.
#[cfg(not(target_arch = "wasm32"))]
const IO_STACK: usize = 64 << 20;

/// The threads of the task pools. The chunks are meshed on the async compute pool, which
/// also compiles the pipelines in the background: Bevy gives it at most 4 threads, where
/// meshing the chunks of a world that opens keeps many more busy. Its threads give way to the
/// frame's (`ASYNC_COMPUTE_NICE`). The IO pool is made here, before Bevy would make it, for its
/// stack (`IO_STACK`), with as many threads.
pub fn task_pool_plugin() -> TaskPoolPlugin {
    let mut options = TaskPoolOptions::default();
    options.async_compute = TaskPoolThreadAssignmentPolicy {
        max_threads: 8,
        percent: 0.25,
        on_thread_spawn: lower_priority(),
        ..options.async_compute
    };
    #[cfg(not(target_arch = "wasm32"))]
    bevy::tasks::IoTaskPool::get_or_init(|| {
        let cores = bevy::tasks::available_parallelism() as f32;
        let threads = (cores * options.io.percent).round() as usize;
        bevy::tasks::TaskPoolBuilder::new()
            .num_threads(threads.clamp(options.io.min_threads, options.io.max_threads))
            .thread_name("IO Task Pool".to_string())
            .stack_size(IO_STACK)
            .build()
    });
    TaskPoolPlugin {
        task_pool_options: options,
    }
}

/// What each thread of the async compute pool runs as it starts: on Linux, it lowers its own
/// priority to `ASYNC_COMPUTE_NICE`. Not in the tests, which wait for the meshes and have no
/// frame to give way to.
fn lower_priority() -> Option<std::sync::Arc<dyn Fn() + Send + Sync + 'static>> {
    #[cfg(target_os = "linux")]
    if !cfg!(test) {
        return Some(std::sync::Arc::new(|| {
            // this thread only: on Linux, a thread is a process of its own to setpriority
            let thread = rustix::thread::gettid();
            if let Err(err) = rustix::process::setpriority_process(Some(thread), ASYNC_COMPUTE_NICE)
            {
                debug!("Could not lower the priority of a meshing thread: {err}");
            }
        }));
    }
    None
}

/// What distinguishes one run of the client from another.
pub struct ClientSettings {
    pub game_folder_paths: GameFolderPaths,
    pub texture_path: String,
    /// The name of this run, instead of the account's; with neither, `DEFAULT_PLAYER_NAME`.
    pub player_name: Option<String>,
    /// The hub accounts are made on and logged in to.
    pub hub: String,
}

/// Adds the game to an app that already has the engine plugins: the netcode, the resources, and
/// the plugins of the widgets, the menus, the game and the sounds.
pub fn add_client(app: &mut App, settings: ClientSettings) {
    let ClientSettings {
        game_folder_paths,
        texture_path,
        player_name,
        hub,
    } = settings;
    // first, while Bevy's systems they replace are not built into their schedules
    crate::cleanups::replace_bevys_cleanups(app);
    let account = Account::load(&game_folder_paths);
    // The name given on the command line, then the account's: nothing is asked at launch, an
    // account only when something needs one (`ui::menus::account::require_account`)
    if player_name.is_some() {
        app.insert_resource(ExplicitPlayerName);
    }
    let (player_name, account_id) = match (player_name, account.profile()) {
        (Some(name), _) => (name, None),
        (None, Some((name, id))) => (name, Some(id)),
        (None, None) => (DEFAULT_PLAYER_NAME.to_string(), None),
    };
    network::add_base_netcode(app);
    let (render_distance, clouds, biome_blend, graphics) = load_video_settings(&game_folder_paths);
    let interface = load_interface_settings(&game_folder_paths);
    crate::i18n::load(&game_folder_paths.assets_folder_path);
    // the tests' assets folder may be a copy without the guides: they read the source tree's
    if !cfg!(test) {
        codex::set_data_dir(game_folder_paths.assets_folder_path.clone());
    }
    crate::ui::theme::load(&game_folder_paths.assets_folder_path);
    crate::i18n::set_language(interface.language());
    crate::input::key_names::load(&game_folder_paths);
    app.insert_resource(get_bindings(&game_folder_paths))
        .insert_resource(load_audio_settings(&game_folder_paths))
        .insert_resource(interface)
        .insert_resource(load_view_settings(&game_folder_paths))
        .insert_resource(ChosenSkin::load(&game_folder_paths))
        // What the player chose, and what is drawn: the same until the target frame rate lowers
        // what is drawn (`adaptive_quality`)
        .insert_resource(crate::world::VideoCeiling::new(
            graphics,
            render_distance,
            clouds,
        ))
        .insert_resource(render_distance)
        .insert_resource(clouds)
        .insert_resource(biome_blend)
        .insert_resource(graphics)
        .insert_resource(SelectedWorld::default())
        .insert_resource(ClientWorldMap { ..default() })
        .insert_resource(TexturePath { path: texture_path })
        .insert_resource(game_folder_paths)
        .insert_resource(PlayerNameSupplied {
            name: player_name,
            account_id,
        })
        .insert_resource(account)
        .insert_resource(HubUrl(hub))
        // The game starts in the default state, the menu
        .init_state::<GameState>()
        .add_plugins((
            widgets_plugin,
            menus::menu_plugin,
            game::game_plugin,
            audio::audio_plugin,
            crate::cleanups::replace_mix_cleanup,
            quit_plugin,
            account_plugin,
            crate::cloud::cloud_plugin,
            rebuild_plugin,
            crate::perf_report::plugin,
            crate::friends::plugin,
            crate::discord_presence::plugin,
            crate::world::rendering::sun_casters::sun_casters_plugin,
        ));
    app.add_plugins(OneSystemAtATime);
}

/// Runs the systems of every schedule one after another: those of the game on the main thread,
/// those of the renderer on the render thread, beside it. A frame has about 1,500 systems, nearly
/// all of a few microseconds, and most ordered one after the other: Bevy's multi-threaded executor
/// spent more handing each one to a thread, and waking the threads, than it won running a few side
/// by side (on 2 cores, 6 ms a frame around the systems of the renderer alone). The long ones
/// share their own work between the threads (`par_iter`), and still do.
struct OneSystemAtATime;

impl Plugin for OneSystemAtATime {
    fn build(&self, _app: &mut App) {}

    /// Once every plugin has made its schedules.
    fn finish(&self, app: &mut App) {
        run_on_one_thread(app.world_mut());
        if let Some(renderer) = app.get_sub_app_mut(bevy::render::RenderApp) {
            run_on_one_thread(renderer.world_mut());
        }
    }
}

fn run_on_one_thread(world: &mut World) {
    use bevy::ecs::schedule::SingleThreadedExecutor;
    for (_, schedule) in world.resource_mut::<Schedules>().iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
}
