//! Techniques (design-organic.md section 3): nobody is sent to a fire. Whoever is there and
//! knows what to do decides to, with what they know; others run, or stand. Watching it work
//! teaches it, and so does trying it and seeing it work.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::techniques::{Learned, Technique, Techniques};
use hf_sim::mind::Trait;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile};
use hf_sim::World;

fn grass_meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    for y in 10..50 {
        for x in 10..50 {
            w.grid
                .set(TilePos::new(x, y, 1), Tile::solid(Material::GRASS));
            let above = TilePos::new(x, y, 2);
            if w.grid.get(above).shape != Shape::Open {
                w.grid.set(above, Tile::AIR);
            }
        }
    }
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 7 * TICKS_PER_DAY + TICKS_PER_HOUR * 11;
    w.rebuild_caches();
    let mut dry = w.weather;
    dry.sky = hf_sim::systems::weather::Sky::Clear;
    dry.temperature_c = 24.0;
    w.force_weather = Some(dry);
    // Grass carries a fire only in dry heat (C71, #258): the weather of the moment too.
    w.weather = dry;
    w
}

/// Run until the fire is out or a day passes; return (fought events, fire-fighting
/// designations that had no owner, fire still burning).
fn run_fire(w: &mut World, ids: &[AgentId]) -> (usize, usize, bool) {
    w.ensure_nav();
    assert!(w.ignite(TilePos::new(36, 33, 2), "in a test"));
    let mut fought = 0;
    let mut unowned = 0;
    for _ in 0..TICKS_PER_DAY {
        w.step();
        unowned += w
            .designations
            .iter()
            .filter(|d| matches!(d.kind, DesignationKind::Douse | DesignationKind::BeatOut))
            .filter(|d| d.owner.is_none())
            .count();
        for e in &w.last_events {
            if let EventKind::BeatOut { agent, .. } | EventKind::Doused { agent, .. } = &e.kind {
                assert!(ids.contains(agent));
                fought += 1;
            }
        }
        if w.fires.is_empty() {
            break;
        }
    }
    (fought, unowned, !w.fires.is_empty())
}

#[test]
fn fire_fought_without_orders() {
    // Ordinary people: some know how to fight a grass fire, from their lives.
    let mut w = grass_meadow(2101);
    let ids = w.found_party(6);
    w.meta.autoplan = true;
    let knows = w
        .agents
        .iter()
        .filter(|a| {
            a.techniques.knows(Technique::BeatFlames) || a.techniques.knows(Technique::CarryWater)
        })
        .count();
    assert!(knows > 0, "someone here has fought a fire before");
    let (fought, unowned, _) = run_fire(&mut w, &ids);
    assert_eq!(
        unowned, 0,
        "no fire-fighting order was posted by the settlement"
    );
    assert!(fought >= 1, "someone chose to fight it");

    // The same meadow and people, but nobody knows how and nobody is the kind to try.
    let mut w = grass_meadow(2101);
    let ids = w.found_party(6);
    w.meta.autoplan = true;
    for a in w.agents.iter_mut() {
        a.techniques = Techniques::default();
        a.traits
            .list
            .retain(|t| *t != Trait::Curious && *t != Trait::Industrious);
    }
    let (fought, unowned, _) = run_fire(&mut w, &ids);
    assert_eq!(unowned, 0);
    assert_eq!(fought, 0, "nobody who did not know how went at it");
}

#[test]
fn technique_spreads_by_watching() {
    let mut learned = 0;
    for seed in 0..6u64 {
        let mut w = grass_meadow(2200 + seed);
        let ids = w.found_party(6);
        w.meta.autoplan = true;
        // One knows how; the rest do not.
        for (k, a) in w.agents.iter_mut().enumerate() {
            a.techniques = Techniques::default();
            if k == 0 {
                a.techniques
                    .learn(Technique::BeatFlames, Learned::Past, 0.9, 0);
            }
            a.traits
                .list
                .retain(|t| *t != Trait::Curious && *t != Trait::Industrious);
        }
        let (fought, _, _) = run_fire(&mut w, &ids);
        if fought == 0 {
            continue;
        }
        learned +=
            w.agents
                .iter()
                .filter(|a| {
                    a.techniques.list.iter().any(|k| {
                        k.technique == Technique::BeatFlames && k.learned == Learned::Watched
                    })
                })
                .count();
    }
    assert!(learned >= 1, "someone who watched it work learned it");
}

#[test]
fn trying_it_can_teach_it() {
    let mut t = Techniques::default();
    t.outcome(Technique::BeatFlames, false, 1);
    assert!(!t.knows(Technique::BeatFlames), "a failure teaches nothing");
    t.outcome(Technique::BeatFlames, true, 2);
    let k = &t.list[0];
    assert_eq!(k.learned, Learned::Tried);
    assert_eq!(k.wins, 1);
    let before = k.skill;
    t.outcome(Technique::BeatFlames, true, 3);
    assert!(
        t.skill(Technique::BeatFlames) > before,
        "and use makes it better"
    );
}

#[test]
fn survivors_bring_what_their_pasts_taught() {
    // Over many villages, those who stood in the line at a village fire know how to fight one.
    let mut fought_fire = 0;
    let mut know = 0;
    for seed in 0..30u64 {
        let w = World::opening_world(seed);
        for a in w.agents.iter().filter(|a| !a.past.is_empty()) {
            let life = hf_sim::past::life(
                seed,
                w.survivor_pool
                    .iter()
                    .find(|s| hf_sim::opening::slot_name(seed, s.index, s.rerolls) == a.name)
                    .map(|s| s.index)
                    .unwrap(),
                0,
                &a.traits,
            );
            if life
                .events
                .iter()
                .any(|e| e.what == hf_sim::past::Formative::FoughtFire)
            {
                fought_fire += 1;
                if a.techniques.knows(Technique::BeatFlames) {
                    know += 1;
                }
            }
        }
    }
    assert!(fought_fire >= 3, "{fought_fire}");
    assert_eq!(
        know, fought_fire,
        "everyone who fought a fire at home knows how"
    );
}

/// #440 (OST-272 slice 3): a fire in sight stops someone in the middle of a long talk, who goes
/// to fight it, where before they kept talking to the end; the alarm is spaced to once an hour.
#[test]
fn a_fire_in_sight_stops_a_long_talk() {
    use hf_sim::mind::Activity;
    let mut w = grass_meadow(2101);
    let ids = w.found_party(2);
    w.meta.autoplan = true;
    w.ensure_nav();
    let (a, b) = (0usize, 1usize);
    let (ida, idb) = (w.agents[a].id, w.agents[b].id);
    assert_eq!((ida, idb), (ids[0], ids[1]));
    for (k, at) in [(a, TilePos::new(28, 30, 2)), (b, TilePos::new(29, 30, 2))] {
        let ag = &mut w.agents[k];
        ag.pos = at;
        ag.from = at;
        ag.path.clear();
        ag.techniques
            .learn(Technique::BeatFlames, Learned::Past, 0.9, 0);
        ag.needs.hunger = 1.0;
        ag.needs.thirst = 1.0;
        ag.needs.rest = 1.0;
    }
    w.agents[a].activity = Activity::Talking {
        with: idb,
        ticks_left: 600,
    };
    w.agents[b].activity = Activity::Talking {
        with: ida,
        ticks_left: 600,
    };
    assert!(w.ignite(TilePos::new(36, 30, 2), "in a test"));
    let start = w.meta.tick;
    let mut stopped = None;
    for _ in 0..200 {
        w.step();
        if !matches!(w.agents[a].activity, Activity::Talking { .. }) {
            stopped = Some(w.meta.tick - start);
            break;
        }
    }
    let t = stopped.expect("they kept talking through the fire");
    assert!(t <= 100, "stopped {t} ticks after the fire began");
    // Once an hour at most: the alarm is spent for the next hour.
    assert!(
        w.agents[a]
            .work_cooldowns
            .values()
            .any(|until| *until >= w.meta.tick + TICKS_PER_HOUR - 200),
        "the alarm is spaced"
    );
}

/// #440 probe: of the busy people with a fire in plain sight within 18 tiles, how each met it in
/// the ten game minutes (200 ticks) after: took it up (beat it out or doused it), got away
/// (`Stay::Sheltering`), stepped back to look on (`Stay::LookingAbout`), or carried on. Prints the
/// split.
#[test]
fn probe_fire_in_sight_is_answered_within_ten_minutes() {
    use hf_sim::mind::{Activity, Stay};
    let (mut seen, mut fought, mut fled, mut looked) = (0u32, 0u32, 0u32, 0u32);
    for seed in 2101..2109u64 {
        let mut w = grass_meadow(seed);
        w.found_party(8);
        w.meta.autoplan = true;
        w.ensure_nav();
        for _ in 0..400 {
            w.step();
        }
        let fire = TilePos::new(33, 33, 2);
        if !w.ignite(fire, "in a test") {
            continue;
        }
        let busy: Vec<usize> = w
            .agents
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.alive
                    && a.pos.z == fire.z
                    && a.pos.dist(fire) <= 18
                    && !a.activity.is_asleep()
                    && !matches!(a.activity, Activity::Idle)
            })
            .map(|(i, _)| i)
            .collect();
        let mut sets = [(); 3].map(|_| std::collections::BTreeSet::new());
        for _ in 0..200 {
            w.step();
            for &i in &busy {
                let a = &w.agents[i];
                let why = |act: &Activity| match act {
                    Activity::Staying { why, .. } => Some(*why),
                    Activity::Going { then, .. } => match &**then {
                        Activity::Staying { why, .. } => Some(*why),
                        _ => None,
                    },
                    _ => None,
                };
                if w.designations.iter().any(|x| {
                    x.owner == Some(a.id)
                        && matches!(x.kind, DesignationKind::BeatOut | DesignationKind::Douse)
                }) {
                    sets[0].insert(i);
                }
                match why(&a.activity) {
                    Some(Stay::Sheltering) => {
                        sets[1].insert(i);
                    }
                    Some(Stay::LookingAbout) => {
                        sets[2].insert(i);
                    }
                    _ => {}
                }
            }
        }
        seen += busy.len() as u32;
        fought += sets[0].len() as u32;
        fled += sets[1].difference(&sets[0]).count() as u32;
        looked += sets[2]
            .iter()
            .filter(|i| !sets[0].contains(i) && !sets[1].contains(i))
            .count() as u32;
    }
    let carried = seen - fought - fled - looked;
    eprintln!("PROBE busy with a fire in sight: {seen}; fought {fought}, got away {fled}, looked on {looked}, carried on {carried}");
    assert!(seen > 0);
}

/// #440: those who will not fight a fire in sight still do not carry on as if it were not there,
/// and each meets it by temperament: the wary get away, the rest step back and look on, and the
/// diligent keep at it. Run with the default policy.
#[test]
fn those_who_will_not_fight_a_fire_get_away_or_look_on_by_temperament() {
    use hf_sim::mind::{Activity, Dispositions, Stay};
    let mut w = grass_meadow(2101);
    let ids = w.found_party(4);
    w.meta.autoplan = true;
    w.ensure_nav();
    let spots = [(27, 28), (27, 31), (27, 34), (27, 25)];
    let temper = [
        (0.9f32, 0.2f32, false),
        (0.1, 0.9, false),
        (0.1, 0.9, true),
        (0.9, 0.2, true),
    ];
    for (k, (&(x, y), &(caution, curiosity, diligent))) in spots.iter().zip(&temper).enumerate() {
        let at = TilePos::new(x, y, 2);
        let a = &mut w.agents[k];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.techniques = Techniques::default();
        a.traits
            .list
            .retain(|t| *t != Trait::Curious && *t != Trait::Industrious);
        if diligent {
            a.traits.list.push(Trait::Industrious);
        }
        a.dispositions = Some(Dispositions {
            caution,
            curiosity,
            ..Default::default()
        });
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.activity = Activity::Talking {
            with: ids[(k + 1) % 4],
            ticks_left: 900,
        };
    }
    assert!(w.ignite(TilePos::new(36, 30, 2), "in a test"));
    let mut seen = [None; 4];
    for _ in 0..200 {
        w.step();
        for (k, s) in seen.iter_mut().enumerate() {
            let why = match &w.agents[k].activity {
                Activity::Staying { why, .. } => Some(*why),
                Activity::Going { then, .. } => match &**then {
                    Activity::Staying { why, .. } => Some(*why),
                    _ => None,
                },
                _ => None,
            };
            if s.is_none() && matches!(why, Some(Stay::Sheltering | Stay::LookingAbout)) {
                *s = why;
            }
        }
    }
    assert_eq!(seen[0], Some(Stay::Sheltering), "the wary one got away");
    assert_eq!(seen[1], Some(Stay::LookingAbout), "the bold one looked on");
}

/// #444: with the default policy (learning off, so the fight's sound offers no look), someone
/// who sees two people come to blows still turns: the bold step back and look on, the wary get
/// away, the diligent keep at it, and the two fighting are not among them.
#[test]
fn a_fight_in_sight_turns_heads_under_the_default_policy() {
    use hf_sim::events::{EventKind, Severity};
    use hf_sim::mind::{Activity, Dispositions, Stay};
    let mut w = grass_meadow(2101);
    let ids = w.found_party(5);
    assert!(!w.policy.learning, "the default policy has learning off");
    w.meta.autoplan = true;
    w.ensure_nav();
    let spots = [(27, 28), (27, 31), (27, 34), (30, 30), (30, 33)];
    let temper = [(0.9f32, 0.2f32, false), (0.1, 0.9, false), (0.1, 0.9, true)];
    for (k, &(x, y)) in spots.iter().enumerate() {
        let at = TilePos::new(x, y, 2);
        let a = &mut w.agents[k];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.techniques = Techniques::default();
        a.traits.list.retain(|t| *t != Trait::Industrious);
        let (caution, curiosity, diligent) = temper.get(k).copied().unwrap_or((0.1, 0.9, false));
        if diligent {
            a.traits.list.push(Trait::Industrious);
        }
        a.dispositions = Some(Dispositions {
            caution,
            curiosity,
            ..Default::default()
        });
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.activity = Activity::Talking {
            with: ids[(k + 1) % 5],
            ticks_left: 900,
        };
    }
    let blow = TilePos::new(36, 31, 2);
    let (f1, f2) = (ids[3], ids[4]);
    let mut seen = [None; 5];
    for _ in 0..60 {
        w.events.push(
            w.meta.tick,
            Some(blow),
            Severity::Notable,
            EventKind::Fought { a: f1, b: f2 },
        );
        w.step();
        for (k, s) in seen.iter_mut().enumerate() {
            let why = match &w.agents[k].activity {
                Activity::Staying { why, .. } => Some(*why),
                Activity::Going { then, .. } => match &**then {
                    Activity::Staying { why, .. } => Some(*why),
                    _ => None,
                },
                _ => None,
            };
            if s.is_none() && matches!(why, Some(Stay::Sheltering | Stay::LookingAbout)) {
                *s = why;
            }
        }
    }
    assert_eq!(seen[0], Some(Stay::Sheltering), "the wary one got away");
    assert_eq!(seen[1], Some(Stay::LookingAbout), "the bold one looked on");
    assert_eq!(seen[2], None, "the diligent one kept at it");
    assert_eq!(seen[3], None, "a fighter is no onlooker");
    assert_eq!(seen[4], None, "a fighter is no onlooker");
}

/// #444 probe (run by hand: `-- --ignored --nocapture`): on a default-policy opening world, how
/// many blows were struck in 60 days and how many onlookers within 12 tiles turned to look on or
/// get away within 20 ticks of one.
#[test]
#[ignore]
fn probe_fights_turn_heads_in_an_ordinary_run() {
    use hf_sim::events::EventKind;
    use hf_sim::mind::{Activity, Stay};
    let seed: u64 = std::env::var("PROBE_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    let mut w = World::opening_world(seed);
    assert!(!w.policy.learning);
    let (mut blows, mut turned, mut prev_staying) = (0u32, 0u32, vec![false; 0]);
    let mut recent: Vec<(u64, TilePos)> = Vec::new();
    for _ in 0..60 * TICKS_PER_DAY {
        w.step();
        let now = w.meta.tick;
        for e in &w.last_events {
            if let (EventKind::Fought { .. }, Some(at)) = (&e.kind, e.at) {
                blows += 1;
                recent.push((now, at));
            }
        }
        recent.retain(|(t, _)| now - t <= 20);
        prev_staying.resize(w.agents.len(), false);
        for (k, a) in w.agents.iter().enumerate() {
            let staying = matches!(
                &a.activity,
                Activity::Staying {
                    why: Stay::LookingAbout | Stay::Sheltering,
                    ..
                }
            ) || matches!(&a.activity, Activity::Going { then, .. }
                if matches!(**then, Activity::Staying { why: Stay::LookingAbout | Stay::Sheltering, .. }));
            if staying && !prev_staying[k] && recent.iter().any(|(_, p)| p.dist(a.pos) <= 12) {
                turned += 1;
            }
            prev_staying[k] = staying;
        }
    }
    eprintln!("PROBE seed {seed}: {blows} blows in 60 days, {turned} onlookers turned to look or get away");
}
