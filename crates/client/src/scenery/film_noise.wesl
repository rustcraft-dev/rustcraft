// The styles of the films and the noise they are made of, for the film of a portal (`film.wesl`)
// and its veil seen from inside (`veil.wesl`). Keep the styles in sync with `FilmStyle`.

const EMBER: u32 = 0u;
const FROST: u32 = 1u;
const AURORA: u32 = 2u;
const VERDANT: u32 = 3u;
const PRISM: u32 = 4u;
const ABYSS: u32 = 5u;
const STORM: u32 = 6u;
const GOLD: u32 = 7u;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2(1.0, 0.0));
    let c = hash21(i + vec2(0.0, 1.0));
    let d = hash21(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// From 0 to about 1.
fn fbm(p: vec2<f32>, octaves: i32) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var q = p;
    for (var i = 0; i < octaves; i++) {
        sum += amp * noise(q);
        q = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * q + vec2(1.7, 9.2);
        amp *= 0.5;
    }
    return sum / (1.0 - pow(0.5, f32(octaves)));
}

fn spectrum(x: f32) -> vec3<f32> {
    return clamp(abs(fract(x + vec3(0.0, 0.6667, 0.3333)) * 6.0 - 3.0) - 1.0, vec3(0.0), vec3(1.0));
}
