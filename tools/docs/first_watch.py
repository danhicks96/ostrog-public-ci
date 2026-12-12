"""Make a local illustrated walkthrough from Godot's --wizard-shot output."""
import argparse
import base64
import html
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
PAGES = (
    ("Opening", "Choose The Missing Seven to follow three travellers looking for seven companions. The watcher affects the world they enter. Each person decides when to search."),
    ("Arrival region", "Select a location on the atlas. Compare the local terrain on the right with the climate and history settings on the left. A landing place can change as people move."),
    ("Peoples", "These choices affect the peoples who can live in the world. The ten travellers in The Missing Seven are human."),
    ("Travellers", "Choose a name and compare skill, aptitude and work rate. Read Life & ties for experiences that might explain why two equally skilled people act differently."),
    ("Beliefs", "These are starting beliefs. Watch what happens when a traveller meets someone with a different experience."),
    ("Review", "Check the arriving three. Life paths covers family and career progression. Turn on Enhanced decisions separately to try personal projects and voluntary cooperation."),
    ("First watch", "Space pauses time. Open People with P and follow someone. B switches between Quiet and Details. Q shows settlements in this region. M opens the founders’ accounts in The Missing Seven."),
)


def build(folder, seed):
    frames = []
    for page, (title, caption) in enumerate(PAGES, 1):
        suffix = str(page) if page <= 6 else "started"
        path = folder / f"setup_{suffix}.png"
        data = path.read_bytes()
        if not data.startswith(b"\x89PNG\r\n\x1a\n") or not data.endswith(b"IEND\xaeB`\x82"):
            raise ValueError(f"Incomplete image in {path}")
        uri = "data:image/png;base64," + base64.b64encode(data).decode("ascii")
        frames.append(f'<section><h2>{page}. {html.escape(title)}</h2>'
                      f'<p>{html.escape(caption)}</p><a href="{path.name}">'
                      f'<img alt="{html.escape(title)} in the Godot client" src="{uri}"></a></section>')
    return f"""<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Ostrog • First watch</title>
<style>
body{{margin:4vh auto;padding:0 4vw;max-width:1100px;background:#10212a;color:#e4efed;font:17px/1.55 system-ui}}
h1,h2{{color:#ffdb95;line-height:1.2}}p{{max-width:78ch}}section{{margin:3em 0}}
img{{width:100%;border-radius:6px}}@media print{{section{{break-inside:avoid}}}}
</style>
<h1>Ostrog • First watch</h1>
<p>Seed {seed} · Local development build · The screenshots show the default choices.
The generated art is for local review. Keep the guide and images together to open a frame at full size.</p>
{''.join(frames)}</html>"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="a new directory outside the checkout")
    parser.add_argument("--godot", required=True, type=Path, help="Godot 4.6.3 executable")
    parser.add_argument("--seed", type=int, default=7)
    args = parser.parse_args()
    dest = args.output.resolve()
    if dest.is_relative_to(ROOT) or ".png" in str(dest):
        parser.error("choose a path outside the checkout without .png in the directory name")
    if not args.godot.is_file() or not 1 <= args.seed <= 2_147_483_647:
        parser.error("provide an executable file and a positive 32-bit seed")
    dest.mkdir(parents=True, exist_ok=False)
    # The client substitutes the .png suffix for each of six pages and the arrival.
    log = dest / "capture.log"
    with log.open("w", encoding="utf-8") as stream:
        result = subprocess.run([
            str(args.godot.resolve()), "--path", str(ROOT / "godot"),
            "--rendering-method", "gl_compatibility", "--audio-driver", "Dummy",
            "--resolution", "1600x900", "--", f"--seed={args.seed}",
            f"--wizard-shot={dest / 'setup.png'}",
        ], stdout=stream, stderr=subprocess.STDOUT, timeout=300)
    lines = log.read_text(encoding="utf-8", errors="replace")
    if (result.returncode or len(re.findall(r"^WIZARD_SHOT .* err 0 ", lines, re.M)) != len(PAGES)
            or "SCRIPT ERROR" in lines or "missing_assets []" not in lines):
        raise SystemExit(f"Capture failed. Inspect {log}")
    guide = dest / "index.html"
    guide.write_text(build(dest, args.seed), encoding="utf-8")
    print(guide)


if __name__ == "__main__":
    main()
