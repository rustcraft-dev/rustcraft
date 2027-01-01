#!/usr/bin/env bash
# The plain libraries of the mods and the kit of the network's mini-games, tested natively (never
# in `dev`, which the guests cannot build in), each in the target of its workspace, all at once:
# with the profile `mod-test` (no LTO) of their workspace, in `release` for one without it. Each
# run writes to `<target>/native-test.log`, printed when it fails. `tools/dev/check.sh` and the
# CI's job `native-mods` run it. NATIVE_TEST_JOBS caps the workspaces built at once (4).
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

# Each entry: the target, the manifest and the arguments. The plain library `common` of every mod
# that has one, in the target folder build-mods.sh gives its pack...
native=()
for manifest in assets/content/*/mod/Cargo.toml games/*/mod/Cargo.toml \
    crates/server/tests/fixtures/packs/*/mod/Cargo.toml; do
    [ -d "${manifest%/Cargo.toml}/common" ] || continue
    folder="${manifest%/mod/Cargo.toml}"
    pack="${folder##*/}"
    case "$folder" in
        games/*) target="target/mods/network-$pack" ;;
        *) target="target/mods/$pack" ;;
    esac
    args="-p common"
    # the Abyss's quarters, with their contract and their bench: every crate but the components
    if [ -d "${manifest%/Cargo.toml}/quarters" ]; then
        args="--workspace --exclude gameplay --exclude worldgen"
    fi
    native+=("$target $manifest $args")
done
native+=(
    # ...the kit of the network's mini-games, its rounds played against a fake host
    "target/mods/minigame-kit sdk/minigame-kit/Cargo.toml"
    # and the habitants: their personas, presence, mood and speech, and the guardrails of their lines
    "target/mods/habitants crates/habitants/Cargo.toml"
)
# Runs the native tests of the workspace `$2` in the target folder `$1`, with the arguments after.
native_test() {
    local target="$1" manifest="$2"
    shift 2
    local profile=(--release)
    if grep -q '^\[profile\.mod-test\]' "$manifest"; then
        profile=(--profile mod-test)
    fi
    # the target exists once `build-mods.sh` ran; the CI's job `native-mods` does not run it
    mkdir -p "$target"
    CARGO_TARGET_DIR="$target" tools/dev/cargo.sh test --manifest-path "$manifest" "$@" \
        --target x86_64-unknown-linux-gnu "${profile[@]}" >"$target/native-test.log" 2>&1
}
# Cap concurrent native workspace builds so all the cargo trees don't spike RAM/CPU on a shared box.
native_jobs="${NATIVE_TEST_JOBS:-4}"
echo "test-native-mods: the native tests of ${#native[@]} workspaces (up to $native_jobs at once)"
jobs=()
running=0
for entry in "${native[@]}"; do
    while [ "$running" -ge "$native_jobs" ]; do
        wait -n 2>/dev/null || true
        running=$((running - 1))
    done
    read -r target manifest args <<<"$entry"
    native_test "$target" "$manifest" $args &
    jobs+=("$!:$target")
    running=$((running + 1))
done
failed=
for job in "${jobs[@]}"; do
    if ! wait "${job%%:*}"; then
        echo "test-native-mods: the native tests in ${job#*:} failed:" >&2
        cat "${job#*:}/native-test.log" >&2
        failed=1
    fi
done
[ -z "$failed" ]
