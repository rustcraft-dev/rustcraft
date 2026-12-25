use crate::init::{RealtimeTick, ServerTime};
use crate::mods::Mods;
use crate::world::container_files::{ChunkContainers, ChunkContents};
use crate::world::format::{SavedWeather, WorldMeta};
use crate::world::generation::WorldGeneration;
use crate::world::weather::ServerWeather;
use crate::world::writer::{Copied, SaveJob, WorldWriter};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use ron::ser::PrettyConfig;
use shared::messages::PlayerId;
use shared::players::Player;
use shared::world::{to_local_pos, MobId, ServerMob, WorldGenSettings, WorldRules, WorldSeed};
use shared::TICKS_PER_SECOND;
#[cfg(test)]
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use uuid::Uuid;

#[derive(Message)]
pub enum SaveRequestEvent {
    World,
    Player(PlayerId),
}

use crate::world::data::ServerWorldMap;

/// Game ticks between two autosaves: 60 seconds.
pub const AUTOSAVE_INTERVAL_TICKS: u64 = 60 * TICKS_PER_SECOND;

/// The chunks not saved yet beyond which a save is queued before the autosave is due. A chunk
/// generated is not saved yet, and the server forgets none of those (`unload`): flying at a
/// render distance of 31, a player had the server hold 35 000 more of them a minute, until the
/// autosave, every one far behind it.
const MOST_DIRTY_CHUNKS: usize = 8192;

/// When the last save was queued, to space the autosaves.
#[derive(Resource)]
pub struct Autosave {
    pub last_save_tick: u64,
}

/// Reacts to the save requests, and to the autosave coming due, by handing the metadata, the
/// files of the players to save, the states of the mods and the dirty chunks to the writer
/// thread.
///
/// Runs after the broadcast, which is what feeds `dirty_chunks` from the change log.
pub fn save_world_system(
    mut world_map: ResMut<ServerWorldMap>,
    world_seed: Res<WorldSeed>,
    generation: Option<Res<WorldGeneration>>,
    time: Res<ServerTime>,
    weather: Res<ServerWeather>,
    mut writer: ResMut<WorldWriter>,
    mut autosave: ResMut<Autosave>,
    mut event: MessageReader<SaveRequestEvent>,
    // none in the apps of the tests that set up no mods
    mods: Option<ResMut<Mods>>,
    rules: Option<Res<WorldRules>>,
    realtime: Option<Res<RealtimeTick>>,
) {
    shared::perf_scope!("server.save");
    // A chunk the writer could not write is dirty again, so that this save retries it
    for chunk_pos in writer.take_failed_chunks() {
        world_map.dirty_chunks.insert(chunk_pos);
    }

    // Reads all events to prevent them from being queued forever and repeatedly request a save
    let mut save_requested = false;
    for ev in event.read() {
        save_requested = true;

        if let SaveRequestEvent::Player(id) = ev {
            let world_map = world_map.as_mut();
            if let Some(player) = world_map.players.get(id) {
                queue_player_save(
                    &world_map.players_to_save,
                    player,
                    world_map.accounts.get(id),
                );
            }
        }
    }

    // An autosave waits for a real-time tick that is not a world tick, at most two: the work
    // of a world tick and the copy a save makes of a world of thousands of mobs made one tick
    // of 40 to 60 ms in a flight
    let autosave_due = (time.0.saturating_sub(autosave.last_save_tick) >= AUTOSAVE_INTERVAL_TICKS
        || (world_map.dirty_chunks.len() >= MOST_DIRTY_CHUNKS && writer.is_idle()))
        && realtime.is_none_or(|tick| !tick.is_world_tick());
    if autosave_due {
        // A crash must not revert the connected players to their state at join
        let world_map = world_map.as_mut();
        for player in world_map.players.values() {
            let account = world_map.accounts.get(&player.id);
            queue_player_save(&world_map.players_to_save, player, account);
        }
    }
    let saves = save_requested || autosave_due;
    super::home::save_places(&mut world_map, std::time::Instant::now(), saves);
    if saves {
        autosave.last_save_tick = time.0;
        let settings = generation.map(|g| g.settings.clone()).unwrap_or_default();
        let mods = mods
            .map(|mut mods| mods.save_states(&mut world_map))
            .unwrap_or_default();
        if let Some(rules) = rules {
            keep_rules(&mut world_map, *rules);
        }
        queue_save(
            &mut world_map,
            (*world_seed, settings),
            time.0,
            weather.saved(),
            mods,
            &mut writer,
        );
    }
}

/// Keeps `rules`, the world's now, in its manifest, which a save writes: the rules `/gamerule`
/// and the mods set are those the world starts with again. A world made before the manifests
/// keeps none, but once `/gamerule` gave it one (`handlers::chat_message`).
pub fn keep_rules(world_map: &mut ServerWorldMap, rules: WorldRules) {
    if let Some(manifest) = world_map.manifest.as_mut() {
        manifest.rules = rules;
    }
}

/// Hands the metadata, with the seed and the generation settings of the world and the
/// `weather`, the files of the players to save, the states of the mods `mods` and a copy of
/// every dirty chunk, with its chests, furnaces and power cells, to the writer. A chunk is dirty until it
/// is handed over, so a second save queued while the first is being written does not copy it
/// again unless it changed.
fn queue_save(
    world_map: &mut ServerWorldMap,
    (seed, generation): (WorldSeed, WorldGenSettings),
    tick: u64,
    weather: SavedWeather,
    mods: Vec<(String, Vec<u8>)>,
    writer: &mut WorldWriter,
) {
    let dir = world_map.saved.clone();
    world_map
        .paper_maps
        .save(dir.as_deref(), &world_map.numbers.blocks);
    let vehicles = crate::vehicles::save::copy_vehicles(
        dir.as_deref(),
        &world_map.chunks,
        &world_map.numbers.blocks,
    );
    let dirty: Vec<IVec3> = world_map.dirty_chunks.drain().collect();
    if dirty.is_empty() {
        debug!(
            "[{}] No chunk to save, writing the metadata only",
            world_map.name
        );
    }
    let chunks = dirty
        .into_iter()
        .filter_map(|pos| {
            // The slabs of the ether bridges, which last seconds, are never saved
            let chunk = super::ether::without_ether_slabs(world_map.chunks.chunk(pos)?);
            // nor the blocks the spells raised, saved as what they stand in for
            let chunk = crate::spells::without_conjured(chunk, pos, world_map);
            let contents = ChunkContents {
                chests: by_local_pos(world_map.chunks.containers_of_chunk(pos)),
                furnaces: by_local_pos(world_map.chunks.furnaces_of_chunk(pos)),
                power: by_local_pos(world_map.chunks.power_cells_of_chunk(pos)),
            };
            Some((pos, chunk, contents))
        })
        .collect();
    // the names of the pack kinds of mobs, those of packs not loaded kept
    world_map.saved_mob_names = super::block_numbers::saved_mob_names(
        shared::content::content(),
        &world_map.saved_mob_names,
    );
    let job = SaveJob {
        meta: WorldMeta {
            dropped_items: world_map.dropped_items.to_saved(),
            weather: Some(weather),
            generation,
            difficulty: world_map.difficulty,
            game_mode: world_map.game_mode,
            boss_defeated: world_map.boss.defeated,
            guardians_defeated: world_map.guardians.to_saved(),
            // sorted by the writer
            unborn: world_map.unborn.to_unsorted(),
            ziplines: world_map.chunks.ziplines().iter().copied().collect(),
            power_lines: world_map.chunks.power_lines().iter().copied().collect(),
            tracks: world_map.chunks.tracks().to_map(),
            trains: world_map.trains.to_saved(),
            harbours: world_map.harbours.clone(),
            mob_names: Some(world_map.saved_mob_names.clone()),
            orphaned_mobs: world_map.orphaned_mobs.clone(),
            manifest: world_map.manifest.clone(),
            // put in by the writer, from `copied`
            ..WorldMeta::new(world_map.name.clone(), seed, tick, Default::default())
        },
        players: world_map.players_to_save.to_write(),
        mods,
        chunks,
        numbers: Arc::clone(&world_map.numbers),
        copied: Copied {
            mobs: saved_mobs(&world_map.mobs),
            vehicles,
        },
    };

    if let Err(job) = writer.submit(job) {
        error!(
            "[{}] The world writer is gone, nothing was saved",
            world_map.name
        );
        world_map
            .dirty_chunks
            .extend(job.chunks.into_iter().map(|(pos, ..)| pos));
        // without a writer, the vehicles are written here, as they were before it wrote them
        if let Some(vehicles) = job.copied.vehicles {
            vehicles.write();
        }
    }
}

/// The mobs a save keeps: all but the projectiles in flight (`MobKind::is_projectile`), so
/// that a load never finds one, the boss, asleep again after a load (`mob::boss`), and the
/// guardians, which come back whole where they are not beaten (`mob::guardians`).
///
/// In lists, which the writer makes the map of the metadata of, off the tick: hashing them
/// into a map on the tick took it 10 to 20 ms in a world of 17 000 mobs. The threads of the
/// server's pool copy a part each: copying them all on the tick's thread took it 7 to 17 ms.
fn saved_mobs(mobs: &HashMap<MobId, ServerMob>) -> Vec<Vec<(MobId, ServerMob)>> {
    let kept: Vec<(&MobId, &ServerMob)> = mobs
        .iter()
        .filter(|(_, mob)| !mob.kind.is_projectile() && !mob.kind.is_unique())
        .collect();
    let copy = |part: &[(&MobId, &ServerMob)]| -> Vec<(MobId, ServerMob)> {
        part.iter().map(|&(id, mob)| (*id, mob.clone())).collect()
    };
    let pool = super::pool::server_pool();
    // fewer are copied at once rather than waiting for threads
    let per_part = kept.len().div_ceil(pool.thread_num().max(1)).max(2048);
    if kept.len() <= per_part {
        return vec![copy(&kept)];
    }
    pool.scope(|scope| {
        for part in kept.chunks(per_part) {
            scope.spawn(async move { copy(part) });
        }
    })
}

/// What the blocks of one kind of a chunk hold, given by global position, by local position
/// and sorted.
fn by_local_pos<'a, T: Clone + 'a>(
    held: impl Iterator<Item = (IVec3, &'a T)>,
) -> ChunkContainers<T> {
    let mut held: ChunkContainers<T> = held
        .map(|(global, value)| (to_local_pos(&global), value.clone()))
        .collect();
    held.sort_by_key(|(local, _)| (local.x, local.y, local.z));
    held
}

/// The name, without `.ron`, of the file of the player `id` of the account `account`, if it has
/// one (hub mode): the account, rather than the id the game derives from it.
pub fn player_file_stem(id: PlayerId, account: Option<&Uuid>) -> String {
    account.map_or_else(|| id.to_string(), Uuid::to_string)
}

/// The players whose files are still to be written, as they were when last queued, each by the
/// name of its file without `.ron` (`player_file_stem`). The writer thread, which shares them,
/// takes each away once its file is in place: a player who comes back before is given this state
/// (`load_from_file::load_joining_player`), its file holding an older one, and a player whose
/// file could not be written is written by the next save.
#[derive(Clone, Debug, Default)]
pub struct UnwrittenPlayers(Arc<Mutex<HashMap<String, Arc<Player>>>>);

impl UnwrittenPlayers {
    fn lock(&self) -> MutexGuard<'_, HashMap<String, Arc<Player>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The last state of the player of the file `stem`, if it is still to be written.
    pub fn get(&self, stem: &str) -> Option<Arc<Player>> {
        self.lock().get(stem).cloned()
    }

    /// Those a save writes: all of them, as they are now.
    fn to_write(&self) -> PlayersToWrite {
        PlayersToWrite {
            players: self
                .lock()
                .iter()
                .map(|(stem, player)| (stem.clone(), Arc::clone(player)))
                .collect(),
            unwritten: self.clone(),
        }
    }
}

/// The players a save writes (`UnwrittenPlayers::to_write`).
#[derive(Default)]
pub struct PlayersToWrite {
    pub players: Vec<(String, Arc<Player>)>,
    unwritten: UnwrittenPlayers,
}

impl PlayersToWrite {
    /// The file of the player at `index` is in place: it is no longer to be written, unless it
    /// was queued again meanwhile.
    pub fn written(&self, index: usize) {
        let (stem, player) = &self.players[index];
        let mut unwritten = self.unwritten.lock();
        if unwritten
            .get(stem)
            .is_some_and(|last| Arc::ptr_eq(last, player))
        {
            unwritten.remove(stem);
        }
    }

    /// None is to be written: the world is not saved.
    pub fn discard(&self) {
        (0..self.players.len()).for_each(|index| self.written(index));
    }
}

/// Puts a copy of `player` among `players_to_save`: the next save hands it to the writer, which
/// writes its file (`player_file`) and syncs it with the chunks. Syncing it alone took the tick
/// several milliseconds, and writing out the files of all the players at an autosave more.
/// `account` is the one of the player on a server in hub mode.
pub fn queue_player_save(
    players_to_save: &UnwrittenPlayers,
    player: &Player,
    account: Option<&Uuid>,
) {
    // a bot is no one's: nothing of it is kept
    if crate::bots::is_bot(player.id) {
        return;
    }
    let stem = player_file_stem(player.id, account);
    players_to_save
        .lock()
        .insert(stem, Arc::new(player.clone()));
}

/// What the file of `player` holds: its own accessories, never those a game lent it, which
/// last while it is connected (`Inventory::lock_accessories`); and riding the cabin of a thread,
/// which is not saved, it stands on the anchor its ride ends at (`Cabin::arrival`), not midway
/// in the air.
pub(super) fn player_file(player: &Player) -> Result<String, ron::Error> {
    let owned;
    let player = if player.inventory.accessories_locked() || player.footwork.cabin.is_some() {
        let mut own = player.clone();
        own.inventory.unlock_accessories();
        if let Some(cabin) = own.footwork.cabin.take() {
            let at = cabin.arrival(own.height);
            own.set_gravity(shared::gravity::Gravity::Down, at);
            own.velocity = Vec3::ZERO;
            if !cabin.up {
                own.sky_anchor = shared::world::Solar::anchor_of(at.x, at.z);
            }
        }
        owned = own;
        &owned
    } else {
        player
    };
    // RON Serialization config
    let pretty_config = PrettyConfig::new()
        .with_depth_limit(3)
        .with_separate_tuple_members(true)
        .with_enumerate_arrays(true);

    // Serialize Complete player data
    ron::ser::to_string_pretty(player, pretty_config)
}

#[cfg(test)]
pub fn save_player_data(
    player: &Player,
    file_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    crate::world::format::write_atomically(file_path, player_file(player)?.as_bytes())?;
    Ok(())
}

#[cfg(test)]
#[path = "save_bench.rs"]
mod bench;

#[cfg(test)]
mod tests {
    use super::*;

    mod saving {
        use super::*;
        use crate::world::chunk_files::{read_chunks, CHUNKS_DIR};
        use crate::world::format::FORMAT_VERSION;
        use shared::world::{BlockData, BlockDirection, BlockId, ChunkMap, WeatherKind};
        use std::sync::{Arc, Mutex};
        use std::time::{Duration, Instant};

        const CLEAR: SavedWeather = SavedWeather {
            kind: WeatherKind::Clear,
            ticks_left: 1,
        };

        fn stone() -> BlockData {
            BlockData::new(BlockId::Stone, BlockDirection::Front)
        }

        fn world_map(chunks: i32) -> ServerWorldMap {
            ServerWorldMap {
                name: "w".into(),
                chunks: ChunkMap::with_loaded_region(
                    IVec3::ZERO,
                    IVec3::new(chunks * 16 - 1, 15, 15),
                ),
                ..default()
            }
        }

        fn app(map: ServerWorldMap, writer: WorldWriter, tick: u64) -> App {
            let mut app = App::new();
            app.add_message::<SaveRequestEvent>()
                .insert_resource(map)
                .insert_resource(WorldSeed(1))
                .insert_resource(ServerTime(tick))
                .insert_resource(ServerWeather {
                    kind: WeatherKind::Rain,
                    ticks_left: 777,
                    strike_in: 1,
                })
                .insert_resource(writer)
                .insert_resource(Autosave { last_save_tick: 0 })
                .add_systems(Update, save_world_system);
            app
        }

        /// Stops the writer, which writes everything queued first.
        fn flush(app: &mut App) {
            drop(app.world_mut().remove_resource::<WorldWriter>());
        }

        #[test]
        fn only_the_dirty_chunks_are_copied_and_a_second_save_does_not_copy_them_again() {
            let jobs = Arc::new(Mutex::new(Vec::new()));
            let sink = jobs.clone();
            let mut writer = WorldWriter::spawn_with(move |job| {
                sink.lock().unwrap().push(job.chunks.len());
                Vec::new()
            })
            .unwrap();
            let mut map = world_map(3);
            map.dirty_chunks.extend([IVec3::ZERO, IVec3::X]);

            queue_save(
                &mut map,
                (WorldSeed(1), Default::default()),
                1,
                CLEAR,
                Vec::new(),
                &mut writer,
            );
            queue_save(
                &mut map,
                (WorldSeed(1), Default::default()),
                2,
                CLEAR,
                Vec::new(),
                &mut writer,
            );
            map.dirty_chunks.insert(IVec3::X);
            queue_save(
                &mut map,
                (WorldSeed(1), Default::default()),
                3,
                CLEAR,
                Vec::new(),
                &mut writer,
            );
            drop(writer);

            assert_eq!(*jobs.lock().unwrap(), vec![2, 0, 1]);
            assert!(map.dirty_chunks.is_empty());
        }

        #[test]
        fn a_save_request_writes_the_dirty_chunks_and_the_metadata() {
            let tmp = tempfile::tempdir().unwrap();
            let mut map = world_map(2);
            map.game_mode = shared::players::game_mode::GameMode::Creative;
            map.difficulty = shared::world::hostiles::Difficulty::Peaceful;
            map.chunks.set_block(IVec3::new(1, 2, 3), stone());
            // A Cinderling is saved, the ember it threw is not
            use shared::world::{MobKind, ServerMob};
            map.mobs
                .insert(1, ServerMob::new(MobKind::Cinderling, Vec3::splat(4.0)));
            map.mobs
                .insert(2, ServerMob::new(MobKind::Ember, Vec3::splat(5.0)));
            map.dirty_chunks.insert(IVec3::ZERO);
            let mut app = app(
                map,
                WorldWriter::spawn(tmp.path().into(), None).unwrap(),
                10,
            );
            app.world_mut().write_message(SaveRequestEvent::World);

            app.update();
            flush(&mut app);

            let chunks = read_chunks(&tmp.path().join(CHUNKS_DIR)).unwrap();
            assert_eq!(chunks.len(), 1);
            assert_eq!(
                chunks[&IVec3::ZERO].get(IVec3::new(1, 2, 3)),
                Some(&stone())
            );
            let meta: WorldMeta =
                ron::de::from_str(&std::fs::read_to_string(tmp.path().join("world.ron")).unwrap())
                    .unwrap();
            assert_eq!(
                (meta.name.as_str(), meta.time, meta.format_version),
                ("w", 10, FORMAT_VERSION)
            );
            let weather = meta.weather.unwrap();
            assert_eq!((weather.kind, weather.ticks_left), (WeatherKind::Rain, 777));
            assert_eq!(
                meta.difficulty,
                shared::world::hostiles::Difficulty::Peaceful
            );
            assert_eq!(
                meta.game_mode,
                shared::players::game_mode::GameMode::Creative
            );
            assert_eq!(meta.mobs.keys().copied().collect::<Vec<_>>(), [1]);
            assert!(
                meta.mob_names.is_some(),
                "the kinds of the packs are listed"
            );
        }

        #[test]
        fn the_power_lines_are_saved_with_the_world() {
            use shared::world::power::PowerLine;
            let tmp = tempfile::tempdir().unwrap();
            let mut map = world_map(2);
            let line = PowerLine::new(IVec3::new(1, 2, 3), IVec3::new(20, 2, 3));
            map.chunks.power_lines_mut().insert(line);
            let mut app = app(
                map,
                WorldWriter::spawn(tmp.path().into(), None).unwrap(),
                10,
            );
            app.world_mut().write_message(SaveRequestEvent::World);

            app.update();
            flush(&mut app);

            let meta: WorldMeta =
                ron::de::from_str(&std::fs::read_to_string(tmp.path().join("world.ron")).unwrap())
                    .unwrap();
            assert_eq!(meta.power_lines, vec![line]);
        }

        /// The bug caught: a line of track gone, or joined otherwise, once its world is left and
        /// entered again.
        #[test]
        fn the_tracks_are_saved_with_the_world_and_loaded_as_they_were() {
            use bevy::math::Vec3;
            use shared::world::track::{TrackPoint, Tracks};
            let tmp = tempfile::tempdir().unwrap();
            let mut map = world_map(2);
            let globes = map.chunks.globes().clone();
            let [from, to] = [0.5, 40.5].map(|z| TrackPoint {
                at: Vec3::new(z / 10.0, 64.0, z),
                along: Vec3::Z,
            });
            let tracks = map.chunks.tracks_mut();
            let (p, q) = (tracks.end_at(from, &globes), tracks.end_at(to, &globes));
            tracks.lay(p, q.opposite(), &globes).unwrap();
            let laid = tracks.to_map();
            let mut app = app(
                map,
                WorldWriter::spawn(tmp.path().into(), None).unwrap(),
                10,
            );
            app.world_mut().write_message(SaveRequestEvent::World);

            app.update();
            flush(&mut app);

            let meta: WorldMeta =
                ron::de::from_str(&std::fs::read_to_string(tmp.path().join("world.ron")).unwrap())
                    .unwrap();
            let world = crate::world::format::WorldData::from(meta);
            let mut loaded = Tracks::default();
            loaded.replace(world.tracks);
            assert_eq!(loaded.to_map(), laid);

            // a world saved before the tracks has none
            let none = WorldMeta::new(
                "w".into(),
                shared::world::WorldSeed(1),
                0,
                Default::default(),
            );
            let text = ron::ser::to_string(&none).unwrap();
            assert!(!text.contains("tracks"));
            assert!(ron::de::from_str::<WorldMeta>(&text)
                .unwrap()
                .tracks
                .is_empty());
        }

        /// The rules of the world now are saved in its manifest, and read back as they were; a
        /// world made before the manifests is saved without one.
        #[test]
        fn a_save_keeps_the_rules_of_the_world_in_its_manifest() {
            for manifest in [Some(shared::WorldManifest::all_default()), None] {
                let tmp = tempfile::tempdir().unwrap();
                let mut map = world_map(1);
                map.manifest = manifest.clone();
                let mut app = app(
                    map,
                    WorldWriter::spawn(tmp.path().into(), None).unwrap(),
                    10,
                );
                let mut rules = WorldRules::default();
                rules.set_by_name("hunger", "false").unwrap();
                rules.set_by_name("combat", "classic").unwrap();
                app.insert_resource(rules);
                app.world_mut().write_message(SaveRequestEvent::World);

                app.update();
                flush(&mut app);

                let meta: WorldMeta = ron::de::from_str(
                    &std::fs::read_to_string(tmp.path().join("world.ron")).unwrap(),
                )
                .unwrap();
                match manifest {
                    Some(manifest) => {
                        let saved = meta.manifest.expect("the manifest is saved");
                        assert_eq!(saved.rules, rules);
                        assert_eq!(saved.experience, manifest.experience);
                        assert_eq!(saved.modules, manifest.modules);
                    }
                    None => assert!(meta.manifest.is_none()),
                }
            }
        }

        #[test]
        fn a_save_writes_the_contents_of_the_chests_of_the_dirty_chunks() {
            use crate::world::container_files::{read_containers, CONTAINERS_DIR};
            use shared::world::Container;

            let tmp = tempfile::tempdir().unwrap();
            let mut map = world_map(2);
            let chest = IVec3::new(17, 2, 3);
            map.chunks
                .set_block(chest, BlockData::new(BlockId::Chest, BlockDirection::Front));
            map.chunks.insert_container(chest, Container::default());
            map.dirty_chunks.insert(IVec3::X);
            let mut app = app(
                map,
                WorldWriter::spawn(tmp.path().into(), None).unwrap(),
                10,
            );
            app.world_mut().write_message(SaveRequestEvent::World);

            app.update();
            flush(&mut app);

            let containers =
                read_containers::<Container>(&tmp.path().join(CONTAINERS_DIR)).unwrap();
            assert_eq!(
                containers,
                std::collections::HashMap::from([(chest, Container::default())])
            );
        }

        #[test]
        fn a_save_writes_the_furnaces_of_the_dirty_chunks() {
            use crate::world::container_files::{read_containers, FURNACES_DIR};
            use shared::world::Furnace;

            let tmp = tempfile::tempdir().unwrap();
            let mut map = world_map(2);
            let furnace = IVec3::new(17, 2, 3);
            map.chunks.set_block(
                furnace,
                BlockData::new(BlockId::LitFurnace, BlockDirection::Front),
            );
            let burning = Furnace {
                burn_left: 9,
                burn_total: 100,
                ..Default::default()
            };
            map.chunks.insert_furnace(furnace, burning.clone());
            map.dirty_chunks.insert(IVec3::X);
            let mut app = app(
                map,
                WorldWriter::spawn(tmp.path().into(), None).unwrap(),
                10,
            );
            app.world_mut().write_message(SaveRequestEvent::World);

            app.update();
            flush(&mut app);

            let furnaces = read_containers::<Furnace>(&tmp.path().join(FURNACES_DIR)).unwrap();
            assert_eq!(
                furnaces,
                std::collections::HashMap::from([(furnace, burning)])
            );
        }

        #[test]
        fn nothing_is_written_between_requests_until_the_autosave_is_due() {
            let tmp = tempfile::tempdir().unwrap();
            let mut map = world_map(1);
            map.dirty_chunks.insert(IVec3::ZERO);
            let writer = WorldWriter::spawn(tmp.path().into(), None).unwrap();
            let mut app = app(map, writer, 100 + AUTOSAVE_INTERVAL_TICKS - 1);
            app.world_mut().resource_mut::<Autosave>().last_save_tick = 100;

            app.update();
            assert!(app
                .world()
                .resource::<ServerWorldMap>()
                .dirty_chunks
                .contains(&IVec3::ZERO));

            app.world_mut().resource_mut::<ServerTime>().0 += 1;
            app.update();
            flush(&mut app);

            assert!(app
                .world()
                .resource::<ServerWorldMap>()
                .dirty_chunks
                .is_empty());
            assert_eq!(read_chunks(&tmp.path().join(CHUNKS_DIR)).unwrap().len(), 1);
        }

        #[test]
        fn the_autosave_writes_the_connected_players_with_their_current_state() {
            let tmp = tempfile::tempdir().unwrap();
            let players_dir = tmp.path().join("players");
            let mut map = world_map(1);
            let mut player = Player::new(7, "Zed".into(), Vec3::ZERO, Transform::default());
            player.position = Vec3::new(12.0, 34.0, 56.0);
            map.players.insert(7, player);
            let writer = WorldWriter::spawn(tmp.path().into(), None).unwrap();
            let mut app = app(map, writer, AUTOSAVE_INTERVAL_TICKS - 1);

            app.update();
            assert!(
                !players_dir.join("7.ron").exists(),
                "autosave is not due yet"
            );

            app.world_mut().resource_mut::<ServerTime>().0 += 1;
            app.update();
            flush(&mut app);

            let saved: Player =
                ron::de::from_str(&std::fs::read_to_string(players_dir.join("7.ron")).unwrap())
                    .unwrap();
            assert_eq!(saved.position, Vec3::new(12.0, 34.0, 56.0));
        }

        #[test]
        fn the_mobs_copied_in_parts_are_every_mob_saved_once() {
            use shared::world::MobKind;
            // more than a part holds, a projectile one in ten
            let mobs: HashMap<MobId, ServerMob> = (0..10_000u128)
                .map(|id| {
                    let kind = if id % 10 == 0 {
                        MobKind::Ember
                    } else {
                        MobKind::Cinderling
                    };
                    (id, ServerMob::new(kind, Vec3::splat(id as f32)))
                })
                .collect();
            let parts = saved_mobs(&mobs);
            let threads = crate::world::pool::server_pool().thread_num();
            assert!(parts.len() > 1 || threads == 1, "copied in one part");
            let mut saved: Vec<MobId> = parts.into_iter().flatten().map(|(id, _)| id).collect();
            saved.sort();
            let mut expected: Vec<MobId> = mobs
                .iter()
                .filter(|(_, mob)| !mob.kind.is_projectile())
                .map(|(id, _)| *id)
                .collect();
            expected.sort();
            assert_eq!(saved, expected);
        }

        /// An autosave due on a world tick waits for the next real-time tick that is not one,
        /// and is not forgotten meanwhile.
        #[test]
        fn an_autosave_due_on_a_world_tick_is_queued_at_the_next_tick_that_is_not_one() {
            let saves = Arc::new(Mutex::new(0));
            let counted = saves.clone();
            let writer = WorldWriter::spawn_with(move |_| {
                *counted.lock().unwrap() += 1;
                Vec::new()
            })
            .unwrap();
            let mut app = app(world_map(1), writer, AUTOSAVE_INTERVAL_TICKS);
            let world_tick = RealtimeTick(shared::WORLD_TICK_RATIO * 10);
            assert!(world_tick.is_world_tick());
            app.insert_resource(world_tick);
            app.update();
            let mut ticks = 0;
            while app.world().resource::<Autosave>().last_save_tick == 0 {
                ticks += 1;
                assert!(
                    ticks < shared::WORLD_TICK_RATIO,
                    "the autosave was never queued"
                );
                app.world_mut().resource_mut::<RealtimeTick>().0 += 1;
                app.update();
            }
            assert!(ticks > 0, "the autosave was queued on a world tick");
            assert!(!app.world().resource::<RealtimeTick>().is_world_tick());
            flush(&mut app);
            assert_eq!(*saves.lock().unwrap(), 1);
        }

        #[test]
        fn a_chunk_that_failed_to_write_is_written_by_the_next_save() {
            let tmp = tempfile::tempdir().unwrap();
            let chunks_dir = tmp.path().join(CHUNKS_DIR);
            std::fs::create_dir_all(&chunks_dir).unwrap();
            let squatter = chunks_dir.join("0_0_0.region.tmp");
            std::fs::create_dir(&squatter).unwrap();
            let mut map = world_map(1);
            map.dirty_chunks.insert(IVec3::ZERO);
            let mut app = app(
                map,
                WorldWriter::spawn(tmp.path().into(), None).unwrap(),
                10,
            );
            app.world_mut().write_message(SaveRequestEvent::World);
            app.update();

            // the writer reports the failure, the next update makes the chunk dirty again
            let start = Instant::now();
            while !app
                .world()
                .resource::<ServerWorldMap>()
                .dirty_chunks
                .contains(&IVec3::ZERO)
            {
                assert!(
                    start.elapsed() < Duration::from_secs(10),
                    "no failure reported"
                );
                std::thread::sleep(Duration::from_millis(5));
                app.update();
            }
            std::fs::remove_dir(&squatter).unwrap();
            app.world_mut().write_message(SaveRequestEvent::World);
            app.update();
            flush(&mut app);

            assert_eq!(read_chunks(&chunks_dir).unwrap().len(), 1);
        }

        #[test]
        fn a_save_with_a_dead_writer_keeps_the_chunks_dirty() {
            let writer = WorldWriter::spawn_with(|_| Vec::new()).unwrap();
            let mut map = world_map(1);
            map.dirty_chunks.insert(IVec3::ZERO);
            // The thread ends once the sender is gone; a job queued after is given back
            let mut writer = writer;
            writer.close_for_test();

            queue_save(
                &mut map,
                (WorldSeed(1), Default::default()),
                1,
                CLEAR,
                Vec::new(),
                &mut writer,
            );

            assert!(map.dirty_chunks.contains(&IVec3::ZERO));
        }

        /// A world saved in the folder of `tmp`, where the player 7 held diamonds when its file
        /// was last written.
        fn world_of_a_player(
            tmp: &tempfile::TempDir,
        ) -> (ServerWorldMap, shared::GameFolderPaths, std::path::PathBuf) {
            let paths = shared::GameFolderPaths {
                game_folder_path: tmp.path().into(),
                assets_folder_path: tmp.path().into(),
            };
            let world = tmp.path().join(crate::world::data::SAVE_PATH).join("w");
            std::fs::create_dir_all(world.join("players")).unwrap();
            let map = world_map(1);
            save_player_data(&holding(5), &world.join("players/7.ron")).unwrap();
            (map, paths, world)
        }

        /// The player 7, holding `nb` diamonds.
        fn holding(nb: u32) -> Player {
            use shared::world::{ItemId, ItemStack};
            let mut player = Player::new(7, "Ann".into(), Vec3::Y, Transform::default());
            if nb > 0 {
                let diamonds = ItemStack {
                    item_id: ItemId::Diamond,
                    item_type: ItemId::Diamond.get_default_type(),
                    nb,
                };
                player.inventory.inner.insert(0, diamonds);
            }
            player
        }

        fn held(player: &Player) -> u32 {
            player.inventory.inner.values().map(|stack| stack.nb).sum()
        }

        fn save(map: &mut ServerWorldMap, writer: &mut WorldWriter) {
            let world = (WorldSeed(1), Default::default());
            queue_save(map, world, 1, CLEAR, Vec::new(), writer);
        }

        #[test]
        fn a_player_who_comes_back_before_its_file_is_written_is_as_it_left() {
            use crate::world::load_from_file::load_joining_player;
            use std::sync::mpsc::channel;

            let tmp = tempfile::tempdir().unwrap();
            let (mut map, paths, world) = world_of_a_player(&tmp);
            // a writer that writes each save when told to, and tells when it is written
            let (write, told) = channel::<()>();
            let (done, written) = channel::<()>();
            let mut writer = WorldWriter::spawn_with(move |job| {
                told.recv().unwrap();
                let outcome = crate::world::writer::write_job(&world, job);
                assert!(outcome.is_complete());
                done.send(()).unwrap();
                outcome.failed_chunks
            })
            .unwrap();
            let back = |map: &ServerWorldMap| {
                held(&load_joining_player(map, 7, "Ann", None, &paths).unwrap())
            };
            assert_eq!(back(&map), 5, "from its file");

            // it leaves, its diamonds in a chest
            queue_player_save(&map.players_to_save, &holding(0), None);
            assert_eq!(back(&map), 0, "no save is queued yet");
            save(&mut map, &mut writer);
            assert_eq!(back(&map), 0, "the save is not written yet");

            // it left again with 2 of them while the first save is written
            queue_player_save(&map.players_to_save, &holding(2), None);
            write.send(()).unwrap();
            written.recv().unwrap();
            assert_eq!(back(&map), 2, "its file holds the state before");

            save(&mut map, &mut writer);
            write.send(()).unwrap();
            written.recv().unwrap();
            assert!(map.players_to_save.get("7").is_none(), "all is written");
            assert_eq!(back(&map), 2, "from its file");
        }

        #[test]
        fn a_player_whose_file_could_not_be_written_is_told_and_written_by_the_next_save() {
            use crate::world::writer::write_job;

            let tmp = tempfile::tempdir().unwrap();
            let (mut map, _, world) = world_of_a_player(&tmp);
            let complete = Arc::new(Mutex::new(Vec::new()));
            let (sink, dir) = (complete.clone(), world.clone());
            let mut writer = WorldWriter::spawn_with(move |job| {
                let outcome = write_job(&dir, job);
                sink.lock().unwrap().push(outcome.is_complete());
                // the next save finds the disk well again
                let _ = std::fs::remove_dir(dir.join("players/7.ron.tmp"));
                outcome.failed_chunks
            })
            .unwrap();
            std::fs::create_dir(world.join("players/7.ron.tmp")).unwrap();
            queue_player_save(&map.players_to_save, &holding(2), None);
            save(&mut map, &mut writer);
            while !writer.is_idle() {
                std::thread::yield_now();
            }
            save(&mut map, &mut writer);
            drop(writer);

            assert_eq!(*complete.lock().unwrap(), [false, true]);
            let file = std::fs::read_to_string(world.join("players/7.ron")).unwrap();
            assert_eq!(held(&ron::de::from_str(&file).unwrap()), 2);
        }

        #[test]
        fn a_world_that_is_not_saved_keeps_no_player_who_left() {
            let mut map = world_map(1);
            let mut writer = WorldWriter::discarding().unwrap();
            queue_player_save(&map.players_to_save, &holding(2), None);
            save(&mut map, &mut writer);
            drop(writer);
            assert!(map.players_to_save.get("7").is_none());
        }
    }
}
