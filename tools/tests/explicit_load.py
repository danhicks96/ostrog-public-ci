"""Run the headless client against temporary save slots after building and importing it.

Run with Python 3. Pass --godot PATH to select the Godot executable.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[2]


def contents(slot):
    return {
        p.relative_to(slot): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in slot.rglob("*")
        if p.is_file()
    }


def run(root, executable):
    def launch(name, destination, *options):
        home = root / name
        home.mkdir()
        env = os.environ.copy()
        for variable in (
            "HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA", "XDG_DATA_HOME",
            "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "TMPDIR", "TMP", "TEMP",
        ):
            folder = home / variable
            folder.mkdir()
            env[variable] = str(folder)
        result = subprocess.run(
            [executable, "--headless", "--path", "godot", "--", "--steps=0",
             f"--save-at-end={destination}", *options],
            cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            text=True, encoding="utf-8", errors="replace", timeout=240,
        )
        print(name, result.returncode, result.stdout, flush=True)
        if "SCRIPT ERROR" in result.stdout or "Parse Error" in result.stdout:
            raise AssertionError("client script failed")
        return result

    def saved(slot, result):
        if result.returncode or f"SAVE {slot} -> true" not in result.stdout:
            raise AssertionError("expected a completed save")
        manifest = json.loads((slot / "manifest.json").read_text(encoding="utf-8"))
        hashes = contents(slot)
        if (hashes[Path("world.bin")] != manifest["world_sha256"]
                or hashes[Path("chronicle.sqlite")] != manifest["chronicle_sha256"]):
            raise AssertionError("invalid output")
        return manifest["seed"], manifest["tick"]

    original = root / "original.hfsave"
    identity = saved(original, launch("make", original, "--seed=41", "--fresh"))
    if identity[0] != 41:
        raise AssertionError("wrong initial world")
    initial = contents(original)

    def damaged(name):
        slot = root / f"{name}.hfsave"
        shutil.copytree(original, slot)
        (slot / "manifest.json").write_text("{", encoding="utf-8")
        return slot

    recover = damaged("recovery")
    backup = Path(str(recover) + ".old")
    shutil.copytree(original, backup)
    for label, slot in [("valid", original), ("backup", recover)]:
        dest = root / f"{label}-result.hfsave"
        result = launch(label, dest, "--seed=42", f"--load={slot}")
        if f"LOAD {slot} -> ok" not in result.stdout or saved(dest, result) != identity:
            raise AssertionError(f"{label} changed worlds")

    failures = []
    for label, slot in [
        ("blank", None), ("missing", root / "missing.hfsave"),
        ("corrupt", damaged("separate")), ("same", damaged("both")),
    ]:
        dest = slot if label == "same" else root / f"{label}-result.hfsave"
        before = contents(dest)
        arg = str(slot) if slot is not None else ""
        result = launch(label, dest, "--seed=42", f"--load={arg}")
        if (result.returncode != 1 or f"LOAD {arg} -> " not in result.stdout
                or "SAVE " in result.stdout or contents(dest) != before
                or (dest != slot and dest.exists())):
            failures.append(label)
    if contents(original) != initial or contents(backup) != initial:
        raise AssertionError("changed a valid input")
    if failures:
        raise AssertionError(f"failed load produced a replacement or did not refuse: {failures}")
    print("Explicit load checks passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--godot", default=str(ROOT / "tools" / "godot"))
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as work:
        run(Path(work), args.godot)
