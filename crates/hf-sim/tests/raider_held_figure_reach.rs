//! #1662: a raider takes a figure from its keeper's hands only from a keeper within reach. The
//! telling guides the search to a tile; a keeper two tiles from it and out of sight, behind
//! stone, is not found and not robbed. One in the open a step or two off is walked to, one next
//! to the telling is robbed as before, and one who has moved well off is not followed.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, ItemId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::{Activity, ThoughtKind};
use hf_sim::threat::{Band, BandState};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const CAMP: TilePos = TilePos::new(8, 8, 2);

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w.found_party(3);
    w.ensure_nav();
    w
}

/// A valley of three settlers fed and left to the night, with a band of two camped away from
/// them at eleven at night and nothing yet told them.
fn camped_band(seed: u64) -> World {
    let mut w = meadow(seed);
    w.meta.autoplan = false;
    for a in w.agents.iter_mut() {
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
    }
    let id = 1;
    let members: Vec<_> = (0..2)
        .map(|k| {
            let m = w.spawn_agent(Species::Person, CAMP.offset(k, 0, 0));
            w.agents.iter_mut().find(|a| a.id == m).unwrap().band = Some(id);
            m
        })
        .collect();
    let tick = w.meta.tick;
    w.bands.push(Band {
        id,
        site: w.overworld.sites[0].id,
        site_name: "Tollmoor".into(),
        members,
        size: 2,
        camp: CAMP,
        state: BandState::Camped(tick),
        formed: tick,
        want: 12,
        taken: 0,
        lost: 0,
        sighted: true,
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
    });
    w.meta.tick = (tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + 23 * TICKS_PER_HOUR;
    w
}

/// A renowned figure in a settler's hands, spoken of at `told`, the settler (its keeper) standing
/// at `keeper_at`. The band has heard of it and nothing else.
fn staged(seed: u64, told_off: (i32, i32), keeper_off: (i32, i32)) -> Staged {
    let mut w = camped_band(seed);
    let home = w.communities[0].home;
    let told = home.offset(told_off.0, told_off.1, 0);
    let keeper_at = told.offset(keeper_off.0, keeper_off.1, 0);
    let maker = w
        .agents
        .iter()
        .position(|a| a.band.is_none() && a.community.is_some())
        .expect("a settler");
    let keeper = w.agents[maker].id;
    w.agents[maker].pos = keeper_at;
    let figure = w.create_lone_item(ItemKind::Figurine, 1, ItemPlace::Ground(told), 0.9, "test");
    {
        let it = w.items.iter_mut().find(|it| it.id == figure).unwrap();
        it.story = Some(Box::new(hf_sim::legend::Story {
            maker_name: "the hunt".into(),
            name: Some("the Mourner".into()),
            cherished: true,
            ..Default::default()
        }));
        it.place = ItemPlace::Held(keeper);
        it.story
            .as_mut()
            .unwrap()
            .owners
            .push((keeper, "the maker".into(), 0));
    }
    w.bands[0].heard = vec![(figure, told)];
    Staged {
        w,
        maker,
        keeper,
        figure,
        told,
    }
}

struct Staged {
    w: World,
    maker: usize,
    keeper: AgentId,
    figure: ItemId,
    told: TilePos,
}

/// A wall of stone one tile wide on the line `x`, from `y0` to `y1`.
fn wall(w: &mut World, x: i32, y0: i32, y1: i32, z: i32) {
    for y in y0..=y1 {
        w.grid
            .set(TilePos::new(x, y, z), Tile::solid(Material::GRANITE));
    }
    w.rebuild_caches();
    w.ensure_nav();
}

fn targets(w: &World) -> Vec<ItemId> {
    w.bands
        .iter()
        .flat_map(|b| b.raiders.iter().map(|r| r.1))
        .collect()
}

fn place(w: &World, id: ItemId) -> ItemPlace {
    w.items.iter().find(|it| it.id == id).unwrap().place
}

/// Twelve hours of the night with the keeper asleep where they stand and everyone else asleep
/// far off, so nobody stops the raid. Returns whether the raiders ever set out for the figure and
/// whether it was ever out of its keeper's hands.
fn night(s: &mut Staged, keeper_at: TilePos) -> (bool, bool) {
    let (mut went, mut taken) = (false, false);
    let far = s.w.communities[0].home.offset(25, 25, 0);
    for _ in 0..TICKS_PER_HOUR * 12 {
        let until = s.w.meta.tick + 2;
        for (i, a) in s.w.agents.iter_mut().enumerate() {
            if a.band.is_some() || a.community.is_none() {
                continue;
            }
            a.pos = if i == s.maker { keeper_at } else { far };
            a.activity = Activity::Sleeping { bed: None, until };
        }
        s.w.step();
        went |= targets(&s.w).contains(&s.figure);
        if place(&s.w, s.figure) != ItemPlace::Held(s.keeper) {
            taken = true;
            break;
        }
        if s.w.bands[0].heard.is_empty() {
            break;
        }
    }
    (went, taken)
}

fn felt_the_loss(s: &Staged) -> bool {
    s.w.agents[s.maker]
        .thoughts
        .list
        .iter()
        .any(|t| t.kind == ThoughtKind::LostTreasure)
}

const SEEDS: [u64; 3] = [66201, 66202, 66203];

#[test]
fn a_keeper_two_tiles_off_behind_stone_is_not_robbed() {
    // The telling in the middle, the keeper two tiles to the east behind a wall of stone, the
    // raiders coming from the west: they look where it was said to be and find no one they can
    // reach.
    for seed in SEEDS {
        let mut s = staged(seed, (6, 6), (2, 0));
        let (told, z) = (s.told, s.told.z);
        wall(&mut s.w, told.x + 1, told.y - 4, told.y + 4, z);
        let keeper_at = told.offset(2, 0, 0);
        let (went, taken) = night(&mut s, keeper_at);
        assert!(went, "seed {seed}: they set out for the telling");
        assert!(!taken, "seed {seed}: nobody takes a figure through stone");
        assert_eq!(
            place(&s.w, s.figure),
            ItemPlace::Held(s.keeper),
            "seed {seed}"
        );
        assert!(!felt_the_loss(&s), "seed {seed}");
        assert!(
            s.w.bands[0].heard.is_empty(),
            "seed {seed}: they looked, found no one they could reach, and gave it up"
        );
    }
}

#[test]
fn a_keeper_in_plain_view_a_step_off_is_still_robbed() {
    // The same telling and keeper with the stone taken away: the raiders can see them and walk
    // the last step.
    for seed in SEEDS {
        let mut s = staged(seed, (6, 6), (2, 0));
        let keeper_at = s.told.offset(2, 0, 0);
        let (went, taken) = night(&mut s, keeper_at);
        assert!(went, "seed {seed}: they set out for the telling");
        assert!(taken, "seed {seed}: the figure was taken from their hands");
        assert!(felt_the_loss(&s), "seed {seed}: its keeper feels it go");
    }
}

#[test]
fn a_keeper_next_to_the_telling_is_robbed() {
    for seed in SEEDS {
        let mut s = staged(seed, (6, 6), (0, 0));
        let keeper_at = s.told;
        let (went, taken) = night(&mut s, keeper_at);
        assert!(went, "seed {seed}");
        assert!(taken, "seed {seed}");
        assert!(felt_the_loss(&s), "seed {seed}");
    }
}

#[test]
fn a_keeper_who_has_moved_off_in_plain_view_is_not_followed() {
    // Three tiles from the telling is no longer where it put them, whatever the raiders can see.
    for seed in SEEDS {
        let mut s = staged(seed, (6, 6), (3, 0));
        let keeper_at = s.told.offset(3, 0, 0);
        let (went, taken) = night(&mut s, keeper_at);
        assert!(went, "seed {seed}: they set out for the telling");
        assert!(!taken, "seed {seed}: nobody is followed");
        assert_eq!(
            place(&s.w, s.figure),
            ItemPlace::Held(s.keeper),
            "seed {seed}"
        );
        assert!(s.w.bands[0].heard.is_empty(), "seed {seed}: given up");
    }
}
