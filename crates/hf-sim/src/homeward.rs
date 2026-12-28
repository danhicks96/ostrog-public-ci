//! Somebody who stormed out, found no way out and turned back (#87, W1098): they are not left
//! belonging nowhere. A record of the community they left (`Agent::left_from`) is set where a
//! community is left (`World::leave_community`) and cleared when they join one. Once they have
//! turned back (not leaving, not exiled), each is weighed, once, on whether they want to go
//! home: by what they think of those there, whether kin are there and how low their mood is. A
//! small child with a parent at home is simply taken back by them. Who wants to goes home on
//! foot; who does not stays away by choice, and a line says so. At home they are not strangers:
//! those there weigh them by what they think of them and whether their own are among them.
//! Nothing is a clock, and nobody is made to return.

use crate::agents::Species;
use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, CommunityId, TilePos};
use crate::mind::Activity;
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// How near the home they are taken as being at it, in tiles (as a newcomer is judged).
const AT_HOME: i32 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Homeward {
    /// Not yet weighed.
    Undecided,
    /// Going home, on foot.
    Heading,
    /// Staying away, by choice or because their own would not have them; a line says so.
    Away,
}

/// The community a person left and what became of the wish to go back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LeftFrom {
    pub community: CommunityId,
    pub at: u64,
    pub choice: Homeward,
}

/// Their own people of `cid` who are alive: kin of `who` among the members.
fn kin_at_home(w: &World, who: usize, cid: CommunityId) -> bool {
    let a = &w.agents[who];
    w.agents.iter().any(|m| {
        m.alive
            && m.community == Some(cid)
            && (a.partner == Some(m.id)
                || a.mother == Some(m.id)
                || a.father == Some(m.id)
                || a.children.contains(&m.id))
    })
}

fn parent_at_home(w: &World, who: usize, cid: CommunityId) -> bool {
    let a = &w.agents[who];
    w.agents.iter().any(|m| {
        m.alive && m.community == Some(cid) && (a.mother == Some(m.id) || a.father == Some(m.id))
    })
}

pub fn step(w: &mut World) {
    if w.meta.tick % TICKS_PER_HOUR != 700 {
        return;
    }
    let tick = w.meta.tick;
    let day = tick / TICKS_PER_DAY;
    for i in 0..w.agents.len() {
        let a = &w.agents[i];
        if !a.alive
            || a.species != Species::Person
            || a.community.is_some()
            || a.leaving
            || a.exiled
            || a.band.is_some()
            || a.held.is_some()
        {
            continue;
        }
        let Some(lf) = a.left_from.clone() else {
            continue;
        };
        let id = a.id;
        let Some(home) = w
            .communities
            .iter()
            .find(|c| c.id == lf.community && !c.dissolved)
            .map(|c| c.home)
        else {
            // Their people are gone: they are a stranger anywhere now.
            w.agents[i].left_from = None;
            continue;
        };
        match lf.choice {
            Homeward::Away => {}
            Homeward::Undecided => decide(w, i, id, &lf, day),
            Homeward::Heading => {
                if w.agents[i].pos.dist(home) <= AT_HOME {
                    arrive(w, i, id, &lf, home, day);
                } else {
                    walk_home(w, i, home);
                }
            }
        }
    }
}

/// Whether they want to go home: weighed once, by a seeded draw against the want.
fn decide(w: &mut World, i: usize, id: AgentId, lf: &LeftFrom, day: u64) {
    let tick = w.meta.tick;
    let cid = lf.community;
    // A small child is taken back by its people: nothing to weigh while a parent is there.
    let child = !w.agents[i].of_age(tick);
    let want = if child && parent_at_home(w, i, cid) {
        1.0
    } else {
        let members: Vec<AgentId> = w
            .agents
            .iter()
            .filter(|m| m.alive && m.community == Some(cid) && m.id != id)
            .map(|m| m.id)
            .collect();
        let mean = if members.is_empty() {
            0.0
        } else {
            members
                .iter()
                .map(|m| w.agents[i].opinion_of(*m))
                .sum::<f32>()
                / members.len() as f32
        };
        let kin = if kin_at_home(w, i, cid) { 0.3 } else { 0.0 };
        // scaffold: the pull of those there, of kin and of a low mood on the wish to go back.
        (0.5 + 0.5 * mean + kin + 0.2 * w.agents[i].mood.min(0.0)).clamp(0.05, 0.95)
    };
    let mut r = stream(w.meta.seed, &[purpose::THREATS, 0x80_11E, id.0 as u64, day]);
    let p = w.agents[i].pos;
    if r.gen::<f32>() < want {
        w.agents[i].left_from.as_mut().unwrap().choice = Homeward::Heading;
    } else {
        w.agents[i].left_from.as_mut().unwrap().choice = Homeward::Away;
        w.events.push(
            tick,
            Some(p),
            Severity::Minor,
            EventKind::Chose {
                agent: id,
                what: "stay away from home".into(),
                because: "they would rather not go back".into(),
            },
        );
    }
}

/// On foot toward home, when not already on the way. A meal, a drink or a sleep is finished
/// first, and somebody lying hurt stays down.
fn walk_home(w: &mut World, i: usize, home: TilePos) {
    let a = &w.agents[i];
    if !a.path.is_empty()
        || a.is_moving()
        || crate::systems::society::leaver_tending_need(&a.activity)
    {
        return;
    }
    let target = w.grid.surface(home.x, home.y);
    w.agents[i].activity = Activity::Wandering { to: target };
    w.agents[i].idle_ticks = 0;
    w.path_agent_to(i, target);
}

/// At home: those there weigh them as theirs, not as a stranger: what they think of them, and
/// whether their own are among them. Taken back, or the line says they stay away.
fn arrive(w: &mut World, i: usize, id: AgentId, lf: &LeftFrom, home: TilePos, day: u64) {
    let tick = w.meta.tick;
    let cid = lf.community;
    let child = !w.agents[i].of_age(tick);
    let there: Vec<AgentId> = w
        .agents
        .iter()
        .filter(|m| {
            m.alive
                && m.community == Some(cid)
                && m.id != id
                && !m.activity.is_asleep()
                && m.pos.dist(home) <= AT_HOME
        })
        .map(|m| m.id)
        .collect();
    if there.is_empty() {
        return; // nobody awake to say: wait for the next hour
    }
    let accept = if child && parent_at_home(w, i, cid) {
        0.95
    } else {
        let mean = there
            .iter()
            .map(|m| {
                w.agents
                    .iter()
                    .find(|o| o.id == *m)
                    .map_or(0.0, |o| o.opinion_of(id))
            })
            .sum::<f32>()
            / there.len() as f32;
        let kin = if kin_at_home(w, i, cid) { 0.3 } else { 0.0 };
        // scaffold: the pull of what those there think of them, and of kin, on being taken back.
        (0.5 + 0.5 * mean + kin).clamp(0.05, 0.95)
    };
    let mut r = stream(w.meta.seed, &[purpose::THREATS, 0x80_11F, id.0 as u64, day]);
    let p = w.agents[i].pos;
    if r.gen::<f32>() < accept {
        w.join_community(id, cid);
        w.agents[i].left_from = None;
        w.events.push(
            tick,
            Some(p),
            Severity::Notable,
            EventKind::Chose {
                agent: id,
                what: "went home".into(),
                because: "their people took them back".into(),
            },
        );
    } else {
        w.agents[i].left_from.as_mut().unwrap().choice = Homeward::Away;
        w.events.push(
            tick,
            Some(p),
            Severity::Minor,
            EventKind::Chose {
                agent: id,
                what: "stay away from home".into(),
                because: "their people would not have them back".into(),
            },
        );
    }
}
