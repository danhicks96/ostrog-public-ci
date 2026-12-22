//! #563. Contrast a literal under-14 denominator with the requested is_child grouping.
use hf_sim::{
    ids::TilePos,
    mind::{Activity, Dispositions},
    time::{TICKS_PER_HOUR as H, TICKS_PER_YEAR as Y},
    view::alive::AliveTally,
    world::gen::GenParams,
    World,
};
fn main() {
    let mut w = World::generate(5101, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 10 * H;
    w.rebuild_caches();
    w.found_party(4);
    let t = w.meta.tick;
    for (j, a) in w.agents.iter_mut().enumerate() {
        a.age_scale = 1.;
        a.born = t as i64 - 20 * Y as i64;
        a.dispositions = Some(Dispositions {
            industry: 0.1 + j as f32 * 0.25,
            ..Default::default()
        });
        a.activity = Activity::Idle;
    }
    w.agents[0].born = (t + H) as i64 - (15 * Y) as i64;
    let mut tally = AliveTally::default();
    for h in 0..=2000 {
        w.meta.tick = t + h * H;
        let young = &mut w.agents[0];
        if h < 2 {
            println!(
                "sample {h} age={} under14={} is_child={}",
                young.age_years(w.meta.tick),
                young.age_years(w.meta.tick) < 14,
                young.is_child(w.meta.tick)
            );
        }
        young.activity = if h == 0 {
            Activity::Loitering { ticks_left: 10 }
        } else {
            Activity::Idle
        };
        tally.observe_hour(&w);
        if h >= 1999 {
            let rows = tally.activity_table();
            println!(
                "hours={} rows={} child={} adult={}",
                h + 1,
                rows.len(),
                rows[0].hours,
                rows[1].hours
            );
            assert_eq!(rows[0].hours, 1);
            assert_eq!(rows[0].shares[6], 1.);
            assert_eq!(rows[1].hours, 4 * (h + 1) - 1);
            if h == 1999 {
                assert_eq!(rows.len(), 2);
            } else {
                assert_eq!(rows.len(), 18);
                for row in &rows[2..] {
                    assert_eq!(row.people, 1);
                    assert_eq!(row.shares[0], 1.);
                }
                assert_eq!(
                    rows.iter()
                        .find(|r| r.group == "industry_bottom")
                        .unwrap()
                        .hours,
                    2000
                );
            }
        }
    }
}
