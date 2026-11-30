//! Courting (OST-833, OST-108): the stage between strangers and partners. Once a day each
//! unpartnered adult who has warmed to someone (opinion and familiarity as pairing already asks
//! for) courts the one they are most drawn to and like most: a welcome court warms both ways,
//! an unwelcome one is a rebuff and is not repeated. When the warmth both ways reaches
//! `LOVER_AT` they are courting (`Courting`, once); warmth untended fades, and a courtship
//! untended for `LAPSE_DAYS` ends (`CourtshipEnded`). Pairing (`systems::life::pairing`) asks
//! for the courting to have happened, so this is the path to a partner, not a second one.

use crate::events::{EventKind, Severity};
use crate::ids::AgentId;
use crate::mind::{MemKind, ThoughtKind};
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;
use rand::Rng;

/// Warmth both ways at which they are courting.
pub const LOVER_AT: f32 = 0.5;
/// Warmth a welcome court adds each way.
pub const WARM_PER_DAY: f32 = 0.1;
/// Attraction at which a court is welcome.
pub const WELCOME_AT: f32 = 0.25;
/// Days apart before untended warmth begins to fade.
pub const TENDED_DAYS: u64 = 3;
/// Warmth lost a day once untended.
pub const FADE_PER_DAY: f32 = 0.02;
/// Days untended after which a courtship ends.
pub const LAPSE_DAYS: u64 = 30;

/// How drawn `from` is to `to`: what they hold of them, else a seeded value of their own, mostly
/// high (0.2 to 1.0). Deterministic: no float powers.
pub fn attraction(w: &World, from: AgentId, to: AgentId) -> f32 {
    if let Some(a) = w
        .agents
        .iter()
        .find(|a| a.id == from)
        .and_then(|a| a.relationships.get(&to))
        .and_then(|r| r.attraction)
    {
        return a;
    }
    let mut r = stream(
        w.meta.seed,
        &[purpose::AGENT_BIRTH, 0xA77, from.0 as u64, to.0 as u64],
    );
    let u: f32 = r.gen();
    1.0 - 0.8 * u * u * u
}

fn index(w: &World, id: AgentId) -> Option<usize> {
    w.agents.iter().position(|a| a.id == id)
}

/// One court: `x` courts `y`. Welcome, it warms both ways and tends the tie; not, it is a rebuff.
/// Returns whether it was welcome.
pub fn court(w: &mut World, x: AgentId, y: AgentId) -> bool {
    let tick = w.meta.tick;
    let (Some(xi), Some(yi)) = (index(w, x), index(w, y)) else {
        return false;
    };
    if attraction(w, y, x) < WELCOME_AT {
        // Told no: remembered as a mark on the one who asked, so they do not ask again.
        w.agents[xi].relationships.entry(y).or_default().romance = -FADE_PER_DAY;
        w.agents[xi].thoughts.add(ThoughtKind::Rebuffed, tick, None);
        return false;
    }
    witness(w, x, y);
    for (p, q, k) in [(x, y, xi), (y, x, yi)] {
        let a = &mut w.agents[k];
        a.met(q, tick);
        let r = a.relationships.entry(q).or_default();
        r.romance = (r.romance + WARM_PER_DAY).min(1.0);
        let _ = p;
    }
    true
}

/// Who sees a partnered person courted (OST-571): within five tiles, awake. Their partner,
/// awake there, is hurt at once (a full `Jealous` thought and a `Wronged` bond of -0.4 toward the
/// courter); any other adult who saw it keeps the record to tell. A partner asleep or away
/// hears of it only by being told (`on_talk`).
pub const SEEN_WITHIN: i32 = 5;
pub const JEALOUS_DAYS: f32 = 5.0;
pub const TOLD_SHARE: f32 = 0.5;
const KEPT: usize = 4;

fn witness(w: &mut World, x: AgentId, y: AgentId) {
    let tick = w.meta.tick;
    let Some(yi) = index(w, y) else { return };
    let Some(partner) = w.agents[yi].partner else {
        return;
    };
    if partner == x {
        return;
    }
    let at = w.agents[yi].pos;
    let near: Vec<usize> = (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            a.alive
                && a.species == crate::agents::Species::Person
                && a.id != x
                && a.id != y
                && !a.activity.is_asleep()
                && a.pos.z == at.z
                && a.pos.dist(at) <= SEEN_WITHIN
                && a.stage(tick) == crate::agents::LifeStage::Adult
        })
        .collect();
    for k in near {
        if w.agents[k].id == partner {
            hurt(w, k, x, 1.0);
        } else {
            let a = &mut w.agents[k];
            a.seen_courting.retain(|s| !(s.0 == x && s.1 == y));
            a.seen_courting.push((x, y, tick));
            if a.seen_courting.len() > KEPT {
                a.seen_courting.remove(0);
            }
        }
    }
}

/// A partner learns of a courting: jealous, and wronged by the courter, by `share` of full.
fn hurt(w: &mut World, k: usize, courter: AgentId, share: f32) {
    use crate::mind::bonds::BondKind;
    let tick = w.meta.tick;
    let (weight, days) = ThoughtKind::Jealous.shape();
    w.agents[k]
        .thoughts
        .add_shaped(ThoughtKind::Jealous, weight * share, days, tick);
    w.agents[k]
        .bonds
        .add(BondKind::Wronged, courter, -0.4 * share, tick);
}

/// Called after two talk: whoever saw a partnered person courted tells the partner, who is
/// jealous at half the weight of having seen it, and the teller's record is gone.
pub fn on_talk(w: &mut World, i: usize, j: usize) {
    let tick = w.meta.tick;
    for (t, l) in [(i, j), (j, i)] {
        let listener = w.agents[l].id;
        let told: Vec<(AgentId, AgentId, u64)> = w.agents[t]
            .seen_courting
            .iter()
            .copied()
            .filter(|s| {
                s.0 != listener
                    && w.agents
                        .iter()
                        .find(|a| a.id == s.1)
                        .and_then(|a| a.partner)
                        == Some(listener)
            })
            .collect();
        for s in &told {
            hurt(w, l, s.0, TOLD_SHARE);
        }
        // Stale records are dropped too.
        w.agents[t]
            .seen_courting
            .retain(|s| !told.contains(s) && tick.saturating_sub(s.2) < LAPSE_DAYS * TICKS_PER_DAY);
    }
}

/// Both sides warm enough and not yet courting: announce it once.
fn announce(w: &mut World) {
    let tick = w.meta.tick;
    let mut found: Vec<(AgentId, AgentId)> = Vec::new();
    for a in w.agents.iter().filter(|a| a.alive) {
        for (&b, r) in a.relationships.iter() {
            if a.id < b && r.romance >= LOVER_AT && !r.lover {
                if let Some(back) = w
                    .agents
                    .iter()
                    .find(|o| o.id == b && o.alive)
                    .and_then(|o| o.relationships.get(&a.id))
                {
                    if back.romance >= LOVER_AT {
                        found.push((a.id, b));
                    }
                }
            }
        }
    }
    for (a, b) in found {
        for (p, q) in [(a, b), (b, a)] {
            if let Some(i) = index(w, p) {
                if let Some(r) = w.agents[i].relationships.get_mut(&q) {
                    r.lover = true;
                }
            }
        }
        let at = index(w, a).map(|i| w.agents[i].pos);
        w.events
            .push(tick, at, Severity::Notable, EventKind::Courting { a, b });
    }
}

/// Untended warmth fades; a courtship untended for `LAPSE_DAYS` ends.
fn lapse(w: &mut World) {
    let tick = w.meta.tick;
    let mut ended: Vec<(AgentId, AgentId)> = Vec::new();
    for i in 0..w.agents.len() {
        let id = w.agents[i].id;
        let partner = w.agents[i].partner;
        for (&other, r) in w.agents[i].relationships.iter_mut() {
            if (r.romance <= 0.0 && !r.lover) || partner == Some(other) {
                continue;
            }
            let apart = tick.saturating_sub(r.met) / TICKS_PER_DAY;
            if apart > TENDED_DAYS {
                r.romance = (r.romance - FADE_PER_DAY).max(0.0);
            }
            if r.lover && apart >= LAPSE_DAYS {
                r.lover = false;
                r.romance = 0.0;
                if id < other {
                    ended.push((id, other));
                }
            }
        }
    }
    for (a, b) in ended {
        // The other side's record follows.
        if let Some(j) = index(w, b) {
            if let Some(r) = w.agents[j].relationships.get_mut(&a) {
                r.lover = false;
                r.romance = 0.0;
            }
        }
        let at = index(w, a).map(|i| w.agents[i].pos);
        w.events.push(
            tick,
            at,
            Severity::Minor,
            EventKind::CourtshipEnded { a, b },
        );
    }
}

/// Once a day (called from `social::step`).
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    let singles: Vec<AgentId> = w
        .agents
        .iter()
        .filter(|a| {
            a.alive
                && a.species == crate::agents::Species::Person
                && a.stage(tick) == crate::agents::LifeStage::Adult
                && a.partner.is_none()
                && !a.thoughts.has(ThoughtKind::LostSomeone)
                && !crate::mind::bereavement::forbids_pairing(a, tick)
        })
        .map(|a| a.id)
        .collect();
    let mut acted: std::collections::BTreeSet<AgentId> = std::collections::BTreeSet::new();
    for &x in &singles {
        if acted.contains(&x) {
            continue;
        }
        let Some(xi) = index(w, x) else { continue };
        let ax = &w.agents[xi];
        let mut best: Option<(AgentId, f32)> = None;
        for (&y, rx) in ax.relationships.iter() {
            if y == x || !singles.contains(&y) || acted.contains(&y) || rx.romance < 0.0 {
                continue;
            }
            let Some(yi) = index(w, y) else { continue };
            let ay = &w.agents[yi];
            let Some(ry) = ay.relationships.get(&x) else {
                continue;
            };
            if ay.community != ax.community
                || ax.mother == Some(y)
                || ax.father == Some(y)
                || ay.mother == Some(x)
                || ay.father == Some(x)
                || (ax.mother.is_some() && ax.mother == ay.mother)
                || rx.opinion <= 0.15
                || ry.opinion <= 0.15
                || rx.familiarity <= 0.2
                || ry.familiarity <= 0.2
                || attraction(w, x, y) < WELCOME_AT
            {
                continue;
            }
            // Keep to the one already being courted: warmth so far outweighs a passing liking.
            let score = attraction(w, x, y) * rx.opinion + rx.romance;
            if best.map(|b| score > b.1).unwrap_or(true) {
                best = Some((y, score));
            }
        }
        if let Some((y, _)) = best {
            acted.insert(x);
            acted.insert(y);
            court(w, x, y);
        }
    }
    announce(w);
    lapse(w);
    let _ = (MemKind::Company, TICKS_PER_HOUR);
}
