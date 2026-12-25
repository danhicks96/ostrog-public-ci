//! #1933: a host camped by a settlement batters that settlement's wall and strains that
//! settlement's people, whatever other settlement lies closer to its camp.

use hf_sim::events::EventKind;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::society::Palisade;
use hf_sim::threat::BandState;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::{Material, Shape, Tile};
use hf_sim::World;

/// An opening world with a host camped four days, as in `siege_ends_on_own_wall.rs`.
fn camped(seed: u64) -> (World, usize, u64) {
    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("an inhabited place");
    s.grudge = hf_sim::threat::GRUDGE_HOST;
    s.food = s.people as f32 * 30.0;
    let k = 'host: {
        for _ in 0..12 * TICKS_PER_DAY {
            w.step();
            if let Some(k) = w.bands.iter().position(|b| b.host) {
                break 'host k;
            }
        }
        panic!("a host");
    };
    let since = w.meta.tick - 4 * TICKS_PER_DAY;
    w.bands[k].state = BandState::Camped(since);
    w.bands[k].taken = 0;
    (w, k, since)
}

/// A closed one-wall palisade for `c` at `at`; the gate is its home.
fn wall_for(w: &mut World, c: CommunityId, at: TilePos, since: u64) {
    w.grid.set(at, Tile::solid(Material::GRANITE));
    let c = w.communities.iter_mut().find(|x| x.id == c).unwrap();
    c.palisade = Some(Palisade {
        ring: vec![at],
        gate: c.home,
        begun: since,
        stood: Some(since),
        closed: true,
    });
}

#[test]
fn a_host_batters_the_wall_of_the_settlement_it_besieges_not_a_nearer_neighbours() {
    let (mut w, k, since) = camped(3);
    let target = w.communities[0].id;
    let camp = w.bands[k].camp;
    assert!(
        w.communities[0].palisade.is_none(),
        "the target is unwalled"
    );
    let home = w.communities[0].home;
    let other_home = home.offset(if home.x < 40 { 30 } else { -30 }, 0, 0);
    let other = w.found_community(other_home);
    let wall = TilePos::new(camp.x, camp.y, camp.z);
    wall_for(&mut w, other, wall, since);
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY) * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    hf_sim::siege::batter(&mut w, k, since);
    assert_eq!(
        w.grid.get(wall).shape,
        Shape::Wall,
        "a wall that is not the target's stands"
    );
    assert!(
        !w.events
            .drain()
            .iter()
            .any(|e| matches!(e.kind, EventKind::WallBroken { .. })),
        "no wall of the target's broke, and no other's"
    );
    // Control: the target's own wall is struck.
    wall_for(&mut w, target, wall.offset(3, 0, 0), since);
    hf_sim::siege::batter(&mut w, k, since);
    assert_ne!(
        w.grid.get(wall.offset(3, 0, 0)).shape,
        Shape::Wall,
        "the target's own wall comes down"
    );
    assert_eq!(w.grid.get(wall).shape, Shape::Wall, "still not the other's");
}

#[test]
fn the_strain_falls_on_the_settlement_besieged_not_the_one_nearest_the_camp() {
    let (mut w, k, _) = camped(3);
    let target = w.communities[0].id;
    let camp = w.bands[k].camp;
    let other = w.found_community(camp);
    let besieged = hf_sim::siege::besieged(&w, camp);
    assert!(!besieged.is_empty(), "the target has people");
    assert!(
        besieged
            .iter()
            .all(|&i| w.agents[i].community == Some(target)),
        "only the target's people"
    );
    let _ = other;
}
