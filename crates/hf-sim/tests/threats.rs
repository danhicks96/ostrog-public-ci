//! Outside pressure (issue #47): a hungry place beyond the valley sends people; they camp, raid,
//! and leave for reasons the feed can name. Settlers answer by what they believe. Wolves in a
//! hungry time go for someone alone, and a beast that hurts someone gets a name.

use std::collections::BTreeSet;

use hf_sim::agents::Species;
use hf_sim::economy::live_counts;
use hf_sim::events::{Event, EventKind};
use hf_sim::ids::{EventId, ItemId, TilePos};
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::mind::Activity;
use hf_sim::systems::decide::{self, RETHINK_TICKS};
use hf_sim::threat::{Band, BandState};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

/// A hungry band member near camp with no known forage and reachable fresh water.
fn hungry_camped_member() -> World {
    let mut w = World::generate(868, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let camp = TilePos::new(30, 30, 2);
    let tick = 12 * TICKS_PER_HOUR;
    w.meta.tick = tick;
    for y in 20..25 {
        for x in 20..25 {
            w.grid.set(
                TilePos::new(x, y, 2),
                Tile {
                    material: Material::WATER,
                    shape: Shape::Floor,
                    flags: TileFlags(TileFlags::WATER),
                },
            );
        }
    }
    w.rebuild_caches();
    hf_sim::floods::survey(&mut w);
    let member = w.spawn_agent(Species::Person, camp.offset(0, 4, 0));
    let a = &mut w.agents[0];
    a.band = Some(1);
    a.needs.hunger = 0.25;
    a.needs.rest = 0.8;
    a.needs.thirst = 0.8;
    w.bands.push(Band {
        id: 1,
        site: 0,
        site_name: "the test band".into(),
        members: vec![member],
        size: 1,
        camp,
        state: BandState::Camped(tick),
        formed: tick,
        want: 6,
        taken: 0,
        lost: 0,
        sighted: false,
        welcomed: false,
        pursuits: vec![],
        raiders: vec![],
        rations: Vec::new(),
        envoys: vec![],
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: vec![],
        host: false,
        captives: vec![],
        heard: vec![],
    });
    w.ensure_nav();
    w
}

#[test]
fn a_camped_member_stops_searching_for_food_before_collapsing() {
    let mut w = hungry_camped_member();
    decide::step(&mut w);
    assert!(matches!(
        &w.agents[0].activity,
        Activity::Going { then, .. } if matches!(**then, Activity::Staying {why:hf_sim::mind::Stay::LookingAbout,..})
    ));

    // At the normal rethink point they are critically tired but have not collapsed yet.
    let elapsed = RETHINK_TICKS + 1;
    w.meta.tick += u64::from(elapsed);
    w.agents[0].activity_ticks = elapsed;
    w.agents[0].needs.rest = 0.04;
    decide::step(&mut w);
    assert!(
        matches!(w.agents[0].activity, Activity::Sleeping { bed: None, .. }),
        "should sleep before searching again, got {:?}",
        w.agents[0].activity
    );
}

#[test]
fn a_rested_camped_member_still_searches_for_food_at_night() {
    let mut w = hungry_camped_member();
    w.meta.tick = 23 * TICKS_PER_HOUR;
    decide::step(&mut w);
    assert!(matches!(
        &w.agents[0].activity,
        Activity::Going { then, .. } if matches!(**then, Activity::Staying {why:hf_sim::mind::Stay::LookingAbout,..})
    ));
}

#[test]
fn a_parched_camped_member_still_seeks_water_before_sleep() {
    let mut w = hungry_camped_member();
    w.agents[0].needs.rest = 0.04;
    w.agents[0].needs.thirst = 0.01;
    decide::step(&mut w);
    assert!(matches!(
        &w.agents[0].activity,
        Activity::Going { then, .. } if matches!(**then, Activity::Drinking { .. })
    ));
}

#[test]
fn an_exhausted_raider_or_leaver_does_not_take_a_camp_sleep_goal() {
    let mut raider = hungry_camped_member();
    raider.agents[0].needs.rest = 0.04;
    let member = raider.agents[0].id;
    raider.bands[0].raiders.push((member, ItemId(0)));
    decide::step(&mut raider);
    assert!(matches!(
        raider.agents[0].activity,
        Activity::Loitering { .. }
    ));

    let mut leaver = hungry_camped_member();
    leaver.agents[0].needs.rest = 0.04;
    leaver.bands[0].state = BandState::Leaving;
    decide::step(&mut leaver);
    assert!(matches!(
        leaver.agents[0].activity,
        Activity::Loitering { .. }
    ));
}

#[test]
fn a_starving_leaver_can_forage_known_food_beyond_the_band_camp() {
    use hf_sim::mind::knowledge::Known;
    use hf_sim::plants::{Plant, PlantKind};

    for (leaving, hunger, remembers, raiding, expected) in [
        (true, 0.01, true, false, true),
        (false, 0.01, true, false, false),
        (true, 0.25, true, false, false),
        (true, 0.01, false, false, false),
        (true, 0.01, true, true, false),
    ] {
        let mut w = hungry_camped_member();
        let bush = TilePos::new(58, 34, 2);
        w.plants
            .push(Plant::new(bush, PlantKind::BerryBush, 1.0, 1));
        let tick = w.meta.tick;
        let a = &mut w.agents[0];
        let member = a.id;
        a.leaving = leaving;
        a.needs.hunger = hunger;
        assert!(bush.dist(w.bands[0].camp) > 25);
        assert!(w.nav.as_ref().unwrap().reach(a.pos, bush));
        if remembers {
            a.knowledge.note(
                Known::FoodPlant(bush),
                bush,
                tick,
                PlantKind::BerryBush as u16,
            );
        }
        if raiding {
            w.bands[0].raiders.push((member, ItemId(0)));
        }
        decide::step(&mut w);
        assert_eq!(
            matches!(&w.agents[0].activity, Activity::Going { to, then }
                if *to == bush && matches!(**then, Activity::Foraging { plant, .. } if plant == bush)),
            expected,
            "leaving={leaving} hunger={hunger} remembers={remembers} raiding={raiding}: {:?}",
            w.agents[0].activity
        );
    }
}

/// An opened world four days in (past the grace after arrival), with one inhabited place beyond the valley gone hungry.
fn hungry_neighbour(seed: u64) -> World {
    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    // Under Hask, who leaves a hungry place hungry. Aun (the default) answers a starving
    // neighbour with a better harvest, and in summer it can recover before anyone sets out
    // (seed 19): that is the deity working, but these tests are about the band's arc.
    w.meta.engine = hf_sim::engine::Engine::Relentless;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("an inhabited place beyond the valley");
    s.food = -(s.people as f32) * 4.0;
    s.hungry_days = 3;
    w
}

fn hold_all(w: &mut World, views: &[(Topic, f32)]) {
    for a in w.agents.iter_mut().filter(|a| a.community.is_some()) {
        for (t, s) in views {
            a.beliefs.hold(*t, *s, 0.9, Source::Event(EventId(0)), 0);
        }
    }
}

fn is_band_event(e: &Event) -> bool {
    matches!(
        e.kind,
        EventKind::BandSetOut { .. }
            | EventKind::StrangersSighted { .. }
            | EventKind::Raided { .. }
            | EventKind::Welcomed { .. }
            | EventKind::BandLeft { .. }
            | EventKind::Fought { .. }
    ) || matches!(&e.kind, EventKind::Chose { what, .. } if what.contains("strangers"))
}

/// Run until the first band has gone home (or `days` pass); every band event with its feed line.
fn until_gone(w: &mut World, days: u64) -> Vec<(Event, String)> {
    until_gone_banded(w, days).0
}

/// `until_gone`, and everyone who was of a band at any step (bands are removed when they go).
fn until_gone_banded(
    w: &mut World,
    days: u64,
) -> (
    Vec<(Event, String)>,
    std::collections::BTreeSet<hf_sim::ids::AgentId>,
) {
    let mut log = Vec::new();
    let mut banded = std::collections::BTreeSet::new();
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        for b in &w.bands {
            banded.extend(b.members.iter().copied());
        }
        if w.meta.tick.is_multiple_of(TICKS_PER_HOUR) {
            for b in &w.bands {
                if let hf_sim::threat::BandState::Camped(_) = b.state {
                    assert!(
                        !hf_sim::systems::hazards::indoors(w, b.camp)
                            && !w
                                .structures
                                .iter()
                                .any(|s| s.pos.z == b.camp.z && s.pos.dist(b.camp) <= 4),
                        "a camp is out in the open, not among the houses: {:?}",
                        b.camp
                    );
                }
            }
        }
        for e in &w.last_events {
            if is_band_event(e) {
                log.push((e.clone(), hf_sim::view::narrate::line(w, e)));
            }
        }
        if log
            .iter()
            .any(|(e, _)| matches!(e.kind, EventKind::BandLeft { .. }))
        {
            break;
        }
    }
    (log, banded)
}

fn ledger_drift(w: &World) -> Vec<String> {
    let live = live_counts(&w.items);
    w.ledger
        .expected()
        .iter()
        .filter(|(k, v)| live.get(*k).copied().unwrap_or(0) != **v)
        .map(|(k, v)| {
            format!(
                "{k}: live {} expected {v}",
                live.get(k).copied().unwrap_or(0)
            )
        })
        .collect()
}

#[test]
fn hunger_sends_a_band() {
    let mut w = hungry_neighbour(3);
    let mut set_out = None;
    // A hungry place sends people on about one day in three.
    for _ in 0..6 * TICKS_PER_DAY {
        w.step();
        for e in &w.last_events {
            if let EventKind::BandSetOut { band, size, .. } = e.kind {
                set_out = Some((band, size));
            }
        }
        if set_out.is_some() {
            break;
        }
    }
    let (band, size) = set_out.expect("a place long hungry sent people within six days");
    let members = w.agents.iter().filter(|a| a.band == Some(band)).count();
    assert_eq!(members as u32, size, "the band is people, here on the map");
    assert!(
        w.agents
            .iter()
            .filter(|a| a.band == Some(band))
            .all(|a| a.community.is_none() && a.species == Species::Person),
        "strangers, not settlers"
    );
    // A place that is fed sends nobody.
    let mut w = World::opening_world(3);
    w.meta.autoplan = true;
    for s in w.overworld.sites.iter_mut() {
        s.food = s.people as f32 * 30.0;
    }
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    assert!(w.bands.is_empty(), "no hunger, no band");
}

/// #1282: Hask's new-game word is "the strong are tested; the broken are let be" (deity.rs),
/// but `threat::sites_daily` kept sending bands at a valley already failing or collapsed
/// (fate.rs stage >= 2). Under Hask, a broken valley gets no bands while it stays broken.
#[test]
fn hask_lets_the_broken_be() {
    let mut w = hungry_neighbour(3);
    let c = w
        .communities
        .iter_mut()
        .find(|c| !c.dissolved)
        .expect("the valley's own community");
    c.fate = 2; // failing, per fate.rs's own stage-2 threshold.
    for _ in 0..10 * TICKS_PER_DAY {
        w.step();
        // fate.rs would otherwise recompute this from food and headcount; hold it broken.
        if let Some(c) = w.communities.iter_mut().find(|c| !c.dissolved) {
            c.fate = c.fate.max(2);
        }
        for e in &w.last_events {
            assert!(
                !matches!(e.kind, EventKind::BandSetOut { .. }),
                "Hask let a band set out at a valley it had already broken"
            );
        }
    }
    assert!(
        w.bands.is_empty(),
        "no band should have formed while the valley stayed failing"
    );
    // Once the valley is no longer broken, a long-hungry place may send a band again.
    if let Some(c) = w.communities.iter_mut().find(|c| !c.dissolved) {
        c.fate = 0;
    }
    let mut set_out = false;
    for _ in 0..6 * TICKS_PER_DAY {
        w.step();
        if w.last_events
            .iter()
            .any(|e| matches!(e.kind, EventKind::BandSetOut { .. }))
        {
            set_out = true;
            break;
        }
    }
    assert!(set_out, "a band may come once the valley has recovered");
}

#[test]
fn a_band_stays_raids_by_night_and_leaves_for_a_reason() {
    let mut lasted = 0;
    for seed in [3u64, 7, 11, 19] {
        let mut w = hungry_neighbour(seed);
        // Settlers who would neither welcome nor chase them: the band's own arc.
        hold_all(&mut w, &[(Topic::Strangers, 0.2), (Topic::Violence, -0.9)]);
        // Sixteen days, not twelve (C71: with the day's temperature curve the right way up the
        // neighbours' hunger runs differently, and seed 7's band sets out on the ninth day).
        let log = until_gone(&mut w, 16);
        let start = log
            .iter()
            .find(|(e, _)| matches!(e.kind, EventKind::BandSetOut { .. }))
            .map(|(e, _)| e.tick)
            .expect("a band set out");
        let (end, line) = log
            .iter()
            .find(|(e, _)| matches!(e.kind, EventKind::BandLeft { .. }))
            .map(|(e, l)| (e.tick, l.clone()))
            .unwrap_or_else(|| panic!("seed {seed}: the band left within sixteen days"));
        assert!(!line.is_empty());
        if end - start >= 12 * TICKS_PER_HOUR {
            lasted += 1;
        }
        for (e, l) in &log {
            // (A lost survivor who rejoins later holds their own views, and may welcome them.)
            if let EventKind::Raided { open: false, .. } = e.kind {
                let hour = (e.tick % TICKS_PER_DAY) / TICKS_PER_HOUR;
                assert!(
                    !(6..21).contains(&hour),
                    "seed {seed}: unwelcomed, they take by night ({hour}h): {l}"
                );
            }
        }
        assert!(
            log.iter()
                .any(|(e, _)| matches!(e.kind, EventKind::StrangersSighted { .. })),
            "seed {seed}: someone saw them before they were gone"
        );
    }
    assert!(
        lasted >= 2,
        "a band is a problem for hours or days: {lasted}/4"
    );
}

#[test]
fn settlers_who_hold_with_force_go_after_them() {
    let mut fights = 0;
    let mut chose = 0;
    for seed in [3u64, 7, 11] {
        let mut w = hungry_neighbour(seed);
        hold_all(&mut w, &[(Topic::Strangers, 0.9), (Topic::Violence, 0.9)]);
        for (e, _) in until_gone(&mut w, 12) {
            match &e.kind {
                EventKind::Fought { .. } => fights += 1,
                EventKind::Chose { what, because, .. } if what.contains("went after") => {
                    chose += 1;
                    assert!(!because.is_empty());
                }
                EventKind::Welcomed { .. } => panic!("nobody here welcomes strangers"),
                _ => {}
            }
        }
    }
    assert!(chose >= 2, "{chose}");
    assert!(fights >= 1, "{fights}");
}

#[test]
fn welcomed_strangers_take_openly_and_leave_in_peace() {
    let mut peaceful = 0;
    for seed in [3u64, 7, 11, 19] {
        let mut w = hungry_neighbour(seed);
        hold_all(
            &mut w,
            &[
                (Topic::Strangers, -0.9),
                (Topic::Hunger, -0.9),
                (Topic::Violence, -0.9),
            ],
        );
        let (log, banded) = until_gone_banded(&mut w, 12);
        // Nobody raises a hand against the strangers of the band. (Two of the community may
        // still come to blows in a bad moment: a newcomer who joined after the village was set
        // does not hold its peace. And two wanderers waiting to be taken in are not the band:
        // in C57's run of seed 11 two of them fought each other, and the test, which then took
        // anyone outside the community for a stranger, read it as a fight with the band.)
        let stranger = |id| banded.contains(&id);
        assert!(
            !log.iter().any(|(e, _)| matches!(e.kind,
                EventKind::Fought { a, b } if stranger(a) || stranger(b))),
            "seed {seed}: nobody here raises a hand"
        );
        if log
            .iter()
            .any(|(e, _)| matches!(e.kind, EventKind::BandLeft { peaceful: true, .. }))
        {
            assert!(log
                .iter()
                .any(|(e, _)| matches!(e.kind, EventKind::Welcomed { .. })));
            peaceful += 1;
        }
    }
    assert!(peaceful >= 2, "{peaceful}/4");
}

#[test]
fn a_hungry_wolf_goes_for_someone_alone_and_gets_a_name() {
    let mut attacked = 0;
    let mut named = Vec::new();
    for seed in 0..4u64 {
        let before = attacked;
        let mut w = World::generate(400 + seed, GenParams::small());
        // Winter, and no hares: a hungry time.
        w.meta.tick = TICKS_PER_YEAR + 16 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
        w.agents.retain(|a| a.species == Species::Person);
        let p = w.meta.founding_site;
        let person = w.spawn_agent(Species::Person, p);
        let wp = w.grid.surface(p.x + 8, p.y);
        let wolf = w.spawn_agent(Species::Wolf, wp);
        w.ensure_nav();
        for _ in 0..TICKS_PER_DAY {
            w.step();
            for e in &w.last_events {
                match &e.kind {
                    EventKind::Attacked { animal, agent, .. } => {
                        assert_eq!((*animal, *agent), (wolf, person));
                        attacked += 1;
                        let a = w.agents.iter().find(|a| a.id == person).unwrap();
                        assert!(!a.body.wounds.is_empty(), "it left a mark");
                    }
                    EventKind::Named { agent, name, .. } => {
                        assert_eq!(*agent, wolf);
                        named.push(name.clone());
                    }
                    _ => {}
                }
            }
        }
        let _ = before;
    }
    assert!(attacked >= 2, "{attacked}");
    assert!(!named.is_empty());
    assert!(named
        .iter()
        .all(|n| n.chars().next().unwrap().is_uppercase()));
    // Company drives a wolf off: whoever it reaches with others near is not dragged down.
    let mut w = World::generate(400, GenParams::small());
    w.meta.tick = TICKS_PER_YEAR + 16 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.agents.retain(|a| a.species == Species::Person);
    let p = w.meta.founding_site;
    for k in 0..3 {
        w.spawn_agent(Species::Person, TilePos::new(p.x + k, p.y, p.z));
    }
    let wp = w.grid.surface(p.x + 8, p.y);
    w.spawn_agent(Species::Wolf, wp);
    w.ensure_nav();
    for _ in 0..TICKS_PER_DAY {
        w.step();
        for e in &w.last_events {
            if let EventKind::Attacked {
                agent, driven_off, ..
            } = e.kind
            {
                let v = w.agents.iter().find(|a| a.id == agent).unwrap().pos;
                let company = w
                    .agents
                    .iter()
                    .filter(|a| a.alive && a.species == Species::Person && a.id != agent)
                    .any(|a| a.pos.z == v.z && a.pos.dist(v) <= 6);
                assert!(
                    !company || driven_off,
                    "with others near, it was driven off"
                );
            }
        }
    }
}

#[test]
fn the_feed_tells_the_arc_in_plain_words() {
    let mut w = hungry_neighbour(19);
    let log = until_gone(&mut w, 12);
    let lines: Vec<&str> = log.iter().map(|(_, l)| l.as_str()).collect();
    for l in &lines {
        assert!(!l.contains('#') && !l.contains('{'), "{l}");
    }
    assert!(
        lines.iter().any(|l| l.contains("set out from")),
        "{lines:?}"
    );
    assert!(
        lines
            .last()
            .map(|l| l.contains("strangers") || l.contains("Strangers"))
            .unwrap_or(false),
        "{lines:?}"
    );
}

#[test]
fn raids_keep_the_ledger_and_raiders_leave_the_world() {
    // Issue #90: food a raider carried off left the item list without a ledger entry, and the
    // band walked into overworld.away, where nothing ever takes them out again.
    let mut raided = 0;
    for seed in [3u64, 7] {
        let mut w = hungry_neighbour(seed);
        hold_all(&mut w, &[(Topic::Strangers, 0.2), (Topic::Violence, -0.9)]);
        let mut members = BTreeSet::new();
        let mut left_at = None;
        let mut last_left = None;
        for _ in 0..24 * TICKS_PER_DAY {
            w.step();
            for b in &w.bands {
                members.extend(b.members.iter().copied());
            }
            for e in &w.last_events {
                match e.kind {
                    EventKind::Raided { .. } => raided += 1,
                    EventKind::BandLeft { .. } => {
                        left_at.get_or_insert(e.tick);
                        last_left = Some(e.tick);
                    }
                    _ => {}
                }
            }
            if w.meta.tick.is_multiple_of(TICKS_PER_HOUR) {
                let drift = ledger_drift(&w);
                assert!(drift.is_empty(), "seed {seed}: ledger drift {drift:?}");
            }
            // Every band gone (since M3 more than one neighbour can send one), and a day for
            // any hurt straggler to reach the edge as well.
            if w.bands.is_empty() && last_left.is_some_and(|t| w.meta.tick > t + TICKS_PER_DAY) {
                break;
            }
        }
        assert!(left_at.is_some(), "seed {seed}: the band left");
        assert!(!members.is_empty());
        for m in &members {
            let a = w.agents.iter().find(|a| a.id == *m);
            // A raider brought down and kept by the valley (D47) is held, not left behind: they
            // are ransomed or taken in on that clock. (With #415 seed 7 kept one a day before
            // the end.)
            if a.is_some_and(|a| a.alive && a.held.is_some()) {
                continue;
            }
            assert!(
                a.is_some_and(|a| !a.alive),
                "seed {seed}: {m:?} is gone from the valley"
            );
            assert!(
                !w.overworld.away.iter().any(|a| a.id == *m),
                "seed {seed}: {m:?} is not left waiting in overworld.away"
            );
            assert!(
                !w.items
                    .iter()
                    .any(|it| it.place == hf_sim::items::ItemPlace::Carried(*m)),
                "seed {seed}: nothing is left in the hands of {m:?}"
            );
        }
    }
    assert!(raided >= 1, "the bands took something: {raided}");
}

#[test]
fn a_hurt_raider_leaves_and_is_never_judged_a_newcomer() {
    // Issue #95: a raider hurt in a fight left the band for the edge, but nothing took them
    // off the map there, and the settlement could judge (and take in) the one who robbed it.
    let mut w = hungry_neighbour(7);
    hold_all(&mut w, &[(Topic::Strangers, 0.9), (Topic::Violence, -0.9)]);
    // Wait for a band to set out (when it does depends on the run's path).
    for _ in 0..20 * TICKS_PER_DAY {
        w.step();
        if !w.bands.is_empty() {
            break;
        }
    }
    // Stage the scene on the tick before the band's own step, which is when a chase is read
    // (threat.rs `bands_step`, every BAND_STEP ticks). Staged earlier, the raider had up to that
    // long to walk out of the settler's sight and the chase was dropped, so whether they met
    // depended on where the run's people stood (seen when food rotted differently, #1734).
    while (w.meta.tick + 1) % hf_sim::threat::BAND_STEP != 13 {
        w.step();
    }
    let raider = *w.bands[0].members.first().expect("a band set out");
    let settler = w
        .agents
        .iter()
        .find(|a| a.alive && a.community.is_some())
        .map(|a| (a.id, a.pos))
        .unwrap();
    // The raider is caught, already hurt, by a settler standing beside them. The settler comes
    // to the raider where the band put them, not the raider to the settler: the band walks its
    // members on before the settler's chase is read, and a settler left behind has no way to
    // follow an unseen raider, so the confrontation depended on where the run's settlers
    // stood (it failed on a run in which food rotted a little differently, #1954).
    let ri = w.agents.iter().position(|a| a.id == raider).unwrap();
    let si = w.agents.iter().position(|a| a.id == settler.0).unwrap();
    let at = w.agents[ri].pos;
    w.agents[si].pos = at;
    w.agents[si].from = at;
    w.agents[si].path.clear();
    w.agents[si].activity = hf_sim::mind::Activity::Idle;
    w.agents[ri].path.clear();
    w.agents[ri].activity = hf_sim::mind::Activity::Idle;
    // Fed, so hunger does not end them first: a band from a starving place can take long
    // enough to set out that its people starve on the road (seen since M3 changed the path).
    w.agents[ri].needs.hunger = 1.0;
    hf_sim::systems::health::wound(
        &mut w,
        ri,
        hf_sim::body::Part::TORSO,
        hf_sim::body::WoundKind::Cut,
        0.45,
        0.0,
        "test",
        None,
    );
    // No roof to keep a prisoner under (C76, siege.rs `keep`): this is about one let go.
    for c in w.communities.iter_mut() {
        c.house_sites.clear();
        c.palisade = None;
    }
    hf_sim::threat::pursue(&mut w, settler.0, raider);
    let mut left = false;
    for _ in 0..3 * TICKS_PER_DAY {
        w.step();
        for e in &w.last_events {
            match e.kind {
                EventKind::Joined { agent, .. } | EventKind::TurnedAway { agent, .. } => {
                    assert_ne!(
                        agent, raider,
                        "a leaving raider is not judged as a newcomer"
                    )
                }
                EventKind::Left { agent } if agent == raider => left = true,
                _ => {}
            }
        }
        if left {
            break;
        }
    }
    let a = w.agents.iter().find(|a| a.id == raider).unwrap();
    assert!(a.band.is_none(), "out of the band");
    assert!(left && !a.alive, "the hurt raider left the valley");
    assert!(a.community.is_none());
}

// ---- #1564: a band set down far from its camp, behind water over the head ------------------
//
// Why this scene: a band is set down on the map edge (threat.rs `spawn_band`) and each band step
// sends every member not near the camp with `go`, which calls `World::path_agent_to` and does
// nothing when that returns false (threat.rs `go`). The staged valley below has the geometry of
// seed 4 after day 553 (home (106, 17), south edge (106, 125), camp about 84 tiles from the
// edge) with a river across the whole valley between them, which seed 4's own map did not have
// in the runs checked. The tests read what `path_agent_to` does, check by check, and what the
// band does about it. FIXLOG 2026-11-15 #1564 has the finding and says what it does not show.

/// A floor tile of water. `WorldGrid::walkable` lets a person stand on it (no DEEP flag); it is
/// over a person's head (`WorldGrid::over_head`) only when the tile above is water as well.
fn water_floor() -> hf_sim::world::Tile {
    use hf_sim::world::{Material, Shape, Tile, TileFlags};
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER),
    }
}

/// The river across the staged valley.
#[derive(Clone, Copy)]
enum River {
    /// Water over the head (levels 2 and 3), `width` rows of it from y 70, in every column except
    /// the column `ford` if given (dry ground there).
    Deep { ford: Option<i32>, width: i32 },
    /// A river two rows wide (y 70 and 71) one level deep (level 2 only): wading, never over the head.
    Wading,
}

/// The first row of the river; it runs to y 70 + width - 1. Two rows is the width of the river
/// most of the tests use: a straight walk across it spends two tiles in it.
const RIVER_TOP: i32 = 70;
const RIVER_WIDTH: usize = 2;

/// A valley 128 tiles square (so its south edge walk row is y = 128 - 3 = 125), flat at level 1
/// (people stand at 2), the settlers' home at (106, 17) and the river across all of it from y 70.
/// Calm clear weather, so the river stays as it is made.
fn far_valley(seed: u64, river: River) -> World {
    let mut w = World::generate(seed, GenParams::default());
    w.flatten(0, 0, 128, 128, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(106, 17, 2);
    // Day 30, 08:00 (docs/TIME.md: 28,800 ticks a day, 1,200 an hour).
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 8;
    let width = match river {
        River::Deep { width, .. } => width,
        River::Wading => 2,
    };
    for y in RIVER_TOP..RIVER_TOP + width {
        for x in 0..=127 {
            match river {
                River::Deep { ford, .. } if ford == Some(x) => {}
                River::Deep { .. } => {
                    w.grid.set(TilePos::new(x, y, 2), water_floor());
                    w.grid.set(TilePos::new(x, y, 3), water_floor());
                }
                River::Wading => {
                    w.grid.set(TilePos::new(x, y, 2), water_floor());
                }
            }
        }
    }
    w.rebuild_caches();
    hf_sim::floods::survey(&mut w);
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.sky = hf_sim::systems::weather::Sky::Clear;
    w.force_weather = Some(wx);
    w.weather = wx;
    w.found_party(8);
    w.meta.autoplan = true;
    w.meta.engine = hf_sim::engine::Engine::Relentless;
    w.ensure_nav();
    w
}

/// `far_valley` with a hungry place to its south and the band that place sends, the tick it is
/// set down (the members stand on their set-down tiles; the first band step is 46 ticks on).
/// Returns the band's id.
fn far_band(seed: u64, river: River) -> (World, u32) {
    far_band_from(seed, river, hf_sim::expedition::Edge::South)
}

/// `far_band` with the hungry place on the given side of the valley (its own edge, which
/// `spawn_band` tries first). The river runs west to east at y 70-71, so the South edge is on
/// the far side of it from home (106, 17) and the North, East and West edges are on home's side.
fn far_band_from(seed: u64, river: River, edge: hf_sim::expedition::Edge) -> (World, u32) {
    let mut w = far_valley(seed, river);
    let s = w
        .overworld
        .sites
        .first_mut()
        .expect("a place beyond the valley");
    s.edge = edge;
    // 47 people: a hungry band is (people / 10) clamped to 2..=5 = 47 / 10 = 4 of them.
    s.people = 47;
    s.food = -(s.people as f32) * 4.0;
    s.hungry_days = 3;
    s.last_band = 0;
    s.grudge = 0;
    for _ in 0..12 * TICKS_PER_DAY {
        w.step();
        for e in &w.last_events {
            if let EventKind::BandSetOut { band, .. } = e.kind {
                return (w, band);
            }
        }
    }
    panic!("no band set out within 12 days");
}

/// What `path_agent_to` (world_state.rs) looks at for a walk `from` to `to`, in the order it looks,
/// read on a scratch search so that nothing in the world changes.
#[derive(Debug, PartialEq)]
struct WalkCheck {
    /// `go` asks `grid.walkable(to)` first.
    walkable: bool,
    /// `nav.reach(from, to)`: false is cached as a failed walk and refused.
    reach: bool,
    /// The failed-walk cache already holds this pair.
    cached_failure: bool,
    /// The A* search within `DEFAULT_MAX_EXPANSIONS` (12,000): "found", "unreachable" or "budget".
    search: &'static str,
    /// Tiles on the path found, start and goal included.
    path_len: usize,
    /// Of those, the tiles over a person's head: the #418 rule refuses a path with any of them
    /// when the walker's own tile is not over their head.
    over_head: usize,
    start_over_head: bool,
}

fn check_walk(w: &World, from: TilePos, to: TilePos) -> WalkCheck {
    use hf_sim::nav::{find_path, AStarScratch, PathResult};
    let mut scratch = AStarScratch::new(&w.grid);
    let mut c = WalkCheck {
        walkable: w.grid.walkable(to),
        reach: w.nav.as_ref().expect("nav").reach(from, to),
        cached_failure: w.astar.as_ref().expect("astar").failed_path(from, to),
        search: "",
        path_len: 0,
        over_head: 0,
        start_over_head: w.grid.over_head(from),
    };
    match find_path(
        &w.grid,
        &mut scratch,
        from,
        to,
        hf_sim::nav::astar::DEFAULT_MAX_EXPANSIONS,
    ) {
        PathResult::Found(p) => {
            c.search = "found";
            c.path_len = p.len();
            c.over_head = p.iter().filter(|q| w.grid.over_head(**q)).count();
        }
        PathResult::Unreachable => c.search = "unreachable",
        PathResult::Budget => c.search = "budget",
    }
    c
}

fn idx_of(w: &World, id: hf_sim::ids::AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).expect("agent")
}

/// #1564: a band set down on the south edge, its camp 80-odd tiles north across a river over the
/// head that has no ford, never takes a step. Of the candidates in the issue, only the refusal of
/// a path through water over the head holds here; each other one is ruled out by a line below.
/// This test documents today's behaviour. The river runs across every column, so no way round
/// exists and a slice that finds one (or walks in legs) cannot turn it over; only a band that is
/// set out by another edge can, which is #1566 ("else the next edge").
#[test]
fn a_band_set_down_behind_deep_water_does_not_take_a_step() {
    let (mut w, band) = far_band(
        4,
        River::Deep {
            ford: None,
            width: 2,
        },
    );
    let b = w.bands.iter().find(|b| b.id == band).unwrap().clone();
    let home = w.communities[0].home;
    assert_eq!(home, TilePos::new(106, 17, 2), "the settlers' home");
    assert_eq!(b.size, 4, "47 people / 10");
    assert_eq!(b.members.len(), 4);
    // Set down on the south edge row: edge_tile is (home.x 106, 128 - 3 = 125); member k stands at
    // x = 106 + k % 3 - 1, y = 125 + k / 3 clamped to 125 (threat.rs spawn_band).
    let set_down: Vec<TilePos> = b
        .members
        .iter()
        .map(|m| w.agents[idx_of(&w, *m)].pos)
        .collect();
    assert_eq!(
        set_down,
        vec![
            TilePos::new(105, 125, 2),
            TilePos::new(106, 125, 2),
            TilePos::new(107, 125, 2),
            TilePos::new(105, 125, 2),
        ]
    );
    // The camp: CAMP_DIST 24 south of home, jittered by up to 3: y = 17 + 24 +- 3 (one less
    // where the float product truncates) = 37..=44, x = 106 +- 3 = 103..=109.
    assert!(
        (37..=44).contains(&b.camp.y) && (103..=109).contains(&b.camp.x),
        "{:?}",
        b.camp
    );
    // From any set-down tile the walk is 125 - camp.y steps (diagonals allowed, |dx| <= 4 < dy),
    // so 125 - camp.y + 1 tiles on the path, start and goal included.
    let want_len = (125 - b.camp.y + 1) as usize;

    for from in &set_down {
        let c = check_walk(&w, *from, b.camp);
        assert_eq!(
            c,
            WalkCheck {
                // not "(d) the camp is not a place to stand"
                walkable: true,
                // not "(c)/(d) the tiles are not joined": the nav regions ignore water depth
                reach: true,
                // not "(a) a failed walk is cached" (nothing cached yet)
                cached_failure: false,
                // not "(a) the 12,000-expansion limit": the search finds the way
                search: "found",
                path_len: want_len,
                // the way found goes through the river, two tiles of it over the head
                over_head: RIVER_WIDTH,
                start_over_head: false,
            },
            "from {from:?}"
        );
    }

    // What `go` does: `path_agent_to` refuses, leaves the member as they are, and caches nothing,
    // so the same search is made again at every band step (every 50 ticks).
    let i = idx_of(&w, b.members[0]);
    assert!(!w.path_agent_to(i, b.camp));
    assert!(w.agents[i].path.is_empty());
    assert!(
        !w.astar.as_ref().unwrap().failed_path(set_down[0], b.camp),
        "the refusal is not cached"
    );

    // Twelve game-hours on (14,400 ticks): nobody has moved more than 3 tiles from where they
    // were set down and nobody is within 4 tiles of the camp. (Nobody in this valley can drink, the
    // settlers included, so thirst says nothing about the band's walk and is not asserted.)
    for _ in 0..12 * TICKS_PER_HOUR {
        w.step();
    }
    for (m, from) in b.members.iter().zip(&set_down) {
        let a = &w.agents[idx_of(&w, *m)];
        assert!(a.alive, "{}", a.name);
        assert!(a.pos.dist(*from) <= 3, "{} at {:?}", a.name, a.pos);
        assert!(a.pos.dist(b.camp) > 4, "{} at {:?}", a.name, a.pos);
    }
}

/// #1564: the controls for the refusal, on the same valley with a settler stood on the south edge
/// and the camp tile (104, 40): the walk is refused when the way found goes through water over the
/// head and the walker is not already in it, and only then.
#[test]
fn the_walk_is_refused_only_for_a_path_through_water_over_the_head() {
    let camp = TilePos::new(104, 40, 2);
    let from = TilePos::new(106, 125, 2);
    // (name, river, expected: path_agent_to, A*'s over-head tiles on the path it found, and the
    // path's length in tiles). Straight from (106, 125) to (104, 40) is 125 - 40 = 85 steps, so
    // 86 tiles, start and goal included.
    let cases: [(&str, River, bool, usize, usize); 5] = [
        // A river one level deep: wading, nothing over the head. Walked.
        ("wading", River::Wading, true, 0, 86),
        // Water over the head one row wide, no ford: one tile over the head is enough to refuse.
        // (Every other refused case here has two such tiles, so without this one a rule of "two or
        // more" would pass.)
        (
            "one row, no ford",
            River::Deep {
                ford: None,
                width: 1,
            },
            false,
            1,
            86,
        ),
        // Water over the head, two rows, one dry column at x 100, 6 tiles from the straight line
        // (the camp is at x 104, the walker at x 106): A* takes the ford. Walked.
        (
            "near ford",
            River::Deep {
                ford: Some(100),
                width: 2,
            },
            true,
            0,
            86,
        ),
        // The same river with its only ford 86 columns west (x 20): A* still goes straight across
        // (nav/step.rs OVER_HEAD makes each deep tile cost 200 more, and the way round costs less
        // than that only in the next case), so `path_agent_to` refuses the path it is given and
        // makes no search for a way round.
        (
            "far ford, two rows",
            River::Deep {
                ford: Some(20),
                width: 2,
            },
            false,
            RIVER_WIDTH,
            86,
        ),
        // A river three rows wide with the same far ford: here A* goes round by the ford (a path
        // of 173 tiles against 86 straight), so the walk is accepted. Whether it goes round or
        // across turns on the river's width against the length of the detour.
        (
            "far ford, three rows",
            River::Deep {
                ford: Some(20),
                width: 3,
            },
            true,
            0,
            173,
        ),
    ];
    for (name, river, accepted, over, len) in cases {
        let mut w = far_valley(4, river);
        let i = w.agents.iter().position(|a| a.alive).unwrap();
        w.agents[i].pos = from;
        w.agents[i].path.clear();
        let c = check_walk(&w, from, camp);
        assert_eq!(
            (c.search, c.over_head, c.path_len),
            ("found", over, len),
            "{name}: {c:?}"
        );
        assert_eq!(w.path_agent_to(i, camp), accepted, "{name}");
        assert_eq!(!w.agents[i].path.is_empty(), accepted, "{name}");
    }
    // Someone already in the water over their head may go through it to get out (world_state.rs):
    // a person standing in the river at (105, 71, 2) is given the path across, over-head tiles and all.
    let mut w = far_valley(
        4,
        River::Deep {
            ford: None,
            width: 2,
        },
    );
    let i = w.agents.iter().position(|a| a.alive).unwrap();
    let in_river = TilePos::new(105, 71, 2);
    w.agents[i].pos = in_river;
    w.agents[i].path.clear();
    assert!(w.grid.over_head(in_river));
    let c = check_walk(&w, in_river, camp);
    assert_eq!(c.search, "found");
    // The path is over the head at its start (row 71) and at row 70, and nowhere else: 2 tiles.
    assert_eq!((c.over_head, c.start_over_head), (2, true), "{c:?}");
    assert!(w.path_agent_to(i, camp));
    assert!(!w.agents[i].path.is_empty());
}

/// What the issue's Acceptance asks of a band set down far from its camp: within two game-days
/// every member comes within 4 tiles of the camp (the nearest each gets over all the ticks, since
/// they forage once they are there), and then nobody of the band has died of thirst. The distance
/// is asserted first, so that a band that never walks fails with the walk's message. The thirst half
/// is not about the walk: in this valley a band camped at (104, 40) dies of thirst even when it
/// walks in (a reviewer tried a wading river and a ford 6 columns off by hand: both fail the
/// thirst half with the distance half met), so a correct walk alone would not pass it.
fn assert_band_comes_in(w: &mut World, band: u32) {
    let b = w.bands.iter().find(|b| b.id == band).unwrap().clone();
    let mut nearest: Vec<i32> = b
        .members
        .iter()
        .map(|m| w.agents[idx_of(w, *m)].pos.dist(b.camp))
        .collect();
    let mut thirst_deaths = Vec::new();
    for _ in 0..2 * TICKS_PER_DAY {
        w.step();
        for e in &w.last_events {
            if let EventKind::Died { agent, cause } = &e.kind {
                if b.members.contains(agent) && cause.contains("thirst") {
                    thirst_deaths.push(*agent);
                }
            }
        }
        for (k, m) in b.members.iter().enumerate() {
            let a = &w.agents[idx_of(w, *m)];
            if a.alive {
                nearest[k] = nearest[k].min(a.pos.dist(b.camp));
            }
        }
    }
    for (k, m) in b.members.iter().enumerate() {
        let a = &w.agents[idx_of(w, *m)];
        assert!(
            nearest[k] <= 4,
            "{} came no nearer than {} tiles to the camp {:?}",
            a.name,
            nearest[k],
            b.camp
        );
    }
    assert!(
        thirst_deaths.is_empty(),
        "died of thirst: {thirst_deaths:?}"
    );
}

/// #1564 (the issue's Acceptance): a band whose own edge is on the far side of a river it cannot
/// cross reaches its camp. Fails today at the distance half ("came no nearer than 85 tiles"): the
/// band stands on the south edge (see the first test above). The valley has no ford, so no search
/// for a way round and no walking in legs can turn it. Nor would a walk alone: the thirst half
/// fails for any band camped at (104, 40) in this valley, walked in or not. A band set out by an
/// edge it can walk in from, whose camp is elsewhere, can pass both, which is #1566.
#[test]
#[ignore = "#1566: a band whose way in from its own edge is refused must be set out by an edge it can walk in from"]
fn a_band_from_the_far_side_reaches_its_camp() {
    let (mut w, band) = far_band(
        4,
        River::Deep {
            ford: None,
            width: 2,
        },
    );
    assert_band_comes_in(&mut w, band);
}

/// #1564: the control for the test above: the same check passes today for the same valley and
/// the same hungry place when the band comes in by the East edge, which is on home's side of the
/// river. (Its members are set down within 2 tiles of their camp there (the camp is moved by the
/// edge), so the distance half is met from the start and the check there is the thirst half; the
/// camp at (104, 40) of the test above is where thirst kills even a band that walks in.)
#[test]
fn the_acceptance_check_passes_for_a_band_that_comes_in_by_the_east_edge() {
    let (mut w, band) = far_band_from(
        4,
        River::Deep {
            ford: None,
            width: 2,
        },
        hf_sim::expedition::Edge::East,
    );
    assert_band_comes_in(&mut w, band);
}

/// Communities still exposed to an uninvited camp, the same condition the watch uses.
fn threatened_watch_communities(w: &World) -> BTreeSet<hf_sim::ids::CommunityId> {
    w.communities
        .iter()
        .filter(|c| {
            !c.dissolved
                && w.bands.iter().any(|b| {
                    matches!(b.state, BandState::Camped(_))
                        && !b.welcomed
                        && b.camp.dist(c.home) <= 40
                })
        })
        .map(|c| c.id)
        .collect()
}

fn watch_test_party() -> (World, Vec<hf_sim::ids::AgentId>) {
    let mut w = hungry_camped_member();
    let members = w.found_party(3);
    let home = w.bands[0].camp.offset(20, 0, 0);
    w.communities[0].home = home;
    for a in w.agents.iter_mut().filter(|a| members.contains(&a.id)) {
        a.pos = home;
        a.from = home;
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
        a.needs.thirst = 1.0;
    }
    (w, members)
}

#[test]
fn a_welcomed_camp_does_not_count_as_a_missed_watch() {
    let (mut w, _) = watch_test_party();
    let community = w.communities[0].id;
    w.meta.tick = 21 * TICKS_PER_HOUR + 29;
    assert!(threatened_watch_communities(&w).contains(&community));
    hf_sim::threat::step(&mut w);
    assert!(
        w.communities[0].watch.is_some(),
        "uninvited camp needs a watch"
    );

    w.bands[0].welcomed = true;
    w.meta.tick += TICKS_PER_DAY;
    assert!(threatened_watch_communities(&w).is_empty());
    hf_sim::threat::step(&mut w);
    assert!(
        w.communities[0].watch.is_none(),
        "guests do not need a watch"
    );
}

#[test]
fn a_vacant_watch_retries_once_someone_has_rested() {
    let (mut w, members) = watch_test_party();
    w.meta.tick = 21 * TICKS_PER_HOUR + 29;
    for a in w.agents.iter_mut().filter(|a| members.contains(&a.id)) {
        a.needs.rest = 0.1;
        a.activity = Activity::Sleeping {
            bed: None,
            until: 30 * TICKS_PER_HOUR,
        };
    }
    hf_sim::threat::step(&mut w);
    assert_eq!(w.communities[0].watch, None);

    w.meta.tick += 15 * TICKS_PER_MINUTE;
    let first = members[0];
    w.agents
        .iter_mut()
        .find(|a| a.id == first)
        .unwrap()
        .needs
        .rest = 0.22;
    hf_sim::threat::step(&mut w);
    assert_eq!(w.communities[0].watch, Some((first, 26 * TICKS_PER_HOUR)));
    hf_sim::systems::act::step(&mut w);
    assert!(!w
        .agents
        .iter()
        .find(|a| a.id == first)
        .unwrap()
        .activity
        .is_asleep());

    w.meta.tick += 15 * TICKS_PER_MINUTE;
    let other = members[1];
    w.agents
        .iter_mut()
        .find(|a| a.id == other)
        .unwrap()
        .needs
        .rest = 0.5;
    hf_sim::threat::step(&mut w);
    assert_eq!(w.communities[0].watch, Some((first, 26 * TICKS_PER_HOUR)));
    assert!(w
        .agents
        .iter()
        .find(|a| a.id == other)
        .unwrap()
        .activity
        .is_asleep());
}

/// One sampled night, both of its shifts (OST-539): who kept the 21:00 watch and who relieved
/// them at 02:00, and the pool each call chose from, as (person, tick they last watched) in
/// the order `watch_candidates` ranked them, 0 for never. Sampling the nightfall shift alone
/// (#1386, seed 7) pinned the count on whoever won that one call, because everyone who took
/// the unseen relief came back to the next nightfall call with a fresh recency tick, or unfit,
/// or excluded as the one coming off. The keys ride along so a failure says why each call
/// chose as it did, not just who it chose.
#[derive(Debug)]
struct Night {
    nightfall: Option<hf_sim::ids::AgentId>,
    nightfall_pool: Vec<(hf_sim::ids::AgentId, u64)>,
    relief: Option<hf_sim::ids::AgentId>,
    // Read only through the Debug output in a failure message, like the nightfall keys.
    #[allow(dead_code)]
    relief_pool: Vec<(hf_sim::ids::AgentId, u64)>,
}

/// A night sampled at nightfall, waiting for its relief: its community, its first
/// shift, and the nightfall pool keys (see `Night`).
type PendingNight = (
    hf_sim::ids::CommunityId,
    Option<hf_sim::ids::AgentId>,
    Vec<(hf_sim::ids::AgentId, u64)>,
);

/// The pool a watch call in `hour` will choose from for every community, with recency keys.
fn watch_pools(
    w: &World,
    hour: u64,
) -> std::collections::BTreeMap<hf_sim::ids::CommunityId, Vec<(hf_sim::ids::AgentId, u64)>> {
    w.communities
        .iter()
        .map(|c| {
            let pool = hf_sim::threat::watch_candidates(w, c.id, hour, c.watch.map(|x| x.0))
                .into_iter()
                .map(|id| {
                    (
                        id,
                        c.watched
                            .iter()
                            .find(|x| x.0 == id)
                            .map(|x| x.1)
                            .unwrap_or(0),
                    )
                })
                .collect();
            (c.id, pool)
        })
        .collect()
}

/// Run until strangers camp nearby, then sample threatened nights and record every alarm.
fn nights_with_strangers(seed: u64) -> (Vec<Night>, usize) {
    let mut w = hungry_neighbour(seed);
    let mut watchers = Vec::new();
    let mut alarms = 0;
    let mut at_roll_call = BTreeSet::new();
    let mut pools = std::collections::BTreeMap::new();
    let mut relief_pools = std::collections::BTreeMap::new();
    // A night sampled at nightfall, waiting for its relief: the community, and the first shift.
    let mut pending: Option<PendingNight> = None;
    for _ in 0..30 * TICKS_PER_DAY {
        // The pipeline runs at the tick `step` moves to, so read the pool a call will choose
        // from just before that step, with the watcher coming off as `prev`: the nightfall
        // call at 21:00 and the relief at 02:00 alike.
        let next = w.meta.tick + 1;
        if next % TICKS_PER_DAY == 21 * TICKS_PER_HOUR + 29 {
            pools = watch_pools(&w, 21);
        }
        if next % TICKS_PER_DAY == 2 * TICKS_PER_HOUR + 29 {
            relief_pools = watch_pools(&w, 2);
        }
        w.step();
        let hour = (w.meta.tick % TICKS_PER_DAY) / TICKS_PER_HOUR;
        let minute_tick = w.meta.tick % TICKS_PER_HOUR;
        if hour == 21 && minute_tick == 29 {
            at_roll_call.clear();
        }
        if matches!(hour, 21 | 22) && minute_tick % (15 * TICKS_PER_MINUTE) == 29 {
            at_roll_call.extend(threatened_watch_communities(&w));
        }
        if hour == 22 && minute_tick == 40 {
            // A band welcomed by the settlers takes food openly in daylight. It does
            // not need a night watch. Confirm that a still-threatened community has
            // a watcher if it was exposed at any call before this sample. A genuine
            // missing assignment still records None.
            let threatened = threatened_watch_communities(&w);
            if let Some(c) = w
                .communities
                .iter()
                .find(|c| at_roll_call.contains(&c.id) && threatened.contains(&c.id))
            {
                pending = Some((
                    c.id,
                    c.watch
                        .filter(|&(_, until)| until > w.meta.tick)
                        .map(|x| x.0),
                    pools.get(&c.id).cloned().unwrap_or_default(),
                ));
            }
        }
        if hour == 3 && minute_tick == 40 {
            // The same look at the relief shift, an hour and a little after its call, retries
            // included. A camp that left in the night clears the watch, so that relief is
            // honestly None; the night still counts, as it did when only nightfall was read.
            if let Some((cid, nightfall, nightfall_pool)) = pending.take() {
                let relief = w
                    .communities
                    .iter()
                    .find(|c| c.id == cid)
                    .and_then(|c| c.watch)
                    .filter(|&(_, until)| until > w.meta.tick)
                    .map(|x| x.0);
                watchers.push(Night {
                    nightfall,
                    nightfall_pool,
                    relief,
                    relief_pool: relief_pools.get(&cid).cloned().unwrap_or_default(),
                });
            }
        }
        alarms += w
            .last_events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::RaisedAlarm { .. }))
            .count();
        if watchers.len() >= 6 {
            break;
        }
    }
    (watchers, alarms)
}

#[test]
fn a_night_watch_catches_the_raider_at_the_stores() {
    // Someone is always named while strangers are camped, and over a sweep of seeds a raider
    // walking into a watcher's sight is called out and the raid fails. Only a few seeds ever
    // raise an alarm, so the sweep stops at the first that does (OST-1314).
    let mut named = 0;
    let mut alarms = 0;
    for seed in 1u64..=10 {
        let (watchers, a) = nights_with_strangers(seed);
        named += watchers.iter().filter(|x| x.nightfall.is_some()).count();
        alarms += a;
        if named > 0 && alarms > 0 {
            break;
        }
    }
    assert!(named > 0, "nobody ever kept a watch while strangers camped");
    assert!(alarms > 0, "no raider was ever called out by a watcher");
}

#[test]
fn the_watch_passes_round() {
    // Over seeds 1-10, whenever four or more nights each had a choice of watcher (two or more
    // fit at the nightfall call), at least three different people keep those nights across
    // both shifts (OST-539; nightfall alone is the #1386 blind spot), and some
    // seed passes the watch to a second person (OST-1314: a 21:00 bar nobody tired at nightfall
    // could clear kept naming the same two). A night with one fit person names that person, so
    // a tired valley that repeats them is the rule working, not a stuck watch (OST-313 review:
    // seed 6, where three of four nights had one fit member each).
    let mut best = 0;
    let (mut sampled, mut with_choice) = (0, 0);
    for seed in 1u64..=10 {
        let (nights, _) = nights_with_strangers(seed);

        let chosen: Vec<_> = nights
            .iter()
            .filter(|n| n.nightfall_pool.len() >= 2)
            .collect();
        sampled += nights.len();
        with_choice += chosen.len();
        let all: BTreeSet<_> = nights
            .iter()
            .flat_map(|n| [n.nightfall, n.relief])
            .flatten()
            .collect();
        best = best.max(all.len().min(nights.len()));
        let distinct: BTreeSet<_> = chosen
            .iter()
            .flat_map(|n| [n.nightfall, n.relief])
            .flatten()
            .collect();
        if chosen.len() >= 4 {
            assert!(
                distinct.len() >= 3,
                "seed {seed}: the same few kept every watch with others fit: {nights:?}"
            );
        }
    }
    assert!(best >= 2, "the watch never passed to a second person");
    // The guard above only bites on nights with a choice. A bar nobody tired at nightfall can
    // clear (OST-1314) would leave almost no such nights, so most sampled nights must have one.
    assert!(
        with_choice * 2 > sampled,
        "only {with_choice} of {sampled} sampled nights had two or more fit to watch"
    );
}

#[test]
fn an_existing_watch_does_not_sound_the_alarm_for_invited_guests() {
    use hf_sim::items::{ItemKind, ItemPlace};

    for invited in [false, true] {
        let (mut w, people) = watch_test_party();
        let watcher = people[0];
        let guest = w.bands[0].members[0];
        let home = w.communities[0].home;
        let band_id = w.bands[0].id;
        let until = 26 * TICKS_PER_HOUR;
        // The camp has already been noticed and the watcher is awake by the food.
        w.meta.tick = 22 * TICKS_PER_HOUR + 13;
        w.communities[0].watch = Some((watcher, until));
        w.agents.iter_mut().find(|a| a.id == guest).unwrap().pos = home;
        let food = w.create_item(ItemKind::Root, 1, ItemPlace::Carried(guest), 0.6, "test");
        w.bands[0].raiders.push((guest, food));
        if invited {
            // Permission arrives between watch checks. Another camp could also keep the
            // watch in force, so the alarm itself must distinguish the invited band.
            hf_sim::threat::welcome(&mut w, people[1], band_id);
        }
        hf_sim::threat::step(&mut w);
        assert_eq!(w.communities[0].watch, Some((watcher, until)));
        let called = w
            .events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::RaisedAlarm { by, .. } if by == watcher));
        assert_eq!(
            called, !invited,
            "invited={invited}: raised the wrong alarm"
        );
        assert_eq!(
            w.bands[0]
                .pursuits
                .iter()
                .any(|(s, r, _)| (*s, *r) == (watcher, guest)),
            !invited,
        );
        let item = w.items.iter().find(|it| it.id == food).unwrap();
        assert_eq!(
            item.place,
            if invited {
                ItemPlace::Carried(guest)
            } else {
                ItemPlace::Ground(home)
            }
        );
    }
}

#[test]
fn several_pursuers_cannot_route_a_band_by_counting_one_loss_again() {
    let mut w = hungry_camped_member();
    let raider = w.agents[0].id;
    let at = w.agents[0].pos;
    w.meta.founding_site = at;
    let residents = w.found_party(5);
    for _ in 1..6 {
        let id = w.spawn_agent(Species::Person, at);
        w.agents.last_mut().unwrap().band = Some(1);
        w.bands[0].members.push(id);
    }
    w.bands[0].size = 6;
    w.communities[0].house_sites.clear();
    w.communities[0].palisade = None;
    hf_sim::systems::health::wound(
        &mut w,
        0,
        hf_sim::body::Part::TORSO,
        hf_sim::body::WoundKind::Cut,
        0.45,
        0.0,
        "test",
        None,
    );
    for (n, &id) in residents.iter().enumerate() {
        let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
        a.pos = if n == 0 { at.offset(6, 0, 0) } else { at };
        w.bands[0].pursuits.push((id, raider, w.meta.tick));
    }
    w.overworld.sites = World::opening_world(7).overworld.sites;
    w.bands[0].site = w.overworld.sites[0].id;
    w.overworld.sites[0].grudge = 0;
    w.meta.tick += 13;
    hf_sim::threat::step(&mut w);
    let b = &w.bands[0];
    assert_eq!(b.lost, 1);
    assert_eq!(w.overworld.sites[0].grudge, 1);
    assert_eq!(b.members.len(), 5);
    assert!(!b.members.contains(&raider));
    assert!(b.pursuits.is_empty());
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Routed { .. })));
}

#[test]
fn a_band_delivers_only_the_food_that_survived_the_journey() {
    let mut w = hungry_camped_member();
    w.meta.founding_site = w.agents[0].pos;
    w.found_party(3);
    w.overworld.sites = World::opening_world(7).overworld.sites;
    let site = &mut w.overworld.sites[0];
    site.food = 20.;
    w.bands[0].site = site.id;
    w.bands[0].state = BandState::Leaving;
    w.bands[0].members.clear();
    w.bands[0].taken = 12;
    w.bands[0].eaten = 5;
    w.meta.tick += 13;
    hf_sim::threat::step(&mut w);
    assert!(w.bands.is_empty());
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::BandLeft { took: 12, .. })));
    assert_eq!(w.overworld.sites[0].food, 27.);
}

// ---- #1719: a threat alerts the community that saw it, was raided or fought, as well as the
// ---- community nearest the band ----

mod threat_stamp {
    use super::*;
    use hf_sim::ids::{AgentId, CommunityId};
    use hf_sim::items::{ItemKind, ItemPlace};

    /// Two settlements 47 tiles apart, A in the west and B in the east, and a band camped 5
    /// tiles from B's home (and 42 from A's). Returns the world, A, B and the band's one member.
    /// Nobody of either settlement is near the camp until a test puts them there.
    fn camped_by_b(seed: u64) -> (World, CommunityId, CommunityId, AgentId) {
        let mut w = World::generate(seed, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        let tick = 12 * TICKS_PER_HOUR + 13;
        w.meta.tick = tick;
        let a = w.found_community(TilePos::new(8, 30, 2));
        let b = w.found_community(TilePos::new(55, 30, 2));
        let camp = TilePos::new(50, 30, 2);
        let member = w.spawn_agent(Species::Person, camp);
        let i = w.agents.iter().position(|x| x.id == member).unwrap();
        w.agents[i].band = Some(1);
        w.bands.push(Band {
            id: 1,
            site: 0,
            site_name: "the test band".into(),
            members: vec![member],
            size: 1,
            camp,
            state: BandState::Camped(tick),
            formed: tick,
            want: 6,
            taken: 0,
            lost: 0,
            sighted: false,
            welcomed: false,
            pursuits: vec![],
            raiders: vec![],
            rations: Vec::new(),
            envoys: vec![],
            eaten: 0,
            night: 0,
            night_taken: 0,
            remembered: false,
            seen: vec![],
            host: false,
            captives: vec![],
            heard: vec![],
        });
        w.rebuild_caches();
        w.ensure_nav();
        (w, a, b, member)
    }

    fn community(w: &World, c: CommunityId) -> &hf_sim::society::Community {
        w.communities.iter().find(|x| x.id == c).unwrap()
    }

    fn stamped(w: &World, c: CommunityId) -> bool {
        community(w, c).threatened > 0
    }

    #[test]
    fn a_witness_of_a_far_settlement_beside_the_band_alerts_their_own_settlement() {
        let (mut w, a, b, _) = camped_by_b(7417);
        // One of A's people is out beside the camp: six tiles from the band, forty from home.
        w.arrive_party(1, TilePos::new(44, 30, 2), Some(a));
        hf_sim::threat::step(&mut w);
        assert!(
            w.bands[0].sighted,
            "the band was seen: {:?}",
            w.events.pending
        );
        assert!(stamped(&w, a), "the witness's own settlement is alerted");
        assert!(stamped(&w, b), "and the one at whose door the band camps");
    }

    #[test]
    fn a_witness_of_the_settlement_the_band_camps_by_alerts_it_and_not_the_far_one() {
        let (mut w, a, b, _) = camped_by_b(7417);
        w.arrive_party(1, TilePos::new(52, 30, 2), Some(b));
        hf_sim::threat::step(&mut w);
        assert!(w.bands[0].sighted);
        assert!(stamped(&w, b));
        assert!(!stamped(&w, a), "nobody of A saw anything");
    }

    #[test]
    fn with_the_nearer_settlement_gone_the_far_witness_alone_is_alerted() {
        let (mut w, a, b, _) = camped_by_b(7417);
        w.communities
            .iter_mut()
            .find(|c| c.id == b)
            .unwrap()
            .dissolved = true;
        w.arrive_party(1, TilePos::new(44, 30, 2), Some(a));
        hf_sim::threat::step(&mut w);
        assert!(stamped(&w, a));
        assert!(!stamped(&w, b), "a dissolved settlement is not alerted");
    }

    /// A raider back at camp with the food it took from the settlement the band is raiding
    /// (the first one, A: `home` of the band step), the camp being by B.
    #[test]
    fn a_raid_on_a_settlement_alerts_the_one_raided_beside_the_one_nearest_the_camp() {
        let (mut w, a, b, member) = camped_by_b(7417);
        // Nobody to see them: the sighting is not what is under test.
        w.bands[0].sighted = true;
        let item = w.create_item(
            ItemKind::Berries,
            3,
            ItemPlace::Carried(member),
            0.6,
            "scenario",
        );
        w.bands[0].raiders = vec![(member, item)];
        hf_sim::threat::step(&mut w);
        assert!(w.bands[0].taken > 0, "the raider handed over what it took");
        assert!(stamped(&w, a), "A's stores were raided");
        assert!(stamped(&w, b), "and B is the one the camp is nearest");
    }

    #[test]
    fn a_settler_of_a_far_settlement_who_fights_a_raider_alerts_their_own() {
        let mut found = None;
        // Whether a raider will stand and fight is drawn from the world's streams by the tick:
        // find a tick at which this one does.
        for n in 0..40u64 {
            let (mut w, a, b, member) = camped_by_b(7417);
            w.meta.tick += n * hf_sim::threat::BAND_STEP;
            let tick = w.meta.tick;
            w.bands[0].sighted = true;
            w.bands[0].state = BandState::Camped(tick);
            let ids = w.arrive_party(1, TilePos::new(50, 31, 2), Some(a));
            let s = ids[0];
            let i = w.agents.iter().position(|x| x.id == member).unwrap();
            w.agents[i].pos = TilePos::new(50, 30, 2);
            let si = w.agents.iter().position(|x| x.id == s).unwrap();
            w.agents[si].pos = TilePos::new(50, 31, 2);
            w.bands[0].pursuits = vec![(s, member, tick)];
            hf_sim::threat::step(&mut w);
            let si = w.agents.iter().position(|x| x.id == s).unwrap();
            if w.agents[si].fought_at == tick {
                found = Some((w, a, b));
                break;
            }
        }
        let (w, a, b) = found.expect("some tick has the raider stand and fight");
        assert!(stamped(&w, a), "the settler's own settlement is alerted");
        assert!(stamped(&w, b), "and the one nearest the fight");
    }
}

/// W1399: a welcome already under way is not chosen and recorded again. A settler sent out to
/// the strangers' camp who is pulled off the walk (a drink, a meal) goes back to it, or drops
/// it; the choice is on record once per errand, not once per interruption.
#[test]
fn an_interrupted_welcome_is_resumed_not_chosen_and_recorded_again() {
    let mut most = 0;
    let mut errands = 0;
    for seed in [3u64, 11] {
        let mut w = hungry_neighbour(seed);
        hold_all(
            &mut w,
            &[
                (Topic::Strangers, -0.9),
                (Topic::Hunger, -0.9),
                (Topic::Violence, -0.9),
            ],
        );
        // One errand is one person to one band: a second band camping later is a new errand.
        let mut chose: std::collections::BTreeMap<(hf_sim::ids::AgentId, u32), u32> =
            Default::default();
        for _ in 0..12 * TICKS_PER_DAY {
            w.step();
            for e in &w.last_events {
                if let EventKind::Chose { agent, what, .. } = &e.kind {
                    if what == "went out to the strangers' camp" {
                        let band = w
                            .bands
                            .iter()
                            .find(|b| b.envoys.contains(agent))
                            .map_or(u32::MAX, |b| b.id);
                        *chose.entry((*agent, band)).or_default() += 1;
                    }
                }
            }
            // Something pulls each envoy off the walk every hour (a drink, a meal, a word).
            if w.meta.tick.is_multiple_of(TICKS_PER_HOUR) {
                let envoys: Vec<_> = w.bands.iter().flat_map(|b| b.envoys.clone()).collect();
                for a in w.agents.iter_mut().filter(|a| envoys.contains(&a.id)) {
                    a.activity = hf_sim::mind::Activity::Idle;
                }
            }
        }
        errands += chose.len();
        most = most.max(chose.values().copied().max().unwrap_or(0));
    }
    assert!(errands >= 1, "someone went out to the strangers");
    assert!(most <= 1, "one errand is recorded once, not {most} times");
}
