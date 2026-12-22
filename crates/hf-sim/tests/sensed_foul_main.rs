use hf_sim::{
    floods,
    ids::TilePos,
    mind::{Activity, Known},
    world::{gen::GenParams, Material, Shape, Tile, TileFlags},
    World,
};
fn scene(remote: TilePos) -> (World, usize, TilePos, TilePos, Tile) {
    let mut w = World::generate(4551, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    w.weather.temperature_c = 15.0;
    let foul = TilePos::new(20, 20, 2);
    let stand = TilePos::new(20, 21, 2);
    let dry = w.grid.get(remote);
    let tile = Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER),
    };
    w.grid.set(foul, tile);
    w.grid.set(remote, tile);
    w.rebuild_caches();
    floods::survey(&mut w);
    w.ensure_nav();
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].pos = stand;
    w.agents[i].knowledge.map.clear();
    w.agents[i].needs.thirst = 0.4;
    w.agents[i].knowledge.note(
        Known::Water(foul),
        foul,
        w.meta.tick,
        floods::TAG_WATER_FOUL,
    );
    w.agents[i].knowledge.note(
        Known::Water(remote),
        remote,
        w.meta.tick,
        floods::TAG_WATER_FRESH,
    );
    w.waters.foul.insert(foul, 24);
    (w, i, stand, remote, dry)
}
#[test]
fn sensed_foul_component_notes_are_bounded_and_deterministic() {
    let (mut a, i, _, _, _) = scene(TilePos::new(40, 40, 2));
    a.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR;
    let tile = a.grid.get(TilePos::new(20, 20, 2));
    for x in [17, 19, 21, 23] {
        for y in [18, 20, 22, 24] {
            let p = TilePos::new(x, y, 2);
            a.grid.set(p, tile);
            a.waters.foul.insert(p, 24);
        }
    }
    a.rebuild_caches();
    a.weather.temperature_c = 15.0;
    floods::survey(&mut a);
    a.ensure_nav();
    a.agents[i].knowledge.map.clear();
    let mut b = a.clone();
    for n in 0..20 {
        a.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR + n;
        b.meta.tick = a.meta.tick;
        hf_sim::systems::perceive::step(&mut a);
        hf_sim::systems::perceive::step(&mut b);
    }
    let count = a.agents[i]
        .knowledge
        .iter_kind(|k| matches!(k, Known::Water(_)))
        .filter(|(_, v)| v.tag == floods::TAG_WATER_FOUL)
        .count();
    println!("foul_observations={count}");
    assert!(
        (2..=9).contains(&count),
        "one look must retain separate patches without unbounded notes"
    );
    assert_eq!(
        format!("{:?}", a.agents[i].knowledge.map),
        format!("{:?}", b.agents[i].knowledge.map)
    );
}

#[test]
fn all_nine_intended_shores_are_reinspected() {
    let (mut w, i, stand, _, _) = scene(TilePos::new(40, 40, 2));
    let tile = w.grid.get(TilePos::new(20, 20, 2));
    w.agents[i].knowledge.map.clear();
    let mut shores = Vec::new();
    for dy in -1..=1 {
        for dx in -1..=1 {
            let p = stand.offset(dx, dy, 0);
            w.grid.set(p, tile);
            w.waters.foul.insert(p, 24);
            w.agents[i]
                .knowledge
                .note(Known::Water(p), p, 0, floods::TAG_WATER_FRESH);
            shores.push(p);
        }
    }
    w.rebuild_caches();
    w.weather.temperature_c = 15.0;
    floods::survey(&mut w);
    w.ensure_nav();
    w.agents[i].set_activity(Activity::Drinking {
        ticks_left: 40,
        back: None,
        source: None,
    });
    for n in 0..20 {
        w.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR + n;
        hf_sim::systems::perceive::step(&mut w);
    }
    for p in shores {
        assert_eq!(
            w.agents[i].knowledge.get(Known::Water(p)).unwrap().tag,
            floods::TAG_WATER_FOUL,
            "missed intended {p:?}"
        );
    }
}

#[test]
fn crowded_intended_and_unrelated_notes_respect_full_memory_budget() {
    use hf_sim::ids::StructureId;
    use hf_sim::mind::knowledge::CAP;
    let (mut w, i, stand, _, _) = scene(TilePos::new(40, 40, 2));
    let tile = w.grid.get(TilePos::new(20, 20, 2));
    w.agents[i].knowledge.map.clear();
    let mut intended = Vec::new();
    for dy in -1..=1 {
        for dx in -1..=1 {
            let p = stand.offset(dx, dy, 0);
            w.grid.set(p, tile);
            w.waters.foul.insert(p, 24);
            w.agents[i]
                .knowledge
                .note(Known::Water(p), p, 100, floods::TAG_WATER_FRESH);
            intended.push(p);
        }
    }
    let mut others = Vec::new();
    for y in [17, 19, 23, 25] {
        for x in [16, 18, 22, 24] {
            let p = TilePos::new(x, y, 2);
            w.grid.set(p, tile);
            w.waters.foul.insert(p, 24);
            others.push(p);
        }
    }
    for n in 0..(CAP - 9) {
        w.agents[i].knowledge.note(
            Known::Structure(StructureId(n as u32)),
            TilePos::new(1000, 1000, 2),
            n as u64,
            0,
        );
    }
    assert_eq!(w.agents[i].knowledge.map.len(), CAP);
    w.rebuild_caches();
    w.weather.temperature_c = 15.0;
    floods::survey(&mut w);
    w.ensure_nav();
    w.agents[i].set_activity(Activity::Drinking {
        ticks_left: 40,
        back: None,
        source: None,
    });
    for n in 0..20 {
        w.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR + n;
        hf_sim::systems::perceive::step(&mut w);
    }
    for p in intended {
        assert_eq!(
            w.agents[i].knowledge.get(Known::Water(p)).unwrap().tag,
            floods::TAG_WATER_FOUL,
            "missed {p:?}"
        );
    }
    let count = others
        .iter()
        .filter(|p| {
            w.agents[i]
                .knowledge
                .get(Known::Water(**p))
                .is_some_and(|b| b.tag == floods::TAG_WATER_FOUL)
        })
        .count();
    println!(
        "unrelated={count} memory={}",
        w.agents[i].knowledge.map.len()
    );
    assert_eq!(count, 8, "eight separately sensed other components");
    assert_eq!(
        w.agents[i].knowledge.map.len(),
        CAP,
        "global budget retained"
    );
}
#[test]
fn same_sensed_grid_produces_same_notes_despite_unseen_body_mapping() {
    let first = TilePos::new(23, 21, 2);
    let second = TilePos::new(25, 21, 2);
    let (mut separate, i, stand, _, _) = scene(first);
    separate.grid.set(second, separate.grid.get(first));
    // A clear day, on purpose: these tests are about sensed foul water and body
    // mapping, not the sky (#1741 made the sky part of the sight range, and the
    // unforced seed sky leaves the five-tile water short).
    let clear_day = hf_sim::systems::weather::Weather {
        sky: hf_sim::systems::weather::Sky::Clear,
        daylight: 1.0,
        ..Default::default()
    };
    separate.force_weather = Some(clear_day);
    separate.weather = clear_day;
    separate.rebuild_caches();
    separate.weather.temperature_c = 15.0;
    floods::survey(&mut separate);
    separate.ensure_nav();
    separate.agents[i].knowledge.map.clear();
    separate.waters.foul.insert(first, 24);
    separate.waters.foul.insert(second, 24);
    let ia = separate
        .waters
        .bodies
        .iter()
        .position(|b| b.tiles.contains(&first))
        .unwrap();
    let ib = separate
        .waters
        .bodies
        .iter()
        .position(|b| b.tiles.contains(&second))
        .unwrap();
    assert_ne!(ia, ib);
    assert!(hf_sim::mind::perception::line_of_sight(
        &separate.grid,
        stand,
        first
    ));
    assert!(hf_sim::mind::perception::line_of_sight(
        &separate.grid,
        stand,
        second
    ));
    let mut grouped = separate.clone();
    grouped.waters.bodies[ib].tiles.retain(|p| *p != second);
    grouped.waters.bodies[ib].shore.retain(|p| *p != second);
    grouped.waters.bodies[ia].tiles.push(second);
    grouped.waters.bodies[ia].shore.push(second);
    assert_eq!(
        rmp_serde::to_vec_named(&grouped.grid).unwrap(),
        rmp_serde::to_vec_named(&separate.grid).unwrap()
    );
    for n in 0..20 {
        separate.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR + n;
        grouped.meta.tick = separate.meta.tick;
        hf_sim::systems::perceive::step(&mut separate);
        hf_sim::systems::perceive::step(&mut grouped);
    }
    let notes = |w: &World| {
        [first, second].map(|p| w.agents[i].knowledge.get(Known::Water(p)).map(|b| b.tag))
    };
    assert_eq!(notes(&separate), notes(&grouped));
    assert_eq!(notes(&separate), [Some(floods::TAG_WATER_FOUL); 2]);
}

#[test]
fn quality_preserving_hidden_mapping_controls_full_knowledge_and_decision() {
    let first = TilePos::new(23, 21, 2);
    let second = TilePos::new(25, 21, 2);
    let (mut separate, i, stand, _, _) = scene(first);
    separate.grid.set(second, separate.grid.get(first));
    // A clear day, on purpose: these tests are about sensed foul water and body
    // mapping, not the sky (#1741 made the sky part of the sight range, and the
    // unforced seed sky leaves the five-tile water short).
    let clear_day = hf_sim::systems::weather::Weather {
        sky: hf_sim::systems::weather::Sky::Clear,
        daylight: 1.0,
        ..Default::default()
    };
    separate.force_weather = Some(clear_day);
    separate.weather = clear_day;
    separate.rebuild_caches();
    separate.weather.temperature_c = 15.0;
    floods::survey(&mut separate);
    separate.ensure_nav();
    separate.agents[i].knowledge.map.clear();
    separate.waters.foul.insert(first, 24);
    separate.waters.foul.insert(second, 24);
    let ia = separate
        .waters
        .bodies
        .iter()
        .position(|b| b.tiles.contains(&first))
        .unwrap();
    let ib = separate
        .waters
        .bodies
        .iter()
        .position(|b| b.tiles.contains(&second))
        .unwrap();
    assert_ne!(ia, ib);
    separate.waters.bodies[ia].quality = floods::WaterQuality::Fresh;
    separate.waters.bodies[ib].quality = floods::WaterQuality::Fresh;
    let sight =
        hf_sim::systems::perceive::sight_radius(&separate, &separate.agents[i], separate.tick());
    for p in [first, second] {
        assert!(
            (p.x - stand.x).abs().max((p.y - stand.y).abs()) <= sight,
            "water is within actual sight radius"
        );
    }
    assert!(hf_sim::mind::perception::line_of_sight(
        &separate.grid,
        stand,
        first
    ));
    assert!(hf_sim::mind::perception::line_of_sight(
        &separate.grid,
        stand,
        second
    ));
    let mut grouped = separate.clone();
    grouped.waters.bodies[ib].tiles.retain(|p| *p != second);
    grouped.waters.bodies[ib].shore.retain(|p| *p != second);
    grouped.waters.bodies[ia].tiles.push(second);
    grouped.waters.bodies[ia].shore.push(second);
    for p in [first, second] {
        assert_eq!(
            floods::quality(&separate, p),
            floods::quality(&grouped, p),
            "physical quality at each compared tile remains equal"
        );
    }
    assert_eq!(
        rmp_serde::to_vec_named(&grouped.grid).unwrap(),
        rmp_serde::to_vec_named(&separate.grid).unwrap()
    );
    for n in 0..20 {
        separate.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR + n;
        grouped.meta.tick = separate.meta.tick;
        hf_sim::systems::perceive::step(&mut separate);
        hf_sim::systems::perceive::step(&mut grouped);
    }
    let notes = |w: &World| {
        [first, second].map(|p| w.agents[i].knowledge.get(Known::Water(p)).map(|b| b.tag))
    };
    assert_eq!(notes(&separate), notes(&grouped));
    assert_eq!(notes(&separate), [Some(floods::TAG_WATER_FOUL); 2]);
    assert_eq!(
        rmp_serde::to_vec_named(&separate.agents[i].knowledge).unwrap(),
        rmp_serde::to_vec_named(&grouped.agents[i].knowledge).unwrap(),
        "complete personally stored knowledge"
    );
    assert_eq!(
        hf_sim::water::spots(&separate, stand, 60),
        hf_sim::water::spots(&grouped, stand, 60),
        "physical options remain equal"
    );
    let choice =
        |w: &World| hf_sim::water::nearest_knowing(w, i, stand, 60, &w.agents[i].knowledge, true);
    let a = choice(&separate);
    let b = choice(&grouped);
    assert!(a.is_some(), "paired decision must have a selectable option");
    assert_eq!(a, b, "hidden provenance alone should not change a decision");
}

fn set_senses(w: &mut World, i: usize, sight: u8, smell: u8) {
    let mut definition = w.agents[i].species_def().clone();
    definition.senses.sight = sight;
    definition.senses.dark_sight = 3;
    definition.senses.smell = smell;
    w.agents[i].kind = Some(Box::leak(Box::new(definition)));
}

#[test]
fn keen_sight_is_clamped_for_water_scan_at_map_edge() {
    let (mut w, i, _, _, _) = scene(TilePos::new(40, 40, 2));
    let pos = TilePos::new(2, 2, 2);
    w.agents[i].pos = pos;
    w.agents[i].knowledge.map.clear();
    set_senses(&mut w, i, 3, 0);
    assert!(w.agents[i].species_def().sight_radius(1.0) > 6);
    let tile = w.grid.get(TilePos::new(20, 20, 2));
    let first = pos.offset(4, 0, 0);
    let second = pos.offset(0, 4, 0);
    for p in [first, second] {
        w.grid.set(p, tile);
        w.waters.foul.insert(p, 24);
    }
    w.rebuild_caches();
    w.weather.temperature_c = 15.0;
    floods::survey(&mut w);
    w.ensure_nav();
    for n in 0..20 {
        w.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR + n;
        hf_sim::systems::perceive::step(&mut w);
    }
    for p in [first, second] {
        assert_eq!(
            w.agents[i].knowledge.get(Known::Water(p)).unwrap().tag,
            floods::TAG_WATER_FOUL
        );
    }
}

#[test]
fn blind_keen_nose_detects_only_foul_water_within_reach_through_wall() {
    let (mut w, i, _, _, _) = scene(TilePos::new(40, 40, 2));
    let pos = TilePos::new(30, 30, 2);
    w.agents[i].pos = pos;
    w.agents[i].knowledge.map.clear();
    set_senses(&mut w, i, 0, 3);
    assert_eq!(w.agents[i].species_def().smell_radius(), 9);
    let tile = w.grid.get(TilePos::new(20, 20, 2));
    let wall = Tile {
        material: Material::STONE_BLOCK,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    };
    for y in 20..=40 {
        w.grid.set(TilePos::new(32, y, 2), wall);
    }
    let near = pos.offset(8, 0, 0);
    let far_edge = pos.offset(9, 0, 0);
    let beyond = pos.offset(10, 0, 0);
    for p in [near, far_edge, beyond] {
        w.grid.set(p, tile);
        w.waters.foul.insert(p, 24);
    }
    w.rebuild_caches();
    w.weather.temperature_c = 15.0;
    floods::survey(&mut w);
    w.ensure_nav();
    assert!(!hf_sim::mind::perception::line_of_sight(&w.grid, pos, near));
    for n in 0..20 {
        w.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR + n;
        hf_sim::systems::perceive::step(&mut w);
    }
    assert_eq!(
        w.agents[i].knowledge.get(Known::Water(near)).unwrap().tag,
        floods::TAG_WATER_FOUL
    );
    assert!(w.agents[i].knowledge.get(Known::Water(beyond)).is_none());
    assert!(w.agents[i].learning.observations.is_empty());
}
