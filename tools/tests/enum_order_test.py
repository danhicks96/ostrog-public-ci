"""The save-enum guard must fail closed on bad refs and failed Git reads.

Uses real scratch Git repositories; no network, no game build, no writes to the checkout.
"""
import os
import shutil
import stat
import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "tools/enum_order.py"
CI = ROOT / "tools/ci.sh"
BASE_ENUM = "pub enum E { A, B }\n"


class EnumOrder(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.work = Path(scratch.name)
        self.repo = self.work / "repo"
        self.env = {
            **os.environ,
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_AUTHOR_NAME": "Test",
            "GIT_AUTHOR_EMAIL": "test@example.invalid",
            "GIT_COMMITTER_NAME": "Test",
            "GIT_COMMITTER_EMAIL": "test@example.invalid",
        }
        src = self.repo / "crates/hf-sim/src"
        src.mkdir(parents=True)
        (src / "lib.rs").write_text(BASE_ENUM, encoding="utf-8")
        self.git("init", "-q")
        self.git("add", ".")
        self.git("commit", "-qm", "base")
        self.git("tag", "v1")
        # A second commit makes HEAD~1 resolvable, as it is in the real CI checkout.
        self.git("commit", "--allow-empty", "-qm", "second")

    def git(self, *args, repo=None):
        return subprocess.run(
            ["git", "-C", str(repo or self.repo), *args],
            check=True,
            capture_output=True,
            text=True,
            env=self.env,
        )

    def write(self, name, text):
        (self.repo / "crates/hf-sim/src" / name).write_text(text, encoding="utf-8")

    def run_guard(self, arg, wt=None, env=None):
        return subprocess.run(
            [sys.executable, "-I", str(SCRIPT), str(wt or self.repo), arg],
            capture_output=True,
            text=True,
            env=env or self.env,
        )

    def fake_git_env(self, failing):
        """A PATH with a git wrapper that fails only one subcommand."""
        real = shutil.which("git")
        self.assertIsNotNone(real)
        bindir = self.work / "bin"
        bindir.mkdir(exist_ok=True)
        wrapper = bindir / "git"
        wrapper.write_text(
            "#!/bin/sh\n"
            f"for a in \"$@\"; do [ \"$a\" = {failing} ] && exit 23; done\n"
            f"exec {real!r} \"$@\"\n",
            encoding="utf-8",
        )
        wrapper.chmod(wrapper.stat().st_mode | stat.S_IXUSR)
        return {**self.env, "PATH": f"{bindir}{os.pathsep}{self.env.get('PATH', '')}"}

    def test_append_only_addition_and_new_file_pass(self):
        self.write("lib.rs", "pub enum E { A, B, C }\n")
        self.write("fresh.rs", "pub enum BrandNew { One, Two }\n")
        r = self.run_guard("v1")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("OK", r.stdout)

    def test_reordered_enum_fails(self):
        self.write("lib.rs", "pub enum E { C, A, B }\n")
        r = self.run_guard("v1")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("reordered", r.stdout)
        self.assertNotIn("OK", r.stdout)

    def test_bad_ref_is_not_a_pass(self):
        r = self.run_guard("no-such-ref")
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("unreadable comparison baseline", r.stderr)
        self.assertNotIn("OK", r.stdout)

    def test_failed_git_read_is_not_a_pass(self):
        self.write("lib.rs", "pub enum E { A, B, C }\n")
        for failing, message in (
            ("ls-files", "git ls-files failed"),
            ("ls-tree", "git ls-tree failed"),
            ("show", "git show failed"),
        ):
            with self.subTest(failing=failing):
                r = self.run_guard("v1", env=self.fake_git_env(failing))
                self.assertNotEqual(r.returncode, 0)
                self.assertIn(message, r.stderr)
                self.assertNotIn("OK", r.stdout)

    def test_baseline_selection_distinguishes_skip_from_error(self):
        ok = self.run_guard("--select-baseline")
        self.assertEqual(ok.returncode, 0, ok.stdout + ok.stderr)
        self.assertEqual(ok.stdout.strip(), "v1")

        self.write("lib.rs", "pub enum E { A, B, C }\n")
        self.git("add", ".")
        self.git("commit", "-qm", "second")
        self.git("tag", "-d", "v1")
        skipped = self.run_guard("--select-baseline")
        self.assertEqual(skipped.returncode, 2, skipped.stdout + skipped.stderr)
        self.assertIn("no release baseline", skipped.stderr)

        broken = self.run_guard("--select-baseline", wt=self.work / "not-a-repo")
        self.assertEqual(broken.returncode, 1)
        self.assertIn("not a Git work tree", broken.stderr)

        bad_git = self.run_guard("--select-baseline", env=self.fake_git_env("tag"))
        self.assertEqual(bad_git.returncode, 1)
        self.assertIn("git tag failed", bad_git.stderr)

    def caller_shell(self):
        lines = CI.read_text(encoding="utf-8").splitlines(keepends=True)
        start = next(i for i, line in enumerate(lines) if line.startswith("# Saved enums keep"))
        end = next(i for i, line in enumerate(lines) if line.startswith("# Every GDScript"))
        return "".join(lines[start:end])

    def run_caller(self, wt, env=None):
        (wt / "tools").mkdir(parents=True, exist_ok=True)
        shutil.copyfile(SCRIPT, wt / "tools/enum_order.py")
        return subprocess.run(
            ["bash", "-e", "-o", "pipefail", "-c", self.caller_shell()],
            cwd=wt,
            capture_output=True,
            text=True,
            env=env or self.env,
        )

    def test_caller_fails_when_selection_fails(self):
        text = CI.read_text(encoding="utf-8")
        self.assertIn("tools/enum_order.py . --select-baseline", text)
        self.assertNotIn("git tag --merged", text)
        self.assertNotIn("| head -1", text)
        self.assertIn('[ "$rc" -eq 2 ]', text)
        self.assertIn("exit 1", text)

    def test_caller_runs_check_skips_only_no_baseline_and_fails_broken_reads(self):
        self.write("lib.rs", "pub enum E { A, B, C }\n")
        passed = self.run_caller(self.repo)
        self.assertEqual(passed.returncode, 0, passed.stdout + passed.stderr)
        self.assertIn("OK", passed.stdout)

        self.write("lib.rs", "pub enum E { C, A, B }\n")
        reordered = self.run_caller(self.repo)
        self.assertNotEqual(reordered.returncode, 0)
        self.assertIn("reordered", reordered.stdout)

        self.write("lib.rs", "pub enum E { A, B, C }\n")
        self.git("tag", "-d", "v1")
        skipped = self.run_caller(self.repo)
        self.assertEqual(skipped.returncode, 0, skipped.stdout + skipped.stderr)
        self.assertIn("no release baseline; skipped by design", skipped.stdout)

        broken = self.run_caller(self.work / "bare", env=self.fake_git_env("tag"))
        self.assertNotEqual(broken.returncode, 0)
        self.assertIn("could not select a trustworthy comparison baseline", broken.stderr)


if __name__ == "__main__":
    unittest.main()
