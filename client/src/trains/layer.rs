//! The track layer in hand (`docs/rfcs/trains.md`, lot 3): a right click sets the start of a
//! track, and the next ones lay it on to where the player aims, shown before it is laid
//! (`track_plan::plan`, which the server makes again). A left click puts the start away; sneaking,
//! a right click takes up the section aimed at. On a car off its rails, it puts it back on them.
//! The line over the hotbar tells what a click would do (`Layer::line`).

use std::f32::consts::FRAC_PI_8;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy_renet::RenetClient;
use shared::features::FeatureCodec;
use shared::messages::ClientToServerMessage;
use shared::players::{blocks::held_item, Player, ViewMode};
use shared::trains::CarShape;
use shared::vehicles::{aboard, building::aims_at_grid, VehicleId};
use shared::world::track::{Curve, TrackMsg, TrackNews, TrackPoint, TrackRefusal};
use shared::world::track_plan::{end_near, nearest, plan, Plan};
use shared::world::{raycast_far, FaceDirection, FaceDirectionExt, ItemId, RaycastResponse};

use super::Trains;
use crate::audio::PlayNamedSound;
use crate::camera::CameraController;
use crate::i18n::{tr, trf};
use crate::input::data::GameAction;
use crate::input::keyboard::is_action_pressed;
use crate::network::buffered_client::CurrentFrameInputs;
use crate::network::{IncomingFeatureMessage, SendGameMessageExtension};
use crate::player::CurrentPlayerMarker;
use crate::state::{GameState, KeyMap};
use crate::ui::hud::action_bar::ModActionBar;
use crate::ui::hud::UIMode;
use crate::world::tracks::pieces;
use crate::world::ClientWorldMap;

/// How far from the aim the section a click takes up is.
const LIFT_REACH: f32 = 3.0;
/// The track shown before its start is set, in blocks: enough to see the way it goes.
const STUB: f32 = 8.0;
/// How far from the ground aimed at a track may end and still be said to reach it.
const REACHES: f32 = 0.75;
/// How far before the ground the track shown is drawn: the depth is a float, whose steps are a
/// share of it.
const SEEN_THROUGH: f32 = 2_000_000.0;
const FITS: Color = Color::srgba(0.35, 1.0, 0.6, 0.6);
const REFUSED: Color = Color::srgba(1.0, 0.25, 0.18, 0.6);

/// What the track layer is at.
#[derive(Resource, Default, Debug)]
pub struct Layer {
    /// Where the track goes on from, and where it did before the last one laid, until the server
    /// answers.
    from: Option<TrackPoint>,
    before: Option<TrackPoint>,
    /// What a click would do, over the hotbar: empty without the tool in hand.
    pub line: String,
    shown: Shown,
    drawn: Vec<Entity>,
}

/// The tracks drawn as ghosts, and whether they fit.
#[derive(Default, Debug, PartialEq)]
struct Shown {
    curves: Vec<Curve>,
    fits: bool,
}

/// What a click would do where the player aims.
enum Aim {
    Nothing,
    /// On a car off its rails.
    Rerail(VehicleId),
    Lift(Vec3, Option<Curve>),
    /// Sets the start.
    Start(TrackPoint),
    Lay {
        from: TrackPoint,
        to: Vec3,
        plan: Result<Plan, TrackRefusal>,
    },
}

/// Where a track aimed at the block `hit` goes: on it, or at its foot when its side is aimed at,
/// to dig on into it.
fn ground_of(hit: &RaycastResponse) -> Vec3 {
    let cell = hit.position.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
    match hit.face {
        FaceDirection::PlusY => cell.with_y(hit.bbox.max.y),
        FaceDirection::MinusY => cell,
        side => cell + side.to_ivec3().as_vec3(),
    }
}

/// Where a track that starts at `at` goes from: the end of one near it, or a new one, which runs
/// the way of `look` to an eighth of a right angle or so.
fn start_at(world: &ClientWorldMap, at: Vec3, look: Vec3) -> TrackPoint {
    let (tracks, globes) = (world.blocks.tracks(), world.blocks.globes());
    let end = end_near(tracks, globes, at, look).and_then(|end| tracks.leaving(end));
    end.unwrap_or_else(|| {
        let turn = (f32::atan2(-look.x, -look.z) / FRAC_PI_8).round() * FRAC_PI_8;
        TrackPoint {
            at,
            along: Quat::from_rotation_y(turn) * Vec3::NEG_Z,
        }
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn lay_tracks(
    mut commands: Commands,
    (world, ui_mode, view_mode, trains): (
        Res<ClientWorldMap>,
        Res<UIMode>,
        Res<ViewMode>,
        Res<Trains>,
    ),
    (mouse, keys, key_map): (
        Res<ButtonInput<MouseButton>>,
        Res<ButtonInput<KeyCode>>,
        Res<KeyMap>,
    ),
    frame_inputs: Res<CurrentFrameInputs>,
    player: Query<&Player, With<CurrentPlayerMarker>>,
    camera: Query<&Transform, With<CameraController>>,
    mut layer: ResMut<Layer>,
    mut client: Option<ResMut<RenetClient>>,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let layer = &mut *layer;
    let holder = player.single().ok().filter(|player| {
        !player.is_dead()
            && player.game_mode.may_build()
            && held_item(player, &frame_inputs.0) == Some(ItemId::TrackLayer)
    });
    let (Some(player), Ok(camera)) = (holder, camera.single()) else {
        if !layer.line.is_empty() {
            clear(layer, &mut commands);
        }
        return;
    };
    if *ui_mode != UIMode::Closed {
        return;
    }
    let look = view_mode.look(camera);
    let sneaking = is_action_pressed(GameAction::FlyDown, &keys, &key_map);
    let aim = aimed(layer, player, &world, &trains, &look, *view_mode, sneaking);
    layer.line = line_of(&aim);

    let mut send = |msg: TrackMsg| match (msg.encode(), &mut client) {
        (Ok(msg), Some(client)) => client.send_game_message(ClientToServerMessage::Feature(msg)),
        (Err(err), _) => error!("{err}"),
        (Ok(_), None) => {}
    };
    if mouse.just_pressed(MouseButton::Left) {
        layer.from = None;
    }
    if mouse.just_pressed(MouseButton::Right) {
        match &aim {
            Aim::Rerail(id) => send(TrackMsg::Rerail(*id)),
            Aim::Lift(at, Some(_)) => send(TrackMsg::Lift { at: *at }),
            Aim::Start(from) => layer.from = Some(*from),
            Aim::Lay {
                from,
                to,
                plan: Ok(plan),
            } => {
                send(TrackMsg::Lay {
                    from: *from,
                    to: *to,
                });
                layer.before = Some(*from);
                let end = plan.points.last().copied();
                layer.from = end.map(|end| end.on_sheet(world.blocks.globes()));
            }
            _ => {}
        }
    }

    let shown = match aim {
        Aim::Nothing | Aim::Rerail(_) => Shown::default(),
        Aim::Lift(_, curve) => Shown {
            curves: curve.into_iter().collect(),
            fits: false,
        },
        Aim::Start(from) => {
            let end = TrackPoint {
                at: from.at + from.along * STUB,
                ..from
            };
            Shown {
                curves: Curve::between(from, end).into_iter().collect(),
                fits: true,
            }
        }
        Aim::Lay { plan: Ok(plan), .. } => Shown {
            curves: plan.curves().collect(),
            fits: true,
        },
        // straight to where it cannot go
        Aim::Lay { from, to, .. } => {
            let seam = (world.blocks.globes().unfolding(from.at, to)).unwrap_or_default();
            let to = seam.point(to);
            let along = (to - from.at).try_normalize();
            let straight = along.and_then(|along| {
                Curve::between(TrackPoint { along, ..from }, TrackPoint { at: to, along })
            });
            Shown {
                curves: straight.into_iter().collect(),
                fits: false,
            }
        }
    };
    if shown == layer.shown {
        return;
    }
    for piece in layer.drawn.drain(..) {
        commands.entity(piece).despawn();
    }
    if !shown.curves.is_empty() {
        let material = materials.add(StandardMaterial {
            base_color: if shown.fits { FITS } else { REFUSED },
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            // over the ground it digs in, a fifth of the way to the eye, whatever the distance
            depth_bias: SEEN_THROUGH,
            ..default()
        });
        for curve in &shown.curves {
            for (at, mesh) in pieces(curve, world.blocks.globes(), [Color::WHITE; 3]) {
                let piece = commands.spawn((
                    Name::new("Track to lay"),
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(material.clone()),
                    // over what is laid there
                    at.with_translation(at.translation + Vec3::Y * 0.03),
                    NotShadowCaster,
                    DespawnOnExit(GameState::Game),
                ));
                layer.drawn.push(piece.id());
            }
        }
    }
    layer.shown = shown;
}

/// What a click would do now.
fn aimed(
    layer: &Layer,
    player: &Player,
    world: &ClientWorldMap,
    trains: &Trains,
    look: &Transform,
    view_mode: ViewMode,
    sneaking: bool,
) -> Aim {
    let blocks = &world.blocks;
    let input = shared::messages::PlayerFrameInput {
        camera: *look,
        view_mode,
        deck_frame: aboard::frame_for(player, blocks),
        ..Default::default()
    };
    let car = aims_at_grid(player, blocks, &input).map(|frame| frame.vehicle);
    let derailed = car.filter(|car| {
        let vehicle = blocks.vehicles().get(*car);
        trains.of(*car).is_none() && vehicle.and_then(CarShape::of).is_some()
    });
    if let Some(car) = derailed {
        return Aim::Rerail(car);
    }
    let Some(hit) = raycast_far(blocks, look, &player.position, view_mode) else {
        return Aim::Nothing;
    };
    let at = ground_of(&hit);
    let globes = blocks.globes();
    if sneaking {
        let aimed = nearest(blocks.tracks(), globes, globes.point(at), LIFT_REACH);
        let curve = aimed.and_then(|(section, ..)| blocks.tracks().curve(&section, globes));
        return Aim::Lift(at, curve);
    }
    match layer.from {
        None => Aim::Start(start_at(world, at, look.forward().as_vec3())),
        Some(from) => Aim::Lay {
            from,
            to: at,
            plan: plan(blocks.tracks(), globes, from, at),
        },
    }
}

/// What the line over the hotbar says of `aim`.
fn line_of(aim: &Aim) -> String {
    match aim {
        Aim::Nothing => tr("hud.track.far").to_string(),
        Aim::Rerail(_) => tr("hud.track.rerail").to_string(),
        Aim::Lift(_, None) => tr("hud.track.none").to_string(),
        Aim::Lift(_, Some(_)) => tr("hud.track.lift").to_string(),
        Aim::Start(_) => tr("hud.track.start").to_string(),
        Aim::Lay {
            plan: Err(refusal), ..
        } => format!("{}  ·  {}", refused(refusal), tr("hud.track.cancel")),
        Aim::Lay {
            to, plan: Ok(plan), ..
        } => {
            let blocks = plan.length.round() as u32;
            let mut parts = vec![trf(
                "hud.track.plan",
                &[("blocks", &blocks), ("rails", &plan.rails())],
            )];
            if let Some(speed) = plan.speed() {
                let speed = speed.floor() as u32;
                parts.push(trf("hud.track.curve", &[("speed", &speed)]));
            }
            let grade = (plan.grade * 100.0).round() as u32;
            if grade > 0 {
                parts.push(trf("hud.track.grade", &[("grade", &grade)]));
            }
            let end = plan.points.last().map_or(to.y, |end| end.at.y);
            if (end - to.y).abs() > REACHES {
                let key = if end < to.y {
                    "hud.track.under"
                } else {
                    "hud.track.over"
                };
                let blocks = (end - to.y).abs().round().max(1.0) as u32;
                parts.push(trf(key, &[("blocks", &blocks)]));
            }
            parts.push(tr("hud.track.cancel").to_string());
            parts.join("  ·  ")
        }
    }
}

/// Why a track cannot be laid, as the player reads it.
fn refused(refusal: &TrackRefusal) -> String {
    use shared::world::track::{MAX_GRADE, MIN_RADIUS, MIN_SECTION};
    match refusal {
        TrackRefusal::NoNode => tr("hud.track.lost").to_string(),
        TrackRefusal::AlreadyLaid => tr("hud.track.already").to_string(),
        TrackRefusal::TurnsBack => tr("hud.track.turns_back").to_string(),
        TrackRefusal::Length(length) if *length < MIN_SECTION => tr("hud.track.short").to_string(),
        TrackRefusal::Length(_) => tr("hud.track.long").to_string(),
        TrackRefusal::Radius(radius) => trf(
            "hud.track.tight",
            &[
                ("radius", &(radius.floor() as u32)),
                ("least", &(MIN_RADIUS as u32)),
            ],
        ),
        TrackRefusal::Grade(_) => trf(
            "hud.track.steep",
            &[("grade", &((MAX_GRADE * 100.0).round() as u32))],
        ),
    }
}

/// Shows what the server answers, and takes the start back where it was when it laid nothing.
pub(super) fn receive(
    mut news: MessageReader<IncomingFeatureMessage>,
    mut layer: ResMut<Layer>,
    mut bar: ResMut<ModActionBar>,
    mut sounds: MessageWriter<PlayNamedSound>,
) {
    for IncomingFeatureMessage(msg) in news.read() {
        if msg.feature != TrackMsg::FEATURE {
            continue;
        }
        let Ok(TrackMsg::Told(told)) = TrackMsg::decode(msg) else {
            continue;
        };
        let (text, done) = match told {
            TrackNews::Laid(length) => {
                let blocks = length.round() as u32;
                (trf("hud.track.laid", &[("blocks", &blocks)]), true)
            }
            TrackNews::Lifted => (tr("hud.track.lifted").to_string(), true),
            TrackNews::Rerailed => (tr("hud.track.rerailed").to_string(), true),
            TrackNews::NoTrack => (tr("hud.track.none").to_string(), false),
            TrackNews::Occupied => (tr("hud.track.occupied").to_string(), false),
            TrackNews::NoRoom => (tr("hud.train.no_room").to_string(), false),
            TrackNews::Rails(rails) => (trf("hud.track.rails", &[("rails", &rails)]), false),
            TrackNews::Refused(refusal) => (refused(&refusal), false),
            TrackNews::Forbidden => (tr("hud.track.forbidden").to_string(), false),
        };
        let lays = !matches!(
            told,
            TrackNews::NoTrack | TrackNews::Occupied | TrackNews::NoRoom
        );
        if !done && lays && layer.from.is_some() {
            layer.from = layer.before.take();
        }
        bar.0 = Some(text);
        if done {
            sounds.write(PlayNamedSound {
                name: "train/couple".to_string(),
                at: None,
                volume: 0.5,
                pitch: Some(1.3),
            });
        }
    }
}

fn clear(layer: &mut Layer, commands: &mut Commands) {
    for piece in layer.drawn.drain(..) {
        commands.entity(piece).despawn();
    }
    *layer = Layer::default();
}

/// Forgets the track begun with the game left, whose ghosts go with it.
pub(super) fn put_away(mut layer: ResMut<Layer>) {
    *layer = Layer::default();
}
