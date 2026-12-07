//! #292 item 2 (WP-08 slice 8.6): the block panel says who built what stands on a tile, from
//! the chronicle's built record, without the Built event (Trace) entering real history.

use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{EventId, StructureId, TilePos};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

#[test]
fn who_built_a_wall_is_named_while_it_stands() {
    let mut w = World::generate(2921, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    let name = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .name
        .clone();
    let p = TilePos::new(33, 33, 2);
    let mut c = Chronicle::in_memory().unwrap();
    let before = c.count().unwrap();
    let tick = w.meta.epoch + 3 * hf_sim::time::TICKS_PER_DAY;
    c.record(&[Event {
        id: EventId(77),
        tick,
        at: Some(p),
        severity: Severity::Trace,
        kind: EventKind::Built {
            agent: ids[0],
            structure: StructureId(5),
            at: p,
        },
    }])
    .unwrap();
    // One wall is not news: real history is unchanged.
    assert_eq!(c.count().unwrap(), before);
    assert_eq!(c.built_at(p).unwrap(), Some((tick, ids[0])));
    // Nothing built stands there yet in this world: nothing is said.
    assert_eq!(hf_sim::view::built::line(&w, &c, p), None);
    w.built_of.insert(p, Material::WOOD);
    let line = hf_sim::view::built::line(&w, &c, p).unwrap();
    assert!(
        line.starts_with(&format!("Built by {name}, Y1 day 4")),
        "{line}"
    );
    // Another tile has no record.
    assert_eq!(c.built_at(TilePos::new(1, 1, 2)).unwrap(), None);
}

#[test]
fn older_build_records_survive_and_new_surfaces_are_idempotent() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chronicle.sqlite");
    let p = TilePos::new(3, 5, 1);
    let agent = hf_sim::ids::AgentId(7);
    let old = hf_sim::ids::AgentId(3);
    {
        let db = rusqlite::Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE built_record (tick INTEGER NOT NULL, x INTEGER NOT NULL, y INTEGER NOT NULL,
             z INTEGER NOT NULL, agent INTEGER NOT NULL);
             INSERT INTO built_record VALUES (29, 3, 5, 1, 3);",
        )
        .unwrap();
    }
    {
        let mut c = Chronicle::open(path.to_str().unwrap()).unwrap();
        assert_eq!(c.built_at(p).unwrap(), Some((29, old)));
        assert_eq!(c.floor_built_at(p).unwrap(), None);
        let floor = Event {
            id: EventId(200),
            tick: 40,
            at: Some(p),
            severity: Severity::Trace,
            kind: EventKind::FloorBuilt { agent, at: p },
        };
        let roof = Event {
            id: EventId(201),
            tick: 41,
            at: Some(p),
            severity: Severity::Trace,
            kind: EventKind::RoofBuilt { agent: old, at: p },
        };
        for _ in 0..2 {
            assert_eq!(c.record(&[floor.clone(), roof.clone()]).unwrap(), 0);
        }
        assert_eq!(c.built_at(p).unwrap(), Some((40, agent)));
        assert_eq!(c.floor_built_at(p).unwrap(), Some((40, agent)));
        assert_eq!(c.roof_builder_at(p, 41).unwrap(), Some(old));
        assert_eq!(c.roof_builder_at(p, 40).unwrap(), None);
        assert_eq!(c.count().unwrap(), 0);
        c.record(&[Event {
            id: EventId(202),
            tick: 50,
            at: Some(p),
            severity: Severity::Trace,
            kind: EventKind::Built {
                agent: old,
                structure: StructureId(9),
                at: p,
            },
        }])
        .unwrap();
        assert_eq!(c.built_at(p).unwrap(), Some((50, old)));
        assert_eq!(c.floor_built_at(p).unwrap(), None);
    }
    let db = rusqlite::Connection::open(&path).unwrap();
    let n: i64 = db
        .query_row("SELECT COUNT(*) FROM built_record", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 4, "one legacy row, floor, roof and replacement wall");
}
