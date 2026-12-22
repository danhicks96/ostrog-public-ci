//! #1655: a beast eats and is drawn only to food it can get at. Food kept behind granite is not
//! eaten across it, does not draw a beast that has no way in, and does not hold the day's draw
//! once the beast finds it has none; food in a wooden place and food in the open are as before.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

#[derive(Clone, Copy, PartialEq)]
enum Keep {
    Open,
    Granite,
    Wood,
}

/// A flat meadow with a party of two at (30, 30). One store at `open` (home + (-12, 0)) with no
/// wall about it, one at `kept` two tiles east of it, in the open, behind a ring of granite, or
/// in a ring of wood. A fox stands twenty tiles east of home. `meals` fill each stack.
struct Camp {
    w: World,
    open: TilePos,
    kept: TilePos,
    fox: AgentId,
}

fn camp(seed: u64, keep: Keep, kept_first: bool, open_meals: u32, kept_meals: u32) -> Camp {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.agents.retain(|a| a.species == Species::Person);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    let (ox, oy) = (18, 30);
    let (kx, ky) = (ox + 2, oy);
    let wall = match keep {
        Keep::Granite => Some(Material::GRANITE),
        Keep::Wood => Some(Material::WOOD),
        Keep::Open => None,
    };
    if let Some(m) = wall {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let p = w.grid.surface(kx + dx, ky + dy);
                for z in 0..2 {
                    w.grid.set(p.offset(0, 0, z), Tile::solid(m));
                }
            }
        }
    }
    w.rebuild_caches();
    w.found_party(2);
    w.meta.autoplan = false;
    w.ensure_nav();
    // The party's own stores are not part of the staging.
    w.items.retain(|it| !it.kind.is_food());
    let open = w.grid.surface(ox, oy);
    let kept = w.grid.surface(kx, ky);
    let order: [(TilePos, u32); 2] = if kept_first {
        [(kept, kept_meals), (open, open_meals)]
    } else {
        [(open, open_meals), (kept, kept_meals)]
    };
    for (at, n) in order {
        if n > 0 {
            w.drop_item(ItemKind::Meal, n, at);
        }
    }
    let home = w.communities[0].home;
    let fox = w.spawn_agent(Species::Fox, w.grid.surface(home.x + 20, home.y));
    Camp { w, open, kept, fox }
}

fn meals_at(w: &World, p: TilePos) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Meal)
        .filter(|it| matches!(it.place, hf_sim::items::ItemPlace::Ground(q) if q == p))
        .map(|it| it.count)
        .sum()
}

/// A bear at the open stack, drawn to it, with an hour on: what is eaten.
fn raid(keep: Keep, kept_first: bool) -> (u32, u32) {
    let mut c = camp(1655, keep, kept_first, 150, 100);
    let bear = c.w.spawn_agent(Species::Bear, c.open);
    let tick = (c.w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    c.w.meta.tick = tick;
    c.w.creatures.drawn = vec![(bear, c.open, tick + 5 * TICKS_PER_HOUR)];
    hf_sim::creatures::step(&mut c.w);
    (meals_at(&c.w, c.open), meals_at(&c.w, c.kept))
}

/// A swarm of rats at the open stack, drawn to it, with an hour on: what is eaten. A swarm eats
/// two meals where a bear eats six, and squeezes through a wall of wood (#423).
fn rat_raid(keep: Keep, kept_first: bool) -> (u32, u32) {
    let mut c = camp(1655, keep, kept_first, 150, 100);
    let rats = c.w.spawn_agent(Species::Rats, c.open);
    let tick = (c.w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    c.w.meta.tick = tick;
    c.w.creatures.drawn = vec![(rats, c.open, tick + 5 * TICKS_PER_HOUR)];
    hf_sim::creatures::step(&mut c.w);
    (meals_at(&c.w, c.open), meals_at(&c.w, c.kept))
}

#[test]
fn rats_at_the_open_stack_eat_it_and_leave_what_is_behind_granite() {
    for kept_first in [true, false] {
        let (open, kept) = rat_raid(Keep::Granite, kept_first);
        assert_eq!(
            kept, 100,
            "nothing behind granite (kept first: {kept_first})"
        );
        assert_eq!(
            open, 148,
            "two meals of the open stack (kept first: {kept_first})"
        );
    }
}

#[test]
fn rats_at_the_open_stack_eat_through_a_wall_of_wood() {
    for kept_first in [true, false] {
        let (open, kept) = rat_raid(Keep::Wood, kept_first);
        assert_eq!(open + kept, 248, "they eat two (kept first: {kept_first})");
    }
    // Listed first, the stack in the ring of wood is the one they reach for.
    let (open, kept) = rat_raid(Keep::Wood, true);
    assert_eq!((open, kept), (150, 98));
}

#[test]
fn rats_at_the_open_stack_eat_from_a_stack_beside_it_in_the_open() {
    for kept_first in [true, false] {
        let (open, kept) = rat_raid(Keep::Open, kept_first);
        assert_eq!(open + kept, 248, "they eat two (kept first: {kept_first})");
    }
}

#[test]
fn a_bear_at_the_open_stack_eats_it_and_leaves_what_is_behind_granite() {
    for kept_first in [true, false] {
        let (open, kept) = raid(Keep::Granite, kept_first);
        assert_eq!(
            kept, 100,
            "the granite-sealed stack loses nothing (kept first: {kept_first})"
        );
        assert_eq!(
            open, 144,
            "the open stack loses the six the bear eats (kept first: {kept_first})"
        );
    }
}

#[test]
fn a_bear_at_the_open_stack_eats_from_a_stack_beside_it_in_the_open() {
    for kept_first in [true, false] {
        let (open, kept) = raid(Keep::Open, kept_first);
        assert_eq!(open + kept, 244, "it eats six (kept first: {kept_first})");
        assert!(open < 150 || kept < 100);
    }
}

#[test]
fn a_bear_at_the_open_stack_eats_through_a_wall_of_wood() {
    for kept_first in [true, false] {
        let (open, kept) = raid(Keep::Wood, kept_first);
        assert_eq!(open + kept, 244, "it eats six (kept first: {kept_first})");
    }
}

/// The first day on which a fox is drawn to a camp with these stores, within 400 days, and
/// where the draw lands.
fn draw_day(
    keep: Keep,
    kept_first: bool,
    open_meals: u32,
    kept_meals: u32,
) -> Option<(u64, Option<TilePos>)> {
    let mut c = camp(1655, keep, kept_first, open_meals, kept_meals);
    drawing(&mut c, 0..400)
}

fn drawing(c: &mut Camp, days: std::ops::Range<u64>) -> Option<(u64, Option<TilePos>)> {
    let epoch = c.w.meta.epoch;
    for d in days {
        c.w.meta.tick = epoch + (d + 1) * TICKS_PER_DAY + 3 * TICKS_PER_HOUR;
        c.w.events.pending.clear();
        hf_sim::creatures::step(&mut c.w);
        for e in &c.w.events.pending {
            if matches!(e.kind, EventKind::Drawn { .. }) {
                return Some((d, e.at));
            }
        }
        // A drawn beast is let go again so the next day is judged afresh.
        c.w.creatures.drawn.clear();
    }
    None
}

#[test]
fn food_only_behind_granite_draws_no_beast() {
    // With the same food in the open a fox is drawn on some day; sealed, never on any of them.
    let (day, _) = draw_day(Keep::Open, false, 0, 200).expect("the open control draws");
    let mut c = camp(1655, Keep::Granite, false, 0, 200);
    assert!(
        drawing(&mut c, 0..day + 1).is_none(),
        "sealed food draws nobody by day {day}"
    );
    assert!(
        drawing(&mut c, day + 1..400).is_none(),
        "nor on any later day"
    );
}

#[test]
fn open_stores_draw_a_beast_to_the_open_stack_whatever_stands_behind_granite() {
    for kept_first in [true, false] {
        // The sealed stack is the larger, so the old pick (the biggest store) was the sealed one.
        let (day, at) = draw_day(Keep::Open, kept_first, 100, 0).expect("the open control draws");
        let mut c = camp(1655, Keep::Granite, kept_first, 100, 200);
        let (d2, at2) = drawing(&mut c, 0..400).expect("the open store draws a beast");
        assert_eq!(d2, day, "the same day (kept first: {kept_first})");
        assert_eq!(at2, at);
        assert_eq!(at2, Some(c.open), "to the open stack, not the sealed one");
    }
}

#[test]
fn a_target_the_beast_cannot_get_at_does_not_hold_the_slot() {
    for kept_first in [true, false] {
        let (day, _) = draw_day(Keep::Open, kept_first, 200, 0).expect("the open control draws");
        let mut c = camp(1655, Keep::Granite, kept_first, 200, 100);
        // A draw already at the sealed stack, from the day before.
        let epoch = c.w.meta.epoch;
        let before = epoch + day * TICKS_PER_DAY + 3 * TICKS_PER_HOUR;
        c.w.meta.tick = before;
        c.w.creatures.drawn = vec![(c.fox, c.kept, before + 2 * TICKS_PER_DAY)];
        // The hours go by: the fox finds there is no way in and lets it go.
        for h in 1..=3 {
            c.w.meta.tick = before + h * TICKS_PER_HOUR;
            hf_sim::creatures::step(&mut c.w);
        }
        assert!(
            c.w.creatures.drawn.is_empty(),
            "let go (kept first: {kept_first})"
        );
        // The next day's draw is judged afresh and goes to the open stack.
        let (_, at) = drawing(&mut c, day..400).expect("the open store draws a beast");
        assert_eq!(at, Some(c.open));
    }
}

#[test]
fn food_in_a_ring_of_wood_still_draws_a_beast_in() {
    let (day, _) = draw_day(Keep::Open, false, 0, 200).expect("the open control draws");
    let mut c = camp(1655, Keep::Wood, false, 0, 200);
    let (d2, at) = drawing(&mut c, 0..400).expect("a wooden place does not keep a beast out");
    assert_eq!(d2, day);
    assert_eq!(at, Some(c.kept));
}

/// A single post of wood stands two or three tiles east of the kept stack, outside its ring of
/// granite: it is no way in, whichever way round the stacks are listed, and the bear eats the
/// open stack only.
#[test]
fn a_lone_post_outside_the_granite_does_not_open_it() {
    let mut outcomes = vec![];
    for dx in [3, 2] {
        for first in [true, false] {
            let mut c = camp(16, Keep::Granite, first, 150, 100);
            c.w.grid
                .set(c.kept.offset(dx, 0, 0), Tile::solid(Material::WOOD));
            c.w.rebuild_caches();
            c.w.ensure_nav();
            assert!(!c.w.nav.as_ref().unwrap().reach(c.open, c.kept));
            let bear = c.w.spawn_agent(Species::Bear, c.open);
            let t = (c.w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
            c.w.meta.tick = t - 1;
            c.w.creatures.drawn = vec![(bear, c.open, t + 5 * TICKS_PER_HOUR)];
            c.w.step();
            outcomes.push((meals_at(&c.w, c.open), meals_at(&c.w, c.kept)));
        }
    }
    assert_eq!(outcomes, [(144, 100); 4]);
}

/// The same post, and the day's draw: the fox is drawn to the open stack, the larger kept one
/// being no way in.
#[test]
fn a_lone_post_outside_the_granite_does_not_draw_the_fox_in() {
    let mut results = vec![];
    for dx in [3, 2] {
        let mut c = camp(16, Keep::Granite, true, 150, 200);
        c.w.grid
            .set(c.kept.offset(dx, 0, 0), Tile::solid(Material::WOOD));
        c.w.rebuild_caches();
        c.w.ensure_nav();
        let p = c.w.agents.iter().find(|a| a.id == c.fox).unwrap().pos;
        assert!(!c.w.nav.as_ref().unwrap().reach(p, c.kept));
        assert!(c.w.nav.as_ref().unwrap().reach(p, c.open));
        let (_, goal) = drawing(&mut c, 0..400).unwrap();
        results.push(goal == Some(c.open));
    }
    assert_eq!(results, [true, true]);
}
