//! C76: sieges and prisoners (backlog 9.2).

use hf_sim::events::EventKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

#[path = "../examples/crisis_census.rs"]
mod crisis_census;

/// An opening world four days on, with the first inhabited place beyond the valley holding a
/// grudge enough to send a host. Returns the world and that place's id.
fn aggrieved(seed: u64) -> (World, u32) {
    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("an inhabited place");
    s.grudge = hf_sim::threat::GRUDGE_HOST;
    s.food = s.people as f32 * 30.0; // well fed: it comes for the grudge, not for food
    let id = s.id;
    (w, id)
}

fn until_host(w: &mut World, days: u64) -> Option<usize> {
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        if let Some(k) = w.bands.iter().position(|b| b.host) {
            return Some(k);
        }
    }
    None
}

#[test]
fn a_grudge_sends_a_host_not_a_hungry_band() {
    let (mut w, site) = aggrieved(3);
    let k = until_host(&mut w, 12).expect("a host within twelve days");
    let b = &w.bands[k];
    assert_eq!(b.site, site);
    assert!(b.size >= 4, "a host is bigger than a band: {}", b.size);
    let s = w.overworld.sites.iter().find(|s| s.id == site).unwrap();
    assert_eq!(s.grudge, 0, "spent in the sending");
}

#[test]
fn a_host_carries_off_someone_brought_down_outside_the_wall() {
    let (mut w, _) = aggrieved(3);
    let k = until_host(&mut w, 12).expect("a host");
    let tick = w.meta.tick;
    // Camped now, at noon.
    w.meta.tick = tick - tick % TICKS_PER_DAY + 12 * hf_sim::time::TICKS_PER_HOUR;
    let since = w.meta.tick;
    w.bands[k].state = hf_sim::threat::BandState::Camped(since);
    let camp = w.bands[k].camp;
    let m = w.bands[k].members[0];
    let mi = w.agents.iter().position(|a| a.id == m).unwrap();
    w.agents[mi].pos = camp;
    // One of the valley beside them, out in the open and already badly hurt.
    let vi = w
        .agents
        .iter()
        .position(|a| a.alive && a.community.is_some() && a.band.is_none())
        .unwrap();
    let victim = w.agents[vi].id;
    let beside = w.grid.surface(camp.x + 1, camp.y);
    w.agents[vi].pos = beside;
    hf_sim::systems::health::wound(
        &mut w,
        vi,
        hf_sim::body::Part::LEG_L,
        hf_sim::body::WoundKind::Cut,
        0.7,
        0.0,
        "a test",
        None,
    );
    // Not every one brought down is carried off (half the time): try a few moments.
    for n in 0..12u64 {
        w.meta.tick = since + n * 17;
        hf_sim::siege::besiege(&mut w, k, since);
        if w.overworld.away.iter().any(|a| a.id == victim) {
            break;
        }
    }
    assert!(
        w.overworld.away.iter().any(|a| a.id == victim),
        "carried off out of the valley"
    );
    assert!(w.bands[k].captives.contains(&victim));
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Captured { agent, .. } if agent == victim)));
}

#[test]
fn a_wall_that_holds_lifts_a_siege() {
    let (mut w, _) = aggrieved(3);
    let k = until_host(&mut w, 12).expect("a host");
    let since = w.meta.tick;
    w.bands[k].state = hf_sim::threat::BandState::Camped(since);
    w.meta.tick = since + 4 * TICKS_PER_DAY;
    assert!(!hf_sim::siege::lifts(&w, k, since), "no wall: they stay");
    let c = &mut w.communities[0];
    c.palisade = Some(hf_sim::society::Palisade {
        ring: vec![],
        gate: c.home,
        begun: since,
        stood: Some(since),
        closed: true,
    });
    assert!(hf_sim::siege::lifts(&w, k, since), "the wall held");
}

#[test]
fn one_kept_is_ransomed_by_their_own_people_and_else_taken_in() {
    let (mut w, site) = aggrieved(3);
    let cid = w.communities[0].id;
    let home = w.communities[0].home;
    let tick = w.meta.tick;
    let a = w.spawn_agent(hf_sim::agents::Species::Person, home);
    let i = w.agents.iter().position(|x| x.id == a).unwrap();
    w.agents[i].held = Some((cid, site, tick - 5 * TICKS_PER_DAY));
    hf_sim::siege::daily(&mut w);
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Ransomed { agent, .. } if agent == a)));
    assert!(w.agents[i].leaving && w.agents[i].held.is_none());
    // A second, whose people have nothing to pay with, is in time one of the valley.
    for s in w.overworld.sites.iter_mut().filter(|s| s.id == site) {
        s.food = 0.0;
    }
    let b = w.spawn_agent(hf_sim::agents::Species::Person, home);
    let j = w.agents.iter().position(|x| x.id == b).unwrap();
    w.agents[j].held = Some((cid, site, tick - 11 * TICKS_PER_DAY));
    hf_sim::siege::daily(&mut w);
    assert_eq!(w.agents[j].community, Some(cid), "taken in");
    assert!(!w.communities[0].members.contains(&a));
    assert_eq!(
        w.communities[0].members.iter().filter(|&&m| m == b).count(),
        1
    );
}

#[test]
fn someone_carried_off_may_be_let_go_and_come_home() {
    let (mut w, site) = aggrieved(3);
    let vi = w
        .agents
        .iter()
        .position(|a| a.alive && a.community.is_some())
        .unwrap();
    let who = w.agents[vi].id;
    let mut a = w.agents.remove(vi);
    a.caravan = Some(23); // A captive from before the gathering fix.
    w.overworld.away.push(a);
    let tick = w.meta.tick;
    for s in w.overworld.sites.iter_mut().filter(|s| s.id == site) {
        s.captives.push((who, tick - 9 * TICKS_PER_DAY));
    }
    let mut home = false;
    for d in 0..30 {
        let next = tick + d * TICKS_PER_DAY;
        w.meta.tick = next - 1;
        let mut census = crisis_census::Census::attach(&w);
        let pre = crisis_census::pre_tick(&w);
        w.meta.tick = next;
        hf_sim::siege::daily(&mut w);
        if w.agents.iter().any(|a| a.id == who) {
            home = true;
            assert_eq!(w.agents.iter().find(|a| a.id == who).unwrap().caravan, None);
            let row = w
                .events
                .pending
                .iter()
                .find(|e| matches!(e.kind, EventKind::Returned { agent, .. } if agent == who))
                .expect("actual return row");
            census.note(&pre, &w, std::slice::from_ref(row));
            let capture = census
                .crises
                .iter()
                .find(
                    |c| matches!(c.what, crisis_census::What::Capture { who: id, .. } if id == who),
                )
                .expect("known captivity");
            assert_eq!(
                capture.end,
                crisis_census::End::Row {
                    event: row.id,
                    tick: next
                }
            );
            assert!(
                census.unpaired.is_empty(),
                "return must close the right captivity"
            );
            break;
        }
    }
    assert!(home, "let go within a month");
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Returned { agent, .. } if agent == who)));
}

/// A camped host at noon with one member at its camp and one of the valley, downed, beside it.
/// Returns (world, band index, victim's index).
fn downed_beside_a_host(captives: usize) -> (World, usize, usize) {
    let (mut w, _) = aggrieved(3);
    let k = until_host(&mut w, 12).expect("a host");
    let tick = w.meta.tick;
    w.meta.tick =
        tick - tick % TICKS_PER_DAY + 2 * TICKS_PER_DAY + 12 * hf_sim::time::TICKS_PER_HOUR;
    let since = w.meta.tick - 2 * TICKS_PER_DAY;
    w.bands[k].state = hf_sim::threat::BandState::Camped(since);
    for n in 0..captives {
        w.bands[k]
            .captives
            .push(hf_sim::ids::AgentId(900_000 + n as u32));
    }
    let camp = w.bands[k].camp;
    let m = w.bands[k].members[0];
    let mi = w.agents.iter().position(|a| a.id == m).unwrap();
    w.agents[mi].pos = camp;
    let vi = w
        .agents
        .iter()
        .position(|a| a.alive && a.community.is_some() && a.band.is_none())
        .unwrap();
    w.agents[vi].pos = w.grid.surface(camp.x + 1, camp.y);
    hf_sim::systems::health::wound(
        &mut w,
        vi,
        hf_sim::body::Part::LEG_L,
        hf_sim::body::WoundKind::Cut,
        0.7,
        0.0,
        "a test",
        None,
    );
    assert!(w.agents[vi].body.needs_care(), "downed");
    (w, k, vi)
}

/// #402 (M5 review, seed 3: one person took 592 wounds from a host in three days): a host that
/// holds all the captives it may take does not strike someone already down.
#[test]
fn a_host_does_not_strike_someone_already_down() {
    let (mut w, k, vi) = downed_beside_a_host(2);
    let victim = w.agents[vi].id;
    let since = match w.bands[k].state {
        hf_sim::threat::BandState::Camped(s) => s,
        _ => unreachable!(),
    };
    let noon = w.meta.tick;
    let before = w.agents[vi].body.wounds.len();
    for n in 0..60u64 {
        w.meta.tick = noon + n * 17;
        hf_sim::siege::besiege(&mut w, k, since);
    }
    let vi = w.agents.iter().position(|a| a.id == victim).unwrap();
    assert_eq!(
        w.agents[vi].body.wounds.len(),
        before,
        "no blow lands on someone already down"
    );
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Fought { b, .. } if b == victim)));
}

/// #402: someone down beside a host that may still take a captive is carried off, not beaten.
#[test]
fn someone_down_is_carried_off_not_beaten() {
    let (mut w, k, vi) = downed_beside_a_host(0);
    let victim = w.agents[vi].id;
    use hf_sim::expedition::{Caravan, CaravanState, Purpose};
    let c = &w.communities[0];
    let other = *c.members.iter().find(|&&m| m != victim).unwrap();
    w.agents[vi].caravan = Some(23);
    w.overworld.caravans.push(Caravan {
        id: 23,
        community: c.id,
        members: vec![victim, other],
        purpose: Purpose::Scout {
            site: w.bands[k].site,
        },
        cargo: Vec::new(),
        materials: Default::default(),
        qualities: Default::default(),
        rations: 0,
        hungry_days: 0,
        lost: 0,
        state: CaravanState::Forming,
        formed: w.meta.tick,
        departed: 0,
        finished: 0,
        depart_tile: c.home,
        log: Vec::new(),
    });
    let since = match w.bands[k].state {
        hf_sim::threat::BandState::Camped(s) => s,
        _ => unreachable!(),
    };
    let noon = w.meta.tick;
    let before = w.agents[vi].body.wounds.len();
    for n in 0..12u64 {
        w.meta.tick = noon + n * 17;
        hf_sim::siege::besiege(&mut w, k, since);
        if w.overworld.away.iter().any(|a| a.id == victim) {
            break;
        }
    }
    let a = w
        .overworld
        .away
        .iter()
        .find(|a| a.id == victim)
        .expect("carried off");
    assert_eq!(a.body.wounds.len(), before, "carried off without a blow");
    assert_eq!(a.caravan, None);
    assert_eq!(w.overworld.caravans.last().unwrap().members, [other]);
}

/// Step until the host is leaving; every event kind recorded on the way.
fn until_leaving(w: &mut World, k: usize) -> Vec<EventKind> {
    let mut seen = Vec::new();
    for _ in 0..TICKS_PER_DAY {
        w.step();
        seen.extend(w.last_events.iter().map(|e| e.kind.clone()));
        if w.bands
            .get(k)
            .is_none_or(|b| b.state == hf_sim::threat::BandState::Leaving)
        {
            break;
        }
    }
    seen
}

/// #402 (M5 review: all ten `siege_lifted` rows were hosts that took all they came for): a host
/// that went home sated is not a siege lifted.
#[test]
fn a_host_that_took_what_it_came_for_is_not_a_siege_lifted() {
    let (mut w, _) = aggrieved(3);
    let k = until_host(&mut w, 12).expect("a host");
    let since = w.meta.tick;
    w.bands[k].state = hf_sim::threat::BandState::Camped(since);
    w.bands[k].taken = w.bands[k].want;
    let seen = until_leaving(&mut w, k);
    assert!(seen
        .iter()
        .any(|e| matches!(e, EventKind::HostSated { .. })));
    assert!(!seen
        .iter()
        .any(|e| matches!(e, EventKind::SiegeLifted { .. })));
    let line = seen
        .iter()
        .find(|e| matches!(e, EventKind::HostSated { .. }))
        .cloned()
        .unwrap();
    let ev = hf_sim::events::Event {
        id: hf_sim::ids::EventId(0),
        tick: w.meta.tick,
        at: None,
        severity: hf_sim::events::Severity::Major,
        kind: line,
    };
    let text = hf_sim::view::narrate::line(&w, &ev);
    assert!(text.contains("had what it came for"), "{text}");
}

/// #402: a siege the wall held is lifted, and the record says so.
#[test]
fn a_siege_the_wall_held_says_the_wall_held() {
    let (mut w, _) = aggrieved(3);
    let k = until_host(&mut w, 12).expect("a host");
    let since = w.meta.tick - 4 * TICKS_PER_DAY;
    w.bands[k].state = hf_sim::threat::BandState::Camped(since);
    w.bands[k].taken = 0;
    let c = &mut w.communities[0];
    c.palisade = Some(hf_sim::society::Palisade {
        ring: vec![],
        gate: c.home,
        begun: since,
        stood: Some(since),
        closed: true,
    });
    let seen = until_leaving(&mut w, k);
    assert!(
        seen.iter()
            .any(|e| matches!(e, EventKind::SiegeLifted { why, .. } if why == "the wall held")),
        "{seen:?}"
    );
    assert!(!seen
        .iter()
        .any(|e| matches!(e, EventKind::HostSated { .. })));
}

/// #274: a host batters the wall nearest its camp; a timber wall comes down in two days, one of
/// granite holds four, and the deep's gabbro five. The broken stretch is on record and the
/// builders are set to mend it.
#[test]
fn harder_walls_stand_longer_against_a_siege() {
    use hf_sim::world::{Material, Tile};
    let (mut w, _) = aggrieved(3);
    let k = until_host(&mut w, 12).expect("a host");
    let tick = w.meta.tick;
    let since = tick - tick % TICKS_PER_DAY;
    w.bands[k].state = hf_sim::threat::BandState::Camped(since);
    let camp = w.bands[k].camp;
    let ring: Vec<_> = (2..5)
        .map(|dx| w.grid.surface(camp.x + dx, camp.y))
        .collect();
    let base = w.clone();
    for (stone, of, days) in [
        (false, Material::PINE, 2u64),
        (true, Material::GRANITE, 4),
        (true, Material::GABBRO, 5),
    ] {
        let mut w = base.clone();
        for q in &ring {
            w.grid.set(
                *q,
                Tile::solid(if stone {
                    Material::STONE_BLOCK
                } else {
                    Material::WOOD
                }),
            );
            w.built_of.insert(*q, of);
        }
        let c = &mut w.communities[0];
        c.palisade = Some(hf_sim::society::Palisade {
            ring: ring.clone(),
            gate: ring[2],
            begun: since,
            stood: Some(since),
            closed: true,
        });
        assert_eq!(hf_sim::siege::batter_days(&w, ring[0]), days, "{of:?}");
        let mut fell = None;
        for d in 1..=6u64 {
            w.meta.tick = since + d * TICKS_PER_DAY + 12 * hf_sim::time::TICKS_PER_HOUR;
            hf_sim::siege::batter(&mut w, k, since);
            if ring
                .iter()
                .any(|q| w.grid.get(*q).shape != hf_sim::world::Shape::Wall)
            {
                fell = Some(d);
                break;
            }
        }
        assert_eq!(fell, Some(days), "{of:?}");
        assert!(!w.communities[0].palisade.as_ref().unwrap().closed);
        assert!(w
            .events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::WallBroken { .. })));
        let broken = *ring
            .iter()
            .find(|q| w.grid.get(**q).shape != hf_sim::world::Shape::Wall)
            .unwrap();
        assert!(w
            .designations
            .iter()
            .any(|d| d.pos == broken
                && matches!(d.kind, hf_sim::work::DesignationKind::BuildWall(_))));
    }
}

/// OST-517, OST-519: a host camped against the valley weighs on its people each day, and when
/// it goes they are relieved and remember the place.
#[test]
fn a_siege_weighs_on_the_valley_and_its_end_is_a_relief() {
    use hf_sim::events::Severity;
    use hf_sim::mind::{MemKind, Subject, ThoughtKind};
    use hf_sim::time::TICKS_PER_HOUR;
    let (mut w, _) = aggrieved(3);
    let k = until_host(&mut w, 12).expect("a host");
    let camp = w.bands[k].camp;
    // The settlers are grown, whatever the fixture world made them.
    for a in w.agents.iter_mut().filter(|a| a.community.is_some()) {
        a.born = -30 * hf_sim::time::TICKS_PER_YEAR as i64;
    }
    // One of them is a small child.
    let child = w.agents.iter().position(|a| a.community.is_some()).unwrap();
    // Noon, a few days on.
    w.meta.tick = 20 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.agents[child].born = w.meta.tick as i64;
    hf_sim::siege::endure(&mut w, k);
    assert!(
        !w.agents[child].thoughts.has(ThoughtKind::UnderSiege),
        "a small child is not weighed down by the siege"
    );
    let held = hf_sim::siege::besieged(&w, camp);
    assert!(!held.is_empty(), "someone is besieged");
    for &i in &held {
        assert!(w.agents[i].thoughts.has(ThoughtKind::UnderSiege));
    }
    // At any other hour nothing is refreshed.
    let before = w.agents[held[0]].thoughts.list.len();
    w.meta.tick += 3 * TICKS_PER_HOUR;
    hf_sim::siege::endure(&mut w, k);
    assert_eq!(w.agents[held[0]].thoughts.list.len(), before);
    // The host goes.
    let tick = w.meta.tick;
    let id = w.events.push(
        tick,
        Some(camp),
        Severity::Major,
        EventKind::SiegeLifted {
            site: "somewhere".into(),
            days: 4,
            taken: 0,
            captives: 0,
            why: "the wall held".into(),
        },
    );
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::systems::feel::observe(&mut w);
    for &i in &held {
        let a = &w.agents[i];
        assert!(!a.thoughts.has(ThoughtKind::UnderSiege));
        assert!(a.thoughts.has(ThoughtKind::Relieved));
        assert!(a.memories.short.iter().any(|r| r.kind == MemKind::Hardship
            && r.subject == Subject::Place(camp)
            && r.valence < 0.0));
    }
}

/// Three days of a real siege against a walled settlement, beside the same world where the host
/// turned round as it camped: how much lower the grown members' mood was on each day (not a
/// number for a day the siege did not reach), and whether the siege's end was on record. `None` if fewer than six grown people were there.
fn besieged_beside_quiet(seed: u64) -> Option<([f32; 3], bool)> {
    use hf_sim::ids::AgentId;
    use hf_sim::mind::{MemKind, Subject, ThoughtKind};
    use hf_sim::threat::BandState;
    use hf_sim::time::TICKS_PER_HOUR;
    let (mut w, _) = aggrieved(seed);
    let k = until_host(&mut w, 12).expect("a host");
    let band = w.bands[k].id;
    // It came for more than the stores hold, so it does not go home sated.
    w.bands[k].want = 1_000_000;
    let c = &mut w.communities[0];
    c.palisade = Some(hf_sim::society::Palisade {
        ring: vec![],
        gate: c.home,
        begun: w.meta.tick,
        stood: Some(w.meta.tick),
        closed: true,
    });
    let camped = |w: &World| {
        let b = w.bands.iter().find(|b| b.id == band)?;
        matches!(b.state, BandState::Camped(_)).then_some(b.camp)
    };
    for _ in 0..3 * TICKS_PER_DAY {
        if camped(&w).is_some() {
            break;
        }
        w.step();
    }
    let mut camp = camped(&w).expect("the host camps");
    let onset = w.meta.tick;
    let mut quiet = w.clone();
    let b = quiet.bands.iter_mut().find(|b| b.id == band).unwrap();
    b.state = BandState::Leaving;
    let people: Vec<AgentId> = hf_sim::siege::besieged(&w, camp)
        .iter()
        .map(|&i| w.agents[i].id)
        .collect();
    if people.len() < 6 {
        return None;
    }
    let of = |w: &World, id: AgentId| w.agents.iter().position(|a| a.id == id && a.alive);
    // The siege's weight first falls at noon, so each day is read hourly from then on.
    let mut felt = false;
    let mut days = [(0.0f32, 0u32); 3];
    while let Some(at) = camped(&w) {
        camp = at;
        w.step();
        quiet.step();
        let t = w.meta.tick - onset;
        // A siege still standing once its window has been read held; how long it lasts past
        // that is not this test's business, so stop there instead of looping on.
        if t > 4 * TICKS_PER_DAY {
            break;
        }
        felt |= w.meta.tick % TICKS_PER_DAY > 12 * TICKS_PER_HOUR;
        if t % TICKS_PER_HOUR != 0 || !felt || camped(&w).is_none() {
            continue;
        }
        // Whoever is alive and at home in both.
        let pairs: Vec<(usize, usize)> = people
            .iter()
            .filter_map(|&id| Some((of(&w, id)?, of(&quiet, id)?)))
            .collect();
        let day = &mut days[((t / TICKS_PER_DAY) as usize).min(2)];
        for (i, j) in pairs {
            let a = &w.agents[i];
            assert!(a.thoughts.has(ThoughtKind::UnderSiege), "{}", a.name);
            day.0 += quiet.agents[j].mood - a.mood;
            day.1 += 1;
        }
    }
    let on_record = w
        .last_events
        .iter()
        .any(|e| matches!(e.kind, EventKind::SiegeLifted { .. }));
    if on_record {
        for i in hf_sim::siege::besieged(&w, camp) {
            let a = &w.agents[i];
            assert!(
                a.memories.short.iter().any(|r| r.kind == MemKind::Hardship
                    && r.subject == Subject::Place(camp)
                    && r.valence < 0.0),
                "seed {seed}: {} remembers the camp",
                a.name
            );
        }
    }
    Some((days.map(|(sum, n)| sum / n as f32), on_record))
}

/// OST-517 (#149): on every day of a siege the grown members hold its weight, and over seeds
/// 1-8 their mood is at least 0.25 lower than in the same worlds without the host. One world
/// alone does not say: people already as low as mood goes cannot fall further.
#[test]
fn a_siege_weighs_on_the_settlement_while_it_lasts() {
    let seen: Vec<_> = std::thread::scope(|s| {
        // Twelve worlds, none dropped: how many sieges last three days depends on each world's
        // own dice, and a patch that shifts one world's siege by a few days must not leave the
        // three-day pool one short.
        let runs: Vec<_> = (1..=12)
            .map(|seed| s.spawn(move || besieged_beside_quiet(seed)))
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    println!("how much lower by day, end on record: {seen:.3?}");
    let seen: Vec<_> = seen.into_iter().flatten().collect();
    assert!(seen.len() >= 5, "{} sieges to pool", seen.len());
    assert!(seen.iter().any(|x| x.1), "a siege with its end on record");
    for day in 0..3 {
        // A siege broken early has no later days to read.
        let gaps: Vec<f32> = seen
            .iter()
            .map(|x| x.0[day])
            .filter(|g| g.is_finite())
            .collect();
        assert!(gaps.len() >= 5, "day {}: {} sieges", day + 1, gaps.len());
        let gap = gaps.iter().sum::<f32>() / gaps.len() as f32;
        println!("day {}: {gap:.3} lower", day + 1);
        assert!(gap >= 0.25, "day {}: {gap:.3}", day + 1);
    }
}

/// OST-513: the census reports a captive's partner as kin, from the reading taken before the
/// capture.
#[test]
fn the_crisis_census_sees_a_capture() {
    use crisis_census::{pre_tick, Census, End, Onset, Relation, What};
    let (mut w, k, vi) = downed_beside_a_host(0);
    let victim = w.agents[vi].id;
    let pi = (0..w.agents.len())
        .find(|&j| {
            let a = &w.agents[j];
            j != vi && a.alive && a.community.is_some() && a.band.is_none()
        })
        .expect("someone to be their partner");
    let partner = w.agents[pi].id;
    for a in w.agents.iter_mut() {
        if a.partner == Some(victim) || a.partner == Some(partner) {
            a.partner = None;
        }
    }
    w.agents[vi].partner = Some(partner);
    w.agents[pi].partner = Some(victim);
    let since = match w.bands[k].state {
        hf_sim::threat::BandState::Camped(s) => s,
        _ => unreachable!(),
    };
    let noon = w.meta.tick;
    let mut census = Census::attach(&w);
    let mut mood_before = 0.0;
    // Not every one brought down is carried off (half the time): try a few moments.
    for n in 0..24u64 {
        let next = noon + n * 17;
        w.meta.tick = next - 1;
        let p = w.agents.iter_mut().find(|a| a.id == partner).unwrap();
        p.mood = -0.31;
        mood_before = p.mood;
        let pre = pre_tick(&w);
        w.meta.tick = next;
        w.agents.iter_mut().find(|a| a.id == partner).unwrap().mood = 0.27;
        hf_sim::siege::besiege(&mut w, k, since);
        census.note(&pre, &w, &w.events.pending);
        if w.overworld.away.iter().any(|a| a.id == victim) {
            break;
        }
    }
    let row = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Captured { agent, .. } if agent == victim))
        .expect("carried off")
        .clone();
    // The same rows noted again add nothing.
    let pre = pre_tick(&w);
    census.note(&pre, &w, &w.events.pending);
    let captures: Vec<_> = census
        .crises
        .iter()
        .filter(|c| matches!(c.what, What::Capture { who, .. } if who == victim))
        .collect();
    assert_eq!(captures.len(), 1, "entered once");
    let c = captures[0];
    assert_eq!(
        c.onset,
        Onset::Row {
            event: row.id,
            tick: row.tick
        }
    );
    assert_eq!(c.end, End::Open);
    let What::Capture { kin: Some(kin), .. } = &c.what else {
        panic!("kin unavailable: {:?}", c.what);
    };
    let p = kin.iter().find(|x| x.id == partner).expect("the partner");
    assert_eq!(p.relation, Relation::Partner);
    assert!(p.on_map);
    assert_eq!(p.before.as_ref().expect("read before").mood, mood_before);
    assert_eq!(p.after.as_ref().expect("read after").mood, 0.27);
}

/// Notes each tick after the census's last up to and including `to`, with no step between: only
/// the clock and what the test sets by hand change.
fn watch(census: &mut crisis_census::Census, w: &mut World, to: u64) {
    for t in census.last + 1..=to {
        w.meta.tick = t;
        let pre = crisis_census::pre_tick(w);
        census.note(&pre, w, &[]);
    }
}

/// As `watch`, but after its first tick notes only the ticks on the hour, and `to`. Before each
/// note it sets `Census::last` to the tick before, so the ticks passed by join the observed run
/// instead of counting as a gap.
///
/// Right only while nothing but the clock changes and no row is pushed: `note` then samples on the
/// hour alone (`SAMPLE_AT` is on one), the first tick has taken in what was set by hand, and a
/// retirement due on a tick passed by happens at the next one noted, before any sample could fall
/// in what it retires. It cannot show that a tick passed by does nothing:
/// `the_crisis_census_strided_watch_matches_every_tick` checks that, over a few hours only.
fn stride(census: &mut crisis_census::Census, w: &mut World, to: u64) {
    let hour = hf_sim::time::TICKS_PER_HOUR;
    let mut t = census.last + 1;
    while census.last < to {
        census.last = t - 1;
        w.meta.tick = t;
        let pre = crisis_census::pre_tick(w);
        census.note(&pre, w, &[]);
        t = ((t / hour + 1) * hour).min(to);
    }
}

/// Notes the tick `at` with one row of `kind` pushed in it; returns the row's id.
fn note_row(
    census: &mut crisis_census::Census,
    w: &mut World,
    at: u64,
    kind: EventKind,
) -> hf_sim::ids::EventId {
    w.meta.tick = at;
    let pre = crisis_census::pre_tick(w);
    let id = w
        .events
        .push(at, None, hf_sim::events::Severity::Major, kind);
    let rows = w.events.drain();
    census.note(&pre, w, &rows);
    id
}

/// A world with no host, flood or captive, at the start of a day.
fn quiet() -> World {
    let mut w = World::opening_world(3);
    w.events.drain();
    w.bands.clear();
    w.flooded.clear();
    for s in w.overworld.sites.iter_mut() {
        s.captives.clear();
    }
    w.meta.tick = TICKS_PER_DAY;
    w
}

/// A `quiet` world with one host, not camped, and three of one community, the third being the
/// first's partner and the second's mother; neither of the first two has other kin. Returns the
/// world and the three: first captive, second captive, the kin of both.
fn two_to_be_taken() -> (World, [hf_sim::ids::AgentId; 3]) {
    let mut w = quiet();
    let mut ids = w
        .agents
        .iter()
        .filter(|a| a.alive && a.community.is_some() && a.band.is_none())
        .map(|a| a.id);
    let first = ids.next().expect("a captive");
    let second = ids.next().expect("a second captive");
    let shared = ids.next().expect("a kin of both");
    for a in w.agents.iter_mut() {
        if a.partner == Some(first) || a.partner == Some(second) || a.partner == Some(shared) {
            a.partner = None;
        }
        if a.mother == Some(shared) {
            a.mother = None;
        }
        if a.id == first || a.id == second {
            a.partner = None;
            a.mother = None;
            a.father = None;
            a.children.clear();
        }
        if a.id == first {
            a.partner = Some(shared);
        }
        if a.id == second {
            a.mother = Some(shared);
        }
        if a.id == shared {
            a.partner = Some(first);
        }
    }
    let site = w
        .overworld
        .sites
        .iter()
        .find(|s| s.people > 0)
        .expect("an inhabited place");
    let host = hf_sim::threat::Band {
        id: 1,
        site: site.id,
        site_name: site.name.clone(),
        members: Vec::new(),
        size: 4,
        camp: w.communities[0].home,
        state: hf_sim::threat::BandState::Leaving,
        formed: 0,
        want: 32,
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
        host: true,
        captives: Vec::new(),
        heard: Vec::new(),
    };
    w.bands.push(host);
    (w, [first, second, shared])
}

/// Notes the tick `at`, in which `who` is carried off by hand: `pre_tick` reads them on the map
/// with the host camped; then they are moved off it, held at the host's place, and `Captured` is
/// pushed. The host is not camped afterwards. `siege::besiege` is not run.
fn carry_off_by_hand(
    census: &mut crisis_census::Census,
    w: &mut World,
    who: hf_sim::ids::AgentId,
    at: u64,
) {
    w.meta.tick = at;
    w.bands[0].state = hf_sim::threat::BandState::Camped(at);
    let pre = crisis_census::pre_tick(w);
    let j = w.agents.iter().position(|a| a.id == who).unwrap();
    let gone = w.agents.remove(j);
    w.overworld.away.push(gone);
    let site = w.bands[0].site;
    let name = w.bands[0].site_name.clone();
    w.overworld
        .sites
        .iter_mut()
        .find(|s| s.id == site)
        .unwrap()
        .captives
        .push((who, at));
    w.events.push(
        at,
        None,
        hf_sim::events::Severity::Major,
        EventKind::Captured {
            agent: who,
            site: name,
        },
    );
    let rows = w.events.drain();
    census.note(&pre, w, &rows);
    w.bands[0].state = hf_sim::threat::BandState::Leaving;
}

#[test]
fn the_crisis_census_reports_daily_kin_and_departures_to_the_captor() {
    use crisis_census::{Census, What, SAMPLE_AT};
    use hf_sim::mind::feelings::FeelingKind;
    let (mut w, [captive, traveller, kin]) = two_to_be_taken();
    let mut census = Census::attach(&w);
    let at = w.meta.tick + 1;
    carry_off_by_hand(&mut census, &mut w, captive, at);
    let site = w.bands[0].site;
    let to = w.bands[0].site_name.clone();
    let other = w
        .overworld
        .sites
        .iter()
        .find(|s| s.id != site && s.name != to)
        .unwrap();
    let (other_id, else_site) = (other.id, other.name.clone());
    let cid = w.communities[0].id;
    for (id, destination) in [(11, site), (12, other_id)] {
        w.overworld.caravans.push(hf_sim::expedition::Caravan {
            id,
            community: cid,
            members: vec![traveller],
            purpose: hf_sim::expedition::Purpose::Scout { site: destination },
            cargo: vec![],
            materials: Default::default(),
            qualities: Default::default(),
            rations: 0,
            hungry_days: 0,
            lost: 0,
            state: hf_sim::expedition::CaravanState::Forming,
            formed: at + 1,
            departed: 0,
            finished: 0,
            depart_tile: w.communities[0].home,
            log: vec![],
        });
    }
    note_row(
        &mut census,
        &mut w,
        at + 1,
        EventKind::WentAway {
            agent: traveller,
            to: else_site,
            why: "another journey".into(),
        },
    );
    let matching = note_row(
        &mut census,
        &mut w,
        at + 2,
        EventKind::WentAway {
            agent: traveller,
            to,
            why: "to trade a little".into(),
        },
    );
    // Kinship, unlike the community cohort, includes this living on-map wanderer.
    let person = w.agents.iter_mut().find(|a| a.id == kin).unwrap();
    person.community = None;
    person.mood = -0.35;
    person.stress = 0.42;
    person
        .feelings
        .feel(FeelingKind::Fear, Some(captive), 0.6, at + 2, None);
    let daily = TICKS_PER_DAY + SAMPLE_AT;
    watch(&mut census, &mut w, daily);
    let c = census
        .crises
        .iter()
        .find(|c| matches!(c.what, What::Capture { who, .. } if who == captive))
        .unwrap();
    assert_eq!(c.departures, vec![matching]);
    assert_eq!(
        c.formed_caravans.iter().copied().collect::<Vec<_>>(),
        vec![11]
    );
    assert!(!census.departures_complete(c), "no return yet");
    let r = census
        .kin_reading(c, daily, kin)
        .expect("on-map kin reading");
    assert_eq!((r.mood, r.stress), (-0.35, 0.42));
    assert!(r.feels_about(captive));
    assert!(!r.feels_about(traveller));
    assert!(census.kin_reading(c, daily, traveller).is_none());
}

/// OST-513: over a few hours, noting only what `stride` notes leaves the whole census, private
/// state included, as noting every tick does: across hourly samples, a daily one in an open
/// capture's evidence, and a retirement due off the hour.
#[test]
fn the_crisis_census_strided_watch_matches_every_tick() {
    use crisis_census::{pre_tick, Census, WINDOW_DAYS};
    let hour = hf_sim::time::TICKS_PER_HOUR;
    let window = WINDOW_DAYS * TICKS_PER_DAY;
    let (mut w, [first, ..]) = two_to_be_taken();
    let start = 7 * TICKS_PER_DAY + 16 * hour;
    w.meta.tick = start;
    let mut census = Census::attach(&w);
    carry_off_by_hand(&mut census, &mut w, first, start + 1);
    // A flood whose rows are noted late, so that its after window closes half way through an
    // hour.
    let now = start + 2;
    let end = now + hour + hour / 2 - window;
    w.meta.tick = now;
    let pre = pre_tick(&w);
    for (at, kind) in [
        (end - hour, EventKind::Flooded { tiles: 1 }),
        (end, EventKind::Receded),
    ] {
        w.events
            .push(at, None, hf_sim::events::Severity::Major, kind);
    }
    let rows = w.events.drain();
    census.note(&pre, &w, &rows);
    assert_eq!(census.holding().active, 2);
    let mut strided = census.clone();
    let retires = end + window - 1;
    assert_ne!((retires + 1) % hour, 0);
    assert_ne!(retires % hour, 0);
    for to in [
        now + 1,
        retires - 1,
        retires,
        start + 2 * hour,
        start + 4 * hour + 7,
    ] {
        watch(&mut census, &mut w, to);
        stride(&mut strided, &mut w, to);
        assert_eq!(format!("{strided:?}"), format!("{census:?}"), "at {to}");
    }
    assert_eq!(census.holding().active, 1, "the flood retired");
    assert_eq!(census.kin_samples(&census.crises[0]), 1, "18:00 sampled");
}

/// OST-513: the windows of a flood paired row to row are whole where every tick was observed,
/// and truncated where not.
#[test]
fn the_crisis_census_tells_whole_windows_from_truncated_ones() {
    use crisis_census::{Census, End, Onset, Span, WINDOW_DAYS};
    let day = TICKS_PER_DAY;
    let window = WINDOW_DAYS * day;
    // Watched from `lead` days before the onset.
    for lead in [WINDOW_DAYS, 1] {
        let mut w = quiet();
        let mut census = Census::attach(&w);
        let onset = w.meta.tick + lead * day;
        watch(&mut census, &mut w, onset - 1);
        let tile = w.communities[0].home;
        w.flooded.insert(tile);
        let begun = note_row(&mut census, &mut w, onset, EventKind::Flooded { tiles: 1 });
        watch(&mut census, &mut w, onset + day);
        let open = census.window(&census.crises[0], Span::During).unwrap();
        assert!(!open.whole, "still going");
        assert!(census.window(&census.crises[0], Span::After).is_none());
        let end = onset + 2 * day;
        watch(&mut census, &mut w, end - 1);
        w.flooded.clear();
        let over = note_row(&mut census, &mut w, end, EventKind::Receded);
        let cut = census.window(&census.crises[0], Span::After).unwrap();
        assert!(!cut.whole, "not yet watched to its close");
        assert_eq!((cut.ticks, cut.length), (1, window));
        watch(&mut census, &mut w, end + window - 1);
        assert_eq!(census.crises.len(), 1);
        let c = &census.crises[0];
        assert_eq!(
            c.onset,
            Onset::Row {
                event: begun,
                tick: onset
            }
        );
        assert_eq!(
            c.end,
            End::Row {
                event: over,
                tick: end
            }
        );
        let before = census.window(c, Span::Before).unwrap();
        assert_eq!((before.ticks, before.length), (lead * day, window));
        let hours = hf_sim::time::HOURS_PER_DAY;
        assert_eq!(
            (before.samples, before.expected),
            (lead * hours, WINDOW_DAYS * hours)
        );
        assert_eq!(before.whole, lead == WINDOW_DAYS);
        // Nothing was changed by hand: a change of 0 where both are whole, else none at all.
        assert_eq!(
            census.delta(c, Span::Before, Span::During),
            (lead == WINDOW_DAYS).then_some((0.0, 0.0))
        );
        for (span, length) in [
            (Span::During, 2 * day),
            (Span::LastDay, day),
            (Span::After, window),
        ] {
            let s = census.window(c, span).unwrap();
            assert!(s.whole, "{span:?}");
            assert_eq!((s.ticks, s.length), (length, length), "{span:?}");
            assert_eq!(s.samples, s.expected, "{span:?}");
        }
    }
}

/// OST-513: a flood's window holds a sample from each hour, not one a day.
#[test]
fn the_crisis_census_samples_two_hours_of_one_day() {
    use crisis_census::{Census, Span};
    let hour = hf_sim::time::TICKS_PER_HOUR;
    let mut w = quiet();
    let mut census = Census::attach(&w);
    let onset = w.meta.tick + 8 * hour;
    watch(&mut census, &mut w, onset - 1);
    let tile = w.communities[0].home;
    w.flooded.insert(tile);
    for a in w.agents.iter_mut() {
        a.mood = 0.95;
        a.stress = 0.1;
    }
    note_row(&mut census, &mut w, onset, EventKind::Flooded { tiles: 1 });
    watch(&mut census, &mut w, onset + hour - 1);
    for a in w.agents.iter_mut() {
        a.mood = -0.25;
        a.stress = 0.5;
    }
    let a = w
        .agents
        .iter_mut()
        .find(|a| a.alive && a.community.is_some())
        .unwrap();
    a.memories.record(hf_sim::mind::Record {
        tick: onset + 1,
        kind: hf_sim::mind::MemKind::Hardship,
        subject: hf_sim::mind::Subject::Place(tile),
        valence: -0.2,
        salience: 0.5,
        event: None,
    });
    watch(&mut census, &mut w, onset + hour);
    let c = &census.crises[0];
    let s = census.window(c, Span::During).unwrap();
    assert_eq!((s.samples, s.expected, s.empty), (2, 2, 0));
    assert!(s.readings > 0);
    assert_eq!(s.mood_hi, Some(0.5));
    assert!((s.mood.unwrap() - 0.35).abs() < 0.001, "{:?}", s.mood);
    assert!(
        (s.mean_stress.unwrap() - 0.3).abs() < 0.001,
        "{:?}",
        s.mean_stress
    );
    assert_eq!(s.people_with_dated_mind, Some(1));
    assert!(!s.comparable(), "still going");
    assert_eq!(census.delta(c, Span::Before, Span::During), None);
}

/// OST-513: across skipped ticks an end is not paired with the onset before them, and what is
/// still going is entered afresh with its prehistory unknown.
#[test]
fn the_crisis_census_does_not_pair_across_a_gap() {
    use crisis_census::{Census, End, Lost, Onset, Span};
    let hour = hf_sim::time::TICKS_PER_HOUR;
    let mut w = quiet();
    let mut census = Census::attach(&w);
    let onset = w.meta.tick + 1;
    let tile = w.communities[0].home;
    w.flooded.insert(tile);
    note_row(&mut census, &mut w, onset, EventKind::Flooded { tiles: 1 });
    watch(&mut census, &mut w, onset + hour);
    // Ten hours and more unseen; water stands after them.
    let found = onset + 11 * hour;
    w.meta.tick = found;
    let pre = crisis_census::pre_tick(&w);
    census.note(&pre, &w, &[]);
    assert_eq!(census.crises.len(), 2);
    assert_eq!(
        census.crises[0].end,
        End::Missing {
            why: Lost::Gap,
            last_held: onset + hour,
            noticed: found
        }
    );
    assert_eq!(
        census.crises[1].onset,
        Onset::Resumed { since: None, found }
    );
    watch(&mut census, &mut w, found + hour - 1);
    w.flooded.clear();
    let over = note_row(&mut census, &mut w, found + hour, EventKind::Receded);
    let [old, new] = &census.crises[..] else {
        panic!("{:?}", census.crises);
    };
    assert!(matches!(old.end, End::Missing { .. }), "not given the end");
    assert_eq!(
        new.end,
        End::Row {
            event: over,
            tick: found + hour
        }
    );
    assert!(census.unpaired.is_empty());
    let known = census.window(old, Span::During).unwrap();
    assert!(!known.whole);
    assert_eq!((known.ticks, known.length), (hour + 1, hour + 1));
    assert!(census.window(old, Span::LastDay).is_none());
    assert!(census.window(old, Span::After).is_none());
    assert!(census.window(new, Span::Before).is_none());
    let seen = census.window(new, Span::During).unwrap();
    assert!(!seen.whole, "its onset is unknown");
    assert_eq!((seen.ticks, seen.length), (hour, hour));
    let last = census.window(new, Span::LastDay).unwrap();
    assert!(!last.whole);
    assert_eq!((last.ticks, last.length), (hour, TICKS_PER_DAY));
    // A flood gone with no row, then an end row with nothing open.
    let t = census.last;
    w.flooded.insert(tile);
    note_row(&mut census, &mut w, t + 1, EventKind::Flooded { tiles: 1 });
    w.flooded.clear();
    watch(&mut census, &mut w, t + 2);
    assert_eq!(
        census.crises[2].end,
        End::Missing {
            why: Lost::Unrecorded,
            last_held: t + 1,
            noticed: t + 2
        }
    );
    let stray = note_row(&mut census, &mut w, t + 3, EventKind::Receded);
    assert_eq!(census.unpaired.len(), 1);
    assert_eq!(census.unpaired[0].event, stray);
}

/// OST-513: an end row that two camps of one name could mean is given to neither.
#[test]
fn the_crisis_census_gives_an_ambiguous_end_to_neither_siege() {
    use crisis_census::{Census, End, Lost, Onset};
    let (mut w, k, _) = downed_beside_a_host(0);
    w.events.drain();
    w.flooded.clear();
    for s in w.overworld.sites.iter_mut() {
        s.captives.clear();
    }
    let since = w.meta.tick - TICKS_PER_DAY;
    let mut first = w.bands[k].clone();
    first.state = hf_sim::threat::BandState::Camped(since - TICKS_PER_DAY);
    let mut second = first.clone();
    second.state = hf_sim::threat::BandState::Camped(since);
    let site = first.site_name.clone();
    w.bands = vec![first, second];
    let mut census = Census::attach(&w);
    assert_eq!(census.crises.len(), 2);
    // The first goes.
    w.bands[0].state = hf_sim::threat::BandState::Leaving;
    let now = w.meta.tick + 1;
    note_row(
        &mut census,
        &mut w,
        now,
        EventKind::SiegeLifted {
            site,
            days: 2,
            taken: 0,
            captives: 0,
            why: "driven off".into(),
        },
    );
    assert_eq!(census.unpaired.len(), 1);
    assert_eq!(census.crises.len(), 3);
    for c in &census.crises[..2] {
        assert!(matches!(
            c.end,
            End::Missing {
                why: Lost::Ambiguous,
                ..
            }
        ));
    }
    assert_eq!(census.crises[2].end, End::Open);
    assert_eq!(
        census.crises[2].onset,
        Onset::Resumed {
            since: Some(since),
            found: now
        }
    );
}

/// OST-513: two captives held past five days, with a kin in common: each keeps its own whole
/// windows after the prehistory they were filled from is long dropped.
#[test]
fn the_crisis_census_keeps_a_long_held_captives_windows() {
    use crisis_census::{Census, End, Relation, Span, What, SAMPLE_AT, WINDOW_DAYS};
    let day = TICKS_PER_DAY;
    let (mut w, [victim, second, shared]) = two_to_be_taken();
    let feel = |w: &mut World, mood: f32| {
        w.agents.iter_mut().find(|a| a.id == shared).unwrap().mood = mood;
    };
    let noon = 7 * day + 12 * hf_sim::time::TICKS_PER_HOUR;
    // Six days of prehistory with no host camped. The oldest daily sample is outside the window.
    w.meta.tick = noon - 6 * day;
    feel(&mut w, 0.9);
    let mut census = Census::attach(&w);
    stride(&mut census, &mut w, noon - 6 * day + day / 2);
    feel(&mut w, 0.125);
    stride(&mut census, &mut w, noon - 1);
    let first_taken = noon;
    carry_off_by_hand(&mut census, &mut w, victim, first_taken);
    feel(&mut w, 0.25);
    // The second two days on.
    let second_taken = first_taken + 2 * day;
    stride(&mut census, &mut w, second_taken - 1);
    carry_off_by_hand(&mut census, &mut w, second, second_taken);
    for (who, relation) in [(victim, Relation::Partner), (second, Relation::Mother)] {
        let kin = census.crises.iter().find_map(|c| match &c.what {
            What::Capture { who: x, kin, .. } if *x == who => kin.as_deref(),
            _ => None,
        });
        let Some([k]) = kin else {
            panic!("one kin read: {kin:?}");
        };
        assert_eq!((k.id, k.relation), (shared, relation));
        assert!(k.before.is_some() && k.after.is_some(), "{k:?}");
    }
    let name = w.bands[0].site_name.clone();
    // Both held on, well past five days.
    stride(&mut census, &mut w, first_taken + 4 * day);
    feel(&mut w, -0.5);
    let back = first_taken + 12 * day;
    stride(&mut census, &mut w, back - 1);
    let held = census.holding();
    assert!(held.daily <= WINDOW_DAYS as usize + 1, "{held:?}");
    assert!(
        held.hourly <= (WINDOW_DAYS * hf_sim::time::HOURS_PER_DAY) as usize + 1,
        "{held:?}"
    );
    for who in [victim, second] {
        let j = w.overworld.away.iter().position(|a| a.id == who).unwrap();
        let home = w.overworld.away.remove(j);
        w.agents.push(home);
        for s in w.overworld.sites.iter_mut() {
            s.captives.retain(|c| c.0 != who);
        }
        let at = census.last + 1;
        note_row(
            &mut census,
            &mut w,
            at,
            EventKind::Returned {
                agent: who,
                site: name.clone(),
            },
        );
    }
    feel(&mut w, 0.5);
    stride(&mut census, &mut w, back + (WINDOW_DAYS + 3) * day);
    assert_eq!(census.holding().active, 0, "{:?}", census.holding());
    // Daily sample ticks in [from, to).
    let samples = |from: u64, to: u64| {
        (0..=to / day)
            .map(|d| d * day + SAMPLE_AT)
            .filter(|t| (from..to).contains(t))
            .count() as u64
    };
    for (who, onset, end) in [
        (victim, first_taken, back),
        (second, second_taken, back + 1),
    ] {
        let c = census
            .crises
            .iter()
            .find(|c| matches!(c.what, What::Capture { who: x, .. } if x == who))
            .expect("entered");
        assert!(matches!(c.end, End::Row { tick, .. } if tick == end));
        for (span, expected, mood) in [
            (Span::Before, WINDOW_DAYS, 0.125),
            (Span::During, samples(onset, end), -0.5),
            (Span::LastDay, 1, -0.5),
            (Span::After, WINDOW_DAYS, 0.5),
        ] {
            let s = census.window(c, span).unwrap();
            assert!(s.whole, "{span:?} {s:?}");
            assert_eq!((s.samples, s.expected), (expected, expected), "{span:?}");
            assert_eq!(s.readings as u64, expected, "the shared kin: {span:?}");
            assert_eq!(s.missing, Some(0), "{span:?}");
            assert_eq!(s.mood, Some(mood), "{span:?}");
        }
        // Only what its own windows need.
        assert_eq!(
            census.kin_samples(c) as u64,
            samples(onset - WINDOW_DAYS * day, end + WINDOW_DAYS * day)
        );
    }
}

/// OST-513: a long quiet history leaves no more held than a short one, and what begins after it
/// still has its whole prehistory.
#[test]
fn the_crisis_census_holds_a_bounded_prehistory_through_long_quiet() {
    use crisis_census::{pre_tick, Census, Span, WINDOW_DAYS};
    let day = TICKS_PER_DAY;
    let window = WINDOW_DAYS * day;
    let hours = hf_sim::time::HOURS_PER_DAY;
    let mut w = quiet();
    let mut census = Census::attach(&w);
    for n in 1..=4u64 {
        let to = census.attached + n * (window + day);
        stride(&mut census, &mut w, to);
        let held = census.holding();
        assert_eq!((held.rows, held.active), (0, 0));
        assert!(held.daily <= WINDOW_DAYS as usize + 1, "{held:?}");
        assert_eq!(held.hourly, (WINDOW_DAYS * hours) as usize + 1);
    }
    // Rows that begin and end nothing are not remembered.
    let someone = w.agents[0].id;
    let at = census.last + 1;
    note_row(
        &mut census,
        &mut w,
        at,
        EventKind::Born {
            agent: someone,
            mother: someone,
            father: None,
        },
    );
    assert_eq!(census.holding().rows, 0);
    let tile = w.communities[0].home;
    let onset = census.last + 1;
    w.flooded.insert(tile);
    note_row(&mut census, &mut w, onset, EventKind::Flooded { tiles: 1 });
    let end = onset + day;
    stride(&mut census, &mut w, end - 1);
    w.flooded.clear();
    note_row(&mut census, &mut w, end, EventKind::Receded);
    stride(&mut census, &mut w, end + window - 2);
    assert_eq!(census.holding().active, 1, "its after window is still open");
    stride(&mut census, &mut w, end + window - 1);
    assert_eq!(census.holding().active, 0);
    let spans = [Span::Before, Span::During, Span::LastDay, Span::After];
    let figures = spans.map(|span| census.window(&census.crises[0], span).unwrap());
    for s in &figures {
        assert!(s.whole, "{s:?}");
        assert_eq!(s.samples, s.expected, "{s:?}");
    }
    // Retired: watching on changes none of its figures.
    stride(&mut census, &mut w, end + 2 * window);
    for (span, was) in spans.into_iter().zip(&figures) {
        let now = census.window(&census.crises[0], span);
        assert_eq!(now.as_ref(), Some(was), "{span:?}");
    }
    // A row noted ten days late reaches back past what is held: short, and said to be.
    let late = census.last + 1;
    w.meta.tick = late;
    let pre = pre_tick(&w);
    w.events.push(
        late - 2 * window,
        None,
        hf_sim::events::Severity::Major,
        EventKind::Flooded { tiles: 1 },
    );
    let rows = w.events.drain();
    w.flooded.insert(tile);
    census.note(&pre, &w, &rows);
    let c = census.crises.last().unwrap();
    let s = census.window(c, Span::Before).unwrap();
    assert_eq!(s.ticks, s.length, "every tick of it was observed");
    assert!(s.samples < s.expected, "{s:?}");
    assert!(!s.whole, "{s:?}");
}

/// OST-119 (#36): a town whose hosts the valley drives off three times in a year sets its
/// grudge aside, on record, and sends no host for forty days, however aggrieved it is.
#[test]
fn a_beaten_town_sets_its_grudge_aside() {
    use hf_sim::threat::{BandState, GRUDGE_HOST, GRUDGE_SET_ASIDE_DAYS};
    let (mut w, site) = aggrieved(3);
    let first = w.meta.tick;
    let mut seen = Vec::new();
    for n in 0..3 {
        let s = w.overworld.sites.iter_mut().find(|s| s.id == site).unwrap();
        s.grudge = GRUDGE_HOST;
        s.last_band = 0;
        let k = until_host(&mut w, 12).unwrap_or_else(|| panic!("host {n}"));
        assert_eq!(w.bands[k].site, site);
        // Camped, and half of them or more already lost: driven off.
        w.bands[k].state = BandState::Camped(w.meta.tick);
        w.bands[k].lost = w.bands[k].size;
        seen.extend(until_leaving(&mut w, k));
        // Home again: off the map, and the band is gone at its next step.
        for m in w.bands[k].members.clone() {
            if let Some(i) = w.agents.iter().position(|a| a.id == m && a.alive) {
                hf_sim::systems::society::leave_valley(&mut w, i);
            }
        }
        for _ in 0..TICKS_PER_DAY {
            if !w.bands.iter().any(|b| b.site == site) {
                break;
            }
            w.step();
            seen.extend(w.last_events.iter().map(|e| e.kind.clone()));
        }
        assert!(!w.bands.iter().any(|b| b.site == site), "host {n} gone");
    }
    // The next morning they think better of it.
    for _ in 0..2 * TICKS_PER_DAY {
        w.step();
        seen.extend(w.last_events.iter().map(|e| e.kind.clone()));
        if seen
            .iter()
            .any(|e| matches!(e, EventKind::GrudgeSetAside { .. }))
        {
            break;
        }
    }
    assert!(
        w.meta.tick - first < hf_sim::time::TICKS_PER_YEAR,
        "staged within a year"
    );
    let set: Vec<&EventKind> = seen
        .iter()
        .filter(|e| matches!(e, EventKind::GrudgeSetAside { .. }))
        .collect();
    let ends: Vec<&EventKind> = seen
        .iter()
        .filter(|e| matches!(e, EventKind::Routed { .. } | EventKind::SiegeLifted { .. }))
        .collect();
    assert_eq!(set.len(), 1, "one set aside after {ends:?}");
    let s = w.overworld.sites.iter().find(|s| s.id == site).unwrap();
    assert_eq!(s.grudge, 0);
    let until = s.grudge_set_aside_until;
    let forty = GRUDGE_SET_ASIDE_DAYS * TICKS_PER_DAY;
    assert!(until > w.meta.tick + forty - TICKS_PER_DAY && until <= w.meta.tick + forty);
    let ev = hf_sim::events::Event {
        id: hf_sim::ids::EventId(0),
        tick: w.meta.tick,
        at: None,
        severity: hf_sim::events::Severity::Major,
        kind: set[0].clone(),
    };
    let text = hf_sim::view::narrate::line(&w, &ev);
    assert!(
        text.ends_with("has had enough of the region's spears, for now."),
        "{text}"
    );
    // Forty mornings with every cause for a host, and none comes; nor is it set aside again.
    // (Each morning's roll is driven by hand: `threat::step` at the hour `sites_daily` runs.)
    let morning = 5 * hf_sim::time::TICKS_PER_HOUR + 17;
    let mut day = w.meta.tick / TICKS_PER_DAY + 1;
    let mut host_after = None;
    while host_after.is_none() && day * TICKS_PER_DAY < until + 20 * TICKS_PER_DAY {
        let s = w.overworld.sites.iter_mut().find(|s| s.id == site).unwrap();
        s.grudge = GRUDGE_HOST;
        w.meta.tick = day * TICKS_PER_DAY + morning;
        hf_sim::threat::step(&mut w);
        let host = w.bands.iter().any(|b| b.site == site && b.host);
        if w.meta.tick < until {
            assert!(
                !host,
                "a host on day {} of the forty",
                (w.meta.tick + forty - until) / TICKS_PER_DAY
            );
        } else if host {
            host_after = Some(day);
        }
        assert!(!w
            .events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::GrudgeSetAside { .. })));
        day += 1;
    }
    // Once the forty days are out, the grudge sends a host again.
    assert!(host_after.is_some(), "a host after the forty days");
}

/// #37 staging: the valley two days in, its people leaning one way, a place with a grudge.
fn tribute_stage(peaceable: bool) -> (World, u32) {
    use hf_sim::mind::beliefs::{Source, Topic};
    let mut w = World::opening_world(3);
    w.meta.autoplan = true;
    for _ in 0..2 * TICKS_PER_DAY {
        w.step();
    }
    let site = w.overworld.sites.iter().find(|s| s.people > 0).unwrap().id;
    let tick = w.meta.tick;
    let c = hf_sim::threat::target(&w).expect("a community");
    let (cid, home) = (c.id, c.home);
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        let stance = if peaceable { -0.8 } else { 0.8 };
        a.beliefs
            .hold(Topic::Violence, stance, 0.9, Source::Person(a.id), tick);
    }
    w.drop_item(hf_sim::items::ItemKind::Meal, 400, home);
    w.overworld
        .sites
        .iter_mut()
        .find(|s| s.id == site)
        .unwrap()
        .grudge = 5;
    (w, site)
}

fn grudge(w: &World, site: u32) -> u32 {
    w.overworld
        .sites
        .iter()
        .find(|s| s.id == site)
        .unwrap()
        .grudge
}

fn told(w: &World, tick0: u64) -> Vec<EventKind> {
    w.events
        .pending
        .iter()
        .chain(w.last_events.iter())
        .filter(|e| e.tick >= tick0)
        .map(|e| e.kind.clone())
        .collect()
}

/// The scene of `tribute_stage` with an envoy just sent, on the first of eight tries whose answer
/// is `pays`. Paying is a seeded check, not a certainty: this finds a day when the roll falls that
/// way, by playing a copy to the end.
fn envoy_whose_answer_is(peaceable: bool, pays: bool) -> (World, u32) {
    (0..8)
        .find_map(|k| {
            let (mut w, site) = tribute_stage(peaceable);
            for _ in 0..k * TICKS_PER_DAY / 3 {
                w.step();
            }
            hf_sim::tribute::send(&mut w, site);
            let mut probe = w.clone();
            let t0 = probe.meta.tick;
            for _ in 0..8 * TICKS_PER_DAY {
                probe.step();
                for e in told(&probe, t0) {
                    match e {
                        EventKind::TributePaid { .. } => return pays.then_some((w, site)),
                        EventKind::TributeRefused { .. } => return (!pays).then_some((w, site)),
                        _ => {}
                    }
                }
            }
            None
        })
        .unwrap_or_else(|| panic!("in eight tries no answer was: pays {pays}"))
}

#[test]
fn a_demand_arrives_on_foot_and_a_payment_is_carried_out() {
    let (mut w, site) = envoy_whose_answer_is(true, true);
    let envoy = w.heralds[0].agent;
    let t0 = w.meta.tick;
    let (mut asked, mut paid_carried, mut gone) = (None, false, false);
    for _ in 0..8 * TICKS_PER_DAY {
        w.step();
        for k in told(&w, w.meta.tick) {
            if matches!(k, EventKind::TributeDemanded { .. }) && asked.is_none() {
                asked = Some(w.meta.tick);
            }
        }
        if !paid_carried {
            paid_carried = w.items.iter().any(|it| {
                it.place == hf_sim::items::ItemPlace::Carried(envoy)
                    && it.kind.is_food()
                    && it.count >= 4
            });
        }
        if w.heralds.is_empty() {
            gone = true;
            break;
        }
        assert_eq!(
            grudge(&w, site),
            5,
            "nothing is settled until the envoy is home"
        );
    }
    assert!(gone, "the envoy gets home");
    assert!(
        asked.is_some_and(|t| t > t0),
        "the demand arrived by walking"
    );
    assert!(paid_carried, "the food was in the envoy's hands");
    assert_eq!(grudge(&w, site), 0, "paid: the grudge is let go");
    assert!(w
        .agents
        .iter()
        .find(|a| a.id == envoy)
        .is_some_and(|a| !a.alive));
}

#[test]
fn a_demand_is_refused_by_a_valley_that_holds_force() {
    let (mut w, site) = envoy_whose_answer_is(false, false);
    let envoy = w.heralds[0].agent;
    let mut fought = false;
    for _ in 0..8 * TICKS_PER_DAY {
        w.step();
        fought |= w
            .last_events
            .iter()
            .any(|e| matches!(&e.kind, EventKind::Fought { a, b } if *a == envoy || *b == envoy));
        if w.heralds.is_empty() {
            break;
        }
    }
    assert!(
        !fought,
        "settlers who hold that a fist settles things still do not set on a lone envoy"
    );
    assert!(w.heralds.is_empty());
    assert_eq!(grudge(&w, site), 7, "refused: the grudge grows");
    assert!(!w
        .items
        .iter()
        .any(|it| it.place == hf_sim::items::ItemPlace::Carried(envoy)));
}

/// Paying is weighed, not certain: someone who holds against violence, with stores far past the
/// price, still says no some of the time.
#[test]
fn a_peaceable_valley_with_full_stores_does_not_always_pay() {
    let (mut w, site) = envoy_whose_answer_is(true, false);
    for _ in 0..8 * TICKS_PER_DAY {
        w.step();
        if w.heralds.is_empty() {
            break;
        }
    }
    assert_eq!(grudge(&w, site), 7, "refused: the grudge grows");
}

#[test]
fn an_envoy_lost_on_the_road_brings_no_demand() {
    let (mut w, site) = tribute_stage(true);
    hf_sim::tribute::send(&mut w, site);
    let envoy = w.heralds[0].agent;
    w.agents.iter_mut().find(|a| a.id == envoy).unwrap().alive = false;
    let t0 = w.meta.tick;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    assert!(w.heralds.is_empty());
    assert!(!told(&w, t0).iter().any(|k| matches!(
        k,
        EventKind::TributeDemanded { .. }
            | EventKind::TributePaid { .. }
            | EventKind::TributeRefused { .. }
    )));
}

/// #37 end to end: a place beaten three times in a year, left to the daily roll, sends an
/// envoy on some day; the demand is answered at the valley and the answer gets home.
#[test]
fn three_defeats_can_send_an_envoy_who_comes_home_with_the_answer() {
    let (mut w, site) = tribute_stage(true);
    let home = hf_sim::threat::target(&w).unwrap().home;
    // Whether they pay is a check, so an envoy may be refused: every answer must get home as it
    // was given, and one of the first eight must be a payment.
    let mut paid = false;
    for _ in 0..8 {
        let mut sent = false;
        for _ in 0..40 {
            {
                let tick = w.meta.tick;
                let s = w.overworld.sites.iter_mut().find(|s| s.id == site).unwrap();
                s.grudge = 5;
                s.grudge_set_aside_until = 0;
                s.beaten = vec![tick, tick, tick];
            }
            for _ in 0..TICKS_PER_DAY {
                w.step();
                if !w.heralds.is_empty() {
                    sent = true;
                    break;
                }
            }
            if sent {
                break;
            }
        }
        assert!(sent, "on some day in forty, the roll sends an envoy");
        w.drop_item(hf_sim::items::ItemKind::Meal, 400, home);
        let (t0, before) = (w.meta.tick, grudge(&w, site));
        let mut seen = Vec::new();
        for _ in 0..8 * TICKS_PER_DAY {
            w.step();
            seen.extend(told(&w, w.meta.tick));
            if w.heralds.is_empty() {
                break;
            }
        }
        assert!(w.heralds.is_empty(), "the envoy gets home");
        assert!(seen
            .iter()
            .any(|k| matches!(k, EventKind::TributeDemanded { .. })));
        paid = seen
            .iter()
            .any(|k| matches!(k, EventKind::TributePaid { .. }));
        let refused = seen
            .iter()
            .any(|k| matches!(k, EventKind::TributeRefused { .. }));
        assert!(paid != refused, "one answer, not both and not none");
        let s = w.overworld.sites.iter().find(|s| s.id == site).unwrap();
        if paid {
            assert_eq!(s.grudge, 0, "paid: the grudge is let go");
            // Two years of twenty days each (#37), counted from when the envoy is home.
            let two_years = 2 * hf_sim::time::TICKS_PER_YEAR;
            assert!(s.grudge_set_aside_until > t0 + two_years);
            assert!(s.grudge_set_aside_until <= w.meta.tick + two_years);
            break;
        }
        assert_eq!(s.grudge, before + 2, "refused: the grudge grows");
    }
    assert!(
        paid,
        "a peaceable leader with full stores pays one of eight"
    );
}

/// Review of #1993: an envoy who gives up the errand, with nobody asked, goes home as no answer:
/// the place's grudge is not raised and no refusal is recorded.
#[test]
fn an_envoy_who_gives_up_unanswered_leaves_the_grudge_as_it_was() {
    let (mut w, site) = tribute_stage(true);
    hf_sim::tribute::send(&mut w, site);
    let t0 = w.meta.tick;
    // Eight days walking and nobody spoken to.
    w.heralds[0].since = t0.saturating_sub(9 * TICKS_PER_DAY);
    let mut seen = Vec::new();
    for _ in 0..8 * TICKS_PER_DAY {
        w.step();
        seen.extend(told(&w, t0));
        if w.heralds.is_empty() {
            break;
        }
    }
    assert!(w.heralds.is_empty(), "the envoy gets home");
    assert_eq!(
        grudge(&w, site),
        5,
        "nobody was asked: the grudge is as it was"
    );
    assert!(!seen.iter().any(|k| matches!(
        k,
        EventKind::TributeDemanded { .. }
            | EventKind::TributePaid { .. }
            | EventKind::TributeRefused { .. }
    )));
}

/// Review of #1993: a place waiting for an answer to its demand sends no band meanwhile. The
/// valley sleeps so the envoy waits, and the place's grudge is deep enough to send a host on any
/// day the daily roll allows it. If something wakes the one they came to see (a flood, a cry) and
/// the envoy is answered, the place sends another: what counts is the days spent waiting.
#[test]
fn a_place_waiting_for_an_answer_sends_no_band() {
    use hf_sim::mind::Activity;
    let (mut w, site) = tribute_stage(true);
    for _ in 0..3 * TICKS_PER_DAY {
        w.step();
    }
    let mut waited = 0;
    for _ in 0..20 * TICKS_PER_DAY {
        let tick = w.meta.tick;
        if w.heralds.is_empty() {
            hf_sim::tribute::send(&mut w, site);
        }
        let envoy = w.heralds[0].agent;
        w.heralds[0].since = tick;
        for a in w.agents.iter_mut().filter(|a| a.alive) {
            a.needs.hunger = 1.0;
            a.needs.thirst = 1.0;
            a.needs.rest = 1.0;
            if a.id != envoy {
                a.activity = Activity::Sleeping {
                    bed: None,
                    until: tick + 1000,
                };
            }
        }
        {
            let s = w.overworld.sites.iter_mut().find(|s| s.id == site).unwrap();
            s.grudge = 9;
            s.grudge_set_aside_until = 0;
            s.last_band = 0;
        }
        w.step();
        // An envoy lost or home in this very step no longer holds the place back.
        if w.heralds.is_empty() {
            w.bands.retain(|b| b.site != site);
            continue;
        }
        waited += 1;
        assert!(
            !w.bands.iter().any(|b| b.site == site),
            "a band set out while the envoy was waiting for an answer"
        );
        if waited >= 10 * TICKS_PER_DAY {
            break;
        }
    }
    // The test has power only if the place waited through several rolls of the daily dice.
    assert!(
        waited >= 10 * TICKS_PER_DAY,
        "an envoy was waiting for only {waited} ticks"
    );
}

/// Review of #1993: an envoy does not bargain with someone asleep; they wait until they wake.
#[test]
fn an_envoy_waits_until_the_one_they_came_to_speak_to_is_awake() {
    use hf_sim::mind::Activity;
    let (mut w, site) = tribute_stage(true);
    hf_sim::tribute::send(&mut w, site);
    let t0 = w.meta.tick;
    let envoy = w.heralds[0].agent;
    let mut asked_asleep = false;
    for _ in 0..TICKS_PER_DAY {
        let tick = w.meta.tick;
        for a in w.agents.iter_mut().filter(|a| a.alive && a.id != envoy) {
            a.needs.hunger = 1.0;
            a.needs.thirst = 1.0;
            a.activity = Activity::Sleeping {
                bed: None,
                until: tick + 1000,
            };
        }
        w.step();
        asked_asleep |= told(&w, t0)
            .iter()
            .any(|k| matches!(k, EventKind::TributeDemanded { .. }));
    }
    assert!(!asked_asleep, "the demand was made to someone asleep");
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
        if told(&w, t0)
            .iter()
            .any(|k| matches!(k, EventKind::TributeDemanded { .. }))
        {
            return;
        }
    }
    panic!("the demand was never made once they woke");
}

/// W602: sending a demand is a check with modifiers. A starving place that was beaten hard and
/// holds a long grudge is far likelier to send than a fed one just beaten the least that counts.
#[test]
fn a_starving_place_is_likelier_to_send_a_demand_than_a_fed_one() {
    let w = World::opening_world(3);
    let mut base = w
        .overworld
        .sites
        .iter()
        .find(|s| s.people > 0)
        .unwrap()
        .clone();
    base.beaten = vec![1, 2, 3];
    base.grudge = 0;
    base.hungry_days = 0;
    base.food = base.people as f32 * 12.0;
    let fed = hf_sim::tribute::send_chance(&base);
    let mut starving = base.clone();
    starving.food = -(starving.people as f32);
    starving.hungry_days = 8;
    starving.grudge = 8;
    starving.beaten = vec![1, 2, 3, 4, 5, 6];
    let hard = hf_sim::tribute::send_chance(&starving);
    assert!(hard > 2.0 * fed, "starving {hard} against fed {fed}");
    assert!(fed > 0.0 && hard < 1.0, "never none and never certain");
    // One input at a time moves it the right way.
    for (name, tweak) in [
        ("hunger", {
            let mut s = base.clone();
            s.hungry_days = 6;
            s
        }),
        ("grudge", {
            let mut s = base.clone();
            s.grudge = 8;
            s
        }),
        ("losses", {
            let mut s = base.clone();
            s.beaten = vec![1, 2, 3, 4, 5];
            s
        }),
    ] {
        assert!(
            hf_sim::tribute::send_chance(&tweak) > fed,
            "{name} should raise it"
        );
    }
}

/// W602: paying is a check with modifiers, both ends staged: a frightened leader with full stores
/// is likelier to pay than a bold one with empty stores; nothing to pay with is no chance; and
/// the same inputs always give the same chance (no hidden dice in the weighing).
#[test]
fn paying_weighs_the_leader_the_stores_and_the_fear() {
    use hf_sim::tribute::pay_chance;
    let price = 40;
    let frightened_full = pay_chance(4 * price, price, -0.8, 0.9, -0.5);
    let bold_empty = pay_chance(price, price, 0.8, 0.0, 0.5);
    assert!(frightened_full > 0.7, "{frightened_full}");
    assert!(bold_empty < 0.2, "{bold_empty}");
    assert_eq!(pay_chance(price - 1, price, -0.8, 0.9, -0.5), 0.0);
    assert_eq!(pay_chance(100, 0, -0.8, 0.9, -0.5), 0.0);
    // One input at a time.
    let mid = pay_chance(2 * price, price, 0.0, 0.3, 0.0);
    assert!(pay_chance(2 * price, price, -0.6, 0.3, 0.0) > mid, "lean");
    assert!(pay_chance(3 * price, price, 0.0, 0.3, 0.0) > mid, "stores");
    assert!(pay_chance(2 * price, price, 0.0, 0.9, 0.0) > mid, "fear");
    assert!(pay_chance(2 * price, price, 0.0, 0.3, -0.6) > mid, "others");
    assert_eq!(mid, pay_chance(2 * price, price, 0.0, 0.3, 0.0));
}

/// What the leader fears is what the settlement has seen of that place's people. The place's own
/// grudge is not known to anybody here, so it changes nothing.
#[test]
fn the_leader_fears_what_the_settlement_has_seen_and_not_a_hidden_grudge() {
    use hf_sim::tribute::fear_of;
    let (mut w, site) = tribute_stage(true);
    let cid = hf_sim::threat::target(&w).unwrap().id;
    let set = |w: &mut World, seen: Option<(u32, bool, u64)>| {
        let tick = w.meta.tick;
        let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        c.known_others.retain(|k| k.site != site);
        if let Some((most, armed, days_ago)) = seen {
            c.known_others.push(hf_sim::known::KnownOther {
                site,
                name: "a place".into(),
                first_seen: 0,
                last_seen: tick - days_ago * TICKS_PER_DAY,
                most,
                armed,
                from: hf_sim::expedition::Edge::North,
            });
        }
    };
    // Late enough that a sighting can be two years old.
    w.meta.tick += 60 * TICKS_PER_DAY;
    set(&mut w, None);
    for g in [0, 5, 10] {
        w.overworld
            .sites
            .iter_mut()
            .find(|s| s.id == site)
            .unwrap()
            .grudge = g;
        assert_eq!(fear_of(&w, cid, site), 0.0, "nobody has seen them: {g}");
    }
    let mut fear = |seen| {
        set(&mut w, Some(seen));
        fear_of(&w, cid, site)
    };
    let host = fear((100, true, 1));
    assert!(host > 0.9 && host <= 1.0, "an armed host yesterday: {host}");
    assert!(fear((1, true, 1)) < host, "one of them is less than a host");
    assert!(fear((100, false, 1)) < host, "unarmed is less than armed");
    assert!(fear((100, true, 20)) < host, "a year ago is less than now");
    assert_eq!(fear((100, true, 41)), 0.0, "two years on, nothing is left");
}

/// OST-502: in a settled, contented territory, a staged capture of a partner leaves the survivor
/// with `Taken` about them and pulls the survivor's mood at least 0.4 below both their own
/// pre-capture mood and the rest of the territory within a day.
///
/// Whether the territory is contented at day twelve depends on how the twelve days went, so the
/// scene stages it: everyone in the community lets go of their bad thoughts and is given one
/// glad day (`Wedding`) before the partner is picked, and the partner is picked by the precondition's own yardstick. It runs on
/// seeds 1 to 4, fixed in advance. Each world asserts the precondition (a partner above 0.2 and
/// within 0.15 of the territory mean) and the 0.4 drag unchanged; none is skipped.
#[test]
fn a_capture_drags_a_partners_mood_below_the_valley_within_a_day() {
    std::thread::scope(|sc| {
        let runs: Vec<_> = [1u64, 2, 3, 4]
            .into_iter()
            .map(|seed| sc.spawn(move || a_capture_drags_a_partner_down_in_world(seed)))
            .collect();
        for run in runs {
            run.join().unwrap();
        }
    });
}

fn who(w: &World, id: hf_sim::ids::AgentId) -> &hf_sim::agents::Agent {
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == id)
        .expect("the partner is at home or away, not gone")
}

fn a_capture_drags_a_partner_down_in_world(seed: u64) {
    use hf_sim::items::ItemKind;
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    let home = w.communities[0].home;
    w.drop_item(ItemKind::Meal, 500, home);
    w.run(12 * TICKS_PER_DAY);
    // A contented territory, staged: everyone in the community lets go of the troubles of the twelve
    // days (nights slept rough, hunger, quarrels), has one glad day behind them, and an hour
    // passes for the moods to settle. The territory's own twelve days no longer decide whether the
    // scene starts contented.
    let now = w.meta.tick;
    for a in w
        .agents
        .iter_mut()
        .filter(|a| a.alive && a.community.is_some())
    {
        a.thoughts.list.retain(|t| t.kind.shape().0 >= 0.0);
        a.thoughts.add(ThoughtKind::Wedding, now, None);
    }
    w.run(TICKS_PER_HOUR);
    let noon = w.meta.tick - w.meta.tick % TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.tick = noon;
    let valley_mean = |w: &World, victim, partner| {
        let others: Vec<f32> = w
            .agents
            .iter()
            .filter(|a| a.alive && a.community.is_some() && a.id != victim && a.id != partner)
            .map(|a| a.mood)
            .collect();
        others.iter().sum::<f32>() / others.len() as f32
    };
    let grown: Vec<usize> = (0..w.agents.len())
        .filter(|&j| {
            let a = &w.agents[j];
            a.alive && a.community.is_some() && a.band.is_none() && !a.is_child(noon)
        })
        .collect();
    // The partner is a contented one (above 0.2), the nearest of them to the territory's mean as the
    // precondition below takes it: everyone's, children too.
    let nobody = hf_sim::ids::AgentId(u32::MAX);
    let mean_all = valley_mean(&w, nobody, nobody);
    let pi = *grown
        .iter()
        .filter(|&&j| w.agents[j].mood > 0.2)
        .min_by(|&&x, &&y| {
            (w.agents[x].mood - mean_all)
                .abs()
                .total_cmp(&(w.agents[y].mood - mean_all).abs())
        })
        .expect("someone contented");
    let vi = *grown.iter().find(|&&j| j != pi).unwrap();
    let victim = w.agents[vi].id;
    let partner = w.agents[pi].id;
    for a in w.agents.iter_mut() {
        if a.partner == Some(victim) || a.partner == Some(partner) {
            a.partner = None;
        }
    }
    w.agents[vi].partner = Some(partner);
    w.agents[pi].partner = Some(victim);

    // A host camped beside open ground, one raider standing over the downed victim.
    let spot = (4..40)
        .map(|d| w.grid.surface(home.x + d, home.y))
        .find(|&p| {
            w.grid.walkable(p)
                && !hf_sim::systems::settlement::in_walls(&w, p)
                && !hf_sim::systems::hazards::indoors(&w, p)
        })
        .expect("open ground outside the houses");
    let camp = w.grid.surface(spot.x + 2, spot.y);
    let (site_id, site_name) = w
        .overworld
        .sites
        .iter()
        .find(|s| s.people > 0)
        .map(|s| (s.id, s.name.clone()))
        .unwrap();
    let raider = w.spawn_agent(hf_sim::agents::Species::Person, camp);
    let ri = w.agents.iter().position(|a| a.id == raider).unwrap();
    w.agents[ri].band = Some(1);
    w.bands.push(hf_sim::threat::Band {
        id: 1,
        site: site_id,
        site_name,
        members: vec![raider],
        size: 4,
        camp,
        state: hf_sim::threat::BandState::Camped(noon),
        formed: noon,
        want: 32,
        taken: 0,
        lost: 0,
        sighted: true,
        welcomed: false,
        pursuits: Vec::new(),
        raiders: Vec::new(),
        envoys: Vec::new(),
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: Vec::new(),
        host: true,
        captives: Vec::new(),
        rations: Vec::new(),
        heard: Vec::new(),
    });
    let k = w.bands.len() - 1;
    w.agents[vi].pos = spot;
    w.agents[ri].pos = spot;
    // The partner is awake and sees it from a little way off: kin feel a capture they know of.
    let lookout = (-7..=7)
        .flat_map(|dx| (-7..=7).map(move |dy| (dx, dy)))
        .filter(|&(dx, dy): &(i32, i32)| dx.abs().max(dy.abs()) >= 4)
        .map(|(dx, dy)| w.grid.surface(spot.x + dx, spot.y + dy))
        .find(|&p| {
            p.z == spot.z
                && w.grid.walkable(p)
                && p.dist(spot) <= hf_sim::accounts::WITNESS_WITHIN
                && hf_sim::mind::perception::line_of_sight(&w.grid, p, spot)
        })
        .expect("a place to see it from");
    w.agents[pi].pos = lookout;
    w.agents[pi].activity = hf_sim::mind::Activity::Idle;
    hf_sim::systems::health::wound(
        &mut w,
        vi,
        hf_sim::body::Part::LEG_L,
        hf_sim::body::WoundKind::Cut,
        0.7,
        0.0,
        "a test",
        None,
    );
    let partner_before = w.agents[pi].mood;
    let mean_before = valley_mean(&w, victim, partner);
    assert!(
        partner_before > 0.2 && (partner_before - mean_before).abs() < 0.15,
        "seed {seed}: the partner starts contented and typical of the valley: {partner_before} (valley {mean_before})"
    );
    for n in 0..24u64 {
        w.meta.tick = noon + n * 17;
        hf_sim::siege::besiege(&mut w, k, noon);
        if w.overworld.away.iter().any(|a| a.id == victim) {
            break;
        }
    }
    assert!(
        w.overworld.away.iter().any(|a| a.id == victim),
        "seed {seed}: carried off"
    );
    let e = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Captured { agent, .. } if agent == victim))
        .expect("captured row")
        .clone();
    w.last_events = vec![e];
    hf_sim::systems::strain::observe(&mut w);
    w.events.drain();
    // No second capture while we watch the territory for a day.
    w.bands[k].state = hf_sim::threat::BandState::Leaving;

    let pi = w.agents.iter().position(|a| a.id == partner).unwrap();
    assert_eq!(
        w.agents[pi].thoughts.about_of(ThoughtKind::Taken),
        Some(victim)
    );

    let mut worst_gap = 0.0_f32;
    let mut worst_drop = 0.0_f32;
    for _ in 0..24 {
        w.run(TICKS_PER_DAY / 24);
        // The partner may set out after the captive within the day (the carried-off rows):
        // they are then in the away list, still themselves and still grieving, so find them by
        // who they are, not by where they stand in the list.
        let a = who(&w, partner);
        worst_gap = worst_gap.max(valley_mean(&w, victim, partner) - a.mood);
        worst_drop = worst_drop.max(partner_before - a.mood);
    }
    let mood_after = who(&w, partner).mood;
    let mean_after = valley_mean(&w, victim, partner);
    assert!(
        worst_gap >= 0.4 && worst_drop >= 0.4,
        "seed {seed}: partner mood {partner_before} -> {mood_after} vs valley mean {mean_before} -> {mean_after} \
         a day on (worst gap {worst_gap}, worst drop {worst_drop})"
    );
    assert!(
        who(&w, partner)
            .thoughts
            .has_about(ThoughtKind::Taken, Some(victim), w.meta.tick),
        "seed {seed}: still grieved a day on"
    );
}

/// OST-502: when the captive is let go and `Returned` is observed, kin lose `Taken` and gain
/// `Relieved`, and the hourly upkeep does not bring `Taken` back.
#[test]
fn a_returned_captive_relieves_their_kin() {
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_HOUR;

    let (mut w, site) = aggrieved(3);
    let vi = w
        .agents
        .iter()
        .position(|a| a.alive && a.community.is_some())
        .unwrap();
    let who = w.agents[vi].id;
    let pi = (0..w.agents.len())
        .find(|&j| j != vi && w.agents[j].alive && w.agents[j].community.is_some())
        .unwrap();
    let partner = w.agents[pi].id;
    w.agents[vi].partner = Some(partner);
    w.agents[pi].partner = Some(who);
    let tick = w.meta.tick;
    w.agents[pi]
        .thoughts
        .add_about(ThoughtKind::Taken, Some(who), tick, None);
    let mut a = w.agents.remove(vi);
    a.caravan = None;
    w.overworld.away.push(a);
    for s in w.overworld.sites.iter_mut().filter(|s| s.id == site) {
        s.captives.push((who, tick - 9 * TICKS_PER_DAY));
    }
    let mut returned = None;
    for d in 0..30 {
        w.meta.tick = tick + d * TICKS_PER_DAY;
        hf_sim::siege::daily(&mut w);
        if let Some(row) = w
            .events
            .pending
            .iter()
            .find(|e| matches!(e.kind, EventKind::Returned { agent, .. } if agent == who))
            .cloned()
        {
            returned = Some(row);
            break;
        }
    }
    let row = returned.expect("let go within a month");
    let pi = w.agents.iter().position(|a| a.id == partner).unwrap();
    assert!(w.agents[pi].thoughts.has(ThoughtKind::Taken));
    w.last_events = vec![row];
    hf_sim::systems::strain::observe(&mut w);
    assert!(
        !w.agents[pi].thoughts.has(ThoughtKind::Taken),
        "Taken cleared"
    );
    assert!(w.agents[pi].thoughts.has(ThoughtKind::Relieved), "relieved");

    w.meta.tick = w.meta.tick - w.meta.tick % TICKS_PER_HOUR + 899;
    w.step();
    assert!(!w.agents[pi].thoughts.has(ThoughtKind::Taken));
    assert!(w.agents[pi].thoughts.has(ThoughtKind::Relieved));
}

/// OST-502: `Taken` is appended (old variants keep their indices) and no saved field is added;
/// a pre-`Taken` save mid-captivity loads, and kin who have word of the capture take it up.
#[test]
fn an_old_save_mid_captivity_loads_and_kin_take_up_the_loss() {
    use hf_sim::mind::ThoughtKind;
    use hf_sim::save::{decode, encode, snapshot::Snapshot};
    use hf_sim::time::TICKS_PER_HOUR;

    let old_thought = serde_json::json!({
        "kind": "SleptInBed",
        "weight": 0.1,
        "since": 10,
        "until": 20,
        "source": null,
    });
    let mut buf = Vec::new();
    let mut ser = rmp_serde::Serializer::new(&mut buf).with_struct_map();
    serde::Serialize::serialize(&old_thought, &mut ser).unwrap();
    let t: hf_sim::mind::thoughts::Thought = rmp_serde::from_slice(&buf).unwrap();
    assert_eq!(t.kind, ThoughtKind::SleptInBed);
    assert_eq!(t.about, None);

    let (mut w, site) = aggrieved(3);
    let vi = w
        .agents
        .iter()
        .position(|a| a.alive && a.community.is_some())
        .unwrap();
    let who = w.agents[vi].id;
    let pi = (0..w.agents.len())
        .find(|&j| j != vi && w.agents[j].alive && w.agents[j].community.is_some())
        .unwrap();
    let partner = w.agents[pi].id;
    w.agents[vi].partner = Some(partner);
    w.agents[pi].partner = Some(who);
    let tick = w.meta.tick;
    let a = w.agents.remove(vi);
    w.overworld.away.push(a);
    w.overworld
        .sites
        .iter_mut()
        .find(|s| s.id == site)
        .unwrap()
        .captives
        .push((who, tick));
    // The partner had word of it before the save; nobody else did.
    let at = w.agents.iter().find(|a| a.id == partner).unwrap().pos;
    let word = hf_sim::accounts::Account {
        death: hf_sim::ids::EventId(0),
        of: Some(who),
        at,
        said: hf_sim::accounts::Said::Taken,
        teller: None,
        how: hf_sim::accounts::How::Told,
        heard: tick,
        capture: None,
    };
    let pi = w.agents.iter().position(|a| a.id == partner).unwrap();
    w.agents[pi].accounts.push(word);
    for a in w.agents.iter_mut() {
        a.thoughts.drop_kind(ThoughtKind::Taken);
    }
    let bytes = encode(&Snapshot::capture(&w)).unwrap();
    let mut back = decode(&bytes).unwrap().restore();
    assert!(!back
        .agents
        .iter()
        .any(|a| a.thoughts.has(ThoughtKind::Taken)));

    let day = back.meta.tick / TICKS_PER_DAY + 1;
    back.meta.tick = day * TICKS_PER_DAY + 6 * TICKS_PER_HOUR + 899;
    back.step();
    let pi = back.agents.iter().position(|a| a.id == partner).unwrap();
    assert_eq!(
        back.agents[pi].thoughts.about_of(ThoughtKind::Taken),
        Some(who),
        "an old save mid-captivity takes up `Taken` within the hour"
    );
}

/// OST-502 test helper: `who` is moved off the map into `site`'s captives, those who saw it hold
/// an account, as `siege::carry_off` does, and `Captured` is observed at `at`.
fn observe_carry_off(
    w: &mut World,
    site: u32,
    who: hf_sim::ids::AgentId,
    at: hf_sim::ids::TilePos,
) {
    let tick = w.meta.tick;
    let ix = w.agents.iter().position(|a| a.id == who).unwrap();
    let mut a = w.agents.remove(ix);
    a.caravan = None;
    w.overworld.away.push(a);
    let name = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.id == site)
        .map(|s| {
            s.captives.push((who, tick));
            s.name.clone()
        })
        .unwrap();
    let eid = w.events.push(
        tick,
        Some(at),
        hf_sim::events::Severity::Major,
        EventKind::Captured {
            agent: who,
            site: name,
        },
    );
    hf_sim::accounts::saw_carried_off(w, who, at, eid);
    let row = w
        .events
        .pending
        .iter()
        .find(|e| e.id == eid)
        .unwrap()
        .clone();
    w.last_events = vec![row];
    hf_sim::systems::strain::observe(w);
}

/// OST-502 (rule 8): kin who neither saw the capture nor heard of it feel nothing and hold no
/// memory or aversion for the unseen camp. Once someone who saw it has told them, they feel it
/// within the hour, and the feed says the captive was carried off, not that they are dead.
#[test]
fn kin_who_neither_saw_nor_heard_feel_nothing_until_told() {
    use hf_sim::mind::{Activity, Subject, ThoughtKind};
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::opening_world(3);
    let home = w.communities[0].home;
    let grown: Vec<usize> = (0..w.agents.len())
        .filter(|&j| w.agents[j].community.is_some() && !w.agents[j].is_child(w.meta.tick))
        .collect();
    let [captive, kin, witness] = [0, 1, 2].map(|j| w.agents[grown[j]].id);
    w.agents[grown[0]].partner = Some(kin);
    w.agents[grown[1]].partner = Some(captive);
    let camp = w.grid.surface(home.x + 40, home.y);
    w.agents[grown[1]].pos = home;
    w.agents[grown[2]].pos = camp;
    w.agents[grown[2]].activity = Activity::Idle;
    let site = w.overworld.sites.iter().find(|s| s.people > 0).unwrap().id;
    let ix = |w: &World, id| w.agents.iter().position(|a| a.id == id).unwrap();
    let hourly = |w: &mut World| {
        w.meta.tick += TICKS_PER_HOUR - w.meta.tick % TICKS_PER_HOUR + 900;
        hf_sim::systems::strain::step(w);
    };
    observe_carry_off(&mut w, site, captive, camp);
    hf_sim::systems::feel::observe(&mut w);
    hourly(&mut w);

    let a = &w.agents[ix(&w, kin)];
    assert!(!a.thoughts.has(ThoughtKind::Taken), "nobody has told them");
    assert!(
        a.memories
            .short
            .iter()
            .all(|r| r.subject != Subject::Place(camp))
            && a.memories
                .long
                .iter()
                .all(|m| m.subject != Subject::Place(camp)),
        "no memory of an unseen camp"
    );
    assert_eq!(a.memories.aversion(camp, w.meta.tick, false), 0.0);

    let (t, l) = (ix(&w, witness), ix(&w, kin));
    assert!(hf_sim::accounts::break_news(&mut w, t, l), "told");
    let row = w.events.pending.last().unwrap().clone();
    let line = hf_sim::view::narrate::line(&w, &row);
    assert!(
        line.contains("was carried off") && !line.contains("dead"),
        "{line}"
    );
    hourly(&mut w);
    assert_eq!(
        w.agents[ix(&w, kin)].thoughts.about_of(ThoughtKind::Taken),
        Some(captive),
        "felt within the hour of being told"
    );
}

/// OST-502: a small child is told nothing of such things, and holds no account, but one who sees
/// their parent carried off feels it. The same child a long way off does not.
#[test]
fn a_child_who_sees_a_parent_carried_off_feels_it() {
    use hf_sim::mind::{Activity, ThoughtKind};

    for (near, felt) in [(true, true), (false, false)] {
        let mut w = World::opening_world(3);
        let home = w.communities[0].home;
        let grown: Vec<usize> = (0..w.agents.len())
            .filter(|&j| w.agents[j].community.is_some() && !w.agents[j].is_child(w.meta.tick))
            .collect();
        let (parent, child) = (w.agents[grown[0]].id, w.agents[grown[1]].id);
        let c = &mut w.agents[grown[1]];
        c.born = w.meta.tick as i64;
        c.mother = Some(parent);
        c.activity = Activity::Idle;
        c.pos = if near {
            home
        } else {
            w.grid.surface(home.x + 40, home.y)
        };
        assert!(w.agents[grown[1]].is_child(w.meta.tick));
        w.agents[grown[0]].children = vec![child];
        let site = w.overworld.sites.iter().find(|s| s.people > 0).unwrap().id;
        observe_carry_off(&mut w, site, parent, home);
        let a = w.agents.iter().find(|a| a.id == child).unwrap();
        assert!(a.accounts.is_empty());
        assert_eq!(a.thoughts.has(ThoughtKind::Taken), felt, "near {near}");
    }
}

/// OST-502: an account of an earlier capture is not word of a new one.
#[test]
fn word_of_an_earlier_capture_is_not_word_of_a_new_one() {
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::opening_world(3);
    let home = w.communities[0].home;
    let grown: Vec<usize> = (0..w.agents.len())
        .filter(|&j| w.agents[j].community.is_some() && !w.agents[j].is_child(w.meta.tick))
        .collect();
    let (captive, kin) = (w.agents[grown[0]].id, w.agents[grown[1]].id);
    w.agents[grown[0]].partner = Some(kin);
    w.agents[grown[1]].partner = Some(captive);
    w.agents[grown[1]].pos = home;
    let camp = w.grid.surface(home.x + 40, home.y);
    let before = w.meta.tick;
    w.agents[grown[1]].accounts.push(hf_sim::accounts::Account {
        death: hf_sim::ids::EventId(0),
        of: Some(captive),
        at: home,
        said: hf_sim::accounts::Said::Taken,
        teller: None,
        how: hf_sim::accounts::How::Saw,
        heard: before,
        capture: None,
    });
    w.meta.tick += TICKS_PER_DAY;
    let site = w.overworld.sites.iter().find(|s| s.people > 0).unwrap().id;
    observe_carry_off(&mut w, site, captive, camp);
    w.meta.tick += TICKS_PER_HOUR - w.meta.tick % TICKS_PER_HOUR + 900;
    hf_sim::systems::strain::step(&mut w);
    let a = w.agents.iter().find(|a| a.id == kin).unwrap();
    assert!(!a.thoughts.has(ThoughtKind::Taken));
}

/// OST-502: hourly upkeep of `Taken` keeps its shaped weight and expiry fresh without moving
/// `since`, across six or more hours and across a save/reload.
#[test]
fn taken_upkeep_preserves_onset_across_hours_and_reload() {
    use hf_sim::mind::ThoughtKind;
    use hf_sim::save::{decode, encode, snapshot::Snapshot};
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::opening_world(3);
    let home = w.communities[0].home;
    let grown: Vec<usize> = (0..w.agents.len())
        .filter(|&j| w.agents[j].community.is_some() && !w.agents[j].is_child(w.meta.tick))
        .collect();
    let (captive, kin) = (w.agents[grown[0]].id, w.agents[grown[1]].id);
    w.agents[grown[0]].partner = Some(kin);
    w.agents[grown[1]].partner = Some(captive);
    w.meta.tick = 10 * TICKS_PER_DAY + 8 * TICKS_PER_HOUR;
    let onset = w.meta.tick;
    // They see it.
    w.agents[grown[1]].pos = home;
    w.agents[grown[1]].activity = hf_sim::mind::Activity::Idle;
    let site = w.overworld.sites.iter().find(|s| s.people > 0).unwrap().id;
    observe_carry_off(&mut w, site, captive, home);
    let ki = w.agents.iter().position(|a| a.id == kin).unwrap();
    let held = w.agents[ki]
        .thoughts
        .list
        .iter()
        .find(|t| t.kind == ThoughtKind::Taken)
        .expect("Taken on capture");
    assert_eq!(held.about, Some(captive));
    assert_eq!(held.since, onset);

    for h in 1..=8u64 {
        if h == 4 {
            let bytes = encode(&Snapshot::capture(&w)).unwrap();
            w = decode(&bytes).unwrap().restore();
        }
        let target = onset + h * TICKS_PER_HOUR;
        w.meta.tick = target - target % TICKS_PER_HOUR + 899;
        w.step();
        let ki = w.agents.iter().position(|a| a.id == kin).unwrap();
        let t = *w.agents[ki]
            .thoughts
            .list
            .iter()
            .find(|t| t.kind == ThoughtKind::Taken)
            .expect("Taken still held");
        assert_eq!(t.since, onset, "hour {h}: onset must not move");
        assert_eq!(
            t.weight,
            ThoughtKind::Taken.shape().0,
            "hour {h}: shaped weight"
        );
        assert!(t.until > target + TICKS_PER_HOUR, "hour {h}: refreshed");
    }
}

/// OST-502: two captives held at once leave kin with two distinct `Taken` thoughts; returning
/// one clears only that captive's copy and leaves the other's intact.
#[test]
fn two_captives_keep_both_distresses_until_each_returns() {
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::opening_world(3);
    let home = w.communities[0].home;
    let grown: Vec<usize> = (0..w.agents.len())
        .filter(|&j| w.agents[j].community.is_some() && !w.agents[j].is_child(w.meta.tick))
        .collect();
    let (kin, first, second) = (
        w.agents[grown[0]].id,
        w.agents[grown[1]].id,
        w.agents[grown[2]].id,
    );
    w.agents[grown[0]].children = vec![first, second];
    w.agents[grown[1]].mother = Some(kin);
    w.agents[grown[2]].mother = Some(kin);
    let (site, site_name) = w
        .overworld
        .sites
        .iter()
        .find(|s| s.people > 0)
        .map(|s| (s.id, s.name.clone()))
        .unwrap();

    // They see both.
    w.agents[grown[0]].pos = home;
    w.agents[grown[0]].activity = hf_sim::mind::Activity::Idle;
    let t1 = w.meta.tick;
    observe_carry_off(&mut w, site, first, home);
    w.meta.tick = t1 + 2 * TICKS_PER_HOUR;
    let t2 = w.meta.tick;
    observe_carry_off(&mut w, site, second, home);

    let copies = |w: &World| -> Vec<(hf_sim::ids::AgentId, u64)> {
        let mut v: Vec<_> = w
            .agents
            .iter()
            .find(|a| a.id == kin)
            .unwrap()
            .thoughts
            .list
            .iter()
            .filter(|t| t.kind == ThoughtKind::Taken && t.live(w.meta.tick))
            .map(|t| (t.about.unwrap(), t.since))
            .collect();
        v.sort();
        v
    };
    let mut want = vec![(first, t1), (second, t2)];
    want.sort();
    assert_eq!(
        copies(&w),
        want,
        "one Taken per captive, with its own onset"
    );

    let next = t2 + TICKS_PER_HOUR;
    w.meta.tick = next - next % TICKS_PER_HOUR + 899;
    w.step();
    assert_eq!(copies(&w), want, "hourly upkeep keeps both copies");

    let back = w.overworld.away.iter().position(|a| a.id == first).unwrap();
    let mut a = w.overworld.away.remove(back);
    a.pos = home;
    w.agents.push(a);
    w.overworld
        .sites
        .iter_mut()
        .find(|s| s.id == site)
        .unwrap()
        .captives
        .retain(|(id, _)| *id != first);
    let tick = w.meta.tick;
    let eid = w.events.push(
        tick,
        Some(home),
        hf_sim::events::Severity::Major,
        EventKind::Returned {
            agent: first,
            site: site_name,
        },
    );
    let row = w
        .events
        .pending
        .iter()
        .find(|e| e.id == eid)
        .unwrap()
        .clone();
    w.last_events = vec![row];
    hf_sim::systems::strain::observe(&mut w);
    assert_eq!(
        copies(&w),
        vec![(second, t2)],
        "the second captive is still grieved after the first returns"
    );
}
