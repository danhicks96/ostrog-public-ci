//! Staged controls; these do not establish how often away deaths occur naturally.
use hf_sim::{
    accounts::{self, How},
    agents::Species,
    ids::{AgentId, TilePos},
    mind::Activity,
    world::gen::GenParams,
    World,
};
fn three_visible() -> (World, AgentId, AgentId, AgentId) {
    let mut w = World::generate(7337, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(5);
    let pos = TilePos::new(30, 30, 2);
    for a in w
        .agents
        .iter_mut()
        .filter(|a| a.alive && a.species == Species::Person && a.community.is_some())
    {
        a.pos = pos;
        a.activity = Activity::Idle;
    }
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Person && a.community.is_some())
        .map(|a| a.id)
        .collect();
    assert!(people.len() >= 3, "positive setup: three community people");
    let witnesses = hf_sim::mind::perception::witnesses(&w, pos, accounts::WITNESS_WITHIN, true);
    assert!(
        witnesses.iter().any(|&i| w.agents[i].id == people[1]),
        "positive setup: awake adult sees the position"
    );
    (w, people[0], people[1], people[2])
}
#[test]
fn local_death_has_a_real_eyewitness_account() {
    let (mut w, dead, observer, _) = three_visible();
    hf_sim::systems::life::die(&mut w, dead, "staged local cause".into());
    let a = w.agents.iter().find(|a| a.id == observer).unwrap();
    assert!(
        a.accounts
            .iter()
            .any(|x| x.of == Some(dead) && x.how == How::Saw),
        "positive: local visible death is witnessed"
    );
}
#[test]
fn away_death_does_not_create_eyewitness_at_departure_position() {
    let (mut w, dead, observer, _) = three_visible();
    // Exact reinsertion state used by expedition before die_away: stale local position,
    // no body at the local tile. This stages the death, not a natural-travel claim.
    assert!(w
        .agents
        .iter()
        .find(|a| a.id == observer)
        .unwrap()
        .accounts
        .iter()
        .all(|x| x.of != Some(dead)));
    hf_sim::systems::life::die_away(&mut w, dead, "staged away cause".into());
    let a = w.agents.iter().find(|a| a.id == observer).unwrap();
    assert!(
        !a.accounts
            .iter()
            .any(|x| x.of == Some(dead) && x.how == How::Saw),
        "remote death cannot be seen at a stale departure position"
    );
}
#[test]
fn actual_local_death_account_can_be_told_to_a_listener() {
    let (mut w, dead, teller, listener) = three_visible();
    hf_sim::systems::life::die(&mut w, dead, "staged local cause".into());
    let ti = w.agents.iter().position(|a| a.id == teller).unwrap();
    let li = w.agents.iter().position(|a| a.id == listener).unwrap();
    assert!(w.agents[ti]
        .accounts
        .iter()
        .any(|x| x.of == Some(dead) && x.how == How::Saw));
    w.agents[li].accounts.clear();
    for _ in 0..512 {
        w.meta.tick += 1;
        accounts::on_talk(&mut w, ti, li);
        if w.agents[li]
            .accounts
            .iter()
            .any(|x| x.of == Some(dead) && x.how == How::Told)
        {
            return;
        }
    }
    panic!("positive: a legitimate named account can reach a listener through existing talk");
}
