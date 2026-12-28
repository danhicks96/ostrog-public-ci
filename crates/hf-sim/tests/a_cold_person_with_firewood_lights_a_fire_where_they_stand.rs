//! FROZE-3c slice 2: a person cold with no fire or roof to go to, carrying firewood and knowing
//! how to light it, weighs a small fire where they stand. With no firewood they have none.
//! (Template from FROZE-3: on seed 5 the camp lay in a flood's way and its one hearth was out; a person out on
//! dry ground at warmth nothing had the walk back to camp thrown out as "in the flood's way"
//! and loitered until they froze. Now they weigh the nearest dry ground round the camp, where
//! the others will have gone, and it is on offer.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    policy::DecisionPolicy,
    systems::decide,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::gen::GenParams,
    World,
};

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

type Opt = (String, Option<&'static str>, f32);

fn scene(pieces: u32, cook: f32) -> (World, Vec<Opt>) {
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
    a.skills.states[hf_sim::mind::Skill::Cooking as usize].level = cook;
    let home = at(30, 30);
    let cid = w.found_community(home);
    w.join_community(me, cid);
    if pieces > 0 {
        w.create_item(
            ItemKind::Firewood,
            pieces,
            ItemPlace::Carried(me),
            0.6,
            "test",
        );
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

fn fire_options(o: &[Opt]) -> usize {
    o.iter()
        .filter(|(c, r, _)| c == "keep_warm" && r.is_none())
        .count()
}

#[test]
fn a_cold_person_with_firewood_and_far_from_camp_weighs_a_fire_where_they_stand() {
    let (_, opts) = scene(3, 6.0);
    assert!(fire_options(&opts) >= 1, "no fire on offer: {opts:?}");
}

#[test]
fn with_no_firewood_there_is_no_fire_to_weigh() {
    let (_, opts) = scene(0, 6.0);
    assert_eq!(fire_options(&opts), 0, "{opts:?}");
}

#[test]
fn the_pieces_laid_are_used_up_and_the_fire_is_lit() {
    let (mut w, _) = scene(3, 9.0);
    for _ in 0..40 {
        decide::step(&mut w);
        w.meta.tick += 1;
    }
    let lit = w
        .structures
        .iter()
        .any(|s| s.kind == hf_sim::structures::StructureKind::Campfire);
    let left: u32 = w
        .items
        .iter()
        .filter(|it| it.kind == ItemKind::Firewood)
        .map(|it| it.count)
        .sum();
    // Either the fire was laid and the pieces gone, or it was not and they are all still held.
    assert!(
        (lit && left == 0) || (!lit && left == 3),
        "lit {lit}, pieces left {left}"
    );
    assert!(
        lit,
        "a skilled, freezing person with firewood never lit a fire"
    );
}
