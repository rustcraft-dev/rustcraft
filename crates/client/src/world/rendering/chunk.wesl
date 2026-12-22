// The chunks are drawn with the block textures, the layers of a texture array: `uv_b.x` is the
// index of the texture of a face in `block_textures`, and `uv` the place in it. A face that spans
// several blocks has its `uv` go past 1, and the texture repeats across it. `uv_b.y` says how the
// face is coloured and how it sways (`Colouring::code` in `meshing.rs`): the colour map that
// colours it from the climate of its column, if any (`BiomeTint`), the colour it takes otherwise
// (`FaceColor`), the sway (`Sway`), and one more than the index of the texture drawn over the
// face, if any: the colour then goes to that overlay only. Both come as fractions of 65535 (`TILE`
// in `meshing.rs`).
//
// The vertex colour is the light of the vertex (`LIGHT` in `meshing.rs`): the light levels of
// the sky and of the blocks, and the ambient occlusion. The light of the sky dims what Bevy's
// sun, moon and ambient light give, so that a cave is dark, and the light of the blocks adds
// to it.

import bevy_pbr::render::pbr_functions::alpha_discard;
import bevy_pbr::render::{mesh_functions, view_transformations::position_world_to_clip};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{Vertex, VertexOutput, FragmentOutput},
    render::{
        pbr_bindings,
        pbr_prepass_functions,
        pbr_functions::prepare_world_normal,
        pbr_types,
    },
};
@if(PREPASS_PIPELINE)
import bevy_render::globals::Globals;
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput},
    pbr_bindings,
    mesh_view_bindings::{
        globals, lights, view,
    },
    pbr_functions::{
        apply_pbr_lighting, main_pass_post_lighting_processing, calculate_view,
        prepare_world_normal,
    },
    pbr_types::{
        PbrInput, pbr_input_new, STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT,
        STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    },
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT,
    shadows::fetch_directional_shadow,
    view_transformations::{
        position_world_to_ndc, position_world_to_view, position_ndc_to_world, ndc_to_uv,
        uv_to_ndc, position_ndc_to_view,
    },
};
@if(!PREPASS_PIPELINE && VIEW_TRANSMISSION_TEXTURE)
import bevy_pbr::render::mesh_view_bindings::{view_transmission_texture, view_transmission_sampler};
@if(!PREPASS_PIPELINE && DISTANCE_FOG)
import bevy_pbr::render::mesh_view_bindings::fog;
@if(!PREPASS_PIPELINE)
import package::world::rendering::sky::{
    sky_radiance, has_sky, horizon_direction, overcast_sky, through_the_dust, weather,
    biome_sky_tint, cloud_shade,
};
@if(!PREPASS_PIPELINE)
import package::world::rendering::weather::FLASH_COLOR;
@if(!PREPASS_PIPELINE && DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;
@if(!PREPASS_PIPELINE && LOAD_PREPASS_NORMALS)
import bevy_pbr::prepass::utils::prepass_normal;
@if(!PREPASS_PIPELINE && SCREEN_SPACE_AMBIENT_OCCLUSION)
import bevy_pbr::{
    render::{
        pbr_lighting::perceptualRoughnessToRoughness,
        mesh_view_bindings::screen_space_ambient_occlusion_texture,
    },
    ssao::utils::ssao_multibounce,
};
@if(!PREPASS_PIPELINE && SEA_SHEET)
import package::world::sea::swell;

@if(ROUND)
import package::world::chart;
@if(ROUND && PREPASS_PIPELINE)
import bevy_pbr::render::mesh_view_bindings::view;

// What a chunk of a round world is drawn from: bent onto the ball (`chart.wesl`), with where it is
// on the flat land of the map, the sheet of its face unfolded beside the camera's.
@if(ROUND && !PREPASS_PIPELINE)
struct RoundOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) uv_b: vec2<f32>,
    @location(5) color: vec4<f32>,
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    @location(6) @interpolate(flat) instance_index: u32,
    @location(8) flat_position: vec3<f32>,
    @location(9) flat_normal: vec3<f32>,
}
@if(ROUND && !PREPASS_PIPELINE)
var<private> round_position: vec3<f32>;
@if(ROUND && !PREPASS_PIPELINE)
var<private> round_normal: vec3<f32>;

// Bound to the prepass too, where `mesh_view_bindings` has other bindings
@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> globals: Globals;

// For each texture: its first layer, its number of frames, how long a frame is shown in
// twentieths of a second, and whether a frame fades into the next in the lowest bit of `w`,
// with how its surface takes the rain over it (`WetSurface`). Keep the length in sync with
// `MAX_TILES`.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> block_textures: array<vec4<u32>, 1023>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var block_layers: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var block_sampler: sampler;
// The climate of the columns around the player, wrapped around (`climate.rs`): their place on
// the colour maps from the bottom right corner, the temperature in red and the downfall times
// the temperature in green, blended across biomes, what falls on it in blue (`PrecipitationKind`)
// and an alpha of 0 where it is not known yet.
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var climate_map: texture_2d<f32>;
// The colours of the grass and of the leaves by climate, read as Minecraft reads its own.
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var grass_colors: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var foliage_colors: texture_2d<f32>;

// `ChunkShading` in `materials.rs`
struct ChunkShading {
    // The colours of `FaceColor`, by index
    palette: array<vec4<f32>, 4>,
    // How bright the full light of the blocks is, as an ambient light
    block_light: f32,
    // `EFFECT_SWAY` and `EFFECT_WATER`
    effects: u32,
    // 1 for the material of the liquids
    liquid: u32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var<uniform> shading: ChunkShading;
// At 107, the weather of the sky, `weather` of `package::world::rendering::sky`
// The height at which the rain stops in each column around the camera, wrapped around
// (`occlusion.rs`)
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var occlusion_map: texture_2d<f32>;
// Where the players holding a light, such as a torch, are in `xyz`, and its level in `w`: the
// first `count` only (`HeldLightsShading` in `held_lights.rs`). Keep the length in sync with
// `MAX_HELD_LIGHTS`. A field named `lights` would not do: naga_oil takes it for the lights of the
// view.
// Then the colours of the light of the blocks around the camera, from the block `hues_corner`
// (`light_hues.rs`). Then the holds of the vehicles, where no water is drawn (`DryHold` in
// `vehicles/holds.rs`, five vectors each), the first `hold_count` only. Then the look of the
// chunks, which changes in play (`ChunkLook` in `materials.rs`).
struct HeldLights {
    sources: array<vec4<f32>, 8>,
    count: u32,
    hues_corner: vec4<i32>,
    holds: array<vec4<f32>, 40>,
    hold_count: u32,
    look: ChunkLook,
    hues: array<u32>,
}
// `ChunkLook` in `materials.rs`
struct ChunkLook {
    // The light of what nothing lights, as a factor of a cave's per channel, and the tint of
    // the light of the blocks: the zone's around the camera (`zone_look.rs`)
    dark_light: vec4<f32>,
    block_tint: vec4<f32>,
    // From 0 to 1, how much the dim light is brightened
    brightness: f32,
    // From 0 to 1, how much night vision lights what is dark (`EffectKind::NightVision`)
    night_vision: f32,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var<storage, read> held_lights: HeldLights;
// How the veil around the camera shades what lies under it, `VeilShading` in `clouds/veil.rs`,
// and its shade map: how thick its clouds are along the light over each column, and the shade
// of the rock (`shade_map` in `veil.wesl`)
struct VeilShading {
    area: vec4<f32>,
    heights: vec4<f32>,
    light: vec4<f32>,
    shade: vec4<f32>,
    under: vec4<f32>,
    tint: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var<storage, read> veil_shading: VeilShading;
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var veil_shade_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(112) var veil_shade_sampler: sampler;
// The tint of the water of the columns around the player, wrapped around as the climate map
// (`climate.rs`): its colour, and how strong it is in alpha, 0 where nothing tints it. Of one
// texel, which tints nothing, in a world whose biomes do not tint their water.
@group(constants::MATERIAL_BIND_GROUP) @binding(113) var water_map: texture_2d<f32>;
// The sea map of the columns around the player, wrapped around as the climate map
// (`sea_map.rs`): the blocks of water over the floor in red, how far the shore is in green, plus
// `SEA_OPEN` where the column is the open sea, which the sea sheet is drawn over, and the height
// of the surface plus `SEA_SURFACE_OFFSET` in blue (high byte) and alpha (low byte), all 0 where
// the column is not known.
@group(constants::MATERIAL_BIND_GROUP) @binding(116) var sea_map: texture_2d<f32>;

// The values of `BiomeTint::index`
const BIOME_TINT_GRASS: u32 = 1u;
const BIOME_TINT_FOLIAGE: u32 = 2u;
// The values of `Sway::index`
const SWAY_WHOLE: u32 = 1u;
const SWAY_TOP: u32 = 2u;
// The sway no block has, of the vertices of the sea sheet (`SEA_SWAY` in `world/sea`)
const SWAY_SEA: u32 = 3u;
// Whether the pipeline draws the liquids (`SEA_SHEET`, set from `shading.liquid`): a constant, so
// that the compiler drops the code of the liquids from the solid faces, and their registers
@if(SEA_SHEET)
const LIQUID: bool = true;
@if(!SEA_SHEET)
const LIQUID: bool = false;
// The bits of `ChunkShading::effects`
const EFFECT_SWAY: u32 = 1u;
const EFFECT_WATER: u32 = 2u;
// `EFFECT_SSR` in `shaders.rs`: the water reflects the screen and refracts what lies under it
const EFFECT_SSR: u32 = 4u;
// The highest light level, `MAX_LIGHT`
const MAX_LIGHT: f32 = 15.0;
// The colour of the light of the blocks, as of a flame
const BLOCK_LIGHT_COLOR: vec3<f32> = vec3(1.0, 0.82, 0.6);
// The colour of the sky, `SKY_COLOR` in `underwater.rs`, in linear values: what the water
// reflects
const SKY_COLOR: vec3<f32> = vec3(0.178, 0.346, 0.474);
// How much of its blue the water loses under a full overcast
const WATER_GREYING: f32 = 0.6;
// Under a veil, what is left of each channel of the water's colour, a deep teal, and how
// bright the underside of its clouds is in the water, over the sky they hide
const VEIL_WATER: vec3<f32> = vec3(0.45, 0.6, 0.12);
const VEIL_WATER_SKY: f32 = 0.45;
// How much of the light of the clouds a side under a veil gets, as a share of a top's (an
// underside gets as much less again)
const VEIL_SKY_SIDE: f32 = 0.7;
// The brightness of the ambient light at noon, `DAY_AMBIENT` in `graphics.rs`: when the water
// reflects the sky as bright as it is drawn
const DAY_AMBIENT: f32 = 400.0;
// The light of a face that neither the sky nor the blocks light, `CAVE_LIGHT` in `graphics.rs`:
// as bright by night as by day, so that a cave is dark but its walls can be made out (#195). Its
// colour, a little cold, as of the dark.
const CAVE_LIGHT: f32 = DAY_AMBIENT;
const CAVE_LIGHT_COLOR: vec3<f32> = vec3(0.85, 0.9, 1.0);
// The rings the rain makes on the water: the side of the cell of each, in blocks, how long one
// lives, in seconds, and how far it spreads, in blocks
const RIPPLE_CELL: f32 = 0.55;
const RIPPLE_LIFE: f32 = 0.8;
const RIPPLE_REACH: f32 = 0.3;
// `SNOW_LINE` of the generation, in `shared`: above it, the rain is snow
const SNOW_LINE: f32 = 122.0;
// The values of `WetSurface` in `materials.rs`, in the bits of `w` over the first in the
// table of the textures
const SURFACE_SOIL: u32 = 1u;
const SURFACE_POROUS: u32 = 2u;
const SURFACE_FOLIAGE: u32 = 3u;
const SURFACE_DRY: u32 = 4u;
const SURFACE_GRASS: u32 = 5u;
// The bit of `w` in the table of the textures of a texture that glows (`GLOW_BIT` in
// `materials.rs`): molten rock and flames, brighter than the full light of the blocks
const GLOW_BIT: u32 = 16u;
// The bit of a texture whose bright parts shine (`SHINE_BIT`): crystals, glowing mushrooms, and
// how much brighter than the full light of the blocks they are, from how bright in the texture
const SHINE_BIT: u32 = 32u;
const SHINE_GAIN: f32 = 1.5;
const SHINE_FROM: vec2<f32> = vec2(0.22, 0.85);
// The bit of the texture of the lava, drawn by `lava_surface` (`MOLTEN_BIT`)
const MOLTEN_BIT: u32 = 64u;
// The grid of the colours of the light, `CELL` and `GRID` in `light_hues.rs`
const HUE_CELL: f32 = 4.0;
const HUE_GRID: vec3<i32> = vec3(32, 20, 32);
// How bright the faces that look along x, along z and down are under the light of the blocks and
// in the dark of a cave, where nothing else tells them from a top
const CAVE_SIDES: vec3<f32> = vec3(0.8, 0.9, 0.7);
// How much the light of coloured blocks tints and brightens the dark around them
const DARK_HUE: f32 = 0.75;
const DARK_LIFT: f32 = 1.1;
// How much brighter than the full light of the blocks a glowing texture is: over 1, the bloom
// of the shaders spreads it
const GLOW_GAIN: f32 = 2.6;
// How far from the camera, along x or z, the occlusion map surely holds the columns: the chunk
// columns within `REACH` - 1 of the camera's
const MAP_REACH: f32 = 48.0;
// How much of the light a wet surface and the water of a puddle reflect, seen from above
const WET_F0: f32 = 0.02;
// The width of the hollows the puddles gather in, in blocks, and the most of the ground they
// cover, at the most for the hard surfaces
const PUDDLE_SCALE: f32 = 2.8;
const PUDDLE_COVER: f32 = 0.42;
// How much darker the ground is seen through the water of a puddle
const PUDDLE_DARKEN: f32 = 0.55;
// The exposure the lights of the game were made for, `Exposure::BLENDER` (an EV100 of 9.7):
// the light of the blocks is as bright on screen whatever the exposure of the shaders
const BASE_EXPOSURE: f32 = 1.0 / (1.2 * 831.7464);

// How long the game has been drawing, in seconds, which plays the animated textures and sways
// the plants.
fn seconds() -> f32 {
    return globals.time;
}

// How a face is coloured and how it sways, from `uv_b.y`.
struct Colouring {
    biome_tint: u32,
    color: u32,
    sway: u32,
    // One more than the overlay, 0 for none
    overlay: u32,
}

// The index in `uv_b`, from a fraction of 65535. It is rounded, as interpolating it may stray
// from it, if by little.
fn index_of(fraction: f32) -> u32 {
    return u32(round(fraction * 65535.0));
}

fn colouring_of(uv_b: vec2<f32>) -> Colouring {
    let code = index_of(uv_b.y);
    return Colouring(code & 3u, (code >> 2u) & 3u, (code >> 4u) & 3u, code >> 6u);
}

// How far the point `at` of a face that sways as `sway` moves in the wind, in blocks: the waves
// cross the world in gusts, alike at a point whatever face it is a corner of, so that faces that
// meet never part. A plant sways by its top, the top of its texture, rooted below.
fn sway_offset(sway: u32, uv: vec2<f32>, at: vec3<f32>) -> vec3<f32> {
    return sway_offset_at(sway, uv, at, seconds());
}

// `sway_offset` at the time `time`: the motion vectors compare it with the frame before.
fn sway_offset_at(sway: u32, uv: vec2<f32>, at: vec3<f32>, time: f32) -> vec3<f32> {
    if sway == 0u || sway == SWAY_SEA || (shading.effects & EFFECT_SWAY) == 0u {
        return vec3(0.0);
    }
    let gust = 0.6 + 0.4 * sin(time * 0.37 + (at.x + at.z) * 0.031);
    let wave = vec2(
        sin(time * 1.7 + at.x * 0.37 + at.y * 0.21 + at.z * 0.13),
        sin(time * 1.3 + at.z * 0.37 + at.y * 0.17 + at.x * 0.19),
    );
    var reach = 0.04;
    if sway == SWAY_TOP {
        reach = select(0.0, 0.12, uv.y < 0.5);
    }
    return vec3(wave.x, 0.0, wave.y) * reach * gust;
}

// What the vertex shader reads of a vertex: Bevy's attributes, or the packed vertex of the solid
// faces of a group (`PACKED` in `meshing.rs`), unpacked into what they would be.
struct ChunkVertex {
    instance_index: u32,
    position: vec3<f32>,
    normal: vec3<f32>,
    uv: vec2<f32>,
    uv_b: vec2<f32>,
    color: vec4<f32>,
}

@if(ROUND) {
@if(!PREPASS_PIPELINE) {
alias ChunkOutput = RoundOutput;
} @else {
alias ChunkOutput = VertexOutput;
}
} @else {
alias ChunkOutput = VertexOutput;
}

@if(PACKED_VERTEX) {
struct PackedVertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) packed: vec4<u32>,
}

// The normal packed in 14 bits, octahedral (`pack_normal` in `meshing.rs`).
fn unpack_normal(code: u32) -> vec3<f32> {
    let folded = (vec2<f32>(f32(code & 127u), f32((code >> 7u) & 127u)) - 63.0) / 63.0;
    var n = vec3(folded, 1.0 - abs(folded.x) - abs(folded.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}

// The bits of `pack_vertex`.
@vertex
fn vertex(packed: PackedVertex) -> ChunkOutput {
    let w = packed.packed;
    var vertex: ChunkVertex;
    vertex.instance_index = packed.instance_index;
    vertex.position = vec3(
        f32(w.x & 0x3fffu), f32((w.x >> 14u) & 0x3fffu), f32(w.y & 0x3fffu),
    ) / 256.0 - 16.0;
    vertex.normal = unpack_normal(w.w);
    vertex.uv = vec2(f32(w.z & 0x3fffu), f32((w.z >> 14u) & 0x3fffu)) / 1024.0;
    let texture = (w.x >> 30u) | ((w.y >> 30u) << 2u) | ((w.z >> 28u) << 4u)
        | ((w.w >> 30u) << 8u);
    vertex.uv_b = vec2(f32(texture), f32((w.w >> 14u) & 0xffffu)) / 65535.0;
    vertex.color = vec4(
        f32((w.y >> 14u) & 255u) / 255.0,
        f32((w.y >> 22u) & 255u) / 255.0,
        f32(((w.x >> 28u) & 3u) * 85u) / 255.0,
        1.0,
    );
    return chunk_vertex(vertex);
}
} @else {
@vertex
fn vertex(in: Vertex) -> ChunkOutput {
    var vertex: ChunkVertex;
    vertex.instance_index = in.instance_index;
    vertex.position = in.position;
@if(VERTEX_NORMALS) {
    vertex.normal = in.normal;
}
@if(VERTEX_UVS_A) {
    vertex.uv = in.uv;
}
@if(VERTEX_UVS_B) {
    vertex.uv_b = in.uv_b;
}
@if(VERTEX_COLORS) {
    vertex.color = in.color;
}
    return chunk_vertex(vertex);
}
}

@if(SEA_SHEET) {
@if(!PREPASS_PIPELINE) {
// The sea sheet (`world/sea`), drawn with the liquids: `weather.sea` holds where the camera is on
// the flat land, along x and z, the radius of the sheet around it, 0 while it is not drawn, and
// the time of the swell; `weather.swell` the wind over the sea, the height of the sea at rest, and
// the way along x and z the vertices are moved on the ball of a round world.

// The depth of the sea in the column `column` of the maps around the player, less than 0 where it
// is not the open sea (`SeaColumn::open`).
fn sea_depth_at(column: vec2<f32>) -> f32 {
    let sea = sea_column(column);
    return select(-1.0, sea.depth, sea.open);
}

// The column of the maps around the player of the point `at` of the flat land.
fn sea_map_column(at: vec2<f32>) -> vec2<f32> {
    return floor(sea_map_point(at));
}

// The point of the maps around the player of the point `at` of the flat land.
fn sea_map_point(at: vec2<f32>) -> vec2<f32> {
@if(ROUND) {
    return chart::home(vec3(at.x, 0.0, at.y)).xz;
} @else {
    return at;
}
}

// Whether the sheet is drawn over the column `column` of the flat land: the sea, within its
// radius. The top faces of the sea are not drawn there.
fn under_the_sheet(column: vec2<f32>) -> bool {
    return weather.sea.z > 0.0 && distance(column + 0.5, weather.sea.xy) < weather.sea.z
        && sea_depth_at(sea_map_column(column + 0.5)) >= 0.0;
}

// How far the swell moves the point of the sheet resting at `rest` of the flat land, along x, up
// and along z, and in `w` the share of the swell it takes: less over shallow water, none toward
// the rim of the sheet, where it meets the flat faces beyond.
fn sea_moved(rest: vec2<f32>) -> vec4<f32> {
    let off = rest - weather.sea.xy;
    let rim = 1.0 - smoothstep(0.7, 0.95, length(off) / max(weather.sea.z, 1.0));
    let depth = max(sea_depth_at(sea_map_column(rest)), 0.0);
    let share = rim * swell::swell_shoaling(depth);
    // the cells of the rings of the sheet grow with the distance from its middle (`sheet_mesh`)
    let cell = max(0.5, max(abs(off.x), abs(off.y)) / 16.0);
    let amplitude = swell::swell_amplitude(weather.swell.x) * share;
    return vec4(swell::swell_offset(rest, weather.sea.w, amplitude, cell), share);
}

// `sea_moved` of the vertex of the sheet resting at `rest`, `stitch` the way to the two beside it
// on the edge of a coarser ring (`UV_0` of `sheet_mesh`), whose mean it takes: no crack opens.
fn sea_vertex(rest: vec2<f32>, stitch: vec2<f32>) -> vec4<f32> {
    if any(stitch != vec2(0.0)) {
        return 0.5 * (sea_moved(rest - stitch) + sea_moved(rest + stitch));
    }
    return sea_moved(rest);
}

// The normal `ripples` of the small waves, on the swell over the point at rest `rest` of the
// sheet, which takes `share` of it there; `footprint` the blocks a pixel spans.
fn on_the_swell(ripples: vec3<f32>, rest: vec2<f32>, share: f32, footprint: f32) -> vec3<f32> {
    let amplitude = swell::swell_amplitude(weather.swell.x) * share;
    let swell_n = swell::swell_normal(rest, weather.sea.w, amplitude, footprint);
    let slope = ripples.xz / ripples.y + swell_n.xz / swell_n.y;
    return normalize(vec3(slope.x, 1.0, slope.y));
}

// The foam of the sea (L3 of `docs/rfcs/living-sea.md`): the surf along the shore and around
// every block standing out of the sea, the whitecaps of a windy sea and the wakes of the boats and
// the swimmers, on the top faces of the open sea and on the sheet, drawn in the pixels of the
// blocks. `swell::surf`, `whitecaps` and `wake` mirror `shared::sea`.

// The pixels of a block along a side: the foam lies on the grid of the block textures
const FOAM_PIXELS: f32 = 16.0;
// `SHORE_REACH` in `sea_map.rs`: a column not known yet is as far from the shore
const SEA_SHORE_REACH: f32 = 16.0;
// `WAKE_POINTS` in `world/sea/wakes.rs`, the length of `weather.wakes`
const WAKE_POINTS: u32 = 24u;

// How far the column `column` of the maps lies from the shore, in blocks.
fn shore_of(column: vec2<f32>) -> f32 {
    let sea = sea_column(column);
    return select(SEA_SHORE_REACH, sea.shore, sea.known);
}

// How far the point `p` of the maps lies from the waterline, in blocks: the distances to the
// shore of the four columns around it, blended, 0 at the edge of the land.
fn shore_distance(p: vec2<f32>) -> f32 {
    let q = p - 0.5;
    let c = floor(q);
    let f = q - c;
    let near = mix(shore_of(c), shore_of(c + vec2(1.0, 0.0)), f.x);
    let far = mix(shore_of(c + vec2(0.0, 1.0)), shore_of(c + vec2(1.0, 1.0)), f.x);
    return max(mix(near, far, f.y) - 0.5, 0.0);
}

// The lace of foam covering `cover` of the surface at `at`: a web of thin lines along the ridges
// of a noise, which thicken into a sheet of white as `cover` grows, on the pixels of the blocks,
// stirring slowly; far off, where a pixel of the screen spans `footprint` blocks and those of the
// blocks are too small to be told apart, their mean.
fn foam_lace(at: vec2<f32>, cover: f32, seconds: f32, footprint: f32) -> f32 {
    if cover <= 0.0 {
        return 0.0;
    }
    let pixel = (floor(at * FOAM_PIXELS) + 0.5) / FOAM_PIXELS;
    // back and forth over the loop of the swell, with no jump when it wraps around
    let turn = swell::TAU * seconds / swell::SWELL_LOOP;
    let stir = vec2(sin(turn * 7.0), cos(turn * 5.0)) * 0.6;
    let ridge = 1.0 - 2.0 * abs(value_noise(pixel * 1.4 + stir) - 0.5);
    let web = 0.75 * ridge + 0.25 * value_noise(pixel * 4.3 - stir.yx * 1.7);
    // (most of the web lies over 0.3: spread over the whole of 0 to 1)
    let lace = select(0.0, 1.0, smoothstep(0.3, 1.0, web) > 1.0 - cover);
    return mix(lace, cover * 0.8, smoothstep(0.08, 0.4, footprint));
}

// How much of the top of the sea at `at` of the flat land is foam, from 0 to 1, a pixel of the
// screen spanning `footprint` blocks there: none but on the open sea (`SeaColumn::open`).
fn sea_foam(at: vec2<f32>, footprint: f32) -> f32 {
    let p = sea_map_point(at);
    let column = sea_column(floor(p));
    if !column.open {
        return 0.0;
    }
    let seconds = weather.sea.w;
    let wind = weather.swell.x;
    var cover = 0.0;
    if column.shore <= swell::SURF_REACH_STORM + swell::SURF_TRAIL + 1.0 {
        let phase = swell::surf_phase(at, seconds);
        cover = swell::surf(phase, shore_distance(p), column.depth, wind);
    }
    sea_storm = smoothstep(swell::STORM_WIND, 1.0, wind);
    if wind > swell::WHITECAP_WIND {
        // the height of the swell there, as a share of its whole height; a crest breaks here and
        // there along its length, not all of it, and all along it in a gale
        let crest = swell::swell_offset(at, seconds, 1.0, footprint).y;
        let spread = 0.2 * sea_storm;
        let breaking = smoothstep(0.3 - spread, 0.7 - spread, value_noise(at / 7.0));
        let deep = smoothstep(2.0, 6.0, column.depth);
        cover = max(cover, swell::whitecaps(crest, wind) * breaking * deep);
        // in a gale the wind tears the foam off the crests into streaks along its way
        if sea_storm > 0.0 {
            cover = max(cover, foam_streaks(at) * sea_storm * deep);
        }
    }
    // the points come first, the newest first (`Wakes::shading`)
    var wake = 0.0;
    for (var i = 0u; i < WAKE_POINTS; i++) {
        let point = weather.wakes[i];
        if point.w <= 0.0 {
            break;
        }
        wake = max(wake, swell::wake(distance(at, point.xy), point.z, point.w));
    }
    sea_wake = wake;
    return foam_lace(at, max(cover, wake), seconds, footprint);
}

// How much of the foam of the top of the sea last shaded (`sea_foam`) is a wake, from 0 to 1.
var<private> sea_wake: f32 = 0.0;

// How much of a storm blows over the top of the open sea last shaded (`sea_foam`), from 0 to 1:
// none under `swell::STORM_WIND`, all in the strongest. It darkens the water (`STORM_DARKEN`).
var<private> sea_storm: f32 = 0.0;
// How much of its light the water loses in the strongest storm, under the sky's grey
const STORM_DARKEN: f32 = 0.35;

// The streaks of foam a gale draws along its way over the sea at `at` (the way the longest wave
// runs, `swell::SWELL_WAVE_0`), from 0 to 1: long thin lines, broken here and there.
fn foam_streaks(at: vec2<f32>) -> f32 {
    let along_wind = swell::SWELL_WAVE_0.xy;
    let along = dot(at, along_wind);
    let across = dot(at, vec2(-along_wind.y, along_wind.x));
    let line = 1.0 - 2.0 * abs(value_noise(vec2(along / 16.0, across * 0.7)) - 0.5);
    let broken = smoothstep(0.35, 0.65, value_noise(vec2(along / 9.0, across / 3.0) + 31.0));
    return smoothstep(0.86, 0.97, line) * broken * 0.8;
}

// The plankton that glows at night (L6 of `docs/rfcs/living-sea.md`): stirred by the surf, the
// whitecaps and the wakes, it lights their foam a faint blue-green, wherever the water is not cold;
// in a wake, it sparkles. Its colour, how bright the foam and the sparks glow as a share of the
// full light of the blocks, and the share of the pixels of a wake that sparkle at a time.
const PLANKTON_COLOR: vec3<f32> = vec3(0.12, 0.85, 0.78);
const PLANKTON_GLOW: f32 = 0.45;
const PLANKTON_SPARK: f32 = 2.2;
const PLANKTON_SPARKS: f32 = 0.06;

// The light of the plankton in the foam covering `foam` of the top of the sea at `at` of the flat
// land, from the column `column` of the maps, a pixel of the screen spanning `footprint` blocks
// there: none by day, nor in cold water (the temperature of the climate map).
fn plankton_light(at: vec2<f32>, column: vec2<f32>, foam: f32, footprint: f32) -> vec3<f32> {
    let night = 1.0 - smoothstep(-0.12, 0.06, weather.sun.z);
    if night <= 0.0 || max(foam, sea_wake) <= 0.0 {
        return vec3(0.0);
    }
    let size = vec2<f32>(textureDimensions(climate_map));
    let climate = textureLoad(climate_map, vec2<i32>(column - size * floor(column / size)), 0);
    let warm = select(1.0, smoothstep(0.15, 0.4, climate.r), climate.a > 0.0);
    if warm <= 0.0 {
        return vec3(0.0);
    }
    // the sparks of a wake: pixels of the blocks that flash and go out, fewer seen from afar
    let pixel = floor(at * FOAM_PIXELS);
    let flash = floor(seconds() * 7.0);
    let spark = hash4(pixel + flash * vec2(17.0, 31.0));
    let lit = step(1.0 - PLANKTON_SPARKS * sea_wake, spark.x) * (1.0 - smoothstep(0.05, 0.2, footprint));
    let glow = PLANKTON_GLOW * foam + PLANKTON_SPARK * lit * (0.5 + 0.5 * spark.y);
    return PLANKTON_COLOR * glow * night * warm * shading.block_light * BASE_EXPOSURE;
}
}
}

// What `bevy_pbr::mesh` and `bevy_pbr::prepass` do, for meshes that are neither skinned nor
// morphed, with the plants swaying: the shadows sway with them.
fn chunk_vertex(input: ChunkVertex) -> ChunkOutput {
    var vertex = input;
    var out: ChunkOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    var world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(vertex.position, 1.0),
    );
@if(SEA_SHEET) {
@if(!PREPASS_PIPELINE) {
    // The sea sheet rides the swell, from where it rests on the flat land
    let sea_sheet = colouring_of(vertex.uv_b).sway == SWAY_SEA;
    var sea_rest = world_position.xz;
    var sea_share = 0.0;
    if sea_sheet {
@if(ROUND) {
        let sea_tag = mesh_functions::get_tag(vertex.instance_index);
        var unfold = vec2(1.0, 0.0);
        if sea_tag != 0u {
            // its tag places it from a step under its origin (`SeaSheet::shift`)
            vertex.position += vec3(weather.swell.z, 0.0, weather.swell.w);
            let on = chart::on_sheet(sea_tag, vertex.position);
            sea_rest = chart::unfolded(on).xz;
            unfold = chart::charts[on.slot].unfold[on.face].xy;
        }
}
        let moved = sea_vertex(sea_rest, vertex.uv);
        sea_share = moved.w;
        var shift = moved.xz;
@if(ROUND) {
        // back from the flat land to the sheet of the map the vertex is placed on
        shift = chart::quarter(vec2(unfold.x, -unfold.y), shift);
}
        vertex.position += vec3(shift.x, moved.y, shift.y);
        world_position = vec4(world_position.xyz + moved.xyz, 1.0);
    }
}
}
@if(VERTEX_UVS_A) {
@if(VERTEX_UVS_B) {
    let sway = colouring_of(vertex.uv_b).sway;
@if(ROUND) {
    // 0 for what its transform puts in the picture
    let tag = mesh_functions::get_tag(vertex.instance_index);
    let on_sheet = chart::on_sheet(tag, vertex.position);
    let still = chart::unfolded(on_sheet);
    let moved = still + sway_offset(sway, vertex.uv, still);
    var turn = mat3x3(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
    if tag != 0u {
        let drawn = chart::bent(chart::charts[on_sheet.slot].now, on_sheet);
        turn = drawn.turn;
        // (the wind sways a plant as much wherever it stands)
        world_position = vec4(drawn.position + moved - still, 1.0);
    }
} @else {
    world_position = vec4(world_position.xyz + sway_offset(sway, vertex.uv, world_position.xyz), 1.0);
}
}
}
    out.world_position = world_position;
    out.position = position_world_to_clip(world_position.xyz);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}

@if(VERTEX_UVS_A) {
    out.uv = vertex.uv;
}
@if(VERTEX_UVS_B) {
    out.uv_b = vertex.uv_b;
}

@if(PREPASS_PIPELINE) {
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS) {
@if(VERTEX_NORMALS) {
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex.instance_index);
@if(ROUND) {
    if tag != 0u {
        out.world_normal = normalize(turn * vertex.normal);
    }
}
}
}
@if(MOTION_VECTOR_PREPASS) {
    out.previous_world_position = mesh_functions::mesh_position_local_to_world(
        mesh_functions::get_previous_world_from_local(vertex.instance_index),
        vec4<f32>(vertex.position, 1.0),
    );
@if(VERTEX_UVS_A) {
@if(VERTEX_UVS_B) {
    // Where the plant swayed to in the frame before, for TAA
    let previous_sway = sway_offset_at(
        sway, vertex.uv, out.previous_world_position.xyz, seconds() - globals.delta_time,
    );
    out.previous_world_position = vec4(out.previous_world_position.xyz + previous_sway, 1.0);
@if(ROUND) {
    if tag != 0u {
        let was = chart::bent(chart::charts[on_sheet.slot].before, on_sheet).position;
        let swayed = sway_offset_at(sway, vertex.uv, still, seconds() - globals.delta_time);
        out.previous_world_position = vec4(was + swayed, 1.0);
    }
}
}
}
}
} @else {
@if(VERTEX_NORMALS) {
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex.instance_index);
}
@if(ROUND) {
    out.flat_position = world_position.xyz;
    out.flat_normal = out.world_normal;
    if tag != 0u {
        out.world_normal = normalize(turn * vertex.normal);
        out.flat_position = still;
        out.flat_normal = chart::unfolded_way(on_sheet, vertex.normal);
    }
}
}

@if(VERTEX_COLORS) {
    out.color = vertex.color;
}
@if(SEA_SHEET) {
@if(!PREPASS_PIPELINE) {
    // The sheet's texture lies on the flat land, and the fragments know the swell they take
    if sea_sheet {
@if(VERTEX_UVS_A) {
        out.uv = sea_rest;
}
@if(VERTEX_COLORS) {
        out.color.a = sea_share;
}
    }
}
}
@if(VERTEX_OUTPUT_INSTANCE_INDEX) {
    out.instance_index = vertex.instance_index;
}
@if(!ROUND) {
@if(VISIBILITY_RANGE_DITHER) {
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex.instance_index,
        world_from_local[3],
    );
}
}
    return out;
}

// The colour of the block texture `index` at `uv`, at its current frame. The layers have no
// mipmaps: sampling the first level is the same, and allowed where the control flow differs
// between fragments.
fn texture_color(index: u32, uv: vec2<f32>) -> vec4<f32> {
    let texture = block_textures[index];
    let frames = max(texture.y, 1u);
    // In frames since the start, at 20 frame times a second
    let progress = seconds() * 20.0 / f32(max(texture.z, 1u));
    let frame = u32(progress) % frames;
    let color = textureSampleLevel(block_layers, block_sampler, uv, texture.x + frame, 0.0);
    if (texture.w & 1u) == 0u || frames == 1u {
        return color;
    }
    let next = textureSampleLevel(block_layers, block_sampler, uv, texture.x + (frame + 1u) % frames, 0.0);
    return mix(color, next, fract(progress));
}

// The colour of the block texture of the face at `in`.
fn block_color(in: VertexOutput) -> vec4<f32> {
    return texture_color(index_of(in.uv_b.x), in.uv);
}

// `MAX_HOLDS` in `vehicles/holds.rs`
const MAX_HOLDS: u32 = 8u;

// Whether `at`, in the world, is in the hold of a vehicle: the water of the world that fills the
// cells a hull takes is not drawn there.
fn in_a_hold(at: vec3<f32>) -> bool {
    let point = vec4(at, 1.0);
    for (var i = 0u; i < min(held_lights.hold_count, MAX_HOLDS); i++) {
        let hold = i * 5u;
        let local = vec3(
            dot(held_lights.holds[hold], point),
            dot(held_lights.holds[hold + 1u], point),
            dot(held_lights.holds[hold + 2u], point),
        );
        if all(local >= held_lights.holds[hold + 3u].xyz) && all(local < held_lights.holds[hold + 4u].xyz) {
            return true;
        }
    }
    return false;
}

@if(PREPASS_PIPELINE) {

// The cutoff of `bevy_pbr::pbr_prepass_functions` for the blended alpha modes.
const PREMULTIPLIED_ALPHA_CUTOFF: f32 = 0.05;

// What `prepass_alpha_discard` does, with the colour of the block texture: the standard
// material has no texture of its own.
fn block_alpha_discard(in: VertexOutput) {
    if LIQUID && in_a_hold(in.world_position.xyz) {
        discard;
    }
@if(DISSOLVES) {
    // the shadows are those of the whole land: only they are seen without perspective
    if view.clip_from_view[3][3] == 0.0
        && chart::dissolved(in.world_position.xyz, view.world_position) {
        discard;
    }
}
@if(MAY_DISCARD) {
    let alpha = pbr_bindings::material.base_color.a * block_color(in).a;
    let alpha_mode = pbr_bindings::material.flags & pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_RESERVED_BITS;
    // Alpha to coverage falls back to the mask without MSAA, as in `alpha_discard`
    if alpha_mode == pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_MASK
        || alpha_mode == pbr_types::STANDARD_MATERIAL_FLAGS_ALPHA_MODE_ALPHA_TO_COVERAGE {
        if alpha < pbr_bindings::material.alpha_cutoff {
            discard;
        }
    } else if alpha < PREMULTIPLIED_ALPHA_CUTOFF {
        discard;
    }
}
}

// What `bevy_pbr::pbr_prepass` does, with the block textures
@if(PREPASS_FRAGMENT) {
@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    block_alpha_discard(in);

    var out: FragmentOutput;
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.frag_depth = in.unclipped_depth;
}
@if(NORMAL_PREPASS) {
    out.normal = vec4(prepare_world_normal(in.world_normal, false, is_front) * 0.5 + vec3(0.5), 1.0);
}
@if(MOTION_VECTOR_PREPASS) {
    out.motion_vector = pbr_prepass_functions::calculate_motion_vector(
        in.world_position,
        in.previous_world_position,
    );
}
    return out;
}
} @else {
@fragment
fn fragment(in: VertexOutput) {
    block_alpha_discard(in);
}
}

} @else {

// Where the face at `in` is on the flat land of the map, and its normal there: where it is drawn,
// but in a round world. What is told by the column or the height of a block is read by them.
fn flat_position(in: VertexOutput) -> vec3<f32> {
@if(ROUND) {
    return round_position;
} @else {
    return in.world_position.xyz;
}
}

fn flat_normal(in: VertexOutput) -> vec3<f32> {
@if(ROUND) {
    return round_normal;
} @else {
    return in.world_normal;
}
}

// The way `way` of that land as it is drawn, at a face turned up; the lean of the others is not
// worth telling.
fn drawn_way(in: VertexOutput, way: vec3<f32>) -> vec3<f32> {
@if(ROUND) {
    if round_normal.y < 0.5 {
        return way;
    }
    // the shortest turn from +y to the normal
    let up = in.world_normal;
    let axis = vec3(up.z, 0.0, -up.x);
    return way * up.y + cross(axis, way) + axis * dot(axis, way) / (1.0 + up.y);
} @else {
    return way;
}
}

// The way `way` of that land on the maps wrapped around the player (the climate, the rain), and
// where the face at `in` is on them: the same, but in a round world (`WorldChart::home`).
fn map_way(way: vec3<f32>) -> vec3<f32> {
@if(ROUND) {
    return chart::home_way(way);
} @else {
    return way;
}
}

fn map_position(in: VertexOutput) -> vec3<f32> {
@if(ROUND) {
    return chart::home(round_position);
} @else {
    return in.world_position.xyz;
}
}

// The column of the face at `in` on these maps, a little back from the face so that it is in the
// block: a point of a face on the side of a block is on the edge of its column.
fn map_column(in: VertexOutput) -> vec2<f32> {
    return floor(map_position(in).xz - map_way(flat_normal(in)).xz * 0.01);
}

// The way `way` of these maps as it is drawn at `in`.
fn drawn_map_way(in: VertexOutput, way: vec3<f32>) -> vec3<f32> {
@if(ROUND) {
    return drawn_way(in, chart::home_way_back(way));
} @else {
    return way;
}
}

// How far the face at `in` is from the camera, along x or z.
fn map_reach(in: VertexOutput) -> f32 {
    return max(
        abs(in.world_position.x - view.world_position.x),
        abs(in.world_position.z - view.world_position.z),
    );
}

// The colour at `at` of a colour map, from (0, 0) at its top left to (1, 1) at its bottom right.
fn colormap_color(colormap: texture_2d<f32>, at: vec2<f32>) -> vec3<f32> {
    let last = vec2<f32>(textureDimensions(colormap) - 1u);
    return textureLoad(colormap, vec2<i32>(round(at * last)), 0).rgb;
}

// The colour of the grass or of the leaves at `in`, from the climate of its column with the
// colour map `tint`, or `color` where the face has none or the climate is not known yet.
fn biome_color(in: VertexOutput, tint: u32, color: vec3<f32>) -> vec3<f32> {
    if tint != BIOME_TINT_GRASS && tint != BIOME_TINT_FOLIAGE {
        return color;
    }
    let column = map_column(in);
    let size = vec2<f32>(textureDimensions(climate_map));
    // Wrapped with `floor`: `%` on negative integers reads the wrong texels on some GPUs
    let texel = vec2<i32>(column - size * floor(column / size));
    let climate = textureLoad(climate_map, texel, 0);
    if climate.a == 0.0 {
        return color;
    }
    // As Minecraft: the hotter to the left, and up as the downfall grows, the more so the
    // hotter the climate
    let at = vec2(1.0 - climate.r, 1.0 - climate.g);
    if tint == BIOME_TINT_GRASS {
        return colormap_color(grass_colors, at);
    }
    return colormap_color(foliage_colors, at);
}

// `color`, the colour of the water at `in`, tinted by the biome of its column as the water map
// says: itself where nothing tints it.
fn water_tint(in: VertexOutput, color: vec3<f32>) -> vec3<f32> {
    let column = map_column(in);
    let size = vec2<f32>(textureDimensions(water_map));
    let tint = textureLoad(water_map, vec2<i32>(column - size * floor(column / size)), 0);
    if tint.a == 0.0 {
        return color;
    }
    return mix(color, tint.rgb, tint.a);
}

// `SURFACE_OFFSET` and `OPEN_SEA` in `sea_map.rs`
const SEA_SURFACE_OFFSET: f32 = 32768.0;
const SEA_OPEN: f32 = 128.0;
// How much of the light of the sky each block of water takes, per channel, on its way down: the
// red first, then the green, so that a floor a few blocks down is lit turquoise and one 30
// blocks down a dim blue (D5 of `docs/rfcs/living-sea.md`). The colour of the water seen from
// above without the screen's effects, from over its shallowest floor to over the deepest, as
// factors of its own (`sea_color`), and how many blocks of it take half of what lies under it.
const SEA_ABSORB: vec3<f32> = vec3(0.12, 0.06, 0.03);
const SEA_SHALLOW: vec3<f32> = vec3(0.5, 2.2, 0.9);
const SEA_DEEP: vec3<f32> = vec3(0.35, 0.42, 0.55);
const SEA_HALF_DEPTH: f32 = 6.0;

// A column of the sea map: the height of its surface, the blocks of water over its floor, how
// far it lies from the shore, whether it is known, and whether it is the open sea: the sea at its
// height, open to the sky.
struct SeaColumn {
    surface: f32,
    depth: f32,
    shore: f32,
    known: bool,
    open: bool,
}

// The column `column` of the sea map.
fn sea_column(column: vec2<f32>) -> SeaColumn {
    let size = vec2<f32>(textureDimensions(sea_map));
    let texel = round(textureLoad(sea_map, vec2<i32>(column - size * floor(column / size)), 0) * 255.0);
    var sea: SeaColumn;
    sea.depth = texel.r;
    sea.open = texel.g >= SEA_OPEN;
    sea.shore = select(texel.g, texel.g - SEA_OPEN, sea.open);
    sea.surface = texel.b * 256.0 + texel.a - SEA_SURFACE_OFFSET;
    sea.known = texel.b + texel.a > 0.0;
    return sea;
}

// The colour of the water at `in` seen from above where the screen is not read (no effects,
// or shaders too low for them), `color` its own: turquoise over a shallow floor, deep blue over
// a deep one, as its column of the sea map says; how much it hides what lies under it in `a`,
// from `alpha`, its own, more the deeper the water.
fn sea_color(in: VertexOutput, color: vec3<f32>, alpha: f32) -> vec4<f32> {
    let sea = sea_column(map_column(in));
    if !sea.known || sea.depth <= 0.0 {
        return vec4(color, alpha);
    }
    let deep = 1.0 - exp2(-sea.depth / SEA_HALF_DEPTH);
    return vec4(color * mix(SEA_SHALLOW, SEA_DEEP, deep), mix(alpha * 0.85, 1.0, deep * deep));
}

// How the sky lights a face under the water of the sea map (D5 of `docs/rfcs/living-sea.md`),
// `sky_level` the light level of the sky of its vertices, which loses a level a block of water:
// what is left of the light of the sky per channel at its depth under the surface, and the light
// level to light it by. A face open to the sky through the water of its column, from the floor
// up, takes the full light of the sky, dimmed by the water above it alone; one under a ledge,
// what of the sky reaches it around the ledge, the water it went through given back; one sealed
// from the sky, a cave under the floor, none. The column read is that of the cell in front of the
// face.
fn sea_light(in: VertexOutput, sky_level: f32) -> vec4<f32> {
    let p = map_position(in);
    let sea = sea_column(floor(p.xz + map_way(flat_normal(in)).xz * 0.5));
    let depth = sea.surface - p.y;
    if !sea.known || sea.depth <= 0.0 || depth <= 0.0 {
        return vec4(vec3(1.0), sky_level);
    }
    var level = 0.0;
    if p.y >= sea.surface - sea.depth - 0.01 {
        level = MAX_LIGHT;
        sea_open_depth = depth;
    } else if sky_level > 0.0 {
        level = min(sky_level + depth, MAX_LIGHT);
    }
    return vec4(exp(-SEA_ABSORB * depth), level);
}

// How deep under the surface the face being shaded lies, where the sky reaches it through the
// water of its column alone (`sea_light`), and -1 elsewhere: where the caustics are drawn.
var<private> sea_open_depth: f32 = -1.0;

// The caustics (L5 of `docs/rfcs/living-sea.md`): the waves of the surface gather the light of the
// sun into a moving net of bright lines on what lies under them, strongest in shallow clear water
// in the sun, blurred and faded as the water deepens. The side of a cell of the net, in blocks;
// the depth over which they fade; how much of the sun the lines gather, and how much the cells
// between them keep; the index of refraction of the water, by which the light under it is steeper.
const CAUSTIC_CELL: f32 = 1.7;
const CAUSTIC_FADE: f32 = 18.0;
const CAUSTIC_GATHER: f32 = 3.2;
const CAUSTIC_KEPT: f32 = 0.4;
const WATER_INDEX: f32 = 1.333;
// The pixels of a block along a side: the caustics lie on the grid of the block textures
const CAUSTIC_PIXELS: f32 = 16.0;
// The blocks a pixel of the screen spans from which the caustics are only their mean
const CAUSTIC_BLURRED: f32 = 0.25;

// The way toward the light `L` (out of the water) under its surface, of normal up: bent toward
// the vertical by the water.
fn under_the_surface(L: vec3<f32>) -> vec3<f32> {
    let across = L.xz / WATER_INDEX;
    return vec3(across.x, sqrt(max(1.0 - dot(across, across), 0.0)), across.y);
}

// How near the edge of the net of cells of a side of 1 the point `at` is, at the time `t`: the
// distance to the nearest point of its cells less that to the second nearest, 0 on the edges. Each
// cell's point circles about its middle at a pace of its own.
fn caustic_net(at: vec2<f32>, t: f32) -> f32 {
    let cell = floor(at);
    let f = at - cell;
    var nearest = 8.0;
    var second = 8.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let step = vec2(f32(x), f32(y));
            let r = hash4(cell + step);
            let turn = t * mix(0.5, 1.1, r.x) + 6.2832 * r.y;
            let to = step + 0.5 + 0.36 * vec2(sin(turn), cos(turn * 0.83 + r.z * 3.0)) - f;
            let d = dot(to, to);
            if d < nearest {
                second = nearest;
                nearest = d;
            } else if d < second {
                second = d;
            }
        }
    }
    return sqrt(second) - sqrt(nearest);
}

// How much of the sun the caustics give at `at` on the surface of the water above, from
// `CAUSTIC_KEPT` between the lines to more on them, about 1 on the mean: two nets crossing, in the
// pixels of the blocks, their lines wider the deeper the water (`depth`) and the mean far off,
// where a pixel of the screen spans `footprint` blocks.
fn caustics(at: vec2<f32>, depth: f32, footprint: f32) -> f32 {
    let t = seconds();
    let pixel = (floor(at * CAUSTIC_PIXELS) + 0.5) / CAUSTIC_PIXELS;
    let width = mix(0.07, 0.3, smoothstep(1.0, 18.0, depth));
    let a = 1.0 - smoothstep(0.0, width, caustic_net(pixel / CAUSTIC_CELL, t * 0.9));
    let b = 1.0 - smoothstep(0.0, width, caustic_net(pixel / (CAUSTIC_CELL * 0.71) + vec2(7.3, 2.1), t * 1.2));
    let lines = 0.6 * a + 0.4 * b + 0.8 * a * b;
    // (the lines cover about a fifth of the surface)
    let gathered = CAUSTIC_KEPT + CAUSTIC_GATHER * lines;
    return mix(gathered, 1.0, smoothstep(0.05, CAUSTIC_BLURRED, footprint));
}

// The light the caustics add to (or take from) the face at `in` of colour `color` and normal `N`,
// open to the sky through `depth` blocks of water (`sea_open_depth`), a pixel of the screen
// spanning `footprint` blocks there: the direct light of the sun, or of the moon, shadowed, times
// how far from the mean the caustics there are. None deeper than they reach, or under a grey sky.
fn caustic_light(
    in: VertexOutput,
    N: vec3<f32>,
    color: vec3<f32>,
    depth: f32,
    footprint: f32,
) -> vec3<f32> {
    if lights.n_directional_lights == 0u {
        return vec3(0.0);
    }
    let light = lights.directional_lights[0];
    let L = light.direction_to_light;
    let facing = max(dot(N, L), 0.0);
    let strength = facing * exp(-depth / CAUSTIC_FADE) * smoothstep(0.0, 0.8, depth)
        * (1.0 - 0.85 * weather.overcast);
    // (far off, the caustics are their mean: nothing to add)
    if strength < 0.05 || footprint >= CAUSTIC_BLURRED {
        return vec3(0.0);
    }
    var shadow = 1.0;
    if (light.flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
        let view_z = position_world_to_view(in.world_position.xyz).z;
        shadow = fetch_directional_shadow(0u, in.world_position, in.world_normal, view_z, in.position.xy);
    }
    if shadow <= 0.0 {
        return vec3(0.0);
    }
    // where the light that reaches it crossed the surface, on the grid of the block textures
    let p = map_position(in) - map_way(flat_normal(in)) * 0.001;
    let grained = (floor(p * CAUSTIC_PIXELS) + 0.5) / CAUSTIC_PIXELS;
    let down = under_the_surface(map_way(L));
    let at = grained.xz + down.xz / max(down.y, 0.2) * depth;
    let gathered = caustics(at, depth, footprint) - 1.0;
    let sun = color * light.color.rgb * view.exposure * (1.0 / 3.14159265);
    return sun * (gathered * strength * shadow);
}

// How bright night vision makes what it lights, as a share of the full light of the blocks
const NIGHT_VISION_LIGHT: f32 = 0.75;

// High in the sky, what flies is lit from below by the ground the sun lights, and its edges seen
// against the sun glow: from `ALOFT_FROM` blocks up, fully from `ALOFT_FULL`. The light the ground
// sends back, and that of the edges, as parts of the light of the sun.
const ALOFT_FROM: f32 = 230.0;
const ALOFT_FULL: f32 = 380.0;
const GROUND_BOUNCE: vec3<f32> = vec3(0.16, 0.19, 0.2);
const SUN_RIM: vec3<f32> = vec3(0.55, 0.48, 0.38);

// How bright a light level looks, from 0 to 1, as Minecraft's lightmap: it falls slowly from the
// full level, then fast, to never quite black, and `held_lights.look.brightness` brightens the
// whole of it, the darkest level included (#195). `level_brightness` in `dropped_items/mesh.rs`.
fn level_brightness(level: f32) -> f32 {
    let fraction = clamp(level / MAX_LIGHT, 0.0, 1.0);
    let dim = 0.03 + 0.97 * fraction / (4.0 - 3.0 * fraction);
    let bright = 1.0 - pow(1.0 - dim, 4.0);
    return mix(dim, bright, held_lights.look.brightness);
}

// The light level the lights the players hold give the face at `at` of normal `N`: as a placed
// block would, a level less a block from the cell in front of the face to the light, but only
// to a face turned toward it.
fn held_light_level(at: vec3<f32>, N: vec3<f32>) -> f32 {
    var level = 0.0;
    for (var i = 0u; i < min(held_lights.count, 8u); i++) {
        let light = held_lights.sources[i];
        if dot(light.xyz - at, N) > 0.0 {
            level = max(level, light.w - distance(light.xyz, at + 0.5 * N));
        }
    }
    return level;
}

fn hue_at(cell: vec3<i32>) -> vec4<f32> {
    if any(cell < vec3(0)) || any(cell >= HUE_GRID) {
        return vec4(0.0);
    }
    return unpack4x8unorm(held_lights.hues[(cell.y * HUE_GRID.z + cell.z) * HUE_GRID.x + cell.x]);
}

// The colour of the light of the blocks at `at`, times how much of it has one, and that share.
fn light_hue(at: vec3<f32>) -> vec4<f32> {
    let p = (at - vec3<f32>(held_lights.hues_corner.xyz)) / HUE_CELL - 0.5;
    let cell = vec3<i32>(floor(p));
    let f = p - floor(p);
    let low = mix(
        mix(hue_at(cell), hue_at(cell + vec3(1, 0, 0)), f.x),
        mix(hue_at(cell + vec3(0, 0, 1)), hue_at(cell + vec3(1, 0, 1)), f.x),
        f.z,
    );
    let high = mix(
        mix(hue_at(cell + vec3(0, 1, 0)), hue_at(cell + vec3(1, 1, 0)), f.x),
        mix(hue_at(cell + vec3(0, 1, 1)), hue_at(cell + vec3(1, 1, 1)), f.x),
        f.z,
    );
    return mix(low, high, f.y);
}

// How bright a face of normal `N` is where only the blocks light it.
fn side_shade(N: vec3<f32>) -> f32 {
    let n = N * N;
    return dot(n, vec3(CAVE_SIDES.x, select(CAVE_SIDES.z, 1.0, N.y > 0.0), CAVE_SIDES.y));
}

// The two nearest of the plates of crust around `at`, one a cell, and how near its border: the
// distance to the nearest edge, then what is random of the plate.
fn lava_plates(at: vec2<f32>) -> vec2<f32> {
    let cell = floor(at);
    let f = at - cell;
    var nearest = 8.0;
    var second = 8.0;
    var plate = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let step = vec2(f32(x), f32(y));
            let r = hash4(cell + step);
            let to = step + 0.5 + (r.xy - 0.5) * 0.85 - f;
            let d = dot(to, to);
            if d < nearest {
                second = nearest;
                nearest = d;
                plate = r.z;
            } else if d < second {
                second = d;
            }
        }
    }
    return vec2(sqrt(second) - sqrt(nearest), plate);
}

// How hot the lava is at `at`, along its surface: from 0, the crust, to 1, white-hot; then how
// high the crust stands there. `fall` is 1 on a side, which flows down.
fn lava_heat(at: vec2<f32>, fall: f32) -> vec2<f32> {
    let t = seconds();
    let drift = vec2(t * 0.045, t * 0.03) * (1.0 - fall);
    let p = at + drift;
    let bend = vec2(
        value_noise(p / 3.3 + vec2(0.0, t * 0.04)),
        value_noise(p / 3.3 + vec2(41.3, -t * 0.035)),
    ) - 0.5;
    // where the lake lies open, and where the crust holds
    let open = value_noise(p / 11.0 + bend * 0.8 + vec2(t * 0.012, 7.7)) * 0.65
        + value_noise(p / 4.3 + bend - vec2(3.1, t * 0.02)) * 0.35;
    let plates = lava_plates(p / 2.1 + bend * 1.1);
    let fine = lava_plates(p / 0.8 + bend * 1.7 + 19.0);
    // the cracks between the plates, wider where the lake opens, and thin ones across them
    let width = mix(0.05, 0.62, smoothstep(0.36, 0.72, open)) + 0.12 * fall;
    let crack = 1.0 - smoothstep(width * 0.25, width, plates.x);
    let hair = (1.0 - smoothstep(0.02, 0.11, fine.x)) * smoothstep(0.35, 0.6, open + 0.2 * plates.y);
    // it seethes
    let seethe = 0.82 + 0.18 * sin(t * mix(0.5, 1.1, plates.y) + 6.28 * plates.y + 4.0 * bend.x);
    let grain = value_noise(p / 0.35 + bend * 3.0) - 0.5;
    let heat = max(crack * mix(0.72, 1.0, open), hair * 0.5) * seethe;
    let warm = 0.16 * smoothstep(0.3, 0.7, open) * plates.y;
    return vec2(
        clamp(max(heat, warm) + grain * 0.14 * (0.3 + heat), 0.0, 1.0),
        (1.0 - crack) * (0.6 + 0.4 * plates.y) + grain * 0.35,
    );
}

// The colour of molten rock as hot as `heat`, in linear RGB, as a share of the light of a flame.
fn lava_color(heat: f32) -> vec3<f32> {
    let red = mix(vec3(0.0), vec3(0.55, 0.02, 0.0), smoothstep(0.04, 0.3, heat));
    let orange = mix(red, vec3(2.3, 0.36, 0.02), smoothstep(0.25, 0.62, heat));
    return mix(orange, vec3(4.2, 1.75, 0.36), smoothstep(0.6, 1.0, heat));
}

// The light of the lava seen at `in`, its crust lit by `lit` for a white surface: a lake in plates
// that drift apart over what glows, or a fall that runs down. Drawn in the grain of the textures,
// as what it bathes; farther, where a pixel spans more, as it is. `along_x` and `along_y` are how
// far `map_position` goes from this pixel to the next on each axis of the screen: only some faces
// are lava, and WebGPU takes derivatives in uniform control flow only.
fn lava_surface(
    in: VertexOutput,
    way: vec3<f32>,
    lit: vec3<f32>,
    along_x: vec3<f32>,
    along_y: vec3<f32>,
) -> vec3<f32> {
    // on the maps, where nothing moves as the camera crosses an edge of a round world
    let at = map_position(in);
    let N = map_way(way);
    let side = abs(N.y) < 0.5;
    let across = dot(at.xz, vec2(N.z, -N.x));
    let t = seconds();
    var p = at.xz;
    // `fwidth(p)`, worked out from the derivatives of the position
    var spans = abs(along_x.xz) + abs(along_y.xz);
    if side {
        p = vec2(across * 1.5, at.y * 0.45 + t * 0.35);
        let over = vec2(dot(along_x.xz, vec2(N.z, -N.x)), dot(along_y.xz, vec2(N.z, -N.x)));
        spans = vec2(
            (abs(over.x) + abs(over.y)) * 1.5,
            (abs(along_x.y) + abs(along_y.y)) * 0.45,
        );
    }
    let footprint = length(spans);
    let grained = (floor(p * 16.0) + 0.5) / 16.0;
    p = mix(grained, p, smoothstep(0.04, 0.09, footprint));
    let here = lava_heat(p, f32(side));
    let unit = shading.block_light * BASE_EXPOSURE;
    // the relief of the crust: its edges catch the glow of the cracks beside them
    let e = max(0.0625, footprint);
    let slope = here.y - vec2(
        lava_heat(p + vec2(e, 0.0), f32(side)).y,
        lava_heat(p + vec2(0.0, e), f32(side)).y,
    );
    let relief = clamp(0.5 + 0.9 * (slope.x * 0.6 + slope.y * 0.8), 0.1, 1.4);
    let rock = mix(vec3(0.035, 0.022, 0.02), vec3(0.075, 0.04, 0.03), here.y);
    let edge = length(slope) * (1.0 - smoothstep(0.0, 0.5, here.x));
    let crust = rock * (lit + unit * (vec3(0.9, 0.35, 0.16) * relief + vec3(5.0, 0.9, 0.1) * edge));
    return crust + lava_color(here.x) * unit;
}

// The normal of the surface of the water at `at`: small waves that cross it in three
// directions, the sum of their slopes, and the rings of the rain, as much as `rain` says.
// `footprint` is how many blocks a pixel spans there: the waves too short to be drawn fade out,
// instead of making stripes far off.
fn water_normal(at: vec2<f32>, footprint: f32, rain: f32) -> vec3<f32> {
    let time = seconds();
    var slope = rain_ripples(at, rain, footprint);
    let waves = array(
        vec4(0.8, 0.6, 1.9, 1.1),
        vec4(-0.5, 0.87, 2.7, 1.6),
        vec4(0.2, -0.98, 4.3, 2.3),
    );
    for (var i = 0; i < 3; i++) {
        let wave = waves[i];
        let phase = dot(at, wave.xy) * wave.z + time * wave.w;
        // Gone once the phase turns by a radian from a pixel to the next
        let fade = 1.0 - smoothstep(0.25, 1.0, footprint * wave.z);
        slope += wave.xy * wave.z * cos(phase) * 0.012 * fade;
    }
    return normalize(vec3(-slope.x, 1.0, -slope.y));
}

// Four numbers from 0 to 1 for `cell`, all different from those of the cells around it.
fn hash4(cell: vec2<f32>) -> vec4<f32> {
    var v = vec4<u32>(vec2<u32>(vec2<i32>(cell)), 0x9e3779b9u, 0x7f4a7c15u);
    v = v * 1664525u + 1013904223u;
    v.x += v.y * v.w;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v.w += v.y * v.z;
    v ^= v >> vec4(16u);
    v.x += v.y * v.w;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v.w += v.y * v.z;
    return vec4<f32>(v >> vec4(8u)) / 16777216.0;
}

// The colour of a face of falling water (`FaceColor::Falling`), the index of its colour in
// `palette`.
const FACE_FALLING: u32 = 3u;
// `FaceColor::Water`
const FACE_WATER: u32 = 2u;
// The colour of the foam of the water
const FOAM_COLOR: vec3<f32> = vec3(0.92, 0.96, 1.0);
// How fast falling water slides down, in blocks a second.
const FALL_SPEED: f32 = 2.2;

// A face of falling water: on a side, its texture slides down, and streaks of foam run down it
// in columns of a pixel, each at its own pace; the colour of the texture and how much foam
// covers it there.
fn falling_water(in: VertexOutput) -> vec4<f32> {
    let index = index_of(in.uv_b.x);
    let t = seconds();
    if abs(flat_normal(in).y) > 0.5 {
        return vec4(texture_color(index, in.uv).rgb, 0.0);
    }
    // along the face: x or z, whichever runs across it
    let at = flat_position(in);
    let across = select(at.x, at.z, abs(flat_normal(in).x) > 0.5);
    let y = at.y;
    let color = texture_color(index, vec2(in.uv.x, -y - t * FALL_SPEED));
    let column = floor(across * 16.0);
    let h = hash4(vec2(column, 7.0));
    // a streak a column in two, its foam fading over a block and a half behind its head
    let pace = FALL_SPEED * (1.1 + 0.8 * h.x);
    let run = fract((y + t * pace) / 3.0 + h.y);
    let streak = smoothstep(0.5, 1.0, run) * step(0.5, h.z);
    let foam = clamp(0.18 + 0.7 * streak * (0.6 + 0.4 * h.w), 0.0, 1.0);
    return vec4(color.rgb, foam);
}

// The slope of the rings the drops of rain make on the water at `at`. In each cell of a grid
// a ring grows from a point and fades, at a pace of its own, then starts again elsewhere;
// `amount`, from 0 to 1, is the share of the cells that hold one. The rings fade out where a
// pixel spans too much of them to draw them, as the waves.
fn rain_ripples(at: vec2<f32>, amount: f32, footprint: f32) -> vec2<f32> {
    let fade = 1.0 - smoothstep(0.02, 0.06, footprint);
    if amount <= 0.0 || fade <= 0.0 {
        return vec2(0.0);
    }
    let time = seconds();
    let base = floor(at / RIPPLE_CELL);
    var slope = vec2(0.0);
    for (var dx = -1; dx <= 1; dx++) {
        for (var dz = -1; dz <= 1; dz++) {
            let cell = base + vec2(f32(dx), f32(dz));
            let pace = hash4(cell);
            let cycle = time / (RIPPLE_LIFE * mix(0.8, 1.25, pace.x)) + pace.y;
            let ring = hash4(cell * 7.0 + floor(cycle) * vec2(13.0, 101.0));
            if ring.w > amount {
                continue;
            }
            let age = fract(cycle);
            let centre = (cell + 0.15 + 0.7 * ring.xy) * RIPPLE_CELL;
            let off = at - centre;
            let dist = max(length(off), 1e-4);
            // A crest and a trough round the ring, which widens and flattens as it spreads
            let x = dist - RIPPLE_REACH * sqrt(age);
            let width = mix(0.03, 0.07, age);
            let k = 6.2832 / (2.5 * width);
            let envelope = exp(-x * x / (width * width));
            let rise = (k * cos(k * x) - 2.0 * x / (width * width) * sin(k * x)) * envelope;
            let strength = 0.005 * (1.0 - age) * (1.0 - age) * mix(0.6, 1.0, ring.z);
            slope += off / dist * rise * strength;
        }
    }
    return slope * fade;
}

// How much it rains on the water at `at`, open to the sky with `sky_level` from 0 to 1: as
// much as falls, where the climate of its column on the map, `column`, gives rain and below the
// snow line.
fn rain_on_water(at: vec3<f32>, column: vec2<f32>, sky_level: f32) -> f32 {
    let size = vec2<f32>(textureDimensions(climate_map));
    let climate = textureLoad(climate_map, vec2<i32>(column - size * floor(column / size)), 0);
    // The blue channel holds the kind of what falls: rain is 0
    if climate.a == 0.0 || climate.b > 0.5 / 255.0 || at.y > SNOW_LINE {
        return 0.0;
    }
    return weather.rain * smoothstep(14.0 / MAX_LIGHT, 1.0, sky_level);
}

// How a surface takes the rain once soaked (`WetSurface`): what its albedo is multiplied by,
// its perceptual roughness, how strong its sheen is, and how much of the most the puddles
// cover they may cover on it.
fn wet_response(surface: u32) -> vec4<f32> {
    switch surface {
        case SURFACE_SOIL: {
            return vec4(0.68, 0.45, 0.2, 0.6);
        }
        case SURFACE_POROUS: {
            return vec4(0.55, 0.6, 0.08, 0.0);
        }
        case SURFACE_GRASS: {
            return vec4(0.72, 0.45, 0.15, 0.0);
        }
        case SURFACE_FOLIAGE: {
            return vec4(0.8, 0.4, 0.25, 0.0);
        }
        default: {
            return vec4(0.62, 0.3, 0.4, 1.0);
        }
    }
}

// The height at which the rain stops in the column `column` (`occlusion.rs`).
fn stop_height(column: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(occlusion_map));
    return textureLoad(occlusion_map, vec2<i32>(column - size * floor(column / size)), 0).r;
}

// How much of what falls in the column `column` at the height `y` is rain, as its climate
// says: none in the snow, the deserts and the columns whose climate is not known yet, and less
// across the band of the snow line, as for the drops.
fn rain_climate(column: vec2<f32>, y: f32) -> f32 {
    let size = vec2<f32>(textureDimensions(climate_map));
    let climate = textureLoad(climate_map, vec2<i32>(column - size * floor(column / size)), 0);
    // The blue channel holds the kind of what falls: rain is 0
    if climate.a == 0.0 || climate.b > 0.5 / 255.0 {
        return 0.0;
    }
    return 1.0 - smoothstep(SNOW_LINE - 4.0, SNOW_LINE + 4.0, y);
}

// How much rain falls on the face at `in` of normal `normal`, from 0 to 1, with `sky_level`
// the light of the sky there, from 0 to 1. A top face gets it where nothing stops the rain
// above it, a side face where the rain falls past it, in the column in front of it, at its
// height; a bottom face never. Past the columns the occlusion map surely holds, the full light
// of the sky stands for it.
fn rain_exposure(in: VertexOutput, normal: vec3<f32>, sky_level: f32) -> f32 {
    if normal.y < -0.5 {
        return 0.0;
    }
    let at = map_position(in);
    let climate = rain_climate(map_column(in), at.y);
    if climate <= 0.0 {
        return 0.0;
    }
    let open = select(0.0, 1.0, at.y >= stop_height(floor(at.xz + normal.xz * 0.5)) - 0.02);
    let reach = map_reach(in);
    let open_sky = smoothstep(14.0 / MAX_LIGHT, 1.0, sky_level);
    return climate * mix(open, open_sky, smoothstep(MAP_REACH - 8.0, MAP_REACH, reach));
}

// Smooth noise from 0 to 1 over the plane, of features about a unit wide.
fn value_noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = p - cell;
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash4(cell).x;
    let b = hash4(cell + vec2(1.0, 0.0)).x;
    let c = hash4(cell + vec2(0.0, 1.0)).x;
    let d = hash4(cell + vec2(1.0, 1.0)).x;
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// How deep a hollow the ground at `at` lies in, from 0 to 1: the puddles gather in the
// deepest first, and the ground there dries last. The finer part fades out where a pixel spans
// too much of it, `footprint` blocks.
fn hollow(at: vec2<f32>, footprint: f32) -> f32 {
    let broad = value_noise(at / PUDDLE_SCALE);
    let turned = vec2(at.x * 0.8 - at.y * 0.6, at.x * 0.6 + at.y * 0.8);
    let fine = value_noise(turned / (PUDDLE_SCALE * 0.37) + 17.3);
    let sum = broad * 0.65 + mix(fine, 0.5, smoothstep(0.1, 0.5, footprint)) * 0.35;
    // Spread out about evenly from 0 to 1, so that a share of the ground is that much of it
    return smoothstep(0.22, 0.78, sum);
}

// How low the texel of the face at `in` lies in its block texture, from -1 to 1: the darker
// texels of the pixel art, the cracks between the stones, are taken as lower than those around
// them, so that the water fills them first and the edges of the puddles follow the pixels.
fn texel_relief(in: VertexOutput) -> f32 {
    let index = index_of(in.uv_b.x);
    let luma = vec3(0.3, 0.59, 0.11);
    let here = dot(texture_color(index, in.uv).rgb, luma);
    var around = 0.0;
    for (var i = 0; i < 4; i++) {
        let angle = f32(i) * 1.5708 + 0.4;
        around += dot(texture_color(index, in.uv + vec2(cos(angle), sin(angle)) * 0.19).rgb, luma);
    }
    let mean = max(around * 0.25, 1e-3);
    return clamp((mean - here) / mean, -1.0, 1.0);
}

// How far into the top face at `at` a puddle may reach: not up to the edges where the ground
// drops, as the water would run off there.
fn held_water(at: vec3<f32>) -> f32 {
    let column = floor(at.xz);
    let inner = at.xz - column;
    let sides = array(vec2(-1.0, 0.0), vec2(1.0, 0.0), vec2(0.0, -1.0), vec2(0.0, 1.0));
    var held = 1.0;
    for (var i = 0; i < 4; i++) {
        let side = sides[i];
        if stop_height(column + side) < at.y - 0.5 {
            let toward = select(inner, 1.0 - inner, side > vec2(0.0));
            held = min(held, smoothstep(0.04, 0.3, dot(toward, abs(side))));
        }
    }
    return held;
}

// The streaks the rain runs down the side of a block in, from 0 to 1, at `at` on the face of
// normal `normal`: columns of texels, some wetter than others, wettest under the top.
fn rain_streaks(at: vec3<f32>, normal: vec3<f32>) -> f32 {
    let along = dot(at.xz, vec2(-normal.z, normal.x));
    let texel = floor(along * 16.0) / 16.0;
    let streak = value_noise(vec2(texel * 7.0, at.y * 0.9));
    let under_top = stop_height(floor(at.xz - normal.xz * 0.01)) - at.y;
    let near_top = 1.0 - smoothstep(0.0, 2.0, under_top);
    return mix(0.35, 0.75, streak) + 0.25 * near_top;
}

// How the rain wets a face.
struct Wet {
    // From 0 to 1, how wet the surface is
    amount: f32,
    // From 0 to 1, how much of a puddle covers it, and how deep it is there, from its edge
    puddle: f32,
    deep: f32,
    // `texel_relief` where the texels are drawn larger than a pixel, 0 elsewhere
    relief: f32,
    // `wet_response` of its surface
    response: vec4<f32>,
    // The normal of the water of a puddle, rippled by the rain
    normal: vec3<f32>,
}

// How the rain wets the face at `in` of normal `side`, its surface `surface` and the light
// of the sky there `sky_level`, from 0 to 1. While it rains, the ground is wet all over; as it
// dries, it dries from the high spots, so the hollows stay wet longest, and puddles fill them
// as the wetness passes half.
fn wet_surface(in: VertexOutput, side: vec3<f32>, sky_level: f32, surface: u32) -> Wet {
    // In uniform control flow, before anything is left out
    let normal = map_way(side);
    let at = map_position(in);
    let footprint = length(fwidth(at.xz));
    var wet = Wet(0.0, 0.0, 0.0, 0.0, vec4(1.0, 1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0));
    if surface == SURFACE_DRY {
        return wet;
    }
    let exposure = rain_exposure(in, normal, sky_level);
    if exposure <= 0.0 {
        return wet;
    }
    wet.response = wet_response(surface);
    let wetness = weather.wetness;
    let falling = weather.rain;
    let top = normal.y > 0.5;
    var depth = 0.5;
    if top {
        depth = hollow(at.xz, footprint);
        // The texels count where they are drawn larger than a pixel
        let texels = 1.0 - smoothstep(0.03, 0.1, footprint);
        if texels > 0.0 {
            wet.relief = texel_relief(in) * texels;
            depth += wet.relief * 0.2;
        }
    }
    let drying = (1.0 - depth) * 0.6 * (1.0 - falling);
    wet.amount = smoothstep(0.0, 1.0, saturate((wetness - drying) / 0.4)) * exposure;
    if !top {
        wet.amount *= rain_streaks(at, normal);
        return wet;
    }
    if wet.response.w <= 0.0 {
        return wet;
    }
    // The puddles fill as the wetness passes half, and linger as the ground dries
    let filling = mix(smoothstep(0.1, 0.7, wetness), smoothstep(0.5, 1.0, wetness), falling);
    let cover = filling * wet.response.w * PUDDLE_COVER;
    let edge = 0.008 + footprint * 0.25;
    var held = 1.0;
    if map_reach(in) < MAP_REACH {
        held = held_water(at);
    }
    wet.puddle = smoothstep(1.0 - cover - edge, 1.0 - cover + edge, depth)
        * smoothstep(0.0, 0.05, cover) * held * exposure;
    wet.deep = smoothstep(1.0 - cover, 1.0 - cover + 0.15, depth);
    if (shading.effects & EFFECT_WATER) != 0u {
        let slope = rain_ripples(at.xz, falling * exposure, footprint);
        wet.normal = drawn_map_way(in, normalize(vec3(-slope.x, 1.0, -slope.y)));
    }
    return wet;
}

// How much of the direct light of the sun, or of the moon, reaches `p` through the clouds of
// the veil around the camera: all where they are thin, little where they are thick, an even
// light at night; 1 over the veil, or without one. `sun_through` in `veil.wesl`.
fn veil_sun(p: vec3<f32>) -> f32 {
    let veil = veil_shading;
    if veil.shade.y <= 0.0 || p.y > veil.heights.z {
        return 1.0;
    }
    let l = veil.light.xyz;
    let q = p.xz + l.xz * (max(veil.heights.y - p.y, 0.0) / max(l.y, 0.05));
    let uv = (q - veil.area.xy) / veil.area.zw;
    // past the field, the light comes through the rock around the well
    var map = vec2(1e3, 0.0);
    if all(uv >= vec2(0.0)) && all(uv <= vec2(1.0)) {
        map = textureSampleLevel(veil_shade_map, veil_shade_sampler, uv, 0.0).rg;
    }
    let over = clamp((veil.heights.x - p.y) / max(veil.heights.x - veil.heights.y, 1.0), 0.0, 1.0);
    let thin = 1.0 - smoothstep(veil.shade.x, veil.shade.y, map.x * over);
    return mix(veil.shade.z, 1.0, thin * veil.shade.w) * mix(1.0, map.y, over);
}

// How much of the light of the sun, or of the moon, a surface of normal `N` reflects toward
// the eye along `V`, as a lobe of `shininess`, unshadowed: 0 without a light.
fn sun_lobe(N: vec3<f32>, V: vec3<f32>, shininess: f32) -> f32 {
    if lights.n_directional_lights == 0u {
        return 0.0;
    }
    let L = lights.directional_lights[0].direction_to_light;
    let H = normalize(L + V);
    return (shininess + 8.0) / 25.13 * pow(max(dot(N, H), 0.0), shininess) * max(dot(N, L), 0.0);
}

// Below this, a lobe (`sun_lobe`) adds nothing that shows: its shadow is not fetched.
const SUN_LOBE_SHOWN: f32 = 1e-4;

// How much of the light of the sun, or of the moon, reaches the face at `in` of normal `N`:
// its shadow, and that of the veil. Only once a lobe shows, which says there is a light.
fn sun_shadow(in: VertexOutput, N: vec3<f32>) -> f32 {
    let light = lights.directional_lights[0];
    var shadow = 1.0;
    if (light.flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
        let view_z = position_world_to_view(in.world_position.xyz).z;
        shadow = fetch_directional_shadow(0u, in.world_position, N, view_z, in.position.xy);
    }
    return shadow * veil_sun(flat_position(in));
}

// The light of the sun, or of the moon, reflected toward the eye as `lobe` (`sun_lobe`), shadowed
// as `shadow` (`sun_shadow`), on screen.
fn sun_light(lobe: f32, shadow: f32) -> vec3<f32> {
    if lobe < SUN_LOBE_SHOWN {
        return vec3(0.0);
    }
    return lights.directional_lights[0].color.rgb * view.exposure * lobe * shadow;
}

// How far under the veil around the camera `p` is: 0 over its bottom, or without one, 1 under
// its whole depth, the share of its clouds over `p`.
fn veil_depth(p: vec3<f32>) -> f32 {
    if veil_shading.shade.y <= 0.0 || p.y > veil_shading.heights.z {
        return 0.0;
    }
    return clamp((veil_shading.heights.x - p.y)
        / max(veil_shading.heights.x - veil_shading.heights.y, 1.0), 0.0, 1.0);
}

// The colour `light` of the same luminance in the light under the veil (`VeilShading::tint`):
// warm daylight, not the blue of the sky over the clouds.
fn veil_tinted(light: vec3<f32>) -> vec3<f32> {
    return vec3(dot(light, vec3(0.2126, 0.7152, 0.0722))) * veil_shading.tint.rgb;
}

// Whether the veil around the camera shades the light at `p` (`under_the_veil`): Bevy then
// lights it as if nothing shadowed it from the sun, and `under_the_veil` reads the shadow map.
fn shaded_by_the_veil(p: vec3<f32>) -> bool {
    return veil_shading.shade.y > 0.0 && p.y <= veil_shading.heights.z
        && lights.n_directional_lights > 0u;
}

// The face of colour `color` and normal `N` at `in`, lit as `lit` by Bevy with no shadow (where
// `shaded_by_the_veil`), under the veil around the camera: the direct light of the sun or the
// moon comes through its clouds as `veil_sun` says and is shadowed, the rest of it is lost, and
// the clouds throw down an even light. The light of the sky reaches it through the clouds, as
// bright but of their warm colour, not the blue of the sky over them, and so do the sun's
// patches. As it is over the veil.
fn under_the_veil(in: VertexOutput, N: vec3<f32>, color: vec3<f32>, lit: vec3<f32>) -> vec3<f32> {
    let p = flat_position(in);
    if !shaded_by_the_veil(p) {
        return lit;
    }
    let veil = veil_shading;
    let over = clamp((veil.heights.x - p.y) / max(veil.heights.x - veil.heights.y, 1.0), 0.0, 1.0);
    let through = veil_sun(p);
    let light = lights.directional_lights[0];
    let facing = max(dot(N, light.direction_to_light.xyz), 0.0);
    // the shadow only on the faces the sun lights: Bevy read none
    var shadow = 1.0;
    if (light.flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u && facing > 0.0 {
        let view_z = position_world_to_view(in.world_position.xyz).z;
        shadow = fetch_directional_shadow(0u, in.world_position, in.world_normal, view_z, in.position.xy);
    }
    // Bevy's Lambertian term, about: what the sun gave the face, unshadowed
    let sun = color * light.color.rgb * view.exposure * (1.0 / 3.14159265);
    let direct = sun * facing;
    // the clouds' light, as much as they are under the veil's bottom
    let under = sun * veil.under.rgb * (0.6 + 0.4 * N.y) * over;
    // the light of the sky, which Bevy gives as the atmosphere's blue: its luminance over the
    // face's, in the colour of the light under the clouds
    let sky = max(lit - direct, vec3(0.0));
    let luma = vec3(0.2126, 0.7152, 0.0722);
    let reaching = dot(sky, luma) / max(dot(color, luma), 1e-4);
    // from the clouds over it: more on the tops than on the sides, least on the undersides
    let from_above = mix(1.0, VEIL_SKY_SIDE + (1.0 - VEIL_SKY_SIDE) * N.y, over);
    let tint = veil.tint.rgb;
    let warm_sky = mix(sky, color * (reaching * tint), over) * from_above;
    return warm_sky + direct * (shadow * through * mix(vec3(1.0), tint, over)) + under;
}

// How bright the light of a flash of lightning is on screen: from the flash in the clouds, on
// the faces turned toward it, and from the bolt itself, very bright on what is near it and
// falling off over `STRIKE_REACH` blocks.
const FLASH_TOWARD: f32 = 0.45;
const STRIKE_LIGHT: f32 = 3.0;
const STRIKE_REACH: f32 = 9.0;

// The light of a flash of lightning on the face at `at` of normal `N`, beyond the even light
// of the flash, which the ambient light gives. The bolt is taken as a line straight up from the
// block it strikes.
fn flash_light(at: vec3<f32>, N: vec3<f32>) -> vec3<f32> {
    let channel = weather.strike.w;
    if weather.flash <= 0.0 && channel <= 0.0 {
        return vec3(0.0);
    }
    let foot = weather.strike.xyz;
    let to = vec3(foot.x, clamp(at.y, foot.y, foot.y + 120.0), foot.z) - at;
    let near = dot(to, to);
    let L = to * inverseSqrt(max(near, 1e-4));
    let bolt = channel * STRIKE_LIGHT / (1.0 + near / (STRIKE_REACH * STRIKE_REACH));
    let toward = weather.flash * FLASH_TOWARD * max(dot(N, weather.flash_dir.xyz), 0.0);
    return FLASH_COLOR * (bolt * (0.25 + 0.75 * max(dot(N, L), 0.0)) + toward);
}

// The face at `in` of normal `N`, lit as `lit`, as wet as `wet` says, seen along `V`, with
// `sky_level` the light of the sky there: a sheen of the sky, blurred by the roughness, the
// stronger the more the face is seen from the side, and of the sun; in a puddle, the ground
// seen through the water and a near mirror of the sky, rippled by the rain. The sky
// reflected brightens with a flash of lightning (`overcast_sky`).
fn wet_color(
    in: VertexOutput,
    N: vec3<f32>,
    V: vec3<f32>,
    wet: Wet,
    sky_level: f32,
    lit: vec3<f32>,
) -> vec3<f32> {
    let roughness = wet.response.y;
    let facing = max(dot(N, V), 0.0);
    let gloss = 1.0 - roughness;
    let fresnel = WET_F0 + (max(gloss, WET_F0) - WET_F0) * pow(1.0 - facing, 5.0);
    let R = reflect(-V, N);
    // What lies under the horizon is the ground, not the sky
    let above = smoothstep(-0.05, 0.15, R.y);
    let sky = sky_radiance(R, roughness) * sky_level * above;
    let alpha = roughness * roughness;
    let shininess = clamp(2.0 / (alpha * alpha) - 2.0, 8.0, 400.0);
    let sheen_lobe = sun_lobe(N, V, shininess);
    var glint_lobe = 0.0;
    if wet.puddle > 0.0 {
        glint_lobe = sun_lobe(normalize(mix(N, wet.normal, 0.35)), V, 900.0);
    }
    // One shadow for the sheen and the glint of the puddle, fetched only where either shows
    var shadow = 0.0;
    if max(sheen_lobe, glint_lobe) >= SUN_LOBE_SHOWN {
        shadow = sun_shadow(in, N);
    }
    let sun = sun_light(sheen_lobe, shadow) * sky_level;
    // The water lies in the cracks between the stones, and the tops of the stones dry first:
    // the sheen follows the pixels
    let sheen = fresnel * wet.response.z * wet.amount * clamp(1.0 + 1.5 * wet.relief, 0.2, 2.0);
    var color = mix(lit, sky, sheen) + sun * sheen;
    if wet.puddle > 0.0 {
        let water_facing = max(dot(wet.normal, V), 0.0);
        let water_fresnel = WET_F0 + (1.0 - WET_F0) * pow(1.0 - water_facing, 5.0);
        let mirror = sky_radiance(reflect(-V, wet.normal), 0.0) * sky_level;
        let glint = sun_light(glint_lobe, shadow) * sky_level;
        // The shallow edge shows more of the ground than the middle
        let reflected = water_fresnel * mix(0.65, 1.0, wet.deep);
        let water = mix(lit, mirror, reflected) + glint * reflected;
        color = mix(color, water, wet.puddle);
    }
    return color;
}

// Snell's window (L5 of `docs/rfcs/living-sea.md`): from under the water, the surface shows what
// lies above it only within a cone of about 48.6° around the vertical, into which the whole sky is
// squeezed; outside it, the surface mirrors the dark water under it, wholly (the total internal
// reflection). How much of the surface at `in`, of normal `N`, seen along `V` from under it,
// mirrors the water, from 0 to 1: its Fresnel term from under it, 1 outside the window. The waves
// ripple the edge of the window, less than they would a mirror.
fn mirrored_from_below(in: VertexOutput, N: vec3<f32>, V: vec3<f32>) -> f32 {
    let n = normalize(mix(drawn_way(in, vec3(0.0, 1.0, 0.0)), N, 0.5));
    let cos_in = clamp(dot(-V, n), 0.0, 1.0);
    let sin_out = WATER_INDEX * sqrt(1.0 - cos_in * cos_in);
    if sin_out >= 1.0 {
        return 1.0;
    }
    let cos_out = sqrt(1.0 - sin_out * sin_out);
    return 0.02 + 0.98 * pow(1.0 - cos_out, 5.0);
}

// Whether the face of the water at `in` is its surface, from either side of it. Its other faces,
// around a block that holds no water (a slab, a fence), mirror nothing from inside the water: they
// would hide the block.
fn is_surface(in: VertexOutput) -> bool {
    return flat_normal(in).y > 0.1;
}

// What the surface mirrors from under it: the water under it, darker than the fog of the water
// around the eye, which is the water's colour.
fn mirrored_water() -> vec3<f32> {
@if(DISTANCE_FOG) {
    return fog.base_color.rgb * 0.45;
} @else {
    return vec3(0.004, 0.018, 0.05);
}
}

@if(DEPTH_PREPASS) {
// The depth of the opaque faces at `uv` on screen, 0 where there are none.
fn opaque_depth(uv: vec2<f32>) -> f32 {
    let pixel = uv * view.viewport.zw + view.viewport.xy;
    return prepass_depth(vec4(pixel, 0.0, 0.0), 0u);
}

// How far ahead of the camera, along -z, the point at `ndc` is. With the whole projection, not
// only its near distance as `depth_ndc_to_view_z` does: the oblique near plane of a portal
// camera changes the depth with the place on the screen.
fn view_z_at(ndc: vec3<f32>) -> f32 {
    return position_ndc_to_view(ndc).z;
}

// What the screen shows of the opaque faces at `uv`, before the water: black for a view without
// screen-space transmission, whose texture Bevy binds only then (as the zero image it bound
// before 0.20).
fn opaque_color(uv: vec2<f32>) -> vec3<f32> {
@if(VIEW_TRANSMISSION_TEXTURE) {
    return textureSampleLevel(view_transmission_texture, view_transmission_sampler, uv, 0.0).rgb;
} @else {
    return vec3(0.0);
}
}

// What the ray from `origin` toward `dir` meets on screen first, and how much to trust it, as
// the screen-space reflections of shader packs: steps that grow with the distance, then a
// binary search between the last two. Nothing where the ray leaves the screen or passes
// behind a face too thick to be the one it hits.
fn screen_reflection(origin: vec3<f32>, dir: vec3<f32>) -> vec4<f32> {
    var before = 0.0;
    var t = 0.4;
    for (var i = 0; i < 40; i++) {
        let ndc = position_world_to_ndc(origin + dir * t);
        if any(abs(ndc.xy) > vec2(1.0)) || ndc.z <= 0.0 {
            return vec4(0.0);
        }
        let depth = opaque_depth(ndc_to_uv(ndc.xy));
        // The depth is reversed: the ray is behind the face if its own is smaller
        if depth > ndc.z {
            let gap = view_z_at(vec3(ndc.xy, depth)) - view_z_at(ndc);
            if gap > max(1.5, t * 0.1) {
                // Behind something in front of what it meets: on with the march
                before = t;
                t = t * 1.12 + 0.35;
                continue;
            }
            var near = before;
            var far = t;
            for (var j = 0; j < 5; j++) {
                let mid = (near + far) * 0.5;
                let m = position_world_to_ndc(origin + dir * mid);
                if opaque_depth(ndc_to_uv(m.xy)) > m.z {
                    far = mid;
                } else {
                    near = mid;
                }
            }
            let hit = position_world_to_ndc(origin + dir * far);
            let edge = max(abs(hit.x), abs(hit.y));
            let trust = (1.0 - smoothstep(0.8, 1.0, edge)) * (1.0 - smoothstep(0.7, 1.0, f32(i) / 40.0));
            return vec4(opaque_color(ndc_to_uv(hit.xy)), trust);
        }
        before = t;
        t = t * 1.12 + 0.35;
    }
    return vec4(0.0);
}

// The surface of the water at `in`, of normal `N` seen along `V`: what lies under it, bent
// by the waves and absorbed by the depth of water (red first), then what it reflects, the
// screen where it can, the sky elsewhere, with a glint of the sun. `body` is the colour the
// water scatters, `sky` how much of the sky reaches it.
fn water_surface(in: VertexOutput, N: vec3<f32>, V: vec3<f32>, body: vec3<f32>, sky: f32) -> vec3<f32> {
    let uv = (in.position.xy - view.viewport.xy) / view.viewport.zw;
    let surface_z = position_world_to_view(in.world_position.xyz).z;
    // The waves bend what lies under them, less from far
    let bend = (N.xz - drawn_way(in, vec3(0.0, 1.0, 0.0)).xz) * 0.6 / max(-surface_z, 1.0);
    var under_uv = uv + bend;
    // What is bent from in front of the water is not under it
    if view_z_at(vec3(uv_to_ndc(under_uv), opaque_depth(under_uv))) > surface_z {
        under_uv = uv;
    }
    let floor_depth = opaque_depth(under_uv);
    var thickness = 64.0;
    if floor_depth > 0.0 {
        let floor = position_ndc_to_world(vec3(uv_to_ndc(under_uv), floor_depth));
        thickness = distance(floor, in.world_position.xyz);
    }
    // under a veil, the water is a deep teal (`VEIL_WATER`): it drinks the green as much as the
    // blue, and more of both, so that what lies under it darkens to teal, not to jade
    let veiled = veil_depth(flat_position(in));
    let absorbed = exp(-thickness * mix(vec3(0.42, 0.11, 0.07), vec3(0.5, 0.22, 0.2), veiled));
    let scattered = 1.0 - exp(-thickness * 0.35);
    let under = opaque_color(under_uv) * absorbed + body * scattered;

    // The waves bend the reflection less than they would a mirror: too bent, it breaks up
    let R = reflect(-V, normalize(mix(drawn_way(in, vec3(0.0, 1.0, 0.0)), N, 0.35)));
    var reflected = sky_radiance(R, 0.0) * sky;
    // under a veil, the sky it reflects is the underside of its clouds
    reflected = mix(reflected, veil_tinted(reflected) * VEIL_WATER_SKY, veiled);
    let screen = screen_reflection(in.world_position.xyz, R);
    reflected = mix(reflected, screen.rgb, screen.a);
    let facing = max(dot(N, V), 0.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - facing, 5.0);
    var color = mix(under, reflected, fresnel);

    // The sun, sharp on the waves, of the colour of the sky around it
    if lights.n_directional_lights > 0u {
        let light = lights.directional_lights[0];
        let L = light.direction_to_light;
        let H = normalize(L + V);
        let shininess = 900.0;
        let lobe = (shininess + 8.0) / 25.13 * pow(max(dot(N, H), 0.0), shininess) * max(dot(N, L), 0.0);
        let halo = sky_radiance(L, 0.6);
        let tint = select(vec3(1.0), halo / max(max(halo.r, max(halo.g, halo.b)), 1e-4), has_sky());
        let view_z = position_world_to_view(in.world_position.xyz).z;
        let shadow = fetch_directional_shadow(0u, in.world_position, N, view_z, in.position.xy);
        // under a veil, the sun is as dim as under its thick clouds (`VeilShading::shade`)
        let through = mix(1.0, veil_shading.shade.z, veiled);
        color += light.color.rgb * view.exposure * tint * lobe * fresnel * shadow * sky * through;
    }
    return color;
}

// The surface of the water at `in`, of normal `N`, seen along `V` from under it, with `sky` how
// much of the sky reaches it: within Snell's window (`mirrored_from_below`) what lies above it,
// bent by the waves, the sky squeezed into the window where the screen shows none; out of it the
// water it mirrors.
fn from_below(in: VertexOutput, N: vec3<f32>, V: vec3<f32>, sky: f32) -> vec3<f32> {
    let mirror = mirrored_from_below(in, N, V);
    if mirror >= 1.0 {
        return mirrored_water();
    }
    let uv = (in.position.xy - view.viewport.xy) / view.viewport.zw;
    let surface_z = position_world_to_view(in.world_position.xyz).z;
    let bend = (N.xz - drawn_way(in, vec3(0.0, 1.0, 0.0)).xz) * 0.6 / max(-surface_z, 1.0);
    let above_uv = uv + bend;
    var above = opaque_color(above_uv);
    if opaque_depth(above_uv) <= 0.0 && has_sky() {
        // the sky, the way the light from it came before the surface bent it
        let up = drawn_way(in, vec3(0.0, 1.0, 0.0));
        let skyward = refract(-V, -normalize(mix(up, N, 0.5)), WATER_INDEX);
        above = sky_radiance(normalize(skyward + up * 1e-3), 0.0) * sky;
    }
    return mix(above * vec3(0.8, 0.92, 0.97), mirrored_water(), mirror);
}
}

// What `pbr_input_from_standard_material` does for a material without textures (`BlockSurface`):
// that function names the textures of the standard material, which are not bound here.
fn surface_input(in: VertexOutput, is_front: bool) -> PbrInput {
    let surface = pbr_bindings::material;
    let double_sided = (surface.flags & STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT) != 0u;
    // What `pbr_input_from_vertex_output` does, without reading the mesh's flags for every
    // fragment: a mesh of this material is never mirrored, which Bevy 0.20 turns `is_front` by
    // (`winding_corrected_front_facing`), and always receives the shadows (no
    // `NotShadowReceiver`, nor `TransmittedShadowReceiver`)
    var pbr_input = pbr_input_new();
    pbr_input.flags = MESH_FLAGS_SHADOW_RECEIVER_BIT;
    pbr_input.is_orthographic = view.clip_from_view[3].w == 1.0;
    pbr_input.V = calculate_view(in.world_position, pbr_input.is_orthographic);
    pbr_input.frag_coord = in.position;
    pbr_input.world_position = in.world_position;
@if(VERTEX_COLORS)
    pbr_input.material.base_color = in.color;
    pbr_input.world_normal = prepare_world_normal(in.world_normal, double_sided, is_front);
@if(LOAD_PREPASS_NORMALS)
    pbr_input.N = prepass_normal(in.position, 0u);
@else
    pbr_input.N = normalize(pbr_input.world_normal);
    pbr_input.material.flags = surface.flags;
    pbr_input.material.base_color *= surface.base_color;
    pbr_input.material.alpha_cutoff = surface.alpha_cutoff;
    pbr_input.material.deferred_lighting_pass_id = surface.deferred_lighting_pass_id;
    pbr_input.material.reflectance = surface.reflectance;
    pbr_input.material.metallic = surface.metallic;
    pbr_input.material.perceptual_roughness = surface.perceptual_roughness;
    pbr_input.clearcoat_N = pbr_input.N;
@if(SCREEN_SPACE_AMBIENT_OCCLUSION) {
    let ssao = textureLoad(screen_space_ambient_occlusion_texture, vec2<i32>(in.position.xy), 0i).r;
    pbr_input.diffuse_occlusion = min(
        pbr_input.diffuse_occlusion,
        ssao_multibounce(ssao, pbr_input.material.base_color.rgb),
    );
    let NdotV = max(dot(pbr_input.N, pbr_input.V), 0.0001);
    let roughness = perceptualRoughnessToRoughness(surface.perceptual_roughness);
    pbr_input.specular_occlusion =
        saturate(pow(NdotV + ssao, exp2(-16.0 * roughness - 1.0)) - 1.0 + ssao);
}
    return pbr_input;
}

// What `bevy_pbr::pbr` does in forward rendering, with the block textures, lit by the light
// levels of the vertices.
@if(ROUND) {
@fragment
fn fragment(round: RoundOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    round_position = round.flat_position;
    round_normal = round.flat_normal;
    var in: VertexOutput;
    in.position = round.position;
    in.world_position = round.world_position;
    in.world_normal = round.world_normal;
@if(VERTEX_UVS_A) {
    in.uv = round.uv;
}
@if(VERTEX_UVS_B) {
    in.uv_b = round.uv_b;
}
@if(VERTEX_COLORS) {
    in.color = round.color;
}
@if(VERTEX_OUTPUT_INSTANCE_INDEX) {
    in.instance_index = round.instance_index;
}
    return chunk_fragment(in, is_front);
}
} @else {
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    return chunk_fragment(in, is_front);
}
}

fn chunk_fragment(vertex_output: VertexOutput, is_front: bool) -> FragmentOutput {
    var in = vertex_output;
    // no water in the hold of a boat
    if LIQUID && in_a_hold(in.world_position.xyz) {
        discard;
    }
@if(DISSOLVES) {
    if chart::dissolved(in.world_position.xyz, view.world_position) {
        discard;
    }
}
    let colouring = colouring_of(in.uv_b);
@if(SEA_SHEET) {
    // The sea sheet is drawn over the sea alone (its `uv` is where it rests), and the top faces of
    // the sea are not where it is
    if colouring.sway == SWAY_SEA {
        if !under_the_sheet(floor(in.uv)) {
            discard;
        }
    } else if flat_normal(in).y > 0.5 && abs(flat_position(in).y - weather.swell.y) < 0.01
        && under_the_sheet(floor(flat_position(in).xz)) {
        discard;
    }
}
    // The foam of the sea on its top faces and on the sheet (whose `uv` is where it rests)
    var sea_foam_cover = 0.0;
@if(SEA_SHEET) {
    let on_sheet = colouring.sway == SWAY_SEA;
    let sea_at = select(flat_position(in).xz, in.uv, on_sheet);
    let sea_footprint = length(fwidth(sea_at));
    if colouring.color == FACE_WATER && (on_sheet
        || (flat_normal(in).y > 0.5 && abs(flat_position(in).y - weather.swell.y) < 0.01)) {
        sea_foam_cover = sea_foam(sea_at, sea_footprint);
    }
}
    // How far the face goes from a pixel to the next, for the lava, and how many blocks a pixel
    // spans on it, for the caustics: in uniform control flow
    let along_x = dpdx(map_position(in));
    let along_y = dpdy(map_position(in));
    let face_footprint = length(abs(along_x) + abs(along_y));
    var texture = block_color(in);
    // falling water slides down, white with foam where it streaks
    var foam = sea_foam_cover;
    if colouring.color == FACE_FALLING {
        let falling = falling_water(in);
        foam = falling.a;
        texture = vec4(falling.rgb, texture.a);
    }
    var color = biome_color(in, colouring.biome_tint, shading.palette[colouring.color].rgb);
    if colouring.color == FACE_WATER || colouring.color == FACE_FALLING {
        color = water_tint(in, color);
    }
    if colouring.overlay == 0u {
        texture = vec4(mix(texture.rgb * color, FOAM_COLOR, foam), mix(texture.a, 0.95, foam));
    } else {
        // Only the overlay is coloured, drawn over the texture of the face
        let overlay = texture_color(colouring.overlay - 1u, in.uv);
        texture = vec4(mix(texture.rgb, overlay.rgb * color, overlay.a), texture.a);
    }
@if(VERTEX_COLORS) {
    let light = in.color;
    // The standard material would colour the face with it
    in.color = vec4(1.0);
} @else {
    let light = vec4(1.0, 0.0, 1.0, 1.0);
}
    var pbr_input = surface_input(in, is_front);
    pbr_input.material.base_color *= texture;
    // turned toward the eye, as that of the face is
@if(ROUND) {
    let side_normal = flat_normal(in) * sign(dot(pbr_input.world_normal, in.world_normal));
} @else {
    let side_normal = pbr_input.world_normal;
}

    // The rain darkens what it wets, the more so in a puddle
    var wet = Wet(0.0, 0.0, 0.0, 0.0, vec4(1.0, 1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0));
    if !LIQUID && weather.wetness > 0.0 {
        let surface = (block_textures[index_of(in.uv_b.x)].w >> 1u) & 7u;
        wet = wet_surface(in, side_normal, light.r, surface);
        let under_water = wet.puddle * mix(0.6, 1.0, wet.deep);
        let darken = mix(1.0, wet.response.x, wet.amount) * mix(1.0, PUDDLE_DARKEN, under_water);
        pbr_input.material.base_color = vec4(
            pbr_input.material.base_color.rgb * darken,
            pbr_input.material.base_color.a,
        );
    }

    let lava = (block_textures[index_of(in.uv_b.x)].w & MOLTEN_BIT) != 0u;
    let water = LIQUID && (shading.effects & EFFECT_WATER) != 0u;
    let screen_water = water && (shading.effects & EFFECT_SSR) != 0u;
    // The water shades itself (`water_surface`), not as seen through
    pbr_input.material.specular_transmission = 0.0;
    var fresnel = 0.0;
    if water {
        // A smooth surface, rippled on top, which reflects the sky more and shows less of what
        // lies under it the more it is seen from the side, as the Fresnel term says
        let at = flat_position(in);
        let footprint = length(fwidth(at.xz));
        if side_normal.y > 0.5 {
            let rain = rain_on_water(at, map_column(in), light.r);
            var ripples = water_normal(at.xz, footprint, rain);
@if(SEA_SHEET) {
            // on the sea sheet, the ripples ride the swell, of which it takes `light.a`
            if colouring.sway == SWAY_SEA {
                ripples = on_the_swell(ripples, in.uv, light.a, footprint);
            }
}
            pbr_input.N = drawn_way(in, ripples);
        }
        // the foam is rough and reflects nothing
        pbr_input.material.perceptual_roughness = mix(0.12, 0.9, sea_foam_cover);
        pbr_input.material.reflectance = vec3(0.5);
        let facing = abs(dot(pbr_input.N, pbr_input.V));
        fresnel = (0.02 + 0.98 * pow(1.0 - facing, 5.0)) * (1.0 - sea_foam_cover);
        pbr_input.material.base_color.a = mix(pbr_input.material.base_color.a, 1.0, fresnel);
        // Under the overcast, the water loses some of its blue to the grey of the sky
        let water_color = pbr_input.material.base_color.rgb;
        let grey = vec3(dot(water_color, vec3(0.3, 0.59, 0.11)));
        let veiled = veil_depth(flat_position(in));
        // a storm over the open sea darkens it (`sea_foam`), not its foam
        var storm_dark = 1.0;
@if(SEA_SHEET) {
        storm_dark = 1.0 - STORM_DARKEN * sea_storm * (1.0 - sea_foam_cover);
}
        pbr_input.material.base_color = vec4(
            mix(water_color, grey, WATER_GREYING * weather.overcast)
                * mix(vec3(1.0), VEIL_WATER, veiled) * storm_dark,
            pbr_input.material.base_color.a,
        );
    }
    // Where the screen is not read, the depth of the water of the sea map colours it
    if LIQUID && !screen_water && colouring.color == FACE_WATER && side_normal.y > 0.5 {
        pbr_input.material.base_color = mix(
            sea_color(in, pbr_input.material.base_color.rgb, pbr_input.material.base_color.a),
            vec4(FOAM_COLOR, 0.95),
            sea_foam_cover,
        );
    }
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );

    if weather.planet.w > 0.0 && weather.to_sun.w > 0.0 {
        // The planet under it hides the sun from what is past its terminator, farther than the
        // shadow maps go
        let sun = weather.to_sun.xyz;
        let up = normalize(in.world_position.xyz - weather.planet.xyz);
        let night = 1.0 - smoothstep(-0.12, 0.03, dot(up, sun));
        let toward = max(dot(pbr_input.N, sun), 0.0) * night;
        pbr_input.N = normalize(pbr_input.N - sun * toward + (up - sun * dot(up, sun)) * toward);
    }

    var out: FragmentOutput;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        // under a veil, its light is shadowed by `under_the_veil` alone: the shadow map is read
        // once
        if shaded_by_the_veil(flat_position(in)) {
            pbr_input.flags &= ~MESH_FLAGS_SHADOW_RECEIVER_BIT;
        }
        out.color = apply_pbr_lighting(pbr_input);
        out.color = vec4(
            under_the_veil(in, pbr_input.N, pbr_input.material.base_color.rgb, out.color.rgb),
            out.color.a,
        );
    } else {
        out.color = pbr_input.material.base_color;
    }
    // The light of the sky dims the sun, the moon and the ambient light, and the light of the
    // blocks, an ambient light of its own, shines where it is brighter. Each corner is shaded
    // by the blocks around it.
    // Under water, the sky lights by the depth (`sea_light`); out of it, at the full light of
    // the sky, nothing is read
    var sky_level = light.r * MAX_LIGHT;
    var sea_tint = vec3(1.0);
    // the light the caustics gather on what lies under the sea, or take from it
    var caustic = vec3(0.0);
    if light.r < 1.0 && !LIQUID {
        let sea = sea_light(in, sky_level);
        sky_level = sea.w;
        sea_tint = sea.rgb;
        if sea_open_depth > 0.0 && (shading.effects & EFFECT_WATER) != 0u
            && (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
            caustic = caustic_light(
                in, pbr_input.N, pbr_input.material.base_color.rgb, sea_open_depth, face_footprint,
            );
        }
    }
    let sky = level_brightness(sky_level);
    // The light of the blocks there, or that of a light a player holds where it is brighter
    let block_level = max(
        light.g * MAX_LIGHT,
        held_light_level(in.world_position.xyz, pbr_input.world_normal),
    );
    let block = level_brightness(block_level) * select(1.0, 0.0, block_level <= 0.0);
    let occlusion = 0.55 + 0.15 * light.b * 3.0;
    // in the colour of what shines around, and in that of a flame for the rest
    let hue = light_hue(flat_position(in) + side_normal * 0.5);
    let block_tint = held_lights.look.block_tint.rgb * (1.0 - hue.a) + hue.rgb;
    let shade = mix(side_shade(side_normal), 1.0, sky);
    let lit_by_blocks = pbr_input.material.base_color.rgb * block * block_tint * shade
        * shading.block_light * BASE_EXPOSURE;
    // and nothing is darker than the darkest level under the light of a cave, by night too
    let lit_by_the_dark = pbr_input.material.base_color.rgb * level_brightness(0.0)
        * held_lights.look.dark_light.rgb * CAVE_LIGHT * BASE_EXPOSURE * shade
        * (1.0 - hue.a * DARK_HUE + hue.rgb * (DARK_HUE + DARK_LIFT));
    // The clouds of a clear sky cast their shadows, which drift with them
    var under_clouds = 1.0;
    if lights.n_directional_lights > 0u {
        under_clouds = 1.0 - cloud_shade(
            flat_position(in),
            lights.directional_lights[0].direction_to_light,
        );
    }
    let lit_by_the_sky = max(out.color.rgb + caustic, vec3(0.0)) * sky * under_clouds * sea_tint;
    out.color = vec4(
        max(max(lit_by_the_sky, lit_by_blocks), lit_by_the_dark) * occlusion,
        out.color.a,
    );
    let aloft = smoothstep(ALOFT_FROM, ALOFT_FULL, flat_position(in).y) * sky;
    if aloft > 0.0 && lights.n_directional_lights > 0u
        && (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        let sun = lights.directional_lights[0];
        let L = sun.direction_to_light;
        let below = max(-side_normal.y, 0.0) * max(L.y, 0.0);
        let edge = pow(1.0 - max(dot(pbr_input.N, pbr_input.V), 0.0), 4.0);
        let against = smoothstep(0.0, 0.8, dot(-pbr_input.V, L));
        let bounced = GROUND_BOUNCE * below + SUN_RIM * edge * against;
        out.color = vec4(
            out.color.rgb + pbr_input.material.base_color.rgb * sun.color.rgb * view.exposure
                * bounced * aloft * under_clouds * occlusion,
            out.color.a,
        );
    }
    // Night vision: nothing is darker than under a light of the blocks a little dimmer than
    // their full light
    let seen = pbr_input.material.base_color.rgb * NIGHT_VISION_LIGHT
        * held_lights.look.night_vision * shading.block_light * BASE_EXPOSURE * occlusion;
    out.color = vec4(max(out.color.rgb, seen), out.color.a);
    // Molten rock and flames glow of their own light, by day as by night
    if lava {
        let white = out.color.rgb / max(pbr_input.material.base_color.rgb, vec3(0.02));
        let molten = lava_surface(in, side_normal, min(white, vec3(1.0)), along_x, along_y);
        out.color = vec4(molten, 1.0);
    } else if (block_textures[index_of(in.uv_b.x)].w & GLOW_BIT) != 0u {
        let glow = pbr_input.material.base_color.rgb * held_lights.look.block_tint.rgb
            * shading.block_light * BASE_EXPOSURE * GLOW_GAIN;
        out.color = vec4(max(out.color.rgb, glow), out.color.a);
    }
    // The bright parts of a crystal or of a glowing plant shine, in their own colours
    if (block_textures[index_of(in.uv_b.x)].w & SHINE_BIT) != 0u {
        let base = pbr_input.material.base_color.rgb;
        let brightest = max(base.r, max(base.g, base.b));
        let shine = base * smoothstep(SHINE_FROM.x, SHINE_FROM.y, brightest) * shading.block_light
            * BASE_EXPOSURE * SHINE_GAIN;
        out.color = vec4(max(out.color.rgb, shine), out.color.a);
    }
    // A flash of lightning lights what is open to the sky, as its light comes from it
    let flash = flash_light(flat_position(in), side_normal);
    out.color = vec4(
        out.color.rgb + pbr_input.material.base_color.rgb * flash * sky * sea_tint * occlusion,
        out.color.a,
    );
    if wet.amount > 0.0 {
        // The corners reflect less of the sky, if not as little as they are lit
        let open = sky * mix(1.0, occlusion, 0.5);
        out.color = vec4(
            wet_color(in, pbr_input.world_normal, pbr_input.V, wet, open, out.color.rgb),
            out.color.a,
        );
    }
    if water && !screen_water {
        // The sky, as bright as the day is, where the water is under it
        let daylight = lights.ambient_color.r / DAY_AMBIENT;
        let R = reflect(-pbr_input.V, pbr_input.N);
        var reflected = mix(SKY_COLOR * daylight, overcast_sky(R), weather.overcast) * sky
            * biome_sky_tint(R);
        if has_sky() {
            reflected = sky_radiance(R, 0.0) * sky;
        }
        reflected = mix(reflected, veil_tinted(reflected) * VEIL_WATER_SKY, veil_depth(flat_position(in)));
        out.color = vec4(mix(out.color.rgb, reflected, fresnel), out.color.a);
        if !is_front && is_surface(in) {
            // from under it, Snell's window: the water is seen through only within it
            let mirror = mirrored_from_below(in, pbr_input.N, pbr_input.V);
            out.color = vec4(
                mix(out.color.rgb, mirrored_water(), mirror),
                mix(out.color.a, 1.0, mirror),
            );
        }
    }
@if(DEPTH_PREPASS) {
    if screen_water {
        if is_front {
            // (the foam of falling water and of the sea stays white over what the surface shows,
            // grey under an overcast sky rather than in the colour of the hidden sun)
            let lit = out.color.rgb;
            let surface = water_surface(in, pbr_input.N, pbr_input.V, lit * 0.5, sky);
            let grey = dot(lit, vec3(0.3, 0.59, 0.11)) * FOAM_COLOR * 1.15;
            let foam_lit = mix(lit, grey, 0.7 * weather.overcast);
            out.color = vec4(mix(surface, foam_lit, foam), 1.0);
        } else if is_surface(in) {
            // From under the water, the surface shows what is above it within Snell's window,
            // and mirrors the water out of it
            out.color = vec4(from_below(in, pbr_input.N, pbr_input.V, sky), 1.0);
        } else if colouring.color != FACE_FALLING
            && opaque_depth((in.position.xy - view.viewport.xy) / view.viewport.zw) > 0.0 {
            // The water ends there against a block that holds none, drawn behind this face, which
            // would hide it: nothing blends it here. With nothing behind it, the face is at the
            // edge of the world shown, and closes the water before the sky
            discard;
        }
    }
}
@if(SEA_SHEET) {
    // the plankton glows in the foam at night, seen from above
    if max(sea_foam_cover, sea_wake) > 0.0 && is_front && (shading.effects & EFFECT_WATER) != 0u {
        let glow = plankton_light(sea_at, map_column(in), sea_foam_cover, sea_footprint);
        out.color = vec4(out.color.rgb + glow, out.color.a);
    }
}
    if weather.dust.w > 0.0 {
        let distance = length(in.world_position.xyz - view.world_position);
        out.color = vec4(through_the_dust(out.color.rgb, distance), out.color.a);
    }
@if(DISTANCE_FOG) {
    // Where the fog is transparent, the chunks fade into the sky itself (`shaders.rs`)
    if fog.base_color.a == 0.0 && has_sky() {
        let to = in.world_position.xyz - view.world_position;
        let distance = length(to);
        let amount = smoothstep(fog.be.x, fog.be.y, distance);
        // Nearer than the fog, the sky is not looked up
        if amount > 0.0 {
            let sky_color = sky_radiance(horizon_direction(to / distance), 0.0);
            out.color = vec4(mix(out.color.rgb, sky_color, amount), out.color.a);
        }
    }
}
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}

}
