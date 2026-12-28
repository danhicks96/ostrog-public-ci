//! What each person knows of food strangers have taken from the stores (#2014).
//!
//! A theft changes nobody's mind by itself. Whoever sees the thief at the food knows of it. One
//! nobody saw leaves a gap in the stores, and somebody at the store may notice it: a large share
//! gone is plain, a handful out of a full store easily passes, and a careful person looks closer.
//! From there it goes from person to person in talk, counted as far as the teller is believed.
//! Somebody who saw nothing, found nothing and was told nothing carries on as before. The worry
//! wears down over quiet nights, and a new theft renews it.

use serde::{Deserialize, Serialize};

use crate::ids::{AgentId, TilePos};
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

/// How near the store somebody must stand to look over what lies there, in tiles.
const LOOKS_OVER: i32 = 3;
/// Quiet days after which a known theft worries somebody half as much.
// scaffold: a feel constant for how fast vigilance wears off (HALF_DAYS), for the maintainer to set.
const HALF_DAYS: f32 = 7.0;
/// Portions known to be gone at which the worry is half of what it can be.
// scaffold: a feel constant for how much missing food worries somebody (HALF_PORTIONS), for the maintainer to set.
const HALF_PORTIONS: f32 = 3.0;

/// What one person knows of thefts by strangers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Known {
    /// Portions they reckon were taken, as far as they believe it.
    pub portions: f32,
    /// The tick of the latest theft they know of.
    pub last: u64,
    /// Who told them; `None` when they saw it or found the gap themselves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<AgentId>,
}

impl Known {
    pub fn is_none(&self) -> bool {
        self.portions <= 0.0
    }

    /// What is left of it at `now`, in portions: it wears down with the quiet days since.
    fn fresh(&self, now: u64) -> f32 {
        let days = now.saturating_sub(self.last) as f32 / TICKS_PER_DAY as f32;
        self.portions / (1.0 + days / HALF_DAYS)
    }

    /// How much it worries them at `now`, 0..1: nothing at none known, more the more was taken.
    pub fn worry(&self, now: u64) -> f32 {
        let p = self.fresh(now);
        p / (p + HALF_PORTIONS)
    }

    /// They saw it, or found the gap: it adds to what they still carry from before.
    fn add(&mut self, portions: f32, now: u64) {
        *self = Known {
            portions: self.fresh(now) + portions,
            last: now,
            from: None,
        };
    }
}

/// Food gone from the stores that a thief took: the gap in a stack, there to be noticed.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    pub at: TilePos,
    pub tick: u64,
    pub taken: u32,
    /// What was left of the stack.
    pub left: u32,
    /// Raised by one each time the gap is looked over, so no two looks share a roll.
    #[serde(default)]
    pub looks: u32,
}

/// `thief` of an unwelcome band has just taken `taken` portions at `at`, leaving `left`. Those
/// awake who can see it know at once; the gap stays for the others to find.
pub(crate) fn took(w: &mut World, at: TilePos, taken: u32, left: u32) {
    let now = w.meta.tick;
    let Some(c) = store_of(w, at) else { return };
    let cid = w.communities[c].id;
    for i in crate::mind::perception::witnesses(w, at, crate::mind::perception::SIGHT_RADIUS, false)
    {
        let sees = w.agents[i].pos.dist(at)
            <= crate::systems::perceive::sight_radius(w, &w.agents[i], now);
        if sees && w.agents[i].community == Some(cid) && w.agents[i].band.is_none() {
            w.agents[i].known_thefts.add(taken as f32, now);
        }
    }
    // Armful after armful from one place in one night is one gap.
    if let Some(g) = w.communities[c]
        .gaps
        .iter_mut()
        .find(|g| g.at == at && now.saturating_sub(g.tick) < TICKS_PER_DAY / 2)
    {
        g.taken += taken;
        g.left = left;
        return;
    }
    w.communities[c].gaps.push(Gap {
        at,
        tick: now,
        taken,
        left,
        looks: 0,
    });
}

/// A thief was caught at the stores or on the way out: whoever raised the alarm, and whoever it
/// woke, knows that strangers came for the food, though none of it was lost.
pub(crate) fn caught(w: &mut World, who: &[AgentId], portions: u32) {
    let now = w.meta.tick;
    for a in w.agents.iter_mut().filter(|a| who.contains(&a.id)) {
        a.known_thefts.add(portions.max(1) as f32, now);
    }
}

/// The community whose stores lie at `at`: the nearest standing one.
fn store_of(w: &World, at: TilePos) -> Option<usize> {
    (0..w.communities.len())
        .filter(|&c| !w.communities[c].dissolved && w.communities[c].home.dist(at) <= 60)
        .min_by_key(|&c| (w.communities[c].home.dist(at), w.communities[c].id))
}

/// Hourly: whoever is up and about at a store may notice that food has gone from it.
pub(crate) fn hourly(w: &mut World) {
    let now = w.meta.tick;
    if now % TICKS_PER_HOUR != 480 {
        return;
    }
    for c in 0..w.communities.len() {
        if w.communities[c].gaps.is_empty() {
            continue;
        }
        let cid = w.communities[c].id;
        let mut gaps = std::mem::take(&mut w.communities[c].gaps);
        for g in gaps.iter_mut() {
            g.looks += 1;
            let near = crate::mind::perception::witnesses(w, g.at, LOOKS_OVER, true);
            for i in near {
                let a = &w.agents[i];
                // Whoever knows of a theft since then has nothing new to find here.
                if a.community != Some(cid)
                    || a.band.is_some()
                    || (!a.known_thefts.is_none() && a.known_thefts.last >= g.tick)
                {
                    continue;
                }
                let p = notices(g, a, now);
                let mut r = stream(
                    w.meta.seed,
                    &[
                        purpose::THREATS,
                        0x7EF7,
                        a.id.0 as u64,
                        g.tick,
                        g.looks as u64,
                    ],
                );
                let who = a.id;
                if crate::check::check(
                    w,
                    "thefts.finds_food_gone",
                    Some(who),
                    &mut r,
                    crate::check::Mode::Float32(p),
                )
                .passed
                {
                    w.agents[i].known_thefts.add(g.taken as f32, now);
                }
            }
        }
        // By the next day or so the stores have been drawn on and added to, and the gap can no
        // longer be told from what the settlement itself used.
        gaps.retain(|g| blur(g, now) > 0.05);
        w.communities[c].gaps = gaps;
    }
}

/// How plainly a gap still shows, 1 when new and fading as the stores are used.
fn blur(g: &Gap, now: u64) -> f32 {
    let days = now.saturating_sub(g.tick) as f32 / TICKS_PER_DAY as f32;
    (1.0 - days / 2.0).max(0.0)
}

/// How likely `a` is to notice the gap in an hour spent by the store: by the share that is gone,
/// how careful they are, how worn out, and how long ago it was.
pub fn notices(g: &Gap, a: &crate::agents::Agent, now: u64) -> f32 {
    let share = g.taken as f32 / (g.taken + g.left).max(1) as f32;
    let care = a.dispositions.unwrap_or_default().caution.clamp(0.0, 1.0);
    let alert = 0.5 + 0.5 * a.needs.rest.clamp(0.0, 1.0);
    share * (0.5 + 0.5 * care) * alert * blur(g, now)
}

/// At the end of a talk each tells the other of a theft the other has not heard of, if willing;
/// the listener counts it as far as they trust the teller.
pub fn on_talk(w: &mut World, i: usize, j: usize) {
    for (t, l) in [(i, j), (j, i)] {
        let known = w.agents[t].known_thefts;
        let had = w.agents[l].known_thefts;
        if known.is_none() || (!had.is_none() && had.last >= known.last) {
            continue;
        }
        let (teller, listener) = (w.agents[t].id, w.agents[l].id);
        let feud = crate::feuds::across(w, teller, listener);
        if !crate::mind::telling::willing(&w.agents[t], listener, feud) {
            continue;
        }
        let trust = crate::mind::telling::trust(&w.agents[l], teller).clamp(0.0, 1.0);
        let told = known.portions * trust;
        // What they knew before is part of the same tale: the greater reckoning stands.
        if told > 0.0 {
            w.agents[l].known_thefts = Known {
                portions: told.max(had.fresh(known.last)),
                last: known.last,
                from: Some(teller),
            };
        }
    }
}
