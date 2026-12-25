//! Bodies: rounded cubes of the world with a gravity of their own, walkable on all six faces
//! (`docs/rfcs/space-floating.md`, section 2).
//!
//! A body is the superellipsoid `|x|⁴ + |y|⁴ + |z|⁴ < h⁴` around the centre of its centre cell,
//! `h` its half size. Its field reaches `REACH_SCALE × h` in the same norm: there the gravity
//! pulls toward the face of the dominant axis of the point from the centre, with the body's
//! strength, full up to `h + 1` and falling linearly to nothing at the reach. A body keeps its
//! current face while that face's axis is at least `STICKY` of the dominant one, so that it does
//! not turn to and fro along an edge. Only arithmetic and square roots: the client and the server
//! compute it bit for bit alike.
//!
//! A worldgen pack may declare bodies of its own (`DeclaredBody`, `docs/rfcs/space-rising.md`,
//! section 2): the server asks them at load and sends them at login, and the engine never makes
//! their blocks.

use std::sync::Arc;

use bevy::math::{IVec2, IVec3, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};

use crate::gravity::{Gravity, Pull};
use crate::world::{BlockId, Solar};
use crate::CHUNK_SIZE;

/// How far a body's field reaches, in its norm, for its half size.
pub const REACH_SCALE: f32 = 1.6;
/// The share of the dominant axis of a point from a body's centre that the axis of its current
/// face must keep for it to keep that face: below it, the dominant face takes it.
pub const STICKY: f32 = 0.8;
/// How far above a body's cells its decorations may rise, and how far under them hang, in
/// blocks: what its boxes of chunks leave room for (`Bodies::chunk_boxes_near`).
const DECOR_ABOVE: i32 = 8;
const DECOR_BELOW: i32 = 4;

/// A rounded cube with a gravity of its own.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Body {
    /// The cell at its centre: its middle is the body's.
    pub centre: IVec3,
    /// Its half size, in blocks: the cells whose centres are nearer than it in its norm are in
    /// it.
    pub half: f32,
    /// The share of the world's gravity it pulls with at full weight.
    pub strength: f32,
    /// Whether it is a ball, `|x|² + |y|² + |z|² < h²` (a planet, `world::solar`), and not a
    /// rounded cube: its norm is then the distance.
    #[serde(default)]
    pub round: bool,
}

/// A body a worldgen pack declares (the mod API's `body`), with its look: the block whose map
/// colour paints it from afar. The pack's `generate` makes its blocks, never the engine.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DeclaredBody {
    pub body: Body,
    pub look: BlockId,
}

/// The fourth power of `v`.
fn fourth(v: f32) -> f32 {
    let square = v * v;
    square * square
}

/// `|x|⁴ + |y|⁴ + |z|⁴`.
pub fn norm4(v: Vec3) -> f32 {
    fourth(v.x) + fourth(v.y) + fourth(v.z)
}

impl Body {
    /// The middle of its centre cell.
    pub fn middle(&self) -> Vec3 {
        self.centre.as_vec3() + 0.5
    }

    /// How far its field reaches, in its norm.
    pub fn reach(&self) -> f32 {
        REACH_SCALE * self.half
    }

    /// How far `point` lies from its middle, in its norm: `h` on its surface.
    pub fn norm(&self, point: Vec3) -> f32 {
        let from = point - self.middle();
        if self.round {
            return from.length();
        }
        norm4(from).sqrt().sqrt()
    }

    /// Whether a point at `from` from its middle lies nearer than `radius`, in its norm.
    fn within(&self, from: Vec3, radius: f32) -> bool {
        if self.round {
            from.length_squared() < radius * radius
        } else {
            norm4(from) < fourth(radius)
        }
    }

    /// Whether the cell `cell` is in it: its centre nearer than `half`.
    pub fn holds_cell(&self, cell: IVec3) -> bool {
        self.within((cell - self.centre).as_vec3(), self.half)
    }

    /// Whether its field holds `point`.
    pub fn reaches(&self, point: Vec3) -> bool {
        self.within(point - self.middle(), self.reach())
    }

    /// The weight of a body whose centre is at `point`, if its field holds it: its strength up
    /// to `half + 1`, falling linearly to 0 at the reach.
    pub fn weight_at(&self, point: Vec3) -> Option<f32> {
        if !self.reaches(point) {
            return None;
        }
        let full = self.half + 1.0;
        let fade = ((self.reach() - self.norm(point)) / (self.reach() - full)).clamp(0.0, 1.0);
        Some(self.strength * fade)
    }

    /// The face a body centred at `point` whose gravity is `current` is pulled toward: `current`
    /// while it pulls toward the middle along an axis at least `STICKY` of the dominant one
    /// (an exact tie among them included); else toward the middle along the dominant axis, the
    /// first of y, x, z among those as large.
    pub fn gravity_at(&self, point: Vec3, current: Gravity) -> Gravity {
        let from = point - self.middle();
        let along = from.abs();
        let dominant = along.max_element();
        if dominant == 0.0 {
            return current;
        }
        let pull = current.pull().as_vec3();
        let axis = pull.abs().dot(along);
        if pull.dot(from) < 0.0 && axis >= STICKY * dominant {
            return current;
        }
        let toward = |step: IVec3, d: f32| {
            Gravity::from_pull(if d > 0.0 { -step } else { step }).unwrap_or(current)
        };
        if along.y == dominant {
            toward(IVec3::Y, from.y)
        } else if along.x == dominant {
            toward(IVec3::X, from.x)
        } else {
            toward(IVec3::Z, from.z)
        }
    }

    /// What pulls a body centred at `point` whose gravity is `current`, if its field holds it.
    pub fn pull_at(&self, point: Vec3, current: Gravity) -> Option<Pull> {
        let weight = self.weight_at(point)?;
        Some(Pull {
            gravity: self.gravity_at(point, current),
            weight,
        })
    }

    /// What pulls a vehicle centred at `point`, if its field holds it: toward the nearest point
    /// of its rounded cube, in a free direction (`docs/rfcs/space-living.md`, 5.1), the length
    /// its weight there (`weight_at`). The direction is against the gradient of
    /// `|x|⁴ + |y|⁴ + |z|⁴`: straight at a face's middle, between two faces over an edge, so
    /// that a ship turns smoothly over it; toward the middle of a ball. None at the very middle.
    pub fn free_pull_at(&self, point: Vec3) -> Option<Vec3> {
        let weight = self.weight_at(point)?;
        let from = point - self.middle();
        let gradient = if self.round { from } else { from * from * from };
        let toward = -gradient.try_normalize()?;
        Some(toward * weight)
    }

    /// The lowest cell of it in the column `(x, z)`, if it has some there.
    pub fn lowest_cell(&self, x: i32, z: i32) -> Option<i32> {
        let (dx, dz) = ((x - self.centre.x) as f32, (z - self.centre.z) as f32);
        if self.round {
            let left = self.half * self.half - dx * dx - dz * dz;
            // the largest k with k² < left
            return (left > 0.0).then(|| self.centre.y - (left.sqrt().ceil() as i32 - 1));
        }
        let left = fourth(self.half) - fourth(dx) - fourth(dz);
        if left <= 0.0 {
            return None;
        }
        // the largest k with k⁴ < left
        let mut k = left.sqrt().sqrt().floor();
        while k > 0.0 && fourth(k) >= left {
            k -= 1.0;
        }
        Some(self.centre.y - k as i32)
    }

    /// The cells it may hold, from the lowest corner to the highest, both included.
    pub fn cell_bounds(&self) -> (IVec3, IVec3) {
        let half = self.half.ceil() as i32;
        (self.centre - half, self.centre + half)
    }
}

/// The bodies of a world, as `ChunkMap` holds them: some given one by one (the tests), those
/// the worldgen packs declare (`with_declared`), and the planets of its solar system. None until
/// the server or the client sets them.
#[derive(Clone, Default)]
pub struct Bodies {
    given: Arc<[Body]>,
    declared: Arc<[DeclaredBody]>,
    /// The solar system, whose planets are bodies too, at their homes (`world::solar`).
    solar: Option<Arc<Solar>>,
}

impl std::fmt::Debug for Bodies {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Bodies({} given, {} declared)",
            self.given.len(),
            self.declared.len()
        )
    }
}

impl Bodies {
    /// The bodies `given`.
    pub fn new(given: Vec<Body>) -> Self {
        Self {
            given: given.into(),
            ..Self::default()
        }
    }

    /// These bodies, with `declared` in place of those the packs declared before.
    pub fn with_declared(self, declared: Vec<DeclaredBody>) -> Self {
        Self {
            declared: declared.into(),
            ..self
        }
    }

    /// These bodies, with the planets of `solar` in place of those there were.
    pub fn with_solar(self, solar: Option<Solar>) -> Self {
        Self {
            solar: solar.map(Arc::new),
            ..self
        }
    }

    /// Makes the Earth of the solar system, if there is one, that of the sheets `land`
    /// (`Solar::land`).
    pub(crate) fn set_land(&mut self, land: Option<crate::world::Sheets>) {
        if let Some(solar) = &mut self.solar {
            if solar.land != land {
                Arc::make_mut(solar).land = land;
            }
        }
    }

    pub fn solar(&self) -> Option<&Arc<Solar>> {
        self.solar.as_ref()
    }

    /// Makes `stations` those of the solar system, if there is one and they differ: a new
    /// `Arc` of it then, so that what kept the one before keeps it as it was.
    pub(crate) fn set_stations(&mut self, stations: &[crate::world::solar::Station]) {
        if let Some(solar) = &mut self.solar {
            if solar.stations != stations {
                Arc::make_mut(solar).stations = stations.to_vec();
            }
        }
    }

    /// The bodies the worldgen packs declared, in their order, with their looks.
    pub fn declared(&self) -> &[DeclaredBody] {
        &self.declared
    }

    /// The bodies given, declared and the planets, in that order.
    fn listed(&self) -> impl Iterator<Item = &Body> {
        self.given
            .iter()
            .chain(self.declared.iter().map(|declared| &declared.body))
            .chain(
                self.solar
                    .iter()
                    .flat_map(|solar| &solar.planets)
                    // the ground of the others is flat sheets (`globe`)
                    .filter(|planet| planet.sheets.is_none())
                    .map(|planet| &planet.body),
            )
    }

    /// Whether some body's field holds `point`.
    pub fn may_reach(&self, point: Vec3) -> bool {
        self.reaching(point).is_some() || self.sheets_pull(point).is_some()
    }

    /// What pulls at `point` over the sheets of a planet whose ground is some (`globe`).
    fn sheets_pull(&self, point: Vec3) -> Option<Pull> {
        let solar = self.solar.as_ref()?;
        solar
            .planets
            .iter()
            .find_map(|planet| planet.sheets_pull(point))
    }

    /// The body whose field holds `point`, if any: the first given, then the first declared,
    /// then the first planet.
    pub fn reaching(&self, point: Vec3) -> Option<Body> {
        self.listed().find(|body| body.reaches(point)).copied()
    }

    /// What pulls a body centred at `point` whose gravity is `current`, if a body's field holds
    /// it (`Body::pull_at`).
    pub fn pull(&self, point: Vec3, current: Gravity) -> Option<Pull> {
        if let Some(pull) = self.sheets_pull(point) {
            return Some(pull);
        }
        self.reaching(point)?.pull_at(point, current)
    }

    /// What pulls a vehicle centred at `point`, if a body's field holds it: toward that body's
    /// rounded cube in a free direction, as long as its weight there (`Body::free_pull_at`).
    pub fn free_pull(&self, point: Vec3) -> Option<Vec3> {
        if let Some(pull) = self.sheets_pull(point) {
            return Some(pull.gravity.pull().as_vec3() * pull.weight);
        }
        self.reaching(point)?.free_pull_at(point)
    }

    /// The bodies that may have a cell or a field in the columns from `min` to `max` (x and z,
    /// both included), in a fixed order.
    pub fn near(&self, min: IVec2, max: IVec2) -> Vec<Body> {
        self.listed()
            .filter(|body| {
                let reach = body.reach().ceil() as i32;
                let centre = body.centre.xz();
                (centre + reach).cmpge(min).all() && (centre - reach).cmple(max).all()
            })
            .copied()
            .collect()
    }

    /// The lowest cell of a body in the column `(x, z)`, if one has a cell there: its shadow,
    /// which the light of the sky passes (`client::world::rendering::lighting`).
    pub fn lowest_cell(&self, x: i32, z: i32) -> Option<i32> {
        let column = IVec2::new(x, z);
        self.near(column, column)
            .iter()
            .filter_map(|body| body.lowest_cell(x, z))
            .min()
    }

    /// The boxes of chunks, lowest and highest corners, that hold the cells of the bodies whose
    /// columns lie within `horizontal` chunks of the chunk column `center`, along x and z, their
    /// decorations included (`DECOR_ABOVE`, `DECOR_BELOW`), then the cubes one builds in of the
    /// orbital stations (`solar::station::build_cube`), in a fixed order.
    pub fn chunk_boxes_near(&self, center: IVec2, horizontal: i32) -> Vec<(IVec3, IVec3)> {
        let min = (center - horizontal) * CHUNK_SIZE;
        let max = (center + horizontal + 1) * CHUNK_SIZE - 1;
        let chunk = |cell: IVec3| cell.div_euclid(IVec3::splat(CHUNK_SIZE));
        let stations = self.solar.iter().flat_map(|solar| &solar.stations);
        self.near(min, max)
            .iter()
            .map(|body| {
                let (low, high) = body.cell_bounds();
                (low - IVec3::Y * DECOR_BELOW, high + IVec3::Y * DECOR_ABOVE)
            })
            .chain(stations.map(|station| crate::world::solar::station::build_cube(station.alcove)))
            .map(|(low, high)| (chunk(low), chunk(high)))
            .filter(|(low, high)| {
                (high.xz() - center).cmpge(IVec2::splat(-horizontal)).all()
                    && (low.xz() - center).cmple(IVec2::splat(horizontal)).all()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body() -> Body {
        Body {
            centre: IVec3::new(10, 200, -30),
            half: 12.0,
            strength: 0.5,
            round: false,
        }
    }

    /// The middle of `body` plus `offset`.
    fn at(body: &Body, offset: Vec3) -> Vec3 {
        body.middle() + offset
    }

    #[test]
    fn the_dominant_face_pulls_toward_the_middle() {
        let body = body();
        let h = body.half;
        for (offset, face) in [
            (Vec3::new(1.0, h, -2.0), Gravity::Down),
            (Vec3::new(1.0, -h, 2.0), Gravity::Up),
            (Vec3::new(h, 3.0, 2.0), Gravity::West),
            (Vec3::new(-h, -3.0, 2.0), Gravity::East),
            (Vec3::new(2.0, 3.0, h), Gravity::North),
            (Vec3::new(2.0, 3.0, -h), Gravity::South),
        ] {
            // from any current gravity whose axis is not near as large
            for current in Gravity::ALL {
                let pull = body.pull_at(at(&body, offset), current).unwrap();
                assert_eq!(pull.gravity, face, "{offset} from {current:?}");
            }
        }
    }

    /// The bug caught: a vehicle over an edge of a body pulled toward one face, then snapped to
    /// the next (`docs/rfcs/space-living.md`, 5.1), or a vehicle over a face pulled askew.
    #[test]
    fn a_vehicle_is_pulled_straight_at_a_face_and_turns_smoothly_over_an_edge() {
        let body = body();
        let h = body.half;
        let top = at(&body, Vec3::new(0.0, h + 2.0, 0.0));
        let over_top = body.free_pull_at(top).unwrap();
        assert!(
            over_top.normalize().abs_diff_eq(Vec3::NEG_Y, 1e-5),
            "{over_top}"
        );
        let weight = body.weight_at(top).unwrap();
        assert!(
            (over_top.length() - weight).abs() < 1e-5,
            "as heavy as a player"
        );
        // walking the pull from over the top face to over the east face, along the edge
        let mut last = Vec3::NEG_Y;
        for step in 0..=20 {
            let angle = std::f32::consts::FRAC_PI_2 * step as f32 / 20.0;
            let offset = Vec3::new(angle.sin(), angle.cos(), 0.0) * (h + 3.0);
            let pull = body.free_pull_at(at(&body, offset)).unwrap().normalize();
            assert!(pull.dot(offset) < 0.0, "toward the body at {offset}");
            assert!(
                pull.dot(last) > 0.9,
                "no snap at {offset}: {last} -> {pull}"
            );
            last = pull;
        }
        assert!(
            last.abs_diff_eq(Vec3::NEG_X, 1e-5),
            "over the east face: {last}"
        );
        let far = at(&body, Vec3::Y * body.reach() * 1.01);
        assert!(body.free_pull_at(far).is_none(), "out of its field");
        let bodies = Bodies::new(vec![body]);
        assert_eq!(bodies.free_pull(far), None);
        assert!(bodies
            .free_pull(at(&body, Vec3::new(0.0, h + 2.0, 0.0)))
            .is_some());
    }

    #[test]
    fn an_exact_tie_keeps_the_current_face_and_a_near_one_too() {
        let body = body();
        let edge = at(&body, Vec3::new(9.0, 9.0, 0.0));
        assert_eq!(body.gravity_at(edge, Gravity::Down), Gravity::Down);
        assert_eq!(body.gravity_at(edge, Gravity::West), Gravity::West);
        // clearly past the edge, the dominant face takes it
        let past = at(&body, Vec3::new(9.0, 9.0 * STICKY - 0.5, 0.0));
        assert_eq!(body.gravity_at(past, Gravity::Down), Gravity::West);
        // a face that does not pull toward the middle is never kept
        assert_eq!(body.gravity_at(edge, Gravity::Up), Gravity::Down);
        assert_eq!(body.gravity_at(edge, Gravity::North), Gravity::Down);
    }

    #[test]
    fn the_weight_is_full_up_to_the_surface_and_falls_to_nothing_at_the_reach() {
        let body = body();
        let full = body.strength;
        for direction in [Vec3::Y, Vec3::NEG_X, Vec3::new(1.0, 1.0, 1.0).normalize()] {
            // inside and on the surface, a body standing there included
            for norm in [0.5, body.half / 2.0, body.half, body.half + 1.0 - 1e-3] {
                let point = at(&body, direction * norm / body.norm(at(&body, direction)));
                assert_eq!(body.weight_at(point), Some(full), "{direction} {norm}");
            }
            let toward = |norm: f32| {
                body.weight_at(at(
                    &body,
                    direction * norm / body.norm(at(&body, direction)),
                ))
            };
            // lighter and lighter going out
            let steps: Vec<f32> = (0..=10)
                .map(|i| {
                    body.half + 1.0 + (body.reach() - body.half - 1.0) * i as f32 / 10.0 - 1e-3
                })
                .collect();
            let weights: Vec<f32> = steps.iter().map(|&n| toward(n).unwrap()).collect();
            assert!(weights.windows(2).all(|w| w[1] < w[0]), "{weights:?}");
            assert!(*weights.last().unwrap() < 0.01 * full);
            // nothing beyond the reach
            assert_eq!(toward(body.reach() + 1e-2), None);
        }
    }

    #[test]
    fn the_cells_of_a_body_are_a_rounded_cube_and_its_columns_end_at_their_lowest_cell() {
        let body = body();
        assert!(body.holds_cell(body.centre));
        let h = body.half as i32;
        assert!(body.holds_cell(body.centre + IVec3::Y * (h - 1)));
        assert!(!body.holds_cell(body.centre + IVec3::Y * h));
        // its corners are rounded off
        assert!(!body.holds_cell(body.centre + IVec3::splat(h - 1)));
        for dx in -h..=h {
            for dz in -h..=h {
                let (x, z) = (body.centre.x + dx, body.centre.z + dz);
                let lowest = body.lowest_cell(x, z);
                let cells: Vec<i32> = (body.centre.y - h..=body.centre.y + h)
                    .filter(|&y| body.holds_cell(IVec3::new(x, y, z)))
                    .collect();
                assert_eq!(lowest, cells.first().copied(), "{dx} {dz}");
            }
        }
    }

    #[test]
    fn declared_bodies_pull_beside_the_given_ones_and_a_new_list_replaces_the_old() {
        let given = body();
        let moon = Body {
            centre: IVec3::new(800, 4200, -300),
            half: 192.0,
            strength: 0.4,
            round: false,
        };
        let declared = |body| DeclaredBody {
            body,
            look: BlockId::Stone,
        };
        let bodies = Bodies::new(vec![given]).with_declared(vec![declared(moon)]);
        let over = |body: Body| body.middle() + Vec3::Y * (body.half + 0.5);
        // both pull, each where its field reaches
        assert_eq!(bodies.reaching(over(moon)), Some(moon));
        assert!(bodies.may_reach(over(moon)));
        assert_eq!(bodies.reaching(over(given)), Some(given));
        assert_eq!(bodies.declared(), &[declared(moon)]);
        let column = moon.centre.xz();
        assert!(bodies.near(column, column).contains(&moon));
        assert_eq!(
            bodies.lowest_cell(column.x, column.y),
            moon.lowest_cell(column.x, column.y)
        );
        // declared again, the old ones are gone, the given kept
        let again = bodies.with_declared(Vec::new());
        assert_eq!(again.reaching(over(moon)), None);
        assert!(!again.may_reach(over(moon)));
        assert_eq!(again.reaching(over(given)), Some(given));
    }
}
