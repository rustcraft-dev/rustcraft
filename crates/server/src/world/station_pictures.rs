//! The pictures of the orbital stations from afar (`shared::world::solar::station::picture`,
//! `docs/rfcs/orbital-stations.md`, section 7), which the clients draw where a station is seen
//! from.
//!
//! A picture is made from the chunks of its cube once a player needs it: those loaded, the
//! others read from the saved regions of the world, as a station's chunks are seldom loaded.
//! Nothing more is kept beside `stations.ron`. Then a change of a block in its cube marks its
//! chunk, which is read again, loaded or saved, `REMADE_AFTER` world ticks at the earliest after
//! the picture was last made: a station being built is sent at most every 10 s.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use bevy::prelude::*;
use bevy_renet::RenetServer;
use shared::messages::{PlayerId, ServerToClientMessage};
use shared::world::solar::station::picture::{
    cell_of, cells_in_chunk, chunk_cells, cube_chunks, Picture,
};
use shared::world::solar::station::ALCOVE_PITCH;
use shared::world::{global_block_to_chunk_pos, BlockId, Chunk};
use shared::TICKS_PER_SECOND;

use crate::init::ServerLobby;
use crate::network::extensions::SendGameMessageExtension;
use crate::world::chunk_files::{read_chunk, read_region_chunks, region_of, CHUNKS_DIR};
use crate::world::data::ServerWorldMap;

/// How many world ticks after a picture was made a change of its station's blocks makes it
/// again, at the earliest.
pub const REMADE_AFTER: u64 = 10 * TICKS_PER_SECOND;

/// The picture of a station, as the server keeps it.
#[derive(Debug)]
struct Kept {
    alcove: IVec2,
    /// Its cells by their places in the cube, once made from all its chunks.
    cells: Option<HashMap<IVec3, BlockId>>,
    /// The chunks of its cube whose blocks changed since it was made.
    changed: HashSet<IVec3>,
    /// The tick of the pictures it was made at last.
    made: u64,
    /// What it was sent as last, and to whom.
    picture: Picture,
    told: HashSet<PlayerId>,
}

/// The pictures of the stations of a world, and the world ticks they count.
#[derive(Default)]
pub struct StationPictures {
    world: Option<PathBuf>,
    ticks: u64,
    kept: HashMap<u32, Kept>,
}

/// The chunk at `chunk_pos` of `world_map`: loaded, else saved, in the numbers of the process.
fn chunk_at(world_map: &ServerWorldMap, chunk_pos: IVec3) -> Option<Chunk> {
    if let Some(chunk) = world_map.chunks.chunk(chunk_pos) {
        return Some(chunk.clone());
    }
    let dir = world_map.saved.as_ref()?.join(CHUNKS_DIR);
    let chunk = read_chunk(&dir, chunk_pos)?;
    Some(world_map.numbers.blocks.read(chunk))
}

/// The cells of the cube of `alcove`, from all its chunks: those of the map, else the saved ones.
fn whole_picture(world_map: &ServerWorldMap, alcove: IVec2) -> HashMap<IVec3, BlockId> {
    let (low, high) = cube_chunks(alcove);
    let within = |pos: IVec3| pos.cmpge(low).all() && pos.cmple(high).all();
    let mut saved = HashMap::new();
    if let Some(dir) = &world_map.saved {
        let dir = dir.join(CHUNKS_DIR);
        let (first, last) = (region_of(low), region_of(high));
        for x in first.x..=last.x {
            for y in first.y..=last.y {
                for z in first.z..=last.z {
                    let read = read_region_chunks(&dir, IVec3::new(x, y, z));
                    saved.extend(read.into_iter().filter(|(pos, _)| within(*pos)));
                }
            }
        }
    }
    let mut cells = HashMap::new();
    for x in low.x..=high.x {
        for y in low.y..=high.y {
            for z in low.z..=high.z {
                let pos = IVec3::new(x, y, z);
                let found = match world_map.chunks.chunk(pos) {
                    Some(chunk) => chunk_cells(alcove, pos, chunk),
                    None => match saved.remove(&pos) {
                        Some(chunk) => {
                            chunk_cells(alcove, pos, &world_map.numbers.blocks.read(chunk))
                        }
                        None => continue,
                    },
                };
                cells.extend(found);
            }
        }
    }
    cells
}

/// The alcove whose cube may hold the block at `at`: the nearest on the grid.
fn alcove_near(at: IVec3) -> IVec2 {
    let pitch = ALCOVE_PITCH as f32;
    IVec2::new(
        (at.x as f32 / pitch).round() as i32,
        (at.z as f32 / pitch).round() as i32,
    )
}

impl StationPictures {
    /// A world tick: notes the blocks of the tick changed in the cubes of the stations, makes
    /// the pictures that `players` need and those changed, as they may be, and gives what to send
    /// to whom.
    pub fn tick(
        &mut self,
        world_map: &ServerWorldMap,
        players: &[PlayerId],
    ) -> Vec<(PlayerId, ServerToClientMessage)> {
        if self.world != world_map.saved {
            *self = Self {
                world: world_map.saved.clone(),
                ..default()
            };
        }
        self.ticks += 1;
        let stations = world_map.stations.list();
        self.kept.retain(|id, kept| {
            stations
                .iter()
                .any(|s| s.id == *id && s.alcove == kept.alcove)
        });
        for station in stations {
            self.kept.entry(station.id).or_insert_with(|| Kept {
                alcove: station.alcove,
                cells: None,
                changed: HashSet::new(),
                made: 0,
                picture: Picture::default(),
                told: HashSet::new(),
            });
        }
        if !self.kept.is_empty() {
            let by_alcove: HashMap<IVec2, u32> = self
                .kept
                .iter()
                .map(|(id, kept)| (kept.alcove, *id))
                .collect();
            for at in world_map.chunks.changed_blocks() {
                let alcove = alcove_near(at);
                let Some(id) = by_alcove.get(&alcove) else {
                    continue;
                };
                if cell_of(alcove, at).is_some() {
                    if let Some(kept) = self.kept.get_mut(id) {
                        kept.changed.insert(global_block_to_chunk_pos(&at));
                    }
                }
            }
        }
        let mut sent = Vec::new();
        for (id, kept) in &mut self.kept {
            kept.told.retain(|player| players.contains(player));
            let needed = players.iter().any(|player| !kept.told.contains(player));
            let made = match &mut kept.cells {
                None if !needed => continue,
                None => {
                    kept.cells = Some(whole_picture(world_map, kept.alcove));
                    kept.changed.clear();
                    true
                }
                Some(cells)
                    if !kept.changed.is_empty() && self.ticks >= kept.made + REMADE_AFTER =>
                {
                    for chunk_pos in kept.changed.drain() {
                        for cell in cells_in_chunk(kept.alcove, chunk_pos) {
                            cells.remove(&cell);
                        }
                        if let Some(chunk) = chunk_at(world_map, chunk_pos) {
                            cells.extend(chunk_cells(kept.alcove, chunk_pos, &chunk));
                        }
                    }
                    true
                }
                Some(_) => false,
            };
            if made {
                kept.made = self.ticks;
                let picture = Picture::of(kept.cells.as_ref().unwrap_or(&HashMap::new()));
                if picture != kept.picture || kept.told.is_empty() {
                    kept.picture = picture;
                    kept.told.clear();
                }
            }
            for player in players {
                if kept.told.insert(*player) {
                    let picture = kept.picture.clone();
                    sent.push((
                        *player,
                        ServerToClientMessage::StationPicture { id: *id, picture },
                    ));
                }
            }
        }
        sent
    }
}

/// Sends the pictures of the stations to who needs them: each player who joins, and everyone
/// once one is made again (`StationPictures::tick`). Before the world's broadcast, which empties
/// the log of the blocks changed it reads.
pub fn station_pictures_system(
    world_map: Res<ServerWorldMap>,
    lobby: Res<ServerLobby>,
    server: Option<ResMut<RenetServer>>,
    mut pictures: Local<StationPictures>,
) {
    let players: Vec<PlayerId> = lobby.players.keys().copied().collect();
    let sent = pictures.tick(&world_map, &players);
    let Some(mut server) = server else { return };
    for (player, message) in sent {
        server.send_game_message(player, message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::world::solar::station::{alcove_cell, OrbitKind};
    use shared::world::solar::test_system;
    use shared::world::{BlockData, BlockDirection, Bodies, ChunkMap};

    use crate::stations::found_station;

    /// A world of the test system with a station founded at mid height, and the station's id
    /// and the middle block of its alcove.
    fn world_with_a_station(dir: Option<&std::path::Path>) -> (ServerWorldMap, u32, IVec3) {
        let mut chunks = ChunkMap::default();
        chunks.set_bodies(Bodies::default().with_solar(Some(test_system())));
        let mut world_map = ServerWorldMap {
            saved: dir.map(std::path::Path::to_path_buf),
            chunks,
            ..Default::default()
        };
        let solar = world_map.chunks.solar().unwrap().clone();
        let (lowest, highest) = solar.station_radii();
        let at = solar.centre + Vec3::X * (lowest + highest) / 2.0;
        let station = found_station(&mut world_map, "Halo", OrbitKind::Low, at).unwrap();
        (world_map, station.id, alcove_cell(station.alcove))
    }

    fn set(world_map: &mut ServerWorldMap, at: IVec3, id: BlockId) {
        let chunk = global_block_to_chunk_pos(&at);
        if world_map.chunks.chunk(chunk).is_none() {
            world_map.chunks.insert_chunk(chunk, Chunk::new());
        }
        world_map
            .chunks
            .set_block(at, BlockData::new(id, BlockDirection::Front));
    }

    /// The picture each player was sent, by station.
    fn sent_pictures(sent: &[(PlayerId, ServerToClientMessage)]) -> Vec<(PlayerId, u32, Picture)> {
        sent.iter()
            .filter_map(|(player, message)| match message {
                ServerToClientMessage::StationPicture { id, picture } => {
                    Some((*player, *id, picture.clone()))
                }
                _ => None,
            })
            .collect()
    }

    /// The bug caught: a picture with nothing where the station's blocks are, or something where
    /// they are not, or one never sent to a player who joins.
    #[test]
    fn a_joining_player_is_sent_the_picture_of_where_the_blocks_of_a_station_are() {
        let (mut world_map, id, middle) = world_with_a_station(None);
        set(&mut world_map, middle, BlockId::Stone);
        set(
            &mut world_map,
            middle + IVec3::new(100, 0, 0),
            BlockId::Glass,
        );
        world_map.chunks.take_changed_blocks();
        let mut pictures = StationPictures::default();
        assert!(
            pictures.tick(&world_map, &[]).is_empty(),
            "no one to send it to"
        );
        let sent = sent_pictures(&pictures.tick(&world_map, &[1]));
        let [(1, sent_id, picture)] = &sent[..] else {
            panic!("{sent:?}");
        };
        assert_eq!(*sent_id, id);
        let alcove = world_map.stations.list()[0].alcove;
        let cells: HashMap<IVec3, BlockId> = picture.cells().collect();
        let cell = |at: IVec3| cell_of(alcove, at).unwrap();
        assert_eq!(cells.get(&cell(middle)), Some(&BlockId::Stone));
        assert_eq!(
            cells.get(&cell(middle + IVec3::new(100, 0, 0))),
            Some(&BlockId::Glass)
        );
        assert!(!cells.contains_key(&cell(middle + IVec3::new(50, 0, 0))));
        assert_eq!(cells.len(), 2);
        assert!(pictures.tick(&world_map, &[1]).is_empty(), "sent once");
        let later = sent_pictures(&pictures.tick(&world_map, &[1, 2]));
        assert_eq!(later.len(), 1, "to who joins after");
        assert_eq!(later[0].0, 2);
    }

    /// The bug caught: a station built on whose picture never changes, or that is made again at
    /// every block placed.
    #[test]
    fn a_change_in_the_alcove_leads_to_a_new_picture_after_a_while() {
        let (mut world_map, _, middle) = world_with_a_station(None);
        set(&mut world_map, middle, BlockId::Stone);
        world_map.chunks.take_changed_blocks();
        let mut pictures = StationPictures::default();
        let first = sent_pictures(&pictures.tick(&world_map, &[1]));
        assert_eq!(first[0].2.cells().count(), 1);
        // built on, then left alone: a tick of the world each time
        let far = middle + IVec3::new(0, 64, 0);
        set(&mut world_map, far, BlockId::OakPlanks);
        // out of every station: none of its business
        set(&mut world_map, IVec3::new(5, 80, 5), BlockId::Stone);
        let mut ticks = 0;
        let new = loop {
            let sent = pictures.tick(&world_map, &[1]);
            world_map.chunks.take_changed_blocks();
            ticks += 1;
            if !sent.is_empty() {
                break sent_pictures(&sent);
            }
            assert!(ticks <= REMADE_AFTER, "never made again");
        };
        assert!(ticks > 1, "made again at once");
        let alcove = world_map.stations.list()[0].alcove;
        let cells: HashMap<IVec3, BlockId> = new[0].2.cells().collect();
        assert_eq!(
            cells.get(&cell_of(alcove, far).unwrap()),
            Some(&BlockId::OakPlanks)
        );
        assert_eq!(cells.len(), 2);
        for _ in 0..2 * REMADE_AFTER {
            assert!(
                pictures.tick(&world_map, &[1]).is_empty(),
                "nothing changed"
            );
        }
    }

    /// The bug caught: a station founded from an orbital core pictured empty, or where its
    /// blocks were before the founding moved them into its alcove.
    #[test]
    fn a_station_founded_from_a_core_is_pictured_with_the_blocks_it_took() {
        let mut chunks = ChunkMap::default();
        chunks.set_bodies(Bodies::default().with_solar(Some(test_system())));
        let mut world_map = ServerWorldMap {
            chunks,
            ..Default::default()
        };
        let solar = world_map.chunks.solar().unwrap().clone();
        let (lowest, highest) = solar.station_radii();
        let core = (solar.centre + Vec3::X * (lowest + highest) / 2.0)
            .floor()
            .as_ivec3();
        // a beam and a mast joined to the core, across several cells and chunks
        let beam = (0..24).map(|step| (core + IVec3::X * step, BlockId::Stone));
        let mast = (1..12).map(|step| (core + IVec3::Y * step, BlockId::Glass));
        let built: Vec<(IVec3, BlockId)> = beam.chain(mast).collect();
        for (at, block) in &built {
            set(&mut world_map, *at, *block);
        }
        let station =
            crate::stations::found(&mut world_map, None, None, ("Halo", OrbitKind::Low), core)
                .unwrap();
        let mut pictures = StationPictures::default();
        let sent = sent_pictures(&pictures.tick(&world_map, &[1]));
        world_map.chunks.take_changed_blocks();
        let [(1, id, picture)] = &sent[..] else {
            panic!("{sent:?}");
        };
        assert_eq!(*id, station.id);
        let shift = alcove_cell(station.alcove) - core;
        let cells: HashMap<IVec3, BlockId> = picture.cells().collect();
        let built_cells: HashSet<IVec3> = built
            .iter()
            .map(|(at, _)| cell_of(station.alcove, *at + shift).expect("in the cube"))
            .collect();
        assert_eq!(cells.keys().copied().collect::<HashSet<_>>(), built_cells);
    }

    /// The bug caught: the blocks of a station whose chunks are not loaded, missing from its
    /// picture when the world opens again.
    #[test]
    fn a_picture_is_made_from_the_saved_chunks_of_a_station_too() {
        let dir = tempfile::tempdir().unwrap();
        let (mut world_map, _, middle) = world_with_a_station(Some(dir.path()));
        set(&mut world_map, middle, BlockId::Stone);
        let pos = global_block_to_chunk_pos(&middle);
        let chunk = world_map.chunks.chunk(pos).unwrap().clone();
        let chunks_dir = dir.path().join(CHUNKS_DIR);
        std::fs::create_dir_all(&chunks_dir).unwrap();
        let saved = world_map.numbers.blocks.write(&chunk);
        crate::world::chunk_files::write_chunk_in_region(&chunks_dir, pos, &saved).unwrap();
        world_map.chunks.remove_chunk(pos);
        world_map.chunks.take_changed_blocks();
        let mut pictures = StationPictures::default();
        let sent = sent_pictures(&pictures.tick(&world_map, &[1]));
        let alcove = world_map.stations.list()[0].alcove;
        let cells: Vec<(IVec3, BlockId)> = sent[0].2.cells().collect();
        assert_eq!(cells, [(cell_of(alcove, middle).unwrap(), BlockId::Stone)]);
    }
}
