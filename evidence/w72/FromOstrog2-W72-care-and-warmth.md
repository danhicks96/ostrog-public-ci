# W72 • Two failures on 6f5a3e21902e676174a1ea53ba4458b88644d93e

This supplies the two missing runtime checks. Both acceptance tests in [probes.rs](probes.rs) fail on the pinned main. The controls pass. No tuning or production changes.

## #1660 • care_window

Small seed 29. A single upright person receives a torso cut through health::wound (severity 0.60, bleeding 0.40). Step hourly health at the +600 cadence for up to 100 hours. At hour 53 the untreated patient loses eligibility with severity 0.3456, blood 0.5760 and bleeding still 0.4000. Death follows at hour 88. A staged stitched wound with bleeding stopped and an arm cut of the same severity both survive 100 hours without a missed bleeding hour.

Body::needs_care (body.rs:484) omits persistent bleeding. Hourly health (systems/health.rs:498) lets organ severity decrease without clotting. Tending checks the predicate at both admission (decide.rs:3487) and continuation (act.rs:1143). A general predicate change also affects the helper's eligibility. This isolates the patient predicate, not spontaneous treatment or its incidence.

## #1627 • warm_spot

Small seed 2851, day 30, 10:00 plus 300 ticks. Stage −10°C after rebuilding caches, which otherwise resets weather. Start at (20,20,2) with hearths at (20,24,2) and (27,20,2). Run the chooser, actions and movement for up to 160 ticks and probe cold exposure again. In each arm a position-matched far-side control warms from 0.3082 to 0.5082.

| Single change | Destination | Final warmth | Result |
|---|---|---:|---|
| Neither | Near south | 0.5082 | Pass |
| Granite north of near fire | Near south | 0.5082 | Pass |
| Forget near fire | Far south | 0.5082 | Pass |
| Granite south of near fire | Forage at (60,20,2) | 0.2694 | Fail |
| Near fire expired via fuel step | Near south | 0.2694 | Fail |

The chooser (systems/decide.rs:3324 onward) minimizes distance among known completed reachable hearths before checking its one south stand. It does not check for heat there or retry the farther hearth. Keep the unknown-fire control. A future fix must respect what the settler can observe. The cold steps measure exposure directly, not elapsed hours of a natural run.

## Reproduce on Linux

From the evidence branch at this revision, with a clean Cargo target:

```sh
export CARGO_TARGET_DIR=target
cargo build --locked -p hf-sim --lib
rustc --edition=2021 -O --test evidence/w72/probes.rs --extern hf_sim=target/debug/libhf_sim.rlib -L dependency=target/debug/deps -o target/w72
target/w72 --nocapture --test-threads=1
```
