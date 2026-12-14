//! The trains as a client sees them (`docs/rfcs/trains.md`): their cars are vehicles, drawn and
//! walked in as any (`vehicles`), and the server tells which make a train and how it is driven
//! (`TrainMsg`). Here are the wheels under them (`bogies`), their steam (`steam`), what their
//! driver reads (`hud`), and the track layer (`layer`).

pub mod bogies;
pub mod hud;
pub mod layer;
mod steam;

use bevy::prelude::*;
use shared::features::FeatureCodec;
use shared::messages::FeatureMessage;
use shared::trains::{TrainMsg, TrainView};
use shared::vehicles::VehicleId;

use crate::state::{GameSet, GameState};

/// The trains of the world, as the server last told them.
#[derive(Resource, Default, Debug)]
pub struct Trains(pub Vec<TrainView>);

impl Trains {
    /// The train the car `id` is of, and whether the front of the car is toward its head.
    pub fn of(&self, id: VehicleId) -> Option<(&TrainView, bool)> {
        self.0.iter().find_map(|train| {
            let (_, ahead) = train.cars.iter().find(|(car, _)| *car == id)?;
            Some((train, *ahead))
        })
    }
}

/// The trains the server tells in `msg`, if it does. They are known at once, whatever the state
/// of the game, as the tracks are.
pub fn told(msg: &FeatureMessage) -> Option<Trains> {
    if msg.feature != TrainMsg::FEATURE {
        return None;
    }
    match TrainMsg::decode(msg) {
        Ok(TrainMsg::All(trains)) => Some(Trains(trains)),
        Err(err) => {
            warn!("{err}");
            None
        }
    }
}

pub fn trains_plugin(app: &mut App) {
    app.init_resource::<Trains>()
        .init_resource::<layer::Layer>()
        .add_systems(OnExit(GameState::Game), (forget_trains, layer::put_away))
        .add_systems(
            Update,
            (
                bogies::roll_wheels.after(GameSet::Reconciliation),
                steam::puff.after(GameSet::Reconciliation),
                (layer::receive, layer::lay_tracks)
                    .chain()
                    .after(GameSet::Camera),
            )
                .run_if(in_state(GameState::Game)),
        );
}

fn forget_trains(mut trains: ResMut<Trains>) {
    trains.0.clear();
}
