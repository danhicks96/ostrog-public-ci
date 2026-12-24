//! OST-574: what a community as a whole holds of a person is built from what its members
//! individually hold, and it moves the welcome a returning stranger gets.

use hf_sim::ids::{AgentId, CommunityId, TilePos};
use hf_sim::society::WelcomeNorm;
use hf_sim::systems::society as soc;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn ix(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn village() -> (World, Vec<AgentId>, AgentId) {
    let mut w = World::generate(1805, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(5);
    let (stranger, members) = (ids[4], ids[..4].to_vec());
    let i = ix(&w, stranger);
    w.agents[i].community = None;
    w.communities[0].members.retain(|m| *m != stranger);
    (w, members, stranger)
}

fn hold(w: &mut World, who: AgentId, of: AgentId, opinion: f32, familiarity: f32) {
    let i = ix(w, who);
    let r = w.agents[i].relationships.entry(of).or_default();
    r.opinion = opinion;
    r.familiarity = familiarity;
}

#[test]
fn standing_is_built_from_what_members_hold_and_is_none_where_nobody_knows() {
    let (mut w, members, s) = village();
    let cid = CommunityId(0);
    assert_eq!(hf_sim::social::standing_in(&w, s, cid), None);
    hold(&mut w, members[0], s, 0.8, 0.9);
    hold(&mut w, members[1], s, -0.2, 0.1);
    let st = hf_sim::social::standing_in(&w, s, cid).unwrap();
    // Weighted by how well each knows them: the close friend's word counts for more.
    assert!(st > 0.5 && st < 0.8, "{st}");
    // Someone who owes them care holds them a little higher.
    let i = ix(&w, members[1]);
    w.agents[i].owes.push((s, 1));
    assert!(hf_sim::social::standing_in(&w, s, cid).unwrap() > st);
}

/// Four members, all holding the stranger at `o`; one judging pass at the camp; whether let in.
fn judged(o: f32, hunger: f32) -> bool {
    let (mut w, members, s) = village();
    w.communities[0].welcome = WelcomeNorm::WhenFed;
    // No store to share from: only how fed the members are can open the door.
    let food: Vec<_> = w
        .items
        .iter()
        .filter(|it| it.kind.is_food())
        .map(|it| (it.id, it.count))
        .collect();
    for (id, n) in food {
        w.consume_item(id, n, "test");
    }
    let home = w.communities[0].home;
    for m in &members {
        hold(&mut w, *m, s, o, 0.8);
        let i = ix(&w, *m);
        w.agents[i].needs.hunger = hunger;
    }
    let i = ix(&w, s);
    w.agents[i].pos = home;
    w.meta.tick = 50 * TICKS_PER_HOUR;
    soc::step(&mut w);
    w.agents[ix(&w, s)].community.is_some()
}

/// The hunger at which the plain bar holds out one nobody here knows, found by sweeping: the
/// test then holds everything but the opinions fixed.
fn hunger_between() -> Vec<f32> {
    (1..20)
        .map(|k| k as f32 * 0.05)
        .filter(|h| judged(0.9, *h) && !judged(-0.9, *h))
        .collect()
}

#[test]
fn the_same_stranger_is_taken_in_or_turned_away_by_what_the_valley_holds_of_them() {
    let hs = hunger_between();
    assert!(
        !hs.is_empty(),
        "some hunger lets in the one held well and turns away the one held ill"
    );
    let h = hs[hs.len() / 2];
    assert!(judged(0.9, h) && !judged(-0.9, h));
}
