//! #1861: a Sow order on a field tile that something has since grown on gives way to the
//! ordinary clearing job at the next planning pass, instead of standing for ever as an order
//! nobody can plan. Bare ground waiting for seed keeps its Sow, and an order a worker holds is
//! theirs to finish.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::ItemPlace,
    mind::Known,
    plants::{Gives, Plant, PlantKind},
    systems::settlement,
    work::{planner, DesignationKind as K, ResKey},
    world::gen::GenParams,
    world::{Material, Tile},
    World,
};

/// A settler and one field tile, planned once at nine hours so the tile has its Sow, which is
/// the only order on it.
fn yard(seed: u64) -> (World, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let home = TilePos::new(30, 29, 2);
    let at = home.offset(8, 5, 0);
    let who = w.spawn_agent(Species::Person, home);
    let cid = w.found_community(home);
    w.agents[0].community = Some(cid);
    w.communities[0].members.push(who);
    w.communities[0].field_tiles.push(at);
    w.meta.tick = 9600;
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.ensure_nav();
    settlement::step(&mut w);
    let on: Vec<_> = w.designations.iter().filter(|d| d.pos == at).collect();
    assert_eq!(on.len(), 1, "one order on the tile");
    assert_eq!(on[0].kind, K::Sow, "the bare plot is waiting for seed");
    (w, at)
}

/// The next planning pass, an hour on.
fn next_pass(w: &mut World) {
    w.meta.tick = w.meta.tick.div_ceil(1200) * 1200 + 1200;
    settlement::step(w);
}

fn orders_on(w: &World, at: TilePos) -> Vec<(hf_sim::work::DesignationId, K)> {
    w.designations
        .iter()
        .filter(|d| d.pos == at && !d.done)
        .map(|d| (d.id, d.kind))
        .collect()
}

#[test]
fn a_thistle_that_sprouts_under_a_waiting_sow_is_cleared_not_waited_on() {
    for seed in [433, 1, 3, 7] {
        let (mut w, at) = yard(seed);
        w.plants.push(Plant::new(at, PlantKind::Thistle, 0.2, 1));
        next_pass(&mut w);
        let on = orders_on(&w, at);
        assert_eq!(on.len(), 1, "seed {seed}: exactly one order: {on:?}");
        assert_eq!(on[0].1, K::Uproot, "seed {seed}: the plot is cleared");
        let who = w.agents[0].id;
        let d = w.designations.iter().find(|d| d.id == on[0].0).unwrap();
        assert!(
            planner::plan_for(&w, who, d).is_some(),
            "seed {seed}: a worker can take it up"
        );
        assert!(
            w.plants.iter().any(|p| p.alive && p.pos == at),
            "the plant is left for the worker"
        );
        // And it does not come back as a Sow while the plant stands.
        next_pass(&mut w);
        assert_eq!(orders_on(&w, at).len(), 1);
        assert!(orders_on(&w, at).iter().all(|(_, k)| *k == K::Uproot));
    }
}

#[test]
fn whatever_grows_there_the_plot_is_cleared_for_what_it_is() {
    for (kind, want) in [
        (PlantKind::BerryBush, K::Uproot),
        (PlantKind::Tree, K::Chop),
    ] {
        let (mut w, at) = yard(433);
        w.plants.push(Plant::new(at, kind, 0.3, 2));
        next_pass(&mut w);
        let on = orders_on(&w, at);
        assert_eq!(on.len(), 1, "{kind:?}: {on:?}");
        assert_eq!(on[0].1, want, "{kind:?}");
    }
}

#[test]
fn bare_ground_waiting_for_seed_keeps_its_sow() {
    let (mut w, at) = yard(433);
    let before = orders_on(&w, at);
    next_pass(&mut w);
    next_pass(&mut w);
    assert_eq!(orders_on(&w, at), before, "the same order, not reposted");
}

#[test]
fn a_sow_a_worker_holds_is_left_alone() {
    // The order held, or its plot held, by someone partway through it.
    for hold in ["order", "plot"] {
        let (mut w, at) = yard(433);
        let who = w.agents[0].id;
        let id = orders_on(&w, at)[0].0;
        let key = match hold {
            "order" => ResKey::Designation(id),
            _ => ResKey::Plant(at),
        };
        assert!(w.reservations.acquire_all(who, &[key], w.meta.tick + 4800));
        w.plants.push(Plant::new(at, PlantKind::Thistle, 0.2, 1));
        next_pass(&mut w);
        assert_eq!(
            orders_on(&w, at),
            vec![(id, K::Sow)],
            "held {hold}: not taken from them"
        );
    }
}

#[test]
fn a_plant_that_was_there_first_gets_the_clearing_job_and_no_sow() {
    // The reverse arrival order: the thistle first, the order second.
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let home = TilePos::new(30, 29, 2);
    let at = home.offset(8, 5, 0);
    let who = w.spawn_agent(Species::Person, home);
    let cid = w.found_community(home);
    w.agents[0].community = Some(cid);
    w.communities[0].members.push(who);
    w.communities[0].field_tiles.push(at);
    w.plants.push(Plant::new(at, PlantKind::Thistle, 0.2, 1));
    w.meta.tick = 9600;
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.ensure_nav();
    settlement::step(&mut w);
    let on = orders_on(&w, at);
    assert_eq!(on.len(), 1, "{on:?}");
    assert_eq!(on[0].1, K::Uproot);
}

/// The plot's ground turned to `ground`, and the settler given a lot of the seed the plot would
/// take, known to them, so that only the ground decides whether the order can be worked.
fn change_ground(w: &mut World, at: TilePos, ground: Material) {
    let home = w.agents[0].pos;
    w.grid.set(at.offset(0, 0, -1), Tile::solid(ground));
    let Gives::Crop(kind, _) = hf_sim::systems::plants::crop_for(w, at).lore().gives else {
        panic!("the plot grows a crop");
    };
    let id = w.create_item(kind, 3, ItemPlace::Ground(home), 0.6, "seed lot");
    let tick = w.meta.tick;
    w.agents[0]
        .knowledge
        .note(Known::Item(id), home, tick, kind as u16);
    w.rebuild_caches();
    w.ensure_nav();
}

/// What stands on the plot after three planning passes: whether a Sow is waiting, and whether a
/// settler could be given a job for it.
fn waiting_sow(w: &mut World, at: TilePos) -> (bool, bool) {
    let who = w.agents[0].id;
    for _ in 0..3 {
        next_pass(w);
    }
    let d = w
        .designations
        .iter()
        .find(|d| !d.done && d.pos == at && d.kind == K::Sow);
    (
        d.is_some(),
        d.is_some_and(|d| planner::plan_for(w, who, d).is_some()),
    )
}

/// #1611: a Sow order whose ground has since turned to rock is let go at the next pass, as one
/// the planner can no longer plan always is; on soil it stays and can be planned.
#[test]
fn a_waiting_sow_on_ground_that_turned_to_rock_is_let_go() {
    let mut results = vec![];
    for ground in [Material::SOIL, Material::GRANITE] {
        let (mut w, at) = yard(433);
        change_ground(&mut w, at, ground);
        results.push(waiting_sow(&mut w, at));
    }
    assert_eq!(results, [(true, true), (false, false)]);
}

/// A field plot on rock from the start is not posted a Sow either, pass after pass.
#[test]
fn a_plot_on_rock_is_not_posted_a_sow() {
    let (mut w, at) = yard(433);
    w.designations.retain(|d| d.pos != at);
    change_ground(&mut w, at, Material::GRANITE);
    assert_eq!(waiting_sow(&mut w, at), (false, false));
    assert!(
        orders_on(&w, at).is_empty(),
        "nothing posted: {:?}",
        orders_on(&w, at)
    );
}

/// The order a worker holds, or on a plot a worker holds, is theirs to finish whatever the ground
/// has become: the work itself turns it away.
#[test]
fn a_sow_a_worker_holds_is_left_alone_on_ground_that_turned_to_rock() {
    for hold in ["order", "plot"] {
        let (mut w, at) = yard(433);
        let who = w.agents[0].id;
        let id = orders_on(&w, at)[0].0;
        let key = match hold {
            "order" => ResKey::Designation(id),
            _ => ResKey::Plant(at),
        };
        assert!(w.reservations.acquire_all(who, &[key], w.meta.tick + 4800));
        change_ground(&mut w, at, Material::GRANITE);
        next_pass(&mut w);
        assert_eq!(
            orders_on(&w, at),
            vec![(id, K::Sow)],
            "held {hold}: not taken from them"
        );
    }
}
