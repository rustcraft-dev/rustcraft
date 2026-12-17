//! The Play tab: the pictures of the game over the whole page, one after the other, with what
//! the version brings, and a bar across the bottom: the installation to play at the left, the
//! big button in the middle (or the download under way), the player at the right.

use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, RichText, Sense, Ui, UiBuilder};

use super::{
    assets::{self, Picture},
    installations, motion,
    shell::GUTTER,
    theme::{self, c},
    widgets::{self, Button, Tone, Variant},
    App,
};
use crate::{
    config::{Installation, Track},
    i18n::{self, fill},
    index::version_label,
    install::Stage,
};

/// The height of the bar at the bottom.
const BAR: f32 = 88.0;
/// The size of the big button.
const PLAY: egui::Vec2 = vec2(250.0, 60.0);

/// The picture behind an installation's Play tab.
pub fn picture_of(installation: &Installation) -> Picture {
    match installation.track {
        Track::Stable => Picture::Terrain,
        Track::Nightly => Picture::Abyss,
        Track::Fixed(_) => Picture::Space,
    }
}

/// How long the big button says "Launching…" once the game is started: the time a build takes
/// to open its window.
pub const LAUNCHING_SECONDS: u64 = 8;

/// What the big button does for an installation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Play,
    /// Its version is not on disk, and none it ran before is.
    Install,
    /// A newer version than the one it ran last is to download.
    Update,
    /// Its game was just started: its window is on its way.
    Launching,
    Playing,
    Downloading,
}

/// What the big button of `installation` does, given the version it runs now, whether that
/// version is installed, downloading, and for how many seconds its game has run.
pub fn action(
    installation: &Installation,
    version: Option<&str>,
    installed: &[String],
    downloading: bool,
    running: Option<u64>,
) -> Action {
    match running {
        Some(seconds) if seconds < LAUNCHING_SECONDS => return Action::Launching,
        Some(_) => return Action::Playing,
        None => {}
    }
    if downloading {
        return Action::Downloading;
    }
    match version {
        Some(v) if !installed.iter().any(|i| i == v) => {
            let ran_before = installation
                .last_version
                .as_ref()
                .is_some_and(|last| last != v && installed.contains(last));
            if ran_before {
                Action::Update
            } else {
                Action::Install
            }
        }
        _ => Action::Play,
    }
}

/// How long a picture of the Play tab stays before the next one comes.
pub const BACKDROP_EVERY: f32 = 8.0;
/// How long the next picture takes to come over the last.
const BACKDROP_FADE: f32 = 1.2;
/// How much closer a picture gets while it stays: hardly seen, it keeps the page alive.
const BACKDROP_ZOOM: f32 = 0.035;

/// The pictures behind the Play tab, one after the other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backdrop {
    /// The picture shown, of `Picture::ALL`.
    pub shown: usize,
    /// The one it comes over, while it fades in.
    pub previous: Option<usize>,
    /// Seconds since `shown` came, counted only while the pictures move.
    pub elapsed: f32,
}

impl Backdrop {
    pub fn new(shown: usize) -> Self {
        Self {
            shown,
            previous: None,
            elapsed: 0.0,
        }
    }

    /// `dt` seconds later, among `count` pictures; `moving` false holds it as it is.
    pub fn step(self, dt: f32, moving: bool, count: usize) -> Self {
        if !moving || count == 0 {
            return self;
        }
        let elapsed = self.elapsed + dt.max(0.0);
        if elapsed < BACKDROP_EVERY {
            return Self { elapsed, ..self };
        }
        Self {
            shown: (self.shown + 1) % count,
            previous: Some(self.shown),
            elapsed: elapsed - BACKDROP_EVERY,
        }
    }

    /// Picture `n`, chosen by its dash.
    pub fn choose(self, n: usize) -> Self {
        if n == self.shown {
            return self;
        }
        Self {
            shown: n,
            previous: Some(self.shown),
            elapsed: 0.0,
        }
    }

    /// How far the picture shown has come over the last one.
    pub fn fade(self, reduced: bool) -> f32 {
        if reduced || self.previous.is_none() {
            return 1.0;
        }
        egui::emath::easing::cubic_in_out((self.elapsed / BACKDROP_FADE).clamp(0.0, 1.0))
    }

    /// How close the picture shown is, from 1.
    pub fn zoom(self) -> f32 {
        1.0 + BACKDROP_ZOOM * self.elapsed / BACKDROP_EVERY
    }
}

/// The pictures of the hero, and the dashes that choose one. They move on while the window has
/// the focus and no game runs, with the animations on.
fn backdrop(app: &App, ui: &mut Ui, hero: Rect, installation: &Installation) {
    let ctx = ui.ctx().clone();
    let id = egui::Id::unique("play-backdrop");
    let now = ctx.input(|i| i.time);
    let reduced = motion::reduced(&ctx);
    let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
    let moving = !reduced && focused && app.games.is_empty();
    let first = Picture::ALL
        .iter()
        .position(|p| *p == picture_of(installation))
        .unwrap_or_default();
    let (last, then) = ctx
        .data(|d| d.get_temp::<(Backdrop, f64)>(id))
        .unwrap_or((Backdrop::new(first), now));
    // A long gap (the window hidden, another tab) is not a jump
    let dt = ((now - then) as f32).min(0.1);
    let state = last.step(dt, moving, Picture::ALL.len());

    let fade = state.fade(reduced);
    if let Some(previous) = state.previous.filter(|_| fade < 1.0) {
        let zoom = 1.0 + BACKDROP_ZOOM * (1.0 + state.elapsed / BACKDROP_EVERY);
        assets::cover_with(ui, Picture::ALL[previous], hero, zoom, 1.0);
    }
    let zoom = if reduced { 1.0 } else { state.zoom() };
    assets::cover_with(ui, Picture::ALL[state.shown], hero, zoom, fade);
    ctx.data_mut(|d| d.insert_temp(id, (state, now)));
    if moving {
        if state.fade(reduced) < 1.0 {
            ctx.request_repaint();
        } else {
            // The zoom creeps: a frame now and then is enough
            ctx.request_repaint_after(std::time::Duration::from_millis(40));
        }
    }
}

/// The dashes that choose a picture, at the bottom right of the hero, over its veils.
fn backdrop_dashes(app: &App, ui: &mut Ui, hero: Rect) {
    let ctx = ui.ctx().clone();
    let id = egui::Id::unique("play-backdrop");
    let Some((mut state, then)) = ctx.data(|d| d.get_temp::<(Backdrop, f64)>(id)) else {
        return;
    };
    let (dash, gap) = (vec2(22.0, 3.0), 6.0);
    let count = Picture::ALL.len() as f32;
    let left = hero.right() - GUTTER - count * dash.x - (count - 1.0) * gap;
    for n in 0..Picture::ALL.len() {
        let x = left + n as f32 * (dash.x + gap);
        let hit = Rect::from_min_size(pos2(x, hero.bottom() - 26.0), vec2(dash.x, 18.0));
        let response = ui.interact(hit, id.with(n), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::Role::RadioButton,
                true,
                n == state.shown,
                format!("{} {}", app.t.picture, n + 1),
            )
        });
        let hover = motion::hover(&ctx, response.id, response.hovered());
        let lit = motion::toggle(&ctx, id.with(("lit", n)), n == state.shown, motion::HOVER);
        let color = motion::mix(
            theme::alpha(c::FG_STRONG, 0.35 + 0.3 * hover),
            c::ACCENT,
            lit,
        );
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(x, hit.center().y - dash.y / 2.0), dash),
            0.0,
            color,
        );
        if response.clicked() {
            state = state.choose(n);
            ctx.data_mut(|d| d.insert_temp(id, (state, then)));
            ctx.request_repaint();
        }
    }
}

pub fn tab(app: &mut App, ui: &mut Ui, rect: Rect) {
    let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - BAR), rect.max);
    let hero = Rect::from_min_max(rect.min, pos2(rect.right(), bar.top()));
    let id = app.selected();
    let Some(installation) = app.config.get(&id).cloned() else {
        return;
    };
    backdrop(app, ui, hero, &installation);
    gradient(
        ui.painter(),
        hero,
        c::BG,
        &[
            (0.0, 0.25),
            (0.25, 0.0),
            (0.45, 0.0),
            (0.8, 0.8),
            (1.0, 1.0),
        ],
    );
    // A veil from the left, for the text over the picture to read
    let mut mesh = egui::Mesh::default();
    let veil = Rect::from_min_max(
        hero.min,
        pos2(hero.left() + hero.width() * 0.7, hero.bottom()),
    );
    for (x, opacity) in [(veil.left(), 0.7), (veil.right(), 0.0)] {
        let color = theme::alpha(c::BG, opacity);
        mesh.colored_vertex(pos2(x, veil.top()), color);
        mesh.colored_vertex(pos2(x, veil.bottom()), color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
    let teaser = Rect::from_min_max(
        pos2(hero.left() + GUTTER + 8.0, hero.top() + 24.0),
        pos2(
            (hero.left() + GUTTER + 560.0).min(hero.right() - GUTTER),
            hero.bottom() - 20.0,
        ),
    );
    backdrop_dashes(app, ui, hero);
    network_chip(app, ui, hero);
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(teaser)
            .layout(egui::Layout::bottom_up(egui::Align::Min)),
        |ui| teaser_text(app, ui, &installation),
    );

    let painter = ui.painter();
    painter.rect_filled(bar, 0.0, c::SIDE);
    painter.rect_filled(
        Rect::from_min_size(bar.min, vec2(bar.width(), 1.0)),
        0.0,
        c::LINE_SOFT,
    );
    // The installation and the big button (or the download that stands for it), side by side
    // in the middle of the bar: the account is the side bar's
    let (selector, slot) = bar_places(bar);
    installation_selector(app, ui, selector, &installation);
    match app.version_of(&id).filter(|v| app.download_of(v).is_some()) {
        Some(version) => {
            let rect = slot;
            // Where the review snapshots find its Cancel
            ui.ctx()
                .data_mut(|d| d.insert_temp(egui::Id::unique("download-bar"), rect));
            download_bar(app, ui, rect, &version);
        }
        None => play_button(
            app,
            ui,
            Rect::from_center_size(slot.center(), PLAY),
            &installation,
        ),
    }
}

/// The server the selected installation plays on.
fn installation_server(app: &App) -> crate::official::Server {
    app.config
        .get(&app.selected())
        .map_or(crate::official::Server::Official, |i| i.server())
}

/// How busy the server of the selected installation is, in the top right corner of the
/// picture: once its hub answered, never a guess.
fn network_chip(app: &App, ui: &mut Ui, hero: Rect) {
    if app.is_older_installation(&app.selected()) {
        return;
    }
    let Some(network) = app
        .status_of(&app.selected())
        .and_then(|o| o.network.as_ref())
    else {
        return;
    };
    let text = fill(
        match installation_server(app) {
            crate::official::Server::Official => app.t.official_network,
            crate::official::Server::Test => app.t.test_network,
        },
        &[&network.players.to_string(), &network.games.to_string()],
    );
    let painter = ui.painter();
    let galley = painter.layout_no_wrap(text, theme::body_font(13.0), c::FG);
    let size = vec2(
        10.0 + 8.0 + 8.0 + galley.size().x + 10.0,
        galley.size().y + 12.0,
    );
    let rect = Rect::from_min_size(pos2(hero.right() - 20.0 - size.x, hero.top() + 18.0), size);
    painter.rect_filled(rect, 0.0, theme::alpha(c::BG, 0.85));
    painter.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, c::LINE),
        egui::StrokeKind::Inside,
    );
    painter.rect_filled(
        Rect::from_min_size(
            pos2(rect.left() + 10.0, rect.center().y - 4.0),
            vec2(8.0, 8.0),
        ),
        0.0,
        c::OK_DOT,
    );
    painter.galley(
        pos2(rect.left() + 26.0, rect.center().y - galley.size().y / 2.0),
        galley,
        c::FG,
    );
}

/// The room between the selector and the slot of the big button.
const BAR_GAP: f32 = 24.0;

/// Where the bar puts the installation's selector and the slot of the big button (wide enough
/// for the download that takes its place): together in its middle, the selector narrower when
/// the window is.
fn bar_places(bar: Rect) -> (Rect, Rect) {
    let slot = vec2(PLAY.x + 90.0, PLAY.y);
    let room = bar.width() - 2.0 * GUTTER - slot.x - BAR_GAP;
    let selector = room.clamp(120.0, 300.0);
    let left = bar.center().x - (selector + BAR_GAP + slot.x) / 2.0;
    let left = left.max(bar.left() + GUTTER);
    (
        Rect::from_min_size(pos2(left, bar.center().y - 26.0), vec2(selector, 52.0)),
        Rect::from_min_size(
            pos2(left + selector + BAR_GAP, bar.center().y - slot.y / 2.0),
            slot,
        ),
    )
}

/// A vertical gradient of `color` over `rect`: each stop is a height (0 to 1) and an opacity.
pub fn gradient(painter: &egui::Painter, rect: Rect, color: Color32, stops: &[(f32, f32)]) {
    let mut mesh = egui::Mesh::default();
    for (n, (at, opacity)) in stops.iter().enumerate() {
        let y = rect.top() + rect.height() * at;
        let color = theme::alpha(color, *opacity);
        mesh.colored_vertex(Pos2::new(rect.left(), y), color);
        mesh.colored_vertex(Pos2::new(rect.right(), y), color);
        if n > 0 {
            let i = (n as u32) * 2;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// The first sentence of a point of the notes: what it is about.
pub fn headline(item: &str) -> &str {
    let line = item.lines().next().unwrap_or_default();
    match line.find(". ") {
        Some(end) => &line[..=end],
        None => line,
    }
}

/// Over the picture, from the bottom up: a link to the notes, the first points of the notes of
/// the version the installation runs, the version and its channel.
fn teaser_text(app: &mut App, ui: &mut Ui, installation: &Installation) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    let version = app.version_of(&installation.id);
    let build = version.as_deref().and_then(|v| app.build(v));
    ui.spacing_mut().item_spacing.y = 6.0;
    if app.runs_older(installation) {
        let text = super::older::banner(t, version.as_deref().unwrap_or_default());
        egui::Frame::new()
            .fill(theme::alpha(c::WARN_BG, 0.9))
            .stroke(egui::Stroke::new(2.0, c::WARN_DOT))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(RichText::new(text).color(c::WARN).size(13.0))
                        .wrap()
                        .halign(egui::Align::Min),
                );
            });
        ui.add_space(4.0);
    } else if installation.server() == crate::official::Server::Test {
        ui.add(
            egui::Label::new(RichText::new(t.nightly_on_test).color(c::FG_2).size(13.0))
                .wrap()
                .halign(egui::Align::Min),
        );
        ui.add_space(4.0);
    }
    let items: Vec<String> = build
        .as_ref()
        .and_then(|b| match app.notes_of(&ctx, b) {
            Some(Ok(notes)) => Some(
                notes
                    .sections
                    .iter()
                    .flat_map(|s| &s.areas)
                    .flat_map(|a| &a.items)
                    .take(2)
                    .map(|item| headline(item).to_string())
                    .collect(),
            ),
            _ => None,
        })
        .unwrap_or_default();
    if let Some(build) = build.as_ref().filter(|b| b.notes_url.is_some()) {
        ui.add_space(4.0);
        if ui.add(Button::new(t.read_patch_notes).small()).clicked() {
            app.open_notes(&build.version);
        }
    }
    for item in items.iter().rev() {
        ui.add(
            egui::Label::new(RichText::new(item).color(c::FG).size(15.0))
                .wrap()
                .halign(egui::Align::Min),
        );
    }
    if version.is_none() {
        let why = if app.index_loading() {
            t.reading_index
        } else {
            t.no_version_for_installation
        };
        ui.label(RichText::new(why).color(c::FG_2));
    }
    ui.add_space(2.0);
    let title = version
        .as_deref()
        .map(version_label)
        .unwrap_or_else(|| installation.name.clone());
    ui.add(
        egui::Label::new(
            RichText::new(title)
                .font(theme::display_font(32.0))
                .color(c::FG_STRONG),
        )
        .wrap(),
    );
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let older = app.runs_older(installation);
        let (label, tone) = if older {
            (t.channel_older, Tone::Accent)
        } else if installation.is_nightly() {
            (t.channel_nightly, Tone::Mode)
        } else {
            (t.channel_stable, Tone::Ok)
        };
        widgets::pill(ui, label, tone);
        if older {
            widgets::pill(ui, t.solo, Tone::Accent);
        }
        if let Some(build) = &build {
            ui.label(RichText::new(build.day()).color(c::FG_2).size(13.0));
        }
    });
}

/// What the selector says under an installation's name: its version, when it was played, and
/// what its folder takes once measured.
fn selector_line(app: &App, installation: &Installation) -> String {
    let t = app.t;
    let mut parts = vec![app
        .version_of(&installation.id)
        .map_or_else(|| "…".into(), |v| version_label(&v))];
    // A shortcut is never played itself: the installation of its version is
    if !installation.is_shortcut() {
        parts.push(match installation.last_played {
            Some(at) => i18n::ago(t, at),
            None => t.never_played.to_string(),
        });
    }
    let folder = app.config.game_folder(&app.layout, installation);
    if let Some(size) = app
        .disk
        .usage
        .as_ref()
        .and_then(|u| u.folder(&folder))
        .map(|f| f.size)
        .filter(|size| *size >= 50_000)
    {
        parts.push(theme::size(size, app.language()));
    }
    parts.join(" · ")
}

/// The installation that the big button plays: its icon, name, version, last game and size; a
/// click opens the list of the installations to choose another, which the arrows walk and Enter
/// plays.
fn installation_selector(app: &mut App, ui: &mut Ui, rect: Rect, installation: &Installation) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    let response = ui.interact(
        rect,
        egui::Id::unique("installation-selector"),
        Sense::click(),
    );
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &installation.name));
    super::snapshots::mark(&ctx, "selector", rect.center());
    let popup_id = egui::Popup::default_response_id(&response);
    let open = egui::Popup::is_id_open(&ctx, popup_id);
    let hover = motion::hover(&ctx, response.id, response.hovered() || open);
    let turned = motion::toggle(&ctx, response.id.with("open"), open, motion::HOVER);
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, motion::mix(c::BG, c::SURFACE_2, hover));
    painter.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, motion::mix(c::LINE, c::LINE_HOVER, hover)),
        egui::StrokeKind::Inside,
    );
    let icon = Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(36.0, 36.0));
    widgets::slot(painter, icon, installation.icon());
    let text = Rect::from_min_max(
        pos2(icon.right() + 10.0, rect.top()),
        pos2(rect.right() - 28.0, rect.bottom()),
    );
    let clipped = painter.with_clip_rect(text);
    let response = widgets::fitted_text(
        &clipped,
        response,
        pos2(text.left(), rect.top() + 9.0),
        &installation.name,
        theme::medium_font(14.0),
        c::FG_STRONG,
        text.width(),
    );
    let response = widgets::fitted_text(
        &clipped,
        response,
        pos2(text.left(), rect.top() + 28.0),
        &selector_line(app, installation),
        theme::body_font(12.0),
        c::MUTED,
        text.width(),
    );
    // A chevron that turns over when the list is open
    let center = pos2(rect.right() - 16.0, rect.center().y);
    let flip = 1.0 - 2.0 * turned;
    painter.add(egui::Shape::convex_polygon(
        vec![
            center + vec2(-5.0, 3.0 * flip),
            center + vec2(5.0, 3.0 * flip),
            center + vec2(0.0, -3.0 * flip),
        ],
        motion::mix(c::FG_2, c::FG_STRONG, hover),
        egui::Stroke::NONE,
    ));

    // The list, in the order of the Installations tab; the arrows move a highlight in it
    let all = &app.config.installations;
    let list: Vec<Installation> =
        installations::shortcuts(all, true, true, app.config.settings.show_nightly)
            .into_iter()
            .chain(installations::visible(all, "", app.config.sort, true, true))
            .cloned()
            .collect();
    let highlight_id = egui::Id::unique("selector-highlight");
    let current = list.iter().position(|i| i.id == installation.id);
    let mut highlight = if open {
        ctx.data(|d| d.get_temp::<usize>(highlight_id))
            .or(current)
            .unwrap_or_default()
    } else {
        current.unwrap_or_default()
    };
    let mut chosen = None;
    let mut play = false;
    if open && !list.is_empty() {
        let (down, up, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            )
        });
        if down {
            highlight = (highlight + 1) % list.len();
        }
        if up {
            highlight = (highlight + list.len() - 1) % list.len();
        }
        if enter {
            chosen = list.get(highlight).map(|i| i.id.clone());
            play = true;
        }
    }
    ctx.data_mut(|d| d.insert_temp(highlight_id, highlight));
    let shown = egui::Popup::menu(&response)
        .align(egui::RectAlign::TOP_START)
        .width(rect.width().max(300.0))
        .frame(widgets::menu_frame())
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (n, other) in list.iter().enumerate() {
                let row = selector_row(app, ui, other, other.id == installation.id, n == highlight);
                if row.hovered() {
                    ui.ctx().data_mut(|d| d.insert_temp(highlight_id, n));
                }
                if row.clicked() {
                    chosen = Some(other.id.clone());
                }
            }
            ui.add_space(2.0);
            if widgets::menu_item(ui, t.manage_installations, false).clicked() {
                chosen = Some(String::new());
            }
        });
    widgets::opening(&ctx, shown, true);
    if play {
        egui::Popup::close_id(&ctx, popup_id);
    }
    match chosen.as_deref() {
        Some("") => app.tab = super::Tab::Installations,
        Some(id) => {
            app.config.selected = Some(id.to_string());
            app.save();
            if play {
                app.play(&ctx, id);
            }
        }
        None => {}
    }
}

fn selector_row(
    app: &App,
    ui: &mut Ui,
    installation: &Installation,
    chosen: bool,
    highlighted: bool,
) -> egui::Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, 44.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::MenuItem, true, chosen, &installation.name)
    });
    widgets::row_hover(ui, rect, &response, chosen || highlighted);
    let painter = ui.painter();
    if chosen {
        // The one played now: the accent's edge at its left
        painter.rect_filled(
            Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
            0.0,
            c::ACCENT,
        );
    }
    let icon = Rect::from_min_size(rect.min + vec2(8.0, 6.0), vec2(32.0, 32.0));
    widgets::slot(painter, icon, installation.icon());
    let clip = Rect::from_min_max(pos2(icon.right() + 10.0, rect.top()), rect.max);
    let clipped = painter.with_clip_rect(clip);
    let response = widgets::fitted_text(
        &clipped,
        response,
        pos2(clip.left(), rect.top() + 6.0),
        &installation.name,
        theme::medium_font(14.0),
        c::FG_STRONG,
        clip.width() - 8.0,
    );
    widgets::fitted_text(
        &clipped,
        response,
        pos2(clip.left(), rect.top() + 24.0),
        &selector_line(app, installation),
        theme::body_font(12.0),
        c::MUTED,
        clip.width() - 8.0,
    )
}

/// The big button: play, install, update, or the game under way.
fn play_button(app: &mut App, ui: &mut Ui, rect: Rect, installation: &Installation) {
    let t = app.t;
    let version = app.version_of(&installation.id);
    let running = app
        .game_of(&installation.id)
        .map(|g| g.started.elapsed().as_secs());
    let action = action(
        installation,
        version.as_deref(),
        &app.installed,
        false,
        running,
    );
    let minutes = running.unwrap_or_default() / 60;
    let label = match action {
        Action::Play | Action::Downloading => t.play.to_string(),
        Action::Install => t.install.to_string(),
        Action::Update => t.update.to_string(),
        Action::Launching => t.launching.to_string(),
        Action::Playing if minutes == 0 => t.playing.to_string(),
        Action::Playing => fill(t.playing_for, &[&minutes.to_string()]),
    };
    let under = match action {
        Action::Install | Action::Update => version
            .as_deref()
            .and_then(|v| app.download_size(v))
            .map(|size| fill(t.size_to_download, &[&theme::size(size, app.language())])),
        // The version it plays, under JOUER
        Action::Play => version.as_deref().map(version_label),
        _ => None,
    };
    let enabled = !matches!(action, Action::Playing | Action::Launching);
    let response = ui.interact(
        rect,
        egui::Id::unique("play-button"),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
    let look = widgets::button_face(ui, rect, &response, Variant::Primary, false);
    let painter = ui.painter();
    let ink = look.ink;
    let shift = look.offset.y;
    let launching = action == Action::Launching && !motion::reduced(ui.ctx());
    let lift = if under.is_some() || launching {
        8.0
    } else {
        0.0
    };
    // A long label (the minutes of a game) in a smaller size rather than over the edges
    let size = if painter
        .layout_no_wrap(label.clone(), theme::display_font(26.0), ink)
        .size()
        .x
        > rect.width() - 28.0
    {
        20.0
    } else {
        26.0
    };
    painter.text(
        pos2(rect.center().x, rect.center().y - lift + shift - 1.0),
        Align2::CENTER_CENTER,
        label,
        theme::display_font(size),
        ink,
    );
    if launching {
        // A band that runs along a track: the window is on its way
        let track = Rect::from_min_max(
            pos2(rect.left() + 40.0, rect.center().y + 13.0),
            pos2(rect.right() - 40.0, rect.center().y + 17.0),
        );
        painter.rect_filled(track, 0.0, theme::alpha(ink, 0.2));
        let time = ui.ctx().input(|i| i.time) as f32;
        let at = (time / 1.4).fract() * 1.4 - 0.4;
        let band = Rect::from_min_max(
            pos2(track.left() + track.width() * at.max(0.0), track.top()),
            pos2(
                track.left() + track.width() * (at + 0.4).min(1.0),
                track.bottom(),
            ),
        );
        painter.rect_filled(band, 0.0, theme::alpha(ink, 0.7));
        ui.ctx().request_repaint();
    }
    if let Some(under) = under {
        painter.text(
            pos2(rect.center().x, rect.center().y + 16.0 + shift),
            Align2::CENTER_CENTER,
            under,
            theme::medium_font(12.0),
            theme::alpha(ink, 0.8),
        );
    }
    if response.clicked() {
        let ctx = ui.ctx().clone();
        app.play(&ctx, &installation.id);
    }
}

/// In place of the big button while its version downloads: how far, and a cancel.
fn download_bar(app: &mut App, ui: &mut Ui, rect: Rect, version: &str) {
    let t = app.t;
    let Some(download) = app.download_of(version) else {
        return;
    };
    let load = |n: &std::sync::atomic::AtomicU64| n.load(std::sync::atomic::Ordering::Relaxed);
    let (done, total) = (
        load(&download.progress.done),
        load(&download.progress.total),
    );
    let fraction = download.progress.fraction();
    let language = app.language();
    let line = match download.progress.stage() {
        Stage::Verifying => t.stage_verify.to_string(),
        Stage::Unpacking => t.stage_unpack.to_string(),
        _ => fill(
            t.downloading_progress,
            &[
                &format!("{:.0}", fraction * 100.0),
                &theme::size(done, language),
                &theme::size(total.max(done), language),
            ],
        ),
    };
    let cancel_width = 84.0;
    let column = Rect::from_min_max(
        rect.min,
        pos2(rect.right() - cancel_width - 12.0, rect.max.y),
    );
    let painter = ui.painter();
    painter.with_clip_rect(column).text(
        pos2(column.left(), column.top() + 8.0),
        Align2::LEFT_TOP,
        line,
        theme::medium_font(13.0),
        c::FG,
    );
    widgets::progress(
        painter,
        Rect::from_min_max(
            pos2(column.left(), column.bottom() - 22.0),
            pos2(column.right(), column.bottom() - 8.0),
        ),
        fraction,
    );
    let cancel = Rect::from_min_size(
        pos2(rect.right() - cancel_width, rect.center().y - 18.0),
        vec2(cancel_width, 36.0),
    );
    let clicked = ui
        .put(
            cancel,
            Button::new(t.cancel)
                .min_size(cancel.size())
                .hint(t.resumes_later),
        )
        .clicked();
    if clicked {
        app.cancel_download(version);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn the_big_button_installs_updates_or_plays_as_the_disk_says() {
        let config = Config::default();
        let mut nightly = config.get("nightly").unwrap().clone();
        let (old, new) = (
            "0.27.0-nightly.1".to_string(),
            "0.27.0-nightly.2".to_string(),
        );
        // Nothing on disk: install
        assert_eq!(
            action(&nightly, Some(&new), &[], false, None),
            Action::Install
        );
        // What it ran before is there, a newer build is out: update
        nightly.last_version = Some(old.clone());
        assert_eq!(
            action(
                &nightly,
                Some(&new),
                std::slice::from_ref(&old),
                false,
                None
            ),
            Action::Update
        );
        // The newer build is there: play
        assert_eq!(
            action(
                &nightly,
                Some(&new),
                &[old.clone(), new.clone()],
                false,
                None
            ),
            Action::Play
        );
        // A game under way, or a download, wins over the rest
        assert_eq!(
            action(
                &nightly,
                Some(&new),
                &[],
                false,
                Some(LAUNCHING_SECONDS * 10)
            ),
            Action::Playing
        );
        assert_eq!(
            action(&nightly, Some(&new), &[], true, None),
            Action::Downloading
        );
        // Without any version (no index yet), Play explains why when clicked
        assert_eq!(action(&nightly, None, &[], false, None), Action::Play);
    }

    #[test]
    fn a_game_just_started_is_launching_then_playing() {
        let nightly = Config::default().get("nightly").unwrap().clone();
        let version = "0.27.0-nightly.2".to_string();
        let installed = std::slice::from_ref(&version);
        let at = |seconds| action(&nightly, Some(&version), installed, false, Some(seconds));
        assert_eq!(at(0), Action::Launching);
        assert_eq!(at(LAUNCHING_SECONDS), Action::Playing);
        // Never back to launching while it runs
        let states: Vec<Action> = (0..LAUNCHING_SECONDS * 4).map(at).collect();
        let first_playing = states.iter().position(|a| *a == Action::Playing).unwrap();
        assert!(states[first_playing..]
            .iter()
            .all(|a| *a == Action::Playing));
        assert!(states[..first_playing]
            .iter()
            .all(|a| *a == Action::Launching));
    }

    #[test]
    fn the_pictures_come_in_turn_and_hold_still_when_stopped() {
        let count = Picture::ALL.len();
        let mut backdrop = Backdrop::new(0);
        let mut seen = vec![backdrop.shown];
        // A frame at a time, long enough for every picture to come and go
        let dt = 1.0 / 30.0;
        let frames = ((BACKDROP_EVERY / dt) as usize + 2) * count;
        for _ in 0..frames {
            backdrop = backdrop.step(dt, true, count);
            if seen.last() != Some(&backdrop.shown) {
                seen.push(backdrop.shown);
            }
        }
        let mut all = seen.clone();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), count, "every picture shows");
        assert!(
            seen.windows(2).all(|w| w[1] == (w[0] + 1) % count),
            "in turn"
        );
        // Stopped (a game runs), nothing moves
        let still = backdrop.step(BACKDROP_EVERY * 3.0, false, count);
        assert_eq!(still, backdrop);
        // A new picture fades in from the last; the first shows at once
        assert_eq!(Backdrop::new(0).fade(false), 1.0);
        let chosen = Backdrop::new(0).choose(2);
        assert!(chosen.fade(false) < 1.0);
        assert_eq!(chosen.fade(true), 1.0, "at once with reduced animations");
        assert!(chosen.step(BACKDROP_EVERY / 2.0, true, count).zoom() > chosen.zoom());
    }
}
