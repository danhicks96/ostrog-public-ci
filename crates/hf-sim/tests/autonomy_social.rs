//! Voluntary apprenticeship uses local, revocable commitments and real techniques.
use hf_sim::cooperation::{appointment, explain, offer, step, welcomes, willingness};
use hf_sim::culture::CustomKind;
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::techniques::{Learned, Technique::Carpentry};
use hf_sim::mind::{Activity, Dispositions, Needs};
use hf_sim::policy::DecisionPolicy;
use hf_sim::systems::{act, crafts, learn};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE, TICKS_PER_YEAR};
use hf_sim::work::ResKey;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn workshop() -> World {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::enhanced();
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 8 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.agents.retain(|a| ids.contains(&a.id));
    for (i, a) in w.agents.iter_mut().enumerate() {
        a.pos = TilePos::new(30 + i as i32, 30, 2);
        a.born = -(TICKS_PER_YEAR as i64) * 40;
        a.activity = Activity::Idle;
        a.dispositions = Some(Dispositions::default());
        a.relationships.clear();
        a.traits.list.clear();
        a.memories.long.clear();
        a.techniques.list.clear();
        a.needs = Needs::default();
        a.mood = 0.0;
        a.stress = 0.;
    }
    w.agents[0]
        .techniques
        .learn(Carpentry, Learned::Past, 0.8, w.meta.tick);
    w
}

#[test]
fn a_prior_commitment_blocks_a_second_offer_until_later() {
    let mut w = workshop();
    assert!(offer(&mut w, 0, 1, Carpentry, true));
    let commitment = w.agents[0].cooperation.promise;
    assert!(!offer(&mut w, 0, 2, Carpentry, true));
    assert_eq!(w.agents[0].cooperation.promise, commitment);
    assert!(w.agents[2].cooperation.promise.is_none());
    assert_eq!(w.agents[0].cooperation.refused, 1);
    assert!(explain(&w, 2).iter().any(|s| s.contains("another promise")));
    assert!(!welcomes(&w, 2, &w.agents[0]));
    w.meta.tick += TICKS_PER_DAY;
    step(&mut w);
    assert!(w.agents[1].cooperation.promise.is_none());
    assert_eq!(w.agents[0].cooperation.lapsed, 1);
    assert!(offer(&mut w, 0, 2, Carpentry, true));
}

#[test]
fn disappearance_invalidates_both_sides_without_awarding_a_lesson() {
    for mode in 0..4 {
        let mut w = workshop();
        assert!(offer(&mut w, 0, 1, Carpentry, true));
        match mode {
            0 => w.agents[0].alive = false,
            1 => w.agents[1].leaving = true,
            2 => w.agents[0].community = None,
            _ => {
                w.agents.remove(0);
            }
        }
        w.meta.tick += TICKS_PER_MINUTE;
        step(&mut w);
        for a in &w.agents {
            assert!(a.cooperation.promise.is_none());
            assert_eq!(a.cooperation.learned, 0);
            assert_eq!(a.cooperation.fulfilled, 0);
        }
    }
}

#[test]
fn an_apprentice_can_succeed_the_teacher_and_teach_another_person() {
    let mut w = workshop();
    let cid = w.agents[0].community.unwrap();
    let mentor = w.agents[0].id;
    let before = willingness(&w.agents[1], mentor, 0.2, 0.2, w.meta.tick);
    assert!(offer(&mut w, 0, 1, Carpentry, true));
    assert!(!w.agents[1].techniques.knows(Carpentry));
    assert!(appointment(&w, 1).is_none());
    w.meta.tick += 5 * TICKS_PER_MINUTE;
    assert_eq!(appointment(&w, 1).unwrap().0, mentor);
    learn::witnessed(&mut w, 0, Carpentry);
    assert!(w.agents[1].techniques.knows(Carpentry));
    assert!(willingness(&w.agents[1], mentor, 0.2, 0.2, w.meta.tick) > before);
    assert_eq!(w.agents[0].cooperation.fulfilled, 1);
    w.agents[0].alive = false;
    // Isolate succession from an unrelated bystander's probabilistic observation.
    w.agents[2].techniques.list.clear();
    assert_eq!(crafts::knowers(&w, cid, Carpentry), vec![1]);
    assert!(offer(&mut w, 1, 2, Carpentry, true));
    w.meta.tick += 5 * TICKS_PER_MINUTE;
    learn::witnessed(&mut w, 1, Carpentry);
    assert!(w.agents[2].techniques.knows(Carpentry));
    assert!(w
        .customs
        .iter()
        .any(|c| c.kind == CustomKind::Apprenticeship && c.adopted_by.contains(&w.agents[2].id)));
    learn::witnessed(&mut w, 1, Carpentry);
    assert_eq!(w.agents[1].cooperation.fulfilled, 1);
}

#[test]
fn a_busy_listener_can_refuse_without_abandoning_their_own_activity() {
    let mut w = workshop();
    let other = w.agents[1].id;
    w.agents[0].activity = Activity::Talking {
        with: other,
        ticks_left: 1,
    };
    w.agents[1].activity = Activity::Mourning {
        at: w.agents[1].pos,
        ticks_left: 12,
    };
    act::step(&mut w);
    assert_eq!(w.agents[1].cooperation.refused, 1);
    assert!(matches!(
        w.agents[1].activity,
        Activity::Mourning { ticks_left: 11, .. }
    ));
    assert!(matches!(w.agents[0].activity, Activity::Idle));
    assert!(w.agents[0].relationships.is_empty());
}

#[test]
fn only_an_unleased_portion_is_shared_and_it_changes_a_future_decision() {
    use hf_sim::rng::{purpose, stream};
    use rand::Rng;
    for leased in [true, false] {
        let mut w = workshop();
        let (giver, taker) = (w.agents[0].id, w.agents[1].id);
        w.agents[0].techniques.list.clear();
        w.agents[0].skills = Default::default();
        w.agents[0].needs.hunger = 1.0;
        w.agents[0].needs.social = 0.2;
        w.agents[1].needs.hunger = 0.25;
        // Ensure this test exercises a friendly conversation, not a quarrel.
        while stream(
            w.meta.seed,
            &[
                purpose::AGENT_SOCIAL,
                giver.0 as u64,
                taker.0 as u64,
                w.meta.tick,
            ],
        )
        .gen::<f32>()
            < 0.02
        {
            w.meta.tick += 1;
        }
        let stack = w
            .items
            .iter_mut()
            .find(|it| it.kind == ItemKind::Meal)
            .unwrap();
        stack.place = ItemPlace::Carried(giver);
        let count = stack.count;
        if leased {
            assert!(w.reservations.acquire_all(
                giver,
                &[ResKey::Item(stack.id)],
                w.meta.tick + 100
            ));
        }
        w.agents[0].activity = Activity::Talking {
            with: taker,
            ticks_left: 1,
        };
        act::step(&mut w);
        let held = |id| {
            w.items
                .iter()
                .filter(|it| it.kind == ItemKind::Meal && it.place == ItemPlace::Carried(id))
                .map(|it| it.count)
                .sum::<u32>()
        };
        assert_eq!(held(giver) + held(taker), count);
        assert_eq!(held(taker), u32::from(!leased));

        // Identical request to a reserved teacher. The added goodwill from a
        // real gift is sufficient to move willingness above the threshold.
        let teacher = &mut w.agents[1];
        teacher.needs = Needs::default();
        teacher.dispositions.as_mut().unwrap().warmth = 0.095;
        teacher
            .techniques
            .learn(Carpentry, Learned::Past, 0.8, w.meta.tick);
        assert_eq!(offer(&mut w, 1, 0, Carpentry, false), !leased);
    }
}

#[test]
fn baseline_has_no_appointments() {
    let mut w = workshop();
    w.policy = DecisionPolicy::baseline();
    assert!(!offer(&mut w, 0, 1, Carpentry, true));
    assert!(w.agents.iter().all(|a| a.cooperation.is_empty()));
}

#[test]
fn a_food_request_waits_for_a_real_harvest_then_delivers_one_portion() {
    use hf_sim::cooperation::{gathering, request_food};
    use hf_sim::mind::Known;
    use hf_sim::plants::{Plant, PlantKind};
    use hf_sim::rng::{purpose, stream};
    use rand::Rng;
    let mut w = workshop();
    let (giver, taker) = (w.agents[0].id, w.agents[1].id);
    w.agents[0].needs.hunger = 1.;
    w.agents[1].needs.hunger = 0.25;
    w.agents[0].skills = Default::default();
    w.plants.clear();
    let pos = w.agents[0].pos;
    let mut berry = Plant::new(pos, PlantKind::BerryBush, 1., 1);
    berry.fruit = 0.75;
    w.plants.push(berry);
    w.agents[0].knowledge.note(
        Known::FoodPlant(pos),
        pos,
        w.meta.tick,
        PlantKind::BerryBush as u16,
    );
    assert!(request_food(&mut w, 0, 1));
    assert!(gathering(&w, 0));
    assert!(!gathering(&w, 1));
    assert!(appointment(&w, 0).is_none());
    assert_eq!(w.agents[0].cooperation.fulfilled, 0);
    w.meta.tick += 8 * TICKS_PER_MINUTE;
    w.agents[0].activity = Activity::Foraging {
        plant: pos,
        ticks_left: 1,
    };
    act::step(&mut w);
    assert!(!gathering(&w, 0));
    assert_eq!(appointment(&w, 0).unwrap().0, taker);
    assert!(w.items.iter().any(|s| s.place == ItemPlace::Carried(giver)
        && s.kind == ItemKind::Berries
        && s.count == 1));
    while stream(
        w.meta.seed,
        &[
            purpose::AGENT_SOCIAL,
            giver.0 as u64,
            taker.0 as u64,
            w.meta.tick,
        ],
    )
    .gen::<f32>()
        < 0.02
    {
        w.meta.tick += 1;
    }
    w.agents[0].activity = Activity::Talking {
        with: taker,
        ticks_left: 1,
    };
    act::step(&mut w);
    assert_eq!(w.agents[0].cooperation.fulfilled, 1);
    assert!(w.agents[1].cooperation.promise.is_none());
    assert!(w.items.iter().any(|s| s.place == ItemPlace::Carried(taker)
        && s.kind == ItemKind::Berries
        && s.count == 1));
    assert_eq!(
        w.items
            .iter()
            .filter(|s| s.kind == ItemKind::Berries)
            .map(|s| s.count)
            .sum::<u32>(),
        27
    );
}

/// A pupil who picks the craft up elsewhere, or a hungry person who eats
/// elsewhere, has what was promised. The provider broke nothing: no lapse and
/// no cooling, whether that is noticed before or after the due time.
#[test]
fn a_promise_met_by_another_route_is_released_without_a_lapse() {
    use hf_sim::cooperation::request_food;
    use hf_sim::mind::Known;
    use hf_sim::plants::{Plant, PlantKind};
    for food in [false, true] {
        for wait in [TICKS_PER_MINUTE, TICKS_PER_DAY] {
            let case = format!("food {food}, noticed after {wait} ticks");
            let mut w = workshop();
            if food {
                w.agents[0].needs.hunger = 1.;
                w.agents[0].skills = Default::default();
                w.agents[1].needs.hunger = 0.25;
                let pos = w.agents[0].pos;
                w.plants.clear();
                let mut berry = Plant::new(pos, PlantKind::BerryBush, 1., 1);
                berry.fruit = 0.75;
                w.plants.push(berry);
                w.agents[0].knowledge.note(
                    Known::FoodPlant(pos),
                    pos,
                    w.meta.tick,
                    PlantKind::BerryBush as u16,
                );
                assert!(request_food(&mut w, 0, 1), "{case}");
                w.agents[1].needs.hunger = 0.9;
            } else {
                assert!(offer(&mut w, 0, 1, Carpentry, true), "{case}");
                w.agents[1]
                    .techniques
                    .learn(Carpentry, Learned::Watched, 0.2, w.meta.tick);
            }
            w.meta.tick += wait;
            step(&mut w);
            for i in [0, 1] {
                let c = &w.agents[i].cooperation;
                assert!(c.promise.is_none(), "{case}");
                assert_eq!((c.lapsed, c.fulfilled), (0, 0), "{case}");
                assert!(welcomes(&w, i, &w.agents[1 - i]), "{case}");
                let said = explain(&w, i);
                assert!(
                    said.iter().any(|s| s.contains("no longer needed")),
                    "{case}: {said:?}"
                );
            }
        }
    }
}

// Exercise the real friendly branch of act::step without a random quarrel
// replacing the intended interaction.
fn friendly_meeting(w: &mut World, i: usize, j: usize) {
    use hf_sim::rng::{purpose, stream};
    use rand::Rng;
    let (a, b) = (w.agents[i].id, w.agents[j].id);
    w.meta.tick += 1;
    while stream(
        w.meta.seed,
        &[purpose::AGENT_SOCIAL, a.0 as u64, b.0 as u64, w.meta.tick],
    )
    .gen::<f32>()
        < 0.02
    {
        w.meta.tick += 1;
    }
    w.agents[i].activity = Activity::Talking {
        with: b,
        ticks_left: 1,
    };
    act::step(w);
}

#[test]
fn regret_can_lead_to_an_apology_once_but_the_listener_may_decline_restitution() {
    use hf_sim::aims::AimKind;
    use hf_sim::mind::conscience::{Found, Stance, REGRET_OPINION};
    for grudge in [false, true] {
        let mut w = workshop();
        let (by, to) = (w.agents[0].id, w.agents[1].id);
        let now = w.meta.tick;
        w.agents[0].conscience.quarrelled(to, None, now - 10);
        w.agents[0]
            .conscience
            .judge(to, Stance::Regret, Found::Hurt, REGRET_OPINION, now);
        w.agents[0].needs.hunger = 1.;
        w.agents[1].needs.hunger = 0.36;
        w.agents[1].dispositions.as_mut().unwrap().warmth = 1.;
        w.items
            .iter_mut()
            .find(|it| it.kind == ItemKind::Meal)
            .unwrap()
            .place = ItemPlace::Carried(by);
        if grudge {
            assert!(w.agents[1].aims.take(AimKind::GetEven(by), now, 1));
        }
        friendly_meeting(&mut w, 0, 1);
        let word = if grudge {
            "Declined an apology"
        } else {
            "Accepted an apology"
        };
        assert!(
            explain(&w, 1).iter().any(|s| s.contains(word)),
            "{:?}",
            explain(&w, 1)
        );
        assert_eq!(
            w.items.iter().any(|it| it.place == ItemPlace::Carried(to)),
            !grudge
        );
        w.agents[1].needs.hunger = 1.;
        friendly_meeting(&mut w, 0, 1);
        assert_eq!(
            explain(&w, 1)
                .iter()
                .filter(|s| s.contains("an apology"))
                .count(),
            1
        );
    }
}

#[test]
fn an_apprentice_introduces_a_teacher_only_with_recent_knowledge_and_consent() {
    use hf_sim::mind::Known;
    for mode in ["willing", "declines", "unseen", "stale"] {
        let mut w = workshop();
        let (mentor, student) = (w.agents[0].id, w.agents[2].id);
        let pos = w.agents[2].pos;
        w.agents[2].pos = pos.offset(12, 0, 0);
        assert!(offer(&mut w, 0, 1, Carpentry, true));
        w.meta.tick += 5 * TICKS_PER_MINUTE;
        learn::witnessed(&mut w, 0, Carpentry);
        w.agents[2].pos = pos;
        w.agents[2].knowledge.forget(Known::Agent(mentor));
        match mode {
            "declines" => w.agents[0].needs.hunger = 0.1,
            "unseen" => w.agents[0].pos = pos.offset(14, 0, 0),
            "stale" => w.meta.tick += TICKS_PER_HOUR,
            _ => {}
        }
        friendly_meeting(&mut w, 1, 2);
        assert_eq!(
            w.agents[2].knowledge.get(Known::Agent(mentor)).is_some(),
            mode == "willing"
        );
        assert_eq!(
            w.agents[0].relationships.contains_key(&student),
            mode == "willing"
        );
        assert_eq!(
            explain(&w, 2)
                .iter()
                .any(|s| s.contains("Met ") && s.contains("carpentry")),
            mode == "willing"
        );
        assert!(!w.agents[2].techniques.knows(Carpentry));
    }
}

#[test]
fn supervised_record_loan_returns_the_same_copy_and_respects_leases() {
    for leased in [false, true] {
        let mut w = workshop();
        let giver = w.agents[0].id;
        w.drop_item(ItemKind::Record, 1, w.agents[0].pos);
        let it = w.items.last_mut().unwrap();
        it.story = Some(Box::new(hf_sim::legend::Story {
            teaches: Some(Carpentry),
            ..Default::default()
        }));
        it.place = ItemPlace::Carried(giver);
        let id = it.id;
        w.agents[1]
            .aims
            .take(hf_sim::aims::AimKind::Understand(id), w.meta.tick, 1);
        if leased {
            assert!(w
                .reservations
                .acquire_all(giver, &[ResKey::Item(id)], w.meta.tick + 100));
        }
        friendly_meeting(&mut w, 0, 1);
        let copies: Vec<_> = w.items.iter().filter(|it| it.id == id).collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(copies[0].place, ItemPlace::Carried(giver));
        assert_eq!(
            explain(&w, 1).iter().any(|s| s.contains("returned record")),
            !leased
        );
    }
}

#[test]
fn a_refusal_survives_other_encounters_and_repeated_requests_wait_longer() {
    let mut w = workshop();
    assert!(offer(&mut w, 0, 1, Carpentry, true));
    assert!(!offer(&mut w, 0, 2, Carpentry, true));
    let at = w.agents[0].pos;
    let community = w.agents[0].community;
    let newcomers = w.arrive_party(10, at, community);
    // Fill the teacher's short history with other people asking for lessons.
    for id in newcomers {
        let j = w.agents.iter().position(|a| a.id == id).unwrap();
        let a = &mut w.agents[j];
        a.pos = at.offset(0, 1, 0);
        a.born = -(TICKS_PER_YEAR as i64) * 40;
        a.techniques.list.clear();
        assert!(!offer(&mut w, 0, j, Carpentry, true));
    }
    assert!(w.agents[0].cooperation.refused > 8);
    let saved = serde_json::to_string(&w.agents[0].cooperation).unwrap();
    w.agents[0].cooperation = serde_json::from_str(&saved).unwrap();
    assert!(!welcomes(&w, 0, &w.agents[2]));
    w.meta.tick += 2 * TICKS_PER_HOUR;
    assert!(welcomes(&w, 0, &w.agents[2]));
    assert!(!offer(&mut w, 0, 2, Carpentry, true));
    w.meta.tick += 2 * TICKS_PER_HOUR;
    assert!(!welcomes(&w, 0, &w.agents[2]));
    w.meta.tick += 2 * TICKS_PER_HOUR;
    assert!(welcomes(&w, 0, &w.agents[2]));
}

#[test]
fn an_appointment_respects_visible_work_but_cannot_track_a_hidden_partner() {
    use hf_sim::mind::Known;
    let mut w = workshop();
    assert!(offer(&mut w, 0, 1, Carpentry, true));
    w.meta.tick += 5 * TICKS_PER_MINUTE;
    assert!(appointment(&w, 1).is_some());
    let teacher = w.agents[0].id;
    w.agents[0].activity = Activity::Mourning {
        at: w.agents[0].pos,
        ticks_left: 12,
    };
    assert!(appointment(&w, 1).is_none());
    w.agents[0].pos = w.agents[1].pos.offset(20, 0, 0);
    // The pupil can still see the old location is empty.
    assert!(appointment(&w, 1).is_none());
    let last = w.agents[1].pos.offset(14, 0, 0);
    w.agents[1]
        .knowledge
        .note(Known::Agent(teacher), last, w.meta.tick, 0);
    let (_, at, _) = appointment(&w, 1).unwrap();
    assert!(at.dist(last) <= 1);
    w.agents[0].pos = w.agents[1].pos.offset(-20, 0, 0);
    w.agents[0].activity = Activity::Idle;
    assert_eq!(appointment(&w, 1).unwrap().1, at);
}

#[test]
fn remembered_help_can_tip_a_later_decision_and_is_used_only_once() {
    use hf_sim::mind::techniques::Technique::Masonry;
    for years in [1, 2] {
        let mut w = workshop();
        assert!(offer(&mut w, 0, 1, Carpentry, true));
        w.meta.tick += 5 * TICKS_PER_MINUTE;
        learn::witnessed(&mut w, 0, Carpentry);
        w.meta.tick += years * TICKS_PER_YEAR;
        step(&mut w);
        // Isolate the remembered lesson from opinion and other relationships.
        let teacher = &mut w.agents[1];
        teacher.relationships.clear();
        teacher.dispositions.as_mut().unwrap().warmth = 0.075;
        teacher
            .techniques
            .learn(Masonry, Learned::Past, 0.8, w.meta.tick);
        let grateful = |w: &World, i| {
            explain(w, i)
                .iter()
                .any(|s| s.contains("inclined to help in return"))
        };
        assert_eq!(grateful(&w, 1), years == 1);
        assert_eq!(offer(&mut w, 1, 0, Masonry, false), years == 1);
        if years == 1 {
            w.meta.tick += 5 * TICKS_PER_MINUTE;
            learn::witnessed(&mut w, 1, Masonry);
            assert!(w.agents[0].techniques.knows(Masonry));
            assert!(!grateful(&w, 1));
            assert!(!grateful(&w, 0));
        }
    }
}

#[test]
fn an_unavailable_listener_does_not_remember_or_refuse_an_unheard_request() {
    for policy in [DecisionPolicy::previous(), DecisionPolicy::enhanced()] {
        let mut w = workshop();
        w.policy = policy;
        w.agents[0].activity = Activity::Talking {
            with: w.agents[1].id,
            ticks_left: 1,
        };
        w.agents[1].leaving = true;
        act::step(&mut w);
        assert_eq!(welcomes(&w, 0, &w.agents[1]), policy.version < 3);
        assert!(w.agents[1].cooperation.is_empty());
        assert_eq!(w.agents[0].cooperation.refused, 0);
        w.meta.tick += TICKS_PER_HOUR;
        assert!(welcomes(&w, 0, &w.agents[1]));
    }
}

#[test]
fn a_passing_visitor_stops_in_range_and_still_needs_consent() {
    let mut w = workshop();
    let me = w.agents[0].pos;
    let partner = w.agents[2].id;
    let to = me.offset(6, 0, 0);
    w.agents[0].activity = Activity::Going {
        to,
        then: Box::new(Activity::Talking {
            with: partner,
            ticks_left: 20,
        }),
    };
    w.agents[0].path.push(me.offset(1, 0, 0));
    act::step(&mut w);
    assert!(w.agents[0].path.is_empty());
    assert_eq!(w.agents[0].pos, me);
    assert!(matches!(w.agents[0].activity, Activity::Talking { .. }));
    w.agents[2].activity = Activity::Mourning {
        at: w.agents[2].pos,
        ticks_left: 80,
    };
    act::step(&mut w);
    assert!(!matches!(w.agents[0].activity, Activity::Talking { .. }));
    assert!(matches!(w.agents[2].activity, Activity::Mourning { .. }));
}

#[test]
fn a_listener_cannot_finish_two_conversations_at_once() {
    use hf_sim::events::EventKind;
    for consent in [true, false] {
        // The first caller finds a free listener, the same caller's
        // conversation, a prior commitment to a third person or a mourner.
        let mut w = workshop();
        w.policy.cooperation = consent;
        let [speaker, listener, friend] = [0, 1, 2].map(|n| w.agents[n].id);
        let contact = |w: &mut World| {
            w.agents[0].activity = Activity::Talking {
                with: listener,
                ticks_left: 1,
            };
            let before = w.events.pending.len();
            act::step(w);
            w.events.pending[before..].iter().any(|event| {
                matches!(event.kind,
                EventKind::Talked { a, b, .. } | EventKind::Quarrelled { a, b }
                if (a, b) == (speaker, listener) || (a, b) == (listener, speaker))
            })
        };
        for paired in [false, true] {
            let mut ready = workshop();
            ready.policy.cooperation = consent;
            ready.agents[1].relate(speaker, 0.9, 0.5, ready.meta.tick);
            if paired {
                ready.agents[1].activity = Activity::Talking {
                    with: speaker,
                    ticks_left: 1,
                };
            }
            assert!(contact(&mut ready));
        }
        w.agents[1].activity = Activity::Talking {
            with: friend,
            ticks_left: 37,
        };
        w.agents[2].activity = Activity::Talking {
            with: listener,
            ticks_left: 37,
        };
        assert!(!contact(&mut w));
        assert!(matches!(w.agents[0].activity, Activity::Idle));
        for (i, partner) in [(1, friend), (2, listener)] {
            assert!(matches!(w.agents[i].activity,
                Activity::Talking { with, ticks_left: 36 } if with == partner));
        }
        assert_eq!(w.agents[1].cooperation.refused, u32::from(consent));

        let mut mourning = workshop();
        mourning.policy.cooperation = consent;
        mourning.agents[1].activity = Activity::Mourning {
            at: mourning.agents[1].pos,
            ticks_left: 12,
        };
        assert!(!contact(&mut mourning));
        assert!(matches!(
            mourning.agents[1].activity,
            Activity::Mourning { ticks_left: 11, .. }
        ));
        assert_eq!(mourning.agents[1].cooperation.refused, u32::from(consent));
    }
}

#[test]
fn finishing_a_conversation_occupies_both_people_for_the_step() {
    use hf_sim::events::EventKind;

    for consent in [true, false] {
        for target in [0, 1] {
            for (paired, left) in [(false, 1), (true, 1), (true, 12)] {
                let mut w = workshop();
                w.policy.cooperation = consent;
                let ids = [0, 1, 2].map(|n| w.agents[n].id);
                w.agents[target].relate(ids[2], 0.9, 0.5, w.meta.tick);
                if paired {
                    for (i, j) in [(0, 1), (1, 0)] {
                        w.agents[i].activity = Activity::Talking {
                            with: ids[j],
                            ticks_left: 1,
                        };
                    }
                }
                w.agents[2].activity = Activity::Talking {
                    with: ids[target],
                    ticks_left: left,
                };
                let before = w.events.pending.len();
                act::step(&mut w);
                let pairs: Vec<_> = w.events.pending[before..]
                    .iter()
                    .filter_map(|event| match event.kind {
                        EventKind::Talked { a, b, .. } | EventKind::Quarrelled { a, b } => {
                            Some((a, b))
                        }
                        _ => None,
                    })
                    .collect();
                let expected = if paired {
                    (ids[0], ids[1])
                } else {
                    (ids[2], ids[target])
                };
                assert_eq!(
                    pairs,
                    [expected],
                    "consent={consent} target={target} left={left}"
                );
                assert!(!w
                    .agents
                    .iter()
                    .any(|a| matches!(a.activity, Activity::Talking { .. })));
                assert_eq!(w.agents[target].cooperation.refused, 0);
            }
        }
    }
}
