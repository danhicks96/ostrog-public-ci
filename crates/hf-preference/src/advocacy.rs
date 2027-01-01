//! A person's own grounds for proposing a brewing project. The caller
//! supplies the held positions. A response never posts work or moves stock.

/// Strict lower bound for a public proposal, in signed belief strength.
pub const MIN_SUPPORT: f32 = 0.15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Drink,
    Merriment,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub holder: u32,
    pub held_since: u64,
    pub last_input: Option<u64>,
    pub stance: f32,
    pub confidence: f32,
}

#[cfg(any(feature = "standalone", test))]
impl Position {
    pub(crate) fn valid_for(self, actor: u32, now: u64) -> bool {
        self.holder == actor
            && self.held_since <= now
            && self
                .last_input
                .is_none_or(|at| self.held_since <= at && at <= now)
            && (-1.0..=1.0).contains(&self.stance)
            && (0.0..=1.0).contains(&self.confidence)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reasons {
    pub drink: Option<Position>,
    pub merriment: Option<Position>,
}

/// The strength establishes priority for one available project slot.
/// The reason identifies the same position that established that strength.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Offer {
    pub reason: Reason,
    pub strength: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Invalid;

/// Use the existing stronger-lean rule for a standalone build. Equal
/// positive strengths keep Drink. No supporting position means silence.
#[cfg(any(feature = "standalone", test))]
pub fn volunteer(actor: u32, now: u64, reasons: Reasons) -> Result<Option<Offer>, Invalid> {
    let mut best = None;
    for (reason, position) in [
        (Reason::Drink, reasons.drink),
        (Reason::Merriment, reasons.merriment),
    ] {
        let Some(p) = position else { continue };
        if !p.valid_for(actor, now) {
            return Err(Invalid);
        }
        let strength = p.stance * p.confidence;
        if strength > best.map_or(MIN_SUPPORT, |x: Offer| x.strength) {
            best = Some(Offer { reason, strength });
        }
    }
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_offer_keeps_the_supporting_position() {
        let p = Position {
            holder: 8,
            held_since: 4,
            last_input: Some(7),
            stance: 0.5,
            confidence: 0.5,
        };
        let a = Reasons {
            drink: Some(p),
            merriment: Some(p),
        };
        assert_eq!(
            volunteer(8, 7, a),
            Ok(Some(Offer {
                reason: Reason::Drink,
                strength: 0.25
            }))
        );
        let b = Reasons {
            drink: Some(Position { stance: -1., ..p }),
            ..a
        };
        assert_eq!(
            volunteer(8, 7, b),
            Ok(Some(Offer {
                reason: Reason::Merriment,
                strength: 0.25
            }))
        );
        assert_eq!(volunteer(7, 7, b), Err(Invalid));
        assert_eq!(volunteer(8, 6, b), Err(Invalid));
        assert_eq!(volunteer(8, 7, Reasons::default()), Ok(None));
    }
}
