//! P1 gates (docs/design-peoples.md section 2): body plans as data that the body simulation
//! reads, one part vocabulary that old saves still load into, and a body block in the genome
//! whose size changes how fast a person gets hungry and cold.

use hf_sim::body::{Part, Wound, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::genetics::{body, Genome};
use hf_sim::ids::{AgentId, CommunityId, StructureId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::knowledge::{Known, SEEN_DOWN};
use hf_sim::mind::{Activity, Dispositions};
use hf_sim::plan::{biped, parse, plans, PartFilter, PartId, Role};
use hf_sim::structures::StructureKind;
use hf_sim::systems::{act, decide, movement, settlement};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{DesignationId, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[test]
fn human_plan_matches_old_parts() {
    let b = biped();
    let ids: Vec<PartId> = b.parts.iter().map(|d| d.id).collect();
    assert_eq!(
        ids,
        vec![
            Part::HEAD,
            Part::TORSO,
            Part::ARM_L,
            Part::ARM_R,
            Part::LEG_L,
            Part::LEG_R
        ]
    );
    let words: Vec<&str> = ids.iter().map(|p| p.label()).collect();
    assert_eq!(
        words,
        [
            "head",
            "chest",
            "left arm",
            "right arm",
            "left leg",
            "right leg"
        ]
    );
    assert_eq!(b.hands(), 2.0);
}

#[test]
fn every_built_in_plan_loads() {
    let ps = plans();
    assert_eq!(ps.len(), 12);
    // The skeletons; the beasts' other kinds are checked in tests/body_kinds.rs (#423).
    for p in ps.iter().filter(|p| p.for_people()) {
        assert!(p.has(PartId::HEAD) && p.has(PartId::TORSO), "{}", p.id);
        assert!(p.hands() >= 2.0, "{}", p.id);
    }
    let four = hf_sim::plan::plan("four_armed").unwrap();
    assert_eq!(four.hands(), 3.0, "four arms are three hands' worth");
    assert!(hf_sim::plan::plan("winged")
        .unwrap()
        .parts
        .iter()
        .any(|d| d.roles.contains(&Role::Fly)));
}

#[test]
fn bad_plans_are_refused() {
    let ok = "id = \"x\"\ncell = 48\ntiles = 1\n";
    let part = |id: &str, roles: &str, w: u32| {
        format!("[[part]]\nid = \"{id}\"\nroles = [{roles}]\nwound_weight = {w}\n")
    };
    let full = format!(
        "{ok}{}{}{}{}{}",
        part("head", "\"sense\"", 8),
        part("torso", "\"vital\"", 30),
        part("arm_l", "\"manipulate\"", 10),
        part("arm_r", "\"manipulate\"", 10),
        part("leg_l", "\"locomote\"", 12)
    );
    assert!(parse("x", &full).is_ok());
    let headless = full.replace("id = \"head\"", "id = \"tail\"");
    assert!(parse("x", &headless).is_err(), "no head");
    let one_hand = full.replace(
        "id = \"arm_r\"\nroles = [\"manipulate\"]",
        "id = \"arm_r\"\nroles = [\"balance\"]",
    );
    assert!(parse("x", &one_hand).is_err(), "one hand");
    let unknown = full.replace("id = \"leg_l\"", "id = \"fin\"");
    assert!(parse("x", &unknown).is_err(), "unknown part");
    let unhurtable = full.replace("wound_weight = 30", "wound_weight = 0");
    assert!(
        parse("x", &unhurtable).is_err(),
        "a part that cannot be hurt"
    );
    assert!(parse("y", &full).is_err(), "id must match the file");
}

#[test]
fn old_part_names_still_load() {
    for (old, id) in [
        ("Head", Part::HEAD),
        ("Torso", Part::TORSO),
        ("LeftArm", Part::ARM_L),
        ("RightArm", Part::ARM_R),
        ("LeftLeg", Part::LEG_L),
        ("RightLeg", Part::LEG_R),
    ] {
        let p: PartId = serde_json::from_str(&format!("\"{old}\"")).unwrap();
        assert_eq!(p, id);
    }
    let w = Wound {
        part: Part::LEG_R,
        kind: WoundKind::Break,
        severity: 0.5,
        bleeding: 0.0,
        infected: false,
        since: 3,
        by: None,
        tissue: hf_sim::body::Tissue::Bone,
        treated: Some(hf_sim::body::Treatment::Splinted),
        in_anger: false,
    };
    let bytes = rmp_serde::to_vec_named(&w).unwrap();
    let back: Wound = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(back, w);
}

#[test]
fn wounds_land_on_plan_parts() {
    let mut r = ChaCha8Rng::seed_from_u64(7);
    for p in plans() {
        for _ in 0..500 {
            let any = p.random_part(&mut r, PartFilter::Any);
            assert!(p.has(any), "{} {:?}", p.id, any);
            let leg = p.random_part(&mut r, PartFilter::Role(Role::Locomote));
            assert!(
                p.parts
                    .iter()
                    .any(|d| d.id == leg && d.roles.contains(&Role::Locomote)),
                "{} {:?}",
                p.id,
                leg
            );
        }
    }
    // The coils of a serpentine body take most of what lands below.
    let s = hf_sim::plan::plan("serpentine").unwrap();
    assert_eq!(
        s.random_part(&mut r, PartFilter::Role(Role::Locomote)),
        PartId::by_key("coil").unwrap()
    );
}

#[test]
fn same_genome_same_body_and_children_resemble() {
    let mut r = ChaCha8Rng::seed_from_u64(11);
    let mum = Genome::random(&mut r);
    let dad = Genome::random(&mut r);
    let a = Genome::inherit(&mum, &dad, &mut ChaCha8Rng::seed_from_u64(5));
    let b = Genome::inherit(&mum, &dad, &mut ChaCha8Rng::seed_from_u64(5));
    assert_eq!(a, b, "same parents and stream, same child");
    let mut from_parent = 0;
    for k in 0..hf_sim::genetics::BODY {
        if a.body[k] == mum.body[k] || a.body[k] == dad.body[k] {
            from_parent += 1;
        }
    }
    assert!(
        from_parent >= 6,
        "{from_parent} of 8 body loci from a parent"
    );
    // Old genomes without a body block read as the middle of every range.
    let old: Genome = serde_json::from_str(&format!("{{\"loci\":{:?}}}", mum.loci)).unwrap();
    assert_eq!(old.body, [128; 8]);
}

#[test]
fn size_scales_hunger_and_cold() {
    let mut small = Genome::default();
    small.body[body::SIZE] = 0;
    small.loci[hf_sim::genetics::locus::BUILD] = 0;
    let mut big = small;
    big.body[body::SIZE] = 255;
    big.loci[hf_sim::genetics::locus::BUILD] = 255;
    assert!((small.mass_kg() - 51.0).abs() < 0.01 && (big.mass_kg() - 79.0).abs() < 0.01);
    let ratio = big.hunger_scale() / small.hunger_scale();
    assert!(
        (ratio - hf_sim::fmath::Det::d_powf(79.0f32 / 51.0, 0.75)).abs() < 1e-4,
        "{ratio}"
    );
    assert!(small.heat_loss() > 1.0 && big.heat_loss() < 1.0);
    // Through the needs system: the bigger body is hungrier after a day awake.
    let mut w = hf_sim::World::generate(3901, hf_sim::world::gen::GenParams::small());
    w.meta.founding_site = hf_sim::ids::TilePos::new(30, 30, 2);
    let ids = w.found_party(2);
    let ia = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let ib = w.agents.iter().position(|a| a.id == ids[1]).unwrap();
    for (i, g) in [(ia, small), (ib, big)] {
        w.agents[i].genome = g;
        w.agents[i].traits = Default::default();
        w.agents[i].needs.hunger = 1.0;
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    for _ in 0..hf_sim::time::TICKS_PER_HOUR * 4 {
        w.meta.tick += 1;
        hf_sim::systems::needs::step(&mut w);
    }
    let (ha, hb) = (
        1.0 - w.agents[ia].needs.hunger,
        1.0 - w.agents[ib].needs.hunger,
    );
    assert!((hb / ha - ratio).abs() < 0.02, "{hb} / {ha} vs {ratio}");
}

#[test]
fn capacities_follow_the_parts() {
    use hf_sim::body::{Ailment, Body, PartState, Tissue};
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    let whole = Body::default().capacities();
    assert_eq!(
        (whole.moving, whole.manipulation, whole.sight),
        (1.0, 1.0, 1.0)
    );

    let mut b = Body::default();
    b.parts.insert(PartId::LEG_L, PartState::Lost);
    let c = b.capacities();
    assert!(near(c.moving, 0.6) && near(c.manipulation, 1.0), "{c:?}");

    let mut b = Body::default();
    b.parts.insert(PartId::ARM_R, PartState::Scarred);
    assert!(near(b.capacities().manipulation, 0.85));

    let mut b = Body::default();
    b.ailments.push(Ailment::DimEyes);
    assert!(near(b.capacities().sight, 0.6));

    let mut b = Body::default();
    b.wounds.push(Wound {
        part: PartId::LEG_L,
        kind: WoundKind::Break,
        severity: 0.6,
        bleeding: 0.0,
        infected: false,
        since: 0,
        by: None,
        tissue: Tissue::Bone,
        treated: None,
        in_anger: false,
    });
    assert!(b.capacities().moving < 0.6);
    b.wounds.clear();
    assert_eq!(b.capacities().moving, 1.0);
}

#[test]
fn pain_sums_wounds_by_depth_and_eases_with_treatment() {
    use hf_sim::body::{Body, Tissue};

    fn wound(severity: f32, kind: WoundKind, tissue: Tissue) -> Wound {
        Wound {
            part: Part::TORSO,
            kind,
            severity,
            bleeding: 0.0,
            infected: false,
            since: 0,
            by: None,
            tissue,
            treated: None,
            in_anger: false,
        }
    }

    let whole = Body::default();
    assert_eq!(whole.pain(0, 0), 0.0);

    let mut skin_cut = Body::default();
    skin_cut
        .wounds
        .push(wound(0.3, WoundKind::Cut, Tissue::Skin));

    let mut bone_break = Body::default();
    bone_break
        .wounds
        .push(wound(0.3, WoundKind::Break, Tissue::Bone));
    assert!(skin_cut.pain(0, 0) < bone_break.pain(0, 0));

    let mut three_cuts = Body::default();
    for _ in 0..3 {
        three_cuts
            .wounds
            .push(wound(0.3, WoundKind::Cut, Tissue::Skin));
    }
    assert!(three_cuts.pain(0, 0) > skin_cut.pain(0, 0));

    let unsplinted = bone_break.pain(0, 0);
    bone_break.wounds[0].treated = Some(hf_sim::body::Treatment::Splinted);
    let splinted = bone_break.pain(0, 0);
    assert!(
        (splinted - unsplinted * 0.6).abs() < 1e-5,
        "{splinted} vs {}",
        unsplinted * 0.6
    );

    let untended = bone_break.pain(10, 0);
    let tended = bone_break.pain(10, 20);
    assert!(
        (tended - untended * 0.7).abs() < 1e-5,
        "{tended} vs {}",
        untended * 0.7
    );
}

#[test]
fn a_lame_forager_takes_bench_work_instead() {
    use hf_sim::body::{PartState, Tissue};
    use hf_sim::ids::TilePos;
    use hf_sim::items::ItemKind;
    use hf_sim::mind::{techniques::Learned, Activity, Known, Technique};
    use hf_sim::plants::{Plant, PlantKind};
    use hf_sim::structures::StructureKind;
    use hf_sim::systems::{decide, settlement};
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    use hf_sim::work::{planner, recipes, DesignationKind};
    use hf_sim::world::{gen::GenParams, Material};
    use hf_sim::World;

    let home = TilePos::new(20, 20, 2);
    let bench = home.offset(-1, 0, 0);
    let mut w = World::generate(195, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.structures.clear();
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = home;
    w.rebuild_caches();
    let cid = w.found_community(home);
    w.arrive_party(1, home, Some(cid));
    w.items.clear();
    w.place_structure(StructureKind::CarpenterBench, bench, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    w.drop_item(ItemKind::Log, 1, home);
    let log = w.items[0].id;
    let at = w.tick();
    let a = &mut w.agents[0];
    let id = a.id;
    a.pos = home;
    a.from = home;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.needs.rest = 1.0;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    a.knowledge = Default::default();
    // Zeroed skills keep bench fit and forage skill equal regardless of arrival rolls (#1191).
    a.skills = Default::default();
    a.techniques
        .learn(Technique::Carpentry, Learned::Taught, 0.8, at);
    a.knowledge.note(
        Known::Structure(sid),
        bench,
        at,
        StructureKind::CarpenterBench as u16,
    );
    a.knowledge
        .note(Known::Item(log), home, at, ItemKind::Log as u16);
    let mut job = settlement::make(&mut w, DesignationKind::Craft(recipes::PLANK), bench, 1);
    job.community = Some(cid);
    w.ensure_nav();
    assert!(planner::plan_for(&w, id, &job).is_some());
    w.designations.push(job);
    for (hunger, distance, healthy, impaired) in [
        (0.7, 30, "stock_the_store", "work"),
        (0.3, 30, "go_for_meals", "go_for_meals"),
        (0.7, 2, "stock_the_store", "stock_the_store"),
    ] {
        let mut bases = [(0.0, 0.0); 2];
        for (injured, expected) in [(false, healthy), (true, impaired)] {
            let mut v = w.clone();
            let bush = home.offset(distance, 0, 0);
            v.plants
                .push(Plant::new(bush, PlantKind::BerryBush, 1.0, 1));
            let a = &mut v.agents[0];
            a.needs.hunger = hunger;
            a.knowledge.note(
                Known::FoodPlant(bush),
                bush,
                at,
                PlantKind::BerryBush as u16,
            );
            if injured {
                a.body.parts.insert(Part::LEG_L, PartState::Lost);
                a.body.wounds.push(Wound {
                    part: Part::LEG_R,
                    kind: WoundKind::Bruise,
                    severity: 0.2,
                    bleeding: 0.0,
                    infected: false,
                    since: at,
                    by: None,
                    tissue: Tissue::Muscle,
                    treated: None,
                    in_anger: false,
                });
            }
            assert!((a.body.capacities().moving - if injured { 0.5 } else { 1.0 }).abs() < 1e-5);
            let mut control = v.clone();
            decide::step(&mut control);
            v.trace_why(Some(id));
            decide::step(&mut v);
            assert_eq!(hf_sim::digest::digest(&control), hf_sim::digest::digest(&v));
            let cycle = v.why.as_ref().unwrap().latest().unwrap();
            let choice = cycle.options.iter().find(|o| o.chosen).unwrap();
            let base = |name| cycle.options.iter().find(|o| o.cycle == name).unwrap().base;
            bases[usize::from(injured)] = (base("go_for_meals"), base("stock_the_store"));
            assert_eq!(
                choice.cycle, expected,
                "injured={injured}, hunger={hunger}, distance={distance}"
            );
            if expected == "work" {
                assert!(matches!(&v.agents[0].activity, Activity::Working { plan }
                if plan.designation == v.designations[0].id));
            } else {
                assert!(matches!(v.agents[0].activity, Activity::Going { to, .. } if to == bush));
            }
        }
        // Urgent hunger keeps both food trips at full base. Routine provisioning still costs effort.
        let factor = 1.0 / (1.0 + distance as f32 * 0.5 / 10.0);
        let [(meal, stock), (hurt_meal, hurt_stock)] = bases;
        let food_factor = if hunger < 0.5 { 1.0 } else { factor };
        assert!((hurt_stock - stock * food_factor).abs() < 1e-5);
        assert!((hurt_meal - meal * food_factor).abs() < 1e-5);
    }
}

#[test]
fn a_limping_stocker_still_stocks_when_stores_run_short() {
    use hf_sim::body::{PartState, Tissue};
    use hf_sim::ids::TilePos;
    use hf_sim::items::ItemKind;
    use hf_sim::mind::memory::Memory;
    use hf_sim::mind::{techniques::Learned, Activity, Known, MemKind, Subject, Technique};
    use hf_sim::plants::{Plant, PlantKind};
    use hf_sim::structures::StructureKind;
    use hf_sim::systems::{decide, settlement};
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    use hf_sim::work::{planner, recipes, DesignationKind};
    use hf_sim::world::{gen::GenParams, Material};
    use hf_sim::World;

    let home = TilePos::new(20, 20, 2);
    let bench = home.offset(-1, 0, 0);
    let bush = home.offset(25, 0, 0);
    let mut w = World::generate(195, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.structures.clear();
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = home;
    w.rebuild_caches();
    let cid = w.found_community(home);
    w.arrive_party(1, home, Some(cid));
    w.items.clear();
    w.place_structure(StructureKind::CarpenterBench, bench, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    w.drop_item(ItemKind::Log, 1, home);
    let log = w.items[0].id;
    let at = w.tick();
    let a = &mut w.agents[0];
    let id = a.id;
    a.pos = home;
    a.from = home;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.needs.rest = 1.0;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    a.knowledge = Default::default();
    a.skills = Default::default();
    a.techniques
        .learn(Technique::Carpentry, Learned::Taught, 0.8, at);
    a.knowledge.note(
        Known::Structure(sid),
        bench,
        at,
        StructureKind::CarpenterBench as u16,
    );
    a.knowledge
        .note(Known::Item(log), home, at, ItemKind::Log as u16);
    let mut job = settlement::make(&mut w, DesignationKind::Craft(recipes::PLANK), bench, 1);
    job.community = Some(cid);
    w.ensure_nav();
    assert!(planner::plan_for(&w, id, &job).is_some());
    w.designations.push(job);
    w.plants
        .push(Plant::new(bush, PlantKind::BerryBush, 1.0, 1));
    w.ensure_nav();
    let food_days = settlement::food_days(&w, cid);
    assert!(food_days < decide::SECURE_DAYS, "{food_days}");
    assert_eq!(home.dist(bush), 25);
    assert!(w.nav.as_ref().unwrap().reach(home, bush));

    let mut stock_bases = [0.0; 2];
    for (idx, (limping, moving)) in [(false, 1.0), (true, 0.4)].into_iter().enumerate() {
        let mut v = w.clone();
        let a = &mut v.agents[0];
        a.needs.hunger = 0.49;
        a.knowledge.note(
            Known::FoodPlant(bush),
            bush,
            at,
            PlantKind::BerryBush as u16,
        );
        // Hurt at the far bush: personal foraging there is damped by the bad ground, while
        // laying in food for the empty pot still calls them out.
        a.memories.long.push(Memory {
            kind: MemKind::Hardship,
            subject: Subject::Place(bush),
            valence: -1.0,
            strength: 1.0,
            formed: at,
            reinforced: 0,
            last: at,
            origins: Vec::new(),
        });
        if limping {
            a.body.parts.insert(Part::LEG_L, PartState::Lost);
            a.body.wounds.push(Wound {
                part: Part::LEG_R,
                kind: WoundKind::Bruise,
                severity: 0.4,
                bleeding: 0.0,
                infected: false,
                since: at,
                by: None,
                tissue: Tissue::Muscle,
                treated: None,
                in_anger: false,
            });
        }
        assert!((a.body.capacities().moving - moving).abs() < 1e-5);
        let mut control = v.clone();
        decide::step(&mut control);
        v.trace_why(Some(id));
        decide::step(&mut v);
        assert_eq!(hf_sim::digest::digest(&control), hf_sim::digest::digest(&v));
        let cycle = v.why.as_ref().unwrap().latest().unwrap();
        let choice = cycle.options.iter().find(|o| o.chosen).unwrap();
        stock_bases[idx] = cycle
            .options
            .iter()
            .find(|o| o.cycle == "stock_the_store")
            .unwrap()
            .base;
        assert_eq!(
            choice.cycle, "stock_the_store",
            "limping={limping}: {cycle:?}"
        );
        assert!(!matches!(v.agents[0].activity, Activity::Loitering { .. }));
        assert!(matches!(v.agents[0].activity, Activity::Going { to, .. } if to == bush));
    }
    assert!(stock_bases[0] > 0.0);
    assert!((stock_bases[1] - stock_bases[0]).abs() < 1e-5);
}

#[test]
fn a_limping_colonist_keeps_their_own_far_order() {
    use hf_sim::body::{PartState, Tissue};
    use hf_sim::ids::TilePos;
    use hf_sim::items::ItemKind;
    use hf_sim::mind::{techniques::Learned, Activity, Known, Technique};
    use hf_sim::plants::{Plant, PlantKind};
    use hf_sim::structures::StructureKind;
    use hf_sim::systems::{decide, settlement};
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    use hf_sim::work::{planner, recipes, DesignationKind};
    use hf_sim::world::{gen::GenParams, Material};
    use hf_sim::World;

    let home = TilePos::new(20, 20, 2);
    let bench = home.offset(-1, 0, 0);
    let tree = home.offset(25, 0, 0);
    let mut w = World::generate(195, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.structures.clear();
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = home;
    w.rebuild_caches();
    let cid = w.found_community(home);
    w.arrive_party(1, home, Some(cid));
    w.items.clear();
    w.place_structure(StructureKind::CarpenterBench, bench, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    w.drop_item(ItemKind::Log, 1, home);
    let log = w.items[0].id;
    let at = w.tick();
    let a = &mut w.agents[0];
    let id = a.id;
    a.pos = home;
    a.from = home;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.needs.rest = 1.0;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    a.needs.hunger = 0.9;
    a.knowledge = Default::default();
    a.skills = Default::default();
    a.techniques
        .learn(Technique::Carpentry, Learned::Taught, 0.8, at);
    a.knowledge.note(
        Known::Structure(sid),
        bench,
        at,
        StructureKind::CarpenterBench as u16,
    );
    a.knowledge
        .note(Known::Item(log), home, at, ItemKind::Log as u16);
    a.body.parts.insert(Part::LEG_L, PartState::Lost);
    a.body.wounds.push(Wound {
        part: Part::LEG_R,
        kind: WoundKind::Bruise,
        severity: 0.4,
        bleeding: 0.0,
        infected: false,
        since: at,
        by: None,
        tissue: Tissue::Muscle,
        treated: None,
        in_anger: false,
    });
    assert!((a.body.capacities().moving - 0.4).abs() < 1e-5);
    let mut bench_job = settlement::make(&mut w, DesignationKind::Craft(recipes::PLANK), bench, 1);
    bench_job.community = Some(cid);
    w.plants.push(Plant::new(tree, PlantKind::Tree, 1.0, 7));
    w.ensure_nav();
    assert!(planner::plan_for(&w, id, &bench_job).is_some());
    w.designations.push(bench_job);

    for (owner, takes_tree) in [(None, false), (Some(id), true)] {
        let mut v = w.clone();
        let mut chop = settlement::make(&mut v, DesignationKind::Chop, tree, 9);
        chop.community = Some(cid);
        chop.owner = owner;
        let chop_id = chop.id;
        assert!(planner::plan_for(&v, id, &chop).is_some());
        v.designations.push(chop);
        let mut control = v.clone();
        decide::step(&mut control);
        v.trace_why(Some(id));
        decide::step(&mut v);
        assert_eq!(hf_sim::digest::digest(&control), hf_sim::digest::digest(&v));
        let cycle = v.why.as_ref().unwrap().latest().unwrap();
        let choice = cycle.options.iter().find(|o| o.chosen).unwrap();
        assert_eq!(choice.cycle, "work", "owner={owner:?}: {cycle:?}");
        let expected = if takes_tree {
            chop_id
        } else {
            v.designations[0].id
        };
        assert!(matches!(&v.agents[0].activity, Activity::Working { plan }
            if plan.designation == expected));
    }
}

struct DownScene {
    world: World,
    haul: DesignationId,
    bed: StructureId,
    patient: AgentId,
    partner: AgentId,
    third: AgentId,
    home_cid: CommunityId,
}

// Home at (20, 20) with a bed at (19, 21); the hurt person lies 15 tiles off at (35, 20) with
// a wound of `severity`, nursed a day out when `tended` is set. A log beside a stockpile under
// a priority-9 haul order at home is what kin would take instead of going to them.
fn down_scene(down: bool, severity: f32, tended: bool) -> DownScene {
    let mut w = World::generate(4780, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.items.clear();
    w.meta.autoplan = false;
    let (patient, partner, third) = (ids[0], ids[1], ids[2]);
    let pi = w.agents.iter().position(|a| a.id == patient).unwrap();
    let ki = w.agents.iter().position(|a| a.id == partner).unwrap();
    let si = w.agents.iter().position(|a| a.id == third).unwrap();
    let home_cid = w.agents[pi].community.unwrap();
    let home = w
        .communities
        .iter()
        .find(|c| c.id == home_cid)
        .unwrap()
        .home;
    let now = w.meta.tick;

    for (i, at) in [(pi, home), (ki, home), (si, home)] {
        let a = &mut w.agents[i];
        a.pos = at;
        a.from = at;
        a.activity = Activity::Idle;
        a.idle_ticks = if i == pi { 1 } else { 0 };
        a.needs.hunger = 0.95;
        a.needs.thirst = 1.0;
        a.needs.rest = 0.9;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
        a.mood = 0.0;
        a.stress = 0.0;
        a.thoughts = Default::default();
        a.feelings = Default::default();
        a.knowledge.map.clear();
        a.traits.list.clear();
        a.dispositions = Some(Dispositions::default());
        for skill in &mut a.skills.states {
            skill.level = 0.0;
            skill.xp = 0.0;
        }
    }

    w.place_structure(
        StructureKind::Bed,
        home.offset(-1, 1, 0),
        Material::WOOD,
        false,
    );
    let bed = w.structures.last().unwrap().id;

    let lying = home.offset(15, 0, 0);
    w.agents[pi].pos = lying;
    w.agents[pi].from = lying;
    w.agents[pi].partner = Some(partner);
    w.agents[ki].partner = Some(patient);
    w.agents[pi].tended_until = if tended { now + TICKS_PER_DAY } else { 0 };
    w.agents[pi].body.wounds.push(Wound {
        part: Part::LEG_L,
        kind: WoundKind::Cut,
        severity,
        bleeding: 0.0,
        infected: false,
        since: now,
        by: None,
        tissue: hf_sim::body::Tissue::Muscle,
        treated: None,
        in_anger: false,
    });
    if down {
        w.agents[pi].activity = Activity::Down {
            until: now + TICKS_PER_HOUR,
        };
    }
    // Both saw them where they are, lying there if they are down.
    let tag = if down { SEEN_DOWN } else { 0 };
    for i in [ki, si] {
        w.agents[i]
            .knowledge
            .note(Known::Agent(patient), lying, now, tag);
    }

    let haul_at = home.offset(2, 0, 0);
    w.drop_item(ItemKind::Log, 1, haul_at);
    w.place_structure(
        StructureKind::Stockpile,
        home.offset(3, 0, 0),
        Material::AIR,
        false,
    );
    w.drop_item(ItemKind::Meal, 90, home.offset(0, -2, 0));
    let mut haul = settlement::make(&mut w, DesignationKind::Haul, haul_at, 9);
    haul.community = Some(home_cid);
    let haul_id = haul.id;
    w.designations.push(haul);
    w.ensure_nav();
    DownScene {
        world: w,
        haul: haul_id,
        bed,
        patient,
        partner,
        third,
        home_cid,
    }
}

fn chosen_cycle(w: &World) -> &str {
    let c = w.why.as_ref().unwrap().latest().unwrap();
    c.options.iter().find(|o| o.chosen).unwrap().cycle
}

#[test]
fn kin_come_to_one_who_is_down() {
    // Without the down state, the partner takes the haul order at home.
    let DownScene {
        mut world,
        haul,
        partner,
        ..
    } = down_scene(false, 0.2, false);
    assert!(!world.agents[0].body.needs_care());
    let ki = world.agents.iter().position(|a| a.id == partner).unwrap();
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_eq!(chosen_cycle(&world), "work");
    assert!(
        matches!(&world.agents[ki].activity, Activity::Working { plan } if plan.designation == haul),
        "{:?}",
        world.agents[ki].activity
    );

    // Down in the open with a cut below `needs_care`, and nursed earlier that day: their partner
    // leaves the haul all the same and chooses `Goal::Tend` in one decision.
    let DownScene {
        mut world,
        patient,
        partner,
        home_cid,
        ..
    } = down_scene(true, 0.2, true);
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_eq!(chosen_cycle(&world), "tend");
    assert!(world.designations.iter().any(|d| !d.done
        && d.kind == DesignationKind::Tend(patient)
        && d.owner == Some(partner)
        && d.community == Some(home_cid)));

    // The same person from the same spot, with the same tie and the same knowledge: only whose
    // community they belong to differs. Nobody else is awake to take the tending first.
    for (own, goes) in [(true, true), (false, false)] {
        let DownScene {
            mut world,
            patient,
            partner,
            third,
            ..
        } = down_scene(true, 0.2, true);
        let ki = world.agents.iter().position(|a| a.id == partner).unwrap();
        let si = world.agents.iter().position(|a| a.id == third).unwrap();
        world.agents[si].activity = Activity::Sleeping {
            bed: None,
            until: world.meta.tick + TICKS_PER_DAY,
        };
        if !own {
            let other = world.found_community(TilePos::new(50, 50, 2));
            world.join_community(partner, other);
            // Joining changes nothing but the membership.
            world.agents[ki].activity = Activity::Idle;
            world.agents[ki].idle_ticks = 0;
            assert_eq!(world.agents[ki].partner, Some(patient));
            assert!(world.agents[ki].knowledge.lies_hurt(
                patient,
                world.agents.iter().find(|a| a.id == patient).unwrap().pos
            ));
            world.ensure_nav();
        }
        assert!(!world
            .designations
            .iter()
            .any(|d| matches!(d.kind, DesignationKind::Tend(_))));
        world.trace_why(Some(partner));
        decide::step(&mut world);
        assert_eq!(chosen_cycle(&world) == "tend", goes, "own community: {own}");
        assert_eq!(
            world
                .designations
                .iter()
                .any(|d| !d.done && d.kind == DesignationKind::Tend(patient)),
            goes
        );
    }
}

#[test]
fn nobody_goes_to_someone_they_do_not_know_is_lying_hurt() {
    // Badly hurt and never tended, 15 tiles off behind a wall. Their partner may know where they
    // are, from a voice or an earlier look, but only a sighting of them lying there sends them.
    for enhanced in [false, true] {
        for (tag, goes) in [(None, false), (Some(0), false), (Some(SEEN_DOWN), true)] {
            let DownScene {
                mut world,
                patient,
                partner,
                ..
            } = down_scene(true, 0.6, false);
            if enhanced {
                world.policy = hf_sim::policy::DecisionPolicy::enhanced();
            }
            for y in 10..=30 {
                world.grid.set(
                    TilePos::new(28, y, 2),
                    hf_sim::world::Tile::solid(Material::WOOD),
                );
            }
            world.rebuild_caches();
            world.ensure_nav();
            let lying = world.agents.iter().find(|a| a.id == patient).unwrap().pos;
            let now = world.meta.tick;
            for a in &mut world.agents {
                a.knowledge.map.clear();
            }
            let ki = world.agents.iter().position(|a| a.id == partner).unwrap();
            if let Some(tag) = tag {
                world.agents[ki]
                    .knowledge
                    .note(Known::Agent(patient), lying, now, tag);
            }
            world.trace_why(Some(partner));
            decide::step(&mut world);
            assert_eq!(
                chosen_cycle(&world) == "tend",
                goes,
                "enhanced {enhanced}, tag {tag:?}"
            );
        }
    }
}

#[test]
fn lying_hurt_is_seen_and_not_heard() {
    let DownScene {
        mut world,
        patient,
        partner,
        third,
        ..
    } = down_scene(true, 0.2, false);
    let at = |w: &World, id| w.agents.iter().position(|a| a.id == id).unwrap();
    let (pi, ki, si) = (at(&world, patient), at(&world, partner), at(&world, third));
    let lying = world.agents[pi].pos;
    // Two of a people keen enough of ear or nose to place somebody through a wall.
    let keen = hf_sim::species::library()
        .iter()
        .position(|s| s.hearing_radius() > 2)
        .expect("a keen-eared people");
    for i in [ki, si] {
        world.agents[i].people = hf_sim::species::SpeciesId(keen as _);
    }
    // One stands two tiles off in the open, the other two tiles off behind a wall.
    for (i, x) in [(ki, -2), (si, 2)] {
        let a = &mut world.agents[i];
        a.pos = lying.offset(x, 0, 0);
        a.from = a.pos;
        a.knowledge.map.clear();
        a.idle_ticks = 10_000;
    }
    for y in -6..=6 {
        world.grid.set(
            lying.offset(1, y, 0),
            hf_sim::world::Tile::solid(Material::WOOD),
        );
    }
    world.rebuild_caches();
    world.ensure_nav();
    let look = |w: &mut World| {
        for _ in 0..60 {
            hf_sim::systems::perceive::step(w);
            w.meta.tick += 1;
        }
    };
    look(&mut world);
    assert!(world.agents[ki].knowledge.lies_hurt(patient, lying));
    assert!(
        world.agents[si]
            .knowledge
            .get(Known::Agent(patient))
            .is_some_and(|b| b.pos == lying),
        "near enough to hear them there"
    );
    assert!(!world.agents[si].knowledge.lies_hurt(patient, lying));
    // Behind the wall now, the one who saw it still knows.
    world.agents[ki].pos = lying.offset(2, 1, 0);
    world.agents[ki].from = world.agents[ki].pos;
    let before = world.meta.tick;
    look(&mut world);
    let belief = world.agents[ki]
        .knowledge
        .get(Known::Agent(patient))
        .unwrap();
    assert!(
        belief.seen_tick >= before,
        "noted again from behind the wall"
    );
    assert!(world.agents[ki].knowledge.lies_hurt(patient, lying));
    // Up again, they are only somebody standing there.
    world.agents[ki].pos = lying.offset(-2, 0, 0);
    world.agents[ki].from = world.agents[ki].pos;
    world.agents[pi].activity = Activity::Idle;
    world.agents[pi].idle_ticks = 10_000;
    look(&mut world);
    assert!(!world.agents[ki].knowledge.lies_hurt(patient, lying));
}

#[test]
fn a_fever_next_door_does_not_hide_a_partner_down_in_the_field() {
    let DownScene {
        mut world,
        patient,
        partner,
        third,
        ..
    } = down_scene(true, 0.2, false);
    let si = world.agents.iter().position(|a| a.id == third).unwrap();
    world.agents[si].mother = Some(partner);
    world.agents[si].body.illness = Some(hf_sim::body::Illness {
        severity: 0.5,
        since: world.meta.tick,
        kind: Default::default(),
        treated: None,
    });
    world.agents[si].idle_ticks = 100;
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_eq!(chosen_cycle(&world), "tend");
    assert!(world
        .designations
        .iter()
        .any(|d| !d.done && d.kind == DesignationKind::Tend(patient)));
}

#[test]
fn downed_agent_with_heavy_wounds_seeks_a_bed_not_hauling() {
    let DownScene {
        mut world,
        bed,
        patient,
        ..
    } = down_scene(true, 0.6, false);
    let pi = world.agents.iter().position(|a| a.id == patient).unwrap();
    assert!(world.agents[pi].body.needs_care());
    // Put loose cargo right beside them too, so hauling is the nearest work at hand.
    let lying = world.agents[pi].pos;
    world.drop_item(ItemKind::Log, 1, lying.offset(1, 0, 0));
    world.place_structure(
        StructureKind::Stockpile,
        lying.offset(2, 0, 0),
        Material::AIR,
        false,
    );
    world.meta.tick += TICKS_PER_HOUR;
    world.ensure_nav();

    act::step(&mut world);
    decide::step(&mut world);
    assert!(
        matches!(&world.agents[pi].activity, Activity::Going { then, .. }
            if matches!(**then, Activity::Sleeping { bed: Some(b), .. } if b == bed)),
        "wakes toward a bed, not hauling: {:?}",
        world.agents[pi].activity
    );
    for _ in 0..600 {
        world.meta.tick += 1;
        movement::step(&mut world);
        act::step(&mut world);
        if world.agents[pi].activity.is_asleep() {
            break;
        }
    }
    assert!(
        matches!(world.agents[pi].activity, Activity::Sleeping { bed: Some(b), .. } if b == bed),
        "reaches the bed: {:?}",
        world.agents[pi].activity
    );
}

#[test]
fn downed_nursing_respects_a_cooldown_and_wakes_to_bed_not_work() {
    // Nursed that morning (`tended_until` a day out), then down with a cut below `needs_care`.
    let DownScene {
        mut world,
        patient,
        partner,
        third: second_kin,
        ..
    } = down_scene(true, 0.2, true);
    let pi = world.agents.iter().position(|a| a.id == patient).unwrap();
    let ki = world.agents.iter().position(|a| a.id == partner).unwrap();
    let si = world
        .agents
        .iter()
        .position(|a| a.id == second_kin)
        .unwrap();
    world.agents[si].mother = Some(patient);
    world.agents[pi].activity = Activity::Down {
        until: world.meta.tick + TICKS_PER_DAY,
    };
    let lying = world.agents[pi].pos;
    world.place_structure(
        StructureKind::Well,
        lying.offset(1, 0, 0),
        Material::STONE_BLOCK,
        true,
    );
    world.create_item(
        ItemKind::Poultice,
        1,
        ItemPlace::Carried(second_kin),
        0.5,
        "test",
    );
    world.ensure_nav();
    let tended_before = world.agents[pi].tended_until;
    let visited = |w: &World| {
        w.events.pending.iter().any(|e| {
            matches!(e.kind, EventKind::Tended { healer, patient: p } if healer == second_kin && p == patient)
        })
    };
    // The second kin goes and finishes a visit: company, with no poultice spent on a wound that
    // needs none and no extension of the morning's nursing.
    let visit =
        |world: &mut World| {
            world.agents[ki].activity = Activity::Idle;
            world.agents[ki].idle_ticks = 10_000;
            world.agents[si].activity = Activity::Idle;
            world.agents[si].idle_ticks = 0;
            world.trace_why(Some(second_kin));
            decide::step(world);
            assert_eq!(chosen_cycle(world), "tend", "comfort is not blocked");
            world.events.drain();
            for _ in 0..600 {
                world.meta.tick += 1;
                movement::step(world);
                act::step(world);
                if visited(world) {
                    break;
                }
            }
            assert!(visited(world), "the comfort visit finished");
            assert_eq!(
                world.agents[pi].tended_until, tended_before,
                "comfort did not extend wound-nursing"
            );
            assert!(
                world.items.iter().any(|it| it.kind == ItemKind::Poultice
                    && it.place == ItemPlace::Carried(second_kin)),
                "no poultice spent on a comfort visit"
            );
            assert!(matches!(world.agents[pi].activity, Activity::Down { .. }));
            world.agents[si].activity = Activity::Idle;
            world.agents[si].idle_ticks = 10_000;
            world.agents[ki].idle_ticks = 0;
        };
    visit(&mut world);

    // They have been seen to: the partner takes the haul.
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_eq!(chosen_cycle(&world), "work", "no chain-tending");
    assert!(!world
        .designations
        .iter()
        .any(|d| !d.done && d.kind == DesignationKind::Tend(patient)));

    // Parched within the hour: the visit itself cools down.
    world.agents[pi].needs.thirst = 0.2;
    world.agents[ki].activity = Activity::Idle;
    world.agents[ki].idle_ticks = 0;
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_ne!(chosen_cycle(&world), "tend", "comfort visit is on cooldown");

    // Hours later, still parched, somebody comes again and gives them water.
    world.meta.tick += decide::DOWN_COMFORT_TICKS;
    world.agents[pi].activity_ticks += decide::DOWN_COMFORT_TICKS as u32;
    visit(&mut world);
    assert_eq!(
        world.agents[pi].needs.thirst, 1.0,
        "given water from the well"
    );

    // Not thirsty, nursed and visited: hours alone bring nobody back.
    world.meta.tick += decide::DOWN_COMFORT_TICKS;
    world.agents[pi].activity_ticks += decide::DOWN_COMFORT_TICKS as u32;
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_ne!(chosen_cycle(&world), "tend", "nothing more to do for them");

    // When `Down` expires with `needs_care()`, the patient goes to a bed, never to work.
    world.agents[pi].needs.thirst = 0.9;
    world.agents[pi].body.wounds[0].severity = 0.6;
    assert!(world.agents[pi].body.needs_care());
    let until = world.meta.tick;
    world.agents[pi].activity = Activity::Down { until };
    act::step(&mut world);
    decide::step(&mut world);
    assert!(
        matches!(&world.agents[pi].activity, Activity::Going { then, .. }
            if matches!(**then, Activity::Sleeping { .. })),
        "wakes toward a bed, not work: {:?}",
        world.agents[pi].activity
    );
}

#[test]
fn a_healer_brings_medicine_after_a_partner_has_nursed_them() {
    for medicine in [true, false] {
        let DownScene {
            mut world,
            patient,
            partner,
            third: healer,
            ..
        } = down_scene(true, 0.6, false);
        let at = |w: &World, id| w.agents.iter().position(|a| a.id == id).unwrap();
        let (pi, ki, si) = (at(&world, patient), at(&world, partner), at(&world, healer));
        world.agents[pi].activity = Activity::Down {
            until: world.meta.tick + TICKS_PER_DAY,
        };
        let now = world.meta.tick;
        world.agents[si].techniques.learn(
            hf_sim::mind::Technique::Poultice,
            hf_sim::mind::techniques::Learned::Past,
            0.6,
            now,
        );
        world.agents[si].idle_ticks = 10_000;
        let tended = |w: &World, by| {
            w.events
                .pending
                .iter()
                .any(|e| matches!(e.kind, EventKind::Tended { healer, .. } if healer == by))
        };
        let go = |w: &mut World, who| {
            w.trace_why(Some(who));
            decide::step(w);
            let chosen = chosen_cycle(w).to_string();
            for _ in 0..900 {
                w.meta.tick += 1;
                movement::step(w);
                act::step(w);
                if chosen != "tend" || tended(w, who) {
                    break;
                }
            }
            chosen
        };
        // The partner has no poultice: they nurse the wound and it stays untreated.
        assert_eq!(go(&mut world, partner), "tend");
        assert!(tended(&world, partner));
        assert!(world.agents[pi].tended_until > world.meta.tick);
        assert!(world.agents[pi].body.wounds[0].treated.is_none());
        world.agents[ki].idle_ticks = 10_000;
        // Somebody holds a poultice either way; only what this healer has differs.
        world.create_item(
            ItemKind::Poultice,
            1,
            ItemPlace::Carried(if medicine { healer } else { patient }),
            0.5,
            "test",
        );
        world.agents[si].idle_ticks = 0;
        let chosen = go(&mut world, healer);
        assert_eq!(chosen == "tend", medicine, "{chosen}");
        assert_eq!(world.agents[pi].body.wounds[0].treated.is_some(), medicine);
        // Treated once, there is nothing more to bring.
        if medicine {
            world.create_item(
                ItemKind::Poultice,
                1,
                ItemPlace::Carried(healer),
                0.5,
                "test",
            );
            world.agents[si].activity = Activity::Idle;
            world.agents[si].idle_ticks = 0;
            assert_ne!(go(&mut world, healer), "tend");
        }
    }
}

#[test]
fn village_life_does_not_lift_someone_lying_hurt() {
    // From ten in the morning until eight at night: set upon where they lie, at their wits' end,
    // accused of a fight and called to the evening's hearing, and the nearest kin of someone who
    // dies and needs a rite.
    let mut w = World::generate(4780, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(6);
    w.meta.autoplan = false;
    let home = w.communities[0].home;
    w.place_structure(
        StructureKind::Hearth,
        home.offset(1, 0, 0),
        Material::STONE_BLOCK,
        true,
    );
    w.drop_item(ItemKind::Meal, 200, home.offset(0, -2, 0));
    let at = |w: &World, id| w.agents.iter().position(|a| a.id == id).unwrap();
    let (pi, dead) = (at(&w, ids[0]), at(&w, ids[1]));
    let until = w.meta.tick + 10 * TICKS_PER_HOUR;
    for a in &mut w.agents {
        a.pos = home;
        a.from = home;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.warmth = 1.0;
    }
    let lying = home.offset(8, 0, 0);
    let p = &mut w.agents[pi];
    p.pos = lying;
    p.from = lying;
    p.activity = Activity::Down { until };
    p.body.wounds.push(Wound {
        part: Part::LEG_L,
        kind: WoundKind::Cut,
        severity: 0.2,
        bleeding: 0.0,
        infected: false,
        since: 0,
        by: None,
        tissue: hf_sim::body::Tissue::Muscle,
        treated: None,
        in_anger: false,
    });
    w.agents[dead].mother = Some(ids[0]);
    w.agents[pi].children.push(ids[1]);
    w.agents[pi].partner = None;
    for i in 0..w.agents.len() {
        w.agents[i].rite = w.agents[pi].rite;
    }
    w.ensure_nav();
    hf_sim::systems::life::die(&mut w, ids[1], "fever".into());
    hf_sim::justice::offence(&mut w, pi, Some(ids[2]), "starting a fight", lying);
    assert!(w.communities[0].accused.iter().any(|c| c.of == ids[0]));
    let attacker = at(&w, ids[3]);
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    hf_sim::systems::strain::fight(&mut w, attacker, ids[0], None, &mut rng);
    assert!(matches!(
        w.agents[attacker].activity,
        Activity::Staying { .. }
    ));
    assert!(matches!(w.agents[pi].activity, Activity::Down { .. }));
    while w.meta.tick + 1 < until {
        // The day is a hard one from start to end.
        let a = &mut w.agents[pi];
        a.stress = 1.0;
        a.last_break = 0;
        a.needs.hunger = a.needs.hunger.max(0.5);
        a.needs.thirst = a.needs.thirst.max(0.5);
        w.step();
        let a = &w.agents[pi];
        assert!(a.alive, "{:?}", w.meta.tick);
        assert!(
            matches!(a.activity, Activity::Down { .. }) && a.pos == lying,
            "{} hours in: {:?} at {:?}",
            (w.meta.tick + 10 * TICKS_PER_HOUR - until) / TICKS_PER_HOUR,
            a.activity,
            a.pos
        );
    }
    for _ in 0..TICKS_PER_HOUR {
        w.step();
    }
    assert!(!matches!(w.agents[pi].activity, Activity::Down { .. }));
}

#[test]
fn downed_in_cold_stays_down_and_kin_in_a_heated_room_come() {
    let DownScene {
        mut world,
        patient,
        partner,
        ..
    } = down_scene(true, 0.2, false);
    let pi = world.agents.iter().position(|a| a.id == patient).unwrap();
    let ki = world.agents.iter().position(|a| a.id == partner).unwrap();
    // -8 C outdoors (as in tests/thermal.rs); a lit hearth inside a closed stone house at home.
    world.weather.sky = hf_sim::systems::weather::Sky::Clear;
    world.weather.temperature_c += -8.0 - world.temp_at(TilePos::new(30, 30, 2));
    world.build_house(17, 17, 7, 7, 1, Material::STONE_BLOCK, Material::WOOD);
    let hearth = TilePos::new(21, 20, 2);
    world.place_structure(StructureKind::Hearth, hearth, Material::STONE_BLOCK, true);
    world.ensure_nav();

    // A downed person out in the cold does not get up on their own when freezing interrupts.
    world.agents[pi].needs.warmth = 0.2;
    world.agents[pi].activity_ticks = 400;
    world.agents[ki].activity = Activity::Idle;
    world.agents[ki].idle_ticks = 50;
    decide::step(&mut world);
    assert!(
        matches!(world.agents[pi].activity, Activity::Down { .. }),
        "freezing does not lift the downed: {:?}",
        world.agents[pi].activity
    );

    // Inside the heated room a downed patient gains warmth rather than losing it, and a cold
    // kin member is not pulled to `Goal::Warm` instead of coming to tend them.
    let inside = hearth.offset(-1, 0, 0);
    world.agents[pi].pos = inside;
    world.agents[pi].from = inside;
    world.agents[pi].needs.warmth = 0.2;
    let partner_at = hearth.offset(0, 1, 0);
    world.agents[ki].pos = partner_at;
    world.agents[ki].from = partner_at;
    world.agents[ki].activity = Activity::Idle;
    world.agents[ki].idle_ticks = 0;
    world.agents[ki].activity_ticks = 0;
    world.agents[ki]
        .knowledge
        .note(Known::Agent(patient), inside, world.meta.tick, SEEN_DOWN);
    hf_sim::systems::hazards::cold_step(&mut world);
    assert!(
        world.agents[pi].needs.warmth > 0.2,
        "heated room keeps the downed warm: {}",
        world.agents[pi].needs.warmth
    );

    world.agents[ki].needs.warmth = 0.3;
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_eq!(chosen_cycle(&world), "tend", "heated room is not freezing");
}
