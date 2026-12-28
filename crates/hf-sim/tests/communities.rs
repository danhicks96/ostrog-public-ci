//! M4 review gates: a community plans with what it holds, not with what the whole valley holds.
//! After a split, each community builds its own hearth and beds and counts its own stores.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::structures::StructureKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn split_homes() -> (World, CommunityId, CommunityId, TilePos) {
    let mut w = World::generate(4701, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 14, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(6);
    let first = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let home = w.communities.iter().find(|c| c.id == first).unwrap().home;
    // The first community has its hearth.
    let at = home.offset(-3, -3, 0);
    let id = w.alloc_structure_id();
    w.structures.push(hf_sim::structures::Structure {
        id,
        kind: StructureKind::Hearth,
        pos: at,
        material: hf_sim::world::Material::STONE_BLOCK,
        progress: 1.0,
        active: true,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
    // Three of them go off to found their own across the valley.
    let theirs = TilePos::new(50, 50, home.z);
    let second = w.found_community(theirs);
    for id in &ids[3..] {
        w.join_community(*id, second);
        if let Some(a) = w.agents.iter_mut().find(|a| a.id == *id) {
            a.pos = theirs;
        }
    }
    (w, first, second, theirs)
}

#[test]
fn a_community_that_split_off_builds_its_own_hearth() {
    let (mut w, first, second, _) = split_homes();
    w.meta.autoplan = true;
    w.ensure_nav();
    for _ in 0..2 {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
        hf_sim::systems::settlement::step(&mut w);
    }
    assert!(
        w.designations.iter().any(|d| d.community == Some(second)
            && matches!(
                d.kind,
                DesignationKind::BuildStructure(StructureKind::Hearth, _)
            )),
        "the new community plans its own hearth"
    );
    assert!(
        !w.designations.iter().any(|d| d.community == Some(first)
            && matches!(
                d.kind,
                DesignationKind::BuildStructure(StructureKind::Hearth, _)
            )),
        "the first already has one"
    );
}

#[test]
fn a_house_is_built_of_stone_only_from_stone_the_community_holds() {
    let mut w = World::generate(4701, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 14, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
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
    // Thirty blocks lie on the far side of the valley, beyond what this community holds.
    let far = TilePos::new(home.x + 46, home.y + 30, home.z);
    w.create_item_of(
        hf_sim::items::ItemKind::StoneBlock,
        hf_sim::world::Material::GRANITE,
        30,
        hf_sim::items::ItemPlace::Ground(far),
        0.6,
        "test",
    );
    w.meta.autoplan = true;
    w.ensure_nav();
    // Someone wants a house (C57): they slept on the ground.
    let tick = w.meta.tick;
    for a in w.agents.iter_mut() {
        a.thoughts
            .add(hf_sim::mind::ThoughtKind::SleptRough, tick, None);
    }
    let day = w.meta.tick / hf_sim::time::TICKS_PER_DAY;
    w.meta.tick = day * hf_sim::time::TICKS_PER_DAY + hf_sim::systems::projects::AT;
    hf_sim::systems::projects::step(&mut w);
    for _ in 0..2 {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
        hf_sim::systems::settlement::step(&mut w);
    }
    let walls: Vec<_> = w
        .designations
        .iter()
        .filter_map(|d| match d.kind {
            DesignationKind::BuildWall(m) if d.community == Some(cid) => Some(m),
            _ => None,
        })
        .collect();
    assert!(!walls.is_empty(), "the community plans a house");
    assert!(
        walls.iter().all(|m| *m == hf_sim::world::Material::WOOD),
        "stone it does not hold does not make its house stone: {walls:?}"
    );
}

#[test]
fn a_workshop_is_built_on_the_communitys_own_ground() {
    // C60: a community planning from a house that stands nearer another community's home
    // put its workshop there, and wanted it again every day.
    let mut w = World::generate(6010, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 14, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(10);
    let first = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let home = w.communities.iter().find(|c| c.id == first).unwrap().home;
    // A neighbour's home across the valley, and this community's only house beside it.
    let other = TilePos::new(48, 48, home.z);
    w.found_community(other);
    let o = TilePos::new(44, 40, home.z);
    w.build_house(
        o.x,
        o.y,
        7,
        6,
        1,
        hf_sim::world::Material::WOOD,
        hf_sim::world::Material::WOOD,
    );
    w.communities
        .iter_mut()
        .find(|c| c.id == first)
        .unwrap()
        .house_sites
        .push(o);
    w.rebuild_caches();
    w.ensure_nav();
    let id = w.next_project_id;
    w.next_project_id += 1;
    w.projects.push(hf_sim::project::Project {
        id,
        by: ids[0],
        community: first,
        kind: hf_sim::project::ProjectKind::Workshop(StructureKind::CarpenterBench),
        because: "test".into(),
        source: None,
        proposed: w.meta.tick,
        work: None,
        done: false,
        site: None,
    });
    w.meta.autoplan = true;
    for _ in 0..2 {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
        hf_sim::systems::settlement::step(&mut w);
    }
    for d in w.designations.iter().filter(|d| {
        matches!(
            d.kind,
            DesignationKind::BuildStructure(StructureKind::CarpenterBench, _)
        )
    }) {
        assert!(
            d.pos.dist(home) <= d.pos.dist(other),
            "a bench at {:?}, nearer the neighbour's home {other:?} than its own {home:?}",
            d.pos
        );
    }
}

#[test]
fn a_neighbours_queue_cannot_meet_local_needs() {
    use hf_sim::items::{ItemKind, ItemPlace};
    use hf_sim::plants::{Plant, PlantKind};
    use hf_sim::systems::settlement;
    use hf_sim::world::{Material, Shape, Tile, TileFlags};
    use DesignationKind as D;
    let (mut w, first, second, home) = split_homes();
    let other = w.meta.founding_site;
    for (kind, pos) in [
        (StructureKind::Stockpile, home.offset(2, 0, 0)),
        (StructureKind::Stockpile, other.offset(2, 0, 0)),
        (StructureKind::Hearth, home.offset(-3, -3, 0)),
    ] {
        let id = w.alloc_structure_id();
        w.structures.push(hf_sim::structures::Structure {
            id,
            kind,
            pos,
            material: Material::STONE_BLOCK,
            progress: 1.,
            active: true,
            condition: 1.,
            owner: None,
            quality: 0.5,
        });
    }
    let roots = home.offset(-2, -2, 0);
    w.create_item(ItemKind::Root, 20, ItemPlace::Ground(roots), 0.5, "test");
    for y in -3..3 {
        w.plants
            .push(Plant::new(home.offset(6, y, 0), PlantKind::Tree, 1., 3));
    }
    w.grid.set(
        home.offset(0, 8, 0),
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
    w.meta.autoplan = true;
    w.meta.tick += TICKS_PER_HOUR;
    w.rebuild_caches();
    w.ensure_nav();
    let plan = |mut w: World, owner: Option<CommunityId>, usable: bool| {
        if let Some(cid) = owner {
            for (kind, n) in [(D::Cook, 2), (D::Fish, 1), (D::Chop, 6), (D::Haul, 6)] {
                for k in 0..n {
                    // Hold the kitchen fixed while changing only the queue owner.
                    let pos = if kind == D::Cook && usable {
                        home.offset(-3, -3, 0)
                    } else if kind == D::Fish {
                        // Keep the order over the same pond for either owner. A dry
                        // target would be swept before the queue is counted (#1612).
                        home.offset(0, 8, 0)
                    } else {
                        other.offset(4 + k, 4, 0)
                    };
                    if kind == D::Haul {
                        w.create_item(ItemKind::Root, 1, ItemPlace::Ground(pos), 0.5, "test");
                    }
                    let mut d = settlement::make(&mut w, kind, pos, 7);
                    d.community = Some(cid);
                    w.designations.push(d);
                }
            }
        }
        let start = w.designations.len();
        settlement::step(&mut w);
        let jobs = &w.designations[start..];
        [D::Cook, D::Fish, D::Chop, D::Haul].map(|kind| {
            jobs.iter()
                .filter(|d| {
                    d.community == Some(second)
                        && d.kind == kind
                        && (kind != D::Haul || d.pos == roots)
                })
                .count()
        })
    };
    let free = plan(w.clone(), None, true);
    assert!(free.iter().all(|n| *n > 0), "{free:?}");
    assert_eq!(plan(w.clone(), Some(first), true), free);
    assert_eq!(plan(w.clone(), Some(second), true), [0; 4]);

    // The original orders on empty ground cannot cook. A missing kitchen
    // leaves cooking demand open even when this community owns the orders.
    assert_eq!(plan(w.clone(), Some(first), false), free);
    assert_eq!(plan(w, Some(second), false), [free[0], 0, 0, 0]);
}

/// An order posted by `owner` with nothing to do but want `n` of `kind` (anything else a
/// settlement posts is left out of the picture), so only who owns the want is changed.
fn want_of(
    w: &mut World,
    owner: CommunityId,
    kind: hf_sim::items::ItemKind,
    n: u32,
    delivered: u32,
    at: TilePos,
) {
    let mut d = hf_sim::systems::settlement::make(w, DesignationKind::Cook, at, 3);
    d.requirements = vec![hf_sim::work::Requirement {
        kind,
        needed: n,
        delivered,
        material: hf_sim::world::Material::AIR,
        want: None,
        quality: 0.,
        lots: Vec::new(),
    }];
    d.community = Some(owner);
    w.designations.push(d);
}

/// #1784: another settlement's order for logs is its own to supply. The first settlement holds
/// twenty and has trees to fell; the same sixty-log order sends it for timber when it is its
/// own, and not when it is the other's, or finished, or wants planks.
#[test]
fn a_distant_settlements_order_for_logs_does_not_fell_trees_here() {
    use hf_sim::items::{ItemKind, ItemPlace};
    use hf_sim::plants::{Plant, PlantKind};
    let (mut w, first, second, theirs) = split_homes();
    let home = w.communities.iter().find(|c| c.id == first).unwrap().home;
    w.create_item(
        ItemKind::Log,
        20,
        ItemPlace::Ground(home.offset(2, 0, 0)),
        0.5,
        "test",
    );
    for y in -3..3 {
        w.plants
            .push(Plant::new(home.offset(6, y, 0), PlantKind::Tree, 1., 3));
    }
    w.meta.autoplan = true;
    w.meta.tick += TICKS_PER_HOUR;
    w.rebuild_caches();
    w.ensure_nav();
    let there = theirs.offset(3, 3, 0);
    let chops = |owner: Option<(CommunityId, ItemKind, u32)>| {
        let mut w = w.clone();
        if let Some((cid, kind, delivered)) = owner {
            want_of(&mut w, cid, kind, 60, delivered, there);
        }
        hf_sim::systems::settlement::step(&mut w);
        w.designations
            .iter()
            .filter(|d| d.community == Some(first) && d.kind == DesignationKind::Chop)
            .count()
    };
    assert_eq!(chops(None), 0, "twenty logs is enough");
    assert!(
        chops(Some((first, ItemKind::Log, 0))) > 0,
        "its own order for sixty sends it for timber"
    );
    assert_eq!(
        chops(Some((second, ItemKind::Log, 0))),
        0,
        "the other settlement's order does not"
    );
    assert_eq!(chops(Some((second, ItemKind::Log, 60))), 0, "finished");
    assert_eq!(chops(Some((second, ItemKind::Plank, 0))), 0, "planks");
}

/// #1784: and the same for stone. A rock face lies near the first settlement, which has its
/// hearth; sixty blocks wanted by itself send it to the face, wanted by the other they do not.
#[test]
fn a_distant_settlements_order_for_blocks_does_not_cut_stone_here() {
    use hf_sim::items::ItemKind;
    use hf_sim::world::{Material, Tile};
    let (mut w, first, second, theirs) = split_homes();
    let home = w.communities.iter().find(|c| c.id == first).unwrap().home;
    w.grid
        .set(home.offset(8, 0, 0), Tile::solid(Material::GRANITE));
    w.meta.autoplan = true;
    w.meta.tick += TICKS_PER_HOUR;
    w.rebuild_caches();
    w.ensure_nav();
    assert!(hf_sim::systems::settlement::nearest_rock_face(&w, home, 45).is_some());
    let there = theirs.offset(3, 3, 0);
    let cuts = |owner: Option<(CommunityId, u32)>| {
        let mut w = w.clone();
        if let Some((cid, delivered)) = owner {
            want_of(&mut w, cid, ItemKind::StoneBlock, 60, delivered, there);
        }
        hf_sim::systems::settlement::step(&mut w);
        w.designations
            .iter()
            .filter(|d| {
                d.community == Some(first)
                    && matches!(d.kind, DesignationKind::Mine | DesignationKind::DigStairs)
            })
            .count()
    };
    assert_eq!(cuts(None), 0, "no blocks wanted");
    assert!(
        cuts(Some((first, 0))) > 0,
        "its own order sends it to the face"
    );
    assert_eq!(cuts(Some((second, 0))), 0, "the other's does not");
    assert_eq!(cuts(Some((second, 60))), 0, "finished");
}
