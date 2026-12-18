//! The gravity generator (`docs/rfcs/orbital-stations.md`, 9, L5): a powered block, of a pack
//! (`Behaviour::GravityGenerator`), that gives the sealed room it faces the weight of the world,
//! always toward -Y of the map, as far as it is fed. It asks its rate for each cell of that room
//! (`demand`); short of power, the weight falls in proportion; unfed, in a room open to the void
//! or past the most cells a room holds there (`rooms::room_limit`), none.
//!
//! The rule is the same on the server and on a client, so that a client predicts the weight its
//! server gives:
//!
//! - how fed a generator is, the server's power step writes in the bits `FED` of its block's
//!   `level` (`fed_level`), which reach the clients with the block; its weight is read from there
//!   alone (`weight_of`);
//! - its room is filled from the cell it faces (`rooms::generator_cell`) by `rooms::Filling`, and
//!   kept until a block of the room or of its walls changes whether it seals
//!   (`GravityRooms`): the server fills a budget of cells a tick, a client all at once;
//! - the pull (`crystals::select_pull`): a lit crystal near wins; else the generator's, wherever
//!   it is heavier than the pull of the place (in a station, the world weighs nothing).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::math::{IVec3, Vec3};

use super::power::PowerCell;
use super::rooms::{generator_cell, seals, Fill, Filling};
use super::{global_block_to_chunk_pos, BlockData, BlockId, ChunkMap};
use crate::content::Behaviour;

/// The bits of a generator's `level` that say how fed it is: from 0 (unfed) to `FED` (fed
/// whole), its weight in `FED`ths of the world's.
pub const FED: u8 = 7;

/// The cells a server fills a tick for the rooms of the generators, all of them together: a room
/// of `rooms::MAX_STATION_ROOM` cells takes a few ticks.
pub const CELLS_PER_TICK: usize = 8192;

/// Whether `id` is a gravity generator.
pub fn is_gravity_generator(id: BlockId) -> bool {
    id.behaviour() == Behaviour::GravityGenerator
}

/// What a generator of `rate` (its `power_props().rate`, per cell) asks a tick for a sealed room
/// of `cells` cells.
pub fn demand(rate: u64, cells: usize) -> u64 {
    rate.saturating_mul(cells as u64)
}

/// How fed a generator is that got `got` of the `want` it asked: `FED` whole, 0 for nothing,
/// rounded down between, so that a generator is fed whole only when it got all it asked.
pub fn fed_level(got: u64, want: u64) -> u8 {
    if want == 0 || got == 0 {
        return 0;
    }
    let share = u128::from(got.min(want)) * u128::from(FED) / u128::from(want);
    share as u8
}

/// The weight a generator `block` gives its room: the share of the world's its `level` says
/// (`FED`). Plain arithmetic, alike on every machine.
pub fn weight_of(block: &BlockData) -> f32 {
    f32::from(block.level & FED) / f32::from(FED)
}

/// The cells of the sealed room a generator's `cell` noted (`keep_room`), for its demand: 0
/// when it has none.
pub fn room_cells(cell: &PowerCell) -> usize {
    cell.work as usize
}

/// Notes in a generator's `cell` the cells of its sealed room, 0 for none. The cell is saved:
/// after a restart, the generator asks for its room before the room is found again.
pub fn keep_room(cell: &mut PowerCell, cells: usize) {
    cell.work = cells as u64;
}

/// The six steps to the faces of a cell.
const SIDES: [IVec3; 6] = [
    IVec3::NEG_Y,
    IVec3::Y,
    IVec3::NEG_Z,
    IVec3::Z,
    IVec3::NEG_X,
    IVec3::X,
];

/// The room of a generator, as far as it is known.
#[derive(Debug, Clone, Default)]
struct Room {
    cells: HashSet<IVec3>,
    /// Shut in, and within the most cells a room holds there.
    sealed: bool,
}

/// A generator and its room.
#[derive(Debug, Clone, Default)]
struct Generator {
    /// Its room, as last found: kept while it is filled again, so that a room being filled is
    /// "not known yet", never open.
    room: Option<Room>,
    /// The fill of its room under way.
    filling: Option<Filling>,
    /// The chunk not loaded its last fill went into: it is filled again once that chunk loads.
    waiting: Option<IVec3>,
    /// Its weight, as its block said last.
    weight: f32,
}

impl Generator {
    /// Starts filling its room again from `pos`, the generator's place: from the cell it faces,
    /// or none when it is walled in.
    fn refill(&mut self, chunks: &ChunkMap, pos: IVec3) {
        self.waiting = None;
        match generator_cell(chunks, pos) {
            Some(cell) => self.filling = Some(Filling::new(chunks, cell)),
            None => {
                self.filling = None;
                self.room = Some(Room::default());
            }
        }
    }

    /// Whether a change at `pos`, of a block that seals now or not (`sealing`), may change the
    /// room of the generator at `at`.
    fn touched_by(&self, chunks: &ChunkMap, at: IVec3, pos: IVec3, sealing: bool) -> bool {
        let beside = |cell: IVec3| SIDES.iter().any(|&s| chunks.place_of(cell + s) == pos);
        if beside(at) && !sealing {
            // a side of it opened: the cell it faces may be another now
            return true;
        }
        let near = |holds: &dyn Fn(IVec3) -> bool| {
            if holds(pos) {
                sealing
            } else {
                !sealing && SIDES.iter().any(|&s| holds(chunks.place_of(pos + s)))
            }
        };
        let in_room = |cell: IVec3| self.room.as_ref().is_some_and(|r| r.cells.contains(&cell));
        let in_filling = |cell: IVec3| self.filling.as_ref().is_some_and(|f| f.reached(cell));
        near(&in_room) || near(&in_filling)
    }
}

/// The gravity generators of a map and their rooms, and the weight they give each cell
/// (`weight_at`), which `crystals::select_pull` reads. The server and the clients keep it alike
/// (`ChunkMap::update_gravity_rooms`): every change of a block is told (`notice`), the generators
/// of the chunks loaded are found again now and then (`found`), and the fills go on a budget of
/// cells at a time (`step`).
#[derive(Debug, Clone, Default)]
pub struct GravityRooms {
    /// By place.
    generators: HashMap<IVec3, Generator>,
    /// The weight of each cell of a fed generator's sealed room, the heaviest where two
    /// generators weigh the same room: shared, so that a clone of the map costs nothing.
    weights: Arc<HashMap<IVec3, f32>>,
}

impl GravityRooms {
    /// The weight the generators give at `point`, if a fed one's room holds it.
    pub fn weight_at(&self, point: Vec3) -> Option<f32> {
        if self.weights.is_empty() {
            return None;
        }
        self.weights.get(&point.floor().as_ivec3()).copied()
    }

    /// Whether no generator gives weight anywhere.
    pub fn is_empty(&self) -> bool {
        self.weights.is_empty()
    }

    /// The generators known, in the order of their places.
    pub fn generators(&self) -> Vec<IVec3> {
        let mut places: Vec<IVec3> = self.generators.keys().copied().collect();
        places.sort_by_key(|pos| pos.to_array());
        places
    }

    /// The cells of the sealed room of the generator at `pos`, as last found: `None` when it has
    /// none or none is known yet.
    pub fn sealed_cells(&self, pos: IVec3) -> Option<usize> {
        let room = self.generators.get(&pos)?.room.as_ref()?;
        room.sealed.then_some(room.cells.len())
    }

    /// Whether the room of the generator at `pos` is being filled.
    pub fn filling(&self, pos: IVec3) -> bool {
        self.generators
            .get(&pos)
            .is_some_and(|generator| generator.filling.is_some())
    }

    /// Takes in the blocks changed at `changed`: a generator placed or taken away, a room cut,
    /// opened or joined to another, which is filled again.
    pub fn notice(&mut self, chunks: &ChunkMap, changed: impl IntoIterator<Item = IVec3>) {
        for pos in changed {
            let pos = chunks.place_of(pos);
            let block = chunks.get_block(pos);
            if block.is_some_and(|b| is_gravity_generator(b.id)) {
                self.generators.entry(pos).or_insert_with(|| {
                    let mut generator = Generator::default();
                    generator.refill(chunks, pos);
                    generator
                });
            } else {
                self.generators.remove(&pos);
            }
            let sealing = block.is_some_and(seals);
            for (&at, generator) in &mut self.generators {
                if at != pos && generator.touched_by(chunks, at, pos, sealing) {
                    generator.refill(chunks, at);
                }
            }
        }
    }

    /// Takes in the generators `found` among the blocks of the chunks loaded, as both sides look
    /// for them now and then: those not known yet are filled.
    pub fn found(&mut self, chunks: &ChunkMap, found: impl IntoIterator<Item = IVec3>) {
        for pos in found {
            self.generators.entry(pos).or_insert_with(|| {
                let mut generator = Generator::default();
                generator.refill(chunks, pos);
                generator
            });
        }
    }

    /// Goes on with the fills, `budget` cells at most, in the order of the generators; forgets
    /// the generators no longer there; reads how fed each is; and gives each cell its weight.
    pub fn step(&mut self, chunks: &ChunkMap, mut budget: usize) {
        let mut changed = false;
        self.generators.retain(|&pos, _| {
            let kept = chunks
                .get_block(pos)
                .is_some_and(|block| is_gravity_generator(block.id));
            changed |= !kept;
            kept
        });
        for pos in self.generators() {
            let Some(generator) = self.generators.get_mut(&pos) else {
                continue;
            };
            if generator
                .waiting
                .is_some_and(|chunk| chunks.is_chunk_loaded(chunk))
            {
                generator.refill(chunks, pos);
                changed = true;
            }
            if let Some(filling) = &mut generator.filling {
                if let Some(Fill {
                    cells,
                    sealed,
                    breach,
                }) = filling.step(chunks, &mut budget)
                {
                    generator.filling = None;
                    match breach {
                        // into a chunk not loaded: not known yet, the room before kept
                        Some(at) => generator.waiting = Some(global_block_to_chunk_pos(&at)),
                        None => {
                            generator.room = Some(Room {
                                cells: cells.into_iter().collect(),
                                sealed,
                            });
                            changed = true;
                        }
                    }
                }
            }
            let weight = chunks.get_block(pos).map_or(0.0, weight_of);
            if weight != generator.weight {
                generator.weight = weight;
                changed = true;
            }
        }
        if changed {
            self.weigh();
        }
    }

    /// Gives each cell of a fed generator's sealed room its weight.
    fn weigh(&mut self) {
        let mut weights: HashMap<IVec3, f32> = HashMap::new();
        for generator in self.generators.values() {
            let Some(room) = generator.room.as_ref().filter(|room| room.sealed) else {
                continue;
            };
            if generator.weight <= 0.0 {
                continue;
            }
            for &cell in &room.cells {
                let weight = weights.entry(cell).or_insert(0.0);
                *weight = weight.max(generator.weight);
            }
        }
        self.weights = Arc::new(weights);
    }
}

#[cfg(test)]
mod tests;
