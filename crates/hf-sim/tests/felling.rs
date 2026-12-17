//! OST-1543. Trace the real plan, movement, leases, work effect and next bench order.
use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::mind::{techniques::Learned, Activity, Known, Technique};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::structures::StructureKind;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::vocation::Trade;
use hf_sim::work::{planner, recipes, DesignationKind, Step};
use hf_sim::world::{gen::GenParams, Material};
use hf_sim::World;

const TREE: TilePos = TilePos::new(30, 32, 2);
const BENCH: TilePos = TilePos::new(36, 31, 2);

// The flight recorder is shared by this test process.
static RECORDER: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn yard() -> World {
    let mut w = World::generate(1333, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.tick = 8 * hf_sim::time::TICKS_PER_HOUR + 1;
    w.meta.lives = Some(Default::default());
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    let who = w.spawn_agent(Species::Person, TREE.offset(0, -3, 0));
    assert_eq!(w.agents[0].id, who);
    w.place_structure(StructureKind::CarpenterBench, BENCH, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    w.agents[0].knowledge.note(
        Known::Structure(sid),
        BENCH,
        w.meta.tick,
        StructureKind::CarpenterBench as u16,
    );
    w.agents[0]
        .techniques
        .learn(Technique::Carpentry, Learned::Taught, 0.8, w.meta.tick);
    w.plants.push(Plant::new(TREE, PlantKind::Tree, 1.0, 7));
    let mut d = settlement::make(&mut w, DesignationKind::Chop, TREE, 7);
    d.work_left = 1;
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    w
}

fn start(w: &mut World) {
    let who = w.agents[0].id;
    let job = planner::plan_for(w, who, w.designations.last().unwrap()).unwrap();
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + job.estimate as u64));
    w.agents[0].activity = Activity::Working { plan: job.plan };
}

fn approach(w: &mut World) {
    for _ in 0..120 {
        if matches!(&w.agents[0].activity, Activity::Working { plan } if matches!(plan.current(), Some(Step::Work { .. })))
        {
            return;
        }
        work::run(w, 0);
        movement::step(w);
        w.meta.tick += 1;
    }
    panic!("did not reach the work step");
}

fn finish(w: &mut World, felled: bool) {
    let who = w.agents[0].id;
    assert!(work::run(w, 0));
    assert!(w.reservations.held_by(who).is_empty());
    assert!(matches!(w.agents[0].activity, Activity::Idle));
    assert!(w.designations[0].done);
    let credit = w
        .meta
        .lives
        .as_ref()
        .unwrap()
        .careers
        .get(&who)
        .and_then(|c| c.work.get(&Trade::Logger))
        .copied()
        .unwrap_or(0);
    assert_eq!(credit, u64::from(felled));
    let wood = w
        .items
        .iter()
        .filter(|it| it.kind == ItemKind::Log)
        .collect::<Vec<_>>();
    assert_eq!(
        wood.iter().map(|it| it.count).sum::<u32>(),
        if felled { 5 } else { 0 }
    );
    if felled {
        assert_eq!(
            wood[0].material,
            hf_sim::world::material::wood_of(PlantKind::Tree, 7)
        );
        assert_eq!(w.plants[0].kind, PlantKind::Stump);
    }
    let need = settlement::make(w, DesignationKind::Craft(recipes::PLANK), BENCH, 7);
    assert_eq!(planner::plan_for(w, who, &need).is_some(), felled);
    assert_eq!(hf_sim::economy::live_counts(&w.items), w.ledger.expected());
}

#[test]
fn an_absent_tree_cannot_supply_a_bench_or_a_career() {
    let _guard = RECORDER.lock().unwrap_or_else(|e| e.into_inner());
    let base = yard();
    for change in ["standing", "gone", "stump", "dead", "berry"] {
        for phase in ["planning", "travelling", "arrived", "working"] {
            let mut w = base.clone();
            if phase == "working" {
                w.designations[0].work_left = 100;
            }
            if phase != "planning" {
                start(&mut w);
            }
            if phase == "arrived" || phase == "working" {
                approach(&mut w);
            }
            if phase == "working" {
                assert!(!work::run(&mut w, 0));
                assert!(w.designations[0].work_left < 100);
                w.meta.tick += 1;
            }
            let left = w.designations[0].work_left;
            match change {
                "gone" => w.plants.clear(),
                "stump" => w.plants[0].kind = PlantKind::Stump,
                "dead" => w.plants[0].alive = false,
                "berry" => w.plants[0].kind = PlantKind::BerryBush,
                _ => {}
            }
            if phase == "planning" {
                let who = w.agents[0].id;
                assert_eq!(
                    planner::plan_for(&w, who, &w.designations[0]).is_some(),
                    change == "standing"
                );
                if change != "standing" {
                    continue;
                }
                start(&mut w);
            }
            approach(&mut w);
            if phase == "working" && change == "standing" {
                w.designations[0].work_left = 1;
            }
            finish(&mut w, change == "standing");
            if change != "standing" {
                assert_eq!(w.designations[0].work_left, left);
            }
            if change == "berry" {
                assert_eq!(w.plants[0].kind, PlantKind::BerryBush);
            }
        }
    }
}

#[test]
fn the_carpenter_carries_the_felled_wood_to_the_bench() {
    let _guard = RECORDER.lock().unwrap_or_else(|e| e.into_inner());
    use hf_sim::items::ItemPlace;
    let mut w = yard();
    let who = w.agents[0].id;
    start(&mut w);
    approach(&mut w);
    finish(&mut w, true);
    let mut need = settlement::make(&mut w, DesignationKind::Craft(recipes::PLANK), BENCH, 7);
    need.work_left = 1;
    w.designations.push(need);
    let wood = hf_sim::world::material::wood_of(PlantKind::Tree, 7);
    let mut carried = false;
    start(&mut w);
    for _ in 0..200 {
        let done = work::run(&mut w, 0);
        movement::step(&mut w);
        w.meta.tick += 1;
        carried |= w.items.iter().any(|it| {
            it.place == ItemPlace::Carried(who)
                && it.kind == ItemKind::Log
                && it.count == 1
                && it.material == wood
        });
        if done {
            break;
        }
    }
    assert!(carried);
    assert!(w.designations[1].materials_complete());
    assert!(!w.designations[1].done);
    assert!(w.agents[0].pos.dist(BENCH) <= 1);
    start(&mut w);
    approach(&mut w);
    assert!(work::run(&mut w, 0));
    assert!(w.designations[1].done);
    assert!(w
        .items
        .iter()
        .any(|it| it.kind == ItemKind::Log && it.count == 4 && it.material == wood));
    assert!(w
        .items
        .iter()
        .any(|it| it.kind == ItemKind::Plank && it.count == 2 && it.material == wood));
    assert_eq!(hf_sim::economy::live_counts(&w.items), w.ledger.expected());
}

#[test]
fn a_visible_stump_cancels_the_plan_but_a_report_behind_a_wall_can_be_checked() {
    let _guard = RECORDER.lock().unwrap_or_else(|e| e.into_inner());
    use hf_sim::world::Tile;
    let mut w = yard();
    let id = w.agents[0].id;
    w.plants[0].kind = PlantKind::Stump;
    assert!(planner::plan_for(&w, id, &w.designations[0]).is_none());
    w.grid
        .set(TREE.offset(0, -2, 0), Tile::solid(Material::GRANITE));
    w.rebuild_caches();
    w.ensure_nav();
    start(&mut w);
    approach(&mut w);
    finish(&mut w, false);
    assert_eq!(w.plants[0].kind, PlantKind::Stump);
    w.plants[0] = Plant::new(TREE, PlantKind::Tree, 1.0, 7);
    let fresh = settlement::make(&mut w, DesignationKind::Chop, TREE, 7);
    let job = planner::plan_for(&w, id, &fresh).unwrap();
    assert!(w
        .reservations
        .acquire_all(id, &job.keys, w.meta.tick + job.estimate as u64));
}

#[test]
fn a_tree_lost_in_transit_has_the_same_outcome_after_reload() {
    let _guard = RECORDER.lock().unwrap_or_else(|e| e.into_inner());
    let mut base = yard();
    start(&mut base);
    work::run(&mut base, 0);
    movement::step(&mut base);
    base.meta.tick += 1;
    let bytes = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&base)).unwrap();
    for felled in [true, false] {
        let mut plain = base.clone();
        let mut saved = hf_sim::save::decode(&bytes).unwrap().restore();
        saved.ensure_nav();
        if !felled {
            plain.plants.clear();
            saved.plants.clear();
        }
        approach(&mut plain);
        finish(&mut plain, felled);
        let dir = tempfile::tempdir().unwrap();
        hf_sim::debuglog::configure_recorder(dir.path().join("flight"), vec![]).unwrap();
        approach(&mut saved);
        finish(&mut saved, felled);
        hf_sim::debuglog::disable();
        assert_eq!(
            hf_sim::digest::digest(&plain),
            hf_sim::digest::digest(&saved)
        );
        let trace =
            std::fs::read_to_string(dir.path().join("flight/trace-0000000000.jsonl")).unwrap();
        assert_eq!(trace.contains("effect applied"), felled);
        assert_eq!(trace.contains("no wood source remains"), !felled);
    }
}
