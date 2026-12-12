//! Durable off-world decision history. See docs/EMERGENCE.md.
//! The recorder observes the end of each tick and never schedules an action.
use anyhow::{ensure, Context, Result};
use hf_sim::{
    agents::Species,
    digest::digest,
    ids::AgentId,
    intent::{Outcome, Target},
    policy::DecisionPolicy,
    time::TICKS_PER_HOUR,
    world::gen::GenParams,
    World,
};
use rusqlite::{params, Connection};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
};

const SCHEMA: &str = r#"
PRAGMA user_version=1;
PRAGMA foreign_keys=ON;
CREATE TABLE run(seed TEXT, focus INTEGER, start_tick INTEGER, end_tick INTEGER,
 policy TEXT, start_digest TEXT, final_digest TEXT, status TEXT);
CREATE TABLE people(id INTEGER PRIMARY KEY, name TEXT NOT NULL);
CREATE TABLE cycles(tick INTEGER PRIMARY KEY, chosen TEXT, reasons TEXT, put_off TEXT, mode TEXT);
CREATE TABLE options(tick INTEGER REFERENCES cycles, rank INTEGER, action TEXT, cycle TEXT,
 chosen INTEGER, score REAL, rejected TEXT, cue TEXT, cue_tick INTEGER, cue_delta REAL, details TEXT,
 PRIMARY KEY(tick,rank)) WITHOUT ROWID;
CREATE TABLE transitions(id INTEGER PRIMARY KEY, person INTEGER REFERENCES people,
 tick INTEGER, state TEXT, purpose TEXT, target_id INTEGER, x INTEGER, y INTEGER, z INTEGER,
 aim TEXT, score REAL, started INTEGER REFERENCES transitions);
CREATE INDEX personal_history ON transitions(person,tick);
CREATE INDEX results ON transitions(started);
CREATE INDEX cues ON options(cue,tick) WHERE cue IS NOT NULL;
CREATE TABLE events(id INTEGER PRIMARY KEY,tick INTEGER,kind TEXT,details TEXT);
CREATE TABLE participants(person INTEGER REFERENCES people,event INTEGER REFERENCES events,
 PRIMARY KEY(person,event)) WITHOUT ROWID;
CREATE VIEW attempts AS
 SELECT s.id,s.person,s.tick,s.purpose,s.target_id,s.x,s.y,s.z,s.aim,s.score,s.state AS initial,
 e.tick AS ended,e.state AS outcome FROM transitions s LEFT JOIN transitions e ON e.started=s.id
 WHERE s.state IN ('Started','Resumed','ChangedApproach');
"#;

#[derive(Default)]
struct Observer {
    seen: BTreeSet<AgentId>,
    open: BTreeMap<AgentId, (Target, i64)>,
}

impl Observer {
    fn observe(&mut self, w: &World, db: &Connection) -> Result<()> {
        let now = w.tick();
        for a in w.agents.iter().filter(|a| a.species == Species::Person) {
            if self.seen.insert(a.id) {
                db.execute("INSERT INTO people VALUES(?,?)", params![a.id.0, a.name])?;
            }
            // The 24-entry history is ordered by insertion. Several failed
            // starts can share a tick, so a tick is not an attempt identifier.
            let h = &a.intent.history;
            let start = h.partition_point(|r| r.tick < now);
            for r in &h[start..] {
                let t = r.target;
                let begins = matches!(
                    r.outcome,
                    Outcome::Started | Outcome::Resumed | Outcome::ChangedApproach
                );
                // Expiration can refer to a suspended attempt while a newer one
                // is active. Never infer an outcome from timing alone.
                let parent =
                    if begins || matches!(r.outcome, Outcome::Expired | Outcome::Superseded) {
                        None
                    } else {
                        self.open
                            .get(&a.id)
                            .filter(|(old, _)| *old == t)
                            .map(|(_, id)| *id)
                    };
                let mut insert = db.prepare_cached(
                    "INSERT INTO transitions(person,tick,state,purpose,target_id,x,y,z,aim,score,started)
                     VALUES(?,?,?,?,?,?,?,?,?,?,?)")?;
                insert.execute(params![
                    a.id.0,
                    now,
                    format!("{:?}", r.outcome),
                    format!("{:?}", t.purpose),
                    t.id,
                    t.at.x,
                    t.at.y,
                    t.at.z,
                    r.aim.map(|aim| format!("{aim:?}")),
                    r.score,
                    parent
                ])?;
                if begins {
                    self.open.insert(a.id, (t, db.last_insert_rowid()));
                } else if parent.is_some() {
                    self.open.remove(&a.id);
                }
            }
        }
        if let Some(c) = w
            .why
            .as_ref()
            .and_then(|t| t.latest())
            .filter(|c| c.tick == now)
        {
            db.prepare_cached("INSERT INTO cycles VALUES(?,?,?,?,?)")?
                .execute(params![
                    now,
                    c.chosen,
                    json!(c.because).to_string(),
                    json!(c.put_off).to_string(),
                    format!("{:?}", c.mode)
                ])?;
            for (index, o) in c.options.iter().enumerate() {
                let cue = (o.recall.weight != 0.).then_some(o.recall);
                let details = json!({"base":o.base,"emotion":o.emotion,"gate":o.gate,"learned":o.learned,
                    "spirits":o.spirits,"temperament":o.temperament,"terms":o.terms,"duration":o.duration,"risk":o.risk});
                db.prepare_cached("INSERT INTO options VALUES(?,?,?,?,?,?,?,?,?,?,?)")?
                    .execute(params![
                        now,
                        index + 1,
                        o.what,
                        o.cycle,
                        o.chosen,
                        o.score,
                        o.rejected,
                        cue.map(|c| c.label),
                        cue.map(|c| c.tick),
                        o.recall.weight,
                        details.to_string()
                    ])?;
            }
        }
        for e in &w.last_events {
            let mut stored = false;
            for who in e
                .participants()
                .into_iter()
                .filter(|id| self.seen.contains(id))
            {
                if !stored {
                    db.prepare_cached("INSERT INTO events VALUES(?,?,?,?)")?
                        .execute(params![
                            e.id.0,
                            e.tick,
                            e.kind_name(),
                            serde_json::to_string(&e.kind)?
                        ])?;
                    stored = true;
                }
                db.prepare_cached("INSERT OR IGNORE INTO participants VALUES(?,?)")?
                    .execute(params![who.0, e.id.0])?;
            }
        }
        Ok(())
    }
}

fn record(mut w: World, focus: AgentId, ticks: u64, path: &std::path::Path) -> Result<String> {
    ensure!(w.policy.intentions, "this world has no intention records");
    ensure!(
        w.agents
            .iter()
            .any(|a| a.id == focus && a.species == Species::Person && a.alive),
        "select a living person"
    );
    ensure!(
        ticks > 0 && ticks <= (i64::MAX as u64).saturating_sub(w.tick()),
        "invalid duration"
    );
    File::create_new(path).context("use a fresh journal path")?;
    let mut db = Connection::open(path)?;
    db.execute_batch(SCHEMA)?;
    db.execute(
        "INSERT INTO run VALUES(?,?,?,?,?,?,NULL,'recording')",
        params![
            w.seed().to_string(),
            focus.0,
            w.tick(),
            w.tick(),
            json!(w.policy).to_string(),
            digest(&w)
        ],
    )?;
    w.trace_why(Some(focus));
    let mut observer = Observer::default();
    let end = w.tick() + ticks;
    while w.tick() < end {
        let tx = db.transaction()?;
        for _ in 0..(end - w.tick()).min(TICKS_PER_HOUR) {
            w.step();
            observer.observe(&w, &tx)?;
        }
        tx.execute("UPDATE run SET end_tick=?", [w.tick()])?;
        tx.commit()?;
    }
    let result = digest(&w);
    db.execute("UPDATE run SET final_digest=?,status='complete'", [&result])?;
    Ok(result)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    ensure!(
        args.len() == 4
            || (args.len() == 5
                && matches!(args[4].as_str(), "v3" | "v4")
                && !args[0].starts_with("save=")),
        "usage: autonomy_journal SEED|save=PATH TICKS PERSON_ID NEW.sqlite [v3|v4]"
    );
    let w = if let Some(path) = args[0].strip_prefix("save=") {
        hf_sim::save::read(std::path::Path::new(path))?.0
    } else {
        let mut w = World::generate(args[0].parse()?, GenParams::small());
        w.found_party(12);
        w.policy = if args.get(4).is_some_and(|s| s == "v4") {
            DecisionPolicy::v4()
        } else if args.len() == 5 {
            DecisionPolicy::v3()
        } else {
            DecisionPolicy::enhanced()
        };
        w
    };
    let ticks = args[1].parse()?;
    let focus = AgentId(args[2].parse()?);
    let result = record(w, focus, ticks, std::path::Path::new(&args[3]))?;
    println!("digest {result}");
    Ok(())
}

#[test]
fn tracing_preserves_the_world_and_separates_same_tick_retries() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("history.sqlite");
    let mut w = World::generate(7, GenParams::small());
    w.found_party(12);
    w.policy = DecisionPolicy::v3();
    let before = w.clone();
    let focus = AgentId(9);
    let recorded = record(w.clone(), focus, 12_000, &path)?;
    w.run(12_000);
    assert_eq!(digest(&w), recorded);
    assert!(record(before, focus, 1, &path).is_err());
    let db = Connection::open(&path)?;
    let health: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    assert_eq!(health, "ok");
    let found: String = db.query_row(
        "SELECT final_digest FROM run WHERE status='complete'",
        [],
        |r| r.get(0),
    )?;
    assert_eq!(found, recorded);
    let retry: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM attempts a JOIN attempts b
        ON a.person=b.person AND a.tick=b.tick AND a.id<b.id
        WHERE a.outcome='PlanningFailed' AND b.outcome='Completed')",
        [],
        |r| r.get(0),
    )?;
    assert!(retry);
    let mismatches:u64=db.query_row("SELECT count(*) FROM transitions r JOIN transitions s ON s.id=r.started
        WHERE s.person!=r.person OR s.tick>r.tick OR s.purpose!=r.purpose OR s.target_id IS NOT r.target_id",[],|r|r.get(0))?;
    assert_eq!(mismatches, 0);
    Ok(())
}
