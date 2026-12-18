#!/usr/bin/env bash
# Builds an older version from the checkout of its tag, as its time built it, into the archive the
# Forge keeps: rustcraft-v0.N-linux-x86_64.tar.gz or rustcraft-v0.N-windows-x86_64.zip in DIST.
# Run by .github/workflows/older-versions.yml on Linux and on Windows (in Git's bash).
#
# build.sh <checkout of the tag> <tools/older-versions of main> <dist>, with VERSION (0.N.0), TAG
# (v0.N), PLATFORM (linux or windows), BINARY (bin/<name>), BUILT_AT and, to force one, TOOLCHAIN.
#
# - The toolchain: the tag's rust-toolchain.toml when it has one (v0.11 and after); else a nightly
#   of the tag's day when its .cargo/config.toml asks the nightly's flags (v0.7 to v0.10); else the
#   stable of the day.
# - The patches of main (patches/<v>/*.patch), applied in the order of their names: the least
#   change to make it build or start, never one of the game.
# - The archive: the tag's own scripts/generate_release.py when it has one (v0.9 and after, with
#   its `just generate-release-folder`); before, `bin/<binary>` with the assets beside it, where
#   Bevy 0.14 looks for them (the folder of the binary).
set -euo pipefail

tag_dir=$(cd "$1" && pwd)
older=$(cd "$2" && pwd)
mkdir -p "$3"
dist=$(cd "$3" && pwd)
short=${VERSION%.0}
exe=
[ "$PLATFORM" = windows ] && exe=.exe

log() { echo "[older-versions] $*"; }

# The stable of Rust out on a day: 1.81 came out on 2024-09-05, then one each 6 weeks.
stable_of() {
  local day=$1 base number
  base=$(date -u -d 2024-09-05 +%s)
  number=$(( ($(date -u -d "$day" +%s) - base) / (42 * 86400) ))
  [ "$number" -ge 0 ] || number=0
  echo "1.$((81 + number))"
}

cd "$tag_dir"
day=${BUILT_AT%%T*}
if [ -n "${TOOLCHAIN:-}" ]; then
  toolchain=$TOOLCHAIN
elif [ -f rust-toolchain.toml ]; then
  toolchain=
elif [ -f .cargo/config.toml ] && grep -q -- '-Z\|\[unstable\]' .cargo/config.toml; then
  toolchain=nightly-$day
else
  toolchain=$(stable_of "$day")
fi
if [ -n "$toolchain" ]; then
  log "toolchain $toolchain"
  rustup toolchain install "$toolchain" --profile minimal --no-self-update
  rustup override set "$toolchain"
else
  log "toolchain of rust-toolchain.toml: $(grep channel rust-toolchain.toml)"
  rustup show active-toolchain || rustup toolchain install
fi
rustc --version

for patch in "$older/patches/$short"/*.patch; do
  [ -e "$patch" ] || continue
  log "patch $(basename "$patch")"
  git apply --whitespace=nowarn "$patch"
done

locked=--locked
# a version without its lockfile (v0.1) is given one by a patch: cargo trims it to its crates. A
# lockfile that a patch mends (v0.11) stays locked, to what the patch made of it
git ls-files --error-unmatch Cargo.lock > /dev/null 2>&1 || locked=
[ -z "$locked" ] || cp Cargo.lock "$tag_dir/.older-Cargo.lock"

if [ -f scripts/generate_release.py ]; then
  if ! command -v just > /dev/null; then
    log "just is missing"
    exit 1
  fi
  python=python3
  [ "$PLATFORM" = windows ] && python=python
  # its recipe builds `--release --no-default-features` to leave Bevy linked statically; v0.12 to
  # v0.16 depended on the server with its default features, `dev` and Bevy linked dynamically,
  # which v0.17 mended and their patches take back (the probe below catches it)
  # its recipe builds without --locked: the lockfile is checked first, and must come out of the
  # build as it went in
  cargo fetch $locked
  "$python" scripts/generate_release.py "$TAG"
  if [ -n "$locked" ] && ! cmp -s Cargo.lock "$tag_dir/.older-Cargo.lock"; then
    log "the build changed Cargo.lock: not the crates of its time"
    exit 1
  fi
  case "$PLATFORM" in
    linux) mv "rustcraft-$TAG-linux-x86_64.tar.gz" "$dist/" ;;
    windows) mv "rustcraft-$TAG-windows-x86_64.zip" "$dist/" ;;
  esac
else
  # v0.1 to v0.5: one package that makes the game, its name the binary's
  name=$(basename "$BINARY")
  package=$name
  cargo build --release $locked
  release=$tag_dir/.older-release
  rm -rf "$release"
  mkdir -p "$release/bin"
  built=$(ls target/release/*"$exe" 2>/dev/null | grep -E "/(rust-32|minecraft-rust|minecraft-rust-client)$exe\$" | head -1)
  [ -n "$built" ] || { log "no binary of the game in target/release"; exit 1; }
  cp "$built" "$release/bin/$package$exe"
  # Bevy 0.14 reads its assets from `assets/` beside the binary
  for assets in assets client/assets; do
    if [ -d "$assets" ]; then cp -r "$assets" "$release/bin/assets"; break; fi
  done
  for file in LICENSE.txt CHANGELOG.txt README.md README.txt; do
    [ -f "$file" ] && cp "$file" "$release/"
  done
  echo "$TAG" > "$release/version.txt"
  case "$PLATFORM" in
    linux) tar -czf "$dist/rustcraft-$TAG-linux-x86_64.tar.gz" -C "$release" . ;;
    windows) (cd "$release" && 7z a -tzip -bso0 "$(cygpath -w "$dist")\\rustcraft-$TAG-windows-x86_64.zip" .) ;;
  esac
fi

ls -la "$dist"
# the whole listing first: `grep -q` on a pipe would stop tar halfway, a failure under pipefail
case "$PLATFORM" in
  linux) tar -tzf "$dist"/*.tar.gz > "$dist/../listing.txt" ;;
  windows) 7z l -ba -slt "$dist"/*.zip | sed -n 's/^Path = //p' | tr '\\' / > "$dist/../listing.txt" ;;
esac
grep -qxE "(\./)?$BINARY$exe" "$dist/../listing.txt" || { log "the archive has no $BINARY$exe"; exit 1; }
# a binary that wants a library the archive does not hold does not start: Bevy linked dynamically
# leaves its library in the build, on Windows too (bevy_dylib.dll), where nothing reads the binary
if ls target/release/deps 2>/dev/null | grep -qE '^(lib)?bevy_dylib([-.].*)?\.(so|dll)$'; then
  log "the build linked Bevy dynamically: $BINARY$exe would want a library not in the archive"
  exit 1
fi
if [ "$PLATFORM" = linux ]; then
  probe=$dist/../probe
  rm -rf "$probe" && mkdir -p "$probe"
  tar -xzf "$dist"/*.tar.gz -C "$probe"
  if readelf -d "$probe/$BINARY" | grep -E 'NEEDED.*(bevy_dylib|libstd-)'; then
    log "$BINARY is linked to a library of the build, not in the archive"
    exit 1
  fi
  rm -rf "$probe"
fi
log "built $TAG for $PLATFORM"
