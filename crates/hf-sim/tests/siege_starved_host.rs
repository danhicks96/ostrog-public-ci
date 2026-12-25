//! #1599: a host with no food left and its members starving withdraws on a recorded hunger
//! reason, before the starvation deaths; a fed host stays.

use hf_sim::events::EventKind;
use hf_sim::threat::BandState;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

fn camped(seed: u64) -> (World, usize) {
    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("an inhabited place");
    s.grudge = hf_sim::threat::GRUDGE_HOST;
    s.food = s.people as f32 * 30.0;
    let k = 'host: {
        for _ in 0..12 * TICKS_PER_DAY {
            w.step();
            if let Some(k) = w.bands.iter().position(|b| b.host) {
                break 'host k;
            }
        }
        panic!("a host");
    };
    let since = w.meta.tick;
    w.bands[k].state = BandState::Camped(since);
    w.bands[k].taken = 0;
    w.bands[k].eaten = 0;
    (w, k)
}

fn set_hunger(w: &mut World, k: usize, h: f32) {
    let members = w.bands[k].members.clone();
    for a in w.agents.iter_mut().filter(|a| members.contains(&a.id)) {
        a.needs.hunger = h;
    }
}

fn a_day(w: &mut World, k: usize) -> (bool, bool) {
    let (mut out, mut died) = (false, false);
    for _ in 0..TICKS_PER_DAY {
        w.step();
        out |= w
            .last_events
            .iter()
            .any(|e| matches!(&e.kind, EventKind::SiegeLifted { why, .. } if why == "out of food"));
        died |= w
            .last_events
            .iter()
            .any(|e| matches!(&e.kind, EventKind::Died { cause, .. } if cause == "starvation"));
        if w.bands.get(k).is_none_or(|b| b.state == BandState::Leaving) {
            break;
        }
    }
    (out, died)
}

#[test]
fn a_host_with_no_food_and_starving_members_withdraws_before_anyone_starves() {
    let (mut w, k) = camped(3);
    set_hunger(&mut w, k, 0.0);
    let (out, died) = a_day(&mut w, k);
    assert!(out, "the siege is lifted for want of food");
    assert!(!died, "nobody starved first");
}

#[test]
fn a_fed_host_does_not_withdraw_for_hunger() {
    let (mut w, k) = camped(3);
    set_hunger(&mut w, k, 0.9);
    let (out, _) = a_day(&mut w, k);
    assert!(!out);
}
