//! The shared scenes for the alive tests: the party sampled every hour (OST-162), the bereaved
//! partner (OST-499), two temperaments in the same rain (OST-500), and the `thin_ice` scene,
//! where a witness of a death through the ice is followed back onto the ice (OST-348).

#[path = "support/alive.rs"]
mod alive;

use alive::{drown, fish_morning, morning, thin_ice, ThinIce};
use hf_sim::agents::{Parted, Species};
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::bereavement::Tie;
use hf_sim::mind::feelings::FeelingKind;
use hf_sim::mind::thoughts::ThoughtKind;
use hf_sim::mind::{Dispositions, MemKind, Subject};
use hf_sim::structures::StructureKind;
use hf_sim::systems::weather::{Sky, Weather};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::view::alive::AliveTally;
use hf_sim::World;

#[test]
fn a_party_is_sampled_every_hour() {
    let (mut w, idx) = alive::party(6, 5101);
    assert_eq!(idx.len(), 6);
    let mut t = AliveTally::default();
    alive::run_hours(&mut w, 24, &mut t);
    assert_eq!(
        t.mood_samples(),
        6 * 24,
        "6 people over 24 hours is 144 mood samples"
    );
}

/// Today's grief curve, printed (`--no-capture`) as the "before" for a grief fix. The test holds
/// the scene, the survivor's grief and the looks behind the figures to be real. It does not pin
/// the three figures, which any change to behaviour may move.
///
/// Historical measurements below used the original meadow without a well.
/// The figures do not measure grief alone. The death is at hour 0, as OST-499 sets the scene, so
/// the baseline is read before any mood has been worked out. With the death's three writes of
/// grief turned off (the hardship memory, the kin's bereavement, the mourners' feeling) the scene
/// still read `grief_drop_2d` 0.446, against 0.980 with them. The two runs diverge, so the
/// figures do not subtract. It read `grief_drop_10d` -0.750 against 0.469, and `grief_days` 0.875
/// against 1.75.
///
/// `grief_days` is not a recovery time here. The survivor stays at the -1.0 mood floor, so it is
/// the hour by which the others' moods had sunk to within 0.10 of that.
///
/// The twenty-day curve pools seeds 1 to 6: one live colony is a thin sample for the day-ten
/// point, because the survivor grieves at the -1.0 floor and can start fights, so colony shifts
/// can take them out of the community before day ten, or move when a verdict exiles them
/// (dropping `FledTheWater` on receded water moves seed 5101's survivor exile from day 11 to day
/// 9, and OST-521's evening hearings let the injured survivor rest before the sitting, which
/// moves a verdict too). Every world checks the scene, its first-hour grief and its first look;
/// the pooled curves must include a day-ten look, and the figures printed are the median across
/// the six worlds.
#[test]
fn a_bereaved_partner_is_measured() {
    let runs = std::thread::scope(|sc| {
        let handles: Vec<_> = (1u64..=6)
            .map(|seed| sc.spawn(move || bereaved_grief_run(seed)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("the bereaved colony ran"))
            .collect::<Vec<_>>()
    });
    let pooled: Vec<u64> = runs
        .iter()
        .flat_map(|(since, _)| since.iter().copied())
        .collect();
    assert!(
        pooled
            .iter()
            .any(|at| (10 * TICKS_PER_DAY..11 * TICKS_PER_DAY).contains(at)),
        "the pooled survivors' curves have a day-ten look"
    );

    for (seed, (_, r)) in (1u64..=6).zip(&runs) {
        assert!(r.get("grief_n").is_some_and(|n| n >= 1.0));
        println!(
            "seed {seed}: grief_drop_2d = {:?}, grief_drop_10d = {:?}, grief_days = {:?}",
            r.get("grief_drop_2d"),
            r.get("grief_drop_10d"),
            r.get("grief_days")
        );
    }
    for key in ["grief_drop_2d", "grief_drop_10d", "grief_days"] {
        let mut values: Vec<f64> = runs
            .iter()
            .map(|(_, r)| {
                let value = r.get(key).unwrap();
                assert!(value.is_finite(), "{key} is {value}");
                value
            })
            .collect();
        values.sort_by(f64::total_cmp);
        let value = (values[values.len() / 2 - 1] + values[values.len() / 2]) / 2.0;
        println!("{key} = {value}");
    }
}

fn bereaved_grief_run(seed: u64) -> (Vec<u64>, hf_sim::view::alive::AliveReport) {
    let (mut w, survivor, dead, mut t) = alive::bereaved(seed);
    let (s, d) = (w.agents[survivor].id, w.agents[dead].id);
    let start = w.meta.tick;

    // The scene: partners both ways (`die` records the parting on each), +0.9 each way, one of
    // them dead and the other left to a colony that runs itself.
    let (left, lost) = (&w.agents[survivor], &w.agents[dead]);
    assert_eq!(left.former, vec![(d, start, Parted::Died)]);
    assert_eq!(lost.former, vec![(s, start, Parted::Died)]);
    assert_eq!((left.partner, lost.partner), (None, Some(s)));
    assert_eq!((left.opinion_of(d), lost.opinion_of(s)), (0.9, 0.9));
    assert!(left.alive && !lost.alive);
    assert_eq!(lost.death.as_deref(), Some("bled out"));
    assert!(w.meta.autoplan);
    // The death itself is remembered as a hardship.
    assert!(left.memories.short.iter().any(|m| {
        m.kind == MemKind::Hardship && m.subject == Subject::Person(d) && m.valence < 0.0
    }));

    // Within the first hour the survivor carries the loss, as a bereavement, a thought and a
    // feeling.
    alive::run_hours(&mut w, 1, &mut t);
    let left = &w.agents[survivor];
    assert!(left
        .bereaved
        .iter()
        .any(|b| b.who == d && b.tie == Tie::Partner));
    assert!(left
        .thoughts
        .list
        .iter()
        .any(|th| th.kind == ThoughtKind::LostSomeone && th.weight < 0.0));
    assert!(left.feelings.of(FeelingKind::Grief) > 0.0);

    alive::run_hours(&mut w, 20 * 24 - 1, &mut t);

    // The survivor's bereavement was followed from the first hour. It need not be the only one:
    // the colony runs itself for 20 days, and a hungry winter or an accident can bring other
    // deaths. A survivor exiled or dead before day 10 stops supplying looks.
    let followed = t.grief_points();
    let (_, _, since) = followed
        .iter()
        .find(|(who, whom, _)| (*who, *whom) == (s, d))
        .expect("the survivor's bereavement is followed");
    assert_eq!(since.first(), Some(&TICKS_PER_HOUR));
    (since.clone(), t.report())
}

/// OST-348: a death through the ice counts the people who saw it (in sight within 12 tiles, not
/// the neighbour as close behind a wall), each witness's mornings on the ice in the 20 days
/// before and the 20 days after, and every fish caught through the ice, whoever caught it.
#[test]
fn a_witness_returning_to_the_ice_is_counted() {
    let ThinIce {
        mut w,
        fisher,
        witness,
        hidden,
        water,
    } = thin_ice(5348);
    let mut t = AliveTally::default();
    let mut ice_fish = 0u64;
    let mut on_ice = |w: &mut hf_sim::World, t: &mut AliveTally, i: usize, tick: u64| {
        let caught = fish_morning(w, t, i, water, tick);
        ice_fish += u64::from(caught.unwrap_or(0));
        caught.is_some()
    };
    // The 20 days before the death on day 40 are days 20..=40: day 15 is too early, days 25
    // and 33 count. The neighbour behind the wall fishes the ice too, but sees nothing.
    for day in [15, 25, 33] {
        assert!(on_ice(&mut w, &mut t, witness, morning(day, 0)));
    }
    assert!(on_ice(&mut w, &mut t, hidden, morning(35, 0)));

    let died = drown(&mut w, &mut t, fisher, water, morning(40, 0));
    assert_eq!(died / TICKS_PER_DAY, 40, "the ice gave way on day 40");

    // The 20 days after are days 40..=60: the witness is back on the ice on days 42 (twice, one
    // morning), 47 and 55; on day 50 the pond has thawed, so that morning is not on the ice;
    // day 65 is past the window. The hidden neighbour's day 45 is not a witness's.
    for (day, extra) in [(42, 0), (42, TICKS_PER_HOUR), (47, 0), (55, 0)] {
        assert!(on_ice(&mut w, &mut t, witness, morning(day, extra)));
    }
    w.weather.temperature_c = 8.0;
    assert!(!on_ice(&mut w, &mut t, witness, morning(50, 0)));
    w.weather.temperature_c = -10.0;
    assert!(on_ice(&mut w, &mut t, hidden, morning(45, 0)));
    assert!(on_ice(&mut w, &mut t, witness, morning(65, 0)));

    let r = t.report();
    assert_eq!(
        r.get("ice_witnesses"),
        Some(1.0),
        "the neighbour in sight saw it; the one behind the wall did not"
    );
    assert_eq!(
        r.get("ice_witness_return"),
        Some(3.0),
        "the witness's mornings on the ice after: days 42, 47 and 55"
    );
    assert_eq!(
        r.get("ice_witness_before"),
        Some(2.0),
        "the witness's mornings on the ice before: days 25 and 33"
    );
    assert!(ice_fish > 0, "the scene caught fish through the ice");
    assert_eq!(
        r.get("ice_fish"),
        Some(ice_fish as f64),
        "every fish caught through the ice, the thaw's catch left out"
    );
    assert_eq!(r.get("ice_deaths"), Some(1.0), "one death through the ice");
}

/// 48 hours of the "two temperaments" scene. Holds that the rain stayed, that neither was parched
/// at any hourly look, and that both were looked at every hour and nobody else was.
fn two_days(w: &mut World, first: usize, second: usize) -> AliveTally {
    let rain = Weather {
        temperature_c: 12.0,
        sky: Sky::Rain,
        growth_factor: 0.8,
        daylight: 0.7,
        drizzle: false,
    };
    assert_eq!(w.weather, rain);
    let mut t = AliveTally::with_min_hours(24);
    for hour in 1..=48 {
        alive::run_hours(w, 1, &mut t);
        assert_eq!(w.weather, rain, "the rain at hour {hour}");
        for i in [first, second] {
            assert_eq!(w.agents[i].needs.parched_ticks, 0, "parched at hour {hour}");
        }
    }
    assert!(!w.meta.autoplan);
    let looks: Vec<_> = t
        .person_hours()
        .iter()
        .map(|(id, h)| (*id, h.iter().sum::<u32>()))
        .collect();
    assert_eq!(
        looks,
        vec![(w.agents[first].id, 48), (w.agents[second].id, 48)]
    );
    t
}

/// Today's distance between two opposite temperaments' days, printed (`--no-capture`) as the
/// "before" for a fix that should widen it. The test holds the scene and the looks behind the
/// figure to be real. It does not pin the figure, which any change to behaviour may move.
///
/// The figure is half the L1 distance between the two people's shares of 48 hourly looks across
/// the ten activities, in points. One look moved from one activity to another is about 2 points.
///
/// It does not measure temperament alone. The two also differ in trait list, skills, age,
/// starting needs and where they stand, so two people with identical dispositions come out apart
/// too. Over seeds 5101 to 5120, on the commit that added the scene, identical pairs (all 0.5)
/// read a median of 11.5 (6.3 to 27.1) and opposite pairs 36.5 (22.9 to 41.7). The ranges
/// overlap, so compare several seeds, not this one alone. The identical pair on this seed is
/// printed beside the figure.
///
/// It does not see what happens between looks, and autoplan is off, so no work is posted. There
/// is no dry day to compare with, so it says nothing of what the rain does.
#[test]
fn two_temperaments_in_the_same_rain_are_measured() {
    let low = Dispositions {
        sociability: 0.1,
        industry: 0.1,
        curiosity: 0.1,
        caution: 0.9,
        warmth: 0.1,
        cheerfulness: 0.1,
        order: 0.1,
        independence: 0.9,
    };
    let high = Dispositions {
        sociability: 0.9,
        industry: 0.9,
        curiosity: 0.9,
        caution: 0.1,
        warmth: 0.9,
        cheerfulness: 0.9,
        order: 0.9,
        independence: 0.1,
    };
    let (a, b) = alive::opposite();
    assert_eq!((a, b), (low, high));
    let (mut w, first, second) = alive::two_temperaments(5101, a, b);

    // The scene: those two and no other people, side by side, each with their profile and six
    // meals behind them, one well to drink from, and nobody posting work.
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|p| p.alive && p.species == Species::Person)
        .map(|p| p.id)
        .collect();
    let (one, other) = (&w.agents[first], &w.agents[second]);
    assert_eq!(people, vec![one.id, other.id]);
    assert_eq!(
        (one.pos, other.pos),
        (TilePos::new(30, 30, 2), TilePos::new(31, 30, 2))
    );
    assert_eq!(
        (one.dispositions, other.dispositions),
        (Some(low), Some(high))
    );
    for x in [30, 31] {
        let behind = ItemPlace::Ground(TilePos::new(x, 29, 2));
        let meals: u32 = w
            .items
            .iter()
            .filter(|it| it.kind == ItemKind::Meal && it.place == behind)
            .map(|it| it.count)
            .sum();
        assert_eq!(meals, 6, "meals behind the person at x {x}");
    }
    let wells: Vec<_> = w
        .structures
        .iter()
        .filter(|s| s.kind == StructureKind::Well)
        .map(|s| (s.pos, s.progress))
        .collect();
    assert_eq!(wells, vec![(TilePos::new(30, 27, 2), 1.0)]);
    assert!(!w.meta.autoplan);

    let (one, other) = (one.id, other.id);
    let t = two_days(&mut w, first, second);
    let apart = alive::days_apart(&t, one, other);
    // With two people, each stands half their distance from the mean day, which is what the
    // report's `day_distance` reads.
    let from_mean = t.report().get("day_distance").unwrap();
    assert!(
        (2.0 * from_mean - apart).abs() < 1e-4,
        "{apart} apart, {from_mean} from the mean"
    );

    // The same seed with nothing to tell their dispositions apart.
    let middle = Dispositions::default();
    let (mut w, first, second) = alive::two_temperaments(5101, middle, middle);
    let (x, y) = (w.agents[first].id, w.agents[second].id);
    assert_eq!(
        (w.agents[first].dispositions, w.agents[second].dispositions),
        (Some(middle), Some(middle))
    );
    let same = two_days(&mut w, first, second);

    for (id, hours) in t.person_hours() {
        println!("hours by activity, {id:?}: {hours:?}");
    }
    println!("days_apart_opposite = {apart}");
    println!("days_apart_identical = {}", alive::days_apart(&same, x, y));
}

/// A death stays in the tally, but an absent mourner cannot supply mood readings.
/// This is the other side of the live day-ten comparison, on seed 5101.
#[test]
fn leaving_the_community_stops_a_mourners_curve() {
    let (mut w, i, j, mut t) = alive::bereaved(5101);
    let pair = (w.agents[i].id, w.agents[j].id);
    alive::run_hours(&mut w, 1, &mut t);
    w.agents[i].community = None;
    w.meta.tick += 10 * TICKS_PER_DAY;
    t.observe_hour(&w);
    let points = t
        .grief_points()
        .into_iter()
        .find(|(s, d, _)| (*s, *d) == pair)
        .unwrap()
        .2;
    assert_eq!(points, vec![TICKS_PER_HOUR]);
}
