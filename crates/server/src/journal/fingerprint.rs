//! What a world amounts to at a tick, in a few numbers: two runs whose fingerprints are the same
//! at every second played the same game, and the first that differ say what parted first.

use bevy::math::{IVec3, Vec3};
use serde::{Deserialize, Serialize};
use shared::stable_hash;
use shared::world::world_position_to_chunk_position;

use crate::world::data::ServerWorldMap;

/// The chunks around each player whose blocks are in the fingerprint, each way: what the player
/// builds and breaks. A chunk keeps its hash until it changes, so they cost a look-up each.
const REACH: i32 = 2;
/// How far from a player a mob is in the fingerprint, in blocks along each axis: a world holds
/// tens of thousands, most of them asleep far from everyone.
const MOBS_REACH: f32 = 96.0;

/// A hash of each part of a world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    pub players: u64,
    pub mobs: u64,
    pub items: u64,
    pub blocks: u64,
}

impl Fingerprint {
    pub fn of(map: &ServerWorldMap) -> Self {
        let players = map.players.values().map(|player| {
            let mut slots: Vec<_> = player.inventory.inner.iter().collect();
            slots.sort_by_key(|(slot, _)| **slot);
            told(format!(
                "{} {:?} {:?} {:?} {} {} {:?} {:?} {slots:?}",
                player.id,
                player.position,
                player.velocity,
                player.camera_transform.rotation,
                player.health,
                player.food,
                player.game_mode,
                player.on_ground,
            ))
        });
        let near = |at: Vec3| {
            let mut players = map.players.values();
            players.any(|player| (player.position - at).abs().max_element() <= MOBS_REACH)
        };
        let seen = map.mobs.iter().filter(|(_, mob)| near(mob.position));
        let mobs = seen.map(|(id, mob)| {
            told(format!(
                "{id} {:?} {:?} {:?} {:?} {:?} {}",
                mob.kind, mob.position, mob.rotation, mob.velocity, mob.action, mob.damage,
            ))
        });
        let items = map.dropped_items.to_saved();
        let items = items.iter().map(|item| told(format!("{item:?}")));
        let mut near: Vec<IVec3> = (map.players.values())
            .flat_map(|player| {
                let at = world_position_to_chunk_position(player.position);
                cube(REACH).map(move |offset| at + offset)
            })
            .collect();
        near.sort_unstable_by_key(|chunk| chunk.to_array());
        near.dedup();
        let blocks = near.into_iter().filter_map(|at| {
            let chunk = map.chunks.chunk(at)?;
            Some(told(format!("{at} {}", chunk.content_hash())))
        });
        Self {
            players: whatever_the_order(players),
            mobs: whatever_the_order(mobs.chain([map.mobs.len() as u64])),
            items: whatever_the_order(items),
            blocks: whatever_the_order(blocks),
        }
    }

    /// The parts that are not those of `other`, by name.
    pub fn parted_from(&self, other: &Self) -> Vec<&'static str> {
        [
            ("players", self.players != other.players),
            ("mobs", self.mobs != other.mobs),
            ("items", self.items != other.items),
            ("blocks", self.blocks != other.blocks),
        ]
        .into_iter()
        .filter_map(|(part, parted)| parted.then_some(part))
        .collect()
    }
}

fn cube(reach: i32) -> impl Iterator<Item = IVec3> {
    let side = -reach..=reach;
    side.clone().flat_map(move |x| {
        let side = side.clone();
        (side.clone()).flat_map(move |y| side.clone().map(move |z| IVec3::new(x, y, z)))
    })
}

fn told(of: String) -> u64 {
    stable_hash(of.as_bytes())
}

/// One hash of `parts`, the same in whatever order the maps of the world hand them out.
fn whatever_the_order(parts: impl Iterator<Item = u64>) -> u64 {
    let mut parts: Vec<u64> = parts.collect();
    parts.sort_unstable();
    let bytes: Vec<u8> = parts.iter().flat_map(|part| part.to_le_bytes()).collect();
    stable_hash(&bytes)
}
