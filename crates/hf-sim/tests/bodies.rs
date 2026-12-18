//! P1 gates (docs/design-peoples.md section 2): body plans as data that the body simulation
//! reads, one part vocabulary that old saves still load into, and a body block in the genome
//! whose size changes how fast a person gets hungry and cold.

use hf_sim::body::{Part, Wound, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::genetics::{body, Genome};
use hf_sim::ids::{AgentId, CommunityId, StructureId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::knowledge::Known;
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
    for i in [ki, si] {
        w.agents[i]
            .knowledge
            .note(Known::Agent(patient), lying, now, 0);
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

    // Down in the open with a cut below `needs_care`, their partner leaves the haul and
    // chooses `Goal::Tend` in one decision.
    let DownScene {
        mut world,
        patient,
        partner,
        home_cid,
        ..
    } = down_scene(true, 0.2, false);
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_eq!(chosen_cycle(&world), "tend");
    assert!(world.designations.iter().any(|d| !d.done
        && d.kind == DesignationKind::Tend(patient)
        && d.owner == Some(partner)
        && d.community == Some(home_cid)));

    // A stranger of another community does not go to them.
    let DownScene {
        mut world,
        patient,
        third,
        ..
    } = down_scene(true, 0.2, false);
    let si = world.agents.iter().position(|a| a.id == third).unwrap();
    let other_cid = world.found_community(TilePos::new(50, 50, 2));
    world.join_community(third, other_cid);
    world.agents[si].pos = TilePos::new(50, 50, 2);
    world.agents[si].activity = Activity::Idle;
    world.agents[si].idle_ticks = 0;
    world.ensure_nav();
    world.trace_why(Some(third));
    decide::step(&mut world);
    assert_ne!(chosen_cycle(&world), "tend");
    assert!(!world
        .designations
        .iter()
        .any(|d| !d.done && d.kind == DesignationKind::Tend(patient) && d.owner == Some(third)));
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
    // Already nursed (`tended_until` a day out) and hurt below `needs_care`: neither kin member
    // re-nurses wounds while the patient is not parched (#198, D150).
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
    let lying = world.agents[pi].pos;
    world.place_structure(
        StructureKind::Well,
        lying.offset(1, 0, 0),
        Material::STONE_BLOCK,
        true,
    );
    world.ensure_nav();
    let tended_before = world.agents[pi].tended_until;

    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_eq!(chosen_cycle(&world), "work", "no chain-tending");
    assert!(!world
        .designations
        .iter()
        .any(|d| !d.done && d.kind == DesignationKind::Tend(patient)));

    // Parched: a second kin still comes to give water and comfort, without spending the
    // poultice in hand or extending `tended_until`.
    world.agents[pi].needs.thirst = 0.2;
    world.create_item(
        ItemKind::Poultice,
        1,
        ItemPlace::Carried(second_kin),
        0.5,
        "test",
    );
    world.agents[si].activity = Activity::Idle;
    world.agents[si].idle_ticks = 0;
    world.trace_why(Some(second_kin));
    decide::step(&mut world);
    assert_eq!(chosen_cycle(&world), "tend", "comfort is not blocked");
    world.events.drain();
    let visited = |w: &World| {
        w.events.pending.iter().any(|e| {
            matches!(e.kind, EventKind::Tended { healer, patient: p } if healer == second_kin && p == patient)
        })
    };
    for _ in 0..600 {
        world.meta.tick += 1;
        movement::step(&mut world);
        act::step(&mut world);
        if visited(&world) {
            break;
        }
    }
    assert!(visited(&world), "the comfort visit finished");
    assert_eq!(
        world.agents[pi].needs.thirst, 1.0,
        "given water from the well"
    );
    assert_eq!(
        world.agents[pi].tended_until, tended_before,
        "comfort did not extend wound-nursing"
    );
    assert!(
        world
            .items
            .iter()
            .any(|it| it.kind == ItemKind::Poultice && it.place == ItemPlace::Carried(second_kin)),
        "no poultice spent on a comfort visit"
    );

    // The comfort visit itself cools down: the other kin does not immediately set out again.
    world.agents[pi].needs.thirst = 0.2;
    world.agents[ki].activity = Activity::Idle;
    world.agents[ki].idle_ticks = 0;
    world.trace_why(Some(partner));
    decide::step(&mut world);
    assert_ne!(chosen_cycle(&world), "tend", "comfort visit is on cooldown");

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
        .note(Known::Agent(patient), inside, world.meta.tick, 0);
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
