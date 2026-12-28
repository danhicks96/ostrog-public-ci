//! Who lives at a far camp that holds somebody (W1373-J). A place away from the home territory is
//! only a head count; when it holds a captive it gets a few named members, made from the place's
//! own seed so the same place always yields the same people, never more than its head count
//! allows. A record only: nothing here moves behaviour yet; a trade envoy or a besieging band can
//! read it when it needs a person on that side.

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::rng::{purpose, stream};
use crate::world_state::World;

/// What a member of a camp most wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Want {
    Food,
    Hands,
    Peace,
    Standing,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    /// Whole years old.
    pub age: u8,
    pub female: bool,
    /// Which earlier member of the same camp is their parent, if one is old enough.
    pub parent: Option<u8>,
    /// 0 (cautious) to 1 (bold).
    pub temper: f32,
    pub want: Want,
    /// Who they married from among those carried off to them (W1373-K). Not written while none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spouse: Option<crate::ids::AgentId>,
}

// scaffold: forces how many members a far camp is given: at most twelve however large it is, because the true answer is places with people of their own.
pub const MOST: usize = 12;

/// Give site `si` its members if it has none, whoever asks first (a camp holding a captive, a
/// trade envoy at its door, a band's leader to be known): the same seed gives the same people.
/// Returns how many it has.
pub fn ensure(w: &mut World, si: usize) -> usize {
    let seed = w.meta.seed;
    let s = &w.overworld.sites[si];
    if !s.members.is_empty() || s.people == 0 {
        return s.members.len();
    }
    // scaffold: forces when a far camp's members are made: the first time anyone needs them.
    let n = (s.people as usize).min(MOST);
    let mut r = stream(seed, &[purpose::AGENT_SOCIAL, 0x7E74, s.id as u64]);
    let mut made: Vec<Member> = Vec::with_capacity(n);
    for _ in 0..n {
        let age = r.gen_range(1u8..=60);
        let parent = made
            .iter()
            .position(|m| m.age >= age.saturating_add(15))
            .map(|p| p as u8);
        let want = match r.gen_range(0..4) {
            0 => Want::Food,
            1 => Want::Hands,
            2 => Want::Peace,
            _ => Want::Standing,
        };
        made.push(Member {
            age,
            female: r.gen_bool(0.5),
            parent,
            temper: r.gen::<f32>(),
            want,
            spouse: None,
        });
    }
    let n = made.len();
    w.overworld.sites[si].members = made;
    n
}

/// Who leads a camp: the eldest, the bolder where they are as old. `None` if it has no members yet.
pub fn leader(members: &[Member]) -> Option<&Member> {
    members.iter().max_by(|a, b| {
        a.age.cmp(&b.age).then(
            a.temper
                .partial_cmp(&b.temper)
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    })
}
