//! Personal proposals compete through the real scheduler and work executor.
use hf_sim::aims::{self, AimKind};
use hf_sim::ids::TilePos;
use hf_sim::initiative;
use hf_sim::items::{ItemKind as Item, ItemPlace};
use hf_sim::mind::{
    Activity, Dispositions, Evidence, Known, Observation, ObservationKind, Reading, Skill,
};
use hf_sim::policy::DecisionPolicy;
use hf_sim::structures::StructureKind as Place;
use hf_sim::systems::{decide, settlement};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{planner, recipes, DesignationKind as Job, Step};
use hf_sim::world::{gen::GenParams, Material};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);
const STORE: TilePos = TilePos::new(31, 30, 2);

fn camp(n: usize) -> World {
    let mut w = World::generate(4830, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.structures.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let cid = w.found_community(HOME);
    w.arrive_party(n, HOME, Some(cid));
    w.meta.autoplan = false;
    w.items.clear();
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    for a in &mut w.agents {
        a.pos = HOME;
        a.from = HOME;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
        a.needs.thirst = 1.0;
        a.knowledge = Default::default();
        a.dispositions = Some(Dispositions {
            industry: 1.0,
            ..Default::default()
        });
        a.rough_nights = 3;
    }
    w.ensure_nav();
    w
}

fn stock(w: &mut World, kind: Item, n: u32) {
    w.drop_item(kind, n, STORE);
    let id = w.items.iter().find(|it| it.kind == kind).unwrap().id;
    for a in &mut w.agents {
        a.knowledge
            .note(Known::Item(id), STORE, w.meta.tick, kind as u16);
    }
}

fn wants_bed(w: &mut World) {
    for a in &mut w.agents {
        assert!(a.aims.take(AimKind::OwnBed, w.meta.tick, 3));
    }
}

#[test]
fn sleeping_rough_changes_selected_work_and_yields_a_real_owned_bed() {
    let mut w = camp(1);
    stock(&mut w, Item::BedFrame, 1);
    initiative::step(&mut w);
    assert!(w.designations.is_empty());
    wants_bed(&mut w);
    let aim = w.agents[0].aims.wants[0];
    let who = w.agents[0].id;
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    let d = &w.designations[0];
    assert_eq!(d.owner, Some(who));
    assert!(matches!(d.kind, Job::BuildStructure(Place::Bed, _)));
    assert!(w.reservations.leases.is_empty());
    let task = d.id;
    decide::step(&mut w);
    assert!(matches!(&w.agents[0].activity,Activity::Working{plan} if plan.designation==task));
    for _ in 0..4 * TICKS_PER_HOUR {
        w.step();
        if w.structures.iter().any(|s| s.owner == Some(who)) {
            break;
        }
    }
    assert!(w
        .structures
        .iter()
        .any(|s| s.owner == Some(who) && s.kind == Place::Bed && s.progress == 1.0));
    assert_eq!(aims::progress(&w, 0, &aim), 1.0);
    assert!(!w.items.iter().any(|it| it.kind == Item::BedFrame));
    assert_eq!(
        w.designations
            .iter()
            .filter(|d| !d.done && initiative::is_project(d))
            .count(),
        0
    );
}

#[test]
fn shared_shortage_becomes_one_voluntary_bench_job() {
    let mut w = camp(2);
    let site = HOME.offset(4, 4, 0);
    let bench = HOME.offset(-4, -4, 0);
    let mut wall = settlement::make(&mut w, Job::BuildWall(Material::WOOD), site, 5);
    wall.community = w.agents[0].community;
    w.designations.push(wall);
    stock(&mut w, Item::Log, 2);
    w.place_structure(Place::CarpenterBench, bench, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    for a in &mut w.agents {
        a.knowledge.note(
            Known::Structure(sid),
            bench,
            w.meta.tick,
            Place::CarpenterBench as u16,
        );
        a.learning.observe(Observation {
            tick: w.meta.tick,
            pos: site,
            kind: ObservationKind::Joint,
            strength: 0.8,
            evidence: Evidence::Direct,
            event: None,
            full: true,
            reading: Some(Reading::Lacks {
                kind: Item::Plank,
                count: 2,
            }),
        });
    }
    initiative::step(&mut w);
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 2);
    assert_eq!(w.designations[1].kind, Job::Craft(recipes::PLANK));
    assert_eq!(w.designations[1].pos, bench);
    assert!(w.designations[1].owner.is_none());
    assert!(w.agents.iter().all(|a| a.activity == Activity::Idle));
    assert!(w.reservations.leases.is_empty());
}

#[test]
fn one_frame_never_promises_two_beds_and_abandoned_work_returns_its_input() {
    let mut w = camp(2);
    wants_bed(&mut w);
    stock(&mut w, Item::BedFrame, 1);
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    let d = &mut w.designations[0];
    d.requirements[0].delivered = 1;
    d.requirements[0].material = Material::OAK;
    w.items.clear();
    w.meta.tick += 2 * TICKS_PER_HOUR;
    w.clear_stale_undertakings();
    assert_eq!(w.designations.len(), 1, "work survives an interruption");
    w.agents[0].leaving = true;
    w.clear_stale_undertakings();
    assert!(w.designations.is_empty());
    assert_eq!(w.items.len(), 1);
    assert_eq!(w.items[0].kind, Item::BedFrame);
    assert_eq!(w.items[0].count, 1);
    assert_eq!(w.items[0].material, Material::OAK);
}

#[test]
fn learning_routes_the_builder_to_the_last_sighting_of_a_moved_item() {
    let mut w = camp(1);
    stock(&mut w, Item::Plank, 2);
    let order = settlement::make(
        &mut w,
        Job::BuildWall(Material::WOOD),
        HOME.offset(5, 5, 0),
        5,
    );
    let moved = HOME.offset(-12, 6, 0);
    w.items[0].place = ItemPlace::Ground(moved);
    let plan = planner::plan_for(&w, w.agents[0].id, &order).unwrap().plan;
    assert!(matches!(plan.steps[0],Step::GoTo{to,..} if to==STORE));
    assert!(!plan
        .steps
        .iter()
        .any(|s| matches!(s,Step::GoTo{to,..} if *to==moved)));
}

#[test]
fn craftsmanship_counts_even_for_a_builder_and_old_vacancies_lose_their_trade_penalty() {
    let mut w = camp(1);
    let mut d = settlement::make(&mut w, Job::Craft(recipes::PLANK), STORE, 5);
    w.agents[0].duties.held.push(hf_sim::society::Role::Builder);
    w.agents[0].skills.states[Skill::Construction as usize].level = 18.0;
    w.agents[0].skills.states[Skill::Crafting as usize].level = 0.0;
    let legacy = 1.5;
    let (low, habit) = initiative::work_fit(&w, 0, &d, legacy);
    assert_eq!(low, 0.6);
    assert!(habit < 1.0);
    w.agents[0].skills.states[Skill::Crafting as usize].level = 8.0;
    d.created -= TICKS_PER_DAY;
    let (high, reconsidered) = initiative::work_fit(&w, 0, &d, legacy);
    assert!(high > low);
    assert_eq!(reconsidered, 1.0);
    w.policy = DecisionPolicy::baseline();
    assert_eq!(initiative::work_fit(&w, 0, &d, legacy), (legacy, 0.8));
}

#[test]
fn ambition_creates_a_real_practice_order_only_with_spare_material_and_a_known_station() {
    let mut w = camp(1);
    let station = HOME.offset(4, 0, 0);
    w.place_structure(Place::Workbench, station, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    w.agents[0]
        .aims
        .take(AimKind::MakeFine(Skill::Crafting), w.meta.tick, 3);
    w.agents[0].techniques.learn(
        hf_sim::mind::Technique::Weaving,
        hf_sim::mind::techniques::Learned::Taught,
        0.8,
        w.meta.tick,
    );
    stock(&mut w, Item::Leather, 2);
    initiative::step(&mut w);
    assert!(w.designations.is_empty(), "cannot use an unknown station");
    w.agents[0].knowledge.note(
        Known::Structure(sid),
        station,
        w.meta.tick,
        Place::Workbench as u16,
    );
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    let job = &w.designations[0];
    assert_eq!(job.kind, Job::Craft(recipes::LEATHER_CLOTHES));
    assert_eq!(job.owner, Some(w.agents[0].id));
    let task = job.id;
    decide::step(&mut w);
    assert!(matches!(&w.agents[0].activity,Activity::Working{plan} if plan.designation==task));
}

#[test]
fn a_needed_bench_is_shared_and_cannot_be_proposed_twice() {
    let mut w = camp(2);
    wants_bed(&mut w);
    stock(&mut w, Item::Log, 8);
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    assert!(matches!(
        w.designations[0].kind,
        Job::BuildStructure(Place::CarpenterBench, _)
    ));
    assert_eq!(w.designations[0].requirements[0].needed, 3);
    assert_eq!(w.designations[0].owner, None);
    assert!(w.reservations.leases.is_empty());
}

#[test]
fn two_gathering_place_ambitions_share_one_public_hearth() {
    let mut w = camp(2);
    stock(&mut w, Item::RoughStone, 8);
    for a in &mut w.agents {
        assert!(a.aims.take(AimKind::GatheringPlace, w.meta.tick, 6));
    }
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    let d = &w.designations[0];
    assert!(matches!(d.kind, Job::BuildStructure(Place::Hearth, _)));
    assert_eq!(d.owner, None);
    assert!(d.community.is_some());
}

#[test]
fn rough_sleepers_adapt_to_one_hide_without_promising_it_twice() {
    let mut w = camp(2);
    wants_bed(&mut w);
    stock(&mut w, Item::Log, 2);
    stock(&mut w, Item::Hide, 1);
    w.policy.version = 2;
    initiative::step(&mut w);
    assert!(w.designations.is_empty());
    w.policy.version = 3;
    for a in &mut w.agents {
        a.rough_nights = 1;
    }
    initiative::step(&mut w);
    assert!(w.designations.is_empty());
    for a in &mut w.agents {
        a.rough_nights = 3;
    }
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    let d = &w.designations[0];
    assert!(matches!(d.kind, Job::BuildStructure(Place::Tent, _)));
    assert_eq!(d.owner, Some(w.agents[0].id));
    assert_eq!(
        d.missing().collect::<Vec<_>>(),
        vec![(Item::Log, 2), (Item::Hide, 1)]
    );
    assert!(w.reservations.leases.is_empty());
}

fn stalled_bed() -> World {
    let mut w = camp(2);
    let site = HOME.offset(2, 0, 0);
    let bench = HOME.offset(-2, 0, 0);
    let mut d = settlement::make(
        &mut w,
        Job::BuildStructure(Place::Bed, Material::WOOD),
        site,
        6,
    );
    d.community = w.agents[0].community;
    d.owner = Some(w.agents[0].id);
    w.designations.push(d);
    stock(&mut w, Item::Plank, 3);
    w.place_structure(Place::CarpenterBench, bench, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    for a in &mut w.agents {
        a.knowledge.note(
            Known::Structure(sid),
            bench,
            w.meta.tick,
            Place::CarpenterBench as u16,
        );
    }
    w
}

#[test]
fn a_neighbour_can_offer_a_missing_frame_only_while_the_site_needs_one() {
    let mut w = stalled_bed();
    w.agents[0].needs.rest = 0.1;
    w.designations[0].failures = 1;
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    w.designations[0].failures = 2;
    w.policy.cooperation = false;
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    w.policy.cooperation = true;
    stock(&mut w, Item::BedFrame, 1);
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    w.items.retain(|it| it.kind != Item::BedFrame);
    initiative::step(&mut w);
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 2);
    assert_eq!(w.designations[1].kind, Job::Craft(recipes::BED_FRAME));
    assert_eq!(w.designations[1].owner, None);
    assert!(w.reservations.leases.is_empty());
    assert!(w.agents.iter().all(|a| a.activity == Activity::Idle));
}

#[test]
fn personal_setbacks_count_missing_materials_but_not_busy_leases() {
    use hf_sim::intent::{Outcome, Purpose, Record, Target};
    let mut w = stalled_bed();
    let failure = Record {
        tick: w.meta.tick - 10,
        target: Target {
            purpose: Purpose::Work,
            at: w.designations[0].pos,
            id: Some(w.designations[0].id.0),
        },
        aim: Some(AimKind::OwnBed),
        outcome: Outcome::Missing,
        score: 1.0,
    };
    w.agents[0].intent.history = vec![
        failure,
        Record {
            outcome: Outcome::Busy,
            ..failure
        },
    ];
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    w.agents[0].intent.history.push(Record {
        tick: w.meta.tick,
        ..failure
    });
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 2);
    assert_eq!(w.designations[1].kind, Job::Craft(recipes::BED_FRAME));
    assert_eq!(w.designations[1].owner, None);
    assert_eq!(w.designations[0].owner, Some(w.agents[0].id));
}

#[test]
fn a_repeatedly_blocked_workshop_changes_the_selected_site() {
    use hf_sim::intent::{Outcome, Purpose, Record, Target};
    let mut w = camp(1);
    wants_bed(&mut w);
    stock(&mut w, Item::Plank, 3);
    let near = HOME.offset(3, 0, 0);
    let far = HOME.offset(5, 0, 0);
    for pos in [near, far] {
        w.place_structure(Place::CarpenterBench, pos, Material::WOOD, false);
        let sid = w.structures.last().unwrap().id;
        w.agents[0].knowledge.note(
            Known::Structure(sid),
            pos,
            w.meta.tick,
            Place::CarpenterBench as u16,
        );
    }
    let failure = Record {
        tick: w.meta.tick - 10,
        target: Target {
            purpose: Purpose::Work,
            at: near,
            id: Some(10),
        },
        aim: Some(AimKind::OwnBed),
        outcome: Outcome::Blocked,
        score: 1.0,
    };
    w.agents[0].intent.history = vec![
        failure,
        Record {
            tick: w.meta.tick,
            ..failure
        },
    ];
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    assert_eq!(w.designations[0].kind, Job::Craft(recipes::BED_FRAME));
    assert_eq!(w.designations[0].pos, far);
}

fn rain(w: &mut World) {
    w.weather.sky = hf_sim::systems::weather::Sky::Rain;
    w.agents[0].wet = 0.6;
    w.agents[0].rough_nights = 0;
}

#[test]
fn a_wet_sleeper_uses_a_partial_roof_or_rock_overhang() {
    for rock in [false, true] {
        let mut w = camp(1);

        w.agents[0].needs.rest = 0.06;
        let dry = HOME.offset(2, 0, 0);
        if rock {
            w.grid.set(
                dry.offset(0, 0, 1),
                hf_sim::world::Tile::solid(Material::STONE_BLOCK),
            );
        } else {
            w.roofs.insert(
                dry,
                hf_sim::building::Roof {
                    material: Material::WOOD,
                    quality: 0.7,
                    built: 0,
                    snow: 0.0,
                },
            );
            w.grid.set(
                dry.offset(1, 0, 0),
                hf_sim::world::Tile::solid(Material::WOOD),
            );
        }
        w.rebuild_caches();
        w.ensure_nav();
        rain(&mut w);
        decide::step(&mut w);
        assert!(
            matches!(&w.agents[0].activity, Activity::Going {to,then} if *to==dry && matches!(**then,Activity::Sleeping{bed:None,..})),
            "overhang={rock} {:?} ",
            w.agents[0].activity
        );
        for _ in 0..300 {
            w.step();
            if w.agents[0].activity.is_asleep() {
                break;
            }
        }
        assert!(w.agents[0].activity.is_asleep());
        assert_eq!(w.agents[0].pos, dry);
    }
}

#[test]
fn no_dry_place_or_usable_bed_does_not_prevent_sleep() {
    let mut w = camp(1);
    rain(&mut w);
    w.agents[0].needs.rest = 0.02;
    decide::step(&mut w);
    assert!(
        w.agents[0].activity.is_asleep(),
        "{:?}",
        w.agents[0].activity
    );
}

#[test]
fn rain_can_prompt_a_real_lean_to_without_an_ambition() {
    let mut w = camp(1);
    rain(&mut w);
    stock(&mut w, Item::Log, 2);
    stock(&mut w, Item::Hide, 2);
    initiative::step(&mut w);
    assert!(w
        .designations
        .iter()
        .any(|d| matches!(d.kind, Job::BuildStructure(Place::LeanTo, _))));
    assert!(w.structures.is_empty());
    decide::step(&mut w);
    for _ in 0..4 * TICKS_PER_HOUR {
        w.step();
        if w.structures
            .iter()
            .any(|s| s.kind == Place::LeanTo && s.progress >= 1.0)
        {
            return;
        }
    }
    panic!(
        "the temporary shelter was never built: {:?}",
        w.agents[0].activity
    );
}

#[test]
fn substitute_only_known_free_inputs_on_an_untouched_order() {
    use hf_sim::work::ResKey;
    let plank = Material::WOOD;
    let block = Material::STONE_BLOCK;
    for (original, other, stocked, n) in [
        (Job::BuildWall(block), Job::BuildWall(plank), Item::Plank, 2),
        (
            Job::BuildWall(plank),
            Job::BuildWall(block),
            Item::StoneBlock,
            1,
        ),
        (
            Job::BuildFloor(plank),
            Job::BuildFloor(block),
            Item::StoneBlock,
            1,
        ),
        (
            Job::BuildFloor(block),
            Job::BuildFloor(plank),
            Item::Plank,
            1,
        ),
        (
            Job::BuildRoof(Material::THATCH),
            Job::BuildRoof(plank),
            Item::Plank,
            1,
        ),
    ] {
        let mut w = camp(1);
        let mut d = settlement::make(&mut w, original, HOME.offset(-1, 0, 0), 8);
        d.created -= 3 * TICKS_PER_HOUR;
        d.community = w.agents[0].community;
        let id = d.id;
        w.designations.push(d);
        initiative::step(&mut w);
        assert_eq!(w.designations[0].kind, original);
        stock(&mut w, stocked, n);
        let who = w.agents[0].id;
        assert!(w
            .reservations
            .acquire_all(who, &[ResKey::Designation(id)], w.meta.tick + 100));
        initiative::step(&mut w);
        assert_eq!(w.designations[0].id, id);
        w.reservations.release_all(who);
        w.designations[0].requirements[0].delivered = 1;
        initiative::step(&mut w);
        assert_eq!(w.designations[0].id, id);
        w.designations[0].requirements[0].delivered = 0;
        initiative::step(&mut w);
        assert_eq!(w.designations.len(), 1);
        assert_eq!(w.designations[0].kind, other);
        assert_eq!(w.designations[0].priority, 8);
        assert_eq!(
            w.designations[0].missing().collect::<Vec<_>>(),
            vec![(stocked, n)]
        );
        assert_eq!(w.items[0].count, n);
    }
}

#[test]
fn rain_breaks_sleep_only_if_somewhere_dry_can_be_seen() {
    for dry in [false, true] {
        let mut w = camp(1);
        rain(&mut w);
        w.agents[0].activity = Activity::Sleeping {
            bed: None,
            until: w.meta.tick + TICKS_PER_HOUR * 3,
        };
        w.agents[0].activity_ticks = (TICKS_PER_HOUR / 4 - 1) as u32;
        w.agents[0].needs.rest = 0.2;
        if dry {
            w.roofs.insert(
                HOME.offset(1, 0, 0),
                hf_sim::building::Roof {
                    material: Material::WOOD,
                    quality: 0.5,
                    built: 0,
                    snow: 0.0,
                },
            );
        }
        hf_sim::systems::act::step(&mut w);
        assert_eq!(w.agents[0].activity.is_asleep(), !dry);
    }
}

#[test]
fn exposed_miners_can_propose_digging_before_the_first_rough_night() {
    use hf_sim::{
        project::{HomeForm, ProjectKind},
        systems::projects,
    };
    for wood in [false, true] {
        let mut w = camp(1);
        rain(&mut w);
        w.meta.autoplan = true;
        w.meta.tick = 30 * TICKS_PER_DAY + projects::AT;
        w.agents[0].skills.states[Skill::Mining as usize].level = 15.0;
        w.agents[0].skills.states[Skill::Construction as usize].level = 2.0;
        w.agents[0].beliefs = Default::default();
        if wood {
            stock(&mut w, Item::Log, 12);
        }
        projects::step(&mut w);
        let expected = if wood {
            HomeForm::House
        } else {
            HomeForm::Hollow
        };
        assert!(
            w.projects
                .iter()
                .any(|p| p.kind == ProjectKind::Home(expected)),
            "expected {expected:?}, got {:?}",
            w.projects
        );
        if !wood {
            w.meta.tick = 30 * TICKS_PER_DAY + 9 * TICKS_PER_HOUR;
            settlement::step(&mut w);
            assert!(w
                .designations
                .iter()
                .any(|d| matches!(d.kind, Job::DigStairs | Job::Mine)));
            assert!(!w.communities[0].hollows.is_empty());
        }
    }
}

#[test]
fn poles_can_replace_hides_but_only_when_there_is_spare_timber() {
    let mut w = camp(2);
    stock(&mut w, Item::Log, 3);
    initiative::step(&mut w);
    assert!(w.designations.is_empty());
    rain(&mut w);
    w.agents[1].wet = 0.7;
    w.items[0].count = 2;
    initiative::step(&mut w);
    assert!(w.designations.is_empty());
    w.items[0].count = 3;
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    let d = &w.designations[0];
    assert!(matches!(d.kind, Job::BuildStructure(Place::BarkShelter, _)));
    assert_eq!(d.missing().collect::<Vec<_>>(), vec![(Item::Log, 3)]);
    let owner = d.owner.unwrap();
    // The daylight cleanup can run before the owner finishes a meal.
    w.clear_stale_undertakings();
    assert_eq!(w.designations.len(), 1);
    decide::step(&mut w);
    for _ in 0..5 * TICKS_PER_HOUR {
        w.step();
        if w.structures
            .iter()
            .any(|s| s.kind == Place::BarkShelter && s.progress >= 1.0 && s.owner == Some(owner))
        {
            assert!(!w
                .items
                .iter()
                .any(|it| it.kind == Item::Log && it.count > 0));
            return;
        }
    }
    panic!("the poles never became cover");
}

#[test]
fn a_shower_that_ended_by_morning_can_still_prompt_work() {
    use hf_sim::{mind::ThoughtKind, systems::weather::Sky};
    for (damp, remembers, has_cover) in [
        (false, true, false),
        (true, false, false),
        (true, true, true),
        (true, true, false),
    ] {
        let mut w = camp(1);
        w.weather.sky = Sky::Clear;
        w.agents[0].rough_nights = 1;
        w.agents[0].wet = if damp { 0.8 } else { 0.0 };
        if remembers {
            w.agents[0]
                .thoughts
                .add(ThoughtKind::SleptRough, w.meta.tick - TICKS_PER_HOUR, None);
        }
        if has_cover {
            w.roofs.insert(
                HOME.offset(1, 0, 0),
                hf_sim::building::Roof {
                    material: Material::WOOD,
                    quality: 0.7,
                    built: 0,
                    snow: 0.0,
                },
            );
        }
        stock(&mut w, Item::Log, 3);
        initiative::step(&mut w);
        assert_eq!(
            w.designations
                .iter()
                .any(|d| matches!(d.kind, Job::BuildStructure(Place::BarkShelter, _))),
            damp && remembers && !has_cover
        );
    }
}

#[test]
fn even_a_rested_sleeper_woken_by_rain_can_take_cover_at_night() {
    let mut w = camp(1);
    rain(&mut w);
    w.meta.tick = TICKS_PER_DAY * 30 + 2 * TICKS_PER_HOUR;
    let dry = HOME.offset(1, 0, 0);
    w.roofs.insert(
        dry,
        hf_sim::building::Roof {
            material: Material::WOOD,
            quality: 0.5,
            built: 0,
            snow: 0.0,
        },
    );
    w.agents[0].activity = Activity::Sleeping {
        bed: None,
        until: w.meta.tick + TICKS_PER_HOUR * 3,
    };
    w.agents[0].activity_ticks = (TICKS_PER_HOUR / 4 - 1) as u32;
    w.agents[0].needs.rest = 0.95;
    hf_sim::systems::act::step(&mut w);
    assert!(!w.agents[0].activity.is_asleep());
    for _ in 0..=w.agents[0].idle_ticks {
        w.meta.tick += 1;
        decide::step(&mut w);
    }
    assert!(
        matches!(w.agents[0].activity, Activity::Going {to,..} if to == dry),
        "{:?}",
        w.agents[0].activity
    );
}

#[test]
fn rain_checks_the_communal_bed_actually_used_at_home() {
    for (used, finished, local, expect_order) in [
        (true, true, true, false),
        (false, true, true, true),
        (true, false, true, true),
        (true, true, false, true),
    ] {
        let mut w = camp(1);
        rain(&mut w);
        stock(&mut w, Item::Log, 2);
        stock(&mut w, Item::Hide, 2);
        let id = w.alloc_structure_id();
        let pos = if local {
            HOME.offset(15, 0, 0)
        } else {
            HOME.offset(29, 29, 0)
        };
        w.structures.push(hf_sim::structures::Structure {
            id,
            kind: Place::Bed,
            pos,
            material: Material::WOOD,
            progress: if finished { 1.0 } else { 0.5 },
            active: false,
            condition: 1.0,
            owner: None,
            quality: 0.5,
        });
        w.roofs.insert(
            pos,
            hf_sim::building::Roof {
                material: Material::WOOD,
                quality: 0.5,
                built: 0,
                snow: 0.0,
            },
        );
        if !local {
            w.found_community(pos);
        }
        w.agents[0].last_bed = used.then_some(id);
        initiative::step(&mut w);
        assert_eq!(
            w.designations
                .iter()
                .any(|d| matches!(d.kind, Job::BuildStructure(k,_) if k.shelters_sleeper())),
            expect_order,
            "used={used} finished={finished} local={local}"
        );
    }
}

/// #1445: the last gate of a material switch counts only stock the settler knows of. #1446: the
/// switched order keeps its id and its failure record.
fn wall_order(unseen_plank: bool) -> (World, hf_sim::work::DesignationId) {
    let mut w = camp(1);
    let mut d = settlement::make(
        &mut w,
        Job::BuildWall(Material::WOOD),
        HOME.offset(-1, 0, 0),
        8,
    );
    d.created -= 3 * TICKS_PER_HOUR;
    d.failures = 4;
    d.community = w.agents[0].community;
    let id = d.id;
    w.designations.push(d);
    stock(&mut w, Item::StoneBlock, 1);
    if unseen_plank {
        // A stack of the planks the order wants, in reach, that nobody has seen or been told of.
        w.drop_item(Item::Plank, 2, STORE.offset(1, 1, 0));
    }
    (w, id)
}

#[test]
fn a_switch_is_judged_on_stock_the_settler_knows_not_on_what_lies_unseen() {
    // Old: the gate read world truth, saw planks the settler never perceived and left the order.
    // The settler knows only of the block: short of planks as far as they can tell, they switch.
    let (mut w, id) = wall_order(true);
    initiative::step(&mut w);
    let d = w.designations.iter().find(|d| d.id == id).unwrap();
    assert_eq!(d.kind, Job::BuildWall(Material::STONE_BLOCK));
}

#[test]
fn a_switched_order_keeps_its_id_and_its_failures() {
    let (mut w, id) = wall_order(false);
    initiative::step(&mut w);
    let d = w
        .designations
        .iter()
        .find(|d| d.pos == HOME.offset(-1, 0, 0))
        .unwrap();
    assert_eq!(d.kind, Job::BuildWall(Material::STONE_BLOCK), "switched");
    assert_eq!(d.id, id, "same order");
    assert_eq!(d.failures, 4, "its failure record kept");
}

/// #1920: an order that has failed ten times is still taken up (the guard is at twelve), not
/// scored to nothing by its own failure count.
fn takes_the_order(failures: u32) -> bool {
    let mut w = camp(1);
    stock(&mut w, Item::Plank, 1);
    let mut d = settlement::make(
        &mut w,
        Job::BuildWall(Material::WOOD),
        HOME.offset(-1, 0, 0),
        8,
    );
    d.community = w.agents[0].community;
    d.failures = failures;
    w.designations.push(d);
    w.agents[0].activity = Activity::Idle;
    decide::step(&mut w);
    matches!(w.agents[0].activity, Activity::Working { .. })
}

#[test]
fn an_order_with_ten_failures_is_still_weighed() {
    assert!(takes_the_order(0), "control: a fresh order is taken");
    assert!(takes_the_order(10), "ten failures are not zero");
}
