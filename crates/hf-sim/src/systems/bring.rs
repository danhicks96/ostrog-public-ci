//! W852-J: a person who picked food for the store and still has it in hand takes it to the
//! store, weighed with their other chores. Picks are carried (act.rs `haulers_reach`) where no
//! hauler is ordered, and nothing else walked them in.
use crate::{
    agents::Agent,
    ids::{AgentId, ItemId, StructureId, TilePos},
    intent::Outcome,
    items::{Item, ItemKind, ItemPlace},
    mind::{Activity, Known},
    structures::StructureKind,
    work::{reservation::ResKey, Designation, DesignationKind, Plan, Step},
    World,
};

/// Food in their own hands that they could put away: fresh enough to keep, and no thing with a
/// story, which is held for its own sake (legend.rs).
fn loose(it: &Item, who: AgentId) -> bool {
    it.place == ItemPlace::Carried(who) && it.kind.is_food() && it.rot < 0.6 && it.story.is_none()
}

/// How much of what they can carry of a kind they hold of it, over all its stacks: two picks from
/// two bushes are one armful, not two snacks.
fn share(w: &World, a: &Agent, kind: ItemKind) -> f32 {
    let held: u32 = w
        .items
        .iter()
        .filter(|it| it.kind == kind && loose(it, a.id))
        .map(|it| it.count)
        .sum();
    (held as f32 / a.load(kind) as f32).clamp(0.0, 1.0)
}

/// What they hold: food not bound for another person (a promise to bring food), fresh enough to
/// keep, and where their own community's finished store lies within its reach, known to them and
/// walkable. Of several kinds in hand, the one they hold most of against what they can carry; the
/// others are weighed again once it is put down. `(the lot, where to put it)`.
pub fn offer(w: &World, a: &Agent) -> Option<(ItemId, TilePos)> {
    proposal(w, a).map(|(lot, _, at)| (lot, at))
}

fn home(w: &World, a: &Agent) -> Option<TilePos> {
    w.communities
        .iter()
        .find(|c| Some(c.id) == a.community && !c.dissolved)
        .map(|c| c.home)
}

fn valid(b: &crate::mind::knowledge::Belief, tick: u64) -> bool {
    b.seen_tick <= tick && b.confidence > 0.0 && b.confidence <= 1.0
}

/// Older structure memories and beds share tag zero. This is an ambiguous
/// recollection, never proof of a real store. Only admission may resolve it.
fn possible_store(tag: u16) -> bool {
    tag == 0 || tag == StructureKind::Stockpile as u16
}

/// Rank remembered opportunities before asking the world which can be used.
/// A rejected place cannot teach the person the contents of a distant store.
pub(crate) fn proposal(w: &World, a: &Agent) -> Option<(ItemId, StructureId, TilePos)> {
    let home = home(w, a)?;
    // A decoded save can bypass the normal knowledge insertion budget.
    // Never score a truncated view or scan an unbounded malformed memory.
    if a.cooperation.promise.is_some() || a.knowledge.map.len() > crate::mind::knowledge::CAP {
        return None;
    }
    let it = w
        .items
        .iter()
        .filter(|it| loose(it, a.id))
        .map(|it| (share(w, a, it.kind), it))
        .max_by(|(x, p), (y, q)| x.total_cmp(y).then(q.id.cmp(&p.id)))?
        .1;
    let tick = w.meta.tick;
    let matching: std::collections::BTreeSet<_> = a
        .knowledge
        .map
        .iter()
        .filter(|(key, b)| {
            matches!(key, Known::Item(_)) && b.tag == it.kind as u16 && valid(b, tick)
        })
        .map(|(_, b)| b.pos)
        .collect();
    let stores: Vec<_> = a
        .knowledge
        .map
        .iter()
        .filter_map(|(key, b)| {
            let Known::Structure(id) = key else {
                return None;
            };
            if !valid(b, tick) || !w.grid.in_bounds(b.pos) || b.pos.dist(home) > 45 {
                return None;
            }
            if !possible_store(b.tag) {
                return None;
            }
            Some(hf_preference::Store {
                marker: id.0,
                observer: a.id.0,
                seen: b.seen_tick,
                distance: a.pos.dist(b.pos),
                matching: matching.contains(&b.pos),
                cellar: b.pos.z < a.pos.z,
            })
        })
        .collect();
    let order = hf_preference::order(a.id.0, tick, &stores)?;
    for marker in order {
        let id = StructureId(marker);
        let pos = a.knowledge.get(Known::Structure(id))?.pos;
        if available(w, a, it.id, id, pos, it.kind).is_ok() {
            return Some((it.id, id, pos));
        }
    }
    None
}

/// Check the host's ordinary walking rules and physical admission for each
/// preference. No lease or change to beliefs during comparison.
fn available(
    w: &World,
    a: &Agent,
    lot: ItemId,
    marker: StructureId,
    to: TilePos,
    kind: ItemKind,
) -> Result<(), Outcome> {
    if !w.structures.iter().any(|s| {
        s.id == marker && s.pos == to && s.kind == StructureKind::Stockpile && s.progress >= 1.0
    }) {
        return Err(Outcome::Missing);
    }
    if !w.reservations.is_free_for(ResKey::Tile(to), a.id)
        || !w.reservations.is_free_for(ResKey::Station(marker), a.id)
    {
        return Err(Outcome::Busy);
    }
    if !w.grid.walkable(to)
        || super::decide::delivery_veto(w, a, lot, marker, to)
        || !crate::work::planner::stockpile_takes(w, to, kind, false)
    {
        return Err(Outcome::Blocked);
    }
    Ok(())
}

/// What taking it weighs: what one holds of one's own is not left (as `FETCH_WEIGHT`, 0.5, a
/// guess as that one is), more the tidier they are (`order_weight`), more as it goes off, and in
/// proportion to how much of what they can carry they hold (`Agent::load`, from their strength):
/// one berry is a snack, a full hand is worth the walk.
pub fn weight(w: &World, a: &Agent, id: ItemId) -> f32 {
    let Some(it) = w.items.iter().find(|it| it.id == id) else {
        return 0.0;
    };
    // scaffold: forces a base weight of 0.5 on taking held food to the store, a guess.
    0.5 * a.order_weight() * (1.0 + it.rot) * share(w, a, it.kind)
}

/// Whether the order is a trip to the store someone is on with the load in hand. Nothing ever lay
/// at its tile, so the hourly planner, which lets go of a haul with nothing at its source, must
/// leave it to its owner. It is the one haul that opens with the load already picked up: every
/// planned haul opens with the walk to it.
pub(crate) fn carrying(w: &World, d: &Designation) -> bool {
    let Some(id) = d.owner else { return false };
    w.agents.iter().any(|a| {
        a.id == id
            && a.alive
            && matches!(&a.activity, Activity::Working { plan }
                if plan.designation == d.id
                    && matches!(plan.steps.first(), Some(Step::PickUp { item, .. })
                        if w.items.iter().any(|it| it.id == *item && it.place == ItemPlace::Carried(id))))
    })
}

/// Take their other stacks of the same food into the lot `id`, as `put_down` would on the store's
/// tile: same material and exposure, up to the kind's stack, quality and rot averaged.
fn gather(w: &mut World, who: AgentId, id: ItemId) {
    while let Some(ix) = w.items.iter().position(|it| it.id == id) {
        let lot = &w.items[ix];
        let Some(jx) = w.items.iter().position(|it| {
            it.id != id
                && loose(it, who)
                && it.kind == lot.kind
                && it.material == lot.material
                && it.kept_by == lot.kept_by
                && it.flood_ticks == lot.flood_ticks
                && it.count + lot.count <= lot.kind.max_stack()
        }) else {
            return;
        };
        let (n, rot, quality) = (w.items[jx].count, w.items[jx].rot, w.items[jx].quality);
        let lot = &mut w.items[ix];
        let (a, b) = (lot.count as f32, n as f32);
        lot.rot = (lot.rot * a + rot * b) / (a + b);
        lot.quality = (lot.quality * a + quality * b) / (a + b);
        lot.count += n;
        w.items.remove(jx);
    }
}

pub(crate) fn begin(
    w: &mut World,
    i: usize,
    id: ItemId,
    marker: StructureId,
    to: TilePos,
) -> Result<Activity, Outcome> {
    let who = w.agents[i].id;
    let at = w.agents[i].pos;
    let Some(kind) = w
        .items
        .iter()
        .find(|it| it.id == id && loose(it, who))
        .map(|it| it.kind)
    else {
        return Err(Outcome::Missing);
    };
    let a = &w.agents[i];
    if a.cooperation.promise.is_some()
        || home(w, a).is_none_or(|h| to.dist(h) > 45)
        || a.knowledge
            .get(Known::Structure(marker))
            .is_none_or(|b| b.pos != to || !valid(b, w.meta.tick) || !possible_store(b.tag))
    {
        return Err(Outcome::Different);
    }
    available(w, a, id, marker, to, kind)?;
    // The order stands where they are, with nothing lying there to haul: nobody else takes it up.
    let mut d = super::settlement::make(w, DesignationKind::Haul, at, 5);
    // Reserve the exact marker too. A replacement at the same tile is a different store.
    let keys = [
        ResKey::Tile(to),
        ResKey::Station(marker),
        ResKey::Designation(d.id),
        ResKey::Delivery(d.id, marker, id),
    ];
    if !w
        .reservations
        .acquire_all(who, &keys, w.meta.tick + 2 * crate::time::TICKS_PER_HOUR)
    {
        return Err(Outcome::Busy);
    }
    gather(w, who, id);
    let count = w
        .items
        .iter()
        .find(|it| it.id == id)
        .map_or(0, |it| it.count);
    d.owner = Some(who);
    d.community = w.agents[i].community;
    let plan = Plan {
        designation: d.id,
        steps: vec![
            // Done already: it names the lot, so the drop puts down this one whatever else of
            // the kind is in hand.
            Step::PickUp { item: id, count },
            Step::GoTo {
                to,
                adjacent: false,
            },
            Step::DropAt {
                to,
                kind,
                for_site: None,
            },
        ],
        cursor: 1,
        label: "take what they picked to the store".into(),
    };
    w.designations.push(d);
    Ok(Activity::Working { plan })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{gen::GenParams, Material};

    #[test]
    fn recheck_the_offer_before_combining_any_lots() {
        let mut w = World::generate(4830, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.founding_site = TilePos::new(20, 20, 2);
        w.rebuild_caches();
        let who = w.found_party(1)[0];
        let i = w.agents.iter().position(|a| a.id == who).unwrap();
        let to = TilePos::new(22, 20, 2);
        w.place_structure(StructureKind::Stockpile, to, Material::AIR, false);
        let marker = w.structures.last().unwrap().id;
        w.agents[i].knowledge.note(
            Known::Structure(marker),
            to,
            w.meta.tick,
            StructureKind::Stockpile as u16,
        );
        w.items.clear();
        let kind = ItemKind::Berries;
        let hand = ItemPlace::Carried(who);
        let lot = w.create_item(kind, 2, hand, 0.5, "test");
        let other = w.create_item(kind, 1, hand, 0.5, "test");
        w.ensure_nav();
        assert_eq!(proposal(&w, &w.agents[i]), Some((lot, marker, to)));
        let next = w.next_designation_id;
        let tile = ResKey::Tile(to);
        let rival = AgentId(991);
        assert!(w
            .reservations
            .acquire_all(rival, &[tile], w.meta.tick + 100));
        assert_eq!(
            begin(&mut w, i, lot, marker, to).unwrap_err(),
            Outcome::Busy
        );
        assert_eq!(w.reservations.holder(tile), Some(rival));
        w.reservations.release(rival, tile);
        w.drop_item(kind, kind.max_stack(), to);
        assert_eq!(
            begin(&mut w, i, lot, marker, to).unwrap_err(),
            Outcome::Blocked
        );
        w.structures.retain(|s| s.id != marker);
        assert_eq!(
            begin(&mut w, i, lot, marker, to).unwrap_err(),
            Outcome::Missing
        );
        assert_eq!(w.next_designation_id, next);
        assert!(w.reservations.held_by(who).is_empty());
        for (id, n) in [(lot, 2), (other, 1)] {
            assert!(w
                .items
                .iter()
                .any(|it| it.id == id && it.count == n && it.place == hand));
        }
    }
}
