//! #1926: a follower sealed away from the gathering does not take part in it. (Staging from #1705's.)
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

/// A ring of granite round `at`, shutting off whoever stands in it.
fn seal(w: &mut World, at: TilePos) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                w.grid
                    .set(at.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
            }
        }
    }
}

#[test]
fn a_follower_sealed_in_granite_is_not_counted_as_attending() {
    let (mut w, ids) = staged(2853);
    stand(&mut w, &ids, SHRINE.offset(2, -1, 0));
    let i = idx(&w, ids[3]);
    let cell = TilePos::new(SHRINE.x + 8, SHRINE.y + 8, 2);
    w.agents[i].pos = cell;
    seal(&mut w, cell);
    w.rebuild_caches();
    w.ensure_nav();
    let before = w.agents[i].beliefs.lean(Topic::DeitySigns);
    let (kept, _) = noon(&mut w);
    assert_eq!(kept.map(|k| k.0), Some(2), "two followers came, not three");
    assert_eq!(
        w.agents[i].beliefs.lean(Topic::DeitySigns),
        before,
        "no experience for the sealed one"
    );
}

#[test]
fn control_the_same_follower_unsealed_attends() {
    let (mut w, ids) = staged(2853);
    stand(&mut w, &ids, SHRINE.offset(2, -1, 0));
    let i = idx(&w, ids[3]);
    w.agents[i].pos = TilePos::new(SHRINE.x + 8, SHRINE.y + 8, 2);
    w.rebuild_caches();
    w.ensure_nav();
    let (kept, _) = noon(&mut w);
    assert_eq!(kept.map(|k| k.0), Some(3));
}
