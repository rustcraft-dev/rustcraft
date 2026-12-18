//! The settings of the launcher: its language and what it does while a game runs, its updates,
//! what it keeps on the disk and how to give it back, its folders, its look, and what it is.

use egui::{vec2, RichText, Sense, Ui};

use super::{
    dialogs,
    theme::{self, c},
    widgets::{self, Button},
    App, Dialog,
};
use crate::{
    config::{AfterLaunch, Language},
    i18n::{self, fill},
    index::{version_label, Channel},
    selfupdate,
};

/// The widest a card of settings is.
const WIDTH: f32 = 760.0;

/// A card of settings: its title, then its rows with a line between them.
/// The width of the cards, the same for all, read once at the top of the page: a card's
/// content that runs over would widen the next one.
fn card_width(ui: &Ui) -> f32 {
    ui.ctx()
        .data(|d| d.get_temp::<f32>(egui::Id::unique("settings-card-width")))
        .unwrap_or(WIDTH)
}

fn card(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    let width = card_width(ui);
    egui::Frame::new()
        .fill(c::SURFACE)
        .stroke(egui::Stroke::new(2.0, c::LINE))
        .inner_margin(egui::Margin::symmetric(24, 16))
        .show(ui, |ui| {
            ui.set_width(width - 48.0);
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.label(
                RichText::new(title)
                    .font(theme::display_font(16.0))
                    .color(c::FG_STRONG),
            );
            add(ui);
        });
    ui.add_space(16.0);
}

fn separator(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, c::LINE_SOFT);
}

/// What a box to tick does, under it.
fn hint(ui: &mut Ui, text: &str) {
    ui.add_space(-4.0);
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 24,
            ..Default::default()
        })
        .show(ui, |ui| ui.add(egui::Label::new(theme::faint(text)).wrap()));
}

/// A row: its name and what it says under it at the left, `control` at the right.
fn row(
    ui: &mut Ui,
    title: impl Into<RichText>,
    line: Option<RichText>,
    control: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 280.0).max(200.0));
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(title.into());
            if let Some(line) = line {
                ui.add(egui::Label::new(line).wrap());
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
}

/// A choice among a few, as buttons side by side, the chosen one pressed in. Right to left: the
/// last first.
fn choice<T: PartialEq + Copy>(ui: &mut Ui, value: &mut T, choices: &[(T, &str)]) -> bool {
    ui.spacing_mut().item_spacing.x = 8.0;
    let mut changed = false;
    for (choice, label) in choices.iter().rev() {
        if ui
            .add(Button::new(*label).small().selected(*value == *choice))
            .clicked()
            && *value != *choice
        {
            *value = *choice;
            changed = true;
        }
    }
    changed
}

/// A choice among many, as a button that opens their list: the languages.
fn language_menu(ui: &mut Ui, value: &mut Option<Language>, choices: &[(Option<Language>, &str)]) {
    let shown = choices
        .iter()
        .find(|(choice, _)| choice == value)
        .map_or("", |(_, label)| label);
    let button = ui.add(Button::new(shown).small().selected(true));
    let list = egui::Popup::menu(&button)
        .frame(super::widgets::menu_frame())
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| {
                    for (choice, label) in choices {
                        if super::widgets::menu_item(ui, label, false).clicked() {
                            *value = *choice;
                        }
                    }
                });
        });
    super::widgets::opening(ui.ctx(), list, false);
}

pub fn page(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    ui.label(theme::heading(t.nav_settings));
    ui.add_space(16.0);
    let width = ui.available_width().min(WIDTH);
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::unique("settings-card-width"), width));
    let before = app.config.settings.clone();

    launcher_card(app, ui);
    updates_card(app, ui);
    storage_card(app, ui);
    files_card(app, ui);

    card(ui, t.settings_appearance, |ui| {
        let s = &mut app.config.settings;
        widgets::check(ui, &mut s.reduced_motion, t.reduced_motion);
        hint(ui, t.reduced_motion_hint);
    });

    let mut copy = false;
    card(ui, t.settings_about, |ui| {
        ui.label(
            RichText::new(format!(
                "rustcraft {} {}",
                t.launcher,
                selfupdate::shown(selfupdate::VERSION)
            ))
            .color(c::FG),
        );
        ui.label(theme::faint(t.fonts_credit));
        copy = ui.add(Button::new(t.copy_diagnostics).small()).clicked();
    });
    if copy {
        ui.ctx().copy_text(app.diagnostics());
        app.info(t.diagnostics_copied);
    }

    if app.config.settings.language != before.language {
        app.t = i18n::texts(app.config.settings.language);
    }
    if format!("{:?}", app.config.settings) != format!("{before:?}") {
        app.save();
    }
}

/// The language, and what the launcher does when a game starts and ends.
fn launcher_card(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    card(ui, t.settings_launcher, |ui| {
        let s = &mut app.config.settings;
        // a language translated by machine says where to correct it
        let machine = !matches!(
            Language::resolve(s.language),
            Language::English | Language::French | Language::Portuguese
        );
        let line = machine.then(|| theme::faint(t.language_machine));
        row(ui, t.language, line, |ui| {
            let languages: Vec<(Option<Language>, &str)> =
                std::iter::once((None, t.language_system))
                    .chain(
                        Language::ALL
                            .into_iter()
                            .filter(|l| i18n::translated(*l) || s.language == Some(*l))
                            .map(|l| (Some(l), l.native_name())),
                    )
                    .collect();
            if languages.len() <= 4 {
                choice(ui, &mut s.language, &languages);
            } else {
                language_menu(ui, &mut s.language, &languages);
            }
        });
        separator(ui);
        row(ui, t.after_launch, None, |ui| {
            choice(
                ui,
                &mut s.after_launch,
                &[
                    (AfterLaunch::KeepOpen, t.after_keep),
                    (AfterLaunch::Minimize, t.after_minimize),
                    (AfterLaunch::Close, t.after_close),
                ],
            );
        });
        let minimized = s.after_launch == AfterLaunch::Minimize;
        let reopen = ui
            .add_enabled_ui(minimized, |ui| {
                widgets::check(ui, &mut s.reopen_after_game, t.reopen_after_game)
            })
            .inner;
        if !minimized {
            widgets::tip_disabled(reopen, t.reopen_needs_minimize);
        }
        separator(ui);
        widgets::check(ui, &mut s.show_nightly, t.show_nightly);
        hint(ui, t.show_nightly_hint);
    });
}

/// The launcher's updates: on or off, a check now, when the last one was, what it found.
fn updates_card(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    let can_replace = app.updater.can_replace();
    let checking = app.index_loading();
    let offered = app.launcher_offered().map(|e| e.version.clone());
    let latest = app
        .index
        .as_ref()
        .and_then(|i| i.latest(Channel::Stable))
        .map(|b| version_label(&b.version));
    let mut check = false;
    card(ui, t.settings_updates, |ui| {
        let found = match &offered {
            Some(version) => {
                RichText::new(fill(t.launcher_available, &[&selfupdate::shown(version)]))
                    .color(c::ACCENT_HI)
            }
            None if app.index.is_some() => theme::muted(t.launcher_up_to_date),
            None => theme::muted(t.never_checked),
        };
        row(ui, found, None, |ui| {
            check = ui
                .add_enabled(
                    !checking,
                    Button::new(if checking { t.checking } else { t.check_now })
                        .small()
                        .busy(checking),
                )
                .clicked();
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            match app.index_checked {
                Some(at) => {
                    let ago = i18n::ago(t, at);
                    widgets::when(ui, t, at, theme::faint(fill(t.last_check, &[&ago])));
                }
                None => {
                    ui.label(theme::faint(t.never_checked));
                }
            }
            if let Some(latest) = &latest {
                ui.label(theme::faint("·"));
                ui.label(theme::faint(fill(t.latest_game, &[latest])));
            }
        });
        separator(ui);
        let s = &mut app.config.settings;
        widgets::check(ui, &mut s.check_updates, t.auto_update);
        hint(
            ui,
            if can_replace {
                t.auto_update_hint
            } else {
                t.auto_update_unavailable
            },
        );
    });
    if check {
        app.refresh_index(&ctx);
        app.refresh_official(&ctx);
    }
}

/// What the launcher keeps: each version, its size and who uses it; the cache; the backups of
/// worlds. Unused versions and the cache can be given back; worlds never.
fn storage_card(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let language = app.language();
    let unused = app.unused_versions();
    let measuring = app.disk.measuring();
    let report = app.disk.usage.clone();
    let size_of = |version: &str| {
        report
            .as_ref()
            .and_then(|r| r.versions.get(version).copied())
    };
    let mut free_space = false;
    let mut clear = false;
    card(ui, t.settings_storage, |ui| {
        if report.is_none() && measuring {
            widgets::skeleton_lines(ui, 3, 20.0);
        }
        for version in &app.installed {
            let users: Vec<String> = app
                .config
                .installations
                .iter()
                .filter(|i| {
                    app.version_of(&i.id).as_deref() == Some(version.as_str())
                        || i.last_version.as_deref() == Some(version.as_str())
                })
                .map(|i| i.name.clone())
                .collect();
            let line = if users.is_empty() {
                t.used_by_nothing.to_string()
            } else {
                fill(t.used_by, &[&users.join(", ")])
            };
            row(ui, version_label(version), Some(theme::faint(line)), |ui| {
                match size_of(version) {
                    Some(size) => ui.label(theme::muted(theme::size(size, language))),
                    None => ui.label(theme::faint(t.measuring)),
                };
            });
        }
        // Removing asks first, in the window the Installations open too
        ui.horizontal(|ui| {
            let button = ui.add_enabled(!unused.is_empty(), Button::new(t.remove_unused).small());
            if widgets::tip_disabled(button, t.remove_unused_none).clicked() {
                free_space = true;
            }
        });
        separator(ui);
        let cache = report
            .as_ref()
            .map(|r| theme::size(r.cache, language))
            .unwrap_or_else(|| t.measuring.to_string());
        row(
            ui,
            format!("{} · {cache}", t.cache),
            Some(theme::faint(t.cache_hint)),
            |ui| {
                clear = ui.add(Button::new(t.clear_cache).small()).clicked();
            },
        );
        separator(ui);
        ui.label(RichText::new(t.world_backups).color(c::FG));
        match report.as_ref().map(|r| &r.backup_worlds) {
            Some(backups) if backups.is_empty() => {
                ui.label(theme::faint(t.no_backups));
            }
            Some(backups) => {
                let mut open = None;
                for backup in backups {
                    let name = app
                        .config
                        .get(&backup.installation)
                        .map(|i| i.name.clone())
                        .unwrap_or_else(|| backup.installation.clone());
                    let line = fill(
                        t.backup_copies,
                        &[
                            &theme::size(backup.size, language),
                            &backup.copies.to_string(),
                        ],
                    );
                    row(
                        ui,
                        format!("{} · {name}", backup.world),
                        Some(theme::faint(line)),
                        |ui| {
                            if ui.add(Button::new(t.open).small()).clicked() {
                                open = Some(
                                    app.layout
                                        .backups()
                                        .join(&backup.installation)
                                        .join(&backup.world),
                                );
                            }
                        },
                    );
                }
                if let Some(folder) = open {
                    app.reveal(&folder);
                }
            }
            None => {
                ui.label(theme::faint(t.measuring));
            }
        }
    });
    if free_space {
        app.dialog = Some(Dialog::FreeSpace(dialogs::FreeSpace { versions: unused }));
    }
    if clear {
        app.clear_cache();
    }
}

/// The launcher's folders, each with a way to open it.
fn files_card(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let mut open = None;
    card(ui, t.settings_folder, |ui| {
        let folders = [
            (t.launcher_folder, app.layout.home.clone()),
            (t.logs_folder, app.layout.logs()),
            (t.backups_folder, app.layout.backups()),
        ];
        for (n, (name, folder)) in folders.into_iter().enumerate() {
            if n > 0 {
                separator(ui);
            }
            row(
                ui,
                name,
                Some(theme::faint(folder.display().to_string())),
                |ui| {
                    if ui.add(Button::new(t.open).small()).clicked() {
                        open = Some(folder.clone());
                    }
                },
            );
        }
    });
    if let Some(folder) = open {
        let _ = std::fs::create_dir_all(&folder);
        app.reveal(&folder);
    }
}
