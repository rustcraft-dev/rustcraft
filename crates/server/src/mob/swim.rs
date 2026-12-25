//! How the fish live (`MobKind::is_aquatic`): in the water they hang still a while, then swim to
//! a spot nearby, or back to their shoal (`school`), and dart away from a player who comes close
//! or strikes them. They never leave the water by themselves; one out of it flops towards the
//! nearest water.

use bevy::platform::collections::HashMap;

use bevy::math::{IVec3, Vec3};
use rand::Rng;
use shared::{
    messages::PlayerId,
    players::{movement::is_terrain_loaded, Player},
    world::{ChunkMap, MobAction, MobId, MobKind, MobTarget, ServerMob},
    TICKS_PER_SECOND,
};

use super::behavior::{is_in_water, jump, WALK_TICKS};
use super::sleep::AwakeMobs;

/// How fast a fish swims about, and darts away, in blocks per second.
pub const SWIM_SPEED: f32 = 1.6;
pub const DART_SPEED: f32 = 4.5;
/// A fish darts away from a player this close, and stops once this far from it.
const SCARE_DISTANCE: f32 = 4.0;
const CALM_DISTANCE: f32 = 9.0;
/// How far from where it is a fish swims to, along each axis.
const ROAM: f32 = 4.0;
/// How long a fish hangs still, in ticks: half a second to 3 seconds.
const HOVER_TICKS: std::ops::Range<u32> = TICKS_PER_SECOND as u32 / 2..3 * TICKS_PER_SECOND as u32;
/// A fish within this distance of its spot is there.
const ARRIVED: f32 = 0.4;
/// The fish of a kind within this distance of one are its shoal, which it swims back to.
const SHOAL_DISTANCE: f32 = 10.0;
/// How far around its shoal a fish swims to, along each axis.
const SHOAL_SPREAD: f32 = 1.5;
/// How far a fish out of the water looks for it, in blocks along each axis.
const WATER_SEARCH: i32 = 4;

/// Sends each fish about to choose a spot back towards its shoal, the middle of the fish of its
/// kind around it, if it has strayed from it. Only the awake fish (`AwakeMobs`) are looked at,
/// and only those in loaded terrain choose: the others stay still. Every fish of a world is awake
/// until its first player comes, and a large one holds thousands.
pub fn school(
    mobs: &mut HashMap<MobId, ServerMob>,
    awake: &AwakeMobs,
    chunks: &ChunkMap,
    rng: &mut impl Rng,
) {
    // What the shoals are made of, not the whole fish
    let fish: Vec<(MobId, MobKind, Vec3, bool)> = awake
        .iter(mobs)
        .filter(|(_, mob)| mob.kind.is_aquatic() && !mob.kind.is_sea_creature())
        .map(|(id, mob)| {
            // a school draws the fish alone to it, but moves by itself (`super::school`)
            let choosing = mob.action == MobAction::Idle
                && mob.action_ticks <= 1
                && !mob.is_school()
                && is_terrain_loaded(mob.position, chunks);
            (id, mob.kind, mob.position, choosing)
        })
        .collect();
    for &(id, kind, position, choosing) in &fish {
        if !choosing {
            continue;
        }
        let shoal: Vec<Vec3> = fish
            .iter()
            .filter(|&&(other, fellow_kind, ..)| other != id && fellow_kind == kind)
            .map(|&(_, _, fellow_at, _)| chunks.globes().nearest(position, fellow_at))
            .filter(|fellow_at| fellow_at.distance(position) < SHOAL_DISTANCE)
            .collect();
        if shoal.is_empty() {
            continue;
        }
        let middle = shoal.iter().sum::<Vec3>() / shoal.len() as f32;
        if middle.distance(position) < SHOAL_SPREAD * 2.0 {
            continue;
        }
        let spread = Vec3::new(
            rng.gen_range(-SHOAL_SPREAD..SHOAL_SPREAD),
            rng.gen_range(-0.5..0.5),
            rng.gen_range(-SHOAL_SPREAD..SHOAL_SPREAD),
        );
        if let Some(mob) = mobs.get_mut(&id) {
            mob.action = MobAction::Walk;
            mob.target = MobTarget::Position(middle + spread);
            mob.action_ticks = WALK_TICKS / 2;
        }
    }
}

/// One step of a fish.
pub fn act(
    mob: &mut ServerMob,
    chunks: &ChunkMap,
    players: &HashMap<PlayerId, Player>,
    delta: f32,
    rng: &mut impl Rng,
) {
    if !is_in_water(chunks, mob.position) {
        return flop(mob, chunks, rng);
    }
    mob.velocity = Vec3::ZERO;
    // A player close by scares it, but a spectator, and one that struck it until it is far
    let nearest = players
        .values()
        .filter(|player| !player.is_dead() && !player.game_mode.is_spectator())
        .map(|player| (player.id, player.position.distance(mob.position)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if mob.action != MobAction::Flee {
        if let Some((id, _)) = nearest.filter(|&(_, d)| d < SCARE_DISTANCE) {
            mob.action = MobAction::Flee;
            mob.target = MobTarget::Player(id);
            mob.action_ticks = 0;
        }
    }
    match mob.action {
        MobAction::Flee => {
            let threat = match mob.target {
                MobTarget::Player(id) => players.get(&id).map(|player| player.position),
                _ => None,
            };
            let Some(threat) = threat.filter(|t| t.distance(mob.position) < CALM_DISTANCE) else {
                return hover(mob, rng);
            };
            mob.action_ticks = mob.action_ticks.saturating_sub(1);
            let away = (mob.position - threat).normalize_or_zero();
            if !swim_towards(mob, chunks, away, DART_SPEED * delta) {
                // Cornered: anywhere else
                let aside = Vec3::new(rng.gen_range(-1.0..1.0), 0.0, rng.gen_range(-1.0..1.0));
                swim_towards(mob, chunks, aside.normalize_or_zero(), DART_SPEED * delta);
            }
        }
        MobAction::Walk => {
            mob.action_ticks = mob.action_ticks.saturating_sub(1);
            let MobTarget::Position(spot) = mob.target else {
                return hover(mob, rng);
            };
            let towards = spot - mob.position;
            if towards.length() < ARRIVED || mob.action_ticks == 0 {
                return hover(mob, rng);
            }
            if !swim_towards(mob, chunks, towards.normalize(), SWIM_SPEED * delta) {
                hover(mob, rng);
            }
        }
        _ => {
            mob.action_ticks = mob.action_ticks.saturating_sub(1);
            if mob.action_ticks == 0 {
                let offset = Vec3::new(
                    rng.gen_range(-ROAM..ROAM),
                    rng.gen_range(-ROAM / 2.0..ROAM / 2.0),
                    rng.gen_range(-ROAM..ROAM),
                );
                mob.action = MobAction::Walk;
                mob.target = MobTarget::Position(mob.position + offset);
                mob.action_ticks = WALK_TICKS / 2;
            }
        }
    }
}

/// Lets the fish hang still for a while.
fn hover(mob: &mut ServerMob, rng: &mut impl Rng) {
    mob.action = MobAction::Idle;
    mob.target = MobTarget::None;
    mob.action_ticks = rng.gen_range(HOVER_TICKS);
}

/// Whether a fish's box at `position` lies in the water: its middle, its bottom and its top.
pub(super) fn in_water_at(mob: &ServerMob, chunks: &ChunkMap, position: Vec3) -> bool {
    let half = mob.height / 2.0;
    [-half, 0.0, half]
        .into_iter()
        .all(|dy| is_in_water(chunks, position + Vec3::Y * dy))
}

/// Swims `distance` along `direction`, turned towards it, if it stays in the water and nothing is
/// in its way; else along the level, or up or down only. Returns whether it moved.
fn swim_towards(mob: &mut ServerMob, chunks: &ChunkMap, direction: Vec3, distance: f32) -> bool {
    super::sea_life::swim_by(mob, chunks, direction * distance, true)
}

/// A fish out of the water hops, towards the nearest water within `WATER_SEARCH` if there is
/// some, anywhere else.
pub(super) fn flop(mob: &mut ServerMob, chunks: &ChunkMap, rng: &mut impl Rng) {
    mob.action = MobAction::Idle;
    if !mob.on_ground || !rng.gen_ratio(1, 12) {
        return;
    }
    let feet = mob.position.floor().as_ivec3();
    let r = WATER_SEARCH;
    let water = (-r..=r)
        .flat_map(|x| (-2..=1).flat_map(move |y| (-r..=r).map(move |z| IVec3::new(x, y, z))))
        .filter(|offset| {
            chunks
                .get_block(feet + *offset)
                .is_some_and(|block| block.id.is_watery())
        })
        .min_by_key(|offset| offset.length_squared());
    let towards = match water {
        Some(offset) => offset.as_vec3().with_y(0.0).normalize_or_zero(),
        None => {
            Vec3::new(rng.gen_range(-1.0..1.0), 0.0, rng.gen_range(-1.0..1.0)).normalize_or_zero()
        }
    };
    jump(mob);
    mob.velocity.y *= 0.6;
    mob.velocity.x = towards.x * 2.0;
    mob.velocity.z = towards.z * 2.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::BlockId;

    /// Before the first player of a world comes, every fish of it is awake and about to choose.
    #[test]
    fn a_fish_goes_back_to_its_shoal_in_loaded_terrain_only() {
        let at = Vec3::new(8.0, 24.0, 8.0);
        let goes_back = |chunks: &ChunkMap| {
            let fish = [at, at + Vec3::X * 6.0]
                .map(|position| ServerMob::new(MobKind::Shoalback, position));
            let mut mobs: HashMap<MobId, ServerMob> = (0..).zip(fish).collect();
            let rng = &mut shared::dice::rng();
            school(&mut mobs, &AwakeMobs::default(), chunks, rng);
            mobs[&0].action == MobAction::Walk
        };
        let loaded = ChunkMap::with_loaded_region(IVec3::ZERO, IVec3::splat(31));
        assert!(goes_back(&loaded));
        assert!(!goes_back(&ChunkMap::default()));
    }

    #[test]
    fn a_player_close_by_scares_a_fish_but_a_spectator_does_not() {
        use shared::players::game_mode::GameMode;
        let at = Vec3::new(8.5, 8.5, 8.5);
        let mut chunks = ChunkMap::with_loaded_region(IVec3::ZERO, IVec3::splat(15));
        chunks.fill_box(IVec3::splat(4), IVec3::splat(12), BlockId::Water);
        for game_mode in [GameMode::Survival, GameMode::Spectator] {
            let player = Player {
                id: 1,
                position: at + Vec3::X,
                game_mode,
                ..Default::default()
            };
            let players = HashMap::from_iter([(player.id, player)]);
            let mut fish = ServerMob::new(MobKind::Shoalback, at);
            act(&mut fish, &chunks, &players, 0.05, &mut shared::dice::rng());
            let scared = fish.action == MobAction::Flee;
            assert_eq!(scared, game_mode == GameMode::Survival, "{game_mode:?}");
        }
    }
}
