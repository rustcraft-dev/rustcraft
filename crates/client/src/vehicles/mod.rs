//! The vehicles as the client draws them (`docs/rfcs/vehicles.md`, Client): the server tells
//! of them (`VehicleNews`, `VehicleMotions`); their blocks go into `ChunkMap::vehicles`, meshed
//! by the terrain's mesher a group of 32³ at a time (`mesh`), and each is drawn at the pose its
//! motions give at the time the others are drawn at (`RemoteClock::render_tick`), between two
//! of them by a Hermite curve of its centre of mass and a slerp of its rotation (`track`).
//! Their propellers and wheels turn and their parachutes open (`moving`); their engines
//! smoke, their thrusters and rocket nozzles flame, their bows spray and their wheels raise
//! dust (`effects`); the boats leave foam wakes on the water (`sea`) and the sea wind streaks it
//! near the camera (`wind`). Holding a part, the
//! player sees how the vehicle nearest will move (`overlay`).

pub mod cockpit;
mod effects;
mod ghost;
pub(crate) mod harbour;
pub mod holds;
mod livery;
mod mesh;
pub mod modules;
pub(crate) mod moving;
mod overlay;
pub mod pilot;
pub mod plumes;
pub mod power_view;
mod ring_jets;
pub mod sea;
mod searchlight;
pub mod ships;
mod smoke;
mod track;
pub mod wind;

use bevy::prelude::*;
use shared::messages::vehicle::{VehicleMotions, VehicleNews};
use shared::players::Player;
use shared::vehicles::{aboard, VehicleId};
use shared::world::solar::Crossing;

use crate::camera::{CameraController, GravityTurn};
use crate::player::interpolation::RemoteClock;
use crate::player::model::angle_between;
use crate::player::smoothing::VisualErrorOffset;
use crate::player::CurrentPlayerMarker;
use crate::state::{GameSet, GameState};
use crate::world::ClientWorldMap;

pub use mesh::{VehicleMeshes, VehicleRoot};
pub use track::VehicleTracks;

/// What the server told of the vehicles (`ServerToClientMessage::Vehicles`).
#[derive(Message, Debug, Clone)]
pub struct VehicleNewsSeen(pub VehicleNews);

/// The motions of the vehicles in view (`ServerToClientMessage::VehicleMotions`).
#[derive(Message, Debug, Clone)]
pub struct VehicleMotionsSeen(pub VehicleMotions);

pub fn vehicles_plugin(app: &mut App) {
    app.add_message::<VehicleNewsSeen>()
        .add_message::<VehicleMotionsSeen>()
        .init_resource::<VehicleTracks>()
        .init_resource::<VehicleMeshes>()
        .init_resource::<pilot::Pilot>()
        .init_resource::<DeckTurn>()
        .init_resource::<modules::ModuleModels>()
        .init_resource::<smoke::Jets>()
        .init_resource::<smoke::Smoking>()
        .init_resource::<holds::DryHolds>()
        .init_resource::<wind::SeaWind>()
        .add_plugins((
            overlay::overlay_plugin,
            plumes::plumes_plugin,
            power_view::power_view_plugin,
            ghost::ghost_plugin,
            ships::ships_plugin,
            cockpit::cockpit_plugin,
            sea::sea_plugin,
            harbour::harbour_plugin,
        ))
        // Read while the world loads too: the vehicles near the player when it joins (one saved
        // with the world) are told then, once
        .add_systems(
            Update,
            apply_vehicle_news
                .before(pose_vehicles)
                .run_if(in_state(GameState::Game).or_else(in_state(GameState::PreGameLoading))),
        )
        .add_systems(
            Update,
            (
                // The vehicles are posed before the player moves, so that its inputs name them
                // as they are drawn
                pose_vehicles.before(GameSet::Simulation),
                mesh::mesh_vehicles.after(pose_vehicles),
                moving::turn_moving_parts.after(pose_vehicles),
                moving::open_canopies.after(pose_vehicles),
                (effects::throw_particles, effects::show_crashes).after(pose_vehicles),
                wind::streak_the_water.after(wind::blow),
                overlay::draw_overlay.after(pose_vehicles),
                (
                    wind::blow,
                    modules::place_modules,
                    modules::dress_modules,
                    modules::run_modules,
                    modules::move_nodes,
                    modules::swap_meshes,
                    ring_jets::light_rings,
                    ring_jets::burn_rings,
                    plumes::light_plumes,
                    plumes::burn_plumes,
                    plumes::drift_puffs,
                    searchlight::shine_searchlights,
                    smoke::smoke,
                )
                    .chain()
                    .after(mesh::mesh_vehicles),
                follow_decks
                    .after(GameSet::Reconciliation)
                    .before(GameSet::Camera),
            )
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            Update,
            (
                pilot::ask_flight
                    .after(crate::player::update_frame_inputs_system)
                    .in_set(GameSet::Input),
                pilot::ride_ships
                    .after(GameSet::Reconciliation)
                    .before(GameSet::Camera),
            )
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            PostUpdate,
            holds::find_dry_holds
                .after(TransformSystems::Propagate)
                .before(crate::world::held_lights::held_lights_system)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            OnExit(GameState::Game),
            (forget_vehicles, pilot::forget_the_ride, smoke::clear_smoke),
        )
        // and those a cancelled loading was told of
        .add_systems(OnEnter(GameState::PreGameLoading), forget_vehicles);
}

/// Puts the vehicles told of into the world, their blocks changed and their motions into their
/// tracks; takes out those gone.
fn apply_vehicle_news(
    mut news: MessageReader<VehicleNewsSeen>,
    mut motions: MessageReader<VehicleMotionsSeen>,
    mut world: ResMut<ClientWorldMap>,
    mut tracks: ResMut<VehicleTracks>,
    mut meshes: ResMut<VehicleMeshes>,
    mut commands: Commands,
) {
    for VehicleNewsSeen(news) in news.read() {
        match news {
            VehicleNews::Spawned(view) => {
                let id = view.id;
                let vehicle = view.as_ref().clone().vehicle();
                tracks.start(id, &vehicle);
                meshes.forget(id, &mut commands);
                meshes.all_dirty(id, &vehicle);
                world.blocks.vehicles_mut().insert(id, vehicle);
            }
            VehicleNews::Blocks { id, updates } => {
                let Some(vehicle) = world.blocks.vehicles_mut().get_mut(*id) else {
                    continue;
                };
                vehicle.put_blocks(updates);
                let cells = vehicle.take_changed_cells();
                meshes.cells_dirty(*id, &cells);
                tracks.reweigh(*id, vehicle);
            }
            VehicleNews::Removed(id) => {
                world.blocks.vehicles_mut().remove(*id);
                tracks.remove(*id);
                meshes.forget(*id, &mut commands);
            }
            // heard and seen by `effects`
            VehicleNews::Crashed { .. } => {}
        }
    }
    let solar = world.blocks.solar().cloned();
    let clock = world.blocks.planet_clock();
    let globes = world.blocks.globes().clone();
    for VehicleMotionsSeen(motions) in motions.read() {
        for motion in &motions.motions {
            if let Some(vehicle) = world.blocks.vehicles_mut().get_mut(motion.id) {
                vehicle.controls = motion.controls();
                vehicle.throttles = motion.throttles();
                vehicle.anchored = motion.anchored;
                vehicle.fuel = f32::from(motion.fuel);
                vehicle.free_fuel = motion.free_fuel;
                vehicle.set_ergol(motion.ergol as f32);
                vehicle.gear_held = motion.gear_held;
                vehicle.chute_open = motion.chute_open;
                vehicle.charge = motion.charge;
                vehicle.stowed = motion.stowed;
                vehicle.docked = motion.docked;
                vehicle.pulled = motion.pulled;
                vehicle.moorings.clone_from(&motion.moorings);
                vehicle.powered = motion.powered;
                vehicle.folded = motion.folded;
                vehicle.heat = f32::from(motion.heat) / 100.0;
                vehicle.overheated = motion.overheated;
                vehicle.alarm = motion.alarm;
                vehicle.ballast = f32::from(motion.ballast) / 255.0;
                let space = solar.as_deref().map(|solar| (solar, clock));
                tracks.push(motion.id, motions.tick, motion, vehicle, space, &globes);
            }
        }
    }
}

/// Moves each vehicle to its pose at the time drawn: its copy in the world, which the player's
/// collisions and aim read, and its meshes; meshes again the blocks the player changed. The local
/// player aboard one that went into another frame of the solar system, or over an edge of a round world, goes with it, its view
/// turned by the crossing.
fn pose_vehicles(
    time: Res<Time<Real>>,
    clock: Option<Res<RemoteClock>>,
    mut tracks: ResMut<VehicleTracks>,
    mut world: ResMut<ClientWorldMap>,
    mut meshes: ResMut<VehicleMeshes>,
    mut roots: Query<&mut Transform, With<VehicleRoot>>,
    mut player: Query<(&mut Player, &mut VisualErrorOffset), With<CurrentPlayerMarker>>,
    mut camera: Query<
        (&mut CameraController, &mut Transform),
        (Without<VehicleRoot>, Without<CurrentPlayerMarker>),
    >,
    (mut turn, mut deck_turn): (ResMut<GravityTurn>, ResMut<DeckTurn>),
    mut pilot: ResMut<pilot::Pilot>,
) {
    let render_tick = clock.and_then(|clock| clock.render_tick(time.elapsed_secs_f64()));
    let ids: Vec<VehicleId> = world.blocks.vehicles().ids().collect();
    for id in ids {
        let Some(vehicle) = world.blocks.vehicles_mut().get_mut(id) else {
            continue;
        };
        // The blocks the player's prediction changed (`vehicles::building`) are meshed again
        let cells = vehicle.take_changed_cells();
        if !cells.is_empty() {
            meshes.cells_dirty(id, &cells);
            tracks.reweigh(id, vehicle);
        }
        for crossing in tracks.crossings_to(id, render_tick) {
            let Ok((mut player, mut error)) = player.single_mut() else {
                continue;
            };
            if player.deck.is_none_or(|deck| deck.vehicle != id) {
                continue;
            }
            player.position = crossing.point(player.position);
            player.velocity = crossing.velocity(player.velocity);
            error.0 = crossing.turn * error.0;
            deck_turn.cross(&crossing);
            if let Some(ride) = pilot.ride_mut().filter(|ride| ride.ship == id) {
                ride.cross(&crossing);
            }
            if let Ok((mut controller, mut camera)) = camera.single_mut() {
                // who rides a ship in space sees it from its deck, however it is turned: its view
                // has no up to be set upright to (`pilot::Ride::follow`)
                if pilot.rides(id) {
                    turn.carry(&crossing, &mut camera);
                } else {
                    turn.cross(&crossing, player.gravity, &mut controller, &mut camera);
                }
            }
        }
        if let Some(state) = tracks.state_at(id, render_tick) {
            vehicle.pose = state.pose;
            vehicle.velocity = state.velocity;
            vehicle.spin = state.spin;
        }
        if let Some(mut transform) = meshes.root(id).and_then(|root| roots.get_mut(root).ok()) {
            *transform = Transform {
                translation: vehicle.pose.translation,
                rotation: vehicle.pose.rotation,
                scale: Vec3::ONE,
            };
        }
    }
}

/// The vehicle the local player is aboard and how it was turned when last drawn
/// (`follow_decks`).
#[derive(Resource, Default)]
struct DeckTurn(Option<(VehicleId, Quat)>);

impl DeckTurn {
    /// The vehicle turned with the frame it went into, and the camera too.
    fn cross(&mut self, crossing: &Crossing) {
        if let Some((_, rotation)) = &mut self.0 {
            *rotation = crossing.turn * *rotation;
        }
    }
}

/// Draws the local player aboard a vehicle at its place on the deck as the vehicle is drawn, and
/// turns its camera with the vehicle's yaw: a player standing still on a turning boat keeps
/// looking at the same place of the deck.
fn follow_decks(
    world: Res<ClientWorldMap>,
    mut player: Query<(&mut Player, &mut Transform), With<CurrentPlayerMarker>>,
    mut cameras: Query<&mut CameraController>,
    mut last: ResMut<DeckTurn>,
) {
    let Ok((mut player, mut transform)) = player.single_mut() else {
        return;
    };
    let aboard = player
        .deck
        .and_then(|deck| Some((deck.vehicle, world.blocks.vehicles().get(deck.vehicle)?)));
    let Some((id, vehicle)) = aboard else {
        last.0 = None;
        return;
    };
    aboard::carry(&mut player, &world.blocks);
    transform.translation = player.position;
    let rotation = vehicle.pose.rotation;
    // the turn of the deck it was on: who walks onto the next one goes on looking the same way
    let left = last
        .0
        .and_then(|(last_id, last)| Some((last, world.blocks.vehicles().get(last_id)?)));
    if let Some((last, left)) = left {
        let turn = angle_between(aboard::yaw_of(last), aboard::yaw_of(left.pose.rotation));
        for mut camera in &mut cameras {
            camera.angle_x += turn;
        }
    }
    last.0 = Some((id, rotation));
}

/// How far behind a player seated at the helm of a vehicle its camera is in third person: far
/// enough to see the vehicle whole. None for a player at no helm.
pub fn chase_distance(player: &Player, world: &shared::world::ChunkMap) -> Option<f32> {
    let vehicle = world.vehicles().get(aboard::helm_of(player, world)?)?;
    let (lo, hi) = vehicle.bounds()?;
    let size = (hi - lo + IVec3::ONE).as_vec3().length();
    Some(CHASE_MIN + size * CHASE_PER_BLOCK)
}

/// The least distance of the chase camera, and how much farther it is per block across the
/// vehicle.
const CHASE_MIN: f32 = 6.0;
const CHASE_PER_BLOCK: f32 = 0.9;

/// Forgets the vehicles of a session that ended; their entities go with the game's.
fn forget_vehicles(mut tracks: ResMut<VehicleTracks>, mut meshes: ResMut<VehicleMeshes>) {
    *tracks = VehicleTracks::default();
    *meshes = VehicleMeshes::default();
}
