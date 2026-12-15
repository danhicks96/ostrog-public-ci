//! Social customs have to be practised. Only the participants remember an
//! encounter, and the colony cannot use its roll of holders as a rumour feed.
use crate::{
    agents::{Agent, Species},
    culture::CustomKind::{self, Apprenticeship, HearthNight},
    events::{EventKind, Severity},
    ids::{AgentId, CommunityId, EventId},
    mind::{
        perception::line_of_sight,
        techniques::{Learned, Technique},
        Activity,
    },
    systems::culture::{add_custom, CUSTOM_AGE},
    time::TICKS_PER_DAY,
    World,
};
use serde::{Deserialize, Serialize};

const WINDOW: u64 = 10 * TICKS_PER_DAY;
const LIMIT: usize = 24;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Role {
    Told,
    Listened,
    Taught(Technique),
    Learned(Technique),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Appraisal {
    pub disposition: f32,
    pub needs: f32,
    pub opinion: f32,
    pub memory: f32,
    pub mood: f32,
    pub stress: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Participation {
    pub appraisal: Appraisal,
    pub community: CommunityId,
    pub tick: u64,
    pub event: EventId,
    pub partner: AgentId,
    pub role: Role,
    pub value: f32,
}

pub fn social(kind: &CustomKind) -> bool {
    matches!(kind, HearthNight | Apprenticeship)
}

fn resident(a: &Agent, cid: CommunityId) -> bool {
    a.alive
        && a.species == Species::Person
        && !a.leaving
        && a.caravan.is_none()
        && a.band.is_none()
        && a.community == Some(cid)
}

/// Recent, local, first-hand evidence. No lookups in other people's memories.
pub fn evidence<'a>(
    a: &'a Agent,
    kind: &CustomKind,
    now: u64,
) -> impl Iterator<Item = &'a Participation> {
    let evening = *kind == HearthNight;
    let valid = social(kind);
    a.experience.gatherings.iter().rev().filter(move |r| {
        valid
            && Some(r.community) == a.community
            && r.tick <= now
            && now - r.tick < WINDOW
            && matches!(r.role, Role::Told | Role::Listened) == evening
    })
}

// Keep the sign. An unpleasant meeting can make returning less attractive
// even while the rest of the community still looks forward to the evening.
fn feeling(a: &Agent, kind: &CustomKind, now: u64) -> f32 {
    let mut sum = 0.;
    let mut count = 0;
    for r in evidence(a, kind, now).take(4) {
        sum += r.value * (1. - (now - r.tick) as f32 / WINDOW as f32);
        count += 1;
    }
    sum / count.max(1) as f32
}

pub fn influence(w: &World, a: &Agent, kind: &CustomKind) -> f32 {
    if !w.policy.traditions() || !social(kind) {
        return 0.;
    }
    let personal = feeling(a, kind, w.meta.tick);
    let shared = w
        .customs
        .iter()
        .find(|c| {
            !c.lapsed
                && Some(c.community) == a.community
                && c.kind == *kind
                && c.adopted_by.contains(&a.id)
        })
        .map_or(0., |c| c.intensity);
    (personal * (0.55 + 0.75 * shared)).clamp(-0.6, 1.)
}

fn value(w: &World, i: usize, other: AgentId, role: Role) -> Appraisal {
    let a = &w.agents[i];
    let d = if w.policy.personality {
        a.current_dispositions().unwrap_or_default()
    } else {
        Default::default()
    };
    let affinity = match role {
        Role::Told | Role::Listened => d.sociability,
        Role::Taught(_) => d.warmth,
        Role::Learned(_) => d.curiosity,
    };
    let comfort = a
        .needs
        .hunger
        .min(a.needs.rest)
        .min(a.needs.thirst)
        .min(a.needs.warmth);
    Appraisal {
        disposition: 0.40 * affinity,
        needs: 0.25 * comfort,
        opinion: 0.4 * a.opinion_of(other),
        memory: 0.25 * a.memories.attitude_for(other, &w.policy),
        mood: 0.2 * a.mood,
        stress: -0.4 * a.stress,
    }
}

fn record(w: &mut World, i: usize, partner: AgentId, role: Role, event: EventId) {
    let now = w.meta.tick;
    let a = &w.agents[i];
    let Some(community) = a.community else { return };
    if matches!(role, Role::Told | Role::Listened)
        && evidence(a, &HearthNight, now).any(|r| r.tick / TICKS_PER_DAY == now / TICKS_PER_DAY)
    {
        return;
    }
    let x = value(w, i, partner, role);
    let value =
        (x.disposition + x.needs + x.opinion + x.memory + x.mood + x.stress - 0.15).clamp(-1., 1.);
    let list = &mut w.agents[i].experience.gatherings;
    list.retain(|r| now.saturating_sub(r.tick) < WINDOW);
    if list.len() >= LIMIT {
        list.remove(0);
    }
    list.push(Participation {
        appraisal: x,
        community,
        tick: now,
        event,
        partner,
        role,
        value,
    });
}

fn returning(a: &Agent, now: u64) -> bool {
    let mut visits = evidence(a, &HearthNight, now);
    visits
        .next()
        .is_some_and(|r| r.value > 0. && r.tick / TICKS_PER_DAY == now / TICKS_PER_DAY)
        && visits.any(|r| r.value > 0. && r.tick / TICKS_PER_DAY < now / TICKS_PER_DAY)
        && feeling(a, &HearthNight, now) > 0.
}

// A meal, a journey, work, forced warming and fleeing can all put someone
// by the fire. Only stopped, social visits count as practice.
fn settled(a: &Agent) -> bool {
    use crate::intent::Purpose;
    match a.activity {
        Activity::Talking { .. } => true,
        Activity::Loitering { .. }
        | Activity::Staying {
            why: crate::mind::Stay::AtHearth,
            ..
        } => a
            .intent
            .active
            .is_none_or(|t| t.target.purpose == Purpose::Gather),
        _ => false,
    }
}

pub(crate) fn evening(
    w: &mut World,
    cid: CommunityId,
    t: usize,
    listeners: &[usize],
    event: EventId,
) {
    let now = w.meta.tick;
    let teller = &w.agents[t];
    if !resident(teller, cid) || !(settled(teller) || matches!(teller.activity, Activity::Idle)) {
        return;
    }
    let id = teller.id;
    // Hearing a story while passing through the firelight is not joining in.
    let mut circle: Vec<_> = listeners
        .iter()
        .copied()
        .filter(|&i| {
            let a = &w.agents[i];
            resident(a, cid)
                && a.age_years(now) >= CUSTOM_AGE
                && settled(a)
                && line_of_sight(&w.grid, a.pos, teller.pos)
        })
        .collect();
    // The teller remembers the listener they felt closest to, with stable ties.
    let Some(companion) = circle.iter().map(|&i| w.agents[i].id).min_by(|&x, &y| {
        teller
            .opinion_of(y)
            .total_cmp(&teller.opinion_of(x))
            .then(x.cmp(&y))
    }) else {
        return;
    };
    record(w, t, companion, Role::Told, event);
    for &i in &circle {
        record(w, i, id, Role::Listened, event);
    }
    circle.push(t);
    circle.retain(|&i| returning(&w.agents[i], now));
    if circle.len() < 2
        || !circle.iter().any(|&i| {
            evidence(&w.agents[i], &HearthNight, now)
                .next()
                .is_some_and(|r| r.event == event)
        })
    {
        return;
    }
    let story = format!(
        "On another evening by the fire, {} told a story. {} people had come back for more.",
        w.agents[t].name,
        circle.len()
    );
    sustain(w, cid, HearthNight, &circle, event, story);
}

pub(crate) fn lesson(w: &mut World, t: usize, p: usize, craft: Technique, event: EventId) {
    let now = w.meta.tick;
    let mentor = &w.agents[t];
    let Some(cid) = mentor.community else { return };
    let learner = &w.agents[p];
    if !resident(mentor, cid) || !resident(learner, cid) {
        return;
    }
    let (teacher, pupil) = (mentor.id, learner.id);
    let childhood =
        mentor.techniques.list.iter().any(|k| {
            k.technique == craft && k.learned == Learned::Watched && !mentor.of_age(k.since)
        });
    let earlier = evidence(mentor, &Apprenticeship, now)
        .find(|r| {
            r.partner != pupil
                && r.value > 0.
                && (matches!(r.role,Role::Learned(k) if k==craft)
                    || (matches!(r.role,Role::Taught(k) if k==craft)
                        && r.tick / TICKS_PER_DAY < now / TICKS_PER_DAY))
        })
        .copied();
    let source = if childhood {
        "watching it as a child"
    } else if matches!(earlier.map(|x| x.role), Some(Role::Learned(_))) {
        "learning it from another teacher"
    } else {
        "teaching another pupil on an earlier day"
    };
    record(w, t, pupil, Role::Taught(craft), event);
    record(w, p, teacher, Role::Learned(craft), event);
    let established = w.customs.iter().any(|c| {
        !c.lapsed
            && c.community == cid
            && c.kind == Apprenticeship
            && (c.adopted_by.contains(&teacher) || c.adopted_by.contains(&pupil))
    });
    if !established && !childhood && earlier.is_none() {
        return;
    }
    let mut participants = vec![t, p];
    if let Some(prior) = earlier {
        if let Some(i) = w.agents.iter().position(|a| {
            a.id == prior.partner
                && resident(a, cid)
                && evidence(a, &Apprenticeship, now).any(|r| r.event == prior.event && r.value > 0.)
        }) {
            participants.push(i);
        }
    }
    participants.retain(|&i| feeling(&w.agents[i], &Apprenticeship, now) > 0.);
    if !participants.contains(&t) || !participants.contains(&p) {
        return;
    }
    let story = format!(
        "{} passed {} on to {} after {source}.",
        w.agents[t].name,
        craft.name(),
        w.agents[p].name
    );
    sustain(w, cid, Apprenticeship, &participants, event, story);
}

fn sustain(
    w: &mut World,
    cid: CommunityId,
    kind: CustomKind,
    participants: &[usize],
    event: EventId,
    story: String,
) {
    let now = w.meta.tick;
    let mut ids: Vec<_> = participants.iter().map(|&i| w.agents[i].id).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() < 2 {
        return;
    }
    let support = participants
        .iter()
        .map(|&i| feeling(&w.agents[i], &kind, now))
        .sum::<f32>()
        / participants.len() as f32;
    let Some(c) = w
        .customs
        .iter_mut()
        .find(|c| !c.lapsed && c.community == cid && c.kind == kind)
    else {
        add_custom(w, cid, kind, event, now, story);
        let c = w.customs.last_mut().unwrap();
        c.adopted_by = ids;
        c.intensity = (0.25 + support).min(1.);
        return;
    };
    c.intensity = (c.intensity + 0.2 * support).min(1.);
    for agent in ids {
        if !c.adopted_by.contains(&agent) {
            c.adopted_by.push(agent);
            c.version = c.version.saturating_add(1);
            w.events.push(
                now,
                w.agents.iter().find(|a| a.id == agent).map(|a| a.pos),
                Severity::Notable,
                EventKind::CustomAdopted {
                    agent,
                    community: cid,
                    custom: c.id.0,
                    origin: c.origin,
                    narrative: c.narrative.clone(),
                    version: c.version,
                },
            );
        }
    }
}

pub(crate) fn review(w: &mut World) {
    for c in w
        .customs
        .iter_mut()
        .filter(|c| !c.lapsed && social(&c.kind))
    {
        c.adopted_by.retain(|id| {
            w.agents.iter().any(|a| {
                a.id == *id && resident(a, c.community) && feeling(a, &c.kind, w.meta.tick) > 0.
            })
        });
    }
}

pub(crate) fn explain(w: &World, a: &Agent, lines: &mut Vec<String>) {
    if !w.policy.traditions() {
        return;
    }
    for (kind, name) in [(HearthNight, "Hearth"), (Apprenticeship, "Apprenticeship")] {
        let mut recent = evidence(a, &kind, w.meta.tick);
        if let Some(last) = recent.next() {
            let partner =
                crate::view::experience::teller_name(w, last.partner).unwrap_or("someone");
            let status = if w.customs.iter().any(|c| {
                !c.lapsed
                    && Some(c.community) == a.community
                    && c.kind == kind
                    && c.adopted_by.contains(&a.id)
            }) {
                "holder"
            } else {
                "participant"
            };
            let role = match last.role {
                Role::Told => format!("told a story to {partner}"),
                Role::Listened => format!("listened to {partner}"),
                Role::Taught(k) => format!("taught {} to {partner}", k.name()),
                Role::Learned(k) => format!("learned {} from {partner}", k.name()),
            };
            let x = last.appraisal;
            lines.push(format!(
                "{name} · {status} · {} recent · {role} ({:+.2}, event {}) · pull {:+.2}",
                1 + recent.count(),
                last.value,
                last.event.0,
                influence(w, a, &kind)
            ));
            lines.push(format!("Disposition {:+.2}, needs {:+.2}, opinion {:+.2}, memory {:+.2}, mood {:+.2}, stress {:+.2}, effort −0.15",
                x.disposition,x.needs,x.opinion,x.memory,x.mood,x.stress));
        }
    }
}
