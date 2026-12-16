#!/usr/bin/env python3
"""Prints the version of the rustcraft launcher built from this checkout: `0.N`, two numbers as the
game's, from the newest `launcher-v0.N` tag reachable from HEAD. Run by
.github/workflows/archives.yml, which builds the launcher with it in RUSTCRAFT_LAUNCHER_VERSION and
hands it to nightly.yml and release.yml for the Forge (nightly.yml tags `launcher-v0.N` the first
night a version is published):

    launcher_version.py

If `apps/launcher/` has not changed since that tag, the version stays `0.N`, so a nightly that does not
touch the launcher offers nothing new. If `apps/launcher/` differs from that tag, the version moves to
`0.(N + 1)` — by one per published version, however many commits touched `apps/launcher/` in between.
Needs the commit history and tags: check out with `fetch-depth: 0` and `fetch-tags: true`.
"""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FOLDER = "apps/launcher"
# Where the launcher was before the layout by role (2026-12-14), for the tags made before it
FORMER_FOLDERS = ("launcher",)
TAG = re.compile(r"launcher-v0\.(\d+)")


class Unknown(Exception):
    """The version cannot be determined from the git history and tags."""


def git(root, *args):
    command = ["git", "-C", str(root), *args]
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout.strip()


def folder_tree(root, commit):
    """The tree of the launcher's folder at `commit`, wherever it was then."""
    for folder in (FOLDER, *FORMER_FOLDERS):
        try:
            return git(root, "rev-parse", f"{commit}:{folder}")
        except subprocess.CalledProcessError:
            continue
    return git(root, "rev-parse", f"{commit}:{FOLDER}")


def launcher_version(root=ROOT, head="HEAD"):
    """`0.N` for the commit `head` of the repository at `root`."""
    try:
        if git(root, "rev-parse", "--is-shallow-repository") == "true":
            raise Unknown("a shallow checkout: the launcher's version needs `fetch-depth: 0`")
        tags = git(root, "tag", "--merged", head, "launcher-v0.*").splitlines()
    except subprocess.CalledProcessError as error:
        raise Unknown(f"cannot read tags for {head}: {error.stderr.strip()}") from error

    found = []
    for tag in tags:
        match = TAG.fullmatch(tag)
        if match and int(match[1]) >= 1:
            found.append((int(match[1]), tag))
    if not found:
        raise Unknown(
            f"no launcher-v0.N tag reachable from {head}: fetch tags (`fetch-tags: true`)"
        )

    number, last_tag = max(found)
    try:
        before = folder_tree(root, last_tag)
        now = git(root, "rev-parse", f"{head}:{FOLDER}")
    except subprocess.CalledProcessError as error:
        raise Unknown(
            f"cannot compare {FOLDER}/ between {last_tag} and {head}: {error.stderr.strip()}"
        ) from error
    return f"0.{number}" if before == now else f"0.{number + 1}"


def main():
    try:
        print(launcher_version())
    except Unknown as error:
        sys.exit(f"launcher_version.py: {error}")


if __name__ == "__main__":
    main()
