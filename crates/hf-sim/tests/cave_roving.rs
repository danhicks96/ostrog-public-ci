//! #1657: the pale crawler and the blind cave bear rove in their own cavern, whichever order the
//! territory lists its caverns in, and a territory with one deep cavern still has its crawler rove.
use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::Activity;
use hf_sim::world::gen::caverns::Cavern;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn cavern(name: &str, centre: TilePos) -> Cavern {
    Cavern {
        name: name.into(),
        centre,
        rx: 6,
        ry: 6,
        pool: false,
        deep: true,
        opened: false,
        underworld: false,
        breach: None,
        sealed: false,
        gate_of: None,
        keeper: None,
    }
}

/// A territory with the given caverns carved out, each its own pocket of open floor in solid rock.
fn territory(caverns: Vec<Cavern>) -> World {
    let mut w = World::generate(1657, GenParams::small());
    w.grid.caverns = caverns;
    for c in w.grid.caverns.clone() {
        for y in c.centre.y - c.ry..=c.centre.y + c.ry {
            for x in c.centre.x - c.rx..=c.centre.x + c.rx {
                let p = TilePos::new(x, y, c.centre.z);
                if c.contains(p) {
                    w.grid
                        .set(p.offset(0, 0, -1), Tile::solid(Material::GRANITE));
                    w.grid.set(p, Tile::AIR);
                }
            }
        }
    }
    hf_sim::systems::animals::populate(&mut w);
    w.ensure_nav();
    w
}

fn index_of(w: &World, species: Species) -> usize {
    w.agents
        .iter()
        .position(|a| a.alive && a.species == species)
        .unwrap_or_else(|| panic!("no {species:?} in the territory"))
}

/// Many decisions from the same place: every one starts the beast idle where it stands, as the
/// rule sees it, and notes where it chose to rove to. The idle stretch is kept out of it.
fn roves(w: &mut World, i: usize, tries: u64) -> Vec<TilePos> {
    let home = w.agents[i].pos;
    let stripe = (i % hf_sim::systems::animals::STRIPE as usize) as u64;
    let mut out = Vec::new();
    for k in 0..tries {
        w.meta.tick = stripe + hf_sim::systems::animals::STRIPE * (1000 + k);
        let a = &mut w.agents[i];
        a.pos = home;
        a.path.clear();
        a.activity = Activity::Idle;
        a.activity_ticks = 0;
        hf_sim::systems::animals::step(w);
        if let Activity::Wandering { to } = w.agents[i].activity {
            out.push(to);
        }
    }
    out
}

fn deep_pair(reversed: bool) -> (World, Cavern, Cavern) {
    let a = cavern("west", TilePos::new(14, 14, -6));
    let b = cavern("east", TilePos::new(44, 44, -6));
    let list = if reversed {
        vec![b.clone(), a.clone()]
    } else {
        vec![a.clone(), b.clone()]
    };
    (territory(list), a, b)
}

fn check_pair(reversed: bool) {
    let (mut w, a, b) = deep_pair(reversed);
    let crawler = index_of(&w, Species::Crawler);
    let bear = index_of(&w, Species::BlindCaveBear);
    assert!(a.contains(w.agents[crawler].pos), "crawler placement");
    assert!(b.contains(w.agents[bear].pos), "bear placement");
    let c = roves(&mut w, crawler, 100);
    let n = roves(&mut w, bear, 100);
    assert!(
        !c.is_empty(),
        "the crawler never roved (reversed={reversed})"
    );
    assert!(!n.is_empty(), "the bear never roved (reversed={reversed})");
    assert!(c.iter().all(|&p| a.contains(p)), "crawler left its cavern");
    assert!(n.iter().all(|&p| b.contains(p)), "bear left its cavern");
}

#[test]
fn both_rove_in_their_own_cavern_in_list_order() {
    check_pair(false);
}

#[test]
fn both_rove_in_their_own_cavern_with_the_list_reversed() {
    check_pair(true);
}

#[test]
fn a_territory_with_one_deep_cavern_still_has_its_crawler_rove() {
    let a = cavern("only", TilePos::new(14, 14, -6));
    let mut w = territory(vec![a.clone()]);
    let crawler = index_of(&w, Species::Crawler);
    let c = roves(&mut w, crawler, 100);
    assert!(!c.is_empty(), "the lone crawler never roved");
    assert!(c.iter().all(|&p| a.contains(p)));
    assert!(
        w.agents.iter().all(|x| x.species != Species::BlindCaveBear),
        "no second deep cavern, so no bear"
    );
}

#[test]
fn a_roving_target_never_lies_in_light() {
    let (mut w, ..) = deep_pair(false);
    let crawler = index_of(&w, Species::Crawler);
    for p in roves(&mut w, crawler, 60) {
        assert!(hf_sim::underground::firelight_at(&w, p) <= 0.1);
        assert!(w.grid.walkable(p));
    }
}
