"""Exercise the actual PR classifier without an API call."""
from pathlib import Path
import subprocess
import textwrap
import unittest


class Changes(unittest.TestCase):
    def test_docs_routes(self):
        workflow = Path(__file__).resolve().parents[2] / ".github/workflows/ci.yml"
        jobs = workflow.read_text().split("  changes:\n", 1)[1].split("\n  docs-flags:", 1)[0]
        body = textwrap.dedent(jobs.split("        run: |\n", 1)[1])
        classifier = body[body.index("if printf"):]
        for files, expected in (
            ("docs/REFERENCE.md", "true"),
            ("crates/hf-sim/src/save/README.md", "true"),
            ("docs/VISION.md\nREADME.md", "false"),
            ("docs/VISION.md\ncrates/hf-sim/src/lib.rs", "true"),
        ):
            with self.subTest(files=files):
                result = subprocess.run(
                    ["bash", "-ec", classifier, "classifier"],
                    env={"files": files, "GITHUB_OUTPUT": "/dev/stdout", "PATH": "/usr/bin:/bin"},
                    check=True, capture_output=True, text=True,
                )
                self.assertEqual(result.stdout.strip(), f"code={expected}")


if __name__ == "__main__":
    unittest.main()
