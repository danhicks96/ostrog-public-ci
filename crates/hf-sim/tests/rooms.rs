//! A room's stats and its impressiveness (OST-1402).

use hf_sim::houses::room_stats;
use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::society::HousePlan;
use hf_sim::structures::StructureKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

fn plan_of(w: usize, h: usize, x0: i32) -> HousePlan {
    let mut floor = Vec::new();
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            floor.push(TilePos::new(x0 + x, 20, 2).offset(0, y, 0));
        }
    }
    HousePlan {
        floor,
        ..HousePlan::default()
    }
}

#[test]
fn a_bare_hut_scores_below_a_furnished_house() {
    let mut w = World::generate(1021, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.structures.clear();
    w.items.clear();
    let hut = plan_of(3, 2, 10);
    let house = plan_of(4, 4, 30);
    let bare = room_stats(&w, &hut, 3);
    let bare_score = bare.impressiveness();

    let at = |dx, dy| TilePos::new(30 + dx, 20 + dy, 2);
    w.place_structure(StructureKind::Table, at(0, 0), Material::AIR, false);
    w.place_structure(StructureKind::Stool, at(1, 0), Material::AIR, false);
    w.place_structure(StructureKind::Stool, at(2, 0), Material::AIR, false);
    w.place_structure(StructureKind::Lamp, at(3, 3), Material::AIR, true);
    let tidy = room_stats(&w, &house, 2);
    assert!(tidy.light == 1.0 && tidy.furnish > 0.0);
    assert!(
        bare_score < tidy.impressiveness(),
        "{bare_score} vs {}",
        tidy.impressiveness()
    );

    for dx in 0..3 {
        w.drop_item(ItemKind::Log, 1, at(dx, 2));
    }
    let messy = room_stats(&w, &house, 2);
    assert!(messy.clutter > 0.0);
    assert!(messy.impressiveness() < tidy.impressiveness());
}

#[test]
fn a_laid_ground_floor_raises_beauty() {
    use hf_sim::world::Tile;
    let mut w = World::generate(1021, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.structures.clear();
    w.items.clear();
    let plan = plan_of(3, 2, 10);
    let before = room_stats(&w, &plan, 2).beauty;
    // The tile state a ground-level BuildFloor leaves: the tile below the room is built solid.
    for p in plan.floor.iter().copied() {
        let below = p.offset(0, 0, -1);
        w.grid.set(below, Tile::solid(Material::WOOD));
        w.built_of.insert(below, Material::WOOD);
    }
    let after = room_stats(&w, &plan, 2).beauty;
    assert!(after > before + 0.29, "{before} -> {after}");
}

#[test]
fn an_unlit_lamp_gives_no_light() {
    let mut w = World::generate(1021, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.structures.clear();
    w.items.clear();
    let plan = plan_of(3, 2, 10);
    let at = TilePos::new(10, 20, 2);
    w.place_structure(StructureKind::Lamp, at, Material::AIR, false);
    assert_eq!(room_stats(&w, &plan, 2).light, 0.0);
    w.structures[0].active = true;
    assert_eq!(room_stats(&w, &plan, 2).light, 1.0);
}

#[test]
fn a_laid_upper_floor_and_a_figurine_each_raise_beauty() {
    use hf_sim::world::Tile;
    let mut w = World::generate(1021, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.structures.clear();
    w.items.clear();
    let plan = plan_of(3, 2, 10);
    let before = room_stats(&w, &plan, 2).beauty;
    w.drop_item(ItemKind::Figurine, 1, plan.floor[0]);
    let with_figurine = room_stats(&w, &plan, 2);
    assert!(
        (with_figurine.beauty - before - 0.3).abs() < 1e-4,
        "{before}"
    );
    assert_eq!(
        with_figurine.clutter, 0.0,
        "a figurine is not loose clutter"
    );
    // A floor laid on the room tile's own level (an upper storey) counts as laid.
    let mut upper = plan_of(3, 2, 10);
    for p in upper.floor.iter_mut() {
        *p = p.offset(0, 0, 1);
    }
    let bare = room_stats(&w, &upper, 2).beauty;
    for p in upper.floor.iter().copied() {
        w.grid.set(p, Tile::floor(Material::WOOD));
    }
    let laid = room_stats(&w, &upper, 2).beauty;
    assert!(laid > bare + 0.29, "{bare} -> {laid}");
}

#[test]
fn a_body_awaiting_rites_on_the_floor_counts_as_clutter() {
    use hf_sim::setup::WorldSetup;
    use hf_sim::systems::rites::RiteDue;
    let mut w = World::from_setup(&WorldSetup::new(1));
    w.structures.clear();
    w.items.clear();
    let plan = plan_of(3, 2, 10);
    assert_eq!(room_stats(&w, &plan, 2).clutter, 0.0);
    let dead = w.agents[0].id;
    let community = w.communities[0].id;
    w.agents[0].pos = plan.floor[0];
    let due = RiteDue {
        dead,
        community,
        since: w.meta.tick,
        death: hf_sim::ids::EventId(0),
        doer: None,
        away: false,
    };
    w.rites_due.push(due);
    assert_eq!(
        room_stats(&w, &plan, 2).clutter,
        0.25,
        "one body is a quarter of the clutter"
    );
    // A body that died away is not on this floor.
    w.rites_due[0].away = true;
    assert_eq!(room_stats(&w, &plan, 2).clutter, 0.0);
}

/// OST-319: two free beds the same walk away, one in a bare room and one in a furnished, lit
/// room. The tired person takes the better room's bed. The bare one is placed and listed
/// first, so before the room counted it won the tie.
#[test]
fn the_better_room_wins_at_equal_distance() {
    use hf_sim::agents::Species;
    use hf_sim::ids::CommunityId;
    use hf_sim::mind::{Activity, Known};
    use hf_sim::society::Community;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    let mut p = GenParams::small();
    p.width = 96;
    p.height = 96;
    let mut w = World::generate(9, p);
    w.flatten(2, 2, 92, 92, 1);
    w.structures.clear();
    w.items.clear();
    w.meta.tick = TICKS_PER_DAY + 23 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let room_round = |c: TilePos| {
        let mut floor = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                floor.push(c.offset(dx, dy, 0));
            }
        }
        HousePlan {
            floor,
            ..HousePlan::default()
        }
    };
    let (bare, fine) = (TilePos::new(14, 12, 2), TilePos::new(26, 12, 2));
    w.place_structure(StructureKind::Bed, bare, Material::WOOD, false);
    w.place_structure(StructureKind::Bed, fine, Material::WOOD, false);
    for (dx, dy, kind) in [
        (-1, -1, StructureKind::Table),
        (1, -1, StructureKind::Stool),
        (-1, 1, StructureKind::Stool),
    ] {
        w.place_structure(kind, fine.offset(dx, dy, 0), Material::WOOD, false);
    }
    w.place_structure(
        StructureKind::Lamp,
        fine.offset(1, 1, 0),
        Material::AIR,
        true,
    );
    let cid = CommunityId(w.next_community_id);
    w.next_community_id += 1;
    let mut c = Community::new(cid, "Twohouses".into(), TilePos::new(20, 12, 2), 0);
    c.house_sites = vec![bare.offset(-1, -1, 0), fine.offset(-1, -1, 0)];
    c.house_plans = vec![room_round(bare), room_round(fine)];
    w.communities.push(c);
    // The houses are roofed: a room with no cover left is no room (#1649).
    for p in room_round(bare)
        .floor
        .iter()
        .chain(room_round(fine).floor.iter())
    {
        w.roofs.insert(
            *p,
            hf_sim::building::Roof {
                material: Material::THATCH,
                quality: 0.7,
                built: 0,
                snow: 0.0,
            },
        );
    }
    let (bare_room, fine_room) = (
        room_stats(&w, &w.communities[0].house_plans[0], 1).impressiveness(),
        room_stats(&w, &w.communities[0].house_plans[1], 1).impressiveness(),
    );
    assert!(fine_room > bare_room, "{fine_room} vs {bare_room}");

    let spot = TilePos::new(20, 12, 2);
    assert_eq!(spot.dist(bare), spot.dist(fine));
    let id = w.spawn_agent(Species::Person, spot);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let now = w.meta.tick;
    let beds: Vec<_> = w
        .structures
        .iter()
        .filter(|s| s.kind == StructureKind::Bed)
        .map(|s| (s.id, s.pos))
        .collect();
    let a = &mut w.agents[i];
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.needs.rest = 0.1;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    for (sid, at) in &beds {
        a.knowledge
            .note(Known::Structure(*sid), *at, now, StructureKind::Bed as u16);
    }
    let fine_id = beds.iter().find(|(_, at)| *at == fine).unwrap().0;

    w.step();

    assert!(
        matches!(&w.agents[i].activity, Activity::Going { then, .. } if matches!(**then, Activity::Sleeping { bed: Some(b), .. } if b == fine_id)),
        "went to {:?}",
        w.agents[i].activity
    );
}

/// OST-318 (#494): a person who walks in off mud tracks it onto the house floor; off dry
/// grass they bring nothing in. Each entry walks the same four steps: onto the ground outside,
/// onto the doorway, onto the first floor tile, and one more inside. Only the first floor tile
/// takes the mud, and only in a built (roofed) house: a plot only marked out stays clean.
#[test]
fn muddy_feet_dirty_the_floor() {
    use hf_sim::setup::WorldSetup;
    use hf_sim::world::Tile;
    let mut w = World::from_setup(&WorldSetup::new(1));
    w.flatten(2, 2, 60, 60, 1);
    w.structures.clear();
    w.items.clear();
    let dry = plan_of(3, 2, 20);
    let muddy = plan_of(3, 2, 40);
    let plot = plan_of(3, 2, 50);
    w.communities[0].house_plans = vec![dry.clone(), muddy.clone(), plot.clone()];
    // The two houses are built and roofed; the plot is only marked out.
    for p in dry.floor.iter().chain(muddy.floor.iter()) {
        w.roofs.insert(
            *p,
            hf_sim::building::Roof {
                material: Material::THATCH,
                quality: 0.7,
                built: 0,
                snow: 0.0,
            },
        );
    }
    // Mud on the ground just outside the second house's way in, and the plot's.
    w.grid
        .set(TilePos::new(38, 20, 1), Tile::solid(Material::MUD));
    w.grid
        .set(TilePos::new(48, 20, 1), Tile::solid(Material::MUD));
    let walk_in = |w: &mut World, x0: i32| {
        let start = TilePos::new(x0 - 3, 20, 2);
        let a = &mut w.agents[0];
        a.pos = start;
        a.from = start;
        a.move_ticks = 0;
        a.move_total = 0;
        // Paths are walked from the back.
        a.path = vec![
            TilePos::new(x0 + 1, 20, 2),
            TilePos::new(x0, 20, 2),
            TilePos::new(x0 - 1, 20, 2),
            TilePos::new(x0 - 2, 20, 2),
        ];
        for _ in 0..200 {
            hf_sim::systems::movement::step(w);
            if w.agents[0].path.is_empty() && !w.agents[0].is_moving() {
                break;
            }
        }
        assert_eq!(w.agents[0].pos, TilePos::new(x0 + 1, 20, 2));
    };
    for _ in 0..50 {
        walk_in(&mut w, 20);
    }
    assert_eq!(
        room_stats(&w, &dry, 1).dirt,
        0.0,
        "dry grass brings nothing in"
    );
    for _ in 0..50 {
        walk_in(&mut w, 40);
    }
    let dirt = room_stats(&w, &muddy, 1).dirt;
    assert!((dirt - 0.2).abs() <= 0.01, "50 muddy entries: {dirt}");
    assert_eq!(
        w.floor_dirt
            .get(&TilePos::new(41, 20, 2))
            .copied()
            .unwrap_or(0.0),
        0.0,
        "the mud is left on the first floor tile, not carried on inside"
    );
    assert_eq!(
        room_stats(&w, &dry, 1).dirt,
        0.0,
        "the other house stays clean"
    );
    for _ in 0..50 {
        walk_in(&mut w, 50);
    }
    assert_eq!(
        room_stats(&w, &plot, 1).dirt,
        0.0,
        "a plot only marked out, with no roof, is not a floor to dirty"
    );
}

/// OST-317: the room a bed stands in is felt in the morning. One sleeper wakes in a 4-tile hut
/// with beds for 3 and feels cramped; the other wakes in a furnished, lit 16-tile house with beds
/// for 2 and feels it was a fine room. Each thought comes once, from that night's `Slept`, beside
/// `SleptInBed`; a nap or a night out of bed in the same rooms gives neither.
#[test]
fn a_cramped_night_and_a_fine_night_feel_different() {
    use hf_sim::events::{EventKind, Severity};
    use hf_sim::mind::ThoughtKind;
    let mut w = World::generate(1021, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.structures.clear();
    w.items.clear();
    let hut = plan_of(2, 2, 10);
    let house = plan_of(4, 4, 30);
    {
        let c = &mut w.communities[0];
        c.house_sites.clear();
        c.house_plans.clear();
        for p in [&hut, &house] {
            c.house_sites.push(p.floor[0]);
            c.house_plans.push(p.clone());
        }
    }
    // The houses are roofed: a room with no cover left is no room (#1649).
    for p in hut.floor.iter().chain(house.floor.iter()) {
        w.roofs.insert(
            *p,
            hf_sim::building::Roof {
                material: Material::THATCH,
                quality: 0.7,
                built: 0,
                snow: 0.0,
            },
        );
    }
    for p in &hut.floor[..3] {
        w.place_structure(StructureKind::Bed, *p, Material::AIR, false);
    }
    let at = |dx, dy| TilePos::new(30 + dx, 20 + dy, 2);
    w.place_structure(StructureKind::Bed, at(0, 3), Material::AIR, false);
    w.place_structure(StructureKind::Bed, at(1, 3), Material::AIR, false);
    w.place_structure(StructureKind::Table, at(0, 0), Material::AIR, false);
    w.place_structure(StructureKind::Stool, at(1, 0), Material::AIR, false);
    w.place_structure(StructureKind::Stool, at(2, 0), Material::AIR, false);
    w.place_structure(StructureKind::Lamp, at(3, 3), Material::AIR, true);

    let (cramped, fine) = (ids[0], ids[1]);
    // One night for each sleeper in their bed: each `Slept` event, pushed and observed once.
    // Returns each sleeper's event id and the thoughts they then hold, with their sources.
    let night = |w: &mut World, hours: f32, in_bed: bool| {
        let tick = w.meta.tick;
        let mut events = Vec::new();
        let mut eids = Vec::new();
        for (who, bed) in [(cramped, hut.floor[0]), (fine, at(0, 3))] {
            let i = w.agents.iter().position(|a| a.id == who).unwrap();
            w.agents[i].pos = bed;
            w.agents[i].thoughts.list.clear();
            let id = w.events.push(
                tick,
                Some(bed),
                Severity::Minor,
                EventKind::Slept {
                    agent: who,
                    hours,
                    in_bed,
                },
            );
            eids.push(id);
            events.push(
                w.events
                    .pending
                    .iter()
                    .find(|e| e.id == id)
                    .unwrap()
                    .clone(),
            );
        }
        w.last_events = events;
        hf_sim::systems::strain::observe(w);
        let held = |who| {
            w.agents
                .iter()
                .find(|a| a.id == who)
                .unwrap()
                .thoughts
                .list
                .iter()
                .map(|t| (t.kind, t.source))
                .collect::<Vec<_>>()
        };
        (eids, held(cramped), held(fine))
    };
    let count = |list: &[(ThoughtKind, _)], k| list.iter().filter(|t| t.0 == k).count();

    // A full night in bed. Cramped is counted against the beds the room holds (three in four
    // tiles), not against who slept there that night (one).
    let (eids, c, f) = night(&mut w, 8.0, true);
    assert_eq!(
        count(&c, ThoughtKind::SleptCramped),
        1,
        "cramped hut: {c:?}"
    );
    assert!(
        c.contains(&(ThoughtKind::SleptCramped, Some(eids[0]))),
        "the cramped thought comes from that night's Slept: {c:?}"
    );
    assert_eq!(
        count(&c, ThoughtKind::SleptInAFineRoom),
        0,
        "cramped hut: {c:?}"
    );
    assert_eq!(
        count(&f, ThoughtKind::SleptInAFineRoom),
        1,
        "fine house: {f:?}"
    );
    assert!(
        f.contains(&(ThoughtKind::SleptInAFineRoom, Some(eids[1]))),
        "the fine-room thought comes from that night's Slept: {f:?}"
    );
    assert_eq!(count(&f, ThoughtKind::SleptCramped), 0, "fine house: {f:?}");
    // The room thought comes beside the night in a bed, not in place of it.
    assert_eq!(count(&c, ThoughtKind::SleptInBed), 1, "cramped hut: {c:?}");
    assert_eq!(count(&f, ThoughtKind::SleptInBed), 1, "fine house: {f:?}");

    // A nap in the same beds, or a night not in a bed, gives no room thought.
    for (hours, in_bed) in [(4.0, true), (8.0, false)] {
        let (_, c, f) = night(&mut w, hours, in_bed);
        for k in [ThoughtKind::SleptCramped, ThoughtKind::SleptInAFineRoom] {
            assert_eq!(count(&c, k), 0, "{hours}h in bed {in_bed}: {c:?}");
            assert_eq!(count(&f, k), 0, "{hours}h in bed {in_bed}: {f:?}");
        }
    }
}
