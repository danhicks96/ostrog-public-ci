"""Check comparison failures without simulating three days in each unit test."""
import contextlib
import importlib.util
import io
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("opening", Path(__file__).resolve().parents[1] / "measure_opening.py")
opening = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(opening)


class OpeningReport(unittest.TestCase):
    def collect(self, change=None, before=None):
        def fake(cmd, **kwargs):
            observed = "--alive" in cmd
            seed = int(cmd[cmd.index("--seed") + 1])
            policy = cmd[cmd.index("--policy") + 1]
            row = dict(seed=seed, policy=policy, days=3, setup={}, policy_version=1,
                       threads=1, window_days=3,
                       digest="a" * 64, chronicle_rows=300,
                       pace=dict(first_find_tick=None, first_pair_tick=None, first_break_tick=None,
                                 first_visible_break_tick=None, finder_pair_share=None,
                                 finds_6h=0, finds_24h=0, pairs_24h=0, missing_72h=7,
                                 breaks_24h=0, founder_breaks_24h=0, pairs=0, finder_pairs=0,
                                 return_60h=dict(accounted_for=0, founders=[
                                     dict(id=i, known=0) for i in range(3)]),
                                 unattributed_reunions=0) if observed else None)
            if seed == 6 and policy == "enhanced" and change:
                change(row, observed)
            return subprocess.CompletedProcess(cmd, 0, stderr="ALIVE example 1\r\nOPENING " + json.dumps(row))

        with tempfile.TemporaryDirectory() as root:
            argv = ["measure_opening.py", "example"]
            if before is not None:
                path = Path(root) / "previous.jsonl"
                path.write_text(before, encoding="utf-8")
                argv.extend(["--compare", str(path)])
            out = io.StringIO()
            with patch.object(opening.sys, "argv", argv), patch.object(opening.subprocess, "run", fake), contextlib.redirect_stdout(out):
                result = opening.main()
        return result, out.getvalue()

    def test_unchanged_then_changed_both_arms(self):
        code, ref = self.collect()
        self.assertEqual(code, 0)
        self.assertEqual(len(ref.splitlines()), 16)
        self.assertEqual(self.collect(before=ref)[0], 0)
        code, lines = self.collect(lambda row, _: row.update(digest="b" * 64), ref)
        self.assertEqual(code, 1)
        changed = [v for v in map(json.loads, lines.splitlines()) if v["changed_since_reference"]]
        self.assertEqual([v["changed_since_reference"] for v in changed], [["digest"]])

    def test_watcher_changes_world_or_rows(self):
        for field, value in [("digest", "b" * 64), ("chronicle_rows", 301)]:
            def change(row, observed):
                if observed:
                    row[field] = value

            code, lines = self.collect(change)
            self.assertEqual(code, 1)
            self.assertEqual([v["differences"] for v in map(json.loads, lines.splitlines()) if v["differences"]], [[field]])

    def test_missing_and_duplicate_references(self):
        _, ref = self.collect()
        for bad in [ref.splitlines()[0], ref + ref]:
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                self.collect(before=bad)

    def test_wrong_run_and_invalid_reference(self):
        with self.assertRaisesRegex(RuntimeError, "wrong opening configuration"):
            self.collect(lambda row, _: row.update(seed=5))
        _, ref = self.collect()
        for field, value in [("control_digest", "b" * 64), ("control_chronicle_rows", 10),
                             ("pace", {"unattributed_reunions": 1})]:
            rows = list(map(json.loads, ref.splitlines()))
            rows[0][field] = value
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                self.collect(before="\n".join(map(json.dumps, rows)))

    def test_incomplete_observation_or_reference(self):
        for field in ("finds_6h", "finds_24h", "pairs_24h", "return_60h", "missing_72h"):
            def change(row, observed):
                if observed:
                    row["pace"][field] = None
            with self.subTest(field=field), self.assertRaisesRegex(RuntimeError, "incomplete"):
                self.collect(change)
        _, ref = self.collect()
        rows = list(map(json.loads, ref.splitlines()))
        del rows[0]["pace"]["return_60h"]["founders"][1]["known"]
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            self.collect(before="\n".join(map(json.dumps, rows)))

    def test_inconsistent_times_counts_and_shares(self):
        _, ref = self.collect()
        pace = json.loads(ref.splitlines()[0])["pace"]
        for fields in (dict(first_break_tick=-1), dict(first_pair_tick="1"),
                       dict(first_visible_break_tick=10), dict(first_break_tick=86401),
                       dict(missing_72h=6), dict(pairs=1), dict(breaks_24h=1),
                       dict(founder_breaks_24h=1), dict(finder_pair_share="all"),
                       dict(pairs=1, first_pair_tick=84000, finder_pair_share=1.0)):
            with self.subTest(fields=fields):
                self.assertFalse(opening.complete(dict(pace, **fields)))
        self.assertTrue(opening.complete(dict(pace, pairs=1, first_pair_tick=86400,
                                              finder_pair_share=0.0, first_break_tick=0,
                                              breaks_24h=1, founder_breaks_24h=1)))

    def test_unattributed_reunion_fails_even_if_hashes_match(self):
        def change(row, observed):
            if observed:
                row["pace"]["unattributed_reunions"] = 1
        self.assertEqual(self.collect(change)[0], 1)


if __name__ == "__main__":
    unittest.main()
