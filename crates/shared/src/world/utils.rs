use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

use bevy::math::{IVec3, Vec3};

use crate::world::LOWEST_SURFACE;
use crate::CHUNK_SIZE;

pub fn block_to_chunk_coord(x: i32) -> i32 {
    x.div_euclid(CHUNK_SIZE)
}

pub fn world_position_to_chunk_position(v: Vec3) -> IVec3 {
    global_block_to_chunk_pos(&v.floor().as_ivec3())
}

pub fn to_global_pos(chunk_pos: &IVec3, local_block_pos: &IVec3) -> IVec3 {
    *chunk_pos * CHUNK_SIZE + *local_block_pos
}

pub fn to_local_pos(global_block_pos: &IVec3) -> IVec3 {
    global_block_pos.rem_euclid(IVec3::splat(CHUNK_SIZE))
}

pub fn global_block_to_chunk_pos(global_block_pos: &IVec3) -> IVec3 {
    IVec3::new(
        block_to_chunk_coord(global_block_pos.x),
        block_to_chunk_coord(global_block_pos.y),
        block_to_chunk_coord(global_block_pos.z),
    )
}

/// How many chunks apart two chunks are, along the axis where they are farthest apart: the
/// chunks within `d` of a chunk form a cube of side `2d + 1` around it.
pub fn chunk_distance(a: IVec3, b: IVec3) -> i32 {
    (a - b).abs().max_element()
}

/// How far above and below its player a render distance reaches, at most, in chunks: the ground
/// lies within a few chunks of height, so a larger render distance only reaches farther along x
/// and z. The chunks within 8 reach 128 blocks above and below the player. In the columns of a
/// sky well, a shaft seen from top to bottom, the reach goes as far up and down as along x and z
/// (`ChunkReach::wells`), and from high over the ground, it goes down to it (`lowest_in_reach`).
pub const MAX_VERTICAL_RENDER_DISTANCE: i32 = 8;

/// The lowest chunk a surface of the terrain lies in: what a player high over the ground is
/// still sent (`lowest_in_reach`).
pub const LOWEST_GROUND_CHUNK: i32 = LOWEST_SURFACE.div_euclid(CHUNK_SIZE);

/// The highest chunk the ground is sent to a player in, about 400 blocks over the sea: there a
/// block of it is a pixel or two wide, and the client already faded it into the far ground.
pub const GROUND_SEEN_FROM: i32 = 28;

/// The lowest chunk the reach of a player in the chunk layer `center` goes down to, with the
/// render distance `distance`, grown by `margin`: the vertical render distance, or, from high
/// over the ground up to `GROUND_SEEN_FROM`, the ground, which would else go away under who climbs,
/// a layer of the whole land at a time. A render distance under the vertical one's most asks
/// for little, and gets no more.
pub fn lowest_in_reach(center: i32, distance: i32, margin: i32) -> i32 {
    let own = center - vertical_render_distance(distance);
    if distance >= MAX_VERTICAL_RENDER_DISTANCE && center <= GROUND_SEEN_FROM + margin {
        own.min(LOWEST_GROUND_CHUNK) - margin
    } else {
        own - margin
    }
}

/// How far above and below its player the render distance `distance` reaches, in chunks.
pub fn vertical_render_distance(distance: i32) -> i32 {
    distance.min(MAX_VERTICAL_RENDER_DISTANCE)
}

/// Whether `chunk` is within `horizontal` chunks of `center` along x and z, and within
/// `vertical` chunks along y.
pub fn chunk_in_reach(chunk: IVec3, center: IVec3, horizontal: i32, vertical: i32) -> bool {
    let gap = (chunk - center).abs();
    gap.x.max(gap.z) <= horizontal && gap.y <= vertical
}

/// Whether `chunk` is within the render distance `distance` of the chunk `center`.
pub fn within_render_distance(chunk: IVec3, center: IVec3, distance: i32) -> bool {
    chunk_in_reach(chunk, center, distance, vertical_render_distance(distance))
}

/// The offsets from its centre of the chunks within the render distance `distance`, nearest
/// first. Each distance is computed once: there are 70 000 of them at 32.
pub fn render_distance_offsets(distance: i32) -> Arc<[IVec3]> {
    static OFFSETS: LazyLock<Mutex<HashMap<i32, Arc<[IVec3]>>>> = LazyLock::new(Default::default);
    let mut offsets = OFFSETS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    offsets
        .entry(distance)
        .or_insert_with(|| {
            let vertical = vertical_render_distance(distance);
            let mut chunks: Vec<IVec3> = (-distance..=distance)
                .flat_map(|x| {
                    (-vertical..=vertical)
                        .flat_map(move |y| (-distance..=distance).map(move |z| IVec3::new(x, y, z)))
                })
                .collect();
            chunks.sort_by_key(|c| c.length_squared());
            chunks.into()
        })
        .clone()
}

/// The directions along x and z a player's travel is rounded to (`ChunkReach::heading`), 45°
/// apart: heading `h` is the angle `h * 45°` from +x toward +z.
pub const HEADINGS: u8 = 8;

/// The chunks around a player within this distance come first whatever its heading: the player
/// must never see a hole next to it.
pub const HEADING_NEAR: i32 = 3;

/// How much the heading weighs in the order of the chunks (`heading_offsets`): a chunk's
/// distance is scaled by `1 - HEADING_LEAD * cos`, the cosine of the angle between its offset
/// and the heading, so that a chunk straight ahead comes with those twice nearer across the
/// heading, and one behind with those 1.5 times farther.
pub const HEADING_LEAD: f32 = 0.5;

/// The unit vector along x and z of the heading `heading` (`HEADINGS`).
pub fn heading_direction(heading: u8) -> bevy::math::Vec2 {
    let angle = f32::from(heading % HEADINGS) * std::f32::consts::TAU / f32::from(HEADINGS);
    bevy::math::Vec2::new(angle.cos(), angle.sin())
}

/// The offsets of `render_distance_offsets(distance)`, in the order a player travelling along
/// `heading` needs them: those within `HEADING_NEAR` first, nearest first, then the others by
/// their distance scaled for the heading (`HEADING_LEAD`), the nearest first at equal weight.
/// The same chunks, in another order; with no heading, `render_distance_offsets`'. Each
/// distance and heading is sorted once: on the caller's thread if not already sorted, so that
/// a tick asks for a heading only once `heading_offsets_ready` says so.
pub fn heading_offsets(distance: i32, heading: Option<u8>) -> Arc<[IVec3]> {
    let Some(heading) = heading else {
        return render_distance_offsets(distance);
    };
    let key = (distance, heading % HEADINGS);
    if let Some(offsets) = sorted_headings().get(&key) {
        return offsets.clone();
    }
    keep_sorted(key, sort_heading(key))
}

/// Whether the offsets of `heading_offsets(distance, Some(heading))` are sorted, so that asking
/// for them costs nothing. If not, they are sorted on a thread of their own (`spawn_sort`): 24 ms
/// at a render distance of 64, too long for a tick of the server, which keeps the order with no
/// heading until then. Where no thread can be spawned, they are sorted here.
pub fn heading_offsets_ready(distance: i32, heading: u8) -> bool {
    static SORTING: LazyLock<Mutex<HashSet<(i32, u8)>>> = LazyLock::new(Default::default);
    let key = (distance, heading % HEADINGS);
    if sorted_headings().contains_key(&key) {
        return true;
    }
    if !SORTING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(key)
    {
        return false;
    }
    if spawn_sort(key).is_err() {
        keep_sorted(key, sort_heading(key));
        return true;
    }
    false
}

/// Sorts the offsets of the distance and heading `key` (`heading_offsets`) on a thread of its
/// own, and keeps them.
fn spawn_sort(key: (i32, u8)) -> std::io::Result<std::thread::JoinHandle<Arc<[IVec3]>>> {
    std::thread::Builder::new()
        .name("heading-sort".into())
        .spawn(move || keep_sorted(key, sort_heading(key)))
}

/// The offsets of `heading_offsets` sorted so far, by distance and heading.
fn sorted_headings() -> MutexGuard<'static, HashMap<(i32, u8), Arc<[IVec3]>>> {
    static OFFSETS: LazyLock<Mutex<HashMap<(i32, u8), Arc<[IVec3]>>>> =
        LazyLock::new(Default::default);
    OFFSETS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The offsets of the distance and heading `key`, in the order of `heading_offsets`: sorted
/// outside the lock, 283 000 offsets at 64.
fn sort_heading((distance, heading): (i32, u8)) -> Arc<[IVec3]> {
    let mut chunks = render_distance_offsets(distance).to_vec();
    // stable: at equal weight, the order of `render_distance_offsets`, nearest first
    let direction = Some(heading_direction(heading));
    chunks.sort_by_cached_key(|c| heading_key_along(*c, direction));
    chunks.into()
}

/// Keeps `chunks`, the offsets of the distance and heading `key`, unless sorted already: the
/// offsets kept.
fn keep_sorted(key: (i32, u8), chunks: Arc<[IVec3]>) -> Arc<[IVec3]> {
    sorted_headings().entry(key).or_insert(chunks).clone()
}

/// The weight of the offset `c` in the order of `heading_offsets(_, heading)`, which it sorts
/// by, with the unit vector of the heading (`heading_direction`): with none, its square length,
/// the order of `render_distance_offsets`.
pub fn heading_key_along(c: IVec3, direction: Option<bevy::math::Vec2>) -> (bool, u32) {
    let near = c.abs().max_element() <= HEADING_NEAR;
    let Some(direction) = direction.filter(|_| !near) else {
        return (false, c.length_squared() as u32);
    };
    let length = c.as_vec3().length();
    let along = (c.x as f32 * direction.x + c.z as f32 * direction.y) / length;
    (true, (length * (1.0 - HEADING_LEAD * along) * 256.0) as u32)
}

/// `angle` brought within -π..π.
pub fn wrap_angle(angle: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (angle + PI).rem_euclid(TAU) - PI
}

/// The heading (`HEADINGS`) of a move by `moved` along x and z at `speed` blocks a second, given
/// the heading `was` before: none under 8 blocks a second (walking, a sprint on foot: the order
/// matters little), kept down to 6, and past 200, a teleport. A heading is kept until the move
/// turns more than 22.5° + 11.25° away from it, so that a course along the border of two
/// headings does not switch between them (each switch walks the chunks of the reach again).
pub fn heading_of(moved: bevy::math::Vec2, speed: f32, was: Option<u8>) -> Option<u8> {
    let least = if was.is_some() { 6.0 } else { 8.0 };
    if !(least..=200.0).contains(&speed) || moved == bevy::math::Vec2::ZERO {
        return None;
    }
    let step = std::f32::consts::TAU / f32::from(HEADINGS);
    let angle = moved.y.atan2(moved.x).rem_euclid(std::f32::consts::TAU);
    if let Some(was) = was {
        let off = wrap_angle(angle - f32::from(was) * step);
        if off.abs() <= 0.75 * step {
            return Some(was);
        }
    }
    Some(((angle / step).round() as u32 % u32::from(HEADINGS)) as u8)
}

pub const SIX_OFFSETS: [IVec3; 6] = [
    IVec3::new(1, 0, 0),
    IVec3::new(-1, 0, 0),
    IVec3::new(0, 1, 0),
    IVec3::new(0, -1, 0),
    IVec3::new(0, 0, 1),
    IVec3::new(0, 0, -1),
];

/// The `splitmix64` finaliser: a bijective mixing of 64 bits, good enough that consecutive
/// inputs give unrelated outputs.
pub fn splitmix64(value: u64) -> u64 {
    let mut z = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A small generator of random numbers of our own (SplitMix64), its state inside: a seed draws the
/// same numbers whatever the build, on the server and on every client.
#[derive(Clone, Debug, Default)]
pub struct Rolls(pub u64);

impl Rolls {
    pub fn seeded(seed: u64) -> Self {
        Self(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    pub fn bits(&mut self) -> u64 {
        let drawn = splitmix64(self.0);
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        drawn
    }

    /// A number in [0, 1), exact in an `f32`.
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// A number in [-1, 1).
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    /// A number of a normal law, of mean 0 and spread 1.
    pub fn normal(&mut self) -> f32 {
        let a = self.unit().max(1e-7);
        let b = self.unit();
        (-2.0 * a.ln()).sqrt() * (std::f32::consts::TAU * b).cos()
    }

    /// True once in `1 / p`.
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }

    /// A number in [low, high).
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec2;

    #[test]
    fn offsets_sorted_off_the_tick_are_in_the_order_of_a_sort_on_it() {
        // a distance no other test asks for, so that the thread sorts it first
        let distance = 17;
        for heading in [0, 3, 6] {
            // the old way, on the caller's thread
            let mut on_tick = render_distance_offsets(distance).to_vec();
            let direction = Some(heading_direction(heading));
            on_tick.sort_by_key(|c| heading_key_along(*c, direction));
            let off_tick = spawn_sort((distance, heading)).unwrap().join().unwrap();
            assert_eq!(&*off_tick, &on_tick[..]);
            assert!(heading_offsets_ready(distance, heading));
            assert!(Arc::ptr_eq(
                &heading_offsets(distance, Some(heading)),
                &off_tick
            ));
        }
    }

    #[test]
    fn a_heading_orders_the_same_chunks_the_near_ones_first_then_those_ahead() {
        let plain = render_distance_offsets(12);
        // east, +x
        let east = heading_offsets(12, Some(0));
        assert_eq!(heading_offsets(12, None), plain);
        let mut sorted = east.to_vec();
        sorted.sort_by_key(|c| c.to_array());
        let mut all = plain.to_vec();
        all.sort_by_key(|c| c.to_array());
        assert_eq!(sorted, all, "the same chunks");
        // the neighbourhood first, in the plain order
        let near = plain
            .iter()
            .filter(|c| c.abs().max_element() <= HEADING_NEAR)
            .count();
        assert!(east[..near]
            .iter()
            .all(|c| c.abs().max_element() <= HEADING_NEAR));
        assert_eq!(east[0], IVec3::ZERO);
        let at = |chunk: IVec3| east.iter().position(|&c| c == chunk).unwrap();
        // ahead before beside, beside before behind, at the same distance
        assert!(at(IVec3::new(8, 0, 0)) < at(IVec3::new(0, 0, 8)));
        assert!(at(IVec3::new(0, 0, 8)) < at(IVec3::new(-8, 0, 0)));
        // twice as far ahead comes about with beside
        assert!(at(IVec3::new(12, 0, 0)) < at(IVec3::new(0, 0, 7)));
        assert!(at(IVec3::new(-4, 0, 0)) > at(IVec3::new(0, 0, 4)));
    }

    #[test]
    fn a_heading_is_the_rounded_direction_of_a_fast_move_and_holds_across_a_border() {
        assert_eq!(heading_of(Vec2::new(20.0, 0.0), 40.0, None), Some(0));
        assert_eq!(heading_of(Vec2::new(0.0, 20.0), 40.0, None), Some(2));
        assert_eq!(heading_of(Vec2::new(-1.0, -1.0), 40.0, None), Some(5));
        // a walk has none, nor a teleport
        assert_eq!(heading_of(Vec2::new(3.0, 0.0), 5.0, None), None);
        assert_eq!(heading_of(Vec2::new(900.0, 0.0), 1800.0, Some(0)), None);
        // slowing to 7 keeps it, to 5 loses it
        assert_eq!(heading_of(Vec2::new(1.0, 0.0), 7.0, Some(0)), Some(0));
        assert_eq!(heading_of(Vec2::new(1.0, 0.0), 5.0, Some(0)), None);
        // 30° off east is still east once east, 40° is northeast
        let at = |degrees: f32| Vec2::from_angle(degrees.to_radians());
        assert_eq!(heading_of(at(30.0), 40.0, Some(0)), Some(0));
        assert_eq!(heading_of(at(30.0), 40.0, None), Some(1));
        assert_eq!(heading_of(at(40.0), 40.0, Some(0)), Some(1));
        assert_eq!(heading_of(at(-30.0), 40.0, Some(0)), Some(0));
        assert!((heading_direction(2) - Vec2::Y).length() < 1e-6);
    }

    #[test]
    fn splitmix64_matches_the_reference_vector() {
        // first output of the reference splitmix64 generator seeded with 0
        assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF);
    }

    #[test]
    fn block_to_chunk_coord_handles_boundaries() {
        let cases = [
            (-33, -3),
            (-17, -2),
            (-16, -1),
            (-1, -1),
            (0, 0),
            (1, 0),
            (15, 0),
            (16, 1),
            (31, 1),
            (32, 2),
        ];
        for (block, chunk) in cases {
            assert_eq!(block_to_chunk_coord(block), chunk, "block {block}");
        }
    }

    #[test]
    fn to_local_pos_wraps_into_chunk_range() {
        let cases = [(-17, 15), (-16, 0), (-1, 15), (0, 0), (15, 15), (16, 0)];
        for (global, local) in cases {
            assert_eq!(
                to_local_pos(&IVec3::new(global, global, global)),
                IVec3::splat(local),
                "global {global}"
            );
        }
    }

    #[test]
    fn to_global_pos_combines_chunk_and_local() {
        assert_eq!(
            to_global_pos(&IVec3::new(0, 0, 0), &IVec3::new(3, 4, 5)),
            IVec3::new(3, 4, 5)
        );
        assert_eq!(
            to_global_pos(&IVec3::new(1, -1, 2), &IVec3::new(0, 15, 7)),
            IVec3::new(16, -1, 39)
        );
        assert_eq!(
            to_global_pos(&IVec3::new(-2, -1, -1), &IVec3::new(15, 0, 15)),
            IVec3::new(-17, -16, -1)
        );
    }

    #[test]
    fn global_block_to_chunk_pos_per_axis() {
        assert_eq!(
            global_block_to_chunk_pos(&IVec3::new(-17, 0, 16)),
            IVec3::new(-2, 0, 1)
        );
        assert_eq!(
            global_block_to_chunk_pos(&IVec3::new(15, -1, -16)),
            IVec3::new(0, -1, -1)
        );
    }

    #[test]
    fn a_render_distance_reaches_as_far_along_x_and_z_but_at_most_8_along_y() {
        for distance in [1, 3, 8, 12] {
            let offsets = render_distance_offsets(distance);
            let vertical = distance.min(8);
            let side = 2 * distance + 1;
            assert_eq!(offsets.len() as i32, side * side * (2 * vertical + 1));
            assert!(offsets
                .iter()
                .all(|&c| within_render_distance(c, IVec3::ZERO, distance)));
            assert!(offsets.contains(&IVec3::new(distance, vertical, -distance)));
            assert!(!within_render_distance(
                IVec3::new(0, vertical + 1, 0),
                IVec3::ZERO,
                distance
            ));
            assert!(!within_render_distance(
                IVec3::new(distance + 1, 0, 0),
                IVec3::ZERO,
                distance
            ));
            assert!(offsets
                .windows(2)
                .all(|pair| pair[0].length_squared() <= pair[1].length_squared()));
        }
        assert_eq!(render_distance_offsets(2)[0], IVec3::ZERO);
    }

    #[test]
    fn chunk_distance_is_the_largest_gap_along_an_axis() {
        assert_eq!(chunk_distance(IVec3::ZERO, IVec3::ZERO), 0);
        assert_eq!(chunk_distance(IVec3::ZERO, IVec3::new(-3, 0, 0)), 3);
        assert_eq!(chunk_distance(IVec3::ZERO, IVec3::new(0, 2, 0)), 2);
        assert_eq!(chunk_distance(IVec3::new(1, 1, 1), IVec3::new(-1, 3, 0)), 2);
        assert_eq!(
            chunk_distance(IVec3::new(5, -2, 4), IVec3::new(4, -1, 3)),
            1
        );
    }

    #[test]
    fn global_local_round_trip() {
        for x in (-40..=40).step_by(3) {
            for y in (-40..=40).step_by(7) {
                for z in (-40..=40).step_by(5) {
                    let p = IVec3::new(x, y, z);
                    let chunk = global_block_to_chunk_pos(&p);
                    let local = to_local_pos(&p);
                    assert!(
                        local.cmpge(IVec3::ZERO).all()
                            && local.cmplt(IVec3::splat(CHUNK_SIZE)).all()
                    );
                    assert_eq!(to_global_pos(&chunk, &local), p);
                }
            }
        }
    }

    #[test]
    fn world_position_to_chunk_position_positive_and_integer() {
        assert_eq!(
            world_position_to_chunk_position(Vec3::new(0.0, 0.0, 0.0)),
            IVec3::ZERO
        );
        assert_eq!(
            world_position_to_chunk_position(Vec3::new(15.9, 16.0, 31.5)),
            IVec3::new(0, 1, 1)
        );
        assert_eq!(
            world_position_to_chunk_position(Vec3::new(-16.0, -17.0, -1.0)),
            IVec3::new(-1, -2, -1)
        );
    }

    #[test]
    fn world_position_to_chunk_position_negative_fractions() {
        assert_eq!(
            world_position_to_chunk_position(Vec3::new(-0.5, -0.5, -0.5)),
            IVec3::splat(-1)
        );
        assert_eq!(
            world_position_to_chunk_position(Vec3::new(-16.5, -15.5, -0.1)),
            IVec3::new(-2, -1, -1)
        );
    }
}
