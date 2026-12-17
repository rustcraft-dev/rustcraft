//! The moving sea around the boats as the client shows it (`docs/rfcs/ship-modules.md`, The
//! moving sea): the swell now (`SeaNow`), the living sea's (`shared::sea`), timed on the server's
//! clock and raised by the weather as the sea sheet's is, so that the spray, the slaps and the
//! creaks of a hull come with the waves it rides; and the foam wake a boat under way leaves on
//! water that is not the open sea, which lingers and breaks up as it fades.
//!
//! These wakes are one mesh for all the boats, made again each frame from the points each one
//! laid behind its stern: a ribbon on the water widening with its age, drawn with a foam texture
//! that a mask erodes as the foam fades. It lies on the flat surface of the blocks: on the open
//! sea, whose skin swells, the shaders draw the wake on it instead (`world::sea::wakes`), and a
//! boat leaves no ribbon there (`ribbon_wanted`).

use std::collections::VecDeque;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use shared::sea::{self, Swell};
use shared::vehicles::flight::Axes;
use shared::vehicles::modules::{core_of, is_filling};
use shared::vehicles::parts::parts_of;
use shared::vehicles::swell::{self, water_top};
use shared::vehicles::{Vehicle, VehicleId};
use shared::world::liquid::{liquid_height, surface_height};
use shared::world::{ChunkMap, ToolKind};

use crate::player::interpolation::RemoteClock;
use crate::state::GameState;
use crate::world::weather::ClientWeather;
use crate::world::ClientWorldMap;

/// How far from the camera a boat leaves a wake, in blocks.
const SEEN_FROM: f32 = 96.0;
/// Below this speed, in blocks/s, a boat leaves no wake; from `FULL_SPEED` its foam is thickest.
const QUIET_SPEED: f32 = 1.2;
const FULL_SPEED: f32 = 10.0;
/// How long the foam of a wake lingers, in seconds, and how far apart its points are laid, in
/// blocks.
const WAKE_LIFE: f32 = 9.0;
const POINT_EVERY: f32 = 0.9;
/// How fast a wake widens, in blocks a second on each side, and the most it widens to, as many
/// times its width at the stern.
const SPREAD: f32 = 0.45;
const WIDEST: f32 = 3.0;
/// How far over the surface of the water the foam lies, in blocks.
const LIFT: f32 = 0.03;
/// The blocks along a wake its foam texture covers once.
const TEXTURE_LENGTH: f32 = 6.0;
/// The alpha under which the foam is not drawn: the texture's times the points'.
const CUTOFF: f32 = 0.5;
/// The most points kept per boat, beyond which the oldest go.
const MOST_POINTS: usize = 256;

/// The swell of the open sea at this moment, the one the sea sheet draws (`world::sea`).
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct SeaNow {
    /// The time of the swell (`sea::swell_seconds`).
    pub seconds: f32,
    /// The wind over the sea (`sea::wind_of`).
    pub wind: f32,
}

impl SeaNow {
    /// The height of the swell over `at`, from its trough to its rest: none off the open sea.
    pub fn amplitude_at(&self, world: &ChunkMap, at: Vec3) -> f32 {
        sea::sea_depth(world, at.xz().floor().as_ivec2()).map_or(0.0, |depth| {
            sea::amplitude(self.wind) * sea::shoaling(depth)
        })
    }

    /// The skin of the sea over `at`, `None` off the open sea, whose water lies still.
    pub fn swell_at(&self, world: &ChunkMap, at: Vec3) -> Option<Swell> {
        swell::surface(world, at, self.seconds, self.wind).map(|(swell, _)| swell)
    }
}

/// How rough a swell of `amplitude` is, from 0 to 1: 1 in the strongest storm.
pub fn roughness(amplitude: f32) -> f32 {
    (amplitude / sea::STORM_AMPLITUDE).clamp(0.0, 1.0)
}

/// The height of the surface of the water under or around `at`, within a few blocks, as its
/// blocks draw it.
pub fn water_surface(world: &ChunkMap, at: Vec3) -> Option<f32> {
    let top = water_top(world, at, 4)?;
    Some(top.y as f32 + liquid_height(world, top).unwrap_or(surface_height(0)))
}

/// What of a hull the sea meets, read again when its blocks change: the cells of its keel (with
/// nothing under them) and whether it is of wood.
#[derive(Default)]
pub struct Hull {
    pub revision: u64,
    pub keel: Vec<IVec3>,
    /// Whether most of its keel is of wood (blocks broken by an axe): it creaks.
    pub wooden: bool,
    /// The way it goes ahead, in its grid's axes (`flight::Axes`).
    pub ahead: Vec3,
}

impl Hull {
    pub fn of(vehicle: &Vehicle) -> Self {
        let mut keel: Vec<IVec3> = vehicle
            .blocks()
            .map(|(cell, _)| cell)
            .filter(|cell| vehicle.block(*cell - IVec3::Y).is_none())
            .collect();
        keel.sort_by_key(|cell| cell.to_array());
        // the cells of a module are its frame: what it is made of is its core's
        let made_of = |cell: &IVec3| {
            let block = vehicle.block(*cell)?;
            let id = if is_filling(block.id) {
                core_of(&vehicle.grid, *cell).map_or(block.id, |(_, core)| core.id)
            } else {
                block.id
            };
            Some(id.is_mined_faster_by(ToolKind::Axe))
        };
        let axed = keel
            .iter()
            .filter(|cell| made_of(cell) == Some(true))
            .count();
        Self {
            revision: vehicle.revision(),
            wooden: axed * 2 > keel.len(),
            keel,
            ahead: Axes::of(&parts_of(vehicle.blocks())).forward,
        }
    }

    /// The hull of `vehicle` from `hulls`, read again if its blocks changed.
    pub fn cached<'a>(
        hulls: &'a mut HashMap<VehicleId, Hull>,
        id: VehicleId,
        vehicle: &Vehicle,
    ) -> &'a Hull {
        let hull = hulls.entry(id).or_insert_with(|| Hull::of(vehicle));
        if hull.revision != vehicle.revision() {
            *hull = Hull::of(vehicle);
        }
        hull
    }

    /// The cells of its keel at its end toward `ahead` (a way in the grid's axes), the last
    /// `depth` blocks of it, and its width across that way, in blocks.
    pub fn end(&self, ahead: Vec3, depth: f32) -> (Vec<IVec3>, f32) {
        let along = |cell: &IVec3| (cell.as_vec3() + 0.5).dot(ahead);
        let front = self.keel.iter().map(along).fold(f32::MIN, f32::max);
        let side = Vec3::Y.cross(ahead).normalize_or(Vec3::X);
        let across = |cell: &IVec3| (cell.as_vec3() + 0.5).dot(side);
        let (lo, hi) = self
            .keel
            .iter()
            .map(across)
            .fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        let end = self
            .keel
            .iter()
            .filter(|cell| along(cell) >= front - depth)
            .copied()
            .collect();
        (end, (hi - lo + 1.0).max(1.0))
    }
}

/// How much a boat going at `speed` blocks/s churns the water: none below `QUIET_SPEED`, all at
/// `FULL_SPEED`.
pub fn churn(speed: f32) -> f32 {
    ((speed - QUIET_SPEED) / (FULL_SPEED - QUIET_SPEED)).clamp(0.0, 1.0)
}

/// A point of a wake.
#[derive(Clone, Copy, Debug)]
struct Point {
    /// On the water, behind the stern.
    at: Vec3,
    /// Across the wake, of length 1, level.
    side: Vec3,
    /// Half its width when laid.
    half: f32,
    /// When it was laid, in seconds of the client's clock.
    born: f32,
    /// How far along its wake it lies, in blocks: where the foam texture is on it.
    along: f32,
    /// How thick its foam is, from 0 to 1.
    thick: f32,
    /// Whether it starts a piece of the wake: the one before it does not join it.
    starts: bool,
}

/// The wake of a boat.
#[derive(Default)]
struct Wake {
    /// The newest last.
    points: VecDeque<Point>,
    along: f32,
    /// Where it was laid last, while it goes on.
    last: Option<Vec3>,
}

/// The wakes, by boat, and how they are drawn.
#[derive(Resource, Default)]
pub struct Wakes {
    wakes: HashMap<VehicleId, Wake>,
    hulls: HashMap<VehicleId, Hull>,
    drawn: Option<(Entity, Handle<Mesh>)>,
}

pub fn sea_plugin(app: &mut App) {
    app.init_resource::<SeaNow>()
        .init_resource::<Wakes>()
        .add_systems(OnExit(GameState::Game), forget_wakes)
        .add_systems(
            Update,
            (feel_the_sea, (lay_wakes, draw_wakes).chain())
                .chain()
                .after(super::pose_vehicles)
                .run_if(in_state(GameState::Game)),
        );
}

/// The swell of this moment: the server's clock as drawn, and the weather as heard.
fn feel_the_sea(
    time: Res<Time<Real>>,
    clock: Option<Res<RemoteClock>>,
    weather: Res<ClientWeather>,
    mut sea: ResMut<SeaNow>,
) {
    let tick = clock.and_then(|clock| clock.render_tick(time.elapsed_secs_f64()));
    sea.seconds = sea::swell_seconds(tick.unwrap_or_default());
    sea.wind = sea::wind_of(weather.rain, weather.thunder);
}

/// Whether a boat leaves the ribbon of foam at `at`: not on the open sea, where the shaders draw
/// the wakes (`world::sea::wakes`), with the graphics effects on or off: it would leave two.
fn ribbon_wanted(world: &ChunkMap, at: Vec3) -> bool {
    sea::sea_depth(world, at.xz().floor().as_ivec2()).is_none()
}

/// Lays the points of the wakes behind the sterns of the boats under way near the camera, and
/// lets go of the faded ones.
fn lay_wakes(
    time: Res<Time<Real>>,
    world: Res<ClientWorldMap>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut wakes: ResMut<Wakes>,
) {
    let now = time.elapsed_secs();
    let Wakes { wakes, hulls, .. } = &mut *wakes;
    for wake in wakes.values_mut() {
        wake.fade(now);
    }
    let vehicles = world.blocks.vehicles();
    hulls.retain(|id, _| vehicles.contains(*id));
    wakes.retain(|id, wake| !wake.points.is_empty() || vehicles.contains(*id));
    let Some(eye) = cameras.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    for (id, vehicle) in vehicles.near(eye, SEEN_FROM) {
        let wake = wakes.entry(id).or_default();
        let hull = Hull::cached(hulls, id, vehicle);
        let ahead = hull.ahead;
        // a wake behind a hull going ahead: none astern, nor skidding sideways
        let speed = vehicle
            .velocity
            .with_y(0.0)
            .dot(vehicle.pose.dir_to_world(ahead));
        if hull.keel.is_empty() || speed < QUIET_SPEED {
            wake.last = None;
            continue;
        }
        let (stern, width) = hull.end(-ahead, 1.0);
        let middle = stern.iter().map(|cell| cell.as_vec3() + 0.5).sum::<Vec3>()
            / stern.len() as f32
            - ahead * 0.5;
        let at = vehicle.pose.to_world(middle - Vec3::Y * 0.5);
        let Some(surface) = water_surface(&world.blocks, at) else {
            wake.last = None;
            continue;
        };
        if !ribbon_wanted(&world.blocks, at) {
            wake.last = None;
            continue;
        }
        let at = Vec3::new(at.x, surface + LIFT, at.z);
        let back = vehicle.pose.dir_to_world(-ahead);
        wake.lay(now, at, back, width, speed);
    }
}

impl Wake {
    /// Lets go of the points faded by `now`.
    fn fade(&mut self, now: f32) {
        while (self.points.front()).is_some_and(|point| now - point.born > WAKE_LIFE) {
            self.points.pop_front();
        }
    }

    /// A stern `width` wide at `at` on the water at `now`, going at `speed` toward the way
    /// opposite to `back`: a point of the wake there once it went `POINT_EVERY` from the last;
    /// one that jumped far from it starts a new piece.
    fn lay(&mut self, now: f32, at: Vec3, back: Vec3, width: f32, speed: f32) {
        let gone = self.last.map(|last| last.distance(at));
        if gone.is_some_and(|gone| gone < POINT_EVERY) {
            return;
        }
        let starts = gone.is_none_or(|gone| gone > POINT_EVERY * 4.0);
        self.along += gone.filter(|_| !starts).unwrap_or(0.0);
        let mut side = Vec3::new(-back.z, 0.0, back.x).normalize_or(Vec3::X);
        // the same way as the last one's, for the ribbon not to twist
        if (self.points.back()).is_some_and(|last| !starts && last.side.dot(side) < 0.0) {
            side = -side;
        }
        self.points.push_back(Point {
            at,
            side,
            half: width * 0.5,
            born: now,
            along: self.along,
            thick: 0.35 + 0.65 * churn(speed),
            starts,
        });
        self.last = Some(at);
        if self.points.len() > MOST_POINTS {
            self.points.pop_front();
        }
    }
}

/// Makes the mesh of the wakes again from their points.
fn draw_wakes(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut wakes: ResMut<Wakes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut shown: Query<&mut Visibility>,
) {
    let now = time.elapsed_secs();
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut colours: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for wake in wakes.wakes.values() {
        let mut joined = false;
        for point in &wake.points {
            let age = now - point.born;
            let left = (1.0 - age / WAKE_LIFE).clamp(0.0, 1.0);
            let half = point.half * (1.0 + (SPREAD * age / point.half.max(0.5)).min(WIDEST - 1.0));
            let first = positions.len() as u32;
            positions.push((point.at - point.side * half).to_array());
            positions.push((point.at + point.side * half).to_array());
            let v = point.along / TEXTURE_LENGTH;
            uvs.push([0.0, v]);
            uvs.push([1.0, v]);
            // the foam fades from its thinnest froth in: the mask (`CUTOFF`) keeps less of it,
            // none once it is gone
            let alpha = CUTOFF * (1.0 + 3.0 * point.thick * left.sqrt());
            colours.push([1.0, 1.0, 1.0, alpha]);
            colours.push([1.0, 1.0, 1.0, alpha]);
            if joined && !point.starts {
                let a = first - 2;
                indices.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
            }
            joined = true;
        }
    }
    let Some((entity, handle)) = wakes.drawn.clone() else {
        if indices.is_empty() {
            return;
        }
        let material = materials.add(StandardMaterial {
            base_color: Color::srgb(0.93, 0.96, 0.98),
            base_color_texture: Some(images.add(foam_image())),
            alpha_mode: AlphaMode::Mask(CUTOFF),
            perceptual_roughness: 0.9,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        let handle = meshes.add(wake_mesh(positions, uvs, colours, indices));
        let entity = commands
            .spawn((
                Name::new("Wakes"),
                Mesh3d(handle.clone()),
                MeshMaterial3d(material),
                Transform::default(),
                NoFrustumCulling,
                NotShadowCaster,
                NotShadowReceiver,
                DespawnOnExit(GameState::Game),
            ))
            .id();
        wakes.drawn = Some((entity, handle));
        return;
    };
    let Ok(mut visibility) = shown.get_mut(entity) else {
        wakes.drawn = None;
        return;
    };
    if indices.is_empty() {
        *visibility = Visibility::Hidden;
        return;
    }
    *visibility = Visibility::Inherited;
    if let Some(mut mesh) = meshes.get_mut(&handle) {
        *mesh = wake_mesh(positions, uvs, colours, indices);
    }
}

fn wake_mesh(
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
) -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions.clone())
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 1.0, 0.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}

/// A cheap hash of a cell of the foam's noise, from 0 to 1.
fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// Value noise of cells `cell` pixels wide, repeating every `period` cells along the wake.
fn noise(x: f32, y: f32, cell: f32, period: i32) -> f32 {
    let (fx, fy) = (x / cell, y / cell);
    let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
    let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let at = |x: i32, y: i32| hash(x, y.rem_euclid(period));
    let top = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * sx;
    let bottom = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * sx;
    top + (bottom - top) * sy
}

/// The foam of a wake: patches of froth, thick down its middle where the screw churns and along
/// the two lines of its bow waves, thin between and at its edges. Its alpha is how thick the
/// froth is: the mask keeps less of it as the wake fades. Across the wake along x, repeating
/// along it along y.
fn foam_image() -> Image {
    let (width, height) = (64u32, 192u32);
    let mut data = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let (fx, fy) = (x as f32, y as f32);
            let u = (fx + 0.5) / width as f32;
            let froth = 0.55 * noise(fx, fy, 12.0, (height / 12) as i32)
                + 0.3 * noise(fx, fy, 6.0, (height / 6) as i32)
                + 0.15 * noise(fx, fy, 3.0, (height / 3) as i32);
            let middle = 1.0 - ((u - 0.5).abs() / 0.22).min(1.0);
            let lines = 1.0 - (((u - 0.5).abs() - 0.38).abs() / 0.1).min(1.0);
            let edge = ((0.5 - (u - 0.5).abs()) / 0.06).clamp(0.0, 1.0);
            let profile = (0.75 * middle + 0.6 * lines + 0.25).min(1.0) * edge;
            let alpha = (froth * profile * 1.5).clamp(0.0, 1.0);
            let shade = (215.0 + 40.0 * froth) as u8;
            data.extend_from_slice(&[shade, shade, 255, (alpha * 255.0) as u8]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

fn forget_wakes(mut wakes: ResMut<Wakes>) {
    *wakes = Wakes::default();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a boat on the open sea leaving two wakes, the ribbon over the shaders'
    /// rings, or none on a lake, where the shaders draw none.
    #[test]
    fn a_boat_leaves_one_wake_on_the_open_sea_and_on_a_lake() {
        use shared::world::{BlockId, SEA_LEVEL};
        let mut world = ChunkMap::with_loaded_region(
            IVec3::new(-16, SEA_LEVEL - 16, -16),
            IVec3::new(15, SEA_LEVEL + 15, 15),
        );
        world.fill_box(
            IVec3::new(-16, SEA_LEVEL - 12, -16),
            IVec3::new(-1, SEA_LEVEL, 15),
            BlockId::Water,
        );
        world.fill_box(
            IVec3::new(0, SEA_LEVEL - 12, -16),
            IVec3::new(15, SEA_LEVEL + 2, 15),
            BlockId::Stone,
        );
        world.fill_box(
            IVec3::new(4, SEA_LEVEL + 1, -4),
            IVec3::new(12, SEA_LEVEL + 3, 4),
            BlockId::Water,
        );
        let sea = Vec3::new(-8.0, SEA_LEVEL as f32 + 0.5, 0.0);
        let lake = Vec3::new(8.0, SEA_LEVEL as f32 + 3.5, 0.0);
        assert!(!ribbon_wanted(&world, sea));
        assert!(ribbon_wanted(&world, lake));
    }

    /// The bug caught: a foam that the mask keeps whole or eats whole, whatever its age: the wake
    /// would not break up as it fades.
    #[test]
    fn the_foam_has_thick_and_thin_froth_to_erode() {
        let image = foam_image();
        let alphas: Vec<u8> = image
            .data
            .as_ref()
            .unwrap()
            .chunks(4)
            .map(|pixel| pixel[3])
            .collect();
        let kept_at = |cut: u8| alphas.iter().filter(|a| **a > cut).count();
        assert!(kept_at(64) > kept_at(128) && kept_at(128) > kept_at(192));
        assert!(kept_at(192) > 0);
    }

    /// The bugs caught: a wake that does not stay where the boat went, that never fades, or
    /// that joins its pieces across the water a boat jumped over (a teleport, a new start).
    #[test]
    fn a_wake_lingers_where_the_boat_went_then_fades_and_breaks_at_a_jump() {
        let mut wake = Wake::default();
        let speed = FULL_SPEED;
        let mut now = 0.0;
        // a second at full speed, sixty frames
        for frame in 0..60 {
            now = frame as f32 / 60.0;
            wake.lay(now, Vec3::Z * speed * now, -Vec3::Z, 3.0, speed);
        }
        let laid = wake.points.len();
        assert!(laid > 1, "{laid}");
        assert!(wake.points.iter().skip(1).all(|point| !point.starts));
        let gaps = wake.points.iter().zip(wake.points.iter().skip(1));
        assert!(gaps
            .into_iter()
            .all(|(a, b)| a.at.distance(b.at) >= POINT_EVERY));
        // it jumps ahead: a new piece
        wake.lay(now, Vec3::Z * (speed * now + 40.0), -Vec3::Z, 3.0, speed);
        assert!(wake.points.back().unwrap().starts);
        // it lingers a while after the boat stopped, then fades
        wake.fade(now + WAKE_LIFE / 2.0);
        assert_eq!(wake.points.len(), laid + 1);
        wake.fade(now + WAKE_LIFE * 1.01);
        assert!(wake.points.is_empty());
    }
}
