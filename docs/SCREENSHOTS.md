# First watch in pictures

You can make a seven-frame illustrated guide with the installed client. Each frame comes
from the running game. The guide includes the six setup pages and the first view of the
crossing. It uses the default choices for the specified seed. Open
[First watch](FIRST-WATCH.md) for controls and experiments once the people arrive.

## Make the guide

Start in the repository root after [building and importing the client](REFERENCE.md#build-from-source).
Use a graphical session and a new output folder outside the checkout. The script leaves
older captures alone. It needs Python 3.11 or newer and Godot 4.6.3.

On Linux with the local engine installed in `.tools`, run

```sh
python3 tools/docs/first_watch.py ../ostrog-shots --godot .tools/godot4 --seed 7
```

In PowerShell, point the command at your Godot console executable. For example, with
the engine installed in `.tools`, run

```powershell
py -3 tools/docs/first_watch.py ..\ostrog-shots --godot .tools\godot4.exe --seed 7
```

Open `index.html` in the output folder. Click a frame for the original PNG. The page
also embeds the pictures for offline reading. Keep these development captures local.
The [asset review](ASSETS.md) is still open and the [source-only check](../tools/check_source_only.py)
rejects committed media.

If it fails, inspect `capture.log` in the new directory. Verify the extension matches the
checkout, the assets were generated and imported, and the display supports OpenGL.
A headless editor can import assets but cannot capture the viewport. On a Linux build
host use a running Xvfb display. Choose another output directory when retrying.

## What to look for

| Frame | Check |
|---|---|
| 1 · Opening | The scenario and three watcher choices are visible. |
| 2 · Arrival region | Check the highlighted atlas cell against the local terrain preview. |
| 3 · Peoples | Compare the available peoples with the travelling party on the next page. |
| 4 · Travellers | Read one person's skill, aptitude and work rate across the same row. |
| 5 · Beliefs | Look for the beliefs the three share at the crossing. |
| 6 · Review | Check the three names, seed, Life paths and Enhanced decisions separately. |
| 7 · First watch | Find the three travellers and the controls at the bottom of Quiet view. |

For a gameplay comparison, record the commit, seed, scenario, settings, tick, level and zoom.
Capture Quiet and Details at the same instant with **Space** and **B**. Use **I** to
hide controls. Open **Q** on a multi-settlement save and check that selecting a marker
moves the camera to that community. Label staged scenes so they are never mistaken for
evidence of an autonomous split. See the [capture flags](REFERENCE.md#client-command-line-flags)
for reproducible world views.
