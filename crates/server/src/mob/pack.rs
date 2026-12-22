//! The chests on the backs of the donkeys and the mules (`ServerMob::pack`). A chest put on a
//! tamed one (`combat::interact`) is opened, sneaking, as a chest is (`InventoryAction::OpenPack`):
//! while the server simulates the inputs of a player, it lends the pack that player opens or
//! has open, if its mob is the player's and within reach, to the map of the chunks
//! (`ChunkMap::packs`), and takes it back after (`lend`, `take_back`). It is saved with its
//! mob, and dropped where the mob dies.

use bevy::platform::collections::{HashMap, HashSet};

use bevy::math::Vec3;
use shared::{
    messages::PlayerFrameInput,
    players::{inventory::InventoryAction, Player},
    world::{ChunkMap, DroppedItem, MobId, MobKind, ServerMob},
};

use crate::world::dropped_items::DroppedItems;

/// How far from the centre of its mob a player uses a pack, in blocks.
pub const PACK_REACH: f32 = 5.0;

/// Whether `player` may use the pack of `mob`: its owner, within `PACK_REACH`; anyone for the
/// chest of a minecart.
pub fn may_open(player: &Player, mob: &ServerMob) -> bool {
    let allowed = mob.kind == MobKind::ChestMinecart
        || (mob.kind.carries_chest() && mob.owner.as_deref() == Some(player.name.as_str()));
    mob.pack.is_some() && allowed && mob.position.distance(player.position) <= PACK_REACH
}

/// Lends the pack `player` opens with `input`, or has open, to `chunks`, if it may use it.
/// Returns the mob whose pack was lent, to `take_back`.
pub fn lend(
    player: &Player,
    input: &PlayerFrameInput,
    mobs: &HashMap<MobId, ServerMob>,
    chunks: &mut ChunkMap,
) -> Option<MobId> {
    let opened = input
        .inventory_actions
        .iter()
        .rev()
        .find_map(|action| match action {
            InventoryAction::OpenPack(id) => Some(*id),
            _ => None,
        });
    let id = opened.or(player.inventory.open_pack)?;
    let mob = mobs.get(&id).filter(|mob| may_open(player, mob))?;
    chunks.packs.insert(id, (**mob.pack.as_ref()?).clone());
    Some(id)
}

/// Takes the pack of `id` back from `chunks` into its mob, which changed if it holds something
/// else.
pub fn take_back(
    id: Option<MobId>,
    mobs: &mut HashMap<MobId, ServerMob>,
    changed: &mut HashSet<MobId>,
    chunks: &mut ChunkMap,
) {
    let Some(id) = id else {
        return;
    };
    let Some(contents) = chunks.packs.remove(&id) else {
        return;
    };
    if let Some(mob) = mobs.get_mut(&id) {
        if mob.pack.as_deref() != Some(&contents) {
            mob.pack = Some(Box::new(contents));
            changed.insert(id);
        }
    }
}

/// Drops what the pack of `mob`, dead, held where it was: the stacks as they are, enchanted or
/// worn. The chest itself is of its loot (`combat::loot`), with which it falls
/// (`combat::drop_remains`).
pub fn drop_pack(items: &mut DroppedItems, mob: &ServerMob) {
    let Some(pack) = &mob.pack else {
        return;
    };
    for stack in pack.stacks() {
        items.spawn(DroppedItem::new(stack, mob.position, Vec3::Y * 4.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mob::{arrow, combat, companions, falls};
    use crate::world::data::ServerWorldMap;
    use crate::world::explosion::{explode, Blast};
    use bevy::ecs::system::RunSystemOnce;
    use rand::{rngs::StdRng, SeedableRng};
    use shared::players::{bow::BowShot, riding::Riding};
    use shared::world::{Container, ItemId, ItemStack, WorldRules};

    #[test]
    fn a_pack_is_lent_to_its_owner_near_it_and_taken_back_with_what_it_put_in() {
        let mut ann = Player {
            name: "Ann".into(),
            ..Default::default()
        };
        let mut donkey = ServerMob::new(MobKind::Donkey, Vec3::X * 2.0);
        donkey.owner = Some("Ann".into());
        donkey.pack = Some(Box::default());
        let mut mobs = HashMap::from([(9, donkey)]);
        let mut chunks = ChunkMap::default();
        let mut input = PlayerFrameInput::default();
        input.inventory_actions.push(InventoryAction::OpenPack(9));

        let mut bob = ann.clone();
        bob.name = "Bob".into();
        assert_eq!(lend(&bob, &input, &mobs, &mut chunks), None);
        let lent = lend(&ann, &input, &mobs, &mut chunks);
        assert_eq!(lent, Some(9));
        let mut held = Container::default();
        held.slots[0] = Some(ItemStack {
            item_id: ItemId::Stone,
            item_type: ItemId::Stone.get_default_type(),
            nb: 3,
        });
        chunks.packs.insert(9, held.clone());
        let mut changed = HashSet::new();
        take_back(lent, &mut mobs, &mut changed, &mut chunks);
        assert_eq!(mobs[&9].pack.as_deref(), Some(&held));
        assert!(changed.contains(&9));
        assert!(chunks.packs.is_empty());

        ann.position = Vec3::X * 20.0;
        assert_eq!(lend(&ann, &input, &mobs, &mut chunks), None, "out of reach");
    }

    const DONKEY: MobId = 9;

    /// A donkey about to die, at the origin of a world of air, with a diamond in its chest.
    fn dying_donkey() -> ServerWorldMap {
        let mut donkey = ServerMob::new(MobKind::Donkey, Vec3::ZERO);
        let mut pack = Container::default();
        pack.slots[5] = Some(ItemStack {
            item_id: ItemId::Diamond,
            item_type: ItemId::Diamond.get_default_type(),
            nb: 3,
        });
        donkey.pack = Some(Box::new(pack));
        donkey.damage = donkey.max_health() - 1;
        let mut map = ServerWorldMap {
            chunks: ChunkMap::with_loaded_region(
                bevy::math::IVec3::splat(-32),
                bevy::math::IVec3::splat(31),
            ),
            ..Default::default()
        };
        map.mobs.insert(DONKEY, donkey);
        let ann = Player {
            id: 1,
            name: "Ann".into(),
            position: Vec3::new(-20.0, 0.0, 0.0),
            ..Default::default()
        };
        map.players.insert(1, ann);
        map
    }

    /// Lets `shot` fly at the donkey until it is gone.
    fn shoot(map: &mut ServerWorldMap, shot: BowShot) {
        let arrow = arrow::arrow(1, Vec3::new(-3.0, 0.3, 0.0), Vec3::X, shot);
        map.mobs.insert(20, arrow);
        let mut world = bevy::prelude::World::new();
        world.insert_resource(std::mem::take(map));
        let mut time = bevy::time::Time::<bevy::time::Fixed>::default();
        time.advance_by(std::time::Duration::from_secs(1) / shared::TICKS_PER_SECOND as u32);
        world.insert_resource(time);
        for _ in 0..20 {
            world.run_system_once(arrow::arrow_system).unwrap();
        }
        *map = world.remove_resource().unwrap();
    }

    fn one(item_id: ItemId) -> ItemStack {
        ItemStack {
            item_id,
            item_type: item_id.get_default_type(),
            nb: 1,
        }
    }

    #[test]
    fn what_a_mob_carries_falls_whatever_kills_it() {
        type Death = fn(&mut ServerWorldMap, &mut StdRng);
        let deaths: [(&str, Death); 8] = [
            ("the bite of a wolf", |map, rng| {
                let mut wolf = ServerMob::new(MobKind::Wolf, Vec3::X);
                wolf.owner = Some("Ann".into());
                map.mobs.insert(20, wolf);
                companions::apply_bites(
                    vec![(20, DONKEY)],
                    &mut map.mobs,
                    &mut map.changed_mobs,
                    &mut map.slain_mobs,
                    &mut map.players,
                    &mut map.dropped_items,
                    &Default::default(),
                    rng,
                );
            }),
            ("a blow its rider was spared", |map, rng| {
                let rider = map.players.get_mut(&1).unwrap();
                let traits = shared::world::HorseTraits::of_kind(MobKind::Donkey, rng);
                rider.riding = Some(Riding::steed(DONKEY, MobKind::Donkey, &traits, 0.0));
                rider.mount_blows = 5;
                companions::bear_mount_blows(
                    &mut map.players,
                    &mut map.mobs,
                    &mut map.changed_mobs,
                    &mut map.slain_mobs,
                    &mut map.dropped_items,
                    rng,
                );
            }),
            ("a fall", |map, rng| {
                falls::apply_falls(
                    vec![(DONKEY, 40.0)],
                    &WorldRules::default(),
                    &mut map.mobs,
                    &mut map.changed_mobs,
                    &mut map.slain_mobs,
                    &mut map.dropped_items,
                    rng,
                );
            }),
            ("a blast", |map, rng| {
                explode(map, &WorldRules::default(), &Blast::tnt(Vec3::X), rng);
            }),
            ("an arrow", |map, _| {
                let shot = BowShot {
                    power: 1.0,
                    damage: 9,
                    ..BowShot::splash(&one(ItemId::Arrow), 600)
                };
                shoot(map, shot);
            }),
            ("a splash of poison", |map, _| {
                shoot(map, BowShot::splash(&one(ItemId::SplashPoisonPotion), 600));
            }),
            ("a slam", |map, rng| {
                combat::slam(map, 1, Vec3::ZERO, rng);
            }),
            ("a spell", |map, rng| {
                crate::spells::hurt_mob(map, DONKEY, 1, 5, Vec3::ZERO, rng);
            }),
        ];
        let mut lost = Vec::new();
        for (death, kill) in deaths {
            let mut map = dying_donkey();
            kill(&mut map, &mut StdRng::seed_from_u64(1));
            assert!(!map.mobs.contains_key(&DONKEY), "{death} spares it");
            let dropped = map.dropped_items.ids();
            let fell = dropped
                .iter()
                .filter_map(|id| map.dropped_items.get(*id))
                .any(|item| (item.stack.item_id, item.stack.nb) == (ItemId::Diamond, 3));
            if !fell {
                lost.push(death);
            }
        }
        assert!(lost.is_empty(), "what it carried is lost by {lost:?}");
    }
}
