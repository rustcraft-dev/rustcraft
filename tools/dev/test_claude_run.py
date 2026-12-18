#!/usr/bin/env python3
"""The tests of claude_run.py, the reader of the black box of /claude:

    python3 tools/dev/test_claude_run.py

They read the example session of tools/dev/tests/claude-sessions/ (copied to a temporary folder,
since the reader writes summary.md beside a session) and sessions they write themselves.
"""

import contextlib
import io
import json
import shutil
import tempfile
import unittest
from pathlib import Path

import claude_run

EXAMPLE = Path(__file__).parent / "tests" / "claude-sessions"


def run(*args) -> str:
    out = io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(io.StringIO()):
        claude_run.main([str(a) for a in args])
    return out.getvalue()


def write_lines(path: Path, lines: list[dict]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(json.dumps(line) + "\n" for line in lines))


def line(t_ms, src, ev, req=1, **fields) -> dict:
    return {"t_ms": t_ms, "tick": t_ms // 50, "day": 1.0, "req": req, "thread": 0, "src": src, "ev": ev, **fields}


class Example(unittest.TestCase):
    """What the reader tells of the example session."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name) / "sessions"
        shutil.copytree(EXAMPLE, self.root)
        self.dir = claude_run.session_dirs(self.root)[-1]
        self.session = claude_run.load_session(self.dir)

    def written(self) -> list[dict]:
        return [json.loads(p.read_text()) for p in sorted((self.dir / "requests").glob("*/request.json"))]

    def test_every_request_written_is_told_once_in_its_order(self):
        told = [r["req"] for r in self.session["requests"]]
        self.assertEqual(told, [record["req"] for record in self.written()])
        story = json.loads(run("--dir", self.root, "--json", "--no-summary"))
        self.assertEqual([r["req"] for r in story["requests"]], told)

    def test_kinds_outcomes_and_signals_are_names_of_the_reports(self):
        for request in self.session["requests"]:
            self.assertIn(request["kind"], claude_run.KINDS)
            self.assertIn(request["outcome"], claude_run.OUTCOMES)
            for signal in request["signals"]:
                self.assertIn(signal, claude_run.SIGNALS)

    def test_the_signals_a_session_wrote_are_kept_and_not_marked_derived(self):
        for request, record in zip(self.session["requests"], self.written()):
            for signal in record["signals"]:
                self.assertIn(signal, request["signals"])
                self.assertNotIn(signal, request["signals_derived"])

    def test_a_request_corrected_by_the_next_is_rephrased_and_its_follower_says_so(self):
        corrected = [r for r in self.session["requests"] if r["corrected_by"] is not None]
        self.assertTrue(corrected, "the example has a correction")
        for request in corrected:
            self.assertIn("rephrased", request["signals"])
            follower = next(r for r in self.session["requests"] if r["req"] == request["corrected_by"])
            self.assertEqual(follower["follows"], request["req"])

    def test_the_session_view_heads_with_each_request_then_details_those_with_signals(self):
        text = run("--dir", self.root, "--no-summary")
        table = text.split("## Requests with signals")[0]
        for request in self.session["requests"]:
            self.assertIn(f"| {request['req']} | {request['kind']} |", table)
        details = text.split("## Requests with signals")[1].split("## Chronology")[0]
        for request in self.session["requests"]:
            self.assertEqual(f"### #{request['req']} " in details, bool(request["signals"]))

    def test_the_chronology_leaves_the_noise_out_and_shows_unknown_events_as_they_are(self):
        chronology = run("--dir", self.root, "--no-summary").split("## Chronology")[1]
        for src, ev in claude_run.NOISE:
            self.assertNotIn(f"{src}/{ev} ", chronology)
        known = {"asked", "turn_ended", "called", "answered", "text", "ended", "failed", "hand"}
        others = [l for l in self.session["timeline"] if l["ev"] not in known and (l["src"], l["ev"]) not in claude_run.NOISE]
        self.assertTrue(others)
        for other in others:
            self.assertIn(f"{other['src']}/{other['ev']}", chronology)

    def test_a_piloted_request_shows_its_needs_refused_paths_incident_and_blocks(self):
        piloted = next(r for r in self.session["requests"] if r["kind"] == "play")
        text = run("--dir", self.root, piloted["req"])
        legs = claude_run.read_jsonl(piloted["dir"] / "legs.jsonl")
        for refused in (l for l in legs if "rule" in l):
            self.assertIn(refused["rule"], text.split("### Refused paths")[1].split("###")[0])
        brain = claude_run.read_jsonl(piloted["dir"] / "brain.jsonl")
        for need in (l for l in brain if "need" in l["ev"]):
            self.assertIn(need["need"], text.split("### Needs")[1].split("###")[0])
        for incident in piloted["incidents"]:
            self.assertIn(f"#### {incident['name']}", text)
            cells = incident["cells"]
            self.assertIsNotNone(cells)
            # one slice a height, one row a z, one character an x
            slices = text.split("one slice a height")[1].split("```text")[1].split("```")[0].strip().splitlines()
            heights = [row for row in slices if row.startswith("y=")]
            self.assertEqual(len(heights), cells["size"][1])
            rows = [row.strip() for row in slices if not row.startswith("y=")]
            self.assertEqual(len(rows), cells["size"][1] * cells["size"][2])
            self.assertTrue(all(len(row) == cells["size"][0] for row in rows))
            self.assertEqual(sum(row.count("@") for row in rows), 1)

    def test_the_lines_of_the_client_are_told_in_the_request_they_name_frames_included(self):
        client = claude_run.read_jsonl(self.dir / claude_run.CLIENT_FILE)
        self.assertTrue(client, "the example has lines of the client")
        for req in {l["req"] for l in client}:
            piloting = run("--dir", self.root, req).split("### Body, brain and legs")[1].split("###")[0]
            for l in (l for l in client if l["req"] == req):
                self.assertIn(f"client/{l['ev']}", piloting)
        # every line of the client once in the session's chronology, the frames left out
        chronology = run("--dir", self.root, "--no-summary").split("## Chronology")[1]
        self.assertNotIn("client/frames", chronology)
        self.assertIn("client/position_corrected", chronology)

    def test_the_client_saying_the_player_took_the_hand_back_is_a_signal(self):
        write_lines(self.dir / "requests/0001/claude.jsonl", [line(4200, "claude", "ev")])
        write_lines(self.dir / claude_run.CLIENT_FILE, [{"t_ms": 4300, "req": 1, "src": "client", "ev": "hand", "held": False, "by": "player"}])
        request = claude_run.load_session(self.dir)["requests"][0]
        self.assertIn("hand_taken", request["signals"])

    def test_a_case_replays_the_message_as_it_is_in_the_world_and_place_of_the_game(self):
        head = json.loads((self.dir / "session.json").read_text())
        for request in self.session["requests"]:
            case = run("--dir", self.root, request["req"], "--case")
            self.assertIn(f"prompt: {json.dumps(request['message'], ensure_ascii=False)},", case)
            self.assertIn(f"seed: {head['seed']},", case)
            self.assertRegex(case, r"start: At\(-?\d+, -?\d+, -?\d+\),")
            # one check held, the others proposed in comments, to read before keeping them
            checks = case.split("checks: [")[1].split("],")[0]
            active = [l.strip() for l in checks.splitlines() if l.strip() and not l.strip().startswith("//")]
            self.assertEqual(active, ["Answered,"])
            self.assertEqual(case.count("("), case.count(")"), case)

    def test_the_checks_proposed_follow_what_the_request_did(self):
        built = next(r for r in self.session["requests"] if r["kind"] == "build")
        self.assertIn("// Changed(min: ", run("--dir", self.root, built["req"], "--case"))
        question = next(r for r in self.session["requests"] if r["kind"] == "question")
        self.assertIn("// Unchanged,", run("--dir", self.root, question["req"], "--case"))

    def test_a_case_the_game_made_is_given_as_it_is(self):
        record = self.dir / "requests/0001/request.json"
        written = json.loads(record.read_text())
        written["case"] = '(id: "made", prompt: "x", checks: [Answered])'
        record.write_text(json.dumps(written))
        self.assertEqual(run("--dir", self.root, 1, "--case"), written["case"] + "\n")

    def test_a_trial_starts_from_the_incident_where_the_body_stood(self):
        piloted = next(r for r in self.session["requests"] if r["incidents"])
        incident = piloted["incidents"][0]["incident"]
        trial = run("--dir", self.root, piloted["req"], "--trial")
        feet = incident["body"]["feet"]
        self.assertIn(f"feet: ({feet[0]}, {feet[1]}, {feet[2]}),", trial)
        self.assertIn(f"world: Seed({json.loads((self.dir / 'session.json').read_text())['seed']}),", trial)
        self.assertIn(f"health: {incident['body']['health']},", trial)
        self.assertIn("expect: (ticks: ", trial)
        self.assertEqual(trial.count("("), trial.count(")"), trial)
        # the trial the game wrote beside its incident is given as it is
        (piloted["incidents"][0]["dir"] / "trial.ron").write_text("(name: \"made\")\n")
        self.assertEqual(run("--dir", self.root, piloted["req"], "--trial"), "(name: \"made\")\n")

    def test_a_trial_of_the_goal_finish_names_its_stage(self):
        piloted = next(r for r in self.session["requests"] if r["incidents"])
        place = piloted["incidents"][0]["dir"] / "incident.json"
        incident = json.loads(place.read_text())
        incident["goal"] = "stage 2 of 9"
        place.write_text(json.dumps(incident))
        trial = run("--dir", self.root, piloted["req"], "--trial")
        self.assertIn("goal: Finish,", trial)
        self.assertIn("stage: 2,", trial)

    def test_a_request_shows_the_arguments_and_answers_of_its_tools_whole(self):
        for request in self.session["requests"]:
            text = run("--dir", self.root, request["req"])
            for call in request["calls"]:
                self.assertIn(json.dumps(call["input"], indent=2, ensure_ascii=False), text)
            for answer in request["answers"]:
                self.assertIn(answer["text"], text)

    def test_an_unknown_request_is_refused_with_those_known(self):
        missing = max(r["req"] for r in self.session["requests"]) + 1
        with self.assertRaises(SystemExit) as refused:
            run("--dir", self.root, missing)
        self.assertIn(str(self.session["requests"][0]["req"]), str(refused.exception))

    def test_the_pictures_of_a_request_are_listed_by_their_path(self):
        request = self.session["requests"][0]
        picture = request["dir"] / "before.jpg"
        picture.write_bytes(b"\xff\xd8\xff\xd9")
        self.assertIn(str(picture), run("--dir", self.root, request["req"]))

    def test_the_summary_is_written_once_for_a_session_over(self):
        summary = self.dir / claude_run.SUMMARY_FILE
        shown = run("--dir", self.root)
        self.assertEqual(summary.read_text(), shown)
        summary.write_text("kept")
        run("--dir", self.root)
        self.assertEqual(summary.read_text(), "kept")

    def test_no_summary_is_written_on_request(self):
        run("--dir", self.root, "--no-summary")
        self.assertFalse((self.dir / claude_run.SUMMARY_FILE).exists())

    def test_the_stats_count_every_request_once(self):
        figures = json.loads(run("--dir", self.root, "--stats", "--json"))
        self.assertEqual(figures["requests"], len(self.session["requests"]))
        self.assertEqual(sum(k["requests"] for k in figures["kinds"].values()), figures["requests"])
        for kind in figures["kinds"].values():
            self.assertLessEqual(0, kind["succeeded"])
            self.assertLessEqual(kind["succeeded"], 1)
        for tool in figures["failing_tools"]:
            self.assertLessEqual(tool["failed"], tool["calls"])
        self.assertIn("## By kind", run("--dir", self.root, "--stats"))

    def test_a_game_folder_is_read_as_its_sessions(self):
        game = self.root.parent / "game"
        shutil.copytree(self.root, game / "agent" / "sessions")
        self.assertIn(self.dir.name, run("--dir", game, "--no-summary"))


class Sessions(unittest.TestCase):
    """What the reader does of sessions written here."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def session(self, name: str, lines: list[dict], head: dict | None = None, record: dict | None = None) -> Path:
        folder = self.root / name
        folder.mkdir()
        if head is not None:
            (folder / claude_run.SESSION_FILE).write_text(json.dumps(head))
        write_lines(folder / claude_run.TIMELINE_FILE, lines)
        by: dict[tuple, list] = {}
        for l in lines:
            if "req" in l:
                by.setdefault((l["req"], l["src"]), []).append(l)
        for (req, src), ls in by.items():
            write_lines(folder / "requests" / f"{req:04}" / f"{src}.jsonl", ls)
        if record is not None:
            (folder / "requests" / f"{record['req']:04}" / claude_run.REQUEST_FILE).write_text(json.dumps(record))
        return folder

    def calls(self, first: dict, second: dict) -> list[dict]:
        return [
            line(0, "request", "asked", message="put a torch there", origin={"kind": "player"}),
            line(1, "claude", "called", tool="mcp__rustcraft__build", input=first),
            line(2, "claude", "answered", tool="build", ok=False, text="refused: not free"),
            line(3, "claude", "called", tool="build", input=second),
            line(4, "claude", "answered", tool="build", ok=False, text="refused: not free"),
            line(5, "request", "turn_ended", end="done", outcome="done"),
        ]

    def test_the_same_failure_twice_is_a_repeated_error_and_two_different_ones_are_not(self):
        same = self.session("2026-12-17-10-00", self.calls({"at": [1, 2, 3]}, {"at": [1, 2, 3]}))
        other = self.session("2026-12-17-11-00", self.calls({"at": [1, 2, 3]}, {"at": [4, 5, 6]}))
        self.assertIn("repeated_error", claude_run.load_session(same)["requests"][0]["signals"])
        self.assertNotIn("repeated_error", claude_run.load_session(other)["requests"][0]["signals"])

    def test_a_request_without_its_record_is_read_from_its_lines(self):
        folder = self.session("2026-12-17-10-00", self.calls({}, {}))
        request = claude_run.load_session(folder)["requests"][0]
        self.assertEqual(request["message"], "put a torch there")
        self.assertEqual(request["outcome"], "succeeded")
        self.assertEqual(request["kind"], "build")
        self.assertIn("#1", run("--session", folder, "--no-summary"))

    def test_the_outcomes_of_the_black_box_read_as_those_of_the_reports(self):
        for written, told in claude_run.OUTCOME_NAMES.items():
            folder = self.session(f"2026-12-17-{written}", self.calls({}, {}), record={"req": 1, "outcome": written})
            self.assertEqual(claude_run.load_session(folder)["requests"][0]["outcome"], told)
            self.assertIn(told, claude_run.OUTCOMES)

    def test_a_line_that_is_no_json_and_a_missing_session_file_are_no_error(self):
        folder = self.session("2026-12-17-10-00", [line(0, "brain", "an_event_of_tomorrow", step=3)])
        with (folder / claude_run.TIMELINE_FILE).open("a") as timeline:
            timeline.write("{not json\n")
        text = run("--session", folder, "--no-summary")
        self.assertIn("brain/an_event_of_tomorrow", text)

    def test_the_last_session_is_the_newest_by_its_date(self):
        self.session("2026-12-17-09-00-old", [line(0, "request", "asked", message="the old one")])
        self.session("2026-12-17-21-00-new", [line(0, "request", "asked", message="the new one")])
        text = run("--dir", self.root, "--no-summary")
        self.assertIn("the new one", text)
        self.assertNotIn("the old one", text)

    def test_the_newest_session_still_open_gets_no_summary_and_an_older_one_does(self):
        old = self.session("2026-12-17-09-00", [line(0, "request", "asked", message="a")], head={})
        new = self.session("2026-12-17-21-00", [line(0, "request", "asked", message="b")], head={})
        run("--dir", self.root)
        self.assertFalse((new / claude_run.SUMMARY_FILE).exists())
        run("--dir", self.root, "--session", old.name)
        self.assertTrue((old / claude_run.SUMMARY_FILE).exists())

    def test_blocks_in_another_format_are_said_not_drawn(self):
        folder = self.session("2026-12-17-10-00", [line(0, "body", "stuck", at=[0, 0, 0])])
        incident = folder / "requests" / "0001" / "incidents" / "01-stuck"
        incident.mkdir(parents=True)
        (incident / claude_run.CELLS_FILE).write_text("(blocks: {})")
        request = claude_run.load_session(folder)["requests"][0]
        self.assertIn("body_stuck", request["signals"])
        self.assertIn("not drawn", run("--session", folder, 1))


if __name__ == "__main__":
    unittest.main()
