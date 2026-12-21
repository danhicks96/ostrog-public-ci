# W73 • Frostbite and siege supplies

Tested 6f5a3e21902e676174a1ea53ba4458b88644d93e on Linux. Repros only. No balance or simulation changes.

## #1628 reproduced

[cold.rs](cold.rs) uses small seed 3461, a flat yard, a person at full initial warmth, clear weather and −13.5°C. Positions are pinned. Each hour runs cold at offset 300 and health at 600. First frostbite appeared at hour 13, one hour later than in the earlier report.

| Arm after frostbite | Full warmth | First zero after intervention | Death |
|---|---|---|---|
| Remain outside | — | 14 | 21, eighth zero check |
| Six hours by an active hearth | 19 | 33 | 33, first zero check, old severity 0.0600 |
| Thirty hours by hearth, old wound healed | 43 | 57 | 64, eighth zero check |
| Six hours by hearth, add clothing | 19 | 60 | 64, fifth zero check |

[Cold check](https://github.com/danhicks96/ostrog-public-ci/blob/6f5a3e21902e676174a1ea53ba4458b88644d93e/crates/hf-sim/src/systems/hazards.rs#L1350-L1364) tests current zero warmth against the oldest remaining frostbite timestamp. Full rewarming does not change that timestamp. This shows the stale clock and does not establish a universal grace period.

## #1599 mechanism reproduced, historical trajectory not reproduced

[host.rs](host.rs) ran the normal wizard from seed 81001 for 42 days. Missing Seven, Steady, 128 square, lifepaths, 5000 ancient years, 150 history, 500 realm, slots 0/1/2. Samples at formation and every 100 ticks record carried food, known fruiting plants within 25 tiles (positive fruit, no path check), starvation and band state.

Both bands were ordinary five-person bands from site 2. Day 26.9173 had no rations, three hungry days at home, and camp temperature 13.63°C. It left on day 28.7847 with 31/30 loot and two losses. No starvation was sampled. The next band arrived day 40.9173 at 3.63°C, no rations, four hungry days at home. Still camped at the cutoff. No winter host appeared, so the historical three starvation deaths are unconfirmed here.

[staged.rs](staged.rs) takes the same setup two hours in, jumps to winter dawns and calls the real daily threat step. At day 36 use site 2, population 200. Compare three independent copies.

| Origin food per person | Grudge | Host | Post-step origin food | Carried food |
|---|---:|---:|---:|---:|
| 20 | 5 | 10 | 3832.1567 | 0 |
| 20 | 0 | none | 3832.1567 | — |
| −4 | 5 | 10 | −967.84326 | 0 |

The fed expedition neither received food nor charged its origin. The famine arm created none. For a separate gate check, put the fed host into camp with zero hunger meters and no plants or items. All ten registered starving. On the next band step, zero losses kept them camped. Changing only the recorded loss counter to five produced Leaving. This isolates the gate, without simulating five deaths or proving how long the host stays.

Spawn initializes hunger without provisions (threat.rs:686). Camp foraging restricts known plants to 25 tiles until already leaving hungry (systems/decide.rs:1718). The camp exit gate (threat.rs:958) checks loot, losses, elapsed time and siege lift. Hunger is absent. This evidence does not set ration size or withdrawal timing.

## Run each probe on this evidence branch

```sh
export CARGO_TARGET_DIR=target
cargo build --locked -p hf-sim --lib
for probe in cold host staged; do
  rustc --edition=2021 -O evidence/w73/$probe.rs --extern hf_sim=target/debug/libhf_sim.rlib -L dependency=target/debug/deps -o target/$probe
  target/$probe
done
```
