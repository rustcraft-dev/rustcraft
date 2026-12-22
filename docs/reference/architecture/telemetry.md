# Telemetry: crashes and performance

What the game, its launcher and the servers of the hub tell the hub when the player agreed: every
crash with what explains it, every stay in a world with its measures. The hub's side (routes,
limits, retention, admin pages): `apps/hub/README.md`, "Performance telemetry" and "Crash reports".

## Who agreed

`rc_telemetry::consent`. The switch of the account page of the website (`PUT
/v1/account/telemetry`) is the value every device starts with; the game reads it at its start, at a
login and every 5 minutes (`GET /v1/me`, `crates/client/src/perf_report/telemetry/consent.rs`). The
game's own switch (Data → "Performance and crash data") shows whether this device sends, and
flipping it sets this device apart:

- set apart, the device keeps its value whatever the account says, while the two differ;
- once the account says the same as the device, the device follows it again (`Consent::settle`);
- what was set logged in to an account holds for that account only, not for another nor logged out;
- logged out, nothing is sent unless the switch is turned on there.

What was set (`choice`: `account` for a device that follows, `on` or `off`, and `choice_of`, the
account it was set for) and the last answer are in `telemetry.json` of the game folder, so a crash
of the start is sent too. A player who had turned the performance data on before that file existed
stays on.

The launcher shares `telemetry.json` between its installations, with the other settings.

## A run and its watcher

`rc_telemetry::run`. Each process of the game keeps a folder, `telemetry/runs/<run>/`: who it is,
what it does each second (state, interface, window, camera, settings, the memory left on the
graphics card and in the computer), its log, each panic with
its stack, the signal or exception that killed it with its stack (`native`), how it ended. Each
line is handed to the system as it is written, so it outlives the process whatever ends it.

`rc_telemetry::watcher` is a second process of the same binary (`client --watch-run <folder>`),
started first thing. It reads a pipe whose other end the game holds: the system closes it when
the game dies. It then makes the `RunReport`, sends it at once with what the spool still holds,
and sends it again with the report the system wrote (macOS's `.ips`, `coredumpctl`'s stacks,
the line of the kernel that killed it for want of memory) when there is one. While the game runs it tells the hub of a panic the game goes on after, and of
a window in focus that says nothing for 20 s. What it cannot send waits in the spool for the next
start.

| How the run ended | `outcome` |
|---|---|
| Asked (window closed, Quit, its terminal closed), even killed while it closes | `quit` |
| A panic | `panic` |
| An error of the GPU or of the app, whatever panics after it | `error` |
| A signal, an exception of Windows | `signal` |
| It no longer answered, then ended | `hang` |
| The launcher saw it end before it was up | `no_start` |
| No word: killed, out of memory, power cut | `lost` |

Without the player's agreement the folder is deleted at the end, never sent.

A game that closes for a reason the player can act on says it (`Run::explain`): the watcher shows
it in a window of the system (`rc_telemetry::notice`), whether the player agreed or not. Today,
the memory of the graphics card being full: see `crates/client/src/world/rendering/video_memory.rs`,
which also warns before and draws the world less far. `RUSTCRAFT_VIDEO_MEMORY_PERCENT=10 just play`
gives the game a tenth of what is left on the card, to see it.

The others:

- **The launcher** (`apps/launcher/src/crash_report.rs`) names the run it starts (`RUSTCRAFT_RUN`) and,
  when it fails, sends its exit code and its output; the hub joins the two. It is all there is for
  a game that could not start.
- **Android** has no watcher: the next start of the app sends the run (`run::sweep`).
- **A browser page** sends its panics itself (`sendCrash` of `apps/web/play/index.html`).
- **A server of the hub** sends each panic from its hook (`crates/server/src/perf/telemetry.rs`).

## A stay in a world

`crates/client/src/perf_report/telemetry/`. The first batch goes after 10 s, then one a minute; the whole
report goes when a moment struggles and at the end of every stay. A browser page measures nothing.

## What is left out

`rc_telemetry::scrub` takes the game folder, the home folder and the account's session out of
every text. The chat is never in the log.

## Reading a crash

The admin's Performance → Crashes page; for an agent, `just crash` (the list) and `just crash
<run>` (the whole report), or the digest, which names the runs. A test that really kills processes
each way: `cargo test -p rc_telemetry --test deaths`.

## Claude reports

The black box of `/claude` (`<game folder>/agent/sessions/`) keeps, for each request made to
Claude, what it was asked, what it did and what came of it. With "Claude reports" on, the game
sends each finished request to the hub, which keeps it 30 days for the admin's Reports → Claude
pages. It is the contract between the game (`crates/`) and the hub (`apps/hub/src/telemetry/claude.rs`).

### Who agreed

A second choice of `telemetry.json` (`claude`, `claude_of`), apart from the performance one and
with the same rules. Logged out, nothing is sent, whatever was set, and the switch is disabled.

- The account's switch is the second one of the account page of the website,
  `PUT /v1/account/claude-reports` with `{"on": true|false}`; it is off for every account until
  turned on. `GET /v1/account/me` tells it as `claude_reports`.
- The game reads it where it reads the performance one: `GET /v1/me` answers
  `"claude_reports": true|false` beside `"telemetry"` (a hub that does not know leaves it out:
  the game keeps what it was told last).
- a report says as its `consent` whether the device follows the account (`account`) or was set on
  apart from it (`on`): the hub refuses the first when the account has it off.

### In the game

The settings' Data tab holds both switches, each with a line that says what goes now and a note
that says what it is, and "See what was sent", which opens `agent/sent/`. There is no button to
erase what was sent (the one of the performance data went with it).
`crates/client/src/perf_report/telemetry/claude.rs` runs a thread that, once a minute while the
choice and the account say yes, packs and sends (`rc_telemetry::claude`):

- only the requests begun after the reports were turned on go: `agent/outbox/state.json` keeps
  that moment (`active_since`), the first turn the choice and the account say yes, and forgets
  it when they no longer do, so that turning them on never sends the past;
- a request is packed into `agent/outbox/<session id>-<n>.json.gz` once its `outcome` is no
  longer `running` and no message may follow it any more (2 minutes after its end, or its
  session closed), and again when its `request.json` changes after; `agent/outbox/state.json`
  keeps the id of each session, the fingerprint of each request packed and the bytes sent today;
- what leaves is filtered first: a friend's message is replaced wherever it is written, what
  looks like a key (`sk-ant-…`) and the player's folders and session are taken out;
- the outbox goes oldest first, 20 MB a day (UTC) at most; a refusal (403) drops the report and
  waits, a failure keeps it and waits longer, up to an hour.

### `POST /v1/telemetry/claude`

One finished request a call, from the folder the game made of it (`agent/outbox/`).

- `x-rustcraft-telemetry: <installation id>:<key>`, the installation's key, as for
  `POST /v1/telemetry/runs`; and `Authorization: Bearer <game session>`, the account logged in.
- The body is always gzip JSON, 4 MiB at most as sent and 16 MiB once decompressed.
- `200 {"stored": true}`: stored, or stored again over the same request (`session.id`,
  `request.n`): sending one twice is harmless.
- `403 forbidden`: no account, or `consent` is `account` and the account's switch is off.
  The game drops the report and asks `GET /v1/me` again; it never sends it again as it is.
- `401 unauthorized`: the installation's key is unknown: register again, then send it.
- `429 rate_limited` (with `Retry-After`): 30 a minute, 500 a day for an installation. Keep it
  in the outbox and send it later.
- `400 invalid_request`, `413`: the report is malformed or too large: drop it.

```json
{
  "schema": 1,
  "consent": "account",
  "session": {
    "id": "5b1e…",
    "started_at_ms": 1766000000000,
    "build": {"version": "0.30", "commit": "aa5e3d6fa", "dirty": false, "profile": "release"},
    "platform": "linux",
    "seed": 2640073401,
    "mode": "survival",
    "difficulty": "normal",
    "models": {"main": "opus"}
  },
  "request": {
    "n": 3,
    "follows": 2,
    "thread": 0,
    "origin": "player",
    "kind": "play",
    "message": "prends le controle de mon joueur et termine le jeu",
    "language": "fr",
    "context": "[Game: {…}]",
    "outcome": "failed",
    "started_at_ms": 1766000123000,
    "duration_ms": 341000,
    "cost_usd": 1.41,
    "turns": 7,
    "model": "opus",
    "prompt": "v31 3f2a…",
    "signals": ["hand_taken", "body_stuck", "outlier"],
    "record": {}
  },
  "claude": [],
  "timeline": [],
  "effects": [],
  "incidents": [],
  "images": [{"kind": "before", "jpeg": "<base64>"}]
}
```

- `schema`: 1. `consent`: `account` or `on`, the game's choice that let the report go.
- `session`: the black box's session (one folder of `agent/sessions/`). `id` is a UUID the
  game makes for it; `build` as in the performance batches; `seed`, `mode`, `difficulty` and
  `models` (role → model) from its `session.json`. Never the name of the world.
- `request`: what the hub lists and counts, from `request.json`.
  - `n`, the request's number in the session (`req` of the lines); `follows`, the `n` of the
    one it corrects, or `null`; `thread`, its thread.
  - `origin`: `player`, `friend`, `routine`, `watch` or `agent` (a child thread).
  - `kind`, which the game decides from what the request did: `play` when Claude took the
    player's body (`take_hand`, `body_goal`), else `script` when it ran a script, else `propose`
    when it proposed, else `build` when it changed the world, else `routine` for a routine or a
    watch, else `question`. Anything else is kept as `other`.
  - `message` whole (a friend's is the text `message from a friend`), `language`, and `context`,
    the whole `[Game: …]` Claude was given.
  - `outcome`: `succeeded`, `corrected` (a later request follows it), `failed`, `abandoned`
    (the player stopped it or took the hand back) or `running`.
  - `started_at_ms`, `duration_ms`, `cost_usd`, `turns`, `model`, `prompt` (the version and
    fingerprint of the system prompt).
  - `signals`, by name: `undone`, `rephrased`, `proposal_refused`, `hand_taken`,
    `repeated_error`, `said_not_done`, `body_stuck`, `outlier`, `no_effect`. 16 at most; an
    unknown name is kept as it is.
  - `record`: the whole `request.json`, kept as it is and shown in the admin. When the game made
    the request's bench case (`case.ron`, lot 6 of the black box), `record.case` holds its text:
    the admin's "Copy as bench case" gives it, else one the hub proposes from the message and
    the seed.
- `claude`: the lines of the request's `claude.jsonl`, whole, as written (the common schema of
  the black box: `t_ms`, `tick`, `day`, `req`, `thread`, `src`, `ev`…). The hub reads one kind
  of line itself, the answers of the tools, for the Tools page:
  `{"ev": "answered", "tool": "body_break", "ok": false, "ms": 48, "text": "out of reach"}`: a
  refusal is counted by its `why`, else by the first line of its `text`.
- `timeline`: the request's lines of `timeline.jsonl` (each 2 KiB at most), for the
  chronology of its page. `effects`: its `tool/effect` and `world/*` lines (`edits.jsonl`).
- `incidents`: one object per `incidents/NN-<type>/incident.json` of the request, whole, with
  at least `type` (`stuck`, `death`), `goal` (what the body was after: `torches`, `stage 2 of
  9`…) and `reason` (why it stopped, in a few words), and `summary`, a sentence for a person,
  when the game can say it, and `trial`, the text of its `trial.ron` when the game made one
  (the admin's "Copy as arena trial"). The admin groups the incidents by `goal` and `reason`. `cells.ron`
  and `shot.jpg` stay on the player's machine.
- `images`: 2 at most, `before` and `after`, JPEG (512 px at most, 512 KiB at most each),
  base64.

Arrays hold 5000 lines at most each; a line is any JSON object. What leaves the game is
filtered first (`agent/sent/` keeps a copy of the last report sent): never the chat between
players, the Claude account or anything like a key (`sk-ant-`…).

### On the hub

`claude_sessions`, `claude_requests` (the request, its lines and incidents as JSON) and
`claude_images`, kept 30 days (`telemetry::retention`). Deleting the account deletes them; so does
`DELETE /v1/telemetry/installations/{id}`. There is no button to delete them otherwise, in the game,
on the account page or in the admin. The admin reads them at `/v1/admin/claude/*`, and
`just claude-digest` gives an agent the period as text, the failed requests first.
