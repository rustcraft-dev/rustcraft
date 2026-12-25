//! The films a shot is developed on (`shared::world::photos::Film`): each turns the colours of
//! the screen into those of its print, then darkens its corners and adds its grain. They work on
//! the sRGB values as they are, as a print is looked at, not on the light of the scene.

use image::RgbaImage;
use shared::world::photos::Film;

/// `picture` at `width` by `height`: each pixel the mean of the part of it that it covers, so that a
/// large shot shrinks without shimmering.
pub fn resized(picture: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    let (from_width, from_height) = picture.dimensions();
    let across = resample_rows(picture, from_width, from_height, width);
    let pixels = resample_columns(&across, width, from_height, height);
    RgbaImage::from_raw(width, height, pixels).expect("four bytes a pixel")
}

/// The weights of the source cells `[start, end)` over the cell `index` of `to` cells laid on
/// `from`: how much of each it covers.
fn coverage(index: u32, from: u32, to: u32) -> impl Iterator<Item = (u32, f32)> {
    let scale = from as f32 / to as f32;
    let (start, end) = (index as f32 * scale, (index + 1) as f32 * scale);
    let first = start.floor() as u32;
    let last = (end.ceil() as u32).min(from).max(first + 1);
    (first..last).map(move |cell| {
        let (a, b) = (cell as f32, cell as f32 + 1.0);
        let covered = (end.min(b) - start.max(a)).max(0.0);
        (cell.min(from - 1), covered)
    })
}

fn resample_rows(pixels: &[u8], width: u32, height: u32, to: u32) -> Vec<f32> {
    let mut out = vec![0.0; (to * height * 4) as usize];
    for x in 0..to {
        let weights: Vec<(u32, f32)> = coverage(x, width, to).collect();
        let total: f32 = weights.iter().map(|(_, w)| w).sum::<f32>().max(1e-6);
        for y in 0..height {
            let mut sum = [0.0f32; 4];
            for &(cell, weight) in &weights {
                let at = ((y * width + cell) * 4) as usize;
                for (channel, value) in sum.iter_mut().enumerate() {
                    *value += f32::from(pixels[at + channel]) * weight;
                }
            }
            let at = ((y * to + x) * 4) as usize;
            for (channel, value) in sum.iter().enumerate() {
                out[at + channel] = value / total;
            }
        }
    }
    out
}

fn resample_columns(pixels: &[f32], width: u32, height: u32, to: u32) -> Vec<u8> {
    let mut out = vec![0u8; (width * to * 4) as usize];
    for y in 0..to {
        let weights: Vec<(u32, f32)> = coverage(y, height, to).collect();
        let total: f32 = weights.iter().map(|(_, w)| w).sum::<f32>().max(1e-6);
        for x in 0..width {
            let mut sum = [0.0f32; 4];
            for &(cell, weight) in &weights {
                let at = ((cell * width + x) * 4) as usize;
                for (channel, value) in sum.iter_mut().enumerate() {
                    *value += pixels[at + channel] * weight;
                }
            }
            let at = ((y * width + x) * 4) as usize;
            for (channel, value) in sum.iter().enumerate() {
                out[at + channel] = (value / total).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// An S-curve around the middle grey: `amount` 0 leaves `x`, 1 is a full smoothstep.
fn contrast(x: f32, amount: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let s = x * x * (3.0 - 2.0 * x);
    x + (s - x) * amount
}

fn luma([r, g, b]: [f32; 3]) -> f32 {
    r * 0.2126 + g * 0.7152 + b * 0.0722
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// What `film` makes of the colour `rgb`, before its corners and its grain.
pub fn tone(film: Film, rgb: [f32; 3]) -> [f32; 3] {
    match film {
        Film::Colour => {
            let [r, g, b] = rgb.map(|c| contrast(c, 0.25));
            [r * 1.03, g, b * 0.96]
        }
        Film::Vivid => {
            let l = luma(rgb);
            let saturated = mix([l; 3], rgb, 1.38).map(|c| contrast(c, 0.45));
            // warm lights, cool shadows
            let shift = l - 0.5;
            [
                saturated[0] + shift * 0.06,
                saturated[1] + shift * 0.01,
                saturated[2] - shift * 0.07,
            ]
        }
        Film::Silver => {
            // through a red filter: the skies darken, the leaves keep their light
            let [r, g, b] = rgb;
            let grey = contrast((r * 0.55 + g * 0.38 + b * 0.07) * 1.04, 0.75);
            [grey; 3]
        }
        Film::Sepia => mix(
            [0.16, 0.09, 0.05],
            [1.0, 0.94, 0.80],
            contrast(luma(rgb), 0.4),
        ),
        Film::Cyanotype => mix(
            [0.02, 0.11, 0.30],
            [0.90, 0.95, 0.97],
            contrast(luma(rgb), 0.55),
        ),
        Film::Infrared => {
            // as a false-colour film: the green of the leaves turns red, the red green
            let [r, g, b] = rgb;
            [g * 1.08, r * 0.85, b * 1.05].map(|c| contrast(c, 0.35))
        }
    }
}

/// How much grain `film` has, and how dark its corners go.
fn grain_and_vignette(film: Film) -> (f32, f32) {
    match film {
        Film::Colour => (0.03, 0.25),
        Film::Vivid => (0.035, 0.35),
        Film::Silver => (0.07, 0.45),
        Film::Sepia => (0.05, 0.5),
        Film::Cyanotype => (0.04, 0.4),
        Film::Infrared => (0.04, 0.3),
    }
}

/// A grain of noise between -0.5 and 0.5 for the pixel `(x, y)`: the same at each develop, so
/// that a print and its negative match.
fn noise(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0xFFFF) as f32 / 65535.0 - 0.5
}

/// Develops `picture` on `film`, in place.
pub fn develop(picture: &mut RgbaImage, film: Film) {
    let (grain, vignette) = grain_and_vignette(film);
    let (width, height) = picture.dimensions();
    // The grain is as coarse on every size of picture: about that of a print
    let grain_scale = (width as f32 / shared::world::photos::PRINT_WIDTH as f32).max(1.0);
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        let rgb = [pixel[0], pixel[1], pixel[2]].map(|c| f32::from(c) / 255.0);
        let toned = tone(film, rgb);
        let dx = (x as f32 + 0.5) / width as f32 * 2.0 - 1.0;
        let dy = (y as f32 + 0.5) / height as f32 * 2.0 - 1.0;
        let r2 = dx * dx * 0.8 + dy * dy;
        let dim = 1.0 - vignette * (r2 - 0.25).max(0.0) / 1.55;
        let speck = noise(
            (x as f32 / grain_scale) as u32,
            (y as f32 / grain_scale) as u32,
        ) * grain;
        for (channel, value) in toned.iter().enumerate() {
            pixel[channel] = ((value * dim + speck).clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        pixel[3] = 255;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn flat(width: u32, height: u32, [r, g, b]: [u8; 3]) -> RgbaImage {
        RgbaImage::from_pixel(width, height, Rgba([r, g, b, 255]))
    }

    #[test]
    fn the_black_and_white_films_lose_every_colour_and_the_others_keep_some() {
        let leaf = [0.25, 0.6, 0.2];
        for film in Film::ALL {
            let [r, g, b] = tone(film, leaf);
            let spread = r.max(g).max(b) - r.min(g).min(b);
            match film {
                Film::Silver => assert!(spread < 1e-6, "{film:?}"),
                _ => assert!(spread > 0.02, "{film:?}"),
            }
        }
    }

    #[test]
    fn the_infrared_film_turns_the_leaves_red_and_the_cyanotype_turns_all_blue() {
        let [r, g, _] = tone(Film::Infrared, [0.2, 0.7, 0.2]);
        assert!(r > g, "a green leaf comes out red");
        for grey in [0.1, 0.5, 0.9] {
            let [r, _, b] = tone(Film::Cyanotype, [grey; 3]);
            assert!(b > r, "a cyanotype is blue at {grey}");
        }
    }

    #[test]
    fn a_red_filter_darkens_a_blue_sky_more_than_the_eye_sees_it() {
        let sky = [0.45, 0.65, 0.95];
        let silver = tone(Film::Silver, sky)[0];
        let eye = contrast(luma(sky) * 1.04, 0.75);
        assert!(silver < eye);
    }

    #[test]
    fn the_corners_of_a_print_are_darker_than_its_middle() {
        for film in Film::ALL {
            let mut picture = flat(60, 40, [200, 200, 200]);
            develop(&mut picture, film);
            let mean = |x0: u32, y0: u32| {
                let mut sum = 0u32;
                for y in y0..y0 + 4 {
                    for x in x0..x0 + 4 {
                        sum += picture.get_pixel(x, y).0[..3]
                            .iter()
                            .map(|&c| u32::from(c))
                            .sum::<u32>();
                    }
                }
                sum
            };
            assert!(mean(0, 0) < mean(28, 18), "{film:?}");
            assert!(picture.pixels().all(|p| p[3] == 255));
        }
    }

    #[test]
    fn a_picture_shrinks_to_the_mean_of_what_each_pixel_covers() {
        // two columns, black then white, shrunk to one pixel: grey
        let mut picture = flat(4, 2, [0, 0, 0]);
        for y in 0..2 {
            for x in 2..4 {
                picture.put_pixel(x, y, Rgba([255; 4]));
            }
        }
        let shrunk = resized(&picture, 1, 1);
        assert!((i32::from(shrunk.get_pixel(0, 0)[0]) - 128).abs() <= 1);
        // a size that does not divide keeps a flat picture flat, and grows as well
        for (width, height) in [(3, 2), (7, 5), (9, 9)] {
            let resized = resized(&flat(8, 6, [10, 120, 230]), width, height);
            assert_eq!(resized.dimensions(), (width, height));
            assert!(resized.pixels().all(|p| p.0 == [10, 120, 230, 255]));
        }
    }
}
