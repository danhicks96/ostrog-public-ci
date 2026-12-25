//! #2007: a residue patch that was still alive forgot when it was first laid. Every new spill on
//! the same tile and substance reset the patch's `since` to the latest deposit, so the block view
//! read a patch that had been topped up for hours as "deposited 0 min ago". A patch keeps `since`
//! as its first deposit and only starts afresh (`since`, `amount`) once the last one has expired.
//!
//! The first group drives `residue::spill` on a bare patch map; two read the block view; the last
//! group reads how much of its life a patch has left, which the client draws as how wet a mark
//! still looks and which used to be counted from `since`: counted from the first deposit it would
//! fade a patch that is still being laid, so it is counted over the substance's own life.

use hf_sim::ids::TilePos;
use hf_sim::residue::{spill, Kind, Patches};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const AT: TilePos = TilePos::new(30, 30, 2);
const T0: u64 = 1_000;
/// Blood lasts a day (`residue::Kind::lifetime`).
const BLOOD_LIFE: u64 = 24 * TICKS_PER_HOUR;

#[test]
fn topping_up_a_live_patch_keeps_the_time_of_its_first_deposit() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Blood, T0, 5);
    spill(&mut m, AT, Kind::Blood, T0 + 6 * TICKS_PER_HOUR, 5);
    let p = m[&(AT, Kind::Blood)];
    assert_eq!(p.since, T0, "the patch forgot when it was first laid");
    assert_eq!(p.amount, 10, "the two deposits add");
    assert_eq!(
        p.until,
        T0 + 6 * TICKS_PER_HOUR + BLOOD_LIFE,
        "each deposit still renews the patch's life"
    );
}

#[test]
fn topping_up_again_and_again_still_keeps_the_first_deposit() {
    let mut m = Patches::new();
    for h in [0, 2, 5, 9, 14] {
        spill(&mut m, AT, Kind::Blood, T0 + h * TICKS_PER_HOUR, 3);
    }
    let p = m[&(AT, Kind::Blood)];
    assert_eq!(p.since, T0);
    assert_eq!(p.amount, 15);
}

#[test]
fn a_deposit_one_tick_before_the_patch_expires_still_tops_it_up() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Blood, T0, 5);
    let last = m[&(AT, Kind::Blood)].until - 1;
    spill(&mut m, AT, Kind::Blood, last, 5);
    let p = m[&(AT, Kind::Blood)];
    assert_eq!(p.since, T0);
    assert_eq!(p.amount, 10);
}

#[test]
fn each_substance_on_a_tile_keeps_its_own_first_deposit() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Blood, T0, 5);
    spill(&mut m, AT, Kind::Mud, T0 + TICKS_PER_HOUR, 5);
    // Only the mud is topped up, two hours later; the blood is not touched.
    spill(&mut m, AT, Kind::Mud, T0 + 3 * TICKS_PER_HOUR, 5);
    assert_eq!(m[&(AT, Kind::Blood)].since, T0);
    assert_eq!(m[&(AT, Kind::Mud)].since, T0 + TICKS_PER_HOUR);
    assert_eq!(m[&(AT, Kind::Mud)].amount, 10);
}

#[test]
fn a_first_deposit_is_dated_when_it_lands() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Dung, T0, 7);
    let p = m[&(AT, Kind::Dung)];
    assert_eq!((p.since, p.amount), (T0, 7));
    // Another tile is a patch of its own, laid later.
    let other = TilePos::new(31, 30, 2);
    spill(&mut m, other, Kind::Dung, T0 + TICKS_PER_HOUR, 7);
    assert_eq!(m[&(other, Kind::Dung)].since, T0 + TICKS_PER_HOUR);
    assert_eq!(m[&(AT, Kind::Dung)].since, T0);
}

#[test]
fn a_deposit_after_the_patch_has_expired_starts_a_new_one() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Blood, T0, 5);
    let later = T0 + BLOOD_LIFE + TICKS_PER_HOUR;
    spill(&mut m, AT, Kind::Blood, later, 4);
    let p = m[&(AT, Kind::Blood)];
    assert_eq!(p.since, later, "a new patch is dated from its own deposit");
    assert_eq!(p.amount, 4, "nothing of the expired patch is carried over");
}

#[test]
fn a_deposit_on_the_very_tick_of_expiry_starts_a_new_one() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Blood, T0, 5);
    let end = m[&(AT, Kind::Blood)].until;
    spill(&mut m, AT, Kind::Blood, end, 4);
    let p = m[&(AT, Kind::Blood)];
    assert_eq!((p.since, p.amount), (end, 4));
}

fn world() -> World {
    let mut w = World::generate(2007, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.tick = 40 * TICKS_PER_HOUR;
    w.rebuild_caches();
    w
}

fn blood_note(w: &World) -> Option<String> {
    hf_sim::view::block::inspect(w, AT)
        .notes
        .into_iter()
        .find(|n| n.starts_with("blood"))
}

#[test]
fn the_block_view_reads_the_age_from_the_first_deposit() {
    let mut w = world();
    let first = w.meta.tick;
    spill(&mut w.residue, AT, Kind::Blood, first, 5);
    // Six hours on a second spill tops it up; half an hour after that the view is read.
    w.meta.tick = first + 6 * TICKS_PER_HOUR;
    spill(&mut w.residue, AT, Kind::Blood, w.meta.tick, 5);
    w.meta.tick = first + 6 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    assert_eq!(
        blood_note(&w).as_deref(),
        Some("blood · deposited 390 min ago"),
        "six and a half hours since the first deposit"
    );
}

#[test]
fn the_block_view_dates_a_new_patch_from_its_own_deposit() {
    let mut w = world();
    let first = w.meta.tick;
    spill(&mut w.residue, AT, Kind::Blood, first, 5);
    // The first patch has gone by the time the second lands, so this is a new one.
    w.meta.tick = first + BLOOD_LIFE + 2 * TICKS_PER_HOUR;
    spill(&mut w.residue, AT, Kind::Blood, w.meta.tick, 5);
    w.meta.tick += TICKS_PER_HOUR / 2;
    assert_eq!(
        blood_note(&w).as_deref(),
        Some("blood · deposited 30 min ago")
    );
}

/// What the client draws a mark's wetness from: thousandths of its life left at `now`.
fn left(m: &Patches, kind: Kind, now: u64) -> u32 {
    m[&(AT, kind)].left_thousandths(kind, now)
}

#[test]
fn a_patch_laid_once_fades_over_its_life_as_before() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Mud, T0, 55);
    let life = Kind::Mud.lifetime();
    assert_eq!(left(&m, Kind::Mud, T0), 1000);
    assert_eq!(left(&m, Kind::Mud, T0 + life / 2), 500);
    assert_eq!(left(&m, Kind::Mud, T0 + life), 0);
    assert_eq!(
        left(&m, Kind::Mud, T0 + life + 50),
        0,
        "past its end it reads nothing"
    );
}

#[test]
fn a_patch_topped_up_just_now_reads_a_full_life_left() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Blood, T0, 5);
    let again = T0 + 6 * TICKS_PER_HOUR;
    spill(&mut m, AT, Kind::Blood, again, 5);
    assert_eq!(m[&(AT, Kind::Blood)].since, T0);
    assert_eq!(
        left(&m, Kind::Blood, again),
        1000,
        "counted from the first deposit it would read 800"
    );
}

#[test]
fn a_patch_that_keeps_being_laid_does_not_fade_while_it_is() {
    // Mud tracked over a busy tile every hour for four days: still wet at every look.
    let mut m = Patches::new();
    for h in 0..96 {
        let now = T0 + h * TICKS_PER_HOUR;
        spill(&mut m, AT, Kind::Mud, now, 20);
        assert!(
            left(&m, Kind::Mud, now) >= 990,
            "hour {h}: the patch was laid just now"
        );
        assert!(
            left(&m, Kind::Mud, now + TICKS_PER_HOUR / 2) >= 800,
            "hour {h}: half an hour on it is still mostly wet"
        );
    }
    assert_eq!(
        m[&(AT, Kind::Mud)].since,
        T0,
        "and it is still dated from the first"
    );
}

#[test]
fn rain_bringing_the_end_forward_makes_a_patch_fade_sooner() {
    let mut m = Patches::new();
    spill(&mut m, AT, Kind::Blood, T0, 5);
    let dry = left(&m, Kind::Blood, T0 + TICKS_PER_HOUR);
    m.get_mut(&(AT, Kind::Blood)).unwrap().until -= 4 * TICKS_PER_HOUR;
    let wet = left(&m, Kind::Blood, T0 + TICKS_PER_HOUR);
    assert!(wet < dry, "{wet} is not less than {dry}");
}
