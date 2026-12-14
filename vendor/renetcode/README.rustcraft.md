# renetcode 2.0.0, patched

The sources of [renetcode 2.0.0](https://crates.io/crates/renetcode/2.0.0), which `bevy_renet` uses,
put in its place by `[patch.crates-io]` in the root `Cargo.toml`.

One change, in `src/server.rs` (`follow_address_change`): the server knows a connected client by its
key, not only by its address. When the public address of a player changes during a game, the packets
that come from the new one move the connection there, instead of being refused until the player times
out 15 s later. The packets themselves are unchanged: a game without the patch is followed too.

Run its tests with `cargo test --manifest-path third_party/renetcode/Cargo.toml`. To update it, copy
the sources of the new version and apply the change again; drop the folder once renet follows
address changes itself.
