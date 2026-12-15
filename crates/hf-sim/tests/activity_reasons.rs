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
fn a_walk_with_no_way_reads_waiting_for_a_way() {
    use hf_sim::{
        agents::Species,
        mind::Stay,
        systems::decide,
        world::{gen::GenParams, Material, Tile},
        World,
    };
    let mut w = World::generate(243, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let p = TilePos::new(20, 20, 2);
    let to = p.offset(6, 0, 0);
    let id = w.spawn_agent(Species::Person, p);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let walk = Activity::Going {
        to,
        then: Box::new(Activity::Idle),
    };
    w.ensure_nav();
    let mut open = w.clone();
    decide::commit(&mut open, i, walk.clone());
    assert_eq!(open.agents[i].activity, walk);
    assert!(!open.agents[i].path.is_empty());

    for x in -1..=1 {
        for y in -1..=1 {
            if (x, y) != (0, 0) {
                w.grid
                    .set(p.offset(x, y, 0), Tile::solid(Material::STONE_BLOCK));
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    assert!(hf_sim::par::path_between(&w, p, to).is_none());
    for next in [walk, Activity::Wandering { to }] {
        let mut trial = w.clone();
        decide::commit(&mut trial, i, next);
        let a = &trial.agents[i];
        assert_eq!(a.pos, p);
        assert!(a.path.is_empty());
        assert_eq!(
            a.activity,
            Activity::Staying {
                ticks_left: 40,
                why: Stay::NoWayThrough,
            }
        );
        assert_eq!(a.activity.describe(), "waiting for a way through");
    }
}
