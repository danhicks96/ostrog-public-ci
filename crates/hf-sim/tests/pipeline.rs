//! The tick pipeline runs each stage once. Merges of branches that each added a stage beside
//! the same line once left `crafts` in it three times, so its daily pass ran thrice a day.

use std::collections::BTreeSet;

#[test]
fn every_stage_runs_once_a_tick() {
    let mut seen = BTreeSet::new();
    for (name, _) in hf_sim::systems::PIPELINE {
        assert!(seen.insert(*name), "stage {name} is in the pipeline twice");
    }
}

/// #940: a chosen Talk or Tend reads the target's live state without asking whether the
/// chooser could actually see them. A target behind a wall counts as out of sight; one in
/// plain view counts as in sight.
#[test]
fn knowing_census_counts_an_unseen_target() {
    use hf_sim::ids::TilePos;
    use hf_sim::mind::perception::can_see;
    use hf_sim::view::knowing::{Knowing, Watched};
    use hf_sim::world::grid::WorldGrid;
    use hf_sim::world::tile::Tile;
    use hf_sim::world::Material;

    let mut grid = WorldGrid::new(32, 32, -4, 4);
    let chooser = TilePos::new(5, 5, 1);
    let behind_wall = TilePos::new(5, 8, 1);
    let in_plain_view = TilePos::new(9, 5, 1);

    // A wall between the chooser and the Talk target; nothing between the chooser and the
    // Tend patient.
    grid.set(TilePos::new(5, 6, 1), Tile::solid(Material::GRANITE));

    let mut census = Knowing::default();
    census.record(Watched::Talk, can_see(&grid, chooser, behind_wall));
    census.record(Watched::Tend, can_see(&grid, chooser, in_plain_view));

    assert_eq!(
        census.talk.share_unseen(),
        1.0,
        "the walled-off target counts as unseen"
    );
    assert_eq!(
        census.tend.share_unseen(),
        0.0,
        "the patient in plain view counts as seen"
    );
}

/// #926: a loitering hour is attributed to the goal last chosen for that person, not left as
/// a bare "loitering".
#[test]
fn day_shape_attributes_a_hearth_hour() {
    use hf_sim::ids::TilePos;
    use hf_sim::mind::Activity;
    use hf_sim::time::TICKS_PER_HOUR;
    use hf_sim::view::day_shape::DayShape;
    use hf_sim::world::gen::GenParams;
    use hf_sim::World;

    let mut w = World::generate(7301, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 19 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.meta.autoplan = false;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].activity = Activity::Loitering { ticks_left: 600 };

    let mut day_shape = DayShape::new();
    day_shape.observe_decision(ids[0], "Gather");
    for _ in 0..600u32 {
        day_shape.observe_tick(&w);
        w.meta.tick += 1;
    }

    let report = day_shape.report();
    let seen = report.get(19, "loitering:Gather");
    assert!((seen - 0.5).abs() < 1e-6, "row 19 loitering:Gather {seen}");
    let total: f64 = (0..24).map(|h| report.total(h)).sum();
    assert!(
        (total - 0.5).abs() < 1e-6,
        "the 24 rows sum to the hours observed: {total}"
    );
}

#[path = "../examples/fear_census.rs"]
mod fear_census;

#[test]
fn fear_census_runs() {
    use hf_sim::time::TICKS_PER_DAY;
    let mut w = hf_sim::World::from_setup(&hf_sim::setup::WorldSetup::new(1));
    let start = w.tick();
    let days = fear_census::run(&mut w, 2);
    assert_eq!(days.len(), 2);
    let first = (start + 1).div_ceil(TICKS_PER_DAY);
    assert_eq!(w.tick() + 1, (first + 2) * TICKS_PER_DAY);
    for day in days {
        assert!(day.hours.awake > 0);
        assert!(day.hours.awake <= day.hours.present);
        assert!(day.hours.alone <= day.hours.awake);
        assert!(day.hours.wandering <= day.hours.awake);
    }
}

#[test]
fn fear_census_counts_an_hour_against_each_persons_own_home() {
    use hf_sim::ids::TilePos;
    use hf_sim::mind::Activity;
    use hf_sim::world::gen::GenParams;
    let mut w = hf_sim::World::generate(398, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.rebuild_caches();
    let home = TilePos::new(12, 20, 2);
    let first = w.found_community(home);
    let second = w.found_community(home.offset(20, 0, 0));
    let ids = w.arrive_party(3, home, Some(first));
    w.join_community(ids[2], second);
    let place = |w: &mut hf_sim::World, i: usize, x, activity| {
        let a = w.agents.iter_mut().find(|a| a.id == ids[i]).unwrap();
        a.pos = home.offset(x, 0, 0);
        a.activity = activity;
    };
    place(&mut w, 0, 2, Activity::Wandering { to: home });
    place(
        &mut w,
        1,
        8,
        Activity::Sleeping {
            bed: None,
            until: u64::MAX,
        },
    );
    place(&mut w, 2, 15, Activity::Idle);
    let mut h = fear_census::Hours::default();
    h.sample(&w);
    assert_eq!((h.present, h.awake, h.wandering), (3, 2, 1));
    assert_eq!(h.distance, 2 + 5);
    // A sleeper at six tiles is company. At seven they are out of range.
    assert_eq!(h.alone, 1);
    w.agents.iter_mut().find(|a| a.id == ids[1]).unwrap().alive = false;
    h.sample(&w);
    assert_eq!((h.present, h.awake, h.alone), (5, 4, 3));
}

#[test]
fn fear_census_separates_raids_from_other_threats() {
    use hf_sim::events::EventKind;
    use hf_sim::ids::{AgentId, TilePos};
    for (event, raid) in [
        (
            EventKind::FireStarted {
                at: TilePos::new(5, 5, 1),
                cause: "lightning".into(),
            },
            false,
        ),
        (
            EventKind::Attacked {
                animal: AgentId(3),
                agent: AgentId(4),
                driven_off: true,
            },
            false,
        ),
        (
            EventKind::Raided {
                band: 1,
                what: "food".into(),
                count: 1,
                open: false,
            },
            true,
        ),
        (
            EventKind::Besieged {
                site: "East".into(),
                size: 4,
            },
            true,
        ),
    ] {
        let mut day = fear_census::Day::default();
        day.note(&EventKind::FireOut {
            at: TilePos::new(5, 5, 1),
            burned: 1,
        });
        assert!(!day.threat);
        day.note(&event);
        day.note(&EventKind::FireOut {
            at: TilePos::new(5, 5, 1),
            burned: 1,
        });
        assert!(day.threat);
        assert_eq!(day.raid_or_siege, raid);
    }
}
