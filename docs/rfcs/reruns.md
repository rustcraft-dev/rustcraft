# Reruns

Status: lots 1 to 3 are done, 2026-12-24, after a study ("Parties rejouables"). The rest waits for
what they are worth on real bugs.

A server writes down what it was told, and the same build plays it again to the same world, tick
for tick: a bug seen once is a bug one can go back to, stop in and fix. It is not the film of a
round (`crates/client/src/replay/`), which keeps what a client drew and can show no more.

## Decisions

| | Decision | Why |
|---|---|---|
| D1 | The games of the network, the bench and the solo worlds keep a journal. A dedicated server whose world is saved does not. | A journal starts where the server does: it needs the world as it was then, and a shared world runs for weeks. It waits for snapshots (lot 6). |
| D2 | Always on, on the computer that runs the server. `RUSTCRAFT_JOURNAL=0` turns it off. | Nobody presses record before a bug. About 4 MB an hour. |
| D3 | A player's computer keeps 2 GB; a server 10 GB and 7 days, a report 30 days. The oldest go first. | |
| D4 | Nothing is sent. Lot 5 sends reports only, once the player agreed, without chat or names. | |
| D5 | Lots 1 to 3 first, then judge on real bugs. | |

## How it holds

**A tick is a function** of the world, of the dice and of what the server hears. The three are held
as follows.

- **The dice** (`shared::dice`): one generator per server thread, seeded at start. A `clippy.toml`
  in `crates/server` and `crates/shared` refuses `rand::thread_rng` and `rand::random`. The mods
  draw theirs from it too, the seed of their `HashMap`s included (`mods/runtime.rs`).
- **The order**: the systems run one after the other on the thread of the server. What a pool of
  threads makes comes in the order the journal tells.
- **What is heard** (`journal::heard(source, ask)`): every question asked outside the simulation
  goes through it: the messages, who comes and goes, the chunks that are ready, the hub, a clock, a
  file of the player. Live, it asks, and writes the answer down when it is not the default of its
  type. In a rerun it gives the answer back and asks nothing.

**The file** (`journal/file.rs`): a line that names the format, a line of JSON (`Header`: the build,
the seed, the world, the options), then a deflate stream of ticks, flushed every second. A solo
world goes with it as it was when it opened, in `<journal>.world/`: links for the files a save never
writes in place (chunks, chests), copies for the others.

**The check** (`journal/fingerprint.rs`): once a second, a hash of the players, of the items, of the
blocks near the players and of the mobs near them; at each tick, how many times the dice were drawn
and which answers were asked for. A rerun names the first tick that differs.

**A crash** leaves its last tick without an end: the rerun goes into it, with a debugger or more
logs if need be.

## What ends a journal

What the build cannot play again: an agent that acts in the world (`/agent`, `/claude`), and the
content or a mod read again. The journal then stops at the tick before.

## Writing code that reruns

- Draw from `shared::dice::rng()`.
- Ask the outside through `heard`, from the thread of the server. A new `Source` goes last.
- Do not let the order of a `std::collections::HashMap` decide anything: its hasher is seeded by the
  machine. Sort, or take Bevy's; one of Bevy's filled in the order of a `std` one is no better.
- `crates/server/tests/determinism.rs` plays a night twice; `crates/server/tests/reruns.rs` plays
  every game of the network and a solo world with a client, then reruns their journals.

## Not done

4. The films whole, with a timeline.
5. Reports sent to the hub, and read there.
6. Snapshots in the middle of a journal: shared worlds, and starting near the bug.
