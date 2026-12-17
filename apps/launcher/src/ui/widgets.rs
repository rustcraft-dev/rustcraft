//! The controls of the web admin, painted by hand: its bevelled button (a 2 px border, a dark
//! edge at the bottom and a light one at the top, swapped when pressed), its state pills, its
//! tabs, its boxes to tick, and the pixel icons of the installations. Nothing has a rounded
//! corner.

use egui::{
    pos2, vec2, Color32, FontId, Painter, Rect, Response, RichText, Role, Sense, Stroke,
    StrokeKind, Ui, Widget, WidgetInfo,
};

use super::{
    motion,
    theme::{self, c},
};
use crate::config::BlockIcon;

/// The fill, border and edges of a bevelled box. `pressed` swaps the edges, as the admin's
/// `:active`.
#[allow(clippy::too_many_arguments)]
pub fn bevel(
    painter: &Painter,
    rect: Rect,
    fill: Color32,
    border: Color32,
    hi: Option<Color32>,
    lo: Option<Color32>,
    pressed: bool,
) {
    painter.rect_filled(rect, 0.0, fill);
    let inner = rect.shrink(2.0);
    let (top, bottom) = if pressed { (3.0, 1.0) } else { (2.0, 3.0) };
    let (top_color, bottom_color) = if pressed { (lo, hi) } else { (hi, lo) };
    if let Some(color) = top_color {
        painter.rect_filled(
            Rect::from_min_size(inner.min, vec2(inner.width(), top)),
            0.0,
            color,
        );
    }
    if let Some(color) = bottom_color {
        painter.rect_filled(
            Rect::from_min_max(pos2(inner.left(), inner.bottom() - bottom), inner.max),
            0.0,
            color,
        );
    }
    painter.rect_stroke(rect, 0.0, Stroke::new(2.0, border), StrokeKind::Inside);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Plain,
    /// The main action, in the ember colour.
    Primary,
    /// An action that removes something.
    Danger,
}

/// The admin's button.
pub struct Button {
    text: String,
    font: FontId,
    variant: Variant,
    min_size: egui::Vec2,
    padding: f32,
    selected: bool,
    hint: Option<String>,
    busy: bool,
}

impl Button {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            font: theme::display_font(14.0),
            variant: Variant::Plain,
            min_size: vec2(0.0, 36.0),
            padding: 12.0,
            selected: false,
            hint: None,
            busy: false,
        }
    }
    pub fn primary(text: impl Into<String>) -> Self {
        Self::new(text).variant(Variant::Primary)
    }
    pub fn danger(text: impl Into<String>) -> Self {
        Self::new(text).variant(Variant::Danger)
    }
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }
    pub fn small(mut self) -> Self {
        self.font = theme::display_font(13.0);
        self.min_size.y = 32.0;
        self.padding = 10.0;
        self
    }
    pub fn font(mut self, font: FontId) -> Self {
        self.font = font;
        self
    }
    pub fn min_size(mut self, size: egui::Vec2) -> Self {
        self.min_size = size;
        self
    }
    /// Drawn pressed in: the chosen one of a group.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// A request on its way: a wheel turns before its text.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
    /// What the pointer shows over it, and what a screen reader says: an icon button's name.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let enabled = ui.is_enabled();
        let galley = ui
            .painter()
            .layout_no_wrap(self.text.clone(), self.font.clone(), c::FG);
        let wheel = if self.busy { SPINNER + 8.0 } else { 0.0 };
        let size = vec2(
            galley.size().x + wheel + 2.0 * self.padding,
            galley.size().y + 8.0,
        )
        .max(self.min_size);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let name = self.hint.clone().unwrap_or_else(|| self.text.clone());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, &name));
        if ui.is_rect_visible(rect) {
            let look = button_face(ui, rect, &response, self.variant, self.selected);
            let center = rect.center() + look.offset + vec2(wheel / 2.0, 0.0);
            let at = center - galley.size() / 2.0 - vec2(0.0, 0.5);
            if self.busy {
                spinner(ui, pos2(at.x - wheel + SPINNER / 2.0, center.y), look.ink);
            }
            ui.painter()
                .galley_with_override_text_color(at.round(), galley, look.ink);
        }
        match self.hint {
            Some(hint) => tip(response, &hint),
            None => response,
        }
    }
}

/// How a button looks this frame: where its content goes (it rises on hover and sinks when
/// pressed) and the colour of its text.
pub struct Look {
    pub offset: egui::Vec2,
    pub ink: Color32,
}

/// The face of a button over `rect`, for `response`: its ground, border, bevel and text colour
/// moving to their hovered look, the button rising a pixel on hover and sinking when pressed
/// (its bevel swapped), the ember halo and the shine of the main button. Every pressable
/// surface of the launcher draws itself with this; the caller paints its content at
/// `Look::offset`.
pub fn button_face(
    ui: &Ui,
    rect: Rect,
    response: &Response,
    variant: Variant,
    selected: bool,
) -> Look {
    let enabled = ui.is_enabled() && response.sense.senses_click();
    let painter = ui.painter();
    let ctx = ui.ctx();
    let hovered = response.hovered() && enabled && !selected;
    let t = motion::hover(ctx, response.id, hovered);
    let pressed = (response.is_pointer_button_down_on() && enabled) || selected;
    if !enabled {
        bevel(painter, rect, c::SURFACE_2, c::LINE, None, None, false);
        return Look {
            offset: egui::Vec2::ZERO,
            ink: c::MUTED,
        };
    }
    // Up a pixel under the pointer, down one when pressed
    let rise = if pressed { -1.0 } else { t };
    let face = rect.translate(vec2(0.0, -rise.max(0.0)));
    if rise > 0.0 {
        // The room it left under it: its shadow
        painter.rect_filled(
            Rect::from_min_max(pos2(rect.left(), face.bottom()), rect.max),
            0.0,
            Color32::from_black_alpha((140.0 * t) as u8),
        );
    }
    let mix = motion::mix;
    let (fill, border, hi, lo, ink) = match variant {
        Variant::Plain => (
            if selected {
                c::SURFACE_2_HOVER
            } else {
                mix(c::SURFACE_2, c::SURFACE_2_HOVER, t)
            },
            if selected {
                c::ACCENT_EDGE
            } else {
                mix(c::LINE_STRONG, c::LINE_HOVER, t)
            },
            Some(mix(c::BEVEL_HI, c::LINE, t)),
            Some(c::BEVEL_LO),
            if selected {
                c::FG_STRONG
            } else {
                mix(c::FG, c::FG_STRONG, t)
            },
        ),
        Variant::Primary => {
            if t > 0.0 {
                // The ember's glow around it
                painter.add(
                    egui::epaint::Shadow {
                        offset: [0, 0],
                        blur: 18,
                        spread: 1,
                        color: theme::alpha(c::ACCENT, 0.45 * t),
                    }
                    .as_shape(face, 0.0),
                );
            }
            (
                mix(c::ACCENT, c::ACCENT_HOVER, t),
                c::ACCENT_EDGE,
                Some(c::ACCENT_HI),
                Some(c::ACCENT_EDGE),
                c::ACCENT_FG,
            )
        }
        Variant::Danger => (
            mix(c::DANGER_BG, c::DANGER_HOVER, t),
            mix(c::DANGER_LINE, c::DANGER_LINE_HOVER, t),
            None,
            Some(c::DANGER_LO),
            mix(c::DANGER, c::DANGER_STRONG, t),
        ),
    };
    bevel(painter, face, fill, border, hi, lo, pressed);
    if variant == Variant::Primary {
        if let Some(t) = motion::sweep(ctx, response.id, hovered) {
            shine(painter, face, t);
        }
    }
    if response.has_focus() {
        painter.rect_stroke(
            face.expand(2.0),
            0.0,
            Stroke::new(2.0, c::FOCUS),
            StrokeKind::Outside,
        );
    }
    Look {
        offset: vec2(0.0, -rise),
        ink,
    }
}

/// A slanted band of light `t` of the way across `rect`, brightest in the middle of its run.
fn shine(painter: &Painter, rect: Rect, t: f32) {
    let inner = rect.shrink(2.0);
    let width = (inner.height() * 0.6).max(14.0);
    let slant = inner.height() * 0.5;
    let x = inner.left() - width + (inner.width() + width + slant) * t;
    let strength = (t * std::f32::consts::PI).sin() * 0.35;
    let color = theme::alpha(c::FG_STRONG, strength);
    painter
        .with_clip_rect(inner.intersect(painter.clip_rect()))
        .add(egui::Shape::convex_polygon(
            vec![
                pos2(x, inner.top()),
                pos2(x + width, inner.top()),
                pos2(x + width - slant, inner.bottom()),
                pos2(x - slant, inner.bottom()),
            ],
            color,
            Stroke::NONE,
        ));
}

/// The hand over what a click does, everywhere at once: run after the frame is drawn. A widget
/// that also drags (a scroll, a window's backdrop) or covers the whole window (a screen that
/// swallows clicks) keeps the arrow, and a field keeps the text cursor egui gives it.
pub fn pointing_cursor(ctx: &egui::Context) {
    if ctx.output(|o| o.cursor_icon) != egui::CursorIcon::Default {
        return;
    }
    let window = ctx.content_rect();
    let hovered = ctx.interaction_snapshot(|s| s.hovered.clone());
    let clickable = hovered.into_iter().any(|id| {
        ctx.read_response(id).is_some_and(|r| {
            r.sense.senses_click()
                && !r.sense.senses_drag()
                && r.enabled()
                && !r.rect.contains_rect(window)
        })
    });
    if clickable {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

/// The launcher's tooltip on `response`: a bevelled box after a short rest of the pointer.
pub fn tip(response: Response, text: &str) -> Response {
    response.on_hover_ui(|ui| tip_body(ui, text))
}

/// The same, over a widget that is disabled: why it is.
pub fn tip_disabled(response: Response, text: &str) -> Response {
    response.on_disabled_hover_ui(|ui| tip_body(ui, text))
}

fn tip_body(ui: &mut Ui, text: &str) {
    ui.set_max_width(320.0);
    ui.label(
        RichText::new(text)
            .font(theme::body_font(13.0))
            .color(c::FG),
    );
    // The bevel of the box, inside its border (the margin of a popup is the menu's)
    let margin = ui.spacing().menu_margin.left as f32;
    let frame = ui.min_rect().expand(margin);
    let painter = ui.painter();
    painter.rect_filled(
        Rect::from_min_size(frame.min, vec2(frame.width(), 2.0)),
        0.0,
        c::BEVEL_HI,
    );
    painter.rect_filled(
        Rect::from_min_max(pos2(frame.left(), frame.bottom() - 2.0), frame.max),
        0.0,
        c::BEVEL_LO,
    );
}

/// `text` on one line, cut with "…" when wider than `width`: the galley, and whether it was cut
/// (then the caller shows the whole text with `tip`).
pub fn fit(
    painter: &Painter,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> (std::sync::Arc<egui::Galley>, bool) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    let galley = painter.layout_job(job);
    let cut = galley.elided;
    (galley, cut)
}

/// Paints `text` at `pos` within `width`, cut with "…" when it does not fit; then `response`
/// shows it whole on hover.
pub fn fitted_text(
    painter: &Painter,
    response: Response,
    pos: egui::Pos2,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
) -> Response {
    let (galley, cut) = fit(painter, text, font, color, width);
    painter.galley(pos, galley, color);
    if cut {
        tip(response, text)
    } else {
        response
    }
}

/// A state, as the admin's badges: a ground, a text and a square dot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Ok,
    /// The nightlies.
    Mode,
    /// What stands out most: the role of an admin.
    Accent,
}

impl Tone {
    pub fn colors(self) -> (Color32, Color32, Color32) {
        match self {
            Tone::Ok => (c::OK_BG, c::OK, c::OK_DOT),
            Tone::Mode => (c::MODE_BG, c::MODE, c::MODE),
            Tone::Accent => (c::WARN_BG, c::ACCENT_HI, c::ACCENT),
        }
    }
}

pub fn pill(ui: &mut Ui, text: &str, tone: Tone) -> Response {
    let size = pill_size(ui.painter(), text);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    paint_pill(ui.painter(), rect.min, text, tone);
    response
}

fn pill_size(painter: &Painter, text: &str) -> egui::Vec2 {
    let galley = painter.layout_no_wrap(text.to_string(), theme::medium_font(12.0), c::FG);
    vec2(galley.size().x + 8.0 + 7.0 + 6.0 + 8.0, 20.0)
}

/// A pill painted at `at` (its top left), outside a layout.
pub fn paint_pill(painter: &Painter, at: egui::Pos2, text: &str, tone: Tone) {
    let (ground, ink, dot) = tone.colors();
    let galley = painter.layout_no_wrap(text.to_string(), theme::medium_font(12.0), ink);
    let rect = Rect::from_min_size(at, pill_size(painter, text));
    painter.rect_filled(rect, 0.0, ground);
    painter.rect_filled(
        Rect::from_min_size(
            pos2(rect.left() + 8.0, rect.center().y - 3.5),
            vec2(7.0, 7.0),
        ),
        0.0,
        dot,
    );
    painter.galley(
        pos2(rect.left() + 21.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
}

/// A tab of the game's header: its name, underlined in the accent colour when it is open. The
/// underline slides from the tab that was open to this one (the tabs of a row share it).
pub fn tab(ui: &mut Ui, text: &str, active: bool) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), theme::display_font(16.0), c::FG_2);
    let size = vec2(galley.size().x + 4.0, ui.available_height());
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, active, text));
    let ctx = ui.ctx().clone();
    let hover = motion::hover(&ctx, response.id, response.hovered() && !active);
    let lit = motion::toggle(&ctx, response.id.with("open"), active, motion::SLIDE);
    let painter = ui.painter();
    let ink = motion::mix(c::FG_2, c::FG_STRONG, lit.max(hover));
    painter.galley_with_override_text_color(
        pos2(rect.left() + 2.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    let line = |left: f32, right: f32, color| {
        painter.rect_filled(
            Rect::from_min_max(pos2(left, rect.bottom() - 3.0), pos2(right, rect.bottom())),
            0.0,
            color,
        );
    };
    if hover > 0.0 {
        line(rect.left(), rect.right(), theme::alpha(c::LINE, hover));
    }
    focus_ring(ui, rect, &response);
    if active {
        let row = ui.scope_id().with("tab-underline");
        let left = motion::value(&ctx, row.with(0), rect.left(), motion::SLIDE);
        let right = motion::value(&ctx, row.with(1), rect.right(), motion::SLIDE);
        line(left, right, c::ACCENT);
    }
    response
}

/// A box to tick.
pub fn check(ui: &mut Ui, on: &mut bool, text: &str) -> Response {
    let mut response = mark(ui, *on, text, Role::CheckBox);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response
}

/// One choice among several.
pub fn radio(ui: &mut Ui, chosen: bool, text: &str) -> Response {
    mark(ui, chosen, text, Role::RadioButton)
}

/// The box and its text: the whole row answers the pointer, its border lights up, and the
/// orange square comes in with a small bounce.
fn mark(ui: &mut Ui, chosen: bool, text: &str, role: Role) -> Response {
    let galley = ui.painter().layout(
        text.to_string(),
        theme::body_font(14.0),
        c::FG,
        (ui.available_width() - 26.0).max(60.0),
    );
    let size = vec2(26.0 + galley.size().x, galley.size().y.max(18.0));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(role, ui.is_enabled(), chosen, text));
    if ui.is_rect_visible(rect) {
        let ctx = ui.ctx().clone();
        let hover = motion::hover(&ctx, response.id, response.hovered());
        let grown = motion::bounce(&ctx, response.id.with("mark"), chosen);
        let painter = ui.painter();
        let square = Rect::from_min_size(
            pos2(
                rect.left(),
                rect.top() + (galley.size().y.min(18.0) - 18.0) / 2.0 + 1.0,
            ),
            vec2(18.0, 18.0),
        );
        let border = motion::mix(c::LINE_STRONG, c::ACCENT_EDGE, hover);
        painter.rect_filled(square, 0.0, c::INSET);
        painter.rect_stroke(square, 0.0, Stroke::new(2.0, border), StrokeKind::Inside);
        if grown > 0.01 {
            let side = 8.0 * grown;
            painter.rect_filled(
                Rect::from_center_size(square.center(), vec2(side, side)),
                0.0,
                c::ACCENT,
            );
        }
        if response.has_focus() {
            painter.rect_stroke(
                square.expand(2.0),
                0.0,
                Stroke::new(2.0, c::FOCUS),
                StrokeKind::Outside,
            );
        }
        painter.galley_with_override_text_color(
            pos2(rect.left() + 26.0, rect.top()),
            galley,
            motion::mix(c::FG, c::FG_STRONG, hover),
        );
    }
    response
}

/// A field to type in, sunken on the inset ground.
pub fn field(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> Response {
    ui.add(
        sunken(egui::TextEdit::singleline(text).hint_text(RichText::new(hint).color(c::FAINT)))
            .desired_width(width),
    )
}

/// The look of every field of the launcher on `edit`: sunken on the inset ground, its text clear
/// of its border.
pub fn sunken(edit: egui::TextEdit<'_>) -> egui::TextEdit<'_> {
    edit.margin(egui::Margin::symmetric(12, 8))
        .background_color(c::INSET)
}

/// A field of a form: `field`, with a password hidden unless `shown`, and a red border when it
/// is wrong.
pub fn form_field(
    ui: &mut Ui,
    text: &mut String,
    password: Option<bool>,
    wrong: bool,
    width: f32,
) -> Response {
    let edit = sunken(egui::TextEdit::singleline(text))
        .password(password == Some(false))
        .desired_width(width);
    let response = ui.add(edit);
    if wrong {
        ui.painter().rect_stroke(
            response.rect,
            0.0,
            Stroke::new(2.0, c::DANGER_LINE),
            StrokeKind::Outside,
        );
    }
    response
}

/// The width of a wheel of a request on its way.
pub const SPINNER: f32 = 14.0;

/// A wheel of eight squares around `center`, the lit one turning, while a request is on its
/// way.
pub fn spinner(ui: &Ui, center: egui::Pos2, color: Color32) {
    let lit = motion::spin(ui.ctx(), 8);
    let painter = ui.painter();
    for n in 0..8 {
        let angle = n as f32 / 8.0 * std::f32::consts::TAU;
        let at = center + vec2(angle.sin(), -angle.cos()) * (SPINNER / 2.0 - 2.0);
        // The squares behind the lit one fade
        let age = (lit + 8 - n) % 8;
        let strength = 1.0 - age as f32 / 8.0;
        painter.rect_filled(
            Rect::from_center_size(at.round(), vec2(3.0, 3.0)),
            0.0,
            theme::alpha(color, 0.15 + 0.85 * strength),
        );
    }
}

/// A grey shape that breathes in place of what loads.
pub fn skeleton(ui: &Ui, rect: Rect) {
    let t = motion::pulse(ui.ctx());
    ui.painter()
        .rect_filled(rect, 0.0, motion::mix(c::SURFACE_2, c::SURFACE_2_HOVER, t));
}

/// Lines of grey shapes in place of a text that loads: `lines` of them, the last shorter.
pub fn skeleton_lines(ui: &mut Ui, lines: usize, height: f32) {
    let width = ui.available_width();
    for n in 0..lines {
        let share = if n + 1 == lines && lines > 1 {
            0.6
        } else {
            1.0
        };
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        skeleton(
            ui,
            Rect::from_min_size(rect.min, vec2(width * share, height)),
        );
    }
}

/// The ring of what the keyboard is on (Tab): drawn around `rect` while `response` has the
/// focus.
pub fn focus_ring(ui: &Ui, rect: Rect, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            0.0,
            Stroke::new(2.0, c::FOCUS),
            StrokeKind::Outside,
        );
    }
}

/// A link: its text in the link colour, underlined under the pointer, the hand over it, and
/// the ring of the keyboard.
pub fn link(ui: &mut Ui, text: &str, size: f32) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), theme::body_font(size), c::LINK);
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Link, ui.is_enabled(), text));
    let hover = motion::hover(ui.ctx(), response.id, response.hovered());
    let ink = motion::mix(c::LINK, c::FG_STRONG, hover * 0.4);
    let painter = ui.painter();
    painter.galley_with_override_text_color(rect.min, galley, ink);
    if hover > 0.0 {
        painter.rect_filled(
            Rect::from_min_max(pos2(rect.left(), rect.bottom() - 1.0), rect.max),
            0.0,
            theme::alpha(ink, hover),
        );
    }
    focus_ring(ui, rect, &response);
    response
}

/// A date said relatively ("2 h ago", "yesterday"), the full date and time under the pointer.
pub fn when(ui: &mut Ui, t: &crate::i18n::Texts, at: u64, text: RichText) -> Response {
    let response = ui.add(egui::Label::new(text).sense(Sense::hover()));
    tip(response, &crate::i18n::full_date(t, at))
}

/// The small square that marks what is new, as the dots of the admin, in the ember colour.
pub fn new_mark(painter: &Painter, center: egui::Pos2) {
    // a plain square of the accent, 7 points, as in the mockup of Braise
    painter.rect_filled(
        Rect::from_center_size(center, vec2(7.0, 7.0)),
        0.0,
        c::ACCENT,
    );
}

/// The label over a field of a form.
pub fn label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::medium_font(13.0))
            .color(c::FG),
    );
}

/// A row of a menu: its text, at full width; in the danger colour for what removes.
pub fn menu_item(ui: &mut Ui, text: &str, danger: bool) -> Response {
    let width = ui.available_width().max(180.0);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, text));
    let t = row_hover(ui, rect, &response, false);
    focus_ring(ui, rect, &response);
    let ink = if danger {
        motion::mix(c::DANGER, c::DANGER_STRONG, t)
    } else {
        motion::mix(c::FG, c::FG_STRONG, t)
    };
    ui.painter().text(
        pos2(rect.left() + 10.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        theme::body_font(14.0),
        ink,
    );
    response
}

/// The ground of a row of a list or a menu under the pointer, fading in and out; `chosen` keeps
/// it lit. Returns how far it is hovered, for the row's text.
pub fn row_hover(ui: &Ui, rect: Rect, response: &Response, chosen: bool) -> f32 {
    let t = motion::hover(ui.ctx(), response.id, response.hovered());
    let lit = if chosen { 1.0 } else { t };
    if lit > 0.0 {
        ui.painter()
            .rect_filled(rect, 0.0, theme::alpha(c::SURFACE_2_HOVER, lit));
    }
    t
}

/// The frame of a menu or a dropdown.
pub fn menu_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(c::SURFACE)
        .stroke(Stroke::new(2.0, c::LINE))
        .inner_margin(4)
        .shadow(egui::epaint::Shadow {
            offset: [0, 6],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(150),
        })
}

/// A menu that opens: it grows from the edge it hangs from and slides in a little, then stays
/// still. Call on what `Popup::show` returned; `upward` when it opens above its button.
pub fn opening<R>(
    ctx: &egui::Context,
    shown: Option<egui::InnerResponse<R>>,
    upward: bool,
) -> Option<egui::InnerResponse<R>> {
    if let Some(inner) = &shown {
        let layer = inner.response.layer_id;
        let t = motion::since_shown(ctx, layer.id.with("opening"), motion::HOVER);
        let rect = inner.response.rect;
        let (pivot, from) = if upward {
            (rect.center_bottom(), 8.0)
        } else {
            (rect.center_top(), -6.0)
        };
        let scale = 0.95 + 0.05 * t;
        let shift = vec2(0.0, from * (1.0 - t));
        ctx.set_transform_layer(
            layer,
            egui::emath::TSTransform::new(pivot.to_vec2() * (1.0 - scale) + shift, scale),
        );
    }
    shown
}

/// A text on one line within the width left, cut with "…" when it does not fit and then shown
/// whole in the launcher's tooltip (egui's `Label::truncate` shows its own).
pub fn fitted_label(ui: &mut Ui, text: &str, font: FontId, color: Color32) -> Response {
    let (galley, cut) = fit(ui.painter(), text, font, color, ui.available_width());
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().galley(rect.min, galley, color);
    if cut {
        tip(response, text)
    } else {
        response
    }
}

/// A row that shows or hides more of a form: a chevron that turns, and its text in the link
/// colour, lit under the pointer.
pub fn disclosure(ui: &mut Ui, open: &mut bool, text: &str) -> Response {
    let font = theme::medium_font(13.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, c::LINK);
    let size = vec2(18.0 + galley.size().x + 4.0, galley.size().y.max(22.0));
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), *open, text));
    if response.clicked() {
        *open = !*open;
        response.mark_changed();
    }
    let ctx = ui.ctx().clone();
    let hover = motion::hover(&ctx, response.id, response.hovered());
    let turned = motion::toggle(&ctx, response.id.with("open"), *open, motion::HOVER);
    let ink = motion::mix(c::LINK, c::FG_STRONG, hover);
    let painter = ui.painter();
    // A small triangle of pixels, pointing right when closed and down when open
    let center = pos2(rect.left() + 7.0, rect.center().y);
    let angle = turned * std::f32::consts::FRAC_PI_2;
    let rotate = |x: f32, y: f32| {
        let (sin, cos) = angle.sin_cos();
        center + vec2(x * cos - y * sin, x * sin + y * cos)
    };
    painter.add(egui::Shape::convex_polygon(
        vec![rotate(-3.0, -5.0), rotate(4.0, 0.0), rotate(-3.0, 5.0)],
        ink,
        Stroke::NONE,
    ));
    painter.galley_with_override_text_color(
        pos2(rect.left() + 18.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    if hover > 0.0 {
        painter.rect_filled(
            Rect::from_min_max(
                pos2(rect.left() + 18.0, rect.bottom() - 2.0),
                pos2(rect.right() - 4.0, rect.bottom() - 1.0),
            ),
            0.0,
            theme::alpha(ink, hover),
        );
    }
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            0.0,
            Stroke::new(2.0, c::FOCUS),
            StrokeKind::Outside,
        );
    }
    response
}

/// The colour of a player's initial: one of a few warm and cool tones, always the same for a
/// name.
pub fn avatar_color(name: &str) -> Color32 {
    const TONES: [Color32; 7] = [
        rgb(0xff8a45),
        rgb(0x6be27a),
        rgb(0x7fc8ff),
        rgb(0xb48cff),
        rgb(0xf2c45a),
        rgb(0xff7a8a),
        rgb(0x5fd6c4),
    ];
    let hash = name.to_lowercase().bytes().fold(2_166_136_261u32, |h, b| {
        (h ^ b as u32).wrapping_mul(16_777_619)
    });
    TONES[hash as usize % TONES.len()]
}

/// A player's square: the initial of `name` in its colour over a tint of it; `None` for no
/// account (a question mark).
pub fn avatar(painter: &Painter, rect: Rect, name: Option<&str>) {
    let (initial, color) = match name {
        Some(name) => (
            name.chars()
                .next()
                .map(|ch| ch.to_uppercase().to_string())
                .unwrap_or_default(),
            avatar_color(name),
        ),
        None => ("?".to_string(), c::FAINT),
    };
    painter.rect_filled(rect, 0.0, c::INSET);
    if name.is_some() {
        painter.rect_filled(rect, 0.0, theme::alpha(color, 0.16));
    }
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(
            2.0,
            if name.is_some() {
                theme::alpha(color, 0.55)
            } else {
                c::LINE
            },
        ),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center() + vec2(0.0, 1.0),
        egui::Align2::CENTER_CENTER,
        initial,
        theme::display_font((rect.height() * 0.5).round()),
        color,
    );
}

/// A player's face: the head of its skin (`head`, 8 by 8 RGBA) in a sunken square, one sharp
/// square per pixel, as the slots of the icons. Without a head, its initial ([`avatar`]).
pub fn face(painter: &Painter, rect: Rect, head: Option<&[u8]>, name: Option<&str>) {
    let side = crate::profile::HEAD;
    let Some(head) = head.filter(|h| h.len() == side * side * 4) else {
        avatar(painter, rect, name);
        return;
    };
    painter.rect_filled(rect, 0.0, c::INSET);
    // Whole pixels, the head centred in the room the border leaves
    let inner = rect.shrink(2.0);
    let cell = (inner.width().min(inner.height()) / side as f32)
        .floor()
        .max(1.0);
    let origin = (inner.center() - vec2(cell, cell) * side as f32 / 2.0).round();
    for (n, pixel) in head.as_chunks::<4>().0.iter().enumerate() {
        if pixel[3] == 0 {
            continue;
        }
        let (x, y) = ((n % side) as f32, (n / side) as f32);
        painter.rect_filled(
            Rect::from_min_size(origin + vec2(x * cell, y * cell), vec2(cell, cell)),
            0.0,
            Color32::from_rgba_unmultiplied(pixel[0], pixel[1], pixel[2], pixel[3]),
        );
    }
    painter.rect_stroke(rect, 0.0, Stroke::new(2.0, c::LINE), StrokeKind::Inside);
}

/// The dot of a player's state at the corner of its square: online or not.
pub fn presence_dot(painter: &Painter, square: Rect, online: bool, ground: Color32) {
    let center = square.right_bottom() - vec2(1.0, 1.0);
    painter.rect_filled(
        Rect::from_center_size(center, vec2(10.0, 10.0)),
        0.0,
        ground,
    );
    painter.rect_filled(
        Rect::from_center_size(center, vec2(6.0, 6.0)),
        0.0,
        if online { c::OK_DOT } else { c::FAINT },
    );
}

/// A plain bar of progress: a sunken track, filled with the accent colour.
pub fn progress(painter: &Painter, rect: Rect, fraction: f32) {
    painter.rect_filled(rect, 0.0, c::INSET);
    painter.rect_stroke(rect, 0.0, Stroke::new(2.0, c::LINE), StrokeKind::Inside);
    let inner = rect.shrink(3.0);
    let width = inner.width() * fraction.clamp(0.0, 1.0);
    if width >= 1.0 {
        painter.rect_filled(
            Rect::from_min_size(inner.min, vec2(width, inner.height())),
            0.0,
            c::ACCENT,
        );
    }
}

/// A small square of colour, as the dots of the admin.
pub fn dot(painter: &Painter, center: egui::Pos2, color: Color32) {
    painter.rect_filled(Rect::from_center_size(center, vec2(8.0, 8.0)), 0.0, color);
}

/// A number from `x`, `y` and `seed`, the same each time: the grain of a block.
fn grain(x: u32, y: u32, seed: u32) -> u32 {
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(2_246_822_519));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    (h ^ (h >> 16)) % 100
}

const fn rgb(value: u32) -> Color32 {
    Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

/// One of three shades, the first the most common.
fn shade(colors: [Color32; 3], n: u32) -> Color32 {
    match n {
        0..55 => colors[0],
        55..82 => colors[1],
        _ => colors[2],
    }
}

/// The colour of the pixel `x`, `y` (0 to 7, from the top left) of `icon`.
pub fn icon_pixel(icon: BlockIcon, x: u32, y: u32) -> Color32 {
    const DIRT: [Color32; 3] = [rgb(0x86593a), rgb(0x6b4429), rgb(0x9b6c48)];
    const GRASS: [Color32; 3] = [rgb(0x5f9e3c), rgb(0x4a8530), rgb(0x76b34d)];
    const STONE: [Color32; 3] = [rgb(0x7d7873), rgb(0x67625d), rgb(0x948f89)];
    const SAND: [Color32; 3] = [rgb(0xdcc68e), rgb(0xc9b077), rgb(0xebdaa8)];
    const WOOD: [Color32; 3] = [rgb(0xb0814c), rgb(0x9c6f3f), rgb(0xc2955d)];
    const BRICK: [Color32; 3] = [rgb(0x9a4a36), rgb(0x82392a), rgb(0xae5a43)];
    const LEAVES: [Color32; 3] = [rgb(0x3f8238), rgb(0x2f6a2b), rgb(0x55a048)];
    const ICE: [Color32; 3] = [rgb(0x9fcff2), rgb(0x86bce6), rgb(0xc4e4fa)];
    const EMBER: [Color32; 3] = [rgb(0x5a2410), rgb(0xff6a1a), rgb(0xffb27a)];
    let n = grain(x, y, icon as u32 + 1);
    match icon {
        BlockIcon::Grass => {
            if y < 2 || (y == 2 && n < 50) {
                shade(GRASS, n)
            } else {
                shade(DIRT, n)
            }
        }
        BlockIcon::Dirt => shade(DIRT, n),
        BlockIcon::Stone => shade(STONE, n),
        BlockIcon::Sand => shade(SAND, n),
        BlockIcon::Planks => {
            let offset = if (y / 4).is_multiple_of(2) { 0 } else { 4 };
            if y % 4 == 3 || (x + offset) % 8 == 7 {
                rgb(0x7a552c)
            } else {
                shade(WOOD, n)
            }
        }
        BlockIcon::Brick => {
            let joint = if (y / 4).is_multiple_of(2) { 3 } else { 7 };
            if y % 4 == 3 || x == joint {
                rgb(0xc8b8a4)
            } else {
                shade(BRICK, n)
            }
        }
        BlockIcon::Leaves => {
            if n < 14 {
                rgb(0x1f461d)
            } else {
                shade(LEAVES, n)
            }
        }
        BlockIcon::Ice => {
            if (x + 8 - y) % 8 == 2 && x > 0 && y > 0 {
                rgb(0xe6f4ff)
            } else {
                shade(ICE, n)
            }
        }
        BlockIcon::Ember => match n {
            0..40 => EMBER[0],
            40..82 => EMBER[1],
            _ => EMBER[2],
        },
        BlockIcon::Crystal => {
            let gem = matches!(
                (x, y),
                (1, 1) | (2, 1) | (1, 2) | (5, 3) | (6, 3) | (5, 4) | (6, 4) | (2, 6) | (3, 6)
            );
            if gem {
                if n < 50 {
                    c::MODE
                } else {
                    rgb(0xd9c6ff)
                }
            } else {
                shade(STONE, n)
            }
        }
    }
}

/// Paints `icon` over `rect`, one square per pixel.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: BlockIcon) {
    let cell = (rect.width().min(rect.height()) / 8.0).floor().max(1.0);
    let origin = (rect.center() - vec2(cell * 4.0, cell * 4.0)).round();
    for y in 0..8 {
        for x in 0..8 {
            painter.rect_filled(
                Rect::from_min_size(
                    origin + vec2(x as f32 * cell, y as f32 * cell),
                    vec2(cell, cell),
                ),
                0.0,
                icon_pixel(icon, x, y),
            );
        }
    }
}

/// An icon in a sunken slot, `side` wide.
pub fn slot(painter: &Painter, rect: Rect, icon: BlockIcon) {
    painter.rect_filled(rect, 0.0, c::INSET);
    painter.rect_stroke(rect, 0.0, Stroke::new(2.0, c::LINE), StrokeKind::Inside);
    paint_icon(painter, rect.shrink(rect.width() * 0.18), icon);
}

/// A glyph of 8 × 8 pixels for the side bar: `#` is painted.
pub type Glyph = [&'static str; 8];

pub const GLYPH_WIKI: Glyph = [
    "########", "#......#", "#.####.#", "#......#", "#.####.#", "#.###..#", "#......#", "########",
];
pub const GLYPH_SETTINGS: Glyph = [
    "...##...", ".#.##.#.", "..####..", "###..###", "###..###", "..####..", ".#.##.#.", "...##...",
];
/// A bubble of words: the Discord server.
pub const GLYPH_DISCORD: Glyph = [
    "........", "########", "#......#", "#.#..#.#", "#......#", "########", ".##.....", ".#......",
];
pub const GLYPH_FOLDER: Glyph = [
    "........", "###.....", "#..####.", "#......#", "#......#", "#......#", "########", "........",
];

/// The arrow of a link that leaves the launcher (↗), `size` px wide from `left_center`.
pub fn paint_external_arrow(painter: &Painter, left_center: egui::Pos2, size: f32, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    let bottom_left = left_center + vec2(0.0, size / 2.0);
    let top_right = left_center + vec2(size, -size / 2.0);
    painter.line_segment([bottom_left, top_right], stroke);
    painter.line_segment([top_right, top_right - vec2(size * 0.7, 0.0)], stroke);
    painter.line_segment([top_right, top_right + vec2(0.0, size * 0.7)], stroke);
}

pub fn paint_glyph(painter: &Painter, rect: Rect, glyph: &Glyph, color: Color32) {
    let cell = (rect.width().min(rect.height()) / 8.0).floor().max(1.0);
    let origin = (rect.center() - vec2(cell * 4.0, cell * 4.0)).round();
    for (y, row) in glyph.iter().enumerate() {
        for (x, code) in row.bytes().enumerate() {
            if code == b'#' {
                painter.rect_filled(
                    Rect::from_min_size(
                        origin + vec2(x as f32 * cell, y as f32 * cell),
                        vec2(cell, cell),
                    ),
                    0.0,
                    color,
                );
            }
        }
    }
}

/// A small square button holding a glyph: open a folder, a menu.
pub fn glyph_button(ui: &mut Ui, glyph: Option<&Glyph>, text: &str, hint: &str) -> Response {
    let size = vec2(36.0, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), hint));
    let look = button_face(ui, rect, &response, Variant::Plain, false);
    let painter = ui.painter();
    let center = rect.center() + look.offset;
    match glyph {
        Some(glyph) => paint_glyph(
            painter,
            Rect::from_center_size(center - vec2(0.0, 0.5), vec2(16.0, 16.0)),
            glyph,
            look.ink,
        ),
        None => {
            painter.text(
                center - vec2(0.0, 1.0),
                egui::Align2::CENTER_CENTER,
                text,
                theme::display_font(16.0),
                look.ink,
            );
        }
    }
    tip(response, hint)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every brick of the launcher, once.
    fn all(ui: &mut Ui, on: &mut bool) {
        ui.add(Button::new("plain"));
        ui.add(Button::primary("primary"));
        ui.add(Button::danger("danger").hint("hint"));
        check(ui, on, "check");
        radio(ui, *on, "radio");
        ui.horizontal(|ui| {
            tab(ui, "one", *on);
            tab(ui, "two", !*on);
        });
        menu_item(ui, "menu", false);
        glyph_button(ui, Some(&GLYPH_FOLDER), "", "folder");
        link(ui, "link", 13.0);
        let mut text = String::from("field");
        form_field(ui, &mut text, Some(false), *on, 200.0);
    }

    #[test]
    fn the_widgets_at_rest_ask_for_no_frame_even_after_a_change() {
        // An animation that never ends would keep the launcher drawing, and the CPU busy
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut on = false;
        let mut each = |ui: &mut Ui, flip: bool| {
            egui::CentralPanel::default().show(ui, |ui| {
                if flip {
                    on = !on;
                }
                all(ui, &mut on);
            });
        };
        let dt = 1.0 / 60.0;
        motion::tests::frames(&ctx, 0.0, 30, dt, |ui| each(ui, false));
        // A tab and a box change: their transitions run, then stop
        motion::tests::frames(&ctx, 30.0 * dt, 1, dt, |ui| each(ui, true));
        let repaint = motion::tests::frames(&ctx, 31.0 * dt, 60, dt, |ui| each(ui, false));
        assert!(!repaint);
    }

    #[test]
    fn no_two_icons_look_the_same() {
        // Two icons of the same pixels could not be told apart in the picker
        let pixels = |icon| {
            (0..64)
                .map(|n| icon_pixel(icon, n % 8, n / 8))
                .collect::<Vec<_>>()
        };
        for (n, a) in BlockIcon::ALL.iter().enumerate() {
            for b in &BlockIcon::ALL[n + 1..] {
                assert_ne!(pixels(*a), pixels(*b), "{a:?} / {b:?}");
            }
        }
    }
}
