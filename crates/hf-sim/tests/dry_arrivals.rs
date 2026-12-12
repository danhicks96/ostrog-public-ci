//! An acceptable arrival anchor does not make its spread-out spawn tiles acceptable.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::rng::{purpose, stream};
use hf_sim::systems::{hazards, society};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::{gen::GenParams, Material, Shape, Tile, TileFlags};
use hf_sim::World;
use rand::Rng;

const DAY: u64 = 10;
const HOME: TilePos = TilePos::new(30, 30, 2);

fn due_pair() -> (World, TilePos) {
    let params = GenParams::small();
    let (seed, x) = (1..=10_000)
        .find_map(|seed| {
            let mut r = stream(seed, &[purpose::AGENT_BIRTH, 0xA11, DAY]);
            if r.gen::<f32>() > 0.1 || r.gen_range(0usize..4) != 0 {
                return None;
            }
            let x = r.gen_range(2..params.width - 2);
            (x >= 8 && x <= params.width - 8 && r.gen::<f32>() < 0.25).then_some((seed, x))
        })
        .expect("a two-person north-edge arrival due this morning");
    let mut w = World::generate(seed, params);
    w.flatten(0, 0, w.grid.width, w.grid.height, 1);
    w.plants.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = DAY * TICKS_PER_DAY + 7 * TICKS_PER_HOUR;
    w.meta.epoch = 0;
    w.meta.arrived = 0;
    w.rebuild_caches();
    w.found_party(1);
    w.drop_item(ItemKind::Meal, 120, HOME);
    w.events.pending.clear();
    (w, TilePos::new(x, 2, 2))
}

fn submerge(w: &mut World, at: TilePos) {
    let water = Tile {
        material: Material::WATER,
        shape: Shape::Open,
        flags: TileFlags(TileFlags::WATER),
    };
    w.grid.set(at, water);
    w.grid.set(at.offset(0, 0, 1), water);
    assert!(hazards::under_water(w, at));
}

fn arriving(w: &mut World) -> Vec<TilePos> {
    w.rebuild_caches();
    w.ensure_nav();
    society::step(w);
    w.events
        .pending
        .iter()
        .filter_map(|e| {
            matches!(
                e.kind,
                EventKind::Arrived {
                    community: None,
                    ..
                }
            )
            .then_some(e.at.unwrap_or(HOME))
        })
        .collect()
}

#[test]
fn a_spawn_offset_on_a_submerged_edge_is_replaced_before_arrival_is_recorded() {
    let (mut w, anchor) = due_pair();
    let unsafe_tile = anchor.offset(-2, 0, 0);
    submerge(&mut w, unsafe_tile);
    let found = arriving(&mut w);
    assert_eq!(
        found.len(),
        2,
        "a dry fallback near the selected entry still admits both people"
    );
    assert!(
        !found.contains(&unsafe_tile),
        "a validated anchor did not protect its offsets"
    );
    assert_ne!(found[0], found[1]);
    assert_eq!(
        found[1],
        anchor.offset(-1, 0, 0),
        "leave a safe offset where it was"
    );
    for pos in found {
        assert!(!w.grid.get(pos).is_water());
        assert!(hf_sim::par::path_between(&w, pos, HOME).is_some());
    }
}

#[test]
fn already_safe_footholds_keep_the_same_arrival_locations() {
    let (mut w, anchor) = due_pair();
    assert_eq!(
        arriving(&mut w),
        vec![anchor.offset(-2, 0, 0), anchor.offset(-1, 0, 0)]
    );
}

#[test]
fn without_any_dry_foothold_near_the_edge_no_one_is_spawned() {
    let (mut w, _) = due_pair();
    let (width, height) = (w.grid.width, w.grid.height);
    for y in 0..height {
        for x in 0..width {
            if x.min(y).min(width - 1 - x).min(height - 1 - y) <= 7 {
                submerge(&mut w, TilePos::new(x, y, 2));
            }
        }
    }
    let before = w.agents.len();
    assert!(arriving(&mut w).is_empty());
    assert_eq!(w.agents.len(), before);
}
