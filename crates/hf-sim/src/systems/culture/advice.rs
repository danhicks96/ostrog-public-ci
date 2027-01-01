//! A personal warning can become a custom only through an actual hearing.
//! Formation and retransmission share the same directed response path.
use super::*;
use crate::agents::{Agent, Childhood, Species};
use crate::culture::{FoodAdvice, FoodReply};
use crate::items::ItemKind;
use crate::mind::{Activity, MemKind, Memory, Subject};
use hf_preference::advice::{resolve, Occasion, Request, Source, Taste};

fn source(p: &FoodAdvice) -> Source {
    Source {
        food: p.food as u32,
        author: p.author.0,
        meal: p.meal.0,
        hunger: p.hunger.0,
        remembered: p.known,
        occurred: p.occurred,
    }
}

fn taste(m: &Memory) -> Taste {
    Taste {
        known: m.last.max(m.formed),
        valence: m.valence,
        strength: m.strength,
    }
}

fn personal(a: &Agent, food: ItemKind) -> Option<Taste> {
    a.memories
        .long
        .iter()
        .find(|m| {
            m.kind == MemKind::Meal && m.subject == Subject::Food(food) && !m.origins.is_empty()
        })
        .map(taste)
}

fn present(a: &Agent) -> bool {
    // The caller already checked age-independent proximity, hearing,
    // wakefulness, sight to the hearth and community.
    a.species == Species::Person && !a.leaving && !matches!(a.activity, Activity::Down { .. })
}

fn remembers(a: &Agent, id: EventId, at: u64, now: u64) -> bool {
    at <= now
        && (a
            .memories
            .short
            .iter()
            .any(|r| r.kind == MemKind::Hardship && r.event == Some(id) && r.tick == at)
            || a.memories.long.iter().any(|m| {
                m.kind == MemKind::Hardship
                    && (at..=now).contains(&m.last.max(m.formed))
                    && m.origins.contains(&id)
            }))
}

fn suggests(a: &Agent, p: &FoodAdvice, m: &Memory, now: u64) -> bool {
    // A newer meal folded into the memory cannot be attributed to this
    // earlier hardship. Keep the same source even when the memory fades.
    if m.kind != MemKind::Meal
        || m.subject != Subject::Food(p.food)
        || a.memories.last_meal_before(m, p.hunger, p.occurred) != Some(p.meal)
    {
        return false;
    }
    let familiar = a
        .relationships
        .values()
        .filter(|r| r.last_contact <= now)
        .map(|r| r.familiarity)
        .sum();
    resolve(Request {
        actor: a.id.0,
        now,
        source: source(p),
        occasion: Occasion::Suggest {
            meal: taste(m),
            familiar,
            voice: a.talk_weight(),
        },
    }) == Some(true)
}

pub(super) fn consider(w: &mut World, id: AgentId, hunger: EventId, occurred: u64) {
    let now = w.meta.tick;
    let Some(a) = w
        .agents
        .iter()
        .find(|a| a.id == id && a.alive && a.species == Species::Person)
    else {
        return;
    };
    let Some(cid) = a.community else { return };
    let Some(c) = w.communities.iter().find(|c| c.id == cid && !c.dissolved) else {
        return;
    };
    if !a.of_age(now)
        || !remembers(a, hunger, occurred, now)
        || c.food_advice.iter().any(|p| p.hunger == hunger)
        || w.customs
            .iter()
            .any(|x| x.origin == hunger && matches!(x.kind, CustomKind::FoodTaboo(_)))
    {
        return;
    }
    let candidate = a
        .memories
        .long
        .iter()
        .filter_map(|m| {
            let Subject::Food(food) = m.subject else {
                return None;
            };
            if m.kind != MemKind::Meal {
                return None;
            }
            let p = FoodAdvice {
                food,
                author: id,
                meal: a.memories.last_meal_before(m, hunger, occurred)?,
                known: taste(m).known,
                hunger,
                occurred,
                proposed: now,
                custom: None,
                replies: vec![],
            };
            suggests(a, &p, m, now).then_some((p, m))
        })
        .max_by(|(p, m), (q, n)| {
            m.strength
                .total_cmp(&n.strength)
                .then(n.valence.total_cmp(&m.valence))
                .then(q.meal.cmp(&p.meal))
        });
    let Some((p, _)) = candidate else { return };
    let kind = CustomKind::FoodTaboo(p.food);
    if has_custom(w, cid, |k| *k == kind)
        || dropped_from(w, cid, hunger, |k| *k == kind)
        || c.proposals
            .iter()
            .any(|q| q.origin == hunger && q.kind == kind)
    {
        return;
    }
    let narrative = format!(
        "{} remembers disliking {} and later going hungry.",
        a.name,
        p.food.label()
    );
    propose(
        w,
        cid,
        Proposal {
            kind,
            origin: hunger,
            origin_tick: occurred,
            narrative,
            since: now,
        },
    );
    if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
        c.food_advice.push(p);
    }
}

pub(super) fn prune(w: &mut World) {
    for c in &mut w.communities {
        c.food_advice.retain(|p| match p.custom {
            Some(id) => w
                .customs
                .iter()
                .any(|x| x.id == id && x.community == c.id && !x.lapsed),
            None => c
                .proposals
                .iter()
                .any(|q| q.origin == p.hunger && q.kind == CustomKind::FoodTaboo(p.food)),
        });
    }
}

fn response(
    w: &World,
    p: &FoodAdvice,
    speaker: AgentId,
    since: u64,
    listener: usize,
) -> Option<FoodReply> {
    let a = &w.agents[listener];
    let tick = w.meta.tick;
    if !present(a) || a.id == speaker || a.age_years(tick) < CUSTOM_AGE {
        return None;
    }
    let trust = match a.relationships.get(&speaker) {
        Some(r) if r.last_contact > tick => return None,
        Some(r) => r.opinion,
        None => 0.0,
    };
    let accepted = resolve(Request {
        actor: a.id.0,
        now: tick,
        source: source(p),
        occasion: Occasion::Listen {
            teller: speaker.0,
            since,
            trust,
            own: personal(a, p.food),
        },
    })?;
    Some(FoodReply {
        speaker,
        listener: a.id,
        tick,
        at: a.pos,
        accepted,
    })
}

pub(super) fn offer(
    w: &mut World,
    cid: CommunityId,
    q: &Proposal,
    hearth: crate::ids::TilePos,
    sitting: &[usize],
) -> bool {
    let now = w.meta.tick;
    let Some(c) = w
        .communities
        .iter()
        .position(|c| c.id == cid && !c.dissolved)
    else {
        return false;
    };
    let Some(slot) = w.communities[c].food_advice.iter().position(|p| {
        p.custom.is_none()
            && p.hunger == q.origin
            && p.occurred == q.origin_tick
            && p.proposed == q.since
            && p.proposed <= now
            && p.known.max(p.occurred) <= p.proposed
            && q.kind == CustomKind::FoodTaboo(p.food)
    }) else {
        return false;
    };
    let p = &w.communities[c].food_advice[slot];
    let author = p.author;
    let Some(a) = sitting
        .iter()
        .map(|&k| &w.agents[k])
        .find(|a| a.id == author && present(a) && a.of_age(now))
    else {
        return false;
    };
    if !remembers(a, p.hunger, p.occurred, now)
        || !a.memories.long.iter().any(|m| suggests(a, p, m, now))
    {
        return false;
    }
    let replies: Vec<_> = sitting
        .iter()
        .filter_map(|&k| response(w, p, author, now, k))
        .collect();
    if replies.is_empty() {
        return false;
    }
    let mut adopted_by = vec![author];
    let mut heard_not_taken = Vec::new();
    for r in &replies {
        if r.accepted {
            adopted_by.push(r.listener);
        } else {
            heard_not_taken.push((r.listener, now));
        }
    }
    let record = &mut w.communities[c].food_advice[slot];
    record.custom = Some(CustomId(w.next_custom_id));
    record.replies = replies;
    w.communities[c]
        .proposals
        .retain(|x| x.origin != q.origin || x.kind != q.kind);
    push_custom_at(
        w,
        Custom {
            id: CustomId(0),
            community: cid,
            kind: q.kind.clone(),
            origin: q.origin,
            origin_tick: q.origin_tick,
            narrative: q.narrative.clone(),
            intensity: 0.8,
            adopted_by,
            heard_not_taken,
            formed: now,
            lapsed: false,
            version: 1,
            proposer: Some(author),
        },
        Some(hearth),
    );
    true
}

/// Verify the hearing chain once per custom. A roster records today's
/// membership, but cannot by itself substantiate a new telling. Replies
/// are appended when heard, replacing a previous refusal by that person.
/// Only the originator can speak during the founding exchange.
fn holders(p: &FoodAdvice, x: &Custom, now: u64) -> std::collections::BTreeMap<AgentId, u64> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut since = BTreeMap::new();
    if x.formed >= now {
        return since;
    }
    let roster: BTreeSet<_> = x.adopted_by.iter().copied().collect();
    if !roster.contains(&p.author) {
        return since;
    }
    since.insert(p.author, x.formed);
    let mut seen = BTreeSet::new();
    for r in &p.replies {
        if r.listener == p.author || !seen.insert(r.listener) {
            return BTreeMap::new();
        }
        if !r.accepted || r.tick >= now || !roster.contains(&r.listener) {
            continue;
        }
        if let Some(&from) = since.get(&r.speaker) {
            if from < r.tick || (from == r.tick && r.speaker == p.author) {
                since.insert(r.listener, r.tick);
            }
        }
    }
    since
}

#[derive(Clone, Copy)]
pub(super) struct Teller {
    c: usize,
    slot: usize,
    speaker: AgentId,
    since: u64,
}

pub(super) fn teller(w: &World, x: &Custom, sitting: &[usize]) -> Option<Teller> {
    let c = w
        .communities
        .iter()
        .position(|c| c.id == x.community && !c.dissolved)?;
    let now = w.meta.tick;
    let slot = w.communities[c].food_advice.iter().position(|p| {
        p.custom == Some(x.id)
            && p.hunger == x.origin
            && p.occurred == x.origin_tick
            && x.kind == CustomKind::FoodTaboo(p.food)
            && x.proposer == Some(p.author)
            && p.known.max(p.occurred) <= p.proposed
            && p.proposed <= x.formed
    })?;
    let p = &w.communities[c].food_advice[slot];
    let holders = holders(p, x, now);
    for &k in sitting {
        let a = &w.agents[k];
        if !present(a) || !a.old_enough_for(Childhood::Older, now) {
            continue;
        }
        let Some(&since) = holders.get(&a.id) else {
            continue;
        };
        if resolve(Request {
            actor: a.id.0,
            now,
            source: source(p),
            occasion: Occasion::Retell {
                since,
                voice: a.talk_weight(),
                own: personal(a, p.food),
            },
        }) == Some(true)
        {
            return Some(Teller {
                c,
                slot,
                speaker: a.id,
                since,
            });
        }
    }
    None
}

pub(super) fn shared(w: &World, x: &Custom) -> bool {
    let holders: std::collections::BTreeSet<_> = x.adopted_by.iter().copied().collect();
    let mut any = false;
    for a in &w.agents {
        if a.alive
            && a.community == Some(x.community)
            && a.species == Species::Person
            && a.age_years(w.meta.tick) >= CUSTOM_AGE
        {
            if !holders.contains(&a.id) {
                return false;
            }
            any = true;
        }
    }
    any
}

pub(super) fn eligible(a: &Agent) -> bool {
    present(a)
}

pub(super) fn retell(w: &mut World, ci: usize, t: Teller, listeners: &[usize]) {
    let p = &w.communities[t.c].food_advice[t.slot];
    let replies: Vec<_> = listeners
        .iter()
        .filter_map(|&l| response(w, p, t.speaker, t.since, l))
        .collect();
    let x = &mut w.customs[ci];
    let p = &mut w.communities[t.c].food_advice[t.slot];
    for r in replies {
        p.replies.retain(|e| e.listener != r.listener);
        p.replies.push(r);
        x.heard_not_taken.retain(|e| e.0 != r.listener);
        if r.accepted {
            x.adopted_by.push(r.listener);
            x.version += 1;
            w.events.push(
                r.tick,
                Some(r.at),
                Severity::Trace,
                EventKind::CustomAdopted {
                    agent: r.listener,
                    community: x.community,
                    custom: x.id.0,
                    origin: x.origin,
                    narrative: x.narrative.clone(),
                    version: x.version,
                },
            );
        } else {
            x.heard_not_taken.push((r.listener, r.tick));
        }
    }
}
