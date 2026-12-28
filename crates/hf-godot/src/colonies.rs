//! One read-only view of local communities for the observer's map.
use godot::prelude::*;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::World;
use std::collections::BTreeMap;

struct Camp<'a> {
    name: &'a str,
    home: TilePos,
    local: Vec<TilePos>,
    away: usize,
    activity: BTreeMap<&'static str, usize>,
}

// Match SimHost::explored(-1, z) and the discovery overlay's 8-tile cells.
fn visible(w: &World, p: TilePos, discovery: bool) -> bool {
    w.grid.in_bounds(p)
        && (!discovery
            || w.communities
                .iter()
                .find(|c| !c.dissolved)
                .is_some_and(|c| c.explored.contains(&(p.x >> 3, p.y >> 3, p.z))))
}

fn camps(w: &World, discovery: bool) -> BTreeMap<CommunityId, Camp<'_>> {
    let mut rows = BTreeMap::new();
    for c in &w.communities {
        if !c.dissolved && visible(w, c.home, discovery) {
            rows.insert(
                c.id,
                Camp {
                    name: &c.name,
                    home: c.home,
                    local: Vec::new(),
                    away: 0,
                    activity: BTreeMap::new(),
                },
            );
        }
    }
    let hidden = hf_sim::view::known::unfound(w);
    for (a, away) in w
        .agents
        .iter()
        .map(|a| (a, false))
        .chain(w.overworld.away.iter().map(|a| (a, true)))
    {
        if !a.alive || a.species != hf_sim::agents::Species::Person || hidden.contains(&a.id) {
            continue;
        }
        let Some(row) = a.community.and_then(|cid| rows.get_mut(&cid)) else {
            continue;
        };
        if away {
            if !discovery {
                row.away += 1;
            }
        } else if visible(w, a.pos, discovery) {
            row.local.push(a.pos);
            use hf_sim::mind::Activity;
            let doing = match &a.activity {
                Activity::Working { .. } => "working",
                Activity::Going { .. } | Activity::Wandering { .. } => "moving",
                Activity::Foraging { .. } => "foraging",
                Activity::Eating { .. } | Activity::Drinking { .. } => "eating or drinking",
                Activity::Giving { .. } => "sharing food",
                Activity::Talking { .. } => "talking",
                Activity::Mourning { .. } => "mourning",
                Activity::Smashing { .. } => "breaking things",
                Activity::Sleeping { .. } => "asleep",
                Activity::Idle | Activity::Loitering { .. } | Activity::Fetching { .. } => "idle",
                Activity::Staying { .. } | Activity::Down { .. } => a.activity.name(),
            };
            *row.activity.entry(doing).or_default() += 1;
        }
    }
    rows.retain(|_, r| !r.local.is_empty() || r.away > 0);
    rows
}

fn point(p: TilePos) -> Vector3i {
    Vector3i::new(p.x, p.y, p.z)
}

pub(super) fn rows(w: &World, discovery: bool) -> VarArray {
    let mut out = VarArray::new();
    for (cid, c) in camps(w, discovery) {
        let mut row = VarDictionary::new();
        row.set("id", cid.0 as i64);
        row.set("name", &GString::from(c.name));
        row.set("home", point(c.home));
        row.set("away", c.away as i64);
        let mut actions: Vec<_> = c.activity.into_iter().collect();
        actions.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
        let mut labels = PackedStringArray::new();
        for (what, n) in actions {
            labels.push(&GString::from(format!("{n} {what}").as_str()));
        }
        row.set("activity", &labels);
        let mut positions = PackedVector3Array::new();
        for p in c.local {
            positions.push(Vector3::new(p.x as f32, p.y as f32, p.z as f32));
        }
        row.set("people", &positions);
        out.push(&row.to_variant());
    }
    out
}

// A bounded relief image. Unknown surface cells have one flat color in discovery view.
pub(super) fn relief(w: &World, discovery: bool) -> Vec<u8> {
    const SIDE: i32 = 128;
    let mut rgb = Vec::with_capacity((SIDE * SIDE * 3) as usize);
    let g = &w.grid;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let p = g.surface(
                (2 * x + 1) * g.width / (2 * SIDE),
                (2 * y + 1) * g.height / (2 * SIDE),
            );
            let below = p.offset(0, 0, -1);
            let color = if !visible(w, p, discovery) {
                [15, 30, 39]
            } else if g.get(p).is_water()
                || (visible(w, below, discovery) && g.get(below).is_water())
            {
                [39, 88, 114]
            } else {
                let h = (p.z + 4).clamp(0, 20) as u8;
                [39 + 5 * h, 62 + 4 * h, 57 + 2 * h]
            };
            rgb.extend_from_slice(&color);
        }
    }
    rgb
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_move_and_dissolution_keep_distinct_homes_and_hide_the_lost() {
        let mut w = World::opening_world(7);
        let id = w.agents[0].id;
        let old = w.agents[0].community.unwrap();
        let p = w.grid.surface(12, 15);
        let new = w.found_community(p);
        w.join_community(id, new);
        let lost = hf_sim::view::known::unfound(&w)[0];
        w.join_community(lost, new);
        let before = hf_sim::digest::digest(&w);
        let rows = camps(&w, false);
        assert!(rows.contains_key(&old));
        assert_eq!(rows[&new].home, p);
        assert_eq!(rows[&new].local, vec![w.agents[0].pos]);
        assert_eq!(rows[&new].activity.values().sum::<usize>(), 1);
        assert_eq!(before, hf_sim::digest::digest(&w));
        let gone = w.agents.remove(0);
        w.overworld.away.push(gone);
        let away = camps(&w, false);
        assert_eq!(away[&new].away, 1);
        assert!(away[&new].local.is_empty());
        let back = w.overworld.away.pop().unwrap();
        w.agents.insert(0, back);
        w.communities
            .iter_mut()
            .find(|c| c.id == old)
            .unwrap()
            .explored
            .clear();
        assert!(camps(&w, true).is_empty());
        assert!(relief(&w, true).chunks_exact(3).all(|v| v == [15, 30, 39]));
        let q = w.grid.surface(45, 45);
        w.communities.iter_mut().find(|c| c.id == new).unwrap().home = q;
        assert_eq!(camps(&w, false)[&new].home, q);
        w.communities
            .iter_mut()
            .find(|c| c.id == new)
            .unwrap()
            .dissolved = true;
        assert!(!camps(&w, false).contains_key(&new));
    }
}
