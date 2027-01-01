//! A progress cut must describe the prefix that actually ran. A terminal map
//! with an earlier year painted on it cannot pass this test.
use hf_sim::digest::digest;
use hf_sim::policy::DecisionPolicy;
use hf_sim::realm::sites;
use hf_sim::setup::{SetupCut, WorldSetup};
use hf_sim::World;

#[test]
fn completed_years_are_actual_prefixes_with_each_event_once() {
    let mut s = WorldSetup::new(251);
    s.realm_years = 20;
    s.history_years = 50;
    s.ancient_years = 250;
    s.lifepaths = true;
    s.rerolls[3] = 8;
    s.chosen = [1, 3, 6];

    let mut region = None;
    let mut stages = Vec::new();
    let mut prefixes = Vec::new();
    let mut rows = Vec::new();
    let mut local = Vec::new();
    let mut archives = Vec::new();
    let policy = DecisionPolicy::enhanced();
    let mut world = World::from_setup_observed(&s, policy, &mut |cut| {
        let stage = match cut {
            SetupCut::Map { terrain, region: i } => {
                assert!(region.replace(i).is_none());
                assert!(i < terrain.size * terrain.size);
                "map"
            }
            SetupCut::Terrain => "terrain",
            SetupCut::Realm {
                state,
                rows: new,
                total,
            } => {
                assert_eq!(total, s.realm_years);
                assert_eq!(state.year, prefixes.len() as i64);
                assert!(new.iter().all(|row| row.year == state.year));
                rows.extend_from_slice(new);
                prefixes.push((bincode::serialize(state).unwrap(), rows.len()));
                "realm"
            }
            SetupCut::Valley { completed, history } => {
                assert_eq!(history.years, s.history_years);
                assert_eq!(completed, local.len() as u64 + 1);
                let before = history.years + 1 - completed;
                assert!(history.sites.iter().all(|site| site.founded >= before));
                local.push(completed);
                "valley"
            }
            SetupCut::Traces => "traces",
            SetupCut::Archives { completed, total } => {
                assert_eq!(completed, archives.len() + 1);
                archives.push(total);
                "archives"
            }
            SetupCut::Opening => "opening",
        };
        stages.push(stage);
    });
    stages.dedup();
    assert_eq!(
        stages,
        ["map", "terrain", "realm", "valley", "traces", "archives", "opening"]
    );
    assert_eq!(world.meta.setup.as_ref().unwrap().region, region);
    assert_eq!(prefixes.len(), s.realm_years as usize + 1);
    assert_eq!(local.len() as u64, s.history_years);
    assert!(!archives.is_empty() && archives.iter().all(|&n| n == archives.len()));
    assert!(rows.len() > prefixes[0].1);
    let terrain = world.realm_map.as_ref().unwrap();
    for (year, (snapshot, n)) in prefixes.into_iter().enumerate() {
        let (state, events) = sites::run_with(
            s.seed,
            terrain,
            year as i64,
            &[region.unwrap()],
            &s.peoples,
            &world.generated,
        );
        assert_eq!(rows[..n], events, "event rows through year {year}");
        assert!(
            snapshot == bincode::serialize(&state).unwrap(),
            "state through year {year}"
        );
    }

    // Match the existing synchronous host order as well as a zero-cost observer.
    let mut reference = World::from_setup(&s);
    reference.policy = policy;
    assert_eq!(world.policy, policy);
    assert_eq!(digest(&world), digest(&reference));
    assert_eq!(world.events.pending, reference.events.pending);
    for _ in 0..8 {
        world.step();
        reference.step();
    }
    assert_eq!(digest(&world), digest(&reference));
    assert_eq!(world.events.pending, reference.events.pending);
}

#[test]
fn skipped_stages_never_report_work_and_opening_is_not_a_realm_year() {
    let mut setup = WorldSetup::new(12);
    setup.realm_years = 0;
    setup.ancient_years = 500;
    setup.history_years = 9;
    setup.lifepaths = false;
    let mut cuts = Vec::new();
    let world = World::from_setup_observed(&setup, DecisionPolicy::default(), &mut |cut| {
        cuts.push(match cut {
            SetupCut::Terrain => "terrain",
            SetupCut::Traces => "traces",
            SetupCut::Opening => "opening",
            _ => panic!("reported a stage that never ran"),
        });
    });
    assert_eq!(cuts, ["terrain", "traces", "opening"]);
    assert!(world.realm_map.is_none());
    assert_eq!(world.history.years, 0);
    assert_eq!(world.meta.setup.as_ref().unwrap().ancient_years, 0);
    assert_eq!(digest(&world), digest(&World::from_setup(&setup)));
}
