//! #1619: the Chronicle's story of a hard stretch names one trouble as the cause of another only
//! where the two are in the same settlement, and the hunger and wounds it counts are counted
//! settlement by settlement. A fed person's fever is not blamed on hunger elsewhere, a fall is
//! not blamed on a fire, and one starving person in each of two settlements is no hunger.

use hf_sim::agents::Species;
use hf_sim::body::{Illness, Part, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::systems::hazards::Fire;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Two settlements of `n` fed, well, unhurt people each, on a still mild day at the half hour
/// the arcs look. Returns the world and the people of each, by index.
fn two(seed: u64, n: usize) -> (World, [CommunityId; 2], [Vec<usize>; 2]) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.found_party(n);
    let a = w.communities[0].id;
    let other = TilePos::new(50, 50, w.communities[0].home.z);
    let b = w.found_community(other);
    for k in 0..n {
        let id = w.spawn_agent(Species::Person, TilePos::new(48 + k as i32, 50, other.z));
        let i = w.agents.iter().position(|x| x.id == id).unwrap();
        w.agents[i].community = Some(b);
    }
    w.meta.tick = 40 * TICKS_PER_DAY + 9 * TICKS_PER_HOUR + 31;
    w.weather.temperature_c = 10.0;
    w.fires.clear();
    let mut of = [Vec::new(), Vec::new()];
    for (i, p) in w.agents.iter_mut().enumerate() {
        if p.species != Species::Person {
            continue;
        }
        p.alive = true;
        p.band = None;
        p.needs.hunger = 1.0;
        p.body.illness = None;
        p.body.wounds.clear();
        if p.community == Some(a) {
            of[0].push(i);
        } else if p.community == Some(b) {
            of[1].push(i);
        }
    }
    assert_eq!((of[0].len(), of[1].len()), (n, n));
    (w, [a, b], of)
}

fn starve(w: &mut World, i: usize) {
    w.agents[i].needs.hunger = 0.05;
}

fn fall(w: &mut World, i: usize) {
    hf_sim::systems::health::wound(
        w,
        i,
        Part::LEG_L,
        WoundKind::Break,
        0.6,
        0.0,
        "a fall",
        None,
    );
    assert!(w.agents[i].body.needs_care());
}

fn burn(w: &mut World, i: usize) {
    hf_sim::systems::health::wound(
        w,
        i,
        Part::LEG_L,
        WoundKind::Burn,
        0.6,
        0.0,
        "in the fire",
        None,
    );
    assert!(w.agents[i].body.needs_care());
}

fn fall_ill(w: &mut World, i: usize) {
    w.agents[i].body.illness = Some(Illness {
        severity: 0.3,
        since: w.meta.tick,
        kind: Default::default(),
        treated: None,
    });
}

fn a_fire(w: &mut World) {
    let at = TilePos::new(40, 40, w.communities[0].home.z);
    w.fires.push(Fire {
        pos: at,
        left: 100_000,
        since: w.meta.tick,
    });
}

/// One look of the arcs an hour on: the turns it records, as (new trouble, going on, cause).
fn look(w: &mut World) -> Vec<(String, Vec<String>, Option<String>)> {
    w.meta.tick += TICKS_PER_HOUR;
    w.events.drain();
    hf_sim::arcs::step(w);
    w.events
        .drain()
        .into_iter()
        .filter_map(|e| match e.kind {
            EventKind::ArcTurn {
                now,
                during,
                because,
            } => Some((now, during, because)),
            _ => None,
        })
        .collect()
}

/// The first look, which only begins the stretch.
fn begin(w: &mut World) {
    assert!(look(w).is_empty());
    assert!(!w.arc.now.is_empty(), "a stretch has begun");
}

fn only(
    turns: Vec<(String, Vec<String>, Option<String>)>,
    now: &str,
    during: &str,
) -> Option<String> {
    assert_eq!(turns.len(), 1, "{turns:?}");
    assert_eq!(turns[0].0, now, "{turns:?}");
    assert_eq!(turns[0].1, vec![during.to_string()], "{turns:?}");
    turns[0].2.clone()
}

const SEEDS: [u64; 2] = [61901, 61902];

#[test]
fn hunger_in_one_settlement_does_not_explain_a_fever_in_another() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        starve(&mut w, of[0][0]);
        starve(&mut w, of[0][1]);
        begin(&mut w);
        fall_ill(&mut w, of[1][0]); // fully fed, in the other settlement
        let because = only(look(&mut w), "fever in the houses", "hunger");
        assert_eq!(because, None, "seed {seed}");
    }
}

#[test]
fn hunger_and_fever_in_one_settlement_still_name_the_cause() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        starve(&mut w, of[0][0]);
        starve(&mut w, of[0][1]);
        begin(&mut w);
        fall_ill(&mut w, of[0][2]); // fed, but of the same settlement
        let because = only(look(&mut w), "fever in the houses", "hunger");
        assert_eq!(
            because.as_deref(),
            Some("people are weak from hunger"),
            "seed {seed}"
        );
    }
}

#[test]
fn a_fever_in_one_settlement_does_not_explain_hunger_in_another() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        fall_ill(&mut w, of[1][0]);
        begin(&mut w);
        starve(&mut w, of[0][0]);
        starve(&mut w, of[0][1]);
        let because = only(look(&mut w), "hunger", "fever in the houses");
        assert_eq!(because, None, "seed {seed}");
        // The same two starving in the sick one's settlement: the sick cannot work.
        let (mut w, _, of) = two(seed, 5);
        fall_ill(&mut w, of[1][0]);
        begin(&mut w);
        starve(&mut w, of[1][1]);
        starve(&mut w, of[1][2]);
        let because = only(look(&mut w), "hunger", "fever in the houses");
        assert_eq!(
            because.as_deref(),
            Some("the sick cannot work"),
            "seed {seed}"
        );
    }
}

#[test]
fn one_starving_person_in_each_of_two_settlements_is_no_hunger() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        starve(&mut w, of[0][0]);
        starve(&mut w, of[1][0]);
        assert!(
            !hf_sim::arcs::troubles(&w).contains(&hf_sim::arcs::Trouble::Hunger),
            "seed {seed}"
        );
        // Two in one settlement is.
        starve(&mut w, of[1][1]);
        assert!(
            hf_sim::arcs::troubles(&w).contains(&hf_sim::arcs::Trouble::Hunger),
            "seed {seed}"
        );
    }
}

#[test]
fn one_starving_person_in_a_settlement_of_three_is_still_hunger() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 3);
        starve(&mut w, of[1][0]);
        assert!(
            hf_sim::arcs::troubles(&w).contains(&hf_sim::arcs::Trouble::Hunger),
            "seed {seed}"
        );
    }
}

#[test]
fn falls_are_not_blamed_on_a_fire() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        a_fire(&mut w);
        begin(&mut w);
        fall(&mut w, of[0][0]);
        fall(&mut w, of[0][1]);
        let because = only(look(&mut w), "people hurt", "fire");
        assert_eq!(because, None, "seed {seed}");
    }
}

#[test]
fn burns_are_still_blamed_on_a_fire() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        a_fire(&mut w);
        begin(&mut w);
        burn(&mut w, of[0][0]);
        fall(&mut w, of[0][1]);
        let because = only(look(&mut w), "people hurt", "fire");
        assert_eq!(
            because.as_deref(),
            Some("the fire caught people"),
            "seed {seed}"
        );
    }
}

#[test]
fn one_hurt_person_in_each_of_two_settlements_is_no_hurt_trouble() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        fall(&mut w, of[0][0]);
        fall(&mut w, of[1][0]);
        assert!(
            !hf_sim::arcs::troubles(&w).contains(&hf_sim::arcs::Trouble::Hurt),
            "seed {seed}"
        );
        fall(&mut w, of[1][1]);
        assert!(
            hf_sim::arcs::troubles(&w).contains(&hf_sim::arcs::Trouble::Hurt),
            "seed {seed}"
        );
    }
}

#[test]
fn wounds_gone_bad_need_the_fever_in_the_wounded_settlement() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        fall(&mut w, of[0][0]);
        fall(&mut w, of[0][1]);
        begin(&mut w);
        fall_ill(&mut w, of[1][0]);
        let because = only(look(&mut w), "fever in the houses", "people hurt");
        assert_eq!(because, None, "seed {seed}");
        let (mut w, _, of) = two(seed, 5);
        fall(&mut w, of[0][0]);
        fall(&mut w, of[0][1]);
        begin(&mut w);
        fall_ill(&mut w, of[0][2]);
        let because = only(look(&mut w), "fever in the houses", "people hurt");
        assert_eq!(because.as_deref(), Some("wounds went bad"), "seed {seed}");
    }
}

#[test]
fn simultaneous_troubles_are_still_reported_without_a_cause() {
    // The turn itself, naming what else was going on, is kept; only the "because" is withheld.
    let (mut w, _, of) = two(61903, 5);
    starve(&mut w, of[0][0]);
    starve(&mut w, of[0][1]);
    begin(&mut w);
    fall_ill(&mut w, of[1][0]);
    let turns = look(&mut w);
    assert_eq!(turns.len(), 1, "{turns:?}");
    assert_eq!(turns[0].1, vec!["hunger".to_string()]);
    assert_eq!(w.arc.now.len(), 2, "both troubles are in the stretch");
    let _ = TICKS_PER_DAY;
}

/// An unwelcome band camped near the valley that has taken `taken` units.
fn band(w: &mut World, taken: u32) {
    use hf_sim::threat::{Band, BandState};
    let camp = w.communities[0].home;
    w.bands.push(Band {
        id: 9001,
        site: 0,
        site_name: "Elsewhere".into(),
        members: vec![],
        size: 4,
        camp,
        state: BandState::Camped(w.meta.tick),
        formed: w.meta.tick,
        want: 20,
        taken,
        lost: 0,
        sighted: true,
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
}

/// #1934: the stores are blamed only where the raided settlement is the hungry one.
#[test]
fn a_raid_on_one_settlement_does_not_explain_hunger_in_another() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        band(&mut w, 5);
        begin(&mut w);
        starve(&mut w, of[1][0]);
        starve(&mut w, of[1][1]);
        let because = only(look(&mut w), "hunger", "strangers camped near");
        assert_eq!(because, None, "seed {seed}");
        // Control: the raided (first) settlement going hungry is the stores.
        let (mut w, _, of) = two(seed, 5);
        band(&mut w, 5);
        begin(&mut w);
        starve(&mut w, of[0][0]);
        starve(&mut w, of[0][1]);
        let because = only(look(&mut w), "hunger", "strangers camped near");
        assert_eq!(
            because.as_deref(),
            Some("the strangers took from the stores"),
            "seed {seed}"
        );
    }
}

/// #1934: falls beside a peaceful camp are not fighting; a blow struck by a person is.
#[test]
fn falls_are_not_blamed_on_strangers_but_a_blow_is() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        band(&mut w, 0);
        begin(&mut w);
        fall(&mut w, of[1][0]);
        fall(&mut w, of[1][1]);
        let because = only(look(&mut w), "people hurt", "strangers camped near");
        assert_eq!(because, None, "seed {seed}");
        let (mut w, _, of) = two(seed, 5);
        band(&mut w, 0);
        begin(&mut w);
        let by = Some(w.agents[of[1][2]].id);
        for &i in &of[0][..2] {
            hf_sim::systems::health::wound(
                &mut w,
                i,
                Part::LEG_L,
                WoundKind::Break,
                0.6,
                0.0,
                "a blow",
                by,
            );
        }
        let because = only(look(&mut w), "people hurt", "strangers camped near");
        assert_eq!(
            because.as_deref(),
            Some("there has been fighting"),
            "seed {seed}"
        );
    }
}

/// #1934: a burn from days before the fire now burning is not this fire's work.
#[test]
fn a_stale_burn_is_not_blamed_on_a_new_fire() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        burn(&mut w, of[0][0]);
        w.meta.tick += 5 * TICKS_PER_DAY;
        a_fire(&mut w);
        begin(&mut w);
        fall(&mut w, of[0][1]);
        let because = only(look(&mut w), "people hurt", "fire");
        assert_eq!(because, None, "seed {seed}");
    }
}

/// #1931: hunger still listed in the held stretch, though no longer felt, is read where it was
/// felt: a fever in that settlement is weak from hunger, one in another is not.
#[test]
fn a_cause_held_through_the_unseen_hours_keeps_its_settlement() {
    for seed in SEEDS {
        for (who, expect) in [(0usize, Some("people are weak from hunger")), (1, None)] {
            let (mut w, _, of) = two(seed, 5);
            starve(&mut w, of[0][0]);
            starve(&mut w, of[0][1]);
            begin(&mut w);
            // They are fed; hunger is held, unseen, for the next hours.
            w.agents[of[0][0]].needs.hunger = 1.0;
            w.agents[of[0][1]].needs.hunger = 1.0;
            fall_ill(&mut w, of[who][2]);
            let because = only(look(&mut w), "fever in the houses", "hunger");
            assert_eq!(because.as_deref(), expect, "seed {seed} person of {who}");
        }
    }
}
