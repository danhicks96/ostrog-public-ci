//! #405 (OST-863): does a biography fit on a page and keep every life event? For each colonist
//! who lived at least 100 game-days in an opening world, count the `view::biography` lines and
//! check that the biography holds the rows for their own death, each pairing, each child's birth
//! and each partner's death (a partner who died after pairing them; a pairing that ended in a
//! parting before the death is not told apart here, so a shortfall there is a ceiling).
//! usage: biography_census [first_seed last_seed days]   (default: 1 3 150)
//! Prints one line per seed and the first few shortfalls. Exits non-zero if any listed event is
//! missing; the 60-line page is reported as a share, not failed.
use std::collections::{BTreeMap, BTreeSet};

use hf_sim::events::EventKind;
use hf_sim::ids::AgentId;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::Session;

const PAGE: usize = 60;
const MIN_DAYS: u64 = 100;

fn main() -> anyhow::Result<()> {
    let a: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|x| x.parse().ok())
        .collect();
    let (first, last, days) = match a.as_slice() {
        [f, l, d] => (*f, *l, *d),
        _ => (1, 3, 150),
    };
    let mut missing_total = 0u64;
    for seed in first..=last {
        let setup = hf_sim::setup::WorldSetup::new(seed);
        let world = hf_sim::world_state::World::from_setup(&setup);
        let mut s = Session::new(world, hf_sim::chronicle::Chronicle::working()?);
        s.write_pending()?;
        let start = s.world.meta.tick;
        for _ in 0..days * TICKS_PER_DAY {
            s.step()?;
        }
        s.write_pending()?;
        let end = s.world.meta.tick;

        // The events the biography must keep, by person: (history id, what).
        let mut want: BTreeMap<AgentId, Vec<(i64, &'static str)>> = BTreeMap::new();
        let mut died_at: BTreeMap<AgentId, (i64, u64)> = BTreeMap::new();
        let mut arrived: BTreeMap<AgentId, u64> = BTreeMap::new();
        let mut pairs: Vec<(i64, AgentId, AgentId)> = Vec::new();
        {
            let mut st = s
                .chronicle
                .conn
                .prepare("SELECT id, tick, detail FROM real_history WHERE kind IN ('born','paired','died','arrived') ORDER BY id")?;
            let rows = st
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)? as u64,
                        r.get::<_, String>(2)?,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?;
            for (id, tick, detail) in rows {
                let Some(e) = hf_sim::view::history::event_from_row(id, tick, &detail) else {
                    continue;
                };
                match e.kind {
                    EventKind::Died { agent, .. } => {
                        want.entry(agent).or_default().push((id, "own death"));
                        died_at.insert(agent, (id, tick));
                    }
                    EventKind::Born {
                        agent,
                        mother,
                        father,
                    } => {
                        arrived.insert(agent, tick);
                        want.entry(mother).or_default().push((id, "child's birth"));
                        if let Some(f) = father {
                            want.entry(f).or_default().push((id, "child's birth"));
                        }
                    }
                    EventKind::Arrived { agent, .. } => {
                        arrived.entry(agent).or_insert(tick);
                    }
                    EventKind::Paired { a, b } => {
                        want.entry(a).or_default().push((id, "pairing"));
                        want.entry(b).or_default().push((id, "pairing"));
                        pairs.push((id, a, b));
                    }
                    _ => {}
                }
            }
        }
        for (pid, a, b) in &pairs {
            for (me, other) in [(*a, *b), (*b, *a)] {
                if let Some((did, _)) = died_at.get(&other) {
                    if did > pid {
                        want.entry(me).or_default().push((*did, "partner's death"));
                    }
                }
            }
        }

        // Colonists only: the animals in `agents` die at Minor severity, by design not a life event.
        let ids: BTreeSet<AgentId> = s
            .world
            .agents
            .iter()
            .filter(|x| x.species == hf_sim::agents::Species::Person)
            .map(|x| x.id)
            .collect();
        let (mut people, mut fits, mut keep_all, mut lines_total, mut longest) =
            (0u64, 0u64, 0u64, 0u64, 0usize);
        let mut shown = 0;
        for id in ids {
            let from = arrived.get(&id).copied().unwrap_or(start).max(start);
            let to = died_at.get(&id).map(|d| d.1).unwrap_or(end);
            if to.saturating_sub(from) < MIN_DAYS * TICKS_PER_DAY {
                continue;
            }
            people += 1;
            let bio = hf_sim::view::biography::biography(&s.world, &s.chronicle, id)?;
            lines_total += bio.len() as u64;
            longest = longest.max(bio.len());
            if bio.len() <= PAGE {
                fits += 1;
            }
            let have: BTreeSet<i64> = bio.iter().map(|l| l.history_id).collect();
            let lost: Vec<&(i64, &str)> = want
                .get(&id)
                .map(|v| v.iter().filter(|(h, _)| !have.contains(h)).collect())
                .unwrap_or_default();
            if lost.is_empty() {
                keep_all += 1;
            } else {
                missing_total += lost.len() as u64;
                if shown < 5 {
                    shown += 1;
                    let sev: Vec<i64> = lost
                        .iter()
                        .map(|(h, _)| {
                            s.chronicle
                                .conn
                                .query_row(
                                    "SELECT severity FROM real_history WHERE id = ?1",
                                    [h],
                                    |r| r.get(0),
                                )
                                .unwrap_or(-1)
                        })
                        .collect();
                    let who = s
                        .world
                        .agents
                        .iter()
                        .find(|x| x.id == id)
                        .map(|x| (x.name.clone(), x.species.clone()));
                    println!("  seed {seed} person {} {who:?}: missing {lost:?} (row severities {sev:?})", id.0);
                }
            }
        }
        let pct = |n: u64| {
            if people == 0 {
                0.0
            } else {
                100.0 * n as f64 / people as f64
            }
        };
        println!(
            "seed {seed}: {days} days, {people} colonists of {MIN_DAYS}+ days, {:.0}% within {PAGE} lines (mean {:.1}, longest {longest}), {:.0}% keep every listed event",
            pct(fits),
            if people == 0 { 0.0 } else { lines_total as f64 / people as f64 },
            pct(keep_all)
        );
    }
    if missing_total > 0 {
        std::process::exit(1);
    }
    Ok(())
}
