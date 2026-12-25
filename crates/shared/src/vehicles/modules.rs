//! The modules of the ships (`docs/rfcs/ship-modules.md`): engines, tanks, capsules, legs and
//! solar wings that span several blocks. A module is its core block, which holds what it does
//! (`parts::PartKind`, `power::PowerKind`) and which way it goes, and `ModuleFrame` blocks in the
//! rest of the cells it takes, which are solid, weigh and carry power. The core placed on a
//! vehicle puts its frames around it; a frame broken takes the whole module away (`settle`). The
//! client draws the model of the module in their place (`client::vehicles::modules`).
//!
//! A module's cells are given in its own axes: `y` out of the block it is placed against, its
//! core at `y = 0`; `z` up when it goes out of a side, and the way its block's direction gives
//! when it goes up or down; `x` across both (`axes`).
//!
//! The modules of a station are hollow: their core is under their opening, in the middle of their
//! floor, and some close it with curtains of air (`BlockId::AirCurtain`), which hold the air of
//! the ship while they have power (`set_curtains`). A module put against another's end is put on
//! its axis (`aligned`), so that tanks, engines and corridors line up wherever one clicks.
//!
//! An impact breaks a module down before it tears it off: it does nothing and carries no power
//! (`FAULT`) until it is repaired (`building`).

use std::collections::{BTreeMap, BTreeSet};

use bevy::math::{IVec3, Mat3, Quat, Vec3};

use super::parts::{facing, facing_block};
use super::{parts, Vehicle};
use crate::world::power::state::LIVE;
use crate::world::{BlockData, BlockDirection, BlockId, ChunkMap};

/// The cells a module takes: boxes of its own axes, their corners included.
type Cells = &'static [([i32; 3], [i32; 3])];

/// The bit of the `level` of a module's blocks that tells it is broken down.
pub const FAULT: u8 = 1 << 5;

/// How a module meets the ones put against its ends.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Section {
    /// A plain end, this many blocks to each side of its axis.
    Solid(i32),
    /// A ring of five blocks around an opening of three, its core at the middle of its floor.
    Ring,
}

/// A kind of module.
#[derive(Debug, PartialEq)]
pub struct Module {
    pub id: BlockId,
    /// Its model, `assets/models/ship/<model>.glb`.
    pub model: &'static str,
    cells: Cells,
    /// The cells of its curtains of air, those of a cargo hold its items are in, or those of the
    /// ladder of a companionway.
    curtains: Cells,
    section: Section,
    /// Whether another goes on at its far end.
    goes_on: bool,
    /// How many of the lowest rows of its cells are a keel weighted with ballast
    /// (`BlockId::HullBallast`): one for a hollow hull, two for a pressure hull, whose floor
    /// holds its batteries.
    keel: i32,
}

const WIDE_9: Cells = &[([-2, 0, -2], [2, 8, 2])];
const WIDE_7: Cells = &[([-2, 0, -2], [2, 6, 2])];
const WIDE_4: Cells = &[([-2, 0, -2], [2, 3, 2])];
const WIDE_3: Cells = &[([-2, 0, -2], [2, 2, 2])];
const WIDE_1: Cells = &[([-2, 0, -2], [2, 0, 2])];
const SLIM_9: Cells = &[([-1, 0, -1], [1, 8, 1])];
const SLIM_4: Cells = &[([-1, 0, -1], [1, 3, 1])];
const SLIM_3: Cells = &[([-1, 0, -1], [1, 2, 1])];
const SLIM_1: Cells = &[([-1, 0, -1], [1, 0, 1])];
const COCKPIT: Cells = &[([-1, 0, -1], [1, 4, 1])];
/// Wide at its foot, and the collar it docks with.
const CAPSULE: Cells = &[([-2, 0, -2], [2, 1, 2]), ([-1, 2, -1], [1, 3, 1])];
/// Down along its strut to its foot.
const LEG: Cells = &[
    ([0, 0, -1], [0, 0, 0]),
    ([0, 1, -2], [0, 1, -1]),
    ([0, 2, -4], [0, 2, -2]),
    ([0, 3, -5], [0, 3, -4]),
];
/// The last cell of a landing leg, from its core, in its own axes.
pub const LEG_FOOT: Vec3 = Vec3::new(0.0, 3.0, -5.0);
const SWEPT: Cells = &[([-2, 0, 0], [2, 2, 0]), ([-2, 3, 0], [0, 5, 0])];
const BOOM: Cells = &[([0, 0, 0], [0, 6, 0])];
/// Four rails between two ends.
const TRUSS: Cells = &[
    ([-1, 0, -1], [1, 0, 1]),
    ([-1, 1, -1], [-1, 4, -1]),
    ([1, 1, -1], [1, 4, -1]),
    ([-1, 1, 1], [-1, 4, 1]),
    ([1, 1, 1], [1, 4, 1]),
    ([-1, 5, -1], [1, 5, 1]),
];
const ARRAY: Cells = &[([0, 0, 0], [0, 1, 0]), ([-2, 2, 0], [2, 13, 0])];
const PANEL: Cells = &[([-1, 0, 0], [1, 7, 0])];
/// The floor, the ceiling and the walls of a corridor five blocks long, of an airlock, of a
/// docking port.
const CORRIDOR: Cells = &[
    ([-2, 0, 0], [2, 4, 0]),
    ([-2, 0, 4], [2, 4, 4]),
    ([-2, 0, 1], [-2, 4, 3]),
    ([2, 0, 1], [2, 4, 3]),
];
const AIRLOCK: Cells = &[
    ([-2, 0, 0], [2, 3, 0]),
    ([-2, 0, 4], [2, 3, 4]),
    ([-2, 0, 1], [-2, 3, 3]),
    ([2, 0, 1], [2, 3, 3]),
];
const PORT: Cells = &[
    ([-2, 0, 0], [2, 1, 0]),
    ([-2, 0, 4], [2, 1, 4]),
    ([-2, 0, 1], [-2, 1, 3]),
    ([2, 0, 1], [2, 1, 3]),
];
/// A floor and a ceiling on four posts.
const JUNCTION: Cells = &[
    ([-2, 0, 0], [2, 4, 0]),
    ([-2, 0, 4], [2, 4, 4]),
    ([-2, 0, 1], [-2, 0, 3]),
    ([2, 0, 1], [2, 0, 3]),
    ([-2, 4, 1], [-2, 4, 3]),
    ([2, 4, 1], [2, 4, 3]),
];
/// The plate of seven blocks around the opening of five, at `y`, and what is between two.
const HABITAT: Cells = &[
    // its two ends
    ([-3, 0, -1], [3, 0, 0]),
    ([-3, 0, 4], [3, 0, 5]),
    ([-3, 0, 1], [-2, 0, 3]),
    ([2, 0, 1], [3, 0, 3]),
    ([-3, 8, -1], [3, 8, 0]),
    ([-3, 8, 4], [3, 8, 5]),
    ([-3, 8, 1], [-2, 8, 3]),
    ([2, 8, 1], [3, 8, 3]),
    // the floor, the ceiling, the walls
    ([-3, 1, -1], [3, 7, 0]),
    ([-3, 1, 5], [3, 7, 5]),
    ([-3, 1, 1], [-3, 7, 4]),
    ([3, 1, 1], [3, 7, 4]),
];
const DOME: Cells = &[
    ([-3, 0, -1], [3, 0, 0]),
    ([-3, 0, 4], [3, 0, 5]),
    ([-3, 0, 1], [-2, 0, 3]),
    ([2, 0, 1], [3, 0, 3]),
    ([-3, 1, -1], [3, 2, 0]),
    ([-3, 1, 5], [3, 2, 5]),
    ([-3, 1, 1], [-3, 2, 4]),
    ([3, 1, 1], [3, 2, 4]),
    ([-2, 3, 0], [2, 3, 4]),
];
/// A section four blocks long, but for the cells of its bays.
const HOLD: Cells = &[
    ([-2, 0, -2], [2, 0, 2]),
    ([-2, 1, -2], [2, 1, -1]),
    ([-2, 1, 0], [0, 1, 0]),
    ([2, 1, 0], [2, 1, 0]),
    ([-2, 1, 1], [2, 1, 2]),
    ([-2, 2, -2], [2, 2, -1]),
    ([-2, 2, 0], [-2, 2, 0]),
    ([0, 2, 0], [0, 2, 0]),
    ([2, 2, 0], [2, 2, 0]),
    ([-2, 2, 1], [2, 2, 2]),
    ([-2, 3, -2], [2, 3, 2]),
];
/// The cells of the hold where its items are, beside those of its core.
const BAYS: Cells = &[
    ([1, 1, 0], [1, 1, 0]),
    ([-1, 2, 0], [-1, 2, 0]),
    ([1, 2, 0], [1, 2, 0]),
];
const NONE: Cells = &[];
const BOTH_ENDS: Cells = &[([-1, 0, 1], [1, 0, 3]), ([-1, 3, 1], [1, 3, 3])];
const FAR_END: Cells = &[([-1, 1, 1], [1, 1, 3])];
// The hulls of the boats, laid flat: their deck at their core's row, `z = 0`, and down from it;
// a bow narrows a row at a time to its stem.
const SMALL_BOW: Cells = &[([-1, 0, 0], [1, 1, 0]), ([0, 2, 0], [0, 2, 0])];
const SMALL_HULL: Cells = &[([-1, 0, 0], [1, 1, 0])];
const SMALL_STERN: Cells = &[([-1, 0, 0], [1, 0, 0])];
const BOW: Cells = &[
    ([-2, 0, -1], [2, 1, 0]),
    ([-1, 2, -1], [1, 2, 0]),
    ([0, 3, -1], [0, 3, 0]),
];
const HULL_SECTION: Cells = &[([-2, 0, -1], [2, 2, 0])];
const STERN: Cells = &[([-2, 0, -1], [2, 1, 0])];
const LARGE_BOW: Cells = &[
    ([-3, 0, -2], [3, 2, 0]),
    ([-2, 3, -2], [2, 3, 0]),
    ([-1, 4, -2], [1, 4, 0]),
    ([0, 5, -2], [0, 5, 0]),
];
const LARGE_HULL: Cells = &[([-3, 0, -2], [3, 3, 0])];
const LARGE_STERN: Cells = &[([-3, 0, -2], [3, 2, 0])];
// The hollow hulls: four deep, their deck on top, their bottom and their sides, and between them
// a hold two blocks high that a player walks in. A companion and a bulkhead are slices of one
// block: the companion's deck opens on its ladder against a side, the bulkhead is a wall.
const HOLLOW_HULL: Cells = &[
    ([-2, 0, -3], [2, 2, -3]),
    ([-2, 0, -2], [-2, 2, -1]),
    ([2, 0, -2], [2, 2, -1]),
    ([-2, 0, 0], [2, 2, 0]),
];
const HULL_COMPANION: Cells = &[
    ([-2, 0, -3], [2, 0, -3]),
    ([-2, 0, -2], [-2, 0, -1]),
    ([2, 0, -2], [2, 0, -1]),
    ([-2, 0, 0], [-2, 0, 0]),
    ([0, 0, 0], [2, 0, 0]),
];
/// The ladder of a companionway, from its hatch down to the floor of the hold.
const HULL_LADDER: Cells = &[([-1, 0, -2], [-1, 0, 0])];
const HULL_BULKHEAD: Cells = &[([-2, 0, -3], [2, 0, 0])];
const LARGE_HOLLOW_HULL: Cells = &[
    ([-3, 0, -3], [3, 3, -3]),
    ([-3, 0, -2], [-3, 3, -1]),
    ([3, 0, -2], [3, 3, -1]),
    ([-3, 0, 0], [3, 3, 0]),
];
const LARGE_COMPANION: Cells = &[
    ([-3, 0, -3], [3, 0, -3]),
    ([-3, 0, -2], [-3, 0, -1]),
    ([3, 0, -2], [3, 0, -1]),
    ([-3, 0, 0], [-3, 0, 0]),
    ([-1, 0, 0], [3, 0, 0]),
];
const LARGE_LADDER: Cells = &[([-2, 0, -2], [-2, 0, 0])];
const LARGE_BULKHEAD: Cells = &[([-3, 0, -3], [3, 0, 0])];
// The hulls of the big ships: 9 wide and 4 deep, 5 for the hollow ones, whose hold is 3 high
const GREAT_BOW: Cells = &[
    ([-4, 0, -3], [4, 3, 0]),
    ([-3, 4, -3], [3, 4, 0]),
    ([-2, 5, -3], [2, 5, 0]),
    ([-1, 6, -3], [1, 6, 0]),
    ([0, 7, -3], [0, 7, 0]),
];
const GREAT_HULL: Cells = &[([-4, 0, -3], [4, 3, 0])];
const GREAT_STERN: Cells = &[([-4, 0, -3], [4, 2, 0])];
const GREAT_HOLLOW_HULL: Cells = &[
    ([-4, 0, -4], [4, 3, -4]),
    ([-4, 0, -3], [-4, 3, -1]),
    ([4, 0, -3], [4, 3, -1]),
    ([-4, 0, 0], [4, 3, 0]),
];
const GREAT_COMPANION: Cells = &[
    ([-4, 0, -4], [4, 0, -4]),
    ([-4, 0, -3], [-4, 0, -1]),
    ([4, 0, -3], [4, 0, -1]),
    ([-4, 0, 0], [-4, 0, 0]),
    ([-2, 0, 0], [4, 0, 0]),
];
const GREAT_LADDER: Cells = &[([-3, 0, -3], [-3, 0, 0])];
const GREAT_BULKHEAD: Cells = &[([-4, 0, -4], [4, 0, 0])];
// The fittings, put up from a deck or out of a transom
/// The seat, its console ahead of it.
const HELM_SEAT: Cells = &[([0, 0, 0], [0, 0, 1])];
/// Around its helm, which is in the middle of its floor.
const WHEELHOUSE: Cells = &[([-1, 0, -1], [1, 2, 1])];
const CABIN: Cells = &[([-1, 0, -1], [1, 1, 1])];
/// The leg at its core, the cowling over it.
const OUTBOARD: Cells = &[([0, 0, 0], [0, 0, 1])];
/// The propeller at its core, the rudder behind it.
const SCREW: Cells = &[([0, 0, 0], [0, 1, 0])];
const FUNNEL: Cells = &[([0, 0, 0], [0, 1, 0])];
/// The mast: its sail is drawn beside it, and takes no cell.
const MAST: Cells = &[([0, 0, 0], [0, 9, 0])];
/// The stay post at its core, the bowsprit out ahead; its sails are drawn ahead of the post.
const FORESAIL: Cells = &[([0, 0, 0], [0, 7, 0]), ([0, 0, 1], [0, 0, 3])];
const LIFEBOAT: Cells = &[([0, 0, -1], [0, 0, 1])];
const ONE: Cells = &[([0, 0, 0], [0, 0, 0])];
/// A deck of cabins, put up from a deck or from the roof of another: 7 wide, 2 high, 5 long.
const PASSENGER_DECK: Cells = &[([-3, 0, -2], [3, 1, 2])];
/// The bridge around its helm, in the middle of its floor, its wings out to 9 wide.
const SHIP_BRIDGE: Cells = &[([-4, 0, -1], [4, 1, 1])];
/// The post of the crane: its jib turns over it, and takes no cell.
const DECK_CRANE: Cells = &[([0, 0, 0], [0, 2, 0])];
/// A stern ramp, put out of a transom at the deck's row: its hinge plate, and raised, the door
/// it makes over it. Lowered (`naval::RAMP_LOWERED`), only the plate: the flap lies out on the
/// quay, drawn and felt by the vehicles (`server::vehicles::physics`), not in the grid.
const STERN_RAMP: Cells = &[([-3, 0, 0], [3, 0, 4])];
const STERN_RAMP_LOWERED: Cells = &[([-3, 0, 0], [3, 0, 0])];
/// The gallows of a trawl: two posts across the stern and the beam over them, the winch at their
/// foot (`docs/rfcs/ship-modules.md`, Trades of the sea).
const TRAWL_WINCH: Cells = &[([-1, 0, 0], [1, 1, 0])];

// The pressure hulls of a submarine (`super::submarine`): five wide and five deep, their deck at
// their core's row and their keel four under it. A section is a shell around the crew's room,
// three wide and two high over a floor that holds the batteries; the bow and the stern close
// the run, narrowing to their ends.
const PRESSURE_BOW: Cells = &[
    ([-2, 0, -4], [2, 1, 0]),
    ([-1, 2, -3], [1, 2, -1]),
    ([0, 3, -2], [0, 3, -2]),
];
const PRESSURE_HULL: Cells = &[
    ([-2, 0, -4], [2, 2, -3]),
    ([-2, 0, -2], [-2, 2, -1]),
    ([2, 0, -2], [2, 2, -1]),
    ([-2, 0, 0], [2, 2, 0]),
];
/// A ballast tank: a section of the same run, all of it tank but its keel; it shuts the room
/// of the sections beside it.
const BALLAST_TANK: Cells = &[([-2, 0, -4], [2, 2, 0])];
/// A section under the sail of a conning tower: the sail stands on its deck ahead, its hatch
/// (`submarine::HATCH`) opens in the deck behind it, over a ladder down into the room.
const CONNING_TOWER: Cells = &[
    ([-2, 0, -4], [2, 2, -3]),
    ([-2, 0, -2], [-2, 2, -1]),
    ([2, 0, -2], [2, 2, -1]),
    ([-2, 0, 0], [2, 2, 0]),
    ([0, 0, 1], [0, 1, 3]),
];
const CONNING_LADDER: Cells = &[([-1, 2, -2], [-1, 2, -1])];
const PRESSURE_STERN: Cells = &[
    ([-2, 0, -4], [2, 0, 0]),
    ([-1, 1, -3], [1, 1, -1]),
    ([0, 2, -2], [0, 2, -2]),
];
/// A diving bell's davit, put out of a transom at the deck's row: its post, and its arm out over
/// the water; the bell hangs under it (`bell`), and its cable down to the bell.
const BELL_DAVIT: Cells = &[([0, 0, 0], [0, 0, 2]), ([0, 1, 2], [0, 3, 2])];

use Section::{Ring, Solid};

pub static MODULES: [Module; 74] = [
    module(
        BlockId::HeavyEngine,
        "heavy_engine",
        WIDE_7,
        Solid(2),
        false,
    ),
    module(BlockId::MainEngine, "main_engine", SLIM_4, Solid(1), false),
    module(BlockId::IonDrive, "ion_drive", SLIM_3, Solid(1), false),
    module(BlockId::TankSection, "tank_section", WIDE_4, Solid(2), true),
    module(BlockId::SlimTank, "slim_tank", SLIM_4, Solid(1), true),
    module(
        BlockId::ServiceSection,
        "service_section",
        WIDE_3,
        Solid(2),
        true,
    ),
    module(BlockId::Capsule, "capsule", CAPSULE, Solid(2), false),
    module(BlockId::NoseCone, "nose_cone", SLIM_3, Solid(1), false),
    module(
        BlockId::CockpitNose,
        "cockpit_nose",
        COCKPIT,
        Solid(1),
        false,
    ),
    module(BlockId::SweptWing, "swept_wing", SWEPT, Solid(0), false),
    module(BlockId::LandingLeg, "landing_leg", LEG, Solid(0), false),
    module(BlockId::SolarWing, "solar_wing", BOOM, Solid(0), false),
    module(
        BlockId::NuclearEngine,
        "nuclear_engine",
        WIDE_9,
        Solid(2),
        false,
    ),
    module(
        BlockId::SolidBooster,
        "solid_booster",
        SLIM_9,
        Solid(1),
        false,
    ),
    module(BlockId::Decoupler, "decoupler", WIDE_1, Solid(2), true),
    module(
        BlockId::SlimDecoupler,
        "slim_decoupler",
        SLIM_1,
        Solid(1),
        true,
    ),
    module(BlockId::Corridor, "corridor", CORRIDOR, Ring, true),
    module(BlockId::Junction, "junction", JUNCTION, Ring, true),
    curtained(BlockId::Airlock, "airlock", AIRLOCK, BOTH_ENDS, true),
    module(BlockId::Dome, "dome", DOME, Ring, false),
    module(BlockId::Habitat, "habitat", HABITAT, Ring, true),
    curtained(BlockId::DockingPort, "docking_port", PORT, FAR_END, false),
    module(BlockId::Truss, "truss", TRUSS, Solid(1), true),
    module(BlockId::SolarArray, "solar_array", ARRAY, Solid(0), false),
    module(BlockId::Radiator, "radiator", PANEL, Solid(0), false),
    module(
        BlockId::ManeuveringRing,
        "maneuvering_ring",
        WIDE_1,
        Solid(2),
        true,
    ),
    module(
        BlockId::SlimManeuveringRing,
        "slim_maneuvering_ring",
        SLIM_1,
        Solid(1),
        true,
    ),
    Module {
        curtains: BAYS,
        ..module(BlockId::CargoHold, "cargo_hold", HOLD, Solid(2), true)
    },
    module(BlockId::Connector, "connector", SLIM_1, Solid(1), false),
    module(BlockId::SmallBow, "small_bow", SMALL_BOW, Solid(1), false),
    module(BlockId::SmallHull, "small_hull", SMALL_HULL, Solid(1), true),
    module(
        BlockId::SmallStern,
        "small_stern",
        SMALL_STERN,
        Solid(1),
        false,
    ),
    module(BlockId::HullBow, "hull_bow", BOW, Solid(2), false),
    module(
        BlockId::HullSection,
        "hull_section",
        HULL_SECTION,
        Solid(2),
        true,
    ),
    module(BlockId::Stern, "stern", STERN, Solid(2), false),
    module(BlockId::LargeBow, "large_bow", LARGE_BOW, Solid(3), false),
    module(BlockId::LargeHull, "large_hull", LARGE_HULL, Solid(3), true),
    module(
        BlockId::LargeStern,
        "large_stern",
        LARGE_STERN,
        Solid(3),
        false,
    ),
    module(BlockId::HelmSeat, "helm_seat", HELM_SEAT, Solid(0), false),
    module(
        BlockId::Wheelhouse,
        "wheelhouse",
        WHEELHOUSE,
        Solid(0),
        false,
    ),
    module(BlockId::ShipWheel, "ship_wheel", HELM_SEAT, Solid(0), false),
    module(BlockId::Cabin, "cabin", CABIN, Solid(0), false),
    module(
        BlockId::OutboardMotor,
        "outboard_motor",
        OUTBOARD,
        Solid(0),
        false,
    ),
    module(BlockId::ShipScrew, "ship_screw", SCREW, Solid(0), false),
    module(BlockId::ShipFunnel, "ship_funnel", FUNNEL, Solid(0), false),
    module(BlockId::SailMast, "sail_mast", MAST, Solid(0), false),
    module(BlockId::Foresail, "foresail", FORESAIL, Solid(0), false),
    module(BlockId::Lifeboat, "lifeboat", LIFEBOAT, Solid(0), false),
    module(BlockId::AnchorWinch, "anchor_winch", ONE, Solid(0), false),
    hollow(BlockId::HollowHull, "hollow_hull", HOLLOW_HULL, NONE, 2),
    hollow(
        BlockId::HullCompanion,
        "hull_companion",
        HULL_COMPANION,
        HULL_LADDER,
        2,
    ),
    hollow(
        BlockId::HullBulkhead,
        "hull_bulkhead",
        HULL_BULKHEAD,
        NONE,
        2,
    ),
    hollow(
        BlockId::LargeHollowHull,
        "large_hollow_hull",
        LARGE_HOLLOW_HULL,
        NONE,
        3,
    ),
    hollow(
        BlockId::LargeCompanion,
        "large_companion",
        LARGE_COMPANION,
        LARGE_LADDER,
        3,
    ),
    hollow(
        BlockId::LargeBulkhead,
        "large_bulkhead",
        LARGE_BULKHEAD,
        NONE,
        3,
    ),
    module(BlockId::GreatBow, "great_bow", GREAT_BOW, Solid(4), false),
    module(BlockId::GreatHull, "great_hull", GREAT_HULL, Solid(4), true),
    module(
        BlockId::GreatStern,
        "great_stern",
        GREAT_STERN,
        Solid(4),
        false,
    ),
    hollow(
        BlockId::GreatHollowHull,
        "great_hollow_hull",
        GREAT_HOLLOW_HULL,
        NONE,
        4,
    ),
    hollow(
        BlockId::GreatCompanion,
        "great_companion",
        GREAT_COMPANION,
        GREAT_LADDER,
        4,
    ),
    hollow(
        BlockId::GreatBulkhead,
        "great_bulkhead",
        GREAT_BULKHEAD,
        NONE,
        4,
    ),
    // a deck stacks on the roof of the one under it (`aligned`)
    module(
        BlockId::PassengerDeck,
        "passenger_deck",
        PASSENGER_DECK,
        Solid(3),
        true,
    ),
    module(
        BlockId::ShipBridge,
        "ship_bridge",
        SHIP_BRIDGE,
        Solid(4),
        false,
    ),
    module(
        BlockId::DeckCrane,
        "deck_crane",
        DECK_CRANE,
        Solid(0),
        false,
    ),
    module(
        BlockId::SternRamp,
        "stern_ramp",
        STERN_RAMP,
        Solid(0),
        false,
    ),
    module(
        BlockId::TrawlWinch,
        "trawl_winch",
        TRAWL_WINCH,
        Solid(0),
        false,
    ),
    pressure(BlockId::PressureBow, "pressure_bow", PRESSURE_BOW, false),
    pressure(BlockId::PressureHull, "pressure_hull", PRESSURE_HULL, true),
    pressure(BlockId::PortholeHull, "porthole_hull", PRESSURE_HULL, true),
    // a tank of steel plates flooded and blown, a section of the run with no room in it, over
    // its keel weights
    pressure(BlockId::BallastTank, "ballast_tank", BALLAST_TANK, true),
    Module {
        curtains: CONNING_LADDER,
        ..pressure(BlockId::ConningTower, "conning_tower", CONNING_TOWER, true)
    },
    pressure(
        BlockId::PressureStern,
        "pressure_stern",
        PRESSURE_STERN,
        false,
    ),
    module(BlockId::Searchlight, "searchlight", ONE, Solid(0), false),
    module(
        BlockId::DivingBell,
        "diving_bell",
        BELL_DAVIT,
        Solid(0),
        false,
    ),
];

const fn module(
    id: BlockId,
    model: &'static str,
    cells: Cells,
    section: Section,
    goes_on: bool,
) -> Module {
    Module {
        id,
        model,
        cells,
        curtains: NONE,
        section,
        goes_on,
        keel: 0,
    }
}

/// A hollow hull `half` blocks to each side of its axis: its keel weighted, `ladder` its
/// companionway's ladder.
const fn hollow(
    id: BlockId,
    model: &'static str,
    cells: Cells,
    ladder: Cells,
    half: i32,
) -> Module {
    Module {
        curtains: ladder,
        keel: 1,
        ..module(id, model, cells, Solid(half), true)
    }
}

/// A pressure hull: two rows of its keel weighted, under the room of its crew.
const fn pressure(id: BlockId, model: &'static str, cells: Cells, goes_on: bool) -> Module {
    Module {
        keel: 2,
        ..module(id, model, cells, Solid(2), goes_on)
    }
}

const fn curtained(
    id: BlockId,
    model: &'static str,
    cells: Cells,
    curtains: Cells,
    goes_on: bool,
) -> Module {
    Module {
        curtains,
        ..module(id, model, cells, Ring, goes_on)
    }
}

/// The boxes of the cells of `module` whose core is `block`: a stern ramp lowered keeps only
/// its plate; a diving bell hangs as deep as it is lowered (`bell::body`).
fn boxes_of(module: &Module, block: &BlockData) -> Vec<Box3> {
    if module.id == BlockId::SternRamp && super::ramp::is_lowered(block) {
        STERN_RAMP_LOWERED.to_vec()
    } else if module.id == BlockId::DivingBell {
        let mut boxes = module.cells.to_vec();
        boxes.extend(super::bell::body(super::bell::depth_of(block)));
        boxes
    } else {
        module.cells.to_vec()
    }
}

/// A box of cells of a module's axes, its corners included.
pub type Box3 = ([i32; 3], [i32; 3]);

/// The cells, in the grid, of boxes of the axes of a module whose core is `block` at `at`.
fn cells_of(cells: &[Box3], at: IVec3, block: &BlockData) -> Vec<IVec3> {
    let turn = axes(block);
    let mut found = Vec::new();
    for (lo, hi) in cells {
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    let local = Vec3::new(x as f32, y as f32, z as f32);
                    found.push(at + (turn * local).round().as_ivec3());
                }
            }
        }
    }
    found
}

impl Module {
    /// The module whose core is a block `id`.
    pub fn of(id: BlockId) -> Option<&'static Self> {
        // the engine blocks of the modules follow one another: most blocks are told at once
        if id.index() < BlockId::HeavyEngine.index() || id.index() >= BlockId::ModuleFrame.index() {
            return None;
        }
        MODULES.iter().find(|module| module.id == id)
    }

    /// The cells, in the grid, of one whose core is `block` at `at`, its core's among them and
    /// those of its curtains too.
    pub fn cells_at(&self, at: IVec3, block: &BlockData) -> Vec<IVec3> {
        let mut cells = cells_of(&boxes_of(self, block), at, block);
        cells.extend(self.curtains_at(at, block));
        cells
    }

    /// The cells of its curtains of air, likewise: those of the ladder of a companionway or a
    /// conning tower, and of the cable of a diving bell.
    pub fn curtains_at(&self, at: IVec3, block: &BlockData) -> Vec<IVec3> {
        if self.id == BlockId::DivingBell {
            return cells_of(&super::bell::cable(super::bell::depth_of(block)), at, block);
        }
        cells_of(self.curtains, at, block)
    }

    /// The block those cells are filled with.
    fn curtain(&self) -> BlockId {
        match self.id {
            BlockId::CargoHold => BlockId::CargoBay,
            // a cable is climbed and walked through, as a ladder
            BlockId::HullCompanion
            | BlockId::LargeCompanion
            | BlockId::GreatCompanion
            | BlockId::ConningTower
            | BlockId::DivingBell => BlockId::CompanionLadder,
            _ => BlockId::AirCurtain,
        }
    }

    /// The blocks that fill `frames`, its cells but its core's, when its core is `block` at `at`:
    /// those of its curtains and of an open hatch, those of its keel if it is weighted and of the
    /// wall of a diving bell, frames for the rest.
    fn fillings(&self, at: IVec3, block: &BlockData, frames: &[IVec3]) -> Vec<BlockId> {
        let curtains = self.curtains_at(at, block);
        let keel = self.cells.iter().map(|(lo, _)| lo[2]).min().unwrap_or(0);
        let turn = axes(block).transpose();
        let hatch = super::submarine::open_hatch(at, block);
        let bell = if self.id == BlockId::DivingBell {
            cells_of(&super::bell::walls(super::bell::depth_of(block)), at, block)
        } else {
            Vec::new()
        };
        frames
            .iter()
            .map(|cell| {
                let height = (turn * (*cell - at).as_vec3()).z.round() as i32;
                if curtains.contains(cell) || hatch == Some(*cell) {
                    self.curtain()
                } else if height < keel + self.keel || bell.contains(cell) {
                    BlockId::HullBallast
                } else {
                    BlockId::ModuleFrame
                }
            })
            .collect()
    }

    /// Whether it is a hollow module of a station, with an opening at its foot.
    pub fn is_ring(&self) -> bool {
        self.section == Section::Ring
    }

    /// Whether its end meets one of `other`: some of their cells touch once they are in line.
    fn meets(&self, other: &Self) -> bool {
        match (self.section, other.section) {
            (Ring, Ring) => true,
            (Ring, Solid(half)) | (Solid(half), Ring) => half >= 2,
            (Solid(a), Solid(b)) => a > 0 && b > 0,
        }
    }

    /// Its axis at its foot, from its core, when that is `block`.
    fn axis(&self, block: &BlockData) -> IVec3 {
        if self.is_ring() {
            (axes(block).z_axis * 2.0).round().as_ivec3()
        } else {
            IVec3::ZERO
        }
    }

    /// How far it goes out of the block it is placed against, in blocks.
    pub fn length(&self) -> i32 {
        self.cells
            .iter()
            .map(|(_, hi)| hi[1] + 1)
            .max()
            .unwrap_or(1)
    }
}

/// The axes of a module whose core is `block`, in the grid's.
pub fn axes(block: &BlockData) -> Mat3 {
    let out = facing(block).as_vec3();
    let up = if out.y == 0.0 {
        Vec3::Y
    } else {
        block.direction.offset().as_vec3()
    };
    Mat3::from_cols(out.cross(up), out, up)
}

/// The turn of a module whose core is `block`, in the grid.
pub fn rotation(block: &BlockData) -> Quat {
    Quat::from_mat3(&axes(block))
}

/// Whether `block` is of a module broken down.
pub fn is_faulty(block: &BlockData) -> bool {
    let of_a_module =
        (BlockId::HeavyEngine.index()..=BlockId::HullBallast.index()).contains(&block.id.index());
    of_a_module && block.level & FAULT != 0
}

/// Whether the engine `block` at `at` of `vehicle` fires into another of its blocks, as that of an
/// upper stage does until the one under it is dropped (`stages`): it does not burn.
pub fn is_covered(vehicle: &Vehicle, at: IVec3, block: &BlockData) -> bool {
    matches!(
        block.id,
        BlockId::HeavyEngine | BlockId::MainEngine | BlockId::NuclearEngine | BlockId::IonDrive
    ) && Module::of(block.id).is_some_and(|module| {
        let mouth = at + facing(block) * module.length();
        vehicle.block(mouth).is_some()
    })
}

/// Whether the cells the module at `at` takes as `to` are free of other blocks than its own as
/// `from`.
pub(super) fn has_room(vehicle: &Vehicle, at: IVec3, from: &BlockData, to: &BlockData) -> bool {
    let Some(module) = Module::of(to.id) else {
        return false;
    };
    let own = module.cells_at(at, from);
    module
        .cells_at(at, to)
        .into_iter()
        .all(|cell| own.contains(&cell) || vehicle.block(cell).is_none())
}

/// Breaks the modules whose cores are at `cores` down, or repairs them, the grid weighed again
/// once.
pub fn set_faults(vehicle: &mut Vehicle, cores: &[IVec3], faulty: bool) {
    for &at in cores {
        let Some(core) = vehicle.block(at).copied() else {
            continue;
        };
        let Some(module) = Module::of(core.id) else {
            continue;
        };
        for cell in module.cells_at(at, &core) {
            if let Some(mut block) = vehicle.block(cell).copied() {
                block.level = if faulty {
                    block.level | FAULT
                } else {
                    block.level & !FAULT
                };
                vehicle.grid.set_block(cell, block);
            }
        }
    }
    vehicle.take_in_edits();
}

/// Turns the curtains of the module whose core is `block` at `at` on or off.
pub fn set_curtains(grid: &mut ChunkMap, at: IVec3, block: &BlockData, on: bool) {
    let Some(module) = Module::of(block.id) else {
        return;
    };
    for cell in module.curtains_at(at, block) {
        let Some(mut curtain) = grid.get_block(cell).copied() else {
            continue;
        };
        let level = if on {
            curtain.level | LIVE
        } else {
            curtain.level & !LIVE
        };
        if curtain.id == BlockId::AirCurtain && level != curtain.level {
            curtain.level = level;
            grid.set_block(cell, curtain);
        }
    }
}

/// Where the core `block` of a module goes when it is put at `at` against the face `face` of the
/// block at `hit` of `grid`: on the axis of the module that block is of when their ends meet,
/// and a booster against a decoupler hung from it, its nose up. Else `at`, as it is.
pub fn aligned(
    grid: &ChunkMap,
    hit: IVec3,
    face: IVec3,
    at: IVec3,
    block: BlockData,
) -> (IVec3, BlockData) {
    let as_it_is = (at, block);
    let Some(module) = Module::of(block.id) else {
        return as_it_is;
    };
    let Some((core_at, core)) = core_at(grid, hit) else {
        return as_it_is;
    };
    let on = Module::of(core.id).expect("a core");
    let out = facing(&core);
    if core.id == BlockId::SlimDecoupler && module.id == BlockId::SolidBooster && face == out {
        if face.y != 0 {
            return as_it_is;
        }
        let hung = facing_block(block.id, IVec3::NEG_Y);
        return (core_at + face * 2 + IVec3::Y * (module.length() / 2), hung);
    }
    if !module.meets(on) {
        return as_it_is;
    }
    let mut block = block;
    // end to end, a module that stands keeps the sides of the one under it
    if face.y != 0 && out.y != 0 {
        block.direction = core.direction;
    }
    let foot = core_at + on.axis(&core);
    let axis = if face == out && on.goes_on {
        foot + out * on.length()
    } else if face == -out {
        foot - out
    } else if on.id == BlockId::Junction && face.dot(out) == 0 && face.y == 0 && out.y == 0 {
        foot + out * 2 + face * 3
    } else {
        return as_it_is;
    };
    (axis - module.axis(&block), block)
}

/// The core of the module the block at `cell` is of: itself, or a frame's.
pub fn core_at(grid: &ChunkMap, cell: IVec3) -> Option<(IVec3, BlockData)> {
    let block = *grid.get_block(cell)?;
    if Module::of(block.id).is_some() {
        return Some((cell, block));
    }
    core_of(grid, cell)
}

/// `block` at `cell` seen in a mirror that stands along the middle of `vehicle`, through its
/// helm (its Core without one): where its twin on the other side goes. None on the mirror.
pub fn mirrored(vehicle: &Vehicle, cell: IVec3, block: BlockData) -> Option<(IVec3, BlockData)> {
    let found = parts::parts_of(vehicle.blocks());
    let middle = found
        .iter()
        .find(|part| part.kind == parts::PartKind::Helm)
        .or_else(|| found.iter().find(|part| part.kind == parts::PartKind::Core))?
        .cell;
    let right = super::flight::Axes::of(&found).right.round().as_ivec3();
    let aside = (cell - middle).dot(right);
    if aside == 0 {
        return None;
    }
    let mut block = block;
    let direction = block.direction.offset();
    if direction.dot(right) != 0 {
        block.direction = BlockDirection::toward(-direction).unwrap_or(block.direction);
    }
    Some((cell - right * (2 * aside), block))
}

/// The cores of the modules among `blocks`.
pub fn cores(blocks: impl IntoIterator<Item = (IVec3, BlockData)>) -> Vec<(IVec3, BlockData)> {
    blocks
        .into_iter()
        .filter(|(_, block)| Module::of(block.id).is_some())
        .collect()
}

/// Whether a block `id` fills a cell of a module whose core is elsewhere.
pub fn is_filling(id: BlockId) -> bool {
    matches!(
        id,
        BlockId::ModuleFrame
            | BlockId::AirCurtain
            | BlockId::CargoBay
            | BlockId::CompanionLadder
            | BlockId::HullBallast
    )
}

/// The core of the module the frame, the curtain or the bay at `cell` is of.
pub fn core_of(grid: &ChunkMap, cell: IVec3) -> Option<(IVec3, BlockData)> {
    if !is_filling(grid.get_block(cell)?.id) {
        return None;
    }
    // its core is within the longest module's reach, whichever way that goes: the nearest first
    let reach = MODULES.iter().map(Module::length).max().unwrap_or(1);
    for far in 1..=reach {
        for x in -far..=far {
            for y in -far..=far {
                // the shell of the box this far
                let inside = x.abs() < far && y.abs() < far;
                for z in (-far..=far).step_by(if inside { 2 * far as usize } else { 1 }) {
                    let at = cell + IVec3::new(x, y, z);
                    let Some(block) = grid.get_block(at).copied() else {
                        continue;
                    };
                    let holds = Module::of(block.id)
                        .is_some_and(|module| module.cells_at(at, &block).contains(&cell));
                    if holds {
                        return Some((at, block));
                    }
                }
            }
        }
    }
    None
}

/// What `settle` changed.
#[derive(Debug, Default, PartialEq)]
pub struct Settled {
    /// The cells changed.
    pub changed: BTreeSet<[i32; 3]>,
    /// The cores taken out again, with no room for their module.
    pub refused: Vec<BlockId>,
    /// What the containers taken out held, with their cells.
    pub spilled: Vec<(IVec3, crate::world::Container)>,
}

/// Makes the modules of `grid`, whose blocks are `blocks`, whole: a core without any frame gets
/// its own, or is taken out where a block is in the way; one that lost a frame goes with all the
/// others; and a frame of no module goes. `emptied` are the cells the edit just took out: a core
/// whose only frame is one of them lost it, and goes, rather than getting it back.
pub fn settle(grid: &mut ChunkMap, blocks: &[(IVec3, BlockData)], emptied: &[IVec3]) -> Settled {
    let mut settled = Settled::default();
    let mut loose: BTreeSet<[i32; 3]> = blocks
        .iter()
        .filter(|(_, block)| is_filling(block.id))
        .map(|(cell, _)| cell.to_array())
        .collect();
    let cores = cores(blocks.iter().copied());
    if loose.is_empty() && cores.is_empty() {
        return settled;
    }
    let mut missing: BTreeMap<[i32; 3], (Vec<IVec3>, Vec<BlockId>, bool)> = BTreeMap::new();
    for (at, block) in &cores {
        let module = Module::of(block.id).expect("a core");
        let frames: Vec<IVec3> = module
            .cells_at(*at, block)
            .into_iter()
            .filter(|cell| cell != at)
            .collect();
        if frames.iter().all(|cell| loose.contains(&cell.to_array())) {
            for cell in frames {
                loose.remove(&cell.to_array());
            }
        } else {
            let fillings = module.fillings(*at, block, &frames);
            let broken = frames.iter().any(|cell| emptied.contains(cell));
            missing.insert(at.to_array(), (frames, fillings, broken));
        }
    }
    for (at, (frames, fillings, broken)) in missing {
        let at = IVec3::from_array(at);
        // A frame left loose by no other module is free too: a module that changes its shape (a
        // ramp raised) takes back the frames it had.
        let free = |cell: &IVec3| {
            super::in_grid(*cell)
                && (grid.get_block(*cell).is_none() || loose.contains(&cell.to_array()))
        };
        if !broken && frames.iter().all(free) {
            for (cell, filling) in frames.into_iter().zip(fillings) {
                loose.remove(&cell.to_array());
                super::load_chunk(grid, crate::world::global_block_to_chunk_pos(&cell));
                grid.set_block(cell, BlockData::new(filling, BlockDirection::Front));
                settled.changed.insert(cell.to_array());
            }
            continue;
        }
        super::spill(grid, at, &mut settled.spilled);
        let core = grid.remove_block(at).map(|block| block.id);
        settled.changed.insert(at.to_array());
        if !broken && !frames.iter().any(|cell| loose.contains(&cell.to_array())) {
            settled.refused.extend(core);
        }
    }
    for cell in loose {
        super::spill(grid, IVec3::from_array(cell), &mut settled.spilled);
        grid.remove_block(IVec3::from_array(cell));
        settled.changed.insert(cell);
    }
    settled
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::parts::facing_block;
    use crate::vehicles::{Vehicle, VehiclePose};
    use crate::world::SIX_OFFSETS;

    fn ship(id: BlockId, toward: IVec3) -> Vehicle {
        let core = BlockData::new(BlockId::VehicleCore, BlockDirection::Front);
        Vehicle::from_blocks(
            [(-toward, core), (IVec3::ZERO, facing_block(id, toward))],
            VehiclePose::default(),
        )
    }

    /// The bug caught: a module whose frames are not where its model is, or that overlap its
    /// mount, once it is turned.
    #[test]
    fn a_module_placed_any_way_takes_all_its_cells_out_of_its_mount() {
        for module in &MODULES {
            for toward in SIX_OFFSETS {
                let ship = ship(module.id, toward);
                let cells = module.cells_at(IVec3::ZERO, ship.block(IVec3::ZERO).unwrap());
                let unique: BTreeSet<_> = cells.iter().map(|cell| cell.to_array()).collect();
                assert_eq!(unique.len(), cells.len(), "{:?}", module.id);
                assert_eq!(
                    ship.len(),
                    cells.len() + 1,
                    "{:?} toward {toward}",
                    module.id
                );
                assert!(cells.iter().all(|cell| cell.dot(toward) >= 0));
                assert!(
                    ship.clone().split_off().is_empty(),
                    "{:?} holds together",
                    module.id
                );
            }
        }
    }

    #[test]
    fn a_frame_broken_takes_the_module_away_and_nothing_else() {
        // a module of one cell, as the windlass, has no frame to break
        for module in MODULES.iter().filter(|module| module.cells != ONE) {
            let mut ship = ship(module.id, IVec3::Y);
            let core = *ship.block(IVec3::ZERO).unwrap();
            let frame = *module.cells_at(IVec3::ZERO, &core).last().unwrap();
            assert_eq!(core_of(&ship.grid, frame), Some((IVec3::ZERO, core)));
            ship.set_block(frame, None).unwrap();
            assert_eq!(ship.len(), 1, "{:?}", module.id);
            assert!(ship.take_refused().is_empty());
        }
    }

    #[test]
    fn a_module_with_a_block_in_its_way_is_refused_and_breaks_nothing() {
        let mut ship = ship(BlockId::TankSection, IVec3::Y);
        let before = ship.len();
        let beside = facing_block(BlockId::HeavyEngine, IVec3::X);
        ship.set_block(IVec3::new(2, -1, 0), Some(beside)).unwrap();
        assert_eq!(ship.len(), before);
        assert_eq!(ship.take_refused(), [BlockId::HeavyEngine]);
    }
}
