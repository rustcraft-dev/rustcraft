//! What the local player knows of the mount it rides, over the hotbar: a horse's coat, its
//! health, the gallop it has left and the charge of its jump; and how to get off, or for a
//! flying mount's driver, how to fly it. At the helm of a vehicle, its speed, whether its hull
//! drags on the ground, its height, the charge of its batteries if it has any
//! (`docs/rfcs/electricity-aboard.md`, A8), whether its electric motors and ion thrusters lack
//! the power they ask, and, out of Creative, its fuel and its ergol; in a
//! cockpit,
//! the flight display adds its vertical speed and the weight felt aboard
//! (`docs/rfcs/space-living.md`, 5.2). Those of a ship with jets are on its own panel (`flight`):
//! the line then tells only how to leave the helm, until it flies, and in space, for a while, how to
//! fly.

use bevy::prelude::*;
use shared::players::{riding::Riding, Player};
use shared::trains::helm_way;
use shared::vehicles::{
    aboard::{helm_of, in_sealed_cockpit},
    fuel, gravity_at, links, standard_gravity, submarine, Vehicle, VehicleId,
};
use shared::world::{ChunkMap, MobKind};

use crate::i18n::{mob_name, tr, trf};
use crate::input::data::GameAction;
use crate::mob::{Mob, MobEntities};
use crate::player::CurrentPlayerMarker;
use crate::state::{GameState, KeyMap};
use crate::trains::{hud::train_text, layer::Layer, Trains};
use crate::ui::assets::FONT_PATH;
use crate::ui::hud::armour::armour_band;
use crate::ui::hud::health::health_band;
use crate::ui::hud::helm_parts::{HelmParts, Parts};
use crate::ui::hud::hotbar::item_name_band;
use crate::ui::hud::inventory::{bound_key, hotbar_top};
use crate::ui::theme;
use crate::vehicles::cockpit::Cockpit;
use crate::vehicles::pilot::Pilot;
use crate::world::ClientWorldMap;

/// The width of the line, in percent of the window: a longer one goes on under itself.
const WIDTH: f32 = 44.0;
/// How long a pilot in space is told its keys, in seconds of flight.
const KEYS_TOLD: f32 = 45.0;
/// Where they are told, in percent of the window from its top: clear of the crosshair, around
/// which the marks of the planets tell their distance.
const KEYS_TOP: f32 = 14.0;

/// The height over the hotbar, the hearts, the armour and the name of the item held, above the
/// bottom of the window, in logical px.
pub fn clear_of_the_bars() -> f32 {
    hotbar_top() + health_band() + armour_band() + item_name_band() + theme::space_s()
}

/// `value` to a tenth, with the decimal mark of the active language.
pub fn decimal(value: f32) -> String {
    let written = format!("{value:.1}");
    if crate::i18n::language().uses_decimal_comma() {
        return written.replace('.', ",");
    }
    written
}

#[derive(Component)]
pub struct MountLine;

pub fn spawn_mount_line(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((
        Name::new(tr("hud.mount")),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(clear_of_the_bars() + item_name_band()),
            left: px(0.),
            right: px(0.),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        DespawnOnExit(GameState::Game),
        children![(
            MountLine,
            Text::new(""),
            TextFont {
                font: assets.load(FONT_PATH).into(),
                font_size: px(theme::font_s()).into(),
                ..default()
            },
            TextColor(theme::text()),
            TextShadow {
                offset: Vec2::splat(2.0),
                color: theme::bevel_lo(),
            },
            TextLayout::justify(Justify::Center),
            Node {
                width: percent(WIDTH),
                ..default()
            },
            Pickable::IGNORE,
        )],
    ));
}

/// The line of the mount `riding`, as `mob` is drawn, if it is: its name, its health, and a
/// horse's breath and jump.
pub fn mount_text(riding: &Riding, mob: Option<&Mob>) -> String {
    let mut parts = Vec::new();
    match (riding.kind, mob.and_then(|mob| mob.coat)) {
        (MobKind::Horse, Some(coat)) => {
            parts.push(trf("hud.mount.horse", &[("coat", &tr(coat.key()))]));
        }
        (kind, _) => parts.push(mob_name(kind).to_string()),
    }
    if let Some(mob) = mob.filter(|_| riding.kind.is_steed()) {
        let health = mob.max_health.saturating_sub(mob.damage());
        parts.push(trf(
            "hud.mount.health",
            &[("health", &health), ("max", &mob.max_health)],
        ));
    }
    if riding.kind.is_steed() {
        if riding.winded {
            parts.push(tr("hud.mount.winded").to_string());
        } else {
            let percent = (riding.breath() * 100.0).round() as u32;
            parts.push(trf("hud.mount.breath", &[("percent", &percent)]));
        }
        if riding.charge_ms > 0 {
            let percent = (riding.charge() * 100.0).round() as u32;
            parts.push(trf("hud.mount.jump", &[("percent", &percent)]));
        }
    }
    // Sneak brings a flying mount down before it lets its driver off
    let key = if riding.flier && riding.seat == 0 {
        "hud.mount.flier"
    } else {
        "hud.mount.dismount"
    };
    parts.push(tr(key).to_string());
    parts.join("  ·  ")
}

/// The line of the driver of `vehicle` in `world`: how fast it goes, whether its hull drags
/// when `dragging`, how high, in a `cockpit` how fast it climbs and the weight felt in g, the
/// charge of its batteries if it has any, whether its motors and ion thrusters lack power, the
/// fuel in its tank and the ergol in its tanks when `fuel_shown` and it has any, and how to
/// leave the helm. `aboard` are the parts of `vehicle` (`Parts::of`).
pub fn vehicle_text(
    vehicle: &Vehicle,
    aboard: &Parts,
    world: &ChunkMap,
    cockpit: bool,
    fuel_shown: bool,
    dragging: bool,
    key_map: Option<&KeyMap>,
) -> String {
    let speed = vehicle.velocity.length().round() as u32;
    let height = vehicle.centre_of_mass().y.floor() as i32;
    let mut parts = vec![trf("hud.vehicle.speed", &[("speed", &speed)])];
    if dragging {
        parts.push(tr("hud.vehicle.dragging").to_string());
    }
    parts.push(trf("hud.vehicle.altitude", &[("height", &height)]));
    if aboard.ballast {
        parts.extend(submarine_parts(vehicle, world, key_map));
    }
    if cockpit {
        let gravity = gravity_at(world, vehicle.centre_of_mass());
        let up = -gravity.normalize_or(Vec3::NEG_Y);
        let climb = vehicle.velocity.dot(up).round() as i32;
        parts.push(trf("hud.vehicle.climb", &[("speed", &climb)]));
        let g = decimal(gravity.length() / standard_gravity());
        parts.push(trf("hud.vehicle.weight", &[("g", &g)]));
    }
    // Creative's batteries run out as any
    if let Some(charge) = vehicle.charge {
        parts.push(if charge > 0 {
            trf("hud.vehicle.charge", &[("percent", &charge)])
        } else {
            tr("hud.vehicle.no_charge").to_string()
        });
    }
    if aboard.lacks_power(vehicle) {
        parts.push(tr("hud.vehicle.no_power").to_string());
    }
    let capacity = aboard.ergol_capacity;
    if fuel_shown && capacity > 0.0 {
        parts.push(if vehicle.ergol() > 0.0 {
            let percent = (vehicle.ergol() / capacity * 100.0).ceil() as u32;
            trf("hud.vehicle.ergol", &[("percent", &percent)])
        } else {
            tr("hud.vehicle.no_ergol").to_string()
        });
    }
    if fuel_shown && aboard.burner {
        parts.push(if vehicle.fuel > 0.0 {
            let percent = (vehicle.fuel / fuel::MAX_FUEL * 100.0).ceil() as u32;
            trf("hud.vehicle.fuel", &[("percent", &percent)])
        } else {
            tr("hud.vehicle.no_fuel").to_string()
        });
    }
    parts.push(leave_text(key_map));
    parts.join("  ·  ")
}

/// The depth gauge of a submarine (`shared::vehicles::submarine`): how deep its centre is under
/// the surface, how full its tanks are and the keys that flood and blow them, or that its hatch
/// is open and lets no sea into them.
fn submarine_parts(vehicle: &Vehicle, world: &ChunkMap, key_map: Option<&KeyMap>) -> Vec<String> {
    let depth = submarine::depth_at(world, vehicle.centre_of_mass()).unwrap_or(0.0);
    let depth = depth.round() as u32;
    let percent = (vehicle.ballast * 100.0).round() as u32;
    let mut parts = vec![
        trf("hud.vehicle.depth", &[("depth", &depth)]),
        trf("hud.vehicle.ballast", &[("percent", &percent)]),
    ];
    parts.push(if submarine::hatch_open(vehicle) {
        tr("hud.vehicle.hatch_open").to_string()
    } else {
        let key = |action| bound_key(key_map, action);
        trf(
            "hud.vehicle.dive_keys",
            &[
                ("dive", &key(GameAction::FlyDown)),
                ("rise", &key(GameAction::Jump)),
            ],
        )
    });
    parts
}

/// How to leave the helm, with its key.
pub fn leave_text(key_map: Option<&KeyMap>) -> String {
    let key = bound_key(key_map, GameAction::LeaveHelm);
    trf("hud.vehicle.leave", &[("key", &key)])
}

/// The keys a ship flies with in space, as `key_map` has them.
fn space_keys(key_map: Option<&KeyMap>) -> String {
    let key = |action| bound_key(key_map, action);
    trf(
        "hud.flight.keys",
        &[
            ("ahead", &key(GameAction::MoveForward)),
            ("back", &key(GameAction::MoveBackward)),
            ("left", &key(GameAction::MoveLeft)),
            ("right", &key(GameAction::MoveRight)),
            ("up", &key(GameAction::Jump)),
            ("down", &key(GameAction::FlyDown)),
            ("roll_left", &key(GameAction::RollLeft)),
            ("roll_right", &key(GameAction::RollRight)),
            ("lock", &key(GameAction::LockTarget)),
            ("look", &key(GameAction::FreeLook)),
            ("dampeners", &key(GameAction::ToggleDampeners)),
            ("details", &key(GameAction::FlightDetails)),
        ],
    )
}

/// What the key of the connectors does now for the ship `id`, once another is in its reach.
fn connector_text(world: &ChunkMap, id: VehicleId, key_map: Option<&KeyMap>) -> Option<String> {
    let said = if links::coupling_of(world, id).is_some() {
        "hud.connector.locked"
    } else {
        links::drawn_to(world, id)?;
        "hud.connector.in_reach"
    };
    let key = bound_key(key_map, GameAction::Couple);
    Some(trf(said, &[("key", &key)]))
}

/// Writes the line while the local player rides or drives, and empties it once it is off.
#[allow(clippy::too_many_arguments)]
pub fn update_mount_line(
    player: Query<&Player, With<CurrentPlayerMarker>>,
    entities: Res<MobEntities>,
    mobs: Query<&Mob>,
    world: Res<ClientWorldMap>,
    (time, pilot, cockpit, key_map): (Res<Time>, Res<Pilot>, Res<Cockpit>, Option<Res<KeyMap>>),
    (trains, layer): (Res<Trains>, Res<Layer>),
    mut lines: Query<(&mut Text, &ChildOf), With<MountLine>>,
    mut places: Query<&mut Node>,
    mut told: Local<f32>,
    mut helm_parts: ResMut<HelmParts>,
) {
    let Ok((mut line, place)) = lines.single_mut() else {
        return;
    };
    let Ok(player) = player.single() else {
        return;
    };
    let driven = helm_of(player, &world.blocks).and_then(|id| world.blocks.vehicles().get(id));
    let mut telling_keys = false;
    let train = helm_of(player, &world.blocks).and_then(|id| trains.of(id));
    let text = match (player.riding, driven) {
        (None, Some(vehicle)) if train.is_some() => {
            let helm = player.sitting.map_or(IVec3::ZERO, |seat| seat.at);
            let forward = helm_way(vehicle, helm) > 0;
            train.map_or_else(String::new, |(train, ahead)| {
                train_text(
                    train,
                    vehicle.velocity.length(),
                    ahead == forward,
                    player.game_mode.is_creative(),
                    key_map.as_deref(),
                )
            })
        }
        (Some(riding), _) => {
            let mob = entities.get(riding.mob).and_then(|e| mobs.get(e).ok());
            mount_text(&riding, mob)
        }
        (None, Some(vehicle)) => {
            let aboard = helm_of(player, &world.blocks)
                .map_or_else(|| Parts::of(vehicle), |id| helm_parts.of(id, vehicle));
            // a car built badly rests on its hull, which its wheels cannot drive
            let wheeled = aboard.wheels;
            let dragging = wheeled && vehicle.hull_on_ground(&world.blocks);
            let leave = leave_text(key_map.as_deref());
            // the screens of a cockpit say it themselves
            let flown = helm_of(player, &world.blocks).filter(|_| !cockpit.has_screens());
            let connector =
                flown.and_then(|id| connector_text(&world.blocks, id, key_map.as_deref()));
            if let Some(connector) = connector {
                connector
            } else if aboard.jets {
                if pilot.steering().is_none() {
                    leave
                } else if *told < KEYS_TOLD {
                    *told += time.delta_secs();
                    telling_keys = true;
                    format!("{}\n{leave}", space_keys(key_map.as_deref()))
                } else if vehicle.anchored {
                    // landed, where its pilot gets out
                    leave
                } else {
                    String::new()
                }
            } else {
                let cockpit = in_sealed_cockpit(player, &world.blocks);
                vehicle_text(
                    vehicle,
                    &aboard,
                    &world.blocks,
                    cockpit,
                    !player.game_mode.is_creative(),
                    dragging,
                    key_map.as_deref(),
                )
            }
        }
        // the track layer says what it would do
        (None, None) => layer.line.clone(),
    };
    if line.0 != text {
        line.0 = text;
    }
    let (top, bottom) = if telling_keys {
        (percent(KEYS_TOP), Val::Auto)
    } else {
        // over the messages of the action bar too, which are over the name of the item
        (Val::Auto, px(clear_of_the_bars() + item_name_band()))
    };
    if let Ok(mut node) = places.get_mut(place.parent()) {
        if node.top != top || node.bottom != bottom {
            (node.top, node.bottom) = (top, bottom);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::players::riding::Riding;

    #[test]
    fn a_boat_tells_only_how_to_get_off_and_a_horse_its_breath() {
        let boat = mount_text(&Riding::boat(1, 0, 0.0), None);
        assert!(boat.starts_with("Boat"), "{boat}");
        assert!(boat.contains("Sneak"), "{boat}");
        let traits = shared::world::HorseTraits {
            coat: shared::world::Coat::Dun,
            speed: 8.0,
            jump: 2.0,
            endurance: 4.0,
        };
        let mut riding = Riding::horse(1, &traits, 0.0);
        riding.charge_ms = 500;
        let horse = mount_text(&riding, None);
        assert!(horse.contains("Breath 100%"), "{horse}");
        assert!(horse.contains("Jump 50%"), "{horse}");
    }

    /// The bug caught: a pilot never told that the battery aboard runs out, or told of a battery
    /// a vehicle does not have.
    #[test]
    fn the_driver_reads_the_charge_of_the_batteries_aboard_and_none_without_one() {
        use shared::vehicles::VehiclePose;
        let world = ChunkMap::default();
        let mut vehicle = Vehicle::new(VehiclePose::default());
        let line = |vehicle: &Vehicle| {
            vehicle_text(
                vehicle,
                &Parts::of(vehicle),
                &world,
                false,
                true,
                false,
                None,
            )
        };
        let without = line(&vehicle);
        vehicle.charge = Some(37);
        let charged = line(&vehicle);
        assert!(charged.contains("37"), "{charged}");
        vehicle.charge = Some(0);
        let flat = line(&vehicle);
        assert!(flat.contains(tr("hud.vehicle.no_charge")), "{flat}");
        assert_ne!(without, charged);
        assert!(!without.contains(tr("hud.vehicle.no_charge")));
    }

    /// The bugs caught: the driver of a vehicle run on electricity told it is out of fuel, or
    /// never told that its motors lack the power they ask; or a vehicle without a motor told
    /// so (`docs/rfcs/electricity-aboard.md`, A8).
    #[test]
    fn the_driver_of_an_electric_vehicle_is_told_when_it_lacks_power_and_never_of_fuel() {
        use shared::vehicles::VehiclePose;
        use shared::world::{BlockData, BlockDirection, BlockId};
        let world = ChunkMap::default();
        let line = |vehicle: &Vehicle| {
            vehicle_text(
                vehicle,
                &Parts::of(vehicle),
                &world,
                false,
                true,
                false,
                None,
            )
        };
        let one = |id: BlockId| {
            let block = BlockData::new(id, BlockDirection::Front);
            Vehicle::from_blocks([(IVec3::ZERO, block)], VehiclePose::default())
        };
        for id in [BlockId::ElectricMotor, BlockId::IonThruster] {
            let mut vehicle = one(id);
            vehicle.powered = true;
            let fed = line(&vehicle);
            assert!(!fed.contains(tr("hud.vehicle.no_fuel")), "{id:?}: {fed}");
            assert!(!fed.contains(tr("hud.vehicle.no_power")), "{id:?}: {fed}");
            vehicle.powered = false;
            let short = line(&vehicle);
            assert!(
                short.contains(tr("hud.vehicle.no_power")),
                "{id:?}: {short}"
            );
        }
        let engine = line(&one(BlockId::VehicleEngine));
        assert!(!engine.contains(tr("hud.vehicle.no_power")), "{engine}");
    }

    #[test]
    fn a_flying_mount_tells_its_driver_how_to_fly_and_its_passenger_how_to_get_off() {
        let driver = mount_text(&Riding::flyer(1, MobKind::Horse, 0, 0.0), None);
        assert!(driver.contains("Jump to beat its wings"), "{driver}");
        let passenger = mount_text(&Riding::flyer(1, MobKind::Horse, 1, 0.0), None);
        assert!(passenger.ends_with("Sneak to get off"), "{passenger}");
    }
}
