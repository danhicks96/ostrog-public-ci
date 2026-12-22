//! #34. Send the actual seed-8 daily decision into the shipped reporter.
//! The town history and larder are staged. This is not a long-run frequency estimate.
#[allow(dead_code)]
#[path = "../../crates/hf-sim/examples/town_host_census.rs"]
mod report;
use hf_sim::{
    engine::Engine,
    events::EventKind,
    setup::WorldSetup,
    threat,
    time::{TICKS_PER_DAY as DAY, TICKS_PER_HOUR as HOUR, TICKS_PER_YEAR as YEAR},
    World,
};
fn arm(
    base: &World,
    t: u64,
    grudge: u32,
    rest: u64,
    third_age: Option<u64>,
) -> (usize, bool, String) {
    let mut w = base.clone();
    w.meta.tick = t;
    w.events.pending.clear();
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.name == "Nis")
        .unwrap();
    assert_eq!(s.id, 2);
    s.food = s.people as f32 * 10.;
    s.last_band = t - rest;
    s.grudge = grudge;
    s.beaten = vec![t - 10 * DAY, t - DAY];
    if let Some(age) = third_age {
        s.beaten.insert(0, t - age);
    }
    threat::step(&mut w);
    let mut census = report::Census::default();
    let bands = w
        .bands
        .iter()
        .map(|b| report::Seen {
            id: b.id,
            site: b.site,
            name: b.site_name.clone(),
            host: b.host,
            size: b.size,
            lost: b.lost,
            state: b.state,
        })
        .collect::<Vec<_>>();
    census.observe(t, &bands, &w.events.pending);
    assert_eq!((census.anomalies, census.gaps, census.unmatched), (0, 0, 0));
    let table = census.table(&[(2, "Nis".into())]);
    let row = table.lines().nth(1).unwrap();
    let col = row.split(',').collect::<Vec<_>>();
    let count = w.bands.iter().filter(|b| b.site == 2 && b.host).count();
    assert_eq!(col[3], count.to_string());
    assert_eq!(col[3], col[4]);
    if count == 1 {
        assert_eq!(col[5], "10x1");
    }
    let aside = w
        .events
        .pending
        .iter()
        .any(|e| matches!(&e.kind,EventKind::GrudgeSetAside{site} if site=="Nis"));
    if aside {
        assert_eq!(
            w.overworld
                .sites
                .iter()
                .find(|s| s.id == 2)
                .unwrap()
                .grudge_set_aside_until,
            t + 40 * DAY
        );
    }
    (count, aside, row.to_owned())
}
fn main() {
    let mut setup = WorldSetup::new(8);
    setup.engine = Engine::Steady;
    let w = World::from_setup(&setup);
    assert!(w.bands.is_empty());
    assert_eq!(threat::GRUDGE_HOST, 4);
    let t = (30..100)
        .map(|d| (w.meta.tick / DAY + d) * DAY + 5 * HOUR + 17)
        .find(|&t| arm(&w, t, 4, 9 * DAY, None).0 == 1)
        .unwrap();
    for (name, g, r, age, want, blocked) in [
        ("control", 4, 9 * DAY, None, 1, false),
        ("below", 3, 9 * DAY, None, 0, false),
        ("rest", 4, 8 * DAY, None, 0, false),
        ("third inside", 4, 9 * DAY, Some(YEAR - 1), 0, true),
        ("third expired", 4, 9 * DAY, Some(YEAR), 1, false),
    ] {
        let (n, aside, row) = arm(&w, t, g, r, age);
        println!("{name} tick={t} aside={aside} row={row}");
        assert_eq!((n, aside), (want, blocked));
    }
}
