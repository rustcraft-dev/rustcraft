//! Rustcraft: the light shafts marched at half the resolution of the view (`HALF_SHAFTS` in
//! `volumetric_fog.wesl`), blended over the view. Each of their texels holds the ray of one pixel
//! of the view, the first of its four, ended at the depth of that pixel: each pixel takes the
//! rays around it, those that end about as far as it does the most, so that the haze behind an
//! edge does not run over it.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var half_shafts: texture_2d<f32>;
@group(0) @binding(1) var depth_texture: texture_depth_2d;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    let depth = max(textureLoad(depth_texture, pixel, 0), 1e-7);
    let nearest = pixel / 2;
    let beside = vec2<f32>(pixel % 2) * 0.5;
    let last = vec2<i32>(textureDimensions(half_shafts)) - 1;

    var shafts = vec4(0.0);
    var total = 0.0;
    for (var i = 0; i < 4; i += 1) {
        let offset = vec2(i & 1, i >> 1u);
        let at = min(nearest + offset, last);
        let near = mix(1.0 - beside, beside, vec2<f32>(offset));
        // The depth is one over the distance: how far apart the two ends are, as a part of the
        // farther one
        let ray_depth = max(textureLoad(depth_texture, at * 2, 0), 1e-7);
        let apart = 1.0 - min(depth, ray_depth) / max(depth, ray_depth);
        let weight = near.x * near.y / (0.02 + apart);
        shafts += weight * textureLoad(half_shafts, at, 0);
        total += weight;
    }
    return shafts / total;
}
