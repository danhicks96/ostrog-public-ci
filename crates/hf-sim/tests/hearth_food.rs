// The person who remembers disliking a food and going hungry can bring
// it up. A neighbor must be present to learn it and may disagree.
use hf_sim::body::{Part, PartState};
use hf_sim::culture::{Custom, CustomKind};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::{Activity, MemKind, Subject};
use hf_sim::systems::{act, culture, needs};
use hf_sim::time::{TICKS_PER_DAY as DAY, TICKS_PER_HOUR as HOUR};
use hf_sim::world::{gen::GenParams, Material};
use hf_sim::World;

const FRUIT: ItemKind = ItemKind::Berries;
struct Circle {
    w: World,
    hearth: TilePos,
    hunger: EventId,
    ids: [AgentId; 4],
}

fn meals(w: &mut World, i: usize, quality: f32) {
    let me = w.agents[i].id;
    let mut seen = Vec::new();
    for _ in 0..2 {
        let food = w.create_item(FRUIT, 1, ItemPlace::Carried(me), quality, "in hand");
        let a = &mut w.agents[i];
        a.needs.hunger = 0.01;
        a.activity = Activity::Eating {
            item: food,
            ticks_left: 1,
        };
        act::step(w);
        assert!(!w.items.iter().any(|it| it.id == food));
        let ate=w.events.pending.iter().find(|e|matches!(e.kind,EventKind::Ate{agent,item:Some(id),..} if agent==me && id==food)).unwrap();
        seen.push(ate.id);
        w.meta.tick += 1;
    }
    let a = &mut w.agents[i];
    a.memories.consolidate(w.meta.tick, false, false);
    let m = a
        .memories
        .long
        .iter()
        .find(|m| m.kind == MemKind::Meal && m.subject == Subject::Food(FRUIT))
        .unwrap();
    assert!(seen.iter().all(|id| m.origins.contains(id)) && m.strength > 0.5);
    assert!(if quality == 0.0 {
        m.valence < -0.5
    } else {
        m.valence > 0.5
    });
    a.activity = Activity::Idle;
    a.needs.hunger = 1.0;
}

impl Circle {
    fn new(quality: f32, opposite: bool) -> Self {
        Self::with_meals(quality, opposite, |w, q| meals(w, 0, q), |_| {})
    }
    fn with_meals(
        quality: f32,
        opposite: bool,
        before: impl FnOnce(&mut World, f32),
        after: impl FnOnce(&mut World),
    ) -> Self {
        let mut w = World::generate(92, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.tick = 8 * HOUR;
        w.meta.founding_site = TilePos::new(30, 30, 2);
        w.meta.autoplan = false;
        w.rebuild_caches();
        let ids: [AgentId; 4] = w.found_party(4).try_into().unwrap();
        let group = w.agents[0].community.unwrap();
        if culture::hearth_of(&w, group).is_none() {
            let home = w.communities[0].home;
            w.place_structure(
                hf_sim::structures::StructureKind::Hearth,
                home,
                Material::STONE_BLOCK,
                true,
            );
        }
        let hearth = culture::hearth_of(&w, group).unwrap();
        w.events.pending.clear();
        w.culture_log.clear();
        w.customs.clear();
        for (i, &id) in ids.iter().enumerate() {
            let a = &mut w.agents[i];
            assert_eq!(a.id, id);
            assert!(a.of_age(w.meta.tick));
            a.activity = Activity::Idle;
            a.path.clear();
            a.pos = hearth.offset(i as i32 - 1, 1, 0);
            a.memories = Default::default();
            a.relationships.clear();
            a.needs.hunger = 1.0;
            a.needs.thirst = 1.0;
            a.needs.rest = 1.0;
            a.needs.warmth = 1.0;
            if i > 0 {
                a.relate(ids[0], if i == 2 { -0.6 } else { 0.6 }, 0.8, w.meta.tick);
                w.agents[0].relate(id, 0.5, 0.8, w.meta.tick);
            }
        }
        w.agents[3].pos = hearth.offset(18, 18, 0);
        w.agents[3].activity = Activity::Sleeping {
            bed: None,
            until: 3 * DAY,
        };
        before(&mut w, quality);
        if opposite {
            meals(&mut w, 1, 1.0);
        }
        w.meta.tick = DAY + 5 * HOUR;
        w.agents[0].needs.hunger = 0.0201;
        assert!(!w.agents[0].needs.starving());
        needs::step(&mut w);
        assert!(w.agents[0].needs.starving());
        let hunger = w
            .events
            .pending
            .iter()
            .find(|e| matches!(e.kind,EventKind::Starving{agent} if agent==ids[0]))
            .unwrap()
            .id;
        assert!(w.agents[0]
            .memories
            .short
            .iter()
            .any(|m| m.kind == MemKind::Hardship && m.event == Some(hunger)));
        after(&mut w);
        w.last_events = w.events.drain();
        culture::observe(&mut w);
        assert!(w.culture_log.iter().any(|row| row.0 == hunger));
        w.meta.tick = DAY + 6 * HOUR;
        Self {
            w,
            hearth,
            hunger,
            ids,
        }
    }
    fn dawn(&mut self) {
        culture::step(&mut self.w);
    }
    fn evening(&mut self, day: u64) {
        self.w.meta.tick = day * DAY + 19 * HOUR + HOUR / 2;
        self.w.events.pending.clear();
        self.w.agents[0].needs.hunger = 1.0;
        culture::step(&mut self.w);
    }
    fn practice(&self) -> Option<&Custom> {
        self.w
            .customs
            .iter()
            .find(|c| c.origin == self.hunger && c.kind == CustomKind::FoodTaboo(FRUIT))
    }
    fn factors(&self) -> [f32; 4] {
        std::array::from_fn(|i| culture::food_factor(&self.w, &self.w.agents[i], FRUIT))
    }
    fn pending(&self) -> bool {
        self.w.communities[0]
            .proposals
            .iter()
            .any(|p| p.origin == self.hunger && p.kind == CustomKind::FoodTaboo(FRUIT))
    }
}

#[test]
fn evidence_hearth_waits_for_the_speaker() {
    let mut c = Circle::new(0., false);
    c.dawn();
    c.w.agents[0].pos = c.hearth.offset(18, 17, 0);
    c.evening(1);
    assert!(c.practice().is_none());
    assert_eq!(c.factors(), [1.; 4]);
    assert!(c.pending());
    c.w.agents[0].pos = c.hearth.offset(-1, 1, 0);
    c.evening(2);
    assert_eq!(c.factors(), [0.25, 0.25, 1., 1.]);
}

#[test]
fn evidence_hearth_no_diagnosis_or_forced_assent() {
    let mut c = Circle::new(0., false);
    c.dawn();
    c.evening(1);
    let q = c.practice().unwrap();
    assert_eq!(q.proposer, Some(c.ids[0]));
    assert!(!q.narrative.contains("fell ill"));
    assert_eq!(q.adopted_by, vec![c.ids[0], c.ids[1]]);
    assert_eq!(q.heard_not_taken, vec![(c.ids[2], c.w.meta.tick)]);
    assert_eq!(c.factors(), [0.25, 0.25, 1., 1.]);
    assert!(!c.pending());
}

#[test]
fn evidence_hearth_absent_hardship_memory() {
    let mut c = Circle::new(0., false);
    c.w.agents[0]
        .memories
        .short
        .retain(|m| m.event != Some(c.hunger));
    c.dawn();
    c.evening(1);
    assert!(!c.pending() && c.practice().is_none());
}
#[test]
fn evidence_hearth_meal_without_a_source() {
    let mut c = Circle::new(0., false);
    for m in &mut c.w.agents[0].memories.long {
        m.origins.clear();
    }
    c.dawn();
    c.evening(1);
    assert!(!c.pending() && c.practice().is_none());
}
#[test]
fn evidence_hearth_no_reach_into_tomorrow() {
    let mut c = Circle::new(0., false);
    c.w.culture_log
        .iter_mut()
        .find(|e| e.0 == c.hunger)
        .unwrap()
        .1 += DAY;
    c.dawn();
    c.evening(1);
    assert!(!c.pending() && c.practice().is_none());
}
#[test]
fn evidence_hearth_checks_memory_again_before_speaking() {
    let mut c = Circle::new(0., false);
    c.dawn();
    c.w.agents[0].memories.long.clear();
    c.evening(1);
    assert!(c.practice().is_none());
}
#[test]
fn evidence_hearth_opposite_experience_can_outweigh_trust() {
    let mut c = Circle::new(0., true);
    c.dawn();
    c.evening(1);
    let q = c.practice().unwrap();
    assert_eq!(q.proposer, Some(c.ids[0]));
    assert_eq!(q.adopted_by, vec![c.ids[0]]);
    assert!(q.heard_not_taken.contains(&(c.ids[1], c.w.meta.tick)));
    assert_eq!(c.factors(), [0.25, 1., 1., 1.]);
}
#[test]
fn evidence_hearth_clean_negative() {
    let mut c = Circle::new(1., false);
    c.dawn();
    c.evening(1);
    assert!(!c.pending() && c.practice().is_none());
    assert_eq!(c.factors(), [1.; 4]);
}

#[test]
fn evidence_hearth_only_when_able_to_hear() {
    for state in 0..3 {
        let mut c = Circle::new(0., false);
        c.dawn();
        match state {
            0 => c.w.agents[1].activity = Activity::Down { until: 2 * DAY },
            1 => {
                c.w.agents[1].activity = Activity::Sleeping {
                    bed: None,
                    until: 2 * DAY,
                }
            }
            _ => {
                for ear in [Part::EAR_L, Part::EAR_R] {
                    c.w.agents[1].body.parts.insert(ear, PartState::Lost);
                }
            }
        }
        c.evening(1);
        assert_eq!(c.factors(), [0.25, 1., 1., 1.]);
        assert!(!c
            .practice()
            .unwrap()
            .heard_not_taken
            .iter()
            .any(|r| r.0 == c.ids[1]));
        if state < 2 {
            c.w.agents[1].activity = Activity::Idle;
            c.evening(2);
            assert_eq!(c.factors(), [0.25, 0.25, 1., 1.]);
        }
    }
}

fn late_listener(reload: bool, watch: bool) -> String {
    use hf_sim::save::{self, snapshot::Snapshot};
    let mut c = Circle::new(0., false);
    c.w.trace_why(watch.then_some(c.ids[0]));
    c.dawn();
    if reload {
        c.w = save::decode(&save::encode(&Snapshot::capture(&c.w)).unwrap())
            .unwrap()
            .restore();
    }
    c.evening(1);
    assert_eq!(c.factors(), [0.25, 0.25, 1., 1.]);
    let order = c.practice().unwrap().id.0;
    if reload {
        c.w = save::decode(&save::encode(&Snapshot::capture(&c.w)).unwrap())
            .unwrap()
            .restore();
    }
    c.w.trace_why(watch.then_some(c.ids[3]));
    c.w.agents[3].activity = Activity::Idle;
    c.w.agents[3].pos = c.hearth.offset(0, -1, 0);
    for day in 2..=3 {
        c.evening(day);
        assert_eq!(c.factors(), [0.25, 0.25, 1., 0.25]);
        let n=c.w.events.pending.iter().filter(|e|matches!(e.kind,EventKind::CustomAdopted{custom,agent,..}if custom==order&&agent==c.ids[3])).count();
        assert_eq!(n, usize::from(day == 2));
    }
    hf_sim::digest::digest(&c.w)
}
#[test]
fn evidence_hearth_later_hearing_once_after_restore() {
    let normal = late_listener(false, false);
    assert_eq!(normal, late_listener(true, false));
    assert_eq!(normal, late_listener(false, true));
}

fn heard_once() -> Circle {
    let mut c = Circle::new(0., false);
    c.dawn();
    c.evening(1);
    assert_eq!(
        c.factors(),
        [0.25, 0.25, 1., 1.],
        "INCONCLUSIVE first hearing"
    );
    let q = c.practice().unwrap();
    assert!(q.heard_not_taken.contains(&(c.ids[2], c.w.meta.tick)));
    let p = &c.w.communities[0].food_advice[0];
    assert_eq!(p.custom, Some(q.id));
    assert_eq!(p.replies.len(), 2);
    assert!(p.replies.iter().any(|r| r.accepted
        && r.speaker == c.ids[0]
        && r.listener == c.ids[1]
        && r.tick == c.w.meta.tick
        && r.at == c.w.agents[1].pos));
    c
}
fn relay(c: &mut Circle) {
    use hf_sim::save::{self, snapshot::Snapshot};
    c.w.agents[0].pos = c.hearth.offset(17, 9, 0);
    c.w.agents[3].activity = Activity::Idle;
    c.w.agents[3].pos = c.hearth.offset(0, -1, 0);
    c.w.agents[3].relate(c.ids[1], 0.6, 0.8, c.w.meta.tick);
    c.w = save::decode(&save::encode(&Snapshot::capture(&c.w)).unwrap())
        .unwrap()
        .restore();
    c.evening(2);
}
#[test]
fn chain_relay_and_reconsider_at_a_new_hearing() {
    let mut c = heard_once();
    c.w.agents[2].relate(c.ids[3], 0.6, 0.8, c.w.meta.tick);
    relay(&mut c);
    assert_eq!(
        c.factors(),
        [0.25, 0.25, 1., 0.25],
        "INCONCLUSIVE first relay"
    );
    assert!(c.w.communities[0].food_advice[0]
        .replies
        .iter()
        .any(|r| r.accepted
            && r.speaker == c.ids[1]
            && r.listener == c.ids[3]
            && r.tick == c.w.meta.tick
            && r.at == c.w.agents[3].pos));
    c.w.agents[1].pos = c.hearth.offset(17, 9, 0);
    let interval = culture::HEARTH_RETELL / DAY;
    c.evening(interval);
    assert_eq!(c.factors(), [0.25, 0.25, 1., 0.25]);
    c.evening(interval + 1);
    assert_eq!(c.factors(), [0.25; 4]);
    let p = &c.w.communities[0].food_advice[0];
    assert_eq!(p.replies.len(), 3);
    assert!(p.replies.iter().any(|r| r.accepted
        && r.speaker == c.ids[3]
        && r.listener == c.ids[2]
        && r.tick == c.w.meta.tick));
    assert!(c.practice().unwrap().heard_not_taken.is_empty());
}

#[test]
fn chain_legacy_unsubstantiated_or_future_holder_cannot_relay() {
    for mode in 0..3 {
        let mut c = heard_once();
        let records = &mut c.w.communities[0].food_advice;
        match mode {
            0 => records.clear(),
            1 => records[0].replies.retain(|r| r.listener != c.ids[1]),
            _ => {
                records[0]
                    .replies
                    .iter_mut()
                    .find(|r| r.listener == c.ids[1])
                    .unwrap()
                    .tick = 3 * DAY
            }
        }
        relay(&mut c);
        assert_eq!(c.factors(), [0.25, 0.25, 1., 1.], "mode {mode}");
        assert!(!c
            .practice()
            .unwrap()
            .heard_not_taken
            .iter()
            .any(|r| r.0 == c.ids[3]));
    }
}

#[test]
fn chain_a_dissenter_is_not_the_source_of_an_acceptance() {
    let mut c = heard_once();
    let rec = c.w.communities[0].food_advice[0]
        .replies
        .iter_mut()
        .find(|r| r.listener == c.ids[1])
        .unwrap();
    rec.speaker = c.ids[2];
    relay(&mut c);
    assert_eq!(c.factors(), [0.25, 0.25, 1., 1.]);
}

fn breakfast(
    agrees: bool,
    hand: bool,
    alternative: bool,
    enhanced: bool,
    reload: bool,
    watch: bool,
) -> (ItemKind, String) {
    use hf_sim::{
        mind::knowledge::Known,
        save::{self, snapshot::Snapshot},
        systems::{decide, movement},
    };
    let mut c = Circle::new(0., false);
    if enhanced {
        c.w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    }
    let target = c.ids[1];
    if watch {
        c.w.trace_why(Some(target));
    }
    c.dawn();
    c.w.agents[1]
        .relationships
        .get_mut(&c.ids[0])
        .unwrap()
        .opinion = if agrees { 0.6 } else { -0.6 };
    c.evening(1);
    assert_eq!(
        c.practice().unwrap().adopted_by.contains(&target),
        agrees,
        "INCONCLUSIVE membership"
    );
    assert_eq!(c.factors()[1], if agrees { 0.25 } else { 1.0 });
    let mut w = c.w;
    w.meta.tick = 2 * DAY + 11 * HOUR;
    w.events.pending.clear();
    w.items.retain(|it| !it.kind.is_food());
    for a in &mut w.agents {
        if a.id == target {
            a.activity = Activity::Idle;
            a.idle_ticks = 0;
            a.needs.hunger = 0.065;
            a.needs.thirst = 1.0;
            a.needs.rest = 1.0;
            a.needs.warmth = 1.0;
            a.knowledge = Default::default();
        } else {
            a.activity = Activity::Sleeping {
                bed: None,
                until: 3 * DAY,
            };
        }
    }
    let me = w.agents[1].pos;
    let fruit = w.create_item(
        FRUIT,
        1,
        if hand {
            ItemPlace::Carried(target)
        } else {
            ItemPlace::Ground(me)
        },
        0.8,
        "breakfast",
    );
    if !hand {
        w.agents[1]
            .knowledge
            .note(Known::Item(fruit), me, w.meta.tick, FRUIT as u16);
    }
    let other = if alternative {
        let p = me.offset(10, 0, 0);
        let id = w.create_item(ItemKind::Root, 1, ItemPlace::Ground(p), 0.8, "breakfast");
        w.agents[1]
            .knowledge
            .note(Known::Item(id), p, w.meta.tick, ItemKind::Root as u16);
        Some(id)
    } else {
        None
    };
    if reload {
        w = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
            .unwrap()
            .restore();
    }
    w.trace_why(watch.then_some(target));
    w.rebuild_caches();
    w.ensure_nav();
    if alternative {
        assert!(
            w.nav.as_ref().unwrap().reach(me, me.offset(10, 0, 0)),
            "INCONCLUSIVE path"
        );
    }
    assert_eq!(w.agents[1].id, target);
    decide::step(&mut w);
    let intended = match &w.agents[1].activity {
        Activity::Going { then, .. } => then.as_ref(),
        a => a,
    };
    let Activity::Eating { item, .. } = intended else {
        panic!("INCONCLUSIVE meal not chosen {intended:?}")
    };
    let selected = *item;
    for _ in 0..1200 {
        movement::step(&mut w);
        act::step(&mut w);
        if w.events
            .pending
            .iter()
            .any(|e| matches!(e.kind,EventKind::Ate{agent,..}if agent==target))
        {
            break;
        }
        w.meta.tick += 1;
    }
    let consumed: Vec<_> = w
        .events
        .pending
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Ate {
                agent,
                item: Some(id),
                ..
            } if agent == target => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(
        consumed,
        vec![selected],
        "INCONCLUSIVE choice was not consumed"
    );
    assert!(!w.items.iter().any(|it| it.id == selected));
    if let Some(id) = other {
        let left = if selected == fruit { id } else { fruit };
        assert!(w.items.iter().any(|it| it.id == left && it.count == 1));
    }
    let actual = if selected == fruit {
        FRUIT
    } else {
        assert_eq!(Some(selected), other);
        ItemKind::Root
    };
    eprintln!("support={agrees} held={hand} alternative={alternative} enhanced={enhanced} actor={target:?} consumed={selected:?} kind={actual:?} tick={}",w.meta.tick);
    (actual, hf_sim::digest::digest(&w))
}

fn check_breakfast(hand: bool, enhanced: bool) {
    let (declined, _) = breakfast(false, hand, true, enhanced, false, false);
    assert_eq!(declined, FRUIT, "INCONCLUSIVE ordinary meal control");
    let (only, _) = breakfast(true, hand, false, enhanced, false, false);
    assert_eq!(only, FRUIT, "no ban when hungry");
    let normal = breakfast(true, hand, true, enhanced, false, false);
    assert_eq!(
        normal.0,
        ItemKind::Root,
        "agreement should influence an actual choice"
    );
    assert_eq!(normal, breakfast(true, hand, true, enhanced, true, true));
}

#[test]
fn breakfast_ground() {
    check_breakfast(false, false);
}
#[test]
fn breakfast_held() {
    check_breakfast(true, false);
}
#[test]
fn breakfast_ground_enhanced() {
    check_breakfast(false, true);
}
#[test]
fn breakfast_held_enhanced() {
    check_breakfast(true, true);
}

fn described(all: bool) -> (String, Vec<String>, String) {
    let mut c = Circle::new(0., !all);
    if all {
        c.w.agents[2]
            .relationships
            .get_mut(&c.ids[0])
            .unwrap()
            .opinion = 0.6;
        c.w.agents[3].pos = c.hearth.offset(0, -1, 0);
        c.w.agents[3].activity = Activity::Idle;
    }
    c.dawn();
    c.evening(1);
    let practice = c.practice().expect("INCONCLUSIVE no custom");
    let community = practice.community;
    let expected = if all { 4 } else { 1 };
    assert_eq!(
        practice.adopted_by.len(),
        expected,
        "INCONCLUSIVE actual holders"
    );
    assert_eq!(practice.heard_not_taken.len(), if all { 0 } else { 2 });
    let ev =
        c.w.events
            .pending
            .iter()
            .find(|e| matches!(e.kind,EventKind::CustomFormed{custom,..} if custom==practice.id.0))
            .unwrap();
    let EventKind::CustomFormed { agreed, .. } = &ev.kind else {
        unreachable!()
    };
    assert_eq!(*agreed as usize, expected, "keep historical total");
    let before = hf_sim::digest::digest(&c.w);
    let label = practice.label();
    let words = hf_sim::view::narrate::line(&c.w, ev);
    let public = culture::identity_lines(&c.w, community, &[]);
    eprintln!("holders={expected} narrative={words:?} label={label} collective={public:?}");
    assert_eq!(before, hf_sim::digest::digest(&c.w));
    (label, public, words)
}
#[test]
fn reporting_collective_identity_requires_common_practice() {
    let (label, own, _) = described(true);
    assert!(
        own.contains(&label),
        "INCONCLUSIVE absence of shared identity"
    );
    let (label, alone, _) = described(false);
    assert!(
        !alone.contains(&label),
        "an unheard warning is not a community rule"
    );
}
#[test]
fn reporting_counts_the_proposer_only_once() {
    let (_, _, words) = described(false);
    assert!(!words.contains("1 agreed"), "nobody else agreed");
    assert!(words.ends_with("Only the speaker took it up."), "{words}");
    let (_, _, shared) = described(true);
    assert!(shared.ends_with("4 people took it up in all."), "{shared}");
}
#[test]
fn reporting_avoidance_is_not_an_absolute_prohibition() {
    let (label, _, _) = described(true);
    assert!(
        !label.starts_with("eat no "),
        "the last available food can still be eaten"
    );
}

#[test]
fn holder_refusal_and_absence_remain_distinct_in_the_record() {
    let mut c = heard_once();
    let x = c.practice().unwrap();
    let ev =
        c.w.events
            .pending
            .iter()
            .find(|e| matches!(e.kind,EventKind::CustomFormed{custom,..} if custom==x.id.0))
            .unwrap()
            .clone();
    let words = hf_sim::view::narrate::line(&c.w, &ev);
    assert!(words.contains("2 people took it up in all"));
    assert_eq!(x.adopted_by, [c.ids[0], c.ids[1]]);
    assert!(matches!(
        ev.kind,
        EventKind::CustomFormed { proposer: Some(p), agreed: 2, origin, .. }
            if p == c.ids[0] && origin == c.hunger
    ));
    let mut history = hf_sim::chronicle::Chronicle::in_memory().unwrap();
    assert_eq!(history.record(std::slice::from_ref(&ev)).unwrap(), 1);
    assert_eq!(x.member_note(c.ids[0]), "");
    assert_eq!(x.member_note(c.ids[1]), "");
    assert_eq!(x.member_note(c.ids[2]), " (heard and declined)");
    assert_eq!(x.member_note(c.ids[3]), " (no recorded hearing)");
    relay(&mut c);
    let x = c.practice().unwrap();
    assert_eq!(x.adopted_by.len(), 3);
    assert_eq!(x.member_note(c.ids[3]), "");
    let later: Vec<_> =
        c.w.events
            .pending
            .iter()
            .filter(|event| {
                matches!(
                    event.kind,
                    EventKind::CustomAdopted { agent, custom, origin, .. }
                        if agent == c.ids[3] && custom == x.id.0 && origin == c.hunger
                )
            })
            .collect();
    assert_eq!(later.len(), 1);
    assert!(later[0].id > ev.id && later[0].tick > ev.tick);
    assert!(!c
        .w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::CustomFormed { custom, .. } if custom == x.id.0)));
    let (_, tick, detail) = history.row(ev.id).unwrap().unwrap();
    assert_eq!(tick, ev.tick);
    let stored: EventKind = serde_json::from_str(&detail).unwrap();
    assert_eq!(stored, ev.kind);
    assert!(!culture::identity_lines(&c.w, x.community, &[]).contains(&x.label()));
    assert_eq!(hf_sim::view::narrate::line(&c.w, &ev), words);
}

fn incidence(offset: i32) {
    use hf_sim::structures::StructureKind;
    let mut c = Circle::new(0., false);
    let home = c.w.communities[0].home;
    let id = c.w.communities[0].id;
    c.w.structures.retain(|s| s.kind != StructureKind::Hearth);
    let fire = home.offset(offset, 0, 0);
    c.w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, true);
    c.w.rebuild_caches();
    assert_eq!(culture::hearth_of(&c.w, id), Some(fire));
    for i in 0..3 {
        let at = fire.offset(i as i32 - 1, 1, 0);
        assert!(c.w.grid.walkable(at));
        c.w.agents[i].pos = at;
    }
    c.dawn();
    assert!(c.pending());
    c.evening(1);
    let x = c.practice().expect("a real hearing");
    assert_eq!(x.proposer, Some(c.ids[0]));
    assert_eq!(x.adopted_by, vec![c.ids[0], c.ids[1]]);
    let r = &c.w.communities[0].food_advice[0];
    assert_eq!(r.replies.len(), 2);
    for reply in &r.replies {
        assert_eq!(reply.speaker, c.ids[0]);
        let who = c.w.agents.iter().find(|a| a.id == reply.listener).unwrap();
        assert_eq!((reply.tick, reply.at), (c.w.meta.tick, who.pos));
    }
    let rows:Vec<_>=c.w.events.pending.iter().filter(|e|matches!(&e.kind,EventKind::CustomFormed{community,custom,origin,proposer,..} if *community==id && *custom==x.id.0 && *origin==c.hunger && *proposer==Some(c.ids[0]))).collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].tick, c.w.meta.tick);
    assert_eq!(rows[0].at, Some(fire));
}
#[test]
fn incidence_at_home() {
    incidence(0);
}
#[test]
fn incidence_at_a_different_hearth() {
    incidence(12);
}
#[test]
fn incidence_without_a_hearth_expires() {
    let mut c = Circle::new(0., false);
    c.w.structures
        .retain(|s| s.kind != hf_sim::structures::StructureKind::Hearth);
    c.dawn();
    c.evening(1);
    assert!(c.pending() && c.practice().is_none());
    assert_eq!(c.factors(), [1.; 4]);
    assert!(c.w.communities[0].food_advice[0].replies.is_empty());
    c.w.meta.tick = (culture::PROPOSAL_DAYS + 2) * DAY + 6 * HOUR;
    c.dawn();
    assert!(!c.pending() && c.practice().is_none());
    assert!(c.w.communities[0].food_advice.is_empty());
}

fn extra_meal(w: &mut World) -> EventId {
    let id = w.agents[0].id;
    let food = w.create_item(FRUIT, 1, ItemPlace::Carried(id), 0.0, "in hand");
    w.agents[0].activity = Activity::Eating {
        item: food,
        ticks_left: 1,
    };
    let first = w.events.pending.len();
    act::step(w);
    let ate = w.events.pending[first..]
        .iter()
        .find(
            |e| matches!(e.kind,EventKind::Ate{agent,item:Some(item),..} if agent==id&&item==food),
        )
        .unwrap()
        .id;
    w.agents[0].activity = Activity::Idle;
    assert!(w.agents[0]
        .memories
        .short
        .iter()
        .any(|r| r.event == Some(ate)
            && r.kind == MemKind::Meal
            && r.subject == Subject::Food(FRUIT)));
    ate
}

fn reloaded(c: &mut Circle) {
    use hf_sim::{
        digest::digest,
        save::{self, snapshot::Snapshot},
    };
    let digest_before = digest(&c.w);
    let bytes = save::encode(&Snapshot::capture(&c.w)).unwrap();
    c.w = save::decode(&bytes).unwrap().restore();
    assert_eq!(digest(&c.w), digest_before);
}

#[test]
fn consolidation_at_hearing_keeps_the_event_boundary_after_six_sources() {
    for (pairs, later) in [(3, false), (1, true), (3, true)] {
        let mut c = Circle::with_meals(
            0.,
            false,
            |w, q| {
                for _ in 0..pairs {
                    meals(w, 0, q)
                }
            },
            |_| {},
        );
        c.dawn();
        assert!(c.pending());
        let remembered = |w: &World| {
            w.agents[0]
                .memories
                .long
                .iter()
                .find(|m| m.kind == MemKind::Meal && m.subject == Subject::Food(FRUIT))
                .unwrap()
                .clone()
        };
        let old = remembered(&c.w);
        assert_eq!(old.origins.len(), 2 * pairs);
        if later {
            c.w.meta.tick = DAY + 8 * HOUR;
            let ate = extra_meal(&mut c.w);
            assert!(ate > c.hunger);
            c.w.meta.tick += 1;
            c.w.agents[0]
                .memories
                .consolidate(c.w.meta.tick, false, false);
            let new = remembered(&c.w);
            assert_eq!(new.reinforced, old.reinforced + 1);
            assert!(new.last > old.last && new.strength > 0.5 && new.valence < -0.5);
        }
        reloaded(&mut c);
        c.evening(1);

        assert_eq!(
            c.practice().is_some(),
            !later,
            "meal after the hardship was admitted"
        );
        assert_eq!(c.pending(), later);
        assert_eq!(
            c.factors(),
            if later { [1.; 4] } else { [0.25, 0.25, 1., 1.] }
        );
    }
}

#[test]
fn consolidation_at_dawn_orders_five_real_meals_across_a_same_tick_trigger() {
    for later in [false, true] {
        let mut c = Circle::with_meals(
            0.,
            false,
            |w, _| {
                for _ in 0..4 {
                    extra_meal(w);
                    w.meta.tick += 1;
                }
                w.meta.tick = DAY + 5 * HOUR;
                if !later {
                    extra_meal(w);
                }
            },
            |w| {
                if later {
                    extra_meal(w);
                }
                w.meta.tick += 1;
                w.agents[0].memories.consolidate(w.meta.tick, false, false);
            },
        );
        let first =
            c.w.last_events
                .iter()
                .filter(|row| matches!(row.kind,EventKind::Ate{agent,..} if agent==c.ids[0]))
                .collect::<Vec<_>>();
        assert_eq!(first.len(), 5);
        assert_eq!(first[4].tick, DAY + 5 * HOUR);
        assert_eq!(first[4].id > c.hunger, later);

        reloaded(&mut c);
        c.dawn();
        let pending = c.pending();
        c.evening(1);

        assert_eq!(
            (pending, c.practice().is_some()),
            (!later, !later),
            "source order lost at consolidation"
        );
        assert_eq!(
            c.factors(),
            if later { [1.; 4] } else { [0.25, 0.25, 1., 1.] }
        );
    }
}

fn lose_cut(w: &mut World) {
    let mut old = serde_json::to_value(&w.agents[0].memories).unwrap();
    old.as_object_mut().unwrap().remove("meal_bounds");
    w.agents[0].memories = serde_json::from_value(old).unwrap();
}

fn full_sample(lifetime: bool) -> Circle {
    Circle::with_meals(
        0.,
        false,
        |w, q| {
            if lifetime {
                for _ in 0..3 {
                    meals(w, 0, q);
                }
            } else {
                for _ in 0..4 {
                    extra_meal(w);
                    w.meta.tick += 1;
                }
            }
            extra_meal(w);
            w.meta.tick += 1;
            w.agents[0].memories.consolidate(w.meta.tick, false, false);
        },
        |_| {},
    )
}

fn verify_citation(lifetime: bool) {
    let mut c = full_sample(lifetime);
    let events =
        c.w.last_events
            .iter()
            .filter_map(|e| {
                matches!(e.kind, EventKind::Ate{agent, ..} if agent == c.ids[0]).then_some(e.id)
            })
            .collect::<Vec<_>>();
    let n = if lifetime { 6 } else { 4 };
    assert_eq!(events.len(), n + 1);
    let last = *events.last().unwrap();
    assert!(last < c.hunger);
    let taste = c.w.agents[0]
        .memories
        .long
        .iter()
        .find(|m| m.kind == MemKind::Meal && m.subject == Subject::Food(FRUIT))
        .unwrap();
    assert_eq!(taste.origins, events[..n]);
    assert!(taste.valence < -0.5 && taste.strength > 0.5);
    reloaded(&mut c);
    c.dawn();
    assert!(c.pending());
    let proposal = c.w.communities[0]
        .food_advice
        .iter()
        .find(|q| q.hunger == c.hunger)
        .unwrap()
        .meal;
    reloaded(&mut c);
    c.evening(1);
    assert!(c.practice().is_some());
    assert_eq!(c.factors(), [0.25, 0.25, 1., 1.]);
    let receipt = c.w.communities[0]
        .food_advice
        .iter()
        .find(|q| q.custom == c.practice().map(|x| x.id))
        .unwrap()
        .meal;
    assert_eq!(
        (proposal, receipt),
        (last, last),
        "the last actual meal is outside the display sample"
    );
}

#[test]
fn cite_the_last_contributor_to_a_full_group() {
    verify_citation(false);
}

#[test]
fn cite_the_last_contributor_to_a_reinforced_memory() {
    verify_citation(true);
}

fn unknown_cut(fresh: bool) {
    let mut c = Circle::with_meals(
        0.,
        false,
        |w, q| {
            for _ in 0..3 {
                meals(w, 0, q);
            }
            lose_cut(w);
            if fresh {
                extra_meal(w);
                w.meta.tick += 1;
                w.agents[0].memories.consolidate(w.meta.tick, false, false);
            }
        },
        |_| {},
    );
    let m = c.w.agents[0]
        .memories
        .long
        .iter()
        .find(|m| m.kind == MemKind::Meal)
        .unwrap();
    assert_eq!(m.origins.len(), 6);
    assert!(m.strength > 0.5 && m.valence < -0.5 && m.last < DAY + 5 * HOUR);
    reloaded(&mut c);
    c.dawn();
    let pending = c.pending();
    c.evening(1);
    assert_eq!(
        (pending, c.practice().is_some()),
        (false, false),
        "an incomplete meal history cannot authenticate a proposal"
    );
    assert_eq!(c.factors(), [1.; 4]);
}

#[test]
fn no_citation_from_a_legacy_sample_alone() {
    unknown_cut(false);
}

#[test]
fn one_more_meal_does_not_identify_missing_legacy_contributors() {
    unknown_cut(true);
}

#[test]
fn one_sour_record_without_an_event_breaks_the_chain() {
    let mut c = Circle::with_meals(
        0.,
        false,
        |w, _| {
            for _ in 0..5 {
                extra_meal(w);
                w.meta.tick += 1;
            }
            let r = w.agents[0]
                .memories
                .short
                .iter_mut()
                .rev()
                .find(|m| m.kind == MemKind::Meal)
                .unwrap();
            assert!(r.event.take().is_some());
            w.agents[0].memories.consolidate(w.meta.tick, false, false);
        },
        |_| {},
    );
    reloaded(&mut c);
    c.dawn();
    assert!(!c.pending());
    c.evening(1);
    assert!(c.practice().is_none());
}

#[test]
fn a_visible_old_taste_is_preserved_without_backdating_a_warning() {
    let mut c = Circle::with_meals(
        0.,
        false,
        |w, q| {
            for _ in 0..3 {
                meals(w, 0, q);
            }
        },
        |w| {
            w.meta.tick += 1;
            extra_meal(w);
            w.agents[0].memories.consolidate(w.meta.tick, false, false);
        },
    );
    let taste = c.w.agents[0]
        .memories
        .long
        .iter()
        .find(|m| m.kind == MemKind::Meal)
        .unwrap();
    assert_eq!(taste.origins.len(), 6);
    assert!(taste.origins.iter().all(|&id| id < c.hunger));
    let valence = taste.valence;
    lose_cut(&mut c.w);
    reloaded(&mut c);
    assert!(c.w.agents[0]
        .memories
        .long
        .iter()
        .any(|m| m.kind == MemKind::Meal && m.valence == valence && valence < -0.5));
    c.dawn();
    assert!(!c.pending());
    c.evening(1);
    assert!(c.practice().is_none());
}
