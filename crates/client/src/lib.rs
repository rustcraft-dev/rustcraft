//! The game's client: menus, rendering, inputs, and the prediction of the local player. A library,
//! which the game's binary (`crates/game`) runs with the server it embeds for solo worlds
//! (`local_server`), so that the client does not depend on the `server` crate.

// Reading the `RenderDevice` resource overflows the default limit of the trait solver (benches)
#![recursion_limit = "256"]
mod account;
mod app;
mod audio;
mod bench;
#[cfg(feature = "brp")]
mod brp;
mod bug_report;
mod camera;
mod cleanups;
mod cloud;
mod constants;
mod discord_presence;
mod dropped_items;
#[cfg(test)]
mod e2e;
pub mod features;
#[cfg(not(target_arch = "wasm32"))]
mod file_assets;
#[cfg(feature = "dev")]
mod file_watch;
mod frame_work;
mod friends;
mod game;
#[cfg(feature = "hot")]
mod hot;
mod i18n;
mod input;
#[cfg(not(target_arch = "wasm32"))]
mod kept_pipelines;
mod lifecycle;
pub mod local_server;
mod mob;
mod network;
mod perf_probe;
mod perf_report;
mod photo;
pub mod platform;
mod player;
mod portal;
pub mod render_layers;
mod replay;
mod scenery;
mod shader_assets;
mod spells;
mod state;
mod storage;
mod trains;
mod ui;
mod vehicles;
pub mod web;
mod window_icon;
mod world;
mod world_edit;

pub use bevy::app::AppExit;
pub use perf_report::info::{set_build, set_release};

use app::ClientSettings;
use bevy::{
    app::PluginGroupBuilder,
    audio::{AudioPlugin, GlobalVolume, Volume},
    log::{LogPlugin, DEFAULT_FILTER},
    prelude::*,
    render::{
        settings::{RenderCreation, WgpuFeatures, WgpuSettings},
        RenderPlugin,
    },
    window::PresentMode,
};
#[cfg(debug_assertions)]
use bevy_inspector_egui::{
    bevy_egui::{EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass},
    DefaultInspectorConfigPlugin,
};
use clap::Parser;
use constants::{TEXTURE_PATH_BASE, TEXTURE_PATH_CUSTOM};
use rustcraft_protocol::{check_hub_url, DEFAULT_HUB};
use shared::get_game_folder_paths;
use std::path::{Path, PathBuf};
#[cfg(debug_assertions)]
use ui::hud::debug::{debug_overlay_shown, inspector::inspector_ui};
use ui::menus;

#[derive(Parser, Debug)]
#[command(version = perf_report::info::version(), about, long_about = None)]
struct Args {
    /// Flag to use custom textures
    #[arg(long, help = "Use custom textures instead of base textures")]
    use_custom_textures: bool,

    /// The game folder to use instead of the default one: several clients on one machine each
    /// need their own, as `just client 1` and `just client 2` have
    #[arg(short, long)]
    game_folder_path: Option<String>,

    #[arg(
        short,
        long,
        help = "Allows overriding of the asset folder path, defaults to the data folder shipped with the game"
    )]
    assets_folder_path: Option<String>,

    #[arg(
        short,
        long,
        help = "Player name for this run, instead of the account's, to test servers of your own without one"
    )]
    player_name: Option<String>,

    #[arg(
        long,
        default_value = DEFAULT_HUB,
        value_parser = check_hub_url,
        help = "The hub that accounts are made on and logged in to: https://, or http:// on this computer only"
    )]
    hub: String,

    #[arg(
        long,
        value_name = "GAME",
        help = "Opens a game of the official network on the bench, without the hub: the network pack GAME (games/GAME, data/network/GAME in a release), whose mod is swapped in at each build (docs/MINIGAMES.md, \"The bench\"); or, for a pack of the content (abyss), a new world of it, in Creative at the rim of its place; or, for vehicles, every vehicle of the game at the spawn of a new world, with the Space"
    )]
    bench: Option<String>,

    #[arg(
        long,
        value_name = "ADDRESS",
        conflicts_with = "bench",
        help = "Joins the server at ADDRESS (ip:port) at once, as `just bench GAME N` does for each of its clients"
    )]
    join: Option<std::net::SocketAddr>,

    #[arg(
        long,
        conflicts_with_all = ["bench", "join"],
        help = "Joins the official server at once, with the account logged in, as the launcher's installation of the official server does"
    )]
    official: bool,

    #[arg(
        long,
        value_name = "ACCOUNT",
        conflicts_with_all = ["bench", "join", "official"],
        help = "Joins the friend whose account id is ACCOUNT at once, as the Join button of the friends panel does, with the account logged in: the launcher's button to join a friend starts the game so"
    )]
    join_friend: Option<uuid::Uuid>,

    #[arg(
        long,
        value_name = "NAME",
        requires = "join_friend",
        help = "The name of the friend of --join-friend, for the messages of the join (its account id when not given)"
    )]
    join_friend_name: Option<String>,

    #[arg(
        long,
        help = "Plays with the fingers whatever is used: the touch controls show at once and stay, even after a key or a click"
    )]
    touch: bool,
}

/// Runs the game, with the arguments of the command line. The game's binary installs the local
/// server first (`local_server::install`). What it returns is the exit code of the game: the
/// launcher tells a crash from a quit by it.
pub fn run() -> AppExit {
    // Under `cargo run`, Bevy's base path is the folder of the package run (`CARGO_MANIFEST_DIR`,
    // read when the game starts): that of the game's binary, where it was the client's. The
    // client's, for the watcher of its shaders (`shader_assets::watched_path`).
    if std::env::var_os("CARGO_MANIFEST_DIR").is_some()
        && std::env::var_os("BEVY_ASSET_ROOT").is_none()
    {
        // at the start, before any other thread of the game
        std::env::set_var("BEVY_ASSET_ROOT", env!("CARGO_MANIFEST_DIR"));
    }
    // a page has no command line: its arguments come after the `#` of its address
    #[cfg(target_arch = "wasm32")]
    let args = Args::parse_from(web::args());
    // An app has no command line: those of a development launch come in `RUSTCRAFT_ARGS`
    // (`crates/android`, `crates/ios`)
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let args = {
        let line = std::env::var("RUSTCRAFT_ARGS").unwrap_or_default();
        Args::parse_from(std::iter::once("rustcraft").chain(line.split_whitespace()))
    };
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    let args = Args::parse();
    let texture_path = if args.use_custom_textures {
        TEXTURE_PATH_CUSTOM
    } else {
        TEXTURE_PATH_BASE
    };
    let explicit_assets_folder = args.assets_folder_path.is_some();
    let mut game_folder_paths =
        get_game_folder_paths(args.game_folder_path, args.assets_folder_path);
    if web::IS_WEB {
        // a page reads its assets from the asset pack, and keeps its files in its storage
        game_folder_paths.assets_folder_path = web::assets_folder();
        game_folder_paths.game_folder_path = web::game_folder();
    } else if !explicit_assets_folder {
        if let Some(folder) = bundled_assets_folder(&shader_assets::asset_base_path()) {
            game_folder_paths.assets_folder_path = folder;
        }
    }

    // before all that may fail: a crash of the start is reported too
    #[cfg(not(target_arch = "wasm32"))]
    if !perf_probe::enabled() {
        perf_report::telemetry::run::start(&game_folder_paths, &args.hub);
    }

    // Bevy makes the span of a system when the system is added: the report's timing of the
    // systems (`perf_report::systems`), which telemetry sends too, is decided before any plugin
    let video = world::rendering::render_distance::load_video_settings(&game_folder_paths).3;
    let report_on = video.perf_data;
    if !web::IS_WEB {
        // kept now, for the report of a crash of the start to go
        rc_telemetry::consent::Consent::of_game(&game_folder_paths.game_folder_path, report_on);
    }
    let spans_wanted = report_on || perf_report::forced() || perf_probe::enabled();
    perf_report::systems::want_spans(spans_wanted);

    let mut app = App::new();
    let mut plugins = engine_plugins(spans_wanted);
    if perf_probe::enabled() {
        let mut window = Window {
            title: "rustcraft".to_string(), // i18n: the name of the game
            name: Some(window_icon::APP_ID.to_string()),
            ..default()
        };
        perf_probe::window(&mut window);
        plugins = plugins.set(WindowPlugin {
            primary_window: Some(window),
            close_when_requested: false,
            ..default()
        });
    }
    // In a page, whose GPUs vary more than the game is tried on, what the GPU refuses is logged and
    // left out (Bevy logs each error it catches), not the end of the game
    #[cfg(target_arch = "wasm32")]
    app.insert_resource(bevy::render::error_handler::RenderErrorHandler(
        |_, _, _| bevy::render::error_handler::RenderErrorPolicy::Ignore,
    ));
    #[cfg(any(target_os = "android", target_os = "ios"))]
    app.insert_resource(lifecycle::render_error_handler());
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    app.insert_resource(perf_report::telemetry::run::render_error_handler());
    // before the `AssetPlugin`
    #[cfg(target_arch = "wasm32")]
    web::register_pack_source(&mut app);
    // Native platforms (desktop, Android, iOS): direct `std::fs` reader on `IoTaskPool` instead of
    // Bevy's `async_fs`/`blocking` reader, whose 8 MiB pipe per concurrent open file exhausts
    // Windows's commit limit when launch queues ~1,700 texture and sound loads at once. On Android
    // it also reads the unpacked `data/` folder rather than the APK's assets.
    #[cfg(not(target_arch = "wasm32"))]
    file_assets::register_default_source(&mut app, data_folder(&shader_assets::asset_base_path()));
    app.add_plugins(plugins);
    set_mesh_slabs(&mut app);
    #[cfg(not(target_arch = "wasm32"))]
    kept_pipelines::keep_pipelines(&mut app, &game_folder_paths.game_folder_path);
    app.add_plugins(window_icon::plugin);

    // Logging is set up by the engine plugins above, so these lines come after them
    info!("Using {texture_path} for textures");
    info!(
        "Starting application with game folder: {}",
        game_folder_paths.game_folder_path.display()
    );
    info!(
        "Reading the assets from: {}",
        game_folder_paths.assets_folder_path.display()
    );

    let content_folder = shared::content::folder(&game_folder_paths.assets_folder_path);
    match shared::content::start(&content_folder) {
        Ok(folder) => info!("Reading the content files of {}", folder.display()),
        Err(err) => {
            let reason = format!("The content files cannot be read: {err}");
            error!("{reason}");
            #[cfg(not(target_arch = "wasm32"))]
            perf_report::telemetry::run::ends(
                rustcraft_protocol::telemetry::Outcome::Error,
                &reason,
            );
            return AppExit::error();
        }
    }

    // The noises of the terrain measure their spread once per process, about 70 ms the first
    // entry into a world would wait for in a frame: measured here, on a thread of their own,
    // after `shared::content::start` loaded the content files (otherwise `TerrainNoises::new`
    // would read `Biomes` before content is loaded and fall back to the build machine's source
    // tree). A page has no thread: there the first entry measures them.
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(|| drop(shared::world::TerrainNoises::new(0)));

    // `--bench abyss` names the world of the pack
    let bench =
        (args.bench).map(|name| bench::bench_id(&game_folder_paths.assets_folder_path, &name));

    #[cfg(debug_assertions)]
    add_debug_inspector(&mut app);
    app::add_client(
        &mut app,
        ClientSettings {
            game_folder_paths,
            texture_path: texture_path.to_string(),
            player_name: args.player_name,
            hub: args.hub,
        },
    );
    if let Some(game) = bench {
        app.insert_resource(bench::BenchAutostart(game));
    }
    if let Some(address) = args.join {
        app.insert_resource(bench::JoinAtStart(address));
    }
    if args.official {
        app.insert_resource(bench::JoinOfficialAtStart);
    }
    if let Some(account) = args.join_friend {
        app.insert_resource(bench::JoinFriendAtStart {
            account,
            name: args.join_friend_name,
        });
    }
    if args.touch {
        input::touch::force_touch(&mut app);
    }
    #[cfg(feature = "dev")]
    app.add_plugins((i18n::watch::watch_plugin, ui::theme::watch::watch_plugin));
    #[cfg(feature = "hot")]
    app.add_plugins(hot::hot_plugin);
    #[cfg(feature = "brp")]
    app.add_plugins(brp::brp_plugin);
    if perf_probe::enabled() {
        perf_probe::plugin(&mut app);
    }
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(web::plugin);
    let exit = app.run();
    #[cfg(not(target_arch = "wasm32"))]
    perf_report::telemetry::run::ended(&exit);
    exit
}

/// The layers of the log: the lines the performance report keeps (`perf_report::log`), and
/// with `hot` the systems a hot patch reached.
fn log_layers(app: &mut App) -> Option<bevy::log::BoxedLayer> {
    #[allow(unused_mut)]
    let mut layers = vec![perf_report::log::layer()];
    #[cfg(not(target_arch = "wasm32"))]
    layers.push(perf_report::telemetry::run::layer());
    #[cfg(feature = "hot")]
    layers.extend(hot::patched_systems_layer(app));
    let _ = app;
    // the timing of the systems outermost: the spans it refuses are refused by all
    Some(Box::new(bevy::log::tracing_subscriber::Layer::and_then(
        layers,
        perf_report::systems::SystemTimes,
    )))
}

/// The log's filter. With the systems timed (`perf_report::systems`), the spans Bevy makes for
/// them pass it whatever the level: the filter stands above every layer of the log, and a
/// `RUST_LOG` that lowers Bevy's level under info, as `...,warn` or `bevy=warn` do (`just client`),
/// left every system out of the performance report, which timed only the spans of our crates.
/// `RUST_LOG` is added after: only a directive for that very target would undo it.
fn log_filter(spans_wanted: bool) -> String {
    let mut filter = format!("{DEFAULT_FILTER},bevy_input_focus::tab_navigation=error");
    // winit warns of each change of the soft keyboard's text with the text itself, passwords
    // included (`soft_keyboard` reads it, not winit), and the log goes with a crash's report
    if platform::IS_ANDROID {
        filter += ",winit::platform_impl=error";
    }
    if spans_wanted {
        filter += ",bevy_ecs::system::function_system=info,wgpu_core=info,wgpu_hal=info";
    }
    filter
}

/// The folder of the assets shipped with the game, relative to Bevy's base path `base_path`:
/// `data/` next to `bin/` in a release, the source tree's assets (`shared::paths::source_assets`)
/// at the root of the repository under `cargo run`. A release has no `assets/` beside `bin/`.
fn data_folder(base_path: &Path) -> &'static str {
    const RELEASE: &str = "../data";
    const SOURCE_TREE: &str = "../../assets";
    if base_path.join(SOURCE_TREE).is_dir() {
        SOURCE_TREE
    } else {
        RELEASE
    }
}

/// The assets shipped with the game, when they are there. The textures are then read from
/// the folder Bevy loads the fonts and the sounds from, wherever the game was unpacked.
fn bundled_assets_folder(base_path: &Path) -> Option<PathBuf> {
    let folder = base_path.join(data_folder(base_path));
    folder.is_dir().then_some(folder)
}

/// Bevy's default plugins, set up for a pixel-art game in a native window.
fn engine_plugins(spans_wanted: bool) -> PluginGroupBuilder {
    let plugins = DefaultPlugins
        .set(app::task_pool_plugin())
        // Ensures that pixel-art textures will remain pixelated, and not become a blurry mess
        .set(ImagePlugin::default_nearest())
        // `RUSTCRAFT_SILENT` (set by `tools/dev/headless.sh`) plays the sounds without anything
        // reaching the speakers: a game run with no window stays unheard
        .set(AudioPlugin {
            global_volume: if std::env::var_os("RUSTCRAFT_SILENT").is_some() {
                GlobalVolume::new(Volume::SILENT)
            } else {
                GlobalVolume::default()
            },
            ..default()
        })
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                // Drawing wireframes, for the block debug mode. Native only: it does not
                // exist in WebGL or WebGPU.
                // Many phone GPUs (Mali, PowerVR) lack it: asked for, the game would not start
                // there; it is left out on iOS too. Bevy still turns it on where the adapter has it.
                features: if cfg!(any(target_os = "android", target_os = "ios")) {
                    WgpuFeatures::empty()
                } else {
                    WgpuFeatures::POLYGON_MODE_LINE
                },
                // `RUSTCRAFT_VIDEO_MEMORY_PERCENT`: past it, as on a card that is full
                instance_memory_budget_thresholds: wgpu::MemoryBudgetThresholds {
                    for_resource_creation: world::rendering::video_memory::share_percent(),
                    for_device_loss: None,
                },
                ..default()
            })),
            ..default()
        })
        .set(AssetPlugin {
            file_path: data_folder(&shader_assets::asset_base_path()).to_string(),
            // The textures are loaded by absolute path from the assets folder, which the
            // command line can place anywhere: paths outside `file_path` must be allowed.
            unapproved_path_mode: bevy::asset::UnapprovedPathMode::Allow,
            // no `.meta` files in a page's asset pack (`web::PackAssetReader`)
            #[cfg(target_arch = "wasm32")]
            meta_check: bevy::asset::AssetMetaCheck::Never,
            ..default()
        })
        .set(LogPlugin {
            // The warnings come from screens without tab groups, see the redesign lots
            filter: log_filter(spans_wanted),
            // the lines the performance report keeps, and the systems a hot patch reached, to
            // warn of those it could not
            custom_layer: log_layers,
            ..default()
        })
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: "rustcraft".to_string(), // i18n: the name of the game
                name: Some(window_icon::APP_ID.to_string()),
                present_mode: PresentMode::AutoVsync,
                // in a page: its canvas, the size of the page, and the keys and the clicks for
                // the game, not for the browser's shortcuts and menus
                #[cfg(target_arch = "wasm32")]
                canvas: Some("#rustcraft".to_string()),
                #[cfg(target_arch = "wasm32")]
                fit_canvas_to_parent: true,
                #[cfg(target_arch = "wasm32")]
                prevent_default_event_handling: true,
                ..default()
            }),
            // the close button asks to quit: a world being played is saved first
            close_when_requested: false,
            ..default()
        });
    // the systems' spans timed apart from the log's stack, from the first system made: a
    // thousand runs a frame (`SystemSpansPlugin`)
    let plugins = plugins.add_after::<LogPlugin>(perf_report::systems::SystemSpansPlugin);
    // a page's panic hook is the page's own, which shows the panic over it (`crates/web`):
    // Bevy's would replace it
    #[cfg(target_arch = "wasm32")]
    let plugins = plugins.disable::<bevy::app::PanicHandlerPlugin>();
    plugins
}

/// How large the GPU buffers Bevy packs the meshes into (its slabs) are made: 32 MiB. Bevy's
/// slabs start at 1 MiB and grow by half each time they are full, up to 512 MiB, and each growth
/// copies the whole slab into a new buffer: in a flight at a large render distance, the frames
/// that grew the slab of the chunks' vertices took up to 41 ms. A group's mesh is far smaller
/// (tens of KiB), and a mesh as large as a slab gets one of its own.
const MESH_SLAB_SIZE: u64 = 32 << 20;

/// How large a slab grows, doubling, once it is full: 128 MiB, so twice at most, copying 32 then
/// 64 MiB; a full slab is then left as it is and another is made beside it. Each slab of a
/// layout is drawn apart in each view (its batch set): fixed slabs of 32 MiB cut the chunks of
/// render distance 32 into about 20 batch sets per view, each with its buffers written and its
/// bind group made again on every frame; slabs of 128 MiB make about 4 times fewer. The layouts
/// with few meshes (the mobs', the items') keep a slab of 32 MiB.
const MESH_SLAB_MAX: u64 = 128 << 20;

/// Sets the size of the slabs of the meshes (`MESH_SLAB_SIZE`, `MESH_SLAB_MAX`), once the render
/// plugins are added, before the allocator is made from it (`MeshAllocatorPlugin::finish`).
pub(crate) fn set_mesh_slabs(app: &mut App) {
    use bevy::render::{
        mesh::allocator::MeshAllocatorSettings, slab_allocator::SlabAllocatorSettings, RenderApp,
    };
    let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    render_app.insert_resource(MeshAllocatorSettings {
        slab_allocator_settings: SlabAllocatorSettings {
            min_slab_size: MESH_SLAB_SIZE,
            max_slab_size: MESH_SLAB_MAX,
            growth_factor: 2.,
            ..default()
        },
        ..default()
    });
}

/// The egui window listing the entities and the resources of the app. It follows the debug
/// overlay (F3) and is left out of release builds.
#[cfg(debug_assertions)]
fn add_debug_inspector(app: &mut App) {
    // The menu and game cameras carry `PrimaryEguiContext` themselves: the automatic context
    // would stay on the first camera ever created, which is the menu one.
    app.insert_resource(EguiGlobalSettings {
        auto_create_primary_context: false,
        ..default()
    })
    .add_plugins(EguiPlugin::default())
    .add_plugins(DefaultInspectorConfigPlugin)
    .add_systems(
        EguiPrimaryContextPass,
        inspector_ui.run_if(debug_overlay_shown),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_official_server_is_joined_alone_never_with_another_start() {
        let parse = |args: &[&str]| {
            Args::try_parse_from(std::iter::once("rustcraft").chain(args.iter().copied()))
        };
        assert!(parse(&["--official"]).unwrap().official);
        assert!(parse(&["--official", "--join", "127.0.0.1:8000"]).is_err());
        assert!(parse(&["--official", "--bench", "arena"]).is_err());
    }

    #[test]
    fn a_friend_is_joined_by_account_id_alone_never_with_another_start() {
        let parse = |args: &[&str]| {
            Args::try_parse_from(std::iter::once("rustcraft").chain(args.iter().copied()))
        };
        let account = uuid::Uuid::new_v4().to_string();
        let args = parse(&["--join-friend", &account]).unwrap();
        assert_eq!(
            args.join_friend.map(|id| id.to_string()),
            Some(account.clone())
        );
        assert_eq!(args.join_friend_name, None);
        let named = parse(&["--join-friend", &account, "--join-friend-name", "Alex"]).unwrap();
        assert_eq!(named.join_friend_name.as_deref(), Some("Alex"));
        // a name alone, or an id that is not one, joins nobody
        assert!(parse(&["--join-friend-name", "Alex"]).is_err());
        assert!(parse(&["--join-friend", "not-an-account"]).is_err());
        for other in [
            &["--official"][..],
            &["--join", "127.0.0.1:8000"],
            &["--bench", "arena"],
        ] {
            let mut args = vec!["--join-friend", account.as_str()];
            args.extend_from_slice(other);
            assert!(parse(&args).is_err(), "--join-friend with {other:?}");
        }
    }

    #[test]
    fn the_data_folder_next_to_the_binaries_is_used() {
        let release = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(release.path().join("bin")).unwrap();
        std::fs::create_dir_all(release.path().join("data")).unwrap();

        let folder = bundled_assets_folder(&release.path().join("bin")).unwrap();
        assert_eq!(
            folder.canonicalize().unwrap(),
            release.path().join("data").canonicalize().unwrap()
        );
    }

    #[test]
    fn the_assets_of_a_source_tree_are_used_under_cargo_run() {
        let tree = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tree.path().join("crates/client")).unwrap();
        std::fs::create_dir_all(tree.path().join("assets")).unwrap();

        let folder = bundled_assets_folder(&tree.path().join("crates/client")).unwrap();
        assert_eq!(
            folder.canonicalize().unwrap(),
            tree.path().join("assets").canonicalize().unwrap()
        );
    }

    #[test]
    fn without_a_data_folder_nothing_is_bundled() {
        let release = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(release.path().join("bin")).unwrap();

        assert_eq!(bundled_assets_folder(&release.path().join("bin")), None);
    }

    /// A `RUST_LOG` that lowers Bevy's level under info leaves the spans of the systems to the
    /// report, as LogPlugin builds its filter: our filter, then the variable's directives.
    #[test]
    fn the_spans_of_the_systems_pass_a_log_filter_that_lowers_bevy() {
        use bevy::log::tracing;
        use bevy::log::tracing_subscriber::{layer::SubscriberExt, EnvFilter, Registry};
        for (rust_log, wanted, made) in [
            ("client=debug,server=debug,shared=debug,warn", true, true),
            ("info,bevy=warn", true, true),
            ("", true, true),
            ("client=debug,warn", false, false),
        ] {
            let mut filter =
                EnvFilter::builder().parse_lossy(format!("info,{}", log_filter(wanted)));
            for directive in rust_log.split(',').filter(|d| !d.is_empty()) {
                filter = filter.add_directive(directive.parse().unwrap());
            }
            let subscriber = Registry::default()
                .with(perf_report::systems::SystemTimes)
                .with(filter);
            tracing::subscriber::with_default(subscriber, || {
                perf_report::systems::want_spans(true);
                let span = tracing::info_span!(
                    target: "bevy_ecs::system::function_system",
                    "system",
                    name = "a_system"
                );
                assert_eq!(!span.is_disabled(), made, "RUST_LOG={rust_log:?}");
            });
        }
    }
}
