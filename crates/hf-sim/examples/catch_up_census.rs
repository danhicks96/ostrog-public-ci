//! OST-013 (extending #721 / OST-862): headless Catch Up census.
//!
//! For each 8-game-hour window of an opening world across seeds and deities (`Engine`), builds
//! the exact player-facing folded `CatchUpCard` at its Godot caller's 12-detail limit
//! (`summary::CATCH_UP_DETAIL_LIMIT`), compares it against an independent chronicle query of
//! viewer-visible qualifying events (`died`, `born`, `paired`, `arrived`, `left` — excluding
//! caravan departures), and reports displayed and pre-cap notable-detail crowding (> 3 lines
//! of one kind) separately.
//!
//! Usage:
//!   catch_up_census [--seed N | --seeds FIRST..=LAST] [--engine steady|relentless|whimsical|aun|hask|mirre|all]
//!                   [--days N] [--window-hours N] [--json-out PATH]
//!   catch_up_census FIRST_SEED LAST_SEED DAYS   (legacy positional form; runs Steady)
//!
//! Defaults: seeds 1..=8, all three deities, 120 game-days, 8-hour windows.
//! Exits 0 on complete runs with zero missing/unnamed qualifying events, and exits 2 when any
//! qualifying event is missing or unnamed. Both crowding counts are reported independently.
//!
//! Note: set an absolute `TMPDIR` per parallel invocation so `Chronicle::working()` never shares
//! or sweeps temp directories across parallel shards.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Instant;

use anyhow::{bail, Context, Result};
use hf_sim::engine::Engine;
use hf_sim::ids::AgentId;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::view::catch_up_census::{self, KindViolation, MissingEvent, MAX_DETAILS_PER_KIND};
use hf_sim::view::summary::CATCH_UP_DETAIL_LIMIT;
use hf_sim::Session;
use serde::Serialize;

#[derive(Debug)]
struct Config {
    first_seed: u64,
    last_seed: u64,
    engines: Vec<Engine>,
    days: u64,
    window_hours: u64,
    json_out: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
struct RunReport {
    seed: u64,
    engine: String,
    deity: String,
    days: u64,
    window_hours: u64,
    expected_windows: u64,
    windows_checked: u64,
    detail_limit: usize,
    max_lines_per_kind: usize,
    qualifying_events: usize,
    missing_events: Vec<MissingEvent>,
    displayed_crowded_windows: usize,
    pre_cap_crowded_windows: usize,
    displayed_kind_violations: Vec<KindViolation>,
    pre_cap_kind_violations: Vec<KindViolation>,
    elapsed_ms: u128,
}

fn parse_seed_range(s: &str) -> Result<(u64, u64)> {
    if let Some((a, b)) = s.split_once("..=").or_else(|| s.split_once('-')) {
        let first: u64 = a.parse().with_context(|| format!("bad start seed {a:?}"))?;
        let last: u64 = b.parse().with_context(|| format!("bad end seed {b:?}"))?;
        if first > last {
            bail!("seed range {first}..={last} is empty");
        }
        Ok((first, last))
    } else {
        let one: u64 = s.parse().with_context(|| format!("bad seed {s:?}"))?;
        Ok((one, one))
    }
}

fn parse_engines(s: &str) -> Result<Vec<Engine>> {
    if s.eq_ignore_ascii_case("all") {
        return Ok(Engine::ALL.to_vec());
    }
    let e: Engine = s.parse().map_err(|msg: String| anyhow::anyhow!(msg))?;
    Ok(vec![e])
}

fn parse_args() -> Result<Config> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 3 && args.iter().all(|a| a.parse::<u64>().is_ok()) {
        let first_seed: u64 = args[0].parse()?;
        let last_seed: u64 = args[1].parse()?;
        let days: u64 = args[2].parse()?;
        return Ok(Config {
            first_seed,
            last_seed,
            engines: vec![Engine::Steady],
            days,
            window_hours: 8,
            json_out: None,
        });
    }

    let mut cfg = Config {
        first_seed: 1,
        last_seed: 8,
        engines: Engine::ALL.to_vec(),
        days: 120,
        window_hours: 8,
        json_out: None,
    };
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let next = |idx: usize| -> Result<&str> {
            args.get(idx)
                .map(String::as_str)
                .with_context(|| format!("{flag} requires a value"))
        };
        match flag {
            "--seed" => {
                let n: u64 = next(i + 1)?.parse()?;
                cfg.first_seed = n;
                cfg.last_seed = n;
                i += 2;
            }
            "--seeds" => {
                let (a, b) = parse_seed_range(next(i + 1)?)?;
                cfg.first_seed = a;
                cfg.last_seed = b;
                i += 2;
            }
            "--engine" | "--deity" => {
                cfg.engines = parse_engines(next(i + 1)?)?;
                i += 2;
            }
            "--days" => {
                cfg.days = next(i + 1)?.parse()?;
                i += 2;
            }
            "--window-hours" => {
                cfg.window_hours = next(i + 1)?.parse()?;
                if cfg.window_hours == 0 {
                    bail!("--window-hours must be >= 1");
                }
                i += 2;
            }
            "--json-out" => {
                cfg.json_out = Some(PathBuf::from(next(i + 1)?));
                i += 2;
            }
            other => bail!("unknown argument {other:?}"),
        }
    }
    Ok(cfg)
}

fn run_one(seed: u64, engine: Engine, days: u64, window_hours: u64) -> Result<RunReport> {
    let t0 = Instant::now();
    let window_ticks = window_hours * TICKS_PER_HOUR;
    let total_ticks = days * TICKS_PER_DAY;
    let expected_windows = total_ticks / window_ticks;

    let mut setup = hf_sim::setup::WorldSetup::new(seed);
    setup.engine = engine;
    let world = hf_sim::world_state::World::from_setup(&setup);
    let deity_name = hf_sim::deity::of(world.meta.engine).name.to_string();
    let engine_name = world.meta.engine.name().to_string();
    let mut s = Session::new(world, hf_sim::chronicle::Chronicle::working()?);
    s.write_pending()?;

    let mut known_names: BTreeMap<AgentId, String> = BTreeMap::new();
    catch_up_census::record_roster_names(&s.world, &mut known_names);

    let mut windows_checked = 0u64;
    let mut qualifying_events = 0usize;
    let mut missing_events = Vec::new();
    let mut displayed_kind_violations = Vec::new();
    let mut pre_cap_kind_violations = Vec::new();

    // Windows start where play starts; the realm's backstory rows come before it.
    let mut from = s.world.meta.tick;
    for _ in 0..total_ticks {
        s.step()?;
        // Capture any newcomer/newborn names even if they later leave live and away rosters.
        if s.world.meta.tick.is_multiple_of(TICKS_PER_HOUR) {
            catch_up_census::record_roster_names(&s.world, &mut known_names);
        }
        let now = s.world.meta.tick;
        if now < from + window_ticks {
            continue;
        }
        s.write_pending()?;
        catch_up_census::record_roster_names(&s.world, &mut known_names);
        windows_checked += 1;

        let audit = catch_up_census::audit_window(
            &s.world,
            &s.chronicle,
            from as i64,
            now as i64,
            CATCH_UP_DETAIL_LIMIT,
            &known_names,
        )?;
        qualifying_events += audit.qualifying_events;
        missing_events.extend(audit.missing_events);
        displayed_kind_violations.extend(audit.displayed_kind_violations);
        pre_cap_kind_violations.extend(audit.pre_cap_kind_violations);
        from = now;
    }

    let displayed_crowded_windows = displayed_kind_violations
        .iter()
        .map(|v| (v.window_from, v.window_to))
        .collect::<BTreeSet<_>>()
        .len();
    let pre_cap_crowded_windows = pre_cap_kind_violations
        .iter()
        .map(|v| (v.window_from, v.window_to))
        .collect::<BTreeSet<_>>()
        .len();

    Ok(RunReport {
        seed,
        engine: engine_name,
        deity: deity_name,
        days,
        window_hours,
        expected_windows,
        windows_checked,
        detail_limit: CATCH_UP_DETAIL_LIMIT,
        max_lines_per_kind: MAX_DETAILS_PER_KIND,
        qualifying_events,
        missing_events,
        displayed_crowded_windows,
        pre_cap_crowded_windows,
        displayed_kind_violations,
        pre_cap_kind_violations,
        elapsed_ms: t0.elapsed().as_millis(),
    })
}

fn main() -> Result<()> {
    let cfg = parse_args()?;
    let mut reports = Vec::new();
    let mut total_missing = 0usize;

    for &engine in &cfg.engines {
        for seed in cfg.first_seed..=cfg.last_seed {
            let r = run_one(seed, engine, cfg.days, cfg.window_hours)?;
            println!(
                "seed {} deity {} ({}): {} days, {}/{} windows, {} qualifying rows, {} missing/unnamed, {} displayed crowded windows, {} pre-cap crowded windows ({} ms)",
                r.seed,
                r.deity,
                r.engine,
                r.days,
                r.windows_checked,
                r.expected_windows,
                r.qualifying_events,
                r.missing_events.len(),
                r.displayed_crowded_windows,
                r.pre_cap_crowded_windows,
                r.elapsed_ms,
            );
            for m in &r.missing_events {
                println!(
                    "  MISSING seed {} {} window ({}, {}]: row {} tick {} kind {} reason {} missing_names={:?}",
                    r.seed, r.engine, m.window_from, m.window_to, m.history_id, m.tick, m.kind, m.reason, m.missing_names
                );
            }
            for v in &r.displayed_kind_violations {
                println!(
                    "  DISPLAYED_CROWDED seed {} {} window ({}, {}]: kind {} lines={}",
                    r.seed, r.engine, v.window_from, v.window_to, v.kind, v.count
                );
            }
            for v in &r.pre_cap_kind_violations {
                println!(
                    "  PRE_CAP_CROWDED seed {} {} window ({}, {}]: kind {} lines={}",
                    r.seed, r.engine, v.window_from, v.window_to, v.kind, v.count
                );
            }
            total_missing += r.missing_events.len();
            reports.push(r);
        }
    }

    if let Some(path) = &cfg.json_out {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let body = if reports.len() == 1 {
            serde_json::to_string_pretty(&reports[0])?
        } else {
            serde_json::to_string_pretty(&reports)?
        };
        std::fs::write(path, format!("{body}\n"))?;
    }

    if total_missing > 0 {
        std::process::exit(2);
    }
    Ok(())
}
