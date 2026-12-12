//! #978: a valid save loads from its recorded files alone. A rendered Linux rehearsal stalled
//! at startup on a read-only copy of a save with a journal and shared-memory file beside it,
//! and without them failed with "not an error". The saved chronicle carries the working
//! chronicle's WAL flag, and the reader opened it as an ordinary read-only database, which
//! needs (and creates) those sidecar files in the save's folder.
//!
//! Each test checks the world, the Chronicle and the favourites read back as written, that the
//! read returns within a minute, and that the save's folder is left exactly as it was.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use hf_sim::chronicle::Chronicle;
use hf_sim::ids::AgentId;
use hf_sim::time::TICKS_PER_HOUR;

/// What a save should read back as.
#[derive(Debug, PartialEq)]
struct Contents {
    digest: String,
    rows: i64,
    max_tick: Option<i64>,
    favourites: BTreeSet<AgentId>,
}

fn contents(world: &hf_sim::World, chronicle: &Chronicle) -> Contents {
    Contents {
        digest: hf_sim::digest::digest(world).to_string(),
        rows: chronicle.count().unwrap(),
        max_tick: chronicle.max_tick().unwrap(),
        favourites: chronicle.favourites(),
    }
}

/// A seed-1 save after six hours, with one favourite, and what it holds.
fn saved(root: &Path) -> (PathBuf, Contents) {
    let world = hf_sim::World::from_setup(&hf_sim::setup::WorldSetup::new(1));
    let mut s = hf_sim::Session::new(world, Chronicle::working().unwrap());
    s.write_pending().unwrap();
    s.run(6 * TICKS_PER_HOUR).unwrap();
    let first = s.world.agents.iter().find(|a| a.alive).unwrap().id;
    s.chronicle
        .set_favourites(&BTreeSet::from([first]))
        .unwrap();
    let slot = root.join("manual.hfsave");
    hf_sim::save::write(&s.world, &mut s.chronicle, &slot).unwrap();
    let expected = contents(&s.world, &s.chronicle);
    assert!(expected.rows > 0, "six hours wrote no history");
    (slot, expected)
}

/// Every file in the save's folder, with its bytes.
fn files(slot: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<_> = std::fs::read_dir(slot)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect();
    out.sort();
    out
}

/// Read the save on another thread, failing instead of waiting if it does not return.
fn read_within_a_minute(slot: &Path) -> Result<Contents, String> {
    let slot = slot.to_path_buf();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let read = hf_sim::save::read(&slot)
            .map(|(w, c)| contents(&w, &c))
            .map_err(|e| format!("{e:#}"));
        let _ = tx.send(read);
    });
    rx.recv_timeout(Duration::from_secs(60))
        .unwrap_or_else(|_| panic!("the save did not finish loading within a minute"))
}

#[test]
fn reading_a_save_leaves_its_folder_as_written() {
    let root = tempfile::tempdir().unwrap();
    // A folder name that must be escaped in the URI the chronicle is opened by.
    let folder = root.path().join("saves #1, 100% & é");
    std::fs::create_dir(&folder).unwrap();
    let (slot, expected) = saved(&folder);
    let before = files(&slot);
    assert_eq!(read_within_a_minute(&slot), Ok(expected));
    let after = files(&slot);
    let names = |f: &[(String, Vec<u8>)]| f.iter().map(|x| x.0.clone()).collect::<Vec<_>>();
    assert_eq!(
        names(&after),
        names(&before),
        "reading added or removed files"
    );
    assert!(after == before, "reading changed a saved file");
}

#[cfg(unix)]
mod read_only {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// Make the folder and its files read-only, as a packaged or archived save may be. Returns
    /// false where that does not stop writing (the superuser), so the case cannot be tested.
    fn lock(slot: &Path) -> bool {
        for (name, _) in files(slot) {
            let p = slot.join(name);
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o444)).unwrap();
        }
        std::fs::set_permissions(slot, std::fs::Permissions::from_mode(0o555)).unwrap();
        let probe = slot.join("probe");
        if std::fs::write(&probe, b"").is_ok() {
            std::fs::remove_file(probe).unwrap();
            eprintln!("this user can write a read-only folder; not tested here");
            return false;
        }
        true
    }

    /// Let the temporary folder be removed.
    fn unlock(slot: &Path) {
        std::fs::set_permissions(slot, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn a_save_in_a_read_only_folder_loads() {
        let root = tempfile::tempdir().unwrap();
        let (slot, expected) = saved(root.path());
        let before = files(&slot);
        if lock(&slot) {
            let read = read_within_a_minute(&slot);
            assert_eq!(files(&slot), before, "the read-only save changed");
            unlock(&slot);
            assert_eq!(read, Ok(expected));
        }
        unlock(&slot);
    }

    /// The journal and shared-memory files an earlier ordinary read-only open leaves behind,
    /// copied with the save into a read-only folder (the rehearsal's case).
    #[test]
    fn stale_sidecars_beside_a_read_only_save_do_not_stall_it() {
        let root = tempfile::tempdir().unwrap();
        let (slot, expected) = saved(root.path());
        let chronicle = slot.join("chronicle.sqlite");
        let c = rusqlite::Connection::open_with_flags(
            &chronicle,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let n: i64 = c
            .query_row("SELECT count(*) FROM real_history", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, expected.rows);
        drop(c);
        let shm = slot.join("chronicle.sqlite-shm");
        assert!(
            shm.exists(),
            "an ordinary read-only open left no shared-memory file"
        );
        let before = files(&slot);
        if lock(&slot) {
            let read = read_within_a_minute(&slot);
            assert_eq!(files(&slot), before, "the read-only save changed");
            unlock(&slot);
            assert_eq!(read, Ok(expected));
        }
        unlock(&slot);
    }
}
