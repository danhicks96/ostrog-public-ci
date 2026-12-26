//! A thing from home reads as one thing with its article (#1727): "Some clothes lay by the portal
//! stone", never "A clothe", for every kind of item.

use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{EventId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const KINDS: [ItemKind; 49] = [
    ItemKind::Log,
    ItemKind::StoneBlock,
    ItemKind::IronOre,
    ItemKind::CopperOre,
    ItemKind::Coal,
    ItemKind::Berries,
    ItemKind::GrainSheaf,
    ItemKind::Root,
    ItemKind::RawMeat,
    ItemKind::Meal,
    ItemKind::Tool,
    ItemKind::Cloth,
    ItemKind::Hide,
    ItemKind::Firewood,
    ItemKind::Plank,
    ItemKind::CopperBar,
    ItemKind::IronBar,
    ItemKind::Fibre,
    ItemKind::Clothes,
    ItemKind::Poultice,
    ItemKind::Saw,
    ItemKind::Hammer,
    ItemKind::SledgeHammer,
    ItemKind::Chisel,
    ItemKind::Needle,
    ItemKind::Bucket,
    ItemKind::Torch,
    ItemKind::Record,
    ItemKind::Gem,
    ItemKind::Ore,
    ItemKind::Bar,
    ItemKind::Weapon,
    ItemKind::Armour,
    ItemKind::Clay,
    ItemKind::Sand,
    ItemKind::Vessel,
    ItemKind::Leather,
    ItemKind::Ale,
    ItemKind::Wine,
    ItemKind::Jewel,
    ItemKind::Figurine,
    ItemKind::RoughStone,
    ItemKind::Door,
    ItemKind::BedFrame,
    ItemKind::Table,
    ItemKind::Stool,
    ItemKind::Chest,
    ItemKind::Thatch,
    ItemKind::Dye,
];

#[test]
fn a_thing_from_home_reads_naturally_for_every_item_kind() {
    let mut w = World::generate(1, GenParams::small());
    let at = TilePos::new(20, 20, 2);
    let mut lines = Vec::new();
    for (n, kind) in KINDS.into_iter().enumerate() {
        let item = w.create_lone_item(kind, 1, ItemPlace::Ground(at), 0.5, "test");
        let e = Event {
            id: EventId(n as u32 + 1),
            tick: 1000,
            at: Some(at),
            severity: Severity::Notable,
            kind: EventKind::ThingFromHome {
                item,
                maker: "Aelivane".into(),
                from: "Fernmere".into(),
            },
        };
        lines.push((kind, hf_sim::view::narrate::line(&w, &e)));
    }
    for (kind, line) in &lines {
        assert!(
            line.starts_with("A ") || line.starts_with("An ") || line.starts_with("Some "),
            "{kind:?}: {line}"
        );
        assert!(
            line.ends_with(" lay by the portal stone, made by Aelivane in Fernmere."),
            "{kind:?}: {line}"
        );
        for broken in [
            "clothe ", "torche ", "berrie ", "A iron", "A ale", "A armour",
        ] {
            assert!(!line.contains(broken), "{kind:?}: {line}");
        }
    }
    let of = |k: ItemKind| lines.iter().find(|(x, _)| *x == k).unwrap().1.clone();
    assert!(of(ItemKind::Clothes).starts_with("Some clothes lay"));
    assert!(of(ItemKind::Hammer).starts_with("A hammer lay"));
    assert!(of(ItemKind::Torch).starts_with("A torch lay"));
}

#[test]
fn quantities_articles_and_fragments_use_the_recorded_facts() {
    use hf_sim::agents::Species;
    use EventKind::*;
    let mut w = World::generate(91, GenParams::small());
    let at = TilePos::new(17, 17, 2);
    let agent = w.spawn_agent(Species::Person, at);
    let second = w.spawn_agent(Species::Person, at);
    let third = w.spawn_agent(Species::Person, at);
    let rat = w.spawn_agent(Species::Rats, at);
    let wolf = w.spawn_agent(Species::Wolf, at);
    let line = |kind| {
        hf_sim::view::narrate::line(
            &w,
            &Event {
                id: EventId(1),
                tick: 1000,
                at: Some(at),
                severity: Severity::Minor,
                kind,
            },
        )
    };
    for (hours, phrase) in [
        (0.2, "less than an hour."),
        (1.0, "1 hour."),
        (2.0, "2 hours."),
    ] {
        assert!(line(Slept {
            agent,
            hours,
            in_bed: true
        })
        .ends_with(phrase));
    }
    for (count, label) in [(1, "1 berry"), (2, "2 berries")] {
        assert!(line(Raided {
            band: 1,
            what: "berries".into(),
            count,
            open: false
        })
        .contains(label));
    }
    assert!(line(Drenched {
        at,
        what: "1 hide".into(),
        count: 1,
        cause: EventId(1)
    })
    .contains("1 hide where"));
    assert!(line(Drenched {
        at,
        what: "1 logs".into(),
        count: 1,
        cause: EventId(1)
    })
    .contains("1 log where"));
    assert!(line(Dreamt {
        agent,
        consolidated: 1
    })
    .contains("1 memory settled"));
    assert!(line(Flooded { tiles: 1 }).ends_with("1 tile."));
    assert!(line(Snared { agent: wolf }).ends_with("a wolf."));
    assert!(line(Died {
        agent: rat,
        cause: "scattered".into()
    })
    .starts_with("A swarm of rats died"));
    assert!(line(StoodAgainst {
        beast: wolf,
        by: vec![agent, second, third],
        felled: false
    })
    .contains("1 other stood against a wolf"));
    assert!(line(ItemNamed {
        agent,
        name: "Brightmantle".into(),
        what: "clothes".into(),
        because: "made".into()
    })
    .contains("a set of clothes"));
    assert!(line(AccountTold {
        teller: agent,
        listener: second,
        dead: third,
        version: "Ada, who gathered food".into(),
        changed: false
    })
    .contains("about Ada, who"));
    assert!(line(Wounded {
        agent,
        part: "chest".into(),
        kind: "bite".into(),
        cause: "bitten in the night".into()
    })
    .ends_with("was bitten on the chest in the night."));
    for source in ["vermin", "a wolf", "the pale crawler"] {
        assert!(line(Wounded {
            agent,
            part: "hand".into(),
            kind: "bite".into(),
            cause: format!("bitten by {source}")
        })
        .ends_with(&format!("was bitten on the hand by {source}.")));
    }
    assert!(line(CraftTried {
        agent,
        craft: "carpentry".into(),
        success: false,
        spoiled: "1 logs and 2 planks and 1 hides and 1 glass".into()
    })
    .ends_with("spoiled 1 log and 2 planks and 1 hide and 1 glass."));
    assert!(line(RainSpoiled {
        at,
        what: "1 berries".into(),
        count: 1,
        cause: EventId(2),
    })
    .ends_with("spoiled 1 berry."));
    for to in ["the shrine", "stone tool"] {
        let text = line(Pilgrimage {
            agent,
            to: to.into(),
            why: "in grief".into(),
        });
        assert!(text.contains("went to the ") && !text.contains("the the"));
    }
    for (took, phrase) in [
        (0, "empty-handed."),
        (1, "with 1 portion of food."),
        (2, "with 2 portions of food."),
    ] {
        assert!(line(BandLeft {
            band: 1,
            site: "Home".into(),
            lost: 0,
            took,
            peaceful: false,
            members: Vec::new()
        })
        .ends_with(phrase));
    }
}

#[test]
fn opening_lines_agree_with_their_counts() {
    for seed in [41, 42, 43] {
        let mut w = World::opening_world(seed);
        let mut seen = 0;
        for _ in 0..2 * hf_sim::time::TICKS_PER_HOUR {
            w.step();
            for event in &w.last_events {
                let text = hf_sim::view::narrate::line(&w, event);
                seen += 1;
                assert!(!text.trim().is_empty(), "seed {seed}: {event:?}");
                for pair in text.split_whitespace().collect::<Vec<_>>().windows(2) {
                    let word = pair[1].trim_end_matches(|c: char| !c.is_alphabetic());
                    assert!(
                        !(pair[0].trim_start_matches('(') == "1"
                            && matches!(
                                word,
                                "hours"
                                    | "days"
                                    | "years"
                                    | "tiles"
                                    | "memories"
                                    | "settlements"
                                    | "others"
                            )),
                        "seed {seed}: {text}"
                    );
                    assert!(
                        !matches!(word, "A" | "An") || pair[0].ends_with(['.', '!', '?', ':']),
                        "seed {seed}: {text}"
                    );
                    assert!(!(pair[0] == "A" && word == "rats"), "seed {seed}: {text}");
                }
            }
        }
        assert!(seen > 0, "seed {seed} produced no events");
    }
}
