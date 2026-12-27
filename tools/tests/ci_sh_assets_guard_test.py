"""tools/ci.sh must generate the ephemeral art assets before it runs the test suite (#1947).

The public tree tracks no PNGs under godot/, so seven art-asset tests fail on a clean checkout
unless tools/ci_source_assets.py has run first. The workflows already do this; the local script
once did not.
"""
import re
import unittest
from pathlib import Path

CI = (Path(__file__).resolve().parents[1] / "ci.sh").read_text()


def first_line(pattern):
    for n, line in enumerate(CI.splitlines()):
        if not line.lstrip().startswith("#") and re.search(pattern, line):
            return n
    return None


class CiShGeneratesAssets(unittest.TestCase):
    def test_generator_runs_before_the_first_test_command(self):
        gen = first_line(r"python3 (-I )?tools/ci_source_assets\.py\s*$")
        tests = first_line(r"cargo (nextest run|test)\b")
        self.assertIsNotNone(gen, "ci.sh never runs tools/ci_source_assets.py")
        self.assertIsNotNone(tests)
        self.assertLess(gen, tests, "the generator must run before the tests")


if __name__ == "__main__":
    unittest.main()
