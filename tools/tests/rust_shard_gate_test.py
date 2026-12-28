"""Check the workflow's Rust verdict without making a GitHub API call."""

from pathlib import Path
import re
import subprocess
import textwrap
import unittest


WORKFLOW = Path(__file__).resolve().parents[2] / ".github/workflows/ci.yml"


def job(name):
    text = WORKFLOW.read_text(encoding="utf-8")
    body = text.split(f"\n  {name}:\n", 1)[1]
    return re.split(r"\n  [a-z][a-z0-9-]*:\n", body, maxsplit=1)[0]


class RustShardGate(unittest.TestCase):
    def test_selects_all_slices_of_one_suite(self):
        shard = job("rust-shards")
        self.assertIn("shard: [1, 2, 3]", shard)
        self.assertIn("fail-fast: false", shard)
        self.assertIn('nextest run --workspace --profile default --test-threads 2 --partition "slice:$NEXTEST_SLICE/3"', shard)
        self.assertIn("Generate required ephemeral test PNGs", shard)
        self.assertIn("needs: [changes, docs-flags, rust-shards]", job("rust"))
        self.assertIn("SHARDS: ${{ needs.rust-shards.result }}", job("rust"))
        self.assertIn("REFERENCE: ${{ needs.docs-flags.result }}", job("rust"))

    def test_only_a_complete_success_passes_the_verdict(self):
        shell = textwrap.dedent(job("rust").split("        run: |\n", 1)[1])
        for classifier, reference, shards, expected in (
            ("success", "success", "success", 0),
            ("success", "success", "failure", 1),
            ("success", "success", "cancelled", 1),
            ("success", "success", "skipped", 1),
            ("failure", "success", "skipped", 1),
            ("success", "failure", "success", 1),
            ("success", "cancelled", "success", 1),
            ("", "", "", 1),
        ):
            with self.subTest(classifier=classifier, reference=reference, shards=shards):
                proc = subprocess.run(
                    ["bash", "-ec", shell],
                    env={"CLASSIFIER": classifier, "REFERENCE": reference, "SHARDS": shards},
                    check=False,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(proc.returncode, expected, proc.stderr)


if __name__ == "__main__":
    unittest.main()
