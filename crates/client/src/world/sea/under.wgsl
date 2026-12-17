// The sea seen from under its surface (`world/sea/under.rs`), drawn by a pass of its own after the
// TAA for the camera of the player while its eye is in the water: the shafts of the sun slanting
// down through the water. There is no mesh: the vertex shader places a triangle over the screen.

#import bevy_render::view::View
#import bevy_render::globals::Globals

// `UnderSeaParams` in `under.rs`
struct Params {
    // The colour of the water around the eye, the fog's, and in `w` the height of its surface
    // over the eye
    water: vec4<f32>,
    // The way toward the sun under the surface, and in `w` how bright its shafts are
    sun: vec4<f32>,
    // The way to the maps from the land around the camera, over the edges of a round world: the
    // first column of a quarter turn, then a step
    home: vec4<f32>,
    // How many steps the shafts are marched in
    steps: u32,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> globals: Globals;
@group(0) @binding(2) var<uniform> params: Params;
// For each column around the camera, wrapped, the height at which the rain stops: the surface of
// the water open to the sky, or the roof over it (`occlusion.rs`)
@group(0) @binding(3) var occlusion: texture_2d<f32>;
#ifdef MULTISAMPLED
@group(0) @binding(4) var depth: texture_depth_multisampled_2d;
#else
@group(0) @binding(4) var depth: texture_depth_2d;
#endif

// `WATER_INDEX` in `under.rs`
const WATER_INDEX: f32 = 1.333;

// What a vertex draws
const NOTHING: u32 = 0u;
const SHAFTS: u32 = 1u;

// The shafts: how far from the eye they are marched, in blocks; the depth under the surface over
// which their light fades to a third, and the distance from the eye over which what lies between
// hides them as much; how bright they are, as a share of the colour of the water per block of
// them crossed; the side of the beams, in blocks, where the light came through the surface
const SHAFT_REACH: f32 = 40.0;
const SHAFT_DEPTH: f32 = 26.0;
const SHAFT_HAZE: f32 = 10.0;
const SHAFT_GAIN: f32 = 2.0;
const BEAM_SIDE: f32 = 3.2;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) kind: u32,
}

// A vertex that draws nothing.
fn hidden() -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4(0.0, 0.0, 0.0, 1.0);
    out.kind = NOTHING;
    return out;
}

// The vertices: three for a triangle over the whole screen, the shafts.
@vertex
fn vertex(@builtin(vertex_index) index: u32) -> VertexOutput {
    if index < 3u {
        if params.steps == 0u || params.sun.w <= 0.0 {
            return hidden();
        }
        var out: VertexOutput;
        let corner = vec2(f32((index << 1u) & 2u), f32(index & 2u));
        out.position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
        out.kind = SHAFTS;
        return out;
    }
    return hidden();
}

// The texel of the column `column` on a map of `size` texels, wrapped around, as
// `precipitation.wgsl` reads it.
fn texel_of(column: vec2<f32>, size: vec2<u32>) -> vec2<i32> {
    let side = vec2<f32>(size);
    let turn = params.home.xy;
    let middle = column + 0.5;
    let there = floor(
        vec2(turn.x * middle.x - turn.y * middle.y, turn.y * middle.x + turn.x * middle.y)
            + params.home.zw,
    );
    return vec2<i32>(there - side * floor(there / side));
}

// The height at which the column `column` stops the rain.
fn stop_height(column: vec2<f32>) -> f32 {
    return textureLoad(occlusion, texel_of(column, textureDimensions(occlusion)), 0).r;
}

// A number from 0 to 1 for the pixel `pixel`, spread evenly over the screen (interleaved gradient
// noise): where along its first step each pixel starts its march, so that the steps make a fine
// grain rather than bands.
fn interleaved(pixel: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715))));
}

// How much light the waves of the surface focus into a beam at `at`, where it came in through the
// surface, from 0 to 1: three swaying ridges crossing, the light gathered where they meet, drifting
// with `t`.
fn beams(at: vec2<f32>, t: f32) -> f32 {
    let p = at / BEAM_SIDE;
    let a = sin(p.x * 1.9 + 1.7 * sin(p.y * 0.9 + t * 0.21) + t * 0.13);
    let b = sin(p.y * 1.7 + 1.5 * sin(p.x * 1.1 - t * 0.17) - t * 0.11);
    let c = sin((p.x + p.y) * 1.3 + 1.3 * sin((p.x - p.y) * 0.8 + t * 0.19) + t * 0.07);
    let sum = (a + b + c) / 3.0;
    let ridge = clamp(sum * 0.5 + 0.5, 0.0, 1.0);
    let ridge2 = ridge * ridge;
    let ridge4 = ridge2 * ridge2;
    return ridge4 * ridge4;
}

// Where the point at `ndc` and `depth` on screen is in the world.
fn world_at(ndc: vec2<f32>, at_depth: f32) -> vec3<f32> {
    let p = view.world_from_clip * vec4(ndc, at_depth, 1.0);
    return p.xyz / p.w;
}

// The light of the shafts of the sun the ray of the pixel `pixel` crosses before it meets the
// world, from the eye under the water.
fn shafts(pixel: vec2<f32>) -> vec3<f32> {
    let uv = (pixel - view.viewport.xy) / view.viewport.zw;
    let ndc = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let eye = view.world_position;
    // (the depth is reversed: 1 is the near plane, 0 the infinitely far)
    let dir = normalize(world_at(ndc, 1.0) - eye);
    let hit = textureLoad(depth, vec2<i32>(pixel), 0);
    var reach = SHAFT_REACH;
    if hit > 0.0 {
        reach = min(reach, distance(world_at(ndc, hit), eye));
    }
    let steps = max(params.steps, 1u);
    let step = reach / f32(steps);
    let start = interleaved(pixel);
    let surface = eye.y + params.water.w;
    let to_sun = params.sun.xyz;
    let slope = to_sun.xz / max(to_sun.y, 0.2);
    let t = globals.time;
    var gathered = 0.0;
    for (var i = 0u; i < steps; i++) {
        let along = (f32(i) + start) * step;
        let p = eye + dir * along;
        let under = surface - p.y;
        if under <= 0.0 {
            continue;
        }
        // where the light of the point came in through the surface: lit if the sky is over it
        let entry = p.xz + slope * under;
        if stop_height(floor(entry)) > surface + 0.5 {
            continue;
        }
        gathered += beams(entry, t) * exp(-under / SHAFT_DEPTH) * exp(-along / SHAFT_HAZE);
    }
    // the water scatters the light mostly onward: brighter looking toward the sun
    let toward = max(dot(dir, to_sun), 0.0);
    let phase = 0.35 + 1.4 * toward * toward * toward;
    let light = gathered * step * phase * params.sun.w * SHAFT_GAIN;
    return (params.water.rgb * 2.5 + vec3(0.02, 0.03, 0.03)) * light;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if in.kind == SHAFTS {
        // light added to the frame
        return vec4(shafts(in.position.xy), 0.0);
    }
    discard;
    return vec4(0.0);
}
