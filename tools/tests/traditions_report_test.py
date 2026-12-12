"""Run with python3 -I tools/tests/traditions_report_test.py."""
import json
import runpy
import tempfile
import unittest
from pathlib import Path

source = runpy.run_path(str(Path(__file__).resolve().parents[1] / "traditions_report.py"))


class TraditionsReport(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.path = Path(self.temp.name) / "annual.jsonl"
        self.old = dict(seed=8, policy="v4", initial_digest="x", initial_people=[1, 2],
                        steps=57600, days=2, mode="natural", life_speed=1,
                        survival={"active_customs": []}, census=[{"people": 2}])
        self.new = dict(self.old, policy="enhanced", traditions=[])

    def render(self, *rows):
        self.path.write_text("".join(json.dumps(r) + "\n" for r in rows), encoding="utf-8")
        return "\n".join(source["report"](list(source["pairs"](self.path))))

    def test_empty_missing_duplicate_and_mismatched_worlds(self):
        for rows in [[], [self.old], [self.old, self.old, self.new],
                     [self.old, dict(self.new, initial_digest="other")],
                     [self.old, dict(self.new, initial_people=[2, 3])],
                     [self.old, dict(self.new, steps=5)]]:
            with self.assertRaises(ValueError):
                self.render(*rows)

    def test_partial_adoption_and_safe_display(self):
        label = source["HEARTH"]
        active = dict(label=label, formed=51000, holders=[1, 2])
        self.new["survival"] = dict(active_customs=[active])
        visit = dict(role="Listened", tick=51000, partner=2, event=12,
                     appraisal={"memory": -0.1}, value=-0.25)
        self.new["traditions"] = [dict(kind="custom_formed", label=label,
            custom=0, origin=12, tick=51000, story="A <story>",
            holders=[dict(id=1, name="<script>", visits=[visit])])]
        page = self.render(self.new, self.old)
        for expected in ["&lt;script&gt;", "&lt;story&gt;", "Day 2 · 18:30", "2 holders",
                         "memory -0.100", "1 of 1", "0 of 1"]:
            self.assertIn(expected, page)
        self.assertNotIn("<script>", page)

    def test_no_events_is_valid(self):
        self.assertIn("No social custom formed", self.render(self.old, self.new))


if __name__ == "__main__":
    unittest.main()
