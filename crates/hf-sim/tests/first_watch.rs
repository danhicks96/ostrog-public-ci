use hf_sim::residue::{spill, Kind};
use hf_sim::{
    body::{Part, PartState, WoundKind},
    save::{self, snapshot::Snapshot},
    setup::WorldSetup,
    species, World,
};
fn start() -> World {
    let mut setup = WorldSetup::new(7);
    setup.history_years = 0;
    setup.realm_years = 0;
    setup.lifepaths = true;
    World::from_setup(&setup)
}
fn load(w: &World) -> World {
    save::decode(&save::encode(&Snapshot::capture(w)).unwrap())
        .unwrap()
        .restore()
}

#[test]
fn families_pass_on_variation_without_passing_on_training() {
    let mut w = start();
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.community.is_some() && a.species == hf_sim::agents::Species::Person)
        .map(|a| {
            assert_eq!(a.people, species::SpeciesId::HUMAN);
            a.id
        })
        .collect();
    let hollin = species::by_key("hollin").unwrap();
    species::give(&mut w, ids[1], hollin, None);
    let farmer = w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap();
    farmer.skills.practise(hf_sim::mind::Skill::Farming, 150.0);
    let first = w.give_birth(ids[0], ids[1]).unwrap();
    let family = &w.meta.lives.as_ref().unwrap().lineage[&first];
    assert_eq!(family.family[&hollin], 512);
    assert_ne!(family.ears[0], family.ears[1]);
    let mut reloaded = load(&w);
    let second = w.give_birth(first, ids[2]).unwrap();
    let twin = reloaded.give_birth(first, ids[2]).unwrap();
    assert_eq!(
        w.meta.lives.as_ref().unwrap().lineage[&second],
        reloaded.meta.lives.as_ref().unwrap().lineage[&twin]
    );
    let outsider = w.found_party(1)[0];
    let third = w.give_birth(second, outsider).unwrap();
    assert_eq!(
        w.meta.lives.as_ref().unwrap().lineage[&third].family[&hollin],
        128
    );
    let a = w.agents.iter_mut().find(|a| a.id == third).unwrap();
    assert!(a
        .skills
        .states
        .iter()
        .all(|s| s.level == 0.0 && s.xp == 0.0));
    let genome = a.genome;
    a.skills.practise(hf_sim::mind::Skill::Farming, 12.0);
    assert_eq!(a.genome, genome);
    assert!(a.skills.level(hf_sim::mind::Skill::Farming) > 0.0);
}
#[test]
fn ground_evidence_survives_a_save_and_fades() {
    let mut w = start();
    let p = w.meta.founding_site;
    for k in [Kind::Blood, Kind::Mud, Kind::Dung, Kind::Water, Kind::Slime] {
        spill(&mut w.residue, p, k, w.meta.tick, 180);
        spill(&mut w.residue, p, k, w.meta.tick, 120);
        assert_eq!(w.residue[&(p, k)].amount, 255);
    }
    let mut loaded = load(&w);
    assert_eq!(w.residue, loaded.residue);
    assert!(hf_sim::view::block::inspect(&loaded, p)
        .notes
        .iter()
        .any(|s| s.contains("droppings")));
    loaded.meta.tick += hf_sim::time::TICKS_PER_DAY * 2;
    assert_eq!(hf_sim::residue::visible(&loaded).count(), 0);
    for i in 0..2000 {
        spill(&mut w.residue, p.offset(i, 0, 0), Kind::Mud, w.meta.tick, 1);
    }
    assert!(w.residue.len() <= hf_sim::residue::LIMIT);
}
#[test]
fn facial_loss_is_saved_and_never_replaced_by_a_wooden_hand() {
    let mut w = start();
    let i = w.agents.iter().position(hf_sim::families::present).unwrap();
    let p = w.agents[i].pos;
    let tick = w.tick();
    let sight = hf_sim::systems::perceive::sight_radius(&w, &w.agents[i], tick);
    hf_sim::systems::health::wound(
        &mut w,
        i,
        Part::ARM_R,
        WoundKind::Cut,
        0.4,
        0.2,
        "accident",
        None,
    );
    assert!(w.residue.contains_key(&(p, Kind::Blood)));
    assert!(w.agents[i].body.parts.is_empty());
    for part in [Part::EYE_L, Part::EAR_R] {
        w.agents[i].body.parts.insert(part, PartState::Lost);
    }
    let mut w = load(&w);
    hf_sim::systems::health::limbs(&mut w);
    assert!(w.agents[i].body.summary().contains("left eye lost"));
    assert!(w.agents[i].body.summary().contains("right ear lost"));
    assert!(hf_sim::systems::perceive::sight_radius(&w, &w.agents[i], tick) < sight);
}

#[test]
fn same_child_different_access_to_a_working_adult() {
    use hf_sim::{
        mind::{Activity, Skill},
        time::{TICKS_PER_HOUR, TICKS_PER_YEAR},
    };
    let mut w = start();
    let adults: Vec<_> = w
        .agents
        .iter()
        .filter(|a| hf_sim::families::present(a) && a.community.is_some())
        .map(|a| a.id)
        .collect();
    let child = w.give_birth(adults[0], adults[1]).unwrap();
    let i = w.agents.iter().position(|a| a.id == child).unwrap();
    let j = w.agents.iter().position(|a| a.id == adults[2]).unwrap();
    w.meta.tick = w.meta.tick / TICKS_PER_HOUR * TICKS_PER_HOUR + 222;
    let t = w.tick();
    let at = w.meta.founding_site;
    w.agents[i].born = t as i64 - (9 * TICKS_PER_YEAR) as i64;
    w.agents[i].age_scale = 1.0;
    w.agents[i].pos = at;
    w.agents[j].pos = at.offset(1, 0, 0);
    let order =
        hf_sim::systems::settlement::make(&mut w, hf_sim::work::DesignationKind::Mine, at, 5);
    let designation = order.id;
    w.designations.push(order);
    w.agents[j].activity = Activity::Working {
        plan: hf_sim::work::Plan {
            designation,
            steps: vec![],
            cursor: 0,
            label: "mining".into(),
        },
    };
    let mut away = load(&w);
    away.agents[j].pos = at.offset(12, 0, 0);
    let mut blind = load(&w);
    for part in [Part::EYE_L, Part::EYE_R] {
        blind.agents[i].body.parts.insert(part, PartState::Lost);
    }
    for world in [&mut w, &mut away, &mut blind] {
        for _ in 0..12 {
            hf_sim::systems::childhood::step(world);
            world.meta.tick += TICKS_PER_HOUR;
        }
    }
    assert_eq!(w.agents[i].genome, away.agents[i].genome);
    let observed = load(&w);
    let log = &observed.meta.lives.as_ref().unwrap().observations[&child][&Skill::Mining];
    assert_eq!(log.times, 12);
    assert_eq!(log.latest_teacher, adults[2]);
    assert!(log.xp > 0.);
    assert_eq!(observed.agents[i].skills.get(Skill::Mining).xp, log.xp);
    for other in [away, blind] {
        assert_eq!(other.agents[i].skills.level(Skill::Mining), 0.);
        assert!(!other.meta.lives.unwrap().observations.contains_key(&child));
    }
}

#[test]
fn unexpressed_ear_shape_can_return() {
    use hf_sim::genetics::Genome;
    use hf_sim::lineage::Lineage;
    let g = Genome::default();
    let mut carrier = Lineage::founder(&g, species::SpeciesId::HUMAN);
    carrier.ears = [false, true];
    let plain = Lineage::founder(&g, species::SpeciesId::HUMAN);
    let mut outcomes = [false; 2];
    for seed in 0..40 {
        let mut a = hf_sim::rng::stream(seed, &[7]);
        let mut b = hf_sim::rng::stream(seed, &[8]);
        let (_, line) = Lineage::inherit([(&g, &carrier), (&g, &plain)], &mut a, &mut b);
        outcomes[line.ears[0] as usize] = true;
    }
    assert_eq!(outcomes, [true, true]);
}

#[test]
fn rain_washes_away_an_exposed_deposit_sooner_than_dry_weather() {
    use hf_sim::time::TICKS_PER_HOUR;
    let mut w = start();
    let p = w.meta.founding_site;
    let now = w.tick();
    spill(&mut w.residue, p, Kind::Mud, now, 55);
    let mut dry = load(&w);
    for world in [&mut w, &mut dry] {
        world.meta.tick = (now / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    }
    w.weather.sky = hf_sim::systems::weather::Sky::Rain;
    dry.weather.sky = hf_sim::systems::weather::Sky::Clear;
    hf_sim::residue::weather(&mut w);
    hf_sim::residue::weather(&mut dry);
    assert!(w.residue[&(p, Kind::Mud)].until < dry.residue[&(p, Kind::Mud)].until);
}

#[test]
fn a_childs_relationship_can_change_which_trade_they_watch() {
    use hf_sim::mind::{Activity, Skill};
    use hf_sim::time::{TICKS_PER_HOUR, TICKS_PER_YEAR};
    use hf_sim::work::{DesignationKind as K, Plan};
    let mut w = start();
    let adults: Vec<_> = w
        .agents
        .iter()
        .filter(|a| hf_sim::families::present(a) && a.community.is_some())
        .map(|a| a.id)
        .collect();
    let child = w.give_birth(adults[0], adults[1]).unwrap();
    w.meta.tick = w.tick() / TICKS_PER_HOUR * TICKS_PER_HOUR + 222;
    let t = w.tick();
    let at = w.meta.founding_site;
    for (id, kind) in [(adults[0], K::Cook), (adults[2], K::Mine)] {
        let order = hf_sim::systems::settlement::make(&mut w, kind, at, 5);
        let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
        a.pos = at.offset(1, 0, 0);
        a.activity = Activity::Working {
            plan: Plan {
                designation: order.id,
                steps: vec![],
                cursor: 0,
                label: "work".into(),
            },
        };
        w.designations.push(order);
    }
    let pupil = w.agents.iter_mut().find(|a| a.id == child).unwrap();
    pupil.born = t as i64 - (9 * TICKS_PER_YEAR) as i64;
    pupil.age_scale = 1.0;
    pupil.pos = at;
    for (trusted, avoided, expected) in [
        (adults[0], adults[2], Skill::Cooking),
        (adults[2], adults[0], Skill::Mining),
    ] {
        for reverse in [false, true] {
            let mut branch = load(&w);
            if reverse {
                branch.agents.reverse();
            }
            let pupil = branch.agents.iter_mut().find(|a| a.id == child).unwrap();
            pupil.relate(trusted, 2.0, 1.0, t);
            pupil.relate(avoided, -2.0, 1.0, t);
            hf_sim::systems::childhood::step(&mut branch);
            let lessons = &branch.meta.lives.as_ref().unwrap().observations[&child];
            assert_eq!(lessons.len(), 1);
            assert_eq!(lessons[&expected].latest_teacher, trusted);
        }
    }
}

#[test]
fn a_floor_stain_has_a_level_and_does_not_wound_a_bystander() {
    let mut w = start();
    let a = w
        .agents
        .iter()
        .find(|a| hf_sim::families::present(a))
        .unwrap();
    let pos = a.pos;
    let who = a.id;
    let body = a.body.summary();
    let below = pos.offset(0, 0, -1);
    spill(&mut w.residue, pos, Kind::Blood, w.meta.tick, 80);
    spill(&mut w.residue, pos, Kind::Water, w.meta.tick, 30);
    spill(&mut w.residue, below, Kind::Blood, w.meta.tick, 15);
    let loaded = load(&w);
    let marks: std::collections::BTreeMap<_, _> = hf_sim::residue::visible(&loaded)
        .map(|(p, k, v)| ((p, k), v.amount))
        .collect();
    assert_eq!(marks[&(pos, Kind::Blood)], 80);
    assert_eq!(marks[&(pos, Kind::Water)], 30);
    assert_eq!(marks[&(below, Kind::Blood)], 15);
    assert_eq!(
        loaded
            .agents
            .iter()
            .find(|a| a.id == who)
            .unwrap()
            .body
            .summary(),
        body
    );
}

#[test]
fn timed_and_ordinary_steps_expire_the_same_deposits() {
    use hf_sim::time::TICKS_PER_HOUR;
    let mut w = start();
    let p = w.meta.founding_site;
    w.meta.tick -= w.meta.tick % TICKS_PER_HOUR;
    spill(&mut w.residue, p, Kind::Water, w.meta.tick, 50);
    w.meta.tick += TICKS_PER_HOUR - 1;
    let mut profiled = load(&w);
    w.step();
    let mut times = vec![0.0; hf_sim::systems::PIPELINE.len()];
    profiled.step_timed(&mut times);
    assert!(!w.residue.contains_key(&(p, Kind::Water)));
    assert_eq!(profiled.residue, w.residue);
}
