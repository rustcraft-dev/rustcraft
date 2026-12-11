//! What the player sees of a replay: the camera that places itself (`director`), behind the player
//! it follows or through its eyes, with its hands and what they hold, or flown (`fly`); and its own
//! body hidden, its double playing in its place.
//!
//! The camera is moved after the simulation placed it and given back at the start of the next
//! frame (`camera::staging::StagedEye`), as the shots of the camera are.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use shared::players::{Player, ViewMode};

use super::tape::{OwnSeen, DOUBLE};
use super::{Eyes, Replays, Stage};
use crate::camera::staging::StagedEye;
use crate::camera::{unobstructed_distance, CameraController, CAMERA_CLEARANCE};
use crate::player::interpolation::RemoteMotion;
use crate::player::model::animate_players_system;
use crate::player::{
    advance_hurt_feedback, body_transform, crouch_bodies_system, draw_bodies_on,
    turn_bodies_to_their_gravity, update_hurt_vignette, CurrentPlayerMarker, HurtFeedback,
    PlayerBody,
};
use crate::portal::BODY_LAYER;
use crate::state::{GameSet, GameState};
use crate::world::ClientWorldMap;

/// How far behind the player it follows the camera is, at most, and how high above its centre.
const BEHIND: f32 = 4.5;
const ABOVE: f32 = 1.4;
/// How long the camera given back takes to come to where it places itself, in seconds.
pub(super) const COMES_BACK: f32 = 0.8;
/// How much of the width of the screen the camera that places itself counts on: a little less, so
/// that nothing is at its sides.
const WIDTH_USED: f32 = 0.75;

pub fn view_plugin(app: &mut App) {
    app.init_resource::<ReplayEyes>()
        .add_systems(
            Update,
            (
                aim_the_camera,
                draw_the_body_of_the_eyes,
                hide_the_local_player,
            )
                .chain()
                .in_set(GameSet::Camera)
                .after(crate::camera::shot::play_the_shot)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            Update,
            stand_as_on_the_tape
                .after(GameSet::Reconciliation)
                .after(crouch_bodies_system)
                .after(turn_bodies_to_their_gravity)
                .before(animate_players_system)
                .before(GameSet::Camera)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            Update,
            redden_the_eyes
                .after(advance_hurt_feedback)
                .before(update_hurt_vignette)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            PostUpdate,
            hide_the_plate_of_the_eyes
                .after(crate::player::labels::player_labels_system)
                .before(bevy::ui::UiSystems::Prepare)
                .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)
                .run_if(in_state(GameState::Game)),
        );
}

/// Through the eyes of a player, its own plate is not over its head but at the camera: hidden.
fn hide_the_plate_of_the_eyes(
    eyes: Res<ReplayEyes>,
    mut plates: Query<(&crate::player::labels::PlayerLabel, &mut Visibility)>,
) {
    for (plate, mut visibility) in &mut plates {
        if Some(plate.entity) == eyes.0 {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

/// Whether a replay plays, or the server sent one that starts at the next frame: the results of
/// a round, which come with it, wait for it rather than open under it for a frame.
pub fn replay_holds_the_results(
    replays: Option<Res<Replays>>,
    sent: Option<Res<super::ReplaySent>>,
) -> bool {
    replays.is_some_and(|replays| replays.plays()) || sent.is_some_and(|sent| sent.0.is_some())
}

/// The player whose eyes the camera looks through in a replay (`Eyes::Own`), none otherwise: its
/// body is not in the picture, and the view model is its own (`player::hand::move_the_hand`).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReplayEyes(pub Option<Entity>);

impl ReplayEyes {
    /// Whether the picture is seen through the eyes of `player`: the one of a replay, else the
    /// `local` one in first person.
    pub fn are_of(&self, player: Entity, local: bool, view_mode: ViewMode) -> bool {
        match self.0 {
            Some(eyes) => eyes == player,
            None => local && view_mode.is_first_person(),
        }
    }
}

/// What the own player saw on its screen at the moment shown, in a replay seen through its eyes:
/// none through those of another, whose screen this client never had, or from behind.
pub fn own_screen(
    replays: &Replays,
    eyes: &ReplayEyes,
    players: &Query<&Player>,
) -> Option<OwnSeen> {
    let playing = replays.playing.as_ref()?;
    let double = players.get(eyes.0?).ok()?.id == DOUBLE;
    playing.picture().own.filter(|_| double)
}

/// Draws the body of the player whose eyes the camera looks through for the portals only, as
/// that of the local player is in first person (`first_and_third_person_view_system`).
fn draw_the_body_of_the_eyes(
    eyes: Res<ReplayEyes>,
    mut last: Local<Option<Entity>>,
    players: Query<&Children, With<Player>>,
    bodies: Query<Entity, With<PlayerBody>>,
    descendants: Query<&Children>,
    layers: Query<Option<&RenderLayers>>,
    mut commands: Commands,
) {
    if *last != eyes.0 {
        if let Some(body) = last.and_then(|last| players.get(last).ok()) {
            let seen = RenderLayers::layer(0);
            draw_bodies_on(&seen, body, &bodies, &descendants, &layers, &mut commands);
        }
        *last = eyes.0;
    }
    if let Some(body) = eyes.0.and_then(|eyes| players.get(eyes).ok()) {
        let own = RenderLayers::layer(BODY_LAYER);
        draw_bodies_on(&own, body, &bodies, &descendants, &layers, &mut commands);
    }
}

/// Through the eyes of the player that kept the tape, the red of its hurts is the one it saw;
/// no one's elsewhere in a replay.
fn redden_the_eyes(
    replays: Res<Replays>,
    eyes: Res<ReplayEyes>,
    players: Query<&Player>,
    mut feedback: ResMut<HurtFeedback>,
    mut played: Local<bool>,
) {
    let plays = replays.plays();
    if plays || *played {
        feedback.elapsed = own_screen(&replays, &eyes, &players).and_then(|own| own.hurt);
    }
    *played = plays;
}

/// In a replay, the body of each player is lowered by its stance and turned by its gravity as the
/// game drew it (its model too: `animate_players_system`).
fn stand_as_on_the_tape(
    replays: Res<Replays>,
    mut players: Query<(&Player, &mut Transform, &Children), Without<CurrentPlayerMarker>>,
    mut bodies: Query<&mut Transform, (With<PlayerBody>, Without<Player>)>,
) {
    let Some(playing) = replays.playing.as_ref() else {
        return;
    };
    let stood = playing.reel.stood(playing.at);
    for (player, mut transform, children) in &mut players {
        let Some(stood) = stood.get(&player.id) else {
            continue;
        };
        transform.rotation = stood.turn;
        let mut bodies = bodies.iter_many_mut(children).matched();
        while let Some(mut body) = bodies.fetch_next() {
            body.set_if_neq(body_transform(player.height, stood.lowered));
        }
    }
}

/// Hides the local player while a replay plays, its double playing in its place.
fn hide_the_local_player(
    replays: Res<Replays>,
    mut hidden: Local<bool>,
    mut own: Query<&mut Visibility, With<CurrentPlayerMarker>>,
) {
    let plays = replays.plays();
    if plays || *hidden {
        for mut visibility in &mut own {
            visibility.set_if_neq(if plays {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
    *hidden = plays;
}

/// Puts the camera where the view of the replay has it: on its way (`director`), behind the player
/// it follows, at its eyes (where the camera was, with its field of view, for the player of the
/// client that kept the tape), or where it was flown (`fly`).
#[allow(clippy::type_complexity)]
fn aim_the_camera(
    mut replays: ResMut<Replays>,
    mut eye: ResMut<StagedEye>,
    mut eyes: ResMut<ReplayEyes>,
    world_map: Res<ClientWorldMap>,
    players: Query<
        (
            Entity,
            &Player,
            &Transform,
            &Children,
            Option<&RemoteMotion>,
        ),
        (Without<CameraController>, Without<CurrentPlayerMarker>),
    >,
    bodies: Query<&Transform, (With<PlayerBody>, Without<CameraController>)>,
    mut camera: Query<(&mut Transform, &mut Projection), With<CameraController>>,
    time: Res<Time<Real>>,
) {
    let Some(playing) = replays.playing.as_mut() else {
        eyes.set_if_neq(ReplayEyes(None));
        return;
    };
    let Ok((mut transform, mut projection)) = camera.single_mut() else {
        return;
    };
    let followed = playing.followed(players.iter().map(|(_, player, ..)| player.id).collect());
    let id = playing.current(&followed);
    let found = id.and_then(|id| players.iter().find(|(_, player, ..)| player.id == id));
    let own_eyes = playing.eyes == Eyes::Own;
    eyes.set_if_neq(ReplayEyes(
        found.filter(|_| own_eyes).map(|(entity, ..)| entity),
    ));
    // made as the scene is led to a pass, under its cover, whatever the view then
    let way = if matches!(playing.stage, Stage::Laying | Stage::Closing) {
        None
    } else {
        let lens = match projection.as_ref() {
            Projection::Perspective(lens) => {
                (lens.fov / 2.0).tan() * (lens.aspect_ratio * WIDTH_USED).min(1.0)
            }
            _ => 1.0,
        };
        let (pass, focus) = (playing.shown_pass(), &playing.view.focus);
        (playing.ways).of(pass, &playing.reel, focus, &world_map.blocks, lens)
    };
    let on_its_way = way.map(|way| way.pose(playing.at));
    let pose = match (playing.eyes, on_its_way, found) {
        (Eyes::Auto, Some(way), _) => match playing.given_back.as_mut() {
            Some((from, left)) if *left > 0.0 => {
                *left -= time.delta_secs();
                let t = EaseFunction::SmoothStep.sample_clamped(1.0 - *left / COMES_BACK);
                Transform::from_translation(from.translation.lerp(way.translation, t))
                    .with_rotation(from.rotation.slerp(way.rotation, t))
            }
            _ => way,
        },
        (Eyes::Free, ..) if playing.shown.is_some() => playing.shown.unwrap_or_default(),
        (_, _, Some((_, player, body, children, motion))) => {
            // as its body is drawn, not where the last state from the server has it look
            let look = (motion.and_then(RemoteMotion::shown))
                .map_or(player.camera_transform.rotation, |shown| shown.orientation);
            let own = (playing.picture().own).filter(|_| player.id == DOUBLE);
            match (own_eyes, own) {
                (true, Some(own)) => {
                    if let Projection::Perspective(lens) = projection.as_mut() {
                        if own.fov > 0.0 {
                            lens.fov = own.fov;
                        }
                    }
                    own.eye
                }
                (true, None) => {
                    let model = bodies.iter_many(children).matched().next();
                    Transform::from_translation(super::eye_of(body, model, player.gravity))
                        .with_rotation(look)
                }
                (false, _) => {
                    let up = player.gravity.to_world(Vec3::Y);
                    let aim = body.translation + up * 0.6;
                    let forward = (look * Vec3::NEG_Z).reject_from_normalized(up);
                    let forward = forward.normalize_or(up.any_orthonormal_vector());
                    let way = (-forward * BEHIND + up * ABOVE).normalize();
                    let reach = (BEHIND * BEHIND + ABOVE * ABOVE).sqrt();
                    let distance = unobstructed_distance(&world_map.blocks, aim, way, reach)
                        .max(CAMERA_CLEARANCE);
                    Transform::from_translation(aim + way * distance).looking_at(aim, up)
                }
            }
        }
        // between two passes, until its players are drawn again
        _ => match playing.shown {
            Some(pose) => pose,
            None => return,
        },
    };
    playing.shown = Some(pose);
    if eye.0.is_none() {
        eye.0 = Some(*transform);
    }
    *transform = pose;
}
