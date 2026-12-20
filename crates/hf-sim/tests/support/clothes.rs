//! Let one person carry out their existing request while the rest of a
//! staged inheritance, dye or appearance fixture stays still.

use hf_sim::mind::Activity;
use hf_sim::work::{planner::plan_for, DesignationKind};
use hf_sim::World;

pub fn dress(w: &mut World, i: usize) {
    w.ensure_nav();
    let who = w.agents[i].id;
    let mut orders = w.designations.iter().filter(|d| {
        !d.done && d.owner == Some(who) && matches!(d.kind, DesignationKind::TakeUp(_))
    });
    let d = orders.next().expect("a personal request");
    assert!(orders.next().is_none());
    let (id, at) = (d.id, d.pos);
    let p = plan_for(w, who, d).expect("a route to the set");
    assert!(w.reservations.acquire_all(who, &p.keys, w.meta.tick + 2400));
    w.agents[i].activity = Activity::Working { plan: p.plan };
    for _ in 0..2400 {
        if hf_sim::systems::work::run(w, i) {
            assert_eq!(w.agents[i].pos, at);
            assert!(w.designations.iter().any(|d| d.id == id && d.done));
            assert!(w.reservations.held_by(who).is_empty());
            return;
        }
        hf_sim::systems::movement::step(w);
        w.meta.tick += 1;
    }
    panic!("the request was not carried out");
}
