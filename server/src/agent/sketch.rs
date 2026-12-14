//! Pictures of the world drawn by the server alone, without a game to draw them: each block the
//! mean colour of its texture (the first face of its look, tinted as the world tints it), its
//! faces shaded by their side, the far ones in the haze. Coarse beside the game's pictures, but
//! enough to see a building's shape, its materials and where it stands.
//!
//! The bench of `/claude` (`super::bench`) runs the server with no game: it answers the `look`
//! of its threads with them (`perspective`), and shows its judge the work from three sides
//! (`views`).

use std::collections::HashMap;
use std::path::Path;

use bevy::math::{IVec3, Vec3};
use shared::content::Tint;
use shared::world::{BlockId, BlockTransparency, ChunkMap};

/// The sky, and the haze far away.
const SKY: [f32; 3] = [0.62, 0.76, 0.92];
/// How far a ray goes, in blocks.
const REACH: f32 = 160.0;
/// The colour of a block whose texture could not be read: from its name, so that two blocks
/// are told apart.
fn unknown(block: BlockId) -> [f32; 3] {
    let hash = block
        .name()
        .unwrap_or_default()
        .bytes()
        .fold(2166136261u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(16777619)
        });
    let channel = |shift: u32| 0.35 + ((hash >> shift) & 0xff) as f32 / 255.0 * 0.4;
    [channel(0), channel(8), channel(16)]
}

/// The colour of each block, in linear space.
#[derive(Default, Clone)]
pub struct Palette {
    colors: HashMap<BlockId, [f32; 3]>,
}

impl Palette {
    /// The colours of the blocks, from their textures in `assets` (the assets folder of the game):
    /// the blocks whose texture is not there get one from their name.
    pub fn load(assets: &Path) -> Self {
        let folder = assets.join("graphics/base_textures/blocks");
        let mut means: HashMap<String, Option<[f32; 3]>> = HashMap::new();
        let colors = BlockId::all()
            .map(|block| {
                let look = block.look();
                let texture = &look.faces[0];
                let mean = *means
                    .entry(texture.clone())
                    .or_insert_with(|| mean_color(&folder.join(format!("{texture}.png"))));
                let tint = match look.tint {
                    Tint::None => [1.0; 3],
                    Tint::Grass | Tint::Green => [0.45, 0.75, 0.3],
                    Tint::Foliage => [0.35, 0.65, 0.25],
                    Tint::Water => [0.25, 0.45, 0.9],
                };
                let color = mean.unwrap_or_else(|| unknown(block));
                (block, [0, 1, 2].map(|i| color[i] * tint[i]))
            })
            .collect();
        Self { colors }
    }

    fn of(&self, block: BlockId) -> [f32; 3] {
        self.colors
            .get(&block)
            .copied()
            .unwrap_or_else(|| unknown(block))
    }
}

/// The mean colour of the pixels of the PNG `file` that are not seen through, in linear space.
fn mean_color(file: &Path) -> Option<[f32; 3]> {
    let image = image::open(file).ok()?.to_rgba8();
    let to_linear = |byte: u8| (f32::from(byte) / 255.0).powf(2.2);
    let (mut sum, mut count) = ([0.0f32; 3], 0u32);
    for pixel in image.pixels() {
        if pixel[3] < 128 {
            continue;
        }
        for i in 0..3 {
            sum[i] += to_linear(pixel[i]);
        }
        count += 1;
    }
    (count > 0).then(|| sum.map(|channel| channel / count as f32))
}

/// A picture: its size, and its pixels in sRGB, 3 bytes each, row by row from the top.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

impl Picture {
    /// As a JPEG.
    pub fn jpeg(&self) -> Vec<u8> {
        let mut jpeg = Vec::new();
        let encoder = jpeg_encoder::Encoder::new(&mut jpeg, 85);
        let encoded = encoder.encode(
            &self.rgb,
            self.width as u16,
            self.height as u16,
            jpeg_encoder::ColorType::Rgb,
        );
        match encoded {
            Ok(()) => jpeg,
            Err(_) => Vec::new(),
        }
    }
}

/// What a ray met: the colour it brings back.
fn trace(chunks: &ChunkMap, palette: &Palette, from: Vec3, way: Vec3) -> [f32; 3] {
    let way = way.normalize_or_zero();
    if way == Vec3::ZERO {
        return SKY;
    }
    let mut cell = from.floor().as_ivec3();
    let step = way.signum().as_ivec3();
    let next = |at: f32, way: f32| {
        if way > 0.0 {
            at.floor() + 1.0 - at
        } else {
            at - at.floor()
        }
    };
    let mut to_next = Vec3::new(
        next(from.x, way.x) / way.x.abs(),
        next(from.y, way.y) / way.y.abs(),
        next(from.z, way.z) / way.z.abs(),
    );
    let delta = Vec3::ONE / way.abs();
    // what is seen through: the share of the light left, and the colour gathered
    let (mut left, mut gathered) = (1.0f32, [0.0f32; 3]);
    let mut travelled = 0.0;
    // the side of the face crossed last: 0 x, 1 y, 2 z
    let mut side = 1;
    while travelled < REACH && left > 0.05 {
        if let Some(block) = chunks.get_block(cell).map(|block| block.id) {
            let shade = match side {
                1 if step.y < 0 => 1.0,
                1 => 0.5,
                0 => 0.82,
                _ => 0.68,
            };
            let haze = (travelled / REACH).powf(1.5);
            let color = palette.of(block).map(|channel| channel * shade);
            let color = [0, 1, 2].map(|i| color[i] * (1.0 - haze) + SKY[i] * haze);
            let opacity = match block.get_visibility() {
                BlockTransparency::Solid => 1.0,
                // clear water: what stands in it or under it shows
                BlockTransparency::Liquid => 0.08,
                BlockTransparency::Transparent => 0.85,
                BlockTransparency::Decoration => 0.6,
            };
            for i in 0..3 {
                gathered[i] += color[i] * opacity * left;
            }
            left *= 1.0 - opacity;
        } else if (cell.y as f32) > from.y.max(0.0) + 200.0 && way.y >= 0.0 {
            // nothing higher
            break;
        }
        if to_next.x < to_next.y && to_next.x < to_next.z {
            travelled = to_next.x;
            to_next.x += delta.x;
            cell.x += step.x;
            side = 0;
        } else if to_next.y < to_next.z {
            travelled = to_next.y;
            to_next.y += delta.y;
            cell.y += step.y;
            side = 1;
        } else {
            travelled = to_next.z;
            to_next.z += delta.z;
            cell.z += step.z;
            side = 2;
        }
    }
    [0, 1, 2].map(|i| gathered[i] + SKY[i] * left)
}

fn srgb(linear: [f32; 3]) -> [u8; 3] {
    linear.map(|channel| (channel.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8)
}

/// The world seen from `from` toward `at`, `fov` degrees wide, as a camera sees it.
pub fn perspective(
    chunks: &ChunkMap,
    palette: &Palette,
    (from, at): (Vec3, Vec3),
    (width, height): (u32, u32),
    fov: f32,
) -> Picture {
    let forward = (at - from).normalize_or(Vec3::NEG_Z);
    let right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(forward);
    let half = (fov.to_radians() / 2.0).tan();
    let aspect = height as f32 / width as f32;
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for row in 0..height {
        let v = (1.0 - (row as f32 + 0.5) / height as f32 * 2.0) * half * aspect;
        for column in 0..width {
            let u = ((column as f32 + 0.5) / width as f32 * 2.0 - 1.0) * half;
            let way = forward + right * u + up * v;
            rgb.extend(srgb(trace(chunks, palette, from, way)));
        }
    }
    Picture { width, height, rgb }
}

/// The box `min`..`max` seen from above, a pixel per column (scaled up to at least 256 pixels a
/// side), each the colour of its top block, lighter the higher it stands.
pub fn top_view(chunks: &ChunkMap, palette: &Palette, (min, max): (IVec3, IVec3)) -> Picture {
    let size = (max - min).abs() + IVec3::ONE;
    let scale = (256 / size.x.max(size.z)).clamp(1, 16) as u32;
    let (width, height) = (size.x as u32 * scale, size.z as u32 * scale);
    let (low, high) = (min.y.min(max.y), min.y.max(max.y));
    let mut rgb = vec![0; (width * height * 3) as usize];
    for z in 0..size.z {
        for x in 0..size.x {
            let column = IVec3::new(min.x.min(max.x) + x, 0, min.z.min(max.z) + z);
            // seen through the water, tinted by it
            let mut water = None;
            let top = (low - 8..=high + 8).rev().find_map(|y| {
                let block = chunks.get_block(column.with_y(y))?.id;
                if block.get_visibility() == BlockTransparency::Liquid {
                    water.get_or_insert(block);
                    return None;
                }
                Some((y, block))
            });
            let mut color = match top {
                Some((y, block)) => {
                    let lift = (y - low + 8) as f32 / (high - low + 16).max(1) as f32;
                    palette.of(block).map(|c| c * (0.55 + 0.6 * lift))
                }
                None => SKY,
            };
            if let Some(water) = water {
                let tint = palette.of(water);
                color = [0, 1, 2].map(|i| color[i] * 0.7 + tint[i] * 0.3);
            }
            let color = srgb(color);
            for dz in 0..scale {
                for dx in 0..scale {
                    let (px, pz) = (x as u32 * scale + dx, z as u32 * scale + dz);
                    let at = ((pz * width + px) * 3) as usize;
                    rgb[at..at + 3].copy_from_slice(&color);
                }
            }
        }
    }
    Picture { width, height, rgb }
}

/// The box `min`..`max` from three sides: from above, then from two opposite corners up high,
/// each named.
pub fn views(
    chunks: &ChunkMap,
    palette: &Palette,
    (min, max): (IVec3, IVec3),
) -> Vec<(&'static str, Picture)> {
    let (low, high) = (min.min(max).as_vec3(), max.max(min).as_vec3() + Vec3::ONE);
    let middle = (low + high) / 2.0;
    let reach = (high - low).length().max(8.0);
    let mut views = vec![("top", top_view(chunks, palette, (min, max)))];
    for (name, corner) in [
        ("south-east", Vec3::new(1.0, 0.8, 1.0)),
        ("north-west", Vec3::new(-1.0, 0.8, -1.0)),
    ] {
        let from = middle + corner.normalize() * reach * 1.1;
        let picture = perspective(chunks, palette, (from, middle), (512, 320), 60.0);
        views.push((name, picture));
    }
    views
}

#[cfg(test)]
mod tests {
    use shared::world::{BlockData, BlockDirection};

    use super::*;

    fn floor_and_tower() -> ChunkMap {
        let mut chunks =
            ChunkMap::with_loaded_region(IVec3::new(-16, -4, -16), IVec3::new(15, 15, 15));
        chunks.fill_box(
            IVec3::new(-16, -4, -16),
            IVec3::new(15, 0, 15),
            BlockId::Stone,
        );
        let glass = BlockId::from_name("glass").unwrap();
        chunks.fill_box(IVec3::new(2, 1, 2), IVec3::new(4, 8, 4), glass);
        chunks
    }

    fn pixel(picture: &Picture, x: u32, y: u32) -> [u8; 3] {
        let at = ((y * picture.width + x) * 3) as usize;
        [picture.rgb[at], picture.rgb[at + 1], picture.rgb[at + 2]]
    }

    /// The bug caught: a ray went through the ground, or the sky drew where the ground is.
    #[test]
    fn a_camera_looking_down_sees_the_ground_and_looking_up_the_sky() {
        let chunks = floor_and_tower();
        let palette = Palette::default();
        let down = perspective(
            &chunks,
            &palette,
            (Vec3::new(-8.0, 6.0, -8.0), Vec3::new(-8.0, 0.0, -7.0)),
            (16, 16),
            40.0,
        );
        let up = perspective(
            &chunks,
            &palette,
            (Vec3::new(-8.0, 6.0, -8.0), Vec3::new(-8.0, 30.0, -7.0)),
            (16, 16),
            40.0,
        );
        assert_eq!(pixel(&up, 8, 8), srgb(SKY));
        assert_ne!(pixel(&down, 8, 8), srgb(SKY));
    }

    /// The bug caught: the top view lost what stands on the ground.
    #[test]
    fn the_top_view_tells_a_tower_from_the_floor_around_it() {
        let chunks = floor_and_tower();
        let picture = top_view(
            &chunks,
            &Palette::default(),
            (IVec3::new(0, 0, 0), IVec3::new(7, 8, 7)),
        );
        let scale = picture.width / 8;
        let tower = pixel(&picture, 3 * scale, 3 * scale);
        let floor = pixel(&picture, 6 * scale, 6 * scale);
        assert_ne!(tower, floor);
        assert!(!picture.jpeg().is_empty());
    }

    /// The bug caught: deep water hid what was built in it, and the judge saw only water.
    #[test]
    fn what_stands_under_water_shows_through_it() {
        let mut chunks = floor_and_tower();
        let water = BlockId::from_name("water").unwrap();
        for y in 1..=12 {
            for z in -16..=15 {
                for x in -16..=15 {
                    let at = IVec3::new(x, y, z);
                    if chunks.get_block(at).is_none() {
                        chunks.set_block(at, BlockData::new(water, BlockDirection::Front));
                    }
                }
            }
        }
        let palette = Palette::default();
        let area = (IVec3::new(0, 0, 0), IVec3::new(7, 8, 7));
        let picture = top_view(&chunks, &palette, area);
        let scale = picture.width / 8;
        let tower = pixel(&picture, 3 * scale, 3 * scale);
        let floor = pixel(&picture, 6 * scale, 6 * scale);
        assert_ne!(
            tower, floor,
            "the top view sees the tower through the water"
        );
        // from the side, through ten blocks of water
        let side = |chunks: &ChunkMap| {
            let eyes = (Vec3::new(3.5, 5.0, -8.0), Vec3::new(3.5, 5.0, 3.0));
            perspective(chunks, &palette, eyes, (16, 16), 30.0)
        };
        let mut empty = chunks.clone();
        let glass = BlockId::from_name("glass").unwrap();
        for y in 1..=8 {
            for z in 2..=4 {
                for x in 2..=4 {
                    let at = IVec3::new(x, y, z);
                    if empty.get_block(at).map(|block| block.id) == Some(glass) {
                        empty.set_block(at, BlockData::new(water, BlockDirection::Front));
                    }
                }
            }
        }
        assert_ne!(pixel(&side(&chunks), 8, 8), pixel(&side(&empty), 8, 8));
    }
}
