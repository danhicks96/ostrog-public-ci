//! Bind advice to the speaker's held version. The listener can use private
//! information to answer it, never to change the speaker's initial offer.

use super::{hearsay, push, Agent, AgentId, Basis, Belief, Known, Report, TilePos, World, REPORTS};
use crate::mind::{knowledge::CAP, MemKind, Subject as Memory};
use hf_preference::reports::{hear, offer_to, Hearing, Prior, Relay, Reply, Subject, Tip};

fn coords(p: TilePos) -> [i32; 3] {
    [p.x, p.y, p.z]
}

fn subject(key: Known) -> Option<Subject> {
    match key {
        Known::FoodPlant(p) => Some(Subject::Food(coords(p))),
        Known::Water(p) => Some(Subject::Water(coords(p))),
        Known::Agent(id) => Some(Subject::Person(id.0)),
        Known::Structure(id) => Some(Subject::Marker(id.0)),
        _ => None,
    }
}

fn as_tip(a: &Agent, k: Known, b: &Belief) -> Option<Tip> {
    if matches!(k,Known::FoodPlant(at)|Known::Water(at) if at!=b.pos) {
        return None;
    }
    let relay = match a.knowledge.basis(k)? {
        Basis::Unknown => return None,
        Basis::Direct => None,
        Basis::Told {
            origin,
            via,
            via_since,
            heard,
            hops,
        } => Some(Relay {
            origin: origin.0,
            via: via.0,
            via_since,
            heard,
            hops,
        }),
    };
    Some(Tip {
        speaker: a.id.0,
        subject: subject(k)?,
        at: coords(b.pos),
        tag: b.tag,
        seen: b.seen_tick,
        confidence: b.confidence,
        relay,
    })
}

fn prior(a: &Agent, k: Known) -> Option<Prior> {
    let held = a.knowledge.get(k)?;
    let root = |basis| match basis {
        Basis::Unknown => None,
        Basis::Direct => Some(a.id.0),
        Basis::Told { origin, .. } => Some(origin.0),
    };
    Some(Prior {
        owner: a.id.0,
        subject: subject(k)?,
        at: coords(held.pos),
        tag: held.tag,
        seen: held.seen_tick,
        witness: root(a.knowledge.basis(k)?),
        supporting: a.knowledge.confirmation(k).and_then(root),
    })
}

fn from_relay(r: Relay) -> Basis {
    Basis::Told {
        origin: AgentId(r.origin),
        via: AgentId(r.via),
        via_since: r.via_since,
        heard: r.heard,
        hops: r.hops,
    }
}

/// The caller has established a conversation or a call within earshot.
/// Even a plausible-looking tip must still be in the teller's possession.
pub(crate) fn tell(w: &mut World, teller: usize, listener: usize, key: Known, b: Belief) {
    let Some(tip) = as_tip(&w.agents[teller], key, &b) else {
        return;
    };
    deliver(w, teller, listener, key, tip, false);
}

/// True only for a communicated safety objection to a requested tip.
fn deliver(
    w: &mut World,
    teller: usize,
    listener: usize,
    key: Known,
    tip: Tip,
    requested: bool,
) -> bool {
    let t = &w.agents[teller];
    if !t.alive || !w.agents[listener].alive || t.id == w.agents[listener].id {
        return false;
    }
    let Some(mut b) = t.knowledge.get(key).copied() else {
        return false;
    };
    if as_tip(t, key, &b) != Some(tip) {
        return false;
    }
    let now = w.meta.tick;
    let a = &w.agents[listener];
    let plant = matches!(key, Known::FoodPlant(_));
    let gathered = plant
        && a.memories.short.iter().any(|r| {
            r.kind == MemKind::Meal && r.subject == Memory::Place(b.pos) && r.tick >= b.seen_tick
        });
    let hearing = Hearing {
        listener: a.id.0,
        requested,
        trust: hearsay(w, t.id, a, key, &b),
        unsafe_for_me: plant && crate::plants::recognizes_danger(a, b.tag),
        contradicted: gathered || (w.policy.learning && a.experience.contradicted(key, &b)),
        prior: prior(a, key),
    };
    let Some(reply) = hear(now, tip, hearing) else {
        return false;
    };
    let Some(receipt) = tip.receipt(now) else {
        return false;
    };
    let a = &mut w.agents[listener];
    match reply {
        Reply::Decline => return false,
        Reply::Warn => return hearing.requested && hearing.unsafe_for_me,
        Reply::Confirm(r) if receipt == r => {
            a.knowledge.confirm(a.id, key, b, from_relay(r));
            return false;
        }
        Reply::Retain(r, confidence)
            if receipt == r
                && confidence > 0.
                && confidence <= hearing.trust
                && confidence <= tip.confidence =>
        {
            b.confidence = confidence;
            if !a.knowledge.note_report(key, b, from_relay(r)) {
                return false;
            }
        }
        _ => return false,
    }
    // Newer news alone can clear a note of a bare bush (#1950). A report
    // that was immediately evicted did not change the listener's mind.
    if plant {
        a.empty_meal_sites
            .retain(|(p, found)| *p != b.pos || *found >= b.seen_tick);
    }
    if w.policy.learning {
        let reports = &mut a.experience.reports;
        reports.retain(|r| r.key != key);
        push(
            reports,
            Report {
                key,
                origin: AgentId(receipt.origin),
                via: AgentId(receipt.via),
                seen: b.seen_tick,
            },
            REPORTS,
        );
    }
    false
}

/// The speaker knows the other person's identity, position and question.
/// Only the speaker's own evidence supplies the answers. Water keeps, fruit ages.
pub(crate) fn tell_places(
    w: &mut World,
    teller: usize,
    listener: usize,
    requested: bool,
    range: i32,
    within: u64,
) {
    let t = &w.agents[teller];
    if t.knowledge.map.len() > CAP {
        return;
    }
    let near = w.agents[listener].pos;
    let now = w.meta.tick;
    let speaker = t.id.0;
    let recipient = w.agents[listener].id.0;
    let mut food = Vec::new();
    let mut water = Vec::new();
    for (&k, b) in &t.knowledge.map {
        let dest = match k {
            Known::FoodPlant(_)
                if now.saturating_sub(b.seen_tick) <= within
                    && !crate::plants::recognizes_danger(t, b.tag) =>
            {
                &mut food
            }
            Known::Water(_)
                if b.tag != crate::floods::TAG_WATER_FOUL
                    && b.tag != crate::floods::TAG_WATER_SALT =>
            {
                &mut water
            }
            _ => continue,
        };
        if b.pos.dist(near) <= range {
            if let Some(tip) = as_tip(t, k, b) {
                dest.push(tip);
            }
        }
    }
    let pick = |tips: &[Tip]| tips.get(offer_to(speaker, recipient, now, tips)?).copied();
    let key = |tip: Tip| {
        let [x, y, z] = tip.at;
        let p = TilePos::new(x, y, z);
        if matches!(tip.subject, Subject::Food(_)) {
            Known::FoodPlant(p)
        } else {
            Known::Water(p)
        }
    };
    if let Some(tip) = pick(&food) {
        if deliver(w, teller, listener, key(tip), tip, requested) {
            // A spoken objection identifies a dangerous species. Offer at
            // most one other answer and exclude that descriptor everywhere.
            food.retain(|f| f.tag != tip.tag);
            if let Some(other) = pick(&food) {
                deliver(w, teller, listener, key(other), other, false);
            }
        }
    }
    if let Some(tip) = pick(&water) {
        deliver(w, teller, listener, key(tip), tip, requested);
    }
}
