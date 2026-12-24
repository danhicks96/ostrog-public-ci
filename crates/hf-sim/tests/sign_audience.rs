//! #1942: a sign that is settled moves the belief only of those who heard it read. The settling
//! (a death in the community, or five quiet days) cleared the record of who heard the reading and
//! then applied its outcome to every living member of the community, so a member who was out of
//! earshot or asleep at the reading, and had learnt nothing of it since, was moved by a warning
//! borne out or a blessing belied, and the reader's standing moved with them. Now the audience is
//! read before its record is cleared and only it is moved; a sign with no hearing on record (an
//! old save) is still taken as heard by the whole community.
//!
//! The staging is the issue's: seed 2973, five founders at the same lean on signs, the reading
//! staged as an omen through `faith::observe`, one member 26 tiles away and one asleep, so the
//! hearing is [reader, near, asleep, far, near] = [true, true, false, false, true].

use hf_sim::events::{EventKind, Severity};
use hf_sim::faith;
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::justice::Domain;
use hf_sim::mind::activity::Activity;
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

struct Scene {
    w: World,
    reader: AgentId,
    near: AgentId,
    dead: AgentId,
    asleep: AgentId,
    far: AgentId,
    sign: EventId,
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn lean(w: &World, id: AgentId) -> f32 {
    w.agents[idx(w, id)].beliefs.lean(Topic::DeitySigns)
}

/// How much `who` defers to the reader in the spirit, as the reader's standing with them.
fn standing(w: &World, who: AgentId) -> f32 {
    w.agents[idx(w, who)].defers[0].1[Domain::Spirit as usize]
}

fn flush(w: &mut World) {
    w.last_events = w.events.drain();
}

/// Five founders at one lean on signs, the first reading an omen to the others, heard by the
/// reader and two near ones awake; one of the five is asleep and one is far away. Everyone defers
/// to the reader in the spirit, so the reader's standing can be read off each of them.
fn scene(good: bool) -> Scene {
    let mut w = World::generate(2973, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(5);
    w.meta.autoplan = false;
    w.communities[0].leaders[Domain::Spirit as usize] = Some(ids[0]);
    for (k, id) in ids.iter().enumerate() {
        let i = idx(&w, *id);
        w.agents[i].pos = w.grid.surface(30 + k as i32, 30);
        w.agents[i].activity = Activity::Idle;
        w.agents[i]
            .beliefs
            .list
            .retain(|b| b.topic != Topic::DeitySigns);
        w.agents[i]
            .beliefs
            .hold(Topic::DeitySigns, 0.36, 0.5, Source::Culture(0), 0);
        if k > 0 {
            w.agents[i].defers = vec![(ids[0], [0.0, 0.0, 1.0, 0.0])];
        }
    }
    // [reader, near, asleep, far, near]: the third asleep where he lies, the fourth 26 tiles off.
    let (reader, near, asleep, far, dead) = (ids[0], ids[1], ids[2], ids[3], ids[4]);
    let i = idx(&w, asleep);
    w.agents[i].activity = Activity::Sleeping {
        bed: None,
        until: w.meta.tick + 100_000,
    };
    let i = idx(&w, far);
    w.agents[i].pos = w.grid.surface(56, 30);
    let tick = w.meta.tick;
    let sign = w.events.push(
        tick,
        None,
        Severity::Notable,
        EventKind::Omen {
            reader,
            of: "a kind season".into(),
            good,
        },
    );
    flush(&mut w);
    faith::observe(&mut w);
    assert_eq!(w.faith.signs.len(), 1, "the sign is open");
    Scene {
        w,
        reader,
        near,
        dead,
        asleep,
        far,
        sign,
    }
}

/// `who` dies this tick, on record.
fn dies(w: &mut World, who: AgentId) {
    let i = idx(w, who);
    w.agents[i].alive = false;
    let tick = w.meta.tick;
    w.events.push(
        tick,
        None,
        Severity::Major,
        EventKind::Died {
            agent: who,
            cause: "fever".into(),
        },
    );
}

/// Wake the sleeper, with nothing said to them.
fn wake(s: &mut Scene) {
    let i = idx(&s.w, s.asleep);
    s.w.agents[i].activity = Activity::Idle;
}

/// Settle the sign by a death one tick on.
fn settle_by_a_death(s: &mut Scene) {
    s.w.meta.tick += 1;
    dies(&mut s.w, s.dead);
    flush(&mut s.w);
    faith::observe(&mut s.w);
}

/// Settle the sign by the five quiet days running out.
fn settle_by_expiry(s: &mut Scene) {
    s.w.meta.tick += faith::SIGN_OPEN;
    s.w.last_events.clear();
    faith::observe(&mut s.w);
}

fn has_event_source(w: &World, who: AgentId, ev: EventId) -> bool {
    w.agents[idx(w, who)]
        .beliefs
        .get(Topic::DeitySigns)
        .is_some_and(|b| b.sources.contains(&Source::Event(ev)))
}

/// What the settling does to a member who heard it, and to those who did not: leans before
/// (after the reading, with the sleeper woken) and after.
fn check(good: bool, by_death: bool) {
    let mut s = scene(good);
    wake(&mut s);
    // The audience is on record as the staging says: reader, the near two; not asleep nor far.
    for (who, heard) in [
        (s.reader, true),
        (s.near, true),
        (s.dead, true),
        (s.asleep, false),
        (s.far, false),
    ] {
        assert_eq!(s.w.faith.heard(s.sign, who), heard, "heard: {who:?}");
    }
    let before = [s.near, s.asleep, s.far].map(|id| (lean(&s.w, id), standing(&s.w, id)));
    if by_death {
        settle_by_a_death(&mut s);
    } else {
        settle_by_expiry(&mut s);
    }
    assert!(s.w.faith.signs.is_empty(), "the sign is settled");
    assert!(
        !s.w.faith.heard.iter().any(|(e, _)| *e == s.sign),
        "and its hearing record is cleared"
    );
    let after = [s.near, s.asleep, s.far].map(|id| (lean(&s.w, id), standing(&s.w, id)));
    // The one who heard it is moved, in the lean and, by a death, in the reader's standing.
    assert!(
        (after[0].0 - before[0].0).abs() > 1e-4,
        "a listener is moved: {} -> {}",
        before[0].0,
        after[0].0
    );
    if by_death {
        assert!(
            (after[0].1 - before[0].1).abs() > 1e-4,
            "and the reader's standing with them: {} -> {}",
            before[0].1,
            after[0].1
        );
    }
    // The ones who did not are not, though the sleeper is awake now and the far one is still far.
    for (k, who) in [(1, s.asleep), (2, s.far)] {
        assert_eq!(after[k].0, before[k].0, "{who:?}: lean unchanged");
        assert_eq!(
            after[k].1, before[k].1,
            "{who:?}: reader's standing unchanged"
        );
        assert!(
            !has_event_source(&s.w, who, s.sign),
            "{who:?}: the sign is no source of their belief"
        );
    }
    assert!(
        has_event_source(&s.w, s.near, s.sign),
        "the listener has it as a source"
    );
}

#[test]
fn a_warning_borne_out_by_a_death_moves_only_those_who_heard_it() {
    check(false, true);
}

#[test]
fn a_blessing_belied_by_a_death_moves_only_those_who_heard_it() {
    check(true, true);
}

#[test]
fn a_warning_that_passes_quietly_moves_only_those_who_heard_it() {
    check(false, false);
}

#[test]
fn a_blessing_that_passes_quietly_moves_only_those_who_heard_it() {
    check(true, false);
}

#[test]
fn a_sign_still_open_moves_nobody() {
    let mut s = scene(false);
    wake(&mut s);
    let ids = [s.reader, s.near, s.asleep, s.far];
    let before = ids.map(|id| lean(&s.w, id));
    // Days pass, short of the five, and nothing happens.
    s.w.meta.tick += faith::SIGN_OPEN / 2;
    s.w.last_events.clear();
    faith::observe(&mut s.w);
    assert_eq!(s.w.faith.signs.len(), 1, "still open");
    assert_eq!(ids.map(|id| lean(&s.w, id)), before);
}

#[test]
fn another_reading_keeps_its_audience_when_one_is_settled() {
    // A second sign read two days after the first keeps its hearing record when the first runs
    // out; only the first's is cleared.
    let mut s = scene(false);
    wake(&mut s);
    s.w.meta.tick += 2 * hf_sim::time::TICKS_PER_DAY;
    let tick = s.w.meta.tick;
    let second = s.w.events.push(
        tick,
        None,
        Severity::Notable,
        EventKind::Omen {
            reader: s.reader,
            of: "a hard winter".into(),
            good: false,
        },
    );
    flush(&mut s.w);
    faith::observe(&mut s.w);
    assert_eq!(s.w.faith.signs.len(), 2);
    let audience = s.w.faith.heard.iter().filter(|(e, _)| *e == second).count();
    assert!(audience >= 2, "the second was heard by some: {audience}");
    s.w.meta.tick = s.w.faith.signs[0].until;
    s.w.last_events.clear();
    faith::observe(&mut s.w);
    assert_eq!(s.w.faith.signs.len(), 1, "only the first is settled");
    assert!(!s.w.faith.heard.iter().any(|(e, _)| *e == s.sign));
    assert_eq!(
        s.w.faith.heard.iter().filter(|(e, _)| *e == second).count(),
        audience,
        "the second keeps its audience"
    );
}

#[test]
fn a_sign_with_no_hearing_on_record_is_still_taken_as_heard_by_all() {
    // An old save: the sign is open and no hearing was kept for it. Everyone alive in the
    // community takes the outcome, as before.
    let mut s = scene(false);
    wake(&mut s);
    s.w.faith.heard.retain(|(e, _)| *e != s.sign);
    for who in [s.reader, s.near, s.asleep, s.far] {
        assert!(
            s.w.faith.heard(s.sign, who),
            "{who:?} is taken as having heard"
        );
    }
    let before = [s.near, s.asleep, s.far].map(|id| lean(&s.w, id));
    settle_by_a_death(&mut s);
    for (k, who) in [s.near, s.asleep, s.far].into_iter().enumerate() {
        assert!(
            (lean(&s.w, who) - before[k]).abs() > 1e-4,
            "{who:?} is moved: {} -> {}",
            before[k],
            lean(&s.w, who)
        );
    }
}
