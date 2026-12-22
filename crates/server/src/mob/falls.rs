//! The falls of the mobs: they hurt as those of the players (`game_mode::fall_damage`, the rules
//! `fall_damage` and `fall_damage_percent`), those of the kinds a fall hurts
//! (`MobKind::is_hurt_by_falls`). A ridden steed falls with its rider, and is hurt with it
//! (`companions::bear_mount_blows`).

use bevy::platform::collections::{HashMap, HashSet};

use bevy::math::{IVec3, Vec3};
use rand::Rng;
use shared::{
    players::game_mode::fall_damage,
    world::{ChunkMap, MobId, ServerMob, WorldRules},
};

use crate::world::dropped_items::DroppedItems;

/// Counts a move of `rise` blocks along the up of `mob`, which weighs `weight`, in its fall: one
/// that rises starts its fall again.
pub(super) fn count(mob: &mut ServerMob, rise: f32, weight: f32) {
    if rise > 0.0 {
        mob.fall_distance = 0.0;
    } else {
        mob.fall_distance -= rise * weight;
    }
}

/// Ends the fall of `mob`, which the blocks at `into` stopped. Returns the blocks it fell: none
/// on a block that cushions a landing (`BlockId::cushions`), nor when it bumped into a ceiling.
pub(super) fn land(mob: &mut ServerMob, chunks: &ChunkMap, into: Vec3) -> f32 {
    let fallen = std::mem::take(&mut mob.fall_distance);
    if fallen <= 0.0 || !mob.on_ground || is_cushioned(mob, chunks, into) {
        return 0.0;
    }
    fallen
}

/// Whether the box of `mob` centred on `at` goes into a block that cushions a landing.
fn is_cushioned(mob: &ServerMob, chunks: &ChunkMap, at: Vec3) -> bool {
    let half = Vec3::new(mob.width, mob.height, mob.depth) / 2.0;
    let (min, max) = (
        (at - half).floor().as_ivec3(),
        (at + half).floor().as_ivec3(),
    );
    (min.x..=max.x).any(|x| {
        (min.y..=max.y).any(|y| {
            (min.z..=max.z).any(|z| {
                chunks
                    .get_block(IVec3::new(x, y, z))
                    .is_some_and(|block| block.id.cushions())
            })
        })
    })
}

/// Hurts the mobs that landed by the blocks each fell. One killed so is taken out of the world
/// with its loot and its experience, and added to `slain`.
pub(super) fn apply_falls(
    falls: Vec<(MobId, f32)>,
    rules: &WorldRules,
    mobs: &mut HashMap<MobId, ServerMob>,
    changed: &mut HashSet<MobId>,
    slain: &mut HashSet<MobId>,
    items: &mut DroppedItems,
    rng: &mut impl Rng,
) {
    if !rules.fall_damage {
        return;
    }
    for (id, fallen) in falls {
        let damage = rules.fall_hurt(fall_damage(fallen));
        let Some(mob) = mobs
            .get_mut(&id)
            .filter(|mob| damage > 0 && mob.kind.is_hurt_by_falls() && !mob.is_school())
        else {
            continue;
        };
        mob.damage += damage;
        mob.hurt_ticks = super::combat::MOB_INVULNERABILITY_TICKS;
        mob.struck = None;
        changed.insert(id);
        if mob.damage >= mob.max_health() {
            let dead = mobs.remove(&id).expect("the mob that landed");
            changed.remove(&id);
            slain.insert(id);
            super::combat::drop_loot(items, super::combat::loot(&dead, rng), dead.position);
            items.drop_orb(dead.experience(), dead.position, rng);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mob::behavior::mob_behavior_system, world::data::ServerWorldMap};
    use bevy::prelude::World;
    use bevy_ecs::system::RunSystemOnce;
    use shared::world::{BlockId, MobKind};

    /// Drops a mob of `kind` from `height` blocks over a floor of `floor`, with `depth` blocks of
    /// water on it, until it rests, under `rules`.
    fn drop_from(
        kind: MobKind,
        height: f32,
        (floor, depth): (BlockId, i32),
        rules: WorldRules,
    ) -> ServerWorldMap {
        let mut map = ServerWorldMap {
            chunks: ChunkMap::with_loaded_region(IVec3::new(-10, -16, -10), IVec3::new(9, 63, 9)),
            ..Default::default()
        };
        map.chunks
            .fill_box(IVec3::new(-10, 0, -10), IVec3::new(9, 0, 9), floor);
        if depth > 0 {
            map.chunks.fill_box(
                IVec3::new(-10, 1, -10),
                IVec3::new(9, depth, 9),
                BlockId::Water,
            );
        }
        let at = ServerMob::standing_at(kind, 0.5, 1.0 + height, 0.5);
        map.mobs.insert(0, ServerMob::new(kind, at));
        let mut world = World::new();
        world.insert_resource(map);
        world.insert_resource(rules);
        for _ in 0..80 {
            world.run_system_once(mob_behavior_system).unwrap();
        }
        world.remove_resource::<ServerWorldMap>().unwrap()
    }

    fn on_stone(kind: MobKind, height: f32) -> ServerWorldMap {
        drop_from(kind, height, (BlockId::Stone, 0), WorldRules::default())
    }

    #[test]
    fn a_fall_hurts_an_animal_and_a_hostile_more_from_higher_and_a_small_one_does_not() {
        for kind in [MobKind::Cow, MobKind::Stumpling] {
            assert_eq!(on_stone(kind, 2.0).mobs[&0].damage, 0, "{kind:?}");
            let low = on_stone(kind, 6.0).mobs[&0].damage;
            let high = on_stone(kind, 9.0).mobs[&0].damage;
            assert!(0 < low && low < high, "{kind:?}: {low}, {high}");
        }
    }

    #[test]
    fn a_deadly_fall_takes_the_mob_out_of_the_world_with_its_loot() {
        let map = on_stone(MobKind::Cow, 50.0);
        assert!(!map.mobs.contains_key(&0));
        assert!(map.slain_mobs.contains(&0) && !map.changed_mobs.contains(&0));
        assert!(map.dropped_items.ids().into_iter().next().is_some());
    }

    #[test]
    fn a_kind_that_lands_softly_is_never_hurt_by_a_fall() {
        for kind in [MobKind::Cat, MobKind::Chicken] {
            assert_eq!(on_stone(kind, 50.0).mobs[&0].damage, 0, "{kind:?}");
        }
    }

    #[test]
    fn water_and_the_rule_spare_a_mob_its_fall() {
        let off = WorldRules {
            fall_damage: false,
            ..Default::default()
        };
        for (ground, rules) in [
            ((BlockId::Stone, 4), WorldRules::default()),
            ((BlockId::Stone, 0), off),
        ] {
            let map = drop_from(MobKind::Cow, 20.0, ground, rules);
            assert_eq!(map.mobs[&0].damage, 0, "{ground:?}");
        }
    }
}
