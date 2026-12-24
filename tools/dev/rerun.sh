#!/usr/bin/env bash
# Plays the journal of a server again (docs/how-to/rerun-a-game.md), and tells the first tick that
# does not come out as recorded.
#
#   tools/dev/rerun.sh [FILE] [--with DIR]
#
# FILE: a `.rcjournal`, or the folder of a report; by default the last journal under `.run/`. It runs
# on the sources it was recorded with: this checkout when it is at that commit, else the worktree
# `rerun` beside it, made once and moved to the commit. `--with DIR` runs it on the sources of DIR
# as they are: `--with .` after a fix, to see the bug gone.
set -euo pipefail

root=$(git rev-parse --show-toplevel)
file="" with=""
while [ $# -gt 0 ]; do
    case "$1" in
    --with)
        with=$(realpath "${2:?--with needs a folder}")
        shift
        ;;
    -h | --help)
        sed -n '2,/^set /{/^set /d;s/^# \{0,1\}//;p}' "$0"
        exit 0
        ;;
    *) file=$1 ;;
    esac
    shift
done
if [ -z "$file" ] || [ -d "$file" ]; then
    file=$(find "${file:-$root/.run}" -name '*.rcjournal' -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -1 | cut -d' ' -f2- || true)
    [ -n "$file" ] || {
        echo "rerun: no journal there: give one" >&2
        exit 2
    }
fi
file=$(realpath "$file")

header=$(sed -n '2{p;q}' "$file")
commit=$(jq -r .commit <<<"$header")
dirty=$(jq -r .dirty <<<"$header")
echo "rerun: $file, recorded by $(jq -r .version <<<"$header") ($commit)" >&2

if [ -z "$with" ]; then
    if [ "$dirty" = true ] || ! git -C "$root" cat-file -e "$commit^{commit}" 2>/dev/null; then
        echo "rerun: no commit holds the sources it was recorded with: on this checkout as it is" >&2
        with=$root
    elif [ "$(git -C "$root" rev-parse "$commit")" = "$(git -C "$root" rev-parse HEAD)" ] &&
        git -C "$root" diff --quiet HEAD -- crates sdk games assets vendor Cargo.toml Cargo.lock; then
        with=$root
    else
        main=$(dirname "$(git -C "$root" rev-parse --path-format=absolute --git-common-dir)")
        with="$(dirname "$main")/$(basename "$main")-worktrees/rerun"
        [ -d "$with" ] ||
            jq -n --arg cwd "$root" '{name: "rerun", cwd: $cwd}' | "$root/.claude/hooks/worktree-create.sh" >/dev/null
        echo "rerun: on its commit, in $with" >&2
        git -C "$with" checkout --quiet --detach "$commit"
    fi
fi

cd "$with"
if [ "$(jq '(.network_packs | length) > 0 or .mods == "Packs"' <<<"$header")" = true ]; then
    just build-mods --play >&2
fi
tools/dev/cargo.sh build --quiet --profile play -p server --bin server >&2
# the logs of the start drown the answer: RUST_LOG for more
RUST_LOG=${RUST_LOG:-error} RUST_BACKTRACE=${RUST_BACKTRACE:-1} exec cargo run --quiet --profile play -p server --bin server -- \
    --rerun "$file" --assets-folder-path "$with/assets"
