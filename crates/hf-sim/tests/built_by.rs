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
            made: None,
            shelter_nights: None,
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
fn older_build_records_survive_without_inventing_a_surface() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chronicle.sqlite");
    let p = TilePos::new(3, 5, 1);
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
        let c = Chronicle::open(path.to_str().unwrap()).unwrap();
        assert_eq!(c.built_at(p).unwrap(), Some((29, old)));
        assert_eq!(c.floor_built_at(p).unwrap(), None);
        assert_eq!(c.roof_builder_at(p, 29).unwrap(), None);
    }
}

#[test]
fn replacing_furniture_cannot_rewrite_the_chronicle() {
    use hf_sim::structures::{Structure, StructureKind as K};
    use hf_sim::view::{history, narrate};
    let mut w = World::opening_world(7);
    let a = &w.agents[0];
    let (agent, at) = (a.id, a.pos);
    let structure = w.alloc_structure_id();
    let mut c = Chronicle::in_memory().unwrap();
    let e = Event {
        id: EventId(75),
        tick: w.meta.tick,
        at: Some(at),
        severity: Severity::Notable,
        kind: EventKind::Built {
            agent,
            at,
            structure,
            made: Some(K::Bed),
            shelter_nights: None,
        },
    };
    c.record(std::slice::from_ref(&e)).unwrap();
    let (id, tick, row) = c.row(e.id).unwrap().unwrap();
    let saved = history::event_from_row(id, tick, &row).unwrap();
    let before = narrate::line(&w, &saved);
    assert!(before.ends_with("finished the bed."));
    let new_id = w.alloc_structure_id();
    w.structures.push(Structure {
        id: new_id,
        pos: at,
        kind: K::Hearth,
        material: Material::WOOD,
        progress: 1.,
        active: false,
        condition: 1.,
        owner: None,
        quality: 0.5,
    });
    assert_eq!(before, narrate::line(&w, &saved));
    let mut legacy: serde_json::Value = serde_json::from_str(&row).unwrap();
    legacy["Built"]
        .as_object_mut()
        .unwrap()
        .remove("made")
        .unwrap();
    let old = history::event_from_row(id, tick, &legacy.to_string()).unwrap();
    assert!(narrate::line(&w, &old).ends_with("finished building."));
    for (kind, noun) in [
        (K::LeanTo, "lean-to"),
        (K::BarkShelter, "bark shelter"),
        (K::FencePost, "fence post"),
        (K::CookingPot, "cooking pot"),
        (K::CarpenterBench, "carpenter's bench"),
    ] {
        let object = Event {
            kind: EventKind::Built {
                agent,
                at,
                structure,
                made: Some(kind),
                shelter_nights: None,
            },
            ..e.clone()
        };
        assert!(narrate::line(&w, &object).ends_with(&format!("finished the {noun}.")));
    }
}
