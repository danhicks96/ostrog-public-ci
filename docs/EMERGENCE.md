# What changes a person's next choice?

In a new game, turn on **Enhanced decisions (experimental)** on the Review page. Follow a person and open **Why?**. Their reasons include the net contribution from the new cues and the strongest contributing cue's tick. The experience panel lists recent sensations, work habits and setbacks. Trace collection starts with selection. Earlier decisions are available only if they were recorded.

A new game rolls a seed unless given one. A saved game retains its own rules. The original policy remains the default. Use `baseline` for version 1, `previous` to replay version 2, `v3` for version 3, `v4` for [version 4](FIELDWORK.md) and `enhanced` for [version 5](TRADITIONS.md). The measurements below describe version 3. The simulation remains deterministic so it is possible to test the consequences of one change.

## From perception to action

```mermaid
flowchart LR
  A[What reached this person?] --> B[Personal knowledge and experience]
  B --> C[Remembered places, people and available work]
  D[Feelings, temperament and needs] --> E[Recall relevant cues]
  C --> E
  E --> F[Rank alternatives and check claims]
  F --> G[Attempt the action]
  G --> H[Actual outcome]
  H --> B
  H --> I[New sounds, supplies, buildings and relationships]
  I --> A
```

| Channel | How the person acquires it | What can change |
|---|---|---|
| Smell | A hungry person smells a nearby meal through the existing distance and wall checks. A stench is associated with the place where it was experienced. | A particular meal may become more tempting for 15 minutes. A place may lose appeal for three hours. |
| Taste | Eating records the tasted food type, quality and spoilage. | A later choice can favor or avoid food of the same type for two days. A new taste replaces the old one. Untried food does not reveal its quality. |
| Touch | The person stands in water or wakes after at least an hour asleep. | Wet footing can matter for six hours. The remembered difference between a bed and the ground lasts three days. |
| Sound | Cries and completed construction or crafting carry through the hearing pass. Distance and walls attenuate both. | A cautious listener can avoid a place that a sympathetic listener would investigate. Nearby work interests curious people. A noise teaches no recipe. |
| Observation | The person's recent observations include danger, discomfort, spoilage and unfinished work. | Strong nearby evidence changes interest in the location or task while fresh. |
| Memory and emotion | Recent records and consolidated associations with a person or place interact with fear, grief, anger, joy, awe and shame. | Relevant feelings can amplify or soften the effect. The existing emotion, mood and food preference rules also apply. |

The implementation in `experience/senses.rs` keeps at most 16 new impressions per person. It compares relevant impressions with up to 16 recent observations, 12 recent memory records and the bounded long-term memory. Each channel contributes its strongest applicable cue. The combined adjustment is limited to 30% of the score before additive terms. It shares the experience term's existing limits. When the person is in urgent need, or an action is an emergency response, the new adjustment is skipped. It cannot create a target, bypass a lease or make someone accept a request.

The `senses` switch requires `learning` in version 3. Turning it off removes the new associations and the new sound of tools. Earlier rules for hearing, smell, hunger, mood and remembered food remain active. The debug log's `evidence.recall.weight` is the net score change from the new cues after clamping. Its label and tick identify the strongest contributing cue before aggregation. A nonzero weight means the score changed. Proving that the choice changed requires comparing alternatives.

## Habits, cooperation and succession

- Completing work near a familiar site on separate calendar days builds a local preference for that skill. A person retains up to 12 sites. The effect reaches at most 0.10 after five days of practice and fades over two game years without reinforcement. A recent negative experience takes precedence.
- A failed walk delays attempts to use that pickup tile for one, four or twelve hours. Other workers retain their own information. The planner checks site support, known supplies, deep water and reservations. A stalled project can prompt a cheaper shelter, a supply order or a shared carpenter's bench.
- A missed meeting delays another visit to that individual. A refusal affects both participants. Receiving help can influence later willingness for up to two years. Returning the favor removes the outstanding obligation.
- Older children can seek another demonstration from a visible craft worker after seeing a craft. Nearby demonstrations at least an hour apart contribute toward learning. Parents, foster carers and trusted people give more progress. A year without another demonstration clears partial progress. A former learner can teach another person. The simulation assigns no hereditary occupation.

## Reproduce the comparisons

Use the [build environment and client checks](AUTONOMY.md#validation-and-handoff). The following commands run on Linux from the checkout. Each family history uses the [family experiment protocol](GENERATIONS.md).

```sh
export HF_SIM_THREADS=1
cargo build --locked -p hf-sim --example autonomy --example autonomy_story --example autonomy_generations --example autonomy_fork
probe=target/debug/examples
mkdir -p /tmp/stories
python3 tools/autonomy.py --bin "$probe/autonomy" --control previous --policy v3 --seeds 7,11,19 --ticks 144000 > /tmp/five-days.jsonl
python3 tools/autonomy.py --bin "$probe/autonomy" --control previous --policy v3 --matrix short --seeds 7 > /tmp/ten.jsonl
python3 tools/autonomy.py --bin "$probe/autonomy" --control previous --policy v3 --matrix stress --threads 6 --ticks 2400 > /tmp/stress.jsonl
python3 tools/autonomy.py --bin "$probe/autonomy" --control v3 --policy v3 --overrides '{"senses":false}' --seeds 7,11,19 --ticks 28800 > /tmp/sensory.jsonl
"$probe/autonomy_generations" cohort 6 7,11,19 previous,v3 > /tmp/cohort.jsonl
"$probe/autonomy_generations" natural 20 7 previous,v3 > /tmp/natural.jsonl
for seed in 7 11 19; do
    "$probe/autonomy_story" "$seed" 144000 v3 > "/tmp/stories/seed-$seed.txt"
done
"$probe/autonomy_generations" cohort 12 7,11,19 previous,v3 > /tmp/extended.jsonl
"$probe/autonomy_fork" 7 144000 v3 > /tmp/one-choice.txt
target/debug/ostrog run --policy v3 --small --seed 7 --agents 12 --ticks 28800 --debug-log /tmp/decisions.jsonl
python3 tools/autonomy_report.py --fork /tmp/one-choice.txt --decisions /tmp/decisions.jsonl --stories /tmp/stories --families /tmp/cohort.jsonl --families /tmp/extended.jsonl --families /tmp/natural.jsonl /tmp/five-days.jsonl /tmp/ten.jsonl /tmp/stress.jsonl /tmp/sensory.jsonl > /tmp/report.html
```

```sh
cargo test --locked -p hf-sim --no-fail-fast --test autonomy_choices --test autonomy_intent --test autonomy_learning --test autonomy_projects --test autonomy_social --test autonomy_succession --test autonomy_routes --test autonomy_replay --test autonomy_watcher --test why_lens --test work_needs_break --test debuglog --test aims --test aims_pursuit --test duties --test flight_recorder --test autonomy --test childhood --test crafts --test craft --test culture --test cultures --test failed_plans --test social_learning --test senses --test feelings --test memory --test save_memory --test perceive_cost
```

## Results from the Linux development build

### A harvest choice that changed a custom

Two copies of small seed 7 matched through tick 1,233. At tick 1,234, the alternative copy disabled exploration for one tick. Only Halgar changed active targets. He chose harvest order 15 at (6, 4, 2) in the original and order 14 at (44, 2, 3) in the alternative. The same rules applied again from the next tick. At the end of day one, 11 of 12 founders differed in location or activity. At day five, 7 of 8 founders present in both runs differed.

In the original, Irosin taught two people to dress stone. The second pupil, Daelya, learned at event 373. Event 374 credited that lesson as the origin of a custom of training others. At event 892 Daelya taught Saela. The alternative recorded just one teaching event and never formed that custom in five days. Both branches developed a custom of gathering at dusk and a preference for oak and thatch. This comparison isolates the initial change. It cannot identify every intervening cause.

### Same starting world, different decision rules

Each row combines the three 12-founder small maps on seeds 7, 11 and 19 over five days. All three version 2 runs reproduced the earlier build's final digest. Separate event replays for version 3 also matched the paired driver.

| Outcome | Version 2 | Version 3 |
|---|---:|---:|
| Completed attempts | 12,661 | 14,003 |
| Failed attempts, including planning retries | 15,706 | 3,591 |
| Failed work trips marked “cannot reach” | 889 | 0 |
| Paths blocked after starting | 2 | 2 |
| Conversation attempts declined | 1,055 | 479 |
| Partner had already left | 188 | 258 |
| Recorded conversations | 165 | 166 |
| Teaching events | 8 | 16 |
| Learning by watching | 3 | 26 |
| Building events | 320 | 341 |
| Local person deaths | 0 | 0 |

Filtering infeasible work before ranking accounts for part of the decline in failed attempts. The zero applies to one failure reason in this sample. Interruptions increased from 893 to 1,136, and more visits missed their intended partner. A personal refusal and arriving after someone left are different outcomes.

### Isolating the new sensory rules

These are one-day tests on the same three seeds, changing only `senses`. The first column in each pair has the new rules enabled. The second disables them. The rules affect the opportunities people encounter and the choices they make. Any of these counts can go up or down.

| Seed | Teaching | Learning by watching | Building events | Completed attempts |
|---|---:|---:|---:|---:|
| 7 | 2 / 0 | 2 / 2 | 39 / 35 | 1,243 / 1,238 |
| 11 | 1 / 2 | 1 / 0 | 34 / 36 | 1,081 / 1,028 |
| 19 | 2 / 0 | 4 / 0 | 34 / 32 | 874 / 844 |

### Family histories

In the six-day cohorts on seeds 7, 11 and 19, version 3 recorded nine parent-to-child lessons and 15 cases of a surviving pupil retaining a technique after the teacher's death. Version 2 recorded zero and one respectively. In version 3, 13 of 14 children born during the runs were living adults on the map at the end. No child born during those six days became a parent during that interval. Six days at 80× biological speed compress 24 years of aging into six days of work and relationships.

One chain is particularly clear in the seed 7 cohort. Person 78 was born during play to people 6 and 7. At event 1,979 they learned close weaving by watching parent 6. The same technique passed from 78 to 75 at event 2,542 and from 75 to 7 at event 2,730. This is a recorded learning chain. No rule requires a child to follow a parent's profession.

Extending those same three cohorts to twelve days produced three births to parents who were themselves born during play under version 2, all on seed 11. Version 3 recorded none by that measure. On seed 7 in version 3, the children present at setup, 66 and 67, later had children 91 and 95. Those births count as descendants of founders, while their parents' births were staged. The extra cases of teaching do not establish faster population replacement.

### Ordinary play and limits

The seed 7 ordinary small map ran for one game year. Version 2 had zero births and version 3 had one. Both recorded zero on-map person deaths and three active customs. The end-of-year community cohesion score was lower in version 3, 0.57 against 0.91. Both runs recorded 17 three-person learning chains. A single year is too short to assess natural generational turnover.

In the separate ten-day **game opening** on seed 7, failed attempts fell from 4,807 to 934 and completed attempts also fell from 8,874 to 7,991. Both versions had one starvation warning and no recorded on-map person deaths. Eight people remained on the map in version 3 and twelve in version 2. People can travel off-map. The three large-party smoke comparisons covered two hours each with 100, 250 and 500 founders. None measures full-day performance at those sizes.

All of these comparisons are small samples. The simulation still uses central settlement planning alongside personal projects. Human senses are modeled through a limited set of physical cues. The simulation does not track every touch, flavor, sound or private thought. Age compression affects fertility and mortality. The original long-run matrix, full workspace Rust suite and cross-platform builds remain outstanding.

## Save a personal decision journal

The optional journal is a separate SQLite file created by a headless simulation. It can start from a new small map, or simulate forward from an existing save with intentions enabled. The original save is left alone. Only decisions occurring during the recording are available. Normal games keep their existing bounded memory and recent decision trace. They do not automatically write this extra file.

```sh
cargo build --locked -p hf-sim --example autonomy_journal
cargo test --locked -p hf-sim --example autonomy_journal
export HF_SIM_THREADS=1
dir=$(mktemp -d)
target/debug/examples/autonomy_journal 7 144000 9 "$dir/history.sqlite" v3
python3 tools/decision_history.py "$dir/history.sqlite" > "$dir/history.html"
python3 -I tools/tests/autonomy_report_test.py
```

For an existing game, replace `7` with `"save=/path/to/world.hfsave"`, give a duration in ticks and choose a living person's numeric ID. Give each recording a fresh path. The recorder refuses an existing file, commits each game hour and marks the run complete after writing its final digest. A stopped recording keeps the completed transactions. The viewer rejects incomplete recordings.

The `people`, `events` and `participants` tables identify people by stable IDs. `transitions` records observed intention changes for everyone. The `attempts` view matches each new start, resumption or change of approach to the recorded result for that person and target. Unmatched ends and expirations remain in the raw history. Several plans can fail on a single tick. The attempt ID preserves the order. An unfinished attempt has no inferred outcome. The selected person's `cycles` and `options` contain the Why panel's reasons, up to ten ranked entries per cycle, the cue and its tick, and the numerical contributions. The panel lists the chosen option first. These are deliberations, which can include fallback choices. A forced action can occur without a cycle.

For example, use this query on the seed 7 recording.

```sql
SELECT id, person, tick, purpose, target_id, initial, ended, outcome
FROM attempts WHERE person = 9 AND tick = 10917 ORDER BY id;
```

At tick 10,917 Daelya's plan for order 53 failed. She changed approach in the same tick, took order 55 to fetch water and completed it at tick 11,056. The five-day journal contains 451 decision cycles and 3,586 options for Daelya. It records 5,047 attempts across the population, with 10 lacking an observed end. Repeating the run reproduced the database byte for byte on the same Linux build. Its final world digest matched the separate, untraced experiment. A second test started from a save at tick 2,400 and reached the uninterrupted one-day digest. All three input save files retained their checksums.

The debug log from the first day of seed 7 showed a change in at least one available score in 804 decisions. In seven clear cases, removing the cue adjustments moved another option into first place. This comparison holds available targets and circumstances fixed. It excludes lower-ranked exploration choices and margins within the log's rounding error. The paired runs measure the effects of switching off the entire feature.

## Verification and cost

The 29 Rust integration targets listed above passed 193 tests. The additional journal regression passed. The older policy digests for the CLI's 2,400-tick seed 7 smoke run matched both earlier builds, and all three item ledgers balanced. The release preset remains unchanged. This was an optimized development build, with debug symbols disabled.

The 31 Godot scripts compiled, the inspector scenario passed and all 110 client checks passed. The full suite still prints its existing ObjectDB cleanup warning at exit. The separate inspector scenario did not print it. Workspace Clippy with warnings denied, formatting, enum order, reference checks and the report tests passed.

```sh
python3 tools/autonomy.py --bin target/debug/examples/autonomy --control previous --policy v3 --seeds 7 --ticks 28800 --timing-only --repeat 5 > /tmp/timing.jsonl
```

Five one-worker pairs without detailed observation on the small seed 7 map ran for a day each. The median paired difference in mean tick time was +2.44% for version 3. The paired differences ranged from −7.84% to +5.16%. Median paired changes in p50 and p95 were +2.88% and +3.90%. Median peak memory was 15,064 KiB in version 2 and 14,812 KiB in version 3. These measurements reflect this machine and workload. They exclude the cost of writing the optional journal.
