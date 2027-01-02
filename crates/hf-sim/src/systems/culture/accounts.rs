//! A telling to a group has one speaker. It does not start a sequence of
//! private conversations or invite replies from the audience.
use super::{HEARTH_HEARD_KEPT, HEARTH_RETELL};
use crate::agents::Agent;
use crate::ids::{AgentId, EventId};
use crate::mind::beliefs::{self, Account, Hearing, Reception, MAX_SOURCES};
use crate::World;
use hf_preference::account::{Account as Choice, Lesson, Memory, MAX_VIEWS};

use crate::past::Topic;
use std::collections::{BTreeMap, BTreeSet};

fn recent(then: u64, now: u64) -> bool {
    now.checked_sub(then).is_some_and(|age| age < HEARTH_RETELL)
}

/// Count distinct listeners of each subject once for this sitting. No
/// listener's opinions or private response go into the speaker's decision.
pub(super) struct Audience {
    size: usize,
    heard: BTreeMap<(AgentId, Option<Topic>), usize>,
}

impl Audience {
    pub(super) fn new(w: &World, sitting: &[usize]) -> Self {
        let mut heard = BTreeMap::new();
        for &i in sitting {
            let listener = &w.agents[i];
            let unique: BTreeSet<_> = listener
                .hearth_heard
                .iter()
                .filter(|h| h.0 != listener.id && recent(h.2, w.meta.tick))
                .map(|h| (h.0, h.1))
                .collect();
            for key in unique {
                *heard.entry(key).or_default() += 1;
            }
        }
        Self {
            size: sitting.len(),
            heard,
        }
    }

    fn open(&self, speaker: AgentId, topic: Option<Topic>) -> bool {
        let previous = self.heard.get(&(speaker, topic)).copied().unwrap_or(0);
        previous < self.size.saturating_sub(1)
    }
}

pub(super) fn offer(w: &World, t: usize, audience: &Audience) -> Option<Account> {
    let a = &w.agents[t];
    let tick = w.meta.tick;
    let held = &a.beliefs.list;
    if held.len() > MAX_VIEWS {
        return None;
    }
    let open = |key| audience.open(a.id, key);
    let mut lessons = Vec::with_capacity(held.len());
    for b in held {
        if b.sources.is_empty() || b.sources.len() > MAX_SOURCES {
            return None;
        }
        let support = b.supporting_experience().map(|e| Memory {
            event: e.event.0,
            owner: a.id.0,
            known: e.known,
        });
        if support.is_some_and(|m| m.event >= w.events.next_id) {
            return None;
        }
        lessons.push(Lesson {
            topic: b.topic as u32,
            position: b.position(a.id),
            support,
            open: support.is_some() && open(Some(b.topic)),
        });
    }
    // A past is available on arrival only to its recorded owner. A
    // missing or ambiguous link need not silence an independent lesson.
    let past = a
        .past
        .last()
        .filter(|e| e.0 < w.events.next_id && a.came > 0 && a.came <= tick && open(None))
        .filter(|_| crate::opening::recorded_life(w, a).is_some())
        .map(|e| Memory {
            owner: a.id.0,
            event: e.0,
            known: a.came,
        });
    let reply = hf_preference::account::recount(a.id.0, tick, &lessons, past.as_ref()).ok()??;
    match reply {
        Choice::Lesson(row) => {
            let index = lessons
                .iter()
                .position(|l| std::ptr::eq(l, row) && l.open)?;
            let b = &held[index];
            Some(Account::Lesson {
                topic: b.topic,
                stance: b.stance,
                confidence: b.confidence,
                last_input: row.position.last_input?,
                support: b.supporting_experience()?,
            })
        }
        Choice::Recollection(m) if std::ptr::eq(m, past.as_ref()?) => Some(Account::Recollection {
            event: EventId(m.event),
            arrived: m.known,
        }),
        Choice::Recollection(_) => None,
    }
}

pub(super) fn words(account: Account) -> String {
    match account {
        Account::Lesson { topic, stance, .. } => format!(
            "how they came to hold that {}",
            beliefs::phrase(topic, stance)
        ),
        Account::Recollection { .. } => {
            "what they remember of the other side of the portal".to_string()
        }
    }
}

pub(super) fn hear(
    listener: &mut Agent,
    teller: AgentId,
    tick: u64,
    telling: EventId,
    account: Account,
) {
    let key = match account {
        Account::Lesson { topic, .. } => Some(topic),
        Account::Recollection { .. } => None,
    };
    let repeated = listener
        .hearth_heard
        .iter()
        .any(|h| h.0 == teller && h.1 == key && recent(h.2, tick));
    let reception = if repeated {
        Reception::Repeat
    } else if let Account::Lesson { topic, stance, .. } = account {
        let trust = (0.5 + listener.opinion_of(teller)).clamp(0.0, 1.0);
        let position = |a: &Agent| a.beliefs.get(topic).map(|b| (b.stance, b.confidence));
        let before = position(listener);
        listener.beliefs.hear(topic, stance, teller, trust, tick);
        Reception::Considered {
            trust,
            before,
            after: position(listener),
        }
    } else {
        Reception::Recollection
    };
    listener.latest_account = Some(Hearing {
        teller,
        listener: listener.id,
        telling,
        tick,
        account,
        reception,
    });
    let heard = &mut listener.hearth_heard;
    heard.retain(|h| !(h.0 == teller && h.1 == key));
    heard.push((teller, key, tick));
    if heard.len() > HEARTH_HEARD_KEPT {
        heard.remove(0);
    }
}
