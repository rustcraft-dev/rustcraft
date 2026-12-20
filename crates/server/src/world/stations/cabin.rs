//! The cabins of the threads on the server (`shared::players::cabin`,
//! `docs/rfcs/orbital-stations.md`, 11, L9): a player who takes one at an anchor takes along the
//! players standing by it, who did not ask: their clients are told by the movement state the
//! server sends them, from which they ride on as predicted.

use bevy::math::{IVec3, Vec3};
use bevy::platform::collections::HashMap;
use shared::messages::PlayerId;
use shared::players::cabin::{board, may_board, MAX_RIDERS};
use shared::players::Player;
use shared::world::ChunkMap;

/// How far from the middle of the top of an anchor a player stands to go along, across, in
/// blocks; and how far its feet are under or over that top.
const ALONG_ACROSS: f32 = 2.5;
const ALONG_UNDER: f32 = 1.0;
const ALONG_OVER: f32 = 3.0;

/// Takes the players standing on or by the anchor at `at`, whose cabin `rider` took at `time`,
/// into the other seats of the cabin, the nearest first: who they are.
pub fn board_companions(
    players: &mut HashMap<PlayerId, Player>,
    chunks: &ChunkMap,
    rider: PlayerId,
    at: IVec3,
    time: f64,
) -> Vec<PlayerId> {
    let top = at.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
    let mut near: Vec<(f32, PlayerId)> = players
        .iter()
        .filter(|(id, player)| **id != rider && may_board(player))
        .filter_map(|(id, player)| {
            let feet = player.position - Vec3::Y * (player.height / 2.0);
            let off = feet - top;
            let by = off.x.abs() <= ALONG_ACROSS
                && off.z.abs() <= ALONG_ACROSS
                && (-ALONG_UNDER..=ALONG_OVER).contains(&off.y);
            by.then_some((off.length(), *id))
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut taken = Vec::new();
    for (seat, (_, id)) in (1..MAX_RIDERS).zip(near) {
        let Some(player) = players.get_mut(&id) else {
            continue;
        };
        if board(player, chunks, at, seat, time).is_ok() {
            taken.push(id);
        }
    }
    taken
}

#[cfg(test)]
mod tests;
