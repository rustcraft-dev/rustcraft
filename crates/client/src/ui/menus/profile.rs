//! The profile of the player on the official network (`ServerToClientMessage::Profile`): its
//! Braise level and experience, its shards, its rounds and wins, the crown of a Game Night, the
//! title it wears, its records by game and its rivals. The key of
//! `GameAction::OpenProfile` (J) asks the server for it (`/profile`, which the chat takes too),
//! and the answer opens the screen; the key, Escape or Back close it.
//!
//! The levels of the players the server sends (`PlayerLevels`) show before their names, on the
//! name plates and in the group panel.

use std::collections::HashMap;

use accesskit::{NodeId, Role};
use bevy::{
    a11y::AccessibilityNode,
    input_focus::{tab_navigation::TabGroup, AutoFocus, InputFocus},
    prelude::*,
    ui_widgets::{observe, Activate},
};
use rustcraft_protocol::progression::LevelProgress;
use shared::messages::{GameBestView, PlayerId, ProfileView, RecordView, RivalView};

use crate::i18n::{tr, trf};
use crate::input::data::GameAction;
use crate::input::keyboard::is_action_just_pressed;
use crate::network::session::SessionOrigin;
use crate::state::{GameSet, GameState, KeyMap};
use crate::ui::assets::{FONT_PATH, MONO_FONT_PATH};
use crate::ui::hud::chat::ChatOpensOver;
use crate::ui::hud::round_intro::{EMBER, FROST, GOLD};
use crate::ui::hud::waiting_room::with_escape;
use crate::ui::hud::waiting_room::WaitingRoomCommand;
use crate::ui::hud::{UIMode, UiDialog};
use crate::ui::menus::game_night::CROWN;
use crate::ui::theme;
use crate::ui::widgets::button::{button, ButtonVariant};
use crate::ui::widgets::focus::{keep_focus_inside, release_focus};
use crate::ui::widgets::hints::{hint_bar, Hint, HINT_BAR_HEIGHT};
use crate::ui::widgets::list::{spawn_list_card, spawn_scroll_list, WheelStep};
use crate::ui::widgets::progress::{progress_bar_filled, ProgressBar};
use crate::ui::widgets::tabs::{spawn_tabs, TabButton, TabChange, Tabs, TabsOnArrows};
use crate::ui::widgets::{raised_bevel, sunken_bevel};

/// The mark of a Braise level, before its number: a character of both fonts.
pub const LEVEL_MARK: &str = "♦";

/// `/profile`: the server answers with the profile of the player.
pub const PROFILE_COMMAND: WaitingRoomCommand = WaitingRoomCommand("profile");

pub const PROFILE_TITLE: &str = "profile.title";

const HINTS: [Hint; 4] = [
    Hint {
        keys: "Tab",
        action: "Move",
    },
    Hint {
        keys: "←→",
        action: "Tabs",
    },
    Hint {
        keys: "↑↓",
        action: "Scroll",
    },
    Hint {
        keys: "Esc",
        action: "Back",
    },
];

/// Those of the settings.
const PANEL_WIDTH: f32 = 720.0;
const PANEL_HEIGHT: f32 = 620.0;
/// The games, in the order the records show; a game not here comes after them.
const GAME_ORDER: [&str; 5] = ["replica", "wall", "floor", "course", "arena"];

/// The Braise level of each player the server knows one of: the players of the official
/// network.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct PlayerLevels(pub HashMap<PlayerId, u32>);

/// The profile the server sent last, which opens the screen.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Profile(pub Option<ProfileView>);

/// A level as it shows before a name: `♦7`.
pub fn level_label(level: u32) -> String {
    format!("{LEVEL_MARK}{level}")
}

/// The name of a game, for the records.
pub fn game_name(game: &str) -> String {
    tr(&format!("{game}.name")).to_string()
}

/// A record as it reads: a time `1:05.3`, `50 points`, `7 wins`.
pub fn record_text(record: RecordView) -> String {
    match record {
        RecordView::Time(ms) => duration(ms),
        RecordView::Score(score) => trf("hall.score", &[("score", &score)]),
        RecordView::Wins(wins) => trf("hall.wins", &[("wins", &wins)]),
    }
}

/// A time in milliseconds as `1:05.3`.
pub fn duration(ms: u64) -> String {
    let tenths = ms / 100;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

/// Forgets the levels and the profile of an earlier session.
pub fn forget_progression(mut levels: ResMut<PlayerLevels>, mut profile: ResMut<Profile>) {
    levels.0.clear();
    profile.0 = None;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProfileTab {
    Overview,
    Records,
    Rivals,
}

impl ProfileTab {
    pub const ALL: [ProfileTab; 3] = [
        ProfileTab::Overview,
        ProfileTab::Records,
        ProfileTab::Rivals,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ProfileTab::Overview => tr("profile.overview"),
            ProfileTab::Records => tr("profile.records"),
            ProfileTab::Rivals => tr("profile.rivals"),
        }
    }
}

/// The root of the screen.
#[derive(Component)]
pub struct ProfileRoot;

/// The content of the current tab, spawned again when the player chooses another one, or when
/// a new profile comes.
#[derive(Component)]
struct ProfilePanel {
    tab: ProfileTab,
}

/// A request to close the screen, on its root, applied in `PostUpdate`.
#[derive(Component)]
struct CloseProfile;

pub fn profile_plugin(app: &mut App) {
    app.init_resource::<PlayerLevels>()
        .init_resource::<Profile>()
        .add_systems(
            Update,
            (
                profile_key.after(GameSet::UiMode),
                show_profile.run_if(resource_changed::<Profile>),
            )
                .chain()
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(PostUpdate, close_profile);
}

/// Whether the session is on the official network, where players have a profile.
pub fn on_the_network(origin: Option<&SessionOrigin>) -> bool {
    matches!(
        origin,
        Some(SessionOrigin::Server {
            network: Some(_),
            ..
        })
    )
}

/// The key of `GameAction::OpenProfile` asks the server for the profile during gameplay on the
/// official network, and closes the screen; Escape closes it too.
pub fn profile_key(
    keys: Res<ButtonInput<KeyCode>>,
    key_map: Res<KeyMap>,
    ui_mode: Res<UIMode>,
    origin: Option<Res<SessionOrigin>>,
    roots: Query<Entity, With<ProfileRoot>>,
    mut sent: MessageWriter<WaitingRoomCommand>,
    mut commands: Commands,
) {
    let key = is_action_just_pressed(GameAction::OpenProfile, &keys, &key_map);
    if let Ok(root) = roots.single() {
        let escape = is_action_just_pressed(GameAction::Escape, &keys, &key_map);
        // the chat open over it takes the letters and Escape
        if (key || escape) && *ui_mode != UIMode::Typing {
            commands.entity(root).insert(CloseProfile);
        }
    } else if key && *ui_mode == UIMode::Closed && on_the_network(origin.as_deref()) {
        sent.write(PROFILE_COMMAND);
    }
}

/// Opens the screen when a profile comes, or shows the new one in the tab open.
fn show_profile(
    profile: Res<Profile>,
    roots: Query<(), With<ProfileRoot>>,
    panels: Query<(Entity, &ProfilePanel)>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    let Some(view) = &profile.0 else {
        return;
    };
    if roots.is_empty() {
        // asked from the Hall of Records: on the Carnet des rivalités
        let tab = if view.open_rivals {
            ProfileTab::ALL.len() - 1
        } else {
            0
        };
        spawn_profile(&mut commands, &assets, view, tab);
        return;
    }
    for (panel, shown) in &panels {
        fill(&mut commands, panel, shown.tab, view, &assets);
    }
}

fn text(content: impl Into<String>, size: f32, color: Color, font: &Handle<Font>) -> impl Bundle {
    (
        Text::new(content),
        crate::ui::fonts::reading_font(font, size),
        TextColor(color),
        Pickable::IGNORE,
    )
}

/// The screen, on the tab `tab`.
fn spawn_profile(commands: &mut Commands, assets: &AssetServer, view: &ProfileView, tab: usize) {
    let font: Handle<Font> = assets.load(FONT_PATH);
    let root = commands
        .spawn((
            ProfileRoot,
            ChatOpensOver,
            UiDialog,
            AccessibilityNode(accesskit::Node::new(Role::Dialog)),
            AccessibleLabel::new(tr(PROFILE_TITLE)),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect {
                    top: px(theme::space_xl()),
                    bottom: px(HINT_BAR_HEIGHT + theme::space_xl()),
                    left: px(theme::space_l()),
                    right: px(theme::space_l()),
                },
                ..default()
            },
            BackgroundColor(theme::bevel_lo().with_alpha(0.7)),
            Visibility::Visible,
            // as the Codex, over the HUD and the results
            GlobalZIndex(6),
            TabGroup::modal(),
            DespawnOnExit(GameState::Game),
        ))
        .id();
    let panel = commands
        .spawn((
            Node {
                width: px(PANEL_WIDTH),
                max_width: percent(100),
                height: px(PANEL_HEIGHT),
                max_height: percent(100),
                flex_direction: FlexDirection::Column,
                row_gap: px(theme::space_m()),
                padding: UiRect::all(px(theme::space_l())),
                border: UiRect::all(px(theme::bevel_width())),
                ..default()
            },
            BackgroundColor(theme::panel()),
            raised_bevel(),
            ChildOf(root),
        ))
        .id();
    let title = if view.crown {
        format!("{CROWN} {}", view.name)
    } else {
        view.name.clone()
    };
    commands.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Baseline,
            ..default()
        },
        ChildOf(panel),
        children![
            text(
                title,
                theme::font_xl(),
                if view.crown { GOLD } else { theme::text() },
                &font
            ),
            text(tr(PROFILE_TITLE), theme::font_m(), theme::muted(), &font),
        ],
    ));
    let labels = ProfileTab::ALL.map(ProfileTab::label);
    let tabs = Tabs {
        label: tr(PROFILE_TITLE),
        tabs: &labels,
        selected: tab,
    };
    let bar = spawn_tabs(commands, &tabs, font.clone());
    commands
        .entity(bar)
        .insert((AutoFocus, TabsOnArrows, ChildOf(panel)))
        .observe(show_tab);
    commands.spawn((
        ProfilePanel {
            tab: ProfileTab::ALL[tab],
        },
        AccessibilityNode(accesskit::Node::new(Role::TabPanel)),
        Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            min_height: px(0),
            row_gap: px(theme::space_m()),
            ..default()
        },
        ChildOf(panel),
    ));
    commands.spawn((
        Node::default(),
        ChildOf(panel),
        children![(
            button(
                &with_escape(tr("common.back")),
                ButtonVariant::Default,
                font.clone()
            ),
            observe(move |_: On<Activate>, mut commands: Commands| {
                commands.entity(root).insert(CloseProfile);
            }),
        )],
    ));
    commands.spawn((
        hint_bar(&HINTS, font, assets.load(MONO_FONT_PATH)),
        ChildOf(root),
    ));
    keep_focus_inside(commands, root, Some(bar));
    commands.trigger(TabChange {
        entity: bar,
        index: tab,
    });
}

/// Shows the chosen tab, which labels its panel.
fn show_tab(
    change: On<TabChange>,
    panel: Single<(Entity, &mut ProfilePanel, &mut AccessibilityNode)>,
    tabs: Query<(Entity, &TabButton, &ChildOf)>,
    profile: Res<Profile>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    let (entity, mut panel, mut node) = panel.into_inner();
    panel.tab = ProfileTab::ALL[change.index];
    node.set_label(panel.tab.label());
    if let Some((button, ..)) = tabs.iter().find(|(_, button, child_of)| {
        button.0 == change.index && child_of.parent() == change.entity
    }) {
        node.set_labelled_by(vec![NodeId(button.to_bits())]);
    }
    if let Some(view) = &profile.0 {
        fill(&mut commands, entity, panel.tab, view, &assets);
    }
}

fn fill(
    commands: &mut Commands,
    panel: Entity,
    tab: ProfileTab,
    view: &ProfileView,
    assets: &AssetServer,
) {
    commands.entity(panel).despawn_related::<Children>();
    let font: Handle<Font> = assets.load(FONT_PATH);
    match tab {
        ProfileTab::Overview => spawn_overview(commands, panel, view, &font),
        ProfileTab::Records => spawn_records(commands, panel, view, &font),
        ProfileTab::Rivals => spawn_rivals(commands, panel, view, &font),
    }
}

/// A sunken row: `label` at the left, `value` at the right.
fn spawn_row(
    commands: &mut Commands,
    parent: Entity,
    label: impl Into<String>,
    value: impl Into<String>,
    value_colour: Color,
    font: &Handle<Font>,
) -> Entity {
    commands
        .spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Baseline,
                column_gap: px(theme::space_m()),
                padding: UiRect::axes(px(theme::space_m()), px(theme::space_s())),
                border: UiRect::all(px(theme::bevel_width())),
                ..default()
            },
            BackgroundColor(theme::slot()),
            sunken_bevel(),
            ChildOf(parent),
            children![
                text(label, theme::font_m(), theme::muted(), font),
                text(value, theme::font_m(), value_colour, font),
            ],
        ))
        .id()
}

/// A cell of the overview: `label` over `value`.
fn spawn_cell(
    commands: &mut Commands,
    parent: Entity,
    label: impl Into<String>,
    value: impl Into<String>,
    value_colour: Color,
    font: &Handle<Font>,
) {
    commands.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            flex_basis: px(0),
            flex_grow: 1.0,
            row_gap: px(theme::space_xs()),
            padding: UiRect::axes(px(theme::space_m()), px(theme::space_s())),
            border: UiRect::all(px(theme::bevel_width())),
            ..default()
        },
        BackgroundColor(theme::slot()),
        sunken_bevel(),
        ChildOf(parent),
        children![
            text(label, theme::font_s(), theme::muted(), font),
            text(value, theme::font_m(), value_colour, font),
        ],
    ));
}

/// The level and its bar, the shards, the rounds, the crown and the title worn.
fn spawn_overview(commands: &mut Commands, panel: Entity, view: &ProfileView, font: &Handle<Font>) {
    let level = LevelProgress::of(view.xp);
    commands.spawn((
        Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Baseline,
            ..default()
        },
        ChildOf(panel),
        children![
            text(
                trf(
                    "profile.level",
                    &[("mark", &LEVEL_MARK), ("level", &level.level)]
                ),
                theme::font_l(),
                EMBER,
                font
            ),
            text(
                trf(
                    "profile.xp",
                    &[("into", &level.into), ("step", &level.step)]
                ),
                theme::font_s(),
                theme::muted(),
                font
            ),
        ],
    ));
    commands
        .spawn((
            progress_bar_filled(tr("profile.xp_bar"), theme::experience()),
            ChildOf(panel),
        ))
        .insert(ProgressBar(level.fraction()));
    // the shards, the rounds and the crown, side by side
    let cells = commands
        .spawn((
            Node {
                column_gap: px(theme::space_s()),
                ..default()
            },
            ChildOf(panel),
        ))
        .id();
    spawn_cell(
        commands,
        cells,
        tr("profile.shards"),
        view.shards.to_string(),
        GOLD,
        font,
    );
    spawn_cell(
        commands,
        cells,
        tr("profile.rounds"),
        trf(
            "profile.rounds_value",
            &[("played", &view.played), ("wins", &view.wins)],
        ),
        theme::text(),
        font,
    );
    if view.crown {
        spawn_cell(commands, cells, tr("profile.crown"), CROWN, GOLD, font);
    }
    // the title worn, from the Workshop
    if let Some(title) = view.looks.title.as_deref() {
        spawn_cell(
            commands,
            cells,
            tr("profile.title_worn"),
            tr(&format!("cosmetic.{title}")),
            FROST,
            font,
        );
    }
}

/// The records, a row by game played.
fn spawn_records(commands: &mut Commands, panel: Entity, view: &ProfileView, font: &Handle<Font>) {
    let mut games: Vec<&GameBestView> = view.games.iter().collect();
    let place = |game: &str| {
        GAME_ORDER
            .iter()
            .position(|g| *g == game)
            .unwrap_or(usize::MAX)
    };
    games.sort_by_key(|game| place(&game.game));
    if games.is_empty() {
        commands.spawn((
            text(
                tr("profile.no_records"),
                theme::font_s(),
                theme::muted(),
                font,
            ),
            ChildOf(panel),
        ));
    }
    for game in games {
        let mut value = trf(
            "profile.rounds_value",
            &[("played", &game.played), ("wins", &game.wins)],
        );
        if let Some(ms) = game.best_time_ms {
            value = format!(
                "{value} · {}",
                trf("profile.best_time", &[("time", &duration(ms))])
            );
        } else if let Some(score) = game.best_score {
            value = format!(
                "{value} · {}",
                trf("profile.best_score", &[("score", &score)])
            );
        }
        spawn_row(
            commands,
            panel,
            game_name(&game.game),
            value,
            theme::text(),
            font,
        );
    }
}

/// What the rounds with a rival say under its name: the bête noire, the streak running.
pub fn rival_line(rival: &RivalView) -> String {
    let mut parts = Vec::new();
    if rival.nemesis {
        parts.push(tr("profile.nemesis").to_string());
    }
    match rival.streak {
        n if n > 1 => parts.push(trf("profile.streak_wins", &[("n", &n)])),
        n if n < -1 => parts.push(trf("profile.streak_losses", &[("n", &-n)])),
        _ => {}
    }
    parts.join(" · ")
}

/// The Carnet des rivalités: a card by rival, those met most first, its rounds won and lost,
/// its streak, and the bests of both in the games both played.
fn spawn_rivals(commands: &mut Commands, panel: Entity, view: &ProfileView, font: &Handle<Font>) {
    let intro = if view.rivals.is_empty() {
        "profile.no_rivals"
    } else {
        "profile.rivals_intro"
    };
    commands.spawn((
        text(tr(intro), theme::font_s(), theme::muted(), font),
        ChildOf(panel),
    ));
    if view.rivals.is_empty() {
        return;
    }
    let parts = spawn_scroll_list(commands, WheelStep::Item);
    commands.entity(parts.frame).insert(ChildOf(panel));
    commands.entity(parts.list).insert((
        AccessibilityNode(accesskit::Node::new(Role::List)),
        AccessibleLabel::new(ProfileTab::Rivals.label()),
    ));
    for rival in &view.rivals {
        let card = spawn_list_card(commands, parts.list, &rival.name);
        commands
            .entity(card)
            .entry::<Node>()
            .and_modify(|mut node| {
                node.flex_direction = FlexDirection::Column;
                node.align_items = AlignItems::Stretch;
                node.row_gap = px(theme::space_xs());
            });
        let score = trf(
            "profile.rival_score",
            &[
                ("wins", &rival.wins),
                ("losses", &rival.losses),
                ("rounds", &rival.rounds),
            ],
        );
        let colour = if rival.nemesis { EMBER } else { theme::text() };
        commands.spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Baseline,
                column_gap: px(theme::space_m()),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(card),
            children![
                text(rival.name.clone(), theme::font_m(), colour, font),
                text(score, theme::font_s(), theme::text(), font),
            ],
        ));
        let line = rival_line(rival);
        if !line.is_empty() {
            let tint = if rival.streak > 1 { GOLD } else { EMBER };
            commands.spawn((text(line, theme::font_s(), tint, font), ChildOf(card)));
        }
        for (game, mine, theirs) in &rival.bests {
            let best = trf(
                "profile.best_vs",
                &[
                    ("game", &game_name(game)),
                    ("mine", &record_text(*mine)),
                    ("theirs", &record_text(*theirs)),
                ],
            );
            commands.spawn((
                text(best, theme::font_s(), theme::muted(), font),
                ChildOf(card),
            ));
        }
    }
}

/// Closes the screen.
fn close_profile(
    roots: Query<Entity, (With<ProfileRoot>, With<CloseProfile>)>,
    mut focus: ResMut<InputFocus>,
    parents: Query<&ChildOf>,
    mut commands: Commands,
) {
    for root in &roots {
        release_focus(root, &mut focus, &parents);
        commands.entity(root).despawn();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A player at level 7 who won a Game Night and wears a title.
    pub(crate) fn profile() -> ProfileView {
        ProfileView {
            name: "Camille".to_string(),
            xp: 1300,
            shards: 245,
            played: 42,
            wins: 13,
            crown: true,
            games: vec![
                GameBestView {
                    game: "course".to_string(),
                    played: 9,
                    wins: 3,
                    best_score: None,
                    best_time_ms: Some(83_400),
                },
                GameBestView {
                    game: "replica".to_string(),
                    played: 20,
                    wins: 7,
                    best_score: Some(5),
                    best_time_ms: None,
                },
            ],
            cosmetics: vec!["trail_frost".to_string(), "title_spark".to_string()],
            looks: shared::messages::LooksView {
                title: Some("title_spark".to_string()),
                ..Default::default()
            },
            rivals: vec![
                RivalView {
                    name: "Audran".to_string(),
                    rounds: 23,
                    wins: 9,
                    losses: 13,
                    streak: -3,
                    nemesis: true,
                    bests: vec![
                        (
                            "course".to_string(),
                            RecordView::Time(83_400),
                            RecordView::Time(79_100),
                        ),
                        (
                            "replica".to_string(),
                            RecordView::Score(5),
                            RecordView::Score(4),
                        ),
                    ],
                },
                RivalView {
                    name: "Bea".to_string(),
                    rounds: 6,
                    wins: 4,
                    losses: 2,
                    streak: 2,
                    nemesis: false,
                    bests: vec![],
                },
            ],
            open_rivals: false,
        }
    }

    #[test]
    fn the_texts_of_a_record_and_a_rival() {
        crate::i18n::in_language(crate::i18n::Language::English, || {
            assert_eq!(duration(83_400), "1:23.4");
            assert_eq!(level_label(7), "♦7");
            let [nemesis, friend] = &profile().rivals[..] else {
                panic!()
            };
            assert_eq!(rival_line(nemesis), "Bête noire · 3 lost in a row");
            assert_eq!(rival_line(friend), "2 won in a row");
            assert_eq!(record_text(RecordView::Score(5)), "5 points");
        });
    }

    /// The texts of the tab `tab` of `view`.
    fn tab_texts(view: ProfileView, tab: usize) -> Vec<String> {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Font>()
            .init_resource::<InputFocus>()
            .insert_resource(Profile(Some(view)));
        crate::i18n::on_the_test_thread(&mut app);
        app.world_mut().commands().queue(move |world: &mut World| {
            let assets = world.resource::<AssetServer>().clone();
            let view = world.resource::<Profile>().0.clone().unwrap();
            spawn_profile(&mut world.commands(), &assets, &view, tab);
            world.flush();
        });
        app.update();
        crate::ui::hud::texts_under::<ProfileRoot>(app.world_mut())
    }

    #[test]
    fn the_overview_shows_the_title_worn_only_when_one_is() {
        let title = tr("cosmetic.title_spark").to_string();
        assert!(tab_texts(profile(), 0).contains(&title));
        let bare = ProfileView {
            looks: Default::default(),
            ..profile()
        };
        let texts = tab_texts(bare, 0);
        assert!(!texts.contains(&title));
        assert!(!texts.iter().any(|text| text == tr("profile.title_worn")));
    }

    #[test]
    #[cfg_attr(not(target_os = "linux"), ignore = "needs lavapipe")]
    fn the_golden_of_the_profile() {
        // One app for every tab: the profile spawned again on each, as a click on a tab does
        let mut golden = crate::ui::golden::UiGolden::new();
        golden.world_mut().init_resource::<InputFocus>();
        golden.world_mut().insert_resource(Profile(Some(profile())));
        for (tab, name) in [
            (0, "profile_overview"),
            (1, "profile_records"),
            (2, "profile_rivals"),
        ] {
            golden
                .world_mut()
                .commands()
                .queue(move |world: &mut World| {
                    let shown: Vec<Entity> = world
                        .query_filtered::<Entity, With<ProfileRoot>>()
                        .iter(world)
                        .collect();
                    for root in shown {
                        world.entity_mut(root).despawn();
                    }
                    let assets = world.resource::<AssetServer>().clone();
                    let view = world.resource::<Profile>().0.clone().unwrap();
                    spawn_profile(&mut world.commands(), &assets, &view, tab);
                    world.flush();
                });
            golden.world_mut().flush();
            golden.world_mut().resource_mut::<InputFocus>().clear();
            golden.run_system(crate::ui::widgets::progress::fill_progress_bars);
            golden.wait_for_fonts();
            golden.frames(1);
            golden.assert_matches(name);
        }
    }
}
