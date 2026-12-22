//! Judging a quarrel afterwards (#568, mind/conscience.rs): once an hour, each person with a
//! quarrel still to judge looks for the other; if they see them hurt, sick or grieving, they
//! regret it or rationalise it, by their own tendency, and it changes what they think of the
//! other and how readily they help them. Seen only within sight on their own level, so a person
//! never judges by what they could not know.

use crate::events::{EventKind, Severity};
use crate::mind::conscience::{stance_of, Found, Stance, RATIONALISE_OPINION, REGRET_OPINION};
use crate::mind::feelings::FeelingKind;
use crate::time::TICKS_PER_HOUR;
use crate::world_state::World;

/// How near the other must be for a wound, a sickness or grief to be seen.
pub const SEE_RANGE: i32 = 8;

/// What the other is, as one standing near would see it.
fn found(o: &crate::agents::Agent, now: u64) -> Option<Found> {
    if o.body.ill() >= 0.4 {
        Some(Found::Sick)
    } else if o.injured(now) {
        Some(Found::Hurt)
    } else if o.feelings.of(FeelingKind::Grief) >= 0.5 {
        Some(Found::Grieving)
    } else {
        None
    }
}

/// When what was found began, against the quarrel (#1715).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Began {
    /// Already so at the quarrel (or it cannot be dated: grief, and a hurt with no wound or
    /// sickness to date).
    Before,
    /// At or after it: the quarrel did not find the other so.
    After,
    /// A wound struck by the one judging, at or after the quarrel.
    ByThem,
}

/// When `found` began in `o`, from the wound or the sickness that shows it: a wound or a sickness
/// that was there before the quarrel at `quarrel` is old harm; one that began at or after it is
/// new, and one the judging person (`me`) struck is their own. Grief keeps no start, so it is
/// read as it always was.
fn began(o: &crate::agents::Agent, found: Found, me: crate::ids::AgentId, quarrel: u64) -> Began {
    match found {
        Found::Sick => match o.body.illness {
            Some(i) if i.since >= quarrel => Began::After,
            _ => Began::Before,
        },
        Found::Hurt => {
            // What shows, as `Body::hurt` takes it: wounds, and a sickness already from 0.3,
            // below the 0.4 that reads as sick (#1867).
            let shows = |w: &&crate::body::Wound| w.severity >= 0.2;
            let wounds = &o.body.wounds;
            let ill_since = o
                .body
                .illness
                .filter(|i| i.severity >= 0.3)
                .map(|i| i.since);
            if wounds.iter().filter(shows).any(|w| w.since < quarrel)
                || ill_since.is_some_and(|s| s < quarrel)
            {
                Began::Before
            } else if wounds.iter().filter(shows).any(|w| w.by == Some(me)) {
                Began::ByThem
            } else if wounds.iter().filter(shows).any(|w| w.since >= quarrel) || ill_since.is_some()
            {
                Began::After
            } else {
                Began::Before
            }
        }
        Found::Grieving => Began::Before,
    }
}

pub fn step(w: &mut World) {
    let now = w.meta.tick;
    if !now.is_multiple_of(TICKS_PER_HOUR) {
        return;
    }
    for i in 0..w.agents.len() {
        if !w.agents[i].alive || w.agents[i].conscience.judgements.is_empty() {
            continue;
        }
        w.agents[i].conscience.lapse(now);
        let pending: Vec<_> = w.agents[i]
            .conscience
            .pending()
            .map(|j| (j.other, j.at))
            .collect();
        for (other, quarrel) in pending {
            let me = w.agents[i].pos;
            let Some(j) = w.agents.iter().position(|o| o.id == other) else {
                continue;
            };
            let o = &w.agents[j];
            if !o.alive
                || o.pos.z != me.z
                || o.pos.dist(me) > SEE_RANGE
                || !crate::mind::perception::line_of_sight(&w.grid, me, o.pos)
            {
                continue;
            }
            let Some(found) = found(o, now) else {
                continue;
            };
            let when = match began(o, found, w.agents[i].id, quarrel) {
                Began::Before => None,
                Began::After => Some("after the quarrel"),
                Began::ByThem => Some("by their own blow"),
            };
            let name = o.name.clone();
            let a = &mut w.agents[i];
            let stance = stance_of(a);
            let opinion = match stance {
                Stance::Regret => REGRET_OPINION,
                Stance::Rationalise => RATIONALISE_OPINION,
            };
            a.relate(other, opinion, 0.0, now);
            a.conscience.judge(other, stance, found, opinion, now);
            let (id, pos) = (a.id, a.pos);
            let (what, because) = match stance {
                Stance::Regret => (
                    format!("regretted quarrelling with {name}"),
                    format!(
                        "{name} was {} {}",
                        found.words(),
                        when.unwrap_or("all along")
                    ),
                ),
                Stance::Rationalise => (
                    format!("told themselves {name} had it coming"),
                    format!(
                        "{name} was {}{}, but they would not own the quarrel",
                        found.words(),
                        when.map(|t| format!(" {t}")).unwrap_or_default()
                    ),
                ),
            };
            w.events.push(
                now,
                Some(pos),
                Severity::Minor,
                EventKind::Chose {
                    agent: id,
                    what,
                    because,
                },
            );
        }
    }
}
