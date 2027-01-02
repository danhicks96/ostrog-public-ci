//! One speaker offers a personal account. A listener never supplies a position.
//! The caller verifies the records, attendance and annual hearing window.

pub use crate::expression::{Invalid, Position, MAX_VIEWS, MIN_STRENGTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Memory {
    pub owner: u32,
    pub event: u32,
    /// When this experience became known to the speaker.
    pub known: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lesson {
    pub topic: u32,
    pub position: Position,
    pub support: Option<Memory>,
    /// Someone here is eligible to hear the subject this year.
    pub open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Account<'a> {
    Lesson(&'a Lesson),
    Recollection(&'a Memory),
}

/// The standalone policy uses the ordinary conversation floor. A recorded
/// recollection on its own cannot authorize teaching a position.
#[cfg(any(feature = "standalone", test))]
pub fn recount<'a>(
    speaker: u32,
    now: u64,
    lessons: &'a [Lesson],
    past: Option<&'a Memory>,
) -> Result<Option<Account<'a>>, Invalid> {
    if lessons.len() > MAX_VIEWS || past.is_some_and(|m| m.owner != speaker || m.known > now) {
        return Err(Invalid);
    }
    for l in lessons {
        let p = l.position;
        if l.support.is_some_and(|m| {
            m.owner != speaker
                || m.known < p.held_since
                || p.last_input.is_none_or(|at| m.known > at)
        }) {
            return Err(Invalid);
        }
    }
    let chosen = crate::expression::strongest(speaker, now, lessons, |l| {
        (l.topic, l.position, l.open && l.support.is_some())
    })?;
    Ok(chosen
        .map(Account::Lesson)
        .or_else(|| past.map(Account::Recollection)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_personal_account_requires_support_and_a_hearing() {
        let memory = Memory {
            owner: 1,
            event: 0,
            known: 3,
        };
        let mut rows = [Lesson {
            topic: 3,
            position: Position {
                holder: 1,
                held_since: 1,
                last_input: Some(4),
                stance: -0.4,
                confidence: 0.5,
            },
            support: Some(memory),
            open: true,
        }; 2];
        rows[1].topic = 9;
        rows[1].position.stance = 0.4;
        assert_eq!(
            recount(1, 4, &rows, Some(&memory)),
            Ok(Some(Account::Lesson(&rows[1])))
        );
        rows[1].open = false;
        assert_eq!(
            recount(1, 4, &rows, None),
            Ok(Some(Account::Lesson(&rows[0])))
        );
        rows[0].support = None;
        assert_eq!(recount(1, 4, &rows, None), Ok(None));
        assert_eq!(
            recount(1, 4, &rows, Some(&memory)),
            Ok(Some(Account::Recollection(&memory)))
        );
        rows[1].position.last_input = Some(2);
        assert_eq!(recount(1, 4, &rows, Some(&memory)), Err(Invalid));
        assert_eq!(
            recount(1, 4, &[], Some(&Memory { owner: 2, ..memory })),
            Err(Invalid)
        );
        assert_eq!(recount(1, 4, &[rows[0]; MAX_VIEWS + 1], None), Err(Invalid));
    }
}
