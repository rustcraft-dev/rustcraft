//! The lie of the land as a picture (`terrain` with `picture`): a map seen from above, a few
//! pixels a column, its colour the height of the ground (low green, high brown and grey, snow on
//! the tops), water in blue, the unloaded in black, with a contour line every few blocks. Drawn by
//! the server from the heights `survey::terrain` reads.

use image::{ImageFormat, RgbImage};

/// The pixels a column takes on each side.
pub const PIXELS: usize = 4;
/// The blocks between two contour lines.
const CONTOUR: i32 = 4;

/// A column of the map: the height of its ground, and whether water lies on it; none unloaded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Column {
    pub height: i32,
    pub water: bool,
}

/// The map of `rows` (a row for each z from the north, each from the west) as a PNG.
pub fn picture(rows: &[Vec<Option<Column>>]) -> Vec<u8> {
    let depth = rows.len();
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let heights = rows.iter().flatten().flatten().map(|column| column.height);
    let (low, high) = heights.fold((i32::MAX, i32::MIN), |(low, high), height| {
        (low.min(height), high.max(height))
    });
    let span = high.saturating_sub(low).max(1) as f32;
    let mut picture = RgbImage::new((width * PIXELS) as u32, (depth * PIXELS) as u32);
    for (z, row) in rows.iter().enumerate() {
        for (x, column) in row.iter().enumerate() {
            let Some(column) = column else { continue };
            let base = shade(column, (column.height - low) as f32 / span);
            // a contour where the height crosses a step from its east or south neighbour
            let next = |dx: usize, dz: usize| {
                rows.get(z + dz)
                    .and_then(|row| row.get(x + dx).copied().flatten())
                    .map(|other| other.height)
            };
            let step = column.height.div_euclid(CONTOUR);
            let contour_east = next(1, 0).is_some_and(|h| h.div_euclid(CONTOUR) != step);
            let contour_south = next(0, 1).is_some_and(|h| h.div_euclid(CONTOUR) != step);
            for py in 0..PIXELS {
                for px in 0..PIXELS {
                    let line =
                        (contour_east && px == PIXELS - 1) || (contour_south && py == PIXELS - 1);
                    let color = if line {
                        base.map(|c| (c as f32 * 0.6) as u8)
                    } else {
                        base
                    };
                    let (x, y) = (x * PIXELS + px, z * PIXELS + py);
                    picture.put_pixel(x as u32, y as u32, color.into());
                }
            }
        }
    }
    let mut png = std::io::Cursor::new(Vec::new());
    picture
        .write_to(&mut png, ImageFormat::Png)
        .expect("a picture is written in memory");
    png.into_inner()
}

/// The columns of an answer of `survey::terrain`: its `ground` heights, and water where the
/// block of its `surface` (by its `legend`) is a liquid.
pub fn columns_of(terrain: &serde_json::Value) -> Option<Vec<Vec<Option<Column>>>> {
    use shared::world::{BlockId, BlockTransparency};
    let ground = terrain.get("ground")?.as_array()?;
    let surface = terrain.get("surface").and_then(|rows| rows.as_array());
    let legend = terrain.get("legend").and_then(|legend| legend.as_object());
    let liquid = |letter: char| {
        legend
            .and_then(|legend| legend.get(&letter.to_string()))
            .and_then(|name| name.as_str())
            .and_then(|name| shared::content::content().block_named(name))
            .is_some_and(|block: BlockId| block.get_visibility() == BlockTransparency::Liquid)
    };
    Some(
        ground
            .iter()
            .enumerate()
            .map(|(z, row)| {
                let letters: Vec<char> = surface
                    .and_then(|rows| rows.get(z))
                    .and_then(|row| row.as_str())
                    .map(|row| row.chars().collect())
                    .unwrap_or_default();
                row.as_array()
                    .map(|row| {
                        row.iter()
                            .enumerate()
                            .map(|(x, height)| {
                                Some(Column {
                                    height: height.as_i64()? as i32,
                                    water: letters.get(x).is_some_and(|letter| liquid(*letter)),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            })
            .collect(),
    )
}

/// The colour of a column at `t` of the way from the lowest to the highest ground.
fn shade(column: &Column, t: f32) -> [u8; 3] {
    if column.water {
        let deep = 1.0 - t * 0.5;
        return [
            (40.0 * deep) as u8,
            (90.0 * deep) as u8,
            (200.0 * deep) as u8,
        ];
    }
    let stops: [(f32, [f32; 3]); 5] = [
        (0.0, [60.0, 140.0, 60.0]),
        (0.4, [140.0, 170.0, 80.0]),
        (0.7, [150.0, 115.0, 70.0]),
        (0.9, [130.0, 130.0, 130.0]),
        (1.0, [245.0, 245.0, 245.0]),
    ];
    let t = t.clamp(0.0, 1.0);
    for pair in stops.windows(2) {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        if t <= b {
            let k = (t - a) / (b - a).max(f32::EPSILON);
            return [0, 1, 2].map(|i| (from[i] + (to[i] - from[i]) * k) as u8);
        }
    }
    [245, 245, 245]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a map no reader opens, or drawn askew. The PNG of a map is read back to a
    /// picture of its size, each column at its place in its colour.
    #[test]
    fn the_map_is_a_png_that_reads_back_to_its_columns() {
        // on one step of the contours, no line drawn
        let column = |x: usize, z: usize| {
            (x != 3).then_some(Column {
                height: CONTOUR,
                water: z == 0,
            })
        };
        let rows: Vec<Vec<Option<Column>>> = (0..7)
            .map(|z| (0..11).map(|x| column(x, z)).collect())
            .collect();
        let picture = image::load_from_memory(&picture(&rows)).unwrap().to_rgb8();
        let size = (11 * PIXELS as u32, 7 * PIXELS as u32);
        assert_eq!(picture.dimensions(), size);
        for (x, y, pixel) in picture.enumerate_pixels() {
            let column = column(x as usize / PIXELS, y as usize / PIXELS);
            let color = column.map_or([0; 3], |column| shade(&column, 0.0));
            assert_eq!(pixel.0, color, "({x}, {y})");
        }
    }

    /// The bug caught: the heights of a map where nothing is loaded overflowed.
    #[test]
    fn a_map_with_nothing_loaded_is_drawn_black() {
        let picture = image::load_from_memory(&picture(&[vec![None]])).unwrap();
        assert!(picture.to_rgb8().pixels().all(|pixel| pixel.0 == [0; 3]));
    }

    /// Higher ground is drawn apart from lower ground: the map shows the heights.
    #[test]
    fn higher_ground_is_drawn_in_another_colour_than_lower_ground() {
        let low = shade(
            &Column {
                height: 0,
                water: false,
            },
            0.0,
        );
        let high = shade(
            &Column {
                height: 0,
                water: false,
            },
            1.0,
        );
        let water = shade(
            &Column {
                height: 0,
                water: true,
            },
            0.0,
        );
        assert_ne!(low, high);
        assert_ne!(low, water);
    }
}
