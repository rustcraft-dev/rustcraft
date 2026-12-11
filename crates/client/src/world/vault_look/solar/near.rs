//! The land around the player of a round Earth, painted finer than its ball (`bake`): a square of
//! `SIDE` texels a side of a few blocks each, laid on the face of the ball the player is over,
//! which follows it. What lies past the chunks shows its shores, its woods and its hills there,
//! and the chunks dissolve into it (`Join`).

use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::futures_lite::future::yield_now;
use bevy::tasks::{block_on, futures_lite::future};
use shared::world::solar::Frame;
use shared::world::{lowest_in_reach, vertical_render_distance, GROUND_SEEN_FROM, SEA_LEVEL};
use shared::CHUNK_SIZE;

use super::bake::{face_of, face_way, maps_of, on_face, EarthLand, Ground, GroundOf};
use super::ball::{BallBakes, DETAIL_SIDE as SIDE};
use crate::frame_work::{self, Work};
use crate::world::chart::Join;
use crate::world::solar::SolarSight;
use crate::world::{granted_render_distance, RenderDistance, ServerRenderDistanceLimit};

/// How many texels there are along a face of the ball, about 4 blocks wide each; or 8, where the
/// chunks are shown about as far as a square of the finer ones goes.
const FINE: i32 = 2048;
const WIDE: i32 = 1024;
const WIDE_FROM: i32 = 41;
/// The square starts at a multiple of this many texels, and moves once the player is as many past
/// the middle it would have.
const STEP: i32 = 64;
/// How many tasks paint it at once, and how many texels each paints before it lets what waits for
/// its thread go first: the chunks are meshed there too.
const PAINTERS: usize = 3;
const PAINTED_AT_ONCE: usize = 64;
/// How high over the sea the player still sees it painted, in blocks.
const HIGHEST: f32 = 1500.;
/// How many squares the mesh of the land has along each side: 4 texels each.
const CELLS: usize = SIDE / 4;

/// Where a square of land lies on the ball: the face, how many texels it has along each side,
/// spread by the angle, and the first one of the square, which may lie past its edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Square {
    face: usize,
    across: i32,
    first: IVec2,
}

impl Square {
    /// The texel of `face` toward `way`.
    fn texel(face: usize, across: i32, way: Vec3) -> Vec2 {
        let angle = on_face(face, way).map(f32::atan) / std::f32::consts::FRAC_PI_4;
        (angle * 0.5 + 0.5) * across as f32
    }

    /// The square for a player over `way`, `across` texels along a face, `shown` so far.
    fn around(way: Vec3, across: i32, shown: Option<Square>) -> Self {
        let middle = |square: &Square| square.first + SIDE as i32 / 2;
        let off = |square: &Square, way: Vec3| {
            let at = Square::texel(square.face, across, way);
            (at - middle(square).as_vec2()).abs().max_element()
        };
        let keeps = |square: &Square| {
            on_face(square.face, way).abs().max_element() < 1.2
                && face_way(square.face, 0., 0.).dot(way) > 0.
        };
        let shown = shown.filter(|square| square.across == across && keeps(square));
        if let Some(square) = shown.filter(|square| off(square, way) < STEP as f32) {
            return square;
        }
        let face = shown.map_or(face_of(way), |square| square.face);
        let at = Square::texel(face, across, way) / STEP as f32;
        Self {
            face,
            across,
            first: at.round().as_ivec2() * STEP - SIDE as i32 / 2,
        }
    }

    /// The way of the texel at `index` of the square.
    fn way(&self, index: usize) -> Vec3 {
        let at = self.first + IVec2::new((index % SIDE) as i32, (index / SIDE) as i32);
        let angle = (at.as_vec2() + 0.5) / self.across as f32 * 2. - 1.;
        let on = angle.map(|angle| (angle * std::f32::consts::FRAC_PI_4).tan());
        face_way(self.face, on.x, on.y)
    }

    /// The index here of the texel at `index` of `other`, if both hold it.
    fn shared_with(&self, other: &Square, index: usize) -> Option<usize> {
        if (self.face, self.across) != (other.face, other.across) {
            return None;
        }
        let at =
            self.first - other.first + IVec2::new((index % SIDE) as i32, (index / SIDE) as i32);
        let held = at.cmpge(IVec2::ZERO).all() && at.cmplt(IVec2::splat(SIDE as i32)).all();
        held.then(|| at.y as usize * SIDE + at.x as usize)
    }

    /// It as `ball.wesl` reads it (`Ball::detail`).
    fn shading(&self) -> Vec4 {
        let first = self.first.as_vec2();
        Vec4::new(first.x, first.y, self.across as f32, self.face as f32 + 1.)
    }
}

/// A square of land painted.
struct Painted {
    square: Square,
    surface: Image,
    height: Image,
    ground: Arc<Vec<Ground>>,
}

/// The square around the player, as it is drawn.
#[derive(Clone, Debug)]
pub struct Detail {
    square: Square,
    pub surface: Handle<Image>,
    pub height: Handle<Image>,
    ground: Arc<Vec<Ground>>,
}

impl Detail {
    pub fn shading(&self) -> Vec4 {
        self.square.shading()
    }
}

/// The land painted around the player, and how the chunks dissolve into it.
#[derive(Resource, Default)]
pub struct NearLand {
    detail: Option<Detail>,
    painting: Option<Work<Painted>>,
    /// The ground it is painted from (`BallBakes::land`).
    of: Option<Arc<EarthLand>>,
    join: Join,
}

impl NearLand {
    pub fn detail(&self) -> Option<&Detail> {
        self.detail.as_ref()
    }

    /// How the chunks dissolve into the far ground, not at all until it is painted.
    pub fn join(&self) -> Join {
        self.join
    }
}

/// Paints `square` of `land`, but for what `known` already has of it.
async fn paint(
    land: Arc<EarthLand>,
    square: Square,
    known: Option<(Square, Arc<Vec<Ground>>)>,
) -> Painted {
    let mut ground = vec![Ground::default(); SIDE * SIDE];
    let mut missing = Vec::new();
    for (index, texel) in ground.iter_mut().enumerate() {
        let before = known.as_ref().and_then(|(before, ground)| {
            square.shared_with(before, index).map(|index| ground[index])
        });
        match before {
            Some(before) => *texel = before,
            None => missing.push(index),
        }
    }
    let share = missing.len().div_ceil(PAINTERS).max(1);
    let painters: Vec<_> = (missing.chunks(share))
        .map(|texels| {
            let (land, texels) = (land.clone(), texels.to_vec());
            frame_work::spawn(async move {
                let mut painted = Vec::with_capacity(texels.len());
                for some in texels.chunks(PAINTED_AT_ONCE) {
                    yield_now().await;
                    painted.extend(some.iter().map(|&at| (at, land.at(square.way(at)))));
                }
                painted
            })
        })
        .collect();
    for painter in painters {
        for (index, texel) in painter.await {
            ground[index] = texel;
        }
    }
    let maps = maps_of(SIDE, ground);
    Painted {
        square,
        surface: maps.surface,
        height: maps.height,
        ground: maps.ground,
    }
}

/// Paints the land around the player of a round Earth, again as it goes, and says how the chunks
/// dissolve into it.
pub fn near_land_system(
    sight: Res<SolarSight>,
    bakes: Res<BallBakes>,
    (distance, limit): (
        Option<Res<RenderDistance>>,
        Option<Res<ServerRenderDistanceLimit>>,
    ),
    mut near: ResMut<NearLand>,
    mut images: ResMut<Assets<Image>>,
) {
    // a page, on its only thread, would be most of a minute at it
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let sight = sight.0.as_ref().filter(|sight| sight.frame == Frame::Earth);
    let sheets = sight.and_then(|sight| sight.solar.land);
    let (Some(sight), Some(sheets), Some(land)) = (sight, sheets, bakes.land()) else {
        if near.of.is_some() {
            *near = NearLand::default();
        }
        return;
    };
    let same = (near.of.as_ref()).is_some_and(|of| Arc::ptr_eq(&of.colours, &land.colours));
    if !same {
        *near = NearLand {
            of: Some(land.clone()),
            ..default()
        };
    }
    let near = &mut *near;
    let distance = granted_render_distance(distance.as_deref(), limit.as_deref()) as i32;
    if let Some(painted) =
        (near.painting.as_mut()).and_then(|painting| block_on(future::poll_once(painting)))
    {
        near.painting = None;
        near.detail = Some(Detail {
            square: painted.square,
            surface: images.add(painted.surface),
            height: images.add(painted.height),
            ground: painted.ground,
        });
    }
    let per_face = (sheets.radius() * std::f64::consts::FRAC_PI_2) as f32;
    near.join = if near.detail.is_some() {
        join(distance, per_face)
    } else {
        Join::default()
    };
    if near.painting.is_some() || sight.eye.y > SEA_LEVEL as f32 + HIGHEST {
        return;
    }
    let across = if distance < WIDE_FROM { FINE } else { WIDE };
    let way = sheets.out(f64::from(sight.eye.x), f64::from(sight.eye.z));
    let shown = near.detail.as_ref().map(|detail| detail.square);
    let square = Square::around(way.as_vec3(), across, shown);
    if shown != Some(square) {
        let known = near.detail.as_ref();
        let known = known.map(|detail| (detail.square, detail.ground.clone()));
        let land = Arc::new(EarthLand {
            wide: per_face / across as f32,
            ..EarthLand::clone(land)
        });
        near.painting = Some(frame_work::spawn(paint(land, square, known)));
    }
}

/// The shortest render distance whose chunks dissolve into the far ground: nearer, they are the
/// land the player stands on.
const SHORTEST: i32 = 4;
/// How far before the last chunks the land is wholly the far ground, in blocks: those of the edge
/// come and go as the player walks.
const MARGIN: f32 = 12.;
/// How wide the band is in which the chunks dissolve, at most, and as a part of how far they go.
const WIDEST: f32 = 160.;
const BAND: f32 = 1. / 3.;
/// How wide the squares are that go at once, in blocks; and how high the world is dissolved
/// seen from above, which leaves what floats over it.
const SQUARE: f32 = 8.;
const TOP: f32 = 240.;

/// How the chunks shown `distance` chunks away dissolve into the far ground, on a ball whose faces
/// are `per_face` blocks across: before where they end aside, and, seen from above, before the ground
/// is no longer sent (`lowest_in_reach`).
pub fn join(distance: i32, per_face: f32) -> Join {
    if distance < SHORTEST {
        return Join::default();
    }
    let end = (distance * CHUNK_SIZE) as f32 - MARGIN;
    let deep = (vertical_render_distance(distance) * CHUNK_SIZE) as f32;
    // whether the ground is sent from higher than the vertical render distance
    let kept = lowest_in_reach(GROUND_SEEN_FROM, distance, 0)
        < GROUND_SEEN_FROM - vertical_render_distance(distance);
    let gone = (GROUND_SEEN_FROM * CHUNK_SIZE) as f32;
    Join::new(
        Vec2::new(end - WIDEST.min(end * BAND), end),
        Vec2::new(0.7, 0.95) * deep,
        if kept {
            Vec2::new(gone - 110., gone)
        } else {
            Vec2::new(-2., -1.) * 1e4
        },
        TOP,
        per_face / SQUARE,
    )
}

/// The mesh of the square: its vertices from 0 to 1 over it, which `ball.wesl` puts on the ball.
pub fn land_mesh() -> Mesh {
    let side = CELLS + 1;
    let at = |index: usize| index as f32 / CELLS as f32;
    let positions: Vec<[f32; 3]> = (0..side * side)
        .map(|index| [at(index % side), at(index / side), 0.])
        .collect();
    let mut indices = Vec::with_capacity(CELLS * CELLS * 6);
    for j in 0..CELLS {
        for i in 0..CELLS {
            let a = (j * side + i) as u32;
            let (b, d) = (a + 1, a + side as u32);
            let c = d + 1;
            // as the faces of `unit_ball`
            indices.extend([a, c, b, a, d, c]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ways all around the ball, along a path over several of its faces and their edges.
    fn path() -> impl Iterator<Item = Vec3> {
        (0..400).map(|step| {
            let (sin, cos) = (step as f32 * 0.02).sin_cos();
            Vec3::new(cos, 0.3 * (step as f32 * 0.05).sin(), sin).normalize()
        })
    }

    #[test]
    fn the_square_of_land_follows_the_player_over_the_edges_of_the_faces() {
        let mut shown = None;
        for way in path() {
            let square = Square::around(way, FINE, shown);
            let at = Square::texel(square.face, FINE, way) - square.first.as_vec2();
            let apart = (at - SIDE as f32 / 2.).abs().max_element();
            assert!(apart < STEP as f32 * 1.5, "{way}: {at}");
            // the texel the player is over leads back to where it is
            let index = at.y as usize * SIDE + at.x as usize;
            assert!(square.way(index).angle_between(way) < 4. / FINE as f32);
            assert_eq!(Square::around(way, FINE, Some(square)), square);
            shown = Some(square);
        }
    }

    #[test]
    fn what_two_squares_share_is_the_same_land() {
        let mut shown: Option<Square> = None;
        let mut shared = 0;
        for way in path() {
            let square = Square::around(way, WIDE, shown);
            if let Some(before) = shown.filter(|before| *before != square) {
                for index in (0..SIDE * SIDE).step_by(997) {
                    if let Some(there) = square.shared_with(&before, index) {
                        shared += 1;
                        assert!(square.way(index).distance(before.way(there)) < 1e-5);
                    }
                }
            }
            shown = Some(square);
        }
        assert!(shared > 0);
    }

    /// Else the ground would go away at once, all the land of a layer of chunks together.
    #[test]
    fn the_land_is_the_far_ground_before_its_chunks_are_no_longer_sent() {
        for distance in SHORTEST..=64 {
            let join = join(distance, 8900.);
            let eye = |y: i32| Vec3::new(0., y as f32, 0.);
            let beyond = (distance * CHUNK_SIZE) as f32;
            assert_eq!(join.gone(eye(100), Vec3::new(beyond, 80., 0.)), 1.);
            for y in SEA_LEVEL..1000 {
                let center = y.div_euclid(CHUNK_SIZE);
                let lowest = lowest_in_reach(center, distance, 0) * CHUNK_SIZE;
                // the sea, and the highest tops
                for ground in [SEA_LEVEL, 200] {
                    let under = Vec3::Y * ground as f32;
                    if ground < lowest {
                        assert_eq!(
                            join.gone(eye(y), under),
                            1.,
                            "{distance}: {ground} from {y}"
                        );
                    }
                }
                // what is around the player stays
                assert_eq!(join.gone(eye(y), eye(y - 20)), 0., "{distance}: {y}");
            }
        }
    }
}
