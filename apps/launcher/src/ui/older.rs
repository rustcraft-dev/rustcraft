//! The older versions of the game in the Installations tab: their shortcut under Stable and
//! Nightly, and the list it opens, by year, the newest first, with the first sentence of each
//! one's notes and a detail at the right to install or play it. An older version plays alone,
//! each in its own installation and folder (`Config::older_installation`).

use egui::{pos2, vec2, Align2, Rect, RichText, Sense, Ui, UiBuilder};

use super::{
    motion,
    shell::GUTTER,
    theme::{self, c},
    widgets::{self, Button, Tone},
    App,
};
use crate::{
    config::BlockIcon,
    i18n::{fill, Texts},
    index::{version_label, Build, LaunchState},
    notes::Notes,
};

/// The minor number of the first version with the official network: those before never had a
/// server or friends.
const FIRST_NETWORKED_MINOR: u64 = 24;

/// Whether `build` runs, as its `launch` block says: one without the block does.
pub fn available(build: &Build) -> bool {
    build
        .launch
        .as_ref()
        .is_none_or(|launch| launch.state == LaunchState::Ok)
}

/// The older versions the list shows: those that run, or all of them with `unavailable`.
pub fn listed(older: Vec<Build>, unavailable: bool) -> Vec<Build> {
    older
        .into_iter()
        .filter(|b| unavailable || available(b))
        .collect()
}

/// The year `build` came out: of its `built_at`, else of its day.
pub fn year_of(build: &Build) -> String {
    build.day().chars().take(4).collect()
}

/// `builds` (newest first) by year, in that order.
pub fn by_year(builds: &[Build]) -> Vec<(String, Vec<&Build>)> {
    let mut years: Vec<(String, Vec<&Build>)> = Vec::new();
    for build in builds {
        let year = year_of(build);
        match years.last_mut() {
            Some((last, list)) if *last == year => list.push(build),
            _ => years.push((year, vec![build])),
        }
    }
    years
}

/// The first sentence of `notes`: of their introduction, else of their first point.
pub fn first_sentence(notes: &Notes) -> Option<String> {
    let text = Some(notes.introduction.trim())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or_else(|| {
            notes
                .sections
                .iter()
                .flat_map(|s| &s.areas)
                .flat_map(|a| &a.items)
                .next()
                .map(|item| super::play::headline(item).to_string())
        })?;
    let text = text.lines().next().unwrap_or_default().trim();
    let sentence = match text.find(". ") {
        Some(end) => &text[..=end],
        None => text,
    };
    Some(sentence.trim().to_string()).filter(|s| !s.is_empty())
}

/// The minor number of `version`: 7 of `0.7.0`.
fn minor(version: &str) -> Option<u64> {
    version
        .trim_start_matches('v')
        .split('.')
        .nth(1)?
        .parse()
        .ok()
}

/// What the band over an older version says: solo only, and why its network is gone.
pub fn banner(t: &Texts, version: &str) -> &'static str {
    match minor(version) {
        Some(minor) if minor < FIRST_NETWORKED_MINOR => t.older_banner_before,
        _ => t.older_banner_after,
    }
}

/// The line of the shortcut: from the oldest to the newest, and how many.
pub fn range_line(t: &Texts, older: &[Build]) -> Option<String> {
    let (newest, oldest) = (older.first()?, older.last()?);
    Some(fill(
        t.older_range,
        &[
            &version_label(&oldest.version),
            &version_label(&newest.version),
            &older.len().to_string(),
        ],
    ))
}

/// `dd/mm/yyyy` of `build`'s day.
fn date_of(build: &Build) -> String {
    let day = build.day();
    let parts: Vec<&str> = day.split('-').collect();
    match parts.as_slice() {
        [y, m, d] => format!("{d}/{m}/{y}"),
        _ => day,
    }
}

impl App {
    /// The older versions the index lists, newest first.
    pub fn older_builds(&self) -> Vec<Build> {
        self.index
            .as_ref()
            .map(|index| index.older().into_iter().cloned().collect())
            .unwrap_or_default()
    }
}

/// The shortcut of the older versions, under Stable and Nightly: a click opens their list.
pub fn shortcut(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let older = app.older_builds();
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 78.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t.older_versions));
    super::snapshots::mark(ui.ctx(), "older-shortcut", rect.center());
    let hover = motion::hover(ui.ctx(), response.id, response.hovered());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    if hover > 0.0 {
        painter.rect_filled(rect, 0.0, theme::alpha(c::SURFACE_2, 0.8 * hover));
    }
    let icon = Rect::from_min_size(
        pos2(rect.left() + 14.0, rect.center().y - 22.0),
        vec2(44.0, 44.0),
    );
    widgets::slot(painter, icon, BlockIcon::Stone);
    let text = Rect::from_min_max(pos2(icon.right() + 14.0, rect.top()), rect.max);
    let clipped = painter.with_clip_rect(text);
    clipped.text(
        pos2(text.left(), rect.top() + 12.0),
        Align2::LEFT_TOP,
        t.older_versions,
        theme::medium_font(15.0),
        c::FG_STRONG,
    );
    let line = range_line(t, &older).unwrap_or_else(|| t.older_none.to_string());
    for (n, (line, color)) in [
        (line, c::MUTED),
        (t.older_shortcut_hint.to_string(), c::FAINT),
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
    widgets::focus_ring(ui, rect, &response);
    if widgets::tip(response, t.older_shortcut_hint).clicked() {
        app.older_open = true;
    }
}

/// The list of the older versions, over the Installations tab.
pub fn page(app: &mut App, ui: &mut Ui, rect: Rect) {
    let t = app.t;
    let inner = Rect::from_min_max(
        pos2(rect.left() + GUTTER, rect.top() + 20.0),
        pos2(rect.right() - GUTTER, rect.bottom() - 16.0),
    );
    let builds = listed(app.older_builds(), app.older_unavailable);
    let chosen = app
        .older_selected
        .clone()
        .and_then(|v| builds.iter().find(|b| b.version == v).cloned())
        .or_else(|| builds.first().cloned());
    ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let back = ui.add(Button::new(t.older_back).small());
            super::snapshots::mark(ui.ctx(), "older-back", back.rect.center());
            if back.clicked() {
                app.older_open = false;
            }
            ui.label(
                RichText::new(t.older_versions)
                    .font(theme::display_font(18.0))
                    .color(c::FG_STRONG),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                widgets::check(ui, &mut app.older_unavailable, t.older_show_unavailable);
            });
        });
        ui.add_space(14.0);
        let height = ui.available_height().max(120.0);
        let width = ui.available_width();
        let list_width = (width * 0.55).clamp(280.0, 560.0);
        let list_rect = Rect::from_min_size(ui.cursor().min, vec2(list_width, height));
        let detail_rect = Rect::from_min_max(
            pos2(list_rect.right() + 16.0, list_rect.top()),
            pos2(inner.right(), list_rect.bottom()),
        );
        for area in [list_rect, detail_rect] {
            ui.painter().rect_filled(area, 0.0, c::SURFACE);
            ui.painter().rect_stroke(
                area,
                0.0,
                egui::Stroke::new(2.0, c::LINE),
                egui::StrokeKind::Inside,
            );
        }
        ui.scope_builder(UiBuilder::new().max_rect(list_rect.shrink(2.0)), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("older-list")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    if builds.is_empty() {
                        ui.add_space(20.0);
                        ui.vertical_centered(|ui| ui.label(theme::muted(t.older_none)));
                    }
                    for (year, list) in by_year(&builds) {
                        year_header(ui, &year);
                        for build in list {
                            let selected =
                                chosen.as_ref().map(|b| &b.version) == Some(&build.version);
                            if row(app, ui, build, selected) {
                                app.older_selected = Some(build.version.clone());
                            }
                        }
                    }
                });
        });
        if let Some(build) = chosen {
            ui.scope_builder(UiBuilder::new().max_rect(detail_rect.shrink(18.0)), |ui| {
                detail(app, ui, &build)
            });
        }
        ui.allocate_rect(list_rect.union(detail_rect), Sense::hover());
    });
}

fn year_header(ui: &mut Ui, year: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, c::INSET);
    ui.painter().text(
        pos2(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        year,
        theme::medium_font(12.0),
        c::MUTED,
    );
}

/// A version of the list: its name, the first sentence of its notes, and whether it is
/// installed or does not run. Whether it was clicked.
fn row(app: &mut App, ui: &mut Ui, build: &Build, selected: bool) -> bool {
    let t = app.t;
    let ctx = ui.ctx().clone();
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
    let label = version_label(&build.version);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    widgets::row_hover(ui, rect, &response, selected);
    let sentence = match app.notes_of(&ctx, build) {
        Some(Ok(notes)) => first_sentence(notes).unwrap_or_default(),
        _ => String::new(),
    };
    let state = if !available(build) {
        Some(t.older_unavailable)
    } else if app.installed.contains(&build.version) {
        Some(t.installed)
    } else {
        None
    };
    let painter = ui.painter().with_clip_rect(rect);
    let label_width = painter
        .text(
            pos2(rect.left() + 14.0, rect.center().y),
            Align2::LEFT_CENTER,
            &label,
            theme::medium_font(14.0),
            if selected { c::ACCENT } else { c::FG_STRONG },
        )
        .width();
    let state_width = state.map_or(0.0, |state| {
        painter
            .text(
                pos2(rect.right() - 14.0, rect.center().y),
                Align2::RIGHT_CENTER,
                state,
                theme::body_font(12.5),
                c::FAINT,
            )
            .width()
            + 12.0
    });
    let left = rect.left() + (14.0 + label_width + 14.0).max(80.0);
    let (galley, _) = widgets::fit(
        &painter,
        &sentence,
        theme::body_font(13.0),
        c::MUTED,
        (rect.right() - 14.0 - state_width - left).max(20.0),
    );
    painter.galley(
        pos2(left, rect.center().y - galley.size().y / 2.0),
        galley,
        c::MUTED,
    );
    ui.painter().rect_filled(
        Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.max),
        0.0,
        c::LINE_SOFT,
    );
    widgets::focus_ring(ui, rect, &response);
    response.clicked()
}

/// The detail of the version chosen: its notes' first sentence, its state, and Install or Play.
fn detail(app: &mut App, ui: &mut Ui, build: &Build) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    ui.spacing_mut().item_spacing.y = 8.0;
    ui.label(
        RichText::new(format!(
            "rustcraft {}",
            version_label(&build.version).trim_start_matches('v')
        ))
        .font(theme::display_font(22.0))
        .color(c::FG_STRONG),
    );
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(theme::faint(fill(t.older_released, &[&date_of(build)])));
        widgets::pill(ui, t.solo, Tone::Accent);
    });
    if let Some(Ok(notes)) = app.notes_of(&ctx, build) {
        if let Some(sentence) = first_sentence(notes) {
            ui.add(egui::Label::new(RichText::new(sentence).color(c::FG)).wrap());
        }
    }
    let launch = build.launch.clone();
    if let Some(patches) = launch
        .as_ref()
        .map(|l| &l.patches)
        .filter(|p| !p.is_empty())
    {
        ui.label(theme::faint(fill(t.older_patched, &[&patches.join(", ")])).size(12.5));
    }
    ui.label(theme::faint(t.older_signed).size(12.5));
    ui.add_space(6.0);
    if !available(build) {
        let reason = launch.and_then(|l| l.reason).unwrap_or_default();
        ui.label(theme::muted(format!("{} {reason}", t.older_unavailable)));
        return;
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        if build.file().is_none() && !app.installed.contains(&build.version) {
            ui.label(theme::muted(t.older_not_for_system));
        } else if app.installed.contains(&build.version) {
            let play = ui.add(Button::primary(t.play));
            super::snapshots::mark(ui.ctx(), "older-play", play.rect.center());
            if play.clicked() {
                app.older_open = false;
                app.play_older(&ctx, &build.version);
            }
        } else {
            let install = ui.add(Button::primary(t.install));
            super::snapshots::mark(ui.ctx(), "older-install", install.rect.center());
            if install.clicked() {
                app.older_open = false;
                app.install_older(&ctx, &build.version);
            }
        }
        if build.notes_url.is_some() && ui.add(Button::new(t.older_full_notes)).clicked() {
            app.older_open = false;
            app.open_notes(&build.version);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::{Channel, Launch};

    fn build(version: &str, built_at: &str, state: Option<LaunchState>) -> Build {
        serde_json::from_value::<Build>(serde_json::json!({
            "version": version,
            "channel": "older",
            "built_at": built_at,
        }))
        .map(|mut b| {
            b.launch = state.map(|state| Launch {
                binary: "bin/rustcraft".into(),
                game_folder: "cwd".into(),
                assets_folder: None,
                solo_only: true,
                state,
                reason: None,
                patches: Vec::new(),
            });
            b
        })
        .unwrap()
    }

    #[test]
    fn the_list_hides_what_does_not_run_unless_asked_and_groups_by_year_newest_first() {
        let builds = vec![
            build("0.11.0", "2026-10-18T00:00:00Z", Some(LaunchState::Ok)),
            build(
                "0.9.0",
                "2025-02-25T00:00:00Z",
                Some(LaunchState::Unavailable),
            ),
            build("0.7.0", "2024-11-25T00:00:00Z", None),
            build("0.6.0", "2024-11-18T00:00:00Z", Some(LaunchState::Ok)),
        ];
        let shown = listed(builds.clone(), false);
        assert!(shown.iter().all(available));
        assert!(shown.len() < builds.len());
        assert_eq!(listed(builds.clone(), true).len(), builds.len());

        let years = by_year(&builds);
        let names: Vec<&str> = years.iter().map(|(y, _)| y.as_str()).collect();
        let mut sorted = names.clone();
        sorted.sort_by(|a, b| b.cmp(a));
        sorted.dedup();
        assert_eq!(names, sorted, "each year once, the newest first");
        assert!(years
            .iter()
            .all(|(year, list)| list.iter().all(|b| year_of(b) == *year)));
        assert!(builds.iter().all(|b| b.channel == Channel::Older));
    }

    #[test]
    fn the_first_sentence_of_the_notes_stops_at_its_end() {
        let notes = Notes {
            introduction: "One thing. Then another.".into(),
            sections: Vec::new(),
        };
        let first = first_sentence(&notes).unwrap();
        assert!(notes.introduction.starts_with(&first));
        assert!(first.len() < notes.introduction.len());
        assert!(first_sentence(&Notes::default()).is_none());
    }

    #[test]
    fn the_band_of_a_version_before_the_network_says_it_never_had_one() {
        for t in [&crate::i18n::EN, &crate::i18n::FR, &crate::i18n::PT] {
            assert_eq!(banner(t, "0.7.0"), t.older_banner_before);
            assert_eq!(banner(t, "0.28.0"), t.older_banner_after);
            assert_ne!(t.older_banner_before, t.older_banner_after);
        }
    }
}
