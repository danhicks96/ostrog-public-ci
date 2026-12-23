//! #1617: a host camped by a settlement gives up "the wall held" only when the settlement it came
//! for has a closed palisade of its own. A closed wall of another settlement, near its camp or
//! far from it, is no wall for the one besieged, and a dissolved settlement's is none at all.

use hf_sim::events::EventKind;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::society::Palisade;
use hf_sim::threat::BandState;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

/// An opening world four days on whose first inhabited place holds a grudge enough to send a host,
/// stepped until the host is camped four days with nothing taken. Returns the world, the host's
/// index and when it camped.
fn camped(seed: u64) -> (World, usize, u64) {
    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("an inhabited place");
    s.grudge = hf_sim::threat::GRUDGE_HOST;
    s.food = s.people as f32 * 30.0;
    let k = 'host: {
        for _ in 0..12 * TICKS_PER_DAY {
            w.step();
            if let Some(k) = w.bands.iter().position(|b| b.host) {
                break 'host k;
            }
        }
        panic!("a host");
    };
    let since = w.meta.tick - 4 * TICKS_PER_DAY;
    w.bands[k].state = BandState::Camped(since);
    w.bands[k].taken = 0;
    (w, k, since)
}

fn close_wall(w: &mut World, c: CommunityId, since: u64) {
    let c = w.communities.iter_mut().find(|x| x.id == c).unwrap();
    c.palisade = Some(Palisade {
        ring: vec![],
        gate: c.home,
        begun: since,
        stood: Some(since),
        closed: true,
    });
}

/// A second settlement at `at`.
fn neighbour(w: &mut World, at: TilePos) -> CommunityId {
    w.found_community(at)
}

fn ids(w: &World) -> CommunityId {
    w.communities[0].id
}

/// Step one day and say whether the host's record says "the wall held".
fn wall_held_in_a_day(w: &mut World, k: usize) -> bool {
    let mut held = false;
    for _ in 0..TICKS_PER_DAY {
        w.step();
        held |= w.last_events.iter().any(
            |e| matches!(&e.kind, EventKind::SiegeLifted { why, .. } if why == "the wall held"),
        );
        if w.bands.get(k).is_none_or(|b| b.state == BandState::Leaving) {
            break;
        }
    }
    held
}

#[test]
fn the_settlements_own_wall_still_lifts_the_siege() {
    for seed in [3, 4] {
        let (mut w, k, since) = camped(seed);
        let target = ids(&w);
        close_wall(&mut w, target, since);
        assert!(hf_sim::siege::lifts(&w, k, since), "seed {seed}");
    }
}

#[test]
fn nobody_walled_the_host_stays() {
    for seed in [3, 4] {
        let (mut w, k, since) = camped(seed);
        let far = TilePos::new(w.grid.width - 5, w.grid.height - 5, 2);
        neighbour(&mut w, far);
        assert!(!hf_sim::siege::lifts(&w, k, since), "seed {seed}");
    }
}

#[test]
fn a_distant_neighbours_wall_is_no_wall_for_the_settlement_besieged() {
    for seed in [3, 4] {
        let (mut w, k, since) = camped(seed);
        let home = w.communities[0].home;
        let far = TilePos::new(
            if home.x < 40 {
                home.x + 42
            } else {
                home.x - 42
            },
            home.y,
            home.z,
        );
        let other = neighbour(&mut w, far);
        close_wall(&mut w, other, since);
        assert!(w.communities[0].palisade.is_none());
        assert!(!hf_sim::siege::lifts(&w, k, since), "seed {seed}");
        assert!(
            !wall_held_in_a_day(&mut w, k),
            "seed {seed}: ended on a wall that was not theirs"
        );
    }
}

#[test]
fn a_walled_neighbour_that_has_dissolved_is_no_wall_at_all() {
    for seed in [3, 4] {
        let (mut w, k, since) = camped(seed);
        let home = w.communities[0].home;
        let other = neighbour(&mut w, home.offset(20, 0, 0));
        close_wall(&mut w, other, since);
        w.communities
            .iter_mut()
            .find(|c| c.id == other)
            .unwrap()
            .dissolved = true;
        assert!(!hf_sim::siege::lifts(&w, k, since), "seed {seed}");
    }
}

#[test]
fn the_settlement_nearest_the_camp_is_not_the_one_besieged() {
    // Three settlements: the one the host came for (the first), a second right at the camp, and a
    // third far off. Only an unrelated wall is closed, then only the target's.
    for seed in [3, 4] {
        let (mut w, k, since) = camped(seed);
        let camp = w.bands[k].camp;
        let target = ids(&w);
        let at_camp = neighbour(&mut w, camp);
        let far = neighbour(&mut w, camp.offset(30, 30, 0));
        assert!(w.communities[0].home.dist(camp) > 0);
        close_wall(&mut w, at_camp, since);
        close_wall(&mut w, far, since);
        assert!(
            !hf_sim::siege::lifts(&w, k, since),
            "seed {seed}: walls beside the camp are not the target's"
        );
        close_wall(&mut w, target, since);
        assert!(hf_sim::siege::lifts(&w, k, since), "seed {seed}");
    }
}
