//! Individual preferences from remembered facts. The caller owns the map,
//! contacts, contents, leases and actions. No callback can inspect those here.

#![forbid(unsafe_code)]

pub mod account;
pub mod advice;
pub mod advocacy;
pub mod expression;
pub mod invitation;
pub mod reports;

#[cfg(any(feature = "standalone", test))]
use std::cmp::Reverse;

/// Distance, a remembered matching stack and cooler storage below ground.
pub const STORE_WEIGHTS: [i32; 3] = [-1, 2, 30];

#[derive(Debug, Clone, Copy)]
pub struct Store {
    pub marker: u32,
    pub observer: u32,
    pub seen: u64,
    pub distance: i32,
    pub matching: bool,
    pub cellar: bool,
}

/// The existing haul preference, with larger values preferred. The old cost
/// charged two extra steps for an empty store. Subtracting that same constant
/// from every cost gives the matching-stack bonus used here.
pub fn value(distance: i32, matching: bool, cellar: bool) -> i64 {
    let [travel, stack, cool] = STORE_WEIGHTS.map(i64::from);
    travel * i64::from(distance) + stack * i64::from(matching) + cool * i64::from(cellar)
}

/// The host enumerates unique markers from the person's ordered memory.
/// Return their identities in preference order. Reject an invalid frame as a
/// whole. An empty order means no options were supplied.
#[cfg(any(feature = "standalone", test))]
pub fn order(actor: u32, tick: u64, stores: &[Store]) -> Option<Vec<u32>> {
    if stores.iter().any(|s| s.observer != actor || s.seen > tick)
        || stores.windows(2).any(|p| p[0].marker >= p[1].marker)
    {
        return None;
    }
    let mut ranked: Vec<_> = stores.iter().collect();
    ranked.sort_unstable_by_key(|s| (Reverse(value(s.distance, s.matching, s.cellar)), s.marker));
    Some(ranked.into_iter().map(|s| s.marker).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_keep_the_marker_and_reject_invalid_requests() {
        let a = Store {
            marker: 4,
            observer: 7,
            seen: 1,
            distance: 3,
            matching: false,
            cellar: false,
        };
        let b = Store {
            marker: 9,
            distance: 5,
            matching: true,
            ..a
        };
        let c = Store {
            marker: 21,
            distance: 32,
            cellar: true,
            ..a
        };
        assert_eq!(order(7, 1, &[a, b, c]), Some(vec![21, 4, 9]));
        assert_eq!(order(7, 1, &[a, a]), None);
        assert_eq!(order(7, 1, &[b, a]), None);
        assert_eq!(order(7, 0, &[a]), None);
        assert_eq!(order(6, 1, &[a]), None);
        assert_eq!(order(7, 1, &[]), Some(vec![]));
    }
}
