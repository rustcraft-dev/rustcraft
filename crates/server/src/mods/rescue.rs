//! What a server of the official network does once the mod of its game or of its lobby was
//! disabled (a call trapped), and nothing runs its round, its commands or its portals any more.
//! A game instance tells the hub its round ends, so that the queue sends it no one, and sends
//! its players to a lobby. A lobby has nowhere better to send them: its mod starts again.

use bevy::log::info;
use rustcraft_protocol::api::NetworkPhase;
use shared::TICKS_PER_SECOND;

use super::{ModEvent, Mods, NetworkHandle, NetworkInstance, Notice};
use crate::world::data::ServerWorldMap;

/// How often a lobby is asked for the players still on a game whose mod is disabled: those the
/// hub had no lobby for, and those who came since.
const LOBBY_EVERY: u64 = 10 * TICKS_PER_SECOND;
/// The times the mod of a lobby starts again in [`RESTARTS_WITHIN`] at most: one that traps
/// again and again does not load at each tick.
const RESTARTS: usize = 3;
const RESTARTS_WITHIN: u64 = 10 * 60 * TICKS_PER_SECOND;

/// Where the rescue of a server of the network is.
#[derive(Default)]
pub(super) struct Rescue {
    /// The tick a lobby is next asked at for the players of a game whose mod is disabled; none
    /// while its mod runs.
    ask_at: Option<u64>,
    /// The ticks the mod of the lobby last started again at.
    restarts: Vec<u64>,
}

impl Mods {
    /// Looks after the players of a server of the network whose own pack is disabled. Each tick.
    pub fn rescue(&mut self, world_map: &mut ServerWorldMap) {
        let Some(hub) = self.hub.clone() else {
            return;
        };
        let disabled = self
            .network
            .iter()
            .find(|(name, _)| self.is_disabled(name))
            .map(|(name, _)| name.clone());
        let Some(pack) = disabled else {
            self.rescue.ask_at = None;
            return;
        };
        match hub.instance() {
            NetworkInstance::Game(_) => self.empty_game(&hub, &pack, world_map),
            NetworkInstance::Lobby => self.restart_lobby(&pack, world_map),
        }
    }

    /// Tells the hub the round of this game ends, once, and asks a lobby for each of its players.
    fn empty_game(&mut self, hub: &NetworkHandle, pack: &str, world_map: &ServerWorldMap) {
        let people = || {
            (world_map.players.keys())
                .copied()
                .filter(|&player| !crate::bots::is_bot(player))
        };
        match self.rescue.ask_at {
            Some(at) if self.now < at => return,
            Some(_) => {}
            None => {
                let players = u32::try_from(people().count()).unwrap_or(u32::MAX);
                if let Err(err) = hub.set_phase(NetworkPhase::Ending, players, None) {
                    self.notices.push(Notice::operators(format!(
                        "Mod {pack} disabled, and the hub not told: {err}"
                    )));
                }
            }
        }
        self.rescue.ask_at = Some(self.now + LOBBY_EVERY);
        for player in people() {
            if let Some(&account) = world_map.accounts.get(&player) {
                // refused while a place is already asked for the player: its answer sends it
                let _ = hub.place(pack, player, account, None);
            }
        }
    }

    /// Starts the mod `pack` of this lobby again, from its `init`, unless it did
    /// [`RESTARTS`] times lately. The bots and the mobs of the instance before go: the new one,
    /// which does not know them, brings its own, and gets the players as they came.
    fn restart_lobby(&mut self, pack: &str, world_map: &mut ServerWorldMap) {
        let now = self.now;
        let restarts = &mut self.rescue.restarts;
        restarts.retain(|&at| at + RESTARTS_WITHIN > now);
        if restarts.len() >= RESTARTS {
            return;
        }
        restarts.push(now);
        let Some((_, dir)) = self.network.iter().find(|(name, _)| name == pack).cloned() else {
            return;
        };
        for bot in world_map.bots.ids() {
            crate::bots::remove(world_map, bot);
        }
        // a lobby spawns no mob of its own (`mob_spawning` off, a void world): all are its mod's
        let mobs: Vec<_> = world_map.mobs.keys().copied().collect();
        for mob in mobs {
            world_map.mobs.remove(&mob);
            world_map.changed_mobs.remove(&mob);
        }
        match self.reload_pack(pack, &dir, world_map, true) {
            Ok(_) => {
                info!("Mod {pack} started again");
                self.mark_events(&mut world_map.mod_events);
                let people: Vec<_> = world_map.players.keys().copied().collect();
                for player in people {
                    world_map.mod_events.push(ModEvent::Joined(player));
                }
            }
            Err(reason) => self.notices.push(Notice::operators(format!(
                "Mod {pack} not started again: {reason}"
            ))),
        }
    }
}
