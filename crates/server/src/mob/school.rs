//! How a school of fish lives on the server (`ServerMob::school`, `shared::world::school`): one
//! point, the middle of the school, which wanders slowly through the water around its home,
//! away from the floor and the surface, and swims off from a player who comes into it. The
//! server does no work for each fish: the clients animate them around that point.

use bevy::math::{ops::atan2, Quat, Vec3};
use bevy::platform::collections::HashMap;
use rand::Rng;
use shared::{
    messages::PlayerId,
    players::Player,
    world::{school::School, ChunkMap, MobAction, MobTarget, ServerMob},
    TICKS_PER_SECOND,
};

use super::behavior::is_in_water;

/// How fast the middle of a school swims about, and away from a swimmer, in blocks a second.
pub const SPEED: f32 = 0.9;
pub const FLEE_SPEED: f32 = 2.5;
/// A player this far from the edge of the ball of a school drives it off, in blocks.
const SCARE_MARGIN: f32 = 3.0;
/// How far the middle keeps from the floor, the surface and the shores, in blocks of water
/// along each axis.
const CLEARANCE: f32 = 2.0;
/// How long the middle hangs about before it swims on, in ticks: 2 to 8 seconds.
const HOVER_TICKS: std::ops::Range<u32> = 2 * TICKS_PER_SECOND as u32..8 * TICKS_PER_SECOND as u32;
/// The most ticks a swim to a spot takes before another is chosen.
const SWIM_TICKS: u32 = 30 * TICKS_PER_SECOND as u32;
/// How many spots a school tries when it chooses where to swim.
const TRIES: usize = 6;
/// How far apart the heights of the spots it swims to are around its home, in blocks.
const ROAM_HEIGHT: f32 = 4.0;
/// A middle within this distance of its spot is there.
const ARRIVED: f32 = 0.5;

/// Whether the middle of a school may be at `at`: water there and `CLEARANCE` blocks around it,
/// up, down and to each side.
pub fn open(chunks: &ChunkMap, at: Vec3) -> bool {
    [
        Vec3::ZERO,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Z,
        Vec3::NEG_Z,
    ]
    .into_iter()
    .all(|way| is_in_water(chunks, at + way * CLEARANCE))
}

/// One step of a school: it swims away from the nearest living player within its ball and
/// `SCARE_MARGIN`, or to a spot around its home it chose, or hangs about. Its middle moves only
/// where it is `open`, or, from where it is not, into the water.
pub fn act(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    delta: f32,
    rng: &mut impl Rng,
) {
    let Some(school) = mob.school else {
        return;
    };
    mob.velocity = Vec3::ZERO;
    let scare = school.radius() + SCARE_MARGIN;
    let threat = players
        .values()
        .filter(|player| !player.is_dead())
        .map(|player| player.position)
        .filter(|at| at.distance(mob.position) < scare)
        .min_by(|a, b| {
            a.distance_squared(mob.position)
                .total_cmp(&b.distance_squared(mob.position))
        });
    if let Some(threat) = threat {
        mob.action = MobAction::Flee;
        mob.target = MobTarget::None;
        let away = (mob.position - threat).with_y(0.0).normalize_or(Vec3::X);
        if !swim(mob, chunks, away * FLEE_SPEED * delta) {
            // along the shore, to either side
            let aside = Vec3::new(-away.z, 0.0, away.x);
            if !swim(mob, chunks, aside * FLEE_SPEED * delta) {
                swim(mob, chunks, -aside * FLEE_SPEED * delta);
            }
        }
        return;
    }
    mob.action_ticks = mob.action_ticks.saturating_sub(1);
    match (mob.action, mob.target) {
        (MobAction::Walk, MobTarget::Position(spot)) => {
            let towards = spot - mob.position;
            if towards.length() < ARRIVED
                || mob.action_ticks == 0
                || !swim(
                    mob,
                    chunks,
                    towards.normalize() * (SPEED * delta).min(towards.length()),
                )
            {
                hover(mob, rng);
            }
        }
        _ if mob.action_ticks == 0 => match choose(&school, chunks, rng) {
            Some(spot) => {
                mob.action = MobAction::Walk;
                mob.target = MobTarget::Position(spot);
                mob.action_ticks = SWIM_TICKS;
            }
            None => hover(mob, rng),
        },
        _ => {}
    }
}

/// Lets the school hang about for a while.
fn hover(mob: &mut ServerMob, rng: &mut impl Rng) {
    mob.action = MobAction::Idle;
    mob.target = MobTarget::None;
    mob.action_ticks = rng.gen_range(HOVER_TICKS);
}

/// A spot within its home range for `school` to swim to, `open`, if one of `TRIES` is.
fn choose(school: &School, chunks: &ChunkMap, rng: &mut impl Rng) -> Option<Vec3> {
    (0..TRIES)
        .map(|_| {
            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let reach = School::HOME_RANGE * rng.gen::<f32>().sqrt();
            school.home
                + Vec3::new(
                    angle.cos() * reach,
                    rng.gen_range(-ROAM_HEIGHT / 2.0..ROAM_HEIGHT / 2.0),
                    angle.sin() * reach,
                )
        })
        .find(|spot| open(chunks, *spot))
}

/// Moves the middle of a school by `step`, turned towards it, if it ends `open`, or in water
/// from a place that is not open: returns whether it moved.
fn swim(mob: &mut ServerMob, chunks: &ChunkMap, step: Vec3) -> bool {
    let moved = mob.position + step;
    let may = open(chunks, moved) || (!open(chunks, mob.position) && is_in_water(chunks, moved));
    if !may || step.length_squared() < 1e-10 {
        return false;
    }
    mob.position = moved;
    if step.x != 0.0 || step.z != 0.0 {
        mob.rotation = Quat::from_rotation_y(atan2(step.x, step.z));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};
    use shared::world::{BlockId, MobKind};

    use bevy::math::IVec3;

    /// A basin of water from y 1 to 10 over a floor of stone, 40 blocks across, a reef of stone
    /// rising in its middle.
    fn basin() -> ChunkMap {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-32, -16, -32), IVec3::new(31, 31, 31));
        chunks.fill_box(
            IVec3::new(-30, 0, -30),
            IVec3::new(29, 0, 29),
            BlockId::Stone,
        );
        chunks.fill_box(
            IVec3::new(-20, 1, -20),
            IVec3::new(19, 10, 19),
            BlockId::Water,
        );
        chunks.fill_box(IVec3::new(-2, 1, -2), IVec3::new(1, 6, 1), BlockId::Stone);
        chunks
    }

    fn school_at(middle: Vec3) -> ServerMob {
        let school = School {
            size: *School::SIZES.end(),
            seed: 1,
            home: middle,
        };
        ServerMob::new_school(MobKind::Shoalback, middle, school)
    }

    #[test]
    fn a_school_wanders_in_the_water_away_from_the_floor_and_the_surface() {
        let chunks = basin();
        let start = Vec3::new(10.5, 5.5, 10.5);
        assert!(open(&chunks, start));
        let mut mob = school_at(start);
        let mut rng = StdRng::seed_from_u64(5);
        let mut farthest: f32 = 0.0;
        let delta = 1.0 / TICKS_PER_SECOND as f32;
        for tick in 0..300 * TICKS_PER_SECOND {
            act(&mut mob, &chunks, &HashMap::new(), delta, &mut rng);
            assert!(open(&chunks, mob.position), "tick {tick}: {}", mob.position);
            farthest = farthest.max(mob.position.distance(start));
        }
        assert!(farthest > 3.0, "it stays put: {farthest}");
        assert!(farthest <= School::HOME_RANGE + ROAM_HEIGHT, "{farthest}");
    }

    #[test]
    fn a_swimmer_in_a_school_drives_it_off() {
        let chunks = basin();
        let start = Vec3::new(10.5, 5.5, 10.5);
        let mut mob = school_at(start);
        let swimmer = Player::new(
            1,
            "swimmer".into(),
            start + Vec3::new(1.0, 0.0, 0.0),
            Default::default(),
        );
        let players = HashMap::from([(1, swimmer.clone())]);
        let mut rng = StdRng::seed_from_u64(5);
        for _ in 0..2 * TICKS_PER_SECOND {
            act(&mut mob, &chunks, &players, 0.05, &mut rng);
            assert!(open(&chunks, mob.position), "{}", mob.position);
        }
        assert_eq!(mob.action, MobAction::Flee);
        assert!(
            mob.position.distance(swimmer.position) > start.distance(swimmer.position) + 1.0,
            "{}",
            mob.position
        );
    }
}
