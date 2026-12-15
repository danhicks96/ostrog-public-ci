//! Compatibility contract captured on cf659438, before the opening measurements.
//! An archived input and a candidate regeneration are separate checks.
#[path = "support/archive.rs"]
mod archive;
use hf_sim::{
    chronicle::Chronicle,
    crossing::Premise,
    digest::digest,
    ids::AgentId,
    opening::{self, Rumour, SurvivorState},
    policy::DecisionPolicy,
    save::{self, snapshot::Snapshot},
    setup::WorldSetup,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    view::known,
    world::gen::GenParams,
    Session, World,
};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

use rusqlite::{types::ValueRef, Connection};
use std::{collections::BTreeMap, ffi::OsString, time::SystemTime};

// Hash each table separately. Include column names, types and lengths to distinguish
// NULL from empty text, embedded delimiters, and identical values in different columns.
fn recorded_history(db: &Connection) -> BTreeMap<String, String> {
    let mut tables = db
        .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT GLOB 'sqlite_*'")
        .unwrap();
    let mut result = BTreeMap::new();
    for name in tables.query_map([], |r| r.get::<_, String>(0)).unwrap() {
        let name = name.unwrap();
        let query = format!("SELECT * FROM \"{}\"", name.replace('"', "\"\""));
        let mut hash = Sha256::new();
        let columns = db.prepare(&query).unwrap().column_count();
        let order = (1..=columns)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let mut stmt = db.prepare(&format!("{query} ORDER BY {order}")).unwrap();
        hash.update(serde_json::to_vec(&stmt.column_names()).unwrap());
        let mut rows = stmt.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for i in 0..columns {
                let value = row.get_ref(i).unwrap();
                match value {
                    ValueRef::Null => hash.update(b"N"),
                    ValueRef::Integer(x) => {
                        hash.update(b"I");
                        hash.update(x.to_le_bytes());
                    }
                    ValueRef::Real(x) => {
                        hash.update(b"R");
                        hash.update(x.to_le_bytes());
                    }
                    ValueRef::Text(x) | ValueRef::Blob(x) => {
                        hash.update(if matches!(value, ValueRef::Text(_)) {
                            b"T"
                        } else {
                            b"B"
                        });
                        hash.update((x.len() as u64).to_le_bytes());
                        hash.update(x);
                    }
                }
            }
        }
        result.insert(name, hex::encode(hash.finalize()));
    }
    result
}

// The original archive is never passed to the loader. Detect added sidecars,
// changed bytes and even a same-byte rewrite with a changed timestamp on the copy.
fn files(dir: &Path) -> BTreeMap<OsString, (String, SystemTime)> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            assert!(e.file_type().unwrap().is_file());
            let hash = hex::encode(Sha256::digest(fs::read(e.path()).unwrap()));
            (
                e.file_name(),
                (hash, e.metadata().unwrap().modified().unwrap()),
            )
        })
        .collect()
}

fn round_trip(s: &mut Session, path: &Path) -> Session {
    save::write(&s.world, &mut s.chronicle, path).unwrap();
    let before = files(path);
    let (w, c) = save::read(path).unwrap();
    assert_eq!(files(path), before);
    assert_eq!(w.policy, s.world.policy);
    assert_eq!(digest(&w), digest(&s.world));
    assert_eq!(
        recorded_history(&c.conn),
        recorded_history(&s.chronicle.conn)
    );
    Session::new(w, c)
}

#[test]
fn day_three_portal_resumes_like_the_uninterrupted_run() {
    let mut setup = WorldSetup::new(6);
    setup.premise = Premise::MissingSeven;
    setup.lifepaths = true;
    setup.ancient_years = 5000;
    let mut w = World::from_setup(&setup);
    w.policy = DecisionPolicy::enhanced();
    let mut s = Session::new(w, Chronicle::in_memory().unwrap());
    s.write_pending().unwrap();
    s.run(3 * TICKS_PER_DAY).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut resumed = round_trip(&mut s, &dir.path().join("day3.hfsave"));
    s.run(TICKS_PER_HOUR).unwrap();
    resumed.run(TICKS_PER_HOUR).unwrap();
    assert_eq!(digest(&s.world), digest(&resumed.world));
    assert_eq!(
        recorded_history(&s.chronicle.conn),
        recorded_history(&resumed.chronicle.conn)
    );
}

#[test]
fn saved_policy_is_not_reset_to_a_preset() {
    let mut w = World::generate(6, GenParams::small());
    w.found_party(3);
    let mut s = Session::new(w, Chronicle::in_memory().unwrap());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("custom.hfsave");
    round_trip(&mut s, &path);
    s.world.policy = DecisionPolicy {
        repair: 0.417,
        ..DecisionPolicy::enhanced()
    };
    round_trip(&mut s, &path);
}

#[test]
#[ignore = "requires the external immutable 0.2.0 portal save, see docs/PORTAL-COMPATIBILITY.md"]
fn archived_portal_loads_without_regeneration() {
    // These hashes identify files made by the old build, never current output.
    let dir = std::env::var_os("OSTROG_PORTAL_FIXTURE")
        .expect("set OSTROG_PORTAL_FIXTURE to the extracted portal.hfsave directory");
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("original.hfsave");
    fs::create_dir(&path).unwrap();
    for (name, expected) in [
        (
            "manifest.json",
            "436210fc0c92d923aadb19150fc524370ccd361c3f5cb09e913f292e4fea2361",
        ),
        (
            "world.bin",
            "0c16873beee4bb91cf91303aa6d1905b7a68947052f304426283f7bf847b73d0",
        ),
        (
            "chronicle.sqlite",
            "6110bda0aa54a2fd659d3c94d7d4145cd8999e95cf85a81fd54adda76471db4a",
        ),
    ] {
        let bytes = fs::read(Path::new(&dir).join(name)).unwrap();
        assert_eq!(hex::encode(Sha256::digest(&bytes)), expected, "{name}");
        fs::write(path.join(name), bytes).unwrap();
    }
    let before = files(&path);
    // Open a separate copy directly, without the game's loader or schema setup.
    let reference = scratch.path().join("reference.sqlite");
    fs::copy(path.join("chronicle.sqlite"), &reference).unwrap();
    let original = recorded_history(&Connection::open(reference).unwrap());
    let m = save::verify(&path).unwrap();
    assert_eq!(m.game_version, "0.2.0");
    assert_eq!((m.seed, m.tick, m.format_version), (6, 3169246800, 2));
    let names = || {
        fs::read_dir(scratch.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect::<std::collections::BTreeSet<_>>()
    };
    let siblings = names();
    let (w, c) = save::read(&path).unwrap();
    assert_eq!(names(), siblings);
    assert_eq!(files(&path), before);
    assert_eq!((w.seed(), w.tick()), (m.seed, m.tick));
    let bytes = fs::read(path.join("world.bin")).unwrap();
    let encoded = save::encode(&Snapshot::capture(&w)).unwrap();
    archive::preserved(&bytes, &encoded).expect("archived world lost data on load");
    let saved = save::decode(&bytes).unwrap();
    assert_eq!(w.policy, saved.policy);
    assert_eq!(
        (
            w.policy.version,
            w.policy.repair,
            w.policy.unsecured,
            w.policy.familiar
        ),
        (5, 0.35, 0.10, 1.4)
    );
    assert!(w.meta.lives.is_some() && w.meta.crossing.is_some());
    assert_eq!(known::unfound(&w), [AgentId(5), AgentId(9)]);
    assert_eq!(w.survivor_pool.len(), 10);
    for (index, slot) in w.survivor_pool.iter().enumerate() {
        assert_eq!(slot.index as usize, index);
        match index {
            5 | 9 => assert!(
                matches!(slot.state, SurvivorState::Lost {agent,found:false} if agent == AgentId(index as u32))
            ),
            _ => assert!(matches!(slot.state, SurvivorState::Starting)),
        }
    }
    assert_eq!(c.count().unwrap(), 8262);
    let loaded = recorded_history(&c.conn);
    for (table, expected) in original {
        assert_eq!(
            loaded.get(&table),
            Some(&expected),
            "lost or changed {table}"
        );
    }
    let mut s = Session::new(w, c);
    s.run(TICKS_PER_HOUR).unwrap();
    assert_eq!(s.world.tick(), m.tick + TICKS_PER_HOUR);
    round_trip(&mut s, &scratch.path().join("continued.hfsave"));
    drop(s);
    assert_eq!(files(&path), before);
}

fn restore(w: &World) -> World {
    let bytes = save::encode(&Snapshot::capture(w)).unwrap();
    save::decode(&bytes).unwrap().restore()
}

#[test]
fn legacy_slots_and_rumours_upgrade_once_only_after_an_arrival() {
    let mut w = World::generate(6, GenParams::small());
    let ids = w.found_party(3);
    let site = w.meta.founding_site;
    let mut slots = opening::pool(6, &[0; opening::PARTY]);
    for slot in &mut slots {
        slot.state = SurvivorState::Missing {
            at: site,
            fate_known: slot.index >= 8,
            truth: match slot.index {
                4 | 8 => Some(true),
                5 | 9 => Some(false),
                _ => None,
            },
        };
    }
    w.survivor_pool = slots;
    w.rumours.push(Rumour {
        who: 4,
        at: site,
        heard: w.tick(),
        from: None,
    });
    let original = w.agents.len();
    let mut no_portal = restore(&w);
    assert_eq!(no_portal.agents.len(), original);
    assert_eq!(no_portal.rumours.len(), 1);
    for slot in &mut no_portal.survivor_pool[..3] {
        slot.state = SurvivorState::Starting;
    }
    let upgraded = restore(&no_portal);
    assert_eq!(upgraded.agents.len(), original + 5);
    assert_eq!(known::unfound(&upgraded).len(), 5);
    for (i, truth) in [(8, true), (9, false)] {
        assert!(matches!(upgraded.survivor_pool[i].state,
            SurvivorState::Missing { at, fate_known: true, truth: Some(t) } if at==site && t==truth));
    }
    // Characterize the existing conversion, including its treatment of a hidden
    // negative outcome. Changing this rule would be a separate migration.
    for i in [4, 5] {
        let SurvivorState::Lost {
            agent,
            found: false,
        } = upgraded.survivor_pool[i].state
        else {
            panic!("unsettled slot {i} did not become a lost person");
        };
        assert!(upgraded.agents.iter().any(|a| a.id == agent && a.alive));
    }
    assert!(upgraded.rumours.is_empty());
    for a in &upgraded.agents {
        assert_eq!(
            a.heard.iter().filter(|r| r.who == 4).count(),
            usize::from(ids.contains(&a.id))
        );
    }
    assert_eq!(digest(&restore(&upgraded)), digest(&upgraded));
}

#[test]
fn failed_commit_and_corrupt_newest_slot_preserve_a_writable_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let ring = save::ring_paths(&dir.path().join("auto"), 3);
    let mut s = Session::new(
        World::generate(6, GenParams::small()),
        Chronicle::in_memory().unwrap(),
    );
    let fav = s.world.found_party(3)[0];
    s.chronicle.set_favourites(&[fav].into()).unwrap();
    s.run(50).unwrap();
    let saved = digest(&s.world);
    let history = recorded_history(&s.chronicle.conn);
    save::write(&s.world, &mut s.chronicle, &ring[0]).unwrap();
    s.run(50).unwrap();
    // A file occupying the staging directory forces a real error even as root.
    let obstacle = ring[0].with_extension("hfsave.tmp");
    fs::write(&obstacle, b"occupied").unwrap();
    let original = files(&ring[0]);
    let write = save::prepare(&s.world, &mut s.chronicle, &ring[0]).unwrap();
    assert!(save::commit(write).is_err());
    assert_eq!(files(&ring[0]), original);
    fs::remove_file(obstacle).unwrap();
    save::write(&s.world, &mut s.chronicle, &ring[1]).unwrap();
    fs::write(ring[1].join("world.bin"), b"incomplete").unwrap();
    drop(s);
    let (path, w, c) = save::read_newest(&ring).unwrap();
    assert_eq!(path, ring[0]);
    assert_eq!(digest(&w), saved);
    assert_eq!(recorded_history(&c.conn), history);
    assert_eq!(c.favourites(), [fav].into());
    // A valid checksum does not imply a decodable snapshot.
    let manifest_path = ring[1].join("manifest.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&manifest_path).unwrap()).unwrap();
    manifest["world_sha256"] = hex::encode(Sha256::digest(b"incomplete")).into();
    fs::write(&manifest_path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(save::verify(&ring[1]).is_ok());
    assert!(save::read(&ring[1]).is_err());
    let (path, fallback, log) = save::read_newest(&ring).unwrap();
    assert_eq!(path, ring[0]);
    assert_eq!(digest(&fallback), saved);
    assert_eq!(recorded_history(&log.conn), history);
    let mut recovered = Session::new(w, c);
    recovered.run(100).unwrap();
    save::write(&recovered.world, &mut recovered.chronicle, &ring[1]).unwrap();
    let (path, w, c) = save::read_newest(&ring).unwrap();
    assert_eq!(path, ring[1]);
    assert_eq!(digest(&w), digest(&recovered.world));
    assert_eq!(c.favourites(), [fav].into());
}
