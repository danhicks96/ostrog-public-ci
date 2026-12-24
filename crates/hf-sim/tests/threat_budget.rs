//! #31 (OST-114): a place spends its own might to send a band or a host, and reckons the cost
//! by what its people were told of the valley, not by the valley's real wealth.

use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

fn hungry_place(seed: u64, storyteller: bool) -> (World, u32) {
    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    w.meta.storyteller = storyteller;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("an inhabited place");
    s.food = -50.0;
    s.might = 0.0;
    let id = s.id;
    (w, id)
}

fn site(w: &World, id: u32) -> &hf_sim::expedition::Site {
    w.overworld.sites.iter().find(|s| s.id == id).unwrap()
}

#[test]
fn a_band_waits_for_might() {
    let (mut w, id) = hungry_place(3, true);
    // Hungry for five days while its people reckon the valley strong (a cost it cannot meet): it
    // keeps its hunger and sends nothing.
    w.bands.retain(|b| b.site != id);
    for _ in 0..5 * TICKS_PER_DAY {
        let s = w.overworld.sites.iter_mut().find(|s| s.id == id).unwrap();
        s.known_grown = 100_000;
        s.might = 0.0;
        s.food = -50.0;
        w.step();
        assert!(
            w.bands.iter().all(|b| b.site != id),
            "no band without might"
        );
    }
    w.overworld
        .sites
        .iter_mut()
        .find(|s| s.id == id)
        .unwrap()
        .known_grown = 0;
    // With might gathered, it sets out and pays.
    let cost = hf_sim::threat::send_cost(site(&w, id), false);
    let mut sent = false;
    for _ in 0..12 * TICKS_PER_DAY {
        {
            let s = w.overworld.sites.iter_mut().find(|s| s.id == id).unwrap();
            if !sent {
                s.might = 1000.0;
                s.food = -50.0;
            }
        }
        w.step();
        if w.bands.iter().any(|b| b.site == id) {
            sent = true;
            break;
        }
    }
    assert!(sent, "a place with might sends its band");
    let left = site(&w, id).might;
    assert!(
        left <= 1000.0 - cost + 1.0,
        "it paid: {left} after a cost of {cost}"
    );
}

#[test]
fn with_the_storyteller_off_a_hungry_place_sends_as_before() {
    let (mut w, id) = hungry_place(3, false);
    let mut sent = false;
    for _ in 0..15 * TICKS_PER_DAY {
        w.overworld
            .sites
            .iter_mut()
            .find(|s| s.id == id)
            .unwrap()
            .food = -50.0;
        w.step();
        if w.bands.iter().any(|b| b.site == id) {
            sent = true;
            break;
        }
    }
    assert!(sent);
}

#[test]
fn what_a_band_was_told_of_the_valley_makes_the_next_dearer() {
    let (w, id) = hungry_place(3, true);
    let mut s = site(&w, id).clone();
    let base = hf_sim::threat::send_cost(&s, false);
    s.known_grown = 20;
    assert!((hf_sim::threat::send_cost(&s, false) - 3.0 * base).abs() < 1e-3);
    assert!(hf_sim::threat::send_cost(&s, true) > hf_sim::threat::send_cost(&s, false));
}

#[test]
fn a_band_home_tells_how_many_it_saw() {
    let (mut w, id) = hungry_place(3, false);
    let mut left = false;
    for _ in 0..40 * TICKS_PER_DAY {
        w.overworld
            .sites
            .iter_mut()
            .find(|s| s.id == id)
            .unwrap()
            .food = -50.0;
        w.step();
        if w.last_events
            .iter()
            .any(|e| matches!(e.kind, hf_sim::events::EventKind::BandLeft { .. }))
        {
            left = true;
            break;
        }
    }
    assert!(left, "the band went home");
    assert!(
        site(&w, id).known_grown > 0,
        "it came home with a count of the valley's people"
    );
}

#[test]
fn a_host_is_as_big_as_its_might_can_pay_for() {
    let (mut w, id) = hungry_place(3, true);
    let each = {
        let s = w.overworld.sites.iter_mut().find(|s| s.id == id).unwrap();
        s.people = 40; // a full host of eight
        s.known_grown = 10;
        hf_sim::threat::send_cost(s, true) / 8.0
    };
    let set = |w: &mut World, might: f32| {
        w.overworld
            .sites
            .iter_mut()
            .find(|s| s.id == id)
            .unwrap()
            .might = might;
    };
    set(&mut w, each * 4.5);
    assert_eq!(
        hf_sim::threat::afford(&mut w, id, true),
        Some(4),
        "pays for four, sends four"
    );
    assert!(site(&w, id).might < each, "and has spent it");
    set(&mut w, each * 3.5);
    assert_eq!(
        hf_sim::threat::afford(&mut w, id, true),
        None,
        "not even the least host"
    );
    set(&mut w, each * 20.0);
    assert_eq!(
        hf_sim::threat::afford(&mut w, id, true),
        Some(8),
        "the full host when it can"
    );
}

#[test]
fn a_valley_is_left_to_bury_its_dead_after_a_crisis() {
    use hf_sim::engine::Engine;
    let (mut w, id) = hungry_place(3, true);
    w.meta.engine = Engine::Steady;
    w.bands.retain(|b| b.site != id);
    w.storyteller.last_crisis_end = w.meta.tick;
    let end = w.meta.tick;
    let mut first = None;
    for _ in 0..30 * TICKS_PER_DAY {
        {
            let s = w.overworld.sites.iter_mut().find(|s| s.id == id).unwrap();
            s.might = 1000.0;
            s.food = -50.0;
            s.known_grown = 0;
        }
        w.step();
        if w.bands.iter().any(|b| b.site == id) {
            first = Some(w.meta.tick);
            break;
        }
    }
    let first = first.expect("once the window passes, the place sends");
    assert!(
        first >= end + 10 * TICKS_PER_DAY,
        "nothing comes inside ten days under a steady deity: {} days",
        (first - end) / TICKS_PER_DAY
    );
}

#[test]
fn the_recovery_window_follows_the_deity() {
    use hf_sim::engine::Engine;
    use hf_sim::storyteller::recovery_days;
    assert_eq!(recovery_days(Engine::Steady, 1, 5), 10);
    assert_eq!(recovery_days(Engine::Relentless, 1, 5), 5);
    let draws: Vec<u64> = (0..40)
        .map(|d| recovery_days(Engine::Whimsical, 1, d))
        .collect();
    assert!(draws.iter().all(|d| *d <= 15) && draws.iter().min() != draws.iter().max());
}
