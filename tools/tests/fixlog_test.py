#!/usr/bin/env python3
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/docs"))
import fixlog

OLD = b"# Fix log\n\n## Old heading\n\nOld history.\n"
ENTRY = ("## 2026-12-27 \u2014 Fixture {}\n\n"
         "- Symptom: example\n- Cause: example\n- Fix: example\n- Guard: red then green\n")


class FixlogTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.history = self.root / "docs/history/FIXLOG.md"
        self.pending = self.history.parent / "fixlog.d"
        self.pending.mkdir(parents=True)
        self.history.write_bytes(OLD)

    def entry(self, name, *, body=None):
        self.pending.mkdir(exist_ok=True)
        path = self.pending / f"2026-12-27-{name}.md"
        path.write_bytes((body or ENTRY.format(name)).encode())
        return path

    def git(self, *args):
        return subprocess.run(["git", "-C", str(self.root), *args],
                              check=True, capture_output=True, text=True).stdout

    def test_two_branches_without_union_and_idempotent_fold(self):
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Fixture")
        self.git("config", "user.email", "fixture@example.com")
        self.git("add", ".")
        self.git("commit", "-qm", "base")
        self.git("switch", "-qc", "first")
        self.entry("issue-1")
        self.git("add", ".")
        self.git("commit", "-qm", "first")
        self.git("switch", "-qc", "second", "main")
        self.entry("issue-2")
        self.git("add", ".")
        self.git("commit", "-qm", "second")
        self.git("merge", "--no-edit", "first")
        self.assertEqual(self.history.read_bytes(), OLD)
        self.assertEqual(fixlog.fold(self.root, write=False), 2)
        self.assertEqual(fixlog.fold(self.root, write=True), 2)
        result = self.history.read_bytes()
        self.assertTrue(result.endswith(OLD[len(fixlog.START):]))
        self.assertEqual(result.count(b"<!-- fixlog:"), 2)
        self.assertFalse(list(self.pending.glob("*.md")))
        self.assertEqual(fixlog.fold(self.root, write=True), 0)
        self.assertEqual(self.history.read_bytes(), result)

    def test_review_checks_new_entry_not_existing_history(self):
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Fixture")
        self.git("config", "user.email", "fixture@example.com")
        self.git("add", ".")
        self.git("commit", "-qm", "base")
        self.git("switch", "-qc", "behavior")
        (self.root / "example.rs").write_text("fn changed() {}")
        self.git("add", ".")
        self.git("commit", "-qm", "code")
        with self.assertRaisesRegex(ValueError, "no new committed"):
            fixlog.require_entry(self.root, "main")
        self.entry("issue-1")
        self.git("add", ".")
        self.git("commit", "-qm", "entry")
        fixlog.require_entry(self.root, "main")
        fragment = self.pending / "2026-12-27-issue-1.md"
        fragment.write_bytes(fragment.read_bytes().replace(b"example", b"changed"))
        with self.assertRaisesRegex(ValueError, "committed fragment differs"):
            fixlog.require_entry(self.root, "main")
        self.git("restore", str(fragment.relative_to(self.root)))
        self.git("switch", "-qc", "legacy", "main")
        self.history.write_bytes(fixlog.START + ENTRY.format("legacy").encode() + OLD[len(fixlog.START):])
        self.git("add", ".")
        self.git("commit", "-qm", "legacy entry")
        fixlog.require_entry(self.root, "main")

    def test_missing_sections_and_empty_pending_distinguishable(self):
        self.assertEqual(fixlog.fold(self.root, write=False), 0)
        path = self.entry("bad", body=ENTRY.format("bad").replace("- Guard: red then green\n", ""))
        with self.assertRaisesRegex(ValueError, "missing guard"):
            fixlog.fold(self.root, write=True)
        self.assertEqual(self.history.read_bytes(), OLD)
        self.assertTrue(path.exists())

    def test_interrupted_fold_recovery_and_changed_fragment_rejected(self):
        path = self.entry("issue-1")
        data = path.read_bytes()
        fixlog.fold(self.root, write=True)
        result = self.history.read_bytes()
        path.write_bytes(data)
        self.assertEqual(fixlog.fold(self.root, write=True), 1)
        self.assertEqual(self.history.read_bytes(), result)
        path.write_bytes(data.replace(b"example", b"changed"))
        with self.assertRaisesRegex(ValueError, "disagrees"):
            fixlog.fold(self.root, write=True)
        self.assertEqual(self.history.read_bytes(), result)
        self.assertTrue(path.exists())


if __name__ == "__main__":
    unittest.main(verbosity=2)
