//! Pilgrimage (#297, epic #376, ask 7): in hard times someone who heeds the signs walks to
//! their community's shrine (shrines.rs), or with none standing to where its relic lies
//! (relics.rs), and prays there an hour. Hard times are their own grief, a warning read to their
//! community and not yet borne out or belied (faith.rs), or the loss of the shrine or a relic.
//! At the place they are eased: their grief and fear lessen, they hold the signs a little surer,
//! and they are glad of it. Each going is on record (`Pilgrimage`).
//!
//! Only by day, never more than three of a community at once, and only by those whose food is
//! secured (#415, design rule 7: nobody leaves the work of tomorrow's food and shelter to pray).
//! FIXLOG 2026-10-28 "nobody went to the shrine in hard times".

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, CommunityId, EventId, TilePos};
use crate::mind::beliefs::{Source, Topic};
use crate::mind::feelings::FeelingKind;
use crate::mind::{Activity, ThoughtKind};
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// Chance each daylight hour that someone in hard times sets out.
pub const SETS_OUT_A_HOUR: f64 = 0.1;
/// Never more of a community on the way at once.
pub const AT_ONCE: usize = 3;
/// How far a pilgrim walks: about the width of a community's ground and its fields.
pub const WITHIN: i32 = 60;

/// Someone on the way to pray.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pilgrim {
    pub agent: AgentId,
    pub community: CommunityId,
    pub to: TilePos,
    pub since: u64,
    /// The `Pilgrimage` event of their setting out.
    pub event: EventId,
}

/// Warnings and losses a person remembers having gone to pray over (OST-505, OST-501): oldest
/// out first, save any warning or loss still open, so an active one is never prayed over twice.
pub const PRAYED_KEPT: usize = 8;

/// Whether agent `k` may leave the day's work to pray or gather apart: everything secured
/// (#415, `systems::decide::is_secured`: their hunger, the community's stores, a bed or roof
/// before dark), and able to walk there.
pub fn free_to_go(w: &World, k: usize) -> bool {
    let a = &w.agents[k];
    crate::systems::decide::is_secured(w, k) && !a.injured(w.meta.tick) && !a.body.needs_care()
}

/// What makes the times hard for agent `k`, if they are, and for a warning or a loss the event
/// they have not yet prayed over (OST-505, OST-501): a warning or a lost shrine or relic they
/// have already gone to pray over is no hard time. A loss thought with no recorded event has
/// no shrine or relic loss to pray over.
fn hard_times(w: &World, k: usize, cid: CommunityId) -> Option<(&'static str, Option<EventId>)> {
    let a = &w.agents[k];
    let tick = w.meta.tick;
    if a.feelings
        .list
        .iter()
        .any(|f| f.kind == FeelingKind::Grief && f.strength >= 0.3)
    {
        return Some(("in grief", None));
    }
    if let Some(sign) = w.faith.signs.iter().find(|s| {
        s.community == cid
            && !s.good
            && !a.prayed_over.contains(&s.event)
            && w.faith.heard(s.event, a.id)
    }) {
        return Some(("afraid of the warning read to them", Some(sign.event)));
    }
    if let Some(ev) = a.thoughts.list.iter().find_map(|t| {
        if matches!(t.kind, ThoughtKind::ShrineLost | ThoughtKind::RelicLost) && t.live(tick) {
            t.source.filter(|ev| !a.prayed_over.contains(ev))
        } else {
            None
        }
    }) {
        return Some(("troubled by what was lost", Some(ev)));
    }
    None
}

/// Whether `ev` is a warning still open to `k`'s community or a loss thought `k` still holds
/// (OST-501): such an entry of `prayed_over` is kept past `PRAYED_KEPT` rather than re-armed.
fn still_open(w: &World, k: usize, ev: EventId, tick: u64) -> bool {
    let a = &w.agents[k];
    a.thoughts.list.iter().any(|t| {
        matches!(t.kind, ThoughtKind::ShrineLost | ThoughtKind::RelicLost)
            && t.live(tick)
            && t.source == Some(ev)
    }) || w
        .faith
        .signs
        .iter()
        .any(|s| Some(s.community) == a.community && !s.good && s.event == ev && s.until > tick)
}

/// Record that `k` set out to pray over `cause`, dropping the oldest entries that are no
/// longer open or held once past `PRAYED_KEPT` (OST-501). When every entry is still active,
/// all are kept until one closes rather than sending anyone back over an active loss.
fn remember_prayed(w: &mut World, k: usize, cause: EventId) {
    let tick = w.meta.tick;
    w.agents[k].prayed_over.push(cause);
    while w.agents[k].prayed_over.len() > PRAYED_KEPT {
        let Some(i) = w.agents[k]
            .prayed_over
            .iter()
            .position(|&ev| !still_open(w, k, ev, tick))
        else {
            break;
        };
        w.agents[k].prayed_over.remove(i);
    }
}

/// Whether `p` still holds a place on the road (OST-501): within a day of setting out, alive
/// and on the map (not dead, taken, or away), still of their community, and able to walk.
fn on_the_way(w: &World, p: &Pilgrim, tick: u64) -> bool {
    tick.saturating_sub(p.since) < TICKS_PER_DAY
        && w.agents.iter().any(|a| {
            a.id == p.agent
                && a.alive
                && a.community == Some(p.community)
                && a.band.is_none()
                && a.caravan.is_none()
                && !a.leaving
                && !a.injured(tick)
                && !a.body.needs_care()
        })
}

/// Whether the place a pilgrim set out for is still the community's place to pray at (#1735):
/// its standing shrine, else where its relic lies, within the three tiles that count as come to
/// it. A shrine that has burned or fallen, with no relic, leaves nothing to pray at.
fn place_stands(w: &World, p: &Pilgrim) -> bool {
    goal(w, p.community).is_some_and(|(at, _)| at.dist(p.to) <= 3)
}

/// Whether agent `k` could walk to the place `to` (the tiles it was set out for, as the spot a
/// pilgrim sets out for is chosen: the place itself or one within two tiles of it), by the
/// navigation regions. With none built there is nothing to judge by.
fn can_get_to(w: &World, k: usize, to: TilePos) -> bool {
    let Some(nav) = w.nav.as_ref() else {
        return true;
    };
    let from = w.agents[k].pos;
    (-2..=2)
        .flat_map(|dy| (-2..=2).map(move |dx| (dx, dy)))
        .map(|(dx, dy)| w.grid.surface(to.x + dx, to.y + dy))
        .any(|q| (q == to || w.grid.walkable(q)) && nav.reach(from, q))
}

/// Where a community's pilgrims go: its shrine, else where its relic lies.
fn goal(w: &World, cid: CommunityId) -> Option<(TilePos, String)> {
    crate::shrines::of(w, cid)
        .map(|p| (p, "the shrine".to_string()))
        .or_else(|| crate::relics::place_of(w, cid))
}

/// Hourly by day: pilgrims who have come pray; those in hard times may set out.
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 29 {
        return;
    }
    arrive(w);
    let hour = (tick % TICKS_PER_DAY) / TICKS_PER_HOUR;
    if !(8..=16).contains(&hour) || w.since_arrival() < TICKS_PER_DAY {
        return;
    }
    for k in 0..w.agents.len() {
        let a = &w.agents[k];
        let Some(cid) = a.community else { continue };
        if !a.alive
            || a.species != crate::agents::Species::Person
            || a.is_child(tick)
            || a.band.is_some()
            || a.caravan.is_some()
            || a.leaving
            || !a.activity.is_free_to_walk_off()
            || w.faith.pilgrims.iter().any(|p| p.agent == a.id)
            || crate::observances::devotion(w, k) < crate::observances::LEADS_AT
        {
            continue;
        }
        let Some((why, cause)) = hard_times(w, k, cid) else {
            continue;
        };
        if !free_to_go(w, k) {
            continue;
        }
        if w.faith
            .pilgrims
            .iter()
            .filter(|p| p.community == cid)
            .count()
            >= AT_ONCE
        {
            continue;
        }
        let Some((to, what)) = goal(w, cid) else {
            continue;
        };
        let d = a.pos.dist(to);
        if d <= 3 || d > WITHIN {
            continue;
        }
        let mut r = stream(
            w.meta.seed,
            &[purpose::AGENT_SOCIAL, 0x2977, a.id.0 as u64, tick],
        );
        if !r.gen_bool(SETS_OUT_A_HOUR) {
            continue;
        }
        let spot = [(1, 1), (-1, 1), (1, -1), (-1, -1), (0, 2), (2, 0)]
            .into_iter()
            .map(|(dx, dy)| w.grid.surface(to.x + dx, to.y + dy))
            .find(|p| w.grid.walkable(*p))
            .unwrap_or(to);
        if !w.path_agent_to(k, spot) {
            continue;
        }
        let id = w.agents[k].id;
        if let Some(cause) = cause {
            remember_prayed(w, k, cause);
        }
        w.agents[k].activity = Activity::Going {
            to: spot,
            then: Box::new(Activity::Staying {
                why: crate::mind::Stay::Praying,
                ticks_left: 2 * TICKS_PER_HOUR as u32,
            }),
        };
        w.agents[k].activity_ticks = 0;
        let at = w.agents[k].pos;
        let event = w.events.push(
            tick,
            Some(at),
            Severity::Notable,
            EventKind::Pilgrimage {
                agent: id,
                to: what,
                why: why.to_string(),
            },
        );
        w.faith.pilgrims.push(Pilgrim {
            agent: id,
            community: cid,
            to,
            since: tick,
            event,
        });
    }
}

/// Pilgrims at the place pray there; one a day on the way and not come gives it up.
fn arrive(w: &mut World) {
    let tick = w.meta.tick;
    let all = std::mem::take(&mut w.faith.pilgrims);
    let mut still = Vec::new();
    for p in all {
        if !on_the_way(w, &p, tick) {
            continue;
        }
        let Some(k) = w.agents.iter().position(|a| a.id == p.agent) else {
            continue;
        };
        if w.agents[k].pos.dist(p.to) > 3 {
            still.push(p);
            continue;
        }
        // Come to the place, but only to pray if it is still there to pray at, they are awake,
        // and they can get to it (#1735): a pilgrim who finds nothing where the shrine was, or
        // who is walled off from it, gives it up; one asleep prays when they wake, if the day
        // allows.
        if !place_stands(w, &p) {
            continue;
        }
        if w.agents[k].activity.is_asleep() {
            still.push(p);
            continue;
        }
        if !can_get_to(w, k, p.to) {
            continue;
        }
        let a = &mut w.agents[k];
        for f in a.feelings.list.iter_mut() {
            if matches!(f.kind, FeelingKind::Grief | FeelingKind::Fear) {
                f.strength *= 0.6;
            }
        }
        a.thoughts.add(ThoughtKind::Prayed, tick, Some(p.event));
        a.beliefs
            .experience(Topic::DeitySigns, 1.0, 0.05, Source::Event(p.event), tick);
    }
    w.faith.pilgrims = still;
}
