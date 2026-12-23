//! A hungry person who walks to a remembered meal site and finds it bare remembers that, and
//! does not keep walking between bare sites (#1950).
use hf_sim::{
    agents::Species,
    ids::TilePos,
    mind::{MemKind, Subject},
    policy::DecisionPolicy,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::gen::GenParams,
    World,
};

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn world() -> World {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30);
    w.rebuild_caches();
    w.weather.temperature_c = 22.0;
    w.ensure_nav();
    w.spawn_agent(Species::Person, at(30));
    let tick = w.meta.tick;
    let a = &mut w.agents[0];
    a.needs.rest = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    for x in [30, 40] {
        a.remember(tick, MemKind::Meal, Subject::Place(at(x)), 0.8, 0.6, None);
    }
    w
}

/// Times they set out for exactly one of the two remembered sites.
fn set_outs(w: &mut World, ticks: u32) -> u32 {
    let (mut n, mut last) = (0, None);
    for _ in 0..ticks {
        w.agents[0].needs.hunger = 0.1;
        w.step();
        let to = match &w.agents[0].activity {
            hf_sim::mind::Activity::Going { to, .. } if *to == at(30) || *to == at(40) => Some(*to),
            _ => None,
        };
        if to.is_some() && to != last {
            n += 1;
        }
        last = to;
    }
    n
}

#[test]
fn two_bare_remembered_sites_do_not_draw_them_back_and_forth() {
    let mut w = world();
    let trips = set_outs(&mut w, 6000);
    assert!(trips <= 1, "set out for a bare site {trips} times");
    assert!(
        w.agents[0]
            .empty_meal_sites
            .iter()
            .any(|(p, _)| *p == at(40)),
        "they remember the far site bare"
    );
}

#[test]
fn the_memory_is_their_own() {
    let mut w = world();
    set_outs(&mut w, 300);
    assert!(!w.agents[0].empty_meal_sites.is_empty());
    w.spawn_agent(Species::Person, at(30));
    assert!(w.agents[1].empty_meal_sites.is_empty(), "not shared");
}
