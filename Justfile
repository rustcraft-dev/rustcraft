# Git for Windows' own sh: its installer leaves it out of the PATH. (`[windows] set shell`, which
# replaces this setting, is unknown to the just of Ubuntu and Debian)
set windows-shell := ["C:/Program Files/Git/bin/sh.exe", "-cu"]

# rustup's cargo, found in the very terminal that ran `just install`, and before any other
# (no home_directory(): the just 1.21 of Ubuntu 24.04 lacks it)
home := env_var_or_default("USERPROFILE", env_var_or_default("HOME", ""))
export PATH := env_var_or_default("CARGO_HOME", home / ".cargo") / "bin" + (if os_family() == "windows" { ";" } else { ":" }) + env_var("PATH")

# This folder, with `/` on Windows too: sh would eat the `\` of a path
root := replace(justfile_directory(), '\', '/')

# On Windows, Bevy is linked in the binary, as in a release: as a library it exports more symbols
# than a DLL may (65535)
features := if os_family() == "windows" { "--no-default-features" } else { "" }

# The Cargo profile of the archives. On macOS `release`: the build of `dist` failed on the CI's Mac
# (3 cores, 7 GB of memory)
dist := if os() == "macos" { "release" } else { "dist" }

# Lists the recipes (bare `just` must never do anything destructive).
default:
    @just --list

# Installs all that `just play` needs: the system packages, Rust and its toolchain, on Linux, macOS
# and Windows (tools/dev/install.sh). Run again, it installs only what is missing.
install:
    sh tools/dev/install.sh

remove-game-folders:
    rm -rf .run

create-game-folders:
    # The run folders were in appdata/ before: keep their worlds
    if [ -d appdata ] && [ ! -e .run ]; then mv appdata .run; fi
    mkdir -p .run

    # client 1
    mkdir -p .run/client-1 .run/client-1/saves
    touch .run/client-1/servers.ron

    # client 2
    mkdir -p .run/client-2 .run/client-2/saves
    touch .run/client-2/servers.ron

    # server
    mkdir -p .run/server .run/server/saves

debug: create-game-folders (build-mods "--play")
    @echo "[just debug] building workspace (profile=dev)..."
    @t0=$(date +%s); tools/dev/cargo.sh build && echo "[just debug] done in $(($(date +%s) - t0))s"

release: create-game-folders build-mods
    @echo "[just release] building workspace (profile=release)..."
    @t0=$(date +%s); tools/dev/cargo.sh build --release --no-default-features && echo "[just release] done in $(($(date +%s) - t0))s"

# Runs the client at release speed with a fast rebuild (the `play` profile), the mods built
# without their LTO (`mod-play`): an edit of a mod or of the SDK rebuilds in seconds. Built
# through tools/dev/cargo.sh first, so that cargo-gc drops the stale `play` builds; `cargo run`
# then only starts it. Extra arguments go to the client.
play *args: create-game-folders (build-mods "--play")
    @echo "[just play] [1/2] building client (profile=play)..."
    @t0=$(date +%s); tools/dev/cargo.sh build --profile play --package rustcraft-game --bin client {{features}} && echo "[just play] [1/2] client built in $(($(date +%s) - t0))s"
    @echo "[just play] [2/2] launching client..."
    cargo run --profile play --package rustcraft-game --bin client {{features}} -- \
        --game-folder-path {{root}}/.run/client-1 \
        --assets-folder-path {{root}}/assets {{args}}

# The `dist` profile, Bevy linked statically, no file watchers, the mods with their LTO. Very slow
# to rebuild (LTO): iterate with `just play`. Extra arguments go to the client.
# Runs the client as the players get it, for the best frame rate.
play-release *args: create-game-folders build-mods
    @echo "[just play-release] building & launching client (profile=dist)..."
    cargo run --profile dist --no-default-features --package rustcraft-game --bin client -- \
        --game-folder-path {{root}}/.run/client-1 \
        --assets-folder-path {{root}}/assets {{args}}

# The cargo profile of `just client` and `just server`: `dev`, `play` (release speed, quick to
# rebuild) or `release`, set before the recipe: `just profile=play client 2`.
profile := "dev"

# Runs client N, with its own game folder (.run/client-N) and its own name (PlayerOne,
# PlayerTwo, then PlayerN): two clients and `just server` test multiplayer on one machine. Extra
# arguments go to the client. RUST_LOG replaces the debug logs of our crates.
client n="1" *args="": create-game-folders (build-mods "--play")
    mkdir -p {{root}}/.run/client-{{n}}/saves
    RUST_LOG="${RUST_LOG:-client=debug,server=debug,shared=debug,rc_audio=debug,rc_core=debug,rc_perf=debug,warn}" \
    cargo run --profile {{profile}} --package rustcraft-game --bin client {{features}} -- \
        --game-folder-path {{root}}/.run/client-{{n}} \
        --assets-folder-path {{root}}/assets \
        --player-name {{ if n == "1" { "PlayerOne" } else if n == "2" { "PlayerTwo" } else { "Player" + n } }} {{args}}

# Runs a dedicated server on port 8000, with its game folder in .run/server. Extra arguments
# go to the server. RUST_LOG replaces the debug logs of our crates.
server *args: create-game-folders (build-mods "--play")
    RUST_LOG="${RUST_LOG:-server=debug,shared=debug,rc_core=debug,warn}" \
    cargo run --profile {{profile}} --package server --bin server {{features}} -- \
        --port 8000 --game-folder-path {{root}}/.run/server {{args}}

generate-release-folder: build-mods
    tools/dev/cargo.sh build --profile {{dist}} --no-default-features

    # create folder
    mkdir -p release
    mkdir -p release release/saves release/data release/bin

    # the assets, with the built mods of the packs but not their sources, and the packs of the
    # network in data/network (with their sources), as the game reads them from its data folder
    cp -r assets/. release/data/
    rm -rf release/data/content/*/mod
    mkdir -p release/data/network
    cp -r games/. release/data/network/

    # add config files 
    touch release/servers.ron

    # add other files 
    cp CHANGELOG.md release/
    cp LICENSE.txt release/
    cp docs/ASSETS.md release/

    # copy paste binaries 
    cp target/{{dist}}/client release/bin/rustcraft
    cp target/{{dist}}/server release/bin/rustcraft-server

    # the launcher of the desktop, which names the icon in assets/icons/hicolor
    if [ "$(uname -s)" = Linux ]; then cp ops/linux/rustcraft.desktop release/; fi

generate-release-folder-server: build-mods
    RUSTCRAFT_COMMIT="${RUSTCRAFT_COMMIT:-$(git rev-parse --short HEAD 2>/dev/null || echo unknown)}" \
    RUSTCRAFT_BRANCH="${RUSTCRAFT_BRANCH:-$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo unknown)}" \
    tools/dev/cargo.sh build --profile {{dist}} --no-default-features --bin server

    # create folder
    mkdir -p release
    mkdir -p release release/bin

    # the content files, which define the blocks and items: run the server with
    # `--assets-folder-path data` from the release folder
    mkdir -p release/data
    cp -r assets/content release/data/
    # the built mods of the packs stay, their sources go
    rm -rf release/data/content/*/mod

    # add other files 
    cp CHANGELOG.md release/
    cp LICENSE.txt release/

    # copy paste binaries 
    cp target/{{dist}}/server release/bin/rustcraft-server

# The tasks of the repository written in Rust (tools/xtask), also `cargo xtask <task>`:
#   just xtask changelog          checks the fragments of changelog.d/ and prints the next version
#   just xtask release 0.27.0     assembles them into docs/releases/, CHANGELOG.md and the version
#                                 of the crates; no commit, no tag, no pull request
#   just xtask protocol [--check] regenerates docs/reference/protocol.md from crates/protocol/changes/
#                                 (a release does it too)
#   just xtask docs [--check]     writes the generated pages of docs/reference/ (also `just docs`)
#   just xtask layers             checks that each crate depends only on lower layers
#   just xtask size               lists the source files over 1500 lines
xtask *args:
    cargo run --quiet --package xtask -- {{args}}

# Writes the generated pages of docs/reference/ (cli.md, commands.md, modapi.md) from the code;
# `just docs --check` only tells which differ. See `cargo xtask help`.
docs *args:
    cargo run --quiet --package xtask -- docs {{args}}

# Installs the icon and the launcher of the game for this user: on Wayland, GNOME and KDE show
# the icon of a window only through the desktop file named after its app id (`rustcraft`). The
# launcher runs `just play` in this checkout; EXEC replaces that command.
desktop-entry exec=("just --justfile " + justfile() + " play"):
    #!/usr/bin/env sh
    set -e
    share="${XDG_DATA_HOME:-$HOME/.local/share}"
    mkdir -p "$share/icons" "$share/applications"
    cp -r assets/icons/hicolor "$share/icons/"
    sed 's|^Exec=.*|Exec={{exec}}|' ops/linux/rustcraft.desktop > "$share/applications/rustcraft.desktop"
    gtk-update-icon-cache -q -t "$share/icons/hicolor" 2>/dev/null || true
    update-desktop-database -q "$share/applications" 2>/dev/null || true
    echo "Installed the icon and the launcher in $share"

# Runs the client headless under gamescope for SECONDS with the Bevy Remote Protocol on
# http://127.0.0.1:15702 (the `brp` feature), for an agent to drive it and take screenshots of it.
# Run it in the background; docs/how-to/brp.md lists the calls. Extra arguments go to the client.
brp seconds="240" *args="": create-game-folders (build-mods "--play")
    tools/dev/headless.sh {{seconds}} cargo run --package rustcraft-game --bin client --features brp -- \
        --game-folder-path {{root}}/.run/client-1 \
        --assets-folder-path {{root}}/assets --player-name PlayerOne {{args}}

# The traces of the threads of /claude (crates/server/src/agent/trace.rs), summed up in Markdown: the
# last session of .run/client-1, or FILE (a .jsonl of <game folder>/agent/traces/).
claude-traces *args:
    python3 tools/dev/claude_traces.py {{args}}

# The black box of /claude (crates/server/src/agent/blackbox/, docs/how-to/read-a-claude-session.md):
# the last session of .run/client-1, a request of it (`just claude-run 4`), another session
# (`--session DIR`), every session kept (`--stats`), as JSON (`--json`).
claude-run *args:
    python3 tools/dev/claude_run.py {{args}}

# FILE: a journal or the folder of a bug report, the last journal under .run/ by default. It runs on
# the commit that recorded it; `--with .` on the sources of a folder as they are, to try a fix.
# Plays the journal of a server again, and names the first tick that differs (docs/how-to/rerun-a-game.md).
rerun *args:
    tools/dev/rerun.sh {{args}}

# The bench of /claude (crates/server/src/agent/bench/, docs/how-to/run-the-claude-bench.md): requests
# typed in a generated world with the Claude Code of the computer, scored on their goal, time,
# tokens and a judge's look at pictures of the work. CASES: ids or tags by commas (all if empty);
# MODEL: every part's; JUDGE: the judge's. Writes target/claude-bench/<date>/report.md.
claude-bench cases="" model="" judge="":
    CLAUDE_BENCH_CASES="{{cases}}" CLAUDE_BENCH_MODEL="{{model}}" CLAUDE_BENCH_JUDGE_MODEL="{{judge}}" tools/dev/cargo.sh test -p server --lib agent::bench::claude_bench -- --ignored --nocapture --exact 2>&1 | grep -E '^BENCH|^\||panicked|test result' || true

# The arena of the bodies of Claude (crates/server/src/agent/brain/arena.rs): whole games a body plays
# by itself on a generated world of a fixed seed, a diamond from nothing, three nights alive, a
# first pickaxe; the stages of the route to the Ember Mother from saved states (`stage_`), and the
# whole game stage after stage (`finish`). Long; one line `ARENA <challenge>: ...` each (reached,
# ticks, deaths, stuck, food, health, steps). FILTER picks challenges by name. See
# docs/how-to/run-the-arena.md.
arena filter="arena_":
    tools/dev/cargo.sh test -p server --lib {{filter}} -- --include-ignored --nocapture --test-threads=1 2>&1 | grep -E '^ARENA|^test .*arena|test result' || true

# Validates the content files (`assets/content/rustcraft/*.ron`) as the game reads them, without a
# world, a window or a network: the errors name the file and the key. Pass a folder of `*.ron`
# files to check that one instead. Builds the server only. See docs/reference/content-format.md.
check-content *args:
    cargo run --quiet --package server --bin server {{features}} -- \
        --assets-folder-path {{root}}/assets --check-content {{args}}

# A review map of the biomes (docs/rfcs/biome-atlas.md): the climate of SEED over 16384 blocks
# around the origin, a point every 32 blocks, drawn to target/biome-map/<set>-<seed>-<type>.png with
# the share of each biome. SET is atlas (a new world) or classic (a world saved before the Atlas).
biome-map seed="42" set="atlas" type="default":
    mkdir -p target/biome-map
    WORLDGEN_BIOMES={{set}} cargo run --quiet --release --package server --example worldgen_dump -- \
        climate {{seed}} -8192 -8192 16384 32 target/biome-map/{{set}}-{{seed}}-{{type}}.bin {{type}}
    python3 tools/dev/worldgen_preview.py atlas target/biome-map/{{set}}-{{seed}}-{{type}}.bin \
        target/biome-map/{{set}}-{{seed}}-{{type}}.png
    @echo target/biome-map/{{set}}-{{seed}}-{{type}}.png

# Writes the tokens of Braise, the look of every product (assets/ui/braise.toml), into
# apps/web/ui/tokens.css, apps/launcher/src/ui/theme.rs (module `c`) and assets/ui/theme.ron;
# `just tokens --check` only tells which differ (the CI runs it).
tokens *args:
    python3 tools/dev/tokens.py {{args}}

# The translations (tools/dev/i18n.py, docs/how-to/translate-the-game.md): how much of the game,
# the guides, the packs, the launcher and the sites each language translates; `just i18n fr
# --missing` lists what is left, `--stale` what English changed since, `--stamp fr` records the
# English of what fr translates. Fails on a wrong parameter `{x}` or header, not on a gap.
i18n *args:
    python3 tools/dev/i18n.py {{args}}

# The generators of the assets (`tools/assetgen/`, a uv project): `just assetgen list`, `just assetgen
# run <target>...`, `just assetgen check` (what assets/ and tools/assetgen/assetgen/manifest.toml
# disagree on, without running anything), `audio-lint`, `sound-master`. Needs uv; uv fetches the
# pinned numpy, scipy, Pillow and fontTools (uv.lock) on the first run.
assetgen *args:
    nice -n 19 uv run --quiet --project tools/assetgen assetgen {{args}}

# Checks the sounds and the music of assets/ (`tools/assetgen/audio_lint.py`): each true peak under its
# family's ceiling, and no harsh 2-5 kHz band. Needs ffmpeg, and a Python with numpy and scipy
# (`PYTHON=... just audio-lint`, or `just assetgen audio-lint`, which brings its own). Extra
# arguments: `--tsv FILE` (every measure), path prefixes.
audio-lint *args:
    nice -n 19 "${PYTHON:-python3}" tools/assetgen/audio_lint.py {{args}}

# Builds the mods of the packs to wasm: `<pack>/<crate>.wasm` from each `<pack>/mod/`. `--dev`
# builds them quicker to rebuild, `--play` without the release's LTO; packs named build those
# only (`just build-mods lobby skyblock`), and an unknown name fails with the list of the packs.
build-mods *args:
    tools/dev/build-mods.sh {{args}}

# Builds the mods of PACK at each save of their sources (`tools/dev/mod-dev.sh`), quick to
# rebuild: a server watching its content folder, or a game of the bench, loads each new `.wasm`
# with the mod's state. PACK may be a network pack (`games/<game>`).
mod-dev PACK:
    tools/dev/mod-dev.sh {{PACK}}

# Plays GAME, a game of the official network (`games/GAME`), on the bench: no hub, no
# official server, its mod swapped in at each build of `just mod-dev GAME` (docs/MINIGAMES.md,
# "The bench"). With N above 1, a dedicated bench server on port 8000 and N clients that join it
# (.run/client-1 to N), killed together on Ctrl+C. GAME may be a pack of the content
# (`just bench abyss`): a new world of it, in Creative at the edge of its shaft (N is then 1);
# or `vehicles`, every vehicle of the game at the spawn of a new world, with the Space (N is then 1).
bench GAME N="1": create-game-folders
    #!/usr/bin/env bash
    set -euo pipefail
    if [ "{{GAME}}" = vehicles ]; then
        tools/dev/build-mods.sh --dev space
    else
        tools/dev/build-mods.sh --dev {{GAME}}
    fi
    if [ "{{N}}" = 1 ]; then
        exec cargo run --profile play --package rustcraft-game --bin client {{features}} -- \
            --game-folder-path {{root}}/.run/client-1 \
            --assets-folder-path {{root}}/assets --bench {{GAME}}
    fi
    # built first, so that the runs below only start them (the `play` profile links Bevy
    # dynamically: its binaries run through cargo)
    tools/dev/cargo.sh build --profile play --package server --bin server --package rustcraft-game --bin client {{features}}
    trap 'kill 0' EXIT
    cargo run --profile play --package server --bin server {{features}} -- --port 8000 --game-folder-path {{root}}/.run/server \
        --assets-folder-path {{root}}/assets --network-pack {{GAME}} --bench &
    for i in $(seq 1 {{N}}); do
        mkdir -p {{root}}/.run/client-$i
        cargo run --profile play --package rustcraft-game --bin client {{features}} -- --game-folder-path {{root}}/.run/client-$i \
            --assets-folder-path {{root}}/assets --player-name Bench$i \
            --join 127.0.0.1:8000 &
    done
    wait -n

# The client the rim bench plays (tools/bench-rim/): release, without the default features,
# with the abyss pack built, copied to OUT. The probe in it is off unless RUSTCRAFT_PERF is set.
bench-build OUT:
    tools/dev/build-mods.sh abyss
    tools/dev/cargo.sh build --release --no-default-features -p rustcraft-game
    mkdir -p "$(dirname {{OUT}})" && cp target/release/client {{OUT}}

# The rim bench: `just bench-rim [-n RUNS] [-s "M64r J64 N64"] NAME A=BIN B=BIN`, with
# BENCH_DIR set (tools/bench-rim/bench.sh).
bench-rim *args:
    tools/bench-rim/bench.sh {{args}}

# The game in a browser page (apps/web/play/README.md): builds the site into target/web-site (the
# `play` profile; `--release` for a release, `--dist` for the build of rustcraft.dev), then serves
# it on a free port of 127.0.0.1 until Ctrl+C. Open the address it prints in Chrome (WebGPU).
web *args:
    tools/dev/web-build.sh {{args}}
    python3 tools/dev/web-serve.py

# `cargo check` of the page's crates for wasm32-unknown-unknown, as `just prepush` and the CI run it.
web-check:
    tools/dev/web-build.sh --check

# The sites of rustcraft.dev (apps/web/README.md), in their one bun workspace: installs it, then
# runs a script of apps/web/package.json, `build` (every app) by default: `just sites check`,
# `just sites dev:wiki`, `just sites build:admin`. Not the browser game: that is `just web`.
sites script="build" *args="":
    cd apps/web && bun install --frozen-lockfile && bun run {{script}} {{args}}

# The game on Android (apps/android/README.md): builds the APK, installs it on the phone or the
# emulator adb sees, starts it and follows its log. The client's options after `--`:
# `just android -- --bench abyss`; `--abi x86_64` for the emulator, `--release` for a release APK.
android *args:
    tools/dev/android.sh run {{args}}

# The APK alone, printed at the end (tools/dev/android.sh build): same options as `just android`.
android-build *args:
    tools/dev/android.sh build {{args}}

# `cargo check` of the Android app's library for arm64, as `just prepush` and the CI run it.
android-check:
    tools/dev/android.sh check

# Opens the site `just web` built in Chrome on the real GPU, headless (gamescope), for SECONDS:
# screenshots and the console in target/web-chrome/, and a summary of the problems found
# (tools/dev/web-chrome.py --help for the clicks, the keys and the rest).
web-chrome seconds="40" *args="":
    tools/dev/headless.sh $(( {{seconds}} + 30 )) python3 tools/dev/web-chrome.py --seconds {{seconds}} {{args}}

# The perf viewer (tools/perf-viewer/): the performance reports of .run/*/perf-reports, and of
# the FOLDERS given (game folders or their perf-reports), drawn in the browser from the .json the
# game writes beside each report. Served on http://127.0.0.1:8765 until Ctrl+C.
perf-viewer *folders:
    python3 tools/perf-viewer/serve.py {{folders}}

# The digest of the players' performance telemetry for an agent (apps/hub/README.md, "Performance
# telemetry"): everything since DAY (YYYY-MM-DD, UTC), or the last 24 hours. Reads a token of the
# web admin's Performance page from RUSTCRAFT_TELEMETRY_TOKEN, from the hub RUSTCRAFT_HUB.
telemetry-digest day="":
    #!/usr/bin/env bash
    set -euo pipefail
    : "${RUSTCRAFT_TELEMETRY_TOKEN:?set RUSTCRAFT_TELEMETRY_TOKEN to a token made in the web admin}"
    hub="${RUSTCRAFT_HUB:-https://hub.rustcraft.dev}"
    since=""
    if [ -n "{{day}}" ]; then since="?since={{day}}T00:00:00Z"; fi
    curl -sS --fail-with-body -H "Authorization: Bearer $RUSTCRAFT_TELEMETRY_TOKEN" \
        "$hub/v1/admin/telemetry/digest$since"

# The report of a crash of a player's game or of a server, in plain text: its panics with their
# stacks, the signal, what it was doing, its log. RUN is the id the digest gives; without one, the
# crashes of the last 14 days. Reads the same token as telemetry-digest.
crash run="":
    #!/usr/bin/env bash
    set -euo pipefail
    : "${RUSTCRAFT_TELEMETRY_TOKEN:?set RUSTCRAFT_TELEMETRY_TOKEN to a token made in the web admin}"
    hub="${RUSTCRAFT_HUB:-https://hub.rustcraft.dev}/v1/admin/telemetry"
    get() { curl -sS --fail-with-body -H "Authorization: Bearer $RUSTCRAFT_TELEMETRY_TOKEN" "$1"; }
    if [ -n "{{run}}" ]; then
        get "$hub/runs/{{run}}/text"
    else
        get "$hub/crashes?days=14" | python3 -c '
    import json, sys, time
    for c in json.load(sys.stdin)["crashes"]:
        at = time.strftime("%Y-%m-%d %H:%M", time.gmtime(c["ended_at"]))
        who = c["player"] or c["realm"] or "anonymous"
        print(c["run"], at, who, c["platform"], c["build_version"], c["signature"], sep="  ")
    '
    fi

# The Claude reports of the players (docs/reference/architecture/telemetry.md, "Claude reports"):
# with the id of a request (`just claude-digest 2141`), that request whole; else the requests that
# went wrong first, the tools that fail, the incidents, the signals and the builds, since DAY
# (YYYY-MM-DD, UTC) or over the last 24 hours. The digest of the Claude reports for an agent.
claude-digest what="":
    #!/usr/bin/env bash
    set -euo pipefail
    : "${RUSTCRAFT_TELEMETRY_TOKEN:?set RUSTCRAFT_TELEMETRY_TOKEN to a token made in the web admin}"
    hub="${RUSTCRAFT_HUB:-https://hub.rustcraft.dev}/v1/admin/claude"
    get() { curl -sS --fail-with-body -H "Authorization: Bearer $RUSTCRAFT_TELEMETRY_TOKEN" "$1"; }
    what="{{what}}"
    if [[ "$what" =~ ^[0-9]+$ ]]; then
        get "$hub/requests/$what/text"
    elif [ -n "$what" ]; then
        get "$hub/digest?since=${what}T00:00:00Z"
    else
        get "$hub/digest"
    fi

# Fmt, clippy and the whole suite; returns at once when the tree already passed.
# `just check --force` runs it anyway.
check *args:
    tools/dev/check.sh {{args}}

# Every test. The client's, end-to-end for the most part, take the longest: the other crates' run
# beside them rather than after. Each client draws with lavapipe, whose threads default to one
# per core: with 16 clients at once, 8 each spend less CPU on keeping them busy (the suite took
# 255 s instead of 330), and 4 slow the tests of the shaders past their waits. The client's tests
# and the server's integration tests (tools/dev/test-server-it.sh) run through cargo-nextest when it
# is installed: the longest scenes start first, and an end-to-end test takes two places
# (.config/nextest.toml).
test:
    #!/usr/bin/env bash
    set -u
    tools/dev/build-mods.sh || exit 1
    tools/dev/cargo.sh test --workspace --no-run --quiet || exit 1
    others() {
        local status=0
        tools/dev/cargo.sh test --workspace --exclude client --exclude server || status=1
        tools/dev/cargo.sh test -p server --lib --bins || status=1
        # beside the client's suite: fewer at once (test-server-it.sh)
        NEXTEST_TEST_THREADS="${NEXTEST_TEST_THREADS:-8}" tools/dev/test-server-it.sh || status=1
        return $status
    }
    others & others=$!
    export LP_NUM_THREADS="${LP_NUM_THREADS:-8}"
    if cargo nextest --version >/dev/null 2>&1; then
        tools/dev/cargo.sh nextest run -p client --no-fail-fast --cargo-quiet; client=$?
    else
        echo "test: cargo-nextest is not installed, the client's tests run with cargo test" >&2
        tools/dev/cargo.sh test -p client; client=$?
    fi
    wait $others; others=$?
    exit $(( client || others ))

test-fast:
    tools/dev/check.sh test-fast

# Profile `smoke` of .config/nextest.toml; with `just test-fast`, what the CI holds a push on
# (every end-to-end test runs each night). Needs cargo-nextest (`cargo install cargo-nextest
# --locked`). Extra arguments go to nextest.
# The client's smoke tests: ~100 end-to-end tests, one per screen and mode, as the CI at each push
test-smoke *args:
    #!/usr/bin/env bash
    set -eu
    tools/dev/build-mods.sh
    LP_NUM_THREADS="${LP_NUM_THREADS:-8}" tools/dev/cargo.sh nextest run -p client --lib --profile smoke {{args}}

# What the CI refuses first, in a minute or two: the tests a diff adds that freeze the content
# (tools/dev/test-hygiene.sh), the formatting of the root and of the hub, and clippy on what changed
# since origin/main (tools/dev/prepush.sh).
prepush:
    tools/dev/prepush.sh

# Refuses a diff that adds a fragile test: a golden, a screenshot assertion, a literal count of
# ten or more, a literal text locator in e2e/ ("Writing tests" in AGENTS.md). Argument: the base
# of the diff, `git merge-base HEAD origin/main` by default. Its own test:
# tools/dev/test-hygiene-selftest.sh.
test-hygiene *args:
    tools/dev/test-hygiene.sh {{args}}

# Makes git run `just prepush` before each push, in every worktree of this clone (they share
# .git/hooks). `git push --no-verify` skips it. Leaves another pre-push hook alone.
install-hooks:
    #!/usr/bin/env bash
    set -eu
    hook="$(git rev-parse --path-format=absolute --git-common-dir)/hooks/pre-push"
    marker="# rustcraft: tools/dev/prepush.sh"
    # The hook installed before tools/ was named after scripts/prepush.sh: ours too
    if [ -e "$hook" ] && ! grep -qF "$marker" "$hook" \
        && ! grep -qF "# rustcraft: scripts/prepush.sh" "$hook"; then
        echo "install-hooks: $hook exists and is not ours; left alone" >&2
        exit 1
    fi
    mkdir -p "$(dirname "$hook")"
    printf '#!/bin/sh\n%s\nexec "$(git rev-parse --show-toplevel)/tools/dev/prepush.sh"\n' "$marker" > "$hook"
    chmod +x "$hook"
    echo "install-hooks: $hook runs tools/dev/prepush.sh before each push"

# Runs the client under the Dioxus CLI with hot patching: a saved change to a system's body is
# patched into the running game, and the screen shown is rebuilt (the menu screen, or the HUD and
# the pause menu). Needs dioxus-cli 0.7.10 (`cargo install dioxus-cli --version 0.7.10 --locked`).
# Extra arguments go to dx: `--interactive=false` prints a plain log. A tool for the owner, who
# runs it on the desktop; agents run it headless only, as
# `tools/dev/headless.sh 240 just hot --interactive=false`. See docs/how-to/hot-reload.md.
hot *dx_args: create-game-folders
    # dx needs the linker arguments of a fresh build of the client: without this, a client left
    # unchanged since the last `just hot` fails to start ("Missing linker args for fat link")
    touch crates/game/src/main.rs
    BEVY_ASSET_ROOT="{{root}}/crates/client" \
    RUST_LOG="${RUST_LOG:-info,bevy_ecs::system=debug,wgpu=error,naga=warn}" \
    dx serve --hot-patch {{dx_args}} \
        -p rustcraft-game --bin client --no-default-features --features hot \
        "--args=--game-folder-path {{root}}/.run/client-1 --assets-folder-path {{root}}/assets --player-name PlayerOne"

# --- Hygiene tools, local only: none of them runs in the CI. Each says how to install its tool.

# Spelling of the code and of the docs (.typos.toml). `just typos -w` writes the corrections.
typos *args:
    #!/usr/bin/env bash
    set -eu
    command -v typos >/dev/null || { echo "typos: not installed; cargo install typos-cli --locked (or a release of https://github.com/crate-ci/typos)" >&2; exit 127; }
    typos --config .typos.toml {{args}}

# Formatting of the root workspace's manifests and of the tools' configurations (.taplo.toml).
# `just toml-fmt --fix` rewrites them.
toml-fmt *args:
    #!/usr/bin/env bash
    set -eu
    command -v taplo >/dev/null || { echo "toml-fmt: taplo is not installed; cargo install taplo-cli --locked (or a release of https://github.com/tamasfe/taplo)" >&2; exit 127; }
    if [ "{{args}}" = "--fix" ]; then taplo fmt --config .taplo.toml; else taplo fmt --config .taplo.toml --check --diff {{args}}; fi

# Advisories, licenses and sources of the dependencies (.cargo/deny.toml). Compiles nothing, reads the
# advisory database from the network. The hub: `just deny --manifest-path apps/hub/Cargo.toml`.
deny *args:
    #!/usr/bin/env bash
    set -eu
    cargo deny --version >/dev/null 2>&1 || { echo "deny: cargo-deny is not installed; cargo install cargo-deny --locked (or a release of https://github.com/EmbarkStudios/cargo-deny)" >&2; exit 127; }
    # named, as the hub's manifest is not beside it
    cargo deny --locked {{args}} check --config "{{root}}/.cargo/deny.toml"

# Dependencies a crate declares and never uses. Reads the sources, compiles nothing.
machete *args:
    #!/usr/bin/env bash
    set -eu
    cargo machete --version >/dev/null 2>&1 || { echo "machete: cargo-machete is not installed; cargo install cargo-machete --locked" >&2; exit 127; }
    cargo machete {{args}}

# The three that need no build, one after the other; the first missing tool stops it.
hygiene: typos toml-fmt deny
