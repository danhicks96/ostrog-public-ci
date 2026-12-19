//! OST-308 (#483): a chore nobody posted. With no planner order, an industrious person mends the
//! worn stockpile they know of; an easygoing one rests first; nobody mends while hungry.

use hf_sim::ids::{StructureId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::{Activity, Dispositions};
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// A secure camp at 10:00 on day 30: one fed, rested grown-up of `industry`, meals in store, a
/// stockpile at 0.4 with planks lying on the store tile beside it, and no planner orders.
fn camp(industry: f32, hunger: f32, meals: bool) -> (World, usize, StructureId) {
    let mut w = World::generate(4830, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.meta.autoplan = false;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    {
        let a = &mut w.agents[i];
        a.pos = TilePos::new(20, 20, 2);
        a.from = a.pos;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        a.needs.hunger = hunger;
        a.needs.rest = 0.9;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
        a.needs.thirst = 1.0;
        a.mood = 0.0;
        a.stress = 0.0;
        a.thoughts = Default::default();
        a.feelings = Default::default();
        a.knowledge.map.clear();
        a.traits.list.clear();
        a.dispositions = Some(Dispositions {
            industry,
            ..Dispositions::default()
        });
    }
    if meals {
        w.drop_item(ItemKind::Meal, 30, TilePos::new(22, 18, 2));
    } else {
        // The party arrives with food of its own: none here.
        w.items.retain(|it| !it.kind.is_food());
    }
    let worn = TilePos::new(26, 20, 2);
    let store = TilePos::new(27, 20, 2);
    w.place_structure(StructureKind::Stockpile, worn, Material::AIR, false);
    w.place_structure(StructureKind::Stockpile, store, Material::AIR, false);
    let sid = w.structures.iter().find(|s| s.pos == worn).unwrap().id;
    w.structures
        .iter_mut()
        .find(|s| s.id == sid)
        .unwrap()
        .condition = 0.4;
    w.drop_item(ItemKind::Plank, 4, store);
    let now = w.meta.tick;
    let known: Vec<_> = w
        .items
        .iter()
        .map(|it| (it.id, it.kind, it.place))
        .collect();
    let a = &mut w.agents[i];
    for (id, kind, place) in known {
        if let hf_sim::items::ItemPlace::Ground(p) = place {
            a.knowledge.note(Known::Item(id), p, now, kind as u16);
        }
    }
    for s in &w.structures {
        a.knowledge
            .note(Known::Structure(s.id), s.pos, now, s.kind as u16);
    }
    w.ensure_nav();
    (w, i, sid)
}

fn mending(w: &World, i: usize) -> bool {
    matches!(&w.agents[i].activity, Activity::Working { plan }
        if w.designations.iter().any(|d| d.id == plan.designation
            && matches!(d.kind, DesignationKind::Mend(_))))
}

fn condition(w: &World, sid: StructureId) -> f32 {
    w.structures.iter().find(|s| s.id == sid).unwrap().condition
}

#[test]
fn an_industrious_person_mends_the_broken_stockpile() {
    // The easygoing one, given the same morning, rests first.
    let (mut w, i, _) = camp(0.1, 0.95, true);
    hf_sim::systems::decide::step(&mut w);
    assert!(
        !mending(&w, i),
        "industry 0.1 took up the mending first: {:?}",
        w.agents[i].activity
    );

    // The industrious one takes it up of their own, and it is sound within the day.
    let (mut w, i, sid) = camp(0.9, 0.95, true);
    assert!(w.designations.is_empty(), "no planner order is posted");
    let mut taken = None;
    for _ in 0..TICKS_PER_DAY {
        w.step();
        if taken.is_none() && mending(&w, i) {
            let Activity::Working { plan } = &w.agents[i].activity else {
                unreachable!()
            };
            let d = w
                .designations
                .iter()
                .find(|d| d.id == plan.designation)
                .unwrap();
            taken = Some((d.kind, d.owner, w.meta.tick));
        }
        if condition(&w, sid) >= 1.0 {
            break;
        }
    }
    let (kind, owner, _) = taken.expect("industry 0.9 never took up the mending");
    assert_eq!(kind, DesignationKind::Mend(sid));
    assert_eq!(owner, Some(w.agents[i].id), "a chore of their own");
    assert_eq!(condition(&w, sid), 1.0, "the stockpile was not mended");
    assert!(
        w.items
            .iter()
            .filter(|it| it.kind == ItemKind::Plank)
            .map(|it| it.count)
            .sum::<u32>()
            < 4,
        "a plank went into the mending"
    );
}

#[test]
fn nobody_mends_while_hungry() {
    // Rule 7: a chore is leisure-gated. Hungry, with nothing to eat in reach, the industrious
    // one never takes up the mending.
    let (mut w, i, sid) = camp(0.9, 0.3, false);
    for _ in 0..(TICKS_PER_HOUR * 6) {
        w.step();
        assert!(
            !w.designations
                .iter()
                .any(|d| matches!(d.kind, DesignationKind::Mend(_))),
            "a hungry person took up the mending at tick {} (hunger {:.2}): {:?}",
            w.meta.tick,
            w.agents[i].needs.hunger,
            w.agents[i].activity
        );
    }
    assert_eq!(condition(&w, sid), 0.4);
}

/// OST-820 (#279): a dirty floor is swept. The same secure camp, the stockpile sound, and a
/// house of the resident's community whose floor is at dirt 0.7 (mud walked in at its way in,
/// OST-318). An orderly resident sweeps it of their own: below 0.3 within the day.
#[test]
fn a_dirty_floor_is_swept() {
    use hf_sim::houses::room_stats;
    use hf_sim::society::HousePlan;
    let (mut w, i, sid) = camp(0.5, 0.95, true);
    w.structures
        .iter_mut()
        .find(|s| s.id == sid)
        .unwrap()
        .condition = 1.0;
    w.agents[i].dispositions = Some(Dispositions {
        order: 0.9,
        ..Dispositions::default()
    });
    let mut floor = Vec::new();
    for y in 23..26 {
        for x in 14..18 {
            floor.push(TilePos::new(x, y, 2));
        }
    }
    let plan = HousePlan {
        floor: floor.clone(),
        ..HousePlan::default()
    };
    let cid = w.agents[i].community.expect("the party has a community");
    {
        let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        c.house_sites.push(floor[0]);
        c.house_stage.push(3);
        c.house_plans.push(plan.clone());
    }
    w.floor_dirt.insert(TilePos::new(17, 24, 2), 0.5);
    w.floor_dirt.insert(TilePos::new(16, 24, 2), 0.2);
    let dirt = |w: &World| room_stats(w, &plan, 1).dirt;
    assert!((dirt(&w) - 0.7).abs() < 1e-4, "starts at {}", dirt(&w));
    assert!(w.designations.is_empty(), "no planner order is posted");
    let mut taken = None;
    for _ in 0..TICKS_PER_DAY {
        w.step();
        if taken.is_none() {
            if let Activity::Working { plan } = &w.agents[i].activity {
                taken = w
                    .designations
                    .iter()
                    .find(|d| {
                        d.id == plan.designation && matches!(d.kind, DesignationKind::Sweep(_))
                    })
                    .map(|d| (d.kind, d.owner));
            }
        }
        if dirt(&w) < 0.3 {
            break;
        }
    }
    let (kind, owner) = taken.expect("the orderly resident never took up the sweeping");
    assert_eq!(kind, DesignationKind::Sweep(TilePos::new(15, 24, 2)));
    assert_eq!(owner, Some(w.agents[i].id), "a chore of their own");
    assert!(
        dirt(&w) < 0.3,
        "the floor is still at {} after a day (tick {})",
        dirt(&w),
        w.meta.tick
    );
}

fn worn_tool() -> (World, usize, hf_sim::ids::ItemId) {
    let (mut w, i, sid) = camp(1., 0.95, true);
    w.structures
        .iter_mut()
        .find(|s| s.id == sid)
        .unwrap()
        .condition = 1.;
    let p = TilePos::new(22, 20, 2);
    w.place_structure(StructureKind::Workbench, p, Material::WOOD, false);
    let bench = w.structures.last().unwrap().id;
    let who = w.agents[i].id;
    w.agents[i].knowledge.note(
        Known::Structure(bench),
        p,
        w.meta.tick,
        StructureKind::Workbench as u16,
    );
    let id = w.create_lone_item(
        ItemKind::Tool,
        1,
        hf_sim::items::ItemPlace::Held(who),
        0.8,
        "test",
    );
    hf_sim::legend::take_up(&mut w, i, id);
    w.agents[i].tool = Some(id);
    w.agents[i].tool_quality = 0.8;
    assert!(hf_sim::legend::wear(&mut w, i, 0.7));
    w.rebuild_caches();
    w.ensure_nav();
    (w, i, id)
}
#[test]
fn a_worn_tool_is_mended_before_it_breaks() {
    let (mut w, i, id) = worn_tool();
    assert!((w.agents[i].tool_wear - 0.3).abs() < 0.0001);
    for _ in 0..TICKS_PER_DAY {
        w.step();
        if w.agents[i].tool_wear > 0.6 {
            break;
        }
    }
    let it = w.items.iter().find(|it| it.id == id).unwrap();
    let wear = it.story.as_ref().unwrap().wear;
    assert!((wear - 0.7).abs() < 0.0001, "remaining wear {wear}");
    assert_eq!(wear, w.agents[i].tool_wear);
    assert!(hf_sim::legend::history_of(&w, it).contains("mended"));
}

#[test]
fn tool_repairs_need_the_same_keeper_tool_and_bench_at_completion() {
    use hf_sim::{
        systems::{decide, movement, work},
        work::Step,
    };
    let (mut w, i, id) = worn_tool();
    let who = w.agents[i].id;
    decide::step(&mut w);
    for _ in 0..200 {
        if matches!(&w.agents[i].activity,Activity::Working{plan} if matches!(plan.current(),Some(Step::Work{..})))
        {
            break;
        }
        work::run(&mut w, i);
        movement::step(&mut w);
        w.meta.tick += 1;
    }
    let Activity::Working { plan } = &w.agents[i].activity else {
        panic!("no work at the bench")
    };
    let did = plan.designation;
    let d = w.designations.iter_mut().find(|d| d.id == did).unwrap();
    assert_eq!(d.kind, DesignationKind::MendTool(id));
    d.work_left = 1;
    let at = d.pos;
    for mode in [
        "absent",
        "other keeper",
        "unbuilt",
        "flooded",
        "different floor",
        "lost lease",
        "replaced",
    ] {
        let mut v = w.clone();
        match mode {
            "absent" => v.agents[i].tool = None,
            "other keeper" => {
                v.items.iter_mut().find(|it| it.id == id).unwrap().place =
                    hf_sim::items::ItemPlace::Held(hf_sim::ids::AgentId(888))
            }
            "unbuilt" => {
                v.structures
                    .iter_mut()
                    .find(|s| s.pos == at)
                    .unwrap()
                    .progress = 0.5
            }
            "flooded" => {
                let mut t = v.grid.get(at);
                t.flags = t.flags.with(hf_sim::world::TileFlags::WATER);
                v.grid.set(at, t);
            }
            "different floor" => v.agents[i].pos.z -= 1,
            "lost lease" => v.reservations.release_all(who),
            "replaced" => {
                v.structures.retain(|s| s.pos != at);
                v.place_structure(StructureKind::Workbench, at, Material::WOOD, false);
                let bench = v.structures.last().unwrap().id;
                v.agents[i].knowledge.note(
                    Known::Structure(bench),
                    at,
                    v.meta.tick,
                    StructureKind::Workbench as u16,
                );
            }
            _ => unreachable!(),
        }
        assert!(work::run(&mut v, i), "{mode}");
        let story = v
            .items
            .iter()
            .find(|it| it.id == id)
            .unwrap()
            .story
            .as_ref()
            .unwrap();
        assert!(
            story.repairs.is_empty() && (story.wear - 0.3).abs() < 0.0001,
            "{mode}"
        );
        assert!(v.reservations.held_by(who).is_empty());
    }
    let bytes = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap();
    let mut twin = hf_sim::save::decode(&bytes).unwrap().restore();
    for v in [&mut w, &mut twin] {
        for _ in 0..100 {
            if work::run(v, i) {
                break;
            }
            v.meta.tick += 1;
        }
        let story = v
            .items
            .iter()
            .find(|it| it.id == id)
            .unwrap()
            .story
            .as_ref()
            .unwrap();
        assert_eq!(story.repairs.len(), 1);
        assert_eq!(story.repairs[0].1, who);
        assert!(story.deeds.is_empty());
        assert!(v.reservations.held_by(who).is_empty());
    }
    assert_eq!(hf_sim::digest::digest(&w), hf_sim::digest::digest(&twin));
}

#[test]
fn no_bench_guess_or_fourth_repair() {
    use hf_sim::work::ResKey;
    let (base, i, id) = worn_tool();
    let bench = base
        .structures
        .iter()
        .find(|s| s.kind == StructureKind::Workbench)
        .unwrap()
        .id;
    for mode in ["unseen", "busy", "reserved", "three", "sound", "hungry"] {
        let mut w = base.clone();
        let s = w
            .items
            .iter_mut()
            .find(|it| it.id == id)
            .unwrap()
            .story
            .as_mut()
            .unwrap();
        match mode {
            "unseen" => w.agents[i].knowledge.forget(Known::Structure(bench)),
            "busy" | "reserved" => {
                let key = if mode == "busy" {
                    ResKey::Station(bench)
                } else {
                    ResKey::Item(id)
                };
                assert!(w.reservations.acquire_all(
                    hf_sim::ids::AgentId(888),
                    &[key],
                    w.meta.tick + 500
                ));
            }
            "three" => s.repairs = vec![(1, w.agents[i].id, "prior keeper".into()); 3],
            "sound" => s.wear = 0.35,
            "hungry" => w.agents[i].needs.hunger = 0.05,
            _ => unreachable!(),
        }
        hf_sim::systems::decide::step(&mut w);
        assert!(
            !w.designations
                .iter()
                .any(|d| d.kind == DesignationKind::MendTool(id)),
            "{mode}"
        );
    }
}
