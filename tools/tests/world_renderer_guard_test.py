"""Guard the renderer's default-off batch path and its staged-plant routes."""

import ast
from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[2]
RUST = (ROOT / "crates/hf-godot/src/world_renderer.rs").read_text()
LIB = (ROOT / "crates/hf-godot/src/lib.rs").read_text()
VIEW = (ROOT / "godot/scripts/world_view.gd").read_text()
ENTITY = (ROOT / "godot/scripts/render/entity_layer.gd").read_text()
RUNTIME = (ROOT / "godot/scripts/render/rust_world_renderer.gd").read_text()
PROJECT = (ROOT / "godot/project.godot").read_text()


def require(text: str, needle: str) -> None:
    assert needle in text, needle


def check_staged_plants() -> None:
    # The generator's NEW_STAGED families have only numbered base sheets.
    # If a family is missing from this route the renderer tries <family>.png.
    module = ast.parse((ROOT / "tools/art/plants.py").read_text())
    staged = next(
        node.value for node in module.body if isinstance(node, ast.Assign)
        and any(isinstance(target, ast.Name) and target.id == "NEW_STAGED" for target in node.targets)
    )
    generated = {ast.literal_eval(entry.elts[0]) for entry in staged.elts}
    table = re.search(r"(?ms)^const STAGED := \[(.*?)\]", ENTITY)
    assert table is not None, "no staged plant route"
    routed = set(re.findall(r'"([a-z_]+)"', table.group(1)))
    assert not generated - routed, f"stage-only plant families not routed: {sorted(generated - routed)}"
    require(ENTITY, 'elif name in STAGED:')
    require(ENTITY, 'tex = _season_tex("plants/%s_%d" % [name, stage])')


def main() -> None:
    check_staged_plants()
    require(RUST, "par_iter()")
    require(RUST, "pub const INSTANCE_STRIDE: usize = 8")
    require(RUST, "pub const STATIC_STRIDE: usize = 8")
    require(RUST, "pub const GROUND_STRIDE: usize = 5")
    require(RUST, "pub fn static_instances")
    require(RUST, "pub fn ground_instances")
    require(RUST, "a.denned")
    require(RUST, "is_unfound")
    require(LIB, "fn render_batches(&self, z: i32) -> PackedFloat32Array")
    require(LIB, "world_renderer::instances")
    require(LIB, "fn render_static_batches(&self, z: i32) -> PackedFloat32Array")
    require(LIB, "fn render_ground_batches(&self, z: i32) -> PackedInt32Array")
    require(VIEW, 'ProjectSettings.get_setting("ostrog/render/world_renderer", false)')
    require(VIEW, 'preload("res://scripts/render/rust_world_renderer.gd")')
    require(ENTITY, "if not v.rust_renderer_enabled:")
    require(RUNTIME, "MultiMeshInstance2D")
    require(RUNTIME, "view.sim.render_batches")
    require(RUNTIME, "view.sim.render_static_batches")
    require(RUNTIME, "view.sim.render_ground_batches")
    require(RUNTIME, "_upload_static")
    require(RUNTIME, "_upload_ground")
    require(RUNTIME, "set_instance_transform_2d")
    require(PROJECT, "[ostrog]")
    require(PROJECT, "render/world_renderer=false")
    print("world renderer guard OK")


if __name__ == "__main__":
    main()
