//! Choosing one held view to express to a particular person. The caller
//! still owns the contact and the listener's response.

pub use crate::advocacy::Position;

/// Talk includes either sign at this strength, including equality.
pub const MIN_STRENGTH: f32 = 0.2;
pub const MAX_VIEWS: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Stable within this exchange. A tie keeps the later canonical topic.
    pub topic: u32,
    pub position: Position,
    /// A holder cannot offer the listener's own claim back as corroboration.
    /// Absence here makes no assertion about the complete history of an idea.
    pub borrowed_from: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Invalid;

/// The standalone policy uses the magnitude of the held stance times
/// confidence. The signed contents are returned by reference, never copied
/// from another person's state. One invalid view rejects the request.
#[cfg(any(feature = "standalone", test))]
pub fn speak(
    actor: u32,
    listener: u32,
    now: u64,
    views: &[View],
) -> Result<Option<&View>, Invalid> {
    if actor == listener || views.len() > MAX_VIEWS {
        return Err(Invalid);
    }
    for (index, view) in views.iter().enumerate() {
        if !view.position.valid_for(actor, now)
            || views[..index].iter().any(|other| other.topic == view.topic)
        {
            return Err(Invalid);
        }
    }
    let strength = |v: &View| v.position.stance.abs() * v.position.confidence;
    Ok(views
        .iter()
        .filter(|v| v.borrowed_from != Some(listener) && strength(v) >= MIN_STRENGTH)
        .max_by(|a, b| {
            strength(a)
                .total_cmp(&strength(b))
                .then(a.topic.cmp(&b.topic))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(topic: u32, stance: f32) -> View {
        View {
            topic,
            borrowed_from: None,
            position: Position {
                holder: 1,
                held_since: 7,
                last_input: Some(10),
                stance,
                confidence: 0.5,
            },
        }
    }

    #[test]
    fn the_listener_changes_what_can_be_said() {
        let mut rows = [held(8, 0.9), held(2, -0.4)];
        rows[0].borrowed_from = Some(3);
        assert!(std::ptr::eq(
            speak(1, 3, 10, &rows).unwrap().unwrap(),
            &rows[1]
        ));
        assert_eq!(speak(1, 4, 10, &rows), Ok(Some(&rows[0])));
        assert_eq!(speak(1, 3, 10, &rows[..1]), Ok(None));
        rows[1].position.stance = -0.399;
        assert_eq!(speak(1, 3, 10, &rows), Ok(None));
    }

    #[test]
    fn a_bad_row_never_becomes_a_different_statement() {
        let mut other = held(9, 0.1);
        other.position.last_input = Some(11);
        let valid = held(1, 1.);
        assert_eq!(speak(1, 2, 10, &[valid, other]), Err(Invalid));
        assert_eq!(speak(1, 2, 10, &[valid, valid]), Err(Invalid));
        assert_eq!(speak(1, 1, 10, &[valid]), Err(Invalid));
        assert_eq!(speak(3, 2, 10, &[valid]), Err(Invalid));
        assert_eq!(speak(1, 2, 10, &[valid; MAX_VIEWS + 1]), Err(Invalid));
    }
}
