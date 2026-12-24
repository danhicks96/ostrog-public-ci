//! "While you were away": counts and the major lines since a tick, from the chronicle.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;

use super::stories;
use crate::chronicle::Chronicle;
use crate::events::{Event, Severity};
use crate::ids::AgentId;
use crate::world_state::World;

pub struct Summary {
    pub from_tick: u64,
    pub to_tick: u64,
    pub counts: Vec<(String, i64)>,
    /// (history_id, tick, line json) of major events, newest first.
    pub major: Vec<(i64, u64, String)>,
}

impl Summary {
    /// The counts in words, the kinds worth a line only ("died 2, born 1"); routine work kinds
    /// (hauled, harvested) are left out. `counts` itself is unchanged for existing consumers.
    pub fn counts_in_words(&self) -> String {
        crate::view::history::summary(&self.counts)
    }
}

/// Only rows the viewer may be told of (view::known).
pub fn since(
    w: &World,
    c: &Chronicle,
    from_tick: u64,
    to_tick: u64,
    max_major: usize,
) -> Result<Summary> {
    since_i64(w, c, from_tick as i64, to_tick as i64, max_major)
}

/// `since` over `(from, to]` with signed bounds, so a span can start before tick zero and still
/// take a row at tick zero.
fn since_i64(
    w: &World,
    c: &Chronicle,
    from_tick: i64,
    to_tick: i64,
    max_major: usize,
) -> Result<Summary> {
    let told = crate::view::known::rows_told_sql(w);
    let mut st = c.conn.prepare(&format!("SELECT kind, COUNT(*) FROM real_history WHERE tick > ?1 AND tick <= ?2{told} GROUP BY kind ORDER BY COUNT(*) DESC"))?;
    let counts = st
        .query_map(rusqlite::params![from_tick, to_tick], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut st2 = c.conn.prepare(&format!("SELECT id, tick, detail FROM real_history WHERE tick > ?1 AND tick <= ?2 AND severity >= ?3{told} ORDER BY id DESC LIMIT ?4"))?;
    let major = st2
        .query_map(
            rusqlite::params![
                from_tick,
                to_tick,
                Severity::Notable as i64,
                max_major as i64
            ],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)? as u64,
                    r.get::<_, String>(2)?,
                ))
            },
        )?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(Summary {
        from_tick: from_tick.max(0) as u64,
        to_tick: to_tick.max(0) as u64,
        counts,
        major,
    })
}

/// The kinds that change who is in the territory or what they are, most weighty first (#1443).
/// There is no recorded "parted" row yet; add it here, at its weight, when one exists.
const CHANGE_KINDS: [&str; 12] = [
    "died",
    "born",
    "paired",
    "arrived",
    "joined",
    "left",
    "exiled",
    "captured",
    "returned",
    "broke",
    "craft_lost",
    "role",
];

/// A generic wildlife death is still real history, but is not a named life change.
fn anonymous_wildlife_death(w: &World, e: &Event) -> Option<crate::agents::Species> {
    let crate::events::EventKind::Died { agent, .. } = &e.kind else {
        return None;
    };
    let a = w
        .agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == *agent)?;
    (a.species != crate::agents::Species::Person
        && a.kept.is_none()
        && (a.named_at.is_some_and(|t| t > e.tick)
            || a.name.chars().next().is_some_and(char::is_lowercase)))
    .then_some(a.species)
}

/// Inside Catch Up, several anonymous creatures of the same kind dying for the same
/// reason share one detail. The feed and full History keep their own presentation.
fn catch_up_key(w: &World, e: &Event) -> Option<String> {
    if let (Some(species), crate::events::EventKind::Died { cause, .. }) =
        (anonymous_wildlife_death(w, e), &e.kind)
    {
        return Some(format!("wild_death:{species:?}:{cause}"));
    }
    crate::view::fold::key(e)
}

/// One life event of the catch-up card: who, the row it comes from, when, and its line.
pub struct Change {
    participants: Vec<AgentId>,
    /// The first person the row names (a pairing names the first of the two); `None` for a row
    /// about no one in particular (a craft lost to a community).
    pub agent: Option<AgentId>,
    pub history_id: i64,
    pub tick: u64,
    pub line: String,
}

/// #1443: the life events between two ticks (from, to], the ones to tell first on coming back:
/// deaths, births, pairings, arrivals, and so on through `CHANGE_KINDS`, ordered by that list,
/// then by tick. Every line is narrated from a recorded row (D9), and only rows the viewer may
/// be told of (view::known) are read. A role counts only the first time the person took it.
/// Anonymous wildlife deaths appear among the folded details, not the named changes.
pub fn changes(w: &World, c: &Chronicle, from: u64, to: u64) -> Result<Vec<Change>> {
    changes_i64(w, c, from as i64, to as i64)
}

fn changes_i64(w: &World, c: &Chronicle, from: i64, to: i64) -> Result<Vec<Change>> {
    let kinds: Vec<String> = CHANGE_KINDS.iter().map(|k| format!("'{k}'")).collect();
    let sql = format!(
        "SELECT id, tick, kind, detail FROM real_history WHERE tick > ?1 AND tick <= ?2 \
         AND kind IN ({}) AND (kind <> 'role' OR NOT EXISTS (SELECT 1 FROM real_history p \
         WHERE p.kind = 'role' AND p.detail = real_history.detail AND p.id < real_history.id))\
         {} ORDER BY tick, id",
        kinds.join(","),
        crate::view::known::rows_told_sql(w)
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
    let mut out: Vec<(usize, Change)> = rows
        .into_iter()
        .filter_map(|(id, tick, kind, detail)| {
            let e = crate::view::history::event_from_row(id, tick, &detail)?;
            if anonymous_wildlife_death(w, &e).is_some() {
                return None;
            }
            let rank = CHANGE_KINDS.iter().position(|k| *k == kind)?;
            let participants = e.participants();
            Some((
                rank,
                Change {
                    agent: participants.first().copied(),
                    participants,
                    history_id: id,
                    tick,
                    line: crate::view::narrate::line(w, &e),
                },
            ))
        })
        .collect();
    out.sort_by_key(|(rank, ch)| (*rank, ch.tick, ch.history_id));
    Ok(out.into_iter().map(|(_, ch)| ch).collect())
}

/// One notable detail in Catch Up. The line and anchor come from the newest history row;
/// the span records the event times, which can be out of order relative to history IDs.
#[derive(Debug, PartialEq, Eq)]
pub struct CatchUpDetail {
    participants: Vec<AgentId>,
    pub history_id: i64,
    pub anchor_tick: u64,
    pub earliest_tick: u64,
    pub latest_tick: u64,
    pub count: usize,
    pub line: String,
}

/// Read the viewer-visible Notable+ rows in `(from, to]` for Catch Up, folding repeat keys
/// before limiting the number of distinct details. Named changes and raw markers are separate.
pub fn catch_up_details(
    w: &World,
    c: &Chronicle,
    from: u64,
    to: u64,
    limit: usize,
) -> Result<Vec<CatchUpDetail>> {
    catch_up_details_i64(w, c, from as i64, to as i64, limit, &BTreeSet::new())
}

fn visit_catch_up_rows(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    excluded: &BTreeSet<i64>,
    mut visit: impl FnMut(i64, Event),
) -> Result<()> {
    let mut st = c.conn.prepare(&format!(
        "SELECT id, tick, detail FROM real_history WHERE tick > ?1 AND tick <= ?2 \
         AND severity >= ?3{} ORDER BY id DESC",
        crate::view::known::rows_told_sql(w)
    ))?;
    let mut rows = st.query(rusqlite::params![from, to, Severity::Notable as i64])?;
    while let Some(row) = rows.next()? {
        let id = row.get::<_, i64>(0)?;
        if excluded.contains(&id) {
            continue;
        }
        let tick = row.get::<_, i64>(1)? as u64;
        let detail: String = row.get(2)?;
        if let Some(event) = crate::view::history::event_from_row(id, tick, &detail) {
            visit(id, event);
        }
    }
    Ok(())
}

impl CatchUpDetail {
    fn new(w: &World, history_id: i64, event: &Event) -> Self {
        Self {
            history_id,
            participants: event.participants(),
            anchor_tick: event.tick,
            earliest_tick: event.tick,
            latest_tick: event.tick,
            count: 1,
            line: crate::view::narrate::line(w, event),
        }
    }

    fn add_repeat(&mut self, tick: u64) {
        self.earliest_tick = self.earliest_tick.min(tick);
        self.latest_tick = self.latest_tick.max(tick);
        self.count += 1;
    }
}

fn catch_up_details_i64(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    limit: usize,
    excluded: &BTreeSet<i64>,
) -> Result<Vec<CatchUpDetail>> {
    if limit == 0 {
        return Ok(Vec::new());
    }

    let mut details: Vec<CatchUpDetail> = Vec::new();
    let mut by_key = BTreeMap::<String, usize>::new();
    visit_catch_up_rows(w, c, from, to, excluded, |id, event| {
        let key = catch_up_key(w, &event);
        if let Some(&index) = key.as_ref().and_then(|key| by_key.get(key)) {
            details[index].add_repeat(event.tick);
            return;
        }

        // New keys below the cap cannot displace an earlier group: rows arrive in descending
        // ID order. Keep scanning so every repeat of a retained key contributes to its span.
        if details.len() == limit {
            return;
        }
        if let Some(key) = key {
            by_key.insert(key, details.len());
        }
        details.push(CatchUpDetail::new(w, id, &event));
    })?;
    Ok(details)
}

/// The uncapped fold of the details, excluding events told as named changes. The census
/// reads this separately from the capped card so it can still detect underlying crowding.
pub(crate) fn catch_up_details_before_cap(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
) -> Result<Vec<CatchUpDetail>> {
    let named_ids = changes_i64(w, c, from, to)?
        .into_iter()
        .map(|change| change.history_id)
        .collect();
    catch_up_details_i64(w, c, from, to, usize::MAX, &named_ids)
}

/// At most this many detail lines per event kind, including its rollup if needed (#722).
const CATCH_UP_KIND_LIMIT: usize = 3;

#[derive(Default)]
struct DetailKind {
    lines: usize,
    kept: usize,
    last_slot: Option<usize>,
    hidden_events: usize,
    hidden_span: Option<(u64, u64)>,
}

impl DetailKind {
    fn hide(&mut self, tick: u64) {
        self.hidden_events += 1;
        let span = self.hidden_span.get_or_insert((tick, tick));
        span.0 = span.0.min(tick);
        span.1 = span.1.max(tick);
    }
}

fn displayed_catch_up_details(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    detail_limit: usize,
    named_ids: &BTreeSet<i64>,
) -> Result<(Vec<CatchUpDetail>, BTreeSet<usize>)> {
    let mut details: Vec<CatchUpDetail> = Vec::new();
    let mut rollup_slots = BTreeSet::new();
    if detail_limit == 0 {
        return Ok((details, rollup_slots));
    }

    let mut kinds = BTreeMap::<&str, DetailKind>::new();
    // Track distinct keys even after their detail slots fill, so a hidden repeated event
    // increases the rollup's event count, but not its line count.
    let mut by_key = BTreeMap::<String, Option<usize>>::new();
    visit_catch_up_rows(w, c, from, to, named_ids, |id, event| {
        let kind = event.kind_name();
        // Once the card has filled, a kind that never got a slot cannot be shown.
        if details.len() == detail_limit && !kinds.contains_key(kind) {
            return;
        }
        let bucket = kinds.entry(kind).or_default();
        let key = catch_up_key(w, &event);
        if let Some(slot) = key.as_ref().and_then(|key| by_key.get(key)) {
            if let Some(slot) = slot {
                details[*slot].add_repeat(event.tick);
            } else {
                bucket.hide(event.tick);
            }
            return;
        }

        bucket.lines += 1;
        let slot = if bucket.kept < CATCH_UP_KIND_LIMIT && details.len() < detail_limit {
            let slot = details.len();
            bucket.last_slot = Some(slot);
            bucket.kept += 1;
            details.push(CatchUpDetail::new(w, id, &event));
            Some(slot)
        } else {
            bucket.hide(event.tick);
            None
        };
        if let Some(key) = key {
            by_key.insert(key, slot);
        }
    })?;

    for (kind, bucket) in kinds {
        if bucket.lines <= CATCH_UP_KIND_LIMIT {
            continue;
        }
        let (Some(slot), Some((earliest_tick, latest_tick))) =
            (bucket.last_slot, bucket.hidden_span)
        else {
            continue;
        };
        // Use the last slot this kind actually won, even if the global limit gave it only
        // one or two. The count cannot disappear behind a later global truncation.
        let detail = &mut details[slot];
        detail.earliest_tick = detail.earliest_tick.min(earliest_tick);
        detail.latest_tick = detail.latest_tick.max(latest_tick);
        detail.count += bucket.hidden_events;
        let lines = bucket.lines - bucket.kept + 1;
        let label = kind.replace('_', " ");
        let more = if bucket.kept > 1 { " more" } else { "" };
        detail.line = format!("{lines}{more} {label} lines");
        if detail.count > lines {
            detail.line.push_str(&format!(" ({} events)", detail.count));
        }
        rollup_slots.insert(slot);
    }
    Ok((details, rollup_slots))
}

/// The Catch Up card: a headline in words, the named changes, then the folded details. Each
/// part comes from its own read model; the raw `Summary::counts` are untouched.
pub struct CatchUpCard {
    /// Whether there is news: a named change or a notable detail. Counts alone are not news.
    pub has_news: bool,
    pub headline: String,
    pub changes: Vec<String>,
    pub details: Vec<String>,
}

impl CatchUpCard {
    /// The card as the client shows it, in reading order: the headline, the named changes,
    /// then the folded details. A part with nothing to say is left out. A folded line says how
    /// many times it happened.
    pub fn bbcode(&self) -> String {
        let mut out = String::new();
        if !self.headline.is_empty() {
            out.push_str(&self.headline);
            out.push_str("\n\n");
        }
        if !self.changes.is_empty() {
            out.push_str("[b]What changed[/b]\n");
            for l in &self.changes {
                out.push_str(l);
                out.push('\n');
            }
            out.push('\n');
        }
        if !self.details.is_empty() {
            out.push_str("[b]Also noted[/b]\n");
            for l in &self.details {
                out.push_str(l);
                out.push('\n');
            }
        }
        out
    }
}

/// Number of folded notable-detail lines shown on the player's Catch Up card.
pub const CATCH_UP_DETAIL_LIMIT: usize = 12;

/// Build the Catch Up card for `(from, to]`: the counts in words, the life events by name, and
/// at most `detail_limit` folded details. Only rows the viewer may be told of are read.
pub fn catch_up_card(
    w: &World,
    c: &Chronicle,
    from: u64,
    to: u64,
    detail_limit: usize,
) -> Result<CatchUpCard> {
    catch_up_card_between(w, c, from as i64, to as i64, detail_limit)
}

/// The card for rows after `from` up to and including `to`, with signed bounds so a span that
/// starts at tick zero can take a row at tick zero (`from` is then -1).
pub fn catch_up_card_between(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    detail_limit: usize,
) -> Result<CatchUpCard> {
    catch_up_card_with_details(w, c, from, to, detail_limit).map(|(card, _)| card)
}

/// Build the Catch Up card for `(from, to]` alongside the folded `CatchUpDetail` rows
/// behind `card.details` (1-to-1, in order). Named changes are excluded before folding.
/// A kind rollup keeps its newest omitted row's anchor, the full omitted span and event count.
pub fn catch_up_card_with_details(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    detail_limit: usize,
) -> Result<(CatchUpCard, Vec<CatchUpDetail>)> {
    let (card, _, rows) = card_rows(w, c, from, to, detail_limit)?;
    Ok((card, rows))
}

fn card_rows(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    detail_limit: usize,
) -> Result<(CatchUpCard, Vec<Change>, Vec<CatchUpDetail>)> {
    let sum = since_i64(w, c, from, to, 0)?;
    let mut named = changes_i64(w, c, from, to)?;
    let named_ids = named.iter().map(|ch| ch.history_id).collect();
    let changes: Vec<String> = named
        .iter_mut()
        .map(|ch| std::mem::take(&mut ch.line))
        .collect();
    let (detail_rows, rollup_slots) =
        displayed_catch_up_details(w, c, from, to, detail_limit, &named_ids)?;
    let details: Vec<String> = detail_rows
        .iter()
        .enumerate()
        .map(|(i, d)| {
            if d.count > 1 && !rollup_slots.contains(&i) {
                format!("{} (x{})", d.line, d.count)
            } else {
                d.line.clone()
            }
        })
        .collect();
    let card = CatchUpCard {
        has_news: !changes.is_empty() || !details.is_empty(),
        headline: sum.counts_in_words(),
        changes,
        details,
    };
    Ok((card, named, detail_rows))
}

/// An existing, individually attributable row on the viewer's return card.
/// Viewer preferences never enter the world or the chronicle.
pub struct PersonalMoment {
    pub person: AgentId,
    pub history_id: i64,
    pub when: String,
    pub name: String,
    pub following: bool,
    pub line: String,
}

pub struct ViewerCard {
    pub card: CatchUpCard,
    pub moment: Option<PersonalMoment>,
    pub story: Option<stories::Story>,
}

impl ViewerCard {
    pub fn bbcode(&self) -> String {
        let mut text = String::new();
        if let Some(m) = &self.moment {
            let label = if m.following {
                "Following"
            } else {
                "Favourite"
            };
            let name = m.name.replace('[', "[lb]");
            text.push_str(&format!("[color=#efc889][b]{label} · {name}[/b][/color]"));
            if self
                .story
                .as_ref()
                .is_some_and(|s| s.beats.iter().any(|b| b.history_id == m.history_id))
            {
                text.push('\n');
            } else {
                text.push_str(&format!(
                    "   [color=#bdb5a8]{}[/color]\n{}\n\n",
                    m.when, m.line
                ));
            }
        }
        if let Some(story) = &self.story {
            text.push_str(&format!("[color=#9fd8d2][b]{}[/b][/color]\n", story.title));
            for b in &story.beats {
                text.push_str(&format!(
                    "[color=#bdb5a8]{}[/color]   {}\n",
                    b.when,
                    b.line.replace('[', "[lb]")
                ));
            }
            text.push('\n');
        }
        text.push_str(&self.card.bbcode());
        text
    }
}

/// Select from the same eligible rows as the ordinary card, in its existing
/// order of consequence. A follow beats a favourite. Never credit a group
/// summary to the person on its anchor row. Promote once, without adding news.
pub fn catch_up_for_viewer(
    w: &World,
    c: &Chronicle,
    from: i64,
    to: i64,
    following: Option<AgentId>,
    favourites: &BTreeSet<AgentId>,
) -> Result<ViewerCard> {
    let (mut card, named, details) = card_rows(w, c, from, to, CATCH_UP_DETAIL_LIMIT)?;
    let moment = promote(w, &mut card, &named, &details, following, favourites);
    let window = stories::CardWindow {
        from,
        singles: details
            .iter()
            .filter(|d| d.count == 1)
            .map(|d| d.history_id)
            .collect(),
    };
    let story = if window.singles.is_empty() {
        None
    } else {
        stories::select(w, c, to, moment.as_ref().map(|m| m.person), Some(&window))?
            .into_iter()
            .next()
    };
    if let Some(s) = &story {
        // promote() has already taken one line out, possibly from this list.
        let mut remaining = details
            .iter()
            .filter(|d| moment.as_ref().is_none_or(|m| m.history_id != d.history_id));
        card.details.retain(|_| {
            let d = remaining.next().expect("one detail per unpromoted row");
            !s.beats.iter().any(|b| b.history_id == d.history_id)
        });
    }
    Ok(ViewerCard {
        card,
        moment,
        story,
    })
}

fn promote(
    w: &World,
    card: &mut CatchUpCard,
    named: &[Change],
    details: &[CatchUpDetail],
    following: Option<AgentId>,
    favourites: &BTreeSet<AgentId>,
) -> Option<PersonalMoment> {
    if following.is_none() && favourites.is_empty() {
        return None;
    }
    let people: BTreeMap<_, _> = w
        .agents
        .iter()
        .chain(&w.overworld.away)
        .filter(|a| {
            a.species == crate::agents::Species::Person
                && (Some(a.id) == following || favourites.contains(&a.id))
                && !crate::view::known::is_unfound(w, a.id)
        })
        .map(|a| (a.id, &a.name))
        .collect();

    for followed in [true, false] {
        let select = |ids: &[AgentId], history_id, tick, lines: &mut Vec<String>, index| {
            let person = *ids
                .iter()
                .find(|id| people.contains_key(id) && (Some(**id) == following) == followed)?;
            Some(PersonalMoment {
                person,
                history_id,
                when: crate::view::history::when(w, tick),
                name: people[&person].clone(),
                following: followed,
                line: lines.remove(index),
            })
        };
        let moment = named
            .iter()
            .enumerate()
            .find_map(|(i, ch)| {
                select(
                    &ch.participants,
                    ch.history_id,
                    ch.tick,
                    &mut card.changes,
                    i,
                )
            })
            .or_else(|| {
                details
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.count == 1)
                    .find_map(|(i, d)| {
                        select(
                            &d.participants,
                            d.history_id,
                            d.anchor_tick,
                            &mut card.details,
                            i,
                        )
                    })
            });
        if moment.is_some() {
            return moment;
        }
    }
    None
}

/// The spans the viewer can ask Catch Up for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatchUpSpan {
    PreviousDay,
    CurrentDay,
    PreviousSeason,
    CurrentSeason,
}

impl CatchUpSpan {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "previous_day" => Some(Self::PreviousDay),
            "current_day" => Some(Self::CurrentDay),
            "previous_season" => Some(Self::PreviousSeason),
            "current_season" => Some(Self::CurrentSeason),
            _ => None,
        }
    }
}

/// The rows after `.0` up to and including `.1` that a span covers at tick `now` in a world whose
/// calendar starts at `epoch`. A current span runs from its first tick (inclusive) to now; a
/// previous span ends on the tick before the current one starts, so the new day or season's
/// boundary row belongs only to the current span. `None` when there is no previous span: at the
/// start there is no invented earlier day or season, and nothing underflows.
pub fn catch_up_span_bounds(epoch: u64, now: u64, span: CatchUpSpan) -> Option<(i64, i64)> {
    use crate::time::{DAYS_PER_SEASON, TICKS_PER_DAY};
    let unit = match span {
        CatchUpSpan::PreviousDay | CatchUpSpan::CurrentDay => TICKS_PER_DAY,
        CatchUpSpan::PreviousSeason | CatchUpSpan::CurrentSeason => TICKS_PER_DAY * DAYS_PER_SEASON,
    };
    let rel = now.saturating_sub(epoch);
    let start = epoch + rel / unit * unit;
    match span {
        CatchUpSpan::CurrentDay | CatchUpSpan::CurrentSeason => {
            Some((start as i64 - 1, now as i64))
        }
        CatchUpSpan::PreviousDay | CatchUpSpan::PreviousSeason => {
            if start < epoch + unit {
                return None;
            }
            Some((start as i64 - unit as i64 - 1, start as i64 - 1))
        }
    }
}

/// The Catch Up card for a span ending now; `None` for a previous span that does not exist yet.
pub fn catch_up_card_span(
    w: &World,
    c: &Chronicle,
    span: CatchUpSpan,
    detail_limit: usize,
) -> Result<Option<CatchUpCard>> {
    let Some((from, to)) = catch_up_span_bounds(w.meta.epoch, w.tick(), span) else {
        return Ok(None);
    };
    catch_up_card_between(w, c, from, to, detail_limit).map(Some)
}
