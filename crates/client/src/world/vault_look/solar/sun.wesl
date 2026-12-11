// The sun of a solar system where it is a body (`SunMaterial` in `sun.rs`): a ball of fire in
// squares that boil, the glow around it, and the arches of fire that rise from its ground and
// fall back.

import bevy_pbr::render::{
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};
import package::world::rendering::sky::{dust_toward, has_sky, quat_rotate, sky_radiance};

struct Sun {
    // Its middle in the map, as the camera sees it, and its radius
    ball: vec4<f32>,
    // The turn from the axes of the map to its own
    turn: vec4<f32>,
    // The colour the air lets through of it, and how bright it is on screen
    tint: vec4<f32>,
    // The colour behind it without the physical sky, and how much of it the clouds hide
    haze: vec4<f32>,
    // How far under the camera's horizontal it shows, as a sine
    horizon: f32,
    // From 0 on the ground of the Earth to 1 where there is no air
    open: f32,
    // How many times farther than it is it is drawn (`FARTHER`)
    farther: f32,
    // 0 for its ball, 1 for the glow around it, 2 for its arches
    kind: u32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sun: Sun;

const BALL: u32 = 0u;
const GLOW: u32 = 1u;
const ARCHES: u32 = 2u;

// How far the glow goes, in radii (`GLOW_REACH` in `sun.rs`)
const REACH: f32 = 3.4;
// How many squares a face of the cube its ground is on has along a side, and the small ones that
// show from near
const SQUARES: f32 = 72.0;
const SMALL_SQUARES: f32 = 576.0;

struct Vertex {
    @location(0) position: vec3<f32>,
    // For the arches: the way up, how high the point rises, and which arch it is of
    @location(1) up: vec3<f32>,
    @location(2) rise: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    // The point from its middle, in its axes and in radii
    @location(1) own: vec3<f32>,
}

fn to_map(v: vec3<f32>) -> vec3<f32> {
    return quat_rotate(vec4(-sun.turn.xyz, sun.turn.w), v);
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var own = vertex.position;
    if sun.kind == GLOW {
        own *= REACH;
    }
    if sun.kind == ARCHES {
        // each rises and falls back in its own time, and rests between
        let turn = globals.time * (0.035 + 0.02 * fract(vertex.rise.y * 7.31)) + vertex.rise.y;
        let life = smoothstep(0.0, 0.6, sin(turn * 6.2831853));
        own += vertex.up * (vertex.rise.x * life - 0.06 * (1.0 - life));
    }
    var out: VertexOutput;
    out.own = own;
    out.world_position = sun.ball.xyz + to_map(own) * sun.ball.w;
    out.position = position_world_to_clip(out.world_position);
    out.position.z /= sun.farther;
    return out;
}

fn hash(p: vec3<f32>) -> f32 {
    var q = fract(p * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), u.x);
    let b = mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), u.x);
    let c = mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), u.x);
    let d = mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0, 1.0, 1.0)), u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z);
}

// The middle of the square of its ground the way `p` goes through.
fn square(p: vec3<f32>, squares: f32) -> vec3<f32> {
    let a = abs(p);
    let side = max(a.x, max(a.y, a.z));
    let on_cube = p / side;
    // even squares, as on the planets (`unit_ball`)
    let even = atan(on_cube) * 1.2732395;
    let cell = (floor((even * 0.5 + 0.5) * squares) + 0.5) / squares * 2.0 - 1.0;
    let back = tan(cell * 0.7853982);
    return normalize(select(back, sign(p), a >= vec3(side * 0.99999)));
}

// How hot its ground is toward `p`, from 0 in a spot to 1.
fn heat(p: vec3<f32>) -> f32 {
    let time = globals.time;
    let slow = vec3(0.0, time * 0.02, time * 0.013);
    let cells = noise(p * 9.0 + slow) * 0.55 + noise(p * 23.0 - slow * 3.0) * 0.3
        + noise(p * 55.0 + slow * 9.0) * 0.15;
    let spots = smoothstep(0.7, 0.82, noise(p * 3.4 + 11.0 + slow * 0.3));
    return clamp((cells - 0.25) * 1.9 - 0.75 * spots, 0.0, 1.0);
}

fn fire(heat: f32) -> vec3<f32> {
    let step = floor(heat * 7.0) / 6.0;
    let low = mix(vec3(0.5, 0.05, 0.005), vec3(1.0, 0.24, 0.02), clamp(step * 2.5, 0.0, 1.0));
    let mid = mix(low, vec3(1.0, 0.52, 0.08), clamp(step * 2.5 - 0.8, 0.0, 1.0));
    return mix(mid, vec3(1.0, 0.86, 0.42), clamp(step * 2.5 - 1.5, 0.0, 1.0));
}

// How much of it shows toward `dir`: nothing under the horizon, nor through the clouds.
fn shown(dir: vec3<f32>) -> f32 {
    let up = smoothstep(-0.04, 0.03, dir.y + sun.horizon);
    return mix(up * (1.0 - sun.haze.w), 1.0, sun.open);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_position - view.world_position);
    let to = sun.ball.xyz - view.world_position;
    let seen = shown(dir);
    // from afar its ground is too bright to be told
    let dazzling = smoothstep(2.5, 9.0, length(to) / sun.ball.w);
    let dust = dust_toward(dir);
    if sun.kind == GLOW {
        // where the line of sight goes the nearest to it, before the camera
        let nearest = dir * max(dot(to, dir), 0.0) - to;
        let far = length(nearest) / sun.ball.w;
        let limb = quat_rotate(sun.turn, normalize(nearest));
        // in rays, that wave
        let time = globals.time * 0.05;
        let rays = 0.55 + 0.9 * noise(limb * 5.0 + vec3(time, 0.0, -time))
            * noise(limb * 13.0 - vec3(0.0, time * 2.0, 0.0)) * 1.6;
        let high = max(far - 1.0, 0.0);
        let end = 1.0 - smoothstep(0.55, 1.0, high / (REACH - 1.0));
        let glow = (0.4 * exp(-high * 11.0) + 0.16 * exp(-high * 2.6) * rays
            + 0.03 * exp(-high * 0.9)) * end;
        let color = mix(vec3(1.0, 0.42, 0.1), vec3(1.0, 0.82, 0.55), 0.35 + 0.5 * dazzling);
        // the glow of the air itself is the sky's
        let much = mix(0.5, 1.0, sun.open) * (1.0 - dust.a) * mix(0.4, 1.0, dazzling);
        let wide = dazzling * (1.5 * exp(-high * 5.5) + 0.22 * exp(-high * 1.6) * rays) * end;
        return vec4((color * glow * much + vec3(1.0, 0.72, 0.4) * wide * 0.55) * sun.tint.rgb * sun.tint.w * seen, 0.0);
    }
    var color: vec3<f32>;
    if sun.kind == ARCHES && dazzling > 0.5 {
        discard;
    }
    if sun.kind == ARCHES {
        let high = clamp((length(in.own) - 1.0) * 3.0, 0.0, 1.0);
        let flicker = noise(in.own * 30.0 + vec3(0.0, globals.time * 1.5, 0.0));
        color = fire(0.9 - 0.45 * high + 0.3 * (flicker - 0.5)) * 1.15;
    } else {
        let up = normalize(in.own);
        let facing = max(dot(normalize(in.world_position - sun.ball.xyz), -dir), 0.0);
        // from near, small squares that boil in the large ones
        let near = 1.0 - smoothstep(0.6, 1.8, length(to) / sun.ball.w - 1.0);
        let small = square(up, SMALL_SQUARES);
        let boils = noise(small * 160.0 + vec3(0.0, globals.time * 0.6, 0.0)) - 0.5;
        let hot = heat(square(up, SQUARES)) + near * 0.5 * boils;
        color = fire(clamp(hot, 0.0, 1.0)) * mix(0.55, 1.0, sqrt(facing));
    }
    // its colours told from near, and dazzling from afar
    color = mix(color * min(sun.tint.w, 2.2), vec3(1.0, 0.9, 0.68) * 3.2 * sun.tint.w,
        dazzling * 0.85);
    if sun.kind == BALL {
        // from afar its rim melts into its glow
        let away = max(dot(normalize(in.world_position - sun.ball.xyz), -dir), 0.0);
        let core = smoothstep(0.0, 0.95, away);
        let soft = mix(vec3(1.0, 0.62, 0.26) * 0.9, vec3(1.0, 0.93, 0.78) * 4.5, core * core);
        color = mix(color, soft * sun.tint.w, dazzling);
    }
    color *= sun.tint.rgb;
    var behind = sun.haze.rgb;
    if has_sky() {
        behind = sky_radiance(dir, 0.0);
    }
    color = mix(behind, color, seen);
    if sun.kind == BALL && dazzling > 0.5 {
        let away = max(dot(normalize(in.world_position - sun.ball.xyz), -dir), 0.0);
        color = mix(behind + vec3(0.85, 0.6, 0.33) * sun.tint.w, color, smoothstep(0.25, 0.85, away));
    }
    return vec4(mix(color, dust.rgb, dust.a * 0.8), 1.0);
}
