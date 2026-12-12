"""Offline tests for the evidence checks in autonomy_report.py."""
import json
from pathlib import Path
import runpy
import tempfile
import unittest

report = runpy.run_path(str(Path(__file__).resolve().parents[1] / "autonomy_report.py"))


class Report(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.path = Path(directory.name) / "input.txt"

    def write(self, *records):
        self.path.write_text("".join(json.dumps(d) + "\n" for d in records), encoding="utf8")

    def test_family_comparisons_require_matched_worlds_and_distinct_policies(self):
        run = dict(mode="cohort", days=6, seed=7, policy="enhanced", initial_digest="a")
        for other in [dict(run, policy="previous", initial_digest="b"), run]:
            self.write(run, other)
            with self.assertRaises(ValueError):
                list(report["family_runs"]([self.path]))

    def test_repeated_customs_count_once_per_world_and_include_absence(self):
        def run(seed, *ticks):
            customs = [dict(label="<tale>", formed=t) for t in ticks]
            return dict(mode="natural", days=20, seed=seed, policy="enhanced",
                        survival=dict(active_customs=customs))
        html = "".join(report["repeated_customs"]([
            run(1, 25, 20), run(2, 20), run(3), run(4, 40)]))
        self.assertIn("2 distinct sets", html)
        self.assertIn("&lt;tale&gt;<td>3 / 4<td>20<td>2", html)
        self.assertNotIn("<tale>", html)

    def test_one_changed_target_requires_a_matching_simulation(self):
        self.path.write_text("Seed 7, tick 0\nChanged active targets on that tick: 1\n"
                             "Original " + "a" * 64 + "\n", encoding="utf8")
        with self.assertRaises(ValueError):
            list(report["one_choice"](self.path, {(7, "b" * 64)}))

    def test_only_clear_reversals_among_available_options_count(self):
        def option(goal, score, weight, available=True):
            return dict(goal=goal, score=score, available=available, evidence=dict(
                target=dict(purpose="Eat", at=dict(x=2, y=3, z=0)),
                recall=dict(tick=12, label="<smell>", weight=weight)))

        def decision(next_score, chosen="meal"):
            return dict(t="decide", agent=1, chose=chosen, tick=20, options=[
                option("unavailable", 0.9, -0.3, False),
                option("meal", 0.5, 0.1), option("root", next_score, 0)])

        self.write(dict(seed=7, decision_policy=dict(senses=True)),
                   decision(0.45), decision(0.401), decision(0.45, "root"))
        html = "".join(report["cue_examples"](self.path))
        self.assertIn("Decisions with a changed score · 3", html)
        self.assertIn("Clear changes in first place · 1", html)
        self.assertNotIn("<smell>", html)
        self.assertNotIn("unavailable", html)


if __name__ == "__main__":
    unittest.main()
