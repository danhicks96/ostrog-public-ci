//! Three-tier chronicle on SQLite, pattern ported from the earlier prototype.
//!
//! `real_history` is append-only and immutable (schema triggers reject UPDATE/DELETE).
//! `taught_history` holds what communities tell each other, versioned, allowed to drift.
//! Era summaries are aggregates over real rows. Every narrative line produced anywhere in the
//! game carries a `real_history.id`; the audit test checks that no line lacks one.

use anyhow::Result;
use rusqlite::{params, Connection};

use crate::building::{SurfaceBuild, SurfaceLayer};
use crate::events::{Event, Severity};

/// (history_id, community, version, narrative, real kind, real tick)
pub type TaughtRow = (i64, i64, i64, String, String, u64);

pub struct Chronicle {
    pub conn: Connection,
    path: Option<std::path::PathBuf>,
    // Drop the connection before the directory, including on platforms that lock open files.
    workspace: Option<std::sync::Arc<tempfile::TempDir>>,
}

pub const SCHEMA_VERSION: i64 = 1;

const FLOOR_LAYER: i64 = 1;
const ROOF_LAYER: i64 = 2;

fn insert_surface(tx: &rusqlite::Transaction<'_>, b: &SurfaceBuild) -> Result<()> {
    let layer = match b.layer {
        SurfaceLayer::Floor => FLOOR_LAYER,
        SurfaceLayer::Roof => ROOF_LAYER,
    };
    tx.prepare_cached(
        "INSERT INTO built_record(tick, x, y, z, agent, layer, surface_order)
         VALUES (?1,?2,?3,?4,?5,?6,?7)
         ON CONFLICT(surface_order) WHERE surface_order IS NOT NULL DO NOTHING",
    )?
    .execute(params![
        b.tick, b.at.x, b.at.y, b.at.z, b.agent.0, layer, b.order.0
    ])?;
    Ok(())
}

impl Chronicle {
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        let c = Chronicle {
            conn,
            path: None,
            workspace: None,
        };
        c.init_schema()?;
        Ok(c)
    }

    pub fn in_memory() -> Result<Self> {
        Self::open(":memory:")
    }

    /// A chronicle kept in a working file in the system temporary folder rather than in
    /// memory: a long game's history runs to hundreds of thousands of rows (about 230 bytes
    /// each in memory), and on disk only a small page cache stays resident. The file is
    /// removed once the chronicle and any prepared saves are dropped.
    pub fn working() -> Result<Self> {
        Self::working_in(&std::env::temp_dir())
    }

    fn working_in(root: &std::path::Path) -> Result<Self> {
        let workspace = tempfile::Builder::new()
            .prefix("ostrog-")
            .tempdir_in(root)?;
        let path = workspace.path().join("chronicle.sqlite");
        let conn = Connection::open(&path)?;
        let c = Self {
            conn,
            path: Some(path),
            workspace: Some(std::sync::Arc::new(workspace)),
        };
        c.init_schema()?;
        c.conn.execute_batch("PRAGMA cache_size = -8192;")?;
        Ok(c)
    }

    pub(crate) fn workspace(&self) -> Option<std::sync::Arc<tempfile::TempDir>> {
        self.workspace.clone()
    }

    /// The working file, for a disk-backed chronicle.
    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS real_history (
                id        INTEGER PRIMARY KEY,
                event_id  INTEGER NOT NULL UNIQUE,
                tick      INTEGER NOT NULL,
                severity  INTEGER NOT NULL,
                kind      TEXT NOT NULL,
                x INTEGER, y INTEGER, z INTEGER,
                detail    TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS real_history_tick ON real_history(tick);
            CREATE INDEX IF NOT EXISTS real_history_kind ON real_history(kind);
            CREATE TRIGGER IF NOT EXISTS real_history_no_update BEFORE UPDATE ON real_history
                BEGIN SELECT RAISE(ABORT, 'real history is immutable'); END;
            CREATE TRIGGER IF NOT EXISTS real_history_no_delete BEFORE DELETE ON real_history
                BEGIN SELECT RAISE(ABORT, 'real history is immutable'); END;
            CREATE TABLE IF NOT EXISTS entity_ref (
                history_id INTEGER NOT NULL REFERENCES real_history(id),
                entity_kind TEXT NOT NULL,
                entity_id  INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS entity_ref_entity ON entity_ref(entity_kind, entity_id);
            CREATE TABLE IF NOT EXISTS taught_history (
                id          INTEGER PRIMARY KEY,
                history_id  INTEGER NOT NULL REFERENCES real_history(id),
                community   INTEGER NOT NULL,
                version     INTEGER NOT NULL,
                narrative   TEXT NOT NULL,
                intensity   REAL NOT NULL
            );
            -- Who built what where (#292 item 2, WP-08 8.6): one row per finished wall, door,
            -- floor, roof or structure. Its own table: most construction isn't real_history
            -- news. Roofs and floors use a typed layer and their finished order ID for replay.
            CREATE TABLE IF NOT EXISTS built_record (
                tick INTEGER NOT NULL,
                x INTEGER NOT NULL, y INTEGER NOT NULL, z INTEGER NOT NULL,
                agent INTEGER NOT NULL,
                layer INTEGER NOT NULL DEFAULT 0,
                surface_order INTEGER
            );
            CREATE INDEX IF NOT EXISTS built_record_at ON built_record(x, y, z);
            CREATE TABLE IF NOT EXISTS era_summary (
                id INTEGER PRIMARY KEY,
                from_tick INTEGER NOT NULL, to_tick INTEGER NOT NULL,
                kind TEXT NOT NULL, count INTEGER NOT NULL
            );
            "#,
        )?;
        // Preserve untyped older rows. No floor or roof attribution can be inferred for them.
        for (column, alter) in [
            (
                "layer",
                "ALTER TABLE built_record ADD COLUMN layer INTEGER NOT NULL DEFAULT 0",
            ),
            (
                "surface_order",
                "ALTER TABLE built_record ADD COLUMN surface_order INTEGER",
            ),
        ] {
            let present = self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('built_record') WHERE name = ?1)",
                [column],
                |r| r.get::<_, bool>(0),
            )?;
            if !present {
                self.conn.execute(alter, [])?;
            }
        }
        self.conn.execute(
            "CREATE UNIQUE INDEX IF NOT EXISTS built_record_surface_order ON built_record(surface_order) WHERE surface_order IS NOT NULL",
            [],
        )?;
        self.conn.execute(
            "INSERT OR IGNORE INTO meta(key, value) VALUES ('schema_version', ?1)",
            params![SCHEMA_VERSION.to_string()],
        )?;
        Ok(())
    }

    /// Re-apply the additive schema after copying a save into a fresh working chronicle.
    /// SQLite backup replaces the destination contents, so tables introduced after an older
    /// save was written must be recreated without disturbing the save's existing rows.
    pub(crate) fn ensure_schema(&self) -> Result<()> {
        self.init_schema()
    }

    /// Record a batch of events in one transaction. Trace does not enter real history,
    /// but construction traces still go into the build record.
    pub fn record(&mut self, events: &[Event]) -> Result<usize> {
        self.record_tick(events, &[])
    }

    /// Keep building provenance in the same transaction and order as ordinary build rows
    /// without passing it through the simulation's event stream.
    pub(crate) fn record_tick(
        &mut self,
        events: &[Event],
        builds: &[SurfaceBuild],
    ) -> Result<usize> {
        if events.is_empty() && builds.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.transaction()?;
        let mut n = 0;
        {
            let mut ins = tx.prepare_cached(
                "INSERT INTO real_history(event_id, tick, severity, kind, x, y, z, detail) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            )?;
            let mut eref = tx.prepare_cached(
                "INSERT INTO entity_ref(history_id, entity_kind, entity_id) VALUES (?1,'agent',?2)",
            )?;
            let mut kref = tx.prepare_cached(
                "INSERT INTO entity_ref(history_id, entity_kind, entity_id) VALUES (?1,?2,?3)",
            )?;
            let mut built = tx.prepare_cached(
                "INSERT INTO built_record(tick, x, y, z, agent) VALUES (?1,?2,?3,?4,?5)",
            )?;
            let mut builds = builds.iter().peekable();
            for e in events {
                while builds.peek().is_some_and(|b| b.before_event <= e.id.0) {
                    insert_surface(&tx, builds.next().expect("next surface build"))?;
                }
                if let crate::events::EventKind::Built { agent, at, .. } = &e.kind {
                    built.execute(params![e.tick, at.x, at.y, at.z, agent.0])?;
                }
                if e.severity == Severity::Trace {
                    continue;
                }
                let detail = serde_json::to_string(&e.kind)?;
                let (x, y, z) = match e.at {
                    Some(p) => (Some(p.x), Some(p.y), Some(p.z)),
                    None => (None, None, None),
                };
                ins.execute(params![
                    e.id.0,
                    e.tick,
                    e.severity as i64,
                    e.kind_name(),
                    x,
                    y,
                    z,
                    detail
                ])?;
                let hid = tx.last_insert_rowid();
                for a in e.participants() {
                    eref.execute(params![hid, a.0])?;
                }
                for (kind, id) in e.refs() {
                    kref.execute(params![hid, kind, id as i64])?;
                }
                n += 1;
            }
            for b in builds {
                insert_surface(&tx, b)?;
            }
        }
        tx.commit()?;
        Ok(n)
    }

    /// Who last built what stands in the cell (#292 item 2), excluding the roof layer overhead.
    /// None for things that stood before the record began or were never built.
    pub fn built_at(&self, p: crate::ids::TilePos) -> Result<Option<(u64, crate::ids::AgentId)>> {
        Ok(self.tile_build_at(p)?.map(|(tick, who, _)| (tick, who)))
    }

    /// The latest build at this cell is a floor, not a later wall or piece of furniture.
    pub fn floor_built_at(
        &self,
        p: crate::ids::TilePos,
    ) -> Result<Option<(u64, crate::ids::AgentId)>> {
        Ok(self
            .tile_build_at(p)?
            .and_then(|(tick, who, layer)| (layer == FLOOR_LAYER).then_some((tick, who))))
    }

    fn tile_build_at(
        &self,
        p: crate::ids::TilePos,
    ) -> Result<Option<(u64, crate::ids::AgentId, i64)>> {
        let mut st = self.conn.prepare_cached(
            "SELECT tick, agent, layer FROM built_record WHERE x = ?1 AND y = ?2 AND z = ?3 AND layer != ?4
             ORDER BY rowid DESC LIMIT 1",
        )?;
        let mut rows = st.query(params![p.x, p.y, p.z, ROOF_LAYER])?;
        rows.next()?
            .map(|r| {
                Ok((
                    r.get::<_, i64>(0)? as u64,
                    crate::ids::AgentId(r.get::<_, i64>(1)? as u32),
                    r.get(2)?,
                ))
            })
            .transpose()
    }

    /// The builder of the current roof. A record for an older roof does not name this one.
    pub fn roof_builder_at(
        &self,
        p: crate::ids::TilePos,
        built: u64,
    ) -> Result<Option<crate::ids::AgentId>> {
        let mut st = self.conn.prepare_cached(
            "SELECT agent FROM built_record WHERE x = ?1 AND y = ?2 AND z = ?3 AND layer = ?4 AND tick = ?5
             ORDER BY rowid DESC LIMIT 1",
        )?;
        let mut rows = st.query(params![p.x, p.y, p.z, ROOF_LAYER, built])?;
        rows.next()?
            .map(|r| Ok(crate::ids::AgentId(r.get::<_, i64>(0)? as u32)))
            .transpose()
    }

    /// The real_history row id of a recorded event, if it was persisted.
    pub fn history_id(&self, event_id: crate::ids::EventId) -> Result<Option<i64>> {
        let mut st = self
            .conn
            .prepare_cached("SELECT id FROM real_history WHERE event_id = ?1")?;
        let mut rows = st.query(params![event_id.0])?;
        Ok(rows.next()?.map(|r| r.get(0)).transpose()?)
    }

    /// A community's telling of a real event: what they say, how strongly, which version.
    pub fn teach(
        &mut self,
        history_id: i64,
        community: i64,
        version: i64,
        narrative: &str,
        intensity: f64,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO taught_history(history_id, community, version, narrative, intensity) VALUES (?1,?2,?3,?4,?5)",
            params![history_id, community, version, narrative, intensity],
        )?;
        Ok(())
    }

    /// Taught rows with the real event they refer to: (history_id, community, version, narrative, real kind, real tick).
    pub fn taught(&self, limit: usize) -> Result<Vec<TaughtRow>> {
        let mut st = self.conn.prepare_cached(
            "SELECT t.history_id, t.community, t.version, t.narrative, r.kind, r.tick FROM taught_history t JOIN real_history r ON r.id = t.history_id ORDER BY t.id DESC LIMIT ?1",
        )?;
        let rows = st
            .query_map(params![limit as i64], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get::<_, i64>(5)? as u64,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// The stored row of an event: (history id, tick, detail json).
    pub fn row(&self, event_id: crate::ids::EventId) -> Result<Option<(i64, u64, String)>> {
        let mut st = self
            .conn
            .prepare_cached("SELECT id, tick, detail FROM real_history WHERE event_id = ?1")?;
        let mut rows = st.query(params![event_id.0])?;
        Ok(rows
            .next()?
            .map(|r| -> rusqlite::Result<(i64, u64, String)> {
                Ok((r.get(0)?, r.get::<_, i64>(1)? as u64, r.get(2)?))
            })
            .transpose()?)
    }

    /// Taught rows whose real event is missing (must be zero: taught history is a telling
    /// of a real event, never free-standing).
    pub fn orphan_taught(&self) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM taught_history t LEFT JOIN real_history r ON r.id = t.history_id WHERE r.id IS NULL",
            [],
            |r| r.get(0),
        )?)
    }

    /// Write one era row (per-kind count over a tick span). Idempotent per (span, kind).
    pub fn write_era(&self, from_tick: u64, to_tick: u64, kind: &str, count: i64) -> Result<()> {
        self.conn.execute(
            "DELETE FROM era_summary WHERE from_tick = ?1 AND to_tick = ?2 AND kind = ?3",
            params![from_tick as i64, to_tick as i64, kind],
        )?;
        self.conn.execute(
            "INSERT INTO era_summary(from_tick, to_tick, kind, count) VALUES (?1,?2,?3,?4)",
            params![from_tick as i64, to_tick as i64, kind, count],
        )?;
        Ok(())
    }

    /// Per-kind counts of recorded events in a tick span.
    pub fn counts_between(&self, from_tick: u64, to_tick: u64) -> Result<Vec<(String, i64)>> {
        let mut st = self.conn.prepare_cached(
            "SELECT kind, COUNT(*) FROM real_history WHERE tick >= ?1 AND tick < ?2 GROUP BY kind",
        )?;
        let rows = st
            .query_map(params![from_tick as i64, to_tick as i64], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn count(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM real_history", [], |r| r.get(0))?)
    }

    /// The newest event id recorded, if any.
    pub fn max_event_id(&self) -> Result<Option<u32>> {
        Ok(self
            .conn
            .query_row("SELECT MAX(event_id) FROM real_history", [], |r| {
                r.get::<_, Option<i64>>(0)
            })?
            .map(|v| v as u32))
    }

    pub fn max_tick(&self) -> Result<Option<i64>> {
        Ok(self
            .conn
            .query_row("SELECT MAX(tick) FROM real_history", [], |r| r.get(0))?)
    }

    /// Force the WAL into the main file so the on-disk file is self-contained for hashing.
    pub fn checkpoint(&self) -> Result<()> {
        self.conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(())
    }

    /// Recent rows for the history view: (history_id, tick, kind, detail json).
    pub fn recent(
        &self,
        min_severity: Severity,
        limit: usize,
    ) -> Result<Vec<(i64, u64, String, String)>> {
        let mut st = self.conn.prepare_cached(
            "SELECT id, tick, kind, detail FROM real_history WHERE severity >= ?1 ORDER BY id DESC LIMIT ?2",
        )?;
        let rows = st
            .query_map(params![min_severity as i64, limit as i64], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)? as u64,
                    r.get(2)?,
                    r.get(3)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// The viewer's favourited people for this save, stored in the chronicle's `meta` table
    /// so they survive save and load without touching the world snapshot (#413).
    pub fn favourites(&self) -> std::collections::BTreeSet<crate::ids::AgentId> {
        let raw: Option<String> = self
            .conn
            .query_row("SELECT value FROM meta WHERE key = 'favourites'", [], |r| {
                r.get(0)
            })
            .ok();
        raw.unwrap_or_default()
            .split(',')
            .filter_map(|s| s.trim().parse::<u32>().ok())
            .map(crate::ids::AgentId)
            .collect()
    }

    /// Persist the viewer's favourited people for this save in the chronicle's `meta` table.
    pub fn set_favourites(
        &self,
        favs: &std::collections::BTreeSet<crate::ids::AgentId>,
    ) -> Result<()> {
        let val: String = favs
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(",");
        self.conn.execute(
            "INSERT INTO meta(key, value) VALUES ('favourites', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![val],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{EventKind, EventSink};

    #[test]
    fn real_history_is_immutable() {
        let mut c = Chronicle::in_memory().unwrap();
        let mut sink = EventSink::default();
        sink.push(
            5,
            None,
            Severity::Major,
            EventKind::WorldCreated { seed: 1 },
        );
        c.record(&sink.drain()).unwrap();
        assert!(c
            .conn
            .execute("UPDATE real_history SET tick = 9", [])
            .is_err());
        assert!(c.conn.execute("DELETE FROM real_history", []).is_err());
        assert_eq!(c.count().unwrap(), 1);
    }
}

#[cfg(test)]
mod surface_order_tests {
    use super::*;
    use crate::events::EventKind;
    use crate::ids::{AgentId, EventId, StructureId, TilePos};
    use crate::work::DesignationId;

    #[test]
    fn same_tick_floor_does_not_replace_a_later_tile_record() {
        let mut c = Chronicle::in_memory().unwrap();
        let at = TilePos::new(4, 9, 2);
        let b = SurfaceBuild {
            order: DesignationId(4),
            tick: 123,
            at,
            agent: AgentId(1),
            layer: SurfaceLayer::Floor,
            before_event: 75,
        };
        let later = Event {
            id: EventId(75),
            tick: 123,
            at: Some(at),
            severity: Severity::Trace,
            kind: EventKind::Built {
                made: None,
                shelter_nights: None,
                agent: AgentId(2),
                structure: StructureId(1),
                at,
            },
        };
        c.record_tick(&[later], &[b]).unwrap();
        c.record_tick(&[], &[b]).unwrap();
        assert_eq!(c.built_at(at).unwrap(), Some((123, AgentId(2))));
        assert_eq!(c.floor_built_at(at).unwrap(), None);
        let n: i64 = c
            .conn
            .query_row("SELECT COUNT(*) FROM built_record", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 2);
    }
}
