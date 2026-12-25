// The swell of the sea, `shared::sea` mirrored: Gerstner waves of a few directions and lengths,
// higher the more the wind blows and lower over shallow water, a function of the place at rest,
// of the server's clock and of the wind. The constants are those of `shared::sea`, held to them
// by a test (`world::sea::tests`). Then the foam of the sea: the surf and the whitecaps, drawn here
// alone, and the wakes, mirrored too.

// `LOOP_SECS`, `CALM_AMPLITUDE`, `STORM_AMPLITUDE`, `STEEPNESS`
const SWELL_LOOP: f32 = 600.0;
const SWELL_CALM: f32 = 0.35;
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

// The foam of the sea.

// How far offshore the surf breaks, in blocks from the waterline: in calm weather, and in the
// strongest storm
const SURF_REACH_CALM: f32 = 3.0;
const SURF_REACH_STORM: f32 = 5.0;
// How wide the white water behind the front of the surf is, in blocks
const SURF_TRAIL: f32 = 1.5;
// The surf runs over water this many blocks deep and shallower, all of it, and none over twice as
// deep: off a cliff or around a rock in deep water, only the fringe foams
const SURF_DEPTH: f32 = 2.5;
// The foam always along the waterline, of the shore and of every block standing out of the sea:
// how far out it reaches, in blocks, and how much of the surface it covers at the waterline
const FRINGE: f32 = 1.0;
const FRINGE_WHITE: f32 = 0.65;
// How white the surf is in calm weather, of what it is in the strongest storm
const SURF_CALM: f32 = 0.7;
// The wind from which the crests of the swell break into whitecaps, and the share of the height of
// the swell over which they do: at that wind, and in the strongest storm
const WHITECAP_WIND: f32 = 0.3;
const WHITECAP_CREST_LOW: f32 = 0.85;
const WHITECAP_CREST_GALE: f32 = 0.35;
// `STORM_WIND` of `shared::sea`
const STORM_WIND: f32 = 0.5;
// `WAKE_SECS`, `WAKE_SPREAD`, `WAKE_WIDTH` of `shared::sea`
const WAKE_SECS: f32 = 4.0;
const WAKE_SPREAD: f32 = 1.4;
const WAKE_WIDTH: f32 = 0.35;

// The phase of the surf at the point at rest `at` at `seconds` of the loop, from 0 to 1: 0 when the
// crest of the longest wave passes over it, then rising until the next.
fn surf_phase(at: vec2<f32>, seconds: f32) -> f32 {
    let wave = SWELL_WAVE_0;
    let theta = TAU / wave.z * dot(wave.xy, at) - TAU * wave.w / SWELL_LOOP * seconds
        + SWELL_SHARE_0.y;
    return fract(0.25 - theta / TAU);
}

// How much of the surface is the foam of the surf, from 0 to 1, at the phase `phase` of the surf,
// `shore` blocks from the waterline, over `depth` blocks of water, under the wind `wind`: a band of
// white water born where the crest of the swell reaches shallow water, that runs up to the
// waterline, slower and slower, and thins out, and a fringe of foam all along it.
fn surf(phase: f32, shore: f32, depth: f32, wind: f32) -> f32 {
    let w = clamp(wind, 0.0, 1.0);
    let reach = SURF_REACH_CALM + (SURF_REACH_STORM - SURF_REACH_CALM) * w;
    let run = 1.0 - (1.0 - phase) * (1.0 - phase);
    let front = reach * (1.0 - run);
    let behind = shore - front;
    let band = smoothstep(-0.3, 0.1, behind) * (1.0 - smoothstep(0.0, SURF_TRAIL, behind))
        * (1.0 - 0.5 * phase);
    let breaks = 1.0 - smoothstep(SURF_DEPTH, 2.0 * SURF_DEPTH, depth);
    let fringe = FRINGE_WHITE * (1.0 - smoothstep(0.2 * FRINGE, FRINGE, shore));
    return max(band * breaks, fringe) * (SURF_CALM + (1.0 - SURF_CALM) * w);
}

// How much of the surface is the foam of a whitecap, from 0 to 1, where the swell is `crest` of its
// whole height above its rest (from -1 to 1), under the wind `wind`: none in calm weather, on the
// highest crests in a fresh wind, on most crests in a storm.
fn whitecaps(crest: f32, wind: f32) -> f32 {
    let gale = smoothstep(WHITECAP_WIND, 1.0, wind);
    let low = WHITECAP_CREST_LOW + (WHITECAP_CREST_GALE - WHITECAP_CREST_LOW) * gale;
    return gale * smoothstep(low, low + 0.3, crest);
}

// `shared::sea::wake`.
fn wake(distance: f32, age: f32, strength: f32) -> f32 {
    if age < 0.0 || age >= WAKE_SECS {
        return 0.0;
    }
    let left = 1.0 - age / WAKE_SECS;
    let radius = WAKE_SPREAD * age;
    let width = WAKE_WIDTH * (1.0 + age);
    let ring = 1.0 - smoothstep(0.0, width, abs(distance - radius));
    let churned = 1.0 - smoothstep(0.2, 0.7 + 0.2 * age, distance);
    return clamp(strength, 0.0, 1.0) * left * left * max(ring, churned);
}
