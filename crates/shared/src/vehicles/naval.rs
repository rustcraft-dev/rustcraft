//! What the boats' modules share between the server's forces and the client's drawing
//! (`docs/rfcs/ship-modules.md`, Boats): the sea wind that fills the sails, which rain and
//! thunderstorms freshen, the reefs the sails take in it, how much a sail draws on each point of
//! sail (closer to the wind with a foresail aboard), how far an outboard swivels and a rudder
//! swings, and the liveries their hulls and houses are painted in.

use std::f32::consts::PI;
use std::f64::consts::TAU;

use bevy::math::{IVec3, Vec3};

use crate::world::palette::DyeColor;
use crate::world::weather::WeatherKind;
use crate::world::{BlockData, BlockId, ItemId};
use crate::DAY_DURATION_IN_TICKS;

/// The most an outboard motor swivels to steer, and a rudder swings, in radians.
pub const OUTBOARD_SWIVEL: f32 = 35.0 * PI / 180.0;
pub const RUDDER_ANGLE: f32 = 30.0 * PI / 180.0;

/// The days the sea wind takes to go round once, about.
const WIND_TURN_DAYS: f64 = 3.0;

/// Whether `id` is the core of a module of the boats.
pub fn is_naval(id: BlockId) -> bool {
    (BlockId::SmallBow.index()..=BlockId::DivingBell.index()).contains(&id.index())
}

/// The paint of a module of a boat, which a dye used on it gives it (`vehicles::building`): its
/// model keeps its drawing, and the client paints its topsides, or its walls, and their trim in
/// the colours of the livery (`client::vehicles::livery`). A module never painted is as built:
/// navy topsides, varnished mahogany on the small hulls, white houses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Livery {
    Navy,
    White,
    Red,
    Green,
    Black,
    /// Varnished mahogany, the small hulls' as built: the way back to bare wood.
    Varnish,
}

/// The bits of the `level` of a painted module's core that hold its livery: 0 as built, else
/// one more than its rank in `Livery::ALL`. They are those of an electrical block's state, which
/// a module of a boat has none of; its other bits are the module's (`modules::FAULT`,
/// `parts::FACING_UP`).
pub const LIVERY_BITS: u8 = 0b111;

impl Livery {
    pub const ALL: [Self; 6] = [
        Self::Navy,
        Self::White,
        Self::Red,
        Self::Green,
        Self::Black,
        Self::Varnish,
    ];

    /// The livery a dye gives: each of the sixteen dyes to the nearest, brown (and yellow, its
    /// gold) to varnished wood.
    pub fn of_dye(item: ItemId) -> Option<Self> {
        use DyeColor as D;
        Some(match DyeColor::of_dye(item)? {
            D::Blue | D::LightBlue | D::Cyan | D::Purple => Self::Navy,
            D::White | D::LightGray => Self::White,
            D::Red | D::Orange | D::Pink | D::Magenta => Self::Red,
            D::Green | D::Lime => Self::Green,
            D::Black | D::Gray => Self::Black,
            D::Brown | D::Yellow => Self::Varnish,
        })
    }

    /// The livery `block` is painted in: none for one as built, or for a block that takes none.
    pub fn of(block: &BlockData) -> Option<Self> {
        if !is_painted(block.id) {
            return None;
        }
        let rank = usize::from(block.level & LIVERY_BITS);
        rank.checked_sub(1)
            .and_then(|rank| Self::ALL.get(rank).copied())
    }

    /// `block` painted in this livery, its other bits kept.
    pub fn on(self, block: BlockData) -> BlockData {
        let rank = Self::ALL
            .iter()
            .position(|livery| *livery == self)
            .unwrap_or(0) as u8
            + 1;
        BlockData {
            level: (block.level & !LIVERY_BITS) | rank,
            ..block
        }
    }
}

/// Whether `id` is the core of a module of a boat that takes a livery: the hulls, and the houses
/// on their decks (the wheelhouse, the deckhouse, the funnel, the lifeboat).
pub fn is_painted(id: BlockId) -> bool {
    matches!(
        id,
        BlockId::SmallBow
            | BlockId::SmallHull
            | BlockId::SmallStern
            | BlockId::HullBow
            | BlockId::HullSection
            | BlockId::Stern
            | BlockId::LargeBow
            | BlockId::LargeHull
            | BlockId::LargeStern
            | BlockId::GreatBow
            | BlockId::GreatHull
            | BlockId::GreatStern
            | BlockId::PassengerDeck
            | BlockId::ShipBridge
            | BlockId::Wheelhouse
            | BlockId::Cabin
            | BlockId::ShipFunnel
            | BlockId::Lifeboat
    )
}

/// Paints the module whose core is at `at` of `vehicle` in `livery`: its core keeps it, saved and
/// sent with the grid as its other bits are.
pub fn paint(vehicle: &mut super::Vehicle, at: IVec3, livery: Livery) {
    if let Some(core) = vehicle
        .block(at)
        .copied()
        .filter(|core| is_painted(core.id))
    {
        vehicle.grid.set_block(at, livery.on(core));
        vehicle.take_in_edits();
    }
}

/// The sea wind at the world time `time` (in ticks of the world, `PlanetClock::at`): where it
/// blows to, a unit across the world's up, and how hard, from 0.5 to 1. It turns slowly, a full
/// turn in a few days, veering and backing on the way; the client and the server find the same.
pub fn sea_wind(time: f64) -> (Vec3, f32) {
    let day = time / DAY_DURATION_IN_TICKS as f64;
    let angle = TAU * day / WIND_TURN_DAYS
        + 0.7 * (TAU * day / 0.9).sin()
        + 0.25 * (TAU * day / 0.27 + 1.3).sin();
    let strength =
        0.75 + 0.15 * (TAU * day / 0.55 + 0.4).sin() + 0.1 * (TAU * day / 0.17 + 2.1).sin();
    (
        Vec3::new(angle.cos() as f32, 0.0, angle.sin() as f32),
        strength as f32,
    )
}

/// How much the weather freshens the sea wind: what it adds to its strength.
pub fn freshening(weather: WeatherKind) -> f32 {
    match weather {
        WeatherKind::Clear => 0.0,
        WeatherKind::Rain => 0.35,
        WeatherKind::Thunder => 0.8,
    }
}

/// The sea wind at `time` in `weather`: where it blows to, as `sea_wind`, and how hard, harder
/// in rain and harder still in a thunderstorm. The server drives the sails by it and the client
/// draws it, both from the world's clock and the weather the server tells.
pub fn sea_wind_in(time: f64, weather: WeatherKind) -> (Vec3, f32) {
    let (to, strength) = sea_wind(time);
    (to, strength + freshening(weather))
}

/// The most reefs a sail takes, and the strengths of the wind over which it takes each.
pub const MOST_REEFS: u8 = 2;
const REEF_AT: [f32; MOST_REEFS as usize] = [1.05, 1.45];
/// How much of a sail is set with each count of reefs taken.
const REEFED_AREA: [f32; MOST_REEFS as usize + 1] = [1.0, 0.75, 0.55];

/// The reefs a sail takes in a wind of `strength`: none in fair weather, more as it freshens, so
/// that a boat in a storm is pushed about as hard as in a fair breeze and keeps on its feet.
pub fn reefs(strength: f32) -> u8 {
    REEF_AT.iter().filter(|at| strength > **at).count() as u8
}

/// How much of a sail is set with `reefs` taken, from 1 (all of it) down.
pub fn sail_area(reefs: u8) -> f32 {
    REEFED_AREA[usize::from(reefs.min(MOST_REEFS))]
}

/// How hard a sail drives, as a share of its push set full on a beam reach in a wind of 1: the
/// wind's `strength`, the sail left after its `reefs`, and the `share` its point of sail gives
/// (`point_of_sail`).
pub fn sail_drive(strength: f32, reefs: u8, share: f32) -> f32 {
    strength * sail_area(reefs) * share
}

/// The angle off the wind, in degrees, and the share of its push a sail gives there: a mainsail
/// alone, and with a foresail aboard, which sets it closer to the wind.
const POINTS: [(f32, f32); 6] = [
    (0.0, 0.8),
    (45.0, 0.9),
    (90.0, 1.0),
    (120.0, 0.8),
    (135.0, 0.5),
    (145.0, 0.0),
];
const POINTS_WITH_FORESAIL: [(f32, f32); 7] = [
    (0.0, 0.8),
    (45.0, 0.9),
    (90.0, 1.0),
    (120.0, 0.9),
    (135.0, 0.75),
    (145.0, 0.5),
    (155.0, 0.0),
];

/// How much of its push a sail gives `off` radians off the wind: 0 when the boat goes where the
/// wind blows to, π when it goes right into it. Most on a beam reach, a little less running
/// before it, half close-hauled, and nothing in irons; a `foresail` aboard (`BlockId::Foresail`)
/// lets the boat sail closer to the wind, and better close-hauled.
pub fn point_of_sail(off: f32, foresail: bool) -> f32 {
    let points: &[(f32, f32)] = if foresail {
        &POINTS_WITH_FORESAIL
    } else {
        &POINTS
    };
    let degrees = off.abs().to_degrees();
    points
        .windows(2)
        .find(|pair| degrees <= pair[1].0)
        .map_or(0.0, |pair| {
            let ((a, from), (b, to)) = (pair[0], pair[1]);
            from + (to - from) * ((degrees - a) / (b - a)).clamp(0.0, 1.0)
        })
}

/// Whether `vehicle` has a foresail aboard, which lets its sails draw closer to the wind.
pub fn has_foresail(vehicle: &super::Vehicle) -> bool {
    vehicle
        .blocks()
        .any(|(_, block)| block.id == BlockId::Foresail)
}

/// Where a boat heads against the wind, by its name: from running before it to in irons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointOfSail {
    Running,
    BroadReach,
    BeamReach,
    CloseReach,
    CloseHauled,
    InIrons,
}

impl PointOfSail {
    pub const ALL: [Self; 6] = [
        Self::Running,
        Self::BroadReach,
        Self::BeamReach,
        Self::CloseReach,
        Self::CloseHauled,
        Self::InIrons,
    ];

    /// The point of a boat `off` radians off the wind (`point_of_sail`): in irons where its sails
    /// draw nothing, close-hauled in the last 25 degrees before.
    pub fn of(off: f32, foresail: bool) -> Self {
        let degrees = off.abs().to_degrees();
        let limit = if foresail {
            POINTS_WITH_FORESAIL[POINTS_WITH_FORESAIL.len() - 1].0
        } else {
            POINTS[POINTS.len() - 1].0
        };
        match degrees {
            _ if point_of_sail(off, foresail) <= 0.0 => Self::InIrons,
            d if d < 30.0 => Self::Running,
            d if d < 75.0 => Self::BroadReach,
            d if d < 105.0 => Self::BeamReach,
            d if d < limit - 25.0 => Self::CloseReach,
            _ => Self::CloseHauled,
        }
    }

    /// The last word of its lang key, `hud.wind.point.<name>`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::BroadReach => "broad_reach",
            Self::BeamReach => "beam_reach",
            Self::CloseReach => "close_reach",
            Self::CloseHauled => "close_hauled",
            Self::InIrons => "in_irons",
        }
    }
}

/// Which way a part steering at `centre` swings for the same turn: a rudder or an outboard
/// behind the centre of mass `middle` one way, one ahead of it the other, so that both turn the
/// boat where its driver steers.
pub fn steer_sign(centre: Vec3, middle: Vec3, forward: Vec3) -> f32 {
    if (centre - middle).dot(forward) > 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// How far a part swings for `turn`, its `sign` (`steer_sign`) and the most it swings, in radians:
/// about the boat's up, a positive angle taking the thrust of an outboard, and the back edge of a
/// rudder, to the boat's right.
pub fn swing(turn: f32, sign: f32, most: f32) -> f32 {
    turn.clamp(-1.0, 1.0) * sign * most
}

/// The thrust of an outboard swivelled by `angle` (`swing`), `forward` and `right` the boat's.
pub fn swivelled(forward: Vec3, right: Vec3, angle: f32) -> Vec3 {
    forward * angle.cos() - right * angle.sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a wind that a client and the server see apart, or that blows up or down,
    /// or out of its strengths.
    #[test]
    fn the_sea_wind_is_level_bounded_and_turns_all_round() {
        let mut seen = [false; 4];
        for step in 0..2000 {
            let time = step as f64 * 97.0;
            let (to, strength) = sea_wind(time);
            assert_eq!(sea_wind(time), (to, strength));
            assert!((to.length() - 1.0).abs() < 1e-4 && to.y == 0.0, "{to}");
            assert!((0.5..=1.0).contains(&strength), "{strength}");
            let quarter = (to.z.atan2(to.x) / (PI / 2.0)).floor().rem_euclid(4.0) as usize;
            seen[quarter] = true;
        }
        assert_eq!(seen, [true; 4], "it blows every way in time");
    }

    /// The bugs caught: a livery that does not read back as given, that loses the module's other
    /// bits, or that a dye of no livery gives.
    #[test]
    fn a_livery_reads_back_as_given_and_keeps_the_other_bits_of_its_module() {
        use crate::vehicles::{modules::FAULT, parts::FACING_UP};
        let painted = BlockId::ENGINE.into_iter().filter(|id| is_painted(*id));
        for id in painted {
            let core = BlockData {
                level: FAULT | FACING_UP,
                ..BlockData::new(id, crate::world::BlockDirection::Front)
            };
            assert_eq!(Livery::of(&core), None, "{id:?} is as built");
            for livery in Livery::ALL {
                let block = livery.on(core);
                assert_eq!(Livery::of(&block), Some(livery), "{id:?}");
                assert_eq!(block.level & !LIVERY_BITS, core.level, "{id:?}");
            }
        }
        let every = DyeColor::ALL.map(|color| Livery::of_dye(color.dye()));
        for livery in Livery::ALL {
            assert!(every.contains(&Some(livery)), "a dye gives {livery:?}");
        }
        assert_eq!(Livery::of_dye(ItemId::OakPlanks), None);
    }

    /// The bug caught: a sail that draws into the wind, or best before it, with a foresail
    /// aboard or without.
    #[test]
    fn a_sail_draws_most_on_a_reach_and_nothing_in_irons() {
        for foresail in [false, true] {
            let at = |degrees: f32| point_of_sail(degrees.to_radians(), foresail);
            assert!(at(90.0) > at(0.0) && at(0.0) > at(135.0) && at(135.0) > 0.0);
            assert_eq!(at(170.0), 0.0);
            assert_eq!(at(180.0), 0.0);
            assert_eq!(at(-90.0), at(90.0));
        }
    }

    /// The bug caught: a foresail that does not let a boat sail closer to the wind, or that
    /// makes it draw less anywhere.
    #[test]
    fn a_foresail_draws_closer_to_the_wind_and_never_less() {
        let (alone, with) = (
            |d: f32| point_of_sail(d.to_radians(), false),
            |d: f32| point_of_sail(d.to_radians(), true),
        );
        let no_go = (0..=180)
            .map(|d| d as f32)
            .find(|d| alone(*d) <= 0.0)
            .unwrap();
        assert!(
            with(no_go) > 0.0,
            "it still draws where a mainsail alone stops"
        );
        assert!(
            with(no_go - 10.0) > alone(no_go - 10.0),
            "better close-hauled"
        );
        for d in 0..=180 {
            assert!(
                with(d as f32) >= alone(d as f32),
                "{d} degrees off the wind"
            );
        }
    }

    /// The bug caught: a wind the weather does not freshen, or that the weather turns.
    #[test]
    fn a_storm_blows_harder_than_rain_and_rain_than_fair_weather_the_same_way() {
        for step in 0..500 {
            let time = step as f64 * 331.0;
            let [clear, rain, thunder] = WeatherKind::ALL.map(|kind| sea_wind_in(time, kind));
            assert!(thunder.1 > rain.1 && rain.1 > clear.1, "{time}");
            assert_eq!((clear.0, rain.0), (thunder.0, thunder.0));
            assert_eq!(clear, sea_wind(time), "fair weather is the plain sea wind");
        }
    }

    /// The bugs caught: a reef that does not take sail in, reefs never taken in a storm, or taken
    /// in fair weather.
    #[test]
    fn a_sail_is_reefed_as_the_wind_freshens_and_a_reefed_sail_pulls_less() {
        let (mut fair, mut storm) = (0, 0);
        for step in 0..500 {
            let time = step as f64 * 331.0;
            fair = fair.max(reefs(sea_wind_in(time, WeatherKind::Clear).1));
            storm = storm.max(reefs(sea_wind_in(time, WeatherKind::Thunder).1));
        }
        assert_eq!(fair, 0, "fair weather takes no reef");
        assert!(storm > 0, "a storm takes reefs");
        let mut strength = 0.0;
        while strength < 3.0 {
            assert!(reefs(strength + 0.01) >= reefs(strength), "{strength}");
            for taken in 1..=MOST_REEFS {
                let (full, reefed) = (
                    sail_drive(strength + 0.1, taken - 1, 1.0),
                    sail_drive(strength + 0.1, taken, 1.0),
                );
                assert!(reefed < full, "{taken} reefs at {strength}");
            }
            strength += 0.05;
        }
    }

    /// The bug caught: a point of sail named against its share: in irons where the sail draws,
    /// or out of order from running to close-hauled.
    #[test]
    fn the_points_of_sail_go_in_order_and_in_irons_where_nothing_draws() {
        for foresail in [false, true] {
            let mut last = 0;
            for d in 0..=180 {
                let off = (d as f32).to_radians();
                let point = PointOfSail::of(off, foresail);
                assert_eq!(
                    point == PointOfSail::InIrons,
                    point_of_sail(off, foresail) <= 0.0,
                    "{d}"
                );
                let rank = PointOfSail::ALL.iter().position(|p| *p == point).unwrap();
                assert!(rank >= last, "{d} degrees: {point:?}");
                last = rank;
            }
            assert_eq!(last, PointOfSail::ALL.len() - 1);
        }
    }
}
