//! Going after the carried off (W715, #143). A host carries someone of the territory to its place
//! (siege.rs `carry_off`); today they come home only if the captors let them go. Now each person
//! who knows of it weighs going after them, alone: how close they are to the captive, how bold
//! they are, who depends on them at home, what they know of the captors, whether the camp has
//! food to send, and how worn they are. Someone who decides to go may ask others, and each of
//! those weighs it alone as well. Whoever goes walks off the map as a caravan does, with real
//! meals from the store, and at the place the party does what its own members weigh: talk (and
//! offer food), creep in, or fight. Nothing sends them, and no day is fixed.
//!
//! Only someone who knows of it can weigh going (W1029): who saw the carrying off, or was told
//! (accounts.rs, `Said::Taken`, W765), or who is asked to come by one of those going. A tie to
//! the captive is not knowing. The trail goes cold as the days pass, so word that comes late weighs
//! less for going, and for going alone.
//!
//! Route evidence is recorded in a capture-specific account. Personal identification of an\n//! overseas site is still missing; route guesses use the community’s established known-site list.

use rand::Rng;

use crate::agents::Agent;
use crate::events::{EventKind, Severity};
use crate::expedition::{Caravan, CaravanState, Purpose};
use crate::ids::{AgentId, CommunityId};
use crate::items::ItemKind;
use crate::mind::{Activity, Skill, Trait};
use crate::rng::{purpose, stream};
use crate::systems::expedition::{able, edge_tile};
use crate::systems::society::take_items;
use crate::time::TICKS_PER_DAY;
use crate::world_state::World;

/// How near of kin `p` is to `c`: partner, child, parent: 1.0; else 0.
fn kin(p: &Agent, c: AgentId) -> f32 {
    f32::from(
        p.partner == Some(c)
            || p.children.contains(&c)
            || p.mother == Some(c)
            || p.father == Some(c),
    )
}

/// How much `p` holds the captive dear, 0..1, from what they have together and nothing hidden.
fn closeness(p: &Agent, c: AgentId) -> f32 {
    let (fam, op) = p
        .relationships
        .get(&c)
        .map_or((0.0, 0.0), |r| (r.familiarity, r.opinion.max(0.0)));
    (0.5 * kin(p, c) + 0.3 * fam + 0.3 * op).min(1.0)
}

/// How much the others going, and the few who would be left at home, weigh against going:
/// each already going counts for half a person, and the camp's own hands matter. Not a cap.
fn crowd(free: usize, already: usize) -> f32 {
    let left = free.saturating_sub(already + 1) as f32 / free.max(1) as f32;
    left / (1.0 + 0.5 * already as f32)
}

/// `p`'s weight for going after `captive` now, 0..1. `food` is how well the camp can send meals
/// (0..1) and `known` what they know of the captors (how many: 1/(1+n/20); not knowing is a
/// dread of its own, 0.7). `asked` is the share added by those already going who they think
/// well of. Scaffold: 0.05 base, 0.9 for closeness, 0.5 off for the cautious, 0.4 a dependant.
fn wants_to_go(
    w: &World,
    p: &Agent,
    captive: AgentId,
    food: f32,
    known: f32,
    asked: f32,
    trail: f32,
) -> f32 {
    let tick = w.meta.tick;
    let known_them = closeness(p, captive);
    // Nobody who has no tie to the captive and was not asked has any reason to go.
    if known_them <= 0.0 && asked <= 0.0 {
        return 0.0;
    }
    // Nor anyone who does not know: who saw it or was told holds an account of it; whoever is
    // asked to come has been told by the asker (W1029).
    let knows = asked > 0.0
        || p.accounts
            .iter()
            .any(|x| x.capture.is_some() && x.of == Some(captive));
    if !knows {
        return 0.0;
    }
    let close = (known_them + asked).min(1.0);
    let bold = if p.traits.has(Trait::Cautious) {
        0.5
    } else {
        1.0
    };
    let dependants = p
        .children
        .iter()
        .filter(|c| {
            w.agents
                .iter()
                .any(|x| x.id == **c && x.alive && x.is_child(tick))
        })
        .count() as f32;
    let depend = 1.0 / (1.0 + 0.4 * dependants);
    let strain = (1.0 - 0.6 * (1.0 - p.needs.hunger)) * (1.0 - 0.4 * (1.0 - p.needs.rest));
    let supplies = 0.4 + 0.6 * food;
    // Word of whether they live: believed dead, the going slackens; told alive, it quickens, but
    // not by the word that they have made a life there, which says that they live as well.
    let news = p
        .accounts
        .iter()
        .filter(|x| x.of == Some(captive))
        .filter_map(|x| x.capture.as_ref())
        .map(|c| c.news)
        .fold(0.0_f32, |a, n| if n.abs() > a.abs() { n } else { a });
    // Told she married there: the going slackens, by how far the telling is believed.
    let wed = p
        .accounts
        .iter()
        .filter(|x| x.of == Some(captive))
        .filter_map(|x| x.capture.as_ref())
        .map(|c| c.wed)
        .fold(0.0_f32, f32::max);
    // Having let go of the hope of having them back, they stop going.
    let let_go = p
        .accounts
        .iter()
        .filter(|x| x.of == Some(captive))
        .filter_map(|x| x.capture.as_ref())
        .any(|c| c.let_go);
    ((0.05 + 0.9 * close)
        * bold
        * depend
        * known
        * strain
        * supplies
        * trail
        * (1.0
            + if news > 0.0 {
                (news - wed).max(0.0)
            } else {
                news
            })
        * (1.0 - 0.5 * wed)
        * if let_go { 0.1 } else { 1.0 })
    .clamp(0.0, 1.0)
}

#[derive(Clone, Copy, Debug)]
struct Route {
    event: crate::ids::EventId,
    site: u32,
    days: u32,
    confidence: f32,
    captured_at: u64,
    seen_count: u32,
    direct: bool,
    /// Whether the camp already knows the place. A camp that does not goes by the way they were
    /// seen to go and walks until it finds what lies there.
    known: bool,
}

/// A belief yields a possible destination from the community's existing known-site list.
/// The real holding site, population, direction and capture date are never read here.
fn believed_route(w: &World, p: &Agent, cid: CommunityId, captive: AgentId) -> Option<Route> {
    p.accounts
        .iter()
        .filter(|a| a.of == Some(captive))
        .filter_map(|a| {
            let clue = a.capture.as_ref()?;
            let direction = clue.direction?;
            // Existing belief threshold; low-confidence word does not produce a route.
            if clue.confidence < crate::mind::telling::BELIEVE {
                return None;
            }
            // A place the camp knows comes first; with none on that side, they go by the way
            // they were seen to go and take what lies there as they find it, so a camp that
            // knows only one place far off still looks (nobody is told where it is).
            let site = w
                .overworld
                .sites
                .iter()
                .filter(|s| s.edge == direction && !clue.tried_sites.contains(&s.id))
                .min_by_key(|s| (!s.known_by.contains(&cid), s.days, s.id))?;
            Some(Route {
                event: a.death,
                site: site.id,
                days: site.days,
                confidence: clue.confidence,
                captured_at: clue.captured_at,
                seen_count: clue.seen_count,
                direct: clue.direct_direction,
                known: site.known_by.contains(&cid),
            })
        })
        .max_by(|a, b| {
            a.direct
                .cmp(&b.direct)
                .then_with(|| a.confidence.total_cmp(&b.confidence))
                .then_with(|| a.captured_at.cmp(&b.captured_at))
                .then_with(|| b.site.cmp(&a.site))
        })
}

/// When `who` was carried off and by which place, while they have not come home since: from the
/// place's held roll, or, when they have left the roll (married in, taken in, dead without word of
/// it at home), from the captors' own word of it (`keep_word`).
pub fn taken_since(w: &World, who: AgentId) -> Option<(u64, u32)> {
    let on_roll = w.overworld.sites.iter().find_map(|s| {
        s.captives
            .iter()
            .find(|(a, _)| *a == who)
            .map(|(_, t)| (*t, s.id))
    });
    on_roll.or_else(|| {
        let a = w.overworld.away.iter().find(|a| a.id == who && a.alive)?;
        w.overworld
            .sites
            .iter()
            .flat_map(|s| s.word.iter().filter(|x| x.by == s.id && x.captive == who))
            .map(|x| (x.at, x.by))
            .max()
            .filter(|(at, _)| a.home_from_road <= *at)
    })
}

/// Everyone carried off who has not come home since (`taken_since`). Nobody at home sees the
/// held roll change, so what they feel and do about a taking goes by this; what has become of
/// the one taken reaches them only as word.
pub fn carried_off(w: &World) -> std::collections::BTreeMap<AgentId, (u64, u32)> {
    let mut who: Vec<AgentId> = w
        .overworld
        .sites
        .iter()
        .flat_map(|s| {
            s.captives
                .iter()
                .map(|(a, _)| *a)
                .chain(s.word.iter().filter(|x| x.by == s.id).map(|x| x.captive))
        })
        .collect();
    who.sort();
    who.dedup();
    who.into_iter()
        .filter_map(|a| taken_since(w, a).map(|t| (a, t)))
        .collect()
}

/// A place's own people know of everybody it holds. The taking itself puts that on record; one held
/// in a game saved before places kept word of it is put on record here, so that they are not
/// forgotten at home the day they leave the roll.
pub fn keep_word(w: &mut World) {
    for s in w.overworld.sites.iter_mut() {
        for &(captive, at) in &s.captives {
            if !s.word.iter().any(|x| x.captive == captive && x.by == s.id) {
                s.word.push(crate::expedition::RaidWord {
                    captive,
                    by: s.id,
                    at,
                    told_by: None,
                    dead: false,
                    wed: false,
                });
            }
        }
    }
}

/// A route is selected from an actual person's word; a conflicting route stays a different
/// possible search, not automatically a member of the party heading another way.
pub fn daily(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let day = tick / TICKS_PER_DAY;
    // Lifecycle gate only (existing expedition model); never disclose the true holding site.
    for (captive, (_, by)) in carried_off(w) {
        if w.overworld.caravans.iter().any(|c| {
            matches!(c.purpose, Purpose::Rescue { captive: x, .. } if x == captive)
                && !matches!(c.state, CaravanState::Done | CaravanState::Lost)
        }) {
            continue;
        }
        let Some(cap) = w.overworld.away.iter().find(|a| a.id == captive) else {
            continue;
        };
        let Some(cid) = cap.community else {
            continue;
        };
        let Some(home) = w.communities.iter().find(|c| c.id == cid).map(|c| c.home) else {
            continue;
        };
        let spare: u32 = w
            .items
            .iter()
            .filter(|it| {
                it.kind == ItemKind::Meal
                    && matches!(it.place, crate::items::ItemPlace::Ground(p) if p.dist(home) <= 18)
            })
            .map(|it| it.count)
            .sum();
        let free = able(w, cid);
        // Whoever holds the captive dear and goes to where it happened reads from the signs
        // which way they went, while the signs are fresh and as well as they know the outdoors
        // (W1373). A trail goes cold with the days; nobody is told where it leads.
        let holding = w.overworld.site(by).map(|s| s.edge);
        if let Some(edge) = holding {
            for id in &free {
                let Some(pi) = w.agents.iter().position(|a| a.id == *id && a.id != captive) else {
                    continue;
                };
                let p = &w.agents[pi];
                let Some(clue) = p
                    .accounts
                    .iter()
                    .filter(|a| a.of == Some(captive))
                    .filter_map(|a| a.capture.as_ref())
                    .find(|c| c.direction.is_none())
                else {
                    continue;
                };
                let age = tick.saturating_sub(clue.captured_at) as f32 / TICKS_PER_DAY as f32;
                // Rain and snow since it happened wash the signs out: each morning's fall adds
                // to the age the trail seems to have (the weather is the world's own, read back
                // for the days between). Scaffold: a trail holds half as well after two dry
                // days, and a steady rain counts as a day.
                let washed = crate::systems::weather::washed_since(seed, clue.captured_at, tick);
                // scaffold: forces a trail to hold half as well after two dry days, and a steady rain to count as a day, for everyone alike.
                let fresh = 1.0 / (1.0 + age / 2.0 + washed);
                // scaffold: forces the outdoors lore a reader brings to signs: 0.3 for none to 1.0 for the best, nothing else about them.
                let lore = 0.3 + 0.7 * (p.skills.level(Skill::Foraging) / 20.0).min(1.0);
                let strain =
                    (1.0 - 0.6 * (1.0 - p.needs.hunger)) * (1.0 - 0.4 * (1.0 - p.needs.rest));
                let reads = (closeness(p, captive) * fresh * lore * strain).clamp(0.0, 1.0);
                let mut r = stream(
                    seed,
                    &[
                        purpose::AGENT_SOCIAL,
                        0x7E5E,
                        p.id.0 as u64,
                        captive.0 as u64,
                        day,
                    ],
                );
                if r.gen::<f32>() < reads {
                    let was = clue.captured_at;
                    if let Some(c) = w.agents[pi]
                        .accounts
                        .iter_mut()
                        .filter(|a| a.of == Some(captive))
                        .filter_map(|a| a.capture.as_mut())
                        .find(|c| c.captured_at == was)
                    {
                        c.direction = Some(edge);
                        c.confidence = c.confidence.max(fresh);
                    }
                }
            }
        }
        let weigh = |w: &World,
                     p: &Agent,
                     route: Route,
                     asked: f32,
                     tag: u64,
                     already: usize|
         -> Option<f32> {
            // Existing scaffold: three-person supply estimate, five-day trail half-life.
            let need = (3 * 2 * route.days).max(1) as f32;
            let food = (spare as f32 / need).min(1.0);
            let age = tick.saturating_sub(route.captured_at) as f32 / TICKS_PER_DAY as f32;
            // Scaffold: a way nobody has been along counts for 0.6 of a known one.
            // scaffold: forces a way nobody has been along to count for 0.6 of a known one, whoever walks it.
            let way = if route.known { 1.0 } else { 0.6 };
            let trail = way * route.confidence / (1.0 + age / 5.0);
            // The only number the witness can offer is the visible host members, a lower bound.
            let known = if route.seen_count > 0 {
                1.0 / (1.0 + route.seen_count as f32 / 20.0)
            } else {
                0.7
            };
            let want =
                wants_to_go(w, p, captive, food, known, asked, trail) * crowd(free.len(), already);
            let mut r = stream(
                seed,
                &[
                    purpose::AGENT_SOCIAL,
                    tag,
                    p.id.0 as u64,
                    captive.0 as u64,
                    day,
                ],
            );
            (r.gen::<f32>() < want).then_some(want)
        };
        let mut willing: Vec<(AgentId, f32, Route)> = free
            .iter()
            .filter_map(|id| {
                let p = w.agents.iter().find(|a| a.id == *id && a.id != captive)?;
                let route = believed_route(w, p, cid, captive)?;
                let want = weigh(w, p, route, 0.0, 0x7E5C, 0)?;
                Some((p.id, want, route))
            })
            .collect();
        willing.sort_by(|a, b| {
            b.2.direct
                .cmp(&a.2.direct)
                .then_with(|| b.2.confidence.total_cmp(&a.2.confidence))
                .then_with(|| b.1.total_cmp(&a.1))
                .then_with(|| a.0.cmp(&b.0))
        });
        let Some(&(leader, _, route)) = willing.first() else {
            continue;
        };
        let first: Vec<_> = willing
            .into_iter()
            .filter(|(_, _, r)| r.site == route.site)
            .collect();
        let mut party: Vec<(AgentId, f32)> =
            first.iter().map(|(id, want, _)| (*id, *want)).collect();
        for id in &free {
            if *id == captive || first.iter().any(|(f, _, _)| f == id) {
                continue;
            }
            let Some(p) = w.agents.iter().find(|a| a.id == *id) else {
                continue;
            };
            if believed_route(w, p, cid, captive).is_some_and(|r| r.site != route.site) {
                continue;
            }
            let asked = first
                .iter()
                .map(|(g, _, _)| 0.15 * p.opinion_of(*g).max(0.0))
                .sum::<f32>()
                .min(0.3);
            if asked <= 0.0 {
                continue;
            }
            let mut told = route;
            told.direct = false;
            told.confidence *= crate::mind::telling::trust(p, leader).clamp(0.0, 1.0);
            if told.confidence < crate::mind::telling::BELIEVE {
                continue;
            }
            if let Some(want) = weigh(w, p, told, asked, 0x7E5D, first.len()) {
                party.push((p.id, want));
            }
        }
        party.sort_by(|a, b| {
            (b.0 == leader)
                .cmp(&(a.0 == leader))
                .then_with(|| b.1.total_cmp(&a.1))
                .then_with(|| a.0.cmp(&b.0))
        });
        let members: Vec<_> = party.iter().map(|(id, _)| *id).collect();
        for id in &members {
            if *id != leader {
                crate::accounts::share_capture_route(w, leader, *id, route.event);
            }
        }
        send(w, cid, route.site, captive, members);
    }
}

/// The party sets out: meals from the store for the road both ways, a walk to the edge.
fn send(w: &mut World, cid: CommunityId, site_id: u32, captive: AgentId, party: Vec<AgentId>) {
    let tick = w.meta.tick;
    let Some(home) = w.communities.iter().find(|c| c.id == cid).map(|c| c.home) else {
        return;
    };
    let Some(site) = w.overworld.site(site_id).cloned() else {
        return;
    };
    let Some(depart) = edge_tile(w, site.edge, home) else {
        return;
    };
    let want = party.len() as u32 * 2 * site.days;
    let rations = take_items(w, home, ItemKind::Meal, want).n;
    let id = w.overworld.next_caravan_id;
    w.overworld.next_caravan_id += 1;
    for m in &party {
        if let Some(i) = w.agents.iter().position(|a| a.id == *m) {
            w.reservations.release_all(*m);
            w.agents[i].activity = Activity::Wandering { to: depart };
            w.agents[i].activity_ticks = 0;
            w.agents[i].path.clear();
            let _ = w.path_agent_to(i, depart);
            w.agents[i].caravan = Some(id);
        }
    }
    let label = format!("to go after one carried off to {}", site.name);
    w.overworld.caravans.push(Caravan {
        id,
        community: cid,
        members: party.clone(),
        purpose: Purpose::Rescue {
            site: site_id,
            captive,
        },
        cargo: Vec::new(),
        materials: Default::default(),
        qualities: Default::default(),
        rations,
        hungry_days: 0,
        lost: 0,
        state: CaravanState::Forming,
        formed: tick,
        departed: 0,
        depart_tile: depart,
        finished: 0,
        log: vec![format!("set out {label}")],
    });
    w.events.push(
        tick,
        Some(home),
        Severity::Major,
        EventKind::CaravanFormed {
            caravan: id,
            community: cid,
            leader: party[0],
            members: party.len() as u32,
            purpose: label,
        },
    );
}

/// What the party saw at the place goes into each one's own account of the taking: where they
/// are, that they live, about how many are there, and whether they chose the life they have there
/// (`stays`). Nobody at home has it before one of them tells it.
fn saw_there(
    w: &mut World,
    members: &[AgentId],
    captive: AgentId,
    site: &crate::expedition::Site,
    stays: bool,
) {
    let tick = w.meta.tick;
    for a in w
        .overworld
        .away
        .iter_mut()
        .filter(|a| members.contains(&a.id))
    {
        for clue in a
            .accounts
            .iter_mut()
            .filter(|x| x.of == Some(captive))
            .filter_map(|x| x.capture.as_mut())
        {
            clue.direction = Some(site.edge);
            clue.direct_direction = true;
            clue.confidence = 1.0;
            clue.seen_count = site.people;
            clue.tried_sites.retain(|s| *s != site.id);
            // Seen with their own eyes: it stands over whatever they had been told.
            clue.news = 1.0;
            clue.wed = f32::from(stays);
            clue.news_at = tick;
        }
    }
}

/// The party reaches the place: they do what its members weigh most, then see how it goes.
/// Returns the line for the caravan's log; a freed captive is added to `members` so they come
/// home with the party.
pub fn at_site(
    w: &mut World,
    c: &Caravan,
    site: &crate::expedition::Site,
    members: &mut Vec<AgentId>,
    rations: &mut u32,
    hurt: &mut Vec<AgentId>,
    r: &mut impl Rng,
) -> String {
    // The party has walked there: the camp knows the place now, whoever told them or not.
    if let Some(s) = w.overworld.sites.iter_mut().find(|s| s.id == site.id) {
        if !s.known_by.contains(&c.community) {
            s.known_by.push(c.community);
        }
    }
    let Purpose::Rescue { captive, .. } = c.purpose else {
        return String::new();
    };
    // They may have married in or been taken in: then they live there, and they weigh going or
    // staying (W1373-O, W1373-G).
    let mut present = site.kept().any(|(a, _)| a == captive);
    if !present {
        let spouse_at = site.members.iter().position(|m| m.spouse == Some(captive));
        let since = taken_since(w, captive)
            .filter(|(_, by)| *by == site.id)
            .map(|(at, _)| at);
        let lives_there = spouse_at.is_some()
            || (since.is_some()
                && !died_unheard(w, captive)
                && !site.on_the_road(captive)
                && w.overworld
                    .away
                    .iter()
                    .any(|a| a.id == captive && a.caravan.is_none()));
        if lives_there {
            let n = members.len().max(1) as f32;
            let dear = members
                .iter()
                .filter_map(|m| w.overworld.away.iter().find(|a| a.id == *m))
                .map(|a| closeness(a, captive))
                .sum::<f32>()
                / n;
            let people = site.people as f32;
            // scaffold: forces how somebody who married in or was taken in weighs going with a party that came for them: going is how dear they are to them, less the harm a rescue would bring to the people they now live with (their numbers against the party's, people over people plus 8 a head); staying is a half and that harm.
            let harm = people / (people + 8.0 * n);
            let go = dear * (1.0 - harm);
            let stay = 0.5 + 0.5 * harm;
            if r.gen::<f32>() * (go + stay) < go {
                if let Some(st) = w.overworld.sites.iter_mut().find(|s| s.id == site.id) {
                    if let Some(mi) = spouse_at {
                        st.members[mi].spouse = None;
                    }
                    if !st.captives.iter().any(|(a, _)| *a == captive) {
                        // Theirs since they were taken, not since today: what people at home
                        // hold of the taking is still about this one.
                        st.captives.push((captive, since.unwrap_or(w.meta.tick)));
                    }
                    st.people = st.people.saturating_sub(1);
                }
                present = true;
            } else {
                saw_there(w, members, captive, site, true);
                return format!(
                    "at {}: found {} {}, who chose to stay",
                    site.name,
                    captive_name(w, captive),
                    if spouse_at.is_some() {
                        "married there"
                    } else {
                        "living there as one of them"
                    }
                );
            }
        }
    }
    if !present {
        // Arrival supplies actual negative knowledge; only members who carried the account
        // can update their own route record, not people who stayed home.
        for a in w
            .overworld
            .away
            .iter_mut()
            .filter(|a| members.contains(&a.id))
        {
            for account in a.accounts.iter_mut().filter(|a| a.of == Some(captive)) {
                if let Some(clue) = &mut account.capture {
                    if !clue.tried_sites.contains(&site.id) {
                        clue.tried_sites.push(site.id);
                    }
                }
            }
        }
        let told_dead = w
            .overworld
            .away
            .iter()
            .filter(|a| members.contains(&a.id))
            .flat_map(|a| a.accounts.iter())
            .filter(|x| x.of == Some(captive))
            .filter_map(|x| x.capture.as_ref())
            .any(|c| c.news <= -crate::mind::telling::BELIEVE);
        if told_dead && died_unheard(w, captive) {
            return format!(
                "at {}: heard that {} had died, and turned for home with word of it",
                site.name,
                captive_name(w, captive)
            );
        }
        return format!("at {}: the one they came for was not there", site.name);
    }
    saw_there(w, members, captive, site, false);
    let n = members.len().max(1) as f32;
    let away = |m: &AgentId| w.overworld.away.iter().find(|a| a.id == *m);
    let social = members
        .iter()
        .filter_map(away)
        .map(|a| a.skills.level(Skill::Social))
        .sum::<f32>()
        / n;
    let cautious = members
        .iter()
        .filter_map(away)
        .filter(|a| a.traits.has(Trait::Cautious))
        .count() as f32
        / n;
    // The day they arrive they watch from hiding: they count the people there and see the one
    // they came for. Then each way is weighed from what they now know: their numbers against
    // the place's, how dear the captive is to them, what they have to give, whether the
    // captive is loosely kept; the way is drawn by those weights, never the top one always (W1373-D).
    let people = site.people as f32;
    let host_need = site.shortage();
    let fed = f32::from(*rations > 0);
    let dear = members
        .iter()
        .filter_map(away)
        .map(|a| closeness(a, captive))
        .sum::<f32>()
        / n;
    let goods = *rations as f32 / (*rations as f32 + 2.0 * n);
    let bold = 1.0 - cautious;
    // scaffold: forces how a party's fear, looseness of keeping and boldness are made of their numbers against the place's (people + 8n, people + 3n, 10 a head) and how much dearness softens them, the same for every party.
    let fear = people / (people + 8.0 * n) * (1.0 - 0.5 * dear);
    let loose = 1.0 / (1.0 + people / (3.0 * n));
    let weights = [
        (
            0,
            goods
                * (0.3 + 0.7 * host_need)
                * (0.4 + 0.6 * (social / 10.0).min(1.0))
                * (0.5 + 0.5 * dear),
        ),
        (1, loose * dear * (0.3 + 0.7 * bold)),
        (
            2,
            bold * dear * dear * (n * 10.0 / (n * 10.0 + people)).powi(2),
        ),
        (3, fear * (1.0 - 0.5 * dear) + 0.1 * (1.0 - goods)),
    ];
    let total: f32 = weights.iter().map(|(_, x)| *x).sum();
    let mut left = r.gen::<f32>() * total;
    let mut way = 3;
    for (k, x) in weights {
        if left < x {
            way = k;
            break;
        }
        left -= x;
    }
    if way == 3 {
        // Counted the numbers, saw them alive, and turned for home with word.
        return format!(
            "at {}: watched, counted about {} there, saw {} alive, and turned for home with word of where",
            site.name,
            site.people,
            captive_name(w, captive)
        );
    }
    let p_talk =
        ((0.15 + 0.6 * host_need) * (0.3 + 0.7 * fed) * (0.6 + 0.4 * (social / 10.0).min(1.0)))
            .clamp(0.0, 0.9);
    let p_creep = (0.2 + 0.3 * cautious - 0.02 * people).clamp(0.05, 0.7);
    let p_fight = (0.6 * (n * 10.0) / (n * 10.0 + people)).clamp(0.02, 0.6);
    let (name, p) = match way {
        0 => ("spoke for them, with food to offer", p_talk),
        1 => ("crept in", p_creep),
        _ => ("fought their way in", p_fight),
    };
    if r.gen::<f32>() < p {
        // Freed: out of the host's keeping, home with the party.
        for s in w.overworld.sites.iter_mut() {
            s.captives.retain(|(a, _)| *a != captive);
        }
        for b in w.bands.iter_mut() {
            b.captives.retain(|a| *a != captive);
        }
        if way == 0 {
            *rations = rations.saturating_sub(members.len() as u32 * 2);
        }
        if !members.contains(&captive) {
            members.push(captive);
        }
        if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == captive) {
            a.caravan = Some(c.id);
        }
        format!(
            "at {}: {} and brought {} out",
            site.name,
            name,
            captive_name(w, captive)
        )
    } else {
        if way == 2 && !members.is_empty() {
            let who = members[r.gen_range(0..members.len())];
            hurt.push(who);
        }
        format!(
            "at {}: {} and could not get {} out",
            site.name,
            name,
            captive_name(w, captive)
        )
    }
}

/// W1373-E: what becomes of someone carried off, day by day, among the people who hold them.
/// A camp short of food feeds its own first, so the weak among the held go without; the one who
/// is hungry already, small or worn out is the first to sicken and die. A camp with food to
/// spare feeds them and little comes of it. What happens is a death like any other death away
/// from the territory: they are mourned in their absence by their own people, once those have
/// been told (`word_of_deaths`).
pub fn captive_life_daily(w: &mut World) {
    for si in 0..w.overworld.sites.len() {
        if !w.overworld.sites[si].captives.is_empty() {
            crate::camp_members::ensure(w, si);
        }
    }
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let held: Vec<(usize, AgentId)> = w
        .overworld
        .sites
        .iter()
        .enumerate()
        .flat_map(|(i, s)| s.kept().map(move |(a, _)| (i, a)))
        .collect();
    for (si, id) in held {
        let poor = w.overworld.sites[si].shortage();
        let Some(a) = w.overworld.away.iter().find(|a| a.id == id) else {
            continue;
        };
        let small = if a.is_child(tick) { 1.0 } else { 0.5 };
        let worn = (1.0 - a.needs.hunger) * 0.5 + (1.0 - a.needs.rest) * 0.5;
        // scaffold: forces how fast a held person sickens: the day's weight of the camp's want, their frailty and their wear, scaled by one fixed factor.
        let weight = poor * poor * (0.5 * small + 0.5 * worn) * 0.02;
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_SOCIAL,
                0x7E70,
                id.0 as u64,
                tick / TICKS_PER_DAY,
            ],
        );
        if crate::check::check(
            w,
            "captive_rescue.captive_life",
            None,
            &mut r,
            crate::check::Mode::Float32(weight.clamp(0.0, 1.0)),
        )
        .passed
        {
            // Their people saw it, so what they know now is that they died.
            for wd in w.overworld.sites[si]
                .word
                .iter_mut()
                .filter(|x| x.captive == id)
            {
                wd.dead = true;
            }
            dies_unheard(w, si, id, "illness among those who held them");
        }
    }
}

/// Somebody `si` carried off has died, there or on the road out of it. Nobody of theirs saw it, so
/// nothing changes at home yet: no grief, no rite, no end of a marriage, and whoever would go
/// after them still would.
fn dies_unheard(w: &mut World, si: usize, id: AgentId, cause: &str) {
    let since = taken_since(w, id).map_or(w.meta.tick, |(at, _)| at);
    for s in w.overworld.sites.iter_mut() {
        s.captives.retain(|(x, _)| *x != id);
    }
    for b in w.bands.iter_mut() {
        b.captives.retain(|x| *x != id);
    }
    w.overworld.sites[si]
        .unheard_dead
        .push((id, since, cause.to_string()));
}

/// Whether `who`, carried off, has died without any word of it at home yet.
pub fn died_unheard(w: &World, who: AgentId) -> bool {
    w.overworld
        .sites
        .iter()
        .any(|s| s.unheard_dead.iter().any(|(x, _, _)| *x == who))
}

/// Whoever was held at the place `site` and is home again (`i`, by the event `ev`) knows who had
/// died there: their people had all seen it, and a captive lives among them.
pub fn brings_word_of_deaths(w: &mut World, i: usize, site: u32, ev: crate::ids::EventId) {
    let tick = w.meta.tick;
    let Some(s) = w.overworld.site(site) else {
        return;
    };
    let (edge, people) = (s.edge, s.people);
    let died: Vec<(AgentId, u64)> = s
        .unheard_dead
        .iter()
        .filter(|(id, _, _)| s.word.iter().any(|x| x.captive == *id && x.dead))
        .map(|(id, since, _)| (*id, *since))
        .collect();
    let at = w.agents[i].pos;
    for (of, captured_at) in died {
        w.agents[i].accounts.push(crate::accounts::Account {
            death: ev,
            of: Some(of),
            at,
            said: crate::accounts::Said::Taken,
            teller: None,
            how: crate::accounts::How::Saw,
            heard: tick,
            capture: Some(crate::accounts::CaptureClue {
                captured_at,
                seen_members: Vec::new(),
                seen_count: people,
                direction: Some(edge),
                direct_direction: true,
                confidence: 1.0,
                tried_sites: Vec::new(),
                news: -1.0,
                wed: 0.0,
                news_at: tick,
                let_go: false,
            }),
        });
    }
}

/// Word that somebody carried off has died comes home when a person who is there has been told
/// and believes it, or saw it for themselves. From then on the death is on record and they are
/// mourned like anybody lost away from home. Word nobody brings leaves them missing.
pub fn word_of_deaths(w: &mut World) {
    if w.overworld.sites.iter().all(|s| s.unheard_dead.is_empty()) {
        return;
    }
    let known: Vec<(AgentId, String)> = w
        .overworld
        .sites
        .iter()
        .flat_map(|s| s.unheard_dead.iter())
        .filter(|(id, _, _)| {
            w.agents.iter().filter(|a| a.alive).any(|a| {
                a.accounts
                    .iter()
                    .filter(|x| x.of == Some(*id))
                    .filter_map(|x| x.capture.as_ref())
                    .any(|c| c.news <= -crate::mind::telling::BELIEVE)
            })
        })
        .map(|(id, _, cause)| (*id, cause.clone()))
        .collect();
    for (id, cause) in known {
        for s in w.overworld.sites.iter_mut() {
            s.unheard_dead.retain(|(x, _, _)| *x != id);
        }
        if let Some(ix) = w.overworld.away.iter().position(|a| a.id == id) {
            let a = w.overworld.away.remove(ix);
            w.agents.push(a);
            crate::systems::life::die_away(w, id, cause);
        }
    }
}

/// W1373-F: someone held weighs slipping away, each morning, from their own state: well fed and
/// rested, early in their keeping, not tied there by their own children or partner, bold, in a
/// place not closely guarded; a child almost never. The try is then weighed against the road:
/// their strength, whether the way is known, the days to walk and the guard behind them. Caught,
/// they go on held, worse for it; lost, they die on the road; got through, they come home as
/// themselves with first-hand word of the place and of who else is held, distrusted at first,
/// as anyone back from long away.
pub fn slip_away_daily(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let held: Vec<(usize, AgentId, u64)> = w
        .overworld
        .sites
        .iter()
        .enumerate()
        .flat_map(|(i, s)| s.kept().map(move |(a, t)| (i, a, t)))
        .collect();
    // A camp that is watching closely tires of it as there are fewer left to watch.
    for s in w.overworld.sites.iter_mut() {
        let others = s.kept().count() as f32;
        s.watch *= others / (others + 1.0);
    }
    for (si, id, since) in held {
        let Some(a) = w.overworld.away.iter().find(|a| a.id == id) else {
            continue;
        };
        let s = &w.overworld.sites[si];
        let ties = a
            .children
            .iter()
            .chain(a.partner.iter())
            .filter(|k| s.kept().any(|(x, _)| x == **k))
            .count() as f32;
        let weeks = tick.saturating_sub(since) as f32 / (7 * TICKS_PER_DAY) as f32;
        let fit = a.needs.hunger * a.needs.rest;
        let guard = s.people as f32 / (s.people as f32 + 10.0);
        let watched = 1.0 + s.watch;
        // scaffold: forces how a held person weighs slipping away and the road: a child counts a tenth, a way nobody of theirs has been along 0.6, the guard is the camp's head count against ten more, the days to walk count against ten, and one fixed factor of a twentieth a morning scales the wish into a day's weight.
        let child = if a.is_child(tick) { 0.1 } else { 1.0 };
        let bold = if a.traits.has(Trait::Cautious) {
            0.5
        } else {
            1.0
        };
        let try_weight =
            fit * (1.0 / (1.0 + weeks)) * (1.0 / (1.0 + 2.0 * ties)) * bold * (1.0 - guard)
                / watched
                * child
                * 0.05;
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_SOCIAL,
                0x7E71,
                id.0 as u64,
                tick / TICKS_PER_DAY,
            ],
        );
        if !crate::check::check(
            w,
            "captive_rescue.slip_away.try",
            None,
            &mut r,
            crate::check::Mode::Float32(try_weight.clamp(0.0, 1.0)),
        )
        .passed
        {
            continue;
        }
        // They set out: on the road for the days it takes to walk home, and what comes of it is
        // known only when they arrive or fall.
        let arrives = tick + s.days.max(1) as u64 * TICKS_PER_DAY;
        w.overworld.sites[si].runners.push((id, arrives));
    }
    arrive_runners(w);
}

/// W1373-F: those who set out and have walked the days to their home come to it: through, caught
/// or lost, by their strength, whether the way is known, the guard and the days.
fn arrive_runners(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let due: Vec<(usize, AgentId)> = w
        .overworld
        .sites
        .iter()
        .enumerate()
        .flat_map(|(i, s)| {
            s.runners
                .iter()
                .filter(move |(_, t)| *t <= tick)
                .map(move |(a, _)| (i, *a))
        })
        .collect();
    for (si, id) in due {
        w.overworld.sites[si].runners.retain(|(x, _)| *x != id);
        let Some(a) = w.overworld.away.iter().find(|a| a.id == id) else {
            continue;
        };
        // With no way in to a home today they wait on the road, as somebody let go does
        // (siege.rs, #2002), and are not back in the camp for it.
        if way_home(w, si, a.community).is_none() {
            w.overworld.sites[si]
                .runners
                .push((id, tick + TICKS_PER_DAY));
            continue;
        }
        let s = &w.overworld.sites[si];
        let fit = a.needs.hunger * a.needs.rest;
        let guard = s.people as f32 / (s.people as f32 + 10.0);
        let way_known = a.community.is_some_and(|c| s.known_by.contains(&c));
        let get_through = fit * if way_known { 1.0 } else { 0.6 } * (1.0 - guard)
            / (1.0 + s.days as f32 / 10.0)
            / (1.0 + s.watch);
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_SOCIAL,
                0x7E73,
                id.0 as u64,
                tick / TICKS_PER_DAY,
            ],
        );
        let through = crate::check::check(
            w,
            "captive_rescue.slip_away.through",
            None,
            &mut r,
            crate::check::Mode::Float32(get_through.clamp(0.0, 1.0)),
        )
        .passed;
        if through {
            // The camp has lost somebody: the more hands it has, the harder it reacts.
            let hands = w.overworld.sites[si].people as f32;
            w.overworld.sites[si].watch += hands / (hands + 5.0);
            come_home(w, si, id);
            continue;
        }
        // Not through: the road took them if they were worn, else they were caught.
        let lost = crate::check::check(
            w,
            "captive_rescue.slip_away.lost",
            None,
            &mut r,
            crate::check::Mode::Float32((1.0 - fit).clamp(0.0, 1.0)),
        )
        .passed;
        if lost {
            dies_unheard(w, si, id, "lost on the road");
        } else if let Some(a) = w.overworld.away.iter_mut().find(|a| a.id == id) {
            // Caught: held on, the worse for it.
            a.needs.hunger *= fit.max(0.1);
            a.needs.rest *= fit.max(0.1);
        }
    }
}

/// The home somebody held at `si` would walk to, and the edge tile they would come in by.
fn way_home(
    w: &World,
    si: usize,
    own: Option<CommunityId>,
) -> Option<(CommunityId, crate::ids::TilePos, crate::ids::TilePos)> {
    let edge = w.overworld.sites[si].edge;
    own.and_then(|cid| w.communities.iter().find(|c| c.id == cid && !c.dissolved))
        .or_else(|| w.communities.iter().find(|c| !c.dissolved))
        .map(|c| (c.id, c.home))
        .and_then(|(cid, home)| edge_tile(w, edge, home).map(|e| (cid, home, e)))
}

/// A held person who got through arrives at the edge nearest the place they were held,
/// distrusted by those who knew them (return is not trust), holding first-hand accounts of the
/// place, of those still held there, seen alive, and of those who died there.
fn come_home(w: &mut World, si: usize, who: AgentId) {
    let tick = w.meta.tick;
    let s = w.overworld.sites[si].clone();
    let Some(ix) = w.overworld.away.iter().position(|a| a.id == who) else {
        return;
    };
    let Some((cid, home, edge)) = way_home(w, si, w.overworld.away[ix].community) else {
        return;
    };
    for st in w.overworld.sites.iter_mut() {
        st.captives.retain(|(x, _)| *x != who);
    }
    for b in w.bands.iter_mut() {
        b.captives.retain(|x| *x != who);
    }
    if let Some(st) = w.overworld.sites.get_mut(si) {
        if !st.known_by.contains(&cid) {
            st.known_by.push(cid);
        }
    }
    let mut a = w.overworld.away.remove(ix);
    a.caravan = None;
    a.pos = edge;
    a.from = edge;
    a.path.clear();
    a.activity = Activity::Idle;
    a.activity_ticks = 0;
    let worn = 1.0 - a.needs.hunger * a.needs.rest;
    let held_weeks = s
        .captives
        .iter()
        .find(|(x, _)| *x == who)
        .map_or(0.0, |(_, t)| {
            tick.saturating_sub(*t) as f32 / (7 * TICKS_PER_DAY) as f32
        });
    let kin_left = a
        .children
        .iter()
        .chain(a.partner.iter())
        .filter(|k| s.captives.iter().any(|(x, _)| x == *k))
        .count() as f32;
    a.needs.hunger = a.needs.hunger.min(0.4);
    a.home_from_road = tick;
    let still: Vec<(AgentId, u64)> = s
        .captives
        .iter()
        .copied()
        .filter(|(x, _)| *x != who)
        .collect();
    w.agents.push(a);
    let i = w.agents.len() - 1;
    crate::siege::go(w, i, home);
    let ev = w.events.push(
        tick,
        Some(edge),
        Severity::Major,
        EventKind::Returned {
            agent: who,
            site: s.name.clone(),
        },
    );
    // Keeping leaves its mark, within the cap the record keeps: the longer and the worse, the
    // warier and more reserved; getting out alone makes them lean on themselves; kin left behind
    // quiets them.
    let long = held_weeks / (held_weeks + 4.0);
    let cause = Some(ev);
    let drifts = [
        (
            crate::mind::core_shift::Axis::Caution,
            0.06 * long * (0.5 + worn),
        ),
        (crate::mind::core_shift::Axis::Warmth, -0.04 * long * worn),
        (crate::mind::core_shift::Axis::Independence, 0.04 * long),
        (crate::mind::core_shift::Axis::Sociability, -0.03 * kin_left),
    ];
    for (axis, delta) in drifts {
        crate::mind::core_shift::drift(w, i, axis, delta, cause);
    }
    // What they saw first-hand: where the place lies and those still held, alive when last seen.
    for (other, held_since) in still {
        w.agents[i].accounts.push(crate::accounts::Account {
            death: ev,
            of: Some(other),
            at: edge,
            said: crate::accounts::Said::Taken,
            teller: None,
            how: crate::accounts::How::Saw,
            heard: tick,
            capture: Some(crate::accounts::CaptureClue {
                captured_at: held_since,
                seen_members: Vec::new(),
                seen_count: s.people,
                direction: Some(s.edge),
                direct_direction: true,
                confidence: 1.0,
                tried_sites: Vec::new(),
                news: 1.0,
                wed: 0.0,
                news_at: tick,
                let_go: false,
            }),
        });
    }
    brings_word_of_deaths(w, i, s.id, ev);
    // Not trusted: those who knew them hold them lower at first, as for any exile come back.
    for m in w.agents.iter_mut().filter(|m| {
        m.alive
            && m.id != who
            && m.species == crate::agents::Species::Person
            && m.relationships.contains_key(&who)
    }) {
        let op = m.opinion_of(who);
        let cap = if op > crate::systems::society::LOVE_ENOUGH {
            crate::systems::society::RETURNED_LOVED
        } else {
            crate::systems::society::RETURNED_DOUBT
        };
        if op > cap {
            m.relationships.entry(who).or_default().opinion = cap;
        }
    }
}

/// W1373-G: held long enough, fed, in a camp short of hands, a person is slowly taken in: each
/// morning the weight of it grows with the weeks they have been there, the camp's food and its
/// want of hands; a child is taken in sooner than a grown person, and the one who stays bold
/// and defiant later than the one who has made their peace. Taken in, they leave the held roll
/// and count among the place's people. They are not freed and not dead: their own people still
/// hold what they knew of them, and will weigh word of it as of anyone held.
pub fn taken_in_daily(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let held: Vec<(usize, AgentId, u64)> = w
        .overworld
        .sites
        .iter()
        .enumerate()
        .flat_map(|(i, s)| s.kept().map(move |(a, t)| (i, a, t)))
        .collect();
    for (si, id, since) in held {
        let Some(a) = w.overworld.away.iter().find(|a| a.id == id) else {
            continue;
        };
        let s = &w.overworld.sites[si];
        let weeks = tick.saturating_sub(since) as f32 / (7 * TICKS_PER_DAY) as f32;
        let time = weeks / (1.0 + weeks);
        let fed = 1.0 - s.shortage();
        // scaffold: forces how a held person is taken in: a child counts two and a half times a grown person and a bold one half, the want of hands is ten against the head count, and a fixed factor of a twentieth a morning scales it into a day's weight.
        let want = 1.0 / (1.0 + s.people as f32 / 10.0);
        let young = if a.is_child(tick) { 1.0 } else { 0.4 };
        let peace = if a.traits.has(Trait::Cautious) {
            1.0
        } else {
            0.5
        };
        let weight = time * fed * want * young * peace * 0.05;
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_SOCIAL,
                0x7E72,
                id.0 as u64,
                tick / TICKS_PER_DAY,
            ],
        );
        if !crate::check::check(
            w,
            "captive_rescue.taken_in",
            None,
            &mut r,
            crate::check::Mode::Float32(weight.clamp(0.0, 1.0)),
        )
        .passed
        {
            continue;
        }
        let name = w.overworld.sites[si].name.clone();
        for st in w.overworld.sites.iter_mut() {
            st.captives.retain(|(x, _)| *x != id);
        }
        for b in w.bands.iter_mut() {
            b.captives.retain(|x| *x != id);
        }
        w.overworld.sites[si].people += 1;
        w.events.push(
            tick,
            None,
            Severity::Major,
            EventKind::BecameTheirOwn {
                agent: id,
                site: name,
            },
        );
    }
}

fn captive_name(w: &World, id: AgentId) -> String {
    w.overworld
        .away
        .iter()
        .chain(w.agents.iter())
        .find(|a| a.id == id)
        .map_or_else(|| "them".to_string(), |a| a.name.clone())
}

/// W1373-B: what one place knows of a carrying-off passes to a place it deals with: the more
/// they have dealt lately, the likelier. A place whose own people did it needs no telling.
pub fn pass_word(w: &mut World, from: usize, to: usize) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let (from_id, to_id) = (w.overworld.sites[from].id, w.overworld.sites[to].id);
    let words = w.overworld.sites[from].word.clone();
    for word in words {
        // What they hold of it already: nothing new to hear unless this is of a later taking, or
        // of what became of them since.
        let held = w.overworld.sites[to]
            .word
            .iter()
            .position(|x| x.captive == word.captive);
        if word.by == to_id
            || held.is_some_and(|k| {
                let had = &w.overworld.sites[to].word[k];
                had.at > word.at
                    || (had.at == word.at && had.dead >= word.dead && had.wed >= word.wed)
            })
        {
            continue;
        }
        let dealt = w.overworld.sites[to]
            .exchanges
            .iter()
            .filter(|e| e.with == from_id)
            .count() as f32;
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_SOCIAL,
                0x7E60,
                word.captive.0 as u64,
                from_id as u64,
                to_id as u64,
                tick,
            ],
        );
        if crate::check::check(
            w,
            "captive_rescue.pass_word",
            None,
            &mut r,
            crate::check::Mode::Float32(dealt / (dealt + 1.0)),
        )
        .passed
        {
            let told = crate::expedition::RaidWord {
                told_by: Some(from_id),
                ..word
            };
            match held.map(|k| &mut w.overworld.sites[to].word[k]) {
                Some(had) if had.at == told.at => {
                    had.dead |= told.dead;
                    had.wed |= told.wed;
                }
                Some(had) => *had = told,
                None => w.overworld.sites[to].word.push(told),
            }
        }
    }
}

/// Whether `who`, carried off at `since`, has come home after it.
fn home_since(w: &World, who: AgentId, since: u64) -> bool {
    w.agents.iter().any(|a| a.id == who && a.alive)
        || w.overworld
            .away
            .iter()
            .chain(w.agents.iter())
            .any(|a| a.id == who && a.home_from_road > since)
}

fn opposite(e: crate::expedition::Edge) -> crate::expedition::Edge {
    use crate::expedition::Edge;
    match e {
        Edge::North => Edge::South,
        Edge::South => Edge::North,
        Edge::East => Edge::West,
        Edge::West => Edge::East,
    }
}

/// A party of the territory reaches a place that is not where they are held: whoever holds the
/// captive dear and holds an account of it asks what the people there know (W1373-B). A place
/// knows only what its own people did or were told. Each says or withholds by its own ties: to
/// the asker's people (past dealings), to the raiders (dealings with them), and what the party
/// offers and how dear the captive is to the asker; a place the territory has wronged and that
/// owes it little may point the wrong way, and the asker cannot tell. A way given by two
/// places that agree is believed more; one that differs from word already held is doubted.
pub fn ask_at(
    w: &mut World,
    c: &Caravan,
    site: &crate::expedition::Site,
    members: &[AgentId],
    rations: &mut u32,
) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let Some(si) = w.overworld.sites.iter().position(|s| s.id == site.id) else {
        return;
    };
    let words = w.overworld.sites[si].word.clone();
    for word in words {
        // A death their own people have mourned already is nothing to ask after.
        if word.dead && w.agents.iter().any(|a| a.id == word.captive && !a.alive) {
            continue;
        }
        // Those who hold somebody don't speak of it. Once the one they held has died there is
        // nothing left to keep back but the telling itself, and they can show where they lie.
        let own = word.by == site.id;
        if own && !word.dead {
            continue;
        }
        let Some(raiders) = w.overworld.site(word.by).cloned() else {
            continue;
        };
        let asker = members
            .iter()
            .filter_map(|m| {
                let p = w
                    .overworld
                    .away
                    .iter()
                    .chain(w.agents.iter())
                    .find(|a| a.id == *m)?;
                // They ask while the one taken has not come home that they know of, whatever has
                // become of them where they were held.
                let knows = p.accounts.iter().any(|a| {
                    a.of == Some(word.captive)
                        && a.capture
                            .as_ref()
                            .is_some_and(|c| !home_since(w, word.captive, c.captured_at))
                });
                let dear = closeness(p, word.captive);
                (knows && dear > 0.0).then_some((dear, p.id))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.cmp(&a.1)));
        let Some((dear, asker)) = asker else {
            continue;
        };
        let s = &w.overworld.sites[si];
        let dealt = |n: usize| n as f32 / (n as f32 + 2.0);
        let to_us = dealt(
            s.trades
                .iter()
                .filter(|t| t.community == c.community)
                .count(),
        );
        let to_them = dealt(s.exchanges.iter().filter(|e| e.with == word.by).count());
        // They offer a share of what they carry and keep the rest for the road home: never the
        // meal a head a day that the walk back takes.
        // scaffold: forces the share offered to be half of the meals carried, whoever carries them.
        let gift =
            (*rations / 2).min(rations.saturating_sub(members.len() as u32 * site.days.max(1)));
        let per_head = gift as f32 / members.len().max(1) as f32;
        let offer = per_head / (per_head + 2.0);
        // scaffold: forces how much a gift and the pleading of the asker weigh against a dealing, 0.3 and 0.2, and a 0.2 reluctance to say anything, for every place alike.
        let for_telling = to_us + 0.3 * offer + 0.2 * dear;
        let tell = for_telling / (for_telling + to_them + 0.2);
        let rival = (s.grudge as f32 / crate::threat::GRUDGE_HOST as f32).min(1.0) * (1.0 - to_us);
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_SOCIAL,
                0x7E61,
                asker.0 as u64,
                word.captive.0 as u64,
                site.id as u64,
                tick,
            ],
        );
        if !crate::check::check(
            w,
            "captive_rescue.ask_at",
            None,
            &mut r,
            crate::check::Mode::Float32(tell),
        )
        .passed
        {
            continue;
        }
        // Word for a gift: told, the meals are handed over and stay with the place.
        *rations -= gift;
        w.overworld.sites[si].food += gift as f32;
        let lie = crate::check::check(
            w,
            "captive_rescue.ask_at.rival",
            None,
            &mut r,
            crate::check::Mode::Float32(rival),
        )
        .passed;
        let edge = if lie {
            opposite(raiders.edge)
        } else {
            raiders.edge
        };
        // scaffold: forces how much a way is believed from one place, 0.4 plus 0.5 of how well they deal with us, and a second-hand telling to count at 0.8, whatever the asker thinks of them.
        let said = (0.4 + 0.5 * to_us) * if word.told_by.is_some() { 0.8 } else { 1.0 };
        let Some(p) = w
            .overworld
            .away
            .iter_mut()
            .chain(w.agents.iter_mut())
            .find(|a| a.id == asker)
        else {
            continue;
        };
        for acc in p.accounts.iter_mut().filter(|a| a.of == Some(word.captive)) {
            let Some(clue) = acc.capture.as_mut() else {
                continue;
            };
            if own {
                // They have seen the grave: it stands over whatever they had been told.
                clue.news = -1.0;
                clue.news_at = tick;
                continue;
            }
            // What they are told of whether the captive lives, believed as far as the way is.
            let told = if word.dead { -said } else { said };
            clue.hear(told, if word.wed { said } else { 0.0 }, tick);
            match clue.direction {
                None => {
                    clue.direction = Some(edge);
                    clue.confidence = said;
                }
                Some(d) if d == edge => {
                    // Separate tellers who agree.
                    clue.confidence = 1.0 - (1.0 - clue.confidence) * (1.0 - said);
                }
                Some(_) if !clue.direct_direction => {
                    // Word that differs from word already held: both are doubted.
                    // scaffold: forces a differing word to cut belief to 0.6 of what it was.
                    clue.confidence *= 0.6;
                }
                Some(_) => {}
            }
        }
    }
}

/// Neither the held person nor the member of the camp marries before this age, in years: a floor
/// meant to stay, whatever the weights below become.
const WED_FROM: u64 = 18;

/// W1373-K: a grown person held long enough may marry an unwed member of the camp. They weigh
/// the weeks held, a husband or wife at home or held too, kin held with them, how bold they are;
/// the camp weighs its want of hands and the member's own temper. They are then no longer held.
pub fn married_in_daily(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let held: Vec<(usize, AgentId, u64)> = w
        .overworld
        .sites
        .iter()
        .enumerate()
        .flat_map(|(i, s)| s.kept().map(move |(a, t)| (i, a, t)))
        .collect();
    for (si, id, since) in held {
        let Some(a) = w.overworld.away.iter().find(|a| a.id == id) else {
            continue;
        };
        if a.is_child(tick) || a.age_years(tick) < WED_FROM {
            continue;
        }
        // A husband or wife holds them back wherever they are: at home, or held too.
        let married = a.partner.is_some();
        let kin_held = a
            .children
            .iter()
            .filter(|k| w.overworld.sites[si].kept().any(|(x, _)| x == **k))
            .count() as f32;
        let bold = if a.traits.has(Trait::Cautious) {
            0.6
        } else {
            1.0
        };
        let weeks = tick.saturating_sub(since) as f32 / (7 * TICKS_PER_DAY) as f32;
        let time = weeks / (1.0 + weeks);
        let fit = a.needs.hunger * a.needs.rest;
        crate::camp_members::ensure(w, si);
        let s = &w.overworld.sites[si];
        let Some(mi) = s
            .members
            .iter()
            .position(|m| m.spouse.is_none() && u64::from(m.age) >= WED_FROM)
        else {
            continue;
        };
        let m = &s.members[mi];
        // scaffold: forces how a held person weighs marrying in: a husband or wife counts a fifth, each child held with them draws half as much again, the camp's want of hands is ten against its head count, and one fixed factor of a tenth a morning scales it into a day's weight.
        let loyal = if married { 0.2 } else { 1.0 };
        let want = 1.0 / (1.0 + s.people as f32 / 10.0);
        let kind = 1.0 - m.temper * 0.5;
        let weight =
            time * loyal * (1.0 + 0.5 * kin_held) * want * kind * bold * (1.0 - fit * 0.5) * 0.1;
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_SOCIAL,
                0x7E75,
                id.0 as u64,
                tick / TICKS_PER_DAY,
            ],
        );
        if !crate::check::check(
            w,
            "captive_rescue.married_in",
            None,
            &mut r,
            crate::check::Mode::Float32(weight.clamp(0.0, 1.0)),
        )
        .passed
        {
            continue;
        }
        let name = w.overworld.sites[si].name.clone();
        w.overworld.sites[si].members[mi].spouse = Some(id);
        // Their own people know it: what they are asked, they tell.
        for wd in w.overworld.sites[si]
            .word
            .iter_mut()
            .filter(|x| x.captive == id)
        {
            wd.wed = true;
        }
        for st in w.overworld.sites.iter_mut() {
            st.captives.retain(|(x, _)| *x != id);
        }
        for b in w.bands.iter_mut() {
            b.captives.retain(|x| *x != id);
        }
        w.overworld.sites[si].people += 1;
        w.events.push(
            tick,
            None,
            Severity::Major,
            EventKind::MarriedIn {
                agent: id,
                site: name,
            },
        );
    }
}

/// W1373-P: each person who holds an account of somebody carried off, still alive, weighs
/// letting go of the hope of having them back: the less they hope, the less close they are,
/// the more they are worn, the likelier. It is their own act; another's giving up does not
/// make it for them (the talk of W1342 may ease or sore them). Once a day.
pub fn let_go_daily(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    for i in 0..w.agents.len() {
        let id = w.agents[i].id;
        let targets: Vec<(usize, AgentId)> = w.agents[i]
            .accounts
            .iter()
            .enumerate()
            .filter(|(_, x)| x.said == crate::accounts::Said::Taken)
            .filter(|(_, x)| x.capture.as_ref().is_some_and(|c| !c.let_go))
            .filter_map(|(k, x)| x.of.map(|o| (k, o)))
            .collect();
        for (k, of) in targets {
            if taken_since(w, of).is_none() {
                continue;
            }
            let a = &w.agents[i];
            let hope = crate::accounts::hope_of(a, &a.accounts[k], of, tick);
            let close = closeness(a, of);
            let worn = a.stress.clamp(0.0, 1.0);
            // scaffold: forces how somebody weighs letting go of hope of somebody carried off: how little they hope times how little close they are, widened by a third of how worn they are, and one fixed factor of a twentieth a morning scales it into a day's weight.
            let weight = (1.0 - hope) * (1.0 - 0.7 * close) * (1.0 + worn / 3.0) * 0.05;
            let mut r = stream(
                seed,
                &[
                    purpose::AGENT_SOCIAL,
                    0x7E76,
                    id.0 as u64,
                    of.0 as u64,
                    tick / TICKS_PER_DAY,
                ],
            );
            if crate::check::check(
                w,
                "captive_rescue.let_go",
                None,
                &mut r,
                crate::check::Mode::Float32(weight.clamp(0.0, 1.0)),
            )
            .passed
            {
                if let Some(c) = w.agents[i].accounts[k].capture.as_mut() {
                    c.let_go = true;
                }
            }
        }
    }
}
