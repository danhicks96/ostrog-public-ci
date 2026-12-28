//! Phase 16 gates: stacked bad thoughts break a mind; grief lowers mood for a week;
//! witnesses remember a break.

use hf_sim::body::{
    Ailment, Illness, IllnessKind, Part, PartState, Tissue, Treatment, Wound, WoundKind,
};
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::mind::ThoughtKind;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    for i in 0..100 {
        w.plants.push(Plant::new(
            TilePos::new(4 + (i * 7) % 56, 4 + (i * 11) % 56, 2),
            PlantKind::BerryBush,
            1.0,
            i as u32,
        ));
    }
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w
}

fn stack_bad(w: &mut World, i: usize) {
    let t = w.meta.tick;
    for k in [
        ThoughtKind::Quarrel,
        ThoughtKind::Quarrel,
        ThoughtKind::LostSomeone,
        ThoughtKind::SleptRough,
        ThoughtKind::Hungry,
        ThoughtKind::SawDeath,
    ] {
        w.agents[i].thoughts.add(k, t, None);
    }
}

#[test]
fn tantrum_from_stacked_thoughts() {
    let mut w = meadow(1601);
    let ids = w.found_party(6);
    w.build_house(
        24,
        24,
        9,
        7,
        1,
        hf_sim::world::Material::WOOD,
        hf_sim::world::Material::WOOD,
    );
    w.meta.autoplan = false;
    w.rebuild_caches();
    w.ensure_nav();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    stack_bad(&mut w, i);
    let mood_before = {
        w.run(40);
        w.agents[i].mood
    };
    assert!(
        mood_before < -0.2,
        "stacked thoughts drag the mood down: {mood_before}"
    );
    let mut broke = None;
    for _ in 0..TICKS_PER_DAY * 4 {
        w.step();
        if let Some(e) = w
            .last_events
            .iter()
            .find(|e| matches!(&e.kind, EventKind::Broke { agent, .. } if *agent == ids[0]))
        {
            if let EventKind::Broke { kind, .. } = &e.kind {
                broke = Some(kind.clone());
            }
            break;
        }
        // Keep the strain on: the same bad week, every day.
        if w.tick().is_multiple_of(TICKS_PER_DAY) {
            stack_bad(&mut w, i);
        }
    }
    assert!(broke.is_some(), "the strain broke them within four days");
    assert!(w.agents[i].stress < 0.3, "the break released the stress");
}

#[test]
fn grief_changes_a_week() {
    let mut w = meadow(1602);
    let ids = w.found_party(6);
    w.meta.autoplan = false;
    w.ensure_nav();
    let (a, b) = (ids[0], ids[1]);
    let ia = w.agents.iter().position(|x| x.id == a).unwrap();
    let ib = w.agents.iter().position(|x| x.id == b).unwrap();
    w.agents[ia].partner = Some(b);
    w.agents[ib].partner = Some(a);
    // A week of ordinary life, sampled hourly, then the loss, then another week.
    // This meadow's water is at the edge of the map, and with personal mornings the partner can
    // walk off it looking for a drink before the week is out, leaving no one to lose. Keep the
    // party watered, in both weeks alike, so the one difference between them is the loss.
    // A third fight judged by someone who dislikes the fighter is exile (justice.rs), which would
    // also leave no one to lose, or no one to grieve. Quarrels, fights and verdicts run as ever;
    // past offences are not counted up, in both weeks alike. All of a day's cases are heard in
    // one evening, so three fights in a day would be counted up there: only the first case waiting
    // against each person is kept.
    let keep = |w: &mut World| {
        for a in &mut w.agents {
            a.needs.thirst = a.needs.thirst.max(0.9);
        }
        for c in &mut w.communities {
            c.record.clear();
            let mut waiting = Vec::new();
            c.accused.retain(|acc| {
                let first = !waiting.contains(&acc.of);
                waiting.push(acc.of);
                first
            });
        }
    };
    let sample = |w: &mut World| -> f32 {
        let mut sum = 0.0;
        for _ in 0..24 * 7 {
            w.run(TICKS_PER_HOUR);
            keep(w);
            sum += w.agents[ia].mood;
        }
        sum / (24.0 * 7.0)
    };
    let before = sample(&mut w);
    assert!(
        w.agents[ib].alive && w.agents[ia].partner == Some(b),
        "the partner is still here to be lost"
    );
    hf_sim::systems::life::die(&mut w, b, "a test".into());
    w.run(10);
    assert!(
        w.agents[ia].thoughts.has(ThoughtKind::LostSomeone),
        "grief is a thought"
    );
    let mut grief_days = 0;
    let mut sum = 0.0;
    for _ in 0..7 {
        for _ in 0..24 {
            w.run(TICKS_PER_HOUR);
            keep(&mut w);
            sum += w.agents[ia].mood;
        }
        if w.agents[ia].thoughts.has(ThoughtKind::LostSomeone) {
            grief_days += 1;
        }
    }
    let after = sum / (24.0 * 7.0);
    assert!(
        grief_days >= 6,
        "the grief thought lasts the week: {grief_days} of 7"
    );
    assert!(
        after < before - 0.1,
        "the week after was darker: {before:.2} -> {after:.2}"
    );
    assert!(
        w.agents[ia]
            .memories
            .long
            .iter()
            .any(|m| m.kind == hf_sim::mind::MemKind::Hardship
                && m.subject == hf_sim::mind::Subject::Person(b)),
        "the loss became a long memory about the person"
    );
}

#[test]
fn break_is_remembered_by_witnesses() {
    let mut w = meadow(1603);
    let ids = w.found_party(5);
    w.build_house(
        24,
        24,
        9,
        7,
        1,
        hf_sim::world::Material::WOOD,
        hf_sim::world::Material::WOOD,
    );
    w.meta.autoplan = false;
    w.rebuild_caches();
    w.ensure_nav();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    // Everyone gathered in one spot, awake.
    for (k, id) in ids.iter().enumerate() {
        let j = w.agents.iter().position(|a| a.id == *id).unwrap();
        w.agents[j].pos = TilePos::new(34 + (k as i32 % 3), 34 + (k as i32 / 3), 2);
        w.agents[j].from = w.agents[j].pos;
        w.agents[j].needs.hunger = 0.9;
        w.agents[j].needs.rest = 0.9;
        // Standing about together for the next two hours.
        w.agents[j].activity = hf_sim::mind::Activity::Loitering {
            ticks_left: TICKS_PER_HOUR as u32 * 2,
        };
        w.agents[j].activity_ticks = 0;
        w.agents[j].path.clear();
    }
    w.agents[i].stress = 0.95;
    w.agents[i].mood = -0.8;
    let mut broke = false;
    for _ in 0..TICKS_PER_HOUR * 3 {
        w.step();
        if w.last_events
            .iter()
            .any(|e| matches!(&e.kind, EventKind::Broke { agent, .. } if *agent == ids[0]))
        {
            broke = true;
            break;
        }
    }
    assert!(broke, "the break happened in the first hours");
    w.run(20);
    let witnesses = ids[1..]
        .iter()
        .filter(|id| {
            let a = w.agents.iter().find(|a| a.id == **id).unwrap();
            a.thoughts.has(ThoughtKind::SawBreak)
                && a.memories
                    .short
                    .iter()
                    .any(|r| r.subject == hf_sim::mind::Subject::Person(ids[0]) && r.valence < 0.0)
        })
        .count();
    assert!(
        witnesses >= 2,
        "people nearby saw it and remember who: {witnesses}"
    );
}

fn wounded(part: Part, kind: WoundKind, tissue: Tissue, severity: f32) -> Wound {
    Wound {
        part,
        kind,
        severity,
        bleeding: 0.0,
        infected: false,
        since: 0,
        by: None,
        tissue,
        treated: None,
        in_anger: false,
    }
}

/// OST-477 (#197): pain weighs by its band, so a bad injury drags a person down and a graze
/// does not. Pain below 0.15 is not felt, from 0.15 it is `Hurt`, from 0.4 `InPain`, from 0.7
/// `Agony`, read from the body's one agreed pain after treatment and tending.
#[test]
fn agony_weighs_more_than_a_graze() {
    let mut w = meadow(477);
    let ids = w.found_party(4);
    w.meta.tick = TICKS_PER_HOUR * 8 + 900;
    let now = w.meta.tick;
    let at: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for (k, wound) in [
        wounded(Part::LEG_L, WoundKind::Break, Tissue::Bone, 0.8),
        wounded(Part::ARM_L, WoundKind::Cut, Tissue::Muscle, 0.3),
        wounded(Part::ARM_L, WoundKind::Cut, Tissue::Muscle, 0.3),
        wounded(Part::ARM_L, WoundKind::Cut, Tissue::Muscle, 0.55),
    ]
    .into_iter()
    .enumerate()
    {
        let a = &mut w.agents[at[k]];
        a.thoughts.list.clear();
        a.body.wounds = vec![wound];
        a.body.illness = None;
    }
    // The third has been dressed and tended: 0.3 x 0.6 x 0.7 is 0.13, under the 0.15 floor.
    let i = at[2];
    w.agents[i].body.wounds[0].treated = Some(Treatment::Dressed);
    w.agents[i].tended_until = now + TICKS_PER_DAY;

    hf_sim::systems::strain::step(&mut w);

    let carries = |k: usize, t: ThoughtKind| w.agents[at[k]].thoughts.has(t);
    assert!(carries(0, ThoughtKind::Agony), "a 0.8 bone break is agony");
    assert!(!carries(0, ThoughtKind::Hurt) && !carries(0, ThoughtKind::InPain));
    assert!(carries(1, ThoughtKind::Hurt), "a 0.3 muscle cut hurts");
    assert!(!carries(1, ThoughtKind::Agony) && !carries(1, ThoughtKind::InPain));
    for t in [ThoughtKind::Hurt, ThoughtKind::InPain, ThoughtKind::Agony] {
        assert!(
            !carries(2, t),
            "a dressed, tended 0.3 cut is not felt: {t:?}"
        );
    }
    assert!(
        carries(3, ThoughtKind::InPain),
        "a 0.55 muscle cut is in the middle band"
    );
    assert!(!carries(3, ThoughtKind::Hurt) && !carries(3, ThoughtKind::Agony));

    let (agony, _) = ThoughtKind::Agony.shape();
    let (in_pain, _) = ThoughtKind::InPain.shape();
    let (hurt, _) = ThoughtKind::Hurt.shape();
    assert!(agony < -0.7, "agony weighs {agony}");
    assert!(
        agony < in_pain && in_pain < hurt,
        "the bands weigh more as they go up"
    );
}

/// OST-477 (#197), the maintainer's call on the pain bands: someone who should be in a bed
/// being looked after (a wound gone bad, illness from 0.4) does not walk out of the valley when
/// a break lands on that kind. They withdraw instead. The same person, the same hour and the same
/// roll are taken twice, once well and once with a rotting wound, so only the wound differs.
#[test]
fn someone_who_needs_care_withdraws_instead_of_walking_out() {
    let mut w = meadow(477);
    let ids = w.found_party(2);
    let me = ids[0];
    let i = w.agents.iter().position(|a| a.id == me).unwrap();
    // Nobody holds them, and they have been here more than a day: a walk-out is on their bag.
    w.agents[i].came = 0;
    w.agents[i].last_break = 0;
    w.agents[i].relationships.clear();
    let first = TICKS_PER_DAY * 3 + 900;
    let kind_of = |w: &World| -> Option<String> {
        w.events.pending.iter().find_map(|e| match &e.kind {
            EventKind::Broke { agent, kind, .. } if *agent == me => Some(kind.clone()),
            _ => None,
        })
    };
    let (mut walked, mut withdrew, mut broke) = (0, 0, 0);
    for k in 0..400u64 {
        let tick = first + k * TICKS_PER_HOUR;
        let mut well = w.clone();
        well.meta.tick = tick;
        well.agents[i].stress = 1.0;
        let mut ill = well.clone();
        ill.agents[i].body.wounds = vec![wounded(Part::ARM_L, WoundKind::Cut, Tissue::Muscle, 0.5)];
        ill.agents[i].body.wounds[0].infected = true;
        assert!(ill.agents[i].body.needs_care());
        hf_sim::systems::strain::step(&mut well);
        hf_sim::systems::strain::step(&mut ill);
        let (a, b) = (kind_of(&well), kind_of(&ill));
        let (Some(a), Some(b)) = (a, b) else { continue };
        broke += 1;
        assert_ne!(b, "walking out", "tick {tick}: the sick one left");
        if a == "walking out" {
            walked += 1;
            assert_eq!(
                b, "withdrawal",
                "tick {tick}: the sick one did something else"
            );
            assert!(!ill.agents[i].leaving, "tick {tick}: the sick one set out");
            if b == "withdrawal" {
                withdrew += 1;
            }
        }
    }
    assert!(broke > 100, "the setup breaks them on most hours: {broke}");
    assert!(
        walked > 0 && withdrew == walked,
        "the well one walks out on some rolls ({walked}), the sick one withdraws on those ({withdrew})"
    );
}

/// OST-477 (#197), Hairline's checks: one pass holds one band, so a hurt that eases or worsens
/// is not carried twice.
#[test]
fn one_pain_band_is_held_at_a_time() {
    let mut w = meadow(478);
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].thoughts.list.clear();
    let mut tick = TICKS_PER_HOUR * 8 + 900;
    let bands = [ThoughtKind::Hurt, ThoughtKind::InPain, ThoughtKind::Agony];
    // Agony, then easing to the middle band, then to the lowest, then back up.
    for (severity, held) in [
        (0.8, ThoughtKind::Agony),
        (0.45, ThoughtKind::InPain),
        (0.25, ThoughtKind::Hurt),
        (0.45, ThoughtKind::InPain),
        (0.8, ThoughtKind::Agony),
    ] {
        w.meta.tick = tick;
        w.agents[i].body.wounds = vec![wounded(
            Part::ARM_L,
            WoundKind::Cut,
            Tissue::Muscle,
            severity,
        )];
        hf_sim::systems::strain::step(&mut w);
        let kept: Vec<ThoughtKind> = bands
            .into_iter()
            .filter(|b| w.agents[i].thoughts.has(*b))
            .collect();
        assert_eq!(kept, vec![held], "a {severity} cut holds one band, not two");
        tick += TICKS_PER_HOUR;
    }
}

/// OST-477 (#197), Hairline's checks: an illness is `Sick` and is not counted a second time as
/// pain, so a fever alone holds no pain band.
#[test]
fn an_illness_is_sick_and_not_also_in_pain() {
    let mut w = meadow(479);
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].thoughts.list.clear();
    w.agents[i].body.wounds.clear();
    w.agents[i].body.illness = Some(Illness {
        severity: 0.8,
        since: 0,
        kind: IllnessKind::Fever,
        treated: None,
    });
    // The body's agreed pain does include the illness (what choices read, OST-476) ...
    assert!(w.agents[i].body.pain(0, 0) >= 0.4);
    w.meta.tick = TICKS_PER_HOUR * 8 + 900;
    hf_sim::systems::strain::step(&mut w);
    // ... but the mood weighs it once, as feverish.
    assert!(w.agents[i].thoughts.has(ThoughtKind::Sick));
    for t in [ThoughtKind::Hurt, ThoughtKind::InPain, ThoughtKind::Agony] {
        assert!(!w.agents[i].thoughts.has(t), "a fever is not also {t:?}");
    }
}

/// OST-477 (#197), Hairline's checks: scars, a lost part and a bad back add to the body's pain
/// for good, and must not hold a pain thought over someone for good.
#[test]
fn old_harm_is_no_standing_pain_thought() {
    let mut w = meadow(480);
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].thoughts.list.clear();
    w.agents[i].body.wounds.clear();
    w.agents[i].body.illness = None;
    w.agents[i].body.ailments.push(Ailment::BadBack);
    for part in [Part::ARM_L, Part::ARM_R, Part::LEG_L, Part::LEG_R] {
        w.agents[i].body.parts.insert(part, PartState::Scarred);
    }
    assert!(
        w.agents[i].body.pain(0, 0) >= 0.15,
        "old harm alone reaches the lowest band: {}",
        w.agents[i].body.pain(0, 0)
    );
    let mut tick = TICKS_PER_HOUR * 8 + 900;
    for _ in 0..48 {
        w.meta.tick = tick;
        hf_sim::systems::strain::step(&mut w);
        tick += TICKS_PER_HOUR;
    }
    for t in [ThoughtKind::Hurt, ThoughtKind::InPain, ThoughtKind::Agony] {
        assert!(
            !w.agents[i].thoughts.has(t),
            "old harm holds {t:?} for good"
        );
    }
}

/// OST-477 (#197), Hairline's checks: the bands read the same pain that choices read
/// (`Agent::felt_pain`, OST-476), tending taken off alike. What choices read adds an illness and
/// old harm on top; the bands leave those to `Sick` and out of the mood.
#[test]
fn the_bands_read_the_pain_that_choices_read() {
    let mut w = meadow(481);
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.meta.tick = TICKS_PER_HOUR * 8 + 900;
    let now = w.meta.tick;
    w.agents[i].body.illness = None;
    for tended in [false, true] {
        for severity in [0.1, 0.3, 0.5, 0.9] {
            let a = &mut w.agents[i];
            a.body.wounds = vec![wounded(
                Part::LEG_L,
                WoundKind::Cut,
                Tissue::Muscle,
                severity,
            )];
            a.tended_until = if tended { now + TICKS_PER_DAY } else { 0 };
            let (chosen, shown) = (a.felt_pain(), a.body.wound_pain(now, a.tended_until));
            assert!(
                (chosen - shown).abs() < 1e-6,
                "severity {severity}, tended {tended}: choices read {chosen}, the bands {shown}"
            );
        }
    }
    let a = &mut w.agents[i];
    a.tended_until = 0;
    a.body.wounds.clear();
    a.body.illness = Some(Illness {
        severity: 0.8,
        since: 0,
        kind: IllnessKind::Fever,
        treated: None,
    });
    assert!(a.felt_pain() > a.body.wound_pain(now, 0) + 0.3);
}
