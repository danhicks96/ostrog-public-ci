//! #285: goats tamed into a herd, kept near home, bred, and killed for meat when food is short.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn a_herd_is_tamed_grows_and_feeds_them_when_food_is_short() {
    let mut w = World::generate(2851, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let home = w.communities[0].home;
    let cid = w.communities[0].id;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let goats: Vec<_> = (0..3)
        .map(|k| w.spawn_agent(Species::Goat, w.grid.surface(home.x + 10 + k, home.y)))
        .collect();
    // The settlement asks for one tamed.
    hf_sim::livestock::plan(&mut w, home, false);
    assert!(w
        .designations
        .iter()
        .any(|d| matches!(d.kind, DesignationKind::Tame(_))));
    for g in &goats {
        hf_sim::livestock::tamed(&mut w, i, *g);
    }
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Tamed { .. })));
    let kept = |w: &World| {
        w.agents
            .iter()
            .filter(|a| a.alive && a.kept == Some(cid))
            .count()
    };
    assert_eq!(kept(&w), 3);
    // Food short: one is to be killed.
    hf_sim::livestock::plan(&mut w, home, true);
    assert!(w
        .designations
        .iter()
        .any(|d| matches!(d.kind, DesignationKind::Hunt(id) if goats.contains(&id))));
    // And the herd grows.
    for d in 1..200u64 {
        w.meta.tick = d * TICKS_PER_DAY + 11 * TICKS_PER_HOUR + 321;
        hf_sim::livestock::step(&mut w);
    }
    assert!(kept(&w) > 3, "kids born to the herd: {}", kept(&w));
}

/// OST-1308: the planner census (`examples/planner_census.rs`) marks a hunt unseen when no member
/// of the community has seen the animal, and seen once one has.
#[path = "../examples/planner_census.rs"]
mod planner_census;

#[test]
fn the_planner_census_flags_an_unseen_deer() {
    use hf_sim::mind::knowledge::{Belief, Known};
    let mut w = World::generate(
        1616,
        GenParams {
            width: 128,
            height: 128,
            ..GenParams::small()
        },
    );
    w.flatten(2, 2, 120, 120, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    let home = w.communities[0].home;
    // The valley's own game is out of the way: only the staged deer remain.
    for a in w.agents.iter_mut().filter(|a| a.species != Species::Person) {
        a.alive = false;
    }
    // Game 50 tiles away, ten head so the planner does not leave it to breed; nobody has seen it.
    let deer: Vec<_> = (0..10)
        .map(|k| w.spawn_agent(Species::Deer, w.grid.surface(home.x + 50, home.y + k)))
        .collect();
    // A hungry community: nothing in the larder.
    w.items.retain(|it| !it.kind.is_food());
    w.meta.tick = 5 * TICKS_PER_DAY;
    hf_sim::systems::settlement::step(&mut w);
    let hunt = w
        .designations
        .iter()
        .find(|d| matches!(d.kind, DesignationKind::Hunt(id) if deer.contains(&id)))
        .expect("a hungry community posts a hunt")
        .clone();
    assert_eq!(planner_census::unseen_hunt(&w, &hunt), Some(true));
    let mut c = planner_census::Census::default();
    c.observe(&w);
    assert_eq!((c.hunts, c.hunts_unseen), (1, 1));
    // Once a member has seen that animal, the same posting reads as seen.
    let DesignationKind::Hunt(id) = hunt.kind else {
        unreachable!()
    };
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let seen_tick = w.meta.tick;
    let pos = w.agents.iter().find(|a| a.id == id).unwrap().pos;
    w.agents[i].knowledge.map.insert(
        Known::Agent(id),
        Belief {
            pos,
            seen_tick,
            tag: 0,
            confidence: 1.0,
        },
    );
    assert_eq!(planner_census::unseen_hunt(&w, &hunt), Some(false));
}

#[test]
fn only_a_dead_or_missing_goat_frees_the_order_for_another() {
    use hf_sim::mind::knowledge::Known;
    use hf_sim::policy::DecisionPolicy;
    use hf_sim::work::planner::plan_for;

    for policy in [DecisionPolicy::default(), DecisionPolicy::enhanced()] {
        let mut w = World::generate(9978, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.founding_site = TilePos::new(30, 30, 2);
        w.meta.tick = 10 * TICKS_PER_HOUR;
        w.plants.clear();
        w.rebuild_caches();
        let who = w.found_party(1)[0];
        w.policy = policy;
        w.meta.autoplan = true;
        let home = w.communities[0].home;
        let worker = w.agents.iter_mut().find(|a| a.id == who).unwrap();
        worker.pos = home;
        worker.from = home;
        let one = w.spawn_agent(Species::Goat, home.offset(2, 0, 0));
        let two = w.spawn_agent(Species::Goat, home.offset(3, 0, 0));
        w.ensure_nav();
        hf_sim::livestock::plan(&mut w, home, false);
        let first = w
            .designations
            .iter()
            .find(|d| d.kind == DesignationKind::Tame(one))
            .unwrap();
        assert!(plan_for(&w, who, first).is_some());
        let id = first.id;

        // Out of sight is not gone. Keep the original order, even with a nearer goat.
        w.agents.iter_mut().find(|a| a.id == one).unwrap().pos = TilePos::new(58, 58, 2);
        let worker = w.agents.iter().find(|a| a.id == who).unwrap();
        assert!(!worker.knowledge.map.contains_key(&Known::Agent(one)));
        w.meta.tick += TICKS_PER_HOUR;
        hf_sim::systems::settlement::step(&mut w);
        assert!(w
            .designations
            .iter()
            .any(|d| d.id == id && d.kind == DesignationKind::Tame(one)));
        assert!(!w
            .designations
            .iter()
            .any(|d| d.kind == DesignationKind::Tame(two)));

        for missing in [false, true] {
            let mut trial = w.clone();
            if missing {
                trial.agents.retain(|a| a.id != one);
            } else {
                trial.agents.iter_mut().find(|a| a.id == one).unwrap().alive = false;
            }
            trial.meta.tick += TICKS_PER_HOUR;
            hf_sim::systems::settlement::step(&mut trial);
            assert!(!trial.designations.iter().any(|d| d.id == id));
            let mut orders = trial
                .designations
                .iter()
                .filter(|d| matches!(d.kind, DesignationKind::Tame(_)));
            let replacement = orders.next().expect("a new goat can now be tamed");
            assert_eq!(replacement.kind, DesignationKind::Tame(two));
            assert!(orders.next().is_none());
            assert!(plan_for(&trial, who, replacement).is_some());
        }
    }
}

/// `n` goats of a community's own herd, kept a few tiles apart, nearest first; returns their ids in herd order.
fn herd_of(
    w: &mut World,
    home: TilePos,
    cid: hf_sim::ids::CommunityId,
    n: i32,
) -> Vec<hf_sim::ids::AgentId> {
    let goats: Vec<_> = (0..n)
        .map(|k| {
            w.spawn_agent(
                Species::Goat,
                w.grid.surface(home.x + 4 + 4 * k, home.y + 6),
            )
        })
        .collect();
    for g in &goats {
        w.agents.iter_mut().find(|a| a.id == *g).unwrap().kept = Some(cid);
    }
    goats
}

/// Wall `at` in granite on every side at its own height and the one above.
fn seal(w: &mut World, at: TilePos) {
    use hf_sim::world::material::Material;
    use hf_sim::world::tile::Tile;
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                for dz in 0..=1 {
                    w.grid
                        .set(at.offset(dx, dy, dz), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
}

fn hunts_of(w: &World, goats: &[hf_sim::ids::AgentId]) -> Vec<hf_sim::ids::AgentId> {
    w.designations
        .iter()
        .filter_map(|d| match d.kind {
            DesignationKind::Hunt(id) if goats.contains(&id) => Some(id),
            _ => None,
        })
        .collect()
}

fn staged(seed: u64) -> (World, TilePos, hf_sim::ids::CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(2);
    w.meta.autoplan = false;
    let home = w.communities[0].home;
    let cid = w.communities[0].id;
    (w, home, cid)
}

/// #1678: the cull is the first goat of the herd the settlement can walk to.
#[test]
fn the_cull_skips_a_goat_sealed_off_and_takes_one_that_can_be_reached() {
    let (mut w, home, cid) = staged(2851);
    let goats = herd_of(&mut w, home, cid, 4);
    let sealed = w.agents.iter().find(|a| a.id == goats[0]).unwrap().pos;
    seal(&mut w, sealed);
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(home, sealed), "the first goat is walled in");
    for g in &goats[1..] {
        let at = w.agents.iter().find(|a| a.id == *g).unwrap().pos;
        assert!(nav.reach(home, at), "the others can be reached");
    }
    // Short of food, over and over, and after each stale order is cleared.
    for _ in 0..4 {
        hf_sim::livestock::plan(&mut w, home, true);
        for _ in 0..30 {
            hf_sim::livestock::plan(&mut w, home, true);
        }
        assert_eq!(
            hunts_of(&w, &goats),
            vec![goats[1]],
            "one order, for the first goat that can be reached"
        );
        w.designations
            .retain(|d| !matches!(d.kind, DesignationKind::Hunt(_)));
    }
}

#[test]
fn no_cull_is_ordered_when_no_goat_can_be_reached() {
    let (mut w, home, cid) = staged(2851);
    let goats = herd_of(&mut w, home, cid, 3);
    for g in &goats {
        let at = w.agents.iter().find(|a| a.id == *g).unwrap().pos;
        seal(&mut w, at);
    }
    w.ensure_nav();
    hf_sim::livestock::plan(&mut w, home, true);
    assert!(hunts_of(&w, &goats).is_empty(), "nobody can get at them");
}

/// The controls: a reachable herd gives its first goat, and with food enough there is no cull.
#[test]
fn a_reachable_herd_gives_its_first_goat_and_no_shortage_gives_none() {
    let (mut w, home, cid) = staged(2851);
    let goats = herd_of(&mut w, home, cid, 4);
    w.ensure_nav();
    hf_sim::livestock::plan(&mut w, home, false);
    assert!(hunts_of(&w, &goats).is_empty(), "no shortage, no cull");
    hf_sim::livestock::plan(&mut w, home, true);
    assert_eq!(hunts_of(&w, &goats), vec![goats[0]]);
}

/// #1678: one settlement's cull is not another's. Whichever is planned first, both hungry
/// communities get an order for a goat of their own herd.
#[test]
fn each_hungry_settlement_orders_a_cull_whichever_is_planned_first() {
    for first_is_home in [true, false] {
        let (mut w, home, cid) = staged(2851);
        let theirs = TilePos::new(54, 54, home.z);
        w.found_community(theirs);
        let other = w
            .communities
            .iter()
            .find(|c| c.home == theirs)
            .map(|c| (c.id, c.home))
            .unwrap();
        let mine = herd_of(&mut w, home, cid, 3);
        let yours = herd_of(&mut w, other.1, other.0, 3);
        w.ensure_nav();
        let order = if first_is_home {
            [home, other.1]
        } else {
            [other.1, home]
        };
        for h in order {
            hf_sim::livestock::plan(&mut w, h, true);
        }
        let all: Vec<_> = mine.iter().chain(yours.iter()).copied().collect();
        let ordered = hunts_of(&w, &all);
        assert_eq!(ordered.len(), 2, "one cull each: {ordered:?}");
        assert!(ordered.iter().any(|g| mine.contains(g)), "{ordered:?}");
        assert!(ordered.iter().any(|g| yours.contains(g)), "{ordered:?}");
    }
}

/// #1750: a goat kept by a settlement that stands is fed for by it; once the settlement has
/// dissolved nobody is left to, and the goat goes wild with a fresh hunger clock, so it can
/// starve as any other when there is nothing to browse.
#[test]
fn a_goat_of_a_dissolved_settlement_goes_wild_and_can_starve() {
    use rand::SeedableRng;
    let setup = |dissolved: bool| {
        let (mut w, home, cid) = staged(2851);
        let goats = herd_of(&mut w, home, cid, 2);
        w.communities[0].dissolved = dissolved;
        // Long after the goat last ate.
        w.meta.tick += 40 * hf_sim::time::TICKS_PER_DAY;
        let i = w.agents.iter().position(|a| a.id == goats[0]).unwrap();
        let mut r = rand::rngs::StdRng::seed_from_u64(1);
        hf_sim::livestock::graze(&mut w, i, cid, &mut r);
        (w, i)
    };
    let starves = |w: &World, i: usize, days: u64| {
        let t = w.meta.tick + days * hf_sim::time::TICKS_PER_DAY;
        hf_sim::ecology::starving(&w.agents[i], t, w.calendar().season).is_some()
    };
    // The control: the settlement stands, the goat stays kept and cannot starve however long.
    let (w, i) = setup(false);
    assert!(
        w.agents[i].kept.is_some(),
        "kept by a settlement that stands"
    );
    assert!(!starves(&w, i, 100));
    // Dissolved: let go, hunger clock fresh (not starving today), starving when it has had
    // nothing for as long as a wild goat can.
    let (w, i) = setup(true);
    assert!(w.agents[i].kept.is_none(), "nobody left to keep it");
    assert_eq!(
        w.agents[i].fed, w.meta.tick,
        "its hunger clock starts afresh"
    );
    assert!(!starves(&w, i, 0), "not starved the day it is let go");
    assert!(
        starves(&w, i, 20),
        "starving when nothing is browsed for weeks"
    );
}

/// #1750: what a goat of a dissolved settlement lives on is the browse about it, as any wild
/// goat does. The same two goats, the same settlement dissolved and its people gone, and twenty
/// days (a wild goat starves after six without eating): with browse in reach they are alive and
/// let go; with none they starve.
#[test]
fn an_abandoned_goat_lives_on_the_browse_in_reach_and_starves_without_any() {
    use hf_sim::plants::{Plant, PlantKind};
    let goats_after = |browse: bool| {
        let (mut w, home, cid) = staged(2851);
        w.plants.clear();
        if browse {
            for y in (14..50).step_by(3) {
                for x in (14..50).step_by(3) {
                    w.plants.push(Plant::new(
                        TilePos::new(x, y, 2),
                        PlantKind::Shrub,
                        1.0,
                        (x * 7 + y) as u32,
                    ));
                }
            }
        }
        let goats = herd_of(&mut w, home, cid, 2);
        w.communities[0].dissolved = true;
        // The people are gone: nobody is left to feed or to hunt them.
        for a in w.agents.iter_mut().filter(|a| a.species == Species::Person) {
            a.alive = false;
        }
        for _ in 0..20 * TICKS_PER_DAY {
            w.step();
        }
        let alive = goats
            .iter()
            .filter(|g| w.agents.iter().any(|a| a.id == **g && a.alive))
            .count();
        let kept = goats
            .iter()
            .filter(|g| w.agents.iter().any(|a| a.id == **g && a.kept.is_some()))
            .count();
        (alive, kept)
    };
    let (alive, kept) = goats_after(true);
    assert_eq!(kept, 0, "nobody keeps them any more");
    assert_eq!(alive, 2, "browse in reach feeds them");
    let (alive, kept) = goats_after(false);
    assert_eq!(kept, 0);
    assert_eq!(alive, 0, "with nothing to browse they starve");
}

/// Every goat the world was generated with is put out of the reckoning, so the ones a test
/// sets down are the only wild goats there are.
fn only_these_goats(w: &mut World) {
    for a in w.agents.iter_mut().filter(|a| a.species == Species::Goat) {
        a.alive = false;
    }
}

fn wild_goat_at(w: &mut World, x: i32, y: i32) -> hf_sim::ids::AgentId {
    let at = w.grid.surface(x, y);
    w.spawn_agent(Species::Goat, at)
}

fn pos_of(w: &World, id: hf_sim::ids::AgentId) -> TilePos {
    w.agents.iter().find(|a| a.id == id).unwrap().pos
}

fn tames_of(w: &World) -> Vec<(hf_sim::ids::AgentId, Option<hf_sim::ids::CommunityId>)> {
    w.designations
        .iter()
        .filter_map(|d| match d.kind {
            DesignationKind::Tame(id) => Some((id, d.community)),
            _ => None,
        })
        .collect()
}

fn goats_sought(w: &World) -> Vec<hf_sim::ids::AgentId> {
    tames_of(w).into_iter().map(|(id, _)| id).collect()
}

/// #1787: a goat walled in is not the one to send for while another can be reached. The nearer
/// goat is sealed; planning over and over keeps exactly one order, for the farther goat.
#[test]
fn a_sealed_nearer_goat_does_not_displace_a_reachable_one_to_tame() {
    let (mut w, home, cid) = staged(2851);
    only_these_goats(&mut w);
    let near = wild_goat_at(&mut w, home.x + 5, home.y);
    let far = wild_goat_at(&mut w, home.x + 12, home.y);
    let at = pos_of(&w, near);
    seal(&mut w, at);
    w.ensure_nav();
    let (near_at, far_at) = (pos_of(&w, near), pos_of(&w, far));
    assert!(near_at.dist(home) < far_at.dist(home));
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(home, near_at), "the nearer goat is walled in");
    assert!(nav.reach(home, far_at), "the farther one can be reached");
    for _ in 0..4 {
        for _ in 0..31 {
            hf_sim::livestock::plan(&mut w, home, false);
        }
        assert_eq!(
            tames_of(&w),
            vec![(far, Some(cid))],
            "one order, for the goat to be reached"
        );
        w.designations
            .retain(|d| !matches!(d.kind, DesignationKind::Tame(_)));
    }
}

#[test]
fn no_taming_is_ordered_when_no_wild_goat_can_be_reached() {
    let (mut w, home, _) = staged(2851);
    only_these_goats(&mut w);
    for dx in [5, 12] {
        let g = wild_goat_at(&mut w, home.x + dx, home.y);
        let at = pos_of(&w, g);
        seal(&mut w, at);
    }
    w.ensure_nav();
    hf_sim::livestock::plan(&mut w, home, false);
    assert!(tames_of(&w).is_empty(), "nobody can get at them");
}

/// The controls: with both goats reachable the nearer is the one, and a lone far goat is taken.
#[test]
fn the_nearest_reachable_goat_and_a_lone_far_one_are_tamed_as_before() {
    let (mut w, home, _) = staged(2851);
    only_these_goats(&mut w);
    let near = wild_goat_at(&mut w, home.x + 5, home.y);
    wild_goat_at(&mut w, home.x + 12, home.y);
    w.ensure_nav();
    hf_sim::livestock::plan(&mut w, home, false);
    assert_eq!(goats_sought(&w), vec![near]);

    let (mut w, home, _) = staged(2851);
    only_these_goats(&mut w);
    let far = wild_goat_at(&mut w, home.x + 12, home.y);
    w.ensure_nav();
    hf_sim::livestock::plan(&mut w, home, false);
    assert_eq!(goats_sought(&w), vec![far]);
}

/// #1787: one settlement's taming order is not another's. With a reachable goat by each home,
/// both post one whichever is planned first.
#[test]
fn each_settlement_orders_a_taming_whichever_is_planned_first() {
    for first_is_home in [true, false] {
        let (mut w, home, cid) = staged(2851);
        only_these_goats(&mut w);
        let theirs = TilePos::new(54, 54, home.z);
        w.found_community(theirs);
        let other = w
            .communities
            .iter()
            .find(|c| c.home == theirs)
            .map(|c| (c.id, c.home))
            .unwrap();
        let mine = wild_goat_at(&mut w, home.x + 5, home.y);
        let yours = wild_goat_at(&mut w, other.1.x - 5, other.1.y);
        w.ensure_nav();
        let order = if first_is_home {
            [home, other.1]
        } else {
            [other.1, home]
        };
        for _ in 0..3 {
            for h in order {
                hf_sim::livestock::plan(&mut w, h, false);
            }
        }
        let mut orders = tames_of(&w);
        orders.sort();
        let mut want = vec![(mine, Some(cid)), (yours, Some(other.0))];
        want.sort();
        assert_eq!(orders, want, "one order each, for the goat by each home");
    }
}

/// #1787: two settlements that both think of the same goat do not both send for it: the second
/// takes the next goat it can reach, and with no other it posts nothing.
#[test]
fn two_settlements_do_not_post_two_orders_for_one_goat() {
    for first_is_home in [true, false] {
        let build = |two_goats: bool| {
            let (mut w, home, _) = staged(2851);
            only_these_goats(&mut w);
            let theirs = TilePos::new(54, 54, home.z);
            w.found_community(theirs);
            let other = w
                .communities
                .iter()
                .find(|c| c.home == theirs)
                .map(|c| (c.id, c.home))
                .unwrap();
            // Midway between the two homes: the nearest goat to each.
            let (mx, my) = ((home.x + other.1.x) / 2, (home.y + other.1.y) / 2);
            let a = wild_goat_at(&mut w, mx, my);
            let b = two_goats.then(|| wild_goat_at(&mut w, mx - 2, my + 2));
            w.ensure_nav();
            (w, home, other, a, b)
        };
        let plan_both = |w: &mut World, home: TilePos, theirs: TilePos| {
            let order = if first_is_home {
                [home, theirs]
            } else {
                [theirs, home]
            };
            for _ in 0..3 {
                for h in order {
                    hf_sim::livestock::plan(w, h, false);
                }
            }
        };
        // One goat, in reach of both: one order, not two.
        let (mut w, home, other, a, _) = build(false);
        for h in [home, other.1] {
            assert!(pos_of(&w, a).dist(h) <= 40, "within reach of both homes");
        }
        plan_both(&mut w, home, other.1);
        assert_eq!(tames_of(&w).len(), 1, "{:?}", tames_of(&w));
        assert_eq!(tames_of(&w)[0].0, a);
        // Two goats: each settlement sends for its own, never both for the same.
        let (mut w, home, other, a, b) = build(true);
        let b = b.unwrap();
        plan_both(&mut w, home, other.1);
        let orders = tames_of(&w);
        assert_eq!(orders.len(), 2, "{orders:?}");
        assert!(orders.iter().any(|o| o.0 == a), "{orders:?}");
        assert!(orders.iter().any(|o| o.0 == b), "{orders:?}");
        assert_ne!(orders[0].1, orders[1].1, "one order for each settlement");
    }
}
