//! #1453: a person's life as the chronicle has it, without the routine. `history::story_of`
//! returns every row naming them (thousands for an old hand: talk, nightly suspicions); this
//! keeps the rows that make a life: everything Notable or above, plus the few minor kinds
//! that mark one (the first of each role taken, a craft learned, a ring given). Every line is
//! narrated from a recorded `real_history` row, never invented (D9).

use std::collections::BTreeSet;

use anyhow::Result;

use crate::agents::Parted;
use crate::chronicle::Chronicle;
use crate::events::{Event, EventKind, Severity};
use crate::ids::AgentId;
use crate::world_state::World;

#[derive(Clone, Debug, PartialEq)]
pub struct BioLine {
    /// The `real_history` row this line is told from.
    pub history_id: i64,
    pub tick: u64,
    pub line: String,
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
    Ok(crate::view::fold::fold(&kept, w)
        .into_iter()
        .map(|f| BioLine {
            history_id: f.first_id,
            tick: f.first_tick,
            line: f.line,
        })
        .collect())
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
