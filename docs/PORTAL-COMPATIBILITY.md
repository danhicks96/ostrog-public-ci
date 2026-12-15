# Portal save compatibility

## Current-build continuity

The [regular tests](../crates/hf-sim/tests/portal_compatibility.rs) compare an uninterrupted seed 6 Enhanced world with a checkpoint taken on day three and continued for one hour. They compare the world and every user table in the chronicle. Both runs use the current simulation. A tuning change may change both results without breaking continuity. Use a separate opening comparison against an earlier report to measure that change.

```sh
cargo test --locked --release -p hf-sim --test portal_compatibility
```

The synthetic legacy test exercises worlds with and without an arrival. With an arrival, known outcomes retain their original truth. The current conversion creates a living lost person for each unsettled slot, even if its old hidden outcome was negative. The test documents that existing rule. Reconsidering it requires a separate migration decision. Rumours transfer once. The tests also check baseline and custom policies, a failed staging write, favourites, and two forms of damage to the newest slot.

## Release gate for the archived portal save

Use the private release evidence file `evidence/portal.hfsave/` from the original opening comparison archive for commit `cf659438cc5118c072c44853fe81540d629658ee`. Keep it outside the source-only repository. This is a headless seed 6 Enhanced save at tick 3169246800, format 2, game version 0.2.0. It was created from an in-memory chronicle with no favourites. Version alone does not identify this fixture.

| File | SHA-256 |
|---|---|
| manifest.json | `436210fc0c92d923aadb19150fc524370ccd361c3f5cb09e913f292e4fea2361` |
| world.bin | `0c16873beee4bb91cf91303aa6d1905b7a68947052f304426283f7bf847b73d0` |
| chronicle.sqlite | `6110bda0aa54a2fd659d3c94d7d4145cd8999e95cf85a81fd54adda76471db4a` |

```sh
OSTROG_PORTAL_FIXTURE=/absolute/path/to/portal.hfsave cargo test --locked --release -p hf-sim --test portal_compatibility archived_portal_loads_without_regeneration -- --ignored
```

Require one passing archived test for the candidate. The default suite skips it. Missing evidence or a zero-test result leaves the gate open. Record the commit, platform, hashes and log. The loader receives a verified disposable copy. The test checks directory contents and modification times, each original table against an independent SQLite read, saved policy, traveller states, then continued play and a fresh round trip. Compare every original MessagePack key and value with the loaded world before advancing time. Additional map keys are allowed. Check the scratch parent for unexpected sibling files as well. These checks cannot detect files created and removed between observations. Changes to metadata rows, the snapshot format, policy versions or the meaning of old fields need explicit migration review. The hashes identify only the original files. Never update them to fit a new run. For a deliberate schema migration, review the mapped columns and retained facts explicitly.

Also capture a separate save through the packaged client's default Baseline path with favourites. Use a complete, closed save directory. Copying a live working database alone may omit uncheckpointed rows. Record its build, hashes and observed settings. Check restart, continued play, favourite identities and a Missing Seven digest comparison on native Windows and Linux. Baseline policy fields may be omitted on disk, so record the effective defaults separately. Test native close during a delayed save, a failed write, updater exclusion, corrupt-slot recovery, upgrade and rollback under [#893](https://github.com/danhicks96/ostrog-public-ci/issues/893) and [#872](https://github.com/danhicks96/ostrog-public-ci/issues/872). Preserve the original through rollback.

For intentional behavioural changes, document affected versions, the first expected divergence and whether existing worlds keep their rules or migrate. Preserve recorded history.
