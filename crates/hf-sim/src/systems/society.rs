//! Community life: roles assigned daily by skill, newcomers judged by the welcome norm,
//! cohesion from members' opinions and needs, splits when cohesion collapses, and trade
//! between communities with complementary surpluses. Runs on an hourly stripe.

use crate::fmath::Det;
use rand::Rng;

use crate::agents::Species;
use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, CommunityId, TilePos};
use crate::items::{ItemKind, ItemPlace};
use crate::mind::{Activity, Skill};
use crate::rng::{purpose, stream};
use crate::society::WelcomeNorm;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick.is_multiple_of(200) {
        leavers(w);
    }
    if !tick.is_multiple_of(TICKS_PER_HOUR) {
        return;
    }
    newcomers(w);
    judge_newcomers(w);
    if (tick / TICKS_PER_HOUR) % 24 == 9 {
        // #454: a role is the work someone has been doing (duties.rs), not one of each handed
        // to the best hand by skill.
        crate::duties::daily(w);
        cohesion_and_splits(w);
    }
    if matches!((tick / TICKS_PER_HOUR) % 24, 9 | 15) {
        trade(w);
    }
}

fn alive_members(w: &World, cid: CommunityId) -> Vec<AgentId> {
    w.communities
        .iter()
        .find(|c| c.id == cid)
        .map(|c| {
            c.members
                .iter()
                .copied()
                .filter(|m| w.agents.iter().any(|a| a.id == *m && a.alive))
                .collect()
        })
        .unwrap_or_default()
}

/// Wanderers arrive at the map edge every few days (seeded), heading for the nearest community.
fn newcomers(w: &mut World) {
    if !w.meta.autoplan || w.communities.iter().all(|c| c.dissolved) {
        return;
    }
    let tick = w.meta.tick;
    // The day key keeps the absolute tick (one roll per world-day); the grace period after the
    // arrival counts from the arrival.
    let day = tick / TICKS_PER_DAY;
    let days_here = w.since_party() / TICKS_PER_DAY;
    // One roll per day at 07:00: about one arrival every three days early on, rarer later.
    if (tick % TICKS_PER_DAY) / TICKS_PER_HOUR != 7 || days_here < 3 {
        return;
    }
    let pop = w
        .agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Person)
        .count();
    let mut r = stream(w.meta.seed, &[purpose::AGENT_BIRTH, 0xA11, day]);
    let base = if pop < 12 {
        0.34
    } else if pop < 24 {
        0.2
    } else {
        0.08
    };
    // Word travels: a valley with a thin larder draws fewer strangers. The Engine then sets how
    // often the door is knocked on; it does not decide who knocks.
    let food: u32 = w
        .items
        .iter()
        .filter(|it| it.kind.is_food())
        .map(|it| it.count)
        .sum();
    let per_head = food as f32 / pop.max(1) as f32;
    let chance =
        (base * (per_head / 12.0).clamp(0.15, 1.0) * w.engine_rates().arrivals).clamp(0.0, 0.95);
    if r.gen::<f32>() > chance {
        return;
    }
    let g = &w.grid;
    let side = r.gen_range(0..4);
    let (x, y) = match side {
        0 => (r.gen_range(2..g.width - 2), 2),
        1 => (g.width - 3, r.gen_range(2..g.height - 2)),
        2 => (r.gen_range(2..g.width - 2), g.height - 3),
        _ => (2, r.gen_range(2..g.height - 2)),
    };
    let p = g.surface(x, y);
    if !g.walkable(p) {
        return;
    }
    // From an edge tile the camp can be reached from (#254: four arrivals on a rim a house
    // had shut off stood for days, starved, ate their dead and froze).
    let Some(nearest_home) = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| c.home)
        .min_by_key(|h| h.dist(p))
    else {
        return;
    };
    let Some(p) = arrival_tile(w, p, side, nearest_home) else {
        return;
    };
    let home = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| c.home)
        .min_by_key(|h| h.dist(p))
        .unwrap_or(nearest_home);
    let n = if crate::check::check(
        w,
        "society.newcomers",
        None,
        &mut r,
        crate::check::Mode::Float32(0.25),
    )
    .passed
    {
        2
    } else {
        1
    };
    let Some(ids) = w.arrive_party_from_edge(n, p, home) else {
        return;
    };
    // From a settlement on that side of the valley, of its people and species (P3); from
    // nowhere the world knows, human.
    let edge = [
        crate::expedition::Edge::North,
        crate::expedition::Edge::East,
        crate::expedition::Edge::South,
        crate::expedition::Edge::West,
    ][side];
    let from: Vec<u32> = w
        .overworld
        .sites
        .iter()
        .filter(|s| s.edge == edge && s.realm_site.is_some() && s.people > 0)
        .map(|s| s.id)
        .collect();
    if !from.is_empty() {
        let site = from[r.gen_range(0..from.len())];
        // A rare people's households (P5) send their own now and then.
        let minor = crate::check::check(
            w,
            "society.newcomers.2",
            None,
            &mut r,
            crate::check::Mode::Float32(0.25),
        )
        .passed;
        let pick = if minor {
            crate::species::minority_of_site(w, site).or_else(|| crate::species::of_site(w, site))
        } else {
            crate::species::of_site(w, site)
        };
        if let Some((sp, people)) = pick {
            // Raised in the settlement's culture, or a minority's own first culture (P7).
            let culture = if minor && crate::species::minority_of_site(w, site).is_some() {
                Some(people as u32)
            } else {
                crate::species::culture_of_site(w, site)
            };
            for id in &ids {
                crate::species::give(w, *id, sp, Some(people));
                if let Some(c) = culture {
                    crate::species::raise_in(w, *id, c);
                }
            }
        }
    }
    // From somewhere: what their families remember of the old valley comes with them.
    crate::lore::newcomers(w, &ids);
    // They tell what they passed on the way in, if anything: word of the lost comes only from
    // someone who was near them.
    crate::opening::passed_on_the_way(w, &ids, p, home);
    // Head for the nearest community home.
    for id in ids {
        if let Some(i) = w.agents.iter().position(|a| a.id == id) {
            w.agents[i].needs.hunger = 0.5;
            if w.path_agent_to(i, home) {
                w.agents[i].activity = Activity::Wandering { to: home };
            } else {
                // No way in after all: back the way they came (#254).
                w.agents[i].leaving = true;
            }
        }
    }
}

/// People who were turned away head for the nearest map edge and leave the valley.
/// An edge tile from which `home` can be reached (#254): `p` itself if it can, else the
/// nearest reachable tile on that side, else on another side; None when no side has one.
pub fn arrival_tile(w: &World, p: TilePos, side: usize, home: TilePos) -> Option<TilePos> {
    let reach = |q: TilePos| w.nav.as_ref().is_some_and(|n| n.reach(q, home));
    if reach(p) {
        return Some(p);
    }
    use crate::expedition::Edge;
    let edges = [Edge::North, Edge::East, Edge::South, Edge::West];
    std::iter::once(side)
        .chain((0..4).filter(move |k| *k != side))
        .find_map(|k| crate::systems::expedition::edge_tile(w, edges[k], home))
}

/// What the pull to turn back is measured against (W1335): with this much, a try that fails
/// turns them back about as often as it does not. Sized so a leaver with a neutral mind and
/// nothing pressing gives up in about half a day of shut doors, one driven out by a deep hurt in
/// about a day or more.
const TURN_BACK_SCALE: f32 = 700.0;

/// How likely a leaver who has just failed to find a way out is to turn back and stay (W1335).
/// Weighed afresh at each failed try, by: the tries already made and found shut; what they
/// need (hunger, thirst, cold, tiredness all pull towards a fire and a bed); how they stand with
/// the people they left (warmth pulls back); and how deep the hurt is that drove them out
/// (resentment holds them to it). No fixed number of tries, no timer.
pub fn turn_back_chance(w: &World, i: usize) -> f32 {
    let a = &w.agents[i];
    let tries = f32::from(a.stuck_leaving);
    let n = &a.needs;
    let need = [n.hunger, n.thirst, n.warmth, n.rest]
        .iter()
        .map(|v| (1.0 - v).clamp(0.0, 1.0))
        .fold(0.0_f32, f32::max);
    let opinions: Vec<f32> = a
        .relationships
        .iter()
        .filter(|(id, _)| w.agents.iter().any(|o| o.alive && o.id == **id))
        .map(|(_, r)| r.opinion)
        .collect();
    let mean = if opinions.is_empty() {
        0.0
    } else {
        opinions.iter().sum::<f32>() / opinions.len() as f32
    };
    let warm = mean.max(0.0);
    let hurt = (-mean).max(0.0);
    // scaffold: how much need, warmth and hurt count for, against `TURN_BACK_SCALE`.
    let pull = tries * (0.2 + 1.5 * need + 0.6 * warm);
    let held = 1.0 + 1.5 * hurt;
    let w = pull / held;
    w / (w + TURN_BACK_SCALE)
}

/// The edge tile someone can walk to from `p`: the nearest reachable one over the four
/// sides (OST-1315), else the straight-line surface tile of the nearest side.
pub fn leaver_target(w: &World, p: TilePos) -> TilePos {
    leaver_target_try(w, p, 0)
}

/// `leaver_target` on the `k`-th try: a way found shut is not tried again and again. With no
/// side reachable, each failed try turns to the next nearest side.
fn leaver_target_try(w: &World, p: TilePos, k: usize) -> TilePos {
    use crate::expedition::Edge;
    let reachable = [Edge::North, Edge::East, Edge::South, Edge::West]
        .into_iter()
        .filter_map(|e| crate::systems::expedition::edge_tile(w, e, p))
        .min_by_key(|t| t.dist(p));
    if let Some(t) = reachable {
        return t;
    }
    let (wd, ht) = (w.grid.width, w.grid.height);
    let mut sides: Vec<TilePos> = [
        TilePos::new(p.x, 1, p.z),
        TilePos::new(1, p.y, p.z),
        TilePos::new(p.x, ht - 2, p.z),
        TilePos::new(wd - 2, p.y, p.z),
    ]
    .into_iter()
    .map(|t| w.grid.surface(t.x, t.y))
    .collect();
    sides.sort_by_key(|t| t.dist(p));
    sides[k % sides.len()]
}

/// Route retries must not cut off a need action that the leaver has already chosen.
/// Include the approach so the stripe at the end of the walk can start the action.
/// Nor do they get somebody up who lies hurt where they fell (#198).
fn leaver_tending_need(activity: &Activity) -> bool {
    match activity {
        Activity::Eating { .. }
        | Activity::Foraging { .. }
        | Activity::Drinking { .. }
        | Activity::Sleeping { .. }
        | Activity::Down { .. } => true,
        Activity::Going { then, .. } => leaver_tending_need(then),
        _ => false,
    }
}

/// The same departure band used while walking out and waiting for the exit poll.
pub(super) fn at_departure_edge(p: TilePos, width: i32, height: i32) -> bool {
    p.x.min(p.y).min(width - 1 - p.x).min(height - 1 - p.y) <= 2
}

fn leavers(w: &mut World) {
    let tick = w.meta.tick;
    let (wd, ht) = (w.grid.width, w.grid.height);
    let at_edge = |p| at_departure_edge(p, wd, ht);
    w.ensure_nav();

    enum ChildDeparture {
        Together,
        Wait,
        Stay,
    }
    // Decide who can leave together before any parent is marked off the map. A parent still
    // headed for the edge is not an escort yet. Tile distance rejects different levels.
    let mut child_departures = w
        .agents
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            a.alive && a.leaving && a.community.is_none() && !a.of_age(tick) && at_edge(a.pos)
        })
        .map(|(i, a)| {
            let mut parents = w
                .agents
                .iter()
                .filter(|q| {
                    q.alive
                        && q.leaving
                        && q.community.is_none()
                        && q.of_age(tick)
                        && q.children.contains(&a.id)
                })
                .peekable();
            let departure = if parents.peek().is_none() {
                ChildDeparture::Stay
            } else if parents.any(|q| at_edge(q.pos) && q.pos.dist(a.pos) <= 1) {
                ChildDeparture::Together
            } else {
                ChildDeparture::Wait
            };
            (i, departure)
        })
        .collect::<Vec<_>>()
        .into_iter()
        .peekable();

    for i in 0..w.agents.len() {
        let child_departure = child_departures.next_if(|(child, _)| *child == i);
        let a = &w.agents[i];
        let id = a.id;
        if !a.alive || !a.leaving || a.community.is_some() || crate::taken::waits_at_stone(w, id) {
            continue;
        }
        let p = a.pos;
        if at_edge(p) {
            match child_departure {
                Some((_, ChildDeparture::Wait)) => continue,
                Some((_, ChildDeparture::Stay)) => {
                    w.agents[i].leaving = false;
                    w.agents[i].stuck_leaving = 0;
                    w.agents[i].bound_for = None;
                    w.events.push(
                        tick,
                        Some(p),
                        Severity::Minor,
                        EventKind::Chose {
                            agent: id,
                            what: "stay in the region".into(),
                            because: "no parent is leaving with them".into(),
                        },
                    );
                    continue;
                }
                Some((_, ChildDeparture::Together)) | None => {}
            }
            leave_valley(w, i);
            w.events.push(
                tick,
                Some(p),
                Severity::Notable,
                EventKind::Left { agent: id },
            );
            continue;
        }
        if a.path.is_empty() && !a.is_moving() && !leaver_tending_need(&a.activity) {
            let target = leaver_target_try(w, p, usize::from(w.agents[i].stuck_leaving));
            super::work::interrupt_cargo(w, i);
            w.agents[i].activity = Activity::Wandering { to: target };
            w.agents[i].idle_ticks = 0;
            if w.path_agent_to(i, target) {
                w.agents[i].stuck_leaving = 0;
            } else {
                w.agents[i].stuck_leaving = w.agents[i].stuck_leaving.saturating_add(1);
                // No way out: they weigh turning back, and stay if they do, on record
                // (OST-1316, W1335).
                let chance = turn_back_chance(w, i);
                let mut r = stream(
                    w.meta.seed,
                    &[
                        purpose::AGENT_DECISION,
                        0x1EA7,
                        u64::from(w.agents[i].id.0),
                        tick,
                    ],
                );
                if r.gen::<f32>() < chance {
                    let id = w.agents[i].id;
                    w.agents[i].leaving = false;
                    w.agents[i].stuck_leaving = 0;
                    w.agents[i].bound_for = None;
                    w.agents[i].activity = Activity::Idle;
                    w.events.push(
                        tick,
                        Some(p),
                        Severity::Minor,
                        EventKind::Chose {
                            agent: id,
                            what: "stay in the region".into(),
                            because: "found no way out".into(),
                        },
                    );
                }
            }
        }
    }
}

/// How likely an exile is to come back in a year at the strongest pull (W601, #1989).
// scaffold: the scale of the yearly chance at full pull; the pull itself is weighed below.
pub const EXILE_RETURN_PER_YEAR: f64 = 0.05;
/// An opinion above this is a warm tie.
pub const LOVE_ENOUGH: f32 = 0.3;
/// What each person holds of a returned exile at first meeting them again: most hold them in
/// doubt, those who loved them only a little warmer. Grudges already held stay as they are. Trust
/// is earned back by meeting them (`social`), and for some it never comes.
// scaffold: the size of the first-meeting change, to be weighed by the tie and the deed.
pub const RETURNED_DOUBT: f32 = -0.15;
pub const RETURNED_LOVED: f32 = 0.1;
/// How far a returned exile is seen from, in tiles, for a first meeting.
const MEETING: i32 = 8;

/// How strongly an exile is drawn home, from what they know: whom they miss (their own warm ties
/// to people still in a community), how near the place that took them in is, and how angry they
/// expect people to be, which fades with the years and fades slower with more grudges to
/// outlast. Nothing here reads what people at home really feel of them.
pub fn pull_home(w: &World, who: AgentId, days_away: f64, host_days: u32) -> f64 {
    let Some(ex) = w.agents.iter().find(|a| a.id == who) else {
        return 0.0;
    };
    let members = || {
        w.agents
            .iter()
            .filter(|m| m.alive && m.species == Species::Person && m.community.is_some())
    };
    let miss = members()
        .map(|m| ex.opinion_of(m.id) as f64)
        .fold(0.0_f64, f64::max);
    if miss <= LOVE_ENOUGH as f64 {
        return 0.0;
    }
    let grudges = members().filter(|m| ex.opinion_of(m.id) < -0.2).count() as f64;
    let years = days_away / crate::time::DAYS_PER_YEAR as f64;
    let anger = (grudges / (grudges + 3.0)) * (-years / (1.0 + grudges)).d_exp();
    let near = 1.0 / (1.0 + host_days as f64);
    (miss * (1.0 - anger) * (0.5 + 0.5 * near)).clamp(0.0, 1.0)
}

/// OST-574: once a day, each exile gone from the territory weighs coming home: the pull from
/// whom they miss, the place they went to, and the anger they expect. They come back at the edge
/// nearest the place that took them in, no longer an exile, and nobody's mind about them changes
/// until they meet (`returned_meet`). There is no minimum time away: anger fades with time, so an
/// early return is possible and mostly goes badly.
pub fn exiles_return(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY != 5_000 {
        return;
    }
    let day = tick / TICKS_PER_DAY;
    w.ensure_nav();
    let per_day = EXILE_RETURN_PER_YEAR / crate::time::DAYS_PER_YEAR as f64;
    let Some(home) = w.communities.iter().find(|c| !c.dissolved).map(|c| c.home) else {
        return;
    };
    let gone: Vec<AgentId> = w
        .agents
        .iter()
        .filter(|a| !a.alive && a.exiled && a.death.is_none() && a.species == Species::Person)
        .map(|a| a.id)
        .collect();
    for who in gone {
        let Some(i) = w.agents.iter().position(|a| a.id == who) else {
            continue;
        };
        // The place that took them in; an old save without it falls back to the nearest.
        let host = w.agents[i]
            .exile_note
            .went_to
            .and_then(|id| {
                w.overworld
                    .sites
                    .iter()
                    .find(|s| s.id == id && s.people > 0)
            })
            .or_else(|| {
                w.overworld
                    .sites
                    .iter()
                    .filter(|s| s.people > 0)
                    .min_by_key(|s| (s.days, s.id))
            })
            .map(|s| (s.id, s.edge, s.days));
        let Some((host, edge, host_days)) = host else {
            continue;
        };
        let since = w.agents[i].exile_note.since;
        let days_away = tick.saturating_sub(since) as f64 / TICKS_PER_DAY as f64;
        let pull = pull_home(w, who, days_away, host_days);
        if pull <= 0.0 {
            continue;
        }
        let mut r = stream(w.meta.seed, &[purpose::THREATS, 0xE817E, who.0 as u64, day]);
        if !r.gen_bool((per_day * pull).clamp(0.0, 1.0)) {
            continue;
        }
        let Some(at) = crate::systems::expedition::edge_tile(w, edge, home) else {
            continue;
        };
        // Everyone who knew them: their mind changes at the first meeting.
        let knew: Vec<AgentId> = w
            .agents
            .iter()
            .filter(|m| {
                m.alive
                    && m.id != who
                    && m.species == Species::Person
                    && m.relationships.contains_key(&who)
            })
            .map(|m| m.id)
            .collect();
        let a = &mut w.agents[i];
        a.alive = true;
        a.exiled = false;
        a.leaving = false;
        a.bound_for = None;
        a.community = None;
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.activity = Activity::Idle;
        a.activity_ticks = 0;
        a.needs.hunger = a.needs.hunger.min(0.4);
        a.exile_note.unmet = knew;
        // The place that took them in no longer holds them (justice.rs counted them there).
        if let Some(st) = w.overworld.sites.iter_mut().find(|s| s.id == host) {
            st.people = st.people.saturating_sub(1);
        }
        w.events.push(
            tick,
            Some(at),
            Severity::Major,
            EventKind::ExileReturned { agent: who },
        );
        if w.grid.walkable(home) && w.path_agent_to(i, home) {
            w.agents[i].activity = Activity::Going {
                to: home,
                then: Box::new(Activity::Idle),
            };
        }
    }
}

/// Hourly: the people who knew a returned exile change their mind about them the first time they
/// see them (W601): most hold them in doubt, those who held them dear a little warmer, and a
/// grudge already held stays. Nothing changes before they meet.
pub fn returned_meet(w: &mut World) {
    if w.meta.tick % crate::time::TICKS_PER_HOUR != 600 {
        return;
    }
    let back: Vec<usize> = (0..w.agents.len())
        .filter(|&i| w.agents[i].alive && !w.agents[i].exile_note.unmet.is_empty())
        .collect();
    for i in back {
        let (who, at) = (w.agents[i].id, w.agents[i].pos);
        let waiting = w.agents[i].exile_note.unmet.clone();
        let mut met = Vec::new();
        for id in waiting {
            let Some(m) = w.agents.iter_mut().find(|m| m.id == id) else {
                met.push(id);
                continue;
            };
            if !m.alive {
                met.push(id);
                continue;
            }
            if m.pos.z != at.z || (m.pos.x - at.x).abs().max((m.pos.y - at.y).abs()) > MEETING {
                continue;
            }
            let op = m.opinion_of(who);
            let cap = if op > LOVE_ENOUGH {
                RETURNED_LOVED
            } else {
                RETURNED_DOUBT
            };
            if op > cap {
                m.relationships.entry(who).or_default().opinion = cap;
            }
            met.push(id);
        }
        w.agents[i].exile_note.unmet.retain(|x| !met.contains(x));
    }
}

/// Someone walks off the map for good. They are kept, not alive, so the feed can still name
/// them; what they carry, the tool in their hand and the clothes they wear go with them and
/// out of the ledger (`consume_item`), so nothing is left in the hands of someone who is no
/// longer here.
pub fn leave_valley(w: &mut World, i: usize) {
    let id = w.agents[i].id;
    // Settle only this person's admitted local trade cargo at their actual location.
    // Other goods remain subject to the ordinary carried-off rule below.
    stop_local_trade_before_departure(w, id);
    super::work::interrupt_cargo(w, i);
    w.reservations.release_all(id);
    let carried: Vec<(crate::ids::ItemId, u32)> = w
        .items
        .iter()
        .filter(|it| it.place == ItemPlace::Carried(id) || it.place == ItemPlace::Held(id))
        .map(|it| (it.id, it.count))
        .collect();
    for (item, n) in carried {
        w.consume_item(item, n, "carried off");
    }
    let how = if w.agents[i].exiled {
        crate::agents::Parted::Exiled
    } else {
        crate::agents::Parted::Left
    };
    w.unpair(id, how);
    let a = &mut w.agents[i];
    a.tool = None;
    a.tool_quality = 0.0;
    a.tool_wear = 0.0;
    a.alive = false;
    a.activity = Activity::Idle;
    a.path.clear();
    // #1322: the realm holds who arrived, not who set out; a valley departure's destination is
    // founded (or grown) only now, the first of them to actually step off the map.
    let bound_for = a.bound_for.take();
    if let Some(pending) = bound_for {
        crate::realm::live::settle_arrived(w, pending);
    }
}

/// Unaffiliated people near a community are judged by its welcome norm.
fn judge_newcomers(w: &mut World) {
    let tick = w.meta.tick;
    let candidates: Vec<(AgentId, TilePos)> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Person && a.community.is_none())
        // A band camped near the settlement is not asking to join (threat.rs), and nor is
        // anyone on their way out of the valley.
        .filter(|a| a.band.is_none() && !a.leaving)
        // Nor is one kept after a fight (C76, siege.rs): ransomed or taken in in time.
        .filter(|a| a.held.is_none())
        // The lost are not strangers: they rejoin when they meet the others (opening::reunite).
        .filter(|a| {
            !w.survivor_pool.iter().any(|s| {
                matches!(s.state, crate::opening::SurvivorState::Lost { agent, .. } if agent == a.id)
            })
        })
        .map(|a| (a.id, a.pos))
        .collect();
    // One read for the whole stripe: tension() walks every agent and every designation.
    let welcome_bar = w.engine_rates().welcome;
    for (who, pos) in candidates {
        let Some(cid) = w
            .communities
            .iter()
            .filter(|c| !c.dissolved && c.home.dist(pos) <= 14)
            .map(|c| c.id)
            .next()
        else {
            continue;
        };
        // Judged by this community recently? (three-day cooldown, kept on the agent)
        let key = 0x4000_0000 | cid.0;
        let already = w
            .agents
            .iter()
            .find(|a| a.id == who)
            .and_then(|a| a.work_cooldowns.get(&key).copied())
            .map(|t| t > tick)
            .unwrap_or(false);
        if already {
            continue;
        }
        if let Some(a) = w.agents.iter_mut().find(|a| a.id == who) {
            a.work_cooldowns.insert(key, tick + TICKS_PER_DAY * 3);
        }
        let members = alive_members(w, cid);
        let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
        let food: u32 = w
            .items
            .iter()
            .filter(|it| {
                it.kind.is_food() && matches!(it.place, ItemPlace::Ground(p) if p.dist(home) <= 40)
            })
            .map(|it| it.count)
            .sum();
        let norm = w.communities.iter().find(|c| c.id == cid).unwrap().welcome;
        // The Engine sets how fussy the welcome is, which is the other half of pacing: how many
        // people arrive and how many are let in are different questions with different answers.
        // What the members believe about strangers makes the welcome warmer or cooler.
        let joiner = w.agents.iter().find(|a| a.id == who).map(|a| {
            (
                a.people,
                a.beliefs.lean(crate::mind::beliefs::Topic::OtherRaces),
            )
        });
        let Some((kind, own)) = joiner else { continue };
        let wary = members
            .iter()
            .filter_map(|m| w.agents.iter().find(|a| a.id == *m))
            // A guest is to be fed (Hospitality, P7) warms it as much as fear of strangers
            // cools it; a guest of another kind is judged too by what each holds of other
            // kinds (P9).
            .map(|a| {
                a.beliefs.lean(crate::mind::beliefs::Topic::Strangers)
                    - a.beliefs.lean(crate::mind::beliefs::Topic::Hospitality)
                    - if a.people != kind {
                        a.beliefs.lean(crate::mind::beliefs::Topic::OtherRaces)
                    } else {
                        0.0
                    }
            })
            .sum::<f32>()
            / members.len().max(1) as f32;
        // Each member who already knows the newcomer weighs their own opinion of them: a
        // returned exile held in doubt is not taken as readily, one held dear more so. Strangers
        // have no opinions held of them, so an ordinary newcomer is judged as before (W601; the
        // one rule for how a community takes someone in, shared with W580).
        let held: Vec<f32> = members
            .iter()
            .filter_map(|m| w.agents.iter().find(|a| a.id == *m))
            .filter(|a| a.relationships.contains_key(&who))
            .map(|a| a.opinion_of(who))
            .collect();
        let wary = if held.is_empty() {
            wary
        } else {
            wary - held.iter().sum::<f32>() / held.len() as f32
        };
        // The stranger's own mind matters as much (P9): one who holds other kinds best kept
        // apart will not live where most are of another kind.
        let other: Vec<&crate::agents::Agent> = members
            .iter()
            .filter_map(|m| w.agents.iter().find(|a| a.id == *m))
            .filter(|a| a.people != kind)
            .collect();
        if own < -0.4 && other.len() * 2 > members.len() {
            let plural = other[0].species_def().plural.clone();
            w.events.push(
                tick,
                Some(pos),
                Severity::Notable,
                EventKind::WouldNotStay {
                    agent: who,
                    community: cid,
                    because: format!(
                        "they hold that other kinds are best kept apart, and most here are {plural}"
                    ),
                },
            );
            if let Some(a) = w.agents.iter_mut().find(|a| a.id == who) {
                a.leaving = true;
            }
            continue;
        }
        let bar = welcome_bar * (1.0 + crate::mind::beliefs::CAP * wary);
        let verdict = match norm {
            WelcomeNorm::Open => Ok(()),
            WelcomeNorm::Closed => Err("strangers are not taken in"),
            WelcomeNorm::WhenFed => {
                // Fed means the members themselves are not going hungry, or there is a
                // store to share from.
                let mean_hunger = members
                    .iter()
                    .filter_map(|m| w.agents.iter().find(|a| a.id == *m))
                    .map(|a| a.needs.hunger)
                    .sum::<f32>()
                    / members.len().max(1) as f32;
                // A choosier welcome tightens BOTH gates: better fed before they will share, and
                // more put by. Dividing here would have made hard times more generous, which is
                // the opposite of what the Engine is for.
                let bar = bar.clamp(0.5, 2.0);
                let need = ((members.len() as u32 + 1) as f32 * 3.0 * bar).ceil() as u32;
                if mean_hunger >= (0.45 * bar).min(0.95) || food >= need.max(1) {
                    Ok(())
                } else {
                    Err("there is not enough food to share")
                }
            }
        };
        match verdict {
            Ok(()) => {
                w.join_community(who, cid);
                let joined = w.events.push(
                    tick,
                    Some(pos),
                    Severity::Major,
                    EventKind::Joined {
                        agent: who,
                        community: cid,
                    },
                );
                crate::systems::rites::joined(w, who, cid, joined);
                for m in members.iter().take(6) {
                    if let Some(a) = w.agents.iter_mut().find(|a| a.id == *m) {
                        a.relate(who, 0.05, 0.05, tick);
                    }
                }
            }
            Err(reason) => {
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Notable,
                    EventKind::TurnedAway {
                        agent: who,
                        community: cid,
                        reason: reason.into(),
                    },
                );
                if let Some(a) = w.agents.iter_mut().find(|a| a.id == who) {
                    a.remember(
                        tick,
                        crate::mind::MemKind::Hardship,
                        crate::mind::Subject::Place(home),
                        -0.6,
                        0.7,
                        None,
                    );
                    a.leaving = true;
                    // Move on: wander away from this home.
                    let away = TilePos::new(
                        (pos.x + (pos.x - home.x).signum() * 20).clamp(2, w.grid.width - 3),
                        (pos.y + (pos.y - home.y).signum() * 20).clamp(2, w.grid.height - 3),
                        pos.z,
                    );
                    a.activity = Activity::Wandering { to: away };
                }
                if let Some(i) = w.agents.iter().position(|a| a.id == who) {
                    let to = match &w.agents[i].activity {
                        Activity::Wandering { to } => *to,
                        _ => pos,
                    };
                    let _ = w.path_agent_to(i, to);
                }
            }
        }
    }
}

/// Cohesion = mean opinion among members, lifted by being fed and sheltered. Below 0.2 with
/// enough people, the most disaffected clique leaves to found a new community nearby.
fn cohesion_and_splits(w: &mut World) {
    let ids: Vec<CommunityId> = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| c.id)
        .collect();
    for cid in ids {
        let members = alive_members(w, cid);
        if members.len() < 2 {
            continue;
        }
        let mut sum = 0.0;
        let mut n = 0.0;
        let mut hungry = 0;
        for m in &members {
            let a = w.agents.iter().find(|a| a.id == *m).unwrap();
            if a.needs.hunger < 0.2 {
                hungry += 1;
            }
            for o in &members {
                if o != m {
                    sum += a.opinion_of(*o);
                    n += 1.0;
                }
            }
        }
        let mean_opinion = if n > 0.0 { sum / n } else { 0.0 };
        let fed = 1.0 - hungry as f32 / members.len() as f32;
        let cohesion = (0.5 + mean_opinion + (fed - 0.5) * 0.3).clamp(0.0, 1.0);
        if std::env::var("HF_TRACE_SOCIETY").is_ok() {
            eprintln!(
                "COHESION {:?} members {} mean_opinion {:.2} fed {:.2} cohesion {:.2}",
                cid,
                members.len(),
                mean_opinion,
                fed,
                cohesion
            );
        }
        if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
            c.cohesion = cohesion;
        }
        if cohesion < 0.4 && members.len() >= 6 {
            // Leader: the member with the lowest mean opinion of the others; faction: those who
            // like the leader more than the rest.
            let leader = members
                .iter()
                .copied()
                .min_by(|x, y| {
                    let ax = w.agents.iter().find(|a| a.id == *x).unwrap();
                    let ay = w.agents.iter().find(|a| a.id == *y).unwrap();
                    let mx: f32 = members
                        .iter()
                        .filter(|o| *o != x)
                        .map(|o| ax.opinion_of(*o))
                        .sum();
                    let my: f32 = members
                        .iter()
                        .filter(|o| *o != y)
                        .map(|o| ay.opinion_of(*o))
                        .sum();
                    mx.partial_cmp(&my).unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap();
            let faction: Vec<AgentId> = members
                .iter()
                .copied()
                .filter(|m| {
                    if *m == leader {
                        return true;
                    }
                    let a = w.agents.iter().find(|a| a.id == *m).unwrap();
                    let to_leader = a.opinion_of(leader);
                    let to_rest: f32 = members
                        .iter()
                        .filter(|o| *o != m && **o != leader)
                        .map(|o| a.opinion_of(*o))
                        .sum::<f32>()
                        / (members.len() - 2).max(1) as f32;
                    to_leader > to_rest + 0.1
                })
                .collect();
            if std::env::var("HF_TRACE_SOCIETY").is_ok() {
                eprintln!(
                    "SPLIT? leader {:?} faction {} of {}",
                    leader,
                    faction.len(),
                    members.len()
                );
            }
            if faction.len() < 2 || faction.len() >= members.len() {
                continue;
            }
            let cause = if fed < 0.6 {
                "hunger and bad blood".to_string()
            } else {
                "bad blood between the factions".to_string()
            };
            split_off(w, cid, leader, &faction, cause);
        }
    }
}

/// `faction`, led by `leader`, leaves community `cid` to found its own at a flat spot 18 to 30
/// tiles away (on record as `Split`): the new community's id, or None with no place found.
/// Also used by heresy.rs for those who hold the signs apart.
pub(crate) fn split_off(
    w: &mut World,
    cid: CommunityId,
    leader: AgentId,
    faction: &[AgentId],
    cause: String,
) -> Option<CommunityId> {
    let tick = w.meta.tick;
    let home = w.communities.iter().find(|c| c.id == cid)?.home;
    // New home: a flat spot 18..30 tiles away, reachable.
    let mut r = stream(w.meta.seed, &[purpose::AGENT_SOCIAL, cid.0 as u64, tick]);
    let mut new_home = None;
    for _ in 0..12 {
        let dx = r.gen_range(18..30)
            * if crate::check::check(
                w,
                "society.split_off",
                None,
                &mut r,
                crate::check::Mode::Bool(0.5),
            )
            .passed
            {
                1
            } else {
                -1
            };
        let dy = r.gen_range(-12..12);
        let near = TilePos::new(
            (home.x + dx).clamp(6, w.grid.width - 7),
            (home.y + dy).clamp(6, w.grid.height - 7),
            home.z,
        );
        if let Some(site) = crate::systems::settlement::find_flat_area(w, near, 3, 3, 1) {
            if site.dist(home) >= 15 {
                new_home = Some(site);
                break;
            }
        }
    }
    if std::env::var("HF_TRACE_SOCIETY").is_ok() {
        eprintln!("SPLIT new_home {:?}", new_home);
    }
    let new_home = new_home?;
    let new_cid = w.found_community(new_home);
    for m in faction {
        w.join_community(*m, new_cid);
        if let Some(i) = w.agents.iter().position(|a| a.id == *m) {
            super::work::interrupt_cargo(w, i);
            w.agents[i].activity = Activity::Wandering { to: new_home };
            let _ = w.path_agent_to(i, new_home);
            w.agents[i].remember(
                tick,
                crate::mind::MemKind::Hardship,
                crate::mind::Subject::Place(home),
                -0.5,
                0.8,
                None,
            );
        }
    }
    w.events.push(
        tick,
        Some(home),
        Severity::Major,
        EventKind::Split {
            from: cid,
            to: new_cid,
            leader,
            members: faction.len() as u32,
            cause,
        },
    );
    Some(new_cid)
}

/// Trade: when one community has a surplus of a kind the other lacks, a carrier from the
/// richer side takes a load over and returns with what the other can spare.
fn trade(w: &mut World) {
    let tick = w.meta.tick;
    let live: Vec<(CommunityId, TilePos, u64)> = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| (c.id, c.home, c.last_trade))
        .collect();
    if live.len() < 2 {
        return;
    }
    let stock = |w: &World, home: TilePos, kind: ItemKind| -> u32 {
        w.items
            .iter()
            .filter(|it| {
                it.kind == kind && matches!(it.place, ItemPlace::Ground(p) if p.dist(home) <= 18)
            })
            .map(|it| it.count)
            .sum()
    };
    let kinds = [
        ItemKind::Meal,
        ItemKind::Log,
        ItemKind::StoneBlock,
        ItemKind::GrainSheaf,
        ItemKind::Berries,
    ];
    for i in 0..live.len() {
        for j in 0..live.len() {
            if i == j {
                continue;
            }
            let (a_id, a_home, a_last) = live[i];
            let (b_id, b_home, _) = live[j];
            if tick - a_last < TICKS_PER_DAY {
                continue;
            }
            let a_pop = alive_members(w, a_id).len() as u32;
            let b_pop = alive_members(w, b_id).len() as u32;
            // What A has plenty of and B lacks.
            if std::env::var("HF_TRACE_SOCIETY").is_ok() {
                let st: Vec<String> = kinds
                    .iter()
                    .map(|k| {
                        format!(
                            "{:?} a{} b{}",
                            k,
                            stock(w, a_home, *k),
                            stock(w, b_home, *k)
                        )
                    })
                    .collect();
                eprintln!(
                    "TRADE? tick {} {:?}->{:?} stocks {:?}",
                    tick, a_id, b_id, st
                );
            }
            let give = kinds.iter().copied().find(|k| {
                stock(w, a_home, *k) >= 12 + a_pop * 2 && stock(w, b_home, *k) < b_pop * 2
            });
            let Some(give) = give else { continue };
            // What B can spare in return (any kind B has plenty of and A lacks), or nothing.
            // (#243: by the old rule a hamlet of five never had "plenty" of anything while a
            // town of fifty always "lacked", so 104 trades in 104 brought nothing back.) B
            // returns a kind it holds more of a head than A does, beyond its own four days.
            let receive = kinds.iter().copied().find(|k| {
                *k != give && returns(stock(w, b_home, *k), b_pop, stock(w, a_home, *k), a_pop)
            });
            if start_local_trade(w, a_id, a_home, b_id, b_home, give, receive) {
                return;
            }
        }
    }
}

// The local transfer path uses optimistic lot selection, not long-lived work leases.
use crate::mind::Stay;
use crate::society::{LocalTrade, LocalTradeInterruption, LocalTradeLot, LocalTradePhase};

fn near(a: TilePos, b: TilePos) -> bool {
    a.z == b.z && a.dist(b) <= 1
}

fn eligible(w: &World, lot: LocalTradeLot) -> bool {
    w.items.iter().any(|it| {
        it.id == lot.item
            && it.kind == lot.kind
            && it.material == lot.material
            && it.quality.to_bits() == lot.quality.to_bits()
            && it.count >= lot.count
            && it.place == ItemPlace::Ground(lot.at)
            && it.story.is_none()
            && it.kept_by.is_none()
            && crate::trade::sound(it)
            && w.reservations
                .holder(crate::work::ResKey::Item(it.id))
                .is_none()
            && super::plants::spare_seed(w, lot.at, it.id, it.kind, it.material, None) >= lot.count
    })
}

fn select_lot(
    w: &World,
    home: TilePos,
    kind: ItemKind,
    meet: Option<TilePos>,
) -> Option<LocalTradeLot> {
    w.items
        .iter()
        .filter_map(|it| {
            let ItemPlace::Ground(at) = it.place else {
                return None;
            };
            if it.kind != kind
                || at.z != home.z
                || at.dist(home) > 18
                || meet.is_some_and(|p| !near(p, at))
            {
                return None;
            }
            let count = it.count.min(8).min(super::plants::spare_seed(
                w,
                at,
                it.id,
                kind,
                it.material,
                None,
            ));
            if count == 0 {
                return None;
            }
            let lot = LocalTradeLot {
                item: it.id,
                at,
                count,
                kind,
                material: it.material,
                quality: it.quality,
            };
            eligible(w, lot).then_some(lot)
        })
        .min_by_key(|lot| lot.item)
}

// Only a physical adjacent pickup is allowed, preserving exact identity on whole moves
// and every material/quality/spoil/flood field on actual splits.
fn pickup(w: &mut World, actor: AgentId, here: TilePos, lot: &mut LocalTradeLot) -> bool {
    if !near(here, lot.at) || !eligible(w, *lot) {
        return false;
    }
    let ix = w
        .items
        .iter()
        .position(|it| it.id == lot.item)
        .expect("validated ground lot");
    if w.items[ix].count == lot.count {
        w.items[ix].place = ItemPlace::Carried(actor);
    } else {
        let mut split = w.items[ix].clone();
        split.id = w.alloc_item_id();
        split.count = lot.count;
        split.place = ItemPlace::Carried(actor);
        w.items[ix].count -= lot.count;
        lot.item = split.id;
        w.items.push(split);
    }
    true
}

fn carried(w: &World, actor: AgentId, lot: LocalTradeLot) -> Option<usize> {
    w.items.iter().position(|it| {
        it.id == lot.item
            && it.place == ItemPlace::Carried(actor)
            && it.count == lot.count
            && it.kind == lot.kind
            && it.material == lot.material
            && it.quality.to_bits() == lot.quality.to_bits()
            && crate::trade::sound(it)
    })
}

fn marked(a: &crate::agents::Agent, target: TilePos) -> bool {
    match &a.activity {
        Activity::Going { to, then } => {
            *to == target
                && matches!(
                    **then,
                    Activity::Staying {
                        why: Stay::Trading,
                        ..
                    }
                )
        }
        Activity::Staying {
            why: Stay::Trading, ..
        } => true,
        _ => false,
    }
}
fn route(w: &mut World, i: usize, target: TilePos) -> bool {
    if !w.grid.walkable(target) || !w.path_agent_to(i, target) {
        return false;
    }
    w.agents[i].activity = Activity::Going {
        to: target,
        then: Box::new(Activity::Staying {
            why: Stay::Trading,
            ticks_left: 2,
        }),
    };
    w.agents[i].activity_ticks = 0;
    true
}
fn eligible_local_carrier(a: &crate::agents::Agent, from: CommunityId) -> bool {
    a.alive
        && a.species == Species::Person
        && a.community == Some(from)
        && !a.leaving
        && a.caravan.is_none()
        && a.journey.is_none()
        && a.held.is_none()
        && a.band.is_none()
}

fn start_local_trade(
    w: &mut World,
    from: CommunityId,
    a_home: TilePos,
    to: CommunityId,
    b_home: TilePos,
    give: ItemKind,
    receive: Option<ItemKind>,
) -> bool {
    let meet = b_home.offset(1, 1, 0);
    let back = a_home.offset(1, 1, 0);
    if !w.grid.walkable(meet) || !w.grid.walkable(back) {
        return false;
    }
    let Some(outbound) = select_lot(w, a_home, give, None) else {
        return false;
    };
    let payment = match receive {
        Some(kind) => match select_lot(w, b_home, kind, Some(meet)) {
            Some(lot) => Some(lot),
            None => return false,
        },
        None => None,
    };
    let Some(ci) = w
        .communities
        .iter()
        .position(|c| c.id == from && !c.dissolved && c.pending_local_trade.is_none())
    else {
        return false;
    };
    let members = alive_members(w, from);
    for actor in members {
        if w.communities.iter().any(|c| {
            c.pending_local_trade.as_ref().is_some_and(|t| {
                t.carrier == actor
                    || t.outbound.item == outbound.item
                    || t.payment.is_some_and(|q| q.item == outbound.item)
                    || payment.is_some_and(|p| {
                        t.outbound.item == p.item || t.payment.is_some_and(|q| q.item == p.item)
                    })
            })
        }) {
            continue;
        }
        let Some(i) = w.agents.iter().position(|a| {
            a.id == actor
                && eligible_local_carrier(a, from)
                && a.activity.is_free_to_walk_off()
                && !a.is_moving()
        }) else {
            continue;
        };
        // Select an actual walkable source-adjacent tile deterministically, and require route acceptance.
        let mut found = None;
        for (dx, dy) in [
            (0, 0),
            (-1, 0),
            (0, -1),
            (1, 0),
            (0, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
            (1, 1),
        ] {
            let p = outbound.at.offset(dx, dy, 0);
            if route(w, i, p) {
                found = Some(p);
                break;
            }
        }
        let Some(target) = found else { continue };
        w.communities[ci].pending_local_trade = Some(LocalTrade {
            to,
            source_home: a_home,
            buyer_home: b_home,
            carrier: actor,
            started: w.meta.tick,
            phase: LocalTradePhase::Pickup,
            target,
            outbound,
            payment,
            delivered_at: None,
        });
        return true;
    }
    false
}
fn stop_local_trade_before_departure(w: &mut World, actor: AgentId) {
    if let Some(ci) = w.communities.iter().position(|c| {
        c.pending_local_trade
            .as_ref()
            .is_some_and(|t| t.carrier == actor)
    }) {
        if let Some(trip) = w.communities[ci].pending_local_trade.take() {
            stop_trade(w, ci, trip, "carrier leaving valley");
        }
    }
}
fn stop_trade(w: &mut World, ci: usize, trip: LocalTrade, reason: &str) {
    let i = w.agents.iter().position(|a| a.id == trip.carrier);
    let at = i.map(|i| w.agents[i].pos);
    let cargo = match trip.phase {
        LocalTradePhase::Pickup => None,
        LocalTradePhase::Outbound => Some(trip.outbound),
        LocalTradePhase::Return => trip.payment,
    };
    let mut dropped_count = 0;
    if let (Some(at), Some(cargo)) = (at, cargo) {
        if let Some(it) = w
            .items
            .iter_mut()
            .find(|it| it.id == cargo.item && it.place == ItemPlace::Carried(trip.carrier))
        {
            dropped_count = it.count;
            it.place = ItemPlace::Ground(at);
        }
    }
    let disposition = cargo.map(|lot| {
        use crate::society::LocalTradeDisposition;
        match w.items.iter().find(|it| it.id == lot.item) {
            Some(it) => LocalTradeDisposition::Observed {
                item: it.id,
                place: it.place,
                count: it.count,
            },
            None => LocalTradeDisposition::AbsentFromLocalItems { item: lot.item },
        }
    });
    // Leave a legitimate replacement activity alone. Death/away custody stays with native owner.
    if let Some(i) = i {
        if w.agents[i].alive && marked(&w.agents[i], trip.target) {
            w.agents[i].activity = Activity::Idle;
            w.agents[i].path.clear();
        }
    }
    if trip.phase != LocalTradePhase::Pickup {
        w.communities[ci]
            .local_trade_interruptions
            .push(LocalTradeInterruption {
                trip,
                tick: w.meta.tick,
                at,
                dropped_count,
                disposition,
                reason: reason.into(),
            });
    }
}
fn complete_trade(w: &mut World, ci: usize, i: usize, trip: LocalTrade) {
    let tick = w.meta.tick;
    let from = w.communities[ci].id;
    let received = trip.payment.map_or("nothing".to_string(), |p| {
        format!("{} {}", p.count, kind_name(p.kind))
    });
    w.agents[i].activity = Activity::Idle;
    w.agents[i].path.clear();
    w.agents[i].practise(Skill::Hauling, 1., &mut w.skill_gains);
    w.communities[ci].last_trade = tick;
    w.events.push(
        tick,
        Some(trip.source_home),
        Severity::Major,
        EventKind::Traded {
            from,
            to: trip.to,
            carrier: trip.carrier,
            gave: format!("{} {}", trip.outbound.count, kind_name(trip.outbound.kind)),
            received,
        },
    );
}
// Only active trips are inspected (bounded one per source/actor). Execute after movement/life.
pub fn reconcile_local_trades(w: &mut World) {
    let active: Vec<_> = w
        .communities
        .iter()
        .enumerate()
        .filter_map(|(i, c)| c.pending_local_trade.as_ref().map(|_| i))
        .collect();
    for ci in active {
        let Some(mut t) = w.communities[ci].pending_local_trade.take() else {
            continue;
        };
        let valid_homes = !w.communities[ci].dissolved
            && w.communities[ci].home == t.source_home
            && w.communities
                .iter()
                .any(|c| c.id == t.to && !c.dissolved && c.home == t.buyer_home);
        let i = w.agents.iter().position(|a| {
            a.id == t.carrier && a.alive && a.community == Some(w.communities[ci].id)
        });
        let Some(i) = i else {
            stop_trade(w, ci, t, "carrier unavailable");
            continue;
        };
        // A legacy/resumed transient physical mismatch is reconciled, not
        // accepted as a completed receipt. The phase itself must be coherent.
        let coherent_phase = match t.phase {
            LocalTradePhase::Pickup => t.delivered_at.is_none() && near(t.target, t.outbound.at),
            LocalTradePhase::Outbound => {
                t.delivered_at.is_none() && t.target == t.buyer_home.offset(1, 1, 0)
            }
            LocalTradePhase::Return => {
                t.payment.is_some()
                    && t.delivered_at
                        .is_some_and(|tick| tick >= t.started && tick <= w.meta.tick)
                    && t.target == t.source_home.offset(1, 1, 0)
            }
        };
        if !valid_homes
            || !coherent_phase
            || !eligible_local_carrier(&w.agents[i], w.communities[ci].id)
            || w.meta.tick.saturating_sub(t.started) > 2 * TICKS_PER_DAY
            || !marked(&w.agents[i], t.target)
            || w.agents[i].path_blocked
        {
            stop_trade(w, ci, t, "route or community interrupted");
            continue;
        }
        let actual_cargo = match t.phase {
            LocalTradePhase::Pickup => None,
            LocalTradePhase::Outbound => Some(t.outbound),
            LocalTradePhase::Return => t.payment,
        };
        if actual_cargo.is_some_and(|lot| carried(w, t.carrier, lot).is_none()) {
            stop_trade(w, ci, t, "carried lot changed during route");
            continue;
        }
        // A route is not proof of arrival. Only an actual settled marker at the waypoint qualifies.
        let here = w.agents[i].pos;
        if w.agents[i].is_moving()
            || !matches!(
                w.agents[i].activity,
                Activity::Staying {
                    why: Stay::Trading,
                    ..
                }
            )
            || !near(here, t.target)
        {
            w.communities[ci].pending_local_trade = Some(t);
            continue;
        }
        match t.phase {
            LocalTradePhase::Pickup => {
                if !pickup(w, t.carrier, here, &mut t.outbound) {
                    stop_trade(w, ci, t, "pickup refused");
                    continue;
                }
                t.phase = LocalTradePhase::Outbound;
                t.target = t.buyer_home.offset(1, 1, 0);
                if !route(w, i, t.target) {
                    stop_trade(w, ci, t, "outbound route refused");
                    continue;
                }
            }
            LocalTradePhase::Outbound => {
                let Some(ix) = carried(w, t.carrier, t.outbound) else {
                    stop_trade(w, ci, t, "outbound lot changed");
                    continue;
                };
                let delivery = t.buyer_home.offset(1, 1, 0);
                if !near(here, delivery) || !w.grid.walkable(delivery) {
                    stop_trade(w, ci, t, "buyer location inaccessible");
                    continue;
                }
                if let Some(mut payment) = t.payment {
                    if !near(here, payment.at) || !eligible(w, payment) {
                        stop_trade(w, ci, t, "reciprocal lot refused");
                        continue;
                    }
                    // Both preconditions checked synchronously before either side effects a trade.
                    if !pickup(w, t.carrier, here, &mut payment) {
                        stop_trade(w, ci, t, "reciprocal pickup refused");
                        continue;
                    }
                    w.items[ix].place = ItemPlace::Ground(delivery);
                    t.payment = Some(payment);
                    t.delivered_at = Some(w.meta.tick);
                    t.phase = LocalTradePhase::Return;
                    t.target = t.source_home.offset(1, 1, 0);
                    if !route(w, i, t.target) {
                        stop_trade(w, ci, t, "return route refused after physical exchange");
                        continue;
                    }
                } else {
                    w.items[ix].place = ItemPlace::Ground(delivery);
                    complete_trade(w, ci, i, t);
                    continue;
                }
            }
            LocalTradePhase::Return => {
                let Some(payment) = t.payment else {
                    stop_trade(w, ci, t, "missing planned payment");
                    continue;
                };
                let Some(ix) = carried(w, t.carrier, payment) else {
                    stop_trade(w, ci, t, "return lot changed");
                    continue;
                };
                let receipt = t.source_home.offset(1, 1, 0);
                if !near(here, receipt) || !w.grid.walkable(receipt) {
                    stop_trade(w, ci, t, "return location inaccessible");
                    continue;
                }
                w.items[ix].place = ItemPlace::Ground(receipt);
                complete_trade(w, ci, i, t);
                continue;
            }
        }
        w.communities[ci].pending_local_trade = Some(t);
    }
}

/// Whether B, holding `sb` of a kind with `b_pop` people, sends some back to A, holding `sa`
/// with `a_pop` (C69, #243): beyond B's own four days, and more a head than A has.
pub fn returns(sb: u32, b_pop: u32, sa: u32, a_pop: u32) -> bool {
    // Judged against the receiver's own need (#260: asking the town that lacks to hold more
    // a head than the hamlet that gives meant 115 trades in 115 brought nothing back): what
    // B holds beyond four days of its own use, in a kind A lacks.
    sb > b_pop.max(1) * 4 && sa < a_pop.max(1) * 2
}

/// The plain words for a kind (#215: "carried 8 grainsheaf" was the Rust variant).
pub fn kind_name(k: ItemKind) -> String {
    k.label().to_string()
}

/// What `take_items` loaded: how many, of what (the material most of it was), and how good.
pub(crate) struct Load {
    pub n: u32,
    pub material: crate::world::Material,
    pub quality: f32,
}

/// Remove up to `amount` units of `kind` from ground stacks within 18 tiles of `home`. Never a
/// thing with a story (the White Hart's hide is no trade good), nor a stack someone holds a lease
/// on (FIXLOG 2026-10-20 #169, C62), nor food that has gone off (#1743).
pub(crate) fn take_items(w: &mut World, home: TilePos, kind: ItemKind, amount: u32) -> Load {
    let mut left = amount;
    let ids: Vec<_> = w
        .items
        .iter()
        .filter(|it| {
            it.kind == kind
                && it.story.is_none()
                && crate::trade::sound(it)
                && matches!(it.place, ItemPlace::Ground(p) if p.dist(home) <= 18)
                && w.reservations
                    .holder(crate::work::ResKey::Item(it.id))
                    .is_none()
        })
        .filter_map(|it| match it.place {
            ItemPlace::Ground(p) => Some((it.id, it.count, it.material, it.quality, p)),
            _ => None,
        })
        .collect();
    let mut by_material: std::collections::BTreeMap<crate::world::Material, u32> =
        Default::default();
    let mut q = 0.0;
    for (id, count, m, quality, pos) in ids {
        if left == 0 {
            break;
        }
        let n = count
            .min(left)
            .min(super::plants::spare_seed(w, pos, id, kind, m, None));
        if n == 0 {
            continue;
        }
        w.consume_item(id, n, "trade");
        *by_material.entry(m).or_default() += n;
        q += quality * n as f32;
        left -= n;
    }
    let n = amount - left;
    Load {
        n,
        material: by_material
            .iter()
            .max_by_key(|(m, k)| (**k, std::cmp::Reverse(**m)))
            .map(|(m, _)| *m)
            .unwrap_or(crate::world::Material::AIR),
        quality: if n > 0 { q / n as f32 } else { 0.6 },
    }
}

#[cfg(test)]
mod seed_reserve_tests {
    use super::take_items;
    use crate::{
        agents::Species,
        ids::TilePos,
        items::{ItemKind, ItemPlace},
        mind::Known,
        structures::StructureKind,
        systems::settlement,
        work::{planner, recipes, DesignationKind},
        world::{gen::GenParams, Material},
        World,
    };

    fn yard(stock: u32) -> World {
        let mut w = World::generate(433, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        let home = TilePos::new(30, 29, 2);
        let who = w.spawn_agent(Species::Person, home);
        let cid = w.found_community(home);
        w.agents[0].community = Some(cid);
        w.communities[0].members.push(who);
        for i in 0..4 {
            let p = home.offset(4, i, 0);
            assert!(matches!(
                crate::systems::plants::crop_for(&w, p).lore().gives,
                crate::plants::Gives::Crop(ItemKind::GrainSheaf, _)
            ));
            w.communities[0].field_tiles.push(p);
        }
        let seed = w.create_item(
            ItemKind::GrainSheaf,
            stock,
            ItemPlace::Ground(home),
            0.6,
            "grain",
        );
        w.agents[0].knowledge.note(
            Known::Item(seed),
            home,
            w.meta.tick,
            ItemKind::GrainSheaf as u16,
        );
        w.place_structure(
            StructureKind::Hearth,
            home.offset(-1, 0, 0),
            Material::STONE_BLOCK,
            true,
        );
        w.place_structure(
            recipes::recipe(recipes::ALE).station,
            home.offset(-2, 0, 0),
            Material::WOOD,
            false,
        );
        w.rebuild_caches();
        w.ensure_nav();
        w
    }
    #[test]
    fn trade_leaves_a_planting() {
        let mut w = yard(6);
        let home = w.communities[0].home;
        assert_eq!(take_items(&mut w, home, ItemKind::GrainSheaf, 8).n, 2);
        assert_eq!(take_items(&mut w, home, ItemKind::GrainSheaf, 1).n, 0);
    }
    #[test]
    fn a_hidden_or_isolated_lot_cannot_stand_in_for_the_planting() {
        for (known, reachable) in [(true, false), (false, true), (true, true)] {
            let mut w = yard(4);
            let home = w.communities[0].home;
            let pos = home.offset(2, 0, if reachable { 0 } else { 1 });
            assert_eq!(w.nav.as_ref().unwrap().reach(home, pos), reachable);
            let lot = w.create_item(
                ItemKind::GrainSheaf,
                3,
                ItemPlace::Ground(pos),
                0.6,
                "grain",
            );
            if known {
                w.agents[0].knowledge.note(
                    Known::Item(lot),
                    pos,
                    w.meta.tick,
                    ItemKind::GrainSheaf as u16,
                );
            }
            let moved = take_items(&mut w, home, ItemKind::GrainSheaf, 8).n;
            assert_eq!(
                moved,
                if known && reachable { 3 } else { 0 },
                "known {known} reachable {reachable}"
            );
        }
    }
    #[test]
    fn four_seeds_are_for_sowing() {
        let mut w = yard(4);
        let home = w.communities[0].home;
        for (order, at, possible) in [
            (DesignationKind::Cook, home.offset(-1, 0, 0), false),
            (
                DesignationKind::Craft(recipes::ALE),
                home.offset(-2, 0, 0),
                false,
            ),
            (DesignationKind::Sow, home.offset(4, 0, 0), true),
        ] {
            let mut d = settlement::make(&mut w, order, at, 6);
            d.community = Some(w.communities[0].id);
            assert_eq!(
                planner::plan_for(&w, w.agents[0].id, &d).is_some(),
                possible,
                "{order:?}"
            );
        }
    }

    #[test]
    fn a_sale_before_the_cook_arrives_cannot_spend_the_surplus_twice() {
        let mut w = yard(5);
        let home = w.communities[0].home;
        let d = settlement::make(&mut w, DesignationKind::Cook, home.offset(-1, 0, 0), 6);
        let who = w.agents[0].id;
        let job = planner::plan_for(&w, who, &d).unwrap();
        assert_eq!(take_items(&mut w, home, ItemKind::GrainSheaf, 1).n, 1);
        assert!(w
            .reservations
            .acquire_all(who, &job.keys, w.meta.tick + 100));
        w.designations.push(d);
        w.agents[0].activity = crate::mind::Activity::Working { plan: job.plan };
        for _ in 0..2 {
            crate::systems::work::run(&mut w, 0);
        }
        assert!(!matches!(
            w.agents[0].activity,
            crate::mind::Activity::Working { .. }
        ));
        assert!(w.items.iter().any(|it| it.kind == ItemKind::GrainSheaf
            && it.place == ItemPlace::Ground(home)
            && it.count == 4));
        assert!(w.reservations.held_by(who).is_empty());
    }
    #[test]
    fn the_brewer_needs_four_spare_sheaves() {
        for n in [7, 8] {
            let mut w = yard(n);
            let at = w.communities[0].home.offset(-2, 0, 0);
            let d = settlement::make(&mut w, DesignationKind::Craft(recipes::ALE), at, 6);
            assert_eq!(planner::plan_for(&w, w.agents[0].id, &d).is_some(), n == 8);
        }
    }
}
