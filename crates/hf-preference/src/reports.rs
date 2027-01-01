//! A conversation has two participants, each with a different view.
//! These records have no access to a map, an entity list, or the other mind.
//! The caller authenticates contact and the particular remembered version
//! before delivering any offered tip, then commits only a retained answer.

#[cfg(any(feature = "standalone", test))]
use std::cmp::Reverse;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Subject {
    Food([i32; 3]),
    Water([i32; 3]),
    Marker(u32),
    Person(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relay {
    pub origin: u32,
    pub via: u32,
    pub via_since: u64,
    pub heard: u64,
    pub hops: u16,
}

/// None in `relay` is an actual observation. A note whose acquisition
/// cannot be established is never offered.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tip {
    pub speaker: u32,
    pub subject: Subject,
    pub at: [i32; 3],
    pub tag: u16,
    pub seen: u64,
    pub confidence: f32,
    pub relay: Option<Relay>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prior {
    pub owner: u32,
    pub subject: Subject,
    pub at: [i32; 3],
    pub tag: u16,
    pub seen: u64,
    pub witness: Option<u32>,
    pub supporting: Option<u32>,
}

/// The listener's evidence on receipt, including whether they asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hearing {
    pub listener: u32,
    pub requested: bool,
    pub trust: f32,
    pub unsafe_for_me: bool,
    pub contradicted: bool,
    pub prior: Option<Prior>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reply {
    Decline,
    Warn,
    Confirm(Relay),
    Retain(Relay, f32),
}

impl Tip {
    // A correct observation may have exhausted its relay depth. This is
    // different from a fabricated or out-of-order sighting.
    fn source(&self, now: u64) -> Option<(u32, u64, u16)> {
        if self.seen > now || !(0.0..=1.0).contains(&self.confidence) {
            return None;
        }
        match self.relay {
            None => Some((self.speaker, self.seen, 0)),
            Some(r)
                if self.seen <= r.via_since
                    && r.via_since <= r.heard
                    && r.heard <= now
                    && r.origin != self.speaker
                    && r.via != self.speaker
                    && r.hops > 0
                    && (r.hops == 1) == (r.origin == r.via)
                    && (r.hops != 1 || r.via_since == self.seen) =>
            {
                Some((r.origin, r.heard, r.hops))
            }
            Some(_) => None,
        }
    }

    /// Build the exact receipt the host can authenticate at handover. No
    /// decision, belief update or implied consent follows from this alone.
    pub fn receipt(&self, now: u64) -> Option<Relay> {
        let (origin, via_since, previous) = self.source(now)?;
        Some(Relay {
            origin,
            via: self.speaker,
            via_since,
            heard: now,
            hops: previous.checked_add(1)?,
        })
    }
}

/// A speaker offers the freshest eligible observation. Keep the first
/// subject in memory order on ties. Only the addressed person's identity
/// and the speaker's retained sources are available here.
#[cfg(any(feature = "standalone", test))]
pub fn offer_to(speaker: u32, recipient: u32, now: u64, tips: &[Tip]) -> Option<usize> {
    if speaker == recipient
        || tips.len() > 512
        || tips.windows(2).any(|w| w[0].subject >= w[1].subject)
        || tips
            .iter()
            .any(|t| t.speaker != speaker || t.source(now).is_none())
    {
        return None;
    }
    tips.iter()
        .enumerate()
        .filter(|(_, t)| {
            t.confidence > 0.
                && t.relay.is_none_or(|r| {
                    r.hops < u16::MAX && r.origin != recipient && r.via != recipient
                })
        })
        .min_by_key(|(_, t)| Reverse(t.seen))
        .map(|(i, _)| i)
}

/// Standalone hearing at the end of a face-to-face conversation.
#[cfg(any(feature = "standalone", test))]
pub fn hear(now: u64, tip: Tip, listener: Hearing) -> Option<Reply> {
    let r = tip.receipt(now)?;
    if listener.listener == tip.speaker
        || !(0.0..=1.0).contains(&listener.trust)
        || listener.prior.is_some_and(|p| {
            p.owner != listener.listener
                || p.subject != tip.subject
                || p.seen > now
                || (p.supporting.is_some() && (p.witness.is_none() || p.supporting == p.witness))
        })
    {
        return None;
    }
    let weight = listener.trust.min(tip.confidence);
    if weight == 0.
        || listener.listener == r.origin
        || tip.relay.is_some_and(|b| b.via == listener.listener)
    {
        return Some(Reply::Decline);
    }
    if listener.unsafe_for_me {
        return Some(if listener.requested {
            Reply::Warn
        } else {
            Reply::Decline
        });
    }
    if listener.contradicted {
        return Some(Reply::Decline);
    }
    if let Some(prior) = listener.prior.filter(|p| p.seen >= tip.seen) {
        let agrees = prior.seen == tip.seen && prior.at == tip.at && prior.tag == tip.tag;
        return Some(
            if agrees
                && prior.witness.is_some_and(|id| id != r.origin)
                && prior.supporting.is_none()
            {
                Reply::Confirm(r)
            } else {
                Reply::Decline
            },
        );
    }
    Some(Reply::Retain(r, weight))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturated_is_ineligible_but_a_valid_alternative_stands() {
        let last = Tip {
            speaker: 9,
            subject: Subject::Water([1, 0, 0]),
            at: [1, 0, 0],
            seen: 20,
            tag: 7,
            confidence: 0.7,
            relay: Some(Relay {
                origin: 1,
                via: 2,
                via_since: 21,
                heard: 22,
                hops: u16::MAX,
            }),
        };
        let other = Tip {
            subject: Subject::Water([2, 0, 0]),
            at: [2, 0, 0],
            seen: 8,
            relay: None,
            ..last
        };
        assert_eq!(offer_to(9, 3, 23, &[last]), None);
        assert!(last.receipt(23).is_none());
        assert_eq!(offer_to(9, 3, 23, &[other]), Some(0));
        let future = Tip { seen: 24, ..last };
        assert_eq!(offer_to(9, 3, 23, &[future, other]), None);
        assert_eq!(offer_to(9, 3, 23, &[last, other]), Some(1));
        let from_source = Tip {
            relay: last.relay.map(|r| Relay { hops: 2, ..r }),
            ..last
        };
        for person in [1, 2] {
            assert_eq!(offer_to(9, person, 23, &[from_source, other]), Some(1));
            assert_eq!(offer_to(9, person, 23, &[from_source]), None);
        }
        assert_eq!(offer_to(9, 3, 23, &[from_source, other]), Some(0));
        assert_eq!(offer_to(9, 9, 23, &[from_source, other]), None);
    }
}
