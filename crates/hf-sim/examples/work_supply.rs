//! The census behind OST-497: why do the industrious work no more than the idle? Either the
//! planner posts too little (no open order while an industrious person stands about), or the
//! decision weighs work too lightly (orders are there, and they stand about anyway). Read-only:
//! it looks at the world each hour and changes nothing (not a sim change).
//!
//! Run: cargo run --release -p hf-sim --example work_supply -- [days=120] [seeds=5,8] [notrace]
//!
//! Each game-hour, for every living grown person of a community, outside their rest time
//! (`Calendar::rest_time`, the night the work loop skips) and not on a rest day:
//! - their industry (the disposition's base `industry`; a person with none is not counted),
//! - whether they are standing about (`Idle` or `Loitering`, as the alive report's
//!   `standing_share` counts it) or working,
//! - the orders open to them: not done, given up on 12 times or fewer, not reserved by anyone
//!   else, their community's or nobody's, nobody else's own undertaking, and not on their own
//!   cooldown (the first filters of the work loop in `systems/decide.rs`),
//! - and of those, the ones in reach: the order's tile or one beside it on the same level is in
//!   the same walkable region as they are (`Nav::reach`).
//!
//! Industrious is industry >= 0.7, not industrious <= 0.3. For each, the report gives the
//! daytime hours sampled, the share working, the share standing about, and of the standing
//! hours the share during which at least one open order (and one open order in reach) existed,
//! with the mean count of open orders in those hours.
//!
//! Why they stand about anyway (#979). Each standing hour with an open order is put in the
//! first class the work loop in `choose` gives for not taking work, read in its own order:
//! - `withdrawn`: off work since a breakdown (`withdrawn_until`), so work weighs nothing;
//! - `hungry`: the loop's gate `hunger_p >= 0.55`;
//! - `pressing`: the loop's gate `pressing >= 0.75`, the larger of tiredness and the wish for
//!   company times the leisure weight, as `choose` computes it;
//! - `every order skipped`: the gate is open but each open order fails one of the loop's
//!   skips (counted by the first that fails it: deep digging against belief, materials not on
//!   the ground anywhere, a felling against belief, a craft they may not try);
//! - `outscored`: at least one order is weighed, and something else was chosen.
//!
//! For `outscored`, the person's own decisions show what won and by how much. The Why? lens
//! traces one person at a time (`World::trace_why`; its checks are pure, so the run is the same
//! traced or not), so the census traces the industrious in turn, one decision each. A traced
//! decision counts when it is taken outside rest time and rest days, the work loop's gate is
//! open, an order survives its skips, and work is not chosen. For each, it records what won
//! (the option's kind) and, when a work option is among the ten the lens keeps, the best work
//! score against the winner's. Each traced person is followed for a day, so their outscored
//! standing hours are also put down to the last decision before the hour.
//!
//! Choosing work is not working: `start_work` sends someone whose order cannot be planned or
//! leased to loiter 40 ticks, the order put off for them a quarter hour. So every traced
//! decision to work is also sorted by what it came to in the same tick: working, busy (the
//! lease was held), or could not plan, by the order's label, and for a haul by which of the
//! planner's checks failed. A haul whose stack has gone is counted by order, by the stack's
//! kind when it was posted, and by the minute past the hour (stale hauls are swept hourly).
use hf_sim::agents::Species;
use hf_sim::mind::Activity;
use hf_sim::time::{Calendar, TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::ResKey;
use hf_sim::World;

#[derive(Default)]
struct Group {
    hours: u64,
    working: u64,
    standing: u64,
    standing_open: u64,
    standing_reach: u64,
    open_sum: u64,
    people: std::collections::BTreeSet<hf_sim::ids::AgentId>,
    /// Standing hours with an open order, by the first reason work was not taken.
    why: std::collections::BTreeMap<&'static str, u64>,
    /// Of the `every order skipped` hours, the orders skipped by each reason.
    skips: std::collections::BTreeMap<&'static str, u64>,
}

/// The traced decisions of the industrious that passed over open work (#979).
#[derive(Default)]
struct Passed {
    decisions: u64,
    /// What won, by the option's kind as the Why? lens names it.
    won: std::collections::BTreeMap<&'static str, u64>,
    /// Decisions where a work option was among the ten the lens keeps.
    work_listed: u64,
    /// The best work score over the winner's score, in those decisions.
    ratios: Vec<f64>,
}

/// The traced person's outscored standing hours (#979), by their last decision before the hour.
#[derive(Default)]
struct Attributed {
    hours: u64,
    /// Hours before the person's first decision of the day was seen.
    unseen: u64,
    /// By what won that decision.
    after: std::collections::BTreeMap<&'static str, u64>,
    /// Of the hours after a decision to rest a moment, the best work score over Loiter's.
    ratios: Vec<f64>,
    /// How they stood: idle, or loitering with how long left (bucketed).
    how: std::collections::BTreeMap<String, u64>,
}

impl Attributed {
    fn add(&mut self, last: Option<(&'static str, Option<f64>)>, how: String) {
        self.hours += 1;
        let Some((won, ratio)) = last else {
            self.unseen += 1;
            return;
        };
        *self.after.entry(won).or_insert(0) += 1;
        if won == "rest_a_moment" {
            if let Some(r) = ratio {
                self.ratios.push(r);
            }
        }
        // Loitering's time left, to the bucket of the setter it most likely came from.
        let how = match how.split(',').next() {
            Some("loitering") => {
                let left: u64 = how
                    .split_whitespace()
                    .nth(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                match left {
                    0..=120 => "loitering, up to 120 ticks left".to_string(),
                    121..=1200 => "loitering, up to an hour left".to_string(),
                    _ => "loitering, over an hour left".to_string(),
                }
            }
            _ => how,
        };
        *self.how.entry(how).or_insert(0) += 1;
    }
}

/// Why `plan_for` (`work/planner.rs`) found no plan for a haul order, by its checks in order:
/// the stack on the order's tile, free to them and in reach, and a finished stockpile tile in
/// reach of it, dry and free, empty or holding the same plain kind with room
/// (`stockpile_slot`).
fn haul_unplanned(w: &World, i: usize, d: &hf_sim::work::Designation) -> &'static str {
    use hf_sim::items::ItemPlace;
    let a = &w.agents[i];
    let Some(nav) = w.nav.as_ref() else {
        return "no navigation";
    };
    let Some(it) = w
        .items
        .iter()
        .find(|it| matches!(it.place, ItemPlace::Ground(p) if p == d.pos))
    else {
        // Gone: still being carried on this order by someone whose lease ran out, or not.
        let carried = w.agents.iter().any(|o| {
            o.id != a.id
                && matches!(&o.activity, hf_sim::mind::Activity::Working { plan } if plan.designation == d.id)
        });
        return if carried {
            "no stack on the order's tile: someone is still working the order"
        } else {
            "no stack on the order's tile: nobody is working it"
        };
    };
    if !w.reservations.is_free_for(ResKey::Item(it.id), a.id) {
        return "the stack is someone else's to move";
    }
    if !nav.reach(a.pos, d.pos) {
        return "the stack is out of their reach";
    }
    let piles: Vec<_> = w
        .structures
        .iter()
        .filter(|s| s.kind == hf_sim::structures::StructureKind::Stockpile && s.progress >= 1.0)
        .collect();
    if piles.is_empty() {
        return "no finished stockpile";
    }
    let reachable: Vec<_> = piles
        .iter()
        .filter(|s| {
            w.reservations.is_free_for(ResKey::Tile(s.pos), a.id)
                && nav.reach(d.pos, s.pos)
                && !w.grid.get(s.pos).is_water()
        })
        .collect();
    if reachable.is_empty() {
        return "no free stockpile tile in reach of the stack";
    }
    let room = reachable.iter().any(|s| {
        let here: Vec<_> = w
            .items
            .iter()
            .filter(|x| x.place == ItemPlace::Ground(s.pos))
            .collect();
        here.is_empty()
            || (it.story.is_none()
                && here.len() == 1
                && here[0].story.is_none()
                && here[0].kind == it.kind
                && here[0].count < it.kind.max_stack())
    });
    if !room {
        return "every stockpile tile in reach is full or holds another kind";
    }
    "other"
}

/// What the traced industrious's decisions to work came to in the same tick (#979): working,
/// or a short loiter because the order could not be leased (busy) or planned (failed), by the
/// order's label.
#[derive(Default)]
struct WorkOutcomes {
    decisions: u64,
    by: std::collections::BTreeMap<String, u64>,
    /// Hauls tried after their stack had gone: by the order, and by the stack's kind when the
    /// order was posted.
    gone_orders: std::collections::BTreeMap<u32, u64>,
    gone_kinds: std::collections::BTreeMap<String, u64>,
    /// Minutes past the hour of those tries (the stale-haul sweep runs on the hour).
    gone_minutes: Vec<u64>,
}

/// The traced decisions passing over open work, all and those that left them standing.
#[derive(Default)]
struct Traced {
    all: Passed,
    stood: Passed,
}

impl Passed {
    fn add(&mut self, won: &'static str, ratio: Option<f64>) {
        self.decisions += 1;
        *self.won.entry(won).or_insert(0) += 1;
        if let Some(r) = ratio {
            self.work_listed += 1;
            self.ratios.push(r);
        }
    }

    fn line(&self) -> String {
        let pct = |n: u64, d: u64| 100.0 * n as f64 / d.max(1) as f64;
        let won: Vec<String> = self
            .won
            .iter()
            .map(|(k, n)| format!("{k} {n} ({:.1}%)", pct(*n, self.decisions)))
            .collect();
        let mut r = self.ratios.clone();
        r.sort_by(f64::total_cmp);
        let q = |p: f64| {
            r.get(((r.len() as f64 - 1.0) * p).round() as usize)
                .copied()
                .unwrap_or(f64::NAN)
        };
        format!(
            "{} | won by: {} | a work option among the ten kept: {} ({:.1}%), best work / winner score: p25 {:.2} median {:.2} p75 {:.2}",
            self.decisions,
            won.join(", "),
            self.work_listed,
            pct(self.work_listed, self.decisions),
            q(0.25),
            q(0.5),
            q(0.75)
        )
    }
}

/// The first reason the work loop in `choose` would give `w.agents[i]` for not working now, or
/// `None` when an order is weighed (and something else won). `skips` counts, when every order is
/// skipped, the first skip each order fails.
fn why_not(
    w: &World,
    i: usize,
    skips: &mut std::collections::BTreeMap<&'static str, u64>,
) -> Option<&'static str> {
    use hf_sim::mind::beliefs::Topic;
    use hf_sim::work::DesignationKind as K;
    let a = &w.agents[i];
    let now = w.meta.tick;
    if a.withdrawn_until > now {
        return Some("withdrawn");
    }
    let hunger_p = 1.0 - a.needs.hunger;
    if hunger_p >= 0.55 {
        return Some("hungry");
    }
    let days = a
        .community
        .map(|c| hf_sim::systems::settlement::food_days(w, c));
    let s = hf_sim::systems::decide::secured(w, a, days);
    let leisure = if s.thirsty || hunger_p > 0.5 || s.short || s.roofless {
        hf_sim::systems::decide::LEISURE_UNSECURED
    } else {
        1.0 / hf_sim::systems::strain::survival_urge(a, now)
    };
    let pressing = hunger_p
        .max(1.0 - a.needs.rest)
        .max((1.0 - a.needs.social) * leisure);
    if pressing >= 0.75 {
        return Some("pressing");
    }
    let mut found: Vec<&'static str> = Vec::new();
    for d in &w.designations {
        if d.done
            || d.failures > 12
            || !w.reservations.is_free_for(ResKey::Designation(d.id), a.id)
            || (d.community.is_some() && d.community != a.community)
            || (d.owner.is_some() && d.owner != Some(a.id))
            || a.work_cooldowns.get(&d.id.0).is_some_and(|t| *t > now)
        {
            continue;
        }
        let skip = if matches!(d.kind, K::Mine | K::DigStairs)
            && a.beliefs.lean(Topic::DeepDigging) < -0.3
            && hf_sim::underground::in_the_deep(w, d.pos)
        {
            Some("deep digging against belief")
        } else if d.missing_wants().next().is_some_and(|(kind, need, want)| {
            let on_ground: u32 = w
                .items
                .iter()
                .filter(|it| {
                    it.kind == kind
                        && want.is_none_or(|m| it.material == m)
                        && matches!(it.place, hf_sim::items::ItemPlace::Ground(_))
                })
                .map(|it| it.count)
                .sum();
            on_ground < need.min(1)
        }) {
            Some("materials not on the ground")
        } else if matches!(d.kind, K::Chop) && a.beliefs.lean(Topic::CutLivingTree) <= -0.4 {
            Some("felling against belief")
        } else if let K::Craft(r) = d.kind {
            hf_sim::work::recipes::craft_of(r)
                .filter(|t| {
                    !a.techniques.knows(*t) && !hf_sim::systems::crafts::may_try(w, a, *t, d)
                })
                .map(|_| "a craft they may not try")
        } else {
            None
        };
        match skip {
            Some(s) => found.push(s),
            None => return None,
        }
    }
    for s in found {
        *skips.entry(s).or_insert(0) += 1;
    }
    Some("every order skipped")
}

fn open_orders(w: &World, i: usize) -> (u32, u32) {
    let a = &w.agents[i];
    let now = w.meta.tick;
    let (mut open, mut reach) = (0, 0);
    for d in &w.designations {
        if d.done
            || d.failures > 12
            || !w.reservations.is_free_for(ResKey::Designation(d.id), a.id)
            || (d.community.is_some() && d.community != a.community)
            || (d.owner.is_some() && d.owner != Some(a.id))
            || a.work_cooldowns.get(&d.id.0).is_some_and(|t| *t > now)
        {
            continue;
        }
        open += 1;
        let near = w.nav.as_ref().is_some_and(|nav| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    let p = hf_sim::ids::TilePos::new(d.pos.x + dx, d.pos.y + dy, d.pos.z);
                    nav.reach(a.pos, p)
                })
            })
        });
        reach += u32::from(near);
    }
    (open, reach)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(120);
    let seeds: Vec<u64> = args
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![5, 8]);
    // `notrace` as the third argument runs without the Why? lens, to check it changes nothing.
    let trace = args.get(3).map(String::as_str) != Some("notrace");
    for seed in seeds {
        let mut w = World::from_setup(&hf_sim::setup::WorldSetup::new(seed));
        let (mut hi, mut lo) = (Group::default(), Group::default());
        let mut passed = Traced::default();
        // The industrious traced in turn, a day each (#979): who, and their last decision
        // since the trace began: (what won, the best work score over the winner's).
        let mut traced: Option<hf_sim::ids::AgentId> = None;
        let mut last: Option<(&'static str, Option<f64>)> = None;
        let mut seen_cycle: Option<u64> = None;
        let mut hours = Attributed::default();
        let mut outcomes = WorkOutcomes::default();
        for _ in 0..days * TICKS_PER_DAY {
            // Each order's failures before the tick, to tell a failed plan from a busy one.
            let failures_before: Vec<(u32, u32)> = if traced.is_some() {
                w.designations
                    .iter()
                    .map(|d| (d.id.0, d.failures))
                    .collect()
            } else {
                Vec::new()
            };
            w.step();
            let tick = w.meta.tick;
            if trace && tick.is_multiple_of(TICKS_PER_DAY) {
                // Midnight: the next of the industrious grown-ups, by id, for the day.
                let pool: Vec<hf_sim::ids::AgentId> = w
                    .agents
                    .iter()
                    .filter(|a| {
                        a.alive
                            && a.species == Species::Person
                            && a.community.is_some()
                            && !a.is_child(tick)
                            && a.dispositions.is_some_and(|d| d.industry >= 0.7)
                    })
                    .map(|a| a.id)
                    .collect();
                traced = pool
                    .iter()
                    .find(|id| traced.is_none_or(|t| **id > t))
                    .or(pool.first())
                    .copied();
                w.trace_why(None);
                w.trace_why(traced);
                last = None;
                seen_cycle = None;
            }
            let fresh = w
                .why
                .as_ref()
                .and_then(|t| t.latest())
                .filter(|c| Some(c.tick) != seen_cycle)
                .cloned();
            if let Some(c) = fresh {
                seen_cycle = Some(c.tick);
                let chosen = c.options.iter().find(|o| o.chosen);
                let won = chosen.map_or("nothing (rest a moment)", |o| o.cycle);
                let best_work = c
                    .options
                    .iter()
                    .filter(|o| o.cycle == "work" && o.rejected.is_none())
                    .map(|o| o.score)
                    .fold(None, |m: Option<f32>, s| Some(m.map_or(s, |m| m.max(s))));
                let ratio = best_work
                    .zip(chosen)
                    .map(|(bw, o)| f64::from(bw) / f64::from(o.score).max(1e-6));
                last = Some((won, ratio));
                if let (Some(i), "work") = (
                    traced.and_then(|id| w.agents.iter().position(|a| a.id == id)),
                    won,
                ) {
                    let a = &w.agents[i];
                    let what = match a.activity {
                        Activity::Working { .. } => "working".to_string(),
                        _ => {
                            // The order start_work put off: a cooldown set this tick.
                            let put_off = a
                                .work_cooldowns
                                .iter()
                                .find(|(k, until)| {
                                    **k < 0x1000_0000 && **until == c.tick + TICKS_PER_HOUR / 4
                                })
                                .map(|(k, _)| *k);
                            match put_off {
                                Some(k) => {
                                    let before = failures_before
                                        .iter()
                                        .find(|(id, _)| *id == k)
                                        .map(|x| x.1);
                                    let d = w.designations.iter().find(|d| d.id.0 == k);
                                    let label = d
                                        .map_or("an order since removed".to_string(), |d| {
                                            d.label()
                                        });
                                    let failed = match (before, d) {
                                        (Some(b), Some(d)) => d.failures > b,
                                        // An own undertaking that could not be planned is removed.
                                        (Some(_), None) => true,
                                        _ => false,
                                    };
                                    let why = match d {
                                        Some(d) if failed && label == "hauling" => {
                                            let why = haul_unplanned(&w, i, d);
                                            if why.starts_with("no stack") {
                                                *outcomes.gone_orders.entry(d.id.0).or_insert(0) +=
                                                    1;
                                                let kind = d
                                                    .requirements
                                                    .first()
                                                    .map_or("unknown".to_string(), |r| {
                                                        format!("{:?}", r.kind)
                                                    });
                                                *outcomes.gone_kinds.entry(kind).or_insert(0) += 1;
                                                outcomes.gone_minutes.push(
                                                    (c.tick % TICKS_PER_HOUR)
                                                        / (TICKS_PER_HOUR / 60),
                                                );
                                            }
                                            format!(" ({why})")
                                        }
                                        _ => String::new(),
                                    };
                                    format!(
                                        "{}: {label}{why}",
                                        if failed { "could not plan" } else { "busy" }
                                    )
                                }
                                None => format!("other ({})", a.activity.name()),
                            }
                        }
                    };
                    outcomes.decisions += 1;
                    *outcomes.by.entry(what).or_insert(0) += 1;
                }
                if let Some(i) = traced.and_then(|id| w.agents.iter().position(|a| a.id == id)) {
                    let a = &w.agents[i];
                    let open = a.alive
                        && !Calendar::rest_time(c.tick, a.species_def().nocturnal())
                        && !hf_sim::systems::culture::rest_day_for(&w, a)
                        && open_orders(&w, i).0 > 0;
                    if open && won != "work" && why_not(&w, i, &mut Default::default()).is_none() {
                        passed.all.add(won, ratio);
                        // Left standing: the activity the decision committed them to.
                        if matches!(a.activity, Activity::Idle | Activity::Loitering { .. }) {
                            passed.stood.add(won, ratio);
                        }
                    }
                }
            }
            if !tick.is_multiple_of(TICKS_PER_HOUR) {
                continue;
            }
            for i in 0..w.agents.len() {
                let a = &w.agents[i];
                if !a.alive || a.species != Species::Person || a.community.is_none() {
                    continue;
                }
                if a.is_child(tick)
                    || Calendar::rest_time(tick, a.species_def().nocturnal())
                    || hf_sim::systems::culture::rest_day_for(&w, a)
                {
                    continue;
                }
                let Some(industry) = a.dispositions.map(|d| d.industry) else {
                    continue;
                };
                let g = if industry >= 0.7 {
                    &mut hi
                } else if industry <= 0.3 {
                    &mut lo
                } else {
                    continue;
                };
                g.hours += 1;
                g.people.insert(a.id);
                match a.activity {
                    Activity::Working { .. } => g.working += 1,
                    Activity::Idle | Activity::Loitering { .. } => {
                        g.standing += 1;
                        let (open, reach) = open_orders(&w, i);
                        g.open_sum += u64::from(open);
                        g.standing_open += u64::from(open > 0);
                        g.standing_reach += u64::from(reach > 0);
                        if open > 0 {
                            let why = why_not(&w, i, &mut g.skips).unwrap_or("outscored");
                            *g.why.entry(why).or_insert(0) += 1;
                            if why == "outscored" && traced == Some(a.id) {
                                let how = match a.activity {
                                    Activity::Idle => "idle".to_string(),
                                    Activity::Loitering { ticks_left } => {
                                        format!("loitering, {ticks_left} ticks left")
                                    }
                                    _ => unreachable!(),
                                };
                                hours.add(last, how);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        let pct = |n: u64, d: u64| 100.0 * n as f64 / d.max(1) as f64;
        for (name, g) in [("industrious", &hi), ("not industrious", &lo)] {
            println!(
                "seed {seed} days {days} {name}: people {} daytime hours {} working {:.1}% standing {:.1}% | of standing hours: an open order {:.1}%, one in reach {:.1}%, mean open orders {:.2}",
                g.people.len(),
                g.hours,
                pct(g.working, g.hours),
                pct(g.standing, g.hours),
                pct(g.standing_open, g.standing),
                pct(g.standing_reach, g.standing),
                g.open_sum as f64 / g.standing.max(1) as f64
            );
            let reasons: Vec<String> = g
                .why
                .iter()
                .map(|(k, n)| format!("{k} {n} ({:.1}%)", pct(*n, g.standing_open)))
                .collect();
            println!(
                "seed {seed} {name}: standing hours with an open order {}, by first reason: {}",
                g.standing_open,
                reasons.join(", ")
            );
            if !g.skips.is_empty() {
                let skips: Vec<String> = g.skips.iter().map(|(k, n)| format!("{k} {n}")).collect();
                println!(
                    "seed {seed} {name}: orders skipped, by first skip: {}",
                    skips.join(", ")
                );
            }
        }
        if trace {
            println!(
                "seed {seed} traced industrious decisions passing over open work: {}",
                passed.all.line()
            );
            println!(
                "seed {seed} of them, decisions that left them standing about: {}",
                passed.stood.line()
            );
            let mut by: Vec<(&String, &u64)> = outcomes.by.iter().collect();
            by.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            let by: Vec<String> = by
                .iter()
                .map(|(k, n)| format!("{k} {n} ({:.1}%)", pct(**n, outcomes.decisions)))
                .collect();
            println!(
                "seed {seed} traced industrious decisions to work: {} | came to: {}",
                outcomes.decisions,
                by.join(", ")
            );
            let mut per: Vec<u64> = outcomes.gone_orders.values().copied().collect();
            per.sort_unstable();
            let mut kinds: Vec<(&String, &u64)> = outcomes.gone_kinds.iter().collect();
            kinds.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
            let mut mins = outcomes.gone_minutes.clone();
            mins.sort_unstable();
            println!(
                "seed {seed} hauls tried after their stack had gone: {} tries on {} orders (tries per order: median {} max {}) | stack kind when posted: {} | minutes past the hour: median {}",
                mins.len(),
                per.len(),
                per.get(per.len() / 2).copied().unwrap_or(0),
                per.last().copied().unwrap_or(0),
                kinds.join(", "),
                mins.get(mins.len() / 2).copied().unwrap_or(0)
            );
            let seen = hours.hours - hours.unseen;
            let after: Vec<String> = hours
                .after
                .iter()
                .map(|(k, n)| format!("{k} {n} ({:.1}%)", pct(*n, seen)))
                .collect();
            let how: Vec<String> = hours
                .how
                .iter()
                .map(|(k, n)| format!("{k} {n} ({:.1}%)", pct(*n, seen)))
                .collect();
            let mut r = hours.ratios.clone();
            r.sort_by(f64::total_cmp);
            let q = |p: f64| {
                r.get(((r.len() as f64 - 1.0) * p).round() as usize)
                    .copied()
                    .unwrap_or(f64::NAN)
            };
            println!(
                "seed {seed} traced outscored standing hours: {} ({} before the day's first decision) | by their last decision: {} | standing as: {} | after resting a moment, best work / Loiter: p25 {:.2} median {:.2} p75 {:.2} (n {})",
                hours.hours,
                hours.unseen,
                after.join(", "),
                how.join(", "),
                q(0.25),
                q(0.5),
                q(0.75),
                r.len()
            );
        }
        println!("seed {seed} digest {}", hf_sim::digest::digest(&w));
    }
}
