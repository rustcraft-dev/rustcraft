//! The wind rose of the helmsman of a sailing boat (`shared::vehicles::naval`): a dial with the
//! bow at its top and a needle from where the sea wind comes, beside the wind's speed, the point
//! of sail the boat is on and how much of their push the sails give there, and the reefs taken.
//! At the foot of the view on the right, or on the left over the bars of the player where it
//! would cover the hotbar; while the fingers play, at the top on the left.

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use shared::players::Player;
use shared::vehicles::aboard::helm_of;
use shared::vehicles::flight::Axes;
use shared::vehicles::naval::{has_foresail, point_of_sail, reefs, PointOfSail};
use shared::vehicles::parts::{parts_of, PartKind};
use shared::vehicles::{Vehicle, VehicleId};

use crate::i18n::{tr, trf};
use crate::input::touch::ActiveInput;
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::ui::hud::corner::{foot_of, TopLeftColumn};
use crate::ui::hud::flight::{speed_text, text};
use crate::ui::hud::hotbar::Hotbar;
use crate::ui::hud::mount::clear_of_the_bars;
use crate::ui::hud::InventoryRoot;
use crate::ui::theme;
use crate::ui::widgets::safe_area::KeepClear;
use crate::vehicles::wind::{SeaWind, WIND_SPEED};
use crate::world::ClientWorldMap;

/// The most the panel is wide, in logical px, with the longest of its texts, and the size of the
/// dial.
const WIDTH: f32 = 360.0;
const DIAL: f32 = 76.0;

/// The panel of the wind, shown at the helm of a boat with sails.
#[derive(Component)]
pub struct WindRose;

/// The needle of the dial, turned to where the wind comes from.
#[derive(Component)]
pub struct WindNeedle;

/// A line of the panel, from the top.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindLine {
    Wind,
    Point,
    Drive,
    Reefs,
}

impl WindLine {
    const ALL: [Self; 4] = [Self::Wind, Self::Point, Self::Drive, Self::Reefs];

    fn label(self) -> &'static str {
        match self {
            Self::Wind => "hud.wind.wind",
            Self::Point => "hud.wind.point",
            Self::Drive => "hud.wind.drive",
            Self::Reefs => "hud.wind.reefs",
        }
    }
}

/// The value of a line.
#[derive(Component)]
pub struct WindValue(WindLine);

/// The wind as the helmsman reads it, against the bow of the boat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    /// Where the wind comes from, in radians clockwise from the bow, seen from above.
    pub from: f32,
    pub speed: f32,
    pub point: PointOfSail,
    /// How much of their push the sails give on that point (`naval::point_of_sail`).
    pub share: f32,
    pub reefs: u8,
}

impl Reading {
    /// The wind `wind` read aboard a boat heading `forward` in the world, a foresail aboard or not.
    pub fn of(wind: &SeaWind, forward: Vec3, foresail: bool) -> Self {
        let ahead = forward.with_y(0.0).normalize_or(Vec3::NEG_Z);
        let right = ahead.cross(Vec3::Y);
        let from = -wind.to;
        let off = ahead.angle_between(wind.to.with_y(0.0));
        Self {
            from: f32::atan2(from.dot(right), from.dot(ahead)),
            speed: wind.strength * WIND_SPEED,
            point: PointOfSail::of(off, foresail),
            share: point_of_sail(off, foresail),
            reefs: reefs(wind.strength),
        }
    }
}

/// Spawns the panel, hidden.
pub fn spawn_wind_rose(mut commands: Commands, assets: Res<AssetServer>) {
    commands
        .spawn((
            WindRose,
            Name::new(tr("hud.wind")),
            KeepClear::Anchored,
            DespawnOnExit(GameState::Game),
            // under the panels, like the columns
            GlobalZIndex(-1),
            Node {
                position_type: PositionType::Absolute,
                right: px(theme::space_s()),
                bottom: px(theme::space_s()),
                align_items: AlignItems::Center,
                column_gap: px(theme::space_s()),
                padding: UiRect::all(px(theme::space_xs())),
                border: UiRect::all(px(theme::bevel_width())),
                ..default()
            },
            BackgroundColor(theme::panel()),
            BorderColor::all(theme::bevel_lo()),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            spawn_dial(panel);
            panel
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|lines| {
                    for line in WindLine::ALL {
                        spawn_line(lines, &assets, line);
                    }
                });
        });
}

/// The dial: a ring, the boat at its middle with its bow up, and the needle of the wind.
fn spawn_dial(panel: &mut ChildSpawnerCommands) {
    let fill = |width: f32, height: f32| Node {
        position_type: PositionType::Absolute,
        width: px(width),
        height: px(height),
        left: px((DIAL - width) / 2.0),
        ..default()
    };
    panel
        .spawn((
            Node {
                width: px(DIAL),
                height: px(DIAL),
                flex_shrink: 0.0,
                border: UiRect::all(px(2.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(theme::slot()),
            BorderColor::all(theme::line_strong()),
            Pickable::IGNORE,
        ))
        .with_children(|dial| {
            // the ticks of the bow, the beam and the stern
            for (width, height, top, left) in [
                (2.0, 8.0, 0.0, (DIAL - 2.0) / 2.0 - 2.0),
                (2.0, 6.0, DIAL - 10.0, (DIAL - 2.0) / 2.0 - 2.0),
                (6.0, 2.0, (DIAL - 2.0) / 2.0 - 2.0, 0.0),
                (6.0, 2.0, (DIAL - 2.0) / 2.0 - 2.0, DIAL - 10.0),
            ] {
                dial.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: px(width),
                        height: px(height),
                        top: px(top),
                        left: px(left),
                        ..default()
                    },
                    BackgroundColor(theme::muted()),
                    Pickable::IGNORE,
                ));
            }
            // the hull, its bow up
            dial.spawn((
                Node {
                    top: px(DIAL / 2.0 - 15.0),
                    left: px(DIAL / 2.0 - 7.0),
                    border_radius: BorderRadius::new(px(5.0), px(5.0), px(2.0), px(2.0)),
                    ..fill(10.0, 24.0)
                },
                BackgroundColor(theme::text_2()),
                Pickable::IGNORE,
            ));
            // the needle, from the rim where the wind comes from to the middle
            dial.spawn((
                WindNeedle,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(DIAL - 4.0),
                    height: px(DIAL - 4.0),
                    ..default()
                },
                UiTransform::IDENTITY,
                Pickable::IGNORE,
            ))
            .with_children(|needle| {
                let shaft = DIAL / 2.0 - 21.0;
                needle.spawn((
                    Node {
                        top: px(3.0),
                        left: px((DIAL - 4.0) / 2.0 - 1.5),
                        ..fill(3.0, shaft)
                    },
                    BackgroundColor(theme::accent()),
                    Pickable::IGNORE,
                ));
                // its head, toward the middle
                needle.spawn((
                    Node {
                        top: px(shaft - 2.0),
                        left: px((DIAL - 4.0) / 2.0 - 4.5),
                        ..fill(9.0, 9.0)
                    },
                    UiTransform::from_rotation(Rot2::degrees(45.0)),
                    BackgroundColor(theme::accent()),
                    Pickable::IGNORE,
                ));
            });
        });
}

fn spawn_line(lines: &mut ChildSpawnerCommands, assets: &AssetServer, line: WindLine) {
    lines
        .spawn((
            line,
            Node {
                align_items: AlignItems::Center,
                column_gap: px(theme::space_m()),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                text(assets, theme::muted()),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ))
            .insert(Text::new(tr(line.label())));
            row.spawn((WindValue(line), text(assets, theme::text())));
        });
}

/// What `line` shows, its colour, or none when it is not shown.
fn shown(reading: &Reading, set: bool, line: WindLine) -> Option<(String, Color)> {
    Some(match line {
        WindLine::Wind => (speed_text(reading.speed), theme::text()),
        WindLine::Point => {
            let name = tr(&format!("hud.wind.point.{}", reading.point.name())).to_string();
            let colour = if reading.point == PointOfSail::InIrons {
                theme::danger()
            } else {
                theme::text()
            };
            (name, colour)
        }
        WindLine::Drive if !set => (tr("hud.wind.furled").to_string(), theme::muted()),
        WindLine::Drive => {
            let percent = (reading.share * 100.0).round() as u32;
            let said = trf("hud.flight.percent", &[("percent", &percent)]);
            let colour = if reading.share <= 0.0 {
                theme::danger()
            } else {
                theme::text()
            };
            (said, colour)
        }
        WindLine::Reefs if reading.reefs == 0 => return None,
        WindLine::Reefs => (reading.reefs.to_string(), theme::accent()),
    })
}

/// The boat whose rose was last read: its vehicle, its revision, its forward in its grid, whether
/// it has sails and a foresail.
#[derive(Default)]
pub struct Rigging(Option<(VehicleId, u64, Vec3, bool, bool)>);

impl Rigging {
    /// The forward of `vehicle` in its grid, whether it has sails, and a foresail, read again
    /// when its blocks change.
    fn of(&mut self, id: VehicleId, vehicle: &Vehicle) -> (Vec3, bool, bool) {
        match self.0 {
            Some((known, revision, forward, sails, foresail))
                if known == id && revision == vehicle.revision() =>
            {
                (forward, sails, foresail)
            }
            _ => {
                let parts = parts_of(vehicle.blocks());
                let forward = Axes::of(&parts).forward;
                let sails = parts.iter().any(|part| part.kind == PartKind::Sail);
                let foresail = has_foresail(vehicle);
                self.0 = Some((id, vehicle.revision(), forward, sails, foresail));
                (forward, sails, foresail)
            }
        }
    }
}

/// Puts the panel in a window `wide`: at its foot on the right, or where it would cover the
/// `hotbar`, on the left over the bars of the player. While the fingers play, `touch`, at the
/// top on the left: their buttons have the foot of the window.
fn place(node: &mut Mut<Node>, wide: f32, hotbar: f32, touch: Option<f32>) {
    let edge = px(theme::space_s());
    let top = touch.map_or(Val::Auto, |under| px(under.max(theme::space_s())));
    if node.top != top {
        node.top = top;
    }
    let (left, right, bottom) = if touch.is_some() {
        (edge, Val::Auto, Val::Auto)
    } else if (wide - hotbar) / 2.0 >= WIDTH + 2.0 * theme::space_s() {
        (Val::Auto, edge, edge)
    } else {
        (edge, Val::Auto, px(clear_of_the_bars()))
    };
    if (node.left, node.right, node.bottom) != (left, right, bottom) {
        (node.left, node.right, node.bottom) = (left, right, bottom);
    }
}

/// Shows the rose to who is at the helm of a boat with sails, and reads the wind into it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_wind_rose(
    player: Query<&Player, With<CurrentPlayerMarker>>,
    (world, wind): (Res<ClientWorldMap>, Res<SeaWind>),
    (windows, ui_scale, active): (Query<&Window>, Res<UiScale>, Res<ActiveInput>),
    inventory: Query<&Visibility, (With<InventoryRoot>, Without<WindRose>)>,
    (hotbar, corner): (
        Query<&ComputedNode, With<Hotbar>>,
        Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<TopLeftColumn>>,
    ),
    mut panel: Query<(&mut Node, &mut Visibility), With<WindRose>>,
    mut needle: Query<&mut UiTransform, With<WindNeedle>>,
    mut lines: Query<(&WindLine, &mut Node), Without<WindRose>>,
    mut values: Query<(&WindValue, &mut Text, &mut TextColor)>,
    mut rigging: Local<Rigging>,
) {
    let Ok((mut node, mut visibility)) = panel.single_mut() else {
        return;
    };
    let blocks = &world.blocks;
    let open = inventory
        .single()
        .is_ok_and(|inventory| *inventory == Visibility::Visible);
    let steered = player.single().ok().and_then(|player| {
        let id = helm_of(player, blocks).filter(|_| !open && !player.is_dead())?;
        Some((id, blocks.vehicles().get(id)?))
    });
    let rigged = steered.and_then(|(id, vehicle)| {
        let (forward, sails, foresail) = rigging.of(id, vehicle);
        sails.then_some((vehicle, forward, foresail))
    });
    let Some((vehicle, forward, foresail)) = rigged else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    if let (Ok(window), Ok(hotbar)) = (windows.single(), hotbar.single()) {
        let hotbar = hotbar.size().x * hotbar.inverse_scale_factor();
        let wide = window.width() / ui_scale.0;
        let touch = active.is_touch().then(|| foot_of(corner.iter().next()));
        place(&mut node, wide, hotbar, touch);
    }

    let reading = Reading::of(&wind, vehicle.pose.dir_to_world(forward), foresail);
    if let Ok(mut turn) = needle.single_mut() {
        let rotation = Rot2::radians(reading.from);
        if turn.rotation != rotation {
            turn.rotation = rotation;
        }
    }
    let set = vehicle.controls.forward > 0.0;
    for (line, mut node) in &mut lines {
        let display = if shown(&reading, set, *line).is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (value, mut text, mut colour) in &mut values {
        let Some((said, tint)) = shown(&reading, set, value.0) else {
            continue;
        };
        if text.0 != said {
            text.0 = said;
        }
        colour.set_if_neq(TextColor(tint));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    /// The bug caught: a needle on the wrong side of the dial, or a point of sail read against
    /// the wind the wrong way round.
    #[test]
    fn the_rose_shows_the_wind_from_where_it_comes_against_the_bow() {
        let ahead = Vec3::NEG_Z;
        let right = ahead.cross(Vec3::Y);
        let blowing = |to: Vec3| SeaWind { to, strength: 0.8 };
        // from the right of the boat: clockwise from the bow, a quarter turn
        let beam = Reading::of(&blowing(-right), ahead, false);
        assert!((beam.from - FRAC_PI_2).abs() < 1e-4, "{}", beam.from);
        assert_eq!(beam.point, PointOfSail::BeamReach);
        let left = Reading::of(&blowing(right), ahead, false);
        assert!((left.from + FRAC_PI_2).abs() < 1e-4, "{}", left.from);
        let astern = Reading::of(&blowing(ahead), ahead, false);
        assert!(astern.from.abs() > 3.1, "from astern: {}", astern.from);
        assert_eq!(astern.point, PointOfSail::Running);
        let ahead_of_it = Reading::of(&blowing(-ahead), ahead, false);
        assert!(ahead_of_it.from.abs() < 1e-4);
        assert_eq!(ahead_of_it.point, PointOfSail::InIrons);
        assert_eq!(ahead_of_it.share, 0.0);
    }
}
