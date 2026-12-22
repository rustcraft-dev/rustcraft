# Run the arena of the bodies

The arena (`crates/server/src/agent/brain/arena.rs`) plays whole games of survival with a body of
Claude, headless, on a world generated from a fixed seed: hostile mobs at night, hunger, death and
respawn, as for a player. Each challenge gives the body one goal (`brain::goal::Pursue`, what
`body_goal` starts) from an empty inventory, played through its brain as a body of Claude plays
it: its instincts first (it fights, flees, swims and eats by itself):

- `arena_a_first_pickaxe`: the first pickaxe that harvests stone, within a day;
- `arena_a_first_pickaxe_from_an_islet`: the same from the sandy islet out at sea the bench of
  /claude starts from (seed 20261214), no tree within a hundred blocks: the sea crossed, its
  Drowners lived through;
- `arena_a_stone_pickaxe_from_an_islet`: from the same islet, the pickaxe of the tier over the
  first (stone to mine, a table, sticks), within a day;
- `arena_a_field_from_nothing`: a crop farmed from nothing (a hoe, seeds, a field tilled,
  planted, waited for and reaped), within two days;
- `arena_a_diamond_from_nothing`: a diamond, within four days;
- `arena_three_nights`: three days and nights busy with a long goal, without dying.

- `arena_a_staircase_begun_on_a_tree_top_gets_down`: a staircase begun on the leaves of a tree
  (ignored as a defect).

## Saved states and the stages of the route

A challenge starts from a saved state (`Saved`): the world (a seed and a spot of it, a world built
for the challenge, or a seed with something built over it), the height of the body (on the ground,
on the top of a tree, or in a pocket dug for it underground), what it holds (its armour worn), the
difficulty and the hour. `run` plays its goals from there, each to a cap of ticks, and tells how
it went: reached or not, the ticks, the deaths, each time the body got stuck and where, the steps
played, the failures, the events that would have woken Claude, and what the body stood in at the
end.

The stages of the route to the Ember Mother (`assets/codex/guides/progression.fr.md`) are each a
challenge (`arena/stages.rs`), from what the stages before give: the first pickaxe; the stone
tools and a furnace; bronze; the iron pickaxe; the rest of the iron gear; down to the Furnace;
a diamond from the Depths; the compass of the depths; the potions of fire resistance; the lair;
the Ember Mother. The pickaxes are read from the tiers of the content and the heights from the
depth tiers. The stages no goal of the brain plays yet are ignored as defects, with the result
they expect. A stage takes seconds to minutes: a day of the world is about a minute on a desktop.

`arena_finish_the_game_from_nothing` (`arena/finish.rs`) plays every stage one after the other in
one world from an empty inventory, each goal with the cap of its stage, and stops at the first
stage not passed: `ARENA finish: …` lines tell each stage passed or failed, and the last one how
many, the ticks, the deaths, the times stuck and the events that would have woken Claude.

```sh
just arena                       # every challenge, one after the other
just arena arena_three_nights    # one of them
just arena stage_                # the stages of the route, one by one
just arena finish                # the whole game, stage after stage
```

The quickest stages (the first pickaxe, the stone tools, bronze, the iron pickaxe, a diamond)
are not ignored: they run with the other tests of the server. Bronze is played in Peaceful: a
hostile, which spawns at random, could take all the body holds with the day too short to start
again. Down to the Furnace is quick too,
but its outcome varies with the load of the machine (the chunks of the depths come from the
generation threads, at a tick that depends on them): it runs only in the arena.

Each challenge prints one line:

```
ARENA diamond: reached in 21734 ticks (0.9 days), 0 deaths, food 12, health 20, steps 16/16, last: goal reached: have 1 diamond
```

The challenges are ignored by the CI and freeze nothing: they tell how well the brain plays a real
world, and a change of the planner, the skills or the instincts is measured by running them before
and after. A challenge that is not met fails its test, with its line printed above.

## Trials: a moment of a game replayed

A trial (`arena/trials.rs`) replays what went wrong in a real game: a folder of
`crates/server/src/agent/brain/arena/trials/`, named as the trial, with its `trial.ron`:

```ron
(
    name: "stuck-coal-under-feet",
    from: "the game, the request, what went wrong",
    world: Seed(2640073401),     // or Region(chunks: "chunks", seed: …), a region saved by a game
    feet: (388, 78, 268),        // the cell of the feet of the body
    inventory: [],               // ("oak_planks", 12), by the names of the items
    health: 20,
    food: 20,
    difficulty: Normal,
    time: 13747,                 // the tick of the world
    goal: Finish,                // or Have(item: "coal", count: 8), ReachY(y)
    stage: 2,                    // for Finish: the stage under way, from 1
    expect: (ticks: 12000, times: 3.0),
)
```

The body starts with its feet in that cell, holding that, in the world of the seed (or in the
chunks saved beside the file, those not saved generated from the seed). Its goal is played as
Claude plays it: a question of the body is answered by giving the goal again, twice at most.
With `Finish`, the stages before the trial's are played first, each in half a day at most; the
trial passes when its stage passes in less than `times` × `ticks`, its time in the arena.
`ARENA trial <name>: …` lines tell how it went. `just claude-run <N> --trial` writes a `trial.ron` from an
incident of the black box.

A trial is a test of `trials.rs` (`arena_trial_<name>`), ignored: as a defect it replays
(`#[ignore = "defect: …"]`) while it fails, and it stays ignored once it passes, since the arena
varies with the load of the machine. `every_trial_reads_and_starts_from_what_it_says` reads every `trial.ron` with the other
tests.

```sh
just arena arena_trial_          # every trial
```

`stuck-coal-under-feet` is the game of the 17/12: the body stuck at stage 2 under the coal 15
blocks under its feet. On the 18/12 the arena got stuck once at the same place, then passed.

The quick tests of the same code, in small worlds built for them, run with the others:
`cargo test -p server --lib brain::`. `brain::goal::tests::a_body_from_nothing_mines_a_diamond`
(ignored too) plays the diamond in a built world, with ore in every layer.
