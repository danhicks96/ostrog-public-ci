//! #1873: a band sets up camp only on ground it can walk to from where it comes in. The camp is
//! looked for on the way in from home, about two dozen tiles out; open ground there that is shut
//! off from the entry (a walled pocket, an island) used to be taken, and the band kept trying for
//! it, never camped, and could die of thirst on the way. Each case is the real daily choice of a
//! hungry place sending a band, with its control.

use hf_sim::events::EventKind;
use hf_sim::expedition::Edge;
use hf_sim::ids::TilePos;
use hf_sim::threat::BandState;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(106, 17, 2);

/// The pocket on the line from home to the south entry (106, 125): the open ground the camp
/// would be chosen from lies inside x 96..=116, y 36..=`bottom` (66 for a pocket that holds all
/// of the places a camp is looked for, 46 for one that holds only the first). Its ring is bare
/// granite, one tile thick and two high, with a gap at (106, 36) when `gate`.
fn pocket(w: &mut World, gate: bool, bottom: i32) {
    for x in 96..=116 {
        for y in 36..=bottom {
            let ring = x == 96 || x == 116 || y == 36 || y == bottom;
            if !ring || (gate && (x, y) == (106, 36)) {
                continue;
            }
            for z in 2..=3 {
                w.grid
                    .set(TilePos::new(x, y, z), Tile::solid(Material::GRANITE));
            }
        }
    }
}

fn in_pocket(p: TilePos) -> bool {
    (96..=116).contains(&p.x) && (36..=66).contains(&p.y)
}

/// A flat territory 128 tiles square, the settlers' home at (106, 17), calm clear weather, and a
/// hungry place to the south whose band comes in at the south edge.
fn territory(seed: u64, ring: Option<(bool, i32)>) -> World {
    let mut w = World::generate(seed, GenParams::default());
    w.flatten(0, 0, 128, 128, 1);
    w.plants.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 8;
    if let Some((gate, bottom)) = ring {
        pocket(&mut w, gate, bottom);
    }
    w.rebuild_caches();
    hf_sim::floods::survey(&mut w);
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.sky = hf_sim::systems::weather::Sky::Clear;
    w.force_weather = Some(wx);
    w.weather = wx;
    w.found_party(8);
    // Nobody here digs: the settlers would mine the nearest stone, the pocket's ring, in a day.
    w.meta.autoplan = false;
    w.meta.engine = hf_sim::engine::Engine::Relentless;
    w.ensure_nav();
    w
}

/// The band the hungry place sends, the tick it is set down: its id.
fn band_set_down(w: &mut World) -> Option<u32> {
    let s = w
        .overworld
        .sites
        .first_mut()
        .expect("a place beyond the territory");
    s.edge = Edge::South;
    s.people = 47;
    s.food = -(s.people as f32) * 4.0;
    s.hungry_days = 3;
    s.last_band = 0;
    s.grudge = 0;
    for _ in 0..12 * TICKS_PER_DAY {
        // The place stays hungry until it sends someone (a good harvest would end it).
        if w.meta.tick.is_multiple_of(TICKS_PER_DAY) {
            let s = &mut w.overworld.sites[0];
            s.food = -(s.people as f32) * 4.0;
            s.hungry_days = s.hungry_days.max(3);
        }
        w.step();
        for e in &w.last_events {
            if let EventKind::BandSetOut { band, .. } = e.kind {
                return Some(band);
            }
        }
    }
    None
}

fn camp_of(w: &World, band: u32) -> TilePos {
    w.bands.iter().find(|b| b.id == band).unwrap().camp
}

/// Whether the band was ever camped within `ticks` of being set down.
fn camps_within(w: &mut World, band: u32, ticks: u64) -> bool {
    for _ in 0..ticks {
        w.step();
        match w.bands.iter().find(|b| b.id == band) {
            Some(b) if matches!(b.state, BandState::Camped(_)) => return true,
            Some(_) => {}
            None => return false,
        }
    }
    false
}

#[test]
fn a_camp_shut_off_from_the_entry_is_not_chosen() {
    for seed in [1, 2, 4] {
        let mut w = territory(seed, Some((false, 66)));
        let band = band_set_down(&mut w).expect("a band set out within 12 days");
        let camp = camp_of(&w, band);
        let nav = w.nav.as_ref().unwrap();
        assert!(
            !in_pocket(camp),
            "seed {seed}: camp {camp} is in the sealed pocket"
        );
        assert!(
            nav.reach(HOME, camp),
            "seed {seed}: no walk from home to {camp}"
        );
    }
}

#[test]
fn a_band_whose_camp_would_have_been_shut_off_still_camps() {
    for seed in [1, 2, 4] {
        let mut w = territory(seed, Some((false, 66)));
        let band = band_set_down(&mut w).expect("a band set out within 12 days");
        assert!(camps_within(&mut w, band, 600), "seed {seed}: never camped");
    }
}

#[test]
fn a_camp_in_open_ground_is_chosen_as_before() {
    // The control: no pocket, the camp is where it always was, on the way in from home.
    for seed in [1, 2, 4] {
        let mut w = territory(seed, None);
        let band = band_set_down(&mut w).expect("a band set out within 12 days");
        let camp = camp_of(&w, band);
        assert!(
            in_pocket(camp),
            "seed {seed}: camp {camp} is off the way in"
        );
        assert!(w.nav.as_ref().unwrap().reach(HOME, camp));
        assert!(
            camps_within(&mut w, band, 3000),
            "seed {seed}: never camped"
        );
    }
}

#[test]
fn a_pocket_with_a_way_in_is_still_a_camp() {
    // The control: the same ring with a gap in it is ground the band can walk to.
    let mut w = territory(4, Some((true, 66)));
    let band = band_set_down(&mut w).expect("a band set out within 12 days");
    let camp = camp_of(&w, band);
    assert!(in_pocket(camp), "camp {camp} is not in the open pocket");
    assert!(w.nav.as_ref().unwrap().reach(HOME, camp));
}

#[test]
fn a_reachable_place_just_outside_a_small_pocket_is_taken_over_the_entry() {
    // The first places looked at lie inside a small sealed pocket; the ones after it are on open
    // ground that can be walked to, and the band camps there, not out at the entry.
    for seed in [1, 2, 4] {
        let mut w = territory(seed, Some((false, 46)));
        let band = band_set_down(&mut w).expect("a band set out within 12 days");
        let camp = camp_of(&w, band);
        assert!(
            !((96..=116).contains(&camp.x) && (36..=46).contains(&camp.y)),
            "seed {seed}: camp {camp} is in the sealed pocket"
        );
        assert!(
            w.nav.as_ref().unwrap().reach(HOME, camp),
            "seed {seed}: {camp} is cut off"
        );
        assert!(camp.y < 100, "seed {seed}: camp {camp} is out at the entry");
    }
}
