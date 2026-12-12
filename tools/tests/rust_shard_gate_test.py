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
        self.assertIn("needs: [changes, rust-shards]", job("rust"))
        self.assertIn("SHARDS: ${{ needs.rust-shards.result }}", job("rust"))

    def test_only_a_complete_success_passes_the_verdict(self):
        shell = textwrap.dedent(job("rust").split("        run: |\n", 1)[1])
        for classifier, shards, expected in (
            ("success", "success", 0),
            ("success", "failure", 1),
            ("success", "cancelled", 1),
            ("success", "skipped", 1),
            ("failure", "skipped", 1),
            ("", "", 1),
        ):
            with self.subTest(classifier=classifier, shards=shards):
                proc = subprocess.run(
                    ["bash", "-ec", shell],
                    env={"CLASSIFIER": classifier, "SHARDS": shards},
                    check=False,
                    capture_output=True,
                    text=True,
                )
                self.assertEqual(proc.returncode, expected, proc.stderr)


if __name__ == "__main__":
    unittest.main()
