//! P4 gates (docs/design-peoples.md section 11): each kind perceives with its own senses (sight
//! that the dark shortens unless their eyes are made for it, hearing through walls, a nose for
//! food), sleeps by its own cycle, feeds by its own diet, and feels heat and cold by its own
//! comfort.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind as K, ItemPlace};
use hf_sim::mind::knowledge::Known;
use hf_sim::species::{self, SpeciesId};
use hf_sim::time::{Calendar, TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material as M, Shape, Tile, TileFlags};
use hf_sim::World;

fn sp(key: &str) -> SpeciesId {
    species::by_key(key).unwrap()
}

fn flat(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w
}

/// One person of `kind` at `at`, awake and idle.
fn person(w: &mut World, kind: SpeciesId, at: TilePos) -> usize {
    let id = w.spawn_agent(Species::Person, at);
    species::give(w, id, kind, None);
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A minute of perception at `tick`.
fn look(w: &mut World, tick: u64) {
    for t in 0..20 {
        w.meta.tick = tick + t;
        hf_sim::systems::perceive::step(w);
    }
}

fn knows(w: &World, i: usize, k: Known) -> bool {
    w.agents[i].knowledge.get(k).is_some()
}

#[test]
fn the_dark_shortens_sight_unless_the_eyes_are_made_for_it() {
    let human = species::get(SpeciesId::HUMAN);
    let grisk = species::get(sp("grisk"));
    assert_eq!(human.sight_radius(1.0), 12);
    assert_eq!(human.sight_radius(0.0), 3);
    assert_eq!(
        grisk.sight_radius(0.0),
        12,
        "a Grisk sees in the dark as by day"
    );
    // In the game: food nine tiles off at night is seen by the Grisk, not the human.
    let mut w = flat(4201);
    let h = person(&mut w, SpeciesId::HUMAN, TilePos::new(20, 30, 2));
    let g = person(&mut w, sp("grisk"), TilePos::new(20, 32, 2));
    let a = w.create_item(
        K::Log,
        1,
        ItemPlace::Ground(TilePos::new(29, 30, 2)),
        0.5,
        "test",
    );
    let b = w.create_item(
        K::Log,
        1,
        ItemPlace::Ground(TilePos::new(29, 32, 2)),
        0.5,
        "test",
    );
    let night = 10 * TICKS_PER_DAY + 23 * TICKS_PER_HOUR;
    look(&mut w, night);
    assert!(
        !knows(&w, h, Known::Item(a)),
        "a human in the dark at nine tiles"
    );
    assert!(
        knows(&w, g, Known::Item(b)),
        "a Grisk in the dark at nine tiles"
    );
    // By day both see it.
    look(&mut w, 11 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR);
    assert!(knows(&w, h, Known::Item(a)));
}

fn wall(w: &mut World, x: i32, y0: i32, y1: i32) {
    for y in y0..=y1 {
        for z in [2, 3] {
            w.grid.set(
                TilePos::new(x, y, z),
                Tile {
                    material: M::STONE_BLOCK,
                    shape: Shape::Wall,
                    flags: TileFlags::NONE,
                },
            );
        }
    }
    w.rebuild_caches();
}

#[test]
fn hearing_and_smell_reach_through_walls() {
    let mut w = flat(4202);
    wall(&mut w, 25, 20, 40);
    let h = person(&mut w, SpeciesId::HUMAN, TilePos::new(22, 28, 2));
    let g = person(&mut w, sp("grisk"), TilePos::new(22, 32, 2));
    let s = person(&mut w, sp("screeling"), TilePos::new(22, 36, 2));
    // Someone awake behind the wall, within the Grisk's hearing (10) and nobody's sight.
    let other = person(&mut w, SpeciesId::HUMAN, TilePos::new(29, 32, 2));
    let oid = w.agents[other].id;
    // Meat behind the wall, within the Screeling's nose (6).
    let meat = w.create_item(
        K::RawMeat,
        2,
        ItemPlace::Ground(TilePos::new(27, 36, 2)),
        0.5,
        "test",
    );
    look(&mut w, 10 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR);
    assert!(
        !knows(&w, h, Known::Agent(oid)),
        "a human does not see through stone"
    );
    assert!(knows(&w, g, Known::Agent(oid)), "a Grisk hears them");
    assert!(
        knows(&w, s, Known::Item(meat)),
        "a Screeling smells the meat"
    );
    assert!(!knows(&w, h, Known::Item(meat)));
}

/// OST-906: `SawFire` required only distance (6 tiles), so a fire behind a wall was "seen"
/// without sight. Burning tiles 4 tiles away: a wall between blocks the thought, the open
/// does not.
#[test]
fn a_fire_behind_a_wall_is_not_seen() {
    let mut w = flat(4205);
    wall(&mut w, 25, 20, 40);
    let blocked = person(&mut w, SpeciesId::HUMAN, TilePos::new(22, 30, 2));
    let open = person(&mut w, SpeciesId::HUMAN, TilePos::new(34, 30, 2));
    w.fires.push(hf_sim::systems::hazards::Fire {
        pos: TilePos::new(26, 30, 2),
        left: 1000,
        since: 0,
    });
    w.fires.push(hf_sim::systems::hazards::Fire {
        pos: TilePos::new(30, 30, 2),
        left: 1000,
        since: 0,
    });
    w.meta.tick = 0;
    // A clear, moonless night, on purpose: this test is about the wall, not the weather
    // (#1741 made the sky part of the range, and a fogged new-moon sky leaves 3 tiles).
    w.force_weather = Some(hf_sim::systems::weather::Weather {
        sky: hf_sim::systems::weather::Sky::Clear,
        daylight: 0.0,
        ..Default::default()
    });
    hf_sim::systems::hazards::step(&mut w);
    let saw_fire = |w: &World, i: usize| {
        w.agents[i]
            .thoughts
            .list
            .iter()
            .any(|x| x.kind == hf_sim::mind::ThoughtKind::SawFire)
    };
    assert!(
        !saw_fire(&w, blocked),
        "a fire behind a wall, 4 tiles away, is not seen"
    );
    assert!(
        saw_fire(&w, open),
        "the same fire in the open, 4 tiles away, is seen"
    );
}

#[test]
fn a_nocturnal_people_sleeps_by_day() {
    let noon = 3 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    let midnight = 3 * TICKS_PER_DAY + 23 * TICKS_PER_HOUR;
    assert!(Calendar::rest_time(noon, true) && !Calendar::rest_time(noon, false));
    assert!(!Calendar::rest_time(midnight, true) && Calendar::rest_time(midnight, false));
    assert!(species::get(sp("grisk")).nocturnal());
    assert!(!species::get(SpeciesId::HUMAN).nocturnal());
}

#[test]
fn each_feeds_by_its_diet() {
    let human = species::get(SpeciesId::HUMAN);
    let screeling = species::get(sp("screeling"));
    assert_eq!(human.diet_factor(K::RawMeat), 1.0);
    assert!(screeling.diet_factor(K::RawMeat) > 1.0);
    assert!(screeling.diet_factor(K::Berries) < 1.0);
    // Through eating: the same meat fills a Screeling more than a human.
    let mut w = flat(4203);
    let h = person(&mut w, SpeciesId::HUMAN, TilePos::new(20, 30, 2));
    let s = person(&mut w, sp("screeling"), TilePos::new(24, 30, 2));
    let mut gain = Vec::new();
    for i in [h, s] {
        let at = w.agents[i].pos;
        let item = w.create_item(K::RawMeat, 1, ItemPlace::Ground(at), 0.5, "test");
        w.agents[i].needs.hunger = 0.2;
        w.agents[i].activity = hf_sim::mind::Activity::Eating {
            item,
            ticks_left: 1,
        };
        hf_sim::systems::act::step(&mut w);
        gain.push(w.agents[i].needs.hunger - 0.2);
    }
    assert!(gain[1] > gain[0] * 1.3, "{gain:?}");
}

#[test]
fn each_feels_heat_and_cold_by_its_comfort() {
    let mut w = flat(4204);
    let h = person(&mut w, SpeciesId::HUMAN, TilePos::new(20, 30, 2));
    let t = person(&mut w, sp("tharn"), TilePos::new(24, 30, 2));
    let s = person(&mut w, sp("screeling"), TilePos::new(28, 30, 2));
    let warmth_before: Vec<f32> = [h, t, s]
        .iter()
        .map(|i| w.agents[*i].needs.warmth)
        .collect();
    // 33 degrees at noon: the human (comfortable to 30 since the review of C38-C44) is hot,
    // the Tharn (to 36) is not.
    w.weather.temperature_c = 33.0;
    w.meta.tick = 20 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 300;
    hf_sim::systems::hazards::step(&mut w);
    let hot = |w: &World, i: usize| {
        w.agents[i]
            .thoughts
            .list
            .iter()
            .any(|x| x.kind == hf_sim::mind::ThoughtKind::Hot)
    };
    assert!(hot(&w, h) && !hot(&w, t));
    // 10 degrees: the cold-blooded Screeling (comfortable from 18) loses warmth, the human not.
    w.weather.temperature_c = 10.0;
    w.meta.tick += TICKS_PER_HOUR;
    hf_sim::systems::hazards::step(&mut w);
    assert!(w.agents[s].needs.warmth < warmth_before[2]);
    assert!(w.agents[h].needs.warmth >= warmth_before[0]);
}

/// OST-462 (#178), D111: a scream is heard by everyone with ears, cut by the walls between.
/// A wound at T makes a scream (loudness 16); each wall tile on the line costs 6 tiles of
/// reach, and keen hearing adds its radius. At 8 tiles: one wall leaves 10 tiles of reach
/// (heard), three leave none (not heard), and a Murrow's 14 brings it back to 12 (heard).
#[test]
fn a_scream_is_heard_through_one_wall_not_three() {
    use hf_sim::body::{Part, WoundKind};
    use hf_sim::mind::{Evidence, ObservationKind};
    let mut w = flat(4206);
    // One wall west of the scream, three east of it.
    wall(&mut w, 26, 20, 40);
    for x in [32, 34, 36] {
        wall(&mut w, x, 20, 40);
    }
    let at = TilePos::new(30, 30, 2);
    let victim = person(&mut w, SpeciesId::HUMAN, at);
    let one = person(&mut w, SpeciesId::HUMAN, TilePos::new(22, 30, 2));
    let three = person(&mut w, SpeciesId::HUMAN, TilePos::new(38, 30, 2));
    let murrow = person(&mut w, sp("murrow"), TilePos::new(38, 34, 2));
    // In the open, 12 tiles off along the gap between the walls' ends.
    let open = person(&mut w, SpeciesId::HUMAN, TilePos::new(30, 18, 2));
    // Out of reach in the open: 17 tiles.
    let far = person(&mut w, SpeciesId::HUMAN, TilePos::new(30, 47, 2));
    for (i, d) in [(one, 8), (three, 8), (murrow, 8), (open, 12), (far, 17)] {
        assert_eq!(w.agents[i].pos.dist(at), d);
    }
    w.meta.tick = 10 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    hf_sim::systems::health::wound(
        &mut w,
        victim,
        Part::TORSO,
        WoundKind::Cut,
        0.6,
        0.2,
        "test",
        None,
    );
    hf_sim::systems::flush::step(&mut w);
    hf_sim::systems::perceive::hear(&mut w);
    let heard = |w: &World, i: usize| {
        w.agents[i].learning.observations.iter().any(|o| {
            o.kind == ObservationKind::Noise
                && o.pos == at
                && o.evidence == Evidence::Direct
                && o.event.is_some()
        })
    };
    assert!(
        heard(&w, one),
        "a human behind one wall at 8 tiles hears the scream"
    );
    assert!(
        !heard(&w, three),
        "a human behind three walls at 8 tiles does not"
    );
    assert!(
        heard(&w, murrow),
        "a Murrow behind three walls at 8 tiles does"
    );
    assert!(heard(&w, open), "a human in the open at 12 tiles does");
    assert!(!heard(&w, far), "a human in the open at 17 tiles does not");
    assert!(
        !heard(&w, victim),
        "the one who screams does not hear it as a noise"
    );
    // The buffer is the tick's own: the next tick's pass hears nothing new.
    let before = w.agents[one].learning.observations.len();
    w.meta.tick += 1;
    hf_sim::systems::flush::step(&mut w);
    hf_sim::systems::perceive::hear(&mut w);
    assert_eq!(w.agents[one].learning.observations.len(), before);
}

/// OST-464 (#181): a parent who hears their child cry out goes to them. A child is wounded at
/// noon behind a wall 9 tiles from an awake parent (felt 15 of 16, the faintest scream heard):
/// within 100 ticks the parent is `Going` toward the child's tile. An unrelated adult of little
/// warmth, at the same distance behind the same wall, hears it as well and does not go.
#[test]
fn a_parent_goes_toward_a_childs_cry() {
    use hf_sim::body::{Part, WoundKind};
    use hf_sim::mind::{Activity, Dispositions};
    use hf_sim::time::TICKS_PER_YEAR;
    let mut w = flat(4207);
    wall(&mut w, 26, 20, 40);
    let at = TilePos::new(30, 30, 2);
    let now = 10 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.meta.tick = now;
    let child = person(&mut w, SpeciesId::HUMAN, at);
    let parent = person(&mut w, SpeciesId::HUMAN, TilePos::new(21, 30, 2));
    let stranger = person(&mut w, SpeciesId::HUMAN, TilePos::new(21, 32, 2));
    let (cid, pid) = (w.agents[child].id, w.agents[parent].id);
    w.agents[child].born = now as i64 - 8 * TICKS_PER_YEAR as i64;
    w.agents[child].mother = Some(pid);
    for (i, warmth) in [(parent, 0.6), (stranger, 0.1)] {
        let a = &mut w.agents[i];
        a.born = now as i64 - 30 * TICKS_PER_YEAR as i64;
        a.dispositions = Some(Dispositions {
            warmth,
            ..Dispositions::default()
        });
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
    }
    w.agents[parent].children.push(cid);
    assert!(w.agents[child].is_child(now));
    for i in [parent, stranger] {
        assert_eq!(w.agents[i].pos.dist(at), 9);
        assert!(!w.agents[i].relationships.contains_key(&cid) || i == parent);
    }
    hf_sim::systems::health::wound(
        &mut w,
        child,
        Part::TORSO,
        WoundKind::Cut,
        0.6,
        0.2,
        "test",
        None,
    );
    let toward = |w: &World, i: usize| matches!(w.agents[i].activity, Activity::Going { to, .. } if to.dist(at) <= 1);
    let (mut parent_went, mut stranger_went) = (None, None);
    for t in 0..100 {
        w.step();
        if parent_went.is_none() && toward(&w, parent) {
            parent_went = Some(t);
        }
        if stranger_went.is_none() && toward(&w, stranger) {
            stranger_went = Some(t);
        }
    }
    assert!(
        parent_went.is_some(),
        "the parent did not go toward the cry: {:?}",
        w.agents[parent].activity
    );
    assert_eq!(
        stranger_went, None,
        "an unrelated adult of little warmth went toward the cry"
    );
}

/// OST-464: the cry a parent holds between hearing it and weighing it is saved state
/// (`Agent::heard_cry`). Saved and loaded in that tick, the world goes on as it would have: the
/// same digest at once and after the parent has set off.
#[test]
fn a_cry_held_over_a_save_is_answered_the_same() {
    use hf_sim::body::{Part, WoundKind};
    use hf_sim::save::{self, snapshot::Snapshot};
    use hf_sim::time::TICKS_PER_YEAR;
    let mut w = flat(4208);
    wall(&mut w, 26, 20, 40);
    let now = 10 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.meta.tick = now;
    let child = person(&mut w, SpeciesId::HUMAN, TilePos::new(30, 30, 2));
    let parent = person(&mut w, SpeciesId::HUMAN, TilePos::new(24, 30, 2));
    let cid = w.agents[child].id;
    w.agents[child].born = now as i64 - 8 * TICKS_PER_YEAR as i64;
    w.agents[child].mother = Some(w.agents[parent].id);
    w.agents[parent].born = now as i64 - 30 * TICKS_PER_YEAR as i64;
    w.agents[parent].children.push(cid);
    hf_sim::systems::health::wound(
        &mut w,
        child,
        Part::TORSO,
        WoundKind::Cut,
        0.6,
        0.2,
        "test",
        None,
    );
    w.step();
    assert!(
        w.agents[parent].heard_cry.is_some_and(|c| c.who == cid),
        "the parent holds the child's cry at the end of the tick it was heard"
    );
    let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
    let mut restored = save::decode(&bytes).unwrap().restore();
    assert_eq!(
        hf_sim::digest::digest(&restored),
        hf_sim::digest::digest(&w)
    );
    w.run(60);
    restored.run(60);
    assert_eq!(
        hf_sim::digest::digest(&restored),
        hf_sim::digest::digest(&w)
    );
    assert!(
        w.agents[parent].heard_cry.is_none(),
        "weighed, the cry is spent"
    );
}

/// OST-466 (#183), D116: a body left lying is a strong smell. A body lies 4 tiles south of a
/// closed house (wooden walls all round and a shut door, which blocks sight) with one adult
/// inside. Within a game-day the adult smells it through the house's wall (the `Stench`
/// thought, caused by the death) and the body's rite has begun: they are named to give it,
/// or have given it there. The smell comes first (a body smells after half an hour, the rite
/// calls someone after an hour), while the adult is still inside.
#[test]
fn the_unburied_dead_are_smelled_and_found() {
    use hf_sim::events::EventKind;
    use hf_sim::mind::ThoughtKind;
    let mut w = flat(4207);
    // The house: walls x 24-30, y 24-28, the door at (27, 28) on the south wall.
    w.build_house(24, 24, 7, 5, 1, M::WOOD, M::WOOD);
    w.meta.founding_site = TilePos::new(48, 48, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    // Only the two of them: no beasts to wander in.
    w.agents.retain(|a| a.species == Species::Person);
    w.rebuild_caches();
    w.ensure_nav();
    let idx = |w: &World, id| w.agents.iter().position(|a| a.id == id).unwrap();
    let (dead, adult) = (ids[0], ids[1]);
    let body = TilePos::new(27, 32, 2);
    let inside = TilePos::new(27, 26, 2);
    let (d, a) = (idx(&w, dead), idx(&w, adult));
    w.agents[d].pos = body;
    w.agents[a].pos = inside;
    w.agents[a].activity = hf_sim::mind::Activity::Idle;
    assert!(
        !hf_sim::mind::perception::line_of_sight(&w.grid, inside, body),
        "the house is closed: the body cannot be seen from inside"
    );
    w.meta.tick = 10 * TICKS_PER_DAY + 8 * TICKS_PER_HOUR;
    let start = w.meta.tick;
    hf_sim::systems::life::die(&mut w, dead, "fever".into());
    let death = w
        .events
        .pending
        .iter()
        .find_map(|e| match &e.kind {
            EventKind::Died { agent, .. } if *agent == dead => Some(e.id),
            _ => None,
        })
        .expect("the death is on record");
    // The senses, the rite and walking, tick by tick: the adult keeps to the house until the
    // rite calls them out (a whole day's wants would walk them off to the provisions first).
    let inside_house = |p: TilePos| (25..=29).contains(&p.x) && (25..=27).contains(&p.y);
    let (mut stench, mut begun) = (None, None);
    while w.meta.tick < start + TICKS_PER_DAY && (stench.is_none() || begun.is_none()) {
        w.meta.tick += 1;
        hf_sim::systems::perceive::step(&mut w);
        hf_sim::systems::rites::step(&mut w);
        hf_sim::systems::movement::step(&mut w);
        let a = idx(&w, adult);
        if stench.is_none()
            && w.agents[a]
                .thoughts
                .list
                .iter()
                .any(|t| t.kind == ThoughtKind::Stench && t.source == Some(death))
        {
            stench = Some((w.meta.tick - start, w.agents[a].pos));
        }
        let named = w
            .rites_due
            .iter()
            .any(|r| r.dead == dead && r.doer == Some(adult));
        let given = w.events.pending.iter().any(|e| {
            matches!(
                e.kind,
                EventKind::LaidToRest { agent, by, in_absence: false, .. }
                    if agent == dead && by == adult
            )
        });
        if begun.is_none() && (named || given) {
            begun = Some(w.meta.tick - start);
        }
    }
    let Some((smelled, at)) = stench else {
        panic!("within a day the adult smells the body (begun: {begun:?})");
    };
    let Some(called) = begun else {
        panic!("within a day the body's rite has begun (stench: {stench:?})");
    };
    assert!(
        inside_house(at) && !hf_sim::mind::perception::line_of_sight(&w.grid, at, body),
        "smelled from inside the house, through its wall: {stench:?}"
    );
    assert!(
        smelled < called,
        "smelled before the rite began: smelled at {smelled}, rite at {called}"
    );
}

/// D116's rule, case by case: what a body's smell reaches. One adult and the body of one of
/// their people, dead `lain` ticks before a minute of looking. Whether the adult has `Stench`.
fn smells_the_body(nose: TilePos, body: TilePos, lain: u64, walls: &[i32], away: bool) -> bool {
    use hf_sim::mind::ThoughtKind;
    let mut w = flat(4209);
    for &x in walls {
        wall(&mut w, x, 20, 40);
    }
    w.meta.founding_site = TilePos::new(48, 48, 2);
    let ids = w.found_party(2);
    w.agents.retain(|a| a.species == Species::Person);
    w.rebuild_caches();
    let idx = |w: &World, id| w.agents.iter().position(|a| a.id == id).unwrap();
    let (d, a) = (idx(&w, ids[0]), idx(&w, ids[1]));
    w.agents[d].pos = body;
    w.agents[a].pos = nose;
    w.agents[a].activity = hf_sim::mind::Activity::Idle;
    let start = 10 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.meta.tick = start;
    if away {
        hf_sim::systems::life::die_away(&mut w, ids[0], "fever".into());
    } else {
        hf_sim::systems::life::die(&mut w, ids[0], "fever".into());
    }
    assert_eq!(
        w.rites_due.iter().filter(|r| r.away == away).count(),
        1,
        "their rite is due"
    );
    look(&mut w, start + lain);
    w.agents[a]
        .thoughts
        .list
        .iter()
        .any(|t| t.kind == ThoughtKind::Stench)
}

/// D116: a body smells to 8 tiles, each solid tile on the line costs 1, on one level only,
/// from half an hour after the death, and only while it lies in the valley.
#[test]
fn a_body_smells_to_its_reach_less_the_walls() {
    use hf_sim::systems::perceive::STINK_AFTER;
    let nose = TilePos::new(20, 30, 2);
    let at = |dx: i32| TilePos::new(20 + dx, 30, 2);
    assert!(
        smells_the_body(nose, at(8), STINK_AFTER, &[], false),
        "8 tiles in the open"
    );
    assert!(
        !smells_the_body(nose, at(9), STINK_AFTER, &[], false),
        "9 tiles in the open is beyond the reach"
    );
    assert!(
        smells_the_body(nose, at(7), STINK_AFTER, &[24], false),
        "7 tiles and one wall: 8"
    );
    assert!(
        !smells_the_body(nose, at(8), STINK_AFTER, &[24], false),
        "8 tiles and one wall: 9, beyond the reach"
    );
    assert!(
        !smells_the_body(nose, at(6), STINK_AFTER, &[22, 23, 24], false),
        "6 tiles and three walls: 9"
    );
    assert!(
        !smells_the_body(nose, TilePos::new(20, 31, 3), STINK_AFTER, &[], false),
        "not from the level above"
    );
    assert!(
        !smells_the_body(nose, at(2), STINK_AFTER - 20, &[], false),
        "not at the last look before it has lain half an hour"
    );
    assert!(
        !smells_the_body(nose, at(2), STINK_AFTER, &[], true),
        "not a body lying away from the valley"
    );
}

/// OST-467 (#184), D116: the smell of a meal carries 4 tiles, a wall tile on the way costing
/// one, and only the hungry heed it. A meal lies 3 tiles away behind a wall: a hungry human
/// knows it after one look, a fed one does not.
#[test]
fn a_hungry_person_smells_the_cooking() {
    let mut w = flat(4208);
    wall(&mut w, 25, 20, 40);
    let hungry = person(&mut w, SpeciesId::HUMAN, TilePos::new(23, 30, 2));
    let fed = person(&mut w, SpeciesId::HUMAN, TilePos::new(23, 31, 2));
    let at = TilePos::new(26, 30, 2);
    let meal = w.create_item(K::Meal, 1, ItemPlace::Ground(at), 0.5, "test");
    for i in [hungry, fed] {
        assert_eq!(w.agents[i].pos.dist(at), 3);
        assert!(!hf_sim::mind::perception::line_of_sight(
            &w.grid,
            w.agents[i].pos,
            at
        ));
    }
    w.agents[hungry].needs.hunger = 0.3;
    w.agents[fed].needs.hunger = 0.9;
    look(&mut w, 10 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR);
    assert!(
        knows(&w, hungry, Known::Item(meal)),
        "a hungry human smells the meal behind the wall"
    );
    assert!(
        !knows(&w, fed, Known::Item(meal)),
        "a fed human pays it no heed"
    );
}

/// D116: the wall costs a meal's smell a tile. A meal 4 tiles away behind one wall (4 + 1 > 4)
/// is not smelled by a hungry human, and neither is one on the level above; one 3 tiles away
/// behind the same wall is (3 + 1 = 4).
#[test]
fn a_wall_costs_a_meals_smell_a_tile() {
    let mut w = flat(4210);
    wall(&mut w, 25, 20, 40);
    let i = person(&mut w, SpeciesId::HUMAN, TilePos::new(23, 30, 2));
    let far = w.create_item(
        K::Meal,
        1,
        ItemPlace::Ground(TilePos::new(27, 30, 2)),
        0.5,
        "test",
    );
    let near = w.create_item(
        K::Meal,
        1,
        ItemPlace::Ground(TilePos::new(26, 33, 2)),
        0.5,
        "test",
    );
    let above = w.create_item(
        K::Meal,
        1,
        ItemPlace::Ground(TilePos::new(23, 31, 3)),
        0.5,
        "test",
    );
    w.agents[i].needs.hunger = 0.3;
    look(&mut w, 10 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR);
    assert!(
        knows(&w, i, Known::Item(near)),
        "3 tiles and one wall: smelled"
    );
    assert!(
        !knows(&w, i, Known::Item(far)),
        "4 tiles and one wall: not smelled"
    );
    assert!(
        !knows(&w, i, Known::Item(above)),
        "not from the level above"
    );
}

#[test]
fn a_lamp_below_beats_the_moon() {
    // #1741: the night branch keyed on `lit >= 1.0`, so a settler underground on a lamp
    // tile (full lamp light) was dimmed to moonlight. Below ground the light is the
    // lamp's, however bright the moon; an unlit cavern stays dark.
    let mut w = flat(7);
    let lamp = TilePos::new(30, 30, 0);
    let dark = TilePos::new(34, 30, 0);
    w.lights.push((lamp, 4.0, true));
    let on_lamp = person(&mut w, SpeciesId::HUMAN, lamp);
    let in_dark = person(&mut w, SpeciesId::HUMAN, dark);
    let night = 23 * TICKS_PER_HOUR;
    let full = w.agents[on_lamp].species_def().sight_radius(1.0);
    assert_eq!(
        hf_sim::systems::perceive::sight_radius(&w, &w.agents[on_lamp], night),
        full,
        "a lamp tile underground is the lamp's light at night, not moonlight"
    );
    let unlit = w.agents[in_dark].species_def().sight_radius(0.0);
    assert_eq!(
        hf_sim::systems::perceive::sight_radius(&w, &w.agents[in_dark], night),
        unlit,
        "an unlit cavern stays dark at night"
    );
}

/// #1741: surface sight follows the weather and the daylight curve, not the night clock.
fn radius_at(
    w: &mut World,
    i: usize,
    tick: u64,
    sky: hf_sim::systems::weather::Sky,
    daylight: f32,
) -> i32 {
    let wx = hf_sim::systems::weather::Weather {
        sky,
        daylight,
        ..Default::default()
    };
    w.force_weather = Some(wx);
    w.weather = wx;
    w.meta.tick = tick;
    hf_sim::systems::perceive::sight_radius(w, &w.agents[i], tick)
}

#[test]
fn surface_sight_answers_to_fog_storm_and_the_dim_sky() {
    let mut w = flat(4311);
    let h = person(&mut w, SpeciesId::HUMAN, TilePos::new(30, 30, 2));
    let noon = 30 * TICKS_PER_DAY + 13 * TICKS_PER_HOUR;
    use hf_sim::systems::weather::Sky;
    let clear = radius_at(&mut w, h, noon, Sky::Clear, 1.0);
    assert_eq!(clear, 12);
    let overcast = radius_at(&mut w, h, noon, Sky::Overcast, 0.7);
    assert_eq!(overcast, 8, "an overcast noon dims sight");
    let fog = radius_at(&mut w, h, noon, Sky::Fog, 0.45);
    assert_eq!(fog, 5, "fog at noon, not a clear day");
    let storm = radius_at(&mut w, h, noon, Sky::Storm, 0.45);
    assert_eq!(storm, fog);
    // A dark-sky lean over a clear noon: the daylight it leaves (0.5) is what is seen by.
    let dark = radius_at(&mut w, h, noon, Sky::Overcast, 0.5);
    assert_eq!(dark, 6);
    assert!(dark < clear && fog < clear && overcast < clear);
    // One eye lost still costs sight under the new light.
    w.agents[h]
        .body
        .parts
        .insert(hf_sim::body::Part::EYE_L, hf_sim::body::PartState::Lost);
    assert!(radius_at(&mut w, h, noon, Sky::Clear, 1.0) < clear);
}

#[test]
fn surface_sight_fades_through_dusk_and_the_moon_floor_stays_under_the_sky() {
    let mut w = flat(4311);
    let h = person(&mut w, SpeciesId::HUMAN, TilePos::new(30, 30, 2));
    // A clear day by the real weather curve: no force, the helper reads the curve itself.
    w.force_weather = None;
    let mut day = None;
    for d in 20..60u64 {
        let t = d * TICKS_PER_DAY + 13 * TICKS_PER_HOUR;
        if hf_sim::systems::weather::Weather::at(w.meta.seed, t).sky
            == hf_sim::systems::weather::Sky::Clear
        {
            day = Some(d);
            break;
        }
    }
    let d = day.expect("a clear noon in forty days");
    let radii: Vec<i32> = [
        13 * TICKS_PER_HOUR,
        19 * TICKS_PER_HOUR,
        20 * TICKS_PER_HOUR + 600,
        21 * TICKS_PER_HOUR + 1180,
        22 * TICKS_PER_HOUR,
        23 * TICKS_PER_HOUR,
    ]
    .iter()
    .map(|&off| {
        let t = d * TICKS_PER_DAY + off;
        w.meta.tick = t;
        w.weather = hf_sim::systems::weather::Weather::at(w.meta.seed, t);
        hf_sim::systems::perceive::sight_radius(&w, &w.agents[h], t)
    })
    .collect();
    assert!(
        radii.windows(2).all(|p| p[0] >= p[1]),
        "sight only fades from noon to late night: {radii:?}"
    );
    assert_eq!(radii[3], radii[4], "no cliff at 22:00: {radii:?}");
    assert!(radii[4] < radii[0], "night is shorter than noon: {radii:?}");

    // A full-moon foggy night: the moon floor is scaled by the fog, so it cannot lift the
    // fog to clear-night light.
    let mut full = None;
    for d in 20..80u64 {
        let t = d * TICKS_PER_DAY + 23 * TICKS_PER_HOUR;
        if Calendar::moon(t) > 0.95 {
            full = Some(t);
            break;
        }
    }
    let t = full.expect("a full moon in sixty days");
    use hf_sim::systems::weather::Sky;
    let foggy = radius_at(&mut w, h, t, Sky::Fog, 0.0);
    let clear_night = radius_at(&mut w, h, t, Sky::Clear, 0.0);
    assert!(
        foggy < clear_night,
        "fog {foggy} under clear night {clear_night}"
    );
    assert_eq!(clear_night, 8, "the clear full-moon range is the old one");

    // Below ground the sky is nothing: unlit rock is the species' dark floor at any hour.
    let u = person(&mut w, SpeciesId::HUMAN, TilePos::new(30, 30, 1));
    w.force_weather = None;
    w.meta.tick = t;
    assert_eq!(
        hf_sim::systems::perceive::sight_radius(&w, &w.agents[u], t),
        3
    );
}
