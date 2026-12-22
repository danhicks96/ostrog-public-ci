"""#1858. Run from the repository root. Uses temporary build and output directories."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path.cwd()
ENV = os.environ.copy()
ENV.pop("CARGO_TARGET_DIR", None)
ENV.update(SEEDS="1 2", HF_SIM_THREADS="1", RAYON_NUM_THREADS="1")


def run(wt, *args):
    return subprocess.run(args, cwd=wt, text=True, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, env=ENV, check=False)


def build(wt):
    subprocess.run(["cargo", "build", "--release", "--locked", "-p", "hf-cli"],
                   cwd=wt, env=ENV, check=True)
    return wt / "target/release/ostrog"


def child(wt, exe, seed):
    result = run(wt, exe, "soak", "--opening", "--seed", str(seed), "--days", "1")
    for line in result.stdout.splitlines():
        if line.startswith(("SOAK seed", "SOAK PASS", "SOAK FAIL")):
            print(line)
    print("child", seed, "exit", result.returncode, flush=True)
    assert "day,tick," in result.stdout and "SOAK seed" in result.stdout, result.stdout
    return result


with tempfile.TemporaryDirectory(prefix="soak-report-") as d:
    scratch = Path(d)
    wt = scratch / "tree"
    # Copy only tracked build inputs. No changes to the checkout or its binaries.
    files = subprocess.check_output(
        ["git", "ls-files", "-z", "--", "Cargo.toml", "Cargo.lock", ".cargo/config.toml",
         "rust-toolchain.toml", "data", "crates", "tools/soak/run4.sh", "godot/scripts/setup.gd"]
    ).decode().split("\0")
    for item in filter(None, files):
        path = wt / item
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / item, path)
    exe = build(wt)
    normal = child(wt, exe, 2)
    assert normal.returncode == 0 and "SOAK PASS" in normal.stdout, normal.stdout

    # Substitute a single aggregate in the temporary CLI just before reporting.
    # The world, saved state, actual comparisons, messages and exit path are untouched.
    path = wt / "crates/hf-cli/src/main.rs"
    source = path.read_text()
    anchor = "    let starving_pct_overall = if person_hours > 0 {"
    assert source.count(anchor) == 1
    line = "    let stall_pct_overall = if seed == 2 { 1.0 } else { stall_pct_overall };\n"
    path.write_text(source.replace(anchor, line + anchor))
    exe = build(wt)
    control = child(wt, exe, 1)
    bad = child(wt, exe, 2)
    assert control.returncode == 0 and "SOAK PASS" in control.stdout
    assert "stalled person-hours 1.00%" in bad.stdout and "SOAK FAIL" in bad.stdout

    out = scratch / "batch"
    batch = run(wt, "bash", "tools/soak/run4.sh", wt, "2", out, "--save-days", "1")
    print(batch.stdout, "mixed exit", batch.returncode, flush=True)
    for seed, verdict in [(1, "PASS"), (2, "FAIL")]:
        assert "SOAK " + verdict in (out / f"s{seed}.txt").read_text()
        assert len((out / f"s{seed}.csv").read_text().splitlines()) == 3
        assert len(list(out.glob(f"ring_s{seed}.*.hfsave"))) == 2
    assert "RESUME seed 1: same" in batch.stdout
    if not batch.returncode:
        assert "RESUME seed 2: same" in batch.stdout
    assert bad.returncode != 0 and batch.returncode != 0, (
        f"SOAK FAIL must propagate: child={bad.returncode}, mixed={batch.returncode}"
    )
