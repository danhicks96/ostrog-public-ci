//! #587 (rule 7): a normal person sleeps through the night. One who lay down early stays abed
//! until the night ends rather than rising rested at 03:00 to loiter in the dark; hunger or
//! thirst still gets a sleeper up.

use hf_sim::agents::Species;
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat meadow at `hour` on day 1, with one tired person lying down on it.
fn lying_down(seed: u64, hour: u64, rest: f32, hunger: f32) -> (World, usize) {
    let mut p = GenParams::small();
    p.width = 64;
    p.height = 64;
    let mut w = World::generate(seed, p);
    w.flatten(2, 2, 60, 60, 1);
    w.meta.tick = TICKS_PER_DAY + hour * TICKS_PER_HOUR;
    w.rebuild_caches();
    let at = w.grid.surface(30, 30);
    let id = w.spawn_agent(Species::Person, at);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let now = w.meta.tick;
    let a = &mut w.agents[i];
    a.needs.rest = rest;
    a.needs.hunger = hunger;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    a.activity = Activity::Sleeping {
        bed: None,
        until: now + 8 * TICKS_PER_HOUR,
    };
    a.activity_ticks = 0;
    (w, i)
}

fn hour(w: &World) -> u64 {
    (w.meta.tick % TICKS_PER_DAY) / TICKS_PER_HOUR
}

#[test]
fn one_who_lay_down_at_seven_sleeps_until_the_night_ends() {
    let (mut w, i) = lying_down(31, 19, 0.05, 1.0);
    // The original 06:00 rule still applies to a sleeper from an older
    // world. The same seed with its own rhythm is checked separately.
    w.agents[i].rhythm = None;
    // Through the small hours: 19:00 to 05:59 the next morning.
    while w.meta.tick < 2 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR - 1 {
        w.step();
        assert!(
            w.agents[i].activity.is_asleep(),
            "up at {:02}:00 in the dark, rest {:.2}",
            hour(&w),
            w.agents[i].needs.rest
        );
    }
    // And up in the morning.
    let mut up = false;
    for _ in 0..3 * TICKS_PER_HOUR {
        w.step();
        if !w.agents[i].activity.is_asleep() {
            up = true;
            break;
        }
    }
    assert!(up, "still abed at {:02}:00", hour(&w));
    assert_eq!(w.tick(), 2 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR);
}

#[test]
fn hunger_still_gets_a_rested_sleeper_up_in_the_night() {
    // Lay down at 19:00 already hungry: by the small hours, rested and hungry, they rise.
    let (mut w, i) = lying_down(32, 19, 0.05, 0.16);
    let mut up_at = None;
    while w.meta.tick < 2 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR {
        w.step();
        if !w.agents[i].activity.is_asleep() {
            up_at = Some(hour(&w));
            break;
        }
    }
    let h = up_at.expect("a hungry sleeper rose before dawn");
    assert!(!(6..22).contains(&h), "rose at {h:02}:00");
}

#[test]
fn wake_bunching_census_runs() {
    // OST-261: the wake-bunching census of `examples/night_awake.rs` over a short opening.
    use hf_sim::view::sleep_census::SleepCensus;
    let mut w = World::from_setup(&hf_sim::setup::WorldSetup::new(1));
    let mut census = SleepCensus::default();
    for _ in 0..3 * TICKS_PER_DAY {
        w.step();
        census.observe_events(&w, &w.last_events);
        if w.meta.tick.is_multiple_of(TICKS_PER_HOUR) {
            census.observe_hour(&w);
        }
    }
    let r = census.report(24);
    assert!(
        r.day.wakings + r.nocturnal.wakings > 0,
        "three nights and nobody woke"
    );
    for k in [&r.day, &r.nocturnal] {
        assert!(
            (0.0..=1.0).contains(&k.busiest_share),
            "busiest share {}",
            k.busiest_share
        );
        assert!(k.busiest_minute < 24 * 60);
        assert_eq!(k.bedtimes.iter().sum::<u32>(), k.wakings);
    }
    assert!(
        r.light.people + r.other.people + r.nocturnal_share.people > 0,
        "nobody sampled a day"
    );
}

/// OST-463 (#180, rule 7): a scream in the night wakes the house, the light sleepers first.
/// A wound at 23:00 behind one wall (D111: a scream carries 16 tiles, a wall costs 6). At 9
/// tiles it comes faint (felt 15 of 16, strength 1/17): the light sleeper wakes and the sound
/// sleeper sleeps on. At 4 tiles it comes loud (felt 10, strength 7/17): both wake.
#[test]
fn a_scream_wakes_the_light_sleeper_first() {
    use hf_sim::body::{Part, WoundKind};
    use hf_sim::ids::TilePos;
    use hf_sim::mind::{Trait, Traits};
    use hf_sim::world::{Material as M, Shape, Tile, TileFlags};

    /// Who is still asleep, (light, sound), a tick after a scream `d` tiles off behind a wall.
    fn after_a_scream(d: i32) -> (bool, bool) {
        let mut p = GenParams::small();
        p.width = 64;
        p.height = 64;
        let mut w = World::generate(33, p);
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        w.items.clear();
        w.agents.clear();
        w.meta.tick = 10 * TICKS_PER_DAY + 23 * TICKS_PER_HOUR;
        let at = w.grid.surface(30, 30);
        // One wall, two tiles west of the scream, across every line from it to the sleepers.
        for y in 20..=40 {
            for z in [at.z, at.z + 1] {
                w.grid.set(
                    TilePos::new(28, y, z),
                    Tile {
                        material: M::STONE_BLOCK,
                        shape: Shape::Wall,
                        flags: TileFlags::NONE,
                    },
                );
            }
        }
        w.rebuild_caches();
        let victim = w.spawn_agent(Species::Person, at);
        let victim = w.agents.iter().position(|a| a.id == victim).unwrap();
        let now = w.meta.tick;
        let sleeper = |w: &mut World, y: i32, light: bool| {
            let id = w.spawn_agent(Species::Person, TilePos::new(30 - d, y, at.z));
            let i = w.agents.iter().position(|a| a.id == id).unwrap();
            let a = &mut w.agents[i];
            a.traits = Traits {
                list: if light {
                    vec![Trait::LightSleeper]
                } else {
                    vec![]
                },
            };
            a.needs.rest = 0.5;
            a.needs.hunger = 1.0;
            a.needs.thirst = 1.0;
            a.needs.warmth = 1.0;
            a.needs.social = 1.0;
            a.activity = Activity::Sleeping {
                bed: None,
                until: now + 8 * TICKS_PER_HOUR,
            };
            a.activity_ticks = 2 * TICKS_PER_HOUR as u32;
            i
        };
        let light = sleeper(&mut w, 30, true);
        let sound = sleeper(&mut w, 31, false);
        for i in [light, sound] {
            assert_eq!(w.agents[i].pos.dist(at), d);
        }
        hf_sim::systems::health::wound(
            &mut w,
            victim,
            Part::TORSO,
            WoundKind::Cut,
            0.6,
            0.2,
            "test",
            None,
        );
        w.step();
        (
            w.agents[light].activity.is_asleep(),
            w.agents[sound].activity.is_asleep(),
        )
    }

    let (light, sound) = after_a_scream(9);
    assert!(!light, "a light sleeper 9 tiles off behind a wall wakes");
    assert!(sound, "a sound sleeper 9 tiles off behind a wall sleeps on");
    let (light, sound) = after_a_scream(4);
    assert!(
        !light && !sound,
        "at 4 tiles both wake (light asleep {light}, sound asleep {sound})"
    );
}

/// OST-837's measure (#334), by scenario: when a child is wounded at night, a parent asleep
/// within hearing wakes and goes toward the child in at least 70% of cases. Sixteen nights: the
/// parent 3, 5, 7 or 9 tiles off, in the open or behind one wall, each a different person (their
/// own traits and dispositions, so some sleep soundly and some are cool). Within hearing is
/// every case here (the farthest, 9 behind a wall, is felt 15 of 16).
#[test]
fn a_parent_wakes_and_goes_to_a_child_hurt_at_night() {
    use hf_sim::body::{Part, WoundKind};
    use hf_sim::ids::TilePos;
    use hf_sim::time::TICKS_PER_YEAR;
    use hf_sim::world::{Material as M, Shape, Tile, TileFlags};

    /// Whether the parent woke and was going toward the child within 100 ticks.
    fn night(seed: u64, d: i32, walled: bool) -> bool {
        let mut p = GenParams::small();
        p.width = 64;
        p.height = 64;
        let mut w = World::generate(seed, p);
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        w.items.clear();
        w.agents.clear();
        let now = 10 * TICKS_PER_DAY + 23 * TICKS_PER_HOUR;
        w.meta.tick = now;
        let at = w.grid.surface(30, 30);
        if walled {
            for y in 20..=40 {
                for z in [at.z, at.z + 1] {
                    w.grid.set(
                        TilePos::new(29, y, z),
                        Tile {
                            material: M::STONE_BLOCK,
                            shape: Shape::Wall,
                            flags: TileFlags::NONE,
                        },
                    );
                }
            }
        }
        w.rebuild_caches();
        let cid = w.spawn_agent(Species::Person, at);
        let pid = w.spawn_agent(Species::Person, TilePos::new(30 - d, 30, at.z));
        let c = w.agents.iter().position(|a| a.id == cid).unwrap();
        let p = w.agents.iter().position(|a| a.id == pid).unwrap();
        w.agents[c].born = now as i64 - 6 * TICKS_PER_YEAR as i64;
        w.agents[c].mother = Some(pid);
        w.agents[c].activity = Activity::Sleeping {
            bed: None,
            until: now + 8 * TICKS_PER_HOUR,
        };
        let a = &mut w.agents[p];
        a.born = now as i64 - 30 * TICKS_PER_YEAR as i64;
        a.children.push(cid);
        a.needs.rest = 0.5;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
        a.activity = Activity::Sleeping {
            bed: None,
            until: now + 8 * TICKS_PER_HOUR,
        };
        a.activity_ticks = 2 * TICKS_PER_HOUR as u32;
        hf_sim::systems::health::wound(
            &mut w,
            c,
            Part::TORSO,
            WoundKind::Cut,
            0.6,
            0.2,
            "test",
            None,
        );
        for _ in 0..100 {
            w.step();
            if matches!(w.agents[p].activity, Activity::Going { to, .. } if to.dist(at) <= 1) {
                return true;
            }
        }
        false
    }

    let mut went = 0;
    let mut cases = Vec::new();
    for (k, (d, walled)) in [3, 5, 7, 9]
        .into_iter()
        .flat_map(|d| [(d, false), (d, true)])
        .cycle()
        .take(16)
        .enumerate()
    {
        let ok = night(4630 + k as u64, d, walled);
        went += ok as u32;
        cases.push(format!("{d}{}:{}", if walled { "w" } else { "" }, ok as u8));
    }
    let share = went as f32 / 16.0;
    eprintln!(
        "OST-837 measure: {went}/16 = {share:.2} ({})",
        cases.join(" ")
    );
    assert!(
        share >= 0.7,
        "a parent woke and went toward the child in {went} of 16 nights ({})",
        cases.join(" ")
    );
}

#[test]
fn a_child_at_a_workshop_does_not_sound_like_a_child_in_distress() {
    use hf_sim::mind::{Reading, SoundKind};
    use hf_sim::systems::perceive::{hear, Sound};
    let (mut w, i) = lying_down(463, 22, 0.2, 1.0);
    let at = w.agents[i].pos.offset(1, 0, 0);
    let child = w.spawn_agent(Species::Person, at);
    w.agents[i].children.push(child);
    w.sounds.push(Sound {
        at,
        loudness: SoundKind::Workshop.loudness(),
        kind: SoundKind::Workshop,
        source: Some(child),
        event: None,
    });
    hear(&mut w);
    let parent = &w.agents[i];
    assert!(parent
        .learning
        .observations
        .iter()
        .any(|o| { o.reading == Some(Reading::Heard(SoundKind::Workshop)) }));
    assert!(parent.activity.is_asleep());
    assert!(parent.heard_cry.is_none());
}

#[test]
fn an_arrival_can_witness_what_a_scream_wakes_a_sleeper_to() {
    use hf_sim::mind::{perception::witnesses, SoundKind};
    use hf_sim::systems::perceive::{hear, Sound};
    let (mut w, sleeper) = lying_down(463, 22, 0.2, 1.0);
    let at = w.agents[sleeper].pos.offset(1, 0, 0);
    let id = w.spawn_agent(Species::Person, at.offset(0, 1, 0));
    let arrival = w.agents.iter().position(|a| a.id == id).unwrap();
    w.sounds.push(Sound {
        at,
        loudness: SoundKind::Scream.loudness(),
        kind: SoundKind::Scream,
        source: None,
        event: None,
    });
    hear(&mut w);
    assert!(!w.agents[sleeper].activity.is_asleep());
    let saw = witnesses(&w, at, 3, false);
    assert!(saw.contains(&arrival));
    assert!(!saw.contains(&sleeper));
    w.meta.tick += 1;
    assert!(witnesses(&w, at, 3, false).contains(&sleeper));
}

#[test]
fn waking_normally_before_a_scream_is_different_from_being_woken_by_it() {
    use hf_sim::{
        intent::{Outcome, Purpose, Tactic, Target},
        mind::{perception::witnesses, SoundKind},
        systems::perceive::{hear, Sound},
    };
    for normal in [true, false] {
        let (mut w, i) = lying_down(463, 22, 0.2, 1.0);
        let pos = w.agents[i].pos;
        let at = pos.offset(1, 0, 0);
        let tick = w.tick();
        w.agents[i].intent.active = Some(Tactic {
            target: Target {
                purpose: Purpose::Sleep,
                at: pos,
                id: None,
            },
            aim: None,
            since: tick - 1,
            last_progress: tick - 1,
            expires: tick + 100,
            expected: 1.,
            duration: 100,
            risk: 0.,
            failures: 0,
            obstacle: None,
        });
        if normal {
            hf_sim::systems::act::rise(&mut w, i, tick, None);
        }
        w.sounds.push(Sound {
            at,
            loudness: SoundKind::Scream.loudness(),
            kind: SoundKind::Scream,
            source: None,
            event: None,
        });
        hear(&mut w);
        assert!(!w.agents[i].activity.is_asleep());
        assert_eq!(witnesses(&w, at, 3, false).contains(&i), normal);
        assert_eq!(
            w.agents[i].intent.history.last().unwrap().outcome,
            if normal {
                Outcome::Completed
            } else {
                Outcome::Interrupted
            }
        );
        w.meta.tick += 1;
        assert!(witnesses(&w, at, 3, false).contains(&i));
    }
}

/// OST-262. Two fed adults turn in together. Read when each actually
/// got out of bed, including the bed flag on the completed sleep.
#[test]
fn early_riser_is_up_before_the_rest() {
    use hf_sim::{events::EventKind, structures::StructureKind, world::Material};

    let (mut w, first) = lying_down(412, 20, 0.05, 1.0);
    let early = w.agents[first].id;
    let p = w.agents[first].pos;
    let other = w.spawn_agent(Species::Person, p.offset(2, 0, 0));
    let day = 2 * TICKS_PER_DAY;
    for (id, offset) in [(early, -2.0), (other, 0.0)] {
        let i = w.agents.iter().position(|a| a.id == id).unwrap();
        assert!(!w.agents[i].is_child(w.tick()));
        w.place_structure(StructureKind::Bed, w.agents[i].pos, Material::WOOD, false);
        let bed = w.structures.last().unwrap().id;
        let a = &mut w.agents[i];
        a.rhythm.as_mut().unwrap().offset_h = offset;
        a.needs.rest = 0.05;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
        a.activity = Activity::Sleeping {
            bed: Some(bed),
            until: day + 4 * TICKS_PER_HOUR,
        };
        a.activity_ticks = 0;
    }
    let mut wakes = Vec::new();
    while w.tick() < day + 6 * TICKS_PER_HOUR {
        w.step();
        for e in &w.last_events {
            if let EventKind::Slept { agent, in_bed, .. } = e.kind {
                if agent == early || agent == other {
                    assert!(in_bed);
                    wakes.push((agent, e.tick));
                }
            }
        }
    }
    assert_eq!(
        wakes,
        [
            (early, day + 4 * TICKS_PER_HOUR),
            (other, day + 6 * TICKS_PER_HOUR)
        ]
    );
}

/// The same 19:00 sleeper with the rhythm that seed 31 gives them.
/// Their own end of night still takes precedence over the 03:00 timer.
#[test]
fn a_fully_rested_early_sleeper_still_waits_for_their_own_morning() {
    let (mut w, i) = lying_down(31, 19, 0.05, 1.0);
    let offset = w.agents[i].rhythm.unwrap().offset_h;
    assert!((-2.0..-1.0).contains(&offset));
    let shift = (-offset * TICKS_PER_HOUR as f32).round() as u64;
    let dawn = 2 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR - shift;
    while w.tick() < dawn {
        assert!(w.agents[i].activity.is_asleep(), "up at {}", w.tick());
        w.step();
    }
    assert!(!w.agents[i].activity.is_asleep());
    assert!(hf_sim::time::Calendar::is_night(w.tick()));
}

#[test]
fn the_personal_night_has_two_bounds_and_keeps_the_daylight_clock() {
    use hf_sim::time::Calendar;
    let h = TICKS_PER_HOUR;
    for (offset, start, end) in [
        (-3.0, 20 * h, 4 * h),
        (-2.0, 20 * h, 4 * h),
        (-0.25, 22 * h - h / 4, 6 * h - h / 4),
        (0.0, 22 * h, 6 * h),
        (1.5, 23 * h + h / 2, 7 * h + h / 2),
        (2.0, 23 * h + h / 2, 7 * h + h / 2),
    ] {
        let night = |t| Calendar::rest_time_for(t, false, offset);
        assert!(!night(start - 1));
        assert!(night(start));
        assert!(night(TICKS_PER_DAY + end - 1));
        assert!(!night(TICKS_PER_DAY + end));
        assert!(night(0));
        for t in [8 * h - 1, 8 * h, 18 * h - 1, 18 * h] {
            assert_eq!(
                Calendar::rest_time_for(t, true, offset),
                Calendar::rest_time(t, true)
            );
        }
    }
}
