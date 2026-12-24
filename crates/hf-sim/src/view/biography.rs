//! #1453: a person's life as the chronicle has it, without the routine. `history::story_of`
//! returns every row naming them (thousands for an old hand: talk, nightly suspicions); this
//! keeps the rows that make a life: everything Notable or above, plus the few minor kinds
//! that mark one (the first of each role taken, a craft learned, a ring given). Every line is
//! narrated from a recorded `real_history` row, never invented (D9).
//!
//! OST-138: `chapters` groups those lines by territory year (`history::Era::year`), each headed by
//! the year's biggest recorded change; the last chapter ends with the death and its rite's
//! outcome, or "Still living." while no death is recorded. See `docs/REFERENCE.md` ("A life
//! story in chapters").

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use rusqlite::OptionalExtension;

use crate::agents::Parted;
use crate::chronicle::Chronicle;
use crate::events::{Event, EventKind, Severity};
use crate::ids::AgentId;
use crate::time::TICKS_PER_YEAR;
use crate::view::fold;
use crate::world_state::World;

const PAGE_LINES: usize = 60;
const STILL_LIVING: &str = "Still living.";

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

/// One territory year of a life story (OST-138), headed by the year's biggest recorded change.
#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    /// Territory year, as `history::Era::year` counts it: 0 is Year 1, -1 the year before the
    /// portal.
    pub year: i64,
    /// "<year label> · <heading>" (for example "Year 2 · Paired"), or just "<year label>" when
    /// the year's lines hold no milestone.
    pub title: String,
    /// This chapter's lines, oldest first. A dead person's last chapter holds their whole death
    /// year and every line recorded after it (the rite and its outcome), even across New Year.
    pub lines: Vec<BioLine>,
    /// `Some("Still living.")` on the last chapter while neither the record nor the world holds
    /// a death for the person; `None` once a death is recorded (or if the death row is missing).
    pub closing: Option<&'static str>,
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

/// `biography` grouped into titled chapters in life order (OST-138).
pub fn life_chapters(w: &World, c: &Chronicle, agent: AgentId) -> Result<Vec<Chapter>> {
    let lines = biography(w, c, agent)?;
    chapters(&lines, w, c, agent)
}

/// Candidate chapter heading order: heaviest rank first (`Reverse`), then earliest `(tick, id)`.
type TitleKey = (Reverse<u8>, u64, i64);

/// Group biography `lines` by territory year, oldest year first, each headed by its biggest
/// recorded change (OST-138).
///
/// Title rule, heaviest first: their own death ("Died"), their arrival or birth ("Arrived" /
/// "Born"), a pairing ("Paired"), a child born to or fostered by them ("A child"), a partner's
/// recorded death ("A loss"), their first taking up a role ("A role"), a personal trouble
/// ("A trouble"). A tie goes to the earliest row; a year with lines but no milestone keeps the
/// plain year label ("Year 3"). Their whole death year and every line after it close the final
/// chapter, so earlier events in the year of death and a rite held after New Year still close
/// the death chapter. Missing or unreadable rows never invent a heading.
pub fn chapters(
    lines: &[BioLine],
    w: &World,
    c: &Chronicle,
    agent: AgentId,
) -> Result<Vec<Chapter>> {
    let mut st = c
        .conn
        .prepare_cached("SELECT detail FROM real_history WHERE id = ?1")?;
    let mut ordered: Vec<(&BioLine, i64, Option<Heading>)> = Vec::with_capacity(lines.len());
    for line in lines {
        let heading = st
            .query_row([line.history_id], |r| r.get::<_, String>(0))
            .optional()?
            .and_then(|detail| {
                crate::view::history::event_from_row(line.history_id, line.tick, &detail)
            })
            .and_then(|e| heading_of(&e.kind, agent));
        ordered.push((line, territory_year(w.meta.epoch, line.tick), heading));
    }
    ordered.sort_unstable_by_key(|(line, _, _)| (line.tick, line.history_id));

    let death_year = ordered
        .iter()
        .find(|(_, _, h)| *h == Some(Heading::Died))
        .map(|(_, year, _)| *year);
    let mut out: Vec<Chapter> = Vec::new();
    let mut i = 0;
    while i < ordered.len() {
        let year = ordered[i].1;
        if Some(year) == death_year {
            break;
        }
        let mut best: Option<(TitleKey, Heading)> = None;
        let mut chapter_lines = Vec::new();
        while i < ordered.len() && ordered[i].1 == year {
            let (line, _, heading) = ordered[i];
            if let Some(h) = heading {
                let key = (Reverse(h.rank()), line.tick, line.history_id);
                if best.as_ref().is_none_or(|(k, _)| key < *k) {
                    best = Some((key, h));
                }
            }
            chapter_lines.push(line.clone());
            i += 1;
        }
        let label = crate::view::history::era_label(year);
        let title = match best {
            Some((_, h)) => format!("{label} · {}", h.label()),
            None => label,
        };
        out.push(Chapter {
            year,
            title,
            lines: chapter_lines,
            closing: None,
        });
    }
    if let Some(year) = death_year {
        out.push(Chapter {
            year,
            title: format!("{} · Died", crate::view::history::era_label(year)),
            lines: ordered[i..]
                .iter()
                .map(|(line, _, _)| (*line).clone())
                .collect(),
            closing: None,
        });
        return Ok(out);
    }

    let known_dead = w
        .agents
        .iter()
        .chain(&w.overworld.away)
        .find(|a| a.id == agent)
        .is_some_and(|a| !a.alive);
    if !known_dead {
        if let Some(last) = out.last_mut() {
            last.closing = Some(STILL_LIVING);
        } else {
            let year = (w.since_arrival() / TICKS_PER_YEAR) as i64;
            out.push(Chapter {
                year,
                title: format!("{} · Still living", crate::view::history::era_label(year)),
                lines: Vec::new(),
                closing: Some(STILL_LIVING),
            });
        }
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Heading {
    Trouble,
    Role,
    Loss,
    Child,
    Paired,
    Origin(&'static str),
    Died,
}

impl Heading {
    fn rank(self) -> u8 {
        match self {
            Heading::Trouble => 1,
            Heading::Role => 2,
            Heading::Loss => 3,
            Heading::Child => 4,
            Heading::Paired => 5,
            Heading::Origin(_) => 6,
            Heading::Died => 7,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Heading::Trouble => "A trouble",
            Heading::Role => "A role",
            Heading::Loss => "A loss",
            Heading::Child => "A child",
            Heading::Paired => "Paired",
            Heading::Origin(word) => word,
            Heading::Died => "Died",
        }
    }
}

fn heading_of(kind: &EventKind, agent: AgentId) -> Option<Heading> {
    use EventKind as K;
    match kind {
        K::Died { agent: who, .. } => Some(if *who == agent {
            Heading::Died
        } else {
            // `biography` admits another person's death only for a partner who died with them.
            Heading::Loss
        }),
        K::Arrived { agent: who, .. } if *who == agent => Some(Heading::Origin("Arrived")),
        K::Born {
            agent: who,
            mother,
            father,
        } => {
            if *who == agent {
                Some(Heading::Origin("Born"))
            } else if *mother == agent || *father == Some(agent) {
                Some(Heading::Child)
            } else {
                None
            }
        }
        K::Fostered { child, by, .. } if *by == agent && *child != agent => Some(Heading::Child),
        K::Paired { a, b } if *a == agent || *b == agent => Some(Heading::Paired),
        K::RoleTaken { agent: who, .. } if *who == agent => Some(Heading::Role),
        k if is_trouble(k, agent) => Some(Heading::Trouble),
        _ => None,
    }
}

fn is_trouble(kind: &EventKind, agent: AgentId) -> bool {
    use EventKind as K;
    match kind {
        K::Starving { agent: who }
        | K::Parched { agent: who }
        | K::Exhausted { agent: who }
        | K::Wounded { agent: who, .. }
        | K::FellIll { agent: who, .. }
        | K::Ailing { agent: who, .. }
        | K::Broke { agent: who, .. }
        | K::PlanFailed { agent: who, .. }
        | K::Captured { agent: who, .. }
        | K::Held { agent: who }
        | K::Exiled { agent: who, .. }
        | K::Left { agent: who }
        | K::TurnedAway { agent: who, .. }
        | K::WouldNotStay { agent: who, .. }
        | K::Cursed { agent: who, .. }
        | K::Missing { agent: who }
        | K::TurnedToStone { agent: who, .. }
        | K::Possessed { agent: who, .. }
        | K::ToolBroke { agent: who, .. }
        | K::LimbTaken { agent: who, .. }
        | K::CaveIn { agent: who, .. }
        | K::VerminBite { agent: who, .. }
        | K::Festered { agent: who, .. }
        | K::Weakened { agent: who, .. }
        | K::SickenedWeak { agent: who, .. }
        | K::WoundFestered { agent: who, .. }
        | K::TakenBelow { agent: who, .. }
        | K::Maiming { agent: who, .. }
        | K::WentThroughIce { agent: who, .. }
        | K::CameToFear { agent: who, .. }
        | K::Torn { agent: who, .. }
        | K::Restless { agent: who }
        | K::LeftUnrested { agent: who, .. }
        | K::CraftTried {
            agent: who,
            success: false,
            ..
        } => *who == agent,
        K::Attacked { agent: who, .. }
        | K::Suspected { of: who, .. }
        | K::WidelySuspected { of: who, .. }
        | K::Accused { of: who, .. }
        | K::Judged { of: who, .. }
        | K::Bitten { of: who, .. }
        | K::GhostSeen { of: who, .. }
        | K::Killing { agent: who, .. }
        | K::SocietyFormed { against: who, .. }
        | K::DeepPact { against: who, .. }
        | K::LetIn { against: who, .. }
        | K::SocietyExposed { against: who, .. }
        | K::MeetingSeen { against: who, .. } => *who == agent,
        K::Quarrelled { a, b } | K::Fought { a, b } | K::Feud { a, b } => {
            *a == agent || *b == agent
        }
        K::Collapse { by, hurt, .. } => *by == agent || hurt.contains(&agent),
        K::RoofFell { hurt, .. } | K::UpperFloorFell { hurt, .. } => hurt.contains(&agent),
        _ => false,
    }
}

/// The territory year of `tick`, matching `history::eras`: 0 is Year 1; below the epoch,
/// -1 - n is n whole years before the portal.
fn territory_year(epoch: u64, tick: u64) -> i64 {
    if tick < epoch {
        let back = (epoch - tick) / TICKS_PER_YEAR;
        -1 - back.min((i64::MAX - 1) as u64) as i64
    } else {
        ((tick - epoch) / TICKS_PER_YEAR).min(i64::MAX as u64) as i64
    }
}
