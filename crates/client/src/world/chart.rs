//! The picture of a round world (`docs/rfcs/round-earth.md`, section 2). The blocks, the bodies
//! and the camera stay in the flat sheets of the map (`shared::world::globe`); what is drawn is
//! put at its place on the ball, as the camera sees it: for a camera at `c`, through the *chart*
//! of `c`, the similarity that takes the ball to the map and leaves `c` and what is near it where
//! they are.
//!
//! The place on the ball of each column comes from a table (`Ball`, `Sheets::nodes`), read the
//! same way by the shader of the chunks (`chart.wesl`), which bends each of their vertices, and by
//! the CPU, which moves everything else as it is drawn (`bend_the_bodies`): the transform of each
//! thing of the world is put in the chart just before Bevy reads the transforms, and given back
//! right after, so that nothing but the picture knows of it.
//!
//! A view through a portal into another round world, whose camera stands on another ball, draws
//! that ball through a chart of its own, found where the camera stands (`WorldChart::twins`,
//! `portal::elsewhere`): each chunk and body is drawn through the chart of the ball it lies on, the
//! chunks by the slot of that chart in the shader (`tag_of`). A ball is seen by the cameras that
//! stand on it alone, so that one chart per ball is one chart per view.
//!
//! A world that is not round has no chart: nothing here runs but the test of that.

use std::sync::Arc;

use bevy::asset::{load_embedded_asset, RenderAssetUsages};
use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::camera::visibility::NoAutoAabb;
use bevy::gizmos::{GizmoAsset, GizmoHandles, GizmoMeshSystems};
use bevy::math::{DMat3, DQuat, DVec3, Vec3A};
use bevy::mesh::MeshTag;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    Extent3d, Origin3d, ShaderType, TexelCopyBufferLayout, TextureDimension, TextureFormat,
};
use bevy::render::renderer::RenderQueue;
use bevy::render::storage::ShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::tasks::{block_on, futures_lite::future};
use shared::world::{Globes, Seam, Sheets};

use crate::camera::CameraController;
use crate::frame_work::{self, Work};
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

/// How many charts of views into other worlds there may be beside that of the player's camera
/// (`WorldChart::twins`).
pub const TWIN_CHARTS: usize = 2;
/// The charts the shader holds: the player's camera's, slot 0, then those of the views into other
/// worlds.
pub const CHART_SLOTS: usize = 1 + TWIN_CHARTS;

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

/// How wide the squares of the table of the ball of `sheets` are, in blocks.
fn ball_step(sheets: &Sheets) -> i32 {
    if sheets.side < FINE_UNDER {
        FINE_STEP
    } else {
        WIDE_STEP
    }
}

/// The squares along a side of a sheet in the table of the ball of `sheets`.
fn ball_cells(sheets: &Sheets) -> i32 {
    sheets.side / ball_step(sheets)
}

impl Ball {
    pub fn new(sheets: Sheets) -> Self {
        shared::perf_scope!("client.chart.table");
        let step = ball_step(&sheets);
        let cells = ball_cells(&sheets);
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
}

/// An empty texture for the tables of balls, `size.x` nodes wide, of `size.y` layers: six a ball.
pub fn table_image(size: UVec2) -> Image {
    Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.x,
            depth_or_array_layers: size.y,
        },
        TextureDimension::D2,
        TextureFormat::Rgba32Float,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The texture of the tables of the balls of the charts, as the shader reads them (`ball_table`
/// in `chart.wesl`): a texel a node, a layer a face, six layers a slot of chart (`CHART_SLOTS`),
/// as wide as the widest ball of the world. It is made once for the world, and a slot is written
/// in place by the render world (`BallWrites`) when the ball of its chart changes: a texture made
/// anew changed the materials of the chunks, which makes Bevy prepare every chunk drawn again, and
/// laying out the 6 MB of the Earth's table took the main thread 10 to 30 ms each time a portal
/// was crossed or a view through one came or went.
#[derive(Default)]
struct BallTable {
    /// The texture, its side and its layers.
    image: Option<(Handle<Image>, UVec2)>,
    /// The ball each slot of the texture holds.
    held: [Option<Arc<Ball>>; CHART_SLOTS],
    /// The balls of the charts the frame before, by slot.
    shown: [Option<Arc<Ball>>; CHART_SLOTS],
}

impl BallTable {
    /// Has the slots of the texture hold the balls `balls` of the charts, by slot, over the
    /// round worlds `globes`: a slot without a chart keeps what it held, which nothing reads. The
    /// texture is made again, and every chart's slot written again, only when the world has a
    /// wider ball, or a view into another world takes a slot past its layers for the first time.
    fn lay(
        &mut self,
        balls: &[Option<Arc<Ball>>; CHART_SLOTS],
        globes: &Globes,
        images: &mut Assets<Image>,
        writes: &mut BallWrites,
    ) {
        let widest = globes
            .iter()
            .map(|sheets| ball_cells(sheets) + 1)
            .chain(balls.iter().flatten().map(|ball| ball.cells + 1))
            .max();
        let Some(side) = widest else {
            self.image = None;
            self.held = default();
            return;
        };
        let used = balls
            .iter()
            .rposition(Option::is_some)
            .map_or(1, |last| last + 1);
        let layers = self
            .image
            .as_ref()
            .map_or(0, |(_, size)| size.y as usize)
            .max(6 * used);
        let size = UVec2::new(side as u32, layers as u32);
        if self.image.as_ref().map(|(_, size)| *size) != Some(size) {
            self.image = Some((images.add(table_image(size)), size));
            self.held = default();
        }
        let Some((image, _)) = &self.image else {
            return;
        };
        for (slot, ball) in balls.iter().enumerate() {
            let Some(ball) = ball else {
                continue;
            };
            let held = &mut self.held[slot];
            if held.as_ref().is_some_and(|held| Arc::ptr_eq(held, ball)) {
                continue;
            }
            *held = Some(ball.clone());
            writes.image = image.id();
            writes.slots.push((slot, ball.clone()));
        }
    }
}

/// The slots of the texture of the tables (`BallTable`) to write this frame, with the ball each
/// holds now, which the render world copies into it.
#[derive(Resource, Default)]
pub struct BallWrites {
    image: AssetId<Image>,
    slots: Vec<(usize, Arc<Ball>)>,
}

/// The writes of `BallWrites` the render world has not done yet: the texture may be made in the
/// frame it is written.
#[derive(Resource, Default)]
struct PendingBallWrites {
    image: AssetId<Image>,
    slots: Vec<(usize, Arc<Ball>)>,
}

fn extract_ball_writes(writes: Extract<Res<BallWrites>>, mut pending: ResMut<PendingBallWrites>) {
    if !writes.is_changed() || writes.slots.is_empty() {
        return;
    }
    if pending.image != writes.image {
        pending.image = writes.image;
        pending.slots.clear();
    }
    for (slot, ball) in &writes.slots {
        // (the last ball of a slot is the one it holds)
        pending.slots.retain(|(pending, _)| pending != slot);
        pending.slots.push((*slot, ball.clone()));
    }
}

/// The nodes of `ball` as the texture holds them, row by row, and the place and size of the
/// layers of its slot `slot`.
fn ball_layers(ball: &Ball, slot: usize) -> (&[u8], Origin3d, Extent3d) {
    let width = (ball.cells + 1) as u32;
    (
        bytemuck::cast_slice(&ball.nodes),
        Origin3d {
            x: 0,
            y: 0,
            z: (slot * 6) as u32,
        },
        Extent3d {
            width,
            height: width,
            depth_or_array_layers: 6,
        },
    )
}

/// Copies the slots of `PendingBallWrites` into the texture of the tables, once it is made.
fn write_ball_tables(
    mut pending: ResMut<PendingBallWrites>,
    images: Res<RenderAssets<GpuImage>>,
    queue: Res<RenderQueue>,
) {
    if pending.slots.is_empty() {
        return;
    }
    let Some(image) = images.get(pending.image) else {
        return;
    };
    for (slot, ball) in pending.slots.drain(..) {
        let (bytes, origin, size) = ball_layers(&ball, slot);
        let mut target = image.texture.as_image_copy();
        target.origin = origin;
        queue.write_texture(
            target,
            bytes,
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size.width * 16),
                rows_per_image: Some(size.height),
            },
            size,
        );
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
/// drawn. As of the frame before until the transforms are read (`bend_the_bodies`). And those of
/// the views through portals into other round worlds (`twins`), each over a ball of its own.
#[derive(Resource, Default)]
pub struct WorldChart {
    chart: Option<Chart>,
    twins: [Option<Chart>; TWIN_CHARTS],
    balls: Vec<Arc<Ball>>,
    /// The tables of the balls of the world being made beside the frames (`make_balls`).
    making: Vec<(Sheets, Work<Ball>)>,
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

    /// The chart of the view into another world of slot `slot` (`CHART_SLOTS`, from 1).
    pub fn twin(&self, slot: usize) -> Option<&Chart> {
        self.twins.get(slot.checked_sub(1)?)?.as_ref()
    }

    /// Every chart, by its slot: the player's camera's in 0, then those of the views into other
    /// worlds.
    pub fn charts(&self) -> impl Iterator<Item = (usize, &Chart)> {
        std::iter::once(&self.chart)
            .chain(&self.twins)
            .enumerate()
            .filter_map(|(slot, chart)| Some((slot, chart.as_ref()?)))
    }

    /// The chart that draws what stands at `at`, and its slot: that of the ball it is on.
    pub fn holding(&self, at: Vec3) -> Option<(usize, &Chart)> {
        self.charts().find(|(_, chart)| chart.sheets().holds(at))
    }

    /// The table of the ball of `sheets`, made once: here, if it is not made yet beside the
    /// frames (`make_balls`).
    fn ball_of(&mut self, globes: &Globes, sheets: Sheets) -> Arc<Ball> {
        match self.balls.iter().find(|ball| ball.sheets == sheets) {
            Some(ball) => ball.clone(),
            None => {
                let made = self
                    .making
                    .iter()
                    .position(|(making, _)| *making == sheets)
                    .and_then(|at| block_on(future::poll_once(&mut self.making.remove(at).1)));
                // (of a world left, they would pile up)
                self.balls
                    .retain(|ball| globes.iter().any(|of| *of == ball.sheets));
                self.balls
                    .push(Arc::new(made.unwrap_or_else(|| Ball::new(sheets))));
                self.balls[self.balls.len() - 1].clone()
            }
        }
    }

    /// Starts making beside the frames the tables of the balls of `globes` that are neither made
    /// nor being made, and keeps those made: that of the Earth takes about 20 ms, which the
    /// first frame over it, or the first view of it through a portal, would wait for.
    fn make_balls(&mut self, globes: &Globes) {
        let Self { balls, making, .. } = self;
        making.retain_mut(|(sheets, work)| {
            if !globes.iter().any(|of| of == sheets) {
                return false;
            }
            match block_on(future::poll_once(work)) {
                Some(ball) => {
                    balls.push(Arc::new(ball));
                    false
                }
                None => true,
            }
        });
        for sheets in globes.iter() {
            let made = balls.iter().any(|ball| ball.sheets == *sheets);
            if !made && !making.iter().any(|(making, _)| making == sheets) {
                let sheets = *sheets;
                making.push((sheets, frame_work::spawn(async move { Ball::new(sheets) })));
            }
        }
    }

    /// Whether the table of the ball of `sheets` is being made beside the frames.
    fn making(&self, sheets: &Sheets) -> bool {
        self.making.iter().any(|(making, _)| making == sheets)
    }

    /// Looks from the cameras of the views into other worlds at `eyes`, over the round worlds
    /// `globes`: each over a ball the camera of the world is not over gets a chart of its own.
    pub fn look_from_twins(&mut self, globes: &Globes, eyes: [Option<Vec3>; TWIN_CHARTS]) {
        for (slot, eye) in eyes.into_iter().enumerate() {
            let here = eye.and_then(|eye| Some((eye, *globes.at(eye)?)));
            let own = self.chart.as_ref().map(|chart| *chart.sheets());
            self.twins[slot] = match here {
                Some((eye, sheets)) if own != Some(sheets) => {
                    Some(Chart::new(self.ball_of(globes, sheets), eye))
                }
                _ => None,
            };
        }
    }

    /// `look`, for the tests of what reads the charts.
    #[cfg(test)]
    pub(crate) fn look_over(&mut self, globes: &Globes, eye: Option<Vec3>) {
        self.look(globes, eye);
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
                self.making.clear();
                self.twins = default();
            }
            return;
        };
        // a view into the world the camera comes to is no longer into another one
        for twin in &mut self.twins {
            if twin.as_ref().is_some_and(|twin| *twin.sheets() == sheets) {
                *twin = None;
            }
        }
        let ball = self.ball_of(globes, sheets);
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

/// `ChartAt` in `chart.wesl`: the chart of a camera.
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
/// more the farther: `Join` in `chart.wesl`. Not at all by default.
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
    /// `chart.wesl`.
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

/// `ChartShading` in `chart.wesl`.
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
    /// That of the chart `chart` of the slot `slot` of `now`: the player's camera's, which the
    /// chunks of the ball of the player dissolve by (`join`) and the maps of the ground are around,
    /// or another, which neither concern.
    fn of_slot(
        now: &WorldChart,
        slot: usize,
        chart: &Chart,
        before: Option<ChartAt>,
        join: Join,
    ) -> Self {
        if slot == 0 {
            return Self::of(now, chart, before, join);
        }
        Self {
            home: way(&Seam::IDENTITY),
            join: Join::default(),
            ..Self::of(now, chart, before, Join::default())
        }
    }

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

/// The charts of the slots, as the shader reads them (`charts` in `chart.wesl`).
type Shadings = [ChartShading; CHART_SLOTS];

pub fn new_chart_buffer() -> ShaderBuffer {
    crate::world::rendering::shader_buffers::shader_buffer_of(&Shadings::default())
}

/// What tells the shader of the chunks where on the sheets the mesh of a chunk entity lies, from
/// the block `origin` (`on_sheet` in `chart.wesl`): its face, then the place of its origin from
/// the corner of the sheet, in 32 blocks, its height in 32 blocks from y -8 192, and the slot of
/// the chart it is drawn through (`CHART_SLOTS`); 0 for what is drawn where its transform says.
/// The origin of a group of liquids may lie a little before the corner.
fn tag_of(sheets: &Sheets, origin: IVec3, middle: Vec3, slot: usize) -> MeshTag {
    let face = sheets.face_of(middle.x, middle.z);
    let corner = sheets.centre(face) - sheets.half();
    let at = (origin.xz() - corner) / 32 + 2;
    let up = origin.y / 32 + 256;
    // 9 bits: y from -8 192 to 8 191, past which the height would wrap into another silently
    debug_assert!(
        (0..512).contains(&up),
        "the height of a chunk at y {} out of its tag",
        origin.y
    );
    MeshTag::new(
        face as u32
            | (at.x as u32) << 3
            | (at.y as u32) << 12
            | (up as u32 & 511) << 21
            | (slot as u32) << 30,
    )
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
    /// The slot of the chart it is drawn through (`WorldChart::charts`).
    pub slot: usize,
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
    /// The chart is that of the slot `slot`.
    pub fn chunk(
        &self,
        origin: IVec3,
        bounds: Aabb,
        slot: usize,
    ) -> Option<(Transform, Aabb, MeshTag, OnBall)> {
        let middle = origin.as_vec3() + Vec3::from(bounds.center);
        let (placed, slack) = self.placed(middle, bounds.half_extents.length())?;
        let transform = placed * Transform::from_translation(-Vec3::from(bounds.center));
        Some((
            transform,
            Aabb {
                center: bounds.center,
                half_extents: bounds.half_extents + Vec3A::splat(slack),
            },
            tag_of(self.sheets(), origin, middle, slot),
            OnBall {
                origin,
                slot,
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

/// Finds the chart of the camera where it draws from, and tells the shader of it and of the
/// charts of the views into other worlds (`WorldChart::look_from_twins`).
#[allow(clippy::too_many_arguments)]
fn look_at_the_ball(
    mut world_chart: ResMut<WorldChart>,
    map: Res<ClientWorldMap>,
    cameras: Query<(&Transform, Has<CameraController>), (With<Camera3d>, Without<PortalCamera>)>,
    (materials, near): (Res<MaterialResource>, Option<Res<NearLand>>),
    mut chunk_materials: ResMut<Assets<ChunkMaterial>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    (mut images, mut writes): (ResMut<Assets<Image>>, ResMut<BallWrites>),
    mut told: Local<Option<Shadings>>,
    mut table: Local<BallTable>,
) {
    if !writes.slots.is_empty() {
        writes.slots.clear();
    }
    let globes = map.blocks.globes();
    let charted = world_chart.charts().next().is_some();
    if globes.is_empty() && !charted && table.image.is_none() {
        return;
    }
    world_chart.make_balls(globes);
    let eye = cameras
        .iter()
        .max_by_key(|(_, controlled)| *controlled)
        .map(|(camera, _)| camera.translation);
    // A camera that comes over a round world from none, as on joining it, is drawn as before
    // until the table of its ball is made beside the frames: the world is hidden while it loads.
    let coming = world_chart.get().is_none()
        && eye
            .and_then(|eye| globes.at(eye))
            .is_some_and(|sheets| world_chart.making(sheets));
    if !coming {
        world_chart.look(globes, eye);
    }
    let mut balls: [Option<Arc<Ball>>; CHART_SLOTS] = default();
    for (slot, chart) in world_chart.charts() {
        balls[slot] = Some(chart.ball.clone());
    }
    let any = balls.iter().any(Option::is_some);
    let same = table.shown.iter().zip(&balls).all(|pair| match pair {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (a, b) => a.is_none() && b.is_none(),
    });
    if !same {
        *told = None;
    }
    table.lay(&balls, globes, &mut images, &mut writes);
    table.shown = balls;
    // every chunk is drawn with other pipelines once the world is round, or no longer
    let wanted = table.image.as_ref().filter(|_| any).map(|(image, _)| image);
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
    if !any {
        return;
    }
    let join = near.map_or(Join::default(), |near| near.join());
    let mut shading = Shadings::default();
    for (slot, chart) in world_chart.charts() {
        let before = told.map(|told| told[slot].now);
        shading[slot] = ChartShading::of_slot(&world_chart, slot, chart, before, join);
    }
    if *told != Some(shading) {
        if let Some(mut buffer) = buffers.get_mut(&materials.chart) {
            crate::world::rendering::shader_buffers::write_shader_buffer(&mut buffer, &shading);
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
    if world_chart.charts().next().is_none() {
        return;
    }
    for (entity, mut transform, mesh, aabb, on_ball) in &mut chunks {
        let origin = on_ball.map_or(transform.translation.as_ivec3(), |on_ball| on_ball.origin);
        let bounds = meshes
            .get(mesh)
            .and_then(MeshAabb::get_aabb)
            .or(aabb.copied());
        let placed = bounds.and_then(|bounds| {
            let middle = origin.as_vec3() + Vec3::from(bounds.center);
            let (slot, chart) = world_chart.holding(middle)?;
            chart.chunk(origin, bounds, slot)
        });
        let Some((placed, aabb, tag, on_ball)) = placed else {
            continue;
        };
        *transform = placed;
        commands
            .entity(entity)
            .try_insert((aabb, NoAutoAabb, tag, on_ball));
    }
}

/// Places again the chunks the camera of their chart went far enough from where it was when
/// they were (`ON_BALL_STALE`), not all in the same frame, those whose ball is now drawn through
/// another chart at once, and puts those of a world no chart is over back on the flat map.
fn place_the_chunks(
    world_chart: Res<WorldChart>,
    mut chunks: Query<(Entity, &mut Transform, &mut OnBall)>,
    mut commands: Commands,
    mut last: Local<[Option<Vec3>; CHART_SLOTS]>,
) {
    let mut eyes = [None; CHART_SLOTS];
    for (slot, chart) in world_chart.charts() {
        eyes[slot] = Some(chart.centre);
    }
    if std::mem::replace(&mut *last, eyes) == eyes {
        return;
    }
    shared::perf_scope!("client.chart.chunks");
    for (entity, mut transform, mut chunk) in &mut chunks {
        let middle = chunk.origin.as_vec3() + Vec3::from(chunk.bounds.center);
        let Some((slot, chart)) = world_chart.holding(middle) else {
            *transform = Transform::from_translation(chunk.origin.as_vec3());
            commands
                .entity(entity)
                .try_remove::<(MeshTag, OnBall)>()
                .try_insert(chunk.bounds);
            continue;
        };
        if slot == chunk.slot {
            let stale = chart.sheets().radius() as f32 * ON_BALL_STALE;
            let spread = 0.5 + 0.5 * (entity.index_u32() % 64) as f32 / 64.0;
            if chunk.from.distance(chart.centre) < stale * spread {
                continue;
            }
        }
        if let Some((placed, aabb, tag, on_ball)) = chart.chunk(chunk.origin, chunk.bounds, slot) {
            *transform = placed;
            if slot != chunk.slot {
                commands.entity(entity).try_insert((aabb, tag));
            }
            *chunk = on_ball;
        }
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
        // (the chunks of other worlds, seen through portals, never dissolve)
        if (!again && !chunk.is_added()) || chunk.slot != 0 {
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

/// The frames `bend_the_bodies` bent the bodies in, counted, and whether it did in the last one
/// (there was a chart); where the charts were when it did; and the bodies it bent for the first
/// time in this frame, whose `Bend` its commands add later, with where they are in the map.
#[derive(Resource, Default)]
struct Bent {
    frame: u32,
    bending: bool,
    charts: Charted,
    new: Vec<(Entity, Transform)>,
}

/// Where a body is in the map and where it was drawn, in the frame `frame` of `Bent`: kept with
/// the body, as its transform is read each frame beside it, where a map of the bodies was looked
/// up twice a body in every frame (0.2 ms a frame for some 2,000 bodies, 2026-12-21).
#[derive(Component, Clone, Copy)]
struct Bend {
    known: Transform,
    drawn: Transform,
    frame: u32,
}

/// Where the camera of each chart is and the ball it is over (`Chart::new`), by slot: a body
/// that stays where it is through the same charts is drawn where it was.
type Charted = [Option<(Vec3, Sheets)>; CHART_SLOTS];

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
    mut bodies: Query<(Entity, &mut Transform, Has<Camera>, Option<&mut Bend>), Bendable>,
    mut commands: Commands,
) {
    let last = bent.frame;
    let was_bending = std::mem::take(&mut bent.bending);
    if world_chart.charts().next().is_none() {
        // once, for them to be read again where they are
        bent.charts = Charted::default();
        if was_bending {
            let new = std::mem::take(&mut bent.new);
            for (_, mut transform, _, bend) in &mut bodies {
                if bend.is_some_and(|bend| bend.frame == last) {
                    transform.set_changed();
                }
            }
            for (entity, _) in new {
                if let Ok((_, mut transform, _, _)) = bodies.get_mut(entity) {
                    transform.set_changed();
                }
            }
        }
        return;
    }
    shared::perf_scope!("client.chart.bodies");
    let mut charts = Charted::default();
    for (slot, chart) in world_chart.charts() {
        charts[slot] = Some((chart.centre, *chart.sheets()));
    }
    let frame = last.wrapping_add(1);
    let Bent {
        charts: charted,
        new,
        ..
    } = &mut *bent;
    let same_charts = std::mem::replace(charted, charts) == charts;
    // those bent the frame before for the first time have their `Bend` now
    new.clear();
    for (entity, mut transform, is_camera, bend) in &mut bodies {
        let known = *transform;
        let was = bend
            .as_deref()
            .filter(|bend| was_bending && bend.frame == last)
            .map(|bend| (bend.known, bend.drawn));
        // what stays where it was through the same charts is drawn where it was
        let drawn = match was {
            Some((was_known, was_drawn)) if same_charts && was_known == known => was_drawn,
            _ => {
                // through the chart of the ball it stands on: no other camera sees it
                let mut drawn = world_chart
                    .holding(known.translation)
                    .map_or(known, |(_, chart)| chart.transform(&known));
                if is_camera {
                    drawn.scale = known.scale;
                }
                drawn
            }
        };
        if was.is_some_and(|(_, was)| was == drawn) {
            *transform.bypass_change_detection() = drawn;
        } else {
            *transform = drawn;
        }
        let now = Bend {
            known,
            drawn,
            frame,
        };
        match bend {
            Some(mut bend) => *bend.bypass_change_detection() = now,
            None => {
                commands.entity(entity).try_insert(now);
                new.push((entity, known));
            }
        }
    }
    bent.frame = frame;
    bent.bending = true;
}

/// Gives the bodies back to where they are in the map, once Bevy read where they are drawn.
fn give_the_bodies_back(
    bent: Res<Bent>,
    mut bodies: Query<(&mut Transform, Option<&Bend>), Bendable>,
) {
    if !bent.bending {
        return;
    }
    for (mut transform, bend) in &mut bodies {
        if let Some(bend) = bend.filter(|bend| bend.frame == bent.frame) {
            *transform.bypass_change_detection() = bend.known;
        }
    }
    for (entity, known) in &bent.new {
        if let Ok((mut transform, _)) = bodies.get_mut(*entity) {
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
    embed_shader!(app, "chart.wesl");
    std::mem::forget::<Handle<Shader>>(load_embedded_asset!(&*app, "chart.wesl"));
    let shown = in_state(GameState::Game).or_else(in_state(GameState::PreGameLoading));
    app.init_resource::<WorldChart>()
        .init_resource::<Bent>()
        .init_resource::<BallWrites>()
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
    if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
        render_app
            .init_resource::<PendingBallWrites>()
            .add_systems(ExtractSchedule, extract_ball_writes)
            .add_systems(
                Render,
                write_ball_tables.in_set(RenderSystems::PrepareResources),
            );
    }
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
                let (place, grown, ..) = chart.chunk(origin, bounds, 0).unwrap();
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

    /// A small ball beside `SMALL` in the map, as a planet's sheets are beside the Earth's.
    const OTHER: Sheets = Sheets {
        side: 384,
        pitch: 640,
        middle: IVec2::new(-4096, 2048),
        sea: 2688,
        bottom: 2560,
        top: 2912,
        corner: 8.0,
    };

    /// What `on_sheet` in `chart.wesl` reads of a tag: the face, the origin from the corner of the
    /// sheet, in 32 blocks, the height, in 32 blocks, and the slot.
    fn read_tag(tag: MeshTag) -> (u32, IVec2, i32, u32) {
        let tag = tag.value;
        (
            tag & 7,
            IVec2::new(
                ((tag >> 3) & 511) as i32 - 2,
                ((tag >> 12) & 511) as i32 - 2,
            ),
            ((tag >> 21) & 511) as i32 - 256,
            tag >> 30,
        )
    }

    /// The bug caught: a field of the tag spilling into the next, or the slot of the chart lost,
    /// drew the chunks of a ball through another's chart.
    #[test]
    fn the_tag_of_a_chunk_tells_its_place_and_the_slot_of_its_chart() {
        for sheets in [Sheets::earth(), SMALL, OTHER] {
            for face in 0..6 {
                let corner = sheets.centre(face) - sheets.half();
                // the far corner of the sheet, low and high
                let far = corner + IVec2::splat(sheets.side - 32);
                // (the Earth's has no bottom: the world's is its)
                let bottom = sheets.bottom.max(shared::world::depths::WORLD_BOTTOM);
                for (xz, y) in [(corner, bottom), (far, sheets.top - 32)] {
                    let origin = IVec3::new(xz.x, y.div_euclid(32) * 32, xz.y);
                    let middle = origin.as_vec3() + 16.0;
                    for slot in 0..CHART_SLOTS {
                        let (read_face, at, up, read_slot) =
                            read_tag(tag_of(&sheets, origin, middle, slot));
                        assert_eq!(read_face as usize, sheets.face_of(middle.x, middle.z));
                        let own = sheets.centre(read_face as usize) - sheets.half();
                        assert_eq!(own + at * 32, origin.xz(), "{sheets:?} {face}");
                        assert_eq!(up * 32, origin.y);
                        assert_eq!(read_slot as usize, slot);
                    }
                }
            }
        }
    }

    /// The texture of the tables as the render world fills it from the writes `writes`
    /// (`write_ball_tables`): `layers` layers of `side` by `side` texels.
    fn written(writes: &BallWrites, side: usize, layers: usize) -> Vec<Vec4> {
        let mut texels = vec![Vec4::ZERO; side * side * layers];
        for (slot, ball) in &writes.slots {
            let (bytes, origin, size) = ball_layers(ball, *slot);
            let nodes: &[Vec4] = bytemuck::cast_slice(bytes);
            let width = size.width as usize;
            for (index, node) in nodes.iter().enumerate() {
                let (layer, row, column) = (
                    index / (width * width),
                    index / width % width,
                    index % width,
                );
                texels[((origin.z as usize + layer) * side + row) * side + column] = *node;
            }
        }
        texels
    }

    #[test]
    fn the_tables_of_the_charts_hold_each_ball_in_the_layers_of_its_slot() {
        let small = Arc::new(Ball::new(SMALL));
        let other = Arc::new(Ball::new(OTHER));
        let mut solar = shared::world::solar::test_system();
        solar.planets[0].sheets = Some(OTHER);
        let globes = Globes::of(Some(SMALL), Some(&solar));
        let mut images = Assets::<Image>::default();
        let (mut table, mut writes) = (BallTable::default(), BallWrites::default());
        // the player's ball alone: its six faces, in a texture as wide as the widest ball
        table.lay(
            &[Some(small.clone()), None, None],
            &globes,
            &mut images,
            &mut writes,
        );
        let (image, size) = table.image.clone().unwrap();
        let side = (ball_cells(&OTHER) + 1) as usize;
        assert_eq!(size, UVec2::new(side as u32, 6));
        // and a view into the other, in slot 2: the texture made again with its layers, both
        // written in it
        writes.slots.clear();
        table.lay(
            &[Some(small.clone()), None, Some(other.clone())],
            &globes,
            &mut images,
            &mut writes,
        );
        let (image, size) = table
            .image
            .clone()
            .filter(|(again, _)| *again != image)
            .unwrap();
        assert_eq!(size.y, 18);
        assert_eq!(writes.image, image.id());
        let texels = written(&writes, side, 18);
        for (slot, ball) in [(0, &small), (2, &other)] {
            let width = (ball.cells + 1) as usize;
            for (index, wanted) in ball.nodes.iter().enumerate().step_by(97) {
                let (face, row, column) = (
                    index / (width * width),
                    index / width % width,
                    index % width,
                );
                let at = (((slot * 6 + face) * side) + row) * side + column;
                assert_eq!(texels[at], *wanted);
            }
        }
        // the view gone and back, then the player through the portal: the same texture, and
        // only the slots whose ball changed written again
        for (balls, slots) in [
            ([Some(small.clone()), None, None], vec![]),
            ([Some(small.clone()), None, Some(other.clone())], vec![]),
            ([Some(other.clone()), Some(small.clone()), None], vec![0, 1]),
        ] {
            writes.slots.clear();
            table.lay(&balls, &globes, &mut images, &mut writes);
            assert_eq!(table.image.as_ref().unwrap().0, image);
            let written: Vec<_> = writes.slots.iter().map(|(slot, _)| *slot).collect();
            assert_eq!(written, slots);
        }
        // no round world left: no texture
        table.lay(&default(), &Globes::default(), &mut images, &mut writes);
        assert!(table.image.is_none());
    }

    #[test]
    fn what_stands_on_the_ball_of_a_view_into_another_world_is_drawn_through_its_chart() {
        // the player on the Earth, a planet of sheets in its system
        let mut solar = shared::world::solar::test_system();
        solar.planets[0].sheets = Some(OTHER);
        let globes = Globes::of(Some(SMALL), Some(&solar));
        let mut chart = WorldChart::default();
        chart.look(&globes, Some(Vec3::new(20.0, 70.0, 10.0)));
        let twin_eye = Vec3::new(-4096.0 + 30.0, 2700.0, 2048.0 - 12.0);
        chart.look_from_twins(&globes, [None, Some(twin_eye)]);
        let (slot, twin) = chart.holding(twin_eye).expect("the other ball is charted");
        assert_eq!(slot, 2);
        assert!(chart.twin(1).is_none());
        // near its camera, as it is; farther, bent down around the other ball
        assert!(twin.point(twin_eye + Vec3::X).distance(twin_eye + Vec3::X) < 0.05);
        let far = twin_eye + Vec3::new(150.0, -20.0, 0.0);
        assert!(twin.point(far).y < far.y - 10.0, "{}", twin.point(far));
        // a chunk there is tagged with that slot
        let bounds = Aabb::from_min_max(Vec3::ZERO, Vec3::splat(32.0));
        let origin = IVec3::new(-4096, 2688, 2048);
        let (.., tag, on_ball) = twin.chunk(origin, bounds, slot).unwrap();
        assert_eq!((read_tag(tag).3, on_ball.slot), (2, 2));
        // the player's own ball is the player's chart's
        assert_eq!(chart.holding(Vec3::new(40.0, 66.0, 0.0)).unwrap().0, 0);
        // a view onto the player's own ball has no chart of its own
        chart.look_from_twins(&globes, [Some(Vec3::new(100.0, 70.0, 0.0)), None]);
        assert!(chart.twins.iter().all(Option::is_none));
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

    /// The bug caught: a body drawn where it was in the frame before, though it moved or the
    /// camera did (what stays where it was through the same charts is not bent again).
    #[test]
    fn a_body_that_moves_or_is_seen_from_elsewhere_is_drawn_anew() {
        let mut app = App::new();
        let ball = Arc::new(Ball::new(SMALL));
        let eye = Vec3::new(20.0, 70.0, 10.0);
        app.add_plugins(bevy::transform::TransformPlugin);
        bend_from(&mut app, ball.clone(), eye);
        let body = app
            .world_mut()
            .spawn((
                Transform::from_xyz(120.0, 66.0, -90.0),
                Visibility::default(),
            ))
            .id();
        app.update();
        let drawn_at = |app: &App| {
            app.world()
                .get::<GlobalTransform>(body)
                .unwrap()
                .translation()
        };
        // the body moves, then the camera
        let moved = Vec3::new(140.0, 66.0, -70.0);
        app.world_mut()
            .get_mut::<Transform>(body)
            .unwrap()
            .translation = moved;
        app.update();
        assert_eq!(drawn_at(&app), Chart::new(ball.clone(), eye).point(moved));
        let elsewhere = Vec3::new(-60.0, 70.0, 40.0);
        app.world_mut().resource_mut::<WorldChart>().chart =
            Some(Chart::new(ball.clone(), elsewhere));
        app.update();
        assert_eq!(drawn_at(&app), Chart::new(ball, elsewhere).point(moved));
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

/// What the main thread spends on the tables of the balls (`look_at_the_ball`): the Earth's made,
/// then laid out for the shader as the charts change. Run it in an optimised build:
/// `cargo test -p client --profile play --lib bench_chart -- --ignored --nocapture`.
#[cfg(test)]
mod bench {
    use super::*;
    use web_time::Instant;

    fn timed(name: &str, rounds: u32, mut work: impl FnMut()) {
        let start = Instant::now();
        for _ in 0..rounds {
            work();
        }
        let each = start.elapsed().as_secs_f64() * 1000.0 / f64::from(rounds);
        println!("bench_chart {name}: {each:.2} ms");
    }

    #[test]
    #[ignore = "benchmark: run it in release with --ignored"]
    fn bench_chart_tables() {
        let mut earth = None;
        timed("Ball::new(earth)", 5, || {
            earth = Some(Arc::new(Ball::new(Sheets::earth())));
        });
        let earth = earth.unwrap();
        let moon = Arc::new(Ball::new(
            shared::world::solar::round_test_system().planets[0]
                .sheets
                .unwrap(),
        ));
        let solar = shared::world::solar::round_test_system();
        let globes = Globes::of(solar.land, Some(&solar));
        let mut images = Assets::<Image>::default();
        let (mut table, mut writes) = (BallTable::default(), BallWrites::default());
        table.lay(
            &[Some(earth.clone()), None, None],
            &globes,
            &mut images,
            &mut writes,
        );
        // through a portal to the moon and back, the view through it coming and going
        let charts = [
            [Some(earth.clone()), Some(moon.clone()), None],
            [Some(moon.clone()), Some(earth.clone()), None],
            [Some(moon.clone()), None, None],
            [Some(earth.clone()), Some(moon.clone()), None],
        ];
        timed("BallTable::lay (a portal crossed)", 40, || {
            for balls in &charts {
                writes.slots.clear();
                table.lay(balls, &globes, &mut images, &mut writes);
            }
        });
        timed("ball_layers(earth) (render world)", 10, || {
            std::hint::black_box(ball_layers(&earth, 1));
        });
    }

    /// What the bend of the bodies (`bend_the_bodies`, `give_the_bodies_back`) costs a frame
    /// with 2,000 bodies standing still under the chart of the Earth: the median frame with them,
    /// less that without them.
    #[test]
    #[ignore = "benchmark: run it in release with --ignored"]
    fn bench_chart_bodies() {
        let earth = Arc::new(Ball::new(Sheets::earth()));
        let frame = |bend: bool| {
            let mut app = App::new();
            app.add_plugins(bevy::transform::TransformPlugin);
            if bend {
                app.insert_resource(WorldChart {
                    chart: Some(Chart::new(earth.clone(), Vec3::new(20.0, 70.0, 10.0))),
                    ..default()
                })
                .init_resource::<Bent>()
                .add_systems(
                    PostUpdate,
                    (
                        bend_the_bodies.before(bevy::transform::systems::mark_dirty_trees),
                        give_the_bodies_back
                            .after(bevy::transform::systems::sync_simple_transforms),
                    )
                        .in_set(TransformSystems::Propagate),
                );
            }
            for i in 0..2_000 {
                let (x, z) = ((i % 50) as f32 * 7.0 - 175.0, (i / 50) as f32 * 7.0 - 140.0);
                app.world_mut()
                    .spawn((Transform::from_xyz(x, 66.0, z), Visibility::default()));
            }
            for _ in 0..20 {
                app.update();
            }
            // the median frame: the machine's other work stretches some
            let mut frames: Vec<f64> = (0..1_000)
                .map(|_| {
                    let start = Instant::now();
                    app.update();
                    start.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            frames.sort_by(f64::total_cmp);
            frames[frames.len() / 2]
        };
        let (with, without) = (frame(true), frame(false));
        println!(
            "bench_chart bend of 2,000 still bodies: {:.3} ms a frame ({with:.3} - {without:.3})",
            with - without
        );
    }
}
