#!/usr/bin/env python3
"""Turn paired autonomy JSONL into a self-contained comparison for a browser."""
import argparse
from collections import Counter, defaultdict
from html import escape
import json
import re
from pathlib import Path


def safe(value):
    return escape(str(value))


def metric(arm, key):
    value = arm
    for part in key.split('.'):
        if value is None:
            return None
        if part not in value and key.startswith(("census.failures.", "census.events.")):
            return 0
        value = value[part]
    return sum(value.values()) if isinstance(value, dict) else value


def display(value, unit):
    if value is None:
        return "—"
    if unit == "%":
        return f"{value:.1%}"
    if unit == "µs":
        return f"{value/1000:,.1f}"
    if unit == "MiB":
        return f"{value/1024:,.1f}"
    return f"{value:,}"


METRICS = [
    ("People on map at end", "end.alive", ""),
    ("Local person deaths", "census.deaths", ""),
    ("Selected actions", "choices.selected", ""),
    ("Personal share", "choices.personal_share", "%"),
    ("Selections linked to an ambition", "choices.pursuit", ""),
    ("Ambitions met at review", "census.aims.met", ""),
    ("Resumed attempts", "choices.resumed", ""),
    ("Completed attempts", "choices.completed", ""),
    ("Failed attempts", "choices.failed", ""),
    ("Unreachable work targets", "census.failures.cannot reach", ""),
    ("Conversations declined", "census.failures.conversation declined", ""),
    ("Building events", "census.events.built", ""),
    ("Crafting events", "census.events.crafted", ""),
    ("Conversations", "census.events.talked", ""),
    ("Voluntary proposals", "census.proposed", ""),
    ("Promises accepted", "end.accepted", ""),
    ("Promises kept", "end.fulfilled", ""),
    ("Refusals", "end.refused", ""),
    ("Lessons taught", "end.taught", ""),
    ("Three-person endpoints", "census.three_person_links", ""),
    ("Occupied or free sleeping places", "census.sleeping_places", ""),
    ("Median tick cost", "p50_ns", "µs"),
    ("95th percentile tick cost", "p95_ns", "µs"),
    ("Peak memory", "peak_kib", "MiB"),
]


def comparison(a, b):
    yield '<table><thead><tr><th>Measure<th>Control<th>Variant<th>Relative sizes</tr></thead><tbody>'
    for title, key, unit in METRICS:
        x, y = (metric(arm, key) for arm in (a, b))
        if x is None and y is None:
            continue
        scale = max(x or 0, y or 0) or 1
        bars = ''.join(f'<i style="width:{100*(v or 0)/scale:.2f}%"></i>' for v in (x, y))
        label = f'{title} ({unit})' if unit and unit != '%' else title
        yield (f'<tr><td>{label}<td>{display(x,unit)}<td>{display(y,unit)}'
               f'<td aria-hidden="true">{bars}</tr>')
    yield '</tbody></table>'


def chains(arm):
    data = arm['census']
    if not data or not data['examples']:
        return
    names = data['participants']
    for chain in data['examples']:
        yield f'<h4>{safe(chain["family"])} · {safe(chain["id"])}</h4><ol>'
        for link in chain['links']:
            people = ', '.join(f'{safe(names.get(str(p), "Unknown"))} #{safe(p)}'
                               for p in link['people'])
            yield (f'<li><small>Tick {int(link["tick"]):,} · event {safe(link["event"])}</small> '
                   f'<strong>{safe(link["kind"]).replace("_"," ")}</strong> · {people}</li>')
        yield '</ol>'


def practices(arm, folder):
    """Show independently replayed events only for the matching final world."""
    if folder is None:
        return
    path = folder / f"seed-{int(arm['seed'])}.txt"
    if not path.exists():
        return
    lines = path.read_text(encoding='utf8').splitlines()
    if not lines or lines[-1] != 'digest ' + arm['digest']:
        return
    names = {word: name for word, name in
             (line.split(' ', 1) for line in lines if line.startswith('#'))}

    def person(number):
        return names.get('#' + number, 'Person #' + number)

    yield '<h3>Lessons and customs in the variant</h3><ol>'
    for line in lines:
        if not line[:1].isdigit():
            continue
        tick, event, _ = line.split(' ', 2)
        people = re.findall(r'AgentId[(]([0-9]+)[)]', line)
        text = re.findall(r'"([^"]*)"', line)
        if ' Taught {' in line and len(people) == 2 and text:
            title = f'{person(people[0])} taught {person(people[1])} {text[0]}.'
        elif ' LearnedByWatching {' in line and len(people) == 2 and text:
            title = f'{person(people[0])} learned {text[0]} by watching {person(people[1])}.'
        elif ' CustomFormed {' in line and len(text) > 1:
            origin = re.search(r'origin: EventId[(]([0-9]+)[)]', line)
            source = f' (from event #{origin.group(1)})' if origin else ''
            title = f'Custom · {text[0]}{source}. {text[1]}'
        elif ' Chose {' in line and people and text and text[0].startswith('apologised'):
            title = f'{person(people[0])} {text[0]}.'
        else:
            continue
        yield f'<li><small>Tick {int(tick):,} · event {safe(event)}</small>{safe(title)}</li>'
    yield '</ol><small>Separate event replay verified against the final digest. Names come from the final on-map roster. Only explicit origin links attribute a custom to an event.</small>'


def section(pair, i, folder=None):
    a, b = pair['control'], pair['variant']
    if a['initial_digest'] != b['initial_digest']:
        raise ValueError("Mismatched initial states")
    changes = {k: [v, b["policy"][k]] for k, v in a["policy"].items() if v != b["policy"][k]}
    heading = (f'Seed {a["seed"]} · {a["map"]} · {a["start"]["alive"]} people at start · '
               f'{a["ticks"]:,} ticks · {a["threads"]} workers')
    kind = "Observed" if a["choices"] else "Timing only"
    switches = ", ".join(f'{k}={v}' for k, v in pair['overrides'].items())
    caption = f'{kind} · {a["base"]} → {b["base"]} · run {pair["repeat"]}  {switches}'
    yield f'<details class="run" {"open" if i==0 else ""}><summary>{safe(heading)}<small>{safe(caption)}</small></summary>'
    yield from practices(b, folder)
    yield from comparison(a,b)
    for label, arm in [('Variant',b),('Control',a)]:
        items = list(chains(arm))
        if items:
            yield f'<details><summary>{label} · recorded links</summary>'
            yield from items
            yield '</details>'
    yield '<details><summary>Settings and fingerprints</summary>'
    yield '<p>Each setting shows the control value followed by the variant value.</p>'
    yield '<pre>'+safe(json.dumps(changes,indent=2))+'</pre>'
    for name, value in [('Initial state',a['initial_digest']),('Control',a['digest']),
                        ('Variant',b['digest']),('Executable',pair['binary_sha256'])]:
        yield f'<p>{name}<br><code>{safe(value)}</code></p>'
    yield '</details></details>'


HEADER = """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Ostrog · Decisions in the region</title>
<style>
*{box-sizing:border-box}body{background:#f5f3ec;color:#17372e;font:16px/1.55 system-ui;margin:0}
main{max-width:900px;margin:auto;padding:4vw}h1{font:clamp(31px,5vw,51px)/1.08 Georgia;margin:10px 0}
small{display:block;font-size:13px;color:#52645f;font-weight:400}p{max-width:740px}
input{width:100%;padding:13px 15px;font:inherit;border:1px solid #789087;border-radius:6px}
nav{position:sticky;top:0;padding:12px 0;background:#f5f3ec}
details{background:white;border:1px solid #d5dcd2;padding:14px 18px;margin:10px 0;border-radius:8px}
summary{cursor:pointer;font-weight:650}summary small{padding-left:17px}
table{font-size:14px;text-align:right;font-variant-numeric:tabular-nums;width:100%;margin:18px 0;border-collapse:collapse}
th,td{padding:7px 5px;border-bottom:1px solid #e5e7e0}td:first-child,th:first-child{text-align:left}
td:last-child{width:28%}i{display:block;height:5px;margin:3px 0;background:#356ca0}
i+i{background:#a9571c}th:nth-child(2){color:#356ca0}th:nth-child(3){color:#a9571c}
li{margin:10px 0}code{overflow-wrap:anywhere}
@media(max-width:560px){table:not(.families) th:last-child,table:not(.families) td:last-child{display:none}details{padding:11px}table{font-size:13px}}
</style><main><b>OSTROG &nbsp; / &nbsp; SIMULATION LOG</b><h1>Decisions in the region</h1>
<p>Each pair starts from the same world. Compare the two columns within a row.
The bars use a separate scale for each measure. A dash marks a missing observation.</p>
<p>Use timing-only samples to assess performance. Percentiles summarize windows of 200 ticks.
Recorded links can share earlier events. An example shows a connection between people,
without claiming that any one choice was necessary for the outcome.</p>
<nav><input aria-label="Filter comparisons" type="search" placeholder="Filter by seed, map, policy or override"></nav>"""
FOOTER = """</main><script>
document.querySelector('input').addEventListener('input',e=>{
const q=e.target.value.trim().toLowerCase();
for(const d of document.querySelectorAll('.run'))
d.hidden=!d.querySelector('summary').textContent.toLowerCase().includes(q);
});
</script></html>"""


def repeated_customs(runs):
    """Count worlds once per custom, even if several communities share it."""
    cohorts = defaultdict(list)
    for r in runs:
        cohorts[(r["mode"], r["days"], r["policy"])].append(r)
    for (mode, days, policy), cohort in sorted(cohorts.items()):
        if len(cohort) < 2:
            continue
        seen = defaultdict(Counter)
        patterns = set()
        for r in cohort:
            earliest = {}
            for c in r["survival"]["active_customs"]:
                label, tick = c["label"], int(c["formed"])
                earliest[label] = min(tick, earliest.get(label, tick))
            patterns.add(tuple(sorted(earliest)))
            for label, tick in earliest.items():
                seen[label][tick] += 1
        yield (f'<h3>What repeated across {len(cohort)} worlds?</h3>'
               f'<p>{safe(mode)} · {int(days)} days · {safe(policy)} · '
               f'{len(patterns)} distinct sets of active customs at the end.</p>')
        if not seen:
            continue
        yield ('<p>Each world counts once per custom. The time is the earliest formation '
               'of that surviving custom in each world. A shared schedule can produce '
               'the same timing even when different people participated.</p>')
        yield ('<table><thead><tr><th>Custom<th>Worlds<th>Most common tick'
               '<th>Worlds at that tick</tr></thead><tbody>')
        for label, counts in sorted(seen.items(), key=lambda pair: (-sum(pair[1].values()), pair[0])):
            tick = min(counts, key=lambda t: (-counts[t], t))
            yield (f'<tr><td>{safe(label)}<td>{sum(counts.values())} / {len(cohort)}'
                   f'<td>{tick:,}<td>{counts[tick]}</tr>')
        yield '</tbody></table>'


def family_runs(paths):
    """Keep each experiment together, including runs with no births or lessons."""
    groups = {}
    for path in paths:
        with path.open(encoding="utf8") as records:
            for line in records:
                if not line.strip():
                    continue
                run = json.loads(line)
                key = run['mode'], run['seed'], run['days']
                group = groups.setdefault(key, [])
                if group and run['initial_digest'] != group[0]['initial_digest']:
                    raise ValueError(f"Mismatched family histories for {key}")
                if any(other['policy'] == run['policy'] for other in group):
                    raise ValueError(f"Repeated family history for {key}, policy {run['policy']}")
                group.append(run)
    if groups:
        yield '<h2>Family histories</h2>'
        yield ('<p>Natural runs use ordinary founders. Cohorts start with four assigned '
               'families and extra food. Biological ages advance 80 times faster in cohorts. '
               'The second birth generation requires a parent born during play. '
               'Birth counts exclude the four children present at setup.</p>')
    yield from repeated_customs(r for group in groups.values() for r in group)
    for (mode, seed, days), group in sorted(groups.items(), reverse=True):
        names = [safe(run['policy']) for run in group]
        yield (f'<details class="run"><summary>Seed {int(seed)} · {safe(mode)} · {int(days)} days'
               f'<small>{" · ".join(names)}</small></summary>')
        yield '<table class="families"><thead><tr><th>Measure' + ''.join('<th>'+n for n in names) + '</tr></thead><tbody>'
        def row(label, values):
            return '<tr><td>' + safe(label) + ''.join(f'<td>{safe(v)}' for v in values) + '</tr>'
        yield row("Living on map at end", [r['census'][-1]['people'] for r in group])
        yield row("Births during play", [len(r['births']) for r in group])
        yield row("Born here and adult at end", [r['census'][-1]['adult_born_in_run'] for r in group])
        descendants = []
        for r in group:
            born = set()
            count = 0
            for birth in r['births']:
                count += bool(born.intersection(birth['parents']))
                born.add(birth['child'])
            descendants.append(count)
        yield row("Births to parents born during play", descendants)
        yield row("Deaths recorded", [len(r['deaths']) for r in group])
        for label, key in [('Lessons from parents', 'from_parent'), ('Three-person teaching chains', 'relay'),
                           ('Role matches after parent death', 'same_role_after_parent_death'),
                           ('Inheritance events', 'inherited')]:
            yield row(label, [r['counts'].get(key, 0) for r in group])
        yield row("Lessons retained after teacher death", [len(r['survival']['retained_after_teacher_death']) for r in group])
        yield row("Active customs", [len(r['survival']['active_customs']) for r in group])
        yield '</tbody></table>'
        for name, r in zip(names, group):
            yield f'<details><summary>{name.capitalize()} · births, lessons and customs</summary>'
            for b in r['births']:
                parents = ' and '.join(f'#{int(p)}' for p in b['parents'])
                yield f'<p>Tick {int(b["tick"]):,} · child #{int(b["child"])} born to {parents}.</p>'
            for e in r['examples'].get('from_parent', []):
                yield (f'<p>Tick {int(e["tick"]):,} · #{int(e["pupil"])} learned {safe(e["craft"])} '
                       f'from parent #{int(e["teacher"])}.</p>')
            for e in r['examples'].get('relay', []):
                people = ' → '.join(f'#{int(p)}' for p in e['people'])
                yield f'<p>{safe(e["craft"])} · {people} · events {safe(e["events"])}</p>'
            for c in r['survival']['active_customs']:
                yield f'<p>{safe(c["label"])} · {len(c["holders"])} living local adopters</p>'
            yield f'<small>Final state</small><code>{safe(r["final_digest"])}</code></details>'
        yield '</details>'


def cue_examples(path):
    """Reconstruct a score comparison, never credit an outcome to the cue."""
    examples = {}
    counts = {}
    affected = flips = 0
    with path.open(encoding="utf8") as records:
        header = json.loads(next(records))
        if not header.get("decision_policy", {}).get("senses"):
            raise ValueError("Expected a decision log with sensory recall enabled")
        for line in records:
            d = json.loads(line)
            if d.get("t") != "decide":
                continue
            options = []
            for option in d["options"]:
                evidence = option.get("evidence")
                if not option["available"] or not evidence:
                    continue
                cue = evidence.get("recall", {})
                change = cue.get("weight", 0)
                options.append((option, change))
                if change:
                    key = cue["label"]
                    counts[key] = counts.get(key, 0) + 1
            if not options or not any(change for _, change in options):
                continue
            affected += 1
            winner, effect = options[0]
            other, shift = max(options, key=lambda pair: pair[0]["score"] - pair[1])
            # Logged scores are rounded to three places. Discard uncertain ties.
            flipped = (winner['goal'] == d['chose'] and winner['goal'] != other['goal']
                       and winner['score'] - other['score'] > .0011
                       and other['score'] - shift - winner['score'] + effect > .0011)
            flips += int(flipped)
            for option, change in options:
                if not change:
                    continue
                cue = option["evidence"]["recall"]
                priority = (flipped and option in [winner, other], option['goal'] == d['chose'], abs(change))
                key = cue["label"]
                if key not in examples or examples[key][0] < priority:
                    examples[key] = priority, d, option, winner, other
    yield (f'<details class="run"><summary>Seed {int(header["seed"])} · sensory evidence'
           f'<small>Decisions with a changed score · {affected:,} &nbsp; Clear changes in first place · {flips:,}</small></summary>')
    yield ('<p>Each example shows the strongest cue on one eligible option. The adjustment includes '
           'all personal cues on that option. Removing these adjustments from the recorded scores '
           'holds the world and available options fixed. The count excludes close calls within '
           'rounding error and decisions that selected a lower score. A plan can still fail.</p>')
    for label, ((changed, selected, _), d, opt, winner, other) in sorted(examples.items()):
        ev = opt['evidence']
        cue = ev['recall']
        target = ev['target']
        pos = tuple(target['at'][k] for k in 'xyz')
        yield (f'<h3>{safe(label.capitalize())} · {counts[label]:,} options</h3>'
               f'<small>Person #{int(d["agent"])} · cue at tick {int(cue["tick"]):,} · '
               f'decision at tick {int(d["tick"]):,}</small>')
        yield (f'<p>{safe(target["purpose"])} at {safe(pos)} scored {opt["score"]:.3f}, '
               f'including {cue["weight"]:+.3f} from personal cues. '
               f'{"Selected" if selected else "Passed over"}.</p>')
        if changed:
            yield (f'<p>Removing these adjustments would put {safe(other["goal"])} '
                   f'ahead of {safe(winner["goal"])}.</p>')
    yield '</details>'


def one_choice(path, runs):
    lines = path.read_text(encoding='utf8').splitlines()
    if not lines or 'Changed active targets on that tick: 1' not in lines:
        raise ValueError("Expected a fork with exactly one changed target")
    seed = int(lines[0].split(',')[0].split()[-1])
    digests = {line.split()[1] for line in lines if re.fullmatch('Original [0-9a-f]{64}', line)}
    if not any((seed, digest) in runs for digest in digests):
        raise ValueError("Fork missing a matching replay")
    change = next(line for line in lines if line.startswith("At tick "))
    orders = [line.split(' · ', 1)[-1] for line in lines if line.startswith("Order ")]
    coords = re.findall(r'TilePos \{ x: ([-0-9]+), y: ([-0-9]+), z: ([-0-9]+) \}', change)
    who = change.split(' chose ')[0]
    yield (f'<details class="run" open><summary>Seed {seed} · one choice, two histories'
           '<small>Same starting state and policy · exploration paused for one tick in the alternative</small></summary>')
    if len(coords) == len(orders) == 2:
        choices = [f'{safe(job)} at ({", ".join(point)})' for point, job in zip(coords, orders)]
        yield f'<p>{safe(who)} chose {choices[0]}. In the other run the choice was {choices[1]}.</p>'
    else:
        yield f'<p>{safe(change)}</p>'
    yield '<h3>Founders in a different location or activity</h3>'
    for line in lines:
        if line.startswith('Tick '):
            _, tick, _, diff, _, total = line.split()[:6]
            day = int(tick) / 28800
            yield (f'<div>Day {day:g} · {int(diff)} of {int(total)}'
                   f'<i style="width:{100*int(diff)/max(1,int(total)):.1f}%"></i></div>')
    yield '<small>Only living founders present in both branches count each day.</small>'
    yield '<table class="families"><tr><th>Events after the fork<th>Original<th>Alternative</tr>'
    for line in lines:
        if re.fullmatch('[a-z_]+ [0-9]+ / [0-9]+', line):
            key, x, _, y = line.split()
            yield f'<tr><td>{key.replace("_"," ").capitalize()}<td>{x}<td>{y}</tr>'
    yield '</table><details><summary>Teaching and customs</summary>'
    for line in lines:
        if line.startswith(('Original tick ', 'Alternative tick ')):
            yield f'<p>{safe(line)}</p>'
    yield '</details></details>'


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('files', nargs='+', type=Path)
    parser.add_argument('--stories', type=Path, help="Optional directory of seed-N.txt event replays")
    parser.add_argument('--families', type=Path, action='append', default=[],
                        help="JSONL from autonomy_generations, repeat for additional files")
    parser.add_argument('--decisions', type=Path, help="Version 3 or later ostrog run --debug-log file")
    parser.add_argument('--fork', type=Path, help="Output of autonomy_fork matching a supplied pair")
    args=parser.parse_args()
    print(HEADER)
    if args.fork:
        runs = set()
        for path in args.files:
            with path.open(encoding="utf8") as records:
                for line in records:
                    if line.strip():
                        pair = json.loads(line)
                        runs.update((pair[k]['seed'], pair[k]['digest']) for k in ('control','variant'))
        print(*one_choice(args.fork, runs), sep='\n')
    if args.decisions:
        print(*cue_examples(args.decisions), sep='\n')
    index=int(bool(args.fork))
    for path in args.files:
        with path.open(encoding='utf8') as records:
            for line in records:
                if line.strip():
                    print(*section(json.loads(line),index,args.stories),sep='\n')
                    index+=1
    print(*family_runs(args.families), sep='\n')
    print(FOOTER)


if __name__ == '__main__':
    main()
