// Staged worlds in the style of hf-sim's qa_1021 and floor completion guards.
use hf_sim::{
    chronicle::Chronicle,
    events::EventKind,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::Activity,
    save::{self, snapshot::Snapshot},
    structures::StructureKind,
    systems::{settlement, work},
    time::TICKS_PER_HOUR,
    work::{DesignationKind, Plan, Step},
    world::{gen::GenParams, Material},
    World,
};
use std::fs;

fn staged(seed: u64, at: TilePos) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 8 * TICKS_PER_HOUR;
    w.rebuild_caches();
    w.found_party(1);
    w.ensure_nav();
    w.agents[0].pos = at;
    w.meta.lives = Some(Default::default());
    w.events.pending.clear();
    w
}

fn tick(w: &mut World) -> bool {
    w.meta.tick += 1;
    work::run(w, 0)
}

fn delivery(take: u32, refused: bool, reload: bool, corrupt_selection: bool) {
    let at = TilePos::new(42, 42, 2);
    let mut w = staged(1547, at);
    let who = w.agents[0].id;
    let mut order = settlement::make(
        &mut w,
        DesignationKind::BuildStructure(StructureKind::Workbench, Material::WOOD),
        at,
        5,
    );
    let site = order.id;
    assert_eq!(order.requirements[0].needed, 4);
    order.requirements[0].want = Some(if refused {
        Material::OAK
    } else {
        Material::PINE
    });
    w.designations.push(order);
    let other = w.create_item_of(
        ItemKind::Log,
        Material::OAK,
        1,
        ItemPlace::Carried(who),
        0.8,
        "test",
    );
    let id = w.create_item_of(
        ItemKind::Log,
        Material::PINE,
        6,
        ItemPlace::Ground(at),
        0.3,
        "test",
    );
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: site,
            steps: vec![
                Step::PickUp {
                    item: id,
                    count: take,
                },
                Step::DropAt {
                    to: at,
                    kind: ItemKind::Log,
                    for_site: Some(site),
                },
            ],
            cursor: 0,
            label: "delivery".into(),
        },
    };
    assert!(!tick(&mut w));
    let picked = w
        .items
        .iter()
        .find(|it| it.place == ItemPlace::Carried(who) && it.material == Material::PINE)
        .unwrap()
        .id;
    assert_eq!(picked == id, take == 6);
    if reload {
        let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
        w = save::decode(&bytes).unwrap().restore();
        w.ensure_nav();
    }
    let Activity::Working { plan } = &mut w.agents[0].activity else {
        panic!("lost plan")
    };
    assert_eq!(plan.cursor, 1);
    assert_eq!(
        plan.steps[0],
        Step::PickUp {
            item: picked,
            count: take
        }
    );
    if corrupt_selection {
        plan.steps[0] = Step::PickUp {
            item: other,
            count: 1,
        };
    }
    let delivered = if refused { 0 } else { take.min(4) };
    if !tick(&mut w) {
        assert!(tick(&mut w));
    }
    assert!(matches!(w.agents[0].activity, Activity::Idle));
    // A second poll of the completed activity must never repeat a debit.
    for _ in 0..2 {
        assert!(
            w.items
                .iter()
                .any(|it| it.id == other && it.place == ItemPlace::Carried(who) && it.count == 1),
            "unrelated cargo changed"
        );
        let r = &w
            .designations
            .iter()
            .find(|d| d.id == site)
            .unwrap()
            .requirements[0];
        assert_eq!(r.delivered, delivered);
        if delivered != 0 {
            assert_eq!(r.material, Material::PINE);
            assert!((r.quality - 0.3).abs() < 0.0001);
        }
        let mut lots: Vec<_> = w
            .items
            .iter()
            .filter(|it| it.id == id || it.id == picked)
            .map(|it| {
                assert_eq!(it.place, ItemPlace::Ground(at));
                assert_eq!(it.material, Material::PINE);
                (it.id, it.count)
            })
            .collect();
        lots.sort();
        let mut expected = Vec::new();
        if take < 6 {
            expected.push((id, 6 - take));
        }
        if delivered < take {
            expected.push((picked, take - delivered));
        }
        assert_eq!(lots, expected);
        assert_eq!(
            w.ledger.by_cause.get("-delivered").copied().unwrap_or(0) as i64,
            i64::from(delivered)
        );
        let hauls: Vec<_> = w
            .events
            .pending
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Hauled { agent, item, to } => Some((agent, item, to)),
                _ => None,
            })
            .collect();
        assert_eq!(
            hauls,
            if refused {
                vec![]
            } else {
                vec![(who, picked, at)]
            }
        );
        let lives = w.meta.lives.as_ref().unwrap();
        assert_eq!(lives.careers.contains_key(&who), !refused);
        if let Some(career) = lives.careers.get(&who) {
            assert_eq!(serde_json::to_value(career).unwrap()["deliveries"], 1);
        }
        assert!(!tick(&mut w));
    }
    println!("take {take} refused {refused} reload {reload} delivered {delivered}");
}

#[test]
fn exact_lot() {
    for (take, refused) in [(3, false), (5, false), (6, false), (5, true)] {
        for reload in [false, true] {
            delivery(take, refused, reload, false);
        }
    }
}

#[test]
#[should_panic(expected = "unrelated cargo changed")]
fn detects_substituted_pickup() {
    delivery(5, false, true, true);
}

fn receipts(c: &Chronicle) -> u32 {
    c.conn
        .query_row(
            "SELECT COUNT(*) FROM built_record WHERE surface_order IS NOT NULL",
            [],
            |r| r.get(0),
        )
        .unwrap()
}

fn recovery(inject_extra: bool) {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("slot");
    let old = root.path().join("slot.old");
    let tmp = root.path().join("slot.tmp");
    let at = TilePos::new(31, 31, 2);
    let floor = at.offset(0, 0, -1);
    let mut w = staged(841, at);
    let builder = w.agents[0].id;
    let mut c = Chronicle::working().unwrap();
    let start = w.tick();
    save::write(&w, &mut c, &dir).unwrap();
    let before = save::verify(&dir).unwrap();
    let original = root.path().join("original");
    fs::create_dir(&original).unwrap();
    for name in ["world.bin", "manifest.json", "chronicle.sqlite"] {
        fs::copy(dir.join(name), original.join(name)).unwrap();
    }
    // Isolate the final work step, following the floor guard in systems/work.rs.
    let mut order = settlement::make(
        &mut w,
        DesignationKind::BuildFloor(Material::STONE_BLOCK),
        at,
        5,
    );
    order.requirements.clear();
    order.work_left = 1;
    order.work_total = 1;
    let id = order.id;
    w.designations.push(order);
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: id,
            steps: vec![Step::Work {
                designation: id,
                station: None,
            }],
            cursor: 0,
            label: "floor".into(),
        },
    };
    for _ in 0..50 {
        tick(&mut w);
        if w.grid.get(floor).material == Material::STONE_BLOCK {
            break;
        }
    }
    assert_eq!(w.grid.get(floor).material, Material::STONE_BLOCK);
    let end = w.tick();
    let check = |new: bool| {
        let (loaded, chron) = save::read(&dir).unwrap();
        assert_eq!(loaded.seed(), 841);
        assert_eq!(loaded.tick(), if new { end } else { start });
        assert_eq!(
            loaded.grid.get(floor).material == Material::STONE_BLOCK,
            new
        );
        assert_eq!(receipts(&chron), u32::from(new));
        assert_eq!(
            chron.floor_built_at(floor).unwrap(),
            new.then_some((end, builder))
        );
        if new {
            let stored: u32 = chron
                .conn
                .query_row(
                    "SELECT surface_order FROM built_record WHERE surface_order IS NOT NULL",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(stored, id.0);
        }
    };
    check(false);
    let first = save::prepare(&w, &mut c, &dir).unwrap();
    assert_eq!(receipts(&c), 1);
    drop(first);
    let retry = save::prepare(&w, &mut c, &dir).unwrap();
    if inject_extra {
        // Synthetic negative in this disposable working database only.
        c.conn
            .execute(
                "INSERT INTO built_record(tick,x,y,z,agent,layer,surface_order)
             SELECT tick,x,y,z,agent,layer,surface_order+100 FROM built_record
             WHERE surface_order IS NOT NULL",
                [],
            )
            .unwrap();
    }
    assert_eq!(receipts(&c), 1, "extra receipt");
    // A regular file blocks staging before either rename.
    fs::write(&tmp, b"obstruction").unwrap();
    assert!(save::commit(retry).is_err());
    assert_eq!(fs::read(&tmp).unwrap(), b"obstruction");
    fs::remove_file(&tmp).unwrap();
    let kept = save::verify(&dir).unwrap();
    assert_eq!(kept.world_sha256, before.world_sha256);
    assert_eq!(kept.chronicle_sha256, before.chronicle_sha256);
    check(false);
    save::write(&w, &mut c, &dir).unwrap();
    check(true);
    // Construct the rename boundaries from complete saves without timing a crash.
    fs::rename(&dir, &tmp).unwrap();
    fs::rename(&original, &dir).unwrap();
    check(false);
    fs::rename(&dir, &old).unwrap();
    check(false);
    fs::rename(&tmp, &dir).unwrap();
    check(true);
    fs::remove_dir_all(&old).unwrap();
    check(true);
    let manifest = dir.join("manifest.json");
    let mut mismatch = save::verify(&dir).unwrap();
    mismatch.tick += 1;
    fs::write(manifest, serde_json::to_vec(&mismatch).unwrap()).unwrap();
    assert!(save::verify(&dir).is_ok());
    assert!(save::read(&dir).is_err());
    println!("checkpoint {start} -> {end}, order {id:?}, one receipt, mismatch refused");
}

#[test]
fn prepared_pair_and_rename_boundaries() {
    recovery(false);
}

#[test]
#[should_panic(expected = "extra receipt")]
fn detects_extra_receipt() {
    recovery(true);
}
