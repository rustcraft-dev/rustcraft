#!/usr/bin/env python3
"""Prints the version of the Rustcraft Launcher built from this checkout: `0.N`, two numbers as the
game's, where N is 1 plus the number of commits that touched launcher/ since BASE. Run by
.github/workflows/archives.yml, which builds the launcher with it in RUSTCRAFT_LAUNCHER_VERSION and
hands it to nightly.yml for rustcraft-launcher.json and the index:

    launcher_version.py

A nightly that does not touch launcher/ keeps the number of the one before, so the launchers
installed are not offered the same launcher again. The count needs the whole history: a shallow
checkout (the default of actions/checkout) is refused; check out with `fetch-depth: 0`.
"""

import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# The commit the count starts after: release 0.28.0, when the launchers installed said 0.1.0. The
# first commit to touch launcher/ after it makes 0.2. Never move it: the numbers would go back.
BASE = "928445e06"
FOLDER = "launcher/"


class Unknown(Exception):
    """The history cannot be counted."""


def git(root, *args):
    command = ["git", "-C", str(root), *args]
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout.strip()


def launcher_version(root=ROOT, base=BASE, head="HEAD"):
    """`0.N` for the commit `head` of the repository at `root`."""
    try:
        if git(root, "rev-parse", "--is-shallow-repository") == "true":
            raise Unknown("a shallow checkout: the launcher's version needs `fetch-depth: 0`")
        git(root, "merge-base", "--is-ancestor", base, head)
        count = int(git(root, "rev-list", "--count", f"{base}..{head}", "--", FOLDER))
    except subprocess.CalledProcessError as error:
        raise Unknown(f"{base} is not an ancestor of {head}: {error.stderr.strip()}") from error
    return f"0.{1 + count}"


def main():
    try:
        print(launcher_version())
    except Unknown as error:
        sys.exit(f"launcher_version.py: {error}")


if __name__ == "__main__":
    main()
