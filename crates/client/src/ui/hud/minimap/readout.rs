//! What the minimap writes under its picture: the blocks of the player over the land, its
//! latitude, its longitude and its height over a ball, and out in space how far the body the radar
//! tells is, and how fast the player goes beside it; and the alert of the heat of the sun.

use bevy::prelude::*;
use shared::players::Player;
use shared::vehicles::flight::reference_velocity;
use shared::world::solar::Frame;

use super::face::{altitude, ball_of, latitude_longitude, to_ground, Axes, Kind, MinimapFace};
use super::{MinimapAxis, MinimapAxisName, MinimapCoords, MinimapRoot};
use crate::i18n::{tr, trf};
use crate::player::CurrentPlayerMarker;
use crate::ui::hud::flight::Motion;
use crate::ui::theme;
use crate::ui::widgets::raised_bevel;
use crate::vehicles::pilot::Target;
use crate::world::solar::{Sight, SolarSight};
use crate::world::ClientWorldMap;

/// A value of the readout, and what it is called.
type Cell = (String, String);

/// What is written of a player at `at`: the three cells under the minimap.
fn cells(
    at: Vec3,
    player: Option<&Player>,
    world: Option<&ClientWorldMap>,
    sight: Option<&Sight>,
    face: Option<&MinimapFace>,
) -> [Cell; 3] {
    let block = at.floor().as_ivec3();
    let plain = |name: &str, value: i32| (name.to_string(), value.to_string());
    let named = |key: &str, value: String| (tr(key).to_string(), value);
    let blocks = [
        plain("X", block.x),
        plain("Y", block.y),
        plain("Z", block.z),
    ];
    let Some((sight, face)) = sight.zip(face) else {
        return blocks;
    };
    let ball = face
        .body
        .and_then(|body| Some((body, ball_of(sight, body)?)));
    match (face.kind, sight.frame, ball) {
        (Kind::Plan, Frame::Planet(rank), _) => {
            // from the middle of its home, and over its sea
            let planet = &sight.solar.planets[rank];
            let from = block - planet.body.centre;
            let high = altitude(sight, Vec4::ZERO).floor() as i32;
            [
                plain("X", from.x),
                named("minimap.altitude", high.to_string()),
                plain("Z", from.z),
            ]
        }
        (Kind::Globe, frame, Some((body, ball))) => {
            let out = match frame {
                Frame::Earth => Vec3::Y,
                Frame::Planet(rank) if sight.solar.planets[rank].sheets.is_some() => Vec3::Y,
                _ => (at - ball.truncate()).normalize_or(Vec3::Y),
            };
            let turn = to_ground(sight, &Axes::north_up(out), body);
            let (lat, long) = latitude_longitude(turn * Vec3::Z);
            let degrees = |angle: f32, [plus, minus]: [&str; 2]| {
                let side = tr(if angle >= 0.0 { plus } else { minus });
                format!("{:.0}° {side}", angle.abs())
            };
            [
                named("minimap.latitude", degrees(lat, ["map.north", "map.south"])),
                named(
                    "minimap.altitude",
                    distance_short(altitude(sight, ball).max(0.0)),
                ),
                named("minimap.longitude", degrees(long, ["map.east", "map.west"])),
            ]
        }
        (Kind::Radar, _, Some((body, ball))) => {
            let motion = world.zip(player).and_then(|(world, player)| {
                let aboard = player.deck.and_then(|deck| {
                    let vehicle = world.blocks.vehicles().get(deck.vehicle)?;
                    Some(vehicle.velocity)
                });
                let clock = (sight.time, sight.running);
                let beside =
                    reference_velocity(&world.blocks, at, clock, sight.anchor, Some(body))?;
                let body = Target {
                    lock: body,
                    at: ball.truncate(),
                    radius: ball.w,
                    velocity: beside,
                };
                Some(Motion::beside(&body, at, aboard.unwrap_or(player.velocity)))
            });
            // never "-0"
            let write = |speed: f32| (speed.round() as i32).to_string();
            [
                named(
                    "minimap.distance",
                    distance_short(at.distance(ball.truncate()) - ball.w),
                ),
                named(
                    "minimap.speed",
                    motion.map_or(String::new(), |motion| write(motion.speed)),
                ),
                named(
                    "minimap.closing",
                    motion.map_or(String::new(), |motion| write(motion.closing)),
                ),
            ]
        }
        _ => blocks,
    }
}

/// A distance in a few digits: in blocks, then in thousands of them.
pub fn distance_short(blocks: f32) -> String {
    if blocks.abs() < 9_999.5 {
        format!("{blocks:.0}")
    } else {
        trf(
            "minimap.thousands",
            &[("count", &format!("{:.1}", blocks / 1000.0))],
        )
    }
}

/// Writes where the player is under the minimap, and on one line on the world map.
#[allow(clippy::type_complexity)]
pub fn write_minimap_coords(
    player: Query<(&Transform, Option<&Player>), With<CurrentPlayerMarker>>,
    (sight, face, world): (
        Option<Res<SolarSight>>,
        Option<Res<MinimapFace>>,
        Option<Res<ClientWorldMap>>,
    ),
    mut coords: Query<&mut Text, With<MinimapCoords>>,
    mut values: Query<(&MinimapAxis, &mut Text), Without<MinimapCoords>>,
    mut names: Query<(&MinimapAxisName, &mut Text), (Without<MinimapCoords>, Without<MinimapAxis>)>,
) {
    let Ok((at, player)) = player.single() else {
        return;
    };
    let sight = sight.as_ref().and_then(|sight| sight.0.as_ref());
    let cells = cells(
        at.translation,
        player,
        world.as_deref(),
        sight,
        face.as_deref(),
    );
    let line = cells
        .iter()
        .map(|(name, value)| format!("{name} {value}"))
        .collect::<Vec<_>>()
        .join("  ");
    let write = |text: &mut Mut<Text>, value: &String| {
        if text.0 != *value {
            text.0.clone_from(value);
        }
    };
    for mut text in &mut coords {
        write(&mut text, &line);
    }
    for (MinimapAxis(axis), mut text) in &mut values {
        write(&mut text, &cells[*axis].1);
    }
    for (MinimapAxisName(axis), mut text) in &mut names {
        write(&mut text, &cells[*axis].0);
    }
}

/// How much the sun heats where the player is, from 0: for the alert of the minimap.
pub fn sun_heat(sight: &Sight, at: Vec3) -> f32 {
    sight.solar.heat_at(at, sight.time)
}

/// What the alert of a heat of `heat` says, and whether it burns.
pub fn heat_text(heat: f32) -> String {
    let percent = (heat * 100.0).round().max(1.0) as i32;
    trf("minimap.heat", &[("percent", &percent)])
}

/// The frame of the minimap turns to the colour of fire in the heat of the sun, and beats faster
/// the nearer it burns.
pub fn warn_of_the_heat(
    time: Res<Time>,
    sight: Option<Res<SolarSight>>,
    player: Query<&Transform, With<CurrentPlayerMarker>>,
    mut roots: Query<&mut BorderColor, With<MinimapRoot>>,
    mut beat: Local<f32>,
) {
    let sight = sight.as_ref().and_then(|sight| sight.0.as_ref());
    let heat = sight
        .zip(player.single().ok())
        .map_or(0.0, |(sight, player)| sun_heat(sight, player.translation));
    let wanted = if heat > 0.0 {
        *beat += time.delta_secs() * (1.0 + 3.0 * heat.min(1.0));
        let glow = 0.5 + 0.5 * (*beat * std::f32::consts::TAU).cos();
        BorderColor::all(theme::danger().mix(&theme::accent(), glow))
    } else {
        *beat = 0.0;
        raised_bevel()
    };
    for mut border in &mut roots {
        border.set_if_neq(wanted);
    }
}
