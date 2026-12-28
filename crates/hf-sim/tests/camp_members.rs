//! W1373-J: who lives at a far camp that holds somebody.
use hf_sim::camp_members::{ensure, MOST};
use hf_sim::ids::AgentId;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn world(people: u32, holds: bool) -> World {
    let mut w = World::generate(7151, GenParams::small());
    let s = &mut w.overworld.sites[0];
    s.people = people;
    s.members.clear();
    s.captives.clear();
    if holds {
        s.captives.push((AgentId(1), 0));
    }
    w
}

#[test]
fn a_camp_holding_somebody_gets_members_never_more_than_its_head_count_or_the_most() {
    for people in [1u32, 5, 12, 40] {
        let mut w = world(people, true);
        let n = ensure(&mut w, 0);
        assert_eq!(n, (people as usize).min(MOST), "people {people}");
        assert_eq!(w.overworld.sites[0].members.len(), n);
    }
}

#[test]
fn anybody_may_ask_for_the_members_of_a_camp_and_the_same_place_always_gives_the_same_people() {
    // A trade envoy at the door of a place that holds nobody asks too.
    let mut w = world(8, false);
    assert_eq!(ensure(&mut w, 0), 8);
    let mut held = world(8, true);
    ensure(&mut held, 0);
    assert_eq!(
        w.overworld.sites[0].members,
        held.overworld.sites[0].members
    );
    let (mut a, mut b) = (world(8, true), world(8, true));
    ensure(&mut a, 0);
    ensure(&mut b, 0);
    assert_eq!(a.overworld.sites[0].members, b.overworld.sites[0].members);
    let before = a.overworld.sites[0].members.clone();
    ensure(&mut a, 0);
    assert_eq!(a.overworld.sites[0].members, before, "made once");
}

#[test]
fn a_member_is_only_ever_the_child_of_somebody_fifteen_years_older_and_the_record_is_saved() {
    let mut w = world(12, true);
    ensure(&mut w, 0);
    let ms = &w.overworld.sites[0].members;
    for m in ms {
        if let Some(p) = m.parent {
            assert!(ms[p as usize].age >= m.age + 15);
        }
    }
    let json = serde_json::to_string(&w.overworld.sites[0]).unwrap();
    let back: hf_sim::expedition::Site = serde_json::from_str(&json).unwrap();
    assert_eq!(&back.members, ms);
    // An old save holds no members: it loads, and writes none while there are none.
    let bare = world(8, false);
    let j = serde_json::to_string(&bare.overworld.sites[0]).unwrap();
    assert!(!j.contains("members"));
    let old: hf_sim::expedition::Site = serde_json::from_str(&j).unwrap();
    assert!(old.members.is_empty());
}

#[test]
fn the_eldest_leads_and_the_bolder_where_they_are_as_old() {
    use hf_sim::camp_members::{leader, Member, Want};
    let m = |age, temper| Member {
        age,
        female: false,
        parent: None,
        temper,
        want: Want::Food,
        spouse: None,
    };
    let ms = [m(40, 0.2), m(55, 0.1), m(55, 0.9), m(20, 1.0)];
    assert_eq!(leader(&ms).unwrap().temper, 0.9);
    assert!(leader(&[]).is_none());
}
