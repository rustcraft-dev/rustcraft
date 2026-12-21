//! What the caves carve around a chunk, as the dressing of the caves reads it cell after cell:
//! the masks of the chunks around, kept for the chunks generated next, and how high the caves
//! may open in each column near the surface.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use bevy::prelude::*;
use shared::world::depths::Underground;
use shared::CHUNK_SIZE;

use super::super::{ChunkColumns, CAVE_ROOF, SEA_CAVE_ROOF};
use super::{CaveMask, Caves, UNDER_SURFACE};

/// Gives the columns of a chunk column.
pub(in super::super) type CeilingOf<'a> = dyn Fn(IVec2) -> Arc<ChunkColumns> + 'a;

/// From this height up, in a world whose lowest surface is `lowest`, the caves may be kept from
/// a column, by the water over it or by what grows on it: under it, every cell the noises carve
/// is carved.
fn near_surface(lowest: i32) -> i32 {
    lowest - CAVE_ROOF.max(SEA_CAVE_ROOF).max(4) - UNDER_SURFACE
}

/// How many masks are kept before they are all let go: half a kilobyte each.
const MAX_MASKS: usize = 8192;

/// The masks of the chunks asked for lately: each chunk reads those of all its neighbours.
#[derive(Default)]
pub struct Masks(Mutex<HashMap<IVec3, Arc<CaveMask>>>);

impl Masks {
    /// Kept out of the cells' path (`Region::carved`), which asks it once per chunk.
    #[inline(never)]
    pub(super) fn of(&self, caves: &Caves, chunk: IVec3) -> Arc<CaveMask> {
        let kept = |masks: &HashMap<IVec3, Arc<CaveMask>>| masks.get(&chunk).cloned();
        if let Some(mask) = kept(&self.0.lock().unwrap_or_else(PoisonError::into_inner)) {
            return mask;
        }
        // carved without the lock: another thread may do the same meanwhile
        let mask = Arc::new(caves.carve(chunk * CHUNK_SIZE));
        self.keep(chunk, mask.clone());
        mask
    }

    fn keep(&self, chunk: IVec3, mask: Arc<CaveMask>) {
        let mut masks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if masks.len() >= MAX_MASKS {
            masks.clear();
        }
        masks.insert(chunk, mask);
    }
}

/// How many chunks around its own a region holds the masks of, across and up.
const REACH: IVec3 = IVec3::new(1, 2, 1);
const SPAN: IVec3 = IVec3::new(2 * REACH.x + 1, 2 * REACH.y + 1, 2 * REACH.z + 1);

/// The caves around a chunk.
pub struct Region<'a> {
    caves: &'a Caves,
    underground: Underground,
    kept: &'a Masks,
    ceiling: &'a CeilingOf<'a>,
    /// The lowest chunk of `masks`.
    first: IVec3,
    /// `near_surface` of the world.
    near_surface: i32,
    masks: [Option<Arc<CaveMask>>; (SPAN.x * SPAN.y * SPAN.z) as usize],
    columns: [Option<Box<Ceilings>>; (SPAN.x * SPAN.z) as usize],
}

/// The ceiling of the caves (`Column::cave_ceiling`) and the surface of each column of a chunk
/// column, by `z * CHUNK_SIZE + x`: read cell after cell, out of the large columns.
type Ceilings = [(i32, i32); (CHUNK_SIZE * CHUNK_SIZE) as usize];

impl<'a> Region<'a> {
    pub fn new(
        caves: &'a Caves,
        underground: Underground,
        kept: &'a Masks,
        ceiling: &'a CeilingOf<'a>,
        chunk: IVec3,
        mask: Arc<CaveMask>,
    ) -> Self {
        kept.keep(chunk, mask.clone());
        let mut region = Self {
            caves,
            underground,
            kept,
            ceiling,
            first: chunk - REACH,
            near_surface: near_surface(shared::world::LOWEST_SURFACE),
            masks: [const { None }; (SPAN.x * SPAN.y * SPAN.z) as usize],
            columns: [const { None }; (SPAN.x * SPAN.z) as usize],
        };
        region.masks[Self::index(REACH)] = Some(mask);
        region
    }

    /// The region of a world whose lowest surface is `lowest`
    /// (`TerrainNoises::lowest_surface`).
    pub fn under(self, lowest: i32) -> Self {
        Self {
            near_surface: near_surface(lowest),
            ..self
        }
    }

    fn index(chunk: IVec3) -> usize {
        ((chunk.y * SPAN.z + chunk.z) * SPAN.x + chunk.x) as usize
    }

    fn mask(&mut self, chunk: IVec3) -> &CaveMask {
        let (caves, kept) = (self.caves, self.kept);
        let at = chunk - self.first;
        debug_assert!(at.cmpge(IVec3::ZERO).all() && at.cmplt(SPAN).all(), "{at}");
        let slot = &mut self.masks[Self::index(at)];
        if slot.is_none() {
            *slot = Some(kept.of(caves, chunk));
        }
        slot.as_deref().expect("just filled")
    }

    /// The chunk of `pos` and its place in it, by the axis: the cells' path, which a division of
    /// vectors (`IVec3::div_euclid`, not inlined) slows.
    fn split(pos: IVec3) -> (IVec3, IVec3) {
        let chunk = IVec3::new(
            pos.x.div_euclid(CHUNK_SIZE),
            pos.y.div_euclid(CHUNK_SIZE),
            pos.z.div_euclid(CHUNK_SIZE),
        );
        (chunk, pos - chunk * CHUNK_SIZE)
    }

    /// The cells the masks carve of the row along x at the height `y` and the depth `z` of the
    /// chunk `chunk`, which may lie a cell or two out of it, from x = -1 to x = 16: bit x + 1.
    /// They hold every cell `carved` and `air` tell, and more: those the surface keeps whole.
    pub fn row(&mut self, chunk: IVec3, y: i32, z: i32) -> u32 {
        let at = chunk + IVec3::new(0, y.div_euclid(CHUNK_SIZE), z.div_euclid(CHUNK_SIZE));
        let (y, z) = (y.rem_euclid(CHUNK_SIZE), z.rem_euclid(CHUNK_SIZE));
        let before = self.mask(at - IVec3::X).row(y, z) >> (CHUNK_SIZE - 1);
        let after = self.mask(at + IVec3::X).row(y, z) & 1;
        let own = self.mask(at).row(y, z);
        u32::from(before) | u32::from(own) << 1 | u32::from(after) << (CHUNK_SIZE + 1)
    }

    /// Whether nothing is carved in the chunk nor in those around: nothing to dress.
    pub fn is_solid(&mut self) -> bool {
        let middle = self.first + REACH;
        (-1..=1).all(|y| {
            (-1..=1).all(|z| (-1..=1).all(|x| self.mask(middle + IVec3::new(x, y, z)).is_empty()))
        })
    }

    /// The ceiling of the caves in the column of `pos`, and its surface.
    #[inline]
    fn column(&mut self, pos: IVec3) -> (i32, i32) {
        let chunk = Self::split(pos).0.xz();
        let at = chunk - self.first.xz();
        let ceiling = self.ceiling;
        let ceilings = self.columns[(at.y * SPAN.x + at.x) as usize]
            .get_or_insert_with(|| Self::ceilings(ceiling, chunk));
        let local = pos.xz() - chunk * CHUNK_SIZE;
        ceilings[(local.y * CHUNK_SIZE + local.x) as usize]
    }

    /// The `Ceilings` of the chunk column `chunk`: once per region, out of the cells' path.
    #[cold]
    #[inline(never)]
    fn ceilings(ceiling: &CeilingOf, chunk: IVec2) -> Box<Ceilings> {
        let columns = ceiling(chunk);
        Box::new(std::array::from_fn(|i| {
            let column = columns.at(i as i32 % CHUNK_SIZE, i as i32 / CHUNK_SIZE);
            (column.cave_ceiling, column.height)
        }))
    }

    /// Whether the caves carve the cell `pos`, for air or for lava.
    #[inline]
    pub fn carved(&mut self, pos: IVec3) -> bool {
        let (chunk, local) = Self::split(pos);
        self.mask(chunk).contains(local)
            && (pos.y < self.near_surface || pos.y <= self.column(pos).0)
    }

    /// Whether the cell `pos` is the air of a cave: carved, and above the lava.
    #[inline]
    pub fn air(&mut self, pos: IVec3) -> bool {
        pos.y > self.underground.lava_level() && self.carved(pos)
    }

    /// Whether the cell `pos` lies far enough under the surface to be changed.
    pub fn is_deep_enough(&mut self, pos: IVec3) -> bool {
        pos.y < self.near_surface
            || pos.y <= self.column(pos).1.min(self.column(pos).0) - UNDER_SURFACE
    }

    pub fn lava_level(&self) -> i32 {
        self.underground.lava_level()
    }
}
