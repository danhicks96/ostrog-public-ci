//! OST-1531. Keep a person's own rhythm through birth, arrival and reload.
use hf_sim::agents::Species;
use hf_sim::genetics::{locus, Genome};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::save::{self, snapshot::Snapshot};
use hf_sim::world::gen::GenParams;
use hf_sim::{opening, World};

#[test]
fn the_same_genome_gives_the_same_bounded_sleep_rhythm() {
    let mut offsets = std::collections::BTreeSet::new();
    let mut needs = std::collections::BTreeSet::new();
    for seed in 0..128 {
        let person = opening::identity(seed, 0, 0);
        let g = person.genome;
        let a = g.rhythm();
        let agent = person.into_agent(AgentId(10), TilePos::new(10, 10, 2), 0, 1.0);
        assert_eq!(agent.rhythm, Some(a));
        assert!((-2.0..=1.5).contains(&a.offset_h));
        assert!((6.5..=9.0).contains(&a.need_h));
        assert!((0.0..=1.0).contains(&a.light));
        offsets.insert(a.offset_h.to_bits());
        needs.insert(a.need_h.to_bits());
    }
    assert!(offsets.len() > 1 && needs.len() > 1);
}

#[test]
fn hardiness_and_caution_both_contribute_to_light_sleep() {
    let mut g: Genome = opening::identity(406, 0, 0).genome;
    g.loci[locus::HARDINESS] = 0;
    g.loci[locus::CALM] = 0;
    assert_eq!(g.rhythm().light, 1.0);
    g.loci[locus::HARDINESS] = 255;
    assert_eq!(g.rhythm().light, 0.5);
    g.loci[locus::CALM] = 255;
    assert_eq!(g.rhythm().light, 0.0);
}

#[test]
fn an_arrival_and_a_child_keep_their_own_rhythms_on_reload() {
    let mut w = World::generate(406, GenParams::small());
    let p = w.grid.surface(30, 30);
    let a = w.spawn_agent(Species::Person, p);
    let b = w.spawn_agent(Species::Person, p);
    let child = w.give_birth(a, b).unwrap();
    let deer = w.spawn_agent(Species::Deer, p);
    let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
    let loaded = save::decode(&bytes).unwrap().restore();
    for id in [a, b, child, deer] {
        let before = w.agents.iter().find(|x| x.id == id).unwrap();
        let after = loaded.agents.iter().find(|x| x.id == id).unwrap();
        let expected = (id != deer).then(|| before.genome.rhythm());
        assert_eq!(before.rhythm, expected);
        assert_eq!(after.rhythm, expected);
    }
}

#[test]
fn an_older_resident_without_the_field_keeps_it_absent() {
    let mut w = World::generate(406, GenParams::small());
    let id = w.spawn_agent(Species::Person, w.grid.surface(30, 30));
    let a = w.agents.iter_mut().find(|x| x.id == id).unwrap();
    a.rhythm = None;
    let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
    assert!(!bytes.windows(b"rhythm".len()).any(|s| s == b"rhythm"));
    let loaded = save::decode(&bytes).unwrap().restore();
    assert_eq!(
        loaded.agents.iter().find(|x| x.id == id).unwrap().rhythm,
        None
    );
    assert_eq!(bytes, save::encode(&Snapshot::capture(&loaded)).unwrap());
}
