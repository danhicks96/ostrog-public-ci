//! OST-111: the storyteller's daily read of how rich and how many the colony is.

use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::storyteller::READ_AT;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Put the clock one tick before the given day's read, so stepping a day reads first.
fn before_read(w: &mut World, day: u64) {
    w.meta.tick = day * TICKS_PER_DAY + READ_AT - 1;
}

#[test]
fn storyteller_reads_wealth_and_population() {
    let mut w = World::generate(1111, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let home = w.grid.surface(30, 30);
    w.meta.founding_site = home;
    w.rebuild_caches();
    w.meta.autoplan = false;
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    before_read(&mut w, day);
    let cid = w.found_community(home);
    w.arrive_party(10, home, Some(cid));
    w.drop_item(ItemKind::Meal, 30, home);
    assert_eq!(w.storyteller.grown, 0, "nothing is read before 04:30");

    w.run(TICKS_PER_DAY);
    let first = w.storyteller;
    assert_eq!(first.grown, 10);
    assert!(first.wealth >= 30.0, "wealth {} for 30 meals", first.wealth);

    before_read(&mut w, day + 1);
    w.arrive_party(20, home.offset(0, 4, 0), Some(cid));
    w.drop_item(ItemKind::Meal, 60, TilePos::new(home.x + 2, home.y, home.z));
    w.run(TICKS_PER_DAY);
    let second = w.storyteller;
    assert!(
        second.grown > first.grown,
        "grown {} -> {}",
        first.grown,
        second.grown
    );
    assert!(
        second.wealth > first.wealth,
        "wealth {} -> {}",
        first.wealth,
        second.wealth
    );
}

#[test]
fn tension_rises_with_losses_and_decays() {
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::generate(1112, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let home = w.grid.surface(30, 30);
    w.meta.founding_site = home;
    w.rebuild_caches();
    w.meta.autoplan = false;
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    before_read(&mut w, day);
    let cid = w.found_community(home);
    let ids = w.arrive_party(10, home, Some(cid));
    w.drop_item(ItemKind::Meal, 300, home);
    w.step();
    assert_eq!(w.storyteller.grown, 10);
    assert_eq!(
        w.storyteller.tension, 0.0,
        "a thriving valley starts untroubled"
    );

    // Mid-morning the next day, three grown members fall to their deaths.
    w.meta.tick = (day + 1) * TICKS_PER_DAY + 8 * TICKS_PER_HOUR - 1;
    for &id in &ids[..3] {
        assert!(w
            .agents
            .iter()
            .any(|a| a.id == id && a.alive && a.of_age(w.meta.tick)));
        hf_sim::systems::life::die(&mut w, id, "fell".into());
    }
    w.step();
    assert_eq!(
        w.storyteller.tension, 0.0,
        "tension is read at the daily 04:30 read, not mid-day"
    );

    // The next day's read feels the three losses and their hardships.
    before_read(&mut w, day + 2);
    w.step();
    let after_loss = w.storyteller.tension;
    assert!(
        after_loss >= 0.4,
        "three untimely deaths on one day raise tension to at least 0.4 the next day: {after_loss}"
    );

    // A full quiet day lets the evening faring check run; fed and seven strong,
    // the community is still thriving. Then nineteen more quiet reads.
    w.run(TICKS_PER_DAY);
    assert_eq!(w.communities[0].fate, 0, "still thriving after the losses");
    for quiet in 2..=20 {
        before_read(&mut w, day + 2 + quiet);
        w.step();
    }
    assert!(
        w.storyteller.tension < 0.1,
        "after 20 quiet days tension is below 0.1: {}",
        w.storyteller.tension
    );
}

#[test]
fn pending_losses_survive_a_reload_and_old_saves_default() {
    use hf_sim::save::{decode, encode, read, snapshot::Snapshot};
    use hf_sim::storyteller::Storyteller;
    use hf_sim::time::TICKS_PER_HOUR;

    let mut w = World::generate(1113, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let home = w.grid.surface(30, 30);
    w.meta.founding_site = home;
    w.rebuild_caches();
    w.meta.autoplan = false;
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    before_read(&mut w, day);
    let cid = w.found_community(home);
    let ids = w.arrive_party(6, home, Some(cid));
    w.drop_item(ItemKind::Meal, 120, home);
    w.step();
    assert_eq!(w.storyteller.tension, 0.0);

    w.meta.tick = (day + 1) * TICKS_PER_DAY + 10 * TICKS_PER_HOUR - 1;
    hf_sim::systems::life::die(&mut w, ids[0], "fell".into());
    w.step();

    // Saved between the death and the next 04:30 read, the pending loss is kept.
    let bytes = encode(&Snapshot::capture(&w)).unwrap();
    let mut back = decode(&bytes).unwrap().restore();
    before_read(&mut w, day + 1);
    before_read(&mut back, day + 1);
    w.step();
    back.step();
    assert_eq!(w.storyteller.tension, back.storyteller.tension);
    assert!(
        w.storyteller.tension >= 0.15,
        "the reloaded world still feels the loss at the next read: {}",
        w.storyteller.tension
    );

    // The archived v2 fixture predates the storyteller entirely.
    let fixture =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/saves/v2.hfsave");
    let (old, _) = read(&fixture).expect("pre-storyteller save loads");
    assert_eq!(old.storyteller, Storyteller::default());
}

/// A world with one living community of `n` and the clock one tick before `day`'s read.
fn valley(seed: u64, n: usize) -> (World, hf_sim::ids::CommunityId, TilePos, u64) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let home = w.grid.surface(30, 30);
    w.meta.founding_site = home;
    w.rebuild_caches();
    w.meta.autoplan = false;
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    before_read(&mut w, day);
    let cid = w.found_community(home);
    w.arrive_party(n, home, Some(cid));
    (w, cid, home, day)
}

/// One daily read at `day`, taken alone: the fates set by hand are not the evening check's.
fn read_on(w: &mut World, day: u64) {
    w.meta.tick = day * TICKS_PER_DAY + READ_AT;
    hf_sim::storyteller::step(w);
}

/// OST-112 (#29, D170): a failing valley's fate is a floor under the tension, 0.1 a stage, not a
/// sum added every day: a year at stage two sits at 0.2, and a fright above it fades back to it.
#[test]
fn a_failing_valleys_fate_is_a_floor_not_a_climb() {
    let (mut w, cid, _, day) = valley(1114, 6);
    w.communities.iter_mut().find(|c| c.id == cid).unwrap().fate = 2;
    for d in 0..30 {
        read_on(&mut w, day + d);
        assert!(
            (w.storyteller.tension - 0.2).abs() < 1e-6,
            "day {d}: tension {} at stage two",
            w.storyteller.tension
        );
    }
    // A fright raises it above the floor, and it fades back down to the floor, not below it.
    w.storyteller.tension = 0.9;
    read_on(&mut w, day + 30);
    assert!(
        (w.storyteller.tension - 0.81).abs() < 1e-5,
        "{}",
        w.storyteller.tension
    );
    for d in 31..80 {
        read_on(&mut w, day + d);
    }
    assert!(
        (w.storyteller.tension - 0.2).abs() < 1e-6,
        "fades to the floor: {}",
        w.storyteller.tension
    );
    // A thriving one has no floor.
    w.communities.iter_mut().find(|c| c.id == cid).unwrap().fate = 0;
    for d in 80..160 {
        read_on(&mut w, day + d);
    }
    assert!(w.storyteller.tension < 0.01, "{}", w.storyteller.tension);
}

/// OST-112 (#29, D170): only a living community's fate counts. One dissolved, and one with
/// nobody left in it, keep the fate they died with and weigh nothing; the one still living
/// is read alone.
#[test]
fn the_fate_of_a_dissolved_or_empty_community_weighs_nothing() {
    let (mut w, cid, home, day) = valley(1115, 6);
    let far = home.offset(20, 20, 0);
    let dissolved = w.found_community(far);
    let empty = w.found_community(far.offset(5, 0, 0));
    for (id, fate) in [(dissolved, 3), (empty, 3), (cid, 1)] {
        w.communities.iter_mut().find(|c| c.id == id).unwrap().fate = fate;
    }
    w.communities
        .iter_mut()
        .find(|c| c.id == dissolved)
        .unwrap()
        .dissolved = true;
    for d in 0..10 {
        read_on(&mut w, day + d);
        assert!(
            (w.storyteller.tension - 0.1).abs() < 1e-6,
            "day {d}: only the living community's stage one counts: {}",
            w.storyteller.tension
        );
    }
}

/// OST-112 (#29): a death of old age is no loss to be anxious over: three of them in a day
/// leave the tension where it was.
#[test]
fn deaths_of_old_age_raise_no_tension() {
    use hf_sim::time::TICKS_PER_HOUR;
    let (mut w, _, _, day) = valley(1116, 10);
    w.drop_item(ItemKind::Meal, 300, w.meta.founding_site);
    w.step();
    assert_eq!(w.storyteller.tension, 0.0);
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.alive)
        .map(|a| a.id)
        .take(3)
        .collect();
    w.meta.tick = (day + 1) * TICKS_PER_DAY + 8 * TICKS_PER_HOUR - 1;
    for id in ids {
        hf_sim::systems::life::die(&mut w, id, "old age".into());
    }
    w.step();
    before_read(&mut w, day + 2);
    w.step();
    assert_eq!(
        w.storyteller.tension, 0.0,
        "three old-age deaths in a day raise nothing: {}",
        w.storyteller.tension
    );
}

/// A band camped nowhere, with nobody left in it, leaving: the next band step takes it off the
/// books and says so.
fn leaving_band(w: &mut World, id: u32, taken: u32, lost: u32) {
    use hf_sim::threat::{Band, BandState};
    let tick = w.meta.tick;
    w.bands.push(Band {
        id,
        site: w.overworld.sites[0].id,
        site_name: "Tollmoor".into(),
        members: Vec::new(),
        size: 3,
        camp: TilePos::new(8, 8, 2),
        state: BandState::Leaving,
        formed: tick,
        want: 18,
        taken,
        lost,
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
}

/// Step until the band has left, and say at which tick it was told.
fn until_left(w: &mut World, band: u32) -> u64 {
    for _ in 0..hf_sim::threat::BAND_STEP * 2 {
        w.step();
        if let Some(e) = w.last_events.iter().find(
            |e| matches!(e.kind, hf_sim::events::EventKind::BandLeft { band: b, .. } if b == band),
        ) {
            return e.tick;
        }
    }
    panic!("band {band} never left");
}

/// OST-123 (#40): the end of a crisis is noted. A band that leaves having taken six portions
/// sets `last_crisis_end` to that tick; one that leaves having taken nothing and lost nobody
/// leaves it where it was; one that left with members lost sets it again.
#[test]
fn a_crisis_end_is_recorded() {
    let (mut w, _, _, _) = valley(1117, 6);
    w.meta.tick = 3 * TICKS_PER_DAY;
    assert_eq!(w.storyteller.last_crisis_end, 0);

    leaving_band(&mut w, 41, 6, 0);
    let left = until_left(&mut w, 41);
    assert_eq!(
        w.storyteller.last_crisis_end, left,
        "a band that took six portions ends a crisis the tick it leaves"
    );

    w.meta.tick = 5 * TICKS_PER_DAY;
    leaving_band(&mut w, 42, 0, 0);
    until_left(&mut w, 42);
    assert_eq!(
        w.storyteller.last_crisis_end, left,
        "a band that took nothing and lost nobody moves nothing"
    );

    w.meta.tick = 7 * TICKS_PER_DAY;
    leaving_band(&mut w, 43, 0, 2);
    let later = until_left(&mut w, 43);
    assert!(later > left);
    assert_eq!(
        w.storyteller.last_crisis_end, later,
        "a band that lost members to the valley's defence ends one too"
    );
}

/// D184: a band that left with one berry ended no crisis (and two portions are under the floor
/// too); six portions end one, as `a_crisis_end_is_recorded` has it. With the valley's stores
/// swollen to a thousand portions, six are under one part in twenty and end none either.
#[test]
fn a_band_that_took_next_to_nothing_ends_no_crisis() {
    let (mut w, _, home, _) = valley(1117, 6);
    w.meta.tick = 3 * TICKS_PER_DAY;
    for (id, taken) in [(51u32, 1u32), (52, 2)] {
        leaving_band(&mut w, id, taken, 0);
        until_left(&mut w, id);
        assert_eq!(
            w.storyteller.last_crisis_end, 0,
            "a band that took {taken} ended a crisis"
        );
        w.meta.tick += TICKS_PER_DAY;
    }
    w.drop_item(hf_sim::items::ItemKind::Meal, 1000, home);
    leaving_band(&mut w, 53, 6, 0);
    until_left(&mut w, 53);
    assert_eq!(
        w.storyteller.last_crisis_end, 0,
        "six portions out of a thousand ended a crisis"
    );
}

/// OST-123 (#40): a band that was let eat and lost nobody came as guests and ends no crisis,
/// though it took portions; a siege ending does, whether the host went home sated or gave it up.
#[test]
fn guests_end_no_crisis_but_a_siege_over_does() {
    use hf_sim::siege::Ending;
    let (mut w, _, _, _) = valley(1118, 6);
    w.meta.tick = 3 * TICKS_PER_DAY;
    leaving_band(&mut w, 51, 6, 0);
    w.bands.last_mut().unwrap().welcomed = true;
    until_left(&mut w, 51);
    assert_eq!(
        w.storyteller.last_crisis_end, 0,
        "a welcomed band that took portions and lost nobody moves nothing"
    );

    for (id, day, why) in [
        (52u32, 5u64, Ending::Sated),
        (53, 7, Ending::DrivenOff),
        (54, 9, Ending::WallHeld),
        (55, 11, Ending::Tired),
    ] {
        w.meta.tick = day * TICKS_PER_DAY;
        leaving_band(&mut w, id, 0, 0);
        let k = w.bands.iter().position(|b| b.id == id).unwrap();
        let ended = w.meta.tick;
        hf_sim::siege::ended(&mut w, k, ended - 2 * TICKS_PER_DAY, why);
        w.bands.remove(k);
        w.step();
        assert_eq!(
            w.storyteller.last_crisis_end, ended,
            "a siege ending {why:?} ends a crisis"
        );
    }
}

/// OST-113 (#30, D205): the same twenty people under each deity for forty daily reads. Hask holds
/// more threat points than Aun; Mirre's daily gains differ from one day to the next while Aun's
/// are the same each day; each stays within its cap every day.
#[test]
fn points_accrue_by_deity() {
    use hf_sim::engine::Engine;
    use hf_sim::storyteller::{accrual, POINTS_PER_GROWN};
    let run = |engine: Engine| -> Vec<f32> {
        let (mut w, _, _, day) = valley(5113, 20);
        w.meta.engine = engine;
        let mut held = Vec::new();
        for d in 0..40 {
            read_on(&mut w, day + d);
            assert_eq!(w.storyteller.grown, 20);
            let (_, cap) = accrual(engine, w.meta.seed, day + d, 20);
            assert!(
                w.storyteller.points <= cap + 1e-3,
                "{engine}: {} over its cap {cap} on day {d}",
                w.storyteller.points
            );
            held.push(w.storyteller.points);
        }
        held
    };
    let (aun, hask, mirre) = (
        run(Engine::Steady),
        run(Engine::Relentless),
        run(Engine::Whimsical),
    );
    assert!(
        hask[39] > aun[39],
        "Hask {} against Aun {} after forty days",
        hask[39],
        aun[39]
    );
    assert!(mirre[39] > 0.0);
    // The gains of the days before any cap bites: Aun's are one amount, Mirre's are not.
    let gains = |v: &[f32]| -> Vec<f32> {
        (0..6)
            .map(|d| v[d] - if d == 0 { 0.0 } else { v[d - 1] })
            .collect()
    };
    let sd = |g: &[f32]| {
        let m = g.iter().sum::<f32>() / g.len() as f32;
        (g.iter().map(|x| (x - m).powi(2)).sum::<f32>() / g.len() as f32).sqrt()
    };
    let (ga, gm) = (gains(&aun), gains(&mirre));
    assert!(sd(&ga) < 1e-3, "Aun gives the same each day: {ga:?}");
    assert!((ga[0] - POINTS_PER_GROWN * 20.0).abs() < 1e-3, "{ga:?}");
    assert!(sd(&gm) > 0.1, "Mirre's days differ: {gm:?}");
    // Nobody grown, nothing given.
    let (mut w, _, _, day) = valley(5114, 0);
    w.meta.engine = Engine::Relentless;
    read_on(&mut w, day);
    assert_eq!(w.storyteller.points, 0.0);
}

/// W1128 (#27): under Hask the broken are let be: while a living community is failing or
/// collapsed (fate 2 or 3) the daily read adds no threat points, and holds what it has; they
/// rise again once the fate drops below 2. Aun and Mirre are not changed by fate. A dissolved
/// community's old fate does not count.
#[test]
fn hask_adds_no_points_while_the_colony_is_broken() {
    use hf_sim::engine::Engine;
    let held = |engine: Engine, fate: u8| -> (f32, f32) {
        let (mut w, cid, _, day) = valley(5128, 20);
        w.meta.engine = engine;
        for d in 0..3 {
            read_on(&mut w, day + d);
        }
        let before = w.storyteller.points;
        assert!(before > 0.0, "{engine} gathers points at fate 0");
        w.communities.iter_mut().find(|c| c.id == cid).unwrap().fate = fate;
        for d in 3..10 {
            read_on(&mut w, day + d);
        }
        (before, w.storyteller.points)
    };
    for fate in [2, 3] {
        let (before, after) = held(Engine::Relentless, fate);
        assert_eq!(before, after, "Hask holds its points at fate {fate}");
    }
    let (before, after) = held(Engine::Relentless, 1);
    assert!(after > before, "Hask gathers again below fate 2");
    for engine in [Engine::Steady, Engine::Whimsical] {
        let (before, after) = held(engine, 3);
        assert!(after > before, "{engine} is not changed by fate");
    }
    // A dissolved community keeps the fate it died with and does not count.
    let (mut w, cid, _, day) = valley(5129, 20);
    w.meta.engine = Engine::Relentless;
    let other = w.found_community(TilePos::new(50, 50, 2));
    {
        let c = w.communities.iter_mut().find(|c| c.id == other).unwrap();
        c.fate = 3;
        c.dissolved = true;
    }
    let _ = cid;
    for d in 0..5 {
        read_on(&mut w, day + d);
    }
    assert!(
        w.storyteller.points > 0.0,
        "a dissolved colony's fate is ignored"
    );
}
