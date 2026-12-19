//! The mobs by chunk column (`MobGrid`), for the systems that look for the mobs near a place: the
//! blows of the players, the plates, the broadcast. A world of thousands of mobs, nearly all
//! asleep far from every player, was walked whole by each of them, several times a tick.
//!
//! The grid is kept by `sleep::AwakeMobs`, as the mobs awake are: filed again whole on the slow
//! ticks of `wake_system`, which look at every mob, and at each broadcast, after every move of the tick, only for
//! the mobs that may have moved, the same as those `wake_system` looks at in between
//! (`AwakeMobs::near`: awake, or changed since the broadcast before the last). A mob asleep does
//! not move, or is marked changed when it does. The mobs that may have moved since they were
//! filed are looked at besides the grid, wherever they are (`MobsNear`), so that what a system
//! finds near a place is what walking every mob found.

use bevy::math::{I64Vec2, IVec2, Vec2, Vec3, Vec3Swizzles};
use bevy::platform::collections::{HashMap, HashSet};
use shared::world::{world_position_to_chunk_position, Globes, MobId, MobKind, ServerMob};

/// The mobs of the world by chunk column (x and z), the giants apart: those seen and struck from
/// farther than the columns around a place.
#[derive(Default)]
pub struct MobGrid {
    /// The mobs filed in each column, in no order; no column is empty.
    columns: HashMap<IVec2, Vec<MobId>>,
    /// Where each mob is filed.
    filed: HashMap<MobId, Filed>,
    giants: Vec<MobId>,
    /// The mobs whose feet may be past an edge of a sheet of a round world, read over it in
    /// another column (`by_an_edge`).
    by_edge: HashSet<MobId>,
    /// No half size of the box of a mob filed in a column (`rewind::mob_half`) is longer than
    /// this: the size it had when it was filed, which only grows until every mob is filed again
    /// (`start_all`).
    widest: f32,
    /// Whether every mob of the world was filed (`end_all`): until then, there is no grid.
    built: bool,
    /// Counts the times every mob was filed (`start_all`): the mobs not filed the last time are
    /// gone.
    stamp: u32,
    /// Whether every mob was taken over the edges once since the grid was built
    /// (`edges::cross_edges_system`): those loaded with the world before it may lie past one.
    pub crossed: bool,
}

#[derive(Clone, Copy)]
struct Filed {
    /// Its column, none for a giant.
    column: Option<IVec2>,
    by_edge: bool,
    /// What it was filed of: where it was, to the bit, and its kind. A mob still there is
    /// filed alike, without working it out again.
    at: [u32; 3],
    kind: MobKind,
    /// The last `MobGrid::stamp` it was filed at.
    stamp: u32,
}

impl Filed {
    fn of(mob: &ServerMob, globes: &Globes, stamp: u32) -> Self {
        Self {
            column: (!mob.kind.is_giant())
                .then(|| world_position_to_chunk_position(mob.position).xz()),
            by_edge: by_an_edge(globes, mob),
            at: bits(mob.position),
            kind: mob.kind,
            stamp,
        }
    }
}

fn bits(at: Vec3) -> [u32; 3] {
    at.to_array().map(f32::to_bits)
}

impl MobGrid {
    /// The grid of every mob of `mobs`, built at once.
    pub fn of(mobs: &HashMap<MobId, ServerMob>, globes: &Globes) -> Self {
        let mut grid = Self::default();
        grid.start_all();
        for (&id, mob) in mobs {
            grid.file(id, mob, globes);
        }
        grid.end_all();
        grid
    }

    pub fn is_built(&self) -> bool {
        self.built
    }

    /// Starts filing every mob of the world, each with `file`, until `end_all`: in a walk of
    /// every mob that has another reason to be (`sleep::wake`).
    pub fn start_all(&mut self) {
        self.stamp = self.stamp.wrapping_add(1);
        self.widest = 0.0;
    }

    /// Forgets the mobs not filed since `start_all`, gone: the grid is built.
    pub fn end_all(&mut self) {
        let gone: Vec<MobId> = (self.filed.iter())
            .filter(|(_, filed)| filed.stamp != self.stamp)
            .map(|(&id, _)| id)
            .collect();
        for id in gone {
            self.unfile(id);
        }
        self.built = true;
    }

    /// Files again the mobs of `ids` where they are in `mobs`, and forgets those gone.
    pub fn file_again(
        &mut self,
        mobs: &HashMap<MobId, ServerMob>,
        globes: &Globes,
        ids: impl IntoIterator<Item = MobId>,
    ) {
        for id in ids {
            match mobs.get(&id) {
                Some(mob) => self.file(id, mob, globes),
                None => self.unfile(id),
            }
        }
    }

    /// Files `mob`, of id `id`, where it is.
    pub fn file(&mut self, id: MobId, mob: &ServerMob, globes: &Globes) {
        if !mob.kind.is_giant() {
            self.widest = self.widest.max(super::rewind::mob_half(mob).length());
        }
        let stamp = self.stamp;
        let filed = match self.filed.get_mut(&id) {
            // nearly every mob, asleep where it was filed
            Some(old) if old.at == bits(mob.position) && old.kind == mob.kind => {
                old.stamp = stamp;
                return;
            }
            Some(old) => {
                let filed = Filed::of(mob, globes, stamp);
                if old.column == filed.column && old.by_edge == filed.by_edge {
                    *old = filed;
                    return;
                }
                filed
            }
            None => Filed::of(mob, globes, stamp),
        };
        self.unfile(id);
        match filed.column {
            Some(column) => self.columns.entry(column).or_default().push(id),
            None => self.giants.push(id),
        }
        if filed.by_edge {
            self.by_edge.insert(id);
        }
        self.filed.insert(id, filed);
    }

    fn unfile(&mut self, id: MobId) {
        let Some(filed) = self.filed.remove(&id) else {
            return;
        };
        let list = match filed.column {
            Some(column) => self.columns.get_mut(&column),
            None => Some(&mut self.giants),
        };
        if let Some(list) = list {
            if let Some(index) = list.iter().position(|&filed| filed == id) {
                list.swap_remove(index);
            }
            if list.is_empty() {
                if let Some(column) = filed.column {
                    self.columns.remove(&column);
                }
            }
        }
        if filed.by_edge {
            self.by_edge.remove(&id);
        }
    }

    /// The mobs filed in each column, but the giants.
    pub fn columns(&self) -> &HashMap<IVec2, Vec<MobId>> {
        &self.columns
    }

    pub fn giants(&self) -> &[MobId] {
        &self.giants
    }

    /// Calls `f` with each mob filed in the columns that hold a point within `radius` of `at`
    /// along x and z, and with every giant.
    fn around(&self, at: Vec3, radius: f32, mut f: impl FnMut(MobId)) {
        self.giants.iter().copied().for_each(&mut f);
        if !at.is_finite() || radius.is_nan() {
            return;
        }
        let low = world_position_to_chunk_position(at - Vec3::splat(radius)).xz();
        let high = world_position_to_chunk_position(at + Vec3::splat(radius)).xz();
        let side = (high.as_i64vec2() - low.as_i64vec2() + 1).max(I64Vec2::ZERO);
        // Fewer columns hold mobs than the square has: each is looked at once
        if side.x.saturating_mul(side.y) > self.columns.len() as i64 {
            for (column, ids) in &self.columns {
                if column.cmpge(low).all() && column.cmple(high).all() {
                    ids.iter().copied().for_each(&mut f);
                }
            }
            return;
        }
        for x in low.x..=high.x {
            for z in low.y..=high.y {
                if let Some(ids) = self.columns.get(&IVec2::new(x, z)) {
                    ids.iter().copied().for_each(&mut f);
                }
            }
        }
    }
}

/// How far from an edge of a sheet, along x or z, the feet of a mob may be read past it: its
/// position is not on the grid of the blocks, and its cell is that of its feet.
const EDGE_MARGIN: f32 = 2.0;

/// Whether the cell of the feet of `mob` may be past an edge of a sheet of `globes`, which reads
/// it on another sheet (`Globes::seam_of_cell`), in another column than the mob's: near an edge,
/// or past one, within the heights of its round world. One nowhere is anywhere.
fn by_an_edge(globes: &Globes, mob: &ServerMob) -> bool {
    let at = mob.position;
    if !at.is_finite() {
        return true;
    }
    let column = Vec2::new(at.x, at.z);
    // most mobs are far from the round worlds of the map, or on the land of a flat Earth, told
    // so before their face is looked for
    globes.iter().any(|sheets| {
        let reach = sheets.pitch as f32 * 1.5 + EDGE_MARGIN;
        (column - sheets.middle.as_vec2()).abs().max_element() <= reach
            && at.y + EDGE_MARGIN >= sheets.bottom as f32
            && at.y - mob.kind.size().y / 2.0 - EDGE_MARGIN < sheets.top as f32
            && {
                let centre = sheets.centre(sheets.face_of(at.x, at.z)).as_vec2();
                (column - centre).abs().max_element() + EDGE_MARGIN > sheets.half() as f32
            }
    })
}

/// Where to look for the mobs near a place (`sleep::AwakeMobs::near`): the grid, and the mobs
/// that may have moved since they were filed, `restless`, wherever they are.
pub struct MobsNear<'a> {
    grid: &'a MobGrid,
    /// In the order of their ids, each once.
    restless: Vec<MobId>,
}

impl<'a> MobsNear<'a> {
    pub fn new(grid: &'a MobGrid, mut restless: Vec<MobId>) -> Self {
        restless.sort_unstable();
        restless.dedup();
        Self { grid, restless }
    }

    /// With the mobs of `ids` as well, moved meanwhile (`edges::bring`).
    pub fn and(mut self, ids: impl IntoIterator<Item = MobId>) -> Self {
        let before = self.restless.len();
        self.restless.extend(ids);
        if self.restless.len() > before {
            self.restless.sort_unstable();
            self.restless.dedup();
        }
        self
    }

    /// The mobs that may have moved since they were filed, in the order of their ids.
    pub fn restless(&self) -> &[MobId] {
        &self.restless
    }

    pub fn into_restless(self) -> Vec<MobId> {
        self.restless
    }

    /// No half size of the box of a mob (`rewind::mob_half`) is longer than this, but those of
    /// the giants and of the restless mobs.
    pub fn widest(&self) -> f32 {
        self.grid.widest
    }

    /// Each mob that may be within `radius` of `at` along x and z, each once, in the order of
    /// their ids: those filed in the columns around, the giants and the restless.
    pub fn around(&self, at: Vec3, radius: f32) -> Vec<MobId> {
        let mut ids = self.restless.clone();
        self.grid.around(at, radius, |id| ids.push(id));
        ids.sort_unstable();
        ids.dedup();
        ids
    }

    /// Each mob whose feet may be in one of `columns`, each once, in the order of their ids:
    /// those filed there, those whose feet may be read over an edge, the giants and the
    /// restless.
    pub fn in_columns(&self, columns: impl IntoIterator<Item = IVec2>) -> Vec<MobId> {
        let mut ids = self.restless.clone();
        ids.extend(&self.grid.giants);
        ids.extend(&self.grid.by_edge);
        for column in columns {
            if let Some(filed) = self.grid.columns.get(&column) {
                ids.extend(filed);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}
