//! Bonds (OST-444): a faint, bounded lean toward or against someone that a person did not
//! earn by meeting them. It is not an opinion and does not move one: it is a separate, slowly
//! fading record that later items read (a child's inherited family friends and enemies, and
//! whoever has been wronged). A bond that nothing confirms fades to nothing.

use crate::ids::AgentId;
use serde::{Deserialize, Serialize};

/// What the bond is. Append-only: saved order must hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BondKind {
    /// Taken from the family at coming of age: friends are welcome, enemies are watched.
    Inherited,
    /// Wronged by them, and not yet over it.
    Wronged,
}

impl BondKind {
    /// Share kept each day.
    pub fn keep_per_day(self) -> f32 {
        match self {
            BondKind::Inherited => 0.97,
            BondKind::Wronged => 0.99,
        }
    }
}

/// A bond never grows past this either way.
pub const CAP: f32 = 0.5;
/// Below this a bond is gone.
pub const FLOOR: f32 = 0.02;
/// Most bonds held at once; the weakest give way.
pub const MAX_BONDS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bond {
    pub kind: BondKind,
    pub toward: AgentId,
    /// -CAP..CAP: positive is a lean toward them, negative against.
    pub weight: f32,
    pub since: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bonds {
    pub list: Vec<Bond>,
}

impl Bonds {
    /// Add to the bond of this kind toward this person (they stack, bounded by `CAP`).
    pub fn add(&mut self, kind: BondKind, toward: AgentId, weight: f32, now: u64) {
        if weight.abs() < FLOOR {
            return;
        }
        if let Some(b) = self
            .list
            .iter_mut()
            .find(|b| b.kind == kind && b.toward == toward)
        {
            b.weight = (b.weight + weight).clamp(-CAP, CAP);
            return;
        }
        if self.list.len() >= MAX_BONDS {
            let weakest = self
                .list
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.weight.abs().total_cmp(&b.1.weight.abs()))
                .map(|x| x.0);
            if let Some(k) = weakest {
                if self.list[k].weight.abs() >= weight.abs() {
                    return;
                }
                self.list.remove(k);
            }
        }
        self.list.push(Bond {
            kind,
            toward,
            weight: weight.clamp(-CAP, CAP),
            since: now,
        });
    }
    /// The bond of this kind toward them, 0 when none.
    pub fn of(&self, kind: BondKind, toward: AgentId) -> f32 {
        self.list
            .iter()
            .find(|b| b.kind == kind && b.toward == toward)
            .map(|b| b.weight)
            .unwrap_or(0.0)
    }
    /// All bonds toward them together, bounded by `CAP`.
    pub fn toward(&self, who: AgentId) -> f32 {
        self.list
            .iter()
            .filter(|b| b.toward == who)
            .map(|b| b.weight)
            .sum::<f32>()
            .clamp(-CAP, CAP)
    }
    /// A day passes: each bond fades by its kind's rate, and the faded are dropped.
    pub fn fade_day(&mut self) {
        for b in self.list.iter_mut() {
            b.weight *= b.kind.keep_per_day();
        }
        self.list.retain(|b| b.weight.abs() >= FLOOR);
    }
}

/// What a child takes from the family at coming of age (OST-444): from each parent, the
/// strongest of their feelings (opinion of 0.4 or more either way) toward living adults of the
/// child's community, at a third of the parent's opinion, three at most, strongest first.
pub fn inherit(w: &mut crate::world_state::World, child: usize) {
    let tick = w.meta.tick;
    let me = w.agents[child].id;
    let cid = w.agents[child].community;
    let parents: Vec<AgentId> = [w.agents[child].mother, w.agents[child].father]
        .into_iter()
        .flatten()
        .collect();
    let mut taken: Vec<(AgentId, f32)> = Vec::new();
    for p in &parents {
        let Some(pa) = w.agents.iter().find(|a| a.id == *p) else {
            continue;
        };
        for (other, r) in pa.relationships.iter() {
            if *other == me || parents.contains(other) || r.opinion.abs() < 0.4 {
                continue;
            }
            let Some(oa) = w.agents.iter().find(|a| a.id == *other) else {
                continue;
            };
            if !oa.alive
                || oa.species != crate::agents::Species::Person
                || oa.is_child(tick)
                || oa.community != cid
            {
                continue;
            }
            match taken.iter_mut().find(|t| t.0 == *other) {
                Some(t) => t.1 += r.opinion / 3.0,
                None => taken.push((*other, r.opinion / 3.0)),
            }
        }
    }
    taken.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
    for (other, wt) in taken.into_iter().take(3) {
        w.agents[child]
            .bonds
            .add(BondKind::Inherited, other, wt, tick);
    }
}
