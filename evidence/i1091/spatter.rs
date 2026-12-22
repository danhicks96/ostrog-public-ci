//! #1091. Generate native saves for the unmodified client. Pass a new output directory.
use hf_sim::{
    agents::Species,
    body::{Part, Treatment, WoundKind},
    chronicle::Chronicle,
    ids::TilePos as P,
    residue::{self, Kind as K},
    save,
    systems::health,
    world::{gen::GenParams, Material, Shape, Tile},
    World,
};
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("new output directory"));
    std::fs::create_dir(&dir).unwrap();
    let mut b = World::generate(7420793, GenParams::small());
    b.flatten(0, 0, 64, 64, 1);
    b.plants.clear();
    b.meta.autoplan = false;
    let p = P::new(30, 30, 2);
    b.meta.founding_site = p;
    b.meta.tick = 14400;
    for x in 18..=42 {
        for y in 23..=37 {
            b.grid
                .set(P::new(x, y, 1), Tile::solid(Material::STONE_BLOCK));
        }
    }
    let stair = p.offset(6, 0, 0);
    let low = stair.offset(1, 0, -1);
    for (q, s) in [
        (stair, Shape::StairsDown),
        (stair.offset(0, 0, -1), Shape::StairsUp),
    ] {
        let mut t = Tile::floor(Material::STONE_BLOCK);
        t.shape = s;
        b.grid.set(q, t);
    }
    b.grid.set(low, Tile::AIR);
    b.grid
        .set(low.offset(0, 0, -1), Tile::solid(Material::STONE_BLOCK));
    let cid = b.found_community(p);
    for dx in [-4, 4] {
        let id = b.spawn_agent(Species::Person, p.offset(dx, -1, 0));
        b.join_community(id, cid);
    }
    health::wound(
        &mut b,
        1,
        Part::ARM_L,
        WoundKind::Cut,
        0.4,
        0.,
        "fixture",
        None,
    );
    b.agents[1].body.wounds[0].treated = Some(Treatment::Dressed);
    b.residue.clear();
    b.events.drain();
    b.rebuild_caches();
    b.ensure_nav();
    let body = |w: &World| {
        w.agents
            .iter()
            .map(|a| (a.id, a.body.summary(), a.clothes_wear))
            .collect::<Vec<_>>()
    };
    println!("subjects {:?}", body(&b));
    for arm in ["clean", "mixed", "blood", "water", "expired", "reload"] {
        let mut w = b.clone();
        if arm != "clean" {
            for (at, k, n) in [
                (p.offset(-3, 0, 0), K::Blood, 180),
                (p.offset(-3, 0, 0), K::Blood, 120),
                (p.offset(3, 0, 0), K::Water, 180),
                (low, K::Blood, 255),
                (p, K::Blood, 120),
                (p, K::Water, 180),
            ] {
                assert!(w.grid.walkable(at));
                if at == p
                    && ((arm == "blood" && k == K::Water) || (arm == "water" && k == K::Blood))
                {
                    continue;
                }
                residue::spill(&mut w.residue, at, k, 14400, n);
            }
            assert_eq!(w.residue[&(p.offset(-3, 0, 0), K::Blood)].amount, 255);
        }
        w.meta.tick = if arm == "expired" { 43200 } else { 14420 };
        if arm == "expired" {
            residue::weather(&mut w);
            assert!(w.residue.is_empty());
        }
        let path = dir.join(format!("{arm}.hfsave"));
        if arm == "reload" {
            let (original, _) = save::read(&dir.join("mixed.hfsave")).unwrap();
            assert_eq!(original.residue, w.residue);
            w = original;
        }
        save::write(&w, &mut Chronicle::working().unwrap(), &path).unwrap();
        let (back, _) = save::read(&path).unwrap();
        assert_eq!(back.residue, w.residue);
        assert_eq!(body(&back), body(&b));
        assert!(back.agents[0].body.wounds.is_empty());
        assert_eq!(
            back.agents[1].body.wounds[0].treated,
            Some(Treatment::Dressed)
        );
        println!(
            "{arm} tick={} patches={}",
            back.tick(),
            residue::visible(&back).count()
        );
    }
}
