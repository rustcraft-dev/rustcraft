//! The signal, simulated by the server only (`shared::world::signal`): the blocks it changes reach
//! the clients as block updates, and are saved with their chunks. This system feeds the
//! simulation with what changed in the tick (blocks, chests, chunks loaded, who stands where and
//! the light of the day) and acts upon what it did: the items of the blocks that broke, what the
//! ejectors threw, and the players and mobs a ram lifted.

use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use rand::Rng;
use shared::{
    players::{blocks::BrokenBlock, bow::BowShot},
    world::{
        global_block_to_chunk_pos,
        growth::reaped,
        logistics::insert,
        signal::{daylight, Ejection, Harvest, SignalContext, SignalEffects, SignalSim},
        stack, BlockData, BlockId, ChunkMap, DroppedItem, ItemId, ItemType, ServerMob,
    },
};

use super::data::ServerWorldMap;
use super::logistics::Logistics;
use crate::init::ServerTime;

/// The simulation of the signal of the world being played.
#[derive(Resource, Default)]
pub struct Signal {
    pub sim: SignalSim,
}

/// How fast an ejector throws an item, in blocks per second.
const EJECT_SPEED: f32 = 4.0;
/// How hard an ejector shoots an arrow, as a bow drawn this far.
const EJECTED_ARROW_POWER: f32 = 0.8;
/// The damage of an arrow an ejector shoots.
const EJECTED_ARROW_DAMAGE: u32 = 4;
/// The shooter of an arrow no player shot.
pub const NO_SHOOTER: u64 = u64::MAX;

/// A tick of the signal: once the players, the fires and the liquids have changed the blocks of
/// the tick.
pub fn signal_system(
    mut signal: ResMut<Signal>,
    mut logistics: ResMut<Logistics>,
    mut world_map: ResMut<ServerWorldMap>,
    time: Res<ServerTime>,
) {
    let map = &mut *world_map;
    let signal = &mut *signal;
    let chunks = &mut map.chunks;
    // A world just loaded: its chunks loaded so far are looked at, those to come as they come
    let plate_chunks = &mut map.plate_chunks;
    let may_hold_plates = |chunks: &ChunkMap, chunk_pos| {
        chunks
            .chunk(chunk_pos)
            .is_some_and(|chunk| chunk.may_hold(is_plate))
    };
    let loaded = if chunks.keeps_loaded_chunks() {
        chunks.take_loaded_chunks()
    } else {
        signal.sim = SignalSim::default();
        logistics.reset();
        plate_chunks.clear();
        chunks.keep_loaded_chunks();
        let mut loaded: Vec<IVec3> = chunks.chunk_positions().collect();
        loaded.sort_by_key(|c| (c.x, c.y, c.z));
        loaded
    };
    for chunk_pos in loaded {
        signal.sim.load_chunk(chunks, chunk_pos);
        logistics.load_chunk(chunks, chunk_pos);
        if may_hold_plates(chunks, chunk_pos) {
            plate_chunks.insert(chunk_pos);
        }
    }
    // In a fixed order, for the order of the evaluations not to depend on a hash
    let mut changed: Vec<IVec3> = chunks.changed_blocks().collect();
    changed.sort_by_key(|pos| (pos.x, pos.y, pos.z));
    for pos in changed {
        signal.sim.notify(chunks, pos);
        if is_plate(chunks.get_block(pos)) {
            plate_chunks.insert(global_block_to_chunk_pos(&pos));
        }
    }
    // Those unloaded, or whose plates are gone
    plate_chunks.retain(|&chunk_pos| may_hold_plates(chunks, chunk_pos));
    let mut containers: Vec<IVec3> = chunks.changed_containers().collect();
    containers.sort_by_key(|pos| (pos.x, pos.y, pos.z));
    for pos in containers {
        signal.sim.notify_container(chunks, pos);
    }

    // What stands where, for the plates only: none to press, none looked for
    let mut feet = Vec::new();
    if !map.plate_chunks.is_empty() {
        let chunks = &*chunks;
        let plate_chunks = &map.plate_chunks;
        let mob_foot = |mob: &ServerMob| mob.position - Vec3::Y * mob.kind.size().y / 2.0;
        // The mobs whose feet may be in the columns of the plates, in the order of their ids
        // (`MobsNear::in_columns`), rather than every mob of the world
        let near = (map.awake_mobs.near(&map.changed_mobs)).map(|near| {
            let columns: HashSet<IVec2> = plate_chunks.iter().map(|chunk| chunk.xz()).collect();
            near.in_columns(columns)
        });
        let mobs: Box<dyn Iterator<Item = Vec3>> = match near {
            Some(ids) => Box::new(
                ids.into_iter()
                    .filter_map(|id| map.mobs.get(&id))
                    .map(mob_foot),
            ),
            None => Box::new(map.mobs.values().map(mob_foot)),
        };
        feet.extend(
            (map.players.values())
                .filter(|player| !player.game_mode.is_spectator())
                .map(|player| player.position - Vec3::Y * player.height / 2.0)
                .chain(mobs)
                .chain(map.dropped_items.positions())
                .filter(|&foot| may_stand_on_plate(chunks, plate_chunks, foot)),
        );
    }
    let day = map.day_frozen_at.unwrap_or(time.0);
    // a hangar door does not close on a player (`shared::world::hangar`)
    let bodies = map
        .players
        .values()
        .filter(|player| !player.game_mode.is_spectator())
        .map(|player| {
            let half = player.half_size();
            (player.position - half, player.position + half)
        })
        .collect();
    let context = SignalContext {
        feet,
        bodies,
        daylight: daylight(day),
        day: Some(day),
    };
    let effects = signal.sim.step(chunks, &context);
    apply_effects(map, effects);
}

/// Whether a body whose feet are at `foot` may stand on a pressure plate, the plates lying in
/// `plate_chunks` alone: its cell, as the signal finds it (`SignalSim::press_plates`), lies in
/// one of them, or over an edge of a round world in one of them. A world of thousands of mobs
/// looked up the block under each of them every tick, for a few plates.
fn may_stand_on_plate(chunks: &ChunkMap, plate_chunks: &HashSet<IVec3>, foot: Vec3) -> bool {
    let globes = chunks.globes();
    let cell = (foot + Vec3::Y * 0.01).floor().as_ivec3();
    let seam = globes.seam_of_cell(cell);
    let cell = seam.map_or(cell, |seam| seam.cell(cell));
    if plate_chunks.contains(&global_block_to_chunk_pos(&cell)) {
        return true;
    }
    // the cell, if its chunk is not loaded, is read over the edge (`ChunkMap::get_block`); one
    // on a sheet has no seam (`seam` is none, the cell is where it was)
    seam.is_some()
        && globes
            .seam_of_cell(cell)
            .is_some_and(|seam| plate_chunks.contains(&global_block_to_chunk_pos(&seam.cell(cell))))
}

/// Whether `block` is a pressure plate, pressed or not.
pub fn is_plate(block: Option<&BlockData>) -> bool {
    block.is_some_and(|block| block.id == BlockId::PressurePlate)
}

/// Drops the items of the blocks that broke, throws what the ejectors threw, and carries what
/// stood where a ram pushed a block.
fn apply_effects(map: &mut ServerWorldMap, effects: SignalEffects) {
    let mut rng = shared::dice::rng();
    for (position, block) in effects.broken {
        let broken = BrokenBlock {
            position,
            block,
            contents: None,
            furnace: None,
            harvested: true,
        };
        map.dropped_items.drop_block_items(&broken, &mut rng);
    }
    for ejection in effects.ejected {
        eject(map, ejection, &mut rng);
    }
    for harvest in effects.harvested {
        gather(map, harvest);
    }
    for (cell, step) in effects.pushed {
        // who stands there over an edge of a round world is on another sheet
        let way = map.chunks.globes().seam_of_cell(cell);
        let (cell, step) = way.map_or((cell, step), |way| (way.cell(cell), way.step(step)));
        let inside = |centre: Vec3, half: Vec3| {
            let low = centre - half;
            let high = centre + half;
            let (min, max) = (cell.as_vec3(), cell.as_vec3() + Vec3::ONE);
            low.cmplt(max).all() && high.cmpgt(min).all()
        };
        for player in map.players.values_mut() {
            if !player.game_mode.is_spectator() && inside(player.position, player.half_size()) {
                let mut moved = player.movement_state();
                moved.position += step.as_vec3();
                player.set_movement_state(moved);
            }
        }
        for (id, mob) in map.mobs.iter_mut() {
            if inside(mob.position, mob.kind.size() / 2.0) {
                mob.position += step.as_vec3();
                map.changed_mobs.insert(*id);
            }
        }
    }
}

/// What a harvester reaped: the drops of the crop, but a seed for the sprout already planted
/// again, go into the container behind it, or fall where the crop stood.
fn gather(map: &mut ServerWorldMap, harvest: Harvest) {
    let mut drops: Vec<(ItemId, u32)> = if harvest.crop == BlockId::RipeBerryBush {
        vec![(ItemId::Berries, 2)]
    } else {
        let mut drops: Vec<_> = harvest.crop.get_drops(1).into_iter().collect();
        drops.sort_by_key(|(item, _)| item.index());
        drops
    };
    if let Some(sprout) = reaped(harvest.crop) {
        if let Some((_, nb)) = drops
            .iter_mut()
            .find(|(item, nb)| *nb > 0 && item.get_default_type() == ItemType::Block(sprout))
        {
            *nb -= 1;
        }
    }
    let at = harvest.at.as_vec3() + Vec3::new(0.5, 0.25, 0.5);
    for (item, nb) in drops {
        if nb == 0 {
            continue;
        }
        let stack = stack(item, nb);
        if let Some(left) = insert(&mut map.chunks, harvest.behind, stack, false) {
            map.dropped_items
                .spawn(DroppedItem::new(left, at, Vec3::Y * 2.0));
        }
    }
}

/// Feeds the item an ejector throws to an animal in front of it that eats it, if one does and
/// may: it wants a mate, or grows up sooner. One not tamed is never tamed by an ejector.
/// Returns whether one ate it.
fn feed_animal(map: &mut ServerWorldMap, ejection: &Ejection, rng: &mut impl Rng) -> bool {
    let item = ejection.stack.item_id;
    let cell = (ejection.from + ejection.toward.as_vec3() * 0.4).floor();
    let (low, high) = (cell - Vec3::splat(0.25), cell + Vec3::splat(1.25));
    let mut ids: Vec<_> = map.mobs.keys().copied().collect();
    ids.sort_unstable();
    for id in ids {
        let Some(mob) = map.mobs.get_mut(&id) else {
            continue;
        };
        let half = mob.kind.size() / 2.0;
        let touches =
            (mob.position - half).cmplt(high).all() && (mob.position + half).cmpgt(low).all();
        let wild = mob.kind.is_tameable() && mob.owner.is_none();
        if !touches || wild || !mob.kind.eats(item) {
            continue;
        }
        if crate::mob::breeding::feed(mob, "", item, rng) {
            map.changed_mobs.insert(id);
            return true;
        }
    }
    false
}

/// Throws `ejection` out of its ejector: an arrow is shot, a food an animal in front of it eats
/// is fed to it, any other item flies.
fn eject(map: &mut ServerWorldMap, ejection: Ejection, rng: &mut impl Rng) {
    let fed = !ejection.shot
        && crate::edges::beside(map, ejection.from, |map| feed_animal(map, &ejection, rng));
    if fed {
        return;
    }
    let toward = ejection.toward.as_vec3();
    // a little off its line, as Minecraft's dispenser
    let spread = Vec3::new(
        rng.gen_range(-0.1..0.1),
        rng.gen_range(0.0..0.15),
        rng.gen_range(-0.1..0.1),
    );
    if ejection.shot {
        let shot = BowShot {
            power: EJECTED_ARROW_POWER,
            damage: EJECTED_ARROW_DAMAGE,
            recoverable: true,
            ammo: ejection.stack.item_id,
            pierce: 0,
            ammo_type: ejection.stack.item_type,
            flame: 0,
        };
        let arrow: ServerMob = crate::mob::arrow::arrow(
            NO_SHOOTER,
            ejection.from + Vec3::Y * crate::mob::arrow::BELOW_EYES,
            toward + spread,
            shot,
        );
        crate::mob::add_mob(&mut map.mobs, &mut map.changed_mobs, arrow);
        return;
    }
    map.dropped_items.spawn(DroppedItem::new(
        ejection.stack,
        ejection.from,
        (toward + spread) * EJECT_SPEED,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::gravity::Gravity;
    use shared::players::{game_mode::GameMode, Player, PLAYER_HEIGHT};
    use shared::world::{BlockData, BlockDirection, ChunkMap, Container, MobKind};

    fn world() -> ServerWorldMap {
        ServerWorldMap {
            chunks: ChunkMap::with_loaded_region(IVec3::splat(-16), IVec3::splat(15)),
            ..Default::default()
        }
    }

    #[test]
    fn a_harvest_goes_into_the_chest_behind_but_a_seed_for_the_sprout() {
        let mut map = world();
        let chest = IVec3::new(-1, 1, 0);
        map.chunks
            .set_block(chest, BlockData::new(BlockId::Chest, BlockDirection::Front));
        map.chunks.insert_container(chest, Container::default());
        let harvest = Harvest {
            at: IVec3::new(1, 1, 0),
            crop: BlockId::RipeRye,
            harvester: IVec3::new(0, 1, 0),
            behind: chest,
        };
        gather(&mut map, harvest);
        let held: Vec<_> = map.chunks.container(chest).unwrap().stacks().collect();
        assert_eq!(held.len(), 1);
        assert_eq!((held[0].item_id, held[0].nb), (ItemId::Rye, 2));
        // without a container, it falls where the crop stood
        gather(
            &mut map,
            Harvest {
                behind: IVec3::new(5, 1, 5),
                ..harvest
            },
        );
        assert_eq!(map.dropped_items.ids().len(), 1);
    }

    #[test]
    fn an_ejector_feeds_the_animal_in_front_of_it_rather_than_throwing() {
        let mut map = world();
        let cow = ServerMob::new(MobKind::Cow, Vec3::new(1.5, 1.7, 0.5));
        map.mobs.insert(7, cow);
        let ejection = |item: ItemId| Ejection {
            from: Vec3::new(1.1, 1.5, 0.5),
            toward: IVec3::X,
            stack: shared::world::stack(item, 1),
            shot: false,
        };
        let mut rng = shared::dice::rng();
        // what it does not eat flies
        eject(&mut map, ejection(ItemId::Cobblestone), &mut rng);
        assert_eq!(map.dropped_items.ids().len(), 1);
        eject(&mut map, ejection(ItemId::Rye), &mut rng);
        assert_eq!(map.dropped_items.ids().len(), 1);
        assert!(map.mobs[&7].in_love > 0);
        assert!(map.changed_mobs.contains(&7));
    }

    /// The bug caught: the feet looked for in the chunks of the plates only, a body past an
    /// edge of a round world, on a plate over it, was not.
    #[test]
    fn a_body_past_an_edge_of_a_round_world_is_looked_for_on_the_plate_over_it() {
        use super::super::edge_tests::{edges, foot, round_land};
        let mut chunks = round_land();
        for (within, out) in edges() {
            let beyond = within + out;
            let placed = chunks.place_of(beyond);
            assert_ne!(placed, beyond, "past the edge");
            chunks.set_block(
                placed,
                BlockData::new(BlockId::PressurePlate, BlockDirection::Front),
            );
            let plate_chunks: HashSet<IVec3> = [global_block_to_chunk_pos(&placed)].into();
            for at in [beyond, placed] {
                // the plate the signal finds under it (`SignalSim::press_plates`)
                assert!(is_plate(chunks.get_block(chunks.place_of(at))));
                assert!(may_stand_on_plate(&chunks, &plate_chunks, foot(at)));
            }
            // and on the sheet, far from it, none
            let far = within - out * 40;
            assert!(!is_plate(chunks.get_block(chunks.place_of(far))));
            assert!(!may_stand_on_plate(&chunks, &plate_chunks, foot(far)));
        }
    }

    /// The world after half a second of the signal, `block` set at the origin and `player` there.
    fn after_signal(block: BlockId, player: Player) -> ServerWorldMap {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Signal::default());
        world.insert_resource(Logistics::default());
        world.insert_resource(ServerTime(0));
        let mut map = self::world();
        map.chunks
            .fill_box(IVec3::NEG_Y, IVec3::NEG_Y, BlockId::Stone);
        map.chunks
            .set_block(IVec3::ZERO, BlockData::new(block, BlockDirection::Front));
        map.players.insert(1, player);
        world.insert_resource(map);
        for _ in 0..shared::WORLD_TICKS_PER_SECOND / 2 {
            world.run_system_once(signal_system).unwrap();
        }
        world.remove_resource().unwrap()
    }

    /// The bugs caught: a door closed on who was once a spectator, or on who lies across it under
    /// a sideways gravity, or held open by a spectator.
    #[test]
    fn a_hangar_door_closes_on_a_spectator_but_on_no_body_in_it() {
        let inside = Vec3::new(0.5, PLAYER_HEIGHT / 2.0, 0.5);
        let player = |position| Player::new(1, "p".into(), position, Transform::default());
        let spectator = Player {
            game_mode: GameMode::Spectator,
            ..player(inside)
        };
        let once_spectator = Player {
            mode_before_spectator: Some(GameMode::Survival),
            ..player(inside)
        };
        // its middle more than half its width off the door
        let lying = Player {
            gravity: Gravity::East,
            ..player(Vec3::new(1.0 + PLAYER_HEIGHT / 2.0 - 0.3, 0.5, 0.5))
        };
        for (who, player, closes) in [
            ("a spectator", spectator, true),
            ("once a spectator", once_spectator, false),
            ("lying across", lying, false),
        ] {
            let map = after_signal(BlockId::HangarPanelOpen, player);
            let panel = map.chunks.get_block(IVec3::ZERO).unwrap().id;
            assert_eq!(panel == BlockId::HangarPanel, closes, "{who}");
        }
    }

    #[test]
    fn a_ram_carries_a_player_along_but_no_spectator() {
        let at = Vec3::new(0.5, PLAYER_HEIGHT / 2.0, 0.5);
        for (game_mode, carried) in [(GameMode::Survival, true), (GameMode::Spectator, false)] {
            let mut map = self::world();
            let player = Player {
                game_mode,
                ..Player::new(1, "p".into(), at, Transform::default())
            };
            map.players.insert(1, player);
            let effects = SignalEffects {
                pushed: vec![(IVec3::ZERO, IVec3::X)],
                ..Default::default()
            };
            apply_effects(&mut map, effects);
            assert_eq!(map.players[&1].position != at, carried, "{game_mode:?}");
        }
    }

    #[test]
    fn a_plate_is_pressed_by_a_player_but_by_no_spectator() {
        for (game_mode, pressed) in [(GameMode::Survival, true), (GameMode::Spectator, false)] {
            let feet = Vec3::new(0.5, 0.0, 0.5);
            let player = Player {
                game_mode,
                ..Player::new(
                    1,
                    "p".into(),
                    feet + Vec3::Y * PLAYER_HEIGHT / 2.0,
                    Transform::default(),
                )
            };
            let map = after_signal(BlockId::PressurePlate, player);
            let level = map.chunks.get_block(IVec3::ZERO).unwrap().level;
            let on = level & shared::world::signal::state::ON != 0;
            assert_eq!(on, pressed, "{game_mode:?}");
        }
    }

    #[test]
    fn the_feet_are_looked_for_while_a_plate_is_loaded_only_and_press_it() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Signal::default());
        world.insert_resource(Logistics::default());
        world.insert_resource(ServerTime(0));
        let mut map = self::world();
        map.chunks.fill_box(
            IVec3::new(-16, 0, -16),
            IVec3::new(15, 0, 15),
            BlockId::Stone,
        );
        map.chunks.take_changed_blocks();
        map.mobs
            .insert(1, ServerMob::new(MobKind::Cow, Vec3::new(3.5, 1.7, 3.5)));
        world.insert_resource(map);
        let tick = |world: &mut World| world.run_system_once(signal_system).unwrap();
        let plate_at = |world: &World, pos: IVec3| {
            world
                .resource::<ServerWorldMap>()
                .chunks
                .get_block(pos)
                .copied()
        };
        tick(&mut world);
        assert!(world.resource::<ServerWorldMap>().plate_chunks.is_empty());

        // A plate set under the cow: pressed
        let plate = IVec3::new(3, 1, 3);
        world.resource_mut::<ServerWorldMap>().chunks.set_block(
            plate,
            BlockData::new(BlockId::PressurePlate, BlockDirection::Front),
        );
        tick(&mut world);
        let chunk = global_block_to_chunk_pos(&plate);
        assert_eq!(
            world.resource::<ServerWorldMap>().plate_chunks,
            [chunk].into()
        );
        assert_ne!(
            plate_at(&world, plate).unwrap().level & shared::world::signal::state::ON,
            0
        );

        // Its chunk unloaded: none looked for
        let mut map = world.resource_mut::<ServerWorldMap>();
        let unloaded = map.chunks.remove_chunk(chunk).unwrap();
        tick(&mut world);
        assert!(world.resource::<ServerWorldMap>().plate_chunks.is_empty());

        // Loaded again, with its plate
        let mut map = world.resource_mut::<ServerWorldMap>();
        map.chunks.insert_chunk(chunk, unloaded);
        tick(&mut world);
        assert_eq!(
            world.resource::<ServerWorldMap>().plate_chunks,
            [chunk].into()
        );
    }
}
