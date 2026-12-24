# bevy_shader 0.20.1, patched

The sources of [bevy_shader 0.20.1](https://crates.io/crates/bevy_shader/0.20.1), put in its place
by `[patch.crates-io]` in the root `Cargo.toml`. Each change is marked `Rustcraft` in the code:

- `src/shader_cache.rs` (`ShaderCache::get`): `wesl` checks the shaders it puts together in the
  builds with debug assertions only, which say where a mistake is in our own files. naga makes the
  same checks on the result, in every build. Those of `wesl` 0.6.0 go through the whole shader
  again for each pair of its declarations (`check_cycles`).

To update it, copy the sources of the new version (without `Cargo.toml.orig` and `Cargo.lock`),
apply the changes again, and drop each one Bevy makes itself.
