//! Which commitments a person could leave before the availability checks were
//! shared. The four columns deliberately disagree about a walk and a talk.
use hf_sim::{
    ids::{AgentId, ItemId, TilePos},
    mind::Activity,
    work::{DesignationId, Plan},
};

#[test]
fn free_lists_match_the_old_hand_lists() {
    use Activity::*;
    let at = TilePos::new(2, 3, 1);
    let other = AgentId(2);
    let item = ItemId(1);
    let plan = Plan {
        designation: DesignationId(4),
        steps: vec![],
        cursor: 0,
        label: String::new(),
    };
    let busy = [false; 4];
    let resting = [true; 4];
    let talk = [true, true, false, false];
    let walk = [false, false, true, true];
    let going = |then| Going {
        to: at,
        then: Box::new(then),
    };
    let pause = Loitering { ticks_left: 1 };
    let chat = Talking {
        with: other,
        ticks_left: 1,
    };
    let stroll = Wandering { to: at };
    for (activity, expected) in [
        (Idle, resting),
        (going(Idle), busy),
        (going(pause.clone()), [false, true, false, true]),
        (going(chat.clone()), [false, true, false, false]),
        (going(stroll.clone()), [false, false, false, true]),
        (going(going(pause.clone())), busy),
        (
            Eating {
                item,
                ticks_left: 1,
            },
            busy,
        ),
        (
            Foraging {
                plant: at,
                ticks_left: 1,
            },
            busy,
        ),
        (
            Sleeping {
                bed: None,
                until: 2,
            },
            busy,
        ),
        (chat, talk),
        (pause, resting),
        (stroll, walk),
        (Working { plan }, busy),
        (
            Drinking {
                ticks_left: 1,
                back: None,
                source: None,
            },
            busy,
        ),
        (Mourning { at, ticks_left: 1 }, busy),
        (Smashing { at, over: other }, busy),
        (
            Giving {
                to: other,
                item,
                tries: 0,
            },
            busy,
        ),
    ] {
        assert_eq!(
            [
                activity.is_free(),
                activity.interruptible_rest(),
                activity.is_free_to_walk_off(),
                activity.can_greet(),
            ],
            expected,
            "{activity:?}"
        );
    }
}

#[test]
fn every_stay_has_its_own_words() {
    use hf_sim::mind::Stay::*;
    use std::collections::BTreeSet;
    let mut names = BTreeSet::new();
    let mut descriptions = BTreeSet::new();
    let old = Activity::Loitering { ticks_left: 40 };
    names.insert(old.name());
    descriptions.insert(old.describe());
    for (tag, (why, words, free)) in [
        (AtHearth, "sitting at the hearth", true),
        (Warming, "warming by the fire", true),
        (Searching, "looking for someone", true),
        (LookingAbout, "looking around", true),
        (Sheltering, "sheltering from the fire", true),
        (Confronting, "confronting someone", true),
        (Parleying, "welcoming a visitor", true),
        (StudyingThin, "studying a thin place", true),
        (NoWayThrough, "waiting for a way through", true),
        (Dazed, "dazed", false),
        (Withdrawn, "keeping to themselves", false),
        (Sulking, "sulking", true),
        (CatchingBreath, "catching their breath", true),
        (AtObservance, "at an observance", false),
        (Praying, "praying", false),
        (AtMeeting, "at a meeting", false),
        (HigherGround, "waiting for the water to fall", true),
        (Waiting, "waiting", true),
    ]
    .into_iter()
    .enumerate()
    {
        let a = Activity::Staying {
            why,
            ticks_left: 40,
        };
        assert_eq!(a.describe(), words);
        assert!(names.insert(a.name()));
        assert!(descriptions.insert(a.describe()));
        assert_eq!(a.is_free(), free);
        assert_eq!(a.is_free_to_walk_off(), free);
        assert_eq!(a.interruptible_rest(), free);
        assert_eq!(a.can_greet(), free);
        let bytes = rmp_serde::to_vec_named(&a).unwrap();
        assert_eq!(rmp_serde::from_slice::<Activity>(&bytes).unwrap(), a);
        assert_eq!(
            bincode::serialize(&why).unwrap(),
            (tag as u32).to_le_bytes()
        );
        let bytes = bincode::serialize(&a).unwrap();
        assert_eq!(&bytes[..4], &13u32.to_le_bytes());
        assert_eq!(bincode::deserialize::<Activity>(&bytes).unwrap(), a);
        let walking = Activity::Going {
            to: TilePos::new(4, 4, 2),
            then: Box::new(a),
        };
        assert!(!walking.is_free());
        assert_eq!(walking.can_greet(), free);
        assert_eq!(walking.interruptible_rest(), free);
    }
    assert_eq!(
        bincode::deserialize::<Activity>(&[6, 0, 0, 0, 40, 0, 0, 0]).unwrap(),
        old
    );
}

#[test]
fn a_stay_counts_down_without_losing_its_reason() {
    use hf_sim::{mind::Stay, systems::act, World};
    let mut w = World::stage_demo(1);
    let i = w
        .agents
        .iter()
        .position(|a| a.species == hf_sim::agents::Species::Person)
        .unwrap();
    let waiting = |ticks_left| Activity::Staying {
        why: Stay::NoWayThrough,
        ticks_left,
    };
    w.agents[i].activity = waiting(2);
    act::step(&mut w);
    assert_eq!(w.agents[i].activity, waiting(1));
    act::step(&mut w);
    assert_eq!(w.agents[i].activity, Activity::Idle);
}

#[test]
fn an_observance_ring_reads_at_observance() {
    use hf_sim::{
        items::ItemKind,
        mind::Stay,
        observances,
        systems::{act, movement},
        time::{TICKS_PER_DAY, TICKS_PER_HOUR},
        world::gen::GenParams,
        World,
    };
    let mut w = World::generate(4161, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(4);
    let centre = w.communities[0].home;
    w.drop_item(ItemKind::Meal, 120, centre.offset(2, -2, 0));
    for (n, id) in ids.iter().enumerate() {
        let p = w.grid.surface(centre.x + 5 + n as i32, centre.y);
        let a = w.agents.iter_mut().find(|a| a.id == *id).unwrap();
        a.pos = p;
        a.from = p;
        a.needs.hunger = 0.95;
        a.needs.rest = 0.9;
        a.needs.thirst = 0.95;
        a.activity = Activity::Idle;
    }
    w.ensure_nav();
    w.meta.tick = w.meta.epoch + 5 * TICKS_PER_DAY + 11 * TICKS_PER_HOUR;
    observances::step(&mut w);
    let mut present = std::collections::BTreeSet::new();
    for _ in 0..300 {
        act::step(&mut w);
        movement::step(&mut w);
        for a in w.agents.iter().filter(|a| ids.contains(&a.id)) {
            if !matches!(a.activity, Activity::Going { .. }) && present.insert(a.id) {
                assert_eq!(a.pos.dist(centre), 2);
                assert_eq!(
                    a.activity,
                    Activity::Staying {
                        ticks_left: 2 * TICKS_PER_HOUR as u32,
                        why: Stay::AtObservance
                    }
                );
                assert!(!a.activity.is_free());
                assert_eq!(a.activity.describe(), "at an observance");
            }
        }
        if present.len() == ids.len() {
            break;
        }
        w.meta.tick += 1;
    }
    assert_eq!(present.len(), 4);
}

#[test]
fn society_members_reach_the_meeting_before_they_are_counted_there() {
    use hf_sim::{
        mind::Stay,
        societies::{self, Society},
        systems::{act, movement},
        world::gen::GenParams,
        World,
    };
    let mut w = World::generate(3222, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.meta.tick = 50 * hf_sim::time::TICKS_PER_YEAR + 77;
    w.societies.push(Society {
        community: w.communities[0].id,
        against: ids[0],
        members: ids[1..].to_vec(),
        formed: w.tick() - 100,
        aim: None,
        struck: false,
    });
    let at = societies::meeting_place(&w, &w.societies[0]).unwrap();
    let i = w.agents.iter().position(|a| a.id == ids[1]).unwrap();
    let turned_back = w.agents.iter().position(|a| a.id == ids[2]).unwrap();
    w.ensure_nav();
    societies::step(&mut w);
    for j in [i, turned_back] {
        assert!(matches!(w.agents[j].activity, Activity::Going { .. }));
    }
    w.agents[turned_back].path_blocked = true;
    for _ in 0..300 {
        act::step(&mut w);
        movement::step(&mut w);
        w.meta.tick += 1;
        if !matches!(
            w.agents[i].activity,
            Activity::Going { .. } | Activity::Wandering { .. }
        ) {
            break;
        }
    }
    let a = &w.agents[i];
    assert_eq!(a.pos, at);
    assert_eq!(
        a.activity,
        Activity::Staying {
            ticks_left: 20,
            why: Stay::AtMeeting
        }
    );
    assert!(!a.activity.is_free());
    assert_ne!(w.agents[turned_back].pos, at);
    assert_eq!(w.agents[turned_back].activity, Activity::Idle);
    for _ in 0..20 {
        act::step(&mut w);
        w.meta.tick += 1;
    }
    assert_eq!(w.agents[i].activity, Activity::Idle);
    assert_eq!(w.agents[i].idle_ticks, 0);
}
