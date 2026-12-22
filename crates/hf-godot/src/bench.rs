//! Read-only workshop meters. A recipe can have several orders at the same bench.
use hf_sim::mind::Activity;
use hf_sim::work::{DesignationKind, Step};
use hf_sim::World;
use std::collections::BTreeMap;

pub(super) fn rows(w: &World) -> impl Iterator<Item = [i64; 5]> + '_ {
    // A reservation can mean the person is still fetching supplies. Match the
    // working step used for the agent's workshop emote, and never reveal the lost.
    let mut workers = BTreeMap::new();
    for a in &w.agents {
        let Activity::Working { plan } = &a.activity else {
            continue;
        };
        if let Some(Step::Work { designation, .. }) = plan.current() {
            if a.alive && !a.denned && !hf_sim::view::known::is_unfound(w, a.id) {
                workers.insert(*designation, i64::from(a.id.0 as i32));
            }
        }
    }
    w.designations.iter().filter_map(move |d| {
        let DesignationKind::Craft(recipe) = d.kind else {
            return None;
        };
        // Match the signed keys of designations() and agents(). Keep the full
        // unsigned tick counts even when the rounded percentage has not changed.
        (!d.done).then(|| {
            [
                i64::from(d.id.0 as i32),
                i64::from(recipe),
                i64::from(d.work_left),
                i64::from(d.work_total),
                workers.get(&d.id).copied().unwrap_or(-1),
            ]
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hf_sim::systems::settlement::make;
    use hf_sim::work::{recipes::PLANK, Plan};

    #[test]
    fn bench_meters_follow_the_order_and_current_step() {
        let mut w = World::opening_world(173);
        let at = w.agents[0].pos;
        let who = w.agents[0].id;
        let mut first = make(&mut w, DesignationKind::Craft(PLANK), at, 6);
        let next = make(&mut w, first.kind, at, 6);
        let other = make(&mut w, DesignationKind::Mine, at, 6);
        let total = i64::from(first.work_total);
        let id = first.id;
        let second = next.id;
        first.work_left -= 1;
        w.designations = vec![first, other, next];
        w.agents[0].activity = Activity::Working {
            plan: Plan {
                designation: id,
                steps: vec![
                    Step::GoTo {
                        to: at,
                        adjacent: true,
                    },
                    Step::Work {
                        designation: id,
                        station: None,
                    },
                ],
                cursor: 0,
                label: "saw".into(),
            },
        };
        let before = hf_sim::digest::digest(&w);
        let mut partial = [i64::from(id.0), i64::from(PLANK), total - 1, total, -1];
        let waiting = [i64::from(second.0), i64::from(PLANK), total, total, -1];
        assert!(rows(&w).eq([partial, waiting]));
        assert_eq!(hf_sim::digest::digest(&w), before);

        if let Activity::Working { plan } = &mut w.agents[0].activity {
            plan.advance();
        }
        partial[4] = i64::from(who.0);
        assert!(rows(&w).eq([partial, waiting]));
        w.agents[0].denned = true;
        partial[4] = -1;
        assert!(rows(&w).eq([partial, waiting]));
        w.designations[0].done = true;
        assert!(rows(&w).eq([waiting]));
        w.designations.clear();
        assert!(rows(&w).next().is_none());
    }
}
