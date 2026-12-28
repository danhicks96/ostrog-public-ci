//! Evidence selected for the inspector. Reads the same snapshot for both people.
//! Chronicle queries run only when the viewer opens or refreshes Moments.

use crate::agents::Species;
use crate::aims::{self, AimKind, AimState};
use crate::chronicle::Chronicle;
use crate::ids::AgentId;
use crate::mind::knowledge::{Belief, Known};
use crate::view::{experience::teller_name, history, known, narrate};
use crate::World;
use std::cmp::Reverse;
use std::collections::BTreeSet;

fn person(w: &World, id: AgentId) -> Option<usize> {
    if known::is_unfound(w, id) {
        return None;
    }
    w.agents
        .iter()
        .position(|a| a.id == id && a.species == Species::Person)
}

pub fn ambitions(w: &World, i: usize) -> Vec<String> {
    let a = &w.agents[i];
    let who = |id| teller_name(w, id).unwrap_or("someone");
    a.aims
        .wants
        .iter()
        .chain(a.aims.done.iter().rev().take(3))
        .map(|aim| {
            let goal = match aim.kind {
                AimKind::NearFamily(at) => format!("Sleep near family at {at}"),
                AimKind::Household => "Have a sheltered place of their own".into(),
                AimKind::GatheringPlace => "Establish a shared hearth".into(),
                AimKind::Revisit(at) => format!("Visit the old camp at {at}"),
                AimKind::Carve => "Carve something beautiful".into(),
                AimKind::EarnRole => "Earn a role through regular work".into(),
                AimKind::OwnBed => "A bed of their own".to_owned(),
                AimKind::Win(id) => format!("Grow closer to {}", who(id)),
                AimKind::GetEven(id) => format!("Settle a grievance with {}", who(id)),
                AimKind::SecureFood => "Keep food in reserve".to_owned(),
                AimKind::Belong => "Find a place in the community".to_owned(),
                AimKind::CareFor(id) => format!("Look after {}", who(id)),
                AimKind::Reconcile(id) => format!("Make peace with {}", who(id)),
                AimKind::Train(_) => "Train a successor".to_owned(),
                AimKind::Master(skill) => format!("Master {skill:?}"),
                AimKind::Finish(id) => w
                    .designations
                    .iter()
                    .find(|d| d.id == id)
                    .map(|d| format!("Finish {} at {}", d.label(), d.pos))
                    .unwrap_or_else(|| format!("Finish work on order #{}", id.0)),
                AimKind::Understand(id) => {
                    format!("Study {} (#{})", known::describe(w, &Known::Item(id)), id.0)
                }
                AimKind::MakeFine(skill) => format!(
                    "Make something fine through {}",
                    format!("{skill:?}").to_lowercase()
                ),
            };
            let since = history::when(w, aim.since);
            if aim.state == AimState::Active {
                let fraction = aims::progress(w, i, aim);
                let progress = match aim.kind {
                    AimKind::GetEven(_) | AimKind::Reconcile(_) if fraction == 0. => {
                        "unresolved".to_owned()
                    }
                    AimKind::Train(n) => format!("{} of {n} lessons taught", a.cooperation.taught),
                    _ => format!("{:.0}% progress", 100. * fraction),
                };
                format!(
                    "{goal} · {progress}\n  Since {since}, due {}",
                    history::when(w, aim.deadline)
                )
            } else {
                format!("{goal} · {} (began {since})", aim.state.name())
            }
        })
        .collect()
}

fn visible(w: &World, k: Known) -> bool {
    !matches!(k, Known::Agent(id) if known::is_unfound(w,id))
}

/// Never substitute a target's live position, or infer a source from confidence.
fn recollection(w: &World, i: usize, k: Known, b: &Belief) -> String {
    let source = crate::experience::source(w, i, k)
        .and_then(|id| teller_name(w, id))
        .map(|name| format!(" · reported by {name}"))
        .unwrap_or_default();
    let confidence = crate::experience::confidence(w, k, b);
    let detail = match k {
        Known::Water(_) => match b.tag {
            crate::floods::TAG_WATER_FRESH => "fresh ",
            crate::floods::TAG_WATER_FOUL => "foul ",
            crate::floods::TAG_WATER_SALT => "salt ",
            crate::floods::TAG_WATER_BRACKISH => "brackish ",
            _ => "",
        },
        Known::Crossing(_) => match b.tag {
            crate::mind::knowledge::CROSSING_CALM => "calm ",
            crate::mind::knowledge::CROSSING_RISING => "rising ",
            crate::mind::knowledge::CROSSING_DANGEROUS => "in spate ",
            _ => "",
        },
        _ => "",
    };
    format!(
        "{detail}({}, {}, z{}) · {:.0}% · {}{source}",
        b.pos.x,
        b.pos.y,
        b.pos.z,
        confidence * 100.,
        history::when(w, b.seen_tick)
    )
}

pub fn remembered(w: &World, i: usize) -> Vec<String> {
    let mut recent: Vec<_> = w.agents[i]
        .knowledge
        .map
        .iter()
        .filter(|(k, _)| visible(w, **k))
        .collect();
    recent.sort_by_key(|(_, b)| Reverse(b.seen_tick));
    recent
        .into_iter()
        .take(12)
        .map(|(k, b)| format!("{} {}", known::describe(w, k), recollection(w, i, *k, b)))
        .collect()
}

/// Compare by identity. Prefer conflicting sightings, then other differences, then one-sided
/// entries. Omission from memory makes no claim about whether the thing still exists.
pub fn compare(w: &World, selected: AgentId, pinned: AgentId) -> Vec<String> {
    let (Some(i), Some(j)) = (person(w, selected), person(w, pinned)) else {
        return vec!["One of them is no longer here.".into()];
    };
    let a = &w.agents[i];
    let b = &w.agents[j];
    if i == j {
        return vec![format!(
            "{} pinned. Select someone else to compare memories.",
            a.name
        )];
    }
    let keys: BTreeSet<_> = a
        .knowledge
        .map
        .keys()
        .chain(b.knowledge.map.keys())
        .copied()
        .filter(|&k| visible(w, k))
        .collect();
    let mut rows = Vec::new();
    for k in keys {
        let left = a.knowledge.get(k);
        let right = b.knowledge.get(k);
        let rank = match (left, right) {
            (Some(l), Some(r)) if l.pos != r.pos || l.tag != r.tag => 0,
            (Some(l), Some(r))
                if l.seen_tick != r.seen_tick
                    || crate::experience::confidence(w, k, l)
                        != crate::experience::confidence(w, k, r)
                    || crate::experience::source(w, i, k) != crate::experience::source(w, j, k) =>
            {
                1
            }
            (Some(_), Some(_)) => continue,
            _ => 2,
        };
        let last = left
            .into_iter()
            .chain(right)
            .map(|e| e.seen_tick)
            .max()
            .unwrap_or_default();
        rows.push((rank, Reverse(last), k));
    }
    rows.sort_unstable();
    if rows.is_empty() {
        return vec![format!(
            "{} and {} have no differing sightings on record.",
            a.name, b.name
        )];
    }
    let mut lines = vec![format!(
        "{} and {} · {} differences",
        a.name,
        b.name,
        rows.len()
    )];
    for (_, _, k) in rows.into_iter().take(5) {
        let entry = |idx: usize| {
            w.agents[idx]
                .knowledge
                .get(k)
                .map(|r| recollection(w, idx, k, r))
                .unwrap_or_else(|| "no record".into())
        };
        lines.push(format!(
            "{}\n  {}  {}\n  {}  {}",
            known::describe(w, &k),
            a.name,
            entry(i),
            b.name,
            entry(j)
        ));
    }
    lines
}

/// Newest eight public records plus older recorded causes or lessons. Highlight kinds absent
/// from the preceding 24 public records. Never infer causation from proximity in time.
pub fn moments(w: &World, c: &Chronicle, id: AgentId) -> anyhow::Result<Vec<String>> {
    if person(w, id).is_none() {
        return Ok(Vec::new());
    }
    let mut st = c.conn.prepare_cached(
        "SELECT r.id,r.tick,r.detail FROM entity_ref e JOIN real_history r ON r.id=e.history_id \
         WHERE e.entity_kind='agent' AND e.entity_id=?1 AND r.tick>=?2 ORDER BY e.rowid DESC LIMIT 64"
    )?;
    let mut records = Vec::new();
    let mut rows = st.query(rusqlite::params![id.0, w.meta.epoch])?;
    while let Some(r) = rows.next()? {
        let hid = r.get::<_, i64>(0)?;
        let tick = r.get::<_, u64>(1)?;
        let Some(event) = history::event_from_row(hid, tick, &r.get::<_, String>(2)?) else {
            continue;
        };
        if !known::told(w, &event) || records.last().is_some_and(|(prev, _)| *prev == hid) {
            continue;
        }
        records.push((hid, event));
        if records.len() == 32 {
            break;
        }
    }
    let mut lines = Vec::new();
    for (n, (hid, e)) in records.iter().enumerate() {
        let linked = super::causes::cause_of(&e.kind).is_some();
        if n >= 8
            && !linked
            && !matches!(
                e.kind,
                crate::events::EventKind::Taught { .. }
                    | crate::events::EventKind::LearnedByWatching { .. }
            )
        {
            continue;
        }
        let unusual = n + 24 < records.len()
            && records[n + 1..=n + 24]
                .iter()
                .all(|(_, prev)| prev.kind_name() != e.kind_name());
        let mut line = history::record_text(w, c, *hid, e.tick, &narrate::line(w, e));
        if unusual {
            line.push_str("  [color=#e8c78a]First of this kind in 25 records[/color]");
        }
        // Let the watcher change perspective without manufacturing a cause between
        // two events. A participant must still be available for inspection.
        let mut linked_people = BTreeSet::new();
        for other in e.participants() {
            if other != id && linked_people.insert(other) {
                if let Some(i) = person(w, other) {
                    let name = &w.agents[i].name;
                    line.push_str(&format!("  [url=inspect:{}]See {name}[/url]", other.0));
                }
            }
        }
        lines.push(line);
        if lines.len() == 12 {
            break;
        }
    }
    Ok(lines)
}
