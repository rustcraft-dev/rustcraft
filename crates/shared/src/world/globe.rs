//! Round worlds (`docs/rfcs/round-earth.md`): the ground of a planet as six flat square sheets,
//! the faces of a cube, laid side by side in the map of the blocks.
//!
//! On a sheet nothing differs from flat land: its blocks are on the grid and its down is -Y. Past
//! the edge of a sheet the land goes on with the next one, a quarter turn and a step away
//! (`Seam`): a cell there is an alias of one of the neighbour's, and whoever walks past an edge
//! goes on from the neighbour's. The same place of the ground is thus one place of the map, its
//! *canonical* one, and there are no two edges a traveller can tell from the middle of a sheet.
//!
//! On the ball, the sheets are spread by the conformal map of the cube (Rancic, Purser and
//! Mesinger, 1996): it keeps every angle, so that a block is drawn as a square block everywhere,
//! only smaller near the eight corners (`Sheets::scale`). The corners, where three sheets meet
//! and four quarters of land would be needed, are kept closed to the bodies (`corner_gap`).
//!
//! Seams are whole steps and quarter turns: exact, the same on the client and on the server.

use std::cell::RefCell;
use std::f64::consts::PI;

use bevy::math::{DMat3, DQuat, DVec2, DVec3, IVec2, IVec3, Quat, Vec2, Vec3, Vec3Swizzles, Vec4};
use serde::{Deserialize, Serialize};

use crate::world::solar::Crossing;
use crate::world::{BlockData, BlockDirection, Chunk, SignalKind, Solar};
use crate::CHUNK_SIZE;

/// The side of a sheet of the Earth, in blocks.
pub const EARTH_SIDE: i32 = 8192;
/// How far apart the middles of two sheets of the Earth are in the map: far enough for what is
/// read past an edge, by a render distance, to be nearer its own sheet than the next.
const EARTH_PITCH: i32 = EARTH_SIDE + 2048;
/// How near the corner of the sheets of the Earth a body comes: the foot of the monoliths that
/// stand there.
const EARTH_CORNER: f32 = 24.0;

/// No block of a sheet is wider on the ball than this (`Sheets::lay`): those of its middle are the
/// widest.
pub const WIDEST: f64 = 1.13;
/// The step of the lattice `Sheets::ground` is laid out on, in blocks: the edges of the sheets are
/// on it, and the ball bends by a hundredth of a block between two of its points.
const LATTICE: i32 = 16;
/// The points of the lattice each thread keeps.
const KEPT_POINTS: usize = 1024;

/// The frame of each face in the cube: its way out, and the cube's ways of the map's +x and +z.
/// `+x, out, +z` is right-handed, as the map's `+x, +y, +z`.
const FACES: [(IVec3, IVec3, IVec3); 6] = [
    (IVec3::Y, IVec3::X, IVec3::Z),
    (IVec3::X, IVec3::NEG_Y, IVec3::Z),
    (IVec3::NEG_X, IVec3::Y, IVec3::Z),
    (IVec3::Z, IVec3::X, IVec3::NEG_Y),
    (IVec3::NEG_Z, IVec3::X, IVec3::Y),
    (IVec3::NEG_Y, IVec3::NEG_X, IVec3::Z),
];
/// Where the sheet of each face lies in the map, in pitches from the first.
const LAYOUT: [IVec2; 6] = [
    IVec2::new(0, 0),
    IVec2::new(1, 0),
    IVec2::new(-1, 0),
    IVec2::new(0, 1),
    IVec2::new(0, -1),
    IVec2::new(1, 1),
];

/// The six sheets of a round world in the map.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Sheets {
    /// The side of a sheet, in blocks: a multiple of 64, so that its edges are edges of groups
    /// of chunks.
    pub side: i32,
    /// How far apart the middles of two sheets are.
    pub pitch: i32,
    /// The middle of the first, which is the top of the ball: a multiple of 32.
    pub middle: IVec2,
    /// The height that lies at the radius of the ball.
    pub sea: i32,
    /// The heights it holds, `bottom` included and `top` not.
    pub bottom: i32,
    pub top: i32,
    /// How near a corner of a sheet a body comes, in blocks.
    pub corner: f32,
}

// the only field of it that is not whole, `corner`, is a number (`Sheets::check`)
impl Eq for Sheets {}

/// The way from a sheet to another over their edges: quarter turns about +Y, then a step. It
/// carries what is past the edge of a sheet, in the map, to where it is on the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seam {
    /// Quarters of a turn, from +x toward +z.
    turn: u8,
    shift: IVec2,
}

/// `v`, its x and z turned by `turn` quarters from +x toward +z.
fn quarter(v: Vec3, turn: u8) -> Vec3 {
    match turn {
        0 => v,
        1 => Vec3::new(-v.z, v.y, v.x),
        2 => Vec3::new(-v.x, v.y, -v.z),
        _ => Vec3::new(v.z, v.y, -v.x),
    }
}

fn quarter2(v: IVec2, turn: u8) -> IVec2 {
    match turn {
        0 => v,
        1 => IVec2::new(-v.y, v.x),
        2 => -v,
        _ => IVec2::new(v.y, -v.x),
    }
}

impl Default for Seam {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Seam {
    pub const IDENTITY: Self = Self {
        turn: 0,
        shift: IVec2::ZERO,
    };

    pub fn is_identity(&self) -> bool {
        *self == Self::IDENTITY
    }

    /// The quarters of a turn it makes, from +x toward +z.
    pub fn quarters(&self) -> u8 {
        self.turn
    }

    pub fn point(&self, at: Vec3) -> Vec3 {
        quarter(at, self.turn) + Vec3::new(self.shift.x as f32, 0.0, self.shift.y as f32)
    }

    /// A way, a velocity.
    pub fn way(&self, way: Vec3) -> Vec3 {
        quarter(way, self.turn)
    }

    pub fn step(&self, step: IVec3) -> IVec3 {
        let turned = quarter2(IVec2::new(step.x, step.z), self.turn);
        IVec3::new(turned.x, step.y, turned.y)
    }

    pub fn rotation(&self) -> Quat {
        Quat::from_rotation_y(-f32::from(self.turn) * std::f32::consts::FRAC_PI_2)
    }

    pub fn cell(&self, cell: IVec3) -> IVec3 {
        // the middle of the cell, in halves of a block
        let doubled = IVec2::new(2 * cell.x + 1, 2 * cell.z + 1);
        let turned = quarter2(doubled, self.turn) + 2 * self.shift;
        IVec3::new((turned.x - 1) / 2, cell.y, (turned.y - 1) / 2)
    }

    /// The chunk of the cells of the chunk at `chunk` (in chunks).
    pub fn chunk(&self, chunk: IVec3) -> IVec3 {
        self.cell(chunk * CHUNK_SIZE)
            .div_euclid(IVec3::splat(CHUNK_SIZE))
    }

    /// The box of cells `low..=high`, its corners sorted.
    pub fn cells(&self, low: IVec3, high: IVec3) -> (IVec3, IVec3) {
        let (a, b) = (self.cell(low), self.cell(high));
        (a.min(b), a.max(b))
    }

    /// The jump of a traveller at `at`, past the edge, to where it is.
    pub fn crossing(&self, at: Vec3) -> Crossing {
        Crossing {
            from: at,
            to: self.point(at),
            turn: self.rotation(),
            boost: Vec3::ZERO,
        }
    }

    /// This way, then `next`.
    pub fn then(&self, next: &Seam) -> Seam {
        Seam {
            turn: (self.turn + next.turn) % 4,
            shift: quarter2(self.shift, next.turn) + next.shift,
        }
    }

    pub fn inverse(&self) -> Seam {
        let turn = (4 - self.turn) % 4;
        Seam {
            turn,
            shift: -quarter2(self.shift, turn),
        }
    }

    pub fn direction(&self, direction: BlockDirection) -> BlockDirection {
        BlockDirection::toward(self.step(direction.offset())).unwrap_or(direction)
    }

    /// `chunk`, which lies where this way carries the chunk at `chunk_pos`, as it stands at
    /// `chunk_pos`: its cells and its blocks turned (`ChunkMap::chunk_unfolded`).
    pub fn unfold(&self, chunk: &Chunk, chunk_pos: IVec3) -> Option<Chunk> {
        let back = self.inverse();
        if let Some(block) = chunk.uniform() {
            return Some(block.map_or_else(Chunk::new, |block| Chunk::filled(back.block(*block))));
        }
        let (there, here) = (self.chunk(chunk_pos) * CHUNK_SIZE, chunk_pos * CHUNK_SIZE);
        // a seam carries a whole chunk onto a whole chunk: the edges of the sheets are on theirs
        chunk.moved(
            |local| back.cell(there + local) - here,
            |block| back.block(block),
        )
    }

    /// `block` as it stands on the other side: what is turned in it turned.
    pub fn block(&self, block: BlockData) -> BlockData {
        if self.turn == 0 {
            return block;
        }
        BlockData {
            direction: self.direction(block.direction),
            level: self.level(&block),
            ..block
        }
    }

    /// The level of `block`, whose meaning has a side for the rails and the large chests.
    fn level(&self, block: &BlockData) -> u8 {
        use crate::world::rails::{RailShape, SHAPE};
        if let Some(step) = super::container::joined_side(block) {
            return super::container::joined_level(self.step(step));
        }
        let rail = matches!(block.id.signal_kind(), Some(SignalKind::Rail { .. }));
        if !rail {
            return block.level;
        }
        let ends = RailShape::of_level(block.level).ends().map(|mut end| {
            end.side = self.step(end.side);
            end
        });
        let turned = RailShape::ALL.into_iter().find(|shape| {
            let [a, b] = shape.ends();
            ends == [a, b] || ends == [b, a]
        });
        match turned {
            Some(shape) => (block.level & !SHAPE) | shape.level(),
            None => block.level,
        }
    }
}

/// The coefficients of the conformal map of the cube, from its corner (Rancic et al., 1996).
const CONFORMAL: [f64; 30] = [
    1.47713062600964,
    -0.38183510510174,
    -0.05573058001191,
    -0.00895883606818,
    -0.00791315785221,
    -0.00486625437708,
    -0.00329251751279,
    -0.00235481488325,
    -0.00175870527475,
    -0.00135681133278,
    -0.00107459847699,
    -0.00086944475948,
    -0.00071607115121,
    -0.00059867100093,
    -0.00050699063239,
    -0.00043415191279,
    -0.00037541003286,
    -0.00032741060100,
    -0.00028773091482,
    -0.00025458777519,
    -0.00022664642371,
    -0.00020289261022,
    -0.00018254510830,
    -0.00016499474461,
    -0.00014976117168,
    -0.00013646173946,
    -0.00012478875823,
    -0.00011449267279,
    -0.00010536946150,
    -0.00009725109376,
];

fn times(a: DVec2, b: DVec2) -> DVec2 {
    DVec2::new(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x)
}

/// The principal cube root.
fn cube_root(a: DVec2) -> DVec2 {
    DVec2::from_angle(a.y.atan2(a.x) / 3.0) * a.length().cbrt()
}

/// The point of the unit sphere, its z out of the face, of a point of the face `[-1, 1]²`.
fn conformal(at: DVec2) -> DVec3 {
    let away = at.abs().min(DVec2::ONE);
    let swapped = away.y > away.x;
    let corner = if swapped {
        DVec2::new(1.0 - away.y, 1.0 - away.x)
    } else {
        DVec2::ONE - away
    };
    let half = corner / 2.0;
    let square = times(half, half);
    let z = times(square, square);
    let mut w = DVec2::ZERO;
    for a in CONFORMAL.iter().rev() {
        w = times(w + DVec2::new(*a, 0.0), z);
    }
    let i = DVec2::Y;
    let root = times(cube_root(i), cube_root(times(w, i)));
    let ra = 3f64.sqrt() - 1.0;
    let cb = DVec2::new(-1.0, 1.0);
    let below = cb + times(cb * (ra / 2.0), root);
    let above = root - DVec2::new(ra, 0.0);
    // a division of complex numbers
    let p = times(above, DVec2::new(below.x, -below.y)) / below.length_squared();
    let h = 2.0 / (1.0 + p.length_squared());
    let mut p2 = p * h;
    if swapped {
        p2 = DVec2::new(p2.y, p2.x);
    }
    let signed = |v: f64, by: f64| if by < 0.0 { -v } else { v };
    DVec3::new(signed(p2.x, at.x), signed(p2.y, at.y), h - 1.0)
}

impl Sheets {
    /// The sheets of a round Earth.
    pub fn earth() -> Self {
        Self {
            side: EARTH_SIDE,
            pitch: EARTH_PITCH,
            middle: IVec2::ZERO,
            sea: crate::world::SEA_LEVEL,
            bottom: i32::MIN,
            // over every ceiling of a vault, under the homes of the planets
            top: 2048,
            corner: EARTH_CORNER,
        }
    }

    /// Why these sheets do not hold together, if they do not.
    pub fn check(&self) -> Result<(), String> {
        if self.side < 128 || self.side % 64 != 0 || self.side > 1 << 14 {
            return Err(format!("its side {} is no multiple of 64", self.side));
        }
        if self.pitch < self.side + 64 || self.pitch % 32 != 0 || self.pitch > 1 << 15 {
            return Err(format!("its pitch {} is too short", self.pitch));
        }
        if self.middle % 32 != IVec2::ZERO || self.middle.abs().max_element() > 1 << 16 {
            return Err(format!("its middle {} is no multiple of 32", self.middle));
        }
        if !(self.bottom < self.sea && self.sea < self.top) {
            return Err("its ground is not within its heights".into());
        }
        if !(self.corner > 0.0 && self.corner < self.side as f32 / 4.0) {
            return Err("its corners are too wide".into());
        }
        Ok(())
    }

    /// The radius of the ball whose ground is as wide as the six sheets.
    pub fn radius(&self) -> f64 {
        f64::from(self.side) / (4.0 * PI / 6.0).sqrt()
    }

    pub fn half(&self) -> i32 {
        self.side / 2
    }

    /// The way over the edge between the sheets of two faces side by side, from that of `from` to
    /// that of `to`: none for a face and itself, or the one across the ball.
    pub fn seam_between(&self, from: usize, to: usize) -> Option<Seam> {
        let out = FACES[to].0;
        (out.dot(FACES[from].0) == 0).then(|| self.over(from, out).1)
    }

    /// The ball as a picture draws it: for each face, a grid of `cells` by `cells` squares over
    /// its sheet, along x then z, and at each of its nodes the place on the ball of the height of
    /// the sea, and the scale of `lay` in `w`. Two sheets have the very same nodes along the edge
    /// between them, so that what is drawn by them has no crack there.
    pub fn nodes(&self, cells: i32) -> Vec<Vec4> {
        // one quarter of a face tells them all
        let half = cells / 2;
        let quarter: Vec<(DVec3, f64)> = (0..=half)
            .flat_map(|j| (0..=half).map(move |i| DVec2::new(f64::from(2 * i), f64::from(2 * j))))
            .map(|at| {
                let at = at / f64::from(cells);
                (conformal(at), self.scale_at(at))
            })
            .collect();
        let mut nodes = Vec::with_capacity((6 * (cells + 1) * (cells + 1)) as usize);
        for (n, u, v) in FACES {
            for j in 0..=cells {
                for i in 0..=cells {
                    // on the cube; a node of an edge is told by the first of its faces
                    let on_cube = n * cells + u * (2 * i - cells) + v * (2 * j - cells);
                    let first = FACES.iter().find(|face| face.0.dot(on_cube) == cells);
                    let (n, u, v) = *first.unwrap_or(&(n, u, v));
                    let at = IVec2::new(u.dot(on_cube), v.dot(on_cube));
                    let of = at.abs() / 2;
                    let (p, scale) = quarter[(of.y * (half + 1) + of.x) as usize];
                    let way = at.signum().as_dvec2() * DVec2::new(p.x, p.y);
                    let out = u.as_dvec3() * way.x + v.as_dvec3() * way.y + n.as_dvec3() * p.z;
                    nodes.push((out * self.radius()).as_vec3().extend(scale as f32));
                }
            }
        }
        nodes
    }

    /// The middle of the sheet of `face`.
    pub fn centre(&self, face: usize) -> IVec2 {
        self.middle + LAYOUT[face] * self.pitch
    }

    /// The ways of the cube the sheet of `face` lies in: its up, and those of its +x and its +z.
    pub fn frame(face: usize) -> (IVec3, IVec3, IVec3) {
        FACES[face]
    }

    /// Whether the map at `at` belongs to this world: within its heights, over its sheets or
    /// what lies past their edges.
    pub fn holds(&self, at: Vec3) -> bool {
        if !self.has_height(at.y) {
            return false;
        }
        let reach = self.pitch as f32 * 1.5;
        let aside = Vec3::new(
            at.x - self.middle.x as f32,
            0.0,
            at.z - self.middle.y as f32,
        );
        aside.abs().max_element() <= reach
    }

    fn has_height(&self, y: f32) -> bool {
        y >= self.bottom as f32 && y < self.top as f32
    }

    /// The face whose sheet is the nearest to the column `(x, z)`.
    pub fn face_of(&self, x: f32, z: f32) -> usize {
        let pitch = self.pitch as f32;
        let col = ((x - self.middle.x as f32) / pitch).round() as i32;
        let row = ((z - self.middle.y as f32) / pitch).round() as i32;
        let place = IVec2::new(col, row);
        if let Some(face) = LAYOUT.iter().position(|at| *at == place) {
            return face;
        }
        // no sheet there: the nearest
        let off = |face: &usize| {
            let centre = self.centre(*face).as_vec2();
            (x - centre.x).abs().max((z - centre.y).abs())
        };
        (0..6).min_by(|a, b| off(a).total_cmp(&off(b))).unwrap_or(0)
    }

    /// The way over the edge of the sheet of `face` toward `out`, a way of the cube.
    fn over(&self, face: usize, out: IVec3) -> (usize, Seam) {
        let (n, u, v) = FACES[face];
        let to = FACES.iter().position(|f| f.0 == out).unwrap_or(face);
        // over the edge, the way out becomes the way in: the sheet's ways, carried to the next
        let carried = |way: IVec3| {
            if way == out {
                -n
            } else if way == -out {
                n
            } else {
                way
            }
        };
        let (_, tu, tv) = FACES[to];
        let x = carried(u);
        let turn = match (x.dot(tu), x.dot(tv)) {
            (1, _) => 0,
            (_, 1) => 1,
            (-1, _) => 2,
            _ => 3,
        };
        // the middle of the next sheet, unfolded: one side out
        let pivot = self.centre(face) + IVec2::new(out.dot(u), out.dot(v)) * self.side;
        let shift = self.centre(to) - quarter2(pivot, turn);
        (to, Seam { turn, shift })
    }

    /// The way from past the edge of a sheet to where that is, for a point of the map nearer the
    /// sheet of `face` than another: none on the sheet itself.
    fn seam_from(&self, face: usize, x: f32, z: f32) -> Option<Seam> {
        let half = self.half() as f32;
        let (mut face, mut x, mut z) = (face, x, z);
        let mut way = None::<Seam>;
        // past a corner it lies past a second edge, that of the third sheet
        for _ in 0..3 {
            let centre = self.centre(face).as_vec2();
            let (a, b) = (x - centre.x, z - centre.y);
            if a.abs() <= half && b.abs() <= half {
                break;
            }
            let (_, u, v) = FACES[face];
            let out = if a.abs() >= b.abs() {
                u * a.signum() as i32
            } else {
                v * b.signum() as i32
            };
            let (to, seam) = self.over(face, out);
            way = Some(way.map_or(seam, |way| way.then(&seam)));
            let next = seam.point(Vec3::new(x, 0.0, z));
            (face, x, z) = (to, next.x, next.z);
        }
        way
    }

    /// The way to where the column `(x, z)` is on its own sheet: none when it is on one.
    pub fn seam(&self, x: f32, z: f32) -> Option<Seam> {
        self.seam_from(self.face_of(x, z), x, z)
    }

    /// `seam`, for what is read from the sheet of `from` however far past its edges.
    pub fn seam_seen_from(&self, from: Vec3, x: f32, z: f32) -> Option<Seam> {
        self.seam_from(self.face_of(from.x, from.z), x, z)
    }

    /// Offers `to` the ways from the sheet of `face` to the land of `home` unfolded, over one
    /// edge or two: none from `home` itself.
    fn unfoldings(&self, home: usize, face: usize, mut to: impl FnMut(Seam)) {
        if home == face {
            return;
        }
        let edges = |face: usize| {
            let (_, u, v) = FACES[face];
            [u, -u, v, -v].map(|out| self.over(face, out))
        };
        for (next, first) in edges(home) {
            if next == face {
                to(first.inverse());
                continue;
            }
            for (last, second) in edges(next) {
                if last == face {
                    to(first.then(&second).inverse());
                }
            }
        }
    }

    /// The way from the sheet of `at` to that of `from`, over the edge or the corner between
    /// them by which `at` is the nearest to `from`: none when both are on one sheet.
    pub fn unfolding(&self, from: Vec3, at: Vec3) -> Option<Seam> {
        let mut best: Option<(f32, Seam)> = None;
        self.unfoldings(
            self.face_of(from.x, from.z),
            self.face_of(at.x, at.z),
            |seam| {
                let apart = seam.point(at).distance_squared(from);
                if best.is_none_or(|(least, _)| apart < least) {
                    best = Some((apart, seam));
                }
            },
        );
        best.map(|(_, seam)| seam)
    }

    /// How far the column `(x, z)` is from the nearest corner of its sheet, and the way from it.
    pub fn corner_gap(&self, x: f32, z: f32) -> (f32, Vec3) {
        let centre = self.centre(self.face_of(x, z)).as_vec2();
        let half = self.half() as f32;
        let (a, b) = (x - centre.x, z - centre.y);
        let from = Vec3::new(a - half.copysign(a), 0.0, b - half.copysign(b));
        (from.length(), from)
    }

    /// The place in `[-1, 1]²` of the face, and the face, of a column that is on a sheet.
    fn on_face(&self, x: f64, z: f64) -> (usize, DVec2) {
        let face = self.face_of(x as f32, z as f32);
        let centre = self.centre(face).as_dvec2();
        (face, (DVec2::new(x, z) - centre) / f64::from(self.half()))
    }

    fn out_of(face: usize, at: DVec2) -> DVec3 {
        let (n, u, v) = FACES[face];
        let p = conformal(at);
        u.as_dvec3() * p.x + v.as_dvec3() * p.y + n.as_dvec3() * p.z
    }

    /// The way from the middle of the ball to the column `(x, z)` of a sheet: a unit.
    pub fn out(&self, x: f64, z: f64) -> DVec3 {
        let (face, at) = self.on_face(x, z);
        Self::out_of(face, at)
    }

    /// The point of the ball the place `(x, z)` of the map lies on, at the height of the sea, in
    /// blocks from its middle: what the noises of the ground are read at, so that they know
    /// nothing of the edges. The place may be past an edge. Laid out on a lattice and kept by
    /// each thread, since `out` costs more than a noise, and read straight between its points,
    /// which are the same from both sides of an edge.
    pub fn ground(&self, x: f64, z: f64) -> DVec3 {
        let (mut x, mut z) = (x, z);
        if let Some(seam) = self.seam(x as f32, z as f32) {
            let on = seam.point(Vec3::new(x as f32, 0.0, z as f32));
            (x, z) = (f64::from(on.x), f64::from(on.z));
        }
        let face = self.face_of(x as f32, z as f32);
        let step = f64::from(LATTICE);
        let low = (self.centre(face) - self.half()).as_dvec2();
        let at = (DVec2::new(x, z) - low) / step;
        let cell = at.floor();
        let within = at - cell;
        let (i, j) = (cell.x as i32, cell.y as i32);
        let row = |j: i32| {
            let near = self.lattice(face, i, j);
            if within.x == 0.0 {
                near
            } else {
                near.lerp(self.lattice(face, i + 1, j), within.x)
            }
        };
        let near = row(j);
        if within.y == 0.0 {
            near
        } else {
            near.lerp(row(j + 1), within.y)
        }
    }

    /// The point `(i, j)` of the lattice of `ground` on the sheet of `face`.
    fn lattice(&self, face: usize, i: i32, j: i32) -> DVec3 {
        thread_local! {
            static KEPT: RefCell<Vec<(u64, DVec3)>> =
                RefCell::new(vec![(u64::MAX, DVec3::ZERO); KEPT_POINTS]);
        }
        let key = [face as i32, i, j]
            .iter()
            .fold(self.side as u64, |key, part| key << 12 | *part as u64);
        let place = (i as usize % 32 * 32 + j as usize % 32) % KEPT_POINTS;
        KEPT.with_borrow_mut(|kept| {
            let (known, point) = &mut kept[place];
            if *known != key {
                let at = DVec2::new(f64::from(i), f64::from(j)) * f64::from(LATTICE)
                    / f64::from(self.half())
                    - 1.0;
                (*known, *point) = (key, Self::out_of(face, at) * self.radius());
            }
            *point
        })
    }

    /// The one place of the column `column` of cells.
    pub fn column(&self, column: IVec2) -> IVec2 {
        let middle = column.as_vec2() + 0.5;
        match self.seam(middle.x, middle.y) {
            Some(seam) => seam.cell(IVec3::new(column.x, 0, column.y)).xz(),
            None => column,
        }
    }

    /// Whether the columns from `min` to `max`, both included, all lie on one sheet.
    pub fn keeps(&self, min: IVec2, max: IVec2) -> bool {
        let centre = self.centre(self.face_of(min.x as f32, min.y as f32));
        min.cmpge(centre - self.half()).all() && max.cmplt(centre + self.half()).all()
    }

    /// How the map's axes lie on the ball at the column `(x, z)`, and how wide a block of it is
    /// there at the height of the sea, in blocks of the ball: the map is conformal, the same
    /// along every way.
    pub fn lay(&self, x: f64, z: f64) -> (DQuat, f64) {
        let (face, at) = self.on_face(x, z);
        let (dx, out) = Self::slope(face, at);
        let x = (dx - out * dx.dot(out)).normalize();
        let turn = DQuat::from_mat3(&DMat3::from_cols(x, out, x.cross(out)));
        (turn, self.scale_at(at))
    }

    /// How the place on the ball goes along the x of the face at `at`, and that place.
    fn slope(face: usize, at: DVec2) -> (DVec3, DVec3) {
        // from within the face, whose map is not folded there
        let step = 1e-5;
        let inside = at.clamp(
            DVec2::splat(2.0 * step - 1.0),
            DVec2::splat(1.0 - 2.0 * step),
        );
        let by = DVec2::X * step;
        let dx = (Self::out_of(face, inside + by) - Self::out_of(face, inside - by)) / (2.0 * step);
        (dx, Self::out_of(face, inside))
    }

    /// The scale of `lay` at `at` of a face: the same on them all.
    fn scale_at(&self, at: DVec2) -> f64 {
        Self::slope(0, at).0.length() * self.radius() / f64::from(self.half())
    }

    /// The column of the map under the way `out` (a unit) from the middle of the ball.
    pub fn column_under(&self, out: DVec3) -> DVec2 {
        let face = (0..6)
            .max_by(|a, b| {
                let along = |face: &usize| FACES[*face].0.as_dvec3().dot(out);
                along(a).total_cmp(&along(b))
            })
            .unwrap_or(0);
        let (n, u, v) = FACES[face];
        let toward = DVec3::new(
            u.as_dvec3().dot(out),
            v.as_dvec3().dot(out),
            n.as_dvec3().dot(out),
        );
        // Newton from where the equal angles put it, on the plane across the face
        let flat = |p: DVec3| DVec2::new(p.x, p.y) / (1.0 + p.z);
        let goal = flat(toward);
        let angle = |c: f64| (c / toward.z).atan() * 4.0 / PI;
        let mut at = DVec2::new(angle(toward.x), angle(toward.y));
        let most = DVec2::splat(1.0 - 1e-9);
        at = at.clamp(-most, most);
        for _ in 0..24 {
            let off = goal - flat(conformal(at));
            if off.length_squared() < 1e-26 {
                break;
            }
            let step = 1e-6;
            let base = at.clamp(DVec2::splat(step - 1.0), DVec2::splat(1.0 - step));
            let slope = (flat(conformal(base + DVec2::X * step))
                - flat(conformal(base - DVec2::X * step)))
                / (2.0 * step);
            // a conformal map: its derivative is one complex number
            let by = times(off, DVec2::new(slope.x, -slope.y)) / slope.length_squared().max(1e-18);
            at = (at + by.clamp_length_max(0.25)).clamp(-most, most);
        }
        self.centre(face).as_dvec2() + at * f64::from(self.half())
    }

    /// How many times farther from the middle of the ball than the sea the height `y` lies over
    /// a column whose `lay` has the scale `scale`: the map goes up as it goes aside, larger with
    /// the distance from the middle, so that a block is a cube at every height.
    pub fn swell(&self, y: f64, scale: f64) -> f64 {
        ((y - f64::from(self.sea)) * scale / self.radius()).exp()
    }

    /// Where the point `at` of the map is on the ball, from its middle; how the map's axes lie
    /// there; and how wide a block is there, in blocks of the ball.
    pub fn on_ball(&self, at: Vec3) -> (DVec3, DQuat, f64) {
        let (x, z) = (f64::from(at.x), f64::from(at.z));
        let (turn, scale) = self.lay(x, z);
        let swell = self.swell(f64::from(at.y), scale);
        (
            self.out(x, z) * (self.radius() * swell),
            turn,
            scale * swell,
        )
    }

    /// The point of the map at `from` from the middle of the ball: `on_ball` the other way.
    pub fn off_ball(&self, from: DVec3) -> Vec3 {
        let far = from.length().max(1.0);
        let column = self.column_under(from.try_normalize().unwrap_or(DVec3::Y));
        let (_, scale) = self.lay(column.x, column.y);
        let high = (far / self.radius()).ln() * self.radius() / scale;
        let y = f64::from(self.sea) + high;
        Vec3::new(column.x as f32, y as f32, column.y as f32)
    }
}

/// The middle of the chunk `chunk`, in blocks.
fn middle_of(chunk: IVec3) -> Vec3 {
    (chunk.as_vec3() + 0.5) * CHUNK_SIZE as f32
}

/// The chunks around one near the edge of its sheet, unfolded over the edges: each chunk of the
/// world lies at one place of it, the nearest to the middle. `Globes::nearest`, for many chunks
/// around one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unfolded {
    sheets: Sheets,
    center: IVec3,
    /// From each sheet to this one (`Sheets::unfoldings`).
    ways: std::sync::Arc<[Vec<Seam>; 6]>,
}

impl Unfolded {
    /// The way from the sheet of `at` to this one by which it is the nearest: none on the same
    /// one, nor under or over the sheets.
    fn way(&self, at: Vec3) -> Option<Seam> {
        if !self.sheets.has_height(at.y) {
            return None;
        }
        let from = middle_of(self.center);
        self.ways[self.sheets.face_of(at.x, at.z)]
            .iter()
            .map(|seam| (seam.point(at).distance_squared(from), seam))
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
            .map(|(_, seam)| *seam)
    }

    /// `chunk` where it is seen from the middle.
    pub fn nearest(&self, chunk: IVec3) -> IVec3 {
        self.way(middle_of(chunk))
            .map_or(chunk, |seam| seam.chunk(chunk))
    }

    /// `at`, a point of the world, where it is seen from the middle.
    pub fn nearest_point(&self, at: Vec3) -> Vec3 {
        self.way(at).map_or(at, |seam| seam.point(at))
    }

    /// The one place of the chunk seen at `seen`: none where it is seen nearer elsewhere, so
    /// that each chunk is found once around the middle, however small the planet.
    pub fn place(&self, seen: IVec3) -> Option<IVec3> {
        let at = middle_of(seen);
        if !self.sheets.has_height(at.y) {
            return Some(seen);
        }
        let from = middle_of(self.center);
        let chunk = self
            .sheets
            .seam_seen_from(from, at.x, at.z)
            .map_or(seen, |seam| seam.chunk(seen));
        (self.nearest(chunk) == seen).then_some(chunk)
    }

    /// The middle as each sheet sees it, with the way back from there to here.
    pub fn views(&self) -> impl Iterator<Item = (IVec3, Seam)> + '_ {
        self.ways
            .iter()
            .flatten()
            .map(|seam| (seam.inverse().chunk(self.center), *seam))
    }
}

/// The round worlds of a map: the Earth, where it is one, and those of its planets that are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Globes {
    list: std::sync::Arc<[Sheets]>,
    /// Whether the first of `list` is the Earth's.
    round_earth: bool,
}

impl Globes {
    /// Those of the sheets `earth` of the world and of the planets of `solar`.
    pub fn of(earth: Option<Sheets>, solar: Option<&Solar>) -> Self {
        let planets = solar
            .into_iter()
            .flat_map(|solar| solar.planets.iter().filter_map(|planet| planet.sheets));
        Self {
            list: earth.into_iter().chain(planets).collect(),
            round_earth: earth.is_some(),
        }
    }

    /// The sheets of the Earth, where it is round.
    pub fn earth(&self) -> Option<&Sheets> {
        self.list.first().filter(|_| self.round_earth)
    }

    /// The ticks the time of day at the point `at` of the map is behind the world's clock
    /// (`local_time`): 0 but on the round Earth.
    pub fn hour_lag(&self, at: Vec3) -> i64 {
        self.earth()
            .filter(|earth| earth.holds(at))
            .map_or(0, |earth| crate::world::local_time::hour_lag(earth, at))
    }

    /// The tick of the world's clock whose time of day is the one at the point `at` of the map,
    /// the clock being at `tick` (`local_time`).
    pub fn local_tick(&self, tick: u64, at: Vec3) -> u64 {
        crate::world::local_time::local_tick(tick, self.hour_lag(at))
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Sheets> {
        self.list.iter()
    }

    /// The round world the point `at` of the map is in, if any.
    pub fn at(&self, at: Vec3) -> Option<&Sheets> {
        self.list.iter().find(|sheets| sheets.holds(at))
    }

    /// The way from a point past the edge of a sheet to where it is.
    pub fn seam_at(&self, at: Vec3) -> Option<Seam> {
        self.at(at)?.seam(at.x, at.z)
    }

    /// The way from a cell past the edge of a sheet to where it is.
    pub fn seam_of_cell(&self, cell: IVec3) -> Option<Seam> {
        if self.list.is_empty() {
            return None;
        }
        self.seam_at(cell.as_vec3() + 0.5)
    }

    /// The way from a chunk past the edge of a sheet to where it is.
    pub fn seam_of_chunk(&self, chunk: IVec3) -> Option<Seam> {
        if self.list.is_empty() {
            return None;
        }
        self.seam_at(middle_of(chunk))
    }

    /// The one place of the cell `cell`.
    pub fn cell(&self, cell: IVec3) -> IVec3 {
        self.seam_of_cell(cell).map_or(cell, |seam| seam.cell(cell))
    }

    /// The one place of the chunk `chunk`.
    pub fn chunk(&self, chunk: IVec3) -> IVec3 {
        self.seam_of_chunk(chunk)
            .map_or(chunk, |seam| seam.chunk(chunk))
    }

    /// The one place of the point `at`.
    pub fn point(&self, at: Vec3) -> Vec3 {
        self.seam_at(at).map_or(at, |seam| seam.point(at))
    }

    /// `at`, out of the corners of the sheets, where no body comes (`Sheets::corner`).
    pub fn out_of_corners(&self, at: Vec3) -> Vec3 {
        let Some(sheets) = self.at(at) else {
            return at;
        };
        let (gap, from) = sheets.corner_gap(at.x, at.z);
        if gap >= sheets.corner {
            return at;
        }
        at + from.try_normalize().unwrap_or(Vec3::X) * (sheets.corner - gap)
    }

    /// The place of the sheet under `at` nearest to it: `at` itself on a sheet, or where no
    /// round world is.
    pub fn held_to_sheet(&self, at: Vec3) -> Vec3 {
        let Some(sheets) = self.at(at) else {
            return at;
        };
        let centre = sheets.centre(sheets.face_of(at.x, at.z)).as_vec2();
        let half = sheets.half() as f32 - 0.01;
        let held = Vec2::new(at.x, at.z).clamp(centre - half, centre + half);
        Vec3::new(held.x, at.y, held.y)
    }

    /// Where one put at `at` by a command or a mod lands: at `at` itself on a sheet or where no
    /// round world is, on the next sheet for a place a little past an edge, as if it had walked
    /// there, and at the nearest place of a sheet for one out in the map between them.
    pub fn landing(&self, at: Vec3) -> Vec3 {
        const PAST: f32 = 64.0;
        if self.seam_at(at).is_none() {
            return self.out_of_corners(at);
        }
        let held = self.held_to_sheet(at);
        self.out_of_corners(if held.distance(at) <= PAST {
            self.point(at)
        } else {
            held
        })
    }

    /// Whether an edge of a sheet is within `reach` of `at`, along x or z: what is that near
    /// `at` may be on another sheet.
    pub fn by_edge(&self, at: Vec3, reach: f32) -> bool {
        self.at(at).is_some_and(|sheets| {
            let centre = sheets.centre(sheets.face_of(at.x, at.z)).as_vec2();
            let aside = (Vec2::new(at.x, at.z) - centre).abs().max_element();
            aside + reach > sheets.half() as f32
        })
    }

    /// The way that brings `at` beside `from`, on the land of `from`'s sheet unfolded over its
    /// edges: none when both are on one sheet, or in different worlds.
    pub fn unfolding(&self, from: Vec3, at: Vec3) -> Option<Seam> {
        let sheets = self.at(from)?;
        if !sheets.holds(at) {
            return None;
        }
        sheets.unfolding(from, at)
    }

    /// `at` as seen from `from`: beside it, over the edges of its sheet. Every distance between
    /// two bodies is measured to this.
    pub fn nearest(&self, from: Vec3, at: Vec3) -> Vec3 {
        self.unfolding(from, at).map_or(at, |seam| seam.point(at))
    }

    /// `nearest` of a cell.
    pub fn nearest_cell(&self, from: IVec3, cell: IVec3) -> IVec3 {
        self.unfolding(from.as_vec3() + 0.5, cell.as_vec3() + 0.5)
            .map_or(cell, |seam| seam.cell(cell))
    }

    pub fn distance(&self, from: Vec3, at: Vec3) -> f32 {
        self.nearest(from, at).distance(from)
    }

    /// The land around the chunk `center`, unfolded, when the chunks up to `reach` away from it
    /// go past an edge of its sheet: none where all around is as on flat land.
    pub fn around(&self, center: IVec3, reach: i32) -> Option<Unfolded> {
        let at = middle_of(center);
        let far = (reach * CHUNK_SIZE) as f32;
        let sheets = self.list.iter().find(|sheets| {
            let level = at.y.clamp(sheets.bottom as f32, sheets.top as f32 - 1.0);
            (level - at.y).abs() <= far && sheets.holds(Vec3::new(at.x, level, at.z))
        })?;
        let home = sheets.face_of(at.x, at.z);
        let aside = (Vec2::new(at.x, at.z) - sheets.centre(home).as_vec2()).abs();
        if aside.max_element() + far <= sheets.half() as f32 {
            return None;
        }
        let ways = std::array::from_fn(|face| {
            let mut ways = Vec::new();
            sheets.unfoldings(home, face, |seam| ways.push(seam));
            ways
        });
        Some(Unfolded {
            sheets: *sheets,
            center,
            ways: std::sync::Arc::new(ways),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BlockId, ChunkMap};

    const SHEETS: Sheets = Sheets {
        side: 128,
        pitch: 192,
        middle: IVec2::new(32, -64),
        sea: 63,
        bottom: -64,
        top: 1000,
        corner: 4.0,
    };

    /// Points just within and just past each of the 24 edges, with the way out.
    fn edges(sheets: &Sheets) -> Vec<(IVec2, IVec2)> {
        let half = sheets.half();
        (0..6)
            .flat_map(|face| {
                let centre = sheets.centre(face);
                [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
                    .into_iter()
                    .flat_map(move |out| {
                        let across = out.perp();
                        [-half + 3, -7, 0, half - 4]
                            .map(|along| (centre + out * half + across * along, out))
                    })
            })
            .collect()
    }

    #[test]
    fn the_land_goes_on_over_each_edge_and_comes_back() {
        for (edge, out) in edges(&SHEETS) {
            let on = |at: Vec3| SHEETS.out(f64::from(at.x), f64::from(at.z));
            let p = Vec3::new(edge.x as f32, 70.0, edge.y as f32);
            let step = Vec3::new(out.x as f32, 0.0, out.y as f32);
            let past = p + step * 2.5 + Vec3::new(step.z, 0.0, step.x).abs() * 0.5;
            let seam = SHEETS.seam(past.x, past.z).expect("past an edge");
            assert!((on(p) - on(seam.point(p))).length() < 1e-9, "{edge} {out}");
            let there = seam.point(past);
            assert_eq!(SHEETS.seam(there.x, there.z), None);
            assert_eq!(
                seam.cell(past.floor().as_ivec3()),
                there.floor().as_ivec3(),
                "{edge} {out}"
            );
            assert_eq!(seam.inverse().point(there), past);
            assert_eq!(seam.then(&seam.inverse()), Seam::IDENTITY);
            // and back over the same edge
            let back = there - seam.way(step) * 5.0;
            let home = SHEETS.seam(back.x, back.z).expect("back over it");
            assert_eq!(home, seam.inverse(), "{edge} {out}");
            // as seen from either side, the other is as near as on flat land
            let globes = Globes {
                list: [SHEETS].into(),
                round_earth: true,
            };
            assert_eq!(globes.nearest(p - step, there), past);
            assert_eq!(globes.distance(there, p - step), past.distance(p - step));
        }
    }

    #[test]
    fn the_ground_read_by_the_noises_is_one_from_both_sides_of_an_edge() {
        for (edge, out) in edges(&SHEETS) {
            for by in [-2.5, 0.0, 0.5, 20.0] {
                let at = edge.as_dvec2() + out.as_dvec2() * by + 0.5 * out.perp().as_dvec2();
                let on = SHEETS
                    .seam(at.x as f32, at.y as f32)
                    .map_or(at.as_vec2().extend(0.0).xzy(), |seam| {
                        seam.point(Vec3::new(at.x as f32, 0.0, at.y as f32))
                    });
                let exact = SHEETS.out(on.x.into(), on.z.into()) * SHEETS.radius();
                let read = SHEETS.ground(at.x, at.y);
                assert!(
                    (read - exact).length() < 2.0,
                    "{edge} {out}: {read} {exact}"
                );
                let seen = SHEETS.ground(on.x.into(), on.z.into());
                assert!((read - seen).length() < 1e-6, "{edge} {out}: {read} {seen}");
            }
            // a place on the edge itself, from the sheet past it
            let on = edge.as_dvec2();
            let past = on + out.as_dvec2();
            let seam = SHEETS.seam(past.x as f32, past.y as f32).unwrap();
            let there = seam.point(Vec3::new(on.x as f32, 0.0, on.y as f32));
            let apart = SHEETS.ground(on.x, on.y) - SHEETS.ground(there.x.into(), there.z.into());
            assert!(apart.length() < 1e-6, "{edge} {out}: {apart}");
        }
    }

    #[test]
    fn chunks_go_over_the_edges_whole() {
        for (edge, out) in edges(&SHEETS) {
            let past = IVec3::new(edge.x, 8, edge.y) + IVec3::new(out.x, 0, out.y) * 9;
            let chunk = past.div_euclid(IVec3::splat(CHUNK_SIZE));
            let seam = SHEETS.seam(past.x as f32, past.z as f32).unwrap();
            let there = seam.chunk(chunk);
            for cell in [IVec3::ZERO, IVec3::splat(15), IVec3::new(3, 2, 14)] {
                let at = seam.cell(chunk * CHUNK_SIZE + cell);
                assert_eq!(at.div_euclid(IVec3::splat(CHUNK_SIZE)), there);
            }
        }
    }

    /// The bugs caught: a chunk sent twice, or never, or one of the void between the sheets.
    #[test]
    fn each_chunk_around_one_by_an_edge_is_found_once_at_its_own_place() {
        use std::collections::HashSet;
        let globes = Globes {
            list: [SHEETS].into(),
            round_earth: true,
        };
        // once around is 32 chunks: the widest reaches go further
        for (edge, out) in edges(&SHEETS) {
            let center = IVec3::new(edge.x - out.x * 9, 70, edge.y - out.y * 9)
                .div_euclid(IVec3::splat(CHUNK_SIZE));
            for reach in [1, 4, 12, 40] {
                let land = globes.around(center, reach).expect("by an edge");
                let mut found = HashSet::new();
                for x in -reach..=reach {
                    for z in -reach..=reach {
                        let seen = center + IVec3::new(x, 0, z);
                        let Some(chunk) = land.place(seen) else {
                            continue;
                        };
                        assert_eq!(globes.seam_of_chunk(chunk), None, "{chunk}");
                        assert_eq!(land.nearest(chunk), seen);
                        assert!(found.insert(chunk), "{chunk} twice");
                        assert_eq!(
                            globes.nearest(middle_of(center), middle_of(chunk)),
                            middle_of(seen)
                        );
                    }
                }
                let within = (0..6).flat_map(|face| {
                    let low = (SHEETS.centre(face) - SHEETS.half()) / CHUNK_SIZE;
                    let wide = SHEETS.side / CHUNK_SIZE;
                    (0..wide * wide)
                        .map(move |i| IVec3::new(low.x + i % wide, center.y, low.y + i / wide))
                });
                for chunk in within {
                    let gap = (land.nearest(chunk) - center).abs().max_element();
                    assert_eq!(gap <= reach, found.contains(&chunk), "{center} {chunk}");
                }
            }
        }
        let middle = IVec3::new(SHEETS.middle.x, 70, SHEETS.middle.y) / CHUNK_SIZE;
        assert_eq!(globes.around(middle, 2), None);
    }

    #[test]
    fn the_ball_is_whole_and_its_map_goes_both_ways() {
        let sheets = Sheets::earth();
        assert_eq!(sheets.check(), Ok(()));
        let half = f64::from(sheets.half());
        for face in 0..6 {
            let centre = sheets.centre(face).as_dvec2();
            for i in -10..=10 {
                for j in -10..=10 {
                    let at = centre + DVec2::new(f64::from(i), f64::from(j)) * half * 0.0995;
                    let out = sheets.out(at.x, at.y);
                    assert!((out.length() - 1.0).abs() < 1e-9);
                    let back = sheets.column_under(out);
                    assert!((back - at).length() < 1e-3, "{face} {i} {j}: {back} {at}");
                    // a block is a square there: the same along x and z, at a right angle
                    let (turn, scale) = sheets.lay(at.x, at.y);
                    let step = |by: DVec2| {
                        let (a, b) = (at + by, at - by);
                        (sheets.out(a.x, a.y) - sheets.out(b.x, b.y)) * sheets.radius() / 2.0
                    };
                    let (dx, dz) = (step(DVec2::X), step(DVec2::Y));
                    assert!((dx - turn * DVec3::X * scale).length() < 1e-3, "{at}");
                    assert!((dz - turn * DVec3::Z * scale).length() < 1e-3, "{at}");
                    assert!(scale < WIDEST);
                    let place = Vec3::new(at.x as f32, 300.0, at.y as f32);
                    let back = sheets.off_ball(sheets.on_ball(place).0);
                    assert!(back.distance(place) < 0.05, "{back} {place}");
                }
            }
        }
    }

    #[test]
    fn the_nodes_of_the_picture_are_on_the_ball_and_shared_by_the_sheets_of_an_edge() {
        let cells = 16;
        let nodes = SHEETS.nodes(cells);
        let step = SHEETS.side / cells;
        let at = |face: usize, i: i32, j: i32| {
            nodes[((face as i32 * (cells + 1) + j) * (cells + 1) + i) as usize]
        };
        for face in 0..6 {
            let first = SHEETS.centre(face) - SHEETS.half();
            for (i, j) in (0..=cells).flat_map(|j| (0..=cells).map(move |i| (i, j))) {
                let column = first + IVec2::new(i, j) * step;
                let (x, z) = (f64::from(column.x), f64::from(column.y));
                let node = at(face, i, j);
                let out = SHEETS.out(x, z) * SHEETS.radius();
                assert!(
                    (node.truncate().as_dvec3() - out).length() < 1e-3,
                    "{column}"
                );
                assert!((f64::from(node.w) - SHEETS.lay(x, z).1).abs() < 1e-3);
                for to in 0..6 {
                    let Some(seam) = SHEETS.seam_between(face, to) else {
                        continue;
                    };
                    let there = seam.point(Vec3::new(column.x as f32, 0.0, column.y as f32));
                    let there = IVec2::new(there.x as i32, there.z as i32);
                    let there = (there - SHEETS.centre(to) + SHEETS.half()) / step;
                    if there.min_element() >= 0 && there.max_element() <= cells {
                        assert_eq!(node, at(to, there.x, there.y), "{column}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_sky_does_not_turn_over_an_edge() {
        let sheets = Sheets::earth();
        let wide =
            |(edge, _): &(IVec2, IVec2)| sheets.corner_gap(edge.x as f32, edge.y as f32).0 > 100.0;
        for (edge, out) in edges(&sheets).into_iter().filter(wide) {
            let within = |by: f64| {
                let at = edge.as_dvec2() - out.as_dvec2() * by;
                (at.x, at.y)
            };
            let (x, z) = within(0.5);
            let (here, _) = sheets.lay(x, z);
            let past = within(-0.5);
            let seam = sheets.seam(past.0 as f32, past.1 as f32).unwrap();
            let there = seam.point(Vec3::new(past.0 as f32, 0.0, past.1 as f32));
            let (there, _) = sheets.lay(f64::from(there.x), f64::from(there.z));
            // a way on this side lies on the ball as the way the seam turns it into does there
            let gap = here.angle_between(there * seam.rotation().as_dquat());
            assert!(gap < 1e-2, "{edge} {out}: {gap}");
        }
    }

    /// The land of `SHEETS`, loaded, with a floor and blocks strewn on it.
    fn rough_land() -> ChunkMap {
        let mut world = ChunkMap::default();
        world.set_earth(Some(SHEETS));
        let half = SHEETS.half();
        let mut draw = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = |most: i32| {
            draw = crate::world::splitmix64(draw);
            (draw % most as u64) as i32
        };
        for face in 0..6 {
            let c = SHEETS.centre(face);
            let low = IVec3::new(c.x - half, 48, c.y - half);
            let high = IVec3::new(c.x + half - 1, 95, c.y + half - 1);
            let land = ChunkMap::with_loaded_region(low, high);
            for at in land.chunk_positions().collect::<Vec<_>>() {
                world.insert_chunk(at, land.chunk(at).unwrap().clone());
            }
            world.fill_box(low.with_y(60), high.with_y(63), BlockId::Stone);
            for _ in 0..700 {
                let at = IVec3::new(low.x + next(SHEETS.side), 64, low.z + next(SHEETS.side));
                let directions = [
                    BlockDirection::Front,
                    BlockDirection::Right,
                    BlockDirection::Back,
                    BlockDirection::Left,
                ];
                let id = [BlockId::Stone, BlockId::OakSlab, BlockId::OakStairs][next(3) as usize];
                world.set_block(at, BlockData::new(id, directions[next(4) as usize]));
            }
        }
        world
    }

    #[test]
    fn a_block_past_an_edge_is_the_one_of_the_next_sheet_turned() {
        let mut world = rough_land();
        world.take_changed_blocks();
        for (edge, out) in edges(&SHEETS) {
            let past = IVec3::new(edge.x, 80, edge.y)
                + IVec3::new(out.x, 0, out.y) * 4
                + IVec3::new(out.y, 0, out.x);
            let laid = BlockData::new(BlockId::OakStairs, BlockDirection::Right);
            world.set_block(past, laid);
            assert_eq!(world.get_block(past), Some(&laid));
            let there = world.place_of(past);
            assert_ne!(there, past);
            assert_eq!(world.take_changed_blocks(), [there]);
            assert_eq!(world.chunk(past.div_euclid(IVec3::splat(16))), None);
            assert!(world.is_chunk_loaded(past.div_euclid(IVec3::splat(16))));
            // the stair climbs toward the same place from both sides
            let seam = SHEETS
                .seam(past.x as f32 + 0.5, past.z as f32 + 0.5)
                .unwrap();
            let own = world.get_block(there).copied().unwrap();
            let chunk = past.div_euclid(IVec3::splat(16));
            let unfolded = world.chunk_unfolded(chunk).unwrap();
            for local in (0..4096).map(|i| IVec3::new(i % 16, i / 16 % 16, i / 256)) {
                let seen = world.get_block(chunk * 16 + local);
                assert_eq!(unfolded.get(local), seen, "{chunk} {local}");
            }
            assert_eq!(
                seam.cell(past + laid.direction.offset()),
                there + own.direction.offset()
            );
            assert_eq!(world.remove_block(past), Some(laid));
            assert_eq!(world.get_block(there), None);
            world.take_changed_blocks();
        }
    }

    /// Once around the planet along each of its three rings: the walk over the edges, with
    /// jumps and blocks in the way, is the walk on the same land unrolled flat.
    #[test]
    fn a_run_around_the_planet_is_the_run_on_flat_land() {
        use crate::messages::{NetworkAction, PlayerFrameInput};
        use crate::players::game_mode::GameMode;
        use crate::players::{movement::simulate_player_movement, Player};

        let round = rough_land();
        let side = SHEETS.side;
        for (start, along) in [(0, IVec3::X), (0, IVec3::Z), (1, IVec3::Z)] {
            let across = IVec3::new(along.z, 0, along.x);
            let c = SHEETS.centre(start);
            let origin = IVec3::new(c.x, 0, c.y);
            // the sheets met on the way, each with the way to it from the strip
            let mut ways = vec![Seam::IDENTITY];
            for k in 0..4 {
                let way = ways[k];
                let past = origin + along * (side * k as i32 + side / 2);
                let there = way.point(past.as_vec3() + (along.as_vec3() + across.as_vec3()) * 0.5);
                let on = way.point((origin + along * (side * k as i32)).as_vec3());
                let seam = SHEETS
                    .seam_seen_from(on, there.x, there.z)
                    .expect("an edge");
                ways.push(way.then(&seam));
            }
            let way_at = |at: Vec3| {
                let far = (at - origin.as_vec3()).dot(along.as_vec3()) + (side / 2) as f32;
                ways[((far / side as f32).floor() as usize).min(4)]
            };
            let (a, b) = (
                origin - along * (side / 2) - across * 40 + IVec3::Y * 48,
                origin + along * (side * 9 / 2 - 1) + across * 39 + IVec3::Y * 95,
            );
            let (low, high) = (a.min(b), a.max(b));
            let mut flat = ChunkMap::with_loaded_region(low, high);
            for x in low.x..=high.x {
                for z in low.z..=high.z {
                    for y in 60..66 {
                        let at = IVec3::new(x, y, z);
                        let way = way_at(at.as_vec3() + 0.5);
                        if let Some(block) = round.get_block(way.cell(at)) {
                            flat.set_block(at, way.inverse().block(*block));
                        }
                    }
                }
            }
            let mut mine = Player::new(
                1,
                "flat".into(),
                origin.as_vec3() + Vec3::new(0.5, 66.0, 0.5),
                bevy::prelude::Transform::default(),
            );
            mine.game_mode = GameMode::Survival;
            let mut other = mine.clone();
            let toward = (-along.x as f32).atan2(-along.z as f32);
            let (mut crossings, mut steps, mut corners) = (0, 0, 0);
            for tick in 0..20_000u64 {
                let far = (mine.position - origin.as_vec3()).dot(along.as_vec3());
                if far > (4 * side) as f32 + 5.0 {
                    break;
                }
                let aside = (mine.position - origin.as_vec3()).dot(across.as_vec3());
                let lean = 0.4 * (tick as f32 * 0.013).sin();
                let back = (aside * 0.04).clamp(-0.6, 0.6) * if along.x == 1 { 1.0 } else { -1.0 };
                let look = Quat::from_rotation_y(toward + lean + back);
                let mut keys = vec![NetworkAction::MoveForward];
                if tick % 160 < 8 || tick % 97 < 5 {
                    keys.push(NetworkAction::JumpOrFlyUp);
                }
                // the same step from the same place: what the seams add is told apart from the
                // rounding of two long walks
                let way = way_at(mine.position);
                other.position = way.point(mine.position);
                other.velocity = way.way(mine.velocity);
                mine.camera_transform.rotation = look;
                other.camera_transform.rotation = way.rotation() * look;
                let mut crossed = false;
                for (player, world) in [(&mut mine, &flat), (&mut other, &round)] {
                    let input = PlayerFrameInput {
                        delta_ms: 16,
                        inputs: keys.iter().cloned().collect(),
                        camera: player.camera_transform,
                        sim_tick: Some(tick),
                        ..Default::default()
                    };
                    crossed = simulate_player_movement(player, world, &input)
                        .crossed
                        .is_some();
                }
                crossings += usize::from(crossed);
                let way = way_at(mine.position);
                let gap = (other.position - way.point(mine.position)).length();
                steps += 1;
                // the engine moves along x then z: turned by an odd quarter, the corner of a
                // block is met by its other side first
                if gap > 2e-3 && way.quarters() % 2 == 1 {
                    corners += 1;
                    continue;
                }
                assert!(
                    gap < 2e-3,
                    "{along} tick {tick} at {}: {gap}",
                    mine.position
                );
                let speed = (other.velocity - way.way(mine.velocity)).length();
                assert!(
                    speed < 0.02 || way.quarters() % 2 == 1,
                    "{along} tick {tick}: {speed}"
                );
            }
            assert!(corners * 100 < steps, "{along}: {corners} of {steps}");
            assert_eq!(crossings, 4, "{along}: once around");
            assert_eq!(
                ways[4],
                Seam {
                    turn: 0,
                    shift: ways[4].shift
                },
                "back upright"
            );
        }
    }

    #[test]
    fn nobody_comes_into_a_corner() {
        use crate::messages::PlayerFrameInput;
        use crate::players::{movement::simulate_player_movement, Player};
        let world = rough_land();
        let mut player = Player {
            position: Vec3::new(32.0 + 63.0, 70.0, -64.0 + 62.5),
            ..Default::default()
        };
        simulate_player_movement(&mut player, &world, &PlayerFrameInput::default());
        let (gap, _) = SHEETS.corner_gap(player.position.x, player.position.z);
        assert!(gap >= SHEETS.corner - 1e-3, "{gap}");
    }

    #[test]
    fn a_rail_and_a_large_chest_turn_with_the_land() {
        use crate::world::rails::RailShape;
        let seam = Seam {
            turn: 1,
            shift: IVec2::new(64, 32),
        };
        for shape in RailShape::ALL {
            let rail = BlockData {
                level: shape.level(),
                ..BlockData::new(BlockId::Rail, BlockDirection::Front)
            };
            let turned = RailShape::of_level(seam.block(rail).level);
            for end in shape.ends() {
                let side = seam.step(end.side);
                assert!(
                    turned
                        .ends()
                        .iter()
                        .any(|e| e.side == side && e.rise == end.rise),
                    "{shape:?} {turned:?}"
                );
            }
            assert_eq!(seam.inverse().block(seam.block(rail)), rail);
        }
        let chest = BlockData {
            level: super::super::container::joined_level(IVec3::X),
            ..BlockData::new(BlockId::Chest, BlockDirection::Front)
        };
        let turned = seam.block(chest);
        assert_eq!(
            super::super::container::joined_side(&turned),
            Some(IVec3::Z)
        );
        assert_eq!(turned.direction, BlockDirection::Right);
    }

    /// The bug caught: a place given by a command in the void between two sheets.
    #[test]
    fn one_put_anywhere_in_the_map_lands_on_a_sheet() {
        let globes = Globes::of(Some(Sheets::earth()), None);
        let half = EARTH_SIDE as f32 / 2.0;
        for (x, z) in [
            (half + 10.0, 5.0),
            (half + 900.0, 5.0),
            (half + 700.0, half + 800.0),
        ] {
            let at = Vec3::new(x, 70.0, z);
            let landed = globes.landing(at);
            assert!(globes.seam_at(landed).is_none(), "{at} lands at {landed}");
            assert_eq!(landed, globes.landing(landed));
        }
        // a step past an edge is a step onto the next sheet
        let past = Vec3::new(half + 10.0, 70.0, 5.0);
        assert_eq!(globes.landing(past), globes.point(past));
        assert_eq!(Globes::default().landing(past), past);
    }
}
