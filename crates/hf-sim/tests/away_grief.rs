//! OST-227, the away slice (#313): kin who are off the map when someone dies grieve once they
//! are home, as those who were in the valley did. Each way home is taken in turn.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::mind::bereavement::{forbids_pairing, Tie};
use hf_sim::mind::feelings::FeelingKind;
use hf_sim::mind::{Activity, ThoughtKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Someone who dies, and the three who are their kin.
#[derive(Clone, Copy)]
struct Family {
    dead: AgentId,
    partner: AgentId,
    child: AgentId,
    mother: AgentId,
}

/// Ten grown people of one community, the first four a family.
fn valley() -> (World, Family, Vec<AgentId>) {
    let mut w = World::generate(1001, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 8 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(10);
    w.meta.autoplan = false;
    w.ensure_nav();
    let f = Family {
        dead: ids[0],
        partner: ids[1],
        child: ids[2],
        mother: ids[3],
    };
    for a in w.agents.iter_mut() {
        a.partner = None;
        a.mother = None;
        a.father = None;
        a.children.clear();
        a.relationships.clear();
        a.thoughts.list.clear();
    }
    at(&mut w, f.dead).partner = Some(f.partner);
    at(&mut w, f.dead).mother = Some(f.mother);
    at(&mut w, f.dead).children = vec![f.child];
    at(&mut w, f.partner).partner = Some(f.dead);
    at(&mut w, f.child).father = Some(f.dead);
    at(&mut w, f.mother).children = vec![f.dead];
    for kin in [f.partner, f.child, f.mother] {
        at(&mut w, kin)
            .relationships
            .entry(f.dead)
            .or_default()
            .opinion = 0.9;
    }
    (w, f, ids)
}

fn at(w: &mut World, who: AgentId) -> &mut hf_sim::agents::Agent {
    w.agents.iter_mut().find(|a| a.id == who).expect("here")
}

fn here(w: &World, who: AgentId) -> bool {
    w.agents.iter().any(|a| a.id == who)
}

/// Off the map, as every departure leaves them.
fn send_away(w: &mut World, who: AgentId) {
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    let mut a = w.agents.remove(i);
    a.activity = Activity::Idle;
    a.path.clear();
    w.overworld.away.push(a);
}

/// They die now; the tick's end reads it. Returns the `Died` row.
fn dies(w: &mut World, who: AgentId) -> EventId {
    hf_sim::systems::life::die(w, who, "a fever".into());
    w.step();
    w.last_events
        .iter()
        .find(|e| matches!(e.kind, EventKind::Died { agent, .. } if agent == who))
        .expect("the death is on record")
        .id
}

/// Run the next tick that falls at `time_of_day`, skipping the ones between.
fn step_at(w: &mut World, time_of_day: u64) {
    let mut t = w.meta.tick - w.meta.tick % TICKS_PER_DAY + time_of_day;
    while t <= w.meta.tick {
        t += TICKS_PER_DAY;
    }
    w.meta.tick = t - 1;
    w.step();
}

fn lost(w: &World, who: AgentId) -> usize {
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == who)
        .unwrap()
        .thoughts
        .list
        .iter()
        .filter(|t| t.kind == ThoughtKind::LostSomeone)
        .count()
}

fn assert_not_yet_heard(w: &World, who: AgentId) {
    let a = w.overworld.away.iter().find(|a| a.id == who).expect("away");
    assert!(a.bereaved.is_empty(), "nobody has told them");
    assert_eq!(lost(w, who), 0, "nobody has told them");
}

fn assert_grieves(w: &World, who: AgentId, dead: AgentId, tie: Tie, died: EventId) {
    let a = w.agents.iter().find(|a| a.id == who).expect("home");
    let held: Vec<Tie> = a
        .bereaved
        .iter()
        .filter(|b| b.who == dead)
        .map(|b| b.tie)
        .collect();
    assert_eq!(held, [tie], "{}: one bereavement", a.name);
    assert!(
        a.thoughts
            .list
            .iter()
            .any(|t| t.kind == ThoughtKind::LostSomeone && t.source == Some(died)),
        "{}: grieving, for this death",
        a.name
    );
    assert_eq!(lost(w, who), 1, "{}: told once", a.name);
    assert!(
        a.feelings
            .list
            .iter()
            .any(|x| x.kind == FeelingKind::Grief && x.about == Some(dead)),
        "{}: grief is felt",
        a.name
    );
}

#[test]
fn a_partner_and_a_child_on_the_road_grieve_once_home() {
    let (mut w, f, ids) = valley();
    let cid = w.communities[0].id;
    let site = w.overworld.sites[0].name.clone();
    // The widowed and a suitor like one another, and so do two others: all four could pair.
    let (suitor, a, b) = (ids[4], ids[5], ids[6]);
    for (x, y) in [(f.partner, suitor), (suitor, f.partner), (a, b), (b, a)] {
        let r = at(&mut w, x).relationships.entry(y).or_default();
        r.opinion = 0.8;
        r.familiarity = 0.8;
    }
    // Establish direct acquaintance before anyone leaves. The two
    // conversations are separate from the later news of the death.
    let met = w.meta.tick;
    for (x, y, col) in [(f.partner, suitor, 24), (a, b, 36)] {
        for (p, q, dx) in [(x, y, 0), (y, x, 1)] {
            let who = at(&mut w, p);
            who.pos = TilePos::new(col + dx, 30, 2);
            who.activity = Activity::Talking {
                with: q,
                ticks_left: 1,
            };
        }
        hf_sim::systems::act::step(&mut w);
        assert!(w.events.pending.iter().any(|e| e.tick == met
            && matches!(e.kind,EventKind::Talked{a,b,..} if (a,b)==(x,y)||(a,b)==(y,x))));
        assert_eq!(at(&mut w, x).relationships[&y].met, met);
        assert_eq!(at(&mut w, y).relationships[&x].met, met);
    }
    for who in [f.partner, f.child] {
        assert_eq!(at(&mut w, who).community, Some(cid));
        send_away(&mut w, who);
        let due = w.meta.tick + TICKS_PER_DAY;
        w.overworld.away.last_mut().unwrap().journey =
            Some((due, site.clone(), "to see it".into()));
    }
    let died = dies(&mut w, f.dead);
    assert_not_yet_heard(&w, f.partner);
    assert_not_yet_heard(&w, f.child);

    w.meta.tick += 2 * TICKS_PER_DAY;
    step_at(&mut w, 7 * TICKS_PER_HOUR + 23);
    assert!(here(&w, f.partner) && here(&w, f.child), "both came back");

    // At the same morning both pairs can actually meet. Neither physical
    // separation nor unrelated work explains the widow's decision.
    for (p, col) in [(f.partner, 24), (suitor, 25), (a, 36), (b, 37)] {
        let who = at(&mut w, p);
        who.pos = TilePos::new(col, 30, 2);
        who.from = who.pos;
        who.path.clear();
        who.activity = Activity::Idle;
        who.idle_ticks = 40;
    }
    let mut absent = w.clone();
    at(&mut absent, b).pos = TilePos::new(51, 30, 2);
    let mut hearsay = w.clone();
    at(&mut hearsay, a).relationships.get_mut(&b).unwrap().met = 0;
    for arm in [&mut absent, &mut hearsay] {
        step_at(arm, 5 * TICKS_PER_HOUR);
        assert!(at(arm, a).partner.is_none() && at(arm, b).partner.is_none());
    }
    // The next morning's pairing.
    step_at(&mut w, 5 * TICKS_PER_HOUR);
    assert_eq!(at(&mut w, a).partner, Some(b), "others pair that morning");
    assert_eq!(at(&mut w, f.partner).partner, None, "the widowed do not");
    let now = w.meta.tick;
    assert!(forbids_pairing(at(&mut w, f.partner), now));
    // Many ticks on from the homecoming, each loss is still held once.
    assert_grieves(&w, f.partner, f.dead, Tie::Partner, died);
    assert_grieves(&w, f.child, f.dead, Tie::Parent, died);
}

#[test]
fn a_captive_grieves_once_let_go() {
    let (mut w, f, _) = valley();
    let site = w.overworld.sites[0].id;
    send_away(&mut w, f.partner);
    let now = w.meta.tick;
    let s = w.overworld.sites.iter_mut().find(|s| s.id == site).unwrap();
    s.captives.push((f.partner, now));
    let died = dies(&mut w, f.dead);
    assert_not_yet_heard(&w, f.partner);

    for _ in 0..60 {
        step_at(&mut w, 5 * TICKS_PER_HOUR + 17);
        if here(&w, f.partner) {
            break;
        }
    }
    assert!(here(&w, f.partner), "let go within two months");
    assert_grieves(&w, f.partner, f.dead, Tie::Partner, died);
}

#[test]
fn a_trader_grieves_once_the_caravan_is_home() {
    use hf_sim::expedition::Purpose;
    use hf_sim::items::ItemKind;
    let (mut w, _, _) = valley();
    let cid = w.communities[0].id;
    w.drop_item(ItemKind::Log, 40, TilePos::new(32, 30, 2));
    let site = w
        .overworld
        .sites
        .iter()
        .find(|s| s.wants.contains(&ItemKind::Log))
        .expect("a site that wants logs")
        .id;
    let id = hf_sim::systems::expedition::form_caravan(
        &mut w,
        cid,
        Purpose::Trade {
            site,
            carry: ItemKind::Log,
        },
    )
    .expect("caravan forms");
    for _ in 0..TICKS_PER_DAY {
        w.step();
        if !w.overworld.away.is_empty() {
            break;
        }
    }
    // The leader is paired with someone who stayed at home and dies while the party is away.
    let caravan = w.overworld.caravans.iter().find(|c| c.id == id).unwrap();
    let trader = *caravan.members.first().expect("the party left");
    let stayed = w
        .agents
        .iter()
        .find(|a| a.alive && !caravan.members.contains(&a.id))
        .expect("someone stayed")
        .id;
    at(&mut w, stayed).partner = Some(trader);
    at(&mut w, stayed).children.clear();
    let a = w
        .overworld
        .away
        .iter_mut()
        .find(|a| a.id == trader)
        .unwrap();
    a.partner = Some(stayed);
    a.relationships.entry(stayed).or_default().opinion = 0.9;
    let died = dies(&mut w, stayed);
    assert_not_yet_heard(&w, trader);

    for _ in 0..40 {
        step_at(&mut w, 6 * TICKS_PER_HOUR);
        if here(&w, trader) {
            break;
        }
    }
    assert!(here(&w, trader), "the party came back");
    assert_grieves(&w, trader, stayed, Tie::Partner, died);
}

#[test]
fn one_who_went_below_grieves_once_up() {
    use hf_sim::taken::{Outcome, Stage, Taken};
    let (mut w, f, ids) = valley();
    let taken_child = ids[4];
    let stand = at(&mut w, f.partner).pos;
    send_away(&mut w, taken_child);
    send_away(&mut w, f.partner);
    let now = w.meta.tick;
    w.gone_below.push(Taken {
        child: taken_child,
        community: w.communities[0].id,
        site: "the deep".into(),
        cavern: 0,
        taken: now,
        party: vec![f.partner],
        stand,
        since: now,
        back_at: now + 5 * TICKS_PER_DAY,
        stage: Stage::Down,
        opener: None,
        accused: Vec::new(),
        going_back: false,
    });
    let died = dies(&mut w, f.dead);
    assert_not_yet_heard(&w, f.partner);

    hf_sim::taken::settle(&mut w, 0, Outcome::NothingFound);
    w.step();
    assert_grieves(&w, f.partner, f.dead, Tie::Partner, died);
}

/// The same three kin, told at the death or after a spell away, carry the same loss.
#[test]
fn grief_heard_late_is_the_grief_felt_at_home() {
    let felt = |away: bool| {
        let (mut w, f, _) = valley();
        let kin = [f.partner, f.child, f.mother];
        if away {
            for k in kin {
                send_away(&mut w, k);
            }
        }
        dies(&mut w, f.dead);
        if away {
            w.agents.append(&mut w.overworld.away);
        }
        w.step();
        kin.map(|k| {
            let a = at(&mut w, k);
            let loss = a
                .bereaved
                .iter()
                .map(|b| (b.who, b.tie, b.bond.to_bits()))
                .collect::<Vec<_>>();
            let thought = a
                .thoughts
                .list
                .iter()
                .filter(|t| t.kind == ThoughtKind::LostSomeone)
                .map(|t| t.weight.to_bits())
                .collect::<Vec<_>>();
            let grief = a
                .feelings
                .list
                .iter()
                .filter(|x| x.kind == FeelingKind::Grief)
                .map(|x| (x.about, x.strength.to_bits()))
                .collect::<Vec<_>>();
            (loss, thought, grief)
        })
    };
    let home = felt(false);
    let ties: Vec<Tie> = home.iter().map(|k| k.0[0].1).collect();
    assert_eq!(ties, [Tie::Partner, Tie::Parent, Tie::Child]);
    assert_eq!(felt(true), home);
}

#[test]
fn grief_not_yet_heard_survives_a_save() {
    use hf_sim::chronicle::Chronicle;
    let (mut w, f, _) = valley();
    send_away(&mut w, f.partner);
    let died = dies(&mut w, f.dead);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("away.hfsave");
    hf_sim::save::write(&w, &mut Chronicle::in_memory().unwrap(), &path).unwrap();
    let mut w = hf_sim::save::read(&path).unwrap().0;
    assert_not_yet_heard(&w, f.partner);
    w.agents.append(&mut w.overworld.away);
    w.step();
    assert_grieves(&w, f.partner, f.dead, Tie::Partner, died);
}
