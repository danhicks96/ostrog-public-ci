//! OST-230: the character census reads lasting changes, and reads nothing where none happened.

use hf_sim::ids::TilePos;
use hf_sim::mind::core_shift::{drift_because, Axis, Cause};
use hf_sim::view::character::{census, MOVED};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn nobody_changed_reads_zero_and_a_changed_person_is_counted_by_cause_and_axis() {
    let mut w = World::generate(1806, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(4);
    let c = census(&w);
    assert_eq!((c.people, c.changed, c.moved), (4, 0, 0));
    assert_eq!(c.moved_percent(), 0.0);
    // One person is frightened a little; another loses a great deal over a life.
    drift_because(&mut w, 0, Axis::Caution, 0.01, None, Cause::Fright);
    for k in 0..6 {
        w.meta.tick = k * 1_000_000;
        drift_because(&mut w, 1, Axis::Cheerfulness, -0.03, None, Cause::Captivity);
    }
    let c = census(&w);
    assert_eq!((c.changed, c.moved), (2, 1), "{c:?}");
    assert!(c.max >= MOVED && c.max <= 0.15 + 1e-4);
    assert_eq!(c.causes.get("fright"), Some(&1));
    assert!(c.causes.get("captivity").copied().unwrap_or(0) >= 1);
    assert_eq!(c.axes.get("caution"), Some(&1));
    assert_eq!(c.axes.get("cheerfulness"), Some(&1));
    assert!(c.line().contains("changed 2"));
}
