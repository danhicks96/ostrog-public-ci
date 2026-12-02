//! OST-545: five good days in a row bring a day of inspired work, to someone with the skill to
//! use it. A bad dawn starts the count again.

use hf_sim::mind::{Skill, ThoughtKind};
use hf_sim::systems::moods;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;

fn dawn(w: &mut World, day: u64) {
    w.meta.tick = day * TICKS_PER_DAY + 5 * TICKS_PER_HOUR + 13;
    moods::step(w);
}

#[test]
fn a_week_of_good_days_inspires_a_skilled_maker() {
    let mut w = World::opening_world(3);
    w.meta.tick = 30 * TICKS_PER_DAY;
    for a in w.agents.iter_mut() {
        a.born = -(30 * hf_sim::time::TICKS_PER_YEAR as i64);
    }
    let (skilled, plain, dipped) = {
        let t = w.meta.tick;
        let ids: Vec<usize> = w
            .agents
            .iter()
            .enumerate()
            .filter(|(_, a)| a.alive && a.of_age(t) && a.band.is_none())
            .map(|(i, _)| i)
            .take(3)
            .collect();
        (ids[0], ids[1], ids[2])
    };
    for (i, level) in [(skilled, 10.0), (plain, 3.0), (dipped, 10.0)] {
        w.agents[i].skills.states[Skill::Crafting as usize].level = level;
        w.agents[i].skills.states[Skill::Construction as usize].level = 0.0;
        w.agents[i].thoughts.list.clear();
        w.agents[i].good_days = 0;
    }
    for day in 31..=35 {
        for &i in &[skilled, plain, dipped] {
            w.agents[i].mood = 0.8;
            w.agents[i].stress = 0.0;
        }
        if day == 34 {
            w.agents[dipped].mood = 0.5;
        }
        dawn(&mut w, day);
        let inspired = |w: &World, i: usize| w.agents[i].thoughts.has(ThoughtKind::Inspired);
        if day < 35 {
            assert!(
                !inspired(&w, skilled),
                "not before the fifth dawn (day {day})"
            );
        }
    }
    let inspired = |w: &World, i: usize| w.agents[i].thoughts.has(ThoughtKind::Inspired);
    assert!(
        inspired(&w, skilled),
        "five good dawns inspire a skilled maker"
    );
    assert!(!inspired(&w, plain), "skill 3 has nothing to use it on");
    assert!(
        !inspired(&w, dipped),
        "a dip on day 4 starts the count again"
    );
    assert_eq!(
        moods::inspired_factor(&w.agents[skilled], Skill::Crafting),
        1.3
    );
    assert_eq!(
        moods::inspired_factor(&w.agents[skilled], Skill::Mining),
        1.0
    );
    assert_eq!(
        moods::inspired_factor(&w.agents[plain], Skill::Crafting),
        1.0
    );
}
