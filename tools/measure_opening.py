#!/usr/bin/env python3
"""Compare the actual soak observer with an unobserved control on the same binary."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import subprocess
import sys


def complete(pace):
    """A three-day sample requires all milestones. Event times can still be null."""
    if not isinstance(pace, dict):
        return False
    required = ("finds_6h", "finds_24h", "pairs_24h", "missing_72h",
                "pairs", "finder_pairs", "unattributed_reunions",
                "breaks_24h", "founder_breaks_24h")
    if not all(type(pace.get(k)) is int and pace[k] >= 0 for k in required):
        return False
    if any(key not in pace for key in ("first_find_tick", "first_pair_tick", "first_break_tick",
                                       "first_visible_break_tick", "finder_pair_share")):
        return False
    day = 24 * 1200
    first = pace["first_find_tick"]
    paired = pace["first_pair_tick"]
    broke = pace["first_break_tick"]
    visible = pace["first_visible_break_tick"]
    for tick in (first, paired, broke, visible):
        if tick is not None and (type(tick) is not int or not 0 <= tick <= 3 * day):
            return False
    if visible is not None and (broke is None or visible < broke):
        return False
    if pace["founder_breaks_24h"] > pace["breaks_24h"]:
        return False
    if (paired is None) != (pace["pairs"] == 0):
        return False
    share = pace["finder_pair_share"]
    if pace["pairs"] and not pace["unattributed_reunions"]:
        if type(share) not in (float, int) or share != pace["finder_pairs"] / pace["pairs"]:
            return False
    elif share is not None:
        return False
    view = pace.get("return_60h")
    if not isinstance(view, dict) or type(view.get("accounted_for")) is not int:
        return False
    for tick, hours, count in (
        (first, 6, pace["finds_6h"]), (first, 24, pace["finds_24h"]),
        (first, 60, view["accounted_for"]), (first, 72, 7 - pace["missing_72h"]),
        (paired, 24, pace["pairs_24h"]), (broke, 24, pace["breaks_24h"]),
    ):
        if (tick is not None and tick <= hours * 1200) != (count > 0):
            return False
    people = view.get("founders")
    return (isinstance(people, list) and len(people) == 3
            and all(isinstance(a, dict) and type(a.get("id")) is int
                    and type(a.get("known")) is int and 0 <= a["known"] <= 7 for a in people)
            and len({a["id"] for a in people}) == 3
            and pace["finds_6h"] <= pace["finds_24h"] <= view["accounted_for"]
            <= 7 - pace["missing_72h"]
            and max(pace["pairs_24h"], pace["finder_pairs"]) <= pace["pairs"])


def measure(binary, seed, policy):
    cmd = [str(binary), "--threads", "1", "soak", "--wizard-opening",
           "--policy", policy, "--seed", str(seed), "--days", "3"]

    def run(*flags):
        result = subprocess.run(cmd + list(flags), capture_output=True, text=True)
        if result.returncode:
            raise RuntimeError(f"{result.args} failed\n{result.stderr[-1500:]}")
        records = [json.loads(line[8:]) for line in result.stderr.splitlines()
                   if line.startswith("OPENING ")]
        if len(records) != 1:
            raise RuntimeError(f"expected one opening report from {result.args}")
        row = records[0]
        if (row["seed"], row["policy"], row["threads"], row["days"], row["window_days"]) != (
                seed, policy, 1, 3, 3):
            raise RuntimeError(f"wrong opening configuration for {result.args}")
        return row

    control = run()
    watched = run("--alive")
    if control["pace"] is not None or watched["pace"] is None:
        raise RuntimeError(f"wrong observer mode for seed {seed} {policy}")
    if not complete(watched["pace"]):
        raise RuntimeError(f"incomplete observation for seed {seed} {policy}")
    differences = sorted(k for k in watched.keys() | control.keys()
                         if k != "pace" and (k not in watched or k not in control
                                             or watched[k] != control[k]))
    return dict(watched, control_digest=control["digest"],
                control_chronicle_rows=control["chronicle_rows"], differences=differences)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="path to the ostrog CLI")
    parser.add_argument("--jobs", type=int, choices=range(1, 9), default=1)
    parser.add_argument("--compare", type=Path, help="earlier JSONL report for the same matrix")
    args = parser.parse_args()
    cases = [(s, p) for s in range(1, 9) for p in ("baseline", "enhanced")]
    previous = {}
    if args.compare:
        for line in args.compare.read_text(encoding="utf-8").splitlines():
            row = json.loads(line)
            key = row["seed"], row["policy"]
            if (key in previous or row["differences"] or not complete(row.get("pace"))
                    or row["pace"]["unattributed_reunions"]
                    or row["control_digest"] != row["digest"]
                    or row["control_chronicle_rows"] != row["chronicle_rows"]):
                parser.error(f"duplicate or divergent reference for {key}")
            previous[key] = row
        if set(previous) != set(cases):
            parser.error("reference must contain all eight seeds under both policies")
    failed = False
    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        tasks = [pool.submit(measure, args.binary.resolve(), *case) for case in cases]
        for case, task in zip(cases, tasks):
            row = task.result()
            if previous:
                old = previous[case]
                row["changed_since_reference"] = [
                    k for k in ("setup", "threads", "days", "window_days", "policy_version",
                                "digest", "chronicle_rows", "pace")
                    if row[k] != old[k]
                ]
                failed |= bool(row["changed_since_reference"])
            print(json.dumps(row, sort_keys=True), flush=True)
            failed |= bool(row["differences"] or row["pace"]["unattributed_reunions"])
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
