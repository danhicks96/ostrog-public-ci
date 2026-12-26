//! #2066: `Knowledge::note_heard` says it kept a record only when the record is in the map.
//!
//! The call stamps what was told with the teller's own sighting tick, so heard news can be older
//! than anything the listener holds. A mind already at its cap forgets the oldest thing of the kind
//! that is over its budget when it takes a new one in, and for news older than the rest of its kind
//! that oldest thing is the record just put in. The call still answered "kept", and the teller's
//! report was written for a belief the listener did not hold.
//!
//! The answer now reads the map after the record is in and the forgetting is done.

use hf_sim::ids::{AgentId, ItemId, StructureId, TilePos};
use hf_sim::mind::knowledge::{Knowledge, Known, ITEM_CAP, PEOPLE_CAP, PLACE_CAP};
use hf_sim::mind::{Activity, Skill};
use hf_sim::systems::act;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn at(x: i32) -> TilePos {
    TilePos::new(x, 0, 2)
}

/// A mind filled exactly to its cap: every budget full, the places seen at ticks 400 to 400 + 191.
fn full_mind() -> Knowledge {
    let mut k = Knowledge::default();
    for n in 0..ITEM_CAP as u32 {
        k.note(Known::Item(ItemId(n)), at(n as i32), 1_000 + n as u64, 0);
    }
    for n in 0..PEOPLE_CAP as u32 {
        k.note(Known::Agent(AgentId(n)), at(n as i32), 1_000 + n as u64, 0);
    }
    for n in 0..PLACE_CAP as u32 {
        k.note(
            Known::Structure(StructureId(n)),
            at(n as i32),
            400 + n as u64,
            0,
        );
    }
    assert_eq!(k.map.len(), ITEM_CAP + PEOPLE_CAP + PLACE_CAP);
    k
}

#[test]
fn news_older_than_everything_a_full_mind_holds_of_its_kind_is_not_kept_and_says_so() {
    // The issue's case: a water record stamped at tick 50, older than every place held.
    let mut k = full_mind();
    let water = Known::Water(at(9));
    let kept = k.note_heard(water, at(9), 50, 0, 0.6);
    assert!(!kept, "it was forgotten in the same call");
    assert!(k.get(water).is_none(), "and it is not in the map");
}

#[test]
fn what_the_call_says_it_kept_is_in_the_map() {
    // The same, over every kind: whatever the answer, the map agrees with it.
    let mut k = full_mind();
    for (key, stamp) in [
        (Known::Water(at(9)), 50),
        (Known::FoodPlant(at(8)), 400),
        (Known::Item(ItemId(900)), 10),
        (Known::Agent(AgentId(900)), 10),
        (Known::Water(at(7)), 5_000),
        (Known::Item(ItemId(901)), 5_000),
    ] {
        let kept = k.note_heard(key, at(3), stamp, 0, 0.6);
        assert_eq!(kept, k.get(key).is_some(), "{key:?} stamped {stamp}");
    }
}

#[test]
fn news_newer_than_the_oldest_place_is_kept_and_the_oldest_place_is_forgotten() {
    // Control: a fresh stamp is kept, and the eviction falls on the oldest place instead.
    let mut k = full_mind();
    let water = Known::Water(at(9));
    assert!(k.note_heard(water, at(9), 600, 0, 0.6));
    assert!(k.get(water).is_some());
    assert!(
        k.get(Known::Structure(StructureId(0))).is_none(),
        "the oldest place went"
    );
    assert_eq!(k.map.len(), ITEM_CAP + PEOPLE_CAP + PLACE_CAP);
}

#[test]
fn news_is_kept_by_a_mind_with_room() {
    // Control: below the cap nothing is forgotten, however old the news.
    let mut k = Knowledge::default();
    let water = Known::Water(at(9));
    assert!(k.note_heard(water, at(9), 50, 0, 0.6));
    assert!(k.get(water).is_some());
}

#[test]
fn news_of_a_place_already_known_replaces_it_and_is_kept() {
    // Control: a full mind that knows the place already takes newer news of it in without
    // forgetting anything.
    let mut k = full_mind();
    let key = Known::Structure(StructureId(5));
    assert!(k.note_heard(key, at(77), 900, 3, 0.6));
    let b = k.get(key).expect("kept");
    assert_eq!((b.pos, b.seen_tick), (at(77), 900));
    assert_eq!(k.map.len(), ITEM_CAP + PEOPLE_CAP + PLACE_CAP);
}

#[test]
fn news_no_newer_than_what_is_held_is_still_refused() {
    // Control: the refusal of stale news about a known thing is as it was.
    let mut k = full_mind();
    let key = Known::Structure(StructureId(5));
    assert!(!k.note_heard(key, at(77), 405, 3, 0.6));
    assert!(!k.note_heard(key, at(77), 100, 3, 0.6));
}

// The same through a telling: two friends talk, the one tells the other where the water is, and
// the listener's mind is full. The report the listener keeps of whom the news came from is kept
// only for news they hold.

const HOME: TilePos = TilePos::new(20, 20, 2);

fn valley() -> (World, usize, usize) {
    let mut w = World::generate(5470, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(2);
    let [a, b]: [usize; 2] =
        std::array::from_fn(|i| w.agents.iter().position(|x| x.id == ids[i]).unwrap());
    w.policy.learning = true;
    for i in [a, b] {
        let x = &mut w.agents[i];
        x.pos = HOME;
        x.activity = Activity::Idle;
        x.mood = 0.5;
        x.needs.hunger = 0.6;
        // Warm enough company that a talk ends in a telling.
        x.skills.states[Skill::Social as usize].xp = 110.0;
        x.skills.practise(Skill::Social, 0.0);
        x.knowledge = Default::default();
    }
    (w, a, b)
}

/// The listener holds a full mind: loose things and people at their budgets, and places at
/// theirs, all of them seen within the last two hours (so none is old enough to be dropped
/// before the news arrives).
fn fill(w: &mut World, listener: usize, teller: usize) {
    let now = w.meta.tick;
    let teller_id = w.agents[teller].id;
    let k = &mut w.agents[listener].knowledge;
    for n in 0..ITEM_CAP as u32 {
        k.note(
            Known::Item(ItemId(9_000 + n)),
            HOME,
            now - 100 - n as u64,
            0,
        );
    }
    k.note(Known::Agent(teller_id), HOME, now - 50, 0);
    for n in 1..PEOPLE_CAP as u32 {
        k.note(
            Known::Agent(AgentId(9_000 + n)),
            HOME,
            now - 100 - n as u64,
            0,
        );
    }
    for n in 0..PLACE_CAP as u32 {
        k.note(
            Known::Structure(StructureId(9_000 + n)),
            HOME.offset(3, 3, 0),
            now - 2 * TICKS_PER_HOUR + n as u64,
            0,
        );
    }
    assert_eq!(k.map.len(), ITEM_CAP + PEOPLE_CAP + PLACE_CAP);
}

fn talk(w: &mut World, i: usize, j: usize) {
    let (x, y) = (w.agents[i].id, w.agents[j].id);
    let tick = w.meta.tick;
    for (n, other) in [(i, y), (j, x)] {
        let a = &mut w.agents[n];
        a.pos = HOME;
        a.relate(other, 0.9, 0.5, tick);
        a.activity = Activity::Talking {
            with: other,
            ticks_left: 1,
        };
    }
    act::step(w);
}

/// How many reports the listener keeps of news of `key`.
fn reports_of(w: &World, i: usize, key: Known) -> usize {
    let json = serde_json::to_value(&w.agents[i].experience).expect("serializes");
    let key = serde_json::to_value(key).expect("serializes");
    json["reports"]
        .as_array()
        .expect("a list")
        .iter()
        .filter(|r| r["key"] == key)
        .count()
}

#[test]
fn a_full_mind_told_of_water_seen_long_ago_keeps_no_report_of_it() {
    let (mut w, teller, listener) = valley();
    let water = Known::Water(HOME.offset(6, 0, 0));
    // Seen three hours ago: before every place the listener holds (all within the last two).
    let seen = w.meta.tick - 3 * TICKS_PER_HOUR;
    w.agents[teller]
        .knowledge
        .note(water, HOME.offset(6, 0, 0), seen, 0);
    fill(&mut w, listener, teller);
    talk(&mut w, teller, listener);
    assert!(
        w.agents[listener].knowledge.get(water).is_none(),
        "forgotten as it went in"
    );
    assert_eq!(
        reports_of(&w, listener, water),
        0,
        "a report of news they do not hold"
    );
}

#[test]
fn a_full_mind_told_of_water_seen_since_keeps_the_news_and_a_report_of_it() {
    // Control: the same telling with a fresh sighting is held, and its report is kept.
    let (mut w, teller, listener) = valley();
    let water = Known::Water(HOME.offset(6, 0, 0));
    let seen = w.meta.tick - 10;
    w.agents[teller]
        .knowledge
        .note(water, HOME.offset(6, 0, 0), seen, 0);
    fill(&mut w, listener, teller);
    talk(&mut w, teller, listener);
    assert!(w.agents[listener].knowledge.get(water).is_some());
    assert_eq!(reports_of(&w, listener, water), 1);
}

#[test]
fn a_mind_with_room_told_of_water_seen_long_ago_keeps_the_news_and_a_report_of_it() {
    // Control: an old sighting is still news to a mind that has room for it.
    let (mut w, teller, listener) = valley();
    let water = Known::Water(HOME.offset(6, 0, 0));
    let seen = w.meta.tick - 3 * TICKS_PER_HOUR;
    w.agents[teller]
        .knowledge
        .note(water, HOME.offset(6, 0, 0), seen, 0);
    talk(&mut w, teller, listener);
    assert!(w.agents[listener].knowledge.get(water).is_some());
    assert_eq!(reports_of(&w, listener, water), 1);
}
