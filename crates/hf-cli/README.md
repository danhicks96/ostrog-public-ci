# Headless tools and diagnostics

[Root map](../../README.md#architecture-map) · [Simulation](../hf-sim/README.md) · [Tools](../../tools/README.md)

From a fresh source checkout, install the toolchain in [rust-toolchain.toml](../../rust-toolchain.toml) and run:

```sh
cargo run --locked --release -p hf-cli -- run --small --seed 7 --agents 12 --ticks 2400
```

This exercises world generation and stepping and prints a digest. It does not start Godot or verify
the real client's imports, rendering or sound. [Contributing](../../CONTRIBUTING.md) explains the pinned
source-asset bootstrap for full checks; [hosted CI](../../.github/workflows/ci.yml) defines the separate
manual route and cross-platform digest coverage. A green cheap push job is not evidence of a full run.

[CLI commands](src/main.rs) include runs, profiles, soaks, save recovery and probes. The current opt-in
[decision log](../hf-sim/src/debuglog.rs) captures scored choices, plan failures, abandonments and day counters,
not every intermediate state. Keep separate what a run measured and what it merely configured.

## Resident measures

Run `ostrog soak --opening --seed 1 --days 31 --alive --csv seed1.csv` to compare the first 30
days with the final day. The daily results stay in `seed1.csv`. The companion `seed1.alive.csv`
has one row per 30 completed days and one at the end, with no duplicate on a boundary.
Day 31 includes the run so far. Relationship measures use the most recent look, except
`ties_hostile`, which pools those looks. Without `--csv`, the daily results go to stdout
and no companion file is created.

The final stderr report keeps the first three fields `ALIVE key value`. Seven keys have
[published targets](../../docs/NORTH-STAR.md). For example,
`ALIVE work_share 0.12 target 0.15 below` means that residents spent 12% of their waking
hours working and fell short of the 15% minimum. For a ceiling such as `mood_hi`, exceeding
the limit also reads `below` because the result falls short of the goal. Equality counts as
`ok`. An `unsampled` result has no usable observations, such as no surviving partner with
a reading at ten days. The numeric field and CSV keep the report's usual zero in that case.
Keys without a published limit carry no verdict. These measures leave the technical
`SOAK PASS` checks for stalls, item accounting and memory unchanged.

Read `standing_share` as a measure of what a watcher can see. It combines the idle
and loitering counters. The latter also includes waiting, mourning and a brief handoff
because they use the standing pose. To investigate a high share, check the day report
for blocked work and the person's recorded reason before changing a preference.

## Measure before optimizing

Use fixed seed or save, engine, build mode, tick count and machine class. Record both commit IDs and repeat
the same command. Use the CLI profile for per-system time; soak for longer-tail timing, stalls and memory.
Measure [snapshot copy](../hf-godot/README.md), [Godot frames](../../godot/README.md) and
[save capture/write](../hf-sim/src/save/README.md) independently.

For new worlds, `run --policy enhanced` opts into the [autonomous decisions experiment](../../docs/AUTONOMY.md). This selects version 5. Use `v4`, `v3` or `previous` to replay versions 4, 3 or 2 and `baseline` for the original rules.
The default is `baseline`. Use the [paired runner](../../docs/AUTONOMY-EXPERIMENTS.md) to vary weights and compare outcomes.
