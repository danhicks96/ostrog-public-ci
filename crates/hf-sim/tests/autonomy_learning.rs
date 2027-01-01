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

#[test]
fn only_a_living_available_partner_can_exchange_news() {
    use hf_sim::events::EventKind;
    #[derive(Clone, Copy, Debug)]
    enum Partner {
        Here,
        Far,
        Dead,
        Down,
    }
    for consent in [false, true] {
        for partner in [Partner::Here, Partner::Far, Partner::Dead, Partner::Down] {
            let (mut w, [a, b, _]) = valley();
            w.policy.cooperation = consent;
            let (x, y) = (w.agents[a].id, w.agents[b].id);
            let first = HOME.offset(4, 0, 0);
            let second = HOME.offset(6, 0, 0);
            berry(&mut w, a, first);
            berry(&mut w, b, second);
            for (n, other) in [(a, y), (b, x)] {
                let p = &mut w.agents[n];
                p.needs.rest = 0.8;
                p.needs.thirst = 0.8;
                p.needs.warmth = 0.8;
                p.relate(other, 0.9, 0.5, w.meta.tick);
                p.activity = Activity::Talking {
                    with: other,
                    ticks_left: 1,
                };
            }
            // Both people had joined. Only the last instant of contact differs.
            match partner {
                Partner::Here => {}
                Partner::Far => w.agents[b].pos = HOME.offset(3, 0, 0),
                Partner::Dead => hf_sim::systems::life::die(&mut w, y, "a wound".into()),
                Partner::Down => {
                    w.agents[b].activity = Activity::Down {
                        until: w.meta.tick + 100,
                    }
                }
            }
            assert!(w.agents[a]
                .knowledge
                .get(Known::FoodPlant(second))
                .is_none());
            assert!(w.agents[b].knowledge.get(Known::FoodPlant(first)).is_none());
            let start = w.events.pending.len();
            act::step(&mut w);
            let met = w.events.pending[start..]
                .iter()
                .any(|e| matches!(e.kind, EventKind::Talked { .. }));
            let yes = matches!(partner, Partner::Here);
            assert_eq!(met, yes, "{consent} {partner:?}");
            for (i, at) in [(a, second), (b, first)] {
                assert_eq!(
                    w.agents[i].knowledge.get(Known::FoodPlant(at)).is_some(),
                    yes,
                    "{consent} {partner:?} {i}"
                );
            }
        }
    }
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

// The twelve most recent tips influence attention. A still-retained
// belief must not acquire a different witness when that list turns over.
fn report_pressure(others: i32, learning: bool) -> (World, [usize; 3], Known, u64) {
    let (mut w, people @ [a, b, _]) = valley();
    let pos = HOME.offset(7, 0, 0);
    let key = Known::FoodPlant(pos);
    let seen = w.meta.tick;
    w.policy.learning = learning;
    berry(&mut w, a, pos);
    talk(&mut w, a, b);
    assert_eq!(w.agents[b].knowledge.get(key).unwrap().seen_tick, seen);
    if learning {
        assert_eq!(experience::source(&w, b, key), Some(w.agents[a].id));
    }
    w.policy.learning = true;
    for n in 0..others {
        w.meta.tick += 1;
        let p = HOME.offset(n + 1, 5, 0);
        let t = w.meta.tick;
        w.agents[a].knowledge.note(Known::Water(p), p, t, 0);
        talk(&mut w, a, b);
        assert_eq!(
            w.agents[b]
                .knowledge
                .get(Known::Water(p))
                .unwrap()
                .seen_tick,
            t
        );
    }
    assert_eq!(w.agents[b].knowledge.get(key).unwrap().seen_tick, seen);
    (w, people, key, seen)
}

fn report_relay(others: i32, learning: bool, load: bool) {
    let (mut w, [a, b, c], key, seen) = report_pressure(others, learning);
    w.meta.tick += 1;
    if load {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("talk.hfsave");
        let mut db = hf_sim::chronicle::Chronicle::in_memory().unwrap();
        let before = hf_sim::digest::digest(&w);
        hf_sim::save::write(&w, &mut db, &path).unwrap();
        hf_sim::save::verify(&path).unwrap();
        w = hf_sim::save::read(&path).unwrap().0;
        assert_eq!(hf_sim::digest::digest(&w), before);
    }
    assert!(w.agents[c].knowledge.get(key).is_none());
    let first = w.agents[b].knowledge.get(key).unwrap().confidence;
    talk(&mut w, b, c);
    let told = w.agents[c].knowledge.get(key).unwrap();
    assert_eq!(told.seen_tick, seen);
    assert!(told.confidence <= first);
    eprintln!("other={others} restored={load} learning={learning} witness={:?} relay={:?} via origin={:?} recipient origin={:?}",w.agents[a].id,w.agents[b].id,experience::source(&w,b,key),experience::source(&w,c,key));
    assert_eq!(experience::source(&w, c, key), Some(w.agents[a].id));
    assert_eq!(experience::source(&w, b, key), Some(w.agents[a].id));
}

#[test]
fn short_relay_preserves_the_initial_witness() {
    report_relay(0, true, false);
}
#[test]
fn unrelated_tips_do_not_promote_a_relay_to_a_witness() {
    report_relay(12, true, false);
}
#[test]
fn a_restored_relay_retains_the_initial_witness() {
    report_relay(12, true, true);
}
#[test]
fn turning_on_learning_cannot_promote_a_relay_to_a_witness() {
    report_relay(0, false, false);
}

#[test]
fn the_witness_cannot_relearn_their_own_news_after_unrelated_tips() {
    let (mut w, [a, b, _], key, _) = report_pressure(12, true);
    w.agents[a].knowledge.forget(key);
    w.meta.tick += 1;
    talk(&mut w, b, a);
    assert!(w.agents[a].knowledge.get(key).is_none());
}

fn seeing_again(delay: u64) {
    let (mut w, [_, b, c], key, seen) = report_pressure(0, true);
    w.meta.tick += delay;
    let pos = HOME.offset(7, 0, 0);
    berry(&mut w, b, pos);
    assert_eq!(w.agents[b].knowledge.get(key).unwrap().confidence, 1.0);
    talk(&mut w, b, c);
    assert_eq!(
        w.agents[c].knowledge.get(key).unwrap().seen_tick,
        seen + delay
    );
    assert_eq!(experience::source(&w, c, key), Some(w.agents[b].id));
    assert_eq!(experience::source(&w, b, key), None);
}
#[test]
fn a_same_tick_sighting_supersedes_a_matching_tip() {
    seeing_again(0);
}
#[test]
fn a_later_sighting_supersedes_a_matching_tip() {
    seeing_again(1);
}

#[test]
fn a_report_from_the_future_is_not_evidence() {
    let (mut w, [a, b, _]) = valley();
    let pos = HOME.offset(7, 0, 0);
    let key = Known::FoodPlant(pos);
    let future = w.meta.tick + 1;
    w.agents[a]
        .knowledge
        .note(key, pos, future, PlantKind::BerryBush as u16);
    talk(&mut w, a, b);
    assert!(w.agents[b].knowledge.get(key).is_none());
    w.meta.tick = future;
    talk(&mut w, a, b);
    assert_eq!(experience::source(&w, b, key), Some(w.agents[a].id));
}

// Imported beliefs without a speaker remain useful locally. Their
// existence is not permission to invent a witness by repeating them.
#[test]
fn an_unattributed_tip_cannot_be_retold_as_a_sighting() {
    let (mut w, [_, b, c]) = valley();
    let pos = HOME.offset(7, 0, 0);
    let key = Known::FoodPlant(pos);
    let t = w.meta.tick;
    assert!(w.agents[b]
        .knowledge
        .note_heard(key, pos, t, PlantKind::BerryBush as u16, 1.0));
    talk(&mut w, b, c);
    assert!(w.agents[b].knowledge.get(key).is_some());
    assert!(w.agents[c].knowledge.get(key).is_none());
    berry(&mut w, b, pos);
    talk(&mut w, b, c);
    assert_eq!(experience::source(&w, c, key), Some(w.agents[b].id));
}

#[test]
fn forgetting_and_seeing_a_place_again_clears_its_retired_source() {
    let (mut w, [a, b, c], key, _) = report_pressure(0, true);
    w.agents[b].knowledge.doubt(key);
    assert_eq!(experience::source(&w, b, key), Some(w.agents[a].id));
    w.agents[b].knowledge.forget(key);
    assert!(w.agents[b].knowledge.get(key).is_none());
    assert_eq!(experience::source(&w, b, key), None);
    berry(&mut w, b, HOME.offset(7, 0, 0));
    talk(&mut w, b, c);
    assert_eq!(experience::source(&w, c, key), Some(w.agents[b].id));
}

fn private_note(water: bool, already_known: bool, speaker_forgot: bool) {
    let (mut w, [a, b, _]) = valley();
    let older = HOME.offset(6, 0, 0);
    let newer = HOME.offset(7, 0, 0);
    let key = |p| {
        if water {
            Known::Water(p)
        } else {
            Known::FoodPlant(p)
        }
    };
    let tag = if water {
        0
    } else {
        PlantKind::BerryBush as u16
    };
    let now = w.meta.tick;
    w.agents[a].knowledge.note(key(older), older, now - 2, tag);
    w.agents[a].knowledge.note(key(newer), newer, now - 1, tag);
    if speaker_forgot {
        w.agents[a].knowledge.forget(key(newer));
    }
    if already_known {
        w.agents[b].knowledge.note(key(newer), newer, now, tag);
    }
    assert_eq!(experience::asking(&w, b), 0.0);
    let before = w.events.pending.len();
    talk(&mut w, a, b);
    assert!(w.events.pending[before..]
        .iter()
        .any(|e| matches!(e.kind, hf_sim::events::EventKind::Talked { .. })));
    let has_old = w.agents[b].knowledge.get(key(older)).is_some();
    let received = w.agents[b].knowledge.get(key(newer)).unwrap();
    eprintln!("water={water} privately_known={already_known} speaker_forgot={speaker_forgot} told_older={has_old} first_clock={}",received.seen_tick);
    if already_known {
        assert_eq!(received.seen_tick, now);
        assert_eq!(received.confidence, 1.0);
        assert_eq!(experience::source(&w, b, key(newer)), None);
    } else {
        assert_eq!(received.seen_tick, now - 1);
        assert_eq!(experience::source(&w, b, key(newer)), Some(w.agents[a].id));
    }
    assert_eq!(has_old, speaker_forgot);
    if has_old {
        assert_eq!(experience::source(&w, b, key(older)), Some(w.agents[a].id));
    }
}
#[test]
fn a_private_sighting_cannot_redirect_the_speakers_water_tip() {
    private_note(true, true, false);
}
#[test]
fn a_private_sighting_cannot_redirect_the_speakers_food_tip() {
    private_note(false, true, false);
}
#[test]
fn the_speaker_uses_the_latest_retained_sighting() {
    for water in [false, true] {
        private_note(water, false, false);
        private_note(water, true, true);
    }
}

// Two holders can relay one witness without becoming two independent roots.
#[test]
fn an_independent_sighting_can_confirm_a_tip_once_without_strengthening_it() {
    use hf_sim::mind::knowledge::Basis;
    let (mut w, [a, b, c]) = valley();
    let p = HOME.offset(7, 0, 0);
    let k = Known::FoodPlant(p);
    let now = w.meta.tick;
    berry(&mut w, a, p);
    talk(&mut w, a, b);
    talk(&mut w, a, c);
    let first = w.agents[c].knowledge.get(k).unwrap().confidence;
    talk(&mut w, b, c);
    assert_eq!(w.agents[c].knowledge.confirmation(k), None);
    berry(&mut w, b, p);
    w.meta.tick += 1;
    talk(&mut w, b, c);
    let confirmation = Some(Basis::Told {
        origin: w.agents[b].id,
        via: w.agents[b].id,
        via_since: now,
        heard: now + 1,
        hops: 1,
    });
    assert_eq!(w.agents[c].knowledge.confirmation(k), confirmation);
    w.meta.tick += 1;
    talk(&mut w, b, c);
    assert_eq!(w.agents[c].knowledge.confirmation(k), confirmation);
    assert_eq!(experience::source(&w, c, k), Some(w.agents[a].id));
    let belief = w.agents[c].knowledge.get(k).unwrap();
    assert_eq!((belief.confidence, belief.seen_tick), (first, now));
    w.agents[c].knowledge.doubt(k);
    assert_eq!(w.agents[c].knowledge.confirmation(k), confirmation);
    assert_eq!(experience::source(&w, c, k), Some(w.agents[a].id));
    let bytes = rmp_serde::to_vec_named(&w.agents[c].knowledge).unwrap();
    let restored: hf_sim::mind::Knowledge = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(restored.confirmation(k), confirmation);
    berry(&mut w, c, p);
    assert_eq!(w.agents[c].knowledge.confirmation(k), None);
    assert_eq!(experience::source(&w, c, k), None);
}

#[test]
fn a_retired_report_does_not_prompt_a_check_of_a_direct_sighting() {
    let (mut w, [_, b, _], k, _) = report_pressure(0, true);
    let at = w.agents[b].knowledge.get(k).unwrap().pos;
    assert_eq!(experience::investigate(&w, b).map(|x| x.0), Some(at));
    berry(&mut w, b, at);
    assert_eq!(experience::investigate(&w, b), None);
}

#[test]
fn an_older_save_cannot_supply_an_eyewitness_from_confidence() {
    use hf_sim::mind::knowledge::{Basis, Belief, Knowledge};
    #[derive(serde::Serialize)]
    struct Earlier {
        map: std::collections::BTreeMap<Known, Belief>,
    }
    let (mut w, [a, b, _]) = valley();
    let p = HOME.offset(7, 0, 0);
    let k = Known::FoodPlant(p);
    berry(&mut w, a, p);
    let before = rmp_serde::to_vec_named(&Earlier {
        map: w.agents[a].knowledge.map.clone(),
    })
    .unwrap();
    let old: Knowledge = rmp_serde::from_slice(&before).unwrap();
    assert_eq!(old.basis(k), Some(Basis::Unknown));
    assert_eq!(rmp_serde::to_vec_named(&old).unwrap(), before);
    w.agents[a].knowledge = old;
    talk(&mut w, a, b);
    assert!(w.agents[b].knowledge.get(k).is_none());
    let now = w.meta.tick;
    w.agents[a].knowledge.note(Known::Water(HOME), HOME, now, 0);
    assert_eq!(w.agents[a].knowledge.basis(k), Some(Basis::Unknown));
    talk(&mut w, a, b);
    assert!(w.agents[b].knowledge.get(k).is_none());
    assert_eq!(
        experience::source(&w, b, Known::Water(HOME)),
        Some(w.agents[a].id)
    );
    berry(&mut w, a, p);
    talk(&mut w, a, b);
    assert_eq!(experience::source(&w, b, k), Some(w.agents[a].id));
}

#[test]
fn a_silent_safety_refusal_does_not_disclose_the_next_plant() {
    let (mut w, [a, b, _]) = valley();
    for i in [a, b] {
        w.agents[i].techniques.list.clear();
        w.agents[i].shuns.clear();
    }
    let safe = HOME.offset(3, 0, 0);
    let danger = HOME.offset(8, 0, 0);
    berry(&mut w, a, safe);
    w.meta.tick += 1;
    w.agents[a].knowledge.note(
        Known::FoodPlant(danger),
        danger,
        w.meta.tick,
        PlantKind::Hemlock as u16,
    );
    w.agents[b].shuns.push(PlantKind::Hemlock);
    assert_eq!(experience::asking(&w, b), 0.0);
    talk(&mut w, a, b);
    for p in [safe, danger] {
        assert!(w.agents[b].knowledge.get(Known::FoodPlant(p)).is_none());
    }
    w.agents[a].shuns.push(PlantKind::Hemlock);
    talk(&mut w, a, b);
    assert_eq!(
        experience::source(&w, b, Known::FoodPlant(safe)),
        Some(w.agents[a].id)
    );
}
