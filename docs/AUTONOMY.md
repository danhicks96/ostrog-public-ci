# Autonomous inhabitants

The reference checkout is `ff5e3fd90225de0ecbd4443341b45eb9c1befa0b`. New worlds still use baseline decisions by default. To try the latest policy, enable **Enhanced decisions (experimental)** on **Review**. Select a person and use **Follow**, **Why?**, **Pin memory** and **Moments**. [The inspector guide](../godot/scripts/README.md) describes what each view can establish. A decision trace starts when you select someone. It cannot recover unrecorded alternatives from earlier days.

The headless equivalent for a new small world is

```sh
target/debug/ostrog run --policy enhanced --small --agents 12 --seed 7 --ticks 2400
```

Use [the experiment guide](AUTONOMY-EXPERIMENTS.md) for paired runs, measurements and longer experiments. The policy version and the save format have separate meanings. All five policies use named-field format 2. Version 1 is `baseline`, version 2 is `previous`, version 3 is `v3`, version 4 is `v4` and version 5 is `enhanced`. [Shared traditions](TRADITIONS.md) covers version 5. [Perception lines and decisions](FIELDWORK.md) describes version 4. [Personal experience and succession](EMERGENCE.md) covers the new rules, results and limits. Absent policy fields restore baseline behavior. Empty extensions and the baseline policy are omitted when writing. A custom policy, active and suspended tactics, experiences and social commitments travel with the world. Counters, the selected person's trace and the proposal board are transient.

## How a decision becomes an action

```mermaid
flowchart TD
  A[Physical state and urgent needs] --> B{Can decide now?}
  B -->|No| C[Continue activity or respond to danger]
  B -->|Yes| D[Personal observations and community work]
  D --> E[Generate targets and keep bounded shortlists]
  E --> F[Check safety, reachability, claims and cooldowns]
  F --> G[Score eligible candidates and record alternatives]
  G --> H[Rank four choices and review recent repetition]
  H --> I{Can the plan acquire its resources?}
  I -->|Yes| J[Move and recheck the target]
  I -->|No| K[Record obstacle and try a bounded fallback]
  K --> H
  J --> L{Outcome}
  L -->|Interruption| M[Release claims and suspend eligible tactics]
  L -->|Failure| N[Update evidence and delay another attempt]
  L -->|Success| O[Change the real world and record progress]
  M --> D
  N --> D
  O --> D
```

Ordinary scheduling keeps the existing 24-decision budget. Forced states and emergency actions can displace ordinary work. A promise raises the value of a meeting. It cannot force the other person to abandon a job. A project creates a designation. Only a successful work plan acquires its leases. A suspended intention carries an identifier and expected outcome, never a reservation. Returning to work requires a new choice and acquisition. A person can retain two suspended tactics and 24 outcomes. The daily review caps current ambitions at three and past ambitions at eight.

## How a place or a practice changes

```mermaid
flowchart LR
  A[Sleep roughly or observe a shortage] --> B[Form an ambition or proposal]
  B --> C[Check remembered supplies and existing orders]
  C --> D[Build, deliver or craft]
  D --> E[Real shelter, storage or workshop]
  E --> F[New sleep, preservation and work options]
  F --> A
  D --> G[Witness work or meet a teacher]
  G --> H{Both willing?}
  H -->|Yes| I[Meet, demonstrate and practice]
  H -->|No| J[Remember refusal and wait]
  I --> K[Learn a technique and take work]
  K --> L[Duty or teaching custom]
  L --> G
  K --> D
```

## Implementation checklist and branch index

Search the symbols in `crates/hf-sim/src`. Each entry describes an implemented path. Scope limits and the verification ledger follow below.

| Milestone | Entry points | Behavior to inspect |
|---|---|---|
| 1. Policy and diagnostics | `policy::DecisionPolicy`, `why::Considered`, `intent::Metrics`, `debuglog::decision` | World settings, score terms, rejections, choice and commitment |
| 2. Alternatives | `systems/decide.rs` • `Shortlist`, `secured`, `located`, `suitable` | Up to eight per bounded family, exceptional patients, close social contacts, water and food alternatives |
| 3. Ambitions and intentions | `aims::form`, `additional`, `progress`, `intent::begin`, `reconcile` | Daily formation, deadlines, actual achievements and displaced work |
| 4. Anticipation | `systems/decide/deliberation.rs` • `evaluate`, `pressure`, `protective` | Walking and activity time, remaining food, water and rest, darkness and material delays |
| 5. Personality | `current_dispositions`, `Ranking::pick`, `purpose::DELIBERATION` | Expressed dispositions and recent outcomes from v4 onward. Earlier policies sampled close scores using seed, person and tick |
| 6. Learning | `experience::confidence`, `tell`, `question`, `investigate`, `adjustment` | Age reports, check a remembered place, update source trust and remember outcomes |
| 7. Recovery | `intent::failed`, `Intent::blocked`, `experience::blocked`, `start_work` | Failure stage, temporary avoidance, alternative plan and renewed progress |
| 8. Projects | `initiative::step`, `Board::post`, `propose`, `still_useful` | Daylight reviews every two hours, shelter, missing fittings, workshop pressure, storage, practice and shared hearths |
| 9. Cooperation | `cooperation::consent`, `willingness`, `appointment`, `request_food`, `share_food` | Decline, meet later, share a real portion, expire a promise or remember help |
| 10. Succession | `initiative::work_fit`, `work::skill_for`, `cooperation::offer`, `demonstrate`, `teach` | Execution skill, diminishing habit, scarce techniques, lessons and substitution |
| 11. Culture and places | `cooperation::tradition`, `systems/culture.rs`, `Board::site` | Teaching customs, transmission, lapsed practices, nearby shelters and worn routes |
| 12. Watcher | `view/watcher.rs`, `view/alive.rs`, `view/block.rs`, `godot/scripts/main.gd` | Purpose, alternatives, memories, provenance and linked events |

The old ambitions still have distinct opportunities. A bed can involve planks, a frame or a lean-to. A friendly approach depends on suitability and consent. A fine piece can prompt study, practice or production. A grudge discourages contact. New wants use the same review cycle for food security, proximity to family, finishing work, understanding a record, mastery, caring for a dependent, a roofed sleeping place, belonging, a gathering place, teaching, reconciliation, visiting a previous camp, carving and earning a role. These are opportunities with deadlines. Several need existing work, remembered evidence or another participant.

## Tuning reference

Use `--overrides` on the paired driver, changing one parameter per comparison. For example, run the repair fixture first, then isolate repair over one day with the same seed in each arm.

```sh
cargo test --locked -p hf-sim --test autonomy_choices repair_weight
python3 tools/autonomy.py --bin target/debug/examples/autonomy --policy baseline --overrides '{"repair":0.35}' --seeds 7 --ticks 28800
```

| Configuration keys | Baseline | Enhanced | Where the value matters |
|---|---|---|---|
| `repair`, `sweeping`, `study` | 0.25, 0.25, 0.25 | 0.35, 0.30, 0.35 | Personal chores and reading |
| `wander`, `loiter`, `unsecured` | 0.35, 0.20, 0.05 | 0.35, 0.20, 0.10 | Daytime alternatives and leisure while insecure |
| `work_priority` | 0.12 | 0.12 | Work multiplier of 0.5 plus priority times coefficient |
| `familiar`, `unfamiliar` | Duty fit of 1.5–1.6, 0.8 | 1.4, 0.9 | Habit before experience and small-settlement adjustments |
| `hearsay`, `distance_scale`, `kinship` | 0.6, 40, 0.4 | 0.6, 40, 0.4 | Report strength, travel discount and care for relatives |
| `ambition_weight`, `commitment_weight`, `risk_weight` | Inactive | 0.8, 0.5, 0.9 | Goal relevance, resumption and forecast cost |
| `temperature` | Inactive | 0.05 | Eligible discretionary choices within 15% of the best score |

The independent switches are `multiple_targets`, `soft_gates`, `ambitions`, `intentions`, `anticipation`, `learning`, `senses`, `cooperation`, `projects`, `exploration`, `culture` and `personality`. All start off in baseline and on in enhanced. A switch can depend on an opportunity created elsewhere. In particular, switching off cooperation removes the usual source of teaching promises. From version 2 the simulation aligns work selection with execution skill. Disabling all switches alone does not restore version 1.

Keep emergency weights fixed when comparing discretionary changes. Compare the eligible count first. A coefficient cannot rescue a target filtered out before scoring. In the ranking diagnostics the first five terms are additive adjustments to the existing multiplicative score. The sixth estimates the family coefficient's contribution already present in that score. Pivotal counts hold eligibility and the shortlist fixed and precede exploration. Use actual paired runs to check effects of changing those inputs, achievability and downstream consequences.

## What the diagnostics can show

`--debug-log /tmp/decisions.jsonl` on `ostrog run` records the policy in its header. The ordinary scored branch marks every eligible option as available. From version 2 the additional `evidence` object contains a purpose and target, linked ambition, duration in ticks, risk, rejection, base, multipliers, six contributions and the corresponding personal belief when available. A belief's position and timestamp belong to the observer. Unrecorded origins stay unknown. The choice in a decision row precedes planning. Check the plan failures and the inspector's recorded attempts for a fallback. Special band decisions bypass ordinary scoring.

| Controlled comparison | Observable difference |
|---|---|
| Repair or rest | Changing repair alone from 0.25 to 0.35 moves its score from 0.170 to 0.238 across rest at 0.200. The successful plan uses a plank and restores the structure. |
| Patients | A stranger two tiles away scores 1.047619 against a child ten tiles away at 1.20. Removing kinship or increasing the stranger's urgency changes which patient gets the order. |
| Equidistant berries | At hunger satisfaction 0.6, confidence 0.5 and 1.0 give 0.175610 and 0.351220 against the other stack at 0.280976. |
| Forage outcome | Fruit 0.30 and 0.31 give the same initial choice at 0.3456. The depleted site produces a negative experience and a new destination. A successful harvest yields two berries before eating. |

## Validation and handoff

The commands below use a Linux checkout with Rust 1.95.0, the pinned client assets imported and Godot 4.6.3 on PATH. In the prepared cloud checkout, run `. .tools/activate-ostrog` from the repository root first. The development profile here has debug symbols disabled and optimization level 1.

```sh
export CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_OPT_LEVEL=1
cargo build --locked -p hf-sim --example autonomy
cargo build --locked -p hf-cli -p hf-godot
cargo test --locked -p hf-sim --no-fail-fast \
  --test autonomy --test autonomy_choices --test autonomy_learning \
  --test autonomy_projects --test autonomy_social --test autonomy_replay \
  --test autonomy_routes --test autonomy_succession --test autonomy_watcher --test why_lens --test aims --test aims_pursuit \
  --test debuglog --test autonomy_intent --test work_needs_break --test duties \
  --test resume --test threads --test flight_recorder
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -j 3 -- -D warnings
python3 -I tools/enum_order.py . ff5e3fd90225de0ecbd4443341b45eb9c1befa0b
python3 -I tools/docs/readme_flags.py
python3 -I tools/docs/readme_tables.py --check
python3 -I tools/docs/readme_tables.py --check-maps
python3 -I tools/tests/readme_tables_guard_test.py
python3 -I tools/tests/client_automation_guard_test.py
python3 -I tools/tests/world_renderer_guard_test.py
python3 -I tools/tests/debuglog_build_ref_test.py
git diff --check
```

Install the matching local extension with the client closed. Use a temporary user directory for tests.

```sh
install -Dm755 target/debug/libhf_godot.so godot/bin/linux/libhf_godot.so
(
  export XDG_DATA_HOME="$(mktemp -d)"
  tools/godot --headless --path godot -s "$PWD/tools/gd_check.gd"
  tools/godot --headless --path godot -s "$PWD/tools/tests/autonomy_inspector.gd" -- --stage=demo --seed=7 --steps=0
  tools/godot --headless --path godot -s "$PWD/tools/gd_test.gd"
)
```

Run `tools/godot --path godot` to play. The locally compiled library and generated assets stay outside the patch.

## Scope and open questions

- The forecast covers the current trip and action. It does not schedule a full sequence of future tasks. The six counterfactual families do not isolate every individual multiplier. The runner can compare whole worlds after one setting changes.
- Personal food and water knowledge, questions and observation have explicit tests. Some older settlement, work and relationship branches still use community or live world information. No exhaustive proof of knowledge isolation or ownership of every forced activity change has been established.
- Projects cover selected shortages and observed opportunities. Central planning remains enabled in normal play. A household goal means an owned sleeping place under a roof. Returning to a camp is a visit. Neither creates a new legal household or migration system.
- Social help focuses on meetings, food and teaching. People can apologise, introduce a teacher and lend a record for study during a meeting. A general inventory lending system that spans trips, third-party dispute mediation and broader communal planning remain open.
- Teaching customs and changed sites exercise cultural and physical feedback. Other possible traditions, such as enduring childcare conventions, need longer observation and additional rules.
- A short run with no stalls cannot establish lifetime stability, generational succession or balanced survival across climates. See the experiment log for the sampled populations, timing variability and runs still outstanding.

## Historical results for version 2

These measurements and the descriptions of enhanced behavior below refer to the first enhanced build, now called `previous`. See [version 3](EMERGENCE.md) for the follow-up.

### Original checks

- All 83 focused Rust tests passed across the targets above excluding the separately run `resume` and `threads` suites. The enhanced replay compared one and six workers, tracing and no tracing, an enhanced save with a nondefault coefficient and a legacy format-2 fixture. Six adults under both policies ate, drank and survived a controlled day with plentiful resources. The guard allows sleep and rejects a ten-hour continuous waking activity.
- The four legacy resume tests passed. Seeds 1 and 3 both matched uninterrupted play at day 30 after reloading day 10. The legacy two-day, 500-person test matched one worker with six. Those five baseline checks ran during integration. The combined invocation also picked up a new loan test ahead of its library rebuild. After rebuilding, all ten social tests passed in the 83-test run, including the physical return and lease check.
- The CLI run below reproduced the reference baseline digest `2dc569226c464f0421b08c7c6219f682b0f28e0fd05756537aef6d784cb5d4ef` and the enhanced digest `9ce231d04750db5c5af12b17bb1943015e3594569f988d3ab655455d7967157b`. Both item ledgers balanced. Of 298 scored options in the enhanced log, 190 carried a recorded belief. Availability agreed with the rejection field for every one.
- Rust formatting, workspace Clippy with warnings denied, enum prefix, generated reference and the Python guards listed above passed. The full workspace Rust test suite and cross-platform builds remain unrun.
- Godot compiled all 31 scripts. The inspector fixture passed, including the policy toggle, comparison, history and save/load. All 110 client checks passed. The full suite printed an ObjectDB cleanup warning at exit. The original 108-test script from the reference revision produced the same 19 leaked instances with the current client. The isolated inspector test emitted no such warning. The full suite also deliberately requests missing timelapse images and parses malformed save metadata.

```sh
target/debug/ostrog run --policy baseline --small --seed 7 --agents 12 --ticks 2400
run_dir=$(mktemp -d)
target/debug/ostrog run --policy previous --small --seed 7 --agents 12 --ticks 2400 \
  --save "$run_dir/day.hfsave" --debug-log "$run_dir/decisions.jsonl"
```

### Inspect a comparison offline

```sh
python3 tools/autonomy.py --bin target/debug/examples/autonomy --policy previous --threads 1 --seeds 7,11,19 --ticks 144000 > /tmp/five-days.jsonl
python3 tools/autonomy_report.py /tmp/five-days.jsonl > /tmp/report.html
```

Open the report locally, filter by seed and expand **Variant · recorded links**. Read each link from top to bottom. Names can repeat, so follow the person and event identifiers. The report is self-contained. It also accepts several paired JSONL files as arguments.

### Three five-day replays

These observations are from the small map with 12 founders and 144,000 ticks per arm. A second observer collected the events below independently. All three enhanced final digests matched the paired driver. The observers do not assign jobs or select participants.

- **Seed 11.** At tick 16,144, event 558 records person 3 teaching Ylunor to dress stone. At tick 38,803 Ylunor taught Wynoya the same craft in event 918. The new custom to train others names event 918 as its origin in event 919. Later, Vella taught Wynoya carpentry in event 1,926. Wynoya made a plank at the same bench Vella had used, in event 1,934.
- **Seed 7.** Halila apologised to Irosin after seeing that Irosin was hurt, event 2,050. Halila later taught Irouthi herb lore in event 2,412. Irosin learned the same skill by watching Halila in event 2,821. The order is recorded. The log cannot establish whether the apology enabled that observation.
- **Seed 19.** Galeiwick learned herb lore by watching Fenila in event 859. Fenila later taught Rosegar through a lesson in event 1,148. One skill reached two other people by different routes.

| Across the three paired runs | Baseline | Enhanced |
|---|---:|---:|
| Decision cycles | 18,195 | 18,779 |
| Attempts selected, including fallback | 18,149 | 29,288 |
| Plans committed | 12,967 | 15,910 |
| Completed attempts | 11,618 | 12,661 |
| Failed attempts | 5,648 | 15,706 |
| Reported inability to reach a work target | 224 | 889 |
| Empty gathering sites | 126 | 42 |
| Recorded on-map person deaths | 0 | 0 |
| Linked endpoints with three or more people | 186 | 368 |

Enhanced choices resumed 728 attempts. Removing ambition changed the highest eligible score's winner 1,189 times before exploration. Failures include multiple attempts in a single decision. In particular, several people can try different routes to the same difficult communal task. Personal setbacks do not cancel a shared job. The higher rate of failed attempts and the increase in failed routes are open tuning issues. The three worlds with enhanced decisions still had 28 active bed ambitions after five days. The enhanced policy requires actual ownership to resolve that want. Baseline also counts simply ending a run of rough nights. These results support leaving the new policy opt-in.

To reproduce the extra observer and include its digest-matched timeline in the report, run

```sh
cargo build --locked -p hf-sim --example autonomy_story
mkdir -p /tmp/stories
for seed in 7 11 19; do
  HF_SIM_THREADS=1 target/debug/examples/autonomy_story "$seed" 144000 previous > "/tmp/stories/seed-$seed.txt"
done
python3 tools/autonomy_report.py --stories /tmp/stories /tmp/five-days.jsonl > /tmp/report.html
```

### One changed choice in the same territory

The new-game wizard calls `roll_seed()` unless given a fixed seed. Replaying the same setup, inputs and policy is deterministic. That lets us isolate a choice without changing the geography, starting households, weather seed or worker count.

```sh
cargo build --locked -p hf-sim --example autonomy_fork
for seed in 7 11 19; do
  HF_SIM_THREADS=1 target/debug/examples/autonomy_fork "$seed" 28800 previous
done
HF_SIM_THREADS=1 target/debug/examples/autonomy_fork 7 144000 previous
```

On seed 7 an observer located the first close alternative chosen by exploration. Two copies matched at tick 1,233. One copy suppressed exploration on tick 1,234 alone. Halgar's active target was the one that differed. Both choices were harvest orders, one at (6, 4, 2), the other at (44, 2, 3). Both copies used the same enhanced policy again from the next tick. The untouched branch matched the ordinary one-day and five-day runs. Neither seed 11 nor seed 19 had an isolated exploration to test within the first day.

At the end of day one, 10 of 12 founders differed in position or activity. By day five all eight founders present in both runs differed by that measure. From the changed decision through day five, the original branch recorded 3 teaching events, 112 building events and 47 conversations. The alternative recorded 0, 118 and 42. Both developed an oak-and-thatch building custom at different times. The trial demonstrates sensitivity to a single choice. It does not establish that every change will persist or explain every intervening event.
