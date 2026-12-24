# bevy_render 0.20.1, patched

The sources of [bevy_render 0.20.1](https://crates.io/crates/bevy_render/0.20.1), put in its place
by `[patch.crates-io]` in the root `Cargo.toml`. Each change is marked `Rustcraft` in the code:

- `src/render_resource/texture.rs` (`Texture::create_view`): a texture's view is made once for
  each descriptor and given back to the next call with the same, instead of being made again. The
  views of the shadow maps (`prepare_lights`), of the depth textures (`DepthStencilViews`, read by
  the sky, the SSAO and the view's bind group), of the SSAO's and the depth pyramid's mips were new
  each frame, some 45 a frame in the flight bench, and so were the bind groups that bind them, as the bind group
  caches of `vendor/bevy_pbr` compare views by identity. A view cannot change, so one serves every
  caller; the views live as long as the texture (its clones share them), at most 64 a texture.
  `RUSTCRAFT_VIEW_CACHE=0` makes a view at each call as Bevy did, for an A/B bench in one build.
- `src/render_resource/pipeline_cache.rs` (`set_driver_cache`): the pipelines are compiled with the
  `wgpu::PipelineCache` it is given, which the client keeps on disk
  (`crates/client/src/kept_pipelines.rs`). Bevy gives the driver none.
- `src/render_resource/pipeline_cache.rs` (`block_on_render_pipeline`, `take_new_pipelines`): the
  pipeline a frame waits for (the last blit of each new camera) is made at once by the thread that
  waits. Bevy queued it behind all those asked for in the same frame, whose shaders are put
  together one at a time: the game froze for 1 s when it opened.

To update it, copy the sources of the new version (without `Cargo.toml.orig`), apply the changes
again, and drop each one Bevy makes itself.
