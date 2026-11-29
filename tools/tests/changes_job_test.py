"""Run the changes-job shell with a synthetic gh CLI; never touch the real repository."""
import re
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "ci.yml"


def changes_shell():
    text = WORKFLOW.read_text()
    block = text.split("\n  changes:\n", 1)[1]
    # The changes job ends where the next top-level job begins.
    block = re.split(r"\n  [a-z][a-z0-9-]*:\n", block, maxsplit=1)[0]
    run = block.split("        run: |\n", 1)[1]
    return textwrap.dedent(run).replace("${{ github.repository }}", "fixture/repo")


class ChangesJob(unittest.TestCase):
    def classify(self, api_json):
        with tempfile.TemporaryDirectory() as temp:
            temp = Path(temp)
            bin_dir = temp / "bin"
            bin_dir.mkdir()
            gh = bin_dir / "gh"
            gh.write_text(
                "#!/bin/sh\n"
                "filter=''\n"
                "prev=''\n"
                "for a in \"$@\"; do\n"
                "  [ \"$prev\" = \"--jq\" ] && filter=\"$a\"\n"
                "  prev=\"$a\"\n"
                "done\n"
                f"printf '%s' {api_json!r} | jq -r \"$filter\"\n"
            )
            gh.chmod(0o755)
            out = temp / "out.txt"
            proc = subprocess.run(
                ["bash", "-e", "-c", changes_shell()],
                env={
                    "PATH": f"{bin_dir}:/usr/bin:/bin",
                    "EVENT": "pull_request",
                    "PR": "1",
                    "GITHUB_OUTPUT": str(out),
                },
                capture_output=True,
                text=True,
            )
            self.assertEqual(proc.returncode, 0, proc.stderr)
            result = dict(
                line.split("=", 1) for line in out.read_text().splitlines() if "=" in line
            )
            return result["code"]

    def test_rename_of_code_into_docs_still_runs_code_jobs(self):
        # Renamed files list only their new path; code renamed into docs/ must not skip rust/digest.
        renamed = '[{"filename":"docs/notes.md","previous_filename":"crates/hf-sim/src/lib.rs","status":"renamed"}]'
        self.assertEqual(self.classify(renamed), "true")

    def test_docs_only_pr_keeps_the_cheap_path(self):
        added = '[{"filename":"docs/BACKLOG.md","previous_filename":null,"status":"added"}]'
        self.assertEqual(self.classify(added), "false")

    def test_code_change_runs_code_jobs(self):
        added = '[{"filename":"crates/hf-sim/src/lib.rs","previous_filename":null,"status":"added"}]'
        self.assertEqual(self.classify(added), "true")


if __name__ == "__main__":
    unittest.main()
