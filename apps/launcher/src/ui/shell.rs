//! The frame of the window: the side bar at the left (the player's account and face, its
//! friends, the news, the settings, the launcher's version), and over the main area the game's
//! header, its title and its tabs, then the open tab or the page of the side bar. There is one
//! game: its page is the launcher's home, and its tabs lead back to it from every page.

use egui::{pos2, vec2, Align2, Rect, RichText, Sense, Ui, UiBuilder};

use super::{
    account as account_page, assets, installations, motion, news, play, settings, signin, startup,
    theme::{self, c},
    widgets::{self, Button},
    App, Page, Tab,
};
use crate::{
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
            let mut main = Rect::from_min_max(pos2(side.right(), full.top()), full.max);
            if app.updater.misplaced {
                let strip = Rect::from_min_size(main.min, vec2(main.width(), MISPLACED_BANNER));
                misplaced_banner(app, ui, strip);
                main.min.y = strip.bottom();
            }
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
                if app.sign_in.is_some() {
                    ui.multiply_opacity(t);
                    signin::page(app, ui, main);
                    return;
                }
                let body = header(app, ui, main);
                ui.scope_builder(UiBuilder::new().max_rect(body), |ui| {
                    ui.set_clip_rect(body);
                    ui.multiply_opacity(t);
                    match app.page {
                        Page::Game => game(app, ui, body),
                        Page::Settings => padded(ui, body, |ui| settings::page(app, ui)),
                        Page::Account => padded(ui, body, |ui| account_page::page(app, ui)),
                    }
                });
            });
        });
}

/// The height of the strip over the main area of a `.app` macOS runs from where it cannot update
/// itself.
const MISPLACED_BANNER: f32 = 34.0;

/// Asks to drag the launcher into Applications: macOS runs it from its disk image or from a
/// translocated copy (`paths::misplaced_bundle`).
fn misplaced_banner(app: &App, ui: &mut Ui, rect: Rect) {
    ui.painter().rect_filled(rect, 0.0, c::WARN_BG);
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect.shrink2(vec2(GUTTER, 0.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(app.t.move_to_applications)
                        .color(c::WARN)
                        .size(13.0),
                )
                .truncate(),
            );
        },
    );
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

/// The game's header over the main area: its title, then its tabs, lit on the game's page only.
/// A tab opens the game's page from any other. Returns the room left under it.
fn header(app: &mut App, ui: &mut Ui, rect: Rect) -> Rect {
    let header = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER));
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
    let game = app.page == Page::Game;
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
                let active = game && app.tab == tab;
                // A stable version not seen yet marks the tab of the notes until they are read
                let mark = tab == Tab::PatchNotes && !active && app.news_unseen();
                let response = widgets::tab(ui, label, active);
                if mark {
                    let at = pos2(response.rect.right() + 9.5, response.rect.center().y);
                    widgets::new_mark(ui.painter(), at);
                }
                let response = if mark {
                    widgets::tip(response, t.new_badge)
                } else {
                    response
                };
                if response.clicked() {
                    // Installations clicked again: an installation's page goes back to the list
                    if game && app.tab == Tab::Installations && tab == Tab::Installations {
                        installations::close_unchanged(&mut app.form);
                    }
                    if game && tab == Tab::PatchNotes {
                        app.notes_open = None;
                    }
                    app.tab = tab;
                    app.page = Page::Game;
                }
            }
        },
    );
    Rect::from_min_max(pos2(rect.left(), header.bottom()), rect.max)
}

/// The game's page: the open tab.
fn game(app: &mut App, ui: &mut Ui, body: Rect) {
    match app.tab {
        Tab::Play => play::tab(app, ui, body),
        Tab::Installations => {
            if app.form.is_some() {
                installations::form_page(app, ui, body);
            } else {
                installations::tab(app, ui, body);
            }
        }
        Tab::PatchNotes => news::patch_notes(app, ui, body),
    }
}

/// The wiki, at the bottom of the side bar.
const WIKI_URL: &str = "https://rustcraft.dev/wiki/";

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
    let ink = if active {
        c::FG_STRONG
    } else {
        motion::mix(c::FG_2, c::FG_STRONG, hover)
    };
    // a link out of the launcher ends in an arrow drawn at the size of the text: the pixel font has none,
    // and the fallback's is a small one
    let (text, external) = match label.strip_suffix('↗') {
        Some(text) => (text.trim_end(), true),
        None => (label, false),
    };
    let drawn = painter.text(
        pos2(rect.left() + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        if active {
            theme::medium_font(14.0)
        } else {
            theme::body_font(14.0)
        },
        ink,
    );
    if external {
        widgets::paint_external_arrow(
            painter,
            pos2(drawn.right() + 5.0, rect.center().y),
            9.0,
            ink,
        );
    }
    widgets::focus_ring(ui, rect, &response);
    response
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
        friends(app, ui);
    });

    ui.scope_builder(UiBuilder::new().max_rect(bottom), |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        // The wiki opens in the browser: a link, never a page of the launcher
        let wiki = nav_row(
            ui,
            |p, r| widgets::paint_glyph(p, r, &widgets::GLYPH_WIKI, c::MUTED),
            t.nav_wiki,
            false,
        );
        if widgets::tip(wiki, WIKI_URL).clicked() {
            let _ = open::that(WIKI_URL);
        }
        let active = app.page == Page::Settings;
        let settings = nav_row(
            ui,
            |p, r| {
                let ink = if active { c::FG_STRONG } else { c::MUTED };
                widgets::paint_glyph(p, r, &widgets::GLYPH_SETTINGS, ink)
            },
            t.nav_settings,
            active,
        );
        if settings.clicked() {
            app.page = Page::Settings;
            close_sign_in(app);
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

/// The player's account: its page when signed in, the sign-in screen without one.
pub fn open_account(app: &mut App, ctx: &egui::Context) {
    if app.friends.player().is_none() {
        signin::open(app, crate::account::Form::LogIn);
    } else {
        close_sign_in(app);
        account_page::open(app, ctx);
    }
}

/// The player: the head of the skin the game wears, the account the game is logged in to or a
/// way to log in, and the friend requests that wait for an answer. Signed in, a click opens the
/// account page; signed out, the sign-in screen.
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
    super::snapshots::mark(ui.ctx(), "profile", rect.center());
    let head = Rect::from_min_size(pos2(rect.left() + 4.0, rect.top() + 4.0), vec2(40.0, 40.0));
    widgets::face(painter, head, app.friends.head(), player.as_deref());
    if player.is_none() && (response.hovered() || open) {
        painter.rect_stroke(
            head,
            0.0,
            egui::Stroke::new(2.0, c::ACCENT_EDGE),
            egui::StrokeKind::Inside,
        );
    }
    // The requests to answer, in a badge before the chevron
    let requests = if player.is_some() {
        app.friends.requests()
    } else {
        0
    };
    let mut right = rect.right() - 18.0;
    if requests > 0 {
        let count = requests.min(99).to_string();
        let galley = painter.layout_no_wrap(count, theme::medium_font(11.0), c::ACCENT_FG);
        let badge = Rect::from_center_size(
            pos2(right - 2.0 - galley.size().x / 2.0 - 5.0, rect.center().y),
            vec2((galley.size().x + 10.0).max(18.0), 18.0),
        );
        painter.rect_filled(badge, 0.0, c::ACCENT);
        painter.galley(badge.center() - galley.size() / 2.0, galley, c::ACCENT_FG);
        right = badge.left() - 6.0;
    }
    let left = head.right() + 10.0;
    let width = right - left;
    let clip = Rect::from_min_max(pos2(left, rect.top()), pos2(right, rect.bottom()));
    let (name, name_color, line, line_color) = match &player {
        // The requests to answer, said where the account is
        Some(name) if requests > 0 => (
            name.clone(),
            c::FG_STRONG,
            match requests {
                1 => t.request_waiting.to_string(),
                n => fill(t.requests_waiting, &[&n.to_string()]),
            },
            c::ACCENT_HI,
        ),
        Some(name) => (
            name.clone(),
            c::FG_STRONG,
            t.account_signed_in.to_string(),
            c::FAINT,
        ),
        None => (
            t.not_signed_in.to_string(),
            c::FG_2,
            t.log_in.to_string(),
            c::ACCENT_HI,
        ),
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
    let (line, _) = widgets::fit(painter, &line, theme::body_font(12.0), line_color, width);
    painter
        .with_clip_rect(clip)
        .galley(pos2(left, rect.top() + 26.0), line, line_color);
    // A chevron: the block opens a page
    painter.text(
        pos2(rect.right() - 8.0, rect.center().y),
        Align2::CENTER_CENTER,
        "›",
        theme::body_font(14.0),
        c::MUTED,
    );
    if response.clicked() {
        if requests > 0 {
            app.account.tab = account_page::FriendsTab::Requests;
        }
        open_account(app, ui.ctx());
    }
}

/// What a click on a friend of the side bar offers, the first the one it is there for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FriendAction {
    /// Play the official server and join it where it is.
    Join,
    /// Open the account page on the friends, this one unfolded.
    Show,
    CopyName,
}

/// The actions of `friend`'s menu: Join first when the hub says the game can join it.
pub fn friend_actions(friend: &Friend) -> Vec<FriendAction> {
    let mut actions = Vec::new();
    if friend.online && friend.joinable {
        actions.push(FriendAction::Join);
    }
    actions.extend([FriendAction::Show, FriendAction::CopyName]);
    actions
}

/// Does `action` for `friend`.
pub fn friend_act(app: &mut App, ctx: &egui::Context, friend: &Friend, action: FriendAction) {
    match action {
        FriendAction::Join => app.join(ctx, &friend.account, &friend.name),
        FriendAction::Show => open_friends(app, ctx, Some(friend.account.clone())),
        FriendAction::CopyName => {
            ctx.copy_text(friend.name.clone());
            app.info(fill(app.t.name_copied, &[&friend.name]));
        }
    }
}

/// The account page on its friends, `open` unfolded.
fn open_friends(app: &mut App, ctx: &egui::Context, open: Option<String>) {
    app.account.tab = account_page::FriendsTab::Friends;
    app.account.open = open;
    open_account(app, ctx);
}

/// The friends, under the player: a title that opens them on the account page, those online
/// with what they do, then those offline folded under a row of their own. A friend opens a menu
/// of what can be done with it, Join first; under the pointer, a joinable one shows its Join
/// button. Hidden without an account or friends.
fn friends(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let (online, offline): (Vec<Friend>, Vec<Friend>) = match app.friends.state() {
        Friends::Ready(list) if app.friends.player().is_some() => {
            list.iter().cloned().partition(|f| f.online)
        }
        // Grey shapes while the friends of an account are read
        Friends::Loading if app.friends.player().is_some() => {
            ui.add_space(16.0);
            for _ in 0..2 {
                let (rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
                widgets::skeleton(ui, rect.shrink2(vec2(8.0, 4.0)));
            }
            return;
        }
        _ => return,
    };
    if online.is_empty() && offline.is_empty() {
        return;
    }
    ui.add_space(12.0);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 2.0), Sense::hover());
    ui.painter().rect_filled(line, 0.0, c::LINE_SOFT);
    ui.add_space(6.0);
    let title = friends_title(ui, t.friends_title, online.len(), t);
    if widgets::tip(title, t.friends_open_hint).clicked() {
        open_friends(app, ui.ctx(), None);
    }
    ui.add_space(2.0);
    let mut chosen = None;
    let folded_id = egui::Id::unique("friends-offline-open");
    let mut show_offline = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(folded_id))
        .unwrap_or(false);
    egui::ScrollArea::vertical()
        .id_salt("friends")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (n, friend) in online.iter().enumerate() {
                if n == 0 {
                    let at = ui.cursor().min + vec2(ui.available_width() / 2.0 - 30.0, 22.0);
                    super::snapshots::mark(ui.ctx(), "friend", at);
                }
                if let Some(action) = friend_row(app, ui, friend) {
                    chosen = Some((friend.clone(), action));
                }
            }
            if !offline.is_empty() {
                ui.add_space(4.0);
                if offline_row(ui, t.presence_offline, offline.len(), show_offline).clicked() {
                    show_offline = !show_offline;
                }
                if show_offline {
                    for friend in &offline {
                        if let Some(action) = friend_row(app, ui, friend) {
                            chosen = Some((friend.clone(), action));
                        }
                    }
                }
            }
        });
    ui.ctx()
        .data_mut(|d| d.insert_temp(folded_id, show_offline));
    if let Some((friend, action)) = chosen {
        friend_act(app, ui.ctx(), &friend, action);
    }
}

/// The ground of a row of the friends under the pointer: the launcher's bevelled face, faded in
/// by `t`, sunk in when `pressed`.
fn lit_row(painter: &egui::Painter, rect: Rect, t: f32, pressed: bool) {
    if t <= 0.0 {
        return;
    }
    widgets::bevel(
        painter,
        rect,
        theme::alpha(c::SURFACE_2, t),
        theme::alpha(c::LINE_HOVER, t),
        Some(theme::alpha(c::BEVEL_HI, t)),
        Some(theme::alpha(c::BEVEL_LO, t)),
        pressed,
    );
}

/// The title of the friends: their name in the display font, how many are online, and a
/// chevron: it opens them on the account page.
fn friends_title(ui: &mut Ui, text: &str, online: usize, t: &crate::i18n::Texts) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, text));
    super::snapshots::mark(ui.ctx(), "friends-title", rect.center());
    let hover = motion::hover(ui.ctx(), response.id, response.hovered());
    let painter = ui.painter();
    lit_row(painter, rect, hover, response.is_pointer_button_down_on());
    let ink = motion::mix(c::FG_2, c::FG_STRONG, hover);
    let galley = painter.layout_no_wrap(text.to_uppercase(), theme::display_font(13.0), ink);
    let width = galley.size().x;
    painter.galley(
        pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    // How many are online: a square dot and the count, as the admin's badges
    let count = fill(t.friends_online_count, &[&online.to_string()]);
    let dot = if online > 0 { c::OK_DOT } else { c::FAINT };
    let left = rect.left() + 10.0 + width + 10.0;
    widgets::dot(painter, pos2(left + 4.0, rect.center().y), dot);
    let (count, _) = widgets::fit(
        painter,
        &count,
        theme::body_font(12.0),
        c::FAINT,
        (rect.right() - 22.0 - left - 14.0).max(0.0),
    );
    painter.galley(
        pos2(left + 14.0, rect.center().y - count.size().y / 2.0),
        count,
        c::FAINT,
    );
    painter.text(
        pos2(rect.right() - 10.0, rect.center().y),
        Align2::CENTER_CENTER,
        "›",
        theme::body_font(15.0),
        motion::mix(c::MUTED, c::FG_STRONG, hover),
    );
    widgets::focus_ring(ui, rect, &response);
    response
}

/// The row that folds the friends offline: a turning triangle, the word and their number.
fn offline_row(ui: &mut Ui, text: &str, count: usize, open: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, text));
    let ctx = ui.ctx().clone();
    let hover = motion::hover(&ctx, response.id, response.hovered());
    let turned = motion::toggle(&ctx, response.id.with("open"), open, motion::HOVER);
    let painter = ui.painter();
    lit_row(painter, rect, hover, response.is_pointer_button_down_on());
    let ink = motion::mix(c::MUTED, c::FG_STRONG, hover);
    // A triangle of pixels, pointing right when folded and down when open
    let center = pos2(rect.left() + 14.0, rect.center().y);
    let angle = turned * std::f32::consts::FRAC_PI_2;
    let rotate = |x: f32, y: f32| {
        let (sin, cos) = angle.sin_cos();
        center + vec2(x * cos - y * sin, x * sin + y * cos)
    };
    painter.add(egui::Shape::convex_polygon(
        vec![rotate(-2.5, -4.0), rotate(3.5, 0.0), rotate(-2.5, 4.0)],
        ink,
        egui::Stroke::NONE,
    ));
    let galley = painter.layout_no_wrap(text.to_uppercase(), theme::display_font(12.0), ink);
    let width = galley.size().x;
    painter.galley(
        pos2(rect.left() + 26.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    painter.text(
        pos2(rect.left() + 26.0 + width + 8.0, rect.center().y),
        Align2::LEFT_CENTER,
        count.to_string(),
        theme::body_font(12.0),
        c::FAINT,
    );
    widgets::focus_ring(ui, rect, &response);
    response
}

/// A friend: its initial and state, its name and what it does, in the colour of a place to join
/// when the game can join it. A click opens its menu; under the pointer, a joinable one shows
/// its Join button. Says what was chosen.
fn friend_row(app: &App, ui: &mut Ui, friend: &Friend) -> Option<FriendAction> {
    let t = app.t;
    let (rect, row) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
    row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &friend.name));
    let ctx = ui.ctx().clone();
    let popup_id = egui::Popup::default_response_id(&row);
    let menu_open = egui::Popup::is_id_open(&ctx, popup_id);
    let focus_id = row.id.with("join-focused");
    let focused = ctx.data(|d| d.get_temp::<bool>(focus_id)).unwrap_or(false);
    let shown = motion::hover(
        &ctx,
        row.id,
        row.contains_pointer() || focused || menu_open || row.has_focus(),
    );
    let painter = ui.painter();
    lit_row(
        painter,
        rect,
        shown,
        menu_open || row.is_pointer_button_down_on(),
    );
    let square = Rect::from_min_size(
        pos2(rect.left() + 8.0, rect.center().y - 14.0),
        vec2(28.0, 28.0),
    );
    widgets::avatar(painter, square, Some(&friend.name));
    if !friend.online {
        // Greyed: the colour of a name is for those who are there
        painter.rect_filled(square, 0.0, theme::alpha(c::SIDE, 0.55));
    }
    widgets::presence_dot(
        painter,
        square,
        friend.online,
        motion::mix(c::SIDE, c::SURFACE_2, shown),
    );
    let join_width = painter
        .layout_no_wrap(t.join.to_string(), theme::display_font(12.0), c::FG)
        .size()
        .x
        + 22.0;
    let joinable = friend.online && friend.joinable;
    let right = if joinable && shown > 0.0 {
        rect.right() - join_width * shown - 10.0
    } else {
        rect.right() - 8.0
    };
    let text = Rect::from_min_max(
        pos2(square.right() + 10.0, rect.top()),
        pos2(right, rect.bottom()),
    );
    let clipped = painter.with_clip_rect(text);
    let line = friend
        .activity
        .clone()
        .unwrap_or_else(|| t.presence_offline.to_string());
    let name_color = if friend.online {
        motion::mix(c::FG, c::FG_STRONG, shown)
    } else {
        c::MUTED
    };
    let (name, name_cut) = widgets::fit(
        &clipped,
        &friend.name,
        theme::medium_font(13.5),
        name_color,
        text.width(),
    );
    clipped.galley(pos2(text.left(), rect.top() + 6.0), name, name_color);
    let line_color = if joinable { c::OK } else { c::FAINT };
    let (activity, line_cut) = widgets::fit(
        &clipped,
        &line,
        theme::body_font(11.5),
        line_color,
        text.width(),
    );
    clipped.galley(pos2(text.left(), rect.top() + 24.0), activity, line_color);
    widgets::focus_ring(ui, rect, &row);
    let mut chosen = None;
    if joinable {
        let button = Rect::from_min_size(
            pos2(rect.right() - join_width - 8.0, rect.top() + 8.0),
            vec2(join_width, 28.0),
        );
        ui.scope_builder(UiBuilder::new().max_rect(button), |ui| {
            ui.multiply_opacity(shown);
            let response = ui.add(
                Button::new(t.join)
                    .font(theme::display_font(12.0))
                    .min_size(button.size())
                    .hint(fill(t.join_hint, &[&friend.name])),
            );
            let has_focus = response.has_focus();
            ctx.data_mut(|d| d.insert_temp(focus_id, has_focus));
            if response.clicked() {
                chosen = Some(FriendAction::Join);
            }
        });
    }
    let row = if (name_cut || line_cut) && !menu_open {
        widgets::tip(row, &format!("{}\n{line}", friend.name))
    } else {
        row
    };
    let shown_menu = egui::Popup::menu(&row)
        .width(210.0)
        .frame(widgets::menu_frame())
        .show(|ui| friend_menu(app, ui, friend, &line));
    if let Some(action) = shown_menu.as_ref().and_then(|inner| inner.inner) {
        chosen = Some(action);
    }
    widgets::opening(&ctx, shown_menu, false);
    chosen
}

/// The menu of a friend: who it is and where, then what can be done.
fn friend_menu(app: &App, ui: &mut Ui, friend: &Friend, line: &str) -> Option<FriendAction> {
    let t = app.t;
    ui.set_min_width(200.0);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            widgets::fitted_label(ui, &friend.name, theme::medium_font(14.0), c::FG_STRONG);
            let ink = if friend.online && friend.joinable {
                c::OK
            } else {
                c::FAINT
            };
            widgets::fitted_label(ui, line, theme::body_font(12.0), ink);
        });
    });
    ui.add_space(6.0);
    let mut chosen = None;
    for action in friend_actions(friend) {
        let clicked = match action {
            FriendAction::Join => {
                let width = ui.available_width();
                let clicked = ui
                    .add(
                        Button::primary(t.join)
                            .small()
                            .min_size(vec2(width, 32.0))
                            .hint(fill(t.join_hint, &[&friend.name])),
                    )
                    .clicked();
                ui.add_space(4.0);
                clicked
            }
            FriendAction::Show => widgets::menu_item(ui, t.friend_show, false).clicked(),
            FriendAction::CopyName => widgets::menu_item(ui, t.copy_name, false).clicked(),
        };
        if clicked {
            chosen = Some(action);
        }
    }
    chosen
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
    // Moved into Applications, it updates itself: the banner says so
    if app.updater.misplaced {
        return UpdateRow::None;
    }
    if !app.updater.can_replace() {
        return match entry.files.get(&app.updater.platform) {
            Some(file) => UpdateRow::Download(entry.version.clone(), download_url(&file.url)),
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

/// What a launcher that cannot replace itself has the player download by hand: on macOS the
/// disk image published beside the `.app.tar.gz` it updates from (nightly_release.py puts the
/// installers in the same release), the file itself elsewhere.
fn download_url(update: &str) -> String {
    match update.strip_suffix(".app.tar.gz") {
        Some(stem) => format!("{stem}.dmg"),
        None => update.to_string(),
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

/// How long a toast takes to come in, and to go.
const TOAST_IN: f32 = 0.22;
const TOAST_OUT: f32 = 0.2;

/// How far a toast shown at `since` and gone at `until` is, `now`: in (0 to 1, eased) and out
/// (1 to 0 over its last moment). With reduced animations it is there or not.
pub fn toast_presence(since: f32, until: f32, now: f32, reduced: bool) -> f32 {
    if reduced {
        return if now < until { 1.0 } else { 0.0 };
    }
    let coming = ((now - since) / TOAST_IN).clamp(0.0, 1.0);
    let going = ((until - now) / TOAST_OUT).clamp(0.0, 1.0);
    egui::emath::easing::cubic_out(coming).min(going)
}

/// The message of the moment, at the bottom right of the window: it slides in, a bar shows the
/// time it has left, and a click closes it.
pub fn toast(app: &mut App, ctx: &egui::Context) {
    let Some(toast) = &app.toast else { return };
    let now = std::time::Instant::now();
    if now > toast.until {
        app.toast = None;
        return;
    }
    let seconds = |at: std::time::Instant| at.saturating_duration_since(toast.since).as_secs_f32();
    let (elapsed, length) = (seconds(now), seconds(toast.until));
    let reduced = motion::reduced(ctx);
    let shown = toast_presence(0.0, length, elapsed, reduced);
    let left = 1.0 - elapsed / length.max(0.001);
    let (fill, line, ink, bar) = if toast.error {
        (c::DANGER_BG, c::DANGER_LINE, c::DANGER, c::DANGER)
    } else {
        (c::SURFACE, c::LINE, c::FG, c::ACCENT)
    };
    let response = egui::Area::new(egui::Id::unique("toast"))
        .anchor(
            Align2::RIGHT_BOTTOM,
            vec2(-24.0 + 32.0 * (1.0 - shown), -112.0),
        )
        .order(egui::Order::Foreground)
        .sense(Sense::click())
        .show(ctx, |ui| {
            ui.multiply_opacity(shown);
            let frame = egui::Frame::new()
                .fill(fill)
                .stroke(egui::Stroke::new(2.0, line))
                .inner_margin(egui::Margin {
                    left: 16,
                    right: 16,
                    top: 12,
                    bottom: 14,
                })
                .show(ui, |ui| {
                    ui.set_max_width(420.0);
                    ui.label(RichText::new(&toast.text).color(ink).size(14.0));
                });
            // The time it has left, along its foot
            let rect = frame.response.rect.shrink(2.0);
            let width = rect.width() * left.clamp(0.0, 1.0);
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(rect.left(), rect.bottom() - 3.0), vec2(width, 3.0)),
                0.0,
                theme::alpha(bar, 0.7),
            );
        })
        .response;
    if response.clicked() {
        app.toast = None;
        return;
    }
    // The bar moves on smoothly; with reduced animations, in steps
    ctx.request_repaint_after(std::time::Duration::from_millis(if reduced {
        250
    } else {
        33
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mac_launcher_that_cannot_update_itself_sends_to_the_disk_image_not_the_update() {
        let base = "https://example.org/nightly-builds/rustcraft-launcher-macos-aarch64";
        assert_eq!(
            download_url(&format!("{base}.app.tar.gz")),
            format!("{base}.dmg")
        );
        let bare = "https://example.org/nightly-builds/rustcraft-launcher-linux-x86_64";
        assert_eq!(download_url(bare), bare);
    }

    fn friend(online: bool, joinable: bool) -> Friend {
        Friend {
            account: "a".into(),
            name: "Alder".into(),
            online,
            activity: online.then(|| "Lobby".to_string()),
            joinable,
        }
    }

    #[test]
    fn a_friend_the_game_can_join_offers_join_first_and_no_other_does() {
        assert_eq!(
            friend_actions(&friend(true, true)).first(),
            Some(&FriendAction::Join)
        );
        for other in [
            friend(true, false),
            friend(false, false),
            friend(false, true),
        ] {
            let actions = friend_actions(&other);
            assert!(!actions.contains(&FriendAction::Join), "{other:?}");
            // Every friend leads somewhere: never an empty menu
            assert!(actions.contains(&FriendAction::Show));
        }
    }

    #[test]
    fn a_toast_comes_in_stays_and_goes_without_a_jump() {
        let (since, until) = (0.0, 5.0);
        assert_eq!(toast_presence(since, until, since, false), 0.0);
        assert_eq!(toast_presence(since, until, until / 2.0, false), 1.0);
        assert_eq!(toast_presence(since, until, until, false), 0.0);
        // Steadily in, then steadily out
        let steps: Vec<f32> = (0..=100)
            .map(|n| toast_presence(since, until, until * n as f32 / 100.0, false))
            .collect();
        let peak = steps.iter().position(|t| *t == 1.0).unwrap();
        assert!(steps[..=peak].windows(2).all(|w| w[1] >= w[0]));
        assert!(steps[peak..].windows(2).all(|w| w[1] <= w[0]));
        // Reduced: there at once, the whole time
        assert_eq!(toast_presence(since, until, since, true), 1.0);
        assert_eq!(toast_presence(since, until, until - 0.01, true), 1.0);
    }
}
