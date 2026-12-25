#!/usr/bin/env bash
# A try at starting an older version on Linux, as the launcher starts it (apps/launcher/src/launch.rs
# plan_with): unpacked into a folder of its own, run on an empty game folder, under a virtual display
# and a GPU of software (lavapipe). Alive after SECONDS, with something in its log and no panic
# of its main thread, is a version that runs. Prints `state=` and `reason=` for $GITHUB_OUTPUT; the log goes to smoke/.
#
# smoke.sh <archive.tar.gz>, with BINARY, GAME_FOLDER (cwd or --game-folder-path) and ASSETS_FOLDER
# (empty or --assets-folder-path) in the environment.
set -euo pipefail

archive=$1
seconds=${SECONDS_ALIVE:-45}
work=$PWD/smoke
install=$work/install
game=$work/game
rm -rf "$work"
mkdir -p "$install" "$game"
tar -xzf "$archive" -C "$install"

args=()
cwd=$install
program=$install/$BINARY
if [ "$GAME_FOLDER" = cwd ]; then
  # run in the game folder from a copy of the binary, its data linked beside it and what is beside
  # the binary beside the copy, as the launcher does
  cwd=$game
  program=$game/$BINARY
  mkdir -p "$(dirname "$program")"
  cp "$install/$BINARY" "$program"
  for folder in "$install"/*/ "$(dirname "$install/$BINARY")"/*/; do
    [ -d "$folder" ] || continue
    folder=${folder%/}
    [ "$folder" = "$install/bin" ] || ln -s "$folder" "$game${folder#"$install"}"
  done
else
  args+=("$GAME_FOLDER" "$game")
fi
if [ -n "${ASSETS_FOLDER:-}" ] && [ -d "$install/data" ]; then
  args+=("$ASSETS_FOLDER" "$install/data")
fi

log=$work/game.log
set +e
(cd "$cwd" && xvfb-run -a -s "-screen 0 1280x720x24" \
  timeout --kill-after=5 "$seconds" "$program" "${args[@]}") > "$log" 2>&1
code=$?
set -e
echo "exit $code after at most $seconds s; the end of its log:" >&2
tail -n 40 "$log" >&2 || true

# Alive at the end is what counts: a thread of its own that panics while the game goes on is no
# stop. v0.28 warms up the terrain's noises on a thread that reads the content before the game has
# loaded it: that thread dies, the first entry into a world measures them instead, the game plays
if [ "$code" = 124 ] && [ -s "$log" ] && ! grep -q "^thread 'main'.* panicked at" "$log"; then
  if grep -q "panicked at" "$log"; then
    echo "::warning::a thread other than the main one panicked, and the game went on: $(grep -m 1 "panicked at" "$log")" >&2
  fi
  echo "state=ok"
  echo "reason="
elif grep -q "panicked at" "$log"; then
  echo "state=unavailable"
  echo "reason=stops at start on Linux (a panic)"
else
  echo "state=unavailable"
  echo "reason=stops at start on Linux (exit $code)"
fi
