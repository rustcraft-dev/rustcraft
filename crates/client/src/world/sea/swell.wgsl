// The swell of the sea, `shared::sea` mirrored: Gerstner waves of a few directions and lengths,
// higher the more the wind blows and lower over shallow water, a function of the place at rest,
// of the server's clock and of the wind. The constants are those of `shared::sea`, held to them
// by a test (`world::sea::tests`).

#define_import_path rustcraft::swell

// `LOOP_SECS`, `CALM_AMPLITUDE`, `STORM_AMPLITUDE`, `STEEPNESS`
const SWELL_LOOP: f32 = 600.0;
const SWELL_CALM: f32 = 0.15;
const SWELL_STORM: f32 = 1.5;
const SWELL_STEEPNESS: f32 = 0.9;
// `SHOAL_LEAST`, `SHOAL_FROM`, `SHOAL_FULL`
const SHOAL_LEAST: f32 = 0.1;
const SHOAL_FROM: f32 = 1.0;
const SHOAL_FULL: f32 = 10.0;
// `WAVES`: the way each runs (x, z), its wavelength in blocks and its cycles in the loop; then its
// share of the amplitude and its phase at the origin
const SWELL_WAVE_0: vec4<f32> = vec4<f32>(0.980581, 0.196116, 34.0, 100.0);
const SWELL_WAVE_1: vec4<f32> = vec4<f32>(0.8, -0.6, 23.0, 120.0);
const SWELL_WAVE_2: vec4<f32> = vec4<f32>(0.6, 0.8, 15.0, 150.0);
const SWELL_WAVE_3: vec4<f32> = vec4<f32>(0.96, -0.28, 9.5, 188.0);
const SWELL_SHARE_0: vec2<f32> = vec2<f32>(0.4, 0.0);
const SWELL_SHARE_1: vec2<f32> = vec2<f32>(0.28, 1.7);
const SWELL_SHARE_2: vec2<f32> = vec2<f32>(0.2, 4.1);
const SWELL_SHARE_3: vec2<f32> = vec2<f32>(0.12, 2.9);

const TAU: f32 = 6.2831853;

fn swell_waves() -> array<vec4<f32>, 4> {
    return array(SWELL_WAVE_0, SWELL_WAVE_1, SWELL_WAVE_2, SWELL_WAVE_3);
}

fn swell_shares() -> array<vec2<f32>, 4> {
    return array(SWELL_SHARE_0, SWELL_SHARE_1, SWELL_SHARE_2, SWELL_SHARE_3);
}

// `shared::sea::amplitude`: the amplitude of the whole swell under the wind `wind`, from 0 to 1.
fn swell_amplitude(wind: f32) -> f32 {
    let w = clamp(wind, 0.0, 1.0);
    return SWELL_CALM + (SWELL_STORM - SWELL_CALM) * w * sqrt(w);
}

// `shared::sea::shoaling`: the part of the swell left over `depth` blocks of water.
fn swell_shoaling(depth: f32) -> f32 {
    return SHOAL_LEAST + (1.0 - SHOAL_LEAST) * smoothstep(SHOAL_FROM, SHOAL_FULL, depth);
}

// How far the skin over the point at rest `at` has moved at `seconds` of the loop, its whole
// amplitude `amplitude`: along x, up, along z. The waves shorter than `cell` blocks, the side of
// the cells of the mesh there, could not be drawn by it: they fade out.
fn swell_offset(at: vec2<f32>, seconds: f32, amplitude: f32, cell: f32) -> vec3<f32> {
    let waves = swell_waves();
    let shares = swell_shares();
    var offset = vec3(0.0);
    for (var i = 0; i < 4; i++) {
        let wave = waves[i];
        let k = TAU / wave.z;
        let theta = k * dot(wave.xy, at) - TAU * wave.w / SWELL_LOOP * seconds + shares[i].y;
        let a = amplitude * shares[i].x * (1.0 - smoothstep(0.15, 0.3, cell / wave.z));
        offset += vec3(wave.x * SWELL_STEEPNESS * a * cos(theta), a * sin(theta), wave.y * SWELL_STEEPNESS * a * cos(theta));
    }
    return offset;
}

// The normal of the skin over the point at rest `at`, as `swell_offset` moves it, `footprint`
// the blocks a pixel spans there: the waves too short to be drawn fade out.
fn swell_normal(at: vec2<f32>, seconds: f32, amplitude: f32, footprint: f32) -> vec3<f32> {
    let waves = swell_waves();
    let shares = swell_shares();
    var along_x = vec3(1.0, 0.0, 0.0);
    var along_z = vec3(0.0, 0.0, 1.0);
    for (var i = 0; i < 4; i++) {
        let wave = waves[i];
        let k = TAU / wave.z;
        let theta = k * dot(wave.xy, at) - TAU * wave.w / SWELL_LOOP * seconds + shares[i].y;
        let a = amplitude * shares[i].x * (1.0 - smoothstep(0.25, 1.0, footprint * k));
        let rise = k * a * cos(theta);
        let gather = SWELL_STEEPNESS * k * a * sin(theta);
        along_x += vec3(-gather * wave.x * wave.x, rise * wave.x, -gather * wave.x * wave.y);
        along_z += vec3(-gather * wave.x * wave.y, rise * wave.y, -gather * wave.y * wave.y);
    }
    return normalize(cross(along_z, along_x));
}
