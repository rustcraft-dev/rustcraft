// The sea seen from under its surface (`world/sea/under.rs`), drawn by a pass of its own after the
// TAA for the camera of the player while its eye is in the water: the shafts of the sun slanting
// down through the water, the marine snow drifting around the eye and the bubbles rising
// (`bubbles.rs`). There is no mesh: the vertex shader places a triangle over the screen and the
// sprites from their index.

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
    // The puffs of bubbles (`Bubbles::shading`): each one's place and age in seconds, then the
    // number of its bubbles, how far apart they start, a seed and how long they rise
    puffs: array<vec4<f32>, 16>,
    puff_looks: array<vec4<f32>, 16>,
    // How many steps the shafts are marched in
    steps: u32,
    // How many specks of marine snow drift around the eye
    specks: u32,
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
const SPECK: u32 = 2u;
const BUBBLE: u32 = 3u;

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
    // Across a sprite, from -1 to 1
    @location(1) uv: vec2<f32>,
    // The light of a sprite, and how opaque it is
    @location(2) @interpolate(flat) color: vec4<f32>,
}

// The marine snow: specks drifting slowly down around the eye, in a box around it that they wrap
// around, so that they stay put in the water as the eye moves; more of them the deeper the eye.
// The half width of the box, as far as they show, its height, their size in blocks, how fast they
// sink, in blocks a second, and how far they sway.
const SNOW_EXTENT: f32 = 6.0;
const SNOW_HEIGHT: f32 = 8.0;
const SNOW_SIZE: vec2<f32> = vec2(0.018, 0.045);
const SNOW_SINK: vec2<f32> = vec2(0.03, 0.12);
const SNOW_SWAY: f32 = 0.25;
// The share of the specks that drift near the surface, all of them from `SNOW_DEEP` blocks down
const SNOW_SHALLOW: f32 = 0.4;
const SNOW_DEEP: f32 = 30.0;

// The bubbles: `PUFFS` and `BUBBLES` in `bubbles.rs`; their radius in blocks, smallest to largest,
// and how fast they rise
const PUFFS: u32 = 16u;
const BUBBLES: u32 = 16u;
const BUBBLE_SIZE: vec2<f32> = vec2(0.018, 0.075);
const BUBBLE_RISE: vec2<f32> = vec2(0.9, 2.2);

// The thinnest a sprite is drawn, in pixels: thinner, it is drawn this wide and fainter
const MIN_PIXELS: f32 = 1.3;

// A hash of `n`, PCG's.
fn pcg(n: u32) -> u32 {
    let state = n * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// Four random numbers in [0, 1) for `seed`.
fn random4(seed: u32) -> vec4<f32> {
    let a = pcg(seed);
    let b = pcg(a);
    let c = pcg(b);
    let d = pcg(c);
    return vec4(f32(a >> 8u), f32(b >> 8u), f32(c >> 8u), f32(d >> 8u)) / 16777216.0;
}

// The corner of a quad of the vertex `vertex` of its six, from (-1, -1) to (1, 1).
fn corner_of(vertex: u32) -> vec2<f32> {
    var corners = array(
        vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0),
        vec2(-1.0, 1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
    );
    return corners[vertex];
}

// The width of a pixel at `dist` from the eye, in blocks.
fn pixel_size(dist: f32) -> f32 {
    return 2.0 * dist / (view.clip_from_view[1][1] * view.viewport.w);
}

// A vertex that draws nothing.
fn hidden() -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4(0.0, 0.0, 0.0, 1.0);
    out.kind = NOTHING;
    return out;
}

// A sprite of `kind` at `at`, its corner `corner`, of `radius` blocks, facing the eye, coloured
// `color` and as opaque as `alpha`.
fn sprite(kind: u32, at: vec3<f32>, corner: vec2<f32>, radius: f32, color: vec3<f32>, alpha: f32) -> VertexOutput {
    let dist = max(distance(at, view.world_position), 0.01);
    var r = radius;
    var a = alpha;
    let smallest = 0.5 * MIN_PIXELS * pixel_size(dist);
    if r < smallest {
        a *= r / smallest;
        r = smallest;
    }
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    var out: VertexOutput;
    out.position = view.unjittered_clip_from_world * vec4(at + (right * corner.x + up * corner.y) * r, 1.0);
    out.kind = kind;
    out.uv = corner;
    out.color = vec4(color, a);
    return out;
}

// The speck of marine snow `index`, at its corner `corner`.
fn speck(index: u32, corner: vec2<f32>) -> VertexOutput {
    let r = random4(index * 2u + 0x2545f491u);
    let s = random4(index * 2u + 0x9e3779b9u);
    if s.z > mix(SNOW_SHALLOW, 1.0, smoothstep(2.0, SNOW_DEEP, params.water.w)) {
        return hidden();
    }
    let t = globals.time;
    let eye = view.world_position;
    let size = vec3(2.0 * SNOW_EXTENT, SNOW_HEIGHT, 2.0 * SNOW_EXTENT);
    let low = eye - vec3(SNOW_EXTENT, 0.5 * SNOW_HEIGHT, SNOW_EXTENT);
    let phase = s.w * 6.2832;
    let sway = SNOW_SWAY * vec3(sin(0.3 * t + phase), 0.0, cos(0.23 * t + 1.7 * phase));
    let sink = mix(SNOW_SINK.x, SNOW_SINK.y, s.x) * t;
    let from_low = r.xyz * size + vec3(0.0, -sink, 0.0) + sway - low;
    let at = low + from_low - size * floor(from_low / size);
    let surface = eye.y + params.water.w;
    let dist = distance(at, eye);
    var alpha = (1.0 - smoothstep(0.6 * SNOW_EXTENT, SNOW_EXTENT, dist)) * smoothstep(0.3, 1.0, dist)
        * smoothstep(0.0, 0.5, surface - at.y);
    if alpha < 0.002 {
        return hidden();
    }
    let color = params.water.rgb * 4.0 + vec3(0.07, 0.08, 0.08);
    return sprite(SPECK, at, corner, mix(SNOW_SIZE.x, SNOW_SIZE.y, r.w * r.w), color, alpha * mix(0.45, 0.9, s.y));
}

// The bubble `bubble` of the puff `puff`, at its corner `corner`.
fn bubble(puff: u32, bubble: u32, corner: vec2<f32>) -> VertexOutput {
    let place = params.puffs[puff];
    let look = params.puff_looks[puff];
    if f32(bubble) >= look.x {
        return hidden();
    }
    let r = random4(u32(look.z) * 16u + bubble);
    // the bubbles of a puff leave one after the other, the largest first
    let age = place.w - r.x * 0.3;
    if age < 0.0 || age > look.w {
        return hidden();
    }
    let size = r.y * r.y;
    let radius = mix(BUBBLE_SIZE.x, BUBBLE_SIZE.y, size) * mix(0.6, 1.0, look.y / 0.45);
    let rise = mix(BUBBLE_RISE.x, BUBBLE_RISE.y, size) * min(age * 3.0, 1.0);
    let way = (r.zw - 0.5) * 2.0 * look.y;
    let wobble = 0.04 * vec2(sin(age * 9.0 + r.z * 6.2832), cos(age * 7.0 + r.w * 6.2832));
    let at = place.xyz + vec3(way.x * (0.4 + age), rise * age, way.y * (0.4 + age)) + vec3(wobble.x, 0.0, wobble.y);
    let surface = view.world_position.y + params.water.w;
    if at.y > surface - radius {
        return hidden();
    }
    let alpha = smoothstep(0.0, 0.1, age) * (1.0 - smoothstep(look.w - 0.4, look.w, age));
    let color = params.water.rgb * 2.0 + vec3(0.06, 0.08, 0.09);
    return sprite(BUBBLE, at, corner, radius, color, alpha);
}

// How much of a speck covers `uv`: a soft dot.
fn speck_cover(uv: vec2<f32>) -> f32 {
    let d = dot(uv, uv);
    return exp(-d * 3.0) * (1.0 - smoothstep(0.7, 1.0, d));
}

// How much of a bubble covers `uv`: a bright rim, a clear middle and a glint high on one side.
fn bubble_cover(uv: vec2<f32>) -> f32 {
    let d = length(uv);
    let rim = smoothstep(0.55, 0.85, d) * (1.0 - smoothstep(0.85, 1.0, d));
    let g = uv - vec2(-0.32, 0.36);
    let glint = exp(-dot(g, g) * 30.0);
    return 0.12 * (1.0 - smoothstep(0.8, 1.0, d)) + 0.75 * rim + glint;
}

// The vertices are, in order: three for a triangle over the whole screen, the shafts; six for
// each speck of marine snow; six for each bubble of each puff.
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
    let speck_index = index - 3u;
    let quad = speck_index / 6u;
    if quad < params.specks {
        return speck(quad, corner_of(speck_index % 6u));
    }
    let bubble_quad = quad - params.specks;
    if bubble_quad >= PUFFS * BUBBLES {
        return hidden();
    }
    return bubble(bubble_quad / BUBBLES, bubble_quad % BUBBLES, corner_of(speck_index % 6u));
}

// Whether the world drawn hides the fragment at `position`.
fn behind_world(position: vec4<f32>) -> bool {
    // The depth is reversed: nearer is greater
    return position.z < textureLoad(depth, vec2<i32>(position.xy), 0);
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
    if in.kind == NOTHING || behind_world(in.position) {
        discard;
    }
    var cover = speck_cover(in.uv);
    if in.kind == BUBBLE {
        cover = bubble_cover(in.uv);
    }
    let alpha = min(in.color.a * cover, 1.0);
    if alpha < 0.002 {
        discard;
    }
    return vec4(in.color.rgb * alpha, alpha);
}
