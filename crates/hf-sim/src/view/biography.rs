//! #1453: a person's life as the chronicle has it, without the routine. `history::story_of`
//! returns every row naming them (thousands for an old hand: talk, nightly suspicions); this
//! keeps the rows that make a life: everything Notable or above, plus the few minor kinds
//! that mark one (the first of each role taken, a craft learned, a ring given). Every line is
//! narrated from a recorded `real_history` row, never invented (D9).

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;

use crate::agents::Parted;
use crate::chronicle::Chronicle;
use crate::events::{Event, EventKind, Severity};
use crate::ids::AgentId;
use crate::view::fold;
use crate::world_state::World;

const PAGE_LINES: usize = 60;

#[derive(Clone, Debug, PartialEq)]
pub struct BioLine {
    /// The `real_history` row this line is told from.
    pub history_id: i64,
    pub tick: u64,
    pub line: String,
    /// Other representative rows summarized here in a long life. Their full
    /// entries remain in History.
    pub related_history_ids: Vec<i64>,
}

/// The story of `agent`, oldest first: rows of Notable severity or above, plus the first
/// `RoleTaken` of each role, a craft learned (taught, watched, or worked out) and a ring given.
pub fn biography(w: &World, c: &Chronicle, agent: AgentId) -> Result<Vec<BioLine>> {
    let mut st = c.conn.prepare_cached(
        "SELECT r.id, r.tick, r.severity, r.detail FROM real_history r \
         JOIN entity_ref e ON e.history_id = r.id \
         WHERE e.entity_kind = 'agent' AND e.entity_id = ?1 ORDER BY r.tick, r.id",
    )?;
    let rows = st
        .query_map(rusqlite::params![agent.0 as i64], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)? as u64,
                r.get::<_, i64>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut roles: Vec<String> = Vec::new();
    let mut kept = Vec::new();
    let mut own_death = None;
    for (id, tick, severity, detail) in rows {
        let Some(e) = crate::view::history::event_from_row(id, tick, &detail) else {
            continue;
        };
        let marks_a_life = match &e.kind {
            EventKind::Died { agent: who, .. } if *who == agent => {
                own_death.get_or_insert((tick, id));
                true
            }
            EventKind::RoleTaken { role, .. } => {
                let first = !roles.contains(role);
                if first {
                    roles.push(role.clone());
                }
                first
            }
            EventKind::Taught { pupil, .. } => *pupil == agent,
            EventKind::LearnedByWatching { agent: a, .. } => *a == agent,
            EventKind::CraftTried { success, .. } => *success,
            EventKind::GaveRing { .. } => true,
            _ => false,
        };
        if severity >= Severity::Notable as i64 || marks_a_life {
            kept.push((id, tick, e));
        }
    }
    let losses = partner_deaths(w, c, agent, own_death)?;
    if !losses.is_empty() {
        kept.extend(losses);
        kept.sort_unstable_by_key(|(id, tick, _)| (*tick, *id));
        kept.dedup_by_key(|(id, _, _)| *id);
    }
    // OST-137: a thing told over and over is one line with a count and its span, keeping the
    // first row's history id (`view::fold`, the same rule the feed and History use).
    Ok(page(&kept, fold::fold(&kept, w)))
}

/// When the ordinary exact-repeat fold is not enough, summarize further
/// entries of a recurring kind. Keep as much detail as fits, and never
/// group life milestones or silently lop entries off the end.
fn page(kept: &[(i64, u64, Event)], folded: Vec<fold::Folded>) -> Vec<BioLine> {
    let mut groups = Vec::new();
    if folded.len() > PAGE_LINES {
        let by_id: BTreeMap<_, _> = kept.iter().map(|(id, _, e)| (*id, e)).collect();
        let mut by_kind = BTreeMap::<_, Vec<usize>>::new();
        for (i, line) in folded.iter().enumerate() {
            let e = by_id[&line.first_id];
            if let Some(priority) = fold_priority(&e.kind) {
                by_kind
                    .entry((priority, e.kind_name()))
                    .or_default()
                    .push(i);
            }
        }
        groups.extend(by_kind.into_iter().filter(|(_, group)| group.len() > 1));
        groups.sort_unstable_by_key(|((priority, kind), ids)| {
            (*priority, std::cmp::Reverse(ids.len()), *kind)
        });
    }

    let mut remaining = folded.len();
    let mut omitted_into_summary = BTreeSet::new();
    let mut summary = BTreeMap::new();
    for (_, group) in groups {
        if remaining <= PAGE_LINES {
            break;
        }
        let take = (remaining - PAGE_LINES).min(group.len() - 1);
        let (first, rest) = (group[0], &group[1..=take]);
        let last = group[..=take]
            .iter()
            .map(|&i| folded[i].last_tick)
            .max()
            .unwrap();
        let count = rest
            .iter()
            .map(|&i| u64::from(folded[i].count))
            .sum::<u64>();
        let ids = rest.iter().map(|&i| folded[i].first_id).collect();
        summary.insert(first, (count, last - folded[first].first_tick, ids));
        omitted_into_summary.extend(rest.iter().copied());
        remaining -= rest.len();
    }
    folded
        .into_iter()
        .enumerate()
        .filter(|(i, _)| !omitted_into_summary.contains(i))
        .map(|(i, f)| {
            let mut line = f.line;
            let related_history_ids = if let Some((count, span, ids)) = summary.remove(&i) {
                line.push_str(&format!(
                    " (+{count} more {} of this kind{})",
                    if count == 1 { "entry" } else { "entries" },
                    fold::span(span)
                ));
                ids
            } else {
                Vec::new()
            };
            BioLine {
                history_id: f.first_id,
                tick: f.first_tick,
                line,
                related_history_ids,
            }
        })
        .collect()
}

fn fold_priority(kind: &EventKind) -> Option<u8> {
    use EventKind::*;
    Some(match kind {
        Arrived { .. }
        | Born { .. }
        | Died { .. }
        | Paired { .. }
        | RoleTaken { .. }
        | GaveRing { .. } => return None,
        HearthTale { .. }
        | Observance { .. }
        | SharedDream { .. }
        | Chose { .. }
        | Suspected { .. }
        | Talked { .. } => 0,
        _ => 1,
    })
}

/// Recover a partner's actual death row for existing saves. A historical pairing by
/// itself is not evidence that the two were still partners at the death.
fn partner_deaths(
    w: &World,
    c: &Chronicle,
    agent: AgentId,
    own_death: Option<(u64, i64)>,
) -> Result<Vec<(i64, u64, Event)>> {
    let mut endings = BTreeSet::new();
    for who in w.agents.iter().chain(&w.overworld.away) {
        if who.id == agent {
            endings.extend(
                who.former.iter().filter_map(|&(other, tick, how)| {
                    (how == Parted::Died).then_some((tick, other))
                }),
            );
        } else if !who.alive {
            // The dead person's matching record can outlive the survivor's six-entry list.
            endings.extend(who.former.iter().filter_map(|&(other, tick, how)| {
                (other == agent && how == Parted::Died).then_some((tick, who.id))
            }));
        }
    }
    if endings.is_empty() {
        return Ok(Vec::new());
    }
    let mut st = c.conn.prepare_cached(
        "SELECT r.id, r.detail FROM real_history r JOIN entity_ref e ON e.history_id = r.id \
         WHERE e.entity_kind = 'agent' AND e.entity_id = ?1 AND r.kind = 'died' AND r.tick = ?2",
    )?;
    let mut lost = Vec::new();
    for (tick, partner) in endings {
        for row in st.query_map(rusqlite::params![partner.0 as i64, tick as i64], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })? {
            let (id, detail) = row?;
            if own_death.is_some_and(|own| (tick, id) >= own) {
                continue;
            }
            let Some(e) = crate::view::history::event_from_row(id, tick, &detail) else {
                continue;
            };
            if matches!(e.kind, EventKind::Died { agent, .. } if agent == partner) {
                lost.push((id, tick, e));
            }
        }
    }
    Ok(lost)
}
