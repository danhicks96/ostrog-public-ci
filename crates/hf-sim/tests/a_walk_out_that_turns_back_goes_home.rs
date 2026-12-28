//! W1098 (#87): somebody who storms out, finds no way out and turns back is not left belonging
//! nowhere. Whoever turns back may want to go home, and those there weigh them as theirs, not as
//! strangers; or they stay away and a line says so.

use hf_sim::events::EventKind;
use hf_sim::homeward::{self, Homeward};
use hf_sim::ids::TilePos;
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);

/// A party at home; the last of them storms out (`leave_community`, then leaving) and stands at
/// `at` inside a ring of rock, so no way out can be found.
fn walker(seed: u64, at: TilePos) -> (World, usize) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_HOUR * 9;
    w.rebuild_caches();
    let ids = w.found_party(6);
    w.meta.autoplan = false;
    let i = w
        .agents
        .iter()
        .position(|a| a.id == *ids.last().unwrap())
        .unwrap();
    w.leave_community(i);
    w.agents[i].leaving = true;
    w.agents[i].pos = at;
    w.agents[i].from = at;
    w.agents[i].path.clear();
    ring(&mut w, at, true);
    (w, i)
}

fn ring(w: &mut World, at: TilePos, shut: bool) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx != 0 || dy != 0 {
                for z in 2..=3 {
                    let t = if shut {
                        Tile::solid(Material::SOIL)
                    } else {
                        Tile::AIR
                    };
                    w.grid.set(TilePos::new(at.x + dx, at.y + dy, z), t);
                }
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

/// Follow them for days: they turn back (no way out), the way opens, and what comes of it: their
/// community, and whether a line says they stay away.
fn follow(mut w: World, i: usize, at: TilePos) -> (bool, bool) {
    follow_days(&mut w, i, at, 8)
}

fn follow_days(w: &mut World, i: usize, at: TilePos, days: u32) -> (bool, bool) {
    let id = w.agents[i].id;
    let mut turned = false;
    let mut opened = false;
    let mut line = false;
    let mut went = false;
    for _ in 0..days * 24 {
        for _ in 0..TICKS_PER_HOUR {
            for a in w.agents.iter_mut() {
                a.needs.hunger = a.needs.hunger.max(0.7);
                a.needs.thirst = a.needs.thirst.max(0.7);
            }
            w.step();
            for e in &w.last_events {
                if let EventKind::Chose {
                    agent,
                    what,
                    because,
                } = &e.kind
                {
                    if *agent == id && what == "stay in the region" && because == "found no way out"
                    {
                        turned = true;
                    }
                    if *agent == id && what == "went home" {
                        went = true;
                    }
                    if *agent == id && what.contains("stay away") {
                        line = true;
                    }
                }
            }
        }
        if turned && !opened {
            ring(w, at, false);
            opened = true;
        }
    }
    assert!(turned, "they never turned back");
    (went || w.agents[i].community.is_some(), line)
}

#[test]
fn somebody_who_turns_back_near_home_belongs_again_or_a_line_says_why() {
    let at = TilePos::new(HOME.x + 10, HOME.y, 2);
    let (w, i) = walker(9801, at);
    let (home, line) = follow(w, i, at);
    assert!(home || line, "belonging nowhere with no line to say why");
}

#[test]
fn somebody_who_turns_back_far_from_home_belongs_again_or_a_line_says_why() {
    let at = TilePos::new(HOME.x + 28, HOME.y + 28, 2);
    let (w, i) = walker(9802, at);
    let (home, line) = follow(w, i, at);
    assert!(home || line, "belonging nowhere with no line to say why");
}

#[test]
fn nobody_is_taken_back_by_a_clock_with_no_way_home() {
    // A walker who never turns back (the way stays shut) is not given a community.
    let at = TilePos::new(HOME.x + 28, HOME.y + 28, 2);
    let (mut w, i) = walker(9803, at);
    for _ in 0..TICKS_PER_DAY / 2 {
        w.step();
    }
    assert!(w.agents[i].community.is_none());
}

/// How the walker and the rest of the camp think of each other.
fn opinions(w: &mut World, i: usize, of: f32) {
    let me = w.agents[i].id;
    let others: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.community.is_some())
        .map(|a| a.id)
        .collect();
    for o in others {
        w.agents[i].relationships.entry(o).or_default().opinion = of;
        if let Some(m) = w.agents.iter_mut().find(|a| a.id == o) {
            m.relationships.entry(me).or_default().opinion = of;
        }
    }
}

#[test]
fn somebody_warmly_held_nearly_always_goes_home_and_is_taken_back() {
    // A seeded draw against a want of 0.95: a few in twenty may still stay away.
    let at = TilePos::new(HOME.x + 28, HOME.y + 28, 2);
    let mut home_count = 0;
    for seed in 9810..9816u64 {
        let (mut w, i) = walker(seed, at);
        opinions(&mut w, i, 0.9);
        let (home, line) = follow_days(&mut w, i, at, 12);
        assert!(home || line, "belonging nowhere with no line");
        home_count += usize::from(home);
    }
    assert!(
        home_count >= 4,
        "only {home_count} of 6 warmly held went home"
    );
}

#[test]
fn somebody_coldly_held_stays_away_and_a_line_says_so() {
    let at = TilePos::new(HOME.x + 10, HOME.y, 2);
    let (mut w, i) = walker(9805, at);
    opinions(&mut w, i, -0.9);
    let (home, line) = follow_days(&mut w, i, at, 12);
    assert!(!home && line, "belongs: {home}, line to stay away: {line}");
    // Staying away by choice, they are a stranger like any other and can be taken in anew.
    assert!(w.agents[i].left_from.is_some());
}

#[test]
fn a_small_child_with_a_parent_at_home_is_taken_back() {
    let at = TilePos::new(HOME.x + 28, HOME.y + 28, 2);
    let (mut w, i) = walker(9820, at);
    // A child of six, whose mother is of the camp.
    let mother = w
        .agents
        .iter()
        .find(|a| a.alive && a.community.is_some())
        .unwrap()
        .id;
    let tick = w.meta.tick;
    w.agents[i].born = tick as i64 - 6 * hf_sim::time::TICKS_PER_YEAR as i64;
    w.agents[i].mother = Some(mother);
    // Coldly held, yet a child is taken back by its own.
    opinions(&mut w, i, -0.9);
    let (home, _) = follow_days(&mut w, i, at, 12);
    assert!(home, "the child was left belonging nowhere");
}

/// Somebody already on the way home, far off, with nothing in the way, doing `what` when the
/// hourly look comes round; what they are doing after it.
fn on_the_way_home(what: impl Fn(u64) -> Activity) -> (Activity, Activity) {
    let at = TilePos::new(HOME.x + 28, HOME.y + 28, 2);
    let (mut w, i) = walker(9830, at);
    ring(&mut w, at, false);
    w.agents[i].leaving = false;
    w.agents[i].left_from.as_mut().unwrap().choice = Homeward::Heading;
    w.meta.tick = TICKS_PER_HOUR * 22 + 700;
    let before = what(w.meta.tick);
    w.agents[i].activity = before.clone();
    homeward::step(&mut w);
    (before, w.agents[i].activity.clone())
}

#[test]
fn nobody_going_home_is_got_up_from_sleep_a_meal_a_drink_or_a_hurt() {
    for what in [
        |t: u64| Activity::Sleeping {
            bed: None,
            until: t + 5 * TICKS_PER_HOUR,
        },
        |t: u64| Activity::Down {
            until: t + 5 * TICKS_PER_HOUR,
        },
        |_| Activity::Drinking {
            ticks_left: 50,
            back: None,
            source: None,
        },
        |_| Activity::Foraging {
            plant: TilePos::new(HOME.x + 28, HOME.y + 28, 2),
            ticks_left: 50,
        },
    ] {
        let (before, after) = on_the_way_home(what);
        assert_eq!(before, after);
    }
    // With nothing else to do, they walk on.
    let (_, after) = on_the_way_home(|_| Activity::Idle);
    assert!(matches!(after, Activity::Wandering { .. }), "{after:?}");
}

/// Three hours of standing at `at`, near enough for those at home to judge them.
fn stand(w: &mut World, i: usize, at: TilePos) {
    for _ in 0..3 * TICKS_PER_HOUR {
        w.agents[i].path.clear();
        w.agents[i].pos = at;
        w.agents[i].from = at;
        w.step();
    }
}

/// Whether the camp has judged them as it judges a newcomer (`society::judge_newcomers`).
fn judged(w: &World, i: usize) -> bool {
    let cid = w.communities[0].id.0;
    w.agents[i].community.is_some()
        || w.agents[i]
            .work_cooldowns
            .contains_key(&(0x4000_0000 | cid))
}

#[test]
fn an_exile_who_finds_no_way_out_is_still_judged_by_those_at_home() {
    let at = TilePos::new(HOME.x + 5, HOME.y, 2);
    let (mut w, i) = walker(9831, at);
    ring(&mut w, at, false);
    // Sent out, and turned back.
    w.agents[i].exiled = true;
    w.agents[i].leaving = false;
    stand(&mut w, i, at);
    assert!(judged(&w, i), "left belonging nowhere, and nobody asks");
}

#[test]
fn an_exile_who_came_back_is_judged_by_those_at_home() {
    let at = TilePos::new(HOME.x + 5, HOME.y, 2);
    let (mut w, i) = walker(9832, at);
    ring(&mut w, at, false);
    // Gone from the territory, missing one of those at home and at odds with the rest.
    opinions(&mut w, i, -0.6);
    let dear = w.agents.iter().find(|a| a.community.is_some()).unwrap().id;
    w.agents[i].relationships.entry(dear).or_default().opinion = 0.9;
    w.agents[i].alive = false;
    w.agents[i].exiled = true;
    w.agents[i].leaving = false;
    let mut day = 1;
    while !w.agents[i].alive {
        assert!(day < 20 * 400, "never came back");
        w.meta.tick = day * TICKS_PER_DAY + 5_000;
        hf_sim::systems::society::exiles_return(&mut w);
        day += 1;
    }
    // They have walked home. Nobody asks them again whether they want to.
    w.agents[i].activity = Activity::Idle;
    stand(&mut w, i, at);
    assert!(judged(&w, i), "back home, and nobody judges them");
}
