//! Lasting fears of a kind of thing (OST-347, #525): the ice, deep water, the dark, fire, beasts,
//! strangers, heights, one place or one person. Unlike the Fear feeling (feelings.rs), which is
//! gone in a day, a fear is held until it is overcome. Each comes from a recorded event, kept as
//! `cause`. Sources live with the system that reads them (`crate::fears` for the ice, OST-350).

use serde::{Deserialize, Serialize};

use crate::ids::{AgentId, EventId, TilePos};

/// The most fears one person holds at once.
pub const MAX_FEARS: usize = 4;

/// What a fear is of. Variants are appended only: saves store them by position.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FearOf {
    Ice,
    DeepWater,
    Dark,
    Fire,
    Beasts,
    Strangers,
    Heights,
    /// One place, for what outlasts the ten-day aversion of `Memories::aversion`.
    Place(TilePos),
    /// One person.
    Person(AgentId),
}

impl FearOf {
    /// What is feared, as a line says it ("came to fear the ice"); `None` for a place or a
    /// person, which a line names from the world.
    pub fn noun(self) -> Option<&'static str> {
        Some(match self {
            FearOf::Ice => "the ice",
            FearOf::DeepWater => "deep water",
            FearOf::Dark => "the dark",
            FearOf::Fire => "fire",
            FearOf::Beasts => "beasts",
            FearOf::Strangers => "strangers",
            FearOf::Heights => "heights",
            FearOf::Place(_) | FearOf::Person(_) => return None,
        })
    }
}

/// One fear held.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fear {
    pub of: FearOf,
    /// 0..1.
    pub strength: f32,
    /// The tick of the latest harm of this kind (a renewal moves it without changing strength).
    pub since: u64,
    /// That event.
    pub cause: EventId,
    /// Times faced without harm since then (the overcoming slice counts these).
    pub faced: u8,
    /// Appended (OST-352): who passed it on, a trusted teller or a parent a child took it from;
    /// `None` when it was lived or seen. Its `cause` is then the harm the passer feared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<AgentId>,
}

/// How a call to `Fears::form` left a fear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formed {
    /// Not held before; it is now.
    New,
    /// Held, and now stronger.
    Stronger,
    /// Held as strongly already: the strength stands, but the new harm becomes its `cause` and
    /// `since` and its count of times faced starts again (OST-347: new harm resets `faced`).
    Renewed,
    /// Not held, and too weak to displace one of `MAX_FEARS` held.
    Unchanged,
}

/// A person's fears, at most `MAX_FEARS`, in the order they came. Empty in an old save.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Fears(Vec<Fear>);

impl Fears {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Fear> {
        self.0.iter()
    }

    pub fn get(&self, of: FearOf) -> Option<&Fear> {
        self.0.iter().find(|f| f.of == of)
    }

    /// How strongly `of` is feared, 0 when it is not.
    pub fn strength(&self, of: FearOf) -> f32 {
        self.get(of).map_or(0.0, |f| f.strength)
    }

    /// A fear of `of` at `strength` (clamped to 0..1) from the event `cause` at `tick`. One
    /// already held is raised to it, never lowered, and either way the new harm becomes its
    /// `cause` and `since` and its count of times faced starts again;
    /// one not held is added, and when `MAX_FEARS` are held it takes the place of the weakest
    /// if it is stronger (the earlier on a tie).
    pub fn form(&mut self, of: FearOf, strength: f32, tick: u64, cause: EventId) -> Formed {
        let strength = strength.clamp(0.0, 1.0);
        if strength <= 0.0 {
            return Formed::Unchanged;
        }
        let new = Fear {
            of,
            strength,
            since: tick,
            cause,
            faced: 0,
            from: None,
        };
        if let Some(f) = self.0.iter_mut().find(|f| f.of == of) {
            if strength <= f.strength {
                f.since = tick;
                f.cause = cause;
                f.faced = 0;
                f.from = None;
                return Formed::Renewed;
            }
            *f = new;
            return Formed::Stronger;
        }
        if self.0.len() < MAX_FEARS {
            self.0.push(new);
            return Formed::New;
        }
        let weakest = (0..self.0.len())
            .min_by(|&a, &b| self.0[a].strength.total_cmp(&self.0[b].strength))
            .expect("full");
        if self.0[weakest].strength >= strength {
            return Formed::Unchanged;
        }
        self.0.remove(weakest);
        self.0.push(new);
        Formed::New
    }

    /// OST-352: a fear of `of` at `strength` passed on by `from` (told, or taken up by a child),
    /// pointing at the passer's `cause`. Unlike `form` it never renews: one held as strongly
    /// already is left as it is (`Unchanged`), since hearing of a harm is not a new harm.
    pub fn pass(
        &mut self,
        of: FearOf,
        strength: f32,
        tick: u64,
        cause: EventId,
        from: AgentId,
    ) -> Formed {
        if strength <= self.strength(of) {
            return Formed::Unchanged;
        }
        let r = self.form(of, strength, tick, cause);
        if matches!(r, Formed::New | Formed::Stronger) {
            if let Some(f) = self.0.iter_mut().find(|f| f.of == of) {
                f.from = Some(from);
            }
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fear_is_raised_never_lowered_and_four_are_kept() {
        let mut f = Fears::default();
        assert_eq!(f.form(FearOf::Ice, 0.3, 1, EventId(1)), Formed::New);
        // A weaker new harm keeps the strength but restarts the count of times faced.
        f.0[0].faced = 3;
        assert_eq!(f.form(FearOf::Ice, 0.2, 2, EventId(2)), Formed::Renewed);
        let ice = f.get(FearOf::Ice).unwrap();
        assert_eq!(
            (ice.strength, ice.since, ice.cause, ice.faced),
            (0.3, 2, EventId(2), 0)
        );
        f.0[0].faced = 2;
        assert_eq!(f.form(FearOf::Ice, 1.4, 3, EventId(3)), Formed::Stronger);
        let ice = f.get(FearOf::Ice).unwrap();
        assert_eq!(
            (ice.strength, ice.since, ice.cause, ice.faced),
            (1.0, 3, EventId(3), 0)
        );
        for (k, of) in [FearOf::Dark, FearOf::Fire, FearOf::Heights]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                f.form(of, 0.4 + k as f32 / 10.0, 4, EventId(4)),
                Formed::New
            );
        }
        assert_eq!(
            f.form(FearOf::Beasts, 0.4, 5, EventId(5)),
            Formed::Unchanged
        );
        assert_eq!(f.form(FearOf::Beasts, 0.45, 5, EventId(5)), Formed::New);
        assert_eq!(f.strength(FearOf::Dark), 0.0, "the weakest gave way");
        assert_eq!(f.iter().count(), MAX_FEARS);
    }
}
