# Desktop scripts

[Client map](../README.md) · [Root map](../../README.md#architecture-map)

[main.gd](main.gd) runs the scene, handles input and requests ticks from the native bridge.
[setup.gd](setup.gd) handles new-world choices. [history_panel.gd](history_panel.gd) manages the selected
year, group and page of the read-only colony record. [world_view.gd](world_view.gd) reads a Rust
snapshot and coordinates the [renderers](render/). [Audio](audio/) consumes sound and music cues;
[UI helpers](ui/) are client code. [persist.gd](persist.gd) owns preferences and names save slots;
the [Rust save module](../../crates/hf-sim/src/save/README.md) owns the package format.

The feed log lives in the desktop session. [main.gd](main.gd) keeps the last 400 folded
lines that reached the feed and discards them when the world is replaced. [rules.gd](rules.gd)
owns the category and text filters. The log does not write to saves or read the chronicle.
[The Godot guards](../../tools/gd_test.gd) cover retention, filters and link formatting.

When a release-enabled launcher starts the exported game, Settings can check the signed release
feed without pausing play. A long session also checks every 30 minutes. The
[native adapter](../../crates/hf-godot/src/release_check.rs) reads the launcher's public trust settings
and polls a manifest-only worker. It never writes saves, downloads a package, or installs an update.
Direct starts without launcher settings and unattended review runs do not check.

A screen regression needs a client check at a known camera and simulation tick.
A simulation digest alone does not prove what the renderer, feed, or inspector displayed.
