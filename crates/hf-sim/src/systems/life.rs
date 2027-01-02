//! The arc of a life: pairing, births, growing up, aging, and death (old age or starvation).
//! Runs daily at 05:00 per person (striped), with the starvation clock kept per tick stripe.

use rand::Rng;

use crate::agents::{LifeStage, Species};
use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, ItemId};
use crate::mind::{Activity, MemKind, Subject};
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

pub fn step(w: &mut World) {
    // scaffold: forces run pairing and births at 05:00.
    let tick = w.meta.tick;
    starvation(w);
    crate::families::step(w);
    crate::development::step(w);
    crate::archives::step(w);
    thirst(w);
    if tick % TICKS_PER_DAY != TICKS_PER_HOUR * 5 {
        return;
    }
    pairing(w);
    births(w);
    aging(w);
    clothes(w);
}

/// Clothes wear a little every day. Someone in rags remembers where to find
/// a replacement and must go there before putting it on.
/// A set with a story (legend.rs) is not used up when it is put on: it is worn (held by its
/// wearer, `ItemPlace::Held`), wears as they do, and is kept as rags while there is nothing to
/// replace it. It ends when a new set replaces it, and the feed says what it was.
/// A sound set left to someone by their dead partner or parent (OST-383) is put on when they are
/// beside it, even if their own is sound too, and their own is set down there; but someone already
/// in such a keepsake keeps it on until it is rags. In rags, they take a set left to them from
/// afar only when there is no other.
fn clothes(w: &mut World) {
    use crate::items::{ItemKind, ItemPlace};
    use crate::work::DesignationKind;
    let tick = w.meta.tick;
    let n = w.agents.len();
    let worn_by = |w: &World, who: AgentId| {
        w.items
            .iter()
            .position(|it| it.kind == ItemKind::Clothes && it.place == ItemPlace::Held(who))
    };
    // A day's wear for everyone, and an heir beside a set left to them puts it on, before
    // anyone goes looking for clothes: someone in rags earlier in the list does not get it first.
    for i in 0..n {
        if !w.agents[i].alive || w.agents[i].species != Species::Person {
            continue;
        }
        let who = w.agents[i].id;
        w.agents[i].clothes_wear = (w.agents[i].clothes_wear - 0.01).max(0.0);
        let worn = worn_by(w, who);
        if let Some(s) = worn.and_then(|ix| w.items[ix].story.as_mut()) {
            s.wear = w.agents[i].clothes_wear;
        }
        // Someone already in a keepsake keeps it on until it is rags.
        let in_keepsake = w.agents[i].clothes_wear > 0.25
            && worn
                .and_then(|ix| w.items[ix].story.as_ref())
                .is_some_and(|s| s.keepsake_of.is_some());
        if in_keepsake {
            continue;
        }
        let pos = w.agents[i].pos;
        // Not rags, which the next morning would replace, nor a set under a lease (#177).
        let left = w.items.iter().find_map(|it| match it.place {
            ItemPlace::Ground(p)
                if p.dist(pos) <= 1
                    && crate::legend::clothes_left_to(it, who)
                    && it.story.as_ref().is_some_and(|s| s.wear > 0.25)
                    && w.reservations
                        .is_free_for(crate::work::ResKey::Item(it.id), who) =>
            {
                Some((it.id, p))
            }
            _ => None,
        });
        if let Some((id, p)) = left {
            if let Some(ix) = worn {
                w.items[ix].place = ItemPlace::Ground(p);
            }
            put_on(w, i, id);
        }
    }
    // Leave a request and its walk (including its leases) alone while its owner is here,
    // still in rags and the set is still theirs to take, even if they paused to eat or sleep.
    for i in 0..w.designations.len() {
        if !w.designations[i].done && matches!(w.designations[i].kind, DesignationKind::TakeUp(_)) {
            let keep = take_up_still_valid(w, &w.designations[i]);
            w.designations[i].done = !keep;
        }
    }
    // A change of clothes that finished or failed at this tick is not posted again today.
    let settled: std::collections::BTreeSet<AgentId> = w
        .events
        .pending
        .iter()
        .filter(|e| e.tick == tick)
        .filter_map(|e| match &e.kind {
            EventKind::NewClothes { agent, .. } | EventKind::PlanFailed { agent, .. } => {
                Some(*agent)
            }
            _ => None,
        })
        .collect();
    for i in 0..n {
        let a = &w.agents[i];
        if !a.alive
            || a.species != Species::Person
            || a.clothes_wear > 0.25
            || a.leaving
            || a.caravan.is_some()
            || a.journey.is_some()
        {
            continue;
        }
        let who = a.id;
        if settled.contains(&who)
            || w.designations.iter().any(|d| {
                !d.done && d.owner == Some(who) && matches!(d.kind, DesignationKind::TakeUp(_))
            })
        {
            continue;
        }
        let community = a.community;
        let home = community
            .and_then(|c| w.communities.iter().find(|x| x.id == c).map(|x| x.home))
            .unwrap_or(w.meta.founding_site);
        let set = w
            .items
            .iter()
            .filter(|it| {
                wearable(it)
                    && w.reservations
                        .is_free_for(crate::work::ResKey::Item(it.id), who)
            })
            .filter_map(|it| {
                // An item can be underfoot or somewhere they remember. The
                // remembered location can be wrong, even on another floor.
                let at = if it.place == ItemPlace::Ground(a.pos) {
                    a.pos
                } else {
                    a.knowledge.get(crate::mind::Known::Item(it.id))?.pos
                };
                (at.dist(home) <= 45).then_some((it, at))
            })
            // An heir away from their keepsake prefers any other sound set.
            .max_by(|(a, _), (b, _)| {
                let other = |it| !crate::legend::clothes_left_to(it, who);
                other(*a).cmp(&other(*b)).then_with(|| {
                    a.quality
                        .partial_cmp(&b.quality)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            })
            .map(|(it, at)| (it.id, at));
        let Some((id, at)) = set else { continue };
        let mut d = super::settlement::make(w, DesignationKind::TakeUp(id), at, 5);
        d.owner = Some(who);
        d.community = community;
        w.designations.push(d);
    }
}

fn wearable(it: &crate::items::Item) -> bool {
    it.kind == crate::items::ItemKind::Clothes
        && it.count > 0
        && matches!(it.place, crate::items::ItemPlace::Ground(_))
        // A stored story keeps its real wear. Do not put on rags that
        // cold_step treats as unclothed (#467).
        && (it.count != 1 || it.story.as_ref().is_none_or(|s| s.wear > 0.2))
}

/// A personal clothes request stays open while its owner is alive, present and still in rags,
/// and the set is still on the ground, wearable and not leased to someone else.
pub(crate) fn take_up_still_valid(w: &World, d: &crate::work::Designation) -> bool {
    use crate::work::{DesignationKind, ResKey};
    let (Some(who), DesignationKind::TakeUp(id)) = (d.owner, d.kind) else {
        return false;
    };
    let Some(a) = w.agents.iter().find(|a| a.id == who) else {
        return false;
    };
    a.alive
        && a.species == Species::Person
        && !a.leaving
        && a.caravan.is_none()
        && a.journey.is_none()
        && a.community == d.community
        && a.clothes_wear <= 0.25
        && w.items.iter().any(|it| {
            it.id == id && wearable(it) && w.reservations.is_free_for(ResKey::Item(id), who)
        })
}

/// Exchange only after reaching the set. A stale sighting must never cost
/// someone the clothes already on their back.
pub(super) fn change_clothes(w: &mut World, i: usize, id: ItemId) -> bool {
    use crate::items::{ItemKind, ItemPlace};
    let a = &w.agents[i];
    let who = a.id;
    let tick = w.meta.tick;
    let Some(it) = w.items.iter().find(|it| it.id == id) else {
        return false;
    };
    if !a.alive
        || a.species != Species::Person
        || a.clothes_wear > 0.25
        || !wearable(it)
        || it.place != ItemPlace::Ground(a.pos)
    {
        return false;
    }
    let q = it.quality;
    let worn = w
        .items
        .iter()
        .position(|it| it.kind == ItemKind::Clothes && it.place == ItemPlace::Held(who));
    // The set they wore, if it had a story, is worn through: what it was, for the feed.
    let mut old = None;
    if let Some(ix) = worn {
        let it = w.items[ix].clone();
        let s = it.story.clone().unwrap_or_default();
        w.consume_item(it.id, 1, "worn out");
        if s.cherished || s.name.is_some() {
            crate::legend::lost_treasure(w, i, &s);
        }
        old = Some((crate::legend::worn_through(w, &it, &s), s));
    }
    put_on(w, i, id);
    let notable = old
        .as_ref()
        .is_some_and(|(_, s)| s.cherished || s.name.is_some() || !s.origin.is_empty());
    let (what, history) = old.map(|(x, _)| x).unwrap_or_default();
    w.events.push(
        tick,
        Some(w.agents[i].pos),
        if notable {
            Severity::Notable
        } else {
            Severity::Minor
        },
        EventKind::NewClothes {
            agent: who,
            tier: crate::items::ItemKind::tier(q),
            worn_through: what,
            history,
        },
    );
    true
}

/// Person `i` puts on set `id`: one with a story is kept on them, one without is used up.
fn put_on(w: &mut World, i: usize, id: ItemId) {
    use crate::items::ItemPlace;
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let Some(ix) = w.items.iter().position(|it| it.id == id) else {
        return;
    };
    let q = w.items[ix].quality;
    let material = w.items[ix].material;
    // Leather and fur keep the cold out better than woven cloth (C34).
    let furred = w.grid.materials.get(material).kind == crate::world::material::MaterialKind::Hide;
    // Clothes dyed at the loom wear their dye's colour (#286).
    let dyed = dyed_colour(material);
    let wear = if w.items[ix].story.is_some() && w.items[ix].count == 1 {
        let name = w.agents[i].name.clone();
        let it = &mut w.items[ix];
        it.place = ItemPlace::Held(who);
        let s = it.story.as_mut().unwrap();
        if s.owners.last().map(|o| o.0) != Some(who) {
            s.owners.push((who, name, tick));
            s.keeper_uses = 0;
            s.cherished = false;
            s.keepsake_of = None;
        }
        s.wear.clamp(0.0, 1.0)
    } else {
        w.consume_item(id, 1, "worn");
        1.0
    };
    let a = &mut w.agents[i];
    a.clothes_wear = wear;
    a.furred = furred;
    // In u32: as a u8 add this overflowed for ids from 245 (#161).
    a.appearance.clothing_colour = dyed.unwrap_or((((q * 11.0) as u32 + a.id.0) % 12) as u8);
}

/// How many ticks at empty kill this person. Constitution differs: the frail go in two days, the
/// hardy last six, so a famine thins a settlement instead of erasing it on one day.
pub(crate) fn starves_in(a: &crate::agents::Agent) -> f32 {
    TICKS_PER_DAY as f32 * (2.0 + a.genome.constitution() * 4.0)
}

/// Hunger at zero for three days kills. Counted on the needs stripe (every 20 ticks).
fn starvation(w: &mut World) {
    // scaffold: forces death at hunger 0 for 2.0 + constitution * 4.0 days (partial — already constitution-graded).
    let tick = w.meta.tick;
    if !tick.is_multiple_of(20) {
        return;
    }
    let mut dead = Vec::new();
    for a in w.agents.iter_mut() {
        if !a.alive || a.species != Species::Person {
            continue;
        }
        if a.needs.hunger <= 0.0 {
            a.starving_ticks += 20;
            if a.starving_ticks as f32 >= starves_in(a) {
                dead.push((a.id, "starvation".to_string()));
            }
        } else {
            a.starving_ticks = 0;
        }
    }
    for (id, cause) in dead {
        die(w, id, cause);
    }
}

/// Parched for a day and a half kills (#433). Counted on the needs stripe (every 20 ticks).
/// An hour at empty is on record (`Parched`) and remembered as a hardship; a lapse that ends
/// in a drink within the hour leaves nothing.
fn thirst(w: &mut World) {
    let tick = w.meta.tick;
    if !tick.is_multiple_of(20) {
        return;
    }
    let mut dead = Vec::new();
    let mut parched = Vec::new();
    for a in w.agents.iter_mut() {
        if !a.alive || a.species != Species::Person {
            continue;
        }
        if a.needs.thirst <= 0.0 {
            a.needs.parched_ticks += 20;
            if a.needs.parched_ticks as u64 == TICKS_PER_HOUR {
                parched.push((a.id, a.pos));
            }
            if a.needs.parched_ticks as f32
                >= TICKS_PER_DAY as f32 * crate::mind::needs::PARCHED_DAYS
            {
                dead.push(a.id);
            }
        } else {
            a.needs.parched_ticks = 0;
        }
    }
    for (agent, pos) in parched {
        let eid = w.events.push(
            tick,
            Some(pos),
            crate::events::Severity::Major,
            crate::events::EventKind::Parched { agent },
        );
        if let Some(a) = w.agents.iter_mut().find(|a| a.id == agent) {
            a.remember(
                tick,
                crate::mind::MemKind::Hardship,
                crate::mind::Subject::Place(pos),
                -0.8,
                0.8,
                Some(eid),
            );
        }
    }
    for id in dead {
        die(w, id, "thirst".to_string());
    }
}

/// Apply the same close-family limits when forming a wish, acting on it and
/// committing. Ordinary visits and care are independent of this check.
pub(crate) fn family_allows_pairing(
    w: &World,
    a: &crate::agents::Agent,
    b: &crate::agents::Agent,
) -> bool {
    let parents = |p: &crate::agents::Agent| [p.mother, p.father, p.foster];
    if a.id == b.id
        || parents(a).contains(&Some(b.id))
        || parents(b).contains(&Some(a.id))
        || a.children.contains(&b.id)
        || b.children.contains(&a.id)
        || parents(a)
            .into_iter()
            .flatten()
            .any(|id| parents(b).contains(&Some(id)))
    {
        return false;
    }

    // Portal siblings can have no local parent IDs. Both of their lives
    // must have unambiguous owners before ruling out a shared household.
    let from_home = |p: &crate::agents::Agent| !p.past.is_empty() || !p.home.is_empty();
    if from_home(a) && from_home(b) {
        let Some(left) = crate::opening::recorded_life(w, a) else {
            return false;
        };
        return crate::opening::recorded_life(w, b)
            .is_some_and(|right| left.household != right.household);
    }
    true
}

/// An unoccupied person or an ongoing conversation with this person.
/// Shared by the encounter and any subsequent handoff.
fn available(a: &crate::agents::Agent, other: AgentId) -> bool {
    a.alive
        && a.species == Species::Person
        && !a.leaving
        && a.caravan.is_none()
        && a.journey.is_none()
        && a.band.is_none()
        && crate::cooperation::free(a, other)
}

fn within_reach(
    at: crate::ids::TilePos,
    to: crate::ids::TilePos,
    steps: &[crate::nav::Step],
) -> bool {
    at == to || (at.z == to.z && steps.iter().any(|s| s.to == to))
}

fn encounter(w: &World, i: usize, j: usize, steps: &[crate::nav::Step]) -> bool {
    let (a, b) = (&w.agents[i], &w.agents[j]);
    let adult = |person: &crate::agents::Agent| {
        person.stage(w.meta.tick) == LifeStage::Adult && person.of_age(w.meta.tick)
    };
    a.id != b.id
        && a.community.is_some()
        && a.community == b.community
        && within_reach(a.pos, b.pos, steps)
        && available(a, b.id)
        && available(b, a.id)
        && adult(a)
        && adult(b)
        && family_allows_pairing(w, a, b)
}

fn pairing(w: &mut World) {
    use hf_preference::invitation::{Acquaintance, Answer, Standing, MAX_CONTACTS};
    use std::collections::BTreeMap;

    let tick = w.meta.tick;
    let index: BTreeMap<_, _> = w
        .agents
        .iter()
        .enumerate()
        .map(|(i, a)| (a.id, i))
        .collect();
    if index.len() != w.agents.len() {
        return; // Ambiguous identity.
    }
    let mut answers = BTreeMap::new();
    let mut steps = Vec::new();
    let mut contacts = Vec::new();

    // Freeze each person's own answer. No other person's feelings, losses,
    // commitments or unspoken choice can change this person's shortlist.
    // scaffold: forces adult people only, single, no LostSomeone or partner grief bar.
    for (&id, &i) in &index {
        let a = &w.agents[i];
        if !a.alive
            || a.species != Species::Person
            || a.community.is_none()
            || a.stage(tick) != LifeStage::Adult
            || !a.of_age(tick)
            || !w.grid.walkable(a.pos)
            || a.relationships.len() > MAX_CONTACTS
        {
            continue;
        }
        crate::nav::neighbours(&w.grid, a.pos, &mut steps);
        contacts.clear();
        for (&other, r) in &a.relationships {
            let Some(&j) = index.get(&other) else {
                continue;
            };
            if !encounter(w, i, j, &steps) {
                continue;
            }
            let b = &w.agents[j];
            contacts.push(Acquaintance {
                actor: id.0,
                other: other.0,
                // The legacy zero stamp did not certify a meeting.
                met: (r.met != 0).then_some(r.met),
                updated: (r.last_contact != 0).then_some(r.last_contact),
                opinion: r.opinion,
                familiarity: r.familiarity,
                outlook: (a.people != b.people)
                    .then(|| a.beliefs.lean(crate::mind::beliefs::Topic::OtherRaces)),
                cooling: !crate::cooperation::welcomes(w, i, b),
            });
        }
        // Do not solicit a decision from someone who cannot meet anyone here.
        if contacts.is_empty() {
            continue;
        }
        let own = Standing {
            actor: id.0,
            partnered: a.partner.is_some(),
            promised: a.cooperation.promise.is_some_and(|p| p.valid(a, tick)),
            grieving: a.thoughts.has(crate::mind::ThoughtKind::LostSomeone)
                || crate::mind::bereavement::forbids_pairing(a, tick),
            // scaffold: a fixed twenty days after the partner was sent away (OST-434). It stands
            // for the partner's own feeling (their tie to the exile, whether they think the
            // verdict was just, what others would think) until that is read instead.
            exile: a
                .former
                .iter()
                .filter_map(|&(_, since, how)| {
                    (how == crate::agents::Parted::Exiled).then_some(since)
                })
                .max(),
        };
        // scaffold: forces both opinions above .15, both familiarities above .2, both outgroup leanings above −.2 if peoples differ.
        if let Ok(Answer::Invite(chosen)) =
            hf_preference::invitation::invite(id.0, tick, TICKS_PER_DAY, own, &contacts)
        {
            if chosen.actor == id.0 && contacts.iter().any(|row| std::ptr::eq(row, chosen)) {
                answers.insert(id, AgentId(chosen.other));
            }
        }
    }

    // Both invitations must name each other. Admit each pair just once in
    // canonical order. An unanswered invitation cannot try the runner-up.
    for (&x, &y) in &answers {
        if x >= y || answers.get(&y) != Some(&x) {
            continue;
        }
        let (i, j) = (index[&x], index[&y]);
        let at = w.agents[i].pos;
        crate::nav::neighbours(&w.grid, at, &mut steps);
        if !w.grid.walkable(at)
            || !encounter(w, i, j, &steps)
            || w.agents[i].partner.is_some()
            || w.agents[j].partner.is_some()
        {
            continue;
        }
        let event = w.events.push(
            tick,
            Some(at),
            Severity::Major,
            EventKind::Paired { a: x, b: y },
        );
        for (k, other) in [(i, y), (j, x)] {
            let a = &mut w.agents[k];
            a.partner = Some(other);
            a.relate(other, 0.2, 0.2, tick);
            a.met(other, tick);
            a.remember(
                tick,
                MemKind::Company,
                Subject::Person(other),
                0.9,
                0.9,
                Some(event),
            );
        }
        give_ring(w, x, y);
    }
}

/// The caller proposes a ring at a pairing. The more enthusiastic partner
/// can hand over one accessible, unclaimed ring or one they keep themselves.
pub fn give_ring(w: &mut World, x: AgentId, y: AgentId) {
    // scaffold: forces best qualifying ground jewel within 45 of home goes from the higher-opinion giver, with a fixed relationship gain.
    use crate::items::{ItemKind, ItemPlace, Keeper};
    let tick = w.meta.tick;
    let (Some(xi), Some(yi)) = (
        w.agents.iter().position(|a| a.id == x),
        w.agents.iter().position(|a| a.id == y),
    ) else {
        return;
    };
    if x == y || !available(&w.agents[xi], y) || !available(&w.agents[yi], x) {
        return;
    }

    let (gi, ri) = if w.agents[xi].opinion_of(y) >= w.agents[yi].opinion_of(x) {
        (xi, yi)
    } else {
        (yi, xi)
    };
    let (giver, to) = (w.agents[gi].id, w.agents[ri].id);
    let at = w.agents[gi].pos;
    if !w.grid.walkable(at) {
        return;
    }
    // Use the same obstacles and closed corners as movement. A stair to
    // another level is not a place to take or give an object in passing.
    let mut steps = Vec::new();
    crate::nav::neighbours(&w.grid, at, &mut steps);
    let nearby = |p: crate::ids::TilePos| within_reach(at, p, &steps);
    if !nearby(w.agents[ri].pos) {
        return;
    }
    let home = w.agents[gi]
        .community
        .and_then(|c| w.communities.iter().find(|k| k.id == c).map(|k| k.home))
        .unwrap_or(w.meta.founding_site);
    let Some(id) = w
        .items
        .iter()
        .filter(|it| {
            it.kind == ItemKind::Jewel
                && it.count == 1
                && it.quality.is_finite()
                && matches!(it.place, ItemPlace::Ground(p) if nearby(p) && p.dist(home) <= 45)
                && it.kept_by.is_none_or(|owner| owner == Keeper::Person(giver))
                // A lease is for its specific work, even the giver's own.
                && w.reservations.holder(crate::work::ResKey::Item(it.id)).is_none()
        })
        .max_by(|a, b| a.quality.total_cmp(&b.quality).then(b.id.cmp(&a.id)))
        .map(|it| it.id)
    else {
        return;
    };
    // Resolve the exact object before starting its story or changing either person.
    let mut matches = w.items.iter().enumerate().filter(|(_, it)| it.id == id);
    let Some((k, _)) = matches.next() else { return };
    if matches.next().is_some() {
        return;
    }
    crate::legend::ensure(w, id, None, "of unknown make");
    // The item can outlive both people. Keep both names with the deed.
    let gift = format!("was given by {} at a pairing", w.agents[gi].name);
    let to_name = w.agents[ri].name.clone();
    let it = &mut w.items[k];
    let Some(s) = it.story.as_mut() else { return };
    it.place = ItemPlace::Held(to);
    it.kept_by = None;
    s.owners.push((to, to_name, tick));
    s.deeds.push((tick, gift));
    s.cherished = true;
    let noun = crate::legend::noun(it.kind, it.material);
    let what = match (&s.name, s.origin.is_empty()) {
        (Some(n), _) => n.clone(),
        (None, false) => format!("{} {}", crate::view::narrate::a_or_an(&noun), s.origin),
        (None, true) => crate::view::narrate::a_or_an(&noun),
    };
    let event = w.events.push(
        tick,
        Some(at),
        Severity::Notable,
        EventKind::GaveRing {
            giver,
            to,
            what,
            ring: Some(id),
        },
    );
    for k in [gi, ri] {
        w.agents[k]
            .thoughts
            .add(crate::mind::ThoughtKind::GivenARing, tick, Some(event));
    }
    w.agents[ri].relate(giver, 0.1, 0.1, tick);
    w.agents[ri].met(giver, tick);
}

/// Fed enough for a child (FIXLOG 2026-11-15, #1195): not an instant reading of hunger at
/// the 05:00 births stripe, which judged a merely peckish dawn as starving before breakfast.
/// "Fed" instead means neither partner has gone hungry long enough to register as starving
/// (`starving_ticks`, reset in `starvation` above whenever hunger rises past zero) and their
/// community holds at least two days' food (the same "secured" measure `decide::secured`
/// uses, design rule 7 / D56). A couple with no community (not yet settled) is judged on
/// hunger alone.
pub fn fed_for_birth(w: &World, pa: &crate::agents::Agent, pb: &crate::agents::Agent) -> bool {
    // scaffold: forces both must have no starvation and stores, when known, must cover two days.
    let days = pa
        .community
        .map(|c| crate::systems::settlement::food_days(w, c));
    pa.starving_ticks == 0 && pb.starving_ticks == 0 && days.is_none_or(|d| d >= 2.0)
}

/// OST-437: how much a person wants a child, 0.05 to 1.0 (about 0.5 for the average person):
/// warmth and order raise it, independence lowers it, a seeded term of their own spreads it, and
/// each child they already have lowers it a tenth. Pure: a function of the person and the seed,
/// so old saves need nothing stored.
pub fn wants_children(seed: u64, a: &crate::agents::Agent) -> f32 {
    let d = a.dispositions.unwrap_or_default();
    let mut r = stream(seed, &[purpose::AGENT_BIRTH, 0xE11D, a.id.0 as u64]);
    let own = r.gen::<f32>() - 0.5; // -0.5..0.5
    let x = 0.5 + 0.6 * (d.warmth - 0.5) + 0.4 * (d.order - 0.5) - 0.4 * (d.independence - 0.5)
        + 0.5 * own;
    x.clamp(0.05, 1.0) * 0.9_f32.powi(a.children.len() as i32)
}

fn births(w: &mut World) {
    // scaffold: forces community size 40 halves birth chance in one step.
    // scaffold: forces requires adult pair and suitability, then enforces a scaled year after prior birth.
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let couples: Vec<(AgentId, AgentId)> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.partner.is_some() && a.stage(tick) == LifeStage::Adult)
        .filter_map(|a| a.partner.map(|p| (a.id, p)))
        .filter(|(a, b)| a < b)
        .collect();
    for (a, b) in couples {
        let (ok, fed, age_ok, last, community) = {
            let pa = w.agents.iter().find(|x| x.id == a);
            let pb = w.agents.iter().find(|x| x.id == b);
            match (pa, pb) {
                (Some(pa), Some(pb)) if pa.alive && pb.alive => {
                    // Each within their own kind's years for children (P5).
                    // ...and of kinds that have children together (P9).
                    let fertile = pa.fertile_years().contains(&pa.age_years(tick))
                        && pb.fertile_years().contains(&pb.age_years(tick))
                        && crate::species::fertile(pa.people, pb.people);
                    let fed = fed_for_birth(w, pa, pb);
                    (
                        true,
                        fed,
                        fertile,
                        pa.last_birth.max(pb.last_birth),
                        pa.community,
                    )
                }
                _ => (false, false, false, 0, None),
            }
        };
        if !ok || !fed || !age_ok {
            continue;
        }
        // Pacing: at least a year since the last child; then about one child per three years.
        let year = (crate::time::TICKS_PER_YEAR as f32 / w.meta.life_speed) as u64;
        if last > 0 && tick - last < year {
            continue;
        }
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_BIRTH,
                a.0 as u64,
                b.0 as u64,
                tick / TICKS_PER_DAY,
            ],
        );
        let per_day = w.meta.life_speed / (3.0 * crate::time::DAYS_PER_YEAR as f32);
        // OST-437: couples differ in how much they want a child. The two wants sum to 1.0 for
        // the mean couple, so the average chance is what it was.
        let desire = {
            let wa = w
                .agents
                .iter()
                .find(|x| x.id == a)
                .map(|x| wants_children(seed, x));
            let wb = w
                .agents
                .iter()
                .find(|x| x.id == b)
                .map(|x| wants_children(seed, x));
            match (wa, wb) {
                (Some(x), Some(y)) => x + y,
                _ => 1.0,
            }
        };
        // OST-901: crowding is a per-community effect, not a valley-wide census. A band of
        // raiders camped at the edge (spawned as Species::Person with community == None,
        // see threat.rs) must not halve the births of a community they are not part of.
        let community_people = w
            .agents
            .iter()
            .filter(|x| x.alive && x.species == Species::Person && x.community == community)
            .count();
        let crowd = if community_people >= 40 { 0.5 } else { 1.0 };
        if crate::check::check(
            w,
            "life.births",
            None,
            &mut r,
            crate::check::Mode::Float32(per_day * crowd * desire),
        )
        .passed
        {
            if w.meta.lives.is_some() {
                crate::families::conceive(w, a, b);
            } else {
                let _ = w.give_birth(a, b);
            }
        }
    }
}

fn aging(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let mut dead = Vec::new();
    for a in w.agents.iter() {
        if !a.alive || a.species != Species::Person {
            continue;
        }
        let years = a.age_years(tick) as f32;
        let span = a.lifespan_years();
        if years < span - 8.0 {
            continue;
        }
        // Daily risk rises from (span-8) to certainty around span+8.
        let x = ((years - (span - 8.0)) / 16.0).clamp(0.0, 1.0);
        let per_day = (0.0015 + x * x * 0.06) * w.meta.life_speed;
        let mut r = stream(
            seed,
            &[
                purpose::AGENT_BIRTH,
                0xDEAD,
                a.id.0 as u64,
                tick / TICKS_PER_DAY,
            ],
        );
        if crate::check::check(
            w,
            "life.aging",
            None,
            &mut r,
            crate::check::Mode::Float32(per_day),
        )
        .passed
        {
            dead.push((a.id, "old age".to_string()));
        }
    }
    for (id, cause) in dead {
        die(w, id, cause);
    }
}

/// Death: leases released, carried goods dropped, community membership ended, partner
/// freed, those who knew them remember, and the event recorded with its cause.
pub fn die(w: &mut World, id: AgentId, cause: String) {
    die_at(w, id, cause, true);
}

/// Death away from the valley (lost on the road, lost in the deep): the body is not here, so
/// the death has no place, nobody can walk to it, and the rite is given at home in its absence
/// (#566, FIXLOG 2026-11-02). Before this the body was put back at the tile they left from and
/// buried there as if it had come home.
pub fn die_away(w: &mut World, id: AgentId, cause: String) {
    die_at(w, id, cause, false);
}

/// A person or a kept (herd) animal's death is Major; a wild creature's is Minor when a
/// person saw it (same rule as `accounts::witnessed`'s sight check) and Trace otherwise, so a
/// bat dying unseen in a cave does not read as more important than the valley's own people
/// (#809, FIXLOG 2026-11-15).
fn death_severity(w: &World, dead: usize) -> Severity {
    let a = &w.agents[dead];
    if a.species == Species::Person || a.kept.is_some() {
        return Severity::Major;
    }
    let (pos, tick) = (a.pos, w.meta.tick);
    let seen = w.agents.iter().any(|o| {
        o.alive
            && o.species == Species::Person
            && !o.activity.is_asleep()
            && !o.is_child(tick)
            && o.pos.z == pos.z
            && o.pos.dist(pos) <= crate::accounts::WITNESS_WITHIN
            && crate::mind::perception::line_of_sight(&w.grid, o.pos, pos)
    });
    if seen {
        Severity::Minor
    } else {
        Severity::Trace
    }
}

fn die_at(w: &mut World, id: AgentId, cause: String, body_here: bool) {
    let tick = w.meta.tick;
    let Some(i) = w.agents.iter().position(|a| a.id == id && a.alive) else {
        return;
    };
    let pos = w.agents[i].pos;
    // Alone: none of their own people awake within eight tiles (C68, #229).
    let own = w.agents[i].community;
    let alone = own.is_none()
        || !body_here
        || !w.agents.iter().any(|o| {
            o.alive && o.id != id && o.community == own && o.pos.z == pos.z && o.pos.dist(pos) <= 8
        });
    super::work::interrupt_cargo(w, i);
    w.agents[i].died_alone = alone;
    w.agents[i].alive = false;
    w.agents[i].death = Some(cause.clone());
    w.agents[i].activity = Activity::Idle;
    w.agents[i].path.clear();
    w.reservations.release_all(id);
    for it in w.items.iter_mut() {
        if it.place == crate::items::ItemPlace::Carried(id) {
            crate::legend::lay_down(it, pos, tick);
        }
    }
    let community = w.agents[i].community;
    if let Some(c) = community {
        if let Some(c) = w.communities.iter_mut().find(|x| x.id == c) {
            c.members.retain(|m| *m != id);
        }
    }
    let partner = w.agents[i].partner;
    let name_known: Vec<AgentId> = w
        .agents
        .iter()
        .filter(|o| o.alive && o.relationships.contains_key(&id))
        .map(|o| o.id)
        .collect();
    for o in name_known {
        if let Some(a) = w.agents.iter_mut().find(|a| a.id == o) {
            let close = a.opinion_of(id);
            let sal = (0.4 + close.max(0.0) * 0.6).min(1.0);
            a.remember(
                tick,
                MemKind::Hardship,
                Subject::Person(id),
                -0.6 - close.max(0.0) * 0.3,
                sal,
                None,
            );
            if Some(id) == a.partner {
                a.partner = None;
                crate::world_state::note_former(a, id, tick, crate::agents::Parted::Died);
            }
        }
    }
    let _ = partner;
    w.unpair(id, crate::agents::Parted::Died);
    let death = w.events.push(
        tick,
        body_here.then_some(pos),
        death_severity(w, i),
        EventKind::Died {
            agent: id,
            cause: cause.clone(),
        },
    );
    // A local witness cannot see a death that happened away from this map.
    if body_here {
        crate::accounts::witnessed(w, i, death, &cause);
    }
    // Their people lay them to rest by a rite (P7), once someone awake has come to them
    // (C68, #220: before this the rite was done on the tick of the death, by someone who could
    // be asleep across the valley); a person nobody lays to rest within a day begins unrested
    // (P11).
    if w.agents[i].species == crate::agents::Species::Person {
        match community {
            Some(c) => w.rites_due.push(crate::systems::rites::RiteDue {
                dead: id,
                community: c,
                since: tick,
                death,
                doer: None,
                away: !body_here,
            }),
            None => crate::systems::rites::left_unrested(
                w,
                i,
                death,
                "none of their own people",
                !body_here,
            ),
        }
    }
}

/// The cloth colour (view/look.rs, the client's CLOTH_COLOURS order: undyed, brown, rust,
/// madder, ochre, moss, leaf, teal, sky, indigo, violet, slate) a dyestuff gives (#286).
pub fn dyed_colour(m: crate::world::Material) -> Option<u8> {
    use crate::world::Material as M;
    match m {
        M::WOAD => Some(9),
        M::MADDER => Some(3),
        M::WELD => Some(4),
        _ => None,
    }
}
