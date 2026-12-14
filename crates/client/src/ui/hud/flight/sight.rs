//! The docking sight (`docs/rfcs/ship-modules.md`, Cockpit): within `links::SIGHT` of a port or of a
//! connector its ship may come to, the pilot sees where that one is beside its own, on a target,
//! and the keys that bring them together, each with how far is left. It shows on the middle screen
//! of a cockpit and on the panel of the instruments.

use bevy::prelude::*;
use shared::players::Player;
use shared::vehicles::aboard::helm_of;
use shared::vehicles::flight::Way;
use shared::vehicles::links::{approach, drawn_to, is_coupled, Approach};

use super::{speed_text, text};
use crate::i18n::{tr, trf};
use crate::input::data::GameAction;
use crate::player::CurrentPlayerMarker;
use crate::state::KeyMap;
use crate::ui::hud::inventory::bound_key;
use crate::ui::hud::mount::decimal;
use crate::ui::theme;
use crate::world::ClientWorldMap;

/// The side of the target, in logical px.
const SIDE: f32 = 96.0;
/// The half size of the mark of the other mouth.
const MARK: f32 = 6.0;
/// How far aside the mark is halfway to the edge of the target, in blocks.
const HALFWAY: f32 = 4.0;
/// Within this many blocks a way is done.
const DONE: f32 = 0.5;
/// How far from facing each other two mouths may be, in radians, and how fast they may meet.
const ASKEW: f32 = 0.35;
const FAST: f32 = 4.0;

/// The sight, hidden with nothing to dock to.
#[derive(Component)]
pub struct Sight;

/// The mark of the other mouth.
#[derive(Component)]
pub struct Mark;

/// A line beside the target: a way to go, or how the ship comes.
#[derive(Component, Clone, Copy)]
pub enum SightLine {
    Title,
    Across(usize),
    Out,
    Closing,
    Turn,
}

/// What else shows only while the sight does not: what a screen gives up its room of.
#[derive(Component)]
pub struct UnlessSight;

pub fn spawn(panel: &mut ChildSpawnerCommands, assets: &AssetServer) {
    let row = Node {
        display: Display::None,
        align_items: AlignItems::Center,
        column_gap: px(theme::space_s()),
        padding: UiRect::vertical(px(theme::space_xs())),
        ..default()
    };
    panel
        .spawn((Sight, row, Pickable::IGNORE))
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(SIDE),
                    height: px(SIDE),
                    flex_shrink: 0.0,
                    border: UiRect::all(px(1.)),
                    ..default()
                },
                BackgroundColor(theme::slot()),
                BorderColor::all(theme::bevel_hi()),
                Pickable::IGNORE,
            ))
            .with_children(target);
            let lines = Node {
                flex_direction: FlexDirection::Column,
                ..default()
            };
            row.spawn((lines, Pickable::IGNORE)).with_children(|lines| {
                for line in [
                    SightLine::Title,
                    SightLine::Across(0),
                    SightLine::Across(1),
                    SightLine::Out,
                    SightLine::Closing,
                    SightLine::Turn,
                ] {
                    lines.spawn((line, text(assets, theme::text())));
                }
            });
        });
}

/// The cross, the ring where the mouths meet, and the mark of the other.
fn target(target: &mut ChildSpawnerCommands) {
    let middle = SIDE / 2.0 - 1.0;
    let at = |left: f32, top: f32, width: f32, height: f32| Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top),
        width: px(width),
        height: px(height),
        ..default()
    };
    let line = theme::muted().with_alpha(0.35);
    for node in [
        at(0.0, middle - 0.5, SIDE - 2.0, 1.0),
        at(middle - 0.5, 0.0, 1.0, SIDE - 2.0),
    ] {
        target.spawn((node, BackgroundColor(line), Pickable::IGNORE));
    }
    for half in [MARK + 4.0, SIDE / 4.0] {
        target.spawn((
            Node {
                border: UiRect::all(px(1.)),
                border_radius: BorderRadius::MAX,
                ..at(middle - half, middle - half, 2.0 * half, 2.0 * half)
            },
            BorderColor::all(line.with_alpha(0.7)),
            Pickable::IGNORE,
        ));
    }
    target.spawn((
        Mark,
        Node {
            border_radius: BorderRadius::MAX,
            ..at(middle - MARK, middle - MARK, 2.0 * MARK, 2.0 * MARK)
        },
        BackgroundColor(theme::accent()),
        Pickable::IGNORE,
    ));
}

/// The key that pushes a ship `way`.
fn key_of(way: Way) -> GameAction {
    match way {
        Way::Ahead => GameAction::MoveForward,
        Way::Back => GameAction::MoveBackward,
        Way::Right => GameAction::MoveRight,
        Way::Left => GameAction::MoveLeft,
        Way::Up => GameAction::Jump,
        Way::Down => GameAction::FlyDown,
    }
}

/// How far from the middle of the target, from -1 to 1, what is `far` blocks aside is.
fn aside(far: f32) -> f32 {
    far / (far.abs() + HALFWAY)
}

/// What `line` tells of `approach`, and whether it is as it must be.
fn said(line: SightLine, approach: &Approach, key_map: Option<&KeyMap>) -> (String, bool) {
    let push = |(way, far): (Way, f32)| {
        let way = if far < 0.0 { way.opposite() } else { way };
        let key = bound_key(key_map, key_of(way));
        let far = decimal(far.abs());
        trf("hud.sight.push", &[("key", &key), ("blocks", &far)])
    };
    match line {
        SightLine::Title => {
            let said = if approach.connector {
                "hud.sight.connector"
            } else {
                "hud.sight.port"
            };
            (tr(said).to_string(), true)
        }
        SightLine::Across(rank) => {
            let across = approach.across[rank];
            (push(across), across.1.abs() < DONE)
        }
        SightLine::Out => (push(approach.out), approach.out.1.abs() < DONE),
        SightLine::Closing => (speed_text(approach.closing.abs()), approach.closing < FAST),
        SightLine::Turn => {
            let degrees = approach.askew.to_degrees().round() as i32;
            let said = trf("hud.sight.turn", &[("degrees", &degrees)]);
            (said, approach.askew < ASKEW)
        }
    }
}

/// Shows the sight while there is something to dock to.
#[allow(clippy::type_complexity)]
pub fn update_sight(
    player: Query<&Player, With<CurrentPlayerMarker>>,
    (world, key_map): (Res<ClientWorldMap>, Option<Res<KeyMap>>),
    mut sights: Query<&mut Node, (With<Sight>, Without<UnlessSight>, Without<Mark>)>,
    mut others: Query<&mut Node, (With<UnlessSight>, Without<Mark>)>,
    mut marks: Query<(&mut Node, &mut BackgroundColor), With<Mark>>,
    mut lines: Query<(&SightLine, &mut Text, &mut TextColor)>,
) {
    if sights.is_empty() {
        return;
    }
    let blocks = &world.blocks;
    let approach = player
        .single()
        .ok()
        .and_then(|player| helm_of(player, blocks))
        .filter(|id| {
            let held = blocks.vehicles().get(*id).is_some_and(is_coupled);
            !held && drawn_to(blocks, *id).is_none()
        })
        .and_then(|id| approach(blocks, id));
    let shows = |shown: bool| {
        if shown {
            Display::Flex
        } else {
            Display::None
        }
    };
    for mut node in &mut sights {
        let display = shows(approach.is_some());
        if node.display != display {
            node.display = display;
        }
    }
    for mut node in &mut others {
        let display = shows(approach.is_none());
        if node.display != display {
            node.display = display;
        }
    }
    let Some(approach) = approach else { return };
    let [right, up] = approach.across.map(|(_, far)| far);
    let lined_up = right.hypot(up) < 2.0 * DONE && approach.askew < ASKEW;
    for (mut node, mut colour) in &mut marks {
        let middle = SIDE / 2.0 - 1.0;
        let left = px((middle + aside(right) * (middle - MARK) - MARK).round());
        let top = px((middle - aside(up) * (middle - MARK) - MARK).round());
        if (node.left, node.top) != (left, top) {
            (node.left, node.top) = (left, top);
        }
        let tint = if lined_up {
            theme::ok()
        } else {
            theme::accent()
        };
        colour.set_if_neq(BackgroundColor(tint));
    }
    for (line, mut text, mut colour) in &mut lines {
        let (said, right) = said(*line, &approach, key_map.as_deref());
        if text.0 != said {
            text.0 = said;
        }
        let tint = match (line, right) {
            (SightLine::Title, _) => theme::muted(),
            (_, true) => theme::ok(),
            (SightLine::Closing, false) => theme::danger(),
            (_, false) => theme::text(),
        };
        colour.set_if_neq(TextColor(tint));
    }
}
