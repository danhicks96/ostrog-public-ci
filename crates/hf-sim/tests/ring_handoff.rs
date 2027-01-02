use hf_sim::{
    events::EventKind,
    ids::TilePos,
    items::{ItemKind, ItemPlace, Keeper},
    mind::Activity,
    systems::life,
    work::ResKey,
    world::{gen::GenParams, Material, Tile},
    World,
};

#[test]
fn a_pairing_request_conveys_only_an_available_ring() {
    let mut base = World::generate(1001, GenParams::small());
    base.flatten(2, 2, 60, 60, 1);
    base.plants.clear();
    base.meta.founding_site = TilePos::new(30, 30, 2);
    base.rebuild_caches();
    let ids = base.found_party(3);
    let (a, b, c) = (ids[0], ids[1], ids[2]);
    let (j, i) = (
        base.agents.iter().position(|q| q.id == a).unwrap(),
        base.agents.iter().position(|q| q.id == b).unwrap(),
    );
    let hand = base.meta.founding_site;
    let tick = 23001;
    base.meta.tick = tick;
    for (n, who, op, pos) in [(i, a, 0.8, hand), (j, b, 0.4, hand.offset(-1, 0, 0))] {
        let p = &mut base.agents[n];
        p.activity = Activity::Idle;
        p.pos = pos;
        p.partner = Some(who);
        p.relationships.entry(who).or_default().opinion = op;
        assert!(p.alive && p.caravan.is_none() && p.journey.is_none() && !p.leaving);
    }
    let cid = base.agents[i].community.unwrap();
    assert!(base.agents[j].community == Some(cid));
    assert_ne!(a, b);
    assert!(base.grid.walkable(hand));
    base.events.pending.clear();
    let mut failures = Vec::new();
    for case in [
        "open",
        "giver keeps",
        "other keeps",
        "house",
        "work",
        "far",
        "other level",
        "blocked",
        "busy",
        "apart",
        "party away",
        "two",
        "sealed corner",
        "same level nearby",
    ] {
        let mut w = base.clone();
        let point = match case {
            "far" => hand.offset(20, 0, 0),
            "other level" => hand.offset(0, 0, -1),
            "blocked" => hand.offset(1, 0, 0),
            "sealed corner" | "same level nearby" => hand.offset(1, 1, 0),
            _ => hand,
        };
        let qty = if case == "two" { 2 } else { 1 };
        let id = w.create_item(
            ItemKind::Jewel,
            qty,
            ItemPlace::Ground(point),
            0.9,
            "workshop",
        );
        let k = w.items.iter().position(|it| it.id == id).unwrap();
        assert_eq!(w.items[k].count, qty);
        match case {
            "giver keeps" => w.items[k].kept_by = Some(Keeper::Person(b)),
            "other keeps" => w.items[k].kept_by = Some(Keeper::Person(c)),
            "house" => w.items[k].kept_by = Some(Keeper::House(cid, 0)),
            "work" => assert!(w
                .reservations
                .acquire_all(b, &[ResKey::Item(id)], tick + 100)),
            "sealed corner" => {
                assert!(w.grid.walkable(point));
                assert!(w
                    .grid
                    .set(hand.offset(1, 0, 0), Tile::solid(Material::GRANITE)));
            }
            "blocked" => assert!(w.grid.set(point, Tile::solid(Material::GRANITE))),
            "busy" => w.agents[j].activity = Activity::Down { until: tick + 100 },
            "apart" => w.agents[j].pos = hand.offset(-12, 0, 0),
            "party away" => w.agents[i].caravan = Some(2),
            _ => (),
        }
        let original = serde_json::to_value(&w.items[k]).unwrap();
        let count = w.items.len();
        let held_by = w.reservations.holder(ResKey::Item(id));
        let before = w.events.pending.len();
        let received = w.agents[j].opinion_of(b);
        life::give_ring(&mut w, a, b);
        assert_eq!(w.items.len(), count);
        let item = &w.items[k];
        assert_eq!((item.id, item.count), (id, qty));
        assert_eq!(held_by, w.reservations.holder(ResKey::Item(id)));
        let transfers = w.events.pending[before..]
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::GaveRing { giver, to, .. } => Some((giver, to, e.at, e.tick)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let ok = if matches!(case, "open" | "giver keeps" | "same level nearby") {
            transfers == [(b, a, Some(hand), tick)]
                && item.kept_by.is_none()
                && item.place == ItemPlace::Held(a)
                && item.story.as_ref().is_some_and(|s| {
                    s.cherished && s.owners.last().is_some_and(|o| o.0 == a && o.2 == tick)
                })
        } else {
            transfers.is_empty()
                && serde_json::to_value(item).unwrap() == original
                && w.agents[j].opinion_of(b) == received
        };
        if matches!(case, "open" | "giver keeps" | "same level nearby") {
            let event = w.events.pending[before..]
                .iter()
                .find(|e| matches!(e.kind, EventKind::GaveRing { .. }))
                .unwrap();
            assert!(matches!(event.kind, EventKind::GaveRing {ring:Some(r),..} if r==id));
            let encoded = serde_json::to_value(&event.kind).unwrap();
            let current: EventKind = serde_json::from_value(encoded.clone()).unwrap();
            assert_eq!(current, event.kind);
            // A previous record lacks the item field. Reading it cannot
            // invent an object identity from a label, a holder or the time.
            let mut old = encoded;
            assert!(old["GaveRing"]
                .as_object_mut()
                .unwrap()
                .remove("ring")
                .is_some());
            let prior: EventKind = serde_json::from_value(old.clone()).unwrap();
            assert!(
                matches!(prior,EventKind::GaveRing{ring:None,giver,to,..} if (giver,to)==(b,a))
            );
            assert_eq!(serde_json::to_value(&prior).unwrap(), old);
        }
        if !ok {
            failures.push(case);
        }
        if case == "open" {
            assert!(ok, "local unclaimed positive");
        }
    }
    assert!(failures.is_empty(), "mishandled {failures:?}");
}
