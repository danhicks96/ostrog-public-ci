"""Regression: the reference generator must warn (so --check fails) when a mapped
source vanishes, instead of silently emitting a smaller table or a "?" stride."""
from pathlib import Path
import importlib.util
import tempfile
import unittest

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


if __name__ == "__main__":
    unittest.main()
