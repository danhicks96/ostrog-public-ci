//! Snares (#316): set by someone who has a way with animals, where small game runs or across
//! the way strangers came. Each morning a snare with a hare or a fox near takes it, and is
//! spent; a stranger who walks onto one is caught by the leg.

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, TilePos};
use crate::items::{ItemKind, ItemPlace};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trap {
    pub pos: TilePos,
    pub by: AgentId,
    pub set: u64,
}

/// Where to set the next snare: with `hungry`, by the nearest small game within forty tiles;
/// after strangers have raided this settlement's own store in the last ten days, at the camp side
/// of home toward the band that did it (#1702): only a band this settlement has sighted that is
/// still hostile (not welcomed to eat, not already on its way home), whichever order the world
/// lists the bands in. Another settlement's raid is not a reason to lay a snare here.
pub fn spot(w: &World, home: TilePos, hungry: bool) -> Option<TilePos> {
    let tick = w.meta.tick;
    let raiders: Vec<&str> = w
        .communities
        .iter()
        .filter(|c| !c.dissolved && c.home == home)
        .flat_map(|c| c.hardships.iter())
        .filter(|h| {
            h.1.ends_with("took from the store") && tick.saturating_sub(h.0) < 10 * TICKS_PER_DAY
        })
        .map(|h| {
            h.1.trim_start_matches("strangers from ")
                .trim_end_matches(" took from the store")
        })
        .collect();
    let band = w
        .bands
        .iter()
        .filter(|b| {
            b.sighted
                && !b.welcomed
                && !matches!(b.state, crate::threat::BandState::Leaving)
                && raiders.contains(&b.site_name.as_str())
        })
        .min_by_key(|b| (b.camp.dist(home), b.id));
    if let Some(b) = band {
        let c = b.camp;
        let p = TilePos::new(
            home.x + (c.x - home.x) / 3,
            home.y + (c.y - home.y) / 3,
            home.z,
        );
        let p = w.grid.surface(p.x, p.y);
        if site_ok(w, p) {
            return Some(p);
        }
    }
    if !hungry {
        return None;
    }
    w.agents
        .iter()
        .filter(|a| {
            a.alive
                && matches!(
                    a.species,
                    crate::agents::Species::Hare | crate::agents::Species::Fox
                )
                && a.pos.dist(home) <= 40
                && site_ok(w, a.pos)
                && !w.traps.iter().any(|t| t.pos.dist(a.pos) < 4)
        })
        .min_by_key(|a| (a.pos.dist(home), a.id))
        .map(|a| a.pos)
}

/// Whether a snare can be set at `at` (#1936): ground to stand on, not under water, and no snare
/// already there. Asked when a snare is posted and again when it is set, since the tile may have
/// been built over, flooded or taken by another snare in the meantime.
pub fn site_ok(w: &World, at: TilePos) -> bool {
    w.grid.walkable(at) && !w.grid.get(at).is_water() && !w.traps.iter().any(|t| t.pos == at)
}

/// `i` has set a snare at `at`.
pub fn set(w: &mut World, i: usize, at: TilePos) {
    let tick = w.meta.tick;
    let by = w.agents[i].id;
    w.traps.push(Trap {
        pos: at,
        by,
        set: tick,
    });
    w.agents[i].practise(crate::mind::Skill::Animals, 0.3, &mut w.skill_gains);
    w.events.push(
        tick,
        Some(at),
        Severity::Minor,
        EventKind::SnareSet { agent: by },
    );
}

/// Each hour: a stranger on a snare is caught by the leg; at dawn, a snare with small game
/// within three tiles takes it. A snare is spent when it catches, or after ten days.
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 333 || w.traps.is_empty() {
        return;
    }
    let dawn = tick % TICKS_PER_DAY == 5 * TICKS_PER_HOUR + 333;
    let traps = std::mem::take(&mut w.traps);
    let mut keep = Vec::new();
    for t in traps {
        if tick.saturating_sub(t.set) > 10 * TICKS_PER_DAY {
            continue;
        }
        // A stranger walking onto it.
        if let Some(j) = w
            .agents
            .iter()
            .position(|a| a.alive && a.band.is_some() && a.pos == t.pos)
        {
            crate::systems::health::wound(
                w,
                j,
                crate::body::Part::LEG_L,
                crate::body::WoundKind::Puncture,
                0.35,
                0.1,
                "caught in a snare",
                None,
            );
            let who = w.agents[j].id;
            w.events.push(
                tick,
                Some(t.pos),
                Severity::Notable,
                EventKind::Snared { agent: who },
            );
            continue;
        }
        if dawn {
            let mut r = crate::rng::stream(
                w.meta.seed,
                &[
                    crate::rng::purpose::ANIMALS,
                    0x3160,
                    t.pos.x as u64,
                    t.pos.y as u64,
                    tick,
                ],
            );
            let game = w.agents.iter().position(|a| {
                a.alive
                    && matches!(
                        a.species,
                        crate::agents::Species::Hare | crate::agents::Species::Fox
                    )
                    && a.pos.z == t.pos.z
                    && a.pos.dist(t.pos) <= 3
            });
            if let Some(g) = game {
                if r.gen_bool(0.6) {
                    let animal = w.agents[g].id;
                    // The one death record every other kill leaves (#2020): a `Died` with its
                    // cause, which is what the carrion marker and the chronicle read, so the
                    // hare in the snare is not the one death that leaves no trace. It dies where
                    // the snare is, which is where its meat is laid; `Snared` stays as the
                    // trapper's side of it.
                    w.agents[g].pos = t.pos;
                    crate::systems::life::die(w, animal, "snared".into());
                    w.create_item(ItemKind::RawMeat, 2, ItemPlace::Ground(t.pos), 0.5, "snare");
                    w.events.push(
                        tick,
                        Some(t.pos),
                        Severity::Minor,
                        EventKind::Snared { agent: animal },
                    );
                    continue;
                }
            }
        }
        keep.push(t);
    }
    w.traps = keep;
}
