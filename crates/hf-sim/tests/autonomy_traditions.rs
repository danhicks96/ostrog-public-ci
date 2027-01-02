//! Paired histories. All changes enter through real stories and fulfilled lessons.
use hf_sim::{
    cooperation::offer,
    culture::CustomKind::{self, Apprenticeship, HearthNight},
    digest::digest,
    ids::TilePos,
    mind::{
        techniques::{
            Learned,
            Technique::{self, Carpentry, Masonry},
        },
        Activity, Dispositions, MemKind, Needs, Subject,
    },
    policy::DecisionPolicy,
    save::{decode, encode, snapshot::Snapshot},
    structures::StructureKind,
    systems::{culture, learn},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE, TICKS_PER_YEAR},
    traditions::{evidence, influence},
    world::{gen::GenParams, Material},
    World,
};

fn empty_camp() -> World {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::enhanced();
    w.flatten(2, 2, 60, 60, 1);
    let h = TilePos::new(30, 30, 2);
    w.meta.founding_site = h;
    w.rebuild_caches();
    let ids = w.found_party(5);
    w.agents.retain(|a| ids.contains(&a.id));
    w.place_structure(StructureKind::Hearth, h, Material::STONE_BLOCK, true);
    let cid = w.agents[0].community.unwrap();
    let h = culture::hearth_of(&w, cid).unwrap();
    for (i, a) in w.agents.iter_mut().enumerate() {
        a.pos = h.offset(if i < 2 { 1 } else { 9 }, 0, 0);
        a.born = -40 * TICKS_PER_YEAR as i64;
        a.dispositions = Some(Dispositions::default());
        a.traits.list.clear();
        a.needs = Needs::default();
        a.memories = Default::default();
        a.stress = 0.;
        a.mood = 0.;
        a.activity = Activity::Loitering { ticks_left: 300 };
        a.relationships.clear();
        a.stories.clear();
        a.tales.clear();
        a.techniques.list.clear();
        a.beliefs = Default::default();
    }
    w
}

// The two adults hold views from their own real arrivals. The fixture
// supplies the positions, never a telling, hearing, visit or adoption.
fn camp() -> World {
    use hf_sim::events::EventKind;
    use hf_sim::mind::beliefs::{Source, Topic};
    let mut w = empty_camp();
    for a in &mut w.agents[..2] {
        let arrival = w.events.pending.iter().find(|e| {
            matches!(e.kind, EventKind::Arrived {agent,community} if agent==a.id && community==a.community)
        }).expect("this resident's own arrival");
        a.beliefs.hold(
            Topic::Strangers,
            -0.8,
            0.8,
            Source::Event(arrival.id),
            arrival.tick,
        );
    }
    w
}

fn story(w: &mut World, day: u64, hour: u64) {
    w.meta.tick = day * TICKS_PER_DAY + hour * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    culture::step(w);
}
fn active(w: &World, kind: CustomKind) -> bool {
    w.customs.iter().any(|c| c.kind == kind && !c.lapsed)
}

#[test]
fn sitting_together_counts_towards_a_hearth_night_but_warming_does_not() {
    use hf_sim::mind::Stay;
    let mut w = camp();
    w.agents[2].pos = w.agents[0].pos;
    for (i, why) in [Stay::AtHearth, Stay::AtHearth, Stay::Warming]
        .into_iter()
        .enumerate()
    {
        w.agents[i].activity = Activity::Staying {
            ticks_left: 300,
            why,
        };
    }
    story(&mut w, 0, 18);
    assert_eq!(evidence(&w.agents[0], &HearthNight, w.tick()).count(), 1);
    assert_eq!(evidence(&w.agents[1], &HearthNight, w.tick()).count(), 1);
    assert_eq!(evidence(&w.agents[2], &HearthNight, w.tick()).count(), 0);
}

#[test]
fn one_night_is_not_a_tradition_and_passers_by_do_not_inherit_one() {
    let mut w = camp();
    w.agents[2].pos = w.agents[0].pos;
    w.agents[2].activity = Activity::Wandering {
        to: w.agents[3].pos,
    };
    story(&mut w, 0, 18);
    assert!(!active(&w, HearthNight));
    assert_eq!(evidence(&w.agents[0], &HearthNight, w.tick()).count(), 1);
    assert!(influence(&w, &w.agents[1], &HearthNight) > 0.);
    assert_eq!(influence(&w, &w.agents[2], &HearthNight), 0.);
    let mut retry = w.clone();
    story(&mut retry, 0, 19);
    assert!(!active(&retry, HearthNight));
    assert_eq!(
        evidence(&retry.agents[1], &HearthNight, retry.tick()).count(),
        1
    );

    let mut restored = decode(&encode(&Snapshot::capture(&w)).unwrap())
        .unwrap()
        .restore();
    story(&mut w, 1, 18);
    story(&mut restored, 1, 18);
    assert_eq!(digest(&w), digest(&restored));
    let c = w.customs.iter().find(|c| c.kind == HearthNight).unwrap();
    assert_eq!(c.adopted_by, vec![w.agents[0].id, w.agents[1].id]);
    assert!(evidence(&w.agents[0], &HearthNight, w.tick()).any(|r| r.event == c.origin));
    assert!(hf_sim::experience::explain(&w, 0)
        .iter()
        .any(|s| s.contains("Hearth") && s.contains("holder")));
}

#[test]
fn the_same_story_can_repel_one_person_and_draw_another_back() {
    let mut w = camp();
    let id = w.agents[0].id;
    let mut bad = w.clone();
    let a = &mut bad.agents[1];
    a.relate(id, -0.95, 0.7, 0);
    a.remember(0, MemKind::Hardship, Subject::Person(id), -1., 1., None);
    a.memories.consolidate(0, false, false);
    for world in [&mut w, &mut bad] {
        story(world, 0, 18);
    }
    assert!(influence(&w, &w.agents[1], &HearthNight) > 0.);
    assert!(influence(&bad, &bad.agents[1], &HearthNight) < 0.);
    for world in [&mut w, &mut bad] {
        story(world, 1, 18);
    }
    assert!(active(&w, HearthNight));
    assert!(!active(&bad, HearthNight));
}

#[test]
fn old_or_absent_support_cannot_maintain_a_custom() {
    let mut w = camp();
    story(&mut w, 0, 18);
    story(&mut w, 1, 18);
    assert!(active(&w, HearthNight));
    for mode in 0..4 {
        let mut fork = w.clone();
        match mode {
            0 => fork.agents[0].alive = false,
            1 => fork.agents[0].community = None,
            2 => fork.agents[0].leaving = true,
            _ => fork.meta.tick += 11 * TICKS_PER_DAY,
        }
        fork.meta.tick = (fork.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        culture::step(&mut fork);
        assert!(!active(&fork, HearthNight));
        assert_eq!(
            fork.customs
                .iter()
                .filter(|c| c.kind == HearthNight)
                .count(),
            1
        );
    }
}

#[test]
fn historical_worlds_keep_immediate_adoption() {
    let mut w = camp();
    w.policy = DecisionPolicy::v4();
    story(&mut w, 0, 18);
    assert!(active(&w, HearthNight));
    assert_eq!(evidence(&w.agents[0], &HearthNight, w.tick()).count(), 0);
}

fn teach(w: &mut World, pupil: usize, k: Technique) {
    w.agents[0].activity = Activity::Idle;
    w.agents[0]
        .techniques
        .learn(k, Learned::Past, 0.8, w.meta.tick);
    w.agents[pupil].pos = w.agents[0].pos;
    w.agents[pupil].activity = Activity::Idle;
    w.agents[pupil].techniques.list.clear();
    assert!(offer(w, 0, pupil, k, true));
    w.meta.tick += 5 * TICKS_PER_MINUTE;
    learn::witnessed(w, 0, k);
    assert!(w.agents[pupil].techniques.knows(k));
}

#[test]
fn different_crafts_and_repeated_hours_are_not_a_line_of_teaching() {
    let mut w = camp();
    w.meta.tick = 8 * TICKS_PER_HOUR;
    teach(&mut w, 1, Carpentry);
    assert!(!active(&w, Apprenticeship));
    let mut same_day = w.clone();
    teach(&mut same_day, 2, Carpentry);
    assert!(!active(&same_day, Apprenticeship));
    w.meta.tick += TICKS_PER_DAY;
    let mut unrelated = w.clone();
    teach(&mut unrelated, 2, Masonry);
    assert!(!active(&unrelated, Apprenticeship));
    w.agents[3].pos = w.agents[0].pos;
    let teacher = w.agents[0].id;
    w.agents[3].relate(teacher, 0.9, 0.9, w.meta.tick);
    teach(&mut w, 2, Carpentry);
    let c = w.customs.iter().find(|c| c.kind == Apprenticeship).unwrap();
    assert_eq!(c.adopted_by, vec![teacher, w.agents[1].id, w.agents[2].id]);
    assert_eq!(influence(&w, &w.agents[3], &Apprenticeship), 0.);
}

#[test]
fn disabling_learning_or_culture_cannot_restore_automatic_membership() {
    for learning in [true, false] {
        let mut w = camp();
        w.policy.learning = learning;
        w.policy.culture = !learning;
        story(&mut w, 0, 18);
        story(&mut w, 1, 18);
        assert!(!active(&w, HearthNight));
        assert_eq!(evidence(&w.agents[0], &HearthNight, w.tick()).count(), 0);
        teach(&mut w, 1, Carpentry);
        w.meta.tick += TICKS_PER_DAY;
        teach(&mut w, 2, Carpentry);
        assert!(!active(&w, Apprenticeship));
    }
}

#[test]
fn passing_tellers_and_sleepers_cannot_supply_evidence() {
    let mut w = camp();
    w.agents[0].activity = Activity::Wandering {
        to: w.agents[4].pos,
    };
    story(&mut w, 0, 18);
    assert!(w
        .agents
        .iter()
        .all(|a| evidence(a, &HearthNight, w.tick()).next().is_none()));
    w.agents[0].activity = Activity::Loitering { ticks_left: 500 };
    w.agents[1].activity = Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    story(&mut w, 1, 18);
    assert!(w
        .agents
        .iter()
        .all(|a| evidence(a, &HearthNight, w.tick()).next().is_none()));
}

#[test]
fn a_new_listener_needs_their_own_return() {
    let mut w = camp();
    story(&mut w, 0, 18);
    story(&mut w, 1, 18);
    let third = w.agents[2].id;
    let first = w.agents[0].id;
    w.agents[2].pos = w.agents[0].pos;
    w.agents[2].relate(first, 0.95, 0.9, w.meta.tick);
    story(&mut w, 2, 18);
    assert!(!w.customs[0].adopted_by.contains(&third));
    story(&mut w, 3, 18);
    assert!(w.customs[0].adopted_by.contains(&third));
    assert_eq!(w.customs[0].version, 2);
}

#[test]
fn the_live_scorer_uses_the_participants_own_experience() {
    let mut good = camp();
    let mut bad = good.clone();
    bad.agents[1].stress = 1.;
    bad.agents[1].mood = -1.;
    for w in [&mut good, &mut bad] {
        story(w, 0, 18);
    }
    let score = |mut w: World| {
        let me = w.agents[1].id;
        w.agents[1].activity = Activity::Idle;
        w.weather.temperature_c = 20.;
        w.ensure_nav();
        w.trace_why(Some(me));
        hf_sim::systems::decide::step(&mut w);
        let cycle = w.why.as_ref().unwrap().latest().unwrap();
        cycle
            .options
            .iter()
            .find(|o| o.cycle == "hearth")
            .unwrap()
            .score
    };
    // Replace only remembered participation. The present mood, position,
    // hunger, opinions, seed, available jobs and every other person stay fixed.
    let mut different = good.clone();
    different.agents[1].experience = bad.agents[1].experience.clone();
    let mut neutral = good.clone();
    neutral.agents[1].experience = Default::default();
    let scores = [score(different), score(neutral), score(good)];
    println!("hearth scores with painful, absent and pleasant memories {scores:?}");
    assert!(scores[0] < scores[1] && scores[1] < scores[2]);
}

#[test]
fn a_camp_without_an_account_cannot_invent_a_portal() {
    let mut w = empty_camp();
    for a in &w.agents {
        assert!(
            a.past.is_empty()
                && a.beliefs.list.is_empty()
                && a.tales.is_empty()
                && a.stories.is_empty()
        );
    }
    let old = w.events.pending.len();
    for day in 0..2 {
        story(&mut w, day, 18);
    }
    let told: Vec<_> = w.events.pending[old..]
        .iter()
        .filter_map(|e| match &e.kind {
            hf_sim::events::EventKind::HearthTale {
                teller,
                listeners,
                what,
            } => Some((e.id, teller, listeners, what)),
            _ => None,
        })
        .collect();
    let practice: Vec<_> = w
        .agents
        .iter()
        .map(|a| evidence(a, &HearthNight, w.tick()).count())
        .collect();
    assert!(told.is_empty(), "{told:?}");
    assert!(practice.iter().all(|n| *n == 0));
    assert!(!active(&w, HearthNight));
}
