//! #1653: crows rising over a band on the road are read only by someone who can see them. A
//! person with no sight at all is not credited with seeing them and does not use up the band's one
//! warning; one who can see still reads it, and one eye is enough.

use hf_sim::body::{Part, PartState};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::threat::{Band, BandState};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const BAND: u32 = 7;

fn at(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn band(members: Vec<AgentId>, tick: u64, w: &World) -> Band {
    Band {
        id: BAND,
        site: w.overworld.sites[0].id,
        site_name: "Tollmoor".into(),
        members,
        size: 1,
        camp: TilePos::new(8, 8, 2),
        state: BandState::Approaching,
        formed: tick,
        want: 18,
        taken: 0,
        lost: 0,
        sighted: false,
        welcomed: false,
        pursuits: Vec::new(),
        raiders: Vec::new(),
        rations: Vec::new(),
        envoys: Vec::new(),
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: Vec::new(),
        heard: Vec::new(),
        host: false,
        captives: Vec::new(),
    }
}

/// Two devout people outdoors and awake, 20 and 19 tiles from a walker of an approaching band;
/// a third far out of range. The first listed is `ids[0]`.
fn road(seed: u64) -> (World, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    for (k, x) in [(0, 35), (1, 36)] {
        let i = at(&w, ids[k]);
        w.agents[i].pos = w.grid.surface(x, 30);
        w.agents[i]
            .beliefs
            .hold(Topic::DeitySigns, 0.8, 0.7, Source::Culture(0), 0);
    }
    let far = at(&w, ids[2]);
    w.agents[far].pos = w.grid.surface(2, 2);
    let walker = at(&w, ids[3]);
    w.agents[walker].pos = w.grid.surface(55, 30);
    w.agents[walker].community = None;
    w.agents[walker].band = Some(BAND);
    let tick = w.meta.tick;
    let b = band(vec![ids[3]], tick, &w);
    w.bands.push(b);
    (w, ids)
}

fn blind(w: &mut World, id: AgentId) {
    let i = at(w, id);
    for e in [Part::EYE_L, Part::EYE_R] {
        w.agents[i].body.parts.insert(e, PartState::Lost);
    }
}

/// The readers of any crows omen over one day of hourly checks, in order.
fn day(w: &mut World) -> Vec<AgentId> {
    let start = (w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY;
    let mut out = Vec::new();
    for h in 0..24 {
        w.meta.tick = start + h * TICKS_PER_HOUR + 53;
        w.last_events.clear();
        w.events.drain();
        hf_sim::omens::observe(w);
        for e in &w.events.pending {
            if let EventKind::Omen { reader, of, .. } = &e.kind {
                if of.contains("crows") {
                    out.push(*reader);
                }
            }
        }
    }
    out
}

const SEEDS: [u64; 3] = [65301, 65302, 65303];

#[test]
fn with_sight_the_first_listed_reads_the_crows() {
    for seed in SEEDS {
        let (mut w, ids) = road(seed);
        assert_eq!(day(&mut w), vec![ids[0]], "seed {seed}");
        assert!(w.faith.foretold.contains(&BAND), "seed {seed}");
    }
}

#[test]
fn a_person_who_cannot_see_does_not_spend_the_warning_for_one_who_can() {
    for seed in SEEDS {
        let (mut w, ids) = road(seed);
        blind(&mut w, ids[0]);
        assert_eq!(
            day(&mut w),
            vec![ids[1]],
            "seed {seed}: the one who can see reads it"
        );
        assert!(w.faith.foretold.contains(&BAND), "seed {seed}");
        // And only once.
        assert!(
            day(&mut w).is_empty(),
            "seed {seed}: the band is already foretold"
        );
    }
}

#[test]
fn nobody_who_can_see_means_no_warning_and_none_used_up() {
    for seed in SEEDS {
        let (mut w, ids) = road(seed);
        blind(&mut w, ids[0]);
        blind(&mut w, ids[1]);
        assert!(day(&mut w).is_empty(), "seed {seed}: nobody saw the crows");
        assert!(
            !w.faith.foretold.contains(&BAND),
            "seed {seed}: the warning is not used up"
        );
        for id in [ids[0], ids[1]] {
            let a = &w.agents[at(&w, id)];
            assert_eq!(
                a.feelings.of(hf_sim::mind::feelings::FeelingKind::Fear),
                0.0
            );
        }
        // Someone who can see comes along: the same band can still be foretold.
        let i = at(&w, ids[2]);
        w.agents[i].pos = w.grid.surface(36, 31);
        w.agents[i]
            .beliefs
            .hold(Topic::DeitySigns, 0.8, 0.7, Source::Culture(0), 0);
        assert_eq!(day(&mut w), vec![ids[2]], "seed {seed}");
    }
}

#[test]
fn one_good_eye_still_sees_the_crows() {
    for seed in SEEDS {
        let (mut w, ids) = road(seed);
        let i = at(&w, ids[0]);
        w.agents[i].body.parts.insert(Part::EYE_L, PartState::Lost);
        assert_eq!(day(&mut w), vec![ids[0]], "seed {seed}");
    }
}
