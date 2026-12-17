//! The harbour offices on the server (`shared::world::harbour`, `docs/rfcs/ship-modules.md`,
//! Trades of the sea): once a second, each office of the register pays for the crates delivered
//! to it and puts out the contracts of the day, and the players near one that paid are told.

use bevy::prelude::*;
use bevy_renet::RenetServer;
use shared::messages::{LangText, ServerToClientMessage};
use shared::world::trade::market_day;

use crate::init::ServerTime;
use crate::network::extensions::SendGameMessageExtension;
use crate::world::data::ServerWorldMap;

/// How near an office a player is told what it paid, in blocks.
const TOLD_WITHIN: f32 = 12.0;

/// Once a second: the offices pay for their crates and put out their contracts.
pub fn harbours_system(
    mut world_map: ResMut<ServerWorldMap>,
    time: Res<ServerTime>,
    server: Option<ResMut<RenetServer>>,
    mut ticks: Local<u64>,
) {
    *ticks += 1;
    if !ticks.is_multiple_of(shared::WORLD_TICKS_PER_SECOND) || world_map.harbours.is_empty() {
        return;
    }
    let world_map = world_map.as_mut();
    let paid = world_map
        .harbours
        .step(&mut world_map.chunks, market_day(time.0));
    let Some(mut server) = server else {
        return;
    };
    for (at, delivery) in paid {
        let centre = at.as_vec3() + 0.5;
        let near = world_map
            .players
            .iter()
            .filter(|(_, player)| player.position.distance(centre) <= TOLD_WITHIN);
        for (id, _) in near {
            let note = LangText {
                key: "harbour.paid".to_string(),
                args: vec![delivery.crates.to_string(), delivery.coins.to_string()],
            };
            server.send_game_message(*id, ServerToClientMessage::ModLangActionBar(note));
        }
    }
}
