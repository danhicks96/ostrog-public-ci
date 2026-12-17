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

/// A valley of three: the one who lost a leg, the one who knows carpentry, and a bystander.
/// Everyone stands about near the founding site with nothing to do.
fn leg_lost_world(seed: u64) -> (World, usize, usize, usize) {
    let mut w = World::generate(seed, GenParams::small());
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
    for &k in &idx {
        w.agents[k].pos = w.grid.surface(30 + k as i32 % 3, 30);
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
    }
    w.agents[idx[1]]
        .techniques
        .learn(Technique::Carpentry, Learned::Past, 0.6, 0);
    w.agents[idx[0]]
        .body
        .parts
        .insert(Part::LEG_L, PartState::Lost);
    // The party arrives with some logs; these tests count the wood they lay out themselves.
    w.items.retain(|it| {
        !matches!(
            it.kind,
            hf_sim::items::ItemKind::Plank | hf_sim::items::ItemKind::Log
        )
    });
    (w, idx[0], idx[1], idx[2])
}

fn made_limbs(w: &World) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::LimbMade { .. }))
        .count()
}

fn planks(w: &World) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == hf_sim::items::ItemKind::Plank)
        .map(|it| it.count)
        .sum()
}

/// #1453: a carpenter asleep in their bed did not make a limb; the fitting went through as if
/// they stood at the patient's side.
#[test]
fn a_sleeping_carpenter_makes_no_limb() {
    let (mut w, p, carpenter, _) = leg_lost_world(2843);
    let at = w.grid.surface(31, 31);
    w.drop_item(hf_sim::items::ItemKind::Plank, 1, at);
    w.agents[carpenter].activity = hf_sim::mind::Activity::Sleeping {
        bed: None,
        until: w.meta.tick + TICKS_PER_HOUR,
    };
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(&PartState::Lost),
        "nobody asleep fits a limb"
    );
    assert_eq!(made_limbs(&w), 0);
    assert_eq!(planks(&w), 1, "and no wood is used up");
    // Awake, the same carpenter makes it from the same plank.
    w.agents[carpenter].activity = hf_sim::mind::Activity::Idle;
    hf_sim::systems::health::limbs(&mut w);
    assert!(matches!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(PartState::Replaced(_))
    ));
    assert_eq!(made_limbs(&w), 1);
    assert_eq!(planks(&w), 0);
}

/// #1453: the wood for a limb was the first plank or log anywhere in the world: another
/// settlement's stock, a household's chest, a person's own, a leased stack or a storied one.
/// Only loose wood of the community's own will do, and it is that stack that is used.
#[test]
fn a_limb_is_made_only_of_the_communitys_own_loose_wood() {
    use hf_sim::items::{ItemKind, ItemPlace, Keeper};
    use hf_sim::work::ResKey;
    let (mut w, p, carpenter, bystander) = leg_lost_world(2844);
    let cid = w.agents[p].community.expect("founded");
    let other_home = w.grid.surface(58, 30);
    let _neighbour = w.found_community(other_home);
    let plank_at = |w: &World, at: TilePos| {
        w.items
            .iter()
            .find(|it| it.kind == ItemKind::Plank && it.place == ItemPlace::Ground(at))
            .map(|it| it.id)
            .expect("a plank lies there")
    };
    // Five stacks that are not the community's to spend, each on its own tile.
    let mut off_limits = Vec::new();
    for (n, x) in [(0, 31), (1, 32), (2, 33), (3, 34), (4, 58)] {
        let at = w.grid.surface(x, 33);
        w.drop_item(ItemKind::Plank, 1, at);
        off_limits.push((n, at));
    }
    let bystander_id = w.agents[bystander].id;
    let id = |w: &World, n: usize| plank_at(w, off_limits[n].1);
    let (a, b, c, d) = (id(&w, 0), id(&w, 1), id(&w, 2), id(&w, 3));
    w.items.iter_mut().find(|it| it.id == a).unwrap().kept_by = Some(Keeper::Person(bystander_id));
    w.items.iter_mut().find(|it| it.id == b).unwrap().kept_by = Some(Keeper::House(cid, 0));
    assert!(w.reservations.acquire_all(
        bystander_id,
        &[ResKey::Item(c)],
        w.meta.tick + TICKS_PER_HOUR
    ));
    w.items.iter_mut().find(|it| it.id == d).unwrap().story =
        Some(Box::new(hf_sim::legend::Story::default()));
    // The fifth lies beside the other settlement's home: nearer theirs than ours.
    hf_sim::systems::health::limbs(&mut w);
    assert_eq!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(&PartState::Lost),
        "no limb from wood that is not the community's"
    );
    assert_eq!(made_limbs(&w), 0);
    assert_eq!(planks(&w), 5, "none of it is used");
    // A loose plank at home is the one that goes.
    let at = w.grid.surface(30, 31);
    w.drop_item(ItemKind::Plank, 1, at);
    let loose = plank_at(&w, at);
    hf_sim::systems::health::limbs(&mut w);
    assert!(matches!(
        w.agents[p].body.parts.get(&Part::LEG_L),
        Some(PartState::Replaced(_))
    ));
    assert_eq!(made_limbs(&w), 1);
    assert!(
        w.items.iter().all(|it| it.id != loose),
        "the loose plank is the one used"
    );
    assert_eq!(planks(&w), 5, "the five others are untouched");
    let _ = carpenter;
}
