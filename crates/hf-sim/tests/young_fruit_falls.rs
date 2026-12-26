//! #1624: a young plant made with fruit from its growth sheds it out of season as a grown one
//! does, instead of keeping the nuts through the winter; the shedding takes days, not a tick,
//! and a grown plant in its season still bears.

use hf_sim::ids::TilePos;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::time::{Season, TICKS_PER_DAY};

fn out_of_season() -> Season {
    [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ]
    .into_iter()
    .find(|s| !PlantKind::Hazel.bears_in(*s))
    .expect("hazel is out of season some time")
}

#[test]
fn young_hazel_sheds_fruit_out_of_season() {
    let season = out_of_season();
    for growth in [0.4, 0.5, 0.6, 1.0] {
        let mut p = Plant::new(TilePos::new(5, 5, 1), PlantKind::Hazel, growth, 0);
        assert!(p.fruit > 0.3, "made with harvestable fruit at {growth}");
        p.grow(TICKS_PER_DAY / 2, 0.0, season);
        assert!(p.fruit < growth, "half a day in, some has gone at {growth}");
        for _ in 0..5 {
            p.grow(TICKS_PER_DAY, 0.0, season);
        }
        assert_eq!(p.fruit, 0.0, "five winter days shed it at {growth}");
    }
}

#[test]
fn a_grown_hazel_in_season_still_bears() {
    let season = [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ]
    .into_iter()
    .find(|s| PlantKind::Hazel.bears_in(*s))
    .unwrap();
    let mut p = Plant::new(TilePos::new(5, 5, 1), PlantKind::Hazel, 1.0, 0);
    p.fruit = 0.0;
    p.grow(TICKS_PER_DAY * 10, 1.0, season);
    assert!(p.fruit > 0.0);
}
