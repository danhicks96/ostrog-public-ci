//! Shared checks for uncertain acts. Keep choices in the goal scorer.
//! Supply the site's existing stream. This module never seeds or forks it.
use crate::{debuglog, ids::AgentId, World};
use rand::{Rng, RngCore};
use serde::Serialize;
use serde_json::json;

pub const SCALE: i32 = 20;

#[derive(Clone, Copy, Serialize)]
pub struct Modifier {
    pub reason: &'static str,
    pub points: i32,
}

#[derive(Clone, Copy)]
pub enum Mode<'a> {
    Points {
        difficulty: i32,
        modifiers: &'a [Modifier],
    },
    /// The old strict comparison, with the original draw precision.
    Float32(f32),
    Float64(f64),
    /// rand's gen_bool, including its no-draw fast path at probability one.
    Bool(f64),
}

#[derive(Debug, PartialEq)]
pub struct Outcome {
    pub passed: bool,
    /// Points for a graded act, probability headroom for a flat check.
    /// Equality passes in points mode and fails for strict legacy comparisons.
    pub margin: f64,
}

// Capture rand 0.8's Bernoulli sample without drawing a second time or
// reimplementing the decision. Retain all 64 bits for the recorder.
struct Tap<'a, R: ?Sized>(&'a mut R, Option<u64>);
impl<R: RngCore + ?Sized> RngCore for Tap<'_, R> {
    fn next_u64(&mut self) -> u64 {
        let raw = self.0.next_u64();
        self.1 = Some(raw);
        raw
    }
    fn next_u32(&mut self) -> u32 {
        self.0.next_u32()
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.0.fill_bytes(dest)
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand::Error> {
        self.0.try_fill_bytes(dest)
    }
}

fn points(roll: i32, difficulty: i32, modifiers: &[Modifier]) -> Outcome {
    let total: i64 = modifiers.iter().map(|m| i64::from(m.points)).sum();
    let margin = i64::from(roll) + total - i64::from(difficulty);
    Outcome {
        passed: margin >= 0,
        margin: margin as f64,
    }
}

pub fn check(
    w: &World,
    site: &'static str,
    actor: Option<AgentId>,
    rng: &mut (impl RngCore + ?Sized),
    mode: Mode<'_>,
) -> Outcome {
    let mut raw = None;
    let mut terms: &[Modifier] = &[];
    let (kind, difficulty, roll, outcome) = match mode {
        Mode::Points {
            difficulty,
            modifiers,
        } => {
            terms = modifiers;
            let n = rng.gen_range(1..=SCALE);
            (
                "points",
                f64::from(difficulty),
                Some(f64::from(n)),
                points(n, difficulty, modifiers),
            )
        }
        Mode::Float32(p) => {
            let x = rng.gen::<f32>();
            (
                "f32",
                f64::from(p),
                Some(f64::from(x)),
                Outcome {
                    passed: x < p,
                    margin: f64::from(p) - f64::from(x),
                },
            )
        }
        Mode::Float64(p) => {
            let x = rng.gen::<f64>();
            (
                "f64",
                p,
                Some(x),
                Outcome {
                    passed: x < p,
                    margin: p - x,
                },
            )
        }
        Mode::Bool(p) => {
            let mut tap = Tap(rng, None);
            let passed = tap.gen_bool(p);
            raw = tap.1;
            let range = 2.0_f64.powi(64);
            let roll = raw.map(|x| x as f64 / range);
            // Subtract before converting to float to keep one-unit near misses.
            let margin = raw.map_or(1.0, |x| {
                ((p * range) as i128 - i128::from(x)) as f64 / range
            });
            ("gen_bool", p, roll, Outcome { passed, margin })
        }
    };
    debuglog::check(w, || {
        json!({
            "t":"check","tick":w.meta.tick,"site":site,"agent":actor.map(|a|a.0),
            "mode":kind,"difficulty":difficulty,"modifiers":terms,"roll":roll,
            "raw_u64":raw,"passed":outcome.passed,"margin":outcome.margin
        })
    });
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_automatic_endpoints_and_ties_pass() {
        let skill = Modifier {
            reason: "skill",
            points: 3,
        };
        let dark = Modifier {
            reason: "dark",
            points: -2,
        };
        assert_eq!(
            points(1, 2, &[skill, dark]),
            Outcome {
                passed: true,
                margin: 0.0
            }
        );
        assert_eq!(
            points(SCALE, SCALE, &[dark]),
            Outcome {
                passed: false,
                margin: -2.0
            }
        );
    }
}
