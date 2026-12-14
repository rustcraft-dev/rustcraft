#!/bin/bash
# The Forge's collector: removes what no channel keeps. Started each day by
# rustcraft-forge-gc.timer, through rustcraft-forge-gc.service. The CI only adds files (`cargo
# xtask ship upload`, as the user `forge`, which has no shell): removing is done here.
#
# Kept: every release a channel of `v1/channels/` lists, and every blob a kept release cites (its
# archives, the files of its installations, its launcher). Removed: the other releases (`.json`
# and `.sig`) and blobs, and parts of files an rsync left. Only what is older than GRACE_HOURS is
# removed, so that the files of a publication on its way (blobs first, then the release, the
# channel last: docs/reference/forge.md) are never taken for left-overs. Nothing is removed when a
# channel cannot be read, or when there is no channel at all.
#
# --dry-run says what it would remove, and removes nothing.
#
# Environment (/etc/default/rustcraft-forge-gc): FORGE (/srv/rustcraft-forge), GRACE_HOURS (48).
set -euo pipefail

dry_run=0
case "${1:-}" in
    --dry-run) dry_run=1 ;;
    "") ;;
    *) echo "usage: $0 [--dry-run]" >&2; exit 2 ;;
esac

export FORGE=${FORGE:-/srv/rustcraft-forge} GRACE_HOURS=${GRACE_HOURS:-48} DRY_RUN=$dry_run

exec python3 -I - <<'PYTHON'
import json, os, sys, time
from pathlib import Path

root = Path(os.environ["FORGE"]) / "v1"
grace = float(os.environ["GRACE_HOURS"]) * 3600
dry_run = os.environ["DRY_RUN"] == "1"
now = time.time()
say = lambda text: print(f"forge-gc: {text}", flush=True)


def old(path):
    return now - path.lstat().st_mtime > grace


channels = sorted((root / "channels").glob("*.json"))
if not channels:
    sys.exit(f"forge-gc: no channel in {root / 'channels'}: nothing removed")
kept = set()
for path in channels:
    try:
        channel = json.loads(path.read_text())
        kept |= {entry["version"] for entry in channel["releases"]}
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"forge-gc: {path} cannot be read ({error}): nothing removed")

removed = freed = 0


def remove(path, why):
    global removed, freed
    size = path.lstat().st_size
    say(f"{'would remove' if dry_run else 'removed'} {path.relative_to(root)} ({size} bytes, {why})")
    if not dry_run:
        path.unlink()
    removed += 1
    freed += size


cited = set()
for path in sorted((root / "releases").glob("*.json")):
    version = path.name.removesuffix(".json")
    if version not in kept and old(path):
        remove(path, "in no channel")
        signature = path.with_name(path.name + ".sig")
        if signature.exists():
            remove(signature, "in no channel")
        continue
    # a release kept, or too young to judge: its blobs stay
    try:
        release = json.loads(path.read_text())
        for platform in (release.get("platforms") or {}).values():
            cited.add(platform["archive"]["sha256"])
            for file in platform.get("files") or []:
                cited.add(file["sha256"])
        launcher = release.get("launcher") or {}
        for group in ("files", "installers"):
            for file in (launcher.get(group) or {}).values():
                cited.add(file["sha256"])
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"forge-gc: {path} cannot be read ({error}): no blob removed")

for folder in ("releases", "channels"):
    for path in sorted((root / folder).glob("*.sig")):
        if not path.with_name(path.name.removesuffix(".sig")).exists() and old(path):
            remove(path, "its manifest is gone")

blobs = root / "blobs"
total = count = 0
for path in sorted(blobs.iterdir()) if blobs.is_dir() else []:
    if path.name.startswith("."):
        if old(path):
            remove(path, "a part an upload left")
        continue
    if path.name not in cited and old(path):
        remove(path, "cited by no release kept")
        continue
    total += path.lstat().st_size
    count += 1

say(f"{len(kept)} releases in {len(channels)} channels, {count} blobs kept ({total} bytes); "
    f"{'would remove' if dry_run else 'removed'} {removed} files ({freed} bytes)")
PYTHON
