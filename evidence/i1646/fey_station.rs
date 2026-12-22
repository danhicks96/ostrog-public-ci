//! #1646. Keep artisan, recorded cause, material, walls and station IDs fixed across permutations.
use hf_sim::{
    items::{ItemKind, ItemPlace},
    mind::{Known, ThoughtKind},
    structures::StructureKind,
    systems::moods,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    work::planner::plan_for,
    world::{Material, Tile},
    World,
};
fn main() {
    let mut base = World::opening_world(2984);
    let h = base.communities[0].home;
    let good = h.offset(3, 0, 0);
    let bad = h.offset(-6, 0, 0);
    base.structures
        .retain(|s| s.kind != StructureKind::Workbench);
    base.place_structure(StructureKind::Workbench, bad, Material::OAK, true);
    base.place_structure(StructureKind::Workbench, good, Material::OAK, true);
    let n = base.structures.len();
    for dx in -1..=1 {
        for dy in -1..=1 {
            if (dx, dy) != (0, 0) {
                base.grid
                    .set(bad.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
            }
        }
    }
    let marble = base.create_item_of(
        ItemKind::StoneBlock,
        Material::MARBLE,
        2,
        ItemPlace::Ground(h),
        0.6,
        "test",
    );
    base.rebuild_caches();
    base.ensure_nav();
    let mut known = base.clone();
    for a in &mut known.agents {
        a.knowledge.note(
            Known::Item(marble),
            h,
            known.meta.tick,
            ItemKind::StoneBlock as u16,
        );
    }
    let i = (0..known.agents.len())
        .find(|&i| {
            known.agents[i].community == Some(known.communities[0].id)
                && moods::take(&mut known.clone(), i, 0)
        })
        .unwrap();
    let mut failures = 0;
    for arm in [
        "sealed-first",
        "open-first",
        "only-open",
        "only-sealed",
        "unfinished-first",
        "unknown",
    ] {
        let mut w = if arm == "unknown" {
            base.clone()
        } else {
            known.clone()
        };
        match arm {
            "open-first" => w.structures.swap(n - 2, n - 1),
            "only-open" => {
                w.structures.remove(n - 2);
            }
            "only-sealed" => {
                w.structures.pop();
            }
            "unfinished-first" => w.structures[n - 2].progress = 0.5,
            _ => (),
        }
        w.rebuild_caches();
        w.ensure_nav();
        let nav = w.nav.as_ref().unwrap();
        assert!(nav.reach(w.agents[i].pos, good) && !nav.reach(w.agents[i].pos, bad));
        let took = moods::take(&mut w, i, 0);
        let check = std::env::var_os("ACCEPT").is_some();
        if check {
            if took != !matches!(arm, "unknown" | "only-sealed") {
                failures += 1;
            }
        } else {
            assert_eq!(took, arm != "unknown");
        }
        if !took {
            println!("{arm} no order");
            continue;
        }
        let f = w.agents[i].fey.clone().unwrap();
        let d = w.designations.iter().find(|d| d.id == f.work).unwrap();
        let plan = plan_for(&w, w.agents[i].id, d).is_some();
        println!("{arm} sealed={} plan={plan}", d.pos == bad);
        if !check {
            assert_eq!(d.pos == bad, matches!(arm, "sealed-first" | "only-sealed"));
        }
        assert_eq!(plan, d.pos == good);
        if !plan {
            if arm != "only-sealed" {
                failures += 1;
            }
            w.meta.tick = (f.since / TICKS_PER_DAY + 12) * TICKS_PER_DAY + 5 * TICKS_PER_HOUR + 13;
            moods::step(&mut w);
            assert!(
                w.agents[i].thoughts.has(ThoughtKind::FeyLost)
                    && !w.designations.iter().any(|d| d.id == f.work)
            );
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(failures, 0, "posted unreachable work");
    }
}
