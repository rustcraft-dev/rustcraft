// A ball of the solar system (`BallMaterial` in `ball.rs`), the Earth from space or a planet from
// anywhere: a ball of squares raised by its heights, its ground lit by `rustcraft::ball`. Where
// the chunks around the camera are shown, it sinks under them, and they cover it. The land around
// the player of a round Earth is a mesh of its own (`DETAIL`), finer, which the ball sinks under too.

#import bevy_pbr::{
    mesh_functions::get_tag,
    mesh_view_bindings::{fog, view},
    view_transformations::position_world_to_clip,
}
#import rustcraft::ball::{Ball, Painted, UNBENT, painted_at, painted_light, painted_on, to_map}
#import rustcraft::chart::gone
#import rustcraft::sky::{dust_toward, has_sky, horizon_direction, sky_radiance, through_the_dust}

@group(#{MATERIAL_BIND_GROUP}) @binding(100) var<uniform> ball: Ball;
@group(#{MATERIAL_BIND_GROUP}) @binding(101) var ground_map: texture_cube<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(102) var height_map: texture_cube<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(103) var cloud_map: texture_cube<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(104) var cube_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(105) var detail_ground: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(106) var detail_heights: texture_2d<f32>;

// The tag of the mesh of the land around the player (`DETAIL_TAG` in `ball.rs`), and the side of
// its map, in texels (`DETAIL_SIDE`)
const DETAIL: u32 = 1u;
const DETAIL_SIDE: f32 = 512.0;
// How far from its edge it takes over from the ball, as a part of its side: more than a square of
// the mesh of the ball. And how far the ball sinks under it, in blocks.
const DETAIL_EDGE: f32 = 0.06;
const UNDER_DETAIL: f32 = 25.0;
// How much under the chunks that dissolve the ground is, in blocks, for it not to show through them.
const UNDER_JOIN: f32 = 5.0;
// How much of its air is before the ground where the chunks, drawn without it, end, and how far
// all of it is.
const JOIN_AIR: f32 = 0.12;
const WHOLE_AIR: f32 = 2600.0;
// What the water keeps of its colour with the physical sky, as the water of the chunks, seen into,
// does there.
const CLEAR_WATER: vec3<f32> = vec3(0.2, 0.4, 0.6);
// The steepest the land around the player is lit as, as a slope: the blocks of the steepest have
// their tops in the light too.
const STEEPEST: f32 = 0.6;

const QUARTER: f32 = 0.7853981634;

// Where the way `p` of the ball is on the map of the land around the player, from 0 to 1 over it,
// and in `z` how far from its edges, below 0 out of it (`Square` in `near.rs`).
fn on_detail(p: vec3<f32>) -> vec3<f32> {
    var at = vec3(-p.x, -p.y, -p.z);
    switch i32(ball.detail.w) {
        case 1: { at = vec3(-p.z, -p.y, p.x); }
        case 2: { at = vec3(p.z, -p.y, -p.x); }
        case 3: { at = vec3(p.x, p.z, p.y); }
        case 4: { at = vec3(p.x, -p.z, -p.y); }
        case 5: { at = vec3(p.x, -p.y, p.z); }
        default: {}
    }
    if ball.detail.w < 0.5 || at.z <= 0.0 {
        return vec3(0.0, 0.0, -1.0);
    }
    let across = (atan(at.xy / at.z) / QUARTER * 0.5 + 0.5) * ball.detail.z;
    let uv = (across - ball.detail.xy) / DETAIL_SIDE;
    let inside = min(uv, 1.0 - uv);
    return vec3(uv, min(inside.x, inside.y));
}

// The way of the ball at `uv` of that map.
fn detail_way(uv: vec2<f32>) -> vec3<f32> {
    let across = (ball.detail.xy + uv * DETAIL_SIDE) / ball.detail.z * 2.0 - 1.0;
    let at = tan(across * QUARTER);
    var way = vec3(-at.x, -at.y, -1.0);
    switch i32(ball.detail.w) {
        case 1: { way = vec3(1.0, -at.y, -at.x); }
        case 2: { way = vec3(-1.0, -at.y, at.x); }
        case 3: { way = vec3(at.x, 1.0, at.y); }
        case 4: { way = vec3(at.x, -1.0, -at.y); }
        case 5: { way = vec3(at.x, -at.y, 1.0); }
        default: {}
    }
    return normalize(way);
}

// The land around the player at `uv` of its map, in squares of a colour each as the blocks are,
// as long as they are larger than a pixel (`footprint`, the angle it spans).
fn detail_painted(uv: vec2<f32>, footprint: f32) -> Painted {
    let texel = 2.0 * QUARTER / ball.detail.z;
    let wide = footprint / texel;
    let middle = (floor(uv * DETAIL_SIDE) + 0.5) / DETAIL_SIDE;
    let at = mix(middle, uv, smoothstep(0.35, 0.9, wide));
    let level = max(log2(wide), 0.0);
    let step = max(wide, 1.0) / DETAIL_SIDE;
    let x = vec2(step, 0.0);
    let y = vec2(0.0, step);
    let rise = vec2(
        textureSampleLevel(detail_heights, cube_sampler, at + x, level).r
            - textureSampleLevel(detail_heights, cube_sampler, at - x, level).r,
        textureSampleLevel(detail_heights, cube_sampler, at + y, level).r
            - textureSampleLevel(detail_heights, cube_sampler, at - y, level).r,
    ) * ball.raised / (2.0 * step * DETAIL_SIDE * texel * ball.centre.w);
    let slope = rise / max(length(rise) / STEEPEST, 1.0);
    let p = detail_way(at);
    // (over a few texels, for the difference not to drown in the rounding)
    let t1 = normalize(detail_way(at + vec2(0.02, 0.0)) - p);
    let t2 = normalize(detail_way(at + vec2(0.0, 0.02)) - p);
    return Painted(
        textureSampleLevel(detail_ground, cube_sampler, at, level),
        normalize(p - t1 * slope.x - t2 * slope.y),
    );
}

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    // The way from the middle, in the axes of its ground; or, of the land around the player, the
    // place on its map
    @location(0) position: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) @interpolate(flat) tag: u32,
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    let tag = get_tag(vertex.instance_index);
    var way = vertex.position;
    if tag == DETAIL {
        way = detail_way(vertex.position.xy);
    }
    let up = to_map(ball, way);
    var height = textureSampleLevel(height_map, cube_sampler, way, 0.0).r;
    if tag == DETAIL {
        // the mean over a square of its mesh, from that of the ball at its edges
        let own = textureSampleLevel(detail_heights, cube_sampler, vertex.position.xy, 2.0).r;
        let inside = min(vertex.position.xy, 1.0 - vertex.position.xy);
        height = mix(height, own, smoothstep(0.0, DETAIL_EDGE, min(inside.x, inside.y)));
    } else if ball.detail.w > 0.0 {
        height -= UNDER_DETAIL * smoothstep(0.0, DETAIL_EDGE * 0.75, on_detail(way).z);
    }
    // Seen small, its mountains would make a pebble of it
    let apart = length(ball.centre.xyz - view.world_position) / ball.centre.w;
    let relief = 1.0 - 0.7 * smoothstep(4.0, 12.0, apart);
    var at = ball.centre.xyz + up * (ball.centre.w + height * relief * ball.raised);
    if ball.join.reach.y > 0.0 {
        // under the chunks, less where they dissolve, and up to its ground where they are gone
        let join = ball.join;
        let eye = view.world_position;
        let aside = smoothstep(0.85, 1.0, length(at.xz - eye.xz) / join.reach.x);
        let under = smoothstep(0.85, 1.0, (eye.y - at.y) / join.reach.z)
            * smoothstep(join.start.x - 40.0, join.start.x, eye.y);
        let share = gone(join, eye, at);
        let sunk = mix(ball.inset, UNDER_JOIN, max(aside, under));
        at -= up * sunk * (1.0 - share);
    } else if ball.inset > 0.0 {
        // under the chunks shown, and up to its ground from their edge on
        let apart = abs(at - view.world_position);
        let edge = max(max(apart.x, apart.z) / ball.chunks.x, apart.y / ball.chunks.y);
        at -= up * ball.inset * (1.0 - smoothstep(0.8, 1.05, edge));
    }
    var out: VertexOutput;
    out.world_position = at;
    out.tag = tag;
    out.position = position_world_to_clip(at);
    out.position.z /= ball.farther;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let to = in.world_position - view.world_position;
    let distance = length(to);
    let out = in.world_position - ball.centre.xyz;
    let up = normalize(out);
    let along = length(dpdx(up)) * length(dpdy(up));
    if distance < ball.near {
        discard;
    }
    let dir = to / distance;
    let footprint = sqrt(along);
    let p = painted_at(ball, UNBENT, up);
    var painted: Painted;
    if in.tag == DETAIL {
        let at = on_detail(p);
        painted = detail_painted(at.xy, footprint);
        // (from space, a square finer than the rest would show)
        let own = smoothstep(0.0, 2.0 * DETAIL_EDGE, at.z) * (1.0 - ball.soft);
        if own < 1.0 {
            let far = painted_on(ball, ground_map, height_map, cube_sampler, p, footprint);
            painted.ground = mix(far.ground, painted.ground, own);
            painted.normal = normalize(mix(far.normal, painted.normal, own));
        }
    } else {
        if on_detail(p).z > DETAIL_EDGE {
            discard;
        }
        painted = painted_on(ball, ground_map, height_map, cube_sampler, p, footprint);
    }
    var lit = ball;
    if ball.join.reach.y > 0.0 {
        if has_sky() {
            let water = mix(CLEAR_WATER, vec3(1.0), ball.soft);
            let ground = painted.ground;
            painted.ground = vec4(ground.rgb * mix(vec3(1.0), water, ground.a), ground.a);
        }
        lit.air.w *= mix(JOIN_AIR, 1.0, smoothstep(ball.join.reach.x, WHOLE_AIR, distance));
    }
    var color = painted_light(
        lit, painted, cloud_map, cube_sampler, up, -dir, UNBENT, footprint,
    );
    if ball.near > 0.0 {
        color = through_the_dust(color, distance);
#ifdef DISTANCE_FOG
        // as the chunks before it (`chunk.wgsl`)
        let amount = smoothstep(fog.be.x, fog.be.y, distance);
        if amount > 0.0 {
            var sky = fog.base_color.rgb;
            if fog.base_color.a == 0.0 && has_sky() {
                sky = sky_radiance(horizon_direction(dir), 0.0);
            }
            color = mix(color, sky, amount);
        }
#endif
    } else {
        // another ball, past all the dust of the one the camera is on
        let dust = dust_toward(dir);
        color = mix(color, dust.rgb, dust.a);
    }
    if has_sky() {
        if ball.hidden > 0.0 {
            color = mix(color, sky_radiance(dir, 0.0), ball.hidden);
        }
    } else {
        // the sky is before it: added to what it shows
        color = mix(color, ball.haze.rgb, ball.hidden) + ball.haze.rgb * ball.haze.w * (1.0 - ball.hidden);
    }
    return vec4(color, 1.0);
}
