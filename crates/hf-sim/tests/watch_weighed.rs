//! W578 (S2-8): the night watch is weighed like any other choice. A named watcher keeps the post
//! when the duty, their fear of the strangers and the thefts they know of and what they think of
//! their neighbours outweigh how tired, thirsty, hungry and cold they feel, and leaves it when
//! they do not.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::{Activity, Known, Stay};
use hf_sim::threat::{watch_pull, Band, BandState};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat site, three founders at home, and strangers camped `camp_at` tiles east, at 03:00.
fn night(camp_at: i32) -> (World, Vec<hf_sim::ids::AgentId>) {
    let mut p = GenParams::small();
    p.width = 64;
    p.height = 64;
    let mut w = World::generate(578, p);
    w.flatten(2, 2, 60, 60, 1);
    let home = TilePos::new(30, 30, 2);
    w.meta.founding_site = home;
    w.meta.tick = 2 * TICKS_PER_DAY + 3 * TICKS_PER_HOUR + 28;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.ensure_nav();
    for id in &ids {
        let a = w.agents.iter_mut().find(|a| a.id == *id).unwrap();
        a.pos = home;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
        a.needs.rest = 1.0;
        a.activity = Activity::Idle;
    }
    let camp = home.offset(camp_at, 0, 0);
    let raider = w.spawn_agent(Species::Person, camp);
    w.bands.push(Band {
        id: 1,
        site: 0,
        site_name: "test camp".into(),
        members: vec![raider],
        size: 1,
        camp,
        state: BandState::Camped(w.meta.tick),
        formed: w.meta.tick,
        want: 12,
        taken: 0,
        lost: 0,
        sighted: true,
        welcomed: false,
        pursuits: Vec::new(),
        raiders: Vec::new(),
        rations: Vec::new(),
        envoys: Vec::new(),
        eaten: 0,
        night: (w.meta.tick + 2 * TICKS_PER_HOUR) / TICKS_PER_DAY,
        night_taken: 3,
        remembered: false,
        seen: Vec::new(),
        heard: Vec::new(),
        host: false,
        captives: Vec::new(),
    });
    (w, ids)
}

/// This person has seen the stranger at their camp, and knows where that is.
fn has_seen_the_camp(w: &mut World, id: hf_sim::ids::AgentId) {
    let (stranger, camp) = (w.bands[0].members[0], w.bands[0].camp);
    let tick = w.meta.tick;
    let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
    a.knowledge
        .note(Known::Agent(stranger), camp, tick, Species::Person as u16);
}

/// As `night`, and everyone at home has seen the camp.
fn seen(camp_at: i32) -> (World, Vec<hf_sim::ids::AgentId>) {
    let (mut w, ids) = night(camp_at);
    for id in &ids {
        has_seen_the_camp(&mut w, *id);
    }
    (w, ids)
}

fn agent(w: &mut World, id: hf_sim::ids::AgentId) -> &mut hf_sim::agents::Agent {
    w.agents.iter_mut().find(|a| a.id == id).unwrap()
}

fn pull(w: &World, id: hf_sim::ids::AgentId) -> f32 {
    watch_pull(w, w.agents.iter().find(|a| a.id == id).unwrap())
}

#[test]
fn a_fed_rested_person_with_strangers_near_holds_the_post() {
    let (w, ids) = seen(10);
    assert!(pull(&w, ids[0]) > 0.5);
}

#[test]
fn the_same_tiredness_is_weighed_against_how_great_the_danger_is() {
    let (mut near, ids) = seen(5);
    let (mut far, ids_far) = seen(39);
    for (w, id) in [(&mut near, ids[0]), (&mut far, ids_far[0])] {
        let a = agent(w, id);
        a.needs.rest = 0.2;
        a.needs.thirst = 0.5;
    }
    assert!(pull(&near, ids[0]) > 0.0, "fear holds a tired watcher");
    assert!(
        pull(&far, ids_far[0]) < 0.0,
        "with little to fear they leave"
    );
}

#[test]
fn a_worn_out_thirsty_watcher_leaves_even_with_strangers_close() {
    let (mut w, ids) = seen(5);
    let a = w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap();
    a.needs.rest = 0.05;
    a.needs.thirst = 0.2;
    assert!(pull(&w, ids[0]) < 0.0);
}

#[test]
fn a_named_watcher_who_weighs_the_post_keeps_it_and_one_who_does_not_leaves() {
    let step = |w: &mut World| {
        w.meta.tick += 1;
        hf_sim::systems::decide::step(w);
        hf_sim::systems::act::step(w);
        hf_sim::systems::movement::step(w);
    };
    for (rest, keeps) in [(1.0, true), (0.05, false)] {
        let (mut w, ids) = seen(10);
        let until = w.meta.tick + 2 * TICKS_PER_HOUR;
        w.communities[0].watch = Some((ids[0], until));
        {
            let a = w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap();
            a.needs.rest = rest;
            a.needs.thirst = if keeps { 1.0 } else { 0.2 };
        }
        let post = hf_sim::threat::watch_post(
            &w,
            w.agents.iter().find(|a| a.id == ids[0]).unwrap(),
            w.meta.tick,
        )
        .unwrap();
        w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap().pos = post;
        for _ in 0..400 {
            step(&mut w);
            let a = w.agents.iter().find(|a| a.id == ids[0]).unwrap();
            if !matches!(a.activity, Activity::Idle | Activity::Going { .. }) {
                break;
            }
        }
        let on = matches!(
            w.agents.iter().find(|a| a.id == ids[0]).unwrap().activity,
            Activity::Staying {
                why: Stay::KeepingWatch,
                ..
            }
        );
        let act = format!(
            "{:?}",
            w.agents.iter().find(|a| a.id == ids[0]).unwrap().activity
        );
        assert_eq!(on, keeps, "rest {rest}: {act}");
    }
}

/// Where the two rules differ: tired (rest 0.2) and thirsty (0.5), strangers 39 tiles off. The
/// old bars (rest at least 0.15, water above 0.3) kept such a watcher; weighed, there is little
/// to fear and the night is hard, so they are not named and a named one leaves.
#[test]
fn someone_who_would_only_leave_the_post_is_not_named_to_it() {
    let (mut w, ids) = seen(39);
    for id in &ids {
        let a = agent(&mut w, *id);
        a.needs.rest = 0.2;
        a.needs.thirst = 0.5;
    }
    let cid = w.communities[0].id;
    let named = hf_sim::threat::watch_candidates(&w, cid, 22, None);
    assert!(
        named.is_empty(),
        "named though they would only leave: {named:?}"
    );
    // Strangers close: the same tiredness is worth bearing, and they are named.
    let (mut near, ids) = seen(5);
    for id in &ids {
        let a = agent(&mut near, *id);
        a.needs.rest = 0.2;
        a.needs.thirst = 0.5;
    }
    let cid = near.communities[0].id;
    assert!(!hf_sim::threat::watch_candidates(&near, cid, 22, None).is_empty());
}

#[test]
fn a_tired_thirsty_watcher_leaves_the_post_when_the_camp_is_far() {
    let (mut w, ids) = seen(39);
    let until = w.meta.tick + 2 * TICKS_PER_HOUR;
    w.communities[0].watch = Some((ids[0], until));
    let a = agent(&mut w, ids[0]);
    a.needs.rest = 0.2;
    a.needs.thirst = 0.5;
    let post = hf_sim::threat::watch_post(
        &w,
        w.agents.iter().find(|a| a.id == ids[0]).unwrap(),
        w.meta.tick,
    )
    .unwrap();
    w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap().pos = post;
    for _ in 0..400 {
        w.meta.tick += 1;
        hf_sim::systems::decide::step(&mut w);
        hf_sim::systems::act::step(&mut w);
        hf_sim::systems::movement::step(&mut w);
    }
    let a = w.agents.iter().find(|a| a.id == ids[0]).unwrap();
    assert!(
        !matches!(
            a.activity,
            Activity::Staying {
                why: Stay::KeepingWatch,
                ..
            }
        ),
        "{:?}",
        a.activity
    );
}

/// By nine on an ordinary evening people's rest is down to 0.17-0.36, and they ate and drank
/// some hours ago. Nobody who has seen the strangers leaves the post for that, nor does anyone
/// but the most tired who has only been asked. Being worn out is another matter.
#[test]
fn an_ordinary_evenings_tiredness_is_no_reason_to_leave() {
    let keeps = |knows: bool, rest: f32| {
        let (mut w, ids) = if knows { seen(24) } else { night(24) };
        let a = agent(&mut w, ids[0]);
        a.needs.rest = rest;
        a.needs.hunger = 0.7;
        a.needs.thirst = 0.7;
        pull(&w, ids[0]) > 0.0
    };
    for rest in [0.36, 0.3, 0.25, 0.2, 0.17] {
        assert!(keeps(true, rest), "rest {rest}");
    }
    for rest in [0.36, 0.3, 0.25] {
        assert!(keeps(false, rest), "rest {rest}, only asked");
    }
    assert!(!keeps(true, 0.03));
    assert!(!keeps(false, 0.1));
}

/// Fear is of the strangers a person has seen or been told of. A camp at the door, and food
/// already gone from the stores, are nothing to someone who has no word of either.
#[test]
fn nobody_fears_strangers_they_know_nothing_of() {
    let (mut w, ids) = night(5);
    let unaware = pull(&w, ids[0]);
    let (mut far, ids_far) = night(39);
    assert_eq!(unaware, pull(&far, ids_far[0]), "a camp nobody has seen");
    w.bands[0].taken = 6;
    assert_eq!(unaware, pull(&w, ids[0]), "a theft nobody has noticed");
    has_seen_the_camp(&mut w, ids[1]);
    assert_eq!(unaware, pull(&w, ids[0]), "what someone else saw");
    has_seen_the_camp(&mut w, ids[0]);
    has_seen_the_camp(&mut far, ids_far[0]);
    assert!(pull(&w, ids[0]) > pull(&far, ids_far[0]));
    assert!(pull(&far, ids_far[0]) > unaware);
}

fn call_the_watch(w: &mut World) -> hf_sim::ids::AgentId {
    // Just past ten at night, when a vacant watch is called.
    w.meta.tick = 2 * TICKS_PER_DAY + 22 * TICKS_PER_HOUR + 29;
    hf_sim::threat::step(w);
    w.communities[0].watch.expect("someone is named").0
}

/// Whoever is asked to watch asks why, and someone who knows tells them.
#[test]
fn the_one_named_is_told_why_by_someone_who_knows() {
    let (mut w, ids) = night(5);
    let stranger = w.bands[0].members[0];
    has_seen_the_camp(&mut w, ids[2]);
    // The one who saw them is spent, so somebody else is named.
    agent(&mut w, ids[2]).needs.rest = 0.05;
    let before = pull(&w, ids[0]);
    let named = call_the_watch(&mut w);
    assert_ne!(named, ids[2]);
    let camp = w.bands[0].camp;
    let word = *agent(&mut w, named)
        .knowledge
        .get(Known::Agent(stranger))
        .expect("they were told");
    assert_eq!(word.pos, camp);
    assert!(word.confidence < 1.0, "hearsay, not their own eyes");
    assert!(pull(&w, named) > before);
    // Nobody else was told.
    let other = ids[..2].iter().copied().find(|x| *x != named).unwrap();
    assert!(agent(&mut w, other)
        .knowledge
        .get(Known::Agent(stranger))
        .is_none());

    // The only one who knows is asleep: whoever is named learns nothing.
    let (mut w, ids) = night(5);
    has_seen_the_camp(&mut w, ids[2]);
    agent(&mut w, ids[2]).activity = Activity::Sleeping {
        bed: None,
        until: 4 * TICKS_PER_DAY,
    };
    agent(&mut w, ids[2]).needs.rest = 0.05;
    let named = call_the_watch(&mut w);
    assert_ne!(named, ids[2]);
    assert!(agent(&mut w, named)
        .knowledge
        .get(Known::Agent(stranger))
        .is_none());
}

/// Being told of the camp frightens someone less than having seen it, whether or not they learn
/// from whose word has held.
#[test]
fn being_told_weighs_less_than_having_seen() {
    for learning in [false, true] {
        let (mut w, ids) = night(5);
        w.policy.learning = learning;
        let stranger = w.bands[0].members[0];
        has_seen_the_camp(&mut w, ids[2]);
        agent(&mut w, ids[2]).needs.rest = 0.05;
        let unaware = pull(&w, ids[0]);
        let named = call_the_watch(&mut w);
        let told = pull(&w, named);
        let sure = |w: &mut World| {
            agent(w, named)
                .knowledge
                .get(Known::Agent(stranger))
                .expect("they know of the stranger")
                .confidence
        };
        let word = sure(&mut w);
        has_seen_the_camp(&mut w, named);
        let (sight, saw) = (sure(&mut w), pull(&w, named));
        assert!(
            word < sight,
            "learning {learning}: told {word}, saw {sight}"
        );
        assert!(unaware < told && told < saw, "{unaware} {told} {saw}");
    }
}

/// Word is carried by a voice: someone who saw the camp but stands out of earshot tells nobody.
#[test]
fn someone_out_of_earshot_tells_nobody() {
    let (mut w, ids) = night(5);
    let stranger = w.bands[0].members[0];
    has_seen_the_camp(&mut w, ids[2]);
    agent(&mut w, ids[2]).needs.rest = 0.05;
    let away = agent(&mut w, ids[2]).pos.offset(30, 0, 0);
    let a = agent(&mut w, ids[2]);
    (a.pos, a.from) = (away, away);
    let named = call_the_watch(&mut w);
    assert_ne!(named, ids[2]);
    assert!(agent(&mut w, named)
        .knowledge
        .get(Known::Agent(stranger))
        .is_none());
}

/// Someone tired enough to leave a post they see no reason for is still named when the reason
/// they would be given is worth it.
#[test]
fn what_they_would_be_told_counts_when_naming() {
    let tired = |told: bool| {
        let (mut w, ids) = night(3);
        for id in &ids {
            let a = agent(&mut w, *id);
            a.needs.rest = 0.2;
            a.needs.thirst = 0.5;
        }
        if told {
            has_seen_the_camp(&mut w, ids[2]);
            // They are parched, so they can't go themselves.
            agent(&mut w, ids[2]).needs.thirst = 0.1;
        }
        let cid = w.communities[0].id;
        hf_sim::threat::watch_candidates(&w, cid, 22, None)
    };
    assert!(tired(false).is_empty(), "no reason anyone could give");
    assert_eq!(tired(true).len(), 2, "the two who would be told");
}

/// What the neighbours think of someone is theirs. What someone thinks of the neighbours is
/// what the watch is worth to them.
#[test]
fn what_others_think_of_them_is_not_theirs_to_know() {
    let (mut w, ids) = seen(20);
    let before = pull(&w, ids[0]);
    for o in &ids[1..] {
        let me = ids[0];
        agent(&mut w, *o)
            .relationships
            .entry(me)
            .or_default()
            .opinion = 1.0;
    }
    assert_eq!(pull(&w, ids[0]), before);
    for o in &ids[1..] {
        agent(&mut w, ids[0])
            .relationships
            .entry(*o)
            .or_default()
            .opinion = 1.0;
    }
    assert!(pull(&w, ids[0]) > before);
}

/// The same camp frightens someone who holds that strangers bring harm more than someone who
/// holds that they are welcome.
#[test]
fn what_they_hold_about_strangers_colours_the_fear() {
    use hf_sim::mind::beliefs::Source;
    use hf_sim::past::Topic;
    let with = |stance: f32| {
        let (mut w, ids) = seen(10);
        agent(&mut w, ids[0]).beliefs.hold(
            Topic::Strangers,
            stance,
            0.9,
            Source::Event(hf_sim::ids::EventId(0)),
            0,
        );
        pull(&w, ids[0])
    };
    assert!(with(1.0) > with(0.0));
    assert!(with(0.0) > with(-1.0));
}

/// Thirst, hunger and cold each count against the post, and more than twice as much when they
/// are twice as bad: a small want is borne, a great one is not.
#[test]
fn each_want_counts_and_a_great_one_far_more_than_a_small_one() {
    let (mut w, ids) = seen(10);
    let well = pull(&w, ids[0]);
    type Want = fn(&mut hf_sim::agents::Agent, f32);
    let wants: [(&str, Want); 4] = [
        ("tired", |a, met| a.needs.rest = met),
        ("thirsty", |a, met| a.needs.thirst = met),
        ("hungry", |a, met| a.needs.hunger = met),
        ("cold", |a, met| a.needs.warmth = met),
    ];
    for (what, set) in wants {
        let mut cost = |met: f32| {
            set(agent(&mut w, ids[0]), met);
            let c = well - pull(&w, ids[0]);
            set(agent(&mut w, ids[0]), 1.0);
            c
        };
        let (small, great) = (cost(0.6), cost(0.2));
        assert!(small > 0.0, "{what}: {small}");
        assert!(great > 2.0 * small, "{what}: {small} then {great}");
    }
}

/// Somebody who knows strangers have robbed the stores keeps the post on a night when somebody
/// who knows of no theft would leave it, though neither has seen where the strangers are camped.
#[test]
fn a_theft_they_know_of_keeps_someone_at_the_post() {
    let (mut w, ids) = night(20);
    let now = w.meta.tick;
    for id in &ids[..2] {
        let a = agent(&mut w, *id);
        a.needs.rest = 0.1;
        a.needs.thirst = 0.6;
    }
    agent(&mut w, ids[1]).known_thefts = hf_sim::thefts::Known {
        portions: 4.0,
        last: now,
        from: None,
    };
    assert!(pull(&w, ids[0]) < 0.0, "{}", pull(&w, ids[0]));
    assert!(pull(&w, ids[1]) > 0.0, "{}", pull(&w, ids[1]));
}

/// Food at `at` and the raider beside it, sent for it.
fn thief_at_the_food(w: &mut World, at: TilePos) {
    let food = w.create_item(
        hf_sim::items::ItemKind::Berries,
        12,
        hf_sim::items::ItemPlace::Ground(at),
        0.6,
        "test",
    );
    let raider = w.bands[0].members[0];
    w.agents.iter_mut().find(|a| a.id == raider).unwrap().pos = at.offset(1, 0, 0);
    w.bands[0].raiders = vec![(raider, food)];
}

fn until_taken(w: &mut World) {
    for _ in 0..60 {
        w.meta.tick += 1;
        hf_sim::threat::step(w);
        if !w.communities[0].gaps.is_empty() {
            return;
        }
    }
    panic!("the thief took nothing");
}

#[test]
fn a_theft_weighs_on_whoever_saw_it_and_on_nobody_else() {
    let (mut w, ids) = night(35);
    // Past the hourly call, which could wake somebody to stand watch.
    w.meta.tick += 2;
    let store = TilePos::new(30, 30, 2);
    for id in &ids {
        agent(&mut w, *id).needs.rest = 0.5;
    }
    // One awake two tiles off, one asleep as near, one awake behind a wall of stone.
    agent(&mut w, ids[0]).pos = store.offset(-2, 0, 0);
    let asleep = agent(&mut w, ids[1]);
    asleep.pos = store.offset(0, 2, 0);
    asleep.activity = Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    agent(&mut w, ids[2]).pos = store.offset(0, -4, 0);
    for x in -3..=3 {
        for z in 0..=1 {
            w.grid.set(
                store.offset(x, -2, z),
                hf_sim::world::Tile::solid(hf_sim::world::Material::STONE_BLOCK),
            );
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    let before: Vec<f32> = ids.iter().map(|id| pull(&w, *id)).collect();
    thief_at_the_food(&mut w, store);
    until_taken(&mut w);
    assert!(agent(&mut w, ids[1]).activity.is_asleep());
    let after: Vec<f32> = ids.iter().map(|id| pull(&w, *id)).collect();
    assert!(after[0] > before[0] + 0.2, "saw it: {before:?} {after:?}");
    assert_eq!(after[1], before[1], "slept through it");
    assert_eq!(after[2], before[2], "behind stone");
}

#[test]
fn a_thief_too_far_off_to_make_out_in_the_dark_is_seen_by_nobody() {
    let (mut w, ids) = night(35);
    // Past the hourly call, which could wake somebody to stand watch.
    w.meta.tick += 2;
    let store = TilePos::new(30, 30, 2);
    // Both awake, with nothing in the way: one near, one who could see that far by day.
    agent(&mut w, ids[0]).pos = store.offset(-4, 0, 0);
    let far = store.offset(-11, 0, 0);
    agent(&mut w, ids[1]).pos = far;
    assert!(hf_sim::mind::perception::can_see(&w.grid, far, store));
    thief_at_the_food(&mut w, store);
    until_taken(&mut w);
    assert!(!agent(&mut w, ids[0]).known_thefts.is_none(), "saw it");
    assert!(agent(&mut w, ids[1]).known_thefts.is_none(), "too dark");
}

#[test]
fn a_gap_is_found_by_somebody_at_the_store_and_stays_unknown_to_one_who_never_looks() {
    let (mut w, ids) = night(35);
    let store = TilePos::new(30, 30, 2);
    w.communities[0].gaps.push(hf_sim::thefts::Gap {
        at: store,
        tick: w.meta.tick,
        taken: 8,
        left: 4,
        looks: 0,
    });
    agent(&mut w, ids[0]).pos = store.offset(1, 0, 0);
    agent(&mut w, ids[1]).pos = store.offset(20, 0, 0);
    agent(&mut w, ids[2]).pos = store.offset(20, 1, 0);
    let mut hours = 0;
    while w
        .agents
        .iter()
        .any(|a| a.id == ids[0] && a.known_thefts.is_none())
    {
        hours += 1;
        assert!(hours < 24, "never noticed");
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 480;
        w.bands[0].raiders.clear();
        hf_sim::threat::step(&mut w);
    }
    assert_eq!(agent(&mut w, ids[0]).known_thefts.portions, 8.0);
    assert!(agent(&mut w, ids[1]).known_thefts.is_none());
}

#[test]
fn a_large_share_gone_and_a_careful_eye_are_likelier_to_show_it() {
    let (mut w, ids) = night(35);
    let now = w.meta.tick;
    let gap = |taken, left| hf_sim::thefts::Gap {
        at: TilePos::new(30, 30, 2),
        tick: now,
        taken,
        left,
        looks: 0,
    };
    let a = agent(&mut w, ids[0]);
    let mut d = a.dispositions.unwrap_or_default();
    d.caution = 0.2;
    a.dispositions = Some(d);
    let p =
        |g: &hf_sim::thefts::Gap, a: &hf_sim::agents::Agent, t| hf_sim::thefts::notices(g, a, t);
    assert!(p(&gap(4, 0), a, now) > 3.0 * p(&gap(4, 40), a, now));
    let careless = p(&gap(4, 4), a, now);
    d.caution = 0.9;
    a.dispositions = Some(d);
    assert!(p(&gap(4, 4), a, now) > careless);
    assert!(p(&gap(4, 4), a, now + TICKS_PER_DAY) < p(&gap(4, 4), a, now));
}

#[test]
fn word_of_a_theft_goes_from_one_to_another_as_far_as_the_teller_is_believed() {
    let (mut w, ids) = night(35);
    let now = w.meta.tick;
    agent(&mut w, ids[0]).known_thefts = hf_sim::thefts::Known {
        portions: 6.0,
        last: now,
        from: None,
    };
    let quiet = pull(&w, ids[1]);
    let at = |w: &World, id| w.agents.iter().position(|a| a.id == id).unwrap();
    agent(&mut w, ids[1]).relate(ids[0], 0.6, 0.6, now);
    agent(&mut w, ids[2]).relate(ids[0], -0.6, 0.0, now);
    for id in [ids[1], ids[2]] {
        let (i, j) = (at(&w, ids[0]), at(&w, id));
        hf_sim::thefts::on_talk(&mut w, i, j);
    }
    let (friend, sceptic) = (
        agent(&mut w, ids[1]).known_thefts,
        agent(&mut w, ids[2]).known_thefts,
    );
    assert_eq!(friend.from, Some(ids[0]));
    assert!(friend.portions > sceptic.portions, "{friend:?} {sceptic:?}");
    assert!(pull(&w, ids[1]) > quiet + 0.1);
}

#[test]
fn the_worry_wears_down_over_quiet_nights_and_a_new_theft_renews_it() {
    let known = hf_sim::thefts::Known {
        portions: 6.0,
        last: 0,
        from: None,
    };
    let day = |d: u64| known.worry(d * TICKS_PER_DAY);
    assert!(day(0) > day(3) && day(3) > day(14) && day(14) > 0.0);
    assert_eq!(hf_sim::thefts::Known::default().worry(0), 0.0);
}

/// The band's camp twenty tiles from a store with a watcher four tiles off, its one raider at the
/// food, and `more` others asleep to nothing at the camp.
fn raid_on_a_watched_store(more: usize) -> (World, TilePos, Vec<hf_sim::ids::AgentId>) {
    let (mut w, ids) = night(20);
    let store = TilePos::new(30, 30, 2);
    w.communities[0].watch = Some((ids[0], w.meta.tick + 2 * TICKS_PER_HOUR));
    agent(&mut w, ids[0]).pos = store.offset(-4, 0, 0);
    let camp = w.bands[0].camp;
    for _ in 0..more {
        let m = w.spawn_agent(Species::Person, camp);
        w.bands[0].members.push(m);
        w.bands[0].size += 1;
    }
    thief_at_the_food(&mut w, store);
    let food = w.bands[0].raiders[0].1;
    w.bands[0].seen = vec![(food, store)];
    w.bands[0].night_taken = 0;
    let band = w.bands[0].members.clone();
    for m in &band {
        agent(&mut w, *m).needs.hunger = 0.6;
    }
    (w, store, band)
}

/// Only the band's own step runs, and whoever is sent somewhere is there at once.
fn band_steps(w: &mut World, ticks: u64) -> usize {
    let before = alarms(w);
    for _ in 0..ticks {
        w.meta.tick += 1;
        hf_sim::threat::step(w);
        for a in w
            .agents
            .iter_mut()
            .filter(|a| a.band.is_some() || a.community.is_none())
        {
            if let Activity::Going { to, .. } = a.activity {
                a.pos = to;
                a.path.clear();
                a.activity = Activity::Idle;
            }
        }
    }
    alarms(w) - before
}

fn alarms(w: &World) -> usize {
    let all = w.events.pending.iter();
    all.filter(|e| e.kind_name() == "raised_alarm").count()
}

/// Shouted off, the band used to send the next of its own for the same food within minutes, and
/// so on all night. Those who were there tell the others, and nobody walks straight back.
#[test]
fn a_band_shouted_off_does_not_walk_straight_back_to_the_same_store() {
    let (mut w, _, _) = raid_on_a_watched_store(3);
    // One more may set out before the first is back with the news. Then nobody does.
    assert!(band_steps(&mut w, 150) <= 2);
    assert_eq!(band_steps(&mut w, TICKS_PER_HOUR), 0);
    assert!(w.bands[0].raiders.is_empty());
}

#[test]
fn hunger_sends_a_raider_back_sooner_and_days_wear_the_shout_down() {
    let (mut w, store, band) = raid_on_a_watched_store(0);
    band_steps(&mut w, 60);
    let i = w.agents.iter().position(|a| a.id == band[0]).unwrap();
    let shout = w.meta.tick;
    let mut goes = |hunger: f32, after: u64| {
        w.agents[i].needs.hunger = hunger;
        w.meta.tick = shout + after;
        hf_sim::raid_nerve::goes(&w, 0, i, store)
    };
    assert!(!goes(0.6, 2 * TICKS_PER_HOUR));
    assert!(goes(0.0, 2 * TICKS_PER_HOUR));
    assert!(!goes(0.0, 0), "not even the starving turn round at once");
    assert!(goes(0.6, 3 * TICKS_PER_DAY));
}

#[test]
fn another_store_feels_safer_and_a_second_shout_teaches_more() {
    let (mut w, store, band) = raid_on_a_watched_store(0);
    band_steps(&mut w, 60);
    let now = w.meta.tick + 2 * TICKS_PER_HOUR;
    let a = agent(&mut w, band[0]);
    let once = hf_sim::raid_nerve::dread(a, store, now);
    assert!(hf_sim::raid_nerve::dread(a, store.offset(0, 20, 0), now) < once);
    a.watched[0].times += 1.0;
    assert!(hf_sim::raid_nerve::dread(a, store, now) > once);
}

/// Somebody of the band who was not there and has not been told weighs nothing against going.
#[test]
fn only_those_who_were_there_or_were_told_are_held_back() {
    let (mut w, store, band) = raid_on_a_watched_store(2);
    // One is away from the camp and out of earshot, one is awake in it.
    let camp = w.bands[0].camp;
    agent(&mut w, band[1]).pos = camp.offset(8, 20, 0);
    // Nobody else is sent out tonight.
    w.bands[0].night_taken = 99;
    band_steps(&mut w, 120);
    let now = w.meta.tick;
    let mut dread = |id| hf_sim::raid_nerve::dread(agent(&mut w, id), store, now);
    let (own, away, told) = (dread(band[0]), dread(band[1]), dread(band[2]));
    assert_eq!(away, 0.0);
    assert!(told > 0.0 && told < own, "told {told}, there {own}");
}

/// A starving raider chased from one store used to turn straight to the next one a few steps off,
/// and so round the settlement all night with the watcher behind them.
#[test]
fn a_starving_raider_chased_off_runs_home_and_does_not_go_round_the_other_stores() {
    let (mut w, store, band) = raid_on_a_watched_store(0);
    let second = store.offset(0, 11, 0);
    let food = w.create_item(
        hf_sim::items::ItemKind::Berries,
        12,
        hf_sim::items::ItemPlace::Ground(second),
        0.6,
        "test",
    );
    w.bands[0].seen.push((food, second));
    agent(&mut w, band[0]).needs.hunger = 0.02;
    band_steps(&mut w, 1);
    for _ in 0..50 {
        if alarms(&w) > 0 {
            break;
        }
        w.meta.tick += 1;
        hf_sim::threat::step(&mut w);
    }
    let camp = w.bands[0].camp;
    assert!(w.bands[0].raiders.is_empty());
    assert!(matches!(
        agent(&mut w, band[0]).activity,
        Activity::Going { to, .. } if to == camp
    ));
    // Hunger does send them out again, but not over and over.
    let watcher = w.communities[0].watch.unwrap().0;
    w.communities[0].watch = Some((watcher, u64::MAX));
    let (mut tries, mut out) = (0, false);
    for _ in 0..80 {
        agent(&mut w, watcher).pos = store.offset(-4, 0, 0);
        tries += band_steps(&mut w, 50);
        out |= !w.bands[0].raiders.is_empty() || w.bands[0].night_taken > 0 || tries > 0;
    }
    assert!(out, "a starving raider never tried again");
    assert!(tries <= 5, "{tries} more alarms in under four hours");
}

/// Two strangers camped twenty tiles off, `days` into going without food, with `food` portions
/// known to them at the store: whether they are still camped a band step later.
fn still_camped(days: f32, food: u32, shouts: f32) -> bool {
    let (mut w, _) = night(20);
    let camp = w.bands[0].camp;
    let other = w.spawn_agent(Species::Person, camp);
    w.bands[0].members.push(other);
    w.bands[0].size = 2;
    // They have taken their fill for the night, so nobody goes out in the meantime.
    w.bands[0].night_taken = 6;
    let now = w.meta.tick;
    let store = TilePos::new(30, 30, 2);
    if food > 0 {
        let id = w.create_item(
            hf_sim::items::ItemKind::Berries,
            food,
            hf_sim::items::ItemPlace::Ground(store),
            0.6,
            "test",
        );
        w.bands[0].seen.push((id, store));
    }
    for m in w.bands[0].members.clone() {
        let a = agent(&mut w, m);
        a.band = Some(1);
        a.needs.hunger = if days > 0.0 { 0.0 } else { 0.8 };
        a.needs.thirst = 1.0;
        a.starving_ticks = (days * TICKS_PER_DAY as f32) as u32;
        if shouts > 0.0 {
            a.watched.push(hf_sim::raid_nerve::Watched {
                at: store,
                tick: now,
                times: shouts,
                own: true,
            });
        }
    }
    band_steps(&mut w, 100);
    matches!(w.bands[0].state, BandState::Camped(_))
}

#[test]
fn a_starving_band_with_nothing_to_hope_for_goes_home() {
    assert!(still_camped(0.0, 0, 0.0), "fed, they stay");
    assert!(still_camped(0.1, 0, 0.0), "a bad morning sends nobody home");
    assert!(!still_camped(1.8, 0, 0.0), "near dying, they go");
}

#[test]
fn food_they_could_still_go_for_keeps_a_hungry_band_and_a_watched_store_does_not() {
    let days = 1.4;
    assert!(
        still_camped(days, 40, 0.0),
        "food nobody watches is worth another night"
    );
    assert!(
        !still_camped(days, 40, 3.0),
        "food they have been shouted off is not"
    );
    assert!(!still_camped(days, 0, 0.0));
}

/// The test above hands the word over itself. This one lets two people finish a talk.
#[test]
fn an_ordinary_talk_carries_word_of_a_theft() {
    let (mut w, ids) = night(35);
    let now = w.meta.tick;
    agent(&mut w, ids[0]).known_thefts = hf_sim::thefts::Known {
        portions: 6.0,
        last: now,
        from: None,
    };
    for (me, other) in [(ids[0], ids[1]), (ids[1], ids[0])] {
        let a = agent(&mut w, me);
        a.relate(other, 0.9, 0.5, now);
        a.mood = 0.5;
        a.activity = Activity::Talking {
            with: other,
            ticks_left: 1,
        };
    }
    hf_sim::systems::act::step(&mut w);
    assert_eq!(agent(&mut w, ids[1]).known_thefts.from, Some(ids[0]));
}
