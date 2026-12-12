# Following families across generations

Use the `autonomy_generations` example to compare family histories and settlement outcomes. Each seed generates one small map and one initial population. The runner clones that state before selecting each policy. Every simulated day runs 28,800 full world steps. The observer reads the events after each step and never intervenes during play.

## Run a paired experiment

Run from the repository root. The arguments are mode, calendar days, comma-separated integer seeds and comma-separated policy names. Available policies are `baseline`, `previous`, `v3`, `v4` and `enhanced`. The last one now selects [version 5](TRADITIONS.md).

```sh
cargo build -p hf-sim --example autonomy_generations
HF_SIM_THREADS=1 target/debug/examples/autonomy_generations cohort 5 7,11,19 previous,enhanced > /tmp/generations.jsonl
```

The **cohort** experiment starts with four assigned couples aged 38 to 41, positive partner relationships, one child per couple aged 8, 10, 12 or 14, and 72 extra meals at the founding site. Children come from the simulation's birth routine with their ages adjusted at setup. Their years before the experiment have no simulated history. The four setup births are excluded from observed births.

The life speed setting of 80 advances biological ages four years per calendar day. It also affects fertility and age-related mortality. Daily birth chances can saturate, while work, learning, courtship, food use and seasons still have just five days to unfold. Use this experiment to check whether descendants can mature and participate. It cannot estimate ordinary birth rates or establish decades of cultural continuity.

## Follow ordinary lifetimes

The **natural** experiment uses twelve ordinary founders, default provisions and normal life speed on a small generated map. There are no assigned families. This is a small-world experiment without the full game opening. One calendar year lasts 20 days. A 50-year run takes 28,800,000 steps per seed and policy. Allow substantial time for long runs.

```sh
cargo build --release -p hf-sim --example autonomy_generations
HF_SIM_THREADS=1 target/release/examples/autonomy_generations natural 1000 7,11,19 previous,enhanced > /tmp/generations-natural.jsonl
```

## Read the evidence

One JSON line appears per completed seed and policy. Keep the two modes separate. Compare policies within a seed after checking the same `initial_digest`. Repeat the same command with a second output path and use `cmp` to check reproducibility on the same build. Different final digests alone tell you little about behavior.

- `initial_people` maps person IDs to known parents. `births` gives each later child's ID, parents, event, tick and lineage depth. Depth zero denotes founders or unknown ancestry. Depth two means at least one parent has a known parent. In cohort mode this can include an assigned family. For two successive births during play, check whether a parent ID appears as a child in an earlier birth.
- `census` samples the start and end, daily through a run of up to 100 days or every 20 days for longer runs. Compare living people on the map, remaining initial people, adult descendants, adults born during play, role counts, paths, community cohesion and house plans. People can arrive or leave. House plans include unfinished work.
- `counts` totals observed events and matches. Absent keys mean zero. `examples` keeps the first eight witnesses per match type. `from_parent` includes teaching and learning by observation. A `relay` links a person's first recorded lesson in a technique to that person passing it on to a third individual. The three people need no family connection.
- Role matches count parent-child pairs per role-taking event where the parent previously took the same role during play. The separate `same_role_after_parent_death` count requires a recorded death before the child takes the role. Shared work needs could explain both choices. `inherited` records explicit item inheritance independently.
- `survival.retained_after_teacher_death` checks that a living pupil still knows the technique after their first recorded teacher died. `survival.active_customs` gives unlapsed customs, their origin events and current living adopters in the same community. `also_adopted_by_parent` lists holders with a parent on that custom's adoption record. Shared adoption alone does not identify who taught whom.

Include runs with no births, failed settlements, expired customs and zero transfers when comparing seeds. Use trajectories and linked events to assess persistence. A few seeds can demonstrate an outcome and leave its frequency uncertain.
