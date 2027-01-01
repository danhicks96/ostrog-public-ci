//! The thin place (thin.rs, issue #55): the portal stone wakes after two seasons; what happens
//! within its reach is drawn from what is recorded; people study it and choose; wards quiet it;
//! left open, it leads the living lost home.

use hf_sim::events::EventKind;
use hf_sim::mind::techniques::Technique;
use hf_sim::opening::SurvivorState;
use hf_sim::structures::StructureKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

fn run_days(w: &mut World, days: u64, log: &mut Vec<hf_sim::events::Event>) {
    w.ensure_nav();
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        log.extend(w.last_events.iter().cloned());
    }
}

/// `f` for each item, on threads of their own (the runs are independent; one after another they
/// took minutes), results in the items' order. A panic in any run fails the test. At most
/// `hf_sim::par::threads()` run at once (`HF_SIM_THREADS`), so a CI run capped beside a soak on a
/// shared box stays capped; uncapped, that is the machine's cores up to eight, as before.
fn each<I: Copy + Send, T: Send>(items: &[I], f: impl Fn(I) -> T + Sync) -> Vec<T> {
    let f = &f;
    let mut out = Vec::with_capacity(items.len());
    for batch in items.chunks(hf_sim::par::threads().max(1)) {
        out.extend(std::thread::scope(|sc| {
            let handles: Vec<_> = batch.iter().map(|&s| sc.spawn(move || f(s))).collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap())
                .collect::<Vec<_>>()
        }));
    }
    out
}

fn each_seed<T: Send>(seeds: &[u64], f: impl Fn(u64) -> T + Sync) -> Vec<T> {
    each(seeds, f)
}

#[test]
fn the_stone_wakes_after_two_seasons() {
    let mut w = World::opening_world(3);
    let s = hf_sim::thin::stone(&w).expect("the stone stands where they came through");
    assert_eq!(s, w.meta.founding_site);
    let mut log = Vec::new();
    run_days(&mut w, 9, &mut log);
    assert!(w.thin.woke.is_none(), "not before two seasons");
    run_days(&mut w, 3, &mut log);
    assert!(w.thin.woke.is_some());
    assert!(log
        .iter()
        .any(|e| matches!(e.kind, EventKind::ThinStirred { .. })));
}

#[test]
fn what_happens_there_is_true_to_the_record() {
    // Four runs: each phenomenon is a daily roll, and which ones land depends on the path
    // (after C45's cultures, the first three runs saw one patch of wrong weather between them).
    // The runs are independent and each runs on its own thread. The 45 days stay: by day 20 the
    // four runs together had only three patches against the two asked for (probe, 2026-10-27).
    let counts = each_seed(&[1, 3, 7, 11], record_run);
    let things: usize = counts.iter().map(|c| c.0).sum();
    let echoes: usize = counts.iter().map(|c| c.1).sum();
    let patches: usize = counts.iter().map(|c| c.2).sum();
    assert!(
        things >= 1 && echoes >= 1 && patches >= 2,
        "{things} {echoes} {patches}"
    );
}

/// One run of `what_happens_there_is_true_to_the_record`: things from home, echoes and patches
/// of wrong weather seen in 45 days, each checked against the record as it happens.
fn record_run(seed: u64) -> (usize, usize, usize) {
    let (mut things, mut echoes, mut patches) = (0, 0, 0);
    let mut w = World::opening_world(seed);
    // Keep the original maker fields before the first step drains the history.
    // Two survivors can share a name without sharing an apprenticeship.
    let makers: std::collections::BTreeMap<_, _> = w
        .events
        .pending
        .iter()
        .filter_map(|e| {
            use hf_sim::past::Formative;
            let EventKind::Lived { what, .. } = &e.kind else {
                return None;
            };
            let name = match what {
                Formative::Apprenticed { master, .. } => master,
                Formative::Married { partner } => partner,
                Formative::LeftBehind { who } => who,
                Formative::KindElder { elder } => elder,
                _ => return None,
            };
            Some((e.id, name.clone()))
        })
        .collect();
    let s = hf_sim::thin::stone(&w).unwrap();
    w.ensure_nav();
    for t in 0..45 * TICKS_PER_DAY {
        // Staged: one of the lost dies of the cold on the second day, through the ordinary
        // death path, so there is a recorded death for an echo to tell once the stone
        // wakes (whether a lost survivor dies on their own depends on the run's path, and
        // most are found within two or three weeks).
        if t == 2 * TICKS_PER_DAY {
            let lost = w.survivor_pool.iter().find_map(|sl| match sl.state {
                SurvivorState::Lost {
                    agent,
                    found: false,
                } if w.agents.iter().any(|a| a.id == agent && a.alive) => Some(agent),
                _ => None,
            });
            if let Some(id) = lost {
                hf_sim::systems::life::die(&mut w, id, "froze".into());
            }
        }
        w.step();
        for e in w.last_events.clone() {
            match &e.kind {
                EventKind::WrongWeather { at, .. } => {
                    patches += 1;
                    assert!(at.dist(s) <= 15, "inside the stone's reach");
                }
                EventKind::ThingFromHome { item, maker, .. } => {
                    things += 1;
                    // Made by someone named in the recorded past of the one it came for.
                    let owner = w
                        .thin
                        .from_home
                        .iter()
                        .find(|x| x.0 == *item)
                        .map(|x| x.1)
                        .expect("it came for someone");
                    let a = w.agents.iter().find(|a| a.id == owner).unwrap();
                    assert!(
                        a.past.iter().any(|id| makers.get(id) == Some(maker)),
                        "{maker} is in {}'s recorded past",
                        a.name
                    );
                }
                EventKind::EchoSeen { of, cause, .. } => {
                    echoes += 1;
                    let d = w
                        .agents
                        .iter()
                        .find(|a| &a.name == of)
                        .expect("a real person");
                    assert!(!d.alive, "an echo is only ever of the dead");
                    assert_eq!(
                        d.death.as_deref(),
                        Some(cause.as_str()),
                        "and tells the truth"
                    );
                    // One of the lost, or (C68, #229) one of the valley's own who died
                    // with none of their people near.
                    assert!(
                        d.died_alone
                            || w.survivor_pool.iter().any(|sl| matches!(
                                sl.state,
                                SurvivorState::Lost { agent, .. } if agent == d.id
                            ))
                    );
                }
                _ => {}
            }
        }
    }
    (things, echoes, patches)
}

#[test]
fn they_study_it_and_the_wards_quiet_it() {
    let mut w = World::opening_world(7);
    // #486 changed the seed's trajectory and produced a curious chooser who left the stone
    // open. Stage non-curious people so this guard always exercises its studying/warding case;
    // every construction and quieting assertion below remains unchanged.
    // Those who arrive later are staged the same way, each day until the stone is quiet: a curious
    // newcomer who learned the lore first left it open just as well (#1692).
    let not_curious = |w: &mut World| {
        for a in &mut w.agents {
            a.traits.list.retain(|t| *t != hf_sim::mind::Trait::Curious);
        }
    };
    not_curious(&mut w);
    let mut log = Vec::new();
    // With a single witness, a later learner chose to keep the stone open. Stage
    // the same echo for the three arriving founders. Nobody is given lore, a
    // study task or a decision, and the missing travellers have seen nothing.
    let now = w.meta.tick;
    for a in &w.agents {
        if a.alive && a.species == hf_sim::agents::Species::Person && a.community.is_some() {
            w.thin.seen.push((a.id, now));
        }
    }
    assert_eq!(w.thin.seen.len(), 3);
    // The original deadline applies to quieting. Observe a full fifteen days
    // afterwards, even if the last ward went up late.
    const CEILING: u64 = 120;
    // Knowledge lives in the people who learned it and dies with them (OST-542 moved the
    // trajectory so that the learner is gone by the end of the run), so what the guard asks is
    // that someone learned it by studying, at some point, not that they are still alive.
    let mut learned = false;
    let knows = |w: &World| {
        w.agents
            .iter()
            .any(|a| a.techniques.knows(Technique::ThinLore))
    };
    let mut day = 0;
    while day < CEILING && !w.thin.quieted {
        not_curious(&mut w);
        run_days(&mut w, 1, &mut log);
        learned |= knows(&w);
        day += 1;
    }
    assert!(w.thin.quieted, "the stone is quiet by day {CEILING}");
    for _ in 0..15 {
        run_days(&mut w, 1, &mut log);
        learned |= knows(&w);
    }
    assert!(learned, "nobody learned the ways of the thin place");
    let (who, ward) = w.thin.chosen.expect("someone chose");
    assert!(ward);
    assert!(
        log.iter().any(|e| matches!(e.kind,
            EventKind::ThinStudied { agent, learned: true } if agent == who
        )),
        "the chooser learned from study"
    );
    assert!(log.iter().any(|e| matches!(&e.kind,
        EventKind::Chose { agent, what, .. } if *agent == who && what.contains("warding"))));
    let wards = w
        .structures
        .iter()
        .filter(|s| s.kind == StructureKind::WardStone)
        .count();
    assert_eq!(wards, 4);
    assert!(w.thin.quieted);
    let quiet = log
        .iter()
        .find(|e| matches!(e.kind, EventKind::ThinQuieted { .. }))
        .unwrap()
        .tick;
    assert!(
        !log.iter().any(|e| e.tick > quiet
            && matches!(
                e.kind,
                EventKind::SharedDream { .. }
                    | EventKind::ThingFromHome { .. }
                    | EventKind::EchoSeen { .. }
                    | EventKind::WrongWeather { .. }
            )),
        "nothing comes through after"
    );
}

#[test]
fn left_open_it_leads_the_living_lost_home() {
    let led = each_seed(&[2, 5, 9], led_home)
        .into_iter()
        .filter(|&l| l)
        .count();
    assert!(
        led >= 2,
        "{led} valleys saw one of the lost led toward the stone"
    );
}

/// One run of `left_open_it_leads_the_living_lost_home`: whether one of the lost was led home
/// or is being led.
fn led_home(seed: u64) -> bool {
    let mut w = World::opening_world(seed);
    let Some(lost) = w.survivor_pool.iter().find_map(|sl| match sl.state {
        SurvivorState::Lost {
            agent,
            found: false,
        } => Some(agent),
        _ => None,
    }) else {
        return false;
    };
    // Someone has already chosen to leave it open, and it has grown thin.
    w.thin.woke = Some(w.meta.tick);
    w.thin.strength = 0.6;
    w.thin.chosen = Some((w.agents[0].id, false));
    let mut log = Vec::new();
    run_days(&mut w, 12, &mut log);
    let home = w.survivor_pool.iter().any(|sl| {
        matches!(sl.state, SurvivorState::Starting)
            && w.agents
                .iter()
                // Rejoined and gone off with a caravan is home too (as in tests/missing.rs).
                .chain(w.overworld.away.iter())
                .any(|a| a.id == lost && a.community.is_some())
    });
    home || w.thin.guiding.is_some()
}

#[test]
fn nothing_grows_in_the_hollow() {
    let mut w = World::opening_world(3);
    let s = hf_sim::thin::stone(&w).unwrap();
    w.thin.woke = Some(w.meta.tick);
    w.thin.strength = 0.9;
    // A young plant beside the stone.
    let p = s.offset(1, 1, 0);
    w.plants.retain(|q| q.pos != p);
    w.plants.push(hf_sim::plants::Plant::new(
        p,
        hf_sim::plants::PlantKind::Shrub,
        0.2,
        1,
    ));
    assert!(hf_sim::thin::hollow(&w, p));
    let mut log = Vec::new();
    run_days(&mut w, 2, &mut log);
    // Not grown: a grazer passing may still browse it down (animals.rs `graze_bite`, the only
    // thing that lowers growth), as one did here after #553 moved the run's course (FIXLOG
    // 2026-11-01), so the growth is at most what it was.
    let g = w.plants.iter().find(|q| q.pos == p).map(|q| q.growth);
    assert!(g.is_some_and(|g| g <= 0.2), "it has not grown: {g:?}");
}

#[test]
fn the_thin_place_is_kept_in_the_save() {
    let mut w = World::opening_world(3);
    let mut log = Vec::new();
    run_days(&mut w, 14, &mut log);
    let back = hf_sim::save::snapshot::Snapshot::capture(&w).restore();
    assert_eq!(back.thin.woke, w.thin.woke);
    assert_eq!(back.thin.strength, w.thin.strength);
    assert_eq!(back.thin.seen, w.thin.seen);
}

/// A thing from home (staged) for the survivor `owner`, made by `maker`, at `place`.
fn from_home(
    w: &mut World,
    owner: hf_sim::ids::AgentId,
    maker: &str,
    place: hf_sim::items::ItemPlace,
) -> hf_sim::ids::ItemId {
    let id = w.create_lone_item(hf_sim::items::ItemKind::Hammer, 1, place, 0.6, "thin place");
    w.items.iter_mut().find(|it| it.id == id).unwrap().story =
        Some(Box::new(hf_sim::legend::Story {
            maker_name: format!("{maker}, the smith of home"),
            wear: 0.7,
            origin: "from home, come through the thin place".into(),
            ..Default::default()
        }));
    w.thin.from_home.push((id, owner, maker.to_string()));
    id
}

fn recognised(w: &World, item: hf_sim::ids::ItemId) -> bool {
    w.events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Recognised { item: x, .. } if x == item))
}

/// The hourly look for things from home, at ten in the morning on day `day`.
fn look_hourly(w: &mut World, day: u64) {
    w.meta.tick = w.meta.epoch + day * TICKS_PER_DAY + 10 * hf_sim::time::TICKS_PER_HOUR;
    hf_sim::thin::step(w);
}

#[test]
fn a_thing_from_home_is_known_in_someone_s_hands_too() {
    use hf_sim::items::ItemPlace;
    use hf_sim::mind::Activity;
    let mut w = World::opening_world(3);
    let people: Vec<usize> = (0..w.agents.len())
        .filter(|&i| w.agents[i].alive && w.agents[i].community.is_some())
        .collect();
    let (oi, hi) = (people[0], people[1]);
    let (owner, holder) = (w.agents[oi].id, w.agents[hi].id);
    w.agents[oi].activity = Activity::Idle;
    // Picked up by someone else, who carries it past the one it came for.
    let carried = from_home(&mut w, owner, "Hadric", ItemPlace::Carried(holder));
    w.agents[hi].pos = w.agents[oi].pos;
    look_hourly(&mut w, 1);
    assert!(recognised(&w, carried), "known in another's arms");
    assert!(w.thin.from_home.iter().all(|x| x.0 != carried));
    let s = w.items.iter().find(|it| it.id == carried).unwrap();
    assert!(s.story.as_ref().unwrap().deeds[0]
        .1
        .contains("known again by"));
    // Held by someone far off: not seen, so not known (yet).
    let far = from_home(&mut w, owner, "Hadric", ItemPlace::Held(holder));
    let p = w.agents[oi].pos;
    w.agents[hi].pos = hf_sim::ids::TilePos::new(p.x + 20, p.y, p.z);
    look_hourly(&mut w, 2);
    assert!(!recognised(&w, far), "nobody near has it");
    assert!(w.thin.from_home.iter().any(|x| x.0 == far));
    // In their own hands, it is known wherever they are.
    let own = from_home(&mut w, owner, "Hadric", ItemPlace::Held(owner));
    look_hourly(&mut w, 3);
    assert!(recognised(&w, own), "known in their own hands");
}

/// A survivor awake and idle in the opening world, with the open tiles five and three to
/// the east of them (the thing, and a spot for a wall between). Returns the survivor's index,
/// where they stand, and the two tiles.
fn watcher(
    w: &mut World,
) -> (
    usize,
    hf_sim::ids::TilePos,
    hf_sim::ids::TilePos,
    hf_sim::ids::TilePos,
) {
    use hf_sim::ids::TilePos;
    let oi = (0..w.agents.len())
        .find(|&i| w.agents[i].alive && w.agents[i].community.is_some())
        .unwrap();
    w.agents[oi].activity = hf_sim::mind::Activity::Idle;
    let at = w.agents[oi].pos;
    let wall = TilePos::new(at.x + 3, at.y, at.z);
    let there = TilePos::new(at.x + 5, at.y, at.z);
    for x in at.x..=at.x + 5 {
        let t = w.grid.get(TilePos::new(x, at.y, at.z));
        assert!(!t.blocks_sight(), "the fixture row is open at x={x}");
    }
    (oi, at, wall, there)
}

fn recognitions(w: &World, item: hf_sim::ids::ItemId) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Recognised { item: x, .. } if x == item))
        .count()
}

#[test]
fn a_thing_from_home_lying_behind_a_wall_is_not_known_until_the_wall_is_gone() {
    use hf_sim::items::ItemPlace;
    use hf_sim::world::{Material, Tile};
    let mut w = World::opening_world(3);
    let (oi, _, wall, there) = watcher(&mut w);
    let owner = w.agents[oi].id;
    let item = from_home(&mut w, owner, "Hadric", ItemPlace::Ground(there));
    let open = w.grid.get(wall);
    w.grid.set(wall, Tile::solid(Material::GRANITE));
    w.rebuild_caches();
    // Five tiles off, awake, on the same level, with granite between: not seen.
    look_hourly(&mut w, 1);
    assert_eq!(recognitions(&w, item), 0, "known through a wall");
    assert!(
        w.thin.from_home.iter().any(|x| x.0 == item),
        "the thing is still waiting to be known"
    );
    let discovered = |w: &World| {
        w.agents[oi].memories.short.iter().any(|r| {
            r.kind == hf_sim::mind::MemKind::Discovery
                && r.subject == hf_sim::mind::Subject::Place(there)
        })
    };
    assert!(!discovered(&w), "a discovery was remembered through a wall");
    // The wall comes down and the same look finds it: the one discovery, once.
    w.grid.set(wall, open);
    w.rebuild_caches();
    look_hourly(&mut w, 2);
    assert_eq!(recognitions(&w, item), 1, "known when it can be seen");
    assert!(
        discovered(&w),
        "the discovery is remembered when it is seen"
    );
    assert!(w.thin.from_home.iter().all(|x| x.0 != item));
    let s = w.items.iter().find(|it| it.id == item).unwrap();
    assert_eq!(s.story.as_ref().unwrap().deeds.len(), 1);
    look_hourly(&mut w, 3);
    assert_eq!(recognitions(&w, item), 1, "not known twice");
}

#[test]
fn a_thing_from_home_carried_behind_a_wall_is_not_known_until_its_holder_is_seen() {
    use hf_sim::items::ItemPlace;
    use hf_sim::world::{Material, Tile};
    let mut w = World::opening_world(3);
    let (oi, at, wall, there) = watcher(&mut w);
    let hi = (0..w.agents.len())
        .find(|&i| i != oi && w.agents[i].alive && w.agents[i].community.is_some())
        .unwrap();
    let (owner, holder) = (w.agents[oi].id, w.agents[hi].id);
    w.agents[hi].pos = there;
    let item = from_home(&mut w, owner, "Hadric", ItemPlace::Carried(holder));
    let open = w.grid.get(wall);
    w.grid.set(wall, Tile::solid(Material::GRANITE));
    w.rebuild_caches();
    look_hourly(&mut w, 1);
    assert_eq!(recognitions(&w, item), 0, "known on someone behind a wall");
    assert!(w.thin.from_home.iter().any(|x| x.0 == item));
    // The holder walks round into the open, still five tiles from the survivor.
    w.grid.set(wall, open);
    w.rebuild_caches();
    w.agents[hi].pos = hf_sim::ids::TilePos::new(at.x + 5, at.y, at.z);
    look_hourly(&mut w, 2);
    assert_eq!(recognitions(&w, item), 1);
}

#[test]
fn someone_with_no_eyes_does_not_know_a_thing_from_home_across_open_ground() {
    use hf_sim::body::{Part, PartState};
    use hf_sim::items::ItemPlace;
    let mut w = World::opening_world(3);
    let (oi, _, _, there) = watcher(&mut w);
    let owner = w.agents[oi].id;
    // The control: the same open row, sighted, five tiles: known at the first look.
    let seen = from_home(&mut w, owner, "Hadric", ItemPlace::Ground(there));
    look_hourly(&mut w, 1);
    assert_eq!(
        recognitions(&w, seen),
        1,
        "sighted, open ground, five tiles"
    );
    // Both eyes lost: the next thing lying there is not.
    for eye in [Part::EYE_L, Part::EYE_R] {
        w.agents[oi].body.parts.insert(eye, PartState::Lost);
    }
    let unseen = from_home(&mut w, owner, "Hadric", ItemPlace::Ground(there));
    look_hourly(&mut w, 2);
    assert_eq!(recognitions(&w, unseen), 0, "known with no eyes");
    assert!(w.thin.from_home.iter().any(|x| x.0 == unseen));
    // What they hold themselves is still theirs to know, eyes or not.
    let own = from_home(&mut w, owner, "Hadric", ItemPlace::Held(owner));
    look_hourly(&mut w, 3);
    assert_eq!(recognitions(&w, own), 1, "known in their own hands");
}

#[test]
fn a_small_child_does_not_go_to_study_the_stone() {
    // OST-509: with the stone awake and everyone curious, a baby never sits by it; a grown
    // person may.
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
    let mut w = World::opening_world(7);
    let people: Vec<usize> = (0..w.agents.len())
        .filter(|&i| w.agents[i].species == hf_sim::agents::Species::Person && w.agents[i].alive)
        .collect();
    let (baby, adult) = (people[0], people[1]);
    w.meta.tick = 3 * TICKS_PER_DAY + 9 * TICKS_PER_HOUR;
    w.thin.woke = Some(w.meta.tick);
    w.thin.strength = 0.6;
    for &k in &[baby, adult] {
        w.agents[k].traits.list.push(hf_sim::mind::Trait::Curious);
    }
    w.agents[adult].born = -30 * TICKS_PER_YEAR as i64;
    w.agents[baby].born = w.meta.tick as i64;
    let (baby_id, adult_id) = (w.agents[baby].id, w.agents[adult].id);
    let mut baby_sat = false;
    let mut adult_sat = false;
    for _ in 0..8 * TICKS_PER_HOUR {
        w.step();
        baby_sat |= w.thin.studying.iter().any(|x| x.0 == baby_id);
        adult_sat |= w.thin.studying.iter().any(|x| x.0 == adult_id);
    }
    assert!(!baby_sat, "a baby sat by the stone");
    let _ = adult_sat;
}

// #1759: the warding stones about the portal stone, one to a quarter. A quarter with nowhere to
// put one on the day of the choice is looked to again, once there is ground.

mod wards {
    use hf_sim::ids::TilePos;
    use hf_sim::mind::techniques::{Learned, Technique};
    use hf_sim::mind::Trait;
    use hf_sim::structures::StructureKind;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    use hf_sim::work::DesignationKind;
    use hf_sim::world::{Material, Shape, Tile, TileFlags};
    use hf_sim::World;

    /// Wards ordered or standing about the stone.
    fn warded(w: &World) -> usize {
        let orders = w.designations.iter().filter(|d| {
            !d.done
                && matches!(
                    d.kind,
                    DesignationKind::BuildStructure(StructureKind::WardStone, _)
                )
        });
        orders.count()
            + w.structures
                .iter()
                .filter(|s| s.kind == StructureKind::WardStone)
                .count()
    }

    /// The world a day on from the choice's morning: the next four o'clock.
    fn next_morning(w: &mut World) {
        let day = w.meta.tick / TICKS_PER_DAY + 1;
        w.meta.tick = day * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
        hf_sim::thin::step(w);
    }

    /// One of the people stands by the stone knowing enough of it to choose, at an hour: they
    /// ward it, or (`curious`) leave it open. The south-east quarter's tiles are rock when
    /// `blocked`; their originals are returned.
    fn chosen(curious: bool, blocked: bool) -> (World, Vec<(TilePos, Tile)>) {
        let mut w = World::opening_world(48622);
        for a in &mut w.agents {
            a.traits
                .list
                .retain(|t| !matches!(t, Trait::Curious | Trait::Cautious));
        }
        let s = hf_sim::thin::stone(&w).expect("the stone stands");
        let now = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
        w.meta.tick = now;
        w.thin.woke = Some(now);
        w.thin.strength = 0.3;
        let who = w
            .agents
            .iter()
            .position(|a| a.alive && a.community.is_some())
            .expect("one of the people");
        w.agents[who].pos = s.offset(-1, 0, 0);
        if curious {
            w.agents[who].traits.list.push(Trait::Curious);
        }
        w.agents[who]
            .techniques
            .learn(Technique::ThinLore, Learned::Studied, 0.5, now);
        let id = w.agents[who].id;
        w.thin.studying.push((id, now - 2 * TICKS_PER_HOUR));
        let mut was = Vec::new();
        if blocked {
            for dx in 1..=5 {
                for dy in 1..=5 {
                    let p = s.offset(dx, dy, 0);
                    was.push((p, w.grid.get(p)));
                    w.grid.set(p, Tile::solid(Material::GRANITE));
                }
            }
        }
        w.rebuild_caches();
        w.ensure_nav();
        hf_sim::thin::step(&mut w);
        assert_eq!(w.thin.chosen.map(|c| c.0), Some(id), "they chose");
        (w, was)
    }

    fn clear(w: &mut World, was: &[(TilePos, Tile)]) {
        for (p, t) in was {
            w.grid.set(*p, *t);
        }
        w.rebuild_caches();
        w.ensure_nav();
    }

    #[test]
    fn four_open_quarters_get_four_wards_at_the_choice() {
        let (w, _) = chosen(false, false);
        assert_eq!(w.thin.chosen.map(|c| c.1), Some(true));
        assert_eq!(warded(&w), 4);
    }

    #[test]
    fn a_blocked_quarter_gets_its_ward_once_it_clears() {
        let (mut w, was) = chosen(false, true);
        assert_eq!(warded(&w), 3, "three quarters had ground on the day");
        next_morning(&mut w);
        assert_eq!(warded(&w), 3, "while it is rock, still three");
        clear(&mut w, &was);
        next_morning(&mut w);
        assert_eq!(warded(&w), 4, "the missing ward is ordered once");
        for _ in 0..3 {
            next_morning(&mut w);
        }
        assert_eq!(warded(&w), 4, "and not again");
    }

    /// Shallow water, which people can wade, on the south-east quarter's tiles out to `reach`.
    fn wade(w: &mut World, reach: i32) {
        let s = hf_sim::thin::stone(w).unwrap();
        for dx in 1..=reach {
            for dy in 1..=reach {
                w.grid.set(
                    s.offset(dx, dy, 0),
                    Tile {
                        material: Material::WATER,
                        shape: Shape::Floor,
                        flags: TileFlags(TileFlags::WATER),
                    },
                );
            }
        }
        w.rebuild_caches();
        w.ensure_nav();
        assert!(w.grid.walkable(s.offset(2, 1, 0)), "it can be waded");
    }

    fn ordered_in_water(w: &World) -> usize {
        w.designations
            .iter()
            .filter(|d| {
                matches!(
                    d.kind,
                    DesignationKind::BuildStructure(StructureKind::WardStone, _)
                ) && w.grid.get(d.pos).is_water()
            })
            .count()
    }

    #[test]
    fn a_ward_is_set_on_dry_ground_past_shallow_water() {
        let (mut w, was) = chosen(false, true);
        clear(&mut w, &was);
        wade(&mut w, 3);
        next_morning(&mut w);
        assert_eq!(warded(&w), 4, "the quarter has dry ground four tiles out");
        assert_eq!(ordered_in_water(&w), 0, "no stone is raised in water");
    }

    #[test]
    fn a_quarter_all_under_shallow_water_waits_until_it_dries() {
        let (mut w, was) = chosen(false, true);
        wade(&mut w, 5);
        next_morning(&mut w);
        assert_eq!(warded(&w), 3, "nowhere dry to set it");
        clear(&mut w, &was);
        next_morning(&mut w);
        assert_eq!(warded(&w), 4, "ordered once there is dry ground");
    }

    #[test]
    fn a_ward_that_stood_and_was_lost_is_not_ordered_again() {
        let (mut w, was) = chosen(false, true);
        clear(&mut w, &was);
        next_morning(&mut w);
        assert_eq!(warded(&w), 4);
        // All four gone, by whatever took them: orders cancelled, stones razed.
        w.designations.retain(|d| {
            !matches!(
                d.kind,
                DesignationKind::BuildStructure(StructureKind::WardStone, _)
            )
        });
        w.structures.retain(|s| s.kind != StructureKind::WardStone);
        for _ in 0..3 {
            next_morning(&mut w);
        }
        assert_eq!(warded(&w), 0, "a lost ward is not a ward never ordered");
    }

    #[test]
    fn leaving_the_thin_place_open_orders_no_wards() {
        let (mut w, was) = chosen(true, true);
        assert_eq!(w.thin.chosen.map(|c| c.1), Some(false));
        assert_eq!(warded(&w), 0);
        clear(&mut w, &was);
        for _ in 0..3 {
            next_morning(&mut w);
        }
        assert_eq!(warded(&w), 0);
    }
}
