#!/usr/bin/env python3
"""Announce a version in the #announcements channel of the Discord server, then publish it.

    discord_announce.py stable  v0.30                    notes.md
    discord_announce.py nightly 0.30.0-nightly.20261218  [notes.md]

The bot of the server posts the message, then publishes it (a crosspost): the servers that
follow #announcements receive it too. Run by the jobs `discord` of release.yml and nightly.yml.
Environment: DISCORD_BOT_TOKEN and DISCORD_ANNOUNCE_CHANNEL; without them it says so and exits
0, so a fork or a missing secret never fails a release. DRY_RUN=1 prints the message only.

A stable version shows its summary (the paragraph that opens its notes); a nightly is one line.
The words follow the announcements written by hand in the channel (v0.28, v0.29): "v0.29 is
out !", then "full notes: https://rustcraft.dev/changelog/#0.29", no mention of @everyone.
Versions are written with two numbers: v0.30, v0.30-nightly.20261218, never 0.30.0.
"""
import json, os, re, sys, urllib.error, urllib.request

API = "https://discord.com/api/v10"
SITE = "https://rustcraft.dev"
LIMIT = 1900  # under Discord's 2000 characters


def short(version: str) -> str:
    """>>> short("0.30.0-nightly.20261218")
    'v0.30-nightly.20261218'
    >>> short("v0.29")
    'v0.29'
    >>> short("0.29.1")
    'v0.29.1'
    """
    v = version.removeprefix("v")
    v = re.sub(r"^(\d+\.\d+)\.0(?=$|-)", r"\1", v)
    return "v" + v


def summary(notes: str) -> str:
    """The first paragraph of the notes that is neither the title nor the line of the date.

    >>> summary("# rustcraft 0.29\\n\\nReleased on 2026-12-15. Protocol 213.\\n\\nThe Earth is round.\\n\\n## New\\n")
    'The Earth is round.'
    >>> summary("# rustcraft 0.29\\n\\n## New\\n\\n- a thing\\n")
    ''
    """
    for para in re.split(r"\n\s*\n", notes):
        p = " ".join(para.split())
        if not p or p.startswith("#"):
            if p.startswith("## "):
                break
            continue
        if p.startswith("Released on"):
            continue
        return p
    return ""


def message(kind: str, version: str, notes: str) -> str:
    """>>> print(message("nightly", "0.30.0-nightly.20261218", ""))
    nightly v0.30-nightly.20261218 is out: <https://rustcraft.dev/changelog/>
    """
    v = short(version)
    if kind == "nightly":
        return f"nightly {v} is out: <{SITE}/changelog/>"
    head = f"{v} is out !"
    tail = f"full notes: {SITE}/changelog/#{v.removeprefix('v')}"
    body = summary(notes)
    room = LIMIT - len(head) - len(tail) - 4
    if len(body) > room:
        body = body[: room - 1].rsplit(" ", 1)[0] + "…"
    return "\n\n".join(x for x in (head, body, tail) if x)


def call(method: str, path: str, token: str, body=None):
    req = urllib.request.Request(API + path, method=method,
                                 data=json.dumps(body).encode() if body is not None else None)
    req.add_header("Authorization", f"Bot {token}")
    req.add_header("User-Agent", "DiscordBot (rustcraft-announce, 1.0)")
    if body is not None:
        req.add_header("Content-Type", "application/json")
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.load(r)


def main(argv: list[str]) -> int:
    if len(argv) not in (3, 4) or argv[1] not in ("stable", "nightly"):
        print(__doc__, file=sys.stderr)
        return 2
    kind, version = argv[1], argv[2]
    notes = open(argv[3], encoding="utf-8").read() if len(argv) == 4 else ""
    text = message(kind, version, notes)
    if os.environ.get("DRY_RUN"):
        print(text)
        return 0
    token = os.environ.get("DISCORD_BOT_TOKEN", "")
    channel = os.environ.get("DISCORD_ANNOUNCE_CHANNEL", "")
    if not token or not channel:
        print("DISCORD_BOT_TOKEN or DISCORD_ANNOUNCE_CHANNEL is not set: nothing announced")
        return 0
    try:
        sent = call("POST", f"/channels/{channel}/messages", token,
                    {"content": text, "allowed_mentions": {"parse": []}})
        call("POST", f"/channels/{channel}/messages/{sent['id']}/crosspost", token)
    except urllib.error.HTTPError as e:
        print(f"Discord answers {e.code}: {e.read().decode(errors='replace')}", file=sys.stderr)
        return 1
    print(f"announced {short(version)} in #announcements and published it")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
