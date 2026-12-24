//! OST-573 (#582): a hungry person is drawn to the one they saw feed others. A hand-over of food
//! is noted by those who watch it, in the watcher; it warms the weight of approaching the giver,
//! and only a watcher who saw it holds it.

use hf_sim::agents::Species;
use hf_sim::cooperation::{familiar_help, provided_regard, witness_provision};
use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn scene() -> (World, [usize; 5]) {
    let mut w = World::generate(582, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.retain(|a| a.species != Species::Person);
    w.policy.version = 3;
    w.policy.cooperation = true;
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let mut ix = [0; 5];
    // asker, H1, H2, a recipient of H1's food, and a far-off person who sees nothing.
    for (n, (x, y)) in [(30, 30), (32, 30), (30, 32), (33, 31), (58, 58)]
        .into_iter()
        .enumerate()
    {
        let id = w.spawn_agent(Species::Person, TilePos::new(x, y, 2));
        ix[n] = w.agents.iter().position(|a| a.id == id).unwrap();
    }
    (w, ix)
}

#[test]
fn the_hungry_ask_the_one_they_saw_provide() {
    let (mut w, [asker, h1, h2, taker, far]) = scene();
    let (id1, id2) = (w.agents[h1].id, w.agents[h2].id);
    let before = familiar_help(&w, asker, id1);
    assert_eq!(before, familiar_help(&w, asker, id2));
    witness_provision(&mut w, h1, taker);
    witness_provision(&mut w, h1, taker);
    assert_eq!(provided_regard(&w, asker, id1), 2);
    assert_eq!(provided_regard(&w, asker, id2), 0);
    assert!(familiar_help(&w, asker, id1) > familiar_help(&w, asker, id2));
    // The giver, the one fed, and one out of sight hold no record.
    assert_eq!(provided_regard(&w, h1, id1), 0);
    assert_eq!(provided_regard(&w, taker, id1), 0);
    assert_eq!(provided_regard(&w, far, id1), 0);
}

#[test]
fn a_provision_is_forgotten_and_the_record_is_capped() {
    let (mut w, [asker, h1, _, taker, _]) = scene();
    let id1 = w.agents[h1].id;
    for _ in 0..30 {
        witness_provision(&mut w, h1, taker);
    }
    assert_eq!(provided_regard(&w, asker, id1), 12);
    w.meta.tick += 3 * hf_sim::time::TICKS_PER_YEAR;
    assert_eq!(provided_regard(&w, asker, id1), 0);
}
