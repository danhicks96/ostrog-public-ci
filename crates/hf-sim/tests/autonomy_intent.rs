//! Exercise the decision -> reservation -> interruption -> fresh decision boundary.
use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::intent::{Outcome, Purpose};
use hf_sim::items::ItemKind;
use hf_sim::mind::{Activity, Known};
use hf_sim::policy::DecisionPolicy;
use hf_sim::systems::{act, decide, settlement};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{DesignationKind as Job, ResKey, Step};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);

fn camp() -> World {
    let mut w = World::generate(71, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = HOME;
    w.meta.autoplan = false;
    w.meta.tick = TICKS_PER_DAY * 20 + 10 * TICKS_PER_HOUR;
    w.plants.clear();
    w.rebuild_caches();
    let id = w.spawn_agent(Species::Person, HOME);
    w.meta.tick += u64::from(id.0) % 40;
    w.ensure_nav();
    let store = HOME.offset(0, 1, 0);
    for pos in [HOME, HOME.offset(2, 0, 0)] {
        let hf_sim::plants::Gives::Crop(k, _) =
            hf_sim::systems::plants::crop_for(&w, pos).lore().gives
        else {
            panic!()
        };
        w.drop_item(k, 2, store);
        let lot = w.items.last().unwrap().id;
        w.agents[0]
            .knowledge
            .note(Known::Item(lot), store, w.meta.tick, k as u16);
    }
    w.trace_why(Some(id));
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.autonomy_metrics.enabled = true;
    let a = &mut w.agents[0];
    a.needs.hunger = 1.;
    a.needs.thirst = 1.;
    a.needs.rest = 1.;
    a.needs.warmth = 1.;
    a.needs.social = 1.;
    a.dispositions = Some(Default::default());
    a.idle_ticks = 0;
    a.born = -(hf_sim::time::TICKS_PER_YEAR as i64 * 30);
    w
}

#[test]
fn interrupted_site_is_reacquired_only_if_still_open() {
    let mut w = camp();
    let who = w.agents[0].id;
    let d = settlement::make(&mut w, Job::Sow, HOME, 9);
    let task = d.id;
    w.designations.push(d);
    decide::step(&mut w);
    // Arrive, collect a single seed and walk it to the plot before interrupting work.
    for _ in 0..100 {
        if matches!(&w.agents[0].activity,Activity::Working{plan} if matches!(plan.current(),Some(Step::Work{..})))
        {
            break;
        }
        act::step(&mut w);
        hf_sim::systems::movement::step(&mut w);
        w.meta.tick += 1;
    }
    assert!(
        matches!(&w.agents[0].activity,Activity::Working{plan} if matches!(plan.current(),Some(Step::Work{..})))
    );
    // Return to the same decision stripe.
    w.meta.tick = w.meta.tick.next_multiple_of(40);
    let first = w.agents[0].intent.active.unwrap();
    w.drop_item(ItemKind::Meal, 2, HOME);
    let food = w.items.last().unwrap().id;
    let a = &mut w.agents[0];
    a.knowledge
        .note(Known::Item(food), HOME, w.meta.tick, ItemKind::Meal as u16);
    a.needs.hunger = 0.04;
    a.activity_ticks = 400;
    decide::step(&mut w);
    let a = &w.agents[0];
    assert_eq!(a.intent.suspended, [first]);
    assert_eq!(a.intent.active.unwrap().target.purpose, Purpose::Eat);
    assert_eq!(w.reservations.holder(ResKey::Designation(task)), None);
    for _ in 0..320 {
        w.meta.tick += 1;
        act::step(&mut w);
        hf_sim::systems::movement::step(&mut w);
    }
    assert!(w.agents[0].needs.hunger > 0.25);
    w.agents[0].idle_ticks = 0;
    // A hungry worker can eat the seed in hand first. Allow a second meal
    // before requiring them to resume. Both trips still use the real chooser.
    if w.agents[0].needs.hunger < 0.5 {
        decide::step(&mut w);
        assert_eq!(
            w.agents[0].intent.active.unwrap().target.purpose,
            Purpose::Eat
        );
        for _ in 0..320 {
            w.meta.tick += 1;
            act::step(&mut w);
            hf_sim::systems::movement::step(&mut w);
        }
        w.agents[0].idle_ticks = 0;
    }
    let mut gone = w.clone();
    gone.designations[0].done = true;
    decide::step(&mut gone);
    assert!(gone.agents[0].intent.suspended.is_empty());
    assert!(gone.agents[0]
        .intent
        .history
        .iter()
        .any(|r| r.outcome == Outcome::Superseded));
    assert_eq!(gone.autonomy_metrics.resumed, 0);
    decide::step(&mut w);
    assert_eq!(w.autonomy_metrics.resumed, 1);
    assert_eq!(w.reservations.holder(ResKey::Designation(task)), Some(who));
    assert_eq!(w.agents[0].intent.active.unwrap().since, first.since);
}

#[test]
fn impossible_plan_loses_to_next_feasible_order_without_leaking_leases() {
    let mut w = camp();
    // Preserve coverage of the old late-failure path on replay.
    w.policy = DecisionPolicy::v3();
    w.policy.exploration = false;
    let mut impossible = settlement::make(&mut w, Job::Cook, HOME, 9);
    impossible.requirements.clear(); // no hearth
    let other = settlement::make(&mut w, Job::Sow, HOME.offset(2, 0, 0), 4);
    let (bad, good) = (impossible.id, other.id);
    w.designations.extend([impossible, other]);
    decide::step(&mut w);
    assert_eq!(w.reservations.holder(ResKey::Designation(bad)), None);
    assert_eq!(
        w.reservations.holder(ResKey::Designation(good)),
        Some(w.agents[0].id)
    );
    assert_eq!(w.autonomy_metrics.failed, 1);
    assert_eq!(w.autonomy_metrics.committed, 1);
    assert_eq!(w.designations[0].failures, 0);
    assert!(w.agents[0]
        .intent
        .history
        .iter()
        .any(|r| r.outcome == Outcome::PlanningFailed));
    let c = w.why.as_ref().unwrap().latest().unwrap();
    assert!(c
        .options
        .iter()
        .any(|o| o.rejected == Some("plan or reservation unavailable")));
    assert_eq!(c.options.iter().filter(|o| o.chosen).count(), 1);
}

#[test]
fn reject_unsupported_and_nonfinite_coefficients() {
    let mut p = DecisionPolicy::enhanced();
    assert!(p.validate().is_ok());
    p.version = 99;
    assert!(p.validate().is_err());
    p.version = 1;
    p.repair = f32::NAN;
    assert!(p.validate().is_err());
    p.repair = 0.25;
    p.distance_scale = 0.0;
    assert!(p.validate().is_err());
}

#[test]
fn a_missing_hearth_does_not_generate_a_failed_attempt() {
    let mut w = camp();
    let impossible = settlement::make(&mut w, Job::Cook, HOME, 9);
    let other = settlement::make(&mut w, Job::Sow, HOME.offset(2, 0, 0), 4);
    let good = other.id;
    w.designations.extend([impossible, other]);
    decide::step(&mut w);
    assert_eq!(
        w.reservations.holder(ResKey::Designation(good)),
        Some(w.agents[0].id)
    );
    assert_eq!(w.autonomy_metrics.failed, 0);
}

/// OST-272 plumbing (#440): the interrupt reasons have Why? words, the greeting is the one
/// opportunity wired today, and a goal holds against a barely better one but not a clearly
/// better one.
#[test]
fn interrupt_reasons_have_words_and_a_goal_holds_against_a_near_tie() {
    use hf_sim::systems::decide::{keeps_goal, opportunity, Interrupt, INTERRUPT_HYSTERESIS};
    for i in [
        Interrupt::Fire,
        Interrupt::Fight,
        Interrupt::Threat,
        Interrupt::Arrival,
        Interrupt::Better,
    ] {
        assert!(!i.word().is_empty());
    }
    assert_eq!(opportunity(true, false, false), Some(Interrupt::Arrival));
    assert_eq!(opportunity(false, false, false), None);
    assert_eq!(opportunity(false, false, true), Some(Interrupt::Fight));
    assert_eq!(opportunity(true, true, false), Some(Interrupt::Fire));
    assert_eq!(
        Interrupt::Arrival.word(),
        "someone dear home from the road",
        "the greeting's words are unchanged"
    );
    assert!(keeps_goal(1.0, 1.4), "a near tie holds");
    assert!(!keeps_goal(1.0, INTERRUPT_HYSTERESIS), "1.5x moves them");
    assert!(!keeps_goal(0.0, 0.1), "a worthless goal never holds");
}
