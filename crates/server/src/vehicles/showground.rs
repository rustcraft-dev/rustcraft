//! The showground of the vehicles, a world of the bench (`crate::bench`, `BENCH_VEHICLES`): a
//! flat plateau of grass at the spawn of a new world, its round Earth, its Moon and its planets
//! around, with every prefab of `/vehicle` on it, ready to go, for the developers to look at them
//! and try them, as far as space. The land vehicles stand in a row, their noses to the north,
//! before a long field to take off from; the boats float in a basin at the east end of the row; a
//! train of every ready car stands on a loop of track to the south. A sign before each one gives
//! its name and the command that launches another. On the south shore of the basin is a harbour
//! (`Harbour`): a quay with bollards and two boats moored to them, a buoy out in the water, a
//! lighthouse at the quay's east end, and a slipway into the basin with a ship gantry at its head.
//! Around the submarine and the diving bell's tender, the basin is dug into a pit deep enough to
//! dive in.
//!
//! The plateau is a set of saved maps placed in the world (`world::saved_map`), which level the
//! land: filled under its top, cleared over it. The world is never saved, and a map goes back
//! into its chunks each time they load again.

use std::sync::Arc;

use bevy::math::{IVec2, IVec3, Quat, Vec3, Vec3Swizzles};
use shared::messages::SIGN_LINES;
use shared::players::PLAYER_HEIGHT;
use shared::trains::READY_CARS;
use shared::vehicles::blueprint::Blueprint;
use shared::vehicles::mooring::{bollard_point, cleat_point, Mooring, SLACK};
use shared::vehicles::{Vehicle, VehiclePose};
use shared::world::liquid::surface_height;
use shared::world::{BlockData, BlockDirection, BlockId};

use super::command::{make_ready, new_id, PREFABS};
use crate::trains::place::ready_car;
use crate::world::data::ServerWorldMap;
use crate::world::saved_map::{Placement, SavedMap};
use crate::world::tracks::{lay_from, Stretch};

/// How deep the land is filled under the top of the plateau, over a valley or the sea.
const FILL: i32 = 24;
/// How high the land is cleared over the top of the plateau: the hills and the trees.
const CLEAR: i32 = 64;
/// How deep the basin is under the top of the plateau, its floor below: deep enough for the
/// keels and the screws of the ships.
const BASIN_DEPTH: i32 = 7;
/// The prefabs that float: they are put in the basin, not in the row.
const BOATS: &[&str] = &[
    "raft",
    "motorboat",
    "trawler",
    "schooner",
    "coaster",
    "ferry",
    "liner",
    "submarine",
    "tender",
];
/// The boats that go down: the water is dug deeper around them (`Layout::dive`), for the
/// submarine to dive in and the tender to lower its bell into.
const DIVERS: &[&str] = &["submarine", "tender"];
/// How deep the pit of the divers is under the top of the plateau, its floor below: less than the
/// land filled under it.
const DIVE_DEPTH: i32 = FILL - 2;
/// The water around the divers in their pit, on each side.
const DIVE_ROOM: i32 = 8;
/// The blocks between two vehicles side by side.
const GAP: f32 = 6.0;
/// How far the field goes north of the noses of the row, for the aircraft to take off.
const RUNWAY: i32 = 256;
/// The ground left around everything else.
const MARGIN: i32 = 32;
/// The water around the boats in the basin, on each side.
const BASIN_ROOM: i32 = 24;
/// How far north of the row a new player stands, looking at it.
const VIEW: i32 = 28;
/// How far south of the row the loop of track starts, and the radius of its two bends.
const TRACK_AWAY: i32 = 16;
const TRACK_RADIUS: i32 = 32;
/// How deep the quay of the harbour is, from the water; how wide its slipway; how far apart the
/// bollards along its edge; how high its lighthouse's tower.
const QUAY: i32 = 5;
const SLIPWAY_WIDTH: i32 = 9;
const BOLLARD_EVERY: i32 = 8;
const TOWER: i32 = 8;
/// How far from its gantry a plan starts on a slipway, in blocks (`command::place`), and some
/// room.
const GANTRY_ROOM: i32 = 4;
/// The boats moored along the quay, their bows to the west.
const MOORED: &[&str] = &["motorboat", "trawler"];
/// How far the lines of a moored boat lead beyond its bow and its stern, to their bollards.
const LEAD: f32 = 2.0;
/// How far down a new player looks, in radians: at the row, the tops of the rockets in view.
pub const LOOK_PITCH: f32 = 0.05;
/// How far before a vehicle its sign stands.
const SIGN_AHEAD: f32 = 2.0;
/// The side of the square tiles the ground is placed in: a saved map holds at most
/// `MAP_CELLS` cells, `FILL + CLEAR` high.
const TILE: i32 = 128;
/// The pack the placements of the ground are made for.
const PACK: &str = "showground";

/// Where everything of the showground stands.
pub struct Layout {
    /// Each vehicle by its prefab, at its pose.
    pub vehicles: Vec<(&'static str, Vehicle)>,
    /// The height of the top of the plateau: the grass, and the water of the basin.
    pub top: i32,
    /// The columns of the plateau, lowest and highest corners, both included.
    pub ground: (IVec2, IVec2),
    /// The columns of the basin, lowest and highest corners, both included.
    pub basin: (IVec2, IVec2),
    /// The columns of the pit dug deeper in the basin around the boats that go down.
    pub dive: (IVec2, IVec2),
    /// Where a new player stands (the block under its feet), and the column it looks at.
    pub stand: IVec3,
    pub looks_at: IVec2,
    /// Where the loop of track starts, on the ground, going east, and how long its straights
    /// are.
    pub track: (Vec3, f32),
    /// The signs, each where it stands and its lines.
    pub signs: Vec<(IVec3, [String; SIGN_LINES])>,
    /// The harbour on the south shore of the basin.
    pub harbour: Harbour,
}

/// The harbour of the basin, on its south shore (`docs/rfcs/ship-modules.md`, Harbour): a quay
/// along the water, bollards on its edge and boats moored to some, a mooring buoy out in the
/// water, a lighthouse at the quay's east end, and at its west end a slipway that runs north
/// into the basin, a ship gantry at its head.
pub struct Harbour {
    /// The columns of the quay, lowest and highest corners: its north row is its edge.
    pub quay: (IVec2, IVec2),
    pub bollards: Vec<IVec3>,
    pub buoy: IVec3,
    /// The columns of the lighthouse's tower, and its lantern on top.
    pub tower: (IVec2, IVec2),
    pub lantern: IVec3,
    /// The columns of the slipway, and the gantry at its head.
    pub slipway: (IVec2, IVec2),
    pub gantry: IVec3,
}

/// Whether the column `column` is between the corners `lo` and `hi`, both included.
fn within(column: IVec2, (lo, hi): (IVec2, IVec2)) -> bool {
    column.cmpge(lo).all() && column.cmple(hi).all()
}

impl Harbour {
    /// The block of the harbour at `at`, on a plateau of top `top`: `Some(None)` for air, `None`
    /// where the harbour leaves the plateau as it is.
    fn block(&self, at: IVec3, top: i32) -> Option<Option<BlockData>> {
        let named = |name: &str| BlockId::from_name(name).unwrap_or(BlockId::Stone);
        let column = IVec2::new(at.x, at.z);
        let id = if self.bollards.contains(&at) {
            BlockId::Bollard
        } else if at == self.buoy {
            BlockId::MooringBuoy
        } else if at == self.gantry {
            BlockId::ShipGantry
        } else if at == self.lantern {
            BlockId::LighthouseLantern
        } else if at == self.lantern + IVec3::Y {
            named("black_terracotta")
        } else if within(column, self.tower) && (top + 1..=top + TOWER).contains(&at.y) {
            // banded red and white, two blocks a band
            if (at.y - top - 1) / 2 % 2 == 0 {
                named("white_terracotta")
            } else {
                named("red_terracotta")
            }
        } else if within(column, self.slipway) && at.y == top {
            BlockId::Slipway
        } else if within(column, self.quay) && at.y == top && at.z == self.quay.0.y {
            named("quay_edge")
        } else if within(column, self.quay) && at.y == top {
            named("quay_stone")
        } else if within(column, self.quay)
            && at.z == self.quay.0.y
            && (1..BASIN_DEPTH).contains(&(top - at.y))
        {
            // the wall of the quay down to the floor of the basin
            named("quay_stone")
        } else {
            return None;
        };
        // the slipway and the gantry run north, into the basin
        Some(Some(BlockData::new(id, BlockDirection::Front)))
    }
}

/// Lays out the harbour of `basin` on a plateau of top `top`, its slipway long enough for a boat
/// `longest` blocks long: the harbour, and the boats moored along its quay, with their lines.
fn harbour(
    basin: (IVec2, IVec2),
    top: i32,
    longest: i32,
) -> (Harbour, Vec<(&'static str, Vehicle)>) {
    let (lo, hi) = basin;
    let edge = hi.y + 1;
    let slip_west = lo.x + 2;
    let slip_east = slip_west + SLIPWAY_WIDTH - 1;
    let gantry_z = edge + longest + GANTRY_ROOM;
    let quay = (
        IVec2::new(slip_east + 1, edge),
        IVec2::new(hi.x + 4, edge + QUAY - 1),
    );
    // the boats along the quay, a block off its wall, a line from each end to a bollard beyond
    let surface = top as f32 + surface_height(0);
    let mut moored = Vec::new();
    let mut bollards = Vec::new();
    let mut x = (slip_east + GAP as i32) as f32;
    for name in MOORED {
        let Some((name, text)) = PREFABS.iter().find(|(prefab, _)| prefab == name) else {
            continue;
        };
        let mut boat = prefab(name, text);
        boat.pose.rotation = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let size = footprint(&boat);
        put(
            &mut boat,
            Vec3::new(x, (top + 1) as f32, edge as f32 - 1.0 - size.z),
        );
        boat.pose.translation.y += surface - draft(&boat) - (top + 1) as f32;
        let (box_lo, box_hi) = boat.world_box().expect("a prefab has blocks");
        for end in [box_lo.x - LEAD, box_hi.x + LEAD] {
            let post = IVec3::new(end.floor() as i32, top + 1, edge);
            let held = bollard_point(post);
            let cleat = boat
                .blocks()
                .map(|(cell, _)| cell)
                .filter(|cell| boat.block(*cell + IVec3::Y).is_none())
                .min_by(|a, b| {
                    let far = |cell: &IVec3| cleat_point(&boat, *cell).distance_squared(held);
                    far(a).total_cmp(&far(b))
                })
                .expect("a prefab has blocks");
            let length = cleat_point(&boat, cleat).distance(held) + SLACK;
            boat.moorings.push(Mooring {
                cleat,
                post,
                length,
            });
            bollards.push(post);
        }
        x = box_hi.x + GAP * 2.0;
        moored.push((*name, boat));
    }
    // and more along the rest of its edge
    for x in (quay.0.x + 2..hi.x - 1).step_by(BOLLARD_EVERY as usize) {
        let post = IVec3::new(x, top + 1, edge);
        if bollards
            .iter()
            .all(|other| (other.x - x).abs() > BOLLARD_EVERY / 2)
        {
            bollards.push(post);
        }
    }
    let tower = (IVec2::new(hi.x + 1, edge), IVec2::new(hi.x + 3, edge + 2));
    let harbour = Harbour {
        quay,
        bollards,
        buoy: IVec3::new(hi.x - 2 * BOLLARD_EVERY, top - 2, hi.y - 3 * QUAY),
        tower,
        lantern: IVec3::new(hi.x + 2, top + TOWER + 1, edge + 1),
        slipway: (
            IVec2::new(slip_west, edge),
            IVec2::new(slip_east, gantry_z - 1),
        ),
        gantry: IVec3::new(slip_west + SLIPWAY_WIDTH / 2, top + 1, gantry_z),
    };
    (harbour, moored)
}

/// The vehicle of the prefab `text`, unturned, at the origin, its fuel and power full, and held
/// where it is put as by its landing gear: a plane does not roll away, nor an airship drift, by
/// itself, and the first throttle of its pilot frees it (`physics::land_on_gear`).
fn prefab(name: &str, text: &str) -> Vehicle {
    let blocks = Blueprint::parse(text)
        .and_then(|blueprint| blueprint.blocks())
        .unwrap_or_else(|err| panic!("the prefab {name} cannot be read: {err}"));
    let mut vehicle = Vehicle::from_blocks(blocks, VehiclePose::default());
    make_ready(&mut vehicle);
    // a station is anchored for good
    if !vehicle.anchored {
        vehicle.anchored = true;
        vehicle.gear_held = true;
    }
    vehicle
}

/// Puts `vehicle` with the lowest corner of its box at `corner`, on whole blocks.
fn put(vehicle: &mut Vehicle, corner: Vec3) {
    let (lo, _) = vehicle.world_box().expect("a prefab has blocks");
    vehicle.pose.translation = (vehicle.pose.translation + corner - lo).round();
}

/// How deep `vehicle`, unturned, floats: how far the bottom of its box sinks under the water
/// before the water its cells displace weighs what it weighs, each cell a unit cube, the air its
/// hull shuts in among them. Its whole height if that never happens.
fn draft(vehicle: &Vehicle) -> f32 {
    let bottom = vehicle.blocks().map(|(cell, _)| cell.y).min().unwrap_or(0);
    let top = vehicle.blocks().map(|(cell, _)| cell.y).max().unwrap_or(0);
    let mut rows = vec![0.0f32; (top - bottom + 1) as usize];
    let air = vehicle.holds().cells().iter().copied();
    for cell in vehicle.blocks().map(|(cell, _)| cell).chain(air) {
        rows[(cell.y - bottom) as usize] += 1.0;
    }
    let displaced = |depth: f32| -> f32 {
        rows.iter()
            .enumerate()
            .map(|(row, cells)| cells * (depth - row as f32).clamp(0.0, 1.0))
            .sum()
    };
    let mass = vehicle.mass().mass;
    let (mut shallow, mut deep) = (0.0, rows.len() as f32);
    for _ in 0..24 {
        let depth = (shallow + deep) / 2.0;
        if displaced(depth) < mass {
            shallow = depth;
        } else {
            deep = depth;
        }
    }
    deep
}

/// The width (x) and the length (z) of the box of `vehicle`.
fn footprint(vehicle: &Vehicle) -> Vec3 {
    let (lo, hi) = vehicle.world_box().expect("a prefab has blocks");
    hi - lo
}

/// The lines of the sign of the vehicle `name`, which `/<command> spawn <name>` launches: its
/// name, then the command.
fn sign_lines(command: &str, name: &str) -> [String; SIGN_LINES] {
    let mut title = name.replace('_', " ");
    if let Some(first) = title.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    let mut lines = [const { String::new() }; SIGN_LINES];
    lines[0] = title;
    lines[2] = format!("/{command} spawn {name}");
    lines
}

/// Where the sign of `vehicle` stands, on the plateau of top `top`: before the middle of its
/// box, its north side, or at `north` when given, as for a boat, whose sign is on the shore.
fn sign_before(vehicle: &Vehicle, top: i32, north: Option<i32>) -> IVec3 {
    let (lo, hi) = vehicle.world_box().expect("a vehicle has blocks");
    let z = north.unwrap_or((lo.z - SIGN_AHEAD).floor() as i32);
    IVec3::new(((lo.x + hi.x) / 2.0).floor() as i32, top + 1, z)
}

/// The block a player standing at the spawn `spawn` stands on (`generation::standing_on`).
fn ground_under(spawn: Vec3) -> IVec3 {
    let feet = spawn - Vec3::Y * (PLAYER_HEIGHT / 2.0 + 1.0);
    feet.floor().as_ivec3()
}

/// Lays out the showground on a plateau whose top is the block `origin`: the row of the land
/// vehicles centred on it with their noses at its z, the basin of the boats east of it, the
/// field around them, the loop of track south, and a sign before each vehicle but the train's
/// cars, which stand where the track takes them.
pub fn layout(origin: IVec3) -> Layout {
    let top = origin.y;
    let (boats, land): (Vec<_>, Vec<_>) = PREFABS
        .iter()
        .map(|(name, text)| (*name, prefab(name, text)))
        .partition(|(name, _)| BOATS.contains(name));
    let row_width = |vehicles: &[(&str, Vehicle)]| {
        let widths: f32 = vehicles.iter().map(|(_, v)| footprint(v).x).sum();
        widths + GAP * vehicles.len().saturating_sub(1) as f32
    };
    let deepest = |vehicles: &[(&str, Vehicle)]| {
        vehicles
            .iter()
            .map(|(_, v)| footprint(v).z.ceil() as i32)
            .max()
            .unwrap_or(0)
    };
    let mut vehicles = Vec::new();
    // the land vehicles on the grass
    let (north, ground_y) = (origin.z as f32, (top + 1) as f32);
    let mut x = origin.x as f32 - (row_width(&land) / 2.0).round();
    let row_west = x as i32;
    for (name, mut vehicle) in land.clone() {
        put(&mut vehicle, Vec3::new(x, ground_y, north));
        x += footprint(&vehicle).x + GAP;
        vehicles.push((name, vehicle));
    }
    let row_east = (x - GAP).ceil() as i32;
    let row_back = origin.z + deepest(&land);
    // the boats in the water, as deep as they float: held a block over it, they showed the
    // paint under their waterlines and their propellers in the air
    let basin_west = row_east + MARGIN / 2;
    let mut x = (basin_west + BASIN_ROOM) as f32;
    let surface = top as f32 + surface_height(0);
    for (name, mut vehicle) in boats.clone() {
        put(&mut vehicle, Vec3::new(x, ground_y, north));
        vehicle.pose.translation.y += surface - draft(&vehicle) - ground_y;
        x += footprint(&vehicle).x + GAP;
        vehicles.push((name, vehicle));
    }
    let basin = (
        IVec2::new(basin_west, origin.z - BASIN_ROOM),
        IVec2::new(
            (x - GAP).ceil() as i32 + BASIN_ROOM,
            origin.z + deepest(&boats) + BASIN_ROOM,
        ),
    );
    let dive = vehicles
        .iter()
        .filter(|(name, _)| DIVERS.contains(name))
        .map(|(_, vehicle)| vehicle.world_box().expect("a prefab has blocks"))
        .fold(None, |pit: Option<(Vec3, Vec3)>, (lo, hi)| {
            Some(pit.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))))
        })
        .map_or((IVec2::ONE, IVec2::ZERO), |(lo, hi)| {
            (
                lo.xz().floor().as_ivec2() - DIVE_ROOM,
                hi.xz().ceil().as_ivec2() + DIVE_ROOM,
            )
        });
    let (harbour, moored) = harbour(basin, top, deepest(&boats));
    let track_north = row_back.max(basin.1.y).max(harbour.gantry.z) + TRACK_AWAY;
    let track = (
        Vec3::new(row_west as f32, ground_y, track_north as f32),
        (row_east - row_west) as f32,
    );
    let south = track_north + 2 * TRACK_RADIUS;
    let ground = (
        IVec2::new(row_west - MARGIN, origin.z - RUNWAY),
        IVec2::new(basin.1.x + MARGIN, south + MARGIN),
    );
    let shore = basin.0.y - SIGN_AHEAD as i32;
    let signs = vehicles
        .iter()
        .map(|(name, vehicle)| {
            let north = BOATS.contains(name).then_some(shore);
            (
                sign_before(vehicle, top, north),
                sign_lines("vehicle", name),
            )
        })
        .collect();
    // the boats of the harbour have no sign: they are boats of the basin moored
    vehicles.extend(moored);
    Layout {
        vehicles,
        top,
        ground,
        basin,
        dive,
        stand: IVec3::new(origin.x, top, origin.z - VIEW),
        looks_at: origin.xz(),
        track,
        signs,
        harbour,
    }
}

impl Layout {
    /// The block of the plateau at `at`, in its columns from `FILL` under its top to `CLEAR`
    /// over it: a sign where one stands, air over the top, the basin's water over its floor and
    /// over that of the pit of the divers, grass over dirt over stone elsewhere.
    pub fn block(&self, at: IVec3) -> Option<BlockData> {
        if self.signs.iter().any(|(sign, _)| *sign == at) {
            // its text toward the north, where the players come from
            return Some(BlockData::new(BlockId::Sign, BlockDirection::Front));
        }
        if let Some(block) = self.harbour.block(at, self.top) {
            return block;
        }
        let column = IVec2::new(at.x, at.z);
        let within = |rect| within(column, rect);
        let id = match self.top - at.y {
            ..0 => return None,
            DIVE_DEPTH if within(self.dive) => BlockId::Stone,
            ..DIVE_DEPTH if within(self.dive) => BlockId::Water,
            BASIN_DEPTH if within(self.basin) => BlockId::Stone,
            ..BASIN_DEPTH if within(self.basin) => BlockId::Water,
            0 => BlockId::Grass,
            1 | 2 => BlockId::Dirt,
            _ => BlockId::Stone,
        };
        Some(BlockData::new(id, BlockDirection::Front))
    }

    /// The tiles of the plateau, each a saved map and where it stands.
    pub fn tiles(&self) -> Vec<(SavedMap, Placement)> {
        let (lo, hi) = self.ground;
        let mut tiles = Vec::new();
        for x in (lo.x..=hi.x).step_by(TILE as usize) {
            for z in (lo.y..=hi.y).step_by(TILE as usize) {
                let size = IVec3::new(
                    TILE.min(hi.x - x + 1),
                    FILL + 1 + CLEAR,
                    TILE.min(hi.y - z + 1),
                );
                let origin = IVec3::new(x, self.top - FILL, z);
                let map = SavedMap::from_fn(size, |local| Ok(self.block(origin + local)))
                    .expect("a tile holds fewer cells than a saved map");
                tiles.push((map, Placement::new(origin, 0, size)));
            }
        }
        tiles
    }
}

/// Makes the world of `world_map` the showground, its plateau at the spawn of the world: its
/// vehicles and its train put, its signs written, its ground placed, its spawn before the row.
/// The look a new player is turned to: yaw and pitch.
pub fn build(world_map: &mut ServerWorldMap) -> (f32, f32) {
    let mut layout = layout(ground_under(world_map.spawn));
    for (_, vehicle) in &layout.vehicles {
        let id = new_id(&world_map.chunks);
        world_map.chunks.vehicles_mut().insert(id, vehicle.clone());
    }
    let (start, straight) = layout.track;
    let half_turn = Stretch::Bend {
        radius: TRACK_RADIUS as f32,
        angle: std::f32::consts::PI,
    };
    let stretches = [
        Stretch::Straight(straight),
        half_turn,
        Stretch::Straight(straight),
        half_turn,
    ];
    let answer = lay_from(world_map, start, Vec3::X, true, &stretches);
    bevy::log::info!("The track of the showground: {answer}");
    let ahead = start + Vec3::X * (TRACK_RADIUS as f32);
    for (car, _) in READY_CARS {
        let Some(blocks) = ready_car(car) else {
            continue;
        };
        let (chunks, trains) = (&mut world_map.chunks, &mut world_map.trains);
        match trains.found(chunks, blocks, ahead, Vec3::X) {
            Some(id) => {
                let vehicle = chunks.vehicles().get(id).expect("just put");
                let at = sign_before(vehicle, layout.top, None);
                layout.signs.push((at, sign_lines("train", car)));
            }
            None => bevy::log::warn!("The {car} found no room on the track of the showground"),
        }
    }
    for (at, lines) in &layout.signs {
        crate::world::home::set_sign(world_map, *at, lines);
    }
    for (map, placement) in layout.tiles() {
        let world = &mut *world_map;
        world
            .placed_maps
            .place(PACK, Arc::new(map), placement, &mut world.chunks)
            .expect("fewer tiles than placements of a pack");
    }
    let stand = layout.stand;
    world_map.spawn = crate::world::generation::standing_on(stand.x, stand.y, stand.z);
    let (yaw, _) = crate::bench::look_to(stand.xz(), layout.looks_at);
    (yaw, LOOK_PITCH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicles::physics::{step, VehiclePhysics};
    use crate::world::generation::standing_on;
    use shared::vehicles::VehicleId;
    use shared::world::ChunkMap;

    /// The top of the plateau of the tests: the spawn of a world, off the origin.
    const ORIGIN: IVec3 = IVec3::new(37, 70, -12);

    /// A world whose spawn is over `ORIGIN`, the chunks of its plateau loaded and empty from
    /// `below` under its top to `above` over it.
    fn world(below: i32, above: i32) -> ServerWorldMap {
        let (lo, hi) = layout(ORIGIN).ground;
        ServerWorldMap {
            chunks: ChunkMap::with_loaded_region(
                IVec3::new(lo.x, ORIGIN.y - below, lo.y),
                IVec3::new(hi.x, ORIGIN.y + above, hi.y),
            ),
            spawn: standing_on(ORIGIN.x, ORIGIN.y, ORIGIN.z),
            ephemeral: true,
            ..Default::default()
        }
    }

    /// The ids of the vehicles of `world_map`.
    fn ids(world_map: &ServerWorldMap) -> Vec<VehicleId> {
        world_map
            .chunks
            .vehicles()
            .iter()
            .map(|(id, _)| id)
            .collect()
    }

    /// The bug caught: the plateau beside the spawn, or below or over its ground.
    #[test]
    fn the_plateau_is_at_the_spawn_of_the_world() {
        let spawn = standing_on(ORIGIN.x, ORIGIN.y, ORIGIN.z);
        assert_eq!(ground_under(spawn), ORIGIN);
        let layout = layout(ORIGIN);
        let (lo, hi) = layout.ground;
        assert!(ORIGIN.xz().cmpge(lo).all() && ORIGIN.xz().cmple(hi).all());
        assert_eq!(layout.top, ORIGIN.y);
    }

    /// The bug caught: a prefab left out of the showground, or two put into each other (thrown
    /// apart and torn as the world starts).
    #[test]
    fn every_prefab_is_on_the_showground_apart_from_the_others() {
        let layout = layout(ORIGIN);
        for (name, _) in PREFABS {
            assert!(
                layout.vehicles.iter().any(|(shown, _)| shown == name),
                "{name}"
            );
        }
        let boxes: Vec<(Vec3, Vec3)> = layout
            .vehicles
            .iter()
            .map(|(_, v)| v.world_box().unwrap())
            .collect();
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                let apart = a.0.cmpge(b.1).any() || b.0.cmpge(a.1).any();
                assert!(apart, "{a:?} and {b:?} meet");
            }
        }
    }

    /// The bug caught: a submarine put where the basin is too shallow to dive, or a pit dug
    /// under the quay.
    #[test]
    fn the_divers_float_over_a_pit_deeper_than_they_are_high_inside_the_basin() {
        let layout = layout(ORIGIN);
        let (lo, hi) = layout.dive;
        assert!(within(lo, layout.basin) && within(hi, layout.basin));
        let quay = layout.harbour.quay;
        assert!(hi.y < quay.0.y || lo.y > quay.1.y || hi.x < quay.0.x || lo.x > quay.1.x);
        for (name, vehicle) in layout.vehicles.iter().filter(|(n, _)| DIVERS.contains(n)) {
            let (lo, hi) = vehicle.world_box().unwrap();
            let height = (hi.y - lo.y).ceil() as i32;
            let middle = ((lo + hi) / 2.0).floor().as_ivec3();
            let deep = IVec3::new(middle.x, lo.y.floor() as i32 - 2 * height, middle.z);
            assert_eq!(
                layout.block(deep).map(|block| block.id),
                Some(BlockId::Water),
                "{name}"
            );
        }
    }

    /// The bug caught: a vehicle off the plateau, or a boat out of the water, falling or
    /// stranded.
    #[test]
    fn the_land_vehicles_stand_on_the_grass_and_the_boats_float_in_the_water() {
        let layout = layout(ORIGIN);
        for (name, vehicle) in &layout.vehicles {
            let (lo, hi) = vehicle.world_box().unwrap();
            let under = (lo + hi) / 2.0;
            let below = IVec3::new(under.x.floor() as i32, layout.top, under.z.floor() as i32);
            let block = layout.block(below).map(|block| block.id);
            let wanted = if BOATS.contains(name) {
                BlockId::Water
            } else {
                BlockId::Grass
            };
            assert_eq!(block, Some(wanted), "{name}");
            if BOATS.contains(name) {
                let surface = layout.top as f32 + surface_height(0);
                assert!(
                    lo.y < surface && hi.y > surface,
                    "{name} is not in the water: {lo}..{hi}"
                );
                assert!(
                    lo.y > (layout.top - BASIN_DEPTH + 1) as f32,
                    "{name} sits on the floor: {lo}"
                );
            } else {
                assert!(
                    (lo.y - (layout.top + 1) as f32).abs() < 1e-3,
                    "{name} is not on the ground: {lo}"
                );
            }
        }
        let stand = layout.stand;
        assert_eq!(
            layout.block(stand).map(|block| block.id),
            Some(BlockId::Grass)
        );
    }

    /// The bug caught: a hill or a tree left standing in the plateau, among the vehicles, or a
    /// hollow under it.
    #[test]
    fn the_plateau_levels_the_land_under_the_showground() {
        let mut world_map = world(16, 32);
        let hill = ORIGIN + IVec3::new(0, 0, -8);
        let stone = BlockData::new(BlockId::Stone, BlockDirection::Front);
        for y in 1..=20 {
            world_map.chunks.set_block(hill + IVec3::Y * y, stone);
        }
        build(&mut world_map);
        world_map.placed_maps.lay_loaded(&mut world_map.chunks);
        let id_at = |at: IVec3| world_map.chunks.get_block(at).map(|block| block.id);
        for y in 1..=20 {
            assert_eq!(id_at(hill + IVec3::Y * y), None, "{y} over the top");
        }
        assert_eq!(id_at(hill), Some(BlockId::Grass));
        assert_eq!(id_at(hill - IVec3::Y * 10), Some(BlockId::Stone));
    }

    /// The bug caught: a vehicle without its sign, or a sign whose command launches nothing.
    #[test]
    fn every_vehicle_has_a_sign_before_it_with_the_command_that_launches_it() {
        let mut world_map = world(16, 32);
        build(&mut world_map);
        world_map.placed_maps.lay_loaded(&mut world_map.chunks);
        let signs = &world_map.places.signs;
        let names = PREFABS.iter().map(|(name, _)| ("vehicle", *name));
        let cars = READY_CARS.iter().map(|(car, _)| ("train", *car));
        for (command, name) in names.chain(cars) {
            let wanted = format!("/{command} spawn {name}");
            let (at, text) = signs
                .iter()
                .find(|(_, text)| text.lines().any(|line| line == wanted))
                .unwrap_or_else(|| panic!("no sign says {wanted}"));
            assert_eq!(
                world_map.chunks.get_block(*at).map(|block| block.id),
                Some(BlockId::Sign),
                "{text}"
            );
            let words: Vec<&str> = wanted.split(' ').skip(1).collect();
            let parsed = match command {
                "vehicle" => crate::vehicles::command::parse(&words).map(|p| p.is_ok()),
                _ => crate::trains::command::parse(&words).map(|p| p.is_ok()),
            };
            assert_eq!(parsed, Some(true), "{wanted}");
        }
    }

    /// The bug caught: the showground's vehicles roll, slide, sink or fly away by themselves
    /// once the world runs, no one at their controls; or stay held once a pilot opens the
    /// throttle.
    #[test]
    fn the_vehicles_of_the_showground_stay_where_they_are_put() {
        let layout = layout(ORIGIN);
        let mut world_map = world(16, 112);
        build(&mut world_map);
        world_map.placed_maps.lay_loaded(&mut world_map.chunks);
        // as the broadcast of a tick does: the physics looks at the blocks changed since
        world_map.chunks.take_changed_blocks();
        // each vehicle by its prefab, found by where the layout put it
        let before: Vec<(&str, VehicleId, Vec3)> = layout
            .vehicles
            .iter()
            .filter_map(|(name, put)| {
                let at = put.pose.translation;
                let (id, _) = world_map
                    .chunks
                    .vehicles()
                    .iter()
                    .find(|(_, vehicle)| vehicle.pose.translation == at)?;
                Some((*name, id, at))
            })
            .collect();
        assert_eq!(before.len(), layout.vehicles.len());
        let mut physics = VehiclePhysics::default();
        for tick in 0..10 * shared::REALTIME_TICKS_PER_SECOND {
            step(&mut physics, &mut world_map.chunks, tick);
        }
        let moved: Vec<String> = before
            .iter()
            .filter_map(|&(name, id, at)| {
                let Some(vehicle) = world_map.chunks.vehicles().get(id) else {
                    return Some(format!("{name} is gone"));
                };
                let moved = vehicle.pose.translation - at;
                (moved.length() >= 1.5).then(|| format!("{name} went {moved}"))
            })
            .collect();
        assert!(moved.is_empty(), "{moved:?}");

        // a throttle frees all but the stations, which no one steers
        let steered: Vec<VehicleId> = before
            .iter()
            .map(|&(_, id, _)| id)
            .filter(|&id| world_map.chunks.vehicles().get(id).unwrap().gear_held)
            .collect();
        assert!(!steered.is_empty());
        for (_, vehicle) in world_map.chunks.vehicles_mut().iter_mut() {
            vehicle.controls.forward = 1.0;
        }
        let tick = 10 * shared::REALTIME_TICKS_PER_SECOND;
        step(&mut physics, &mut world_map.chunks, tick);
        for &(name, id, _) in &before {
            let anchored = world_map.chunks.vehicles().get(id).unwrap().anchored;
            assert_eq!(anchored, !steered.contains(&id), "{name}");
        }
    }

    /// The bug caught: the train of the showground missing a car, in pieces, or off its track.
    #[test]
    fn the_train_of_the_showground_holds_every_ready_car() {
        let mut world_map = world(16, 32);
        build(&mut world_map);
        assert_eq!(world_map.trains.trains.len(), 1);
        let held = ids(&world_map)
            .into_iter()
            .filter(|id| world_map.trains.trains[0].holds(*id))
            .count();
        assert_eq!(held, READY_CARS.len());
    }

    /// The bugs caught: a boat of the harbour moored to nothing, by a line past a line's reach
    /// or too short for where it lies (jerked as the world starts); a lighthouse without its
    /// lantern; a gantry off the head of its slipway, which would build off it.
    #[test]
    fn the_harbour_moors_its_boats_to_its_bollards_and_its_gantry_heads_its_slipway() {
        use shared::vehicles::mooring::LONGEST;
        let layout = layout(ORIGIN);
        let moored: Vec<&Vehicle> = (layout.vehicles.iter())
            .map(|(_, vehicle)| vehicle)
            .filter(|vehicle| !vehicle.moorings.is_empty())
            .collect();
        assert!(!moored.is_empty(), "boats moored at the quay");
        for vehicle in moored {
            for line in &vehicle.moorings {
                let post = layout.block(line.post).map(|block| block.id);
                assert_eq!(post, Some(BlockId::Bollard));
                assert!(vehicle.block(line.cleat).is_some(), "made fast to the boat");
                let span = cleat_point(vehicle, line.cleat).distance(bollard_point(line.post));
                assert!(span <= line.length && line.length <= LONGEST + SLACK);
            }
        }
        let harbour = &layout.harbour;
        // nothing of the quay stands over its top but its bollards and the lighthouse
        let (quay, top) = (harbour.quay, layout.top);
        for x in quay.0.x..=quay.1.x {
            for z in quay.0.y..=quay.1.y {
                let over = IVec3::new(x, top + 2, z);
                if !within(over.xz(), harbour.tower) {
                    assert_eq!(layout.block(over), None, "{over}");
                }
            }
        }
        let lantern = layout.block(harbour.lantern).map(|block| block.id);
        assert_eq!(lantern, Some(BlockId::LighthouseLantern));
        let gantry = harbour.gantry;
        let mut chunks = ChunkMap::with_loaded_region(gantry - IVec3::splat(4), gantry + 4);
        for x in -2..=2 {
            for y in -2..=2 {
                for z in -2..=2 {
                    let at = gantry + IVec3::new(x, y, z);
                    if let Some(block) = layout.block(at) {
                        chunks.set_block(at, block);
                    }
                }
            }
        }
        assert_eq!(
            chunks.get_block(gantry).map(|b| b.id),
            Some(BlockId::ShipGantry)
        );
        assert!(crate::vehicles::slipway::head_of(&chunks, gantry).is_some());
    }
}
