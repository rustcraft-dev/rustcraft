//! The sea sheet (`docs/rfcs/living-sea.md`, socket S3): one mesh around the camera, at the height
//! of the sea, which the swell of `shared::sea` lifts and lowers in the shader of the liquids
//! (`chunk.wesl`, `swell.wesl`). It is drawn with the material of the liquids, so that it is
//! shaded as the water is: what lies under it, the reflections, the glint of the sun, the tint of
//! the biomes.
//!
//! It is drawn over the columns whose top is the sea, at the height of the sea and open to the sky
//! (`SeaColumn::open` of the sea map, `rendering/sea_map.rs`), within `SHEET_RADIUS` of the camera, and the top faces of the water are not drawn
//! there: never over land, a lake higher up or water under a roof. Its swell fades out toward its
//! rim, where it meets the flat faces beyond. It is drawn only from above the sea, with the water
//! that reflects and refracts the screen (shaders Medium and up, effects on): elsewhere the faces
//! are drawn as before.
//!
//! Its cells are fine near its middle and coarser in rings farther out, and it moves with the
//! camera by whole cells of its coarsest ring, so that its vertices never swim over the waves.

mod bubbles;
mod spray;
mod under;
mod wakes;

use std::collections::HashMap;
use std::sync::LazyLock;

use bevy::asset::{load_embedded_asset, RenderAssetUsages};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, MeshTag, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use shared::sea::{swell_seconds, wind_of, SEA_SURFACE};
use shared::world::liquid::{surface_height, SOURCE_LEVEL};
use shared::world::{BlockId, SEA_LEVEL};
use shared::CHUNK_SIZE;

use crate::camera::{CameraController, EyesInLiquid};
use crate::player::interpolation::RemoteClock;
use crate::portal::PortalCamera;
use crate::shader_assets::embed_shader;
use crate::state::{GameSet, GameState};
use crate::world::chart::{OnBall, Unbent, WorldChart};
use crate::world::meshing::{LIGHT, NORMAL, TILE};
use crate::world::overcast::weather_shading_system;
use crate::world::rendering::sea_map::{update_sea_map_system, SeaMap};
use crate::world::shaders::ShaderFeatures;
use crate::world::time::ClientTime;
use crate::world::voxel::FaceColor;
use crate::world::weather::ClientWeather;
use crate::world::{GlobalMaterial, GraphicsSettings, MaterialResource};
pub use wakes::WAKE_POINTS;
use wakes::{leave_wakes, Wakes};

/// How far from the camera the sheet is drawn, in blocks.
pub const SHEET_RADIUS: f32 = 96.0;

/// The side of the cells of the finest ring of the sheet, in blocks, the cells from its middle to
/// its edge, and the rings: each has cells twice as wide as the one inside it, out to twice as
/// far.
const FINEST_CELL: f32 = 0.5;
const CELLS_TO_EDGE: i32 = 32;
const RINGS: u32 = 4;

/// The sheet moves with the camera by this many blocks, the side of the cells of its coarsest
/// ring: every vertex lands where one was.
const SNAP: f32 = FINEST_CELL * (1 << (RINGS - 1)) as f32;

/// How far the cells of the sheet reach from its middle: the radius around the camera, which is
/// a step of `SNAP` from it at most along each axis, and a column more.
const SHEET_REACH: f32 = SHEET_RADIUS + SNAP * std::f32::consts::SQRT_2 + 2.0;

/// The value of `UV_1.y` of the vertices of the sheet: the colour of the water and the sway that
/// no block has (`Sway` takes 0 to 2), which `chunk.wesl` reads as the sheet's (`SWAY_SEA`).
const SEA_SWAY: u16 = 3;

/// The chunk columns around the camera's looked at for the open sea: the sheet's radius from
/// anywhere in its chunk.
const SEA_REACH: i32 = (SHEET_RADIUS as i32 + CHUNK_SIZE - 1) / CHUNK_SIZE;

/// The steps by which the tag of a chunk of a round world tells where its vertices are placed
/// from (`tag_of` in `world/chart.rs`): the sheet is placed from a block on them, its vertices
/// lying the rest of the way from it.
const TAG_STEP: i32 = 32;

/// The height the sheet is placed from, on a step of `TAG_STEP` under the sea.
const SHEET_FLOOR: i32 = SEA_LEVEL.div_euclid(TAG_STEP) * TAG_STEP;

/// `RUSTCRAFT_NO_SWELL` (any value) leaves the sheet out, the sea drawn as before: a probe for
/// measuring what it costs. Read once.
static NO_SWELL: LazyLock<bool> =
    LazyLock::new(|| std::env::var_os("RUSTCRAFT_NO_SWELL").is_some());

/// What the shaders know of the sea sheet and of the foam (`WeatherShading::sea`, `swell` and
/// `wakes`): where the camera is on the flat land along x and z, the radius of the sheet, 0 while
/// it is not drawn, and the time of the swell (`swell_seconds`); the wind over the sea
/// (`wind_of`), the height of the sea at rest, and the way along x and z its vertices are moved
/// on the ball (`SeaSheet::shift`); the points of the wakes (`Wakes::shading`).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SeaShading {
    pub sea: Vec4,
    pub swell: Vec4,
    pub wakes: [Vec4; WAKE_POINTS],
}

/// The sea sheet, placed from the block `origin`, its vertices drawn with the block texture
/// `tile`. On the ball of a round world its tag places it from the step of `TAG_STEP` under its
/// origin, and the shader moves its vertices by `shift`, along x and z, the rest of the way.
#[derive(Component)]
struct SeaSheet {
    origin: IVec3,
    tile: u32,
    shift: IVec2,
}

/// Whether the sheet is drawn: with the water that reflects and refracts the screen (`water`),
/// the eye of the camera above the sea at rest and out of any water, and the sea near.
fn sheet_shown(water: bool, eye_y: f32, eyes_in_liquid: bool, sea_near: bool) -> bool {
    water && sea_near && !eyes_in_liquid && eye_y > SEA_SURFACE
}

/// Where the sheet is placed from for a camera at `eye`: its middle, on the cells of its
/// coarsest ring, at `SHEET_FLOOR`.
fn sheet_origin(eye: Vec3) -> IVec3 {
    let snapped = (eye.xz() / SNAP).floor() * SNAP;
    IVec3::new(snapped.x as i32, SHEET_FLOOR, snapped.y as i32)
}

/// The block on the steps of `TAG_STEP` a sheet whose origin is `origin` is placed from on the
/// ball, and the way from there to its origin along x and z.
fn on_tag_steps(origin: IVec3) -> (IVec3, IVec2) {
    let stepped = IVec3::new(
        origin.x.div_euclid(TAG_STEP) * TAG_STEP,
        origin.y,
        origin.z.div_euclid(TAG_STEP) * TAG_STEP,
    );
    (stepped, (origin - stepped).xz())
}

/// The box the vertices of the sheet lie in, from its origin moved by `shift`, the swell
/// included.
fn sheet_bounds(shift: IVec2) -> Aabb {
    let middle = Vec3::new(shift.x as f32, sea_rest(), shift.y as f32);
    Aabb::from_min_max(
        middle + Vec3::new(-SHEET_REACH, -2.0, -SHEET_REACH),
        middle + Vec3::new(SHEET_REACH, 3.0, SHEET_REACH),
    )
}

/// The height of the sea at rest above `SHEET_FLOOR`.
fn sea_rest() -> f32 {
    (SEA_LEVEL - SHEET_FLOOR) as f32 + surface_height(SOURCE_LEVEL)
}

/// Moves the sea sheet with the camera, shows it where it is drawn, and tells the shaders of it.
#[allow(clippy::too_many_arguments)]
fn follow_the_camera_with_the_sheet(
    mut commands: Commands,
    (graphics, materials, sea_map): (Res<GraphicsSettings>, Res<MaterialResource>, Res<SeaMap>),
    cameras: Query<
        (&Transform, Has<CameraController>, Has<EyesInLiquid>),
        (With<Camera3d>, Without<PortalCamera>, Without<SeaSheet>),
    >,
    world_chart: Res<WorldChart>,
    mut sheets: Query<(
        Entity,
        &mut SeaSheet,
        &mut Transform,
        &mut Visibility,
        Has<OnBall>,
    )>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shading: ResMut<SeaShading>,
) {
    let Some((camera, _, eyes_in_liquid)) =
        cameras.iter().max_by_key(|(_, controlled, _)| *controlled)
    else {
        return;
    };
    let eye = camera.translation;
    let water = ShaderFeatures::of(graphics.shaders).water && graphics.effects && !*NO_SWELL;
    let mut shown = sheet_shown(
        water,
        eye.y,
        eyes_in_liquid,
        open_sea_near(eye, &world_chart, &sea_map),
    );
    let origin = sheet_origin(eye);

    let tile = materials
        .blocks
        .as_ref()
        .and_then(|blocks| blocks.looks.top_tile(BlockId::Water));
    let liquids = materials.chunk_materials.get(&GlobalMaterial::Liquids);
    let sheet = sheets.iter_mut().next();
    let (Some(tile), Some(liquids)) = (tile, liquids) else {
        return;
    };
    let Some((entity, mut sheet, mut transform, mut visibility, on_ball)) = sheet else {
        if water {
            commands.spawn((
                SeaSheet {
                    origin: IVec3::MAX,
                    tile,
                    shift: IVec2::ZERO,
                },
                Mesh3d(meshes.add(sheet_mesh(tile))),
                MeshMaterial3d(liquids.clone()),
                Transform::from_translation(origin.as_vec3()),
                Visibility::Hidden,
                NotShadowCaster,
                NoFrustumCulling,
                // placed on the ball of a round world as the chunks are, not as a body
                Unbent,
                DespawnOnExit(GameState::Game),
            ));
        }
        return;
    };
    if sheet.tile != tile {
        sheet.tile = tile;
        commands
            .entity(entity)
            .insert(Mesh3d(meshes.add(sheet_mesh(tile))));
    }

    match world_chart.holding(origin.as_vec3()) {
        Some((slot, chart)) => {
            // one sheet of the map holds it all, which the shader bends onto the ball
            let sheets = chart.sheets();
            let face = sheets.face_of(origin.x as f32, origin.z as f32);
            let across = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
                .into_iter()
                .any(|(x, z)| {
                    let corner = origin.as_vec3().xz() + Vec2::new(x, z) * SHEET_REACH;
                    sheets.face_of(corner.x, corner.y) != face
                });
            shown &= !across;
            if shown && (sheet.origin != origin || !on_ball) {
                let (stepped, shift) = on_tag_steps(origin);
                if let Some((placed, _, tag, on_ball)) =
                    chart.chunk(stepped, sheet_bounds(shift), slot)
                {
                    *transform = placed;
                    commands.entity(entity).insert((tag, on_ball));
                    sheet.origin = origin;
                    sheet.shift = shift;
                }
            }
        }
        None => {
            if on_ball {
                commands.entity(entity).remove::<(MeshTag, OnBall)>();
            }
            if sheet.origin != origin || on_ball {
                *transform = Transform::from_translation(origin.as_vec3());
                sheet.origin = origin;
                sheet.shift = IVec2::ZERO;
            }
        }
    }
    let wanted = if shown {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    visibility.set_if_neq(wanted);

    let radius = if shown { SHEET_RADIUS } else { 0.0 };
    let sea = Vec4::new(eye.x, eye.z, radius, shading.sea.w);
    let shift = sheet.shift.as_vec2();
    let swell = Vec4::new(shading.swell.x, shading.swell.y, shift.x, shift.y);
    if shading.sea != sea || shading.swell != swell {
        shading.sea = sea;
        shading.swell = swell;
    }
}

/// Tells the shaders the time of the swell, the wind over the sea, the height of the sea at rest
/// and the points of the wakes near the open sea, the sheet drawn or not: the foam is drawn on the
/// top faces of the sea too.
fn tell_the_shaders_of_the_sea(
    weather: Option<Res<ClientWeather>>,
    (clock, time, real): (Option<Res<RemoteClock>>, Res<ClientTime>, Res<Time<Real>>),
    (world_chart, sea_map): (Res<WorldChart>, Res<SeaMap>),
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<PortalCamera>)>,
    wakes: Res<Wakes>,
    mut shading: ResMut<SeaShading>,
) {
    // Far from the open sea there is no foam to move: the time stands still, and the weather is
    // not written again each frame
    let near = cameras
        .iter()
        .any(|camera| open_sea_near(camera.translation(), &world_chart, &sea_map));
    if !near {
        let still = SeaShading {
            wakes: [Vec4::ZERO; WAKE_POINTS],
            ..*shading
        };
        shading.set_if_neq(still);
        return;
    }
    let tick = clock
        .and_then(|clock| clock.render_tick(real.elapsed_secs_f64()))
        .unwrap_or(time.0 as f64);
    let wind = weather.map_or(0.0, |weather| wind_of(weather.rain, weather.thunder));
    let told = SeaShading {
        sea: shading.sea.with_w(swell_seconds(tick)),
        swell: Vec4::new(wind, SEA_SURFACE, shading.swell.z, shading.swell.w),
        wakes: wakes.shading(real.elapsed_secs_f64()),
    };
    shading.set_if_neq(told);
}

/// Whether the open sea lies within `SEA_REACH` chunks of `eye`, on the maps of the world.
fn open_sea_near(eye: Vec3, world_chart: &WorldChart, sea_map: &SeaMap) -> bool {
    let on_the_maps = world_chart
        .on_the_maps(eye.x, eye.z)
        .cell(eye.floor().as_ivec3())
        .xz();
    sea_map.open_sea_near(on_the_maps.div_euclid(IVec2::splat(CHUNK_SIZE)), SEA_REACH)
}

/// The point, in units of `FINEST_CELL` from the middle of the sheet, of the vertex `index`.
type Point = IVec2;

/// The mesh of the sea sheet, its vertices drawn with the block texture `tile`: rings of cells
/// around its middle, at the height of the sea at rest above its origin, out to `SHEET_REACH`.
/// `UV_0` holds, for the vertices of the edge of a ring that the coarser ring outside it has not,
/// the way to the two beside them along that edge, whose mean they take in the shader (none
/// elsewhere), so that no crack opens between the rings.
pub(crate) fn sheet_mesh(tile: u32) -> Mesh {
    let mut points: Vec<Point> = Vec::new();
    let mut index_of: HashMap<Point, u32> = HashMap::new();
    let mut indices: Vec<u16> = Vec::new();
    let mut vertex = |point: Point| -> u16 {
        *index_of.entry(point).or_insert_with(|| {
            points.push(point);
            (points.len() - 1) as u32
        }) as u16
    };
    for ring in 0..RINGS {
        let cell = 1 << ring;
        let edge = CELLS_TO_EDGE * cell;
        let inner = if ring == 0 { 0 } else { edge / 2 };
        for i in (-edge..edge).step_by(cell as usize) {
            for j in (-edge..edge).step_by(cell as usize) {
                let inside = (-inner..inner).contains(&i) && (-inner..inner).contains(&j);
                // the point of the cell nearest the middle
                let near = IVec2::new(0.clamp(i, i + cell), 0.clamp(j, j + cell)).as_vec2();
                if inside || near.length() * FINEST_CELL > SHEET_REACH {
                    continue;
                }
                let a = vertex(Point::new(i, j));
                let b = vertex(Point::new(i, j + cell));
                let c = vertex(Point::new(i + cell, j + cell));
                let d = vertex(Point::new(i + cell, j));
                // counterclockwise seen from above
                indices.extend([a, b, c, a, c, d]);
            }
        }
    }
    let rest = sea_rest();
    let positions: Vec<[f32; 3]> = points
        .iter()
        .map(|point| {
            [
                point.x as f32 * FINEST_CELL,
                rest,
                point.y as f32 * FINEST_CELL,
            ]
        })
        .collect();
    let stitches: Vec<[f32; 2]> = points
        .iter()
        .map(|point| stitch(*point).to_array())
        .collect();
    let count = points.len();
    let code = FaceColor::Water.index() << 2 | SEA_SWAY << 4;
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(
        NORMAL,
        VertexAttributeValues::Snorm8x4(vec![[0, 127, 0, 0]; count]),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, stitches);
    mesh.insert_attribute(
        TILE,
        VertexAttributeValues::Unorm16x2(vec![[tile as u16, code]; count]),
    );
    // the full light of the sky, no light of the blocks, nothing that shades a corner
    mesh.insert_attribute(
        LIGHT,
        VertexAttributeValues::Unorm8x4(vec![[255, 0, 255, 255]; count]),
    );
    mesh.insert_indices(Indices::U16(indices));
    mesh
}

/// The way, in blocks, from the vertex at `point` (`sheet_mesh`) to the two beside it on the edge
/// of its ring that the coarser ring outside has not: zero for every other vertex.
fn stitch(point: Point) -> Vec2 {
    for ring in 1..RINGS {
        // the inner edge of the ring, and the side of its cells
        let edge = CELLS_TO_EDGE << (ring - 1);
        let cell = 1 << ring;
        let half = (cell / 2) as f32 * FINEST_CELL;
        if point.x.abs() == edge && point.y.abs() <= edge && point.y.rem_euclid(cell) != 0 {
            return Vec2::new(0.0, half);
        }
        if point.y.abs() == edge && point.x.abs() <= edge && point.x.rem_euclid(cell) != 0 {
            return Vec2::new(half, 0.0);
        }
    }
    Vec2::ZERO
}

/// The sea sheet and its swell.
pub fn sea_plugin(app: &mut App) {
    // `client::world::sea::swell`, found by name once loaded: its handle is kept for good
    embed_shader!(app, "swell.wesl");
    std::mem::forget::<Handle<Shader>>(load_embedded_asset!(&*app, "swell.wesl"));
    app.add_plugins(under::under_the_sea_plugin);
    app.init_resource::<SeaShading>()
        .init_resource::<Wakes>()
        .init_resource::<bubbles::Bubbles>()
        .add_systems(
            OnExit(GameState::Game),
            |mut shading: ResMut<SeaShading>,
             mut wakes: ResMut<Wakes>,
             mut bubbles: ResMut<bubbles::Bubbles>| {
                *shading = SeaShading::default();
                *wakes = Wakes::default();
                *bubbles = bubbles::Bubbles::default();
            },
        )
        .add_systems(
            Update,
            (
                follow_the_camera_with_the_sheet
                    .after(update_sea_map_system)
                    .after(GameSet::Camera),
                leave_wakes.after(GameSet::Camera),
                bubbles::blow_bubbles.after(GameSet::Camera),
                spray::throw_spray.after(follow_the_camera_with_the_sheet),
                tell_the_shaders_of_the_sea
                    .after(follow_the_camera_with_the_sheet)
                    .after(leave_wakes),
            )
                .before(weather_shading_system)
                .run_if(in_state(GameState::Game)),
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::wgsl_constant;
    use shared::sea::{
        Wave, CALM_AMPLITUDE, FRINGE, FRINGE_WHITE, LOOP_SECS, SHOAL_FROM, SHOAL_FULL, SHOAL_LEAST,
        STEEPNESS, STORM_AMPLITUDE, STORM_WIND, SURF_CALM, SURF_DEPTH, SURF_REACH_CALM,
        SURF_REACH_STORM, SURF_TRAIL, SURF_WAVE, WAKE_SECS, WAKE_SPREAD, WAKE_WIDTH, WAVES,
        WHITECAP_CREST_GALE, WHITECAP_CREST_LOW, WHITECAP_WIND,
    };

    /// The numbers of the vector constant `name` in the WGSL `source`.
    fn wgsl_vector(source: &str, name: &str) -> Vec<f32> {
        let line = source
            .lines()
            .find(|line| line.starts_with(&format!("const {name}:")))
            .unwrap_or_else(|| panic!("no {name} in the shader"));
        let inside = line
            .split_once(">(")
            .and_then(|(_, rest)| rest.split_once(')'))
            .unwrap_or_else(|| panic!("{name} is not a vector: {line}"))
            .0;
        inside
            .split(',')
            .map(|n| n.trim().parse().unwrap())
            .collect()
    }

    #[test]
    fn the_shader_swells_the_sea_as_the_game_does() {
        let source = include_str!("swell.wesl");
        for (name, value) in [
            ("SWELL_LOOP", LOOP_SECS as f32),
            ("SWELL_CALM", CALM_AMPLITUDE),
            ("SWELL_STORM", STORM_AMPLITUDE),
            ("SWELL_STEEPNESS", STEEPNESS),
            ("SHOAL_LEAST", SHOAL_LEAST),
            ("SHOAL_FROM", SHOAL_FROM),
            ("SHOAL_FULL", SHOAL_FULL),
            ("SURF_REACH_CALM", SURF_REACH_CALM),
            ("SURF_REACH_STORM", SURF_REACH_STORM),
            ("SURF_TRAIL", SURF_TRAIL),
            ("SURF_DEPTH", SURF_DEPTH),
            ("FRINGE", FRINGE),
            ("FRINGE_WHITE", FRINGE_WHITE),
            ("SURF_CALM", SURF_CALM),
            ("WHITECAP_WIND", WHITECAP_WIND),
            ("WHITECAP_CREST_LOW", WHITECAP_CREST_LOW),
            ("WHITECAP_CREST_GALE", WHITECAP_CREST_GALE),
            ("STORM_WIND", STORM_WIND),
            ("WAKE_SECS", WAKE_SECS),
            ("WAKE_SPREAD", WAKE_SPREAD),
            ("WAKE_WIDTH", WAKE_WIDTH),
        ] {
            assert_eq!(wgsl_constant(source, name), value, "{name}");
        }
        for (i, wave) in WAVES.iter().enumerate() {
            let Wave {
                direction,
                wavelength,
                cycles,
                share,
                phase,
            } = *wave;
            assert_eq!(
                wgsl_vector(source, &format!("SWELL_WAVE_{i}")),
                [direction[0], direction[1], wavelength, cycles],
                "wave {i}"
            );
            assert_eq!(
                wgsl_vector(source, &format!("SWELL_SHARE_{i}")),
                [share, phase],
                "wave {i}"
            );
        }
        // and no wave of the shader that the game has not
        assert!(!source.contains(&format!("SWELL_WAVE_{}:", WAVES.len())));
        // the shader times the surf by the wave the game does
        assert!(source.contains(&format!("let wave = SWELL_WAVE_{SURF_WAVE};")));
        assert!(source.contains(&format!("SWELL_SHARE_{SURF_WAVE}.y")));
    }

    #[test]
    fn the_chunk_shader_knows_the_sheet_by_its_sway() {
        let source = include_str!("../rendering/chunk.wesl");
        assert_eq!(
            source
                .lines()
                .find_map(|line| line.strip_prefix("const SWAY_SEA: u32 = "))
                .expect("SWAY_SEA in chunk.wesl"),
            format!("{SEA_SWAY}u;")
        );
        // a sway no block has
        assert!(shared::content::Sway::Top.index() < SEA_SWAY);
    }

    #[test]
    fn the_sheet_is_drawn_only_from_above_the_sea_with_the_water_of_the_shaders() {
        assert!(sheet_shown(true, SEA_SURFACE + 2.0, false, true));
        // the water of the shaders off (shaders Off or Low, or the effects off)
        assert!(!sheet_shown(false, SEA_SURFACE + 2.0, false, true));
        // under the sea, the faces of the water are drawn as before
        assert!(!sheet_shown(true, SEA_SURFACE - 2.0, false, true));
        assert!(!sheet_shown(true, SEA_SURFACE + 2.0, true, true));
        // no sea near
        assert!(!sheet_shown(true, SEA_SURFACE + 2.0, false, false));
    }

    /// The points of the vertices of `mesh`, along x and z.
    fn points(mesh: &Mesh) -> Vec<Vec2> {
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no positions");
        };
        positions.iter().map(|p| Vec2::new(p[0], p[2])).collect()
    }

    #[test]
    fn the_sheet_covers_its_radius_wherever_the_camera_is_in_its_step() {
        let mesh = sheet_mesh(0);
        let points = points(&mesh);
        let Some(Indices::U16(indices)) = mesh.indices() else {
            panic!("16-bit indices");
        };
        let triangles: Vec<[Vec2; 3]> = indices
            .chunks(3)
            .map(|t| [0, 1, 2].map(|k| points[t[k] as usize]))
            .collect();
        let covered = |p: Vec2| {
            triangles.iter().any(|[a, b, c]| {
                let side = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u);
                let (x, y, z) = (side(*a, *b), side(*b, *c), side(*c, *a));
                (x >= 0.0 && y >= 0.0 && z >= 0.0) || (x <= 0.0 && y <= 0.0 && z <= 0.0)
            })
        };
        // the camera at the far corner of its step, and the columns at the radius all around it
        let camera = Vec2::splat(SNAP - 0.01);
        for k in 0..72 {
            let way = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 72.0);
            let p = camera + way * (SHEET_RADIUS + 1.0);
            assert!(covered(p), "{p} is not under the sheet");
        }
        assert!(covered(Vec2::ZERO));
    }

    #[test]
    fn the_vertices_between_two_rings_are_stitched_to_the_coarser_one() {
        let mesh = sheet_mesh(0);
        let points = points(&mesh);
        let Some(VertexAttributeValues::Float32x2(stitches)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no stitches");
        };
        let held = |p: Vec2| points.iter().any(|q| q.distance(p) < 1e-4);
        let mut stitched = 0;
        for (p, s) in points.iter().zip(stitches) {
            let s = Vec2::from(*s);
            if s != Vec2::ZERO {
                stitched += 1;
                // its two neighbours along the edge are vertices of the coarser ring
                assert!(held(*p - s) && held(*p + s), "{p} by {s}");
            }
        }
        assert!(stitched > 0);
    }

    #[test]
    fn the_sheet_is_one_draw_within_its_budget_and_steps_by_its_coarsest_cells() {
        let mesh = sheet_mesh(0);
        // one draw of about 40,000 vertices at the most (`docs/rfcs/living-sea.md`)
        assert!(mesh.count_vertices() <= 40_000, "{}", mesh.count_vertices());
        // the camera moves within a step: the sheet stays; a step further, it moves by one
        let eye = Vec3::new(0.2, 80.0, -0.1);
        let origin = sheet_origin(eye);
        assert_eq!(sheet_origin(eye + Vec3::new(SNAP * 0.7, 0.0, 0.0)), origin);
        assert_eq!(
            sheet_origin(eye + Vec3::new(SNAP, 30.0, -SNAP)),
            origin + IVec3::new(SNAP as i32, 0, -(SNAP as i32))
        );
        // by whole cells of every ring
        for ring in 0..RINGS {
            assert_eq!(SNAP % (FINEST_CELL * (1 << ring) as f32), 0.0);
        }
    }

    /// The tag of a chunk of a round world places it by steps (`tag_of`): a sheet placed from
    /// anywhere else was drawn a step under the sea, out of sight.
    #[test]
    fn on_a_round_world_the_sheet_is_placed_from_a_step_its_tag_tells_and_rests_at_the_sea() {
        assert_eq!(SHEET_FLOOR.rem_euclid(TAG_STEP), 0);
        assert!((SHEET_FLOOR as f32 + sea_rest() - SEA_SURFACE).abs() < 1e-4);
        for eye in [
            Vec3::new(0.2, 80.0, -0.1),
            Vec3::new(-4_093.0, 70.0, 3_999.5),
            Vec3::new(37.0, 64.0, -61.0),
        ] {
            let origin = sheet_origin(eye);
            let (stepped, shift) = on_tag_steps(origin);
            assert_eq!(stepped.xz().rem_euclid(IVec2::splat(TAG_STEP)), IVec2::ZERO);
            assert_eq!(stepped.y, origin.y);
            assert_eq!(stepped + IVec3::new(shift.x, 0, shift.y), origin);
            // its box still holds its vertices, which the shader moves by `shift`
            let bounds = sheet_bounds(shift);
            let middle = Vec3::from(bounds.center);
            assert!((middle.xz() - shift.as_vec2()).length() < 1e-4);
            assert!(bounds.half_extents.x >= SHEET_REACH && bounds.half_extents.z >= SHEET_REACH);
        }
    }
}
