//! OST-111: the storyteller's daily read of how rich and how many the colony is.

use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::storyteller::READ_AT;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Put the clock one tick before the given day's read, so stepping a day reads first.
fn before_read(w: &mut World, day: u64) {
    w.meta.tick = day * TICKS_PER_DAY + READ_AT - 1;
}

#[test]
fn storyteller_reads_wealth_and_population() {
    let mut w = World::generate(1111, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let home = w.grid.surface(30, 30);
    w.meta.founding_site = home;
    w.rebuild_caches();
    w.meta.autoplan = false;
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    before_read(&mut w, day);
    let cid = w.found_community(home);
    w.arrive_party(10, home, Some(cid));
    w.drop_item(ItemKind::Meal, 30, home);
    assert_eq!(w.storyteller.grown, 0, "nothing is read before 04:30");

    w.run(TICKS_PER_DAY);
    let first = w.storyteller;
    assert_eq!(first.grown, 10);
    assert!(first.wealth >= 30.0, "wealth {} for 30 meals", first.wealth);

    before_read(&mut w, day + 1);
    w.arrive_party(20, home.offset(0, 4, 0), Some(cid));
    w.drop_item(ItemKind::Meal, 60, TilePos::new(home.x + 2, home.y, home.z));
    w.run(TICKS_PER_DAY);
    let second = w.storyteller;
    assert!(
        second.grown > first.grown,
        "grown {} -> {}",
        first.grown,
        second.grown
    );
    assert!(
        second.wealth > first.wealth,
        "wealth {} -> {}",
        first.wealth,
        second.wealth
    );
}

#[test]
fn tension_rises_with_losses_and_decays() {
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::generate(1112, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let home = w.grid.surface(30, 30);
    w.meta.founding_site = home;
    w.rebuild_caches();
    w.meta.autoplan = false;
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    before_read(&mut w, day);
    let cid = w.found_community(home);
    let ids = w.arrive_party(10, home, Some(cid));
    w.drop_item(ItemKind::Meal, 300, home);
    w.step();
    assert_eq!(w.storyteller.grown, 10);
    assert_eq!(
        w.storyteller.tension, 0.0,
        "a thriving valley starts untroubled"
    );

    // Mid-morning the next day, three grown members fall to their deaths.
    w.meta.tick = (day + 1) * TICKS_PER_DAY + 8 * TICKS_PER_HOUR - 1;
    for &id in &ids[..3] {
        assert!(w
            .agents
            .iter()
            .any(|a| a.id == id && a.alive && a.of_age(w.meta.tick)));
        hf_sim::systems::life::die(&mut w, id, "fell".into());
    }
    w.step();
    assert_eq!(
        w.storyteller.tension, 0.0,
        "tension is read at the daily 04:30 read, not mid-day"
    );

    // The next day's read feels the three losses and their hardships.
    before_read(&mut w, day + 2);
    w.step();
    let after_loss = w.storyteller.tension;
    assert!(
        after_loss >= 0.4,
        "three untimely deaths on one day raise tension to at least 0.4 the next day: {after_loss}"
    );

    // A full quiet day lets the evening faring check run; fed and seven strong,
    // the community is still thriving. Then nineteen more quiet reads.
    w.run(TICKS_PER_DAY);
    assert_eq!(w.communities[0].fate, 0, "still thriving after the losses");
    for quiet in 2..=20 {
        before_read(&mut w, day + 2 + quiet);
        w.step();
    }
    assert!(
        w.storyteller.tension < 0.1,
        "after 20 quiet days tension is below 0.1: {}",
        w.storyteller.tension
    );
}

#[test]
fn pending_losses_survive_a_reload_and_old_saves_default() {
    use hf_sim::save::{decode, encode, read, snapshot::Snapshot};
    use hf_sim::storyteller::Storyteller;
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::generate(1113, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let home = w.grid.surface(30, 30);
    w.meta.founding_site = home;
    w.rebuild_caches();
    w.meta.autoplan = false;
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    before_read(&mut w, day);
    let cid = w.found_community(home);
    let ids = w.arrive_party(6, home, Some(cid));
    w.drop_item(ItemKind::Meal, 120, home);
    w.step();
    assert_eq!(w.storyteller.tension, 0.0);

    w.meta.tick = (day + 1) * TICKS_PER_DAY + 10 * TICKS_PER_HOUR - 1;
    hf_sim::systems::life::die(&mut w, ids[0], "fell".into());
    w.step();

    // Saved between the death and the next 04:30 read, the pending loss is kept.
    let bytes = encode(&Snapshot::capture(&w)).unwrap();
    let mut back = decode(&bytes).unwrap().restore();
    before_read(&mut w, day + 1);
    before_read(&mut back, day + 1);
    w.step();
    back.step();
    assert_eq!(w.storyteller.tension, back.storyteller.tension);
    assert!(
        w.storyteller.tension >= 0.15,
        "the reloaded world still feels the loss at the next read: {}",
        w.storyteller.tension
    );

    // The archived v2 fixture predates the storyteller entirely.
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/saves/v2.hfsave");
    let (old, _) = read(&fixture).expect("pre-storyteller save loads");
    assert_eq!(old.storyteller, Storyteller::default());
}
