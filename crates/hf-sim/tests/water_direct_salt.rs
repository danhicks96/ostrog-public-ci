use hf_sim::{
    floods,
    ids::TilePos,
    mind::Known,
    water,
    world::{gen::GenParams, Material, Shape, Tile, TileFlags},
    World,
};
#[test]
fn directly_remembered_salt_is_not_downgraded_by_hidden_foul_provenance() {
    let mut w = World::generate(4551, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    w.weather.temperature_c = 15.0;
    let salt = TilePos::new(30, 30, 2);
    let actor = TilePos::new(30, 31, 2);
    let old_foul = TilePos::new(50, 50, 2);
    w.grid.set(
        salt,
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
    w.rebuild_caches();
    floods::survey(&mut w);
    w.waters.bodies.retain(|b| b.tiles.contains(&salt));
    assert_eq!(w.waters.bodies.len(), 1);
    w.waters.flood_of.clear();
    w.waters.left.clear();
    w.ensure_nav();
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].pos = actor;
    w.agents[i].knowledge.map.clear();
    let tick = w.tick();
    w.agents[i]
        .knowledge
        .note(Known::Water(salt), salt, tick, floods::TAG_WATER_SALT);
    w.agents[i].knowledge.note(
        Known::Water(old_foul),
        old_foul,
        tick,
        floods::TAG_WATER_FOUL,
    );
    let sight = hf_sim::systems::perceive::sight_radius(&w, &w.agents[i], w.tick());
    assert!(
        (old_foul.x - actor.x)
            .abs()
            .max((old_foul.y - actor.y).abs())
            > sight
    );
    let mut reverse = w.clone();
    reverse.agents[i].knowledge.map.clear();
    reverse.agents[i].knowledge.note(
        Known::Water(old_foul),
        old_foul,
        tick,
        floods::TAG_WATER_FOUL,
    );
    reverse.agents[i]
        .knowledge
        .note(Known::Water(salt), salt, tick, floods::TAG_WATER_SALT);
    assert_eq!(
        format!("{:?}", w.agents[i].knowledge),
        format!("{:?}", reverse.agents[i].knowledge)
    );
    let mut mapped = w.clone();
    mapped.waters.flood_of.insert(old_foul, 0);
    reverse.waters.flood_of.insert(old_foul, 0);
    assert_eq!(
        format!("{:?}", w.agents[i].knowledge),
        format!("{:?}", mapped.agents[i].knowledge)
    );
    assert_eq!(
        water::spots(&w, actor, 60),
        water::spots(&mapped, actor, 60)
    );
    let decide = |v: &World| water::nearest_knowing(v, i, actor, 60, &v.agents[i].knowledge, true);
    // Positive control: the exact same physically available source and actor,
    // with only the direct remembered quality changed to fresh, must be selected.
    let candidates = water::spots(&w, actor, 60);
    assert!(
        candidates.iter().any(|s| s.source == salt),
        "salt source must be enumerated"
    );
    let mut known_fresh = w.clone();
    known_fresh.agents[i]
        .knowledge
        .note(Known::Water(salt), salt, tick, floods::TAG_WATER_FRESH);
    let selected = decide(&known_fresh).expect("fresh direct-belief control must select water");
    assert_eq!(
        selected.source, salt,
        "positive control selects the exact tested source"
    );
    assert!(
        selected.stand == actor
            || known_fresh
                .nav
                .as_ref()
                .unwrap()
                .reach(actor, selected.stand),
        "the tested stand is reachable"
    );
    let a = decide(&w);
    let b = decide(&mapped);
    let c = decide(&reverse);
    assert_eq!(b, c, "insertion order must not change the decision");
    println!("unmapped={a:?} mapped={b:?} reversed={c:?}");
    assert!(
        a.is_none_or(|s| s.source != salt) && b.is_none_or(|s| s.source != salt),
        "directly remembered salt must not become drinkable because of unseen foul association"
    );
}

#[test]
fn visible_reinspection_replaces_stale_salt_with_fresh_or_foul() {
    for foul in [false, true] {
        let mut w = World::generate(4552, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        w.weather.temperature_c = 15.0;
        let p = TilePos::new(30, 30, 2);
        w.grid.set(
            p,
            Tile {
                material: Material::WATER,
                shape: Shape::Floor,
                flags: TileFlags(TileFlags::WATER),
            },
        );
        w.rebuild_caches();
        floods::survey(&mut w);
        w.waters.bodies.retain(|b| b.tiles.contains(&p));
        assert_eq!(w.waters.bodies.len(), 1);
        w.waters.bodies[0].quality = floods::WaterQuality::Fresh;
        w.ensure_nav();
        let id = w.found_party(1)[0];
        let i = w.agents.iter().position(|a| a.id == id).unwrap();
        w.agents[i].pos = TilePos::new(30, 31, 2);
        w.agents[i].knowledge.map.clear();
        w.agents[i]
            .knowledge
            .note(Known::Water(p), p, 0, floods::TAG_WATER_SALT);
        if foul {
            w.waters.foul.insert(p, 24);
        }
        assert_eq!(
            w.agents[i].knowledge.get(Known::Water(p)).unwrap().tag,
            floods::TAG_WATER_SALT
        );
        for n in 0..100 {
            w.meta.tick = 9 * hf_sim::time::TICKS_PER_HOUR + n;
            hf_sim::systems::perceive::step(&mut w);
        }
        let expected = if foul {
            floods::TAG_WATER_FOUL
        } else {
            floods::TAG_WATER_FRESH
        };
        assert_eq!(
            w.agents[i].knowledge.get(Known::Water(p)).unwrap().tag,
            expected,
            "actual sight must update old salt belief"
        );
        let selected =
            water::nearest_knowing(&w, i, w.agents[i].pos, 60, &w.agents[i].knowledge, true)
                .expect("updated fresh or desperate foul should remain selectable");
        assert_eq!(
            selected.source, p,
            "the selected source is the one actually reexamined"
        );
        assert!(
            selected.stand == w.agents[i].pos
                || w.nav
                    .as_ref()
                    .unwrap()
                    .reach(w.agents[i].pos, selected.stand)
        );
    }
}
