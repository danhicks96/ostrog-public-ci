//! Rivals: a stranger who fought someone of the valley and lived comes back for them.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn pending(w: &World, f: impl Fn(&EventKind) -> bool) -> usize {
    w.events.pending.iter().filter(|e| f(&e.kind)).count()
}

#[test]
fn a_rival_is_made_comes_back_meets_their_foe_and_falls() {
    let mut w = World::generate(4401, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 12;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.meta.autoplan = false;
    w.ensure_nav();
    let si = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let foe = w.agents[si].id;
    let at = w.grid.surface(45, 45);
    w.agents[si].pos = at;
    // A stranger from place 7 fights them and lives.
    let raider = w.spawn_agent(hf_sim::agents::Species::Person, w.grid.surface(46, 45));
    let ri = w.agents.iter().position(|a| a.id == raider).unwrap();
    w.agents[ri].name = "Brask Holloway".into();
    hf_sim::nemesis::fought(&mut w, si, ri, 7);
    assert_eq!(w.rivals.len(), 1);
    assert_eq!(pending(&w, |k| matches!(k, EventKind::RivalMade { .. })), 1);
    // Gone home.
    w.agents[ri].alive = false;
    // Their people send others; the rival comes with them as the first.
    let newcomer = w.spawn_agent(hf_sim::agents::Species::Person, w.grid.surface(46, 45));
    hf_sim::nemesis::joins_band(&mut w, 7, &[newcomer]);
    let ni = w.agents.iter().position(|a| a.id == newcomer).unwrap();
    assert_eq!(w.agents[ni].name, "Brask Holloway");
    assert_eq!(
        pending(&w, |k| matches!(k, EventKind::RivalReturned { .. })),
        1
    );
    // They find their foe out of doors and have it out, a day on.
    w.meta.tick += TICKS_PER_DAY + 1;
    hf_sim::nemesis::seek(&mut w, &[newcomer], 7);
    assert_eq!(w.rivals[0].meetings, 2);
    assert_eq!(pending(&w, |k| matches!(k, EventKind::RivalMet { .. })), 1);
    assert!(!w.rivals[0].title.is_empty(), "a name earned");
    // And when they fall, it is on record.
    w.events.pending.clear();
    hf_sim::systems::life::die(&mut w, newcomer, "killed".into());
    w.last_events = w.events.pending.clone();
    hf_sim::nemesis::observe(&mut w);
    assert!(!w.rivals[0].alive);
    assert_eq!(pending(&w, |k| matches!(k, EventKind::RivalFell { .. })), 1);
    let _ = foe;
}

/// #1757: a rival of the foe's, come back with a band and standing at (8, 30) on a flat meadow,
/// a day after the last meeting; the foe is at (`foe_x`, 30). Returns the world, the rival's index
/// and the foe's.
fn returned_rival(foe_x: i32) -> (World, usize, usize) {
    let mut w = World::generate(48721, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 2;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.meta.autoplan = false;
    let si = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[si].pos = w.grid.surface(45, 45);
    let raider = w.spawn_agent(hf_sim::agents::Species::Person, w.grid.surface(46, 45));
    let ri = w.agents.iter().position(|a| a.id == raider).unwrap();
    w.agents[ri].name = "Brask Holloway".into();
    hf_sim::nemesis::fought(&mut w, si, ri, 7);
    w.agents[ri].alive = false;
    let newcomer = w.spawn_agent(hf_sim::agents::Species::Person, w.grid.surface(8, 30));
    hf_sim::nemesis::joins_band(&mut w, 7, &[newcomer]);
    let ni = w.agents.iter().position(|a| a.id == newcomer).unwrap();
    w.agents[si].pos = w.grid.surface(foe_x, 30);
    w.meta.tick += TICKS_PER_DAY + 1;
    w.ensure_nav();
    (w, ni, si)
}

/// A wall of granite three levels high on x = 24 from y = 20 to y = 40: a way round it at either
/// end, and no sight through it.
fn wall_between(w: &mut World) {
    for z in 2..=4 {
        for y in 20..=40 {
            w.grid
                .set(TilePos::new(24, y, z), Tile::solid(Material::GRANITE));
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

fn going_to(w: &World, i: usize, to: TilePos) -> bool {
    matches!(w.agents[i].activity, Activity::Going { to: t, .. } if t.dist(to) <= 1)
}

#[test]
fn a_rival_sets_out_for_a_foe_they_can_see() {
    let (mut w, ni, si) = returned_rival(38);
    let id = w.agents[ni].id;
    hf_sim::nemesis::seek(&mut w, &[id], 7);
    assert!(
        going_to(&w, ni, w.agents[si].pos),
        "a foe in sight is gone after"
    );
}

#[test]
fn a_rival_does_not_go_to_the_tile_of_a_foe_they_cannot_see() {
    // The same foe, 28 tiles off behind a wall, with a way round it for anyone who knew.
    let (mut w, ni, si) = returned_rival(38);
    wall_between(&mut w);
    let id = w.agents[ni].id;
    hf_sim::nemesis::seek(&mut w, &[id], 7);
    assert!(
        !matches!(w.agents[ni].activity, Activity::Going { .. }),
        "no pursuit of a foe behind rock: {:?}",
        w.agents[ni].activity
    );
    let _ = si;
}

#[test]
fn a_foe_who_moves_out_of_sight_does_not_move_the_rivals_destination() {
    // In sight the rival sets out for where the foe stands; the wall goes up and the foe moves
    // on: the next search does not follow them.
    let (mut w, ni, si) = returned_rival(38);
    let id = w.agents[ni].id;
    let first = w.agents[si].pos;
    hf_sim::nemesis::seek(&mut w, &[id], 7);
    assert!(going_to(&w, ni, first));
    wall_between(&mut w);
    w.agents[si].pos = w.grid.surface(38, 36);
    w.meta.tick += TICKS_PER_DAY + 1;
    hf_sim::nemesis::seek(&mut w, &[id], 7);
    assert!(
        going_to(&w, ni, first),
        "still bound for where the foe was last seen: {:?}",
        w.agents[ni].activity
    );
    assert!(!going_to(&w, ni, w.agents[si].pos));
}

#[test]
fn a_rival_does_not_start_for_a_foe_beyond_thirty_tiles_even_in_sight() {
    let (mut w, ni, _) = returned_rival(39);
    let id = w.agents[ni].id;
    hf_sim::nemesis::seek(&mut w, &[id], 7);
    assert!(!matches!(w.agents[ni].activity, Activity::Going { .. }));
}

/// #1713: two living rivals of place 7, with different living foes, both gone home by the
/// ordinary departure path. Neither has returned yet.
fn two_rivals() -> World {
    let mut w = World::generate(4407, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 12;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.meta.autoplan = false;
    w.ensure_nav();
    for (n, name) in ["Brask Holloway", "Corv Fenwick"].iter().enumerate() {
        let si = w.agents.iter().position(|a| a.id == ids[n]).unwrap();
        w.agents[si].pos = w.grid.surface(45, 45 + n as i32 * 2);
        let raider = w.spawn_agent(
            hf_sim::agents::Species::Person,
            w.grid.surface(46, 45 + n as i32 * 2),
        );
        let ri = w.agents.iter().position(|a| a.id == raider).unwrap();
        w.agents[ri].name = (*name).into();
        hf_sim::nemesis::fought(&mut w, si, ri, 7);
        hf_sim::systems::society::leave_valley(&mut w, ri);
    }
    assert_eq!(w.rivals.len(), 2);
    w
}

/// One band from `site` comes and goes again without anyone meeting a foe: who, if anyone,
/// took the single rival slot.
fn a_band(w: &mut World, site: u32) -> Option<u32> {
    let newcomer = w.spawn_agent(hf_sim::agents::Species::Person, w.grid.surface(46, 45));
    hf_sim::nemesis::joins_band(w, site, &[newcomer]);
    let ni = w.agents.iter().position(|a| a.id == newcomer).unwrap();
    let who = w.agents[ni].rival;
    hf_sim::systems::society::leave_valley(w, ni);
    w.meta.tick += TICKS_PER_DAY;
    who
}

#[test]
fn the_return_slot_passes_round_the_eligible_rivals_of_a_place() {
    // Both continuously eligible, neither ever meeting their foe again, so meeting recency
    // cannot be what rotates them: the slot simply passes to whoever waited longest.
    let mut w = two_rivals();
    let seq: Vec<Option<u32>> = (0..6).map(|_| a_band(&mut w, 7)).collect();
    assert_eq!(
        seq,
        vec![Some(1), Some(2), Some(1), Some(2), Some(1), Some(2)],
        "no eligible rival starves for coming later in storage"
    );
    assert!(
        w.rivals.iter().all(|r| r.meetings == 1),
        "rotation needed no meeting: {:?}",
        w.rivals.iter().map(|r| r.meetings).collect::<Vec<_>>()
    );

    // Storage order by itself changes nothing.
    let mut w = two_rivals();
    w.rivals.reverse();
    let seq: Vec<Option<u32>> = (0..6).map(|_| a_band(&mut w, 7)).collect();
    assert_eq!(
        seq,
        vec![Some(1), Some(2), Some(1), Some(2), Some(1), Some(2)],
        "reversed storage, same people in the same order"
    );

    // The turn survives a save and reload.
    let mut w = two_rivals();
    assert_eq!(a_band(&mut w, 7), Some(1));
    let bytes = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap();
    let mut w = hf_sim::save::decode(&bytes).unwrap().restore();
    assert_eq!(a_band(&mut w, 7), Some(2), "the other rival was still next");
    assert_eq!(a_band(&mut w, 7), Some(1));

    // Controls: another place takes nobody; a rival whose foe is gone is not eligible, so the
    // one left keeps coming; with nobody eligible the slot stays empty.
    let mut w = two_rivals();
    assert_eq!(a_band(&mut w, 8), None, "another place, no rival of theirs");
    let foe = w.rivals.iter().find(|r| r.id == 1).unwrap().foe;
    let fi = w.agents.iter().position(|a| a.id == foe).unwrap();
    w.agents[fi].alive = false;
    assert_eq!(a_band(&mut w, 7), Some(2));
    assert_eq!(
        a_band(&mut w, 7),
        Some(2),
        "the only eligible rival still returns"
    );
    let foe = w.rivals.iter().find(|r| r.id == 2).unwrap().foe;
    let fi = w.agents.iter().position(|a| a.id == foe).unwrap();
    w.agents[fi].alive = false;
    assert_eq!(a_band(&mut w, 7), None, "nobody eligible, nobody invented");
}

/// Saves are named-field MessagePack, so a rival saved before the return turn was kept (#1713,
/// no `return_turn` key) loads as one who has never taken the slot, and the turns start fresh.
#[test]
fn an_older_save_without_the_return_turn_loads() {
    #[derive(serde::Serialize)]
    struct Before {
        id: u32,
        name: String,
        site: u32,
        foe: hf_sim::ids::AgentId,
        meetings: u32,
        scars: u32,
        wounded_foe: u32,
        title: String,
        alive: bool,
        agent: Option<hf_sim::ids::AgentId>,
        last: u64,
    }
    let mut w = two_rivals();
    assert_eq!(a_band(&mut w, 7), Some(1), "one has already come back");
    for r in &mut w.rivals {
        let old = Before {
            id: r.id,
            name: r.name.clone(),
            site: r.site,
            foe: r.foe,
            meetings: r.meetings,
            scars: r.scars,
            wounded_foe: r.wounded_foe,
            title: r.title.clone(),
            alive: r.alive,
            agent: r.agent,
            last: r.last,
        };
        let mut bytes = Vec::new();
        let mut ser = rmp_serde::Serializer::new(&mut bytes).with_struct_map();
        serde::Serialize::serialize(&old, &mut ser).unwrap();
        let loaded: hf_sim::nemesis::Rival = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(loaded.return_turn, 0);
        r.return_turn = 0;
        assert_eq!(&loaded, r, "everything else as it was");
    }
    let seq: Vec<Option<u32>> = (0..4).map(|_| a_band(&mut w, 7)).collect();
    assert_eq!(seq, vec![Some(1), Some(2), Some(1), Some(2)]);
}
