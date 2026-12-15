//! Short, witnessed sequences for the watcher. Only an explicit event reference
//! licenses causal language. A shared subject is evidence of chronology alone.
use super::{causes, history, known, narrate};
use crate::{
    agents::Species,
    chronicle::Chronicle,
    events::{Event, EventKind as K, Severity},
    ids::{AgentId, EventId},
    time::TICKS_PER_DAY,
    World,
};
use anyhow::Result;
use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub struct Beat {
    pub history_id: i64,
    pub event_id: EventId,
    pub tick: u64,
    pub when: String,
    pub line: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Story {
    pub title: &'static str,
    pub beats: Vec<Beat>,
}

struct Row {
    id: i64,
    event: Event,
    minor: bool,
}

// The clock, not insertion order, determines chronology. Keep this query
// independent of focus so an intermediary's earlier experience can be shown.
fn recent(w: &World, c: &Chronicle, to: i64) -> Result<Vec<Row>> {
    let mut stmt = c.conn.prepare(&format!(
        "SELECT id, event_id, tick, severity, detail FROM real_history
         WHERE tick BETWEEN ?1 AND ?2 AND severity >= ?3 {}
         ORDER BY tick DESC, id DESC LIMIT 768",
        known::rows_told_sql(w)
    ))?;
    let start = (to.saturating_sub(3 * TICKS_PER_DAY as i64)).max(w.meta.epoch as i64);
    let mut rows = stmt.query(rusqlite::params![start, to, Severity::Minor as i64])?;
    let mut result = vec![];
    while let Some(row) = rows.next()? {
        let id = row.get(0)?;
        let Some(mut event) = history::event_from_row(id, row.get(2)?, &row.get::<_, String>(4)?)
        else {
            continue;
        };
        // history IDs are SQLite row IDs. The simulation's cause and origin
        // fields instead refer to event IDs, including after a save reload.
        event.id = EventId(row.get(1)?);
        if !known::told(w, &event) {
            continue;
        }
        if let K::AccountTold { dead, .. } | K::BrokeTheNews { dead, .. } = &event.kind {
            if known::is_unfound(w, *dead) {
                continue;
            }
        }
        result.push(Row {
            id,
            event,
            minor: row.get::<_, i64>(3)? == Severity::Minor as i64,
        });
    }
    Ok(result)
}

fn lesson(k: &K) -> Option<(AgentId, AgentId, &str)> {
    match k {
        K::LearnedByWatching {
            agent,
            from,
            technique,
        } => Some((*from, *agent, technique)),
        K::Taught {
            teacher,
            pupil,
            craft,
        } => Some((*teacher, *pupil, craft)),
        _ => None,
    }
}

fn telling(k: &K) -> Option<(AgentId, &str)> {
    match k {
        K::TaleTold {
            teller, version, ..
        } => Some((*teller, version)),
        K::HearthTale { teller, what, .. } => Some((*teller, what.strip_prefix("the tale that ")?)),
        _ => None,
    }
}

// Rows are newest first. Never infer a link merely from proximity, a name,
// the current relationship, or a similarity between rendered sentences.
fn previous(rows: &[Row], i: usize) -> Option<(&'static str, usize)> {
    let now = &rows[i].event;
    let older = || rows.iter().enumerate().skip(i + 1);
    if let Some(cause) = causes::cause_of(&now.kind) {
        let (j, _) = older().find(|(_, r)| r.event.id == cause)?;
        return Some(("Cause and consequence", j));
    }
    let first = |matches: &dyn Fn(&K) -> bool| {
        older()
            .find(|(_, r)| r.event.tick < now.tick && matches(&r.event.kind))
            .map(|(j, _)| j)
    };
    if let Some((teacher, pupil, craft)) = lesson(&now.kind) {
        if teacher == pupil || craft.trim().is_empty() {
            return None;
        }
        let j =
            first(&|k| lesson(k).is_some_and(|(a, b, s)| b == teacher && a != b && s == craft))?;
        return Some(("A skill passes on", j));
    }
    if let Some((teller, words)) = telling(&now.kind) {
        if words.trim().is_empty() {
            return None;
        }
        let j = first(&|k| match k {
            K::RuinWondered { agent, guess, .. } => *agent == teller && guess == words,
            K::TaleBrought { agent, version, .. } => *agent == teller && version == words,
            K::TaleTold {
                listener, version, ..
            } => *listener == teller && version == words,
            K::HearthTale { listeners, .. } => {
                listeners.contains(&teller) && telling(k).is_some_and(|(_, s)| s == words)
            }
            _ => false,
        })?;
        return Some(("A tale travels", j));
    }
    match &now.kind {
        K::Judged { of, what, .. } if !what.trim().is_empty() => {
            let j = first(&|k| {
                matches!(k, K::Accused { of: accused, what: charge, .. }
                    if accused == of && charge == what)
            })?;
            Some(("Accusation and judgement", j))
        }
        K::Healed { agent, part } if !part.trim().is_empty() => {
            let j = first(&|k| {
                matches!(k, K::Wounded { agent: a, part: b, .. } | K::Healed { agent: a, part: b }
                    if a == agent && b == part)
            })?;
            matches!(rows[j].event.kind, K::Wounded { .. }).then_some(("A wound heals", j))
        }
        K::Tended { patient, .. } => {
            // Tending records a patient, not a diagnosis. Stop at recovery
            // and never say the healer treated or cured a particular illness.
            let j = first(&|k| illness_change(k, *patient))?;
            matches!(rows[j].event.kind, K::FellIll { .. }).then_some(("Illness and care", j))
        }
        K::Recovered { agent, what } => {
            let j = first(&|k| illness_change(k, *agent))?;
            let K::FellIll { what: onset, .. } = &rows[j].event.kind else {
                return None;
            };
            if onset != what || onset.trim().is_empty() {
                return None;
            }
            let care = first(&|k| matches!(k, K::Tended { patient, .. } if patient == agent))
                .filter(|&p| rows[p].event.tick > rows[j].event.tick);
            Some(("Illness and care", care.unwrap_or(j)))
        }
        _ => None,
    }
}

fn illness_change(kind: &K, id: AgentId) -> bool {
    matches!(kind, K::FellIll {agent, ..} | K::Recovered {agent, ..} if *agent == id)
}

/// The card can expand a displayed individual detail but never reopen a
/// folded group. Earlier context and minor records cannot start news.
pub(super) struct CardWindow {
    pub from: i64,
    pub singles: BTreeSet<i64>,
}

pub(super) fn select(
    w: &World,
    c: &Chronicle,
    to: i64,
    person: Option<AgentId>,
    window: Option<&CardWindow>,
) -> Result<Vec<Story>> {
    if let Some(id) = person {
        if known::is_unfound(w, id)
            || !w
                .agents
                .iter()
                .chain(&w.overworld.away)
                .any(|a| a.id == id && a.species == Species::Person)
        {
            return Ok(vec![]);
        }
    }
    let rows = recent(w, c, to)?;
    let mut candidates = vec![];
    for (i, row) in rows.iter().enumerate() {
        if window.is_some_and(|v| !v.singles.contains(&row.id)) {
            continue;
        }
        let Some((title, j)) = previous(&rows, i) else {
            continue;
        };
        let mut path = vec![j, i];
        if let Some((earlier, h)) = previous(&rows, j) {
            if title == earlier {
                path.insert(0, h);
            }
        }
        if window.is_some_and(|v| {
            path.iter().any(|&n| {
                let r = &rows[n];
                !r.minor && r.event.tick as i64 > v.from && !v.singles.contains(&r.id)
            })
        }) {
            continue;
        }
        // A listener can become the next teller. Prefer their own actions
        // over merely sitting in an audience, then keep newest first.
        let mut audience_only = false;
        if let Some(id) = person {
            let mut involved = false;
            for &n in &path {
                let event = &rows[n].event;
                if matches!(&event.kind, K::HearthTale { teller, listeners, .. }
                    if *teller != id && listeners.contains(&id))
                {
                    audience_only = true;
                } else if event.participants().contains(&id) {
                    involved = true;
                }
            }
            if !involved && !audience_only {
                continue;
            }
            audience_only = !involved;
        }
        candidates.push((audience_only, title, path));
    }
    candidates.sort_by_key(|&(audience_only, _, _)| audience_only);
    let mut used = BTreeSet::new();
    let mut out = vec![];
    for (_, title, path) in candidates {
        if path.iter().any(|n| used.contains(n)) {
            continue;
        }
        let beats = path
            .iter()
            .map(|&n| {
                let r = &rows[n];
                Beat {
                    history_id: r.id,
                    event_id: r.event.id,
                    tick: r.event.tick,
                    when: history::when(w, r.event.tick),
                    line: narrate::line(w, &r.event),
                }
            })
            .collect();
        out.push(Story { title, beats });
        used.extend(path);
        if window.is_some() || out.len() == 2 {
            break;
        }
    }
    Ok(out)
}

/// Two recent, non-overlapping sequences on the character sheet.
pub fn for_person(w: &World, c: &Chronicle, id: AgentId) -> Result<Vec<Story>> {
    select(w, c, w.tick() as i64, Some(id), None)
}
