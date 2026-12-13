//! The messages of the ships (`docs/rfcs/ship-modules.md`), in the envelope of the features: the
//! key of the stages, and the gantry that builds a ship from a plan.

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use super::stages::Staged;
use crate::features::{ids, FeatureCodec};
use crate::world::ItemId;

/// A message of the ships.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum ShipMsg {
    /// Client to server: the pilot presses the key of the stages.
    Stage,
    /// Server to client: what the key did.
    Staged(Staged),
    /// Server to the pilot of a ship: it docked, or it left its station.
    Docked(bool),
    /// Client to server: the player opened the gantry at `at`. Answered by `Plans`.
    OpenGantry { at: IVec3 },
    /// Server to client: the plans the gantry at `at` builds, and the one it is at.
    Plans {
        at: IVec3,
        plans: Vec<Plan>,
        work: Option<GantryWork>,
    },
    /// Client to server: builds the plan `plan`.
    Build { at: IVec3, plan: String },
    /// Client to server: stops the gantry, what it built left as it is.
    StopBuilding { at: IVec3 },
    /// Server to client: another vehicle stands where the gantry builds, or the world has too many.
    NoRoom,
    /// Server to client: how far the gantry at `at` is, at each change: none once it is done.
    Work { at: IVec3, work: Option<GantryWork> },
}

impl FeatureCodec for ShipMsg {
    const FEATURE: &'static str = ids::SPACE_SHIPS;
}

/// A plan of a gantry.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Plan {
    pub name: String,
    /// What it takes, the most numerous last.
    pub parts: Vec<(ItemId, u32)>,
    /// How wide, high and long it is, in blocks.
    pub size: IVec3,
}

/// What a gantry is doing.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct GantryWork {
    pub plan: String,
    /// The parts placed, of how many.
    pub done: u32,
    pub of: u32,
    /// The part it waits for, when neither its builder nor a chest beside it has any.
    pub missing: Option<ItemId>,
}
