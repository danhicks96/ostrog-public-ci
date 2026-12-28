"""Regression: the reference generator must warn (so --check fails) when a mapped
source vanishes, instead of silently emitting a smaller table or a "?" stride."""
from pathlib import Path
import importlib.util
import tempfile
import unittest
from unittest import mock

GENERATOR = Path(__file__).resolve().parents[1] / "docs" / "readme_tables.py"


def load_generator():
    spec = importlib.util.spec_from_file_location("readme_tables_guard_target", GENERATOR)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class VanishedSourceTest(unittest.TestCase):
    def setUp(self):
        self._temp = tempfile.TemporaryDirectory()
        self.root = Path(self._temp.name)
        self.rt = load_generator()
        self.rt.ROOT = str(self.root)
        self.rt.WARNINGS.clear()
        self.addCleanup(self._temp.cleanup)
        self.addCleanup(self.rt.WARNINGS.clear)

    def write(self, rel, text):
        p = self.root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
        return p

    def test_missing_client_script_warns(self):
        self.write("godot/scripts/main.gd", 'func _ready():\n    label.text = "A watched world"\n')
        self.rt.strings_client()
        self.assertTrue(
            any("client string source missing: godot/scripts/setup.gd" in w for w in self.rt.WARNINGS),
            f"warnings were: {self.rt.WARNINGS}",
        )

    def test_stays_show_both_the_short_name_and_the_inspect_text(self):
        path = self.write("activity.rs", """
            fn name() { match a { Activity::Idle => "idle", Activity::Staying { why, .. } => why.words().0 } }
            fn describe() { match a { Activity::Idle => "standing about", Activity::Staying { why, .. } => why.words().1 } }
            fn words() { match why { Self::Warming => ("warming", "warming by the fire"), Self::Dazed => ("dazed", "dazed") } }
        """)
        text = self.rt.activity_strings(self.rt.RustFile(str(path)))
        self.assertIn("| Idle | standing about |", text)
        self.assertIn("| Warming | warming | warming by the fire |", text)
        self.assertIn("| Dazed | dazed | dazed |", text)

    def test_missing_agent_stride_const_warns(self):
        self.write(
            "crates/hf-godot/src/lib.rs",
            "pub fn agents() {\n    for v in [a.id.0 as i32, a.pos.x] {\n        println!(\"{v}\");\n    }\n}\n",
        )
        self.write("godot/scripts/world_view.gd", "# the stride const moved or renamed\nconst ROW_STRIDE := 7\n")
        self.rt.bridge()
        self.assertTrue(
            any("AGENT_STRIDE const not found" in w for w in self.rt.WARNINGS),
            f"warnings were: {self.rt.WARNINGS}",
        )


class ReferencePolicyTest(unittest.TestCase):
    def setUp(self):
        self.rt = load_generator()
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.reference = Path(self.temp.name) / "REFERENCE.md"
        self.rt.README = str(self.reference)
        self.names = ("strings-sim", "strings-client", "assets", "bridge", "pipeline")
        self.initial = "hand written\n" + "".join(
            f"<!-- BEGIN GENERATED: {name} -->\nold\n<!-- END GENERATED: {name} -->\n"
            for name in self.names
        )
        self.reference.write_text(self.initial)

    def run_policy(self, args, event="pull_request", head="fix/example", warn=False, maps_ok=True):
        with mock.patch.dict(self.rt.os.environ, {"GITHUB_EVENT_NAME": event, "GITHUB_HEAD_REF": head}), \
             mock.patch.object(self.rt.sys, "argv", ["readme_tables.py", *args]), \
             mock.patch.object(self.rt, "update_save_map", return_value=maps_ok) as maps, \
             mock.patch.object(self.rt, "strings_sim", return_value="new sim"), \
             mock.patch.object(self.rt, "strings_client", return_value="new client"), \
             mock.patch.object(self.rt, "assets", return_value="new assets"), \
             mock.patch.object(self.rt, "bridge", return_value="new bridge"), \
             mock.patch.object(self.rt, "pipeline", return_value="new pipeline"):
            self.rt.WARNINGS[:] = ["missing source"] if warn else []
            self.rt.main()
            maps.assert_called_once_with(True)

    def test_ordinary_pr_permits_only_generated_drift(self):
        self.run_policy(["--ci"])
        self.assertEqual(self.reference.read_text(), self.initial)
        self.run_policy(["--validate-reference"])
        self.assertEqual(self.reference.read_text(), self.initial)

    def test_train_main_and_explicit_strict_reject_stale_text(self):
        for args, event, head in (
                (["--ci"], "pull_request", "chore/train-75"),
                (["--ci"], "push", ""),
                (["--ci"], "schedule", ""),
                (["--check"], "pull_request", "fix/example")):
            with self.subTest(event=event, head=head, args=args), self.assertRaises(SystemExit):
                self.run_policy(args, event, head)
            self.assertEqual(self.reference.read_text(), self.initial)

    def test_real_warning_rejects_both_modes_and_never_writes(self):
        for head in ("fix/example", "chore/train-75"):
            with self.subTest(head=head), self.assertRaises(SystemExit):
                self.run_policy(["--ci"], head=head, warn=True)
            self.assertEqual(self.reference.read_text(), self.initial)

    def test_save_map_strict_even_on_ordinary_pr(self):
        with self.assertRaises(SystemExit):
            self.run_policy(["--ci"], maps_ok=False)
        self.assertEqual(self.reference.read_text(), self.initial)

    def test_ci_reference_gate_is_unconditional_and_not_in_rust_shard(self):
        workflow = (Path(__file__).resolve().parents[2] / ".github/workflows/ci.yml").read_text()
        docs = workflow.split("\n  docs-flags:\n", 1)[1].split("\n  export-structure:\n", 1)[0]
        self.assertNotIn("\n    if:", docs)
        self.assertIn("readme_tables.py --check-maps", docs)
        self.assertIn("readme_tables.py --ci", docs)
        self.assertIn("tools/ci_source_assets.py", docs)
        rust = workflow.split("\n  rust-shards:\n", 1)[1].split("\n  rust:\n", 1)[0]
        self.assertNotIn("README tables", rust)


if __name__ == "__main__":
    unittest.main()
