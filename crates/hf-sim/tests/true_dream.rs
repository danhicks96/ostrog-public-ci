//! #308: the curse bag grows — the true-dream. The thin place marks one who sleeps within
//! its reach while it stands woke; every third night they cry out in their sleep, of
//! something true to the record, and their community comes to suspect them of dealing with
//! the hollow. The suspicion has the cry for its source row, and it is wrong: the mark is
//! the thin place's, and they are its victim, not its agent (P11: a suspicion can be wrong).

use hf_sim::conditions::ConditionKind as C;
use hf_sim::events::EventKind;
use hf_sim::ids::AgentId;
use hf_sim::mind::{Activity, Subject};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;

/// Set the clock to `h`:07 on day `d` and run the conditions step once.
fn at(w: &mut World, d: u64, h: u64) {
    w.meta.tick = d * TICKS_PER_DAY + h * TICKS_PER_HOUR + 7;
    hf_sim::conditions::step(w);
}

fn pending(w: &World, f: impl Fn(&EventKind) -> bool) -> usize {
    w.events.pending.iter().filter(|e| f(&e.kind)).count()
}

/// Wake the thin place and put `who` to sleep within its reach, with two of their community
/// near: the first awake, within earshot and in sight, so there is someone to hear the cry
/// (#1952: a sleeper does not), the second asleep.
fn hollow_sleeper(w: &mut World, who: AgentId) -> usize {
    let s = hf_sim::thin::stone(w).expect("the arrival places the stone");
    let tick = w.meta.tick;
    w.thin.woke = Some(tick);
    w.thin.strength = 1.0;
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    w.agents[i].pos = s.offset(4, 0, 0);
    w.agents[i].activity = Activity::Sleeping {
        bed: None,
        until: tick + TICKS_PER_DAY,
    };
    let cid = w.agents[i].community;
    let mut n = 0;
    for a in w.agents.iter_mut() {
        if a.id != who && a.community == cid && n < 2 {
            a.pos = s.offset(4 + n + 1, 0, 0);
            a.activity = if n == 0 {
                Activity::Idle
            } else {
                Activity::Sleeping {
                    bed: None,
                    until: tick + TICKS_PER_DAY,
                }
            };
            n += 1;
        }
    }
    i
}

fn keep_sleeping(w: &mut World, i: usize) {
    let until = w.meta.tick + TICKS_PER_DAY;
    w.agents[i].activity = Activity::Sleeping { bed: None, until };
}

#[test]
fn the_true_dream_marks_a_hollow_sleeper() {
    let mut w = World::opening_world(61);
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .find(|a| a.community == Some(cid))
        .unwrap()
        .id;
    let i = hollow_sleeper(&mut w, who);
    let mut marked = false;
    for d in 1..60 {
        at(&mut w, d, 1);
        if hf_sim::conditions::has(&w, i, C::TrueDream) {
            marked = true;
            break;
        }
        keep_sleeping(&mut w, i);
    }
    assert!(
        marked,
        "sleeping in the hollow marked them, within two months"
    );
    let c = w.agents[i]
        .conditions
        .iter()
        .find(|c| c.kind == C::TrueDream)
        .unwrap();
    // The condition holds the row that gave it: their own cursing, recorded.
    assert!(matches!(
        w.events
            .pending
            .iter()
            .find(|e| e.id == c.cause)
            .map(|e| &e.kind),
        Some(EventKind::Cursed { agent, condition, .. })
            if *agent == who && condition == "the true-dream"
    ));
}

#[test]
fn the_true_dream_is_suspected_and_the_suspicion_is_wrong() {
    let mut w = World::opening_world(61);
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .find(|a| a.community == Some(cid))
        .unwrap()
        .id;
    let i = hollow_sleeper(&mut w, who);
    // Until marked.
    for d in 1..60 {
        at(&mut w, d, 1);
        if hf_sim::conditions::has(&w, i, C::TrueDream) {
            break;
        }
        keep_sleeping(&mut w, i);
    }
    assert!(hf_sim::conditions::has(&w, i, C::TrueDream));
    let cause = w.agents[i]
        .conditions
        .iter()
        .find(|c| c.kind == C::TrueDream)
        .unwrap()
        .cause;
    // Three nights on: the cry, and a suspicion.
    let mut dream = None;
    for d in 60..72 {
        at(&mut w, d, 1);
        keep_sleeping(&mut w, i);
        dream = w
            .events
            .pending
            .iter()
            .find(|e| matches!(&e.kind, EventKind::TrueDream { agent, .. } if *agent == who))
            .map(|e| e.id);
        if dream.is_some() {
            break;
        }
    }
    let dream = dream.expect("they cried out in their sleep");
    // The cry is true to the record: it holds their curse's row.
    let EventKind::TrueDream {
        cause: dream_cause, ..
    } = &w
        .events
        .pending
        .iter()
        .find(|e| e.id == dream)
        .unwrap()
        .kind
    else {
        unreachable!()
    };
    assert_eq!(*dream_cause, cause);
    // Their community suspected them, with the cry as the suspicion's source row.
    assert!(
        pending(
            &w,
            |k| matches!(k, EventKind::Suspected { of, .. } if *of == who)
        ) > 0,
        "their community suspected them"
    );
    assert!(
        w.agents.iter().any(|a| a.memories.short.iter().any(|r| {
            r.subject == Subject::Person(who) && r.valence < 0.0 && r.event == Some(dream)
        })),
        "the suspicion's memory holds the cry's row as its source"
    );
    // And the suspicion is wrong: what they are blamed for is the curse's doing. The
    // people cite the cry; the record knows the curse's row, and they are its victim.
    let blamed = w
        .events
        .pending
        .iter()
        .find(|e| matches!(&e.kind, EventKind::Suspected { of, .. } if *of == who))
        .unwrap();
    let EventKind::Suspected { because, .. } = &blamed.kind else {
        unreachable!()
    };
    assert!(
        because.contains("no one told them"),
        "the suspicion names the pattern: {because}"
    );
}

#[test]
fn the_unbinding_of_the_true_dream_is_posted_for_the_healer_not_done_at_a_distance() {
    let mut w = World::opening_world(61);
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .find(|a| a.community == Some(cid))
        .unwrap()
        .id;
    let i = hollow_sleeper(&mut w, who);
    // Until marked, and until a dream has made one of the community suspect them.
    for d in 1..72 {
        at(&mut w, d, 1);
        keep_sleeping(&mut w, i);
        if hf_sim::conditions::has(&w, i, C::TrueDream)
            && pending(
                &w,
                |k| matches!(k, EventKind::Suspected { of, .. } if *of == who),
            ) > 0
        {
            break;
        }
    }
    assert!(hf_sim::conditions::has(&w, i, C::TrueDream));
    // A healer of their community who has come to suspect them (the dream made one).
    let healer = w
        .agents
        .iter()
        .find(|a| {
            a.alive
                && a.id != who
                && a.community == Some(cid)
                && a.memories
                    .short
                    .iter()
                    .any(|r| r.subject == Subject::Person(who) && r.valence < 0.0)
        })
        .map(|a| a.id)
        .expect("a community member suspects them");
    let h = w.agents.iter().position(|a| a.id == healer).unwrap();
    w.agents[h].techniques.learn(
        hf_sim::mind::Technique::Unbinding,
        hf_sim::mind::techniques::Learned::Past,
        0.5,
        w.meta.tick,
    );
    w.ensure_nav();
    // The unbinding is posted in the morning pass and done when the healer has walked to them
    // (#413).
    w.agents[h].activity = hf_sim::mind::Activity::Idle;
    at(&mut w, 75, 10);
    assert!(w.designations.iter().any(|d| !d.done
        && d.owner == Some(healer)
        && d.kind == hf_sim::work::DesignationKind::Unbind(who)));
    // Nothing is lifted across the valley at the pass: the order stands for the healer to walk
    // to them and is worked at their side (`conditions.rs::the_unbinding_lifts_a_curse_from_one_suspected`).
    assert!(hf_sim::conditions::has(&w, i, C::TrueDream));
    assert_eq!(
        pending(&w, |k| matches!(k, EventKind::Unbound { .. })),
        0,
        "not lifted at a distance"
    );
    // The healer lies down to sleep for hours: the order is theirs still, and is not dropped
    // at the hour for want of anyone working on it (#413).
    w.agents[h].activity = Activity::Sleeping {
        bed: None,
        until: w.meta.tick + 8 * TICKS_PER_HOUR,
    };
    w.meta.tick += 3 * TICKS_PER_HOUR;
    w.clear_stale_undertakings();
    assert!(
        w.designations.iter().any(|d| !d.done
            && d.owner == Some(healer)
            && d.kind == hf_sim::work::DesignationKind::Unbind(who)),
        "the order waits through the healer's sleep"
    );
}

#[test]
fn a_suspicion_is_not_repeated_without_new_evidence() {
    let mut w = World::opening_world(61);
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .find(|a| a.community == Some(cid))
        .unwrap()
        .id;
    let i = hollow_sleeper(&mut w, who);
    let mut d = 1;
    while !hf_sim::conditions::has(&w, i, C::TrueDream) {
        at(&mut w, d, 1);
        keep_sleeping(&mut w, i);
        d += 1;
        assert!(d < 200, "never marked");
    }
    w.events.pending.clear();
    for n in 0..15 {
        at(&mut w, d + n, 1);
        keep_sleeping(&mut w, i);
    }
    let by_first = |w: &World| {
        let mut by: Vec<AgentId> = w
            .events
            .pending
            .iter()
            .filter_map(|e| match &e.kind {
                EventKind::Suspected { by, of, .. } if *of == who => Some(*by),
                _ => None,
            })
            .collect();
        by.sort();
        by.dedup();
        by.len()
    };
    let total = pending(
        &w,
        |k| matches!(k, EventKind::Suspected { of, .. } if *of == who),
    );
    assert_eq!(by_first(&w), 1, "one neighbour suspects");
    assert_eq!(total, 1, "and only once over fifteen nights");
}

/// The window runs from the first time that evidence was held, so a long run of the same
/// cry is suspected again once twenty days have passed, and a different kind of evidence
/// counts as new at once.
#[test]
fn a_suspicion_returns_after_the_window_or_on_new_evidence() {
    let mut w = World::opening_world(61);
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .find(|a| a.community == Some(cid))
        .unwrap()
        .id;
    let i = hollow_sleeper(&mut w, who);
    let mut d = 1;
    while !hf_sim::conditions::has(&w, i, C::TrueDream) {
        at(&mut w, d, 1);
        keep_sleeping(&mut w, i);
        d += 1;
        assert!(d < 200, "never marked");
    }
    w.events.pending.clear();
    let count = |w: &World| {
        pending(
            w,
            |k| matches!(k, EventKind::Suspected { of, .. } if *of == who),
        )
    };
    for n in 0..15 {
        at(&mut w, d + n, 1);
        keep_sleeping(&mut w, i);
    }
    assert_eq!(count(&w), 1, "once over fifteen nights");
    // A different kind of evidence is new at once.
    let ev = w.events.pending[0].id;
    hf_sim::conditions::suspect(&mut w, i, ev, "a sleeper woke weak, with two small wounds");
    assert_eq!(count(&w), 2, "a bite is new evidence");
    // Past twenty days from the first cry, the same cry is suspected again.
    for n in 15..30 {
        at(&mut w, d + n, 1);
        keep_sleeping(&mut w, i);
    }
    assert!(
        count(&w) >= 3,
        "the cry is suspected again after the window"
    );
}

/// Three different neighbours who each come to suspect the same person make one whisper, on
/// the night of the third, and a fourth adds none (OST-174).
#[test]
fn three_suspecters_make_one_whisper() {
    let mut w = World::opening_world(61);
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .find(|a| a.community == Some(cid))
        .unwrap()
        .id;
    let i = hollow_sleeper(&mut w, who);
    let here = w.agents[i].pos;
    // Four neighbours of the same community, whoever the world gave it.
    let mates: Vec<usize> = (0..w.agents.len()).filter(|&k| k != i).take(4).collect();
    assert_eq!(mates.len(), 4, "a world of at least five");
    for &k in &mates {
        w.agents[k].community = Some(cid);
        w.agents[k].alive = true;
    }
    let whispers = |w: &World| {
        w.events
            .pending
            .iter()
            .filter(|e| matches!(&e.kind, EventKind::WidelySuspected { of, .. } if *of == who))
            .count()
    };
    w.events.pending.clear();
    let ev = hf_sim::ids::EventId(1);
    let because = "they cry out in their sleep of things no one told them";
    let mut after = Vec::new();
    for (n, &k) in mates.iter().enumerate() {
        // Only this neighbour is the nearest to the sleeper on this night.
        for &o in &mates {
            w.agents[o].pos = here.offset(30, 0, 0);
        }
        w.agents[k].pos = here.offset(1, 0, 0);
        w.meta.tick += TICKS_PER_DAY;
        hf_sim::conditions::suspect(&mut w, i, ev, because);
        after.push(whispers(&w));
        assert_eq!(n + 1, after.len());
    }
    assert_eq!(
        after,
        vec![0, 0, 1, 1],
        "one whisper, on the third suspecter"
    );
    let said = w
        .events
        .pending
        .iter()
        .find_map(|e| match &e.kind {
            EventKind::WidelySuspected { count, .. } => Some(*count),
            _ => None,
        })
        .unwrap();
    assert_eq!(said, 3);
}

/// A person saved before the suspicion record and the whisper tick existed still loads, with
/// both empty (OST-173, OST-174).
#[test]
fn an_old_save_loads_without_the_suspicion_fields() {
    let w = World::opening_world(61);
    let mut v = serde_json::to_value(&w.agents[0]).expect("an agent serialises");
    let o = v.as_object_mut().unwrap();
    assert!(o.remove("suspicions").is_some() && o.remove("whispered").is_some());
    let a: hf_sim::agents::Agent = serde_json::from_value(v).expect("an old agent still loads");
    assert!(a.suspicions.is_empty());
    assert_eq!(a.whispered, None);
}

/// #1952: with every neighbour asleep, the cry is recorded but nobody forms a suspicion.
#[test]
fn a_cry_no_one_perceives_makes_no_suspicion() {
    let mut w = World::opening_world(61);
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .find(|a| a.community == Some(cid))
        .unwrap()
        .id;
    let i = hollow_sleeper(&mut w, who);
    for a in w
        .agents
        .iter_mut()
        .filter(|a| a.id != who && a.community == Some(cid))
    {
        a.activity = Activity::Sleeping {
            bed: None,
            until: w.meta.tick + TICKS_PER_DAY * 400,
        };
    }
    let mut cried = false;
    for d in 1..120 {
        at(&mut w, d, 1);
        keep_sleeping(&mut w, i);
        cried |= pending(
            &w,
            |k| matches!(k, EventKind::TrueDream { agent, .. } if *agent == who),
        ) > 0;
    }
    assert!(cried, "the cry itself is still recorded");
    assert_eq!(
        pending(
            &w,
            |k| matches!(k, EventKind::Suspected { of, .. } if *of == who)
        ),
        0,
        "sleepers heard nothing"
    );
}

/// #1952: a wooden wall between a sleeper and the neighbour awake nearby stops the look, not the
/// cry: the neighbour hears it and comes to suspect them.
#[test]
fn a_cry_is_heard_through_a_wooden_wall() {
    let mut w = World::opening_world(61);
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .find(|a| a.community == Some(cid))
        .unwrap()
        .id;
    let i = hollow_sleeper(&mut w, who);
    let s = hf_sim::thin::stone(&w).unwrap();
    // The awake neighbour three steps off, with two wooden wall tiles on the line to them.
    let awake = w
        .agents
        .iter()
        .position(|a| a.id != who && a.community == Some(cid) && !a.activity.is_asleep())
        .expect("one neighbour awake");
    w.agents[awake].pos = s.offset(7, 0, 0);
    for dx in [5, 6] {
        for dy in -1..=1 {
            w.grid.set(
                s.offset(dx, dy, 0),
                hf_sim::world::Tile::solid(hf_sim::world::Material::WOOD),
            );
        }
    }
    assert!(
        !hf_sim::mind::perception::line_of_sight(&w.grid, w.agents[awake].pos, w.agents[i].pos),
        "the wall blocks the look"
    );
    let mut suspected = false;
    for d in 1..120 {
        at(&mut w, d, 1);
        keep_sleeping(&mut w, i);
        w.agents[awake].activity = Activity::Idle;
        suspected |= pending(
            &w,
            |k| matches!(k, EventKind::Suspected { of, .. } if *of == who),
        ) > 0;
    }
    assert!(suspected, "the cry carried through the wall");
}
