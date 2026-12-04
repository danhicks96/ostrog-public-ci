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
