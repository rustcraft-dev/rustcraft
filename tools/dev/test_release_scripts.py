#!/usr/bin/env python3
"""The tests of generate_release.py, launcher_version.py and discord_announce.py:

    python3 tools/dev/test_release_scripts.py
"""

import doctest
import subprocess
import tempfile
import unittest
from pathlib import Path

import discord_announce
import generate_release
import launcher_version


class LauncherVersion(unittest.TestCase):
    def repository(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = Path(folder.name)
        git = lambda *args: subprocess.run(
            ["git", "-C", root, "-c", "user.name=t", "-c", "user.email=t@t", *args],
            check=True, capture_output=True, text=True,
        ).stdout.strip()
        git("init", "-q")

        def commit(path):
            Path(root, path).parent.mkdir(parents=True, exist_ok=True)
            with open(Path(root, path), "a") as file:
                file.write("x")
            git("add", "-A")
            git("commit", "-q", "-m", path)
            return git("rev-parse", "HEAD")

        return root, commit, git

    def test_the_version_moves_by_one_per_release_only_when_the_launcher_changes(self):
        root, commit, git = self.repository()
        commit("apps/launcher/src/main.rs")
        git("tag", "launcher-v0.3")
        self.assertEqual(launcher_version.launcher_version(root), "0.3")
        # a night that does not touch the launcher offers no new one
        commit("shared/lib.rs")
        self.assertEqual(launcher_version.launcher_version(root), "0.3")
        # several commits in apps/launcher/ before the next release move the version by one only
        commit("apps/launcher/src/main.rs")
        self.assertEqual(launcher_version.launcher_version(root), "0.4")
        commit("apps/launcher/README.md")
        self.assertEqual(launcher_version.launcher_version(root), "0.4")
        # an annotated tag for that release freezes 0.4 until apps/launcher/ changes again
        git("tag", "-a", "launcher-v0.4", "-m", "v0.4")
        self.assertEqual(launcher_version.launcher_version(root), "0.4")
        commit("apps/launcher/src/main.rs")
        self.assertEqual(launcher_version.launcher_version(root), "0.5")

    def test_the_newest_merged_tag_wins_numerically(self):
        root, commit, git = self.repository()
        commit("apps/launcher/src/main.rs")
        git("tag", "launcher-v0.9")
        commit("apps/launcher/src/main.rs")
        git("tag", "launcher-v0.10")
        at_ten = commit("shared/lib.rs")
        # a newer tag ahead of head is not counted when building an older commit
        commit("apps/launcher/src/main.rs")
        git("tag", "launcher-v0.11")
        self.assertEqual(launcher_version.launcher_version(root, at_ten), "0.10")
        self.assertEqual(launcher_version.launcher_version(root), "0.11")

    def test_a_launcher_moved_unchanged_since_a_tag_of_its_former_folder_keeps_its_version(self):
        root, commit, git = self.repository()
        commit("launcher/src/main.rs")
        git("tag", "launcher-v0.3")
        Path(root, "apps").mkdir()
        git("mv", "launcher", "apps/launcher")
        git("commit", "-q", "-m", "move")
        self.assertEqual(launcher_version.launcher_version(root), "0.3")
        commit("apps/launcher/src/main.rs")
        self.assertEqual(launcher_version.launcher_version(root), "0.4")

    def test_a_repository_without_a_launcher_tag_is_refused(self):
        root, commit, _ = self.repository()
        commit("apps/launcher/a.rs")
        with self.assertRaises(launcher_version.Unknown):
            launcher_version.launcher_version(root)


class Archive(unittest.TestCase):
    def test_an_archive_without_a_binary_or_the_mod_of_a_pack_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            repository = Path(folder)
            for pack in ("assets/content/abyss", "games/lobby"):
                (repository / pack / "mod").mkdir(parents=True)
                (repository / pack / "mod/Cargo.toml").touch()
            # a pack without a mod needs none built
            (repository / "assets/content/rustcraft").mkdir()
            whole = {*generate_release.FILES, *generate_release.BINARIES}
            whole |= {"data/content/abyss/gameplay.wasm", "data/network/lobby/gameplay.wasm"}

            self.assertEqual(generate_release.missing(whole, repository, False), [])
            for name in whole:
                self.assertTrue(generate_release.missing(whole - {name}, repository, False), name)
            # the binaries of the other system are not those of this one
            lacking = generate_release.missing(whole, repository, True)
            self.assertEqual(lacking, [f"{name}.exe" for name in generate_release.BINARIES])

    def test_the_names_of_both_kinds_of_archive_are_read_from_their_root(self):
        import shutil

        with tempfile.TemporaryDirectory() as folder:
            tree = Path(folder, "tree")
            (tree / "bin").mkdir(parents=True)
            (tree / "bin/rustcraft").touch()
            for kind in ("gztar", "zip"):
                archive = Path(shutil.make_archive(f"{folder}/made", kind, root_dir=tree))
                self.assertIn("bin/rustcraft", generate_release.names_in(archive))


def load_tests(loader, tests, ignore):
    # The announcement of Discord: two-number versions, the summary of the notes, one line a nightly
    tests.addTests(doctest.DocTestSuite(discord_announce))
    return tests


if __name__ == "__main__":
    unittest.main()
