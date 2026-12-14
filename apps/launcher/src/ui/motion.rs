//! The launcher's motion: short, quiet transitions (hover, press, a tab's underline, a page or a
//! window that opens), all cut by the setting "Reduced animations". Each one asks egui for a
//! new frame only while it moves: at rest, nothing repaints.

use egui::{Color32, Context, Id};

/// A widget's colours on hover and press.
pub const HOVER: f32 = 0.14;
/// The orange square of a box that is ticked, with its bounce.
pub const MARK: f32 = 0.18;
/// The underline of the open tab, from one tab to the next.
pub const SLIDE: f32 = 0.18;
/// A page that opens, a window that opens over the page.
pub const PAGE: f32 = 0.15;
/// The shine that crosses the main button once when the pointer comes over it.
pub const SWEEP: f32 = 0.45;
/// How long the pointer rests on something before its tooltip shows.
pub const TOOLTIP_DELAY: f32 = 0.4;

/// The length of a transition of `base` seconds: none with reduced animations.
pub fn duration(base: f32, reduced: bool) -> f32 {
    if reduced {
        0.0
    } else {
        base
    }
}

fn reduced_id() -> Id {
    Id::unique("launcher-reduced-motion")
}

/// Applies the setting, each frame: the launcher's transitions and egui's own (the fade of a
/// window, a scroll) follow it.
pub fn set_reduced(ctx: &Context, reduced: bool) {
    if ctx.data(|d| d.get_temp::<bool>(reduced_id())) == Some(reduced) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(reduced_id(), reduced));
    ctx.all_styles_mut(|style| {
        style.animation_time = duration(PAGE, reduced);
        style.interaction.tooltip_delay = TOOLTIP_DELAY;
        style.interaction.show_tooltips_only_when_still = false;
    });
}

pub fn reduced(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(reduced_id()))
        .unwrap_or(false)
}

/// The length of a transition of `base` seconds under the setting.
pub fn time(ctx: &Context, base: f32) -> f32 {
    duration(base, reduced(ctx))
}

/// 0 when `on` is false, 1 when it is true, in between for `base` seconds after it turns, with
/// a quick start and a soft end.
pub fn toggle(ctx: &Context, id: Id, on: bool, base: f32) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, on, time(ctx, base), egui::emath::easing::cubic_out)
}

/// How far a widget is towards its hovered look.
pub fn hover(ctx: &Context, id: Id, hovered: bool) -> f32 {
    toggle(ctx, id.with("hover"), hovered, HOVER)
}

/// As `toggle`, over `MARK`, with a small overshoot on the way in: a ticked box's square.
pub fn bounce(ctx: &Context, id: Id, on: bool) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, on, time(ctx, MARK), egui::emath::easing::back_out)
}

/// `target`, reached in `base` seconds from the value it had: a tab's underline that slides.
pub fn value(ctx: &Context, id: Id, target: f32, base: f32) -> f32 {
    ctx.animate_value_with_time(id, target, time(ctx, base))
}

/// From 0 to 1 in `base` seconds after `key` changed (eased), 1 before any change: a page that
/// fades in when another one opens.
pub fn since_change(ctx: &Context, id: Id, key: u64, base: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let start = ctx.data_mut(|d| {
        let entry = d.get_temp_mut_or_insert_with(id, || (key, f64::NEG_INFINITY));
        if entry.0 != key {
            *entry = (key, now);
        }
        entry.1
    });
    progress(ctx, now - start, base)
}

/// From 0 to 1 in `base` seconds after `id` started to be shown (eased): a window that opens.
/// Something not drawn for a frame starts again when it comes back.
pub fn since_shown(ctx: &Context, id: Id, base: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let pass = ctx.cumulative_pass_nr();
    let start = ctx.data_mut(|d| {
        let entry = d.get_temp_mut_or_insert_with(id, || (pass, now));
        if entry.0 + 1 < pass {
            entry.1 = now;
        }
        entry.0 = pass;
        entry.1
    });
    progress(ctx, now - start, base)
}

/// Since `start` began, how far a transition of `base` seconds is: a new frame is asked for
/// until it ends.
fn progress(ctx: &Context, elapsed: f64, base: f32) -> f32 {
    let length = time(ctx, base);
    if length <= 0.0 || elapsed >= length as f64 {
        return 1.0;
    }
    ctx.request_repaint();
    egui::emath::easing::cubic_out((elapsed as f32 / length).clamp(0.0, 1.0))
}

/// How far the shine of the main button `id` has crossed it: from when the pointer came over it,
/// once. `None` when there is none to draw.
pub fn sweep(ctx: &Context, id: Id, hovered: bool) -> Option<f32> {
    let id = id.with("sweep");
    if !hovered || reduced(ctx) {
        ctx.data_mut(|d| d.remove::<f64>(id));
        return None;
    }
    let now = ctx.input(|i| i.time);
    let start = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || now));
    let t = ((now - start) / SWEEP as f64) as f32;
    if t >= 1.0 {
        return None;
    }
    ctx.request_repaint();
    Some(t.max(0.0))
}

/// One breath of a shape that waits for what loads.
pub const PULSE: f32 = 1.2;
/// One turn of the wheel of a request on its way.
pub const SPIN: f32 = 0.8;

/// The seconds since start, for what moves while something loads, and a new frame asked for
/// the next step. `None` with reduced animations: it then stands still, and asks for nothing.
/// Only drawn while waiting: at rest, nothing repaints.
fn waiting_clock(ctx: &Context) -> Option<f64> {
    if reduced(ctx) {
        return None;
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(33));
    Some(ctx.input(|i| i.time))
}

/// From 0 to 1 and back, over `PULSE` seconds: the grey shapes in place of what loads. Half
/// way with reduced animations.
pub fn pulse(ctx: &Context) -> f32 {
    match waiting_clock(ctx) {
        Some(now) => {
            let phase = (now / PULSE as f64).fract() as f32;
            0.5 - 0.5 * (phase * std::f32::consts::TAU).cos()
        }
        None => 0.5,
    }
}

/// Which of `steps` the wheel of a request on its way shows: it turns a step at a time.
pub fn spin(ctx: &Context, steps: usize) -> usize {
    match waiting_clock(ctx) {
        Some(now) => ((now / SPIN as f64).fract() * steps as f64) as usize % steps.max(1),
        None => 0,
    }
}

/// The colour `t` of the way from `a` to `b`.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Runs `frames` frames of `ctx`, `dt` seconds apart from `start`, and says whether the last
    /// one asked for another.
    pub fn frames(
        ctx: &Context,
        start: f64,
        frames: usize,
        dt: f64,
        mut each: impl FnMut(&mut egui::Ui),
    ) -> bool {
        let mut repaint = false;
        for n in 0..frames {
            let input = egui::RawInput {
                time: Some(start + n as f64 * dt),
                predicted_dt: dt as f32,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1120.0, 700.0),
                )),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, &mut each);
            // No painter here to take the font atlas
            output.textures_delta.clear();
            repaint = output
                .viewport_output
                .values()
                .any(|v| v.repaint_delay < std::time::Duration::from_secs(1));
        }
        repaint
    }

    #[test]
    fn reduced_animations_have_no_length() {
        for base in [HOVER, MARK, SLIDE, PAGE, SWEEP] {
            assert!(duration(base, false) > 0.0);
            assert_eq!(duration(base, true), 0.0);
        }
    }

    #[test]
    fn a_hover_reaches_its_end_and_then_asks_for_no_frame() {
        let ctx = Context::default();
        let id = Id::unique("button");
        let mut seen = Vec::new();
        // At rest first, then hovered for a second, frame after frame
        frames(&ctx, 0.0, 2, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            hover(ctx, id, false);
        });
        let repaint = frames(&ctx, 2.0 / 60.0, 60, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            seen.push(hover(ctx, id, true));
        });
        assert!(
            seen.iter().any(|t| *t > 0.0 && *t < 1.0),
            "it passes in between"
        );
        assert!(seen.windows(2).all(|w| w[1] >= w[0]), "it never goes back");
        assert_eq!(*seen.last().unwrap(), 1.0);
        assert!(!repaint, "at rest, nothing repaints");
    }

    #[test]
    fn with_reduced_animations_a_hover_jumps_to_its_end() {
        let ctx = Context::default();
        set_reduced(&ctx, true);
        let id = Id::unique("button");
        frames(&ctx, 0.0, 2, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            hover(ctx, id, false);
        });
        let mut first = None;
        let repaint = frames(&ctx, 1.0, 1, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            first = Some(hover(ctx, id, true));
        });
        assert_eq!(first, Some(1.0));
        assert!(!repaint);
        let mut faded = None;
        frames(&ctx, 2.0, 1, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            faded = Some(since_change(ctx, Id::unique("page"), 7, PAGE));
            assert!(sweep(ctx, Id::unique("play"), true).is_none());
        });
        assert_eq!(faded, Some(1.0));
    }

    #[test]
    fn a_page_fades_in_after_a_change_only() {
        let ctx = Context::default();
        let id = Id::unique("page");
        let mut seen = Vec::new();
        frames(&ctx, 0.0, 3, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            seen.push(since_change(ctx, id, 1, PAGE));
        });
        assert!(
            seen.iter().all(|t| *t == 1.0),
            "the first page shows at once"
        );
        seen.clear();
        let repaint = frames(&ctx, 1.0, 30, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            seen.push(since_change(ctx, id, 2, PAGE));
        });
        assert!(seen[0] < 1.0);
        assert_eq!(*seen.last().unwrap(), 1.0);
        assert!(!repaint);
    }

    #[test]
    fn a_window_opens_again_after_it_was_closed() {
        let ctx = Context::default();
        let id = Id::unique("modal");
        let mut seen = Vec::new();
        frames(&ctx, 0.0, 30, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            seen.push(since_shown(ctx, id, PAGE));
        });
        assert!(seen[0] < 1.0);
        assert_eq!(*seen.last().unwrap(), 1.0);
        // A frame without it, then it is back: it opens again
        frames(&ctx, 1.0, 1, 1.0 / 60.0, |_| {});
        let mut again = None;
        frames(&ctx, 2.0, 1, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            again = Some(since_shown(ctx, id, PAGE));
        });
        assert!(again.unwrap() < 1.0);
    }

    #[test]
    fn what_waits_moves_only_while_drawn_and_stands_still_when_reduced() {
        let ctx = Context::default();
        let mut seen = Vec::new();
        let repaint = frames(&ctx, 0.0, 40, 1.0 / 30.0, |ui| {
            seen.push((pulse(ui.ctx()), spin(ui.ctx(), 8)));
        });
        assert!(repaint, "a shape that loads keeps moving");
        assert!(seen.iter().any(|(p, _)| *p > 0.8) && seen.iter().any(|(p, _)| *p < 0.2));
        assert!(
            seen.iter()
                .map(|(_, s)| s)
                .collect::<std::collections::HashSet<_>>()
                .len()
                > 1
        );
        // Gone, it asks for nothing more
        assert!(!frames(&ctx, 2.0, 2, 1.0 / 30.0, |_| {}));
        set_reduced(&ctx, true);
        let mut still = Vec::new();
        let repaint = frames(&ctx, 3.0, 10, 1.0 / 30.0, |ui| {
            still.push((pulse(ui.ctx()), spin(ui.ctx(), 8)));
        });
        assert!(!repaint);
        assert!(still.windows(2).all(|w| w[0] == w[1]));
    }

    #[test]
    fn the_shine_crosses_once() {
        let ctx = Context::default();
        let id = Id::unique("play");
        let mut seen = Vec::new();
        let repaint = frames(&ctx, 0.0, 60, 1.0 / 60.0, |ui| {
            let ctx = ui.ctx();
            seen.push(sweep(ctx, id, true));
        });
        assert!(seen.iter().any(Option::is_some));
        assert!(seen.last().unwrap().is_none(), "it does not come back");
        assert!(!repaint);
    }
}
