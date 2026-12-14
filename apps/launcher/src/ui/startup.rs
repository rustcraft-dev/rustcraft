//! The update screen, in place of the window: at start, the launcher waits for the index a
//! moment; a newer launcher is downloaded, checked, put in place and started, and this one quits
//! once the new one shows its window. Nothing newer, the index late or out of reach: the window
//! at once. The same screen puts in place a launcher prepared while the last one ran.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use egui::{pos2, vec2, Align2, Rect, Sense, Ui};

use super::{
    assets,
    theme::{self, c},
    widgets, App, Job,
};
use crate::{
    i18n::fill,
    install::{Progress, Stage},
    selfupdate::{self, Handoff, Outcome, Prepared},
};

/// How long the start waits for the index before it opens the window without it.
pub const INDEX_WAIT: Duration = Duration::from_secs(3);

pub struct Startup {
    pub phase: Phase,
    since: Instant,
}

pub enum Phase {
    /// Waiting for the index.
    Checking,
    /// Downloading and checking `version`, or checking the one prepared, then putting it in
    /// place. No job in the review snapshots.
    Installing {
        version: String,
        progress: Arc<Progress>,
        job: Option<Job<Result<(), String>>>,
    },
    /// `version` is in place and starting; this launcher waits for its sign of life.
    Restarting {
        version: String,
        handoff: Option<Handoff>,
    },
}

impl Startup {
    pub fn new(phase: Phase) -> Self {
        Self {
            phase,
            since: Instant::now(),
        }
    }
}

/// At start: puts in place the launcher prepared last time, or waits for the index.
pub fn begin(app: &mut App, ctx: &egui::Context) {
    // Not in the review snapshots, nor in a launcher an old one just started
    if app.snapshots.is_some() || app.ready.is_some() || !app.updates_itself() {
        return;
    }
    match app.updater.prepared() {
        Some(prepared) => install_prepared(app, ctx, prepared),
        None => app.startup = Some(Startup::new(Phase::Checking)),
    }
}

/// The button of the side bar: puts in place the launcher prepared, and restarts on it.
pub fn restart(app: &mut App, ctx: &egui::Context) {
    match app.updater.prepared() {
        Some(prepared) => install_prepared(app, ctx, prepared),
        None => {
            app.prepared = None;
            app.error(app.t.update_failed);
        }
    }
}

fn install_prepared(app: &mut App, ctx: &egui::Context, prepared: Prepared) {
    let progress = Arc::new(Progress::default());
    progress.set(Stage::Verifying);
    let updater = app.updater.clone();
    let version = prepared.version.clone();
    app.startup = Some(Startup::new(Phase::Installing {
        version,
        progress,
        job: Some(Job::spawn(ctx, move || {
            updater.install(&prepared).map_err(|e| e.to_string())
        })),
    }));
}

/// Moves the screen on: each frame while it is open.
pub fn poll(app: &mut App, ctx: &egui::Context) {
    if app.snapshots.is_some() {
        return;
    }
    let Some(mut startup) = app.startup.take() else {
        return;
    };
    ctx.request_repaint_after(Duration::from_millis(100));
    let next = match startup.phase {
        Phase::Checking => {
            let read = app.index.is_some() || app.index_error.is_some();
            if !read && startup.since.elapsed() < INDEX_WAIT {
                Some(Phase::Checking)
            } else {
                // An index read from the cache says nothing of today's launcher: the window
                app.launcher_offered().cloned().map(|entry| {
                    let progress = Arc::new(Progress::default());
                    let (updater, shared) = (app.updater.clone(), progress.clone());
                    Phase::Installing {
                        version: entry.version.clone(),
                        progress,
                        job: Some(Job::spawn(ctx, move || {
                            let prepared = updater
                                .prepare(&entry, &shared)
                                .map_err(|e| e.to_string())?;
                            updater.install(&prepared).map_err(|e| e.to_string())
                        })),
                    }
                })
            }
        }
        Phase::Installing {
            version,
            progress,
            job: Some(job),
        } => match job.poll() {
            None => Some(Phase::Installing {
                version,
                progress,
                job: Some(job),
            }),
            Some(result) => {
                match result.map(|()| app.updater.start(&version, selfupdate::HANDOFF_WAIT)) {
                    Ok(Ok(handoff)) => Some(Phase::Restarting {
                        version,
                        handoff: Some(handoff),
                    }),
                    // Put in place, but it cannot be started: this one goes back
                    Ok(Err(e)) => {
                        let _ = app.updater.roll_back(&version);
                        failed(app, version, e.to_string());
                        None
                    }
                    // Nothing was replaced
                    Err(e) => {
                        failed(app, version, e);
                        None
                    }
                }
            }
        },
        Phase::Restarting {
            version,
            handoff: Some(mut handoff),
        } => match handoff.poll(Instant::now()) {
            Outcome::Waiting => Some(Phase::Restarting {
                version,
                handoff: Some(handoff),
            }),
            Outcome::Ready => {
                app.updater.settle();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                Some(Phase::Restarting {
                    version,
                    handoff: None,
                })
            }
            Outcome::Failed(reason) => {
                app.prepared = None;
                let text = fill(
                    app.t.update_rolled_back,
                    &[
                        &selfupdate::shown(&version),
                        &selfupdate::shown(&app.updater.current),
                    ],
                );
                match app.updater.roll_back(&version) {
                    Ok(()) => app.error(format!("{text} ({reason})")),
                    Err(e) => app.error(format!("{text}: {e}")),
                }
                None
            }
        },
        // The review snapshots' states, which never move
        phase => Some(phase),
    };
    if let Some(phase) = next {
        startup.phase = phase;
        app.startup = Some(startup);
    }
}

fn failed(app: &mut App, version: String, error: String) {
    app.prepared = None;
    app.update_failed.insert(version);
    app.error(format!("{}: {error}", app.t.update_failed));
}

/// The screen: the launcher's icon and title, what it does, and a bar.
pub fn screen(app: &App, ui: &mut Ui) {
    let Some(startup) = &app.startup else { return };
    let t = app.t;
    let full = ui.max_rect();
    let painter = ui.painter();
    painter.rect_filled(full, 0.0, c::BG);
    let center = full.center();

    let icon = Rect::from_center_size(pos2(center.x, center.y - 110.0), vec2(96.0, 96.0));
    ui.put(
        icon,
        egui::Image::from_bytes("bytes://icon.png", assets::ICON)
            .fit_to_exact_size(icon.size())
            .texture_options(egui::TextureOptions::NEAREST),
    );
    let title = Rect::from_center_size(pos2(center.x, center.y - 22.0), vec2(228.0, 37.0));
    ui.put(
        title,
        egui::Image::from_bytes("bytes://title.png", assets::TITLE)
            .fit_to_exact_size(title.size())
            .texture_options(egui::TextureOptions::NEAREST),
    );

    let (text, fraction) = match &startup.phase {
        Phase::Checking => (t.startup_checking.to_string(), None),
        Phase::Installing {
            version, progress, ..
        } => {
            let shown = selfupdate::shown(version);
            match progress.stage() {
                Stage::Downloading => (
                    fill(
                        t.startup_downloading,
                        &[&shown, &format!("{:.0}", progress.fraction() * 100.0)],
                    ),
                    Some(progress.fraction()),
                ),
                Stage::Waiting => (fill(t.startup_downloading, &[&shown, "0"]), Some(0.0)),
                _ => (fill(t.startup_verifying, &[&shown]), None),
            }
        }
        Phase::Restarting { version, .. } => (
            fill(t.startup_restarting, &[&selfupdate::shown(version)]),
            None,
        ),
    };
    let painter = ui.painter();
    painter.text(
        pos2(center.x, center.y + 34.0),
        Align2::CENTER_CENTER,
        text,
        theme::body_font(15.0),
        c::FG,
    );
    let bar = Rect::from_center_size(pos2(center.x, center.y + 70.0), vec2(340.0, 16.0));
    match fraction {
        Some(fraction) => widgets::progress(painter, bar, fraction),
        None => busy(painter, bar, startup.since.elapsed().as_secs_f32()),
    }
    painter.text(
        pos2(center.x, full.bottom() - 28.0),
        Align2::CENTER_CENTER,
        format!("{} {}", t.launcher, selfupdate::shown(&app.updater.current)),
        theme::body_font(12.0),
        c::FAINT,
    );
    // The window cannot be used meanwhile: a click goes nowhere
    ui.allocate_rect(full, Sense::click());
}

/// A bar for a wait of unknown length: a block that goes from side to side.
fn busy(painter: &egui::Painter, rect: Rect, seconds: f32) {
    widgets::progress(painter, rect, 0.0);
    let inner = rect.shrink(3.0);
    let width = inner.width() * 0.3;
    let phase = (seconds * 0.8).fract();
    let swing = if phase < 0.5 {
        phase * 2.0
    } else {
        2.0 - phase * 2.0
    };
    let left = inner.left() + (inner.width() - width) * swing;
    painter.rect_filled(
        Rect::from_min_size(pos2(left, inner.top()), vec2(width, inner.height())),
        0.0,
        c::ACCENT,
    );
}
