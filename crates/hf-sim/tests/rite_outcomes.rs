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

// #1725: who is sent to lay the dead to rest.

use hf_sim::ids::AgentId;
use hf_sim::time::TICKS_PER_YEAR;

/// Four of a camp on flat ground, all keeping one rite and all awake: `dead` lies at (30, 30)
/// and has just died, the rest are `(partner, stranger, child)`. `partnered` says whether the
/// dead had a partner (the first of them) when they died; `child_years` is the child's age.
/// Returns the world with the rite due and `(dead, partner, stranger, child)` as indices.
fn camp(seed: u64, partnered: bool, child_years: u64) -> (World, [usize; 4]) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_YEAR * 40 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    let at = |w: &World, id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let ix = [
        at(&w, ids[0]),
        at(&w, ids[1]),
        at(&w, ids[2]),
        at(&w, ids[3]),
    ];
    let rite = w.agents[ix[0]].rite;
    let tick = w.meta.tick;
    for &i in &ix {
        w.agents[i].rite = rite;
        w.agents[i].born = tick as i64 - 25 * TICKS_PER_YEAR as i64;
        w.agents[i].path.clear();
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
        w.agents[i].children.clear();
        w.agents[i].partner = None;
    }
    w.agents[ix[3]].born = tick as i64 - child_years as i64 * TICKS_PER_YEAR as i64;
    if partnered {
        let (d, p) = (w.agents[ix[0]].id, w.agents[ix[1]].id);
        w.agents[ix[0]].partner = Some(p);
        w.agents[ix[1]].partner = Some(d);
    }
    w.ensure_nav();
    (w, ix)
}

/// Put the person at `i` at the surface of (x, y).
fn stand(w: &mut World, i: usize, x: i32, y: i32) {
    let p = w.grid.surface(x, y);
    w.agents[i].pos = p;
    w.agents[i].from = p;
}

/// The dead dies; an hour later the rite step names who is to give it: the one it has sent
/// walking to the body, or if they stood beside it already, the one who gave the rite.
fn doer_after_death(w: &mut World, dead: usize) -> Option<AgentId> {
    let id = w.agents[dead].id;
    hf_sim::systems::life::die(w, id, "a test".into());
    w.events.pending.clear();
    w.meta.tick += TICKS_PER_HOUR + 1;
    hf_sim::systems::rites::step(w);
    let laid = w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::LaidToRest { by, .. } => Some(*by),
        _ => None,
    });
    laid.or_else(|| {
        w.rites_due
            .iter()
            .find(|r| r.dead == id)
            .and_then(|r| r.doer)
    })
}

#[test]
fn a_small_child_is_not_sent_to_bury_when_an_adult_can_come() {
    let (mut w, [dead, partner, stranger, child]) = camp(1725, true, 2);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    let doer = doer_after_death(&mut w, dead);
    assert_ne!(
        doer,
        Some(w.agents[child].id),
        "a two-year-old is nobody's gravedigger"
    );
    assert_eq!(
        doer,
        Some(w.agents[partner].id),
        "the widowed partner is kin still, eight tiles off"
    );
}

#[test]
fn the_partner_the_death_parted_is_kin_for_the_rite() {
    // No child: the partner, eight tiles off, is chosen over the stranger three tiles off.
    let (mut w, [dead, partner, stranger, child]) = camp(1726, true, 25);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    stand(&mut w, child, 24, 30);
    w.agents[child].activity = hf_sim::mind::Activity::Idle;
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(w.agents[partner].id));
    // Without that pairing the same camp sends the nearest: the stranger.
    let (mut w, [dead, partner, stranger, child]) = camp(1726, false, 25);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    stand(&mut w, child, 24, 30);
    w.agents[child].children.clear();
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(
        doer,
        Some(w.agents[stranger].id),
        "the nearest of the unrelated"
    );
}

#[test]
fn a_small_child_of_the_dead_does_not_take_the_rite_from_an_adult() {
    let (mut w, [dead, partner, stranger, child]) = camp(1727, false, 3);
    let (d, c) = (w.agents[dead].id, w.agents[child].id);
    w.agents[child].mother = Some(d);
    w.agents[dead].children.push(c);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 34, 30);
    stand(&mut w, partner, 40, 30);
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(w.agents[stranger].id));
}

#[test]
fn an_older_child_of_the_dead_still_gives_the_rite() {
    // Control: ten years old, the dead's own child, one tile off: kin and old enough.
    let (mut w, [dead, partner, stranger, child]) = camp(1728, false, 10);
    let (d, c) = (w.agents[dead].id, w.agents[child].id);
    w.agents[child].mother = Some(d);
    w.agents[dead].children.push(c);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 40, 30);
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(c));
}

#[test]
fn a_small_child_waits_for_an_able_doer_or_the_dead_are_left_unrested() {
    use hf_sim::conditions::ConditionKind;
    use hf_sim::mind::Activity;
    use hf_sim::systems::rites::{step, RITE_WAIT};

    let (mut w, [dead, partner, stranger, child]) = camp(1729, true, 2);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    for i in [partner, stranger] {
        w.agents[i].activity = Activity::Sleeping {
            bed: None,
            until: w.meta.tick + RITE_WAIT + TICKS_PER_HOUR,
        };
    }
    let child_id = w.agents[child].id;
    let dead_id = w.agents[dead].id;
    let partner_id = w.agents[partner].id;
    assert!(w
        .nav
        .as_ref()
        .unwrap()
        .reach(w.agents[child].pos, w.agents[dead].pos));
    assert_eq!(
        doer_after_death(&mut w, dead),
        None,
        "a toddler is not a fallback burier"
    );
    let since = w
        .rites_due
        .iter()
        .find(|r| r.dead == dead_id)
        .unwrap()
        .since;
    assert!(matches!(w.agents[child].activity, Activity::Idle));

    // A stale assignment, e.g. from an old save, must not give the child the rite.
    w.rites_due
        .iter_mut()
        .find(|r| r.dead == dead_id)
        .unwrap()
        .doer = Some(child_id);
    w.meta.tick = since + RITE_WAIT - 2;
    step(&mut w);
    assert!(w
        .rites_due
        .iter()
        .any(|r| r.dead == dead_id && r.doer.is_none()));
    assert!(!w.events.pending.iter().any(|e| matches!(
        &e.kind, EventKind::LaidToRest { agent, .. } if *agent == dead_id
    )));

    let mut returns = w.clone();
    returns.agents[partner].activity = Activity::Idle;
    returns.agents[stranger].activity = Activity::Idle;
    stand(&mut returns, partner, 31, 31);
    stand(&mut returns, stranger, 29, 30);
    returns.meta.tick = since + RITE_WAIT - 1;
    step(&mut returns);
    assert!(returns.events.pending.iter().any(|e| matches!(
        &e.kind,
        EventKind::LaidToRest { agent, by, in_absence: false, .. }
            if *agent == dead_id && *by == partner_id
    )));
    assert!(!returns.rites_due.iter().any(|r| r.dead == dead_id));

    w.meta.tick = since + RITE_WAIT;
    step(&mut w);
    assert!(!w.rites_due.iter().any(|r| r.dead == dead_id));
    assert!(w.events.pending.iter().any(|e| matches!(
        &e.kind, EventKind::LeftUnrested { agent, why }
            if *agent == dead_id && why == "nobody came to them in a day"
    )));
    assert!(w.agents[dead]
        .conditions
        .iter()
        .any(|c| c.kind == ConditionKind::Unrested));
}

#[test]
fn the_mourning_in_absence_route_still_needs_someone_able() {
    use hf_sim::mind::Activity;
    use hf_sim::systems::rites::{step, MOURN_AFTER, RITE_WAIT};

    let (mut world, [dead, partner, stranger, child]) = camp(1730, true, 2);
    stand(&mut world, dead, 30, 30);
    stand(&mut world, child, 31, 30);
    let dead_id = world.agents[dead].id;
    let child_id = world.agents[child].id;
    let since = world.meta.tick;
    hf_sim::systems::life::die(&mut world, dead_id, "a test".into());
    world.events.pending.clear();
    world
        .rites_due
        .iter_mut()
        .find(|r| r.dead == dead_id)
        .unwrap()
        .away = true;
    world.meta.tick = since + MOURN_AFTER;

    let mut ready = world.clone();
    step(&mut ready);
    assert!(ready.events.pending.iter().any(|e| matches!(
        &e.kind, EventKind::LaidToRest { agent, by, in_absence: true, .. }
            if *agent == dead_id && *by != child_id
    )));

    for i in [partner, stranger] {
        world.agents[i].activity = Activity::Sleeping {
            bed: None,
            until: since + RITE_WAIT,
        };
    }
    step(&mut world);
    assert!(world.rites_due.iter().any(|r| r.dead == dead_id));
    assert!(!world.events.pending.iter().any(|e| matches!(
        &e.kind, EventKind::LaidToRest { agent, .. } if *agent == dead_id
    )));
    world.meta.tick = since + RITE_WAIT;
    step(&mut world);
    assert!(world.events.pending.iter().any(|e| matches!(
        &e.kind, EventKind::LeftUnrested { agent, .. } if *agent == dead_id
    )));
}

/// `camp`, with the dead at (30, 30) and the fourth of them, `child_years` old, shut in together
/// by a ring of granite two high. The partner and the stranger are awake outside, with no way in.
fn walled_in_with_the_dead(child_years: u64) -> (World, [usize; 4]) {
    use hf_sim::world::material::Material;
    use hf_sim::world::tile::Tile;

    let (mut w, [dead, partner, stranger, child]) = camp(1731, true, child_years);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 36, 30);
    stand(&mut w, partner, 38, 30);
    let z = w.agents[dead].pos.z;
    for x in 28..=33 {
        for y in 28..=32 {
            if x == 28 || x == 33 || y == 28 || y == 32 {
                for up in 0..2 {
                    w.grid
                        .set(TilePos::new(x, y, z + up), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    let body = w.agents[dead].pos;
    assert!(nav.reach(w.agents[child].pos, body));
    assert!(!nav.reach(w.agents[partner].pos, body));
    assert!(!nav.reach(w.agents[stranger].pos, body));
    (w, [dead, partner, stranger, child])
}

/// The dead dies and the rite step runs `after` ticks later. Returns who gave the rite and
/// whether it was in absence, if it was given.
fn rite_given(w: &mut World, dead: usize, after: u64) -> Option<(AgentId, bool)> {
    let id = w.agents[dead].id;
    hf_sim::systems::life::die(w, id, "a test".into());
    w.events.pending.clear();
    w.meta.tick += after;
    hf_sim::systems::rites::step(w);
    w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::LaidToRest {
            agent,
            by,
            in_absence,
            ..
        } if *agent == id => Some((*by, *in_absence)),
        _ => None,
    })
}

#[test]
fn a_small_child_shut_in_with_the_dead_does_not_hold_up_the_mourning_at_home() {
    use hf_sim::systems::rites::MOURN_AFTER;

    let (w, [dead, _, _, child]) = walled_in_with_the_dead(2);
    let child_id = w.agents[child].id;
    let early = rite_given(&mut w.clone(), dead, MOURN_AFTER - 1);
    assert_eq!(early, None, "not before the wait is up");
    let (by, in_absence) =
        rite_given(&mut w.clone(), dead, MOURN_AFTER).expect("mourned at home after the wait");
    assert!(in_absence, "nobody who could give the rite could get there");
    assert_ne!(by, child_id, "one of the two outside mourns them");
}

#[test]
fn one_old_enough_asleep_beside_the_dead_is_waited_for() {
    use hf_sim::systems::rites::MOURN_AFTER;

    // Control: the same ring, with a grown one asleep in the child's place.
    let (mut w, [dead, _, _, sleeper]) = walled_in_with_the_dead(25);
    w.agents[sleeper].activity = hf_sim::mind::Activity::Sleeping {
        bed: None,
        until: w.meta.tick + MOURN_AFTER + TICKS_PER_HOUR,
    };
    assert_eq!(rite_given(&mut w, dead, MOURN_AFTER), None);
    let dead_id = w.agents[dead].id;
    assert!(w.rites_due.iter().any(|r| r.dead == dead_id));
    // Awake, they give it there themselves.
    let sleeper_id = w.agents[sleeper].id;
    w.agents[sleeper].activity = hf_sim::mind::Activity::Idle;
    w.meta.tick += 1;
    hf_sim::systems::rites::step(&mut w);
    assert!(w.events.pending.iter().any(|e| matches!(
        &e.kind, EventKind::LaidToRest { agent, by, in_absence: false, .. }
            if *agent == dead_id && *by == sleeper_id
    )));
}

#[test]
fn an_adult_in_the_childs_place_is_sent_as_before() {
    // Control: the nearest awake adult who keeps the rite, with nobody kin.
    let (mut w, [dead, partner, stranger, child]) = camp(1730, false, 25);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(w.agents[child].id), "the nearest grown one");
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
