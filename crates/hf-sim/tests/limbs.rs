//! #284: a limb gone bad is taken to save its owner, and a made one fitted in its place.

use hf_sim::body::{Illness, IllnessKind, Part, PartState, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::mind::techniques::Learned;
use hf_sim::mind::{Activity, Technique};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A limb wound gone bad with the rot deep in `p` (#284); `by` is who struck it in a fight.
fn rot_limb(w: &mut World, p: usize, part: Part, by: Option<hf_sim::ids::AgentId>) {
    hf_sim::systems::health::wound(w, p, part, WoundKind::Cut, 0.6, 0.0, "a test", by);
    let wd = w.agents[p].body.wounds.last_mut().unwrap();
    wd.infected = true;
    wd.in_anger = by.is_some();
    w.agents[p].body.illness = Some(Illness {
        severity: 0.7,
        since: 0,
        kind: IllnessKind::WoundRot,
        treated: None,
    });
}

/// Step the healer's walk and cut (deciding only while they are not yet at the work, so a
/// staged patient or bystander holds still), returning the tick and tile of `LimbTaken`.
fn run_until_taken(w: &mut World, healer: usize, max_ticks: u64) -> Option<(u64, TilePos)> {
    for _ in 0..max_ticks {
        w.meta.tick += 1;
        if !matches!(w.agents[healer].activity, Activity::Working { .. }) {
            hf_sim::systems::decide::step(w);
        }
        hf_sim::systems::act::step(w);
        hf_sim::systems::movement::step(w);
        hf_sim::systems::flush::step(w);
        hf_sim::justice::observe(w);
        if let Some(e) = w
            .last_events
            .iter()
            .find(|e| matches!(e.kind, EventKind::LimbTaken { .. }))
        {
            return e.at.map(|at| (e.tick, at));
        }
    }
    None
}

fn open_take_limb(w: &World, patient: hf_sim::ids::AgentId) -> usize {
    w.designations
        .iter()
        .filter(|d| !d.done && d.kind == DesignationKind::TakeLimb(patient))
        .count()
}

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
    rot_limb(&mut w, p, Part::LEG_L, None);
    let before = w.agents[p].body.work_factor();
    // #407: the morning pass posts the order; the cut comes at the patient's side two hours on.
    w.agents[p].activity = asleep();
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(w.agents[p].body.parts.get(&Part::LEG_L), None);
    assert_eq!(open_take_limb(&w, w.agents[p].id), 1);
    run_until_taken(&mut w, healer, 4 * TICKS_PER_HOUR).expect("the leg is taken at the bedside");
    assert_eq!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(&PartState::Lost)
    );
    assert!(w.agents[p].body.ill() < 0.4, "the rot eased");
    assert!(w
        .last_events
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

/// #200: a lost limb weighs on its owner for days, and a made one is welcomed.
#[test]
fn a_lost_limb_is_mourned_and_a_made_one_is_welcome() {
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
    rot_limb(&mut w, p, Part::LEG_L, None);
    // #407: the morning pass posts the order; the cut comes at the patient's side two hours on.
    w.agents[p].activity = asleep();
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(w.agents[p].body.parts.get(&Part::LEG_L), None);
    assert_eq!(open_take_limb(&w, w.agents[p].id), 1);
    run_until_taken(&mut w, healer, 4 * TICKS_PER_HOUR).expect("the leg is taken at the bedside");
    assert_eq!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(&PartState::Lost)
    );
    assert!(w.agents[p].body.ill() < 0.4, "the rot eased");
    use hf_sim::mind::ThoughtKind;
    assert!(
        w.agents[p].thoughts.has(ThoughtKind::Maimed),
        "a taken leg is mourned (#200)"
    );
    assert!(!w.agents[p].thoughts.has(ThoughtKind::Tended));
    assert!(w
        .last_events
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
    assert!(
        w.agents[p].thoughts.has(ThoughtKind::Tended),
        "a made leg is a gift felt"
    );
}

/// #405, #407: the limb is taken in the morning, when the valley is up, by a healer of the
/// community who walks from wherever they are working to the patient's side; not at half past
/// five, when the healers slept, and not from across the valley in the same tick.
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
    rot_limb(&mut w, p, Part::ARM_R, None);
    let day = hf_sim::time::TICKS_PER_DAY;
    // Half past five: the daily pass, and no limb taken.
    w.meta.tick = day + 5 * TICKS_PER_HOUR + 600;
    hf_sim::systems::health::step(&mut w);
    assert_eq!(w.agents[p].body.parts.get(&Part::ARM_R), None);
    assert_eq!(open_take_limb(&w, w.agents[p].id), 0);
    // Ten in the morning: forty tiles off, the healer sets out on foot.
    w.agents[p].activity = asleep();
    w.meta.tick = day + 10 * TICKS_PER_HOUR + 600;
    hf_sim::systems::health::step(&mut w);
    assert_eq!(w.agents[p].body.parts.get(&Part::ARM_R), None);
    assert_eq!(open_take_limb(&w, w.agents[p].id), 1);
    assert_eq!(w.agents[healer].pos, w.grid.surface(50, 30));
    let (_, at) = run_until_taken(&mut w, healer, 6 * TICKS_PER_HOUR)
        .expect("the healer walks across the valley and takes the arm");
    assert!(w.agents[healer].pos.dist(w.agents[p].pos) <= 1);
    assert_eq!(at, w.agents[p].pos);
    assert_eq!(
        w.agents[p].body.parts.get(&Part::ARM_R),
        Some(&PartState::Lost)
    );
    assert!(w
        .last_events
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
    rot_limb(&mut w, p, Part::ARM_L, None);
    w.agents[p].activity = asleep();
    hf_sim::systems::health::limbs(&mut w);
    run_until_taken(&mut w, healer, 4 * TICKS_PER_HOUR).expect("the arm is taken at the bedside");
    let left = PartKey::new(Side::Left, Region::Hand, Spot::Whole);
    let right = PartKey::new(Side::Right, Region::Hand, Spot::Whole);
    let h = w.agents[p].part_log.history(left, false);
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].change, Change::Lost);
    let ev = h[0].event.expect("linked to an event");
    assert!(w
        .last_events
        .iter()
        .any(|e| e.id == ev && matches!(e.kind, EventKind::LimbTaken { .. })));
    assert!(w.agents[p].part_log.history(right, false).is_empty());
    assert!(w.agents[p].part_log.missing(left));
}

// ---- Fitting a made limb (#1453): who fits it, and from what wood ----

use hf_sim::events::EventKind as Ev;
use hf_sim::ids::ItemId;
use hf_sim::items::{ItemKind, ItemPlace, Keeper};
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
        until: u64::MAX / 2,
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

// ---- Taking a limb at the bedside (#407, OST-526) ----

/// A community of four at 10:30: `patient` (0) asleep in a finished bed at (15, 30, 2) with
/// `part` gone bad, `healer` (1) thirty tiles off at (45, 30, 2) with herb lore, and two others
/// (2 and 3) asleep out of the way at (50, 50, 2) until a test gives them a part.
fn bedside_scene(seed: u64, part: Part) -> (World, usize, usize) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_DAY + 10 * TICKS_PER_HOUR + 600;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    let (p, healer) = (idx[0], idx[1]);
    w.agents[p].pos = w.grid.surface(15, 30);
    w.agents[healer].pos = w.grid.surface(45, 30);
    for &k in &idx {
        w.agents[k].activity = asleep();
    }
    w.agents[healer].activity = Activity::Idle;
    w.agents[healer]
        .techniques
        .learn(Technique::HerbLore, Learned::Past, 0.6, 0);
    for k in idx.iter().copied().filter(|&k| k != healer) {
        w.agents[k].skills.states[hf_sim::mind::Skill::Cooking as usize].level = 0.0;
    }
    let bed_id = w.alloc_structure_id();
    w.structures.push(hf_sim::structures::Structure {
        id: bed_id,
        kind: hf_sim::structures::StructureKind::Bed,
        pos: w.agents[p].pos,
        material: hf_sim::world::Material::WOOD,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: Some(w.agents[p].id),
        quality: 0.5,
    });
    w.agents[p].last_bed = Some(bed_id);
    rot_limb(&mut w, p, part, None);
    (w, p, healer)
}

/// OST-526 (#407): a healer thirty tiles off does not take a limb in the tick the morning pass
/// runs. At 10:30 the leg is still there and a `TakeLimb` order exists; the leg is `Lost` only
/// on a tick when the healer stands within 1 tile of the patient, and `LimbTaken` is at the
/// patient's tile.
#[test]
fn the_healer_walks_to_the_patient_before_the_cut() {
    let (mut w, p, healer) = bedside_scene(4071, Part::LEG_L);
    let patient = w.agents[p].id;
    let start = w.agents[healer].pos;
    assert_eq!(start.dist(w.agents[p].pos), 30);
    let posted = w.meta.tick;
    hf_sim::systems::health::step(&mut w);
    assert_eq!(w.agents[p].body.parts.get(&Part::LEG_L), None);
    assert_eq!(open_take_limb(&w, patient), 1);
    assert_eq!(w.agents[healer].pos, start, "nobody has moved at 10:30");

    let mut taken = None;
    for _ in 0..6 * TICKS_PER_HOUR {
        w.step();
        if w.agents[p].body.parts.get(&Part::LEG_L) == Some(&PartState::Lost) {
            taken = w
                .last_events
                .iter()
                .find(|e| matches!(e.kind, EventKind::LimbTaken { .. }))
                .map(|e| (e.tick, e.at, w.agents[healer].pos, w.agents[p].pos));
            break;
        }
    }
    let (tick, at, healer_at, patient_at) = taken.unwrap_or_else(|| {
        panic!(
            "the healer walks over and takes the leg: patient {:?} at {:?} parts {:?} wounds {:?} ill {:?} tended {}, healer {:?} at {:?}, orders {:?}",
            w.agents[p].activity,
            w.agents[p].pos,
            w.agents[p].body.parts,
            w.agents[p].body.wounds,
            w.agents[p].body.illness,
            w.agents[p].tended_until,
            w.agents[healer].activity,
            w.agents[healer].pos,
            w.designations
                .iter()
                .map(|d| (d.kind, d.done, d.work_left, d.failures))
                .collect::<Vec<_>>()
        )
    });
    assert!(tick > posted);
    assert_ne!(healer_at, start, "the healer walked from across the valley");
    assert!(
        healer_at.dist(patient_at) <= 1,
        "healer {healer_at:?} stands beside the patient {patient_at:?}"
    );
    assert_eq!(at, Some(patient_at));
}

/// #407: a patient who keeps getting up and walking between bed and table is not chased around
/// the valley, nor is the order dropped after an hour of failed pursuit as `Tend` does. The
/// healer waits by the bed; once the patient lies down asleep, the two-hour cut completes.
#[test]
fn take_limb_waits_for_stationary_patient_instead_of_chasing() {
    let (mut w, p, healer) = bedside_scene(4072, Part::LEG_R);
    let patient = w.agents[p].id;
    let bed = w.agents[p].pos;
    let table = bed.offset(6, 0, 0);
    hf_sim::systems::health::step(&mut w);
    assert_eq!(open_take_limb(&w, patient), 1);

    // Three hours of pacing bed <-> table: longer than `Tend`'s one-hour pursuit limit.
    let mut toward_table = true;
    let mut healer_at_bedside = false;
    for _ in 0..3 * TICKS_PER_HOUR {
        w.meta.tick += 1;
        if !matches!(w.agents[healer].activity, Activity::Working { .. }) {
            hf_sim::systems::decide::step(&mut w);
        }
        hf_sim::systems::act::step(&mut w);
        hf_sim::systems::movement::step(&mut w);
        if w.agents[p].path.is_empty() && !w.agents[p].is_moving() {
            let to = if toward_table { table } else { bed };
            toward_table = !toward_table;
            w.agents[p].activity = Activity::Going {
                to,
                then: Box::new(Activity::Idle),
            };
            assert!(w.path_agent_to(p, to));
        }
        assert_eq!(w.agents[p].body.parts.get(&Part::LEG_R), None);
        assert!(!w
            .events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::LimbTaken { .. })));
        healer_at_bedside |= w.agents[healer].pos.dist(bed) <= 2;
        if healer_at_bedside && w.agents[p].pos == table {
            assert!(
                w.agents[healer].pos.dist(bed) <= 2,
                "the healer waits at the bedside rather than chasing to the table: {:?}",
                w.agents[healer].pos
            );
        }
    }
    assert_eq!(
        open_take_limb(&w, patient),
        1,
        "still open after three hours"
    );

    // Back to bed and asleep: the healer steps to their side and finishes the cut.
    w.agents[p].pos = bed;
    w.agents[p].path.clear();
    w.agents[p].activity = asleep();
    let (_, at) = run_until_taken(&mut w, healer, 4 * TICKS_PER_HOUR)
        .expect("the cut completes once the patient lies still");
    assert_eq!(at, bed);
    assert_eq!(
        w.agents[p].body.parts.get(&Part::LEG_R),
        Some(&PartState::Lost)
    );
}

/// #407: the 10:30 pass runs every day. While yesterday's order is still open (a long walk, or
/// a patient not yet still enough to cut), the next morning's pass posts no second `TakeLimb`.
#[test]
fn daily_pass_does_not_duplicate_an_open_take_limb() {
    let (mut w, p, healer) = bedside_scene(4073, Part::LEG_L);
    let patient = w.agents[p].id;
    let healer_id = w.agents[healer].id;
    hf_sim::systems::health::step(&mut w);
    assert_eq!(open_take_limb(&w, patient), 1);
    for _ in 0..40 {
        w.step();
    }
    assert!(matches!(
        w.agents[healer].activity,
        Activity::Working { .. }
    ));
    assert!(!w.reservations.held_by(healer_id).is_empty());

    // The next morning at 10:30, yesterday's order is still open: no duplicate is posted.
    w.meta.tick += TICKS_PER_DAY;
    w.agents[p].activity = asleep();
    w.agents[healer].activity = Activity::Idle;
    hf_sim::systems::health::step(&mut w);
    assert_eq!(open_take_limb(&w, patient), 1);
    assert_eq!(
        w.designations
            .iter()
            .filter(|d| matches!(d.kind, DesignationKind::TakeLimb(id) if id == patient))
            .count(),
        1
    );
    assert_eq!(w.designations[0].owner, Some(healer_id));
}

/// #407: a patient who dies or is carried off mid-walk — or a healer taken out of the work —
/// leaves no open order, no held leases and no `LimbTaken` row.
#[test]
fn patient_death_or_capture_and_healer_down_cancel_take_limb() {
    for case in [
        "patient dies",
        "patient captured",
        "healer down",
        "healer dies",
    ] {
        let (mut w, p, healer) = bedside_scene(4074, Part::ARM_L);
        let patient = w.agents[p].id;
        let healer_id = w.agents[healer].id;
        hf_sim::systems::health::step(&mut w);
        for _ in 0..60 {
            w.step();
        }
        assert!(
            matches!(w.agents[healer].activity, Activity::Working { .. }),
            "{case}"
        );
        assert!(!w.reservations.held_by(healer_id).is_empty(), "{case}");

        match case {
            "patient dies" => hf_sim::systems::life::die(&mut w, patient, "fever".into()),
            "patient captured" => {
                // As `siege::carry_off`: off the map into `overworld.away`, leases let go.
                w.reservations.release_all(patient);
                let mut captive = w.agents.remove(p);
                captive.activity = Activity::Idle;
                captive.path.clear();
                w.overworld.away.push(captive);
            }
            // #198's `Activity::Down` (PR #1506) takes the healer out of `Working` the same way;
            // `work::sweep` revokes the leases of anyone no longer at work within a minute.
            "healer down" => {
                w.agents[healer].activity = Activity::Staying {
                    ticks_left: 600,
                    why: hf_sim::mind::Stay::Dazed,
                };
                hf_sim::systems::life::die(&mut w, patient, "fever".into());
            }
            "healer dies" => hf_sim::systems::life::die(&mut w, healer_id, "bled out".into()),
            _ => unreachable!(),
        }
        for _ in 0..120 {
            w.step();
        }
        if case == "healer down" || case == "healer dies" {
            w.meta.tick =
                (w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + 10 * TICKS_PER_HOUR + 600;
            hf_sim::systems::health::step(&mut w);
        }
        let h = w.agents.iter().position(|a| a.id == healer_id).unwrap();
        assert_eq!(open_take_limb(&w, patient), 0, "{case}");
        assert!(w.reservations.held_by(healer_id).is_empty(), "{case}");
        assert!(
            !matches!(w.agents[h].activity, Activity::Working { .. }),
            "{case}"
        );
        assert!(
            !w.last_events
                .iter()
                .chain(w.events.pending.iter())
                .any(|e| matches!(e.kind, EventKind::LimbTaken { .. })),
            "{case}"
        );
    }
}

/// #407: done at the bedside, the cut is seen by those standing by (who credit the healer for
/// saving the patient), while the maiming feud and accusation stay on the one who struck the
/// wound in the fight, never on the healer.
#[test]
fn bedside_amputation_is_witnessed_at_patient_tile_and_blames_original_striker() {
    use hf_sim::justice::Domain;
    let (mut w, p, healer) = bedside_scene(4075, Part::ARM_R);
    let (striker, bystander) = (2, 3);
    let (patient, healer_id, striker_id) =
        (w.agents[p].id, w.agents[healer].id, w.agents[striker].id);
    assert!(!hf_sim::feuds::kin(&w, patient).contains(&striker_id));
    w.agents[striker].pos = w.grid.surface(40, 30);
    w.agents[striker].activity = Activity::Idle;
    w.agents[bystander].pos = w.grid.surface(17, 30);
    w.agents[bystander].activity = Activity::Staying {
        ticks_left: 8 * TICKS_PER_HOUR as u32,
        why: hf_sim::mind::Stay::KeepingWatch,
    };
    let wd = w.agents[p].body.wounds.last_mut().unwrap();
    wd.by = Some(striker_id);
    wd.in_anger = true;

    let bed = w.agents[p].pos;
    hf_sim::systems::health::step(&mut w);
    let (_, at) = run_until_taken(&mut w, healer, 6 * TICKS_PER_HOUR)
        .expect("the healer takes the arm at the bedside");
    assert_eq!(at, bed);

    // The watcher by the bed saw the healer save them; the attacker twenty-five tiles off did not.
    let social = Domain::Social as usize;
    assert!(w.agents[bystander]
        .repute
        .iter()
        .any(|r| r.0 == healer_id && r.1 == social as u8 && r.2 > 0.0));
    assert!(w.agents[bystander]
        .defers
        .iter()
        .any(|d| d.0 == healer_id && d.1[social] > 0.0));
    assert!(!w.agents[striker].defers.iter().any(|d| d.0 == healer_id));

    // Maiming blame stays on the original striker.
    assert!(w.last_events.iter().any(|e| {
        matches!(&e.kind, EventKind::Maiming { agent, by, .. }
            if *agent == patient && *by == striker_id)
            && e.at == Some(bed)
    }));
    assert!(w
        .feuds
        .iter()
        .any(|f| f.between(patient, striker_id).is_some()));
    assert!(!w
        .feuds
        .iter()
        .any(|f| f.between(patient, healer_id).is_some()
            || f.between(striker_id, healer_id).is_some()));
    let accused = &w.communities[0].accused;
    assert!(accused
        .iter()
        .any(|a| a.by == patient && a.of == striker_id && a.what == hf_sim::justice::MAIMING));
    assert!(!accused.iter().any(|a| a.of == healer_id));
}

// ---- W1234 (#407): the walled-in patient, and how near the healer stood ----

/// Granite two high on all eight tiles around `at`.
fn seal(w: &mut World, at: TilePos) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) == (0, 0) {
                continue;
            }
            for dz in 0..2 {
                w.grid.set(
                    at.offset(dx, dy, dz),
                    hf_sim::world::Tile {
                        material: hf_sim::world::Material::GRANITE,
                        shape: hf_sim::world::Shape::Wall,
                        flags: hf_sim::world::TileFlags(0),
                    },
                );
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
}

/// Dec 19: the only healer was far off and the patient sealed behind two-high stone; the old code
/// took the leg anyway. With no way to the patient the morning pass posts no cut, nobody takes
/// the limb in the hours after, and the wound stays; the same scene unsealed is treated.
#[test]
fn a_patient_walled_in_loses_no_limb_where_no_healer_can_reach() {
    let (mut w, p, healer) = bedside_scene(81219, Part::LEG_L);
    let patient = w.agents[p].id;
    let at = w.agents[p].pos;
    seal(&mut w, at);
    assert!(
        !w.nav.as_ref().unwrap().reach(w.agents[healer].pos, at),
        "ground truth of the staging: no way in"
    );
    hf_sim::systems::health::step(&mut w);
    assert_eq!(open_take_limb(&w, patient), 0, "no cut is posted");
    let mut taken = 0;
    for _ in 0..8 * TICKS_PER_HOUR {
        w.step();
        taken += w
            .last_events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::LimbTaken { .. }))
            .count();
    }
    assert_eq!(taken, 0, "no limb taken through the wall");
    assert_ne!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(&PartState::Lost)
    );
    assert!(!w.agents[p].body.wounds.is_empty(), "the wound stays");

    // Beside it: reachable, the cut is posted.
    let (mut open, p2, _) = bedside_scene(81219, Part::LEG_L);
    hf_sim::systems::health::step(&mut open);
    assert_eq!(open_take_limb(&open, open.agents[p2].id), 1);
}

/// #407 / #410: a cut at the bedside is no far hand; one done from across the valley is.
#[test]
fn a_far_hand_at_a_limb_taken_is_counted() {
    use hf_sim::events::{Event, Severity};
    use hf_sim::view::alive::AliveTally;
    let (mut w, p, healer) = bedside_scene(81219, Part::LEG_L);
    let (patient, by) = (w.agents[p].id, w.agents[healer].id);
    let cut = |tick: u64, at: TilePos| Event {
        id: hf_sim::ids::EventId(900 + tick as u32),
        tick,
        at: Some(at),
        severity: Severity::Major,
        kind: EventKind::LimbTaken {
            agent: patient,
            by,
            part: "left leg".into(),
        },
    };
    let mut t = AliveTally::default();
    // The healer is thirty tiles off: far.
    t.observe_events(&w, &[cut(1, w.agents[p].pos)]);
    let r = t.report();
    assert_eq!(r.get("far_hands_limb_taken"), Some(1.0));
    // Beside the patient: not far.
    w.agents[healer].pos = w.agents[p].pos.offset(1, 0, 0);
    let mut t = AliveTally::default();
    t.observe_events(&w, &[cut(2, w.agents[p].pos)]);
    let r = t.report();
    assert_eq!(r.get("far_hands_limb_taken"), Some(0.0));
    assert_eq!(r.get("far_hands_limb_taken_n"), Some(1.0));
}
