//! #1705: the season's observance tends the community's shrine, and is recorded as kept at it,
//! only when someone who kept it could see the shrine or walk to it. A shrine walled off from
//! all of them is not attended. Each case is the real noon step with its control.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::justice::Domain;
use hf_sim::mind::activity::Activity;
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::shrines::ShrineSite;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const SHRINE: TilePos = TilePos::new(30, 30, 2);
const WORN: f32 = 0.05;

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// Four people of one community, the first followed in the spirit and sure of the signs, fed for
/// ten days, with a stone shrine at `SHRINE` worn to `WORN`, and the noon of a season's first day
/// come (the first was held last season).
fn staged(seed: u64) -> (World, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = SHRINE;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    let cid = w.communities[0].id;
    w.communities[0].leaders[Domain::Spirit as usize] = Some(ids[0]);
    for id in &ids {
        let i = idx(&w, *id);
        w.agents[i].activity = Activity::Idle;
        w.agents[i]
            .beliefs
            .hold(Topic::DeitySigns, 0.6, 0.6, Source::Culture(0), 0);
    }
    let home = w.communities[0].home;
    w.drop_item(hf_sim::items::ItemKind::Meal, 120, home.offset(3, 3, 0));
    let last = w.meta.tick;
    w.faith.kept.push((cid, last));
    w.place_structure(StructureKind::Shrine, SHRINE, Material::STONE_BLOCK, false);
    w.structures
        .iter_mut()
        .find(|s| s.pos == SHRINE)
        .unwrap()
        .condition = WORN;
    w.faith.shrines.push(ShrineSite {
        community: cid,
        pos: SHRINE,
        since: last,
    });
    assert_eq!(hf_sim::shrines::of(&w, cid), Some(SHRINE));
    w.events.drain();
    (w, ids)
}

/// Stand the four at `at`, one a tile along from the next.
fn stand(w: &mut World, ids: &[AgentId], at: TilePos) {
    for (k, id) in ids.iter().enumerate() {
        let i = idx(w, *id);
        w.agents[i].pos = w.grid.surface(at.x, at.y + k as i32);
        w.agents[i].activity = Activity::Idle;
    }
}

/// A ring of bare granite round the shrine, on its own level, blocking sight and the way in.
fn wall_in(w: &mut World) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                w.grid
                    .set(SHRINE.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

/// Noon on a season's first day, then what the step did: the observance event as `(came,
/// at_shrine)` if there was one, and the shrine's condition.
fn noon(w: &mut World) -> (Option<(u32, bool)>, f32) {
    w.meta.tick = w.meta.epoch + 5 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    assert_eq!(w.calendar().day_of_season, 1, "a season's first day");
    hf_sim::observances::step(w);
    let kept = w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::Observance {
            came, at_shrine, ..
        } => Some((*came, *at_shrine)),
        _ => None,
    });
    let cond = w
        .structures
        .iter()
        .find(|s| s.pos == SHRINE)
        .unwrap()
        .condition;
    (kept, cond)
}

#[test]
fn a_group_beside_the_shrine_keeps_it_there_and_tends_it() {
    // The control: the same group, the same shrine, nothing between them.
    let (mut w, ids) = staged(2853);
    stand(&mut w, &ids, SHRINE.offset(2, -1, 0));
    w.ensure_nav();
    let (kept, cond) = noon(&mut w);
    assert_eq!(kept, Some((3, true)), "kept at the shrine");
    assert_eq!(cond, 1.0, "made good by being used");
}

#[test]
fn a_group_twenty_tiles_off_with_a_way_to_it_still_keeps_it_there() {
    // Out of sight but not out of reach: they can walk to the shrine.
    let (mut w, ids) = staged(2853);
    stand(&mut w, &ids, SHRINE.offset(18, -1, 0));
    w.ensure_nav();
    let (kept, cond) = noon(&mut w);
    assert_eq!(kept, Some((3, true)));
    assert_eq!(cond, 1.0);
}

#[test]
fn a_shrine_walled_off_from_all_of_them_is_not_tended_nor_kept_at() {
    let (mut w, ids) = staged(2853);
    wall_in(&mut w);
    stand(&mut w, &ids, SHRINE.offset(18, -1, 0));
    let (kept, cond) = noon(&mut w);
    assert_eq!(
        kept,
        Some((3, false)),
        "the rite is still kept, but not reported at the shrine"
    );
    assert_eq!(cond, WORN, "nobody was there to tend it");
}

#[test]
fn a_shrine_walled_off_close_by_is_not_tended_either() {
    // Near, but the way in is shut and the wall hides it from them.
    let (mut w, ids) = staged(2853);
    wall_in(&mut w);
    stand(&mut w, &ids, SHRINE.offset(5, -1, 0));
    let (kept, cond) = noon(&mut w);
    assert_eq!(kept, Some((3, false)));
    assert_eq!(cond, WORN);
}

#[test]
fn one_sealed_in_with_the_walled_shrine_cannot_lead_the_rest_from_there() {
    // Changed by #1926: the one who stands inside the ring cannot walk to the others, so they
    // do not keep the rite together. The three outside keep it among themselves, led by one of
    // them, and the shrine, walled off from all of them, is not attended.
    let (mut w, ids) = staged(2853);
    wall_in(&mut w);
    stand(&mut w, &ids, SHRINE.offset(18, -1, 0));
    let lead = idx(&w, ids[0]);
    w.agents[lead].pos = SHRINE;
    let (kept, cond) = noon(&mut w);
    assert_eq!(kept, Some((2, false)));
    assert_eq!(cond, WORN);
}

#[test]
fn nobody_in_range_still_means_no_observance_and_no_tending() {
    // Preserved: everyone beyond the gathering distance, or only the leader within it.
    let (mut w, ids) = staged(2853);
    stand(&mut w, &ids, SHRINE.offset(21, -1, 0));
    w.ensure_nav();
    let (kept, cond) = noon(&mut w);
    assert_eq!(kept, None, "nobody came within reach of the place");
    assert_eq!(cond, WORN);

    let (mut w, ids) = staged(2853);
    stand(&mut w, &ids, SHRINE.offset(21, -1, 0));
    let lead = idx(&w, ids[0]);
    w.agents[lead].pos = SHRINE.offset(2, -1, 0);
    w.ensure_nav();
    let (kept, cond) = noon(&mut w);
    assert_eq!(kept, None, "the leader alone does not make an observance");
    assert_eq!(cond, WORN);
}
