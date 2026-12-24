//! OST-571 (#580): a partner asleep while their partner was courted never sees it, but one who
//! watched can tell them. Told, they are jealous at half weight and think less of the courter;
//! the teller's record is spent, so a second talk adds nothing.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::activity::Activity;
use hf_sim::mind::thoughts::ThoughtKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn scene() -> (World, [usize; 4]) {
    let mut w = World::generate(580, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.retain(|a| a.species != Species::Person);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let mut ix = [0; 4];
    // A (B's partner), B, C the courter, D the watcher five tiles off.
    for (n, (x, y)) in [(20, 20), (30, 30), (31, 30), (35, 30)]
        .into_iter()
        .enumerate()
    {
        let id = w.spawn_agent(Species::Person, TilePos::new(x, y, 2));
        ix[n] = w.agents.iter().position(|a| a.id == id).unwrap();
    }
    let (a, b) = (w.agents[ix[0]].id, w.agents[ix[1]].id);
    w.agents[ix[0]].partner = Some(b);
    w.agents[ix[1]].partner = Some(a);
    w.agents[ix[0]].activity = Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    // B warm to C, so the court is welcome.
    let c = w.agents[ix[2]].id;
    for (p, q) in [(ix[1], c), (ix[2], b)] {
        w.agents[p].relationships.entry(q).or_default().attraction = Some(0.9);
    }
    (w, ix)
}

fn jealous(w: &World, i: usize) -> Option<f32> {
    w.agents[i]
        .thoughts
        .list
        .iter()
        .find(|t| t.kind == ThoughtKind::Jealous)
        .map(|t| t.weight)
}

#[test]
fn a_partner_told_of_a_courtship_is_jealous_at_half() {
    let (mut w, [a, b, c, d]) = scene();
    let (ida, idb, idc, idd) = (
        w.agents[a].id,
        w.agents[b].id,
        w.agents[c].id,
        w.agents[d].id,
    );
    assert!(hf_sim::courting::court(&mut w, idc, idb));
    assert_eq!(jealous(&w, a), None, "asleep: saw nothing");
    assert_eq!(w.agents[d].saw_courting.len(), 1, "the watcher kept it");
    let before = w.agents[a].opinion_of(idc);
    hf_sim::courting::told(&mut w, idd, ida);
    let full = ThoughtKind::Jealous.shape().0;
    assert_eq!(jealous(&w, a), Some(full / 2.0));
    assert!((w.agents[a].opinion_of(idc) - (before - 0.2)).abs() < 1e-5);
    assert!(w.agents[d].saw_courting.is_empty());
    // A second talk adds nothing.
    hf_sim::courting::told(&mut w, idd, ida);
    assert_eq!(jealous(&w, a), Some(full / 2.0));
    assert!((w.agents[a].opinion_of(idc) - (before - 0.2)).abs() < 1e-5);
}

#[test]
fn an_awake_partner_who_sees_it_is_jealous_in_full() {
    let (mut w, [a, b, c, _]) = scene();
    w.agents[a].activity = Activity::Idle;
    w.agents[a].pos = TilePos::new(28, 30, 2);
    let (idc, idb) = (w.agents[c].id, w.agents[b].id);
    hf_sim::courting::court(&mut w, idc, idb);
    assert_eq!(jealous(&w, a), Some(ThoughtKind::Jealous.shape().0));
}
