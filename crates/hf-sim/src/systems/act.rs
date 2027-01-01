//! Carry out the committed activity. Movement happens in `movement`; this system handles
//! arrival (Going → then), timed activities, and their world effects.

use crate::events::{EventKind, Severity};
use crate::experience::senses::{notice, Sense};
use crate::intent::Outcome;
use crate::items::{ItemKind, ItemPlace};
use crate::mind::knowledge::Known;
use crate::mind::{Activity, MemKind, Skill, Subject};
use crate::time::TICKS_PER_HOUR;
use crate::world_state::World;
use std::collections::BTreeMap;

/// A quarrel between two who each think this ill of the other can come to blows (#404): the
/// quarrel itself costs 0.15, so a pair already at odds.
pub const BLOWS_AT: f32 = -0.15;

/// How much an active `GetEven` adds to the ill will at a talk's end (OST-559, #568): the
/// grudge is held at full strength while the want is active.
const GET_EVEN_STRENGTH: f32 = 1.0;

/// The strength of the grudge `a` holds against `other`: 1 while an active `GetEven(other)`
/// is among their wants, 0 otherwise.
fn get_even_strength(a: &crate::agents::Agent, other: crate::ids::AgentId) -> f32 {
    if a.aims.holds(crate::aims::AimKind::GetEven(other)) {
        GET_EVEN_STRENGTH
    } else {
        0.0
    }
}

/// Above this fullness a forager was gathering for the store, not for their own hunger (#415):
/// decide.rs sends people out to eat below 0.75, or 0.83 on the day of the arrival.
pub const STORE_GATHER_HUNGER: f32 = 0.85;

/// W852-J: whether what `i` picks at `at` for a store has anyone to fetch it. The pick is left
/// where it lies only for the haulers of the picker's own community, and they are ordered only
/// within the community's reach (`settlement::Here::holds`, 45 tiles of home) to a finished
/// stockpile. Anyone else, or a bush beyond that reach, has nobody coming: what a person picks
/// there is carried (eaten when hungry), not set down in a heap to rot, as about seven in ten
/// real pickers carry theirs home or on (W852-I's helper check).
pub fn haulers_reach(w: &World, i: usize, at: crate::ids::TilePos) -> bool {
    let Some(c) = w.agents[i]
        .community
        .and_then(|cid| w.communities.iter().find(|c| c.id == cid && !c.dissolved))
    else {
        return false;
    };
    at.dist(c.home) <= 45
        && w.structures.iter().any(|s| {
            s.kind == crate::structures::StructureKind::Stockpile
                && s.progress >= 1.0
                && s.pos.dist(c.home) <= 45
        })
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    let n = w.agents.len();
    // A sleeping person checks whether their bed is shared. Index the sleepers once instead
    // of scanning every agent for every sleeper (#428 follow-up; FIXLOG 2026-11-08).
    let mut sleeping_beds = sleeping_bed_counts(w);
    for i in 0..n {
        if !w.agents[i].alive {
            continue;
        }
        w.agents[i].activity_ticks += 1;
        if w.agents[i].species != crate::agents::Species::Person {
            // Animals: a finished walk is simply over.
            if let Activity::Wandering { .. } = &w.agents[i].activity {
                if w.agents[i].path.is_empty() && !w.agents[i].is_moving() {
                    w.agents[i].set_activity(Activity::Idle);
                }
            }
            continue;
        }
        let act = w.agents[i].activity.clone();
        match act {
            Activity::Idle => {}
            Activity::Down { until } => {
                if tick >= until {
                    // Still badly hurt: lie down in a bed (or where they are) rather than
                    // standing up into `Idle` and hauling on a broken leg (#198, rule 7).
                    if !w.agents[i].body.needs_care() || !super::decide::wake_to_rest(w, i) {
                        finish(w, i, 0);
                    }
                }
            }
            Activity::Working { .. } => {
                crate::systems::work::run(w, i);
            }
            Activity::Going { to, then } => {
                let a = &w.agents[i];
                // A passing visitor may greet someone already within sight
                // and earshot. Consent is still checked on contact.
                let arrived = w.policy.version >= 4
                    && w.policy.cooperation
                    && !a.is_moving()
                    && matches!(*then,Activity::Talking{with,..} if w.agents.iter().any(|b| b.id==with && b.alive && a.pos.dist(b.pos)<=2
                    && crate::mind::perception::line_of_sight(&w.grid,a.pos,b.pos)));
                if arrived {
                    let a = &mut w.agents[i];
                    a.path.clear();
                    a.path_blocked = false;
                    a.activity = *then;
                    a.activity_ticks = 0;
                } else if a.path_blocked {
                    crate::systems::hazards::path_failed(w, i);
                    fail(w, i, "path blocked");
                    gave_up_on_the_way(w, i, &then);
                } else if a.path.is_empty() && !a.is_moving() {
                    if crate::houses::individual_plans(w)
                        && matches!(*then, Activity::Sleeping { bed: None, .. })
                        && (w.weather.sky.wet() || super::decide::damp_after_rest(a))
                        && !super::decide::safe_cover(w, a.pos)
                    {
                        fail(w, i, "the shelter was no longer usable");
                    } else if a.pos == to || a.pos.dist(to) <= 1 {
                        let a = &mut w.agents[i];
                        if w.policy.learning
                            && matches!(
                                *then,
                                Activity::Loitering { .. } | Activity::Staying { .. }
                            )
                        {
                            crate::experience::checked(a, to, tick, w.policy.version >= 4);
                        }
                        a.activity = *then;
                        a.activity_ticks = 0;
                    } else {
                        crate::systems::hazards::path_failed(w, i);
                        fail(w, i, "did not arrive");
                        gave_up_on_the_way(w, i, &then);
                    }
                }
            }
            Activity::Wandering { to } => {
                let a = &w.agents[i];
                if a.path_blocked || (a.path.is_empty() && !a.is_moving()) {
                    if a.path_blocked || a.pos.dist(to) > 1 {
                        crate::experience::blocked(w, i, to);
                        crate::intent::failed(w, i, Outcome::Blocked);
                    }
                    let a = &w.agents[i];
                    // What they carried to the new camp is set down there (C72).
                    let id = a.id;
                    let here = a.pos;
                    let at_home = a
                        .community
                        .and_then(|c| w.communities.iter().find(|x| x.id == c))
                        .is_some_and(|c| c.home.dist(here) <= 8);
                    if at_home {
                        for it in w.items.iter_mut() {
                            if it.place == ItemPlace::Carried(id) && it.kind.is_food() {
                                it.place = ItemPlace::Ground(here);
                            }
                        }
                    }
                    finish(w, i, 20);
                }
            }
            Activity::Drinking {
                ticks_left,
                back,
                source,
            } => {
                let Some(source) = source else {
                    // A legacy save contains the stand but not the chosen source. Plan again
                    // instead of treating whatever water is next to it as the old choice.
                    crate::intent::failed(w, i, Outcome::Missing);
                    finish(w, i, 0);
                    continue;
                };
                if ticks_left <= 1 {
                    if crate::water::drink_from(w, i, source) {
                        let stand = w.agents[i].pos;
                        crate::experience::drank(w, i, stand, source);
                        crate::intent::complete(w, i);
                        // Back to where they were, the work or the company they left for it
                        // (#433: one who walked off to the water stayed there).
                        let here = w.agents[i].pos;
                        match back.filter(|b| b.dist(here) > 3 && w.grid.walkable(*b)) {
                            Some(b) if w.path_agent_to(i, b) => {
                                let a = &mut w.agents[i];
                                a.activity = Activity::Going {
                                    to: b,
                                    then: Box::new(Activity::Idle),
                                };
                                a.activity_ticks = 0;
                            }
                            _ => finish(w, i, 10),
                        }
                    } else {
                        // Keep the dry-stand cooldown (#608), but a different water source
                        // at this stand is eligible for a subsequent choice, not this drink.
                        let here = w.agents[i].pos;
                        if !crate::water::has_drink_at(w, here) {
                            let until = w.meta.tick + crate::water::DRY_STAND_TICKS;
                            w.agents[i]
                                .work_cooldowns
                                .insert(crate::water::dry_key(here), until);
                        }
                        if w.policy.learning {
                            if let crate::water::DrinkSource::OpenWater(pos) = source {
                                crate::experience::depleted(
                                    &mut w.agents[i],
                                    tick,
                                    Known::Water(pos),
                                    pos,
                                );
                                w.agents[i].knowledge.doubt(Known::Water(pos));
                            }
                        }
                        fail(w, i, "selected water is unavailable");
                    }
                } else if let Activity::Drinking { ticks_left, .. } = &mut w.agents[i].activity {
                    *ticks_left -= 1;
                }
            }
            Activity::Mourning { at, ticks_left } => {
                if ticks_left <= 1 {
                    // A visit eases the weight a little and is not repeated until tomorrow (OST-217).
                    let now = w.meta.tick;
                    if let Some(dead) = w.graves.iter().find(|g| g.pos == at).map(|g| g.dead) {
                        let a = &mut w.agents[i];
                        crate::mind::bereavement::eased_by_visit(&mut a.bereaved, dead);
                        a.work_cooldowns.insert(
                            crate::mind::bereavement::visit_key(dead),
                            now + crate::time::TICKS_PER_DAY,
                        );
                    }
                    finish(w, i, 0);
                } else if let Activity::Mourning { ticks_left, .. } = &mut w.agents[i].activity {
                    *ticks_left -= 1;
                }
            }
            Activity::Smashing { at, over } => {
                crate::systems::strain::smash(w, i, Some((at, over)));
            }
            Activity::Giving { to, item, tries } => give(w, i, to, item, tries),
            Activity::Fetching { item } => fetch(w, i, item),
            Activity::Loitering { ticks_left } | Activity::Staying { ticks_left, .. } => {
                let watching = matches!(
                    w.agents[i].activity,
                    Activity::Loitering { .. }
                        | Activity::Staying {
                            why: crate::mind::Stay::LookingAbout,
                            ..
                        }
                ) && w.agents[i]
                    .intent
                    .active
                    .is_some_and(|t| t.target.purpose == crate::intent::Purpose::Observe);
                let a = &w.agents[i];
                let cooled = matches!(
                    a.activity,
                    Activity::Staying {
                        why: crate::mind::Stay::CoolingOff,
                        ..
                    }
                ) && w.temp_at(a.pos) < a.species_def().climate.comfort_c[1];
                if ticks_left <= 1 || cooled || (watching && !still_watching(w, i)) {
                    // Whoever stopped to look about has read the markers beside them (#1819).
                    if matches!(
                        w.agents[i].activity,
                        Activity::Staying {
                            why: crate::mind::Stay::LookingAbout,
                            ..
                        }
                    ) {
                        let marked = crate::accounts::markers(w);
                        crate::accounts::read_markers(w, i, &marked);
                    }
                    finish(w, i, 0);
                } else if let Activity::Loitering { ticks_left }
                | Activity::Staying { ticks_left, .. } = &mut w.agents[i].activity
                {
                    *ticks_left -= 1;
                }
            }
            Activity::Eating { item, ticks_left } => {
                let Some(ix) = w.items.iter().position(|it| it.id == item) else {
                    let a = &mut w.agents[i];
                    if w.policy.learning {
                        let here = a.pos;
                        crate::experience::depleted(a, tick, Known::Item(item), here);
                    }
                    a.knowledge.forget(Known::Item(item));
                    fail(w, i, "food gone");
                    continue;
                };
                let here = w.agents[i].pos;
                let near = match w.items[ix].place {
                    ItemPlace::Ground(p) => p.dist(here) <= 1,
                    ItemPlace::Carried(id) | ItemPlace::Held(id) => id == w.agents[i].id,
                };
                if !near {
                    if w.policy.learning {
                        crate::experience::depleted(
                            &mut w.agents[i],
                            tick,
                            Known::Item(item),
                            here,
                        );
                        // Never learn where it went from this failure. A sighting of the
                        // new location during the walk still stands.
                        if w.agents[i]
                            .knowledge
                            .get(Known::Item(item))
                            .is_some_and(|b| b.pos.dist(here) <= 1)
                        {
                            w.agents[i].knowledge.forget(Known::Item(item));
                        }
                    } else {
                        w.agents[i].knowledge.doubt(Known::Item(item));
                    }
                    fail(w, i, "food moved");
                    continue;
                }
                // A meal is taken to the table when one has a free seat in reach (OST-312).
                if ticks_left == MEAL_TICKS && to_the_table(w, i, ix) {
                    continue;
                }
                if ticks_left <= 1 {
                    let kind = w.items[ix].kind;
                    let quality = w.items[ix].quality;
                    let rot = w.items[ix].rot;
                    let at_table = seated_at_table(w, here);
                    // Starving: too hungry to take it to a table (OST-312's line). A meal eaten at
                    // the table was not (they were taken there only when not starving), though the
                    // quarter hour at the table may have taken them under the line since.
                    let starving = !at_table && w.agents[i].needs.hunger < STARVING;
                    w.consume_item(item, 1, "eat");
                    if !w.items.iter().any(|it| it.id == item) {
                        w.agents[i].knowledge.forget(Known::Item(item));
                    }
                    let a = &mut w.agents[i];
                    // What a food is worth to them depends on what they are (P4).
                    let gain = kind.nutrition_hours() / crate::mind::needs::HUNGER_HOURS
                        * a.species_def().diet_factor(kind);
                    a.needs.hunger = (a.needs.hunger + gain).min(1.0);
                    a.needs.comfort = (a.needs.comfort + quality * 0.1).min(1.0);
                    a.last_meal = Some(tick);
                    let ev = EventKind::Ate {
                        agent: a.id,
                        item: Some(item),
                        quality,
                        at_table,
                        starving,
                    };
                    // A meal is not history: the systems that care see it this tick (thoughts,
                    // memory), but it is not kept (it was 42% of a 30-year chronicle).
                    let eid = w.events.push(tick, Some(here), Severity::Trace, ev);
                    // How the meal felt: its quality, and relief if they were very hungry.
                    let valence = ((quality - 0.5) * 1.6 + if gain > 0.5 { 0.2 } else { 0.0 })
                        .clamp(-1.0, 1.0);
                    let a = &mut w.agents[i];
                    if let Some(trace) = &mut w.sense_trace {
                        trace.transient(
                            a.id,
                            here,
                            here,
                            kind.label(),
                            tick,
                            crate::view::senses::Channel::Taste,
                        );
                    }
                    if w.policy.remembers_senses() {
                        notice(
                            a,
                            tick,
                            Sense::Taste(kind),
                            here,
                            (quality - 0.5) * 2. - rot,
                        );
                    }
                    let salience = 0.3 + (1.0 - a.needs.hunger).min(0.5);
                    a.remember(
                        tick,
                        MemKind::Meal,
                        Subject::Food(kind),
                        valence,
                        salience,
                        Some(eid),
                    );
                    leave_seat(w, i);
                    finish(w, i, 10);
                } else if let Activity::Eating { ticks_left, .. } = &mut w.agents[i].activity {
                    *ticks_left -= 1;
                }
            }
            Activity::Foraging { plant, ticks_left } => {
                let Some(px) = w
                    .plants
                    .iter()
                    .position(|p| p.pos == plant && p.alive && p.fruit > 0.3)
                else {
                    if w.policy.learning {
                        crate::experience::depleted(
                            &mut w.agents[i],
                            tick,
                            Known::FoodPlant(plant),
                            plant,
                        );
                    }
                    w.agents[i].knowledge.forget(Known::FoodPlant(plant));
                    fail(w, i, "nothing to gather");
                    continue;
                };
                if ticks_left <= 1 {
                    let kind = w.plants[px].kind;
                    // A warning may have arrived en route. Here the gatherer can
                    // identify the actual plant even if the old report was wrong.
                    if crate::plants::recognizes_danger(&w.agents[i], kind as u16) {
                        w.agents[i].knowledge.forget(Known::FoodPlant(plant));
                        fail(w, i, "recognized a poisonous plant");
                        continue;
                    }
                    w.plants[px].fruit = 0.0;
                    // A look-alike (#286): taken for the food it resembles, and some eaten on
                    // the spot.
                    if let Some((_, harm)) = kind.look_alike() {
                        ate_look_alike(w, i, plant, kind, harm);
                        continue;
                    }
                    // What the plant gives, from its row of data (plants.rs `lore`, #286).
                    crate::experience::gathered(w, i, plant);
                    let lore = kind.lore();
                    let (item_kind, base) = match lore.gives {
                        crate::plants::Gives::Food(k) => (k, lore.yields),
                        crate::plants::Gives::Crop(k, _) => (k, 2),
                        _ => (ItemKind::Root, 2),
                    };
                    let skill = w.agents[i].skills.level(Skill::Foraging);
                    let count = base + (skill / 5.0) as u32;
                    let me = w.agents[i].id;
                    // One who gathered for the store before they were hungry (#415, decide.rs)
                    // leaves it on the ground there for the haulers, not in their stomach.
                    let promised =
                        crate::cooperation::gathering(w, i) && item_kind.is_food() && count > 0;
                    // Hunger can change on the walk. Honor the purpose selected at departure.
                    let for_store = !promised
                        && match w.agents[i].intent.active.map(|t| t.target.purpose) {
                            Some(crate::intent::Purpose::Stock) => true,
                            Some(crate::intent::Purpose::Forage) => false,
                            _ => w.agents[i].needs.hunger > STORE_GATHER_HUNGER,
                        };
                    crate::intent::complete(w, i);
                    let here_tile = w.agents[i].pos;
                    // One portion goes into the carrier's hands. Leave the rest for haulers.
                    if promised && count > 1 {
                        w.create_item(
                            item_kind,
                            count - 1,
                            ItemPlace::Ground(here_tile),
                            0.5 + skill / 40.0,
                            "forage",
                        );
                    }
                    let id = w.create_item(
                        item_kind,
                        if promised { 1 } else { count },
                        if for_store && haulers_reach(w, i, here_tile) {
                            ItemPlace::Ground(here_tile)
                        } else {
                            ItemPlace::Carried(me)
                        },
                        0.5 + skill / 40.0,
                        "forage",
                    );
                    let a = &mut w.agents[i];
                    a.practise(Skill::Foraging, 8.0 / 60.0, &mut w.skill_gains);
                    a.knowledge.forget(Known::FoodPlant(plant));
                    let here = a.pos;
                    w.events.push(
                        tick,
                        Some(here),
                        Severity::Minor,
                        EventKind::Foraged {
                            agent: me,
                            at: plant,
                            item: id,
                        },
                    );
                    // Eating out of necessity still teaches foraging. Supplying
                    // others is evidence of taking on a gathering job.
                    if (for_store || promised) && count > 0 {
                        crate::vocation::credit(w, i, crate::vocation::Trade::Gatherer);
                    }
                    // A forage done counts toward gathering as a duty (#602, duties.rs).
                    crate::duties::credit(
                        w,
                        i,
                        crate::society::Role::Forager,
                        crate::duties::FORAGE_CREDIT,
                    );
                    w.agents[i].remember(
                        tick,
                        MemKind::Meal,
                        Subject::Place(plant),
                        0.3,
                        0.3,
                        None,
                    );
                    if for_store || promised {
                        let seen = w.meta.tick;
                        w.agents[i].knowledge.note(
                            Known::Item(id),
                            here_tile,
                            seen,
                            item_kind as u16,
                        );
                        finish(w, i, 10);
                    } else {
                        // Go straight to eating what was gathered.
                        let a = &mut w.agents[i];
                        a.activity = Activity::Eating {
                            item: id,
                            ticks_left: 10 * 20,
                        };
                        a.activity_ticks = 0;
                    }
                } else if let Activity::Foraging { ticks_left, .. } = &mut w.agents[i].activity {
                    *ticks_left -= 1;
                }
            }
            Activity::Sleeping { bed, until } => {
                if let Some(bid) = bed {
                    // Someone else in the bed? (first come keeps it)
                    let other = sleeping_beds
                        .get(&bid)
                        .is_some_and(|sleepers| *sleepers > 1);
                    if other && w.agents[i].activity_ticks < 2 {
                        // Get up and re-decide (their next known free bed), not sleep on the
                        // spot beside the taken bed (#469, FIXLOG 2026-10-29).
                        remove_sleeping_bed(&mut sleeping_beds, bid);
                        // OST-372: turned out of a bed, one remembers who was in it and
                        // thinks a little less of them.
                        let holder = (0..w.agents.len())
                            .filter(|&j| {
                                j != i
                                    && matches!(
                                        w.agents[j].activity,
                                        Activity::Sleeping { bed: Some(b), .. } if b == bid
                                    )
                            })
                            .max_by_key(|&j| (w.agents[j].activity_ticks, std::cmp::Reverse(j)));
                        if let Some(j) = holder {
                            let (oid, oname) = (w.agents[j].id, w.agents[j].name.clone());
                            w.agents[i].relate(oid, -0.03, 0.01, tick);
                            fail(w, i, &format!("{oname} was in the bed"));
                        } else {
                            fail(w, i, "the bed was taken");
                        }
                        continue;
                    }
                }
                let a = &w.agents[i];
                let night = a.rest_time_at(tick);
                let rested = w.agents[i].needs.rest >= 0.99;
                let slept = w.agents[i].activity_ticks as u64;
                // Nobody gets up in the dark for nothing (#587, rule 7, FIXLOG 2026-11-02):
                // before this a rested sleeper rose after eight hours whatever the hour, so
                // one who lay down tired at 19:00 was up at 03:00 to loiter and eat in the
                // dark, tired again by 19:00 the next day, and the day stayed three hours
                // off the clock. They stay abed until their own night ends, unless hunger or
                // thirst gets them up: asleep, thirst falls a quarter as fast, so a night's
                // sleep from 20:00 leaves most people below 0.3 by 04:00, which is not yet a
                // reason to get up in the dark.
                let needs_up = {
                    let n = &w.agents[i].needs;
                    n.hunger < 0.15 || n.thirst < 0.15
                };
                // A fit sleeper has a reason to get up when the camp names them
                // for the watch. Decide then chooses a way to the post.
                // A shower can break an exposed sleep. Recheck periodically, not
                // every tick, and do not keep waking someone with nowhere to go.
                let soaked = crate::houses::individual_plans(w)
                    && w.weather.sky.wet()
                    && a.species == crate::agents::Species::Person
                    && a.band.is_none()
                    && a.wet >= 0.35
                    && slept > 0
                    && slept.is_multiple_of(TICKS_PER_HOUR / 4)
                    && !super::decide::rain_cover(w, a.pos)
                    && super::decide::nearby_cover(w, a).is_some();
                let done = soaked
                    || crate::threat::just_named_for_watch(w, &w.agents[i], tick)
                    || (tick >= until && !night)
                    || (rested && slept > TICKS_PER_HOUR && (!night || needs_up))
                    || tick >= until + TICKS_PER_HOUR * 6;
                if done {
                    if let Some(bid) = bed {
                        remove_sleeping_bed(&mut sleeping_beds, bid);
                    }
                    rise(w, i, until, bed);
                }
            }
            Activity::Talking { with, ticks_left } => {
                // A conversation can outlast the partner's ability to take
                // part. Check contact even in worlds without negotiated consent.
                let other = w.agents.iter().position(|o| o.id == with);
                let Some(j) = other.filter(|&j| {
                    let partner = &w.agents[j];
                    partner.pos.dist(w.agents[i].pos) <= 2 && !partner.activity.is_asleep()
                }) else {
                    crate::cooperation::missed(w, i, with);
                    fail(w, i, "they left");
                    continue;
                };
                let partner = &w.agents[j];
                if i == j
                    || !partner.alive
                    || partner.species != crate::agents::Species::Person
                    || matches!(partner.activity, Activity::Down { .. })
                {
                    crate::cooperation::missed(w, i, with);
                    fail(w, i, "conversation unavailable");
                    continue;
                }
                if w.policy.cooperation {
                    if let Err(reason) = crate::cooperation::consent(w, i, j) {
                        fail(w, i, reason);
                        continue;
                    }
                }
                // Face each other; the partner joins if free.
                let (pi, pj) = (w.agents[i].pos, w.agents[j].pos);
                w.agents[i].facing = crate::agents::Agent::facing_toward(pi, pj);
                if w.agents[j].activity.is_free_to_walk_off() {
                    if w.policy.cooperation {
                        // A willing listener may set aside a stroll, never finish it by talking.
                        crate::intent::failed(w, j, Outcome::Interrupted);
                    }
                    w.agents[j].activity = Activity::Talking {
                        with: w.agents[i].id,
                        ticks_left,
                    };
                    w.agents[j].activity_ticks = 0;
                    w.agents[j].facing = crate::agents::Agent::facing_toward(pj, pi);
                    w.agents[j].path.clear();
                }
                if ticks_left <= 1 {
                    // One who saw a death of the other's kin tells them first, whatever the
                    // talk comes to (OST-228).
                    crate::accounts::break_news(w, i, j);
                    crate::accounts::break_news(w, j, i);
                    // A talk sours into a quarrel when either side thinks little of the other
                    // or is in a foul mood; the chance is small between friends. An active
                    // GetEven against the one being talked to adds to that ill will (OST-559,
                    // #568): a grudge shows as quarrels when the two meet.
                    let (ai_id, aj_id) = (w.agents[i].id, w.agents[j].id);
                    let ill_will = (-w.agents[i].opinion_of(aj_id)).max(0.0)
                        + (-w.agents[j].opinion_of(ai_id)).max(0.0)
                        + 0.3 * get_even_strength(&w.agents[i], aj_id)
                        + 0.3 * get_even_strength(&w.agents[j], ai_id);
                    let foul = (-w.agents[i].mood).max(0.0) + (-w.agents[j].mood).max(0.0);
                    let mut rq = crate::rng::stream(
                        w.meta.seed,
                        &[
                            crate::rng::purpose::AGENT_SOCIAL,
                            ai_id.0 as u64,
                            aj_id.0 as u64,
                            tick,
                        ],
                    );
                    let quarrel_chance = (0.02 + ill_will * 0.35 + foul * 0.2).min(0.8);
                    // OST-510: an infant or small child never quarrels in a talk.
                    let small = !w.agents[i].old_enough_for(crate::agents::Childhood::Older, tick)
                        || !w.agents[j].old_enough_for(crate::agents::Childhood::Older, tick);
                    if !small && rand::Rng::gen::<f32>(&mut rq) < quarrel_chance {
                        for (x, y) in [(i, j), (j, i)] {
                            let other = w.agents[y].id;
                            let a = &mut w.agents[x];
                            a.needs.social = (a.needs.social + 0.1).min(1.0);
                            a.relate(other, -0.15, 0.05, tick);
                            a.met(other, tick);
                            a.remember(
                                tick,
                                MemKind::Company,
                                Subject::Person(other),
                                -0.7,
                                0.6,
                                None,
                            );
                            // OST-241: the Quarrel thought (added from the event below) is the
                            // lasting cost; a direct mood write lasted one needs pass.
                        }
                        let here = w.agents[i].pos;
                        let qid = w.events.push(
                            tick,
                            Some(here),
                            Severity::Notable,
                            EventKind::Quarrelled { a: ai_id, b: aj_id },
                        );
                        // Each will judge it once they see how the other really was (#568).
                        w.agents[i].conscience.quarrelled(aj_id, Some(qid), tick);
                        w.agents[j].conscience.quarrelled(ai_id, Some(qid), tick);
                        crate::intent::failed(w, i, Outcome::Different);
                        finish(w, i, 60);
                        if matches!(w.agents[j].activity, Activity::Talking { .. }) {
                            crate::intent::failed(w, j, Outcome::Different);
                            finish(w, j, 60);
                        }
                        // #404 (2026-10-27 fix-404-feuds): between two who bear each other ill
                        // will, half the time it comes to blows, started by whoever thinks the
                        // worse of the other: a fight, judged, and between two families a
                        // grievance toward a feud.
                        let (oij, oji) =
                            (w.agents[i].opinion_of(aj_id), w.agents[j].opinion_of(ai_id));
                        if oij < BLOWS_AT && oji < BLOWS_AT && rand::Rng::gen_bool(&mut rq, 0.5) {
                            let (x, y) = if oij <= oji { (i, aj_id) } else { (j, ai_id) };
                            crate::systems::strain::fight(w, x, y, Some(qid), &mut rq);
                        }
                        continue;
                    }
                    let warmth = 0.5 + w.agents[i].skills.level(Skill::Social) / 40.0;
                    for k in [i, j] {
                        let a = &mut w.agents[k];
                        a.needs.social = (a.needs.social + 0.35).min(1.0);
                        a.practise(Skill::Social, 0.1, &mut w.skill_gains);
                        crate::vocation::credit(w, k, crate::vocation::Trade::Speaker);
                    }
                    let (ai, aj) = (w.agents[i].id, w.agents[j].id);
                    w.events.push(
                        tick,
                        Some(pi),
                        Severity::Minor,
                        EventKind::Talked {
                            a: ai,
                            b: aj,
                            warmth,
                        },
                    );
                    let v = (warmth - 0.45) * 2.0;
                    let v = if v > 0.0 {
                        v * w.agents[i]
                            .beliefs
                            .weight(crate::mind::beliefs::Topic::Trust, -1.0)
                    } else {
                        v
                    };
                    crate::systems::beliefs::share(w, i, j, tick);
                    crate::lore::on_talk(w, i, j);
                    crate::accounts::on_talk(w, i, j);
                    crate::thefts::on_talk(w, i, j);
                    // A specific question can draw a practical answer without the
                    // warmth that would ordinarily prompt spontaneous sharing.
                    let ask_i = crate::experience::question(w, i);
                    let ask_j = crate::experience::question(w, j);
                    if warmth > TELLS_PLACES_ABOVE || ask_j {
                        tell_places(w, i, j);
                    }
                    if warmth > TELLS_PLACES_ABOVE || ask_i {
                        tell_places(w, j, i);
                    }
                    w.agents[i].remember(
                        tick,
                        MemKind::Company,
                        Subject::Person(aj),
                        v,
                        0.35 + warmth * 0.3,
                        None,
                    );
                    w.agents[j].remember(
                        tick,
                        MemKind::Company,
                        Subject::Person(ai),
                        v,
                        0.35 + warmth * 0.3,
                        None,
                    );
                    w.agents[i].relate(aj, v * 0.12, 0.08, tick);
                    w.agents[j].relate(ai, v * 0.12, 0.08, tick);
                    w.agents[i].met(aj, tick);
                    w.agents[j].met(ai, tick);
                    crate::social::resolve_interaction(w, i, j);
                    if w.policy.cooperation {
                        crate::cooperation::on_talk(w, i, j);
                    }
                    finish(w, i, 40);
                    if matches!(w.agents[j].activity, Activity::Talking { .. }) {
                        finish(w, j, 40);
                    }
                } else if let Activity::Talking { ticks_left, .. } = &mut w.agents[i].activity {
                    *ticks_left -= 1;
                }
            }
        }
    }
}

/// How warm a talk must be for either side to say where they found food or water (OST-547).
const TELLS_PLACES_ABOVE: f32 = 0.6;
/// How far from the listener a place may be and still be worth the telling (OST-547).
const TELL_PLACE_RANGE: i32 = 40;
/// Only a food plant seen fruiting in the last two hours is news worth telling (OST-547): fruit
/// is picked and falls, and old word of a bush sends the listener to a bare one (a six-hour
/// window sent more to bare bushes in the ten-day meadow runs). Water stays.
const TELL_PLACE_WITHIN: u64 = 2 * TICKS_PER_HOUR;
/// How far the listener trusts a place they were told of (OST-547): hearsay, not their own
/// eyes; their own later sighting replaces it at full confidence.
pub const HEARD_PLACE_CONFIDENCE: f32 = 0.6;

/// At the end of a talk that was warm, or in which the listener had a practical question, the
/// teller says where they saw a fruiting food plant in the last two hours and where they found
/// good water (OST-547), and tells someone in mourning what they know of where the dead lie
/// (#1819). Of what they know within 40 tiles of the listener it is what the listener has no word
/// of, knows less freshly, or (for a plant) has not gathered from since, the freshest of each
/// kind. The listener holds it as seen when the
/// teller saw it, at hearsay's confidence. Salt and foul water is not passed on, nor a plant
/// the listener knows for a look-alike. Ties go to the first in the teller's mind, so it is
/// the same on every run.
fn tell_places(w: &mut World, teller: usize, listener: usize) {
    let (t, l) = (&w.agents[teller], &w.agents[listener]);
    let near = l.pos;
    let now = w.meta.tick;
    let freshest = |want: &dyn Fn(&Known, &crate::mind::knowledge::Belief) -> bool| {
        let mut best: Option<(Known, crate::mind::knowledge::Belief)> = None;
        for (k, b) in t.knowledge.map.iter() {
            if !want(k, b)
                || b.pos.dist(near) > TELL_PLACE_RANGE
                || (w.policy.learning && l.experience.contradicted(*k, b))
            {
                continue;
            }
            if l.knowledge
                .get(*k)
                .is_some_and(|h| h.seen_tick >= b.seen_tick)
            {
                continue;
            }
            if best.is_none_or(|(_, x)| b.seen_tick > x.seen_tick) {
                best = Some((*k, *b));
            }
        }
        best
    };
    // Nor a plant the listener has gathered from since the teller saw it: they know better
    // (a harvest is forgotten from the map but remembered as a meal there).
    let gathered_since = |b: &crate::mind::knowledge::Belief| {
        l.memories.short.iter().any(|r| {
            r.kind == MemKind::Meal && r.subject == Subject::Place(b.pos) && r.tick >= b.seen_tick
        })
    };
    let plant = freshest(&|k, b| {
        matches!(k, Known::FoodPlant(_))
            && now.saturating_sub(b.seen_tick) <= TELL_PLACE_WITHIN
            && !gathered_since(b)
            && !crate::plants::recognizes_danger(t, b.tag)
            && !crate::plants::recognizes_danger(l, b.tag)
    });
    let water = freshest(&|k, b| {
        matches!(k, Known::Water(_))
            && b.tag != crate::floods::TAG_WATER_FOUL
            && b.tag != crate::floods::TAG_WATER_SALT
    });
    // #1819: to someone who mourns a person whose grave they do not know, a teller who knows whose
    // it is says so (`accounts::tell_whose`, below). One who only knows that a grave stands
    // somewhere can say that much, and the listener may go and look; one who knows it for
    // somebody else's does not bring it up.
    let whose_unknown = l
        .bereaved
        .iter()
        .any(|b| crate::accounts::knows_grave_of(w, l, b.who).is_none());
    let marker = whose_unknown
        .then(|| {
            freshest(&|k, b| {
                matches!(k, Known::Structure(_))
                    && b.tag == crate::structures::StructureKind::Grave as u16
                    && !crate::accounts::looked_into(l, b.pos)
                    && !crate::accounts::knows_occupant(t, b.pos)
            })
        })
        .flatten();
    let whose = crate::accounts::tell_whose(w, teller, listener, TELL_PLACE_RANGE);
    let marker = marker.filter(|_| !whose);
    for (k, b) in [plant, water, marker].into_iter().flatten() {
        crate::experience::tell(w, teller, listener, k, b);
    }
}

fn sleeping_bed_counts(w: &World) -> BTreeMap<crate::ids::StructureId, usize> {
    let mut counts = BTreeMap::new();
    for a in &w.agents {
        if let Activity::Sleeping { bed: Some(bid), .. } = a.activity {
            *counts.entry(bid).or_insert(0) += 1;
        }
    }
    counts
}

fn remove_sleeping_bed(
    counts: &mut BTreeMap<crate::ids::StructureId, usize>,
    bid: crate::ids::StructureId,
) {
    if let Some(count) = counts.get_mut(&bid) {
        *count -= 1;
        if *count == 0 {
            counts.remove(&bid);
        }
    }
}

/// `i` ate some of a look-alike plant at `at`, taking it for food (#286): they sicken, and
/// from now on they know it and leave it (`plants::knows_look_alike`; design rule 3, knowledge
/// belongs to people). The sickness is as bad as the plant is.
fn ate_look_alike(
    w: &mut World,
    i: usize,
    at: crate::ids::TilePos,
    kind: crate::plants::PlantKind,
    harm: f32,
) {
    let tick = w.meta.tick;
    let what = format!("a poisoning from {}", kind.label());
    crate::systems::health::catch_at(w, i, crate::body::IllnessKind::Poisoned, harm, &what);
    let a = &mut w.agents[i];
    a.knowledge.forget(Known::FoodPlant(at));
    if !a.shuns.contains(&kind) {
        a.shuns.push(kind);
    }
    a.remember(tick, MemKind::Meal, Subject::Place(at), -0.6, 0.6, None);
    // Those awake who saw it (within eight tiles on the level, in sight, as learning by
    // watching works) learn the plant too; others hear of it by talk (social.rs).
    let me = w.agents[i].pos;
    let grid = &w.grid;
    for b in w.agents.iter_mut() {
        if b.alive
            && b.species == crate::agents::Species::Person
            && b.pos.z == me.z
            && b.pos.dist(me) <= 8
            && !b.activity.is_asleep()
            && !b.shuns.contains(&kind)
            && crate::mind::perception::line_of_sight(grid, b.pos, me)
        {
            b.shuns.push(kind);
        }
    }
    crate::experience::unsafe_food(w, i, at);
    crate::intent::failed(w, i, Outcome::Different);
    finish(w, i, 10);
}

/// A sleeper gets up (#587): the night's rest remembered, the day's memories settled, a night
/// cut short felt, `Slept` on record, and standing a minute before choosing again. Called when
/// the sleep runs its course (`step`) and when a scream wakes them (OST-463,
/// `perceive::hear`). A bed they held is theirs no longer once they are up.
pub fn rise(w: &mut World, i: usize, until: u64, bed: Option<crate::ids::StructureId>) {
    let tick = w.meta.tick;
    let in_bed = bed.is_some();
    let a = &mut w.agents[i];
    let hours = a.activity_ticks as f32 / TICKS_PER_HOUR as f32;
    let here_p = a.pos;
    a.remember(
        tick,
        MemKind::Rest,
        Subject::Place(here_p),
        if in_bed { 0.4 } else { -0.3 },
        0.25,
        None,
    );
    if w.policy.remembers_senses() && hours >= 1. {
        let (sense, value) = if in_bed {
            (Sense::Bed, 1.)
        } else {
            (Sense::HardGround, -1.)
        };
        notice(a, tick, sense, here_p, value);
        if let Some(trace) = &mut w.sense_trace {
            trace.transient(
                a.id,
                here_p,
                here_p,
                if in_bed { "bed" } else { "hard ground" },
                tick,
                crate::view::senses::Channel::Touch,
            );
        }
    }
    let anxious = a.traits.has(crate::mind::Trait::Cautious);
    let curious = a.traits.has(crate::mind::Trait::Curious);
    let settled = a.memories.consolidate(tick, anxious, curious);
    if settled > 0 {
        let id = a.id;
        w.events.push(
            tick,
            Some(here_p),
            Severity::Trace,
            EventKind::Dreamt {
                agent: id,
                consolidated: settled,
            },
        );
    }
    let a = &mut w.agents[i];
    if std::env::var("HF_TRACE_SLEEP").is_ok() {
        eprintln!(
            "SLEEP {} tick {} until {} ticks {} rest {:.2} hunger {:.2}",
            a.name, tick, until, a.activity_ticks, a.needs.rest, a.needs.hunger
        );
    }
    // OST-242: a night cut short, after a day awake, is felt the next day. A nap soon
    // after a full night is not a broken night.
    if hours < 6.0 && tick.saturating_sub(a.last_sleep) >= 8 * TICKS_PER_HOUR {
        a.thoughts
            .add(crate::mind::thoughts::ThoughtKind::SleptBadly, tick, None);
    }
    a.last_sleep = tick;
    // OST-226: where they sleep is where a tantrum over them is taken.
    if bed.is_some() {
        a.last_bed = bed;
    }
    let id = a.id;
    let here = a.pos;
    w.events.push(
        tick,
        Some(here),
        Severity::Minor,
        EventKind::Slept {
            agent: id,
            hours,
            in_bed,
        },
    );
    finish(w, i, 20);
}

/// How many times one taking food to someone (OST-379) walks on after them, when they have
/// moved from where they were.
pub const GIVE_WALKS: u8 = 3;

/// The cooldown key for the line said when someone brings `to` food (OST-379): once a pair a
/// day, kept by the giver.
fn give_key(to: crate::ids::AgentId) -> u32 {
    0x4600_0000 | (to.0 & 0x00FF_FFFF)
}

/// One of the stack at `ix`, put at `place`: the stack itself when it is the last one, else
/// one split off it as hauling does (`systems/work.rs` `Step::PickUp`). Its id.
fn one_of(w: &mut World, ix: usize, place: ItemPlace) -> crate::ids::ItemId {
    if w.items[ix].count <= 1 {
        w.items[ix].place = place;
        return w.items[ix].id;
    }
    w.items[ix].count -= 1;
    let it = &w.items[ix];
    let (kind, quality, material, rot) = (it.kind, it.quality, it.material, it.rot);
    let id = w.alloc_item_id();
    w.items.push(crate::items::Item {
        id,
        kind,
        count: 1,
        place,
        quality,
        material,
        story: None,
        rot,
        flood_ticks: w.items[ix].flood_ticks,
        kept_by: None,
    });
    id
}

/// OST-387: one come back for their treasure (decide.rs `Goal::Fetch`) takes it up if it still
/// lies beside them (`legend::fetch`); if it has gone, they no longer trust where they saw it.
fn fetch(w: &mut World, i: usize, item: crate::ids::ItemId) {
    if crate::legend::fetch(w, i, item) {
        w.agents[i].knowledge.forget(Known::Item(item));
        finish(w, i, 10);
    } else {
        w.agents[i].knowledge.doubt(Known::Item(item));
        fail(w, i, "it was not there");
    }
}

/// OST-379: one taking food to `to` (decide.rs `Goal::GiveFood`) is where they were going.
/// They take one of the food up if it lies here, then hand one to `to` if `to` is beside them,
/// or walk on after them, at most `GIVE_WALKS` times. One who has eaten since keeps it from
/// them. The one fed is grateful and owes them (social.rs).
fn give(w: &mut World, i: usize, to: crate::ids::AgentId, item: crate::ids::ItemId, tries: u8) {
    let tick = w.meta.tick;
    let (me, here) = (w.agents[i].id, w.agents[i].pos);
    let Some(ix) = w.items.iter().position(|it| it.id == item) else {
        w.agents[i].knowledge.forget(Known::Item(item));
        fail(w, i, "food gone");
        return;
    };
    // Someone can claim the portion while the giver is walking to it.
    if !w
        .reservations
        .is_free_for(crate::work::ResKey::Item(item), me)
    {
        fail(w, i, "food already claimed");
        return;
    }
    // Reconsider before splitting a stack. The other person may have
    // found food or moved out of sight during the walk to the stores.
    let Some(j) = w.agents.iter().position(|o| o.id == to && o.alive) else {
        fail(w, i, "they were gone");
        return;
    };
    if !super::decide::located(w, i, &w.agents[j]) {
        fail(w, i, "lost sight of the recipient");
        return;
    }
    let activity = match &w.agents[j].activity {
        Activity::Going { then, .. } => then.as_ref(),
        activity => activity,
    };
    if matches!(activity, Activity::Eating { .. })
        || w.agents[j].activity.is_asleep()
        || w.agents[j].needs.hunger >= crate::systems::decide::GIVE_HUNGRY
        || w.items
            .iter()
            .any(|it| it.kind.is_food() && it.place == ItemPlace::Carried(to))
    {
        crate::intent::failed(w, i, Outcome::Different);
        finish(w, i, 10);
        return;
    }
    let held = match w.items[ix].place {
        ItemPlace::Carried(id) if id == me => item,
        ItemPlace::Ground(p) if p.dist(here) <= 1 => {
            // A diner may have started eating after the gift was planned.
            // Leave one portion per diner and split only an actual surplus.
            let (_, claimed) = super::decide::spoken_for(w, i);
            if claimed.get(&item).copied().unwrap_or(0) >= w.items[ix].count {
                fail(w, i, "food already claimed");
                return;
            }
            let taken = one_of(w, ix, ItemPlace::Carried(me));
            if taken == item {
                w.agents[i].knowledge.forget(Known::Item(item));
            }
            taken
        }
        _ => {
            w.agents[i].knowledge.doubt(Known::Item(item));
            fail(w, i, "food moved");
            return;
        }
    };
    let there = w.agents[j].pos;
    if there.dist(here) > 1 {
        if tries < GIVE_WALKS
            && there.dist(here) <= crate::systems::decide::GIVE_RANGE
            && w.path_agent_to(i, there)
        {
            let a = &mut w.agents[i];
            a.activity = Activity::Going {
                to: there,
                then: Box::new(Activity::Giving {
                    to,
                    item: held,
                    tries: tries + 1,
                }),
            };
            a.activity_ticks = 0;
        } else {
            fail(w, i, "they had gone on");
        }
        return;
    }
    let Some(hx) = w.items.iter().position(|it| it.id == held) else {
        fail(w, i, "food gone");
        return;
    };
    let kind = w.items[hx].kind;
    let gift = one_of(w, hx, ItemPlace::Carried(to));
    w.agents[j]
        .knowledge
        .note(Known::Item(gift), there, tick, kind as u16);
    w.agents[i].facing = crate::agents::Agent::facing_toward(here, there);
    let key = give_key(to);
    let said = w.agents[i]
        .work_cooldowns
        .get(&key)
        .is_some_and(|t| *t > tick);
    if !said {
        w.agents[i]
            .work_cooldowns
            .insert(key, tick + crate::time::TICKS_PER_DAY);
    }
    w.events.push(
        tick,
        Some(here),
        if said {
            Severity::Trace
        } else {
            Severity::Notable
        },
        EventKind::GaveFood { by: me, to },
    );
    finish(w, i, 10);
}

/// A walk to `then` that found no way after all. A tantrum on the way to someone's things
/// (OST-226) breaks what is nearest where it stopped, as one aimed at nobody does.
// Only a visible, still distressed stranger sustains detached interest.
// Reconsider immediately for personal ties, a care duty, or new fear.
fn still_watching(w: &World, i: usize) -> bool {
    let a = &w.agents[i];
    if crate::experience::appraisal(a, w.policy.personality).0
        != crate::experience::Response::Observe
        || a.duties.held.contains(&crate::society::Role::Healer)
    {
        return false;
    }
    let range = crate::systems::perceive::sight_radius(w, a, w.meta.tick).min(2);
    let mut witness = false;
    for b in &w.agents {
        if b.id == a.id
            || !b.alive
            || b.species != crate::agents::Species::Person
            || !b.body.needs_care()
            || b.pos.dist(a.pos) > range
            || !crate::mind::perception::line_of_sight(&w.grid, a.pos, b.pos)
        {
            continue;
        }
        if a.partner == Some(b.id)
            || a.mother == Some(b.id)
            || a.father == Some(b.id)
            || b.mother == Some(a.id)
            || b.father == Some(a.id)
            || a.opinion_of(b.id) > 0.3
        {
            return false;
        }
        witness = true;
    }
    witness
}

fn gave_up_on_the_way(w: &mut World, i: usize, then: &Activity) {
    if matches!(then, Activity::Smashing { .. }) {
        crate::systems::strain::smash(w, i, None);
    }
}

fn finish(w: &mut World, i: usize, idle: u32) {
    crate::intent::complete(w, i);
    let a = &mut w.agents[i];
    a.activity = Activity::Idle;
    a.activity_ticks = 0;
    a.idle_ticks = idle;
    a.path.clear();
}

/// How long a meal from the store takes (decide.rs `Goal::EatItem`). Only a meal at its very
/// start, not one already carried to a seat, is taken to the table.
pub const MEAL_TICKS: u32 = 15 * crate::time::TICKS_PER_MINUTE as u32;

/// Below this fullness a person is starving and eats where they stand (decide.rs interrupts
/// anything but eating below it).
const STARVING: f32 = 0.08;

/// The longest walk, in steps, taken to eat at a table: `free_seat` looks 8 tiles round, but
/// the way there may be longer (round a wall, in at a door), and a long detour is not worth
/// a seat to one getting hungry.
const TABLE_WALK: usize = 12;

/// How many seats are tried, nearest first, for one whose way fits `TABLE_WALK`.
const SEATS_TRIED: usize = 4;

/// Is the activity a meal, or the walk to one?
pub fn at_a_meal(act: &Activity) -> bool {
    match act {
        Activity::Eating { .. } => true,
        Activity::Going { then, .. } => matches!(**then, Activity::Eating { .. }),
        _ => false,
    }
}

/// Is this seat lease one taken for a meal: a stool or chair's station?
pub fn is_seat_key(w: &World, k: crate::work::ResKey) -> bool {
    use crate::structures::StructureKind as K;
    match k {
        crate::work::ResKey::Station(sid) => w
            .structures
            .iter()
            .any(|s| s.id == sid && matches!(s.kind, K::Stool | K::Chair)),
        _ => false,
    }
}

/// OST-313: whether `here` is a finished stool or chair with a finished table orthogonally
/// beside it, on the same level: where a meal counts as eaten at a table.
pub fn seated_at_table(w: &World, here: crate::ids::TilePos) -> bool {
    use crate::structures::StructureKind as K;
    let done = |s: &&crate::structures::Structure| s.progress >= 1.0;
    w.structures
        .iter()
        .filter(done)
        .any(|s| s.pos == here && matches!(s.kind, K::Stool | K::Chair))
        && w.structures.iter().filter(done).any(|t| {
            t.kind == K::Table
                && t.pos.z == here.z
                && (t.pos.x - here.x).abs() + (t.pos.y - here.y).abs() == 1
        })
}

/// Let go of any seat held for a meal.
fn leave_seat(w: &mut World, i: usize) {
    let who = w.agents[i].id;
    let held: Vec<_> = w
        .reservations
        .held_by(who)
        .into_iter()
        .filter(|k| is_seat_key(w, *k))
        .collect();
    for k in held {
        w.reservations.release(who, k);
    }
}

/// OST-312: one who is hungry but not starving takes a portion to a free seat at a table
/// within 8 tiles, if the way there keeps off unsafe ground, and eats it there. The seat is
/// held for the meal. Returns true if they set off.
fn to_the_table(w: &mut World, i: usize, ix: usize) -> bool {
    let a = &w.agents[i];
    if a.needs.hunger < STARVING {
        return false;
    }
    let who = a.id;
    let here = a.pos;
    let seated = w.structures.iter().any(|s| {
        s.pos == here
            && s.progress >= 1.0
            && matches!(
                s.kind,
                crate::structures::StructureKind::Stool | crate::structures::StructureKind::Chair
            )
    });
    if seated {
        return false;
    }
    // The nearest seat first; if the way to it is over the walk or crosses unsafe ground, the next
    // nearest, up to a few (each is a path search), and a seat none of whose ways will do is no
    // seat (#1785).
    let mut chosen = None;
    for (seat, at) in crate::houses::free_seats(w, here, 8, true, who).take(SEATS_TRIED) {
        let key = crate::work::ResKey::Station(seat);
        let until = w.meta.tick + TICKS_PER_HOUR;
        if !w.reservations.acquire_all(who, &[key], until) {
            continue;
        }
        if !w.path_agent_to(i, at)
            || w.agents[i].path.len() > TABLE_WALK
            || w.agents[i]
                .path
                .iter()
                .any(|p| crate::systems::decide::unsafe_ground(w, *p))
        {
            w.agents[i].path.clear();
            w.reservations.release(who, key);
            continue;
        }
        chosen = Some(at);
        break;
    }
    let Some(at) = chosen else {
        return false;
    };
    // One portion goes with them; the rest stays where it was.
    let item = if w.items[ix].count > 1 && !matches!(w.items[ix].place, ItemPlace::Carried(_)) {
        w.items[ix].count -= 1;
        let src = &w.items[ix];
        let (kind, quality, material, rot) = (src.kind, src.quality, src.material, src.rot);
        let nid = w.alloc_item_id();
        w.items.push(crate::items::Item {
            id: nid,
            kind,
            count: 1,
            place: ItemPlace::Carried(who),
            quality,
            material,
            story: None,
            rot,
            flood_ticks: w.items[ix].flood_ticks,
            kept_by: None,
        });
        nid
    } else {
        w.items[ix].place = ItemPlace::Carried(who);
        w.items[ix].id
    };
    let a = &mut w.agents[i];
    a.activity = Activity::Going {
        to: at,
        then: Box::new(Activity::Eating {
            item,
            ticks_left: MEAL_TICKS - 1,
        }),
    };
    a.activity_ticks = 0;
    true
}

fn fail(w: &mut World, i: usize, reason: &str) {
    let outcome = match w.agents[i].activity {
        Activity::Going { to, .. } => {
            crate::experience::blocked(w, i, to);
            Outcome::Blocked
        }
        Activity::Sleeping { .. } => Outcome::Busy,
        Activity::Foraging { .. } if reason == "recognized a poisonous plant" => Outcome::Different,
        Activity::Talking { .. } if reason == "conversation declined" => Outcome::Different,
        Activity::Talking { .. } if reason == "conversation interrupted" => Outcome::Interrupted,
        _ => Outcome::Missing,
    };
    crate::intent::failed(w, i, outcome);
    if at_a_meal(&w.agents[i].activity) {
        leave_seat(w, i);
    }
    let a = &mut w.agents[i];
    let goal = a.activity.name().to_string();
    a.activity = Activity::Idle;
    a.activity_ticks = 0;
    a.idle_ticks = 30;
    a.path.clear();
    a.path_blocked = false;
    let id = a.id;
    let here = a.pos;
    w.events.push(
        w.meta.tick,
        Some(here),
        Severity::Trace,
        EventKind::PlanFailed {
            agent: id,
            goal,
            reason: reason.into(),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::{remove_sleeping_bed, sleeping_bed_counts};
    use crate::agents::Species;
    use crate::ids::{StructureId, TilePos};
    use crate::mind::Activity;
    use crate::world::gen::GenParams;
    use crate::World;

    #[test]
    fn sleeping_bed_index_tracks_conflicts_without_an_agent_scan() {
        let mut w = World::generate(428, GenParams::small());
        let bed = StructureId(77);
        let first = w.spawn_agent(Species::Person, TilePos::new(4, 4, 1));
        let second = w.spawn_agent(Species::Person, TilePos::new(5, 4, 1));
        for id in [first, second] {
            let i = w.agents.iter().position(|a| a.id == id).unwrap();
            w.agents[i].activity = Activity::Sleeping {
                bed: Some(bed),
                until: 100,
            };
        }

        let mut counts = sleeping_bed_counts(&w);
        assert_eq!(counts.get(&bed), Some(&2));
        assert!(counts.get(&bed).is_some_and(|sleepers| *sleepers > 1));
        remove_sleeping_bed(&mut counts, bed);
        assert_eq!(counts.get(&bed), Some(&1));
        assert!(counts.get(&bed).is_none_or(|sleepers| *sleepers <= 1));
    }
}
