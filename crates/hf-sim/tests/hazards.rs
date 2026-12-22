//! Phase 17 gates: a basin beside a lake fills in long rain and drains after; a grass fire
//! spreads and is put out with water from a well; cold without clothes hurts while a
//! clothed person indoors is fine.

use hf_sim::body::WoundKind;
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w
}

fn set_ground(w: &mut World, x: i32, y: i32, material: Material) {
    w.grid.set(
        TilePos::new(x, y, 1),
        Tile {
            material,
            shape: Shape::Wall,
            flags: TileFlags::NONE,
        },
    );
}

fn water(w: &mut World, x: i32, y: i32) {
    let mut t = w.grid.get(TilePos::new(x, y, 2));
    t.flags = TileFlags(t.flags.0 | TileFlags::WATER);
    w.grid.set(TilePos::new(x, y, 2), t);
}

#[test]
fn flood_fills_basin() {
    let mut w = meadow(1701);
    // A pond of shallow water and a soil basin beside it.
    for y in 20..26 {
        for x in 20..26 {
            water(&mut w, x, y);
        }
    }
    for y in 18..28 {
        for x in 26..34 {
            set_ground(&mut w, x, y, Material::SOIL);
        }
    }
    w.rebuild_caches();
    // Rain for a day and a half: the weather is seeded, so force it.
    let mut rose = false;
    let mut peak = 0usize;
    let mut wet = w.weather;
    wet.sky = hf_sim::systems::weather::Sky::Rain;
    wet.temperature_c = 12.0;
    w.force_weather = Some(wet);
    for h in 0..36 {
        for _ in 0..TICKS_PER_HOUR {
            w.step();
        }
        peak = peak.max(w.flooded.len());
        if w.last_events
            .iter()
            .any(|e| matches!(e.kind, EventKind::Flooded { .. }))
            || !w.flooded.is_empty()
        {
            rose = true;
        }
        let _ = h;
    }
    assert!(rose, "the water rose in the rain");
    assert!(peak >= 20, "the basin took water: {peak} tiles");
    assert!(
        w.grid.get(TilePos::new(27, 22, 2)).is_water(),
        "the tile beside the pond is under water"
    );
    // Then two dry days.
    wet.sky = hf_sim::systems::weather::Sky::Clear;
    w.force_weather = Some(wet);
    for _ in 0..48 {
        for _ in 0..TICKS_PER_HOUR {
            w.step();
        }
    }
    assert!(
        w.flooded.is_empty(),
        "the flood drew back: {} tiles still wet",
        w.flooded.len()
    );
    assert!(!w.grid.get(TilePos::new(27, 22, 2)).is_water());
    assert!(
        w.grid.get(TilePos::new(22, 22, 2)).is_water(),
        "the pond itself remains"
    );
}

#[test]
fn fire_spreads_and_is_put_out() {
    let mut w = meadow(1702);
    let ids = w.found_party(8);
    w.meta.autoplan = true;
    // Grass all round, a well near home, dry summer weather.
    for y in 10..50 {
        for x in 10..50 {
            set_ground(&mut w, x, y, Material::GRASS);
        }
    }
    let home = w.meta.founding_site;
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind: StructureKind::Well,
        pos: home.offset(3, 0, 0),
        material: Material::STONE_BLOCK,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
    w.meta.tick = 7 * TICKS_PER_DAY + TICKS_PER_HOUR * 12; // summer noon
    w.rebuild_caches();
    w.ensure_nav();
    let start = TilePos::new(40, 40, 2);
    assert!(w.ignite(start, "in a test"), "grass takes fire");
    let mut most = 1usize;
    let mut doused = 0;
    let mut out_at = None;
    let mut dry = w.weather;
    dry.sky = hf_sim::systems::weather::Sky::Clear;
    dry.temperature_c = 24.0;
    w.force_weather = Some(dry);
    for t in 0..TICKS_PER_DAY {
        w.step();
        most = most.max(w.fires.len());
        for e in &w.last_events {
            match &e.kind {
                // Nobody was sent: whoever fought it chose to, with what they knew.
                EventKind::Doused { agent, .. } | EventKind::BeatOut { agent, .. } => {
                    doused += 1;
                    assert!(ids.contains(agent));
                }
                EventKind::FireOut { .. } => out_at = Some(t),
                _ => {}
            }
        }
        if w.fires.is_empty() && t > 200 {
            break;
        }
    }
    // People who saw it may get to it before it spreads; that it spreads unchecked is
    // `fire_spreads_unchecked`.
    let _ = most;
    assert!(
        doused >= 1,
        "someone fought it, by water or by beating it out"
    );
    assert!(w.fires.is_empty(), "the fire is out");
    let _ = (out_at, start);
}

#[test]
fn cold_without_clothes_hurts() {
    let mut w = meadow(1703);
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    // Deep winter, nobody near a fire. One person is clothed and indoors on a wooden
    // floor; the other stands outside in rags.
    w.meta.tick = 16 * TICKS_PER_DAY + TICKS_PER_HOUR * 12;
    w.build_house(40, 40, 7, 6, 1, Material::WOOD, Material::WOOD);
    w.rebuild_caches();
    w.ensure_nav();
    let i_in = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let i_out = w.agents.iter().position(|a| a.id == ids[1]).unwrap();
    w.agents[i_in].pos = TilePos::new(43, 42, 2);
    w.agents[i_in].from = w.agents[i_in].pos;
    w.agents[i_in].clothes_wear = 1.0;
    w.agents[i_out].clothes_wear = 0.0;
    w.agents[i_out].pos = TilePos::new(10, 10, 2);
    w.agents[i_out].from = w.agents[i_out].pos;
    // Keep the outsider outside: no hearth exists and the home is far; they loiter.
    let mut cold = w.weather;
    cold.temperature_c = -8.0;
    cold.sky = hf_sim::systems::weather::Sky::Snow;
    w.force_weather = Some(cold);
    // A controlled exposure: both stay where they are put (hunger would otherwise send
    // the indoor one out to forage).
    let p_in = TilePos::new(43, 42, 2);
    let p_out = TilePos::new(10, 10, 2);
    // Eighteen hours of it: long enough for frostbite on someone in rags.
    for _ in 0..TICKS_PER_HOUR * 18 {
        for (j, p) in [(i_out, p_out), (i_in, p_in)] {
            w.agents[j].activity = hf_sim::mind::Activity::Loitering { ticks_left: 100 };
            w.agents[j].pos = p;
            w.agents[j].from = p;
            w.agents[j].path.clear();
            w.agents[j].needs.hunger = 0.9;
        }
        w.step();
    }
    let outside = &w.agents[i_out];
    let inside = &w.agents[i_in];
    assert!(
        outside.needs.warmth < 0.2,
        "warmth drained outside: {}",
        outside.needs.warmth
    );
    assert!(
        outside
            .body
            .wounds
            .iter()
            .any(|wd| wd.kind == WoundKind::Frostbite),
        "frostbite set in"
    );
    assert!(outside.thoughts.has(hf_sim::mind::ThoughtKind::Cold));
    assert!(
        inside.needs.warmth > 0.9,
        "indoors and clothed, warm: {}",
        inside.needs.warmth
    );
    assert!(inside.body.wounds.is_empty());
    let _ = ItemKind::Clothes;
}

#[test]
fn a_tree_shades_from_the_heat() {
    // OST-900: a person under a mature oak's canopy should bake less than one on open grass.
    let mut w = meadow(1728);
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    w.meta.tick = 7 * TICKS_PER_DAY + TICKS_PER_HOUR * 12; // summer midday
    let shaded_pos = TilePos::new(20, 20, 2);
    let open_pos = TilePos::new(40, 40, 2);
    w.plants.push(hf_sim::plants::Plant::new(
        shaded_pos,
        hf_sim::plants::PlantKind::Tree,
        1.0,
        0,
    ));
    w.rebuild_caches();
    let i_shaded = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let i_open = w.agents.iter().position(|a| a.id == ids[1]).unwrap();
    let mut hot = w.weather;
    hot.temperature_c = 38.0;
    hot.sky = hf_sim::systems::weather::Sky::Clear;
    w.force_weather = Some(hot);
    w.agents[i_shaded].needs.comfort = 1.0;
    w.agents[i_open].needs.comfort = 1.0;
    // `cold_step` fires once per game hour (hazards.rs: tick % TICKS_PER_HOUR == 300), so a
    // few hours outdoors is needed for the shade's effect to add up to a visible difference.
    for _ in 0..TICKS_PER_HOUR * 8 {
        for (j, p) in [(i_shaded, shaded_pos), (i_open, open_pos)] {
            w.agents[j].activity = hf_sim::mind::Activity::Loitering { ticks_left: 100 };
            w.agents[j].pos = p;
            w.agents[j].from = p;
            w.agents[j].path.clear();
            w.agents[j].needs.hunger = 0.9;
        }
        w.step();
    }
    let shaded = &w.agents[i_shaded];
    let open = &w.agents[i_open];
    assert!(
        shaded.needs.comfort >= open.needs.comfort + 0.1,
        "shaded comfort {} vs open comfort {}",
        shaded.needs.comfort,
        open.needs.comfort
    );
    assert!(
        !shaded.thoughts.has(hf_sim::mind::ThoughtKind::Hot),
        "the shaded one should not be marked Hot"
    );
    assert!(
        open.thoughts.has(hf_sim::mind::ThoughtKind::Hot),
        "the one on open ground should be marked Hot"
    );
}

#[test]
fn heat_is_noticed_as_heat() {
    // OST-472: dangerous heat leaves an observation a lesson could grow from, not just a
    // passing "hot" thought. One person bakes on open ground; the other is indoors.
    let mut w = meadow(1729);
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    w.meta.tick = 7 * TICKS_PER_DAY + TICKS_PER_HOUR * 12; // summer midday
    w.build_house(40, 40, 7, 6, 1, Material::WOOD, Material::WOOD);
    w.rebuild_caches();
    w.ensure_nav();
    let i_out = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let i_in = w.agents.iter().position(|a| a.id == ids[1]).unwrap();
    let p_out = TilePos::new(10, 10, 2);
    let p_in = TilePos::new(43, 42, 2);
    let mut hot = w.weather;
    hot.temperature_c = 38.0;
    hot.sky = hf_sim::systems::weather::Sky::Clear;
    w.force_weather = Some(hot);
    // One game hour: `cold_step` runs once in it.
    for _ in 0..TICKS_PER_HOUR {
        for (j, p) in [(i_out, p_out), (i_in, p_in)] {
            w.agents[j].activity = hf_sim::mind::Activity::Loitering { ticks_left: 100 };
            w.agents[j].pos = p;
            w.agents[j].from = p;
            w.agents[j].path.clear();
            w.agents[j].needs.hunger = 0.9;
        }
        w.step();
    }
    let heat = |i: usize| {
        w.agents[i]
            .learning
            .observations
            .iter()
            .filter(|o| o.kind == hf_sim::mind::ObservationKind::Heat)
            .copied()
            .collect::<Vec<_>>()
    };
    let out = heat(i_out);
    assert!(
        out.iter().any(|o| o.pos == p_out && o.strength > 0.0),
        "the one outdoors noticed the heat where they stood: {out:?}"
    );
    assert!(
        heat(i_in).is_empty(),
        "the one indoors noticed no heat: {:?}",
        heat(i_in)
    );
}

#[test]
fn fire_spreads_unchecked() {
    // Nobody on the map: a grass fire in a dry summer spreads until it runs out of grass.
    let mut w = meadow(1703);
    for y in 10..50 {
        for x in 10..50 {
            set_ground(&mut w, x, y, Material::GRASS);
        }
    }
    w.meta.tick = 7 * TICKS_PER_DAY + TICKS_PER_HOUR * 12;
    w.rebuild_caches();
    let mut dry = w.weather;
    dry.sky = hf_sim::systems::weather::Sky::Clear;
    dry.temperature_c = 24.0;
    w.force_weather = Some(dry);
    assert!(w.ignite(TilePos::new(30, 30, 2), "in a test"));
    let mut most = 0;
    for _ in 0..TICKS_PER_HOUR * 6 {
        w.step();
        most = most.max(w.fires.len());
    }
    assert!(most >= 5, "unchecked, it spread: {most} tiles at most");
    assert!(
        w.grid.get(TilePos::new(30, 30, 1)).material == Material::SOIL,
        "where it burned, the grass is gone"
    );
}

#[test]
fn nobody_forgets_where_home_s_fire_is() {
    // A memory full of berry bushes once pushed the only hearth out of everyone's mind and
    // they froze looking for it (C21, seed 5). Staged: a person far out of sight of the
    // community's hearth, their places full of bushes, still knows the hearth.
    let mut w = meadow(1704);
    let ids = w.found_party(1);
    w.meta.autoplan = false;
    let home = w.meta.founding_site;
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind: StructureKind::Hearth,
        pos: home.offset(2, 0, 0),
        material: Material::STONE_BLOCK,
        progress: 1.0,
        active: true,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
    w.rebuild_caches();
    w.ensure_nav();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let far = TilePos::new(58, 58, 2);
    for k in 0..400 {
        let p = TilePos::new(k % 60, k / 60, 2);
        w.agents[i]
            .knowledge
            .note(hf_sim::mind::knowledge::Known::FoodPlant(p), p, 1, 0);
    }
    w.agents[i]
        .knowledge
        .forget(hf_sim::mind::knowledge::Known::Structure(id));
    for _ in 0..hf_sim::systems::perceive::STRIPE * 2 {
        w.agents[i].pos = far;
        w.agents[i].from = far;
        w.step();
    }
    assert!(w.agents[i]
        .knowledge
        .get(hf_sim::mind::knowledge::Known::Structure(id))
        .is_some());
}

#[test]
fn the_day_is_warmest_in_the_afternoon_and_coldest_before_dawn() {
    // #256: the curve was upside down, so a winter noon was -9 C and its midnight +1 C.
    use hf_sim::systems::weather::Weather;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    let day = 40 * TICKS_PER_DAY;
    let at = |h: u64, m: u64| Weather::at(7, day + h * TICKS_PER_HOUR + m * 20).temperature_c;
    assert!(
        at(14, 24) > at(2, 24) + 8.0,
        "{} at 14:24, {} at 02:24",
        at(14, 24),
        at(2, 24)
    );
    assert!(at(12, 0) > at(0, 0), "noon warmer than midnight");
}

#[test]
fn a_fire_nearby_is_a_personal_problem() {
    use hf_sim::agents::Species;
    use hf_sim::body::{Part, PartState};
    use hf_sim::mind::{
        Activity, Evidence, ObservationKind, ProblemKind, ProblemStatus, ThoughtKind,
    };
    use hf_sim::systems::hazards::{self, Fire, FIRE_STEP};
    let mut w = meadow(191);
    let fire = TilePos::new(30, 30, 2);
    let start = w.meta.tick;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    // Forced, not just set: since #1741 the sight range reads the weather at the
    // tick itself, and the unforced seed sky leaves the six-tile observer short.
    // This test is about the fire, not the sky.
    w.force_weather = Some(hf_sim::systems::weather::Weather {
        sky: hf_sim::systems::weather::Sky::Clear,
        daylight: 1.0,
        ..Default::default()
    });
    w.fires.push(Fire {
        pos: fire,
        left: 1000,
        since: start,
    });
    let mut person = |p| {
        let id = w.spawn_agent(Species::Person, p);
        w.agents.iter().position(|a| a.id == id).unwrap()
    };
    let near = person(fire.offset(4, 0, 0));
    let edge = person(fire.offset(0, 6, 0));
    let far = person(fire.offset(10, 0, 0));
    let behind = person(fire.offset(-4, 0, 0));
    let sleeping = person(fire.offset(0, -4, 0));
    let blind = person(fire.offset(0, -3, 0));
    let below = person(fire.offset(1, 0, -1));
    w.agents[sleeping].activity = Activity::Sleeping {
        bed: None,
        until: start + TICKS_PER_HOUR,
    };
    for part in [Part::EYE_L, Part::EYE_R] {
        w.agents[blind].body.parts.insert(part, PartState::Lost);
    }
    w.grid.set(
        fire.offset(-2, 0, 0),
        Tile {
            material: Material::GRANITE,
            shape: Shape::Wall,
            flags: TileFlags::NONE,
        },
    );
    hazards::step(&mut w);
    for i in [near, edge, far, behind, sleeping, blind, below] {
        let a = &w.agents[i];
        let sees = i == near || i == edge;
        assert_eq!(a.thoughts.has(ThoughtKind::SawFire), sees, "observer {i}");
        let cues: Vec<_> = a
            .learning
            .observations
            .iter()
            .filter(|x| x.kind == ObservationKind::Fire)
            .collect();
        let problems: Vec<_> = a
            .problems
            .records
            .iter()
            .filter(|x| x.kind == ProblemKind::Fire)
            .collect();
        assert_eq!(cues.len(), usize::from(sees), "observer {i}");
        assert_eq!(problems.len(), usize::from(sees), "observer {i}");
        if sees {
            assert_eq!(
                (cues[0].pos, cues[0].evidence, cues[0].tick),
                (fire, Evidence::Direct, start)
            );
            assert_eq!(
                (problems[0].pos, problems[0].status, problems[0].evidence),
                (fire, ProblemStatus::Open, Evidence::Direct)
            );
            assert!(problems[0].attempts.is_empty() && problems[0].outcome.is_none());
        }
    }
    let id = w.agents[near]
        .problems
        .records
        .iter()
        .find(|p| p.kind == ProblemKind::Fire)
        .unwrap()
        .id;
    w.meta.tick += FIRE_STEP;
    w.agents[near].pos = fire.offset(3, 0, 0);
    w.agents[sleeping].activity = Activity::Idle;
    hazards::step(&mut w);
    let mut open = w.agents[near]
        .problems
        .records
        .iter()
        .filter(|p| p.kind == ProblemKind::Fire);
    let p = open.next().unwrap();
    assert_eq!((p.id, p.opened, p.last_seen), (id, start, w.meta.tick));
    assert!(open.next().is_none());
    assert_eq!(
        w.agents[near]
            .learning
            .observations
            .iter()
            .filter(|x| x.kind == ObservationKind::Fire)
            .count(),
        1
    );
    assert!(w.agents[sleeping]
        .problems
        .records
        .iter()
        .any(|p| p.kind == ProblemKind::Fire && p.opened == w.meta.tick));
}

#[test]
fn a_hidden_flame_does_not_displace_two_visible_ones() {
    use hf_sim::mind::{ObservationKind, ProblemKind};
    use hf_sim::systems::hazards::{self, Fire, FIRE_STEP};
    let mut w = meadow(191);
    let eye = TilePos::new(30, 30, 2);
    let id = w.spawn_agent(hf_sim::agents::Species::Person, eye);
    let blocked = eye.offset(-2, 0, 0);
    let other = eye.offset(0, 4, 0);
    let clear = eye.offset(4, 0, 0);
    let wall = Tile {
        material: Material::GRANITE,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    };
    w.grid.set(eye.offset(-1, 0, 0), wall);
    let start = w.meta.tick;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    for pos in [blocked, other, clear] {
        w.fires.push(Fire {
            pos,
            left: 1000,
            since: start,
        });
    }
    hazards::step(&mut w);
    w.grid.set(eye.offset(1, 0, 0), wall);
    w.meta.tick += FIRE_STEP;
    hazards::step(&mut w);
    let a = w.agents.iter().find(|a| a.id == id).unwrap();
    for (at, seen) in [
        (blocked, None),
        (other, Some(w.meta.tick)),
        (clear, Some(start)),
    ] {
        assert_eq!(
            a.problems
                .records
                .iter()
                .find(|p| p.kind == ProblemKind::Fire && p.pos == at)
                .map(|p| p.last_seen),
            seen
        );
        assert_eq!(
            a.learning
                .observations
                .iter()
                .find(|o| o.kind == ObservationKind::Fire && o.pos == at)
                .map(|o| o.tick),
            seen
        );
    }
}

#[test]
fn a_hidden_fire_cannot_displace_one_in_view() {
    use hf_sim::body::{Part, PartState};
    use hf_sim::mind::ObservationKind;
    use hf_sim::work::DesignationKind;

    let home = TilePos::new(30, 30, 2);
    let west = home.offset(-2, 0, 0);
    let south = home.offset(0, 4, 0);
    let above = home.offset(0, 1, 1);
    let mut base = meadow(191);
    base.meta.tick -= 1;
    let id = base.spawn_agent(hf_sim::agents::Species::Person, home);
    let i = base.agents.iter().position(|a| a.id == id).unwrap();
    base.meta.autoplan = false;
    base.policy = hf_sim::policy::DecisionPolicy::enhanced();
    base.policy.exploration = false;
    base.weather.sky = hf_sim::systems::weather::Sky::Clear;
    for (wall, blind, fires, expected) in [
        (true, false, vec![], None),
        (false, false, vec![west], Some(west)),
        (true, false, vec![south], Some(south)),
        (true, false, vec![west, south], Some(south)),
        (true, false, vec![west], None),
        (false, true, vec![west], None),
        (false, false, vec![above], None),
        (
            false,
            false,
            vec![home.offset(18, 0, 0)],
            Some(home.offset(18, 0, 0)),
        ),
        (false, false, vec![home.offset(19, 0, 0)], None),
    ] {
        let mut w = base.clone();
        if wall {
            w.grid.set(
                home.offset(-1, 0, 0),
                Tile {
                    material: Material::GRANITE,
                    shape: Shape::Wall,
                    flags: TileFlags::NONE,
                },
            );
        }
        if blind {
            for part in [Part::EYE_L, Part::EYE_R] {
                w.agents[i].body.parts.insert(part, PartState::Lost);
            }
        }
        for &p in &fires {
            w.grid.set(
                p,
                Tile {
                    material: Material::WOOD,
                    shape: Shape::Floor,
                    flags: TileFlags::NONE,
                },
            );
            assert!(w.ignite(p, "test"));
        }
        w.rebuild_caches();
        w.ensure_nav();
        let mut control = w.clone();
        w.trace_why(Some(id));
        w.step();
        control.step();
        assert_eq!(hf_sim::digest::digest(&w), hf_sim::digest::digest(&control));
        let sight = w.agents[i]
            .learning
            .observations
            .iter()
            .filter(|o| o.kind == ObservationKind::Fire)
            .map(|o| o.pos)
            .collect::<Vec<_>>();
        // A distant open flame can draw a response without a nearby problem.
        let nearby = expected.filter(|p| p.dist(home) <= 6);
        assert_eq!(sight, nearby.into_iter().collect::<Vec<_>>());
        let target = w
            .designations
            .iter()
            .find(|d| {
                d.owner == Some(id)
                    && matches!(d.kind, DesignationKind::BeatOut | DesignationKind::Douse)
            })
            .map(|d| d.pos);
        assert_eq!(
            target, expected,
            "wall={wall} blind={blind} fires={fires:?}"
        );
        if expected.is_none() {
            let cycle = w.why.as_ref().unwrap().latest().unwrap();
            assert!(!cycle
                .options
                .iter()
                .any(|o| matches!(o.cycle, "fight_fire" | "flee_fire")));
        }
        if let Some(p) = nearby {
            let mut first = None;
            let mut extinguished = false;
            for _ in 0..60 {
                if first.is_none() && w.agents[i].pos != home {
                    first = Some(w.agents[i].pos);
                }
                extinguished |= w
                    .last_events
                    .iter()
                    .any(|e| matches!(e.kind, EventKind::BeatOut { agent, at } if agent == id && at == p));
                w.step();
                control.step();
            }
            assert_eq!(hf_sim::digest::digest(&w), hf_sim::digest::digest(&control));
            assert_eq!(
                first,
                Some(if p == west {
                    home.offset(-1, 0, 0)
                } else {
                    home.offset(0, 1, 0)
                })
            );
            assert_eq!(extinguished, !w.fires.iter().any(|f| f.pos == p));
        }
    }
}

// The cleanup pass can be 200 ticks away. Recheck on arrival even when
// somebody else put the fire out during the walk.
#[test]
fn a_vanished_flame_cannot_teach_or_credit_a_responder() {
    use hf_sim::mind::{techniques::Learned, Activity, Technique};
    use hf_sim::systems::{movement, settlement, work};
    use hf_sim::work::{planner, DesignationKind, Step};
    let mut base = meadow(191);
    base.meta.lives = Some(Default::default());
    let start = base.meta.founding_site;
    let fire = start.offset(0, 4, 0);
    let id = base.spawn_agent(hf_sim::agents::Species::Person, start);
    let i = base.agents.iter().position(|a| a.id == id).unwrap();
    base.grid.set(
        fire,
        Tile {
            material: Material::WOOD,
            shape: Shape::Floor,
            flags: TileFlags::NONE,
        },
    );
    assert!(base.ignite(fire, "test"));
    base.rebuild_caches();
    base.ensure_nav();
    base.agents[i]
        .techniques
        .learn(Technique::BeatFlames, Learned::Taught, 0.5, base.meta.tick);
    let mut d = settlement::make(&mut base, DesignationKind::BeatOut, fire, 9);
    d.owner = Some(id);
    d.work_left = 1;
    let job = planner::plan_for(&base, id, &d).unwrap();
    base.designations.push(d);
    assert!(base
        .reservations
        .acquire_all(id, &job.keys, base.meta.tick + job.estimate as u64));
    base.agents[i].activity = Activity::Working { plan: job.plan };
    let mut outcomes = [false; 2];
    for at in 0..16 {
        let mut w = base.clone();
        w.meta.tick += at;
        // Use a real plan, including movement, then compare the same final step.
        for _ in 0..80 {
            if matches!(&w.agents[i].activity, Activity::Working { plan } if matches!(plan.current(), Some(Step::Work { .. })))
            {
                break;
            }
            work::run(&mut w, i);
            movement::step(&mut w);
            w.meta.tick += 1;
        }
        assert_ne!(w.agents[i].pos, start);
        assert!(w.agents[i].pos.dist(fire) <= 1);
        let mut gone = w.clone();
        assert!(gone.extinguish(fire));
        let prior = gone.agents[i].techniques.clone();
        let wounds = gone.agents[i].body.wounds.len();
        assert!(work::run(&mut gone, i));
        assert_eq!(gone.agents[i].techniques, prior);
        assert_eq!(gone.agents[i].body.wounds.len(), wounds);
        assert!(!gone.meta.lives.as_ref().unwrap().careers.contains_key(&id));
        assert!(job
            .keys
            .iter()
            .all(|k| gone.reservations.is_free_for(*k, hf_sim::ids::AgentId(999))));
        assert!(work::run(&mut w, i));
        let won = w.fires.is_empty();
        outcomes[usize::from(won)] = true;
        let experience = w
            .meta
            .lives
            .as_ref()
            .unwrap()
            .careers
            .get(&id)
            .and_then(|c| c.work.get(&hf_sim::vocation::Trade::Brigade))
            .copied()
            .unwrap_or(0);
        assert_eq!(experience, u64::from(won));
        assert_ne!(w.agents[i].techniques, prior);
    }
    assert_eq!(outcomes, [true, true]);
}

// Stage the final throw to isolate the effect from fetching the water.
// A neighbouring tile can still be burning after the original fire goes out.
#[test]
fn a_bucket_and_the_order_sweep_agree_on_which_flames_are_in_reach() {
    use hf_sim::mind::Activity;
    use hf_sim::systems::{settlement, work};
    use hf_sim::work::{DesignationKind, Plan, Step};
    let mut base = meadow(191);
    let at = base.meta.founding_site;
    let who = base.spawn_agent(hf_sim::agents::Species::Person, at.offset(-1, 0, 0));
    let d = settlement::make(&mut base, DesignationKind::Douse, at, 9);
    let did = d.id;
    base.designations.push(d);
    base.designations[0].work_left = 1;
    base.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: did,
            cursor: 0,
            label: "dousing".into(),
            steps: vec![Step::Work {
                designation: did,
                station: None,
            }],
        },
    };
    for (p, in_reach) in [
        (at, true),
        (at.offset(1, 0, 0), true),
        (at.offset(1, 1, 0), false),
        (at.offset(0, 0, 1), false),
    ] {
        let mut w = base.clone();
        w.grid.set(
            p,
            Tile {
                material: Material::WOOD,
                shape: Shape::Floor,
                flags: TileFlags::NONE,
            },
        );
        assert!(w.ignite(p, "test"));
        if in_reach {
            let mut upstairs = w.clone();
            upstairs.agents[0].pos.z += 1;
            assert!(work::run(&mut upstairs, 0));
            assert_eq!(upstairs.fires.len(), 1);
            assert_eq!(upstairs.agents[0].techniques, w.agents[0].techniques);
            assert!(!upstairs.designations[0].done);
        }
        let mut sweep = w.clone();
        sweep.clear_moot_douse();
        assert_eq!(!sweep.designations.is_empty(), in_reach);
        assert!(work::run(&mut w, 0));
        assert_eq!(w.fires.is_empty(), in_reach);
        assert_eq!(
            w.events
                .pending
                .iter()
                .any(|e| matches!(e.kind, EventKind::Doused { agent, .. } if agent == who)),
            in_reach
        );
        if !in_reach {
            assert_eq!(w.agents[0].techniques, base.agents[0].techniques);
        }
    }
}

#[test]
fn getting_clear_of_a_fire_teaches_safety() {
    use hf_sim::agents::Species;
    use hf_sim::mind::{
        techniques::Learned, Activity, ObservationKind, OutcomeKind, ProblemKind, ProblemStatus,
        ReactionKind, Technique,
    };
    use hf_sim::policy::DecisionPolicy;
    use hf_sim::systems::{hazards, work};
    use hf_sim::work::{DesignationKind, Plan, Step};

    // Someone 3 tiles from a fire they have seen flees; once clear of it, the attempt
    // is a safety lesson about the fire.
    let mut w = meadow(474);
    w.meta.autoplan = false;
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    let fire = TilePos::new(30, 30, 2);
    let near = fire.offset(-3, 0, 0);
    let id = w.spawn_agent(Species::Person, near);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    {
        let a = &mut w.agents[i];
        // Nobody who knows how to fight it: they run.
        a.techniques = Default::default();
        a.beliefs = Default::default();
        a.needs.hunger = 0.95;
        a.needs.thirst = 0.95;
        a.needs.rest = 0.95;
        a.needs.warmth = 0.95;
        a.needs.social = 0.95;
        a.needs.comfort = 0.95;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
    }
    w.fires.push(hazards::Fire {
        pos: fire,
        left: 5000,
        since: w.meta.tick,
    });
    w.rebuild_caches();
    w.ensure_nav();
    // Let the fire step fall on this tick, as it does before decide in the pipeline, so the
    // fire is observed and held as a personal problem before they choose.
    w.meta.tick -= 1;
    let mut learned = false;
    for _ in 0..600 {
        w.step();
        if w.agents[i]
            .learning
            .lesson(ObservationKind::Fire, OutcomeKind::Safety, Some(fire))
            .is_some()
        {
            learned = true;
            break;
        }
    }
    assert!(learned, "getting clear of a fire teaches safety");
    assert!(
        w.agents[i].pos.dist(fire) >= 4,
        "the safety lesson comes once they are clear: {}",
        w.agents[i].pos.dist(fire)
    );
    let safety = w.agents[i]
        .learning
        .lesson(ObservationKind::Fire, OutcomeKind::Safety, Some(fire))
        .unwrap();
    assert_eq!((safety.confirmations, safety.contradictions), (1, 0));
    let problem = w.agents[i]
        .problems
        .records
        .iter()
        .find(|p| p.kind == ProblemKind::Fire && p.pos == fire)
        .expect("the fire problem they answered");
    let attempt = problem
        .attempts
        .iter()
        .find(|a| a.reaction == ReactionKind::Flee)
        .expect("flight recorded as the attempt");
    assert_eq!(attempt.actual, Some(OutcomeKind::Safety));
    assert!(attempt.success);
    assert!(attempt.target.is_some_and(|to| to.dist(fire) >= 4));

    // Someone burned beating the flames learns harm from that attempt.
    let mut w = meadow(474);
    w.meta.autoplan = false;
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    let fire = TilePos::new(30, 30, 2);
    w.grid.set(
        fire,
        Tile {
            material: Material::WOOD,
            shape: Shape::Floor,
            flags: TileFlags::NONE,
        },
    );
    assert!(w.ignite(fire, "test"));
    let start = fire.offset(-3, 0, 0);
    let id = w.spawn_agent(Species::Person, start);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    {
        let a = &mut w.agents[i];
        a.techniques = Default::default();
        a.techniques
            .learn(Technique::BeatFlames, Learned::Taught, 0.0, w.meta.tick);
        a.beliefs = Default::default();
        a.needs.hunger = 0.95;
        a.needs.thirst = 0.95;
        a.needs.rest = 0.95;
        a.needs.warmth = 0.95;
        a.needs.social = 0.95;
        a.needs.comfort = 0.95;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
    }
    w.rebuild_caches();
    w.ensure_nav();
    w.meta.tick -= 1;
    w.step();
    let did = match &w.agents[i].activity {
        Activity::Working { plan } => plan.designation,
        other => panic!("expected the fire response started, got {other:?}"),
    };
    let d = w
        .designations
        .iter()
        .find(|d| d.id == did)
        .expect("a response order");
    assert_eq!(d.kind, DesignationKind::BeatOut);
    assert_eq!(d.pos, fire);
    let before = w.agents[i]
        .problems
        .records
        .iter()
        .find(|p| p.kind == ProblemKind::Fire && p.pos == fire)
        .expect("the fire problem they saw");
    assert!(before.attempts.iter().any(|a| {
        a.reaction == ReactionKind::Other && a.target == Some(fire) && a.actual.is_none()
    }));

    // Stage the blow at the fire, and pick a seed whose roll misses and burns.
    w.agents[i].pos = fire.offset(-1, 0, 0);
    w.agents[i].from = w.agents[i].pos;
    w.designations
        .iter_mut()
        .find(|d| d.id == did)
        .unwrap()
        .work_left = 1;
    w.agents[i].activity = Activity::Working {
        plan: Plan {
            designation: did,
            cursor: 0,
            label: "beating out the fire".into(),
            steps: vec![Step::Work {
                designation: did,
                station: None,
            }],
        },
    };
    let tick = w.meta.tick;
    let mut burned = None;
    for seed in 0..256 {
        let mut trial = w.clone();
        trial.meta.seed = seed;
        trial.meta.tick = tick;
        work::run(&mut trial, i);
        if trial.agents[i]
            .learning
            .lesson(ObservationKind::Fire, OutcomeKind::Harm, Some(fire))
            .is_some()
        {
            burned = Some(trial);
            break;
        }
    }
    let w = burned.expect("some roll misses and burns the responder");
    assert!(w.fires.iter().any(|f| f.pos == fire), "the fire survived");
    assert!(w.agents[i]
        .body
        .wounds
        .iter()
        .any(|wd| wd.kind == WoundKind::Burn));
    let harm = w.agents[i]
        .learning
        .lesson(ObservationKind::Fire, OutcomeKind::Harm, Some(fire))
        .unwrap();
    assert_eq!((harm.confirmations, harm.contradictions), (0, 1));
    let problem = w.agents[i]
        .problems
        .records
        .iter()
        .find(|p| p.kind == ProblemKind::Fire && p.pos == fire)
        .unwrap();
    let attempt = problem.attempts.last().expect("the attempt");
    assert_eq!(attempt.reaction, ReactionKind::Other);
    assert_eq!(attempt.target, Some(fire));
    assert_eq!(attempt.actual, Some(OutcomeKind::Harm));
    assert!(!attempt.success);
    assert_eq!(problem.status, ProblemStatus::Failed);
}

#[test]
fn standing_where_flight_was_offered_teaches_no_safety() {
    use hf_sim::agents::Species;
    use hf_sim::mind::{Activity, ObservationKind, OutcomeKind, ProblemKind, ReactionKind};
    use hf_sim::policy::DecisionPolicy;
    use hf_sim::systems::hazards;

    // Flight is offered four tiles from a fire (#192). The tile they were already
    // standing on cannot also be the safety they fled to: the lesson must wait
    // until they are farther from every fire than the distance that prompted it.
    let mut w = meadow(474);
    w.meta.autoplan = false;
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    let fire = TilePos::new(30, 30, 2);
    let start = fire.offset(-4, 0, 0);
    let id = w.spawn_agent(Species::Person, start);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    {
        let a = &mut w.agents[i];
        a.techniques = Default::default();
        a.beliefs = Default::default();
        a.needs.hunger = 0.95;
        a.needs.thirst = 0.95;
        a.needs.rest = 0.95;
        a.needs.warmth = 0.95;
        a.needs.social = 0.95;
        a.needs.comfort = 0.95;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
    }
    w.fires.push(hazards::Fire {
        pos: fire,
        left: 5000,
        since: w.meta.tick,
    });
    w.rebuild_caches();
    w.ensure_nav();
    w.meta.tick -= 1;

    let mut target = None;
    for _ in 0..600 {
        w.step();
        target = w.agents[i].problems.records.iter().find_map(|p| {
            (p.kind == ProblemKind::Fire)
                .then(|| {
                    p.attempts
                        .iter()
                        .find(|a| a.reaction == ReactionKind::Flee && a.actual.is_none())
                        .and_then(|a| a.target)
                })
                .flatten()
        });
        if target.is_some() {
            break;
        }
    }
    let target = target.expect("flight was offered and taken four tiles out");
    assert!(target.dist(fire) > 4);

    // Judge the pending flight from the tile it was chosen on, as a blocked
    // or not-yet-moved person presents it. Four tiles prompted the flight,
    // so four tiles cannot complete it.
    w.agents[i].pos = start;
    w.agents[i].from = start;
    if w.meta.tick.is_multiple_of(hazards::FIRE_STEP) {
        w.meta.tick += 1;
    }
    hazards::step(&mut w);
    let attempt = w.agents[i]
        .problems
        .records
        .iter()
        .find(|p| p.kind == ProblemKind::Fire)
        .and_then(|p| p.attempts.iter().find(|a| a.reaction == ReactionKind::Flee))
        .expect("the flight attempt");
    assert_eq!(
        attempt.actual, None,
        "no safety for zero tiles moved from {start}"
    );
    assert!(w.agents[i]
        .learning
        .lesson(ObservationKind::Fire, OutcomeKind::Safety, Some(fire))
        .is_none());

    // One tile farther than the distance that prompted flight is clear.
    w.agents[i].pos = fire.offset(-5, 0, 0);
    w.agents[i].from = w.agents[i].pos;
    hazards::step(&mut w);
    let attempt = w.agents[i]
        .problems
        .records
        .iter()
        .find(|p| p.kind == ProblemKind::Fire)
        .and_then(|p| p.attempts.iter().find(|a| a.reaction == ReactionKind::Flee))
        .expect("the flight attempt");
    assert_eq!(attempt.actual, Some(OutcomeKind::Safety));
    assert!(attempt.success);
    assert!(w.agents[i]
        .learning
        .lesson(ObservationKind::Fire, OutcomeKind::Safety, Some(fire))
        .is_some());
}
