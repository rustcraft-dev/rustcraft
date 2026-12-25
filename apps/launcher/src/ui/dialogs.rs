//! The windows over the pages: the worlds to save before a newer build opens them, a game that
//! crashed, an installation deleted, a change of the account page to confirm, the versions to
//! remove to make room. Each one opens with its main button focused: Enter presses it, Escape
//! closes the window.

use egui::{Align, Layout, RichText};

use super::{
    motion,
    theme::{self, c},
    widgets::{self, Button},
    App, Dialog,
};
use crate::{
    config::{WorldPolicy, Worlds},
    i18n::fill,
    index::version_label,
    launch::Exit,
    worlds::World,
};

pub struct WorldsCheck {
    pub installation: String,
    pub version: String,
    pub worlds: Vec<World>,
    pub backup: bool,
    pub remember: bool,
}

impl WorldsCheck {
    pub fn new(installation: &str, version: &str, worlds: Vec<World>) -> Self {
        Self {
            installation: installation.into(),
            version: version.into(),
            worlds,
            backup: true,
            remember: false,
        }
    }
}

pub struct Crash {
    pub installation: String,
    pub version: String,
    pub exit: Exit,
    pub tail: Vec<String>,
    /// An installed version older than the one that crashed.
    pub previous: Option<String>,
}

pub struct Delete {
    pub id: String,
    pub worlds_too: bool,
}

/// "Make room": the versions no installation uses, to remove.
pub struct FreeSpace {
    pub versions: Vec<String>,
}

/// A change of the account page that cannot be undone in a click: removing or blocking a
/// player, deleting a world from the cloud.
pub struct Confirm {
    pub title: String,
    pub body: String,
    /// The button that does it, in the danger colour.
    pub button: String,
    pub action: crate::profile::Action,
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut dialog) = app.dialog.take() else {
        return;
    };
    let keep = match &mut dialog {
        Dialog::Worlds(check) => worlds(app, ctx, check),
        Dialog::Crash(crash) => crashed(app, ctx, crash),
        Dialog::Delete(delete) => remove(app, ctx, delete),
        Dialog::Confirm(confirm) => confirmed(app, ctx, confirm),
        Dialog::FreeSpace(free) => free_space(app, ctx, free),
        Dialog::RemoveNightlies(ids) => remove_nightlies(app, ctx, ids),
    };
    // A button may have opened another window: it wins
    if keep && app.dialog.is_none() {
        app.dialog = Some(dialog);
    }
}

/// The main button of a window: it has the focus whenever no other widget of the window has it
/// (when the window opens, after a click on a box), so that Enter presses it. Tab still moves
/// on.
fn main_button(ui: &mut egui::Ui, idle: bool, button: impl egui::Widget) -> egui::Response {
    let response = ui.add(button);
    if idle && response.enabled() {
        response.request_focus();
    }
    response
}

/// A window over the page: it opens with a fade and a small zoom, over a backdrop that darkens
/// as it comes. `content` is told whether no widget of the window has the focus (its main
/// button takes it), and says whether it stays.
fn modal(
    ctx: &egui::Context,
    id: &str,
    width: f32,
    content: impl FnOnce(&mut egui::Ui, bool) -> bool,
) -> bool {
    let id = egui::Id::unique(id);
    // The focus is nowhere, or still on the page behind: the main button takes it
    let idle = ctx
        .memory(|m| m.focused())
        .and_then(|focused| ctx.read_response(focused))
        .is_none_or(|focused| focused.layer_id.id != id);
    let t = motion::since_shown(ctx, id.with("open"), motion::PAGE);
    // The backdrop on a layer of its own, under the window: the zoom leaves it whole
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::unique("modal-backdrop"),
    ))
    .rect_filled(
        ctx.content_rect(),
        0.0,
        egui::Color32::from_black_alpha((153.0 * t) as u8),
    );
    let response = egui::Modal::new(id)
        .backdrop_color(egui::Color32::TRANSPARENT)
        .frame(
            egui::Frame::new()
                .fill(c::SURFACE)
                .stroke(egui::Stroke::new(2.0, c::LINE))
                .inner_margin(22)
                .shadow(egui::epaint::Shadow {
                    offset: [0, 10],
                    blur: 30,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(160),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(width);
            content(ui, idle)
        });
    let scale = 0.96 + 0.04 * t;
    let center = ctx.content_rect().center().to_vec2();
    ctx.set_transform_layer(
        response.response.layer_id,
        egui::emath::TSTransform::new(center * (1.0 - scale), scale),
    );
    response.inner && !response.should_close()
}

/// The buttons at the foot of a window, at its right; `add` lays them out right to left.
fn buttons(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(14.0);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        add(ui);
    });
}

fn worlds(app: &mut App, ctx: &egui::Context, check: &mut WorldsCheck) -> bool {
    let t = app.t;
    let language = app.language();
    modal(ctx, "worlds", 520.0, |ui, idle| {
        ui.label(theme::heading(&fill(
            t.older_worlds_title,
            &[&check.worlds.len().to_string()],
        )));
        ui.add_space(8.0);
        ui.label(
            RichText::new(fill(
                t.older_worlds_explain,
                &[&version_label(&check.version)],
            ))
            .color(c::FG_2),
        );
        ui.add_space(10.0);
        inset(ui, egui::ScrollArea::vertical().max_height(160.0), |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for world in &check.worlds {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&world.name)
                            .font(theme::medium_font(14.0))
                            .color(c::FG_STRONG),
                    );
                    ui.label(theme::faint(format!(
                        "{} · {}",
                        world
                            .format
                            .map(|f| fill(t.format_n, &[&f.to_string()]))
                            .unwrap_or_else(|| t.format_unknown.into()),
                        theme::size(world.size, language)
                    )));
                });
            }
        });
        ui.add_space(10.0);
        if widgets::radio(ui, check.backup, t.backup_then_play).clicked() {
            check.backup = true;
        }
        if widgets::radio(ui, !check.backup, t.play_without_backup).clicked() {
            check.backup = false;
        }
        ui.add_space(4.0);
        widgets::check(ui, &mut check.remember, t.always_for_installation);
        ui.label(theme::faint(t.backups_kept));
        let mut keep = true;
        buttons(ui, |ui| {
            let go = Button::primary(if check.backup {
                t.backup_and_play
            } else {
                t.play_short
            });
            if main_button(ui, idle, go).clicked() {
                if check.remember {
                    if let Some(i) = app.config.get_mut(&check.installation) {
                        i.world_policy = if check.backup {
                            WorldPolicy::Backup
                        } else {
                            WorldPolicy::Play
                        };
                    }
                    app.save();
                }
                let (id, version) = (&check.installation, &check.version);
                if check.backup {
                    // A copy that fails opens this window again, on the worlds left
                    let worlds = std::mem::take(&mut check.worlds);
                    app.back_up_then_launch(ui.ctx(), id, version, worlds);
                } else {
                    app.launch_now(ui.ctx(), id, version);
                }
                keep = false;
            }
            if ui.add(Button::new(t.cancel)).clicked() {
                keep = false;
            }
        });
        keep
    })
}

/// A sunken panel of a window, as wide as it, whose content scrolls in `area`.
fn inset(ui: &mut egui::Ui, area: egui::ScrollArea, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(c::INSET)
        .stroke(egui::Stroke::new(2.0, c::LINE_SOFT))
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            area.show(ui, add);
        });
}

fn crashed(app: &mut App, ctx: &egui::Context, crash: &mut Crash) -> bool {
    let t = app.t;
    let name = app
        .config
        .get(&crash.installation)
        .map(|i| i.name.clone())
        .unwrap_or_default();
    modal(ctx, "crash", 660.0, |ui, idle| {
        ui.label(theme::heading(t.game_stopped).color(c::DANGER));
        let code = crash
            .exit
            .code
            .map(|c| fill(t.exit_code, &[&c.to_string()]))
            .unwrap_or_else(|| t.killed.into());
        ui.label(theme::muted(format!(
            "{name} · {} · {} · {code}",
            version_label(&crash.version),
            fill(t.after_minutes, &[&(crash.exit.seconds / 60).to_string()])
        )));
        ui.add_space(10.0);
        ui.label(theme::faint(fill(
            t.end_of_log,
            &[&crash.exit.log.display().to_string()],
        )));
        let area = egui::ScrollArea::both()
            .max_height(220.0)
            .stick_to_bottom(true);
        inset(ui, area, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for line in &crash.tail {
                ui.label(log_line(line, level_of(line)));
            }
        });
        let mut keep = true;
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if main_button(ui, idle, Button::primary(t.relaunch)).clicked() {
                app.launch_now(ui.ctx(), &crash.installation, &crash.version);
                keep = false;
            }
            if let Some(previous) = &crash.previous {
                let older = Button::new(fill(t.play_previous, &[&version_label(previous)]))
                    .hint(t.same_worlds);
                if ui.add(older).clicked() {
                    app.check_worlds(ui.ctx(), &crash.installation, previous);
                    keep = false;
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let copy = Button::new(t.copy_report).small().hint(t.copy_report_hint);
            if ui.add(copy).clicked() {
                ui.ctx().copy_text(app.crash_report(crash));
                app.info(t.report_copied);
            }
            if ui.add(Button::new(t.open_log).small()).clicked() {
                app.reveal(&crash.exit.log);
            }
            let discord = Button::new(t.report_on_discord).small();
            if widgets::tip(ui.add(discord), super::shell::DISCORD_URL).clicked() {
                let _ = open::that(super::shell::DISCORD_URL);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Button::new(t.close).small()).clicked() {
                    keep = false;
                }
            });
        });
        keep
    })
}

fn remove(app: &mut App, ctx: &egui::Context, delete: &mut Delete) -> bool {
    let t = app.t;
    let Some(installation) = app.config.get(&delete.id).cloned() else {
        return false;
    };
    let sharers = sharers(app, &installation.id);
    // Its own folder, used by others: it cannot go before them
    let blocked = installation.worlds == Worlds::Own && sharers > 0;
    modal(ctx, "delete", 460.0, |ui, idle| {
        ui.label(theme::heading(&fill(t.delete_title, &[&installation.name])));
        ui.add_space(6.0);
        if blocked {
            ui.label(theme::danger(fill(
                t.delete_blocked,
                &[&sharers.to_string()],
            )));
        } else {
            ui.label(RichText::new(t.delete_explain).color(c::FG_2));
        }
        let own = installation.worlds == Worlds::Own && !blocked;
        if own {
            ui.add_space(8.0);
            widgets::check(ui, &mut delete.worlds_too, t.delete_worlds_too);
        }
        let mut keep = true;
        buttons(ui, |ui| {
            let delete_button = ui.add_enabled_ui(!blocked, |ui| {
                main_button(ui, idle && !blocked, Button::danger(t.delete))
            });
            if delete_button.inner.clicked() {
                delete_installation(app, &installation.id, own && delete.worlds_too);
                keep = false;
            }
            if ui.add(Button::new(t.cancel)).clicked() {
                keep = false;
            }
        });
        keep
    })
}

/// How many installations play in installation `id`'s folder: while it is its own, `id` cannot
/// go before them.
pub fn sharers(app: &App, id: &str) -> usize {
    app.config
        .installations
        .iter()
        .filter(|i| i.worlds == Worlds::SharedWith(id.to_string()))
        .count()
}

/// Removes installation `id`, and its own folder with its worlds when `worlds_too`. Those that
/// shared its folder, which was another's, keep that folder; its form closes with it.
pub fn delete_installation(app: &mut App, id: &str, worlds_too: bool) {
    let Some(installation) = app.config.get(id).cloned() else {
        return;
    };
    if worlds_too && installation.worlds == Worlds::Own {
        match std::fs::remove_dir_all(app.layout.profile(&installation.id)) {
            // It stays in the list, which is what leads to its folder
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                app.error(format!("{}: {e}", app.t.delete_failed));
                app.disk.changed();
                return;
            }
            _ => {}
        }
    }
    for other in app.config.installations.iter_mut() {
        if other.worlds == Worlds::SharedWith(installation.id.clone()) {
            other.worlds = installation.worlds.clone();
        }
    }
    app.config.installations.retain(|i| i.id != installation.id);
    if app.config.selected.as_deref() == Some(installation.id.as_str()) {
        app.config.selected = None;
    }
    if app.form.as_ref().and_then(|f| f.editing.as_deref()) == Some(installation.id.as_str()) {
        app.form = None;
    }
    app.save();
    app.disk.changed();
}

fn free_space(app: &mut App, ctx: &egui::Context, free: &mut FreeSpace) -> bool {
    let t = app.t;
    let language = app.language();
    let sizes: Vec<Option<u64>> = free
        .versions
        .iter()
        .map(|v| {
            app.disk
                .usage
                .as_ref()
                .and_then(|u| u.versions.get(v).copied())
        })
        .collect();
    let total: u64 = sizes.iter().flatten().sum();
    modal(ctx, "free-space", 460.0, |ui, idle| {
        ui.label(theme::heading(t.free_space_title));
        ui.add_space(6.0);
        if free.versions.is_empty() {
            ui.label(RichText::new(t.free_space_nothing).color(c::FG_2));
        } else {
            ui.label(RichText::new(t.free_space_explain).color(c::FG_2));
            ui.add_space(10.0);
            inset(ui, egui::ScrollArea::vertical().max_height(180.0), |ui| {
                for (version, size) in free.versions.iter().zip(&sizes) {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(version_label(version))
                                .font(theme::medium_font(14.0))
                                .color(c::FG_STRONG),
                        );
                        if let Some(size) = *size {
                            ui.label(theme::faint(theme::size(size, language)));
                        }
                    });
                }
            });
        }
        let mut keep = true;
        buttons(ui, |ui| {
            if !free.versions.is_empty() {
                let label = fill(t.free_space_button, &[&theme::size(total, language)]);
                if main_button(ui, idle, Button::danger(label)).clicked() {
                    let removed = app.prune();
                    app.info(fill(t.free_space_done, &[&removed.to_string()]));
                    keep = false;
                }
            }
            if ui.add(Button::new(t.close)).clicked() {
                keep = false;
            }
        });
        keep
    })
}

/// How grave a line of the game's log is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Trace,
    Debug,
    /// A line without a level: the rest of a message, a backtrace.
    Plain,
    Info,
    Warn,
    Error,
}

/// The level of a line of the log: the word the logger writes, or a panic.
pub fn level_of(line: &str) -> Level {
    let words: Vec<&str> = line.split_whitespace().take(4).collect();
    let has = |word: &str| {
        words
            .iter()
            .any(|w| w.trim_matches(['[', ']', ':']) == word)
    };
    if line.contains("panicked at") || has("ERROR") {
        Level::Error
    } else if has("WARN") {
        Level::Warn
    } else if has("INFO") {
        Level::Info
    } else if has("DEBUG") {
        Level::Debug
    } else if has("TRACE") {
        Level::Trace
    } else {
        Level::Plain
    }
}

/// A line of the log in the colour of its level.
fn log_line(line: &str, level: Level) -> RichText {
    let color = match level {
        Level::Error => c::DANGER,
        Level::Warn => c::WARN,
        Level::Info => c::FG_2,
        Level::Plain => c::MUTED,
        Level::Debug | Level::Trace => c::FAINT,
    };
    RichText::new(line).monospace().color(color)
}

/// The old nightlies' installations, named, to remove at once. Their worlds stay: the folder
/// they play in is the Nightly shortcut's, or another's.
fn remove_nightlies(app: &mut App, ctx: &egui::Context, ids: &[String]) -> bool {
    let t = app.t;
    let names: Vec<String> = ids
        .iter()
        .filter_map(|id| app.config.get(id).map(|i| i.name.clone()))
        .collect();
    modal(ctx, "remove-nightlies", 440.0, |ui, idle| {
        ui.label(theme::heading(t.remove_nightlies_title));
        ui.add_space(6.0);
        ui.label(RichText::new(names.join(", ")).color(c::FG));
        ui.add_space(4.0);
        ui.label(RichText::new(t.remove_nightlies_body).color(c::FG_2));
        let mut keep = true;
        buttons(ui, |ui| {
            if main_button(ui, idle, Button::danger(t.remove)).clicked() {
                for id in ids.iter() {
                    delete_installation(app, id, false);
                }
                keep = false;
            }
            if ui.add(Button::new(t.cancel)).clicked() {
                keep = false;
            }
        });
        keep
    })
}

fn confirmed(app: &mut App, ctx: &egui::Context, confirm: &mut Confirm) -> bool {
    let t = app.t;
    modal(ctx, "confirm", 440.0, |ui, idle| {
        ui.label(theme::heading(&confirm.title));
        ui.add_space(6.0);
        ui.label(RichText::new(&confirm.body).color(c::FG_2));
        let mut keep = true;
        buttons(ui, |ui| {
            if main_button(ui, idle, Button::danger(confirm.button.as_str())).clicked() {
                super::account::run(app, ctx, confirm.action.clone());
                keep = false;
            }
            if ui.add(Button::new(t.cancel)).clicked() {
                keep = false;
            }
        });
        keep
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_opens_with_its_main_button_focused_and_keeps_it_there() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut focused = Vec::new();
        motion::tests::frames(&ctx, 0.0, 4, 1.0 / 60.0, |ui| {
            // A field of the page behind had the keyboard
            let mut text = String::from("x");
            let field = ui.text_edit_singleline(&mut text);
            if ui.ctx().cumulative_pass_nr() == 0 {
                field.request_focus();
            }
            let ctx = ui.ctx().clone();
            modal(&ctx, "test-window", 300.0, |ui, idle| {
                ui.add(Button::new("cancel"));
                let main = main_button(ui, idle, Button::primary("go"));
                focused.push(main.has_focus());
                true
            });
        });
        assert!(focused.last().copied().unwrap_or(false), "{focused:?}");
    }

    #[test]
    fn a_panic_and_an_error_outrank_a_warning_and_an_info() {
        let error = level_of("12:00:01 ERROR rustcraft the game stopped");
        let panic = level_of("thread 'main' panicked at crates/client/src/main.rs:3:5:");
        let warn = level_of("12:00:00  WARN client::audio a sound is missing");
        let info = level_of("12:00:00 INFO client::world ready");
        let plain = level_of("index out of bounds: the len is 4 but the index is 4");
        assert_eq!(error, Level::Error);
        assert_eq!(panic, Level::Error);
        assert!(error > warn && warn > info && info > plain);
        // A word deep in a message is not its level
        assert_eq!(
            level_of("12:00:00 INFO client::chat someone wrote ERROR in the chat"),
            Level::Info
        );
    }

    #[test]
    fn an_installation_whose_worlds_cannot_be_deleted_stays_in_the_list() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = crate::config::Config::default();
        let id = config.older_installation("0.7.0");
        let mut app = App::idle(crate::paths::Layout::new(dir.path()), config);
        // a file where its folder should be: it cannot be removed as one
        let folder = app.layout.profile(&id);
        std::fs::create_dir_all(folder.parent().unwrap()).unwrap();
        std::fs::write(&folder, "").unwrap();
        delete_installation(&mut app, &id, true);
        assert!(app.config.get(&id).is_some());
        assert!(app.toast.as_ref().is_some_and(|toast| toast.error));

        // never played, it has no folder: nothing to delete
        std::fs::remove_file(&folder).unwrap();
        delete_installation(&mut app, &id, true);
        assert!(app.config.get(&id).is_none());
    }
}
