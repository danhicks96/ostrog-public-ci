//! Headless audit for the Catch Up card (OST-013).
//!
//! Compares the player-facing folded `CatchUpCard` (at the Godot caller's 12-detail limit)
//! against an independent chronicle query of qualifying viewer-visible life events (`died`,
//! `born`, `paired`, `arrived`, `left` — excluding caravan departures) and checks both
//! displayed and pre-cap folded notable details for any event kind exceeding three lines.
//!
//! Read-only: changes no simulation state, saves or digests.

use std::collections::BTreeMap;

use anyhow::Result;
use serde::Serialize;

use crate::agents::Species;
use crate::chronicle::Chronicle;
use crate::events::EventKind;
use crate::ids::AgentId;
use crate::view::summary::{self, CatchUpCard, CatchUpDetail};
use crate::world_state::World;

/// The five life-event kinds that OST-013 requires Catch Up to represent by name.
/// A qualifying departure is `left`, never `caravan_left` or `caravan_formed`.
pub const QUALIFYING_KINDS: [&str; 5] = ["died", "born", "paired", "arrived", "left"];

/// Audit threshold for notable-detail lines of a single kind in one window.
/// Independent of the player-card cap, so the census can detect a regression.
pub const MAX_DETAILS_PER_KIND: usize = 3;

/// One qualifying chronicle row expected to appear by name on the Catch Up card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpectedEvent {
    pub history_id: i64,
    pub tick: u64,
    pub kind: String,
    /// Participant names derived independently of the rendered card.
    pub expected_names: Vec<String>,
    /// Participants absent from both live/away rosters and `known_names`.
    /// Never silently treated as named.
    pub unresolved_participants: Vec<AgentId>,
}

/// One qualifying event missing from the Catch Up card or missing a required participant name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MissingEvent {
    pub window_from: i64,
    pub window_to: i64,
    pub history_id: i64,
    pub tick: u64,
    pub kind: String,
    pub missing_names: Vec<String>,
    pub reason: String,
}

/// One event kind occupying more than `MAX_DETAILS_PER_KIND` lines in folded notable details.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct KindViolation {
    pub window_from: i64,
    pub window_to: i64,
    pub kind: String,
    pub count: usize,
}

/// Result of auditing a single `(from, to]` Catch Up window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowAudit {
    pub window_from: i64,
    pub window_to: i64,
    pub qualifying_events: usize,
    pub missing_events: Vec<MissingEvent>,
    /// Crowding violations among the displayed `card.details` (capped at `detail_limit`).
    pub displayed_kind_violations: Vec<KindViolation>,
    /// Crowding violations among the unbounded folded notable details before the display cap.
    pub pre_cap_kind_violations: Vec<KindViolation>,
}

impl WindowAudit {
    pub fn has_missing(&self) -> bool {
        !self.missing_events.is_empty()
    }
}

/// Snapshot all known person names currently in the live and away rosters into `known_names`.
/// Keeping an independent roster snapshot lets long runs verify expected names even if a person
/// later leaves both rosters.
pub fn record_roster_names(w: &World, known_names: &mut BTreeMap<AgentId, String>) {
    for a in w.agents.iter().chain(w.overworld.away.iter()) {
        if a.species == Species::Person {
            known_names.entry(a.id).or_insert_with(|| a.name.clone());
        }
    }
}

/// Resolve one participant's expected name independently of the rendered Catch Up card.
/// Returns `None` when the participant is absent from `known_names` and from both live and away
/// rosters, so callers never silently treat an absent roster record as named.
fn resolve_expected_name(
    w: &World,
    tick: u64,
    id: AgentId,
    known_names: &BTreeMap<AgentId, String>,
) -> Option<String> {
    if let Some(name) = known_names.get(&id) {
        return Some(name.clone());
    }
    let a = w
        .agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == id)?;
    if a.species != Species::Person && a.named_at.is_some_and(|t| tick < t) {
        Some(format!("{:?}", a.species).to_lowercase())
    } else {
        Some(a.name.clone())
    }
}

/// Required participant IDs for a qualifying life event.
fn qualifying_participants(kind: &EventKind) -> Vec<AgentId> {
    match kind {
        EventKind::Died { agent, .. }
        | EventKind::Born { agent, .. }
        | EventKind::Arrived { agent, .. }
        | EventKind::Left { agent } => vec![*agent],
        EventKind::Paired { a, b } => vec![*a, *b],
        _ => Vec::new(),
    }
}

/// Independently read qualifying, viewer-visible chronicle rows in `(from, to]`.
/// Uses `view::known::told` directly rather than relying on `summary`'s SQL filter.
pub fn expected_events(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    known_names: &BTreeMap<AgentId, String>,
) -> Result<Vec<ExpectedEvent>> {
    let list = QUALIFYING_KINDS
        .iter()
        .map(|k| format!("'{k}'"))
        .collect::<Vec<_>>()
        .join(",");
    let sql = format!(
        "SELECT id, tick, kind, detail FROM real_history \
         WHERE tick > ?1 AND tick <= ?2 AND kind IN ({list}) ORDER BY tick, id"
    );
    let mut st = c.conn.prepare(&sql)?;
    let rows = st
        .query_map(rusqlite::params![from, to], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)? as u64,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;

    let mut out = Vec::new();
    for (id, tick, kind, detail) in rows {
        let Some(event) = crate::view::history::event_from_row(id, tick, &detail) else {
            out.push(ExpectedEvent {
                history_id: id,
                tick,
                kind,
                expected_names: Vec::new(),
                unresolved_participants: Vec::new(),
            });
            continue;
        };
        if !crate::view::known::told(w, &event) {
            continue;
        }
        // An anonymous wild animal belongs to the detail census, not the named-change
        // census. Use the roster and the historical name resolved above independently of
        // the card. An absent roster entry still counts as unresolved, not as wildlife.
        if let EventKind::Died { agent, .. } = &event.kind {
            let animal = w
                .agents
                .iter()
                .chain(w.overworld.away.iter())
                .find(|a| a.id == *agent && a.species != Species::Person && a.kept.is_none());
            if animal.is_some()
                && resolve_expected_name(w, tick, *agent, known_names)
                    .and_then(|n| n.chars().next())
                    .is_some_and(char::is_lowercase)
            {
                continue;
            }
        }
        let mut expected_names = Vec::new();
        let mut unresolved_participants = Vec::new();
        for pid in qualifying_participants(&event.kind) {
            match resolve_expected_name(w, tick, pid, known_names) {
                Some(name) => expected_names.push(name),
                None => unresolved_participants.push(pid),
            }
        }
        out.push(ExpectedEvent {
            history_id: id,
            tick,
            kind,
            expected_names,
            unresolved_participants,
        });
    }
    Ok(out)
}

/// Resolve the chronicle `kind` of each folded `CatchUpDetail` line by its anchor `history_id`.
pub fn detail_kinds(c: &Chronicle, details: &[CatchUpDetail]) -> Result<Vec<String>> {
    let mut st = c
        .conn
        .prepare_cached("SELECT kind FROM real_history WHERE id = ?1")?;
    let mut kinds = Vec::with_capacity(details.len());
    for d in details {
        let kind: String = st.query_row([d.history_id], |r| r.get(0))?;
        kinds.push(kind);
    }
    Ok(kinds)
}

/// Check whether a narrated Catch Up change line corresponds to the given qualifying kind.
fn line_matches_kind(line: &str, kind: &str) -> bool {
    match kind {
        "died" => line.contains("died:"),
        "born" => line.contains("was born"),
        "paired" => line.contains("became partners"),
        "arrived" => line.contains("arrived."),
        "left" => crate::world::gen::Landform::ALL
            .iter()
            .any(|l| line.contains(&format!("left {}", l.place()))),
        _ => false,
    }
}

/// Word-boundary-aware name check so a short name cannot falsely match a prefix of a longer name.
fn line_names(line: &str, name: &str) -> bool {
    line_name_count(line, name) > 0
}

/// Count word-boundary occurrences of `name` in `line`. Counting (not just presence)
/// matters: one occurrence of a shared name must not satisfy two same-named partners.
fn line_name_count(line: &str, name: &str) -> usize {
    if name.is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut start = 0;
    while let Some(rel) = line[start..].find(name) {
        let idx = start + rel;
        let end = idx + name.len();
        let before_ok = idx == 0
            || !line[..idx]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric);
        let after_ok = end == line.len()
            || !line[end..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric);
        if before_ok && after_ok {
            count += 1;
        }
        start = idx + name.chars().next().map_or(1, char::len_utf8);
    }
    count
}

/// The text of a line in which a qualifying name must appear. For `born` lines only
/// the subject (before "was born") counts, so a mother named later in the line
/// ("{baby} was born to {mother}.") cannot stand in for the baby; every other kind
/// uses the whole line.
fn name_search_text<'a>(line: &'a str, kind: &str) -> &'a str {
    if kind == "born" {
        match line.find("was born") {
            Some(idx) => &line[..idx],
            None => line,
        }
    } else {
        line
    }
}

/// Expected names (with multiplicity) that are not credited often enough in `line`.
fn missing_names_in(line: &str, kind: &str, expected_names: &[String]) -> Vec<String> {
    let text = name_search_text(line, kind);
    let mut needed: BTreeMap<&str, usize> = BTreeMap::new();
    for name in expected_names {
        *needed.entry(name.as_str()).or_default() += 1;
    }
    let mut missing = Vec::new();
    for (name, count) in needed {
        let present = line_name_count(text, name);
        for _ in present..count {
            missing.push(name.to_string());
        }
    }
    missing
}

fn kind_violations_from(
    from: i64,
    to: i64,
    kinds: &[String],
    max_per_kind: usize,
) -> Vec<KindViolation> {
    let mut counts = BTreeMap::<String, usize>::new();
    for k in kinds {
        *counts.entry(k.clone()).or_default() += 1;
    }
    counts
        .into_iter()
        .filter(|(_, count)| *count > max_per_kind)
        .map(|(kind, count)| KindViolation {
            window_from: from,
            window_to: to,
            kind,
            count,
        })
        .collect()
}

/// Compare an independent expected-event list against a rendered `CatchUpCard` and its
/// displayed and pre-cap detail kinds.
pub fn audit_card(
    from: i64,
    to: i64,
    expected: &[ExpectedEvent],
    card: &CatchUpCard,
    displayed_detail_kinds: &[String],
    pre_cap_detail_kinds: &[String],
    max_per_kind: usize,
) -> WindowAudit {
    let bbcode = card.bbcode();
    let mut used = vec![false; card.changes.len()];
    let mut missing_events = Vec::new();

    for ev in expected {
        if !ev.unresolved_participants.is_empty() {
            let mut missing: Vec<String> = ev
                .unresolved_participants
                .iter()
                .map(|id| format!("#{}", id.0))
                .collect();
            missing.extend(ev.expected_names.iter().cloned());
            missing_events.push(MissingEvent {
                window_from: from,
                window_to: to,
                history_id: ev.history_id,
                tick: ev.tick,
                kind: ev.kind.clone(),
                missing_names: missing,
                reason: "unresolved_participant".into(),
            });
            continue;
        }
        if ev.expected_names.is_empty() {
            missing_events.push(MissingEvent {
                window_from: from,
                window_to: to,
                history_id: ev.history_id,
                tick: ev.tick,
                kind: ev.kind.clone(),
                missing_names: Vec::new(),
                reason: "unparsed_event".into(),
            });
            continue;
        }

        // First look for an unused line in `card.changes` (also present in `card.bbcode()`)
        // that matches the event kind and credits every expected participant name as
        // often as it occurs (one occurrence of a shared name cannot satisfy two
        // same-named partners).
        let matched = card.changes.iter().enumerate().find(|(idx, line)| {
            !used[*idx]
                && line_matches_kind(line, &ev.kind)
                && missing_names_in(line, &ev.kind, &ev.expected_names).is_empty()
                && bbcode.contains(line.as_str())
        });

        if let Some((idx, _)) = matched {
            used[idx] = true;
            continue;
        }

        // Otherwise distinguish a line rendered without an expected name from a wholly missing
        // line. Reserve a kind-matching candidate line only if it contains at least one expected
        // name or falls back to a raw `#id` placeholder.
        let partial = card.changes.iter().enumerate().find(|(idx, line)| {
            !used[*idx]
                && line_matches_kind(line, &ev.kind)
                && (ev.expected_names.iter().any(|name| line_names(line, name))
                    || line.contains('#'))
        });

        if let Some((idx, line)) = partial {
            used[idx] = true;
            let missing_names = missing_names_in(line, &ev.kind, &ev.expected_names);
            let reason = if missing_names.is_empty() {
                "missing_from_bbcode"
            } else {
                "missing_name"
            };
            missing_events.push(MissingEvent {
                window_from: from,
                window_to: to,
                history_id: ev.history_id,
                tick: ev.tick,
                kind: ev.kind.clone(),
                missing_names,
                reason: reason.into(),
            });
        } else {
            missing_events.push(MissingEvent {
                window_from: from,
                window_to: to,
                history_id: ev.history_id,
                tick: ev.tick,
                kind: ev.kind.clone(),
                missing_names: ev.expected_names.clone(),
                reason: "missing_line".into(),
            });
        }
    }

    let displayed_kind_violations =
        kind_violations_from(from, to, displayed_detail_kinds, max_per_kind);
    let pre_cap_kind_violations =
        kind_violations_from(from, to, pre_cap_detail_kinds, max_per_kind);

    WindowAudit {
        window_from: from,
        window_to: to,
        qualifying_events: expected.len(),
        missing_events,
        displayed_kind_violations,
        pre_cap_kind_violations,
    }
}

/// Audit a single `(from, to]` Catch Up window end-to-end using the player's `catch_up_card`
/// (at `detail_limit`, normally `summary::CATCH_UP_DETAIL_LIMIT = 12`) and an independent
/// chronicle comparison. Reports displayed crowding and pre-cap crowding separately.
pub fn audit_window(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    detail_limit: usize,
    known_names: &BTreeMap<AgentId, String>,
) -> Result<WindowAudit> {
    let expected = expected_events(w, c, from, to, known_names)?;
    let (card, displayed_details) =
        summary::catch_up_card_with_details(w, c, from, to, detail_limit)?;
    let pre_cap_details = summary::catch_up_details_before_cap(w, c, from, to)?;
    let displayed_kinds = detail_kinds(c, &displayed_details)?;
    let pre_cap_kinds = detail_kinds(c, &pre_cap_details)?;
    Ok(audit_card(
        from,
        to,
        &expected,
        &card,
        &displayed_kinds,
        &pre_cap_kinds,
        MAX_DETAILS_PER_KIND,
    ))
}
