//! The shots of the portal gun, seen: a short glowing bolt of the portal's colour flies from
//! the shooter's eye to where the shot hits at `BOLT_SPEED`, a fading trail behind it, and
//! bursts into a few sparks there. The portal it placed is drawn when it lands
//! (`ShownPortals`): until then, the portals shown keep that one as it was drawn. Only what is
//! drawn waits: the client map, which the simulation reads, has the portal at once.
//!
//! The local player's shots come from its prediction, the others' from the server
//! (`ServerToClientMessage::PortalShot`), both as `ShotFired`.
//!
//! A far shot (`shared::world::portal_far`), which the near gun did not place, flies longer, along
//! the path traced from frame to frame: the local player traces its own, the server tells the
//! others' (`FarShotFired`). Each player sees it only on the pieces of the path in its own frame,
//! and nothing waits for it: the portal it opens comes with the portals, once it arrives.

use bevy::{
    asset::RenderAssetUsages,
    camera::Hdr,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use rand::{thread_rng, Rng};
use shared::messages::PlayerId;
use shared::players::blocks::PortalShot;
use shared::players::Player;
use shared::world::portal_far::{self, rules as far_rules, FarLeg, FarRefusal};
use shared::world::solar::Frame;
use shared::world::WorldRules;
use shared::world::{Globes, PortalColor, Portals};
use std::collections::HashMap;

use super::particles::spawn_particle;
use super::{portal_color, DrawnPortals};
use crate::camera::CameraController;
use crate::network::buffered_client::CurrentFrameInputs;
use crate::player::CurrentPlayerMarker;
use crate::state::GameState;
use crate::world::rendering::climate::WorldBiomes;
use crate::world::solar::SolarSight;
use crate::world::ClientWorldMap;

/// How fast a bolt flies, in blocks per second.
pub const BOLT_SPEED: f32 = 100.0;
/// The longest a bolt flies, in seconds: the flight of 40 blocks. A farther shot flies faster,
/// so that a portal shot to the end of the gun's reach is not drawn more than this after.
pub const MAX_FLIGHT_TIME: f32 = 0.4;
/// How far ahead of the eye of the local player its own bolts start, in blocks, so that a bolt
/// does not fill the screen on its first frame.
pub const SHOOTER_OFFSET: f32 = 0.6;
/// How long a point of the trail lasts behind the bolt, in seconds: the trail is as long as
/// the bolt flies in that time, and shrinks into the hit point once it landed.
const TRAIL_TIME: f32 = 0.06;
/// The longest trail of a far bolt, in blocks: it flies thousands of blocks a second.
const FAR_TRAIL: f32 = 128.0;
/// How many sparks a bolt bursts into.
const SPARKS: usize = 8;
/// How much brighter than its portal a bolt is: brighter than white, which the bloom of the
/// shaders makes glow, and which the tonemapping without them turns to a light, still saturated
/// colour.
const BOLT_GLOW: f32 = 1.5;
const TRAIL_GLOW: f32 = 1.0;
const SPARK_GLOW: f32 = 1.5;
/// How much brighter still a bolt is with the shaders, whose physical sky is far brighter than
/// white.
const HDR_BOOST: f32 = 4.0;

/// A shot of the portal gun to show: by the local player, as predicted, or by another one.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct ShotFired {
    pub shooter: PlayerId,
    pub shot: PortalShot,
}

impl ShotFired {
    /// A shot of the local player, `shooter`, as its prediction made it: its bolt starts
    /// `SHOOTER_OFFSET` ahead of the eye, or on the hit point when that is nearer.
    pub fn predicted(shooter: PlayerId, shot: PortalShot) -> Self {
        let ahead = (shot.to - shot.from).clamp_length_max(SHOOTER_OFFSET);
        Self {
            shooter,
            shot: PortalShot {
                from: shot.from + ahead,
                ..shot
            },
        }
    }
}

/// A far shot of another player, as the server told it (`ServerToClientMessage::PortalFarShot`).
#[derive(Message, Clone, Debug, PartialEq)]
pub struct FarShotFired {
    pub shooter: PlayerId,
    pub color: PortalColor,
    pub legs: Vec<FarLeg>,
    /// How long its bolt flies, in seconds.
    pub flight: f32,
}

/// The lang key of the words that tell the shooter why its far shot opened no portal.
pub fn refusal_key(refused: FarRefusal) -> &'static str {
    match refused {
        FarRefusal::Sun => "portal.far.sun",
        FarRefusal::Nothing => "portal.far.nothing",
        FarRefusal::NoRoom => "portal.far.no_room",
        FarRefusal::Unloaded => "portal.far.unloaded",
        FarRefusal::Protected => "portal.far.protected",
        FarRefusal::NoCharge => "portal.far.no_charge",
        FarRefusal::TooSoon => "portal.far.too_soon",
    }
}

/// The path of a far bolt as a player sees it: the points of every leg, each piece of a round
/// world unfolded from the one before (`Globes::nearest`), so that the bolt never jumps across a
/// seam, and only the pieces of the player's own frame seen.
#[derive(Clone, Debug, Default, PartialEq)]
struct FarPath {
    points: Vec<Vec3>,
    /// How far along the path each point is, in blocks.
    along: Vec<f32>,
    /// Whether the piece from each point to the next is seen.
    seen: Vec<bool>,
}

impl FarPath {
    /// The path through `legs` as seen from `eye`, in `frame`, among `globes`.
    fn new(legs: &[FarLeg], frame: Frame, eye: Vec3, globes: &Globes) -> Self {
        let mut path = Self::default();
        let mut length = 0.0;
        for leg in legs {
            let own = leg.frame == frame;
            let Some(&first) = leg.points.first() else {
                continue;
            };
            let mut before = if own { eye } else { first };
            for (i, &point) in leg.points.iter().enumerate() {
                let point = globes.nearest(before, point);
                if !path.points.is_empty() {
                    // from one leg to the next, the same place in two frames
                    if i > 0 {
                        length += before.distance(point);
                    }
                    path.seen.push(own && i > 0);
                }
                path.along.push(length);
                path.points.push(point);
                before = point;
            }
        }
        path
    }

    fn length(&self) -> f32 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// The piece `along` blocks down the path is on: its index.
    fn piece(&self, along: f32) -> usize {
        self.along
            .partition_point(|&at| at <= along)
            .saturating_sub(1)
            .min(self.seen.len().saturating_sub(1))
    }

    /// The point `along` blocks down the path, within the piece `piece`.
    fn point(&self, piece: usize, along: f32) -> Vec3 {
        let (Some(&a), Some(&b)) = (self.points.get(piece), self.points.get(piece + 1)) else {
            return self.points.last().copied().unwrap_or(Vec3::ZERO);
        };
        let (start, end) = (self.along[piece], self.along[piece + 1]);
        let t = if end > start {
            ((along - start) / (end - start)).clamp(0.0, 1.0)
        } else {
            1.0
        };
        a.lerp(b, t)
    }

    /// Whether its end is seen: the bolt bursts there.
    fn lands_seen(&self) -> bool {
        self.seen.last().copied().unwrap_or(false)
    }

    /// Where the bolt bursts, and the way back along the path from there.
    fn landing(&self) -> (Vec3, Vec3) {
        let n = self.points.len();
        let end = self.points.last().copied().unwrap_or(Vec3::ZERO);
        let back = (n >= 2)
            .then(|| (self.points[n - 2] - end).try_normalize())
            .flatten()
            .unwrap_or(Vec3::Y);
        (end, back)
    }
}

/// A far bolt: its path and how long it flies, in seconds.
#[derive(Clone, Debug)]
struct FarFlight {
    path: FarPath,
    flight: f32,
}

impl FarFlight {
    /// How far down the path the bolt is, `age` seconds after it was fired.
    fn along(&self, age: f32) -> f32 {
        if self.flight <= 0.0 {
            return self.path.length();
        }
        self.path.length() * (age / self.flight).clamp(0.0, 1.0)
    }

    /// Where the bolt is, whether it is seen there, and the way it flies, `age` seconds after
    /// it was fired.
    fn at(&self, age: f32) -> (Vec3, bool, Vec3) {
        let along = self.along(age);
        let piece = self.path.piece(along);
        let way = match (self.path.points.get(piece), self.path.points.get(piece + 1)) {
            (Some(&a), Some(&b)) => b - a,
            _ => Vec3::Y,
        };
        let seen = self.path.seen.get(piece).copied().unwrap_or(false);
        (self.path.point(piece, along), seen, way)
    }

    /// The tail and the head of its trail, `age` seconds after it was fired: no longer than
    /// `FAR_TRAIL`, and within the piece the bolt is on.
    fn trail(&self, age: f32) -> (Vec3, Vec3) {
        let head = self.along(age);
        let piece = self.path.piece(head);
        let tail = self
            .along(age - TRAIL_TIME)
            .max(head - FAR_TRAIL)
            .max(self.path.along.get(piece).copied().unwrap_or(0.0));
        (self.path.point(piece, tail), self.path.point(piece, head))
    }
}

/// How long the bolt of `shot` flies, in seconds: no longer than `MAX_FLIGHT_TIME`.
pub fn flight_time(shot: &PortalShot) -> f32 {
    (shot.from.distance(shot.to) / BOLT_SPEED).min(MAX_FLIGHT_TIME)
}

/// Where the bolt of `shot` is `age` seconds after it was fired: on the hit point once landed.
fn bolt_at(shot: &PortalShot, age: f32) -> Vec3 {
    let flight = flight_time(shot);
    if age >= flight {
        return shot.to;
    }
    shot.from.lerp(shot.to, age / flight)
}

/// The tail and the head of the trail of the bolt of `shot`, `age` seconds after it was fired.
fn trail_at(shot: &PortalShot, age: f32) -> (Vec3, Vec3) {
    (
        bolt_at(shot, (age - TRAIL_TIME).max(0.0)),
        bolt_at(shot, age),
    )
}

/// A bolt flying, or its trail shrinking after it burst.
#[derive(Component, Debug)]
pub struct Bolt {
    shooter: PlayerId,
    shot: PortalShot,
    /// Seconds since it was fired.
    pub age: f32,
    trail: Entity,
    /// Whether it landed and burst.
    burst: bool,
    spark: (Handle<Mesh>, Handle<StandardMaterial>),
    /// The path of a far shot, which it flies along instead of from `shot.from` to `shot.to`.
    far: Option<FarFlight>,
}

impl Bolt {
    /// How long it flies, in seconds.
    pub fn flight(&self) -> f32 {
        self.far
            .as_ref()
            .map_or_else(|| flight_time(&self.shot), |far| far.flight)
    }

    /// Where it is.
    pub fn position(&self) -> Vec3 {
        match &self.far {
            Some(far) => far.at(self.age).0,
            None => bolt_at(&self.shot, self.age),
        }
    }

    /// Whether it is seen where it is: a far one, only in the frame of the player.
    fn seen(&self) -> bool {
        self.far.as_ref().is_none_or(|far| far.at(self.age).1)
    }

    /// The way it flies.
    fn way(&self) -> Vec3 {
        match &self.far {
            Some(far) => far.at(self.age).2,
            None => self.shot.to - self.shot.from,
        }
    }

    /// The tail and the head of its trail.
    fn trail(&self) -> (Vec3, Vec3) {
        match &self.far {
            Some(far) => far.trail(self.age),
            None => trail_at(&self.shot, self.age),
        }
    }

    /// Where it bursts, and the way back toward the shooter from there: none for a far one
    /// landing out of the player's frame.
    fn landing(&self) -> Option<(Vec3, Vec3)> {
        match &self.far {
            Some(far) => far.path.lands_seen().then(|| far.path.landing()),
            None => Some((
                self.shot.to,
                (self.shot.from - self.shot.to)
                    .try_normalize()
                    .unwrap_or(Vec3::Y),
            )),
        }
    }

    /// The portal that waits for this bolt to land before it is drawn: that of its colour of its
    /// shooter, if the shot placed it.
    fn holds(&self) -> Option<(PlayerId, PortalColor)> {
        (self.shot.placed && self.age < flight_time(&self.shot))
            .then_some((self.shooter, self.shot.color))
    }
}

/// The trail of a bolt.
#[derive(Component, Debug)]
pub struct Trail;

/// The portals drawn while a placed shot's bolt flies: the client map's, with the portal it
/// placed as it was drawn before (or none). `None` when no such bolt flies: the client map's
/// portals are drawn as they are.
#[derive(Resource, Default)]
pub struct ShownPortals(pub(super) Option<Portals>);

impl ShownPortals {
    /// The portals to draw, `map` being the client map's.
    pub fn get<'a>(&'a self, map: &'a Portals) -> &'a Portals {
        self.0.as_ref().unwrap_or(map)
    }
}

/// What the bolts of one colour are drawn with.
pub(super) struct BoltLook {
    bolt: Handle<StandardMaterial>,
    trail: Handle<StandardMaterial>,
    spark: Handle<StandardMaterial>,
}

/// The meshes and materials of the bolts, made with the first one.
pub(super) struct BoltAssets {
    bolt: Handle<Mesh>,
    trail: Handle<Mesh>,
    spark: Handle<Mesh>,
    blue: BoltLook,
    orange: BoltLook,
}

impl BoltAssets {
    /// The assets for a camera with HDR (`hdr`), where a bolt must be brighter to glow over the
    /// physical sky, or without.
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, hdr: bool) -> Self {
        let boost = if hdr { HDR_BOOST } else { 1.0 };
        let mut look = |color: PortalColor| {
            let linear = LinearRgba::from(portal_color(color));
            let mut glowing = |base: LinearRgba, glow: f32| {
                materials.add(StandardMaterial {
                    base_color: Color::LinearRgba(LinearRgba {
                        alpha: 1.0,
                        ..base * (glow * boost)
                    }),
                    unlit: true,
                    fog_enabled: false,
                    alpha_mode: AlphaMode::Blend,
                    cull_mode: None,
                    ..default()
                })
            };
            BoltLook {
                bolt: glowing(linear, BOLT_GLOW),
                trail: glowing(linear, TRAIL_GLOW),
                spark: glowing(linear, SPARK_GLOW),
            }
        };
        let (blue, orange) = (look(PortalColor::Blue), look(PortalColor::Orange));
        Self {
            bolt: meshes.add(Capsule3d::new(0.05, 0.4)),
            trail: meshes.add(trail_mesh()),
            spark: meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap()),
            blue,
            orange,
        }
    }

    fn look(&self, color: PortalColor) -> &BoltLook {
        match color {
            PortalColor::Blue => &self.blue,
            PortalColor::Orange => &self.orange,
        }
    }
}

/// The trail, a hexagonal frustum along +Y from its tail at 0, thin and transparent, to its
/// head at 1, as wide as the bolt and opaque. Scaled along Y to its length.
fn trail_mesh() -> Mesh {
    const SIDES: usize = 6;
    const WIDTH: f32 = 0.04;
    let mut positions = Vec::new();
    let mut colors = Vec::new();
    for side in 0..SIDES {
        let angle = side as f32 * std::f32::consts::TAU / SIDES as f32;
        let (sin, cos) = angle.sin_cos();
        positions.push([cos * WIDTH * 0.3, 0.0, sin * WIDTH * 0.3]);
        colors.push([1.0, 1.0, 1.0, 0.0]);
        positions.push([cos * WIDTH, 1.0, sin * WIDTH]);
        colors.push([1.0, 1.0, 1.0, 1.0]);
    }
    let mut indices = Vec::new();
    for side in 0..SIDES as u32 {
        let next = (side + 1) % SIDES as u32;
        let (tail, head, next_tail, next_head) = (2 * side, 2 * side + 1, 2 * next, 2 * next + 1);
        indices.extend([tail, head, next_head, tail, next_head, next_tail]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// The rotation that turns +Y, along which the bolt and its trail are made, toward `direction`.
fn along(direction: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, direction.try_normalize().unwrap_or(Vec3::Y))
}

/// The far shot of the local player, `shot`, traced as the server traces it, in `world` as
/// `sight` sees it: none when it meets nothing or ends past `reach` (`portal_far::rules`), and
/// its bolt flies as a near one that missed.
fn own_far_flight(
    world: &ClientWorldMap,
    sight: Option<&SolarSight>,
    biomes: Option<&WorldBiomes>,
    shot: &PortalShot,
    reach: f32,
) -> Option<(Vec<FarLeg>, f32)> {
    shared::perf_scope!("client.portal_far.trace");
    let sight = sight.and_then(|sight| sight.0.as_ref());
    let terrain = biomes
        .map(|biomes| &biomes.0)
        .filter(|terrain| !terrain.is_void());
    let surface = terrain.map(|terrain| move |x: i32, z: i32| terrain.column_shape(x, z).height);
    let trace = portal_far::trace(
        &portal_far::Sight {
            world: &world.blocks,
            time: sight.map_or(0.0, |sight| sight.time),
            anchor: sight.map_or(IVec2::ZERO, |sight| sight.anchor),
            surface: surface
                .as_ref()
                .map(|surface| surface as &dyn Fn(i32, i32) -> i32),
        },
        shot.from,
        (shot.to - shot.from).normalize_or_zero(),
    );
    if trace.end == Err(FarRefusal::Nothing) || trace.length > reach {
        return None;
    }
    let flight = trace.flight_ticks() as f32 / shared::TICKS_PER_SECOND as f32;
    Some((trace.legs, flight))
}

/// Spawns a bolt and its trail for each shot fired, but those whose ends are not numbers,
/// which would never land.
#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_bolts(
    (mut fired, mut far_fired): (MessageReader<ShotFired>, MessageReader<FarShotFired>),
    mut assets: Local<Option<(bool, BoltAssets)>>,
    camera: Query<(Has<Hdr>, &GlobalTransform), With<CameraController>>,
    world: Res<ClientWorldMap>,
    (sight, biomes): (Option<Res<SolarSight>>, Option<Res<WorldBiomes>>),
    (local, inputs, rules): (
        Query<&Player, With<CurrentPlayerMarker>>,
        Option<Res<CurrentFrameInputs>>,
        Option<Res<WorldRules>>,
    ),
    (time, mut last_far): (Res<Time>, Local<HashMap<PortalColor, f64>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    // The local player's far shots fly as the server fires them: as far as the world lets the
    // gun shoot, with a charge, and not too soon after the last one of their colour
    // (`portal_far::rules`); the others end as near shots
    let reach = far_rules::far_reach(&rules.as_deref().copied().unwrap_or_default());
    let charged = (local.single().ok())
        .zip(inputs.as_deref())
        .is_some_and(|(player, inputs)| far_rules::has_charge(player, inputs.0.hotbar_slot));
    let reach = reach.filter(|_| charged);
    let (hdr, eye) = camera
        .single()
        .map_or((false, None), |(hdr, at)| (hdr, Some(at.translation())));
    // Where the player sees the far bolts from, and in which frame
    let frame = sight
        .as_deref()
        .and_then(|sight| sight.0.as_ref())
        .map_or(Frame::Earth, |sight| sight.frame);
    let far_path = |legs: &[FarLeg]| {
        let eye = eye.or(legs.first().and_then(|leg| leg.points.first().copied()));
        FarPath::new(
            legs,
            frame,
            eye.unwrap_or(Vec3::ZERO),
            world.blocks.globes(),
        )
    };
    let mut bolts: Vec<(PlayerId, PortalShot, Option<FarFlight>)> = Vec::new();
    let now = time.elapsed_secs_f64();
    let interval = far_rules::SHOT_INTERVAL_TICKS as f64 / shared::TICKS_PER_SECOND as f64;
    for ShotFired { shooter, shot } in fired.read() {
        let far = reach
            .filter(|_| shot.far)
            .filter(|_| {
                let ready = (last_far.get(&shot.color)).is_none_or(|last| now - last >= interval);
                if ready {
                    last_far.insert(shot.color, now);
                }
                ready
            })
            .and_then(|reach| {
                own_far_flight(&world, sight.as_deref(), biomes.as_deref(), shot, reach)
            })
            .map(|(legs, flight)| FarFlight {
                path: far_path(&legs),
                flight,
            });
        bolts.push((*shooter, *shot, far));
    }
    for fired in far_fired.read() {
        let path = far_path(&fired.legs);
        let (Some(&from), Some(&to)) = (path.points.first(), path.points.last()) else {
            continue;
        };
        let shot = PortalShot {
            from,
            to,
            color: fired.color,
            placed: false,
            far: true,
        };
        let far = FarFlight {
            path,
            flight: fired.flight,
        };
        bolts.push((fired.shooter, shot, Some(far)));
    }
    for (shooter, shot, far) in bolts {
        if !shot.from.is_finite() || !shot.to.is_finite() {
            continue;
        }
        if assets.as_ref().is_none_or(|(made_for, _)| *made_for != hdr) {
            *assets = Some((hdr, BoltAssets::new(&mut meshes, &mut materials, hdr)));
        }
        let (_, assets) = assets.as_ref().unwrap();
        let look = assets.look(shot.color);
        let rotation = along(shot.to - shot.from);
        let trail = commands
            .spawn((
                Trail,
                Mesh3d(assets.trail.clone()),
                MeshMaterial3d(look.trail.clone()),
                Transform::from_translation(shot.from).with_scale(Vec3::ZERO),
                Visibility::Hidden,
                DespawnOnExit(GameState::Game),
            ))
            .id();
        commands.spawn((
            Bolt {
                shooter,
                shot,
                age: 0.0,
                trail,
                burst: false,
                spark: (assets.spark.clone(), look.spark.clone()),
                far,
            },
            Mesh3d(assets.bolt.clone()),
            MeshMaterial3d(look.bolt.clone()),
            Transform::from_translation(shot.from).with_rotation(rotation),
            Visibility::Inherited,
            DespawnOnExit(GameState::Game),
        ));
    }
}

/// Moves the bolts and their trails, bursts those that land into sparks, and despawns them
/// once their trail is gone.
pub(super) fn fly_bolts(
    time: Res<Time>,
    mut bolts: Query<(Entity, &mut Bolt, &mut Transform, &mut Visibility), Without<Trail>>,
    mut trails: Query<(&mut Transform, &mut Visibility), With<Trail>>,
    mut commands: Commands,
) {
    for (entity, mut bolt, mut transform, mut visibility) in &mut bolts {
        bolt.age += time.delta_secs();
        let flight = bolt.flight();
        // Even when a long frame takes it past the end of its trail at once
        if bolt.age >= flight && !bolt.burst {
            bolt.burst = true;
            *visibility = Visibility::Hidden;
            if let Some((at, back)) = bolt.landing() {
                burst(&mut commands, at, back, &bolt.spark);
            }
        }
        if bolt.age >= flight + TRAIL_TIME {
            commands.entity(bolt.trail).despawn();
            commands.entity(entity).despawn();
            continue;
        }
        let seen = bolt.seen();
        transform.translation = bolt.position();
        transform.rotation = along(bolt.way());
        if !bolt.burst {
            *visibility = if seen {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
        let (tail, head) = bolt.trail();
        if let Ok((mut trail, mut shown)) = trails.get_mut(bolt.trail) {
            let length = tail.distance(head);
            *trail = Transform::from_translation(tail)
                .with_rotation(along(bolt.way()))
                .with_scale(Vec3::new(1.0, length, 1.0));
            *shown = if length > 0.0 && seen {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
}

/// The sparks of a bolt that landed, thrown out around the hit point `at`, a little `back`
/// toward the shooter.
fn burst(
    commands: &mut Commands,
    at: Vec3,
    back: Vec3,
    (mesh, material): &(Handle<Mesh>, Handle<StandardMaterial>),
) {
    let mut rng = thread_rng();
    for _ in 0..SPARKS {
        let aside = Vec3::new(
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
            rng.gen_range(-1.0..1.0),
        );
        // Mostly across the shot, so that the shooter sees them spread
        let across = (aside - back * aside.dot(back)).normalize_or_zero();
        let direction = (across + back * rng.gen_range(0.2..0.6)).normalize();
        commands.queue(spawn_particle(
            mesh.clone(),
            material.clone(),
            at + back * 0.05,
            rng.gen_range(0.2..0.4),
            rng.gen_range(0.06..0.12),
            direction * rng.gen_range(3.0..6.0),
        ));
    }
}

/// Keeps `ShownPortals` while placed shots fly: the portals of the client map, but those whose
/// latest bolt has not landed, as they are drawn.
pub(super) fn hold_shot_portals(
    world_map: Res<ClientWorldMap>,
    drawn: Res<DrawnPortals>,
    bolts: Query<&Bolt>,
    mut shown: ResMut<ShownPortals>,
) {
    // Only the latest placed shot of a portal holds it: an earlier one, still flying, placed
    // where the portal no longer is
    let mut latest: HashMap<(PlayerId, PortalColor), &Bolt> = HashMap::new();
    for bolt in bolts.iter().filter(|bolt| bolt.shot.placed) {
        let key = (bolt.shooter, bolt.shot.color);
        if latest.get(&key).is_none_or(|other| bolt.age < other.age) {
            latest.insert(key, bolt);
        }
    }
    let held: Vec<_> = latest.values().filter_map(|bolt| bolt.holds()).collect();
    if held.is_empty() {
        if shown.0.is_some() {
            shown.0 = None;
        }
        return;
    }
    let mut portals = world_map.blocks.portals().clone();
    for (owner, color) in held {
        match drawn.0.get(&(owner, color)) {
            Some(drawn) => portals.insert(drawn.portal),
            None => {
                portals.remove(owner, color);
            }
        }
    }
    shown.0 = Some(portals);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(from: Vec3, to: Vec3) -> PortalShot {
        PortalShot {
            from,
            to,
            color: PortalColor::Blue,
            placed: true,
            far: false,
        }
    }

    #[test]
    fn a_bolt_flies_a_hundred_blocks_a_second() {
        let far = shot(Vec3::ZERO, Vec3::new(0.0, 0.0, -32.0));
        assert!((flight_time(&far) - 0.32).abs() < 1e-6);
        let near = shot(Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 6.0, 3.0));
        assert!((flight_time(&near) - 0.05).abs() < 1e-6);
    }

    #[test]
    fn a_bolt_goes_from_the_eye_to_the_wall_its_trail_behind() {
        let shot = shot(Vec3::ZERO, Vec3::new(0.0, 0.0, -32.0));
        assert_eq!(bolt_at(&shot, 0.0), Vec3::ZERO);
        assert!(bolt_at(&shot, 0.16).distance(Vec3::new(0.0, 0.0, -16.0)) < 1e-4);
        // It stays where it landed
        assert_eq!(bolt_at(&shot, 1.0), shot.to);
        // The trail is as long as the bolt flew in `TRAIL_TIME`, shorter at first, and shrinks
        // into the wall once the bolt landed
        let trail = |age| trail_at(&shot, age);
        assert_eq!(trail(0.0), (Vec3::ZERO, Vec3::ZERO));
        let (tail, head) = trail(0.16);
        assert!((tail.distance(head) - TRAIL_TIME * BOLT_SPEED).abs() < 1e-3);
        let (tail, head) = trail(0.32 + TRAIL_TIME / 2.0);
        assert_eq!(head, shot.to);
        assert!((tail.distance(head) - TRAIL_TIME * BOLT_SPEED / 2.0).abs() < 1e-3);
        assert_eq!(trail(0.32 + TRAIL_TIME), (shot.to, shot.to));
    }

    #[test]
    fn the_local_players_bolt_starts_a_little_ahead_of_its_eye() {
        let fired = ShotFired::predicted(1, shot(Vec3::ZERO, Vec3::new(0.0, 0.0, -32.0)));
        assert_eq!(fired.shot.from, Vec3::new(0.0, 0.0, -SHOOTER_OFFSET));
        assert_eq!(fired.shot.to, Vec3::new(0.0, 0.0, -32.0));
        let close = ShotFired::predicted(1, shot(Vec3::ZERO, Vec3::new(0.0, 0.0, -0.2)));
        assert_eq!(close.shot.from, close.shot.to);
    }

    #[test]
    fn a_shot_from_afar_flies_no_longer_than_from_the_end_of_the_reach() {
        let reach = shot(Vec3::ZERO, Vec3::new(0.0, 0.0, -36.0));
        assert!((flight_time(&reach) - 0.36).abs() < 1e-6);
        let afar = shot(Vec3::splat(1.0e9), Vec3::ZERO);
        assert!((flight_time(&afar) - 0.4).abs() < 1e-6);
    }

    /// A far shot from the Earth, through space, onto a planet.
    fn far_legs() -> Vec<FarLeg> {
        let leg = |frame, points: &[Vec3]| FarLeg {
            frame,
            points: points.to_vec(),
        };
        vec![
            leg(Frame::Earth, &[Vec3::ZERO, Vec3::new(0.0, 500.0, 0.0)]),
            leg(
                Frame::Space,
                &[Vec3::new(10.0, 20.0, 30.0), Vec3::new(10.0, 20.0, 5030.0)],
            ),
            leg(
                Frame::Planet(0),
                &[Vec3::new(-40.0, 300.0, 7.0), Vec3::new(-40.0, 60.0, 7.0)],
            ),
        ]
    }

    fn far_flight(frame: Frame) -> FarFlight {
        FarFlight {
            path: FarPath::new(&far_legs(), frame, Vec3::ZERO, &Globes::default()),
            flight: 2.0,
        }
    }

    #[test]
    fn a_far_bolt_is_seen_only_on_the_legs_of_the_frame_it_is_seen_from() {
        let from_the_earth = far_flight(Frame::Earth);
        assert!(from_the_earth.at(0.01).1, "leaving the Earth");
        assert!(!from_the_earth.at(1.0).1, "in space");
        assert!(!from_the_earth.at(1.99).1, "onto the planet");
        assert!(!from_the_earth.path.lands_seen());

        let on_the_planet = far_flight(Frame::Planet(0));
        assert!(!on_the_planet.at(0.01).1);
        assert!(on_the_planet.at(1.99).1);
        assert!(on_the_planet.path.lands_seen());
        // It bursts where it lands, back toward where it came from
        let (at, back) = on_the_planet.path.landing();
        assert_eq!(at, Vec3::new(-40.0, 60.0, 7.0));
        assert!(back.y > 0.0);
    }

    #[test]
    fn a_far_bolt_flies_its_whole_path_in_its_flight_with_a_trail_on_its_piece() {
        let far = far_flight(Frame::Space);
        assert_eq!(far.at(0.0).0, Vec3::ZERO);
        assert_eq!(far.at(far.flight).0, Vec3::new(-40.0, 60.0, 7.0));
        // From one leg to the next, the same place in two frames, no way is flown
        let length = far.path.length();
        let legs = 500.0 + 5000.0 + 240.0;
        assert!((length - legs).abs() < 1e-3, "{length}");
        // In space, along its piece, its trail behind it, no longer than a far trail
        let (head, seen, way) = far.at(1.0);
        assert!(seen);
        assert!(way.z > 0.0);
        let (tail, trail_head) = far.trail(1.0);
        assert_eq!(trail_head, head);
        assert!(tail.z < head.z && head.distance(tail) <= FAR_TRAIL + 1e-3);
        assert_eq!((tail.x, tail.y), (head.x, head.y));
    }

    #[test]
    fn a_shot_at_its_own_eye_lands_at_once() {
        let here = shot(Vec3::ONE, Vec3::ONE);
        assert_eq!(flight_time(&here), 0.0);
        assert_eq!(bolt_at(&here, 0.0), Vec3::ONE);
    }
}
