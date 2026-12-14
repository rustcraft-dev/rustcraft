//! The picture of a round world (`docs/rfcs/round-earth.md`, section 2). The blocks, the bodies
//! and the camera stay in the flat sheets of the map (`shared::world::globe`); what is drawn is
//! put at its place on the ball, as the camera sees it: for a camera at `c`, through the *chart*
//! of `c`, the similarity that takes the ball to the map and leaves `c` and what is near it where
//! they are.
//!
//! The place on the ball of each column comes from a table (`Ball`, `Sheets::nodes`), read the
//! same way by the shader of the chunks (`chart.wgsl`), which bends each of their vertices, and by
//! the CPU, which moves everything else as it is drawn (`bend_the_bodies`): the transform of each
//! thing of the world is put in the chart just before Bevy reads the transforms, and given back
//! right after, so that nothing but the picture knows of it.
//!
//! A world that is not round has no chart: nothing here runs but the test of that.

use std::sync::Arc;

use bevy::asset::{load_embedded_asset, RenderAssetUsages};
use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::camera::visibility::NoAutoAabb;
use bevy::ecs::entity::EntityHashMap;
use bevy::gizmos::{GizmoAsset, GizmoHandles, GizmoMeshSystems};
use bevy::math::{DMat3, DQuat, DVec3, Vec3A};
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, ShaderType, TextureDimension, TextureFormat};
use bevy::render::storage::ShaderBuffer;
use shared::world::{Globes, Seam, Sheets};

use crate::camera::CameraController;
use crate::portal::PortalCamera;
use crate::shader_assets::embed_shader;
use crate::state::{GameSet, GameState};
use crate::world::rendering::MeshTriangles;
use crate::world::vault_look::solar::near::NearLand;
use crate::world::{ChunkMaterial, ClientWorldMap, GlobalMaterial, MaterialResource};

/// How wide the squares of the table are, in blocks: an arc of the ball is drawn as its chord
/// over each, 2 hundredths of a block under it at the most.
const WIDE_STEP: i32 = 32;
const FINE_STEP: i32 = 8;
/// The sheets narrower than this have the fine one.
const FINE_UNDER: i32 = 2048;

/// What stands where its `Transform` says in the picture, on the ball or not: the sky, the
/// cameras, the chunks, which have a way of their own (`OnBall`), and what is not in the world (the
/// picture of the render scale, the scene of a menu).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Unbent;

/// The table of a ball: for each face, the places on it of the nodes of a grid over its sheet.
#[derive(Debug)]
pub struct Ball {
    pub sheets: Sheets,
    /// The squares along a side of a sheet, and how wide they are.
    cells: i32,
    step: f64,
    /// The nodes, by face, z, then x (`Sheets::nodes`).
    nodes: Vec<Vec4>,
}

/// A place on the table: where its column is on the ball, at the height of the sea, how that
/// goes along the x of its sheet, and the scale there.
struct Place {
    at: DVec3,
    along: DVec3,
    scale: f64,
}

impl Place {
    /// How the map's axes lie on the ball, as the table has it.
    fn turn(&self) -> DQuat {
        let out = self.at.normalize();
        let x = (self.along - out * self.along.dot(out)).normalize();
        DQuat::from_mat3(&DMat3::from_cols(x, out, x.cross(out)))
    }
}

impl Ball {
    pub fn new(sheets: Sheets) -> Self {
        shared::perf_scope!("client.chart.table");
        let step = if sheets.side < FINE_UNDER {
            FINE_STEP
        } else {
            WIDE_STEP
        };
        let cells = sheets.side / step;
        Self {
            sheets,
            cells,
            step: f64::from(step),
            nodes: sheets.nodes(cells),
        }
    }

    /// The place of the column `(x, z)`, on its own sheet.
    fn place(&self, x: f64, z: f64) -> Place {
        let face = self.sheets.face_of(x as f32, z as f32);
        let corner = (self.sheets.centre(face) - self.sheets.half()).as_dvec2();
        let at = (bevy::math::DVec2::new(x, z) - corner) / self.step;
        let cell = at
            .floor()
            .as_ivec2()
            .clamp(IVec2::ZERO, IVec2::splat(self.cells - 1));
        let f = at - cell.as_dvec2();
        let width = self.cells + 1;
        let node = |i: i32, j: i32| {
            let index = (face as i32 * width + cell.y + j) * width + cell.x + i;
            self.nodes[index as usize].as_dvec4()
        };
        let (a, b, c, d) = (node(0, 0), node(1, 0), node(0, 1), node(1, 1));
        let near = a.lerp(b, f.x);
        let far = c.lerp(d, f.x);
        let mean = near.lerp(far, f.y);
        Place {
            at: mean.truncate(),
            along: (b - a).lerp(d - c, f.y).truncate(),
            scale: mean.w,
        }
    }

    /// The table as the shader reads it: a texel a node, a layer a face.
    fn image(&self) -> Image {
        let side = (self.cells + 1) as u32;
        let data = self.nodes.iter().flat_map(|node| node.to_array());
        Image::new(
            Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 6,
            },
            TextureDimension::D2,
            data.flat_map(f32::to_le_bytes).collect(),
            TextureFormat::Rgba32Float,
            RenderAssetUsages::RENDER_WORLD,
        )
    }
}

/// The chart of a camera over a round world.
#[derive(Clone, Debug)]
pub struct Chart {
    ball: Arc<Ball>,
    /// Where the camera is in the map, and the face whose sheet it is on.
    centre: Vec3,
    pub face: usize,
    /// Its column on the ball, as the table has it, and the scale there.
    place: DVec3,
    scale: f64,
    /// From the ways of the ball to those of the map.
    turn: DQuat,
}

impl Chart {
    pub fn new(ball: Arc<Ball>, centre: Vec3) -> Self {
        let sheets = &ball.sheets;
        // (a camera held a little past the edge its player is about to cross)
        let seam = sheets.seam(centre.x, centre.z);
        let own = seam.map_or(centre, |seam| seam.point(centre)).as_dvec3();
        let place = ball.place(own.x, own.z);
        let (turn, _) = sheets.lay(own.x, own.z);
        let back = seam.map_or(Quat::IDENTITY, |seam| seam.rotation().inverse());
        Self {
            face: sheets.face_of(centre.x, centre.z),
            centre,
            place: place.at,
            scale: place.scale,
            turn: back.as_dquat() * turn.inverse(),
            ball,
        }
    }

    pub fn sheets(&self) -> &Sheets {
        &self.ball.sheets
    }

    /// The middle of the ball, and its radius at the height of the sea, in the picture.
    pub fn globe(&self) -> (Vec3, f32) {
        let lift = self.lift(0.0, f64::from(self.sheets().sea));
        let middle = self.turn * (-self.place / self.scale);
        (
            self.centre + middle.as_vec3(),
            (self.sheets().radius() * lift.exp() / self.scale) as f32,
        )
    }

    /// From the ways of the ball to those of the picture.
    pub fn turn(&self) -> Quat {
        self.turn.as_quat()
    }

    /// The exponent of how much farther out than the camera is the height `y` where the scale is
    /// `by` more than the camera's.
    fn lift(&self, by: f64, y: f64) -> f64 {
        let (sea, eye) = (f64::from(self.sheets().sea), f64::from(self.centre.y));
        ((y - eye) * (self.scale + by) + (eye - sea) * by) / self.sheets().radius()
    }

    /// Where a point of the map stands in the picture, the way its axes are turned there, and how
    /// wide a block is.
    fn pose(&self, at: Vec3, exact: bool) -> Option<(Vec3, DQuat, f64)> {
        let sheets = self.sheets();
        if !sheets.holds(at) {
            return None;
        }
        let seam = sheets.seam(at.x, at.z);
        let own = seam.map_or(at, |seam| seam.point(at)).as_dvec3();
        let place = self.ball.place(own.x, own.z);
        let lift = self.lift(place.scale - self.scale, own.y);
        let from = (place.at - self.place) + place.at * lift.exp_m1();
        let mut turn = if exact {
            sheets.lay(own.x, own.z).0
        } else {
            place.turn()
        };
        if let Some(seam) = seam {
            turn *= seam.rotation().as_dquat();
        }
        Some((
            (self.centre.as_dvec3() + self.turn * from / self.scale).as_vec3(),
            self.turn * turn,
            place.scale / self.scale * lift.exp(),
        ))
    }

    /// Where what stands at `at` in the map is drawn.
    pub fn point(&self, at: Vec3) -> Vec3 {
        self.pose(at, false).map_or(at, |(at, ..)| at)
    }

    /// How what stands so in the map is drawn.
    pub fn transform(&self, known: &Transform) -> Transform {
        match self.pose(known.translation, true) {
            Some((translation, turn, scale)) => Transform {
                translation,
                rotation: (turn.as_quat() * known.rotation).normalize(),
                scale: known.scale * scale as f32,
            },
            None => *known,
        }
    }

    /// How the box of half sides `half` around `middle`, a place in the map, is drawn: the place
    /// of what is laid from `middle`, close enough to cull it, and how much larger than itself
    /// the box is to hold it all.
    fn placed(&self, middle: Vec3, half: f32) -> Option<(Transform, f32)> {
        let (translation, turn, scale) = self.pose(middle, false)?;
        let radius = self.sheets().radius() as f32;
        // how far its corners are from where the map is even, and what it moves by before it is
        // placed again (`ON_BALL_STALE`)
        let slack = half * half / radius * (half / radius).exp() + 4.0;
        Some((
            Transform {
                translation,
                rotation: turn.as_quat().normalize(),
                scale: Vec3::splat(scale as f32),
            },
            slack / scale.min(1.0) as f32,
        ))
    }
}

/// The chart of the camera of the world, if it is over a round one: how everything of the map is
/// drawn. As of the frame before until the transforms are read (`bend_the_bodies`).
#[derive(Resource, Default)]
pub struct WorldChart {
    chart: Option<Chart>,
    balls: Vec<Arc<Ball>>,
    /// The way from the sheet of each face to the land the maps of the ground are painted on
    /// (`on_the_maps`).
    maps: [Seam; 6],
}

impl WorldChart {
    pub fn get(&self) -> Option<&Chart> {
        self.chart.as_ref()
    }

    /// The chart of the camera at `eye`, for what is placed on the screen before `look` finds it
    /// for the frame.
    pub fn seen_from(&self, eye: Vec3) -> Option<Chart> {
        let chart = self.chart.as_ref()?;
        let over_it = chart.sheets().holds(eye);
        over_it.then(|| Chart::new(chart.ball.clone(), eye))
    }

    /// The way from the column `(x, z)` to its place on the maps of the ground around the player
    /// that are wrapped around (the climate, the tint of the water): one flat land, on which the
    /// sheet of the player lies as it did when the player came to it, so that walking over an edge
    /// moves nothing that is painted on them, and the sheets beside it unfolded around it.
    pub fn on_the_maps(&self, x: f32, z: f32) -> Seam {
        self.chart.as_ref().map_or(Seam::IDENTITY, |chart| {
            self.maps[chart.sheets().face_of(x, z)]
        })
    }

    /// `on_the_maps` of each sheet.
    pub fn maps(&self) -> [Seam; 6] {
        self.maps
    }

    /// `on_the_maps` of the sheet of the camera, and of the land around it unfolded.
    pub fn home(&self) -> Seam {
        let chart = self.chart.as_ref();
        chart.map_or(Seam::IDENTITY, |chart| self.maps[chart.face])
    }

    /// Looks from `eye` over the round worlds `globes`.
    fn look(&mut self, globes: &Globes, eye: Option<Vec3>) {
        let here = eye.and_then(|eye| Some((eye, *globes.at(eye)?)));
        let Some((eye, sheets)) = here else {
            if self.chart.is_some() {
                self.chart = None;
                self.maps = default();
            }
            if globes.is_empty() {
                self.balls.clear();
            }
            return;
        };
        let ball = match self.balls.iter().find(|ball| ball.sheets == sheets) {
            Some(ball) => ball.clone(),
            None => {
                // (of a world left, they would pile up)
                self.balls
                    .retain(|ball| globes.iter().any(|of| *of == ball.sheets));
                self.balls.push(Arc::new(Ball::new(sheets)));
                self.balls[self.balls.len() - 1].clone()
            }
        };
        let chart = Chart::new(ball, eye);
        let before = self
            .chart
            .as_ref()
            .filter(|before| *before.sheets() == sheets)
            .map(|before| before.face);
        if before != Some(chart.face) {
            let home = before.map_or(Seam::IDENTITY, |_| self.maps[chart.face]);
            self.maps = std::array::from_fn(|face| {
                let over = sheets.seam_between(face, chart.face);
                over.map_or(home, |over| over.then(&home))
            });
        }
        self.chart = Some(chart);
    }
}

/// `ChartAt` in `chart.wgsl`: the chart of a camera.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
struct ChartAt {
    /// Where the camera is in the map, and the scale there.
    centre: Vec4,
    /// Where it is on the ball, in two parts, for what lies near it to be told from it finely.
    place: Vec4,
    place_rest: Vec4,
    /// From the ball to the picture.
    x: Vec4,
    y: Vec4,
    z: Vec4,
}

/// How the chunks dissolve into the far ground (`vault_look::solar::near`), square by square, the
/// more the farther: `Join` in `chart.wgsl`. Not at all by default.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct Join {
    /// How far aside from the camera they start to go, and all are gone, then how far under it.
    reach: Vec4,
    /// The heights of the camera between which those under it go, the height over which none
    /// does, and how many squares there are along a face of the ball.
    from: Vec4,
}

impl Join {
    pub fn new(aside: Vec2, under: Vec2, from: Vec2, top: f32, squares: f32) -> Self {
        Self {
            reach: Vec4::new(aside.x, aside.y, under.x, under.y),
            from: Vec4::new(from.x, from.y, top, squares.round()),
        }
    }

    /// How much of the chunks is gone at `at` seen from `eye`, both in the picture: `gone` in
    /// `chart.wgsl`.
    #[cfg(test)]
    pub fn gone(&self, eye: Vec3, at: Vec3) -> f32 {
        use crate::world::celestial::smoothstep;
        if self.reach.y <= 0.0 {
            return 0.0;
        }
        let aside = smoothstep(self.reach.x, self.reach.y, (at - eye).xz().length());
        if at.y > self.from.z {
            return aside;
        }
        let under = smoothstep(self.reach.z, self.reach.w, eye.y - at.y);
        aside.max(under * smoothstep(self.from.x, self.from.y, eye.y))
    }

    /// Whether some of what lies within `radius` of `at` may be gone.
    fn cuts(&self, eye: Vec3, at: Vec3, radius: f32) -> bool {
        self.reach.y > 0.0
            && ((at - eye).xz().length() + radius > self.reach.x
                || (eye.y > self.from.x && eye.y - at.y + radius > self.reach.z))
    }
}

/// `ChartShading` in `chart.wgsl`.
#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct ChartShading {
    now: ChartAt,
    /// That of the frame before, for the motion of what is drawn.
    before: ChartAt,
    /// The first column of the sheet of each face.
    corners: [Vec4; 6],
    /// The way from each to the sheet of the camera, unfolded, and from there to the maps of the ground
    /// (`WorldChart::home`): the first column of a quarter turn, then a step.
    unfold: [Vec4; 6],
    home: Vec4,
    /// The width of a square of the table, the squares along a side, the radius of the ball and
    /// the height of the sea on it.
    ball: Vec4,
    join: Join,
}

fn chart_at(chart: &Chart) -> ChartAt {
    let high = chart.place.as_vec3();
    let turn = DMat3::from_quat(chart.turn) * (1.0 / chart.scale);
    let column = |column: DVec3| column.as_vec3().extend(0.0);
    ChartAt {
        centre: chart.centre.extend(chart.scale as f32),
        place: high.extend(0.0),
        place_rest: column(chart.place - high.as_dvec3()),
        x: column(turn.x_axis),
        y: column(turn.y_axis),
        z: column(turn.z_axis),
    }
}

/// The way `seam` as the shaders read it: the first column of a quarter turn, then a step.
pub fn way(seam: &Seam) -> Vec4 {
    let (x, step) = (seam.way(Vec3::X), seam.point(Vec3::ZERO));
    Vec4::new(x.x.round(), x.z.round(), step.x, step.z)
}

impl ChartShading {
    fn of(now: &WorldChart, chart: &Chart, before: Option<ChartAt>, join: Join) -> Self {
        let sheets = chart.sheets();
        let at = chart_at(chart);
        Self {
            now: at,
            before: before.unwrap_or(at),
            corners: std::array::from_fn(|face| {
                let corner = (sheets.centre(face) - sheets.half()).as_vec2();
                Vec4::new(corner.x, corner.y, 0.0, 0.0)
            }),
            unfold: std::array::from_fn(|face| {
                way(&sheets
                    .seam_between(face, chart.face)
                    .unwrap_or(Seam::IDENTITY))
            }),
            home: way(&now.home()),
            ball: Vec4::new(
                chart.ball.step as f32,
                chart.ball.cells as f32,
                sheets.radius() as f32,
                sheets.sea as f32,
            ),
            join,
        }
    }
}

pub fn new_chart_buffer() -> ShaderBuffer {
    ShaderBuffer::from(ChartShading::default())
}

/// What tells the shader of the chunks where on the sheets the mesh of a chunk entity lies, from
/// the block `origin` (`on_sheet` in `chart.wgsl`): its face, then the place of its origin from
/// the corner of the sheet, in 32 blocks; 0 for what is drawn where its transform says. The
/// origin of a group of liquids may lie a little before the corner.
fn tag_of(sheets: &Sheets, origin: IVec3, middle: Vec3) -> MeshTag {
    let face = sheets.face_of(middle.x, middle.z);
    let corner = sheets.centre(face) - sheets.half();
    let at = (origin.xz() - corner) / 32 + 2;
    let up = origin.y / 32 + 1024;
    MeshTag(face as u32 | (at.x as u32) << 3 | (at.y as u32) << 12 | (up as u32) << 21)
}

/// Whether a chunk entity is drawn with `GlobalMaterial::Blocks` in place of `OpaqueBlocks`, as it
/// dissolves into the far ground.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Cut(bool);

/// A chunk entity of a round world, whose vertices the shader bends: its `Transform` is only
/// about where it is drawn, for what culls it.
#[derive(Component, Clone, Copy, Debug)]
#[require(Cut)]
pub struct OnBall {
    /// The block its vertices are placed from.
    pub origin: IVec3,
    /// The box that holds them, from there.
    bounds: Aabb,
    /// Where the camera was when it was placed.
    from: Vec3,
}

/// The parts of the radius of the ball the camera goes before the chunks are placed again: what
/// is drawn a distance away moved by as small a part of it.
const ON_BALL_STALE: f32 = 1.0 / 350.0;

impl Chart {
    /// How the chunk entity whose vertices lie in `bounds` from the block `origin` is drawn: its
    /// place in the picture and the box to cull it by; none out of the world of the chart.
    pub fn chunk(&self, origin: IVec3, bounds: Aabb) -> Option<(Transform, Aabb, MeshTag, OnBall)> {
        let middle = origin.as_vec3() + Vec3::from(bounds.center);
        let (placed, slack) = self.placed(middle, bounds.half_extents.length())?;
        let transform = placed * Transform::from_translation(-Vec3::from(bounds.center));
        Some((
            transform,
            Aabb {
                center: bounds.center,
                half_extents: bounds.half_extents + Vec3A::splat(slack),
            },
            tag_of(self.sheets(), origin, middle),
            OnBall {
                origin,
                bounds,
                from: self.centre,
            },
        ))
    }

    /// The group of chunks the camera is in as the land of the group `group` sees it: its own
    /// place in the frame of `group`, the ground in between taken as flat.
    pub fn eye_from(&self, middle: Vec3) -> Option<Vec3> {
        let (at, turn, scale) = self.pose(middle, false)?;
        let away = turn.as_quat().inverse() * (self.centre - at);
        Some(middle + away / scale as f32)
    }
}

/// Finds the chart of the camera where it draws from, and tells the shader of it.
fn look_at_the_ball(
    mut world_chart: ResMut<WorldChart>,
    map: Res<ClientWorldMap>,
    cameras: Query<(&Transform, Has<CameraController>), (With<Camera3d>, Without<PortalCamera>)>,
    (materials, near): (Res<MaterialResource>, Option<Res<NearLand>>),
    mut chunk_materials: ResMut<Assets<ChunkMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut images: ResMut<Assets<Image>>,
    mut told: Local<Option<ChartShading>>,
    mut table: Local<Option<(Arc<Ball>, Handle<Image>)>>,
) {
    if map.blocks.globes().is_empty() && world_chart.chart.is_none() && table.is_none() {
        return;
    }
    let eye = cameras
        .iter()
        .max_by_key(|(_, controlled)| *controlled)
        .map(|(camera, _)| camera.translation);
    world_chart.look(map.blocks.globes(), eye);
    let ball = world_chart.get().map(|chart| chart.ball.clone());
    let shown = table.as_ref().map(|(ball, _)| ball);
    let same = match (&ball, shown) {
        (Some(ball), Some(shown)) => Arc::ptr_eq(ball, shown),
        (ball, shown) => ball.is_none() && shown.is_none(),
    };
    if !same {
        *told = None;
        *table = ball.map(|ball| {
            let image = images.add(ball.image());
            (ball, image)
        });
    }
    // every chunk is drawn with other pipelines once the world is round, or no longer
    let wanted = table.as_ref().map(|(_, image)| image);
    for handle in materials.chunk_materials.values() {
        let Some(material) = chunk_materials.get(handle) else {
            continue;
        };
        if material.extension.ball.as_ref() != wanted {
            if let Some(mut material) = chunk_materials.get_mut(handle) {
                material.extension.ball = wanted.cloned();
            }
        }
    }
    let Some(chart) = world_chart.get() else {
        return;
    };
    let join = near.map_or(Join::default(), |near| near.join());
    let shading = ChartShading::of(&world_chart, chart, told.map(|told| told.now), join);
    if *told != Some(shading) {
        if let Some(mut buffer) = buffers.get_mut(&materials.chart) {
            buffer.set_data(shading);
            *told = Some(shading);
        }
    }
}

/// Puts on the ball the chunk entities that `show_mesh` just spawned or gave another mesh, where
/// their transform says they are on the flat map. Those that cannot be culled by a box of their own
/// vertices have it from the mesh, or from what made it (`meshing::PACKED`).
fn put_new_chunks_on_the_ball(
    world_chart: Res<WorldChart>,
    mut chunks: Query<
        (
            Entity,
            &mut Transform,
            &Mesh3d,
            Option<&Aabb>,
            Option<&OnBall>,
        ),
        (With<MeshTriangles>, Or<(Changed<Mesh3d>, Without<OnBall>)>),
    >,
    meshes: Res<Assets<Mesh>>,
    mut commands: Commands,
) {
    let Some(chart) = world_chart.get() else {
        return;
    };
    for (entity, mut transform, mesh, aabb, on_ball) in &mut chunks {
        let origin = on_ball.map_or(transform.translation.as_ivec3(), |on_ball| on_ball.origin);
        let bounds = meshes
            .get(mesh)
            .and_then(|mesh| mesh.compute_aabb())
            .or(aabb.copied());
        let Some((placed, aabb, tag, on_ball)) =
            bounds.and_then(|bounds| chart.chunk(origin, bounds))
        else {
            continue;
        };
        *transform = placed;
        commands
            .entity(entity)
            .try_insert((aabb, NoAutoAabb, tag, on_ball));
    }
}

/// Places again the chunks the camera went far enough from where it was when they were
/// (`ON_BALL_STALE`), not all in the same frame, and puts those of a world left back on the flat
/// map.
fn place_the_chunks(
    world_chart: Res<WorldChart>,
    mut chunks: Query<(Entity, &mut Transform, &mut OnBall)>,
    mut commands: Commands,
    mut last: Local<Option<Vec3>>,
) {
    let chart = world_chart.get();
    let eye = chart.map(|chart| chart.centre);
    if std::mem::replace(&mut *last, eye) == eye {
        return;
    }
    shared::perf_scope!("client.chart.chunks");
    let Some(chart) = chart else {
        for (entity, mut transform, chunk) in &mut chunks {
            *transform = Transform::from_translation(chunk.origin.as_vec3());
            commands
                .entity(entity)
                .try_remove::<(MeshTag, OnBall)>()
                .try_insert(chunk.bounds);
        }
        return;
    };
    let stale = chart.sheets().radius() as f32 * ON_BALL_STALE;
    for (entity, mut transform, mut chunk) in &mut chunks {
        let spread = 0.5 + 0.5 * (entity.index_u32() % 64) as f32 / 64.0;
        if chunk.from.distance(chart.centre) < stale * spread {
            continue;
        }
        if let Some((placed, ..)) = chart.chunk(chunk.origin, chunk.bounds) {
            *transform = placed;
        }
        chunk.from = chart.centre;
    }
}

/// How far the camera goes before the materials of the chunks are looked at again
/// (`cut_the_chunks_that_dissolve`), in blocks.
const CUT_AGAIN: f32 = 8.0;

/// Draws the chunks some of which dissolves into the far ground (`Join`) with the material that can
/// discard a fragment, and the others, the near ones, with the one that cannot, which the GPU
/// draws faster (`meshing::CUTOUT_BUCKET`).
fn cut_the_chunks_that_dissolve(
    world_chart: Res<WorldChart>,
    near: Option<Res<NearLand>>,
    materials: Res<MaterialResource>,
    mut chunks: Query<(
        Ref<OnBall>,
        &Transform,
        &mut MeshMaterial3d<ChunkMaterial>,
        &mut Cut,
    )>,
    mut last: Local<(Vec3, Join)>,
) {
    let (Some(chart), Some(near)) = (world_chart.get(), near) else {
        return;
    };
    let (Some(whole), Some(cut)) = (
        materials.chunk_materials.get(&GlobalMaterial::OpaqueBlocks),
        materials.chunk_materials.get(&GlobalMaterial::Blocks),
    ) else {
        return;
    };
    let (eye, join) = (chart.centre, near.join());
    let again = last.1 != join || last.0.distance(eye) > CUT_AGAIN;
    if again {
        *last = (eye, join);
    }
    for (chunk, transform, mut material, mut was) in &mut chunks {
        if !again && !chunk.is_added() {
            continue;
        }
        let middle = transform.transform_point(chunk.bounds.center.into());
        let radius = chunk.bounds.half_extents.length() * transform.scale.x + CUT_AGAIN;
        let cuts = join.cuts(eye, middle, radius);
        // (the one with holes keeps its own)
        if cuts != was.0 && material.0 == *(if was.0 { cut } else { whole }) {
            was.0 = cuts;
            material.0 = if cuts { cut } else { whole }.clone();
        }
    }
}

/// The transforms the world knows of what is drawn in the chart, while Bevy reads them, and how
/// each was drawn.
#[derive(Resource, Default)]
struct Bent(EntityHashMap<(Transform, Transform)>);

/// (the camera of the player is where it is, and that of a portal beside its twin as it is drawn)
type Bendable = (
    Without<ChildOf>,
    Without<Unbent>,
    Without<MeshTriangles>,
    Or<(Without<Camera>, With<PortalCamera>)>,
    With<Visibility>,
);

/// Puts all that stands in the world in the chart of the camera, as it is drawn. What is drawn as
/// the frame before is not told changed.
fn bend_the_bodies(
    world_chart: Res<WorldChart>,
    mut bent: ResMut<Bent>,
    mut bodies: Query<(Entity, &mut Transform, Has<Camera>), Bendable>,
) {
    let Some(chart) = world_chart.get() else {
        // once, for them to be read again where they are
        for (entity, _) in bent.0.drain() {
            if let Ok((_, mut transform, _)) = bodies.get_mut(entity) {
                transform.set_changed();
            }
        }
        return;
    };
    shared::perf_scope!("client.chart.bodies");
    let before = std::mem::take(&mut bent.0);
    for (entity, mut transform, is_camera) in &mut bodies {
        let known = *transform;
        let mut drawn = chart.transform(&known);
        if is_camera {
            drawn.scale = known.scale;
        }
        if before.get(&entity).is_some_and(|(_, was)| *was == drawn) {
            *transform.bypass_change_detection() = drawn;
        } else {
            *transform = drawn;
        }
        bent.0.insert(entity, (known, drawn));
    }
}

/// Gives the bodies back to where they are in the map, once Bevy read where they are drawn.
fn give_the_bodies_back(bent: Res<Bent>, mut bodies: Query<&mut Transform, Bendable>) {
    for (entity, (known, _)) in &bent.0 {
        if let Ok(mut transform) = bodies.get_mut(*entity) {
            *transform.bypass_change_detection() = *known;
        }
    }
}

/// Puts the lines drawn for the frame (the outline of a block, a lead) in the chart.
fn bend_the_lines(
    world_chart: Res<WorldChart>,
    handles: Option<Res<GizmoHandles>>,
    mut lines: ResMut<Assets<GizmoAsset>>,
) {
    let (Some(chart), Some(handles)) = (world_chart.get(), handles) else {
        return;
    };
    for handle in handles.handles().values().flatten() {
        let Some(mut lines) = lines.get_mut(handle) else {
            continue;
        };
        let lines = &mut **lines;
        for at in lines.list_positions.iter_mut() {
            *at = chart.point(*at);
        }
        for at in lines.strip_positions.iter_mut() {
            *at = chart.point(*at);
        }
    }
}

pub fn chart_plugin(app: &mut App) {
    use bevy::transform::systems::{mark_dirty_trees, sync_simple_transforms};
    // `rustcraft::chart`, found by name once loaded: its handle is kept for good
    embed_shader!(app, "chart.wgsl");
    std::mem::forget::<Handle<Shader>>(load_embedded_asset!(&*app, "chart.wgsl"));
    let shown = in_state(GameState::Game).or_else(in_state(GameState::PreGameLoading));
    app.init_resource::<WorldChart>()
        .init_resource::<Bent>()
        .add_systems(
            PostUpdate,
            (
                (
                    look_at_the_ball,
                    put_new_chunks_on_the_ball,
                    place_the_chunks,
                    cut_the_chunks_that_dissolve,
                    bend_the_bodies,
                )
                    .chain()
                    .after(GameSet::Meshing)
                    .before(mark_dirty_trees),
                give_the_bodies_back.after(sync_simple_transforms),
            )
                .in_set(TransformSystems::Propagate)
                .run_if(shown.clone()),
        )
        .add_systems(
            Last,
            bend_the_lines
                .after(GizmoMeshSystems)
                .run_if(resource_exists::<Assets<GizmoAsset>>)
                .run_if(shown),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: Sheets = Sheets {
        side: 320,
        pitch: 576,
        middle: IVec2::new(64, -32),
        sea: 63,
        bottom: -64,
        top: 1000,
        corner: 8.0,
    };

    fn balls() -> impl Iterator<Item = Arc<Ball>> {
        [Sheets::earth(), SMALL]
            .into_iter()
            .map(|sheets| Arc::new(Ball::new(sheets)))
    }

    #[test]
    fn what_is_near_the_camera_is_drawn_where_it_is() {
        for ball in balls() {
            let half = ball.sheets.half() as f32;
            for face in 0..6 {
                let middle = ball.sheets.centre(face).as_vec2();
                for (x, z) in [(0.0, 0.0), (0.31, -0.7), (0.99, 0.4), (-0.6, -0.99)] {
                    let eye = Vec3::new(middle.x + x * half, 90.0, middle.y + z * half);
                    let chart = Chart::new(ball.clone(), eye);
                    assert_eq!(chart.point(eye), eye);
                    for way in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::new(-0.5, -0.7, 0.5)] {
                        // (the sheets lean a little toward their corners, and the table is flat
                        // between its nodes, which shows on a small ball)
                        let off = chart.point(eye + way * 0.25).distance(eye + way * 0.25);
                        assert!(off < 0.25 / 5.0, "{eye} {way}: {off}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_picture_does_not_move_as_the_camera_crosses_an_edge() {
        for ball in balls() {
            let sheets = ball.sheets;
            for face in 0..6 {
                let middle = sheets.centre(face).as_vec2();
                let edge = middle.extend(80.0).xzy()
                    + Vec3::new(sheets.half() as f32, 0.0, 0.2 * sheets.half() as f32);
                let seam = sheets.seam(edge.x + 1.0, edge.z).expect("past the edge");
                let here = Chart::new(ball.clone(), edge);
                let there = Chart::new(ball.clone(), seam.point(edge));
                for away in [
                    Vec3::new(-40.0, 3.0, 20.0),
                    Vec3::new(30.0, -8.0, -25.0),
                    Vec3::new(100.0, 40.0, 60.0),
                ] {
                    // the same thing, seen from both sides of the edge
                    let drawn = seam.point(here.point(edge + away));
                    let own = sheets
                        .seam(edge.x + away.x, edge.z + away.z)
                        .map_or(edge + away, |seam| seam.point(edge + away));
                    let off = drawn.distance(there.point(own));
                    assert!(off < 0.02, "{face} {away}: {off}");
                }
            }
        }
    }

    #[test]
    fn walking_over_an_edge_moves_nothing_on_the_maps_of_the_ground() {
        let sheets = SMALL;
        let globes = Globes::of(Some(sheets), None);
        for face in 0..6 {
            let middle = sheets.centre(face);
            let half = sheets.half();
            for out in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                let mut chart = WorldChart::default();
                let within = (middle + out * (half - 2)).as_vec2();
                let within = Vec3::new(within.x, 70.0, within.y);
                chart.look(&globes, Some(within));
                let step = Vec3::new(out.x as f32, 0.0, out.y as f32) * 4.0;
                let there = globes.point(within + step);
                let on_maps =
                    |chart: &WorldChart, at: Vec3| chart.on_the_maps(at.x, at.z).point(at);
                // side by side on the maps as they are on the ground
                let (a, b) = (on_maps(&chart, within), on_maps(&chart, there));
                assert!((a.distance(b) - 4.0).abs() < 1e-3);
                chart.look(&globes, Some(there));
                assert_eq!((a, b), (on_maps(&chart, within), on_maps(&chart, there)));
            }
        }
    }

    #[test]
    fn the_box_of_a_chunk_holds_what_the_shader_draws_of_it() {
        for ball in balls() {
            let eye = Vec3::new(30.0, 100.0, 12.0);
            let chart = Chart::new(ball.clone(), eye);
            for origin in [
                IVec3::new(32, 64, 32),
                IVec3::new(-64, 64, 96),
                IVec3::new(128, 32, -160),
            ] {
                let bounds = Aabb::from_min_max(Vec3::ZERO, Vec3::splat(32.0));
                let (place, grown, ..) = chart.chunk(origin, bounds).unwrap();
                let into = place.to_matrix().inverse();
                for corner in (0..8).map(|i| IVec3::new(i & 1, i >> 1 & 1, i >> 2) * 32) {
                    let drawn = chart.point((origin + corner).as_vec3());
                    let local = into.transform_point3(drawn);
                    let off = (local - Vec3::from(grown.center)).abs();
                    assert!(off.cmple(Vec3::from(grown.half_extents)).all());
                }
            }
        }
    }

    /// Draws the bodies of `app` as the camera at `eye` sees them over `ball`.
    fn bend_from(app: &mut App, ball: Arc<Ball>, eye: Vec3) {
        app.insert_resource(WorldChart {
            chart: Some(Chart::new(ball, eye)),
            ..default()
        })
        .init_resource::<Bent>()
        .add_systems(
            PostUpdate,
            (
                bend_the_bodies.before(bevy::transform::systems::mark_dirty_trees),
                give_the_bodies_back.after(bevy::transform::systems::sync_simple_transforms),
            )
                .in_set(TransformSystems::Propagate),
        );
    }

    #[test]
    fn a_body_is_drawn_in_the_chart_and_stays_where_it_is() {
        let mut app = App::new();
        let mut map = ClientWorldMap::default();
        map.blocks.set_earth(Some(SMALL));
        let ball = Arc::new(Ball::new(SMALL));
        let eye = Vec3::new(20.0, 70.0, 10.0);
        app.add_plugins(bevy::transform::TransformPlugin);
        bend_from(&mut app, ball.clone(), eye);
        let known = Transform::from_xyz(120.0, 66.0, -90.0);
        let body = app.world_mut().spawn((known, Visibility::default())).id();
        for _ in 0..3 {
            app.update();
            let world = app.world();
            assert_eq!(world.get::<Transform>(body), Some(&known));
            let drawn = world.get::<GlobalTransform>(body).unwrap().translation();
            assert_eq!(
                drawn,
                Chart::new(ball.clone(), eye).point(known.translation)
            );
            assert!(drawn.distance(known.translation) > 5.0);
        }
    }

    /// The bug caught: below 100 % of render scale, the picture of the world lay tilted and off
    /// the window on black, the farther from the origin the more.
    #[test]
    fn the_picture_of_the_render_scale_stays_on_the_window_over_a_round_world() {
        use crate::world::rendering::render_scale::render_scale_plugin;
        use crate::world::GraphicsSettings;
        use bevy::state::app::StatesPlugin;
        use bevy::window::PrimaryWindow;
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            AssetPlugin::default(),
            bevy::transform::TransformPlugin,
        ))
        .init_asset::<Image>()
        .insert_state(GameState::Game)
        .insert_resource(GraphicsSettings {
            render_scale: 50,
            ..default()
        })
        .add_plugins(render_scale_plugin);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        bend_from(
            &mut app,
            Arc::new(Ball::new(SMALL)),
            Vec3::new(120.0, 70.0, -90.0),
        );
        for _ in 0..3 {
            app.update();
        }
        let mut pictures = app
            .world_mut()
            .query_filtered::<&GlobalTransform, With<Sprite>>();
        let picture = pictures.single(app.world()).unwrap();
        assert_eq!(*picture, GlobalTransform::IDENTITY);
    }
}
