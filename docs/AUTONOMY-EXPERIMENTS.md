# Comparing decision policies

A pair consists of two fresh processes with the same seed, map, party, tick count and worker count. Each process hashes the initial world **before** assigning its policy. [The driver](../tools/autonomy.py) rejects a mismatched pair. The final digest includes policy state, so compare the recorded activities and outcomes to judge behavior. Use the digest to check repetitions **of the same policy**.

Use `--control v4 --policy enhanced` for [shared traditions](TRADITIONS.md). Use `--control v3 --policy v4` to measure [version 4](FIELDWORK.md) against version 3. Use `--control previous --policy v3` for the earlier comparison. Omit both options for baseline against version 4. Use `--control enhanced --overrides '{"senses":false}'` to remove the new sensory associations alone. See [the results](EMERGENCE.md) and [generational experiments](GENERATIONS.md).

## Reproduce a pair

From the repository root, with Rust from `rust-toolchain.toml` and Python 3.11 or later on PATH, run

```sh
cargo build --locked --release -p hf-sim --example autonomy
python3 tools/autonomy.py --seeds 7 --ticks 2400 > /tmp/pair.jsonl
cargo test --locked -p hf-sim --test autonomy_replay
```

A nonstandard target directory or build profile needs `--bin PATH`. Each line on stdout is a complete pair with the executable's SHA-256, exact policies, seed, worker count, digests and measurements. Timing summaries go to stderr. The replay test compares snapshots every 600 ticks in one-worker and six-worker pools, with and without diagnostics, then checks a real enhanced-policy save, continuation and an older format-2 fixture. It also runs the same six adults for a full day under each policy on a mild meadow with visible meals, beds and a well. Each must eat and drink, stay alive, avoid starvation and dehydration, and avoid staying in a single waking activity for ten hours.

The default custom case is a supplied 12-person founding party on the small map. Change its size with `--agents`. Use `--map default` for the larger territory, or `--map opening` for the game's standard opening with its own party and history. One day lasts 28,800 ticks and a year lasts 20 days.

## Isolate a change

```sh
python3 tools/autonomy.py --policy baseline --overrides '{"repair":0.35}' --ticks 28800
python3 tools/autonomy.py --overrides '{"exploration":false}' --ticks 28800
python3 tools/autonomy.py --sweep weights --seeds 7 --ticks 28800 > /tmp/weights.jsonl
python3 tools/autonomy.py --sweep toggles --seeds 7 --ticks 28800 > /tmp/toggles.jsonl
```

The first command changes one baseline coefficient. The second compares baseline to enhanced with exploration disabled. Only the variant receives overrides. The weight sweep compares each of the 26 suggested values against the unchanged baseline, one coefficient at a time. The toggle sweep compares enhanced against enhanced with one feature disabled at a time. The effect of a setting can depend on other settings, on which targets are offered and on the time of day. A zero in one short run cannot rule out longer-run effects. [DecisionPolicy](../crates/hf-sim/src/policy.rs) defines valid fields, defaults and ranges. Unknown fields, overrides of the version number and invalid coefficients fail the run.

## Longer experiments

```sh
python3 tools/autonomy.py --matrix short > /tmp/ten-days.jsonl
python3 tools/autonomy.py --matrix settlement > /tmp/year.jsonl
python3 tools/autonomy.py --matrix long > /tmp/decade.jsonl
python3 tools/autonomy.py --matrix stress --threads 6 --repeat 3 --timing-only > /tmp/stress.jsonl
```

| Preset | Scenario | Default seeds | Duration per arm |
|---|---|---|---|
| short | Opening | 1–30 | 10 days |
| settlement | Opening | 1–30 | 1 year |
| long | Opening | 1–10 | 10 years |
| stress | Default territory with 100, 250 and 500 founders | 7 | 1 day |

`--matrix all` schedules all four. Use `--seeds 3,7` to restrict a preset or resume selected pairs. The stress preset also accepts `--ticks`. Each successful pair flushes immediately. A failed command exits with a nonzero status. Keep completed lines and rerun missing cases separately.

## Reading the evidence

- `choices` records decision counts, commitments, failure, interruptions, resumptions and exploration. `personal_share` counts selections classified by `Target::personal`, including care and maintenance. `resumed_per_interruption` can exceed one because a failed attempt can also be resumed. A missing denominator gives JSON null.
- `pivotal` and `terms` use the order ambition, commitment, anticipation, learning, personality and family coefficient. The former counts changes to the highest ranked eligible choice when a contribution is removed, before exploration. The coefficient test restores baseline family weighting. The latter follows candidates with nonzero contributions through selection and execution. Use paired sweeps to capture effects outside the scorer, including changes to eligibility.
- `visibility` counts seen and unseen conversation and care targets. For food it covers an existing claimant, when one exists. It does not measure visibility of the food itself.
- `census.activities` samples living people every 200 ticks. `by_trait` gives the same distribution in two groups per disposition, below 0.5 and at least 0.5. Compare proportions within each group. Group differences can also reflect skills and circumstances.
- `census.aims` reports current wants and counts new completions and expiries at daily reviews. `proposed` counts recorded personal work proposals. `events` includes role changes, teaching, custom formation, care and gathering. `failures` groups planning failures by reported reason. `deaths` excludes animals. Inspect communities, structures, sleeping places and paths for settlement outcomes.
- `start` and `end` summarize local agent records. The `alive` count excludes people traveling beyond the map, and local activity and promise totals can also drop when someone leaves. A drop does not establish that anyone died. Skills, known techniques, lessons, observations and problems describe **living people on the map**. Their changes also reflect arrivals, deaths and bounded histories. The promise counters record accepted, refused, fulfilled and lapsed offers. Refusals include declining conversations. Use the event counts for transmission by other means.
- `census.examples` retains the first five chains involving at least three distinct agent IDs. Links use a recorded cause, a death followed by its report, a trace of the same technique passed from a learner to a third person, or a single food stack followed from production to consumption. Each link identifies its tick, event and participants. Look up names in `census.participants` when the people are still present at the end of the run. A food stack can be split or merged and is followed only while its ID remains the same. A teacher can also have other sources for a technique. These records demonstrate links, without establishing what would have happened absent a particular person. Witnesses retain at most eight steps and 8,192 keys per index, so longer chains may be truncated. `three_person_links` counts matching endpoints, which may share earlier links.

## Timing

Use `--timing-only` to turn off optional metrics and event observation. The [Rust probe](../crates/hf-sim/examples/autonomy.rs) times `World::step` with a monotonic clock. `ns_per_tick` covers every tick. `p50_ns` and `p95_ns` use nearest-rank percentiles of mean cost in complete, consecutive 200-tick windows. A run shorter than one window uses its own mean. `peak_kib` is Linux process high-water RSS through final digest generation, including initialization, or null if unavailable. Timing excludes startup, digest and report generation.

Use several repetitions on an otherwise idle machine. The driver alternates order and reports the median paired percentage change for each case. Compare the median and 95th percentile to the initial targets of at most 10% and 20% increases respectively. A single short sample, a different build profile, or simultaneous compilation cannot establish a performance guarantee.

## Historical measurements from version 2

In this section enhanced means version 2. For the paired historical commands without sweeps, add `--policy previous` to reproduce the original comparison. Toggle sweeps now use version 5 and include sensory associations.

The comparison used Linux x86-64, Rust 1.95.0, the optimized dev profile below and the same executable in both arms. The executable SHA-256 was `489aa55353835639f6f2c0e39d0ccc1ca38fa575c332ab1d8f5c642acf6b2782`. Build paths and compiler options can affect the executable hash. To repeat the behavioral comparisons, run these commands from the checkout root.

```sh
CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_OPT_LEVEL=1 \
  cargo build --locked -p hf-sim --example autonomy
probe=target/debug/examples/autonomy
python3 tools/autonomy.py --bin "$probe" --seeds 7,11,19 --ticks 28800 > /tmp/day.jsonl
python3 tools/autonomy.py --bin "$probe" --matrix stress --threads 6 --ticks 2400 > /tmp/stress.jsonl
python3 tools/autonomy.py --bin "$probe" --seeds 7 --ticks 2400 --sweep weights > /tmp/weights.jsonl
python3 tools/autonomy.py --bin "$probe" --seeds 7 --ticks 14400 --sweep weights > /tmp/weights-daylight.jsonl
python3 tools/autonomy.py --bin "$probe" --seeds 7 --ticks 2400 --sweep toggles > /tmp/toggles.jsonl
python3 tools/autonomy.py --bin "$probe" --seeds 7 --ticks 86400 > /tmp/three.jsonl
python3 tools/autonomy.py --bin "$probe" --seeds 7 --ticks 28800 --map opening > /tmp/opening.jsonl
python3 tools/autonomy.py --bin "$probe" --matrix short --seeds 7 > /tmp/ten.jsonl
```

### The first day in three small settlements

All 12 people in each settlement survived the first day under both policies. The enhanced policy produced fewer switches, fewer completed actions and **more failed attempts**. It can try several alternatives in one decision. A single failed attempt does not imply a lost decision cycle. The `nothing to gather` failure count fell from 61 to 22 across the three settlements. The enhanced runs also recorded 219 declined conversations and 166 unavailable conversations. Seed 11 accounted for all 166 unavailable conversations and merits investigation.

| Seed | Policy | Switches | Attempts failed | Completed | Pursuit selections | Pivotal ambitions | Resumed |
|---|---|---:|---:|---:|---:|---:|---:|
| 7 | Baseline | 1,672 | 535 | 1,078 | 0 | 0 | 0 |
| 7 | Enhanced | 1,382 | 937 | 1,057 | 146 | 28 | 44 |
| 11 | Baseline | 1,793 | 689 | 1,050 | 0 | 0 | 0 |
| 11 | Enhanced | 1,381 | 1,254 | 985 | 297 | 26 | 37 |
| 19 | Baseline | 1,430 | 554 | 819 | 0 | 0 | 0 |
| 19 | Enhanced | 1,099 | 916 | 800 | 361 | 18 | 31 |

There were 804 ambition-linked selections in enhanced runs. Removing just the ambition contribution would have changed 72 top choices before exploration. The enhanced runs recorded one personal proposal per settlement and one completed apprenticeship each on seeds 7 and 11. No ambition had closed at this point. Formation and progress take longer than a single review.

### Food that passed through three people's hands

These are the first matching chains in each enhanced run in `day.jsonl`. Each row follows a single item identifier. The numbers in parentheses are simulation ticks, followed by the raw event IDs in order. Routine eating events can be absent from the saved chronicle, so use the experiment's `census.examples` to verify the whole sequence.

| Seed | Item | Gathered | Hauled | Ate | Events |
|---|---:|---|---|---|---|
| 7 | 28 | Halgar (7,897) | Daelya (13,540) | Irya (14,276) | 85, 301, 316 |
| 11 | 12 | Mordric (7,779) | Vella (9,976) | Liran (13,774) | 73, 206, 485 |
| 19 | 15 | Galeiwick (7,749) | Torgar (11,147) | Peronor (17,321) | 69, 214, 377 |

The shared stack ID establishes a physical connection between actions. It cannot establish that the gatherer intended to feed that particular person. Baseline runs also produce such chains.

### Large parties

The six-worker stress runs cover the first 2,400 ticks, or two game hours. All founders survived in both policies, and none ended at zero hunger. The table shows counts from the enhanced runs and high-water memory from both runs. Compilers and other simulations shared the machine during these samples, so their elapsed times are unsuitable as a speed comparison.

| Founders | Accepted promises | Completed lessons | Refusals | Baseline peak KiB | Enhanced peak KiB |
|---:|---:|---:|---:|---:|---:|
| 100 | 3 | 1 | 21 | 42,496 | 39,748 |
| 250 | 6 | 3 | 44 | 49,568 | 50,376 |
| 500 | 8 | 5 | 94 | 63,192 | 80,568 |

### Which weights moved the decision?

In the first two nighttime hours on seed 7, none of the 26 single-weight variants changed the recorded choices, census or end statistics relative to baseline. Extending the same sweep to noon changed those statistics in eight variants. Lowering the work coefficient changed 113 top choices in the counterfactual score test, yet it led to fewer completed attempts. A high sensitivity count alone gives no reason to adopt a coefficient.

| Single change from baseline | Pivotal family scores | Switches | Completed attempts |
|---|---:|---:|---:|
| None | 0 | 799 | 577 |
| `wander=0.30` | 37 | 745 | 513 |
| `wander=0.45` | 98 | 823 | 642 |
| `loiter=0.15` | 33 | 810 | 593 |
| `loiter=0.25` | 37 | 743 | 536 |
| `work_priority=0.08` | 113 | 715 | 548 |
| `work_priority=0.16` | 58 | 761 | 531 |
| `distance_scale=25` | Outside family test | 728 | 546 |
| `distance_scale=60` | Outside family test | 733 | 516 |

Travel affects the score before the family coefficient test. The change in behavior for both distance scales shows why paired runs matter. Weight effects can be absent when the relevant situation never arises.

All eleven one-switch comparisons ran for 2,400 ticks from the enhanced policy. Disabling `multiple_targets` reduced the generated count from 298 to 273 but kept 59 switches. Disabling `soft_gates` changed the switch count from 59 to 61. Disabling `exploration` removed the single exploratory choice and changed the end count of remembered facts.

### Longer observations

The small seed 7 run at three days had nine people on the map and a caravan departure in both arms. Neither arm recorded a local person death. Enhanced decisions produced 161 resumptions and two completed lessons. Failed attempts to reach work or a destination need attention. The `cannot reach` count rose from 55 to 113.

The standard game opening on seed 7 began and ended its first day with ten people on the map in both arms. Activity switches rose from 875 to 941 in that opening, the opposite of the change for the supplied party on the same seed.

By day ten in that opening, the baseline settlement had sent a caravan away and had nine people on the map. The enhanced settlement had twelve on the map, with a birth and a departure recorded. Neither arm recorded a local person death. Only the enhanced arm recorded a starvation warning, and nobody ended at zero hunger. Setup and world history events are included in the opening's event counts. The time stamps below are absolute ticks within that world.

| Opening after ten days | Baseline | Enhanced |
|---|---:|---:|
| Personal share of selections | 4.42% | 3.45% |
| Personal work proposals | 0 | 18 |
| Aims met / expired | 7 / 0 | 20 / 9 |
| Pivotal ambition scores | 0 | 186 |
| Resumptions / interruptions | 0 / 454 | 441 / 591 |
| Completed conversations | 122 | 121 |
| Recorded conversation declines | 0 | 1,194 |
| Active structures | 4 | 5 |
| Path entries | 62 | 106 |

The enhanced policy enabled refusals, and it recorded roughly ten declines per completed conversation. This merits checking how soon people ask again. Of three promises accepted by people still on the map at the end, two had lapsed and none had been fulfilled. Personal work proposals increased even as the share of selections classified as personal fell. The different local populations make growth and activity totals difficult to compare.

### Three other chains to inspect

- In the ten-day baseline opening, Toraelin taught Aeloya the old herb lore at tick 289,189,213. Moreilin learned that technique by watching Aeloya 1,907 ticks later. Events 14,365 and 14,432 in `ten.jsonl` give the teacher, student and observer.
- In the enhanced arm of that opening, Ulasin cooked stack 146, Ulric hauled it and Ormar ate from it. The three events were 14,599, 14,609 and 14,633, spanning 939 ticks.
- In the baseline small settlement on seed 19, Fenila told Galowick, Nalvane and Rosegar a story at tick 22,200. The community recorded a new custom with that telling as its origin. Events 492 and 493 in `day.jsonl` are linked by an explicit cause.

### Remaining coverage

Only seed 7 completed the ten-day paired opening. The other 29 short pairs, all 30 year-long pairs, all ten decade-long pairs and the full day with large populations remain unmeasured. The short observations do not establish long-term survival, recovery from serious disruption, occupational mobility or cultural continuity. The activity distributions and lesson counters describe what occurred. Further controlled comparisons are needed to separate personality and learning from differences in circumstances.

### Repeated timings without observation

We ran the same optimized dev executable on a Linux VM with an AMD EPYC 9V74, five visible CPUs and a four-CPU quota. Repository builds and regression tests had finished. Each timed run matched the initial and final digests of the same arm with metrics enabled. The twelve-person run used one worker and five pairs of one day each. The larger populations used six workers and three pairs of two hours each.

```sh
probe=target/debug/examples/autonomy
python3 tools/autonomy.py --bin "$probe" --seeds 7 --ticks 28800 --repeat 5 --timing-only > /tmp/perf.jsonl
python3 tools/autonomy.py --bin "$probe" --matrix stress --threads 6 --ticks 2400 --repeat 3 --timing-only > /tmp/stress-perf.jsonl
```

Each percentage is the median of the changes within pairs. The time and memory columns show the separate medians for baseline and enhanced. Dividing the medians can give a different result from the median paired change.

| Founders | p50 change | p95 change | Mean change | Mean µs per tick, baseline / enhanced | Peak KiB, baseline / enhanced |
|---:|---:|---:|---:|---:|---:|
| 12 | +1.89% | −0.98% | −0.55% | 56.78 / 56.14 | 14,876 / 14,668 |
| 100 | −3.07% | +24.52% | +8.88% | 267.51 / 257.00 | 44,336 / 42,984 |
| 250 | +5.79% | −4.88% | +8.38% | 424.07 / 459.61 | 49,356 / 49,916 |
| 500 | +9.48% | −1.29% | +4.06% | 735.54 / 765.41 | 62,684 / 79,940 |

The 100-founder p95 exceeded the 20% target. A two-hour run has only 12 complete windows, making its p95 the slowest window. The three paired p95 changes for 100 founders were +26.5%, −14.1% and +24.5%. The 500-founder run also used about 28% more peak memory. A longer stress run is needed to assess whether either effect persists into the working day.
