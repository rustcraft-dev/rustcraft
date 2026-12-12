//! What goes on across the edges of the sheets of a round world (`shared::world::globe`) is what
//! goes on in the middle of one.

use std::collections::HashSet;

use bevy::math::{IVec2, IVec3, Vec3, Vec3Swizzles};
use shared::players::Player;
use shared::world::{
    BlockData, BlockDirection, BlockId, Chunk, ChunkMap, ChunkReach, MobKind, ServerMob, Sheets,
};
use shared::CHUNK_SIZE;

use super::broadcast_world::{active_chunks, world_messages_around};
use super::data::{SentChunks, ServerWorldMap};

/// A small round world: its first sheet goes from -64 to 63 along x and z.
pub(crate) const SHEETS: Sheets = Sheets {
    side: 128,
    pitch: 384,
    middle: IVec2::ZERO,
    sea: 63,
    bottom: -64,
    top: 1000,
    corner: 4.0,
};

/// The height of the ground of `round_land`: its first cell of air.
pub(crate) const GROUND: i32 = 65;

/// The land of `SHEETS`, all of it loaded, flat, of stone under `GROUND`.
pub(crate) fn round_land() -> ChunkMap {
    let mut chunks = ChunkMap::default();
    chunks.set_earth(Some(SHEETS));
    let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
    for face in 0..6 {
        let low = (SHEETS.centre(face) - SHEETS.half()) / CHUNK_SIZE;
        let wide = SHEETS.side / CHUNK_SIZE;
        for x in low.x..low.x + wide {
            for z in low.y..low.y + wide {
                for y in 2..8 {
                    chunks.insert_chunk(IVec3::new(x, y, z), Chunk::default());
                }
                for cell in 0..CHUNK_SIZE * CHUNK_SIZE {
                    let at = IVec3::new(cell % CHUNK_SIZE, 0, cell / CHUNK_SIZE);
                    let corner = IVec3::new(x, 0, z) * CHUNK_SIZE;
                    chunks.set_block(corner + at + IVec3::Y * (GROUND - 1), stone);
                }
            }
        }
    }
    chunks.take_changed_blocks();
    chunks
}

/// Past each edge of the first sheet, away from its corners: a cell of the ground just within,
/// and the way out.
pub(crate) fn edges() -> [(IVec3, IVec3); 4] {
    [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z].map(|out| {
        let along = IVec3::new(out.z, 0, out.x) * 9;
        let half = SHEETS.half();
        // the cells go from -half to half - 1
        let last = out * half - out.max(IVec3::ZERO);
        (last + along + IVec3::Y * GROUND, out)
    })
}

/// The middle of the bottom of `cell`.
pub(crate) fn foot(cell: IVec3) -> Vec3 {
    cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5)
}

fn player_at(id: u64, position: Vec3) -> Player {
    Player::new(id, format!("Player{id}"), position, Default::default())
}

#[test]
fn a_client_by_an_edge_is_sent_the_chunks_over_it_once_each() {
    let chunks = round_land();
    let span = SHEETS.side / CHUNK_SIZE;
    for (cell, out) in edges() {
        for distance in [2, 5, 3 * span] {
            let player = player_at(1, foot(cell));
            let asked: Vec<IVec3> = active_chunks([(&1, &player)], |_| distance, &chunks).collect();
            let unique: HashSet<IVec3> = asked.iter().copied().collect();
            assert_eq!(unique.len(), asked.len(), "asked for twice");
            let in_heights = |chunk: &&IVec3| chunk.y * CHUNK_SIZE >= SHEETS.bottom;
            for chunk in asked.iter().filter(in_heights) {
                let middle = (chunk.as_vec3() + 0.5) * CHUNK_SIZE as f32;
                assert_eq!(
                    SHEETS.seam(middle.x, middle.z),
                    None,
                    "{chunk}: in no sheet"
                );
            }
            let reach = ChunkReach::of_player(&player, distance, &chunks);
            let mut sent = SentChunks::default();
            let mut received = HashSet::new();
            for _ in 0..1000 {
                let (unloads, _, new) = world_messages_around(&chunks, &[], &reach, &mut sent);
                assert!(unloads.is_empty());
                if new.is_empty() {
                    break;
                }
                for chunk in new.into_keys() {
                    assert!(received.insert(chunk), "{chunk} sent twice");
                }
            }
            let next = chunks
                .place_of(cell + out)
                .div_euclid(IVec3::splat(CHUNK_SIZE));
            assert!(received.contains(&next));
            let held: HashSet<IVec3> = chunks
                .chunk_positions()
                .filter(|chunk| unique.contains(chunk))
                .collect();
            assert_eq!(received, held);
            // over the edge, the chunks around are the same ones, far from a corner: none is
            // taken back
            let over = player_at(1, chunks.globes().point(foot(cell + out)));
            if distance < span / 2 {
                let reach = ChunkReach::of_player(&over, distance, &chunks);
                let (unloads, _, _) = world_messages_around(&chunks, &[], &reach, &mut sent);
                assert_eq!(unloads, Vec::new());
            }
        }
    }
}

#[test]
fn the_server_keeps_the_chunks_over_an_edge_of_its_players() {
    for (cell, out) in edges() {
        let mut map = ServerWorldMap {
            chunks: round_land(),
            ..Default::default()
        };
        map.players.insert(1, player_at(1, foot(cell)));
        super::unload::unload_far_chunks(&mut map);
        assert!(map
            .chunks
            .is_chunk_loaded((cell + out * 30).div_euclid(IVec3::splat(CHUNK_SIZE))));
        let far = IVec3::Y * GROUND - out * SHEETS.half();
        assert!(!map
            .chunks
            .is_chunk_loaded(far.div_euclid(IVec3::splat(CHUNK_SIZE))));
    }
}

#[test]
fn a_client_is_told_of_the_mobs_over_an_edge_and_they_are_awake() {
    let chunks = round_land();
    for (cell, out) in edges() {
        let at = chunks.globes().point(foot(cell + out * 20));
        let mobs = [(7, ServerMob::new(MobKind::Sheep, at))]
            .into_iter()
            .collect();
        let mut map = ServerWorldMap {
            chunks: chunks.clone(),
            mobs,
            ..Default::default()
        };
        map.players.insert(1, player_at(1, foot(cell)));
        map.render_distances.set(1, 4, 64);
        let distance = map.render_distances.get(1);
        let reach = ChunkReach::of_player(&map.players[&1], distance, &map.chunks);
        assert_eq!(super::broadcast_world::mobs_in_view(&reach, &map.mobs), [7]);
        crate::mob::sleep::wake(&mut map, true);
        assert_eq!(map.awake_mobs.count(&map.mobs), 1);
        assert!(at.xz().abs().max_element() > 100.0, "on another sheet");
    }
}
