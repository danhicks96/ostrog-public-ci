//! W715 (#143): someone carried off is gone after by those who hold them dear, each deciding
//! alone, on foot with real food; at the place the party does what it weighs, and what happens
//! there follows what is true at the camp.

use hf_sim::accounts::{Account, CaptureClue, How, Said};
use hf_sim::expedition::{Caravan, CaravanState, Edge, Purpose};
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::{Activity, Trait};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

struct Scene {
    w: World,
    captive: AgentId,
    partner: AgentId,
    friend: AgentId,
    stranger: AgentId,
    site: u32,
}

/// Ten grown people of one community; the first is carried off to a place the territory knows.
fn scene() -> Scene {
    let mut w = World::generate(7151, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 30 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(10);
    w.meta.autoplan = false;
    w.ensure_nav();
    for a in w.agents.iter_mut() {
        a.partner = None;
        a.mother = None;
        a.father = None;
        a.children.clear();
        a.relationships.clear();
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
    }
    let (captive, partner, friend, stranger) = (ids[0], ids[1], ids[2], ids[3]);
    let at = |w: &mut World, id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let (c, p, f) = (at(&mut w, captive), at(&mut w, partner), at(&mut w, friend));
    w.agents[c].partner = Some(partner);
    w.agents[p].partner = Some(captive);
    for (who, fam, op) in [(p, 1.0, 0.9), (f, 0.6, 0.4)] {
        let r = w.agents[who].relationships.entry(captive).or_default();
        r.familiarity = fam;
        r.opinion = op;
    }
    let direction = w.overworld.sites[0].edge;
    // Staged direct withdrawal evidence: not an omniscient route supplied by the engine.
    for who in [p, f] {
        w.agents[who].accounts.push(Account {
            death: EventId(1),
            of: Some(captive),
            at: TilePos::new(30, 30, 2),
            said: Said::Taken,
            teller: None,
            how: How::Saw,
            heard: w.meta.tick,
            capture: Some(CaptureClue {
                captured_at: w.meta.tick,
                seen_members: Vec::new(),
                seen_count: 12,
                direction: Some(direction),
                direct_direction: true,
                confidence: 1.0,
                tried_sites: Vec::new(),
                news: 0.0,
                wed: 0.0,
                news_at: 0,
                let_go: false,
            }),
        });
    }
    w.drop_item(ItemKind::Meal, 60, TilePos::new(31, 30, 2));
    let cid = w.communities[0].id;
    let site = w.overworld.sites[0].id;
    // This fixture knows only one possible destination on this edge.
    for s in &mut w.overworld.sites {
        s.known_by.retain(|c| *c != cid);
    }
    {
        let s = w.overworld.sites.iter_mut().find(|s| s.id == site).unwrap();
        s.known_by.push(cid);
        s.people = 12;
        s.food = 30.0;
        let now = w.meta.tick;
        s.captives.push((captive, now));
    }
    let i = at(&mut w, captive);
    let mut a = w.agents.remove(i);
    a.activity = Activity::Idle;
    a.path.clear();
    w.overworld.away.push(a);
    Scene {
        w,
        captive,
        partner,
        friend,
        stranger,
        site,
    }
}

/// Who sets out, over `days` mornings, each morning judged on a fresh copy of the world.
fn goers(
    s: &Scene,
    days: u64,
    tweak: impl Fn(&mut World),
) -> std::collections::BTreeMap<AgentId, u32> {
    let mut n = std::collections::BTreeMap::new();
    for d in 0..days {
        let mut w = s.w.clone();
        w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        // Each morning is judged on the day of the carrying off, as before the trail went cold.
        let now = w.meta.tick;
        for st in w.overworld.sites.iter_mut() {
            for c in st.captives.iter_mut() {
                c.1 = now;
            }
        }
        for a in &mut w.agents {
            for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
                clue.captured_at = now;
                clue.confidence = 1.0;
            }
        }
        tweak(&mut w);
        hf_sim::systems::captive_rescue::daily(&mut w);
        for c in &w.overworld.caravans {
            if matches!(c.purpose, Purpose::Rescue { .. }) {
                for m in &c.members {
                    *n.entry(*m).or_insert(0) += 1;
                }
            }
        }
    }
    n
}

#[test]
fn those_who_hold_the_captive_dear_weigh_going_after_them_and_a_stranger_does_not() {
    let s = scene();
    let n = goers(&s, 60, |_| {});
    let (p, f, x) = (
        n.get(&s.partner).copied().unwrap_or(0),
        n.get(&s.friend).copied().unwrap_or(0),
        n.get(&s.stranger).copied().unwrap_or(0),
    );
    assert!(p >= 8, "the partner goes on many mornings: {p}");
    assert!(p > f, "partner {p}, friend {f}");
    assert!(f > x, "friend {f}, stranger {x}");
}

#[test]
fn nobody_goes_when_nobody_has_a_tie_to_the_one_carried_off() {
    let mut s = scene();
    for a in s.w.agents.iter_mut() {
        a.relationships.clear();
    }
    let p = s.w.agents.iter().position(|a| a.id == s.partner).unwrap();
    s.w.agents[p].partner = None;
    assert!(goers(&s, 60, |_| {}).is_empty(), "no tie, nobody knows");
}

#[test]
fn a_cautious_parent_of_small_children_goes_less_than_a_bold_one_with_none() {
    let s = scene();
    let bold = goers(&s, 80, |_| {});
    let held = goers(&s, 80, |w| {
        let p = w.agents.iter().position(|a| a.id == s.partner).unwrap();
        w.agents[p].traits.list.push(Trait::Cautious);
        let kids: Vec<AgentId> = (0..3)
            .map(|_| {
                let at = w.agents[p].pos;
                let k = w.spawn_agent(hf_sim::agents::Species::Person, at);
                let i = w.agents.iter().position(|a| a.id == k).unwrap();
                w.agents[i].born = w.meta.tick as i64;
                k
            })
            .collect();
        w.agents[p].children = kids;
    });
    let (b, h) = (
        bold.get(&s.partner).copied().unwrap_or(0),
        held.get(&s.partner).copied().unwrap_or(0),
    );
    assert!(b > h * 2, "bold {b}, held back {h}");
}

#[test]
fn they_set_out_on_foot_with_real_meals_from_the_store() {
    let s = scene();
    let mut w = s.w.clone();
    for d in 0..30u64 {
        w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        hf_sim::systems::captive_rescue::daily(&mut w);
        if !w.overworld.caravans.is_empty() {
            break;
        }
    }
    let c = w.overworld.caravans.last().expect("someone set out");
    assert!(matches!(c.purpose, Purpose::Rescue { captive, .. } if captive == s.captive));
    assert!(c.rations > 0, "meals for the road");
    assert!(!c.members.is_empty());
    assert!(matches!(c.state, CaravanState::Forming));
    let m = c.members[0];
    assert!(w
        .agents
        .iter()
        .find(|a| a.id == m)
        .unwrap()
        .caravan
        .is_some());
    // Nobody sends a second party after the same captive while the first is out.
    let before = w.overworld.caravans.len();
    for d in 0..20u64 {
        w.meta.tick = (60 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        hf_sim::systems::captive_rescue::daily(&mut w);
    }
    assert_eq!(w.overworld.caravans.len(), before);
}

/// A party at the place on its first day, one caravan per id so each draws its own luck.
fn freed_of(host: impl Fn(&mut hf_sim::expedition::Site), runs: u32) -> u32 {
    at_camp(host, 6, runs).0
}

/// Freed, and turned for home with word, over `runs` parties arriving with `rations` meals.
fn at_camp(host: impl Fn(&mut hf_sim::expedition::Site), rations: u32, runs: u32) -> (u32, u32) {
    let s = scene();
    let mut freed = 0;
    let mut turned = 0;
    for k in 0..runs {
        let mut w = s.w.clone();
        let i = w.agents.iter().position(|a| a.id == s.partner).unwrap();
        let mut a = w.agents.remove(i);
        a.caravan = Some(1000 + k);
        w.overworld.away.push(a);
        host(
            w.overworld
                .sites
                .iter_mut()
                .find(|x| x.id == s.site)
                .unwrap(),
        );
        w.overworld.caravans.push(Caravan {
            id: 1000 + k,
            community: w.communities[0].id,
            members: vec![s.partner],
            purpose: Purpose::Rescue {
                site: s.site,
                captive: s.captive,
            },
            cargo: Vec::new(),
            materials: Default::default(),
            qualities: Default::default(),
            rations,
            hungry_days: 0,
            lost: 0,
            state: CaravanState::AtSite { day: 0 },
            formed: 0,
            departed: 0,
            depart_tile: TilePos::new(5, 30, 2),
            finished: 0,
            log: Vec::new(),
        });
        w.meta.tick = (30 + k as u64) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        hf_sim::systems::expedition::step(&mut w);
        let c = w.overworld.caravans.last().unwrap();
        if c.log.iter().any(|l| l.contains("turned for home")) {
            turned += 1;
        }
        if c.members.contains(&s.captive) {
            freed += 1;
            assert!(
                w.overworld.sites[0]
                    .captives
                    .iter()
                    .all(|(a, _)| *a != s.captive),
                "out of the host's keeping"
            );
        }
    }
    (freed, turned)
}

#[test]
fn what_happens_at_the_camp_follows_what_is_true_there() {
    // A host with food to spare and many hands against one that is short and small.
    let rich = freed_of(
        |s| {
            s.people = 40;
            s.food = 4000.0;
        },
        60,
    );
    let poor = freed_of(
        |s| {
            s.people = 3;
            s.food = 0.0;
        },
        60,
    );
    assert!(
        poor > rich + 8,
        "a hungry small host lets go more: {poor} against {rich}"
    );
    assert!(poor < 60, "never certain");
}

#[test]
fn a_small_party_before_a_big_camp_more_often_watches_and_turns_for_home() {
    let big = at_camp(|s| s.people = 60, 6, 80).1;
    let small = at_camp(|s| s.people = 3, 6, 80).1;
    assert!(
        big > small + 10,
        "few against many turn for home more: {big} against {small}"
    );
    assert!(small < 80, "not always");
}

#[test]
fn a_party_with_no_goods_to_give_turns_for_home_more_than_one_that_carries_them() {
    let none = at_camp(|s| s.people = 8, 0, 400).1;
    let some = at_camp(|s| s.people = 8, 12, 400).1;
    assert!(
        none as f32 > some as f32 * 1.1,
        "nothing to offer turns for home more: {none} against {some}"
    );
}

#[test]
fn the_one_brought_out_comes_home_with_the_party() {
    let s = scene();
    for k in 0..80u32 {
        let mut w = s.w.clone();
        {
            let site = w
                .overworld
                .sites
                .iter_mut()
                .find(|x| x.id == s.site)
                .unwrap();
            site.people = 3;
            site.food = 0.0;
        }
        let i = w.agents.iter().position(|a| a.id == s.partner).unwrap();
        let mut a = w.agents.remove(i);
        a.caravan = Some(2000 + k);
        w.overworld.away.push(a);
        w.overworld.caravans.push(Caravan {
            id: 2000 + k,
            community: w.communities[0].id,
            members: vec![s.partner],
            purpose: Purpose::Rescue {
                site: s.site,
                captive: s.captive,
            },
            cargo: Vec::new(),
            materials: Default::default(),
            qualities: Default::default(),
            rations: 12,
            hungry_days: 0,
            lost: 0,
            state: CaravanState::AtSite { day: 0 },
            formed: 0,
            departed: 0,
            depart_tile: TilePos::new(5, 30, 2),
            finished: 0,
            log: Vec::new(),
        });
        for d in 0..14u64 {
            w.meta.tick = (30 + k as u64 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::expedition::step(&mut w);
        }
        let c = w.overworld.caravans.last().unwrap();
        if matches!(c.state, CaravanState::Done) && c.log.iter().any(|l| l.contains("brought")) {
            assert!(w.agents.iter().any(|a| a.id == s.captive), "home again");
            assert!(w.overworld.away.iter().all(|a| a.id != s.captive));
            return;
        }
    }
    panic!("no party ever brought them home");
}

fn mornings_of(
    s: &Scene,
    taken_days_before: u64,
    told_after_days: Option<u64>,
    who: AgentId,
) -> u32 {
    let mut n = 0;
    for d in 0..80u64 {
        let mut w = s.w.clone();
        w.meta.tick = (60 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        let since = w.meta.tick - taken_days_before * TICKS_PER_DAY;
        for st in w.overworld.sites.iter_mut() {
            for c in st.captives.iter_mut() {
                c.1 = since;
            }
        }
        let i = w.agents.iter().position(|a| a.id == who).unwrap();
        w.agents[i].accounts.clear();
        if let Some(late) = told_after_days {
            let direction = w.overworld.site(s.site).unwrap().edge;
            w.agents[i].accounts.push(Account {
                death: EventId(1),
                of: Some(s.captive),
                at: TilePos::new(30, 30, 2),
                said: Said::Taken,
                teller: Some(s.friend),
                how: How::Told,
                heard: since + late * TICKS_PER_DAY,
                capture: Some(CaptureClue {
                    captured_at: since,
                    seen_members: Vec::new(),
                    seen_count: 12,
                    direction: Some(direction),
                    direct_direction: false,
                    confidence: 1.0,
                    tried_sites: Vec::new(),
                    news: 0.0,
                    wed: 0.0,
                    news_at: 0,
                    let_go: false,
                }),
            });
        }
        hf_sim::systems::captive_rescue::daily(&mut w);
        if w.overworld
            .caravans
            .iter()
            .any(|c| matches!(c.purpose, Purpose::Rescue { .. }) && c.members.contains(&who))
        {
            n += 1;
        }
    }
    n
}

#[test]
fn a_partner_nobody_has_told_does_not_set_out() {
    let s = scene();
    let told = mornings_of(&s, 0, Some(0), s.partner);
    let untold = mornings_of(&s, 0, None, s.partner);
    assert!(
        told >= 8,
        "control: the told partner goes on many mornings: {told}"
    );
    assert_eq!(untold, 0, "a tie is not knowing");
}

#[test]
fn word_that_comes_late_finds_the_trail_colder() {
    let s = scene();
    // The same partner, told on the day, or three days late, or ten days late.
    let prompt = mornings_of(&s, 0, Some(0), s.partner);
    let three = mornings_of(&s, 3, Some(3), s.partner);
    let ten = mornings_of(&s, 10, Some(10), s.partner);
    assert!(three > 0, "a parent who hears three days later still goes");
    assert!(prompt > three, "prompt {prompt}, three days late {three}");
    assert!(three > ten, "three days late {three}, ten days late {ten}");
}

/// Nobody told where, and nobody to read the signs: a holder with no tie to the captive has no
/// reason to go to the place and look, so a capture with no direction reveals nothing to them.
#[test]
fn a_capture_without_a_direction_does_not_reveal_the_holding_site_to_one_with_no_tie() {
    let s = scene();
    let n = goers(&s, 60, |w| {
        for a in &mut w.agents {
            a.partner = None;
            a.relationships.clear();
            for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
                clue.direction = None;
            }
        }
    });
    assert!(n.is_empty());
}

/// W1373: kin who go to where it happened read from the signs which way they went, while fresh.
fn no_heading(w: &mut World) {
    for a in &mut w.agents {
        for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
            clue.direction = None;
            clue.direct_direction = false;
        }
    }
}

/// How many mornings out of `days` somebody who held no heading has read one, the capture
/// being `old` days old (each morning on a fresh copy of the world).
fn readers(s: &Scene, days: u64, old: u64, who: AgentId) -> u32 {
    let mut n = 0;
    for d in 0..days {
        let mut w = s.w.clone();
        w.meta.tick = (60 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        let since = w.meta.tick - old * TICKS_PER_DAY;
        for st in w.overworld.sites.iter_mut() {
            for c in st.captives.iter_mut() {
                c.1 = since;
            }
        }
        no_heading(&mut w);
        for a in &mut w.agents {
            for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
                clue.captured_at = since;
            }
        }
        hf_sim::systems::captive_rescue::daily(&mut w);
        let held = w.agents.iter().find(|a| a.id == who).unwrap();
        if held
            .accounts
            .iter()
            .filter_map(|a| a.capture.as_ref())
            .any(|c| c.direction.is_some())
        {
            n += 1;
        }
    }
    n
}

#[test]
fn kin_who_go_to_the_place_read_the_way_from_the_signs_a_stranger_does_not() {
    let s = scene();
    let kin = readers(&s, 60, 0, s.partner);
    let friend = readers(&s, 60, 0, s.friend);
    let stranger = readers(&s, 60, 0, s.stranger);
    assert!(
        kin >= 10,
        "the partner reads the signs on many mornings: {kin}"
    );
    assert!(kin > friend, "partner {kin}, friend {friend}");
    assert_eq!(stranger, 0, "no tie, no looking");
}

#[test]
fn the_signs_go_cold_with_the_days() {
    let s = scene();
    let fresh = readers(&s, 80, 0, s.partner);
    let two = readers(&s, 80, 2, s.partner);
    let ten = readers(&s, 80, 10, s.partner);
    assert!(fresh > two, "fresh {fresh}, two days old {two}");
    assert!(two > ten, "two days {two}, ten days {ten}");
}

#[test]
fn kin_with_no_heading_set_out_toward_the_unknown_after_reading_the_signs() {
    let s = scene();
    let n = goers(&s, 60, |w| {
        unknown_place(w);
        no_heading(w);
    });
    assert!(n.get(&s.partner).copied().unwrap_or(0) >= 3, "{n:?}");
    assert_eq!(n.get(&s.stranger).copied().unwrap_or(0), 0);
}

#[test]
fn a_wrong_direction_sends_the_party_to_the_wrong_known_site() {
    let mut s = scene();
    let actual = s.w.overworld.site(s.site).unwrap().edge;
    let wrong = match actual {
        Edge::North => Edge::South,
        Edge::South => Edge::North,
        Edge::East => Edge::West,
        Edge::West => Edge::East,
    };
    let cid = s.w.communities[0].id;
    let false_site =
        s.w.overworld
            .sites
            .iter_mut()
            .find(|x| x.id != s.site)
            .unwrap();
    false_site.edge = wrong;
    false_site.days = 3;
    false_site.known_by.push(cid);
    let false_id = false_site.id;
    for a in &mut s.w.agents {
        for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
            clue.direction = Some(wrong);
            clue.direct_direction = false;
        }
    }
    let mut saw = false;
    for d in 0..80 {
        let mut w = s.w.clone();
        w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        for a in &mut w.agents {
            for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
                clue.captured_at = w.meta.tick;
            }
        }
        hf_sim::systems::captive_rescue::daily(&mut w);
        for c in &w.overworld.caravans {
            if let Purpose::Rescue { site, captive } = c.purpose {
                assert_eq!(captive, s.captive);
                assert_eq!(site, false_id);
                assert_ne!(site, s.site);
                assert_eq!(w.overworld.site(site).unwrap().days, 3);
                saw = true;
                // Stage the walk after the real route decision. Remove unrelated road danger;
                // the three-day cost comes from the chosen site, not a test-specific delay.
                let trip = c.clone();
                let mut road = w.clone();
                let ci = road
                    .overworld
                    .caravans
                    .iter()
                    .position(|c| c.id == trip.id)
                    .unwrap();
                for id in &trip.members {
                    if let Some(i) = road.agents.iter().position(|a| a.id == *id) {
                        let a = road.agents.remove(i);
                        road.overworld.away.push(a);
                    }
                }
                road.overworld
                    .sites
                    .iter_mut()
                    .find(|x| x.id == false_id)
                    .unwrap()
                    .danger = 0.0;
                road.overworld.caravans[ci].state = CaravanState::Outbound { day: 0 };
                road.overworld.caravans[ci].departed = road.meta.tick;
                road.overworld.caravans[ci].rations = 100;
                for elapsed in 1..=4 {
                    road.meta.tick += TICKS_PER_DAY;
                    hf_sim::systems::expedition::step(&mut road);
                    if elapsed < 3 {
                        assert!(matches!(
                            road.overworld.caravans[ci].state,
                            CaravanState::Outbound { .. }
                        ));
                    } else if elapsed == 3 {
                        assert!(matches!(
                            road.overworld.caravans[ci].state,
                            CaravanState::AtSite { day: 0 }
                        ));
                    }
                }
                assert!(road.overworld.caravans[ci]
                    .log
                    .iter()
                    .any(|l| l.contains("was not there")));
                assert!(road
                    .overworld
                    .site(s.site)
                    .unwrap()
                    .captives
                    .iter()
                    .any(|(id, _)| *id == s.captive));
                assert!(road
                    .overworld
                    .away
                    .iter()
                    .filter(|a| trip.members.contains(&a.id))
                    .any(|a| a
                        .accounts
                        .iter()
                        .filter_map(|a| a.capture.as_ref())
                        .any(|clue| clue.tried_sites.contains(&false_id))));
                break;
            }
        }
        if saw {
            break;
        }
    }
    assert!(saw, "the wrong word must actually produce a journey");
}

#[test]
fn the_direct_route_witness_leads_when_a_told_friend_also_goes() {
    let s = scene();
    let mut compared = false;
    for d in 0..120 {
        let mut w = s.w.clone();
        w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        for a in &mut w.agents {
            let id = a.id;
            if id == s.partner || id == s.friend {
                let bond = a.relationships.entry(s.captive).or_default();
                bond.opinion = 1.0;
                bond.familiarity = 1.0;
            }
            for acc in &mut a.accounts {
                if let Some(clue) = &mut acc.capture {
                    clue.captured_at = w.meta.tick;
                    clue.direct_direction = id == s.partner;
                    clue.confidence = if id == s.partner { 1.0 } else { 0.85 };
                    if id == s.friend {
                        acc.how = How::Told;
                        acc.teller = Some(s.partner);
                    }
                }
            }
        }
        hf_sim::systems::captive_rescue::daily(&mut w);
        for c in &w.overworld.caravans {
            if c.members.contains(&s.partner) && c.members.contains(&s.friend) {
                assert_eq!(c.members[0], s.partner);
                compared = true;
            }
        }
    }
    assert!(compared, "fixture must produce a joint party");
}

#[test]
fn an_old_capture_account_without_a_clue_reads_as_unknown() {
    let s = scene();
    let mut acc =
        s.w.agents
            .iter()
            .find(|a| a.id == s.partner)
            .unwrap()
            .accounts[0]
            .clone();
    let original = acc.clone();
    acc.capture = None;
    let old_wire = rmp_serde::to_vec_named(&acc).unwrap();
    let loaded: Account = rmp_serde::from_slice(&old_wire).unwrap();
    assert!(loaded.capture.is_none());
    let wire = rmp_serde::to_vec_named(&original).unwrap();
    let loaded: Account = rmp_serde::from_slice(&wire).unwrap();
    assert_eq!(loaded, original);
}

/// W1373: a camp that knows no place on the side they were seen to go still looks that way.
fn unknown_place(w: &mut World) {
    for st in w.overworld.sites.iter_mut() {
        st.known_by.clear();
    }
}

#[test]
fn a_camp_that_knows_no_place_that_way_still_looks_by_the_way_they_went() {
    let s = scene();
    let n = goers(&s, 60, unknown_place);
    let p = n.get(&s.partner).copied().unwrap_or(0);
    let x = n.get(&s.stranger).copied().unwrap_or(0);
    assert!(p >= 5, "the partner still sets out toward the unknown: {p}");
    assert_eq!(x, 0, "a stranger has no reason to");
    // And the party walks to what lies there: a rescue caravan with a real site.
    let mut w = s.w.clone();
    unknown_place(&mut w);
    let mut found = false;
    for d in 0..60u64 {
        let mut v = w.clone();
        v.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        let now = v.meta.tick;
        for st in v.overworld.sites.iter_mut() {
            for c in st.captives.iter_mut() {
                c.1 = now;
            }
        }
        for a in &mut v.agents {
            for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
                clue.captured_at = now;
            }
        }
        hf_sim::systems::captive_rescue::daily(&mut v);
        found |= v
            .overworld
            .caravans
            .iter()
            .any(|c| matches!(c.purpose, Purpose::Rescue { site, .. } if site == s.site));
    }
    assert!(found, "they went to the place that lies that way");
}

#[test]
fn a_way_nobody_has_been_along_weighs_less_than_a_known_one() {
    let s = scene();
    let known = goers(&s, 80, |_| {});
    let unknown = goers(&s, 80, unknown_place);
    let (k, u) = (
        known.get(&s.partner).copied().unwrap_or(0),
        unknown.get(&s.partner).copied().unwrap_or(0),
    );
    assert!(u > 0, "unknown: {u}");
    assert!(k > u, "known {k}, unknown {u}");
}

#[test]
fn no_heading_means_no_search_even_for_a_camp_that_knows_nothing() {
    let s = scene();
    let n = goers(&s, 60, |w| {
        unknown_place(w);
        for a in &mut w.agents {
            a.partner = None;
            a.relationships.clear();
            for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
                clue.direction = None;
            }
        }
    });
    assert!(n.is_empty());
}

/// W1373: the rain since it happened washes the signs out: on mornings two days after, those
/// that followed rain read the way less often than those that followed dry days.
#[test]
fn rain_since_washes_the_signs_out() {
    let s = scene();
    let seed = s.w.meta.seed;
    let (mut wet_n, mut wet_read, mut dry_n, mut dry_read) = (0u32, 0u32, 0u32, 0u32);
    for d in 0..4000u64 {
        let mut w = s.w.clone();
        w.meta.tick = (40 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        let since = w.meta.tick - 2 * TICKS_PER_DAY;
        let washed = hf_sim::systems::weather::washed_since(seed, since, w.meta.tick);
        if washed > 0.0 && washed < 0.9 {
            continue;
        }
        for st in w.overworld.sites.iter_mut() {
            for c in st.captives.iter_mut() {
                c.1 = since;
            }
        }
        no_heading(&mut w);
        for a in &mut w.agents {
            for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
                clue.captured_at = since;
            }
        }
        hf_sim::systems::captive_rescue::daily(&mut w);
        // How many of the ten read it that morning (each weighs alone).
        let read = w
            .agents
            .iter()
            .filter(|a| {
                a.accounts
                    .iter()
                    .filter_map(|x| x.capture.as_ref())
                    .any(|c| c.direction.is_some())
            })
            .count() as u32;
        if washed >= 0.9 {
            wet_n += 1;
            wet_read += read;
        } else {
            dry_n += 1;
            dry_read += read;
        }
    }
    assert!(wet_n >= 20 && dry_n >= 20, "wet {wet_n}, dry {dry_n}");
    let (wet, dry) = (
        wet_read as f32 / wet_n as f32,
        dry_read as f32 / dry_n as f32,
    );
    assert!(dry > wet * 1.15, "dry mornings read {dry}, wet {wet}");
}

// ---- W1373-B: asking the people of a neighbouring place -----------------------------------

thread_local! {
    /// How many meals the last asking handed over.
    static GIFT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// What the asker was told of whether the captive lives, after the last asking.
    static NEWS: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
    /// How far the asker was told the captive married in, after the last asking.
    static WED: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

/// The partner (no heading yet) arrives with a party at a place that is not where the captive
/// is held. `site_tweak` shapes that place; `held` is the word it holds of the carrying-off.
fn asked_once(
    s: &Scene,
    k: u64,
    rations: u32,
    held: bool,
    site_tweak: impl Fn(&mut hf_sim::expedition::Site),
    before: impl Fn(&mut World),
) -> Option<(Option<Edge>, f32)> {
    let mut w = s.w.clone();
    let neighbour = w
        .overworld
        .sites
        .iter()
        .position(|x| x.id != s.site)
        .unwrap();
    w.overworld.sites[neighbour].word.clear();
    if held {
        w.overworld.sites[neighbour]
            .word
            .push(hf_sim::expedition::RaidWord {
                captive: s.captive,
                by: s.site,
                at: w.meta.tick,
                told_by: Some(s.site),
                dead: false,
                wed: false,
            });
    }
    site_tweak(&mut w.overworld.sites[neighbour]);
    no_heading(&mut w);
    before(&mut w);
    w.meta.tick = (30 + k) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    let cid = w.communities[0].id;
    let c = Caravan {
        id: 900,
        community: cid,
        members: vec![s.partner],
        purpose: Purpose::Scout {
            site: w.overworld.sites[neighbour].id,
        },
        cargo: Vec::new(),
        materials: Default::default(),
        qualities: Default::default(),
        rations,
        hungry_days: 0,
        lost: 0,
        state: CaravanState::AtSite { day: 0 },
        formed: 0,
        departed: 0,
        depart_tile: TilePos::new(5, 30, 2),
        finished: 0,
        log: Vec::new(),
    };
    let site = w.overworld.sites[neighbour].clone();
    let mut meals = rations;
    hf_sim::systems::captive_rescue::ask_at(&mut w, &c, &site, &[s.partner], &mut meals);
    GIFT.with(|g| g.set(rations - meals));
    let p = w.agents.iter().find(|a| a.id == s.partner)?;
    NEWS.with(|n| {
        n.set(
            p.accounts
                .iter()
                .filter_map(|a| a.capture.as_ref())
                .map(|c| c.news)
                .next()
                .unwrap_or(0.0),
        )
    });
    WED.with(|n| {
        n.set(
            p.accounts
                .iter()
                .filter_map(|a| a.capture.as_ref())
                .map(|c| c.wed)
                .fold(0.0, f32::max),
        )
    });
    p.accounts
        .iter()
        .filter(|a| a.of == Some(s.captive))
        .filter_map(|a| a.capture.as_ref())
        .map(|c| (c.direction, c.confidence))
        .next()
}

fn told_of(
    s: &Scene,
    runs: u64,
    rations: u32,
    held: bool,
    tweak: impl Fn(&mut hf_sim::expedition::Site) + Copy,
) -> u32 {
    (0..runs)
        .filter(|k| {
            asked_once(s, *k, rations, held, tweak, |_| {}).is_some_and(|(d, _)| d.is_some())
        })
        .count() as u32
}

fn dealings_with(site: &mut hf_sim::expedition::Site, other: u32, n: usize) {
    for _ in 0..n {
        site.exchanges.push(hf_sim::trade::Exchange {
            tick: 0,
            with: other,
            gave: (ItemKind::Meal, 1),
            got: (ItemKind::Meal, 1),
        });
    }
}

fn trades_with_territory(
    site: &mut hf_sim::expedition::Site,
    community: hf_sim::ids::CommunityId,
    n: usize,
) {
    for _ in 0..n {
        site.trades.push(hf_sim::trade::Trade {
            tick: 0,
            community,
            gave: vec![(ItemKind::Meal, 1)],
            got: vec![(ItemKind::Meal, 1)],
        });
    }
}

#[test]
fn a_place_that_never_heard_says_nothing() {
    let s = scene();
    let cid = s.w.communities[0].id;
    let none = told_of(&s, 80, 12, false, |x| trades_with_territory(x, cid, 6));
    let heard = told_of(&s, 80, 12, true, |x| trades_with_territory(x, cid, 6));
    assert_eq!(none, 0, "a place that never heard has nothing to tell");
    assert!(
        heard >= 20,
        "control: one that heard tells a friend: {heard}"
    );
}

#[test]
fn a_place_that_deals_with_the_raiders_tells_less_than_one_that_deals_with_us() {
    let s = scene();
    let cid = s.w.communities[0].id;
    let raiders = s.site;
    let with_us = told_of(&s, 200, 12, true, |x| trades_with_territory(x, cid, 6));
    let with_them = told_of(&s, 200, 12, true, |x| dealings_with(x, raiders, 6));
    assert!(with_us > with_them, "ours {with_us}, theirs {with_them}");
    assert!(with_them > 0, "even they sometimes say: {with_them}");
}

#[test]
fn a_gift_makes_a_neutral_place_likelier_to_tell() {
    let s = scene();
    let none = told_of(&s, 300, 0, true, |_| {});
    let meals = told_of(&s, 300, 40, true, |_| {});
    assert!(meals > none, "no gift {none}, a gift {meals}");
}

#[test]
fn a_rival_that_points_the_wrong_way_is_doubted_and_a_friend_who_agrees_is_believed_more() {
    let s = scene();
    let cid = s.w.communities[0].id;
    // Word already held: the raiders' place lies East, believed at 0.8 and not seen first-hand.
    let held = |w: &mut World| {
        for a in &mut w.agents {
            for clue in a.accounts.iter_mut().filter_map(|a| a.capture.as_mut()) {
                clue.direction = Some(Edge::East);
                clue.confidence = 0.8;
                clue.direct_direction = false;
            }
        }
    };
    // A rival: the territory has wronged it, it owes the territory nothing: it points the wrong way.
    let mut rival_cut = 0;
    let mut rival_told = 0;
    let mut friend_up = 0;
    let mut friend_told = 0;
    for k in 0..200u64 {
        let set_east = |w: &mut World| {
            let id = s.site;
            if let Some(x) = w.overworld.sites.iter_mut().find(|x| x.id == id) {
                x.edge = Edge::East;
            }
            held(w);
        };
        let rival = asked_once(
            &s,
            k,
            40,
            true,
            |x| {
                x.grudge = 4;
            },
            set_east,
        );
        if let Some((d, conf)) = rival {
            if conf < 0.8 {
                rival_cut += 1;
                assert_eq!(
                    d,
                    Some(Edge::East),
                    "the word already held is not overturned"
                );
            }
            if conf != 0.8 {
                rival_told += 1;
            }
        }
        let friend = asked_once(
            &s,
            k,
            40,
            true,
            |x| trades_with_territory(x, cid, 8),
            set_east,
        );
        if let Some((_, conf)) = friend {
            if conf > 0.8 {
                friend_up += 1;
            }
            if conf != 0.8 {
                friend_told += 1;
            }
        }
    }
    assert!(
        rival_told >= 10 && friend_told >= 10,
        "{rival_told} {friend_told}"
    );
    assert_eq!(
        rival_cut, rival_told,
        "every rival's differing word cuts belief"
    );
    assert_eq!(friend_up, friend_told, "every friend who agrees raises it");
}

#[test]
fn word_of_a_carrying_off_passes_only_along_places_that_deal() {
    let s = scene();
    let mut dealt = 0;
    let mut never = 0;
    for k in 0..200u64 {
        for (n, count) in [(6usize, &mut dealt), (0usize, &mut never)] {
            let mut w = s.w.clone();
            w.meta.tick = (30 + k) * TICKS_PER_DAY;
            let a = w
                .overworld
                .sites
                .iter()
                .position(|x| x.id == s.site)
                .unwrap();
            let b = w
                .overworld
                .sites
                .iter()
                .position(|x| x.id != s.site)
                .unwrap();
            w.overworld.sites[a]
                .word
                .push(hf_sim::expedition::RaidWord {
                    captive: s.captive,
                    by: s.site,
                    at: 0,
                    told_by: None,
                    dead: false,
                    wed: false,
                });
            let a_id = w.overworld.sites[a].id;
            w.overworld.sites[b].word.clear();
            dealings_with(&mut w.overworld.sites[b], a_id, n);
            hf_sim::systems::captive_rescue::pass_word(&mut w, a, b);
            if !w.overworld.sites[b].word.is_empty() {
                *count += 1;
            }
        }
    }
    assert_eq!(never, 0, "no dealings, no word");
    assert!(
        dealt > 100,
        "places that deal pass it on most times: {dealt}"
    );
}

#[test]
fn the_meals_offered_are_handed_over_only_for_word_that_is_given() {
    let s = scene();
    let cid = s.w.communities[0].id;
    let (mut given_when_told, mut kept_when_not) = (0u32, 0u32);
    let (mut told_n, mut not_n) = (0u32, 0u32);
    for k in 0..200u64 {
        let r = asked_once(
            &s,
            k,
            12,
            true,
            |x| trades_with_territory(x, cid, 6),
            |_| {},
        );
        let gift = GIFT.with(|g| g.get());
        if r.is_some_and(|(d, _)| d.is_some()) {
            told_n += 1;
            given_when_told += gift;
        } else {
            not_n += 1;
            kept_when_not += gift;
        }
    }
    assert!(told_n >= 20 && not_n >= 5, "told {told_n}, not {not_n}");
    assert_eq!(
        kept_when_not, 0,
        "nothing is handed over for word not given"
    );
    assert_eq!(
        given_when_told,
        told_n * 6,
        "half of twelve meals each time"
    );
    // A party with nothing to give gives nothing, and the road home is never spent.
    let _ = asked_once(&s, 0, 1, true, |x| trades_with_territory(x, cid, 6), |_| {});
    assert_eq!(GIFT.with(|g| g.get()), 0);
}

/// W1373-E: how many of `runs` held people die over `days` days at a camp set by `host`.
fn died_in_keeping(
    host: impl Fn(&mut hf_sim::expedition::Site),
    hunger: f32,
    days: u64,
    runs: u32,
) -> u32 {
    let s = scene();
    let mut dead = 0;
    for k in 0..runs {
        let mut w = s.w.clone();
        w.meta.seed = 9000 + k as u64;
        host(
            w.overworld
                .sites
                .iter_mut()
                .find(|x| x.id == s.site)
                .unwrap(),
        );
        if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == s.captive) {
            a.needs.hunger = hunger;
        }
        for d in 0..days {
            w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::captive_life_daily(&mut w);
        }
        if hf_sim::systems::captive_rescue::died_unheard(&w, s.captive) {
            dead += 1;
            assert!(
                w.overworld.sites[0]
                    .captives
                    .iter()
                    .all(|(a, _)| *a != s.captive),
                "no longer held once dead"
            );
        }
    }
    dead
}

#[test]
fn a_hungry_camp_loses_more_of_those_it_holds_than_one_with_food_to_spare() {
    let hungry = died_in_keeping(
        |s| {
            s.people = 30;
            s.food = 0.0;
        },
        0.4,
        40,
        60,
    );
    let fed = died_in_keeping(
        |s| {
            s.people = 8;
            s.food = 4000.0;
        },
        0.4,
        40,
        60,
    );
    assert!(hungry > fed + 5, "hungry {hungry} against fed {fed}");
    assert!(hungry < 60, "never certain");
}

#[test]
fn someone_already_worn_down_dies_sooner_than_someone_well_fed() {
    let worn = died_in_keeping(
        |s| {
            s.people = 30;
            s.food = 0.0;
        },
        0.0,
        40,
        60,
    );
    let well = died_in_keeping(
        |s| {
            s.people = 30;
            s.food = 0.0;
        },
        1.0,
        40,
        60,
    );
    assert!(worn > well + 3, "worn {worn} against well {well}");
}

fn going_with_news(news: f32) -> u32 {
    let s = scene();
    let n = goers(&s, 300, |w| {
        for a in &mut w.agents {
            for clue in a.accounts.iter_mut().filter_map(|x| x.capture.as_mut()) {
                clue.news = news;
            }
        }
    });
    n.get(&s.partner).copied().unwrap_or(0)
}

#[test]
fn kin_told_the_captive_is_dead_go_less_and_kin_told_they_live_go_more_than_kin_told_nothing() {
    let dead = going_with_news(-0.9);
    let none = going_with_news(0.0);
    let alive = going_with_news(0.9);
    assert!(dead < none, "told dead {dead} against nothing known {none}");
    assert!(
        none < alive,
        "nothing known {none} against told alive {alive}"
    );
    assert!(none > 0, "nothing known does not stop them");
}

#[test]
fn a_held_person_who_dies_leaves_their_captors_knowing_it_and_the_kin_not_told_until_someone_tells()
{
    let s = scene();
    let mut found = false;
    for k in 0..400u64 {
        let mut w = s.w.clone();
        w.meta.seed = 4000 + k;
        {
            let st = w
                .overworld
                .sites
                .iter_mut()
                .find(|x| x.id == s.site)
                .unwrap();
            st.people = 40;
            st.food = 0.0;
            st.word.push(hf_sim::expedition::RaidWord {
                captive: s.captive,
                by: s.site,
                at: 0,
                told_by: None,
                dead: false,
                wed: false,
            });
        }
        if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == s.captive) {
            a.needs.hunger = 0.0;
        }
        for d in 0..60u64 {
            w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::captive_life_daily(&mut w);
        }
        if hf_sim::systems::captive_rescue::died_unheard(&w, s.captive) {
            let st = w.overworld.sites.iter().find(|x| x.id == s.site).unwrap();
            assert!(st.word.iter().any(|x| x.captive == s.captive && x.dead));
            let kin = w.agents.iter().find(|a| a.id == s.partner).unwrap();
            assert!(
                kin.accounts
                    .iter()
                    .filter_map(|x| x.capture.as_ref())
                    .all(|c| c.news == 0.0),
                "nobody has told them"
            );
            found = true;
            break;
        }
    }
    assert!(found, "someone died in keeping");
}

#[test]
fn a_friendly_place_that_saw_the_captive_die_tells_it_and_one_that_saw_them_live_tells_that() {
    let s = scene();
    let cid = s.w.communities[0].id;
    let (mut dead, mut alive) = (0, 0);
    for k in 0..120u64 {
        asked_once(
            &s,
            k,
            12,
            true,
            |x| {
                trades_with_territory(x, cid, 6);
                x.word.iter_mut().for_each(|w| w.dead = true);
            },
            |_| {},
        );
        if NEWS.with(|n| n.get()) < 0.0 {
            dead += 1;
        }
        asked_once(
            &s,
            k,
            12,
            true,
            |x| trades_with_territory(x, cid, 6),
            |_| {},
        );
        if NEWS.with(|n| n.get()) > 0.0 {
            alive += 1;
        }
    }
    assert!(dead >= 20, "told dead: {dead}");
    assert!(alive >= 20, "told alive: {alive}");
}

/// W1373-F: of `runs` held people over `days` mornings, how many get home. `tweak` shapes the
/// captive and the camp.
fn got_home(tweak: impl Fn(&mut World, AgentId, u32), days: u64, runs: u32) -> (u32, u32) {
    let s = scene();
    let (mut home, mut tried) = (0, 0);
    for k in 0..runs {
        let mut w = s.w.clone();
        w.meta.seed = 7000 + k as u64;
        tweak(&mut w, s.captive, s.site);
        for d in 0..days {
            w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
        }
        let back = w.agents.iter().any(|a| a.id == s.captive && a.alive);
        let held = w
            .overworld
            .sites
            .iter()
            .any(|x| x.captives.iter().any(|(a, _)| *a == s.captive));
        if back {
            home += 1;
        }
        if back || !held || w.agents.iter().any(|a| a.id == s.captive) {
            tried += 1;
        }
    }
    (home, tried)
}

fn camp(w: &mut World, site: u32, people: u32) {
    let s = w.overworld.sites.iter_mut().find(|x| x.id == site).unwrap();
    s.people = people;
}

#[test]
fn a_young_man_with_nobody_there_gets_home_more_than_a_mother_whose_child_is_held_with_her() {
    let man = got_home(|w, _, site| camp(w, site, 4), 25, 300).0;
    let mother = got_home(
        |w, c, site| {
            camp(w, site, 4);
            // Her child is held at the same place.
            let kid = w.agents.iter().find(|a| a.id != c).unwrap().id;
            let at = w.meta.tick;
            if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == c) {
                a.children.push(kid);
            }
            w.overworld
                .sites
                .iter_mut()
                .find(|x| x.id == site)
                .unwrap()
                .captives
                .push((kid, at));
        },
        25,
        300,
    )
    .0;
    assert!(man > mother + 5, "young man {man} against mother {mother}");
    assert!(man > 0, "some do get home");
}

#[test]
fn a_closely_guarded_camp_loses_fewer_of_its_held_than_a_small_loose_one() {
    let loose = got_home(|w, _, site| camp(w, site, 3), 25, 300).0;
    let guarded = got_home(|w, _, site| camp(w, site, 80), 25, 300).0;
    assert!(
        loose > guarded + 3,
        "loose {loose} against guarded {guarded}"
    );
}

#[test]
fn someone_who_gets_home_brings_first_hand_word_of_those_still_held_and_is_not_trusted_at_first() {
    let s = scene();
    for k in 0..2000u32 {
        let mut w = s.w.clone();
        w.meta.seed = 11000 + k as u64;
        camp(&mut w, s.site, 3);
        let kid = w.agents.iter().find(|a| a.id != s.captive).unwrap().id;
        // The partner held them dear and knows them well.
        let at = w.meta.tick;
        w.overworld
            .sites
            .iter_mut()
            .find(|x| x.id == s.site)
            .unwrap()
            .captives
            .push((kid, at));
        for d in 0..20u64 {
            w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
            if w.agents.iter().any(|a| a.id == s.captive && a.alive) {
                break;
            }
        }
        if let Some(back) = w.agents.iter().find(|a| a.id == s.captive && a.alive) {
            assert!(
                back.accounts.iter().any(|x| x.of == Some(kid)
                    && x.capture
                        .as_ref()
                        .is_some_and(|c| c.direct_direction && c.news > 0.0)),
                "first-hand word of the one still held, seen alive"
            );
            let partner = w.agents.iter().find(|a| a.id == s.partner).unwrap();
            assert!(
                partner.opinion_of(s.captive) <= hf_sim::systems::society::RETURNED_LOVED + 1e-6,
                "return is not trust"
            );
            return;
        }
    }
    panic!("nobody got home");
}

/// W1373-G: of `runs` held people over `days` mornings, how many are taken in. `since_days` ago
/// they were carried off; `child` makes the captive a small child.
fn taken_in(
    host: impl Fn(&mut hf_sim::expedition::Site),
    child: bool,
    since_days: u64,
    runs: u32,
) -> u32 {
    let s = scene();
    let mut n = 0;
    for k in 0..runs {
        let mut w = s.w.clone();
        w.meta.seed = 15000 + k as u64;
        let now = (30 + since_days) * TICKS_PER_DAY;
        {
            let st = w
                .overworld
                .sites
                .iter_mut()
                .find(|x| x.id == s.site)
                .unwrap();
            host(st);
            for c in st.captives.iter_mut() {
                c.1 = 30 * TICKS_PER_DAY;
            }
        }
        if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == s.captive) {
            if child {
                a.born = (now as i64) - 2 * hf_sim::time::TICKS_PER_DAY as i64 * 20;
            } else {
                a.born = (now as i64) - 30 * 20 * hf_sim::time::TICKS_PER_DAY as i64;
            }
        }
        for d in 0..10u64 {
            w.meta.tick = now + d * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::taken_in_daily(&mut w);
        }
        let st = w.overworld.sites.iter().find(|x| x.id == s.site).unwrap();
        if st.captives.iter().all(|(a, _)| *a != s.captive) {
            n += 1;
        }
    }
    n
}

#[test]
fn a_child_is_taken_in_sooner_than_a_grown_person() {
    let host = |s: &mut hf_sim::expedition::Site| {
        s.people = 6;
        s.food = 4000.0;
    };
    let child = taken_in(host, true, 200, 300);
    let grown = taken_in(host, false, 200, 300);
    assert!(child > grown + 5, "child {child} against grown {grown}");
}

#[test]
fn a_short_handed_fed_camp_takes_in_more_than_a_full_hungry_one_and_the_long_held_more_than_the_new(
) {
    let short = |s: &mut hf_sim::expedition::Site| {
        s.people = 5;
        s.food = 4000.0;
    };
    let full = |s: &mut hf_sim::expedition::Site| {
        s.people = 60;
        s.food = 0.0;
    };
    assert!(
        taken_in(short, true, 300, 300) > taken_in(full, true, 300, 300) + 5,
        "short-handed and fed against full and hungry"
    );
    assert!(
        taken_in(short, true, 300, 300) > taken_in(short, true, 7, 300) + 5,
        "long held against newly held"
    );
}

#[test]
fn a_runaway_spends_the_days_of_the_road_before_they_are_home() {
    let site_days = |w: &mut World, _c: AgentId, site: u32| {
        let s = w.overworld.sites.iter_mut().find(|x| x.id == site).unwrap();
        s.people = 3;
        s.days = 6;
    };
    // Mornings are one apart: the first morning sets out, the last of five is still short of six.
    let (early, _) = got_home(site_days, 5, 300);
    let (late, _) = got_home(site_days, 25, 300);
    assert_eq!(early, 0, "nobody is home before the road is walked");
    assert!(late > 0, "control: some are home by the end");
}

fn watched(w: &mut World, site: u32, watch: f32) {
    let s = w.overworld.sites.iter_mut().find(|x| x.id == site).unwrap();
    s.people = 3;
    s.watch = watch;
}

#[test]
fn a_camp_that_just_lost_somebody_keeps_those_it_holds_in_more_than_one_that_did_not() {
    // One morning: how many of the held set out.
    let set_out = |watch: f32| {
        let s = scene();
        let mut n = 0;
        for k in 0..3000u64 {
            let mut w = s.w.clone();
            w.meta.seed = 7000 + k;
            watched(&mut w, s.site, watch);
            w.meta.tick = 30 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
            let site = w.overworld.sites.iter().find(|x| x.id == s.site).unwrap();
            if !site.runners.is_empty() || w.agents.iter().any(|a| a.id == s.captive) {
                n += 1;
            }
        }
        n
    };
    let (calm, burnt) = (set_out(0.0), set_out(8.0));
    assert!(
        calm > 20,
        "control: some try when the camp is calm ({calm})"
    );
    assert!(
        calm as f32 > burnt as f32 * 1.1,
        "calm camp {calm} vs watchful {burnt}"
    );
}

#[test]
fn a_big_camp_that_loses_somebody_watches_harder_than_a_small_one() {
    let after = |people: u32| {
        let s = scene();
        let mut w = s.w.clone();
        let si = w
            .overworld
            .sites
            .iter()
            .position(|x| x.id == s.site)
            .unwrap();
        w.overworld.sites[si].people = people;
        w.overworld.sites[si].watch = 0.0;
        w.overworld.sites[si].runners.push((s.captive, 0));
        w.meta.tick = 31 * TICKS_PER_DAY;
        for k in 0..60 {
            let mut w2 = w.clone();
            w2.meta.seed = 9000 + k;
            hf_sim::systems::captive_rescue::slip_away_daily(&mut w2);
            if w2.agents.iter().any(|a| a.id == s.captive && a.alive) {
                return w2.overworld.sites[si].watch;
            }
        }
        0.0
    };
    let (small, big) = (after(2), after(40));
    assert!(big > small, "big {big} vs small {small}");
}

#[test]
fn watchfulness_eases_off_faster_when_few_are_left_to_watch() {
    let mut w = scene().w.clone();
    for s in w.overworld.sites.iter_mut() {
        s.watch = 1.0;
        s.runners.clear();
    }
    let id = scene().site;
    let ix = w.overworld.sites.iter().position(|x| x.id == id).unwrap();
    let many = {
        let mut w = w.clone();
        let c = w.overworld.sites[ix].captives[0];
        w.overworld.sites[ix].captives = vec![c; 5];
        hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
        w.overworld.sites[ix].watch
    };
    let one = {
        let mut w = w.clone();
        w.overworld.sites[ix].captives.truncate(1);
        hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
        w.overworld.sites[ix].watch
    };
    assert!(one < many, "one left {one} vs five {many}");
}

/// W1373-I: the first person of a few hundred who gets home, with how far each axis of their
/// core moved from where it stood.
fn changed_by_keeping(
    tweak: impl Fn(&mut World, AgentId, u32),
    days: u64,
) -> Option<(f32, f32, f32, f32, Vec<f32>)> {
    use hf_sim::mind::Dispositions;
    let s = scene();
    for k in 0..800u32 {
        let mut w = s.w.clone();
        w.meta.seed = 7000 + k as u64;
        let ci = w
            .overworld
            .away
            .iter()
            .position(|a| a.id == s.captive)
            .unwrap();
        w.overworld.away[ci].dispositions = Some(Dispositions::default());
        tweak(&mut w, s.captive, s.site);
        for d in 0..days {
            w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
        }
        if let Some(a) = w.agents.iter().find(|a| a.id == s.captive && a.alive) {
            let (b, n) = (Dispositions::default(), a.dispositions.unwrap());
            return Some((
                n.caution - b.caution,
                n.warmth - b.warmth,
                n.independence - b.independence,
                n.sociability - b.sociability,
                a.core_shifts.iter().map(|c| c.total).collect(),
            ));
        }
    }
    None
}

fn held_for(w: &mut World, c: AgentId, site: u32, weeks: u64, worn: f32) {
    let s = w.overworld.sites.iter_mut().find(|x| x.id == site).unwrap();
    s.people = 3;
    s.days = 6;
    for (x, t) in s.captives.iter_mut() {
        if *x == c {
            *t =
                (30 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR).saturating_sub(weeks * 7 * TICKS_PER_DAY);
        }
    }
    if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == c) {
        a.needs.hunger = 1.0 - worn;
        a.needs.rest = 1.0;
    }
}

#[test]
fn somebody_held_long_and_worn_comes_home_warier_and_more_reserved_than_one_held_briefly() {
    let long = changed_by_keeping(|w, c, s| held_for(w, c, s, 20, 0.6), 30).expect("gets home");
    let brief = changed_by_keeping(|w, c, s| held_for(w, c, s, 1, 0.0), 30).expect("gets home");
    assert!(
        long.0 > brief.0,
        "warier: long {:?} brief {:?}",
        long,
        brief
    );
    assert!(
        long.1 < brief.1,
        "more reserved: long {:?} brief {:?}",
        long,
        brief
    );
    assert!(
        long.0 > 0.0 && long.2 > 0.0,
        "got out alone: leans on themselves"
    );
}

#[test]
fn nobody_comes_home_changed_by_more_than_the_cap_however_long_they_were_held() {
    let r = changed_by_keeping(|w, c, s| held_for(w, c, s, 400, 0.4), 40).expect("gets home");
    let cap = hf_sim::mind::core_shift::CAP + 0.001;
    assert!(r.0 > 0.0, "control: they did change: {r:?}");
    assert!(r.0.abs() <= cap && r.1.abs() <= cap && r.2.abs() <= cap && r.3.abs() <= cap);
}

/// W1373-K: of `runs` mornings, how many times the captive marries in.
fn marries(tweak: impl Fn(&mut World, AgentId, u32), runs: u64) -> u32 {
    let s = scene();
    let mut n = 0;
    for k in 0..runs {
        let mut w = s.w.clone();
        w.meta.seed = 7000 + k;
        tweak(&mut w, s.captive, s.site);
        w.meta.tick = 30 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        hf_sim::systems::captive_rescue::married_in_daily(&mut w);
        let site = w.overworld.sites.iter().find(|x| x.id == s.site).unwrap();
        if site.members.iter().any(|m| m.spouse == Some(s.captive)) {
            n += 1;
        }
    }
    n
}

fn wed_scene(w: &mut World, c: AgentId, site: u32, weeks: u64, partner_home: bool) {
    held_for(w, c, site, weeks, 0.4);
    if !partner_home {
        if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == c) {
            a.partner = None;
        }
    }
}

#[test]
fn somebody_held_long_marries_in_more_than_somebody_held_a_few_days() {
    let long = marries(|w, c, s| wed_scene(w, c, s, 30, false), 3000);
    let brief = marries(|w, c, s| wed_scene(w, c, s, 0, false), 3000);
    assert!(long > 20, "control: some do ({long})");
    assert!(
        long as f32 > brief as f32 * 1.5,
        "long {long} vs brief {brief}"
    );
}

#[test]
fn a_husband_or_wife_at_home_holds_somebody_back_from_marrying_in() {
    let free = marries(|w, c, s| wed_scene(w, c, s, 30, false), 3000);
    let wed = marries(|w, c, s| wed_scene(w, c, s, 30, true), 3000);
    assert!(
        free as f32 > wed as f32 * 1.5,
        "no partner {free} vs partner at home {wed}"
    );
}

#[test]
fn a_camp_with_hands_to_spare_takes_in_a_spouse_less_than_a_short_handed_one() {
    let at = |people: u32| {
        marries(
            move |w, c, s| {
                wed_scene(w, c, s, 30, false);
                w.overworld
                    .sites
                    .iter_mut()
                    .find(|x| x.id == s)
                    .unwrap()
                    .people = people;
            },
            3000,
        )
    };
    let (few, many) = (at(3), at(40));
    assert!(few as f32 > many as f32 * 1.5, "few {few} vs many {many}");
}

#[test]
fn a_friendly_place_that_married_the_captive_in_tells_it_and_one_that_did_not_does_not() {
    let s = scene();
    let cid = s.w.communities[0].id;
    let (mut wed, mut not) = (0, 0);
    for k in 0..120u64 {
        asked_once(
            &s,
            k,
            12,
            true,
            |x| {
                trades_with_territory(x, cid, 6);
                x.word.iter_mut().for_each(|w| w.wed = true);
            },
            |_| {},
        );
        if WED.with(|n| n.get()) > 0.0 {
            wed += 1;
        }
        asked_once(
            &s,
            k,
            12,
            true,
            |x| trades_with_territory(x, cid, 6),
            |_| {},
        );
        if WED.with(|n| n.get()) > 0.0 {
            not += 1;
        }
    }
    assert!(wed >= 20, "told she married: {wed}");
    assert_eq!(not, 0, "told when nobody married: {not}");
}

#[test]
fn kin_told_the_captive_married_in_go_less_to_fetch_them_than_kin_told_nothing() {
    let going = |wed: f32| {
        let s = scene();
        let n = goers(&s, 300, |w| {
            for a in &mut w.agents {
                for clue in a.accounts.iter_mut().filter_map(|x| x.capture.as_mut()) {
                    clue.wed = wed;
                }
            }
        });
        n.get(&s.partner).copied().unwrap_or(0)
    };
    let (none, told) = (going(0.0), going(1.0));
    assert!(none > 20, "control: some go ({none})");
    assert!(
        none as f32 > told as f32 * 1.2,
        "told nothing {none} vs told wed {told}"
    );
}

/// W1373-O: the captive has married into the camp; a party that came for them arrives.
fn married_host(people: u32) -> impl Fn(&mut hf_sim::expedition::Site) {
    move |s| {
        let captive = scene().captive;
        s.captives.clear();
        s.people = people;
        s.members = vec![hf_sim::camp_members::Member {
            age: 30,
            female: false,
            parent: None,
            temper: 0.5,
            want: hf_sim::camp_members::Want::Hands,
            spouse: Some(captive),
        }];
    }
}

#[test]
fn a_party_that_comes_for_somebody_who_married_in_finds_them_and_they_choose() {
    let (freed, _) = at_camp(married_host(3), 4, 200);
    assert!(freed > 10, "some go with the party that came: {freed}");
    assert!(freed < 190, "some stay where they are married: {freed}");
}

#[test]
fn somebody_married_into_a_big_camp_stays_more_than_one_married_into_a_small_one() {
    let (small, _) = at_camp(married_host(3), 4, 300);
    let (big, _) = at_camp(married_host(60), 4, 300);
    assert!(
        small as f32 > big as f32 * 1.3,
        "small {small} vs big {big}"
    );
}

/// W1373-P: of `runs` worlds, after `mornings` mornings long after the taking, how many of the
/// partner and of the friend have let go.
fn let_go_counts(mornings: u64, runs: u64) -> (u32, u32) {
    let s = scene();
    let (mut partner, mut friend) = (0, 0);
    for k in 0..runs {
        let mut w = s.w.clone();
        w.meta.seed = 7000 + k;
        for d in 0..mornings {
            w.meta.tick = (230 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::let_go_daily(&mut w);
        }
        let gone = |id: AgentId| {
            w.agents.iter().find(|a| a.id == id).is_some_and(|a| {
                a.accounts
                    .iter()
                    .filter_map(|x| x.capture.as_ref())
                    .any(|c| c.let_go)
            })
        };
        let friend_id = w
            .agents
            .iter()
            .find(|a| {
                a.id != s.partner
                    && a.id != s.captive
                    && a.accounts.iter().any(|x| x.capture.is_some())
            })
            .map(|a| a.id);
        partner += u32::from(gone(s.partner));
        friend += u32::from(friend_id.is_some_and(gone));
    }
    (partner, friend)
}

#[test]
fn a_friend_lets_go_of_hope_of_the_captive_before_their_partner_does() {
    let (partner, friend) = let_go_counts(20, 300);
    assert!(friend > 20, "control: some let go ({friend})");
    assert!(
        friend as f32 > partner as f32 * 1.1,
        "friend {friend} vs partner {partner}"
    );
}

#[test]
fn nobody_lets_go_of_hope_within_a_day_of_the_taking() {
    let s = scene();
    let mut w = s.w.clone();
    hf_sim::systems::captive_rescue::let_go_daily(&mut w);
    assert!(!w
        .agents
        .iter()
        .flat_map(|a| a.accounts.iter())
        .filter_map(|x| x.capture.as_ref())
        .any(|c| c.let_go));
}

#[test]
fn somebody_who_has_let_go_of_hope_does_not_go_to_fetch_the_captive() {
    let going = |let_go: bool| {
        let s = scene();
        let n = goers(&s, 300, |w| {
            for a in &mut w.agents {
                for clue in a.accounts.iter_mut().filter_map(|x| x.capture.as_mut()) {
                    clue.let_go = let_go;
                }
            }
        });
        n.get(&s.partner).copied().unwrap_or(0)
    };
    let (hope, gone) = (going(false), going(true));
    assert!(hope > 20, "control: some go ({hope})");
    assert!(
        hope as f32 > gone as f32 * 3.0,
        "hope {hope} vs let go {gone}"
    );
}

// ---- What the camp does and what people at home and on the road can know, through the calls the
// game itself makes ----

fn holding(w: &mut World, site: u32) -> &mut hf_sim::expedition::Site {
    w.overworld.sites.iter_mut().find(|x| x.id == site).unwrap()
}

#[test]
fn a_captive_whose_partner_is_held_beside_them_marries_in_no_more_than_one_whose_partner_is_home() {
    let beside = |w: &mut World, c: AgentId, site: u32| {
        wed_scene(w, c, site, 30, true);
        let p = w
            .overworld
            .away
            .iter()
            .find(|a| a.id == c)
            .and_then(|a| a.partner)
            .unwrap();
        let i = w.agents.iter().position(|a| a.id == p).unwrap();
        let a = w.agents.remove(i);
        w.overworld.away.push(a);
        let st = holding(w, site);
        let since = st.captives.iter().find(|(x, _)| *x == c).unwrap().1;
        st.captives.push((p, since));
    };
    let single = marries(|w, c, s| wed_scene(w, c, s, 30, false), 3000);
    let home = marries(|w, c, s| wed_scene(w, c, s, 30, true), 3000);
    let held = marries(beside, 3000);
    assert!(single > 20, "control: some do ({single})");
    assert!(
        held <= home,
        "beside them {held}, at home {home}, single {single}"
    );
}

#[test]
fn nobody_under_eighteen_marries_in_and_no_member_under_eighteen_is_married() {
    let aged = |years: u64, member: u8| {
        marries(
            move |w, c, site| {
                wed_scene(w, c, site, 30, false);
                let now = 30 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
                if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == c) {
                    let year =
                        (hf_sim::time::TICKS_PER_YEAR as f64 / w.meta.life_speed as f64) as i64;
                    a.born = now as i64 - year * years as i64 - year / 2;
                    assert_eq!(a.age_years(now), years);
                }
                holding(w, site).members = vec![hf_sim::camp_members::Member {
                    age: member,
                    female: false,
                    parent: None,
                    temper: 0.5,
                    want: hf_sim::camp_members::Want::Hands,
                    spouse: None,
                }];
            },
            3000,
        )
    };
    let grown = aged(18, 18);
    assert!(grown > 20, "control: at eighteen some do ({grown})");
    assert_eq!(aged(17, 30), 0, "a captive of seventeen");
    assert_eq!(aged(30, 17), 0, "a member of seventeen");
}

/// The partner is on the road with a party that has just come to a place, and the day is played.
fn a_day_at(
    s: &Scene,
    k: u64,
    purpose: Purpose,
    rations: u32,
    tweak: impl Fn(&mut World),
) -> World {
    let mut w = s.w.clone();
    tweak(&mut w);
    let i = w.agents.iter().position(|a| a.id == s.partner).unwrap();
    let mut a = w.agents.remove(i);
    a.caravan = Some(5000);
    w.overworld.away.push(a);
    w.overworld.caravans.push(Caravan {
        id: 5000,
        community: w.communities[0].id,
        members: vec![s.partner],
        purpose,
        cargo: Vec::new(),
        materials: Default::default(),
        qualities: Default::default(),
        rations,
        hungry_days: 0,
        lost: 0,
        state: CaravanState::AtSite { day: 0 },
        formed: 0,
        departed: 0,
        depart_tile: TilePos::new(5, 30, 2),
        finished: 0,
        log: Vec::new(),
    });
    w.meta.tick = (30 + k) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    hf_sim::systems::expedition::step(&mut w);
    w
}

/// The captive has slipped away and is walking home.
fn on_the_road_home(s: &Scene, w: &mut World) {
    let long = w.meta.tick + 900 * TICKS_PER_DAY;
    holding(w, s.site).runners.push((s.captive, long));
}

#[test]
fn nothing_at_the_camp_happens_to_somebody_who_is_walking_home() {
    let s = scene();
    let changed = |running: bool| {
        let mut n = [0u32; 4];
        for k in 0..150u64 {
            for (what, count) in n.iter_mut().enumerate() {
                let mut w = s.w.clone();
                w.meta.seed = 21000 + k;
                held_for(&mut w, s.captive, s.site, 30, 1.0);
                if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == s.captive) {
                    a.partner = None;
                }
                holding(&mut w, s.site).food = if what == 0 { 0.0 } else { 300.0 };
                if running {
                    on_the_road_home(&s, &mut w);
                }
                for d in 0..30u64 {
                    w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
                    match what {
                        0 => hf_sim::systems::captive_rescue::captive_life_daily(&mut w),
                        1 => hf_sim::systems::captive_rescue::taken_in_daily(&mut w),
                        2 => hf_sim::systems::captive_rescue::married_in_daily(&mut w),
                        _ => {
                            w.meta.tick = (30 + d) * TICKS_PER_DAY;
                            hf_sim::siege::daily(&mut w);
                        }
                    }
                }
                *count += u32::from(
                    holding(&mut w, s.site)
                        .captives
                        .iter()
                        .all(|(a, _)| *a != s.captive),
                );
            }
        }
        n
    };
    let (there, away) = (changed(false), changed(true));
    assert!(
        there.iter().all(|n| *n > 5),
        "control: dies, is taken in, marries, is let go {there:?}"
    );
    assert_eq!(away, [0; 4], "dies, is taken in, marries, is let go");
}

#[test]
fn a_party_does_not_find_somebody_at_the_camp_who_is_walking_home() {
    let s = scene();
    for k in 0..60 {
        let w = a_day_at(
            &s,
            k,
            Purpose::Rescue {
                site: s.site,
                captive: s.captive,
            },
            12,
            |w| on_the_road_home(&s, w),
        );
        assert!(
            w.overworld.caravans[0]
                .log
                .iter()
                .any(|l| l.contains("was not there")),
            "{:?}",
            w.overworld.caravans[0].log
        );
    }
}

#[test]
fn a_runner_who_finds_no_way_in_waits_on_the_road() {
    let s = scene();
    let mut home = 0;
    for k in 0..200u64 {
        let mut w = s.w.clone();
        w.meta.seed = 23000 + k;
        let now = w.meta.tick;
        holding(&mut w, s.site).people = 3;
        holding(&mut w, s.site).runners.push((s.captive, now));
        w.communities.iter_mut().for_each(|c| c.dissolved = true);
        for d in 0..3u64 {
            w.meta.tick = now + d * TICKS_PER_DAY;
            hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
            assert!(
                holding(&mut w, s.site).on_the_road(s.captive),
                "back in the camp on day {d}, with no home to walk into"
            );
        }
        w.communities.iter_mut().for_each(|c| c.dissolved = false);
        w.meta.tick = now + 3 * TICKS_PER_DAY;
        hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
        home += u32::from(w.agents.iter().any(|a| a.id == s.captive && a.alive));
    }
    assert!(home > 20, "control: some come in once they can ({home})");
}

/// The word the captors' own people hold of the taking, as `siege::carry_off` leaves it.
fn own_word(s: &Scene, w: &World) -> hf_sim::expedition::RaidWord {
    let site = w.overworld.sites.iter().find(|x| x.id == s.site).unwrap();
    let at = site
        .captives
        .iter()
        .find(|(a, _)| *a == s.captive)
        .map_or(w.meta.tick, |(_, t)| *t);
    hf_sim::expedition::RaidWord {
        captive: s.captive,
        by: s.site,
        at,
        told_by: None,
        dead: false,
        wed: false,
    }
}

/// What the partner, wherever they are, holds of the taking.
fn clue_of(w: &World, who: AgentId, captive: AgentId) -> CaptureClue {
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == who)
        .unwrap()
        .accounts
        .iter()
        .filter(|x| x.of == Some(captive))
        .find_map(|x| x.capture.clone())
        .unwrap()
}

/// Of `runs` traders at a friendly place that has heard of it, what the partner among them is
/// told: a way, that the captive died, that they married.
fn a_trader_asks(s: &Scene, runs: u64, tweak: impl Fn(&mut World, u32)) -> (u32, u32, u32) {
    let cid = s.w.communities[0].id;
    let neighbour =
        s.w.overworld
            .sites
            .iter()
            .find(|x| x.id != s.site)
            .unwrap()
            .id;
    let (mut way, mut dead, mut wed) = (0, 0, 0);
    for k in 0..runs {
        let w = a_day_at(s, k, Purpose::Scout { site: neighbour }, 12, |w| {
            no_heading(w);
            let word = hf_sim::expedition::RaidWord {
                told_by: Some(s.site),
                ..own_word(s, w)
            };
            let n = holding(w, neighbour);
            n.word = vec![word];
            trades_with_territory(n, cid, 6);
            tweak(w, neighbour);
        });
        let c = clue_of(&w, s.partner, s.captive);
        way += u32::from(c.direction.is_some());
        dead += u32::from(c.news < 0.0);
        wed += u32::from(c.wed > 0.0);
    }
    (way, dead, wed)
}

#[test]
fn somebody_on_the_road_asks_the_people_they_come_to_and_is_told() {
    let s = scene();
    let (way, dead, wed) = a_trader_asks(&s, 60, |_, _| {});
    assert!(way >= 20, "told the way: {way} of 60");
    assert_eq!((dead, wed), (0, 0));
}

#[test]
fn a_traveller_gives_only_what_the_road_home_can_spare() {
    let s = scene();
    let cid = s.w.communities[0].id;
    let neighbour =
        s.w.overworld
            .sites
            .iter()
            .find(|x| x.id != s.site)
            .unwrap()
            .id;
    let mut told = 0;
    for k in 0..60 {
        // Just the meals for the five days home.
        let w = a_day_at(&s, k, Purpose::Scout { site: neighbour }, 5, |w| {
            no_heading(w);
            let word = own_word(&s, w);
            let n = holding(w, neighbour);
            n.days = 5;
            n.word = vec![hf_sim::expedition::RaidWord {
                told_by: Some(s.site),
                ..word
            }];
            trades_with_territory(n, cid, 6);
        });
        told += u32::from(clue_of(&w, s.partner, s.captive).direction.is_some());
        assert_eq!(w.overworld.caravans[0].rations, 5, "the road home's meals");
    }
    assert!(told >= 15, "control: some are told all the same ({told})");
}

/// The captive has married into the camp, as `married_in_daily` leaves it: off the held roll, on
/// the member's record, and known to the camp's own people.
fn marry_in(s: &Scene, w: &mut World) {
    let mut word = own_word(s, w);
    word.wed = true;
    let site = holding(w, s.site);
    site.captives.retain(|(a, _)| *a != s.captive);
    site.word.retain(|x| x.captive != s.captive);
    site.word.push(word);
    site.members = vec![hf_sim::camp_members::Member {
        age: 30,
        female: false,
        parent: None,
        temper: 0.5,
        want: hf_sim::camp_members::Want::Hands,
        spouse: Some(s.captive),
    }];
}

#[test]
fn a_traveller_is_told_that_the_captive_married_there_once_they_are_off_the_held_roll() {
    let s = scene();
    let (_, dead, wed) = a_trader_asks(&s, 60, |w, neighbour| {
        marry_in(&s, w);
        holding(w, neighbour)
            .word
            .iter_mut()
            .for_each(|x| x.wed = true);
    });
    assert!(wed >= 20, "told they married: {wed} of 60");
    assert_eq!(dead, 0);
}

/// The captive has died in the camp, as `captive_life_daily` leaves it: off the held roll, known
/// to the camp's own people and to nobody of theirs.
fn die_there(s: &Scene, w: &mut World) {
    let mut word = own_word(s, w);
    word.dead = true;
    let since = word.at;
    let site = holding(w, s.site);
    site.captives.retain(|(a, _)| *a != s.captive);
    site.word.retain(|x| x.captive != s.captive);
    site.word.push(word);
    site.unheard_dead.push((s.captive, since, "illness".into()));
}

/// What a neighbour has been told of it since.
fn word_of_the_dead(s: &Scene, w: &mut World) -> hf_sim::expedition::RaidWord {
    hf_sim::expedition::RaidWord {
        told_by: Some(s.site),
        ..holding(w, s.site).word.last().unwrap().clone()
    }
}

#[test]
fn a_traveller_is_told_that_the_captive_died_there() {
    let s = scene();
    let (_, dead, wed) = a_trader_asks(&s, 60, |w, neighbour| {
        die_there(&s, w);
        holding(w, neighbour)
            .word
            .iter_mut()
            .for_each(|x| x.dead = true);
    });
    assert!(dead >= 20, "told they died: {dead} of 60");
    assert_eq!(wed, 0);
}

#[test]
fn a_place_that_heard_of_the_taking_hears_later_that_they_married_or_died() {
    let s = scene();
    let (mut wed, mut dead, mut undone) = (0, 0, 0);
    for k in 0..200u64 {
        let mut w = s.w.clone();
        w.meta.tick = (30 + k) * TICKS_PER_DAY;
        let of = |w: &World, own: bool| {
            w.overworld
                .sites
                .iter()
                .position(|x| (x.id == s.site) == own)
                .unwrap()
        };
        let (a, b) = (of(&w, true), of(&w, false));
        let first = own_word(&s, &w);
        w.overworld.sites[b].word = vec![hf_sim::expedition::RaidWord {
            told_by: Some(s.site),
            ..first.clone()
        }];
        dealings_with(&mut w.overworld.sites[b], s.site, 6);
        let b_id = w.overworld.sites[b].id;
        dealings_with(&mut w.overworld.sites[a], b_id, 6);
        w.overworld.sites[a].word = vec![hf_sim::expedition::RaidWord {
            wed: k % 2 == 0,
            dead: k % 2 == 1,
            ..first
        }];
        // The old word going the other way takes nothing back.
        hf_sim::systems::captive_rescue::pass_word(&mut w, b, a);
        undone +=
            u32::from(!w.overworld.sites[a].word[0].wed && !w.overworld.sites[a].word[0].dead);
        hf_sim::systems::captive_rescue::pass_word(&mut w, a, b);
        assert_eq!(w.overworld.sites[b].word.len(), 1, "one word of one taking");
        wed += u32::from(w.overworld.sites[b].word[0].wed);
        dead += u32::from(w.overworld.sites[b].word[0].dead);
    }
    assert!(
        wed > 50 && dead > 50,
        "married {wed}, died {dead}, of 100 each"
    );
    assert_eq!(undone, 0);
}

#[test]
fn nobody_at_home_stops_searching_because_of_a_marriage_they_have_not_heard_of() {
    let s = scene();
    let held = goers(&s, 300, |_| {});
    let wed = goers(&s, 300, |w| marry_in(&s, w));
    let (held, wed) = (
        held.get(&s.partner).copied().unwrap_or(0),
        wed.get(&s.partner).copied().unwrap_or(0),
    );
    assert!(held > 20, "control: some go ({held})");
    assert_eq!(held, wed, "nothing they know of differs");
}

#[test]
fn nobody_at_home_stops_searching_because_of_a_death_they_have_not_heard_of() {
    let s = scene();
    let held = goers(&s, 300, |_| {});
    let dead = goers(&s, 300, |w| die_there(&s, w));
    let (held, dead) = (
        held.get(&s.partner).copied().unwrap_or(0),
        dead.get(&s.partner).copied().unwrap_or(0),
    );
    assert!(held > 20, "control: some go ({held})");
    assert_eq!(held, dead, "nothing they know of differs");
}

/// What shows at home that somebody has died: the partner's marriage over, hardship held of
/// them, rites due, and whether the death is on record.
fn mourned(s: &Scene, w: &World) -> (bool, usize, usize, bool) {
    use hf_sim::mind::{MemKind, Subject};
    let p = w.agents.iter().find(|a| a.id == s.partner).unwrap();
    (
        p.partner.is_none(),
        w.agents
            .iter()
            .flat_map(|a| a.memories.short.iter())
            .filter(|m| m.kind == MemKind::Hardship && m.subject == Subject::Person(s.captive))
            .count(),
        w.rites_due.iter().filter(|r| r.dead == s.captive).count(),
        w.agents.iter().any(|a| a.id == s.captive && !a.alive),
    )
}

const NOT_MOURNED: (bool, usize, usize, bool) = (false, 0, 0, false);

/// `who` has been told as firmly as `news` that the captive died.
fn told(s: &Scene, w: &mut World, who: AgentId, news: f32) {
    let now = w.meta.tick;
    for x in w
        .agents
        .iter_mut()
        .find(|a| a.id == who)
        .unwrap()
        .accounts
        .iter_mut()
        .filter(|x| x.of == Some(s.captive))
    {
        x.capture.as_mut().unwrap().hear(news, 0.0, now);
    }
}

#[test]
fn a_death_in_keeping_is_mourned_at_home_once_somebody_there_is_told_and_believes_it() {
    let s = scene();
    let mut died = 0;
    for k in 0..200u64 {
        let mut w = s.w.clone();
        w.meta.seed = 25000 + k;
        let word = own_word(&s, &w);
        let site = holding(&mut w, s.site);
        site.word = vec![word];
        site.food = 0.0;
        if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == s.captive) {
            a.needs.hunger = 0.0;
        }
        for d in 0..60u64 {
            w.meta.tick = (30 + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::captive_rescue::captive_life_daily(&mut w);
        }
        if !hf_sim::systems::captive_rescue::died_unheard(&w, s.captive) {
            continue;
        }
        died += 1;
        hf_sim::systems::captive_rescue::word_of_deaths(&mut w);
        assert_eq!(mourned(&s, &w), NOT_MOURNED, "nobody has been told");
        // Word they hardly believe leaves them missing.
        told(&s, &mut w, s.friend, -0.2);
        hf_sim::systems::captive_rescue::word_of_deaths(&mut w);
        assert_eq!(mourned(&s, &w), NOT_MOURNED, "nobody believes it");
        told(&s, &mut w, s.friend, -0.6);
        hf_sim::systems::captive_rescue::word_of_deaths(&mut w);
        assert_eq!(mourned(&s, &w), (true, 2, 1, true), "the friend knows it");
        assert!(w.overworld.away.iter().all(|a| a.id != s.captive));
        // Once is enough.
        hf_sim::systems::captive_rescue::word_of_deaths(&mut w);
        assert_eq!(mourned(&s, &w), (true, 2, 1, true));
    }
    assert!(died > 20, "control: some die there ({died})");
}

#[test]
fn somebody_lost_on_the_way_home_from_keeping_stays_missing_at_home() {
    let s = scene();
    let mut lost = 0;
    for k in 0..200u64 {
        let mut w = s.w.clone();
        w.meta.seed = 26000 + k;
        let now = w.meta.tick;
        if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == s.captive) {
            a.needs.hunger = 0.3;
        }
        holding(&mut w, s.site).runners.push((s.captive, now));
        hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
        if hf_sim::systems::captive_rescue::died_unheard(&w, s.captive) {
            lost += 1;
            hf_sim::systems::captive_rescue::word_of_deaths(&mut w);
            assert_eq!(mourned(&s, &w), NOT_MOURNED);
        }
    }
    assert!(lost > 20, "control: some are lost ({lost})");
}

#[test]
fn a_party_that_comes_for_somebody_who_has_died_there_brings_the_word_home() {
    let s = scene();
    let (mut heard, mut not) = (0, 0);
    for k in 0..60 {
        let rescue = Purpose::Rescue {
            site: s.site,
            captive: s.captive,
        };
        let mut w = a_day_at(&s, k, rescue, 12, |w| {
            die_there(&s, w);
            // An earlier party had seen them alive.
            let a = w.agents.iter_mut().chain(w.overworld.away.iter_mut());
            for a in a.filter(|a| a.id == s.partner) {
                for x in a.accounts.iter_mut().filter_map(|x| x.capture.as_mut()) {
                    x.news = 1.0;
                }
            }
        });
        let log = w.overworld.caravans[0].log.join("; ");
        let told = log.contains("had died");
        assert!(told || log.contains("was not there"), "{log}");
        for d in 1..40u64 {
            w.meta.tick = (30 + k + d) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
            hf_sim::systems::expedition::step(&mut w);
            if w.agents.iter().any(|a| a.id == s.partner) {
                break;
            }
        }
        w.meta.tick += TICKS_PER_HOUR;
        hf_sim::systems::expedition::step(&mut w);
        let known = mourned(&s, &w);
        if told {
            heard += 1;
            assert!(known.0 && known.3, "home with the word: {known:?} {log}");
        } else {
            not += 1;
            assert_eq!(known, NOT_MOURNED, "{log}");
        }
    }
    assert!(heard >= 15 && not >= 5, "told {heard}, not told {not}");
}

#[test]
fn nobody_pays_for_word_of_a_death_that_is_mourned_at_home_already() {
    let s = scene();
    let neighbour =
        s.w.overworld
            .sites
            .iter()
            .find(|x| x.id != s.site)
            .unwrap()
            .id;
    let (mut unheard, mut mourned_already) = (0, 0);
    for k in 0..60 {
        for home_knows in [false, true] {
            let w = a_day_at(&s, k, Purpose::Scout { site: neighbour }, 12, |w| {
                die_there(&s, w);
                let word = word_of_the_dead(&s, w);
                let cid = w.communities[0].id;
                let n = holding(w, neighbour);
                n.word = vec![word];
                trades_with_territory(n, cid, 6);
                if home_knows {
                    told(&s, w, s.friend, -0.9);
                    hf_sim::systems::captive_rescue::word_of_deaths(w);
                }
            });
            let gave = u32::from(w.overworld.caravans[0].rations < 12);
            if home_knows {
                mourned_already += gave;
            } else {
                unheard += gave;
            }
        }
    }
    assert!(unheard >= 15, "control: some give for word ({unheard})");
    assert_eq!(mourned_already, 0, "they know it already");
}

#[test]
fn whoever_gets_home_from_keeping_brings_word_of_those_who_died_there() {
    let s = scene();
    let other = s.stranger;
    let mut home = 0;
    for k in 0..200u64 {
        let mut w = s.w.clone();
        w.meta.seed = 27000 + k;
        let now = w.meta.tick;
        die_there(&s, &mut w);
        let i = w.agents.iter().position(|a| a.id == other).unwrap();
        let gone = w.agents.remove(i);
        w.overworld.away.push(gone);
        let site = holding(&mut w, s.site);
        site.people = 3;
        site.captives.push((other, now));
        site.runners.push((other, now));
        hf_sim::systems::captive_rescue::slip_away_daily(&mut w);
        if w.agents.iter().any(|a| a.id == other && a.alive) {
            home += 1;
            hf_sim::systems::captive_rescue::word_of_deaths(&mut w);
            assert_eq!(
                mourned(&s, &w),
                (true, 2, 1, true),
                "they know it at first hand"
            );
        }
    }
    assert!(home > 20, "control: some get home ({home})");
}

#[test]
fn a_captive_from_a_game_saved_before_places_kept_word_is_not_forgotten_at_home() {
    let mut s = scene();
    holding(&mut s.w, s.site).word.clear();
    s.w.meta.tick = 31 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    hf_sim::systems::expedition::step(&mut s.w);
    // They leave the held roll for a life there, or die there; nobody at home is told.
    holding(&mut s.w, s.site).captives.clear();
    let missed = hf_sim::systems::captive_rescue::carried_off(&s.w);
    assert!(missed.contains_key(&s.captive), "{missed:?}");
}

#[test]
fn nobody_is_relieved_of_one_captive_by_the_return_of_another() {
    use hf_sim::events::{EventKind, Severity};
    use hf_sim::mind::thoughts::ThoughtKind;
    let s = scene();
    // The partner's child was carried off too, and comes home.
    let relieved = |other: &dyn Fn(&mut World)| {
        let mut w = s.w.clone();
        let now = w.meta.tick;
        let p = w.agents.iter().position(|a| a.id == s.partner).unwrap();
        for who in [s.captive, s.stranger] {
            w.agents[p]
                .thoughts
                .add_about(ThoughtKind::Taken, Some(who), now, None);
        }
        other(&mut w);
        w.events.push(
            now,
            None,
            Severity::Major,
            EventKind::Returned {
                agent: s.stranger,
                site: "there".into(),
            },
        );
        w.last_events = std::mem::take(&mut w.events.pending);
        hf_sim::systems::strain::observe(&mut w);
        w.agents[p].thoughts.has(ThoughtKind::Relieved)
    };
    assert!(!relieved(&|_| {}), "the partner is held still");
    assert!(!relieved(&|w| die_there(&s, w)), "nor has anybody heard");
    assert!(!relieved(&|w| marry_in(&s, w)), "nor of a marriage");
    let home = relieved(&|w| {
        let p = w.agents.iter().position(|a| a.id == s.partner).unwrap();
        w.agents[p]
            .thoughts
            .drop_about(ThoughtKind::Taken, Some(s.captive));
    });
    assert!(home, "control: with nobody else to fear for they are");
}

#[test]
fn later_word_of_a_death_is_not_cancelled_by_having_heard_that_they_lived() {
    let s = scene();
    let mut clue = clue_of(&s.w, s.partner, s.captive);
    clue.hear(0.7, 0.0, 100);
    clue.hear(-0.6, 0.0, 200);
    assert!((clue.news + 0.6).abs() < 1e-6, "{}", clue.news);
    // Told in the same hour that they live and that they died, nobody knows which.
    let mut clue = clue_of(&s.w, s.partner, s.captive);
    clue.hear(0.7, 0.0, 100);
    clue.hear(-0.6, 0.0, 100);
    assert!((clue.news - 0.1).abs() < 1e-6, "{}", clue.news);
}

/// What the partner feels over thirty days about the one taken, once `change` has befallen them.
fn feels(s: &Scene, change: impl Fn(&mut World)) -> (Vec<bool>, u32) {
    use hf_sim::mind::thoughts::ThoughtKind;
    use hf_sim::mind::{MemKind, Subject};
    let mut w = s.w.clone();
    change(&mut w);
    let (mut turns, mut taken) = (Vec::new(), 0);
    for d in 31..=60u64 {
        w.meta.tick = d * TICKS_PER_DAY;
        let i = w.agents.iter().position(|a| a.id == s.partner).unwrap();
        w.agents[i].memories.short.clear();
        hf_sim::accounts::step(&mut w);
        turns.extend(
            w.agents[i]
                .memories
                .short
                .iter()
                .filter(|m| m.kind == MemKind::Company && m.subject == Subject::Person(s.captive))
                .map(|m| m.valence > 0.0),
        );
        w.meta.tick += 900;
        hf_sim::systems::strain::step(&mut w);
        let now = w.meta.tick;
        taken += u32::from(w.agents[i].thoughts.has_about(
            ThoughtKind::Taken,
            Some(s.captive),
            now,
        ));
    }
    (turns, taken)
}

#[test]
fn what_the_partner_feels_does_not_change_because_of_what_they_have_not_heard_of() {
    let s = scene();
    let held = feels(&s, |_| {});
    let wed = feels(&s, |w| marry_in(&s, w));
    let dead = feels(&s, |w| die_there(&s, w));
    assert!(
        held.0.contains(&true) && held.0.contains(&false) && held.1 == 30,
        "control: they hope and dread, and hold that the captive is taken: {held:?}"
    );
    assert_eq!(held, wed, "nothing they know of differs");
    assert_eq!(held, dead, "nor when they have died");
}

#[test]
fn nobody_goes_after_somebody_who_has_been_home_since_and_is_off_on_a_journey() {
    let s = scene();
    let n = goers(&s, 200, |w| {
        let word = own_word(&s, w);
        let now = w.meta.tick;
        let site = holding(w, s.site);
        site.captives.clear();
        site.word = vec![word];
        let a = w
            .overworld
            .away
            .iter_mut()
            .find(|a| a.id == s.captive)
            .unwrap();
        a.home_from_road = now + 1;
    });
    assert_eq!(n.len(), 0, "{n:?}");
}

/// The partner and the friend stand together at home, each with an account of the taking, and the
/// friend has heard since what became of the captive.
fn with_word(s: &Scene, news: f32, wed: f32, news_at: u64) -> (World, usize, usize) {
    let mut w = s.w.clone();
    let ix = |w: &World, id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let (p, f) = (ix(&w, s.partner), ix(&w, s.friend));
    w.agents[p].relate(s.friend, 0.8, 0.8, 0);
    let clue = w.agents[f].accounts[0].capture.as_mut().unwrap();
    (clue.news, clue.wed, clue.news_at) = (news, wed, news_at);
    (w, p, f)
}

#[test]
fn kin_who_knew_of_the_taking_are_told_what_a_traveller_heard() {
    let s = scene();
    let heard = s.w.meta.tick + 20 * TICKS_PER_DAY;
    let told = |news: f32, wed: f32, before: (f32, u64)| {
        let mut out = Vec::new();
        for k in 0..60u64 {
            let (mut w, p, f) = with_word(&s, news, wed, heard);
            let clue = w.agents[p].accounts[0].capture.as_mut().unwrap();
            (clue.news, clue.news_at) = before;
            w.meta.tick = heard + (5 + k) * TICKS_PER_DAY;
            hf_sim::accounts::on_talk(&mut w, p, f);
            if before.1 < heard {
                let own = clue_of(&w, s.friend, s.captive).news;
                assert_eq!(own, news, "the teller's own word is not told back to them");
            }
            let c = clue_of(&w, s.partner, s.captive);
            assert!(c.direct_direction, "what they saw for themselves stands");
            out.push((c.news, c.wed));
        }
        out
    };
    let n = |v: &[(f32, f32)], f: fn(&(f32, f32)) -> bool| v.iter().filter(|x| f(x)).count();
    let dead = n(&told(-0.8, 0.0, (0.0, 0)), |x| x.0 < 0.0);
    let wed = n(&told(0.8, 0.8, (0.0, 0)), |x| x.0 > 0.0 && x.1 > 0.0);
    assert!(dead > 15 && wed > 15, "told dead {dead}, wed {wed}, of 60");
    let since = n(&told(-0.8, 0.0, (0.9, heard + 1)), |x| x.0 != 0.9);
    assert_eq!(since, 0, "older word does not undo later word");
}

#[test]
fn nobody_gives_up_hope_because_the_teller_has() {
    let s = scene();
    let mut told = 0;
    for k in 0..60u64 {
        let (mut w, _, f) = with_word(&s, 0.0, 0.0, 0);
        w.agents[f].accounts[0].capture.as_mut().unwrap().let_go = true;
        let i = w.agents.iter().position(|a| a.id == s.stranger).unwrap();
        w.meta.tick += k * TICKS_PER_DAY;
        hf_sim::accounts::on_talk(&mut w, i, f);
        if let Some(c) = w.agents[i].accounts.iter().find_map(|x| x.capture.as_ref()) {
            told += 1;
            assert!(!c.let_go, "their hope is their own");
        }
    }
    assert!(told > 15, "control: some are told ({told} of 60)");
}

#[test]
fn a_party_that_finds_them_married_and_staying_goes_home_knowing_it() {
    let s = scene();
    let (mut stayed, mut knew) = (0, 0);
    for k in 0..60 {
        let w = a_day_at(
            &s,
            k,
            Purpose::Rescue {
                site: s.site,
                captive: s.captive,
            },
            4,
            |w| {
                marry_in(&s, w);
                holding(w, s.site).people = 40;
            },
        );
        if w.overworld.caravans[0]
            .log
            .iter()
            .any(|l| l.contains("chose to stay"))
        {
            stayed += 1;
            let c = clue_of(&w, s.partner, s.captive);
            knew += u32::from(c.wed >= 1.0 && c.news >= 1.0);
        }
    }
    assert!(stayed > 20, "control: some stay ({stayed})");
    assert_eq!(knew, stayed, "whoever saw it knows it");
}

#[test]
fn a_party_finds_somebody_who_was_taken_in_and_lives_there() {
    let s = scene();
    let (mut met, mut missed) = (0, 0);
    for k in 0..60 {
        let w = a_day_at(
            &s,
            k,
            Purpose::Rescue {
                site: s.site,
                captive: s.captive,
            },
            4,
            |w| {
                let word = own_word(&s, w);
                let st = holding(w, s.site);
                st.captives.clear();
                st.word = vec![word];
            },
        );
        let log = w.overworld.caravans[0].log.join("; ");
        if log.contains("was not there") {
            missed += 1;
        } else {
            met += 1;
        }
    }
    assert_eq!((met, missed), (60, 0), "they live there and are seen");
}

#[test]
fn kin_told_of_the_marriage_as_word_of_it_comes_go_less_than_kin_told_nothing() {
    let s = scene();
    // Whoever says that they married there says that they live (`ask_at`).
    let going = |said: f32| {
        let n = goers(&s, 400, |w| {
            for a in &mut w.agents {
                for clue in a.accounts.iter_mut().filter_map(|x| x.capture.as_mut()) {
                    (clue.news, clue.wed) = (said, said);
                }
            }
        });
        n.get(&s.partner).copied().unwrap_or(0)
    };
    let (none, told) = (going(0.0), going(0.8));
    assert!(none > 40, "control: some go ({none})");
    assert!(
        none as f32 > told as f32 * 1.2,
        "told nothing {none} against told of the marriage {told}"
    );
}

/// A camp's food runs on below nothing, down to eight days' eating a head, as its hungry days
/// add up. With thirty people there, this far below at each step.
const BELOW_NOTHING: [f32; 4] = [-30.0, -87.0, -93.0, -180.0];

fn thirty_with(food: f32) -> impl Fn(&mut hf_sim::expedition::Site) {
    move |s| {
        s.people = 30;
        s.food = food;
    }
}

#[test]
fn somebody_held_by_a_starving_camp_is_in_no_more_danger_than_with_an_empty_store() {
    let empty = died_in_keeping(thirty_with(0.0), 0.8, 10, 100);
    assert!(empty < 20, "ten days with an empty store: {empty} of 100");
    for food in BELOW_NOTHING {
        let dead = died_in_keeping(thirty_with(food), 0.8, 10, 100);
        assert_eq!(dead, empty, "food {food}: {dead} dead of 100");
    }
}

#[test]
fn a_starving_camp_is_no_keener_to_take_somebody_in_than_one_with_an_empty_store() {
    let empty = taken_in(thirty_with(0.0), true, 300, 100);
    for food in BELOW_NOTHING {
        let n = taken_in(thirty_with(food), true, 300, 100);
        assert_eq!(n, empty, "food {food}: {n} taken in of 100");
    }
    let plenty = taken_in(thirty_with(4000.0), true, 300, 100);
    assert!(plenty > empty, "{plenty} with plenty, {empty} with nothing");
}

#[test]
fn a_party_deals_with_a_starving_camp_as_with_one_whose_store_is_empty() {
    let empty = at_camp(thirty_with(0.0), 6, 200);
    for food in BELOW_NOTHING {
        let got = at_camp(thirty_with(food), 6, 200);
        assert_eq!(got, empty, "food {food}: freed and turned for home");
    }
}
