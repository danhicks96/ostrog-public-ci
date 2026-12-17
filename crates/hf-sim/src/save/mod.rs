//! Save = one consistent unit (DECISIONS D8): `world.bin` + `chronicle.sqlite` +
//! `manifest.json` in a `.hfsave` directory, written atomically via `.tmp` + rename.

pub mod manifest;
pub mod migrate;
pub mod snapshot;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};

use crate::chronicle::Chronicle;
use crate::world_state::World;
use manifest::Manifest;
use snapshot::Snapshot;

/// Format 2: MessagePack with field names (additive fields default); format 1 was a
/// positional pre-release encoding and is refused.
pub const FORMAT_VERSION: u32 = 2;
pub const GAME_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Named-field MessagePack: new fields with `#[serde(default)]` load from older saves.
pub fn encode(snap: &Snapshot) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut ser = rmp_serde::Serializer::new(&mut out).with_struct_map();
    serde::Serialize::serialize(snap, &mut ser)?;
    Ok(out)
}

pub fn decode(bytes: &[u8]) -> Result<Snapshot<'static>> {
    Ok(rmp_serde::from_slice(bytes)?)
}

/// Everything needed to finish a save off the simulation thread. No file is written on
/// the simulation thread: a disk-backed chronicle is pinned at this moment by a read-only
/// connection holding a read transaction (WAL keeps that snapshot while the game appends),
/// an in-memory one is copied memory-to-memory; `commit` writes either.
pub struct Prepared {
    pub dir: PathBuf,
    pub world_bytes: Vec<u8>,
    pub chron: rusqlite::Connection,
    _workspace: Option<std::sync::Arc<tempfile::TempDir>>,
    pub seed: u64,
    pub tick: u64,
}

/// Capture the world and copy the chronicle (both must happen on the simulation thread).
pub fn prepare(world: &World, chronicle: &mut Chronicle, dir: &Path) -> Result<Prepared> {
    // A caller can save immediately after a construction step, before a Session write.
    // The order ID makes persisting the same provenance again safe.
    chronicle.record_tick(&[], &world.surface_builds)?;
    let snap = Snapshot::capture(world);
    let world_bytes = encode(&snap)?;
    let chron = match chronicle.path() {
        Some(path) => {
            let c = rusqlite::Connection::open_with_flags(
                path,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )?;
            // The read transaction fixes the snapshot the backup in `commit` will copy.
            c.execute_batch("BEGIN; SELECT count(*) FROM real_history;")?;
            c
        }
        None => {
            let mut c = rusqlite::Connection::open_in_memory()?;
            let backup = rusqlite::backup::Backup::new(&chronicle.conn, &mut c)?;
            backup.run_to_completion(4096, std::time::Duration::from_millis(0), None)?;
            drop(backup);
            c
        }
    };
    Ok(Prepared {
        dir: dir.to_path_buf(),
        world_bytes,
        chron,
        _workspace: chronicle.workspace(),
        seed: world.seed(),
        tick: world.tick(),
    })
}

/// Finish a prepared save atomically on any thread: write into `.tmp`, then rename over
/// the slot. The manifest hashes the exact bytes written.
pub fn commit(p: Prepared) -> Result<()> {
    let dir = &p.dir;
    let tmp = suffixed(dir, ".tmp");
    if tmp.exists() {
        fs::remove_dir_all(&tmp)?;
    }
    fs::create_dir_all(&tmp)?;
    fs::write(tmp.join("world.bin"), &p.world_bytes)?;
    let chron_path = tmp.join("chronicle.sqlite");
    {
        let mut dst = rusqlite::Connection::open(&chron_path)?;
        dst.execute_batch("PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF;")?;
        let backup = rusqlite::backup::Backup::new(&p.chron, &mut dst)?;
        backup.run_to_completion(4096, std::time::Duration::from_millis(0), None)?;
    }
    let manifest = Manifest::new(
        FORMAT_VERSION,
        GAME_VERSION,
        p.seed,
        p.tick,
        &p.world_bytes,
        manifest::sha256_file(&chron_path)?,
    );
    fs::write(
        tmp.join("manifest.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    install_staged(dir, &tmp)
}

fn suffixed(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    name.into()
}

fn install_staged(dir: &Path, tmp: &Path) -> Result<()> {
    let old = suffixed(dir, ".old");
    if dir.exists() {
        // If a verified backup already exists, only replace it with a readable save.
        // This extra read is needed only after an interrupted replacement.
        if verify(&old).is_ok() && read_one(dir).is_err() {
            remove_copy(dir)?;
        } else {
            if old.exists() {
                remove_copy(&old)?;
            }
            fs::rename(dir, &old)?;
        }
    }
    fs::rename(tmp, dir)?;
    // The replacement is installed. Cleanup failure must not report a failed write.
    let _ = remove_copy(&old);
    Ok(())
}

fn remove_copy(path: &Path) -> std::io::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

/// Write a save. The chronicle must belong to this world (same tick).
pub fn write(world: &World, chronicle: &mut Chronicle, dir: &Path) -> Result<()> {
    commit(prepare(world, chronicle, dir)?)
}

/// Verify a save directory without loading it. Returns the manifest.
///
/// Checks the manifest, both file hashes, and that the chronicle records nothing after the
/// manifest's tick: two saves stitched together pass the hashes once the manifest is edited to
/// match, yet resume refuses the pair (#981). The world is not decoded, so a manifest whose seed
/// or tick alone was edited still passes here and is refused on load.
pub fn verify(dir: &Path) -> Result<Manifest> {
    let m: Manifest =
        serde_json::from_slice(&fs::read(dir.join("manifest.json")).context("manifest missing")?)?;
    if m.magic != manifest::MAGIC && m.magic != manifest::LEGACY_MAGIC {
        bail!("not an Ostrog save");
    }
    if m.format_version > FORMAT_VERSION {
        bail!(
            "save format {} is newer than this game understands ({}); update the game",
            m.format_version,
            FORMAT_VERSION
        );
    }
    // Hashed a block at a time, not read whole: the ring checks every slot before each save.
    let world_sha = manifest::sha256_file(&dir.join("world.bin")).context("world.bin missing")?;
    let chron_sha =
        manifest::sha256_file(&dir.join("chronicle.sqlite")).context("chronicle missing")?;
    if world_sha != m.world_sha256 {
        bail!("world.bin does not match manifest (corrupt or interrupted write)");
    }
    if chron_sha != m.chronicle_sha256 {
        bail!("chronicle.sqlite does not match manifest (corrupt or interrupted write)");
    }
    if let Some(mt) = recorded_last_tick(&dir.join("chronicle.sqlite"))
        .context("the save's chronicle could not be read")?
    {
        if mt > m.tick {
            bail!(
                "chronicle is ahead of the world ({} > {}): the files are from different saves",
                mt,
                m.tick
            );
        }
    }
    Ok(m)
}

/// The last tick a save's chronicle file records, read in place without sidecar files (one
/// indexed lookup). A chronicle with no history table yet, as the load path would create it,
/// records nothing.
fn recorded_last_tick(path: &Path) -> Result<Option<u64>> {
    use rusqlite::OpenFlags;
    let c = rusqlite::Connection::open_with_flags(
        immutable_uri(path)?,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )?;
    let has_history: bool = c.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'real_history')",
        [],
        |r| r.get(0),
    )?;
    if !has_history {
        return Ok(None);
    }
    let last: Option<i64> = c.query_row("SELECT MAX(tick) FROM real_history", [], |r| r.get(0))?;
    Ok(last.map(|t| t.max(0) as u64))
}

/// Load a save. Runs the migration chain if the format is older. The chronicle is opened
/// from a copy inside the save directory.
pub fn read(dir: &Path) -> Result<(World, Chronicle)> {
    read_one(dir).or_else(|error| read_one(&suffixed(dir, ".old")).or(Err(error)))
}

fn read_one(dir: &Path) -> Result<(World, Chronicle)> {
    read_verified(dir, verify(dir)?)
}

fn read_verified(dir: &Path, m: Manifest) -> Result<(World, Chronicle)> {
    let world_bytes = fs::read(dir.join("world.bin"))?;
    let world_bytes = migrate::migrate(m.format_version, FORMAT_VERSION, world_bytes)?;
    let snap: Snapshot = decode(&world_bytes)?;
    let world = snap.restore();
    // The hashes only show the files match each other; an edited world can carry any id.
    if let Some(id) = world.designations.iter().find_map(|d| match d.kind {
        crate::work::DesignationKind::Craft(id) if !crate::work::recipes::known(id) => Some(id),
        _ => None,
    }) {
        bail!("the save orders unknown recipe {id}; it was edited or comes from a newer game");
    }
    if world.seed() != m.seed {
        return Err(anyhow!(
            "manifest seed {} disagrees with world seed {}",
            m.seed,
            world.seed()
        ));
    }
    if world.tick() != m.tick {
        return Err(anyhow!(
            "manifest tick {} disagrees with world tick {}",
            m.tick,
            world.tick()
        ));
    }
    // The save's chronicle file is never opened for writing: it is copied into a fresh
    // working chronicle so the save on disk stays byte-identical to its manifest.
    let mut chronicle = Chronicle::working()?;
    copy_recorded_chronicle(&dir.join("chronicle.sqlite"), &mut chronicle.conn)
        .context("the save's chronicle could not be read")?;
    // The backup replaces the freshly initialized schema with the save's older one. Re-apply
    // additive tables and indexes before simulation can record events introduced since the save.
    chronicle.ensure_schema()?;
    if let Some(mt) = chronicle.max_tick()? {
        if mt as u64 > world.tick() {
            bail!(
                "chronicle is ahead of the world ({} > {})",
                mt,
                world.tick()
            );
        }
    }
    Ok((world, chronicle))
}

/// Copy a save's verified chronicle file into `dst`, reading only that file.
///
/// The file carries the working chronicle's WAL flag, so an ordinary read-only open needs a
/// shared-memory file beside it: in a read-only folder it fails, and beside a stale one left
/// by another reader it can wait forever. Its bytes were just checked against the manifest and
/// nothing writes a save in place, so it is opened as immutable: no locks, no sidecar files
/// read or created. The copy gives up after a bounded wait instead of retrying for ever.
fn copy_recorded_chronicle(path: &Path, dst: &mut rusqlite::Connection) -> Result<()> {
    use rusqlite::backup::{Backup, StepResult};
    use rusqlite::OpenFlags;
    let src = rusqlite::Connection::open_with_flags(
        immutable_uri(path)?,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )?;
    let backup = Backup::new(&src, dst)?;
    let mut waits = 0;
    loop {
        match backup.step(1024)? {
            StepResult::Done => return Ok(()),
            StepResult::More => waits = 0,
            _ if waits < 50 => {
                waits += 1;
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            _ => bail!("the chronicle stayed locked for a second"),
        }
    }
}

/// A read-only, immutable SQLite URI for `path` (absolute, `/`-separated, percent-encoded).
fn immutable_uri(path: &Path) -> Result<String> {
    use std::fmt::Write;
    let absolute = std::path::absolute(path)?;
    let text = absolute
        .to_str()
        .ok_or_else(|| anyhow!("the save's path is not valid Unicode"))?
        .replace('\\', "/");
    let mut uri = String::from("file://");
    if !text.starts_with('/') {
        uri.push('/'); // a Windows drive: file:///C:/...
    }
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => {
                uri.push(b as char)
            }
            _ => write!(uri, "%{b:02X}")?,
        }
    }
    uri.push_str("?mode=ro&immutable=1");
    Ok(uri)
}

/// Ring slot paths `base.0.hfsave` .. `base.{n-1}.hfsave`.
pub fn ring_paths(base: &Path, n: usize) -> Vec<PathBuf> {
    (0..n)
        .map(|i| PathBuf::from(format!("{}.{i}.hfsave", base.display())))
        .collect()
}

/// The slot to overwrite next: the oldest (lowest tick) or the first invalid one.
pub fn next_ring_slot(ring: &[PathBuf]) -> PathBuf {
    let mut best: Option<(u64, PathBuf)> = None;
    for p in ring {
        match slot_manifest(p) {
            Ok(m) => {
                if best.as_ref().map(|b| m.tick < b.0).unwrap_or(true) {
                    best = Some((m.tick, p.clone()));
                }
            }
            Err(_) => return p.clone(),
        }
    }
    best.map(|b| b.1).unwrap_or_else(|| ring[0].clone())
}

// A slot's canonical copy takes precedence over its backup, even if a new world
// overwrote a high-tick save and the old copy survived the cleanup.
fn ranked_copies(ring: &[PathBuf]) -> Vec<(PathBuf, Manifest, bool)> {
    let mut candidates: Vec<_> = ring
        .iter()
        .filter_map(|path| {
            if let Ok(m) = verify(path) {
                Some((path.clone(), m, true))
            } else {
                let old = suffixed(path, ".old");
                verify(&old).ok().map(|m| (old, m, false))
            }
        })
        .collect();
    candidates.sort_by_key(|(_, m, _)| std::cmp::Reverse(m.tick));
    candidates
}

/// Choose the newest checksum-valid copy, for callers that only need its manifest.
pub fn newest_valid(ring: &[PathBuf]) -> Option<(PathBuf, Manifest)> {
    ranked_copies(ring)
        .into_iter()
        .next()
        .map(|(path, m, _)| (path, m))
}

/// Load the newest fully readable save, including backups left by an interrupted write.
/// A checksum-valid but unreadable candidate must not prevent recovery from an older slot.
pub fn read_newest(ring: &[PathBuf]) -> Option<(PathBuf, World, Chronicle)> {
    let mut candidates = ranked_copies(ring);
    while !candidates.is_empty() {
        let (path, m, canonical) = candidates.remove(0);
        if let Ok((world, chronicle)) = read_verified(&path, m) {
            return Some((path, world, chronicle));
        }
        if canonical {
            let old = suffixed(&path, ".old");
            if let Ok(m) = verify(&old) {
                let i = candidates.partition_point(|(_, next, _)| next.tick >= m.tick);
                candidates.insert(i, (old, m, false));
            }
        }
    }
    None
}

/// The manifest of the preferred checksum-valid copy of a slot.
pub fn slot_manifest(dir: &Path) -> Result<Manifest> {
    verify(dir).or_else(|error| verify(&suffixed(dir, ".old")).or(Err(error)))
}

/// Check for any on-disk manual save copy before offering to load it.
pub fn slot_exists(dir: &Path) -> bool {
    dir.exists() || suffixed(dir, ".old").exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_install_never_discards_the_readable_backup() {
        let root = tempfile::tempdir().unwrap();
        let slot = root.path().join("manual.hfsave");
        let backup = suffixed(&slot, ".old");
        let world = World::generate(8, crate::world::gen::GenParams::small());
        let mut chronicle = Chronicle::in_memory().unwrap();
        write(&world, &mut chronicle, &slot).unwrap();
        // An interrupted install leaves the old slot; a broken copy has since appeared.
        fs::rename(&slot, &backup).unwrap();
        fs::write(&slot, b"broken").unwrap();
        assert!(install_staged(&slot, &suffixed(&slot, ".tmp")).is_err());
        assert_eq!(read(&slot).unwrap().0.seed(), 8);
        assert!(backup.is_dir());
        write(&world, &mut chronicle, &slot).unwrap();
        assert!(verify(&slot).is_ok());
        assert!(!backup.exists());
    }
}
