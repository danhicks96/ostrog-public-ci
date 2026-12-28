//! OST-350 (#104): fear of the ice, formed from what was seen or lived through. A fisher goes
//! through a frozen pond by the real path (`fish::caught` with a roll that hits) and the world
//! steps once, so the fall is flushed and read by the fears stage of the pipeline.

use hf_sim::agents::Species;
use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::fears::{FearOf, Fears};
use hf_sim::mind::perception::line_of_sight;
use hf_sim::mind::{Activity, Dispositions};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{DesignationId, DesignationKind, ResKey};
use hf_sim::World;

#[derive(Clone)]
struct Pond {
    w: World,
    spot: TilePos,
    faller: usize,
    others: Vec<usize>,
}

fn kin(w: &World, a: usize, b: usize) -> bool {
    let (x, y) = (&w.agents[a], &w.agents[b]);
    x.partner == Some(y.id)
        || y.partner == Some(x.id)
        || x.mother == Some(y.id)
        || x.father == Some(y.id)
        || y.mother == Some(x.id)
        || y.father == Some(x.id)
        || (x.mother.is_some() && x.mother == y.mother)
        || (x.father.is_some() && x.father == y.father)
}

/// A valley with a pond near its people frozen over, a grown fisher on its bank, and `n` grown
/// neighbours, none of them kin to the fisher or caring for them, standing in plain sight of the
/// ice within six tiles of it. Every one of them has middling caution and cheer, so the strength
/// of a fear is the issue's base number times 1.1.
fn frozen_pond(n: usize) -> Pond {
    (0..20u64)
        .find_map(|seed| try_frozen_pond(seed, n))
        .expect("no frozen pond with a bank and neighbours in sight in twenty seeds")
}

fn try_frozen_pond(seed: u64, n: usize) -> Option<Pond> {
    let mut w = World::opening_world(seed);
    let home = w.communities[0].home;
    let spot = hf_sim::fish::spot(&w, home)?;
    w.weather.temperature_c = -8.0;
    if w.temp_at(spot) >= -2.0 {
        return None;
    }
    let tick = w.meta.tick;
    let people: Vec<usize> = (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            a.alive && a.species == Species::Person && a.community.is_some() && !a.is_child(tick)
        })
        .collect();
    let &faller = people.first()?;
    let dry = |p: TilePos| w.grid.walkable(p) && !w.grid.get(p).is_water();
    let bank = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .map(|(a, b)| spot.offset(*a, *b, 0))
        .find(|p| dry(*p))?;
    let mut sights = Vec::new();
    for dy in -6..=6 {
        for dx in -6..=6 {
            let p = spot.offset(dx, dy, 0);
            if p != bank && dry(p) && line_of_sight(&w.grid, p, spot) {
                sights.push(p);
            }
        }
    }
    let others: Vec<usize> = people[1..]
        .iter()
        .copied()
        .filter(|&k| !kin(&w, faller, k))
        .take(n)
        .collect();
    if others.len() < n || sights.len() < n {
        return None;
    }
    let fid = w.agents[faller].id;
    for (k, p) in std::iter::once((faller, bank)).chain(others.iter().copied().zip(sights)) {
        let a = &mut w.agents[k];
        a.pos = p;
        a.from = p;
        a.path.clear();
        a.activity = Activity::Loitering { ticks_left: 10_000 };
        a.dispositions = Some(Dispositions::default());
        a.relationships.remove(&fid);
    }
    Some(Pond {
        w,
        spot,
        faller,
        others,
    })
}

/// Asleep for days yet (no `u64::MAX`: the waking check adds hours to `until`).
fn sleep(w: &mut World, k: usize) {
    let until = w.meta.tick + 10 * TICKS_PER_DAY;
    w.agents[k].activity = Activity::Sleeping { bed: None, until };
}

/// Morning after morning on the ice (a new tick, a new roll) until it gives way under the
/// fisher; then one step of the world. The id of the fall's row.
fn through_the_ice(p: &mut Pond) -> EventId {
    let i = p.faller;
    let mut mornings = 0;
    while p.w.agents[i].alive {
        mornings += 1;
        assert!(mornings < 5_000, "the ice never gave way");
        p.w.meta.tick += 1;
        hf_sim::fish::caught(&mut p.w, i, p.spot);
    }
    p.w.step();
    let who = p.w.agents[i].id;
    p.w.last_events
        .iter()
        .find(|e| matches!(e.kind, EventKind::WentThroughIce { agent, .. } if agent == who))
        .map(|e| e.id)
        .expect("the fall was flushed this step")
}

fn came_to_fear(w: &World, who: AgentId) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| {
            e.severity == Severity::Minor
                && matches!(e.kind, EventKind::CameToFear { agent, of: FearOf::Ice } if agent == who)
        })
        .count()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn seeing_a_neighbour_drown_through_the_ice_leaves_a_fear_of_ice() {
    let mut p = frozen_pond(1);
    let seer = p.others[0];
    let fell = through_the_ice(&mut p);
    let w = &p.w;
    let a = &w.agents[seer];
    let fear = a.fears.get(FearOf::Ice).unwrap_or_else(|| {
        panic!(
            "{} saw the ice take a neighbour from {} tiles and fears nothing: {:?}",
            a.name,
            a.pos.dist(p.spot),
            a.fears
        )
    });
    // A drowning seen: 0.5, times (0.6 + caution 0.5).
    assert!(close(fear.strength, 0.55), "strength {}", fear.strength);
    assert_eq!(fear.cause, fell, "the fear points at the fall's row");
    assert_eq!(fear.faced, 0);
    assert_eq!(came_to_fear(w, a.id), 1, "said once, as a minor line");
    let line = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::CameToFear { agent, .. } if agent == a.id))
        .unwrap();
    assert_eq!(line.kind_name(), "came_to_fear");
    assert!(hf_sim::view::history::RecordGroup::Troubles.keeps(line.kind_name()));
    assert_eq!(
        hf_sim::view::narrate::line(w, line),
        format!("{} has come to fear the ice.", a.name)
    );
    let dead = &w.agents[p.faller];
    assert!(!dead.alive);
    assert!(dead.fears.is_empty(), "the drowned fear nothing now");
}

/// The sleeper lies within sight of the ice, so it is sleep that keeps them from seeing it, not
/// a wall; a neighbour awake beside them comes to fear it. The drowning one's scream may wake
/// the sleeper (OST-463), but only once the fall is over: they wake to it, they did not see it.
#[test]
fn a_sleeper_in_the_house_does_not_see_it() {
    let mut p = frozen_pond(2);
    let (awake, asleep) = (p.others[0], p.others[1]);
    sleep(&mut p.w, asleep);
    through_the_ice(&mut p);
    let w = &p.w;
    assert!(
        w.agents[asleep].fears.is_empty(),
        "the sleeper saw nothing: {:?}",
        w.agents[asleep].fears
    );
    assert_eq!(came_to_fear(w, w.agents[asleep].id), 0);
    assert!(
        w.agents[awake].fears.strength(FearOf::Ice) > 0.0,
        "the one awake beside them saw it"
    );
}

/// A fall lived through (none can be yet; OST-349 adds them, so the row is pushed by hand):
/// the one who climbed out fears the ice most, a friend who saw it more than a stranger who did.
#[test]
fn one_who_climbs_out_of_the_ice_fears_it_more_than_those_who_saw() {
    let mut p = frozen_pond(2);
    let (friend, stranger) = (p.others[0], p.others[1]);
    let fid = p.w.agents[p.faller].id;
    p.w.agents[friend]
        .relationships
        .entry(fid)
        .or_default()
        .opinion = 0.8;
    let tick = p.w.meta.tick;
    let fell = p.w.events.push(
        tick,
        Some(p.spot),
        Severity::Notable,
        EventKind::WentThroughIce {
            agent: fid,
            at: p.spot,
            survived: true,
        },
    );
    p.w.step();
    let w = &p.w;
    let ice = |k: usize| w.agents[k].fears.strength(FearOf::Ice);
    // Climbed out: 0.7; a friend who saw: 0.3 + 0.2; a stranger who saw: 0.3. Each times 1.1.
    assert!(close(ice(p.faller), 0.77), "faller {}", ice(p.faller));
    assert!(close(ice(friend), 0.55), "friend {}", ice(friend));
    assert!(close(ice(stranger), 0.33), "stranger {}", ice(stranger));
    assert_eq!(
        w.agents[p.faller].fears.get(FearOf::Ice).map(|f| f.cause),
        Some(fell)
    );
}

/// A Fish order at the pond, as the planner posts one (settlement.rs 7c).
fn post_fishing(w: &mut World, at: TilePos) -> DesignationId {
    let mut d = hf_sim::systems::settlement::make(w, DesignationKind::Fish, at, 7);
    d.requirements = vec![];
    let id = d.id;
    w.designations.push(d);
    id
}

/// The water at `at` stays ice whatever the day brings: the weather as it would be, held at
/// `c` C or colder, re-forced before each step (the weather system writes it every step).
fn hold_frozen(w: &mut World, c: f32) {
    w.force_weather = None;
    let mut wx = hf_sim::systems::weather::current(w);
    wx.temperature_c = wx.temperature_c.min(c);
    w.force_weather = Some(wx);
    w.weather = wx;
}

/// A day of the pond world held frozen, the stores kept full (a fed valley: rule 7's
/// override never fires) and a Fish order always open on the ice: each hour that no Fish order
/// lies untaken, one is posted, so the order is there for `who` whenever they choose, not only
/// when nobody else holds it. `who` stays in the valley: held as just back from the road
/// (`last_caravan`), no party takes them away for days (one of them leading a caravan out on
/// day 7 or day 12 of one twin, not the other, decided the count before). Each morning's ice
/// fishing is counted: (by `who`, by anyone while `who` is in the valley: a morning they are
/// gone, on a journey or dead, is not one they could have taken). `fearless` clears `who`'s
/// fears before every step.
fn ice_day(p: &mut Pond, id: AgentId, fearless: bool) -> (u32, u32) {
    let w = &mut p.w;
    let home = w.communities[0].home;
    let cid = w.communities[0].id;
    let (mut mine, mut all) = (0, 0);
    for t in 0..TICKS_PER_DAY {
        hold_frozen(w, -5.0);
        if t % TICKS_PER_HOUR == 0 {
            if hf_sim::systems::settlement::food_days(w, cid) < 5.0 {
                w.create_item(ItemKind::Meal, 40, ItemPlace::Ground(home), 1.0, "meal");
            }
            if !w.designations.iter().any(|d| {
                !d.done
                    && matches!(d.kind, DesignationKind::Fish)
                    && w.reservations.holder(ResKey::Designation(d.id)).is_none()
            }) {
                post_fishing(w, p.spot);
            }
        }
        // By id, not index: a person who leaves the map is taken out of `agents`.
        let here = w.agents.iter().position(|a| a.id == id && a.alive);
        if let Some(k) = here {
            w.agents[k].last_caravan = w.meta.tick;
            if fearless {
                w.agents[k].fears = Fears::default();
            }
        }
        w.step();
        for e in &w.last_events {
            if let EventKind::Fished {
                agent, ice: true, ..
            } = e.kind
            {
                all += u32::from(here.is_some());
                mine += u32::from(agent == id);
            }
        }
    }
    (mine, all)
}

/// Over twenty consecutive fed days in `seed` while the witness remains, compare each day to a
/// copy of the same morning without the seer's fear. This measures the effect on work from
/// matched opportunities, including actual completed trips. A witness who dies or leaves the
/// valley ends sampling, and the fifteen-morning minimum per pond still requires enough evidence.
/// Returns `(afraid, all_afraid, fearless, all_fearless)`.
fn ice_fishing_sample(seed: u64) -> (u32, u32, u32, u32) {
    let mut p = try_frozen_pond(seed, 1).expect("a frozen pond with a neighbour in sight");
    let seer = p.others[0];
    through_the_ice(&mut p);
    let fear = p.w.agents[seer].fears.strength(FearOf::Ice);
    assert!(
        close(fear, 0.55),
        "seed {seed}: the seer fears the ice: {fear}"
    );
    hold_frozen(&mut p.w, -5.0);
    assert!(
        hf_sim::fish::is_ice(&p.w, p.spot),
        "seed {seed}: the pond is ice"
    );
    let order = post_fishing(&mut p.w, p.spot);
    let a = &p.w.agents[seer];
    let lean = hf_sim::fears::lean(&p.w, a, order, Some(10.0));
    // 1 - 1.15 * 0.55.
    assert!(
        close(lean, 0.3675),
        "seed {seed}: the ice order weighs x{lean} on them"
    );

    // No ice, no fear of it: the same order on a thawed day weighs on them as on anyone.
    let mut thaw = p.w.clone();
    let mut wx = hf_sim::systems::weather::current(&thaw);
    wx.temperature_c = 8.0;
    thaw.force_weather = Some(wx);
    thaw.weather = wx;
    assert!(
        !hf_sim::fish::is_ice(&thaw, p.spot),
        "seed {seed}: the pond has thawed"
    );
    let lean = hf_sim::fears::lean(&thaw, &thaw.agents[seer], order, Some(10.0));
    assert_eq!(lean, 1.0, "seed {seed}: no ice, nothing feared");

    let started = std::time::Instant::now();
    let id = p.w.agents[seer].id;
    let (mut afraid, mut all_afraid, mut fearless, mut all_fearless) = (0, 0, 0, 0);
    for _ in 0..20 {
        // The witness continues uninterrupted until lost. Only the counterfactual is
        // disposable. Both start with the same people, needs and open orders. Someone dead or
        // walked out of the valley (`!alive` here) never returns, so no later morning can be
        // matched; someone on a journey (`overworld.away`) returns in both twins together.
        if p.w.agents.iter().any(|a| a.id == id && !a.alive) {
            break;
        }
        let mut calm = p.clone();
        let ((mine, all), (control, total)) = std::thread::scope(|sc| {
            let twin = sc.spawn(|| ice_day(&mut calm, id, true));
            (
                ice_day(&mut p, id, false),
                twin.join().expect("the fearless twin ran"),
            )
        });
        afraid += mine;
        all_afraid += all;
        fearless += control;
        all_fearless += total;
    }
    eprintln!(
        "seed {seed}, ice mornings over 20 days, of those while the seer was in the valley: \
         afraid {afraid} of {all_afraid}, fearless {fearless} of {all_fearless} ({:.1}s)",
        started.elapsed().as_secs_f32()
    );
    (afraid, all_afraid, fearless, all_fearless)
}

/// OST-351 (#120): one who saw a neighbour drown through the ice takes the ice-fishing order
/// less. Pool the twenty-day comparison across seeds 1 to 6: one world is a thin sample (D144
/// measured 3 of 50 worlds over the 0.40 bar at the settled weight), so a change that shifts a
/// single world's path can fail a lone seed without weakening the fear. Require a 60% reduction
/// in the pooled share.
///
/// D159 (amends D147): the sample-size floor is on the six ponds together, fifteen fearless
/// mornings a pond (`FEARLESS_PER_POND * 6`), not on each pond. Seed 1's pond alone moved from
/// 20 to 14 and 10 fearless mornings with changes that do not touch the ice or fear; a weakened
/// fear is caught by the per-world weight checks in `ice_fishing_sample` and the pooled bar.
#[test]
fn seeing_a_neighbour_drown_through_the_ice_makes_ice_fishing_rarer() {
    const FEARLESS_PER_POND: u32 = 15;
    let started = std::time::Instant::now();
    let samples = std::thread::scope(|sc| {
        let runs: Vec<_> = (1u64..=6)
            .map(|seed| sc.spawn(move || ice_fishing_sample(seed)))
            .collect();
        runs.into_iter()
            .map(|run| run.join().expect("the pond ran"))
            .collect::<Vec<_>>()
    });
    let (mut afraid, mut all_afraid, mut fearless, mut all_fearless) = (0, 0, 0, 0);
    for (seed, &(mine, all, control, total)) in (1u64..=6).zip(&samples) {
        assert!(
            all > 0 && total > 0,
            "seed {seed}: both groups went fishing"
        );
        afraid += mine;
        all_afraid += all;
        fearless += control;
        all_fearless += total;
    }
    let share = |mine: u32, all: u32| mine as f32 / all.max(1) as f32;
    eprintln!(
        "seeds 1 to 6 pooled, ice mornings over 20 days: afraid {afraid} of {all_afraid}, \
         fearless {fearless} of {all_fearless} (share ratio {:.3}, {:.1}s)",
        share(afraid, all_afraid) / share(fearless, all_fearless),
        started.elapsed().as_secs_f32()
    );
    let ponds = samples.len() as u32;
    assert!(
        fearless >= FEARLESS_PER_POND * ponds,
        "without the fear they fish the ice often enough to measure: {fearless} fearless \
         mornings over {ponds} ponds, under {}",
        FEARLESS_PER_POND * ponds
    );
    assert!(
        share(afraid, all_afraid) <= 0.4 * share(fearless, all_fearless),
        "their pooled share of the ice mornings fell from {fearless}/{all_fearless} to \
         {afraid}/{all_afraid}, less than 60%"
    );
}

/// How many times `who` set out to fish on the ice though afraid of it.
fn set_out_afraid(w: &World, who: AgentId) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| {
            e.severity == Severity::Minor
                && matches!(&e.kind, EventKind::Chose { agent, what, because }
                    if *agent == who
                        && what == "set out to fish on the ice"
                        && because == "though afraid of it, with nothing else to eat")
        })
        .count()
}

/// OST-351, rule 7 (D56): one who fears the ice and is starving, with nothing in the stores,
/// goes out on it all the same; the fear weighs nothing on the choice, and they say why they
/// went, once a day however often they decide it.
#[test]
fn the_starving_still_fish_the_ice_and_say_they_were_afraid() {
    let mut p = frozen_pond(1);
    let seer = p.others[0];
    through_the_ice(&mut p);
    let w = &mut p.w;
    assert!(w.agents[seer].fears.strength(FearOf::Ice) > 0.0);
    hold_frozen(w, -5.0);
    assert!(hf_sim::fish::is_ice(w, p.spot), "the pond is ice");
    // Nothing in the stores and nothing else to do: the ice is the one food there is.
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
    let order = post_fishing(w, p.spot);
    // Keep this order competitive after its first planning failure.
    w.designations[0].priority = 9;
    let cid = w.agents[seer].community.expect("one of the valley");
    let days = hf_sim::systems::settlement::food_days(w, cid);
    assert!(days < 1.0, "the stores hold {days} days");
    let id = w.agents[seer].id;
    w.trace_why(Some(id));
    let day = w.meta.tick / TICKS_PER_DAY;
    // First the order scores, but the bank has no place to stand. Then open it,
    // interrupt one real plan, and let the next one finish the same day.
    let bank = w.grid.clone();
    for dy in -1..=1 {
        for dx in -1..=1 {
            use hf_sim::world::{Material, Tile};
            w.grid
                .set(p.spot.offset(dx, dy, 0), Tile::solid(Material::STONE_BLOCK));
        }
    }
    for n in 0..3 {
        w.reservations.release_all(id);
        let a = &mut w.agents[seer];
        a.needs.hunger = 0.2;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        let a = &w.agents[seer];
        assert!(hf_sim::fears::starving(a, Some(days)));
        assert_eq!(
            hf_sim::fears::lean(w, a, order, Some(days)),
            1.0,
            "the fear weighs nothing on the starving"
        );
        let mut tries = 0;
        while matches!(w.agents[seer].activity, Activity::Idle) {
            tries += 1;
            assert!(tries < 50, "they never decided");
            hf_sim::systems::decide::step(w);
            w.meta.tick += 1;
        }
        let c = w
            .why
            .as_ref()
            .and_then(|t| t.latest())
            .expect("the decision is traced");
        let chosen = c.options.iter().find(|o| o.chosen).expect("a choice");
        assert_eq!(chosen.what, "work: fishing", "decision {n}: {c:#?}");
        assert_eq!(chosen.fear, 1.0, "not held back: {chosen:?}");
        assert!(!c.because.join("; ").contains("afraid x"));
        if n == 0 {
            // No place to stand on the bank. A failed start is a wait, before
            // anyone has set out on the ice or completed a fishing action.
            assert_eq!(
                w.agents[seer].activity,
                Activity::Staying {
                    why: hf_sim::mind::Stay::Waiting,
                    ticks_left: 40,
                }
            );
            assert_eq!(w.designations[0].failures, 1);
            assert!(w.reservations.held_by(id).is_empty());
            assert!(!w.events.pending.iter().any(|e| matches!(&e.kind,
                EventKind::Chose{agent, because, ..} if *agent==id && because.contains("though afraid"))));
            w.grid = bank.clone();
        } else {
            assert!(
                matches!(&w.agents[seer].activity, Activity::Working {plan} if plan.designation == order)
            );
            assert_eq!(set_out_afraid(w, id), 1);
        }
        assert!(!w
            .events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::Fished{agent,..} if agent==id)));
        if n < 2 {
            w.meta.tick += TICKS_PER_HOUR;
        }
    }
    assert_eq!(w.meta.tick / TICKS_PER_DAY, day, "both on the one day");
    assert_eq!(
        set_out_afraid(w, id),
        1,
        "said once that day, not at each decision"
    );
    for _ in 0..TICKS_PER_HOUR * 6 {
        hold_frozen(w, -5.0);
        w.step();
        if w.last_events
            .iter()
            .any(|e| matches!(e.kind, EventKind::Fished{agent,ice:true,..} if agent==id))
        {
            return;
        }
    }
    panic!("the second plan never reached the fishing action");
}

/// OST-352 (#123): grown people of the opening, settled down with middling dispositions,
/// loitering side by side, for the passing of fears.
fn settled(n: usize) -> (World, Vec<usize>) {
    let mut w = World::opening_world(3);
    let tick = w.meta.tick;
    let people: Vec<usize> = (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            a.alive && a.species == Species::Person && !a.is_child(tick)
        })
        .take(n)
        .collect();
    assert_eq!(people.len(), n, "the opening has {n} grown people");
    let at = w.agents[people[0]].pos;
    for &k in &people {
        let a = &mut w.agents[k];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.activity = Activity::Loitering { ticks_left: 10_000 };
        a.dispositions = Some(Dispositions::default());
        a.relationships.clear();
        a.repute.clear();
    }
    (w, people)
}

#[test]
fn a_trusted_teller_passes_a_fear_and_a_stranger_does_not() {
    let (mut w, p) = settled(4);
    let (teller, friend, stranger, feuding) = (p[0], p[1], p[2], p[3]);
    let tick = w.meta.tick;
    let fell = EventId(9_352);
    let ids: Vec<AgentId> = p.iter().map(|&k| w.agents[k].id).collect();
    let tid = ids[0];
    // The teller fears the ice as one who saw a drowning, and is warm: willing to tell anyone,
    // even across a feud.
    w.agents[teller].fears.form(FearOf::Ice, 0.55, tick, fell);
    w.agents[teller].dispositions.as_mut().unwrap().warmth = 0.8;
    // The friend thinks well of the teller and knows them; so does the one at feud with them.
    for k in [friend, feuding] {
        let r = w.agents[k].relationships.entry(tid).or_default();
        r.opinion = 0.6;
        r.familiarity = 0.6;
    }
    // The stranger has never met the teller, and is as communal as anyone can be.
    w.agents[stranger]
        .dispositions
        .as_mut()
        .unwrap()
        .independence = 0.0;
    w.feuds.push(hf_sim::feuds::Feud {
        heads: [tid, ids[3]],
        sides: [vec![tid], vec![ids[3]]],
        began: tick,
        last: tick,
        amends: [false, false],
    });
    let trust = hf_sim::mind::telling::trust(&w.agents[friend], tid);
    for &b in &ids[1..] {
        w.events.push(
            tick,
            Some(w.agents[teller].pos),
            Severity::Minor,
            EventKind::Talked {
                a: tid,
                b,
                warmth: 0.5,
            },
        );
    }
    w.step();
    let fear = w.agents[friend]
        .fears
        .get(FearOf::Ice)
        .copied()
        .unwrap_or_else(|| panic!("the friend was told and fears nothing (trust {trust})"));
    // Told: the teller's 0.55 x 0.45 x trust (about 0.94), well under the teller's own.
    assert!(
        close(fear.strength, 0.55 * 0.45 * trust.min(1.0)),
        "strength {} at trust {trust}",
        fear.strength
    );
    assert!(fear.strength < w.agents[teller].fears.strength(FearOf::Ice));
    assert_eq!(fear.from, Some(tid), "the fear names its teller");
    assert_eq!(fear.cause, fell, "and points at the harm the teller feared");
    assert_eq!(fear.faced, 0);
    assert_eq!(came_to_fear(&w, ids[1]), 1, "said once, as a minor line");
    assert!(
        w.agents[stranger].fears.is_empty(),
        "a stranger's dread is not taken up: {:?}",
        w.agents[stranger].fears
    );
    assert!(
        w.agents[feuding].fears.is_empty(),
        "nor one told across a feud: {:?}",
        w.agents[feuding].fears
    );
    // A fear that was told is too weak to be told on: the friend passes nothing to another.
    let r = w.agents[stranger].relationships.entry(ids[1]).or_default();
    r.opinion = 0.9;
    r.familiarity = 0.9;
    let now = w.meta.tick;
    w.events.push(
        now,
        None,
        Severity::Minor,
        EventKind::Talked {
            a: ids[1],
            b: ids[2],
            warmth: 0.5,
        },
    );
    w.step();
    assert!(w.agents[stranger].fears.is_empty(), "told on a second time");
}

#[test]
fn a_child_takes_up_a_parents_fear_of_the_ice() {
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
    let (mut w, p) = settled(3);
    let (parent, child, other) = (p[0], p[1], p[2]);
    let tick = w.meta.tick;
    let fell = EventId(9_353);
    let pid = w.agents[parent].id;
    w.agents[parent].fears.form(FearOf::Ice, 0.55, tick, fell);
    // Two eight-year-olds beside the parent: their child, and a neighbour's.
    for k in [child, other] {
        w.agents[k].born = tick as i64 - (8 * TICKS_PER_YEAR) as i64;
        w.agents[k].mother = None;
        w.agents[k].father = None;
    }
    w.agents[child].mother = Some(pid);
    let cid = w.agents[child].id;
    let at = w.agents[parent].pos;
    let mut by_day = Vec::new();
    for day in 1..=10u64 {
        w.meta.tick = (tick / TICKS_PER_DAY + day) * TICKS_PER_DAY + hf_sim::fears::CHILD_AT - 1;
        for &k in &p {
            let a = &mut w.agents[k];
            a.pos = at;
            a.from = at;
            a.path.clear();
            a.activity = Activity::Loitering { ticks_left: 10_000 };
        }
        w.step();
        assert!(w.agents[child].is_child(w.meta.tick));
        by_day.push(w.agents[child].fears.strength(FearOf::Ice));
    }
    // An evening at a time: 0.05 more each, up to 0.6 x the parent's 0.55.
    assert!(close(by_day[0], 0.05), "after one evening {}", by_day[0]);
    assert!(close(by_day[2], 0.15), "after three {}", by_day[2]);
    assert!(close(by_day[9], 0.55 * 0.6), "after ten {}", by_day[9]);
    assert!(by_day.windows(2).all(|d| d[1] >= d[0]));
    let fear = *w.agents[child].fears.get(FearOf::Ice).unwrap();
    assert!(fear.strength < w.agents[parent].fears.strength(FearOf::Ice));
    assert_eq!(fear.from, Some(pid), "taken from the parent");
    assert_eq!(fear.cause, fell);
    assert!(
        w.agents[other].fears.is_empty(),
        "a neighbour's child takes up nothing: {:?}",
        w.agents[other].fears
    );
    // Apart, it grows no more.
    w.agents[parent]
        .fears
        .form(FearOf::Ice, 1.0, w.meta.tick, fell);
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + hf_sim::fears::CHILD_AT - 1;
    w.agents[child].pos = at.offset(hf_sim::fears::CHILD_NEAR + 4, 0, 0);
    w.step();
    assert!(close(
        w.agents[child].fears.strength(FearOf::Ice),
        0.55 * 0.6
    ));
    let _ = cid;
}

/// OST-449 (#161): of two who saw the same drowning, the cautious one is held back from the
/// ice more than the bold one. Someone asleep at the time is not held back at all.
#[test]
fn a_cautious_witness_is_held_back_from_the_ice_more_than_a_bold_one() {
    let base = frozen_pond(1);
    let weight = |caution: f32, slept: bool| {
        let mut p = base.clone();
        let k = p.others[0];
        p.w.agents[k].dispositions = Some(Dispositions {
            caution,
            ..Dispositions::default()
        });
        if slept {
            sleep(&mut p.w, k);
        }
        through_the_ice(&mut p);
        hold_frozen(&mut p.w, -5.0);
        let order = post_fishing(&mut p.w, p.spot);
        // Fed and with food in store, so hunger does not set the fear aside.
        hf_sim::fears::lean(&p.w, &p.w.agents[k], order, Some(10.0))
    };
    let (cautious, middling, bold) = (weight(0.9, false), weight(0.5, false), weight(0.1, false));
    println!("order weights: cautious {cautious:.4}, middling {middling:.4}, bold {bold:.4}");
    assert!(cautious < middling && middling < bold && bold < 1.0);
    assert!(
        middling <= 0.5,
        "a middling witness is held back by half or more"
    );
    assert!(close(weight(0.5, true), 1.0), "a sleeper saw nothing");
}
