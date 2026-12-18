//! The rustcraft launcher: installs the builds the CI publishes (stable releases and nightlies),
//! keeps several side by side, each installation on its own folder of worlds, and runs them.
//! What it reads: the channels of the Forge, dl.rustcraft.dev (`forge.rs`).

// No console window behind the launcher on Windows
#![cfg_attr(windows, windows_subsystem = "windows")]

mod account;
mod config;
mod crash_report;
mod desktop;
mod forge;
mod friends;
mod i18n;
mod index;
mod install;
mod launch;
mod net;
mod notes;
mod official;
mod paths;
mod ping;
mod profile;
mod reveal;
mod selfupdate;
mod storage;
mod ui;
mod worlds;

fn main() -> eframe::Result {
    #[cfg(target_os = "linux")]
    if paths::appimage().is_some() {
        paths::keep_inherited_descriptors();
    }
    let layout = paths::Layout::new(paths::launcher_home());
    // Before the settings are written: whether the launcher ran here before tells an install
    ping::spawn(&layout);
    // The window comes back at the size and place it had when the launcher closed
    let window = config::Config::load(&layout).window;
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("rustcraft launcher")
        .with_app_id("rustcraft-launcher")
        .with_inner_size(window.map_or(config::Window::DEFAULT, |w| w.size()))
        .with_min_inner_size(config::Window::MIN)
        .with_maximized(window.is_some_and(|w| w.maximized));
    if let Some(position) = window.and_then(|w| w.position()) {
        viewport = viewport.with_position(position);
    }
    if let Ok(icon) = eframe::icon_data::from_png_bytes(ui::assets::ICON) {
        viewport = viewport.with_icon(icon);
    }
    eframe::run_native(
        "rustcraft launcher",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(ui::App::new(cc, layout)))),
    )
}
