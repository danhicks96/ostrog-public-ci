//! #284: a limb gone bad is taken to save its owner, and a made one fitted in its place.

use hf_sim::body::{Part, PartState, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::mind::techniques::Learned;
use hf_sim::mind::Technique;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn a_rotten_leg_is_taken_and_a_wooden_one_made() {
    let mut w = World::generate(2841, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    let (p, healer, carpenter) = (idx[0], idx[1], idx[2]);
    for &k in &idx {
        w.agents[k].pos = w.grid.surface(30 + k as i32 % 3, 30);
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
    }
    w.agents[healer]
        .techniques
        .learn(Technique::HerbLore, Learned::Past, 0.6, 0);
    w.agents[carpenter]
        .techniques
        .learn(Technique::Carpentry, Learned::Past, 0.6, 0);
    hf_sim::systems::health::wound(
        &mut w,
        p,
        Part::LEG_L,
        WoundKind::Cut,
        0.6,
        0.0,
        "a test",
        None,
    );
    w.agents[p].body.wounds.last_mut().unwrap().infected = true;
    w.agents[p].body.illness = Some(hf_sim::body::Illness {
        severity: 0.7,
        since: 0,
        kind: hf_sim::body::IllnessKind::WoundRot,
        treated: None,
    });
    let before = w.agents[p].body.work_factor();
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(&PartState::Lost)
    );
    assert!(w.agents[p].body.ill() < 0.4, "the rot eased");
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::LimbTaken { .. })));
    // Wood to hand: the carpenter makes a leg.
    let at = w.agents[carpenter].pos;
    w.drop_item(hf_sim::items::ItemKind::Plank, 1, at);
    hf_sim::systems::health::limbs(&mut w);
    assert!(matches!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(PartState::Replaced(_))
    ));
    assert!(w.agents[p].body.summary().contains("wooden leg"));
    let _ = before;
}

/// #405: the limb is taken in the morning, when the valley is up, by a healer of the community
/// who comes from wherever they are working; not at half past five, when the healers slept.
#[test]
fn a_healer_comes_from_across_the_valley_in_the_morning() {
    let mut w = World::generate(2841, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let (p, healer) = (
        w.agents.iter().position(|a| a.id == ids[0]).unwrap(),
        w.agents.iter().position(|a| a.id == ids[1]).unwrap(),
    );
    w.agents[p].pos = w.grid.surface(10, 30);
    w.agents[healer].pos = w.grid.surface(50, 30);
    for k in [p, healer] {
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
    }
    w.agents[healer]
        .techniques
        .learn(Technique::HerbLore, Learned::Past, 0.6, 0);
    hf_sim::systems::health::wound(
        &mut w,
        p,
        Part::ARM_R,
        WoundKind::Cut,
        0.6,
        0.0,
        "a test",
        None,
    );
    w.agents[p].body.wounds.last_mut().unwrap().infected = true;
    w.agents[p].body.illness = Some(hf_sim::body::Illness {
        severity: 0.7,
        since: 0,
        kind: hf_sim::body::IllnessKind::WoundRot,
        treated: None,
    });
    let day = hf_sim::time::TICKS_PER_DAY;
    // Half past five: the daily pass, and no limb taken.
    w.meta.tick = day + 5 * TICKS_PER_HOUR + 600;
    hf_sim::systems::health::step(&mut w);
    assert_eq!(w.agents[p].body.parts.get(&Part::ARM_R), None);
    // Ten in the morning: forty tiles off, the healer comes.
    w.meta.tick = day + 10 * TICKS_PER_HOUR + 600;
    hf_sim::systems::health::step(&mut w);
    assert_eq!(
        w.agents[p].body.parts.get(&Part::ARM_R),
        Some(&PartState::Lost)
    );
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::LimbTaken { by, .. } if by == w.agents[healer].id)));
}

/// Body & Gear slice 0: a taken arm is kept as the hand's story, pointing at the chronicle event,
/// and the other hand has none.
#[test]
fn a_taken_arm_leaves_its_hands_history_linked_to_the_event() {
    use hf_sim::partlog::{Change, PartKey, Region, Side, Spot};
    let mut w = World::generate(2842, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    let (p, healer) = (idx[0], idx[1]);
    for &k in &idx {
        w.agents[k].pos = w.grid.surface(30 + k as i32 % 3, 30);
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
    }
    w.agents[healer]
        .techniques
        .learn(Technique::HerbLore, Learned::Past, 0.6, 0);
    hf_sim::systems::health::wound(
        &mut w,
        p,
        Part::ARM_L,
        WoundKind::Cut,
        0.6,
        0.0,
        "a test",
        None,
    );
    w.agents[p].body.wounds.last_mut().unwrap().infected = true;
    w.agents[p].body.illness = Some(hf_sim::body::Illness {
        severity: 0.7,
        since: 0,
        kind: hf_sim::body::IllnessKind::WoundRot,
        treated: None,
    });
    hf_sim::systems::health::limbs(&mut w);
    let left = PartKey::new(Side::Left, Region::Hand, Spot::Whole);
    let right = PartKey::new(Side::Right, Region::Hand, Spot::Whole);
    let h = w.agents[p].part_log.history(left, false);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].change, Change::Lost);
    let ev = h[0].event.expect("linked to an event");
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| e.id == ev && matches!(e.kind, EventKind::LimbTaken { .. })));
    assert!(w.agents[p].part_log.history(right, false).is_empty());
    assert!(w.agents[p].part_log.missing(left));
}

// ---- Fitting a made limb (#1453): who fits it, and from what wood ----

use hf_sim::events::EventKind as Ev;
use hf_sim::ids::ItemId;
use hf_sim::items::{ItemKind, ItemPlace, Keeper};
use hf_sim::mind::Activity;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::work::ResKey;

/// A founded community of two standing about at home, awake: `patient` has lost `part` (and
/// nothing else is the matter with them), `carpenter` knows carpentry. The
/// community's home is (30, 30, 2); the flattened valley runs to 60 tiles, so (56, 56) is
/// twenty-six tiles from it. The party's provisions (twelve logs beside the site) are spent, so
/// no wood lies about but what a test puts down.
fn lost_limb(seed: u64, part: Part) -> (World, usize, usize) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let at = |w: &World, id| w.agents.iter().position(|a| a.id == id).unwrap();
    let (patient, carpenter) = (at(&w, ids[0]), at(&w, ids[1]));
    for (n, k) in [patient, carpenter].into_iter().enumerate() {
        w.agents[k].pos = w.grid.surface(30 + n as i32, 30);
        w.agents[k].activity = Activity::Idle;
    }
    w.agents[carpenter]
        .techniques
        .learn(Technique::Carpentry, Learned::Past, 0.6, 0);
    w.agents[patient].body.parts.insert(part, PartState::Lost);
    // The party's provisions include twelve logs beside the site: spend them, so the wood in
    // each test is only what the test lays down.
    let provisions: Vec<(ItemId, u32)> = w
        .items
        .iter()
        .filter(|it| matches!(it.kind, ItemKind::Plank | ItemKind::Log))
        .map(|it| (it.id, it.count))
        .collect();
    for (id, count) in provisions {
        w.consume_item(id, count, "test");
    }
    (w, patient, carpenter)
}

fn made(w: &World) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, Ev::LimbMade { .. }))
        .count()
}

/// Every limb event the chronicle holds, a limb taken or a made one fitted.
fn limb_events(w: &World) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, Ev::LimbMade { .. } | Ev::LimbTaken { .. }))
        .count()
}

/// A plain plank lying on the surface at (x, y).
fn plank_on(w: &mut World, x: i32, y: i32) -> ItemId {
    let p = w.grid.surface(x, y);
    plank_at(w, p)
}

fn plank_at(w: &mut World, p: TilePos) -> ItemId {
    w.create_item(ItemKind::Plank, 1, ItemPlace::Ground(p), 0.6, "test")
}

fn present(w: &World, id: ItemId) -> bool {
    w.items.iter().any(|it| it.id == id && it.count > 0)
}

fn asleep() -> Activity {
    Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    }
}

fn waiting(w: &World, patient: usize, part: Part) -> bool {
    w.agents[patient].body.parts.get(&part) == Some(&PartState::Lost)
}

/// The fitting that was always right: an awake carpenter of the community and a plain plank
/// lying at its home. The plank is spent, the limb is made, the carpenter is named.
#[test]
fn an_awake_carpenter_fits_a_leg_from_a_plain_plank_at_home() {
    let (mut w, p, c) = lost_limb(2851, Part::LEG_R);
    let at = w.grid.surface(33, 31);
    let plank = plank_at(&mut w, at);
    hf_sim::systems::health::limbs(&mut w);
    assert!(matches!(
        w.agents[p].body.parts.get(&Part::LEG_R),
        Some(PartState::Replaced(what)) if what == "a wooden leg"
    ));
    assert!(!present(&w, plank), "the plank is spent");
    let by = w.agents[c].id;
    assert_eq!(
        w.events
            .pending
            .iter()
            .filter(|e| matches!(&e.kind, Ev::LimbMade { agent, by: b, what }
                if *agent == w.agents[p].id && *b == by && what == "a wooden leg"))
            .count(),
        1
    );
}

/// A log will do as well as a plank (as the code has always had it), and an arm is a hand.
#[test]
fn a_log_at_home_makes_a_wooden_hand() {
    let (mut w, p, _) = lost_limb(2852, Part::ARM_L);
    let at = w.grid.surface(28, 29);
    let log = w.create_item(ItemKind::Log, 1, ItemPlace::Ground(at), 0.6, "test");
    hf_sim::systems::health::limbs(&mut w);
    assert!(matches!(
        w.agents[p].body.parts.get(&Part::ARM_L),
        Some(PartState::Replaced(what)) if what == "a wooden hand"
    ));
    assert!(!present(&w, log));
    assert_eq!(made(&w), 1);
}

/// #1453, the issue's smallest confirming test: one carpenter asleep, and exactly one plank,
/// lying far from both (at another people's home, say). Nothing is made and the plank stays.
#[test]
fn a_sleeping_carpenter_and_a_far_plank_make_no_limb() {
    let (mut w, p, c) = lost_limb(2853, Part::LEG_L);
    w.agents[c].activity = asleep();
    let far = w.grid.surface(56, 56);
    let plank = plank_at(&mut w, far);
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(made(&w), 0, "no LimbMade");
    assert!(waiting(&w, p, Part::LEG_L), "the patient is still waiting");
    assert!(present(&w, plank), "the plank is untouched");
}

/// #1453: a carpenter who sleeps does not fit the limb, though plain wood lies at home.
#[test]
fn a_sleeping_carpenter_fits_no_limb() {
    let (mut w, p, c) = lost_limb(2854, Part::LEG_L);
    w.agents[c].activity = asleep();
    let at = w.grid.surface(32, 30);
    let plank = plank_at(&mut w, at);
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(made(&w), 0);
    assert!(waiting(&w, p, Part::LEG_L));
    assert!(present(&w, plank));
}

/// #1453: an awake carpenter fits no limb from a plank lying far from the community's home.
#[test]
fn a_plank_far_from_home_is_not_spent_on_a_limb() {
    let (mut w, p, _) = lost_limb(2855, Part::LEG_L);
    let far = w.grid.surface(56, 56);
    let plank = plank_at(&mut w, far);
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(made(&w), 0);
    assert!(waiting(&w, p, Part::LEG_L));
    assert!(present(&w, plank));
}

/// #1453: nor a plank five levels up, which `dist` counts four tiles a level (twenty).
#[test]
fn a_plank_on_another_level_is_not_within_reach_of_home() {
    let (mut w, p, _) = lost_limb(2856, Part::LEG_L);
    let up = TilePos::new(30, 30, 7);
    let plank = plank_at(&mut w, up);
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(made(&w), 0);
    assert!(waiting(&w, p, Part::LEG_L));
    assert!(present(&w, plank));
}

/// #1453: a storied thing is that one thing, never a stack to cut a limb from.
#[test]
fn a_storied_plank_is_not_spent_on_a_limb() {
    let (mut w, p, _) = lost_limb(2857, Part::LEG_L);
    let at = w.grid.surface(31, 31);
    let plank = plank_at(&mut w, at);
    w.items.iter_mut().find(|it| it.id == plank).unwrap().story =
        Some(Box::new(hf_sim::legend::Story {
            maker_name: "Halgar".into(),
            made: 0,
            wear: 1.0,
            ..Default::default()
        }));
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(made(&w), 0);
    assert!(waiting(&w, p, Part::LEG_L));
    assert!(present(&w, plank));
}

/// #1453: a plank someone has leased for a job is not theirs to lose to a limb.
#[test]
fn a_leased_plank_is_not_spent_on_a_limb() {
    let (mut w, p, c) = lost_limb(2858, Part::LEG_L);
    let at = w.grid.surface(31, 31);
    let plank = plank_at(&mut w, at);
    let holder = w.agents[c].id;
    assert!(w
        .reservations
        .acquire_all(holder, &[ResKey::Item(plank)], w.meta.tick + 1000));
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(made(&w), 0);
    assert!(waiting(&w, p, Part::LEG_L));
    assert!(present(&w, plank));
}

/// #1453: nor one stowed in a household's chest or kept by a person (OST-378): that is
/// somebody's, not the community's spare wood.
#[test]
fn a_kept_plank_is_not_spent_on_a_limb() {
    for keeper in [
        |w: &World, c: usize| Keeper::Person(w.agents[c].id),
        |w: &World, _| Keeper::House(w.communities[0].id, 0),
    ] {
        let (mut w, p, c) = lost_limb(2859, Part::LEG_L);
        let at = w.grid.surface(31, 31);
        let plank = plank_at(&mut w, at);
        let k = keeper(&w, c);
        w.items
            .iter_mut()
            .find(|it| it.id == plank)
            .unwrap()
            .kept_by = Some(k);
        hf_sim::systems::health::limbs(&mut w);
        assert_eq!(made(&w), 0, "{k:?}");
        assert!(waiting(&w, p, Part::LEG_L));
        assert!(present(&w, plank));
    }
}

/// A carpenter of another community, though awake and by, does not come: not this fix, but it
/// is what the fix must not loosen.
#[test]
fn a_carpenter_of_another_people_fits_no_limb() {
    let (mut w, p, c) = lost_limb(2860, Part::LEG_L);
    w.agents[c].community = Some(hf_sim::ids::CommunityId(w.communities[0].id.0 + 100));
    let at = w.grid.surface(32, 30);
    let plank = plank_at(&mut w, at);
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(made(&w), 0);
    assert!(waiting(&w, p, Part::LEG_L));
    assert!(present(&w, plank));
}

/// Wood that will not do is passed over, not given up on: a far plank, a storied one, a leased
/// one and a kept one lie ahead of a plain plank at home, and the plain one is spent.
#[test]
fn the_plain_plank_at_home_is_the_one_spent() {
    let (mut w, p, c) = lost_limb(2861, Part::LEG_L);
    let far = plank_on(&mut w, 56, 56);
    let storied = plank_on(&mut w, 29, 31);
    w.items
        .iter_mut()
        .find(|it| it.id == storied)
        .unwrap()
        .story = Some(Box::new(hf_sim::legend::Story {
        maker_name: "Halgar".into(),
        ..Default::default()
    }));
    let leased = plank_on(&mut w, 30, 31);
    let holder = w.agents[c].id;
    assert!(w
        .reservations
        .acquire_all(holder, &[ResKey::Item(leased)], w.meta.tick + 1000));
    let kept = plank_on(&mut w, 31, 31);
    let house = Keeper::House(w.communities[0].id, 0);
    w.items.iter_mut().find(|it| it.id == kept).unwrap().kept_by = Some(house);
    let plain = plank_on(&mut w, 32, 31);
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(made(&w), 1);
    assert!(matches!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(PartState::Replaced(_))
    ));
    assert!(!present(&w, plain), "the plain plank is spent");
    for left in [far, storied, leased, kept] {
        assert!(present(&w, left), "{left:?} stays where it lies");
    }
}

/// A patient who cannot be fitted yet waits, morning after morning, with nothing taken, nothing
/// recorded and nothing announced; when the carpenter wakes, and again when wood is brought, the
/// next morning's pass fits them: once, by the carpenter, from that plank.
#[test]
fn a_patient_who_cannot_be_fitted_waits_and_is_fitted_when_it_can_be() {
    let (mut w, p, c) = lost_limb(2862, Part::ARM_R);
    let day = TICKS_PER_DAY;
    let morning = |n: u64| day * n + 10 * TICKS_PER_HOUR + 600;
    let far = plank_on(&mut w, 56, 56);
    w.agents[c].activity = asleep();

    // Day 1 and 2: the carpenter sleeps, the only plank is far away.
    for n in 1..=2 {
        w.meta.tick = morning(n);
        hf_sim::systems::health::step(&mut w);
        assert!(waiting(&w, p, Part::ARM_R), "day {n}: still waiting");
        assert!(present(&w, far));
        assert_eq!(limb_events(&w), 0, "day {n}: no limb event");
    }
    // Day 3: the carpenter is up; the plank is still far. Day 4: plain wood at home too, but
    // not at the hour of the pass; nothing happens until the pass comes round.
    w.agents[c].activity = Activity::Idle;
    w.meta.tick = morning(3);
    hf_sim::systems::health::step(&mut w);
    assert!(waiting(&w, p, Part::ARM_R), "day 3: no wood at home yet");
    assert_eq!(limb_events(&w), 0);
    let near = plank_on(&mut w, 29, 30);
    w.meta.tick = morning(3) + TICKS_PER_HOUR;
    hf_sim::systems::health::step(&mut w);
    assert!(waiting(&w, p, Part::ARM_R), "not at the hour of the pass");

    // Day 4: fitted, once, from the plank at home and not the far one.
    w.meta.tick = morning(4);
    hf_sim::systems::health::step(&mut w);
    assert!(matches!(
        w.agents[p].body.parts.get(&Part::ARM_R),
        Some(PartState::Replaced(what)) if what == "a wooden hand"
    ));
    assert!(!present(&w, near));
    assert!(present(&w, far));
    assert_eq!(made(&w), 1);
    let by = w.agents[c].id;
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(&e.kind, Ev::LimbMade { by: b, .. } if *b == by)));
    // And the hand has its story: replaced, once.
    use hf_sim::partlog::{Change, PartKey, Region, Side, Spot};
    let hand = PartKey::new(Side::Right, Region::Hand, Spot::Whole);
    let h = w.agents[p].part_log.history(hand, false);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].change, Change::Replaced);
    // Day 5: nothing more to fit; no second plank spent, no second event.
    w.meta.tick = morning(5);
    hf_sim::systems::health::step(&mut w);
    assert_eq!(made(&w), 1);
    assert!(present(&w, far));
}
