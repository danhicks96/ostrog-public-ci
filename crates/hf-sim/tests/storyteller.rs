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
