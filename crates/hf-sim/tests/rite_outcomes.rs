//! #338: a rite for the dead is fitting, plain or marred, and a marred one leaves them unrested.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn rites_go_well_and_badly_and_a_marred_one_leaves_the_dead_unrested() {
    let (mut fit, mut mar) = (0, 0);
    for seed in 0..60u64 {
        let mut w = World::generate(3380 + seed, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.founding_site = TilePos::new(30, 30, 2);
        w.meta.tick = TICKS_PER_HOUR * 10;
        w.rebuild_caches();
        let ids = w.found_party(5);
        w.meta.autoplan = false;
        let cid = w.communities[0].id;
        // Rain on half of them.
        if seed % 2 == 0 {
            let mut wx = hf_sim::systems::weather::current(&w);
            wx.sky = hf_sim::systems::weather::Sky::Rain;
            w.weather = wx;
        }
        hf_sim::systems::life::die(&mut w, ids[0], "a test".into());
        w.events.pending.clear();
        assert!(hf_sim::systems::rites::lay_to_rest(
            &mut w, ids[0], cid, None, false
        ));
        for e in &w.events.pending {
            if let EventKind::RiteOutcome { outcome, agent, .. } = &e.kind {
                let d = w.agents.iter().find(|a| a.id == *agent).unwrap();
                let unrested = d
                    .conditions
                    .iter()
                    .any(|c| c.kind == hf_sim::conditions::ConditionKind::Unrested);
                if outcome == "marred" {
                    mar += 1;
                    assert!(unrested, "a marred rite: the dead do not rest");
                } else {
                    fit += 1;
                    assert!(!unrested);
                    assert!(w.agents.iter().any(|a| a.alive
                        && a.thoughts
                            .list
                            .iter()
                            .any(|t| t.kind == hf_sim::mind::ThoughtKind::FittingRite)));
                }
            }
        }
    }
    assert!(fit > 0 && mar > 0, "fitting {fit}, marred {mar}");
}

// Keep the same death, time and roll across all arms. The selected roll is above the
// weather-free risk and below the steady-rain risk; it demonstrates a gate, not a rate.
fn rite_in_weather(
    rite: hf_sim::realm::culture::Rite,
    sky: hf_sim::systems::weather::Sky,
    drizzle: bool,
    roofed: bool,
) -> (bool, bool, String) {
    use hf_sim::rng::{purpose, stream};
    use hf_sim::world::{Material, Shape, Tile, TileFlags};
    use rand::Rng;

    let seed = 4207;
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let at = TilePos::new(30, 30, 2);
    w.meta.founding_site = at;
    w.meta.tick = 10 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let cid = w.communities[0].id;
    for (n, id) in ids.iter().enumerate() {
        let a = w.agents.iter_mut().find(|a| a.id == *id).unwrap();
        a.pos = at.offset(n as i32, 0, 0);
        a.rite = rite;
        a.activity = hf_sim::mind::activity::Activity::Idle;
    }
    let tick = (10 * TICKS_PER_HOUR..11 * TICKS_PER_HOUR)
        .find(|&tick| {
            let roll: f32 = stream(
                seed,
                &[purpose::AGENT_SOCIAL, 0x2173, ids[0].0 as u64, tick],
            )
            .gen();
            (0.09..0.11).contains(&roll)
        })
        .expect("a fixed roll between the dry and steady-rain risks");
    w.meta.tick = tick;
    if roofed {
        w.grid.set(
            at.offset(0, 0, 1),
            Tile {
                material: Material::GRANITE,
                shape: Shape::Wall,
                flags: TileFlags::NONE,
            },
        );
    }
    w.weather.sky = sky;
    w.weather.drizzle = drizzle;
    hf_sim::systems::life::die(&mut w, ids[0], "a test".into());
    w.events.pending.clear();
    assert!(hf_sim::systems::rites::lay_to_rest(
        &mut w,
        ids[0],
        cid,
        Some(ids[1]),
        false,
    ));
    let (marred, how) = w
        .events
        .pending
        .iter()
        .find_map(|e| match &e.kind {
            EventKind::RiteOutcome { outcome, how, .. } => Some((outcome == "marred", how.clone())),
            _ => None,
        })
        .expect("rite recorded an outcome");
    let unrested = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .conditions
        .iter()
        .any(|c| c.kind == hf_sim::conditions::ConditionKind::Unrested);
    (marred, unrested, how)
}

#[test]
fn exposed_pyre_treats_storm_as_rain_but_respects_cover() {
    use hf_sim::realm::culture::Rite::Burn;
    use hf_sim::systems::weather::Sky::{Clear, Fog, Rain, Storm};
    for sky in [Rain, Storm] {
        let (marred, unrested, how) = rite_in_weather(Burn, sky, false, false);
        assert!(marred && unrested, "an exposed pyre in {sky:?} was spared");
        assert!(how.contains("fire"), "expected a pyre cause, got {how}");
    }
    for (sky, drizzle, roofed) in [
        (Clear, false, false),
        (Fog, false, false),
        (Rain, true, false),
        (Storm, false, true),
    ] {
        let (marred, unrested, how) = rite_in_weather(Burn, sky, drizzle, roofed);
        assert!(!marred && !unrested, "unexpected pyre penalty: {how}");
    }
}

#[test]
fn burial_and_hall_rites_do_not_get_a_sheltered_or_imaginary_pyre_penalty() {
    use hf_sim::realm::culture::Rite::{Bury, Hall};
    use hf_sim::systems::weather::Sky::{Clear, Rain, Snow};
    for (rite, sky, drizzle, roofed) in [
        (Bury, Clear, false, false),
        (Bury, Snow, false, true),
        (Bury, Rain, false, true),
        (Hall, Rain, true, false),
        (Hall, Rain, false, true),
    ] {
        let (marred, unrested, how) = rite_in_weather(rite, sky, drizzle, roofed);
        assert!(!marred && !unrested, "unexpected sheltered penalty: {how}");
    }
    let (marred, unrested, how) = rite_in_weather(Bury, Rain, false, false);
    assert!(marred && unrested, "rain can mar an exposed burial");
    assert!(!how.contains("fire"), "a burial has no pyre: {how}");
}
