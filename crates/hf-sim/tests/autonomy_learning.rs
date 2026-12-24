//! Personal outcomes, reports, and recovery using the real execution path.
use hf_sim::experience;
use hf_sim::ids::TilePos;
use hf_sim::mind::{Activity, Known, ObservationKind, Skill};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::systems::{act, perceive};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const HOME: TilePos = TilePos::new(20, 20, 2);

fn valley() -> (World, [usize; 3]) {
    let mut w = World::generate(5470, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(3);
    let people = std::array::from_fn(|i| w.agents.iter().position(|a| a.id == ids[i]).unwrap());
    w.policy.learning = true;
    for i in people {
        let a = &mut w.agents[i];
        a.pos = HOME;
        a.activity = Activity::Idle;
        a.mood = 0.5;
        a.needs.hunger = 0.6;
        a.skills.states[Skill::Social as usize].xp = 110.0;
        a.skills.practise(Skill::Social, 0.0);
        a.knowledge = Default::default();
    }
    (w, people)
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

fn berry(w: &mut World, i: usize, pos: TilePos) {
    let tick = w.meta.tick;
    w.agents[i].knowledge.note(
        Known::FoodPlant(pos),
        pos,
        tick,
        PlantKind::BerryBush as u16,
    );
}

fn pick(w: &mut World, i: usize, pos: TilePos, fruit: f32) {
    w.plants.retain(|p| p.pos != pos);
    let mut plant = Plant::new(pos, PlantKind::BerryBush, 1.0, 1);
    plant.fruit = fruit;
    w.plants.push(plant);
    w.agents[i].pos = pos;
    w.agents[i].activity = Activity::Foraging {
        plant: pos,
        ticks_left: 1,
    };
    act::step(w);
}

#[test]
fn repeated_failed_walks_affect_only_the_traveller_and_decay() {
    let (mut w, [a, b, _]) = valley();
    let to = HOME.offset(7, 0, 0);
    let mut last = 0.0;
    for _ in 0..2 {
        w.agents[a].activity = Activity::Going {
            to,
            then: Box::new(Activity::Idle),
        };
        w.agents[a].path_blocked = true;
        act::step(&mut w);
        let learned = experience::adjustment(&w, a, to);
        assert!(learned < last);
        assert_eq!(experience::adjustment(&w, b, to), 0.0);
        last = learned;
        w.meta.tick += 1;
    }
    w.meta.tick += TICKS_PER_DAY;
    assert_eq!(experience::adjustment(&w, a, to), 0.0);
    experience::worked(&mut w, a, to);
    assert!(experience::adjustment(&w, a, to) > 0.0);
}

#[test]
fn an_empty_bush_prompts_a_question_and_an_answer_can_change_the_plan() {
    let (mut w, [a, b, _]) = valley();
    let old = HOME.offset(1, 0, 0);
    let fresh = HOME.offset(7, 0, 0);
    berry(&mut w, a, old);
    pick(&mut w, a, old, 0.30);
    assert!(experience::asking(&w, a) > 0.0);
    assert!(experience::adjustment(&w, a, old) < 0.0);
    assert!(w.agents[a].knowledge.get(Known::FoodPlant(old)).is_none());
    berry(&mut w, b, fresh);
    // Low conversational warmth wouldn't elicit unsolicited news.
    for n in [a, b] {
        w.agents[n].skills.states[Skill::Social as usize].level = 0.0;
    }
    talk(&mut w, a, b);
    assert_eq!(
        experience::source(&w, a, Known::FoodPlant(fresh)),
        Some(w.agents[b].id)
    );
    assert_eq!(experience::asking(&w, a), 0.0);
    w.meta.tick += TICKS_PER_HOUR;
    pick(&mut w, a, old, 0.31);
    assert!(experience::adjustment(&w, a, old) > 0.0);
    let lesson = w.agents[a]
        .learning
        .lessons
        .iter()
        .find(|l| l.cue == ObservationKind::ResourceDepletion && l.pos == Some(old))
        .unwrap();
    assert_eq!((lesson.confirmations, lesson.contradictions), (1, 1));
    let record = w.agents[a]
        .problems
        .records
        .iter()
        .find(|p| p.pos == old && p.kind == hf_sim::mind::ProblemKind::ResourceDepletion)
        .unwrap();
    assert_eq!(record.attempts.len(), 2);
    assert!(!record.attempts[0].success && record.attempts[1].success);
    assert_eq!(record.status, hf_sim::mind::ProblemStatus::Resolved);
}

#[test]
fn reports_retain_the_original_sighting_and_only_useful_tips_earn_credit() {
    let (mut w, [a, b, c]) = valley();
    let pos = HOME.offset(5, 0, 0);
    berry(&mut w, a, pos);
    let key = Known::FoodPlant(pos);
    let seen = w.meta.tick;
    talk(&mut w, a, b);
    let first = w.agents[b].knowledge.get(key).unwrap().confidence;
    assert_eq!(first, w.policy.hearsay);
    w.meta.tick += 1;
    talk(&mut w, b, c);
    let heard = w.agents[c].knowledge.get(key).unwrap();
    assert_eq!(heard.seen_tick, seen);
    assert!(heard.confidence <= first);
    assert_eq!(experience::source(&w, c, key), Some(w.agents[a].id));
    pick(&mut w, b, pos, 0.31);
    w.meta.tick += 1;
    let next = HOME.offset(7, 0, 0);
    berry(&mut w, a, next);
    talk(&mut w, a, b);
    let second = w.agents[b].knowledge.get(Known::FoodPlant(next)).unwrap();
    assert!(second.confidence > first && second.confidence < 1.0);
}

#[test]
fn checking_a_report_in_person_prevents_recircularization() {
    let (mut w, [a, b, _]) = valley();
    let pos = HOME.offset(1, 0, 0);
    berry(&mut w, a, pos);
    talk(&mut w, a, b);
    let key = Known::FoodPlant(pos);
    assert!(w.agents[b].knowledge.get(key).is_some());
    w.meta.tick += u64::from(perceive::STRIPE) + b as u64;
    perceive::step(&mut w);
    assert!(w.agents[b].knowledge.get(key).is_none());
    talk(&mut w, a, b);
    assert!(w.agents[b].knowledge.get(key).is_none());
    w.meta.tick += 1;
    berry(&mut w, a, pos);
    talk(&mut w, a, b);
    assert!(w.agents[b].knowledge.get(key).is_some());
}

#[test]
fn people_age_faster_in_memory_than_water_and_baseline_leaves_both_unchanged() {
    let (mut w, [a, b, _]) = valley();
    let who = Known::Agent(w.agents[b].id);
    let water = Known::Water(HOME);
    for k in [who, water] {
        w.agents[a].knowledge.note(k, HOME, w.meta.tick, 0);
    }
    w.meta.tick += TICKS_PER_HOUR;
    let weight = |w: &World, k| experience::confidence(w, k, w.agents[a].knowledge.get(k).unwrap());
    assert!(weight(&w, who) < weight(&w, water));
    w.policy.learning = false;
    assert_eq!(weight(&w, who), 1.0);
    assert_eq!(weight(&w, water), 1.0);
    experience::blocked(&mut w, a, HOME);
    assert!(w.agents[a].experience.is_empty());
}

#[test]
fn hearing_prompts_a_bounded_check_without_revealing_the_source() {
    let (mut w, [a, b, _]) = valley();
    let pos = HOME.offset(5, 0, 0);
    w.agents[a].needs.warmth = 1.0;
    w.agents[a].needs.rest = 1.0;
    w.agents[a].needs.thirst = 1.0;
    let person = w.agents[b].id;
    w.sounds
        .push(perceive::Sound::scream(pos, Some(person), None));
    perceive::hear(&mut w);
    assert_eq!(experience::investigate(&w, a).unwrap().0, pos);
    assert!(w.agents[a].knowledge.get(Known::Agent(person)).is_none());
    w.agents[a].pos = pos;
    w.agents[a].activity = Activity::Going {
        to: pos,
        then: Box::new(Activity::Loitering { ticks_left: 40 }),
    };
    act::step(&mut w);
    w.agents[a].pos = HOME;
    assert!(experience::investigate(&w, a).is_none());
}

#[test]
fn a_food_tip_respects_what_either_party_knows_about_the_species() {
    for warned in [None, Some(0usize), Some(1)] {
        let (mut w, [a, b, _]) = valley();
        let old = HOME.offset(1, 0, 0);
        berry(&mut w, a, old);
        pick(&mut w, a, old, 0.0);
        let safe = HOME.offset(4, 0, 0);
        let unsafe_spot = HOME.offset(7, 0, 0);
        let species = PlantKind::Hemlock;
        for i in [a, b] {
            w.agents[i].techniques.list.clear();
            w.agents[i].shuns.clear();
        }
        berry(&mut w, b, safe);
        w.meta.tick += 1;
        w.agents[b].knowledge.note(
            Known::FoodPlant(unsafe_spot),
            unsafe_spot,
            w.meta.tick,
            species as u16,
        );
        if let Some(index) = warned {
            w.agents[[a, b][index]].shuns.push(species);
        }
        talk(&mut w, a, b);
        let knows = |p| w.agents[a].knowledge.get(Known::FoodPlant(p)).is_some();
        assert_eq!(knows(unsafe_spot), warned.is_none());
        assert_eq!(knows(safe), warned.is_some());
    }
}

/// #444: a fight a few tiles off is heard as a clash. A curious, bold bystander is drawn to look
/// (and is not told who is fighting); a cautious one carries on.
#[test]
fn a_fight_nearby_draws_eyes() {
    use hf_sim::events::{EventKind, Severity};
    use hf_sim::mind::Dispositions;
    let (mut w, [a, b, c]) = valley();
    w.policy.personality = true;
    w.policy.version = 4;
    let at = HOME.offset(6, 0, 0);
    for (i, curiosity, caution) in [(a, 0.8, 0.2), (b, 0.1, 0.9)] {
        let p = &mut w.agents[i];
        p.needs.warmth = 1.0;
        p.needs.rest = 1.0;
        p.needs.thirst = 1.0;
        p.dispositions = Some(Dispositions {
            curiosity,
            caution,
            warmth: 0.1,
            ..Default::default()
        });
    }
    let x = w.agents[c].id;
    let y = x; // one brawler is enough for the sound
    w.events.push(
        w.meta.tick,
        Some(at),
        Severity::Notable,
        EventKind::Fought { a: x, b: y },
    );
    w.last_events = w.events.drain();
    perceive::hear(&mut w);
    let drawn = experience::investigate(&w, a).expect("the curious one turns to look");
    assert_eq!(drawn.0, at);
    assert!(
        experience::investigate(&w, b).is_none(),
        "the cautious one carries on"
    );
    assert!(w.agents[a].knowledge.get(Known::Agent(x)).is_none());
}

/// #444: a fight in sight stops someone in the middle of a long talk, once an hour at most. The
/// curious, bold one goes to look (with learning on, by the fight's sound); the cautious one gets
/// away rather than carrying on.
#[test]
fn a_fight_in_sight_stops_a_curious_talker_only() {
    use hf_sim::events::{EventKind, Severity};
    use hf_sim::mind::Dispositions;
    let (mut w, [a, b, c]) = valley();
    w.policy.personality = true;
    w.policy.version = 4;
    w.ensure_nav();
    let at = HOME.offset(6, 0, 0);
    let x = w.agents[c].id;
    for (i, curiosity, caution) in [(a, 0.8, 0.2), (b, 0.1, 0.9)] {
        let p = &mut w.agents[i];
        p.needs.warmth = 1.0;
        p.needs.rest = 1.0;
        p.needs.thirst = 1.0;
        p.needs.hunger = 1.0;
        p.dispositions = Some(Dispositions {
            curiosity,
            caution,
            warmth: 0.1,
            ..Default::default()
        });
        p.activity = Activity::Talking {
            with: x,
            ticks_left: 600,
        };
    }
    w.agents[c].activity = Activity::Talking {
        with: w.agents[a].id,
        ticks_left: 600,
    };
    for _ in 0..3 {
        w.events.push(
            w.meta.tick,
            Some(at),
            Severity::Notable,
            EventKind::Fought { a: x, b: x },
        );
        w.step();
    }
    assert!(
        !matches!(w.agents[a].activity, Activity::Talking { .. }),
        "the curious one turned to look: {:?}",
        w.agents[a].activity
    );
    assert!(
        matches!(
            &w.agents[b].activity,
            Activity::Going { then, .. } if matches!(**then, Activity::Staying { why: hf_sim::mind::Stay::Sheltering, .. })
        ),
        "the cautious one got away: {:?}",
        w.agents[b].activity
    );
}
