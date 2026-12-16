#!/bin/bash
# The Forge's collector: removes what no channel keeps. Started each day by
# rustcraft-forge-gc.timer, through rustcraft-forge-gc.service. The CI only adds files (`cargo
# xtask ship upload`, as the user `forge`, which has no shell): removing is done here.
#
# Kept: every release a channel of `v1/channels/` lists or withdrew (`withdrawn`: so that `cargo
# xtask ship restore` can put it back), every blob a kept release cites (its archives, the files
# of its installations, its launcher) and the copies as they are of the whole files it cites
# (`v1/whole/`); in `v1/web/`, the browser game's `builds.json`, each build it lists and the
# archive each of them names. Removed: the other releases (`.json` and `.sig`), blobs, whole
# copies and files of `v1/web/`, and parts of files an rsync left. Only what is older than GRACE_HOURS is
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
        kept |= set(channel.get("withdrawn") or [])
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
whole = set()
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
        kept_whole = []
        for platform in (release.get("platforms") or {}).values():
            cited.add(platform["archive"]["sha256"])
            kept_whole.append(platform["archive"])
            for file in platform.get("files") or []:
                cited.add(file["sha256"])
        launcher = release.get("launcher") or {}
        for group in ("files", "installers"):
            for file in (launcher.get(group) or {}).values():
                cited.add(file["sha256"])
                kept_whole.append(file)
        whole |= {file["sha256"] for file in kept_whole if file.get("whole") is True}
    except (OSError, ValueError, KeyError, TypeError) as error:
        sys.exit(f"forge-gc: {path} cannot be read ({error}): no blob removed")

for folder in ("releases", "channels"):
    for path in sorted((root / folder).glob("*.sig")):
        if not path.with_name(path.name.removesuffix(".sig")).exists() and old(path):
            remove(path, "its manifest is gone")

total = count = 0


def collect(folder, keep, why):
    """Removes what of `folder` is old and not in `keep`; counts the rest."""
    global total, count
    for path in sorted(folder.iterdir()) if folder.is_dir() else []:
        if path.name.startswith("."):
            if old(path):
                remove(path, "a part an upload left")
            continue
        if not path.is_file():
            continue
        if path.name not in keep and old(path):
            remove(path, why)
            continue
        total += path.lstat().st_size
        count += 1


collect(root / "blobs", cited, "cited by no release kept")
collect(root / "whole", whole, "cited whole by no release kept")

# The browser game (.github/workflows/web.yml): builds.json, the builds it lists, their archives.
# Nothing of it is removed while builds.json is missing or cannot be read.
web = root / "web"
if web.is_dir():
    try:
        listed = json.loads((web / "builds.json").read_text())["builds"]
        web_kept = {"builds.json", *listed}
        for name in listed:
            build = json.loads((web / name).read_text())
            web_kept.add(build["archive"])
    except (OSError, ValueError, KeyError, TypeError) as error:
        say(f"{web}/builds.json or a build it lists cannot be read ({error}): nothing of web/ removed")
    else:
        if any(not isinstance(name, str) or "/" in name for name in web_kept):
            say(f"{web}/builds.json names a file outside web/: nothing of web/ removed")
        else:
            collect(web, web_kept, "listed by no build of builds.json")

say(f"{len(kept)} releases in {len(channels)} channels, {count} files kept ({total} bytes); "
    f"{'would remove' if dry_run else 'removed'} {removed} files ({freed} bytes)")
PYTHON
