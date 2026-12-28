# Contributing

> **Not accepting outside contributions yet.** Ostrog is open source (code: GPL-3.0-or-later,
> see [LICENSE](LICENSE); art and sound: CC BY-SA 4.0, see [LICENSE-ASSETS](LICENSE-ASSETS);
> credit and naming terms in [NOTICE](NOTICE)) and you are welcome to fork it and change it
> for yourself. Until a later version the maintainer is not taking outside issues or pull
> requests, and may close them without review. Forks should use a different name.
> The rest of this file describes the maintainers' own workflow.
>
> Contributions, when accepted, will be licensed on the same terms: code under GPL-3.0-or-later,
> art and sound under CC BY-SA 4.0.

Thanks for your interest in Ostrog. Read [docs/VISION.md](docs/VISION.md) and
[docs/design-rules.md](docs/design-rules.md) first; they hold the design rules a change must keep.

## Design rules in short

- The player watches and gives no orders. Everything built after the colonists arrive is organic:
  assembled tile by tile from materials they gather and refine, never prefab. Prefabs are only for
  structures that already exist in the world (ruins, artifacts).
- Knowledge and skill live in the individuals who learned them, and are lost when they die or leave.
- Every line of history shown comes from a recorded event. The simulation never calls a language model.

## Workflow

1. Open or pick an issue; one change per pull request, branched from `main`.
2. Every behaviour fix adds a guard test that fails without it and a uniquely named
   [fix-log fragment](docs/history/fixlog.d/README.md) (symptom, cause, fix, guard).
   The drain folds these into [FIXLOG.md](docs/history/FIXLOG.md) once per train;
   ordinary PRs do not regenerate the shared log. Existing legacy PR entries count.
3. Run `cargo fmt --all` before committing, then `tools/ci.sh` (fmt, clippy `-D warnings`, tests,
   asset provenance, generated-docs checks). Leave the generated blocks of `docs/REFERENCE.md`
   unchanged in ordinary PRs; source contracts and the save map still must pass. Update hand-written
   flag documentation and save maps with the code that changes them. The drain regenerates the
   reference once after the last merge into each `chore/train-*` branch, with
   `python3 tools/docs/readme_tables.py` (after source-asset generation), then
   `python3 tools/docs/readme_tables.py --check` before pushing the train.
4. Every file under `godot/assets/` needs a row in `tools/art/provenance.toml`.
5. A decision that changes how the game works is proposed in the PR description;
   the drain assigns its number and records it in [docs/DECISIONS.md](docs/DECISIONS.md).
   Do not allocate a decision number or update the shared decision table in an ordinary PR.

## Linux package rehearsal

On Linux x86_64, install Godot 4.6.3 and its official Linux export template. Prepare the checkout's
assets as described below. Build the two native binaries, package them, and verify the checksums.

```sh
cargo build --locked --release -p hf-godot -p hf-launcher
tools/package_linux.sh 0.1.0
(cd releases/linux/0.1.0 && sha256sum -c SHA256SUMS)
```

Use a new version label or set `OSTROG_LINUX_RELEASE_ROOT` to a new scratch directory to repeat a
label. A failed export leaves any completed version unchanged.
Extract both tarballs into a disposable directory. Launch `ostrog.x86_64` from the app archive,
then launch `ostrog-launcher` from the portable archive. Use an isolated Godot profile and check that
a test valley saves and reloads. The portable launcher only starts its installed Linux app. This
command does not build Windows packages or publish anything. Keep the candidate commit, template
and binary hashes, archive checksums, and save/reload result with the rehearsal. Generated CI
art tests the package path and does not clear production artwork.

## Maintaining the maps

The [root README](README.md#architecture-map) is the quick route map. Put deeper contracts next to
their code or data. A folder map should say what it owns, where to start, what writes or reads the data,
when it changes, what survives save and load, and what test or command verifies it. Link to the
authoritative explanation instead of maintaining copies. A parent guide can cover simple leaf folders.

When ownership, data shape, timing, consumers or persistence change, update the map in the same pull
request. Link the evidence used to verify it. Use the existing [decision log](docs/DECISIONS.md) for
major tradeoffs and superseded choices. Verify the maps without assets with:

```sh
python3 tools/docs/readme_tables.py --check-maps
```

For runbooks, include a starting command, expected result, what to do on failure and which evidence
to retain. Use local source inputs and explain extra prerequisites. Compare performance on fixed
seeds or fixtures with both commits, build mode and machine class recorded. Report timing evidence
instead of making uncalibrated numbers into merge gates.

## Privacy and public snapshots

This repository contains source for CI, not a game or media release. Developers bootstrap a
pristine checkout with `python3 tools/ci_source_assets.py` after installing the dependencies
in `tools/requirements-ci-art.txt`. The bootstrap rejects missing inputs, unexpected media,
and changed pixels. Run `--check` before adding audio. Linux CI verifies exact PNG bytes.
Windows rehearsal builds also accept identical dimensions and RGBA pixels from a different
encoder. Use `--exact` to check file hashes on Windows. Never commit or
upload generated PNGs or audio. The Rust job generates PNGs before its unchanged asset tests
and docs checks; the other jobs do not need rendered inputs. Asset provenance now runs in
that job after generation, preserving its coverage without a separate generation pass.

Developers must follow the maintainer-adopted privacy baseline. Keep working history,
private references, credentials, and the review policy and its evidence private. Do not put
those materials in commits, issues, pull requests, build output, or public CI inputs.
Only the approved credit text at its exact locations is excepted; this does not permit other
identifiers, broader suppressions, or personal commit metadata.

Before requesting publication approval, prepare a fresh snapshot with one root commit and
explicit neutral author **and** committer names and email addresses. Preserve private history
separately. Use a reviewed scanner outside the snapshot, in enforced offline isolation, to
check the exact commit headers, tracked paths and file contents as data. Never execute
snapshot code during that audit or let it supply policy exceptions. Bind the result to the
exact commit, tree and artifact digest. Changed bytes require a new exact-artifact check;
unresolved matches or required coverage gaps hold approval. Keep matches and policy records
private. Privacy approval does not establish asset rights or authorize publication.

Keep the existing development repository private as upstream; never mirror it raw into the
public repository. After the clean export and exact offline review, obtain explicit owner
approval of what may cross that boundary. Make the first handoff manually, then verify real
public push and pull-request CI on that exact commit. Private validation hosts may run private
checks. Automating export and verification is an option only after that first CI proof; it does
not imply automated pushing or publication. Agreement on this workflow is not approval to
push a snapshot.

The public snapshot workflow runs Rust formatting, linting and tests, generated-document
checks, Linux/Windows simulation digest comparison, asset integrity/provenance checks, and
export-structure checks. Generic identifier checks on added lines and pull-request text run
on pull requests. Public CI receives no private policy and does not replace the offline audit,
asset-rights review, or Godot import/render and canonical game checks. Its read-only workflow
neither merges nor publishes. A local result is not evidence that hosted checks ran.
