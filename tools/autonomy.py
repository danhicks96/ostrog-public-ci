#!/usr/bin/env python3
"""Run matched autonomy experiments and print one JSON record per pair.

Build with cargo build --locked --release -p hf-sim --example autonomy.
See docs/AUTONOMY-EXPERIMENTS.md for the population and timing conventions.
"""

import argparse
from hashlib import file_digest
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys

DAY = 28_800
YEAR = 20 * DAY
WEIGHTS = {
    "unsecured": [0.10, 0.20, 0.35],
    "repair": [0.30, 0.35, 0.45],
    "sweeping": [0.30, 0.35],
    "study": [0.35, 0.50],
    "wander": [0.30, 0.45],
    "loiter": [0.15, 0.25],
    "work_priority": [0.08, 0.16],
    "familiar": [1.25, 1.40],
    "unfamiliar": [0.90, 1.0],
    "hearsay": [0.45, 0.75],
    "distance_scale": [25, 60],
    "kinship": [0.2, 0.6],
}
TOGGLES = (
    "multiple_targets", "soft_gates", "ambitions", "intentions", "anticipation",
    "learning", "senses", "cooperation", "projects", "exploration", "culture", "personality",
)


def cases(args):
    if args.matrix == "custom":
        for seed in args.seeds or [7]:
            yield "custom", seed, args.ticks or 2400, args.map, (
                0 if args.map == "opening" else args.agents or 12
            )
        return
    for name, ticks, count in [("short", 10 * DAY, 30), ("settlement", YEAR, 30),
                               ("long", 10 * YEAR, 10)]:
        if args.matrix in (name, "all"):
            for seed in args.seeds or range(1, count + 1):
                yield name, seed, ticks, "opening", 0
    if args.matrix in ("stress", "all"):
        for agents in (100, 250, 500):
            for seed in args.seeds or [7]:
                yield "stress", seed, args.ticks or DAY, "default", agents


def variants(args):
    if args.sweep == "weights":
        for name, values in WEIGHTS.items():
            for v in values:
                yield "baseline", "baseline", {name: v}
    elif args.sweep == "toggles":
        for name in TOGGLES:
            yield "enhanced", "enhanced", {name: False}
    else:
        yield args.control, args.policy, args.overrides


def execute(args, case, policy, overrides):
    _, seed, ticks, size, count = case
    env = os.environ.copy()
    env["HF_SIM_THREADS"] = str(args.threads)
    if args.timing_only:
        env["OSTROG_TIMING_ONLY"] = "1"
    else:
        env.pop("OSTROG_TIMING_ONLY", None)
    result = subprocess.run(
        [args.bin, str(seed), str(ticks), size, str(count), policy, json.dumps(overrides)],
        env=env, stdout=subprocess.PIPE, check=True, text=True,
    )
    data = json.loads(result.stdout)
    if (data["seed"], data["ticks"], data["map"], data["agents"], data["threads"],
            data["base"]) != (seed, ticks, size, count, args.threads, policy):
        raise RuntimeError("Unexpected simulation settings")
    return data


def paired(args, case, variant, reverse):
    left, right, overrides = variant
    if reverse:
        b = execute(args, case, right, overrides)
        a = execute(args, case, left, {})
    else:
        a = execute(args, case, left, {})
        b = execute(args, case, right, overrides)
    if a["initial_digest"] != b["initial_digest"]:
        raise RuntimeError("The starting worlds differ")
    timing = {
        field: 100 * (b[field] / a[field] - 1)
        for field in ("p50_ns", "p95_ns", "ns_per_tick")
    }
    return {
        "matrix": case[0], "first": "variant" if reverse else "control",
        "overrides": overrides, "control": a, "variant": b, "change_percent": timing,
    }


def parse_args():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", type=Path, default=Path("target/release/examples/autonomy"))
    parser.add_argument("--matrix", choices=("custom", "short", "settlement", "long",
                                            "stress", "all"), default="custom")
    parser.add_argument("--seeds", type=lambda s: [int(x) for x in s.split(",")],
                        help="Comma-separated seed list, overriding the preset")
    parser.add_argument("--ticks", type=int, help="Ticks for a custom or stress case")
    parser.add_argument("--map", choices=("small", "default", "opening"))
    parser.add_argument("--agents", type=int, help="Starting party on small or default map")
    parser.add_argument("--policy", choices=("baseline", "previous", "v3", "v4", "enhanced"))
    parser.add_argument("--control", choices=("baseline", "previous", "v3", "v4", "enhanced"))
    parser.add_argument("--overrides", type=json.loads, help="JSON object applied to variant")
    parser.add_argument("--sweep", choices=("weights", "toggles"))
    parser.add_argument("--threads", type=int, default=1)
    parser.add_argument("--repeat", type=int, default=1)
    parser.add_argument("--timing-only", action="store_true", help="Disable optional diagnostics")
    args = parser.parse_args()
    if args.matrix != "custom" and (args.map or args.agents is not None):
        parser.error("Only custom cases take --map or --agents")
    if args.map == "opening" and args.agents is not None:
        parser.error("The opening has its own population")
    if args.matrix not in ("custom", "stress") and args.ticks is not None:
        parser.error("Only custom or stress cases take --ticks")
    if args.sweep and (args.control or args.policy or args.overrides is not None):
        parser.error("Sweeps set their own policies and overrides")
    if args.overrides is not None and not isinstance(args.overrides, dict):
        parser.error("--overrides must be a JSON object")
    if args.seeds and any(x < 0 or x >= 2**64 for x in args.seeds):
        parser.error("Seeds must fit in an unsigned 64-bit integer")
    if any(x is not None and x < 1 for x in (args.ticks, args.threads, args.repeat, args.agents)):
        parser.error("Ticks, threads, repeat and party size must be positive")
    if args.agents and args.agents > 500:
        parser.error("Maximum test party is 500")
    args.map = args.map or "small"
    args.control = args.control or "baseline"
    args.policy = args.policy or "enhanced"
    args.overrides = args.overrides or {}
    if not args.bin.is_file():
        parser.error(f"Build the autonomy example first. Missing {args.bin}")
    args.bin = args.bin.resolve()
    return args


def main():
    args = parse_args()
    def revision():
        meta = args.bin.stat()
        return (meta.st_dev, meta.st_ino, meta.st_size, meta.st_mtime_ns)

    at_start = revision()
    with args.bin.open("rb") as binary:
        checksum = file_digest(binary, "sha256").hexdigest()
    for index, case in enumerate(cases(args)):
        for variant in variants(args):
            changes = []
            for run in range(args.repeat):
                row = paired(args, case, variant, (index + run) % 2 == 1)
                if revision() != at_start:
                    raise RuntimeError("The simulation binary changed during this experiment")
                row.update(repeat=run + 1, binary_sha256=checksum)
                print(json.dumps(row, separators=(",", ":")), flush=True)
                changes.append(row["change_percent"])
            medians = {k: round(statistics.median(c[k] for c in changes), 2)
                       for k in changes[0]}
            print(case, variant, "median paired change (%)", medians, file=sys.stderr)


if __name__ == "__main__":
    main()
