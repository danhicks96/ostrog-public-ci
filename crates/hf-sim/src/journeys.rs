//! Away and back (#347): someone of a community travels on their own and comes back, still
//! one of them while away. A curious or solitary adult, now and then, sets out alone for a
//! place beyond the valley their community knows of (to see it, to trade a little, to look
//! for the seven still missing) for four to twelve days, and returns. A solitary adult with
//! something weighing on them (stress, a quarrel, a loss, a breakdown) goes off to be alone a
//! while, and the record says after what (OST-523). While away they are off the map and off
//! the roll of those present (`overworld.away`), their crafts not lost (crafts.rs
//! `knowers_away`); their departure and return are on record.

use crate::agents::Agent;
use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, CommunityId};
use crate::mind::{Activity, ThoughtKind, Trait};
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::World;
use rand::Rng;

/// Reasons for a lone trip drawn on the plain roll. Being alone a while is not among them: it
/// comes from what weighs on a solitary person (`weight`, OST-523).
const WHY: [&str; 3] = [
    "to see it for themselves",
    "to trade a little",
    "to ask after the ones still missing",
];

/// OST-523: what weighs on a solitary person, and below which it is no reason to go.
const QUARREL_WEIGHS: f32 = 0.3;
const LOSS_WEIGHS: f32 = 0.4;
const BREAK_WEIGHS: f32 = 0.3;
/// A breakdown counts for this long after it.
const BREAK_DAYS: u64 = 5;
const ALONE_FROM: f32 = 0.4;
/// Chance a day of going, per unit of weight above `ALONE_FROM`.
const ALONE_PER_DAY: f32 = 0.04;

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY != 7 * TICKS_PER_HOUR + 23 {
        return;
    }
    let day = tick / TICKS_PER_DAY;
    back(w);
    if w.since_arrival() < 15 * TICKS_PER_DAY {
        return;
    }
    let mut going: Vec<(usize, String, String, u64)> = Vec::new();
    for i in 0..w.agents.len() {
        let a = &w.agents[i];
        let Some(cid) = a.community else { continue };
        if !a.alive
            || a.species != crate::agents::Species::Person
            || a.is_child(tick)
            || a.caravan.is_some()
            || a.body.needs_care()
            || !(a.traits.has(Trait::Curious) || a.traits.has(Trait::Solitary))
        {
            continue;
        }
        // Not the last two of a community: someone has to stay.
        let here = w
            .agents
            .iter()
            .filter(|o| o.alive && o.community == Some(cid))
            .count();
        if here <= 3 {
            continue;
        }
        // OST-523: a solitary person goes off alone when something weighs on them, to the
        // nearest peopled place they know of, for longer the heavier it is. A sub-stream of
        // the roll below, so the roll's own draws are not moved.
        if a.traits.has(Trait::Solitary) {
            let weight = weight(a, tick);
            if weight > ALONE_FROM {
                let mut s = stream(
                    w.meta.seed,
                    &[purpose::AGENT_SOCIAL, 0x347A, a.id.0 as u64, day, 1],
                );
                let p = f64::from(ALONE_PER_DAY * (weight - ALONE_FROM)).min(1.0);
                if crate::check::check(
                    w,
                    "journeys.step",
                    None,
                    &mut s,
                    crate::check::Mode::Bool(p),
                )
                .passed
                {
                    if let Some(to) = nearest_known(w, cid) {
                        let why = format!("to be alone a while, {}", weighed_by(w, a, tick));
                        let days = (4.0 + 4.0 * weight.min(2.0)).round() as u64;
                        going.push((i, to, why, tick + days * TICKS_PER_DAY));
                        continue;
                    }
                }
            }
        }
        let mut r = stream(
            w.meta.seed,
            &[purpose::AGENT_SOCIAL, 0x347A, a.id.0 as u64, day],
        );
        if !crate::check::check(
            w,
            "journeys.step.2",
            None,
            &mut r,
            crate::check::Mode::Bool(1.0 / 120.0),
        )
        .passed
        {
            continue;
        }
        let known: Vec<String> = w
            .overworld
            .sites
            .iter()
            .filter(|s| s.known_by.contains(&cid) && s.people > 0)
            .map(|s| s.name.clone())
            .collect();
        if known.is_empty() {
            continue;
        }
        let to = known[r.gen_range(0..known.len())].clone();
        let why = WHY[r.gen_range(0..WHY.len())].to_string();
        let days = r.gen_range(4..=12);
        going.push((i, to, why, tick + days * TICKS_PER_DAY));
    }
    // Highest index first, so removing one does not move the next.
    going.sort_by_key(|g| std::cmp::Reverse(g.0));
    for (i, to, why, until) in going {
        let id = w.agents[i].id;
        let at = w.agents[i].pos;
        crate::systems::work::interrupt_cargo(w, i);
        w.reservations.release_all(id);
        for it in w.items.iter_mut() {
            if it.place == crate::items::ItemPlace::Carried(id) {
                crate::legend::lay_down(it, at, tick);
            }
        }
        let mut a = w.agents.remove(i);
        a.activity = Activity::Idle;
        a.activity_ticks = 0;
        a.path.clear();
        a.journey = Some((until, to.clone(), why.clone()));
        w.overworld.away.push(a);
        w.events.push(
            tick,
            Some(at),
            Severity::Notable,
            EventKind::WentAway { agent: id, to, why },
        );
    }
}

/// How much weighs on a person (OST-523): their stress, a quarrel held, a loss held, a
/// breakdown in the last `BREAK_DAYS`.
fn weight(a: &Agent, tick: u64) -> f32 {
    let mut weight = a.stress;
    if a.thoughts.has(ThoughtKind::Quarrel) {
        weight += QUARREL_WEIGHS;
    }
    if a.thoughts.has(ThoughtKind::LostSomeone) {
        weight += LOSS_WEIGHS;
    }
    if a.last_break != 0 && tick.saturating_sub(a.last_break) < BREAK_DAYS * TICKS_PER_DAY {
        weight += BREAK_WEIGHS;
    }
    weight
}

/// What the record says sent them: the heaviest of a loss, a quarrel (with whom they hold the
/// most against), a breakdown, else plain stress.
fn weighed_by(w: &World, a: &Agent, tick: u64) -> String {
    if a.thoughts.has(ThoughtKind::LostSomeone) {
        let who = a
            .bereaved
            .iter()
            .max_by_key(|b| (b.since, b.who.0))
            .map(|b| b.who);
        return match who.and_then(|id| name_of(w, id)) {
            Some(n) => format!("after {n} died"),
            None => "after a death".to_string(),
        };
    }
    if a.thoughts.has(ThoughtKind::Quarrel) {
        let mut with: Vec<(AgentId, f32, u64)> = Vec::new();
        for t in a
            .thoughts
            .list
            .iter()
            .filter(|t| t.kind == ThoughtKind::Quarrel)
        {
            let Some(id) = t.about else { continue };
            match with.iter_mut().find(|x| x.0 == id) {
                Some(x) => {
                    x.1 += t.weight.abs();
                    x.2 = x.2.max(t.since);
                }
                None => with.push((id, t.weight.abs(), t.since)),
            }
        }
        let who = with
            .iter()
            .max_by(|x, y| {
                x.1.total_cmp(&y.1)
                    .then(x.2.cmp(&y.2))
                    .then(y.0 .0.cmp(&x.0 .0))
            })
            .map(|x| x.0);
        return match who.and_then(|id| name_of(w, id)) {
            Some(n) => format!("after quarrelling with {n}"),
            None => "after a quarrel".to_string(),
        };
    }
    if a.last_break != 0 && tick.saturating_sub(a.last_break) < BREAK_DAYS * TICKS_PER_DAY {
        return "after breaking down".to_string();
    }
    "worn down".to_string()
}

fn name_of(w: &World, id: AgentId) -> Option<String> {
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == id)
        .map(|a| a.name.clone())
}

/// The peopled place the community knows of with the shortest road, ties by id.
fn nearest_known(w: &World, cid: CommunityId) -> Option<String> {
    w.overworld
        .sites
        .iter()
        .filter(|s| s.known_by.contains(&cid) && s.people > 0)
        .min_by_key(|s| (s.days, s.id))
        .map(|s| s.name.clone())
}

fn back(w: &mut World) {
    let tick = w.meta.tick;
    let due: Vec<crate::ids::AgentId> = w
        .overworld
        .away
        .iter()
        .filter(|a| a.journey.as_ref().is_some_and(|j| j.0 <= tick))
        .map(|a| a.id)
        .collect();
    for id in due {
        let Some(ix) = w.overworld.away.iter().position(|a| a.id == id) else {
            continue;
        };
        let (cid, from) = {
            let a = &w.overworld.away[ix];
            (
                a.community,
                a.journey.as_ref().map(|j| j.1.clone()).unwrap_or_default(),
            )
        };
        let home = cid
            .and_then(|c| w.communities.iter().find(|x| x.id == c && !x.dissolved))
            .map(|c| c.home);
        let edge = w
            .overworld
            .sites
            .iter()
            .find(|s| s.name == from)
            .map(|s| s.edge)
            .zip(home)
            .and_then(|(e, h)| crate::systems::expedition::edge_tile(w, e, h));
        let (Some(home), Some(edge)) = (home, edge) else {
            // Nothing to come back to: they stay where they went.
            continue;
        };
        let mut a = w.overworld.away.remove(ix);
        let days = a
            .journey
            .as_ref()
            .map(|j| ((tick + TICKS_PER_DAY).saturating_sub(j.0)) / TICKS_PER_DAY)
            .unwrap_or(0);
        let _ = days;
        a.journey = None;
        a.pos = edge;
        a.from = edge;
        a.path.clear();
        a.activity = Activity::Idle;
        a.needs.hunger = a.needs.hunger.min(0.5);
        a.home_from_road = tick;
        w.agents.push(a);
        let i = w.agents.len() - 1;
        if w.path_agent_to(i, home) {
            w.agents[i].activity = Activity::Wandering { to: home };
        }
        w.events.push(
            tick,
            Some(edge),
            Severity::Notable,
            EventKind::CameBack { agent: id, from },
        );
    }
}
