//! #1931: a trouble the Chronicle's stretch still holds after it has stopped showing in the
//! houses keeps the settlements it was last felt in, so a new trouble in the same settlement is
//! still blamed on it and one in another settlement is not. Hunger that eased an hour ago and
//! fever that has just broken are held for hours (see `arcs::step`); the cause used to be read
//! from the present houses alone, so a held trouble explained nothing.

use hf_sim::agents::Species;
use hf_sim::body::{Illness, Part, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::ids::{CommunityId, TilePos};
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

fn fall_ill(w: &mut World, i: usize) {
    w.agents[i].body.illness = Some(Illness {
        severity: 0.3,
        since: w.meta.tick,
        kind: Default::default(),
        treated: None,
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

const SEEDS: [u64; 2] = [193101, 193102];

fn feed(w: &mut World, i: usize) {
    w.agents[i].needs.hunger = 1.0;
}

fn recover(w: &mut World, i: usize) {
    w.agents[i].body.illness = None;
}

fn mend(w: &mut World, i: usize) {
    w.agents[i].body.wounds.clear();
}

/// Hunger felt in the first settlement, then eased: the stretch has begun and still holds it.
fn hunger_held_in_first(seed: u64) -> (World, [CommunityId; 2], [Vec<usize>; 2]) {
    let (mut w, c, of) = two(seed, 5);
    starve(&mut w, of[0][0]);
    starve(&mut w, of[0][1]);
    begin(&mut w);
    feed(&mut w, of[0][0]);
    feed(&mut w, of[0][1]);
    assert!(look(&mut w).is_empty());
    assert!(
        !hf_sim::arcs::troubles(&w).contains(&hf_sim::arcs::Trouble::Hunger),
        "the houses show no hunger now"
    );
    assert!(
        w.arc
            .now
            .iter()
            .any(|x| x.0 == hf_sim::arcs::Trouble::Hunger),
        "the stretch still holds it"
    );
    (w, c, of)
}

#[test]
fn held_hunger_still_explains_a_fever_in_the_same_settlement() {
    for seed in SEEDS {
        let (mut w, _, of) = hunger_held_in_first(seed);
        fall_ill(&mut w, of[0][2]);
        let because = only(look(&mut w), "fever in the houses", "hunger");
        assert_eq!(
            because.as_deref(),
            Some("people are weak from hunger"),
            "seed {seed}"
        );
    }
}

#[test]
fn held_hunger_does_not_explain_a_fever_in_another_settlement() {
    for seed in SEEDS {
        let (mut w, _, of) = hunger_held_in_first(seed);
        fall_ill(&mut w, of[1][0]);
        let because = only(look(&mut w), "fever in the houses", "hunger");
        assert_eq!(because, None, "seed {seed}");
    }
}

#[test]
fn hunger_kept_for_where_it_was_last_felt_not_where_it_began() {
    for seed in SEEDS {
        // Felt in the first settlement, then in the second only, then eased.
        let (mut w, _, of) = two(seed, 5);
        starve(&mut w, of[0][0]);
        starve(&mut w, of[0][1]);
        begin(&mut w);
        feed(&mut w, of[0][0]);
        feed(&mut w, of[0][1]);
        starve(&mut w, of[1][0]);
        starve(&mut w, of[1][1]);
        assert!(look(&mut w).is_empty());
        feed(&mut w, of[1][0]);
        feed(&mut w, of[1][1]);
        assert!(look(&mut w).is_empty());
        // A fever in the first settlement: hunger was last felt in the second.
        let mut first = w.clone();
        fall_ill(&mut first, of[0][2]);
        let because = only(look(&mut first), "fever in the houses", "hunger");
        assert_eq!(because, None, "seed {seed}");
        // A fever in the second: it was.
        fall_ill(&mut w, of[1][2]);
        let because = only(look(&mut w), "fever in the houses", "hunger");
        assert_eq!(
            because.as_deref(),
            Some("people are weak from hunger"),
            "seed {seed}"
        );
    }
}

#[test]
fn held_fever_still_explains_hunger_in_the_same_settlement() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        fall_ill(&mut w, of[1][0]);
        begin(&mut w);
        recover(&mut w, of[1][0]);
        assert!(look(&mut w).is_empty());
        starve(&mut w, of[1][1]);
        starve(&mut w, of[1][2]);
        let because = only(look(&mut w), "hunger", "fever in the houses");
        assert_eq!(
            because.as_deref(),
            Some("the sick cannot work"),
            "seed {seed}"
        );
        // The same hunger in the other settlement is not the held fever's.
        let (mut w, _, of) = two(seed, 5);
        fall_ill(&mut w, of[1][0]);
        begin(&mut w);
        recover(&mut w, of[1][0]);
        assert!(look(&mut w).is_empty());
        starve(&mut w, of[0][1]);
        starve(&mut w, of[0][2]);
        let because = only(look(&mut w), "hunger", "fever in the houses");
        assert_eq!(because, None, "seed {seed}");
    }
}

#[test]
fn held_wounds_still_explain_a_fever_in_the_same_settlement() {
    for seed in SEEDS {
        let (mut w, _, of) = two(seed, 5);
        fall(&mut w, of[0][0]);
        fall(&mut w, of[0][1]);
        begin(&mut w);
        mend(&mut w, of[0][0]);
        mend(&mut w, of[0][1]);
        assert!(look(&mut w).is_empty());
        let mut elsewhere = w.clone();
        fall_ill(&mut w, of[0][2]);
        let because = only(look(&mut w), "fever in the houses", "people hurt");
        assert_eq!(because.as_deref(), Some("wounds went bad"), "seed {seed}");
        fall_ill(&mut elsewhere, of[1][0]);
        let because = only(look(&mut elsewhere), "fever in the houses", "people hurt");
        assert_eq!(because, None, "seed {seed}");
    }
}

#[test]
fn a_trouble_still_felt_is_read_from_the_houses_as_before() {
    for seed in SEEDS {
        // Still starving in the first, a fever in the first: named, as it always was.
        let (mut w, _, of) = two(seed, 5);
        starve(&mut w, of[0][0]);
        starve(&mut w, of[0][1]);
        begin(&mut w);
        fall_ill(&mut w, of[0][2]);
        let because = only(look(&mut w), "fever in the houses", "hunger");
        assert_eq!(
            because.as_deref(),
            Some("people are weak from hunger"),
            "seed {seed}"
        );
        // Still starving in the first only, a fever in the second: not named.
        let (mut w, _, of) = two(seed, 5);
        starve(&mut w, of[0][0]);
        starve(&mut w, of[0][1]);
        begin(&mut w);
        fall_ill(&mut w, of[1][0]);
        let because = only(look(&mut w), "fever in the houses", "hunger");
        assert_eq!(because, None, "seed {seed}");
    }
}

#[test]
fn where_a_trouble_was_felt_is_forgotten_when_the_stretch_lets_it_go() {
    for seed in SEEDS {
        let (mut w, _, _) = hunger_held_in_first(seed);
        assert!(!w.arc.places.is_empty(), "held hunger remembers its place");
        // Nine hours unseen: past the eight a hunger is held.
        for _ in 0..9 {
            look(&mut w);
        }
        assert!(
            !w.arc
                .now
                .iter()
                .any(|x| x.0 == hf_sim::arcs::Trouble::Hunger),
            "hunger is let go"
        );
        assert!(w.arc.places.is_empty(), "seed {seed}: {:?}", w.arc.places);
    }
}

#[test]
fn a_save_from_before_the_places_were_kept_still_loads_and_names_none() {
    // The field is new: an old save has none and a held trouble then names no settlement.
    let old = r#"{"now":[],"since":0,"seen":[],"lost":0,"clear_since":0}"#;
    let arc: hf_sim::arcs::ArcState = serde_json::from_str(old).expect("an old arc state loads");
    assert!(arc.places.is_empty());
    // And an empty one writes nothing new, so a world with no held trouble saves as before.
    let back = serde_json::to_string(&arc).unwrap();
    assert!(!back.contains("places"), "{back}");
}

/// A valley with a single settlement of `n` fed, well, unhurt people, at the same hour as `two`.
fn one(seed: u64, n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.found_party(n);
    assert_eq!(w.communities.len(), 1, "one settlement in the valley");
    let home = w.communities[0].id;
    w.meta.tick = 40 * TICKS_PER_DAY + 9 * TICKS_PER_HOUR + 31;
    w.weather.temperature_c = 10.0;
    w.fires.clear();
    let mut of = Vec::new();
    for (i, p) in w.agents.iter_mut().enumerate() {
        if p.species != Species::Person {
            continue;
        }
        p.alive = true;
        p.band = None;
        p.needs.hunger = 1.0;
        p.body.illness = None;
        p.body.wounds.clear();
        assert_eq!(p.community, Some(home));
        of.push(i);
    }
    assert_eq!(of.len(), n);
    (w, of)
}

/// The single-settlement control (#1931): where the valley has one settlement, a trouble held
/// over still explains the new one, for each of the three held troubles.
#[test]
fn in_a_single_settlement_held_hunger_still_explains_a_fever() {
    for seed in SEEDS {
        let (mut w, of) = one(seed, 5);
        starve(&mut w, of[0]);
        starve(&mut w, of[1]);
        begin(&mut w);
        feed(&mut w, of[0]);
        feed(&mut w, of[1]);
        assert!(look(&mut w).is_empty());
        assert!(
            !hf_sim::arcs::troubles(&w).contains(&hf_sim::arcs::Trouble::Hunger),
            "the houses show no hunger now"
        );
        fall_ill(&mut w, of[2]);
        let because = only(look(&mut w), "fever in the houses", "hunger");
        assert_eq!(
            because.as_deref(),
            Some("people are weak from hunger"),
            "seed {seed}"
        );
    }
}

#[test]
fn in_a_single_settlement_held_fever_still_explains_hunger() {
    for seed in SEEDS {
        let (mut w, of) = one(seed, 5);
        fall_ill(&mut w, of[0]);
        begin(&mut w);
        recover(&mut w, of[0]);
        assert!(look(&mut w).is_empty());
        starve(&mut w, of[1]);
        starve(&mut w, of[2]);
        let because = only(look(&mut w), "hunger", "fever in the houses");
        assert_eq!(
            because.as_deref(),
            Some("the sick cannot work"),
            "seed {seed}"
        );
    }
}

#[test]
fn in_a_single_settlement_held_wounds_still_explain_a_fever() {
    for seed in SEEDS {
        let (mut w, of) = one(seed, 5);
        fall(&mut w, of[0]);
        fall(&mut w, of[1]);
        begin(&mut w);
        mend(&mut w, of[0]);
        mend(&mut w, of[1]);
        assert!(look(&mut w).is_empty());
        fall_ill(&mut w, of[2]);
        let because = only(look(&mut w), "fever in the houses", "people hurt");
        assert_eq!(because.as_deref(), Some("wounds went bad"), "seed {seed}");
    }
}

/// Once the stretch lets the held trouble go, a later one in the same lone settlement is not
/// blamed on it.
#[test]
fn in_a_single_settlement_a_trouble_let_go_explains_nothing() {
    for seed in SEEDS {
        let (mut w, of) = one(seed, 5);
        starve(&mut w, of[0]);
        starve(&mut w, of[1]);
        begin(&mut w);
        feed(&mut w, of[0]);
        feed(&mut w, of[1]);
        // Nine hours unseen: past the eight a hunger is held.
        for _ in 0..9 {
            look(&mut w);
        }
        assert!(
            !w.arc
                .now
                .iter()
                .any(|x| x.0 == hf_sim::arcs::Trouble::Hunger),
            "hunger is let go"
        );
        fall_ill(&mut w, of[2]);
        let turns = look(&mut w);
        assert!(
            turns
                .iter()
                .all(|t| t.2.as_deref() != Some("people are weak from hunger")),
            "seed {seed}: {turns:?}"
        );
    }
}
