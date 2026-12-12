# Desktop scripts

[Client map](../README.md) · [Root map](../../README.md#architecture-map)

[main.gd](main.gd) runs the scene, handles input and requests ticks from the native bridge.
[colony_watch.gd](colony_watch.gd) draws the live regional map using the [colony view](../../crates/hf-godot/src/colonies.rs).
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

### Watching a decision

[The opening guide](../../docs/FIRST-WATCH.md) covers the scenario chooser, arrival cards and trades.
[main.gd](main.gd) holds the three disclosed IDs for the fresh crossing and discards them on load.
[Character sheets](character_sheet.gd) share their [portrait](portrait.gd) with the directory. The directory reads the selected page when opened. Neither view writes to a save.
[The interaction test](../../tools/tests/first_watch.gd) checks pointer input and simulation identity.

On the **Review** page of a new game, turn on **Enhanced decisions** to try the experimental policy.
It stays with the save. Existing saves keep their own settings. After arrival click a person, use
**Follow** to stay with them, then **Why?** to expand their goals, setbacks, lessons, promises and
the latest scored alternatives. Live decision traces start on selection. The personal evidence
in [watcher.rs](../../crates/hf-sim/src/view/watcher.rs) comes from the same snapshot as the map.

- **Pin memory** remembers a person for comparison. Select another to see up to five differences
  between their current memories. The locations are remembered positions. A report names its
  first recorded source when known. **Unpin memory** clears the comparison.
- **Moments** takes a snapshot of the person's recent chronicle. Reopen it to refresh. **See**
  links switch to another participant. **why?** links follow only explicit causes. A highlight
  means this event kind did not occur in the preceding 24 visible personal records.
- Equipment and inventory list recorded makers and keepers. Click a tile to inspect its structures,
  ownership and recorded builders. **History** includes the events behind community customs.

The [Godot guards](../../tools/gd_test.gd) exercise both new-game policies and confirm that
inspecting and comparing leave the digest unchanged. Run the underlying Rust tests with
`cargo test --locked -p hf-sim --test autonomy_watcher`.

To exercise the wizard, inspector buttons and save/load on Linux, first install the matching
extension in `godot/bin/linux/` and import assets. From the repository root, run

```sh
XDG_DATA_HOME="$(mktemp -d)" tools/godot --headless --path godot \
  -s "$PWD/tools/tests/autonomy_inspector.gd" -- --stage=demo --seed=7 --steps=0
```

The fixture writes one temporary save and prints `AUTONOMY_INSPECTOR passed` on success.

## Perception overlay

Use **F10** or **Settings → Perception lines** in a live game. **F11** cycles through sight, smell, sound, touch, wildlife, recalled evidence, destination and taste before returning to all channels. Click an individual to isolate their lines and label the endpoints. Clear the selection for a settlement view. **V** hides the overlay in discovery view. Resume briefly after turning tracing on to gather evidence.

The [field guide](../../docs/FIELDWORK.md) describes the samples, limits and tests. The renderer reads the same optional Rust trace as the inspector. World replacement discards contacts and starts a new trace if the toggle remains on.
