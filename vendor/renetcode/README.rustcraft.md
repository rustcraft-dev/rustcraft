# renetcode 2.0.0, patched

The sources of [renetcode 2.0.0](https://crates.io/crates/renetcode/2.0.0), which `bevy_renet` uses,
put in its place by `[patch.crates-io]` in the root `Cargo.toml`.

The changes, all in `src/server.rs`:

- A connected client is followed to its new address (`follow_address_change`): the server knows a
  connected client by its key, not only by its address. When the public address of a player
  changes during a game, the packets that come from the new one move the connection there, instead
  of being refused until the player times out 15 s later.
- The client id of a connection response is checked against the pending connection it answers.
- A pending connection silent for 10 s is forgotten, and a host has 128 of them at most.
- A connected client silent for 120 s leaves, whatever the timeout of its token, which may no
  longer turn it off.
- A packet refused is logged at the level debug.

The packets themselves are unchanged: a game without the patch plays with a server that has it.

Run its tests with `cargo test --manifest-path vendor/renetcode/Cargo.toml`. To update it, copy
the sources of the new version and apply the changes again; drop the folder once renet does
all of this itself.
