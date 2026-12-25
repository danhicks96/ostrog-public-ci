//! #347: away on their own and back, still one of their community.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn a_curious_one_goes_away_alone_and_comes_back_still_theirs() {
    let mut w = World::generate(3471, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(6);
    w.meta.autoplan = false;
    w.ensure_nav();
    let cid = w.communities[0].id;
    // Everyone curious, and a peopled place they know of.
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        a.traits.list = vec![hf_sim::mind::Trait::Curious];
    }
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("a peopled place");
    s.known_by.push(cid);
    let (mut went, mut back) = (None, None);
    for d in 15..800u64 {
        w.meta.tick = d * TICKS_PER_DAY + 7 * TICKS_PER_HOUR + 23;
        w.events.pending.clear();
        hf_sim::journeys::step(&mut w);
        for e in &w.events.pending {
            match &e.kind {
                EventKind::WentAway { agent, .. } if went.is_none() => went = Some(*agent),
                EventKind::CameBack { agent, .. } if Some(*agent) == went => back = Some(*agent),
                _ => {}
            }
        }
        if let Some(who) = went {
            if back.is_none() {
                // Away: off the map, still of the community.
                if let Some(a) = w.overworld.away.iter().find(|a| a.id == who) {
                    assert_eq!(a.community, Some(cid));
                    assert!(!w.agents.iter().any(|x| x.id == who));
                }
            }
        }
        if back.is_some() {
            break;
        }
    }
    let who = went.expect("someone set out");
    assert_eq!(back, Some(who), "and came back");
    let a = w.agents.iter().find(|a| a.id == who).unwrap();
    assert_eq!(a.community, Some(cid));
    assert!(a.journey.is_none());
    let _ = ids;
}

/// A partner's sitter at the hearth greets them home from the road when they see them come
/// in, and only then (OST-275): within five minutes in plain view; with a wall between them,
/// not until the returner comes into sight. Guards against `decide::step` leaving one who sits
/// about to finish their sitting while someone dear walks in, and against the greeting being
/// read from the return itself rather than seen.
#[test]
fn partner_home_from_the_road_is_greeted() {
    use hf_sim::agents::Species;
    use hf_sim::mind::Activity;
    use hf_sim::time::TICKS_PER_MINUTE;
    use hf_sim::world::{Material, Tile};

    // Is the sitter on the way to talk with the returner, or talking with them?
    fn greeting(a: &hf_sim::agents::Agent, them: hf_sim::ids::AgentId) -> bool {
        let act = match &a.activity {
            Activity::Going { then, .. } => &**then,
            other => other,
        };
        matches!(act, Activity::Talking { with, .. } if *with == them)
    }

    // `walled`: a wall stands between the hearth and where the returner stops.
    let setup = |walled: bool| {
        let mut w = World::generate(1, GenParams::small());
        w.flatten(4, 4, 56, 56, 1);
        w.plants.clear();
        let z = 2;
        // Mid-morning, in daylight, clear of the dusk gate (#415).
        w.meta.tick = 3 * TICKS_PER_DAY + 9 * TICKS_PER_HOUR;
        // A clear day, on purpose: this test is about the homecoming greeting, not
        // the weather (#1741 made the sky part of the sight range, and the unforced
        // seed sky leaves the ten-tile greeting short).
        let clear_day = hf_sim::systems::weather::Weather {
            sky: hf_sim::systems::weather::Sky::Clear,
            daylight: 1.0,
            ..Default::default()
        };
        w.force_weather = Some(clear_day);
        w.weather = clear_day;
        let sitter = w.spawn_agent(Species::Person, TilePos::new(30, 30, z));
        let partner = w.spawn_agent(Species::Person, TilePos::new(30, 40, z));
        let other = w.spawn_agent(Species::Person, TilePos::new(32, 30, z));
        let si = w.agents.iter().position(|a| a.id == sitter).unwrap();
        let pi = w.agents.iter().position(|a| a.id == partner).unwrap();
        let oi = w.agents.iter().position(|a| a.id == other).unwrap();
        w.agents[si].partner = Some(partner);
        w.agents[pi].partner = Some(sitter);
        let now = w.meta.tick;
        // Nobody pines for company or needs anything, so only the homecoming can draw a talk.
        for i in [si, pi, oi] {
            let a = &mut w.agents[i];
            a.needs.social = 1.0;
            a.needs.hunger = 0.9;
            a.needs.rest = 1.0;
            a.needs.thirst = 1.0;
            a.needs.comfort = 1.0;
            a.needs.warmth = 1.0;
            // Sitting about for the next hour and more.
            a.activity = Activity::Loitering { ticks_left: 3000 };
        }
        // Just home from the road, catching their breath.
        w.agents[pi].home_from_road = now;
        if walled {
            for x in 20..=40 {
                w.grid
                    .set(TilePos::new(x, 35, z), Tile::solid(Material::GRANITE));
            }
        }
        (w, si, pi, oi, partner)
    };

    // In plain view, ten tiles off: the sitter goes to greet them within five minutes, and
    // one in sight who is nothing to them does not.
    let (mut w, si, _pi, oi, partner) = setup(false);
    let mut greeted = false;
    let mut said = false;
    for _ in 0..5 * TICKS_PER_MINUTE {
        w.step();
        said |= w.last_events.iter().any(|e| {
            matches!(&e.kind, EventKind::Chose { what, .. } if what.starts_with("went to greet"))
        });
        if greeting(&w.agents[si], partner) {
            greeted = true;
            break;
        }
    }
    assert!(
        greeted,
        "the sitter never went to greet their partner home in plain view"
    );
    assert!(said, "the greeting is on record");
    assert!(
        !greeting(&w.agents[oi], partner),
        "a bystander does not greet them"
    );

    // Behind a wall: half an hour with no greeting, then within five minutes of the returner
    // coming into sight.
    let (mut w, si, pi, _oi, partner) = setup(true);
    for _ in 0..30 * TICKS_PER_MINUTE {
        w.step();
        assert!(
            !greeting(&w.agents[si], partner),
            "greeted a return they could not see"
        );
    }
    let z = w.agents[pi].pos.z;
    w.agents[pi].pos = TilePos::new(38, 30, z);
    w.agents[pi].path.clear();
    w.agents[pi].activity = Activity::Loitering { ticks_left: 3000 };
    let mut greeted = false;
    for _ in 0..5 * TICKS_PER_MINUTE {
        w.step();
        if greeting(&w.agents[si], partner) {
            greeted = true;
            break;
        }
    }
    assert!(
        greeted,
        "the return was not greeted once it came into sight"
    );
}

/// OST-523: a community of six where one adult is `Solitary` and nobody else travels, and a
/// peopled place they know of. `weighed` gives the solitary one stress 0.7 and a quarrel with
/// another of the six. Returns the world, the solitary one, the one they quarrelled with, and
/// the nearest peopled place.
fn solitary_one(weighed: bool) -> (World, hf_sim::ids::AgentId, String, String) {
    use hf_sim::mind::{ThoughtKind, Trait};
    let mut w = World::generate(3471, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(6);
    w.meta.autoplan = false;
    w.ensure_nav();
    let cid = w.communities[0].id;
    let members: Vec<usize> = (0..w.agents.len())
        .filter(|&i| w.agents[i].community == Some(cid))
        .collect();
    for &i in &members {
        let a = &mut w.agents[i];
        a.traits.list.clear();
        a.stress = 0.0;
        a.thoughts.list.clear();
        a.bereaved.clear();
        a.last_break = 0;
    }
    let (me, them) = (members[0], members[1]);
    let other = w.agents[them].id;
    let other_name = w.agents[them].name.clone();
    let now = w.meta.tick;
    let a = &mut w.agents[me];
    a.traits.list = vec![Trait::Solitary];
    if weighed {
        a.stress = 0.7;
        a.thoughts
            .add_about(ThoughtKind::Quarrel, Some(other), now, None);
    }
    let who = a.id;
    for s in w.overworld.sites.iter_mut().filter(|s| s.people > 0) {
        s.known_by.push(cid);
    }
    let nearest = w
        .overworld
        .sites
        .iter()
        .filter(|s| s.people > 0)
        .min_by_key(|s| (s.days, s.id))
        .expect("a peopled place")
        .name
        .clone();
    (w, who, other_name, nearest)
}

/// Every `WentAway` of `who` over `days` forced days from day 15, as (to, why).
fn departures(w: &mut World, who: hf_sim::ids::AgentId, days: u64) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for d in 15..15 + days {
        w.meta.tick = d * TICKS_PER_DAY + 7 * TICKS_PER_HOUR + 23;
        w.events.pending.clear();
        hf_sim::journeys::step(w);
        for e in &w.events.pending {
            if let EventKind::WentAway { agent, to, why } = &e.kind {
                if *agent == who {
                    out.push((to.clone(), why.clone()));
                }
            }
        }
    }
    out
}

/// OST-523: a solitary adult with stress 0.7 and a quarrel on their mind goes off alone within
/// 60 days, to the nearest peopled place, and the record names the quarrel. Guards against
/// "to be alone a while" being drawn from a list whatever the person carries.
#[test]
fn a_solitary_one_weighed_down_goes_away_alone() {
    let (mut w, who, other, nearest) = solitary_one(true);
    let went = departures(&mut w, who, 60);
    let alone: Vec<&(String, String)> = went
        .iter()
        .filter(|(_, why)| why.starts_with("to be alone a while, after"))
        .collect();
    assert!(
        !alone.is_empty(),
        "never went off to be alone after the quarrel: {went:?}"
    );
    assert_eq!(
        alone[0].1,
        format!("to be alone a while, after quarrelling with {other}")
    );
    assert_eq!(alone[0].0, nearest, "to the nearest peopled place");
}

/// OST-523: the same solitary adult at ease (no stress, nothing on their mind) never goes off
/// to be alone in 200 days.
#[test]
fn a_contented_solitary_one_stays() {
    let (mut w, who, _, _) = solitary_one(false);
    let went = departures(&mut w, who, 200);
    assert!(
        !went
            .iter()
            .any(|(_, why)| why.starts_with("to be alone a while")),
        "went off to be alone with nothing weighing on them: {went:?}"
    );
}

/// OST-387 (#286): a keeper who sets off alone with their treasure in hand leaves it where they
/// stood, and the tick it was set down is noted, so the three-day hold against haulers runs from
/// the day they left and not from the day they first took it up. Guards against a drop path that
/// puts a storied thing on the ground without noting when.
#[test]
fn a_treasure_left_behind_by_a_lone_traveller_notes_when() {
    use hf_sim::items::{ItemKind, ItemPlace};
    let (mut w, who, _, _) = solitary_one(true);
    let at = w.agents.iter().find(|a| a.id == who).unwrap().pos;
    let ring = w.create_item(ItemKind::Jewel, 1, ItemPlace::Carried(who), 0.6, "test");
    let me = w.agents.iter().position(|a| a.id == who).unwrap();
    hf_sim::legend::made(&mut w, ring, me);
    w.items
        .iter_mut()
        .find(|it| it.id == ring)
        .unwrap()
        .story
        .as_mut()
        .unwrap()
        .cherished = true;
    let mut left = None;
    for d in 15..75u64 {
        w.meta.tick = d * TICKS_PER_DAY + 7 * TICKS_PER_HOUR + 23;
        w.events.pending.clear();
        hf_sim::journeys::step(&mut w);
        if w.events
            .pending
            .iter()
            .any(|e| matches!(&e.kind, EventKind::WentAway { agent, .. } if *agent == who))
        {
            left = Some(w.meta.tick);
            break;
        }
    }
    let left = left.expect("never went off alone");
    let it = w.items.iter().find(|it| it.id == ring).unwrap();
    assert_eq!(it.place, ItemPlace::Ground(at), "left where they stood");
    assert_eq!(
        it.story.as_ref().unwrap().set_down,
        left,
        "the tick it was set down was not noted"
    );
}
