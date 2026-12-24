//! Childhood (#296): children learn by watching, play together, and come of age.
//!
//! Each hour a child awake near an adult at work (within five tiles) takes a little of that
//! work's skill, and now and then the craft itself, as one who watched; children together play
//! and warm to each other. The day a child comes of age is on record, with what they turned
//! out best at.

use crate::events::{EventKind, Severity};
use crate::mind::techniques::Learned;
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use crate::world_state::World;
use rand::Rng;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Practice {
    pub latest_teacher: crate::ids::AgentId,
    pub times: u32,
    pub xp: f32,
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 222 {
        return;
    }
    let n = w.agents.len();
    for i in 0..n {
        let a = &w.agents[i];
        if !a.alive
            || a.species != crate::agents::Species::Person
            || !a.is_child(tick)
            || a.activity.is_asleep()
            || if w.meta.lives.is_some() {
                !a.past_infancy(tick) || !crate::families::present(a)
            } else {
                a.age_years(tick) < 4
            }
        {
            continue;
        }
        let me = a.pos;
        let cid = a.community;
        // Watching someone work.
        let lives = w.meta.lives.is_some();
        let reach = if lives {
            crate::systems::perceive::sight_radius(w, a, tick).min(5)
        } else {
            5
        };
        let mut workers = (0..n).filter_map(|k| {
            let o = &w.agents[k];
            if k == i || !o.alive || o.community != cid || o.is_child(tick) {
                return None;
            }
            if reach <= 0 || o.pos.z != me.z || o.pos.dist(me) > reach {
                return None;
            }
            match &o.activity {
                crate::mind::Activity::Working { plan }
                    if !lives
                        || (crate::families::present(o)
                            && crate::mind::perception::can_see(&w.grid, me, o.pos)) =>
                {
                    w.designations
                        .iter()
                        .find(|d| d.id == plan.designation)
                        .map(|d| (k, d.kind))
                }
                _ => None,
            }
        });
        let watched = if lives {
            // A child has no access to the adult's skill sheet. They can recognise
            // familiar work, see how close it is and remember how they get along.
            let curious = a.dispositions.map_or(0.5, |d| d.curiosity);
            workers
                .map(|(k, kind)| {
                    let adult = &w.agents[k];
                    let skill = crate::vocation::trade(kind).skill();
                    let practice = a.skills.get(skill);
                    let novelty = 1.0 / (1.0 + practice.xp);
                    let interest = (practice.aptitude - 1.0) + (curious - 0.5) * novelty;
                    let attention =
                        1.0 + a.opinion_of(adult.id) + interest - 0.12 * me.dist(adult.pos) as f32;
                    (attention, adult.id, k, kind)
                })
                .filter(|(score, ..)| *score > 0.0)
                .max_by(|x, y| x.0.total_cmp(&y.0).then_with(|| y.1.cmp(&x.1)))
                .map(|(_, _, k, kind)| (k, kind))
        } else {
            workers.next()
        };
        if let Some((k, kind)) = watched {
            let (skill, lesson) = if w.meta.lives.is_some() {
                let t = crate::vocation::trade(kind);
                (t.skill(), 0.15 * crate::vocation::fit(w, k, t))
            } else {
                (crate::systems::work::skill_for(kind), 0.15)
            };
            w.agents[i].watched = Some((skill, tick));
            let before = w.agents[i].skills.get(skill).xp;
            w.agents[i].skills.practise(skill, lesson);
            if let Some(lives) = &mut w.meta.lives {
                let teacher = w.agents[k].id;
                let log = lives
                    .observations
                    .entry(w.agents[i].id)
                    .or_default()
                    .entry(skill)
                    .or_insert(Practice {
                        latest_teacher: teacher,
                        times: 0,
                        xp: 0.0,
                    });
                log.latest_teacher = teacher;
                log.times = log.times.saturating_add(1);
                log.xp += w.agents[i].skills.get(skill).xp - before;
            }
            if let crate::work::DesignationKind::Craft(r) = kind {
                if let Some(t) = crate::work::recipes::craft_of(r) {
                    let knows = w.agents[k].techniques.knows(t);
                    let mut rr = stream(
                        w.meta.seed,
                        &[purpose::AGENT_SOCIAL, 0x2960, w.agents[i].id.0 as u64, tick],
                    );
                    if knows && !w.agents[i].techniques.knows(t) && rr.gen_bool(0.01) {
                        w.agents[i].techniques.learn(t, Learned::Watched, 0.1, tick);
                    }
                }
            }
        }
        // Playing at the work they watched: a quarter of the watching rate (OST-305).
        if let crate::mind::Activity::Staying { why, .. } = &w.agents[i].activity {
            if let Some(skill) = why.played_skill() {
                let skill = w.agents[i].watched.map_or(skill, |(s, _)| s);
                w.agents[i].skills.practise(skill, 0.15 * 0.25);
            }
        }
        // Playing with another child near.
        let mate = (0..n).find(|&k| {
            let o = &w.agents[k];
            k != i
                && o.alive
                && o.is_child(tick)
                && (w.meta.lives.is_none() || (o.past_infancy(tick) && crate::families::present(o)))
                && o.community == cid
                && o.pos.z == me.z
                && o.pos.dist(me) <= 4
                && !o.activity.is_asleep()
        });
        if let Some(k) = mate {
            let (ai, bk) = (w.agents[i].id, w.agents[k].id);
            w.agents[i].relate(bk, 0.02, 0.02, tick);
            w.agents[k].relate(ai, 0.02, 0.02, tick);
            w.agents[i].met(bk, tick);
            w.agents[k].met(ai, tick);
        }
    }
    // Coming of age, once a day.
    if tick % TICKS_PER_DAY != 9 * TICKS_PER_HOUR + 222 {
        return;
    }
    for i in 0..n {
        let a = &w.agents[i];
        if !a.alive || a.species != crate::agents::Species::Person {
            continue;
        }
        let adult = a.stage_years().0;
        let (now, yesterday) = (
            a.age_years(tick),
            a.age_years(tick.saturating_sub(TICKS_PER_DAY)),
        );
        if now < adult || yesterday >= adult {
            continue;
        }
        let best = crate::mind::skills::ALL
            .iter()
            .copied()
            .max_by(|x, y| a.skills.level(*x).total_cmp(&a.skills.level(*y)))
            .map(|s| format!("{s:?}").to_lowercase())
            .unwrap_or_default();
        let (who, at) = (a.id, a.pos);
        w.events.push(
            tick,
            Some(at),
            Severity::Notable,
            EventKind::CameOfAge { agent: who, best },
        );
    }
    let _ = TICKS_PER_YEAR;
}
