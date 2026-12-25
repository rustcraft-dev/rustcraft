# bevy_pbr 0.20.1, patched

The sources of [bevy_pbr 0.20.1](https://crates.io/crates/bevy_pbr/0.20.1), put in its place by
`[patch.crates-io]` in the root `Cargo.toml`. Twelve changes, each marked `Rustcraft` in the code:

- `src/render/bind_group_cache.rs`, used by `src/render/gpu_preprocess.rs`: the bind groups of the
  GPU preprocessing are reused from frame to frame while their layout and resources stay the same,
  instead of being made again for every view and phase each frame (more than half a millisecond of
  the render thread a frame in the bench, `target/bench-bevy`). The crate depends on `wgpu` for it,
  the version `bevy_render` uses. The layout of a bind group is told apart by Bevy's id, unique in
  the process, not by wgpu's, which each instance counts on its own: the tests run many apps in
  one process, and a bind group of one app's device was given to another's. A system of
  `MeshRenderPlugin` (`src/render/mesh.rs`) starts each frame of the cache, on every GPU: those
  without GPU preprocessing (older Android phones, OpenGL) use the cache below too.
- The same cache for the bind groups of the meshes (`src/render/mesh_bindings.rs`, one per phase
  and slab of the meshes' metadata, 21 a frame at render distance 12), of the view
  (`src/render/mesh_view_bindings.rs`), of the prepass's view (`src/prepass/mod.rs`), of the sky
  (`src/atmosphere/resources.rs`, `src/atmosphere/environment.rs`), of the SSAO
  (`src/ssao/mod.rs`) and of the volumetric fog (`src/volumetric_fog/render.rs`): each bind group
  made in a frame is destroyed by wgpu in a later `Queue::submit`, once that frame's work is done.
- `src/cluster/mod.rs` (`prepare_clusters_for_cpu_clustering`): the lists of lights of each view's
  clusters are written into the buffers of the frame before, rather than into two new GPU buffers
  each frame, which also kept the view's bind group from being reused.
- `src/render/light.rs` (`shadow_pass`): without occlusion culling, the late shadow phase builds no
  indirect parameters, as it draws nothing.
- `src/atmosphere/resources.rs` and `src/atmosphere/node.rs`: the transmittance and
  multiple-scattering tables of the sky depend only on the atmosphere and its settings, not on
  the sun or the view, so they are drawn once and again only when one of those (or one of their
  textures) changes, or after a frame without them (`AtmosphereStaticLuts`), instead of every
  frame.
- `src/cluster/mod.rs` (`extract_clusters_for_cpu_clustering`, the CPU clustering the game uses):
  the list of each view is filled again in the component of the frame before rather than in a new
  one, and each light is looked up in the main world once a frame rather than once for each of
  the up to 4,096 clusters of each view it lies in; a light not found is told of once a frame,
  not once a cluster. 4 views with 24 lights over every cluster: 9.3 ms a frame before, in the
  bench `bench_cluster_extract` (`crates/client/src/world/rendering/shaders.rs`).
- `src/material.rs` (`check_entities_needing_specialization`): below 1,024 entities with a
  material, the scan for those to specialize again runs on its own thread instead of as a
  parallel iteration, whose task and wait cost each of the ~23 materials about 0.05 ms of the main
  thread a frame in flight although most have a handful of entities.
- `src/volumetric_fog/render.rs` (`volumetric_fog`): the fog volumes are drawn in the camera's
  viewport, as the meshes of the view are. A portal camera draws only the part of its image its
  portal shows (`crates/client/src/portal/camera.rs`, `draw_only`), with the projection of that
  part: drawn over the whole target, the volumes were out of place.
- `src/transmission/texture.rs` (`prepare_core_3d_transmission_textures`): the sampler of the
  view's transmission texture is made once, not each frame: a new one each frame made the view's
  bind group (`prepare_mesh_view_bind_groups`) new each frame too.
- `src/ssao/mod.rs` (`prepare_ssao_textures`, `prepare_ssao_bind_groups`): the SSAO's settings
  buffer is kept while the settings stay the same, rather than made again each frame, which made
  its bind group new each frame; and the bind group of the depth's preprocessing goes through the
  cache, as its mips' views are now the same from frame to frame
  (`vendor/bevy_render/README.rustcraft.md`).

- `src/volumetric_fog/render.rs` (`prepare_volumetric_fog_uniforms`, `drawn_in_view`): a fog
  volume that belongs to one view (its `density_texture_offset.y` is one of the game's tags,
  `crates/client/src/world/rendering/volumetric_fog.rs`) is not handed to a view whose camera
  stands more than a block from where the volume says: the game's shader would draw it there over
  the whole view and blend nothing into every pixel. `RUSTCRAFT_HAZE_ALL_VIEWS` set hands every
  volume to every view, as Bevy does.
- `src/volumetric_fog` (`HalfShafts`, `upscale_shafts.wesl`): the fog of a view whose rays are
  jittered, which the game asks only where TAA blends the frames (`apply_camera_features`,
  `crates/client/src/world/rendering/shaders.rs`), is marched into a texture of half its
  resolution each way, the ray of one pixel in four, then blended over the view, each pixel
  taking the rays around it that end about as far as it does. `RUSTCRAFT_FULL_SHAFTS` set marches
  the ray of every pixel, as Bevy does.

To update it, copy the sources of the new version (without `Cargo.toml.orig`), apply the changes
again, and drop each one Bevy makes itself.
