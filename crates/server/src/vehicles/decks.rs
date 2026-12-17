//! The deck cranes and the stern ramps of the big ships on the server
//! (`docs/rfcs/ship-modules.md`, Big ships), the trawls and the lifeboats (Trades of the sea), and
//! the hatches, searchlights and diving bells (Under the sea): what a player's use of one does
//! (`shared::vehicles::crane`, `shared::vehicles::ramp`, `shared::vehicles::trawl`,
//! `shared::vehicles::lifeboat`, `shared::vehicles::submarine`, `shared::vehicles::bell`), what the
//! player is told of it over its hotbar, the cranes set free at the end of their lifts, and the
//! trawls fishing.

use std::collections::HashMap;

use bevy::math::IVec3;
use bevy::prelude::*;
use bevy_renet::RenetServer;
use shared::messages::{LangText, ServerToClientMessage};
use shared::vehicles::bell::{self, BellRefusal};
use shared::vehicles::crane::{self, CraneRefusal};
use shared::vehicles::lifeboat::{self, LifeboatRefusal};
use shared::vehicles::ramp::{self, RampRefusal};
use shared::vehicles::submarine::{self, HatchRefusal};
use shared::vehicles::trawl::{self, TrawlRefusal, Trawls};
use shared::vehicles::{ShipUse, VehicleId};
use shared::world::{BlockId, ChunkMap};

use crate::network::extensions::SendGameMessageExtension;
use crate::world::data::ServerWorldMap;

/// Works the crane, the ramp, the trawl, the lifeboat, the hatch, the searchlight or the bell
/// `used`: what its player is told of it, if anything.
pub fn work(chunks: &mut ChunkMap, used: &ShipUse) -> Option<LangText> {
    let core = chunks.vehicles().get(used.vehicle)?.block(used.core)?.id;
    let key = match core {
        BlockId::DeckCrane => match crane::lift(chunks, used.vehicle, used.core, used.unload) {
            Ok(moved) => {
                let key = if used.unload {
                    "crane.unloaded"
                } else {
                    "crane.loaded"
                };
                return Some(LangText {
                    key: key.to_string(),
                    args: vec![moved.to_string()],
                });
            }
            Err(CraneRefusal::Busy) => "crane.busy",
            Err(CraneRefusal::Broken) => "crane.broken",
            Err(CraneRefusal::NoneAshore) => "crane.none_ashore",
            Err(CraneRefusal::NoneAboard) => "crane.none_aboard",
            Err(CraneRefusal::Nothing) => "crane.nothing",
            Err(CraneRefusal::Gone) => return None,
        },
        BlockId::SternRamp => match ramp::swing(chunks, used.vehicle, used.core) {
            Ok(_) | Err(RampRefusal::Gone) => return None,
            Err(RampRefusal::InTheWay) => "ramp.in_the_way",
            Err(RampRefusal::Broken) => "ramp.broken",
        },
        BlockId::TrawlWinch => {
            let vehicle = chunks.vehicles_mut().get_mut(used.vehicle)?;
            match trawl::toggle(vehicle, used.core) {
                Ok(true) => "trawl.set",
                Ok(false) => "trawl.hauled",
                Err(TrawlRefusal::Broken) => "trawl.broken",
                Err(TrawlRefusal::Gone) => return None,
            }
        }
        BlockId::Lifeboat => {
            let launched = chunks
                .vehicles()
                .get(used.vehicle)?
                .block(used.core)
                .is_some_and(lifeboat::is_launched);
            let done = if launched {
                lifeboat::hoist(chunks, used.vehicle, used.core).map(|_| "lifeboat.hoisted")
            } else {
                let launch = super::command::new_id(chunks);
                lifeboat::lower(chunks, used.vehicle, used.core, launch)
                    .map(|()| "lifeboat.lowered")
            };
            match done {
                Ok(key) => key,
                Err(LifeboatRefusal::Broken) => "lifeboat.broken",
                Err(LifeboatRefusal::NoWater) => "lifeboat.no_water",
                Err(LifeboatRefusal::TooMany) => "lifeboat.too_many",
                Err(LifeboatRefusal::NoLaunch) => "lifeboat.no_launch",
                Err(LifeboatRefusal::Gone) => return None,
            }
        }
        BlockId::ConningTower => match submarine::swing_hatch(chunks, used.vehicle, used.core) {
            Ok(true) => "hatch.opened",
            Ok(false) => "hatch.shut",
            Err(HatchRefusal::UnderWater) => "hatch.under_water",
            Err(HatchRefusal::Broken) => "hatch.broken",
            Err(HatchRefusal::Gone) => return None,
        },
        BlockId::Searchlight => match submarine::switch_lamp(chunks, used.vehicle, used.core)? {
            true => "searchlight.on",
            false => "searchlight.off",
        },
        BlockId::DivingBell => match bell::swing(chunks, used.vehicle, used.core) {
            Ok(depth) if depth > 0 => {
                return Some(LangText {
                    key: "bell.lowered".to_string(),
                    args: vec![depth.to_string()],
                })
            }
            Ok(_) => "bell.raised",
            Err(BellRefusal::NoWater) => "bell.no_water",
            Err(BellRefusal::InTheWay) => "bell.in_the_way",
            Err(BellRefusal::Broken) => "bell.broken",
            Err(BellRefusal::Gone) => return None,
        },
        _ => return None,
    };
    Some(LangText {
        key: key.to_string(),
        args: Vec::new(),
    })
}

/// The cranes at work, each by its vehicle and its core, and the world ticks left of its lift.
#[derive(Default)]
pub struct Lifts {
    at_work: Vec<(VehicleId, IVec3, u32)>,
    /// The revision of each vehicle's blocks when it was last looked at for cranes at work.
    seen: HashMap<VehicleId, u64>,
}

impl Lifts {
    /// One world tick: the cranes found at work since are timed, from now, and those whose lift
    /// is over set free. A crane saved at work, or that a player set to work, is found by the
    /// change of its vehicle's blocks.
    pub fn step(&mut self, chunks: &mut ChunkMap) {
        let ticks = (crane::LIFT_SECONDS * shared::WORLD_TICKS_PER_SECOND as f32).ceil() as u32;
        for (id, vehicle) in chunks.vehicles().iter() {
            if self.seen.insert(id, vehicle.revision()) == Some(vehicle.revision()) {
                continue;
            }
            let busy = vehicle
                .blocks()
                .filter(|(_, block)| crane::is_busy(block))
                .map(|(cell, _)| cell);
            for cell in busy.collect::<Vec<_>>() {
                if !self.at_work.iter().any(|(v, c, _)| *v == id && *c == cell) {
                    self.at_work.push((id, cell, ticks));
                }
            }
        }
        self.seen.retain(|id, _| chunks.vehicles().contains(*id));
        let mut done = Vec::new();
        self.at_work.retain_mut(|(id, cell, left)| {
            *left = left.saturating_sub(1);
            if *left == 0 {
                done.push((*id, *cell));
            }
            *left > 0
        });
        for (id, cell) in done {
            if let Some(vehicle) = chunks.vehicles_mut().get_mut(id) {
                crane::finish(vehicle, cell);
            }
        }
    }
}

/// At each world tick: tells the players what their cranes, ramps, trawls and lifeboats did,
/// sets the cranes whose lift is over free, and, once a second, lets the trawls fish.
pub fn decks_system(
    mut world_map: ResMut<ServerWorldMap>,
    server: Option<ResMut<RenetServer>>,
    mut lifts: Local<Lifts>,
    mut trawls: Local<Trawls>,
    mut ticks: Local<u64>,
) {
    let notes = std::mem::take(&mut world_map.ship_notes);
    if let Some(mut server) = server {
        for (player, note) in notes {
            server.send_game_message(player, ServerToClientMessage::ModLangActionBar(note));
        }
    }
    lifts.step(&mut world_map.chunks);
    *ticks += 1;
    if ticks.is_multiple_of(shared::WORLD_TICKS_PER_SECOND) {
        trawls.step(&mut world_map.chunks, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec3;
    use shared::vehicles::parts::facing_block;
    use shared::vehicles::{Vehicle, VehiclePose};
    use shared::world::{BlockData, BlockDirection, Container, ItemId, ItemStack};

    /// The bug caught: a crane that stays busy for good after a lift, or one set free before
    /// the client drew its lift.
    #[test]
    fn a_crane_is_set_free_once_its_lift_is_over() {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-32, -16, -32), IVec3::new(31, 15, 31));
        let crane = IVec3::new(0, 1, 1);
        let vehicle = Vehicle::from_blocks(
            [
                (
                    IVec3::ZERO,
                    facing_block(BlockId::GreatHollowHull, IVec3::Z),
                ),
                (crane, facing_block(BlockId::DeckCrane, IVec3::Y)),
                (
                    IVec3::new(1, -1, 1),
                    BlockData::new(BlockId::Chest, BlockDirection::Front),
                ),
            ],
            VehiclePose::at(Vec3::ZERO),
        );
        let id = VehicleId(1);
        chunks.vehicles_mut().insert(id, vehicle);
        let shore = IVec3::new(6, 0, 1);
        chunks.set_block(shore, BlockData::new(BlockId::Chest, BlockDirection::Front));
        let mut contents = Container::default();
        contents.slots[0] = Some(ItemStack {
            item_id: ItemId::Stone,
            item_type: ItemId::Stone.get_default_type(),
            nb: 12,
        });
        chunks.insert_container(shore, contents);
        let used = ShipUse {
            vehicle: id,
            core: crane,
            unload: false,
        };
        let note = work(&mut chunks, &used).expect("the player is told");
        assert_eq!(note.key, "crane.loaded");
        let busy = |chunks: &ChunkMap| {
            crane::is_busy(chunks.vehicles().get(id).unwrap().block(crane).unwrap())
        };
        let mut lifts = Lifts::default();
        let ticks = (crane::LIFT_SECONDS * shared::WORLD_TICKS_PER_SECOND as f32) as u32;
        for _ in 0..ticks / 2 {
            lifts.step(&mut chunks);
        }
        assert!(busy(&chunks), "still lifting half-way");
        for _ in 0..ticks {
            lifts.step(&mut chunks);
        }
        assert!(!busy(&chunks), "free once the lift is over");
    }
}
