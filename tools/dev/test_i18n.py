#!/usr/bin/env python3
"""The tests of i18n.py, the state of the translations (`just i18n`):

    python3 tools/dev/test_i18n.py
"""

import contextlib
import io
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import i18n  # noqa: E402

ENGLISH = """// English
{
    "@name": "English",
    "@plural": "one",
    "menu.play": "Play",
    "chat.said": "{name} said {text}",
    "friends[one]": "{count} friend",
    "friends[other]": "{count} friends",
}
"""


# A file of the server whose strings are all answers.
ANSWERING = next(name for name in i18n.ANSWERS if name not in i18n.ANSWERS_IN)


class Tree:
    """A source tree of its own, with the language files `files` (name to text)."""

    def __init__(self, files: dict[str, str]):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        lang = self.root / "assets/lang"
        lang.mkdir(parents=True)
        (self.root / "assets/codex/guides").mkdir(parents=True)
        for name, text in files.items():
            (lang / name).write_text(text, encoding="utf-8")
        self.patch = mock.patch.multiple(
            i18n,
            ROOT=self.root,
            LANG=lang,
            GUIDES=self.root / "assets/codex/guides",
            STAMPS=self.root / "tools/dev/i18n_stamps",
            LAUNCHER=self.root / "apps/launcher/lang",
            SITES=self.root / "apps/web/ui/i18n",
            CLIENT=self.root / "crates/client/src",
            SERVER=self.root / "crates/server/src",
            SHARED=self.root / "crates/shared/src",
        )

    def __enter__(self):
        self.patch.start()
        return self

    def __exit__(self, *_):
        self.patch.stop()
        self.dir.cleanup()

    def write(self, name: str, text: str):
        (self.root / "assets/lang" / name).write_text(text, encoding="utf-8")


def run(*args: str) -> tuple[int, str]:
    """The exit code and the output of `i18n.py args`."""
    out, err = io.StringIO(), io.StringIO()
    with mock.patch.object(sys, "argv", ["i18n.py", *args]):
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = i18n.main()
    return code, out.getvalue() + err.getvalue()


def language(name: str, plural: str, texts: str) -> str:
    return f'{{\n    "@name": "{name}",\n    "@plural": "{plural}",\n{texts}}}\n'


class TestI18n(unittest.TestCase):
    def test_a_ron_map_reads_its_comments_and_escapes(self):
        texts = i18n.parse_ron_map(
            '// a comment\n{ /* and another */ "a": "say \\"hi\\"\\n", "b": "\\u{e9}t\\u00e9", }',
            Path("x.ron"),
        )
        self.assertEqual(texts, {"a": 'say "hi"\n', "b": "été"})
        with self.assertRaises(i18n.RonError):
            i18n.parse_ron_map('{"a": "x", "a": "y"}', Path("twice.ron"))

    def test_an_incomplete_language_passes_and_says_what_it_lacks(self):
        with Tree({"en.ron": ENGLISH, "es.ron": language("Español", "one", '    "menu.play": "Jugar",\n')}):
            code, out = run("es", "--missing")
            self.assertEqual(code, 0, out)
            self.assertIn("es missing game chat.said", out)
            self.assertIn("es missing game friends[one]", out)
            self.assertNotIn("missing game menu.play", out)

    def test_a_broken_english_file_is_named_with_what_is_wrong_in_it(self):
        with Tree({"en.ron": ENGLISH.replace('"menu.play": "Play"', '"menu.play" "Play"')}) as tree:
            for sources in ("crates/client/src", "crates/server/src"):
                (tree.root / sources).mkdir(parents=True)
            code, out = run()
            self.assertEqual(code, 1)
            self.assertRegex(out, r"error: \S*en\.ron:\d+")

    def test_a_wrong_parameter_fails(self):
        wrong = language("Español", "one", '    "chat.said": "{nombre} dijo {text}",\n')
        with Tree({"en.ron": ENGLISH, "es.ron": wrong}):
            code, out = run()
            self.assertEqual(code, 1)
            self.assertIn("chat.said", out)

    def test_a_key_english_lacks_fails(self):
        extra = language("Español", "one", '    "menu.nothing": "Nada",\n')
        with Tree({"en.ron": ENGLISH, "es.ron": extra}):
            code, out = run()
            self.assertEqual(code, 1)
            self.assertIn("menu.nothing", out)

    def test_the_plural_forms_are_those_of_the_rule_of_the_language(self):
        polish = language(
            "Polski",
            "polish",
            '    "friends[one]": "{count} przyjaciel",\n'
            '    "friends[few]": "{count} przyjaciół",\n'
            '    "friends[many]": "{count} przyjaciół",\n',
        )
        with Tree({"en.ron": ENGLISH, "pl.ron": polish}) as tree:
            code, out = run("pl", "--missing")
            self.assertEqual(code, 0, out)
            self.assertNotIn("friends", out)
            tree.write("pl.ron", polish.replace("friends[few]", "friends[two]"))
            code, out = run("pl")
            self.assertEqual(code, 1)
            self.assertIn("friends[two]", out)

    def test_a_text_empty_in_english_is_not_left_to_translate(self):
        english = ENGLISH.replace("{\n", '{\n    "event.sub": "",\n', 1)
        spanish = ENGLISH.replace("English", "Español").replace("{\n", '{\n    "event.sub": "",\n', 1)
        for text in (spanish, spanish.replace('    "event.sub": "",\n', "")):
            with Tree({"en.ron": english, "es.ron": text}):
                code, out = run("--missing")
                self.assertEqual(code, 0, out)
                self.assertNotIn("event.sub", out)
                self.assertIn("100.0%", out)

    def test_a_text_of_a_screen_written_in_the_code_fails(self):
        with Tree({"en.ron": ENGLISH}) as tree:
            client = tree.root / "crates/client/src"
            client.mkdir(parents=True)
            screen = client / "screen.rs"
            screen.write_text(
                'button(commands, "menu.play");\n'
                'text("{}: {}");\n'
                'text("rustcraft"); // i18n: the name of the game\n'
                '#[cfg(test)]\nmod tests {\n    fn a() { text("Only a test"); }\n}\n'
            )
            code, out = run()
            self.assertEqual(code, 0, out)
            screen.write_text('text(\n    "Log in first",\n);\nHint { action: "Submit" };\n')
            code, out = run()
            self.assertEqual(code, 1)
            self.assertIn("screen.rs:2: ", out)
            self.assertIn("Log in first", out)
            self.assertIn("hint.Submit", out)

    def answers(self, texts: str, source: str, name: str = ANSWERING) -> tuple[int, str]:
        """The run on a server whose file `name` is `source`, with the texts `texts`."""
        with Tree({"en.ron": ENGLISH.replace("}\n", texts + "}\n")}) as tree:
            path = tree.root / "crates/server/src" / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(source, encoding="utf-8")
            return run()

    def test_an_answer_of_the_server_without_a_text_fails(self):
        door = '    "server.door": "The door of {name} is shut",\n'
        said = 'say(format!("The door of {} is shut", name));\n'
        code, out = self.answers(door, said)
        self.assertEqual(code, 0, out)
        code, out = self.answers(door, said + 'say("The bridge is out");\n')
        self.assertEqual(code, 1)
        self.assertIn(f"{ANSWERING}:2: ", out)
        self.assertIn("The bridge is out", out)

    def test_a_text_of_an_answer_the_server_no_longer_says_fails(self):
        gone = '    "server.gate": "The gate is open",\n'
        code, out = self.answers(gone, 'say("The gate is shut"); // i18n: a test\n')
        self.assertEqual(code, 1)
        self.assertIn("server.gate", out)

    def test_what_no_player_reads_needs_no_text(self):
        source = textwrap.dedent("""
            say("The bridge is out"); // i18n: for the operators
            warn!("The bridge is out");
            // say("The bridge is out")
            #[cfg(test)]
            mod tests {
                fn a() { say("The bridge is out"); }
            }
        """)
        code, out = self.answers("", source)
        self.assertEqual(code, 0, out)

    def test_a_file_that_answers_players_is_checked(self):
        source = 'server.send_game_message(id, server_chat("The bridge is out"));\n'
        code, out = self.answers("", source, "world/bridge.rs")
        self.assertEqual(code, 1)
        self.assertIn("world/bridge.rs", out)

    def test_a_wrong_header_fails(self):
        with Tree({"en.ron": ENGLISH, "es.ron": language("Español", "slavic", "")}):
            code, out = run()
            self.assertEqual(code, 1)
            self.assertIn("@plural", out)

    def test_a_translation_is_stale_once_english_changes_until_it_is_translated_again(self):
        spanish = language("Español", "one", '    "menu.play": "Jugar",\n')
        with Tree({"en.ron": ENGLISH, "es.ron": spanish}) as tree:
            code, out = run("--stamp", "es")
            self.assertEqual(code, 0, out)
            _, out = run("es", "--stale")
            self.assertNotIn("stale", out)
            tree.write("en.ron", ENGLISH.replace('"Play"', '"Play now"'))
            _, out = run("es", "--stale")
            self.assertIn("es stale game menu.play", out)
            # stamping again without a new translation does not hide it
            run("--stamp", "es")
            _, out = run("es", "--stale")
            self.assertIn("es stale game menu.play", out)
            # translated again, then stamped, it is not stale
            tree.write("es.ron", spanish.replace('"Jugar"', '"Jugar ya"'))
            run("--stamp", "es")
            _, out = run("es", "--stale")
            self.assertNotIn("stale game menu.play", out)

    def test_a_language_names_what_only_a_content_file_names(self):
        content = """// a pack
(
    families: [(
        each: {"r": ["stone", "dark_rock"], "en": ["Stone", "Dark Rock"]},
        blocks: {"{r}_spire": (name: (en: "{en} Spire"), like: "{r}", faces: (all: "{R}"))},
    )],
    blocks: {
        "amber": (name: (en: "Amber", fr: "Ambre"), drops: [(1, "amber", 1)]),
        // over several lines, a parenthesis in a text
        "root_stone": (
            hardness: 1.5,
            name: (
                en: "Rootstone (old)",
            ),
        ),
        "nameless": (like: "stone"),
    },
    mobs: {
        "glass_moth": (
            name: (en: "Glass Moth"),
            size: (0.6, 0.4, 0.6), drops: [(item: "amber", count: Range(1, 2))],
        ),
    },
    recipes: [(out: "amber", pattern: ["A"], key: {'A': "root_stone"})],
)
"""
        names = {
            "item.Amber": "Ámbar",
            "item.RootStone": "Piedra raíz",
            "item.DarkRockSpire": "Aguja de roca oscura",
            "mob.GlassMoth": "Polilla de cristal",
        }
        texts = "".join(f'    "{key}": "{text}",\n' for key, text in names.items())
        with Tree({"en.ron": ENGLISH, "es.ron": language("Español", "one", texts)}) as tree:
            pack = tree.root / "assets/content/amber"
            pack.mkdir(parents=True)
            (pack / "amber.ron").write_text(content, encoding="utf-8")
            code, out = run("es", "--missing")
            self.assertEqual(code, 0, out)
            for key in names:
                self.assertNotIn(f"missing game {key}", out)
            self.assertIn("missing game item.StoneSpire", out)
            self.assertNotIn("Nameless", out)
            tree.write("es.ron", language("Español", "one", '    "mob.NoSuchMob": "Nadie",\n'))
            code, out = run("es")
            self.assertEqual(code, 1)
            self.assertIn("mob.NoSuchMob: no such key in English", out)

    def test_the_files_of_the_source_tree_have_no_error(self):
        code, out = run("--missing")
        self.assertEqual(code, 0, out)


if __name__ == "__main__":
    unittest.main()
