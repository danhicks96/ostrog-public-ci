//! A scenario supplies a reason to act. The ordinary chooser, travel, sight and
//! conversation decide what follows. Classic worlds never allocate these records.
use crate::agents::Agent;
use crate::ids::{AgentId, TilePos};
use crate::mind::{perception, Activity};
use crate::opening::{SurvivorState, RUMOUR_DAYS};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::World;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Premise {
    #[default]
    Classic,
    MissingSeven,
}

impl Premise {
    pub(crate) fn classic(&self) -> bool {
        *self == Self::Classic
    }
}

/// A statement about an encounter, never a claim about the person's current health.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Account {
    slot: u8,
    alive: bool,
    witnessed: u64,
    witness: AgentId,
    via: AgentId,
    learned: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Trail {
    id: AgentId,
    household: u8,
    // One short outing at a time, with the choice renewed at each vantage point.
    attempts: Vec<(u64, TilePos)>,
    checked: BTreeMap<u8, u64>,
    walking: Option<TilePos>,
    lead: Option<(u8, u64)>,
    legs: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Crossing {
    founders: Vec<Trail>,
    // Keep slot identity even after reunite changes a slot to Starting.
    missing: Vec<(u8, AgentId, u8)>,
    accounts: BTreeMap<AgentId, Vec<Account>>,
}

impl Crossing {
    pub(crate) fn new(w: &World, founders: Vec<(AgentId, u8)>) -> Self {
        let households = crate::past::households(w.meta.seed);
        Self {
            founders: founders
                .into_iter()
                .map(|(id, slot)| Trail {
                    id,
                    household: households[slot as usize],
                    attempts: Vec::new(),
                    checked: BTreeMap::new(),
                    walking: None,
                    lead: None,
                    legs: 0,
                })
                .collect(),
            missing: w
                .survivor_pool
                .iter()
                .filter_map(|s| match s.state {
                    SurvivorState::Lost { agent, .. } => {
                        Some((s.index, agent, households[s.index as usize]))
                    }
                    _ => None,
                })
                .collect(),
            accounts: BTreeMap::new(),
        }
    }

    fn account(&self, id: AgentId, slot: u8) -> Option<&Account> {
        self.accounts.get(&id)?.iter().find(|r| r.slot == slot)
    }

    pub(crate) fn is_founder(&self, id: AgentId) -> bool {
        self.founders.iter().any(|t| t.id == id)
    }

    pub fn known(&self, id: AgentId) -> usize {
        self.accounts.get(&id).map_or(0, Vec::len)
    }

    pub fn legs(&self, id: AgentId) -> u64 {
        self.founders
            .iter()
            .find(|t| t.id == id)
            .map_or(0, |t| t.legs)
    }

    pub(crate) fn unresolved(&self, id: AgentId) -> impl Iterator<Item = u8> + '_ {
        self.missing
            .iter()
            .filter(move |(slot, _, _)| self.account(id, *slot).is_none())
            .map(|m| m.0)
    }

    pub(crate) fn witness(&mut self, id: AgentId, subject: AgentId, alive: bool, tick: u64) {
        let Some(&(slot, _, _)) = self.missing.iter().find(|m| m.1 == subject) else {
            return;
        };
        if self.account(id, slot).is_none() {
            self.accounts.entry(id).or_default().push(Account {
                slot,
                alive,
                witnessed: tick,
                witness: id,
                via: id,
                learned: tick,
            });
        }
    }

    // Only the participants in a good conversation can pass on an answer.
    // Keep the first source and date. Retelling never refreshes the observation.
    pub(crate) fn exchange(&mut self, a: AgentId, b: AgentId, now: u64) {
        for (from, to) in [(a, b), (b, a)] {
            if self.known(to) == self.missing.len() {
                continue;
            }
            let Some(records) = self.accounts.get(&from) else {
                continue;
            };
            for r in records.clone() {
                if self.account(to, r.slot).is_none() {
                    self.accounts.entry(to).or_default().push(Account {
                        via: from,
                        learned: now,
                        ..r
                    });
                }
            }
        }
    }

    pub fn searching(&self, a: &Agent) -> bool {
        self.founders.iter().any(|t| {
            t.id == a.id
                && t.walking
                    .is_some_and(|p| matches!(a.activity, Activity::Going {to,..} if to == p))
        })
    }

    /// No access to any missing person's position, health or pool state here.
    pub(crate) fn offer(&self, w: &World, a: &Agent) -> Option<(f32, Option<u8>, TilePos)> {
        let t = self.founders.iter().find(|t| t.id == a.id)?;
        let now = w.meta.tick;
        if self.known(a.id) == self.missing.len()
            || a.body.needs_care()
            || a.journey.is_some()
            || a.held.is_some()
            || a.needs.thirst < 0.55
            || a.community.is_none()
        {
            return None;
        }
        let nav = w.nav.as_ref()?;
        let safe = |p| {
            w.grid.in_bounds(p)
                && w.grid.walkable(p)
                && nav.reach(a.pos, p)
                && !crate::systems::decide::unsafe_ground(w, p)
                && !crate::experience::avoiding(w, a, p)
        };
        let d = a.current_dispositions().unwrap_or_default();
        let kin = |slot| {
            self.missing
                .iter()
                .any(|m| m.0 == slot && m.2 == t.household)
        };
        let mut lead = None;
        // An interruption should not exhaust a lead, but a failed path must
        // not keep winning every choice either.
        let last = t.attempts.last();
        for r in &a.heard {
            let age = now.saturating_sub(r.heard);
            if age >= RUMOUR_DAYS * TICKS_PER_DAY
                || !self.unresolved(a.id).any(|s| s == r.who)
                || t.checked.get(&r.who).is_some_and(|&tick| tick >= r.heard)
                || last.is_some_and(|(when, at)| {
                    r.at == *at && now.saturating_sub(*when) < TICKS_PER_HOUR
                })
                || !safe(r.at)
            {
                continue;
            }
            let trust = r.from.map_or(1.0, |id| 0.85 + 0.25 * a.opinion_of(id));
            let fresh = 1.0 - age as f32 / (RUMOUR_DAYS * TICKS_PER_DAY) as f32;
            let score = (0.75 + 0.3 * fresh + if kin(r.who) { 0.35 } else { 0.0 })
                * trust
                * a.place_multiplier(r.at, now);
            if lead.is_none_or(|(best, _, _)| score > best) {
                lead = Some((score, Some(r.who), r.at));
            }
        }
        if lead.is_some() {
            return lead;
        }
        // Budget time by recent attempts, including paths that turned out to be blocked.
        let recent = t
            .attempts
            .iter()
            .filter(|(when, _)| now.saturating_sub(*when) < TICKS_PER_DAY)
            .count();
        if recent >= 4 + (4.0 * d.curiosity) as usize {
            return None;
        }
        let close = self.unresolved(a.id).any(kin);
        let mut best = None;
        // Prefer open, unvisited ground. The stable tie-break varies the first bearing
        // by person without rolling for the location of a lost companion.
        const DIR: [(i32, i32); 8] = [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ];
        for n in 0..8 {
            let (x, y) = DIR[(n + 3 * a.id.0 as usize) % 8];
            for dist in [12, 8, 4] {
                let p = a.pos.offset(dist * x, dist * y, 0);
                if !w.grid.in_bounds(p) || !perception::can_see(&w.grid, a.pos, p) || !safe(p) {
                    continue;
                }
                let novelty = t
                    .attempts
                    .iter()
                    .map(|(_, q)| q.dist(p))
                    .min()
                    .unwrap_or(24)
                    .min(24);
                if novelty < 4 {
                    continue;
                }
                let value = novelty
                    + dist
                    + (p.dist(w.meta.founding_site) - a.pos.dist(w.meta.founding_site))
                        .clamp(-6, 6);
                let value = value as f32
                    * a.place_multiplier(p, now)
                    * (0.7 + 0.3 * a.experience.freshness(p, now));
                if best.is_none_or(|(v, _)| value > v) {
                    best = Some((value, p));
                }
                break;
            }
        }
        let (_, at) = best?;
        let stamina = a.needs.rest.min(a.needs.thirst).min(a.needs.hunger);
        let score = (0.48 + 0.22 * d.curiosity + 0.18 * d.warmth - 0.16 * d.caution
            + if close { 0.18 } else { 0.0 })
            * stamina
            * a.place_multiplier(at, now)
            / (1.0 + recent as f32 * (0.12 + 0.16 * d.caution));
        Some((score, None, at))
    }

    pub(crate) fn depart(
        &mut self,
        a: &Agent,
        slot: Option<u8>,
        at: TilePos,
        now: u64,
    ) -> Option<(String, String)> {
        let left = self.unresolved(a.id).count();
        let t = self.founders.iter_mut().find(|t| t.id == a.id)?;
        let starting = t
            .attempts
            .last()
            .is_none_or(|(last, _)| now.saturating_sub(*last) >= TICKS_PER_HOUR);
        if t.attempts.len() >= 32 {
            t.attempts.remove(0);
        }
        t.attempts.push((now, at));
        t.walking = Some(at);
        t.legs += 1;
        t.lead = slot.and_then(|s| a.heard.iter().find(|r| r.who == s).map(|r| (s, r.heard)));
        if slot.is_some() {
            Some((
                "followed a lead about the missing".into(),
                "someone had been seen that way".into(),
            ))
        } else if starting {
            Some((
                "went looking for the others".into(),
                format!("there was still no answer for {left} of the missing"),
            ))
        } else {
            None
        }
    }

    pub fn headline(&self, w: &World) -> String {
        let answered = self
            .missing
            .iter()
            .filter(|m| {
                self.founders
                    .iter()
                    .any(|t| self.account(t.id, m.0).is_some())
            })
            .count();
        let mut text = format!(
            "The Missing Seven  ·  {answered} of {} accounted for",
            self.missing.len()
        );
        if let Some(a) = w.agents.iter().find(|a| a.alive && self.searching(a)) {
            let _ = write!(text, "  ·  {} is searching", a.name);
        }
        text
    }

    pub fn journal(&self, w: &World) -> String {
        let mut out = format!(
            "\n[b]{}[/b]\nTen stepped through together. Only three arrived at the stone.\n",
            self.headline(w)
        );
        if self
            .founders
            .iter()
            .all(|t| self.known(t.id) == self.missing.len())
        {
            out.push_str(
                "All three learned what became of the seven. Their lives in the region continue.\n",
            );
        }
        let away = |id| w.overworld.away.iter().find(|a| a.id == id);
        let person = |id| w.agents.iter().find(|a| a.id == id).or_else(|| away(id));
        let name = |id| person(id).map_or("a companion", |a| a.name.as_str());
        for t in &self.founders {
            let Some(a) = person(t.id) else {
                continue;
            };
            let state = if !a.alive {
                "died"
            } else if away(t.id).is_some() {
                "away"
            } else if self.known(a.id) == self.missing.len() {
                "knows all seven accounts"
            } else if self.searching(a) {
                "searching"
            } else {
                "still seeking answers"
            };
            let _ = writeln!(
                out,
                "\n[b]{}[/b]  ·  {state}  ·  {} accounts",
                a.name,
                self.known(a.id)
            );
            if t.legs > 0 {
                let _ = writeln!(out, "Search walks begun  ·  {}", t.legs);
            }
            for r in self.accounts.get(&a.id).into_iter().flatten() {
                let Some(subject) = self.missing.iter().find(|m| m.0 == r.slot) else {
                    continue;
                };
                let fate = if r.alive {
                    "was seen alive"
                } else {
                    "had died"
                };
                let day = r.witnessed.saturating_sub(w.meta.epoch) / TICKS_PER_DAY + 1;
                let source = if r.via == a.id {
                    "firsthand".to_owned()
                } else {
                    let learned = r.learned.saturating_sub(w.meta.epoch) / TICKS_PER_DAY + 1;
                    if r.witness == r.via {
                        format!("from {} on day {learned}", name(r.via))
                    } else {
                        format!(
                            "from {} on day {learned}, first seen by {}",
                            name(r.via),
                            name(r.witness)
                        )
                    }
                };
                let _ = writeln!(out, "{} {fate}  ·  day {day}  ·  {source}", name(subject.1));
            }
            let leads = a
                .heard
                .iter()
                .filter(|r| {
                    self.unresolved(a.id).any(|s| s == r.who)
                        && t.checked.get(&r.who).is_none_or(|&tick| tick < r.heard)
                        && w.meta.tick.saturating_sub(r.heard) < RUMOUR_DAYS * TICKS_PER_DAY
                })
                .count();
            if leads > 0 {
                let _ = writeln!(out, "Unverified leads  ·  {leads}");
            }
        }
        out
    }
}

/// A later personal encounter can also bring the news, even after someone
/// elsewhere resolved the original discovery. Never use an event feed as a sense.
pub(crate) fn observe(w: &mut World) {
    let Some(c) = &mut w.meta.crossing else {
        return;
    };
    for n in 0..c.founders.len() {
        let id = c.founders[n].id;
        let Some(a) = w.agents.iter().find(|a| a.id == id) else {
            continue;
        };
        let searching = c.searching(a);
        let trail = &mut c.founders[n];
        // Checking a lead and witnessing a later encounter both require sight.
        // Hearing an account in conversation is independent of this check.
        let available =
            a.alive && a.journey.is_none() && !a.activity.is_asleep() && perception::has_sight(a);
        if available
            && trail
                .walking
                .is_some_and(|p| a.pos.dist(p) <= 3 && perception::can_see(&w.grid, a.pos, p))
        {
            if let Some((slot, heard)) = trail.lead.take() {
                trail.checked.insert(slot, heard);
            }
        }
        if !searching {
            trail.walking = None;
            trail.lead = None;
        }
        if !available || c.known(id) == c.missing.len() {
            continue;
        }
        for k in 0..c.missing.len() {
            let (slot, subject, _) = c.missing[k];
            if c.account(id, slot).is_some()
                || !w.survivor_pool.iter().any(|s| {
                    s.index == slot && !matches!(s.state, SurvivorState::Lost { found: false, .. })
                })
            {
                continue;
            }
            let Some(other) = w.agents.iter().find(|o| o.id == subject) else {
                continue;
            };
            if other.journey.is_none()
                && (!other.alive || !other.activity.is_asleep())
                && a.pos.dist(other.pos) <= if other.alive { 5 } else { 3 }
                && perception::can_see(&w.grid, a.pos, other.pos)
            {
                c.witness(id, subject, other.alive, w.meta.tick);
            }
        }
    }
}
