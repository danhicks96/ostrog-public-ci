//! #1820: an orderly resident takes it upon themselves to sweep a room of their community's
//! only for dirt they can see. A remote rise in a room's dirt that they are not looking into does
//! not offer the chore. Each case is the real deliberation step with its control.

use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::mind::{Activity, Dispositions};
use hf_sim::society::HousePlan;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

/// A secure morning on day 30: one fed, rested, orderly resident at (20, 20), meals in store, and
/// a house of their community whose floor is the twelve tiles x 31..35, y 19..22 with `dirt`
/// walked in over two of its tiles. A wall of bare granite one tile across stands at x = 26 from
/// y = 12 to y = 28 when `walled`.
fn staged(seed: u64, walled: bool, dirt: f32) -> (World, usize) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    // A clear day, on purpose: these tests are about what stands between them and the dirt, not
    // the weather. Since #1741 the sky shortens sight above ground, and the seed's own can be dull.
    w.force_weather = Some(hf_sim::systems::weather::Weather {
        sky: hf_sim::systems::weather::Sky::Clear,
        daylight: 1.0,
        ..Default::default()
    });
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.meta.autoplan = false;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    {
        let a = &mut w.agents[i];
        a.pos = TilePos::new(20, 20, 2);
        a.from = a.pos;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        a.needs.hunger = 0.95;
        a.needs.rest = 0.9;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
        a.needs.thirst = 1.0;
        a.mood = 0.0;
        a.stress = 0.0;
        a.knowledge.map.clear();
        a.traits.list.clear();
        a.dispositions = Some(Dispositions {
            order: 0.9,
            ..Dispositions::default()
        });
    }
    w.drop_item(ItemKind::Meal, 30, TilePos::new(22, 18, 2));
    let mut floor = Vec::new();
    for y in 19..22 {
        for x in 31..35 {
            floor.push(TilePos::new(x, y, 2));
        }
    }
    let cid = w.agents[i].community.expect("the party has a community");
    {
        let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        c.house_sites.push(floor[0]);
        c.house_stage.push(3);
        c.house_plans.push(HousePlan {
            floor: floor.clone(),
            ..HousePlan::default()
        });
    }
    w.floor_dirt.insert(floor[5], dirt * 0.7);
    w.floor_dirt.insert(floor[6], dirt * 0.3);
    if walled {
        for y in 12..=28 {
            w.grid
                .set(TilePos::new(26, y, 2), Tile::solid(Material::GRANITE));
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    w.events.drain();
    (w, i)
}

/// One round of deliberation for the resident with their decisions traced: whether they were
/// offered sweeping a house floor.
fn sweep_offered(w: &mut World, i: usize) -> bool {
    let id = w.agents[i].id;
    w.trace_why(Some(id));
    hf_sim::systems::decide::step(w);
    w.why
        .as_ref()
        .and_then(|t| t.cycles.back())
        .is_some_and(|c| c.options.iter().any(|o| o.what.contains("sweep the floor")))
}

#[test]
fn dirt_they_can_see_offers_the_sweeping() {
    // The control: the room is in view, its floor at 0.7.
    let (mut w, i) = staged(2931, false, 0.7);
    let me = w.agents[i].pos;
    assert!(hf_sim::mind::perception::can_see(
        &w.grid,
        me,
        TilePos::new(31, 20, 2)
    ));
    assert!(sweep_offered(&mut w, i));
}

#[test]
fn a_floor_they_can_see_that_is_clean_enough_offers_nothing() {
    // The threshold control: in view, but only 0.2 of dirt.
    let (mut w, i) = staged(2932, false, 0.2);
    assert!(!sweep_offered(&mut w, i));
}

#[test]
fn dirt_in_a_room_they_cannot_see_into_offers_nothing() {
    // The same room and the same dirt, behind a wall: nothing has told them.
    let (mut w, i) = staged(2933, true, 0.7);
    let me = w.agents[i].pos;
    assert!(!hf_sim::mind::perception::can_see(
        &w.grid,
        me,
        TilePos::new(31, 20, 2)
    ));
    assert!(!sweep_offered(&mut w, i));
}

#[test]
fn a_rise_in_the_hidden_dirt_changes_nothing_for_them() {
    // Only the hidden dirt differs, from none to a floor's worth: no offer either way.
    for dirt in [0.0, 0.3, 0.9] {
        let (mut w, i) = staged(2934, true, dirt);
        assert!(!sweep_offered(&mut w, i), "hidden dirt {dirt}");
    }
}

/// Post a Sweep order for the house's heart, as a placed order the resident holds: `owned` has
/// them as its owner, as the chore itself leaves one; otherwise it is the community's, as a
/// planner's would be. Returns the order's id.
fn post_sweep_order(w: &mut World, i: usize, owned: bool) -> hf_sim::work::DesignationId {
    let cid = w.agents[i].community.expect("the party has a community");
    let floor = w
        .communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .house_plans[0]
        .floor
        .clone();
    let heart = hf_sim::houses::heart(&floor).expect("a floor has a heart");
    let mut d =
        hf_sim::systems::settlement::make(w, hf_sim::work::DesignationKind::Sweep(heart), heart, 5);
    d.community = Some(cid);
    d.owner = owned.then_some(w.agents[i].id);
    let id = d.id;
    w.designations.push(d);
    id
}

/// After one round of deliberation, what the resident is doing: the order they are at work on,
/// if any, or the name of what they are doing instead.
fn after_deliberation(
    w: &mut World,
    i: usize,
) -> Result<hf_sim::work::DesignationId, &'static str> {
    hf_sim::systems::decide::step(w);
    match &w.agents[i].activity {
        Activity::Working { plan } => Ok(plan.designation),
        other => Err(other.name()),
    }
}

#[test]
fn an_order_to_sweep_a_room_they_cannot_see_is_still_taken_up() {
    // The known-order control: no dirt in view, none offered of their own accord, but a placed
    // order to sweep that room is known work and does not wait on seeing it (#1820 keeps it).
    for owned in [false, true] {
        let (mut w, i) = staged(2935, true, 0.7);
        let me = w.agents[i].pos;
        assert!(!hf_sim::mind::perception::can_see(
            &w.grid,
            me,
            TilePos::new(31, 20, 2)
        ));
        let did = post_sweep_order(&mut w, i, owned);
        assert_eq!(after_deliberation(&mut w, i), Ok(did), "owned {owned}");
    }
}

#[test]
fn without_the_order_the_same_hidden_room_is_left_alone() {
    // The negative twin of the control above: same room, same dirt, no order, nothing taken up.
    let (mut w, i) = staged(2935, true, 0.7);
    assert!(
        after_deliberation(&mut w, i).is_err(),
        "set about work with nothing to go on"
    );
}
