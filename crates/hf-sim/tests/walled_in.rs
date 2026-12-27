//! A person walled in behind stone is not present, does not see, and is not reached (#1644,
//! #1647, #1648, #1652, #1663). Each case is the real step with an open control, then the
//! same person sealed in granite, then the wall opened again.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::justice::Domain;
use hf_sim::mind::activity::Activity;
use hf_sim::threat::{Band, BandState};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn meadow(seed: u64, people: usize) -> (World, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_DAY * 3 + TICKS_PER_HOUR * 12;
    w.rebuild_caches();
    let ids = w.found_party(people);
    w.meta.autoplan = false;
    for id in &ids {
        let i = idx(&w, *id);
        w.agents[i].activity = Activity::Idle;
    }
    w.ensure_nav();
    (w, ids)
}

/// Stand `id` at `at` (surface of the meadow).
fn stand(w: &mut World, id: AgentId, x: i32, y: i32) -> TilePos {
    let i = idx(w, id);
    let p = w.grid.surface(x, y);
    w.agents[i].pos = p;
    w.agents[i].from = p;
    w.agents[i].activity = Activity::Idle;
    p
}

/// Granite on every side of `at`, on its own level, blocking sight and the way.
fn wall(w: &mut World, at: TilePos, solid: bool) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                let p = at.offset(dx, dy, 0);
                if solid {
                    w.grid.set(p, Tile::solid(Material::GRANITE));
                } else {
                    w.grid.set(p, Tile::AIR);
                }
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

fn count(w: &World, f: impl Fn(&EventKind) -> bool) -> usize {
    w.events.pending.iter().filter(|e| f(&e.kind)).count()
}

#[test]
fn a_settler_walled_in_sights_no_hart() {
    // #1644: the sighting, its memory and its ten-day cooldown need eyes and a clear line.
    let run = |sealed: bool| {
        let (mut w, ids) = meadow(2985, 1);
        let p = stand(&mut w, ids[0], 20, 20);
        w.meta.tick -= w.meta.tick % TICKS_PER_HOUR;
        if sealed {
            wall(&mut w, p, true);
        }
        let hart = w.spawn_agent(Species::Hart, w.grid.surface(p.x + 10, p.y));
        let _ = hart;
        hf_sim::creatures::step(&mut w);
        let seen = count(&w, |k| matches!(k, EventKind::HartSighted { .. }));
        (seen, w.creatures.hart_seen.len())
    };
    assert_eq!(run(false), (1, 1), "an open settler sights it");
    assert_eq!(
        run(true),
        (0, 0),
        "one walled in sights nothing and spends no cooldown"
    );
}

#[test]
fn a_follower_sealed_away_does_not_count_at_the_observance() {
    // #1648: gathered means able to get there.
    let run = |sealed: bool| {
        let (mut w, ids) = meadow(2977, 3);
        let cid = w.communities[0].id;
        let lead = stand(&mut w, ids[0], 25, 25);
        let far = stand(&mut w, ids[1], 30, 25);
        stand(&mut w, ids[2], 60, 60);
        if sealed {
            wall(&mut w, far, true);
        }
        w.faith.factions.push(hf_sim::heresy::Faction {
            community: cid,
            leader: ids[0],
            keeper: ids[2],
            members: vec![ids[0], ids[1]],
            formed: 0,
            kept: 0,
        });
        let _ = (lead, Domain::Spirit);
        hf_sim::heresy::keep_apart(&mut w, cid);
        w.faith.factions[0].kept
    };
    assert_eq!(run(false), 1, "an open follower gathers");
    assert_eq!(run(true), 0, "one sealed in granite did not come");
}

#[test]
fn vermin_do_not_bite_a_sealed_sleeper() {
    // #1652: a sleeper with no way from the outbreak is not a candidate, and does not take the
    // bite an open sleeper would.
    let run = |seal_near: bool| {
        let (mut w, ids) = meadow(3411, 2);
        let near = stand(&mut w, ids[0], 20, 20);
        let open = stand(&mut w, ids[1], 20, 26);
        for id in &ids {
            let i = idx(&w, *id);
            w.agents[i].activity = Activity::Sleeping {
                bed: None,
                until: u64::MAX,
            };
        }
        if seal_near {
            wall(&mut w, near, true);
        }
        let site = w.grid.surface(20, 22);
        w.vermin.push(hf_sim::cascade::Vermin {
            at: site,
            since: 0,
            row: hf_sim::ids::EventId(1),
            cause: hf_sim::ids::EventId(1),
        });
        let _ = open;
        // Try every night until the seeded roll passes.
        let mut bitten = [false; 2];
        for night in 0..40u64 {
            w.meta.tick = (4 + night) * TICKS_PER_DAY + 21 * TICKS_PER_HOUR + 53;
            let before: Vec<f32> = ids
                .iter()
                .map(|id| w.agents[idx(&w, *id)].body.blood)
                .collect();
            hf_sim::cascade::step(&mut w);
            for (k, id) in ids.iter().enumerate() {
                if w.agents[idx(&w, *id)].body.blood < before[k] - 0.001 {
                    bitten[k] = true;
                }
            }
        }
        bitten
    };
    let open = run(false);
    assert!(
        open[0] && !open[1],
        "the nearer open sleeper is the one bitten: {open:?}"
    );
    let sealed = run(true);
    assert!(!sealed[0], "the sealed sleeper is not bitten: {sealed:?}");
    assert!(
        sealed[1],
        "the open sleeper takes the bite instead: {sealed:?}"
    );
}

#[test]
fn an_envoy_welcomes_no_one_at_an_empty_camp() {
    // #1663: the welcome and the contact credit need someone there to hear it.
    let run = |near: bool| {
        let (mut w, ids) = meadow(5923, 3);
        let camp = w.grid.surface(20, 20);
        stand(&mut w, ids[0], 20, 22);
        let (m1, m2) = (ids[1], ids[2]);
        let (x, y) = if near { (22, 20) } else { (58, 58) };
        stand(&mut w, m1, x, y);
        stand(&mut w, m2, x, y + 1);
        let tick = w.meta.tick;
        w.bands.push(Band {
            id: 1,
            site: w.overworld.sites[0].id,
            site_name: "Tollmoor".into(),
            members: vec![m1, m2],
            size: 2,
            camp,
            state: BandState::Camped(tick),
            formed: tick,
            want: 12,
            taken: 0,
            lost: 0,
            sighted: true,
            welcomed: false,
            pursuits: Vec::new(),
            raiders: Vec::new(),
            rations: Vec::new(),
            envoys: vec![ids[0]],
            eaten: 0,
            night: 0,
            night_taken: 0,
            remembered: false,
            seen: Vec::new(),
            heard: Vec::new(),
            host: false,
            captives: Vec::new(),
        });
        // The band step runs on its own stride.
        w.meta.tick = (tick / 60 + 1) * 60 + 13;
        while w.meta.tick % hf_sim::threat::BAND_STEP != 13 {
            w.meta.tick += 1;
        }
        hf_sim::threat::step(&mut w);
        let i = idx(&w, ids[0]);
        (
            w.bands[0].welcomed,
            w.agents[idx(&w, m1)].opinion_of(ids[0]) > 0.0,
            i,
        )
    };
    let (welcomed, known, _) = run(true);
    assert!(welcomed && known, "members at the camp hear the welcome");
    let (welcomed, known, _) = run(false);
    assert!(!welcomed && !known, "an empty camp hears nothing");
}

#[test]
fn a_band_remembers_its_graves_only_on_an_actual_visit() {
    // #1647: a sleeping or walled-in member nearby is not a visit, and a site with no graves
    // gives no graves to stop at. A real return afterwards still records.
    use hf_sim::deep::{Grave, OldSite};
    let stage = |graves: bool, asleep: bool, sealed: bool| {
        let (mut w, ids) = meadow(2851, 1);
        let c = w.grid.surface(40, 40);
        w.history.sites.push(OldSite {
            id: 77,
            name: "Hollowmere".into(),
            centre: c,
            founded: 100,
            ended: Some((10, "the last of them went to Tollmoor".into())),
            people: 0,
            peak: 6,
            houses: Vec::new(),
            burned: false,
            well: None,
        });
        if graves {
            w.history.graves.push(Grave { pos: c, figure: 0 });
        }
        let at = stand(&mut w, ids[0], 40, 45);
        let i = idx(&w, ids[0]);
        if asleep {
            w.agents[i].activity = Activity::Sleeping {
                bed: None,
                until: u64::MAX,
            };
        }
        if sealed {
            wall(&mut w, at, true);
        }
        let tick = w.meta.tick - w.meta.tick % TICKS_PER_HOUR;
        w.meta.tick = tick;
        w.bands.push(Band {
            id: 1,
            site: w.overworld.sites[0].id,
            site_name: "Tollmoor".into(),
            members: vec![ids[0]],
            size: 1,
            camp: c,
            state: BandState::Camped(tick),
            formed: tick,
            want: 6,
            taken: 0,
            lost: 0,
            sighted: true,
            welcomed: false,
            pursuits: Vec::new(),
            raiders: Vec::new(),
            rations: Vec::new(),
            envoys: Vec::new(),
            eaten: 0,
            night: 0,
            night_taken: 0,
            remembered: false,
            seen: Vec::new(),
            heard: Vec::new(),
            host: false,
            captives: Vec::new(),
        });
        (w, ids[0], at)
    };
    let (mut w, _, _) = stage(true, false, false);
    hf_sim::lore::step(&mut w);
    assert!(
        w.bands[0].remembered,
        "an awake member in reach visits the graves"
    );
    for (graves, asleep, sealed) in [
        (true, true, false),
        (true, false, true),
        (false, false, false),
    ] {
        let (mut w, _, _) = stage(graves, asleep, sealed);
        hf_sim::lore::step(&mut w);
        assert!(
            !w.bands[0].remembered,
            "graves {graves} asleep {asleep} sealed {sealed}: not a visit"
        );
        assert_eq!(
            count(&w, |k| matches!(k, EventKind::BandRemembered { .. })),
            0
        );
    }
    // The wall opened and the sleeper woken: the one-shot was not spent, so the visit records.
    let (mut w, id, at) = stage(true, false, true);
    hf_sim::lore::step(&mut w);
    assert!(!w.bands[0].remembered);
    wall(&mut w, at, false);
    let _ = id;
    hf_sim::lore::step(&mut w);
    assert!(
        w.bands[0].remembered,
        "a genuine return afterwards still records"
    );
}
