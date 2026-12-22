//! #523. Use the shipped thin-ice scene. Compare a witness at the fatal water
//! with the same witness at a second isolated pond, a thaw, and a non-witness.
#[path = "../../crates/hf-sim/tests/support/alive.rs"]
mod alive;
use alive::{drown, fish_morning, morning, thin_ice, ThinIce};
use hf_sim::{ids::TilePos, view::alive::AliveTally};
fn main() {
    for arm in ["same", "other", "thaw", "hidden"] {
        let ThinIce {
            mut w,
            fisher,
            witness,
            hidden,
            water,
        } = thin_ice(5348);
        let second = TilePos::new(10, 30, 2);
        let wet = w.grid.get(water);
        w.grid.set(second, wet);
        assert!(
            w.grid.get(second).is_water()
                && (11..40).all(|x| !w.grid.get(TilePos::new(x, 30, 2)).is_water())
        );
        let mut tally = AliveTally::default();
        let when = drown(&mut w, &mut tally, fisher, water, morning(40, 0));
        assert_eq!(tally.ice_deaths()[0].water, water);
        assert_eq!(
            tally.ice_deaths()[0].witnesses().collect::<Vec<_>>(),
            [w.agents[witness].id]
        );
        let i = if arm == "hidden" { hidden } else { witness };
        let at = if arm == "other" { second } else { water };
        w.agents[i].pos = at.offset(-1, 0, 0);
        if arm == "thaw" {
            w.weather.temperature_c = 8.;
        }
        let catch = fish_morning(&mut w, &mut tally, i, at, morning(42, 0));
        assert_eq!(catch.is_some(), arm != "thaw");
        w.meta.tick = morning(61, 0);
        tally.observe_events(&w, &[]);
        let r = tally.report();
        let v = |k: &str| r.get(k).unwrap();
        println!(
            "{arm} death_tick={when} water={at:?} return={} ice_fish={}",
            v("ice_witness_return"),
            v("ice_fish")
        );
        assert_eq!(
            (v("ice_deaths"), v("ice_witnesses"), v("ice_witness_before")),
            (1., 1., 0.)
        );
        assert_eq!(v("ice_fish"), catch.unwrap_or(0) as f64);
        assert_eq!(
            v("ice_witness_return"),
            if matches!(arm, "same" | "other") {
                1.
            } else {
                0.
            }
        );
    }
}
