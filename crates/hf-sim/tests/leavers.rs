//! OST-1315/1316/1317: someone leaving the valley heads for an edge tile they can reach, turns
//! back and stays when no way out is found for a day, and a small child does not walk off the
//! map unless a parent is leaving with them.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn water_tile() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER | TileFlags::DEEP),
    }
}

/// Flat ground at level 1 (people stand at 2) and `n` people at (30, 30), none of them in a
/// community and all leaving.
fn leavers(seed: u64, n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 9;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for &i in &idx {
        let a = &mut w.agents[i];
        a.community = None;
        a.leaving = true;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.needs.comfort = 1.0;
        a.needs.warmth = 1.0;
    }
    w.ensure_nav();
    (w, idx)
}

#[test]
fn a_leaver_aims_at_an_edge_they_can_reach() {
    // OST-1315: a band of water across the whole north side leaves the straight-line north edge
    // unreachable from (30, 15); the target is a tile they can walk to, on another side.
    let (mut w, idx) = leavers(4101, 1);
    for y in 8..=10 {
        for x in 0..=63 {
            for z in 2..=3 {
                w.grid.set(TilePos::new(x, y, z), water_tile());
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    let p = TilePos::new(30, 15, 2);
    w.agents[idx[0]].pos = p;
    let target = hf_sim::systems::society::leaver_target(&w, p);
    assert!(
        w.nav.as_ref().unwrap().reach(p, target),
        "target {target:?} is not reachable from {p:?}"
    );
    assert!(target.y > 12, "aimed across the water: {target:?}");
    let id = w.agents[idx[0]].id;
    let exit = walk_out(&mut w, id);
    assert!(exit.y > 12, "left from the blocked north side: {exit:?}");

    // With no barrier, the same north edge is the closest reachable exit.
    let (mut w, idx) = leavers(4101, 1);
    let p = TilePos::new(30, 15, 2);
    w.agents[idx[0]].pos = p;
    let target = hf_sim::systems::society::leaver_target(&w, p);
    assert_eq!(target.y, 2, "ignored the nearest open edge: {target:?}");
    let id = w.agents[idx[0]].id;
    let exit = walk_out(&mut w, id);
    assert!(
        exit.y <= 2,
        "did not leave from the open north side: {exit:?}"
    );
}

fn walk_out(w: &mut World, id: hf_sim::ids::AgentId) -> TilePos {
    for _ in 0..TICKS_PER_HOUR * 2 {
        w.step();
        if let Some(row) = w
            .last_events
            .iter()
            .find(|e| matches!(e.kind, EventKind::Left { agent } if agent == id))
        {
            return row.at.expect("departure tile");
        }
    }
    panic!("the leaver did not walk out");
}

#[test]
fn a_leaver_with_no_way_out_turns_back_and_stays() {
    // OST-1316: ringed by water, they find no way out; after a day they stop leaving, with a
    // line on record, rather than standing there for ever.
    let (mut w, idx) = leavers(4102, 1);
    for y in 26..=34 {
        for x in 26..=34 {
            let edge = x == 26 || x == 34 || y == 26 || y == 34;
            if edge {
                for z in 2..=3 {
                    w.grid.set(TilePos::new(x, y, z), water_tile());
                }
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    let id = w.agents[idx[0]].id;
    let mut said = false;
    for _ in 0..TICKS_PER_DAY * 3 / 2 {
        w.step();
        said |= w.last_events.iter().any(|e| {
            matches!(&e.kind, EventKind::Chose { agent, because, .. }
                if *agent == id && because == "found no way out")
        });
    }
    let a = w.agents.iter().find(|a| a.id == id).unwrap();
    assert!(a.alive, "they did not leave the valley");
    assert!(!a.leaving, "still leaving after a day with no way out");
    assert!(said, "no line on record that they turned back");
}

fn departure_check(w: &mut World) {
    // Run a leaver stripe without running other systems or making a need decision.
    w.meta.tick += 200;
    hf_sim::systems::society::step(w);
}

fn left_on(w: &World, id: hf_sim::ids::AgentId) -> Option<u64> {
    w.events
        .pending
        .iter()
        .find_map(|e| matches!(e.kind, EventKind::Left { agent } if agent == id).then_some(e.tick))
}

#[test]
fn a_small_child_does_not_walk_off_alone() {
    // OST-1317: the parent is actually beside the child, and comes first in the agent order.
    let (mut w, idx) = leavers(4103, 3);
    let (parent, alone, with) = (idx[0], idx[1], idx[2]);
    let born = w.meta.tick as i64 - 4 * TICKS_PER_YEAR as i64;
    for &c in &[alone, with] {
        w.agents[c].born = born;
        w.agents[c].pos = TilePos::new(2, 30, 2);
    }
    w.agents[parent].pos = TilePos::new(2, 31, 2);
    let (parent_id, alone_id, with_id) =
        (w.agents[parent].id, w.agents[alone].id, w.agents[with].id);
    w.agents[parent].children.push(with_id);
    departure_check(&mut w);
    assert!(
        w.agents[alone].alive,
        "the child with no parent left the valley"
    );
    assert!(
        !w.agents[alone].leaving,
        "the child with no parent is still leaving"
    );
    assert_eq!(left_on(&w, alone_id), None);
    assert_eq!(left_on(&w, parent_id), Some(w.meta.tick));
    assert_eq!(
        left_on(&w, with_id),
        Some(w.meta.tick),
        "parent and child did not leave together"
    );
}

#[test]
fn a_small_child_waits_at_the_edge_for_the_parent() {
    let (mut w, idx) = leavers(4104, 2);
    let (parent, child) = (idx[0], idx[1]);
    let child_id = w.agents[child].id;
    w.agents[child].born = w.meta.tick as i64 - 4 * TICKS_PER_YEAR as i64;
    w.agents[child].pos = TilePos::new(2, 30, 2);
    w.agents[parent].children.push(child_id);
    let parent_id = w.agents[parent].id;

    departure_check(&mut w);
    assert_eq!(
        left_on(&w, child_id),
        None,
        "a parent across the valley is not an escort"
    );
    assert!(w.agents[child].alive && w.agents[child].leaving);

    w.agents[parent].pos = TilePos::new(3, 30, 2);
    departure_check(&mut w);
    assert_eq!(
        left_on(&w, child_id),
        None,
        "the parent has not reached the exit yet"
    );
    assert!(w.agents[child].alive && w.agents[child].leaving);

    w.agents[parent].pos = TilePos::new(2, 31, 2);
    departure_check(&mut w);
    assert_eq!(left_on(&w, parent_id), Some(w.meta.tick));
    assert_eq!(left_on(&w, child_id), Some(w.meta.tick));
}

#[test]
fn a_small_child_cannot_leave_with_a_parent_on_another_level() {
    let (mut w, idx) = leavers(4105, 2);
    let (child, parent) = (idx[0], idx[1]);
    let (child_id, parent_id) = (w.agents[child].id, w.agents[parent].id);
    w.agents[child].born = w.meta.tick as i64 - 4 * TICKS_PER_YEAR as i64;
    w.agents[child].pos = TilePos::new(2, 30, 2);
    w.agents[parent].pos = TilePos::new(2, 30, 3);
    w.agents[parent].children.push(child_id);

    departure_check(&mut w);
    assert_eq!(
        left_on(&w, child_id),
        None,
        "same x/y on a different level is not beside them"
    );
    assert_eq!(left_on(&w, parent_id), Some(w.meta.tick));
    departure_check(&mut w);
    assert!(w.agents[child].alive && !w.agents[child].leaving);
}

#[test]
fn a_leavers_meal_survives_two_route_checks_and_then_they_go_on() {
    use hf_sim::{
        items::{ItemKind, ItemPlace},
        mind::Activity,
    };

    let (mut w, idx) = leavers(4106, 1);
    let i = idx[0];
    let id = w.agents[i].id;
    let p = w.agents[i].pos;
    let food = w.create_item(ItemKind::Meal, 1, ItemPlace::Carried(id), 0.6, "test");
    w.agents[i].needs.hunger = 0.04;
    w.agents[i].activity = Activity::Eating {
        item: food,
        ticks_left: 300,
    };
    // Place the next route check one tick into the meal. Eating needs 300
    // action ticks, while the path check runs every 200.
    w.meta.tick += 199;
    for _ in 0..305 {
        w.step();
        if w.agents[i].last_meal.is_some() {
            break;
        }
        assert_eq!(w.agents[i].pos, p, "the route check cut off the meal");
    }
    assert!(
        w.agents[i].last_meal.is_some(),
        "the leaver never finished eating"
    );
    assert!(w.agents[i].needs.hunger > 0.04);
    assert!(!w.items.iter().any(|it| it.id == food));
    assert!(w.agents[i].alive && w.agents[i].leaving);
    walk_out(&mut w, id);
}

#[test]
fn active_food_water_and_rest_actions_are_not_replaced_by_an_exit_route() {
    use hf_sim::{ids::ItemId, mind::Activity};

    let (mut w, idx) = leavers(4107, 1);
    let i = idx[0];
    let p = w.agents[i].pos;
    let water = Activity::Drinking {
        ticks_left: 200,
        back: None,
        source: None,
    };
    let actions = [
        Activity::Eating {
            item: ItemId(42),
            ticks_left: 300,
        },
        Activity::Going {
            to: p,
            then: Box::new(water.clone()),
        },
        water,
        Activity::Foraging {
            plant: p,
            ticks_left: 400,
        },
        Activity::Sleeping {
            bed: None,
            until: w.meta.tick + TICKS_PER_HOUR,
        },
        // Lying hurt where they fell: nobody walks out on that (#198).
        Activity::Down {
            until: w.meta.tick + TICKS_PER_HOUR,
        },
    ];
    for activity in actions {
        w.agents[i].activity = activity.clone();
        w.agents[i].stuck_leaving = 9;
        departure_check(&mut w);
        assert!(w.agents[i].leaving);
        assert_eq!(w.agents[i].activity, activity);
        assert_eq!(w.agents[i].stuck_leaving, 9);
        assert!(w.agents[i].path.is_empty());
    }
}

#[test]
fn a_critical_adult_at_the_edge_waits_for_the_departure_poll() {
    use hf_sim::{
        items::{ItemKind, ItemPlace},
        mind::{knowledge::Known, Activity},
    };
    let (mut w, idx) = leavers(4108, 2);
    let adult = idx[0];
    let child = idx[1];
    let adult_id = w.agents[adult].id;
    let child_id = w.agents[child].id;
    let edge = TilePos::new(30, 2, 2);
    let food_at = TilePos::new(30, 4, 2);
    w.meta.tick += 165;
    w.agents[adult].children.push(child_id);
    w.agents[child].born = w.meta.tick as i64 - 8 * TICKS_PER_YEAR as i64;
    assert!(w.agents[adult].of_age(w.meta.tick));
    assert!(!w.agents[child].of_age(w.meta.tick));
    let tick = w.meta.tick;
    let meal = w.create_item(ItemKind::Meal, 2, ItemPlace::Ground(food_at), 0.6, "test");
    for i in [adult, child] {
        w.agents[i].pos = edge;
        w.agents[i].activity = Activity::Idle;
        w.agents[i].idle_ticks = 0;
        w.agents[i].needs.hunger = 0.01;
        w.agents[i]
            .knowledge
            .note(Known::Item(meal), food_at, tick, ItemKind::Meal as u16);
    }
    hf_sim::systems::decide::step(&mut w);
    assert_eq!(
        w.agents[adult].activity,
        Activity::Idle,
        "the adult was sent back inland"
    );
    assert!(w.agents[adult].path.is_empty());
    assert_ne!(
        w.agents[child].activity,
        Activity::Idle,
        "children must be able to meet needs while waiting for kin"
    );
    assert_eq!(
        left_on(&w, adult_id),
        None,
        "no new departure path outside the existing poll"
    );
    w.meta.tick += 35;
    hf_sim::systems::society::step(&mut w);
    assert_eq!(left_on(&w, adult_id), Some(w.meta.tick));
}

/// W1335 (#1844): the pull to turn back is weighed, not counted. Same leaver, same number of
/// shut doors, one thing changed.
fn pull(change: impl Fn(&mut World, usize)) -> f32 {
    let (mut w, idx) = leavers(4110, 2);
    let i = idx[0];
    let other = w.agents[idx[1]].id;
    w.agents[i].relationships.clear();
    w.agents[i].relate(other, 0.0, 0.0, 0);
    w.agents[i].stuck_leaving = 40;
    change(&mut w, i);
    hf_sim::systems::society::turn_back_chance(&w, i)
}

#[test]
fn a_leaver_with_little_reason_to_go_turns_back_sooner_than_one_driven_out() {
    let other = |w: &World| w.agents[1].id;
    let warm = pull(|w, i| {
        let o = other(w);
        w.agents[i].relate(o, 0.9, 0.5, 0);
    });
    let driven = pull(|w, i| {
        let o = other(w);
        w.agents[i].relate(o, -0.9, 0.5, 0);
    });
    assert!(warm > driven * 1.5, "warm {warm} vs driven out {driven}");
}

#[test]
fn hunger_and_cold_make_turning_back_likelier_and_so_do_more_shut_doors() {
    let fed = pull(|_, _| {});
    let hungry = pull(|w, i| w.agents[i].needs.hunger = 0.2);
    let cold = pull(|w, i| w.agents[i].needs.warmth = 0.2);
    assert!(hungry > fed && cold > fed, "{fed} {hungry} {cold}");
    let more = pull(|w, i| w.agents[i].stuck_leaving = 120);
    assert!(more > fed, "{more} vs {fed}");
    let none = pull(|w, i| w.agents[i].stuck_leaving = 0);
    assert_eq!(none, 0.0, "no failed try, no pull");
}

#[test]
fn a_blocked_leaver_who_turned_back_is_alive_and_has_not_left() {
    let (mut w, idx) = leavers(4111, 1);
    for y in 26..=34 {
        for x in 26..=34 {
            if x == 26 || x == 34 || y == 26 || y == 34 {
                for z in 2..=3 {
                    w.grid.set(TilePos::new(x, y, z), water_tile());
                }
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    let id = w.agents[idx[0]].id;
    for _ in 0..TICKS_PER_DAY * 2 {
        w.step();
        assert!(!w
            .last_events
            .iter()
            .any(|e| matches!(e.kind, EventKind::Left { agent } if agent == id)));
    }
    let a = w.agents.iter().find(|a| a.id == id).unwrap();
    assert!(a.alive && !a.leaving);
}
