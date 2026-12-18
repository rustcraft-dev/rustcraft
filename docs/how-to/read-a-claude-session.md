# Read a session of /claude

Before any hypothesis on what `/claude` did, read what it did: `just claude-run`.

The black box of `/claude` (`crates/server/src/agent/blackbox/`) writes, while a world is open,
every request the player (a friend, the watch, a routine) made of Claude, and everything that
followed: what Claude was sent and answered, each tool it called with its arguments and its answer
whole, what changed in the world, what the piloted body thought and where it went, and how the
player reacted. `tools/dev/claude_run.py` reads it back. It compiles nothing.

```sh
just claude-run                       # the last session of the game folder .run/client-1
just claude-run 4                     # its request 4, whole
just claude-run --session DIR         # another session: its folder, or its name in --dir
just claude-run --session DIR 4       # a request of that session
just claude-run --dir GAME_FOLDER     # the sessions of another game folder
just claude-run --stats               # every session kept
just claude-run --json                # the same story as JSON, for a script or a brief
just claude-run --json 4              # one request as JSON, every line of it
```

The sessions of a player's game are in `<game folder>/agent/sessions/`; `--dir` takes the game
folder, its `agent/` folder or the folder of the sessions. The game keeps the newest ones and
removes the oldest as a session opens.

## A session

`just claude-run` prints, in Markdown:

- the head: the build (version, commit, whether it was dirty), the world (seed, mode, difficulty,
  solo or not), the models of the parts, when it opened and closed, what it cost in dollars, and
  what recording it cost the server (lines, bytes, milliseconds a tick);
- one line per request: its kind, its message, how long it took, its cost, its outcome and its
  signals. A request that follows another (the player corrects it) says which;
- the requests with signals, in detail: the tools refused and why, what Claude said it did, the
  paths the body was refused, the incidents;
- the chronology of the session, without its noise (what each message used, what Claude read
  again, the periodic samples of the body, the counters of the client). An event the reader does
  not know is shown as it is.

The first time it reads a session that is over (closed, or older than the newest), the reader
writes this text beside it in `summary.md`, and leaves a `summary.md` it finds alone.
`--no-summary` writes none.

## A request

`just claude-run <N>` prints the request `N` whole:

- where it came from, its thread, its language, its model and the fingerprint of the system prompt
  (`crates/server/src/agent/guide.rs`), its outcome, time, cost, turns, calls and tokens;
- the context Claude was sent (`[Game: …]`), whole;
- every turn of Claude in order: what it read, what it said, each call of a tool with its
  arguments and the answer with its time;
- its effects on the world, the paths of its pictures (`before.jpg`, `after.jpg`), the player's
  reaction (an undo, a refused proposal, the hand taken back, the next message that corrects it);
- for a request that piloted a body: the needs raised with the values that raised them, the
  targets chosen and where they came from, the paths refused with the rule that refused them,
  the lines of the brain, the legs, the body and the client in order (the client's are in the
  session's `client.jsonl`: each second of a pilot, the frames of Claude received, played,
  replayed, stale and lost, and the corrections of the position by the server; when the hand is
  taken and given back, and by whom), and each incident
  (`incidents/NN-<type>/`): its `incident.json`, its picture, and the blocks around it from
  `cells.ron`, in horizontal slices from the top (`@` the body's feet, `X` its target, a legend
  of the blocks).

## Replaying a request

- `just claude-run <N> --case` prints the request `N` as a case of the bench
  (`crates/server/src/agent/bench/cases.ron`, [Run the bench of /claude](./run-the-claude-bench.md)):
  its message as it is, the seed of the world, where the player stood (`start: At(x, y, z)`) and
  the tick (`time: Tick(n)`). One check is held (`Answered`); the others are proposed in comments
  from what the request did (the blocks it changed, the size of its work, its signals), to read
  before keeping them. When the game wrote the case itself (`record.case` of `request.json`), it
  is printed as it is.
- `just claude-run <N> --trial [INCIDENT]` prints an incident of the body of the request (the
  first, or the one named, as `01-stuck`) as a trial of the arena ([Run the arena](./run-the-arena.md),
  "Trials"): the seed, the cell of the feet, the health and the food at the incident, the tick,
  the goal (`Finish` and its stage, or `Have`), what the player held when it asked, and the
  expectation, the stage passed in less than 3 times its time in the arena. A `trial.ron` the game
  wrote beside the incident is printed as it is.

The same texts are the admin's "Copy as bench case" and "Copy as arena trial" of a report sent
to the hub.

## The kinds, outcomes and signals

They are named as in the reports sent to the hub (`docs/reference/architecture/telemetry.md`,
"Claude reports"), so that a session read here and a request of the admin say the same:

- kinds: `play` (Claude took the body: `take_hand`, `body_goal`), `script`, `propose`, `build`
  (a tool that changes the world), `routine` (a routine or the watch), `question`;
- outcomes: `succeeded`, `corrected`, `failed`, `abandoned`, `running` (`request.json` writes
  `done` for `succeeded` and `interrupted`, the world closed on it, for `abandoned`);
- signals: `undone`, `rephrased`, `proposal_refused`, `hand_taken`, `repeated_error`,
  `said_not_done`, `body_stuck`, `outlier`, `no_effect`.

A signal the session did not write in `request.json` but that its lines show is derived by the
reader and marked `*`: the same tool failing twice on the same arguments, a request corrected by
the next, Claude saying it built while its building tools all failed (a simple heuristic on its
words), a request of more than 3 times the median time or cost of its kind.

## Every session

`just claude-run --stats` reads every session kept: per kind, the requests, the share that
succeeded, the outcomes, the mean cost and time; the tools that fail most, with their most
frequent answer; the signals by how many requests show them.

## The folder of a session

```
agent/sessions/<date>-<world>/
  session.json            the build, the world, the models; once closed, its end and its cost
  timeline.jsonl          every line of the session, its long strings cut
  summary.md              what `just claude-run` prints, once the session is over
  requests/<NNNN>/
    request.json          the request: origin, message, context, outcome, cost, signals
    claude.jsonl          every event of Claude Code, whole
    request.jsonl         asked, the end of each turn
    tool.jsonl world.jsonl player.jsonl brain.jsonl legs.jsonl body.jsonl ...
    before.jpg after.jpg  the world around what it changed
    incidents/NN-<type>/  incident.json, cells.ron, shot.jpg
```

Each line is a JSON object with `t_ms` (since the session opened), `tick`, `day`, `req` (absent out
of a request), `thread`, `src` and `ev`, then its own fields. A file or a field that is missing is
no error: the reader shows what there is.

`cells.ron` holds the blocks around an incident: `origin: (x, y, z)`, the lowest corner, `size:
(x, y, z)`, `palette: ["air", ...]` and `cells: [...]`, the index in the palette of each cell, x
first, then z, then y; `body` and `target` optional positions. One in another shape is said not
drawn.

## The traces of before

The traces of the threads written before the black box (`<game folder>/agent/traces/`) are read
by `just claude-traces`. The bench (`docs/how-to/run-the-claude-bench.md`) writes its own report.

## Its tests

`python3 tools/dev/test_claude_run.py` reads the example session of
`tools/dev/tests/claude-sessions/` (a question, a hut and its correction, a body sent for coal
that gets stuck) and sessions it writes itself. The CI runs them in the job `test-hygiene`.
