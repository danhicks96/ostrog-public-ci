//! Controlled decisions through the live scorer, planner and execution systems.
use hf_sim::{
    agents::Species,
    body::Illness,
    ids::{EventId, ItemId, TilePos},
    items::{ItemKind, ItemPlace},
    mind::{
        beliefs::{Source, Topic},
        Activity, Dispositions, Known,
    },
    plants::{Plant, PlantKind},
    policy::DecisionPolicy,
    society::Role,
    structures::StructureKind,
    systems::{act, decide, movement},
    threat::{Band, BandState},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR},
    why::Cycle,
    work::DesignationKind,
    world::{gen::GenParams, Material, Shape, Tile, TileFlags},
    World,
};

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn meadow() -> World {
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
    let me = w.spawn_agent(Species::Person, at(30));
    let a = &mut w.agents[0];
    assert_eq!(a.id, me);
    a.traits.list.clear();
    a.skills = Default::default();
    a.techniques = Default::default();
    a.thoughts = Default::default();
    a.feelings = Default::default();
    a.beliefs = Default::default();
    a.needs.rest = 1.0;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    // No competing walk. The industry coefficient remains at neutral.
    a.dispositions = Some(Dispositions {
        curiosity: 0.0,
        caution: 1.0,
        independence: 0.0,
        ..Default::default()
    });
    w.trace_why(Some(me));
    w
}

fn choose(w: &mut World) -> Cycle {
    decide::step(w);
    w.why.as_ref().unwrap().latest().unwrap().clone()
}

fn score(c: &Cycle, cycle: &str, expected: f32) {
    assert!(
        c.options
            .iter()
            .any(|o| o.cycle == cycle && (o.score - expected).abs() < 1e-5),
        "missing {cycle} {expected} in {c:#?}"
    );
}

fn known(w: &mut World, kind: ItemKind, pos: TilePos, confidence: f32) -> ItemId {
    w.drop_item(kind, 1, pos);
    let id = w.items.last().unwrap().id;
    w.agents[0]
        .knowledge
        .note_heard(Known::Item(id), pos, w.meta.tick, kind as u16, confidence);
    id
}

#[test]
fn repair_weight_changes_a_real_decision_and_a_plank_goes_into_the_repair() {
    for repair in [0.25, 0.35] {
        let mut w = meadow();
        w.policy.repair = repair;
        w.place_structure(StructureKind::Stockpile, at(40), Material::AIR, false);
        let s = w.structures.last_mut().unwrap();
        let sid = s.id;
        s.condition = 0.4;
        w.agents[0]
            .knowledge
            .note(Known::Structure(sid), s.pos, w.meta.tick, s.kind as u16);
        let plank = known(&mut w, ItemKind::Plank, at(35), 1.0);
        let c = choose(&mut w);
        score(&c, "rest_a_moment", 0.20);
        if repair == 0.25 {
            score(&c, "chore", 0.17);
            assert!(
                matches!(w.agents[0].activity, Activity::Loitering { .. }),
                "{c:#?}"
            );
        } else {
            score(&c, "chore", 0.238);
            assert!(
                matches!(w.agents[0].activity, Activity::Working { .. }),
                "{c:#?}"
            );
            for _ in 0..TICKS_PER_DAY {
                // Delivery finishes one plan, then the owner takes up the work itself.
                decide::step(&mut w);
                movement::step(&mut w);
                act::step(&mut w);
                w.meta.tick += 1;
                if w.structures
                    .iter()
                    .any(|s| s.id == sid && s.condition >= 1.0)
                {
                    break;
                }
            }
            assert!(w
                .structures
                .iter()
                .any(|s| s.id == sid && s.condition == 1.0));
            assert!(!w.items.iter().any(|it| it.id == plank));
        }
    }
}

#[test]
fn patients_compete_on_distance_kinship_and_urgency() {
    for (multiple, kinship, severity, child_wins) in [
        (false, 0.4, 0.4, false),
        (true, 0.4, 0.4, true),
        (true, 0.0, 0.4, false),
        (true, 0.4, 0.85, false),
    ] {
        let mut w = meadow();
        w.policy.multiple_targets = multiple;
        w.policy.kinship = kinship;
        let healer = w.agents[0].id;
        let stranger = w.spawn_agent(Species::Person, at(32));
        let child = w.spawn_agent(Species::Person, at(40));
        let home = w.found_community(at(30));
        w.communities.last_mut().unwrap().members = vec![healer, stranger, child];
        for a in &mut w.agents {
            a.community = Some(home);
        }
        w.agents[0].duties.held.push(Role::Healer);
        w.agents[2].mother = Some(healer);
        w.agents[2].born = w.meta.tick as i64 - (8 * TICKS_PER_YEAR) as i64;
        for i in [1, 2] {
            w.agents[i].body.illness = Some(Illness {
                severity: if i == 1 { severity } else { 0.4 },
                since: w.meta.tick,
                kind: Default::default(),
                treated: None,
            });
            w.agents[i].idle_ticks = 100;
        }
        known(&mut w, ItemKind::Poultice, at(31), 1.0);
        let c = choose(&mut w);
        assert_eq!(
            c.options.iter().filter(|o| o.cycle == "tend").count(),
            if multiple { 2 } else { 1 }
        );
        if child_wins {
            score(&c, "tend", 1.047619);
            score(&c, "tend", 1.2);
        }
        let expected = if child_wins { child } else { stranger };
        assert!(
            w.designations
                .iter()
                .any(|d| d.kind == DesignationKind::Tend(expected) && d.owner == Some(healer)),
            "{c:#?}"
        );
    }
}

#[test]
fn personal_confidence_selects_between_equal_stacks() {
    for confidence in [0.5, 1.0] {
        let mut w = meadow();
        w.agents[0].needs.hunger = 0.6;
        let a = known(&mut w, ItemKind::Berries, at(31), confidence);
        let b = known(&mut w, ItemKind::Berries, at(29), 0.8);
        let c = choose(&mut w);
        score(&c, "go_for_meals", 0.351220 * confidence);
        score(&c, "go_for_meals", 0.280976);
        score(&c, "rest_a_moment", 0.20);
        let expected = if confidence > 0.8 { a } else { b };
        assert!(
            matches!(&w.agents[0].activity, Activity::Going {then,..} if matches!(**then, Activity::Eating {item,..} if item==expected)),
            "{c:#?}"
        );
    }
}

#[test]
fn walking_to_a_remembered_stack_does_not_reveal_its_new_location() {
    let mut w = meadow();
    w.policy.learning = true;
    w.agents[0].needs.hunger = 0.6;
    let id = known(&mut w, ItemKind::Berries, at(32), 1.0);
    w.items.last_mut().unwrap().place = ItemPlace::Ground(at(56));
    let c = choose(&mut w);
    assert!(
        matches!(w.agents[0].activity, Activity::Going { to,.. } if to == at(32)),
        "{c:#?}"
    );
    carry_out(&mut w, false);
    assert_eq!(w.items.last().unwrap().count, 1);
    assert!(w.agents[0]
        .knowledge
        .get(Known::Item(id))
        .is_none_or(|b| b.pos == at(32) && b.confidence < 1.0));
}

fn carry_out(w: &mut World, until_harvest: bool) {
    for _ in 0..TICKS_PER_HOUR {
        movement::step(w);
        act::step(w);
        w.meta.tick += 1;
        if matches!(w.agents[0].activity, Activity::Idle)
            || (until_harvest && matches!(w.agents[0].activity, Activity::Eating { .. }))
        {
            return;
        }
    }
    panic!("activity stalled {:?}", w.agents[0].activity);
}

fn bush(w: &mut World, pos: TilePos, fruit: f32) {
    let mut plant = Plant::new(pos, PlantKind::BerryBush, 1.0, 1);
    plant.fruit = fruit;
    w.plants.push(plant);
    w.agents[0].knowledge.note(
        Known::FoodPlant(pos),
        pos,
        w.meta.tick,
        PlantKind::BerryBush as u16,
    );
}

#[test]
fn forage_choice_is_distinct_from_harvest_and_failure_changes_the_next_target() {
    for fruit in [0.30, 0.31] {
        let mut w = meadow();
        w.policy.learning = true;
        w.agents[0].needs.hunger = 0.6;
        bush(&mut w, at(30), fruit);
        bush(&mut w, at(34), 0.4);
        let c = choose(&mut w);
        score(&c, "go_for_meals", 0.3456);
        score(&c, "rest_a_moment", 0.20);
        assert!(
            matches!(w.agents[0].activity, Activity::Going { to,.. } if to==at(30)),
            "{c:#?}"
        );
        carry_out(&mut w, true);
        if fruit == 0.30 {
            assert!(w.items.is_empty());
            assert!(hf_sim::experience::adjustment(&w, 0, at(30)) < 0.0);
            assert!(w.agents[0]
                .knowledge
                .get(Known::FoodPlant(at(30)))
                .is_none());
            for _ in 0..=40 {
                decide::step(&mut w);
                w.meta.tick += 1;
                if !matches!(w.agents[0].activity, Activity::Idle) {
                    break;
                }
            }
            assert!(matches!(w.agents[0].activity,Activity::Going{to,..} if to==at(34)));
            carry_out(&mut w, true);
        }
        assert_eq!(w.items.len(), 1);
        assert_eq!(w.items[0].kind, ItemKind::Berries);
        // A hungry forager immediately starts eating. Measure yield before
        // consumption, then check the item ledger after the meal.
        assert_eq!(w.items[0].count, 2);
        assert!(matches!(w.agents[0].activity, Activity::Eating { .. }));
        carry_out(&mut w, false);
        assert_eq!(w.items[0].count, 1);
        assert!(w.agents[0].needs.hunger > 0.6);
    }
}

#[test]
fn an_exceptional_patient_survives_the_eight_place_shortlist() {
    let mut w = meadow();
    w.policy.multiple_targets = true;
    let home = w.found_community(at(30));
    let healer = w.agents[0].id;
    w.agents[0].duties.held.push(Role::Healer);
    known(&mut w, ItemKind::Poultice, at(31), 1.0);
    for _ in 0..12 {
        w.spawn_agent(Species::Person, at(32));
    }
    w.spawn_agent(Species::Person, at(49));
    let child = w.agents.last_mut().unwrap();
    child.father = Some(healer);
    child.born = w.meta.tick as i64 - (8 * TICKS_PER_YEAR) as i64;
    let expected = format!("tend {}", child.name);
    w.agents[0].community = Some(home);
    for p in &mut w.agents[1..] {
        p.community = Some(home);
        p.idle_ticks = 100;
        p.body.illness = Some(Illness {
            severity: 0.4,
            since: w.meta.tick,
            kind: Default::default(),
            treated: None,
        });
    }
    let c = choose(&mut w);
    assert_eq!(c.options.iter().filter(|o| o.cycle == "tend").count(), 8);
    assert!(
        c.options.iter().any(|o| o.what == expected && !o.chosen),
        "{c:#?}"
    );
}

fn acquaintance(opinion: f32) -> World {
    let mut w = meadow();
    let who = w.spawn_agent(Species::Person, at(32));
    w.agents[1].idle_ticks = 100;
    w.agents[0]
        .knowledge
        .note(Known::Agent(who), at(32), w.meta.tick, 0);
    w.agents[0].relate(who, opinion, 0.2, w.meta.tick);
    w
}

fn chose_company(w: &mut World) -> bool {
    let c = choose(w);
    let chosen = c.options.iter().find(|o| o.chosen).unwrap();
    assert!(matches!(chosen.cycle, "talk" | "rest_a_moment"), "{c:#?}");
    chosen.cycle == "talk"
}

#[test]
fn a_friendly_approach_requires_a_suitable_and_available_person() {
    use hf_sim::aims::AimKind;
    for scenario in [
        "ordinary",
        "seeking",
        "underage",
        "relative",
        "partnered",
        "unwelcome",
    ] {
        let mut w = acquaintance(0.7);
        let other = w.agents[1].id;
        w.policy.ambitions = scenario != "ordinary";
        w.agents[0].aims.take(AimKind::Win(other), w.meta.tick, 1);
        match scenario {
            "underage" => w.agents[1].born = w.meta.tick as i64 - (9 * TICKS_PER_YEAR) as i64,
            "relative" => w.agents[1].mother = Some(w.agents[0].id),
            "partnered" => w.agents[1].partner = Some(w.agents[0].id),
            "unwelcome" => {
                let me = w.agents[0].id;
                w.agents[1].relate(me, -0.6, 0.5, w.meta.tick);
            }
            _ => {}
        }
        assert_eq!(chose_company(&mut w), scenario == "seeking", "{scenario}");
    }
}

#[test]
fn resentment_favors_avoidance_until_reconciliation() {
    use hf_sim::aims::AimKind;
    for (enabled, reconciled, talk) in [
        (false, false, true),
        (true, false, false),
        (true, true, true),
    ] {
        let mut w = acquaintance(-0.35);
        let other = w.agents[1].id;
        w.agents[0].needs.social = 0.68;
        w.agents[0]
            .aims
            .take(AimKind::GetEven(other), w.meta.tick, 1);
        w.policy.ambitions = enabled;
        if reconciled {
            w.agents[0].relate(other, 0.55, 0.1, w.meta.tick);
        }
        assert_eq!(chose_company(&mut w), talk);
    }
}

#[test]
fn a_person_prefers_their_own_bed_to_an_open_nearer_one() {
    for projects in [false, true] {
        let mut w = meadow();
        w.policy.projects = projects;
        w.policy.multiple_targets = true;
        w.agents[0].needs.rest = 0.06;
        let me = w.agents[0].id;
        for x in [31, 35] {
            w.place_structure(StructureKind::Bed, at(x), Material::WOOD, false);
            let s = w.structures.last_mut().unwrap();
            if x == 35 {
                s.owner = Some(me);
            }
            w.agents[0]
                .knowledge
                .note(Known::Structure(s.id), s.pos, w.meta.tick, s.kind as u16);
        }
        let c = choose(&mut w);
        let target = at(if projects { 35 } else { 31 });
        assert!(
            matches!(w.agents[0].activity,Activity::Going{to,..} if to==target),
            "{c:#?}"
        );
    }
}

#[test]
fn a_vanished_stack_is_discovered_by_checking_the_remembered_tile() {
    let mut w = meadow();
    w.policy.learning = true;
    w.agents[0].needs.hunger = 0.55;
    let id = known(&mut w, ItemKind::Berries, at(34), 1.0);
    w.items.clear();
    let c = choose(&mut w);
    assert!(
        matches!(&w.agents[0].activity,Activity::Going{to,then} if *to == at(34) && matches!(**then,Activity::Eating{item,..} if item == id)),
        "{c:#?}"
    );
    carry_out(&mut w, false);
    assert!(w.agents[0].knowledge.get(Known::Item(id)).is_none());
    assert!(hf_sim::experience::adjustment(&w, 0, at(34)) < 0.0);
    assert!(w.agents[0].last_meal.is_none());
}

#[test]
fn trying_to_understand_a_record_opens_study_without_a_craft_background() {
    use hf_sim::{aims::AimKind, legend::Story, mind::Technique};
    for ambitions in [false, true] {
        let mut w = meadow();
        w.policy.ambitions = ambitions;
        let id = known(&mut w, ItemKind::Record, at(33), 1.0);
        w.items.last_mut().unwrap().story = Some(Box::new(Story {
            teaches: Some(Technique::Hearthcraft),
            ..Default::default()
        }));
        w.agents[0]
            .aims
            .take(AimKind::Understand(id), w.meta.tick, 1);
        let c = choose(&mut w);
        assert_eq!(
            c.options.iter().any(|o| o.cycle == "study" && o.chosen),
            ambitions,
            "{c:#?}"
        );
        assert_eq!(
            w.designations
                .iter()
                .any(|d| d.kind == DesignationKind::Study(id)),
            ambitions
        );
    }
}

#[test]
fn a_provisioning_trip_still_supplies_the_store_when_hunger_changes() {
    let mut w = meadow();
    let cid = w.found_community(at(30));
    let who = w.agents[0].id;
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .members
        .push(who);
    w.agents[0].community = Some(cid);
    w.agents[0].born = -(30 * TICKS_PER_YEAR as i64);
    w.policy.intentions = true;
    // A finished store in the community's reach: haulers are ordered, so the pick is left for
    // them (W852-J: with none, a pick is carried).
    w.place_structure(
        hf_sim::structures::StructureKind::Stockpile,
        at(31),
        hf_sim::world::Material::AIR,
        false,
    );
    for s in w.structures.iter_mut().filter(|s| s.pos == at(31)) {
        s.progress = 1.0;
    }
    bush(&mut w, at(32), 0.5);
    let cycle = choose(&mut w);
    assert!(
        cycle
            .options
            .iter()
            .any(|c| c.chosen && c.cycle == "stock_the_store"),
        "{cycle:#?}"
    );
    w.agents[0].needs.hunger = 0.7;
    carry_out(&mut w, true);
    assert!(matches!(w.agents[0].activity, Activity::Idle));
    assert!(w
        .items
        .iter()
        .any(|i| i.kind == ItemKind::Berries && i.place == ItemPlace::Ground(at(32))));
}

#[test]
fn independence_changes_an_actual_choice_and_its_counterfactual() {
    for independence in [0., 1.] {
        let mut w = meadow();
        w.autonomy_metrics.enabled = true;
        w.policy.repair = 0.30;
        w.policy.personality = true;
        w.policy.wander = 0.;
        w.agents[0].dispositions.as_mut().unwrap().independence = independence;
        w.place_structure(StructureKind::Stockpile, at(40), Material::AIR, false);
        let s = w.structures.last_mut().unwrap();
        s.condition = 0.4;
        w.agents[0]
            .knowledge
            .note(Known::Structure(s.id), s.pos, w.meta.tick, s.kind as u16);
        known(&mut w, ItemKind::Plank, at(35), 1.);
        let cycle = choose(&mut w);
        let repair = cycle.options.iter().find(|o| o.cycle == "chore").unwrap();
        assert_eq!(repair.chosen, independence > 0.5, "{cycle:#?}");
        // The personality-neutral repair score is 0.204, just above loitering.
        assert!((repair.score - repair.terms[4] - 0.204).abs() < 1e-5);
        assert_eq!(w.autonomy_metrics.pivotal[4], u64::from(independence < 0.5));
    }
}

#[test]
fn anticipation_prices_travel_without_discounting_an_urgent_meal() {
    let mut w = meadow();
    w.policy.anticipation = true;
    w.place_structure(StructureKind::Stockpile, at(40), Material::AIR, false);
    let s = w.structures.last_mut().unwrap();
    s.condition = 0.4;
    w.agents[0]
        .knowledge
        .note(Known::Structure(s.id), s.pos, w.meta.tick, s.kind as u16);
    let mut hungry = w.clone();
    let cycle = choose(&mut w);
    assert!(cycle
        .options
        .iter()
        .any(|o| o.cycle == "chore" && o.terms[2] < 0. && o.duration > 400));
    hungry.agents[0].needs.hunger = 0.1;
    known(&mut hungry, ItemKind::Meal, at(31), 1.);
    let crisis = choose(&mut hungry);
    assert!(crisis
        .options
        .iter()
        .any(|o| o.cycle == "go_for_meals" && o.chosen && o.terms[2] == 0.));
}

fn sensory_meadow() -> World {
    let mut w = meadow();
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.agents[0].born = -(TICKS_PER_YEAR as i64 * 30);
    w
}

#[test]
fn taste_is_learned_only_by_eating_and_can_reverse_a_later_choice() {
    for quality in [0.0, 1.0] {
        let mut w = sensory_meadow();
        let eaten = known(&mut w, ItemKind::Berries, at(30), 1.);
        w.items.last_mut().unwrap().quality = quality;
        w.agents[0].activity = Activity::Eating {
            item: eaten,
            ticks_left: 1,
        };
        act::step(&mut w);
        w.agents[0].idle_ticks = 0;
        w.agents[0].needs.hunger = 0.55;
        let berry = known(&mut w, ItemKind::Berries, at(31), 1.);
        let root = known(&mut w, ItemKind::Root, at(29), 1.);
        // The future stack has the opposite quality. It has not been tasted.
        w.items
            .iter_mut()
            .find(|it| it.id == berry)
            .unwrap()
            .quality = 1. - quality;
        let mut control = w.clone();
        control.policy.senses = false;
        let mut urgent = w.clone();
        urgent.agents[0].needs.hunger = 0.1;
        let urgent_choice = choose(&mut urgent);
        assert!(urgent_choice.options.iter().all(|o| o.recall.weight == 0.));
        let expected = if quality > 0.5 { berry } else { root };
        let c = choose(&mut w);
        assert!(
            matches!(&w.agents[0].activity,Activity::Going{then,..} if matches!(**then,Activity::Eating{item,..} if item==expected)),
            "{c:#?}"
        );
        assert!(c
            .options
            .iter()
            .any(|o| o.recall.label == "remembered the taste"
                && (o.recall.weight > 0.) == (quality > 0.5)));
        if quality > 0.5 {
            assert!(c.because.iter().any(|s| s.contains("remembered the taste")));
        }
        choose(&mut control);
        assert!(
            matches!(&control.agents[0].activity,Activity::Going{then,..} if matches!(**then,Activity::Eating{item,..} if item==root))
        );
    }
}

#[test]
fn smell_is_personal_and_fades_even_while_the_meal_is_still_known() {
    use hf_sim::{
        experience::senses::recall,
        intent::{Purpose, Target},
        systems::perceive,
    };
    let mut w = sensory_meadow();
    w.spawn_agent(Species::Person, at(30));
    let id = known(&mut w, ItemKind::Meal, at(33), 1.);
    let goal = Target {
        purpose: Purpose::Eat,
        at: at(33),
        id: Some(id.0),
    };
    w.agents[0].needs.hunger = 0.4;
    w.agents[1].needs.hunger = 0.9;
    for _ in 0..20 {
        perceive::step(&mut w);
        w.meta.tick += 1;
    }
    let effect =
        |w: &World, i: usize| recall(&w.agents[i], w.meta.tick, goal, Dispositions::default());
    assert!(w.agents[1].knowledge.get(Known::Item(id)).is_some());
    assert!(effect(&w, 0).weight > 0.);
    assert_eq!(effect(&w, 0).label, "smelled a meal");
    assert_eq!(effect(&w, 1).weight, 0.);
    w.meta.tick += TICKS_PER_HOUR;
    assert!(w.agents[0].knowledge.get(Known::Item(id)).is_some());
    assert_eq!(effect(&w, 0).weight, 0.);
}

#[test]
fn the_same_cry_can_draw_one_listener_and_repel_another() {
    use hf_sim::{
        experience::senses::recall,
        intent::{Purpose, Target},
        mind::feelings::FeelingKind,
        systems::perceive,
    };
    let mut w = sensory_meadow();
    w.spawn_agent(Species::Person, at(30));
    w.spawn_agent(Species::Person, at(59));
    w.sounds.push(perceive::Sound::scream(at(35), None, None));
    perceive::hear(&mut w);
    let goal = Target {
        purpose: Purpose::Investigate,
        at: at(35),
        id: None,
    };
    let approach = Dispositions {
        warmth: 1.,
        caution: 0.,
        ..Default::default()
    };
    let wary = Dispositions {
        warmth: 0.,
        caution: 1.,
        ..Default::default()
    };
    let effect = |w: &World, i: usize, d| recall(&w.agents[i], w.meta.tick, goal, d).weight;
    assert!(effect(&w, 0, approach) > 0.);
    let initial = effect(&w, 1, wary);
    assert!(initial < 0.);
    w.agents[1]
        .feelings
        .feel(FeelingKind::Fear, None, 0.9, w.meta.tick, None);
    assert!(effect(&w, 1, wary) < initial);
    assert_eq!(effect(&w, 2, approach), 0.);
    w.meta.tick += TICKS_PER_HOUR;
    assert_eq!(effect(&w, 0, approach), 0.);
}

#[test]
fn wet_contact_differs_from_seeing_water_and_survives_serialization() {
    use hf_sim::{
        experience::senses::recall,
        intent::{Purpose, Target},
        systems::perceive,
        world::TileFlags,
    };
    let mut w = sensory_meadow();
    w.spawn_agent(Species::Person, at(31));
    let mut t = w.grid.get(at(30));
    t.flags = TileFlags(TileFlags::WATER);
    w.grid.set(at(30), t);
    for _ in 0..20 {
        perceive::step(&mut w);
        w.meta.tick += 1;
    }
    let saved = serde_json::to_vec(&w.agents[0].experience).unwrap();
    w.agents[0].experience = serde_json::from_slice(&saved).unwrap();
    let goal = Target {
        purpose: Purpose::Work,
        at: at(30),
        id: None,
    };
    let effect = |i: usize| recall(&w.agents[i], w.meta.tick, goal, Default::default());
    assert_eq!(effect(0).label, "felt water underfoot");
    assert!(effect(0).weight < 0.);
    assert_eq!(effect(1).weight, 0.);
}

#[test]
fn a_work_sound_carries_no_recipe_or_personal_sighting() {
    use hf_sim::{
        events::{EventKind, Severity},
        mind::{Reading, SoundKind},
        systems::perceive,
    };
    let mut w = sensory_meadow();
    let worker = w.spawn_agent(Species::Person, at(34));
    let event = w.events.push(
        w.meta.tick,
        Some(at(34)),
        Severity::Minor,
        EventKind::Crafted {
            agent: worker,
            kind: ItemKind::Plank,
            tier: 1,
        },
    );
    w.last_events = w.events.drain();
    let mut old = w.clone();
    old.policy = DecisionPolicy::previous();
    for world in [&mut w, &mut old] {
        perceive::hear(world);
        let listener = &world.agents[0];
        assert_eq!(
            listener
                .learning
                .observations
                .iter()
                .any(|o| o.pos == at(34)
                    && o.event == Some(event)
                    && o.reading == Some(Reading::Heard(SoundKind::Workshop))),
            world.policy.version >= 3
        );
        assert!(listener.knowledge.get(Known::Agent(worker)).is_none());
        assert!(listener.techniques.list.is_empty());
        assert!(world.agents[1]
            .learning
            .observations
            .iter()
            .all(|o| o.event != Some(event)));
    }
}

#[test]
fn remembering_company_applies_to_the_person_and_survives_sleep() {
    use hf_sim::{
        experience::senses::recall,
        intent::{Purpose, Target},
        mind::{MemKind, Subject},
    };
    let mut w = sensory_meadow();
    let friend = w.spawn_agent(Species::Person, at(33));
    let stranger = w.spawn_agent(Species::Person, at(33));
    let a = &mut w.agents[0];
    let now = w.meta.tick;
    a.remember(
        now,
        MemKind::Company,
        Subject::Person(friend),
        0.8,
        0.9,
        None,
    );
    let weight = |a: &hf_sim::agents::Agent, id| {
        recall(
            a,
            now,
            Target {
                purpose: Purpose::Talk,
                at: at(33),
                id: Some(id),
            },
            Default::default(),
        )
        .weight
    };
    assert!(weight(a, friend.0) > 0.);
    assert_eq!(weight(a, stranger.0), 0.);
    a.memories.consolidate(now, false, false);
    assert!(a.memories.short.is_empty());
    assert!(weight(a, friend.0) > 0.);
    assert_eq!(weight(a, stranger.0), 0.);
}

#[test]
fn changing_the_clock_alone_does_not_reroll_a_walk() {
    let mut w = meadow();
    w.policy = DecisionPolicy::enhanced();
    let mut later = w.clone();
    later.meta.tick += 40;
    let walk = |w: &mut World| {
        choose(w)
            .options
            .into_iter()
            .find(|o| o.cycle == "wander")
            .unwrap()
    };
    let (a, b) = (walk(&mut w), walk(&mut later));
    assert_eq!(a.what, b.what);
    assert_eq!(a.base, b.base);
}

#[test]
fn familiarity_can_shift_a_close_choice_without_overriding_a_strong_preference() {
    use hf_sim::{
        intent::{Outcome, Purpose, Record, Target},
        systems::settlement,
    };
    let mut w = meadow();
    w.policy = DecisionPolicy::enhanced();
    w.agents[0].dispositions = Some(Dispositions {
        curiosity: 1.,
        caution: 0.,
        ..Default::default()
    });
    for plot in [at(27), at(33)] {
        let hf_sim::plants::Gives::Crop(k, _) =
            hf_sim::systems::plants::crop_for(&w, plot).lore().gives
        else {
            panic!()
        };
        let lot = w.create_item(k, 1, ItemPlace::Ground(at(30)), 0.6, "seed");
        w.agents[0]
            .knowledge
            .note(Known::Item(lot), at(30), w.meta.tick, k as u16);
    }
    let first = settlement::make(&mut w, DesignationKind::Sow, at(27), 6);
    let second = settlement::make(&mut w, DesignationKind::Sow, at(33), 6);
    let (x, y) = (first.id.0, second.id.0);
    w.designations.extend([first, second]);
    let pick = |mut w: World| {
        choose(&mut w);
        w.agents[0].intent.active.unwrap().target.id
    };
    assert_eq!(pick(w.clone()), Some(x));
    for i in 1..=3 {
        w.agents[0].intent.history.push(Record {
            tick: w.meta.tick - 400 + i * 100,
            target: Target {
                purpose: Purpose::Work,
                id: Some(300 + i as u32),
                at: at(27),
            },
            aim: None,
            outcome: Outcome::Completed,
            score: 1.,
        });
    }
    assert_eq!(pick(w.clone()), Some(y));
    let mut control = w.clone();
    control.policy.exploration = false;
    assert_eq!(pick(control), Some(x));
    w.designations[1].priority = 1;
    assert_eq!(pick(w), Some(x));
}

fn hear_cry(warmth: f32, curiosity: f32, caution: f32) -> World {
    cry_in_meadow(warmth, curiosity, caution, true)
}

fn cry_in_meadow(warmth: f32, curiosity: f32, caution: f32, familiar: bool) -> World {
    use hf_sim::systems::perceive;
    let mut w = sensory_meadow();
    w.agents[0].dispositions = Some(Dispositions {
        warmth,
        curiosity,
        caution,
        ..Default::default()
    });
    // A walk over already covered ground offers little novelty.
    // Sample the real perception stripes before the cry, with no food or people.
    if familiar {
        w.meta.tick -= 49 * u64::from(perceive::STRIPE);
        for y in (18..=42).step_by(4) {
            for x in (18..=42).step_by(4) {
                w.agents[0].pos = TilePos::new(x, y, 2);
                w.meta.tick += u64::from(perceive::STRIPE);
                perceive::step(&mut w);
            }
        }
        w.agents[0].pos = at(30);
    }
    w.sounds.push(perceive::Sound::scream(at(34), None, None));
    perceive::hear(&mut w);
    w
}

#[test]
fn a_cry_does_not_identify_a_victim_or_force_concern() {
    use hf_sim::{experience, intent::Purpose};
    let mut fresh = cry_in_meadow(0., 1., 0., false);
    let choice = choose(&mut fresh);
    assert!(choice
        .options
        .iter()
        .any(|o| o.cycle == "investigate" && !o.chosen));
    assert_eq!(
        fresh.agents[0].intent.active.unwrap().target.purpose,
        Purpose::Wander
    );
    let mut cold = hear_cry(0., 0., 0.);
    assert_eq!(experience::investigate(&cold, 0), None);
    assert!(choose(&mut cold)
        .options
        .iter()
        .all(|o| o.cycle != "investigate"));
    for (warmth, curiosity, goal) in [(1., 0., Purpose::Investigate), (0., 1., Purpose::Observe)] {
        let mut w = hear_cry(warmth, curiosity, 0.);
        let decision = choose(&mut w);
        assert_eq!(
            w.agents[0].intent.active.unwrap().target.purpose,
            goal,
            "{decision:?}"
        );
        assert!(w.agents[0]
            .knowledge
            .map
            .keys()
            .all(|k| !matches!(k, Known::Agent(_))));
    }
}

#[test]
fn a_curiosity_visit_ends_on_discovery_of_family_or_absence() {
    use hf_sim::intent::Purpose;
    let looking = |a: &Activity| {
        matches!(
            a,
            Activity::Staying {
                why: hf_sim::mind::Stay::LookingAbout,
                ..
            }
        )
    };
    let mut w = hear_cry(0., 1., 0.);
    choose(&mut w);
    assert_eq!(
        w.agents[0].intent.active.unwrap().target.purpose,
        Purpose::Observe
    );
    for _ in 0..200 {
        movement::step(&mut w);
        act::step(&mut w);
        w.meta.tick += 1;
        if looking(&w.agents[0].activity) {
            break;
        }
    }
    assert_eq!(w.agents[0].pos, at(34));
    assert!(looking(&w.agents[0].activity));
    let mut empty = w.clone();
    act::step(&mut empty);
    assert!(!looking(&empty.agents[0].activity));
    let stranger = w.spawn_agent(Species::Person, at(35));
    w.agents[1].body.illness = Some(Illness {
        severity: 0.7,
        since: w.meta.tick,
        kind: Default::default(),
        treated: None,
    });
    act::step(&mut w);
    assert!(looking(&w.agents[0].activity));
    let mut moved = w.clone();
    moved.agents[1].pos = at(44);
    act::step(&mut moved);
    assert!(!looking(&moved.agents[0].activity));
    let mut healer = w.clone();
    healer.agents[0].duties.held.push(Role::Healer);
    act::step(&mut healer);
    assert!(!looking(&healer.agents[0].activity));
    let mut lingering = w.clone();
    for _ in 0..60 {
        lingering.meta.tick += 1;
        act::step(&mut lingering);
    }
    assert!(!looking(&lingering.agents[0].activity));
    w.agents[0].partner = Some(stranger);
    act::step(&mut w);
    assert!(!looking(&w.agents[0].activity));
}

#[test]
fn refreshed_evidence_is_not_buried_and_unknown_noise_is_not_a_cry() {
    use hf_sim::{experience, mind::ObservationKind, systems::perceive};
    let mut w = hear_cry(1., 0., 0.);
    let mut sample = *w.agents[0].learning.observations.last().unwrap();
    sample.kind = ObservationKind::Wetness;
    sample.reading = None;
    for x in 2..24 {
        sample.pos = at(x);
        w.agents[0].learning.observe(sample);
    }
    w.meta.tick += TICKS_PER_HOUR;
    w.sounds.push(perceive::Sound::scream(at(34), None, None));
    perceive::hear(&mut w);
    assert_eq!(experience::investigate(&w, 0).unwrap().0, at(34));
    w.agents[0].learning.observations[0].reading = None;
    assert!(experience::investigate(&w, 0).is_none());
}

#[test]
fn a_contact_line_keeps_the_heard_origin_and_expires() {
    use hf_sim::{
        systems::perceive,
        view::senses::{Channel, Trace},
    };
    let mut w = sensory_meadow();
    let id = w.agents[0].id;
    w.sense_trace = Some(Trace::default());
    w.sounds.push(perceive::Sound::scream(at(34), None, None));
    perceive::hear(&mut w);
    w.agents[0].pos = at(24);
    let trace = w.sense_trace.as_ref().unwrap();
    let ray = trace.rays(id, w.meta.tick).next().unwrap();
    assert_eq!(
        (ray.channel, ray.from, ray.to),
        (Channel::Hearing, at(30), at(34))
    );
    assert_eq!(trace.rays(id, w.meta.tick + 101).count(), 0);
}

/// A settler who holds that strangers are to be welcomed, with a strangers' band camped `gap`
/// tiles east of them. Someone else has already glanced at the camp, so the band carries its
/// `sighted` flag; the settler themselves has not been shown the band.
fn camp_beyond_sight(gap: i32) -> (World, hf_sim::ids::AgentId) {
    let mut w = meadow();
    let home = w.found_community(at(30));
    w.agents[0].community = Some(home);
    w.agents[0]
        .beliefs
        .hold(Topic::Strangers, -0.8, 0.9, Source::Event(EventId(3)), 0);
    let camp = at(30 + gap);
    let stranger = w.spawn_agent(Species::Person, camp);
    w.agents.last_mut().unwrap().band = Some(1);
    let tick = w.meta.tick;
    w.bands.push(Band {
        id: 1,
        site: 0,
        site_name: "the test band".into(),
        members: vec![stranger],
        size: 1,
        camp,
        state: BandState::Camped(tick),
        formed: tick,
        want: 6,
        taken: 0,
        lost: 0,
        sighted: true,
        welcomed: false,
        pursuits: vec![],
        raiders: vec![],
        rations: Vec::new(),
        envoys: vec![],
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: vec![],
        host: false,
        captives: vec![],
        heard: vec![],
    });
    (w, stranger)
}

fn offers_welcome(c: &Cycle) -> bool {
    c.options.iter().any(|o| o.cycle == "welcome")
}

/// Someone else glancing at a camp is not the settler's own knowledge: a person who has seen
/// none of the strangers and holds no memory of where they are has nowhere to walk out to, so
/// going out to them is not among their choices (D180). Control: the
/// same camp, once they have seen a member, is offered, and so is one they remember.
#[test]
fn nobody_goes_out_to_a_camp_they_have_not_seen() {
    let (mut w, _) = camp_beyond_sight(32);
    assert!(
        !hf_sim::mind::perception::can_see(&w.grid, w.agents[0].pos, at(62)),
        "the camp is out of sight"
    );
    let c = choose(&mut w);
    assert!(
        !offers_welcome(&c),
        "went out to a camp they know nothing of: {c:#?}"
    );

    // Control 1: they remember a member being there.
    let (mut w, stranger) = camp_beyond_sight(32);
    let tick = w.meta.tick;
    w.agents[0]
        .knowledge
        .note(Known::Agent(stranger), at(62), tick, 0);
    let c = choose(&mut w);
    assert!(offers_welcome(&c), "a remembered camp is offered: {c:#?}");

    // Control 2: a member within sight.
    let (mut w, _) = camp_beyond_sight(10);
    let c = choose(&mut w);
    assert!(offers_welcome(&c), "a camp in view is offered: {c:#?}");
}

/// A mining order on a face of rock with no open ground beside it, in a block of stone: the
/// planner would stand them nowhere, so taking it up could only fail, again and again. It is set
/// aside at the choice, with the reason. Control: the same order with one open tile at the face
/// is a choice.
#[test]
fn an_order_on_a_face_with_nowhere_to_stand_is_set_aside() {
    let rock = |way_in: bool| {
        let mut w = meadow();
        let home = w.found_community(at(30));
        w.agents[0].community = Some(home);
        let face = at(40);
        for dy in -3..=3 {
            for dx in -3..=3 {
                let p = face.offset(dx, dy, 0);
                // The way in, when there is one, is a lane through the block to the face.
                if !(way_in && dy == 0 && dx < 0) {
                    w.grid.set(
                        p,
                        Tile {
                            material: Material::GRANITE,
                            shape: Shape::Wall,
                            flags: TileFlags(0),
                        },
                    );
                }
            }
        }
        w.rebuild_caches();
        w.ensure_nav();
        let mut d = hf_sim::systems::settlement::make(&mut w, DesignationKind::Mine, face, 9);
        d.community = Some(home);
        w.designations.push(d);
        w
    };
    let work = |c: &Cycle| {
        c.options
            .iter()
            .find(|o| o.cycle == "work")
            .map(|o| (o.rejected, o.score))
    };
    let mut buried = rock(false);
    let c = choose(&mut buried);
    assert_eq!(
        work(&c).map(|w| w.0),
        Some(Some("no way there they know of")),
        "{c:#?}"
    );
    // Control: a lane through the block to the face, reachable from where they stand.
    let mut open = rock(true);
    let c = choose(&mut open);
    let (rejected, score) = work(&c).expect("the order is offered");
    assert_eq!(rejected, None, "{c:#?}");
    assert!(score > 0.0, "{c:#?}");
}

/// #1820: the clean part and remembered room layout are the same; hidden dirt alone
/// cannot make the settler choose a personal sweep. A standing order needs no new sighting.
#[test]
fn sweeping_is_prompted_by_visible_dirt_or_a_known_order() {
    use hf_sim::society::HousePlan;
    use hf_sim::systems::{perceive, settlement};
    let visible = at(33);
    let behind_wall = at(37);
    let fixture = |visible_dirt, hidden_dirt, posted| {
        let mut w = meadow();
        let cid = w.found_community(at(30));
        let person = w.agents[0].id;
        w.agents[0].community = Some(cid);
        let floor = vec![visible, behind_wall];
        assert_eq!(hf_sim::houses::heart(&floor), Some(visible));
        w.communities[0].house_plans.push(HousePlan {
            floor,
            ..Default::default()
        });
        for y in 28..=32 {
            w.grid
                .set(TilePos::new(34, y, 2), Tile::solid(Material::GRANITE));
        }
        w.floor_dirt.insert(visible, visible_dirt);
        w.floor_dirt.insert(behind_wall, hidden_dirt);
        w.rebuild_caches();
        w.nav = None;
        w.ensure_nav();
        let a = &w.agents[0];
        let nav = w.nav.as_ref().unwrap();
        assert!(nav.reach(a.pos, behind_wall));
        assert!(hf_sim::mind::perception::line_of_sight(
            &w.grid, a.pos, visible
        ));
        assert!(!hf_sim::mind::perception::line_of_sight(
            &w.grid,
            a.pos,
            behind_wall
        ));
        assert!(perceive::sight_radius(&w, a, w.meta.tick) >= behind_wall.dist(a.pos));
        if posted {
            let mut d = settlement::make(&mut w, DesignationKind::Sweep(visible), visible, 7);
            d.community = Some(cid);
            d.owner = Some(person);
            w.designations.push(d);
        }
        choose(&mut w)
    };
    let wants_sweep = |cycle: &Cycle| {
        cycle.options.iter().any(|o| {
            o.cycle == "chore" && o.what.contains("sweep the floor") && o.rejected.is_none()
        })
    };
    assert!(
        !wants_sweep(&fixture(0.1, 0.0, false)),
        "clean visible floor"
    );
    assert!(
        wants_sweep(&fixture(0.5, 0.0, false)),
        "visible dirt still prompts a sweep"
    );
    let known = fixture(0.1, 0.5, true);
    assert!(
        known
            .options
            .iter()
            .any(|o| { o.cycle == "work" && o.what.contains("sweeping") && o.rejected.is_none() }),
        "{known:#?}"
    );
    // Run the positive controls first so a red baseline specifically diagnoses the leak.
    for hidden in [0.35, 0.5] {
        assert!(
            !wants_sweep(&fixture(0.1, hidden, false)),
            "hidden dirt must not put a personal sweep over its trigger threshold"
        );
    }
}
