//! Lean-tos: one person's shelter, raised alone and struck once it is not needed.

use hf_sim::ids::{AgentId, StructureId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// One person, their finished lean-to at `lean_to`, and, when `bed`, a finished bed of theirs.
fn camp(bed: bool) -> (World, AgentId, StructureId, TilePos) {
    let mut w = World::generate(601, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let who = w.found_party(1)[0];
    w.meta.autoplan = false;
    let lean_to = TilePos::new(34, 30, 2);
    let id = w.alloc_structure_id();
    let put = |w: &mut World, id: StructureId, kind: StructureKind, pos: TilePos| {
        w.structures.push(Structure {
            id,
            kind,
            pos,
            material: Material::WOOD,
            progress: 1.0,
            active: false,
            condition: 1.0,
            owner: Some(who),
            quality: 0.5,
        })
    };
    put(&mut w, id, StructureKind::LeanTo, lean_to);
    if bed {
        let b = w.alloc_structure_id();
        put(&mut w, b, StructureKind::Bed, TilePos::new(28, 30, 2));
    }
    (w, who, id, lean_to)
}

/// Runs `building::step` on the hour from day 0 until just before (`day`, `hour`).
fn run_until(w: &mut World, from: u64, day: u64, hour: u64) -> u64 {
    let end = day * TICKS_PER_DAY + hour * TICKS_PER_HOUR;
    let mut t = from;
    while t < end {
        w.meta.tick = t + 41;
        hf_sim::building::step(w);
        t += TICKS_PER_HOUR;
    }
    t
}

fn ground(w: &World, kind: ItemKind, at: TilePos) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == kind && it.place == ItemPlace::Ground(at))
        .map(|it| it.count)
        .sum()
}

#[test]
fn a_lean_to_is_struck_three_days_after_its_owner_has_a_bed() {
    let (mut w, _, id, at) = camp(true);
    let (logs, hides) = (
        ground(&w, ItemKind::Log, at),
        ground(&w, ItemKind::Hide, at),
    );
    // First seen with a bed on day 0's morning look; still standing the morning of day 3.
    let t = run_until(&mut w, 0, 3, 7);
    assert!(
        w.structures.iter().any(|s| s.id == id),
        "the lean-to stands until three days after its owner had a bed"
    );
    run_until(&mut w, t, 3, 8);
    assert!(
        !w.structures.iter().any(|s| s.id == id),
        "three days after its owner had a bed the lean-to is struck"
    );
    assert_eq!(
        ground(&w, ItemKind::Log, at),
        logs + 1,
        "a log left on its tile"
    );
    assert_eq!(
        ground(&w, ItemKind::Hide, at),
        hides + 1,
        "a hide left on its tile"
    );
    assert!(
        w.spare_lean_tos.is_empty(),
        "nothing left waiting to be struck"
    );
}

#[test]
fn a_lean_to_stands_while_its_owner_has_no_bed_or_its_camp_was_left() {
    let (mut w, _, id, _) = camp(false);
    run_until(&mut w, 0, 10, 0);
    assert!(
        w.structures.iter().any(|s| s.id == id),
        "one with no bed of their own keeps their lean-to"
    );

    // D41: a camp its community left stands as it was, lean-tos and all.
    let (mut w, _, id, at) = camp(true);
    let cid = w.agents[0].community.expect("the party is a community");
    w.left_sites.push(hf_sim::left_sites::LeftSite {
        id: hf_sim::left_sites::FIRST_ID,
        community: cid,
        name: "the old camp".into(),
        home: at.offset(-2, 0, 0),
        to: TilePos::new(50, 50, 2),
        left: 0,
        people: 1,
        walls: Vec::new(),
        floors: Vec::new(),
    });
    run_until(&mut w, 0, 10, 0);
    assert!(
        w.structures.iter().any(|s| s.id == id),
        "a lean-to in a left camp stands with the camp"
    );
}

#[test]
fn a_struck_bark_shelter_cannot_create_hides() {
    let (mut w, _, id, at) = camp(true);
    w.structures.iter_mut().find(|s| s.id == id).unwrap().kind = StructureKind::BarkShelter;
    let logs = ground(&w, ItemKind::Log, at);
    let hides = ground(&w, ItemKind::Hide, at);
    run_until(&mut w, 0, 3, 8);
    assert!(!w.structures.iter().any(|s| s.id == id));
    assert_eq!(ground(&w, ItemKind::Log, at), logs + 1);
    assert_eq!(ground(&w, ItemKind::Hide, at), hides);
}

#[test]
fn a_communal_bed_must_remain_usable_before_striking_the_shelter() {
    for lost in [false, true] {
        let (mut w, who, id, _) = camp(true);
        w.policy = hf_sim::policy::DecisionPolicy::enhanced();
        let bed = w
            .structures
            .iter_mut()
            .find(|s| s.kind == StructureKind::Bed)
            .unwrap();
        bed.owner = None;
        let pos = bed.pos;
        let bid = bed.id;
        let wall = pos.offset(1, 0, 0);
        let before = w.grid.get(wall);
        w.grid.set(wall, hf_sim::world::Tile::solid(Material::WOOD));
        w.roofs.insert(
            pos,
            hf_sim::building::Roof {
                material: Material::WOOD,
                quality: 0.5,
                built: 0,
                snow: 0.0,
            },
        );
        w.agents.iter_mut().find(|a| a.id == who).unwrap().last_bed = Some(bid);
        let t = run_until(&mut w, 0, 2, 8);
        assert!(w.spare_lean_tos.contains_key(&id));
        if lost {
            w.grid.set(wall, before);
        }
        run_until(&mut w, t, 4, 8);
        assert_eq!(w.roofs.contains_key(&pos), !lost);
        assert_eq!(w.structures.iter().any(|s| s.id == id), lost);
    }
}
