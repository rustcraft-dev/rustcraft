"""What older-versions.yml needs of one version of versions.json, as lines of $GITHUB_OUTPUT.

python3 -I tools/older-versions/read.py <version, 0.7> "<platforms asked, linux windows>"
"""

import json
import pathlib
import re
import sys

KEYS = {"version", "source", "binary", "game_folder", "assets_folder", "state", "reason",
        "toolchain", "smoke", "platforms", "note"}


def fail(message):
    print(f"::error::{message}", file=sys.stderr)
    sys.exit(1)


def main():
    if len(sys.argv) != 3:
        fail("read.py <version> <platforms>")
    wanted, asked = sys.argv[1], sys.argv[2].split()
    listed = json.loads((pathlib.Path(__file__).parent / "versions.json").read_text())
    found = [v for v in listed["versions"] if v.get("version") == wanted]
    if len(found) != 1:
        fail(f"versions.json lists {wanted} {len(found)} times: once, with how it starts")
    entry = found[0]
    unknown = set(entry) - KEYS
    if unknown:
        fail(f"versions.json, {wanted}: unknown keys {sorted(unknown)}")
    source = entry.get("source")
    if source not in ("github", "build"):
        fail(f"versions.json, {wanted}: source is github or build, not {source!r}")
    binary = entry.get("binary", "")
    if not re.fullmatch(r"bin/[A-Za-z0-9._-]+", binary) or binary.endswith(".exe"):
        fail(f"versions.json, {wanted}: binary is bin/<name> without .exe, not {binary!r}")
    game_folder = entry.get("game_folder")
    if game_folder not in ("cwd", "--game-folder-path"):
        fail(f"versions.json, {wanted}: game_folder is cwd or --game-folder-path")
    assets_folder = entry.get("assets_folder") or ""
    if assets_folder not in ("", "--assets-folder-path"):
        fail(f"versions.json, {wanted}: assets_folder is null or --assets-folder-path")
    state = entry.get("state", "ok")
    reason = entry.get("reason") or ""
    if state not in ("ok", "unavailable") or (state == "unavailable") != bool(reason):
        fail(f"versions.json, {wanted}: state ok, or unavailable with its reason")
    platforms = [p for p in entry.get("platforms", ["linux", "windows"]) if p in asked]
    for key, value in [
        ("version", f"{wanted}.0"),
        ("source", source),
        ("binary", binary),
        ("game_folder", game_folder),
        ("assets_folder", assets_folder),
        ("state", state),
        ("reason", reason),
        ("toolchain", entry.get("toolchain", "")),
        ("smoke", "false" if entry.get("smoke") is False else "true"),
        ("platforms", " ".join(platforms)),
    ]:
        if "\n" in value:
            fail(f"versions.json, {wanted}: {key} holds a new line")
        print(f"{key}={value}")


main()
