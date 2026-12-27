//! Learning by watching (mind/techniques.rs): someone who sees a technique work may pick it up.
//! A child near a working adult learns too (see systems::needs for skills); here it is the
//! crisis techniques: beating out flames, carrying water to a fire, laying a poultice.

use crate::events::EventKind;
use crate::mind::techniques::{Learned, Technique};
use crate::rng::{purpose, stream};
use crate::World;
use rand::Rng;

pub fn observe(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let seen: Vec<(
        Technique,
        crate::ids::AgentId,
        crate::ids::TilePos,
        crate::ids::EventId,
    )> = w
        .last_events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::BeatOut { agent, at } => Some((Technique::BeatFlames, *agent, *at, e.id)),
            EventKind::Doused { agent, at } => Some((Technique::CarryWater, *agent, *at, e.id)),
            EventKind::Tended { healer, .. } => {
                e.at.map(|p| (Technique::Poultice, *healer, p, e.id))
            }
            _ => None,
        })
        .collect();
    for (t, doer, at, eid) in seen {
        // #2022: a lesson from watching is learned by someone who can see the act, as the craft
        // lesson (`witnessed`) and the ice-fall lesson already are, and it is credited: the
        // learner is told from whom, and the chronicle holds who learned what from whom.
        let dname = w
            .agents
            .iter()
            .find(|a| a.id == doer)
            .map(|a| a.name.clone())
            .unwrap_or_default();
        let mut learned: Vec<crate::ids::AgentId> = Vec::new();
        for a in w.agents.iter_mut() {
            if !a.alive
                || a.id == doer
                || a.species != crate::agents::Species::Person
                || a.pos.z != at.z
                || a.pos.dist(at) > 8
                || a.activity.is_asleep()
                || a.techniques.knows(t)
                || !crate::mind::perception::line_of_sight(&w.grid, a.pos, at)
            {
                continue;
            }
            let mut r = stream(
                seed,
                &[purpose::AGENT_SOCIAL, 0x1EA2, a.id.0 as u64, eid.0 as u64],
            );
            let chance = if a.traits.has(crate::mind::Trait::Curious) {
                0.65
            } else {
                0.45
            };
            if r.gen::<f32>() < chance
                && a.techniques.learn_from(
                    t,
                    Learned::Watched,
                    0.15,
                    tick,
                    &format!("from watching {dname}"),
                )
            {
                learned.push(a.id);
            }
        }
        for who in learned {
            w.events.push(
                tick,
                Some(at),
                crate::events::Severity::Notable,
                EventKind::LearnedByWatching {
                    agent: who,
                    from: doer,
                    technique: t.name().to_string(),
                },
            );
        }
    }

    // OST-450: once a day each person's untested lessons fade, striped over twenty hours so
    // the cost is spread out.
    if tick.is_multiple_of(crate::time::TICKS_PER_HOUR) {
        let hour = tick / crate::time::TICKS_PER_HOUR;
        for (i, a) in w.agents.iter_mut().enumerate() {
            if a.alive && (i as u64 + hour).is_multiple_of(24) {
                a.learning.fade(tick);
            }
        }
    }

    // E16's first outcome hooks stay event-driven and personal: the person who caused a breach
    // or cave-in gets evidence of the real consequence, while nobody else receives a global
    // lesson merely because the world knows the event occurred.
    // FIXLOG 2026-10-30 PR #474: keep outcome valence, confirmation and event provenance
    // separate. In particular, learn_observe runs before aquifer_observe, so a water lesson
    // must use the event's worksite and tick on the following pass, never the actor's new pose.
    let outcomes: Vec<(
        crate::ids::AgentId,
        crate::ids::TilePos,
        crate::mind::ObservationKind,
        crate::mind::OutcomeKind,
        u64,
        crate::ids::EventId,
    )> = w
        .last_events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Collapse { by, at, hurt, .. } => Some((
                *by,
                *at,
                crate::mind::ObservationKind::StructuralWeakness,
                if hurt.is_empty() {
                    crate::mind::OutcomeKind::NoChange
                } else {
                    crate::mind::OutcomeKind::Harm
                },
                e.tick,
                e.id,
            )),
            EventKind::StruckWater { agent, .. } => e.at.map(|at| {
                (
                    *agent,
                    at,
                    crate::mind::ObservationKind::Saturation,
                    crate::mind::OutcomeKind::Discovery,
                    e.tick,
                    e.id,
                )
            }),
            EventKind::WaterBrokeIn { agent, .. } => e.at.map(|at| {
                (
                    *agent,
                    at,
                    crate::mind::ObservationKind::Saturation,
                    crate::mind::OutcomeKind::Discovery,
                    e.tick,
                    e.id,
                )
            }),
            _ => None,
        })
        .collect();
    for (agent, at, cue, outcome, event_tick, event) in outcomes {
        if let Some(a) = w.agents.iter_mut().find(|a| a.id == agent && a.alive) {
            a.learning.observe(crate::mind::Observation {
                tick: event_tick,
                pos: at,
                kind: cue,
                strength: 1.0,
                evidence: crate::mind::Evidence::Direct,
                event: Some(event),
                full: false,
                reading: None,
            });
            a.learning
                .learn(cue, outcome, Some(at), true, event_tick, Some(event));
        }
    }

    // #2063 (D365): a fallen upper floor is learned by those it struck and by those who saw it
    // come down, chosen as the fall through the ice below is (`perception::witnesses`: awake,
    // grown, on the floor's level, within `WITNESS_WITHIN` tiles and in sight of it). It had
    // gone to the first living agent in the list within ten tiles, a level counting four,
    // whoever that was: asleep behind stone, two floors off, or a duck. The struck learn it
    // whatever they could see (they were under it), grown or not; only people learn.
    let floors: Vec<(
        Vec<crate::ids::AgentId>,
        crate::ids::TilePos,
        u64,
        crate::ids::EventId,
    )> = w
        .last_events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::UpperFloorFell { at, hurt, .. } => Some((hurt.clone(), *at, e.tick, e.id)),
            _ => None,
        })
        .collect();
    for (hurt, at, event_tick, event) in floors {
        let mut who =
            crate::mind::perception::witnesses(w, at, crate::accounts::WITNESS_WITHIN, true);
        for id in &hurt {
            if let Some(i) = w
                .agents
                .iter()
                .position(|a| a.id == *id && a.alive && a.species == crate::agents::Species::Person)
            {
                if !who.contains(&i) {
                    who.push(i);
                }
            }
        }
        let outcome = if hurt.is_empty() {
            crate::mind::OutcomeKind::NoChange
        } else {
            crate::mind::OutcomeKind::Harm
        };
        for i in who {
            let a = &mut w.agents[i];
            a.learning.observe(crate::mind::Observation {
                tick: event_tick,
                pos: at,
                kind: crate::mind::ObservationKind::StructuralWeakness,
                strength: 1.0,
                evidence: crate::mind::Evidence::Direct,
                event: Some(event),
                full: false,
                reading: None,
            });
            a.learning.learn(
                crate::mind::ObservationKind::StructuralWeakness,
                outcome,
                Some(at),
                true,
                event_tick,
                Some(event),
            );
        }
    }

    // OST-448: a fall through the ice is learned by those who saw it, chosen as
    // `accounts::witnessed` chooses a death's witnesses (awake, grown, same level, within
    // `WITNESS_WITHIN` tiles and in sight of the one who fell). The lesson is about this water:
    // its tile, the event's tick and the event itself. The one who fell learns it only if they
    // lived. Nobody else does: kin who are told learn by talk.
    let falls: Vec<(
        crate::ids::AgentId,
        crate::ids::TilePos,
        bool,
        u64,
        crate::ids::EventId,
    )> = w
        .last_events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::WentThroughIce {
                agent,
                at,
                survived,
            } => Some((*agent, *at, *survived, e.tick, e.id)),
            _ => None,
        })
        .collect();
    for (fell, at, survived, event_tick, event) in falls {
        let from = w.agents.iter().find(|a| a.id == fell).map_or(at, |a| a.pos);
        let mut saw =
            crate::mind::perception::witnesses(w, from, crate::accounts::WITNESS_WITHIN, true);
        saw.retain(|&i| w.agents[i].id != fell);
        if survived {
            if let Some(i) = w.agents.iter().position(|a| a.id == fell && a.alive) {
                saw.push(i);
            }
        }
        for i in saw {
            let a = &mut w.agents[i];
            a.learning.observe(crate::mind::Observation {
                tick: event_tick,
                pos: at,
                kind: crate::mind::ObservationKind::Cold,
                strength: 1.0,
                evidence: crate::mind::Evidence::Direct,
                event: Some(event),
                full: false,
                reading: None,
            });
            a.learning.learn(
                crate::mind::ObservationKind::Cold,
                crate::mind::OutcomeKind::Death,
                Some(at),
                true,
                event_tick,
                Some(event),
            );
        }
    }
}

/// Work must be near enough to follow. Hunger, exhaustion or distrust can
/// interrupt observation, even within the family.
fn attention(
    // scaffold: forces developmental floor for attention to learning.
    child: &crate::agents::Agent,
    teacher: &crate::agents::Agent,
    now: u64,
) -> Option<bool> {
    if child.pos.z != teacher.pos.z
        || !teacher.alive
        || !teacher.of_age(now)
        || teacher.species != crate::agents::Species::Person
        || teacher.leaving
        || teacher.journey.is_some()
        || teacher.caravan.is_some()
        || teacher.activity.is_asleep()
        || child.community.is_none()
        || child.community != teacher.community
        || child.leaving
        || child.journey.is_some()
        || child.caravan.is_some()
        || child.activity.is_asleep()
        || child.needs.hunger < 0.2
        || child.needs.rest < 0.2
        || !child.old_enough_for(crate::agents::Childhood::Older, now)
    {
        return None;
    }
    let opinion = child.opinion_of(teacher.id);
    if opinion < -0.3 {
        return None;
    }
    Some(opinion >= 0.4 || [child.mother, child.father, child.foster].contains(&Some(teacher.id)))
}

/// A child may move closer to a visible artisan to follow up a previous
/// lesson. The walk itself teaches nothing. The work still has to succeed.
pub fn observation_spot(w: &World, i: usize) -> Option<crate::ids::TilePos> {
    use crate::mind::perception::{can_see, line_of_sight};
    let child = &w.agents[i];
    let now = w.meta.tick;
    if w.policy.version < 3
        || !w.policy.learning
        || !child.alive
        || !child.is_child(now)
        || child.needs.hunger < 0.5
        || child.needs.rest < 0.5
        || child.needs.thirst < 0.5
    {
        return None;
    }
    let nav = w.nav.as_ref()?;
    let me = child.pos;
    w.agents
        .iter()
        .filter_map(|teacher| {
            let crate::mind::Activity::Working { plan } = &teacher.activity else {
                return None;
            };
            let crate::work::Step::Work { designation, .. } = plan.current()? else {
                return None;
            };
            let at = teacher.pos;
            if me.dist(at) <= 3 || !can_see(&w.grid, me, at) {
                return None;
            }
            let familiar = attention(child, teacher, now)?;
            let d = w
                .designations
                .iter()
                .find(|d| d.id == *designation && !d.done)?;
            let crate::work::DesignationKind::Craft(r) = d.kind else {
                return None;
            };
            let craft = crate::work::recipes::craft_of(r)?;
            if !child.techniques.studying(craft, now) {
                return None;
            }
            let spot = [(0, 1), (1, 0), (0, -1), (-1, 0)]
                .into_iter()
                .map(|(x, y)| at.offset(x, y, 0))
                .filter(|p| {
                    w.grid.walkable(*p)
                        && !super::decide::unsafe_ground(w, *p)
                        && nav.reach(me, *p)
                        && line_of_sight(&w.grid, *p, at)
                })
                .min_by_key(|p| me.dist(*p))?;
            Some(((!familiar, me.dist(spot), teacher.id), spot))
        })
        .min_by_key(|(priority, _)| *priority)
        .map(|(_, spot)| spot)
}

/// Practice follows what a nearby adult is actually doing. Prefer a familiar
/// adult, then the closer demonstration, breaking ties by stable person id.
pub(super) fn watched_skill(w: &World, i: usize) -> Option<crate::mind::Skill> {
    use crate::mind::{Activity, Skill};
    let child = &w.agents[i];
    w.agents
        .iter()
        .filter_map(|teacher| {
            if child.pos.dist(teacher.pos) > 3 {
                return None;
            }
            let familiar = attention(child, teacher, w.meta.tick)?;
            let skill = match &teacher.activity {
                Activity::Foraging { .. } => Skill::Foraging,
                Activity::Working { plan } => {
                    let crate::work::Step::Work { designation, .. } = plan.current()? else {
                        return None;
                    };
                    let d = w
                        .designations
                        .iter()
                        .find(|d| d.id == *designation && !d.done)?;
                    crate::systems::work::skill_for(d.kind)
                }
                _ => return None,
            };
            if !crate::mind::perception::line_of_sight(&w.grid, child.pos, teacher.pos) {
                return None;
            }
            Some(((!familiar, child.pos.dist(teacher.pos), teacher.id), skill))
        })
        .min_by_key(|(priority, _)| *priority)
        .map(|(_, skill)| skill)
}

/// Agent `i` just did work with a craft technique they know (C13): it gets better with use,
/// and anyone near and awake who sees it may pick it up, with less chance than a fire's lesson
/// (a craft is harder to see than flames being beaten out). Seeing is a sight line, under every
/// policy (#2064, D364): behind a wall the work is not watched, whatever the policy's switches.
pub fn witnessed(w: &mut World, i: usize, t: Technique) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let at = w.agents[i].pos;
    let doer = w.agents[i].id;
    let succession = w.policy.version >= 3 && w.policy.learning;
    w.agents[i].techniques.outcome(t, true, tick);
    if w.policy.cooperation {
        crate::cooperation::demonstrate(w, i, t);
    }
    let mut learned: Vec<crate::ids::AgentId> = Vec::new();
    let (before, rest) = w.agents.split_at_mut(i);
    let (teacher, after) = rest.split_first_mut().unwrap();
    for a in before.iter_mut().chain(after) {
        if !a.alive
            || a.id == doer
            || a.species != crate::agents::Species::Person
            || a.community.is_none()
            || a.pos.z != at.z
            || a.pos.dist(at) > 6
            || !crate::mind::perception::line_of_sight(&w.grid, a.pos, at)
            || a.activity.is_asleep()
            || a.techniques.knows(t)
        {
            continue;
        }
        if succession && !a.of_age(tick) {
            if a.pos.dist(at) > 3 {
                continue;
            }
            if let Some(familiar) = attention(a, teacher, tick) {
                if a.techniques.watch_craft(t, familiar, tick) {
                    a.relate(doer, 0.06, 0.1, tick);
                    learned.push(a.id);
                }
            }
            continue;
        }
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_SOCIAL,
                0x57D1,
                a.id.0 as u64,
                doer.0 as u64,
                tick,
            ],
        );
        let chance = if a.traits.has(crate::mind::Trait::Curious) {
            0.12
        } else {
            0.06
        };
        if r.gen::<f32>() < chance {
            a.techniques.learn(t, Learned::Watched, 0.2, tick);
            learned.push(a.id);
        }
    }
    let dname = w.agents[i].name.clone();
    for who in learned {
        if let Some(a) = w.agents.iter_mut().find(|a| a.id == who) {
            if let Some(k) = a.techniques.list.iter_mut().find(|k| k.technique == t) {
                k.from = format!("from watching {dname}");
            }
        }
        let eid = w.events.push(
            tick,
            Some(at),
            crate::events::Severity::Notable,
            EventKind::LearnedByWatching {
                agent: who,
                from: doer,
                technique: t.name().to_string(),
            },
        );
        if succession {
            if let Some(a) = w.agents.iter_mut().find(|a| a.id == who && !a.of_age(tick)) {
                a.remember(
                    tick,
                    crate::mind::MemKind::Discovery,
                    crate::mind::Subject::Person(doer),
                    0.5,
                    0.8,
                    Some(eid),
                );
            }
        }
    }
}
