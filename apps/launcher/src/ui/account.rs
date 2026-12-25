//! The account page, opened by the account at the top of the side bar: the same page as
//! rustcraft.dev/account/ (`apps/web/account`), in the launcher's look. The profile (the skin, the
//! name, the day the account was made, its roles, its record on the official server, Admin and
//! Log out), the friends as the game's friends panel shows them (a field to add one, the tabs
//! Friends, Requests and Blocked, the rows and their actions), the friend settings and the worlds
//! in the cloud. What it reads and sends is in `crate::profile`; every call goes on a thread.

use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use egui::{pos2, vec2, Align2, Rect, RichText, Sense, Ui, UiBuilder};

use super::{
    dialogs::Confirm,
    signin,
    theme::{self, c},
    widgets::{self, Button, Tone, Variant},
    App, Dialog, Job,
};
use crate::{
    account::{self, Failure, MANAGE_URL},
    friends::{self, GameNames},
    i18n::{self, fill},
    profile::{
        self, Action, CloudList, Done, Dot, Friend, FriendsView, Page, Player, Problem, Settings,
        SkinFront,
    },
};

/// How often the friends are read again while the page shows, as the site does.
const FRIENDS_EVERY: Duration = Duration::from_secs(20);

/// What the page has to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Loading,
    Ready(Box<Page>),
    SignedOut,
    Failed(Failure),
}

/// The tabs of the friends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FriendsTab {
    Friends,
    Requests,
    Blocked,
}

/// The card a message goes under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Friends,
    Settings,
    Cloud,
}

/// What the whole page brings back from its thread.
type Loaded = (Result<Page, Problem>, GameNames, Option<SkinFront>);

pub struct AccountPage {
    pub state: State,
    job: Option<Job<Loaded>>,
    friends_job: Option<Job<Result<FriendsView, Failure>>>,
    action: Option<(Action, Job<Result<Done, Failure>>)>,
    download: Option<(String, Job<Result<PathBuf, String>>)>,
    pub tab: FriendsTab,
    /// The name typed to add a friend.
    pub name: String,
    /// What the last change did, or why it did not, under its card.
    pub message: Option<(Section, String, bool)>,
    /// The friend whose actions are unfolded.
    pub open: Option<String>,
    /// The names of the games and their phases, from the build's lang files.
    names: GameNames,
    skin: Option<(String, egui::TextureHandle)>,
    skin_front: Option<SkinFront>,
    read: Option<Instant>,
    /// Shows what [`show`](Self::show) gave and asks nothing: the review snapshots.
    frozen: bool,
    /// The hub, to name it when it cannot be reached.
    hub: String,
}

impl Default for AccountPage {
    fn default() -> Self {
        Self {
            state: State::Loading,
            job: None,
            friends_job: None,
            action: None,
            download: None,
            tab: FriendsTab::Friends,
            name: String::new(),
            message: None,
            open: None,
            names: GameNames::default(),
            skin: None,
            skin_front: None,
            read: None,
            frozen: false,
            hub: account::hub_url(),
        }
    }
}

impl AccountPage {
    /// Shows `state` from now on without asking the hub: the review snapshots.
    pub fn show(&mut self, state: State, skin: Option<SkinFront>, names: GameNames) {
        self.state = state;
        self.names = names;
        self.skin = None;
        self.skin_front = skin;
        self.job = None;
        self.friends_job = None;
        self.frozen = true;
    }

    fn busy(&self) -> bool {
        self.action.is_some()
    }
}

/// The account the game is signed in to, and where its build's texts are.
fn source(app: &App) -> friends::Source {
    let id = app.selected();
    match app.config.get(&id) {
        Some(installation) => friends::Source::of(
            &app.config,
            &app.layout,
            installation,
            app.version_of(&id).as_deref(),
            app.config.settings.language,
        ),
        None => friends::Source {
            folders: account::folders(&app.config, &app.layout),
            data: None,
            language: app.language(),
            server: crate::official::Server::Official,
        },
    }
}

/// Opens the page and reads it again.
pub fn open(app: &mut App, ctx: &egui::Context) {
    app.page = super::Page::Account;
    reload(app, ctx);
}

/// Reads the whole page again, unless a reading is on its way.
fn reload(app: &mut App, ctx: &egui::Context) {
    if app.account.frozen || app.account.job.is_some() {
        return;
    }
    let source = source(app);
    app.account.job = Some(Job::spawn(ctx, move || {
        let names = GameNames::read(source.data.as_deref(), source.language);
        let skin = profile::skin(&source.folders, source.data.as_deref());
        let page = match friends::read_account(&source.folders) {
            Some(account) => profile::fetch(&account::Http, &account),
            None => Err(Problem::SignedOut),
        };
        (page, names, skin)
    }));
}

fn reload_friends(app: &mut App, ctx: &egui::Context) {
    if app.account.frozen || app.account.friends_job.is_some() {
        return;
    }
    let folders = source(app).folders;
    app.account.friends_job = Some(Job::spawn(ctx, move || {
        match friends::read_account(&folders) {
            Some(account) => profile::fetch_friends(&account::Http, &account),
            None => Err(Failure::Refused {
                code: "unauthorized".into(),
                message: String::new(),
            }),
        }
    }));
}

/// Sends `action` to the hub; the page says what it did once it answers.
pub fn run(app: &mut App, ctx: &egui::Context, action: Action) {
    if app.account.busy() {
        return;
    }
    app.account.message = None;
    let folders = source(app).folders;
    let sent = action.clone();
    let job = Job::spawn(ctx, move || match friends::read_account(&folders) {
        Some(account) => profile::perform(&account::Http, &account, &sent),
        None => Err(Failure::Refused {
            code: "unauthorized".into(),
            message: String::new(),
        }),
    });
    app.account.action = Some((action, job));
}

fn section_of(action: &Action) -> Section {
    match action {
        Action::Settings(_) => Section::Settings,
        Action::DeleteWorld { .. } => Section::Cloud,
        _ => Section::Friends,
    }
}

/// Logs out: the page read with the account of before, if it is on its way, is not shown.
fn log_out(app: &mut App, ctx: &egui::Context) {
    signin::log_out(app, ctx);
    app.account.job = None;
    app.account.state = State::SignedOut;
}

/// The session ended on the hub: the page and the side bar say so.
fn signed_out(app: &mut App) {
    app.account.state = State::SignedOut;
    app.friends.refresh_soon();
}

/// Takes what the threads finished, and reads the friends again while the page shows.
pub fn poll(app: &mut App, ctx: &egui::Context) {
    if let Some((page, names, skin)) = app.account.job.as_ref().and_then(Job::poll) {
        let page_state = &mut app.account;
        page_state.job = None;
        page_state.read = Some(Instant::now());
        page_state.names = names;
        page_state.skin = None;
        page_state.skin_front = skin;
        match page {
            Ok(page) => page_state.state = State::Ready(Box::new(page)),
            Err(Problem::SignedOut) => signed_out(app),
            Err(Problem::Failed(failure)) => app.account.state = State::Failed(failure),
        }
    }
    if let Some(answer) = app.account.friends_job.as_ref().and_then(Job::poll) {
        app.account.friends_job = None;
        app.account.read = Some(Instant::now());
        if answer.as_ref().is_err_and(profile::unauthorized) {
            signed_out(app);
        } else if let State::Ready(page) = &mut app.account.state {
            // A list shown stays while the hub cannot be reached for a while
            if answer.is_ok() || page.friends.is_err() {
                page.friends = answer;
            }
        }
    }
    if let Some(answer) = app.account.action.as_ref().and_then(|(_, job)| job.poll()) {
        let (action, _) = app.account.action.take().expect("polled");
        let section = section_of(&action);
        match answer {
            Err(failure) if profile::unauthorized(&failure) => signed_out(app),
            Err(failure) => {
                let text = profile::failure_text(app.t, &action, &failure, &app.account.hub);
                app.account.message = Some((section, text, true));
            }
            Ok(done) => {
                app.account.message =
                    profile::done_text(app.t, &action, &done).map(|text| (section, text, false));
                if matches!(action, Action::SendRequest(_)) {
                    app.account.name.clear();
                }
                app.account.open = None;
                if action.about_friends() {
                    reload_friends(app, ctx);
                } else {
                    reload(app, ctx);
                }
            }
        }
    }
    if let Some(answer) = app
        .account
        .download
        .as_ref()
        .and_then(|(_, job)| job.poll())
    {
        app.account.download = None;
        match answer {
            Ok(path) => {
                let text = fill(app.t.world_saved, &[&path.display().to_string()]);
                app.account.message = Some((Section::Cloud, text, false));
                if let Some(folder) = path.parent() {
                    app.reveal(folder);
                }
            }
            Err(e) => {
                let text = format!("{}: {e}", app.t.world_download_failed);
                app.account.message = Some((Section::Cloud, text, true));
            }
        }
    }
    if let Some(front) = app.account.skin_front.take() {
        let image = egui::ColorImage::from_rgba_unmultiplied([16, 32], &front.pixels);
        let texture = ctx.load_texture("account-skin", image, egui::TextureOptions::NEAREST);
        app.account.skin = Some((front.name, texture));
    }
    // Shown with nothing read, nor on its way: after a sign-in
    if app.page == super::Page::Account
        && app.sign_in.is_none()
        && app.account.state == State::Loading
        && app.account.job.is_none()
    {
        reload(app, ctx);
    }
    if app.page == super::Page::Account && matches!(app.account.state, State::Ready(_)) {
        let due = app
            .account
            .read
            .is_none_or(|read| read.elapsed() >= FRIENDS_EVERY);
        if due {
            reload_friends(app, ctx);
        }
        // While they are being read, the end of the thread asks for the frame
        if let (Some(read), None) = (app.account.read, &app.account.friends_job) {
            ctx.request_repaint_after(FRIENDS_EVERY.saturating_sub(read.elapsed()));
        }
    }
}

/// A card: its title and what stands at its right, then its content.
fn card(ui: &mut Ui, width: f32, title: &str, aside: Option<&str>, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(c::SURFACE)
        .stroke(egui::Stroke::new(2.0, c::LINE))
        .inner_margin(egui::Margin::symmetric(16, 16))
        .show(ui, |ui| {
            ui.set_width(width - 40.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(title)
                        .font(theme::display_font(18.0))
                        .color(c::FG_STRONG),
                );
                if let Some(aside) = aside {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(theme::muted(aside).size(13.0));
                    });
                }
            });
            ui.add_space(8.0);
            add(ui);
        });
}

/// The message of the last change under a card, when it is about it.
fn message(app: &App, ui: &mut Ui, section: Section) {
    if let Some((at, text, error)) = &app.account.message {
        if *at == section {
            ui.label(
                RichText::new(text)
                    .size(13.0)
                    .color(if *error { c::DANGER } else { c::OK }),
            );
        }
    }
}

pub fn page(app: &mut App, ui: &mut Ui) {
    let t = app.t;
    let width = ui.available_width().min(1080.0);
    match app.account.state.clone() {
        // Grey shapes in the place of the profile and the cards while the hub answers
        State::Loading => {
            let (profile, _) = ui.allocate_exact_size(vec2(width, 160.0), Sense::hover());
            widgets::skeleton(ui, profile);
            ui.add_space(16.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let left = ((width - 16.0) * 0.6).floor();
                let (a, _) = ui.allocate_exact_size(vec2(left, 320.0), Sense::hover());
                widgets::skeleton(ui, a);
                let (b, _) =
                    ui.allocate_exact_size(vec2(width - 16.0 - left, 200.0), Sense::hover());
                widgets::skeleton(ui, b);
            });
            ui.label(theme::faint(t.account_loading));
        }
        State::SignedOut => signed_out_card(app, ui, width.min(560.0)),
        State::Failed(failure) => {
            card(ui, width.min(560.0), t.account_failed, None, |ui| {
                let text = signin::failure_text(t, &failure, &app.account.hub);
                ui.label(theme::danger(text));
                ui.add_space(8.0);
                if ui.add(Button::new(t.try_again).small()).clicked() {
                    reload(app, ui.ctx());
                }
            });
        }
        State::Ready(page) => {
            profile_card(app, ui, width, &page);
            ui.add_space(16.0);
            let gap = 16.0;
            let left = ((width - gap) * 0.6).floor();
            let right = width - gap - left;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.vertical(|ui| {
                    ui.set_width(left);
                    friends_card(app, ui, left, &page.friends);
                });
                ui.vertical(|ui| {
                    ui.set_width(right);
                    ui.spacing_mut().item_spacing.y = gap;
                    cloud_card(app, ui, right, &page.cloud);
                    if let Ok(view) = &page.friends {
                        settings_card(app, ui, right, view.settings);
                    }
                    discord_link(ui, t);
                });
            });
        }
    }
}

fn signed_out_card(app: &mut App, ui: &mut Ui, width: f32) {
    let t = app.t;
    ui.add_space(16.0);
    card(ui, width, t.not_signed_in, None, |ui| {
        ui.label(RichText::new(t.account_signed_out).color(c::FG_2));
        ui.add_space(16.0);
        if ui.add(Button::primary(t.log_in)).clicked() {
            signin::open(app, account::Form::LogIn);
        }
        ui.add_space(12.0);
        web_link(ui, t);
        ui.add_space(4.0);
        discord_link(ui, t);
    });
}

/// The Discord server, where the players and the news are.
fn discord_link(ui: &mut Ui, t: &i18n::Texts) {
    let url = super::shell::DISCORD_URL;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(theme::faint(t.community).size(12.5));
        let link = widgets::link(ui, url.trim_start_matches("https://"), 12.5);
        if widgets::tip(link, url).clicked() {
            let _ = open::that(url);
        }
    });
}

/// The same page on the site.
fn web_link(ui: &mut Ui, t: &i18n::Texts) {
    let host = rustcraft_protocol::hub_host(MANAGE_URL);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let text = fill(t.account_on_web, &[""]);
        ui.label(theme::faint(text.trim_end()).size(12.5));
        let link = widgets::link(ui, host, 12.5);
        if widgets::tip(link, MANAGE_URL).clicked() {
            let _ = open::that(MANAGE_URL);
        }
    });
}

/// The skin, or the account's first letter without one.
fn paint_skin(app: &App, ui: &mut Ui, name: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(72.0, 120.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, c::INSET);
    painter.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, c::LINE),
        egui::StrokeKind::Inside,
    );
    match &app.account.skin {
        Some((_, texture)) => {
            let at = Rect::from_center_size(rect.center(), vec2(48.0, 96.0));
            painter.image(
                texture.id(),
                at,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        None => {
            let initial = name
                .chars()
                .next()
                .map(|ch| ch.to_uppercase().to_string())
                .unwrap_or_default();
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                initial,
                theme::display_font(34.0),
                c::ACCENT_HI,
            );
        }
    }
}

fn profile_card(app: &mut App, ui: &mut Ui, width: f32, page: &Page) {
    let t = app.t;
    let me = &page.me;
    let ctx = ui.ctx().clone();
    egui::Frame::new()
        .fill(c::SURFACE)
        .stroke(egui::Stroke::new(2.0, c::LINE))
        .inner_margin(egui::Margin::symmetric(24, 16))
        .show(ui, |ui| {
            ui.set_width(width - 44.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 24.0;
                paint_skin(app, ui, &me.username);
                let stats = page.record.is_ok();
                let aside = if stats { 3.0 * 86.0 + 12.0 } else { 0.0 } + 130.0;
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - aside - 22.0).max(160.0));
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(
                        RichText::new(t.account_signed_in)
                            .font(theme::medium_font(13.0))
                            .color(c::ACCENT_HI),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(&me.username)
                                .font(theme::display_font(32.0))
                                .color(c::FG_STRONG),
                        )
                        .truncate(),
                    );
                    let mut meta = vec![fill(t.account_since, &[&i18n::day(t, me.created_at)])];
                    if let Some((name, _)) = &app.account.skin {
                        meta.push(fill(t.account_skin, &[name.trim_end_matches(".png")]));
                    }
                    ui.label(theme::muted(meta.join(" · ")).size(13.5));
                    if !me.roles.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for role in &me.roles {
                                let tone = match role.as_str() {
                                    "admin" => Tone::Accent,
                                    "host" => Tone::Mode,
                                    _ => Tone::Ok,
                                };
                                widgets::pill(ui, role, tone);
                            }
                        });
                    }
                });
                if let Ok(record) = &page.record {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for (value, label) in [
                            (record.played as u64, t.stat_played),
                            (record.wins as u64, t.stat_won),
                            (record.coins, t.stat_coins),
                        ] {
                            stat(ui, &value.to_string(), label);
                        }
                    });
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    let size = vec2(110.0, 36.0);
                    if me.staff()
                        && ui
                            .add(Button::new(t.admin).min_size(size).hint(t.admin_hint))
                            .clicked()
                    {
                        let _ = open::that(profile::ADMIN_URL);
                    }
                    if ui.add(Button::new(t.log_out).min_size(size)).clicked() {
                        log_out(app, &ctx);
                    }
                });
            });
        });
}

/// A number of the record, in a sunken slot.
fn stat(ui: &mut Ui, value: &str, label: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(86.0, 62.0), Sense::hover());
    let painter = ui.painter();
    widgets::bevel(
        painter,
        rect,
        c::INSET,
        c::LINE,
        Some(c::BEVEL_LO),
        Some(c::BEVEL_HI),
        false,
    );
    painter.text(
        pos2(rect.center().x, rect.top() + 22.0),
        Align2::CENTER_CENTER,
        value,
        theme::medium_font(20.0),
        c::ACCENT_HI,
    );
    painter.text(
        pos2(rect.center().x, rect.bottom() - 14.0),
        Align2::CENTER_CENTER,
        label,
        theme::body_font(12.0),
        c::MUTED,
    );
}

/// The small title of a group of rows.
fn group(ui: &mut Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .font(theme::medium_font(11.5))
            .color(c::FAINT),
    );
}

/// The width a row's buttons take, their gaps included.
fn buttons_width(ui: &Ui, buttons: &[(&str, Variant)]) -> f32 {
    buttons
        .iter()
        .map(|(label, _)| {
            ui.painter()
                .layout_no_wrap(label.to_string(), theme::display_font(13.0), c::FG)
                .size()
                .x
                + 26.0
        })
        .sum()
}

/// A row's buttons, from the right of `rect`, centred on `y`: the one clicked, if any.
fn row_buttons(
    ui: &mut Ui,
    right: f32,
    y: f32,
    buttons: &[(&str, Variant)],
    enabled: bool,
) -> Option<usize> {
    let mut x = right;
    let mut clicked = None;
    for (n, (label, variant)) in buttons.iter().enumerate().rev() {
        let width = ui
            .painter()
            .layout_no_wrap(label.to_string(), theme::display_font(13.0), c::FG)
            .size()
            .x
            + 20.0;
        let rect = Rect::from_min_size(pos2(x - width, y - 16.0), vec2(width, 32.0));
        x -= width + 6.0;
        let response = ui
            .add_enabled_ui(enabled, |ui| {
                ui.put(
                    rect,
                    Button::new(*label)
                        .variant(*variant)
                        .small()
                        .min_size(rect.size()),
                )
            })
            .inner;
        if response.clicked() {
            clicked = Some(n);
        }
    }
    clicked
}

/// The raised card of a row: its dot, its name (and level), its line; its texts stop `reserve`
/// before its right edge, where its buttons go. Its border lights up under the pointer, as every
/// row of the launcher. Returns the row's hover, for a tooltip.
fn paint_row(
    ui: &Ui,
    rect: Rect,
    reserve: f32,
    dot: Option<Dot>,
    name: &str,
    level: Option<u32>,
    line: &str,
) -> egui::Response {
    let row = ui.interact(
        rect,
        ui.scope_id().with(("account-row", name)),
        Sense::hover(),
    );
    let hover = super::motion::hover(ui.ctx(), row.id, row.hovered());
    let painter = ui.painter();
    widgets::bevel(
        painter,
        rect,
        c::SURFACE_2,
        super::motion::mix(c::LINE_STRONG, c::LINE_HOVER, hover),
        Some(c::BEVEL_HI),
        Some(c::BEVEL_LO),
        false,
    );
    let top = rect.top() + 28.0;
    let color = match dot {
        Some(Dot::Online) => c::OK_DOT,
        Some(Dot::Busy) => c::WARN_DOT,
        Some(Dot::Offline) | None => c::FAINT,
    };
    widgets::dot(painter, pos2(rect.left() + 18.0, top), color);
    let clip = painter.with_clip_rect(Rect::from_min_max(
        rect.min,
        pos2(rect.right() - reserve, rect.bottom()),
    ));
    let galley = painter.layout_no_wrap(name.to_string(), theme::medium_font(15.0), c::FG_STRONG);
    let name_width = galley.size().x;
    clip.galley(pos2(rect.left() + 34.0, top - 19.0), galley, c::FG_STRONG);
    if let Some(level) = level {
        clip.text(
            pos2(rect.left() + 34.0 + name_width + 8.0, top - 10.0),
            Align2::LEFT_CENTER,
            format!("◆{level}"),
            theme::medium_font(12.5),
            c::LINK,
        );
    }
    // A line too long for the row ends with an ellipsis
    let mut job = egui::text::LayoutJob::simple_singleline(
        line.to_string(),
        theme::body_font(13.0),
        c::MUTED,
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(
        (rect.right() - reserve - rect.left() - 34.0).max(0.0),
    );
    let galley = painter.layout_job(job);
    clip.galley(pos2(rect.left() + 34.0, top + 3.0), galley, c::MUTED);
    row
}

/// The friends' card.
fn friends_card(app: &mut App, ui: &mut Ui, width: f32, view: &Result<FriendsView, Failure>) {
    let t = app.t;
    let online = view
        .as_ref()
        .ok()
        .map(|v| fill(t.friends_online_count, &[&v.groups().0.len().to_string()]));
    card(ui, width, t.friends_title, online.as_deref(), |ui| {
        add_field(app, ui, view.as_ref().ok());
        message(app, ui, Section::Friends);
        ui.add_space(8.0);
        let view = match view {
            Ok(view) => view,
            Err(failure) => {
                let why = signin::failure_text(t, failure, &app.account.hub);
                ui.label(theme::danger(format!("{}: {why}", t.friends_failed)));
                return;
            }
        };
        tabs(app, ui, view);
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        match app.account.tab {
            FriendsTab::Friends => friends_tab(app, ui, view),
            FriendsTab::Requests => requests_tab(app, ui, view),
            FriendsTab::Blocked => blocked_tab(app, ui, view),
        }
        ui.add_space(16.0);
        ui.label(theme::faint(t.friends_foot).size(12.5));
    });
}

/// The field that sends a request, and its button.
fn add_field(app: &mut App, ui: &mut Ui, view: Option<&FriendsView>) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    let sending = matches!(app.account.action, Some((Action::SendRequest(_), _)));
    let mut send = false;
    ui.horizontal(|ui| {
        let button = if sending { t.sending } else { t.add_friend };
        let field = widgets::field(
            ui,
            &mut app.account.name,
            t.add_friend_placeholder,
            ui.available_width() - 100.0,
        );
        if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            send = true;
        }
        let can = !sending && !app.account.name.trim().is_empty() && view.is_some();
        if ui
            .add_enabled(
                can,
                Button::primary(button).min_size(vec2(92.0, field.rect.height())),
            )
            .clicked()
        {
            send = true;
        }
    });
    let wanted = app.account.name.trim().to_string();
    if !send || wanted.is_empty() || app.account.busy() {
        return;
    }
    let me = match &app.account.state {
        State::Ready(page) => page.me.username.clone(),
        _ => String::new(),
    };
    if wanted.eq_ignore_ascii_case(&me) {
        app.account.message = Some((Section::Friends, t.yourself.into(), true));
        return;
    }
    run(app, &ctx, Action::SendRequest(wanted));
}

fn tabs(app: &mut App, ui: &mut Ui, view: &FriendsView) {
    let t = app.t;
    let requests = view.requests();
    let labels = [
        (
            FriendsTab::Friends,
            fill(t.tab_friends_count, &[&view.friends.len().to_string()]),
        ),
        (
            FriendsTab::Requests,
            if requests > 0 {
                fill(t.tab_requests_count, &[&requests.to_string()])
            } else {
                t.tab_requests.to_string()
            },
        ),
        (FriendsTab::Blocked, t.tab_blocked.to_string()),
    ];
    let (strip, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
    ui.painter().rect_filled(
        Rect::from_min_max(pos2(strip.left(), strip.bottom() - 2.0), strip.max),
        0.0,
        c::LINE,
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(strip)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            for (tab, label) in labels {
                if widgets::tab(ui, &label, app.account.tab == tab).clicked() {
                    app.account.tab = tab;
                    app.account.open = None;
                }
                // The requests received wait for an answer: their number in a badge
                if tab == FriendsTab::Requests && !view.incoming.is_empty() {
                    ui.add_space(-12.0);
                    let count = view.incoming.len().to_string();
                    let galley =
                        ui.painter()
                            .layout_no_wrap(count, theme::medium_font(12.0), c::ACCENT_FG);
                    let size = vec2((galley.size().x + 10.0).max(20.0), 20.0);
                    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                    ui.painter().rect_filled(rect, 0.0, c::ACCENT);
                    ui.painter()
                        .galley(rect.center() - galley.size() / 2.0, galley, c::ACCENT_FG);
                }
            }
        },
    );
}

/// The empty state of a tab: what it is, and how it fills.
fn empty(ui: &mut Ui, title: &str, line: &str) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(title)
                .font(theme::medium_font(15.0))
                .color(c::FG),
        );
        ui.add_space(4.0);
        ui.label(theme::muted(line).size(13.5));
    });
    ui.add_space(24.0);
}

fn friends_tab(app: &mut App, ui: &mut Ui, view: &FriendsView) {
    let t = app.t;
    if view.friends.is_empty() {
        empty(ui, t.empty_friends, t.empty_friends_line);
        return;
    }
    let (online, offline) = view.groups();
    for (title, members) in [(t.group_online, online), (t.group_offline, offline)] {
        if members.is_empty() {
            continue;
        }
        group(ui, title);
        for friend in members {
            friend_row(app, ui, friend);
        }
    }
}

fn friend_row(app: &mut App, ui: &mut Ui, friend: &Friend) {
    let t = app.t;
    let open = app.account.open.as_deref() == Some(friend.account.as_str());
    let height = if open { 100.0 } else { 56.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let head = Rect::from_min_size(rect.min, vec2(rect.width(), 56.0));
    let response = ui.interact(
        head,
        egui::Id::unique(("account-friend", &friend.account)),
        Sense::click(),
    );
    let line = profile::presence_line(t, &app.account.names, &friend.presence);
    paint_row(
        ui,
        rect,
        40.0,
        Some(profile::dot(friend)),
        &friend.name,
        friend.level,
        &line,
    );
    let hover = super::motion::hover(ui.ctx(), response.id, response.hovered() && !open);
    let painter = ui.painter();
    if open {
        painter.rect_stroke(
            rect,
            0.0,
            egui::Stroke::new(2.0, c::ACCENT),
            egui::StrokeKind::Inside,
        );
    }
    widgets::focus_ring(ui, head, &response);
    painter.text(
        pos2(rect.right() - 22.0, head.center().y),
        Align2::CENTER_CENTER,
        if open { "−" } else { "+" },
        theme::display_font(16.0),
        super::motion::mix(c::MUTED, c::FG_STRONG, hover),
    );
    if response.clicked() {
        app.account.open = (!open).then(|| friend.account.clone());
    }
    if !open {
        return;
    }
    let y = rect.bottom() - 24.0;
    painter.text(
        pos2(rect.left() + 34.0, y),
        Align2::LEFT_CENTER,
        profile::friends_for(t, friend.friends_for_secs),
        theme::body_font(12.5),
        c::FAINT,
    );
    let buttons = [(t.remove, Variant::Plain), (t.block, Variant::Danger)];
    let enabled = !app.account.busy();
    match row_buttons(ui, rect.right() - 12.0, y, &buttons, enabled) {
        Some(0) => confirm_remove(app, friend.player()),
        Some(_) => confirm_block(app, friend.player()),
        None => {}
    }
}

fn confirm_remove(app: &mut App, player: Player) {
    let t = app.t;
    app.dialog = Some(Dialog::Confirm(Confirm {
        title: fill(t.remove_title, &[&player.name]),
        body: t.remove_body.into(),
        button: t.remove.into(),
        action: Action::Remove(player),
    }));
}

fn confirm_block(app: &mut App, player: Player) {
    let t = app.t;
    app.dialog = Some(Dialog::Confirm(Confirm {
        title: fill(t.block_title, &[&player.name]),
        body: t.block_body.into(),
        button: t.block.into(),
        action: Action::Block(player),
    }));
}

fn requests_tab(app: &mut App, ui: &mut Ui, view: &FriendsView) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    if view.requests() == 0 {
        empty(ui, t.empty_requests, t.empty_requests_line);
        return;
    }
    let enabled = !app.account.busy();
    if !view.incoming.is_empty() {
        group(ui, t.group_received);
        for request in &view.incoming {
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
            let line = fill(t.incoming_line, &[&i18n::ago_secs(t, request.sent_secs)]);
            let buttons = [
                (t.accept, Variant::Primary),
                (t.decline, Variant::Plain),
                (t.block, Variant::Danger),
            ];
            let reserve = buttons_width(ui, &buttons) + 16.0;
            let row = paint_row(
                ui,
                rect,
                reserve,
                Some(Dot::Online),
                &request.player.name,
                None,
                &line,
            );
            sent_tip(t, row, request.sent_secs);
            let player = request.player.clone();
            match row_buttons(ui, rect.right() - 12.0, rect.center().y, &buttons, enabled) {
                Some(0) => run(app, &ctx, Action::Accept(player)),
                Some(1) => run(app, &ctx, Action::Decline(player)),
                Some(_) => confirm_block(app, player),
                None => {}
            }
        }
    }
    if !view.outgoing.is_empty() {
        group(ui, t.group_sent);
        for request in &view.outgoing {
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
            let line = fill(t.outgoing_line, &[&i18n::ago_secs(t, request.sent_secs)]);
            let buttons = [(t.cancel, Variant::Plain)];
            let reserve = buttons_width(ui, &buttons) + 16.0;
            let row = paint_row(ui, rect, reserve, None, &request.player.name, None, &line);
            sent_tip(t, row, request.sent_secs);
            if row_buttons(ui, rect.right() - 12.0, rect.center().y, &buttons, enabled).is_some() {
                run(app, &ctx, Action::Cancel(request.player.clone()));
            }
        }
    }
}

/// The full date of a request sent `secs` ago, under the pointer.
fn sent_tip(t: &i18n::Texts, row: egui::Response, secs: u64) {
    let at = crate::config::now().saturating_sub(secs);
    widgets::tip(row, &i18n::full_date(t, at));
}

fn blocked_tab(app: &mut App, ui: &mut Ui, view: &FriendsView) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    if view.blocked.is_empty() {
        empty(ui, t.empty_blocked, t.empty_blocked_line);
        return;
    }
    let enabled = !app.account.busy();
    for player in &view.blocked {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
        let buttons = [(t.unblock, Variant::Plain)];
        let reserve = buttons_width(ui, &buttons) + 16.0;
        paint_row(ui, rect, reserve, None, &player.name, None, t.blocked_line);
        if row_buttons(ui, rect.right() - 12.0, rect.center().y, &buttons, enabled).is_some() {
            run(app, &ctx, Action::Unblock(player.clone()));
        }
    }
}

fn settings_card(app: &mut App, ui: &mut Ui, width: f32, settings: Settings) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    card(ui, width, t.friend_settings, None, |ui| {
        let mut next = settings;
        ui.add_enabled_ui(!app.account.busy(), |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            widgets::check(ui, &mut next.accept_requests, t.accept_requests);
            widgets::check(ui, &mut next.appear_offline, t.appear_offline);
        });
        ui.add_space(8.0);
        ui.label(theme::faint(t.appear_offline_note).size(12.5));
        message(app, ui, Section::Settings);
        if next != settings {
            run(app, &ctx, Action::Settings(next));
        }
    });
}

fn cloud_card(app: &mut App, ui: &mut Ui, width: f32, cloud: &Result<CloudList, Failure>) {
    let t = app.t;
    let ctx = ui.ctx().clone();
    let language = app.language();
    let count = cloud.as_ref().ok().map(|cloud| {
        fill(
            t.cloud_count,
            &[
                &cloud.worlds.len().to_string(),
                &cloud.limits.max_worlds.to_string(),
            ],
        )
    });
    card(ui, width, t.cloud_title, count.as_deref(), |ui| {
        let cloud = match cloud {
            Ok(cloud) => cloud,
            Err(failure) => {
                let why = signin::failure_text(t, failure, &app.account.hub);
                ui.label(theme::danger(format!("{}: {why}", t.cloud_failed)));
                return;
            }
        };
        if cloud.worlds.is_empty() {
            ui.label(theme::muted(if cloud.can_upload {
                t.cloud_none
            } else {
                t.cloud_admins_only
            }));
        }
        ui.spacing_mut().item_spacing.y = 4.0;
        let enabled = !app.account.busy() && app.account.download.is_none();
        for world in &cloud.worlds {
            let mut about = vec![
                theme::size(world.size, language),
                i18n::ago(t, world.uploaded_at),
            ];
            about.extend(world.device.clone());
            if world.backup.is_some() {
                about.push(t.backup_kept.into());
            }
            let about = about.join(" · ");
            let inner = ui.available_width() - 28.0;
            let about_galley = ui
                .painter()
                .layout(about, theme::body_font(13.0), c::MUTED, inner);
            let height = 12.0 + 20.0 + about_galley.size().y + 8.0 + 32.0 + 12.0;
            let (rect, card) =
                ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            let hover = super::motion::hover(ui.ctx(), card.id, card.hovered());
            widgets::tip(card, &i18n::full_date(t, world.uploaded_at));
            let painter = ui.painter();
            widgets::bevel(
                painter,
                rect,
                c::SURFACE_2,
                super::motion::mix(c::LINE_STRONG, c::LINE_HOVER, hover),
                Some(c::BEVEL_HI),
                Some(c::BEVEL_LO),
                false,
            );
            painter.with_clip_rect(rect.shrink(4.0)).text(
                pos2(rect.left() + 14.0, rect.top() + 12.0),
                Align2::LEFT_TOP,
                &world.name,
                theme::medium_font(15.0),
                c::FG_STRONG,
            );
            painter.galley(
                pos2(rect.left() + 14.0, rect.top() + 34.0),
                about_galley,
                c::MUTED,
            );
            let downloading = app
                .account
                .download
                .as_ref()
                .is_some_and(|(id, _)| *id == world.id);
            let label = if downloading {
                t.downloading_world
            } else {
                t.download
            };
            let buttons = [(label, Variant::Plain), (t.delete, Variant::Danger)];
            // At the left, under the name, as the site's
            let widths = buttons_width(ui, &buttons);
            let y = rect.bottom() - 28.0;
            match row_buttons(ui, rect.left() + 14.0 + widths, y, &buttons, enabled) {
                Some(0) => {
                    let folders = source(app).folders;
                    let (id, name) = (world.id.clone(), world.name.clone());
                    app.account.download = Some((
                        world.id.clone(),
                        Job::spawn(&ctx, move || match friends::read_account(&folders) {
                            Some(account) => profile::download_world(&account, &id, &name),
                            None => Err(t.not_signed_in.to_string()),
                        }),
                    ));
                }
                Some(_) => {
                    app.dialog = Some(Dialog::Confirm(Confirm {
                        title: fill(t.delete_world_title, &[&world.name]),
                        body: t.delete_world_body.into(),
                        button: t.delete.into(),
                        action: Action::DeleteWorld {
                            id: world.id.clone(),
                            name: world.name.clone(),
                        },
                    }));
                }
                None => {}
            }
        }
        message(app, ui, Section::Cloud);
        ui.add_space(12.0);
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), Sense::hover());
        widgets::progress(ui.painter(), bar, cloud.limits.used());
        ui.add_space(4.0);
        ui.label(
            theme::faint(fill(
                t.cloud_used,
                &[
                    &theme::size(cloud.limits.used_bytes, language),
                    &theme::size(cloud.limits.max_total_bytes, language),
                ],
            ))
            .size(12.5),
        );
    });
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;
    use crate::{
        config::{Config, Worlds},
        paths::Layout,
        profile::Me,
    };

    /// The launcher on a folder of its own, no installation on the game's default one.
    fn app(dir: &std::path::Path) -> App {
        let mut config = Config::default();
        for installation in &mut config.installations {
            installation.worlds = Worlds::Own;
        }
        App::idle(Layout::new(dir), config)
    }

    fn page() -> Page {
        let failed = || Failure::Unreachable;
        Page {
            me: Me {
                username: "Alice".into(),
                roles: Vec::new(),
                created_at: 0,
            },
            record: Err(failed()),
            friends: Err(failed()),
            cloud: Err(failed()),
        }
    }

    #[test]
    fn a_page_read_before_the_log_out_does_not_show_the_account_again() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = app(dir.path());
        let ctx = egui::Context::default();
        let (sender, receiver) = mpsc::channel();
        app.account.state = State::Ready(Box::new(page()));
        app.account.job = Some(Job { receiver });
        log_out(&mut app, &ctx);
        let _ = sender.send((Ok(page()), GameNames::default(), None));
        poll(&mut app, &ctx);
        assert_eq!(app.account.state, State::SignedOut);
    }

    #[test]
    fn the_page_asks_for_no_frame_while_the_friends_are_being_read() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = app(dir.path());
        app.page = super::super::Page::Account;
        app.account.state = State::Ready(Box::new(page()));
        app.account.read = Instant::now().checked_sub(FRIENDS_EVERY);
        assert!(app.account.read.is_some());
        let (_sender, receiver) = mpsc::channel();
        app.account.friends_job = Some(Job { receiver });

        let ctx = egui::Context::default();
        let mut asked = true;
        // egui asks for the first frames by itself
        for _ in 0..5 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                poll(&mut app, ui.ctx());
            });
            output.textures_delta.clear();
            asked = output
                .viewport_output
                .values()
                .any(|viewport| viewport.repaint_delay.is_zero());
        }
        assert!(!asked);
    }
}
