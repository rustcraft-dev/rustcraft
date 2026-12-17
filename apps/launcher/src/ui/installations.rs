//! The Installations tab: a toolbar (search, order, the channels shown, a new installation),
//! the shortcuts Stable and Nightly, then the player's installations as cards (a click opens
//! one, a double click plays it, or installs it when its version is not on the disk, a right
//! click or "…" shows its menu, a drag moves it), what the launcher's files take on the disk,
//! and the full-page form that makes or changes one.

use egui::{pos2, vec2, Align2, Rect, RichText, Sense, Ui, UiBuilder};

use super::{
    dialogs, motion,
    shell::GUTTER,
    theme::{self, c},
    widgets::{self, Button, Tone},
    App, Dialog, Sort, Tab,
};
use crate::{
    config::{BlockIcon, Installation, Track, WorldPolicy, Worlds},
    i18n::{self, fill},
    index::{version_label, Channel},
    install::Stage,
};

/// The installations the list shows: those whose name holds `query` (any case), of the
/// channels ticked, in the order asked. Never played ones come last when sorted by last played;
/// `Custom` keeps the order of `installations`. The shortcuts are listed apart ([`shortcuts`]).
pub fn visible<'a>(
    installations: &'a [Installation],
    query: &str,
    sort: Sort,
    stable: bool,
    nightly: bool,
) -> Vec<&'a Installation> {
    let query = query.trim().to_lowercase();
    let mut list: Vec<&Installation> = installations
        .iter()
        .filter(|i| !i.is_shortcut())
        .filter(|i| query.is_empty() || i.name.to_lowercase().contains(&query))
        .filter(|i| if i.is_nightly() { nightly } else { stable })
        .collect();
    sort_list(&mut list, sort);
    list
}

/// The shortcuts the list shows, Stable first: those of the channels ticked, and Nightly only
/// while the settings show the nightlies. The search leaves them: they are always there.
pub fn shortcuts(
    installations: &[Installation],
    stable: bool,
    nightly: bool,
    show_nightly: bool,
) -> Vec<&Installation> {
    let mut list: Vec<&Installation> = installations
        .iter()
        .filter(|i| i.is_shortcut())
        .filter(|i| {
            if i.is_nightly() {
                nightly && show_nightly
            } else {
                stable
            }
        })
        .collect();
    list.sort_by_key(|i| i.is_nightly());
    list
}

/// What a card's main button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardAction {
    Play,
    /// Its version is not on the disk: download it, without playing.
    Install,
    /// Its version is on its way: the download can be cancelled.
    Cancel,
    /// Its game runs.
    Playing,
    /// No version to run yet (the index not read).
    Nothing,
}

/// What the card of an installation offers, given the version it runs, whether that version is
/// on the disk or downloading, and whether its game runs. Only a version on the disk plays, and
/// only then is its folder offered.
pub fn card_action(
    version: Option<&str>,
    installed: &[String],
    downloading: bool,
    running: bool,
) -> CardAction {
    match version {
        _ if running => CardAction::Playing,
        None => CardAction::Nothing,
        Some(_) if downloading => CardAction::Cancel,
        Some(v) if installed.iter().any(|i| i == v) => CardAction::Play,
        Some(_) => CardAction::Install,
    }
}

impl App {
    /// What the card of installation `installation` offers now.
    fn card_action(&self, installation: &Installation) -> CardAction {
        let version = self.version_of(&installation.id);
        let downloading = version
            .as_deref()
            .is_some_and(|v| self.download_of(v).is_some());
        // A shortcut plays in the installation of its version
        let running = self.game_of(&installation.id).is_some()
            || (installation.is_shortcut()
                && version.as_deref().is_some_and(|v| {
                    self.games.iter().any(|g| {
                        g.version == v
                            && self
                                .config
                                .get(&g.installation)
                                .is_some_and(|i| i.track == Track::Fixed(v.to_string()))
                    })
                }));
        card_action(version.as_deref(), &self.installed, downloading, running)
    }
}

/// The main action of a card, by its button or a double click.
fn act(app: &mut App, ctx: &egui::Context, installation: &Installation) {
    match app.card_action(installation) {
        CardAction::Play => app.play(ctx, &installation.id),
        CardAction::Install => app.install(ctx, &installation.id),
        CardAction::Cancel => {
            if let Some(version) = app.version_of(&installation.id) {
                app.cancel_download(&version);
            }
        }
        CardAction::Playing | CardAction::Nothing => {}
    }
}

fn sort_list(list: &mut [&Installation], sort: Sort) {
    match sort {
        Sort::LastPlayed => list.sort_by_key(|i| std::cmp::Reverse(i.last_played)),
        Sort::Name => list.sort_by_key(|i| i.name.to_lowercase()),
        Sort::Custom => {}
    }
}

/// Moves the installation shown at `from` to the gap `to` (0 to the number shown) among those
/// `shown` (their ids, in the order shown under `sort`), and makes that the player's order: the
/// list is first put in the order it was shown, and those not shown (searched or filtered out)
/// keep their places.
pub fn move_shown(
    installations: &mut Vec<Installation>,
    sort: Sort,
    shown: &[String],
    from: usize,
    to: usize,
) {
    if from >= shown.len() {
        return;
    }
    let mut all: Vec<&Installation> = installations.iter().collect();
    sort_list(&mut all, sort);
    let mut ordered: Vec<Installation> = all.into_iter().cloned().collect();
    let mut moved: Vec<String> = shown.to_vec();
    let item = moved.remove(from);
    let to = if to > from { to - 1 } else { to };
    moved.insert(to.min(moved.len()), item);
    let slots: Vec<usize> = ordered
        .iter()
        .enumerate()
        .filter(|(_, i)| shown.contains(&i.id))
        .map(|(n, _)| n)
        .collect();
    let take = |id: &String| installations.iter().find(|i| &i.id == id).cloned();
    for (slot, id) in slots.into_iter().zip(&moved) {
        if let Some(installation) = take(id) {
            ordered[slot] = installation;
        }
    }
    *installations = ordered;
}

/// How long a click on a card waits for a second one (a double click plays) before it opens
/// the card.
const DOUBLE_CLICK: f64 = 0.3;

pub fn tab(app: &mut App, ui: &mut Ui, rect: Rect) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    // A click on a card that no second click followed: the card opens
    let pending_id = egui::Id::unique("card-click");
    let now = ctx.input(|i| i.time);
    if let Some((id, at)) = ctx.data(|d| d.get_temp::<(String, f64)>(pending_id)) {
        if now - at >= DOUBLE_CLICK {
            ctx.data_mut(|d| d.remove::<(String, f64)>(pending_id));
            if let Some(installation) = app.config.get(&id).cloned() {
                if !installation.is_shortcut() {
                    app.form = Some(Draft::edit(app, &installation));
                    return;
                }
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                DOUBLE_CLICK - (now - at),
            ));
        }
    }
    if app.older_open {
        return super::older::page(app, ui, rect);
    }
    let inner = Rect::from_min_max(
        pos2(rect.left() + GUTTER, rect.top() + 20.0),
        pos2(rect.right() - GUTTER, rect.bottom() - 16.0),
    );
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        toolbar(app, ui);
        ui.add_space(14.0);
        // The older versions have a check of their own: the stable one is for the others
        let list = visible(
            &app.config.installations,
            &app.search,
            app.config.sort,
            true,
            app.list_nightly,
        )
        .into_iter()
        .filter(|i| {
            if app.runs_older(i) {
                app.list_older
            } else {
                i.is_nightly() || app.list_stable
            }
        })
        .cloned()
        .collect::<Vec<_>>();
        let shortcut_list = shortcuts(
            &app.config.installations,
            app.list_stable,
            app.list_nightly,
            app.config.settings.show_nightly,
        )
        .into_iter()
        .cloned()
        .collect::<Vec<_>>();
        let stale = app.stale_nightlies();
        let storage = 62.0;
        let height = (ui.available_height() - storage - 12.0).max(80.0);
        let (card, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(card, 0.0, c::SURFACE);
        painter.rect_stroke(
            card,
            0.0,
            egui::Stroke::new(2.0, c::LINE),
            egui::StrokeKind::Inside,
        );
        let inside = card.shrink(2.0);
        ui.scope_builder(UiBuilder::new().max_rect(inside), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("installations")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if !shortcut_list.is_empty() || app.list_older {
                        section(ui, t.section_shortcuts, |_| {});
                        for (n, shortcut) in shortcut_list.iter().enumerate() {
                            row(
                                app,
                                ui,
                                shortcut,
                                n + 1 < shortcut_list.len() || app.list_older,
                            );
                        }
                        if app.list_older {
                            super::older::shortcut(app, ui);
                        }
                    }
                    section(ui, t.section_installations, |ui| {
                        if stale.is_empty() {
                            return;
                        }
                        let label = match stale.len() {
                            1 => t.remove_old_nightly.to_string(),
                            n => fill(t.remove_old_nightlies, &[&n.to_string()]),
                        };
                        let offer = ui.add(Button::new(label).small());
                        super::snapshots::mark(ui.ctx(), "stale-nightlies", offer.rect.center());
                        if widgets::tip(offer, t.remove_old_nightlies_hint).clicked() {
                            app.dialog = Some(Dialog::RemoveNightlies(stale.clone()));
                        }
                    });
                    let mut rows = Vec::with_capacity(list.len());
                    let mut dragging = None;
                    let mut dropped = None;
                    for (n, installation) in list.iter().enumerate() {
                        let (rect, drag) = row(app, ui, installation, n + 1 < list.len());
                        if n == 0 {
                            let ctx = ui.ctx();
                            super::snapshots::mark(ctx, "card", rect.center());
                            let more = pos2(rect.right() - 14.0 - 18.0, rect.center().y);
                            super::snapshots::mark(ctx, "card-more", more);
                        }
                        rows.push(rect);
                        match drag {
                            Drag::None => {}
                            Drag::Moving => dragging = Some(n),
                            Drag::Dropped => dropped = Some(n),
                        }
                    }
                    if list.is_empty() {
                        ui.add_space(20.0);
                        let none = app.config.installations.iter().all(|i| i.is_shortcut());
                        let empty = if none {
                            t.no_installation_yet
                        } else {
                            t.no_installation_found
                        };
                        ui.vertical_centered(|ui| ui.label(theme::muted(empty)));
                    }
                    let pointer = ui.ctx().pointer_interact_pos();
                    let gap = |y: f32| rows.iter().filter(|r| r.center().y < y).count();
                    if let (Some(from), Some(pointer)) = (dragging, pointer) {
                        // Where it would go: a line in the accent colour between two cards
                        let to = gap(pointer.y);
                        let y = match to {
                            0 => rows[0].top() + 1.0,
                            n => rows[n - 1].bottom() - 1.0,
                        };
                        if to != from && to != from + 1 {
                            ui.painter().rect_filled(
                                Rect::from_min_max(
                                    pos2(rows[0].left() + 8.0, y - 1.5),
                                    pos2(rows[0].right() - 8.0, y + 1.5),
                                ),
                                0.0,
                                c::ACCENT,
                            );
                        }
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    }
                    if let (Some(from), Some(pointer)) = (dropped, pointer) {
                        let to = gap(pointer.y);
                        if to != from && to != from + 1 {
                            let shown: Vec<String> = list.iter().map(|i| i.id.clone()).collect();
                            move_shown(
                                &mut app.config.installations,
                                app.config.sort,
                                &shown,
                                from,
                                to,
                            );
                            app.config.sort = Sort::Custom;
                            app.save();
                        }
                    }
                });
        });
        ui.add_space(12.0);
        storage_gauge(app, ui);
    });
}

/// The title of a part of the list, with `extra` at its right.
fn section(ui: &mut Ui, title: &str, extra: impl FnOnce(&mut Ui)) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, c::INSET);
    ui.painter().rect_filled(
        Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.max),
        0.0,
        c::LINE_SOFT,
    );
    ui.painter().text(
        pos2(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        title.to_uppercase(),
        theme::medium_font(12.0),
        c::MUTED,
    );
    let right = Rect::from_min_max(
        pos2(rect.center().x, rect.top()),
        pos2(rect.right() - 14.0, rect.bottom()),
    );
    // A child that takes no room: the cards go on under the title
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(right)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    extra(&mut child);
}

fn toolbar(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    // One row when the window is wide enough, else the order and the channels under the search
    let wide = ui.available_width() >= 840.0;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        widgets::field(ui, &mut app.search, t.search_installations, 220.0);
        if wide {
            ui.add_space(8.0);
            order_and_channels(app, ui);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(Button::primary(t.new_installation)).clicked() {
                app.form = Some(Draft::new(app));
            }
        });
    });
    if !wide {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            order_and_channels(app, ui);
        });
    }
}

/// The order of the list, and the channels it shows.
fn order_and_channels(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    ui.label(theme::muted(t.sort_by));
    let choices = [
        (Sort::LastPlayed, t.sort_last_played),
        (Sort::Name, t.sort_name),
        (Sort::Custom, t.sort_custom),
    ];
    let current = choices
        .iter()
        .find(|(sort, _)| *sort == app.config.sort)
        .map_or(t.sort_last_played, |(_, label)| label);
    let sort = ui.add(Button::new(format!("{current}  ▾")).small());
    super::snapshots::mark(ui.ctx(), "sort", sort.rect.center());
    let shown = egui::Popup::menu(&sort)
        .width(sort.rect.width().max(180.0))
        .frame(widgets::menu_frame())
        .show(|ui| {
            for (choice, label) in choices {
                if widgets::menu_item(ui, label, false).clicked() && app.config.sort != choice {
                    app.config.sort = choice;
                    app.save();
                }
            }
        });
    widgets::opening(ui.ctx(), shown, false);
    ui.add_space(8.0);
    widgets::check(ui, &mut app.list_stable, t.channel_stable);
    widgets::check(ui, &mut app.list_nightly, t.channel_nightly);
    widgets::check(ui, &mut app.list_older, t.older_versions);
}

/// The line under an installation's name: the version it runs, whether it is on disk, and when
/// it was played; or how far its download is.
fn state_line(app: &App, installation: &Installation) -> String {
    let t = app.t;
    let version = app.version_of(&installation.id);
    if let Some(download) = version.as_deref().and_then(|v| app.download_of(v)) {
        let state = match download.progress.stage() {
            Stage::Verifying => t.stage_verify.to_string(),
            Stage::Unpacking => t.stage_unpack.to_string(),
            _ => fill(
                t.downloading_percent,
                &[&format!("{:.0}", download.progress.fraction() * 100.0)],
            ),
        };
        return format!(
            "{} · {state}",
            version.as_deref().map(version_label).unwrap_or_default()
        );
    }
    let played = installation
        .last_played
        .map(|at| fill(t.last_played, &[&i18n::ago(t, at)]))
        .unwrap_or_else(|| t.never_played.into());
    match version {
        Some(version) if installation.is_shortcut() => {
            let disk = if app.installed.contains(&version) {
                t.installed
            } else {
                t.not_downloaded
            };
            format!("{} · {disk}", version_label(&version))
        }
        Some(version) => {
            let disk = if app.installed.contains(&version) {
                t.installed.to_string()
            } else {
                app.download_size(&version)
                    .map(|size| fill(t.size_to_download, &[&theme::size(size, app.language())]))
                    .unwrap_or_else(|| t.not_downloaded.to_string())
            };
            format!("{} · {disk} · {played}", version_label(&version))
        }
        None if installation.is_shortcut() => t.no_version_yet.to_string(),
        None => format!("{} · {played}", t.no_version_yet),
    }
}

/// The second line of a card: what its folder takes and holds, and whose folder it is.
fn folder_line(app: &App, installation: &Installation) -> String {
    let t = app.t;
    let folder = app.config.game_folder(&app.layout, installation);
    let mut parts = Vec::new();
    if let Some(measured) = app.disk.usage.as_ref().and_then(|u| u.folder(&folder)) {
        // A folder of a few settings files is not worth a "0.0 MB"
        if measured.size >= 50_000 {
            parts.push(theme::size(measured.size, app.language()));
        }
        parts.push(match measured.worlds.len() {
            0 => t.no_worlds.to_string(),
            1 => t.one_world.to_string(),
            n => fill(t.n_worlds, &[&n.to_string()]),
        });
    }
    let sharers = dialogs::sharers(app, &installation.id);
    parts.push(match &installation.worlds {
        Worlds::Default => t.card_folder_default.to_string(),
        Worlds::SharedWith(other) => fill(
            t.card_folder_shared_with,
            &[&app
                .config
                .get(other)
                .map_or_else(|| other.clone(), |i| i.name.clone())],
        ),
        Worlds::Own if sharers > 0 => fill(t.card_folder_shared_by, &[&sharers.to_string()]),
        Worlds::Own => t.card_folder_own.to_string(),
    });
    parts.join(" · ")
}

/// What a card's drag did this frame.
enum Drag {
    None,
    Moving,
    Dropped,
}

/// The height of a card.
const CARD: f32 = 78.0;

/// An installation's card: its icon, name, channel, version and folder. Paints within `rect`;
/// `hover` lights it.
fn paint_card(app: &App, ui: &Ui, rect: Rect, installation: &Installation, hover: f32) -> bool {
    let t = app.t;
    let painter = ui.painter();
    if hover > 0.0 {
        painter.rect_filled(rect, 0.0, theme::alpha(c::SURFACE_2, 0.8 * hover));
    }
    let icon = Rect::from_min_size(
        pos2(rect.left() + 14.0, rect.center().y - 22.0),
        vec2(44.0, 44.0),
    );
    widgets::slot(painter, icon, installation.icon());
    let text = Rect::from_min_max(pos2(icon.right() + 14.0, rect.top()), rect.max);
    let clipped = painter.with_clip_rect(text);
    let older = app.runs_older(installation);
    let tone = if older {
        Tone::Accent
    } else if installation.is_nightly() {
        Tone::Mode
    } else {
        Tone::Ok
    };
    // A shortcut's name says its channel; an installation's says its channel in a pill, an
    // older version that it plays alone
    let label = match (installation.is_shortcut(), installation.is_nightly()) {
        (true, _) => None,
        _ if older => Some(t.solo),
        (false, true) => Some(t.channel_nightly),
        (false, false) => Some(t.channel_stable),
    };
    // The name, cut to leave room for the pill after it
    let pill = label.map_or(0.0, |label| {
        painter
            .layout_no_wrap(label.to_string(), theme::medium_font(12.0), c::FG)
            .size()
            .x
            + 29.0
    });
    let (name, cut) = widgets::fit(
        &clipped,
        &installation.name,
        theme::medium_font(15.0),
        c::FG_STRONG,
        (text.width() - pill - 10.0).max(40.0),
    );
    let name_width = name.size().x;
    clipped.galley(pos2(text.left(), rect.top() + 12.0), name, c::FG_STRONG);
    if let Some(label) = label {
        widgets::paint_pill(
            &clipped,
            pos2(text.left() + name_width + 10.0, rect.top() + 12.0),
            label,
            tone,
        );
    }
    for (n, (line, color)) in [
        (state_line(app, installation), c::MUTED),
        (folder_line(app, installation), c::FAINT),
    ]
    .into_iter()
    .enumerate()
    {
        let (galley, _) =
            widgets::fit(&clipped, &line, theme::body_font(13.0), color, text.width());
        clipped.galley(
            pos2(text.left(), rect.top() + 37.0 + n as f32 * 18.0),
            galley,
            color,
        );
    }
    cut
}

fn row(app: &mut App, ui: &mut Ui, installation: &Installation, line_under: bool) -> (Rect, Drag) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    // The shortcuts keep their place: they are not dragged
    let sense = if installation.is_shortcut() {
        Sense::click()
    } else {
        Sense::click_and_drag()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), CARD), sense);
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &installation.name));
    let focus_id = response.id.with("buttons-focused");
    let focused = ctx.data(|d| d.get_temp::<bool>(focus_id)).unwrap_or(false);
    let dragged = response.dragged();
    let hover = motion::hover(
        &ctx,
        response.id,
        response.contains_pointer() || focused || dragged,
    );
    if response.hovered() && !dragged {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if line_under {
        ui.painter().rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.max),
            0.0,
            c::LINE_SOFT,
        );
    }
    // The buttons, at the right under the pointer: the text keeps clear of them then
    let buttons = 96.0 + 8.0 + 36.0 + 8.0 + 36.0 + 14.0;
    let text_rect = Rect::from_min_max(
        rect.min,
        pos2(rect.right() - buttons * hover - 10.0, rect.bottom()),
    );
    let cut = {
        let mut ui = ui.new_child(UiBuilder::new().max_rect(rect));
        if dragged {
            ui.multiply_opacity(0.55);
        }
        paint_card(app, &ui, text_rect, installation, hover)
    };
    let response = if installation.is_shortcut() {
        widgets::tip(response, t.shortcut_hint)
    } else if cut {
        widgets::tip(response, &installation.name)
    } else {
        response
    };

    let action = app.card_action(installation);
    let right = rect.right() - 14.0;
    let more_rect =
        Rect::from_min_size(pos2(right - 36.0, rect.center().y - 18.0), vec2(36.0, 36.0));
    let folder_rect = more_rect.translate(vec2(-44.0, 0.0));
    let play_rect = Rect::from_min_max(
        pos2(folder_rect.left() - 8.0 - 96.0, folder_rect.top()),
        pos2(folder_rect.left() - 8.0, folder_rect.bottom()),
    );
    let has_folder = matches!(action, CardAction::Play | CardAction::Playing);
    // Without the folder's button, the main one takes its place beside "…"
    let play_rect = if has_folder {
        play_rect
    } else {
        play_rect.translate(vec2(folder_rect.width() + 8.0, 0.0))
    };
    let mut any_focus = false;
    let mut buttons_ui = ui.new_child(UiBuilder::new().max_rect(rect));
    buttons_ui.multiply_opacity(hover);
    // Only a version on the disk plays, and opens its folder; else the main button installs it
    let main = match action {
        CardAction::Play => Some(Button::primary(t.play_short)),
        CardAction::Playing => Some(Button::primary(t.playing_short)),
        CardAction::Install => Some(Button::primary(t.install_version)),
        CardAction::Cancel => Some(Button::new(t.cancel)),
        CardAction::Nothing => None,
    };
    if let Some(button) = main {
        let main = buttons_ui.put(play_rect, button.min_size(play_rect.size()));
        any_focus |= main.has_focus();
        if main.clicked() {
            act(app, &ctx, installation);
        }
    }
    if has_folder {
        let folder = app.config.game_folder(&app.layout, installation);
        let open = buttons_ui.put(folder_rect, |ui: &mut Ui| {
            widgets::glyph_button(ui, Some(&widgets::GLYPH_FOLDER), "", t.open_folder)
        });
        any_focus |= open.has_focus();
        if open.clicked() {
            let _ = std::fs::create_dir_all(&folder);
            app.reveal(&folder);
        }
    }
    let more = buttons_ui.put(more_rect, |ui: &mut Ui| {
        widgets::glyph_button(ui, None, "…", t.more_actions)
    });
    any_focus |= more.has_focus();
    ctx.data_mut(|d| d.insert_temp(focus_id, any_focus));
    let shown = egui::Popup::menu(&more)
        .width(200.0)
        .frame(widgets::menu_frame())
        .show(|ui| card_menu(app, ui, installation));
    widgets::opening(&ctx, shown, false);
    let shown = egui::Popup::context_menu(&response)
        .width(200.0)
        .frame(widgets::menu_frame())
        .show(|ui| card_menu(app, ui, installation));
    widgets::opening(&ctx, shown, false);

    // A click opens the card, unless a second one follows: that one plays, or installs a
    // version not on the disk (a download under way goes on)
    let pending_id = egui::Id::unique("card-click");
    if response.double_clicked() {
        ctx.data_mut(|d| d.remove::<(String, f64)>(pending_id));
        if action != CardAction::Cancel {
            act(app, &ctx, installation);
        }
    } else if response.clicked() && !installation.is_shortcut() {
        let now = ctx.input(|i| i.time);
        ctx.data_mut(|d| d.insert_temp(pending_id, (installation.id.clone(), now)));
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(DOUBLE_CLICK));
    }
    let drag = if response.drag_stopped() {
        Drag::Dropped
    } else if dragged {
        Drag::Moving
    } else {
        Drag::None
    };
    (rect, drag)
}

/// The menu of a card: by "…" or a right click.
fn card_menu(app: &mut App, ui: &mut Ui, installation: &Installation) {
    let t = app.t;
    ui.set_min_width(180.0);
    let ctx = ui.ctx().clone();
    let action = app.card_action(installation);
    let main = match action {
        CardAction::Play => Some(t.play_short),
        CardAction::Install => Some(t.install_version),
        CardAction::Cancel => Some(t.cancel),
        CardAction::Playing | CardAction::Nothing => None,
    };
    if let Some(label) = main {
        if widgets::menu_item(ui, label, false).clicked() {
            act(app, &ctx, installation);
        }
    }
    let shortcut = installation.is_shortcut();
    if !shortcut && widgets::menu_item(ui, t.edit, false).clicked() {
        app.form = Some(Draft::edit(app, installation));
    }
    if !shortcut && widgets::menu_item(ui, t.duplicate, false).clicked() {
        duplicate(app, installation);
    }
    if matches!(action, CardAction::Play | CardAction::Playing)
        && widgets::menu_item(ui, t.open_folder, false).clicked()
    {
        let folder = app.config.game_folder(&app.layout, installation);
        let _ = std::fs::create_dir_all(&folder);
        app.reveal(&folder);
    }
    if !shortcut && widgets::menu_item(ui, t.delete, true).clicked() {
        app.dialog = Some(Dialog::Delete(dialogs::Delete {
            id: installation.id.clone(),
            worlds_too: false,
        }));
    }
}

/// What the launcher's files take: a bar split between the versions, the worlds and the backups,
/// and "Make room", which removes the versions no installation uses.
fn storage_gauge(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let language = app.language();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 50.0), Sense::hover());
    let painter = ui.painter().clone();
    let button_width = 150.0;
    let bar = Rect::from_min_max(
        pos2(rect.left(), rect.top() + 6.0),
        pos2(rect.right() - button_width - 16.0, rect.top() + 18.0),
    );
    painter.rect_filled(bar, 0.0, c::INSET);
    painter.rect_stroke(
        bar,
        0.0,
        egui::Stroke::new(2.0, c::LINE),
        egui::StrokeKind::Inside,
    );
    let parts = app.disk.usage.as_ref().map(|u| {
        [
            (t.storage_versions, u.versions_size(), c::ACCENT),
            (t.storage_worlds, u.worlds_size(), c::OK_DOT),
            (t.storage_backups, u.backups, c::MODE),
        ]
    });
    match &parts {
        Some(parts) => {
            let total: u64 = parts.iter().map(|p| p.1).sum::<u64>().max(1);
            let inner = bar.shrink(3.0);
            let mut x = inner.left();
            for (_, size, color) in parts {
                let width = inner.width() * (*size as f32 / total as f32);
                let to = motion::value(
                    ui.ctx(),
                    egui::Id::unique(("storage", color.to_array())),
                    x + width,
                    motion::SLIDE,
                );
                if to - x >= 1.0 {
                    painter.rect_filled(
                        Rect::from_min_max(pos2(x, inner.top()), pos2(to, inner.bottom())),
                        0.0,
                        *color,
                    );
                }
                x = to;
            }
            // The legend under the bar
            let mut at = bar.left();
            for (label, size, color) in parts {
                widgets::dot(&painter, pos2(at + 4.0, bar.bottom() + 17.0), *color);
                let text = format!("{label} {}", theme::size(*size, language));
                let galley = painter.layout_no_wrap(text, theme::body_font(12.5), c::FG_2);
                let width = galley.size().x;
                painter.galley(pos2(at + 13.0, bar.bottom() + 9.0), galley, c::FG_2);
                at += 13.0 + width + 18.0;
            }
        }
        None => {
            painter.text(
                pos2(bar.left(), bar.bottom() + 17.0),
                Align2::LEFT_CENTER,
                t.measuring,
                theme::body_font(12.5),
                c::FAINT,
            );
        }
    }
    let unused = app.unused_versions();
    let button = Rect::from_min_max(
        pos2(rect.right() - button_width, rect.top()),
        pos2(rect.right(), rect.top() + 32.0),
    );
    let response = ui.put(button, |ui: &mut Ui| {
        ui.add_enabled(
            !unused.is_empty(),
            Button::new(t.free_space).small().min_size(button.size()),
        )
    });
    let response = widgets::tip_disabled(response, t.free_space_nothing);
    let response = if unused.is_empty() {
        response
    } else {
        widgets::tip(
            response,
            &fill(t.free_space_hint, &[&unused.len().to_string()]),
        )
    };
    if response.clicked() {
        app.dialog = Some(Dialog::FreeSpace(dialogs::FreeSpace { versions: unused }));
    }
}

fn duplicate(app: &mut App, installation: &Installation) {
    let mut copy = installation.clone();
    copy.name = fill(app.t.copy_of, &[&installation.name]);
    copy.id = app.config.new_id(&copy.name);
    copy.last_played = None;
    // The copy plays the same worlds rather than an empty folder
    if copy.worlds == Worlds::Own {
        copy.worlds = Worlds::SharedWith(installation.id.clone());
    }
    app.config.installations.push(copy);
    app.save();
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorldsKind {
    Own,
    CopyFromGame,
    Share,
    Default,
}

/// An installation being made or changed.
pub struct Draft {
    /// The id of the installation changed, `None` for a new one.
    pub editing: Option<String>,
    pub name: String,
    pub icon: BlockIcon,
    /// The version it runs: an installation is fixed on one (Stable and Nightly are
    /// shortcuts, never made here).
    pub fixed: String,
    pub worlds: WorldsKind,
    pub share_with: String,
    pub args: String,
    pub policy: WorldPolicy,
    /// Whether the further options are open.
    pub more: bool,
    /// What the installation was when the form opened: the form is changed while it differs.
    original: Option<Values>,
    /// Delete was pressed once: the form asks, in place, before it goes.
    pub confirm_delete: bool,
    /// Its own folder goes with it, worlds and all.
    pub delete_worlds: bool,
    /// The question of Delete just came: the page scrolls to it.
    pub reveal_delete: bool,
}

/// What a draft would save: two drafts of the same values change nothing.
type Values = (
    String,
    BlockIcon,
    String,
    WorldsKind,
    String,
    String,
    WorldPolicy,
);

impl Draft {
    pub fn new(app: &App) -> Self {
        Self {
            editing: None,
            name: app.t.new_installation_name.into(),
            icon: BlockIcon::Planks,
            // The newest release, else the newest build there is
            fixed: {
                let builds = app.builds();
                let runnable = |b: &&crate::index::Build| b.file().is_some();
                builds
                    .iter()
                    .filter(runnable)
                    .find(|b| b.channel == Channel::Stable)
                    .or(builds.iter().find(runnable))
                    .map(|b| b.version.clone())
                    .unwrap_or_default()
            },
            worlds: WorldsKind::Own,
            share_with: app
                .config
                .installations
                .first()
                .map(|i| i.id.clone())
                .unwrap_or_default(),
            args: String::new(),
            policy: WorldPolicy::Ask,
            more: false,
            original: None,
            confirm_delete: false,
            delete_worlds: false,
            reveal_delete: false,
        }
    }

    pub fn edit(app: &App, installation: &Installation) -> Self {
        let mut draft = Self::new(app);
        draft.editing = Some(installation.id.clone());
        draft.name = installation.name.clone();
        draft.icon = installation.icon();
        // A shortcut has no form; the version it runs now stands in, should one come here
        draft.fixed = crate::config::resolve(installation, app.index.as_ref()).unwrap_or_default();
        draft.worlds = match &installation.worlds {
            Worlds::Own => WorldsKind::Own,
            Worlds::Default => WorldsKind::Default,
            Worlds::SharedWith(other) => {
                draft.share_with = other.clone();
                WorldsKind::Share
            }
        };
        draft.args = installation.args.clone();
        draft.policy = installation.world_policy;
        draft.more = !draft.args.is_empty() || draft.policy != WorldPolicy::Ask;
        draft.original = Some(draft.values());
        draft
    }

    fn values(&self) -> Values {
        (
            self.name.trim().to_string(),
            self.icon,
            self.fixed.clone(),
            self.worlds,
            if self.worlds == WorldsKind::Share {
                self.share_with.clone()
            } else {
                String::new()
            },
            self.args.trim().to_string(),
            self.policy,
        )
    }

    /// Whether saving would change something: always for a new installation.
    pub fn changed(&self) -> bool {
        self.original.as_ref() != Some(&self.values())
    }

    pub fn track(&self) -> Track {
        Track::Fixed(self.fixed.clone())
    }

    pub fn valid(&self) -> bool {
        !self.name.trim().is_empty() && !self.fixed.is_empty()
    }
}

/// Closes the page of an installation, as its Close does: only while nothing is changed. A
/// change stays, with its bar to save or cancel it.
pub fn close_unchanged(form: &mut Option<Draft>) {
    if form.as_ref().is_some_and(|draft| !draft.changed()) {
        *form = None;
    }
}

/// What the form does once its buttons and keys are read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Keep,
    Cancel,
    Save,
    Delete,
}

/// The height of the bar of the changes not saved.
const UNSAVED_BAR: f32 = 60.0;

/// What Enter (`enter`) or Escape does in the form: Enter saves a change that can be saved,
/// Escape leaves without saving. A widget that has the keyboard keeps it (Escape first leaves a
/// field), but Enter in a field saves.
///
/// `focus`: `None` when no widget has the keyboard, `Some(true)` for a field, `Some(false)` for a
/// button (which Enter presses itself).
fn form_key(enter: bool, changed: bool, valid: bool, focus: Option<bool>) -> Outcome {
    match focus {
        Some(false) => Outcome::Keep,
        Some(true) if !enter => Outcome::Keep,
        _ if enter && changed && valid => Outcome::Save,
        _ if enter => Outcome::Keep,
        _ => Outcome::Cancel,
    }
}

/// The form of an installation over the whole tab, and under it the bar of its changes, which
/// comes up as soon as something differs.
pub fn form_page(app: &mut App, ui: &mut Ui, rect: Rect) {
    let Some(mut draft) = app.form.take() else {
        return;
    };
    let ctx = ui.ctx().clone();
    let changed = draft.changed();
    let mut outcome = Outcome::Keep;
    // The keys, unless a window or a menu is over the form
    if app.dialog.is_none() && !egui::Popup::is_any_open(&ctx) {
        let (enter, escape) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Enter) && i.modifiers.is_none(),
                i.key_pressed(egui::Key::Escape),
            )
        });
        let focus = ctx.memory(|m| m.focused()).map(|_| ctx.text_edit_focused());
        if enter || escape {
            outcome = form_key(enter, changed, draft.valid(), focus);
        }
    }

    let shown = motion::toggle(&ctx, egui::Id::unique("unsaved-bar"), changed, motion::PAGE);
    let bar = Rect::from_min_size(
        pos2(rect.left(), rect.bottom() - UNSAVED_BAR * shown),
        vec2(rect.width(), UNSAVED_BAR),
    );
    let body = Rect::from_min_max(rect.min, pos2(rect.right(), bar.top()));
    let inner = Rect::from_min_max(
        pos2(body.left() + GUTTER, body.top() + 24.0),
        pos2(body.right() - GUTTER, body.bottom()),
    );
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(("installation-form", draft.editing.clone()))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let picked = form(app, ui, &mut draft);
                if picked != Outcome::Keep {
                    outcome = picked;
                }
                ui.add_space(24.0);
            });
    });
    if shown > 0.0 {
        let picked = unsaved_bar(app, ui, bar, &draft, shown);
        if picked != Outcome::Keep {
            outcome = picked;
        }
    }
    match outcome {
        Outcome::Keep => app.form = Some(draft),
        Outcome::Cancel => {}
        Outcome::Save => {
            if draft.valid() {
                apply(app, &ctx, &draft);
            } else {
                app.form = Some(draft);
            }
        }
        Outcome::Delete => {
            if let Some(id) = draft.editing.clone() {
                let own = app.config.get(&id).is_some_and(|i| i.worlds == Worlds::Own);
                dialogs::delete_installation(app, &id, own && draft.delete_worlds);
            }
        }
    }
}

/// The bar of the changes not saved, at the foot of the tab: what it is, Cancel, and Save (or
/// Create).
fn unsaved_bar(app: &App, ui: &mut Ui, bar: Rect, draft: &Draft, shown: f32) -> Outcome {
    let t = app.t;
    let mut outcome = Outcome::Keep;
    let painter = ui.painter();
    painter.rect_filled(bar, 0.0, c::SURFACE);
    painter.rect_filled(
        Rect::from_min_size(bar.min, vec2(bar.width(), 2.0)),
        0.0,
        c::ACCENT_EDGE,
    );
    let inner = Rect::from_min_max(
        pos2(bar.left() + GUTTER, bar.top() + 2.0),
        pos2(bar.right() - GUTTER, bar.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.multiply_opacity(shown);
            ui.spacing_mut().item_spacing.x = 10.0;
            widgets::dot(
                ui.painter(),
                pos2(inner.left() + 4.0, inner.center().y),
                c::ACCENT,
            );
            ui.add_space(14.0);
            let (title, hint) = if draft.editing.is_some() {
                (t.unsaved_changes, t.unsaved_keys)
            } else {
                (t.new_installation_unsaved, t.create_keys)
            };
            ui.label(
                RichText::new(title)
                    .font(theme::medium_font(14.0))
                    .color(c::FG_STRONG),
            );
            ui.label(theme::faint(hint).size(12.5));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let save = if draft.editing.is_some() {
                    t.save
                } else {
                    t.create
                };
                let button = ui.add_enabled(
                    draft.valid(),
                    Button::primary(save).min_size(vec2(110.0, 36.0)),
                );
                if button.clicked() {
                    outcome = Outcome::Save;
                }
                if ui.add(Button::new(t.cancel)).clicked() {
                    outcome = Outcome::Cancel;
                }
            });
        },
    );
    outcome
}

/// The form of an installation: a live look at its card, its icon, its fields, and at its foot
/// Delete (asking in place) or Close.
fn form(app: &mut App, ui: &mut Ui, draft: &mut Draft) -> Outcome {
    let t = app.t;
    ui.label(theme::heading(if draft.editing.is_some() {
        t.edit_installation
    } else {
        t.new_installation
    }));
    ui.add_space(14.0);
    preview(app, ui, draft);
    ui.add_space(20.0);
    let mut outcome = Outcome::Keep;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 32.0;
        ui.vertical(|ui| {
            ui.set_width(200.0);
            icon_picker(app, ui, draft);
        });
        ui.vertical(|ui| {
            ui.set_max_width(560.0_f32.min(ui.available_width()));
            fields(app, ui, draft);
            ui.add_space(20.0);
            outcome = foot(app, ui, draft);
        });
    });
    outcome
}

/// The installation as the draft would make it.
fn installation_of(app: &App, draft: &Draft) -> Installation {
    let existing = draft.editing.as_ref().and_then(|id| app.config.get(id));
    Installation {
        id: draft
            .editing
            .clone()
            .unwrap_or_else(|| app.config.new_id(&draft.name)),
        name: if draft.name.trim().is_empty() {
            app.t.new_installation_name.to_string()
        } else {
            draft.name.trim().to_string()
        },
        icon: Some(draft.icon),
        track: draft.track(),
        worlds: worlds_of(draft),
        last_played: existing.and_then(|i| i.last_played),
        last_version: existing.and_then(|i| i.last_version.clone()),
        args: draft.args.clone(),
        world_policy: draft.policy,
    }
}

/// The card the installation will have in the list, as the form changes it.
fn preview(app: &App, ui: &mut Ui, draft: &Draft) {
    let installation = installation_of(app, draft);
    let width = ui.available_width().min(200.0 + 32.0 + 560.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, CARD), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, c::SURFACE);
    painter.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, c::LINE),
        egui::StrokeKind::Inside,
    );
    paint_card(app, ui, rect.shrink(2.0), &installation, 0.0);
}

fn icon_picker(app: &App, ui: &mut Ui, draft: &mut Draft) {
    let t = app.t;
    let (big, _) = ui.allocate_exact_size(vec2(112.0, 112.0), Sense::hover());
    widgets::slot(ui.painter(), big, draft.icon);
    ui.add_space(12.0);
    widgets::label(ui, t.icon);
    let cell = 36.0;
    let gap = 6.0;
    let per_row = 5;
    for row in BlockIcon::ALL.chunks(per_row) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for icon in row {
                let (rect, response) = ui.allocate_exact_size(vec2(cell, cell), Sense::click());
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::Role::RadioButton,
                        true,
                        draft.icon == *icon,
                        format!("{icon:?}"),
                    )
                });
                let hover = super::motion::hover(ui.ctx(), response.id, response.hovered());
                let painter = ui.painter();
                painter.rect_filled(rect, 0.0, c::INSET);
                widgets::paint_icon(painter, rect.shrink(8.0), *icon);
                let border = if draft.icon == *icon {
                    c::ACCENT
                } else {
                    super::motion::mix(c::LINE, c::LINE_HOVER, hover)
                };
                painter.rect_stroke(
                    rect,
                    0.0,
                    egui::Stroke::new(2.0, border),
                    egui::StrokeKind::Inside,
                );
                if response.clicked() {
                    draft.icon = *icon;
                }
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
}

fn fields(app: &mut App, ui: &mut Ui, draft: &mut Draft) {
    let t = app.t;
    let width = ui.available_width();
    widgets::label(ui, t.name);
    widgets::field(ui, &mut draft.name, t.new_installation_name, width);
    ui.add_space(12.0);

    widgets::label(ui, t.version);
    fixed_picker(app, ui, draft);
    ui.add_space(12.0);

    widgets::label(ui, t.game_folder);
    let others: Vec<(String, String)> = app
        .config
        .installations
        .iter()
        .filter(|i| Some(&i.id) != draft.editing.as_ref())
        .map(|i| (i.id.clone(), i.name.clone()))
        .collect();
    let mut worlds = vec![(WorldsKind::Own, t.folder_own)];
    if draft.editing.is_none() {
        worlds.push((WorldsKind::CopyFromGame, t.folder_copy));
    }
    if !others.is_empty() {
        worlds.push((WorldsKind::Share, t.folder_share));
    }
    worlds.push((WorldsKind::Default, t.folder_default));
    // An older version keeps its worlds and settings apart: their formats were others
    let older = app.is_older_version(&draft.fixed);
    if older {
        draft.worlds = WorldsKind::Own;
    }
    for (kind, label) in worlds {
        let enabled = !older || kind == WorldsKind::Own;
        let clicked = ui
            .add_enabled_ui(enabled, |ui| {
                widgets::radio(ui, draft.worlds == kind, label)
            })
            .inner
            .clicked();
        if clicked && enabled {
            draft.worlds = kind;
        }
        if kind == WorldsKind::Share && draft.worlds == WorldsKind::Share {
            ui.horizontal(|ui| {
                ui.add_space(26.0);
                let current = others
                    .iter()
                    .find(|(id, _)| *id == draft.share_with)
                    .or(others.first())
                    .cloned()
                    .unwrap_or_default();
                draft.share_with = current.0.clone();
                let button = ui.add(Button::new(format!("{}  ▾", current.1)).small());
                let shown = egui::Popup::menu(&button)
                    .frame(widgets::menu_frame())
                    .show(|ui| {
                        for (id, name) in &others {
                            if widgets::menu_item(ui, name, false).clicked() {
                                draft.share_with = id.clone();
                            }
                        }
                    });
                widgets::opening(ui.ctx(), shown, false);
            });
        }
    }
    if older {
        ui.label(theme::faint(t.older_folder_apart).size(12.5));
    }
    ui.add_space(6.0);
    game_folder(app, ui, draft);
    ui.add_space(12.0);

    widgets::disclosure(ui, &mut draft.more, t.more_options);
    if draft.more {
        ui.add_space(4.0);
        widgets::label(ui, t.game_arguments);
        widgets::field(ui, &mut draft.args, "--touch", width);
        ui.add_space(8.0);
        widgets::label(ui, t.before_older_worlds);
        for (policy, label) in [
            (WorldPolicy::Ask, t.policy_ask),
            (WorldPolicy::Backup, t.policy_backup),
            (WorldPolicy::Play, t.policy_play),
        ] {
            if widgets::radio(ui, draft.policy == policy, label).clicked() {
                draft.policy = policy;
            }
        }
    }
}

/// The versions a fixed installation may run, in a dropdown.
fn fixed_picker(app: &App, ui: &mut Ui, draft: &mut Draft) {
    let t = app.t;
    let builds: Vec<_> = app
        .builds()
        .into_iter()
        .filter(|b| b.file().is_some() || app.installed.contains(&b.version))
        .collect();
    let label = |version: &str, channel: Channel, day: &str| {
        let channel = match channel {
            _ if app.is_older_version(version) => t.channel_older,
            Channel::Stable | Channel::Older => t.channel_stable,
            Channel::Nightly => t.channel_nightly,
        };
        format!("{} · {channel} · {day}", version_label(version))
    };
    // Under Stable, the older versions, then Nightly, each newest first
    let group = |b: &crate::index::Build| match b.channel {
        _ if app.is_older_version(&b.version) => 1,
        Channel::Nightly => 2,
        _ => 0,
    };
    let mut builds = builds;
    builds.sort_by_key(|b| group(b));
    let current = builds
        .iter()
        .find(|b| b.version == draft.fixed)
        .map(|b| label(&b.version, b.channel, &b.day()))
        .unwrap_or_else(|| {
            if draft.fixed.is_empty() {
                t.choose_version.to_string()
            } else {
                version_label(&draft.fixed)
            }
        });
    let button = ui.add(Button::new(format!("{current}  ▾")).small());
    let shown = egui::Popup::menu(&button)
        .frame(widgets::menu_frame())
        .show(|ui| {
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    ui.set_min_width(340.0);
                    let mut last = None;
                    for build in &builds {
                        let this = group(build);
                        if last != Some(this) {
                            last = Some(this);
                            let title = match this {
                                0 => t.channel_stable,
                                1 => t.older_versions,
                                _ => t.channel_nightly,
                            };
                            ui.label(
                                RichText::new(title.to_uppercase())
                                    .font(theme::medium_font(11.0))
                                    .color(c::MUTED),
                            );
                        }
                        let mut text = label(&build.version, build.channel, &build.day());
                        if app.installed.contains(&build.version) {
                            text.push_str(&format!(" · {}", t.installed));
                        }
                        if widgets::menu_item(ui, &text, false).clicked() {
                            draft.fixed = build.version.clone();
                        }
                    }
                });
        });
    widgets::opening(ui.ctx(), shown, false);
}

/// The folder the installation plays in: where it is, a button that opens it, and its worlds
/// with their size and save format.
fn game_folder(app: &mut App, ui: &mut Ui, draft: &Draft) {
    let t = app.t;
    let language = app.language();
    let folder = app
        .config
        .game_folder(&app.layout, &installation_of(app, draft));
    let mut open = false;
    egui::Frame::new()
        .fill(c::INSET)
        .stroke(egui::Stroke::new(2.0, c::LINE_SOFT))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.scope(|ui| {
                    ui.set_max_width((ui.available_width() - 90.0).max(60.0));
                    widgets::fitted_label(
                        ui,
                        &folder.display().to_string(),
                        theme::body_font(12.5),
                        c::FG_2,
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    open = ui.add(Button::new(t.open).small()).clicked();
                });
            });
            ui.add_space(6.0);
            let measured = app.disk.usage.as_ref().and_then(|u| u.folder(&folder));
            match measured {
                None if app.disk.measuring() || app.disk.usage.is_none() => {
                    ui.label(theme::faint(t.measuring).size(12.5));
                }
                Some(measured) if !measured.worlds.is_empty() => {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    for world in &measured.worlds {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.label(
                                RichText::new(&world.name)
                                    .font(theme::medium_font(13.0))
                                    .color(c::FG),
                            );
                            ui.label(
                                theme::faint(format!(
                                    "{} · {}",
                                    theme::size(world.size, language),
                                    world
                                        .format
                                        .map(|f| fill(t.format_n, &[&f.to_string()]))
                                        .unwrap_or_else(|| t.format_unknown.into()),
                                ))
                                .size(12.5),
                            );
                        });
                    }
                }
                _ => {
                    ui.label(theme::faint(t.no_worlds_yet).size(12.5));
                }
            }
        });
    if open {
        let _ = std::fs::create_dir_all(&folder);
        app.reveal(&folder);
    }
}

/// The foot of the form: Delete, which asks in place and says what stays on the disk; Close
/// while nothing changed.
fn foot(app: &App, ui: &mut Ui, draft: &mut Draft) -> Outcome {
    let t = app.t;
    let mut outcome = Outcome::Keep;
    let editing = draft
        .editing
        .as_ref()
        .and_then(|id| app.config.get(id))
        .cloned();
    let deletable = editing.is_some() && app.config.installations.len() > 1;
    if draft.confirm_delete {
        if let Some(installation) = &editing {
            return confirm_delete(app, ui, draft, installation);
        }
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        if deletable && ui.add(Button::danger(t.delete)).clicked() {
            draft.confirm_delete = true;
            draft.reveal_delete = true;
        }
        if draft.editing.is_some() && !draft.changed() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(Button::new(t.close)).clicked() {
                    outcome = Outcome::Cancel;
                }
            });
        }
    });
    outcome
}

/// Delete, asked in place: what goes, what stays on the disk, and the folder's worlds to delete
/// too when the folder is the installation's own.
fn confirm_delete(
    app: &App,
    ui: &mut Ui,
    draft: &mut Draft,
    installation: &Installation,
) -> Outcome {
    let t = app.t;
    let language = app.language();
    let mut outcome = Outcome::Keep;
    let folder = app.config.game_folder(&app.layout, installation);
    let measured = app.disk.usage.as_ref().and_then(|u| u.folder(&folder));
    let sharers = dialogs::sharers(app, &installation.id);
    let own = installation.worlds == Worlds::Own;
    let blocked = own && sharers > 0;
    let appear = motion::since_shown(ui.ctx(), ui.scope_id().with("confirm-delete"), motion::PAGE);
    let frame = egui::Frame::new()
        .fill(c::DANGER_BG)
        .stroke(egui::Stroke::new(2.0, c::DANGER_LINE))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.multiply_opacity(appear);
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(fill(t.delete_title, &[&installation.name]))
                    .font(theme::medium_font(15.0))
                    .color(c::FG_STRONG),
            );
            ui.add_space(4.0);
            if blocked {
                ui.label(theme::danger(fill(
                    t.delete_blocked,
                    &[&sharers.to_string()],
                )));
            } else {
                let what = match measured {
                    Some(m) => fill(
                        t.delete_stays_measured,
                        &[
                            &folder.display().to_string(),
                            &theme::size(m.size, language),
                            &m.worlds.len().to_string(),
                        ],
                    ),
                    None => fill(t.delete_stays, &[&folder.display().to_string()]),
                };
                let stays = if own && draft.delete_worlds {
                    t.delete_folder_goes.to_string()
                } else {
                    what
                };
                ui.label(RichText::new(stays).color(c::FG_2));
                if own {
                    ui.add_space(6.0);
                    widgets::check(ui, &mut draft.delete_worlds, t.delete_worlds_too);
                }
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                if ui.add_enabled(!blocked, Button::danger(t.delete)).clicked() {
                    outcome = Outcome::Delete;
                }
                if ui.add(Button::new(t.keep)).clicked() {
                    draft.confirm_delete = false;
                    draft.delete_worlds = false;
                }
            });
        });
    if std::mem::take(&mut draft.reveal_delete) {
        frame.response.scroll_to_me(None);
    }
    outcome
}

fn worlds_of(draft: &Draft) -> Worlds {
    match draft.worlds {
        WorldsKind::Own | WorldsKind::CopyFromGame => Worlds::Own,
        WorldsKind::Share => Worlds::SharedWith(draft.share_with.clone()),
        WorldsKind::Default => Worlds::Default,
    }
}

/// Saves the draft: changes its installation, or adds a new one (and downloads its version).
fn apply(app: &mut App, ctx: &egui::Context, draft: &Draft) {
    let track = draft.track();
    let worlds = worlds_of(draft);
    let name = draft.name.trim().to_string();
    let id = match &draft.editing {
        Some(id) => {
            if let Some(installation) = app.config.get_mut(id) {
                installation.name = name;
                installation.icon = Some(draft.icon);
                installation.track = track;
                installation.worlds = worlds;
                installation.args = draft.args.clone();
                installation.world_policy = draft.policy;
            }
            id.clone()
        }
        None => {
            let id = app.config.new_id(&name);
            app.config.installations.push(Installation {
                id: id.clone(),
                name,
                icon: Some(draft.icon),
                track,
                worlds,
                last_played: None,
                last_version: None,
                args: draft.args.clone(),
                world_policy: draft.policy,
            });
            id
        }
    };
    if draft.worlds == WorldsKind::CopyFromGame {
        if let Some(installation) = app.config.get(&id).cloned() {
            let to = app.config.game_folder(&app.layout, &installation);
            match crate::worlds::import(&crate::paths::default_game_folder(), &to) {
                Ok(n) => app.info(fill(app.t.worlds_copied, &[&n.to_string()])),
                Err(e) => app.error(format!("{}: {e}", app.t.copy_failed)),
            }
        }
    }
    app.save();
    if draft.editing.is_none() {
        app.config.selected = Some(id.clone());
        app.save();
        if let Some(version) = app.version_of(&id) {
            if !app.installed.contains(&version) {
                app.download(ctx, &version, Some(id), false);
            }
        }
        app.tab = Tab::Play;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn release() -> Track {
        Track::Fixed("0.26.0".into())
    }

    fn nightly() -> Track {
        Track::Fixed("0.27.0-nightly.20261210".into())
    }

    fn named(
        config: &Config,
        id: &str,
        name: &str,
        track: Track,
        played: Option<u64>,
    ) -> Installation {
        let mut installation = config.installations[0].clone();
        installation.id = id.into();
        installation.name = name.into();
        installation.track = track;
        installation.last_played = played;
        installation
    }

    #[test]
    fn the_list_searches_filters_by_channel_and_sorts() {
        let config = Config::default();
        let list = vec![
            named(&config, "a", "Zeta stable", release(), Some(10)),
            named(&config, "b", "alpha nightly", nightly(), Some(30)),
            named(
                &config,
                "c",
                "Old build",
                Track::Fixed("0.26.0".into()),
                None,
            ),
            named(
                &config,
                "d",
                "Pinned nightly",
                Track::Fixed("0.27.0-nightly.20261201".into()),
                Some(20),
            ),
        ];
        let ids = |v: Vec<&Installation>| v.into_iter().map(|i| i.id.clone()).collect::<Vec<_>>();

        // The most recently played first, those never played last
        let by_play = ids(visible(&list, "", Sort::LastPlayed, true, true));
        assert_eq!(by_play.first().map(String::as_str), Some("b"));
        assert_eq!(by_play.last().map(String::as_str), Some("c"));
        // By name, whatever the case
        let by_name = ids(visible(&list, "", Sort::Name, true, true));
        assert_eq!(by_name.first().map(String::as_str), Some("b"));
        // A fixed nightly counts as a nightly, a fixed release as a stable
        for id in ids(visible(&list, "", Sort::Name, false, true)) {
            assert!(list.iter().find(|i| i.id == id).unwrap().is_nightly());
        }
        for id in ids(visible(&list, "", Sort::Name, true, false)) {
            assert!(!list.iter().find(|i| i.id == id).unwrap().is_nightly());
        }
        // The search ignores the case and keeps the order
        assert_eq!(
            ids(visible(&list, "NIGHT", Sort::LastPlayed, true, true)),
            ["b", "d"]
        );
        assert!(visible(&list, "nothing like it", Sort::Name, true, true).is_empty());
    }

    #[test]
    fn a_card_dragged_lands_in_its_gap_and_the_others_keep_their_places() {
        let config = Config::default();
        let mut list = vec![
            named(&config, "a", "A", release(), Some(10)),
            named(&config, "b", "B", nightly(), Some(40)),
            named(&config, "c", "C", release(), Some(30)),
            named(&config, "d", "D", nightly(), Some(20)),
        ];
        let ids = |v: &[Installation]| v.iter().map(|i| i.id.clone()).collect::<Vec<_>>();
        let shown = |list: &[Installation], sort, stable, nightly| {
            visible(list, "", sort, stable, nightly)
                .into_iter()
                .map(|i| i.id.clone())
                .collect::<Vec<_>>()
        };
        // Shown by last played, the last card dragged to the top: that order becomes the
        // player's, with the dragged one first
        let before = shown(&list, Sort::LastPlayed, true, true);
        let last = before.len() - 1;
        move_shown(&mut list, Sort::LastPlayed, &before, last, 0);
        let after = shown(&list, Sort::Custom, true, true);
        assert_eq!(after[0], before[last]);
        assert_eq!(&after[1..], &before[..last]);
        // Dropped in its own gaps, nothing moves
        let same = ids(&list);
        for gap in [0, 1] {
            move_shown(&mut list, Sort::Custom, &after, 0, gap);
            assert_eq!(ids(&list), same);
        }
        // Only the stable ones shown: the nightlies keep their places
        let stable = shown(&list, Sort::Custom, true, false);
        let nightly_places: Vec<(usize, String)> = list
            .iter()
            .enumerate()
            .filter(|(_, i)| i.is_nightly())
            .map(|(n, i)| (n, i.id.clone()))
            .collect();
        move_shown(&mut list, Sort::Custom, &stable, 0, stable.len());
        let moved = shown(&list, Sort::Custom, true, false);
        assert_eq!(moved.last(), stable.first());
        for (n, id) in nightly_places {
            assert_eq!(list[n].id, id);
        }
        // Nothing lost, nothing doubled
        let mut all = ids(&list);
        all.sort();
        assert_eq!(all, ["a", "b", "c", "d"]);
    }

    #[test]
    fn the_players_order_is_saved_and_read_back() {
        let dir = tempfile::tempdir().unwrap();
        let layout = crate::paths::Layout::new(dir.path());
        let mut config = Config::default();
        config
            .installations
            .push(named(&config, "third", "Third", release(), None));
        config
            .installations
            .push(named(&config, "fourth", "Fourth", nightly(), Some(3)));
        let shown: Vec<String> = visible(&config.installations, "", Sort::Custom, true, true)
            .into_iter()
            .map(|i| i.id.clone())
            .collect();
        let last = shown.len() - 1;
        move_shown(&mut config.installations, Sort::Custom, &shown, last, 0);
        config.sort = Sort::Custom;
        config.save(&layout).unwrap();
        let loaded = Config::load(&layout);
        assert_eq!(loaded.sort, Sort::Custom);
        let order: Vec<&str> = visible(&loaded.installations, "", loaded.sort, true, true)
            .into_iter()
            .map(|i| i.id.as_str())
            .collect();
        assert_eq!(order[0], shown[last]);
        assert_eq!(order.len(), shown.len());
    }

    #[test]
    fn escape_leaves_the_form_without_saving_and_enter_saves_only_a_change() {
        // Escape, nothing focused: leave
        assert!(form_key(false, true, true, None) == Outcome::Cancel);
        // Escape in a field: the field lets go first
        assert!(form_key(false, true, true, Some(true)) == Outcome::Keep);
        // Enter saves a change that can be saved, from a field too
        assert!(form_key(true, true, true, None) == Outcome::Save);
        assert!(form_key(true, true, true, Some(true)) == Outcome::Save);
        assert!(form_key(true, false, true, None) == Outcome::Keep);
        assert!(form_key(true, true, false, None) == Outcome::Keep);
        // A focused button takes its own keys
        assert!(form_key(true, true, true, Some(false)) == Outcome::Keep);
        assert!(form_key(false, true, true, Some(false)) == Outcome::Keep);
    }

    #[test]
    fn a_draft_is_changed_until_it_is_back_to_what_it_was() {
        let mut draft = Draft {
            editing: Some("mine".into()),
            name: "Mine".into(),
            icon: BlockIcon::Grass,
            fixed: "0.26.0".into(),
            worlds: WorldsKind::Default,
            share_with: "nightly".into(),
            args: String::new(),
            policy: WorldPolicy::Ask,
            more: false,
            original: None,
            confirm_delete: false,
            delete_worlds: false,
            reveal_delete: false,
        };
        draft.original = Some(draft.values());
        assert!(!draft.changed());
        draft.icon = BlockIcon::Ice;
        assert!(draft.changed());
        draft.icon = BlockIcon::Grass;
        assert!(!draft.changed(), "back as it was");
        // Opening the options, or a folder picked for a choice it does not use, changes nothing
        draft.more = true;
        draft.share_with = "other".into();
        assert!(!draft.changed());
        draft.name = "Mine ".into();
        assert!(!draft.changed(), "the name is saved trimmed");
        draft.fixed = "0.25.0".into();
        assert!(draft.changed());
        draft.fixed = String::new();
        assert!(!draft.valid(), "an installation runs a version");
    }

    #[test]
    fn the_installations_tab_closes_an_unchanged_page_and_keeps_a_changed_one() {
        let mut draft = Draft {
            editing: Some("mine".into()),
            name: "Mine".into(),
            icon: BlockIcon::Grass,
            fixed: "0.26.0".into(),
            worlds: WorldsKind::Own,
            share_with: String::new(),
            args: String::new(),
            policy: WorldPolicy::Ask,
            more: false,
            original: None,
            confirm_delete: false,
            delete_worlds: false,
            reveal_delete: false,
        };
        draft.original = Some(draft.values());
        let mut changed = draft_copy(&draft);
        changed.name = "Renamed".into();
        let mut form = Some(draft);
        close_unchanged(&mut form);
        assert!(form.is_none(), "back to the list");
        let mut form = Some(changed);
        close_unchanged(&mut form);
        assert!(
            form.is_some(),
            "a change is never lost by a click on the tab"
        );
        let mut none = None;
        close_unchanged(&mut none);
        assert!(none.is_none());
    }

    fn draft_copy(draft: &Draft) -> Draft {
        Draft {
            editing: draft.editing.clone(),
            name: draft.name.clone(),
            icon: draft.icon,
            fixed: draft.fixed.clone(),
            worlds: draft.worlds,
            share_with: draft.share_with.clone(),
            args: draft.args.clone(),
            policy: draft.policy,
            more: draft.more,
            original: draft.original.clone(),
            confirm_delete: false,
            delete_worlds: false,
            reveal_delete: false,
        }
    }

    #[test]
    fn the_shortcuts_are_listed_apart_and_always_there() {
        let mut config = Config::default();
        let mine = named(&config, "mine", "Stable copy", release(), Some(1));
        config.installations.push(mine);
        let all = &config.installations;
        // The list of installations never holds a shortcut, whatever is searched
        for query in ["", "stable", "nightly"] {
            assert!(visible(all, query, Sort::Name, true, true)
                .iter()
                .all(|i| !i.is_shortcut()));
        }
        // Both shortcuts, Stable first
        let both = shortcuts(all, true, true, true);
        assert_eq!(both.len(), 2);
        assert!(both.iter().all(|i| i.is_shortcut()));
        assert!(!both[0].is_nightly() && both[1].is_nightly());
        // The channels ticked, and the setting of the nightlies, still choose
        assert!(shortcuts(all, true, true, false)
            .iter()
            .all(|i| !i.is_nightly()));
        assert!(shortcuts(all, false, true, true)
            .iter()
            .all(|i| i.is_nightly()));
    }

    #[test]
    fn a_version_not_on_the_disk_is_installed_never_played_nor_opened() {
        let version = "0.26.0".to_string();
        let installed = [version.clone()];
        let plays = |action: CardAction| matches!(action, CardAction::Play);
        // Absent: the card installs it, and offers neither Play nor the folder
        let absent = card_action(Some(&version), &[], false, false);
        assert_eq!(absent, CardAction::Install);
        assert!(!plays(absent));
        // On its way: it can be cancelled, not played
        assert_eq!(
            card_action(Some(&version), &[], true, false),
            CardAction::Cancel
        );
        // On the disk: it plays
        assert!(plays(card_action(Some(&version), &installed, false, false)));
        // Another version on the disk is not this one
        assert_eq!(
            card_action(Some("0.27.0"), &installed, false, false),
            CardAction::Install
        );
        // No version known yet: nothing to play or install
        assert_eq!(
            card_action(None, &installed, false, false),
            CardAction::Nothing
        );
        assert_eq!(
            card_action(Some(&version), &installed, false, true),
            CardAction::Playing
        );
    }
}
