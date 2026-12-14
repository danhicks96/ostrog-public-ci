# The wood run

A staged art and motion test on Ostrog terrain. No scenario, player save,
simulation job, shipped character art or release manifest is changed. The
people and animals here are original articulated studies drawn in Godot.
The fixed cast and material swatches are local to this tool. The player
client and exports never load this fixture.

## Run it

Use the normal source build with the matching native bridge, client assets
and Godot 4.6.3. From the repository root on Linux run

```sh
godot4 --path godot --resolution 1600x900 --script "$PWD/tools/art/hearth/study.gd"
godot4 --headless --path godot --script "$PWD/tools/art/hearth/check.gd"
```

From Windows PowerShell use

```powershell
godot4 --path godot --resolution 1600x900 --script (Resolve-Path tools/art/hearth/study.gd).Path
```

Space pauses. Right toggles winter kit and dusk. Left toggles the black
silhouette test. Up switches the camera between watch and arrival zoom.
Down switches surface texture on and off. Esc exits. The motion loops after
12 seconds. Optional arguments after `--` are `winter`, `mask`, `close` and `flat`.

## Recording

Seed 4127, surface z 2 on the tested bridge, camera centered on tile (90,55).
The same window always shows 50 by 28.125 tiles at 1× or 25 by 14.0625 at
2×. The watch camera uses 32 world pixels per tile. The normal arrival
camera doubles that. The sun uses the client grade at 15.5 or 19.18 hours.
The winter outfit and pale clearing are staged. This is not a seasonal
simulation. The game supplies terrain and the light pass. The clearing,
hearth, six independent routes, timber, wildlife and actions are fixture
inputs. All routes are replayed at identical times with no labels or UI.

Set HEARTH_OUT to a new, empty directory to write 288 PNG frames at 24 fps.
`sample` writes seven checkpoints. `compare` writes the same 6.25 s pose
with material maps disabled and enabled. `raw` outputs RGB24 instead of
individual PNGs. Capture freezes the underlying scenery on the locked
camera. The posed figures, fire, embers and lighting continue to animate.
The review videos use a 3200 × 1800 render downsampled to 1600 × 900 to
smooth edges without cropping or increasing camera zoom. Offline capture
does not measure live frame rate.

## Check the silhouettes

The local CI script runs the headless motion check when Godot is present.
For the additional visual check, use a graphical session with the normal
client and the dependencies in [requirements-ci-art.txt](../../requirements-ci-art.txt).
From the repository root on Linux, run

```sh
study="$PWD/tools/art/hearth"
out="$(mktemp -d)"
mkdir "$out/plain" "$out/winter"
HEARTH_TRACE="$out/tail.csv" tools/godot --headless --path godot -s "$study/check.gd"
HEARTH_OUT="$out/plain" tools/godot --path godot --resolution 1600x900 -s "$study/study.gd" -- mask
HEARTH_OUT="$out/winter" tools/godot --path godot --resolution 1600x900 -s "$study/study.gd" -- mask winter
python3 "$study/check_masks.py" "$out/tail.csv" "$out/plain" "$out/winter"
```

Expect nine separate silhouettes through frames 66–156 in each take and
a continuous path between the Below hip and tail tip in all 288 frames.
A failure names the frame. Inspect it with the matching camera, trace
and outfit before changing the rig. Keep that evidence locally. Shape
separation alone cannot measure individual recognition.

## Read the motion before the key

Can you identify each body before pickup? Track one of the two Humans from
lifting to sitting. Pause during the turn and change the outfit. Can you
find them again without using position? Watch the arms during lowering and
look for missing contact, sliding, flickering surface detail or a hidden limb.

<details><summary>Placement and cues</summary>

| Subject | Contour | Moving cue |
| --- | --- | --- |
| Upper left, Holm | Tall trunk, deep shoulders and heavy jaw | Long planted steps with lateral weight transfer |
| Upper right, Human | Broader waist, dark curls and beard | Mid-length alternating footfalls and shoulder turn |
| Middle left, Human | High bun, braid and narrower waist | Same gait, swinging braid |
| Middle right, Tharn | Two separated shoulder and elbow levels | End braces above the log, lower palms underneath |
| Lower left, Below | Tapered tail with no legs | Spine follows a curved track, then gathers into a coil |
| Lower right, Grisk | Small rib cage, high cranium and short shins | Short frequent contacts for the same ground covered |
| Animal lane, boar | Low wedge, tusk and bristles | Rapid short steps and dipping muzzle |
| Animal lane, bear | High withers, round ears and heavy paws | Rolling shoulders and delayed rear contact |
| Animal lane, wolf | Narrow chest, pointed ears, long brush | Diagonal trot with tail counterbalance |

</details>

## Limits

The rig uses projected art proportions from selected adult exemplars within
the species ranges. The Below measurement refers to length, not standing
height. Body plans supply anatomy and gait. IDs index appearance variants
in this fixed cast. No occupation, belief or social trait drives the poses.
The illustrated heads, joint seams, patterns and poses are prototypes.
This single facing study does not prove crowd readability, all bearings,
performance, or recognition by a human observer. The pack, coat, wood and
sit are staged rather than reads from live inventory. Additional families
and production integration await review.

Source follows the [project licence](../../../LICENSE). The material
swatches are generated in memory. See [asset credits and licence scope](../../../LICENSE-ASSETS)
and the [provenance manifest](../provenance.toml) for terrain and existing
art. Keep local captures out of source control and release packages.
