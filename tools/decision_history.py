#!/usr/bin/env python3
"""Render a portable, read-only history from the autonomy_journal example."""
import argparse
from contextlib import closing
from html import escape
import json
from pathlib import Path
import sqlite3

DAY = 28_800
HEAD = """<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Ostrog · A person's history</title>
<style>
*{box-sizing:border-box}body{background:#f5f2e9;color:#18392f;margin:0;font:16px/1.55 system-ui}
main{max-width:900px;padding:36px 20px;margin:auto}h1,h2{font:48px/1.12 Georgia,serif;margin:10px 0}
h2{font-size:26px}small,time{font-size:13px;color:#4a625c;font-variant-numeric:tabular-nums}
time{display:inline-block;width:125px}p{margin:8px 0}section{border-left:3px solid #b68a4b;padding:6px 15px;margin:25px 0}
nav{position:sticky;top:0;background:#f5f2e9;padding:10px 0 5px}
input,select{border:1px solid #799489;border-radius:6px;padding:10px;font:inherit;color:inherit;background:white;min-width:0}
.filters{display:grid;grid-template-columns:1fr auto auto;gap:6px}
details{background:white;border:1px solid #d0dcd5;border-radius:8px;padding:13px 16px;margin:7px 0}
details[open]{border-color:#698f80}summary{cursor:pointer;font-weight:600}summary small{display:block;margin-left:18px;color:#8a4d1c}
ul{padding-left:24px;font-size:14px}table{width:100%;text-align:left;border-collapse:collapse;font-size:14px}
td,th{padding:6px 3px;border-bottom:1px solid #edf0ee}td:last-child{text-align:right;font-variant-numeric:tabular-nums}
tr.selected{color:#12634c;font-weight:bold}code{overflow-wrap:anywhere}
@media(max-width:600px){.filters{grid-template-columns:1fr 1fr}input{grid-column:1/-1}time{display:block}h1{font-size:36px}}
</style><main><b>OSTROG &nbsp; / &nbsp; PERSONAL HISTORY</b>"""
END = """</main><script>
const $=id=>document.getElementById(id), rows=[...document.querySelectorAll("details")];
function filter(){
 const text=$("search").value.toLowerCase().trim(), day=$("day").value, mode=$("mode").value;
 let n=0;
 for(const r of rows){
   r.hidden=!!((day && r.dataset.day!==day)||(mode && !r.dataset.flags.includes(mode))||
               (text && !r.textContent.toLowerCase().includes(text)));
   if(!r.hidden)n++;
 }
 $("count").textContent=n+" of "+rows.length+" decisions";
}
document.querySelector("nav").addEventListener("input",filter);filter();
</script></html>"""


def render(db):
    db.row_factory = sqlite3.Row
    db.execute("PRAGMA trusted_schema=OFF")
    if db.execute("PRAGMA user_version").fetchone()[0] != 1:
        raise ValueError("Unknown journal version")
    run = db.execute("SELECT * FROM run").fetchone()
    if not run or run['status'] != 'complete':
        raise ValueError("Journal is incomplete")
    who = run['focus']
    names = dict(db.execute("SELECT id,name FROM people"))

    def name(i):
        return escape(names.get(i, f"Person #{i}"))

    def day(t):
        return (t-run['start_tick']-1)//DAY+1

    def when(t):
        return f'<time>Day {day(t)} · {t%DAY//1200:02}:{t%1200//20:02}</time>'

    yield HEAD
    yield f'<h1>{name(who)}</h1><small>Person #{who} · seed {escape(run["seed"])} · {run["end_tick"]-run["start_tick"]:,} ticks</small>'
    yield '<p>Follow a choice from the options considered to the attempts recorded that tick. A missing outcome means no matching result was recorded before the history ended.</p>'
    lessons = db.execute("""SELECT e.* FROM events e JOIN participants p ON e.id=p.event
        WHERE p.person=? AND kind IN ('taught','learned_by_watching') ORDER BY tick,e.id""",(who,))
    yield '<section><h2>Learning and teaching</h2>'
    for e in lessons:
        data = next(iter(json.loads(e['details']).values()))
        if e['kind'] == 'taught':
            skill = {"dressing stone":"how to dress stone", "weaving close":"how to weave closely"}.get(data["craft"],data["craft"])
            words = f'{name(data["teacher"])} taught {name(data["pupil"])} {escape(skill)}.'
        else:
            words = f'{name(data["agent"])} learned {escape(data["technique"])} by watching {name(data["from"])}.'
        yield f'<p>{when(e["tick"])}{words} <small>#{e["id"]} · tick {e["tick"]:,}</small></p>'
    yield '</section><nav><div class="filters"><input id="search" type="search" aria-label="Search" placeholder="Search for a person, cue, task or tick">'
    yield '<select id="day" aria-label="Day"><option value="">All days</option>'
    for d in range(1, day(run['end_tick'])+1):
        yield f'<option value="{d}">Day {d}</option>'
    yield """</select><select id="mode" aria-label="Filter choices"><option value="">All choices</option>
    <option value="cue">Personal cues</option><option value="retry">More than one attempt</option>
    <option value="interrupted">Interrupted</option><option value="completed">Completed</option></select></div>
    <small id="count"></small></nav>"""
    for c in db.execute("SELECT * FROM cycles ORDER BY tick"):
        tick = c['tick']
        attempts = db.execute("SELECT * FROM attempts WHERE person=? AND tick=? ORDER BY id", (who,tick)).fetchall()
        options = db.execute("SELECT * FROM options WHERE tick=? ORDER BY rank", (tick,)).fetchall()
        cue = next((o['cue'] for o in options if o['chosen'] and o['cue']), None)
        flags = set()
        if cue:
            flags.add("cue")
        if len(attempts)>1:
            flags.add("retry")
        for a in attempts:
            if a['outcome'] in ('Interrupted','Completed'):
                flags.add(a['outcome'].lower())
        yield f'<details data-day="{day(tick)}" data-flags="{" ".join(sorted(flags))}">'
        yield f'<summary>{when(tick)}{escape(c["chosen"])}'
        if cue:
            yield f'<small>{escape(cue)}</small>'
        yield f'</summary><p><small>Tick {tick:,} · {escape(c["mode"])}</small></p>'
        yield '<ul>'+''.join('<li>'+escape(line)+'</li>' for line in json.loads(c['reasons']))+'</ul>'
        if attempts:
            yield '<b>Attempts started this tick</b>'
        for a in attempts:
            outcome = escape(a["outcome"] or "No recorded result")
            duration = f' after {a["ended"]-tick:,} ticks' if a["ended"] is not None else ''
            yield f'<p>{escape(a["initial"])} · {escape(a["purpose"])} at ({a["x"]}, {a["y"]}, {a["z"]}) → {outcome}{duration}</p>'
        yield '<table><tr><th>Option<th>Rejection or strongest cue<th>Score</tr>'
        for o in options:
            status = o['rejected'] or o['cue'] or ''
            style = 'selected' if o['chosen'] else ''
            yield f'<tr class="{style}"><td>{escape(o["action"])}<td>{escape(status)}<td>{o["score"]:.3f}</tr>'
        yield '</table></details>'
    yield '<p><small>Up to ten options per decision. Times use the world clock. Days count from the start of recording.</small></p>'
    yield '<small>Final world digest</small><br><code>'+escape(run['final_digest'])+'</code>'
    yield END


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("journal", type=Path)
    args = parser.parse_args()
    with closing(sqlite3.connect(args.journal.resolve().as_uri()+"?mode=ro", uri=True)) as journal:
        for part in render(journal):
            print(part)
