# One journey, one traveller

This optional experiment checks the custody of one article across one trip.
It runs outside Cargo's normal test discovery. No game, save, dependency or
workflow changes are needed.

## Run offline on Linux x86-64

Use a disposable environment without credentials. Blood is pre-alpha. Its
[security policy](https://github.com/anomalyco/blood/blob/427981f4d5a53da52eaa1f70b75170bd23c2de46/.github/SECURITY.md)
describes ownership checker gaps. Use trusted inputs and isolate native execution.
The runner needs Bash, Git, tar, GNU coreutils, diff, grep, Rust and Cargo 1.95.0,
a C toolchain, Clang (tested with 19.1.7), and a Cargo cache populated for this
revision's locked dependencies. Prepare these inputs before going offline.

1. Get [v0.0.25](https://github.com/anomalyco/blood/releases/tag/v0.0.25).
   Check the entire archive before extracting it, including the bundled standard
   library. Keep its directory layout intact. Put its directory on PATH.
2. Set BLOOD_SRC to an absolute path to the matching [source tree](https://github.com/anomalyco/blood/tree/427981f4d5a53da52eaa1f70b75170bd23c2de46).
   The runner checks the compiler, the source licence and the sorted SHA-256
   manifest of the 40 pkg/verify Blood files. These checks pin content and
   do not authenticate the publisher.
3. From the repository root, run the second command below. The engine uses
   the printed Git HEAD via git archive. Uncommitted engine changes are excluded.
   The model, oracle and fixture come from this working directory.

```sh
echo '0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84  blood-0.0.25-linux-x86_64.tar.gz' | sha256sum -c -
bash tools/verify-trip/run.sh
```

The script uses local packages and locked offline Cargo. It makes a temporary
workspace and target directory, then removes them on exit. Use a writable,
executable TMPDIR. Check that it ends with `Journey verification passed`.
Keep this manual and separate from release checks.

## What a pass means

* Blood explores two starting cases for person 7 and article 41. A held tool
  stays held. A carried load goes to ground on departure and stays there.
  Independent local and away slots can expose a duplicate. Exactly one live
  or saved record owns the slots. Zero means empty.
* One receipt records 0 initial, 1 away, 2 returned or 3 aborted. Successful
  return grants one credit. The receipt, credit and abort are model assumptions.
  They let us test retry semantics without adding fields to the game.

| Call | Effect |
|---|---|
| out | Move 0 to 1. All other phases replay. |
| closed | Deny in 1. Invalid otherwise. |
| in | Move 1 to 2. Replay in 2. Invalid otherwise. |
| abort | Move 1 to 3. Replay in 3. Invalid otherwise. |
| save | Store the live or restored record and clear the writer. |
| resume | The only enabled action while stored. Restore and clear the image. |

Successful moves return to live mode. All refusals, invalid requests and
replays preserve the whole state. Six injected faults must produce specific
shortest traces for duplicate identity on restored return, partial rejection,
lost receipt on restore, double credit, copied equipment and lost commit.
A four-state cutoff must return Bounded. Only Proved with an exhausted graph
passes the clean run.

The independent Rust breadth-first walk represents phase, mode and tool choice.
It projects the slots on output. Sorted records compare every source, action,
result and successor including self-loops and duplicates. Expect 24 states,
88 edges, maximum shortest distance 4 and 36 successes, 4 denials, 20 replays
and 28 invalid calls. This checks the finite model and its independent table.

The separate [engine fixture](journeys.rs) calls [journeys::step](../../crates/hf-sim/src/journeys.rs)
at daily decision ticks in a staged small world, seed 3471. It checks both
items, one departure, a [snapshot](../../crates/hf-sim/src/save/snapshot.rs)
round trip, unchanged serialized state and empty events at a dissolved home,
one return, a second round trip and a repeat poll. It rebuilds navigation
after restore and clears curiosity before return to exclude a new trip.
This single example cannot establish full engine equivalence, arbitrary crash
recovery, concurrency safety or multi-trip behavior.

These files follow the repository [licence](../../LICENSE) and [notice](../../NOTICE).
Blood and pkg/verify are external tools, copyright 2026 Anomaly,
[MIT](https://github.com/anomalyco/blood/blob/427981f4d5a53da52eaa1f70b75170bd23c2de46/LICENSE).
The temporary package copy retains its licence. No compiler or library is bundled.
