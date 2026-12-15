//! OST-825. Exercise the hourly planner with an already finished house.
use hf_sim::houses;
use hf_sim::society::{SuggestNeed, Suggestion};
use hf_sim::structures::StructureKind as K;
use hf_sim::systems::settlement;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind as D;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn house() -> World {
    let mut w = World::opening_world(5);
    w.designations.clear();
    w.items.clear();
    w.structures.clear();
    let c = &mut w.communities[0];
    let site = c.home;
    c.house_sites = vec![site];
    c.house_plans.clear();
    c.house_stage = vec![3];
    let people = c.members.len();
    let plan = houses::plan(&w, site);
    for (p, _) in houses::walls(&plan.floor) {
        w.grid.set(p, Tile::solid(Material::WOOD));
    }
    for p in &plan.floor {
        w.roofs.insert(
            *p,
            hf_sim::building::Roof {
                material: Material::THATCH,
                quality: 0.6,
                built: 0,
                snow: 0.0,
            },
        );
        w.grid.set(p.offset(0, 0, -1), Tile::solid(Material::WOOD));
    }
    // No outstanding stock or bed orders to shut the furnishing gate.
    for i in 0..6 {
        w.place_structure(K::Stockpile, site.offset(7, i, 0), Material::SOIL, false);
    }
    for i in 0..people {
        w.place_structure(K::Bed, site.offset(-7, i as i32, 0), Material::WOOD, false);
    }
    w.meta.autoplan = true;
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    w
}

#[test]
fn the_planner_writes_a_suggestion_for_each_furniture_post() {
    let mut w = house();
    settlement::step(&mut w);
    let c = &w.communities[0];
    let orders: Vec<_> = w
        .designations
        .iter()
        .filter(|d| {
            d.community == Some(c.id)
                && matches!(
                    d.kind,
                    D::BuildStructure(K::Table | K::Stool | K::Chest | K::Lamp | K::Workbench, _)
                )
        })
        .collect();
    assert!(orders
        .iter()
        .any(|d| matches!(d.kind, D::BuildStructure(K::Table, _))));
    assert!(orders
        .iter()
        .any(|d| matches!(d.kind, D::BuildStructure(K::Workbench, _))));
    for d in &orders {
        assert!(d.owner.is_none());
        let need = if matches!(d.kind, D::BuildStructure(K::Workbench, _)) {
            SuggestNeed::Craft
        } else {
            SuggestNeed::Furnish
        };
        let expected = Suggestion {
            kind: d.kind,
            pos: d.pos,
            need,
            since: d.created,
        };
        assert_eq!(c.suggestions.iter().filter(|s| **s == expected).count(), 1);
    }
    let original = c.suggestions.clone();
    assert_eq!(original.len(), orders.len());
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert_eq!(
        w.communities[0].suggestions, original,
        "no duplicate or new age"
    );
}

#[test]
fn a_finished_or_withdrawn_post_stops_being_a_suggestion() {
    let mut w = house();
    settlement::step(&mut w);
    let before = w.communities[0].suggestions.clone();
    let table = before
        .iter()
        .find(|s| matches!(s.kind, D::BuildStructure(K::Table, _)))
        .unwrap();
    let bench = before
        .iter()
        .find(|s| matches!(s.kind, D::BuildStructure(K::Workbench, _)))
        .unwrap();
    let lamp = before
        .iter()
        .find(|s| matches!(s.kind, D::BuildStructure(K::Lamp, _)))
        .unwrap();
    w.designations
        .iter_mut()
        .find(|d| d.pos == table.pos && d.kind == table.kind)
        .unwrap()
        .done = true;
    w.place_structure(K::Table, table.pos, Material::WOOD, false);
    w.designations
        .retain(|d| d.pos != bench.pos || d.kind != bench.kind);
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    let active = &w.communities[0].suggestions;
    assert!(!active.contains(table));
    assert!(
        !active.contains(bench),
        "a replacement post has its own age"
    );
    assert!(active.contains(lamp));
    // Removing the house withdraws the reason even if an old order survives.
    w.communities[0].house_sites.clear();
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert!(!w.communities[0].suggestions.contains(lamp));
}

#[test]
fn an_unroofed_tile_has_a_roof_suggestion_instead_of_an_unposted_table() {
    let mut w = house();
    let c = &w.communities[0];
    let plan = houses::plan(&w, c.house_sites[0]);
    let spot = houses::table_spot(&w, &plan, houses::bed_gap(&w, c.id)).unwrap();
    w.roofs.clear();
    settlement::step(&mut w);
    let active = &w.communities[0].suggestions;
    assert!(active
        .iter()
        .any(|s| s.pos == spot && matches!(s.kind, D::BuildRoof(_))));
    assert!(!active
        .iter()
        .any(|s| matches!(s.kind, D::BuildStructure(K::Table, _))));
}

#[test]
fn old_communities_start_empty_and_only_the_newest_sixty_four_posts_survive() {
    let mut w = house();
    let c = &w.communities[0];
    let old = rmp_serde::to_vec_named(c).unwrap();
    assert!(!old
        .windows(b"suggestions".len())
        .any(|w| w == b"suggestions"));
    let old: hf_sim::society::Community = rmp_serde::from_slice(&old).unwrap();
    assert!(old.suggestions.is_empty());
    let site = c.home;
    let cid = c.id;
    for n in 0..65 {
        let pos = site.offset(10 + n % 10, 10 + n / 10, 0);
        let mut d = settlement::make(&mut w, D::BuildWall(Material::WOOD), pos, 6);
        d.created -= 65 - n as u64;
        d.community = Some(cid);
        w.communities[0].suggestions.push(Suggestion {
            pos,
            kind: d.kind,
            since: d.created,
            need: SuggestNeed::Other,
        });
        w.designations.push(d);
    }
    let last = w.communities[0].suggestions[64];
    let first = w.communities[0].suggestions[0];
    settlement::step(&mut w);
    let c = &w.communities[0];
    assert_eq!(c.suggestions.len(), 64);
    assert!(!c.suggestions.contains(&first));
    assert!(c.suggestions.contains(&last));
    let saved = rmp_serde::to_vec_named(c).unwrap();
    let restored: hf_sim::society::Community = rmp_serde::from_slice(&saved).unwrap();
    assert_eq!(restored.suggestions, c.suggestions);
}

#[test]
fn the_first_roof_still_matters_after_the_walls_are_up() {
    let mut w = house();
    w.roofs.clear();
    w.communities[0].house_stage[0] = 2;
    w.structures.retain(|s| !s.kind.is_sleeping_place());
    settlement::step(&mut w);
    let roof = w.communities[0]
        .suggestions
        .iter()
        .find(|s| matches!(s.kind, D::BuildRoof(_)))
        .unwrap();
    assert_eq!(roof.need, SuggestNeed::FirstShelter);
}
