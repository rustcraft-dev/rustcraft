// The plume of a big engine (`vehicles/plumes.rs`): marched in the axes of its nozzle, `y` along
// the jet from its mouth, through a box the mesh draws. In the air it stays a tight column with
// the diamonds of its shocks in it; in the Void it opens wide and goes pale. The ground stops it,
// and it spreads there. Its turbulence is in small cubes, as all of the game. An ion drive's is a
// straight beam with rings of light running down it.

import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};

struct Plume {
    // the radius of the mouth, how long it is at full throttle, how far the ground is, and half
    // the width of the box
    shape: vec4<f32>,
    // throttle, air (0 in the Void, 1 on the ground), the flash of the ignition, 1 for an ion drive
    state: vec4<f32>,
    // how bright, the steps, a number of its own, the height of the box
    look: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> plume: Plume;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

struct Varying {
    @builtin(position) clip: vec4<f32>,
    @location(0) at: vec3<f32>,
    @location(1) @interpolate(flat) eye: vec3<f32>,
}

@vertex
fn vertex(in: Vertex) -> Varying {
    let frame = mesh_functions::get_world_from_local(in.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(frame, vec4(in.position, 1.0));
    let turn = mat3x3(frame[0].xyz, frame[1].xyz, frame[2].xyz);
    var out: Varying;
    out.clip = position_world_to_clip(world.xyz);
    out.at = in.position;
    out.eye = transpose(turn) * (view.world_position - frame[3].xyz);
    return out;
}

fn hash(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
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

// The light it gives at a point, in rgb, and how much it hides of what is behind, in alpha.
fn flame(p: vec3<f32>) -> vec4<f32> {
    let radius = plume.shape.x;
    let throttle = plume.state.x;
    let air = plume.state.y;
    let time = globals.time + plume.look.z;
    let r = length(p.xz);
    let long = plume.shape.y * (0.3 + 0.7 * throttle);
    let t = p.y / long;
    let reach = plume.shape.z;
    if p.y > reach {
        return vec4(0.0);
    }
    // the cubes of its turbulence, a few across the mouth
    let grain = 5.0 / radius;
    let cell = vec3(p.x, p.y - time * radius * 22.0, p.z);
    let snapped = (floor(cell * grain) + 0.5) / grain;
    let n = 0.62 * noise(snapped * vec3(1.5, 0.45, 1.5) / radius)
        + 0.38 * noise(snapped * vec3(3.4, 1.1, 3.4) / radius + 7.0);

    var light = vec3(0.0);
    var veil = 0.0;
    if t < 1.15 {
        // the cells of the shocks
        let s = p.y / (radius * 2.3);
        let phase = fract(s);
        // they fade with the fire: none shows past its end
        let shocks = exp(-s * 0.3) * air * (1.0 - smoothstep(0.3, 0.72, t));
        let tight = radius * (0.95 + 0.3 * t) * (1.0 + 0.13 * shocks * cos(6.2832 * phase));
        let open = radius * (1.0 + 2.4 * pow(max(t, 0.0), 0.65));
        let width = mix(open, tight, air);
        let edge = width * (1.0 + (n - 0.5) * 0.9 * smoothstep(0.02, 0.5, t));
        let body = 1.0 - smoothstep(edge * 0.35, edge, r);
        let tail = 1.0 - smoothstep(0.4, 1.05, t + (n - 0.5) * 0.45);
        let thin = mix(0.22 / (1.0 + 5.0 * t), 1.0, air);
        let hot = exp(-pow(r / (width * 0.42), 2.0)) * (1.0 - smoothstep(0.05, 0.75, t));
        // from a yellow heart to a red rim, redder as it goes
        let cool = clamp(r / width * 0.75 + t * 0.75 + (0.5 - n) * 0.5, 0.0, 1.0);
        let fire = mix(vec3(11.0, 5.2, 0.9), vec3(6.5, 1.25, 0.04), cool);
        let pale = mix(vec3(1.5, 2.1, 3.6), vec3(1.8, 0.9, 0.7), cool);
        light += body * tail * thin * mix(pale, fire, air) * (0.35 + 1.1 * n);
        light += hot * thin * mix(vec3(3.5, 4.6, 7.0), vec3(13.0, 7.0, 1.5), air);
        // each diamond: a bright disc where the shocks meet, and the cones that go to it
        let disc = exp(-pow((phase - 0.5) * 5.5, 2.0) - pow(r / (radius * 0.4), 2.0));
        let cone = exp(-pow((r - radius * 0.85 * abs(2.0 * phase - 1.0)) / (radius * 0.13), 2.0));
        light += shocks * throttle * (disc * vec3(15.0, 11.0, 5.0) + cone * vec3(2.4, 1.1, 0.2));
        // the blue of the fire as it leaves the mouth
        light += body * exp(-p.y / (radius * 0.6)) * vec3(0.7, 1.4, 4.0);
        // it hides the bright sky behind it, or its red would go pink
        veil = body * tail * thin * mix(0.6, 7.0, air) + hot * thin * 4.0 * air;
    }
    // where the ground stops it, it spreads all around
    let pressed = throttle * (1.0 - smoothstep(0.35, 1.0, reach / long)) * air;
    if pressed > 0.0 {
        let h = reach - p.y;
        let spread = plume.shape.w * 0.92;
        let around = atan2(p.z, p.x);
        let run = vec3(r * 0.9 / radius - time * 9.0, around * 4.0, h / radius * 1.6 - time * 2.0);
        let m = noise((floor(run * 5.0) + 0.5) / 5.0 * 1.3);
        let high = radius * (0.28 + 0.3 * r / radius * 0.5);
        let low = exp(-pow(h / high, 2.0));
        let far = 1.0 - smoothstep(0.2, 1.0, r / spread + (m - 0.5) * 0.6);
        let splash = pressed * low * far;
        light += splash * mix(vec3(5.5, 2.5, 0.6), vec3(2.4, 0.4, 0.05), r / spread)
            * (0.3 + 1.3 * m);
        veil += splash * 1.6;
    }
    return vec4(light, veil) * (1.0 + plume.state.z * 1.2);
}

// The beam of an ion drive.
fn beam(p: vec3<f32>) -> vec4<f32> {
    let radius = plume.shape.x;
    let throttle = plume.state.x;
    let time = globals.time + plume.look.z;
    let long = plume.shape.y * (0.4 + 0.6 * throttle);
    let t = p.y / long;
    if t > 1.0 || p.y > plume.shape.z {
        return vec4(0.0);
    }
    let r = length(p.xz);
    let width = radius * (0.8 - 0.35 * t);
    let fade = pow(1.0 - t, 1.6);
    let heart = exp(-pow(r / (width * 0.35), 2.0));
    let body = exp(-pow(r / (width * 0.8), 2.0));
    let ring = pow(0.5 + 0.5 * cos((p.y / radius * 1.7 - time * 9.0) * 3.1416), 10.0);
    let shell = exp(-pow((r - width * 0.75) / (radius * 0.12), 2.0));
    let light = fade * (heart * vec3(3.2, 6.5, 8.0) + body * vec3(0.12, 1.3, 2.4)
        + ring * shell * vec3(0.5, 3.2, 5.0));
    return vec4(light, body * fade * 0.12);
}

@fragment
fn fragment(in: Varying, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let half_width = plume.shape.w;
    let top = plume.look.w;
    let lo = vec3(-half_width, 0.0, -half_width);
    let hi = vec3(half_width, top, half_width);
    let inside = all(in.eye > lo) && all(in.eye < hi);
    // one side of the box is drawn: the near one, or the far one from inside it
    if front == inside {
        discard;
    }
    let way = normalize(in.at - in.eye);
    let a = (lo - in.eye) / way;
    let b = (hi - in.eye) / way;
    let near = min(a, b);
    let far = max(a, b);
    let start = max(max(max(near.x, near.y), near.z), 0.0);
    let end = min(min(far.x, far.y), min(far.z, 10000.0));
    if end <= start {
        discard;
    }
    let steps = i32(plume.look.y);
    let stride = (end - start) / f32(steps);
    let jitter = fract(52.9829189 * fract(dot(in.clip.xy, vec2(0.06711056, 0.00583715)))
        + globals.time * 7.13);
    var light = vec3(0.0);
    var through = 1.0;
    let style = i32(plume.state.w + 0.5);
    let ion = style == 1;
    for (var i = 0; i < steps; i++) {
        let p = in.eye + way * (start + (f32(i) + jitter) * stride);
        var here: vec4<f32>;
        if ion {
            here = beam(p);
        } else {
            here = flame(p);
            if style == 2 {
                // burning powder: thick, and yellow to its end
                here = vec4(here.rgb * vec3(1.25, 1.2, 0.8), here.a * 2.2 + dot(here.rgb, vec3(0.04)));
            } else if style == 3 {
                // hydrogen: one sees through it, pale violet
                let glow = dot(here.rgb, vec3(0.36, 0.4, 0.24));
                here = vec4(mix(vec3(0.62, 0.42, 1.25), vec3(1.0, 0.98, 1.1), smoothstep(1.0, 7.0, glow)) * glow * 0.85, here.a * 0.3);
            }
        }
        let share = stride / plume.shape.x;
        light += through * here.rgb * share;
        through *= exp(-here.a * share);
    }
    return vec4(light * plume.look.x, 1.0 - through);
}
