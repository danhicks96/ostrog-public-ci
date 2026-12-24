//! Furniture that keeps what is put on it (#1773): a shelf only means something if what is
//! put on it stays there and is found there.

use hf_sim::houses::free_seat;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{DesignationKind, ResKey};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn territory(seed: u64) -> (World, CommunityId, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 14, 2);
    w.meta.tick = TICKS_PER_HOUR * 7;
    w.rebuild_caches();
    let ids = w.found_party(6);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    w.meta.autoplan = true;
    w.ensure_nav();
    (w, cid, home)
}

/// #1773: a finished Shelf with two tools on its tile, a stockpile 6 tiles off, and a third
/// tool on bare floor beside it. After one game-day, no Haul has been posted for the two on
/// the shelf and they are still on its tile, while the third has been hauled.
#[test]
fn tools_on_a_shelf_stay_there() {
    let (mut w, _cid, home) = territory(1773);
    // Nothing else lying loose to haul first.
    w.items.clear();

    let shelf_pos = home.offset(2, 0, 0);
    w.place_structure(StructureKind::Shelf, shelf_pos, Material::WOOD, false);
    w.drop_item(ItemKind::Tool, 1, shelf_pos);
    w.drop_item(ItemKind::Tool, 1, shelf_pos);

    let stock_pos = home.offset(8, 0, 0);
    w.place_structure(StructureKind::Stockpile, stock_pos, Material::SOIL, true);

    let floor_pos = home.offset(3, 0, 0);
    w.drop_item(ItemKind::Tool, 1, floor_pos);

    w.rebuild_caches();
    w.ensure_nav();

    // Drive only the planner, hourly, across a game-day: what matters here is whether the
    // haul filter leaves the shelf tools alone and posts a Haul for the loose one, not the
    // unrelated behaviour of agents who might otherwise take a spare tool up to work with.
    for _ in 0..(TICKS_PER_DAY / TICKS_PER_HOUR) {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
        hf_sim::systems::settlement::step(&mut w);
    }

    // The two tools on the shelf are still there, and never got a Haul posted for them.
    let shelf_tools: u32 = w
        .items
        .iter()
        .filter(|it| {
            it.kind == ItemKind::Tool && matches!(it.place, ItemPlace::Ground(p) if p == shelf_pos)
        })
        .map(|it| it.count)
        .sum();
    assert_eq!(
        shelf_tools, 2,
        "tools kept on a finished shelf should stay on the shelf"
    );
    assert!(
        !w.designations
            .iter()
            .any(|d| d.kind == DesignationKind::Haul && d.pos == shelf_pos),
        "no Haul should ever be posted for a tool kept on a finished shelf"
    );

    // The tool left on bare floor beside the shelf was loose, and has been hauled (a Haul
    // designation was posted for it, unlike the shelf tools).
    assert!(
        w.designations
            .iter()
            .any(|d| d.kind == DesignationKind::Haul && d.pos == floor_pos),
        "a tool left on bare floor should have been ordered hauled"
    );
}

/// #1773/#980: the tool-in-reach helper used by whittling and mending returns a tool lying on
/// a finished shelf's tile, not only one carried or in a chest.
#[test]
fn a_shelf_tool_is_in_reach_for_whittling() {
    let (mut w, _cid, home) = territory(1774);
    w.items.clear();

    let shelf_pos = home.offset(5, 0, 0);
    w.place_structure(StructureKind::Shelf, shelf_pos, Material::WOOD, false);
    w.drop_item(ItemKind::Tool, 1, shelf_pos);
    w.rebuild_caches();

    let person = home.offset(0, 0, 0);
    assert!(
        hf_sim::systems::work::tool_in_reach(&w, person, 8).is_some(),
        "a tool kept on a finished shelf within 8 tiles should count as in reach"
    );
}

// OST-1307: a free stool or chair can be found and held.

fn put_seat_piece(w: &mut World, kind: StructureKind, p: TilePos) -> hf_sim::ids::StructureId {
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind,
        pos: p,
        material: Material::WOOD,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
    id
}

#[test]
fn free_seat_finds_the_stool_beside_the_table() {
    let mut w = World::generate(1004, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(2);
    let (me, other) = (ids[0], ids[1]);
    let near = TilePos::new(20, 20, 2);
    let table = TilePos::new(24, 20, 2);
    put_seat_piece(&mut w, StructureKind::Table, table);
    // A stool apart from the table, nearest of all, then two beside it.
    let apart = put_seat_piece(&mut w, StructureKind::Stool, TilePos::new(21, 20, 2));
    let s1 = put_seat_piece(&mut w, StructureKind::Stool, TilePos::new(23, 20, 2));
    let s2 = put_seat_piece(&mut w, StructureKind::Stool, TilePos::new(25, 20, 2));
    w.ensure_nav();

    assert_eq!(free_seat(&w, near, 8, false, me).unwrap().0, apart);
    assert_eq!(free_seat(&w, near, 8, true, me).unwrap().0, s1);
    // A reserved seat is skipped, and so is one someone sits on.
    assert!(w
        .reservations
        .acquire_all(other, &[ResKey::Station(s1)], u64::MAX));
    assert_eq!(free_seat(&w, near, 8, true, me).unwrap().0, s2);
    w.reservations.release_all(other);
    let ai = w.agents.iter().position(|a| a.id == other).unwrap();
    w.agents[ai].pos = TilePos::new(23, 20, 2);
    assert_eq!(free_seat(&w, near, 8, true, me).unwrap().0, s2);
    w.agents[ai].pos = TilePos::new(40, 40, 2);

    // A table with one stool, on ground walled off (water here is waded, so only a wall cuts nav): nearest, but not returned.
    let island = TilePos::new(20, 31, 2);
    let far = put_seat_piece(&mut w, StructureKind::Stool, island);
    put_seat_piece(&mut w, StructureKind::Table, TilePos::new(20, 32, 2));
    for dy in -3i32..=3 {
        for dx in -3i32..=3 {
            if dx.abs() == 3 || dy.abs() == 3 || dx.abs() == 2 || dy.abs() == 2 {
                w.grid
                    .set(island.offset(dx, dy, 0), Tile::solid(Material::WOOD));
            }
        }
    }
    w.nav = None;
    w.ensure_nav();
    let near2 = TilePos::new(20, 28, 2);
    let got = free_seat(&w, near2, 8, false, me).map(|s| s.0);
    assert_ne!(got, Some(far));
    assert!(got.is_none());
}

// OST-312: a meal is taken to the table when there is one, unless they are starving.

/// A person, one portion of food on the ground at `food`, and a table with a free stool
/// beside it five tiles off. Nobody else is about.
fn a_meal_and_a_table(seed: u64, hunger: f32) -> (World, usize, TilePos, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_HOUR * 12;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.clear();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let food = TilePos::new(20, 20, 2);
    let table = TilePos::new(25, 20, 2);
    let stool = TilePos::new(25, 21, 2);
    put_seat_piece(&mut w, StructureKind::Table, table);
    put_seat_piece(&mut w, StructureKind::Stool, stool);
    let item = w.create_item(ItemKind::Berries, 3, ItemPlace::Ground(food), 0.6, "test");
    w.ensure_nav();
    let a = &mut w.agents[i];
    a.pos = food;
    a.path.clear();
    a.needs.hunger = hunger;
    a.needs.thirst = 1.0;
    a.needs.rest = 1.0;
    a.activity = hf_sim::mind::Activity::Eating {
        item,
        ticks_left: 15 * hf_sim::time::TICKS_PER_MINUTE as u32,
    };
    a.activity_ticks = 0;
    (w, i, food, stool)
}

fn until_fed(w: &mut World, i: usize) -> Option<TilePos> {
    let before = w.agents[i].last_meal;
    for _ in 0..TICKS_PER_HOUR {
        w.step();
        if w.agents[i].last_meal != before {
            return Some(w.agents[i].pos);
        }
    }
    None
}

#[test]
fn hungry_but_not_starving_eats_at_the_table() {
    let (mut w, i, food, stool) = a_meal_and_a_table(3121, 0.4);
    let at = until_fed(&mut w, i).expect("the meal is eaten within the hour");
    assert_eq!(
        at, stool,
        "the meal ends with them on the stool, not at {food:?}"
    );
    // The portion went with them: the stack they took it from is one short, not gone.
    let left: u32 = w
        .items
        .iter()
        .filter(|it| it.kind == ItemKind::Berries && it.place == ItemPlace::Ground(food))
        .map(|it| it.count)
        .sum();
    assert_eq!(left, 2, "one portion taken to the table, two left");
    // The seat is let go once the meal is done.
    let seat = w.structures.iter().find(|s| s.pos == stool).unwrap().id;
    assert!(w.reservations.holder(ResKey::Station(seat)).is_none());
}

#[test]
fn a_starving_person_eats_where_they_stand() {
    let (mut w, i, food, _) = a_meal_and_a_table(3122, 0.05);
    let at = until_fed(&mut w, i).expect("the meal is eaten within the hour");
    assert_eq!(at, food, "no walk to the table when starving");
}

#[test]
fn the_seat_is_held_through_the_meal() {
    // The lease sweep ends the leases of anyone not at work every 60 ticks; a meal's seat is
    // kept, so nobody else is sent to it while the meal lasts.
    let (mut w, i, _, stool) = a_meal_and_a_table(3123, 0.4);
    let who = w.agents[i].id;
    let seat = w.structures.iter().find(|s| s.pos == stool).unwrap().id;
    let mut seated_ticks = 0;
    for _ in 0..TICKS_PER_HOUR {
        w.step();
        let a = &w.agents[i];
        if a.pos == stool && matches!(a.activity, hf_sim::mind::Activity::Eating { .. }) {
            assert_eq!(
                w.reservations.holder(ResKey::Station(seat)),
                Some(who),
                "the seat is theirs while they eat at it (tick {})",
                w.meta.tick
            );
            seated_ticks += 1;
        } else if seated_ticks > 0 {
            break;
        }
    }
    assert!(
        seated_ticks > 120,
        "a meal at the table spans sweeps: {seated_ticks} ticks"
    );
}

/// OST-313: one person with a meal of berries at their feet by the camp's home (20, 20), and
/// maybe a table with a stool at `table`. Hunger as given. Run until the meal is eaten; the
/// table thoughts they then hold.
fn table_thoughts(seed: u64, hunger: f32, table: Option<TilePos>) -> (bool, bool) {
    use hf_sim::mind::ThoughtKind;
    let (mut w, i, _, _) = a_meal_and_a_table(seed, hunger);
    // The helper's table and stool at (25, 20) and (25, 21): moved, or taken away.
    w.structures
        .retain(|s| !matches!(s.kind, StructureKind::Table | StructureKind::Stool));
    if let Some(t) = table {
        put_seat_piece(&mut w, StructureKind::Table, t);
        put_seat_piece(&mut w, StructureKind::Stool, t.offset(0, 1, 0));
    }
    let home = w.communities[0].home;
    assert!(
        home.x.abs_diff(20) <= 2 && home.y.abs_diff(20) <= 2,
        "camp home {home:?}"
    );
    until_fed(&mut w, i).expect("the meal is eaten within the hour");
    let t = &w.agents[i].thoughts;
    (
        t.has(ThoughtKind::AteAtTable),
        t.has(ThoughtKind::AteWithoutTable),
    )
}

#[test]
fn ate_without_table_stings_only_where_tables_exist() {
    // A camp with no table: a meal off the ground is nothing to mind.
    assert_eq!(table_thoughts(3131, 0.4, None), (false, false), "no table");
    // A table beside the meal: they take it there and sit down to it.
    assert_eq!(
        table_thoughts(3131, 0.4, Some(TilePos::new(25, 20, 2))),
        (true, false),
        "a table close by"
    );
    // The camp's table is 25 tiles off, too far to carry a bowl to: they eat where they
    // stand, and mind it, for the camp has a table.
    assert_eq!(
        table_thoughts(3131, 0.4, Some(TilePos::new(45, 20, 2))),
        (false, true),
        "a table too far to take the meal to"
    );
    // Starving: they eat where they stand and do not mind where.
    assert_eq!(
        table_thoughts(3131, 0.05, Some(TilePos::new(25, 20, 2))),
        (false, false),
        "starving"
    );
}

#[test]
fn sitting_on_a_stool_restores_comfort() {
    use hf_sim::mind::{Activity, Stay};
    use hf_sim::structures::StructureKind::{Chair, Stool, Table};

    let (mut camp, cid, home) = territory(490);
    let i = camp
        .agents
        .iter()
        .position(|a| a.community == Some(cid))
        .unwrap();
    let p = home.offset(2, 0, 0);
    camp.structures.retain(|s| s.pos != p);
    camp.agents[i].pos = p;
    camp.agents[i].from = p;
    let hours = 2 * TICKS_PER_HOUR;
    let stay = |why| Activity::Staying {
        why,
        ticks_left: hours as u32,
    };
    // Hold the activity fixed and exercise the real needs stripes. No meal
    // finishes during this comparison, so the food cannot add comfort.
    let after = |activity, furniture: Option<(StructureKind, f32)>, start: f32| {
        let mut w = camp.clone();
        w.agents[i].activity = activity;
        w.agents[i].needs.comfort = start;
        if let Some((kind, progress)) = furniture {
            w.place_structure(kind, p, Material::WOOD, false);
            w.structures.last_mut().unwrap().progress = progress;
        }
        for _ in 0..hours {
            w.meta.tick += 1;
            hf_sim::systems::needs::step(&mut w);
        }
        w.agents[i].needs.comfort
    };
    let stool = Some((Stool, 1.0));
    let chair = Some((Chair, 1.0));
    let bare = after(stay(Stay::AtHearth), None, 0.5);
    let seated = after(stay(Stay::AtHearth), stool, 0.5);
    assert!(bare < 0.5 && seated > 0.5, "ground {bare}, stool {seated}");
    assert!((seated - 0.5 - 2.0 / 12.0).abs() < 0.00001);
    let warming = after(stay(Stay::Warming), chair, 0.5);
    assert!((warming - 0.75).abs() < 0.00001);
    let meal = Activity::Eating {
        item: hf_sim::ids::ItemId(490),
        ticks_left: hours as u32,
    };
    assert_eq!(after(meal, stool, 0.5), seated);
    assert_eq!(after(stay(Stay::Warming), chair, 0.99), 1.0);
    assert_eq!(after(stay(Stay::Dazed), stool, 0.5), bare);
    assert_eq!(after(stay(Stay::AtHearth), Some((Stool, 0.9)), 0.5), bare);
    assert_eq!(after(stay(Stay::AtHearth), Some((Table, 1.0)), 0.5), bare);
    let asleep = Activity::Sleeping {
        bed: None,
        until: camp.meta.tick + hours,
    };
    assert_eq!(after(asleep.clone(), chair, 0.5), after(asleep, None, 0.5));
}

/// #1785: one hungry person with a meal at their feet at (20, 20). A seat with a table beside it
/// two tiles east, and/or one four tiles west; with `wall`, a long granite wall between the
/// eastern seat and the meal, so that the way round is far over the walk taken to a meal.
/// Returns where the meal ends and the two stools' tiles.
fn two_seats(seed: u64, near: bool, open: bool, wall: bool) -> (Option<TilePos>, TilePos, TilePos) {
    let (mut w, i, food, _) = a_meal_and_a_table(seed, 0.4);
    w.structures
        .retain(|s| !matches!(s.kind, StructureKind::Table | StructureKind::Stool));
    let (behind, beside) = (food.offset(2, 0, 0), food.offset(-4, 0, 0));
    for (on, stool) in [(near, behind), (open, beside)] {
        if on {
            put_seat_piece(&mut w, StructureKind::Table, stool.offset(0, -1, 0));
            put_seat_piece(&mut w, StructureKind::Stool, stool);
        }
    }
    if wall {
        for y in 4..=40 {
            for z in 2..=3 {
                w.grid.set(
                    TilePos::new(food.x + 1, y, z),
                    Tile::solid(Material::GRANITE),
                );
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    (until_fed(&mut w, i), behind, beside)
}

/// The nearer seat is behind a wall, eighteen or more steps round; the other is four steps off in
/// the open. The meal is taken at the one that can be walked to, not on the ground.
#[test]
fn a_seat_too_far_round_a_wall_gives_way_to_the_next_one() {
    let (at, behind, beside) = two_seats(3141, true, true, true);
    assert_eq!(at, Some(beside), "at the open seat, not at {behind:?}");
}

/// The controls: with only the walled seat the meal is eaten where it lay; with only the open one,
/// or the wall gone, the nearer seat is used as before.
#[test]
fn the_nearest_seat_in_reach_is_still_the_one_and_a_far_one_alone_is_not() {
    let food = TilePos::new(20, 20, 2);
    let (at, _, _) = two_seats(3141, true, false, true);
    assert_eq!(at, Some(food), "only a seat too far round: no table");
    let (at, _, beside) = two_seats(3141, false, true, false);
    assert_eq!(at, Some(beside), "only the open seat");
    let (at, behind, _) = two_seats(3141, true, true, false);
    assert_eq!(at, Some(behind), "the wall gone: the nearer seat");
}
