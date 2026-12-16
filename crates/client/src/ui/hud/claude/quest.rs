//! The quest card of a body of Claude that plays a goal by itself (`ClaudeNews::Quest`), in the
//! top-right column under the badges: the goal, the last steps ticked, the step under way with
//! how it goes, the next ones, the need the body sees to first, and its health, food, the wear of
//! the tool in hand and its torches. For the whole game (`body_goal finish`), the stages of the
//! route in place of the steps, the one under way with what it does, the deaths and the time. It stays a little once the goal is reached or given up.
//!
//! Also the ghost of the build a body lays (`ClaudeNews::Ghost`): each block it still lays, a pale
//! orange cube on `CLAUDE_LAYER`, hidden as soon as the world holds it.

use bevy::camera::visibility::RenderLayers;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use shared::claude::{GhostCell, Quest, QuestRoute, QuestState};
use shared::players::game_mode::MAX_HEALTH;
use shared::players::hunger::MAX_FOOD;
use web_time::{Duration, Instant};

use super::builders::CLAUDE_ORANGE;
use super::{spawn_cut, text};
use crate::i18n::{tr, trf};
use crate::render_layers::CLAUDE_LAYER;
use crate::state::GameState;
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::corner::TopRightColumn;
use crate::ui::theme;
use crate::ui::widgets::progress::progress_bar_filled;
use crate::world::ClientWorldMap;

/// The width of the card, that of the badges.
const WIDTH: f32 = 260.0;
/// How long the card stays once its goal is reached or given up.
const LINGER: Duration = Duration::from_secs(8);
/// The steps done shown above the one under way, and the steps after it.
const DONE_SHOWN: usize = 2;
const NEXT_SHOWN: usize = 3;
/// The side of the box of a step.
const BOX: f32 = 10.0;
/// The height of a gauge.
const GAUGE: f32 = 6.0;
/// How often the ghost looks at which of its blocks are laid, in frames.
const GHOST_EVERY: u32 = 10;

/// The quest the server told last, and since when it ended.
#[derive(Resource, Default)]
pub struct ClaudeQuest {
    pub quest: Option<Quest>,
    ended: Option<Instant>,
    /// Whether the card shows what `quest` says.
    shown: bool,
}

impl ClaudeQuest {
    /// Takes the quest the server told.
    pub fn receive(&mut self, quest: Option<Quest>, now: Instant) {
        let ended = quest.as_ref().is_some_and(|quest| {
            matches!(quest.state, QuestState::Reached | QuestState::Impossible)
        });
        self.ended = match (ended, self.ended) {
            (true, Some(since)) => Some(since),
            (true, None) => Some(now),
            (false, _) => None,
        };
        self.quest = quest;
        self.shown = false;
    }

    /// The quest the card shows at `now`, if any.
    fn showing(&self, now: Instant) -> Option<&Quest> {
        let lingered = self
            .ended
            .is_some_and(|since| now.duration_since(since) > LINGER);
        self.quest
            .as_ref()
            .filter(|quest| quest.state != QuestState::Stopped && !lingered)
    }
}

/// The blocks the build of a body still lays, as the server told them.
#[derive(Resource, Default)]
pub struct ClaudeGhost {
    pub cells: Vec<GhostCell>,
    /// Whether the cubes stand for `cells`.
    drawn: bool,
}

impl ClaudeGhost {
    pub fn receive(&mut self, cells: Vec<GhostCell>) {
        self.cells = cells;
        self.drawn = false;
    }
}

/// The quest card.
#[derive(Component)]
pub struct QuestCard;

/// A row of a step on the card.
#[derive(Component)]
pub struct QuestStep;

/// A cube of the ghost of a build, for a block not yet laid.
#[derive(Component)]
pub struct GhostBlock(pub GhostCell);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ClaudeQuest>()
        .init_resource::<ClaudeGhost>()
        .add_systems(OnExit(GameState::Game), |mut commands: Commands| {
            commands.insert_resource(ClaudeQuest::default());
            commands.insert_resource(ClaudeGhost::default());
        })
        .add_systems(
            Update,
            (show_quest, draw_ghost, hide_laid_ghost)
                .after(super::receive_news)
                .run_if(in_state(GameState::Game)),
        );
}

/// Keeps the card in step with the quest: spawned when one shows, drawn again when it changes,
/// taken away when none does.
fn show_quest(
    mut quest: ResMut<ClaudeQuest>,
    cards: Query<Entity, With<QuestCard>>,
    column: Option<Single<Entity, With<TopRightColumn>>>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    let now = Instant::now();
    let Some(showing) = quest.showing(now).cloned() else {
        for card in &cards {
            commands.entity(card).despawn();
        }
        return;
    };
    if quest.shown && !cards.is_empty() {
        return;
    }
    let Some(column) = column else {
        return;
    };
    for card in &cards {
        commands.entity(card).despawn();
    }
    let font: Handle<Font> = assets.load(FONT_PATH);
    spawn_card(&mut commands, *column, &showing, &font);
    quest.shown = true;
}

fn spawn_card(commands: &mut Commands, column: Entity, quest: &Quest, font: &Handle<Font>) {
    let card = commands
        .spawn((
            QuestCard,
            Name::new("Claude's quest"),
            Pickable::IGNORE,
            ChildOf(column),
            Node {
                width: px(WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: px(theme::space_xs()),
                padding: UiRect::all(px(theme::space_s())),
                border: UiRect::left(px(3.0)),
                ..default()
            },
            BackgroundColor(theme::panel().with_alpha(0.85)),
            BorderColor::all(CLAUDE_ORANGE),
        ))
        .id();
    // the head: what it is, and where the goal is
    let head = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(theme::space_s()),
                ..default()
            },
            ChildOf(card),
        ))
        .id();
    commands.spawn((
        Pickable::IGNORE,
        text(
            tr("claude.quest.title"),
            font.clone(),
            theme::font_s(),
            CLAUDE_ORANGE,
        ),
        ChildOf(head),
    ));
    let (state, shade) = match quest.state {
        QuestState::Working => ("claude.quest.working", theme::muted()),
        QuestState::Choice => ("claude.quest.choice", theme::accent()),
        QuestState::Reached => ("claude.quest.reached", theme::ok()),
        QuestState::Impossible => ("claude.quest.impossible", theme::danger()),
        QuestState::Stopped => ("claude.quest.stopped", theme::muted()),
    };
    commands.spawn((
        Pickable::IGNORE,
        text(tr(state), font.clone(), theme::font_s(), shade),
        ChildOf(head),
    ));
    spawn_cut(
        commands,
        card,
        &quest.goal,
        (font, theme::font_s(), theme::text()),
    );
    if let Some(route) = &quest.route {
        spawn_route(commands, card, quest, route, font);
    } else {
        spawn_steps(commands, card, quest, font);
    }
    spawn_gauges(commands, card, quest, font);
}

/// The stages of the whole game (`body_goal finish`): each one ticked, under way or to come, what
/// the stage under way does now, the deaths and the time.
fn spawn_route(
    commands: &mut Commands,
    card: Entity,
    quest: &Quest,
    route: &QuestRoute,
    font: &Handle<Font>,
) {
    let of = route.stages.len();
    let at = (route.stage as usize + 1).min(of);
    let stage = trf("claude.route.stage", &[("at", &at), ("of", &of)]);
    commands.spawn((
        Pickable::IGNORE,
        text(stage, font.clone(), theme::font_s(), CLAUDE_ORANGE),
        ChildOf(card),
    ));
    for (index, key) in route.stages.iter().enumerate() {
        let lang_key = format!("claude.route.{key}");
        let numbered = format!("{} {}", index + 1, tr(&lang_key));
        let look = match (index as u32).cmp(&route.stage) {
            std::cmp::Ordering::Less => StepLook::Done,
            std::cmp::Ordering::Equal => StepLook::Doing,
            std::cmp::Ordering::Greater => StepLook::Todo,
        };
        spawn_step(commands, card, &numbered, look, font);
        if look == StepLook::Doing {
            let now = quest.detour.as_ref().map_or_else(
                || quest.current.clone(),
                |need| Some(trf("claude.quest.detour", &[("need", need)])),
            );
            if let Some(now) = now {
                commands.spawn((
                    Pickable::IGNORE,
                    text(now, font.clone(), theme::font_s() * 0.85, theme::muted()),
                    ChildOf(card),
                ));
            }
        }
    }
    let time = {
        let seconds = route.seconds;
        let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
        match hours {
            0 => format!("{minutes}:{seconds:02}"),
            hours => format!("{hours}:{minutes:02}:{seconds:02}"),
        }
    };
    let tally = trf(
        "claude.route.tally",
        &[("deaths", &route.deaths), ("time", &time)],
    );
    commands.spawn((
        Pickable::IGNORE,
        text(tally, font.clone(), theme::font_s() * 0.85, theme::muted()),
        ChildOf(card),
    ));
}

/// The steps of a goal: the last done, the one under way, the next.
fn spawn_steps(commands: &mut Commands, card: Entity, quest: &Quest, font: &Handle<Font>) {
    let done_from = quest.done.len().saturating_sub(DONE_SHOWN);
    for step in &quest.done[done_from..] {
        spawn_step(commands, card, step, StepLook::Done, font);
    }
    if let Some(detour) = &quest.detour {
        let words = trf("claude.quest.detour", &[("need", detour)]);
        spawn_step(commands, card, &words, StepLook::Doing, font);
    }
    for (index, step) in quest.steps.iter().take(NEXT_SHOWN + 1).enumerate() {
        let (words, look) = match (index, &quest.current) {
            (0, Some(current)) if quest.detour.is_none() => (current.as_str(), StepLook::Doing),
            _ => (step.as_str(), StepLook::Todo),
        };
        spawn_step(commands, card, words, look, font);
    }
    if quest.steps.len() > NEXT_SHOWN + 1 {
        let more = trf(
            "claude.quest.more",
            &[("count", &(quest.steps.len() - NEXT_SHOWN - 1))],
        );
        commands.spawn((
            Pickable::IGNORE,
            text(more, font.clone(), theme::font_s() * 0.85, theme::muted()),
            ChildOf(card),
        ));
    }
}

/// The gauges of the body: health, food, the wear of the tool in hand, the torches.
fn spawn_gauges(commands: &mut Commands, card: Entity, quest: &Quest, font: &Handle<Font>) {
    let health = quest.health as f32 / MAX_HEALTH as f32;
    let food = quest.food as f32 / MAX_FOOD as f32;
    spawn_gauge(
        commands,
        card,
        "claude.quest.health",
        Some(health),
        theme::danger(),
        font,
    );
    spawn_gauge(
        commands,
        card,
        "claude.quest.food",
        Some(food),
        theme::accent(),
        font,
    );
    spawn_gauge(
        commands,
        card,
        "claude.quest.wear",
        quest.wear,
        theme::ok(),
        font,
    );
    let torches = trf("claude.quest.torches", &[("count", &quest.torches)]);
    commands.spawn((
        Pickable::IGNORE,
        text(
            torches,
            font.clone(),
            theme::font_s() * 0.85,
            theme::muted(),
        ),
        ChildOf(card),
    ));
}

#[derive(Clone, Copy, PartialEq)]
enum StepLook {
    Done,
    Doing,
    Todo,
}

fn spawn_step(
    commands: &mut Commands,
    card: Entity,
    words: &str,
    look: StepLook,
    font: &Handle<Font>,
) {
    let row = commands
        .spawn((
            QuestStep,
            Pickable::IGNORE,
            Node {
                align_items: AlignItems::Center,
                column_gap: px(theme::space_s()),
                ..default()
            },
            ChildOf(card),
        ))
        .id();
    let (fill, edge, shade) = match look {
        StepLook::Done => (theme::ok(), theme::ok(), theme::muted()),
        StepLook::Doing => (CLAUDE_ORANGE.with_alpha(0.4), CLAUDE_ORANGE, theme::text()),
        StepLook::Todo => (Color::NONE, theme::muted(), theme::muted()),
    };
    commands.spawn((
        Pickable::IGNORE,
        Node {
            width: px(BOX),
            height: px(BOX),
            flex_shrink: 0.0,
            border: UiRect::all(px(2.0)),
            ..default()
        },
        BackgroundColor(fill),
        BorderColor::all(edge),
        ChildOf(row),
    ));
    let holder = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0.0),
                min_width: px(0.0),
                ..default()
            },
            ChildOf(row),
        ))
        .id();
    spawn_cut(commands, holder, words, (font, theme::font_s(), shade));
}

/// A gauge of the body: its name and a bar filled to `part`; none if `part` is unknown.
fn spawn_gauge(
    commands: &mut Commands,
    card: Entity,
    key: &str,
    part: Option<f32>,
    fill: Color,
    font: &Handle<Font>,
) {
    let Some(part) = part else {
        return;
    };
    let row = commands
        .spawn((
            Pickable::IGNORE,
            Node {
                align_items: AlignItems::Center,
                column_gap: px(theme::space_s()),
                ..default()
            },
            ChildOf(card),
        ))
        .id();
    commands.spawn((
        Pickable::IGNORE,
        text(
            tr(key),
            font.clone(),
            theme::font_s() * 0.85,
            theme::muted(),
        ),
        Node {
            width: px(WIDTH * 0.3),
            flex_shrink: 0.0,
            ..default()
        },
        ChildOf(row),
    ));
    let bar = commands
        .spawn((progress_bar_filled(tr(key), fill), ChildOf(row)))
        .id();
    commands
        .entity(bar)
        .insert(crate::ui::widgets::progress::ProgressBar(
            part.clamp(0.0, 1.0),
        ));
    commands.entity(bar).entry::<Node>().and_modify(|mut node| {
        node.height = px(GAUGE);
        node.flex_grow = 1.0;
        node.border = UiRect::all(px(1.0));
    });
}

/// Draws the ghost of the build the server told: a cube for each block it still lays.
fn draw_ghost(
    mut ghost: ResMut<ClaudeGhost>,
    blocks: Query<Entity, With<GhostBlock>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    if ghost.drawn {
        return;
    }
    ghost.drawn = true;
    for block in &blocks {
        commands.entity(block).despawn();
    }
    if ghost.cells.is_empty() {
        return;
    }
    let mesh = meshes.add(Cuboid::from_length(0.96));
    let material = materials.add(StandardMaterial {
        base_color: CLAUDE_ORANGE.with_alpha(0.28),
        emissive: LinearRgba::from(CLAUDE_ORANGE) * 0.25,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let layer = RenderLayers::layer(CLAUDE_LAYER);
    for cell in &ghost.cells {
        let at = IVec3::from_array(cell.at).as_vec3() + Vec3::splat(0.5);
        commands.spawn((
            GhostBlock(*cell),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(at),
            Visibility::Hidden,
            NotShadowCaster,
            layer.clone(),
            DespawnOnExit(GameState::Game),
        ));
    }
}

/// Hides each cube of the ghost whose block the world holds now, and shows it again if it went.
fn hide_laid_ghost(
    world_map: Option<Res<ClientWorldMap>>,
    mut blocks: Query<(&GhostBlock, &mut Visibility)>,
    mut frame: Local<u32>,
    added: Query<(), Added<GhostBlock>>,
) {
    *frame = frame.wrapping_add(1);
    if !frame.is_multiple_of(GHOST_EVERY) && added.is_empty() {
        return;
    }
    let Some(world_map) = world_map else {
        return;
    };
    for (block, mut visibility) in &mut blocks {
        let at = IVec3::from_array(block.0.at);
        let laid = world_map
            .blocks
            .get_block(at)
            .is_some_and(|held| held.id == block.0.block);
        let wanted = if laid {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}
