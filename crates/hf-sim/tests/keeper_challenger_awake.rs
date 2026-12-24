//! #1651: a challenger who is fast asleep does not take the keeping, or use up the challenge.
//! Their wish to challenge waits for them to wake; those who stand with them or against them are
//! voters whether or not they are awake, and a contest that was due before goes ahead as before
//! once the challenger is up.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::justice::Domain;
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn territory(seed: u64, n: usize) -> (World, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    for (k, id) in ids.iter().enumerate() {
        let i = idx(&w, *id);
        w.agents[i].pos = w.grid.surface(30 + k as i32, 30);
        w.agents[i].defers.clear();
        w.agents[i]
            .beliefs
            .hold(Topic::DeitySigns, 0.5, 0.6, Source::Culture(0), 0);
    }
    w.events.drain();
    (w, ids)
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// Everyone but `to` (and those in `not`) defers to `to` in the spirit by `amount`.
fn defer(w: &mut World, ids: &[AgentId], to: AgentId, amount: f32, not: &[AgentId]) {
    for &id in ids {
        if id == to || not.contains(&id) {
            continue;
        }
        let i = idx(w, id);
        match w.agents[i].defers.iter_mut().find(|x| x.0 == to) {
            Some(x) => x.1[Domain::Spirit as usize] = amount,
            None => w.agents[i].defers.push((to, [0.0, 0.0, amount, 0.0])),
        }
    }
}

/// The evening's working out of who is followed, then the keeping, at 17:30.
fn evening(w: &mut World) {
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    w.meta.tick = day * TICKS_PER_DAY + 17 * TICKS_PER_HOUR + 300;
    hf_sim::justice::step(w);
    w.meta.tick = day * TICKS_PER_DAY + 17 * TICKS_PER_HOUR + 600;
    hf_sim::keepers::step(w);
}

fn asleep(w: &mut World, id: AgentId) {
    let i = idx(w, id);
    let until = w.meta.tick + 100_000;
    w.agents[i].activity = Activity::Sleeping { bed: None, until };
}

fn wake(w: &mut World, id: AgentId) {
    let i = idx(w, id);
    w.agents[i].activity = Activity::Idle;
}

fn stamp(w: &World, cid: hf_sim::ids::CommunityId) -> u64 {
    w.faith
        .keepers
        .iter()
        .find(|k| k.community == cid)
        .unwrap()
        .challenged
}

/// The challenge an evening recorded, as (by, won, with_by, with_keeper).
fn challenge(w: &World) -> Option<(AgentId, bool, u32, u32)> {
    w.events.pending.iter().find_map(|e| match e.kind {
        EventKind::KeeperChallenged {
            by,
            won,
            with_by,
            with_keeper,
            ..
        } => Some((by, won, with_by, with_keeper)),
        _ => None,
    })
}

/// A keeper named and ten days on, with a rival who has the signs borne out and most of the
/// community behind them: the challenge is due and they would win.
fn rival_would_win(seed: u64) -> (World, Vec<AgentId>) {
    let (mut w, ids) = territory(seed, 7);
    let (keeper, rival) = (ids[0], ids[1]);
    defer(&mut w, &ids, keeper, 0.5, &[]);
    evening(&mut w);
    assert_eq!(
        hf_sim::keepers::keeper_of(&w, w.communities[0].id),
        Some(keeper)
    );
    w.faith.record.push((rival, 3, 0));
    w.faith.record.push((keeper, 0, 2));
    defer(&mut w, &ids, rival, 0.5, &[ids[6]]);
    w.events.drain();
    w.meta.tick += hf_sim::keepers::CHALLENGE_DAYS * TICKS_PER_DAY;
    (w, ids)
}

/// The same, but two follow the rival closely and the other three follow the keeper a little:
/// they challenge and are turned back.
fn rival_would_lose(seed: u64) -> (World, Vec<AgentId>) {
    let (mut w, ids) = territory(seed, 7);
    let cid = w.communities[0].id;
    let tick = w.meta.tick;
    w.faith.keepers.push(hf_sim::keepers::Keeper {
        community: cid,
        agent: ids[0],
        since: tick,
        challenged: tick,
    });
    defer(&mut w, &ids[2..4], ids[1], 1.5, &[]);
    defer(&mut w, &ids[4..], ids[0], 0.4, &[]);
    assert!(hf_sim::keepers::claim(&w, cid, ids[1]) > hf_sim::keepers::claim(&w, cid, ids[0]));
    w.meta.tick += hf_sim::keepers::CHALLENGE_DAYS * TICKS_PER_DAY;
    (w, ids)
}

const SEEDS: [u64; 3] = [65401, 65402, 65403];

#[test]
fn an_awake_rival_who_would_win_takes_the_keeping() {
    for seed in SEEDS {
        let (mut w, ids) = rival_would_win(seed);
        evening(&mut w);
        let (by, won, ..) = challenge(&w).unwrap_or_else(|| panic!("seed {seed}: no challenge"));
        assert_eq!((by, won), (ids[1], true), "seed {seed}");
        assert_eq!(
            hf_sim::keepers::keeper_of(&w, w.communities[0].id),
            Some(ids[1]),
            "seed {seed}"
        );
    }
}

#[test]
fn a_rival_fast_asleep_does_not_take_the_keeping_and_loses_no_day_of_the_challenge() {
    for seed in SEEDS {
        let (mut w, ids) = rival_would_win(seed);
        let cid = w.communities[0].id;
        let before = stamp(&w, cid);
        asleep(&mut w, ids[1]);
        evening(&mut w);
        assert!(challenge(&w).is_none(), "seed {seed}: a sleeper challenged");
        assert_eq!(
            hf_sim::keepers::keeper_of(&w, cid),
            Some(ids[0]),
            "seed {seed}: the keeping did not change hands"
        );
        assert_eq!(
            stamp(&w, cid),
            before,
            "seed {seed}: the cooldown was spent"
        );
        // Awake the next evening, the same contest goes ahead and they win it.
        w.events.drain();
        wake(&mut w, ids[1]);
        evening(&mut w);
        let (by, won, ..) = challenge(&w).unwrap_or_else(|| panic!("seed {seed}: no challenge"));
        assert_eq!((by, won), (ids[1], true), "seed {seed}");
        assert_eq!(
            hf_sim::keepers::keeper_of(&w, cid),
            Some(ids[1]),
            "seed {seed}"
        );
    }
}

#[test]
fn a_rival_fast_asleep_who_would_lose_does_not_start_the_cooldown() {
    for seed in SEEDS {
        let (mut w, ids) = rival_would_lose(seed);
        let cid = w.communities[0].id;
        let before = stamp(&w, cid);
        asleep(&mut w, ids[1]);
        evening(&mut w);
        assert!(challenge(&w).is_none(), "seed {seed}: a sleeper challenged");
        assert_eq!(
            stamp(&w, cid),
            before,
            "seed {seed}: the cooldown was spent"
        );
        assert_eq!(
            hf_sim::keepers::keeper_of(&w, cid),
            Some(ids[0]),
            "seed {seed}"
        );
        // Awake, they challenge and are turned back, and that is when the cooldown starts.
        w.events.drain();
        wake(&mut w, ids[1]);
        evening(&mut w);
        let (by, won, with_by, with_keeper) =
            challenge(&w).unwrap_or_else(|| panic!("seed {seed}: no challenge"));
        assert_eq!(
            (by, won, with_by, with_keeper),
            (ids[1], false, 2, 3),
            "seed {seed}"
        );
        assert_eq!(stamp(&w, cid), w.meta.tick, "seed {seed}");
    }
}

#[test]
fn others_asleep_are_still_voters() {
    for seed in SEEDS {
        let (mut w, ids) = rival_would_win(seed);
        // The ones who decide it sleep; the rival is awake: the contest and its result stand.
        for &id in &ids[2..5] {
            asleep(&mut w, id);
        }
        evening(&mut w);
        let (by, won, ..) = challenge(&w).unwrap_or_else(|| panic!("seed {seed}: no challenge"));
        assert_eq!((by, won), (ids[1], true), "seed {seed}");
    }
}

#[test]
fn an_awake_lesser_rival_challenges_when_the_greater_sleeps() {
    for seed in SEEDS {
        let (mut w, ids) = rival_would_win(seed);
        let cid = w.communities[0].id;
        // A second rival, who also has the signs borne out, behind the first.
        w.faith.record.push((ids[2], 2, 0));
        defer(&mut w, &ids, ids[2], 0.3, &[ids[6]]);
        assert!(
            hf_sim::keepers::claim(&w, cid, ids[1]) > hf_sim::keepers::claim(&w, cid, ids[2]),
            "seed {seed}: the first rival has the greater claim"
        );
        assert!(
            hf_sim::keepers::claim(&w, cid, ids[2]) > hf_sim::keepers::claim(&w, cid, ids[0]),
            "seed {seed}: the second still has more claim than the keeper"
        );
        asleep(&mut w, ids[1]);
        evening(&mut w);
        let (by, ..) = challenge(&w).unwrap_or_else(|| panic!("seed {seed}: no challenge"));
        assert_eq!(by, ids[2], "seed {seed}: the awake rival challenged");
    }
}
