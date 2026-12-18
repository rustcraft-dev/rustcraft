#!/usr/bin/env python3
"""Reads the black box of `/claude` (`crates/server/src/agent/blackbox/`): what each request of a
session did, from its folder `<game folder>/agent/sessions/<date>-<world>/`.

    just claude-run                       # the last session of the game folder .run/client-1
    just claude-run 4                     # its request 4, whole
    just claude-run --session DIR         # another session (a folder, or a name in --dir)
    just claude-run --session DIR 4       # a request of that session
    just claude-run --stats               # every session kept in --dir
    just claude-run --json [4]            # the same story, as JSON
    just claude-run 4 --case              # its request 4 as a case of the bench (case.ron)
    just claude-run 4 --trial [INCIDENT]  # an incident of its body as a trial of the arena
    just claude-run --dir DIR             # the sessions of another game folder (DIR/agent/sessions
                                          # or the folder of the sessions itself)

A session prints, in Markdown: its head (build, world, models, cost), one line per request (kind,
message, time, cost, outcome, signals), the requests with signals in detail, then the chronology
of the session without its noise (the usage of each message, the periodic samples). A request
prints whole: its context, every turn of Claude with the arguments and answers of its tools, its
effects on the world, the paths of its pictures, the player's reaction, and for a piloted body its
needs, targets, refused paths and incidents, with the blocks around an incident in horizontal
slices.

The reader is tolerant: a file or a field that is missing is no error, a line that is no JSON is
left out with a note on stderr, an event it does not know is shown as it is. The kinds, outcomes
and signals are those of the reports sent to the hub (`docs/reference/architecture/telemetry.md`,
"Claude reports"): the outcome `done` of `request.json` reads `succeeded` and `interrupted` reads
`abandoned`. The signals a session does not write yet are derived here from its lines, and marked
`*`.

The first time it reads a session that is over (closed, or not the newest), the reader writes
its summary beside it in `summary.md`, unless the session has one (`--no-summary` writes none).
The traces of the threads written before the black box: `just claude-traces`.
"""

import argparse
import json
import re
import statistics
import sys
from collections import Counter, defaultdict
from pathlib import Path

DEFAULT_DIR = Path(".run/client-1/agent/sessions")
SESSION_FILE = "session.json"
TIMELINE_FILE = "timeline.jsonl"
# what the game's client wrote of the session, beside the server's timeline
CLIENT_FILE = "client.jsonl"
REQUEST_FILE = "request.json"
SUMMARY_FILE = "summary.md"
INCIDENT_FILE = "incident.json"
CELLS_FILE = "cells.ron"

KINDS = ["question", "build", "propose", "script", "routine", "play", "other"]
OUTCOMES = ["succeeded", "corrected", "failed", "abandoned", "running"]
SIGNALS = [
    "undone",
    "rephrased",
    "proposal_refused",
    "hand_taken",
    "repeated_error",
    "said_not_done",
    "body_stuck",
    "outlier",
    "no_effect",
]
# what request.json tells, in the names of the reports
OUTCOME_NAMES = {"done": "succeeded", "interrupted": "abandoned"}
# the tools that change the world, and those of the kinds
WORLD_TOOLS = {"build", "furnish", "terraform", "path", "scatter", "copy_style", "undo", "undo_build", "redo"}
PLAY_OPS = {"take_hand", "body_goal"}
# the lines left out of a chronology: what each message used, what Claude read again (the
# request's `asked` tells it), the periodic samples
NOISE = {
    ("claude", "spent"),
    ("claude", "session"),
    ("claude", "failing"),
    ("claude", "read"),
    ("body", "sample"),
    ("body", "status"),
    ("client", "frames"),
}
# what a claim of Claude that it did something looks like (`said_not_done`), a heuristic
SAID_DONE = re.compile(
    r"\b(built|placed|laid|added|made|finished|done|construit|posé|pose|ajouté|ajoute|fini|fait)\b",
    re.IGNORECASE,
)
# the fields every line has, left out of what a chronology shows of it
COMMON = {"t_ms", "tick", "day", "req", "thread", "src", "ev"}


# reading


def read_jsonl(path: Path) -> list[dict]:
    lines = []
    try:
        text = path.read_text(errors="replace")
    except OSError:
        return lines
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip():
            continue
        try:
            value = json.loads(line)
        except json.JSONDecodeError:
            print(f"{path}: line {number} is no JSON, left out", file=sys.stderr)
            continue
        if isinstance(value, dict):
            lines.append(value)
    return lines


def read_json(path: Path) -> dict:
    try:
        value = json.loads(path.read_text(errors="replace"))
    except (OSError, json.JSONDecodeError):
        return {}
    return value if isinstance(value, dict) else {}


def number(value, default=None):
    return value if isinstance(value, (int, float)) and not isinstance(value, bool) else default


def sessions_root(folder: Path) -> Path:
    """The folder of the sessions: `folder` itself, or the sessions of a game folder or of an
    `agent/` folder."""
    for candidate in (folder / "agent" / "sessions", folder / "sessions"):
        if candidate.is_dir():
            return candidate
    return folder


def session_dirs(root: Path) -> list[Path]:
    """The sessions of `root`, oldest first: by name, which starts with their date."""
    if not root.is_dir():
        return []
    dirs = [d for d in root.iterdir() if d.is_dir() and is_session(d)]
    return sorted(dirs, key=lambda d: (d.name, d.stat().st_mtime))


def is_session(folder: Path) -> bool:
    return any((folder / name).exists() for name in (SESSION_FILE, TIMELINE_FILE, "requests"))


def find_session(given: str | None, root: Path) -> Path:
    if given:
        path = Path(given)
        for candidate in (path, root / given):
            if candidate.is_dir():
                return candidate
        sys.exit(f"no session {given} (nor in {root})")
    dirs = session_dirs(root)
    if not dirs:
        sys.exit(f"no session of /claude in {root}")
    return dirs[-1]


def tool_of(line: dict) -> str:
    tool = str(line.get("tool") or "?")
    return tool.split("__")[-1] if tool.startswith("mcp__") else tool


def load_request(folder: Path) -> dict:
    record = read_json(folder / REQUEST_FILE)
    sources: dict[str, list[dict]] = {}
    for file in sorted(folder.glob("*.jsonl")):
        sources[file.stem] = read_jsonl(file)
    try:
        req = int(record.get("req", folder.name))
    except (TypeError, ValueError):
        req = folder.name
    incidents = []
    for place in sorted((folder / "incidents").glob("*")) if (folder / "incidents").is_dir() else []:
        if place.is_dir():
            incidents.append(load_incident(place))
    images = sorted(
        str(p)
        for pattern in ("*.jpg", "*.jpeg", "*.png", "world/*.jpg", "world/*.png")
        for p in folder.glob(pattern)
    )
    return {"req": req, "dir": folder, "record": record, "sources": sources, "incidents": incidents, "images": images}


def load_incident(place: Path) -> dict:
    incident = read_json(place / INCIDENT_FILE)
    name = place.name
    kind = incident.get("type") or (name.split("-", 1)[1] if "-" in name else name)
    shots = sorted(str(p) for pattern in ("*.jpg", "*.png") for p in place.glob(pattern))
    cells = None
    if (place / CELLS_FILE).is_file():
        cells = parse_cells((place / CELLS_FILE).read_text(errors="replace"))
    return {"name": name, "dir": place, "type": kind, "incident": incident, "shots": shots, "cells": cells}


def load_session(folder: Path) -> dict:
    head = read_json(folder / SESSION_FILE)
    requests: dict = {}
    for place in sorted((folder / "requests").glob("*")) if (folder / "requests").is_dir() else []:
        if place.is_dir():
            request = load_request(place)
            requests[request["req"]] = request
    timeline = read_jsonl(folder / TIMELINE_FILE)
    if not timeline:
        # no timeline: the lines of the requests
        timeline = [line for r in requests.values() for lines in r["sources"].values() for line in lines]
    # the client's lines, which tell their request by `req`
    timeline += read_jsonl(folder / CLIENT_FILE)
    timeline.sort(key=lambda line: number(line.get("t_ms"), 0))
    # incidents kept beside the requests, which tell theirs by `req`
    if (folder / "incidents").is_dir():
        for place in sorted((folder / "incidents").glob("*")):
            if place.is_dir():
                incident = load_incident(place)
                req = incident["incident"].get("req")
                if req in requests:
                    requests[req]["incidents"].append(incident)
    session = {"dir": folder, "name": folder.name, "head": head, "timeline": timeline}
    session["requests"] = [story(r, timeline) for r in sorted(requests.values(), key=sort_key)]
    mark_outliers(session["requests"])
    return session


def sort_key(request: dict):
    req = request["req"]
    return (0, req) if isinstance(req, int) else (1, str(req))


# what a request did


def lines_of(request: dict, src: str, timeline: list[dict]) -> list[dict]:
    """The lines of `request` from `src`: its own file, else those of the timeline."""
    if src in request["sources"]:
        return request["sources"][src]
    return [line for line in timeline if line.get("req") == request["req"] and line.get("src") == src]


def story(request: dict, timeline: list[dict]) -> dict:
    """A request, with what the reader tells of it: kind, outcome, signals, tools, effects."""
    record = request["record"]
    req = request["req"]
    names = set(request["sources"]) | {"claude", "tool", "world", "player", "brain", "legs", "body", "client", "thread", "request"}
    sources = {src: lines_of(request, src, timeline) for src in sorted(names)}
    claude, tools, world, player = (sources[src] for src in ("claude", "tool", "world", "player"))
    asked = next((l for l in sources["request"] if l.get("ev") == "asked"), {})
    ends = [l for l in sources["request"] if l.get("ev") == "turn_ended"]

    calls = [l for l in claude if l.get("ev") == "called"]
    answers = [l for l in claude if l.get("ev") == "answered"]
    effects = [l for l in tools if l.get("ev") == "effect"] + [l for l in world]
    edits = read_jsonl(request["dir"] / "edits.jsonl")
    changed = changed_world(calls, answers, effects, edits)

    origin = record.get("origin") or asked.get("origin") or {}
    if not isinstance(origin, dict):
        origin = {"kind": str(origin)}
    message = record.get("message", asked.get("message", ""))
    kind = record.get("kind") or kind_of(calls, origin, changed)
    if kind not in KINDS:
        kind = "other"

    written = [signal_name(s) for s in record.get("signals") or []]
    written = [s for s in written if s]
    derived = derive_signals(request["incidents"], sources, record, calls, answers, effects, ends, changed)
    derived = [s for s in derived if s not in written]

    raw = record.get("outcome") or (ends[-1].get("outcome") if ends else None) or "running"
    outcome = OUTCOME_NAMES.get(raw, raw)
    if outcome == "succeeded" and "hand_taken" in written + derived:
        outcome = "abandoned"

    start = number(record.get("start_ms"), number(asked.get("t_ms")))
    ms = number(record.get("ms"))
    if ms is None and ends and start is not None:
        ms = number(ends[-1].get("t_ms"), start) - start
    cost = number(record.get("cost_usd"))
    if cost is None:
        spent = [number(l.get("cost_usd")) for l in claude if l.get("ev") == "ended"]
        cost = sum(c for c in spent if c is not None) if any(c is not None for c in spent) else None

    return {
        "req": req,
        "dir": request.get("dir"),
        "record": record,
        "sources": sources,
        "incidents": request["incidents"],
        "images": request["images"],
        "edits": edits,
        "origin": origin,
        "message": message if isinstance(message, str) else json.dumps(message),
        "kind": kind,
        "outcome": outcome,
        "outcome_written": raw,
        "signals": written + derived,
        "signals_derived": derived,
        "start_ms": start,
        "ms": ms,
        "cost_usd": cost,
        "cost_estimated": bool(record.get("cost_estimated")),
        "turns": number(record.get("turns"), len(ends) or None),
        "calls": calls,
        "answers": answers,
        "effects": effects,
        "changed": changed,
        "follows": record.get("follows", asked.get("follows")),
        "corrected_by": record.get("corrected_by"),
    }


def signal_name(signal) -> str | None:
    if isinstance(signal, str):
        return signal
    if isinstance(signal, dict):
        return signal.get("name") or signal.get("signal") or signal.get("kind")
    return None


def changed_world(calls, answers, effects, edits) -> bool:
    for effect in effects:
        if effect.get("src") == "world" and effect.get("ev") != "edit_undone":
            return True
        for key in ("laid", "placed", "changed", "blocks", "removed"):
            if (number(effect.get(key), 0) or 0) > 0:
                return True
    if edits:
        return True
    if effects:
        return False
    # no effect written: a tool that changes the world and answered well
    return any(answer.get("ok") is True and tool_of(answer) in WORLD_TOOLS for answer in answers)


def is_play(call: dict) -> bool:
    tool = tool_of(call)
    if tool in PLAY_OPS:
        return True
    given = call.get("input")
    if isinstance(given, dict):
        return given.get("op") == "body_goal" or given.get("action") == "take_hand"
    return False


def kind_of(calls: list[dict], origin: dict, changed: bool) -> str:
    """The kind of the reports: play, script, propose, build, routine, question, in that order."""
    tools = {tool_of(call) for call in calls}
    if any(is_play(call) for call in calls):
        return "play"
    if "run_script" in tools:
        return "script"
    if "propose" in tools:
        return "propose"
    if changed or tools & WORLD_TOOLS:
        return "build"
    if origin.get("kind") in ("routine", "watch"):
        return "routine"
    return "question"


def derive_signals(incidents, sources, record, calls, answers, effects, ends, changed) -> list[str]:
    """The signals of the reports that the lines of a request show (lot 4 of the black box
    writes them in `request.json`; until then, and for older sessions, they are read here)."""
    claude, player = sources["claude"], sources["player"]
    signals = []

    def add(name):
        if name not in signals:
            signals.append(name)

    if record.get("corrected_by") is not None:
        add("rephrased")
    if any(l.get("ev") == "edit_undone" for l in effects) or any("undo" in str(l.get("ev")) for l in player):
        add("undone")
    if any("proposal" in str(l.get("ev")) and "refused" in str(l.get("ev")) for l in player):
        add("proposal_refused")
    for effect in effects:
        if tool_of(effect) == "propose" and (effect.get("refused") is True or effect.get("chosen") is False):
            add("proposal_refused")
    taken = any(l.get("ev") == "hand" and l.get("held") is False and l.get("by") == "player" for l in claude + sources["client"])
    taken = taken or any("hand" in str(l.get("ev")) or l.get("ev") == "stop" for l in player)
    taken = taken or any(l.get("end") == "stopped" for l in ends)
    if taken:
        add("hand_taken")
    # the same tool, the same arguments, the same failure, twice
    failures = Counter()
    for call, answer in pair_calls(calls, answers):
        if answer and answer.get("ok") is False:
            failures[(tool_of(call), canonical(call.get("input")), str(answer.get("text") or answer.get("why")))] += 1
    if any(count >= 2 for count in failures.values()):
        add("repeated_error")
    # Claude says it built while its tools that change the world all failed or laid nothing
    world_calls = [pair for pair in pair_calls(calls, answers) if tool_of(pair[0]) in WORLD_TOOLS]
    said = any(l.get("ev") == "text" and SAID_DONE.search(str(l.get("text", ""))) for l in claude)
    if said and world_calls and not changed:
        add("said_not_done")
    if kind_of(calls, {}, changed) == "build" and not changed and ends and ends[-1].get("end") == "done":
        add("no_effect")
    stuck = [i for i in incidents if i["type"] in ("stuck", "body_stuck")]
    body = sources["body"] + sources["brain"]
    if stuck or any("stuck" in str(l.get("ev")) for l in body):
        add("body_stuck")
    return signals


def pair_calls(calls: list[dict], answers: list[dict]) -> list[tuple[dict, dict | None]]:
    """Each call with its answer: the next answer of the same tool."""
    pairs, used = [], set()
    for call in calls:
        tool = tool_of(call)
        answer = None
        for index, candidate in enumerate(answers):
            if index in used or number(candidate.get("t_ms"), 0) < number(call.get("t_ms"), 0):
                continue
            if candidate.get("tool") is None or tool_of(candidate) == tool:
                answer = candidate
                used.add(index)
                break
        pairs.append((call, answer))
    return pairs


def canonical(value) -> str:
    return json.dumps(value, sort_keys=True, ensure_ascii=False)


def mark_outliers(requests: list[dict]) -> None:
    """`outlier`: a time or a cost 3 times over the median of the requests of its kind (3 at
    least), unless the session wrote it."""
    by_kind = defaultdict(list)
    for request in requests:
        by_kind[request["kind"]].append(request)
    for group in by_kind.values():
        if len(group) < 3:
            continue
        for key in ("ms", "cost_usd"):
            values = [r[key] for r in group if r[key] is not None]
            if len(values) < 3:
                continue
            median = statistics.median(values)
            for request in group:
                if request[key] is not None and median > 0 and request[key] > 3 * median:
                    if "outlier" not in request["signals"]:
                        request["signals"].append("outlier")
                        request["signals_derived"].append("outlier")


# words


def clock(ms) -> str:
    ms = number(ms)
    if ms is None:
        return "?"
    seconds = int(ms // 1000)
    hours, rest = divmod(seconds, 3600)
    minutes, seconds = divmod(rest, 60)
    return f"{hours}:{minutes:02}:{seconds:02}" if hours else f"{minutes}:{seconds:02}"


def duration(ms) -> str:
    ms = number(ms)
    if ms is None:
        return "-"
    if ms < 60_000:
        return f"{ms / 1000:.1f} s"
    minutes, seconds = divmod(int(ms // 1000), 60)
    return f"{minutes} min {seconds:02} s"


def usd(cost, estimated=False) -> str:
    cost = number(cost)
    if cost is None:
        return "-"
    return f"{'~' if estimated else ''}${cost:.3f}"


def plural(count, word: str) -> str:
    if number(count) is None:
        return f"? {word}s"
    return f"{count} {word}" + ("" if count == 1 else "s")


def one_line(text, width=60) -> str:
    text = " ".join(str(text if text is not None else "").split())
    return text if len(text) <= width else text[: width - 1] + "…"


def cell(text) -> str:
    return str(text).replace("|", "\\|")


def signals_text(request: dict) -> str:
    return ", ".join(s + ("*" if s in request["signals_derived"] else "") for s in request["signals"])


def origin_text(origin: dict) -> str:
    kind = origin.get("kind", "?")
    return f"{kind} {origin['name']}" if origin.get("name") else str(kind)


def fields_of(line: dict) -> dict:
    return {k: v for k, v in line.items() if k not in COMMON}


def compact(value, width=160) -> str:
    text = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False, separators=(", ", ": "))
    return one_line(text, width)


def what(line: dict) -> str:
    """What a line of the chronology says, in a few words."""
    src, ev = line.get("src"), line.get("ev")
    if src == "request" and ev == "asked":
        origin = line.get("origin") if isinstance(line.get("origin"), dict) else {}
        follows = f" (follows #{line['follows']})" if line.get("follows") is not None else ""
        return f"{origin_text(origin)} asks: \"{one_line(line.get('message'), 100)}\"{follows}"
    if src == "request" and ev == "turn_ended":
        return f"turn ended: {line.get('end', '?')}, {OUTCOME_NAMES.get(line.get('outcome'), line.get('outcome', '?'))}"
    if src == "claude" and ev == "called":
        return f"calls {tool_of(line)} {compact(line.get('input'), 120)}"
    if src == "claude" and ev == "answered":
        ok = "ok" if line.get("ok") else "REFUSED"
        took = f" in {line['ms']} ms" if number(line.get("ms")) is not None else ""
        return f"{tool_of(line) if line.get('tool') else 'tool'} {ok}{took}: {one_line(line.get('text') or line.get('why'), 100)}"
    if src == "claude" and ev == "text":
        return f"says: \"{one_line(line.get('text'), 120)}\""
    if src == "claude" and ev == "ended":
        return f"answer ended: {plural(line.get('turns'), 'turn')}, {usd(line.get('cost_usd'))}"
    if src == "claude" and ev == "failed":
        return f"FAILED: {one_line(line.get('why'), 120)}"
    if src in ("claude", "client") and ev == "hand":
        if line.get("held"):
            return f"{line.get('by', '?')} takes the hand of the player's body"
        if line.get("by") == "player":
            return "the player takes the hand back"
        return f"{line.get('by', '?')} gives the hand back"
    rest = fields_of(line)
    return compact(rest) if rest else ""


def chronology(lines: list[dict], noise=True, keep=frozenset()) -> list[str]:
    out = []
    for line in lines:
        if noise and (line.get("src"), line.get("ev")) in NOISE - keep:
            continue
        req = f"#{line['req']}" if line.get("req") is not None else "  "
        out.append(f"{clock(line.get('t_ms')):>7}  {req:>4}  {line.get('src', '?')}/{line.get('ev', '?')}  {what(line)}".rstrip())
    return out


# replaying: a case of the bench, a trial of the arena (lot 6 of the black box)

# the tick of a stage of the arena when nothing better is known: half a day, the cap of a stage
STAGE_TICKS = 12000


def ron_text(text) -> str:
    return json.dumps("" if text is None else str(text), ensure_ascii=False)


def game_context(record: dict) -> dict:
    """What the context sent to Claude (`[Game: …]`) tells of the player: `feet`, `time`,
    `mode`, `difficulty`, `health`, `food`, `inventory`, those it holds."""
    context = str(record.get("context") or "")
    told = {}
    if "[Game: " not in context:
        return told
    body = context.split("[Game: ", 1)[1].rsplit("]", 1)[0]
    try:
        here = json.loads(body).get("here") or {}
    except (ValueError, AttributeError):
        here = None
    if isinstance(here, dict):
        cell = here.get("block") or here.get("feet")
        if isinstance(cell, list) and len(cell) == 3:
            told["feet"] = [int(number(v, 0) // 1) for v in cell]
        for key in ("time", "mode", "difficulty", "health", "food", "inventory"):
            if here.get(key) is not None:
                told[key] = here[key]
        return told
    # the context as words: "the player stands at (372, 70, 250)…; inventory: 12 oak_planks, …"
    at = re.search(r"stands at \((-?\d+), (-?\d+), (-?\d+)\)", body)
    if at:
        told["feet"] = [int(v) for v in at.groups()]
    held = re.search(r"inventory: ([^;\]]+)", body)
    if held:
        told["inventory"] = held.group(1)
    return told


def inventory_of(value) -> list[tuple[str, int]]:
    """An inventory as the context tells it (a text "12 oak_planks, 1 stone_pickaxe", a map or a
    list of stacks), as (item, count)."""
    if isinstance(value, dict):
        return [(str(k), int(number(v, 1))) for k, v in value.items()]
    if isinstance(value, list):
        out = []
        for stack in value:
            if isinstance(stack, dict) and (stack.get("item") or stack.get("name")):
                out.append((str(stack.get("item") or stack.get("name")), int(number(stack.get("count") or stack.get("nb"), 1))))
        return out
    out = []
    for part in str(value or "").split(","):
        words = part.split()
        if len(words) == 2 and words[0].isdigit():
            out.append((words[1], int(words[0])))
    return out


def first_tick(request: dict) -> int | None:
    lines = [l for lines in request["sources"].values() for l in lines if number(l.get("tick")) is not None]
    lines.sort(key=lambda l: number(l.get("t_ms"), 0))
    return int(lines[0]["tick"]) if lines else None


def tick_near(request: dict, t_ms) -> int | None:
    """The tick of the world at `t_ms`, from the line of the request nearest to it."""
    lines = [l for lines in request["sources"].values() for l in lines if number(l.get("tick")) is not None]
    if not lines or number(t_ms) is None:
        return first_tick(request)
    near = min(lines, key=lambda l: abs(number(l.get("t_ms"), 0) - number(t_ms)))
    return int(near["tick"] + (number(t_ms) - number(near.get("t_ms"), 0)) * 20 // 1000)


def proposed_checks(request: dict) -> list[tuple[str, str]]:
    """The checks a case of `request` could have, each with why: from its kind, its effects and
    its signals. Proposed only: a person reads them before keeping them."""
    kind, signals = request["kind"], set(request["signals"])
    effects = [e for e in request["effects"] + request["edits"] if e.get("ev") == "effect" or "laid" in e]
    changed = sum(int(number(e.get("laid"), 0)) for e in effects)
    boxes = [e["bbox"] for e in effects if isinstance(e.get("bbox"), list) and len(e["bbox"]) == 2 and number(e.get("laid"), 0) > 0]
    out = []
    if kind == "question":
        out.append(("Answered", "a question: Claude answers"))
        out.append(("Unchanged", "a question changes nothing"))
    if kind in ("build", "propose", "script") or request["changed"]:
        if changed:
            out.append((f"Changed(min: {max(1, changed // 2)})", f"it changed {changed} blocks in the game: half of it"))
        if boxes:
            low = [min(b[0][i] for b in boxes) for i in range(3)]
            high = [max(b[1][i] for b in boxes) for i in range(3)]
            tall, wide = high[1] - low[1] + 1, max(high[0] - low[0], high[2] - low[2]) + 1
            out.append((f"Tall(min: {max(1, tall - 1)})", f"what it changed in the game was {tall} high"))
            out.append((f"Wide(min: {max(1, wide - 1)})", f"and {wide} across"))
    if "no_effect" in signals or "said_not_done" in signals or "undone" in signals:
        why = ", ".join(sorted(signals & {"no_effect", "said_not_done", "undone"}))
        out.append(("Changed(min: 1)", f"{why}: something has to be done, and kept"))
    if kind == "play" or "body_stuck" in signals:
        out.append(("BodiesAlive", "a body of Claude played: it does not die"))
    if "hand_taken" in signals:
        out.append(("Alive", "the player took the hand back: the player lives"))
    if not out:
        out.append(("Answered", "Claude answers"))
    return out


def case_text(session: dict, request: dict) -> str:
    """The case of the bench (`agent/bench/cases.ron`) that replays `request`: the game's own when
    it made one (`record.case`), else one made here, its checks proposed in comments."""
    record = request["record"]
    if isinstance(record.get("case"), str) and record["case"].strip():
        return record["case"].rstrip() + "\n"
    head = session["head"]
    told = game_context(record)
    mode = str(told.get("mode") or head.get("mode") or "creative").capitalize()
    tick = number(told.get("time"), first_tick(request))
    feet = told.get("feet")
    world = re.sub(r"[^a-z0-9]+", "-", str(head.get("world") or "world").lower()).strip("-")
    checks = proposed_checks(request)
    signals = ", ".join(request["signals"]) or "none"
    case_id = "{}-{}".format(world, request["req"])
    out = [
        f"// A case of the bench of /claude (crates/server/src/agent/bench/cases.ron), made by `just claude-run {request['req']} --case`",
        f"// from the request #{request['req']} of the session {session['name']}: {request['kind']}, {request['outcome']}, signals {signals}.",
        "// Its checks are proposed from what the request did: uncomment those to keep, and read them first.",
        "(",
        f"    id: {ron_text(case_id)},",
        '    tags: ["replay"],',
        f"    prompt: {ron_text(request['message'])},",
        f"    mode: {mode if mode in ('Creative', 'Survival') else 'Survival'},",
    ]
    if tick is not None:
        out.append(f"    time: Tick({int(tick)}),")
    if feet:
        out.append(f"    start: At({feet[0]}, {feet[1]}, {feet[2]}),")
    else:
        out.append("    // start: At(x, y, z), where the player stood: not in the black box")
    if head.get("seed") is not None:
        out.append(f"    seed: {int(head['seed'])},")
    else:
        out.append("    // seed: the seed of the world: not in the session")
    out.append("    checks: [")
    out.append("        Answered,")
    for check, why in checks:
        if check != "Answered":
            out.append(f"        // {check}, // proposed: {why}")
    out += ["    ],", ")"]
    return "\n".join(out) + "\n"


def stage_of(text) -> int | None:
    """The stage of the goal `finish` a text tells ("stage 2 of 9 …"), from 1."""
    found = re.search(r"stage (\d+) of \d+", str(text or ""))
    return int(found.group(1)) if found else None


def trial_text(session: dict, request: dict, which: str | None = None) -> str:
    """The trial of the arena (`agent/brain/arena/trials.rs`) that replays an incident of the body
    of `request` (the first, or the one named `which`): the game's own when it made one
    (`trial.ron` beside the incident), else one made here."""
    incidents = request["incidents"]
    incident = next((i for i in incidents if which in (None, i["name"]) or which == str(i["incident"].get("type"))), None)
    if incident and (incident["dir"] / "trial.ron").is_file():
        return (incident["dir"] / "trial.ron").read_text()
    head = session["head"]
    told = game_context(request["record"])
    facts = incident["incident"] if incident else {}
    body = facts.get("body") if isinstance(facts.get("body"), dict) else {}
    feet = body.get("feet") or told.get("feet")
    started = next((l for l in request["sources"].get("brain", []) if l.get("ev") == "goal_started"), {})
    goal = started.get("goal")
    words = " ".join(str(v) for v in (facts.get("goal"), facts.get("stage"), goal, request["message"]))
    stage = stage_of(facts.get("goal")) or stage_of(facts.get("stage")) or stage_of(goal)
    finish = stage is not None or goal == "finish" or "finish" in words or "termine" in words
    name = f"{re.sub(r'[^a-z0-9]+', '-', str(facts.get('type') or 'incident'))}-{re.sub(r'[^a-z0-9]+', '-', str(facts.get('goal') or 'goal').lower()).strip('-')}"
    tick = tick_near(request, facts.get("t_ms")) if incident else number(told.get("time"), first_tick(request))
    inventory = inventory_of(body.get("inventory") or told.get("inventory"))
    summary = facts.get("summary") or facts.get("reason") or ""
    origin = "{}, request {} ({}): {}".format(session["name"], request["req"], request["message"][:80], summary)
    out = [
        f"// A trial of the arena (crates/server/src/agent/brain/arena/trials.rs), made by `just claude-run {request['req']} --trial`",
        f"// from {'the incident ' + incident['name'] if incident else 'the start'} of the request #{request['req']} of the session {session['name']}.",
        "// Put it in trials/<name>/trial.ron, its name that of the folder, and read it first.",
        "(",
        f"    name: {ron_text(name)},",
        f"    from: {ron_text(origin)},",
    ]
    if head.get("seed") is not None:
        out.append(f"    world: Seed({int(head['seed'])}),")
    else:
        out.append('    world: Region(chunks: "chunks"), // no seed in the session: copy the chunks of the world here')
    if feet:
        out.append(f"    feet: ({int(feet[0])}, {int(feet[1])}, {int(feet[2])}),")
    else:
        out.append("    feet: (0, 0, 0), // not in the black box: where the body stood")
    items = ", ".join(f"({ron_text(item)}, {count})" for item, count in inventory)
    out.append(f"    // what the player held when it asked, as its context tells it: read it again for the incident")
    out.append(f"    inventory: [{items}],")
    held = body.get("held")
    if held and not any(item == held for item, _ in inventory):
        out.append(f"    // it held {held}")
    for key in ("health", "food"):
        value = body.get(key, told.get(key))
        if number(value) is not None:
            out.append(f"    {key}: {int(number(value))},")
    difficulty = str(told.get("difficulty") or head.get("difficulty") or "normal").capitalize()
    out.append(f"    difficulty: {difficulty},")
    out.append(f"    time: {int(tick) if tick is not None else 18000},")
    if finish:
        out += ["    goal: Finish,", f"    stage: {stage or 1},"]
    elif isinstance(goal, dict) and goal.get("have"):
        out.append(f"    goal: Have(item: {ron_text(goal['have'])}, count: {int(number(goal.get('count'), 1))}),")
    elif facts.get("goal"):
        out.append(f"    goal: Have(item: {ron_text(facts['goal'])}, count: 1),")
    else:
        out.append("    goal: Finish, // the goal of the body: not in the black box")
        out.append("    stage: 1,")
    out.append(f"    // its time in the arena: half a day, the cap of a stage, until measured")
    out.append(f"    expect: (ticks: {STAGE_TICKS}, times: 3.0),")
    out.append(")")
    return "\n".join(out) + "\n"


# a session


def head_lines(session: dict) -> list[str]:
    head = session["head"]
    requests = session["requests"]
    out = []
    build = head.get("version", "?")
    if head.get("commit"):
        build += f" ({head['commit']}{', dirty' if head.get('dirty') else ''})"
    out.append(f"- build: {build}")
    world = [str(head[k]) for k in ("world",) if head.get(k)]
    if head.get("seed") is not None:
        world.append(f"seed {head['seed']}")
    world += [str(head[k]) for k in ("mode", "difficulty") if head.get(k)]
    if head.get("solo") is not None:
        world.append("solo" if head["solo"] else "with others")
    if world:
        out.append(f"- world: {', '.join(world)}")
    models = head.get("models")
    if isinstance(models, dict) and models:
        out.append("- models: " + ", ".join(f"{k}={v}" for k, v in models.items()))
    costs = [r["cost_usd"] for r in requests if r["cost_usd"] is not None]
    when = head.get("started_at", "?")
    if head.get("ended_at"):
        when += f" to {head['ended_at']}"
    else:
        when += " (not closed)"
    out.append(f"- {when}: {plural(len(requests), 'request')}, {usd(sum(costs)) if costs else '-'}")
    cost = head.get("cost")
    if isinstance(cost, dict):
        out.append(
            f"- recording: {cost.get('lines', '?')} lines, {number(cost.get('bytes'), 0) / 1e6:.1f} MB, "
            f"{number(cost.get('ms_per_tick'), 0):.4f} ms a tick"
        )
    return out


def request_table(requests: list[dict]) -> list[str]:
    out = ["| # | kind | message | time | cost | outcome | signals |", "|---|---|---|---|---|---|---|"]
    for r in requests:
        follows = f" (follows #{r['follows']})" if r["follows"] is not None else ""
        out.append(
            f"| {r['req']} | {r['kind']} | {cell(one_line(r['message'], 50))}{follows} | {duration(r['ms'])} "
            f"| {usd(r['cost_usd'], r['cost_estimated'])} | {r['outcome']} | {signals_text(r)} |"
        )
    return out


def signal_detail(r: dict) -> list[str]:
    out = [f"### #{r['req']} {r['kind']}: \"{one_line(r['message'], 80)}\"", ""]
    out.append(f"- {r['outcome']} after {duration(r['ms'])}, {usd(r['cost_usd'], r['cost_estimated'])}; signals {signals_text(r)}")
    if r["follows"] is not None:
        out.append(f"- follows #{r['follows']}")
    if r["corrected_by"] is not None:
        out.append(f"- corrected by #{r['corrected_by']}")
    refused = Counter()
    for call, answer in pair_calls(r["calls"], r["answers"]):
        if answer and answer.get("ok") is False:
            refused[(tool_of(call), one_line(answer.get("text") or answer.get("why"), 80))] += 1
    for (tool, why), count in refused.most_common(5):
        out.append(f"- {tool} refused{f' {count} times' if count > 1 else ''}: {why}")
    if "said_not_done" in r["signals"]:
        said = [l for l in r["sources"]["claude"] if l.get("ev") == "text" and SAID_DONE.search(str(l.get("text", "")))]
        if said:
            out.append(f"- said: \"{one_line(said[-1].get('text'), 100)}\"")
    for line in r["sources"]["legs"]:
        if is_refused_path(line):
            out.append(f"- path refused: {compact(fields_of(line), 120)}")
    for incident in r["incidents"]:
        out.append(f"- incident {incident['name']}: {incident_words(incident)}")
    out.append(f"- whole: `just claude-run {r['req']}`" if isinstance(r["req"], int) else "")
    return [line for line in out if line] + [""]


def session_markdown(session: dict) -> str:
    requests = session["requests"]
    out = [f"# /claude session {session['name']}", ""] + head_lines(session) + [""]
    out += ["## Requests", ""]
    out += request_table(requests) if requests else ["No request."]
    if any(r["signals_derived"] for r in requests):
        out += ["", "\\* derived by the reader from the lines, not written by the session."]
    marked = [r for r in requests if r["signals"]]
    if marked:
        out += ["", "## Requests with signals", ""]
        for r in marked:
            out += signal_detail(r)
    out += ["", "## Chronology", "", "```text"] + chronology(session["timeline"]) + ["```", ""]
    return "\n".join(out)


def session_json(session: dict) -> dict:
    return {
        "session": session["name"],
        "dir": str(session["dir"]),
        "head": session["head"],
        "requests": [request_summary(r) for r in session["requests"]],
        "chronology": [l for l in session["timeline"] if (l.get("src"), l.get("ev")) not in NOISE],
    }


def request_summary(r: dict) -> dict:
    keys = ("req", "kind", "message", "outcome", "outcome_written", "signals", "signals_derived", "start_ms", "ms", "cost_usd", "cost_estimated", "turns", "follows", "corrected_by", "origin")
    summary = {key: r[key] for key in keys}
    summary["incidents"] = [i["name"] for i in r["incidents"]]
    return summary


def is_over(session: dict) -> bool:
    if session["head"].get("ended_at"):
        return True
    dirs = session_dirs(session["dir"].parent)
    return bool(dirs) and dirs[-1] != session["dir"]


def write_summary(session: dict, text: str) -> None:
    path = session["dir"] / SUMMARY_FILE
    if path.exists() or not is_over(session):
        return
    try:
        path.write_text(text)
        print(f"wrote {path}", file=sys.stderr)
    except OSError as err:
        print(f"{path} not written: {err}", file=sys.stderr)


# a request


def is_refused_path(line: dict) -> bool:
    ev = str(line.get("ev"))
    return "refused" in ev or ("rule" in line and line.get("found") is not True)


def incident_words(incident: dict) -> str:
    data = incident["incident"]
    words = [str(incident["type"])]
    for key in ("goal", "reason", "summary"):
        if data.get(key):
            words.append(f"{key} {one_line(data[key], 80)}")
    return ", ".join(words)


def request_markdown(r: dict) -> str:
    record = r["record"]
    out = [f"# Request #{r['req']} {r['kind']}: \"{one_line(r['message'], 80)}\"", ""]
    origin = origin_text(r["origin"])
    threads = record.get("threads")
    out.append(f"- origin: {origin}, thread {record.get('thread', '?')}" + (f" (threads {', '.join(map(str, threads))})" if isinstance(threads, list) and len(threads) > 1 else ""))
    if record.get("title"):
        out.append(f"- title: {record['title']}")
    extra = []
    if record.get("lang"):
        extra.append(f"language {record['lang']}")
    if record.get("model"):
        extra.append(f"model {record['model']}")
    prompt = record.get("prompt")
    if isinstance(prompt, dict):
        extra.append(f"prompt {prompt.get('fingerprint', '?')} ({prompt.get('chars', '?')} chars, {prompt.get('version', '?')})")
    if record.get("memory_bytes") is not None:
        extra.append(f"memory {record['memory_bytes']} bytes")
    if extra:
        out.append("- " + ", ".join(extra))
    written = f" (written {r['outcome_written']})" if r["outcome_written"] != r["outcome"] else ""
    out.append(f"- outcome: {r['outcome']}{written}" + (f", {record['failure']}" if record.get("failure") else ""))
    out.append(
        f"- started at {clock(r['start_ms'])}, took {duration(r['ms'])}, cost {usd(r['cost_usd'], r['cost_estimated'])}, "
        f"{plural(r['turns'], 'turn')}, {plural(record.get('calls', len(r['calls'])), 'call')}, {record.get('refused', '?')} refused"
    )
    tokens = [f"{record[k]} {k.replace('_tokens', '').replace('_', ' ')}" for k in ("input_tokens", "cache_read_tokens", "cache_write_tokens", "output_tokens") if record.get(k) is not None]
    if tokens:
        out.append("- tokens: " + ", ".join(tokens))
    if r["follows"] is not None:
        out.append(f"- follows #{r['follows']}")
    if r["corrected_by"] is not None:
        out.append(f"- corrected by #{r['corrected_by']}")
    out.append(f"- signals: {signals_text(r) or 'none'}" + (" (* derived by the reader)" if r["signals_derived"] else ""))

    context = record.get("context")
    if context:
        out += ["", "## Context", "", "```text", str(context), "```"]

    out += ["", "## Turns", ""]
    claude = [l for l in r["sources"]["claude"] if (l.get("src", "claude"), l.get("ev")) not in {("claude", "spent"), ("claude", "session")}]
    if not claude:
        out.append("No line of Claude.")
    for line in claude:
        ev = line.get("ev")
        at = clock(line.get("t_ms"))
        if ev == "read":
            out += [f"**{at} read**", "", "```text", str(line.get("text", "")), "```", ""]
        elif ev == "text":
            out += [f"**{at} says**: {line.get('text', '')}", ""]
        elif ev == "called":
            out += [f"**{at} calls {tool_of(line)}**", "", "```json", json.dumps(line.get("input"), indent=2, ensure_ascii=False), "```", ""]
        elif ev == "answered":
            ok = "ok" if line.get("ok") else "REFUSED"
            took = f" in {line['ms']} ms" if number(line.get("ms")) is not None else ""
            name = tool_of(line) if line.get("tool") else "tool"
            out += [f"**{at} {name} answers {ok}{took}**", "", "```text", str(line.get("text") or line.get("why") or ""), "```", ""]
        else:
            out += [f"**{at} {ev}**: {what(line)}", ""]

    effects = r["effects"] + r["edits"]
    out += ["## Effects", ""]
    out += [f"- {clock(l.get('t_ms'))} {l.get('src', 'edit')}/{l.get('ev', '?')} {what(l)}" for l in effects] or ["No effect written."]
    out += ["", "## Pictures", ""]
    out += [f"- {path}" for path in r["images"]] or ["None."]
    reaction = r["sources"]["player"]
    out += ["", "## Reaction", ""]
    out += [f"- {clock(l.get('t_ms'))} player/{l.get('ev', '?')} {what(l)}" for l in reaction]
    if r["corrected_by"] is not None:
        out.append(f"- the next request (#{r['corrected_by']}) corrects it")
    if not reaction and r["corrected_by"] is None:
        out.append("Nothing written.")

    piloted = any(r["sources"][src] for src in ("brain", "legs", "body")) or r["incidents"]
    if piloted:
        out += ["", "## Piloting", ""]
        brain, legs, body = r["sources"]["brain"], r["sources"]["legs"], r["sources"]["body"]
        needs = [l for l in brain if "need" in str(l.get("ev"))]
        targets = [l for l in brain if "target" in str(l.get("ev"))]
        refused = [l for l in legs if is_refused_path(l)]
        for title, lines in (("Needs", needs), ("Targets", targets), ("Refused paths", refused)):
            out += [f"### {title}", ""]
            out += [f"- {clock(l.get('t_ms'))} {l.get('ev')}: {compact(fields_of(l), 200)}" for l in lines] or ["None."]
            out.append("")
        piloting = sorted(brain + legs + body + r["sources"]["client"], key=lambda l: number(l.get("t_ms"), 0))
        out += ["### Body, brain and legs", "", "```text"] + chronology(piloting, keep={("client", "frames")}) + ["```", ""]
        if r["incidents"]:
            out += ["### Incidents", ""]
        for incident in r["incidents"]:
            out += [f"#### {incident['name']}", "", f"- {incident_words(incident)}", f"- folder: {incident['dir']}"]
            out += [f"- shot: {shot}" for shot in incident["shots"]]
            out += [f"- {key}: {compact(value, 200)}" for key, value in incident["incident"].items() if key not in ("type", "goal", "reason", "summary")]
            if incident["cells"]:
                out += [""] + draw_cells(incident["cells"], incident["incident"])
            elif (incident["dir"] / CELLS_FILE).is_file():
                out += ["", f"{CELLS_FILE}: not drawn, its format is not understood."]
            out.append("")

    others = [
        l
        for src, lines in r["sources"].items()
        if src not in ("claude", "tool", "world", "player", "brain", "legs", "body", "client", "request")
        for l in lines
    ]
    if others:
        out += ["## Other lines", "", "```text"] + chronology(others, noise=False) + ["```", ""]
    return "\n".join(out).rstrip() + "\n"


def request_json(r: dict) -> dict:
    detail = request_summary(r)
    detail["record"] = r["record"]
    detail["lines"] = {src: lines for src, lines in r["sources"].items() if lines}
    detail["edits"] = r["edits"]
    detail["images"] = r["images"]
    detail["incidents"] = [
        {"name": i["name"], "type": i["type"], "dir": str(i["dir"]), "incident": i["incident"], "shots": i["shots"], "cells": i["cells"]}
        for i in r["incidents"]
    ]
    return detail


# the blocks around an incident


def parse_cells(text: str) -> dict | None:
    """The blocks of `cells.ron`: `(origin: (x, y, z), size: (x, y, z), palette: ["air", ...],
    cells: [0, 1, ...])`, the cells x first, then z, then y; `body` and `target` optional
    positions. None when it is not that."""
    text = re.sub(r"//[^\n]*", "", text)
    tuples = {
        name: tuple(int(n) for n in values.split(",") if n.strip())
        for name, values in re.findall(r"(\w+)\s*:\s*(?:Some\()?\(\s*(-?\d+\s*,\s*-?\d+\s*,\s*-?\d+)\s*,?\s*\)", text)
    }
    palette = re.search(r"palette\s*:\s*\[(.*?)\]", text, re.S)
    cells = re.search(r"cells\s*:\s*\[([-\d,\s]*)\]", text, re.S)
    if "origin" not in tuples or "size" not in tuples or not palette or not cells:
        return None
    names = re.findall(r'"([^"]*)"', palette.group(1))
    values = [int(n) for n in cells.group(1).split(",") if n.strip()]
    sx, sy, sz = tuples["size"]
    if sx <= 0 or sy <= 0 or sz <= 0 or len(values) != sx * sy * sz:
        return None
    return {
        "origin": list(tuples["origin"]),
        "size": [sx, sy, sz],
        "palette": names,
        "cells": values,
        "body": list(tuples["body"]) if "body" in tuples else None,
        "target": list(tuples["target"]) if "target" in tuples else None,
    }


def letters(palette: list[str]) -> list[str]:
    taken, out = set(), []
    for name in palette:
        short = name.split(":")[-1]
        if short in ("air", "cave_air", "void_air", ""):
            out.append(".")
            continue
        fixed = {"water": "~", "lava": "%"}.get(short)
        choices = ([fixed] if fixed else []) + [c for c in short if c.isalpha()] + [c.upper() for c in short if c.isalpha()]
        choices += list("0123456789#$&+=?")
        char = next((c for c in choices if c not in taken and c not in ".@X"), "?")
        taken.add(char)
        out.append(char)
    return out


def draw_cells(cells: dict, incident: dict) -> list[str]:
    ox, oy, oz = cells["origin"]
    sx, sy, sz = cells["size"]
    chars = letters(cells["palette"])
    body = cells.get("body") or position(incident.get("body") or incident.get("feet") or incident.get("position"))
    target = cells.get("target") or position(incident.get("target"))
    ys = range(sy - 1, -1, -1)
    if body and sy > 9:
        low = max(0, body[1] - oy - 3)
        ys = range(min(sy - 1, low + 7), low - 1, -1)
    out = [f"Blocks from ({ox}, {oy}, {oz}), x to the right, z down, one slice a height:", "", "```text"]
    for y in ys:
        out.append(f"y={oy + y}")
        for z in range(sz):
            row = []
            for x in range(sx):
                here = [ox + x, oy + y, oz + z]
                if body and here == list(body):
                    row.append("@")
                elif target and here == list(target):
                    row.append("X")
                else:
                    index = cells["cells"][x + sx * (z + sz * y)]
                    row.append(chars[index] if 0 <= index < len(chars) else "?")
            out.append("  " + "".join(row))
    out.append("```")
    legend = [f"{c} {n}" for c, n in zip(chars, cells["palette"]) if c != "."] + [". air"]
    if body:
        legend.append("@ the body's feet")
    if target:
        legend.append("X the target")
    out += ["", "Legend: " + ", ".join(legend)]
    return out


def position(value) -> list[int] | None:
    if isinstance(value, dict) and all(k in value for k in "xyz"):
        value = [value["x"], value["y"], value["z"]]
    if isinstance(value, list) and len(value) == 3 and all(number(v) is not None for v in value):
        return [int(v // 1) for v in value]
    return None


# every session


def stats(root: Path) -> dict:
    sessions = [load_session(d) for d in session_dirs(root)]
    requests = [r for s in sessions for r in s["requests"]]
    kinds = {}
    for kind in KINDS:
        group = [r for r in requests if r["kind"] == kind]
        if not group:
            continue
        costs = [r["cost_usd"] for r in group if r["cost_usd"] is not None]
        times = [r["ms"] for r in group if r["ms"] is not None]
        kinds[kind] = {
            "requests": len(group),
            "outcomes": dict(Counter(r["outcome"] for r in group)),
            "succeeded": sum(r["outcome"] == "succeeded" for r in group) / len(group),
            "mean_cost_usd": statistics.mean(costs) if costs else None,
            "mean_ms": statistics.mean(times) if times else None,
        }
    tools = defaultdict(lambda: {"calls": 0, "failed": 0, "answers": Counter()})
    for r in requests:
        for call, answer in pair_calls(r["calls"], r["answers"]):
            tool = tools[tool_of(call)]
            tool["calls"] += 1
            if answer and answer.get("ok") is False:
                tool["failed"] += 1
                tool["answers"][one_line(answer.get("text") or answer.get("why"), 60)] += 1
    failing = sorted(
        ({"tool": name, "calls": t["calls"], "failed": t["failed"], "share": t["failed"] / t["calls"], "answer": t["answers"].most_common(1)[0][0]} for name, t in tools.items() if t["failed"]),
        key=lambda t: (-t["failed"], -t["share"], t["tool"]),
    )
    costs = [r["cost_usd"] for r in requests if r["cost_usd"] is not None]
    return {
        "sessions": len(sessions),
        "requests": len(requests),
        "cost_usd": sum(costs),
        "mean_cost_usd": statistics.mean(costs) if costs else None,
        "kinds": kinds,
        "failing_tools": failing,
        "signals": dict(Counter(s for r in requests for s in r["signals"]).most_common()),
    }


def stats_markdown(root: Path, figures: dict) -> str:
    out = [f"# /claude: {plural(figures['sessions'], 'session')} in {root}", ""]
    out.append(f"{plural(figures['requests'], 'request')}, {usd(figures['cost_usd'])}, {usd(figures['mean_cost_usd'])} a request on average.")
    out += ["", "## By kind", "", "| kind | requests | succeeded | outcomes | mean cost | mean time |", "|---|---|---|---|---|---|"]
    for kind, k in figures["kinds"].items():
        outcomes = ", ".join(f"{name} {count}" for name, count in sorted(k["outcomes"].items()))
        out.append(f"| {kind} | {k['requests']} | {k['succeeded']:.0%} | {outcomes} | {usd(k['mean_cost_usd'])} | {duration(k['mean_ms'])} |")
    out += ["", "## Tools that fail most", ""]
    if figures["failing_tools"]:
        out += ["| tool | calls | failed | share | most frequent answer |", "|---|---|---|---|---|"]
        out += [f"| {t['tool']} | {t['calls']} | {t['failed']} | {t['share']:.0%} | {cell(t['answer'])} |" for t in figures["failing_tools"][:15]]
    else:
        out.append("No tool failed.")
    out += ["", "## Signals", ""]
    out += [f"- {name}: {plural(count, 'request')}" for name, count in figures["signals"].items()] or ["None."]
    return "\n".join(out) + "\n"


def main(argv=None) -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0], formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("request", nargs="?", type=int, help="a request of the session, whole")
    parser.add_argument("--session", help="a session: its folder, or its name in --dir")
    parser.add_argument("--dir", type=Path, default=DEFAULT_DIR, help=f"the folder of the sessions (default {DEFAULT_DIR})")
    parser.add_argument("--stats", action="store_true", help="figures of every session kept")
    parser.add_argument("--json", action="store_true", help="the story as JSON")
    parser.add_argument("--no-summary", action="store_true", help=f"write no {SUMMARY_FILE}")
    parser.add_argument("--case", action="store_true", help="the request as a case of the bench (case.ron)")
    parser.add_argument("--trial", nargs="?", const="", metavar="INCIDENT", help="an incident of the request (the first, or one named) as a trial of the arena (trial.ron)")
    args = parser.parse_args(argv)
    root = sessions_root(args.dir)

    if args.stats:
        figures = stats(root)
        print(json.dumps(figures, indent=2, ensure_ascii=False) if args.json else stats_markdown(root, figures), end="" if not args.json else "\n")
        return

    session = load_session(find_session(args.session, root))
    if (args.case or args.trial is not None) and args.request is None:
        sys.exit("--case and --trial need a request: just claude-run <N> --case")
    if args.request is not None:
        request = next((r for r in session["requests"] if r["req"] == args.request), None)
        if request is None:
            known = ", ".join(str(r["req"]) for r in session["requests"]) or "none"
            sys.exit(f"no request {args.request} in {session['dir']} (requests: {known})")
        if args.case:
            print(case_text(session, request), end="")
            return
        if args.trial is not None:
            print(trial_text(session, request, args.trial or None), end="")
            return
        print(json.dumps(request_json(request), indent=2, ensure_ascii=False, default=str) if args.json else request_markdown(request), end="" if not args.json else "\n")
        return

    text = session_markdown(session)
    if not args.no_summary:
        write_summary(session, text)
    print(json.dumps(session_json(session), indent=2, ensure_ascii=False, default=str) if args.json else text, end="" if not args.json else "\n")


if __name__ == "__main__":
    main()
