//! Mourning (OST-215): a loss that stays. Each death of someone close leaves a record on the
//! bereaved; while it is young it weighs on their mood, easing by half every third of its span.

use crate::fmath::Det;
use crate::ids::AgentId;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use serde::{Deserialize, Serialize};

/// How the dead stood to the bereaved; sets how long the loss is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tie {
    /// A partner: forty days.
    Partner,
    /// A parent: twenty days.
    Parent,
    /// Appended (OST-216): a child, forty days. Kept last so the saved order of the others holds.
    Child,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bereavement {
    pub who: AgentId,
    pub tie: Tie,
    /// 0.2..1: how close they were.
    pub bond: f32,
    pub since: u64,
}

/// Weight below which a loss is no longer felt and the record is dropped.
pub const FLOOR: f32 = 0.03;

impl Tie {
    pub fn span_days(self) -> f32 {
        match self {
            Tie::Partner | Tie::Child => 40.0,
            Tie::Parent => 20.0,
        }
    }
}

impl Bereavement {
    /// The (negative) mood weight at `now`: `-0.45 * bond * 0.5^(age / (span / 3))`.
    pub fn weight(&self, now: u64) -> f32 {
        let age = now.saturating_sub(self.since) as f32 / TICKS_PER_DAY as f32;
        let half = self.tie.span_days() / 3.0;
        -0.45 * self.bond * 0.5_f32.d_powf(age / half)
    }
}

/// Whether a person is still too bereaved to take a new partner (OST-216): while a partner's
/// death is younger than `span / 2 * (1.3 - 0.6 * independence)` days (twenty days at the midpoint
/// of independence, about fourteen at the most self-reliant), whatever the bond: grave visits ease the bond, and the bar must not lapse with it.
pub fn forbids_pairing(a: &crate::agents::Agent, now: u64) -> bool {
    let bar = Tie::Partner.span_days() / 2.0 * (1.3 - 0.6 * a.independence());
    a.bereaved.iter().any(|b| {
        b.tie == Tie::Partner && (now.saturating_sub(b.since) as f32) < bar * TICKS_PER_DAY as f32
    })
}

/// The `work_cooldowns` key that holds a mourner back from the same grave until tomorrow.
pub fn visit_key(dead: AgentId) -> u32 {
    0xC000_0000 | (dead.0 & 0x0FFF_FFFF)
}

/// A visit to the grave eases the weight of the loss: the bond falls by 5%, to a floor of 0.3.
pub fn eased_by_visit(list: &mut [Bereavement], dead: AgentId) {
    for b in list.iter_mut().filter(|b| b.who == dead) {
        b.bond = (b.bond * 0.95).max(0.3_f32.min(b.bond));
    }
}

/// The summed weight of every open loss, clamped to -0.8.
pub fn total(list: &[Bereavement], now: u64) -> f32 {
    list.iter().map(|b| b.weight(now)).sum::<f32>().max(-0.8)
}

/// The `work_cooldowns` key that holds a reminder back from the same dead until tomorrow.
fn reminded_key(dead: AgentId) -> u32 {
    0xD000_0000 | (dead.0 & 0x0FFF_FFFF)
}

/// What brings someone back (OST-218): once an hour, for each awake person who holds a
/// bereavement not reminded of that dead within a day, a hit on the dead's grave in sight within
/// six tiles, an item they carry whose recorded story names the dead as its maker or a past
/// owner, or the dead's child within four tiles. A hit sets a `Reminded` thought of
/// `-0.2 * bond` (a faint `+0.05` once the loss is older than its span) and starts the day's
/// cooldown.
pub fn reminders(w: &mut crate::World) {
    use crate::items::ItemPlace;
    let now = w.meta.tick;
    let mut hits: Vec<(usize, AgentId, f32, &str)> = Vec::new();
    for (i, a) in w.agents.iter().enumerate() {
        if !a.alive || a.bereaved.is_empty() || a.activity.is_asleep() {
            continue;
        }
        for b in &a.bereaved {
            if a.work_cooldowns
                .get(&reminded_key(b.who))
                .is_some_and(|u| *u > now)
            {
                continue;
            }
            let grave = w.graves.iter().any(|g| {
                g.dead == b.who
                    && g.pos.z == a.pos.z
                    && g.pos.dist(a.pos) <= 6
                    && crate::mind::perception::can_see(&w.grid, a.pos, g.pos)
            });
            let keepsake = w.items.iter().any(|it| {
                it.place == ItemPlace::Carried(a.id)
                    && it.story.as_ref().is_some_and(|s| {
                        s.maker == Some(b.who) || s.owners.iter().any(|(o, _, _)| *o == b.who)
                    })
            });
            let child = !grave
                && !keepsake
                && w.agents.iter().find(|d| d.id == b.who).is_some_and(|dead| {
                    w.agents.iter().any(|c| {
                        c.alive
                            && dead.children.contains(&c.id)
                            && c.pos.z == a.pos.z
                            && c.pos.dist(a.pos) <= 4
                    })
                });
            if grave || keepsake || child {
                let old =
                    (now.saturating_sub(b.since) as f32) > b.tie.span_days() * TICKS_PER_DAY as f32;
                let weight = if old { 0.05 } else { -0.2 * b.bond };
                hits.push((
                    i,
                    b.who,
                    weight,
                    if grave {
                        "grave"
                    } else if keepsake {
                        "keepsake"
                    } else {
                        "child"
                    },
                ));
                break;
            }
        }
    }
    // The day itself (OST-219): once a year, in the hour of the death, for the first three years.
    for (i, a) in w.agents.iter().enumerate() {
        if !a.alive {
            continue;
        }
        for b in &a.bereaved {
            let age = now.saturating_sub(b.since);
            let year = age / TICKS_PER_YEAR;
            if (1..=3).contains(&year) && age % TICKS_PER_YEAR < TICKS_PER_HOUR {
                let weight = -0.3 * b.bond * 0.5f32.powi(year as i32 - 1);
                hits.push((i, b.who, weight, "the day"));
                break;
            }
        }
    }
    for (i, dead, weight, by) in hits {
        let a = &mut w.agents[i];
        a.thoughts
            .add_shaped(crate::mind::ThoughtKind::Reminded, weight, 0.5, now);
        a.work_cooldowns
            .insert(reminded_key(dead), now + TICKS_PER_DAY);
        let (agent, at) = (a.id, a.pos);
        w.events.push(
            now,
            Some(at),
            crate::events::Severity::Minor,
            crate::events::EventKind::Remembered {
                agent,
                dead,
                by: by.to_string(),
            },
        );
    }
}
