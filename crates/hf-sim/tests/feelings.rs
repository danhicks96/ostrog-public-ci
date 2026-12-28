//! docs/design-feelings.md step 1: what is witnessed is felt, by temperament, and fades.

use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::TilePos;
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::mind::feelings::FeelingKind as F;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn party(n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(5101, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for (k, &i) in idx.iter().enumerate() {
        w.agents[i].pos = w.grid.surface(30 + k as i32, 30);
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    (w, idx)
}

fn happen(w: &mut World, at: TilePos, kind: EventKind) {
    let tick = w.meta.tick;
    let id = w.events.push(tick, Some(at), Severity::Major, kind);
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::systems::feel::observe(w);
}

#[test]
fn a_death_is_grieved_by_those_who_cared_and_not_by_others() {
    let (mut w, p) = party(4);
    let dead = w.agents[p[0]].id;
    let t = w.meta.tick;
    w.agents[p[1]].relate(dead, 0.9, 0.5, t);
    let at = w.agents[p[0]].pos;
    happen(
        &mut w,
        at,
        EventKind::Died {
            agent: dead,
            cause: "a test".into(),
        },
    );
    assert!(w.agents[p[1]].feelings.of(F::Grief) > 0.5);
    assert_eq!(w.agents[p[2]].feelings.of(F::Grief), 0.0);
}

#[test]
fn the_same_fight_angers_the_bold_and_frightens_the_rest() {
    let (mut w, p) = party(3);
    let t = w.meta.tick;
    let me = w.agents[p[0]].id;
    for _ in 0..20 {
        w.agents[p[1]]
            .beliefs
            .experience(Topic::Violence, 1.0, 1.0, Source::Person(me), t);
        w.agents[p[2]]
            .beliefs
            .experience(Topic::Violence, -1.0, 1.0, Source::Person(me), t);
    }
    let stranger = w.spawn_agent(hf_sim::agents::Species::Person, w.grid.surface(33, 30));
    let si = w.agents.iter().position(|a| a.id == stranger).unwrap();
    w.agents[si].band = Some(1);
    let at = w.agents[p[0]].pos;
    happen(&mut w, at, EventKind::Fought { a: me, b: stranger });
    assert!(w.agents[p[1]].feelings.of(F::Anger) > 0.0);
    assert!(w.agents[p[2]].feelings.of(F::Fear) > 0.0);
    assert_eq!(w.agents[p[1]].feelings.of(F::Fear), 0.0);
}

#[test]
fn feelings_fade_and_a_strong_one_is_carried_as_a_thought() {
    let (mut w, p) = party(2);
    let me = w.agents[p[0]].id;
    let t = w.meta.tick;
    w.agents[p[0]].feelings.feel(F::Fear, None, 0.9, t, None);
    w.meta.tick = (t / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 450;
    hf_sim::systems::feel::step(&mut w);
    assert!(w.agents[p[0]]
        .thoughts
        .list
        .iter()
        .any(|x| x.kind == hf_sim::mind::ThoughtKind::Afraid));
    for _ in 0..80 {
        w.meta.tick += TICKS_PER_HOUR;
        hf_sim::systems::feel::step(&mut w);
    }
    assert_eq!(w.agents[p[0]].feelings.of(F::Fear), 0.0, "faded");
    let _ = me;
}

#[test]
fn fear_passes_to_those_who_care_and_stops_at_those_who_do_not() {
    let (mut w, p) = party(3);
    let (scared, friend, foe) = (p[0], p[1], p[2]);
    let sid = w.agents[scared].id;
    let t = w.meta.tick;
    w.agents[friend].relate(sid, 0.8, 0.5, t);
    w.agents[foe].relate(sid, -0.8, 0.5, t);
    w.agents[scared].feelings.feel(F::Fear, None, 0.9, t, None);
    w.meta.tick = (t / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 450;
    hf_sim::systems::feel::step(&mut w);
    assert!(
        w.agents[friend].feelings.of(F::Fear) > 0.0,
        "a friend takes it"
    );
    assert_eq!(
        w.agents[foe].feelings.of(F::Fear),
        0.0,
        "one who dislikes them does not"
    );
}

/// What a friend four tiles south of the afraid takes at the hour: with no wall between them,
/// with a wall of stone across the way (a gap in it, if `gap`), or with the friend asleep.
fn caught_through(kind: F, wall: bool, gap: bool) -> f32 {
    let (mut w, p) = party(3);
    let (scared, friend, third) = (p[0], p[1], p[2]);
    w.agents[scared].pos = w.grid.surface(30, 30);
    w.agents[friend].pos = w.grid.surface(30, 34);
    w.agents[third].pos = w.grid.surface(50, 50);
    if wall {
        for x in 20..=40 {
            if gap && x == 30 {
                continue;
            }
            w.grid
                .set(TilePos::new(x, 32, 2), Tile::solid(Material::GRANITE));
        }
        w.rebuild_caches();
    }
    let (sid, tid) = (w.agents[scared].id, w.agents[third].id);
    let t = w.meta.tick;
    w.agents[friend].relate(sid, 0.8, 0.5, t);
    let about = (kind == F::Shame).then_some(tid);
    w.agents[scared].feelings.feel(kind, about, 0.9, t, None);
    w.meta.tick = (t / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 450;
    hf_sim::systems::feel::step(&mut w);
    w.agents[friend].feelings.of(kind)
}

#[test]
fn a_feeling_is_not_caught_through_stone_with_no_way_to_see() {
    // #1742: five tiles apart, the same community, a friend: fear and shame (about a named
    // person) were taken just the same with the friend sealed in stone.
    for kind in [F::Fear, F::Shame] {
        let open = caught_through(kind, false, false);
        let doorway = caught_through(kind, true, true);
        let sealed = caught_through(kind, true, false);
        assert!(open > 0.0, "{kind:?} passes in the open");
        assert!(
            (doorway - open).abs() < 1e-6,
            "{kind:?} through a doorway as in the open: {doorway} against {open}"
        );
        assert_eq!(sealed, 0.0, "{kind:?} does not pass through stone");
    }
}

#[test]
fn fear_of_a_fight_needs_sight_of_it() {
    // #856: a fight 6 tiles away behind a wall must not spread fear or anger — only sight of
    // it should. Two bystanders at the same distance, one with a wall between them and the
    // fight, one with a clear line to it.
    let (mut w, p) = party(4);
    let t = w.meta.tick;
    let me = w.agents[p[0]].id;
    // Make p[1] (behind the wall) bold and p[2] (in sight) bold too, so both would show Anger
    // rather than Fear if they witnessed it — the assertion is about reach, not which feeling.
    for who in [p[1], p[2]] {
        for _ in 0..20 {
            w.agents[who]
                .beliefs
                .experience(Topic::Violence, 1.0, 1.0, Source::Person(me), t);
        }
    }
    let stranger = w.spawn_agent(hf_sim::agents::Species::Person, w.grid.surface(36, 30));
    let si = w.agents.iter().position(|a| a.id == stranger).unwrap();
    w.agents[si].band = Some(1);
    let at = w.agents[p[0]].pos; // (30, 30)
                                 // p[1] at (36, 30): straight line to the fight, 6 tiles away, in sight.
    w.agents[p[1]].pos = w.grid.surface(36, 30);
    // p[2] at (30, 36): 6 tiles away too, but a solid wall at (30, 33) blocks the line.
    w.agents[p[2]].pos = w.grid.surface(30, 36);
    let wall_z = w.agents[p[2]].pos.z;
    for x in 25..=35 {
        w.grid
            .set(TilePos::new(x, 33, wall_z), Tile::solid(Material::GRANITE));
    }
    happen(&mut w, at, EventKind::Fought { a: me, b: stranger });
    assert!(
        w.agents[p[1]].feelings.of(F::Anger) > 0.0,
        "in sight of the fight: should be angered"
    );
    assert_eq!(
        w.agents[p[2]].feelings.of(F::Anger),
        0.0,
        "behind a wall: saw nothing, should feel nothing"
    );
    assert_eq!(
        w.agents[p[2]].feelings.of(F::Fear),
        0.0,
        "behind a wall: saw nothing, should feel nothing"
    );
}

#[test]
fn the_afraid_wander_less() {
    // The same valley twice, for two days; in one, everyone is badly afraid and stays so.
    let wandering = |afraid: bool| -> u32 {
        let mut w = World::opening_world(5);
        let mut n = 0;
        for _ in 0..2 * hf_sim::time::TICKS_PER_DAY {
            if afraid {
                let t = w.meta.tick;
                for a in w
                    .agents
                    .iter_mut()
                    .filter(|a| a.alive && a.community.is_some())
                {
                    a.feelings.feel(F::Fear, None, 1.0, t, None);
                }
            }
            w.step();
            n += w
                .agents
                .iter()
                .filter(|a| {
                    a.alive
                        && a.community.is_some()
                        && matches!(a.activity, hf_sim::mind::Activity::Wandering { .. })
                })
                .count() as u32;
        }
        n
    };
    let (calm, scared) = (wandering(false), wandering(true));
    assert!(scared < calm, "wandering: calm {calm}, afraid {scared}");
}

#[test]
fn a_birth_gladdens_the_family() {
    // OST-543: a grandmother and an older brother are glad of a newborn, a friend of the mother
    // feels some joy about the child, a stranger feels nothing.
    let (mut w, p) = party(6);
    let (mother, gran, brother, friend, stranger) = (p[0], p[1], p[2], p[3], p[4]);
    for a in w.agents.iter_mut() {
        a.community = Some(hf_sim::ids::CommunityId(0));
    }
    let (mid, gid, bid) = (w.agents[mother].id, w.agents[gran].id, w.agents[brother].id);
    w.agents[mother].mother = Some(gid);
    w.agents[gran].children = vec![mid];
    w.agents[brother].mother = Some(mid);
    w.agents[mother].children = vec![bid];
    let t = w.meta.tick;
    w.agents[friend].relate(mid, 0.8, 0.5, t);
    let baby = w.agents[p[5]].id;
    let at = w.agents[mother].pos;
    happen(
        &mut w,
        at,
        EventKind::Born {
            agent: baby,
            mother: mid,
            father: None,
        },
    );
    // Each person feels it their own amount (the jitter of `gain`), so the bounds are wide.
    assert!(w.agents[gran].feelings.of(F::Joy) >= 0.3);
    assert!(w.agents[brother].feelings.of(F::Joy) >= 0.3);
    let f = w.agents[friend].feelings.of(F::Joy);
    assert!(f > 0.1 && f < 0.5, "friend {f}");
    assert_eq!(w.agents[stranger].feelings.of(F::Joy), 0.0);
}

#[test]
fn a_birth_is_gladness_only_to_those_who_see_the_child() {
    // A grandmother on the far side of the valley has not been told and cannot see the birth:
    // she is not glad at the moment of the birth, and is glad once, when the child is shown to
    // her. The brother at the birth is glad at once. A friend who never sees the child never is.
    let (mut w, p) = party(7);
    let (mother, gran, brother, friend, baby_i) = (p[0], p[1], p[2], p[3], p[5]);
    for a in w.agents.iter_mut() {
        a.community = Some(hf_sim::ids::CommunityId(0));
    }
    let (mid, gid, bid) = (w.agents[mother].id, w.agents[gran].id, w.agents[brother].id);
    w.agents[mother].mother = Some(gid);
    w.agents[gran].children = vec![mid];
    w.agents[brother].mother = Some(mid);
    w.agents[mother].children = vec![bid];
    let t = w.meta.tick;
    w.agents[friend].relate(mid, 0.8, 0.5, t);
    // The grandmother and the friend are far out of sight of the mother.
    w.agents[gran].pos = w.grid.surface(58, 30);
    w.agents[friend].pos = w.grid.surface(58, 56);
    let baby = w.agents[baby_i].id;
    w.agents[baby_i].born = t as i64;
    w.agents[baby_i].mother = Some(mid);
    let at = w.agents[mother].pos;
    happen(
        &mut w,
        at,
        EventKind::Born {
            agent: baby,
            mother: mid,
            father: None,
        },
    );
    assert!(
        w.agents[brother].feelings.of(F::Joy) >= 0.3,
        "the brother saw it"
    );
    assert_eq!(
        w.agents[gran].feelings.of(F::Joy),
        0.0,
        "a grandmother out of sight is glad of nothing she has not seen"
    );
    assert_eq!(w.agents[friend].feelings.of(F::Joy), 0.0);

    // An hour on, still apart: nothing.
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 450;
    hf_sim::systems::feel::step(&mut w);
    assert_eq!(w.agents[gran].feelings.of(F::Joy), 0.0);
    assert_eq!(w.agents[friend].feelings.of(F::Joy), 0.0);

    // The child is brought to the grandmother: at the next hour she is glad, once.
    let near = w.agents[gran].pos;
    w.agents[baby_i].pos = w.grid.surface(near.x - 3, near.y);
    w.agents[mother].pos = w.agents[baby_i].pos;
    w.meta.tick += TICKS_PER_HOUR;
    hf_sim::systems::feel::step(&mut w);
    let first = w.agents[gran].feelings.of(F::Joy);
    assert!(first >= 0.2, "the grandmother meets the child: {first}");
    assert_eq!(
        w.agents[friend].feelings.of(F::Joy),
        0.0,
        "the friend, still far off, has not"
    );
    w.meta.tick += TICKS_PER_HOUR;
    hf_sim::systems::feel::step(&mut w);
    let second = w.agents[gran].feelings.of(F::Joy);
    assert!(
        second <= first + 1e-6,
        "seeing the same child again is not a second gladness: {first} then {second}"
    );
}

#[test]
fn out_in_the_dark_away_from_the_fire() {
    // OST-542: at 01:00 an awake person out of doors far from any light feels the dark; one
    // beside a lit hearth does not; at 13:00 neither does.
    use hf_sim::mind::thoughts::ThoughtKind::NightDark;
    let (mut w, p) = party(2);
    w.structures.clear();
    w.fires.clear();
    let (far, near) = (p[0], p[1]);
    let near_pos = w.agents[near].pos;
    w.agents[far].pos = w.grid.surface(10, 30);
    w.place_structure(
        hf_sim::structures::StructureKind::Hearth,
        near_pos,
        Material::GRANITE,
        true,
    );
    let at = |hour: u64| {
        let day = 3 * hf_sim::time::TICKS_PER_DAY;
        day + hour * TICKS_PER_HOUR
    };
    let mut check = |hour: u64| -> (bool, bool) {
        for a in w.agents.iter_mut() {
            a.thoughts.list.clear();
            a.activity = hf_sim::mind::Activity::Idle;
        }
        w.meta.tick = at(hour);
        hf_sim::underground::step(&mut w);
        (
            w.agents[far].thoughts.has(NightDark),
            w.agents[near].thoughts.has(NightDark),
        )
    };
    assert_eq!(check(1), (true, false));
    assert_eq!(check(13), (false, false));
}

#[test]
fn a_brawl_frightens_the_timid_and_angers_the_victims_friends() {
    // OST-548: A strikes B. A cautious onlooker is afraid, B's friend is angry at A, A's friend
    // and an onlooker behind a wall feel nothing.
    use hf_sim::mind::dispositions::Dispositions;
    let (mut w, p) = party(6);
    let (a, b, timid, bfriend, afriend, walled) = (p[0], p[1], p[2], p[3], p[4], p[5]);
    let (aid, bid) = (w.agents[a].id, w.agents[b].id);
    let t = w.meta.tick;
    for &k in &p {
        w.agents[k].dispositions = Some(Dispositions {
            caution: 0.1,
            ..Dispositions::default()
        });
    }
    w.agents[timid].dispositions = Some(Dispositions {
        caution: 0.9,
        ..Dispositions::default()
    });
    w.agents[bfriend].relate(bid, 0.8, 0.5, t);
    w.agents[afriend].relate(aid, 0.8, 0.5, t);
    // Out of sight: far off.
    w.agents[walled].pos = w.grid.surface(58, 58);
    let at = w.agents[a].pos;
    happen(&mut w, at, EventKind::Fought { a: aid, b: bid });
    assert!(w.agents[timid].feelings.of(F::Fear) >= 0.1);
    assert!(w.agents[bfriend].feelings.of(F::Anger) >= 0.1);
    assert_eq!(w.agents[afriend].feelings.of(F::Anger), 0.0);
    assert_eq!(w.agents[afriend].feelings.of(F::Fear), 0.0);
    assert_eq!(w.agents[walled].feelings.of(F::Fear), 0.0);
    assert_eq!(w.agents[walled].feelings.of(F::Anger), 0.0);
}

#[test]
fn a_beast_slain_and_a_fire_out_bring_relief() {
    // OST-544: the beast's victims lose the fear of it and are relieved; one who never met it
    // holds nothing. Those who saw a fire are relieved when it goes out.
    use hf_sim::mind::thoughts::ThoughtKind::{Relieved, SawFire};
    let (mut w, p) = party(4);
    let (frightened, other, saw) = (p[0], p[1], p[2]);
    let beast = &mut w.agents[p[3]];
    beast.alive = false;
    beast.name = "Scarfang".into();
    let bid = beast.id;
    let t = w.meta.tick;
    w.agents[frightened]
        .feelings
        .feel(F::Fear, Some(bid), 0.7, t, None);
    let at = w.agents[frightened].pos;
    w.events.pending.clear();
    hf_sim::creatures::slain(&mut w, other, p[3]);
    hf_sim::systems::flush::step(&mut w);
    hf_sim::systems::feel::observe(&mut w);
    assert!(w.agents[frightened].thoughts.has(Relieved));
    assert_eq!(w.agents[frightened].feelings.of(F::Fear), 0.0);
    assert!(!w.agents[other].thoughts.has(Relieved));
    // A fire put out.
    w.agents[saw].thoughts.add(SawFire, t, None);
    happen(&mut w, at, EventKind::FireOut { at, burned: 4 });
    assert!(w.agents[saw].thoughts.has(Relieved));
    assert!(!w.agents[saw].thoughts.has(SawFire));
}

#[test]
fn receding_water_replaces_fled_the_water_with_relief() {
    // OST-519 (#159): when the water draws back, those who fled it lose the weight of the
    // flight and gain relief, so their mood rises instead of the two thoughts cancelling out.
    use hf_sim::mind::ThoughtKind::{FledTheWater, Relieved};
    let (mut w, p) = party(2);
    let (fled, dry) = (p[0], p[1]);
    let at = w.agents[fled].pos;
    let t = w.meta.tick;
    w.agents[fled].thoughts.add(FledTheWater, t, None);
    let mood = |w: &World, i: usize| {
        hf_sim::systems::needs::mood_terms(&w.agents[i], t)
            .iter()
            .sum::<f32>()
            .clamp(-1.0, 1.0)
    };
    let flooded_mood = mood(&w, fled);
    assert!(
        flooded_mood < mood(&w, dry),
        "fleeing the water weighs on mood"
    );

    w.events.pending.clear();
    happen(&mut w, at, EventKind::Receded);

    let a = &w.agents[fled];
    assert!(!a.thoughts.has(FledTheWater), "the flight is over");
    assert!(a.thoughts.has(Relieved));
    let relieved_mood = mood(&w, fled);
    assert!(
        relieved_mood > flooded_mood,
        "mood recovers once the water draws back: {relieved_mood} vs {flooded_mood}"
    );
    assert!(!w.agents[dry].thoughts.has(Relieved));
}

#[test]
fn grief_for_a_friend_outweighs_a_good_meal() {
    // OST-211: a strong grief is carried as a thought heavier than a good meal, and still
    // there a day on.
    use hf_sim::mind::ThoughtKind as K;
    let (mut w, p) = party(2);
    let friend = w.agents[w.agents.len() - 1].id;
    let t = w.meta.tick;
    w.agents[p[0]]
        .feelings
        .feel(F::Grief, Some(friend), 0.9, t, None);
    let meal = hf_sim::mind::ThoughtKind::AteWell.shape().0.abs();
    for h in 0..24 {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 450;
        hf_sim::systems::feel::step(&mut w);
        let g = w.agents[p[0]].thoughts.sum_of(K::Grieving, w.meta.tick);
        assert!(
            g.abs() > meal,
            "hour {h}: grief {g} should outweigh a meal {meal}"
        );
    }
}

#[test]
fn a_feeling_thought_names_its_object() {
    use hf_sim::mind::ThoughtKind as K;
    let (mut w, p) = party(2);
    let other = w.agents[p[1]].id;
    let t = w.meta.tick;
    w.agents[p[0]]
        .feelings
        .feel(F::Anger, Some(other), 0.9, t, None);
    w.agents[p[0]].feelings.feel(F::Fear, None, 0.9, t, None);
    w.meta.tick = (t / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 450;
    hf_sim::systems::feel::step(&mut w);
    assert_eq!(w.agents[p[0]].thoughts.about_of(K::Angry), Some(other));
    assert_eq!(w.agents[p[0]].thoughts.about_of(K::Afraid), None);
}

/// Two friends quarrel as act.rs has a talk sour: each thinks a little less of the other and
/// remembers it, and the quarrel is told, so feel.rs angers both at the other.
fn quarrel(w: &mut World, i: usize, j: usize) {
    use hf_sim::mind::memory::{MemKind, Subject};
    let tick = w.meta.tick;
    let (a, b) = (w.agents[i].id, w.agents[j].id);
    for (x, other) in [(i, b), (j, a)] {
        let p = &mut w.agents[x];
        p.relate(other, -0.15, 0.05, tick);
        p.met(other, tick);
        p.remember(
            tick,
            MemKind::Company,
            Subject::Person(other),
            -0.7,
            0.6,
            None,
        );
        p.conscience.quarrelled(other, None, tick);
        // The talk ends there, as act.rs's `finish` ends it.
        p.activity = hf_sim::mind::Activity::Idle;
        p.activity_ticks = 0;
        p.idle_ticks = 60;
        p.path.clear();
    }
    let at = w.agents[i].pos;
    happen(w, at, EventKind::Quarrelled { a, b });
}

/// Is `i` going to talk with `them`, or talking with them?
fn with(w: &World, i: usize, them: hf_sim::ids::AgentId) -> bool {
    use hf_sim::mind::Activity as A;
    match &w.agents[i].activity {
        A::Talking { with, .. } => *with == them,
        A::Going { then, .. } => matches!(**then, A::Talking { with, .. } if with == them),
        _ => false,
    }
}

#[test]
fn angry_one_keeps_away() {
    // OST-252: two friends fall out in a talk. Neither seeks the other out while the anger is
    // fresh (8 hours), and they talk again once it has faded (within 2 days). Before, they were
    // back talking within the half hour.
    let mut w = World::opening_world(5);
    let folk: Vec<usize> = (0..w.agents.len())
        .filter(|&k| w.agents[k].alive && w.agents[k].community.is_some())
        .collect();
    let (i, j) = (folk[0], folk[1]);
    let (a, b) = (w.agents[i].id, w.agents[j].id);
    let t = w.meta.tick;
    for (k, o) in [(i, b), (j, a)] {
        let was = w.agents[k].opinion_of(o);
        w.agents[k].relate(o, 0.6 - was, 0.3, t);
    }
    assert!((w.agents[i].opinion_of(b) - 0.6).abs() < 0.01, "friends");
    quarrel(&mut w, i, j);
    assert!(w.agents[i].feelings.toward(F::Anger, b) > 0.2);
    assert!(w.agents[j].feelings.toward(F::Anger, a) > 0.2);
    let start = w.meta.tick;
    let hours = |w: &World| (w.meta.tick - start) as f32 / TICKS_PER_HOUR as f32;
    while w.meta.tick < start + 8 * TICKS_PER_HOUR {
        w.step();
        assert!(
            !with(&w, i, b) && !with(&w, j, a),
            "back to talking {:.1} h after the quarrel",
            hours(&w)
        );
    }
    let mut again = false;
    while !again && w.meta.tick < start + 2 * hf_sim::time::TICKS_PER_DAY {
        w.step();
        again = with(&w, i, b) || with(&w, j, a);
    }
    assert!(again, "still apart 2 days after the quarrel");
}

/// A wall of granite one tile thick along y = `y`, from x 20 to 40, at level `z`.
fn wall_across(w: &mut World, y: i32, z: i32) {
    for x in 20..=40 {
        w.grid
            .set(TilePos::new(x, y, z), Tile::solid(Material::GRANITE));
    }
    w.rebuild_caches();
}

/// Did `i` hear the noise of event `e` at `at` this tick (OST-462's `Noise` observation)?
fn heard(w: &World, i: usize, at: TilePos, e: hf_sim::ids::EventId) -> bool {
    w.agents[i].learning.observations.iter().any(|o| {
        o.kind == hf_sim::mind::ObservationKind::Noise
            && o.pos == at
            && o.event == Some(e)
            && matches!(o.reading, Some(hf_sim::mind::Reading::Heard(_)))
    })
}

/// OST-465 (#182): singing at the hearth is heard, and it gladdens those who hear it, even
/// behind a wall. A listener 6 tiles from a `HearthTale` with one wall between hears it
/// (6 + 6 for the wall is within singing's 12) and gains Joy; one 15 tiles off in the open
/// does not hear it and is not lifted.
#[test]
fn singing_heard_lifts_the_listener() {
    let (mut w, p) = party(3);
    let (teller, near, far) = (p[0], p[1], p[2]);
    let at = w.agents[teller].pos;
    w.agents[near].pos = w.grid.surface(30, 36);
    w.agents[far].pos = w.grid.surface(45, 30);
    assert_eq!(w.agents[near].pos.z, at.z);
    assert_eq!(w.agents[far].pos.z, at.z);
    assert_eq!(w.agents[near].pos.dist(at), 6);
    assert_eq!(w.agents[far].pos.dist(at), 15);
    wall_across(&mut w, 33, at.z);
    assert!(
        !hf_sim::mind::perception::can_see(&w.grid, w.agents[near].pos, at),
        "the near listener cannot see the hearth"
    );
    let tid = w.agents[teller].id;
    let tick = w.meta.tick;
    let e = w.events.push(
        tick,
        Some(at),
        Severity::Notable,
        EventKind::HearthTale {
            teller: tid,
            listeners: Vec::new(),
            what: "a test".into(),
        },
    );
    hf_sim::systems::flush::step(&mut w);
    hf_sim::systems::perceive::hear(&mut w);
    assert!(heard(&w, near, at, e), "6 tiles through one wall: heard");
    assert!(!heard(&w, far, at, e), "15 tiles in the open: not heard");
    assert!(
        w.agents[near].feelings.of(F::Joy) > 0.0,
        "the listener behind the wall is lifted by the singing"
    );
    assert_eq!(
        w.agents[far].feelings.of(F::Joy),
        0.0,
        "one out of hearing is not"
    );
    assert_eq!(
        w.agents[teller].feelings.of(F::Joy),
        0.0,
        "the one singing does not hear themself as a noise"
    );
}

/// OST-465 (#182): a scream heard through a wall unsettles the hearer a little, by how loud it
/// came, and the unease passes: never carried as a thought by itself, never a lasting fear
/// (`fears.rs`, OST-350).
#[test]
fn a_scream_through_the_wall_unsettles_the_hearer() {
    use hf_sim::body::{Part, WoundKind};
    use hf_sim::mind::ThoughtKind as K;
    let (mut w, p) = party(4);
    let (victim, near, close, far) = (p[0], p[1], p[2], p[3]);
    let at = w.agents[victim].pos;
    // Behind one wall at 8 tiles (heard faintly), behind it at 4 (louder), 17 in the open
    // (out of a scream's 16).
    w.agents[near].pos = w.grid.surface(30, 38);
    w.agents[close].pos = w.grid.surface(30, 34);
    w.agents[far].pos = w.grid.surface(47, 30);
    wall_across(&mut w, 32, at.z);
    let wound = |w: &mut World| {
        hf_sim::systems::health::wound(
            w,
            victim,
            Part::TORSO,
            WoundKind::Cut,
            0.1,
            0.0,
            "test",
            None,
        );
        hf_sim::systems::flush::step(w);
        let e = w
            .last_events
            .iter()
            .find(|e| e.kind_name() == "wounded")
            .unwrap()
            .id;
        hf_sim::systems::perceive::hear(w);
        e
    };
    let e = wound(&mut w);
    assert!(heard(&w, near, at, e) && heard(&w, close, at, e));
    let (f_near, f_close) = (
        w.agents[near].feelings.of(F::Fear),
        w.agents[close].feelings.of(F::Fear),
    );
    assert!(f_near > 0.0, "a scream through the wall unsettles");
    // By temperament aside, the louder scream unsettles more.
    let gain = |w: &World, i: usize| hf_sim::mind::feelings::gain(&w.agents[i], F::Fear);
    assert!(
        f_close / gain(&w, close) > f_near / gain(&w, near),
        "a louder scream unsettles more: close {f_close}, near {f_near}"
    );
    assert_eq!(w.agents[far].feelings.of(F::Fear), 0.0, "out of hearing");
    // Scream after scream, the hearer is uneasy, not afraid: the feeling stays under the
    // strength that is carried as a thought, and no lasting fear forms.
    for _ in 0..20 {
        w.meta.tick += 1;
        wound(&mut w);
    }
    assert!(
        w.agents[close].feelings.of(F::Fear) < 0.5,
        "hearing alone never makes the strong fear that is carried as a thought"
    );
    assert!(w.agents[close].fears.is_empty() && w.agents[near].fears.is_empty());
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 450;
    hf_sim::systems::feel::step(&mut w);
    assert!(!w.agents[close].thoughts.has(K::Afraid));
    for _ in 0..48 {
        w.meta.tick += TICKS_PER_HOUR;
        hf_sim::systems::feel::step(&mut w);
    }
    assert_eq!(
        w.agents[close].feelings.of(F::Fear),
        0.0,
        "the unease passes within two days"
    );
}

fn ford(c: f32, child: bool, width: i32) -> (World, usize, u64) {
    use hf_sim::agents::Species;
    use hf_sim::mind::dispositions::Dispositions;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
    use hf_sim::world::TileFlags;

    let mut w = World::generate(428, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    let start = TilePos::new(8, 10, 2);
    let stream = TilePos::new(10, 10, 2);
    let end = TilePos::new(14, 10, 2);
    w.meta.founding_site = start;
    w.meta.tick = (if c >= 10.0 { 7 } else { 12 }) * TICKS_PER_DAY;
    for x in 10..10 + width {
        for y in 0..64 {
            let p = TilePos::new(x, y, 2);
            let mut t = w.grid.get(p);
            t.flags = TileFlags(t.flags.0 | TileFlags::WATER);
            w.grid.set(p, t);
        }
    }
    w.rebuild_caches();
    w.weather.temperature_c += c - w.temp_at(stream);
    assert_eq!(w.temp_at(stream), c);
    let id = w.spawn_agent(Species::Person, start);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let a = &mut w.agents[i];
    a.born = w.meta.tick as i64 - (if child { 7 } else { 30 }) * TICKS_PER_YEAR as i64;
    assert_eq!(a.is_child(w.meta.tick), child);
    a.dispositions = Some(if child {
        Dispositions {
            cheerfulness: 1.0,
            curiosity: 1.0,
            ..Default::default()
        }
    } else {
        Dispositions {
            caution: 1.0,
            order: 1.0,
            ..Default::default()
        }
    });
    a.thoughts.list.clear();
    let entry = walk_across(&mut w, i, end, c);
    (w, i, entry)
}

fn walk_across(w: &mut World, i: usize, end: TilePos, air: f32) -> u64 {
    use hf_sim::systems::movement::{self, Wade};
    assert!(w.path_agent_to(i, end));
    let mut entries = vec![];
    for _ in 0..100 {
        let before = w.agents[i].pos;
        w.meta.tick += 1;
        movement::step(w);
        if movement::wading_kind(before, w.agents[i].pos, &w.grid) == Some(Wade::Entered) {
            assert_eq!(w.temp_at(w.agents[i].pos), air);
            entries.push(w.meta.tick);
        }
        if w.agents[i].pos == end {
            break;
        }
    }
    assert_eq!(w.agents[i].pos, end);
    assert_eq!(entries.len(), 1);
    entries[0]
}

#[test]
fn one_grumbles_at_the_ford_and_a_child_splashes() {
    use hf_sim::mind::thoughts::ThoughtKind::{SplashedThrough, WadedCold};
    for (air, child, kind, weight) in [
        (18.0, false, WadedCold, -0.1),
        (18.0, true, SplashedThrough, 0.1),
        (4.0, false, WadedCold, -0.2),
        (4.0, true, WadedCold, -0.2),
        (8.0, true, WadedCold, -0.1),
        (10.0, true, SplashedThrough, 0.1),
    ] {
        let (w, i, entry) = ford(air, child, 1);
        let thoughts = &w.agents[i].thoughts.list;
        assert_eq!(thoughts.len(), 1);
        let t = thoughts[0];
        assert_eq!(
            (t.kind, t.weight, t.since, t.source),
            (kind, weight, entry, None)
        );
        assert_eq!(t.until - entry, 6 * TICKS_PER_HOUR);
    }
}

#[test]
fn a_wider_ford_is_felt_once_and_the_walk_back_can_be_warmer() {
    use hf_sim::mind::thoughts::ThoughtKind::WadedCold;
    let (mut w, i, entry) = ford(4.0, false, 3);
    let t = w.agents[i].thoughts.list[0];
    assert_eq!((t.kind, t.weight, t.since), (WadedCold, -0.2, entry));
    w.weather.temperature_c += 4.0;
    let back = walk_across(&mut w, i, TilePos::new(8, 10, 2), 8.0);
    let thoughts = &w.agents[i].thoughts.list;
    assert_eq!(thoughts.len(), 1);
    assert_eq!((thoughts[0].weight, thoughts[0].since), (-0.1, back));
}

#[test]
fn the_same_person_can_mind_the_ford_differently_with_age_and_temperament() {
    use hf_sim::mind::dispositions::{underfoot_liking, Dispositions};
    use hf_sim::time::TICKS_PER_YEAR;
    let (mut w, i, now) = ford(18.0, true, 1);
    let a = &mut w.agents[i];
    let grown = now + 25 * TICKS_PER_YEAR;
    assert!(!a.is_child(grown));
    a.dispositions = None;
    let legacy = underfoot_liking(a, grown);
    assert!((-0.2..0.2).contains(&legacy));
    assert_eq!(underfoot_liking(a, now), legacy + 0.6);
    a.dispositions = Some(Dispositions {
        cheerfulness: 1.0,
        curiosity: 1.0,
        caution: 0.0,
        order: 0.0,
        ..Default::default()
    });
    assert!(underfoot_liking(a, grown) > 0.25);
    a.dispositions = Some(Dispositions {
        cheerfulness: 0.0,
        curiosity: 0.0,
        caution: 1.0,
        order: 1.0,
        ..Default::default()
    });
    assert!(underfoot_liking(a, now) < 0.25);
}

#[test]
fn relief_follows_the_beast_that_was_slain_not_its_namesake() {
    // #1455: two beasts share a name and the first is already a corpse. Bringing down the
    // second lifts the fear of the second; the older corpse does not take the relief.
    use hf_sim::agents::Species;
    use hf_sim::mind::thoughts::ThoughtKind::Relieved;
    let (mut w, p) = party(3);
    let (feared_old, feared_new, hunter) = (p[0], p[1], p[2]);
    let mut greyjaw = |x: i32| {
        let at = w.grid.surface(x, 33);
        let id = w.spawn_agent(Species::Wolf, at);
        let k = w.agents.iter().position(|a| a.id == id).unwrap();
        w.agents[k].name = "Greyjaw".into();
        (k, id)
    };
    let ((old, old_id), (new, new_id)) = (greyjaw(30), greyjaw(32));
    w.agents[old].alive = false;
    let t = w.meta.tick;
    w.agents[feared_old]
        .feelings
        .feel(F::Fear, Some(old_id), 0.7, t, None);
    w.agents[feared_new]
        .feelings
        .feel(F::Fear, Some(new_id), 0.7, t, None);
    w.events.pending.clear();
    w.agents[new].alive = false;
    hf_sim::creatures::slain(&mut w, hunter, new);
    hf_sim::systems::flush::step(&mut w);
    hf_sim::systems::feel::observe(&mut w);
    assert_eq!(w.agents[feared_new].feelings.of(F::Fear), 0.0);
    assert!(w.agents[feared_new].thoughts.has(Relieved));
    assert!(w.agents[feared_old].feelings.of(F::Fear) > 0.0);
    assert!(!w.agents[feared_old].thoughts.has(Relieved));
}
/// Whom a mourner sets out to talk with, hour by hour for twelve hours: two neighbours they like
/// the same stand the same distance off on either side, and one of them also grieves the dead.
/// A tie goes to whoever they met first, so `kin_first` says whether that is the fellow griever.
/// Each hour starts afresh (everyone back in place and idle, no memory of last hour's talk) so
/// that what is counted is the choice and not what the last conversation left behind, and only
/// hours when the mourner weighed both neighbours count. `knows` is whether the mourner was told
/// of the death, and so knows whose child the fellow griever is. Returns those hours: the ones they
/// chose the fellow griever and the ones they chose the other.
/// How the dead's child stands to the mourner (`mourner_chooses`): of their own community, a
/// stranger to the valley, or a stranger who is the one who told them of the death.
#[derive(Clone, Copy, PartialEq)]
enum Tie {
    Neighbour,
    Stranger,
    StrangerWhoTold,
}

fn mourner_chooses(kin_first: bool, knows: bool, tie: Tie) -> (u32, u32) {
    use hf_sim::mind::Activity as A;
    let (mut w, p) = party(4);
    let (m, lost) = (p[0], p[3]);
    let (kin, other) = if kin_first {
        (p[1], p[2])
    } else {
        (p[2], p[1])
    };
    let t = w.meta.tick;
    let dead = w.agents[lost].id;
    let (kin_id, other_id, m_id) = (w.agents[kin].id, w.agents[other].id, w.agents[m].id);
    let places = [(m, 30), (kin, 24), (other, 36)];
    w.agents[lost].alive = false;
    if tie != Tie::Neighbour {
        // The dead's child is of no community of the valley: a mourner has nothing to have
        // learned of the tie from, except being told by them.
        w.agents[kin].community = None;
    }
    // The fellow griever is the dead's own child; the mourner has been told of the death only
    // when `knows` (in talk, so they are not set to carry the news to kin: `accounts::carried`),
    // so otherwise they hold no word of who else lost them.
    w.agents[kin].mother = Some(dead);
    if knows {
        let at = w.agents[lost].pos;
        w.agents[m].accounts.push(hf_sim::accounts::Account {
            death: hf_sim::ids::EventId(u32::MAX),
            of: Some(dead),
            at,
            said: hf_sim::accounts::Said::Sickness,
            teller: Some(if tie == Tie::StrangerWhoTold {
                kin_id
            } else {
                other_id
            }),
            how: hf_sim::accounts::How::Told,
            heard: t,
            capture: None,
        });
    }
    for (me, who) in [(m, kin_id), (m, other_id), (kin, m_id), (other, m_id)] {
        w.agents[me].relate(who, 0.3, 0.5, t);
    }
    w.agents[m]
        .feelings
        .feel(F::Grief, Some(dead), 0.8, t, None);
    w.agents[kin]
        .feelings
        .feel(F::Grief, Some(dead), 0.8, t, None);
    w.trace_why(Some(m_id));
    let (mut chose_kin, mut chose_other) = (0, 0);
    for _ in 0..12 {
        let settle = |w: &mut World| {
            for &(i, x) in &places {
                let a = &mut w.agents[i];
                a.pos = w.grid.surface(x, 30);
                a.activity = A::Idle;
                a.cooperation = Default::default();
                a.needs.hunger = 1.0;
                a.needs.thirst = 1.0;
                a.needs.rest = 1.0;
                a.needs.social = 1.0;
            }
        };
        settle(&mut w);
        // A minute for each to take in who is where, with nobody wanting company yet.
        for _ in 0..60 {
            w.step();
        }
        settle(&mut w);
        // Only the mourner is short of company, so only they set out to talk.
        w.agents[m].needs.social = 0.1;
        for _ in 0..TICKS_PER_HOUR / 2 {
            w.step();
            let chosen = match &w.agents[m].activity {
                A::Going { then, .. } => match &**then {
                    A::Talking { with, .. } => Some(*with),
                    _ => None,
                },
                A::Talking { with, .. } => Some(*with),
                _ => None,
            };
            let Some(who) = chosen else { continue };
            let weighed = w.why.as_ref().and_then(|y| y.latest()).map_or(0, |c| {
                c.options
                    .iter()
                    .filter(|o| o.what.starts_with("talk with"))
                    .count()
            });
            if weighed >= 2 {
                chose_kin += (who == kin_id) as u32;
                chose_other += (who == other_id) as u32;
            }
            break;
        }
    }
    (chose_kin, chose_other)
}

/// OST-251 (#388): grief is shared. A mourner with two neighbours they like the same sets out to
/// talk with the one who also grieves the dead at least twice as often over twelve hours, whichever
/// of the two they met first, when they were told of the death and so know whose child that
/// neighbour is.
#[test]
fn griever_seeks_one_who_also_grieves() {
    // Once with the fellow griever the first they met of the two and once the second, so a tie
    // between them cannot pass for a preference.
    let (a1, b1) = mourner_chooses(true, true, Tie::Neighbour);
    let (a2, b2) = mourner_chooses(false, true, Tie::Neighbour);
    eprintln!("fellow griever met first: {a1} / {b1}; met second: {a2} / {b2}");
    let (kin, other) = (a1 + a2, b1 + b2);
    assert!(
        kin + other >= 12,
        "the mourner weighed both neighbours in only {} of 24 hours",
        kin + other
    );
    assert!(
        kin >= 2 * other,
        "{kin} times to the fellow griever against {other}"
    );
}

/// The same mourner and neighbours, but the mourner never saw or was told of the death: nothing they
/// know says the one neighbour grieves it, however much the neighbour does, so the arm is not
/// raised and a tie goes to whoever they met first.
#[test]
fn a_mourner_who_knows_nothing_of_the_neighbours_grief_is_not_drawn_to_it() {
    let (a1, b1) = mourner_chooses(true, false, Tie::Neighbour);
    let (a2, b2) = mourner_chooses(false, false, Tie::Neighbour);
    eprintln!("knows nothing; fellow griever met first: {a1} / {b1}; met second: {a2} / {b2}");
    let (kin, other) = (a1 + a2, b1 + b2);
    assert!(
        kin + other >= 12,
        "the mourner weighed both neighbours in only {} of 24 hours",
        kin + other
    );
    assert!(
        kin < 2 * other + 1 && other < 2 * kin + 1,
        "{kin} times to the neighbour whose grief they know nothing of against {other}: \
         a preference between two they like the same"
    );
}

/// The mourner was told of the death by the other neighbour, and the dead's child, who grieves it,
/// is a stranger to the valley: nothing the mourner holds says whose child that stranger is, so
/// the arm is not raised and a tie goes to whoever they met first. (Control: the same scene with
/// the child a neighbour is `griever_seeks_one_who_also_grieves`.) And the same stranger, when it
/// was they who told the mourner of the death, is known for the dead's child.
#[test]
fn a_mourner_has_no_way_to_know_a_strangers_tie_to_the_dead() {
    let (a1, b1) = mourner_chooses(true, true, Tie::Stranger);
    let (a2, b2) = mourner_chooses(false, true, Tie::Stranger);
    eprintln!("kin a stranger; fellow griever met first: {a1} / {b1}; met second: {a2} / {b2}");
    let (kin, other) = (a1 + a2, b1 + b2);
    assert!(
        kin + other >= 12,
        "the mourner weighed both neighbours in only {} of 24 hours",
        kin + other
    );
    assert!(
        kin < 2 * other + 1 && other < 2 * kin + 1,
        "{kin} times to the stranger against {other}: a preference they cannot ground"
    );
    let (a1, b1) = mourner_chooses(true, true, Tie::StrangerWhoTold);
    let (a2, b2) = mourner_chooses(false, true, Tie::StrangerWhoTold);
    eprintln!("stranger who told them; met first: {a1} / {b1}; met second: {a2} / {b2}");
    let (kin, other) = (a1 + a2, b1 + b2);
    assert!(
        kin + other >= 12 && kin >= 2 * other,
        "{kin} times to the one who told them against {other}"
    );
}
