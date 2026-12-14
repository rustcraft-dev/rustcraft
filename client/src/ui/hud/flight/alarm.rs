//! The warning of the ground (`Vehicle::alarm`), over the view of the pilot of a ship that goes at
//! it too fast: to brake while its jets can still stop it, then that it will hit. It blinks, and
//! an alarm sounds.

use bevy::prelude::*;
use shared::players::Player;
use shared::vehicles::aboard::helm_of;
use shared::vehicles::Alarm;

use crate::audio::PlayNamedSound;
use crate::i18n::tr;
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::ui::assets::FONT_PATH;
use crate::ui::theme;
use crate::world::ClientWorldMap;

/// How long the warning stays shown then hidden, and the alarm between two rings, in seconds: to
/// brake, then before the crash.
const BRAKE_PERIOD: f32 = 0.9;
const IMPACT_PERIOD: f32 = 0.45;

/// The warning, and its text.
#[derive(Component)]
pub struct GroundAlarm;
#[derive(Component)]
pub struct GroundAlarmText;

/// Spawns the warning, hidden.
pub fn spawn_ground_alarm(mut commands: Commands, assets: Res<AssetServer>) {
    commands
        .spawn((
            GroundAlarm,
            DespawnOnExit(GameState::Game),
            GlobalZIndex(-1),
            Node {
                position_type: PositionType::Absolute,
                left: px(0.),
                right: px(0.),
                top: percent(28.),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    padding: UiRect::axes(px(theme::space_m()), px(theme::space_xs())),
                    border: UiRect::all(px(theme::bevel_width())),
                    ..default()
                },
                BackgroundColor(theme::panel()),
                BorderColor::all(theme::danger()),
                Pickable::IGNORE,
            ))
            .with_child((
                GroundAlarmText,
                Text::default(),
                TextFont {
                    font: assets.load(FONT_PATH).into(),
                    font_size: px(theme::font_xl()).into(),
                    ..default()
                },
                TextColor(theme::danger()),
                TextLayout::default().with_no_wrap(),
                Pickable::IGNORE,
            ));
        });
}

/// Warns the player at the helm, as the server says of its ship.
pub fn update_ground_alarm(
    time: Res<Time>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
    world: Res<ClientWorldMap>,
    mut rows: Query<&mut Visibility, With<GroundAlarm>>,
    mut texts: Query<&mut Text, With<GroundAlarmText>>,
    mut sounds: MessageWriter<PlayNamedSound>,
    mut since: Local<(Alarm, f32)>,
) {
    let alarm = player
        .single()
        .ok()
        .filter(|player| !player.is_dead())
        .and_then(|player| world.blocks.vehicles().get(helm_of(player, &world.blocks)?))
        .map_or(Alarm::None, |ship| ship.alarm);
    let (said, period) = match alarm {
        Alarm::None => ("", f32::INFINITY),
        Alarm::Brake => ("hud.flight.alarm.brake", BRAKE_PERIOD),
        Alarm::Impact => ("hud.flight.alarm.impact", IMPACT_PERIOD),
    };
    if since.0 == alarm {
        since.1 += time.delta_secs();
    } else {
        *since = (alarm, period);
    }
    if alarm != Alarm::None && since.1 >= period {
        since.1 = 0.0;
        sounds.write(PlayNamedSound {
            name: "vehicle/alarm".into(),
            at: None,
            volume: 0.6,
            pitch: Some(if alarm == Alarm::Impact { 1.2 } else { 1.0 }),
        });
    }
    let shown = alarm != Alarm::None && since.1 < period * 0.7;
    for mut row in &mut rows {
        row.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if alarm == Alarm::None {
        return;
    }
    let said = tr(said);
    for mut text in &mut texts {
        if text.0 != *said {
            text.0 = said.to_string();
        }
    }
}
