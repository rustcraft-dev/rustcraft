//! The messages of the ships (`docs/rfcs/ship-modules.md`), in the envelope of the features: the
//! key of the stages, and the gantry that builds a ship from a plan.

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use super::stages::Staged;
use super::VehicleId;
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
    /// Client to server: builds the plan `plan`, with the maneuvering ring it lacks (`Plan::ring`)
    /// when `ring`.
    Build { at: IVec3, plan: String, ring: bool },
    /// Client to server: stops the gantry, what it built left as it is.
    StopBuilding { at: IVec3 },
    /// Server to client: another vehicle stands where the gantry builds, or the world has too many.
    NoRoom,
    /// Server to client: how far the gantry at `at` is, at each change: none once it is done.
    Work { at: IVec3, work: Option<GantryWork> },
    /// Client to server: the pilot presses the key of the connector: locks its ship to the one in
    /// reach.
    Couple,
    /// Client to server: lets go of the link whose screen is open, or of that of the ship the
    /// player flies.
    Uncouple,
    /// Client to server: the player opens the screen of the link of this vehicle. Answered by
    /// `Link`, again at each change until `CloseLink`.
    OpenLink { vehicle: VehicleId },
    /// Client to server: the player closed the screen.
    CloseLink,
    /// Server to client: what goes through the link whose screen is open, none once it is undone.
    Link(Option<Box<LinkView>>),
    /// Client to server: carries `nb` of `item`, or everything, to the near side of the link
    /// (`LinkView::sides`) or to the far one; it takes the place of what was being carried.
    Carry {
        item: Option<ItemId>,
        nb: u32,
        to_near: bool,
    },
    /// Client to server: stops carrying.
    StopCarrying,
    /// Client to server: the way the power, or the ergol, goes.
    SetFlow { of: Flowing, flow: Flow },
    /// Server to a player who used a mooring line: what it did.
    Mooring(super::mooring::Note),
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
    /// How fast it gains speed each way (`flight::Way::ALL`) with its tanks full and its power on,
    /// in blocks per second squared: 0 where nothing pushes it.
    pub pushed: [f32; 6],
    /// The maneuvering ring the gantry can put on it to push it all six ways: none when it lacks
    /// no way, or has no room for one.
    pub ring: Option<ItemId>,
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

/// What flows through a link by itself.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flowing {
    Energy,
    Ergol,
}

/// The way something flows through a link, for its near side.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flow {
    /// All it can take of the far side.
    Take,
    /// A base fills its ship; two ships share evenly.
    #[default]
    Auto,
    Give,
}

impl Flow {
    pub const ALL: [Self; 3] = [Self::Take, Self::Auto, Self::Give];

    /// The same, for the far side.
    pub fn across(self) -> Self {
        match self {
            Self::Take => Self::Give,
            Self::Auto => Self::Auto,
            Self::Give => Self::Take,
        }
    }
}

/// What the screen of a link shows.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct LinkView {
    /// The near side, the ship of the player, then the far one.
    pub sides: [SideView; 2],
    /// Whether the far side is a base, not a ship.
    pub to_base: bool,
    pub energy: Flow,
    pub ergol: Flow,
    /// The power that goes to the near side now, in watts: less than nothing when it gives.
    pub power: i32,
    pub carrying: Option<Carrying>,
}

/// A side of a link.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct SideView {
    /// What it holds, by item, the most numerous first.
    pub items: Vec<(ItemId, u32)>,
    /// The slots of its containers used, of how many.
    pub used: u32,
    pub slots: u32,
    /// What its batteries hold, of how much, in kilojoules.
    pub energy: u32,
    pub energy_room: u32,
    /// What its tanks hold, of how much.
    pub ergol: u32,
    pub ergol_room: u32,
}

/// What a link carries.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Carrying {
    pub item: Option<ItemId>,
    pub left: u32,
    pub to_near: bool,
}
