//! What a pilot reads at a glance at the helm of a ship with jets: a ribbon at the foot of the
//! view, in the place of the hotbar, with the speed on the left, the state of the flight over the
//! charge of the batteries in the middle and the altitude on the right; and a slim tape of the
//! altitude at the right edge, with the ground, the clouds and the edge of space marked on it,
//! and the ship. The detailed panel (`super::FlightPanel`) shows beside them on a key of its own
//! (`GameAction::FlightDetails`).

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use shared::players::Player;
use shared::vehicles::aboard::helm_of;
use shared::vehicles::flight::Lock;
use shared::vehicles::{gravity_at, standard_gravity, Vehicle};
use shared::world::solar::Frame;
use shared::world::terrain::SEA_LEVEL;
use shared::world::ChunkMap;

use super::{name_of, speed_number, text, FlightPanel, Measure};
use crate::i18n::{tr, trf};
use crate::input::data::GameAction;
use crate::input::keyboard::is_action_just_pressed;
use crate::input::touch::ActiveInput;
use crate::player::CurrentPlayerMarker;
use crate::state::{GameState, KeyMap};
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::corner::{foot_of, TopRightColumn};
use crate::ui::hud::helm_parts::HelmParts;
use crate::ui::hud::mount::decimal;
use crate::ui::hud::{InventoryRoot, UIMode};
use crate::ui::theme;
use crate::ui::widgets::safe_area::KeepClear;
use crate::vehicles::cockpit::Cockpit;
use crate::vehicles::pilot::Pilot;
use crate::world::clouds;
use crate::world::solar::SolarSight;
use crate::world::ClientWorldMap;

/// The least width of the speed and of the altitude, in logical px: the ribbon keeps still as
/// their numbers grow.
const SIDE: f32 = 128.0;
/// The least width of the middle, in logical px.
const MIDDLE: f32 = 150.0;
/// The height of the bar of the batteries, and its least width, in logical px.
const BAR: Vec2 = Vec2::new(72.0, 4.0);
/// The part of the batteries under which they show in red.
const LOW: f32 = 0.25;
/// How opaque the ground of the ribbon and of the tape is.
const GROUND_ALPHA: f32 = 0.78;
/// The width of the tape, the most and the least height it takes, in logical px; and how far
/// from the top of the window it starts at least, in parts of its height.
const TAPE_WIDTH: f32 = 6.0;
const TAPE_MOST: f32 = 280.0;
const TAPE_LEAST: f32 = 96.0;
const TAPE_FROM_TOP: f32 = 0.22;
/// How far the tape goes over the edge of space, in parts of its height, and how high it goes
/// in a world without space, in parts of the height of the clouds.
const OVER_SPACE: f32 = 1.15;
const WITHOUT_SPACE: f32 = 2.5;
/// The width of a mark of the tape, and of the ship's, in logical px.
const MARK: f32 = 14.0;
const SHIP: Vec2 = Vec2::new(22.0, 6.0);

/// Whether the detailed panel of the instruments shows beside the ribbon: the player's choice,
/// kept from a flight to the next.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlightDetails(pub bool);

/// The ribbon of the flight, and the row at the foot of the window that centres it.
#[derive(Component)]
pub struct FlightRibbon;
#[derive(Component)]
pub struct RibbonRow;

/// A text of the ribbon.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum RibbonText {
    Speed,
    SpeedUnit,
    State,
    Battery,
    Altitude,
    AltitudeUnit,
}

/// The row of the batteries, and the fill of its bar.
#[derive(Component)]
pub struct BatteryRow;
#[derive(Component)]
pub struct BatteryFill;

/// The tape of the altitude.
#[derive(Component)]
pub struct AltitudeTape;

/// What a mark of the tape stands for.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapeMark {
    Ground,
    Clouds,
    Space,
}

impl TapeMark {
    const ALL: [Self; 3] = [Self::Ground, Self::Clouds, Self::Space];

    fn label(self) -> &'static str {
        tr(match self {
            Self::Ground => "hud.flight.tape.ground",
            Self::Clouds => "hud.flight.tape.clouds",
            Self::Space => "hud.flight.tape.space",
        })
    }

    /// Its height in the world, in blocks: none for space in a world without it.
    fn height(self, world: &ChunkMap) -> Option<f32> {
        match self {
            Self::Ground => Some(SEA_LEVEL as f32),
            Self::Clouds => Some(clouds::ALTITUDE as f32),
            Self::Space => world.vault().map(|vault| vault.void_bottom as f32),
        }
    }
}

/// The mark of the ship on the tape.
#[derive(Component)]
pub struct ShipMark;

/// The height the tape goes up to in `world`, in blocks.
fn tape_top(world: &ChunkMap) -> f32 {
    TapeMark::Space
        .height(world)
        .map_or(clouds::ALTITUDE as f32 * WITHOUT_SPACE, |space| {
            space * OVER_SPACE
        })
}

/// Where `height` is on a tape that goes up to `top`, from 0 at its foot to 1 at its top: the
/// low heights, where one lands, are spread wider than the high ones.
pub fn tape_share(height: f32, top: f32) -> f32 {
    (height / top.max(1.0)).clamp(0.0, 1.0).sqrt()
}

/// The state of a flight as the middle of the ribbon tells it, if it says anything but the
/// weight: landed, locked on a body, coasting without dampeners, or held by them.
fn state_text(world: &ChunkMap, vehicle: &Vehicle, pilot: &Pilot, locked: Option<Lock>) -> String {
    if vehicle.anchored {
        return tr("hud.flight.state.landed").to_string();
    }
    if pilot.steering().is_none() {
        return String::new();
    }
    if !pilot.dampeners {
        return tr("hud.flight.state.drifting").to_string();
    }
    match locked {
        Some(lock) => trf(
            "hud.flight.state.locked",
            &[("body", &name_of(world, lock))],
        ),
        None => tr("hud.flight.state.stabilised").to_string(),
    }
}

/// A side of the ribbon: a big number over its unit.
fn side(
    ribbon: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    number: RibbonText,
    unit: RibbonText,
) {
    ribbon
        .spawn((
            Node {
                min_width: px(SIDE),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|side| {
            side.spawn((number, text(assets, theme::strong())))
                .insert(TextFont {
                    font: assets.load(FONT_PATH).into(),
                    font_size: px(theme::font_xl()).into(),
                    ..default()
                });
            side.spawn((unit, text(assets, theme::muted())));
        });
}

/// Spawns the ribbon and the tape, hidden.
pub fn spawn_flight_ribbon(mut commands: Commands, assets: Res<AssetServer>) {
    let ground = theme::panel().with_alpha(GROUND_ALPHA);
    commands
        .spawn((
            RibbonRow,
            KeepClear::Anchored,
            DespawnOnExit(GameState::Game),
            // under the panels, like the columns
            GlobalZIndex(-1),
            Node {
                position_type: PositionType::Absolute,
                left: px(0.),
                right: px(0.),
                bottom: px(theme::space_s()),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                FlightRibbon,
                Name::new(tr("hud.flight.ribbon")),
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(theme::space_l()),
                    padding: UiRect::axes(px(theme::space_m()), px(theme::space_xs())),
                    border: UiRect::vertical(px(1.)),
                    ..default()
                },
                BackgroundColor(ground),
                BorderColor::all(theme::line()),
                Pickable::IGNORE,
            ))
            .with_children(|ribbon| {
                side(ribbon, &assets, RibbonText::Speed, RibbonText::SpeedUnit);
                ribbon
                    .spawn((
                        Node {
                            min_width: px(MIDDLE),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Stretch,
                            row_gap: px(theme::space_xs()),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|middle| {
                        middle.spawn((
                            RibbonText::State,
                            text(&assets, theme::text()),
                            Node {
                                align_self: AlignSelf::Center,
                                ..default()
                            },
                        ));
                        middle
                            .spawn((
                                BatteryRow,
                                Node {
                                    align_items: AlignItems::Center,
                                    column_gap: px(theme::space_s()),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|row| {
                                row.spawn((
                                    Node {
                                        flex_grow: 1.0,
                                        min_width: px(BAR.x),
                                        height: px(BAR.y),
                                        ..default()
                                    },
                                    BackgroundColor(theme::slot()),
                                    Pickable::IGNORE,
                                    children![(
                                        BatteryFill,
                                        Node {
                                            height: percent(100.),
                                            ..default()
                                        },
                                        BackgroundColor(theme::text()),
                                        Pickable::IGNORE,
                                    )],
                                ));
                                row.spawn((RibbonText::Battery, text(&assets, theme::muted())));
                            });
                    });
                side(
                    ribbon,
                    &assets,
                    RibbonText::Altitude,
                    RibbonText::AltitudeUnit,
                );
            });
        });

    commands
        .spawn((
            AltitudeTape,
            Name::new(tr("hud.flight.tape")),
            KeepClear::Anchored,
            DespawnOnExit(GameState::Game),
            GlobalZIndex(-1),
            Node {
                position_type: PositionType::Absolute,
                right: px(theme::space_s()),
                top: percent(30.),
                width: px(TAPE_WIDTH),
                height: px(TAPE_MOST),
                ..default()
            },
            BackgroundColor(ground),
            Outline::new(px(1.), px(0.), theme::bevel_lo()),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|tape| {
            for mark in TapeMark::ALL {
                // a tick across the tape, its name at its left
                tape.spawn((
                    mark,
                    Node {
                        position_type: PositionType::Absolute,
                        right: px((TAPE_WIDTH - MARK) / 2.0),
                        width: px(MARK),
                        height: px(2.),
                        ..default()
                    },
                    BackgroundColor(theme::muted()),
                    Pickable::IGNORE,
                    children![(
                        Text::new(mark.label()),
                        TextFont {
                            font: assets.load(FONT_PATH).into(),
                            font_size: px(theme::font_s()).into(),
                            ..default()
                        },
                        TextColor(theme::muted()),
                        TextShadow {
                            offset: Vec2::splat(1.0),
                            color: theme::bevel_lo(),
                        },
                        TextLayout::default().with_no_wrap(),
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(MARK + theme::space_xs()),
                            bottom: px(-theme::font_s() / 2.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    )],
                ));
            }
            tape.spawn((
                ShipMark,
                Node {
                    position_type: PositionType::Absolute,
                    right: px((TAPE_WIDTH - SHIP.x) / 2.0),
                    width: px(SHIP.x),
                    height: px(SHIP.y),
                    margin: UiRect::bottom(px(-SHIP.y / 2.0)),
                    border: UiRect::all(px(1.)),
                    ..default()
                },
                BackgroundColor(theme::accent()),
                BorderColor::all(theme::bevel_lo()),
                Pickable::IGNORE,
            ));
        });
}

/// The detailed panel's key shows or hides it, at the helm of a ship with jets.
pub fn toggle_flight_details(
    keys: Res<ButtonInput<KeyCode>>,
    (key_map, ui_mode, cockpit): (Option<Res<KeyMap>>, Res<UIMode>, Res<Cockpit>),
    mut details: ResMut<FlightDetails>,
) {
    let Some(key_map) = key_map else {
        return;
    };
    if cockpit.flies
        && *ui_mode == UIMode::Closed
        && is_action_just_pressed(GameAction::FlightDetails, &keys, &key_map)
    {
        details.0 = !details.0;
    }
}

fn set_display(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

/// Shows the ribbon and the tape to who is at the helm of a ship with jets, and fills them.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_flight_ribbon(
    player: Query<&Player, With<CurrentPlayerMarker>>,
    (world, sight, pilot, cockpit, ui_mode): (
        Res<ClientWorldMap>,
        Res<SolarSight>,
        Res<Pilot>,
        Option<Res<Cockpit>>,
        Res<UIMode>,
    ),
    (windows, ui_scale, active): (Query<&Window>, Res<UiScale>, Res<ActiveInput>),
    inventory: Query<&Visibility, (With<InventoryRoot>, Without<RibbonRow>)>,
    (corner, panel): (
        Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<TopRightColumn>>,
        Query<(&Node, &InheritedVisibility), (With<FlightPanel>, Without<RibbonRow>)>,
    ),
    mut row: Query<(&mut Node, &mut Visibility), With<RibbonRow>>,
    mut tape: Query<
        (&mut Node, &mut Visibility),
        (
            With<AltitudeTape>,
            Without<RibbonRow>,
            Without<FlightPanel>,
            Without<InventoryRoot>,
        ),
    >,
    mut marks: Query<
        (AnyOf<(&TapeMark, &ShipMark)>, &mut Node),
        (
            Without<AltitudeTape>,
            Without<RibbonRow>,
            Without<FlightPanel>,
        ),
    >,
    mut texts: Query<(&RibbonText, &mut Text, &mut TextColor)>,
    mut battery: Query<
        (
            AnyOf<(&BatteryRow, &BatteryFill)>,
            &mut Node,
            Option<&mut BackgroundColor>,
        ),
        (
            Without<AltitudeTape>,
            Without<RibbonRow>,
            Without<FlightPanel>,
            Without<TapeMark>,
            Without<ShipMark>,
        ),
    >,
    mut helm_parts: ResMut<HelmParts>,
) {
    let (Ok((mut row_node, mut row_shown)), Ok((mut tape_node, mut tape_shown))) =
        (row.single_mut(), tape.single_mut())
    else {
        return;
    };
    let blocks = &world.blocks;
    let open = inventory
        .single()
        .is_ok_and(|inventory| *inventory == Visibility::Visible);
    // the screens of a cockpit tell the same, before the eyes, and the hotbar comes back over an
    // open interface
    let on_screens = cockpit.is_some_and(|cockpit| cockpit.has_screens());
    let flown = player.single().ok().and_then(|player| {
        let id = helm_of(player, blocks)
            .filter(|_| !open && !player.is_dead() && !on_screens && *ui_mode != UIMode::Opened)?;
        let vehicle = blocks.vehicles().get(id)?;
        let aboard = helm_parts.of(id, vehicle);
        aboard.jets.then_some((id, vehicle, aboard))
    });
    let Some((id, vehicle, aboard)) = flown else {
        row_shown.set_if_neq(Visibility::Hidden);
        tape_shown.set_if_neq(Visibility::Hidden);
        return;
    };
    row_shown.set_if_neq(Visibility::Inherited);
    let measure = Measure::of(blocks, &sight, &pilot, id, vehicle);
    let frame = sight.0.as_ref().map_or(Frame::Earth, |sight| sight.frame);
    let touch = active.is_touch();

    // While the fingers play, their buttons have the foot of the window: the ribbon goes to the
    // top, and the tape, at the edge where their buttons are, goes
    let (top, bottom) = if touch {
        (px(theme::space_s()), Val::Auto)
    } else {
        (Val::Auto, px(theme::space_s()))
    };
    if (row_node.top, row_node.bottom) != (top, bottom) {
        (row_node.top, row_node.bottom) = (top, bottom);
    }

    // The tape tells the height over the Earth: in its own frame, and in space, past the vault,
    // where the ship is over its top; not over a planet, whose ground it does not mark
    let ship_height = match frame {
        Frame::Earth => Some(vehicle.centre_of_mass().y),
        Frame::Space | Frame::Sun | Frame::Station(_) => Some(f32::INFINITY),
        Frame::Planet(_) => None,
    };
    let window = windows.single().ok();
    let span = window.map(|window| {
        let high = window.height() / ui_scale.0;
        let from = foot_of(corner.iter().next()).max(high * TAPE_FROM_TOP);
        let to = high - theme::space_xl();
        let height = (to - from).min(TAPE_MOST);
        (from + ((to - from) - height) / 2.0, height)
    });
    match (ship_height, span) {
        (Some(ship), Some((from, height))) if !touch && height >= TAPE_LEAST => {
            tape_shown.set_if_neq(Visibility::Inherited);
            // beside the detailed panel when it is at the right
            let panel_right = panel
                .single()
                .ok()
                .filter(|(node, shown)| shown.get() && node.right != Val::Auto);
            let right = px(match panel_right {
                Some(_) => super::WIDTH + 2.0 * theme::space_s(),
                None => theme::space_s(),
            });
            let (from, height) = (px(from), px(height));
            if (tape_node.right, tape_node.top, tape_node.height) != (right, from, height) {
                (tape_node.right, tape_node.top, tape_node.height) = (right, from, height);
            }
            let top = tape_top(blocks);
            for ((mark, ship_mark), mut node) in &mut marks {
                let share = match (mark, ship_mark) {
                    (Some(mark), _) => mark.height(blocks).map(|at| tape_share(at, top)),
                    (None, Some(_)) => Some(tape_share(ship, top)),
                    (None, None) => None,
                };
                set_display(&mut node, share.is_some());
                let at = percent((share.unwrap_or(0.0) * 1000.0).round() / 10.0);
                if node.bottom != at {
                    node.bottom = at;
                }
            }
        }
        _ => {
            tape_shown.set_if_neq(Visibility::Hidden);
        }
    }

    let gravity = gravity_at(blocks, vehicle.centre_of_mass());
    let weight = decimal(gravity.length() / standard_gravity());
    let locked = measure.locked.then_some(measure.body);
    let state = state_text(blocks, vehicle, &pilot, locked);
    let state_said = if state.is_empty() {
        trf("hud.flight.ribbon.weight", &[("weight", &weight)])
    } else {
        trf(
            "hud.flight.ribbon.state",
            &[("state", &state), ("weight", &weight)],
        )
    };
    let state_colour = if vehicle.anchored || pilot.steering().is_none() {
        theme::text()
    } else if !pilot.dampeners {
        theme::accent()
    } else {
        theme::ok()
    };
    // Creative's batteries run out as any
    let short = aboard.lacks_power(vehicle);
    let charge = vehicle
        .charge
        .map(|charge| f32::from(charge) / 100.0)
        .or(short.then_some(0.0));
    let battery_colour = if short || charge.is_some_and(|charge| charge < LOW) {
        theme::danger()
    } else {
        theme::text()
    };
    let battery_said = match charge {
        _ if short => tr("hud.vehicle.no_power").to_string(),
        Some(charge) => trf(
            "hud.flight.ribbon.battery",
            &[("percent", &((charge * 100.0).ceil() as u32))],
        ),
        None => String::new(),
    };
    // the height over the Earth, or how far the body the ship is locked on is
    let altitude_unit = match measure.body {
        Lock::Earth => tr("hud.flight.ribbon.altitude_unit").to_string(),
        body => trf(
            "hud.flight.ribbon.distance_unit",
            &[("body", &name_of(blocks, body))],
        ),
    };
    let altitude = measure.motion.height;
    for (which, mut text, mut colour) in &mut texts {
        let (said, tint) = match which {
            RibbonText::Speed => (speed_number(measure.motion.speed), None),
            RibbonText::SpeedUnit => (tr("hud.flight.ribbon.speed_unit").to_string(), None),
            RibbonText::State => (state_said.clone(), Some(state_colour)),
            RibbonText::Battery => (battery_said.clone(), Some(battery_colour)),
            RibbonText::Altitude => (format!("{}", altitude.round() as i64), None),
            RibbonText::AltitudeUnit => (altitude_unit.clone(), None),
        };
        if text.0 != said {
            text.0 = said;
        }
        if let Some(tint) = tint {
            colour.set_if_neq(TextColor(tint));
        }
    }
    for ((row, _), mut node, colour) in &mut battery {
        if row.is_some() {
            set_display(&mut node, charge.is_some());
            continue;
        }
        let width = percent((charge.unwrap_or(0.0) * 100.0).round());
        if node.width != width {
            node.width = width;
        }
        if let Some(mut colour) = colour {
            colour.set_if_neq(BackgroundColor(battery_colour));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bugs caught: a tape whose marks are not in the order of their heights, or that puts a
    /// height out of it.
    #[test]
    fn the_tape_keeps_the_order_of_the_heights_within_its_ends() {
        let top = 1000.0;
        let shares: Vec<f32> = [
            -50.0,
            0.0,
            62.0,
            192.0,
            900.0,
            top,
            5.0 * top,
            f32::INFINITY,
        ]
        .into_iter()
        .map(|height| tape_share(height, top))
        .collect();
        assert!(
            shares.windows(2).all(|pair| pair[0] <= pair[1]),
            "{shares:?}"
        );
        assert!(shares.iter().all(|share| (0.0..=1.0).contains(share)));
        assert!(tape_share(192.0, top) < tape_share(900.0, top));
    }
}
