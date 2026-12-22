//! #932 • Build the deterministic three-view crowd used for the first-frame check.
//! Main 6f5a3e21902e676174a1ea53ba4458b88644d93e, seed 932, tick zero.
//! Generates an ordinary synthetic save and route in a NEW local directory.
//! No captured data required. Run the stock frame_time.gd with zero warm-up.
//!
//! cargo build --locked -p hf-sim
//! rustc --edition=2021 -O evidence/i932/crowd.rs -L dependency=target/debug/deps --extern hf_sim=target/debug/libhf_sim.rlib -o /tmp/crowd
//! /tmp/crowd /tmp/i932
//! cd godot
//! ../tools/godot --path . --resolution 1920x1080 --script ../tools/perf/frame_time.gd -- /tmp/i932/crowd.hfsave /tmp/i932/frame.csv 18 0 /tmp/i932/route.json 0
//!
//! Run with the assets and bridge for the build being measured. Time the first
//! refresh separately. The stock frame interval CSV skips the initial callback.
use hf_sim::{
    agents::Species,
    chronicle::Chronicle,
    ids::TilePos,
    save,
    species::{self, SpeciesId},
    world::gen::GenParams,
    World,
};
fn main() {
    let mut w = World::generate(
        932,
        GenParams {
            width: 176,
            height: 112,
            ..GenParams::small()
        },
    );
    w.meta.founding_site = TilePos::new(40, 30, 2);
    w.plants.clear();
    assert!(species::library().len() >= 12);
    for (x, y, z, count) in [(40, 30, 2, 200), (126, 30, 4, 150), (86, 82, 3, 150)] {
        w.flatten(x - 33, y - 21, 66, 42, z - 1);
        let c = w.found_community(TilePos::new(x, y, z));
        for i in 0..(count + count / 5) {
            let p = TilePos::new(x - 10 + i % 20, y - 6 + i / 20, z);
            let id = w.spawn_agent(
                if i < count {
                    Species::Person
                } else {
                    Species::Goat
                },
                p,
            );
            if i < count {
                species::give(&mut w, id, SpeciesId((i % 12) as u16), None);
                w.agents.last_mut().unwrap().community = Some(c);
                w.communities
                    .iter_mut()
                    .find(|a| a.id == c)
                    .unwrap()
                    .members
                    .push(id);
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    let out = std::path::PathBuf::from(std::env::args_os().nth(1).expect("new output directory"));
    std::fs::create_dir(&out).expect("provide a new, writable directory name");
    std::fs::write(out.join("route.json"),concat!(r#"[{"label":"west","z":2,"from":[40,30],"to":[40,30]},{"label":"east","z":4,"from":[126,30],"to":[126,30]},{"label":"pan","z":3,"from":[80,82],"to":[92,82]}]"#,"\n")).unwrap();
    let save_path = out.join("crowd.hfsave");
    let p = save_path.as_path();
    save::write(&w, &mut Chronicle::working().unwrap(), p).unwrap();
    let (loaded, _) = save::read(p).unwrap();
    assert_eq!(loaded.tick(), 0);
    assert_eq!(hf_sim::view::known::people_known(&loaded), 500);
    assert_eq!(loaded.agents.len(), 600);
    println!(
        "tick={} known={} agents={}",
        loaded.tick(),
        hf_sim::view::known::people_known(&loaded),
        loaded.agents.len()
    );
}
