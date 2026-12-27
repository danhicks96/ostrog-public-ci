//! Appraisal (docs/design-feelings.md, step 1): each event of the last tick is felt by those it
//! touches, by kind and by their temperament; every hour feelings fade, and the strong ones
//! are carried as thoughts, so mood and stress read them.

use crate::events::EventKind;
use crate::ids::{AgentId, TilePos};
use crate::mind::feelings::{gain, FeelingKind as F};
use crate::mind::ThoughtKind;
use crate::time::TICKS_PER_HOUR;
use crate::world_state::World;

fn idx(w: &World, id: AgentId) -> Option<usize> {
    w.agents.iter().position(|a| a.id == id && a.alive)
}

/// Those of the valley awake within `d` of `at`.
fn near(w: &World, at: TilePos, d: i32) -> Vec<usize> {
    (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            a.alive
                && a.species == crate::agents::Species::Person
                && a.community.is_some()
                && a.pos.z == at.z
                && a.pos.dist(at) <= d
                && !a.activity.is_asleep()
        })
        .collect()
}

/// Those of the valley awake within `d` of `at` who could actually see it happen (#856: fear
/// from a death, an attack or a fight needs sight, not only radius — a frightened neighbour
/// behind a wall who saw nothing is how fear spreads without a cause the watcher can see).
fn seen_near(w: &World, at: TilePos, d: i32) -> Vec<usize> {
    near(w, at, d)
        .into_iter()
        .filter(|&k| {
            crate::mind::perception::has_sight(&w.agents[k])
                && crate::mind::perception::can_see(&w.grid, w.agents[k].pos, at)
        })
        .collect()
}

/// Who a birth would gladden, and how much: the wider family of the parents (their parents and
/// the children they have, strongly) and their close friends (a little), of the same community
/// as the mother (OST-543). Not who is told of it or sees it: that is `meet_the_newborn`.
fn glad_of_birth(
    // scaffold: forces birth joy fixed at .6 for kin and .35 for close friends of parents.
    w: &World,
    child: AgentId,
    mother: AgentId,
    father: Option<AgentId>,
) -> Vec<(usize, f32)> {
    let parents: Vec<AgentId> = std::iter::once(mother).chain(father).collect();
    let mut kin: Vec<AgentId> = Vec::new();
    for p in &parents {
        if let Some(pi) = idx(w, *p) {
            kin.extend(w.agents[pi].mother);
            kin.extend(w.agents[pi].father);
            kin.extend(w.agents[pi].children.iter().copied());
        }
    }
    let community = idx(w, mother).and_then(|m| w.agents[m].community);
    (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            a.alive
                && a.id != child
                && !parents.contains(&a.id)
                && a.community.is_some()
                && a.community == community
        })
        .filter_map(|k| {
            let a = &w.agents[k];
            if kin.contains(&a.id) {
                Some((k, 0.6))
            } else if parents.iter().any(|p| a.opinion_of(*p) >= 0.6) {
                Some((k, 0.35))
            } else {
                None
            }
        })
        .collect()
}

/// A person gladdened by a child: the joy, and the meeting, so the same sight does not gladden
/// them twice (a person who has no relationship with the child has not met them).
fn gladden_at_child(
    w: &mut World,
    k: usize,
    child: AgentId,
    s: f32,
    src: Option<crate::ids::EventId>,
) {
    let tick = w.meta.tick;
    let g = gain(&w.agents[k], F::Joy);
    w.agents[k]
        .feelings
        .feel(F::Joy, Some(child), s * g, tick, src);
    w.agents[k].relate(child, 0.1, 0.1, tick);
    w.agents[k].met(child, tick);
}

/// Every hour, the family and friends a newborn (under two days old) is for, who see them for the
/// first time, are glad of them (D185): a grandmother in the next house hears nothing of a birth
/// on the far side of the valley, and is glad when the child is shown to her.
fn meet_the_newborn(w: &mut World) {
    // scaffold: forces meeting a newborn is special for two days.
    let tick = w.meta.tick;
    let newborn: Vec<(AgentId, AgentId, Option<AgentId>, TilePos)> = w
        .agents
        .iter()
        .filter(|c| {
            c.alive
                && c.born >= 0
                && tick.saturating_sub(c.born as u64) < 2 * crate::time::TICKS_PER_DAY
        })
        .filter_map(|c| c.mother.map(|m| (c.id, m, c.father, c.pos)))
        .collect();
    for (child, mother, father, at) in newborn {
        for (k, s) in glad_of_birth(w, child, mother, father) {
            let a = &w.agents[k];
            if a.relationships.contains_key(&child)
                || a.activity.is_asleep()
                || a.pos.z != at.z
                || !crate::mind::perception::has_sight(a)
                || !crate::mind::perception::can_see(&w.grid, a.pos, at)
            {
                continue;
            }
            gladden_at_child(w, k, child, s, None);
        }
    }
}

fn feel(w: &mut World, i: usize, k: F, about: Option<AgentId>, s: f32, src: crate::ids::EventId) {
    let tick = w.meta.tick;
    let g = gain(&w.agents[i], k);
    w.agents[i].feelings.feel(k, about, s * g, tick, Some(src));
}

/// Grief at a death in one who held the dead dear, the more the dearer.
pub(crate) fn grieve(w: &mut World, k: usize, dead: AgentId, src: crate::ids::EventId) {
    let o = w.agents[k].opinion_of(dead);
    if o > 0.3 {
        feel(w, k, F::Grief, Some(dead), 0.3 + 0.5 * o, src);
    }
}

pub fn observe(w: &mut World) {
    let evs: Vec<crate::events::Event> = w.last_events.clone();
    let slain = std::mem::take(&mut w.slain_beasts);
    for e in &evs {
        let who = e.participants();
        let at = e.at;
        match &e.kind {
            // OST-431: grief for the exiled in those who held them dear.
            EventKind::Exiled { agent, .. } => {
                let gone = *agent;
                for (id, o, kin) in crate::systems::strain::loved_by(w, gone) {
                    if let Some(k) = idx(w, id) {
                        let o = if kin { o.max(0.3) } else { o };
                        feel(
                            w,
                            k,
                            F::Grief,
                            Some(gone),
                            0.2 + 0.4 * o.clamp(0.0, 1.0),
                            e.id,
                        );
                    }
                }
            }
            EventKind::Died { agent, .. } => {
                // Grief in those who held them dear; a little fear in those who saw.
                let dead = *agent;
                for k in 0..w.agents.len() {
                    if w.agents[k].alive && w.agents[k].id != dead {
                        grieve(w, k, dead, e.id);
                    }
                }
                if let Some(p) = at {
                    for k in seen_near(w, p, 8) {
                        feel(w, k, F::Fear, None, 0.15, e.id);
                    }
                }
            }
            // OST-543: a birth gladdens the wider family (grandparents and the child's brothers
            // and sisters, strongly) and the parents' close friends (a little), not only the
            // parents, who get their own thought in `strain`. The gladness is theirs when they
            // see the child: those who see the birth are glad at once, the rest when they next
            // see the child (`meet_the_newborn`), not by being of the same valley.
            EventKind::Born {
                agent,
                mother,
                father,
            } => {
                let child = *agent;
                let glad = glad_of_birth(w, child, *mother, *father);
                let place = at.or_else(|| idx(w, *mother).map(|m| w.agents[m].pos));
                for (k, s) in glad {
                    let sees = place.is_some_and(|p| {
                        let a = &w.agents[k];
                        !a.activity.is_asleep()
                            && crate::mind::perception::has_sight(a)
                            && a.pos.z == p.z
                            && crate::mind::perception::can_see(&w.grid, a.pos, p)
                    });
                    if sees {
                        gladden_at_child(w, k, child, s, Some(e.id));
                    }
                }
            }
            EventKind::Attacked { animal, agent, .. } => {
                if let Some(i) = idx(w, *agent) {
                    feel(w, i, F::Fear, Some(*animal), 0.7, e.id);
                }
                if let Some(p) = at {
                    for k in seen_near(w, p, 8) {
                        feel(w, k, F::Fear, Some(*animal), 0.35, e.id);
                    }
                }
            }
            EventKind::Fought { a, b } => {
                let stranger = |x: AgentId| {
                    w.agents
                        .iter()
                        .find(|o| o.id == x)
                        .is_some_and(|o| o.band.is_some())
                };
                let foe = if stranger(*b) {
                    Some(*b)
                } else if stranger(*a) {
                    Some(*a)
                } else {
                    None
                };
                // OST-548: a fight between two of the valley is seen too. The timid and the
                // young are afraid; a friend of the one struck is angry at the one who struck.
                if let (None, Some(p)) = (foe, at) {
                    let tick = w.meta.tick;
                    for k in crate::mind::perception::witnesses(w, p, 10, false) {
                        let o = &w.agents[k];
                        if o.id == *a || o.id == *b {
                            continue;
                        }
                        let timid =
                            o.is_child(tick) || o.dispositions.is_some_and(|d| d.caution >= 0.5);
                        let (op_a, op_b) = (o.opinion_of(*a), o.opinion_of(*b));
                        if timid {
                            feel(w, k, F::Fear, None, 0.25, e.id);
                        } else if op_b >= op_a + 0.3 {
                            feel(w, k, F::Anger, Some(*a), 0.3, e.id);
                        }
                    }
                }
                if let (Some(f), Some(p)) = (foe, at) {
                    for k in seen_near(w, p, 10) {
                        // The bold are angered, the rest afraid.
                        let bold = w.agents[k]
                            .beliefs
                            .lean(crate::mind::beliefs::Topic::Violence)
                            > 0.2;
                        feel(
                            w,
                            k,
                            if bold { F::Anger } else { F::Fear },
                            Some(f),
                            0.35,
                            e.id,
                        );
                    }
                }
            }
            EventKind::Quarrelled { a, b } => {
                if let Some(i) = idx(w, *a) {
                    feel(w, i, F::Anger, Some(*b), 0.4, e.id);
                }
                if let Some(j) = idx(w, *b) {
                    feel(w, j, F::Anger, Some(*a), 0.4, e.id);
                }
            }
            EventKind::Broke { agent, .. } => {
                if let Some(i) = idx(w, *agent) {
                    feel(w, i, F::Shame, None, 0.5, e.id);
                }
            }
            // OST-519: the end of a siege lifts the weight; the valley's people remember the
            // place the host camped (OST-517).
            EventKind::SiegeLifted { captives, .. } | EventKind::HostSated { captives, .. } => {
                if let Some(camp) = at {
                    let tick = w.meta.tick;
                    let val = -0.4 - 0.05 * (*captives).min(4) as f32;
                    for i in crate::siege::besieged(w, camp) {
                        w.agents[i].remember(
                            tick,
                            crate::mind::MemKind::Hardship,
                            crate::mind::Subject::Place(camp),
                            val,
                            0.7,
                            Some(e.id),
                        );
                        if w.agents[i].thoughts.has(ThoughtKind::UnderSiege) {
                            w.agents[i].thoughts.drop_kind(ThoughtKind::UnderSiege);
                            w.agents[i]
                                .thoughts
                                .add(ThoughtKind::Relieved, tick, Some(e.id));
                        }
                    }
                }
            }
            // OST-519: the water draws back, and those who fled it breathe out.
            EventKind::Receded => {
                let tick = w.meta.tick;
                for i in 0..w.agents.len() {
                    if w.agents[i].alive && w.agents[i].thoughts.has(ThoughtKind::FledTheWater) {
                        w.agents[i].thoughts.drop_kind(ThoughtKind::FledTheWater);
                        w.agents[i]
                            .thoughts
                            .add(ThoughtKind::Relieved, tick, Some(e.id));
                    }
                }
            }
            // OST-544: a fire put out relieves those who saw it.
            EventKind::FireOut { .. } => {
                let tick = w.meta.tick;
                for i in 0..w.agents.len() {
                    if w.agents[i].alive && w.agents[i].thoughts.has(ThoughtKind::SawFire) {
                        w.agents[i].thoughts.drop_kind(ThoughtKind::SawFire);
                        w.agents[i]
                            .thoughts
                            .add(ThoughtKind::Relieved, tick, Some(e.id));
                    }
                }
            }
            // OST-544: a beast brought down relieves those it frightened.
            EventKind::BeastSlain { .. } => {
                let tick = w.meta.tick;
                if let Some(&(_, bid)) = slain.iter().find(|(id, _)| *id == e.id) {
                    for i in 0..w.agents.len() {
                        let a = &mut w.agents[i];
                        if a.alive
                            && a.feelings
                                .list
                                .iter()
                                .any(|f| f.kind == F::Fear && f.about == Some(bid))
                        {
                            a.feelings
                                .list
                                .retain(|f| !(f.kind == F::Fear && f.about == Some(bid)));
                            a.thoughts.add(ThoughtKind::Relieved, tick, Some(e.id));
                        }
                    }
                }
            }
            EventKind::FireStarted { .. } => {
                if let Some(p) = at {
                    for k in near(w, p, 12) {
                        feel(w, k, F::Fear, None, 0.4, e.id);
                    }
                }
            }
            _ => {
                let kn = e.kind_name();
                let (k, s, d) = match kn {
                    "born" | "joined" | "recovered" | "returned" | "came_back" | "paired" => {
                        (F::Joy, 0.35, 12)
                    }
                    "raided" | "strangers_sighted" | "besieged" | "captured" | "rose" => {
                        (F::Fear, 0.3, 20)
                    }
                    "breached" | "cavern_found" | "shifted" => (F::Awe, 0.35, 12),
                    _ => continue,
                };
                // Those it is about feel it most; those near, some.
                let them: Vec<usize> = who.iter().filter_map(|x| idx(w, *x)).collect();
                for p in them {
                    feel(w, p, k, None, s * 1.5, e.id);
                }
                if let Some(p) = at {
                    for n in near(w, p, d) {
                        feel(w, n, k, None, s, e.id);
                    }
                }
            }
        }
    }
}

/// The most a heard sound alone lifts a feeling to (OST-465, D118): under the 0.5 at which a
/// feeling is carried as a thought (`step`), so what is heard colours the moment and passes.
pub const HEARD_CEILING: f32 = 0.4;

/// A sound heard this tick (OST-465, D118), called by the hearing pass for each `Noise` it
/// writes: singing gladdens an awake listener, a scream unsettles them, both by how loud it
/// came (the observation's strength), a little even at the edge of hearing. A sleeper hears but
/// feels nothing yet (waking is OST-463's). No lasting fear (`fears.rs`) forms from a sound, and
/// a heard sound never lifts its feeling past `HEARD_CEILING`.
pub fn heard(w: &mut World, i: usize, o: &crate::mind::Observation) {
    use crate::mind::{Reading, SoundKind};
    let Some(Reading::Heard(sound)) = o.reading else {
        return;
    };
    let a = &w.agents[i];
    if !a.alive || a.activity.is_asleep() {
        return;
    }
    let (k, s) = match sound {
        SoundKind::Scream => (F::Fear, 0.05 + 0.2 * o.strength),
        SoundKind::Singing => (F::Joy, 0.05 + 0.25 * o.strength),
        SoundKind::Workshop => return,
    };
    // Topped up as `Feelings::feel` does (x + s(1 - x)), never past the ceiling.
    let x = a
        .feelings
        .list
        .iter()
        .find(|f| f.kind == k && f.about.is_none())
        .map_or(0.0, |f| f.strength);
    if x >= HEARD_CEILING {
        return;
    }
    let s = (s * gain(a, k)).min((HEARD_CEILING - x) / (1.0 - x));
    let tick = w.meta.tick;
    w.agents[i].feelings.feel(k, None, s, tick, o.event);
}

/// Step 2 (docs/design-feelings.md section 4): each hour, someone awake within six tiles with
/// a clear line to a person they think well of (above 0.2) takes a fifth of that person's
/// strongest feeling, about the same thing, by their own temperament. With stone between them
/// there is nothing to see, and the feeling stays where it is (#1742); what a sound carries
/// through a wall is the heard reaction, not this.
fn contagion(w: &mut World) {
    let tick = w.meta.tick;
    let mut catch: Vec<(usize, F, Option<AgentId>, f32)> = Vec::new();
    for i in 0..w.agents.len() {
        let a = &w.agents[i];
        if !a.alive || a.activity.is_asleep() || a.community.is_none() {
            continue;
        }
        let Some(f) = a.feelings.strongest().copied() else {
            continue;
        };
        if f.strength < 0.3 {
            continue;
        }
        for (k, o) in w.agents.iter().enumerate() {
            if k == i
                || !o.alive
                || o.activity.is_asleep()
                || o.community != a.community
                || o.pos.z != a.pos.z
                || o.pos.dist(a.pos) > 6
                || o.opinion_of(a.id) <= 0.2
                || !crate::mind::perception::line_of_sight(&w.grid, a.pos, o.pos)
            {
                continue;
            }
            catch.push((k, f.kind, f.about, f.strength * 0.2));
        }
    }
    for (k, kind, about, s) in catch {
        // Never more than the one it came from: s is a fifth of theirs, so a listener tops out
        // at what they were given, not above it.
        let g = gain(&w.agents[k], kind);
        let cap = s * 5.0;
        if w.agents[k].feelings.of(kind) >= cap * 0.5 {
            continue;
        }
        w.agents[k].feelings.feel(kind, about, s * g, tick, None);
    }
}

/// Every hour: feelings pass between those who care for each other, fade, and the strong ones
/// are carried as thoughts.
pub fn step(w: &mut World) {
    // scaffold: forces drops bereavements below .03 absolute weight.
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 450 {
        return;
    }
    contagion(w);
    meet_the_newborn(w);
    for a in w.agents.iter_mut().filter(|a| a.alive) {
        a.feelings.fade_hour();
        // A loss that stays (OST-215): the open bereavements weigh as one Mourning thought,
        // refreshed hourly; a loss under the floor is dropped.
        if !a.bereaved.is_empty() {
            a.bereaved
                .retain(|b| b.weight(tick).abs() >= crate::mind::bereavement::FLOOR);
            let m = crate::mind::bereavement::total(&a.bereaved, tick);
            if m < 0.0 {
                a.thoughts
                    .add_shaped(ThoughtKind::Mourning, m, 1.0 / 12.0, tick);
            }
        }
        for (k, t) in [
            (F::Fear, ThoughtKind::Afraid),
            (F::Grief, ThoughtKind::Grieving),
            (F::Anger, ThoughtKind::Angry),
            (F::Joy, ThoughtKind::Glad),
            (F::Awe, ThoughtKind::Awed),
            (F::Shame, ThoughtKind::Ashamed),
        ] {
            // Only a strong feeling is carried as a thought (round 7 soaks: from 0.3, with fear
            // passing between friends, breakdowns rose twentyfold).
            let strength = a.feelings.of(k);
            if strength >= 0.5 {
                if k == F::Grief {
                    // Grief for someone is the heaviest ordinary thing a person carries
                    // (OST-211): from -0.3 at the strength it is first carried up to -0.5,
                    // so it outweighs a good meal while it lasts.
                    a.thoughts.add_shaped(t, -(0.1 + 0.4 * strength), 0.2, tick);
                } else {
                    a.thoughts.add(t, tick, None);
                }
                let about = a.feelings.about_of(k);
                a.thoughts.set_about(t, about);
            }
        }
    }
    crate::mind::bereavement::reminders(w);
}
