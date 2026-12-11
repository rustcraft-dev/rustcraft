// The orbital stations from afar (`FarStationMaterial` in `far_stations.rs`): cubes of a few
// blocks in the colours of their blocks, each face lit by the way of the sun, flat. Drawn
// farther than they are from the ground, for the air of the physical sky to lie before them as
// before the planets; the clouds of the rain hide them as they hide the sun, and with the shaders
// off the air pales them by day.

import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::view,
    view_transformations::position_world_to_clip,
};
import package::world::rendering::sky::{has_sky, sky_radiance};

struct FarStationParams {
    // Toward the sun, and in `w` how bright the faces turned to it are
    sun: vec4<f32>,
    // The colour behind the world without the physical sky, and in `w` how much of it the air
    // lays over the station
    behind: vec4<f32>,
    // How bright the faces turned from the sun are
    ambient: f32,
    // How much of it the clouds of the rain hide
    hidden: f32,
    // How many times farther than it is it is drawn
    farther: f32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> station: FarStationParams;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
}

struct Varying {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
}

@vertex
fn vertex(in: Vertex) -> Varying {
    let frame = mesh_functions::get_world_from_local(in.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(frame, vec4(in.position, 1.0));
    var out: Varying;
    out.world = world.xyz;
    out.normal = mesh_functions::mesh_normal_local_to_world(in.normal, in.instance_index);
    out.color = in.color.rgb;
    out.clip = position_world_to_clip(world.xyz);
    out.clip.z /= station.farther;
    return out;
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    let normal = normalize(in.normal);
    let lit = max(dot(normal, station.sun.xyz), 0.0);
    var color = in.color * (station.ambient + station.sun.w * lit);
    let to = in.world - view.world_position;
    let dir = to / max(length(to), 1e-3);
    var behind = station.behind.rgb;
    var haze = 0.0;
    if has_sky() {
        behind = sky_radiance(dir, 0.0);
    } else {
        haze = station.behind.w;
    }
    color = mix(color, behind, max(haze, station.hidden));
    return vec4(color, 1.0);
}
