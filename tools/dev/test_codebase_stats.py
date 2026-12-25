#!/usr/bin/env python3
"""The tests of codebase_stats.py, the figures of rustcraft.dev/codebase:

    python3 tools/dev/test_codebase_stats.py

They read a repository made here, in a temporary folder.
"""

import subprocess
import tempfile
import unittest
from pathlib import Path

import codebase_stats


class Repository(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.git("init", "--quiet")

    def git(self, *args):
        subprocess.run(
            ["git", "-C", self.root, "-c", "user.name=T", "-c", "user.email=t@localhost",
             "-c", "commit.gpgsign=false", *args],
            check=True,
        )

    def commit(self, **files: str | None) -> None:
        """A commit where each of `files` (`name_json` for `name.json`) has this text, or goes."""
        for name, text in files.items():
            path = self.root / name.replace("_", ".")
            if text is None:
                path.unlink()
            else:
                path.write_text(text)
        self.git("add", "--all")
        self.git("commit", "--quiet", "--message", "test: files")

    def test_a_file_dumped_by_a_tool_counts_neither_in_the_tree_nor_in_the_history(self):
        dump = "1\n" * codebase_stats.MAX_BYTES
        self.commit(a_py="a\nb\n", dump_json=dump)
        self.commit(a_py="a\nc\nd\n", dump_json=dump + "2\n")
        self.commit(dump_json=None)
        self.assertEqual(codebase_stats.tree_stats(str(self.root), "HEAD~1", {})["lines"], 3)
        commits = codebase_stats.commit_stats(str(self.root), "HEAD", {})
        self.assertEqual([(c["added"], c["removed"], c["files"]) for c in commits], [(0, 0, 0), (2, 1, 1), (2, 0, 1)])


if __name__ == "__main__":
    unittest.main()
