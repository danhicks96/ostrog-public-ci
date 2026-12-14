"""Offline checks for the read-only acceptance review."""
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / "docs/acceptance_review.py"
review = runpy.run_path(str(SCRIPT))["review"]


def row(key, proof="See linked checks.", state="In review", target=10):
    return f"""### {key} · Trial
**State:** {state} · **Public PR:** [#21](https://example.org/pull/21)
Tracking issue: [#10](https://example.org/issues/{target}).
**Acceptance:** {proof}
"""


class Acceptance(unittest.TestCase):
    def setUp(self):
        self.snapshot = dict(issues=[dict(number=10, title="[OST-123] Parent with slices", state="OPEN")],
                             pulls=[dict(number=21, state="OPEN")])

    def test_summary_and_retired_rows(self):
        self.assertEqual(review(row("OST-123"), self.snapshot), [])
        text = "| OST-222 | #77 | Retired |\n" + row("OST-222", "`cut")
        self.assertEqual(review(text, self.snapshot), [])

    def test_reused_and_missing_numbers(self):
        found = review(row("OST-124") + row("OST-125", target=77), self.snapshot)
        self.assertIn("number refers to another OST entry", found[0]["reasons"])
        self.assertEqual(found[1]["reasons"], ["link number mismatch", "linked issue unavailable"])

    def test_cutoff_and_merge_retain_evidence(self):
        self.snapshot["pulls"][0]["state"] = "MERGED"
        for proof in ["check `tools/", "x" * 600]:
            entry, = review(row("OST-123", proof), self.snapshot)
            self.assertEqual(entry["reasons"], ["possible cutoff", "merged PR with unsettled ledger state"])
            self.assertEqual(entry["acceptance"], proof)
            self.assertEqual(entry["pulls"], [21])

    def test_multiple_followups(self):
        self.snapshot["issues"].append(dict(number=99, title="OST-123 acceptance", state="OPEN"))
        entry, = review(row("OST-123", state="Landed"), self.snapshot)
        self.assertEqual(entry["reasons"], ["multiple open issues", "open acceptance after integration"])
        self.assertEqual(entry["open_issues"], [10, 99])

    def test_missing_input_is_not_a_clean_review(self):
        with tempfile.TemporaryDirectory() as work:
            result = subprocess.run([sys.executable, "-I", SCRIPT, "missing.json"],
                                    cwd=work, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("unavailable", result.stderr)
            self.assertFalse(list(Path(work).iterdir()))


if __name__ == "__main__":
    unittest.main()
