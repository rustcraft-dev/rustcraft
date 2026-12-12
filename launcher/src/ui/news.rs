//! What the versions bring. The Patch notes tab holds the detail of every version: a list, newest
//! first, filtered by channel and searched in the text of the notes, then a version's whole notes
//! with their contents at the left. The News page of the side bar is the shop window: the stable
//! versions only, the newest in large, its title and what it brings first.

use egui::{pos2, vec2, Rect, RichText, Sense, Ui, UiBuilder};

use super::{
    assets::{self, Picture},
    motion,
    play::{gradient, headline},
    shell::GUTTER,
    theme::{self, c},
    widgets::{self, Button, Tone},
    App,
};
use crate::{
    i18n::fill,
    index::{compare_versions, version_label, Build, Channel},
    notes::Notes,
};

/// The widest a column of text is read.
const READ_WIDTH: f32 = 760.0;
/// The width of the contents beside a version's notes, and the narrowest page that has them.
const CONTENTS: f32 = 200.0;
const CONTENTS_FROM: f32 = 860.0;

/// The cards of a grid: how many go in a row of `width`, and how wide each is.
pub fn grid_columns(width: f32, smallest: f32, gap: f32) -> (usize, f32) {
    let columns = (((width + gap) / (smallest + gap)).floor() as usize).max(1);
    let card = (width - gap * (columns as f32 - 1.0)) / columns as f32;
    (columns, card)
}

fn channel_pill(app: &App, ui: &mut Ui, channel: Channel) {
    match channel {
        Channel::Stable => widgets::pill(ui, app.t.channel_stable, Tone::Ok),
        Channel::Nightly => widgets::pill(ui, app.t.channel_nightly, Tone::Mode),
    };
}

/// When `build` was built, said relatively, the full date under the pointer.
fn built(app: &App, ui: &mut Ui, build: &Build, text: impl Fn(String) -> RichText) {
    match build.time() {
        Some(at) => {
            widgets::when(ui, app.t, at, text(crate::i18n::ago(app.t, at)));
        }
        None => {
            ui.label(text(build.day()));
        }
    }
}

/// The first points of `notes`, as headlines.
fn headlines(notes: &Notes, count: usize) -> Vec<String> {
    notes
        .sections
        .iter()
        .flat_map(|s| &s.areas)
        .flat_map(|a| &a.items)
        .take(count)
        .map(|item| headline(item).to_string())
        .collect()
}

/// What a section of the notes counts as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    New,
    Fix,
    Other,
}

fn kind_of(section: &str) -> Kind {
    let section = section.to_lowercase();
    if section.starts_with("new") || section.starts_with("feature") {
        Kind::New
    } else if section.starts_with("fix") {
        Kind::Fix
    } else {
        Kind::Other
    }
}

/// How many points of each kind `notes` hold: new things, fixes, the rest.
pub fn counts(notes: &Notes) -> [(Kind, usize); 3] {
    let mut counts = [(Kind::New, 0), (Kind::Fix, 0), (Kind::Other, 0)];
    for section in &notes.sections {
        let items: usize = section.areas.iter().map(|a| a.items.len()).sum();
        let kind = kind_of(&section.kind);
        if let Some(slot) = counts.iter_mut().find(|(k, _)| *k == kind) {
            slot.1 += items;
        }
    }
    counts
}

fn counts_line(app: &App, notes: &Notes) -> String {
    let t = app.t;
    counts(notes)
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(kind, n)| {
            let template = match (kind, *n == 1) {
                (Kind::New, false) => t.count_new,
                (Kind::New, true) => t.count_new_one,
                (Kind::Fix, false) => t.count_fixes,
                (Kind::Fix, true) => t.count_fix_one,
                (Kind::Other, false) => t.count_other,
                (Kind::Other, true) => t.count_other_one,
            };
            fill(template, &[&n.to_string()])
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// Whether `notes` (or the version's name) say every word of `query`, whatever their case.
pub fn matches(query: &str, label: &str, notes: Option<&Notes>) -> bool {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    if words.is_empty() {
        return true;
    }
    let mut text = label.to_lowercase();
    if let Some(notes) = notes {
        text.push('\n');
        text.push_str(&notes.introduction.to_lowercase());
        for section in &notes.sections {
            text.push('\n');
            text.push_str(&section.kind.to_lowercase());
            for area in &section.areas {
                text.push('\n');
                text.push_str(&area.name.to_lowercase());
                for item in &area.items {
                    text.push('\n');
                    text.push_str(&item.to_lowercase());
                }
            }
        }
    }
    words.iter().all(|w| text.contains(w.as_str()))
}

/// A point of the notes and the sub-points its list held: the notes join an indented list to
/// its point with " - ".
fn split_item(item: &str) -> (&str, Vec<&str>) {
    let mut parts = item.split(" - ");
    let lead = parts.next().unwrap_or_default();
    (
        lead,
        parts.map(str::trim).filter(|p| !p.is_empty()).collect(),
    )
}

/// The builds that have notes, newest first.
fn with_notes(app: &App) -> Vec<Build> {
    app.builds()
        .into_iter()
        .filter(|b| b.notes_url.is_some())
        .collect()
}

/// The title of the notes of `build`.
fn title_of(app: &App, build: &Build) -> String {
    match build.channel {
        Channel::Nightly => fill(app.t.news_of_nightly, &[&build.day()]),
        Channel::Stable => fill(app.t.news_of_version, &[&version_label(&build.version)]),
    }
}

/// While the index is read: grey shapes in the place of `rows` rows; else why there is nothing.
fn empty(app: &App, ui: &mut Ui, rows: usize, height: f32) {
    let t = app.t;
    if app.index_loading() && app.index.is_none() {
        // The shape of the rows to come: a frame, a title and lines that breathe
        for _ in 0..rows {
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            ui.painter().rect_stroke(
                rect,
                0.0,
                egui::Stroke::new(2.0, c::LINE_SOFT),
                egui::StrokeKind::Inside,
            );
            let inner = rect.shrink(16.0);
            let bar = |y: f32, share: f32, tall: f32| {
                Rect::from_min_size(
                    pos2(inner.left(), inner.top() + y),
                    vec2(inner.width() * share, tall),
                )
            };
            for (y, share, tall) in [
                (0.0, 0.2, 16.0),
                (28.0, 0.5, 20.0),
                (60.0, 0.9, 12.0),
                (80.0, 0.7, 12.0),
            ] {
                let shape = bar(y, share, tall);
                if shape.bottom() <= inner.bottom() {
                    widgets::skeleton(ui, shape);
                }
            }
            ui.add_space(8.0);
        }
    } else if let Some(error) = &app.index_error {
        ui.label(theme::danger(format!("{}: {error}", t.index_unreachable)));
    } else {
        ui.label(theme::muted(t.no_notes));
    }
}

/// The Patch notes tab, over `rect`.
pub fn patch_notes(app: &mut App, ui: &mut Ui, rect: Rect) {
    let builds = with_notes(app);
    if let Some(build) = app
        .notes_open
        .clone()
        .and_then(|v| builds.iter().find(|b| b.version == v).cloned())
    {
        return version_page(app, ui, rect, &build);
    }
    let inner = Rect::from_min_max(
        pos2(rect.left() + GUTTER, rect.top() + 24.0),
        pos2(rect.right() - GUTTER, rect.bottom()),
    );
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        toolbar(app, ui);
        ui.add_space(16.0);
        egui::ScrollArea::vertical()
            .id_salt("patch-notes-list")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                list(app, ui, &builds);
                ui.add_space(24.0);
            });
    });
}

/// The channels shown and the search, over the list.
fn toolbar(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if ui
            .add(
                Button::new(t.filter_stable)
                    .small()
                    .selected(app.notes_stable),
            )
            .clicked()
        {
            app.notes_stable = !app.notes_stable;
        }
        if app.config.settings.show_nightly
            && ui
                .add(
                    Button::new(t.filter_nightly)
                        .small()
                        .selected(app.notes_nightly),
                )
                .clicked()
        {
            app.notes_nightly = !app.notes_nightly;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let width = ui.available_width().clamp(160.0, 320.0);
            widgets::field(ui, &mut app.notes_search, t.search_notes, width);
        });
    });
}

/// The versions the list shows: of the channels chosen, saying what is searched. `pending`
/// when the notes of some are still on their way.
fn shown(app: &mut App, ctx: &egui::Context, builds: &[Build]) -> (Vec<Build>, bool) {
    let query = app.notes_search.trim().to_string();
    let mut pending = false;
    let mut out = Vec::new();
    for build in builds {
        let channel = match build.channel {
            Channel::Stable => app.notes_stable,
            Channel::Nightly => app.notes_nightly,
        };
        if !channel {
            continue;
        }
        if query.is_empty() {
            out.push(build.clone());
            continue;
        }
        let label = format!("{} {}", version_label(&build.version), title_of(app, build));
        let notes = match app.notes_of(ctx, build) {
            Some(Ok(notes)) => Some(notes.clone()),
            Some(Err(_)) => None,
            None => {
                pending = true;
                None
            }
        };
        if matches(&query, &label, notes.as_ref()) {
            out.push(build.clone());
        }
    }
    (out, pending)
}

fn list(app: &mut App, ui: &mut Ui, builds: &[Build]) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    if builds.is_empty() {
        return empty(app, ui, 4, 120.0);
    }
    let (shown, pending) = shown(app, &ctx, builds);
    let width = ui.available_width().min(READ_WIDTH + 200.0);
    let mut open = None;
    for (n, build) in shown.iter().enumerate() {
        if row(app, ui, build, width, n == 0) {
            open = Some(build.version.clone());
        }
        ui.add_space(8.0);
    }
    if pending {
        ui.label(theme::faint(t.searching_notes));
        ui.add_space(8.0);
        widgets::skeleton_lines(ui, 3, 16.0);
    } else if shown.is_empty() {
        ui.add_space(8.0);
        ui.label(theme::muted(fill(t.no_match, &[app.notes_search.trim()])));
    }
    if open.is_some() {
        app.notes_open = open;
    }
}

/// A version in the list: its channel, name and date, whether it is installed, its first three
/// points whole and how many of each kind it holds. A click opens its notes.
fn row(app: &mut App, ui: &mut Ui, build: &Build, width: f32, first: bool) -> bool {
    let ctx = ui.ctx().clone();
    let id = ui.make_persistent_id(("notes-row", &build.version));
    // Its height of the last frame: the row answers the pointer under its buttons, which are
    // added after it and win
    let height: f32 = ctx.data(|d| d.get_temp(id)).unwrap_or(132.0);
    let top = ui.cursor().min;
    let rect = Rect::from_min_size(top, vec2(width, height));
    if !ui.is_rect_visible(rect) {
        ui.allocate_exact_size(rect.size(), Sense::hover());
        return false;
    }
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Link, true, version_label(&build.version))
    });
    let hover = motion::hover(&ctx, id, response.hovered());
    let ground = ui.painter().add(egui::Shape::Noop);
    let inner = Rect::from_min_size(top + vec2(16.0, 16.0), vec2(width - 32.0, f32::INFINITY));
    let drawn = ui
        .scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                channel_pill(app, ui, build.channel);
                built(app, ui, build, theme::faint);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    installed_state(app, ui, build);
                });
            });
            ui.label(
                RichText::new(title_of(app, build))
                    .font(theme::display_font(18.0))
                    .color(c::FG_STRONG),
            );
            match app.notes_of(&ctx, build).cloned() {
                Some(Ok(notes)) => {
                    for line in headlines(&notes, 3) {
                        point(ui, &line, c::FG_2);
                    }
                    let counts = counts_line(app, &notes);
                    if !counts.is_empty() {
                        ui.label(RichText::new(counts).color(c::FAINT).size(12.0));
                    }
                }
                Some(Err(_)) => {
                    ui.label(theme::faint(app.t.notes_unreachable));
                }
                None => widgets::skeleton_lines(ui, 3, 14.0),
            }
        })
        .response
        .rect;
    let rect = Rect::from_min_max(top, pos2(top.x + width, drawn.bottom() + 16.0));
    ctx.data_mut(|d| d.insert_temp(id, rect.height()));
    ui.painter().set(
        ground,
        egui::Shape::rect_filled(rect, 0.0, motion::mix(c::SURFACE, c::SURFACE_2, hover)),
    );
    ui.painter().rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, motion::mix(c::LINE, c::LINE_HOVER, hover)),
        egui::StrokeKind::Inside,
    );
    widgets::focus_ring(ui, rect, &response);
    if first {
        super::snapshots::mark(&ctx, "notes-row", rect.center());
    }
    ui.allocate_exact_size(
        vec2(width, (rect.bottom() - ui.cursor().top()).max(0.0)),
        Sense::hover(),
    );
    response.clicked()
}

/// A point of the notes, a square before it, wrapped.
fn point(ui: &mut Ui, text: &str, color: egui::Color32) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (square, _) = ui.allocate_exact_size(vec2(8.0, 16.0), Sense::hover());
        widgets::dot(
            ui.painter(),
            pos2(square.center().x, square.top() + 9.0),
            c::ACCENT,
        );
        ui.add(egui::Label::new(RichText::new(text).color(color)).wrap());
    });
}

/// Whether `build` is on the disk, and the button that goes with it: Install, its download,
/// or Play when an installation runs it.
fn installed_state(app: &mut App, ui: &mut Ui, build: &Build) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    ui.spacing_mut().item_spacing.x = 8.0;
    if let Some(download) = app.download_of(&build.version) {
        let percent = format!("{:.0}", download.progress.fraction() * 100.0);
        ui.label(theme::faint(fill(
            t.downloading_version,
            &[&version_label(&build.version), &percent],
        )));
        return;
    }
    if app.installed.contains(&build.version) {
        let runs = app
            .config
            .installations
            .iter()
            .find(|i| app.version_of(&i.id).as_deref() == Some(build.version.as_str()))
            .map(|i| i.id.clone());
        if let Some(id) = runs {
            if ui.add(Button::new(t.play_version).small()).clicked() {
                app.play(&ctx, &id);
            }
        }
        widgets::pill(ui, t.version_installed, Tone::Ok);
    } else {
        if build.file().is_some() && ui.add(Button::new(t.install_version).small()).clicked() {
            app.download(&ctx, &build.version, None, false);
        }
        ui.label(theme::faint(t.not_installed));
    }
}

/// The whole notes of `build`, over `rect`: a way back and to the versions beside it, the
/// contents at the left that follow the reading, then the notes.
fn version_page(app: &mut App, ui: &mut Ui, rect: Rect, build: &Build) {
    let t = app.t;
    let builds = with_notes(app);
    let at = builds.iter().position(|b| b.version == build.version);
    let mut go: Option<Option<String>> = None;
    let with_contents = rect.width() >= CONTENTS_FROM;
    let text_left = if with_contents {
        rect.left() + GUTTER + CONTENTS + 24.0
    } else {
        rect.left() + GUTTER
    };
    // On a wide window the page stops where the text does, its buttons with it
    let right = (text_left + READ_WIDTH + 16.0).min(rect.right() - GUTTER);
    let bar = Rect::from_min_max(
        pos2(rect.left() + GUTTER, rect.top() + 16.0),
        pos2(right, rect.top() + 48.0),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(bar)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if ui.add(Button::new(t.all_patch_notes).small()).clicked() {
                go = Some(None);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let newer = at
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|n| builds.get(n));
                if ui
                    .add_enabled(newer.is_some(), Button::new(t.newer).small())
                    .clicked()
                {
                    go = newer.map(|b| Some(b.version.clone()));
                }
                let older = at.and_then(|n| builds.get(n + 1));
                if ui
                    .add_enabled(older.is_some(), Button::new(t.older).small())
                    .clicked()
                {
                    go = older.map(|b| Some(b.version.clone()));
                }
            });
        },
    );
    let below = bar.bottom() + 16.0;
    let contents = Rect::from_min_max(
        pos2(rect.left() + GUTTER, below),
        pos2(rect.left() + GUTTER + CONTENTS, rect.bottom()),
    );
    let text = Rect::from_min_max(pos2(text_left, below), pos2(right, rect.bottom()));
    // The sections' headers as they lie this frame, to light the one read in the contents
    let mut headers: Vec<(String, f32)> = Vec::new();
    let jump = app.notes_jump.take();
    ui.scope_builder(UiBuilder::new().max_rect(text), |ui| {
        egui::ScrollArea::vertical()
            .id_salt(("patch-notes-version", &build.version))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                header(app, ui, build);
                notes_body(app, ui, build, jump, &mut headers);
                if let Some(page) = &build.page_url {
                    ui.add_space(16.0);
                    if ui.add(Button::new(t.release_page).small()).clicked() {
                        let _ = open::that(page);
                    }
                }
                ui.add_space(24.0);
            });
    });
    if with_contents && !headers.is_empty() {
        let reading = reading(&headers, text.top() + 48.0);
        ui.scope_builder(UiBuilder::new().max_rect(contents), |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(
                RichText::new(t.contents.to_uppercase())
                    .font(theme::medium_font(12.0))
                    .color(c::FAINT),
            );
            ui.add_space(4.0);
            for (n, (name, _)) in headers.iter().enumerate() {
                if contents_row(ui, name, n == reading).clicked() {
                    app.notes_jump = Some(n);
                }
            }
        });
    }
    if let Some(target) = go {
        app.notes_open = target;
    }
}

/// The section read: the last whose header went above `line`, or the first.
pub fn reading(headers: &[(String, f32)], line: f32) -> usize {
    headers
        .iter()
        .rposition(|(_, top)| *top <= line)
        .unwrap_or(0)
}

/// A row of the contents: lit with the accent when it is the section read.
fn contents_row(ui: &mut Ui, name: &str, lit: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Link, true, lit, name));
    let hover = widgets::row_hover(ui, rect, &response, false);
    let on = motion::toggle(ui.ctx(), response.id.with("lit"), lit, motion::SLIDE);
    let painter = ui.painter();
    painter.rect_filled(
        Rect::from_min_size(rect.min, vec2(4.0, rect.height())),
        0.0,
        motion::mix(c::LINE_SOFT, c::ACCENT, on),
    );
    let (galley, cut) = widgets::fit(
        painter,
        name,
        theme::body_font(14.0),
        c::FG,
        rect.width() - 16.0,
    );
    painter.galley_with_override_text_color(
        pos2(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0),
        galley,
        motion::mix(c::FG_2, c::FG_STRONG, on.max(hover)),
    );
    widgets::focus_ring(ui, rect, &response);
    if cut {
        widgets::tip(response, name)
    } else {
        response
    }
}

/// The name, channel, date and state of `build` over its notes.
fn header(app: &mut App, ui: &mut Ui, build: &Build) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        channel_pill(app, ui, build.channel);
        ui.label(theme::faint(version_label(&build.version)));
        built(app, ui, build, theme::faint);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            installed_state(app, ui, build);
        });
    });
    ui.add_space(8.0);
    ui.add(egui::Label::new(theme::heading(&title_of(app, build))).wrap());
    ui.add_space(8.0);
}

/// The notes of `build`: a warning when its protocol changed, then its points, kind by kind and
/// area by area. Each section's header goes in `headers`; the section `jump` is scrolled to.
fn notes_body(
    app: &mut App,
    ui: &mut Ui,
    build: &Build,
    jump: Option<usize>,
    headers: &mut Vec<(String, f32)>,
) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    // A build of another protocol than the one before it joins other servers
    let previous = app.index.as_ref().and_then(|i| {
        i.versions
            .iter()
            .filter(|b| b.channel == build.channel)
            .find(|b| compare_versions(&b.version, &build.version).is_lt())
            .cloned()
    });
    if let (Some(previous), Some(protocol)) = (&previous, &build.protocol) {
        if previous
            .protocol
            .as_ref()
            .is_some_and(|p| p.hash != protocol.hash)
        {
            egui::Frame::new()
                .fill(c::WARN_BG)
                .stroke(egui::Stroke::new(1.0, c::WARN_DOT))
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width().min(READ_WIDTH) - 24.0);
                    ui.label(RichText::new(t.protocol_changed).color(c::WARN));
                });
            ui.add_space(8.0);
        }
    }
    let width = ui.available_width().min(READ_WIDTH);
    match app.notes_of(&ctx, build).cloned() {
        None => {
            ui.scope(|ui| {
                ui.set_max_width(width);
                widgets::skeleton_lines(ui, 6, 16.0);
            });
        }
        Some(Err(e)) => {
            ui.label(theme::danger(format!("{}: {e}", t.notes_unreachable)));
        }
        Some(Ok(notes)) => {
            if !notes.introduction.is_empty() {
                ui.scope(|ui| {
                    ui.set_max_width(width);
                    ui.label(RichText::new(&notes.introduction).color(c::FG_2));
                });
                ui.add_space(8.0);
            }
            for (n, section) in notes.sections.iter().enumerate() {
                ui.add_space(8.0);
                let title = ui.label(
                    RichText::new(&section.kind)
                        .font(theme::display_font(18.0))
                        .color(c::FG_STRONG),
                );
                headers.push((section.kind.clone(), title.rect.top()));
                if jump == Some(n) {
                    title.scroll_to_me(Some(egui::Align::TOP));
                }
                for area in &section.areas {
                    if !area.name.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(area.name.to_uppercase())
                                .font(theme::medium_font(12.0))
                                .color(c::FAINT),
                        );
                    }
                    for item in &area.items {
                        let (lead, details) = split_item(item);
                        ui.scope(|ui| {
                            ui.set_max_width(width);
                            point(ui, lead, c::FG);
                            for detail in details {
                                ui.horizontal_top(|ui| {
                                    ui.add_space(16.0);
                                    ui.label(RichText::new("–").color(c::FAINT));
                                    ui.add(
                                        egui::Label::new(RichText::new(detail).color(c::FG_2))
                                            .wrap(),
                                    );
                                });
                            }
                        });
                    }
                    ui.add_space(8.0);
                }
            }
        }
    }
}

/// The News page: the stable versions only. The newest in large, its picture across the page;
/// the ones before in a grid of smaller cards. A card opens the version's patch notes.
pub fn page(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    ui.label(theme::heading(t.nav_news));
    ui.add_space(16.0);
    app.saw_news();
    let builds: Vec<Build> = with_notes(app)
        .into_iter()
        .filter(|b| b.channel == Channel::Stable)
        .take(7)
        .collect();
    let width = ui.available_width().min(1200.0);
    if builds.is_empty() {
        if app.index_loading() && app.index.is_none() {
            let (rect, _) = ui.allocate_exact_size(vec2(width, 320.0), Sense::hover());
            widgets::skeleton(ui, rect);
        } else if app.index.is_some() {
            ui.label(theme::muted(t.no_stable_yet));
        } else {
            empty(app, ui, 1, 320.0);
        }
        return;
    }
    let mut open = None;
    let hero_height = (width * 0.36).clamp(260.0, 400.0);
    if card(app, ui, &ctx, &builds[0], vec2(width, hero_height), 0, true) {
        open = Some(builds[0].version.clone());
    }
    if builds.len() > 1 {
        ui.add_space(24.0);
        ui.label(
            RichText::new(t.news_earlier)
                .font(theme::display_font(18.0))
                .color(c::FG_STRONG),
        );
        ui.add_space(8.0);
        let gap = 16.0;
        let (columns, card_width) = grid_columns(width, 280.0, gap);
        for (r, row) in builds[1..].chunks(columns).enumerate() {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (n, build) in row.iter().enumerate() {
                    let picture = 1 + r * columns + n;
                    if card(
                        app,
                        ui,
                        &ctx,
                        build,
                        vec2(card_width, 248.0),
                        picture,
                        false,
                    ) {
                        open = Some(build.version.clone());
                    }
                }
            });
            ui.add_space(gap);
        }
    }
    if let Some(version) = open {
        app.open_notes(&version);
    }
}

/// A card of the News: its picture, zooming a little under the pointer, over its title, date and
/// first points. `large` for the newest. The whole card opens the notes.
fn card(
    app: &mut App,
    ui: &mut Ui,
    ctx: &egui::Context,
    build: &Build,
    size: egui::Vec2,
    picture: usize,
    large: bool,
) -> bool {
    let t = app.t;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, title_of(app, build)));
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let hover = motion::hover(ctx, response.id, response.hovered());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, c::SURFACE);
    let image = if large {
        rect.shrink(2.0)
    } else {
        Rect::from_min_size(rect.min + vec2(2.0, 2.0), vec2(rect.width() - 4.0, 128.0))
    };
    // The picture grows by a few hundredths under the pointer, within its frame
    let grown = image.expand2(image.size() * 0.03 * hover);
    // Children that take no room in the row: the card took it
    {
        let mut child = ui.new_child(UiBuilder::new().max_rect(image));
        child.set_clip_rect(image.intersect(ui.clip_rect()));
        assets::cover(&child, Picture::ALL[picture % Picture::ALL.len()], grown);
    }
    let stops: &[(f32, f32)] = if large {
        &[(0.0, 0.1), (0.45, 0.2), (1.0, 0.95)]
    } else {
        &[(0.0, 0.0), (0.6, 0.1), (1.0, 0.85)]
    };
    gradient(ui.painter(), image, c::SURFACE, stops);
    let text = if large {
        Rect::from_min_max(
            pos2(rect.left() + 32.0, rect.top() + rect.height() * 0.4),
            rect.max - vec2(32.0, 24.0),
        )
    } else {
        Rect::from_min_max(
            pos2(rect.left() + 16.0, image.bottom() - 24.0),
            rect.max - vec2(16.0, 16.0),
        )
    };
    let notes = app.notes_of(ctx, build).cloned();
    {
        let ui = &mut ui.new_child(
            UiBuilder::new()
                .max_rect(text)
                .layout(egui::Layout::bottom_up(egui::Align::Min)),
        );
        {
            ui.set_clip_rect(text.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.y = 8.0;
            // Bottom up: the points first
            match &notes {
                Some(Ok(notes)) => {
                    let lines = headlines(notes, if large { 3 } else { 2 });
                    for line in lines.iter().rev() {
                        ui.add(
                            egui::Label::new(RichText::new(line).color(c::FG_2).size(if large {
                                14.0
                            } else {
                                13.0
                            }))
                            .truncate(),
                        );
                    }
                }
                Some(Err(_)) => {}
                None => {
                    for _ in 0..2 {
                        let (bar, _) = ui.allocate_exact_size(
                            vec2(ui.available_width() * 0.8, 12.0),
                            Sense::hover(),
                        );
                        widgets::skeleton(ui, bar);
                    }
                }
            }
            ui.add(
                egui::Label::new(
                    RichText::new(title_of(app, build))
                        .font(theme::display_font(if large { 32.0 } else { 18.0 }))
                        .color(c::FG_STRONG),
                )
                .truncate(),
            );
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if large {
                    widgets::pill(ui, t.news_latest, Tone::Accent);
                }
                built(app, ui, build, |s| {
                    RichText::new(s).color(c::FG_2).size(12.5)
                });
            });
        }
    }
    let painter = ui.painter();
    painter.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, motion::mix(c::LINE, c::LINE_HOVER, hover)),
        egui::StrokeKind::Inside,
    );
    widgets::focus_ring(ui, rect, &response);
    if large {
        super::snapshots::mark(ctx, "news-card", rect.center());
    }
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::parse;

    #[test]
    fn a_point_keeps_its_sub_points_apart_and_its_hyphens_whole() {
        let (lead, details) =
            split_item("Electricity goes aboard. - Motor: drives. - Co-op thruster");
        assert_eq!(lead, "Electricity goes aboard.");
        assert_eq!(details, ["Motor: drives.", "Co-op thruster"]);
        let (lead, details) = split_item("A well-made point");
        assert_eq!(lead, "A well-made point");
        assert!(details.is_empty());
    }

    #[test]
    fn a_grid_of_cards_never_spills_out_of_its_width() {
        for width in [200.0, 640.0, 960.0, 1064.0, 1800.0] {
            let (columns, card) = grid_columns(width, 250.0, 16.0);
            assert!(columns >= 1);
            let used = columns as f32 * card + (columns as f32 - 1.0) * 16.0;
            assert!(used <= width + 0.5, "{width}: {used}");
            // A card is never narrower than asked, unless one alone does not fit
            assert!(card >= 250.0 || columns == 1);
        }
    }

    const NOTES: &str = "Intro.\n\n## New\n\n### Abyss\n\n- Falls are real water.\n- Swifts nest in cliffs.\n\n## Fixes\n\n- A crash on start.\n\n## Balance\n\n- Bows draw slower.\n";

    #[test]
    fn the_search_finds_a_word_of_the_notes_whatever_its_case() {
        let notes = parse(NOTES);
        assert!(matches("", "v0.28", Some(&notes)));
        assert!(matches("SWIFTS", "v0.28", Some(&notes)));
        assert!(matches("abyss falls", "v0.28", Some(&notes)));
        assert!(matches("0.28", "v0.28", None));
        assert!(!matches("swifts dragons", "v0.28", Some(&notes)));
        assert!(!matches("swifts", "v0.28", None));
    }

    #[test]
    fn each_point_is_counted_once_under_its_kind() {
        let notes = parse(NOTES);
        let counts = counts(&notes);
        let total: usize = counts.iter().map(|(_, n)| n).sum();
        assert_eq!(total, notes.items());
        let of = |kind| counts.iter().find(|(k, _)| *k == kind).unwrap().1;
        assert!(of(Kind::New) > of(Kind::Fix));
        assert!(of(Kind::Fix) > 0 && of(Kind::Other) > 0);
    }

    #[test]
    fn the_contents_light_the_section_whose_header_went_by() {
        let headers: Vec<(String, f32)> = [("New", 100.0), ("Fixes", 600.0), ("Mods", 900.0)]
            .map(|(n, y)| (n.to_string(), y))
            .to_vec();
        assert_eq!(reading(&headers, 50.0), 0);
        assert_eq!(reading(&headers, 650.0), 1);
        assert_eq!(reading(&headers, 5000.0), 2);
    }
}
