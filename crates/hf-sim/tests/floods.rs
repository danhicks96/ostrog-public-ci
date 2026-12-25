//! #393: the waters rise with the weather. Rain on a body's catchment raises it by what that
//! ground gathers for its size: a stream fed by the whole valley floor rises fast and goes over
//! its banks, a pond on a hilltop barely moves.

use hf_sim::floods::{self, Body};
use hf_sim::ids::TilePos;
use hf_sim::systems::weather::Sky;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn water_tile() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER),
    }
}

/// The whole map flat at level 1 (people stand at 2); a stream two wide across it at y 30 and
/// 31; a hill of three levels at x and y 10 to 14 with a pond three across on its top.
fn valley(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(40, 45, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    for y in 30..=31 {
        for x in 2..=61 {
            w.grid.set(TilePos::new(x, y, 2), water_tile());
        }
    }
    for y in 10..=14 {
        for x in 10..=14 {
            for z in 2..=4 {
                w.grid
                    .set(TilePos::new(x, y, z), Tile::solid(Material::SOIL));
            }
        }
    }
    for y in 11..=13 {
        for x in 11..=13 {
            w.grid.set(TilePos::new(x, y, 5), water_tile());
        }
    }
    w.rebuild_caches();
    floods::survey(&mut w);
    w
}

fn body_at(w: &World, p: TilePos) -> &Body {
    w.waters
        .bodies
        .iter()
        .find(|b| b.tiles.contains(&p))
        .expect("a surveyed body there")
}

fn weather(w: &mut World, sky: Sky, temp: f32) {
    let mut wx = w.weather;
    wx.sky = sky;
    wx.drizzle = false;
    wx.temperature_c = temp;
    w.force_weather = Some(wx);
}

fn hours(w: &mut World, n: u64) {
    for _ in 0..n * TICKS_PER_HOUR {
        w.step();
    }
}

fn flooded_from(w: &World, p: TilePos) -> usize {
    let i = w
        .waters
        .bodies
        .iter()
        .position(|b| b.tiles.contains(&p))
        .unwrap() as u16;
    w.waters.flood_of.values().filter(|b| **b == i).count()
}

#[test]
fn the_stream_gathers_more_than_the_hilltop_pond() {
    let w = valley(3931);
    let stream = body_at(&w, TilePos::new(30, 30, 2));
    let pond = body_at(&w, TilePos::new(12, 12, 5));
    assert_eq!(stream.kind, floods::WaterKind::Stream);
    assert_eq!(pond.kind, floods::WaterKind::Pond);
    assert!(
        stream.gathers() > 5.0 * pond.gathers(),
        "the valley floor drains to the stream: it gathers {:.1} times its size, the pond {:.1}",
        stream.gathers(),
        pond.gathers()
    );
}

#[test]
fn the_same_storm_raises_the_stream_more_than_the_pond() {
    let mut w = valley(3932);
    weather(&mut w, Sky::Storm, 20.0);
    hours(&mut w, 6);
    let s = TilePos::new(30, 30, 2);
    let p = TilePos::new(12, 12, 5);
    let (stream, pond) = (body_at(&w, s).stage, body_at(&w, p).stage);
    assert!(
        stream >= 1.0 && stream > 3.0 * pond,
        "six hours of storm: the stream stands {stream:.2} levels up, the pond {pond:.2}"
    );
    assert!(
        flooded_from(&w, s) > 20,
        "the stream is over its banks: {} tiles",
        flooded_from(&w, s)
    );
    assert!(
        flooded_from(&w, p) <= 4,
        "the pond barely moves: {} tiles",
        flooded_from(&w, p)
    );
    // A drizzle for the same hours raises the stream less than the storm did.
    let mut d = valley(3932);
    weather(&mut d, Sky::Rain, 20.0);
    let mut wx = d.force_weather.unwrap();
    wx.drizzle = true;
    d.force_weather = Some(wx);
    hours(&mut d, 6);
    let drizzled = body_at(&d, s).stage;
    assert!(
        drizzled < stream / 3.0,
        "a drizzle raised the stream {drizzled:.2}, the storm {stream:.2}"
    );
    // Dry weather after: the stream falls back and its flood drains.
    weather(&mut w, Sky::Clear, 20.0);
    hours(&mut w, 72);
    assert!(
        w.flooded.is_empty(),
        "three dry days later {} tiles are still under water",
        w.flooded.len()
    );
    assert!(w.grid.get(s).is_water(), "the stream itself is still there");
}

thread_local! {
    static SPRING: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Peak stage of the stream through `thaw` hours of spring after `snow` hours of snowfall.
fn spring_after(snow: u64, thaw: u64) -> (f32, usize, f32) {
    let mut w = valley(3933);
    let s = TilePos::new(30, 30, 2);
    weather(&mut w, Sky::Snow, -5.0);
    hours(&mut w, snow);
    let lying = w.waters.snow;
    assert!(
        body_at(&w, s).stage.abs() < 0.01,
        "snow lies; it does not run to the stream"
    );
    weather(&mut w, Sky::Clear, 10.0);
    let (mut peak, mut flood) = (0.0f32, 0usize);
    for _ in 0..thaw {
        for _ in 0..TICKS_PER_HOUR {
            w.step();
            for e in &w.last_events {
                if let hf_sim::events::EventKind::HighWater { spring, .. } = e.kind {
                    assert!(spring, "the thaw's flood is the spring flood");
                    SPRING.with(|c| c.set(c.get() + 1));
                }
            }
        }
        peak = peak.max(body_at(&w, s).stage);
        flood = flood.max(flooded_from(&w, s));
    }
    assert!(w.waters.snow <= 0.0, "the thaw took it all");
    (peak, flood, lying)
}

#[test]
fn a_heavy_winter_brings_a_spring_flood() {
    let (heavy, heavy_flood, lying) = spring_after(60, 48);
    assert!(
        lying >= 55.0,
        "sixty hours of snow lie on the ground: {lying}"
    );
    assert!(
        SPRING.with(|c| c.get()) >= 1,
        "the spring flood is on record"
    );
    let (light, light_flood, _) = spring_after(8, 48);
    assert!(
        heavy >= 1.5 && heavy_flood > 50,
        "after a heavy winter the thaw floods the stream: {heavy:.2} levels up, {heavy_flood} tiles"
    );
    assert!(
        light < heavy / 2.0 && light_flood < heavy_flood / 2,
        "a light winter's thaw: {light:.2} levels, {light_flood} tiles; a heavy one's {heavy:.2}"
    );
}

/// The valley with a floodplain south of the stream: x 20 to 40, y 33 to 38, a level lower
/// than the ground round it (people stand at 1 there), joined to the stream at y 32.
fn with_floodplain(seed: u64) -> World {
    let mut w = valley(seed);
    for y in 32..=38 {
        for x in 20..=40 {
            let mut t = Tile::AIR;
            t.flags = TileFlags::NONE;
            w.grid.set(TilePos::new(x, y, 1), t);
            w.grid
                .set(TilePos::new(x, y, 0), Tile::solid(Material::SOIL));
        }
    }
    w.rebuild_caches();
    floods::survey(&mut w);
    w
}

#[test]
fn a_spate_fills_the_floodplain_first_carries_off_what_lies_there_and_leaves_a_pond() {
    use hf_sim::events::EventKind;
    use hf_sim::items::ItemKind;
    let mut w = with_floodplain(3934);
    let s = TilePos::new(30, 30, 2);
    let plain = TilePos::new(30, 36, 1);
    let bank = TilePos::new(30, 28, 2);
    w.drop_item(ItemKind::Log, 3, plain);
    weather(&mut w, Sky::Storm, 20.0);
    let mut first: Option<Vec<TilePos>> = None;
    let mut carried = 0;
    let mut deep_plain = false;
    let mut high = 0;
    for _ in 0..14 {
        for _ in 0..TICKS_PER_HOUR {
            w.step();
            for e in &w.last_events {
                if let EventKind::CarriedOff { things, .. } = e.kind {
                    carried += things;
                }
                if let EventKind::HighWater { spring, .. } = e.kind {
                    assert!(!spring, "a storm's flood is not the spring flood");
                    high += 1;
                }
            }
        }
        if first.is_none() && !w.flooded.is_empty() {
            first = Some(w.flooded.iter().copied().collect());
        }
        deep_plain |= hf_sim::systems::hazards::under_water(&w, plain);
    }
    let first = first.expect("the storm put the stream over its banks");
    assert!(
        first.iter().all(|p| p.z == 1),
        "the low ground floods first: {first:?}"
    );
    assert!(
        body_at(&w, s).stage >= floods::SPATE,
        "fourteen hours of storm: the stream is in spate ({:.2})",
        body_at(&w, s).stage
    );
    assert!(
        w.grid.get(plain).is_water(),
        "the floodplain is under water"
    );
    assert!(
        deep_plain,
        "in spate the floodplain's water is over a person's head"
    );
    assert!(
        hf_sim::systems::hazards::under_water(&w, s),
        "the shallow stream cannot be forded in spate"
    );
    assert!(
        !w.items
            .iter()
            .any(|it| it.place == hf_sim::items::ItemPlace::Ground(plain)),
        "the logs on the floodplain were carried off"
    );
    assert_eq!(carried, 3, "on record");
    assert_eq!(high, 1, "the high water is on record once");
    assert!(w.grid.get(bank).is_water(), "and then the bank");
    // The storm passes: the bank drains, the hollow keeps a pond.
    weather(&mut w, Sky::Clear, 20.0);
    hours(&mut w, 72);
    assert!(
        !w.grid.get(bank).is_water(),
        "the bank level with the stream drained"
    );
    assert!(w.flooded.is_empty(), "{} still flooded", w.flooded.len());
    assert!(
        w.grid.get(plain).is_water() && w.waters.left.contains_key(&plain),
        "the floodplain, lower than the stream, keeps a pond"
    );
    assert!(
        !hf_sim::systems::hazards::under_water(&w, plain)
            && !hf_sim::systems::hazards::under_water(&w, s),
        "out of spate nothing is over a head"
    );
}

#[test]
fn a_creek_runs_dry_in_a_long_dry_spell_and_comes_back_after_rain() {
    use hf_sim::events::EventKind;
    let mut w = valley(3935);
    let s = TilePos::new(30, 30, 2);
    let mut said = Vec::new();
    let watch = |w: &mut World, n: u64, said: &mut Vec<&'static str>| {
        for _ in 0..n * TICKS_PER_HOUR {
            w.step();
            for e in &w.last_events {
                match e.kind {
                    EventKind::RanDry { .. } => said.push("dry"),
                    EventKind::RanAgain { .. } => said.push("again"),
                    _ => {}
                }
            }
        }
    };
    // Two days of summer heat: still running.
    weather(&mut w, Sky::Clear, 25.0);
    watch(&mut w, 48, &mut said);
    assert!(w.grid.get(s).is_water(), "two dry days do not dry a stream");
    // Five more: dry.
    watch(&mut w, 120, &mut said);
    assert!(
        !w.grid.get(s).is_water(),
        "a week without rain: the stream is dry ({:.2})",
        body_at(&w, s).stage
    );
    assert!(w.grid.walkable(s), "its bed can be walked");
    assert_eq!(said, ["dry"]);
    // A day of rain brings it back.
    weather(&mut w, Sky::Rain, 15.0);
    watch(&mut w, 12, &mut said);
    assert!(w.grid.get(s).is_water(), "the rain brought it back");
    assert_eq!(said, ["dry", "again"]);
}

/// One person standing awake in the open at `at` for `day_hours` hours, so they see what the
/// water does within sight of them.
fn look_on(w: &mut World, at: TilePos, day_hours: u32) {
    w.meta.autoplan = false;
    // Their camp is where they stand, so they have no reason to walk off to the valley's
    // usual founding ground.
    w.meta.founding_site = at;
    let ids = w.found_party(1);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].pos = at;
    w.agents[i].from = at;
    w.agents[i].path.clear();
    // Fed, watered and rested, so nothing takes them from the spot.
    w.agents[i].needs.hunger = 1.0;
    w.agents[i].needs.thirst = 1.0;
    w.agents[i].needs.rest = 1.0;
    w.agents[i].activity = hf_sim::mind::Activity::Loitering {
        ticks_left: day_hours * TICKS_PER_HOUR as u32,
    };
    w.rebuild_caches();
}

#[test]
fn people_keep_homes_and_fields_off_ground_they_have_seen_flooded() {
    let mut w = valley(3936);
    let bank = TilePos::new(30, 28, 2);
    let far = TilePos::new(45, 50, 2);
    let none = std::collections::BTreeSet::new();
    assert!(hf_sim::grounds::open_ground(&w, bank, &none, true));
    // Someone is by the stream, in sight of the bank, while the storm breaks over it.
    look_on(&mut w, TilePos::new(30, 20, 2), 20);
    weather(&mut w, Sky::Storm, 20.0);
    hours(&mut w, 8);
    assert!(w.grid.get(bank).is_water(), "the storm flooded the bank");
    weather(&mut w, Sky::Clear, 20.0);
    hours(&mut w, 72);
    assert!(!w.grid.get(bank).is_water(), "and it drained");
    assert!(
        !hf_sim::grounds::open_ground(&w, bank, &none, true),
        "no field or stockpile below the high-water line"
    );
    assert!(hf_sim::grounds::open_ground(&w, far, &none, true));
    let plan = hf_sim::houses::new_house(&w, bank, far, 3, 1).expect("a house somewhere");
    assert!(
        plan.floor.iter().all(|p| !w.waters.flooded_once(p.x, p.y)),
        "the new house stands above the high-water line"
    );
}

#[test]
fn a_flood_nobody_saw_leaves_nothing_on_the_high_water_line() {
    // #1711: the same storm and the same drain as above, with nobody in the valley to watch it.
    // A party that comes later is shown no line it never saw: the bank is open ground and a
    // house goes where it would have.
    let bank = TilePos::new(30, 28, 2);
    let far = TilePos::new(45, 50, 2);
    let none = std::collections::BTreeSet::new();
    let storm_then_drain = |w: &mut World| {
        weather(w, Sky::Storm, 20.0);
        hours(w, 8);
        assert!(w.grid.get(bank).is_water(), "the storm flooded the bank");
        weather(w, Sky::Clear, 20.0);
        hours(w, 72);
        assert!(!w.grid.get(bank).is_water(), "and it drained");
    };
    // Control: the same hours with no storm.
    let mut calm = valley(3936);
    weather(&mut calm, Sky::Clear, 20.0);
    hours(&mut calm, 80);
    let plan = hf_sim::houses::new_house(&calm, bank, far, 3, 1).expect("a house somewhere");

    let mut empty = valley(3936);
    storm_then_drain(&mut empty);
    assert!(
        empty.waters.high_water.is_empty(),
        "nobody was there: {} columns on the line",
        empty.waters.high_water.len()
    );
    assert!(!empty.waters.flooded_once(bank.x, bank.y));
    assert!(hf_sim::grounds::open_ground(&empty, bank, &none, true));
    let after = hf_sim::houses::new_house(&empty, bank, far, 3, 1).expect("a house somewhere");
    assert_eq!(after.floor, plan.floor, "a house goes where it would have");
}

#[test]
fn water_still_standing_when_someone_comes_by_goes_on_the_line() {
    // #1711: a flood that nobody saw rise is seen if it is still there when a person is in
    // sight of it: they have seen it flooded, and the line takes it from that hour.
    let mut w = valley(3936);
    let bank = TilePos::new(30, 28, 2);
    weather(&mut w, Sky::Storm, 20.0);
    hours(&mut w, 8);
    assert!(w.grid.get(bank).is_water(), "the storm flooded the bank");
    assert!(
        w.waters.high_water.is_empty(),
        "nobody has seen it yet: {} columns on the line",
        w.waters.high_water.len()
    );
    look_on(&mut w, TilePos::new(30, 20, 2), 20);
    hours(&mut w, 2);
    assert!(
        w.waters.flooded_once(bank.x, bank.y),
        "someone came by and saw the bank under water"
    );
}

#[test]
fn a_flood_out_of_sight_of_the_one_person_there_is_does_not_go_on_the_line() {
    // #1711: seeing is by sight: someone twenty-odd tiles from the water, with the whole of it
    // out of their reach to see, has not seen it flooded.
    let mut w = valley(3936);
    let bank = TilePos::new(30, 28, 2);
    weather(&mut w, Sky::Storm, 20.0);
    hours(&mut w, 8);
    assert!(w.grid.get(bank).is_water(), "the storm flooded the bank");
    look_on(&mut w, TilePos::new(45, 6, 2), 20);
    hours(&mut w, 1);
    assert!(w.grid.get(bank).is_water(), "the water is still standing");
    assert!(
        w.waters.high_water.is_empty(),
        "nobody in sight of it: {} columns on the line",
        w.waters.high_water.len()
    );
}

/// The stream in spate from one side of the map to the other, or with a way round its ends.
fn spate_across(w: &mut World, way_round: bool) {
    let xs = if way_round { 2..=61 } else { 0..=63 };
    for y in 30..=31 {
        for x in xs.clone() {
            let mut t = water_tile();
            t.flags = TileFlags(TileFlags::WATER | TileFlags::FULL);
            w.grid.set(TilePos::new(x, y, 2), t);
        }
    }
    w.rebuild_caches();
}

#[test]
fn nobody_sets_out_through_water_over_their_head() {
    // #418: on seed 2 people walked to bed and to meals through the stream in spate.
    let mut w = valley(3937);
    let ids = w.found_party(1);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let (near, far) = (TilePos::new(30, 27, 2), TilePos::new(30, 34, 2));
    w.agents[i].pos = near;
    w.agents[i].from = near;
    spate_across(&mut w, true);
    assert!(
        w.path_agent_to(i, far),
        "there is a way round the stream's ends"
    );
    assert!(
        w.agents[i].path.iter().all(|p| !w.grid.over_head(*p)),
        "and it is taken rather than the spate"
    );
    spate_across(&mut w, false);
    assert!(
        !w.path_agent_to(i, far),
        "with no way round, nobody wades into water over their head"
    );
    // Someone already in it may go through it to get out.
    let mid = TilePos::new(30, 30, 2);
    w.agents[i].pos = mid;
    w.agents[i].from = mid;
    assert!(w.path_agent_to(i, far));
}

#[test]
fn people_on_the_floodplain_get_out_of_the_rising_waters_way() {
    use hf_sim::events::EventKind;
    let mut w = with_floodplain(3938);
    w.meta.autoplan = false;
    // A ramp up out of the hollow at its far corner: the way out is away from the water and
    // further than anyone caught under it could swim.
    w.grid.set(
        TilePos::new(40, 38, 1),
        Tile {
            material: Material::SOIL,
            shape: Shape::RampUp,
            flags: TileFlags::NONE,
        },
    );
    let ids = w.found_party(4);
    for (k, id) in ids.iter().enumerate() {
        let i = w.agents.iter().position(|a| a.id == *id).unwrap();
        let p = TilePos::new(21 + k as i32, 33, 1);
        w.agents[i].pos = p;
        w.agents[i].from = p;
        w.agents[i].path.clear();
        // At something that keeps them there all day, as a field is worked.
        w.agents[i].activity = hf_sim::mind::Activity::Loitering {
            ticks_left: 20 * TICKS_PER_HOUR as u32,
        };
    }
    w.rebuild_caches();
    weather(&mut w, Sky::Storm, 20.0);
    let mut fled = 0;
    let mut deep = false;
    for _ in 0..14 {
        for _ in 0..TICKS_PER_HOUR {
            w.step();
            for e in &w.last_events {
                if let EventKind::Chose { what, .. } = &e.kind {
                    fled += (what == "made for higher ground") as u32;
                }
            }
        }
        deep |= hf_sim::systems::hazards::under_water(&w, TilePos::new(30, 36, 1));
    }
    assert!(
        hf_sim::systems::hazards::under_water(&w, TilePos::new(21, 33, 1)),
        "where they stood went over a person's head"
    );
    assert!(deep);
    for id in &ids {
        let a = w.agents.iter().find(|a| a.id == *id).unwrap();
        assert!(a.alive, "{} {:?} at {}", a.name, a.death, a.pos);
        assert!(!hf_sim::systems::hazards::under_water(&w, a.pos));
    }
    assert!(fled >= 1, "the flight is on record");
}

#[test]
fn someone_caught_under_on_their_way_makes_for_the_nearest_dry_ground() {
    // #418: a man whose way to a meal went under kept walking on through the flood to it.
    let mut w = valley(3939);
    let ids = w.found_party(1);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let mid = TilePos::new(30, 31, 2);
    w.agents[i].pos = mid;
    w.agents[i].from = mid;
    spate_across(&mut w, false);
    w.ensure_nav();
    // On their way across the rest of it, to a meal well beyond the far bank, with dry ground
    // a step behind them.
    let far = TilePos::new(30, 15, 2);
    assert!(w.path_agent_to(i, far));
    w.agents[i].activity = hf_sim::mind::Activity::Going {
        to: far,
        then: Box::new(hf_sim::mind::Activity::Idle),
    };
    for _ in 0..12 {
        w.step();
    }
    let to = match &w.agents[i].activity {
        hf_sim::mind::Activity::Going { to, .. } => *to,
        a => panic!("{a:?}"),
    };
    assert!(
        to.dist(mid) <= 2,
        "out by the nearest bank, not on to {far}: {to}"
    );
    assert!(w.agents[i].alive);
}

#[test]
fn the_tired_sleep_on_high_ground_when_the_flood_covers_their_beds() {
    // A tired person was offered every reachable bed, including those in the flood's
    // way, and `flee_step` kept turning them back, so a camp stayed up until it collapsed.
    use hf_sim::agents::Species;
    use hf_sim::events::EventKind;
    use hf_sim::mind::{Activity, Known};
    use hf_sim::structures::StructureKind;
    let mut w = valley(3940);
    w.meta.autoplan = false;
    w.meta.tick = TICKS_PER_HOUR * 20;
    // The stream in spate (from 18:00, so it has been up two hours), its banks 2 tiles from
    // the beds.
    let stream = TilePos::new(30, 30, 2);
    let mut ids = Vec::new();
    for k in 0..6 {
        let bed = TilePos::new(26 + 2 * k, 28, 2);
        w.place_structure(StructureKind::Bed, bed, Material::WOOD, false);
        let sid = w.structures.iter().find(|s| s.pos == bed).unwrap().id;
        let at = TilePos::new(26 + 2 * k, 24, 2);
        let id = w.spawn_agent(Species::Person, at);
        let i = w.agents.iter().position(|a| a.id == id).unwrap();
        let now = w.meta.tick;
        let a = &mut w.agents[i];
        a.activity = Activity::Idle;
        a.needs.rest = 0.2;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
        a.knowledge
            .note(Known::Structure(sid), bed, now, StructureKind::Bed as u16);
        ids.push(id);
    }
    w.rebuild_caches();
    weather(&mut w, Sky::Clear, 20.0);
    let held = floods::SPATE + 0.3;
    let mut exhausted = 0;
    for _ in 0..3 * TICKS_PER_HOUR {
        let bi = w
            .waters
            .bodies
            .iter()
            .position(|b| b.tiles.contains(&stream))
            .unwrap();
        w.waters.bodies[bi].stage = held;
        w.step();
        for e in &w.last_events {
            exhausted += matches!(e.kind, EventKind::Exhausted { .. }) as u32;
        }
    }
    assert_eq!(exhausted, 0, "nobody collapsed");
    for id in &ids {
        let a = w.agents.iter().find(|a| a.id == *id).unwrap();
        assert!(a.activity.is_asleep(), "{} is {:?}", a.name, a.activity);
        assert!(
            !hf_sim::systems::hazards::in_floods_way(&w, a.pos),
            "{} sleeps in the flood's way at {}",
            a.name,
            a.pos
        );
    }
}

#[test]
fn getting_out_of_the_water_is_felt_remembered_and_relieved() {
    // OST-518, OST-519: someone who made for higher ground holds the thought and a memory of
    // the place; when the water draws back they are relieved.
    use hf_sim::events::EventKind;
    use hf_sim::mind::{MemKind, ThoughtKind};
    let mut w = with_floodplain(3938);
    w.meta.autoplan = false;
    w.grid.set(
        TilePos::new(40, 38, 1),
        Tile {
            material: Material::SOIL,
            shape: Shape::RampUp,
            flags: TileFlags::NONE,
        },
    );
    let ids = w.found_party(4);
    for (k, id) in ids.iter().enumerate() {
        let i = w.agents.iter().position(|a| a.id == *id).unwrap();
        let p = TilePos::new(21 + k as i32, 33, 1);
        w.agents[i].pos = p;
        w.agents[i].from = p;
        w.agents[i].path.clear();
        w.agents[i].activity = hf_sim::mind::Activity::Loitering {
            ticks_left: 20 * TICKS_PER_HOUR as u32,
        };
    }
    w.rebuild_caches();
    weather(&mut w, Sky::Storm, 20.0);
    let mut fled = false;
    for _ in 0..14 * TICKS_PER_HOUR {
        w.step();
        for e in &w.last_events {
            fled |= matches!(&e.kind, EventKind::Chose { what, .. } if what == "made for higher ground");
        }
    }
    assert!(fled);
    let felt = ids
        .iter()
        .filter(|id| {
            let a = w.agents.iter().find(|a| a.id == **id).unwrap();
            a.thoughts.has(ThoughtKind::FledTheWater)
                && a.memories
                    .short
                    .iter()
                    .chain(std::iter::empty())
                    .any(|r| r.kind == MemKind::Hardship)
        })
        .count();
    assert!(felt >= 1, "someone who fled holds the thought and a memory");
}

/// OST-518 (#154): once a sleeper who fled rising water reaches dry ground, their mood sits at
/// least 0.2 below an identical twin who slept through the same storm on high dry ground.
#[test]
fn fleeing_the_water_leaves_mood_below_a_dry_ground_twin() {
    use hf_sim::ids::AgentId;
    use hf_sim::mind::{Activity, MemKind, Subject, ThoughtKind};
    use hf_sim::systems::hazards::{in_floods_way, under_water};

    fn sleepers(w: &mut World, floodplain: bool) -> Vec<AgentId> {
        w.meta.autoplan = false;
        w.meta.tick = TICKS_PER_HOUR * 20;
        w.grid.set(
            TilePos::new(40, 38, 1),
            Tile {
                material: Material::SOIL,
                shape: Shape::RampUp,
                flags: TileFlags::NONE,
            },
        );
        if !floodplain {
            // Solid to level 4 (people stand at 5): above MAX_STAGE over the level-2 stream.
            w.flatten(44, 48, 56, 56, 4);
        }
        let ids = w.found_party(4);
        let now = w.meta.tick;
        for (k, id) in ids.iter().enumerate() {
            let i = w.agents.iter().position(|a| a.id == *id).unwrap();
            let p = if floodplain {
                TilePos::new(21 + k as i32, 33, 1)
            } else {
                TilePos::new(45 + k as i32, 52, 5)
            };
            let a = &mut w.agents[i];
            a.pos = p;
            a.from = p;
            a.path.clear();
            a.needs.hunger = 1.0;
            a.needs.thirst = 1.0;
            a.needs.rest = 0.5;
            a.needs.social = 1.0;
            a.needs.comfort = 1.0;
            a.needs.warmth = 1.0;
            a.activity = Activity::Sleeping {
                bed: None,
                until: now + 10 * TICKS_PER_HOUR,
            };
        }
        w.rebuild_caches();
        weather(w, Sky::Storm, 20.0);
        ids
    }

    let mut flood = with_floodplain(3938);
    let mut dry = with_floodplain(3938);
    let fled_ids = sleepers(&mut flood, true);
    let dry_ids = sleepers(&mut dry, false);
    let mut escaped_at = [None; 4];
    let mut checked = [false; 4];
    for _ in 0..8 * TICKS_PER_HOUR {
        flood.step();
        dry.step();
        for (k, id) in fled_ids.iter().enumerate() {
            let a = flood.agents.iter().find(|a| a.id == *id).unwrap();
            let d = dry.agents.iter().find(|x| x.id == dry_ids[k]).unwrap();
            assert!(a.alive && d.alive);
            assert!(
                !under_water(&dry, d.pos) && !in_floods_way(&dry, d.pos),
                "the dry twin stays out of the water and its way"
            );
            assert!(!d.thoughts.has(ThoughtKind::FledTheWater));
            if escaped_at[k].is_none() && a.thoughts.has(ThoughtKind::FledTheWater) {
                escaped_at[k] = Some(flood.meta.tick);
                let home = TilePos::new(21 + k as i32, 33, 1);
                assert!(!under_water(&flood, a.pos) && !in_floods_way(&flood, a.pos));
                assert!(
                    a.memories.short.iter().any(|r| {
                        r.kind == MemKind::Hardship && r.subject == Subject::Place(home)
                    }),
                    "{} remembers the flooded tile {home:?}",
                    a.name
                );
            }
            if let Some(t0) = escaped_at[k].filter(|_| !checked[k]) {
                // Mood is recomputed on each person's needs stripe (20 ticks); an hour on both
                // have summed the flight into mood.
                if flood.meta.tick - t0 >= TICKS_PER_HOUR {
                    checked[k] = true;
                    assert!(
                        a.mood <= d.mood - 0.2,
                        "{} fled the water: mood {:+.3} vs dry twin {:+.3}",
                        a.name,
                        a.mood,
                        d.mood
                    );
                }
            }
        }
    }
    assert!(
        checked.iter().all(|c| *c),
        "every sleeper reached dry ground and was compared: {checked:?}"
    );
}

#[test]
fn dry_shallows_stay_walkable_but_not_buildable() {
    use hf_sim::items::{ItemKind, ItemPlace};
    let mut w = valley(3935);
    let p = TilePos::new(30, 30, 2);
    w.meta.founding_site = p.offset(0, 4, 0);
    weather(&mut w, Sky::Clear, 25.);
    for _ in 0..240 {
        w.run(TICKS_PER_HOUR);
        if !w.grid.get(p).is_water() {
            break;
        }
    }
    assert!(w.grid.walkable(p) && !w.grid.get(p).is_water());
    let none = Default::default();
    assert!(!hf_sim::grounds::open_ground(&w, p, &none, true));
    assert!(!hf_sim::grounds::open_ground_trees_taken(&w, p, &none));
    assert!(hf_sim::grounds::open_ground(
        &w,
        p.offset(0, 4, 0),
        &none,
        false
    ));
    assert!(!w.waters.dry_channel(p.offset(0, 0, 1)));
    w.found_party(8);
    for kind in [
        ItemKind::GrainSheaf,
        ItemKind::Plank,
        ItemKind::Log,
        ItemKind::StoneBlock,
    ] {
        w.create_item(kind, 60, ItemPlace::Ground(p.offset(1, 5, 0)), 0.5, "test");
    }
    w.run(48 * TICKS_PER_HOUR);
    weather(&mut w, Sky::Rain, 15.);
    w.run(36 * TICKS_PER_HOUR);
    assert!(w.grid.get(p).is_water());
    assert!(!w
        .structures
        .iter()
        .any(|s| s.pos.z == 2 && (30..=31).contains(&s.pos.y)));
}

#[test]
fn returning_water_respects_existing_builds_after_reload() {
    use hf_sim::{
        save::{self, snapshot::Snapshot},
        structures::StructureKind as K,
        work::DesignationKind as D,
    };
    let mut w = valley(3935);
    weather(&mut w, Sky::Clear, 25.);
    w.run(120 * TICKS_PER_HOUR);
    let p = TilePos::new(30, 30, 2);
    w.place_structure(K::Bed, p, Material::WOOD, false);
    let order = hf_sim::systems::settlement::make(
        &mut w,
        D::BuildStructure(K::Lamp, Material::WOOD),
        p.offset(1, 0, 0),
        5,
    );
    w.designations.push(order);
    let mut w = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
        .unwrap()
        .restore();
    assert!(w.waters.dry_channel(p));
    weather(&mut w, Sky::Rain, 15.);
    w.run(12 * TICKS_PER_HOUR);
    assert!(w.grid.get(p.offset(-1, 0, 0)).is_water());
    assert!(!w.grid.get(p).is_water());
    assert!(!w.grid.get(p.offset(1, 0, 0)).is_water());
}

#[test]
fn a_swept_stack_cannot_later_spoil_in_the_flood() {
    use hf_sim::events::EventKind;
    use hf_sim::items::{ItemKind, ItemPlace};
    let mut w = with_floodplain(3934);
    let plain = TilePos::new(30, 36, 1);
    let dry = TilePos::new(30, 36, 3);
    let washed = w.create_lone_item(ItemKind::Meal, 4, ItemPlace::Ground(plain), 1.0, "test");
    let safe = w.create_lone_item(ItemKind::Meal, 4, ItemPlace::Ground(dry), 1.0, "test");
    w.weather.sky = Sky::Storm;
    w.weather.drizzle = false;
    w.weather.temperature_c = 20.0;
    // The real hour pass removes loose goods in deep flow before the
    // cascade can charge that tick of exposure. Keep the original flood.
    for _ in 0..14 {
        w.meta.tick += TICKS_PER_HOUR;
        floods::hour(&mut w);
        hf_sim::cascade::step(&mut w);
    }
    assert!(w.flooded.contains(&plain));
    assert!(!w.items.iter().any(|i| i.id == washed));
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::CarriedOff { things: 4, .. })));
    for _ in 0..hf_sim::time::TICKS_PER_DAY {
        w.meta.tick += 1;
        hf_sim::cascade::step(&mut w);
    }
    assert!(w
        .items
        .iter()
        .any(|i| i.id == safe && i.count == 4 && i.flood_ticks == 0));
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Drenched { .. })));
    assert!(w.vermin.is_empty());
    assert_eq!(w.ledger.expected(), hf_sim::economy::live_counts(&w.items));
}

/// #1658: what was delivered to an unfinished site in a spate's flood is carried off like loose
/// stock; a site on dry ground keeps its delivery.
#[test]
fn a_spate_carries_off_what_was_delivered_to_a_site_in_its_flood() {
    use hf_sim::systems::settlement;
    use hf_sim::work::DesignationKind;
    let mut w = with_floodplain(3934);
    let plain = TilePos::new(30, 36, 1);
    let dry = TilePos::new(50, 50, 2);
    for at in [plain, dry] {
        let mut d = settlement::make(&mut w, DesignationKind::BuildWall(Material::WOOD), at, 5);
        let r = &mut d.requirements[0];
        r.delivered = 2;
        r.quality = 0.8;
        r.material = Material::OAK;
        w.designations.push(d);
    }
    // Nothing loose to be carried off: only the delivered goods go, and that is still recorded.
    w.items
        .retain(|it| !matches!(it.place, hf_sim::items::ItemPlace::Ground(_)));
    weather(&mut w, Sky::Storm, 20.0);
    let mut carried = false;
    for _ in 0..14 * TICKS_PER_HOUR {
        w.step();
        carried |= w
            .last_events
            .iter()
            .any(|e| matches!(e.kind, hf_sim::events::EventKind::CarriedOff { .. }));
    }
    assert!(w.waters.full.contains(&plain), "the plain is in spate");
    assert!(carried, "goods lost from a site alone leave a record");
    let held = |w: &World, at| {
        w.designations
            .iter()
            .find(|d| d.pos == at)
            .map_or(0, |d| d.requirements[0].delivered)
    };
    assert_eq!(held(&w, plain), 0, "the flood took the delivered planks");
    assert_eq!(held(&w, dry), 2, "a dry site keeps them");
}
