//! What each electrical block is (`PowerKind`), what it does in a network (`Role`), and the
//! meaning of the bits of its `BlockData::level` (`state`): only coarse visual stages live there,
//! never an amount of energy (D6).

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{BlockData, BlockId, ChunkMap};

/// What an electrical block is. The lit and hot variants of a block are of its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PowerKind {
    Cable,
    Pole,
    Breaker,
    /// The combustion generator.
    Generator,
    Solar,
    Wind,
    WaterWheel,
    /// The lightning rod.
    Rod,
    Battery,
    /// The induction furnace.
    Induction,
    Drill,
    Tesla,
    /// The air regenerator (`super::regen`).
    Regenerator,
    /// The electric motor of a vehicle (`vehicles::parts::PartKind::Motor`): it asks what its
    /// vehicle's drive asked of it (`super::aboard`), nothing in the world.
    Motor,
    /// The ion thruster of a vehicle (`vehicles::parts::PartKind::IonThruster`): it asks what its
    /// throttle asked of it (`super::aboard`), nothing in the world.
    IonThruster,
    /// The ship plug of a vehicle (`vehicles::parts::PartKind::Plug`): it gives what the shore
    /// socket its front rests against put in its buffer (`PowerCell::energy`).
    Plug,
    /// The shore socket, in the world: it asks for the room of the buffer of the ship plug
    /// resting against it.
    Socket,
    /// A big engine of a vehicle (`vehicles::modules`), whose pumps ask what its throttle asks.
    Pumps,
    /// What a module of a vehicle is made of, which carries power.
    Frame,
    /// A module whose curtains hold the air of a ship while they have power
    /// (`vehicles::modules`).
    Curtain,
    /// A solid booster of a vehicle, which carries power and counts in its cell what it burnt
    /// (`vehicles::stages`).
    Booster,
    /// The gravity generator (`world::gravity_generator`), a block of a pack
    /// (`Behaviour::GravityGenerator`): it asks its rate for each cell of the sealed room it
    /// faces, and gives it weight as far as it is fed.
    Gravity,
    /// An air curtain laid as a block (`BlockId::HangarCurtain`): it holds the air while it gets
    /// its power (`state::LIVE`), in the world and aboard.
    Field,
}

/// What a block does in its network's balance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    /// Carries power and does nothing else.
    Conductor,
    /// Offers power.
    Producer,
    /// Takes the surplus and gives it back when the network is short.
    Storage,
    /// Asks for power.
    Consumer,
}

impl PowerKind {
    pub fn role(self) -> Role {
        match self {
            Self::Cable | Self::Pole | Self::Breaker | Self::Frame | Self::Booster => {
                Role::Conductor
            }
            Self::Generator
            | Self::Solar
            | Self::Wind
            | Self::WaterWheel
            | Self::Rod
            | Self::Plug => Role::Producer,
            Self::Battery => Role::Storage,
            Self::Induction
            | Self::Drill
            | Self::Tesla
            | Self::Regenerator
            | Self::Motor
            | Self::IonThruster
            | Self::Pumps
            | Self::Curtain
            | Self::Field
            | Self::Socket
            | Self::Gravity => Role::Consumer,
        }
    }

    /// The rank a consumer is served in aboard a vehicle whose power is short: the air first, the
    /// jets last.
    pub fn rank_aboard(self) -> u8 {
        match self {
            Self::Regenerator | Self::Curtain | Self::Field => 0,
            Self::Motor | Self::IonThruster | Self::Pumps => 2,
            _ => 1,
        }
    }

    /// Whether it makes power from the world for free (sun, wind, water), and so gives it
    /// before the generators burn anything.
    pub fn is_free(self) -> bool {
        matches!(self, Self::Solar | Self::Wind | Self::WaterWheel)
    }

    /// Whether it works on a vehicle's grid (`docs/rfcs/electricity-aboard.md`): all but the
    /// devices that need the world around them (a rotor's disk, water, the strikes, digging, the
    /// mobs, a furnace's dialog, the shore), which say
    /// `PowerStatus::NotOnVehicles` there and do nothing.
    pub fn works_aboard(self) -> bool {
        !matches!(
            self,
            Self::Wind
                | Self::WaterWheel
                | Self::Rod
                | Self::Drill
                | Self::Tesla
                | Self::Induction
                | Self::Socket
                | Self::Gravity
        )
    }

    /// Whether it works in the world: all but the devices of vehicles (a ship plug, an electric
    /// motor, an ion thruster), which say `PowerStatus::OnlyOnVehicles` there and do nothing.
    pub fn works_in_world(self) -> bool {
        !matches!(
            self,
            Self::Plug | Self::Motor | Self::IonThruster | Self::Pumps | Self::Curtain
        )
    }

    /// Whether a block of it is turned toward the player who places it, as a furnace: it has a
    /// front (bars, a fire, a lever, a regenerator's vent, which breathes into the room of the
    /// player, a socket's outlet, a gravity generator's face, toward the room it weighs), or a
    /// rotor or a wheel that must face the wind or the water.
    pub fn faces_placer(self) -> bool {
        matches!(
            self,
            Self::Breaker
                | Self::Generator
                | Self::Battery
                | Self::Induction
                | Self::Wind
                | Self::WaterWheel
                | Self::Regenerator
                | Self::Socket
                | Self::Gravity
        )
    }

    /// Whether it keeps a state of its own, a `PowerCell`: stored energy (a plug's buffer), work
    /// done, a timer.
    pub fn holds_cell(self) -> bool {
        matches!(
            self,
            Self::Battery
                | Self::Generator
                | Self::Induction
                | Self::Drill
                | Self::Tesla
                | Self::Rod
                | Self::Regenerator
                | Self::Plug
                | Self::Booster
                | Self::Gravity
        )
    }
}

impl BlockId {
    /// What the block is, if it is an electrical one. The drill pipe is none: the drill's hole,
    /// not part of a network.
    pub fn power(self) -> Option<PowerKind> {
        self.engine_power()
            .or_else(|| behaviour_power(self.behaviour()))
    }

    /// What the block is, if it is an electrical one of the engine's, which its constant names:
    /// `power` but for the blocks of packs, known by their behaviour (`behaviour_power`).
    pub(crate) fn engine_power(self) -> Option<PowerKind> {
        use PowerKind as K;
        Some(match self {
            Self::PowerCable | Self::Pipe => K::Cable,
            Self::PowerPole => K::Pole,
            Self::Breaker => K::Breaker,
            Self::CombustionGenerator | Self::LitCombustionGenerator => K::Generator,
            Self::SolarPanel => K::Solar,
            Self::WindTurbine => K::Wind,
            Self::WaterWheel => K::WaterWheel,
            Self::LightningRod | Self::HotLightningRod => K::Rod,
            Self::Battery => K::Battery,
            Self::InductionFurnace | Self::LitInductionFurnace => K::Induction,
            Self::Drill => K::Drill,
            Self::TeslaCoil => K::Tesla,
            // a habitat makes the air of the rooms it is of
            Self::AirRegenerator | Self::Habitat => K::Regenerator,
            Self::ElectricMotor => K::Motor,
            Self::IonThruster => K::IonThruster,
            Self::ShipPlug => K::Plug,
            Self::ShoreSocket => K::Socket,
            Self::HeavyEngine | Self::MainEngine | Self::NuclearEngine => K::Pumps,
            Self::IonDrive | Self::ManeuveringRing | Self::SlimManeuveringRing => K::IonThruster,
            Self::ServiceSection | Self::Accumulator => K::Battery,
            Self::SolarWing | Self::SolarArray => K::Solar,
            Self::SolidBooster => K::Booster,
            Self::Airlock | Self::DockingPort => K::Curtain,
            Self::HangarCurtain => K::Field,
            Self::ModuleFrame
            | Self::HullBallast
            | Self::CargoBay
            | Self::CargoHold
            | Self::Connector
            | Self::TankSection
            | Self::SlimTank
            | Self::Capsule
            | Self::NoseCone
            | Self::CockpitNose
            | Self::SweptWing
            | Self::Decoupler
            | Self::SlimDecoupler
            | Self::Corridor
            | Self::Junction
            | Self::Dome
            | Self::Truss
            | Self::Radiator
            | Self::LandingLeg
            | Self::SmallBow
            | Self::SmallHull
            | Self::SmallStern
            | Self::HullBow
            | Self::HullSection
            | Self::Stern
            | Self::LargeBow
            | Self::LargeHull
            | Self::LargeStern
            | Self::HelmSeat
            | Self::Wheelhouse
            | Self::ShipWheel
            | Self::Cabin
            | Self::OutboardMotor
            | Self::ShipScrew
            | Self::ShipFunnel
            | Self::SailMast
            | Self::Foresail
            | Self::Lifeboat
            | Self::AnchorWinch
            | Self::HollowHull
            | Self::HullCompanion
            | Self::HullBulkhead
            | Self::LargeHollowHull
            | Self::LargeCompanion
            | Self::LargeBulkhead
            | Self::GreatBow
            | Self::GreatHull
            | Self::GreatStern
            | Self::GreatHollowHull
            | Self::GreatCompanion
            | Self::GreatBulkhead
            | Self::PassengerDeck
            | Self::ShipBridge
            | Self::DeckCrane
            | Self::SternRamp
            | Self::TrawlWinch
            | Self::PressureBow
            | Self::PressureHull
            | Self::PortholeHull
            | Self::BallastTank
            | Self::ConningTower
            | Self::PressureStern
            | Self::Searchlight
            | Self::DivingBell => K::Frame,
            _ => return None,
        })
    }

    /// Whether a block of it keeps a `PowerCell` (`PowerKind::holds_cell`).
    pub fn holds_power_cell(self) -> bool {
        self.power().is_some_and(PowerKind::holds_cell)
    }
}

/// What a block of a pack whose content gives it `behaviour` is, if it is an electrical one.
pub(crate) fn behaviour_power(behaviour: crate::content::Behaviour) -> Option<PowerKind> {
    match behaviour {
        crate::content::Behaviour::GravityGenerator => Some(PowerKind::Gravity),
        _ => None,
    }
}

/// The meaning of the bits of `BlockData::level` for each kind of electrical block.
pub mod state {
    /// A cable whose network moved energy in the last seconds; a ship plug or a shore socket
    /// through which energy flowed; an air curtain fed (`rooms::seals`).
    pub const LIVE: u8 = 1;
    /// A drill or an air regenerator at work.
    pub const WORKING: u8 = 1;
    /// A breaker opened by hand.
    pub const MANUAL_OPEN: u8 = 1;
    /// A breaker the signal opens.
    pub const SIGNAL_OPEN: u8 = 2;
    /// The bars a battery shows, 0 to 4.
    pub const BARS: u8 = 7;
    /// Every state of an electrical block is below it.
    pub const LEVELS: u8 = 8;
}

/// Whether a breaker of `level` is open, by hand or by the signal.
pub fn is_open(level: u8) -> bool {
    level & (state::MANUAL_OPEN | state::SIGNAL_OPEN) != 0
}

/// What a right click makes of `block`: a breaker opened or closed by hand (`MANUAL_OPEN`). While
/// the signal holds it open, a click only closes it by hand: an opening by hand would not show,
/// and would keep it open once the signal goes. None for any other block.
pub fn use_power_block(block: &BlockData) -> Option<BlockData> {
    (block.id.power() == Some(PowerKind::Breaker)).then(|| {
        let level = if block.level & state::SIGNAL_OPEN != 0 {
            block.level & !state::MANUAL_OPEN
        } else {
            block.level ^ state::MANUAL_OPEN
        };
        BlockData { level, ..*block }
    })
}

/// Whether `block` carries power to the electrical blocks it touches: any of them but an open
/// breaker.
pub fn conducts(block: &BlockData) -> bool {
    match block.id.power() {
        None => false,
        Some(PowerKind::Breaker) => !is_open(block.level),
        // a module broken down carries nothing
        Some(_) => !crate::vehicles::modules::is_faulty(block),
    }
}

/// Whether a cable at `pos` reaches out toward `pos + step`: an electrical block is there,
/// whatever its state, so that opening a breaker re-meshes only the breaker.
pub fn cable_reaches(world: &ChunkMap, pos: IVec3, step: IVec3) -> bool {
    world
        .get_block(pos + step)
        .is_some_and(|block| block.id.power().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BlockData, BlockDirection, ItemType};

    #[test]
    fn every_engine_block_of_power_has_a_kind_and_an_item_or_a_variant_that_has_one() {
        for id in BlockId::ENGINE
            .into_iter()
            .filter(|id| id.power().is_some())
            // breaks with its module, whose core drops the item
            .filter(|id| {
                !matches!(
                    *id,
                    BlockId::ModuleFrame | BlockId::CargoBay | BlockId::HullBallast
                )
            })
        {
            // the lit and hot variants drop their base block's item
            let item = id.get_drop_table().first().map(|(_, item, _)| *item);
            let placed = item.map(|item| item.get_default_type());
            assert!(
                matches!(placed, Some(ItemType::Block(b)) if b.power() == id.power()),
                "{id:?}"
            );
        }
    }

    #[test]
    fn an_open_breaker_conducts_nothing_and_every_other_power_block_does() {
        let block = |id: BlockId, level: u8| BlockData {
            level,
            ..BlockData::new(id, BlockDirection::Front)
        };
        for id in BlockId::ENGINE
            .into_iter()
            .filter(|id| id.power().is_some())
        {
            assert!(conducts(&block(id, 0)), "{id:?}");
        }
        assert!(!conducts(&block(BlockId::Breaker, state::MANUAL_OPEN)));
        assert!(!conducts(&block(BlockId::Breaker, state::SIGNAL_OPEN)));
        assert!(!conducts(&block(BlockId::Stone, 0)), "not a power block");
    }

    #[test]
    fn a_click_on_a_breaker_the_signal_holds_open_leaves_it_closed_once_the_signal_goes() {
        let breaker = |level: u8| BlockData {
            level,
            ..BlockData::new(BlockId::Breaker, BlockDirection::Front)
        };
        let ends = |block: BlockData| BlockData {
            level: block.level & !state::SIGNAL_OPEN,
            ..block
        };
        let clicked = use_power_block(&breaker(state::SIGNAL_OPEN)).unwrap();
        assert!(is_open(clicked.level), "the signal still holds it");
        assert!(!is_open(ends(clicked).level));
        // one opened by hand too is closed by hand
        let both = state::SIGNAL_OPEN | state::MANUAL_OPEN;
        let clicked = use_power_block(&breaker(both)).unwrap();
        assert!(!is_open(ends(clicked).level));
        // with no signal, a click opens it and another closes it
        let opened = use_power_block(&breaker(0)).unwrap();
        assert!(is_open(opened.level));
        assert!(!is_open(use_power_block(&opened).unwrap().level));
    }

    #[test]
    fn only_the_kinds_with_state_hold_a_cell() {
        for id in BlockId::ENGINE {
            assert_eq!(
                id.holds_power_cell(),
                id.power().is_some_and(PowerKind::holds_cell),
                "{id:?}"
            );
        }
        assert!(BlockId::Battery.holds_power_cell());
        assert!(!BlockId::PowerCable.holds_power_cell());
    }

    #[test]
    fn a_cable_reaches_every_power_block_an_open_breaker_too_and_nothing_else() {
        let mut world = ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(16));
        let at = IVec3::ZERO;
        world.set_block(
            at,
            BlockData::new(BlockId::PowerCable, BlockDirection::Front),
        );
        let open = BlockData {
            level: state::MANUAL_OPEN,
            ..BlockData::new(BlockId::Breaker, BlockDirection::Front)
        };
        world.set_block(IVec3::X, open);
        world.set_block(
            IVec3::Y,
            BlockData::new(BlockId::Battery, BlockDirection::Front),
        );
        world.set_block(
            IVec3::Z,
            BlockData::new(BlockId::Stone, BlockDirection::Front),
        );
        assert!(cable_reaches(&world, at, IVec3::X), "an open breaker");
        assert!(cable_reaches(&world, at, IVec3::Y));
        assert!(!cable_reaches(&world, at, IVec3::Z), "stone");
        assert!(!cable_reaches(&world, at, IVec3::NEG_X), "air");
    }
}
