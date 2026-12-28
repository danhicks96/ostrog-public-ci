//! Which commitments a person could leave before the availability checks were
//! shared. The four columns deliberately disagree about a walk and a talk.
use hf_sim::{
    ids::{AgentId, ItemId, TilePos},
    mind::Activity,
    work::{DesignationId, Plan},
};

fn old_activities() -> impl Iterator<Item = (Activity, [bool; 4])> {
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
    [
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
    ]
    .into_iter()
}

#[test]
fn leisure_class_matches_the_old_census_for_old_variants() {
    use hf_sim::mind::{LeisureClass as L, Stay};
    for (activity, _) in old_activities() {
        let old = match &activity {
            Activity::Wandering { .. } => Some(L::Wander),
            Activity::Loitering { .. } => Some(L::Rest),
            Activity::Talking { .. } => Some(L::Talk),
            Activity::Going { then, .. } if matches!(**then, Activity::Talking { .. }) => {
                Some(L::Talk)
            }
            Activity::Idle => Some(L::Idle),
            _ => None,
        };
        assert_eq!(activity.leisure_class(), old, "{activity:?}");
    }
    let pause = |why| Activity::Staying { ticks_left: 1, why };
    assert_eq!(pause(Stay::AtHearth).leisure_class(), Some(L::Hearth));
    assert_eq!(pause(Stay::StudyingThin).leisure_class(), Some(L::Pastime));
    for why in [
        Stay::Warming,
        Stay::KeepingWatch,
        Stay::TakingCover,
        Stay::LookingAbout,
        Stay::Searching,
        Stay::Sheltering,
        Stay::NoWayThrough,
        Stay::HigherGround,
        Stay::Dazed,
        Stay::Withdrawn,
        Stay::Sulking,
        Stay::CatchingBreath,
        Stay::Confronting,
        Stay::Parleying,
        Stay::Waiting,
        Stay::AtObservance,
        Stay::AtMeeting,
        Stay::Praying,
    ] {
        assert_eq!(pause(why).leisure_class(), None, "{why:?}");
    }
}

#[test]
fn free_lists_match_the_old_hand_lists() {
    for (activity, expected) in old_activities() {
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
        (KeepingWatch, "keeping watch", true),
        (TakingCover, "taking shelter under a roof", true),
        (CoolingOff, "resting out of the heat", true),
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
    w.meta.tick = w.meta.epoch + 5 * TICKS_PER_DAY + 11 * TICKS_PER_HOUR;
    w.rebuild_caches();
    w.ensure_nav();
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

#[test]
fn goal_arrivals_name_their_reason() {
    use hf_sim::{
        intent::Purpose,
        items::ItemKind,
        mind::{knowledge::Known, Stay},
        structures::StructureKind,
        systems::{act, decide, hazards::Fire, movement},
        time::{TICKS_PER_DAY, TICKS_PER_HOUR},
        world::{gen::GenParams, Material},
        World,
    };

    for (hour, purpose, why, duration) in [
        (19, Purpose::Gather, Stay::AtHearth, 600),
        (2, Purpose::Warm, Stay::Warming, 1200),
        (19, Purpose::Flee, Stay::Sheltering, 120),
    ] {
        let mut w = World::generate(459, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        w.meta.founding_site = TilePos::new(20, 20, 2);
        w.meta.tick = 30 * TICKS_PER_DAY + hour * TICKS_PER_HOUR;
        w.rebuild_caches();
        w.policy.intentions = true;
        let ids = w.found_party(2);
        w.drop_item(ItemKind::Meal, 60, TilePos::new(22, 18, 2));
        let h = TilePos::new(20, 24, 2);
        w.place_structure(StructureKind::Hearth, h, Material::STONE_BLOCK, true);
        let sid = w.structures.last().unwrap().id;
        w.weather = hf_sim::systems::weather::current(&w);
        w.weather.temperature_c = if why == Stay::Warming { -10.0 } else { 22.0 };
        let mut people = Vec::new();
        for (j, id) in ids.iter().enumerate() {
            let i = w.agents.iter().position(|a| a.id == *id).unwrap();
            let a = &mut w.agents[i];
            // The scenes are set at 19:00 and 02:00 on the shared clock. A person who sleeps
            // early is already at dusk at 19:00, outdoors with no known bed, and so is not
            // secured to gather (OST-262). Keep the shared clock these scenes were written for.
            a.rhythm = None;
            a.pos = TilePos::new(20 + j as i32, 20, 2);
            a.from = a.pos;
            a.needs.hunger = 0.95;
            a.needs.thirst = 0.95;
            a.needs.social = 0.95;
            a.needs.rest = 0.95;
            a.needs.warmth = if why == Stay::Warming { 0.21 } else { 1.0 };
            a.activity = Activity::Idle;
            a.idle_ticks = 0;
            a.knowledge.note(
                Known::Structure(sid),
                h,
                w.meta.tick,
                StructureKind::Hearth as u16,
            );
            people.push(i);
        }
        if why == Stay::Sheltering {
            w.fires.push(Fire {
                pos: TilePos::new(18, 20, 2),
                left: 500,
                since: w.meta.tick,
            });
            // On this seed the second resident fights the fire.
            people.truncate(1);
        }
        w.ensure_nav();
        if why == Stay::AtHearth {
            assert!(people.iter().all(|&i| decide::is_secured(&w, i)));
        }
        // Check what they actually do on arrival, including the next
        // decision pass that reconciles an intention with its activity.
        for _ in 0..400 {
            w.meta.tick += 1;
            decide::step(&mut w);
            act::step(&mut w);
            movement::step(&mut w);
            people.retain(|&i| {
                let a = &w.agents[i];
                if matches!(a.activity, Activity::Idle | Activity::Going { .. }) {
                    return true;
                }
                let target = a
                    .intent
                    .active
                    .expect("the walk keeps its intention")
                    .target;
                assert_eq!(target.purpose, purpose);
                assert_eq!(a.pos, target.at);
                assert_eq!(
                    a.activity,
                    Activity::Staying {
                        ticks_left: duration,
                        why
                    }
                );
                false
            });
            if people.is_empty() {
                break;
            }
        }
        assert!(
            people.is_empty(),
            "still waiting for {purpose:?}: {people:?}"
        );
    }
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
