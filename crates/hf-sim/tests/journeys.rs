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
