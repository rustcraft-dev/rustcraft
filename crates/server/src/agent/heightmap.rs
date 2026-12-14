//! The lie of the land as a picture (`terrain` with `picture`): a map seen from above, a few
//! pixels a column, its colour the height of the ground (low green, high brown and grey, snow on
//! the tops), water in blue, the unloaded in black, with a contour line every few blocks. Drawn by
//! the server from the heights `survey::terrain` reads, as a PNG written here (stored deflate:
//! no dependency for a few kilobytes).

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
    let span = (high - low).max(1) as f32;
    let mut rgb = vec![0u8; width * PIXELS * depth * PIXELS * 3];
    let stride = width * PIXELS * 3;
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
                    let at = (z * PIXELS + py) * stride + (x * PIXELS + px) * 3;
                    rgb[at..at + 3].copy_from_slice(&color);
                }
            }
        }
    }
    png((width * PIXELS) as u32, (depth * PIXELS) as u32, &rgb)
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

/// An RGB picture as a PNG, its rows stored without compression.
pub fn png(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(rgb.len() + height as usize);
    let stride = width as usize * 3;
    for row in rgb.chunks(stride.max(1)).take(height as usize) {
        raw.push(0); // no filter
        raw.extend_from_slice(row);
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &zlib_stored(&raw));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// `data` in a zlib stream of stored deflate blocks.
fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = if data.is_empty() {
        vec![&[]]
    } else {
        data.chunks(0xffff).collect()
    };
    let last = blocks.len() - 1;
    for (index, block) in blocks.into_iter().enumerate() {
        out.push(u8::from(index == last));
        let len = block.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in data {
        a = (a + u32::from(*byte)) % 65521;
        b = (b + a) % 65521;
    }
    out.extend_from_slice(&((b << 16) | a).to_be_bytes());
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in data {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug caught: a map no reader opens (a wrong checksum, a wrong length). The checksums
    /// are those of the standards, and the PNG of a map is read back, chunk by chunk, its
    /// checksums right, to the rows of a picture of its size.
    #[test]
    fn the_map_is_a_png_that_reads_back_to_its_size() {
        // the check values of CRC-32 and of the zlib checksum
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        let rows: Vec<Vec<Option<Column>>> = (0..7)
            .map(|z| {
                (0..11)
                    .map(|x| {
                        (x != 3).then_some(Column {
                            height: 60 + x + z,
                            water: z == 0,
                        })
                    })
                    .collect()
            })
            .collect();
        let png = picture(&rows);
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        let mut at = 8;
        let mut header = None;
        let mut data = Vec::new();
        while at < png.len() {
            let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
            let body = &png[at + 4..at + 8 + len];
            let crc = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().unwrap());
            assert_eq!(crc32(body), crc, "the checksum of a chunk");
            match &body[..4] {
                b"IHDR" => header = Some(body[4..].to_vec()),
                b"IDAT" => data.extend_from_slice(&body[4..]),
                _ => {}
            }
            at += 12 + len;
        }
        let header = header.expect("a header");
        let width = u32::from_be_bytes(header[0..4].try_into().unwrap()) as usize;
        let height = u32::from_be_bytes(header[4..8].try_into().unwrap()) as usize;
        assert_eq!((width, height), (11 * PIXELS, 7 * PIXELS));
        // the stored blocks, read back
        let mut raw = Vec::new();
        let mut at = 2;
        loop {
            let last = data[at] & 1 == 1;
            let len = u16::from_le_bytes([data[at + 1], data[at + 2]]) as usize;
            let nlen = u16::from_le_bytes([data[at + 3], data[at + 4]]);
            assert_eq!(nlen, !(len as u16));
            raw.extend_from_slice(&data[at + 5..at + 5 + len]);
            at += 5 + len;
            if last {
                break;
            }
        }
        assert_eq!(
            raw.len(),
            height * (1 + width * 3),
            "a filter byte and the pixels a row"
        );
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
