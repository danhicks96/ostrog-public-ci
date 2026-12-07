#!/usr/bin/env python3
"""Check the real build-script fingerprint using a dependency-free crate and disposable Git dirs."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import unittest

BUILD_RS = Path(__file__).resolve().parents[2] / "crates/hf-sim/build.rs"
PROBE = "ostrog_commit_pin_probe"


class BuildCommitPin(unittest.TestCase):
    def setUp(self):
        fixture = tempfile.TemporaryDirectory(prefix="ostrog-commit-pin-")
        self.addCleanup(fixture.cleanup)
        self.root = Path(fixture.name)
        self.repo = self.root / "source"
        self.repo.mkdir()
        (self.repo / "src").mkdir()
        (self.repo / "Cargo.toml").write_text(
            f'[package]\nname = "{PROBE}"\nversion = "0.0.0"\nedition = "2021"\n',
            encoding="utf-8",
        )
        (self.repo / "src/main.rs").write_text(
            'fn main() { println!("{}", env!("HF_GIT_COMMIT")); }\n',
            encoding="utf-8",
        )
        shutil.copyfile(BUILD_RS, self.repo / "build.rs")
        shutil.copyfile(BUILD_RS.parents[2] / "rust-toolchain.toml", self.repo / "rust-toolchain.toml")
        self.env = os.environ.copy()
        for key in ("GIT_DIR", "GIT_WORK_TREE", "GIT_COMMON_DIR", "GIT_INDEX_FILE", "GIT_CONFIG_COUNT"):
            self.env.pop(key, None)
        self.env.update(
            CARGO_TARGET_DIR=str(self.root / "target"),
            GIT_CONFIG_NOSYSTEM="1",
            GIT_CONFIG_GLOBAL=os.devnull,
        )

    def run_in(self, repo, *argv):
        p = subprocess.run(
            argv, cwd=repo, env=self.env, stdout=subprocess.PIPE,
            stderr=subprocess.PIPE, text=True, timeout=30, check=False,
        )
        self.assertEqual(p.returncode, 0, f"{argv[0]} failed: {p.stderr}")
        return p

    def git(self, repo, *args):
        return self.run_in(repo, "git", *args).stdout.strip()

    def init_repo(self):
        self.git(self.repo, "init", "--quiet")
        self.git(self.repo, "symbolic-ref", "HEAD", "refs/heads/main")
        self.git(self.repo, "config", "user.name", "Ostrog Test")
        self.git(self.repo, "config", "user.email", "test@example.com")
        self.git(self.repo, "add", ".")
        self.git(self.repo, "commit", "--quiet", "-m", "Original source")

    def assert_build(self, repo, *, rebuilt, expected=None):
        output = self.run_in(repo, "cargo", "build", "--offline", "--color", "never")
        self.assertEqual(f"Compiling {PROBE}" in output.stderr, rebuilt, output.stderr)
        exe = PROBE + (".exe" if os.name == "nt" else "")
        result = self.run_in(repo, str(self.root / "target/debug" / exe)).stdout.strip()
        if expected is None:
            expected = self.git(repo, "rev-parse", "--short=10", "HEAD")
        self.assertEqual(result, expected)
        # Separate subsequent metadata writes from the just recorded Cargo fingerprint.
        time.sleep(0.03)
        return result

    def test_change_in_another_linked_branch_does_not_rebuild(self):
        self.init_repo()
        linked = self.root / "linked"
        self.git(self.repo, "worktree", "add", "--quiet", "-b", "checked", str(linked))
        initial = self.assert_build(linked, rebuilt=True)
        self.git(self.repo, "branch", "unrelated")
        self.git(self.repo, "update-ref", "refs/remotes/example/new", "HEAD")
        self.assert_build(linked, rebuilt=False, expected=initial)
        self.git(linked, "commit", "--quiet", "--allow-empty", "-m", "Advance this branch")
        self.assertNotEqual(self.assert_build(linked, rebuilt=True), initial)

    def test_detached_head_only_rebuilds_when_its_own_pin_moves(self):
        self.init_repo()
        self.git(self.repo, "checkout", "--quiet", "--detach")
        initial = self.assert_build(self.repo, rebuilt=True)
        self.git(self.repo, "branch", "unrelated")
        self.assert_build(self.repo, rebuilt=False, expected=initial)
        self.git(self.repo, "commit", "--quiet", "--allow-empty", "-m", "Advance detached HEAD")
        self.assertNotEqual(self.assert_build(self.repo, rebuilt=True), initial)

    def test_packed_pin_stays_correct_when_commit_creates_a_loose_ref(self):
        self.init_repo()
        self.git(self.repo, "pack-refs", "--all", "--prune")
        self.assertFalse((self.repo / ".git/refs/heads/main").exists())
        initial = self.assert_build(self.repo, rebuilt=True)
        self.git(self.repo, "commit", "--quiet", "--allow-empty", "-m", "Write a new loose ref")
        self.assertNotEqual(self.assert_build(self.repo, rebuilt=True), initial)

    def test_export_without_git_has_an_unknown_pin(self):
        self.assert_build(self.repo, rebuilt=True, expected="unknown")


if __name__ == "__main__":
    unittest.main(verbosity=2)
