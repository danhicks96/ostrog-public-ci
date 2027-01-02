//! One adult's choice among possible partners at an encounter. The host
//! holds the encounter open and independently asks the other people there.

pub const MAX_CONTACTS: usize = 512;
pub const AFFECTION: f32 = 0.15;
pub const FAMILIARITY: f32 = 0.2;
pub const OUTLOOK: f32 = -0.2;
pub const EXILE_DAYS: u64 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    pub actor: u32,
    pub partnered: bool,
    pub promised: bool,
    pub grieving: bool,
    pub exile: Option<u64>,
}

/// A present person and the actor's own relationship with them. Unknown
/// direct contact stays unknown, even if an opinion has been updated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Acquaintance {
    pub actor: u32,
    pub other: u32,
    pub met: Option<u64>,
    pub updated: Option<u64>,
    pub opinion: f32,
    pub familiarity: f32,
    pub outlook: Option<f32>,
    pub cooling: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Answer<'a> {
    Nobody,
    Later,
    Decline,
    Invite(&'a Acquaintance),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invalid;

/// An answer borrows the selected input. Nobody and an invalid request
/// cannot be turned into a match by the caller.
#[cfg(any(feature = "standalone", test))]
pub fn invite(
    actor: u32,
    tick: u64,
    ticks_per_day: u64,
    own: Standing,
    contacts: &[Acquaintance],
) -> Result<Answer<'_>, Invalid> {
    let delay = EXILE_DAYS.checked_mul(ticks_per_day).ok_or(Invalid)?;
    if delay == 0
        || own.actor != actor
        || own.exile.is_some_and(|t| t > tick)
        || contacts.len() > MAX_CONTACTS
    {
        return Err(Invalid);
    }
    let mut seen = std::collections::BTreeSet::new();
    for c in contacts {
        if actor != c.actor
            || c.other == actor
            || !seen.insert(c.other)
            || c.met.is_some_and(|when| when > tick)
            || c.updated.is_some_and(|when| when > tick)
            || !(-1.0..=1.0).contains(&c.opinion)
            || !(0.0..=1.0).contains(&c.familiarity)
            || c.outlook.is_some_and(|x| !(-1.0..=1.0).contains(&x))
        {
            return Err(Invalid);
        }
    }
    if contacts.is_empty() {
        return Ok(Answer::Nobody);
    }
    if own.partnered || own.promised || own.grieving || own.exile.is_some_and(|t| tick - t < delay)
    {
        return Ok(Answer::Later);
    }
    Ok(contacts
        .iter()
        .filter(|c| {
            c.met.is_some()
                && !c.cooling
                && c.opinion > AFFECTION
                && c.familiarity > FAMILIARITY
                && c.outlook.is_none_or(|x| x > OUTLOOK)
        })
        .max_by(|a, b| {
            a.opinion
                .total_cmp(&b.opinion)
                .then_with(|| b.other.cmp(&a.other))
        })
        .map_or(Answer::Decline, Answer::Invite))
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Standing = Standing {
        actor: 1,
        partnered: false,
        promised: false,
        grieving: false,
        exile: None,
    };
    const B: Acquaintance = Acquaintance {
        actor: 1,
        other: 2,
        met: Some(5),
        updated: None,
        opinion: 0.7,
        familiarity: 0.8,
        outlook: None,
        cooling: false,
    };

    #[test]
    fn choice_belongs_to_the_actor_and_this_encounter() {
        let c = Acquaintance { other: 3, ..B };
        let both = [c, B];
        assert!(matches!(invite(1,20,1,A,&both),Ok(Answer::Invite(x)) if std::ptr::eq(x,&both[1])));
        assert_eq!(invite(1, 20, 1, A, &[]), Ok(Answer::Nobody));
        for bad in [
            Acquaintance { actor: 2, ..c },
            Acquaintance { other: 1, ..c },
            B,
            Acquaintance {
                opinion: f32::NAN,
                ..c
            },
            Acquaintance {
                updated: Some(21),
                ..c
            },
            Acquaintance { met: Some(21), ..c },
            Acquaintance {
                familiarity: 1.1,
                ..c
            },
        ] {
            assert_eq!(invite(1, 20, 1, A, &[B, bad]), Err(Invalid));
        }
        assert_eq!(invite(1, 20, 0, A, &[B]), Err(Invalid));
        assert_eq!(invite(1, 20, u64::MAX, A, &[B]), Err(Invalid));
        assert_eq!(
            invite(1, 20, 1, Standing { actor: 2, ..A }, &[B]),
            Err(Invalid)
        );
        assert_eq!(
            invite(
                1,
                20,
                1,
                Standing {
                    exile: Some(21),
                    ..A
                },
                &[B]
            ),
            Err(Invalid)
        );
        assert_eq!(invite(1, 20, 1, A, &[B; MAX_CONTACTS + 1]), Err(Invalid));
    }

    #[test]
    fn personal_stops_do_not_mean_someone_else_declined() {
        for own in [
            Standing {
                partnered: true,
                ..A
            },
            Standing {
                promised: true,
                ..A
            },
            Standing {
                grieving: true,
                ..A
            },
            Standing {
                exile: Some(1),
                ..A
            },
        ] {
            assert_eq!(invite(1, 20, 1, own, &[B]), Ok(Answer::Later));
        }
        for decline in [
            Acquaintance { met: None, ..B },
            Acquaintance {
                opinion: AFFECTION,
                ..B
            },
            Acquaintance {
                familiarity: FAMILIARITY,
                ..B
            },
            Acquaintance {
                outlook: Some(OUTLOOK),
                ..B
            },
            Acquaintance { cooling: true, ..B },
        ] {
            assert_eq!(invite(1, 20, 1, A, &[decline]), Ok(Answer::Decline));
        }
        assert!(matches!(
            invite(
                1,
                20,
                1,
                Standing {
                    exile: Some(0),
                    ..A
                },
                &[B]
            ),
            Ok(Answer::Invite(_))
        ));
    }
}
