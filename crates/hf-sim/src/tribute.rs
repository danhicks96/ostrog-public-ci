//! Tribute (#37): a place beaten three times in a year may send one of its people to the valley
//! with a demand for food. The envoy walks in from the place's own side, speaks to the valley's
//! keeper (else its eldest grown member), and carries the answer home. Nobody is ordered: the
//! one spoken to decides from what they hold and what they lean toward. If they pay, the food
//! is put into the envoy's hands and walks out of the valley with them; the demand and the
//! answer both travel on a person, so an envoy who dies or is turned back on the road means the
//! demand never arrives, or the answer never gets home.

use crate::events::{EventKind, Severity};
use crate::ids::AgentId;
use crate::ids::TilePos;
use crate::mind::beliefs::Topic;
use crate::mind::Activity;
use crate::threat::{go, idx, target};
use crate::time::{DAYS_PER_YEAR, TICKS_PER_DAY};
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// The `band` mark an envoy carries: not one of a band, so no camp to keep to.
pub const HERALD: u32 = u32::MAX;
/// Portions asked for each grown member of the valley, and the most asked.
/// scaffold: fixed numbers, not weighed by the place's need or the valley's means.
pub const PER_MEMBER: u32 = 4;
pub const MOST: u32 = 40;
/// How long a paid place lets its grudge lie: two years.
/// scaffold: a fixed span, the same for every place and every price.
pub const SET_ASIDE_DAYS: u64 = 2 * DAYS_PER_YEAR;
/// Days an envoy keeps walking before giving the errand up.
const PATIENCE_DAYS: u64 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stage {
    /// Walking in with the demand.
    Coming,
    /// Walking home with the answer: paid (food in hand) or refused.
    Home { paid: bool },
    /// Walking home with no answer: nobody was found to speak to, or the errand was given up.
    /// The place's grudge is untouched, since nobody was asked.
    GaveUp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Herald {
    pub agent: AgentId,
    pub site: u32,
    pub site_name: String,
    pub portions: u32,
    pub since: u64,
    pub stage: Stage,
    pub edge: TilePos,
}

/// The chance, for one day, that a place beaten enough sends an envoy rather than letting its
/// grudge go: a check with modifiers, rolled by the caller from a seeded stream. How badly it was
/// beaten, how hungry it is and how long it has held the grudge each push it up; a fed place
/// that was only just beaten leans toward letting it go. Not yet weighed: the leader's temper,
/// the distance, and what the place has heard of the settlement's stores (the site holds none of
/// these).
/// scaffold: the weights below are fixed numbers, and the bounds keep it from certain.
pub fn send_chance(s: &crate::expedition::Site) -> f32 {
    let per_head = if s.people == 0 {
        0.0
    } else {
        (s.food / s.people as f32).clamp(0.0, 10.0) / 10.0
    };
    let want = 1.0 - per_head;
    let hunger = (s.hungry_days.min(10) as f32) / 10.0;
    let grudge = (s.grudge.min(10) as f32) / 10.0;
    let beaten = (s.beaten.len().saturating_sub(3).min(4) as f32) / 4.0;
    (0.08 + 0.15 * want + 0.20 * hunger + 0.12 * grudge + 0.12 * beaten).clamp(0.03, 0.9)
}

/// The chance that the one spoken to pays, from their own lean against violence, how far the
/// stores go past the price, the fear of another attack ([`fear_of`]), and what the others
/// standing by lean toward. A check with modifiers, rolled by the caller. Nothing to pay with is
/// no chance at all.
/// scaffold: the weights are fixed numbers.
pub fn pay_chance(held: u32, portions: u32, leader_lean: f32, fear: f32, others_lean: f32) -> f32 {
    if portions == 0 || held < portions {
        return 0.0;
    }
    let margin = ((held - portions) as f32 / (2 * portions) as f32).clamp(0.0, 1.0);
    (0.10
        + 0.25 * (-leader_lean).clamp(-1.0, 1.0)
        + 0.30 * margin
        + 0.15 * fear.clamp(0.0, 1.0)
        + 0.10 * (-others_lean).clamp(-1.0, 1.0))
    .clamp(0.0, 0.95)
}

/// How much the settlement has to fear from that place, 0 to 1, by what it has itself seen of
/// its people (`Community::known_others`): how many came the largest time, against its own grown
/// members, whether they came armed, and how long since any were seen (nothing left after two
/// years). Not `Site::grudge`, the place's own count, which nobody here has perceived.
pub fn fear_of(w: &World, cid: crate::ids::CommunityId, site: u32) -> f32 {
    let Some(k) = w
        .communities
        .iter()
        .find(|c| c.id == cid)
        .and_then(|c| c.known_others.iter().find(|k| k.site == site))
    else {
        return 0.0;
    };
    let many = (k.most as f32 / grown_of(w, cid).len().max(1) as f32).min(1.0);
    let arms = if k.armed { 1.0 } else { 0.5 };
    let days = w.meta.tick.saturating_sub(k.last_seen) / TICKS_PER_DAY;
    let fresh = 1.0 - (days as f32 / (2 * DAYS_PER_YEAR) as f32).min(1.0);
    many * arms * fresh
}

/// The place sets an envoy walking. False if there is no way in or no one to speak to.
pub fn send(w: &mut World, site: u32) {
    use crate::expedition::Edge;
    let tick = w.meta.tick;
    let Some(c) = target(w) else { return };
    let (home, cid) = (c.home, c.id);
    let Some(s) = w.overworld.sites.iter().find(|s| s.id == site).cloned() else {
        return;
    };
    if w.heralds.iter().any(|h| h.site == site) {
        return;
    }
    w.ensure_nav();
    let Some(edge) = [s.edge, Edge::North, Edge::East, Edge::South, Edge::West]
        .into_iter()
        .find_map(|e| crate::systems::expedition::edge_tile(w, e, home))
    else {
        return;
    };
    let grown = grown_of(w, cid);
    let portions = (grown.len() as u32 * PER_MEMBER).min(MOST);
    let a = w.spawn_agent(crate::agents::Species::Person, edge);
    if let Some((sp, people)) = crate::species::of_site(w, site) {
        crate::species::give(w, a, sp, Some(people));
    }
    if let Some(cu) = crate::species::culture_of_site(w, site) {
        crate::species::raise_in(w, a, cu);
    }
    if let Some(ag) = w.agents.iter_mut().find(|x| x.id == a) {
        ag.band = Some(HERALD);
        ag.needs.hunger = 0.8;
    }
    w.heralds.push(Herald {
        agent: a,
        site,
        site_name: s.name,
        portions,
        since: tick,
        stage: Stage::Coming,
        edge,
    });
}

fn grown_of(w: &World, cid: crate::ids::CommunityId) -> Vec<usize> {
    let tick = w.meta.tick;
    (0..w.agents.len())
        .filter(|&i| {
            let a = &w.agents[i];
            a.alive
                && a.species == crate::agents::Species::Person
                && a.community == Some(cid)
                && a.band.is_none()
                && !a.is_child(tick)
        })
        .collect()
}

/// Who an envoy speaks to: the keeper, else the eldest grown member.
fn spokesman(w: &World, cid: crate::ids::CommunityId) -> Option<usize> {
    crate::keepers::keeper_of(w, cid)
        .and_then(|id| idx(w, id))
        .or_else(|| {
            grown_of(w, cid)
                .into_iter()
                .min_by_key(|&i| (w.agents[i].born, w.agents[i].id))
        })
}

pub fn step(w: &mut World) {
    if w.heralds.is_empty() {
        return;
    }
    let tick = w.meta.tick;
    let mut k = 0;
    while k < w.heralds.len() {
        let h = w.heralds[k].clone();
        let Some(i) = idx(w, h.agent).filter(|&i| w.agents[i].alive) else {
            // Lost on the road: the demand never arrives, or the answer never gets home.
            w.heralds.remove(k);
            continue;
        };
        let pos = w.agents[i].pos;
        match h.stage {
            Stage::Coming => {
                let Some(c) = target(w) else {
                    w.heralds.remove(k);
                    continue;
                };
                let (cid, home) = (c.id, c.home);
                let Some(l) = spokesman(w, cid) else {
                    w.heralds[k].stage = Stage::GaveUp;
                    k += 1;
                    continue;
                };
                if tick.saturating_sub(h.since) > PATIENCE_DAYS * TICKS_PER_DAY {
                    w.heralds[k].stage = Stage::GaveUp;
                    k += 1;
                    continue;
                }
                let lp = w.agents[l].pos;
                if pos.dist(lp) <= 2 {
                    // A sleeper is not bargained with: the envoy waits until they are up.
                    if !w.agents[l].activity.is_asleep() {
                        speak(w, k, i, l, cid, home);
                    }
                } else if !matches!(w.agents[i].activity, Activity::Going { to, .. } if to.dist(lp) <= 2)
                    && !go(w, i, lp)
                {
                    // No way through: they give it up.
                    w.heralds.remove(k);
                    crate::systems::society::leave_valley(w, i);
                    continue;
                }
            }
            Stage::Home { .. } | Stage::GaveUp => {
                if pos.dist(h.edge) <= 2 {
                    let answer = match h.stage {
                        Stage::Home { paid } => Some(paid),
                        _ => None,
                    };
                    arrive_home(w, &h, answer);
                    crate::systems::society::leave_valley(w, i);
                    w.heralds.remove(k);
                    continue;
                } else if !matches!(w.agents[i].activity, Activity::Going { to, .. } if to == h.edge)
                    && !go(w, i, h.edge)
                {
                    w.heralds.remove(k);
                    crate::systems::society::leave_valley(w, i);
                    continue;
                }
            }
        }
        k += 1;
    }
}

/// The envoy has reached the one they came to speak to: the demand is made and answered there.
fn speak(w: &mut World, k: usize, i: usize, l: usize, cid: crate::ids::CommunityId, home: TilePos) {
    let tick = w.meta.tick;
    let h = w.heralds[k].clone();
    w.events.push(
        tick,
        Some(w.agents[l].pos),
        Severity::Major,
        EventKind::TributeDemanded {
            site: h.site_name.clone(),
            portions: h.portions,
        },
    );
    let here = crate::systems::settlement::Here::of(w, cid, home);
    let stock: Vec<(crate::ids::ItemId, crate::items::ItemKind, u32)> = w
        .items
        .iter()
        .filter(|it| it.kind.is_food() && !matches!(it.place, crate::items::ItemPlace::Carried(_)))
        .filter(|it| here.holds_item(it))
        .map(|it| (it.id, it.kind, it.count))
        .collect();
    let held: u32 = stock.iter().map(|x| x.2).sum();
    // Paying is a check with modifiers (`pay_chance`), rolled from a seeded stream. The others
    // are those standing near.
    // scaffold: the one spoken to decides alone; nobody else has a say, only an influence.
    let leader_lean = w.agents[l].beliefs.lean(Topic::Violence);
    let fear = fear_of(w, cid, h.site);
    let lp = w.agents[l].pos;
    let others: Vec<f32> = grown_of(w, cid)
        .into_iter()
        .filter(|&m| m != l && w.agents[m].pos.dist(lp) <= 12)
        .map(|m| w.agents[m].beliefs.lean(Topic::Violence))
        .collect();
    let others_lean = if others.is_empty() {
        0.0
    } else {
        others.iter().sum::<f32>() / others.len() as f32
    };
    let chance = pay_chance(held, h.portions, leader_lean, fear, others_lean);
    let roll = crate::rng::stream(
        w.meta.seed,
        &[crate::rng::purpose::THREATS, 0x7A1D, h.site as u64, tick],
    )
    .gen_range(0.0..1.0);
    let pay = roll < chance;
    let envoy = w.agents[i].id;
    if pay {
        let mut left = h.portions;
        for (id, kind, count) in stock {
            if left == 0 {
                break;
            }
            let n = count.min(left);
            w.consume_item(id, n, "handed to an envoy");
            w.create_item(
                kind,
                n,
                crate::items::ItemPlace::Carried(envoy),
                0.6,
                "tribute",
            );
            left -= n;
        }
        w.events.push(
            tick,
            Some(w.agents[l].pos),
            Severity::Major,
            EventKind::TributePaid {
                site: h.site_name.clone(),
                portions: h.portions,
            },
        );
    } else {
        w.events.push(
            tick,
            Some(w.agents[l].pos),
            Severity::Major,
            EventKind::TributeRefused {
                site: h.site_name.clone(),
                portions: h.portions,
            },
        );
    }
    // Told the usual way: those standing near when the answer is given have it first-hand, and
    // carry it on in their own talk.
    let at = w.agents[l].pos;
    let (valence, salience) = if pay { (-0.2, 0.6) } else { (-0.1, 0.5) };
    let near: Vec<usize> = grown_of(w, cid)
        .into_iter()
        .filter(|&m| w.agents[m].pos.dist(at) <= 12)
        .collect();
    for m in near {
        w.agents[m].remember(
            tick,
            crate::mind::MemKind::Hardship,
            crate::mind::Subject::Person(envoy),
            valence,
            salience,
            None,
        );
    }
    w.heralds[k].stage = Stage::Home { paid: pay };
}

/// The envoy is home. With an answer, the place lets its grudge go (paid), or keeps it and adds to
/// it (refused). With none (`None`: nobody was asked) the grudge is as it was.
fn arrive_home(w: &mut World, h: &Herald, answer: Option<bool>) {
    let tick = w.meta.tick;
    let Some(s) = w.overworld.sites.iter_mut().find(|s| s.id == h.site) else {
        return;
    };
    match answer {
        Some(true) => {
            s.grudge = 0;
            s.grudge_set_aside_until = tick + SET_ASIDE_DAYS * TICKS_PER_DAY;
        }
        Some(false) => s.grudge = s.grudge.saturating_add(2),
        None => {}
    }
}
