# bevy_ecs 0.20.1, patched

The sources of [bevy_ecs 0.20.1](https://crates.io/crates/bevy_ecs/0.20.1), put in its place by
`[patch.crates-io]` in the root `Cargo.toml`. Each change is marked `Rustcraft` in the code:

- `src/schedule/executor/single_threaded.rs`: the executor every schedule of the game runs on
  (`one_system_at_a_time`, `crates/rc_core/src/perf.rs`) asks each system once, when the schedule is
  built, whether it has conditions, sets with conditions or deferred work. With the `trace` feature
  Bevy read the name of every system at each run, for a span the log refuses. It also tells a
  `ScheduleTimer` what it ran, for the performance report (`crates/rc_perf/src/systems.rs`).
- `src/query/state.rs`: a query that has seen every archetype of the world returns at once when it
  runs again, before anything else is read.

To update it, copy the sources of the new version (without `Cargo.toml.orig`, `Cargo.lock` and the
examples), apply the changes again, and drop each one Bevy makes itself.

The tests are Bevy's own; the lines `tools/dev/test-hygiene.sh` refuses in ours carry a
`// hygiene:` comment.
