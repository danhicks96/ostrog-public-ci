//! Whether somebody from a band goes for a store they know is watched (#2014).
//!
//! Until somebody is shouted at, nothing holds a raider back. Once a watcher has called out, those
//! who were there and those who heard it or were told at the camp know that the place is watched.
//! Each then weighs it against their own hunger. Everybody is on edge for the first hours; that the
//! place is watched is remembered for days, and more so each time it happens there. Another store
//! feels safer than the one they were chased from. Somebody who knows nothing of it goes as before.

use serde::{Deserialize, Serialize};

use crate::ids::{AgentId, TilePos};
use crate::mind::beliefs::Topic;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

/// Shouts this near one another, in tiles, are about the same place.
const SAME_PLACE: i32 = 8;
/// How near somebody back from the raid must be to tell the others, in tiles.
const TELLS: i32 = 4;
/// Days after which being shouted off is remembered half as strongly.
// scaffold: a feel constant for how long a place is remembered as watched (HALF_DAYS), for the maintainer to set.
const HALF_DAYS: f32 = 3.0;

/// A place where a watcher shouted at one of the band, as this person knows it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Watched {
    pub at: TilePos,
    /// The tick of the latest shout there.
    pub tick: u64,
    /// How many times, worn down with the days between them.
    pub times: f32,
    /// They were the one shouted at, not only told of it.
    pub own: bool,
}

impl Watched {
    fn fresh(&self, now: u64) -> f32 {
        let days = now.saturating_sub(self.tick) as f32 / TICKS_PER_DAY as f32;
        self.times / (1.0 + days / HALF_DAYS)
    }
}

/// A watcher at `call` shouted at `raider`, who stood at `at`. They know it, and so does whoever of the band
/// is awake to hear it.
pub(crate) fn shouted_off(
    w: &mut World,
    members: &[AgentId],
    raider: AgentId,
    (at, call): (TilePos, TilePos),
    reach: i32,
) {
    let now = w.meta.tick;
    let grid = &w.grid;
    for a in w
        .agents
        .iter_mut()
        .filter(|a| a.alive && members.contains(&a.id))
    {
        let own = a.id == raider;
        if own
            || (!a.activity.is_asleep()
                && crate::systems::perceive::hears_call(grid, call, a, reach))
        {
            learn(
                &mut a.watched,
                Watched {
                    at,
                    tick: now,
                    times: 1.0,
                    own,
                },
                now,
            );
        }
    }
}

/// Adds a shout to what somebody knows. Two raiders shouted at together are one shout, and shouts
/// near one another are about one place.
fn learn(known: &mut Vec<Watched>, mut new: Watched, now: u64) {
    known.retain(|x| {
        let same = x.at.dist(new.at) <= SAME_PLACE;
        if same {
            new.own |= x.own;
            if x.tick == new.tick {
                new.times = new.times.max(x.times);
            } else {
                new.times += x.fresh(now);
            }
        }
        !same
    });
    known.push(new);
}

/// Those back at the camp tell whoever is awake beside them where they were shouted at.
pub(crate) fn tell_the_camp(w: &mut World, members: &[AgentId]) {
    let here: Vec<usize> = (0..w.agents.len())
        .filter(|&i| {
            let a = &w.agents[i];
            a.alive && members.contains(&a.id) && !a.activity.is_asleep()
        })
        .collect();
    for &t in &here {
        for n in 0..w.agents[t].watched.len() {
            let told = Watched {
                own: false,
                ..w.agents[t].watched[n]
            };
            for &l in &here {
                let near = w.agents[t].pos.z == w.agents[l].pos.z
                    && w.agents[t].pos.dist(w.agents[l].pos) <= TELLS;
                if l == t || !near {
                    continue;
                }
                let known = &mut w.agents[l].watched;
                let here = |x: &Watched| x.at.dist(told.at) <= SAME_PLACE;
                // The same tale, told again, adds nothing; a later one brings it up to date.
                if known.iter().any(|x| here(x) && x.tick >= told.tick) {
                    continue;
                }
                let own = known.iter().any(|x| here(x) && x.own);
                known.retain(|x| !here(x));
                known.push(Watched { own, ..told });
            }
        }
    }
}

/// How much what `a` knows holds them back from going to `to` now. Nothing known, nothing held.
/// The last shout has everybody on edge wherever they go, the more so the more there were, and
/// that wears off within hours. That a place is watched is remembered for days, there most of all.
pub fn dread(a: &crate::agents::Agent, to: TilePos, now: u64) -> f32 {
    let Some(last) = a.watched.iter().map(|x| x.tick).max() else {
        return 0.0;
    };
    // scaffold: how hard a shout holds a raider back (on edge, a watched place, another place, told of it, caution) are feel constants, for the maintainer to set.
    let felt = |x: &Watched| x.fresh(now) * if x.own { 1.0 } else { 0.8 };
    let share = |n: f32| n / (n + 1.0);
    let hours = now.saturating_sub(last) as f32 / TICKS_PER_HOUR as f32;
    let on_edge = 2.0 * share(a.watched.iter().map(felt).sum()) / (1.0 + 2.0 * hours);
    let place = a
        .watched
        .iter()
        .map(|x| 0.9 * share(felt(x)) * (1.0 - x.at.dist(to) as f32 / 16.0).clamp(0.3, 1.0))
        .fold(0.0, f32::max);
    let care = 0.75 + 0.5 * a.dispositions.unwrap_or_default().caution.clamp(0.0, 1.0);
    (on_edge + place) * care
}

/// How much member `i` of band `k` wants to go for food: their own hunger, what the band still
/// lacks, and how readily they turn to force.
pub fn pull(w: &World, k: usize, i: usize) -> f32 {
    // scaffold: the raider's pull (hunger, what the band still lacks, a lean to force) are feel constants, for the maintainer to set.
    let (a, b) = (&w.agents[i], &w.bands[k]);
    let unmet = 1.0 - (b.taken as f32 / b.want.max(1) as f32).min(1.0);
    0.7 * (1.0 - a.needs.hunger.clamp(0.0, 1.0))
        + 0.2 * unmet
        + 0.2 * a.beliefs.lean(Topic::Violence)
}

/// Whether member `i` of band `k` goes for what lies at `to`.
pub fn goes(w: &World, k: usize, i: usize, to: TilePos) -> bool {
    let d = dread(&w.agents[i], to, w.meta.tick);
    d <= 0.0 || pull(w, k, i) > d
}
