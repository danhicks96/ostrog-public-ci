//! Needs decay. Striped: each agent updates once every 20 ticks (one game-minute).

use crate::events::{EventKind, Severity};
use crate::world_state::World;

pub const STRIPE: u32 = 20;

/// A grazing animal burns food at half a waking person's rate for its size: it does no work,
/// and grazes through the day and the night (#422).
pub const ANIMAL_BURN: f32 = 0.5;

/// How much of a sound seat's rest a wrecked one still gives (#1726): a worn chair still bears
/// a body, only less well. Between it and 1.0 the share runs with the seat's condition; it is
/// never as little as no seat at all, and a seat is not unusable at any wear.
pub const WORN_SEAT_SHARE: f32 = 0.5;

/// The share of a sound seat's rest one in this condition gives.
pub fn seat_share(condition: f32) -> f32 {
    WORN_SEAT_SHARE + (1.0 - WORN_SEAT_SHARE) * condition.clamp(0.0, 1.0)
}

/// Hours to recover full comfort on the finished seat under this person: the seat's own, slower
/// the more worn it is.
/// Only look up furniture for activities that can be done sitting down.
fn seat_hours(
    a: &crate::agents::Agent,
    structures: &[crate::structures::Structure],
) -> Option<f32> {
    use crate::mind::{Activity, Stay};
    use crate::structures::StructureKind::{Chair, Stool};

    if a.is_moving()
        || !matches!(
            a.activity,
            Activity::Eating { .. }
                | Activity::Staying {
                    why: Stay::AtHearth | Stay::Warming,
                    ..
                }
        )
    {
        return None;
    }
    structures
        .iter()
        .filter(|s| s.pos == a.pos && s.progress >= 1.0)
        .find_map(|s| match s.kind {
            Stool => Some(12.0 / seat_share(s.condition)),
            Chair => Some(8.0 / seat_share(s.condition)),
            _ => None,
        })
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    let stripe = (tick % STRIPE as u64) as usize;
    let mut events = Vec::new();
    // Heat dries a body faster (#433): half as fast again above 25 C, twice above 30.
    // Reckoned where the person stands (#268): the heights run hotter than the valley floor.
    // Not below ground (#1638): the lapse's warmth by depth is the surface reading carried
    // down a shaft, not a place that is hot, and heat discomfort (hazards.rs) leaves everyone
    // below ground out of it; the two rules agree.
    let valley = w.weather.temperature_c;
    let base = w
        .grid
        .ground_z(w.meta.founding_site.x, w.meta.founding_site.y);
    // Below ground only a real fire or furnace in sight warms the body past the surface rate
    // (#1638); the rooms are searched once, and only if somebody down there is being stepped.
    let mut hearths = super::hazards::Heat::default();
    let by_fire: Vec<bool> = (0..w.agents.len())
        .map(|i| {
            let a = &w.agents[i];
            a.alive
                && i % STRIPE as usize == stripe
                && a.species == crate::agents::Species::Person
                && crate::underground::below_in(&w.grid, a.pos)
                && hearths.beside_fire(w, a.pos)
        })
        .collect();
    for (i, a) in w.agents.iter_mut().enumerate() {
        if !a.alive || i % STRIPE as usize != stripe {
            continue;
        }
        let air = crate::thermal::lapse_c(valley, base, a.pos.z);
        let heat = if crate::underground::below_in(&w.grid, a.pos) {
            if by_fire[i] {
                1.5
            } else {
                1.0
            }
        } else if air > 30.0 {
            2.0
        } else if air > 25.0 {
            1.5
        } else {
            1.0
        };
        if a.species != crate::agents::Species::Person {
            // A grazing animal gets hungry by its size (#422): a grown deer at about six tenths
            // of a waking person's rate, a hare at a twentieth. It eats at the plants
            // (systems/animals.rs `graze_bite`).
            // The beasts whose bodies are not skeletons feed too (#423).
            let feeds =
                crate::size::grazes(a.species) || crate::plan::beast_plan(a.species).is_some();
            if feeds && !a.denned {
                let rate = ANIMAL_BURN * crate::genetics::hunger_scale(a.body_kg(tick));
                a.needs.burn(STRIPE, rate);
            }
            continue;
        }
        let was_starving = a.needs.starving();
        // Thirst (#433): hard work and a walk dry a body as heat does.
        let toil = match a.activity {
            crate::mind::Activity::Working { .. } => 1.25,
            _ if a.is_moving() => 1.1,
            _ => 1.0,
        };
        a.needs.dry(STRIPE, heat * toil, a.activity.is_asleep());
        let was_exhausted = a.needs.exhausted();
        if a.activity.is_asleep() {
            let in_bed = matches!(
                a.activity,
                crate::mind::Activity::Sleeping { bed: Some(_), .. }
            );
            a.needs.sleep(STRIPE, in_bed, a.hunger_scale());
        } else {
            let work = if a.is_moving() { 1.1 } else { 1.0 };
            let comfort = a.needs.comfort;
            // A bigger body gets hungry faster (genetics.rs, P1).
            a.needs
                .decay_awake(STRIPE, a.traits.hunger_rate() * work * a.hunger_scale());
            if let Some(hours) = seat_hours(a, &w.structures) {
                // Replace the awake loss. Starting at zero gives the same gain.
                let elapsed = STRIPE as f32 / crate::time::TICKS_PER_HOUR as f32;
                a.needs.comfort = (comfort + elapsed / hours).min(1.0);
            }
            // Sociable people get lonely faster, solitary people slower (#947: `.max(0.0)`
            // threw away every rate below 1, so only the sociable half of people differed).
            let extra = (a.social_rate() - 1.0) * STRIPE as f32
                / crate::time::TICKS_PER_HOUR as f32
                / crate::mind::needs::SOCIAL_HOURS;
            a.needs.social = (a.needs.social - extra).clamp(0.0, 1.0);
        }
        // Starving means empty with no meal in progress; a last bite on the way down is not
        // news, and neither is the walk to a bite that is in sight (FIXLOG 2026-10-29 #469
        // correction: an exhausted walker woke at 5% beside a chronically picked-over bush and
        // was flagged while crossing to the fruiting one he had chosen).
        let feeding = matches!(
            a.activity,
            crate::mind::Activity::Eating { .. } | crate::mind::Activity::Foraging { .. }
        ) || matches!(
            &a.activity,
            crate::mind::Activity::Going { then, .. }
                if matches!(
                    **then,
                    crate::mind::Activity::Eating { .. } | crate::mind::Activity::Foraging { .. }
                )
        );
        if a.needs.starving() && !was_starving && !feeding {
            if std::env::var("HF_TRACE_STARVE").is_ok() {
                eprintln!(
                    "STARVE {} tick {} hour {} act {} ticks {} known {} idle {}",
                    a.name,
                    tick,
                    (tick % 28800) / 1200,
                    a.activity.name(),
                    a.activity_ticks,
                    a.knowledge.map.len(),
                    a.idle_ticks
                );
            }
            events.push((a.pos, EventKind::Starving { agent: a.id }));
        }
        if a.needs.exhausted() && !was_exhausted {
            events.push((a.pos, EventKind::Exhausted { agent: a.id }));
        }
    }
    for (pos, k) in events {
        let eid = w.events.push(tick, Some(pos), Severity::Major, k.clone());
        if let EventKind::Starving { agent } | EventKind::Exhausted { agent } = k {
            if let Some(a) = w.agents.iter_mut().find(|a| a.id == agent) {
                a.remember(
                    tick,
                    crate::mind::MemKind::Hardship,
                    crate::mind::Subject::Place(pos),
                    -0.8,
                    0.8,
                    Some(eid),
                );
            }
        }
    }
    // Children learn by watching: a little practice in whatever a nearby working adult does.
    let watching: Vec<(usize, crate::mind::Skill)> = w
        .agents
        .iter()
        .enumerate()
        .filter(|(i, a)| a.alive && a.is_child(tick) && *i % STRIPE as usize == stripe)
        .filter_map(|(i, a)| {
            if w.policy.version >= 3 && w.policy.learning {
                return super::learn::watched_skill(w, i).map(|skill| (i, skill));
            }
            w.agents
                .iter()
                .find(|o| {
                    o.alive
                        && o.id != a.id
                        && o.pos.dist(a.pos) <= 3
                        && matches!(
                            o.activity,
                            crate::mind::Activity::Working { .. }
                                | crate::mind::Activity::Foraging { .. }
                        )
                })
                .map(|o| {
                    (
                        i,
                        match &o.activity {
                            crate::mind::Activity::Foraging { .. } => crate::mind::Skill::Foraging,
                            _ => crate::mind::Skill::Construction,
                        },
                    )
                })
        })
        .collect();
    for (i, sk) in watching {
        w.agents[i].practise(sk, 0.01, &mut w.skill_gains);
    }
    // Mood: needs plus the tone of recent memories; recomputed on the stripe.
    for (i, a) in w.agents.iter_mut().enumerate() {
        if !a.alive || i % STRIPE as usize != stripe {
            continue;
        }
        a.mood = mood_terms(a, tick).iter().sum::<f32>().clamp(-1.0, 1.0);
    }
}

/// The five terms a person's mood is the clamped sum of, in order: needs, recent memories, long
/// memories, held thoughts (OST-904), temperament (OST-206). The mood block of `step` sums
/// these, and the alive report reads them, so the two cannot drift.
///
/// thirst and warmth never reached mood, so a person dying of thirst read as content as
/// one who had just eaten.
pub fn mood_terms(a: &crate::agents::Agent, now: u64) -> [f32; 5] {
    // OST-205: centred on "fine" (0.75), and the neediest need bites on its own, so one need at
    // zero is not hidden by the others being full. `N = 0.8(mean - 0.75) - 0.6 max(0, 0.3 - min)/0.3`.
    let ns = [
        a.needs.hunger,
        a.needs.rest,
        a.needs.social,
        a.needs.comfort,
        a.needs.thirst,
        a.needs.warmth,
    ];
    let mean = ns.iter().sum::<f32>() / 6.0;
    let least = ns.iter().cloned().fold(1.0_f32, f32::min);
    let needs = 0.8 * (mean - 0.75) - 0.6 * (0.3 - least).max(0.0) / 0.3;
    // OST-204: a salience-weighted mean of the last ten records, scaled to +-0.3, not a sum that a
    // run of good bites could push to +-2.5. See docs/history/FIXLOG.md.
    let (num, den) = a
        .memories
        .short
        .iter()
        .rev()
        .take(10)
        .fold((0.0_f32, 0.0_f32), |(n, d), r| {
            (n + r.valence * r.salience, d + r.salience)
        });
    let recent = 0.3 * num / den.max(1.0);
    // OST-203: the bounded, fading, habituating term (OST-202), not a plain sum of up to 48
    // memories that pinned mood at the clamp. See docs/history/FIXLOG.md.
    let long = a.memories.mood_term(now);
    let thoughts = a.thoughts.sum(now) * THOUGHTS_IN_MOOD;
    // OST-206: a cheerful or downcast temperament sets where mood rests, +-0.15 at the extremes.
    // It reads the core profile, not `current_dispositions` (which reads mood back), and is 0 for
    // a person with no profile (legacy saves, D67).
    let temperament = a
        .dispositions
        .map_or(0.0, |d| 0.3 * (d.cheerfulness.clamp(0.0, 1.0) - 0.5));
    [needs, recent, long, thoughts, temperament]
}

/// How much of the thought sum reaches mood.
const THOUGHTS_IN_MOOD: f32 = 0.8;

/// `a.mood` with nothing worn off (OST-210): what wearing off takes from the thoughts term is
/// given back. Stress eases by this, so a routine that mood has tired of still lets it recover.
pub fn mood_unworn(a: &crate::agents::Agent, now: u64) -> f32 {
    let worn_off = a.thoughts.sum_unworn(now) - a.thoughts.sum(now);
    (a.mood + THOUGHTS_IN_MOOD * worn_off).clamp(-1.0, 1.0)
}
