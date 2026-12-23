//! #1620: the limits on a settlement's carving (three for each house, five days apart) count the
//! carvings of its own people, not those of a neighbour that happen to be cut within reach of its
//! home. A carver nobody can place still counts for the home it is near, as every carving did.
//! Each case runs the real project chooser for a settlement with one stone house and an old
//! smelter whose craft would die with them, so a carving is proposed unless a limit stops it.

use hf_sim::engrave::Engraving;
use hf_sim::ids::{AgentId, CommunityId, EventId, TilePos};
use hf_sim::mind::techniques::{Learned, Technique};
use hf_sim::mind::Skill;
use hf_sim::project::ProjectKind;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material as M;
use hf_sim::World;

/// Two settlements on flat ground: the first, home (30, 30), has one stone house and four people;
/// the second, a neighbour 12 tiles off, two people. Returns the world and both ids.
fn two(seed: u64) -> (World, CommunityId, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.build_house(36, 24, 7, 6, 1, M::STONE_BLOCK, M::STONE_BLOCK);
    w.rebuild_caches();
    let ids = w.found_party(4);
    let a = w
        .agents
        .iter()
        .find(|x| x.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    for x in w.agents.iter_mut() {
        x.techniques
            .list
            .retain(|k| !hf_sim::mind::techniques::CRAFTS.contains(&k.technique));
    }
    w.meta.autoplan = true;
    w.communities[0].house_sites.push(TilePos::new(36, 24, 2));
    w.place_structure(
        StructureKind::Smelter,
        TilePos::new(33, 30, 2),
        M::STONE_BLOCK,
        true,
    );
    let b = w.found_community(TilePos::new(25, 40, 2));
    w.arrive_party(2, TilePos::new(25, 40, 2), Some(b));
    // The first settlement's first person is a seasoned, old smelter: the craft would die with them.
    let now = w.meta.tick;
    let i = w.agents.iter().position(|x| x.id == ids[0]).unwrap();
    w.agents[i]
        .techniques
        .learn(Technique::Smelting, Learned::Past, 0.6, now);
    w.agents[i].born = -((60 * TICKS_PER_YEAR) as i64);
    for _ in 0..400 {
        w.agents[i].skills.practise(Skill::Construction, 1.0);
    }
    (w, a, b)
}

/// Someone of settlement `c`.
fn of(w: &World, c: CommunityId) -> AgentId {
    w.agents.iter().find(|x| x.community == Some(c)).unwrap().id
}

/// `n` carvings by `carver`, cut `age` ticks before the chooser runs, on open ground within reach
/// of the first settlement's home.
fn carvings(w: &mut World, carver: AgentId, n: i32, age: u64, row: i32) {
    let carved = w.meta.tick.saturating_sub(age);
    for k in 0..n {
        w.engravings.insert(
            TilePos::new(24 + k, row, 2),
            Engraving {
                event: EventId(1),
                tick: 0,
                line: "a flood".into(),
                carver,
                carver_name: "A".into(),
                carved,
                quality: 0.5,
                craft: None,
            },
        );
    }
}

/// Run the chooser on day 30 and say whether the first settlement proposes a carving.
fn proposed(w: &mut World) -> bool {
    hf_sim::systems::projects::step(w);
    w.projects.iter().any(|p| p.kind == ProjectKind::Carve)
}

/// The chooser's hour on day 30, set before the carvings are staged.
fn day_30(w: &mut World) {
    w.meta.tick = 30 * TICKS_PER_DAY + hf_sim::systems::projects::AT;
}

#[test]
fn with_nothing_carved_a_carving_is_proposed() {
    let (mut w, _, _) = two(61218);
    day_30(&mut w);
    assert!(proposed(&mut w), "the control proposes");
}

#[test]
fn three_old_carvings_of_a_neighbour_do_not_use_up_the_quota() {
    for seed in [61218, 61219, 61220] {
        let (mut w, _, b) = two(seed);
        day_30(&mut w);
        let theirs = of(&w, b);
        carvings(&mut w, theirs, 3, 20 * TICKS_PER_DAY, 35);
        assert!(proposed(&mut w), "seed {seed}");
    }
}

#[test]
fn a_recent_carving_of_a_neighbour_is_no_cooldown() {
    for seed in [61218, 61219, 61220] {
        let (mut w, _, b) = two(seed);
        day_30(&mut w);
        let theirs = of(&w, b);
        carvings(&mut w, theirs, 1, TICKS_PER_DAY, 35);
        assert!(proposed(&mut w), "seed {seed}");
    }
}

#[test]
fn three_old_carvings_of_their_own_still_use_up_the_quota() {
    for seed in [61218, 61219, 61220] {
        let (mut w, a, _) = two(seed);
        day_30(&mut w);
        let ours = of(&w, a);
        carvings(&mut w, ours, 3, 20 * TICKS_PER_DAY, 35);
        assert!(!proposed(&mut w), "seed {seed}: three for one house");
    }
}

#[test]
fn a_recent_carving_of_their_own_is_still_a_cooldown() {
    for seed in [61218, 61219, 61220] {
        let (mut w, a, _) = two(seed);
        day_30(&mut w);
        let ours = of(&w, a);
        carvings(&mut w, ours, 1, TICKS_PER_DAY, 35);
        assert!(!proposed(&mut w), "seed {seed}: five days apart");
    }
}

#[test]
fn a_carving_by_one_nobody_can_place_still_counts_for_the_home_it_is_near() {
    for seed in [61218, 61219, 61220] {
        let (mut w, _, _) = two(seed);
        day_30(&mut w);
        carvings(&mut w, AgentId(900_000), 3, 20 * TICKS_PER_DAY, 35);
        assert!(!proposed(&mut w), "seed {seed}");
    }
}

#[test]
fn their_own_old_carving_and_a_neighbours_together_count_only_their_own() {
    // Two of their own (under the limit of three for a house) and three of a neighbour's: the
    // neighbour's add nothing, so a carving is still proposed.
    for seed in [61218, 61219, 61220] {
        let (mut w, a, b) = two(seed);
        day_30(&mut w);
        let (ours, theirs) = (of(&w, a), of(&w, b));
        carvings(&mut w, ours, 2, 20 * TICKS_PER_DAY, 35);
        carvings(&mut w, theirs, 3, 20 * TICKS_PER_DAY, 36);
        assert!(proposed(&mut w), "seed {seed}");
    }
}

/// Send `who` off on a journey, as `journeys` does: off the roll of those present and onto the
/// roll of those away, their settlement kept (#1932).
fn go_away(w: &mut World, who: AgentId) {
    let i = w.agents.iter().position(|x| x.id == who).unwrap();
    let mut a = w.agents.remove(i);
    a.journey = Some((
        w.meta.tick + 10 * TICKS_PER_DAY,
        "the coast".to_string(),
        "to see it".to_string(),
    ));
    w.overworld.away.push(a);
    w.rebuild_caches();
}

#[test]
fn a_neighbours_carver_away_on_a_journey_still_leaves_the_quota_alone() {
    for seed in [61218, 61219, 61220] {
        let (mut w, _, b) = two(seed);
        day_30(&mut w);
        let theirs = of(&w, b);
        carvings(&mut w, theirs, 3, 20 * TICKS_PER_DAY, 35);
        go_away(&mut w, theirs);
        assert!(
            w.overworld.away.iter().any(|x| x.id == theirs),
            "the staging: they are away"
        );
        assert!(
            proposed(&mut w),
            "seed {seed}: three of a neighbour's carvings are not this village's three"
        );
    }
}

#[test]
fn a_neighbours_carver_away_on_a_journey_leaves_no_cooldown_either() {
    for seed in [61218, 61219, 61220] {
        let (mut w, _, b) = two(seed);
        day_30(&mut w);
        let theirs = of(&w, b);
        carvings(&mut w, theirs, 1, TICKS_PER_DAY, 35);
        go_away(&mut w, theirs);
        assert!(proposed(&mut w), "seed {seed}");
    }
}

#[test]
fn their_own_carver_away_on_a_journey_still_counts_three_for_a_house() {
    for seed in [61218, 61219, 61220] {
        let (mut w, a, _) = two(seed);
        day_30(&mut w);
        let ours = of(&w, a);
        carvings(&mut w, ours, 3, 20 * TICKS_PER_DAY, 35);
        go_away(&mut w, ours);
        assert!(!proposed(&mut w), "seed {seed}: three for one house");
    }
}

#[test]
fn their_own_carver_away_on_a_journey_still_leaves_a_cooldown() {
    for seed in [61218, 61219, 61220] {
        let (mut w, a, _) = two(seed);
        day_30(&mut w);
        let ours = of(&w, a);
        carvings(&mut w, ours, 1, TICKS_PER_DAY, 35);
        go_away(&mut w, ours);
        assert!(!proposed(&mut w), "seed {seed}: five days apart");
    }
}

#[test]
fn a_dead_neighbours_carvings_do_not_use_up_the_quota() {
    for seed in [61218, 61219, 61220] {
        let (mut w, _, b) = two(seed);
        day_30(&mut w);
        let theirs = of(&w, b);
        carvings(&mut w, theirs, 3, 20 * TICKS_PER_DAY, 35);
        let i = w.agents.iter().position(|x| x.id == theirs).unwrap();
        w.agents[i].alive = false;
        assert!(proposed(&mut w), "seed {seed}");
    }
}

#[test]
fn the_carvings_of_a_neighbour_whose_settlement_has_dissolved_are_still_not_theirs() {
    for seed in [61218, 61219, 61220] {
        let (mut w, _, b) = two(seed);
        day_30(&mut w);
        let theirs = of(&w, b);
        carvings(&mut w, theirs, 3, 20 * TICKS_PER_DAY, 35);
        w.communities.retain(|c| c.id != b);
        assert!(proposed(&mut w), "seed {seed}");
    }
}
