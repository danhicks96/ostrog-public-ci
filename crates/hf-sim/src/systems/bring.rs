//! W852-J: a person who picked food for the store and still has it in hand takes it to the
//! store, weighed with their other chores. Picks are carried (act.rs `haulers_reach`) where no
//! hauler is ordered, and nothing else walked them in.
use crate::{
    agents::Agent,
    ids::{AgentId, ItemId, TilePos},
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
    let c = w
        .communities
        .iter()
        .find(|c| Some(c.id) == a.community && !c.dissolved)?;
    if a.cooperation.promise.is_some() {
        return None;
    }
    let it = w
        .items
        .iter()
        .filter(|it| loose(it, a.id))
        .map(|it| (share(w, a, it.kind), it))
        .max_by(|(x, p), (y, q)| x.total_cmp(y).then(q.id.cmp(&p.id)))?
        .1;
    let to = crate::work::planner::stockpile_slot(w, a.id, it.kind, false, a.pos)?;
    let known = w.structures.iter().any(|s| {
        s.kind == StructureKind::Stockpile
            && s.pos == to
            && a.knowledge.map.contains_key(&Known::Structure(s.id))
    });
    (known && to.dist(c.home) <= 45).then_some((it.id, to))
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

pub(crate) fn begin(w: &mut World, i: usize, id: ItemId, to: TilePos) -> Activity {
    let who = w.agents[i].id;
    let at = w.agents[i].pos;
    let Some(kind) = w
        .items
        .iter()
        .find(|it| it.id == id && loose(it, who))
        .map(|it| it.kind)
    else {
        return Activity::Idle;
    };
    // The order stands where they are, with nothing lying there to haul: nobody else takes it up.
    let mut d = super::settlement::make(w, DesignationKind::Haul, at, 5);
    let keys = [ResKey::Tile(to), ResKey::Designation(d.id)];
    if !w
        .reservations
        .acquire_all(who, &keys, w.meta.tick + 2 * crate::time::TICKS_PER_HOUR)
    {
        return Activity::Idle;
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
    Activity::Working { plan }
}
