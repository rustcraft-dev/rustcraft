// The view of the networks aboard (`vehicles/power_view.rs`): the hull of the ship turned into
// light one sees through, and the power running in it.

import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};

struct Holo {
    // its colour, and how bright it is
    tint: vec4<f32>,
    // 1 for the lines of power; how much it beats, as what lacks power does; how bright the
    // shaders take it
    look: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> holo: Holo;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    // of a line: its colour
    @location(1) normal: vec3<f32>,
    // of a line: how far along the way the power goes, and how much of it
    @location(2) uv: vec2<f32>,
}

struct Varying {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

@vertex
fn vertex(in: Vertex) -> Varying {
    let frame = mesh_functions::get_world_from_local(in.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(frame, vec4(in.position, 1.0));
    var out: Varying;
    out.world = world.xyz;
    out.clip = position_world_to_clip(world.xyz);
    out.uv = in.uv;
    if holo.look.x > 0.5 {
        out.normal = in.normal;
    } else {
        out.normal = mesh_functions::mesh_normal_local_to_world(in.normal, in.instance_index);
    }
    return out;
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    let time = globals.time;
    if holo.look.x > 0.5 {
        let flow = in.uv.y;
        // packets of light that run the way the power goes, the closer the more of it there is
        let run = fract(in.uv.x * 0.55 - time * 2.2);
        let packet = smoothstep(0.5, 0.97, run) * smoothstep(1.0, 0.985, run);
        let light = in.normal * (0.35 + step(0.001, flow) * (0.5 + packet * (4.0 + 7.0 * flow)));
        return vec4(light * holo.look.z, 0.25);
    }
    let offset = view.world_position - in.world;
    let toward = normalize(offset);
    // what is about the eye clears, for the pilot to see out
    let near = mix(0.12, 1.0, smoothstep(3.5, 12.0, length(offset)));
    let rim = pow(1.0 - abs(dot(normalize(in.normal), toward)), 2.2);
    let line = 0.82 + 0.18 * sin(in.world.y * 24.0 - time * 5.0);
    let beat = 1.0 + holo.look.y * (0.5 + 0.9 * sin(time * 8.0));
    let light = holo.tint.rgb * holo.tint.a * (0.075 + 0.8 * rim) * line * beat * near;
    return vec4(light * holo.look.z, (0.035 + 0.12 * rim) * near);
}
