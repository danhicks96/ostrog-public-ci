#!/usr/bin/env python3
"""Inspect matched v4 and v5 histories emitted by autonomy_generations."""
import argparse
import json
from collections import Counter
from html import escape
from pathlib import Path

DAY = 28_800
HEARTH = "gather at the hearth at dusk"
LESSONS = "train others to carry on the trade"
LABELS = {HEARTH: "Hearth", LESSONS: "Teaching"}


def pairs(path):
    worlds = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        group = worlds.setdefault(row["seed"], {})
        policy = row["policy"]
        if policy in group or policy not in ("v4", "enhanced"):
            raise ValueError(f"Unexpected or duplicate policy for seed {row['seed']}")
        group[policy] = row
    if not worlds:
        raise ValueError("No paired worlds")
    experiment = None
    for seed, group in sorted(worlds.items()):
        if set(group) != {"v4", "enhanced"}:
            raise ValueError(f"Incomplete pair for seed {seed}")
        a, b = group["v4"], group["enhanced"]
        config = (a["mode"], a["life_speed"], a["steps"])
        if experiment is not None and experiment != config:
            raise ValueError("Mixed experiments")
        experiment = config
        if "traditions" not in b or any(a[k] != b[k] for k in (
                "mode", "life_speed", "steps", "initial_digest", "initial_people")):
            raise ValueError(f"Unmatched start or missing v5 evidence for seed {seed}")
        yield a, b


def active(row, label):
    return [c for c in row["survival"]["active_customs"] if c["label"] == label]


def display_time(tick):
    return f'Day {tick // DAY + 1} · {tick % DAY // 1200:02}:{tick % 1200 // 20:02}'


def proof(holder):
    visits = holder["visits"]
    name = escape(holder["name"])
    yield f'<details><summary>{name} · #{holder["id"]} · {len(visits)} recent</summary>'
    for v in visits:
        action = v["role"]
        if isinstance(action, dict):
            key, skill = next(iter(action.items()))
            action = f"{key} {skill}"
        words = escape(action)
        yield (f'<p><b>{display_time(v["tick"])}</b> · {words} · partner #{v["partner"]} '
               f'· event {v["event"]} · <strong>{v["value"]:+.3f}</strong><br>')
        factors = ' · '.join(f'{escape(k)} {x:+.3f}' for k, x in v["appraisal"].items())
        yield f'<small>{factors} · effort −0.150</small></p>'
    yield '</details>'


def history(row):
    for event in row["traditions"]:
        kind = event["kind"].removeprefix("custom_")
        title = LABELS[event["label"]]
        yield (f'<section><b>{display_time(event["tick"])}</b> · {title} '
               f'{"gained a holder" if kind == "adopted" else escape(kind)} '
               f'· custom #{event["custom"]}')
        if kind == "formed":
            yield f'<p>{escape(event["story"])} <small>Origin {event["origin"]}</small></p>'
        if kind != "lapsed":
            for holder in event["holders"]:
                yield from proof(holder)
        yield '</section>'
    if not row["traditions"]:
        yield '<p>No social custom formed in this run.</p>'


def summary(rows, label):
    records = [active(row, label) for row in rows]
    times = Counter(t for customs in records for t in {x["formed"] for x in customs})
    count = sum(bool(record) for record in records)
    peak = max(times.values(), default=0)
    return f'<b>{count} of {len(rows)}</b><br><small>{peak} at the most common tick</small>'


def card(row, label):
    records = active(row, label)
    if not records:
        return '<span class="off">Absent</span>'
    return ' · '.join(f'D{c["formed"] // DAY + 1} <b>{len(c["holders"])} holders</b>'
                      for c in records)


def timing(rows, label, version):
    days = rows[0]["days"]
    width = max(1, (days + 19) // 20)
    counts = Counter(t for row in rows for t in {
        c["formed"] // DAY // width for c in active(row, label)})
    yield f'<div class="plot {version}"><b>{version}</b>'
    for index in range((days + width - 1) // width):
        n = counts[index]
        label = f'Day {1 + index * width}'
        if width > 1:
            label += f'–{min((index + 1) * width, days)}'
        yield (f'<span title="{label} · {n} settlements"><small>{n or ""}</small>'
               f'<i style="height:{60 * n / len(rows):.1f}px"></i></span>')
    yield '</div>'


def context(row):
    last = row["census"][-1]
    groups = last.get("communities", [])
    counts = row.get("counts", {})
    return (f'{last["people"]} people · {len(groups)} communities · '
            f'{counts.get("quarrelled", 0)} quarrels · {counts.get("taught", 0)} lessons')


HEADER = """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Ostrog • Who came back?</title>
<style>
body{max-width:990px;margin:auto;padding:3vw 5vw 10vh;background:#f5f2e9;color:#20342f;
font:16px/1.52 system-ui,sans-serif;font-variant-numeric:tabular-nums}
h1{font:clamp(38px,6vw,68px)/1.1 Georgia,serif;margin:.28em 0}
h2{font:30px Georgia,serif}header{font-weight:700;letter-spacing:.16em;color:#96532b}
p{max-width:78ch}small,.off{color:#52645e}table{width:100%;border-collapse:collapse}
th,td{text-align:left;padding:12px 6px;border-bottom:1px solid #b9c4b9}
.plot{display:flex;align-items:end;gap:3px;margin-bottom:8px}
.plot b{width:2em}.plot span{flex:1;display:flex;flex-direction:column;align-items:center;
justify-content:end;height:88px;background:#ebe9df}.plot i{display:block;width:100%;background:#22685a}
.plot.v4 i{background:#96532b}.plot.v4+.plot{margin-bottom:18px}
summary{cursor:pointer;padding:.65rem 0}summary:hover,summary:focus,strong{color:#95421b}
article{border-top:1px solid #b9c4b9}article>details[open]{padding:1em;background:#fffdf7}
section{border-left:3px solid #d29054;margin:.8rem 0;padding:.5em 1em;background:#f6f2e8}
section details{border-top:1px solid #d8d6c8}section p{margin:.4em 0 .8em}
.grid{display:inline-grid;width:94%;grid-template-columns:1fr 2fr 2fr;gap:.5em}
@media(max-width:670px){body{font-size:14px}.grid{width:90%;grid-template-columns:1fr}
th,td{padding:9px 3px}section{padding:.5em}}
</style><body><header>OSTROG &nbsp; / &nbsp; COMMUNITY LIFE</header>
<h1>Who came back?</h1>"""


def choices(records):
    yield '<h2>Did the memory change the choice?</h2>'
    yield ('<p>At idle evening decisions, a copy of the world ran one tick without that '
           'person’s local hearth memories. Only decisions where both copies scored a hearth '
           'offer are included. The original world went on unchanged. Open a seed for up to '
           'eight switches to or from the hearth.</p>')
    total = sum(r["comparisons"] for r in records)
    changed = sum(r["changed_choice"] for r in records)
    yield f'<p><strong>{changed} switches in {total} comparisons</strong></p>'
    for row in records:
        yield (f'<article><details><summary>Seed {row["seed"]} · {row["days"]} days · '
               f'{row["changed_choice"]} of {row["comparisons"]} choices switched</summary>')
        yield f'<p>The hearth score changed {row["changed_score"]} times.</p>'
        for example in row["examples"]:
            yield (f'<section><b>{escape(example["name"])} · {display_time(example["tick"])}</b> '
                   f'· tick {example["tick"]}<table><tr><th>Replay<th>Hearth score<th>Choice</tr>')
            for key, name in [("with_memory", "Original"), ("without_memory", "Without memory")]:
                decision = example[key]
                yield (f'<tr><td>{name}<td>{decision["hearth"]:.3f}'
                       f'<td>{escape(decision["choice"])}</tr>')
            yield '</table>'
            yield from proof(dict(id=example["person"], name=example["name"],
                                  visits=example["encounters"]))
            yield '</section>'
        yield '</details></article>'


def report(data, replays=None):
    old, new = zip(*data)
    yield HEADER
    yield (f'<p>{len(data)} matched settlements · {old[0]["days"]} days each · '
           f'{escape(old[0]["mode"])} mode. Each pair starts with identical people and terrain. '
           'The policy changes after the starting world is hashed.</p>')
    yield '<table><tr><th>Active at the end<th>v4<th>v5</tr>'
    for label, title in LABELS.items():
        yield f'<tr><td>{title}<td>{summary(old, label)}<td>{summary(new, label)}</tr>'
    yield '</table><p>Timing counts settlements whose surviving custom began at the same simulation tick. A lower count can also reflect fewer surviving customs.</p>'
    if replays:
        yield from choices(replays)
    yield '<h2>When surviving customs began</h2>'
    width = max(1, (old[0]["days"] + 19) // 20)
    yield (f'<p>Read from day 1 on the left to day {old[0]["days"]} on the right. '
           f'Each column covers {width} {"day" if width == 1 else "days"}. '
           'Numbers count settlements. Both rows use the same scale.</p>')
    for label, title in LABELS.items():
        yield f'<b>{title}</b>'
        yield from timing(old, label, "v4")
        yield from timing(new, label, "v5")
    yield '<h2>Follow a settlement</h2><p>Open a seed for its timeline, then a name for the experiences behind membership. Each row shows when a surviving practice formed and how many local holders remained. Days start at 1.</p>'
    yield '<p><small>Encounter values show the signed contributions at the time, rounded for display. The final value is limited to the range −1 to +1. Earlier meetings lose weight over ten days. The score is one influence on a later choice.</small></p>'
    for a, b in data:
        yield (f'<article><details><summary><span class="grid"><b>Seed {a["seed"]}</b>'
               f'<span>Hearth · {card(b, HEARTH)}</span>'
               f'<span>Teaching · {card(b, LESSONS)}</span></span></summary>')
        yield (f'<p>v4 hearth · {card(a, HEARTH)}<br>v4 teaching · {card(a, LESSONS)}'
               f'<br>v4 · {context(a)}<br>v5 · {context(b)}</p><h3>v5 participation</h3>')
        yield from history(b)
        yield '</details></article>'
    yield '</body></html>'


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("annual", type=Path)
    parser.add_argument("--choices", type=Path, help="Optional autonomy_return JSONL")
    args = parser.parse_args()
    results = None
    if args.choices:
        results = [json.loads(line) for line in args.choices.read_text(encoding="utf-8").splitlines()
                   if line.strip()]
    print(*report(list(pairs(args.annual)), results), sep="\n")
