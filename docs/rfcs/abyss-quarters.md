# The quarters of the Abyss

Eight places beside the shaft, each made by one agent at the same time as the others, in the one
pack `abyss`, without building the engine. The owner accepted the study and its five decisions on
2027-01-01 (« oui à tout, commence par la découpe en quartiers »). This is the contract they
share; the crates are in `assets/content/abyss/mod/`.

## Why quarters

Of the 131 commits of the Abyss before this, 47 changed `common/src/lib.rs`, 35 `abyss.ron`, 27
`chunk.rs`, 27 the worldgen and 22 the gameplay: a new block alone changed an enum, a palette and
two lists. A quarter adds its blocks, its shape, its creatures and its state in files of its own.

| Crate | What it is |
|---|---|
| `common` | The shaft as it is: frozen, but for its own faults |
| `contract` | The volumes, and the traits `Quarter` (the chunks) and `Life` (the live world) |
| `bench` | What every quarter is tested against, and its pictures |
| `quarters/<name>` | One quarter: `quarter()` and `life()`, wired into both mods, empty at first |
| `worldgen`, `gameplay` | The shaft's wrappers, which run the quarters after it |

## The contract

- **Its volume** (`contract::volumes`). Halls in whole rock, and gates that cross the shaft's
  own work to join it. A cell out of it is never written, and the test of the quarter fails on
  the attempt. Positions are around the centre column, so a quarter is at the same place in
  every world; the wall (`World::wall_radius`), the ground and its own draws change.
- **Its blocks, by name** (`Blocks`), and its content in `assets/content/abyss/<name>.ron`: a
  pack reads all its `.ron`. Its blocks, items, mobs, commands and places start with `abyss_`.
- **Its plan, late.** Made at the first chunk that needs it, never in `quarter()`: the pack
  has 2 s to load, and the shaft takes most of them.
- **Its state, apart** (`Life::save`). A quarter that changes its layout loses its own state at
  most. Without a quarter that keeps something, the state of the pack is the shaft's as before,
  and the worlds saved before the quarters load as they did.
- **Its budget.** 3 MiB held (tested), 64 KiB of state, and in a chunk, natively, 2 ms: the
  game allows 100 ms a chunk in wasm, with the shaft's part. `preview` prints the time; no test
  looks at a clock.
- **One pace.** `Life::tick` comes every 4 ticks. A quarter never asks for `every`.
- **Its part only.** An event goes to every quarter: a hook looks whose it is first.

What a quarter must see to itself:

- In the gates, look before writing (`Canvas::get`): a needle, a curtain of water or a gallery
  may be there in some world.
- Over y -72 the engine has caves, water and lava; under it, whole rock. Water laid in a hall
  stays still only if the flow would leave it so.
- The floor of the world is the lowest region of the pack. Only the Molt goes under the lake,
  and the worlds get deeper the day it has a region.
- The chunks already generated in a world never change: a quarter is looked at in a new world.

## The volumes

Blocks from the centre column, y of the world. The shaft's own work stops about 310 from it.

| Quarter | Where | Hall | What it is meant to be |
|---|---|---|---|
| `ropeworks` | north, Rim | y -70 to 20, z -320 to -276 | The workshops where the ropes of the descent were made |
| `great_winch` | south, Rim to Lagoon | y -250 to 40, z 312 to 348 | A lift shaft from the land to the Lagoon, to set going again |
| `glass_organs` | east, Green Deep | y -240 to -100, x 312 to 500 | Caverns of glass pipes the wind plays |
| `rootwood` | west, Green Deep | y -250 to -100, x -500 to -312 | A maze of giant roots, where things climb |
| `salamander` | west, drowned caves | y -390 to -265, x -500 to -312 | The flooded halls of the beast of les Yeux |
| `hanging_orchards` | east, inverted forest | y -770 to -420, x 312 to 500 | A lost garden in terraces, tended upside down |
| `molt` | under the lake | y -1090 to -830, 290 around | The huge shed skin of something |
| `waystations` | north, three relays | the lip, y -140, y -445 | The relays of the descent, and the hermit who keeps them |

The table in `contract/src/volumes.rs` is the one that counts. Its tests hold what bounds it: no
two quarters share a cell, the shaft leaves every hall whole on the six test sites, nothing over
y -72 past 350 blocks (the lair of the Ember Mother may be there), nothing past 500 (the sky well
holds 1024 across). Only who integrates changes it.

## The charter

Eight authors, one Abyss.

- **Materials.** The shaft's stones first: limestone, slate, the terracottas of its beds, and
  travertine, rootstone, gloomrock with the depth. What people built is hewn stone, dark wood,
  chain and bronze, worn and broken: nobody has lived here for long. A quarter adds one
  material of its own, which the others do not use, and six new blocks at most.
- **Light.** The teal shows the way, the amber air or rest, the violet a dead end, as in the
  drowned caves. Each quarter has one dominant light, and dark between its lamps.
- **Scale.** A way in low enough to hide what follows, one great view, one thing to find away
  from the way. Nothing flat or straight over 12 blocks but what was built.
- **The dead.** What happened is read in the place, never told: no text over a line, no book.
- **Names.** Plain words for a thing seen, as Rootstone, Glowcap, Mist Snatcher. French and
  English at least, in the `name` of the content file. No invented language.
- **Danger.** Each creature has a tell and a way to be avoided without a fight.
- **Sound.** Silence, then one sound that belongs to the quarter.

## Working on a quarter

An agent writes in `mod/quarters/<name>/`, `<name>.ron` and its own assets (textures, models,
sounds named `abyss_*`), and nowhere else. It never builds `client`, `server` or
`rustcraft-game`, and never runs the whole suite. From the root of its worktree:

```sh
M="--manifest-path assets/content/abyss/mod/Cargo.toml --target x86_64-unknown-linux-gnu --profile mod-test"
export CARGO_TARGET_DIR=target/mods/abyss CARGO_BUILD_JOBS=1
# 1. the quarter keeps to its contract, and its own tests
tools/dev/cargo.sh test $M -p <name>
# 2. its pictures, through a point or the middle of its hall, and what it costs
tools/dev/cargo.sh run $M -p <name> --example preview_<name> -- [x y z]
# 3. the mods, which a running game reloads
tools/dev/build-mods.sh --play abyss
```

It notes what it lacks in the engine, or in a shared file (the line of a message in
`assets/lang/`), for who integrates, and goes on without it.

Who integrates rebases one quarter at a time, runs the native tests of the whole mod and
`cargo test -p server --test it abyss_pack::` once for each, looks at its pictures in the game
against the charter, and builds `play` once at the end of a wave.
