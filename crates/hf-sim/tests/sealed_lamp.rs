//! #1654: a lamp shut away behind solid rock gives a gallery no light. Light below ground falls
//! off with distance as before, but only where the ray from the lamp to the tile is not shut off
//! by solid rock or a wall; so a settler in the dark, a sight radius and the Dark thought read the
//! same with a sealed lamp as with none, and open the gallery and the original values come back at
//! the same distance. An unlit lamp and a lamp on another level give nothing either way.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::ThoughtKind;
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::underground::{dark, firelight_at, light_at, rebuild_lights};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const SEED: u64 = 2851;

/// A settler in a one-tile pocket two levels under the founding site, in a block of granite three
/// levels thick: a lamp place three tiles to the west (x0-3). Opening the gallery carves x0-3 to
/// x0-1; sealing leaves two solid tiles (x0-2, x0-1) between the lamp's own pocket and the settler.
struct Mine {
    w: World,
    me: TilePos,
    lamp_at: TilePos,
    who: AgentId,
}

fn mine() -> Mine {
    let mut w = World::generate(SEED, GenParams::default());
    // Mid-morning, so nobody is asleep.
    w.meta.tick = 10 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let fs = w.meta.founding_site;
    let z = w.grid.ground_z(fs.x, fs.y) - 2;
    // A block of granite, three levels thick, so nothing else is open.
    for dz in -1..=1 {
        for y in fs.y - 3..=fs.y + 3 {
            for x in fs.x - 8..=fs.x + 3 {
                let p = TilePos::new(x, y, z + dz);
                w.grid.set(p, Tile::solid(Material::GRANITE));
                w.dug.remove(&p);
            }
        }
    }
    let me = TilePos::new(fs.x, fs.y, z);
    let lamp_at = TilePos::new(fs.x - 3, fs.y, z);
    // The settler's own pocket: one tile.
    w.grid.set(me, Tile::AIR);
    w.dug.insert(me);
    let who = w.spawn_agent(Species::Person, me);
    w.ensure_nav();
    Mine {
        w,
        me,
        lamp_at,
        who,
    }
}

impl Mine {
    /// Open the tiles between the pocket and the lamp (the gallery): lamp_at.x up to me.x - 1.
    fn open_gallery(&mut self) {
        for x in self.lamp_at.x..self.me.x {
            let p = TilePos::new(x, self.me.y, self.me.z);
            self.w.grid.set(p, Tile::AIR);
            self.w.dug.insert(p);
        }
        self.w.rebuild_caches();
    }

    /// Open only the lamp's own tile and leave the rock between: a lamp sealed in its pocket.
    fn open_lamp_pocket(&mut self) {
        self.w.grid.set(self.lamp_at, Tile::AIR);
        self.w.dug.insert(self.lamp_at);
        self.w.rebuild_caches();
    }

    fn set_lamp(&mut self, at: TilePos, lit: bool) {
        let sid = self.w.alloc_structure_id();
        if lit {
            self.w.lamp_ticks.insert(sid, 6 * TICKS_PER_HOUR);
        }
        self.w.structures.push(Structure {
            id: sid,
            kind: StructureKind::Lamp,
            pos: at,
            material: Material::WOOD,
            progress: 1.0,
            active: lit,
            condition: 1.0,
            owner: None,
            quality: 0.5,
        });
        rebuild_lights(&mut self.w);
    }

    fn light(&self) -> f32 {
        light_at(&self.w, self.me)
    }

    fn sight(&self) -> i32 {
        let a = self.w.agents.iter().find(|a| a.id == self.who).unwrap();
        hf_sim::systems::perceive::sight_radius(&self.w, a, self.w.meta.tick)
    }

    /// Whether the settler has the Dark thought after the same stretch of play.
    fn feels_the_dark(&mut self) -> bool {
        for _ in 0..400 {
            self.w.step();
        }
        self.w
            .agents
            .iter()
            .find(|a| a.id == self.who)
            .unwrap()
            .thoughts
            .list
            .iter()
            .any(|t| t.kind == ThoughtKind::Dark)
    }
}

#[test]
fn in_the_open_the_lamp_three_tiles_off_lights_the_pocket() {
    let mut m = mine();
    m.open_gallery();
    m.set_lamp(m.lamp_at, true);
    let expect = 1.0 - 3.0 / 4.5;
    assert!((m.light() - expect).abs() < 1e-4, "light {}", m.light());
    assert!((firelight_at(&m.w, m.me) - expect).abs() < 1e-4);
    assert!(!dark(&m.w, m.me));
    assert!(m.sight() >= 4, "sight {}", m.sight());
    assert!(
        !m.feels_the_dark(),
        "no Dark thought with the lamp in sight"
    );
}

#[test]
fn the_same_lamp_sealed_behind_granite_lights_nothing() {
    let mut m = mine();
    m.open_lamp_pocket();
    m.set_lamp(m.lamp_at, true);
    assert_eq!(m.light(), 0.0, "two tiles of granite lie between");
    assert_eq!(firelight_at(&m.w, m.me), 0.0);
    assert!(dark(&m.w, m.me));
    assert_eq!(m.sight(), 3, "the dark's sight radius");
    assert!(m.feels_the_dark(), "the dark is felt as with no lamp");
}

#[test]
fn a_sealed_lamp_reads_as_no_lamp_at_all() {
    let mut none = mine();
    rebuild_lights(&mut none.w);
    let mut sealed = mine();
    sealed.open_lamp_pocket();
    sealed.set_lamp(sealed.lamp_at, true);
    assert_eq!(none.light(), sealed.light());
    assert_eq!(none.sight(), sealed.sight());
    assert_eq!(dark(&none.w, none.me), dark(&sealed.w, sealed.me));
}

#[test]
fn opening_the_gallery_brings_the_light_back_at_the_same_distance() {
    let mut m = mine();
    m.open_lamp_pocket();
    m.set_lamp(m.lamp_at, true);
    assert_eq!(m.light(), 0.0);
    m.open_gallery();
    rebuild_lights(&mut m.w);
    let expect = 1.0 - 3.0 / 4.5;
    assert!(
        (m.light() - expect).abs() < 1e-4,
        "the original value: {}",
        m.light()
    );
    assert!(m.sight() >= 4);
}

#[test]
fn an_unlit_lamp_lights_nothing_open_or_sealed() {
    let mut m = mine();
    m.open_gallery();
    // Not burning: no fuel loaded, the flag the fuel system keeps is off.
    m.set_lamp(m.lamp_at, false);
    assert_eq!(m.light(), 0.0, "an unlit lamp in the open gallery");
    assert!(dark(&m.w, m.me));
}

#[test]
fn a_lamp_on_another_level_lights_nothing_in_an_open_gallery() {
    let mut m = mine();
    m.open_gallery();
    // The same place, one level up, with the rock between cleared so nothing but the level stops it.
    let above = TilePos::new(m.lamp_at.x, m.lamp_at.y, m.lamp_at.z + 1);
    m.w.grid.set(above, Tile::AIR);
    m.w.dug.insert(above);
    m.set_lamp(above, true);
    assert_eq!(m.light(), 0.0);
}

#[test]
fn a_lamp_in_the_pocket_the_settler_stands_in_still_lights_it() {
    let mut m = mine();
    let beside = TilePos::new(m.me.x - 1, m.me.y, m.me.z);
    m.w.grid.set(beside, Tile::AIR);
    m.w.dug.insert(beside);
    m.set_lamp(beside, true);
    let expect = 1.0 - 1.0 / 4.5;
    assert!((m.light() - expect).abs() < 1e-4, "light {}", m.light());
    // And a lamp on the tile itself.
    let mut n = mine();
    n.set_lamp(n.me, true);
    assert!((n.light() - 1.0).abs() < 1e-4);
}

#[test]
fn light_still_falls_off_with_distance_in_the_open_gallery() {
    let mut m = mine();
    m.open_gallery();
    // Walk the lamp along the gallery: each tile further off is dimmer, none sealed.
    let mut last = 2.0;
    for d in 1..=4 {
        let mut k = mine();
        k.open_gallery();
        let at = TilePos::new(k.me.x - d, k.me.y, k.me.z);
        k.set_lamp(at, true);
        let l = k.light();
        assert!(l < last, "d={d}: {l} not below {last}");
        last = l;
    }
    // The old reading at a distance, unchanged.
    m.set_lamp(m.lamp_at, true);
    assert!((m.light() - (1.0 - 3.0 / 4.5)).abs() < 1e-4);
}

/// The cave slime creeps away from the nearest fire whose light reaches it; a nearer lamp sealed
/// behind granite is not that fire, so it does not steer the slime (the old reading sent it
/// toward the lamp that does light it).
#[test]
fn a_slime_creeps_from_the_fire_that_lights_it_not_a_nearer_sealed_one() {
    let mut m = mine();
    let (x0, y, z) = (m.me.x, m.me.y, m.me.z);
    // A nearer lamp in a sealed pocket to the west (granite at x0-1 between).
    let west = TilePos::new(x0 - 2, y, z);
    m.w.grid.set(west, Tile::AIR);
    m.w.dug.insert(west);
    m.set_lamp(west, true);
    // And an open gallery east with a lit lamp at its end, three tiles off.
    for x in x0 + 1..=x0 + 3 {
        let p = TilePos::new(x, y, z);
        m.w.grid.set(p, Tile::AIR);
        m.w.dug.insert(p);
    }
    m.w.rebuild_caches();
    m.set_lamp(TilePos::new(x0 + 3, y, z), true);
    assert!(
        firelight_at(&m.w, m.me) > 0.1,
        "the open lamp lights the slime"
    );
    let slime = m.w.spawn_agent(Species::Slime, m.me);
    m.w.ensure_nav();
    let mut east_of_start = false;
    for _ in 0..600 {
        m.w.step();
        let s = m.w.agents.iter().find(|a| a.id == slime).unwrap();
        east_of_start |= s.pos.x > x0;
    }
    assert!(
        !east_of_start,
        "it must not creep east, toward the lamp that lights it, away from a lamp it cannot see"
    );
}
