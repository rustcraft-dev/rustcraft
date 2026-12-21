# wgpu-core 30.0.2, patched

The sources of [wgpu-core 30.0.2](https://crates.io/crates/wgpu-core/30.0.2), put in its place by
`[patch.crates-io]` in the root `Cargo.toml`. Each change is marked `Rustcraft` in the code:

- `src/staging_pool.rs`, used by `src/resource.rs` (`StagingBuffer`, `FlushedStagingBuffer`) and
  `src/device/resource.rs` (`Device::staging_pool`): the staging buffers of the queue's writes
  (`Queue::write_buffer`, `write_buffer_with`, `write_texture`) are reused. wgpu made a buffer for
  each write and destroyed it once the GPU had run the copy, some 150 a frame in a flight over new
  land: a `vkCreateBuffer`, a search of gpu-allocator's free list and a `vkBindBufferMemory` each,
  then a `vkDestroyBuffer` and a free in a later `Queue::submit` (`Device::maintain`). A staging
  buffer is now made to its size rounded up to a power of two (4 KiB to 16 MiB; a larger write
  gets one of its own size, destroyed as before), and, when the GPU is done with it, it goes back
  to a pool of its size from which the next write takes it, up to 64 MiB of buffers kept. Only
  the first bytes the write asked for are written and copied, as before.
  `RUSTCRAFT_STAGING_POOL=0` makes and destroys a buffer for each write as wgpu did, for an A/B
  bench in one build.
