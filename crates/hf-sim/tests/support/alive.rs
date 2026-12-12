//! One starting point for the alive tests (OST-162): a party in a flattened small world and a
//! helper that steps it an hour at a time into an `AliveTally`, so scenes in different test
//! files give numbers that compare.
//!
//! Included with `#[path = "support/alive.rs"] mod alive;` by each test that needs it.
#![allow(dead_code)]

use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::Dispositions;
use hf_sim::structures::StructureKind;
use hf_sim::systems::weather::{Sky, Weather};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::view::alive::AliveTally;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// `n` people founded as one community near (30, 30), standing in a row, idle, with autoplan off,
/// from `seed`'s small world. Returns the world and their indices in `w.agents`.
pub fn party(n: usize, seed: u64) -> (World, Vec<usize>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    // `found_party` founds the community and joins everyone to it, so `observe_hour` samples them.
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for (k, &i) in idx.iter().enumerate() {
        w.agents[i].pos = w.grid.surface(30 + k as i32, 30);
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    (w, idx)
}

/// The "partner dies" scene (OST-499): `party(6, seed)` with the first two people made partners
/// both ways, each thinking +0.9 of the other, and the second killed ("bled out") before any tick
/// has run. Autoplan is then on, so the colony gets on with its life. Returns the world, the
/// survivor's index in `w.agents`, the dead partner's, and the tally to feed to `run_hours`.
///
/// The tally has already taken its first look: the death's event is still pending (the first step
/// carries it into `last_events`), and the grief keys read their baseline from a look made before
/// the tally sees it. That look is at hour 0, before any mood has been worked out.
pub fn bereaved(seed: u64) -> (World, usize, usize, AliveTally) {
    let (mut w, idx) = party(6, seed);
    let (survivor, dead) = (idx[0], idx[1]);
    let (survivor_id, dead_id) = (w.agents[survivor].id, w.agents[dead].id);
    let tick = w.meta.tick;
    w.agents[survivor].partner = Some(dead_id);
    w.agents[dead].partner = Some(survivor_id);
    w.agents[survivor].relate(dead_id, 0.9, 0.5, tick);
    w.agents[dead].relate(survivor_id, 0.9, 0.5, tick);
    // The flattened site lacks a nearby water source. Give this 20-day observation
    // the same well as the temperament scene. Everyone still chooses their activities
    // and can leave, die or be exiled.
    let well = w.grid.surface(30, 27);
    w.place_structure(StructureKind::Well, well, Material::GRANITE, true);
    hf_sim::systems::life::die(&mut w, dead_id, "bled out".into());
    w.meta.autoplan = true;
    let mut tally = AliveTally::default();
    tally.observe_hour(&w);
    (w, survivor, dead, tally)
}

/// Two core profiles as far apart as the "two temperaments" scene sets them (OST-500): the first
/// has 0.1 in every disposition and the second 0.9, except that caution and independence are the
/// other way round.
pub fn opposite() -> (Dispositions, Dispositions) {
    let profile = |most: f32, guarded: f32| Dispositions {
        sociability: most,
        industry: most,
        curiosity: most,
        caution: guarded,
        warmth: most,
        cheerfulness: most,
        order: most,
        independence: guarded,
    };
    (profile(0.1, 0.9), profile(0.9, 0.1))
}

/// The "two temperaments in the same rain" scene (OST-500): `party(2, seed)` (side by side,
/// autoplan off) with their core dispositions set to `a` and `b`, six meals dropped behind each
/// (two days at three a day, on top of the founding provisions), one well and a steady rain held.
/// Returns the world and the two indices in `w.agents`, `a`'s first.
///
/// The well is there because the flattened ground has no water close by, and thirst would
/// otherwise drive both days (FIXLOG 2026-12-07, OST-500).
///
/// Only `dispositions` is set. Each keeps their own genome's trait list, skills, age and needs.
///
/// The rain is held with `force_weather`, because the weather system writes `w.weather` afresh on
/// every step. That also holds the temperature, at 12 C day and night.
pub fn two_temperaments(seed: u64, a: Dispositions, b: Dispositions) -> (World, usize, usize) {
    let (mut w, idx) = party(2, seed);
    let (first, second) = (idx[0], idx[1]);
    w.agents[first].dispositions = Some(a);
    w.agents[second].dispositions = Some(b);
    for x in [30, 31] {
        let behind = w.grid.surface(x, 29);
        w.drop_item(ItemKind::Meal, 6, behind);
    }
    let well = w.grid.surface(30, 27);
    w.place_structure(StructureKind::Well, well, Material::GRANITE, true);
    let rain = Weather {
        temperature_c: 12.0,
        sky: Sky::Rain,
        growth_factor: 0.8,
        daylight: 0.7,
        drizzle: false,
    };
    w.force_weather = Some(rain);
    w.weather = rain;
    (w, first, second)
}

/// How far apart two people's days are in `t`: half the L1 distance between their shares of
/// sampled hours in each activity, in points (0 to 100). Panics if either was never sampled.
pub fn days_apart(t: &AliveTally, a: AgentId, b: AgentId) -> f64 {
    let hours = t.person_hours();
    let shares = |who: AgentId| {
        let (_, h) = hours.iter().find(|(id, _)| *id == who).unwrap();
        let n = f64::from(h.iter().sum::<u32>());
        h.map(|c| f64::from(c) / n)
    };
    let l1: f64 = shares(a)
        .iter()
        .zip(shares(b))
        .map(|(x, y)| (x - y).abs())
        .sum();
    l1 / 2.0 * 100.0
}

/// Step `w` for `hours` game-hours, feeding `t` the events of every step and a sample of the
/// people at the end of every hour.
pub fn run_hours(w: &mut World, hours: u64, t: &mut AliveTally) {
    for _ in 0..hours {
        for _ in 0..TICKS_PER_HOUR {
            w.step();
            t.observe_events(w, &w.last_events);
        }
        t.observe_hour(w);
    }
}

/// The `thin_ice` scene (OST-348), shared by the tests of the ice items: `party`'s flat meadow
/// (ground z1, people at z2) with a pond, x 40..=44, y 28..=32, in a hard frost (-10 °C, so
/// `fish::caught` fishes it as ice). `fisher` stands on the west bank at (39, 30) beside `water`,
/// (40, 30). `witness` stands six tiles west of the water with nothing between. `hidden` stands
/// six tiles south of it, behind a granite wall along y 34 (x 36..=46): as close, but out of
/// sight. Nothing is stepped: a test moves the clock itself and fishes with `fish_morning` and
/// `drown`.
pub struct ThinIce {
    pub w: World,
    pub fisher: usize,
    pub witness: usize,
    pub hidden: usize,
    pub water: TilePos,
}

pub fn thin_ice(seed: u64) -> ThinIce {
    use hf_sim::world::{Material, Shape, Tile, TileFlags};
    let (mut w, p) = party(3, seed);
    let water_tile = Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER),
    };
    for y in 28..=32 {
        for x in 40..=44 {
            w.grid.set(TilePos::new(x, y, 2), water_tile);
        }
    }
    for x in 36..=46 {
        w.grid
            .set(TilePos::new(x, 34, 2), Tile::solid(Material::GRANITE));
    }
    w.rebuild_caches();
    w.weather.temperature_c = -10.0;
    let water = TilePos::new(40, 30, 2);
    let (fisher, witness, hidden) = (p[0], p[1], p[2]);
    w.agents[fisher].pos = TilePos::new(39, 30, 2);
    w.agents[witness].pos = TilePos::new(34, 30, 2);
    w.agents[hidden].pos = TilePos::new(40, 36, 2);
    assert!(w.temp_at(water) < -2.0, "the pond is ice");
    ThinIce {
        w,
        fisher,
        witness,
        hidden,
        water,
    }
}

/// Eight in the morning of game day `day`, plus `extra` ticks.
pub fn morning(day: u64, extra: u64) -> u64 {
    day * hf_sim::time::TICKS_PER_DAY + 8 * TICKS_PER_HOUR + extra
}

/// `i` fishes `water` at `tick` (`fish::caught`, the game's own morning at the water), and the
/// tick's events are fed to `t`. Returns the fish caught through the ice this morning, or `None`
/// when it was not on the ice.
pub fn fish_morning(
    w: &mut World,
    t: &mut AliveTally,
    i: usize,
    water: TilePos,
    tick: u64,
) -> Option<u32> {
    w.meta.tick = tick;
    hf_sim::fish::caught(w, i, water);
    hf_sim::systems::flush::step(w);
    t.observe_events(w, &w.last_events);
    assert!(w.agents[i].alive, "the scene's fisher at {tick} lived");
    w.last_events.iter().find_map(|e| match e.kind {
        hf_sim::events::EventKind::Fished {
            count, ice: true, ..
        } => Some(count),
        _ => None,
    })
}

/// `i` goes through the ice at `water` by `fish::caught`'s own roll: at the first tick from
/// `from` whose roll drowns them (found on a copy of the world, so no earlier morning is fished),
/// with that tick's events fed to `t`. Returns the tick.
pub fn drown(w: &mut World, t: &mut AliveTally, i: usize, water: TilePos, from: u64) -> u64 {
    let tick = (from..from + 20_000)
        .find(|&tick| {
            let mut copy = w.clone();
            copy.meta.tick = tick;
            hf_sim::fish::caught(&mut copy, i, water);
            !copy.agents[i].alive
        })
        .expect("the ice gives way within 20,000 tries at 1%");
    w.meta.tick = tick;
    hf_sim::fish::caught(w, i, water);
    hf_sim::systems::flush::step(w);
    assert!(w.last_events.iter().any(|e| matches!(
        &e.kind,
        hf_sim::events::EventKind::Died { cause, .. } if cause == "drowned through the ice"
    )));
    t.observe_events(w, &w.last_events);
    tick
}
