//! What the three screens of a cockpit show (`crate::vehicles::cockpit`): the lines of the panel of
//! the instruments, sorted by what a pilot looks for, the schematic of its jets, and the docking
//! sight in the place of the course once there is something to dock to.

use bevy::prelude::*;
use bevy::ui::UiTargetCamera;
use shared::players::Player;
use shared::vehicles::aboard::helm_of;
use shared::vehicles::links::{drawn_to, is_coupled};

use super::{schematic, sight, spawn_line, text, Line, LineValue};
use crate::i18n::trf;
use crate::input::data::GameAction;
use crate::player::CurrentPlayerMarker;
use crate::state::KeyMap;
use crate::ui::hud::inventory::bound_key;
use crate::ui::theme;
use crate::vehicles::pilot::Pilot;
use crate::world::ClientWorldMap;

/// The size of a screen, in logical px.
pub const SIZE: Vec2 = Vec2::new(240.0, 180.0);

/// What the pilot may do now, with its key.
#[derive(Component)]
pub struct KeyHelp;

/// The content of the screens, which `camera` draws.
pub fn spawn(commands: &mut Commands, assets: &AssetServer, camera: Entity) -> Entity {
    let screen = |grow: JustifyContent| {
        (
            Node {
                width: px(SIZE.x),
                height: px(SIZE.y),
                flex_direction: FlexDirection::Column,
                justify_content: grow,
                padding: UiRect::all(px(theme::space_s())),
                border: UiRect::all(px(2.)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(theme::panel()),
            BorderColor::all(theme::bevel_hi()),
            Pickable::IGNORE,
        )
    };
    commands
        .spawn((
            UiTargetCamera(camera),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|screens| {
            screens
                .spawn(screen(JustifyContent::Center))
                .with_children(|left| schematic::spawn(left, assets));
            screens
                .spawn(screen(JustifyContent::SpaceBetween))
                .with_children(|middle| {
                    let course = Node {
                        flex_direction: FlexDirection::Column,
                        ..default()
                    };
                    middle
                        .spawn((sight::UnlessSight, course, Pickable::IGNORE))
                        .with_children(|course| {
                            let mut speed = course.spawn((
                                LineValue(Line::Speed),
                                text(assets, theme::text()),
                                Node {
                                    align_self: AlignSelf::Center,
                                    ..default()
                                },
                            ));
                            speed.insert(TextFont {
                                font: assets.load(crate::ui::assets::FONT_PATH).into(),
                                font_size: px(theme::font_xl()).into(),
                                ..default()
                            });
                            for line in [Line::Reference, Line::Approach, Line::Height] {
                                spawn_line(course, assets, line);
                            }
                        });
                    sight::spawn(middle, assets);
                    middle.spawn((
                        KeyHelp,
                        text(assets, theme::accent()),
                        Node {
                            align_self: AlignSelf::Center,
                            ..default()
                        },
                    ));
                });
            screens
                .spawn(screen(JustifyContent::Start))
                .with_children(|right| {
                    for line in [
                        Line::Battery,
                        Line::Ergol,
                        Line::Fuel,
                        Line::Hold,
                        Line::Weight,
                        Line::Dampeners,
                        Line::Heat,
                        Line::Boosters,
                        Line::Stages,
                    ] {
                        spawn_line(right, assets, line);
                    }
                });
        })
        .id()
}

/// Says what key is of use now: to lock or to let go of a connector, to take off, to slow down.
pub fn update_key_help(
    player: Query<&Player, With<CurrentPlayerMarker>>,
    (world, pilot, key_map): (Res<ClientWorldMap>, Res<Pilot>, Option<Res<KeyMap>>),
    mut helps: Query<&mut Text, With<KeyHelp>>,
) {
    if helps.is_empty() {
        return;
    }
    let blocks = &world.blocks;
    let flown = player.single().ok().and_then(|player| {
        let id = helm_of(player, blocks)?;
        Some((id, blocks.vehicles().get(id)?))
    });
    let said = flown.map_or_else(String::new, |(id, ship)| {
        let (said, key) = if is_coupled(ship) {
            ("hud.help.link", GameAction::Couple)
        } else if drawn_to(blocks, id).is_some() {
            ("hud.help.lock", GameAction::Couple)
        } else if ship.anchored {
            ("hud.help.take_off", GameAction::Jump)
        } else if !pilot.dampeners {
            ("hud.help.dampeners", GameAction::ToggleDampeners)
        } else if pilot.lock.is_none() {
            ("hud.help.target", GameAction::LockTarget)
        } else {
            ("hud.help.free", GameAction::LockTarget)
        };
        trf(said, &[("key", &bound_key(key_map.as_deref(), key))])
    });
    for mut help in &mut helps {
        if help.0 != said {
            help.0.clone_from(&said);
        }
    }
}
