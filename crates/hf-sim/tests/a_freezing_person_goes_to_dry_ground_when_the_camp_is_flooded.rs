//! FROZE-3: on seed 5 the camp lay in a flood's way and its one hearth was out; a person out on
//! dry ground at warmth nothing had the walk back to camp thrown out as "in the flood's way"
//! and loitered until they froze. Now they weigh the nearest dry ground round the camp, where
//! the others will have gone, and it is on offer.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    policy::DecisionPolicy,
    systems::{decide, hazards},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::gen::GenParams,
    World,
};

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

type Option3 = (String, Option<&'static str>, f32);

fn scene(flooded: bool) -> (World, Vec<Option3>) {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30, 30);
    w.rebuild_caches();
    w.weather.temperature_c = -5.0;
    w.ensure_nav();
    let me = w.spawn_agent(Species::Person, at(30, 56));
    let a = &mut w.agents[0];
    a.traits.list.clear();
    a.needs.rest = 1.0;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 0.02;
    let home = at(30, 30);
    let cid = w.found_community(home);
    w.join_community(me, cid);
    if flooded {
        for dx in -12..=12 {
            for dy in -12..=12 {
                w.waters.full.insert(home.offset(dx, dy, 0));
            }
        }
        assert!(hazards::in_floods_way(&w, home));
    }
    w.trace_why(Some(me));
    decide::step(&mut w);
    let c = w.why.as_ref().unwrap().latest().unwrap().clone();
    let opts = c
        .options
        .iter()
        .map(|o| (o.cycle.to_string(), o.rejected, o.score))
        .collect();
    (w, opts)
}

#[test]
fn a_freezing_person_with_the_camp_flooded_still_has_a_walk_to_dry_ground() {
    let (_, opts) = scene(true);
    let walk: Vec<_> = opts
        .iter()
        .filter(|(c, r, s)| c == "keep_together" && r.is_none() && *s >= 1.7)
        .collect();
    assert!(!walk.is_empty(), "no walk back offered: {opts:?}");
}
