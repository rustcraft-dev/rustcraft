#!/usr/bin/env python3
"""Sums up a file of the traces of the threads of `/claude` (`crates/server/src/agent/trace.rs`).

    just claude-traces                 # the last session of the game folder .run/client-1
    just claude-traces FILE.jsonl      # a session given
    just claude-traces --dir DIR       # the last session of the traces in DIR

Prints, in Markdown: each thread (its part, title, answers, turns, time, tokens, cost, calls,
refusals and failures), then the tools of all threads by time spent, then the refusals and the
failures with their reasons.

The cost of an answer: its `cost_usd`. An answer stopped midway (a stop, the world closed) tells no cost: its stop line has its tokens
and, once another answer told what a token costs, its cost estimated (`estimated`).
"""

import argparse
import json
import sys
from collections import defaultdict
from pathlib import Path

DEFAULT_DIR = Path(".run/client-1/agent/traces")


def last_file(folder: Path) -> Path:
    files = sorted(folder.glob("*.jsonl"), key=lambda f: f.stat().st_mtime)
    if not files:
        sys.exit(f"no traces in {folder}")
    return files[-1]


def read(path: Path) -> list[dict]:
    lines = []
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if line.strip():
            try:
                lines.append(json.loads(line))
            except json.JSONDecodeError:
                print(f"line {number} is no JSON, left out", file=sys.stderr)
    return lines


def thousands(count: float) -> str:
    if count >= 1e6:
        return f"{count / 1e6:.1f}M"
    if count >= 1e3:
        return f"{count / 1e3:.1f}k"
    return str(int(count))


def summarize(lines: list[dict]) -> str:
    threads: dict[int, dict] = {}
    tools: dict[str, dict] = defaultdict(lambda: {"calls": 0, "refused": 0, "ms": 0, "longest": 0})
    refusals, failures = [], []
    for line in lines:
        thread = threads.setdefault(
            line.get("thread", -1),
            {
                "role": line.get("role", "?"),
                "title": line.get("title", "?"),
                "answers": 0,
                "turns": 0,
                "ms": 0,
                "tokens": 0,
                "output": 0,
                "cost": 0.0,
                "calls": 0,
                "refused": 0,
                "failures": 0,
                "stops": 0,
            },
        )
        event = line.get("event")
        # an answer stopped midway tells its tokens, and its cost estimated
        if event in ("end", "stop"):
            thread["cost"] += line.get("cost_usd", 0.0)
            thread["output"] += line.get("output_tokens", 0)
            thread["tokens"] += sum(
                line.get(field, 0)
                for field in (
                    "input_tokens",
                    "cache_read_tokens",
                    "cache_write_tokens",
                    "output_tokens",
                )
            )
        if event == "call":
            thread["calls"] += 1
            tools[line["tool"]]["calls"] += 1
        elif event == "answer":
            tool = tools[line["tool"]]
            tool["ms"] += line.get("ms", 0)
            tool["longest"] = max(tool["longest"], line.get("ms", 0))
            if not line.get("ok", True):
                tool["refused"] += 1
                thread["refused"] += 1
                refusals.append((thread["title"], line["tool"], line.get("why", "")))
        elif event == "end":
            thread["answers"] += 1
            thread["turns"] += line.get("turns", 0)
            thread["ms"] += line.get("ms", 0)
        elif event == "fail":
            thread["failures"] += 1
            failures.append((thread["title"], line.get("why", "")))
        elif event == "stop":
            thread["stops"] += 1
    out = ["## Threads", ""]
    out.append("| # | part | title | answers | turns | time | tokens (written) | cost | calls (refused) | failures |")
    out.append("|---|---|---|---|---|---|---|---|---|---|")
    total = {"tokens": 0, "cost": 0.0, "ms": 0}
    for number, thread in sorted(threads.items()):
        total["tokens"] += thread["tokens"]
        total["cost"] += thread["cost"]
        total["ms"] += thread["ms"]
        out.append(
            f"| {number} | {thread['role']} | {thread['title']} | {thread['answers']} | "
            f"{thread['turns']} | {thread['ms'] / 1000:.0f} s | {thousands(thread['tokens'])} "
            f"({thousands(thread['output'])}) | ${thread['cost']:.3f} | {thread['calls']} "
            f"({thread['refused']}) | {thread['failures']} |"
        )
    out += [
        "",
        f"All: {thousands(total['tokens'])} tokens, ${total['cost']:.3f}, "
        f"{total['ms'] / 1000:.0f} s of answers.",
        "",
        "## Tools, by time spent",
        "",
        "| tool | calls | refused | total | mean | longest |",
        "|---|---|---|---|---|---|",
    ]
    for name, tool in sorted(tools.items(), key=lambda item: -item[1]["ms"]):
        mean = tool["ms"] / tool["calls"] / 1000 if tool["calls"] else 0
        out.append(
            f"| {name} | {tool['calls']} | {tool['refused']} | {tool['ms'] / 1000:.1f} s | "
            f"{mean:.1f} s | {tool['longest'] / 1000:.1f} s |"
        )
    if refusals:
        out += ["", "## Refusals", ""]
        out += [f"- {title} · `{tool}`: {why}" for title, tool, why in refusals]
    if failures:
        out += ["", "## Failures", ""]
        out += [f"- {title}: {why}" for title, why in failures]
    return "\n".join(out)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("file", nargs="?", type=Path)
    parser.add_argument("--dir", type=Path, default=DEFAULT_DIR)
    args = parser.parse_args()
    path = args.file or last_file(args.dir)
    print(f"# Traces of {path}\n")
    print(summarize(read(path)))


if __name__ == "__main__":
    main()
