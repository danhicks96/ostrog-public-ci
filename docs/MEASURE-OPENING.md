# Opening measurements

These tools read the simulation. They do not grant the viewer or residents knowledge, change decision weights or enable Enhanced decisions in the client.

## Compare a return to the same world

Build the headless CLI. A wizard opening uses The Missing Seven, Life paths, 5,000 earlier years, 500 realm years, 150 local years, the seeded region, the original first three travellers and baseline decisions. The engine defaults to steady. The existing `--opening` still selects Classic. Do not combine `--wizard-opening` with `--opening`, `--peoples`, `--agents` or `--provision`.

```sh
cargo build --locked --release -p hf-cli
target/release/ostrog --threads 1 soak --wizard-opening --seed 6 --days 3 --policy enhanced --alive
python3 tools/measure_opening.py target/release/ostrog --jobs 2 > opening.jsonl
```

On Windows the binary is `target/release/ostrog.exe`. Use a fresh output path for each run. The last command runs seeds 1–8 under both policies with and without observation. It writes one JSON object per completed comparison, including any differences. A nonzero exit means the run failed, a comparison diverged or a living reunion could not be attributed. Compare a later build with a saved report using `--compare opening.jsonl`. Differences from the reference also produce a nonzero exit. Classify each difference before updating any reference. Without an earlier reference, this checks observation and report completeness only. Default CI does not execute the full matrix. The local comparison-driver tests use mock records. The CLI tests compare the preset with the client’s declared wizard defaults.

The CLI checks the actual world policy against the requested preset before reporting. The wizard flag adds one `OPENING` JSON line on stderr. The normal daily CSV is unchanged. Without `--alive`, the same setup and final simulation digest are reported with null pace. A matching world digest and chronicle row count do not prove that every row or displayed message is identical. The build revision identifies Git HEAD at build time. Record any working-tree diff separately.

## Read the counters

- Ticks are elapsed since arrival. One game hour is 1,200 ticks. The pace window ends at three days even on longer soaks. A null time means no event observed yet. A null milestone means the run was too short.
- `first_find_tick`, `finds_6h`, `finds_24h` and `missing_72h` refer to the seven original slots. Discovering evidence of death counts. An attempt, rumour or repeated telling does not.
- `return_60h` compares the number of slots accounted for with the accounts held by each founder ID. This is one real hour at uninterrupted nominal 1×. Two people with equal counts can know different things. An account can describe an earlier encounter.
- `first_break_tick` includes the unfound. `first_visible_break_tick` requires that the viewer could be told at that tick. It does not measure what appeared on screen. `breaks_24h` and `founder_breaks_24h` count events.
- `first_pair_tick` and `pairs_24h` describe the start of relationships. `finder_pairs` counts pairs where one partner was the recorded finder of the other alive. The denominator `pairs` is all pairings in the observation window, including relationships between still-unfound travellers. The fraction cannot estimate the chance of romance after a rescue. The recorded finder is the first eligible agent chosen by the simulation. Nearby witnesses can receive accounts without that credit. The report keeps original slot and agent IDs, then checks discovery locations at the transition tick. Missing or conflicting finder evidence increments `unattributed_reunions`. In that case or with no pairs, the share is null. Never infer identity from display names.
