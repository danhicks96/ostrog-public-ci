//! One speaker or one listener per request. The caller supplies only that
//! person's observations and an authenticated, dated source. The claim is
//! about someone's experience. It does not establish a medical diagnosis.

pub const TRUST: f32 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub food: u32,
    pub author: u32,
    pub meal: u32,
    pub hunger: u32,
    pub remembered: u64,
    pub occurred: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Taste {
    pub known: u64,
    pub valence: f32,
    pub strength: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Occasion {
    Suggest {
        meal: Taste,
        familiar: f32,
        voice: f32,
    },
    Retell {
        since: u64,
        voice: f32,
        own: Option<Taste>,
    },
    Listen {
        teller: u32,
        since: u64,
        trust: f32,
        own: Option<Taste>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Request {
    pub actor: u32,
    pub now: u64,
    pub source: Source,
    pub occasion: Occasion,
}

#[derive(Clone, Copy, Debug)]
pub enum Test {
    Above(f32),
    AtLeast(f32),
    Below(f32),
}

#[derive(Clone, Copy, Debug)]
pub struct Fact {
    pub value: f32,
    pub known: u64,
    pub test: Test,
}

#[derive(Clone, Copy, Debug)]
pub struct Criterion {
    pub fact: Fact,
    pub also: Option<Fact>,
    /// A missing weight denotes a requirement.
    pub weight: Option<i32>,
}

impl Request {
    /// One policy shared by every implementation. Trust is enough to accept
    /// advice in the absence of strong first-hand evidence to the contrary.
    /// The same counterevidence can make a holder refrain from repeating it.
    pub fn criteria(self) -> Vec<Criterion> {
        use Test::*;
        let current = |value, test, weight| Criterion {
            fact: Fact {
                value,
                known: self.now,
                test,
            },
            also: None,
            weight,
        };
        let taste = |t: Taste, test, weight| Criterion {
            fact: Fact {
                value: t.valence,
                known: t.known,
                test,
            },
            also: Some(Fact {
                value: t.strength,
                known: t.known,
                test: Above(0.5),
            }),
            weight,
        };
        let (support, own) = match self.occasion {
            Occasion::Suggest {
                meal,
                familiar,
                voice,
            } => {
                return vec![
                    taste(meal, Below(-0.5), None),
                    current(familiar, Above(1.5), None),
                    current(voice, Above(0.0), Some(1)),
                ]
            }
            Occasion::Retell { voice, own, .. } => (current(voice, Above(0.0), Some(1)), own),
            Occasion::Listen { trust, own, .. } => (current(trust, AtLeast(TRUST), Some(1)), own),
        };
        let mut rules = vec![support];
        if let Some(t) = own {
            rules.push(taste(t, Above(0.5), Some(-2)));
        }
        rules
    }
}

/// Standalone evaluation. An invalid question never counts as a refusal.
#[cfg(any(feature = "standalone", test))]
pub fn resolve(q: Request) -> Option<bool> {
    let s = q.source;
    let ready = s.remembered.max(s.occurred);
    if s.meal >= s.hunger || ready > q.now {
        return None;
    }
    let entitled = match q.occasion {
        Occasion::Suggest { meal, .. } => q.actor == s.author && meal.known >= s.remembered,
        Occasion::Retell { since, .. } => (ready..=q.now).contains(&since),
        Occasion::Listen { teller, since, .. } => {
            q.actor != teller && (ready..=q.now).contains(&since)
        }
    };
    if !entitled {
        return None;
    }
    let check = |f: Fact| {
        (f.known <= q.now && f.value.is_finite()).then_some(match f.test {
            Test::Above(v) => f.value > v,
            Test::AtLeast(v) => f.value >= v,
            Test::Below(v) => f.value < v,
        })
    };
    let mut required = true;
    let mut total = 0;
    for rule in q.criteria() {
        let first = check(rule.fact)?;
        let second = rule.also.map(check).unwrap_or(Some(true))?;
        let passed = first && second;
        if let Some(n) = rule.weight {
            if passed {
                total += n;
            }
        } else {
            required &= passed;
        }
    }
    Some(required && total > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dated_response_is_personal_and_can_disagree() {
        let source = Source {
            food: 4,
            author: 0,
            meal: 9,
            hunger: 10,
            remembered: 8,
            occurred: 10,
        };
        let question = |teller, since, trust, own| Request {
            actor: 1,
            now: 11,
            source,
            occasion: Occasion::Listen {
                teller,
                since,
                trust,
                own,
            },
        };
        let meal = Taste {
            known: 11,
            strength: 0.7,
            valence: 0.8,
        };
        assert_eq!(resolve(question(0, 10, TRUST, None)), Some(true));
        assert_eq!(resolve(question(0, 10, TRUST, Some(meal))), Some(false));
        assert_eq!(resolve(question(0, 10, TRUST - 0.01, None)), Some(false));
        assert_eq!(resolve(question(0, 10, f32::NAN, None)), None);
        assert_eq!(resolve(question(1, 10, TRUST, None)), None);
        assert_eq!(resolve(question(0, 12, TRUST, None)), None);
        assert_eq!(resolve(question(0, 9, TRUST, None)), None);
        assert_eq!(
            resolve(question(0, 10, TRUST, Some(Taste { known: 12, ..meal }))),
            None
        );
    }
}
