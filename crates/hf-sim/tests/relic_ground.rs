//! #1675: a relic lying on the ground stays where it lies while its community's home has not
//! moved, however far from home or near a neighbour it is. A community that moves camp still takes
//! the relic it left behind along to the new home.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, CommunityId, ItemId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::relics::Relic;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A party of three at (6, 6), a flat meadow round it; a neighbour community whose home is at
/// (30, 6). Returns the world and the first community.
fn camp(seed: u64) -> (World, CommunityId, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(6, 6, 2);
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.meta.autoplan = false;
    let cid = w.communities[0].id;
    w.found_community(TilePos::new(30, 6, 2));
    w.meta.tick = w.meta.epoch + 3 * hf_sim::time::TICKS_PER_DAY;
    w.events.drain();
    (w, cid, ids)
}

/// A relic of `cid` lying at (`x`, `y`), a hammer that was `of`'s.
fn relic_at(w: &mut World, cid: CommunityId, of: AgentId, x: i32, y: i32) -> ItemId {
    let at = w.grid.surface(x, y);
    let id = w.create_item(ItemKind::Hammer, 1, ItemPlace::Ground(at), 0.9, "scenario");
    w.faith.relics.push(Relic {
        item: id,
        community: cid,
        of,
        what: "a hammer".into(),
        since: 0,
        held_by: None,
    });
    id
}

fn place(w: &World, id: ItemId) -> ItemPlace {
    w.items.iter().find(|it| it.id == id).unwrap().place
}

fn ground(w: &World, id: ItemId) -> TilePos {
    match place(w, id) {
        ItemPlace::Ground(p) => p,
        other => panic!("not on the ground: {other:?}"),
    }
}

/// The next hourly check of the relics, `hours` hours on (the check is at minute 43).
fn check(w: &mut World, hours: u64) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + hours) * TICKS_PER_HOUR + 43;
    w.events.drain();
    hf_sim::relics::step(w);
}

fn lost(w: &World) -> bool {
    w.events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::RelicLost { .. }))
}

#[test]
fn a_relic_fifty_tiles_from_an_unmoved_home_stays_where_it_lies() {
    let (mut w, cid, ids) = camp(1675);
    let far = relic_at(&mut w, cid, ids[0], 56, 6);
    let at = ground(&w, far);
    for h in 1..=4 {
        check(&mut w, h);
        assert_eq!(ground(&w, far), at, "check {h}");
    }
    assert!(!lost(&w));
    assert!(hf_sim::relics::is_relic(&w, far));
}

#[test]
fn a_relic_twenty_tiles_out_and_four_from_a_neighbour_stays_too() {
    let (mut w, cid, ids) = camp(1675);
    // 24 tiles from home at (6, 6) and 4 from the neighbour's at (30, 6): nearer the neighbour.
    let near_them = relic_at(&mut w, cid, ids[0], 26, 6);
    let at = ground(&w, near_them);
    for h in 1..=4 {
        check(&mut w, h);
        assert_eq!(ground(&w, near_them), at, "check {h}");
    }
}

#[test]
fn a_relic_near_home_and_a_carried_one_stay_put() {
    let (mut w, cid, ids) = camp(1675);
    let near = relic_at(&mut w, cid, ids[0], 8, 6);
    let carried = relic_at(&mut w, cid, ids[0], 6, 8);
    w.items
        .iter_mut()
        .find(|it| it.id == carried)
        .unwrap()
        .place = ItemPlace::Carried(ids[1]);
    let at = ground(&w, near);
    for h in 1..=3 {
        check(&mut w, h);
        assert_eq!(ground(&w, near), at);
        assert_eq!(place(&w, carried), ItemPlace::Carried(ids[1]));
    }
}

#[test]
fn off_the_check_a_far_relic_does_not_move_either() {
    let (mut w, cid, ids) = camp(1675);
    let far = relic_at(&mut w, cid, ids[0], 56, 6);
    let at = ground(&w, far);
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 7;
    hf_sim::relics::step(&mut w);
    assert_eq!(ground(&w, far), at);
}

/// Move the community's home to (56, 56): 70 tiles from the old camp, out of its ground.
fn moves_camp(w: &mut World, cid: CommunityId) -> TilePos {
    let new_home = w.grid.surface(56, 56);
    w.communities.iter_mut().find(|c| c.id == cid).unwrap().home = new_home;
    new_home
}

#[test]
fn a_community_that_moves_camp_takes_the_relic_it_left_behind_along() {
    let (mut w, cid, ids) = camp(1675);
    let left = relic_at(&mut w, cid, ids[0], 6, 8);
    // A few checks at the old camp: it stays.
    check(&mut w, 1);
    check(&mut w, 1);
    assert!(ground(&w, left).dist(TilePos::new(6, 8, 2)) <= 1);
    let new_home = moves_camp(&mut w, cid);
    check(&mut w, 1);
    assert!(
        ground(&w, left).dist(new_home) <= 1,
        "taken to the new home, now at {:?}",
        ground(&w, left)
    );
    assert!(hf_sim::relics::is_relic(&w, left));
    assert!(!lost(&w));
}

#[test]
fn after_the_move_a_relic_strayed_far_from_the_new_home_stays() {
    let (mut w, cid, ids) = camp(1675);
    let left = relic_at(&mut w, cid, ids[0], 6, 8);
    check(&mut w, 1);
    let new_home = moves_camp(&mut w, cid);
    check(&mut w, 1);
    assert!(ground(&w, left).dist(new_home) <= 1);
    // Someone drops it forty-five tiles and more from the new home, away from every other.
    let strayed = w.grid.surface(8, 56);
    w.items.iter_mut().find(|it| it.id == left).unwrap().place = ItemPlace::Ground(strayed);
    for h in 1..=3 {
        check(&mut w, h);
        assert_eq!(ground(&w, left), strayed, "check {h}");
    }
}

#[test]
fn a_relic_carried_through_the_move_and_set_down_at_the_old_camp_is_taken_along_after() {
    let (mut w, cid, ids) = camp(1675);
    let carried = relic_at(&mut w, cid, ids[0], 6, 8);
    check(&mut w, 1);
    w.items
        .iter_mut()
        .find(|it| it.id == carried)
        .unwrap()
        .place = ItemPlace::Carried(ids[1]);
    let new_home = moves_camp(&mut w, cid);
    check(&mut w, 1);
    assert_eq!(
        place(&w, carried),
        ItemPlace::Carried(ids[1]),
        "in hand, not moved"
    );
    // Set down at the old camp: the next check takes it to the new home.
    let old = w.grid.surface(6, 8);
    w.items
        .iter_mut()
        .find(|it| it.id == carried)
        .unwrap()
        .place = ItemPlace::Ground(old);
    check(&mut w, 1);
    assert!(ground(&w, carried).dist(new_home) <= 1);
}

#[test]
fn a_relic_inside_the_new_ground_is_not_moved_by_the_move() {
    let (mut w, cid, ids) = camp(1675);
    // At (40, 56): 16 tiles from the new home at (56, 56) and nearer it than any other home.
    let kept = relic_at(&mut w, cid, ids[0], 40, 56);
    check(&mut w, 1);
    moves_camp(&mut w, cid);
    let at = ground(&w, kept);
    check(&mut w, 1);
    assert_eq!(ground(&w, kept), at);
}
