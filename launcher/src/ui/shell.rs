//! The frame of the window: the side bar at the left (the player's account, the game and its
//! friends online, the news, the settings, the launcher's version), and for the game a header
//! with its title and its tabs over the page of the open tab.

use egui::{pos2, vec2, Align2, Rect, RichText, Sense, Ui, UiBuilder};

use super::{
    account as account_page, assets, installations, motion, news, play, settings, signin, startup,
    theme::{self, c},
    widgets::{self, Button},
    App, Page, Tab,
};
use crate::{
    config::BlockIcon,
    friends::{Friend, Friends},
    i18n::fill,
    index::version_label,
    selfupdate,
};

/// The width of the side bar.
pub const SIDEBAR: f32 = 220.0;
/// The height of the game's header: its title, then its tabs.
const HEADER: f32 = 100.0;
/// The space at the left and right of a page.
pub const GUTTER: f32 = 28.0;

/// The whole window, but the dialogs and the toast.
pub fn window(app: &mut App, ui: &mut Ui) {
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(c::BG))
        .show(ui, |ui| {
            if app.startup.is_some() {
                startup::screen(app, ui);
                return;
            }
            let full = ui.max_rect();
            let side = Rect::from_min_max(full.min, pos2(full.left() + SIDEBAR, full.bottom()));
            let main = Rect::from_min_max(pos2(side.right(), full.top()), full.max);
            sidebar(app, ui, side);
            ui.scope_builder(UiBuilder::new().max_rect(main), |ui| {
                ui.set_clip_rect(main);
                // A page that opens fades in
                let shown = page_key(app);
                let t = motion::since_change(
                    ui.ctx(),
                    egui::Id::unique("page-fade"),
                    shown,
                    motion::PAGE,
                );
                ui.multiply_opacity(t);
                if app.sign_in.is_some() {
                    signin::page(app, ui, main);
                    return;
                }
                match app.page {
                    Page::Game => game(app, ui, main),
                    Page::News => padded(ui, main, |ui| news::page(app, ui)),
                    Page::Settings => padded(ui, main, |ui| settings::page(app, ui)),
                    Page::Account => padded(ui, main, |ui| account_page::page(app, ui)),
                }
            });
        });
}

/// What the main area shows: a change of it fades the new page in.
fn page_key(app: &App) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    (
        app.sign_in.is_some(),
        app.page,
        (app.page == Page::Game).then_some(app.tab),
        app.form.is_some(),
    )
        .hash(&mut hasher);
    hasher.finish()
}

/// A page of the side bar: its gutters, and a scroll when it is taller than the window.
fn padded(ui: &mut Ui, rect: Rect, add: impl FnOnce(&mut Ui)) {
    let inner = Rect::from_min_max(
        pos2(rect.left() + GUTTER, rect.top() + 24.0),
        pos2(rect.right() - GUTTER, rect.bottom()),
    );
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                add(ui);
                ui.add_space(24.0);
            });
    });
}

/// The game's page: the header and its tabs, then the open tab.
fn game(app: &mut App, ui: &mut Ui, rect: Rect) {
    let header = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER));
    let body = Rect::from_min_max(pos2(rect.left(), header.bottom()), rect.max);
    let painter = ui.painter();
    painter.rect_filled(header, 0.0, c::BG);
    painter.rect_filled(
        Rect::from_min_max(pos2(header.left(), header.bottom() - 1.0), header.max),
        0.0,
        c::LINE_SOFT,
    );
    ui.put(
        Rect::from_min_size(
            pos2(header.left() + GUTTER, header.top() + 20.0),
            vec2(190.0, 31.0),
        ),
        egui::Image::from_bytes("bytes://title.png", assets::TITLE)
            .fit_to_exact_size(vec2(190.0, 31.0))
            .texture_options(egui::TextureOptions::NEAREST),
    );
    let tabs = Rect::from_min_max(
        pos2(header.left() + GUTTER, header.bottom() - 40.0),
        pos2(header.right() - GUTTER, header.bottom()),
    );
    let t = app.t;
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(tabs)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 28.0;
            for (tab, label) in [
                (Tab::Play, t.tab_play),
                (Tab::Installations, t.tab_installations),
                (Tab::PatchNotes, t.tab_patch_notes),
            ] {
                if widgets::tab(ui, label, app.tab == tab).clicked() {
                    app.tab = tab;
                    if tab == Tab::PatchNotes {
                        app.notes_open = None;
                    }
                }
            }
        },
    );
    ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
        ui.set_clip_rect(body);
        match app.tab {
            Tab::Play => play::tab(app, ui, body),
            Tab::Installations => {
                if app.form.is_some() {
                    padded(ui, body, |ui| installations::form(app, ui));
                } else {
                    installations::tab(app, ui, body);
                }
            }
            Tab::PatchNotes => padded(ui, body, |ui| news::patch_notes(app, ui)),
        }
    });
}

/// A row of the side bar: an icon, a name, chosen or not.
fn nav_row(
    ui: &mut Ui,
    icon: impl FnOnce(&egui::Painter, Rect),
    label: &str,
    active: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, active, label));
    let hover = motion::hover(ui.ctx(), response.id, response.hovered() && !active);
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, 0.0, c::SURFACE_2);
    } else if hover > 0.0 {
        painter.rect_filled(rect, 0.0, theme::alpha(c::SURFACE_2, hover));
    }
    if active {
        painter.rect_filled(
            Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
            0.0,
            c::ACCENT,
        );
    }
    icon(
        painter,
        Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(16.0, 16.0)),
    );
    painter.text(
        pos2(rect.left() + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        if active {
            theme::medium_font(14.0)
        } else {
            theme::body_font(14.0)
        },
        if active {
            c::FG_STRONG
        } else {
            motion::mix(c::FG_2, c::FG_STRONG, hover)
        },
    );
    response
}

/// The small title of a group of the side bar, as the admin's.
fn group_label(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            RichText::new(text.to_uppercase())
                .font(theme::display_font(11.0))
                .color(c::FAINT),
        );
    });
}

fn sidebar(app: &mut App, ui: &mut Ui, rect: Rect) {
    let t = app.t;
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, c::SIDE);
    painter.rect_filled(
        Rect::from_min_max(pos2(rect.right() - 1.0, rect.top()), rect.max),
        0.0,
        c::SURFACE_2,
    );
    let inner = Rect::from_min_max(
        pos2(rect.left() + 14.0, rect.top() + 18.0),
        pos2(rect.right() - 14.0, rect.bottom() - 16.0),
    );
    let foot_height = foot_height(app);
    let lower = 2.0 * 39.0 + foot_height + 12.0;
    let upper = Rect::from_min_max(inner.min, pos2(inner.right(), inner.bottom() - lower));
    let bottom = Rect::from_min_max(pos2(inner.left(), upper.bottom() + 12.0), inner.max);

    ui.scope_builder(UiBuilder::new().max_rect(upper), |ui| {
        ui.set_clip_rect(upper.expand2(vec2(2.0, 0.0)));
        ui.spacing_mut().item_spacing.y = 3.0;
        account(app, ui);
        ui.add_space(14.0);
        let game = nav_row(
            ui,
            |p, r| widgets::paint_icon(p, r, BlockIcon::Grass),
            t.nav_game,
            app.page == Page::Game,
        );
        if game.clicked() {
            app.page = Page::Game;
            close_sign_in(app);
        }
        friends(app, ui);
    });

    ui.scope_builder(UiBuilder::new().max_rect(bottom), |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for (page, glyph, label) in [
            (Page::News, &widgets::GLYPH_NEWS, t.nav_news),
            (Page::Settings, &widgets::GLYPH_SETTINGS, t.nav_settings),
        ] {
            let active = app.page == page;
            let row = nav_row(
                ui,
                |p, r| {
                    widgets::paint_glyph(p, r, glyph, if active { c::FG_STRONG } else { c::MUTED })
                },
                label,
                active,
            );
            if row.clicked() {
                app.page = page;
                close_sign_in(app);
            }
        }
        ui.add_space(9.0);
        foot(app, ui);
    });
}

/// A page of the side bar closes the sign-in screen, unless its request is on its way.
fn close_sign_in(app: &mut App) {
    if app.sign_in.as_ref().is_some_and(|s| !s.busy()) {
        app.sign_in = None;
    }
}

/// The player: the account the game is logged in to, or a way to log in. Signed in, a click
/// opens the account page; signed out, the sign-in screen.
fn account(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let player = app.friends.player().map(str::to_string);
    let open = app.sign_in.is_some() || app.page == Page::Account;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let label = player.clone().unwrap_or_else(|| t.log_in_hint.to_string());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    let hover = motion::hover(ui.ctx(), response.id, response.hovered() && !open);
    let painter = ui.painter();
    if open || hover > 0.0 {
        painter.rect_filled(
            rect,
            0.0,
            theme::alpha(c::SURFACE_2, if open { 1.0 } else { hover }),
        );
    }
    let head = Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + 4.0), vec2(40.0, 40.0));
    painter.rect_filled(head, 0.0, c::INSET);
    painter.rect_stroke(
        head,
        0.0,
        egui::Stroke::new(
            2.0,
            if player.is_none() && (response.hovered() || open) {
                c::ACCENT_EDGE
            } else {
                c::LINE
            },
        ),
        egui::StrokeKind::Inside,
    );
    let initial = player
        .as_deref()
        .and_then(|p| p.chars().next())
        .map(|ch| ch.to_uppercase().to_string())
        .unwrap_or_else(|| "?".into());
    painter.text(
        head.center(),
        Align2::CENTER_CENTER,
        initial,
        theme::display_font(20.0),
        if player.is_some() {
            c::ACCENT_HI
        } else {
            c::FAINT
        },
    );
    let left = head.right() + 10.0;
    let width = rect.right() - left - 18.0;
    let clip = Rect::from_min_max(
        pos2(left, rect.top()),
        pos2(rect.right() - 18.0, rect.bottom()),
    );
    let (name, name_color, line, line_color) = match &player {
        Some(name) => (name.clone(), c::FG_STRONG, t.account_signed_in, c::FAINT),
        None => (t.not_signed_in.to_string(), c::FG_2, t.log_in, c::ACCENT_HI),
    };
    let response = widgets::fitted_text(
        &painter.with_clip_rect(clip),
        response,
        pos2(left, rect.top() + 6.0),
        &name,
        theme::medium_font(14.0),
        name_color,
        width,
    );
    painter.with_clip_rect(clip).text(
        pos2(left, rect.top() + 26.0),
        Align2::LEFT_TOP,
        line,
        theme::body_font(12.0),
        line_color,
    );
    // A chevron: the block opens a page
    painter.text(
        pos2(rect.right() - 8.0, rect.center().y),
        Align2::CENTER_CENTER,
        "›",
        theme::body_font(14.0),
        c::MUTED,
    );
    if !response.clicked() {
        return;
    }
    if player.is_none() {
        signin::open(app, crate::account::Form::LogIn);
    } else {
        close_sign_in(app);
        account_page::open(app, ui.ctx());
    }
}

/// The friends online, under the game: a Join button each, which plays the version of the
/// official server on the selected installation and joins them at start. Hidden without an account or while none plays.
fn friends(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let online: Vec<Friend> = match app.friends.state() {
        Friends::Ready(list) if app.friends.player().is_some() => {
            list.iter().filter(|f| f.online).cloned().collect()
        }
        _ => return,
    };
    if online.is_empty() {
        return;
    }
    ui.add_space(14.0);
    group_label(ui, &fill(t.friends_online, &[&online.len().to_string()]));
    let mut join = None;
    egui::ScrollArea::vertical()
        .id_salt("friends")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for friend in &online {
                let (rect, row) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                let painter = ui.painter();
                widgets::dot(
                    painter,
                    pos2(rect.left() + 14.0, rect.top() + 12.0),
                    c::OK_DOT,
                );
                // The button as wide as its word, at the right
                let join_width = painter
                    .layout_no_wrap(t.join.to_string(), theme::display_font(12.0), c::FG)
                    .size()
                    .x
                    + 26.0;
                let right = if friend.joinable {
                    rect.right() - join_width - 4.0
                } else {
                    rect.right()
                };
                let text = Rect::from_min_max(
                    pos2(rect.left() + 26.0, rect.top()),
                    pos2(right - 4.0, rect.bottom()),
                );
                let clipped = painter.with_clip_rect(text);
                let full = match &friend.activity {
                    Some(activity) => format!("{}\n{activity}", friend.name),
                    None => friend.name.clone(),
                };
                let (name, name_cut) = widgets::fit(
                    &clipped,
                    &friend.name,
                    theme::body_font(14.0),
                    c::FG,
                    text.width(),
                );
                clipped.galley(pos2(text.left(), rect.top() + 4.0), name, c::FG);
                let mut cut = name_cut;
                if let Some(activity) = &friend.activity {
                    let (line, line_cut) = widgets::fit(
                        &clipped,
                        activity,
                        theme::body_font(11.5),
                        c::FAINT,
                        text.width(),
                    );
                    clipped.galley(pos2(text.left(), rect.top() + 22.0), line, c::FAINT);
                    cut |= line_cut;
                }
                if cut {
                    widgets::tip(row, &full);
                }
                if friend.joinable {
                    let button = Rect::from_min_size(
                        pos2(rect.right() - join_width, rect.top() + 6.0),
                        vec2(join_width, 28.0),
                    );
                    let response = ui.put(
                        button,
                        Button::new(t.join)
                            .font(theme::display_font(12.0))
                            .min_size(button.size())
                            .hint(fill(t.join_hint, &[&friend.name])),
                    );
                    if response.clicked() {
                        join = Some(friend.clone());
                    }
                }
            }
        });
    if let Some(friend) = join {
        app.join(ui.ctx(), &friend.account, &friend.name);
    }
}

/// The downloads the open page does not show: those the Play tab's bar does not hold.
fn background_downloads(app: &App) -> Vec<String> {
    let shown = (app.page == Page::Game && app.tab == Tab::Play)
        .then(|| app.version_of(&app.selected()))
        .flatten();
    app.downloads
        .iter()
        .map(|d| d.version.clone())
        .filter(|v| Some(v) != shown.as_ref())
        .collect()
}

/// What the foot of the side bar says of the launcher's own update.
enum UpdateRow {
    None,
    /// A new launcher is prepared: the button that restarts on it.
    Restart,
    /// The button asked for one, which downloads.
    Progress(f32),
    /// The button that prepares `version`, when the launcher does not update itself.
    Offer(String),
    /// The launcher cannot replace itself: the button that downloads `version` from `url`.
    Download(String, String),
}

fn update_row(app: &App) -> UpdateRow {
    if app.prepared.is_some() {
        return UpdateRow::Restart;
    }
    match &app.update {
        Some(update) if update.manual => return UpdateRow::Progress(update.progress.fraction()),
        Some(_) => return UpdateRow::None,
        None => {}
    }
    let Some(entry) = app.launcher_offered() else {
        return UpdateRow::None;
    };
    if !app.updater.can_replace() {
        return match entry.files.get(&app.updater.platform) {
            Some(file) => UpdateRow::Download(entry.version.clone(), file.url.clone()),
            None => UpdateRow::None,
        };
    }
    // Updating itself, it prepares the new one without a word, and offers it after a failure
    if !app.updates_itself() || app.update_failed.contains(&entry.version) {
        UpdateRow::Offer(entry.version.clone())
    } else {
        UpdateRow::None
    }
}

fn foot_height(app: &App) -> f32 {
    let mut height = 46.0;
    height += background_downloads(app).len() as f32 * 38.0;
    if !matches!(update_row(app), UpdateRow::None) {
        height += 40.0;
    }
    if app.index_offline || (app.index.is_none() && app.index_error.is_some()) {
        height += 20.0;
    }
    height
}

/// The foot of the side bar: the downloads under way elsewhere, the launcher's own update, and
/// its version.
fn foot(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(line, 0.0, c::LINE_SOFT);
    ui.add_space(8.0);
    let mut open = None;
    for version in background_downloads(app) {
        let Some(download) = app.download_of(&version) else {
            continue;
        };
        let fraction = download.progress.fraction();
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), 35.0), Sense::click());
        let painter = ui.painter();
        painter.with_clip_rect(rect).text(
            pos2(rect.left() + 10.0, rect.top()),
            Align2::LEFT_TOP,
            fill(
                t.downloading_version,
                &[
                    &version_label(&version),
                    &format!("{:.0}", fraction * 100.0),
                ],
            ),
            theme::body_font(12.0),
            c::FG_2,
        );
        widgets::progress(
            painter,
            Rect::from_min_max(
                pos2(rect.left() + 10.0, rect.bottom() - 12.0),
                pos2(rect.right() - 10.0, rect.bottom() - 2.0),
            ),
            fraction,
        );
        if widgets::tip(response, t.show_download).clicked() {
            open = download.installation.clone();
        }
    }
    if let Some(id) = open {
        app.config.selected = Some(id);
        app.page = Page::Game;
        app.tab = Tab::Play;
    }
    let full = vec2(ui.available_width(), 32.0);
    match update_row(app) {
        UpdateRow::None => {}
        // Never while a game the launcher started runs: the player chooses when
        UpdateRow::Restart => {
            let playing = !app.games.is_empty();
            let button = ui.add_enabled(
                !playing,
                Button::primary(t.restart_to_update).small().min_size(full),
            );
            let button = if playing {
                widgets::tip_disabled(button, t.restart_after_game)
            } else {
                button
            };
            if button.clicked() {
                startup::restart(app, &ctx);
            }
        }
        UpdateRow::Progress(fraction) => {
            let (rect, _) = ui.allocate_exact_size(full, Sense::hover());
            widgets::progress(ui.painter(), rect.shrink2(vec2(10.0, 11.0)), fraction);
        }
        UpdateRow::Offer(version) => {
            let label = fill(t.launcher_update, &[&selfupdate::shown(&version)]);
            if ui.add(Button::new(label).small().min_size(full)).clicked() {
                app.update_failed.remove(&version);
                app.start_update(&ctx, true);
            }
        }
        UpdateRow::Download(version, url) => {
            let label = fill(t.download_launcher, &[&selfupdate::shown(&version)]);
            let button = ui.add(Button::new(label).small().min_size(full));
            if widgets::tip(button, t.download_launcher_hint).clicked() {
                let _ = open::that(url);
            }
        }
    }
    if app.index_offline || (app.index.is_none() && app.index_error.is_some()) {
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.label(RichText::new(t.offline).color(c::WARN).size(12.0));
        });
    }
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            theme::faint(format!(
                "{} {}",
                t.launcher,
                selfupdate::shown(selfupdate::VERSION)
            ))
            .size(12.0),
        );
    });
}

/// The message of the moment, at the bottom right of the window.
pub fn toast(app: &mut App, ctx: &egui::Context) {
    let Some(toast) = &app.toast else { return };
    if std::time::Instant::now() > toast.until {
        app.toast = None;
        return;
    }
    let (fill, line, ink) = if toast.error {
        (c::DANGER_BG, c::DANGER_LINE, c::DANGER)
    } else {
        (c::SURFACE, c::LINE, c::FG)
    };
    egui::Area::new(egui::Id::unique("toast"))
        .anchor(Align2::RIGHT_BOTTOM, vec2(-24.0, -112.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(fill)
                .stroke(egui::Stroke::new(2.0, line))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .show(ui, |ui| {
                    ui.set_max_width(420.0);
                    ui.label(RichText::new(&toast.text).color(ink).size(14.0));
                });
        });
    ctx.request_repaint_after(std::time::Duration::from_millis(500));
}
