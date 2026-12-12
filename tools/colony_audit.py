#!/usr/bin/env python3
"""Inspect recorded decisions for repeated failures and rapid returns.

Read-only. A pattern is a lead for inspection, never a verdict about a person.
"""
from collections import Counter, defaultdict, deque
from contextlib import closing
from pathlib import Path
import argparse
import json
import sqlite3

HOUR = 1200


def inspect_journal(path):
    with closing(sqlite3.connect(path.resolve().as_uri() + "?mode=ro", uri=True)) as db:
        db.row_factory = sqlite3.Row
        run = db.execute("SELECT * FROM run").fetchone()
        if run is None or run["status"] != "complete":
            raise ValueError(f"{path} is incomplete")
        if db.execute("PRAGMA integrity_check").fetchone()[0] != "ok" or db.execute(
                "PRAGMA foreign_key_check").fetchone():
            raise ValueError(f"{path} failed integrity checks")
        if db.execute("""SELECT 1 FROM transitions t JOIN transitions start
            ON t.started=start.id WHERE t.person!=start.person OR t.tick<start.tick
            OR t.purpose!=start.purpose OR t.target_id IS NOT start.target_id
            LIMIT 1""").fetchone():
            raise ValueError(f"{path} links an outcome to the wrong attempt")
        rows = db.execute("SELECT * FROM attempts ORDER BY tick,id")
        counts = defaultdict(Counter)
        repeats = Counter()
        # Count A -> B -> A only across consecutive walk decisions within
        # one game hour. A meal, conversation or other aim breaks the chain.
        last = defaultdict(lambda: deque(maxlen=2))
        returns = []
        for r in rows:
            person = r["person"]
            kind = r["purpose"]
            pos = (r["x"], r["y"], r["z"])
            tick = r["tick"]
            outcome = r["outcome"] or "Unresolved"
            counts[kind][outcome] += 1
            if outcome in {"PlanningFailed", "Busy", "Blocked", "Missing"}:
                repeats[(person, kind, r["target_id"], pos, outcome)] += 1
            previous = last[person]
            if kind in ("Wander", "Seek") and len(previous) == 2:
                (start, first, a), (_, second, b) = previous
                if first == second == kind and a == pos and a != b and tick - start <= HOUR:
                    returns.append(dict(person=person, purpose=kind, start=start, end=tick, a=a, b=b))
            previous.append((tick, kind, pos))
        # Options belong to the focus person. Attempts above cover the colony.
        reversals = []
        for cycle in db.execute("SELECT tick FROM cycles ORDER BY tick"):
            tick = cycle[0]
            choices = db.execute(
                "SELECT * FROM options WHERE tick=? AND rejected IS NULL ORDER BY rank", (tick,)
            ).fetchall()
            chosen = next((r for r in choices if r["chosen"]), None)
            if chosen is None or not choices:
                continue
            def remove_cue(r):
                return r["score"] - (r["cue_delta"] or 0.0)
            other = max(choices, key=remove_cue)
            if (chosen["score"] >= max(r["score"] for r in choices)
                    and chosen["score"] > other["score"] + 1e-6
                    and remove_cue(other) > remove_cue(chosen) + 1e-6):
                reversals.append(dict(tick=tick, chosen=chosen["action"], other=other["action"],
                                      chosen_delta=chosen["cue_delta"], other_delta=other["cue_delta"]))
        return dict(seed=run["seed"], version=json.loads(run["policy"])["version"],
                    focus=run["focus"], start=run["start_tick"], end=run["end_tick"],
                    digest=run["final_digest"], attempts=counts,
                    repeated_failures=[dict(person=p, purpose=k, target=t, at=pos, reason=reason, count=n)
                                       for (p, k, t, pos, reason), n in repeats.most_common() if n > 1],
                    rapid_returns=returns, focus_score_reversals=reversals)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("journals", nargs="+", type=Path)
    for journal in parser.parse_args().journals:
        print(json.dumps(inspect_journal(journal), sort_keys=True))
