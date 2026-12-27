# Optional delivery and save checks

Use a disposable Linux x86-64 environment without credentials or network. Run
`bash tools/verify-storage/run.sh` from the repository root. This module is
independent of the journey experiment. It creates a temporary local package
and tests the printed Git HEAD in a temporary archive. The model and test
files come from the working tree. Normal builds and CI do not invoke it.

Provision Git, tar, GNU coreutils, grep, diff, Bash, a C toolchain, Clang
(tested with 19.1.7), Rust/Cargo 1.95.0, and the locked Cargo cache in advance.
Use the [official v0.0.25 release](https://github.com/anomalyco/blood/releases/tag/v0.0.25).
Verify the whole archive before unpacking it with its standard library.

```sh
echo '0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84  blood-0.0.25-linux-x86_64.tar.gz' | sha256sum -c -
```

Put the extracted directory on PATH and set BLOOD_SRC to the absolute path of
the [matching source](https://github.com/anomalyco/blood/tree/427981f4d5a53da52eaa1f70b75170bd23c2de46).
The runner checks the compiler, licence and checker package manifest. The
[pre-alpha compiler](https://github.com/anomalyco/blood/blob/427981f4d5a53da52eaa1f70b75170bd23c2de46/.github/SECURITY.md)
has known ownership checker gaps. Keep it isolated. Provide a writable executable
TMPDIR and allow at least 1 GiB of temporary space beyond installed dependencies.

## Delivery

[Work execution](../../crates/hf-sim/src/systems/work.rs) updates the plan
when pickup splits a stack. DropAt targets the selected lot and only debits
accepted units. The model starts with six pine logs and a separate carried
oak log. Take 3, 5 or all 6 for a four-log bench, or take 5 to a bench
requiring oak. In the last case the selected pine goes down intact. A refusal
changes custody while leaving progress, debit and porter credit at zero.

The three phases are waiting, carrying and settled. Each can be fresh or
reloaded. Calls outside their phase leave this single plan unchanged. Reload
represents a successful round trip, abstracting repeated restores to one bit.
The 24 states have 72 transitions. Ordered LOT fields are requested count,
refusal, phase, reload flag, source, hand, grounded remainder, site, debit,
haul count, selected ID (1 source, 2 split) and unrelated cargo count.
Six mutations copy a pickup, lose the selected split, accept a refused lot,
lose excess, disturb unrelated cargo or credit a repeated drop.

The engine guard exercises each case directly and with a snapshot reload
between pickup and drop. It checks the lot IDs, material and quality of a
delivery, ledger, event, serialized porter delivery count, and idle polls.
It also injects a wrong selection after restore. This stages one plan at a
bench. It does not explore pathfinding, scheduling or arbitrary plan replays.

## Recovery

[Save preparation and installation](../../crates/hf-sim/src/save/mod.rs)
record a surface order, stage a world and journal, rotate the original and
publish the replacement. [Chronicle](../../crates/hf-sim/src/chronicle/mod.rs)
deduplicates surface orders. One original generation has zero orders, the
replacement has one. A prepare retry or failed installation can leave the
working journal ahead of the installed slot. Readers use a valid primary,
then its backup. The staging directory is never a read candidate.

Idle, prepared, staged, rotated, installed and cleaned phases distinguish
whether the working receipt exists and whether a read was just observed.
The model has 14 states and 30 enabled transitions. SAVE fields are phase,
primary, backup and temporary generation, working and staged/new receipt
counts, observed generation and observed count. Zero means absent. The
independent Rust table checks every labelled transition for both models.
Mutations duplicate a receipt, lose the old slot, omit a journal entry,
miss fallback, prefer staging or prefer the old generation after publication.

The engine guard stages the final work tick of a floor, prepares twice, blocks
staging with a regular file and verifies the original hashes and reload. It
then saves successfully, reconstructs the rename boundaries from intact
directories, checks the exact floor record and tests mismatched manifest
rejection on read. A separate negative guard adds a spurious order under
a different ID in a disposable working database. No process is killed.
This does not simulate power loss, torn writes or arbitrary concurrency.

Expect 12 matched shortest witnesses, two rejected proof cutoffs (5 and 4
states), two exhausted clean graphs and four passing engine tests including
two expected panics. The result covers these finite abstractions and staged
examples only. These files follow the repository [licence](../../LICENSE)
and [notice](../../NOTICE). Blood and pkg/verify are external, copyright
2026 Anomaly, [MIT](https://github.com/anomalyco/blood/blob/427981f4d5a53da52eaa1f70b75170bd23c2de46/LICENSE).
The temporary package copy keeps its licence. No upstream code is bundled.
