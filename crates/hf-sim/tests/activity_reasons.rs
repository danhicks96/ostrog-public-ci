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
        assert!(a.interruptible_rest());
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
        assert!(walking.interruptible_rest());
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
fn a_dazed_person_is_not_called_to_an_observance() {
    use hf_sim::{
        events::EventKind,
        items::ItemKind,
        mind::{feelings::FeelingKind, Stay},
        observances,
        systems::{act, strain},
        time::{TICKS_PER_DAY, TICKS_PER_HOUR},
        world::gen::GenParams,
        World,
    };
    let mut w = World::generate(9000, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.rebuild_caches();
    let ids = w.found_party(3);
    let home = w.communities[0].home;
    w.drop_item(ItemKind::Meal, 120, home.offset(2, -2, 0));
    w.meta.tick = w.meta.epoch + 5 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR + 900;
    w.rebuild_caches();
    for (n, id) in ids.iter().enumerate() {
        let p = w.grid.surface(home.x + 5 + n as i32, home.y);
        let a = w.agents.iter_mut().find(|a| a.id == *id).unwrap();
        a.pos = p;
        a.from = p;
        a.activity = Activity::Idle;
        a.stress = 0.0;
        a.needs.hunger = 0.95;
        a.needs.rest = 0.95;
        a.needs.thirst = 0.95;
    }
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let j = w.agents.iter().position(|a| a.id == ids[1]).unwrap();
    let a = &mut w.agents[i];
    a.stress = 1.0;
    a.last_break = 0;
    a.thoughts.list.clear();
    a.feelings.list.clear();
    a.feelings
        .feel(FeelingKind::Grief, Some(ids[2]), 0.8, w.meta.tick, None);
    w.ensure_nav();
    strain::step(&mut w);
    assert!(w.events.pending.iter().any(
        |e| matches!(&e.kind, EventKind::Broke {agent,kind,..} if *agent==ids[0] && kind=="a daze")
    ));
    for _ in 0..300 {
        act::step(&mut w);
        w.meta.tick += 1;
    }
    let before = w.agents[i].activity.clone();
    observances::step(&mut w);
    assert!(matches!(w.agents[j].activity, Activity::Going { .. }));
    assert_eq!(w.agents[i].activity, before);
    assert!(matches!(
        before,
        Activity::Staying {
            why: Stay::Dazed,
            ..
        }
    ));
    assert!(!before.is_free());
    assert!(w.agents[i].path.is_empty());
}

#[test]
fn a_person_can_leave_to_drink_without_being_free_for_an_invitation() {
    use hf_sim::{
        mind::{Known, Stay},
        structures::StructureKind,
        systems::decide,
        time::TICKS_PER_HOUR,
        world::{gen::GenParams, Material},
        World,
    };

    let mut base = World::generate(5101, GenParams::small());
    base.flatten(2, 2, 60, 60, 1);
    base.plants.clear();
    base.agents.clear();
    base.structures.clear();
    base.items.clear();
    base.meta.tick = 10 * TICKS_PER_HOUR;
    base.meta.founding_site = TilePos::new(30, 30, 2);
    base.rebuild_caches();
    let me = base.found_party(1)[0];
    base.meta.autoplan = false;
    let well = base.grid.surface(30, 27);
    base.place_structure(StructureKind::Well, well, Material::GRANITE, true);
    let s = base.structures.last().unwrap().id;
    let i = base.agents.iter().position(|a| a.id == me).unwrap();
    let now = base.tick();
    let a = &mut base.agents[i];
    a.pos = TilePos::new(30, 30, 2);
    a.from = a.pos;
    a.activity_ticks = decide::RETHINK_TICKS + 1;
    a.needs.hunger = 0.8;
    a.needs.thirst = 0.04;
    a.needs.rest = 0.90;
    a.needs.warmth = 1.;
    a.knowledge
        .note(Known::Structure(s), well, now, StructureKind::Well as u16);
    base.ensure_nav();
    for why in [
        Stay::Dazed,
        Stay::Withdrawn,
        Stay::AtObservance,
        Stay::AtMeeting,
        Stay::Praying,
    ] {
        let mut w = base.clone();
        let stay = Activity::Staying {
            why,
            ticks_left: 999,
        };
        w.agents[i].activity = stay.clone();
        assert!(!stay.is_free());
        // The same pause with no pressing need stays in place.
        let mut content = w.clone();
        content.agents[i].needs.thirst = 0.8;
        decide::step(&mut content);
        assert_eq!(content.agents[i].activity.name(), stay.name());
        // Nor does the change shorten the usual time before a rethink.
        w.agents[i].activity_ticks = decide::RETHINK_TICKS;
        decide::step(&mut w);
        assert_eq!(w.agents[i].activity.name(), stay.name());
        w.agents[i].activity_ticks += 1;
        decide::step(&mut w);
        let mut drank = false;
        for _ in 0..100 {
            w.step();
            drank |= matches!(w.agents[i].activity, Activity::Drinking { .. });
            if w.agents[i].needs.thirst > 0.9 {
                break;
            }
        }
        assert!(
            drank && w.agents[i].needs.thirst > 0.9,
            "{why:?} blocked a drink"
        );
    }
}
