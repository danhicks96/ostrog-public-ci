//! #1949: a camped band with no water within 60 tiles still heads for water it remembers,
//! and looks further afield when it remembers none.
use hf_sim::agents::Species;
use hf_sim::floods::{self, TAG_WATER_FRESH, TAG_WATER_SALT};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::{knowledge::Known, Activity};
use hf_sim::systems::decide;
use hf_sim::threat::{Band, BandState};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn camped(remember: Option<(TilePos, u16)>) -> (World, usize) {
    let mut w = World::generate(4949, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    // A valley with no water at all: the band can find none in its 60-tile search.
    for x in 0..w.grid.width {
        for y in 0..w.grid.height {
            for z in 0..8 {
                let p = TilePos::new(x, y, z);
                if w.grid.get(p).is_water() {
                    w.grid.set(p, Tile::AIR);
                }
            }
        }
    }
    w.waters.bodies.clear();
    w.meta.autoplan = false;
    w.weather.temperature_c = 15.0;
    let camp = TilePos::new(4, 30, 2);
    let who: AgentId = w.spawn_agent(Species::Person, camp);
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    w.agents[i].band = Some(1);
    let tick = w.meta.tick;
    w.bands.push(Band {
        id: 1,
        site: 0,
        site_name: "the test band".into(),
        members: vec![who],
        size: 1,
        camp,
        state: BandState::Camped(tick),
        formed: tick,
        want: 6,
        taken: 0,
        lost: 0,
        sighted: false,
        welcomed: false,
        pursuits: vec![],
        raiders: vec![],
        rations: Vec::new(),
        envoys: vec![],
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: vec![],
        host: false,
        captives: vec![],
        heard: vec![],
    });
    w.rebuild_caches();
    floods::survey(&mut w);
    w.ensure_nav();
    let a = &mut w.agents[i];
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.needs.thirst = 0.2;
    a.needs.hunger = 1.0;
    a.needs.rest = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.knowledge.map.clear();
    if let Some((p, tag)) = remember {
        a.knowledge.note(Known::Water(p), p, tick, tag);
    }
    (w, i)
}

fn walking_to(w: &World, i: usize) -> Option<TilePos> {
    match &w.agents[i].activity {
        Activity::Going { to, .. } => Some(*to),
        _ => None,
    }
}

#[test]
fn a_thirsty_camped_band_goes_to_remembered_water_beyond_sixty_tiles() {
    // The real valley has no water here at all (as in #1949, none found in the 60-tile search);
    // the band only remembers some far off. Old code left them idle, then dying.
    let far = TilePos::new(60, 30, 2);
    let (mut w, i) = camped(Some((far, TAG_WATER_FRESH)));
    decide::step(&mut w);
    assert_eq!(walking_to(&w, i), Some(far), "{:?}", w.agents[i].activity);
}

#[test]
fn a_thirsty_camped_band_does_not_walk_to_remembered_salt() {
    let (mut w, i) = camped(Some((TilePos::new(60, 30, 2), TAG_WATER_SALT)));
    w.agents[i].needs.thirst = 0.4;
    decide::step(&mut w);
    assert_ne!(walking_to(&w, i), Some(TilePos::new(60, 30, 2)));
}

/// #1949: remembered water they can see is dry now (no water there at all) is not walked to; they
/// go on searching rather than standing at a dry pond.
#[test]
fn a_thirsty_camped_band_does_not_wait_at_remembered_water_in_sight_that_is_dry() {
    let pond = TilePos::new(10, 30, 2);
    let (mut w, i) = camped(Some((pond, TAG_WATER_FRESH)));
    decide::step(&mut w);
    assert_ne!(walking_to(&w, i), Some(pond), "{:?}", w.agents[i].activity);
}

/// #1949: water they failed to drink at lately is passed over even when out of sight.
#[test]
fn a_thirsty_camped_band_passes_over_remembered_water_it_lately_found_dry() {
    let far = TilePos::new(60, 30, 2);
    let (mut w, i) = camped(Some((far, TAG_WATER_FRESH)));
    let until = w.meta.tick + 1000;
    w.agents[i]
        .work_cooldowns
        .insert(hf_sim::water::dry_key(far), until);
    decide::step(&mut w);
    assert_ne!(walking_to(&w, i), Some(far), "{:?}", w.agents[i].activity);
}

/// Water over a person's head at `p`: two levels of it, as a deep river has.
fn deep_water(w: &mut World, p: TilePos) {
    for z in [p.z, p.z + 1] {
        let q = TilePos::new(p.x, p.y, z);
        w.grid.set(
            q,
            Tile {
                material: Material::WATER,
                shape: Shape::Floor,
                flags: TileFlags(TileFlags::WATER),
            },
        );
    }
}

/// #1949: the memory of water names the water itself. In a deep river nobody can stand there, so
/// the walk to it is refused every time it is tried: they go to the bank beside it.
#[test]
fn a_thirsty_camped_band_goes_to_the_bank_of_remembered_deep_water() {
    let deep = TilePos::new(50, 30, 2);
    // The bed of the river and its surface, a level up: either may be what they remember.
    for seen in [deep, deep.offset(0, 0, 1)] {
        let (mut w, i) = camped(None);
        deep_water(&mut w, deep);
        w.rebuild_caches();
        w.ensure_nav();
        let tick = w.meta.tick;
        w.agents[i]
            .knowledge
            .note(Known::Water(seen), seen, tick, TAG_WATER_FRESH);
        decide::step(&mut w);
        let to =
            walking_to(&w, i).unwrap_or_else(|| panic!("{seen:?}: {:?}", w.agents[i].activity));
        assert!(
            !w.grid.get(to).is_water(),
            "{seen:?}: into the water, {to:?}"
        );
        assert!(
            hf_sim::water::reaches(to, deep),
            "{seen:?}: {to:?} is not beside the water"
        );
    }
}

/// #1949: a walk to remembered water that is refused (deep water lies between) is not tried again
/// at every thought until they die: they look for water on their own side.
#[test]
fn a_thirsty_camped_band_does_not_stand_at_a_refused_way_to_remembered_water() {
    let far = TilePos::new(60, 30, 2);
    let (mut w, i) = camped(Some((far, TAG_WATER_FRESH)));
    for y in 0..w.grid.height {
        for x in [30, 31] {
            deep_water(&mut w, TilePos::new(x, y, 2));
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    decide::step(&mut w);
    assert_eq!(walking_to(&w, i), None, "the way is refused at first");
    let mut walks = 0;
    for _ in 0..20 {
        w.meta.tick += 40;
        let a = &mut w.agents[i];
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        a.path.clear();
        a.needs.thirst = 0.2;
        decide::step(&mut w);
        walks += usize::from(walking_to(&w, i).is_some());
    }
    assert!(
        walks > 0,
        "they stood where they were at all twenty thoughts"
    );
}
