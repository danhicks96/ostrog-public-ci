//! A child can have family on another map without meeting them at birth.
use hf_sim::{
    agents::Species,
    digest::digest,
    families,
    ids::AgentId,
    save::{self, snapshot::Snapshot},
    setup::WorldSetup,
    time::TICKS_PER_HOUR,
    World,
};
fn start() -> (World, usize, usize) {
    let mut setup = WorldSetup::new(7);
    setup.realm_years = 0;
    setup.history_years = 0;
    setup.ancient_years = 0;
    setup.lifepaths = true;
    let mut w = World::from_setup(&setup);
    let mut adults = w
        .agents
        .iter()
        .enumerate()
        .filter(|(_, a)| a.community.is_some() && !a.past.is_empty())
        .map(|(i, _)| i);
    let (a, b) = (adults.next().unwrap(), adults.next().unwrap());
    w.agents[b].pos = w.agents[a].pos;
    (w, a, b)
}
fn birth(w: &mut World, a: usize, b: usize) -> usize {
    let child = w.give_birth(w.agents[a].id, w.agents[b].id).unwrap();
    w.agents.iter().position(|p| p.id == child).unwrap()
}
fn load(w: &World) -> World {
    save::decode(&save::encode(&Snapshot::capture(w)).unwrap())
        .unwrap()
        .restore()
}
#[test]
fn a_delayed_birth_keeps_both_parents_without_teleporting_a_caregiver() {
    let (mut w, a, b) = start();
    let (mother, father) = (w.agents[a].id, w.agents[b].id);
    w.meta.tick = w.tick().next_multiple_of(TICKS_PER_HOUR);
    w.meta
        .lives
        .as_mut()
        .unwrap()
        .expecting
        .push(families::Pregnancy {
            carrier: mother,
            partner: father,
            conceived: w.meta.tick - TICKS_PER_HOUR,
            due: w.meta.tick,
            babies: 2,
            laid: false,
        });
    w.overworld.away.push(w.agents.remove(a));
    families::step(&mut w);
    assert_eq!(w.meta.lives.as_ref().unwrap().expecting.len(), 1);
    let mut w = load(&w);
    w.agents.push(w.overworld.away.pop().unwrap());
    let b = w.agents.iter().position(|p| p.id == father).unwrap();
    w.overworld.away.push(w.agents.remove(b));
    families::step(&mut w);
    assert!(w.meta.lives.as_ref().unwrap().expecting.is_empty());
    let kids = &w.overworld.away.last().unwrap().children;
    assert_eq!(kids.len(), 2);
    for &id in kids {
        let child = w.agents.iter().find(|p| p.id == id).unwrap();
        assert_eq!((child.mother, child.father), (Some(mother), Some(father)));
        assert!(child.relationships.contains_key(&mother));
        assert!(!child.relationships.contains_key(&father));
        assert!(!w
            .overworld
            .away
            .last()
            .unwrap()
            .relationships
            .contains_key(&id));
        assert!(w.meta.lives.as_ref().unwrap().lineage.contains_key(&id));
    }
    let n = w.agents.len();
    families::step(&mut w);
    assert_eq!(w.agents.len(), n);
}

#[test]
fn invalid_parentage_does_not_spend_an_id_or_change_a_future_child() {
    let (mut w, a, b) = start();
    let (m, f) = (w.agents[a].id, w.agents[b].id);
    let pos = w.agents[a].pos;
    let beast = w.spawn_agent(Species::Crawler, pos);
    let before = digest(&w);
    for pair in [(m, m), (m, AgentId(u32::MAX)), (m, beast), (beast, f)] {
        assert!(w.give_birth(pair.0, pair.1).is_none());
    }
    assert_eq!(before, digest(&w));
    let first = birth(&mut w, a, b);
    w.spawn_agent(Species::Person, pos);
    let other = w.agents.len() - 1;
    let half = birth(&mut w, b, other);
    assert!(w.agents[half]
        .relationships
        .contains_key(&w.agents[first].id));
    assert!(w.agents[first]
        .relationships
        .contains_key(&w.agents[half].id));
}

#[test]
fn an_unavailable_partner_record_delays_the_whole_clutch_without_losing_it() {
    let (mut w, a, b) = start();
    let (carrier, partner) = (w.agents[a].id, w.agents[b].id);
    w.meta.tick = w.tick().next_multiple_of(TICKS_PER_HOUR);
    w.meta
        .lives
        .as_mut()
        .unwrap()
        .expecting
        .push(families::Pregnancy {
            carrier,
            partner,
            conceived: w.meta.tick - TICKS_PER_HOUR,
            due: w.meta.tick,
            babies: 2,
            laid: true,
        });
    let parent = w.agents.remove(b);
    families::step(&mut w);
    assert_eq!(w.meta.lives.as_ref().unwrap().expecting[0].babies, 2);
    w.overworld.away.push(parent);
    w.meta.tick += TICKS_PER_HOUR;
    families::step(&mut w);
    assert!(w.meta.lives.as_ref().unwrap().expecting.is_empty());
    assert_eq!(w.overworld.away.last().unwrap().children.len(), 2);
}
