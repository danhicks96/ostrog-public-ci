//! W852-J: a person who picked food for the store and still has it in hand takes it to the
//! store, weighed with their other chores. Picks are carried (act.rs `haulers_reach`) where no
//! hauler is ordered, and nothing else walked them in.
use crate::{
    agents::Agent,
    ids::{ItemId, TilePos},
    items::ItemPlace,
    mind::{Activity, Known},
    structures::StructureKind,
    work::{reservation::ResKey, DesignationKind, Plan, Step},
    World,
};

/// What they hold: exactly one carried stack of food, not bound for another person (a promise to
/// bring food), fresh enough to keep, and where their own community's finished store lies within
/// its reach, known to them and walkable. `(item, where to put it)`.
pub fn offer(w: &World, a: &Agent) -> Option<(ItemId, TilePos)> {
    let c = w
        .communities
        .iter()
        .find(|c| Some(c.id) == a.community && !c.dissolved)?;
    if a.cooperation.promise.is_some() {
        return None;
    }
    let mut mine = w
        .items
        .iter()
        .filter(|it| it.place == ItemPlace::Carried(a.id) && it.kind.is_food());
    let it = mine.next()?;
    if mine.next().is_some() || it.rot >= 0.6 || it.story.is_some() {
        return None;
    }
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
    let full = (it.count as f32 / a.load(it.kind) as f32).clamp(0.0, 1.0);
    0.5 * a.order_weight() * (1.0 + it.rot) * full
}

pub(crate) fn begin(w: &mut World, i: usize, id: ItemId, to: TilePos) -> Activity {
    let who = w.agents[i].id;
    let at = w.agents[i].pos;
    let Some(kind) = w
        .items
        .iter()
        .find(|it| it.id == id && it.place == ItemPlace::Carried(who))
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
    d.owner = Some(who);
    d.community = w.agents[i].community;
    let plan = Plan {
        designation: d.id,
        steps: vec![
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
        cursor: 0,
        label: "take what they picked to the store".into(),
    };
    w.designations.push(d);
    Activity::Working { plan }
}
