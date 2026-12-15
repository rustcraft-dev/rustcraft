//! The far shot of the portal gun (`docs/rfcs/portal-far.md`): what the near shot
//! (`players::blocks`, `PORTAL_GUN_REACH`) does not reach, however far, in the shooter's own world
//! or in another one seen in its sky.
//!
//! The shot is traced once, by the server at the tick it is fired, and by the client for its
//! bolt and its aim (`trace`). The ray goes from frame to frame (`world::solar`), and looks in each
//! for a hit the way the frame holds its ground:
//!
//! - in the shooter's frame, through the loaded chunks, then over the surface the generation
//!   gives past them (`Sight::surface`); on a round world straight in the picture (on the ball
//!   of its sheets, `Sheets::on_ball`), not in the flat map: what is hit is what is seen;
//! - out of it, straight in space from where the shooter's eye is seen there, along what it sees
//!   (`Solar::view`), among the balls of the planets, of the Earth and of the sun at the time of
//!   the shot, the asteroids and what is built in space being blocks on the way;
//! - into the frame of the ball it meets, down to its ground.
//!
//! It ends on a face of a block, or on the ground known only roughly past the loaded chunks
//! (`FarEnd::Ground`), which the chunks loaded while the shot flies settle (`settle`), and the
//! portal is put on the face hit or snapped near it (`snap`).

use std::collections::{HashSet, VecDeque};

use bevy::math::{DVec3, IVec2, IVec3, Vec3};
use serde::{Deserialize, Serialize};

use crate::messages::PlayerId;
use crate::world::raycast::{aabb_ray_hit, colliding_hit, MAX_ORIGIN_COORDINATE};
use crate::world::solar::{Frame, Solar};
use crate::world::{
    fit_portal, global_block_to_chunk_pos, BlockHitbox, Body, ChunkMap, FaceDirection,
    FaceDirectionExt, Globes, Portal, PortalColor, Portals, RaycastResponse,
};
use crate::{CHUNK_SIZE, TICKS_PER_SECOND};

/// How far a shot goes through the open space before it is refused for meeting nothing.
pub const MAX_GAP: f64 = 100_000.0;
/// How far from the face hit a portal that does not fit there is snapped to, in blocks.
pub const SNAP_REACH: i32 = 8;
/// How long the shortest and the longest flights last, in seconds, and how many blocks of path
/// add a second to the shortest.
pub const SHORTEST_FLIGHT: f32 = 0.4;
pub const LONGEST_FLIGHT: f32 = 4.0;
pub const FLIGHT_PACE: f32 = 9000.0;
/// How long a shot that arrived waits for the chunks of its end, in world ticks, before it is
/// refused.
pub const WAIT_TICKS: u64 = 2 * TICKS_PER_SECOND;
/// How far around the chunk of its end the chunks a shot needs go, in chunks: as far as its
/// approach (`APPROACH_BEFORE`) and its snap.
pub const END_REACH: i32 = 2;
/// How long a chord of a curved way is, in blocks of the map.
const STEP: f64 = 16.0;
/// How far apart the points of a leg sent to the clients are, in blocks: a ball bends by a tenth
/// of a block under such a chord.
const LEG_SPACING: f32 = 64.0;
/// The most surfaces of columns read for one trace: the generation of a column costs, some 15 µs
/// in a release build, so that 4096 reads, which a ray grazing a plain made before its steps grew
/// (`GROUND_STEP_SHARE`), took 62 ms.
const MOST_READS: usize = 1024;
/// The least step over the ground past the loaded chunks, as a share of the way gone along the
/// chord: at 3 000 blocks, 47 blocks. A ridge narrower than that may be missed, as the eye
/// misses it from there.
const GROUND_STEP_SHARE: f64 = 1.0 / 64.0;
/// How near the ground the point where a ray meets it is found, in blocks along the ray, and
/// the most halvings that takes.
const GROUND_PRECISION: f64 = 0.25;
const MOST_HALVINGS: usize = 16;
/// The way before and after a ground met past the loaded chunks that is walked again through
/// them at arrival, in blocks, and how far apart its points are.
const APPROACH_BEFORE: f64 = 24.0;
const APPROACH_AFTER: f64 = 12.0;
const APPROACH_STEP: f64 = 6.0;
/// How far over and under a ground met past the loaded chunks its column is looked down at
/// arrival, when the approach meets nothing.
const COLUMN_SEARCH: i32 = 32;
/// The most crossings of frames a shot makes.
const MOST_FRAMES: usize = 16;

/// Why a far shot put no portal.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum FarRefusal {
    /// It flew into the sun, which burns it.
    Sun,
    /// It met nothing.
    Nothing,
    /// No portal fits where it landed, nor near (`SNAP_REACH`).
    NoRoom,
    /// The chunks where it landed were not ready in time (`WAIT_TICKS`).
    Unloaded,
    /// Where it landed is protected (L6 of the RFC: spawn protection, another's hearth, a game).
    Protected,
    /// The gun had no charge for it (L6 of the RFC).
    NoCharge,
    /// Its gun fired a far shot of its colour too short a while before
    /// (`rules::SHOT_INTERVAL_TICKS`).
    TooSoon,
}

/// A piece of the path of a far shot in one frame, in the coordinates of its map: those a
/// player in that frame sees the bolt fly along. A piece on a round world is bent, as the ball
/// is, and its points are each at its own place of the sheets.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FarLeg {
    pub frame: Frame,
    pub points: Vec<Vec3>,
}

/// Where a far shot ends.
#[derive(Clone, Debug, PartialEq)]
pub enum FarEnd {
    /// On the face `face` of the block at `cell`, at `hit`, by a ray along `direction` there.
    Face {
        cell: IVec3,
        face: FaceDirection,
        hit: Vec3,
        direction: Vec3,
    },
    /// On the ground past the loaded chunks, as the generation gives it or as it is told roughly
    /// (the sea of a planet's sheets): the chunks around `at` are made while the shot flies,
    /// and the way around it, `approach`, is walked again through them (`settle`).
    Ground {
        at: Vec3,
        direction: Vec3,
        approach: Vec<Vec3>,
    },
}

impl FarEnd {
    /// Where the shot lands, in the map.
    pub fn at(&self) -> Vec3 {
        match self {
            FarEnd::Face { hit, .. } => *hit,
            FarEnd::Ground { at, .. } => *at,
        }
    }

    /// The way of the shot where it lands, in the map.
    pub fn direction(&self) -> Vec3 {
        match self {
            FarEnd::Face { direction, .. } | FarEnd::Ground { direction, .. } => *direction,
        }
    }

    /// The chunk the shot lands in: the middle of those it needs (`END_REACH`).
    pub fn chunk(&self) -> IVec3 {
        let cell = match self {
            FarEnd::Face { cell, .. } => *cell,
            FarEnd::Ground { at, .. } => at.floor().as_ivec3(),
        };
        global_block_to_chunk_pos(&cell)
    }

    /// The chunks that must be there to settle the shot (`settle`) and snap its portal: those
    /// within one of its chunk, and those of its approach.
    pub fn chunks(&self) -> Vec<IVec3> {
        let middle = self.chunk();
        let mut chunks: Vec<IVec3> = (-1..=1)
            .flat_map(|x| (-1..=1).flat_map(move |y| (-1..=1).map(move |z| IVec3::new(x, y, z))))
            .map(|offset| middle + offset)
            .collect();
        if let FarEnd::Ground { approach, .. } = self {
            chunks.extend(
                approach
                    .iter()
                    .map(|point| global_block_to_chunk_pos(&point.floor().as_ivec3())),
            );
        }
        chunks.sort_by_key(|chunk| chunk.to_array());
        chunks.dedup();
        chunks
    }
}

/// A far shot traced: its path, frame by frame, how long it is, and its end or why it has none.
#[derive(Clone, Debug, PartialEq)]
pub struct FarTrace {
    pub legs: Vec<FarLeg>,
    /// The length of the path, in blocks of the frames it goes through.
    pub length: f32,
    pub end: Result<FarEnd, FarRefusal>,
}

impl FarTrace {
    /// How long its bolt flies, in world ticks (`flight_ticks`).
    pub fn flight_ticks(&self) -> u32 {
        flight_ticks(self.length)
    }
}

/// How long the bolt of a far shot whose path is `length` blocks long flies, in world ticks:
/// `SHORTEST_FLIGHT` and a second per `FLIGHT_PACE` blocks, `LONGEST_FLIGHT` at the most.
pub fn flight_ticks(length: f32) -> u32 {
    let seconds = (SHORTEST_FLIGHT + length.max(0.0) / FLIGHT_PACE).min(LONGEST_FLIGHT);
    (seconds * TICKS_PER_SECOND as f32).ceil() as u32
}

/// How far from the end of the server's own trace the face picked in the scope may lie, in
/// blocks, for the shot to land on it (`ScopePick`).
pub const PICK_REACH: f32 = 24.0;
/// How far back from where it looks the camera of the scope's viewfinder stands, in blocks: the
/// faces picked are seen from there (`ScopePick::in_sight`).
pub const SCOPE_BACK: f32 = 40.0;

/// What the scope of the portal gun tells the server with each input while it is open
/// (`docs/rfcs/portal-far.md`, section 6): where its viewfinder looks, around which the server
/// sends the chunks, and the face aimed at in it, which a far shot of that input lands on.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct ScopeAim {
    /// The point of the map the viewfinder looks at: the end of a far trace.
    pub at: Vec3,
    pub pick: Option<ScopePick>,
}

/// The face of a block aimed at in the viewfinder of the scope, among the chunks around it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct ScopePick {
    pub cell: IVec3,
    pub face: FaceDirection,
    /// Where the aim meets the face.
    pub hit: Vec3,
    /// The way of the aim there, in the map.
    pub direction: Vec3,
}

impl ScopePick {
    /// The end a far shot traced to `end` takes from this pick: its face, the point put on it,
    /// if it is within `PICK_REACH` of `end`, at its one place on the round worlds of `globes`.
    /// None for a pick that is not numbers or is farther.
    pub fn end_near(&self, end: &FarEnd, globes: &Globes) -> Option<FarEnd> {
        let direction = self.direction.try_normalize()?;
        if !self.hit.is_finite() || !self.within_bounds() {
            return None;
        }
        let low = self.cell.as_vec3();
        let mut hit = self.hit.clamp(low, low + Vec3::ONE);
        let normal = self.face.to_ivec3();
        let axis = normal.abs().max_position();
        hit[axis] = low[axis] + normal[axis].max(0) as f32;
        let (cell, face, hit, direction) =
            canonical(globes, (self.cell, self.face), hit, direction);
        (globes.distance(end.at(), hit) <= PICK_REACH).then_some(FarEnd::Face {
            cell,
            face,
            hit,
            direction,
        })
    }

    /// Whether its cell is within the bounds of the map (`MAX_ORIGIN_COORDINATE`).
    fn within_bounds(&self) -> bool {
        self.cell.abs().max_element() as f32 <= MAX_ORIGIN_COORDINATE
    }

    /// Whether this face is the first one seen from `camera`, the place of the scope's camera
    /// on the way of the server's own trace (`SCOPE_BACK` before its end): it faces it, and
    /// nothing but air lies between them. The viewfinder stands there or near: a pick it does
    /// not see is one it could not, and would land a portal inside a room shut all round.
    pub fn in_sight(&self, world: &ChunkMap, camera: Vec3) -> bool {
        if !self.hit.is_finite() || !camera.is_finite() || !self.within_bounds() {
            return false;
        }
        let low = self.cell.as_vec3();
        let hit = self.hit.clamp(low, low + Vec3::ONE);
        let off = hit - camera;
        let (Some(way), long) = (off.try_normalize(), off.length()) else {
            return false;
        };
        if long > SCOPE_BACK + PICK_REACH + 1.0 || self.face.to_ivec3().as_vec3().dot(way) >= 0.0 {
            return false;
        }
        let solid = world
            .get_block(self.cell)
            .is_some_and(|block| !matches!(block.get_hitbox(), BlockHitbox::None));
        // nothing on the way, up to a little before the face
        solid && aimed(world, camera, way, (long - SIGHT_SLACK).max(0.0)).is_none()
    }
}

/// How far before a face picked in the scope its sight is looked at, in blocks: the face is hit
/// at its plane.
const SIGHT_SLACK: f32 = 0.05;

impl FarTrace {
    /// This trace, ending on the face `pick` if it is near enough its end
    /// (`ScopePick::end_near`), else as it was traced.
    pub fn picked(mut self, pick: Option<&ScopePick>, globes: &Globes) -> Self {
        let near = match (&self.end, pick) {
            (Ok(end), Some(pick)) => pick.end_near(end, globes),
            _ => None,
        };
        if let Some(near) = near {
            self.end = Ok(near);
        }
        self
    }
}

/// What a trace reads of the world.
pub struct Sight<'a> {
    pub world: &'a ChunkMap,
    /// The time of the planets (`PlanetClock::at`).
    pub time: f64,
    /// The shooter's Earth (`Player::sky_anchor`), over flat land.
    pub anchor: IVec2,
    /// The height of the surface block of a column of the Earth past the loaded chunks, as the
    /// generation makes it (`TerrainNoises::column_shape`): none in a world whose ground the
    /// engine does not make, where nothing is hit past the loaded chunks of the Earth.
    pub surface: Option<&'a dyn Fn(i32, i32) -> i32>,
}

/// The far shot fired from `eye`, a point of the map, along `direction`, a way of its frame, as
/// `sight` sees the world.
pub fn trace(sight: &Sight, eye: Vec3, direction: Vec3) -> FarTrace {
    let mut tracer = Tracer {
        world: sight.world,
        surface: sight.surface,
        reads: 0,
    };
    let mut path = Path::default();
    let end = tracer.trace(sight, eye, direction, &mut path);
    FarTrace {
        legs: path.legs,
        length: path.length as f32,
        end,
    }
}

/// The block the portal gun aims at from `eye` along `direction` within `reach` blocks, through
/// the loaded chunks of its frame only, as the far shot goes: bent on a round world.
pub fn aimed(world: &ChunkMap, eye: Vec3, direction: Vec3, reach: f32) -> Option<RaycastResponse> {
    let mut tracer = Tracer {
        world,
        surface: None,
        reads: 0,
    };
    let solar = world.solar().map(|solar| &**solar);
    let frame = solar.map_or(Frame::Earth, |solar| solar.frame_of(eye));
    let own = tracer.own_way(
        solar,
        frame,
        eye.as_dvec3(),
        direction.as_dvec3().normalize(),
    );
    let walked = tracer.walk(
        &*own.map,
        0.0,
        own.end.min(f64::from(reach)),
        own.step,
        Ground::Open,
    );
    match walked.hit?.stop {
        Stop::Block(response, _) => Some(response),
        Stop::Ground(_) => None,
    }
}

/// The cell, the face, the point and the way a shot that ended at `end` lands on, now that the
/// chunks around it are there: the face hit, or the first block its approach meets, or the top
/// of the ground of its column. None if nothing is there to land on.
pub fn settle(world: &ChunkMap, end: &FarEnd) -> Option<(IVec3, FaceDirection, Vec3, Vec3)> {
    let (at, direction, approach) = match end {
        FarEnd::Face {
            cell,
            face,
            hit,
            direction,
        } => return Some((*cell, *face, *hit, *direction)),
        FarEnd::Ground {
            at,
            direction,
            approach,
        } => (*at, *direction, approach),
    };
    let mut tracer = Tracer {
        world,
        surface: None,
        reads: 0,
    };
    for pair in approach.windows(2) {
        let (a, b) = (pair[0].as_dvec3(), pair[1].as_dvec3());
        if let Some(Hit {
            stop: Stop::Block(response, hit),
            ..
        }) = tracer.chord(a, b, Ground::Open)
        {
            let way = (b - a).normalize_or_zero().as_vec3();
            return Some(canonical(
                world.globes(),
                (response.position, response.face),
                hit.as_vec3(),
                way,
            ));
        }
    }
    // the column under it, from over the ground it may have flown through
    let cell = at.floor().as_ivec3();
    let collides = |cell: IVec3| {
        world
            .get_block(cell)
            .is_some_and(|block| !matches!(block.get_hitbox(), BlockHitbox::None))
    };
    (-COLUMN_SEARCH..=COLUMN_SEARCH)
        .rev()
        .map(|dy| cell + IVec3::Y * dy)
        .find(|cell| collides(*cell) && !collides(*cell + IVec3::Y))
        .map(|ground| {
            let top = ground.as_vec3() + Vec3::new(0.5, 1.0, 0.5);
            (ground, FaceDirection::PlusY, top, direction)
        })
}

/// The portal of `owner` and `color` a far shot that lands on the face `face` of `cell` at `hit`
/// along `direction` opens: there if it fits (`fit_portal`), or at the best place within
/// `SNAP_REACH` blocks, on a floor first, then on a wall, the nearest first, among those whose
/// front the air in front of the face hit reaches (no portal is snapped through a wall).
#[allow(clippy::too_many_arguments)]
pub fn snap(
    world: &ChunkMap,
    portals: &Portals,
    owner: PlayerId,
    color: PortalColor,
    cell: IVec3,
    face: FaceDirection,
    hit: Vec3,
    direction: Vec3,
) -> Option<Portal> {
    let fit = |cell: IVec3, face: FaceDirection, hit: Vec3| {
        fit_portal(world, portals, owner, color, cell, face, hit, direction)
    };
    if let Some(portal) = fit(cell, face, hit) {
        return Some(portal);
    }
    let solid = |cell: IVec3| {
        world
            .get_block(cell)
            .is_some_and(|block| matches!(block.get_hitbox(), BlockHitbox::FullBlock))
    };
    let open = |cell: IVec3| {
        world
            .get_block(cell)
            .is_none_or(|block| matches!(block.get_hitbox(), BlockHitbox::None))
    };
    let faces = [
        FaceDirection::PlusY,
        FaceDirection::PlusX,
        FaceDirection::MinusX,
        FaceDirection::PlusZ,
        FaceDirection::MinusZ,
    ];
    let reach = SNAP_REACH;
    // the open cells reached from the front of the face hit without going through a block: a
    // portal snapped is seen from where the shot came, never behind a wall nor under a roof
    let start = cell + face.to_ivec3();
    let within = |at: IVec3| (at - cell).abs().max_element() <= reach + 1;
    let mut reached: HashSet<IVec3> = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(at) = queue.pop_front() {
        for step in IVec3::AXES.into_iter().flat_map(|axis| [axis, -axis]) {
            let next = at + step;
            if within(next) && open(next) && reached.insert(next) {
                queue.push_back(next);
            }
        }
    }
    let mut places: Vec<(bool, i32, IVec3, FaceDirection)> = Vec::new();
    for x in -reach..=reach {
        for y in -reach..=reach {
            for z in -reach..=reach {
                let offset = IVec3::new(x, y, z);
                let near = cell + offset;
                if !solid(near) {
                    continue;
                }
                for face in faces {
                    if reached.contains(&(near + face.to_ivec3())) {
                        let wall = face != FaceDirection::PlusY;
                        places.push((wall, offset.length_squared(), near, face));
                    }
                }
            }
        }
    }
    places.sort_by_key(|(wall, apart, near, _)| (*wall, *apart, near.to_array()));
    places.into_iter().find_map(|(_, _, near, face)| {
        let centre = near.as_vec3() + 0.5 + face.to_ivec3().as_vec3() * 0.5;
        fit(near, face, centre)
    })
}

/// The face `face` of `cell` hit at `hit` along `direction`, at their one place on a round
/// world: past the edge of a sheet, where the sheet it is on has them (`Globes::seam_of_cell`).
fn canonical(
    globes: &Globes,
    (cell, face): (IVec3, FaceDirection),
    hit: Vec3,
    direction: Vec3,
) -> (IVec3, FaceDirection, Vec3, Vec3) {
    match globes.seam_of_cell(cell) {
        Some(seam) => (
            seam.cell(cell),
            FaceDirection::toward(seam.step(face.to_ivec3())).unwrap_or(face),
            seam.point(hit),
            seam.way(direction),
        ),
        None => (cell, face, hit, direction),
    }
}

/// How the ground of a frame is known where its chunks are not loaded.
#[derive(Clone, Copy)]
enum Ground {
    /// Not at all: the open space, or the loaded chunks alone.
    Open,
    /// The Earth's: the surface the generation gives (`Sight::surface`).
    Earth,
    /// The sheets of a planet, at the height of their sea, which their mod makes rough.
    Level(f64),
    /// A planet of blocks, on its body.
    Ball(Body),
}

/// What stops a march.
#[derive(Clone, Copy, Debug)]
enum Stop {
    /// A block of a loaded chunk, hit at that point.
    Block(RaycastResponse, DVec3),
    /// The ground past the loaded chunks, at that point.
    Ground(DVec3),
}

/// A stop, `t` blocks along the chord marched.
#[derive(Clone, Copy, Debug)]
struct Hit {
    t: f64,
    stop: Stop,
}

/// What walking a way found.
#[derive(Default)]
struct Walked {
    /// Its points in the frame, each at its own place, as far as it went.
    points: Vec<DVec3>,
    /// The stop, the parameter of the way there, and the way of the chord hit.
    hit: Option<WayHit>,
    /// Whether it went out of the frame after being in it.
    left: bool,
    /// The parameter where it went out, or where it stopped walking.
    last: f64,
}

struct WayHit {
    stop: Stop,
    s: f64,
    way: DVec3,
}

/// A way of a frame: the point of its map at each parameter, none out of the frame.
struct Way<'a> {
    map: Box<dyn Fn(f64) -> Option<DVec3> + 'a>,
    /// The parameter it ends at, and the chord to walk it by.
    end: f64,
    step: f64,
    /// Whether it goes out by the top of the frame at `end`, for a straight one.
    leaves: bool,
    ground: Ground,
    /// How many blocks of the map a unit of the parameter is.
    scale: f64,
}

/// The path walked, leg by leg.
#[derive(Default)]
struct Path {
    legs: Vec<FarLeg>,
    length: f64,
}

impl Path {
    /// Adds the leg of `frame` through `points`, `length` blocks long, its points thinned to
    /// `LEG_SPACING`.
    fn add(&mut self, frame: Frame, points: &[DVec3], length: f64) {
        self.length += length.max(0.0);
        let mut kept: Vec<Vec3> = Vec::new();
        for (i, point) in points.iter().enumerate() {
            let point = point.as_vec3();
            let last = i + 1 == points.len();
            if kept
                .last()
                .is_none_or(|before| last || before.distance(point) >= LEG_SPACING)
            {
                kept.push(point);
            }
        }
        if kept.len() >= 2 {
            self.legs.push(FarLeg {
                frame,
                points: kept,
            });
        }
    }
}

struct Tracer<'a> {
    world: &'a ChunkMap,
    surface: Option<&'a dyn Fn(i32, i32) -> i32>,
    reads: usize,
}

impl<'a> Tracer<'a> {
    fn trace(
        &mut self,
        sight: &Sight,
        eye: Vec3,
        direction: Vec3,
        path: &mut Path,
    ) -> Result<FarEnd, FarRefusal> {
        let solar = self.world.solar().map(|solar| &**solar);
        let way = direction.as_dvec3().normalize_or_zero();
        if !eye.is_finite() || way == DVec3::ZERO || !way.is_finite() {
            return Err(FarRefusal::Nothing);
        }
        let frame = solar.map_or(Frame::Earth, |solar| solar.frame_of(eye));
        if !matches!(frame, Frame::Space | Frame::Sun) {
            let own = self.own_way(solar, frame, eye.as_dvec3(), way);
            let walked = self.walk(&*own.map, 0.0, own.end, own.step, own.ground);
            let gone = walked.hit.as_ref().map_or(walked.last, |hit| hit.s);
            path.add(frame, &walked.points, gone * own.scale);
            if let Some(hit) = walked.hit {
                return Ok(self.end(&own, hit));
            }
            if !(walked.left || own.leaves) {
                return Err(FarRefusal::Nothing);
            }
        }
        let Some(solar) = solar else {
            return Err(FarRefusal::Nothing);
        };
        let view = solar.view(eye, sight.time, sight.anchor);
        let space = Line {
            origin: view.at.as_dvec3(),
            way: (view.turn.as_dquat() * way).normalize(),
        };
        let from = match frame {
            Frame::Earth | Frame::Planet(_) => Ball::of(frame)
                .sphere(solar, sight.time)
                .and_then(|sphere| space.through(&sphere))
                .map_or(0.0, |(_, out)| out.max(0.0)),
            _ => 0.0,
        };
        self.space(solar, sight, space, from, path)
    }

    /// The way through the shooter's frame from `eye` along `way`: straight in the map, or on the
    /// ball of a round world.
    fn own_way(&self, solar: Option<&'a Solar>, frame: Frame, eye: DVec3, way: DVec3) -> Way<'a> {
        let planet = solar.and_then(|solar| solar.planet(frame));
        let ground = match (frame, planet) {
            (Frame::Planet(_), Some(planet)) => match &planet.sheets {
                Some(sheets) => Ground::Level(f64::from(sheets.sea)),
                None => Ground::Ball(planet.body),
            },
            _ => Ground::Earth,
        };
        if let Some(sheets) = self.world.globes().at(eye.as_vec3()).copied() {
            let top = match (planet, solar) {
                (Some(planet), _) => f64::from(planet.ceiling(&sheets)),
                (None, Some(solar)) => f64::from(solar.ceiling),
                (None, None) => f64::from(sheets.top),
            };
            let (from, turn, _) = sheets.on_ball(eye.as_vec3());
            let along = (turn * way).normalize();
            let rim = sheets.radius() * sheets.swell(top, crate::world::globe::WIDEST);
            let line = Line {
                origin: from,
                way: along,
            };
            let end = line
                .through(&Sphere {
                    middle: DVec3::ZERO,
                    radius: rim,
                })
                .map_or(0.0, |(_, out)| out)
                .min(MAX_GAP);
            return Way {
                map: Box::new(move |s| {
                    if s == 0.0 {
                        return Some(eye);
                    }
                    let at = sheets.off_ball(line.at(s)).as_dvec3();
                    (at.y < top).then_some(at)
                }),
                end,
                step: STEP,
                leaves: false,
                ground,
                scale: 1.0,
            };
        }
        let straight = Line { origin: eye, way };
        let (end, leaves) = match (planet, solar) {
            (Some(planet), Some(_)) => {
                let sphere = Sphere {
                    middle: planet.body.middle().as_dvec3(),
                    radius: f64::from(planet.domain()),
                };
                let out = straight.through(&sphere).map_or(0.0, |(_, out)| out);
                (out.max(0.0), true)
            }
            (_, solar) => {
                let top = solar.map(|solar| f64::from(solar.ceiling));
                let bottom = f64::from(self.world.floor()) - f64::from(CHUNK_SIZE);
                let up = top.filter(|_| way.y > 0.0).map(|top| (top - eye.y) / way.y);
                let down = (way.y < 0.0).then(|| (eye.y - bottom) / -way.y);
                match (up, down) {
                    (Some(up), _) if up <= MAX_GAP => (up.max(0.0), true),
                    (_, Some(down)) => (down.clamp(0.0, MAX_GAP), false),
                    _ => (MAX_GAP, false),
                }
            }
        };
        Way {
            map: Box::new(move |s| Some(straight.at(s))),
            end,
            step: end.max(1.0),
            leaves,
            ground,
            scale: 1.0,
        }
    }

    /// The end of a shot that stopped at `hit` on the way `way`, each point at its own place.
    fn end(&mut self, way: &Way, hit: WayHit) -> FarEnd {
        let globes = self.world.globes();
        match hit.stop {
            Stop::Block(response, at) => {
                let (cell, face, at, direction) = canonical(
                    globes,
                    (response.position, response.face),
                    at.as_vec3(),
                    hit.way.as_vec3(),
                );
                FarEnd::Face {
                    cell,
                    face,
                    hit: at,
                    direction,
                }
            }
            Stop::Ground(at) => {
                let at = globes.point(at.as_vec3());
                let unfold = |point: Vec3| globes.nearest(at, point);
                let (before, after) = (APPROACH_BEFORE / way.scale, APPROACH_AFTER / way.scale);
                let count = ((before + after) / (APPROACH_STEP / way.scale)).ceil() as usize;
                let approach: Vec<Vec3> = (0..=count)
                    .map(|i| hit.s - before + (before + after) * i as f64 / count as f64)
                    .filter_map(|s| (way.map)(s.max(0.0)))
                    .map(|point| unfold(point.as_vec3()))
                    .collect();
                let direction = globes
                    .seam_at(hit_point(&hit.stop).as_vec3())
                    .map_or(hit.way.as_vec3(), |seam| seam.way(hit.way.as_vec3()));
                FarEnd::Ground {
                    at,
                    direction,
                    approach,
                }
            }
        }
    }

    /// The shot in the open space along `line` from the parameter `from`, among the balls, up to
    /// `MAX_GAP` farther.
    fn space(
        &mut self,
        solar: &'a Solar,
        sight: &Sight,
        line: Line,
        from: f64,
        path: &mut Path,
    ) -> Result<FarEnd, FarRefusal> {
        let time = sight.time;
        let last = from + MAX_GAP;
        let mut s = from;
        for _ in 0..MOST_FRAMES {
            let met = Ball::all(solar)
                .filter_map(|ball| {
                    let sphere = ball.sphere(solar, time)?;
                    let (enter, out) = line.through(&sphere)?;
                    (out > s + 1e-6 && enter < last).then_some((enter.max(s), out, ball))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let to = met.map_or(last, |(enter, ..)| enter);
            if let Some(end) = self.open_space(solar, time, line, s, to, path) {
                return Ok(end);
            }
            let Some((enter, out, ball)) = met else {
                return Err(FarRefusal::Nothing);
            };
            let Some(frame) = ball.frame() else {
                return Err(FarRefusal::Sun);
            };
            let way = self.ball_way(solar, sight, frame, line, out);
            let walked = self.walk(&*way.map, enter, way.end, way.step, way.ground);
            let gone = walked.hit.as_ref().map_or(walked.last, |hit| hit.s) - enter;
            path.add(frame, &walked.points, gone * way.scale);
            if let Some(hit) = walked.hit {
                return Ok(self.end(&way, hit));
            }
            s = out;
        }
        Err(FarRefusal::Nothing)
    }

    /// The way through the frame of a ball entered from space along `line`, up to the parameter
    /// `out`, where the line leaves its sphere.
    fn ball_way(
        &self,
        solar: &'a Solar,
        sight: &Sight,
        frame: Frame,
        line: Line,
        out: f64,
    ) -> Way<'a> {
        let (time, anchor) = (sight.time, sight.anchor);
        let planet = solar.planet(frame);
        let (ground, scale, top) = match (frame, planet) {
            (Frame::Planet(_), Some(planet)) => match &planet.sheets {
                Some(sheets) => (
                    Ground::Level(f64::from(sheets.sea)),
                    sheets.radius() / f64::from(planet.body.half),
                    f64::from(planet.ceiling(sheets)),
                ),
                None => (Ground::Ball(planet.body), 1.0, f64::INFINITY),
            },
            _ => (
                Ground::Earth,
                solar
                    .land
                    .map_or(1.0, |land| land.radius() / f64::from(solar.earth)),
                f64::from(solar.ceiling),
            ),
        };
        let flat_earth = frame == Frame::Earth && solar.land.is_none();
        let map = move |s: f64| {
            let place = line.at(s).as_vec3();
            let at = if flat_earth {
                let out = solar.earth_turn(time).inverse() * (place - solar.centre);
                solar.over_the_earth(out, anchor)?.0
            } else {
                solar.back_to(frame, place, time).0
            };
            (f64::from(at.y) < top).then_some(at.as_dvec3())
        };
        let rigid = matches!(ground, Ground::Ball(_));
        Way {
            map: Box::new(map),
            end: out,
            step: if rigid { f64::MAX } else { STEP / scale },
            leaves: false,
            ground,
            scale,
        }
    }

    /// The open space along `line` from `s` to `to`: its legs, in the space of the Earth or in that
    /// of the sun, and the blocks on the way there. The end, if one is hit.
    fn open_space(
        &mut self,
        solar: &Solar,
        time: f64,
        line: Line,
        s: f64,
        to: f64,
        path: &mut Path,
    ) -> Option<FarEnd> {
        if to <= s {
            return None;
        }
        // where the space of the sun begins: out of the bubble of the Earth, or under its floor
        let mut cuts = vec![s, to];
        if let Some(sun) = &solar.sun {
            let bubble = Sphere {
                middle: solar.centre.as_dvec3(),
                radius: f64::from(sun.bubble),
            };
            if let Some((a, b)) = line.through(&bubble) {
                cuts.extend([a, b]);
            }
            if line.way.y != 0.0 {
                cuts.push((f64::from(solar.lowest()) - line.origin.y) / line.way.y);
            }
        }
        cuts.retain(|cut| (s..=to).contains(cut));
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for pair in cuts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let middle = line.at((a + b) / 2.0).as_vec3();
            let frame = match &solar.sun {
                Some(sun) if !solar.in_bubble(sun, middle, 0.0) => Frame::Sun,
                _ => Frame::Space,
            };
            let map = |s: f64| {
                solar
                    .back_to(frame, line.at(s).as_vec3(), time)
                    .0
                    .as_dvec3()
            };
            let (from, until) = (map(a), map(b));
            // what is built in space and the asteroids, over the floor of the open space
            let mut low = a;
            let mut high = b;
            if frame == Frame::Space && line.way.y != 0.0 {
                let floor = (f64::from(solar.floor) - line.origin.y) / line.way.y;
                if line.way.y > 0.0 {
                    low = low.max(floor);
                } else {
                    high = high.min(floor);
                }
            }
            if frame == Frame::Sun || high > low {
                let (low, high) = if frame == Frame::Sun {
                    (a, b)
                } else {
                    (low, high)
                };
                if let Some(hit) = self.chord(map(low), map(high), Ground::Open) {
                    let stop_at = low + hit.t;
                    path.add(frame, &[from, hit_point(&hit.stop)], stop_at - a);
                    let way = Way {
                        map: Box::new(move |s| Some(map(s))),
                        end: b,
                        step: b - a,
                        leaves: false,
                        ground: Ground::Open,
                        scale: 1.0,
                    };
                    let way_hit = WayHit {
                        stop: hit.stop,
                        s: stop_at,
                        way: line.way,
                    };
                    return Some(self.end(&way, way_hit));
                }
            }
            path.add(frame, &[from, until], b - a);
        }
        None
    }

    /// Walks the way `map` from `from` to `end`, chord by chord `step` long, through the loaded
    /// chunks and over the ground past them, until it stops or goes out of the frame.
    fn walk(
        &mut self,
        map: &dyn Fn(f64) -> Option<DVec3>,
        from: f64,
        end: f64,
        step: f64,
        ground: Ground,
    ) -> Walked {
        let mut walked = Walked {
            last: from,
            ..Default::default()
        };
        if end <= from {
            return walked;
        }
        let chords = ((end - from) / step).ceil().clamp(1.0, 1e6) as usize;
        let globes = self.world.globes();
        let mut before: Option<(f64, DVec3)> = None;
        for i in 0..=chords {
            let s = from + (end - from) * i as f64 / chords as f64;
            let here = map(s);
            match (before, here) {
                (Some((s0, a)), Some(b)) => {
                    // over the edge of a sheet, beside where it comes from
                    let next = globes
                        .unfolding(a.as_vec3(), b.as_vec3())
                        .map_or(b, |seam| seam.point(b.as_vec3()).as_dvec3());
                    if let Some(hit) = self.chord(a, next, ground) {
                        let long = a.distance(next).max(1e-9);
                        let stop = hit_point(&hit.stop);
                        walked.points.push(stop);
                        walked.hit = Some(WayHit {
                            stop: hit.stop,
                            s: s0 + (s - s0) * hit.t / long,
                            way: (next - a) / long,
                        });
                        return walked;
                    }
                    walked.points.push(b);
                }
                (None, Some(b)) => walked.points.push(b),
                (Some(_), None) => {
                    walked.left = true;
                    walked.last = s;
                    return walked;
                }
                (None, None) => {}
            }
            before = here.map(|at| (s, at));
            walked.last = s;
        }
        walked
    }

    /// The first stop on the straight chord from `a` to `b` of a map: a block of a loaded chunk,
    /// or the ground past them.
    fn chord(&mut self, a: DVec3, b: DVec3, ground: Ground) -> Option<Hit> {
        let long = a.distance(b);
        if long <= 1e-9 || !long.is_finite() {
            return None;
        }
        let way = (b - a) / long;
        let block = self.blocks(a, way, long);
        let limit = block.as_ref().map_or(long, |hit| hit.t);
        self.ground(a, way, limit, ground).or(block)
    }

    /// The first block hit from `a` along `way` within `long` blocks, through the loaded chunks
    /// that hold any: the chunks are walked, and the voxels of those only.
    fn blocks(&self, a: DVec3, way: DVec3, long: f64) -> Option<Hit> {
        let size = f64::from(CHUNK_SIZE);
        let mut chunk = (a / size).floor().as_ivec3();
        let step = steps(way);
        let next = |chunk: IVec3, axis: usize| {
            if way[axis] == 0.0 {
                return f64::INFINITY;
            }
            let side = f64::from(chunk[axis] + i32::from(step[axis] > 0)) * size;
            (side - a[axis]) / way[axis]
        };
        let mut bounds = DVec3::new(next(chunk, 0), next(chunk, 1), next(chunk, 2));
        let delta = (size / way.abs()).to_array();
        let (mut t, mut entered) = (0.0, None);
        loop {
            let exit = bounds.min_element();
            let held = self
                .world
                .chunk_seen(chunk)
                .is_some_and(|(chunk, _)| !chunk.is_empty());
            if held {
                if let Some(hit) = self.voxels(a, way, t, exit.min(long), entered) {
                    return Some(hit);
                }
            }
            if exit >= long {
                return None;
            }
            let axis = least_axis(bounds);
            t = bounds[axis];
            bounds[axis] += delta[axis];
            chunk[axis] += step[axis];
            entered = Some(axis);
        }
    }

    /// The first block hit from `a` along `way` between `from` and `until` blocks along it, the
    /// ray coming in by the axis `entered` (none at its start).
    fn voxels(
        &self,
        a: DVec3,
        way: DVec3,
        from: f64,
        until: f64,
        entered: Option<usize>,
    ) -> Option<Hit> {
        let start = a + way * from;
        let step = steps(way);
        let mut voxel = (start + way * 1e-7).floor().as_ivec3();
        let next = |voxel: IVec3, axis: usize| {
            if way[axis] == 0.0 {
                return f64::INFINITY;
            }
            let side = f64::from(voxel[axis] + i32::from(step[axis] > 0));
            (side - a[axis]) / way[axis]
        };
        let mut bounds = DVec3::new(next(voxel, 0), next(voxel, 1), next(voxel, 2));
        let delta = (1.0 / way.abs()).to_array();
        // at the start of the ray, in by the side it goes along most
        let mut axis = entered.unwrap_or_else(|| way.abs().max_position());
        let mut t = from;
        let direction = way.as_vec3();
        for _ in 0..(3 * CHUNK_SIZE as usize + 3) {
            if t > until {
                return None;
            }
            if let Some(block) = self.world.get_block(voxel) {
                let back = (t - 0.5).max(from - 0.5);
                let origin = (a + way * back).as_vec3();
                let face = FaceDirection::toward(-IVec3::AXES[axis] * step[axis])
                    .unwrap_or(FaceDirection::PlusY);
                if let Some(response) = colliding_hit(*block, voxel, face, origin, direction) {
                    let point =
                        aabb_ray_hit(&response.bbox, &origin, &direction, &(1.0 / direction))
                            .map_or(origin, |(point, _)| point);
                    let along = back + f64::from((point - origin).length());
                    return Some(Hit {
                        t: along,
                        stop: Stop::Block(response, a + way * along),
                    });
                }
            }
            axis = least_axis(bounds);
            t = bounds[axis];
            bounds[axis] += delta[axis];
            voxel[axis] += step[axis];
        }
        None
    }

    /// Where the ray from `a` along `way` meets `ground` past the loaded chunks, within `limit`
    /// blocks: sampled, each step as long as half the height over the ground, the loaded chunks
    /// passed over.
    fn ground(&mut self, a: DVec3, way: DVec3, limit: f64, ground: Ground) -> Option<Hit> {
        if matches!(ground, Ground::Open)
            || (matches!(ground, Ground::Earth) && self.surface.is_none())
        {
            return None;
        }
        let size = f64::from(CHUNK_SIZE);
        let mut t = 0.0;
        let mut before: Option<f64> = None;
        while t < limit {
            let at = a + way * t;
            let chunk = (at / size).floor().as_ivec3();
            if self.world.is_chunk_loaded(chunk) {
                let low = chunk.as_dvec3() * size;
                let out = (0..3)
                    .filter(|axis| way[*axis] != 0.0)
                    .map(|axis| {
                        let side = low[axis] + if way[axis] > 0.0 { size } else { 0.0 };
                        (side - a[axis]) / way[axis]
                    })
                    .fold(f64::INFINITY, f64::min);
                t = out.max(t) + 1e-6;
                before = None;
                continue;
            }
            let clear = self.clearance(ground, at)?;
            if clear <= 0.0 {
                // back to where it went under, between the last sample and this one
                let (mut over, mut under) = (before.unwrap_or(t), t);
                for _ in 0..MOST_HALVINGS {
                    if under - over <= GROUND_PRECISION {
                        break;
                    }
                    let middle = (over + under) / 2.0;
                    match self.clearance(ground, a + way * middle) {
                        Some(clear) if clear > 0.0 => over = middle,
                        _ => under = middle,
                    }
                }
                return Some(Hit {
                    t: under,
                    stop: Stop::Ground(a + way * under),
                });
            }
            before = Some(t);
            // the farther, the longer the steps: a far ground is seen coarsely, and a ray
            // grazing a plain thousands of blocks long reads hundreds of columns, not thousands
            t += (clear * 0.5).max(t * GROUND_STEP_SHARE).max(1.0);
        }
        None
    }

    /// How high `at` is over `ground`; none once too many surfaces were read.
    fn clearance(&mut self, ground: Ground, at: DVec3) -> Option<f64> {
        match ground {
            Ground::Open => None,
            Ground::Earth => {
                if self.reads >= MOST_READS {
                    return None;
                }
                self.reads += 1;
                let surface = (self.surface?)(at.x.floor() as i32, at.z.floor() as i32);
                Some(at.y - f64::from(surface + 1))
            }
            Ground::Level(sea) => Some(at.y - sea),
            Ground::Ball(body) => Some(f64::from(body.norm(at.as_vec3()) - body.half)),
        }
    }
}

/// The point a stop is at.
fn hit_point(stop: &Stop) -> DVec3 {
    match stop {
        Stop::Block(_, at) | Stop::Ground(at) => *at,
    }
}

/// The axis of the least of `bounds`.
fn least_axis(bounds: DVec3) -> usize {
    if bounds.x <= bounds.y && bounds.x <= bounds.z {
        0
    } else if bounds.y <= bounds.z {
        1
    } else {
        2
    }
}

/// A straight line, `way` a unit.
#[derive(Clone, Copy, Debug)]
struct Line {
    origin: DVec3,
    way: DVec3,
}

impl Line {
    fn at(&self, s: f64) -> DVec3 {
        self.origin + self.way * s
    }

    /// The parameters where it goes into `sphere` and out of it, if it meets it.
    fn through(&self, sphere: &Sphere) -> Option<(f64, f64)> {
        let off = self.origin - sphere.middle;
        let half = off.dot(self.way);
        let rest = off.length_squared() - sphere.radius * sphere.radius;
        let square = half * half - rest;
        if square < 0.0 {
            return None;
        }
        let root = square.sqrt();
        Some((-half - root, -half + root))
    }
}

struct Sphere {
    middle: DVec3,
    radius: f64,
}

/// A ball of space a shot may meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ball {
    Earth,
    Planet(usize),
    Sun,
}

impl Ball {
    fn of(frame: Frame) -> Self {
        match frame {
            Frame::Planet(rank) => Ball::Planet(rank),
            _ => Ball::Earth,
        }
    }

    fn all(solar: &Solar) -> impl Iterator<Item = Ball> {
        [Ball::Earth, Ball::Sun]
            .into_iter()
            .chain((0..solar.planets.len()).map(Ball::Planet))
    }

    /// The frame of its ground; none for the sun.
    fn frame(self) -> Option<Frame> {
        match self {
            Ball::Earth => Some(Frame::Earth),
            Ball::Planet(rank) => Some(Frame::Planet(rank)),
            Ball::Sun => None,
        }
    }

    /// Where it is in space at `time`: the sphere of its frame, the sun's fire.
    fn sphere(self, solar: &Solar, time: f64) -> Option<Sphere> {
        let (middle, radius) = match self {
            Ball::Earth => (solar.centre, solar.shell()),
            Ball::Planet(rank) => {
                let planet = solar.planets.get(rank)?;
                (solar.place(planet, time), planet.domain())
            }
            Ball::Sun => (solar.sun_place(time)?, solar.sun?.radius),
        };
        Some(Sphere {
            middle: middle.as_dvec3(),
            radius: f64::from(radius),
        })
    }
}

/// The step along each axis of a ray along `way`: none along an axis it does not go along.
fn steps(way: DVec3) -> IVec3 {
    let step = |along: f64| {
        if along > 0.0 {
            1
        } else if along < 0.0 {
            -1
        } else {
            0
        }
    };
    IVec3::new(step(way.x), step(way.y), step(way.z))
}

pub mod rules;

#[cfg(test)]
mod tests;
