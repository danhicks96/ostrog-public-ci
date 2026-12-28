# Ostrog reference

For your first session, start with [First watch](FIRST-WATCH.md) or
[make an illustrated guide](SCREENSHOTS.md). This reference covers the current
source build, controls and diagnostics. The [documentation index](README.md)
separates playable features from design proposals and archived checkpoints.

Ostrog runs the simulation locally in Rust. Godot draws the world and shows the
accounts that people have gathered. A fixed setup, policy and seed let you compare
outcomes. A new game can draw a fresh seed. The long reference tables are
[generated from source](#regenerating-the-tables).

## Contents

1. [What you see](#1-what-you-see)
2. [Build, run, test](#2-build-run-test)
   - [Requirements](#requirements)
   - [Play a release package](#play-a-release-package)
   - [Build from source](#build-from-source)
   - [Tests and CI](#tests-and-ci)
   - [The ostrog CLI](#the-ostrog-cli)
   - [Client command-line flags](#client-command-line-flags)
   - [How the client decides what world to start](#how-the-client-decides-what-world-to-start)
   - [Screenshots, footage and saves without a window](#screenshots-footage-and-saves-without-a-window)
   - [Packaging, checkpoints, restore](#packaging-checkpoints-restore)
   - [Keyboard and mouse](#keyboard-and-mouse)
   - [The screen](#the-screen)
3. [Glossary and every string the game shows](#3-glossary-and-every-string-the-game-shows)
4. [Asset definitions](#4-asset-definitions)
5. [Simulation details for testers](#5-simulation-details-for-testers)
6. [Roadmap](#6-roadmap)
7. [Deeper documents](#7-deeper-documents)

## 1. What you see

A fresh start opens six pages. Choose an opening, arrival region, peoples,
travellers and beliefs, then check **Review**. In [The Missing Seven](THE-MISSING-SEVEN.md),
three people arrive together. Each may discover different evidence about the other seven.
Press **M** to compare accounts. A report has a source and a date.

The game opens in Quiet view. **P** shows people, **B** reveals Details and **I**
hides the interface. **Q** opens the settlement map for the active region. With
[Enhanced decisions](AUTONOMY.md) enabled, watch how an interrupted project competes
with food and shelter. The timing, materials and outcome can vary between settlements.

## 2. Build, run, test

### Requirements

| What | Version | Notes |
|---|---|---|
| Rust | 1.95.0 | pinned in `rust-toolchain.toml` |
| Godot | 4.6.3 | `tools/godot` finds `.tools/godot4`, `.tools/godot4.exe`, a sibling checkout's copy, then `godot4` or `godot` on PATH |
| Godot export templates | 4.6.3 | for the package commands |
| cargo-xwin | any | only to build the Windows DLL on Linux |
| Python 3.11+ | with Pillow and numpy | art and audio generators; `tools/docs/readme_images.py` |
| ffmpeg with libvorbis | | `tools/audio/sfx.py` writes OGG through it |
| Xvfb | | Linux screenshots: `tools/shots/shot.sh` draws on display `:96` |

### Play a release package

These instructions assume you already have a compatible package. The public
repository supplies source. See [release history](RELEASE-HISTORY.md) for the
distinction between test builds and published versions.

**Windows x64.** Use Extract All in a writable folder. Keep the executable, pack
and native libraries together. For an app-only build, start `ostrog.exe` from
the extracted folder. For a portable package with an `app` directory and
`ostrog-launcher.exe`, start the launcher beside that directory. Only a configured
launcher can check for signed updates. The app can run directly from the app folder.
See [local files and saves](privacy/FILES-ON-YOUR-COMPUTER.md) before moving a build.

Linux (x86_64), developer package (not published to friends):

    tar xf ostrog-linux-x86_64.tar.gz
    cd ostrog-linux-x86_64
    ./ostrog.x86_64

Client flags go after a `--` separator, for example
`./ostrog.x86_64 -- --seed=7` or `app\ostrog.exe -- --opening=relentless`. Through the
launcher they need a second one, because the launcher passes on what follows its own `--`:
`ostrog-launcher.exe -- -- --opening=relentless`. See
[Client command-line flags](#client-command-line-flags).

### Build from source

Start in a clean checkout on `main`. Install the [pinned Rust toolchain](../rust-toolchain.toml).
The [CLI smoke test](../crates/hf-cli/README.md) needs no renderer.

```sh
cargo build --locked --release -p hf-cli
cargo run --locked --release -p hf-cli -- --help
```

For the client, use Python 3.11 or newer, FFmpeg with libvorbis and the standard Godot
4.6.3 editor. Start with the PNG generator on a media-free checkout. It verifies the
expected hashes and refuses to overwrite existing media. Generate sound afterwards.
On later runs reuse those files. If the initial generation fails, check the dependency
versions and retry in a clean checkout. Keep any local art you are working on.

Verify the PNGs with `--check` before adding audio. Windows source builds accept
a different PNG encoding only when the dimensions and decoded RGBA pixels match
the pinned reference. Use `--rehearsal` to run this check on Linux. The default
Linux check and `--exact` on either platform require identical file bytes.
A rehearsal checks the protected inputs again when it generates the animal and people
sheets. It leaves the production provenance tables untouched. Release provenance still
requires the original hashes.

**Windows x64, PowerShell.** Install the MSVC C++ build tools with a Windows SDK.
Use the path to your Godot console executable if it differs from the example.

```powershell
py -3 -m venv .tools/docenv
.tools\docenv\Scripts\python.exe -m pip install -r tools\requirements-ci-art.txt
.tools\docenv\Scripts\python.exe tools\ci_source_assets.py
.tools\docenv\Scripts\python.exe tools\ci_source_assets.py --check
.tools\docenv\Scripts\python.exe tools\audio\sfx.py
.tools\docenv\Scripts\python.exe tools\audio\music.py
cargo build --locked --release -p hf-godot
New-Item -ItemType Directory -Force godot\bin\windows
Copy-Item target\release\hf_godot.dll godot\bin\windows\
$engine = ".tools\godot4.exe"
& $engine --path godot --headless --editor --import
& $engine --path godot -- --seed=7 --fixed-seed
```

**Linux x86-64.** The wrapper finds `.tools/godot4` or an installed Godot on PATH.

```sh
python3 -m venv .tools/docenv
.tools/docenv/bin/python -m pip install -r tools/requirements-ci-art.txt
.tools/docenv/bin/python tools/ci_source_assets.py
.tools/docenv/bin/python tools/ci_source_assets.py --check
.tools/docenv/bin/python tools/audio/sfx.py
.tools/docenv/bin/python tools/audio/music.py
cargo build --locked --release -p hf-godot
mkdir -p godot/bin/linux
cp target/release/libhf_godot.so godot/bin/linux/
tools/godot --path godot --headless --editor --import
tools/godot --path godot -- --seed=7 --fixed-seed
```

The wizard should open on seed 7. For ordinary play, omit the seed flags so a valid
autosave can resume. If the extension fails to load, close Godot, check the platform
directory, rebuild and copy the bridge from the same checkout, then import again.
See [asset status](ASSETS.md) for the limits of generated rehearsal art.

### Tests and CI

Run `tools/ci.sh` in a prepared development checkout. See the
[tool guide](../tools/README.md) for local checks. To run one test suite, use
`cargo test --locked -p hf-sim --test autonomy_projects`.

[GitHub Actions](../.github/workflows/ci.yml) checks pull requests against
`main`. Documentation-only changes may skip the full Rust suites.
The [hygiene workflow](../.github/workflows/hygiene.yml) checks attribution and
public text separately. Use `gh pr checks NUMBER` to inspect an actual PR.
See [protections](PROTECTIONS.md) for the distinction between hosted and local checks.

Integration tests live in `crates/hf-sim/tests/`, one file per area:

| File | Gates |
|---|---|
| autonomy.rs | need_satisfaction_seeded, knowledge_only_targets |
| aversion.rs | bad places avoided locally, trauma fades, someone who hurt you is avoided (8 tests) |
| beliefs.rs | belief_has_sources, weight_stays_within_the_cap, beliefs_spread_by_talk, outcomes_confirm_and_shake, children_start_with_their_parents_lightly, ideology_is_beliefs_not_rules |
| craft.rs | recipe_chain_ore_to_tool, quality_affects_use, worn_out_replaced |
| culture.rs | custom_origin_traceable, custom_changes_behavior |
| depth.rs | dig_reveals_cave_event, underground_cellar_in_use |
| engine.rs | the Engine is deterministic, differs by mode, fires no events, travels with the save (8 tests) |
| expedition.rs | caravan_returns_with_outcome, caravan_lost_leaves_history, expedition_memories_consolidate |
| foundations.rs | digest_deterministic, save_roundtrip_identical, save_manifest_mismatch_rejected, save_newer_format_refused, worldgen_has_the_expected_features, interrupted_write_recovers, migration_chain_loads_fixture |
| generations.rs | genome_vs_learned_separation, three_generations_lineage |
| hazards.rs | flood_fills_basin, fire_spreads_and_is_put_out, cold_without_clothes_hurts, fire_spreads_unchecked |
| health.rs | wound_heals_with_rest, infection_can_kill, illness_spreads_then_fades |
| history.rs | chronicle_only_real_events, history_view_reads_the_record |
| look.rs | sprite_layers_cover_all_states, each_role_wears_its_named_outfit |
| memory.rs | memory_changes_choice, memory_cap_bounded, relationship_from_memories |
| missing.rs | the seven have seeded fates, word sends someone looking, searching resolves it (9 tests) |
| movement.rs | walks_a_straight_path_at_walk_speed, blocked_tile_stops_the_path_and_flags_it |
| navigation.rs | vertical_path_via_stairs, unreachable_detected_o1, region_rebuild_after_wall, path_throughput_on_generated_world, stairs_link_both_ways |
| opening.rs | ten generated and three begin, rerolling one slot changes only that slot, the card is the survivor you get (8 tests) |
| past.rs | past_is_recorded_history, ages_match_the_lives_they_lived, siblings_diverge, past_shapes_but_does_not_decide, rerolling_keeps_the_family, epoch_zero_unchanged, the_calendar_counts_from_the_arrival |
| search_loop.rs | someone_goes_and_finds_out, no_word_means_nobody_goes |
| society.rs | newcomer_by_norm, split_has_cause_event, two_communities_trade |
| strain.rs | tantrum_from_stacked_thoughts, grief_changes_a_week, break_is_remembered_by_witnesses |
| techniques.rs | fire_fought_without_orders, technique_spreads_by_watching, trying_it_can_teach_it, survivors_bring_what_their_pasts_taught |
| trauma_behaviour.rs | they_go_where_they_were_not_hurt, without_the_trauma_the_nearest_patch_wins, someone_who_hurt_them_is_not_sought_out |
| weather_events.rs | wet_weather_turning_is_an_event |
| wildlife.rs | wildlife_persists_and_moves, hunting_feeds_the_community |
| work.rs | prereq_chain_cook_from_harvest, contention_no_deadlock, lease_expiry_sweep, interrupted_plan_releases_and_keeps_items, target_vanishes_recovers, ledger_zero_drift_default_world |

### The ostrog CLI

`cargo run --release -p hf-cli -- <command>` or `target/release/ostrog <command>`.
Every command takes `--help`. By default, `run` and `soak` build the old test valley
with `World::generate` (and, with `--agents N`, a founding party of N): no portal, no past and
no neighbours. With `--opening` they use Classic arrival. For the new-game defaults use [`soak --wizard-opening`](MEASURE-OPENING.md). `legends`,
`realm` and `past` make the wider world.

| Command | Options (defaults) | What it does |
|---|---|---|
| `run` | `--policy baseline`, `--policy previous`, `--policy v3` or `--policy enhanced` (see [decision policies](AUTONOMY.md)), `--seed 1`, `--ticks 28800` (one game-day) or `--days N`, `--opening`, `--small`, `--save PATH`, `--agents 0`, `--engine steady\|relentless\|whimsical`, `--debug-log PATH` (or env `OSTROG_DEBUG_LOG`: JSON Lines, a header then every decision with its scored options, failed and abandoned plans, and a counter line per game day; 32 MiB cap, then `PATH.1`) | generate a world, run it, print plan failures, open designations, structures, ledger drift, every agent's needs and activity (`STUCK` lines for anyone in one activity over 6,000 ticks), event tallies, digest and ms per tick. With `--agents 0` the world is empty. |
| `soak` | `--seed 1`, `--days 600`, `--agents 12`, `--csv PATH`, `--ring DIR`, `--save-days 5`, `--opening`, `--wizard-opening` (Missing Seven, Life paths, 5,000 earlier years), `--policy baseline` or `--policy enhanced` (wizard only), `--peoples N` (with `--opening`), `--provision` (without `--opening`: a day's meals each midnight, as `profile --provision`; #369), `--engine steady\|relentless\|whimsical` (which deity paces the soaked world; default steady; #1505), `--alive` (runs the camera director read-only, samples it every 600 ticks and prints `ALIVE key value` lines; OST-868) | long run with per-day metrics (tick p50/p99, stalled people, plan failures, leases expired, ledger drift, memories, chronicle rows, RSS) and a final threshold report; `--peoples` also prints a tally of the peoples' events |
| `weather` | `--seed 1`, `--days 30` | sky and season changes per day, to find a rainy or snowy hour for a shot |
| `profile` | `--seed 1`, `--days 60`, `--agents 12`, `--spike-ms 5`, `--provision`, `--mixed` | per-system tick timings and which systems own the spikes; `--provision` stocks meals for the whole party so the load stays at its size, `--mixed` makes the party of every kind at once |
| `director` | `--seed 7`, `--start 288000`, `--every 1200`, `--frames 30`, `--agents 12` | the camera director's suggestion at each frame, with who is in frame |
| `digest` | `--seed 1`, `--small` | digest of a freshly generated world at tick 0 |
| `resume` | `PATH`, `--ticks 0` | load a save, run more ticks, print the digest |
| `verify` | `PATH` | check a save's manifest, its hashes, and that its chronicle records nothing after its tick; prints `ok format N game V seed S tick T` |
| `stage` | `--seed 1` | digest of the staged demo scene (art review only) |
| `bench-save` | `--seed 1`, `--ticks 160000` | time the parts of a save |
| `fixture` | `PATH` | write a small save fixture for the migration test |
| `debug-plan` | `--seed 1`, `--ticks 57600` | try to plan every open designation for every person |
| `tile` | `X Y`, `--seed 1` | dump one column of tiles |
| `describe` | `--seed 1`, `--small`, `--wetness W`, `--warmth W`, `--stoniness S` (each -1 to 1) | summarise a generated world: character, biome mix, ground and plant families with why each is there or not, terrain, water, founding site |
| `legends` | `--seed 1`, `--page world:0` | print a page of the Legends browser for a new opening world: `world:0`, `people:N`, `site:N`, `figure:N` or `polity:N` |
| `realm` | `--seed 1`, `--size 192`, `--ppm PATH`, `--years 0` | the world's region map: biome mix, rivers, lakes; `--years` runs the peoples and their settlements that long; `--ppm` writes the map as a picture |
| `past` | `--seed 1`, `--engine steady\|relentless\|whimsical`, `--years 150` | make an opening world from new-game choices and print its past: the old hamlets, each time the deity leaned on one, the patterns the valley's people noticed |

Determinism check: `ostrog run --seed 7 --ticks 200000 --agents 12` twice; the last line,
`digest <hex>`, must match. Without `--agents` the world has no people, so the digest only
covers terrain, plants and animals.

### Client command-line flags

Parsed by `_parse_args()` in `godot/scripts/main.gd`. They go after `--` on the Godot command
line (`tools/godot --path godot -- --seed=7`). Anything not in this table prints
`UNKNOWN_FLAG <flag> (ignored)`.

| Flag | Effect |
|---|---|
| `--seed=N` | world seed (default 1). Any `--seed` skips the autosaves and starts a new valley: on a hands-on launch the arrival screen, on a fresh random valley unless `--fixed-seed` is given too (#559); in a shot, footage, `--headless`, `--save-at-end` or `--wizard-shot` run, a valley for that seed. |
| `--fixed-seed` | the arrival screen opens on `--seed` (default 1) instead of a fresh random valley |
| `--fresh` | ignore the autosaves and start the arrival without the wizard, paced steadily (seed 1 unless `--seed`) |
| `--sim-inline` | step the sim on the main thread as before #603, not on its own thread (for debugging; `HF_SIM_THREAD=0` does the same) |
| `--opening=DEITY` | start from the arrival without the wizard: the first three of the ten cards, paced by `steady`, `relentless` or `whimsical` (Aun, Hask, Mirre). Starts fresh; combine with `--seed=N`. |
| `--load=PATH` | load this `.hfsave` directory |
| `--ticks=N` or `--steps=N` | run N ticks before the first frame (the same flag; `--ticks` is the CLI's word) |
| `--ignite=X,Y` | after the world exists and the `--ticks` have run, set the surface at tile X,Y alight (prints `IGNITE (X, Y) -> true/false`; false means nothing there burns) |
| `--after-ignite=N` | ticks to run after `--ignite` (default 160) |
| `--speed=N` | starting speed index: 0 paused, 1 = 1x (default), 2 = 3x, 3 = 10x |
| `--z=N` | view level (default: the settlement's level) |
| `--zoom=F` | camera zoom (default 1.0; the wheel steps through 0.5, 1, 2, 3, 4) |
| `--at=X,Y` | centre the camera on tile X,Y |
| `--at=band` | centre the camera on the first band of strangers' camp, on its level (prints `BANDS [...]`) |
| `--hungry-neighbour` | before the run, empty the stores of one place beyond the valley (prints `HUNGRY ...`); whether and when its people come is still the simulation's |
| `--legends=PAGE` | open the Legends browser at PAGE (`world:0`, `people:N`, `site:N`, `figure:N`, `polity:N`) |
| `--music-fast` | music director: change pieces quickly (for checking music transitions) |
| `--verbose-audio` | print the music director's lines (cues, phrases) to the console and godot.log; they are off by default because they were most of godot.log (#565) |
| `--debug-log[=PATH]` | write the debug log, JSON Lines, to PATH (default `ostrog-debug.log` in the user data folder). Line 1 is the header: seed, git commit, game version, world, region, history years, settings and command line. Then one line per decision (`decide`: agent, chosen goal, every option with its score and whether it was available), per failed plan (`plan_failed`, with the reason), per abandoned plan (`abandoned`), and one `day` line per game day with counters (plans made / failed / abandoned, needs crossing into starving, parched, exhausted). Capped at 32 MiB, then moved to `PATH.1`. Env `OSTROG_DEBUG_LOG=PATH` and the "Debug decision log" checkbox in settings (O) do the same. Prints `DEBUG_LOG on: PATH`. Changes nothing in the simulation. For a watch session: `OSTROG_DEBUG_LOG=1 tools/watch-copy.sh`, or `tools/watch-copy.sh -- --debug-log` (#565) |
| `--debug-hud` | show the developer readings on the HUD line beside "<deity> watches": the engine's strain (`strain N%`) and the simulation step time (`step X ms`). Off by default, so the HUD names only the watching deity (#1740). Changes nothing in the simulation |
| `--inspect=ID` | open the inspect panel on agent ID and centre on them |
| `--why` | with `--inspect`, open the inspect panel's Why? lens (#567) |
| `--inspect-block=X,Y[,Z]` | open block inspection at the given tile; omit Z to inspect the surface |
| `--favourite=ID[,ID...]` | mark the listed people as favourites before the run |
| `--favourites` | open the favourites panel at start |
| `--people` | open the People panel at start (everyone of the valley, here or away) |
| `--waiting` | open the Waiting work panel at start (work nobody has taken, and why) |
| `--hide-bar` | start with the mouse command bar hidden |
| `--feed-rate=MODE` | start with the feed rate set to `calm` (`0`), `normal` (`1`), or `full` (`2`) (#413) |
| `--first-run-hints` | show the step-by-step first-run hints on the HUD even in a shot or when previously seen (#413) |
| `--history` | open the History panel at start |
| `--known` | start in the "what the community has seen" view (V) |
| `--rel-lines` | start with the relationship-lines overlay on (R; #192, WP-08 8.4) |
| `--no-director` | camera director off |
| `--shot=PATH` | after the ticks, save one PNG of the window to PATH and quit (`SHOT_SAVED PATH`). Use an absolute path: a relative one resolves against `godot/`. |
| `--footage=DIR` | save `DIR/f00.png`, `f01.png`, ... with the director driving the camera, then quit (`FOOTAGE_FRAME n reason`, `FOOTAGE_DONE`). DIR must exist. |
| `--every=N` | ticks between footage frames |
| `--frames=N` | number of footage frames |
| `--save-at-end=PATH` | write a save at PATH once the run is set up and quit (`SAVE PATH -> true (ok, capture N ms)`); with `--shot` it saves before the picture |
| `--automation-json=PATH` | write a versioned JSON result for a deterministic inspect/shot smoke run, including world seed, tick, selected inspect data and output paths; quit after writing when no shot or footage is requested |
| `--audio-log=PATH` | let shot and footage runs play sound (they are silent otherwise) and write each sound played, as `seconds name x y`, to PATH |
| `--wizard-shot=PATH` | pass a filename ending in `.png` such as `setup.png`. Writes `setup_1.png` through `setup_6.png` and `setup_started.png`. Without the suffix each frame overwrites the previous one |
| `--wizard-choices=K=V,...` | with `--wizard-shot`, choose first: `deity=Hask`, `years=300`, `held=strangers:-1`, `exclude=Tharn`, `rarity=Skarri:rare` |
| `--stage=demo`, `peoples`, `walls`, `homes` | a staged scene for art review (decision D13): the representative scene, every kind of people, the wall materials, the homes |
| `--ring` | in a shot or footage run, load the newest autosave instead of starting fresh |

`--shot`, `--footage` and `--wizard-shot` need a renderer. Under Godot's `--headless` nothing
is ever drawn, so `--shot` prints `SHOT_FAILED ... --headless draws nothing` and exits with
code 2. Run them windowed (on Windows any window size works, e.g. `--resolution 640x360`; on
Linux use `tools/shots/shot.sh`, which draws on Xvfb). Runs that only save are fine headless:

    tools/godot --path godot --headless -- --opening=steady --ticks=28800 --save-at-end=/tmp/day1.hfsave
    target/release/ostrog verify /tmp/day1.hfsave

### How the client decides what world to start

`_ready()` in main.gd, in this order:

1. `--stage=...`: the staged scene.
2. `--opening=DEITY`: the arrival with the first three cards, no wizard.
3. `--load=PATH`: that save (falls back to the arrival if it fails).
4. The newest valid autosave, unless any of `--fresh`, `--seed`, `--wizard-shot`, `--opening`
   is given or this is a shot or footage run without `--ring`.
5. Otherwise, on a hands-on launch (a window, and no shot, footage, `--save-at-end`, fresh,
   stage or load): the wizard, on a fresh random valley each New game, or on `--seed=N`
   (default 1) with `--fixed-seed` or `--wizard-shot` (#559). Going back through its pages
   keeps the valley and the place chosen on the world map. Otherwise the arrival, paced
   steadily, with no wizard (#104).

So `tools/godot --path godot -- --seed=N --fixed-seed` opens the wizard for seed N, and `--fresh` or
`--opening=steady --seed=N` starts the arrival on any seed without it.

### Screenshots, footage and saves without a window

For all six setup pages and the arrival, use the [illustrated walkthrough](SCREENSHOTS.md). A renderer is required for images.

    tools/shots/shot.sh OUT.png [client flags...]
    tools/shots/shot.sh /tmp/fire.png --seed=1 --ticks=28800 --ignite=48,26 --after-ignite=600

`shot.sh` re-imports assets when any PNG or OGG is newer than its stamp or the import cache is
incomplete, runs the client on display `HF_DISPLAY` (default `:96`, an Xvfb server you start
yourself, e.g. `Xvfb :96 -screen 0 1600x900x24 &`) with `--rendering-driver opengl3`, waits up
to `HF_SHOT_TIMEOUT` seconds (default 120), and writes the client's log next to the PNG
(`OUT.log`). It exits 1 with the first errors if the log has no `SHOT_SAVED`.

The import pass (`tools/godot --path godot --headless --editor --quit`) crashes now and then
inside Godot 4.6.3 itself (issue 42): the threaded reimport logs "The caller thread can't call
the function `propagate_notification()`" for `/root` and dies with SIGSEGV, about once in 20
fresh imports, leaving the cache half-written. So `shot.sh` checks every asset against Godot's
own import records (`.godot/imported/*.md5`) rather than trusting the exit code, runs the pass
a second time if anything is missing, and stops with `shot FAILED: the asset import is still
incomplete after a retry` rather than shoot from a broken cache. The pass's output is kept in
`godot/.godot/hf_import.log` (`hf_import.retry.log` for the second pass). The client also no
longer draws flat fallback colours over a half-written cache: when an imported texture cannot
be loaded it reads the PNG directly (`assets.gd`).

Footage has no wrapper script; call the client directly with `--footage=DIR --every=N
--frames=N`.

### Packaging, checkpoints, restore

| Script | What it does |
|---|---|
| `tools/package.sh [VERSION]` | Builds the app and portable packages using prepared binaries, templates and external configuration. The Linux launcher skips Windows updates. A development build with a Git hash for its version starts locally without checking the release feed. |
| `tools/package_linux.sh [VERSION]` | internal Linux x86_64 rehearsal using the native release bridge and launcher plus the 4.6.3 Linux template. Checks the separate `ostrog.pck` header and writes the two existing Linux tar layouts and their `SHA256SUMS` to `releases/linux/<version>/`. Set `OSTROG_LINUX_RELEASE_ROOT` to use a separate output root. The portable config has no update URL and disables update checks. See [the rehearsal workflow](../CONTRIBUTING.md#linux-package-rehearsal). |
| [Windows packaging](../tools/package_windows.sh) | Check the script prerequisites and use the [release acceptance criteria](DEFINITION_OF_DONE.md) before distribution. |

Use [the save guide](../crates/hf-sim/src/save/README.md) for checkpoints and recovery.

### Keyboard and mouse

From `_unhandled_input()` and `_camera()` in main.gd. `?` shows the key list (it opens by
itself once, on the first hands-on launch).

| Input | Does |
|---|---|
| Space | pause; pressed again it resumes at 1x (not at the previous speed) |
| 1, 2, 3 | 1x, 3x, 10x |
| `,` or PageDown / `.` or PageUp | view one level down / up |
| W A S D or arrow keys (held) | pan |
| right or middle mouse drag | pan |
| mouse wheel | zoom in / out through 0.5, 1, 2, 3, 4, toward the pointer |
| left click on a person | inspect them (click empty ground to clear) |
| left click on a feed line | look where it happened, on its level |
| ? | the key list; ? or Esc closes it |
| F | follow the inspected person; panning (keys or a drag), a bookmark jump, Esc or clicking empty ground stops it, a plain mouse move does not |
| C | camera director on / off |
| H | History panel; H again closes it (also closes the away summary) |
| L | Legends browser (the wider world); Backspace goes back a page, L or Esc closes it |
| V | toggle "what the community has seen" / "everything" |
| P | People panel: everyone of the valley, here or away, what they are doing and why; Inspect or Follow from the list; P or Esc closes it |
| K | Waiting work shows the 20 oldest unclaimed orders waiting at least an hour. Reasons update while you watch. Go to rechecks the order before moving the camera. K or Esc closes the list. |
| B / I | toggle Quiet and Details / hide or restore the interface |
| Q | open or close the region’s colony map |
| M | compare accounts in The Missing Seven |
| F10 / F11 | toggle perception lines / change sensory channel |
| F5 | manual save to `saves/manual.hfsave` |
| F9 | load the manual save |
| Ctrl+F1..F4, Ctrl+F6..F8 | set a bookmark (camera position, level, zoom) |
| F1..F4, F6..F8 | go to that bookmark (F5 is save, so there is no bookmark 5) |
| O | settings |
| Esc | close the History or away summary, else settings, else clear the selection and follow |

### The screen

Start in [Quiet view](FIRST-WATCH.md). Details adds the feed, mission, supplies
and full toolbar. Select a person and use **Why?** to compare recent alternatives.
Decision tracing begins when you select a person. The [perception guide](FIELDWORK.md)
explains why a line of sight alone cannot establish why a person acted.

Use **P → Sheet** to inspect health, skills, memories and relationships. The
sheet is a snapshot. Refresh it to see changes as time passes.

History (H): select a colony year to open its folded record in 30-line pages. Lives, Troubles,
Customs, Building and World filter that year without changing the separate recent record. Each
filter starts at the first page, and Earlier and Later stay in that group. All restores the
unfiltered year. The panel also shows the latest 30 notable lines and "Why they do what they
do" (each custom with its holders, strength and the recorded line it grew from).

While you were away: counts by chronicle kind since focus was lost and up to twelve major
lines, `Day {day} {HH:MM}`.

Settings (O): Master, Ambient, Effects and Music volume, autosave interval in game-days (0 to
5, 0 is off, default 1), camera director, and the save folder path. Stored in
`user://settings.cfg` with the bookmarks.

Select exactly three people on **Travellers**. Check the explanation on **Review**
if the chosen settings cannot produce a playable region.

The dead lie where they fell: falling, then lying, for three game-hours when their people lay
them to rest and a day when nobody does.

## 3. Glossary and every string the game shows

### Terms

The owner chose the player-facing words (docs/design-glossary.md); internal type names stay
as they are.

| Term | Meaning | In code |
|---|---|---|
| survivor | one of the ten who came through the portal. The word is used in docs and code, not on screen: the screen shows names. | `Agent` of `Species::Human`; `opening::SurvivorSlot` |
| the ten, the party | all who came through (`PARTY = 10`) | `opening::PARTY` |
| starting survivors, the three | the three who begin together at the landing site (`STARTING = 3`) | `SurvivorState::Starting` |
| the missing | the other seven, scattered on the map, alive or dead, unknown until someone goes and looks. About 55% are alive, decided by seed and hidden. "The lost" is not used for them; "lost" in the game means a caravan lost on the road. | `SurvivorState::Missing { truth }` |
| rumour, word | a stranger's word that someone matching one of the ten was seen somewhere; a reason to go and look, not knowledge. Goes cold after 20 days. | `opening::Rumour`, `hear_of` |
| search | someone setting out to look ("set out to look for {name}, word came they were seen that way"), settled when they reach the place: found alive and coming back, found dead, or no sign | `opening::Search`, `resolve_search` |
| the portal, the arrival | the event that starts the game; also the setup screen ("Ostrog — the arrival") | `scenario::opening_world_with`, `godot/scripts/setup.gd` |
| epoch | the tick the portal opens: a whole number of years after the world's tick 0, late enough for the oldest survivor's life to fit before it (decision D18) | `WorldMeta.epoch`, `past::epoch` |
| before the portal, past, lived life | each survivor's life year by year in an old-world village, recorded as chronicle rows dated before the epoch | `past.rs`, `Formative`, `EventKind::Lived` |
| home, the old village | the village a survivor came from (inspect: "before the portal, in {home}") | `Agent.home` |
| the Engine | the pacing model chosen at the arrival: Steady, Relentless or Whimsical. It changes how often strangers come and how choosy the welcome is; it fires no events. Never named in the world's voice. | `engine.rs` |
| strain | the Engine's reading of how hard things are, 0 to 100% (needs unmet, work backlog) | `engine::tension` |
| community | a named group with a home, members, roles and a welcome norm. Names are generated per seed from two syllable lists (seed 1's first community is Oakfolk), not fixed. | `society.rs`, `names::community_name` |
| valley, world name | the map's generated name (seed 1: Ashcross) | `names::world_name` |
| newcomer, stranger | someone who turns up at the valley edge and is taken in or turned away by the welcome norm | `systems/society.rs` |
| welcome norm | WhenFed (default: while there is a day of food per head), Open, Closed | `WelcomeNorm` |
| role | daily work by skill: forager, builder, farmer, cook, miner, hauler, healer | `Role` |
| traits | ten temperaments: Industrious, Easygoing, Sociable, Solitary, Curious, Cautious, Hearty, Gourmet, LightSleeper, Tidy | `mind/traits.rs` |
| skills | nine, 0 to 20 (work speed x0.6 at 0 to x1.8 at 20): Foraging, Farming, Cooking, Construction, Mining, Crafting, Social, Hauling, Animals | `mind/skills.rs` |
| needs | hunger, rest, warmth, social, comfort (inspect bars) | `mind/needs.rs` |
| memory | consolidated in sleep; biases food, place and partner choices; fond, sour or plain | `mind/memory.rs` |
| belief | a stance on a topic (drink, violence, fire, hunger, strangers, death, trust) with a confidence and sources: what happened, who told them, what their people held. Weights a choice between x0.6 and x1.4, never decides it. | `mind/beliefs.rs` |
| technique | a way of doing something a person knows or does not: beating out flames, carrying water to a fire, a poultice, foraging far afield. Learned from the past, by watching it work, or by trying it. Replaces crisis orders: nobody is sent to a fire. | `mind/techniques.rs`, `systems/learn.rs` |
| thought | a weighted, dated feeling (ate well, grieving, saw fire) feeding mood and stress | `mind/thoughts.rs` |
| break | what too much stress does: a tantrum, withdrawal, wandering off, a fight; witnesses remember it | `systems/strain.rs` |
| custom | something a community holds and acts on, grown from a recorded event, with a narrative: rest days, food taboos, storing food, a changed welcome | `culture.rs` |
| real history, taught history | the chronicle of what happened, and the versions of it people pass on; customs join the two | `chronicle/`, D9 |
| chronicle | the SQLite record of every event; history and the away summary read only from it | `chronicle/mod.rs` |
| era | a year's counts in the History panel | `view/history.rs` |
| caravan, party, journey | up to three who leave the map to trade or scout and come back, or are lost | `expedition.rs`, `overworld.away` |
| site | a place beyond the map edge (Greywater, Tollmoor, Hollin's Rest, Brackenford, Saltmere, Oldstone, Fennwick, Thornhallow, Redcroft, Mirewell) | `expedition.rs` |
| designation, work order | a job posted by the community planner (wall, field, shaft, craft...) and taken up as a plan | `work/designation.rs`, `work/planner.rs` |
| lease | a person's claim on items or a site while they work, all or nothing, expiring | `work/reservation.rs` |
| ledger | the conservation audit of every item; drift is a bug | `economy.rs` |
| quality tier | 0 crude, 1 poor, 2 plain, 3 good, 4 fine, 5 masterly | `ItemKind::tier_name` |
| the director | the camera director (not the Engine): it moves the camera to where things are happening | `view/director.rs` |
| the feed | the scrolling event lines bottom left | `view/narrate.rs` |
| known view | V: draws only cells the first community has stood in | `SimHost.explored` |

Words the game does not use on screen: pawn, colonist, settler, dwarf, duplicant, storyteller
(for the Engine), "the lost ones" (for the missing). This must come back empty:
`grep -rniE 'pawn|colonist|settler|\bdwarf' godot/scripts/ godot/scenes/`.

### Every string the simulation can show

Generated from `crates/hf-sim/src` by `tools/docs/readme_tables.py`. `{field}` placeholders
name the event field or argument that fills them.

<!-- BEGIN GENERATED: strings-sim -->
<!-- Written by tools/docs/readme_tables.py; edit the code, then rerun it. -->

#### Feed, history and away-summary lines (`view/narrate.rs` `line`)

One row per `EventKind`. `{name}` is filled from the event: a person's or community's name, or the recorded field of that name. The chronicle kind is what the away summary counts and what `ostrog run` tallies. Severity is the level written at its push sites (a level chosen at run time shows as computed): Trace never reaches the feed, Minor is grey and throttled, Notable is yellow, Major is red and also goes to History and the director. Lines dated before the arrival (`Lived`) appear only in the inspect panel and History, never in the feed.

| EventKind | chronicle kind | severity | template(s) |
|---|---|---|---|
| WorldCreated | world_created | Major | {name} was founded (seed {seed}). |
| BeatOut | beat_out | (computed at the push site) | {agent} beat out the flames. |
| SiteHungry | site_hungry | Trace | The stores ran out at {site}. |
| BandSetOut | band_set_out | Trace | {size} hungry people set out from {site}. |
| StrangersSighted | strangers_sighted | Major | {agent} saw {kind} camped at the edge of the region, {size} of them. / strangers |
| Raided | raided | Major | Strangers took {count} {what} from the stores in the night. |
| Raided | raided | Major | The strangers took {count} {what} from the stores, as they had been told they could. |
| Welcomed | welcomed | Major | {agent} went out to the strangers and told them they could eat. |
| BandLeft | band_left | Notable | The strangers went home to {site} {cargo}, {lost} fewer than came, though none fell in a fight. / The strangers went home to {site} {cargo}, and no harm done. / The strangers went back toward {site}, {lost} fewer than came, {cargo}. / The strangers went back toward {site} {cargo}. |
| Attacked | attacked | Major | {animal} went for {agent}, and was driven off. / {animal} went for {agent}. |
| DeityAnswered | deity_answered | Trace | {deity} answered {trigger} by leaning on {lever} over {place} for {days}. |
| ArcTurn | arc_turn | Notable | {head} now, on top of {during} / , because  |
| ArcEased | arc_eased | Notable | {days} days / After {d} of {what}, things eased. /  {n} did not live to see it. / a day /  One did not live to see it. |
| Studied | studied | (computed at the push site) | {agent} studied the {what} from {site} and worked out {learned}. / {agent} puzzled over the {what} from {site} and could make nothing of it. |
| CraftTried | craft_tried | (computed at the push site) | {agent} worked out {craft} by trying. / {agent} tried {craft} without knowing how and spoiled {spoiled}. |
| CraftLost | craft_lost | Major | With {last} {how}, nobody in {community} knows {craft} any more. |
| Walled | walled | Major | {community} have raised a wall round their houses, with a gate to the {side}. |
| CraftRegained | craft_regained | Notable | {community} knows {craft} again: {by} brought it. |
| Taught | taught | Notable | {teacher} taught {pupil} {craft} at the bench. |
| LearnedByWatching | learned_by_watching | Notable | {agent} picked up {technique}, watching {from}. |
| CrowsGathered | crows_gathered | Minor | Crows came down where something died. |
| HartSighted | hart_sighted | (computed at the push site) | {agent} saw the White Hart at the edge of the trees. |
| BearDenned | bear_denned | Minor | {bear} has gone to its den for the winter. |
| BearWoke | bear_woke | Notable | {bear} has come out of its den. |
| DucksLeft | ducks_left | Notable | The ducks flew south. |
| DucksReturned | ducks_returned | Notable | The ducks came back to the water. |
| CameOver | came_over | Trace | {agent} came over the hills into the region, where there was food for it again. |
| BeastSlain | beast_slain | Major | {agent} brought down {b}. / {agent} brought down {b}, who had hurt someone. / {agent} brought down {b} at last; it had hurt {n} people. |
| TaleBrought | tale_brought | Notable | {agent} came from {from}, where their family remembers that {version}. / {agent} came from {from} with a tale: {version}. |
| TaleTold | tale_told | (computed at the push site) | In {teller}'s telling to {listener}, {version}. / {teller} told {listener} that {version}. |
| RuinWondered | ruin_wondered | Notable | {agent} stood in the ruins of {site} and wondered; perhaps {guess}. |
| BandRemembered | band_remembered | Notable | The strangers from {from} stopped at the graves of {site}; their people came from there. |
| OldFounded  if people.is_empty |  | (computed at the push site) | {by} founded {site}. |
| OldFounded | old_founded | Notable | {by}, of the {people}, founded {site}. |
| OldTrouble | old_trouble | Notable | what.clone() |
| OldAnswered | old_answered | Trace | {deity} answered {trigger} at {site} by leaning on {lever}. |
| SetupChosen | setup_chosen | Notable | in common that {held} / {n} years of the region's past behind it /  In this world: {peoples}. / The portal opened on {valley}, watched by {deity}, with {past}. The three held {held}.{world} / nothing in common beyond what each had lived / no past to find |
| OldDied | old_died | Notable | {who} of {site} died old. / {who} of {site} was killed in the raid. / {who} of {site} died in the fire. / {who} of {site} died of {c}. / old age / the raid / the fire |
| OldEnded | old_ended | Notable | {site} stood empty: {why}. |
| RoofFell | roof_fell | Major | {what} came down {because}. /  It caught {names}. / The roof / Part of a roof /  Nobody was under it. |
| UpperFloorFell | upper_floor_fell | Major | {what} came down {because}. /  It caught {names}. / The upper room / Part of the upper room /  Nobody was under it. |
| SaplingTrampled | sapling_trampled | Trace | A young tree was trampled underfoot. |
| HouseStage | house_stage | Notable | {b} marked out a new house. / The house: {s}. / marked out / A new house was marked out. / walls up / The walls of the new house are up; it is open to the sky. / roofed / The new house has its roof. / mended / The roof is mended. |
| Named | named | Notable | They call it {n} now, {because}. |
| Lived | lived | (computed at the push site) | {n} years before the arrival / {when}: {what} / At the portal / A year before the arrival |
| Arrived | arrived | Trace, Notable | {agent} arrived. |
| Born | born | Major | {agent} was born to {mother}, of a {km} mother and a {kf} father. / {agent} was born to {mother}. |
| Died | died | Trace, Minor | {agent} died: {cause}. |
| Ate | ate | (computed at the push site) | {agent} ate {how}. / a good meal / a meal / a poor meal |
| Slept | slept | Minor | {agent} slept {duration}. / less than an hour / hour / hours |
| Foraged | foraged | Minor | {agent} gathered food. |
| Harvested | harvested | Minor | {agent} harvested a crop. |
| Hauled | hauled | Trace, Minor | {agent} carried goods to the stockpile. |
| Built  if kind.is_sleeping_place |  | (computed at the push site) | {name} {verb} a {place} to sleep in. / After at least {nights} nights on the ground, {name} {verb} a {place}. / After {"nights"} on the ground, {name} {verb} a {place}. / put up / made |
| Built | built | Trace | {agent} finished the {kind}. / {agent} finished building. |
| Mined | mined | Notable | {agent} struck {f} while mining. / {agent} mined rock. |
| Cooked | cooked | Minor | {agent} cooked a meal. |
| Talked | talked | Minor | {a} and {b} talked {how}. / warmly / a while |
| Quarrelled | quarrelled | Notable | {a} and {b} quarrelled. |
| Interacted | interacted | Minor | {a} {said}. |
| PlanFailed | plan_failed | Trace | {agent} gave up {goal}: {reason}. |
| Discovered | discovered | Major | {agent} discovered {what}. |
| Starving | starving | (computed at the push site) | {agent} is starving. |
| Parched | parched | Major | {agent} has had nothing to drink and is parched. |
| TrueDream | true_dream | Notable | {agent} cried out in their sleep, of {what}. |
| Drenched | drenched | Minor | The flood water spoiled {what} where it stood. |
| VerminDrawn | vermin_drawn | Notable | Vermin came to the rotted food. |
| VerminBite | vermin_bite | Major | {agent} was bitten in the night by vermin. |
| Festered | festered | Notable | {agent}'s bite festered. |
| Exhausted | exhausted | (computed at the push site) | {agent} collapsed from exhaustion. |
| Changed | changed | Notable | {agent} has grown {word}. / {agent} has changed. |
| SurvivalOrder | survival_order | Minor | {community} put out an order for {what} after six hours without a volunteer. |
| StoresFailed | stores_failed | Major | {community}'s stores ran short with the cold months on them. |
| Weakened | weakened | Notable | {agent} grew weak from hunger. |
| SickenedWeak | sickened_weak | Notable | {agent}, weak from hunger, took {what}. |
| RainSpoiled | rain_spoiled | Minor | The rain came in where the roof had gone and spoiled {what}. |
| HealerLost | healer_lost | Major | With {healer} dead, {community} had no healer left. |
| WoundFestered | wound_festered | Notable | {agent}'s wound festered, with no healer left to dress it. |
| Weather | weather | Minor | {other, capitalised}. / rain / It began to rain. / snow / It began to snow. |
| SeasonChanged | season_changed | Notable | {season} began, year {year + 1}. |
| Dreamt | dreamt | Trace | {agent} dreamt ({memories} settled). / memory / memories |
| Joined | joined | Major | {agent} joined {community}. |
| Refugees | refugees | Notable | {who} came, fleeing {from}: {cause}. |
| WouldNotStay | would_not_stay | Notable | {agent} would not stay at {community}: {because}. |
| TurnedAway | turned_away | Notable | {community} turned {agent} away: {reason}. |
| Answered | answered | Notable | : {join("; ")} / Nobody went with {who}; {stayed} stayed{tail}. / {went} went with {who}, {stayed} stayed{tail}. |
| Split | split | Major | {leader} led {members} people away from {from} to found {to}: {cause}. |
| MovedCamp | moved_camp | Major | {community} moved camp, led by {leader}: {cause}. |
| LeftTheValley | left_the_valley | Major | {community} left the region, {people} of them led by {leader}, to settle at {to}: {cause}. |
| CommunityEnded | community_ended | Major | {n} is no more in the region: they {how}. |
| Traded | traded | Major | {carrier} brought {gave} from {from} to {to}. / {carrier} carried {gave} from {from} to {to} and came back with {received}. / nothing |
| Chose | chose | Minor, Notable, Major | {agent} {what}, {because}. |
| RoleTaken | role | (computed at the push site) | {agent} took up {role} work. |
| Left | left | Notable | {agent} left the region. |
| Paired | paired | Major | {a} and {b} became partners. |
| CustomFormed | custom_formed | Major | By the hearth, {p} said they should {label}: "{narrative}"; {agreed} agreed / By the hearth, {p} said they should {label}: "{narrative}" / {community} now hold that we {label}: "{narrative}" |
| CustomAdopted | custom_adopted | Trace, Notable | {agent} learned the way of {community}: "{narrative}" |
| HearthTale | hearth_tale | Notable | {join(", ")} and {rest} others / By the hearth, {teller} told {what}. {who} listened. |
| IdentityFormed | identity_formed | Notable | {community} have become a people who {line}. |
| IdentityLapsed | identity_lapsed | Notable | {community} are no longer a people who {line}. |
| CustomLapsed | custom_lapsed | Notable | {community} no longer keep the custom to {label}. |
| RestDay | rest_day | Major | {community} rest today, remembering {remembered}. |
| Hunted | hunted | Notable | {agent} brought down a {prey}. |
| Collapse | collapse | Major | The {rock} roof came down where {by} was cutting: {tiles} {if *tiles == 1 { "tile" } else { "tiles" }} of gallery filled with rubble. /  It caught {names}. /  The ground above sank into it. |
| ThinStirred | thin_stirred | Notable | The air about the stone where they came through has gone thin. |
| SharedDream | shared_dream | Notable | {names} dreamt the same dream in the night: {of}. |
| ThingFromHome | thing_from_home | Notable | {what} lay by the portal stone, made by {maker} in {from}. / Something |
| Recognised | recognised | Major | {agent} knew it at once: {maker} made it, at home. |
| EchoSeen | echo_seen | Major | At dusk {agent} saw the echo of {of} by the portal stone. / At dusk {agent} saw {of} standing by the portal stone, and knew then that {of} had died alone, {cause}. |
| WrongWeather | wrong_weather | Notable | Snow fell on a patch of ground by the portal stone and nowhere else. / The frost went from a patch of ground by the portal stone, and only there. |
| ThinStudied | thin_studied | Minor | {agent} sat by the portal stone and began to understand it. / {agent} sat by the portal stone a long while. |
| ThinQuieted | thin_quieted | Major | The air about the portal stone is still again; the warding stones hold it. |
| Realm | (computed: realm/chronicle.rs) | (computed at the push site) | crate::realm::chronicle::line(&w.realm, what) |
| Rotted | rotted | Minor | Food went off where it lay: {what}. |
| NewsHeard | news_heard | Notable | {teller}, back from {from}, brings news: {what} |
| Restless | restless | Notable | {agent} lies unremembered: no rite was given, nothing carved, and nobody remembers. |
| GhostSeen | ghost_seen | Notable | {by} saw {of} at dusk, where they died ({cause}). |
| AtRest | at_rest | Notable | {agent} is at rest: {how}. |
| Cursed | cursed | Major | {agent} was taken by {condition}, {because}. |
| Bitten | bitten | Major | {of} was bitten in the night by {by}. |
| Missing | missing | Notable | {agent} was not where they sleep on the night of the full moon. |
| AteDead | ate_dead | Major | {agent}, starving, ate of the dead {of}. |
| TurnedToStone | turned_to_stone | Major | {agent} died standing, turned to stone, since they touched the underworld's rock in {cavern}. |
| Unbound | unbound | Major | {by} lifted {condition} from {agent}. |
| Suspected | suspected | Notable | {by} has come to suspect {of}: {because}. |
| ValleyFallow | valley_fallow | Notable | The region lies empty. |
| WentThroughIce | through_ice | Notable | {agent} went through the ice. |
| CameToFear | came_to_fear | Minor | {agent} has come to fear {what}. / the place where it happened / it |
| GaveFood | gave_food | (computed at the push site) | {by} brought {to} something to eat. |
| AimTaken | aim_taken | Minor | {agent} has set their mind on {goal}: {because}. / to learn from item # / studying an unfamiliar object |
| RaisedAlarm | raised_alarm | Notable | {by} was keeping watch and called out: {what} at the stores. |
| WidelySuspected | widely_suspected | Notable | {of} is whispered about: {count} now say {because}. |
| Breached | breached | Major | {agent} broke through into {cavern}, a cavern of the deep. |
| FromBelow | from_below | Major | {who} came up from below, from {from}. |
| BeastStirred | beast_stirred | Major | Something lairs in the deep beyond {cavern}: {beast}, by the world's record. |
| BatsStirred | bats_stirred | Minor | {agent} came into {cavern} and {bats} went up off the rock. |
| BurrowedIn | burrowed_in | Notable | Something has dug its way into the gallery from inside the rock. |
| Propped | propped | Minor | {agent} stopped cutting to prop the roof first. |
| CaveIn | cave_in | (computed at the push site) | The rock came down on {agent}; they are hurt. / The rock came down near {agent}; they got clear. |
| CaravanFormed | caravan_formed | Major | {leader} gathers {members} of {community} {purpose}. |
| CaravanLeft | caravan_left | Major | {leader}'s party of {members} walks out past the edge of the region. |
| CaravanReturned | caravan_returned | Major | , bringing {received} / {leader}'s party of {members} is back from {site} after {days}{cargo}. |
| Crafted | crafted | Minor | {agent} made {tier} {kind}. |
| ToolBroke | tool_broke | Minor | {agent}'s {tier} tool broke. / {agent}'s {what} broke{history}. |
| DrankTogether | drank_together | Minor | {join(", ")} and {names} / Over {what} at the hearth: {who}. |
| GaveRing | gave_ring | Notable | {giver} gave {to} {what}. |
| Possessed | possessed | Notable | {agent} is taken by a fey mood, {because}. |
| Proposed | proposed | Notable | {agent} wants {what}: {because}. |
| LaidToRest | laid_to_rest | Notable | {agent} was mourned, far from where they fell; {by} saw to it. / {agent} was {rite}; {by} saw to it. |
| TreeFelled | tree_felled | Minor | {agent} felled a living tree. |
| Engraved | engraved | Notable | {agent} carved it into the wall: {')} |
| TookUpArms | took_up_arms | Notable | {agent} took up the {what} against the strangers. |
| ItemNamed | item_named | Notable | {agent} made {what} so fine it was given a name: {n}. / They call {agent}'s {what} {n} now; it {because}. / made |
| Cherished | cherished | (computed at the push site) | {agent} has come to love {n}. / {agent} has come to love their {what}. |
| SpokenOf | spoken_of | (computed at the push site) | People speak of {n} now, the {what} that {deeds}. |
| Inherited | inherited | Notable | {agent} took up {from}'s {what}. |
| Wounded | wounded | Notable | {subject} was bitten on the {part} {detail}. / {subject} took a {kind} to the {part} {cause}. / bitten  / bite |
| Healed | healed | Minor | {agent}'s {part} has healed. |
| FellIll | fell_ill | Notable | {agent} has taken {what}. / a fever |
| Recovered | recovered | Notable | the {x} / {agent} is over {what}. / the fever / a  |
| Ailing | ailing | Notable | {agent} now has {what}. |
| FireStarted | fire_started | Major | Fire {cause}! |
| FireOut | fire_out | Notable | The fire is out; {burned} tiles burned. / The fire is out; one tile burned. |
| Burned | burned | Notable, Major | The {what} burned. |
| Doused | doused | Notable | {agent} threw water on the fire. |
| Flooded | flooded | Major | The water has risen over {tiles}. |
| Receded | receded | Notable | The flood has drawn back. |
| FellToWeather | fell_to_weather | Minor | The {what} fell with the weather. |
| WaterSpilled | water_spilled | Minor | The stored water is gone ({amount} drinks) with the last barrel. |
| Broke | broke | Major | {agent} broke down: {kind}. |
| FurnitureBroken | furniture_broken | Notable | {agent} smashed {article}{what}. / Moreya's bed / the Moreya's bed /  / the  |
| Fought | fought | Major | {a} and {b} came to blows. |
| StoodAgainst | stood_against | Major | {by} and {by} / {by}, {by} and {others} / {who} stood against {b} and killed it. / {who} stood against {b} and drove it off. / The defenders / other / others |
| Routed | routed | Major | The strangers from {site} lost their nerve after {lost} of them were hurt, and ran for home. / {fought} hurt in a fight / The strangers from {site} ran for home after losing {lost} of their number. / The strangers from {site} ran for home after losing {lost} of their number ({join(", ")}). |
| GrudgeSetAside | grudge_set_aside | Major | {site} has had enough of the region's spears, for now. |
| TributeDemanded | tribute_demanded | Major | Word came from {site}: {portions} portions of food, or the grudge goes on. |
| TributePaid | tribute_paid | Major | The territory paid {site} {portions} portions of food to be left alone. |
| TributeRefused | tribute_refused | Major | The territory refused {site}'s demand. |
| Shifted | shifted | Major | Under the full moon {agent} went out in a beast's shape. |
| SpellBegan | spell_began | Major | how.clone() |
| SpellLifted | spell_lifted | Notable | After {days}, {what} lifted from the region. |
| Faring | faring | (computed at the push site) | {community} is {now}: {why}. |
| LastOne | last_one | Major | {agent} is the last of {community} left in the region. |
| WentAway | went_away | Notable | {agent} set out alone for {to}, {why}. |
| CameBack | came_back | Notable | {agent} came back from {from}. |
| RiteOutcome | rite_outcome | Notable | The rite {by} gave {agent} was marred: {how}. They do not rest. / {agent} was laid to rest as they should be: {how}. / marred |
| LimbTaken | limb_taken | Major | {by} took {agent}'s {part}, gone bad, to save them. |
| LimbMade | limb_made | Notable | {by} made {agent} {what}. |
| MadeUp | made_up | Notable | {a} and {b} made it up. |
| Repaid | repaid | Notable | {by} shared their food with {to}, who once did them a good turn. |
| RivalMade | rival_made | Notable | {n} fought {foe} and lived, and will remember them. |
| RivalReturned | rival_returned | Major | {n} {title} / {n} has come back, looking for {foe}. |
| RivalMet | rival_met | Major | {n} {title} / {n} and {foe} met again, the {meetings} time. |
| RivalFell | rival_fell | Major | {n} {title} / {n} is dead, after {meetings} meetings with {foe}. |
| SnareSet | snare_set | Minor | {agent} set a snare. |
| Snared | snared | Minor, Notable | {agent} was caught by the leg in a snare. / A snare took {agent}. |
| Tamed | tamed | Notable | {agent} tamed {animal} into the herd. |
| Fished | fished | Minor | {agent} caught nothing {at}. / {agent} caught a fish {at}. / {agent} caught {n} fish {at}. / through the ice / at the water |
| Drawn | drawn | Notable | {animal} has caught the smell of the stores and is coming in. |
| StoresRaided | stores_raided | (computed at the push site) | {animal} got into the stores /  and ate {took} /  and damaged the {broke} / . |
| CameOfAge | came_of_age | Notable | {agent} came of age, best at {best}. |
| MineSunk | mine_sunk | Notable | {community} set about sinking their shaft deeper, for {why}. |
| ReachedDeep | reached_deep | Notable | {community}'s shaft came down into the {rock}, the deep under the region. |
| LeftUnrested | left_unrested | Notable | {agent} was given no rite: {why}. |
| DeepChosen | deep_chosen | Notable | {community} would go no further into {cavern}, and set about walling the way. / {community} left the way into {cavern} open and dug on, for what the deep holds. |
| AccountTold | account_told | (computed at the push site) | {teller} told {listener} about {version}. / In {teller}'s telling to {listener}, {version}. / {teller} told {listener} that {version}. / , who  |
| GraveRead | grave_read | Notable | {agent} stood at a grave and read it: {guess}. |
| BrokeTheNews | broke_the_news | Notable | {teller} found {kin} and told them {dead} {if *taken { "was carried off" } else { "was dead" }}. |
| RoleLeft | role_left | (computed at the push site) | {agent} has stopped doing {role} work. |
| StirBelow | stir_below | Notable | Something moved below, in {cavern}, where the work was loud; {names} heard it. |
| Thinned | thinned | Trace, Notable | {who} lost a {if *lost >= 25 { "great" } else { "small" }} part of itself {cause}. / {who} lost {lost} of their number {cause}; {left} are left. / {who} lost {lost} of its {part} {cause}, {left} left. / body / members |
| Divided | divided | Notable | {agent} was cut in two, and both halves crept on. |
| Crept | crept | (computed at the push site) | {agent} squeezed through the gaps of a wall. / {agent} {how} the rock. / squeezed through |
| CameBackUnsettled | came_back_unsettled | Notable | {agent} came back from the portal stone unsettled and could not say why. |
| WouldNotCut | would_not_cut | (computed at the push site) | {agent} stopped at the face and would not cut it, and could not say why. |
| Frosted | frosted | Notable | A killing frost took {plants} of {community}'s growing crop. |
| Fostered | fostered | Notable | {by} took in {child}, whose parents are gone{match kin {                 1 => ", their grandparent",                 2 => ", their aunt or uncle",                 3 => ", their sibling",                 _ => "",             }}. |
| NewStone | new_stone | Notable | {agent} cut {stone}, harder than any stone the region has worked. |
| SocietyFormed | society_formed | Notable | {members} who have no love for {against} have begun to meet by night, apart. |
| Betrayed | betrayed | Major | {by} told {to} of the {members} who meet against them by night. |
| StruckWater | struck_water | Major | {agent} cut into wet rock and the water came in, {tiles} of the workings under it. |
| FirstWord | first_word | Notable | {community} know now that there are people of {people} beyond the region; where they live, nobody knows. |
| Torn | torn | Notable | {agent} went with {with}, but their kin stayed with {and}. |
| Omen | omen | Notable | {reader} read {of} as {reading}. / a blessing / a warning |
| CarriedOff | carried_off | Notable | The flood carried off what lay in its way, {things} things of it. |
| RanDry | ran_dry | Notable | No rain for days: {water} has run dry, its bed bare but for pools. |
| RanAgain | ran_again | Notable | The rain came, and {water} runs again. |
| HighWater | high_water | Major | The spring flood: the winter's snow has melted and {water} is over its banks, too deep to ford. / In spate after the rain, {water} is over its banks and too deep to ford. |
| PondLeft | pond_left | Notable | The flood fell and left a pond in the low ground, {tiles} of it. |
| WaterBrokeIn | water_broke_in | Major | The water broke in where {agent} was digging and poured down the shaft, {tiles} of it. |
| DeityRead | deity_read | Notable | {reader} said {words}. |
| Scoffed | scoffed | Notable | {by} said it was only weather, whatever {at} made of it. |
| SignSettled | sign_settled | Notable | {dead} died, and {reader}'s blessing was doubted. / When {dead} died they remembered {reader}'s warning. |
| FaithTurned | faith_turned | Notable | {agent} has come to heed the signs. |
| FaithTurned | faith_turned | Notable | {agent} no longer heeds the signs. |
| Observance | observance | Notable | {community} kept the {season} observance at the shrine, led by {by}, {came} with them. / {community} kept the {season} observance, led by {by}, {came} with them. |
| ObservanceLapsed | observance_lapsed | Notable | {community} let the {season} observance lapse: {why}. |
| Rose | rose | Major | {b} came up out of the deep through {cavern}. |
| Besieged | besieged | Major | {size} from {site}, come over a grudge, camped and laid siege to the region. |
| SiegeLifted | siege_lifted | Major | with {c} of the region's people / {t} and {c} of the region's people / , {w} / After {days} the siege from {site} was lifted{why}; they went home {took}. / with nothing /  |
| HostSated | host_sated | Major | with {c} of the region's people / {t} and {c} of the region's people / After {days} the host from {site} had what it came for and went home {took}. / with nothing |
| Captured | captured | Major | {agent} was brought down and carried off to {site}. |
| Held | held | Major | {agent}, hurt in the fight, was taken and kept at the houses. |
| Ransomed | ransomed | Major | {site} paid {food} meals for {agent}, who went home to them. |
| TookIn | took_in | Major | Nobody came for {agent}, and the region took them in as one of its own. |
| Returned | returned | Major | {agent} came home, let go by {site}. |
| Followed | followed | Notable | The region looked to {agent} {domain}. |
| Accused | accused | Notable | {by} accused {of} of {what}. |
| HearingLapsed | hearing_lapsed | Notable | No one but {by} could sit over the case of {what} against {of}, and it was let go. |
| Judged | judged | Notable | {judge} wrongly judged {of} for {what}: {verdict}. / {judge} judged {of} for {what}: {verdict}. |
| ExileReturned | exile_returned | Major | {agent} came back after being sent out, and is not trusted yet. |
| Hearing | hearing | Trace | {present} stood by while {judge} heard the case of {of}. |
| Exiled | exiled | Major | {agent} was sent out of the region, and went to {to}. |
| Feud | feud | Notable | The families of {a} and {b} are in a feud now. |
| FeudInherited | feud_inherited | Notable | {agent} has taken up {from}'s feud with the family of {against}. |
| FeudEnded | feud_ended | Notable |  {j} / The feud between the families of {a} and {b} is over: {how}{by}. |
| Killing | killing | Major | {agent} died of the blows {by} struck in a fight. |
| Maiming | maiming | Major | {agent} lost their {part} to a wound {by} gave them in a fight. |
| CavernFound | cavern_found | Notable | {cavern} is a chamber of {paces} paces / , with a still pool / , its walls of the underworld's stone / . |
| Sealed | sealed | Notable | The way into {cavern} was walled up. |
| GateOpened | gate_opened | Major | {agent} cut out the wall over the way down to {cavern}, and the deep was open again. |
| DeepPact | deep_pact | Notable | The {members} who meet against {against} by night have had word with the people of {site}, below. |
| SocietyExposed | society_exposed | Major | It came out that {members} had met by night against {against} and bargained with {from}; the region turned from them. |
| LetIn | let_in | Major | {by} let the people of {from} up out of the deep, for the grudge held against {against}. |
| TakenBelow | taken_below | Major | {agent} was taken in the night and carried down into the deep, to {from}. |
| GateFoundOpen | gate_found_open | Major | In the morning the way down to {cavern} stood open, and {c} was gone. / In the morning the way down to {cavern} stood open. |
| WentDownAfter | went_down_after | Major | {who} went down into the deep after {child}, toward {to}. |
| CameUpFromBelow | came_up_from_below | Major | {by} came up out of the deep with {child}, brought back from {from}. / Those who went down after {child} came up without them; {tick, l))} was lost in the deep. / {by} and the others came up out of the deep hurt, and without {child}. / {by} and the others came up out of the deep with no sign of {child}. / brought back / lost / hurt |
| BrokeIn | broke_in | Major | {beast} broke down a {of} {what} and came in after the people inside. / door / wall |
| RelicMade | relic_made | Notable | The {what} of {of}, {why}, became a relic of {community} and was set down to be kept. |
| RelicLost | relic_lost | Major | {community} lost its relic, the {what}: {why}, by {by}. / {community} lost its relic, the {what}: {why}. |
| Pilgrimage | pilgrimage | Notable | {agent}, {why}, went to {article}{to} to pray. / the  /  |
| FactionFormed | faction_formed | Notable | {leader} and {saturating_sub(1)} more of {community} hold the signs apart from {keeper}, their keeper. |
| FactionObservance | faction_observance | Notable | {by} kept the season's observance apart, {came} of those who hold with them there. |
| SoughtKin | sought_kin | Major | {agent}, taken below {years} ago and grown among the people of {from}, came up to look for their family. |
| KinMet | kin_met | Major | {by} met {agent}, grown below: {outcome}. / {agent} found none of their family: {outcome}. |
| MeetingSeen | meeting_seen | Notable | {by} saw {members} of their own gathered apart in the night, away from the houses, and wondered why. |
| FactionEnded | faction_ended | Notable | Those of {community} who held the signs apart with {leader} are one with the rest again: they {how}. |
| WallBroken | wall_broken | Major | After {days} of battering, the host from {site} brought down a stretch of the {of} wall. |
| GrownBelow | grown_below | Major | Among the people of {from} was {agent}, taken below {years} ago, grown now and one of them. |
| ShrineLost | shrine_lost | Major | {community} lost its shrine: {why}. |
| KeeperNamed | keeper_named | Notable | {agent} was named keeper of the observances of {community}. |
| KeeperChallenged | keeper_challenged | Notable | {by} challenged {keeper} for the keeping and took it, {with_by} standing with them and {with_keeper} against. / {by} challenged {keeper} for the keeping and was turned back, {with_keeper} standing with the keeper and {with_by} with them. |
| Barred | barred | Notable | {beast} came up through {cavern} and found the way walled. |
| Tended | tended | Notable | {healer} tended {patient}'s hurts. |
| NewClothes | new_clothes | (computed at the push site) | {agent} put on {tier} new clothes / {new}. / {new}; the old ones were worn through{history}. / {new}; {old}, the old ones, was worn through{history}. /  / clothes |
| CaravanLost | caravan_lost | Major | The party of {members} from {community} never came back; the last word was: {last}. |

#### History detail lines (`narrate.rs` `detail`)

Shown indented under a History entry.

| EventKind | template |
|---|---|
| CaravanReturned | On the road: {story}. |
| CaravanLost | The last word was: {last}. |

#### Lives before the portal (`past.rs` `narrate`)

Arrival cards show three of these; the inspect panel lists them under "before the portal, in {home}:" prefixed "N years before the arrival: ". `{firm}` is empty for a firm answer (|stance| > 0.5) and "half-" otherwise.

| Formative | template |
|---|---|
| ParentDrank | {name}, aged {age}, watched {parent} drink the house into silence. |
| ParentViolent | {name}, aged {age}, learned to read {parent}'s moods, and to stay out of reach. |
| ParentDied | {name} was {age} when {parent} died of {cause}. |
| SiblingDied | {name} was {age} when {sibling} was taken by {cause}. |
| KindElder | {name}, aged {age}, spent the long evenings at {elder}'s fire, being shown another way. |
| Famine | {name} was {age} in the hungry winter, when the village ate its seed corn. |
| HouseFire | {name} was {age} when the family's house burned. |
| VillageFire | {name} was {age} when fire went through the village. |
| Raid | {name} was {age} when raiders came over the hill. |
| Fever | {name} was {age} the year the fever went house to house. |
| Flood | {name} was {age} when the river came up over the fields. |
| Apprenticed | {name}, aged {age}, was apprenticed to {craft}, {master}. |
| Married | {name} married {partner} at {age}. |
| ChildBorn | {name} was {age} when {child} was born. |
| ChildDied | {name} was {age} when {child} died. |
| Betrayed | {name}, aged {age}, was betrayed by {by}. |
| SavedFromWater | {name}, aged {age}, pulled {who} out of the river. |
| LostInWoods | {name} was lost in the woods for two nights at {age}, and came home. |
| FoughtFire | {name}, aged {age}, stood in the line beating out the flames, and saw it work. |
| LeftBehind | {name} could not bring {who} through the portal. |
| Answered Drink (stance below 0) | {name} {firm}swore, at {age}, never to drink as {about} had. |
| Answered Drink (stance 0 or above) | {name} took to drink at {age}, as {about} had. |
| Answered Violence (stance below 0) | {name} decided at {age} never to raise a hand the way {about} did. |
| Answered Violence (stance 0 or above) | {name} learned from {about} that a fist settles things. |
| Answered Fire (stance below 0) | After {about}, {name} {firm}believed a fire is something you fight. |
| Answered Fire (stance 0 or above) | After {about}, {name} {firm}believed a fire is something you run from. |
| Answered Hunger (stance below 0) | After {about}, {name} {firm}believed that in hunger you share. |
| Answered Hunger (stance 0 or above) | After {about}, {name} {firm}believed that in hunger you keep what you have. |
| Answered Strangers (stance below 0) | After {about}, {name} still opened the door to strangers. |
| Answered Strangers (stance 0 or above) | After {about}, {name} {firm}believed strangers bring harm. |
| Answered Death (stance below 0) | After losing {about}, {name} grew hard to reach. |
| Answered Death (stance 0 or above) | After losing {about}, {name} held the living closer. |
| Answered Trust (stance below 0) | {name} forgave {about}, in the end. |
| Answered Trust (stance 0 or above) | After {about}, {name} {firm}stopped trusting easily. |
| Answered t (stance 0 or above) | After {about}, {name} {firm}believed that {s}. |

#### Belief phrases (`mind/beliefs.rs` `phrase`)

Inspect shows each belief as `{phrase} ({certainty}; from {sources})`. Certainty: "surely" (confidence > 0.7), "fairly sure" (> 0.4), otherwise "half-believes". Sources: "what happened" / "N things that happened", "told by {name}", "what their people held". Beliefs with |stance| x confidence under 0.08 are not shown.

| topic | stance | phrase |
|---|---|---|
| Drink | below 0 | drink is ruin |
| Drink | 0 or above | drink eases things |
| Violence | below 0 | you never raise a hand |
| Violence | 0 or above | a fist settles things |
| Fire | below 0 | a fire is something you fight |
| Fire | 0 or above | a fire is something you run from |
| Hunger | below 0 | in hunger you share |
| Hunger | 0 or above | in hunger you keep what you have |
| Strangers | below 0 | strangers are welcome |
| Strangers | 0 or above | strangers bring harm |
| Death | below 0 | grief is borne alone |
| Death | 0 or above | the living must be held close |
| Trust | below 0 | people deserve forgiving |
| Trust | 0 or above | trust is earned slowly |
| Kill | below 0 | killing outside a fight is abhorrent |
| Kill | 0 or above | some deserve killing |
| EatDead | below 0 | eating the dead is abhorrent |
| EatDead | 0 or above | the dead may feed the living |
| Theft | below 0 | taking what is another's is wrong |
| Theft | 0 or above | what lies about is anyone's |
| CutLivingTree | below 0 | a living tree is not to be cut |
| CutLivingTree | 0 or above | a tree is timber |
| Burial | below 0 | how the dead are kept matters little |
| Burial | 0 or above | the dead must be given their rite |
| OtherRaces | below 0 | other kinds are best kept apart |
| OtherRaces | 0 or above | any kind may live among us |
| DeitySigns | below 0 | signs are only weather |
| DeitySigns | 0 or above | the signs must be heeded |
| DeepDigging | below 0 | the deep is not to be dug |
| DeepDigging | 0 or above | the deep is there to be dug |
| KeepingBeasts | below 0 | beasts should run free |
| KeepingBeasts | 0 or above | beasts are for keeping |
| Tradition | below 0 | the old ways bind no one |
| Tradition | 0 or above | the old ways are to be kept |
| Family | below 0 | kin are no closer than anyone |
| Family | 0 or above | kin come first |
| Craftsmanship | below 0 | a thing need only work |
| Craftsmanship | 0 or above | a thing well made is worth the making |
| Knowledge | below 0 | some things are better not known |
| Knowledge | 0 or above | what can be learned should be |
| Commerce | below 0 | trading is for the greedy |
| Commerce | 0 or above | a fair trade helps both |
| Nature | below 0 | the wild is to be tamed |
| Nature | 0 or above | the wild is to be left be |
| Peace | below 0 | peace is for the weak |
| Peace | 0 or above | peace is worth keeping |
| MartialProwess | below 0 | fighting is no one's pride |
| MartialProwess | 0 or above | skill at arms is to be honoured |
| Merriment | below 0 | merriment is idleness |
| Merriment | 0 or above | a merry night is good for everyone |
| Tranquility | below 0 | noise is the sound of living |
| Tranquility | 0 or above | quiet is precious |
| Hospitality | below 0 | a guest is a burden |
| Hospitality | 0 or above | a guest is to be fed |

#### Techniques (`mind/techniques.rs` `name`)

Learned by: Past, Watched, Tried, Studied, Taught. Not shown in the inspect panel yet; their use shows in the feed (BeatOut, Doused, Tended).

| Technique | name |
|---|---|
| BeatFlames | beating out flames |
| CarryWater | carrying water to a fire |
| Poultice | making and laying a poultice |
| ForageFar | foraging far afield |
| Smithing | setting a true edge |
| Roofing | laying a roof that sheds snow |
| Weaving | weaving close |
| HerbLore | the old herb lore |
| Hearthcraft | old hearth cooking |
| Shoring | propping a gallery before cutting further |
| ThinLore | the ways of the thin place |
| Unbinding | the unbinding of curses |
| Carpentry | carpentry |
| Masonry | dressing stone |
| Smelting | smelting |
| Potting | potting |
| Brewing | brewing |

#### Activities (`mind/activity.rs` `describe`)

The second line of the inspect panel and the hover line in the HUD. `{name}` in "heading off to" is the next activity's short name: idle, going, eating, foraging, sleeping, talking, loitering, wandering, working, drinking, mourning, smash, giving, fetching, down.

| Activity | text |
|---|---|
| Idle | standing about |
| Going | heading off to {then} |
| Eating | eating |
| Foraging | gathering food |
| Sleeping | asleep in bed |
| Sleeping | asleep on the ground |
| Talking | talking |
| Loitering | resting a moment |
| Wandering | wandering |
| Working | (the work plan's label, below) |
| Drinking | drinking |
| Mourning | mourning at a grave |
| Smashing | breaking things |
| Giving | taking food to someone |
| Fetching | fetching back something of theirs |
| Down | lying down hurt |

For `Staying`, the reason supplies the name and text.

| Reason | name | text |
|---|---|---|
| AtHearth | at the hearth | sitting at the hearth |
| Warming | warming | warming by the fire |
| Searching | searching | looking for someone |
| LookingAbout | looking about | looking around |
| Sheltering | sheltering | sheltering from the fire |
| Confronting | confronting | confronting someone |
| Parleying | welcoming | welcoming a visitor |
| StudyingThin | studying | studying a thin place |
| NoWayThrough | blocked | waiting for a way through |
| Dazed | dazed | dazed |
| Withdrawn | withdrawn | keeping to themselves |
| Sulking | sulking | sulking |
| CatchingBreath | catching breath | catching their breath |
| AtObservance | observing a rite | at an observance |
| Praying | praying | praying |
| AtMeeting | meeting | at a meeting |
| HigherGround | on high ground | waiting for the water to fall |
| Waiting | waiting | waiting |
| KeepingWatch | on watch | keeping watch |
| CoolingOff | cooling off | resting out of the heat |
| TakingCover | under cover | taking shelter under a roof |

#### Work plan labels (`work/planner.rs`)

Shown as the activity of someone working. `{label}` is the designation label (next table); for a craft it is the recipe label.

| DesignationKind | text |
|---|---|
| FuelHearth, _, _ |  |
| Haul | hauling to the stockpile |
| Cook | cooking |
| any, while only fetching materials | fetching materials for the {label} |
| Chop | felling a tree |
| ClearRoof | clearing snow off the roof |
| Uproot | clearing the field |
| Study | studying something from the old region |
| MendTool | mending a tool |
| Mend | mending |
| Sweep | sweeping the floor |
| TakeUp | going to change clothes |
| Mine | quarrying stone |
| DigStairs | digging the shaft |
| Hunt | hunting |
| Fish | fishing |
| Snare | setting a snare |
| Tame | taming |
| Sow | sowing {label(} |
| Harvest | harvesting |
| DigEarth | digging clay |
| DigChannel | digging a channel |
| Engrave | carving the wall |
| Craft | making {label} |
| Tend | tending the sick |
| TakeLimb | taking a limb |
| Unbind | lifting a curse |
| BeatOut |  |
| BuildStructure | building the {kind} |
| Douse | fighting the fire |
| FetchWater | fetching water |
| any other (building) | building the {label} |

Designation labels (`work/designation.rs` `label`):

| DesignationKind | label |
|---|---|
| BuildWall | wall |
| BuildDoor | door |
| BuildStairs | stairs |
| BuildFloor | floor |
| BuildRoof | roof |
| ClearRoof | clearing snow |
| Study | study |
| BuildStructure | {k} |
| Chop | felling |
| Mine | mining |
| DigStairs | shaft |
| Sow | sowing |
| Harvest | harvest |
| DigEarth | clay pit |
| DigChannel | channel |
| Engrave | carving |
| Haul | hauling |
| FuelHearth | feeding the hearth |
| FuelLamp | tending a lamp |
| Cook | cooking |
| Hunt | hunting |
| Fish | fishing |
| Snare | setting a snare |
| Tame | taming |
| Craft | (the recipe label) |
| Tend | tending |
| Douse | dousing |
| BeatOut | beating out the fire |
| FetchWater | fetching water |
| Uproot | clearing the field |
| Mend | mending |
| MendTool | mending a tool |
| Sweep | sweeping |
| TakeLimb | taking a limb |
| Unbind | lifting a curse |
| TakeUp | a change of clothes |

#### Thoughts (`mind/thoughts.rs`)

Thoughts feed mood and stress. The bridge sends the strongest six as `{label} {weight:+.2}` in `inspect()["thoughts"]`, but the client panel does not draw them yet. LostSomeone, Quarrel and SawDeath stack; the others refresh.

| ThoughtKind | label | weight | days |
|---|---|---|---|
| AteWell | ate well | 0.15 | 1.0 |
| Hungry | hungry | -0.25 | 0.5 |
| SleptInBed | slept in a bed | 0.1 | 1.0 |
| SleptRough | slept on the ground | -0.2 | 1.0 |
| Hurt | in pain | -0.3 | 0.5 |
| Sick | feverish | -0.3 | 0.5 |
| Tended | was looked after | 0.3 | 2.0 |
| Quarrel | quarrelled | -0.3 | 2.0 |
| GoodTalk | good company | 0.15 | 1.0 |
| LostSomeone | grieving | -0.6 | 7.0 |
| SawDeath | saw someone die | -0.2 | 2.0 |
| NewChild | a new child | 0.5 | 5.0 |
| Wedding | newly partnered | 0.4 | 3.0 |
| NewClothes | new clothes | 0.2 | 2.0 |
| SawBreak | saw someone break down | -0.1 | 2.0 |
| Afraid | afraid | -0.12 | 0.2 |
| Grieving | grieving | -0.15 | 0.2 |
| Angry | angry | -0.1 | 0.2 |
| Glad | glad | 0.15 | 0.2 |
| Awed | in awe | 0.1 | 0.2 |
| Ashamed | ashamed | -0.12 | 0.2 |
| PartyHome | the party came home | 0.15 | 2.0 |
| MadeSomething | made something | 0.15 | 1.0 |
| Cold | cold to the bone | -0.3 | 0.5 |
| SawFire | saw fire | -0.25 | 2.0 |
| LostTreasure | lost something dear | -0.35 | 4.0 |
| Dark | in the dark below | -0.2 | 0.3 |
| Uneasy | uneasy by the stone | -0.15 | 0.3 |
| SleptUneasy | slept badly by the stone | -0.3 | 1.0 |
| SharedDrink | a drink at the hearth | 0.15 | 1.0 |
| GivenARing | a ring, and what it means | 0.3 | 10.0 |
| Masterwork | made the finest thing of their life | 0.5 | 15.0 |
| FeyLost | the work that would not come | -0.4 | 5.0 |
| Hot | the heat | -0.15 | 0.3 |
| RiteBroken | the dead not given their rite | -0.35 | 4.0 |
| FittingRite | the dead laid to rest as they should be | 0.25 | 3.0 |
| TreeFelled | a living tree cut down | -0.2 | 1.0 |
| NewKindWelcome | glad of a newcomer of another kind | 0.15 | 2.0 |
| NewKindUneasy | uneasy about a newcomer of another kind | -0.15 | 3.0 |
| GhostSeen | saw the restless dead | -0.35 | 3.0 |
| Glare | the sun burns | -0.3 | 0.5 |
| SawTheDeadEaten | saw the dead eaten | -0.4 | 5.0 |
| Stiffening | limbs stiffening like stone | -0.3 | 1.0 |
| Arrival | torn from the old world | -0.35 | 3.5 |
| KeptObservance | kept the season's observance | 0.2 | 3.0 |
| ObservanceLapsed | the season's observance let lapse | -0.2 | 3.0 |
| BroughtBack | what was below, in the dark | -0.3 | 30.0 |
| ShrineLost | the shrine lost | -0.35 | 5.0 |
| FineHouse | slept under walls of fine stone | 0.15 | 1.0 |
| RelicLost | a relic lost | -0.3 | 5.0 |
| Prayed | prayed at the shrine in hard times | 0.2 | 2.0 |
| Missing | the missing | -0.2 | 4.0 |
| Thirsty | parched | -0.3 | 0.5 |
| Broke | broke down | -0.25 | 2.0 |
| Lonely | lonely | -0.15 | 0.5 |
| SleptBadly | a broken night | -0.15 | 1.0 |
| Mourning | mourning | -0.45 | 1.0 |
| NightDark | out in the dark | -0.1 | 0.2 |
| Reminded | reminded of them | -0.2 | 0.5 |
| Longing | missing someone | -0.15 | 1.5 |
| Inspired | inspired by a run of good days | 0.35 | 1.0 |
| UnderSiege | under siege | -0.35 | 1.5 |
| FledTheWater | fled the rising water | -0.3 | 3.0 |
| Relieved | relieved it is over | 0.3 | 2.0 |
| LovedOneExiled | someone dear was sent away | -0.4 | 8.0 |
| AteAtTable | ate at a table | 0.05 | 0.5 |
| AteWithoutTable | ate without a table | -0.05 | 0.5 |
| SleptCramped | slept crowded in a cramped room | -0.1 | 1.0 |
| SleptInAFineRoom | slept in a fine room | 0.15 | 1.0 |
| Stench | a stench | -0.1 | 0.25 |
| WadedCold | waded through cold water | -0.1 | 0.25 |
| SplashedThrough | splashed through the ford | 0.1 | 0.25 |
| Maimed | mourns what the wound took | -0.4 | 10.0 |
| InPain | in great pain | -0.5 | 0.5 |
| Agony | in agony | -0.8 | 0.5 |
| Taken | someone dear carried off | -0.6 | 1.5 |

#### Breaks (`systems/strain.rs`)

Feed: "{name} broke down: {kind}." with kind from this table. A tantrum can also log "{name} smashed the {what}."

| Break | kind |
|---|---|
| Tantrum | a tantrum |
| Withdraw | withdrawal |
| Wander | wandering off |
| Fight | a fight |
| Binge | a binge |
| Daze | a daze |
| WalkOut | walking out |
| Firestart | setting a fire |

#### Customs (`culture.rs` `label`, `systems/culture.rs` narratives)

Feed: "{community} now hold that we {label}: \"{narrative}\"". Inspect lists "{label} — {narrative}", with " (not yet taken up)" for members who have not adopted it. History: "Why they do what they do".

| CustomKind | label |
|---|---|
| RestDay | rest on day {day_of_season} of each season |
| FoodTaboo | eat no {label} |
| StoreFood | store food against hunger |
| HearthNight | gather at the hearth at dusk |
| Building | build of {m} and roof with {roof} / roof with {roof} / thatch / shingles |
| Apprenticeship | train others to carry on the trade |
| UpperStorey | build upward when another room is needed |
| Welcome Open | take in every stranger |
| Welcome Closed | take in no strangers |
| Welcome WhenFed | take in strangers when fed |

Narratives:

| where | narrative |
|---|---|
| systems/culture.rs:976 | On the {ordinal} day of each season we rest, because {who} died that day, {cause}. |
| systems/culture.rs:1000 | We sow and cook more than we need, because {who} starved. |
| systems/culture.rs:1019 | We take in no strangers, since {who} led people away: {cause}. |
| systems/culture.rs:1064 | We do not eat {k}, because {who} fell ill of it and went hungry. |

#### The Engine (`engine.rs`)

HUD: "{name} strain {percent}%  arrivals x{rate}". Setup screen: "{Name} — {blurb}".

| Engine | name | blurb |
|---|---|---|
| Steady | Steady | the same handful of chances every day, good times or bad |
| Relentless | Relentless | when you are struggling, fewer strangers come knocking |
| Whimsical | Whimsical | no pattern to read; it can be kind or cruel for no reason |

#### Body (`body.rs`, parts from `plan.rs`)

Feed: "{name} took a {kind} to the {part} {cause}.", "{name}'s {part} has healed.", "{name} now has {ailment}."

| enum | variant | label |
|---|---|---|
| PartId | head | head |
| PartId | torso | chest |
| PartId | arm_l | left arm |
| PartId | arm_r | right arm |
| PartId | leg_l | left leg |
| PartId | leg_r | right leg |
| PartId | tail | tail |
| PartId | wing_l | left wing |
| PartId | wing_r | right wing |
| PartId | lower_arm_l | lower left arm |
| PartId | lower_arm_r | lower right arm |
| PartId | foreleg_l | left foreleg |
| PartId | foreleg_r | right foreleg |
| PartId | coil | coils |
| PartId | mass | body |
| PartId | member | members |
| PartId | segment | segments |
| PartId | eye_l | left eye |
| PartId | eye_r | right eye |
| PartId | ear_l | left ear |
| PartId | ear_r | right ear |
| WoundKind | Cut | cut |
| WoundKind | Bruise | bruise |
| WoundKind | Break | break |
| WoundKind | Burn | burn |
| WoundKind | Frostbite | frostbite |
| WoundKind | Puncture | bite |
| Ailment | BadBack | a bad back |
| Ailment | WeakLungs | weak lungs |
| Ailment | DimEyes | dim eyes |

#### Items (`items.rs`)

Icon file is `godot/assets/items/{file}.png`. Quality tiers 0 to 5 by name: 0 crude, 1 poor, 2 plain, 3 good, 4 fine, 5 masterly.

| ItemKind | file | label in text |
|---|---|---|
| Log | log | logs |
| StoneBlock | stone_block | stone |
| IronOre | iron_ore | iron ore |
| CopperOre | copper_ore | copper ore |
| Coal | coal | coal |
| Berries | berries | berries |
| GrainSheaf | grain_sheaf | grain |
| Root | root | roots |
| RawMeat | raw_meat | meat |
| Meal | meal | meals |
| Tool | tool | tools |
| Cloth | cloth | cloth |
| Hide | hide | hides |
| Firewood | firewood | firewood |
| Plank | plank | planks |
| CopperBar | copper_bar | copper bars |
| IronBar | iron_bar | iron bars |
| Fibre | fibre | fibre |
| Clothes | clothes | clothes |
| Poultice | poultice | poultices |
| Saw | saw | saws |
| Hammer | hammer | hammers |
| SledgeHammer | sledge_hammer | sledgehammers |
| Chisel | chisel | chisels |
| Needle | needle | needles |
| Bucket | bucket | buckets |
| Torch | torch | torches |
| Record | record | records |
| Gem | gem | rough gems |
| Ore | ore | ore |
| Bar | bar | bars |
| Weapon | weapon | weapons |
| Armour | armour | armour |
| Clay | clay | clay |
| Sand | sand | sand |
| Vessel | vessel | pots |
| Leather | leather | leather |
| Ale | ale | ale |
| Wine | wine | wine |
| Jewel | jewel | rings |
| Figurine | figurine | figures |
| RoughStone | rough_stone | rough stone |
| Door | door | doors |
| BedFrame | bed_frame | bed frames |
| Table | table | tables |
| Stool | stool | stools |
| Chest | chest | chests |
| Thatch | thatch | thatch |
| Dye | dye | dyestuff |

#### Recipes (`work/recipes.rs`)

Feed: "{name} made {tier} {item label}." Work label: "making {recipe label}".

| recipe label | station | inputs | output | skill | game-minutes |
|---|---|---|---|---|---|
| planks | carpenter_bench | 1 log | 2 plank | Crafting | 20 |
| a copper bar | smelter | 2 copper_ore, 1 coal | 1 copper_bar | Crafting | 40 |
| an iron bar | smelter | 2 iron_ore, 1 coal | 1 iron_bar | Crafting | 50 |
| an iron tool | anvil | 1 iron_bar, 1 plank | 1 tool | Crafting | 60 |
| a copper tool | anvil | 1 copper_bar, 1 plank | 1 tool | Crafting | 45 |
| cloth | loom | 3 fibre | 1 cloth | Crafting | 30 |
| a set of clothes | loom | 2 cloth | 1 clothes | Crafting | 40 |
| a poultice | hearth | 2 root | 1 poultice | Cooking | 15 |
| a stone tool | workbench | 1 rough_stone, 1 log | 1 tool | Crafting | 40 |
| a tin bar | smelter | 2 ore (tin ore), 1 coal | 1 bar | Crafting | 30 |
| a silver bar | smelter | 2 ore (silver ore), 1 coal | 1 bar | Crafting | 40 |
| a gold bar | smelter | 2 ore (gold ore), 1 coal | 1 bar | Crafting | 40 |
| bronze | smelter | 2 copper_bar, 1 bar (tin), 1 coal | 3 bar | Crafting | 45 |
| an iron spear | anvil | 1 iron_bar, 1 plank | 1 weapon | Crafting | 60 |
| a bronze spear | anvil | 1 bar (bronze), 1 plank | 1 weapon | Crafting | 55 |
| a copper spear | anvil | 1 copper_bar, 1 plank | 1 weapon | Crafting | 45 |
| a coat of iron mail | anvil | 2 iron_bar, 1 cloth | 1 armour | Crafting | 120 |
| a bronze scale coat | anvil | 2 bar (bronze), 1 cloth | 1 armour | Crafting | 110 |
| a bronze tool | anvil | 1 bar (bronze), 1 plank | 1 tool | Crafting | 50 |
| a clay pot | kiln | 2 clay, 1 log | 1 vessel | Crafting | 60 |
| a glass bottle | kiln | 3 sand, 1 coal | 1 vessel | Crafting | 90 |
| leather | workbench | 1 hide | 1 leather | Crafting | 90 |
| leather clothes | workbench | 2 leather | 1 clothes | Crafting | 60 |
| ale | hearth | 4 grain_sheaf | 3 ale | Cooking | 120 |
| berry wine | hearth | 5 berries | 2 wine | Cooking | 120 |
| a silver ring | anvil | 1 bar (silver), 1 gem | 1 jewel | Crafting | 90 |
| a gold ring | anvil | 1 bar (gold), 1 gem | 1 jewel | Crafting | 90 |
| a figure in stone | workbench | 2 stone_block | 1 figurine | Crafting | 240 |
| a figure in wood | workbench | 2 log | 1 figurine | Crafting | 200 |
| a blade | anvil | 2 bar | 1 weapon | Crafting | 240 |
| an iron blade | anvil | 2 iron_bar | 1 weapon | Crafting | 240 |
| a fire-hardened spear | workbench | 1 log | 1 weapon | Crafting | 40 |
| dressed stone | workbench | 1 rough_stone | 1 stone_block | Construction | 25 |
| a door | carpenter_bench | 2 plank | 1 door | Crafting | 60 |
| a bed frame | carpenter_bench | 3 plank | 1 bed_frame | Crafting | 80 |
| a table | carpenter_bench | 2 plank | 1 table | Crafting | 60 |
| a stool | carpenter_bench | 1 plank | 1 stool | Crafting | 30 |
| a chest | carpenter_bench | 2 plank | 1 chest | Crafting | 60 |
| thatch | workbench | 2 fibre | 1 thatch | Construction | 20 |
| a set of dyed clothes | loom | 1 dye, 2 cloth | 1 clothes | Crafting | 50 |
| firewood | workbench | 1 log | 4 firewood | Crafting | 15 |

#### Materials (`world/material.rs`)

The id is the low 16 bits of a packed tile; the family names the terrain sheet (`FAMILY` in world_view.gd maps ids to sheets, with built materials drawn as walls).

| id | const | name | kind | hardness | yields | family |
|---|---|---|---|---|---|---|
| 0 | AIR | air | Air | 0.0 |  | air |
| 1 | SOIL | soil | Soil | 0.5 |  | soil |
| 2 | CLAY | clay | Soil | 0.7 | clay | clay |
| 3 | SAND | sand | Soil | 0.4 | sand | sand |
| 4 | GRAVEL | gravel | Soil | 0.6 | gravel | gravel |
| 5 | LIMESTONE | limestone | Stone | 1.0 | stone_block | pale_stone |
| 6 | SANDSTONE | sandstone | Stone | 0.9 | stone_block | warm_stone |
| 7 | GRANITE | granite | Stone | 1.6 | stone_block | grey_stone |
| 8 | SLATE | slate | Stone | 1.2 | stone_block | dark_stone |
| 9 | BASALT | basalt | Stone | 1.8 | stone_block | black_stone |
| 10 | IRON_ORE | iron ore | Ore | 1.7 | iron_ore | ore_iron |
| 11 | COPPER_ORE | copper ore | Ore | 1.5 | copper_ore | ore_copper |
| 12 | COAL | coal | Ore | 1.1 | coal | ore_coal |
| 13 | WATER | water | Liquid | 0.0 |  | water |
| 14 | WOOD | wood | Built | 0.6 | wood | wood |
| 15 | STONE_BLOCK | stone block | Built | 1.2 | stone_block | block |
| 16 | THATCH | thatch | Built | 0.3 |  | thatch |
| 17 | GRASS | grass | Soil | 0.5 |  | grass |
| 18 | PEAT | peat | Soil | 0.6 | peat | peat |
| 19 | SNOW | snow | Soil | 0.2 |  | snow |
| 20 | MUD | mud | Soil | 0.5 |  | mud |
| 21 | MEADOW | meadow | Soil | 0.5 |  | wildflower |
| 22 | MOSS | moss | Soil | 0.5 |  | mossy |
| 23 | PACKED_EARTH | packed earth | Soil | 0.7 |  | packed_earth |
| 24 | FROZEN_SOIL | frozen soil | Soil | 0.9 |  | frozen_soil |
| 25 | WET_SOIL | wet soil | Soil | 0.5 |  | wet_soil |
| 26 | SCREE | scree | Soil | 0.6 | gravel | scree |
| 27 | GEM_ROCK | gem-bearing rock | Ore | 1.8 | gem_rock | ore_gem |
| 28 | MARBLE | marble | Stone | 1.3 | stone_block | marble |
| 29 | TIN_ORE | tin ore | Ore | 1.4 | tin_ore | ore_tin |
| 30 | SILVER_ORE | silver ore | Ore | 1.5 | silver_ore | ore_silver |
| 31 | GOLD_ORE | gold ore | Ore | 1.6 | gold_ore | ore_gold |
| 32 | IRON | iron | Metal | 1.7 |  | metal |
| 33 | COPPER | copper | Metal | 1.1 |  | metal |
| 34 | TIN | tin | Metal | 0.6 |  | metal |
| 35 | BRONZE | bronze | Metal | 1.5 |  | metal |
| 36 | SILVER | silver | Metal | 0.9 |  | metal |
| 37 | GOLD | gold | Metal | 0.7 |  | metal |
| 38 | OAK | oak | Wood | 0.7 |  | wood |
| 39 | BIRCH | birch | Wood | 0.6 |  | wood |
| 40 | PINE | pine | Wood | 0.5 |  | wood |
| 41 | FUNGUS_WOOD | fungus wood | Wood | 0.4 |  | wood |
| 42 | REED | reed | Fibre | 0.1 |  | fibre |
| 43 | DEER_HIDE | deer hide | Hide | 0.2 |  | hide |
| 44 | BOAR_HIDE | boar hide | Hide | 0.25 |  | hide |
| 45 | WOLF_PELT | wolf pelt | Hide | 0.2 |  | hide |
| 46 | BEAR_PELT | bear pelt | Hide | 0.25 |  | hide |
| 47 | GOAT_HIDE | goat hide | Hide | 0.2 |  | hide |
| 48 | FOX_PELT | fox pelt | Hide | 0.15 |  | hide |
| 49 | HARE_PELT | hare pelt | Hide | 0.1 |  | hide |
| 50 | HART_HIDE | white hart's hide | Hide | 0.2 |  | hide |
| 51 | GARNET | garnet | Gem | 2.0 |  | gem |
| 52 | SAPPHIRE | sapphire | Gem | 2.6 |  | gem |
| 53 | EMERALD | emerald | Gem | 2.2 |  | gem |
| 54 | AMETHYST | amethyst | Gem | 2.0 |  | gem |
| 55 | GLASS | glass | Glass | 0.8 |  | glass |
| 56 | MEAT | meat | Food | 0.0 |  | food |
| 57 | ROOT_VEG | roots | Food | 0.0 |  | food |
| 58 | GRAIN | grain | Food | 0.0 |  | food |
| 59 | BERRY | berries | Food | 0.0 |  | food |
| 60 | BONEWOOD | bonewood | Wood | 0.9 |  | wood |
| 61 | MILKSTONE | milkstone | Stone | 1.0 | stone_block | milkstone |
| 62 | BONE_MOSS | bone moss | Soil | 0.5 |  | bone_moss |
| 63 | GABBRO | gabbro | Stone | 1.9 | stone_block | black_stone |
| 64 | GNEISS | gneiss | Stone | 1.7 | stone_block | dark_stone |
| 65 | ALDER | alder | Wood | 0.5 |  | wood |
| 66 | ASH | ash | Wood | 0.7 |  | wood |
| 67 | YEW | yew | Wood | 0.8 |  | wood |
| 68 | WILLOW | willow | Wood | 0.4 |  | wood |
| 69 | APPLEWOOD | applewood | Wood | 0.75 |  | wood |
| 70 | FLAX | linen | Fibre | 0.1 |  | fibre |
| 71 | NETTLE | nettle | Fibre | 0.1 |  | fibre |
| 72 | WOAD | woad-blue | Fibre | 0.1 |  | fibre |
| 73 | MADDER | madder-red | Fibre | 0.1 |  | fibre |
| 74 | WELD | weld-yellow | Fibre | 0.1 |  | fibre |

#### Enum words shown as they are

The inspect panel and arrival cards print traits and skills by their Rust names (e.g. "LightSleeper", "Construction 7"); roles in lower case; memories as "{MemKind} {subject} ({fond|sour|plain}, {strength}%)".

| enum | variants, in order |
|---|---|
| Role (society.rs) | Forager, Builder, Farmer, Cook, Miner, Hauler, Healer |
| WelcomeNorm (society.rs) | WhenFed, Open, Closed |
| Trait (mind/traits.rs) | Industrious, Easygoing, Sociable, Solitary, Curious, Cautious, Hearty, Gourmet, LightSleeper, Tidy, FearsTheDark |
| Skill (mind/skills.rs) | Foraging, Farming, Cooking, Construction, Mining, Crafting, Social, Hauling, Animals |
| Topic (past.rs) | Drink, Violence, Fire, Hunger, Strangers, Death, Trust, Kill, EatDead, Theft, CutLivingTree, Burial, OtherRaces, DeitySigns, DeepDigging, KeepingBeasts, Tradition, Family, Craftsmanship, Knowledge, Commerce, Nature, Peace, MartialProwess, Merriment, Tranquility, Hospitality |
| Formative (past.rs) | ParentDrank, ParentViolent, ParentDied, SiblingDied, KindElder, Famine, HouseFire, VillageFire, Raid, Fever, Flood, Apprenticed, Married, ChildBorn, ChildDied, Betrayed, SavedFromWater, LostInWoods, FoughtFire, Answered, LeftBehind |
| MemKind (mind/memory.rs) | Meal, Company, Rest, Work, Hardship, Discovery |
| Species (agents.rs) | Person, Deer, Boar, Wolf, Hare, Fox, Crow, Bear, Duck, Goat, Hart, Bat, Crawler, Burrower, Slime, Rats, Centipede, BlindCaveBear, CaveCroc |
| PlantKind (plants.rs) | Tree, Shrub, BerryBush, Reed, Grain, Root, Mushroom, Herbs, Fern, Vine, RootCrops, FloweringPlant, Wildflowers, Stump, FallenLog, FungusTree, BoneTree, Alder, Ash, Yew, Willow, CrabApple, Hazel, Bilberry, WildStrawberry, Bramble, WildGarlic, Chanterelle, Cattail, DeathCap, Hemlock, Nightshade, LilyOfTheValley, Nettle, Woad, Madder, Weld, Yarrow, Comfrey, Barley, Oats, Rye, Peas, Flax, Thistle |
| StructureKind (structures.rs) | Bed, Table, Chair, Stool, Chest, Shelf, Hearth, Workbench, Loom, Anvil, CookingPot, Barrel, Crate, Well, FencePost, Lamp, Stockpile, CarpenterBench, Smelter, Furnace, Kiln, Grave, Support, PortalStone, WardStone, Tent, Nest, Shrine, LeanTo, BarkShelter |

#### Name parts (`names.rs`)

People, valleys and communities are named from these syllables by seed, so any name on screen is made of them.

| array | parts |
|---|---|
| ONSETS | Ael Bran Cor Dael Eir Fen Gal Hal Ir Kel Lir Mor Nal Or Per Ros Sae Tor Ul Vel Wyn Yl |
| MIDS | a e i o u ae ei ou |
| CODAS | dric wen lin mar ric sa thi vane wick ya nor del sin gar la n |
| WORLD_A | Hearth Ash Fern Stone Mere Holt Wyn Thorn Elder Reed |
| WORLD_B | fall dale reach mere hollow moor bank fold wold cross |
| COMM_A | Oak Ash Mere Hearth Stone Fern Reed Thorn Elder Holt Birch Ridge |
| COMM_B | folk stead kin ford hollow croft bank wick side gate |

#### Every other string in the simulation

All remaining string literals in `crates/hf-sim/src` outside tests, panics and the tables above: death causes, fire causes, plan-failure reasons, caravan purposes and road stories, choices, search notes, save errors and so on. If a line on screen is in none of the tables above, search this one for its fixed words.

<details><summary>4820 strings (click to open)</summary>

| file:line | string |
|---|---|
| accounts.rs:65 | old age |
| accounts.rs:67 | starv |
| accounts.rs:69 | thirst |
| accounts.rs:71 | froze |
| accounts.rs:71 | cold |
| accounts.rs:73 | poison |
| accounts.rs:75 | fever |
| accounts.rs:75 | sick |
| accounts.rs:75 | fester |
| accounts.rs:77 | bled |
| accounts.rs:77 | wound |
| accounts.rs:77 | killed by |
| accounts.rs:79 | torn |
| accounts.rs:79 | beast |
| accounts.rs:81 | drown |
| accounts.rs:83 | fallen rock |
| accounts.rs:85 | fell |
| accounts.rs:87 | lost |
| accounts.rs:124 | {who} died of a sickness |
| accounts.rs:125 | {who} died of something they ate |
| accounts.rs:126 | {who} starved |
| accounts.rs:127 | {who} died of thirst |
| accounts.rs:128 | {who} froze |
| accounts.rs:129 | {who} died of their wounds |
| accounts.rs:130 | a beast killed {who} |
| accounts.rs:131 | {who} fell to their death |
| accounts.rs:132 | {who} drowned |
| accounts.rs:133 | the rock came down on {who} |
| accounts.rs:134 | {who} was lost |
| accounts.rs:135 | {who} died old |
| accounts.rs:136 | {who} died: {c} |
| accounts.rs:137 | {who} was cursed |
| accounts.rs:138 | someone killed {who} |
| accounts.rs:139 | something took {who} |
| accounts.rs:140 | {who} was put in the ground here, nobody can say how |
| accounts.rs:222 | who gathered the region's food |
| accounts.rs:223 | who tended the fields |
| accounts.rs:224 | who fed the table |
| accounts.rs:225 | who raised the walls |
| accounts.rs:226 | who dug the stone |
| accounts.rs:227 | who made things last |
| accounts.rs:228 | who kept the people together |
| accounts.rs:229 | who carried the load |
| accounts.rs:230 | who minded the animals |
| accounts.rs:241 | someone |
| accounts.rs:615 | accounts.on_talk |
| accounts.rs:631 | accounts.on_talk.2 |
| accounts.rs:691 | {}, {phrase} |
| accounts.rs:998 | accounts.unsettled |
| accounts.rs:1066 | someone |
| accounts.rs:1105 | someone |
| accounts.rs:1107 | saw it |
| accounts.rs:1108 | told by {} |
| accounts.rs:1109 | told |
| accounts.rs:1110 | read from a grave |
| accounts.rs:1112 | {} ({how}) |
| accounts.rs:1116 | dug the grave |
| accounts.rs:1117 | saw the burial |
| accounts.rs:1118 | read the marker |
| accounts.rs:1121 | told by {}; first known by one who {first} |
| accounts.rs:1124 | {} lies at {} ({how}) |
| accounts.rs:1141 | The grave of {who}, day {}. The record: {cause}. |
| accounts.rs:1149 | someone |
| accounts.rs:1159 | {} and {} more |
| accounts.rs:1163 |  Said: {words} ({by}). |
| agents.rs:157 | crate::mind::leisure::Leisure::is_default |
| agents.rs:197 | crate::experience::Experience::is_empty |
| agents.rs:202 | crate::cooperation::Cooperation::is_empty |
| agents.rs:669 | fur |
| agents.rs:670 | feathers |
| agents.rs:671 | scales |
| aims.rs:55 | own_bed |
| aims.rs:56 | win |
| aims.rs:57 | get_even |
| aims.rs:58 | make_fine |
| aims.rs:59 | secure_food |
| aims.rs:60 | belong |
| aims.rs:61 | care_for |
| aims.rs:62 | reconcile |
| aims.rs:63 | train |
| aims.rs:64 | master |
| aims.rs:65 | finish |
| aims.rs:66 | understand |
| aims.rs:67 | near_family |
| aims.rs:68 | household |
| aims.rs:69 | gathering_place |
| aims.rs:70 | revisit |
| aims.rs:71 | carve |
| aims.rs:72 | earn_role |
| aims.rs:87 | active |
| aims.rs:88 | met |
| aims.rs:89 | expired |
| aims.rs:439 | {} nights on the ground |
| aims.rs:466 | aims.form |
| aims.rs:476 | a wrong they have not forgiven |
| aims.rs:503 | aims.form.2 |
| aims.rs:513 | they think the world of them |
| aims.rs:525 | aims.form.3 |
| aims.rs:532 | they are good at it |
| aims.rs:570 | they saw that their child needed care |
| aims.rs:581 | they agreed to teach a lesson |
| aims.rs:588 | less than a day of food in store |
| aims.rs:601 | they had fallen out with someone familiar |
| aims.rs:607 | they were lonely |
| aims.rs:627 | they had seen a piece of unfamiliar craft |
| aims.rs:649 | unfinished work nearby had stood for a day |
| aims.rs:667 | practice had given them a grounding in the work |
| aims.rs:686 | they wanted to sleep near their partner |
| aims.rs:694 | they wanted their own place under a roof |
| aims.rs:711 | there was no hearth at home to gather round |
| aims.rs:723 | a wall was waiting to be carved |
| aims.rs:730 | they had begun to contribute regularly |
| aims.rs:747 | they remembered the camp they left |
| aims.rs:760 | someone |
| aims.rs:763 | a bed of their own |
| aims.rs:764 | to win {} |
| aims.rs:765 | to get even with {} |
| aims.rs:766 | to make something fine ({s:?}) |
| aims.rs:767 | two days of food in store |
| aims.rs:768 | to make a friend |
| aims.rs:769 | to look after {} |
| aims.rs:770 | to make peace with {} |
| aims.rs:771 | to pass on a craft |
| aims.rs:772 | to become proficient in {s:?} |
| aims.rs:773 | to finish work #{} |
| aims.rs:783 | studying the {} |
| aims.rs:785 | studying an unfamiliar object |
| aims.rs:788 | a sleeping place near family at {at} |
| aims.rs:789 | a place of their own under a roof |
| aims.rs:790 | a hearth where people can gather |
| aims.rs:791 | to revisit their former camp at {at} |
| aims.rs:792 | to carve something beautiful |
| aims.rs:793 | to earn a role in the community |
| aquifer.rs:240 | left a cut alone |
| aquifer.rs:241 | the stone was damp, with water close behind it |
| archives.rs:30 | bound book |
| archives.rs:31 | clay tablet |
| archives.rs:32 | memory crystal |
| archives.rs:33 | machine archive |
| archives.rs:91 | {} on {} · {} |
| archives.rs:99 | {} successful trials in {} attempts. {} |
| archives.rs:103 | Several steps are missing. |
| archives.rs:105 | The notes assume prior training. |
| archives.rs:107 | The steps are carefully illustrated. |
| archives.rs:118 | archive |
| archives.rs:130 | {origin}. {} |
| archives.rs:251 | a failed crossing |
| archives.rs:254 | infrastructure exhausted its resources |
| archives.rs:256 | a succession of failed harvests |
| archives.rs:259 | earthquake |
| archives.rs:326 | From the archives of {} |
| archives.rs:432 | the settlement |
| archives.rs:433 | {} of {site} |
| archives.rs:469 | paused at a warning seal |
| archives.rs:470 | the crystal answered from within |
| archives.rs:475 | The Echo of {} |
| archives.rs:494 | released {name} |
| archives.rs:496 | finished deciphering a sealed crystal without understanding the crossing |
| archives.rs:580 | tablet |
| archives.rs:584 | Recorded from personal practice |
| archives.rs:591 | inscribed {} |
| archives.rs:592 | wanted to preserve {} successful trials |
| archives.rs:607 | [b]Earlier ages[/b]   ·   {} years   ·   {} recorded works /  /  |
| archives.rs:612 | work: |
| archives.rs:618 | [b]{}[/b] / {} / {} |
| archives.rs:623 | {} · {} years before arrival |
| archives.rs:627 | Written since arrival |
| archives.rs:630 | Based on [url=work:{k}]{}[/url] |
| archives.rs:633 | The seal is open. |
| archives.rs:635 | The author left a warning seal. |
| archives.rs:641 | The observer can read this history. Inhabitants must find and study each surviving copy. /  / [b]Local collection[/b] /  |
| archives.rs:645 | survives |
| archives.rs:647 | lost |
| archives.rs:649 | [url=work:{k}]{}[/url] · {state} |
| archives.rs:651 |  / [b]Earlier societies[/b]   ·   years before arrival /  |
| archives.rs:653 | archives: |
| archives.rs:661 | {year} · {cause} |
| archives.rs:662 | survived into the annual record |
| archives.rs:665 | [b]{}[/b] · region {} · {} to {end} / Science {} · Arcana {} · {} setbacks |
| archives.rs:670 | [url=archives:{}]More societies[/url] |
| arcs.rs:31 | strangers camped near |
| arcs.rs:32 | fever in the houses |
| arcs.rs:33 | a hard cold |
| arcs.rs:34 | hunger |
| arcs.rs:35 | fire |
| arcs.rs:36 | people hurt |
| arcs.rs:41 | strangers |
| arcs.rs:42 | fever |
| arcs.rs:43 | cold |
| arcs.rs:44 | hunger |
| arcs.rs:45 | fire |
| arcs.rs:46 | wounds |
| arcs.rs:334 | the strangers took from the stores |
| arcs.rs:336 | the sick cannot work |
| arcs.rs:337 | nothing grows in the cold |
| arcs.rs:338 | people are weak from hunger |
| arcs.rs:339 | the cold gets into everyone |
| arcs.rs:340 | wounds went bad |
| arcs.rs:342 | there has been fighting |
| arcs.rs:345 | the fire caught people |
| arcs.rs:362 | Hard times, day {days}: {}. |
| body.rs:60 | skin |
| body.rs:61 | to the muscle |
| body.rs:62 | to the bone |
| body.rs:63 | deep inside |
| body.rs:107 | dressed |
| body.rs:108 | stitched |
| body.rs:109 | splinted |
| body.rs:110 | salved |
| body.rs:204 | a wound gone bad |
| body.rs:205 | the winter cough |
| body.rs:206 | a fever |
| body.rs:207 | the flux |
| body.rs:208 | the wasting |
| body.rs:209 | beast fever |
| body.rs:210 | a poisoning |
| body.rs:320 | scattered |
| body.rs:321 | broken up |
| body.rs:322 | cut to pieces |
| body.rs:329 | {} of its {} left |
| body.rs:331 | {}% of its mass |
| body.rs:333 | {} of {} segments |
| body.rs:574 | , infected |
| body.rs:586 | blood {}% |
| body.rs:593 | {} set crooked |
| body.rs:594 | {} lost |
| body.rs:596 | {} replaced by {what} |
| body.rs:605 | {} scar{} |
| body.rs:607 | s |
| body.rs:615 | sound |
| building.rs:235 | lean-to struck |
| building.rs:274 | with nothing left to hold it |
| building.rs:276 | under the weight of the snow |
| building.rs:342 | building.step_roofs |
| building.rs:360 | when the roof came down |
| building.rs:376 | roof fell |
| building.rs:530 | upper floor fell |
| building.rs:556 | when the upper room came down |
| building.rs:568 | when its lower support gave way |
| building.rs:645 | stone |
| building.rs:645 | timber |
| building.rs:647 | An |
| building.rs:652 | {a} {built} house |
| building.rs:653 | {a} {built} house with thatch |
| building.rs:654 | {a} {built} house with shingles |
| building.rs:657 | {kind} going up: walls {walls} of {edges}. |
| building.rs:661 | {kind}: walls up, roof {} of {}. |
| building.rs:670 | {kind}, roofed. Snow on it {:.0} hours; its weakest part bears about {:.0}. |
| building.rs:674 | {kind}, roofed. |
| cascade.rs:139 | {n} {} |
| cascade.rs:141 |  and  |
| cascade.rs:221 | drenched |
| cascade.rs:271 | roof |
| cascade.rs:360 | spoiled by the rain |
| cascade.rs:481 | cascade.bite |
| cascade.rs:498 | bitten by vermin |
| channels.rs:286 | the water runs {n} paces to the field |
| channels.rs:309 | the way was built over before the ditch was cut |
| channels.rs:361 | finished the channel |
| channels.rs:363 | gave up on the channel |
| check.rs:83 | points |
| check.rs:92 | f32 |
| check.rs:104 | f64 |
| check.rs:123 | gen_bool |
| check.rs:128 | t |
| check.rs:128 | check |
| check.rs:128 | tick |
| check.rs:128 | site |
| check.rs:128 | agent |
| check.rs:129 | mode |
| check.rs:129 | difficulty |
| check.rs:129 | modifiers |
| check.rs:129 | roll |
| check.rs:130 | raw_u64 |
| check.rs:130 | passed |
| check.rs:130 | margin |
| conditions.rs:49 | unrested |
| conditions.rs:50 | the Beast-hunger |
| conditions.rs:51 | the Thirst |
| conditions.rs:52 | the Stone-sleep |
| conditions.rs:53 | the true-dream |
| conditions.rs:232 | their death is carved, and remembered |
| conditions.rs:313 | {} gave them their rite |
| conditions.rs:361 | stone-sleep |
| conditions.rs:370 | the stone that was {name} |
| conditions.rs:371 | {name}, who touched the underworld's rock in {} |
| conditions.rs:379 | turned to stone, since they touched the underworld's rock in {} |
| conditions.rs:482 | for eating of their own dead, which their people hold abhorrent, by {d}'s will |
| conditions.rs:515 | burned by the sun |
| conditions.rs:582 | torn apart in the night |
| conditions.rs:585 | they were gone on the night of the full moon |
| conditions.rs:598 | a sleeper woke weak, with two small wounds |
| conditions.rs:630 | conditions.marked |
| conditions.rs:641 | for sleeping within the thin place's reach |
| conditions.rs:682 | {} walking, unrested |
| conditions.rs:683 | the stone that should not be |
| conditions.rs:702 | they cry out in their sleep of things no one told them |
| conditions.rs:747 | bitten in the night |
| conditions.rs:753 | conditions.bite |
| cooperation.rs:86 | occupied elsewhere |
| cooperation.rs:87 | more pressing needs |
| cooperation.rs:88 | another promise to keep |
| cooperation.rs:89 | the cost outweighed the benefit |
| cooperation.rs:90 | did not trust the other person |
| cooperation.rs:91 | unwilling to study together |
| cooperation.rs:418 | conversation unavailable |
| cooperation.rs:424 | conversation interrupted |
| cooperation.rs:457 | conversation declined |
| cooperation.rs:668 | promised to teach {} to {name} |
| cooperation.rs:670 | the only local practitioner of a craft in use |
| cooperation.rs:672 | agreed to a lesson together |
| cooperation.rs:695 | taught by {} |
| cooperation.rs:775 | watching it as a child |
| cooperation.rs:777 | an earlier lesson |
| cooperation.rs:780 | {} passed {} on to {} after {source}. |
| cooperation.rs:875 | apologised to {} |
| cooperation.rs:877 | regretted quarrelling after seeing {} was {} |
| cooperation.rs:992 | introduced {} to {} |
| cooperation.rs:993 | learned {} from {} |
| cooperation.rs:1207 | promised to bring food to {} |
| cooperation.rs:1208 | asked for help and remembered a place to gather |
| cooperation.rs:1275 | someone |
| cooperation.rs:1279 | Promised {other} a lesson in {} |
| cooperation.rs:1280 | {other} promised a lesson in {} |
| cooperation.rs:1281 | Promised to bring food to {other} |
| cooperation.rs:1282 | {other} promised to bring food |
| cooperation.rs:1285 | {action} · due day {} |
| cooperation.rs:1298 | missed encounter |
| cooperation.rs:1300 | Waiting {delay} min before approaching {} again ({reason}) |
| cooperation.rs:1313 | a lesson in {} |
| cooperation.rs:1314 | food |
| cooperation.rs:1317 | Remembers {} for {help} on day {} · inclined to help in return |
| cooperation.rs:1325 | Declined {other}’s request ({}) |
| cooperation.rs:1326 | {other} declined ({}) |
| cooperation.rs:1327 | Taught {} to {other} |
| cooperation.rs:1328 | Learned {} from {other} |
| cooperation.rs:1330 | Lesson with {other} in {} lapsed |
| cooperation.rs:1332 | Food arrangement with {other} ended |
| cooperation.rs:1334 | Lesson with {other} in {} no longer needed |
| cooperation.rs:1337 | Food arrangement with {other} no longer needed |
| cooperation.rs:1339 | {other} accepted an apology |
| cooperation.rs:1340 | {other} declined an apology |
| cooperation.rs:1341 | Accepted an apology from {other} |
| cooperation.rs:1342 | Declined an apology from {other} |
| cooperation.rs:1344 | Introduced {other} to {} for {} |
| cooperation.rs:1347 | Met {other} through {} for {} |
| cooperation.rs:1349 | Lent record {} to {other} and got it back |
| cooperation.rs:1351 | Studied and returned record {} to {other} |
| cooperation.rs:1353 | Shared food with {other} |
| cooperation.rs:1354 | Received food from {other} |
| cooperation.rs:1357 | Day {} · {what} |
| creatures.rs:176 | snared |
| creatures.rs:473 | the White Hart |
| creatures.rs:501 | trophy |
| creatures.rs:507 | the White Hart's hide |
| creatures.rs:509 | {name}'s pelt |
| creatures.rs:512 | taken from the White Hart, brought down by {hname} |
| creatures.rs:515 | taken from {name}, who had hurt {hurt} {}, by {hname} |
| creatures.rs:516 | person |
| creatures.rs:516 | people |
| creatures.rs:519 | taken from {name} by {hname} |
| creatures.rs:650 | eaten by a beast in the stores |
| crossing.rs:299 | followed a lead about the missing |
| crossing.rs:300 | someone had been seen that way |
| crossing.rs:304 | went looking for the others |
| crossing.rs:305 | there was still no answer for {left} of the missing |
| crossing.rs:323 | The Missing Seven  ·  {answered} of {} accounted for |
| crossing.rs:327 |   ·  {} is searching |
| crossing.rs:334 |  / [b]{}[/b] / Ten stepped through together. Only three arrived at the stone. /  |
| crossing.rs:343 | All three learned what became of the seven. Their lives in the region continue. /  |
| crossing.rs:348 | a companion |
| crossing.rs:354 | died |
| crossing.rs:356 | away |
| crossing.rs:358 | knows all seven accounts |
| crossing.rs:360 | searching |
| crossing.rs:362 | still seeking answers |
| crossing.rs:366 |  / [b]{}[/b]  ·  {state}  ·  {} accounts |
| crossing.rs:371 | Search walks begun  ·  {} |
| crossing.rs:378 | was seen alive |
| crossing.rs:380 | had died |
| crossing.rs:384 | firsthand |
| crossing.rs:388 | from {} on day {learned} |
| crossing.rs:391 | from {} on day {learned}, first seen by {} |
| crossing.rs:397 | {} {fate}  ·  day {day}  ·  {source} |
| crossing.rs:409 | Unverified leads  ·  {leads} |
| culture.rs:114 | oak |
| culture.rs:115 | birch |
| culture.rs:116 | pine |
| culture.rs:117 | fungus wood |
| culture.rs:118 | timber |
| debuglog.rs:182 | t |
| debuglog.rs:182 | header |
| debuglog.rs:183 | format |
| debuglog.rs:184 | seed |
| debuglog.rs:185 | commit |
| debuglog.rs:186 | game_version |
| debuglog.rs:187 | world |
| debuglog.rs:188 | region |
| debuglog.rs:189 | history_years |
| debuglog.rs:190 | realm_years |
| debuglog.rs:191 | start_tick |
| debuglog.rs:192 | decision_policy |
| debuglog.rs:193 | settings |
| debuglog.rs:194 | command_line |
| debuglog.rs:207 | capture |
| debuglog.rs:208 | decision |
| debuglog.rs:209 | path |
| debuglog.rs:210 | plan_failure |
| debuglog.rs:211 | abandonment |
| debuglog.rs:212 | work |
| debuglog.rs:213 | check |
| debuglog.rs:214 | day |
| debuglog.rs:216 | replay_verified |
| debuglog.rs:252 |  /  |
| debuglog.rs:285 | no eligible choice |
| debuglog.rs:287 | selected a close alternative |
| debuglog.rs:289 | highest score among the available options |
| debuglog.rs:295 | goal |
| debuglog.rs:295 | score |
| debuglog.rs:295 | available |
| debuglog.rs:297 | evidence |
| debuglog.rs:303 | t |
| debuglog.rs:303 | decide |
| debuglog.rs:303 | tick |
| debuglog.rs:303 | agent |
| debuglog.rs:303 | chose |
| debuglog.rs:304 | why |
| debuglog.rs:304 | margin |
| debuglog.rs:304 | options |
| debuglog.rs:332 | t |
| debuglog.rs:332 | work |
| debuglog.rs:332 | tick |
| debuglog.rs:332 | agent |
| debuglog.rs:333 | order |
| debuglog.rs:333 | state |
| debuglog.rs:333 | reason |
| debuglog.rs:348 | t |
| debuglog.rs:348 | path_attempt |
| debuglog.rs:348 | tick |
| debuglog.rs:348 | agent |
| debuglog.rs:349 | from |
| debuglog.rs:349 | to |
| debuglog.rs:349 | outcome |
| debuglog.rs:356 | t |
| debuglog.rs:356 | abandoned |
| debuglog.rs:356 | tick |
| debuglog.rs:356 | agent |
| debuglog.rs:356 | activity |
| debuglog.rs:356 | reason |
| debuglog.rs:382 | {goal}/{reason} |
| debuglog.rs:384 | t |
| debuglog.rs:384 | plan_failed |
| debuglog.rs:384 | tick |
| debuglog.rs:384 | agent |
| debuglog.rs:384 | goal |
| debuglog.rs:384 | reason |
| debuglog.rs:396 | t |
| debuglog.rs:396 | day |
| debuglog.rs:396 | day |
| debuglog.rs:396 | tick |
| debuglog.rs:397 | people |
| debuglog.rs:398 | plans_made |
| debuglog.rs:398 | plans_failed |
| debuglog.rs:398 | plans_abandoned |
| debuglog.rs:399 | need_crossings |
| debuglog.rs:399 | starving |
| debuglog.rs:399 | parched |
| debuglog.rs:399 | exhausted |
| debuglog.rs:400 | failed_by_reason |
| debuglog.rs:401 | abandoned_by_reason |
| deep.rs:173 | the year the portal opened |
| deep.rs:174 | the year before the portal |
| deep.rs:175 | {n} years before the portal |
| deep.rs:182 | Ash |
| deep.rs:182 | Old |
| deep.rs:182 | Low |
| deep.rs:182 | High |
| deep.rs:182 | Wether |
| deep.rs:182 | Barrow |
| deep.rs:182 | Mill |
| deep.rs:182 | Cold |
| deep.rs:182 | Whin |
| deep.rs:182 | Hob |
| deep.rs:182 | Bram |
| deep.rs:183 | Sedge |
| deep.rs:186 | ton |
| deep.rs:186 | ley |
| deep.rs:186 | by |
| deep.rs:186 | thorpe |
| deep.rs:186 | stow |
| deep.rs:186 | worth |
| deep.rs:186 | hythe |
| deep.rs:186 | combe |
| deep.rs:186 | wick |
| deep.rs:186 | field |
| deep.rs:199 | smith |
| deep.rs:200 | carpenter |
| deep.rs:201 | weaver |
| deep.rs:202 | herb-wife |
| deep.rs:203 | potter |
| deep.rs:246 | valley person |
| deep.rs:250 | valley hamlet |
| deep.rs:307 | smith |
| deep.rs:307 | carpenter |
| deep.rs:307 | potter |
| deep.rs:307 | weaver |
| deep.rs:341 | {an} and {bn} |
| deep.rs:375 | famine |
| deep.rs:375 | A famine winter at {name}. |
| deep.rs:377 | fever |
| deep.rs:377 | Fever went through {name}. |
| deep.rs:379 | fire |
| deep.rs:379 | {name} burned. |
| deep.rs:382 | raid |
| deep.rs:382 | Hungry people from {n} raided {name}. |
| deep.rs:390 | famine |
| deep.rs:391 | fever |
| deep.rs:392 | fire |
| deep.rs:401 | famine |
| deep.rs:403 | fire |
| deep.rs:404 | fever |
| deep.rs:464 | old age |
| deep.rs:467 | famine |
| deep.rs:468 | fever |
| deep.rs:469 | fire |
| deep.rs:474 | famine |
| deep.rs:474 | hunger |
| deep.rs:475 | fever |
| deep.rs:475 | fever |
| deep.rs:476 | fire |
| deep.rs:476 | the fire |
| deep.rs:477 | the raid |
| deep.rs:501 | smith |
| deep.rs:501 | carpenter |
| deep.rs:501 | potter |
| deep.rs:501 | weaver |
| deep.rs:501 | herb-wife |
| deep.rs:513 | fire |
| deep.rs:520 | the last of them went to {n} |
| deep.rs:522 | it was not rebuilt after the fire |
| deep.rs:525 | famine |
| deep.rs:525 | it emptied in the famine |
| deep.rs:526 | fever |
| deep.rs:526 | the fever left too few to keep it |
| deep.rs:527 | the young left and the old died |
| deep.rs:547 | the last of them went to {n} |
| deep.rs:548 | the young left and the old died |
| deep.rs:692 | the raid |
| deep.rs:761 | smith |
| deep.rs:762 | carpenter |
| deep.rs:763 | weaver |
| deep.rs:773 | history |
| deep.rs:783 | {}, the {} of {} |
| deep.rs:790 | someone of {} |
| deep.rs:800 | left at {} when {} ({}) |
| deep.rs:818 | history |
| deep.rs:824 | {}, the {} of {} |
| deep.rs:831 | left at {} when {} ({}) |
| deep.rs:898 | {}, the {c} of {} |
| deep.rs:899 | {} of {} |
| deep.rs:902 | old age |
| deep.rs:902 | who died old |
| deep.rs:903 | who died of {c} |
| deep.rs:905 | The grave of {who}, {how}, {}. |
| deep.rs:913 | The well the people of {} dug, {}. |
| deep.rs:929 |  They built on the older ruins of {}. |
| deep.rs:932 | The ruins of {}: founded {}; {} {}.{before} |
| deity.rs:53 | plenty |
| deity.rs:54 | a hard stretch |
| deity.rs:55 | a killing |
| deity.rs:56 | a long quiet |
| deity.rs:57 | hunger |
| deity.rs:58 | full stores |
| deity.rs:82 | the harvest |
| deity.rs:83 | the cold |
| deity.rs:84 | dry storms |
| deity.rs:85 | sickness |
| deity.rs:86 | the herds |
| deity.rs:87 | the wolves |
| deity.rs:151 | Aun |
| deity.rs:152 | who keeps the balance |
| deity.rs:156 | Hask |
| deity.rs:157 | who tests the strong |
| deity.rs:161 | Mirre |
| deity.rs:162 | who is amused |
| deity.rs:172 | Notices a place grown fat, or one stuck in a long hard stretch, and leans its harvest the other way. Valleys under Aun even out over the years. |
| deity.rs:176 | Notices whoever is doing well, a place well peopled or long untroubled, and answers with dry storms and fever. The strong are tested; the broken are let be. |
| deity.rs:180 | Notices a place where nothing has happened for too long, and leans on whatever would be interesting, kind or cruel. |
| deity.rs:221 | old age |
| deity.rs:221 | starvation |
| deity.rs:221 | thirst |
| deity.rs:221 | poisoning |
| deity.rs:221 | froze |
| deity.rs:222 | fever |
| deity.rs:226 | drowned |
| deity.rs:396 | for the killing of {dead}, by {}'s will |
| deity.rs:428 | the region |
| deity.rs:435 | a far place |
| delving.rs:67 | iron and copper for the smelter |
| delving.rs:68 | tin to make bronze |
| delving.rs:69 | silver or gold to set a gem in |
| delving.rs:70 | harder stone for their walls |
| delving.rs:71 | the gems and gold of the deep |
| delving.rs:72 | water |
| development.rs:26 | Strength |
| development.rs:26 | Dexterity |
| development.rs:26 | Reasoning |
| development.rs:75 | {name} after {s:?} practice ({price} SP) |
| development.rs:79 | Life level {}.{} · {}/{} XP to next point · {} SP saved |
| development.rs:87 |  / Last investment · {} |
| development.rs:92 |  / {name} +{:.2} · {:.0}% conditioning |
| development.rs:102 |  / {s:?} +{:.1} · {:.0}% readiness |
| duties.rs:242 | {} ({} hours lately) |
| duties.rs:253 | building |
| duties.rs:254 | farming |
| duties.rs:255 | cooking |
| duties.rs:256 | mining |
| duties.rs:257 | hauling |
| duties.rs:258 | tending the hurt |
| duties.rs:259 | foraging |
| ecology.rs:97 | starved, the grazing gone |
| ecology.rs:99 | starved, the game gone |
| ecology.rs:120 | ecology.starves |
| ecology.rs:262 | ecology.clearing |
| ecology.rs:354 | ecology.predator_arrives |
| economy.rs:20 | +{cause} |
| economy.rs:24 | -{cause} |
| engine.rs:27 | steady |
| engine.rs:27 | aun |
| engine.rs:28 | relentless |
| engine.rs:28 | hask |
| engine.rs:29 | whimsical |
| engine.rs:29 | mirre |
| engine.rs:31 | no deity {other:?}: choose Aun (steady), Hask (relentless) or Mirre (whimsical) |
| engrave.rs:266 | the way of {}, as {} did it |
| engrave.rs:303 | Carved by {} in {when}: {} |
| expedition.rs:178 | Greywater |
| expedition.rs:179 | Tollmoor |
| expedition.rs:180 | Hollin's Rest |
| expedition.rs:181 | Brackenford |
| expedition.rs:182 | Saltmere |
| expedition.rs:183 | Oldstone |
| expedition.rs:184 | Fennwick |
| expedition.rs:185 | Thornhallow |
| expedition.rs:186 | Redcroft |
| expedition.rs:187 | Mirewell |
| expedition.rs:335 | forest |
| expedition.rs:336 | the forest |
| expedition.rs:341 | lake |
| expedition.rs:342 | the lake |
| expedition.rs:454 | robbed on the road |
| expedition.rs:455 | waylaid |
| expedition.rs:456 | a fall on bad ground |
| expedition.rs:457 | lost the way in fog |
| expedition.rs:458 | was lost on the road |
| expedition.rs:459 | found wild berries |
| expedition.rs:460 | gathered |
| expedition.rs:461 | found the road again |
| expedition.rs:462 | nothing more was heard |
| experience.rs:35 | could not reach |
| experience.rs:36 | found no food at |
| experience.rs:37 | could not drink at |
| experience.rs:38 | gathered food at |
| experience.rs:39 | drank at |
| experience.rs:40 | finished work at |
| experience.rs:41 | mistook a plant for food at |
| experience.rs:592 | Day {} · {} {} ({} consecutive) |
| experience.rs:609 | Day {} · {:?} near {} on {} separate days{} |
| experience.rs:614 |  or more |
| experience.rs:620 | water |
| experience.rs:620 | food |
| experience.rs:621 | someone |
| experience.rs:623 | Day {} · used {by}’s advice about {what} |
| experience.rs:648 | leave the cry alone |
| experience.rs:649 | check the report |
| experience.rs:650 | look toward the cry out of curiosity |
| experience.rs:651 | check whether someone needs help |
| faith.rs:143 | has seen our hard days and is easing them |
| faith.rs:144 | thinks we have more than our share |
| faith.rs:145 | has turned cold to us for the killing |
| faith.rs:146 | has seen how well we do and means to test us |
| faith.rs:147 | has let us be, now that we are low |
| faith.rs:148 | has cursed the killing and those who allow it |
| faith.rs:149 | is playing with us, and kindly this time |
| faith.rs:150 | is bored with us and means to stir things |
| faith.rs:151 | is pleased with us |
| faith.rs:152 | is displeased with us |
| faith.rs:154 | {name} {s} |
| families.rs:124 | screeling |
| families.rs:159 | clan |
| families.rs:159 | band |
| families.rs:198 | Infant · dependent on care |
| families.rs:199 | Child · learns by watching |
| families.rs:200 | Older child · learning through practice |
| families.rs:213 | Incubating a clutch |
| families.rs:215 | Pregnant |
| families.rs:217 | Expecting family |
| families.rs:220 |  / {state} · due in {} days |
| families.rs:226 |  / {} |
| fate.rs:13 | thriving |
| fate.rs:13 | struggling |
| fate.rs:13 | failing |
| fate.rs:13 | collapsed |
| fate.rs:52 | ed |
| fate.rs:52 | froze |
| fate.rs:52 | fell |
| fate.rs:52 | slipped |
| fate.rs:53 | {n} {c} |
| fate.rs:55 | {n} of {c} |
| fate.rs:102 | {n} left of {} |
| fate.rs:104 | {n} left of {} |
| fate.rs:106 | almost nothing left to eat |
| fate.rs:108 | little in store |
| fate.rs:110 | fed and holding |
| fate.rs:133 | #last |
| fate.rs:134 | #last |
| feuds.rs:209 | to make amends |
| feuds.rs:216 | a reckoning: each side has made amends to the other |
| feuds.rs:238 | feuds.judged |
| feuds.rs:245 | settled by the judgement of |
| feuds.rs:299 | a marriage between the two families |
| feuds.rs:357 | nobody of one side is left in the region |
| feuds.rs:361 | five years without a new grievance, and let go |
| fish.rs:219 | drowned through the ice |
| fish.rs:228 | fish |
| flight_recorder.rs:47 | survey.jsonl |
| flight_recorder.rs:66 | {v} /  |
| flight_recorder.rs:68 | summary budget exhausted |
| flight_recorder.rs:88 | t |
| flight_recorder.rs:88 | evicted |
| flight_recorder.rs:88 | from_tick |
| flight_recorder.rs:88 | through_tick |
| flight_recorder.rs:93 | trace-{:010}.jsonl |
| flight_recorder.rs:127 | t |
| flight_recorder.rs:127 | trace_incomplete |
| flight_recorder.rs:127 | from_tick |
| flight_recorder.rs:143 | t |
| flight_recorder.rs:144 | header |
| flight_recorder.rs:144 | day |
| flight_recorder.rs:152 | seq |
| flight_recorder.rs:153 | {value} /  |
| flight_recorder.rs:158 | trace record exceeds segment budget |
| flight_recorder.rs:186 | t |
| flight_recorder.rs:186 | closed |
| flight_recorder.rs:186 | last_observed_tick |
| flight_recorder.rs:186 | raw_incomplete_from |
| flight_recorder.rs:187 | raw_retained_first_seq |
| flight_recorder.rs:188 | raw_next_seq |
| floods.rs:72 | the stream |
| floods.rs:73 | the lake |
| floods.rs:74 | the pond |
| floods.rs:95 | fresh |
| floods.rs:96 | salt |
| floods.rs:97 | brackish |
| floods.rs:728 | carried off by the flood |
| heresy.rs:117 | lost the one who led them |
| heresy.rs:119 | took the keeping |
| heresy.rs:157 | came back to the keeper |
| heresy.rs:182 | they held the signs apart from the keeper |
| initiative.rs:424 | short of planks, with a dressed block to hand |
| initiative.rs:431 | short of blocks, with timber to hand |
| initiative.rs:438 | short of floorboards, with stone to hand |
| initiative.rs:445 | short of paving blocks, with a plank to hand |
| initiative.rs:454 | no thatch to finish the roof, but enough planks for shingles |
| initiative.rs:545 | after repeated setbacks left the project waiting for supplies |
| initiative.rs:569 | because carpentry was needed and no free bench was known |
| initiative.rs:620 | still damp after sleeping rough, to have cover ready for another night |
| initiative.rs:622 | to strip bark from spare poles for a roof with no hides to hand |
| initiative.rs:624 | to get out of the rain with no dry place in sight |
| initiative.rs:638 | after wanting a sleeping place of their own |
| initiative.rs:663 | after sleeping rough with only enough hides for a tent |
| initiative.rs:679 | after seeing what the building site still lacked |
| initiative.rs:697 | to practice making a fine piece |
| initiative.rs:713 | to give the community a place to gather |
| initiative.rs:728 | after noticing food going off here |
| initiative.rs:784 | changed the materials for the {} |
| initiative.rs:796 | proposed work on {} |
| intent.rs:405 |  · {name} |
| intent.rs:408 |  #{id} |
| intent.rs:411 | {text} at {} |
| intent.rs:415 | {} · estimated {} min · risk {:.0}% |
| intent.rs:421 | Pursuing {} |
| intent.rs:427 | Put aside · {} · {} setbacks |
| intent.rs:436 | Day {} {:02}:{:02} · {:?} · {} |
| items.rs:175 | log |
| items.rs:176 | berry |
| items.rs:177 | root |
| items.rs:178 | meal |
| items.rs:179 | tool |
| items.rs:180 | hide |
| items.rs:181 | plank |
| items.rs:182 | copper bar |
| items.rs:183 | iron bar |
| items.rs:184 | poultice |
| items.rs:185 | saw |
| items.rs:186 | hammer |
| items.rs:187 | sledgehammer |
| items.rs:188 | chisel |
| items.rs:189 | needle |
| items.rs:190 | bucket |
| items.rs:191 | torch |
| items.rs:192 | record |
| items.rs:193 | rough gem |
| items.rs:194 | bar |
| items.rs:195 | weapon |
| items.rs:196 | pot |
| items.rs:197 | ring |
| items.rs:198 | figure |
| items.rs:199 | door |
| items.rs:200 | bed frame |
| items.rs:201 | table |
| items.rs:202 | stool |
| items.rs:203 | chest |
| items.rs:357 | {mat}s |
| items.rs:365 | {mat} blocks |
| items.rs:366 | {mat}s |
| items.rs:367 | {mat} spears |
| items.rs:368 | {mat} armour |
| items.rs:369 | glass bottles |
| items.rs:370 | {mat} pots |
| items.rs:371 | {mat} rings |
| items.rs:372 | {mat} figures |
| items.rs:373 | {mat} leather |
| items.rs:376 | meals of stew |
| items.rs:377 | meals of mashed roots |
| items.rs:378 | meals of porridge |
| items.rs:379 | meals of berry cake |
| items.rs:382 | {mat} {} |
| items.rs:405 | Lying here: {} |
| journeys.rs:22 | to see it for themselves |
| journeys.rs:23 | to trade a little |
| journeys.rs:24 | to ask after the ones still missing |
| journeys.rs:82 | journeys.step |
| journeys.rs:90 | to be alone a while, {} |
| journeys.rs:104 | journeys.step.2 |
| journeys.rs:180 | after {n} died |
| journeys.rs:181 | after a death |
| journeys.rs:210 | after quarrelling with {n} |
| journeys.rs:211 | after a quarrel |
| journeys.rs:215 | after breaking down |
| journeys.rs:217 | worn down |
| justice.rs:38 | in feeding and housing them |
| justice.rs:39 | in keeping them safe |
| justice.rs:40 | in the rites and the unseen |
| justice.rs:41 | in settling what is between people |
| justice.rs:303 | fight |
| justice.rs:307 | justice.offence |
| justice.rs:341 | justice.offence.2 |
| justice.rs:483 | missing food |
| justice.rs:496 | let the deep's people up |
| justice.rs:498 | setting a fire |
| justice.rs:502 | a killing |
| justice.rs:504 | maiming |
| justice.rs:1138 | fight |
| justice.rs:1143 | exiled |
| justice.rs:1145 | pardoned |
| justice.rs:1147 | to make amends |
| justice.rs:1152 | {verdict} (did not come) |
| justice.rs:1194 | to make amends |
| justice.rs:1201 | exiled |
| justice.rs:1230 | pardoned |
| justice.rs:1242 | exiled |
| justice.rs:1314 | the wilds |
| left_sites.rs:123 | left at {site_name} |
| left_sites.rs:235 | wall of the old camp |
| left_sites.rs:268 | their own fear |
| left_sites.rs:277 | the graves there |
| left_sites.rs:285 | the burned timbers |
| left_sites.rs:289 | the {dir} |
| left_sites.rs:290 | a worn path leading out |
| left_sites.rs:293 | nothing left to read |
| left_sites.rs:386 | food |
| left_sites.rs:395 | took {take} {label} for the road |
| left_sites.rs:396 | the stores were theirs to carry |
| legend.rs:112 | {:?} of year {} |
| legend.rs:122 | iron tool |
| legend.rs:123 | copper tool |
| legend.rs:124 | bronze tool |
| legend.rs:132 | stone tool |
| legend.rs:133 | tool |
| legend.rs:135 | sledgehammer |
| legend.rs:136 | {} spear |
| legend.rs:137 | {} ring |
| legend.rs:141 | carved figure |
| legend.rs:143 | {name} figure |
| legend.rs:147 | bronze scale coat |
| legend.rs:148 | coat of {} mail |
| legend.rs:151 | clothes |
| legend.rs:160 | iron |
| legend.rs:161 | copper |
| legend.rs:162 | bronze |
| legend.rs:163 | tin |
| legend.rs:164 | silver |
| legend.rs:165 | gold |
| legend.rs:166 | metal |
| legend.rs:176 | Stone |
| legend.rs:176 | Oak |
| legend.rs:176 | Iron |
| legend.rs:176 | Long |
| legend.rs:176 | True |
| legend.rs:176 | Old |
| legend.rs:176 | Bright |
| legend.rs:176 | Grey |
| legend.rs:176 | Red |
| legend.rs:176 | Black |
| legend.rs:179 | biter |
| legend.rs:179 | song |
| legend.rs:179 | fist |
| legend.rs:179 | heart |
| legend.rs:179 | knock |
| legend.rs:180 | tooth |
| legend.rs:180 | edge |
| legend.rs:180 | bite |
| legend.rs:180 | line |
| legend.rs:180 | grain |
| legend.rs:181 | thread |
| legend.rs:181 | eye |
| legend.rs:181 | stitch |
| legend.rs:181 | point |
| legend.rs:182 | cloak |
| legend.rs:182 | weave |
| legend.rs:182 | warden |
| legend.rs:182 | mantle |
| legend.rs:183 | thorn |
| legend.rs:183 | sting |
| legend.rs:183 | reach |
| legend.rs:183 | fang |
| legend.rs:183 | warden |
| legend.rs:184 | shell |
| legend.rs:184 | ward |
| legend.rs:184 | hide |
| legend.rs:184 | wall |
| legend.rs:184 | keeper |
| legend.rs:185 | star |
| legend.rs:185 | promise |
| legend.rs:185 | ember |
| legend.rs:185 | tear |
| legend.rs:185 | vow |
| legend.rs:186 | watcher |
| legend.rs:186 | sleeper |
| legend.rs:186 | keeper |
| legend.rs:186 | mourner |
| legend.rs:186 | dreamer |
| legend.rs:187 | biter |
| legend.rs:187 | edge |
| legend.rs:187 | hand |
| legend.rs:187 | heart |
| legend.rs:187 | tooth |
| legend.rs:187 | wright |
| legend.rs:201 | {name} the younger |
| legend.rs:259 | made |
| legend.rs:270 | of unknown make |
| legend.rs:451 | was given |
| legend.rs:510 | raised the walls of a house |
| legend.rs:511 | raised the walls of three houses |
| legend.rs:512 | raised half the walls in the region |
| legend.rs:522 | roofed a house |
| legend.rs:523 | roofed three houses |
| legend.rs:524 | roofed most of the region |
| legend.rs:534 | felled the timber for a house |
| legend.rs:535 | felled a stand of trees |
| legend.rs:536 | felled a forest's worth |
| legend.rs:542 | way down |
| legend.rs:544 | dug the way down |
| legend.rs:550 | cut a cellar |
| legend.rs:551 | cut halls in the rock |
| legend.rs:552 | cut deep into the hill |
| legend.rs:563 | made a store of goods |
| legend.rs:564 | made the region's tools |
| legend.rs:565 | made more than anyone remembers |
| legend.rs:596 | has done much |
| legend.rs:664 | of unknown make |
| legend.rs:681 | worn out |
| legend.rs:717 | {} made it in {} |
| legend.rs:724 | was mended by {name} in {} |
| legend.rs:729 | it {} |
| legend.rs:730 | it {} and {} |
| legend.rs:734 | : {made} |
| legend.rs:735 | : {did} |
| legend.rs:736 | : {made}, and {did} |
| legend.rs:743 | clothes |
| legend.rs:746 | made by {}, {} |
| legend.rs:748 | : {from}; {rest} |
| legend.rs:749 | : {from} |
| legend.rs:758 | cherished |
| legend.rs:771 | {n}, {} |
| legend.rs:777 |  {} made in {} |
| legend.rs:780 |  made by {}, {} |
| legend.rs:787 | nearly new |
| legend.rs:788 | well used |
| legend.rs:789 | worn |
| legend.rs:790 | nearly worn through |
| legend.rs:792 | {head}{maker}; {worn} |
| legend.rs:798 | ; an heirloom, {}'s |
| legend.rs:800 | ; an heirloom, once {}'s |
| legend.rs:809 | ; it {} |
| legend.rs:822 | Lying here: {d} |
| lineage.rs:23 | hollin |
| livestock.rs:184 | livestock.kid_born |
| lore.rs:50 | {site} emptied in a famine |
| lore.rs:51 | fever emptied {site} |
| lore.rs:52 | {site} burned and was not rebuilt |
| lore.rs:53 | the last of {site} went to {n} |
| lore.rs:54 | the young left {site} and the old died |
| lore.rs:55 | {site} was cursed and its crops failed |
| lore.rs:56 | a plague was sent on {site} |
| lore.rs:57 | lightning was sent on {site} for some wrong |
| lore.rs:58 | the people of {n} drove {site} out |
| lore.rs:67 | whenever a hamlet grew fat, as {site} did, its next harvest failed |
| lore.rs:70 | when {site} was at its lowest a kind year came, as one always did |
| lore.rs:73 | whenever a hamlet did well, as {site} did, dry storms came and fired its roofs |
| lore.rs:76 | whenever a hamlet did well, as {site} did, fever followed |
| lore.rs:79 | {site} was quiet a long while, then had a year of plenty for no reason |
| lore.rs:82 | {site} was quiet too long, and then its harvest failed |
| lore.rs:85 | {site} was quiet too long, and then dry storms came |
| lore.rs:88 | {site} was quiet too long, and then fever came |
| lore.rs:90 | something kept leaning on {site} |
| lore.rs:93 | something that watches the region took notice of {site} |
| lore.rs:94 | {site}'s people left; nobody can say where |
| lore.rs:121 | the last of them went to  |
| lore.rs:124 | famine |
| lore.rs:126 | fever |
| lore.rs:128 | fire |
| lore.rs:185 | a place |
| lore.rs:216 | the last of them went to {from} |
| lore.rs:223 | their family's memory in {from} |
| lore.rs:234 | lore.newcomers |
| lore.rs:245 | what is said in {from} |
| lore.rs:275 | lore.newcomers.2 |
| lore.rs:287 | what the old people in {from} say |
| lore.rs:371 | lore.on_talk |
| lore.rs:381 | told by {tname} |
| lore.rs:423 | lore.tell |
| lore.rs:530 | their own guess |
| lore.rs:532 | the graves there |
| lore.rs:534 | the scorched ground there |
| lore.rs:536 | their own guess |
| lore.rs:573 | the last of them went to {from} |
| nemesis.rs:56 | Bane of {} |
| nemesis.rs:58 | the Twice-Scarred |
| nemesis.rs:60 | the Scarred |
| nemesis.rs:62 | who keeps coming back |
| nemesis.rs:64 | who came back |
| nemesis.rs:236 | by an old enemy |
| nemesis.rs:237 | fighting an old enemy |
| observances.rs:29 | spring |
| observances.rs:30 | summer |
| observances.rs:31 | autumn |
| observances.rs:32 | winter |
| observances.rs:240 | nobody led it |
| observances.rs:242 | nobody came |
| omens.rs:80 | crows coming in over the horizon |
| omens.rs:137 | a kind season |
| omens.rs:138 | the host from {site} |
| omens.rs:139 | the beast come up from the deep |
| omens.rs:141 | a neighbour gone out in a beast's shape |
| omens.rs:145 | the way into {cavern} |
| omens.rs:146 | {name} come back |
| opening.rs:163 | froze |
| opening.rs:163 | of the cold |
| opening.rs:164 | starvation |
| opening.rs:164 | of hunger |
| opening.rs:165 | old age |
| opening.rs:165 | of old age |
| opening.rs:166 | lost  |
| opening.rs:167 | bitten |
| opening.rs:168 | mauled |
| opening.rs:169 | brought |
| opening.rs:170 | taken |
| opening.rs:171 | killed |
| opening.rs:172 | under  |
| opening.rs:175 | drowned |
| opening.rs:176 | bled |
| opening.rs:177 | engulfed |
| opening.rs:178 | scattered |
| opening.rs:179 | torn |
| opening.rs:180 | froze  |
| opening.rs:184 | of {c} |
| opening.rs:274 | {name}, who had come through the portal alone and lived |
| opening.rs:285 | something |
| opening.rs:293 | where {name} had died, alone, {} |
| opening.rs:631 | {name} is already back with the others |
| opening.rs:632 | what became of {name} is already known |
| opening.rs:644 | no sign of {who} here |
| opening.rs:655 | {who} was alive, and is coming back |
| opening.rs:662 | something |
| opening.rs:666 | {who} had died there, of {cause} |
| opening.rs:847 | coming through the portal |
| opening.rs:1005 | the herb-woman |
| opening.rs:1008 | apprenticed to {master} |
| opening.rs:1017 | the carpenter |
| opening.rs:1018 | apprenticed to {master} |
| opening.rs:1027 | the smith |
| opening.rs:1028 | apprenticed to {master} |
| opening.rs:1044 | the quarry |
| opening.rs:1045 | apprenticed to {master} |
| opening.rs:1049 | the baker |
| opening.rs:1050 | apprenticed to {master} |
| opening.rs:1162 | brought through the portal |
| par.rs:60 | hf-sim-{i} |
| partlog.rs:67 | left  |
| partlog.rs:68 | right  |
| partlog.rs:72 | hand |
| partlog.rs:73 | palm |
| partlog.rs:74 | back of the hand |
| partlog.rs:75 | thumb |
| partlog.rs:76 | index finger |
| partlog.rs:77 | middle finger |
| partlog.rs:78 | ring finger |
| partlog.rs:79 | little finger |
| partlog.rs:83 | , base |
| partlog.rs:84 | , middle |
| partlog.rs:85 | , tip |
| partlog.rs:86 | , last knuckle |
| partlog.rs:87 | , pad |
| partlog.rs:88 | , nail |
| partlog.rs:89 | , nail bed |
| partlog.rs:91 | {side}{region}{spot} |
| past.rs:131 | drink |
| past.rs:132 | violence |
| past.rs:133 | fire |
| past.rs:134 | hunger |
| past.rs:135 | strangers |
| past.rs:136 | death |
| past.rs:137 | trust |
| past.rs:138 | kill |
| past.rs:139 | eat_dead |
| past.rs:140 | theft |
| past.rs:141 | cut_living_tree |
| past.rs:142 | burial |
| past.rs:143 | other_races |
| past.rs:144 | deity_signs |
| past.rs:145 | deep_digging |
| past.rs:146 | keeping_beasts |
| past.rs:147 | tradition |
| past.rs:148 | family |
| past.rs:149 | craftsmanship |
| past.rs:150 | knowledge |
| past.rs:151 | commerce |
| past.rs:152 | nature |
| past.rs:153 | peace |
| past.rs:154 | martial_prowess |
| past.rs:155 | merriment |
| past.rs:156 | tranquility |
| past.rs:157 | hospitality |
| past.rs:343 | a winter fever |
| past.rs:344 | a fall |
| past.rs:345 | the cough |
| past.rs:346 | a bad birth |
| past.rs:347 | the river |
| past.rs:363 | a fever |
| past.rs:363 | the cold |
| past.rs:363 | the river |
| past.rs:501 | the carpenter |
| past.rs:502 | the smith |
| past.rs:503 | the baker |
| past.rs:504 | a farmer |
| past.rs:505 | the huntsman |
| past.rs:506 | the herb-woman |
| past.rs:507 | the quarry |
| past.rs:602 | the hungry winter |
| past.rs:603 | the raiders |
| past.rs:613 | the fire |
| pilgrimage.rs:65 | in grief |
| pilgrimage.rs:73 | afraid of the warning read to them |
| pilgrimage.rs:82 | troubled by what was lost |
| pilgrimage.rs:160 | the shrine |
| plan.rs:69 | body |
| plan.rs:94 | a part id or an old part name |
| plan.rs:99 | part id out of range |
| plan.rs:106 | Head |
| plan.rs:107 | Torso |
| plan.rs:108 | LeftArm |
| plan.rs:109 | RightArm |
| plan.rs:110 | LeftLeg |
| plan.rs:111 | RightLeg |
| plan.rs:112 | unknown part name |
| plan.rs:151 | skeletal |
| plan.rs:152 | soft |
| plan.rs:153 | swarm |
| plan.rs:154 | segmented |
| plan.rs:177 | soft |
| plan.rs:178 | swarm |
| plan.rs:179 | segmented |
| plan.rs:197 | soft |
| plan.rs:198 | swarm |
| plan.rs:199 | segmented |
| plan.rs:351 | biped |
| plan.rs:352 | ../../../data/peoples/plans/biped.toml |
| plan.rs:355 | small_biped |
| plan.rs:356 | ../../../data/peoples/plans/small_biped.toml |
| plan.rs:359 | huge_biped |
| plan.rs:360 | ../../../data/peoples/plans/huge_biped.toml |
| plan.rs:363 | digitigrade_tail |
| plan.rs:364 | ../../../data/peoples/plans/digitigrade_tail.toml |
| plan.rs:367 | winged |
| plan.rs:368 | ../../../data/peoples/plans/winged.toml |
| plan.rs:371 | four_armed |
| plan.rs:372 | ../../../data/peoples/plans/four_armed.toml |
| plan.rs:375 | taur |
| plan.rs:376 | ../../../data/peoples/plans/taur.toml |
| plan.rs:379 | amphibious |
| plan.rs:380 | ../../../data/peoples/plans/amphibious.toml |
| plan.rs:383 | serpentine |
| plan.rs:384 | ../../../data/peoples/plans/serpentine.toml |
| plan.rs:388 | soft |
| plan.rs:389 | ../../../data/peoples/plans/soft.toml |
| plan.rs:392 | swarm |
| plan.rs:393 | ../../../data/peoples/plans/swarm.toml |
| plan.rs:396 | segmented |
| plan.rs:397 | ../../../data/peoples/plans/segmented.toml |
| plan.rs:404 | {name}: {e} |
| plan.rs:406 | {name}: id is {} |
| plan.rs:410 | {name}: unknown kind {k} |
| plan.rs:414 | {name}: unknown part {} |
| plan.rs:416 | {name}: part {} twice |
| plan.rs:419 | {name}: part {} can never be hurt |
| plan.rs:435 | {name}: a {kind:?} body needs a count |
| plan.rs:437 | {name}: only a swarm or a chain is counted |
| plan.rs:448 | {name}: nothing to move on |
| plan.rs:452 | {name}: cell {} or footprint {} |
| plan.rs:479 | {name}: a skeleton has no mass, members or segments |
| plan.rs:483 | {name}: a body needs a head and a torso |
| plan.rs:486 | {name}: a people needs a pair of hands |
| plan.rs:489 | {name}: a skeleton's limbs do what limbs do |
| plan.rs:495 | {name}: a soft body is one living mass and nothing else |
| plan.rs:500 | {name}: a swarm is its living members and nothing else |
| plan.rs:504 | {name}: a chain is a living head and its segments |
| plan.rs:513 | {name}: only a soft body splits or engulfs |
| plan.rs:516 | {name}: only what it is counted in grows back |
| plan.rs:520 | {name}: a beast is one tile (#421) |
| plan.rs:524 | {name}: count {lo} to {hi} |
| plants.rs:161 | trees |
| plants.rs:162 | Oak, birch or pine, as the ground suits. |
| plants.rs:169 | shrubs |
| plants.rs:169 | Scrub, browsed by deer and goats. |
| plants.rs:174 | berry bushes |
| plants.rs:175 | Red berries in clusters. |
| plants.rs:184 | reeds |
| plants.rs:185 | Cut for the loom and bundled for thatch. |
| plants.rs:193 | grain |
| plants.rs:194 | Wheat: the best of the field crops on good ground. |
| plants.rs:200 | wild carrots |
| plants.rs:201 | A pale root under feathery leaves. |
| plants.rs:206 | mushrooms |
| plants.rs:207 | Pale caps on the cave floor. |
| plants.rs:214 | herbs |
| plants.rs:215 | Thyme and sage; the hearth makes poultices of them. |
| plants.rs:222 | ferns |
| plants.rs:222 | Bracken in the damp shade. |
| plants.rs:226 | vines |
| plants.rs:226 | Climbs the foot of the rock. |
| plants.rs:229 | wild turnips |
| plants.rs:230 | Purple-topped roots, good keeping. |
| plants.rs:236 | flowering plants |
| plants.rs:236 | Tall purple flowers. |
| plants.rs:241 | wildflowers |
| plants.rs:242 | Gone under the winter; back each spring. |
| plants.rs:247 | stumps |
| plants.rs:247 | What a felled tree leaves. |
| plants.rs:248 | fallen logs |
| plants.rs:248 | A fallen trunk. |
| plants.rs:252 | fungus trees |
| plants.rs:253 | A pale fungus as tall as a sapling; its stalks are cave timber. |
| plants.rs:261 | bone trees |
| plants.rs:262 | White-barked, over the underworld's stone. |
| plants.rs:273 | alders |
| plants.rs:274 | Wet-footed by streams and in the fen; its wood lasts in water. |
| plants.rs:283 | ash trees |
| plants.rs:284 | Tall and open-crowned on good ground; tough wood for hafts. |
| plants.rs:293 | yews |
| plants.rs:294 | Dark and slow on the stony ground; close wood, dear to carvers. |
| plants.rs:303 | willows |
| plants.rs:304 | Leaning over the water; quick to grow, light and soft. |
| plants.rs:315 | crab apples |
| plants.rs:316 | Small sour apples in autumn on a crooked tree. |
| plants.rs:327 | hazels |
| plants.rs:328 | Many-stemmed; its nuts ripen in autumn and keep. |
| plants.rs:338 | bilberries |
| plants.rs:339 | Low and wiry on cold ground; dark blue berries in summer. |
| plants.rs:349 | wild strawberries |
| plants.rs:350 | Runners in the grass; small sweet berries from late spring. |
| plants.rs:360 | brambles |
| plants.rs:361 | Thorned canes; blackberries from late summer. |
| plants.rs:370 | wild garlic |
| plants.rs:371 | Broad leaves and white stars in damp shade; the first greens of spring. |
| plants.rs:380 | chanterelles |
| plants.rs:381 | Egg-yellow funnels under the trees after rain. |
| plants.rs:390 | bulrushes |
| plants.rs:391 | Brown heads on tall stalks at the water's edge; the roots are starchy. |
| plants.rs:402 | death caps |
| plants.rs:403 | A pale green-white cap with a skirt, under oak and birch; it kills. |
| plants.rs:412 | hemlock |
| plants.rs:413 | Like a wild carrot gone tall, with purple-blotched stems. |
| plants.rs:422 | nightshade |
| plants.rs:423 | Shining black berries, one to a stalk. |
| plants.rs:432 | lily of the valley |
| plants.rs:433 | Leaves like wild garlic's and white bells; no garlic smell. |
| plants.rs:444 | nettles |
| plants.rs:445 | Stinging stands on rich damp ground; retted, the stems spin to cloth. |
| plants.rs:455 | woad |
| plants.rs:456 | Yellow-flowered; its leaves dye cloth blue. |
| plants.rs:466 | madder |
| plants.rs:467 | A sprawling plant of warm ground; its root dyes cloth red. |
| plants.rs:477 | weld |
| plants.rs:478 | Tall pale-yellow spikes on poor stony ground; it dyes cloth yellow. |
| plants.rs:488 | yarrow |
| plants.rs:489 | Flat white flower heads and feathered leaves; it stanches a wound. |
| plants.rs:499 | comfrey |
| plants.rs:500 | Broad rough leaves and purple bells by wet ground; knitbone. |
| plants.rs:509 | barley |
| plants.rs:510 | Quick and hardy; it takes dry and stony ground wheat will not. |
| plants.rs:518 | oats |
| plants.rs:519 | Loose heads; it thrives in wet and cool ground. |
| plants.rs:527 | rye |
| plants.rs:528 | Tall and blue-green; it stands a frost and grows on into autumn. |
| plants.rs:536 | peas |
| plants.rs:537 | Climbing pods in mild meadow ground; thirsty. |
| plants.rs:545 | flax |
| plants.rs:546 | Slender stems with blue flowers, sown for linen; thirsty. |
| plants.rs:554 | thistles |
| plants.rs:555 | A spiny weed of worked ground; crowds the crops beside it until pulled. |
| policy.rs:134 | unknown decision policy version |
| policy.rs:137 | distance_scale outside 1..512 |
| policy.rs:143 | confidence, leisure and temperature must be fractions |
| policy.rs:162 | decision weights must be finite and in 0..3 |
| project.rs:63 | hollows |
| project.rs:64 | tents |
| project.rs:65 | nests |
| project.rs:72 | a house |
| project.rs:73 | a hollow in the rock |
| project.rs:74 | tents |
| project.rs:75 | nests |
| project.rs:138 | {who}'s wish: {} |
| relics.rs:99 | whose death bore out a warning |
| relics.rs:114 | keeper of the observances |
| relics.rs:117 | whose readings were borne out |
| relics.rs:212 | it was carried out of the region |
| relics.rs:213 | it is gone |
| relics.rs:343 | it was taken by those who split away |
| residue.rs:22 | blood |
| residue.rs:23 | muddy tracks |
| residue.rs:24 | cave slime |
| residue.rs:25 | animal droppings |
| residue.rs:26 | water splash |
| scenario.rs:537 | scenario |
| scenario.rs:578 | brought by the founders |
| scenario.rs:959 | scenario |
| scenario.rs:966 | scenario |
| scenario.rs:974 | scenario |
| scenario.rs:993 | scenario |
| scenario.rs:1013 | scenario |
| scenario.rs:1183 | scenario |
| setup.rs:72 | {}, about {:.0} C through the year, wetter than {:.0}% of the land |
| setup.rs:81 | A river runs by. |
| setup.rs:84 | Nobody could live here. |
| setup.rs:181 | {} and that {last} |
| setup.rs:181 | , that  |
| setup.rs:189 | {ch}, on {} |
| setup.rs:201 | drink ruins people |
| setup.rs:202 | a drink eases a hard life |
| setup.rs:203 | no hand is raised in anger |
| setup.rs:204 | force answers force |
| setup.rs:205 | a fire is fought |
| setup.rs:206 | you run from a fire |
| setup.rs:207 | in hunger, food is shared |
| setup.rs:208 | in hunger, each keeps their own |
| setup.rs:209 | strangers are welcome |
| setup.rs:210 | strangers are a danger |
| setup.rs:211 | the dead are let go |
| setup.rs:212 | the living are held close |
| setup.rs:213 | wrongs are forgiven |
| setup.rs:214 | trust is earned slowly |
| setup.rs:365 | character |
| setup.rs:366 | biome mix |
| setup.rs:367 | flora draw: |
| setup.rs:368 | flora not drawn: |
| shrines.rs:106 | gave up on the shrine |
| shrines.rs:107 | found no place for it on their own ground |
| shrines.rs:192 | it burned |
| shrines.rs:194 | it was broken down |
| shrines.rs:197 | it was left behind at the old camp |
| shrines.rs:267 | shrine rubble |
| shrines.rs:275 | from the shrine of {from} |
| shrines.rs:279 | it fell to ruin, untended |
| siege.rs:57 | siege.rouses_on_roof |
| siege.rs:159 | siege.carries_off_the_down |
| siege.rs:173 | by the besiegers |
| siege.rs:176 | fighting the besiegers |
| siege.rs:193 | siege.carries_off_one |
| siege.rs:275 | battered |
| siege.rs:420 | the wall held |
| siege.rs:421 | driven off |
| siege.rs:422 | lost half its number |
| siege.rs:423 | out of food |
| siege.rs:424 | tired of waiting |
| siege.rs:501 | a ransom |
| siege.rs:541 | siege.captive_comes_home |
| social.rs:349 | social.tell_how |
| social.rs:380 | {name}'s family is at feud with theirs |
| social.rs:382 | they think ill of {name} |
| social.rs:390 | kept {} to themselves |
| social.rs:407 | social.tell |
| social.rs:548 | social.make_up |
| societies.rs:226 | societies.step |
| societies.rs:385 | societies.bargain |
| society.rs:76 | a cramped site |
| society.rs:77 | a grown household |
| society.rs:78 | their cultural preference |
| society.rs:311 | close |
| society.rs:313 | divided |
| society.rs:315 | uneasy |
| species.rs:40 | diurnal |
| species.rs:145 | deep |
| species.rs:146 | dark |
| species.rs:147 | tan |
| species.rs:148 | olive |
| species.rs:149 | fair |
| species.rs:150 | pale |
| species.rs:151 | ash |
| species.rs:152 | bark |
| species.rs:153 | lichen |
| species.rs:154 | moss_skin |
| species.rs:155 | slate_skin |
| species.rs:156 | scale_rust |
| species.rs:157 | scale_green |
| species.rs:158 | scale_dun |
| species.rs:159 | feather_brown |
| species.rs:160 | feather_grey |
| species.rs:161 | feather_white |
| species.rs:162 | copper_skin |
| species.rs:163 | umber |
| species.rs:164 | dust |
| species.rs:165 | chalk |
| species.rs:166 | pale_lilac |
| species.rs:167 | stone_grey |
| species.rs:168 | basalt |
| species.rs:169 | ember |
| species.rs:170 | abyss |
| species.rs:173 | bare |
| species.rs:173 | fur |
| species.rs:173 | feathers |
| species.rs:173 | scales |
| species.rs:174 | herbivore |
| species.rs:174 | omnivore |
| species.rs:174 | carnivore |
| species.rs:174 | fungivore |
| species.rs:176 | surface |
| species.rs:177 | upper_caves |
| species.rs:178 | caverns |
| species.rs:179 | deep_caverns |
| species.rs:180 | underworld |
| species.rs:182 | common |
| species.rs:182 | uncommon |
| species.rs:182 | rare |
| species.rs:182 | legendary |
| species.rs:186 | {name}: {e} |
| species.rs:188 | {name}: id is {} |
| species.rs:197 | {name}: {what} |
| species.rs:199 | no body plan {} |
| species.rs:203 | a {} body is a beast's, not a people's |
| species.rs:209 | a size or lifespan range out of order |
| species.rs:212 | grown before it is born, or litters of none |
| species.rs:215 | comfort range out of order |
| species.rs:218 | unknown coat or diet |
| species.rs:220 | diurnal |
| species.rs:220 | nocturnal |
| species.rs:221 | unknown cycle |
| species.rs:224 | unknown rarity |
| species.rs:232 | habitat layers |
| species.rs:243 | a sense above 3 |
| species.rs:251 | temperament |
| species.rs:257 | art |
| species.rs:266 | human |
| species.rs:267 | ../../../data/peoples/species/human.toml |
| species.rs:270 | hollin |
| species.rs:271 | ../../../data/peoples/species/hollin.toml |
| species.rs:274 | grisk |
| species.rs:275 | ../../../data/peoples/species/grisk.toml |
| species.rs:278 | screeling |
| species.rs:279 | ../../../data/peoples/species/screeling.toml |
| species.rs:282 | skarri |
| species.rs:283 | ../../../data/peoples/species/skarri.toml |
| species.rs:286 | tharn |
| species.rs:287 | ../../../data/peoples/species/tharn.toml |
| species.rs:291 | murrow |
| species.rs:292 | ../../../data/peoples/species/murrow.toml |
| species.rs:295 | holm |
| species.rs:296 | ../../../data/peoples/species/holm.toml |
| species.rs:299 | below |
| species.rs:300 | ../../../data/peoples/species/below.toml |
| species.rs:304 | meer |
| species.rs:305 | ../../../data/peoples/species/meer.toml |
| species.rs:308 | gnarrow |
| species.rs:309 | ../../../data/peoples/species/gnarrow.toml |
| species.rs:312 | seamfolk |
| species.rs:313 | ../../../data/peoples/species/seamfolk.toml |
| species.rs:352 | the  |
| species.rs:353 | The  |
| species.rs:385 | nocturnal |
| species.rs:393 | carnivore |
| species.rs:394 | carnivore |
| species.rs:395 | carnivore |
| species.rs:396 | herbivore |
| species.rs:397 | herbivore |
| species.rs:398 | herbivore |
| species.rs:399 | fungivore |
| species.rs:400 | fungivore |
| species.rs:401 | fungivore |
| species.rs:437 | blind |
| species.rs:440 | see in the dark |
| species.rs:443 | hear through rock |
| species.rs:446 | hunt by smell |
| species.rs:452 | eat as {}s |
| species.rs:454 | live {:.0} to {:.0} years |
| species.rs:472 | person |
| species.rs:561 | hollin |
| species.rs:567 | their people's healers |
| species.rs:609 | some |
| species.rs:651 | the {} left out |
| species.rs:653 | no {p} peoples |
| species.rs:657 | the {} {r} |
| species.rs:660 | {} to {} peoples |
| species.rs:663 | {} kinds of its own |
| species.rs:689 | peoples: between 1 and 16, the least first |
| species.rs:693 | peoples: no kind called {k:?} to make {r} |
| species.rs:697 | peoples: {k} cannot be {r:?}: common, uncommon, rare or legendary |
| species.rs:701 | off |
| species.rs:701 | some |
| species.rs:701 | many |
| species.rs:702 | peoples: generated kinds {} |
| species.rs:705 | peoples: no kind called {k:?} to leave out |
| species.rs:709 | surface |
| species.rs:712 | peoples: nobody left to live in the world: leave in at least one kind that lives above ground |
| species.rs:726 | off |
| species.rs:727 | many |
| species.rs:736 | biped |
| species.rs:736 | human |
| species.rs:736 | hollin |
| species.rs:737 | small_biped |
| species.rs:737 | grisk |
| species.rs:738 | digitigrade_tail |
| species.rs:738 | screeling |
| species.rs:738 | digitigrade_tail |
| species.rs:739 | winged |
| species.rs:739 | skarri |
| species.rs:740 | four_armed |
| species.rs:740 | tharn |
| species.rs:807 | small_biped |
| species.rs:808 | winged |
| species.rs:809 | four_armed |
| species.rs:810 | digitigrade_tail |
| species.rs:818 | omnivore |
| species.rs:818 | carnivore |
| species.rs:818 | herbivore |
| species.rs:819 | winged |
| species.rs:820 | feathers |
| species.rs:822 | bare |
| species.rs:822 | fur |
| species.rs:822 | scales |
| species.rs:832 | household |
| species.rs:832 | clan |
| species.rs:832 | band |
| species.rs:833 | household |
| species.rs:834 | pair |
| species.rs:836 | pair |
| species.rs:836 | group |
| species.rs:839 | farming |
| species.rs:839 | herding |
| species.rs:839 | hunting |
| species.rs:839 | fishing |
| species.rs:849 | nocturnal |
| species.rs:851 | diurnal |
| species.rs:873 | strangers |
| species.rs:875 | carnivore |
| species.rs:875 | hunting |
| species.rs:876 | violence |
| species.rs:878 | clan |
| species.rs:879 | trust |
| species.rs:882 | people |
| species.rs:887 | small |
| species.rs:889 | big |
| species.rs:891 | lean |
| species.rs:894 | fur |
| species.rs:894 | furred |
| species.rs:895 | scales |
| species.rs:895 | scaled |
| species.rs:896 | feathers |
| species.rs:896 | feathered |
| species.rs:897 | bare-skinned |
| species.rs:900 | warm lands |
| species.rs:902 | cold heights |
| species.rs:904 | open country |
| species.rs:907 | {size_word}, {coat_word} folk of the {where_word}, {} |
| species.rs:909 | carnivore |
| species.rs:909 | nocturnal |
| species.rs:909 | who hunt by night |
| species.rs:910 | carnivore |
| species.rs:910 | who live on meat |
| species.rs:911 | herbivore |
| species.rs:911 | who eat no flesh |
| species.rs:912 | nocturnal |
| species.rs:912 | who wake at dusk |
| species.rs:913 | who eat what they find |
| species.rs:917 | gen_{k} |
| species.rs:922 | common |
| species.rs:922 | uncommon |
| species.rs:922 | uncommon |
| species.rs:922 | rare |
| species.rs:941 | surface |
| species.rs:942 | houses |
| species.rs:942 | hollows |
| species.rs:942 | tents |
| spells.rs:26 | a heat wave |
| spells.rs:27 | a cold snap |
| spells.rs:28 | a drought |
| spells.rs:29 | a darkened sky |
| spells.rs:30 | an ill wind |
| spells.rs:31 | a kind season |
| spells.rs:36 | The air turned hot and stayed so: a heat wave. |
| spells.rs:37 | A hard cold came down over the region. |
| spells.rs:38 | The rain stopped coming; the ground began to crack. |
| spells.rs:39 | A haze closed over the sun and the days went dim. |
| spells.rs:40 | A sour wind came across the region, and people began to cough. |
| spells.rs:41 | Everything that grew seemed to grow faster. |
| storyteller.rs:202 | old age |
| structures.rs:58 | bed |
| structures.rs:59 | table |
| structures.rs:60 | chair |
| structures.rs:61 | stool |
| structures.rs:62 | chest |
| structures.rs:63 | shelf |
| structures.rs:64 | hearth |
| structures.rs:65 | workbench |
| structures.rs:66 | loom |
| structures.rs:67 | anvil |
| structures.rs:68 | cooking pot |
| structures.rs:69 | barrel |
| structures.rs:70 | crate |
| structures.rs:71 | well |
| structures.rs:72 | fence post |
| structures.rs:73 | lamp |
| structures.rs:74 | stockpile |
| structures.rs:75 | carpenter's bench |
| structures.rs:76 | smelter |
| structures.rs:77 | furnace |
| structures.rs:78 | kiln |
| structures.rs:79 | grave |
| structures.rs:80 | support |
| structures.rs:81 | portal stone |
| structures.rs:82 | ward stone |
| structures.rs:83 | tent |
| structures.rs:84 | nest |
| structures.rs:85 | shrine |
| structures.rs:86 | lean-to |
| structures.rs:87 | bark shelter |
| structures.rs:184 | the hearth is under water |
| structures.rs:186 | the hearth is unfinished |
| structures.rs:188 | the hearth is unlit |
| structures.rs:220 | A {words} of {} |
| taken.rs:87 | brought back |
| taken.rs:88 | lost |
| taken.rs:89 | hurt |
| taken.rs:90 | nothing found |
| taken.rs:369 | lost in the deep |
| taken.rs:441 | the child |
| taken.rs:442 | hurt below, going after {child} |
| taken.rs:555 | taken.seek |
| taken.rs:685 | taken back |
| taken.rs:686 | known, and turned back below |
| taken.rs:687 | not known, and turned back below |
| taken.rs:764 | taken.meeting |
| taken.rs:776 | taken.meeting.2 |
| thin.rs:309 | known again by {} |
| thin.rs:400 | the famine winter in {home} |
| thin.rs:401 | {home} burning |
| thin.rs:402 | the raiders coming into {home} |
| thin.rs:403 | the fever in {home} |
| thin.rs:404 | the water rising in {home} |
| thin.rs:405 | {parent}, dead in {home} |
| thin.rs:406 | {sibling}, dead in {home} |
| thin.rs:407 | {child}, who died in {home} |
| thin.rs:408 | {by}, in {home} |
| thin.rs:409 | the road out of {home} |
| thin.rs:437 | the smith |
| thin.rs:438 | the carpenter |
| thin.rs:439 | the quarry |
| thin.rs:440 | the herb-woman |
| thin.rs:441 | the baker |
| thin.rs:444 | {craft} of {} |
| thin.rs:449 | their partner in {} |
| thin.rs:454 | left behind in {} |
| thin.rs:459 | an elder of {} |
| thin.rs:478 | thin place |
| thin.rs:484 | {maker}, {who} |
| thin.rs:487 | from {}, come through the thin place |
| thin.rs:723 | chose to set warding stones about the portal stone |
| thin.rs:725 | because what comes through there is not theirs to let in |
| thin.rs:727 | because the hollow is spreading toward the houses |
| thin.rs:732 | chose to leave the thin place open |
| thin.rs:733 | because whatever is on the other side has something to tell them |
| thin.rs:895 | The stone where the ten came through. |
| thin.rs:898 |  The air about it is still again. |
| thin.rs:902 | a little thin |
| thin.rs:903 | thin |
| thin.rs:904 | very thin |
| thin.rs:905 | worn almost through |
| thin.rs:908 |  For {days} days the air about it has been {how}. |
| threat.rs:197 | threat.word_of_renowned |
| threat.rs:514 | a stranger |
| threat.rs:682 | threat.grudge_sends_host |
| threat.rs:698 | threat.hunger_sends_band |
| threat.rs:767 | rations for the road |
| threat.rs:851 | the last of them went to {} |
| threat.rs:861 | their family's memory in {} |
| threat.rs:1062 | bled out |
| threat.rs:1068 | fever |
| threat.rs:1273 | raided |
| threat.rs:1273 | carried off |
| threat.rs:1461 | raided |
| threat.rs:1642 | threat.raider_wakes_sleeper |
| threat.rs:1814 | threat.caught_raider_fights |
| threat.rs:1838 | in a fight with a stranger |
| threat.rs:1858 | in a fight with a stranger |
| threat.rs:2068 | here |
| threat.rs:2072 | east |
| threat.rs:2073 | north-east |
| threat.rs:2074 | north |
| threat.rs:2075 | north-west |
| threat.rs:2076 | west |
| threat.rs:2077 | south-west |
| threat.rs:2078 | south |
| threat.rs:2079 | south-east |
| threat.rs:2090 | near |
| threat.rs:2092 | The strangers from {} are leaving. |
| threat.rs:2095 | Strangers from {} are camped to the {dir}, {here} of them |
| threat.rs:2099 | , told they may eat |
| threat.rs:2101 | , and have taken {} from the stores |
| ties.rs:92 | ties.step |
| trade.rs:607 | was lost on the road |
| traditions.rs:244 | On another evening by the fire, {} told a story. {} people had come back for more. |
| traditions.rs:274 | watching it as a child |
| traditions.rs:276 | learning it from another teacher |
| traditions.rs:278 | teaching another pupil on an earlier day |
| traditions.rs:306 | {} passed {} on to {} after {source}. |
| traditions.rs:385 | Hearth |
| traditions.rs:385 | Apprenticeship |
| traditions.rs:389 | someone |
| traditions.rs:396 | holder |
| traditions.rs:398 | participant |
| traditions.rs:401 | told a story to {partner} |
| traditions.rs:402 | listened to {partner} |
| traditions.rs:403 | taught {} to {partner} |
| traditions.rs:404 | learned {} from {partner} |
| traditions.rs:408 | {name} · {status} · {} recent · {role} ({:+.2}, event {}) · pull {:+.2} |
| traditions.rs:414 | Disposition {:+.2}, needs {:+.2}, opinion {:+.2}, memory {:+.2}, mood {:+.2}, stress {:+.2}, effort −0.15 |
| traps.rs:33 | took from the store |
| traps.rs:36 | strangers from  |
| traps.rs:37 |  took from the store |
| traps.rs:133 | caught in a snare |
| traps.rs:174 | snared |
| traps.rs:175 | snare |
| tribute.rs:302 | handed to an envoy |
| tribute.rs:308 | tribute |
| underground.rs:245 | under the fallen rock |
| underground.rs:268 | buried under the fallen rock |
| underground.rs:661 | since they touched the underworld's rock in {} |
| underground.rs:710 | deep_caverns |
| vocation.rs:29 | Mason |
| vocation.rs:30 | Framer |
| vocation.rs:31 | Joiner |
| vocation.rs:32 | Paver |
| vocation.rs:33 | Roofer |
| vocation.rs:34 | Stairwright |
| vocation.rs:35 | Roof clearer |
| vocation.rs:36 | Well builder |
| vocation.rs:37 | Tunnel shorer |
| vocation.rs:38 | Hearth setter |
| vocation.rs:39 | Shelter builder |
| vocation.rs:40 | Workshop builder |
| vocation.rs:41 | Furnisher |
| vocation.rs:42 | Shrine builder |
| vocation.rs:43 | Forester |
| vocation.rs:44 | Miner |
| vocation.rs:45 | Shaft sinker |
| vocation.rs:46 | Earthworker |
| vocation.rs:47 | Canal digger |
| vocation.rs:48 | Sower |
| vocation.rs:49 | Reaper |
| vocation.rs:50 | Crop tender |
| vocation.rs:51 | Porter |
| vocation.rs:52 | Cook |
| vocation.rs:53 | Tracker |
| vocation.rs:54 | Field medic |
| vocation.rs:55 | Fire tender |
| vocation.rs:56 | Water carrier |
| vocation.rs:57 | Engraver |
| vocation.rs:58 | Fisher |
| vocation.rs:59 | Animal keeper |
| vocation.rs:60 | Repairer |
| vocation.rs:61 | Housekeeper |
| vocation.rs:62 | Researcher |
| vocation.rs:63 | Sawyer |
| vocation.rs:64 | Smelter |
| vocation.rs:65 | Smith |
| vocation.rs:66 | Weaver |
| vocation.rs:67 | Tailor |
| vocation.rs:68 | Apothecary |
| vocation.rs:69 | Alloy caster |
| vocation.rs:70 | Potter |
| vocation.rs:71 | Glassworker |
| vocation.rs:72 | Tanner |
| vocation.rs:73 | Leatherworker |
| vocation.rs:74 | Brewer |
| vocation.rs:75 | Vintner |
| vocation.rs:76 | Jeweler |
| vocation.rs:77 | Carver |
| vocation.rs:78 | Stonecutter |
| vocation.rs:79 | Cabinetmaker |
| vocation.rs:80 | Thatch maker |
| vocation.rs:81 | Dyer |
| vocation.rs:82 | Gatherer |
| vocation.rs:83 | Conversationalist |
| vocation.rs:228 | Runewright |
| vocation.rs:233 | Glyph architect |
| vocation.rs:235 | Deep warder |
| vocation.rs:238 | Geomancer |
| vocation.rs:243 | Stone shaper |
| vocation.rs:245 | Vein reader |
| vocation.rs:248 | Artificer |
| vocation.rs:253 | Automatist |
| vocation.rs:255 | Alchemist |
| vocation.rs:258 | Lifebinder |
| vocation.rs:263 | Green healer |
| vocation.rs:265 | Biochemist |
| vocation.rs:268 | Verdant sage |
| vocation.rs:273 | Grove keeper |
| vocation.rs:275 | Seed engineer |
| vocation.rs:278 | Beast whisperer |
| vocation.rs:283 | Pack envoy |
| vocation.rs:285 | Beast tender |
| vocation.rs:288 | Wayfinder |
| vocation.rs:293 | Surveyor |
| vocation.rs:295 | Trail warden |
| vocation.rs:298 | Flux runner |
| vocation.rs:303 | Rig engineer |
| vocation.rs:305 | Relay officer |
| vocation.rs:308 | Psion |
| vocation.rs:313 | Empath |
| vocation.rs:315 | Mindweaver |
| vocation.rs:395 | became a {} |
| vocation.rs:397 | exceptional aptitude and sustained practice in {:?} |
| vocation.rs:417 | specialized as a {name} |
| vocation.rs:418 | combined {:?} with {skill:?} |
| vocation.rs:435 | took up the work of a {} |
| vocation.rs:436 | returned to that work repeatedly |
| vocation.rs:439 | took up {} through repeated work and {what} |
| vocation.rs:473 | {}   ·   Lv {l}   ·   {x}/{b} XP |
| vocation.rs:475 | Exploring trades |
| vocation.rs:479 |  / {}   ·   Lv {}   ·   {} XP |
| vocation.rs:485 |    /   {name}   ·   Lv {} |
| vocation.rs:494 |  · dormant |
| vocation.rs:499 |  / {name} · {skill:?} {:.1}/3 · {} of 5 tasks |
| vocation.rs:508 |  / {} potential · {:?} {:.1}/4 · {} of 8 tasks |
| water.rs:102 | a stand at {stand} does not reach {source} (#608) |
| water.rs:621 | water.receive_drink |
| water.rs:633 | the flux from foul water |
| wells.rs:137 | found no place by home to dig it |
| wells.rs:175 | dug {MAX_DEPTH} levels down and found no water |
| wells.rs:191 | dug {depth} levels down to the hard rock and found it dry |
| wells.rs:299 | gave up on the well |
| why.rs:202 | nothing (rest a moment) |
| why.rs:205 | {by}, so they stopped {was} |
| why.rs:209 | hunger |
| why.rs:209 | hungry ({:.0}% empty) |
| why.rs:210 | thirst |
| why.rs:210 | thirsty ({:.0}% dry) |
| why.rs:211 | tiredness |
| why.rs:211 | worn out |
| why.rs:212 | days of food in store |
| why.rs:213 | the store holds {:.1} days of food, under the two that secure tomorrow |
| why.rs:216 | night near with no bed or roof |
| why.rs:217 | night is near and they know no bed or roof |
| why.rs:219 | arrival urge |
| why.rs:220 | fresh from the arrival: food, warmth and shelter weigh x{:.2} |
| why.rs:223 | leisure weight |
| why.rs:224 | talk, wandering and rest weigh x{:.2} until safe and settled |
| why.rs:231 | {} won at {:.2}: base {:.2} |
| why.rs:233 | , feelings x{:.2} |
| why.rs:236 | , held back x{:.2} |
| why.rs:239 | , learned x{:.2} |
| why.rs:243 | , afraid x{:.2} |
| why.rs:247 | , spirits x{:.2} |
| why.rs:252 | , temperament x{:.2} |
| why.rs:255 | , trade fit x{:.2} |
| why.rs:271 | Personal cues {:+.3} in experience. Strongest cue at tick {} · {} |
| why.rs:281 | over {} at {:.2} |
| why.rs:292 | {}: put off until food and shelter are secure |
| why.rs:294 | {}: put off while the arrival is fresh |
| world_state.rs:737 | returned |
| experience/senses.rs:25 | smelled a meal |
| experience/senses.rs:26 | noticed a stench |
| experience/senses.rs:27 | felt water underfoot |
| experience/senses.rs:28 | remembered the taste |
| experience/senses.rs:29 | remembered a comfortable bed |
| experience/senses.rs:30 | remembered sleeping on the ground |
| experience/senses.rs:83 |  of {} ({}) |
| experience/senses.rs:86 | pleasant |
| experience/senses.rs:88 | unpleasant |
| experience/senses.rs:90 | neutral |
| experience/senses.rs:96 | {} min ago · {}{} at {} |
| experience/senses.rs:187 | heard work nearby |
| experience/senses.rs:193 | heard a cry nearby |
| experience/senses.rs:205 | noticed danger nearby |
| experience/senses.rs:207 | noticed spoilage |
| experience/senses.rs:208 | remembered discomfort |
| experience/senses.rs:210 | noticed unfinished work |
| experience/senses.rs:241 | recalled a recent experience |
| experience/senses.rs:254 | recalled a lasting memory |
| mind/attention.rs:42 | the ground |
| mind/attention.rs:43 | animal sign |
| mind/attention.rs:44 | a stuck building |
| mind/conscience.rs:54 | hurt |
| mind/conscience.rs:55 | sick |
| mind/conscience.rs:56 | grieving |
| mind/core_shift.rs:35 | more sociable |
| mind/core_shift.rs:35 | quieter |
| mind/core_shift.rs:36 | more industrious |
| mind/core_shift.rs:36 | more easygoing |
| mind/core_shift.rs:37 | more curious |
| mind/core_shift.rs:37 | more settled |
| mind/core_shift.rs:38 | warier |
| mind/core_shift.rs:38 | bolder |
| mind/core_shift.rs:39 | warmer |
| mind/core_shift.rs:39 | more reserved |
| mind/core_shift.rs:40 | more cheerful |
| mind/core_shift.rs:40 | more downcast |
| mind/core_shift.rs:41 | more orderly |
| mind/core_shift.rs:41 | more flexible |
| mind/core_shift.rs:42 | more self-reliant |
| mind/core_shift.rs:42 | more dependent on others |
| mind/dispositions.rs:97 | sociable |
| mind/dispositions.rs:97 | solitary |
| mind/dispositions.rs:98 | industrious |
| mind/dispositions.rs:98 | easygoing |
| mind/dispositions.rs:99 | curious |
| mind/dispositions.rs:99 | settled |
| mind/dispositions.rs:100 | cautious |
| mind/dispositions.rs:100 | bold |
| mind/dispositions.rs:101 | warm |
| mind/dispositions.rs:101 | reserved |
| mind/dispositions.rs:102 | cheerful |
| mind/dispositions.rs:102 | downcast |
| mind/dispositions.rs:103 | orderly |
| mind/dispositions.rs:103 | flexible |
| mind/dispositions.rs:104 | self-reliant |
| mind/dispositions.rs:104 | communal |
| mind/dispositions.rs:122 | irritable |
| mind/dispositions.rs:128 | exhausted |
| mind/dispositions.rs:136 | early riser |
| mind/dispositions.rs:138 | keeps late |
| mind/fears.rs:34 | the ice |
| mind/fears.rs:35 | deep water |
| mind/fears.rs:36 | the dark |
| mind/fears.rs:37 | fire |
| mind/fears.rs:38 | beasts |
| mind/fears.rs:39 | strangers |
| mind/fears.rs:40 | heights |
| mind/feelings.rs:31 | afraid |
| mind/feelings.rs:32 | grieving |
| mind/feelings.rs:33 | angry |
| mind/feelings.rs:34 | glad |
| mind/feelings.rs:35 | in awe |
| mind/feelings.rs:36 | ashamed |
| mind/interactions.rs:33 | talk with |
| mind/interactions.rs:34 | needle |
| mind/interactions.rs:35 | comfort |
| mind/interactions.rs:175 | {name} is grieving for {} |
| mind/interactions.rs:178 | a warm heart |
| mind/interactions.rs:184 | they are close friends |
| mind/interactions.rs:187 | they get on well |
| mind/interactions.rs:190 | they lost {} too |
| mind/interactions.rs:207 | holds a grudge against {name} |
| mind/interactions.rs:210 | thinks ill of {name} |
| mind/interactions.rs:213 | angry with {name} |
| mind/interactions.rs:219 | short-tempered |
| mind/interactions.rs:237 | an ordinary word |
| mind/interactions.rs:293 | chose to {} {who}: no recorded reason |
| mind/interactions.rs:295 | chose to {} {who}: {because} |
| mind/interactions.rs:306 | someone |
| mind/learning.rs:104 | a scream |
| mind/learning.rs:105 | tools at work |
| mind/learning.rs:106 | singing |
| mind/leisure.rs:125 | {p:?} is out of order in Pastime::ALL |
| mind/leisure.rs:127 | missing {p:?} |
| mind/leisure.rs:129 | {p:?} needs a positive, ordered range of ticks |
| mind/leisure.rs:132 | {p:?} hours must be in 0..24 |
| mind/leisure.rs:135 | {p:?} needs a finite, nonnegative gain |
| mind/leisure.rs:139 | {p:?} fit weights must sum to about one |
| mind/leisure.rs:144 | {p:?} is missing from Pastime::ALL |
| mind/leisure.rs:152 | ../../../../data/peoples/leisure.toml |
| mind/problems.rs:45 | dangerous water |
| mind/problems.rs:46 | flooding |
| mind/problems.rs:47 | food spoiling |
| mind/problems.rs:48 | food shortage |
| mind/problems.rs:49 | resources depleted |
| mind/problems.rs:50 | dangerous heat |
| mind/problems.rs:51 | fire |
| mind/problems.rs:52 | structural danger |
| mind/problems.rs:53 | a problem |
| mind/problems.rs:91 | move to safety |
| mind/problems.rs:92 | seek shelter |
| mind/problems.rs:93 | move supplies |
| mind/problems.rs:94 | preserve food |
| mind/problems.rs:95 | search for resources |
| mind/problems.rs:96 | warn others |
| mind/problems.rs:97 | investigate |
| mind/problems.rs:98 | ask for help |
| mind/problems.rs:99 | wait |
| mind/problems.rs:100 | ignore it |
| mind/problems.rs:101 | flee |
| mind/problems.rs:102 | try something else |
| mind/telling.rs:62 | a warning about {} |
| mind/thoughts.rs:352 | quarrelled with {name} |
| mind/thoughts.rs:353 | grieving for {name} |
| mind/thoughts.rs:354 | saw {name} die |
| mind/thoughts.rs:355 | saw {name} break down |
| mind/thoughts.rs:356 | afraid of {name} |
| mind/thoughts.rs:357 | angry with {name} |
| mind/thoughts.rs:358 | glad of {name} |
| mind/thoughts.rs:359 | in awe of {name} |
| mind/thoughts.rs:360 | ashamed before {name} |
| mind/thoughts.rs:361 | mourning {name} |
| mind/thoughts.rs:362 | reminded of {name} |
| mind/thoughts.rs:363 | missing {name} |
| mind/thoughts.rs:364 | {name} was carried off |
| mind/traits.rs:28 | industrious |
| mind/traits.rs:29 | easygoing |
| mind/traits.rs:30 | sociable |
| mind/traits.rs:31 | solitary |
| mind/traits.rs:32 | curious |
| mind/traits.rs:33 | cautious |
| mind/traits.rs:34 | hearty |
| mind/traits.rs:35 | gourmet |
| mind/traits.rs:36 | light sleeper |
| mind/traits.rs:37 | tidy |
| mind/traits.rs:38 | fears the dark |
| realm/beasts.rs:37 | serpentine |
| realm/beasts.rs:37 | Wyrm |
| realm/beasts.rs:38 | huge_biped |
| realm/beasts.rs:38 | Colossus |
| realm/beasts.rs:39 | four_armed |
| realm/beasts.rs:39 | Render |
| realm/beasts.rs:40 | taur |
| realm/beasts.rs:40 | Strider |
| realm/beasts.rs:41 | digitigrade_tail |
| realm/beasts.rs:41 | Stalker |
| realm/beasts.rs:43 | basalt |
| realm/beasts.rs:43 | fungus |
| realm/beasts.rs:43 | magma |
| realm/beasts.rs:43 | bone |
| realm/beasts.rs:43 | crystal |
| realm/beasts.rs:63 | beas |
| realm/beasts.rs:104 | slain by {name} |
| realm/beasts.rs:110 | ruined by {name} |
| realm/beasts.rs:141 | magma |
| realm/beasts.rs:142 | underworld |
| realm/beasts.rs:144 | deep_caverns |
| realm/beasts.rs:157 | beast |
| realm/beasts.rs:158 | Unnamed |
| realm/beasts.rs:165 | {word}, the {epithet} {form} |
| realm/chronicle.rs:11 | realm_founded |
| realm/chronicle.rs:12 | realm_became |
| realm/chronicle.rs:13 | realm_famine |
| realm/chronicle.rs:14 | realm_plague |
| realm/chronicle.rs:15 | realm_ended |
| realm/chronicle.rs:16 | realm_born |
| realm/chronicle.rs:17 | realm_died |
| realm/chronicle.rs:18 | realm_led |
| realm/chronicle.rs:19 | realm_moved |
| realm/chronicle.rs:20 | realm_polity_founded |
| realm/chronicle.rs:21 | realm_joined |
| realm/chronicle.rs:22 | realm_succeeded |
| realm/chronicle.rs:23 | realm_polity_ended |
| realm/chronicle.rs:24 | realm_war_began |
| realm/chronicle.rs:25 | realm_battle |
| realm/chronicle.rs:26 | realm_taken |
| realm/chronicle.rs:27 | realm_war_ended |
| realm/chronicle.rs:28 | realm_culture_split |
| realm/chronicle.rs:29 | realm_traded |
| realm/chronicle.rs:30 | realm_married |
| realm/chronicle.rs:31 | realm_allied |
| realm/chronicle.rs:32 | realm_fled |
| realm/chronicle.rs:33 | realm_beast_woke |
| realm/chronicle.rs:34 | realm_beast_attacked |
| realm/chronicle.rs:41 | site |
| realm/chronicle.rs:42 | figure |
| realm/chronicle.rs:43 | polity |
| realm/chronicle.rs:77 | war |
| realm/chronicle.rs:84 | war |
| realm/chronicle.rs:89 | war |
| realm/chronicle.rs:90 | culture |
| realm/chronicle.rs:96 | culture |
| realm/chronicle.rs:96 | culture |
| realm/chronicle.rs:100 | beast |
| realm/chronicle.rs:101 | beast |
| realm/chronicle.rs:155 | a place |
| realm/chronicle.rs:162 | someone |
| realm/chronicle.rs:169 | a realm |
| realm/chronicle.rs:177 | people |
| realm/chronicle.rs:187 | Settlers from {} founded {}. |
| realm/chronicle.rs:200 | The {} made their first home at {}. |
| realm/chronicle.rs:205 | The {} founded {}. |
| realm/chronicle.rs:208 | {} grew into a {}. |
| realm/chronicle.rs:209 | Famine at {}. |
| realm/chronicle.rs:210 | Famine at {}: {lost} died or went away. |
| realm/chronicle.rs:211 | Plague at {} took {lost}. |
| realm/chronicle.rs:212 | {} was left empty: {cause}. |
| realm/chronicle.rs:228 | {} was born at {}, child of {} of the {} and {} of the {}. |
| realm/chronicle.rs:238 | {} was born at {}, child of {} and {}. |
| realm/chronicle.rs:252 | {} was born at {}, child of {}. |
| realm/chronicle.rs:262 | {} was born at {}. |
| realm/chronicle.rs:263 | {} died ({cause}). |
| realm/chronicle.rs:265 | {} led the settlers who founded {}. |
| realm/chronicle.rs:269 | {} went to live at {}. |
| realm/chronicle.rs:275 | {} became the seat of the realm of {}, ruled by {}. |
| realm/chronicle.rs:285 | {} became the seat of the realm of {}. |
| realm/chronicle.rs:290 | {} joined the realm of {}. |
| realm/chronicle.rs:295 | {} came to rule {}. |
| realm/chronicle.rs:297 | The realm of {} came to an end: {cause}. |
| realm/chronicle.rs:301 | War between {} and {}: {cause}. |
| realm/chronicle.rs:314 | A battle at {}, won by {}. |
| realm/chronicle.rs:321 | A battle at {}, won by {}; {} fought as allies. |
| realm/chronicle.rs:324 |  and  |
| realm/chronicle.rs:328 | {} was taken by {}. |
| realm/chronicle.rs:333 | {} and {} |
| realm/chronicle.rs:334 | two realms |
| realm/chronicle.rs:335 | The war between {names} ended: {cause}. |
| realm/chronicle.rs:346 | a people |
| realm/chronicle.rs:349 | Far from their homeland, the people of {} grew ways of their own: {}, from {}. |
| realm/chronicle.rs:367 | a people |
| realm/chronicle.rs:370 | Over ten years {caravans} caravans went between {} and {}, most between {} and {}: {goods}. |
| realm/chronicle.rs:379 | {} married {} and went to live at {}. |
| realm/chronicle.rs:385 | {} and {} made common cause against {}. |
| realm/chronicle.rs:401 | people |
| realm/chronicle.rs:404 | {count} of the {who} fled {} for {} ({cause}). |
| realm/chronicle.rs:409 | {count} of the {who} fled {} and were scattered ({cause}). |
| realm/chronicle.rs:417 | Something woke in the deep: {}, a thing of {} {}. |
| realm/chronicle.rs:419 | a beast |
| realm/chronicle.rs:421 | underworld |
| realm/chronicle.rs:422 | from the underworld |
| realm/chronicle.rs:424 | in the deep caverns |
| realm/chronicle.rs:433 | {} fell on {}: {dead} died. |
| realm/chronicle.rs:437 | a beast |
| realm/culture.rs:29 | put in the ground |
| realm/culture.rs:30 | burned |
| realm/culture.rs:31 | laid out under the sky |
| realm/culture.rs:32 | kept in a hall of the dead |
| realm/culture.rs:38 | bury their dead |
| realm/culture.rs:39 | burn their dead |
| realm/culture.rs:40 | lay their dead out under the sky |
| realm/culture.rs:41 | keep their dead in a hall |
| realm/culture.rs:135 | the {} |
| realm/culture.rs:171 | the {people_name} of {site_name} |
| realm/figures.rs:33 | elder |
| realm/figures.rs:34 | maker |
| realm/figures.rs:35 | healer |
| realm/figures.rs:36 | priest |
| realm/figures.rs:37 | warrior |
| realm/figures.rs:38 | wanderer |
| realm/figures.rs:104 | figu |
| realm/figures.rs:148 | plague |
| realm/figures.rs:148 | famine |
| realm/figures.rs:183 | old age |
| realm/figures.rs:241 | person |
| realm/figures.rs:277 | lost when their home emptied |
| realm/figures.rs:356 | realm |
| realm/figures.rs:388 | its seat emptied |
| realm/figures.rs:394 | its seat emptied |
| realm/figures.rs:400 | its seat was taken in war |
| realm/language.rs:15 | b |
| realm/language.rs:15 | c |
| realm/language.rs:15 | d |
| realm/language.rs:15 | f |
| realm/language.rs:15 | g |
| realm/language.rs:15 | h |
| realm/language.rs:15 | j |
| realm/language.rs:15 | k |
| realm/language.rs:15 | l |
| realm/language.rs:15 | m |
| realm/language.rs:15 | n |
| realm/language.rs:15 | p |
| realm/language.rs:15 | r |
| realm/language.rs:15 | s |
| realm/language.rs:15 | t |
| realm/language.rs:15 | v |
| realm/language.rs:15 | w |
| realm/language.rs:15 | z |
| realm/language.rs:15 | th |
| realm/language.rs:16 | sh |
| realm/language.rs:16 | ch |
| realm/language.rs:16 | br |
| realm/language.rs:16 | dr |
| realm/language.rs:16 | gr |
| realm/language.rs:16 | kr |
| realm/language.rs:16 | tr |
| realm/language.rs:16 | st |
| realm/language.rs:16 | sk |
| realm/language.rs:16 | sl |
| realm/language.rs:16 | fl |
| realm/language.rs:16 | gl |
| realm/language.rs:16 | vr |
| realm/language.rs:16 | kh |
| realm/language.rs:16 | y |
| realm/language.rs:19 | a |
| realm/language.rs:19 | e |
| realm/language.rs:19 | i |
| realm/language.rs:19 | o |
| realm/language.rs:19 | u |
| realm/language.rs:19 | y |
| realm/language.rs:19 | aa |
| realm/language.rs:19 | ae |
| realm/language.rs:19 | ai |
| realm/language.rs:19 | au |
| realm/language.rs:19 | ea |
| realm/language.rs:19 | ei |
| realm/language.rs:19 | ia |
| realm/language.rs:19 | io |
| realm/language.rs:19 | oo |
| realm/language.rs:19 | ou |
| realm/language.rs:22 | n |
| realm/language.rs:22 | r |
| realm/language.rs:22 | s |
| realm/language.rs:22 | l |
| realm/language.rs:22 | m |
| realm/language.rs:22 | th |
| realm/language.rs:22 | sk |
| realm/language.rs:22 | x |
| realm/language.rs:22 | nd |
| realm/language.rs:22 | rn |
| realm/language.rs:22 | st |
| realm/language.rs:22 | k |
| realm/language.rs:22 | t |
| realm/language.rs:22 | d |
| realm/language.rs:22 | g |
| realm/language.rs:22 | ng |
| realm/language.rs:22 | sh |
| realm/language.rs:23 | rd |
| realm/language.rs:50 | lang |
| realm/language.rs:94 | word |
| realm/language.rs:100 | {kind}:{n} |
| realm/live.rs:320 | site |
| realm/map.rs:35 | ocean |
| realm/map.rs:36 | lake |
| realm/map.rs:37 | ice |
| realm/map.rs:38 | tundra |
| realm/map.rs:39 | taiga |
| realm/map.rs:40 | temperate forest |
| realm/map.rs:41 | grassland |
| realm/map.rs:42 | steppe |
| realm/map.rs:43 | desert |
| realm/map.rs:44 | savanna |
| realm/map.rs:45 | rainforest |
| realm/map.rs:46 | swamp |
| realm/map.rs:47 | mountains |
| realm/peoples.rs:24 | farmers |
| realm/peoples.rs:25 | herders |
| realm/peoples.rs:26 | hunters |
| realm/peoples.rs:27 | fisherfolk |
| realm/peoples.rs:56 | common |
| realm/peoples.rs:104 | farming |
| realm/peoples.rs:105 | herding |
| realm/peoples.rs:106 | hunting |
| realm/peoples.rs:107 | fishing |
| realm/peoples.rs:110 | surface |
| realm/peoples.rs:123 | common |
| realm/peoples.rs:124 | uncommon |
| realm/peoples.rs:247 | people |
| realm/peoples.rs:304 | surface |
| realm/peoples.rs:307 | common |
| realm/peoples.rs:308 | uncommon |
| realm/peoples.rs:309 | rare |
| realm/peoples.rs:335 | herding |
| realm/peoples.rs:336 | hunting |
| realm/peoples.rs:337 | fishing |
| realm/peoples.rs:351 | people |
| realm/relations.rs:61 | worked stone and fungus |
| realm/relations.rs:64 | ore |
| realm/relations.rs:65 | tools and cloth |
| realm/relations.rs:67 | hides and wool |
| realm/relations.rs:68 | furs and meat |
| realm/relations.rs:69 | fish |
| realm/relations.rs:70 | grain |
| realm/relations.rs:315 | {} for {} |
| realm/relations.rs:348 | marr |
| realm/relations.rs:433 | the realm of {} fell |
| realm/relations.rs:439 | ally |
| realm/relations.rs:548 | famine |
| realm/relations.rs:551 | plague |
| realm/relations.rs:553 | burned |
| realm/sites.rs:27 | hamlet |
| realm/sites.rs:28 | village |
| realm/sites.rs:29 | town |
| realm/sites.rs:30 | mine |
| realm/sites.rs:385 | site |
| realm/sites.rs:464 | rare |
| realm/sites.rs:491 | burned |
| realm/sites.rs:616 | legendary |
| realm/sites.rs:657 | the seam gave out |
| realm/sites.rs:659 | hunger emptied it |
| realm/sites.rs:674 | they went back to their kin |
| realm/sites.rs:795 | rare |
| realm/sites.rs:871 | suffix |
| realm/stories.rs:147 | battle |
| realm/stories.rs:246 | hunger |
| realm/stories.rs:248 | sickness |
| realm/stories.rs:286 | war |
| realm/stories.rs:313 | war |
| realm/stories.rs:320 | war |
| realm/stories.rs:338 | god:{domain} |
| realm/stories.rs:423 | a place now forgotten |
| realm/stories.rs:429 | their people |
| realm/stories.rs:434 | their enemies |
| realm/stories.rs:441 | At {site} the {us} beat the {foe}, and {h} fell winning it |
| realm/stories.rs:442 | At {site} the {us} beat the {foe} |
| realm/stories.rs:444 | At {site} the gods gave the {us} the day over the {foe} |
| realm/stories.rs:447 | At {site} the {us} were beaten by the {foe} |
| realm/stories.rs:449 | At {site} the {us} were sold to the {foe} by {t} |
| realm/stories.rs:450 | At {site} the {us} were betrayed to the {foe} |
| realm/stories.rs:454 | At {site} one of the {us} was lost to a hard time |
| realm/stories.rs:456 | At {site} {} of the {us} were lost to a hard time |
| realm/stories.rs:460 | {h} fell at {site} so the {us} could keep it |
| realm/stories.rs:461 | At {site} the {us} lost what they had to the {foe} |
| realm/stories.rs:462 | The {us} mourn {site} |
| realm/stories.rs:465 | A curse fell on {site}: {} of the {us} who lived there were lost |
| realm/stories.rs:468 | A curse fell on {site} and the {us} who lived there |
| realm/stories.rs:470 | {h} led the {us} to found {site} |
| realm/stories.rs:471 | The {us} went out and founded {site} |
| realm/stories.rs:473 | The {us} were driven out to {site} |
| realm/war.rs:62 | war |
| realm/war.rs:151 | an old grudge over {place} |
| realm/war.rs:153 | both had outgrown their country |
| realm/war.rs:155 | both held that force answers force |
| realm/war.rs:157 | a quarrel over the border |
| realm/war.rs:191 | the realm of {} fell |
| realm/war.rs:197 | peace was made |
| realm/war.rs:203 | peace was made |
| realm/war.rs:295 | fell at {place} |
| realm/war.rs:303 | fell in battle |
| realm/war.rs:330 | their home was taken by {} |
| realm/war.rs:340 | its seat was taken by {} |
| realm/war.rs:352 | burned in the war between {} and {} |
| save/migrate.rs:14 | format 1 saves come from the pre-release build and cannot be loaded |
| save/migrate.rs:19 | cannot migrate downward from {from} to {to} |
| save/migrate.rs:25 | no migration step from format {v} to {} |
| save/mod.rs:92 | world.bin |
| save/mod.rs:93 | chronicle.sqlite |
| save/mod.rs:109 | manifest.json |
| save/mod.rs:162 | manifest.json |
| save/mod.rs:162 | manifest missing |
| save/mod.rs:164 | not an Ostrog save |
| save/mod.rs:168 | save format {} is newer than this game understands ({}); update the game |
| save/mod.rs:174 | world.bin |
| save/mod.rs:174 | world.bin missing |
| save/mod.rs:176 | chronicle.sqlite |
| save/mod.rs:176 | chronicle missing |
| save/mod.rs:178 | world.bin does not match manifest (corrupt or interrupted write) |
| save/mod.rs:181 | chronicle.sqlite does not match manifest (corrupt or interrupted write) |
| save/mod.rs:183 | chronicle.sqlite |
| save/mod.rs:184 | the save's chronicle could not be read |
| save/mod.rs:188 | chronicle is ahead of the world ({} > {}): the files are from different saves |
| save/mod.rs:229 | world.bin |
| save/mod.rs:238 | the save orders unknown recipe {id}; it was edited or comes from a newer game |
| save/mod.rs:242 | manifest seed {} disagrees with world seed {} |
| save/mod.rs:249 | manifest tick {} disagrees with world tick {} |
| save/mod.rs:257 | chronicle.sqlite |
| save/mod.rs:258 | the save's chronicle could not be read |
| save/mod.rs:265 | chronicle is ahead of the world ({} > {}) |
| save/mod.rs:298 | the chronicle stayed locked for a second |
| save/mod.rs:309 | the save's path is not valid Unicode |
| save/mod.rs:311 | file:// |
| save/mod.rs:320 | %{b:02X} |
| save/mod.rs:323 | ?mode=ro&immutable=1 |
| save/mod.rs:330 | {}.{i}.hfsave |
| save/snapshot.rs:82 | crate::policy::DecisionPolicy::is_baseline |
| save/snapshot.rs:83 | crate::policy::deserialize |
| save/snapshot.rs:91 | crate::storyteller::Storyteller::is_unread |
| systems/act.rs:109 | path blocked |
| systems/act.rs:117 | the shelter was no longer usable |
| systems/act.rs:132 | did not arrive |
| systems/act.rs:214 | selected water is unavailable |
| systems/act.rs:289 | food gone |
| systems/act.rs:317 | food moved |
| systems/act.rs:333 | eat |
| systems/act.rs:407 | nothing to gather |
| systems/act.rs:416 | recognized a poisonous plant |
| systems/act.rs:457 | forage |
| systems/act.rs:469 | forage |
| systems/act.rs:551 | {oname} was in the bed |
| systems/act.rs:553 | the bed was taken |
| systems/act.rs:609 | they left |
| systems/act.rs:907 | a poisoning from {} |
| systems/act.rs:966 | bed |
| systems/act.rs:966 | hard ground |
| systems/act.rs:1064 | it was not there |
| systems/act.rs:1077 | food gone |
| systems/act.rs:1085 | food already claimed |
| systems/act.rs:1091 | they were gone |
| systems/act.rs:1095 | lost sight of the recipient |
| systems/act.rs:1120 | food already claimed |
| systems/act.rs:1131 | food moved |
| systems/act.rs:1152 | they had gone on |
| systems/act.rs:1157 | food gone |
| systems/act.rs:1399 | recognized a poisonous plant |
| systems/act.rs:1400 | conversation declined |
| systems/act.rs:1401 | conversation interrupted |
| systems/animals.rs:224 | animals.wolf_leader_hunts_deer |
| systems/animals.rs:333 | nearby person |
| systems/animals.rs:335 | nearby predator |
| systems/animals.rs:340 | carrion |
| systems/animals.rs:379 | animals.pack_hunts |
| systems/animals.rs:406 | brought down by wolves |
| systems/animals.rs:413 | brought down by wolves |
| systems/animals.rs:428 | taken by a wolf |
| systems/animals.rs:430 | taken by a fox |
| systems/animals.rs:729 | engulfed by {name} |
| systems/animals.rs:797 | squeezed through |
| systems/animals.rs:806 | climbed up |
| systems/animals.rs:810 | climbed down |
| systems/animals.rs:822 | squeezed through |
| systems/animals.rs:943 | animals.hunts_at_night |
| systems/animals.rs:978 | animals.breach_beast_hunts |
| systems/animals.rs:1013 | animals.crawler_hunts |
| systems/animals.rs:1042 | animals.blind_bear_hunts |
| systems/animals.rs:1085 | animals.bear_goes_for_someone |
| systems/animals.rs:1137 | animals.target_stands_ground |
| systems/animals.rs:1145 | mauled by a bear |
| systems/animals.rs:1147 | torn by the beast from below |
| systems/animals.rs:1149 | bitten by the pale crawler |
| systems/animals.rs:1151 | mauled by the blind bear of the deep |
| systems/animals.rs:1154 | seized by the cave crocodile |
| systems/animals.rs:1155 | bitten by a wolf |
| systems/animals.rs:1194 | animals.bear_breaks_bone |
| systems/animals.rs:1274 | after it went for {who} |
| systems/animals.rs:1285 | Great |
| systems/animals.rs:1285 | Big |
| systems/animals.rs:1285 | Broad |
| systems/animals.rs:1285 | Tall |
| systems/animals.rs:1285 | Huge |
| systems/animals.rs:1285 | Old |
| systems/animals.rs:1288 | Grey |
| systems/animals.rs:1288 | Black |
| systems/animals.rs:1288 | Old |
| systems/animals.rs:1288 | Torn |
| systems/animals.rs:1288 | Red |
| systems/animals.rs:1288 | Lame |
| systems/animals.rs:1288 | Scar |
| systems/animals.rs:1288 | Long |
| systems/animals.rs:1288 | White |
| systems/animals.rs:1288 | Hollow |
| systems/animals.rs:1292 | paw |
| systems/animals.rs:1292 | back |
| systems/animals.rs:1292 | hide |
| systems/animals.rs:1292 | claw |
| systems/animals.rs:1292 | maw |
| systems/animals.rs:1293 | paw |
| systems/animals.rs:1293 | back |
| systems/animals.rs:1293 | maw |
| systems/animals.rs:1293 | claw |
| systems/animals.rs:1294 | maw |
| systems/animals.rs:1294 | tail |
| systems/animals.rs:1294 | scale |
| systems/animals.rs:1294 | jaw |
| systems/animals.rs:1295 | jaw |
| systems/animals.rs:1295 | fang |
| systems/animals.rs:1295 | tooth |
| systems/animals.rs:1295 | coat |
| systems/animals.rs:1295 | ear |
| systems/animals.rs:1295 | flank |
| systems/animals.rs:1343 | a {kind} bigger than any {seen_by} had seen |
| systems/animals.rs:1416 | animals.old_age |
| systems/animals.rs:1423 | old age |
| systems/animals.rs:1433 | animals.breeds |
| systems/animals.rs:1455 | old age |
| systems/animals.rs:1751 | animals.slime_stays |
| systems/animals.rs:1843 | taken by a centipede |
| systems/arms.rs:137 | of unknown make |
| systems/arms.rs:197 | brought down game |
| systems/arms.rs:198 | fed its people through a winter of hunts |
| systems/arms.rs:199 | was a hunter's spear twenty times over |
| systems/arms.rs:203 | drew a stranger's blood |
| systems/arms.rs:204 | was raised against strangers five times |
| systems/arms.rs:205 | held off raiders ten times |
| systems/arms.rs:221 | turned a blow meant for its wearer |
| systems/arms.rs:222 | took five blows and held |
| systems/arms.rs:223 | took ten blows and held |
| systems/arms.rs:277 | worn out |
| systems/beliefs.rs:248 | starvation |
| systems/bring.rs:159 | take what they picked to the store |
| systems/childhood.rs:129 | childhood.step |
| systems/combat.rs:43 | on the hunt |
| systems/combat.rs:112 | combat.blow_lands |
| systems/combat.rs:129 | combat.armour_turns_blow |
| systems/combat.rs:150 | combat.unarmed_cuts |
| systems/combat.rs:183 | by a spear {why} |
| systems/combat.rs:235 | fighting off a beast |
| systems/combat.rs:243 | killed |
| systems/combat.rs:244 | {how} by {name} |
| systems/combat.rs:321 | torn by a beast in the night |
| systems/conscience.rs:111 | after the quarrel |
| systems/conscience.rs:112 | by their own blow |
| systems/conscience.rs:126 | regretted quarrelling with {name} |
| systems/conscience.rs:128 | {name} was {} {} |
| systems/conscience.rs:130 | all along |
| systems/conscience.rs:134 | told themselves {name} had it coming |
| systems/conscience.rs:136 | {name} was {}{}, but they would not own the quarrel |
| systems/conscience.rs:138 |  {t} |
| systems/crafts.rs:133 | worked out by trying |
| systems/crafts.rs:170 | does not trust {teacher_name} |
| systems/crafts.rs:177 | remembers {teacher_name} too well |
| systems/crafts.rs:180 | would rather not be tied to a bench |
| systems/crafts.rs:183 | will not work beside {teacher_name} all day |
| systems/crafts.rs:253 | dead |
| systems/crafts.rs:258 | gone to {} |
| systems/crafts.rs:260 | gone from the region |
| systems/crafts.rs:263 | gone |
| systems/crafts.rs:377 | refused to learn {} from {} |
| systems/crafts.rs:385 | taught by {} |
| systems/culture.rs:228 | how their people tell it: {telling} |
| systems/culture.rs:320 | one who is gone |
| systems/culture.rs:350 | how {dname} {said} |
| systems/culture.rs:362 | told by {tname} at the hearth |
| systems/culture.rs:370 | the tale that {} |
| systems/culture.rs:392 | how they came to hold that {} |
| systems/culture.rs:395 | what they remember of the other side of the portal |
| systems/culture.rs:447 | Since the night {tname} told {what} by the hearth, we gather there at dusk. |
| systems/culture.rs:706 | hold that {} |
| systems/culture.rs:969 | first |
| systems/culture.rs:970 | second |
| systems/culture.rs:971 | third |
| systems/culture.rs:972 | fourth |
| systems/culture.rs:973 | fifth |
| systems/culture.rs:974 | {n}th |
| systems/culture.rs:995 | starvation |
| systems/culture.rs:1226 | ale |
| systems/culture.rs:1228 | berry wine |
| systems/culture.rs:1231 | drunk |
| systems/culture.rs:1270 | kept the region fed |
| systems/culture.rs:1271 | stood against strangers |
| systems/culture.rs:1272 | saw the dead laid to rest |
| systems/culture.rs:1273 | stood by the hurt and the lonely |
| systems/decide.rs:206 | someone |
| systems/decide.rs:210 | search_for_the_lost |
| systems/decide.rs:211 | look for the missing on less explored ground near {at} |
| systems/decide.rs:214 | search_for_the_lost |
| systems/decide.rs:215 | go looking for one of the lost near {at} |
| systems/decide.rs:223 | food |
| systems/decide.rs:224 | go_for_meals |
| systems/decide.rs:224 | eat the {kind} at {at} |
| systems/decide.rs:226 | go_for_meals |
| systems/decide.rs:226 | gather food at {at} |
| systems/decide.rs:227 | sleep |
| systems/decide.rs:227 | sleep in the bed at {at} |
| systems/decide.rs:228 | sleep |
| systems/decide.rs:228 | sleep under cover at {at} |
| systems/decide.rs:229 | sleep |
| systems/decide.rs:229 | sleep where they are |
| systems/decide.rs:230 | keep_watch |
| systems/decide.rs:230 | keep the night watch at {at} |
| systems/decide.rs:231 | talk |
| systems/decide.rs:231 | talk with {} |
| systems/decide.rs:232 | bring_news |
| systems/decide.rs:232 | find {} and tell them |
| systems/decide.rs:233 | wander |
| systems/decide.rs:233 | wander toward {at} |
| systems/decide.rs:234 | visit_home |
| systems/decide.rs:234 | revisit the old camp at {at} |
| systems/decide.rs:235 | investigate |
| systems/decide.rs:235 | {} at {at} |
| systems/decide.rs:236 | keep_together |
| systems/decide.rs:236 | walk with a purpose to {at} |
| systems/decide.rs:238 | stock_the_store |
| systems/decide.rs:239 | gather a promised portion at {at} |
| systems/decide.rs:241 | stock_the_store |
| systems/decide.rs:241 | gather for the store at {at} |
| systems/decide.rs:242 | rest_a_moment |
| systems/decide.rs:242 | rest a moment |
| systems/decide.rs:249 | work |
| systems/decide.rs:250 | work |
| systems/decide.rs:250 | work: {what} |
| systems/decide.rs:252 | cool_off |
| systems/decide.rs:252 | rest out of the heat at {at} |
| systems/decide.rs:253 | keep_warm |
| systems/decide.rs:253 | get warm or under a roof at {at} |
| systems/decide.rs:255 | fight_fire |
| systems/decide.rs:256 | fight the fire at {at} by {} |
| systems/decide.rs:258 | flee_fire |
| systems/decide.rs:258 | get away from the fire to {at} |
| systems/decide.rs:259 | tend |
| systems/decide.rs:259 | tend {} |
| systems/decide.rs:260 | confront |
| systems/decide.rs:260 | go after {} |
| systems/decide.rs:261 | welcome |
| systems/decide.rs:261 | go out to the strangers' camp at {at} |
| systems/decide.rs:262 | study |
| systems/decide.rs:262 | study the old thing at {at} |
| systems/decide.rs:269 | thing |
| systems/decide.rs:270 | chore |
| systems/decide.rs:270 | mend the worn {what} at {at} |
| systems/decide.rs:273 | chore |
| systems/decide.rs:274 | carry spoiled food from {at} to the midden at {to} |
| systems/decide.rs:277 | chore |
| systems/decide.rs:278 | take what they picked to the store at {to} |
| systems/decide.rs:281 | chore |
| systems/decide.rs:281 | mend the worn tool at {at} |
| systems/decide.rs:284 | chore |
| systems/decide.rs:284 | sweep the floor of the house at {at} |
| systems/decide.rs:286 | avenge |
| systems/decide.rs:286 | go after {} |
| systems/decide.rs:287 | answer_a_cry |
| systems/decide.rs:287 | go toward {}'s cry |
| systems/decide.rs:288 | hearth |
| systems/decide.rs:288 | sit at the hearth at {at} |
| systems/decide.rs:290 | study_the_stone |
| systems/decide.rs:291 | sit by the portal stone at {at} |
| systems/decide.rs:293 | drink |
| systems/decide.rs:293 | drink at {at} |
| systems/decide.rs:295 | visit_grave |
| systems/decide.rs:296 | stand at {}'s grave at {at} |
| systems/decide.rs:299 | look_at_grave |
| systems/decide.rs:300 | go and see whose grave is at {at} |
| systems/decide.rs:302 | give_food |
| systems/decide.rs:302 | take food to {} |
| systems/decide.rs:304 | fetch_treasure |
| systems/decide.rs:305 | fetch back their treasure at {at} |
| systems/decide.rs:691 | a cry from one of their own |
| systems/decide.rs:704 | interrupted by {by} |
| systems/decide.rs:762 | interrupted by {by} |
| systems/decide.rs:801 | plan or reservation unavailable |
| systems/decide.rs:844 | ambition |
| systems/decide.rs:845 | unfinished intention |
| systems/decide.rs:846 | anticipated cost |
| systems/decide.rs:847 | experience |
| systems/decide.rs:848 | personal strategy |
| systems/decide.rs:854 | {name} {delta:+.3} |
| systems/decide.rs:859 | estimated {} min, risk {:.0}% |
| systems/decide.rs:872 | wanted a change after repeated successes |
| systems/decide.rs:874 | tried a close alternative |
| systems/decide.rs:898 | went for {} |
| systems/decide.rs:900 | remembering good meals of it |
| systems/decide.rs:902 | though not fond of it |
| systems/decide.rs:936 | went to greet {name}, back from the road |
| systems/decide.rs:937 | glad to see them home |
| systems/decide.rs:966 | sought out {name} |
| systems/decide.rs:967 | a good friend |
| systems/decide.rs:993 | went after the strangers |
| systems/decide.rs:1007 | went out to the strangers' camp |
| systems/decide.rs:1050 | someone |
| systems/decide.rs:1057 | set out to look for {name} |
| systems/decide.rs:1058 | word came they were seen that way |
| systems/decide.rs:1206 | nobody else was doing anything |
| systems/decide.rs:1208 | they knew how, and believe {} |
| systems/decide.rs:1211 | they knew how |
| systems/decide.rs:1228 | went to fight the fire by {} |
| systems/decide.rs:1265 | went after {bname} |
| systems/decide.rs:1266 | it has hurt {hurt} people |
| systems/decide.rs:1465 | interrupted |
| systems/decide.rs:1465 | needs break |
| systems/decide.rs:1495 | a fire in sight |
| systems/decide.rs:1496 | a fight in sight |
| systems/decide.rs:1497 | a raider in sight |
| systems/decide.rs:1498 | someone dear home from the road |
| systems/decide.rs:1499 | something better to do |
| systems/decide.rs:1559 | starving |
| systems/decide.rs:1561 | parched |
| systems/decide.rs:1563 | exhausted |
| systems/decide.rs:1565 | cold in their sleep |
| systems/decide.rs:1567 | freezing |
| systems/decide.rs:1569 | a pressing need |
| systems/decide.rs:1584 | {}h {:02}m from now |
| systems/decide.rs:1591 | found no way to ({x},{y},{z}); not trying it again for {when} |
| systems/decide.rs:1596 | found no drink standing at ({x},{y},{z}); not going there for water for {when} |
| systems/decide.rs:1601 | gave up on {} for now; back to it {when} |
| systems/decide.rs:1641 | set out to fish on the ice |
| systems/decide.rs:1642 | though afraid of it, with nothing else to eat |
| systems/decide.rs:1732 | found |
| systems/decide.rs:1734 | wet_route_rejected |
| systems/decide.rs:1736 | no_path |
| systems/decide.rs:1763 | wet_route_rejected |
| systems/decide.rs:1765 | no path |
| systems/decide.rs:1933 | the stores are ours |
| systems/decide.rs:2074 | decide.choose_band |
| systems/decide.rs:2354 | failed |
| systems/decide.rs:2354 | no wood source remains |
| systems/decide.rs:2366 | work busy |
| systems/decide.rs:2368 | work not planned |
| systems/decide.rs:2370 | working |
| systems/decide.rs:2441 | found |
| systems/decide.rs:2441 | no_path |
| systems/decide.rs:2446 | no path |
| systems/decide.rs:2457 | started |
| systems/decide.rs:2653 | ran toward {name}'s cry |
| systems/decide.rs:2655 | their child cried out |
| systems/decide.rs:2657 | someone dear to them cried out |
| systems/decide.rs:3325 | no way there they know of |
| systems/decide.rs:3340 | no way there they know of |
| systems/decide.rs:3369 | no way there they know of |
| systems/decide.rs:3371 | in the flood's way |
| systems/decide.rs:3377 | found no way there lately |
| systems/decide.rs:3593 | recent failed approach |
| systems/decide.rs:3594 | the ground there is under water |
| systems/decide.rs:3595 | someone else is already at it |
| systems/decide.rs:3598 | off work since they broke down |
| systems/decide.rs:3600 | weighs nothing now |
| systems/decide.rs:3629 | target |
| systems/decide.rs:3629 | aim |
| systems/decide.rs:3629 | belief |
| systems/decide.rs:3630 | duration_ticks |
| systems/decide.rs:3630 | risk |
| systems/decide.rs:3630 | rejected |
| systems/decide.rs:3631 | base |
| systems/decide.rs:3631 | emotion |
| systems/decide.rs:3631 | gate |
| systems/decide.rs:3631 | learned |
| systems/decide.rs:3631 | fear |
| systems/decide.rs:3632 | mood |
| systems/decide.rs:3632 | temperament |
| systems/decide.rs:3632 | vocation |
| systems/decide.rs:3632 | terms |
| systems/decide.rs:3632 | recall |
| systems/decide.rs:5333 | hunger |
| systems/decide.rs:5338 | thirst |
| systems/decide.rs:5343 | tiredness |
| systems/decide.rs:5348 | days of food in store |
| systems/decide.rs:5354 | exposed to rain |
| systems/decide.rs:5356 | night near with no bed or roof |
| systems/decide.rs:5362 | arrival urge |
| systems/decide.rs:5367 | leisure weight |
| systems/decide.rs:5376 | nothing |
| systems/expedition.rs:193 | to trade {} at {} |
| systems/expedition.rs:195 | to find {} |
| systems/expedition.rs:196 | to fetch {} from {} |
| systems/expedition.rs:214 | set out {label} |
| systems/expedition.rs:292 | nobody came to the gathering; the journey was given up |
| systems/expedition.rs:296 | returned |
| systems/expedition.rs:349 | home, day |
| systems/expedition.rs:349 | day |
| systems/expedition.rs:360 | {} {}: robbed on the road, lost {} {} |
| systems/expedition.rs:368 | {} {}: waylaid, but had nothing to take |
| systems/expedition.rs:377 | {} {}: a fall on bad ground hurt {} |
| systems/expedition.rs:383 | {} {}: lost the way in fog |
| systems/expedition.rs:392 | expedition.travel_day |
| systems/expedition.rs:403 | day {}: {} was lost on the road |
| systems/expedition.rs:425 | expedition.travel_day.2 |
| systems/expedition.rs:449 | {} {}: {} gathered {} {} by the way |
| systems/expedition.rs:499 | at {}: nothing left to trade |
| systems/expedition.rs:543 | at {}: traded {} {} for {} |
| systems/expedition.rs:548 | nothing |
| systems/expedition.rs:564 | reached {}, a {}: they have {} |
| systems/expedition.rs:585 | found the road again |
| systems/expedition.rs:595 | expedition.travel_day.3 |
| systems/expedition.rs:602 | no food and no road; nothing more was heard |
| systems/expedition.rs:679 | lost on the road |
| systems/expedition.rs:721 | caravan |
| systems/expedition.rs:747 | lost |
| systems/expedition.rs:747 | robbed |
| systems/expedition.rs:747 | hurt |
| systems/expedition.rs:787 | the road to {site_name} |
| systems/feel.rs:366 | born |
| systems/feel.rs:366 | joined |
| systems/feel.rs:366 | recovered |
| systems/feel.rs:366 | returned |
| systems/feel.rs:366 | came_back |
| systems/feel.rs:366 | paired |
| systems/feel.rs:369 | raided |
| systems/feel.rs:369 | strangers_sighted |
| systems/feel.rs:369 | besieged |
| systems/feel.rs:369 | captured |
| systems/feel.rs:369 | rose |
| systems/feel.rs:372 | breached |
| systems/feel.rs:372 | cavern_found |
| systems/feel.rs:372 | shifted |
| systems/fuel.rs:150 | hearth fuel |
| systems/fuel.rs:182 | lamp fuel |
| systems/hazards.rs:318 | spread |
| systems/hazards.rs:341 | spreading to the houses |
| systems/hazards.rs:481 | roof |
| systems/hazards.rs:519 | the  |
| systems/hazards.rs:526 | burned |
| systems/hazards.rs:567 | the  |
| systems/hazards.rs:574 | burned |
| systems/hazards.rs:604 | hazards.fire_step |
| systems/hazards.rs:622 | from the hearth |
| systems/hazards.rs:636 | hazards.fire_step.2 |
| systems/hazards.rs:645 | hazards.fire_step.3 |
| systems/hazards.rs:656 | by lightning |
| systems/hazards.rs:691 | hazards.fire_step.4 |
| systems/hazards.rs:703 | spread |
| systems/hazards.rs:738 | in the fire |
| systems/hazards.rs:755 | in the fire |
| systems/hazards.rs:1109 | made for higher ground |
| systems/hazards.rs:1109 | the water was rising |
| systems/hazards.rs:1111 | responded to dangerous water by moving to safety |
| systems/hazards.rs:1112 | they noticed dangerous water |
| systems/hazards.rs:1237 | drowned in the flood |
| systems/hazards.rs:1239 | drowned in the flooded workings |
| systems/hazards.rs:1689 | from the cold |
| systems/hazards.rs:1697 | froze |
| systems/hazards.rs:1705 | below ground |
| systems/hazards.rs:1708 | hearth |
| systems/hazards.rs:1709 | roofed, no hearth |
| systems/hazards.rs:1710 | roofed, open side |
| systems/hazards.rs:1718 | tent/nest |
| systems/hazards.rs:1720 | open |
| systems/health.rs:101 | human |
| systems/health.rs:101 | hollin |
| systems/health.rs:171 | head ({} lost) |
| systems/health.rs:382 | starving |
| systems/health.rs:387 | starving |
| systems/health.rs:391 | starving |
| systems/health.rs:391 | drying out |
| systems/health.rs:438 | {}, {why} |
| systems/health.rs:658 | bled out |
| systems/health.rs:664 | poisoning |
| systems/health.rs:664 | fever |
| systems/health.rs:688 | bled out |
| systems/health.rs:691 | fever |
| systems/health.rs:754 | taken to save them |
| systems/health.rs:881 | a made limb |
| systems/health.rs:883 | a wooden leg |
| systems/health.rs:885 | a wooden hand |
| systems/learn.rs:69 | from watching {dname} |
| systems/learn.rs:482 | from watching {dname} |
| systems/life.rs:230 | worn out |
| systems/life.rs:286 | worn |
| systems/life.rs:314 | starvation |
| systems/life.rs:372 | thirst |
| systems/life.rs:516 | of unknown make |
| systems/life.rs:519 | was given by {} at a pairing |
| systems/life.rs:663 | life.births |
| systems/life.rs:706 | life.aging |
| systems/life.rs:713 | old age |
| systems/life.rs:849 | none of their own people |
| systems/midden.rs:148 | carry spoiled food to the midden |
| systems/moods.rs:55 | as {master}, {craft}, taught them |
| systems/moods.rs:58 | smith |
| systems/moods.rs:62 | remembering {child}, their child |
| systems/moods.rs:69 | remembering {sibling}, who died of {cause} |
| systems/moods.rs:76 | remembering {parent}, who died of {cause} |
| systems/moods.rs:124 | remembering {name}, who died of {cause} |
| systems/moods.rs:126 | remembering {name}, who died here |
| systems/moods.rs:316 | moods.step |
| systems/moods.rs:392 | made in a fey mood, {} |
| systems/moods.rs:394 | a figure of {}, made in a fey mood, {} |
| systems/movement.rs:175 | fell through the floor |
| systems/movement.rs:252 | slipped going down and fell |
| systems/movement.rs:338 | movement.fall |
| systems/movement.rs:347 | fell |
| systems/movement.rs:358 | movement.fall.2 |
| systems/moving.rs:31 | old age |
| systems/moving.rs:59 | strangers from {} took from the store |
| systems/moving.rs:64 | the rock came down |
| systems/moving.rs:68 | the deep broke through |
| systems/moving.rs:94 | of  |
| systems/moving.rs:95 | {name} died {how} |
| systems/moving.rs:97 | {name} was {how} |
| systems/moving.rs:106 | beyond the region |
| systems/moving.rs:183 |  died  |
| systems/moving.rs:183 |  was  |
| systems/moving.rs:223 | no water within a long walk of home, and the well they dug found none |
| systems/moving.rs:226 | {}: {} hard things in two seasons |
| systems/moving.rs:311 | to move camp to a better place in the region |
| systems/moving.rs:313 | to leave the region |
| systems/moving.rs:356 | went with {leader_name} |
| systems/moving.rs:358 | thinks well of {leader_name} |
| systems/moving.rs:360 | has had enough of this place |
| systems/moving.rs:365 | stayed |
| systems/moving.rs:367 | will not leave the graves of their own |
| systems/moving.rs:369 | does not trust {leader_name} |
| systems/moving.rs:371 | this is home |
| systems/moving.rs:373 | saw no reason to go |
| systems/moving.rs:575 | four |
| systems/moving.rs:576 | five |
| systems/moving.rs:577 | six |
| systems/moving.rs:578 | seven |
| systems/moving.rs:579 | eight |
| systems/moving.rs:580 | nine |
| systems/moving.rs:581 | ten |
| systems/moving.rs:611 | left the region for {to} |
| systems/moving.rs:622 | #last |
| systems/moving.rs:629 | died out |
| systems/moving.rs:631 | died out ({d}) |
| systems/moving.rs:663 | {}: they {how}. |
| systems/moving.rs:666 |  /  |
| systems/perceive.rs:645 | item |
| systems/perceive.rs:648 | food |
| systems/perceive.rs:653 | meal |
| systems/perceive.rs:657 | stench |
| systems/perceive.rs:743 | fruit |
| systems/perceive.rs:743 | structure |
| systems/perceive.rs:748 | fruit |
| systems/perceive.rs:753 | creature |
| systems/perceive.rs:756 | creature |
| systems/perceive.rs:765 | activity |
| systems/perceive.rs:944 | water |
| systems/perceive.rs:946 | water |
| systems/perceive.rs:1278 | old age |
| systems/perceive.rs:1278 | starvation |
| systems/perceive.rs:1278 | thirst |
| systems/perceive.rs:1278 | fever |
| systems/perceive.rs:1278 | poisoning |
| systems/perceive.rs:1278 | bled out |
| systems/perceive.rs:1278 | froze |
| systems/perceive.rs:1279 | turned to stone |
| systems/perceive.rs:1463 | cry · low interest |
| systems/perceive.rs:1464 | cry · curiosity |
| systems/perceive.rs:1465 | cry · concern |
| systems/perceive.rs:1466 | cry |
| systems/perceive.rs:1469 | cry |
| systems/perceive.rs:1475 | singing |
| systems/perceive.rs:1477 | workshop |
| systems/plants.rs:271 | plants.step |
| systems/projects.rs:28 | a carpenter's bench |
| systems/projects.rs:29 | a loom |
| systems/projects.rs:30 | a smelter |
| systems/projects.rs:31 | an anvil |
| systems/projects.rs:32 | a kiln |
| systems/projects.rs:33 | a workshop |
| systems/projects.rs:58 | carve |
| systems/projects.rs:59 | brew |
| systems/projects.rs:60 | workshops |
| systems/projects.rs:61 | journey |
| systems/projects.rs:62 | arms |
| systems/projects.rs:63 | home |
| systems/projects.rs:64 | shelter |
| systems/projects.rs:65 | wall |
| systems/projects.rs:66 | shrine |
| systems/projects.rs:67 | well |
| systems/projects.rs:68 | channel |
| systems/projects.rs:69 | move |
| systems/projects.rs:166 | , as {n} taught them |
| systems/projects.rs:310 | the way of {}, as {} did it |
| systems/projects.rs:320 | remembers it: {line} |
| systems/projects.rs:321 | is the last who knows it: {line} |
| systems/projects.rs:328 | to carve it into a wall |
| systems/projects.rs:377 | holds that {}{} |
| systems/projects.rs:386 | to brew from the full store |
| systems/projects.rs:426 | the carpenter |
| systems/projects.rs:434 | the smith |
| systems/projects.rs:441 | the smith |
| systems/projects.rs:483 | learned the craft from {master}, {craft} |
| systems/projects.rs:486 | is a good hand at {} |
| systems/projects.rs:488 | building |
| systems/projects.rs:490 | making things |
| systems/projects.rs:506 | to build {} |
| systems/projects.rs:575 | holds that {}{}, with strangers from {band} taking from the store |
| systems/projects.rs:584 | to make spears |
| systems/projects.rs:717 | {why}; {name} has {} to spare |
| systems/projects.rs:726 | to fetch {} from {name} |
| systems/projects.rs:744 | thinks {name} will pay for their {} |
| systems/projects.rs:760 | projects.journey |
| systems/projects.rs:772 | wants to see what lies at {name} |
| systems/projects.rs:801 | to lead a party out of the region |
| systems/projects.rs:887 | slept on the ground, {everyone} of them and {places} places to sleep |
| systems/projects.rs:889 | caught in the rain, {everyone} of them and {places} places to sleep |
| systems/projects.rs:904 | , little building stock and more practice mining than building |
| systems/projects.rs:911 | to build {} |
| systems/projects.rs:945 | took from the store |
| systems/projects.rs:949 | strangers from  |
| systems/projects.rs:950 |  took from the store |
| systems/projects.rs:992 | holds that {}{}, with strangers from {band} taking from the store |
| systems/projects.rs:1000 | is a careful one, with strangers from {band} taking from the store |
| systems/projects.rs:1009 | to dig a shelter for the stores |
| systems/projects.rs:1043 | took from the store |
| systems/projects.rs:1047 | strangers from  |
| systems/projects.rs:1048 |  took from the store |
| systems/projects.rs:1056 | strangers are a danger |
| systems/projects.rs:1057 | beyond the region |
| systems/projects.rs:1092 | holds that {}{}, with strangers from {band} taking from the store |
| systems/projects.rs:1100 | is a careful one, with strangers from {band} taking from the store |
| systems/projects.rs:1109 | to raise a wall round the houses |
| systems/projects.rs:1166 | remembers the shrine they had: {why} |
| systems/projects.rs:1169 | holds that {}{}, and the observances want a place |
| systems/projects.rs:1181 | to raise a shrine |
| systems/projects.rs:1231 | the nearest water is {d} paces from home |
| systems/projects.rs:1232 | there is no water within a long walk of home |
| systems/projects.rs:1239 | to dig a well |
| systems/projects.rs:1271 | the field is dry and water lies {} paces off |
| systems/projects.rs:1278 | to dig a channel to the field |
| systems/projects.rs:1328 | the walls want stone and no rock face is within reach |
| systems/projects.rs:1333 | the building wants timber and no tree stands within reach |
| systems/rescue.rs:171 | climbed down |
| systems/rescue.rs:172 | there was no other way home |
| systems/rescue.rs:217 | lifted {name} down |
| systems/rescue.rs:218 | {name} could not climb down alone |
| systems/rites.rs:81 | nobody of their people was left |
| systems/rites.rs:85 | nobody came to them in a day |
| systems/rites.rs:321 | snow spoiled the pyre |
| systems/rites.rs:322 | snow hampered the burial |
| systems/rites.rs:323 | snow marred the rite |
| systems/rites.rs:328 | the rain put out the fire |
| systems/rites.rs:329 | rain hampered the burial |
| systems/rites.rs:330 | rain marred the rite |
| systems/rites.rs:387 | nobody came to stand with them |
| systems/rites.rs:389 | a word was said wrong |
| systems/rites.rs:405 | marred |
| systems/rites.rs:412 | fitting |
| systems/rites.rs:412 | {} stood with them |
| systems/rites.rs:414 | plain |
| systems/rites.rs:416 | plain |
| systems/settlement.rs:873 | , dug down into the ground for want of a rock face |
| systems/settlement.rs:896 | , and no rock face near to dig into nor ground to dig down |
| systems/settlement.rs:1018 | added to |
| systems/settlement.rs:1030 | marked out |
| systems/settlement.rs:2085 | gave up on the {} |
| systems/settlement.rs:2088 | found no place for it on their own ground |
| systems/settlement.rs:2752 | upper room for {} |
| systems/settlement.rs:3190 | walls up |
| systems/settlement.rs:3191 | mended |
| systems/settlement.rs:3192 | roofed |
| systems/settlement.rs:3207 | roofed |
| systems/settlement.rs:3230 | upper room roofed; a way of building upward was learned |
| systems/settlement.rs:3547 | east |
| systems/settlement.rs:3548 | west |
| systems/settlement.rs:3549 | south |
| systems/settlement.rs:3550 | north |
| systems/settlement.rs:5081 | a need for another room |
| systems/settlement.rs:5083 | We build upward when another room is needed, as the upper room at {origin} proved for {why}. |
| systems/settlement.rs:5150 | We {label}, as our first house was built. |
| systems/society.rs:129 | society.newcomers |
| systems/society.rs:163 | society.newcomers.2 |
| systems/society.rs:334 | stay in the region |
| systems/society.rs:335 | no parent is leaving with them |
| systems/society.rs:372 | stay in the region |
| systems/society.rs:373 | found no way out |
| systems/society.rs:581 | carried off |
| systems/society.rs:721 | they hold that other kinds are best kept apart, and most here are {plural} |
| systems/society.rs:733 | strangers are not taken in |
| systems/society.rs:751 | there is not enough food to share |
| systems/society.rs:912 | hunger and bad blood |
| systems/society.rs:914 | bad blood between the factions |
| systems/society.rs:940 | society.split_off |
| systems/society.rs:1046 | {:?} a{} b{} |
| systems/society.rs:1103 | trade |
| systems/society.rs:1105 | nothing |
| systems/society.rs:1116 | trade |
| systems/society.rs:1118 | {back} {} |
| systems/society.rs:1146 | {moved} {} |
| systems/society.rs:1211 | trade |
| systems/spoil.rs:128 | rotted |
| systems/spoil.rs:140 | {n} {k} |
| systems/strain.rs:597 | hunger |
| systems/strain.rs:598 | thirst |
| systems/strain.rs:599 | weariness |
| systems/strain.rs:600 | cold |
| systems/strain.rs:601 | loneliness |
| systems/strain.rs:602 | discomfort |
| systems/strain.rs:880 | hunger |
| systems/strain.rs:924 | from {} |
| systems/strain.rs:928 | because they were {} |
| systems/strain.rs:932 | from {n} |
| systems/strain.rs:1011 | eaten in a binge |
| systems/strain.rs:1084 | set by {name} in a rage |
| systems/strain.rs:1181 | wondered where {who} is |
| systems/strain.rs:1182 | the rest of the party is not here |
| systems/strain.rs:1205 | starting a fight |
| systems/strain.rs:1258 | in a fight |
| systems/strain.rs:1283 | in a fight |
| systems/strain.rs:1353 | {}'s {} |
| systems/strain.rs:1395 | breaking the {label} |
| systems/weather.rs:155 | rain |
| systems/weather.rs:156 | snow |
| systems/weather.rs:157 | a storm |
| systems/weather.rs:158 | fog came down |
| systems/weather.rs:159 | the fog lifted |
| systems/weather.rs:160 | the storm passed |
| systems/weather.rs:161 | the snow stopped |
| systems/weather.rs:162 | the rain stopped |
| systems/work.rs:131 | work order gone |
| systems/work.rs:148 | the lamp cannot be lit |
| systems/work.rs:187 | the prey is gone |
| systems/work.rs:196 | the beast wandered off |
| systems/work.rs:198 | the prey got away |
| systems/work.rs:213 | cannot reach the prey |
| systems/work.rs:223 | the site or need has changed |
| systems/work.rs:248 | the site or need has changed |
| systems/work.rs:255 | path blocked |
| systems/work.rs:260 | path blocked |
| systems/work.rs:270 | found len {} |
| systems/work.rs:272 | unreachable |
| systems/work.rs:273 | budget |
| systems/work.rs:300 | found len {} via {} |
| systems/work.rs:302 | unreachable |
| systems/work.rs:303 | budget |
| systems/work.rs:309 | z{z}:{:?} |
| systems/work.rs:313 |   big-budget A*: {big}; reverse: {back}; column at goal {col:?} |
| systems/work.rs:331 | cannot reach |
| systems/work.rs:341 | item gone |
| systems/work.rs:349 | item moved |
| systems/work.rs:362 | the field needs the remaining seed |
| systems/work.rs:407 | no household to fetch for |
| systems/work.rs:411 | no water to fetch |
| systems/work.rs:423 | cannot use the midden |
| systems/work.rs:432 | not at the drop point |
| systems/work.rs:458 | the picked-up load is gone |
| systems/work.rs:474 | nothing carried |
| systems/work.rs:475 | no carried load will do |
| systems/work.rs:476 | cannot tell which carried load to drop |
| systems/work.rs:486 | site gone |
| systems/work.rs:506 | the fire cannot take this fuel |
| systems/work.rs:519 | no workbench for splitting wood |
| systems/work.rs:544 | the site takes none of this load |
| systems/work.rs:559 | delivered |
| systems/work.rs:593 | the stockpile can no longer take this load |
| systems/work.rs:656 | the site or need has changed |
| systems/work.rs:666 | the site or need has changed |
| systems/work.rs:697 | cannot reach |
| systems/work.rs:716 | the prey is gone |
| systems/work.rs:732 | not at the site |
| systems/work.rs:745 | the tool or workbench is unavailable |
| systems/work.rs:756 | no workbench for splitting wood |
| systems/work.rs:762 | the patch no longer needs clearing |
| systems/work.rs:765 | the patch is no longer available |
| systems/work.rs:775 | the field or seed has changed |
| systems/work.rs:803 | the hearth has changed |
| systems/work.rs:807 | the ingredient is gone |
| systems/work.rs:822 | the workstation is gone |
| systems/work.rs:831 | not at the site |
| systems/work.rs:837 | failed |
| systems/work.rs:837 | the fire is out |
| systems/work.rs:842 | materials missing |
| systems/work.rs:848 | not at the site |
| systems/work.rs:852 | failed |
| systems/work.rs:852 | no wood source remains |
| systems/work.rs:913 | work.run |
| systems/work.rs:924 | from a slipped axe |
| systems/work.rs:929 | from falling stone |
| systems/work.rs:934 | at the building site |
| systems/work.rs:962 | no smelter for this batch |
| systems/work.rs:1010 | the site or need has changed |
| systems/work.rs:1013 | completed |
| systems/work.rs:1013 | effect applied |
| systems/work.rs:1021 | failed |
| systems/work.rs:1021 | effect rejected |
| systems/work.rs:1035 | building |
| systems/work.rs:1035 | digging |
| systems/work.rs:1129 | the old region |
| systems/work.rs:1154 | work.study |
| systems/work.rs:1162 | studying the {what} left at {site} |
| systems/work.rs:1361 | work.roof_allows_cut |
| systems/work.rs:1455 | cannot reach |
| systems/work.rs:1455 | cannot reach the prey |
| systems/work.rs:1455 | path blocked |
| systems/work.rs:1463 | the site or need has changed |
| systems/work.rs:1474 | failed |
| systems/work.rs:1517 | from a boar's tusk |
| systems/work.rs:1518 | from a wolf's bite |
| systems/work.rs:1519 | from a bear |
| systems/work.rs:1528 | boar |
| systems/work.rs:1528 | wolf |
| systems/work.rs:1528 | bear |
| systems/work.rs:1550 | tend cycle |
| systems/work.rs:1550 | poultice |
| systems/work.rs:2078 | chop |
| systems/work.rs:2134 | mine |
| systems/work.rs:2136 | iron ore |
| systems/work.rs:2145 | mine |
| systems/work.rs:2147 | copper ore |
| systems/work.rs:2150 | mine |
| systems/work.rs:2160 | mine |
| systems/work.rs:2162 | coal |
| systems/work.rs:2182 | mine |
| systems/work.rs:2190 | mine |
| systems/work.rs:2192 | rough gems |
| systems/work.rs:2203 | mine |
| systems/work.rs:2232 | {f} here |
| systems/work.rs:2251 | {}, a cavern grown with pale fungus{} |
| systems/work.rs:2253 |  around a still pool |
| systems/work.rs:2256 | a cave |
| systems/work.rs:2341 | dig |
| systems/work.rs:2357 | a way down |
| systems/work.rs:2369 | sown |
| systems/work.rs:2395 | dig |
| systems/work.rs:2452 | harvest |
| systems/work.rs:2580 | beating at a fire |
| systems/work.rs:2641 | poultice |
| systems/work.rs:2779 | {n} {} |
| systems/work.rs:2781 |  and  |
| systems/work.rs:2859 | craft |
| systems/work.rs:2868 | craft |
| systems/work.rs:2895 | set with a {gem_name} |
| systems/work.rs:2928 | cook |
| systems/work.rs:2941 | cook |
| systems/work.rs:3007 | work.apply_effect.2 |
| systems/work.rs:3038 | hunted |
| systems/work.rs:3049 | hunt |
| systems/work.rs:3057 | hunt |
| systems/work.rs:3220 | set about putting a lamp where they work below |
| systems/work.rs:3221 | because it is too dark down there to see the rock |
| systems/decide/deliberation.rs:24 | heard |
| systems/decide/deliberation.rs:24 | at |
| systems/decide/deliberation.rs:24 | pull |
| systems/decide/deliberation.rs:30 | key |
| systems/decide/deliberation.rs:30 | at |
| systems/decide/deliberation.rs:30 | seen |
| systems/decide/deliberation.rs:31 | confidence |
| systems/decide/deliberation.rs:32 | reported_by |
| view/alive.rs:51 | died |
| view/alive.rs:51 | captured |
| view/alive.rs:51 | broke |
| view/alive.rs:51 | exiled |
| view/alive.rs:51 | born |
| view/alive.rs:51 | paired |
| view/alive.rs:51 | returned |
| view/alive.rs:67 | drowned |
| view/alive.rs:74 | thirst |
| view/alive.rs:75 | froze |
| view/alive.rs:119 | through the ice |
| view/alive.rs:146 | sociability |
| view/alive.rs:147 | industry |
| view/alive.rs:148 | curiosity |
| view/alive.rs:149 | caution |
| view/alive.rs:150 | warmth |
| view/alive.rs:151 | cheerfulness |
| view/alive.rs:152 | order |
| view/alive.rs:153 | independence |
| view/alive.rs:188 | rest_hours |
| view/alive.rs:189 | bad_weather |
| view/alive.rs:190 | tired |
| view/alive.rs:191 | no_open_work |
| view/alive.rs:192 | work_out_of_reach |
| view/alive.rs:193 | work_waiting_on_materials |
| view/alive.rs:194 | work_open_unchosen |
| view/alive.rs:199 | night |
| view/alive.rs:199 | morning |
| view/alive.rs:199 | afternoon |
| view/alive.rs:199 | evening |
| view/alive.rs:312 | idle |
| view/alive.rs:313 | stand loop with a glance |
| view/alive.rs:314 | walk |
| view/alive.rs:318 | going |
| view/alive.rs:319 | stand loop with a glance |
| view/alive.rs:320 | walk |
| view/alive.rs:324 | eating |
| view/alive.rs:325 | eating cycle |
| view/alive.rs:326 | walk |
| view/alive.rs:330 | foraging |
| view/alive.rs:331 | stoop cycle |
| view/alive.rs:332 | walk |
| view/alive.rs:336 | sleeping |
| view/alive.rs:337 | sleep, breathing and stirring |
| view/alive.rs:338 | walk |
| view/alive.rs:342 | talking |
| view/alive.rs:343 | talking cycle |
| view/alive.rs:344 | walk |
| view/alive.rs:348 | loitering |
| view/alive.rs:349 | stand loop with a glance |
| view/alive.rs:350 | walk |
| view/alive.rs:354 | wandering |
| view/alive.rs:355 | stand loop with a glance |
| view/alive.rs:356 | walk |
| view/alive.rs:360 | working |
| view/alive.rs:361 | see `work_drawn`; stand loop when not at the work step |
| view/alive.rs:362 | walk, or carry cycle |
| view/alive.rs:366 | drinking |
| view/alive.rs:367 | drinking cycle |
| view/alive.rs:368 | walk |
| view/alive.rs:372 | down |
| view/alive.rs:373 | standing loop until OST-842 adds a lying pose (not standing at ease) |
| view/alive.rs:374 | walk |
| view/alive.rs:390 | swing |
| view/alive.rs:390 | tool |
| view/alive.rs:391 | swing |
| view/alive.rs:391 | sledgehammer |
| view/alive.rs:399 | tap |
| view/alive.rs:399 | hammer |
| view/alive.rs:400 | tap |
| view/alive.rs:400 | saw |
| view/alive.rs:401 | tap |
| view/alive.rs:401 | vessel |
| view/alive.rs:402 | stoop |
| view/alive.rs:402 | tool |
| view/alive.rs:403 | stoop |
| view/alive.rs:403 | bucket |
| view/alive.rs:404 | stoop |
| view/alive.rs:404 | bucket |
| view/alive.rs:405 | tend cycle |
| view/alive.rs:405 | poultice |
| view/alive.rs:406 | stoop |
| view/alive.rs:406 | weapon |
| view/alive.rs:407 | stoop |
| view/alive.rs:407 | record |
| view/alive.rs:419 | stoop |
| view/alive.rs:419 | none |
| view/alive.rs:440 | work_hours_build |
| view/alive.rs:441 | work_hours_farm |
| view/alive.rs:442 | work_hours_cook |
| view/alive.rs:443 | work_hours_craft |
| view/alive.rs:444 | work_hours_haul |
| view/alive.rs:445 | work_hours_hunt_fish |
| view/alive.rs:446 | work_hours_mine |
| view/alive.rs:447 | work_hours_tend |
| view/alive.rs:454 | day_idle_mean |
| view/alive.rs:455 | day_idle_min |
| view/alive.rs:456 | day_idle_max |
| view/alive.rs:457 | day_idle_spread |
| view/alive.rs:460 | day_going_mean |
| view/alive.rs:461 | day_going_min |
| view/alive.rs:462 | day_going_max |
| view/alive.rs:463 | day_going_spread |
| view/alive.rs:466 | day_eating_mean |
| view/alive.rs:467 | day_eating_min |
| view/alive.rs:468 | day_eating_max |
| view/alive.rs:469 | day_eating_spread |
| view/alive.rs:472 | day_foraging_mean |
| view/alive.rs:473 | day_foraging_min |
| view/alive.rs:474 | day_foraging_max |
| view/alive.rs:475 | day_foraging_spread |
| view/alive.rs:478 | day_sleeping_mean |
| view/alive.rs:479 | day_sleeping_min |
| view/alive.rs:480 | day_sleeping_max |
| view/alive.rs:481 | day_sleeping_spread |
| view/alive.rs:484 | day_talking_mean |
| view/alive.rs:485 | day_talking_min |
| view/alive.rs:486 | day_talking_max |
| view/alive.rs:487 | day_talking_spread |
| view/alive.rs:490 | day_loitering_mean |
| view/alive.rs:491 | day_loitering_min |
| view/alive.rs:492 | day_loitering_max |
| view/alive.rs:493 | day_loitering_spread |
| view/alive.rs:496 | day_wandering_mean |
| view/alive.rs:497 | day_wandering_min |
| view/alive.rs:498 | day_wandering_max |
| view/alive.rs:499 | day_wandering_spread |
| view/alive.rs:502 | day_working_mean |
| view/alive.rs:503 | day_working_min |
| view/alive.rs:504 | day_working_max |
| view/alive.rs:505 | day_working_spread |
| view/alive.rs:508 | day_drinking_mean |
| view/alive.rs:509 | day_drinking_min |
| view/alive.rs:510 | day_drinking_max |
| view/alive.rs:511 | day_drinking_spread |
| view/alive.rs:514 | day_down_mean |
| view/alive.rs:515 | day_down_min |
| view/alive.rs:516 | day_down_max |
| view/alive.rs:517 | day_down_spread |
| view/alive.rs:853 | mood_hi |
| view/alive.rs:854 | mood_clamped |
| view/alive.rs:855 | grief_drop_10d |
| view/alive.rs:856 | standing_share |
| view/alive.rs:857 | work_share |
| view/alive.rs:858 | ties_saturated |
| view/alive.rs:859 | ties_frozen |
| view/alive.rs:1556 | mood_hi |
| view/alive.rs:1556 | mood_clamped |
| view/alive.rs:1557 | work_share |
| view/alive.rs:1557 | standing_share |
| view/alive.rs:1558 | grief_drop_10d |
| view/alive.rs:1559 | ties_saturated |
| view/alive.rs:1560 | ties_frozen |
| view/alive.rs:1731 | mood_median |
| view/alive.rs:1732 | mood_p10 |
| view/alive.rs:1733 | mood_hi |
| view/alive.rs:1734 | mood_lo |
| view/alive.rs:1735 | mood_clamped |
| view/alive.rs:1736 | mood_spread |
| view/alive.rs:1737 | mood_p25 |
| view/alive.rs:1738 | mood_p75 |
| view/alive.rs:1739 | mood_below_m03 |
| view/alive.rs:1740 | mood_term_needs |
| view/alive.rs:1741 | mood_term_recent |
| view/alive.rs:1742 | mood_term_long |
| view/alive.rs:1743 | mood_term_thoughts |
| view/alive.rs:1744 | mood_term_temperament |
| view/alive.rs:1745 | standing_share |
| view/alive.rs:1747 | pose_zero_share |
| view/alive.rs:1755 | idle_hours |
| view/alive.rs:1759 | idle_cause_rest_hours |
| view/alive.rs:1763 | idle_cause_bad_weather |
| view/alive.rs:1767 | idle_cause_tired |
| view/alive.rs:1771 | idle_cause_no_open_work |
| view/alive.rs:1775 | idle_cause_work_out_of_reach |
| view/alive.rs:1779 | idle_cause_work_waiting_on_materials |
| view/alive.rs:1783 | idle_cause_work_open_unchosen |
| view/alive.rs:1786 | idle_time_night |
| view/alive.rs:1788 | idle_time_morning |
| view/alive.rs:1792 | idle_time_afternoon |
| view/alive.rs:1796 | idle_time_evening |
| view/alive.rs:1799 | unreadable_share |
| view/alive.rs:1800 | work_share |
| view/alive.rs:1801 | talk_share |
| view/alive.rs:1802 | child_standing_share |
| view/alive.rs:1803 | child_unreadable_share |
| view/alive.rs:1804 | child_work_share |
| view/alive.rs:1805 | child_talk_share |
| view/alive.rs:1806 | adult_standing_share |
| view/alive.rs:1807 | adult_unreadable_share |
| view/alive.rs:1808 | adult_work_share |
| view/alive.rs:1809 | adult_talk_share |
| view/alive.rs:1810 | day_distance |
| view/alive.rs:1811 | act_entropy_sd |
| view/alive.rs:1813 | ties_saturated |
| view/alive.rs:1817 | ties_hostile |
| view/alive.rs:1820 | ties_frozen |
| view/alive.rs:1821 | ties_frozen_max_days |
| view/alive.rs:1823 | ties_to_dead_share |
| view/alive.rs:1826 | ties_departed_median |
| view/alive.rs:1827 | grief_drop_2d |
| view/alive.rs:1828 | grief_drop_10d |
| view/alive.rs:1829 | grief_days |
| view/alive.rs:1830 | grief_n |
| view/alive.rs:1831 | cause_repeat |
| view/alive.rs:1832 | lesson_ignored |
| view/alive.rs:1833 | ice_deaths |
| view/alive.rs:1834 | ice_witnesses |
| view/alive.rs:1835 | ice_witness_return |
| view/alive.rs:1836 | ice_witness_before |
| view/alive.rs:1837 | ice_fish |
| view/alive.rs:1838 | glance_major_n |
| view/alive.rs:1839 | glance_missed_major |
| view/alive.rs:1840 | glance_eventful |
| view/alive.rs:1841 | feed_lines_day |
| view/alive.rs:1842 | feed_folded_day |
| view/alive.rs:1845 | glance_missed_major_died |
| view/alive.rs:1846 | glance_missed_major_captured |
| view/alive.rs:1847 | glance_missed_major_broke |
| view/alive.rs:1848 | glance_missed_major_exiled |
| view/alive.rs:1849 | glance_missed_major_born |
| view/alive.rs:1850 | glance_missed_major_paired |
| view/alive.rs:1851 | glance_missed_major_returned |
| view/alive.rs:1855 | work_top_family_share |
| view/alive.rs:1856 | work_top_family_n |
| view/alive.rs:1859 | day_people |
| view/alive.rs:1864 | want_hours |
| view/alive.rs:1865 | want_lift_share |
| view/alive.rs:1971 | children |
| view/alive.rs:1976 | adults |
| view/alive.rs:1997 | {name}_bottom |
| view/alive.rs:1999 | {name}_top |
| view/away.rs:36 | welcomed |
| view/away.rs:37 | threatened |
| view/away.rs:38 | working |
| view/away.rs:39 | grieving |
| view/away.rs:40 | travelling |
| view/away.rs:41 | among strangers |
| view/away.rs:114 | grieving for {n} |
| view/away.rs:115 | angry with {n} |
| view/away.rs:116 | afraid of {n} |
| view/away.rs:117 | glad of {n} |
| view/away.rs:126 | a place the region does not know |
| view/away.rs:134 | held captive at {there}, carried off {days} days ago |
| view/away.rs:137 | the road |
| view/away.rs:145 | at  |
| view/away.rs:145 | reached  |
| view/away.rs:149 | looking the place over |
| view/away.rs:150 | trading |
| view/away.rs:155 | {doing} at {s_name} |
| view/away.rs:157 | at {s_name}:  |
| view/away.rs:158 | {doing} at {s_name}: {did} |
| view/away.rs:164 | on the road to {s_name}, day {} of {days} |
| view/away.rs:168 | on the way home from {s_name}, day {} of {days} |
| view/away.rs:172 | stranded on the road to {s_name} |
| view/away.rs:174 | with a caravan to {s_name} |
| view/away.rs:178 | at {} {why} |
| view/away.rs:180 | ; they hold a grudge against the region |
| view/away.rs:183 | ; nobody lives there now |
| view/away.rs:186 | ; they trade with the region |
| view/away.rs:188 | trade |
| view/away.rs:194 | ; the place is going hungry |
| view/away.rs:196 | ; back in {back} days |
| view/away.rs:199 | away at {there} |
| view/away.rs:205 | , {f} |
| view/biography.rs:27 | Still living. |
| view/biography.rs:168 |  (+{count} more {} of this kind{}) |
| view/biography.rs:169 | entry |
| view/biography.rs:169 | entries |
| view/biography.rs:322 | {label} · {} |
| view/biography.rs:335 | {} · Died |
| view/biography.rs:358 | {} · Still living |
| view/biography.rs:393 | A trouble |
| view/biography.rs:394 | A role |
| view/biography.rs:395 | A loss |
| view/biography.rs:396 | A child |
| view/biography.rs:397 | Paired |
| view/biography.rs:399 | Died |
| view/biography.rs:413 | Arrived |
| view/biography.rs:420 | Born |
| view/block.rs:45 | Outside the region ({}, {}, z{}) |
| view/block.rs:66 | {} · deposited {minutes} min ago |
| view/block.rs:69 | mud tracked indoors |
| view/block.rs:106 | surface |
| view/block.rs:108 | {} above ground |
| view/block.rs:111 | depth {d} below ground |
| view/block.rs:116 | Water at ({}, {}, z{}) |
| view/block.rs:117 | Water over {floor_name} bed ({rel_z}) |
| view/block.rs:123 | Door of {mname} ({}, {}, z{}) |
| view/block.rs:124 | Built {mname} doorway ({rel_z}) |
| view/block.rs:132 | Built {mname} wall |
| view/block.rs:133 | Solid {mname} seam |
| view/block.rs:134 | Solid {mname} bank |
| view/block.rs:135 | Built {mname} wall |
| view/block.rs:136 | Solid {mname} rock |
| view/block.rs:138 | {what} ({}, {}, z{}) |
| view/block.rs:139 | {what} ({rel_z}) |
| view/block.rs:141 | ; water-bearing seam |
| view/block.rs:143 | ; damp rock (water behind it) |
| view/block.rs:149 | Built {mname} floor ({}, {}, z{}) |
| view/block.rs:150 | Built floor of {mname} ({rel_z}) |
| view/block.rs:156 | Slope of {mname} ({}, {}, z{}) |
| view/block.rs:157 | Walkable slope of {mname} ({rel_z}) |
| view/block.rs:162 | Stairs up |
| view/block.rs:163 | Stairs down |
| view/block.rs:164 | Stairs up and down |
| view/block.rs:166 | {kind_str} in {mname} ({}, {}, z{}) |
| view/block.rs:167 | {kind_str}, cut in {mname} ({rel_z}) |
| view/block.rs:171 | Ladder of {mname} ({}, {}, z{}) |
| view/block.rs:172 | Wooden ladder of {mname} ({rel_z}) |
| view/block.rs:179 | worn path (trodden from {from_name}) |
| view/block.rs:187 | floor of {} |
| view/block.rs:189 | dug gallery floor |
| view/block.rs:191 | natural cave floor |
| view/block.rs:193 | open ground |
| view/block.rs:196 | {cap} ({}, {}, z{}) |
| view/block.rs:197 | {cap} — {where_kind} ({rel_z}) |
| view/block.rs:206 | ; snow lying |
| view/block.rs:209 | ; frozen hard |
| view/block.rs:210 | ; wet with rain |
| view/block.rs:228 | Water at ({}, {}, z{}, {peel} below z{}) |
| view/block.rs:232 | Water over {floor_name} bed at z{bz} ({peel} level{} below view z{}) |
| view/block.rs:233 | s |
| view/block.rs:243 | {cap} ({}, {}, z{}, {drop_levels} below z{}) |
| view/block.rs:247 | {cap}: ground at z{} ({drop_levels} level{} below view z{}) |
| view/block.rs:249 | s |
| view/block.rs:256 | Open air ({}, {}, z{}) |
| view/block.rs:257 | Open air ({rel_z}) |
| view/block.rs:265 | ; scorched by fire |
| view/block.rs:268 | ; seeping underground water |
| view/block.rs:271 | ; unpropped roof above |
| view/block.rs:302 | Fresh water seeping from the rock wall (ankle-deep) |
| view/block.rs:303 | fresh |
| view/block.rs:305 | fresh |
| view/block.rs:310 | Water-bearing rock seam (cuts here will seep) |
| view/block.rs:311 | fresh |
| view/block.rs:313 | fresh |
| view/block.rs:318 | Damp rock (water stands behind an adjacent face) |
| view/block.rs:319 | fresh |
| view/block.rs:321 | fresh |
| view/block.rs:325 | Dry (no standing water) |
| view/block.rs:326 | none |
| view/block.rs:328 | none |
| view/block.rs:374 | foul |
| view/block.rs:374 | foul water |
| view/block.rs:376 | swamp |
| view/block.rs:376 | peaty swamp water |
| view/block.rs:378 | fresh |
| view/block.rs:378 | standing floodwater |
| view/block.rs:380 | fresh |
| view/block.rs:380 | fresh underground cavern water |
| view/block.rs:382 | fresh |
| view/block.rs:382 | clear fresh water |
| view/block.rs:387 | running stream |
| view/block.rs:388 | lake |
| view/block.rs:389 | pond |
| view/block.rs:392 | , in spate |
| view/block.rs:394 | , running high |
| view/block.rs:396 | , low in drought |
| view/block.rs:400 |  ({bkind}{stage}) |
| view/block.rs:406 | chilled in frost, {depth} level(s) deep |
| view/block.rs:408 | deep ({depth} level(s), unfordable) |
| view/block.rs:410 | shallow ({depth} level, fordable) |
| view/block.rs:417 | ; holds fish |
| view/block.rs:419 | ; a few fish |
| view/block.rs:425 | {}{body_note} — {depth_words}{fish_note} |
| view/block.rs:431 | fresh |
| view/block.rs:449 | In this block |
| view/block.rs:451 | Underfoot |
| view/block.rs:458 | {where_tag}: gem-bearing rock (holds rough {gem_name}s) |
| view/block.rs:463 | {where_tag}: {} (smelts to {metal_name}) |
| view/block.rs:468 | {where_tag}: coal seam (fuel for smelter and forge) |
| view/block.rs:471 | {where_tag}: {} |
| view/block.rs:489 | rough {}s |
| view/block.rs:506 | In column at z{z_lo}: {ore_label} |
| view/block.rs:508 | In column z{z_lo}..z{z_hi}: {ore_label} |
| view/block.rs:524 | {upper_name} above z{split_z} |
| view/block.rs:530 | {lower_name} above z{shallow_top} |
| view/block.rs:534 | {name} down to z{deep_z} |
| view/block.rs:536 | {name} above z{} |
| view/block.rs:540 | {lower_name} down to z{deep_z} |
| view/block.rs:542 | {deep_name} in the deep |
| view/block.rs:543 | Strata here: {} |
| view/block.rs:545 | Bedrock here: {upper_name} |
| view/block.rs:587 | lit |
| view/block.rs:589 | dimly lit |
| view/block.rs:591 | dark |
| view/block.rs:593 | underground ({light_str}) |
| view/block.rs:596 | roofed indoors (snow {:.0}h) |
| view/block.rs:598 | roofed indoors |
| view/block.rs:601 | open to the sky |
| view/block.rs:605 | , warmed by a fire |
| view/block.rs:609 | {temp_c:.0} °C — {shelter}{warmth} |
| view/block.rs:619 | {} tree |
| view/block.rs:623 | {} stump |
| view/block.rs:627 | fallen {} log |
| view/block.rs:633 | deadwood |
| view/block.rs:635 | {pct}% grown, ready to harvest |
| view/block.rs:637 | {pct}% grown |
| view/block.rs:639 | {} ({status}) |
| view/block.rs:663 | , going bad |
| view/block.rs:665 | , ageing |
| view/block.rs:669 | {} {name}{qual}{spoil} |
| view/block.rs:681 | building ({:.0}%) |
| view/block.rs:683 | under water |
| view/block.rs:685 | unlit |
| view/block.rs:687 | active |
| view/block.rs:689 | complete |
| view/block.rs:694 |  · belongs to {name} |
| view/block.rs:697 | {} of {mat} ({state}){owner} |
| view/block.rs:714 | Gathering materials to make {label} |
| view/block.rs:719 | Making {label} ({pct}%) |
| view/block.rs:724 | Snare set here |
| view/block.rs:758 | died here |
| view/block.rs:759 | Body of {} ({how}) |
| view/built.rs:17 | Built |
| view/built.rs:30 | Floor laid |
| view/built.rs:37 | Roof built |
| view/built.rs:47 | someone no longer remembered |
| view/built.rs:49 | {action} by {name}, {} |
| view/catch_up_census.rs:24 | died |
| view/catch_up_census.rs:24 | born |
| view/catch_up_census.rs:24 | paired |
| view/catch_up_census.rs:24 | arrived |
| view/catch_up_census.rs:24 | left |
| view/catch_up_census.rs:141 | '{k}' |
| view/catch_up_census.rs:227 | died |
| view/catch_up_census.rs:227 | died: |
| view/catch_up_census.rs:228 | born |
| view/catch_up_census.rs:228 | was born |
| view/catch_up_census.rs:229 | paired |
| view/catch_up_census.rs:229 | became partners |
| view/catch_up_census.rs:230 | arrived |
| view/catch_up_census.rs:230 | arrived. |
| view/catch_up_census.rs:231 | left |
| view/catch_up_census.rs:231 | left the region |
| view/catch_up_census.rs:275 | born |
| view/catch_up_census.rs:276 | was born |
| view/catch_up_census.rs:354 | unresolved_participant |
| view/catch_up_census.rs:366 | unparsed_event |
| view/catch_up_census.rs:401 | missing_from_bbcode |
| view/catch_up_census.rs:403 | missing_name |
| view/catch_up_census.rs:422 | missing_line |
| view/causes.rs:98 | [b]Why it happened[/b] / Nothing is recorded here. |
| view/causes.rs:101 | [b]Why it happened[/b] / {}: {first} /  |
| view/causes.rs:106 |   because, {}: {line} /  |
| view/causes.rs:111 | The record names no cause for it. /  |
| view/causes.rs:113 |   and it goes back further than this page follows. /  |
| view/causes.rs:114 |   and the record of what caused that is missing. /  |
| view/causes.rs:115 |   and before that, nothing the region knows. /  |
| view/day_shape.rs:78 | unknown |
| view/day_shape.rs:79 | {name}:{goal} |
| view/day_shape.rs:96 | work busy |
| view/day_shape.rs:96 | work not planned |
| view/director.rs:84 | settlement |
| view/director.rs:84 | the settlement |
| view/director.rs:85 | people |
| view/director.rs:85 | people about the place |
| view/director.rs:86 | people at work |
| view/director.rs:86 | built |
| view/director.rs:86 | mined |
| view/director.rs:86 | crafted |
| view/director.rs:86 | cooked |
| view/director.rs:86 | harvested |
| view/director.rs:86 | hauled |
| view/director.rs:87 | foraged |
| view/director.rs:87 | tree_felled |
| view/director.rs:87 | engraved |
| view/director.rs:87 | house_stage |
| view/director.rs:87 | propped |
| view/director.rs:87 | people at work |
| view/director.rs:88 | attacked |
| view/director.rs:88 | fought |
| view/director.rs:88 | wounded |
| view/director.rs:88 | raided |
| view/director.rs:88 | beast_slain |
| view/director.rs:88 | hunted |
| view/director.rs:88 | bitten |
| view/director.rs:89 | breached |
| view/director.rs:89 | took_up_arms |
| view/director.rs:89 | a fight |
| view/director.rs:90 | fire_started |
| view/director.rs:90 | burned |
| view/director.rs:90 | beat_out |
| view/director.rs:90 | doused |
| view/director.rs:90 | fire_out |
| view/director.rs:90 | a fire |
| view/director.rs:91 | caravan_formed |
| view/director.rs:91 | caravan_left |
| view/director.rs:91 | caravan_returned |
| view/director.rs:91 | caravan_lost |
| view/director.rs:91 | traded |
| view/director.rs:92 | a caravan |
| view/director.rs:94 | born |
| view/director.rs:94 | a birth |
| view/director.rs:95 | died |
| view/director.rs:95 | laid_to_rest |
| view/director.rs:95 | ate_dead |
| view/director.rs:95 | old_died |
| view/director.rs:95 | a death |
| view/director.rs:96 | roof_fell |
| view/director.rs:96 | collapse |
| view/director.rs:96 | cave_in |
| view/director.rs:96 | flooded |
| view/director.rs:96 | furniture_broken |
| view/director.rs:96 | a collapse |
| view/director.rs:97 | talked |
| view/director.rs:97 | quarrelled |
| view/director.rs:97 | drank_together |
| view/director.rs:97 | hearth_tale |
| view/director.rs:97 | tale_told |
| view/director.rs:98 | tale_brought |
| view/director.rs:98 | shared_dream |
| view/director.rs:98 | news_heard |
| view/director.rs:98 | proposed |
| view/director.rs:98 | gave_ring |
| view/director.rs:98 | paired |
| view/director.rs:99 | people talking |
| view/director.rs:101 | strangers_sighted |
| view/director.rs:101 | band_set_out |
| view/director.rs:101 | welcomed |
| view/director.rs:101 | band_left |
| view/director.rs:101 | arrived |
| view/director.rs:102 | refugees |
| view/director.rs:102 | joined |
| view/director.rs:102 | turned_away |
| view/director.rs:102 | would_not_stay |
| view/director.rs:102 | site_hungry |
| view/director.rs:102 | strangers |
| view/director.rs:103 | identity_formed |
| view/director.rs:103 | identity_lapsed |
| view/director.rs:103 | custom_formed |
| view/director.rs:103 | custom_adopted |
| view/director.rs:104 | custom_lapsed |
| view/director.rs:104 | rest_day |
| view/director.rs:104 | split |
| view/director.rs:104 | moved_camp |
| view/director.rs:104 | community_ended |
| view/director.rs:104 | chose |
| view/director.rs:105 | role |
| view/director.rs:105 | named |
| view/director.rs:105 | item_named |
| view/director.rs:105 | cherished |
| view/director.rs:105 | the community |
| view/director.rs:106 | fell_ill |
| view/director.rs:106 | ailing |
| view/director.rs:106 | tended |
| view/director.rs:106 | healed |
| view/director.rs:106 | recovered |
| view/director.rs:106 | starving |
| view/director.rs:106 | exhausted |
| view/director.rs:107 | someone in need |
| view/director.rs:109 | crows_gathered |
| view/director.rs:109 | hart_sighted |
| view/director.rs:109 | bear_denned |
| view/director.rs:109 | bear_woke |
| view/director.rs:109 | ducks_left |
| view/director.rs:110 | ducks_returned |
| view/director.rs:110 | bats_stirred |
| view/director.rs:110 | beast_stirred |
| view/director.rs:110 | the wild |
| view/director.rs:111 | ghost_seen |
| view/director.rs:111 | echo_seen |
| view/director.rs:111 | thin_stirred |
| view/director.rs:111 | thin_studied |
| view/director.rs:111 | thin_quieted |
| view/director.rs:112 | wrong_weather |
| view/director.rs:112 | possessed |
| view/director.rs:112 | cursed |
| view/director.rs:112 | from_below |
| view/director.rs:112 | restless |
| view/director.rs:113 | something strange |
| view/director.rs:115 | something happening |
| view/director.rs:249 | slept |
| view/director.rs:250 | talked |
| view/director.rs:250 | built |
| view/director.rs:250 | mined |
| view/director.rs:250 | cooked |
| view/director.rs:250 | crafted |
| view/director.rs:251 | foraged |
| view/director.rs:251 | hauled |
| view/director.rs:252 | caravan_left |
| view/director.rs:252 | caravan_returned |
| view/director.rs:252 | caravan_lost |
| view/director.rs:252 | born |
| view/director.rs:252 | died |
| view/director.rs:253 | arrived |
| view/director.rs:253 | split |
| view/director.rs:253 | cave_in |
| view/director.rs:253 | collapse |
| view/director.rs:253 | fire_started |
| view/director.rs:253 | burned |
| view/director.rs:267 | died |
| view/director.rs:267 | captured |
| view/director.rs:267 | broke |
| view/director.rs:267 | exiled |
| view/director.rs:269 | caravan_left |
| view/director.rs:269 | fire_started |
| view/director.rs:269 | burned |
| view/director.rs:295 | people |
| view/director.rs:299 | people at work |
| view/director.rs:305 | settlement |
| view/director.rs:319 | {} ({} events) |
| view/director.rs:322 | caravan_left |
| view/director.rs:322 | caravan_returned |
| view/director.rs:330 | settlement |
| view/director.rs:331 | settlement |
| view/experience.rs:201 | pending |
| view/experience.rs:224 | water depth |
| view/experience.rs:225 | water current |
| view/experience.rs:226 | flooding |
| view/experience.rs:227 | wetness |
| view/experience.rs:228 | saturation |
| view/experience.rs:229 | pressure |
| view/experience.rs:230 | heat |
| view/experience.rs:231 | cold |
| view/experience.rs:232 | fire |
| view/experience.rs:233 | smoke |
| view/experience.rs:234 | spoilage |
| view/experience.rs:235 | food exposure |
| view/experience.rs:236 | resource depletion |
| view/experience.rs:237 | regrowth |
| view/experience.rs:238 | structural weakness |
| view/experience.rs:239 | shelter |
| view/experience.rs:240 | other |
| view/experience.rs:241 | the ground |
| view/experience.rs:242 | animal sign |
| view/experience.rs:243 | a stuck building site |
| view/experience.rs:244 | a noise |
| view/experience.rs:253 | good ground: crops would do well here |
| view/experience.rs:256 | fair ground: crops would grow at {pct}% of the pace |
| view/experience.rs:259 | poor ground: crops would grow at {pct}% of the pace |
| view/experience.rs:262 | a {} passed near |
| view/experience.rs:264 | heard {} |
| view/experience.rs:266 | stuck for want of {count} {} |
| view/experience.rs:273 | harm |
| view/experience.rs:274 | illness |
| view/experience.rs:275 | loss |
| view/experience.rs:276 | displacement |
| view/experience.rs:277 | death |
| view/experience.rs:278 | safety |
| view/experience.rs:279 | benefit |
| view/experience.rs:280 | discovery |
| view/experience.rs:281 | no change |
| view/experience.rs:293 | someone |
| view/experience.rs:296 | directly observed |
| view/experience.rs:297 | inferred |
| view/experience.rs:298 | told by {} |
| view/experience.rs:299 | misled by {} |
| view/experience.rs:300 | remembered event #{} |
| view/experience.rs:306 | open |
| view/experience.rs:307 | attempted |
| view/experience.rs:308 | resolved |
| view/experience.rs:309 | failed |
| view/experience.rs:310 | abandoned |
| view/experience.rs:317 | pending |
| view/experience.rs:318 | succeeded |
| view/experience.rs:319 | failed |
| view/fold.rs:18 | suspected:{} |
| view/fold.rs:19 | true_dream:{what} |
| view/fold.rs:21 | carried_off:{}:{}:{} |
| view/fold.rs:25 | custom_formed:{}:{label} |
| view/fold.rs:28 | custom_lapsed:{}:{label} |
| view/fold.rs:29 | burned:{what} |
| view/fold.rs:30 | fell_to_weather:{what} |
| view/fold.rs:31 | water_spilled:{} |
| view/fold.rs:34 | talked:{x}:{y} |
| view/fold.rs:36 | role_taken:{}:{role} |
| view/fold.rs:79 | {} (x {}{}) |
| view/fold.rs:94 | , over {days} day{} |
| view/fold.rs:94 | s |
| view/fold.rs:96 | , over {hours} hour{} |
| view/fold.rs:96 | s |
| view/history.rs:36 | Y{} day {} {:02}:{:02} |
| view/history.rs:82 | Year {} |
| view/history.rs:184 | All |
| view/history.rs:185 | Lives |
| view/history.rs:186 | Troubles |
| view/history.rs:187 | Customs |
| view/history.rs:188 | Building |
| view/history.rs:189 | World |
| view/history.rs:196 | born |
| view/history.rs:196 | died |
| view/history.rs:196 | arrived |
| view/history.rs:196 | joined |
| view/history.rs:196 | paired |
| view/history.rs:196 | left |
| view/history.rs:196 | cherished |
| view/history.rs:197 | inherited |
| view/history.rs:197 | at_rest |
| view/history.rs:197 | named |
| view/history.rs:197 | left_the_valley |
| view/history.rs:197 | split |
| view/history.rs:197 | captured |
| view/history.rs:198 | held |
| view/history.rs:198 | ransomed |
| view/history.rs:198 | took_in |
| view/history.rs:198 | returned |
| view/history.rs:198 | divided |
| view/history.rs:198 | exiled |
| view/history.rs:198 | followed |
| view/history.rs:199 | let_in |
| view/history.rs:199 | fostered |
| view/history.rs:199 | came_of_age |
| view/history.rs:199 | first_word |
| view/history.rs:199 | last_one |
| view/history.rs:199 | went_away |
| view/history.rs:200 | came_back |
| view/history.rs:200 | came_over |
| view/history.rs:200 | laid_to_rest |
| view/history.rs:200 | proposed |
| view/history.rs:200 | kin_met |
| view/history.rs:201 | sought_kin |
| view/history.rs:201 | rival_made |
| view/history.rs:201 | rival_met |
| view/history.rs:201 | rival_returned |
| view/history.rs:201 | rival_fell |
| view/history.rs:202 | made_up |
| view/history.rs:202 | repaid |
| view/history.rs:202 | grudge_set_aside |
| view/history.rs:202 | tribute_demanded |
| view/history.rs:202 | tribute_paid |
| view/history.rs:203 | tribute_refused |
| view/history.rs:203 | gave_ring |
| view/history.rs:203 | recognised |
| view/history.rs:203 | recovered |
| view/history.rs:203 | healed |
| view/history.rs:204 | tended |
| view/history.rs:204 | limb_made |
| view/history.rs:204 | new_clothes |
| view/history.rs:204 | role |
| view/history.rs:204 | role_left |
| view/history.rs:204 | chose |
| view/history.rs:205 | aim_taken |
| view/history.rs:205 | exile_returned |
| view/history.rs:205 | changed |
| view/history.rs:206 | raided |
| view/history.rs:207 | attacked |
| view/history.rs:208 | band_set_out |
| view/history.rs:209 | strangers_sighted |
| view/history.rs:210 | starving |
| view/history.rs:211 | parched |
| view/history.rs:212 | cave_in |
| view/history.rs:213 | collapse |
| view/history.rs:214 | roof_fell |
| view/history.rs:215 | upper_floor_fell |
| view/history.rs:216 | refugees |
| view/history.rs:217 | festered |
| view/history.rs:218 | vermin_bite |
| view/history.rs:219 | exhausted |
| view/history.rs:220 | cursed |
| view/history.rs:221 | bitten |
| view/history.rs:222 | raised_alarm |
| view/history.rs:223 | caravan_lost |
| view/history.rs:224 | community_ended |
| view/history.rs:225 | plan_failed |
| view/history.rs:226 | breached |
| view/history.rs:227 | restless |
| view/history.rs:228 | suspected |
| view/history.rs:229 | widely_suspected |
| view/history.rs:230 | turned_away |
| view/history.rs:231 | would_not_stay |
| view/history.rs:232 | through_ice |
| view/history.rs:233 | came_to_fear |
| view/history.rs:234 | besieged |
| view/history.rs:235 | siege_lifted |
| view/history.rs:236 | routed |
| view/history.rs:237 | fought |
| view/history.rs:238 | wounded |
| view/history.rs:239 | killing |
| view/history.rs:240 | broke |
| view/history.rs:241 | fire_started |
| view/history.rs:242 | burned |
| view/history.rs:243 | flooded |
| view/history.rs:244 | fell_ill |
| view/history.rs:245 | stores_failed |
| view/history.rs:246 | taken_below |
| view/history.rs:247 | stores_raided |
| view/history.rs:248 | quarrelled |
| view/history.rs:249 | vermin_drawn |
| view/history.rs:250 | missing |
| view/history.rs:251 | ate_dead |
| view/history.rs:252 | turned_to_stone |
| view/history.rs:253 | ghost_seen |
| view/history.rs:254 | possessed |
| view/history.rs:255 | rotted |
| view/history.rs:256 | tool_broke |
| view/history.rs:257 | ailing |
| view/history.rs:258 | furniture_broken |
| view/history.rs:259 | stood_against |
| view/history.rs:260 | betrayed |
| view/history.rs:261 | water_broke_in |
| view/history.rs:262 | carried_off |
| view/history.rs:263 | ran_dry |
| view/history.rs:264 | high_water |
| view/history.rs:265 | torn |
| view/history.rs:266 | accused |
| view/history.rs:267 | judged |
| view/history.rs:268 | hearing |
| view/history.rs:269 | hearing_lapsed |
| view/history.rs:270 | feud |
| view/history.rs:271 | feud_inherited |
| view/history.rs:272 | feud_ended |
| view/history.rs:273 | maiming |
| view/history.rs:274 | broke_in |
| view/history.rs:275 | relic_lost |
| view/history.rs:276 | shrine_lost |
| view/history.rs:277 | wall_broken |
| view/history.rs:278 | limb_taken |
| view/history.rs:279 | came_back_unsettled |
| view/history.rs:280 | left_unrested |
| view/history.rs:281 | weakened |
| view/history.rs:282 | sickened_weak |
| view/history.rs:283 | rain_spoiled |
| view/history.rs:284 | healer_lost |
| view/history.rs:285 | wound_festered |
| view/history.rs:286 | beat_out |
| view/history.rs:287 | fire_out |
| view/history.rs:288 | doused |
| view/history.rs:289 | receded |
| view/history.rs:290 | site_hungry |
| view/history.rs:291 | took_up_arms |
| view/history.rs:292 | went_down_after |
| view/history.rs:293 | came_up_from_below |
| view/history.rs:294 | custom_formed |
| view/history.rs:295 | custom_adopted |
| view/history.rs:296 | custom_lapsed |
| view/history.rs:297 | identity_formed |
| view/history.rs:298 | identity_lapsed |
| view/history.rs:299 | rest_day |
| view/history.rs:300 | hearth_tale |
| view/history.rs:301 | observance |
| view/history.rs:302 | observance_lapsed |
| view/history.rs:303 | faith_turned |
| view/history.rs:304 | deity_read |
| view/history.rs:305 | scoffed |
| view/history.rs:306 | sign_settled |
| view/history.rs:307 | faction_formed |
| view/history.rs:308 | faction_ended |
| view/history.rs:309 | faction_observance |
| view/history.rs:310 | society_formed |
| view/history.rs:311 | society_exposed |
| view/history.rs:312 | pilgrimage |
| view/history.rs:313 | rite_outcome |
| view/history.rs:314 | tale_told |
| view/history.rs:315 | tale_brought |
| view/history.rs:316 | band_remembered |
| view/history.rs:317 | spoken_of |
| view/history.rs:318 | taught |
| view/history.rs:319 | learned_by_watching |
| view/history.rs:320 | studied |
| view/history.rs:321 | craft_lost |
| view/history.rs:322 | craft_regained |
| view/history.rs:323 | keeper_named |
| view/history.rs:324 | keeper_challenged |
| view/history.rs:325 | relic_made |
| view/history.rs:326 | built |
| view/history.rs:326 | house_stage |
| view/history.rs:326 | survival_order |
| view/history.rs:326 | walled |
| view/history.rs:326 | moved_camp |
| view/history.rs:326 | propped |
| view/history.rs:327 | mine_sunk |
| view/history.rs:327 | sealed |
| view/history.rs:327 | barred |
| view/history.rs:327 | engraved |
| view/history.rs:327 | crafted |
| view/history.rs:327 | item_named |
| view/history.rs:328 | craft_tried |
| view/history.rs:329 | world_created |
| view/history.rs:329 | lived |
| view/history.rs:329 | deity_answered |
| view/history.rs:329 | arc_turn |
| view/history.rs:329 | arc_eased |
| view/history.rs:330 | sapling_trampled |
| view/history.rs:330 | crows_gathered |
| view/history.rs:330 | hart_sighted |
| view/history.rs:330 | bear_denned |
| view/history.rs:331 | bear_woke |
| view/history.rs:331 | ducks_left |
| view/history.rs:331 | ducks_returned |
| view/history.rs:331 | beast_slain |
| view/history.rs:331 | ruin_wondered |
| view/history.rs:332 | old_founded |
| view/history.rs:332 | old_trouble |
| view/history.rs:332 | old_answered |
| view/history.rs:332 | setup_chosen |
| view/history.rs:332 | old_died |
| view/history.rs:333 | old_ended |
| view/history.rs:333 | welcomed |
| view/history.rs:333 | band_left |
| view/history.rs:333 | ate |
| view/history.rs:333 | slept |
| view/history.rs:333 | foraged |
| view/history.rs:334 | harvested |
| view/history.rs:334 | hauled |
| view/history.rs:334 | mined |
| view/history.rs:334 | cooked |
| view/history.rs:334 | talked |
| view/history.rs:334 | discovered |
| view/history.rs:335 | true_dream |
| view/history.rs:335 | drenched |
| view/history.rs:335 | weather |
| view/history.rs:335 | season_changed |
| view/history.rs:335 | dreamt |
| view/history.rs:335 | answered |
| view/history.rs:336 | traded |
| view/history.rs:336 | hunted |
| view/history.rs:336 | bats_stirred |
| view/history.rs:336 | unbound |
| view/history.rs:336 | valley_fallow |
| view/history.rs:336 | gave_food |
| view/history.rs:337 | from_below |
| view/history.rs:337 | beast_stirred |
| view/history.rs:337 | thin_stirred |
| view/history.rs:337 | shared_dream |
| view/history.rs:338 | thing_from_home |
| view/history.rs:338 | echo_seen |
| view/history.rs:338 | wrong_weather |
| view/history.rs:338 | thin_studied |
| view/history.rs:339 | thin_quieted |
| view/history.rs:339 | news_heard |
| view/history.rs:339 | burrowed_in |
| view/history.rs:339 | caravan_formed |
| view/history.rs:339 | caravan_left |
| view/history.rs:340 | caravan_returned |
| view/history.rs:340 | drank_together |
| view/history.rs:340 | tree_felled |
| view/history.rs:340 | broke_the_news |
| view/history.rs:341 | shifted |
| view/history.rs:341 | rose |
| view/history.rs:341 | new_stone |
| view/history.rs:341 | omen |
| view/history.rs:341 | pond_left |
| view/history.rs:341 | ran_again |
| view/history.rs:342 | host_sated |
| view/history.rs:342 | cavern_found |
| view/history.rs:342 | gate_opened |
| view/history.rs:342 | deep_pact |
| view/history.rs:342 | meeting_seen |
| view/history.rs:343 | gate_found_open |
| view/history.rs:343 | grown_below |
| view/history.rs:343 | spell_began |
| view/history.rs:343 | spell_lifted |
| view/history.rs:343 | faring |
| view/history.rs:344 | fished |
| view/history.rs:344 | tamed |
| view/history.rs:344 | snare_set |
| view/history.rs:344 | snared |
| view/history.rs:344 | drawn |
| view/history.rs:344 | frosted |
| view/history.rs:345 | reached_deep |
| view/history.rs:345 | deep_chosen |
| view/history.rs:345 | stir_below |
| view/history.rs:345 | would_not_cut |
| view/history.rs:345 | account_told |
| view/history.rs:346 | grave_read |
| view/history.rs:346 | thinned |
| view/history.rs:346 | crept |
| view/history.rs:346 | struck_water |
| view/history.rs:346 | fell_to_weather |
| view/history.rs:347 | water_spilled |
| view/history.rs:347 | interacted |
| view/history.rs:459 |   [url=why:{id}]why?[/url] |
| view/history.rs:549 | realm_ |
| view/history.rs:565 | Up to 99 years before the portal |
| view/history.rs:567 | {} to {} years before the portal |
| view/history.rs:634 | born |
| view/history.rs:634 | born |
| view/history.rs:635 | died |
| view/history.rs:635 | old_died |
| view/history.rs:635 | died |
| view/history.rs:636 | arrived |
| view/history.rs:636 | arrived |
| view/history.rs:637 | left |
| view/history.rs:637 | left |
| view/history.rs:638 | joined |
| view/history.rs:638 | joined |
| view/history.rs:639 | turned_away |
| view/history.rs:639 | turned away |
| view/history.rs:640 | built |
| view/history.rs:640 | built |
| view/history.rs:641 | split |
| view/history.rs:641 | split |
| view/history.rs:642 | traded |
| view/history.rs:642 | trade |
| view/history.rs:643 | custom_formed |
| view/history.rs:643 | custom formed |
| view/history.rs:644 | caravan_returned |
| view/history.rs:644 | caravan returned |
| view/history.rs:645 | caravan_lost |
| view/history.rs:645 | caravan lost |
| view/history.rs:646 | hunted |
| view/history.rs:646 | hunted |
| view/history.rs:647 | cave_in |
| view/history.rs:647 | cave in |
| view/history.rs:648 | collapse |
| view/history.rs:648 | collapse |
| view/history.rs:649 | paired |
| view/history.rs:649 | paired |
| view/history.rs:650 | old_founded |
| view/history.rs:650 | founded |
| view/history.rs:651 | old_trouble |
| view/history.rs:651 | trouble |
| view/history.rs:652 | old_ended |
| view/history.rs:652 | left empty |
| view/history.rs:653 | old_answered |
| view/history.rs:653 | answered |
| view/history.rs:654 | lived |
| view/history.rs:654 | lives lived |
| view/history.rs:657 | realm_founded |
| view/history.rs:657 | settlements founded |
| view/history.rs:658 | realm_ended |
| view/history.rs:658 | settlements emptied |
| view/history.rs:659 | realm_polity_founded |
| view/history.rs:659 | realms rose |
| view/history.rs:660 | realm_polity_ended |
| view/history.rs:660 | realms fell |
| view/history.rs:661 | realm_succeeded |
| view/history.rs:661 | new rulers |
| view/history.rs:662 | realm_plague |
| view/history.rs:662 | plague |
| view/history.rs:663 | realm_famine |
| view/history.rs:663 | famine |
| view/history.rs:671 | {w} {n} |
| view/items.rs:10 | treasured |
| view/items.rs:27 |  \| custody: {} |
| view/items.rs:30 |  \| with them now |
| view/items.rs:34 |  \| fights: {}, hunts: {} |
| view/knowing.rs:28 | talk |
| view/knowing.rs:29 | tend |
| view/knowing.rs:30 | forage |
| view/knowing.rs:31 | eat_item |
| view/knowing.rs:119 | nothing to gather |
| view/knowing.rs:120 | they left |
| view/knowing.rs:130 | talk {:.2} ({}/{}), tend {:.2} ({}/{}), forage {:.2} ({}/{}), eat_item {:.2} ({}/{}); nothing to gather {}, they left {} |
| view/known.rs:62 |  AND NOT (kind LIKE 'realm\\_%' ESCAPE '\\' AND tick >= {}) |
| view/known.rs:101 | something since moved |
| view/known.rs:103 | a food plant |
| view/known.rs:105 | a {} |
| view/known.rs:106 | a place since gone |
| view/known.rs:110 | a {} |
| view/known.rs:111 | someone |
| view/known.rs:113 | water |
| view/known.rs:114 | how the water looked |
| view/known_world.rs:12 | a village |
| view/known_world.rs:13 | a ruin |
| view/known_world.rs:14 | a mine |
| view/known_world.rs:15 | a forest |
| view/known_world.rs:16 | a lakeshore |
| view/known_world.rs:22 | north |
| view/known_world.rs:23 | east |
| view/known_world.rs:24 | south |
| view/known_world.rs:25 | west |
| view/known_world.rs:32 | a couple |
| view/known_world.rs:33 | a few |
| view/known_world.rs:34 | a dozen or so |
| view/known_world.rs:35 | many |
| view/known_world.rs:43 | [b]What the region knows[/b] / Not the world as it is: what the people of the region have seen, heard and been told. /  / [b]Places beyond the region[/b] /  |
| view/known_world.rs:48 | None. Nobody here has been past the region's edge or met anyone who has. /  |
| view/known_world.rs:58 | {}, {}, {} out to the {}; known in {} /  |
| view/known_world.rs:61 | day |
| view/known_world.rs:61 | days |
| view/known_world.rs:63 |  and  |
| view/known_world.rs:66 | Of anywhere else, nothing is known. /  / [b]Strangers[/b] /  |
| view/known_world.rs:69 | No strangers are about that anyone has seen. /  |
| view/known_world.rs:73 | coming |
| view/known_world.rs:74 | camped near |
| view/known_world.rs:75 | leaving |
| view/known_world.rs:83 | A band from {} |
| view/known_world.rs:85 | A band of strangers |
| view/known_world.rs:87 | {who}, {}, {state} /  |
| view/known_world.rs:89 |  / [b]On the road[/b] /  |
| view/known_world.rs:107 | somewhere not named |
| view/known_world.rs:109 | to trade |
| view/known_world.rs:110 | to look |
| view/known_world.rs:111 | to fetch what is wanted |
| view/known_world.rs:113 | A caravan of {} gone to {to} {what} /  |
| view/known_world.rs:119 | {} gone to {to}, {why} /  |
| view/known_world.rs:124 | Nobody is away. /  |
| view/known_world.rs:133 |  / [b]The lost[/b] / {lost} of those who came through have not been found. Whether they live, nobody here knows. /  |
| view/legends.rs:15 | the year before the portal |
| view/legends.rs:16 | 1 year after the portal |
| view/legends.rs:17 | {n} years after the portal |
| view/legends.rs:18 | {} years before the portal |
| view/legends.rs:23 | [url={kind}:{id}]{text}[/url] |
| view/legends.rs:29 | site |
| view/legends.rs:30 | a place |
| view/legends.rs:36 | figure |
| view/legends.rs:37 | someone |
| view/legends.rs:42 | species |
| view/legends.rs:48 | people |
| view/legends.rs:49 | a people |
| view/legends.rs:55 | polity |
| view/legends.rs:56 | a realm |
| view/legends.rs:81 | the year of the portal |
| view/legends.rs:93 | [color=#9a9a9a]{}[/color]  {} |
| view/legends.rs:103 | archives: |
| view/legends.rs:103 | work: |
| view/legends.rs:106 | crossing:0 |
| view/legends.rs:115 | why: |
| view/legends.rs:119 | person: |
| view/legends.rs:125 | archives:0 |
| view/legends.rs:127 | [b]Legends[/b] /  / This region's world has no recorded history beyond it. |
| view/legends.rs:132 | people |
| view/legends.rs:133 | site |
| view/legends.rs:134 | figure |
| view/legends.rs:135 | polity |
| view/legends.rs:136 | war |
| view/legends.rs:137 | species |
| view/legends.rs:138 | culture |
| view/legends.rs:139 | beast |
| view/legends.rs:140 | community |
| view/legends.rs:142 | known |
| view/legends.rs:148 | [url=archives:0]Earlier ages and surviving works[/url] /  /  |
| view/legends.rs:172 | [b]{}[/b] / A huge thing of {}, of {} parts ({plan}). It woke {} {}. /  |
| view/legends.rs:178 | underworld |
| view/legends.rs:179 | in the underworld |
| view/legends.rs:181 | in the deep caverns |
| view/legends.rs:187 | It left {} empty. /  |
| view/legends.rs:189 | beast |
| view/legends.rs:191 |  / [b]The record[/b] /  |
| view/legends.rs:192 |  /  |
| view/legends.rs:193 |  /  |
| view/legends.rs:195 |  / [url=world:0]The world[/url] |
| view/legends.rs:206 | [b]{}[/b], a culture of {}. /  |
| view/legends.rs:213 | It grew at {}, far from the homeland, {} (from {}). /  |
| view/legends.rs:216 | culture |
| view/legends.rs:219 | The culture of their homeland. /  |
| view/legends.rs:221 | They {}. /  / [b]What they hold[/b] /  |
| view/legends.rs:225 | Nothing more firmly than their neighbours. /  |
| view/legends.rs:228 | That {}. /  |
| view/legends.rs:236 |  / Held in {} now. /  |
| view/legends.rs:237 | settlement |
| view/legends.rs:237 | settlements |
| view/legends.rs:241 | They name {} for {}. /  |
| view/legends.rs:245 | They hold a grudge against {}. /  |
| view/legends.rs:257 |  / [b]Who they deal with[/b] /  |
| view/legends.rs:262 | , and one marriage |
| view/legends.rs:263 | , and {n} marriages |
| view/legends.rs:266 | {}: {} caravans{married}, the last {}. /  |
| view/legends.rs:267 | culture |
| view/legends.rs:281 |  / [b]What they tell[/b] /  |
| view/legends.rs:284 |  (a later telling) |
| view/legends.rs:289 | {}{later}, {}. /  |
| view/legends.rs:310 | [b]{}[/b] / {}. /  / A body of {} parts ({}), {:.0} to {:.0} cm tall and {:.0} to {:.0} kg; comfortable from {:.0} to {:.0} degrees, {}. They live in {}, build {}, and pair {}. /  |
| view/legends.rs:327 | bare |
| view/legends.rs:327 | bare-skinned |
| view/legends.rs:328 | in {c} |
| view/legends.rs:331 | household |
| view/legends.rs:331 | households |
| view/legends.rs:332 | {o}s |
| view/legends.rs:336 | pair |
| view/legends.rs:336 | for life |
| view/legends.rs:337 | group |
| view/legends.rs:337 | in groups |
| view/legends.rs:338 | rarely |
| view/legends.rs:348 |  / [b]Peoples of this kind[/b] /  |
| view/legends.rs:350 | None in this world. /  |
| view/legends.rs:352 |  /  |
| view/legends.rs:373 | [b]The region[/b] /  |
| view/legends.rs:377 | it {how} |
| view/legends.rs:378 | {} living |
| view/legends.rs:381 | {}, {}: {state} /  |
| view/legends.rs:382 | community |
| view/legends.rs:383 | year |
| view/legends.rs:383 | years |
| view/legends.rs:386 |  /  |
| view/legends.rs:396 | [b]{}[/b] / Founded {} ago, at {}. /  |
| view/legends.rs:398 | year |
| view/legends.rs:398 | years |
| view/legends.rs:402 | It {how}. /  |
| view/legends.rs:403 | {} live in it now. /  |
| view/legends.rs:406 |  / [url=world:0]The world[/url] |
| view/legends.rs:431 | [b]Living[/b] |
| view/legends.rs:431 | [b]Remembered[/b] |
| view/legends.rs:435 |  / {head} /  |
| view/legends.rs:437 | {} /  |
| view/legends.rs:437 | person |
| view/legends.rs:440 | and {} more /  |
| view/legends.rs:456 | person |
| view/legends.rs:463 | died |
| view/legends.rs:464 | left the valley |
| view/legends.rs:465 | sent away |
| view/legends.rs:466 | parted |
| view/legends.rs:477 | [b]{}[/b] /  |
| view/legends.rs:483 | Lives in |
| view/legends.rs:483 | Lived in |
| view/legends.rs:484 | {verb} {}. /  |
| view/legends.rs:484 | community |
| view/legends.rs:488 | Belongs to no community. /  |
| view/legends.rs:490 | Belonged to no community. /  |
| view/legends.rs:504 | {l} ({}) |
| view/legends.rs:509 | Mother |
| view/legends.rs:516 | Father |
| view/legends.rs:523 | Partner |
| view/legends.rs:531 | Former partner |
| view/legends.rs:533 | Former partners |
| view/legends.rs:538 | Children |
| view/legends.rs:546 |  / [b]Kin[/b] /  |
| view/legends.rs:548 | {what}: {} /  |
| view/legends.rs:552 |  / [b]Their years[/b] /  |
| view/legends.rs:554 | Nothing is recorded of them yet. /  |
| view/legends.rs:557 |  / [b]{}[/b] /  |
| view/legends.rs:559 | {} /  |
| view/legends.rs:562 | {closing} /  |
| view/legends.rs:565 |  / [url=world:0]The world[/url] |
| view/legends.rs:572 | {} /  / {}[b]The world[/b] / {} remembered before the portal. {} peoples, {} ({} still lived in), {} named figures, {} realms. /  / [b]Peoples[/b] /  |
| view/legends.rs:574 | known |
| view/legends.rs:574 | What the region knows (not the world as it is) |
| view/legends.rs:576 | year |
| view/legends.rs:576 | years |
| view/legends.rs:578 | settlement |
| view/legends.rs:578 | settlements |
| view/legends.rs:590 | {}, {} {}: {} /  |
| view/legends.rs:594 | settlement |
| view/legends.rs:594 | settlements |
| view/legends.rs:597 |  / [b]Realms[/b] /  |
| view/legends.rs:600 | ended {} ({cause}) |
| view/legends.rs:601 | since {} |
| view/legends.rs:604 | {} of the {}, seat {}: {state} /  |
| view/legends.rs:611 |  / [b]Wars[/b] (the latest) /  |
| view/legends.rs:614 | ended {} ({cause}) |
| view/legends.rs:615 | still fought |
| view/legends.rs:618 | {}: {state} /  |
| view/legends.rs:620 | war |
| view/legends.rs:623 | {} against {} |
| view/legends.rs:631 |  / [b]Beasts of the deep[/b] /  |
| view/legends.rs:634 | {}, woke {} /  |
| view/legends.rs:635 | beast |
| view/legends.rs:644 |  / The region lies among the {}. /  |
| view/legends.rs:661 | They live in the caverns under the land. Their first home was {}. |
| view/legends.rs:664 | Their first home was {}. |
| view/legends.rs:675 | They have no land of their own. |
| view/legends.rs:678 | They have no land of their own; households of them live in {}. |
| view/legends.rs:685 | [b]The {}[/b], {} {}. {home} /  / [b]What they hold[/b] /  |
| view/legends.rs:697 | That {}. /  |
| view/legends.rs:704 | culture |
| view/legends.rs:707 |  / [b]Cultures[/b] {} /  |
| view/legends.rs:710 |  / [b]Settlements[/b] {} founded, {alive} still lived in.{} /  |
| view/legends.rs:712 |  The largest: |
| view/legends.rs:722 | {}, a {} of {:.0} /  |
| view/legends.rs:730 |  / [b]Their realms[/b] /  |
| view/legends.rs:732 | {} /  |
| view/legends.rs:735 |  / [b]Remembered among them[/b] /  |
| view/legends.rs:749 | {}, {} /  |
| view/legends.rs:751 |  / [url=world:0]The world[/url] |
| view/legends.rs:761 | [b]{}[/b], a {} of the {}. / Founded {} |
| view/legends.rs:764 | mine |
| view/legends.rs:768 | ruin |
| view/legends.rs:774 |  by settlers from {} |
| view/legends.rs:776 | . /  |
| view/legends.rs:780 | Left empty {}: {cause}. At its height {:.0} lived there. /  |
| view/legends.rs:785 | {:.0} live there (at most {:.0}). /  |
| view/legends.rs:802 | They hold for trade: {}. /  |
| view/legends.rs:807 | {n} {} |
| view/legends.rs:812 | A caravan from the region traded {} for {} ({}). /  |
| view/legends.rs:815 | nothing |
| view/legends.rs:830 | a neighbour |
| view/legends.rs:832 | Traded {} {} to {with} for {} {} ({}). /  |
| view/legends.rs:847 | the seat of |
| view/legends.rs:849 | part of |
| view/legends.rs:851 | It is {role} the realm of {}. /  |
| view/legends.rs:856 |  / [b]What is told of it[/b] /  |
| view/legends.rs:866 | culture |
| view/legends.rs:869 |  (a later telling) |
| view/legends.rs:874 | {who} say: {}{later}, {}. /  |
| view/legends.rs:888 |  / [b]Born here[/b] ({}) /  |
| view/legends.rs:890 | {}, {} /  |
| view/legends.rs:893 | site |
| view/legends.rs:895 |  / [b]The record[/b] /  |
| view/legends.rs:896 |  /  |
| view/legends.rs:897 |  /  |
| view/legends.rs:900 |  / {}  [url=world:0]The world[/url] |
| view/legends.rs:912 | [b]{}[/b], {} of the {}. / Born {} at {} |
| view/legends.rs:920 | , child of {} |
| view/legends.rs:922 | . /  |
| view/legends.rs:924 | Died {} ({cause}), aged {}. /  |
| view/legends.rs:931 | Last recorded at {}. Present home unknown. /  |
| view/legends.rs:937 | Lives at {}, aged {}. /  |
| view/legends.rs:945 |  / [b]Children[/b] /  |
| view/legends.rs:947 | {} /  |
| view/legends.rs:950 | figure |
| view/legends.rs:952 |  / [b]The record[/b] /  |
| view/legends.rs:953 |  /  |
| view/legends.rs:954 |  /  |
| view/legends.rs:957 |  / {}  [url=world:0]The world[/url] |
| view/legends.rs:969 | [b]The realm of {}[/b], of the {}. / Its seat is {}, since {}. /  |
| view/legends.rs:976 | It came to an end {}: {cause}. /  |
| view/legends.rs:977 | Ruled now by {}. /  |
| view/legends.rs:978 | Nobody rules it now. /  |
| view/legends.rs:981 | {} to it. /  |
| view/legends.rs:982 | settlement belongs |
| view/legends.rs:982 | settlements belong |
| view/legends.rs:988 | , until {} ({why}) |
| view/legends.rs:992 | Allied with {} against {}, {}{ended}. /  |
| view/legends.rs:998 | polity |
| view/legends.rs:1000 |  / [b]The record[/b] /  |
| view/legends.rs:1001 |  /  |
| view/legends.rs:1002 |  /  |
| view/legends.rs:1005 |  / {}  [url=world:0]The world[/url] |
| view/legends.rs:1098 | [b]The war between {} and {}[/b] / Begun {}: {}. /  |
| view/legends.rs:1107 | Ended {}: {cause}. {} battles were fought. /  |
| view/legends.rs:1112 | Still fought; {} battles so far. /  |
| view/legends.rs:1114 | war |
| view/legends.rs:1116 |  / [b]The record[/b] /  |
| view/legends.rs:1117 |  /  |
| view/legends.rs:1118 |  /  |
| view/legends.rs:1120 |  / [url=world:0]The world[/url] |
| view/look.rs:12 | tunic |
| view/look.rs:13 | dress |
| view/look.rs:14 | apron |
| view/look.rs:15 | cloak |
| view/look.rs:16 | coat |
| view/look.rs:17 | workshirt |
| view/look.rs:18 | robe |
| view/look.rs:19 | vest |
| view/look.rs:22 | pickaxe |
| view/look.rs:22 | axe |
| view/look.rs:22 | basket |
| view/look.rs:22 | hoe |
| view/look.rs:22 | bundle |
| view/look.rs:22 | bucket |
| view/look.rs:22 | sack |
| view/look.rs:22 | spear |
| view/look.rs:32 | tunic |
| view/look.rs:33 | apron |
| view/look.rs:34 | cloak |
| view/look.rs:35 | coat |
| view/look.rs:36 | workshirt |
| view/look.rs:37 | vest |
| view/mod.rs:42 | douse |
| view/mod.rs:43 | by lightning |
| view/mod.rs:43 | lightning |
| view/mod.rs:44 | flare |
| view/music.rs:20 | mourn |
| view/music.rs:22 | welcome |
| view/narrate.rs:39 | {} and {} |
| view/narrate.rs:68 | rats |
| view/narrate.rs:68 | swarm of rats |
| view/narrate.rs:81 | {n} {unit} |
| view/narrate.rs:131 |  and  |
| view/narrate.rs:140 |  and  |
| view/narrate.rs:144 | day |
| view/narrate.rs:144 | days |
| view/narrate.rs:148 | year |
| view/narrate.rs:148 | years |
| view/narrate.rs:152 | tile |
| view/narrate.rs:152 | tiles |
| view/narrate.rs:157 | empty-handed |
| view/narrate.rs:159 | with {} of food |
| view/narrate.rs:159 | portion |
| view/narrate.rs:159 | portions |
| view/narrate.rs:168 | community {} |
| view/narrate.rs:2107 | It was over {}. |
| view/narrate.rs:2113 | because they were  |
| view/narrate.rs:2114 | the missing |
| view/narrate.rs:2115 | They were worried about the people still missing. |
| view/narrate.rs:2117 | The thought weighing most on them was “{thought}”. |
| view/narrate.rs:2118 | They broke down {cause}. |
| view/narrate.rs:2121 | No one could name the cause. |
| view/narrate.rs:2153 | some {} |
| view/narrate.rs:2154 | a torch |
| view/narrate.rs:2155 | a sheaf of grain |
| view/narrate.rs:2156 | a stone block |
| view/narrate.rs:2172 | clothes |
| view/narrate.rs:2173 | a set of clothes |
| view/narrate.rs:2178 | aeiouAEIOU |
| view/narrate.rs:2179 | {} {what} |
| view/narrate.rs:2179 | an |
| view/narrate.rs:2179 | a |
| view/narrate.rs:2185 | first |
| view/narrate.rs:2186 | second |
| view/narrate.rs:2187 | third |
| view/narrate.rs:2188 | fourth |
| view/narrate.rs:2189 | fifth |
| view/narrate.rs:2190 | {n}th |
| view/stories.rs:95 | the tale that  |
| view/stories.rs:107 | Cause and consequence |
| view/stories.rs:120 | A skill passes on |
| view/stories.rs:137 | A tale travels |
| view/stories.rs:145 | Accusation and judgement |
| view/stories.rs:152 | A wound heals |
| view/stories.rs:158 | Illness and care |
| view/stories.rs:170 | Illness and care |
| view/summary.rs:85 | died |
| view/summary.rs:86 | born |
| view/summary.rs:87 | paired |
| view/summary.rs:88 | arrived |
| view/summary.rs:89 | joined |
| view/summary.rs:90 | left |
| view/summary.rs:91 | exiled |
| view/summary.rs:92 | captured |
| view/summary.rs:93 | returned |
| view/summary.rs:94 | broke |
| view/summary.rs:95 | craft_lost |
| view/summary.rs:96 | role |
| view/summary.rs:122 | wild_death:{species:?}:{cause} |
| view/summary.rs:148 | '{k}' |
| view/summary.rs:404 |  more |
| view/summary.rs:405 | {lines}{more} {label} lines |
| view/summary.rs:407 |  ({} events) |
| view/summary.rs:432 |  /  /  |
| view/summary.rs:435 | [b]What changed[/b] /  |
| view/summary.rs:443 | [b]Also noted[/b] /  |
| view/summary.rs:515 | {} (x{}) |
| view/summary.rs:552 | Following |
| view/summary.rs:554 | Favourite |
| view/summary.rs:556 | [lb] |
| view/summary.rs:557 | [color=#efc889][b]{label} · {name}[/b][/color] |
| view/summary.rs:566 |    [color=#bdb5a8]{}[/color] / {} /  /  |
| view/summary.rs:572 | [color=#9fd8d2][b]{}[/b][/color] /  |
| view/summary.rs:575 | [color=#bdb5a8]{}[/color]   {} /  |
| view/summary.rs:577 | [lb] |
| view/summary.rs:715 | previous_day |
| view/summary.rs:716 | current_day |
| view/summary.rs:717 | previous_season |
| view/summary.rs:718 | current_season |
| view/waiting.rs:17 | Planned: {} ({}) |
| view/waiting.rs:35 | {n} has taken it |
| view/waiting.rs:38 | set aside after {} failed tries |
| view/waiting.rs:45 | {n}'s own undertaking, not yet begun |
| view/waiting.rs:46 | the one who took it on is gone |
| view/waiting.rs:61 | nobody of {} is left to do it |
| view/waiting.rs:62 | nobody is left to do it |
| view/waiting.rs:67 | are children |
| view/waiting.rs:68 | will not dig into the deep |
| view/waiting.rs:69 | will not fell a living tree |
| view/waiting.rs:70 | do not know the craft |
| view/waiting.rs:71 | gave up on it lately |
| view/waiting.rs:93 | {n} {what} |
| view/waiting.rs:97 | nobody can: {} |
| view/waiting.rs:100 | it waits for morning |
| view/waiting.rs:103 | 1 could take it; other work weighs more for now |
| view/waiting.rs:105 | {able} could take it; other work weighs more for now |
| view/waiting.rs:160 | waiting for {need} {what}; none lies anywhere in the region |
| view/waiting.rs:174 | are children |
| view/waiting.rs:174 | is a child |
| view/waiting.rs:175 | do not know the craft |
| view/waiting.rs:175 | does not know the craft |
| view/watcher.rs:25 | someone |
| view/watcher.rs:32 | Sleep near family at {at} |
| view/watcher.rs:33 | Have a sheltered place of their own |
| view/watcher.rs:34 | Establish a shared hearth |
| view/watcher.rs:35 | Visit the old camp at {at} |
| view/watcher.rs:36 | Carve something beautiful |
| view/watcher.rs:37 | Earn a role through regular work |
| view/watcher.rs:38 | A bed of their own |
| view/watcher.rs:39 | Grow closer to {} |
| view/watcher.rs:40 | Settle a grievance with {} |
| view/watcher.rs:41 | Keep food in reserve |
| view/watcher.rs:42 | Find a place in the community |
| view/watcher.rs:43 | Look after {} |
| view/watcher.rs:44 | Make peace with {} |
| view/watcher.rs:45 | Train a successor |
| view/watcher.rs:46 | Master {skill:?} |
| view/watcher.rs:51 | Finish {} at {} |
| view/watcher.rs:52 | Finish work on order #{} |
| view/watcher.rs:54 | Study {} (#{}) |
| view/watcher.rs:57 | Make something fine through {} |
| view/watcher.rs:66 | unresolved |
| view/watcher.rs:68 | {} of {n} lessons taught |
| view/watcher.rs:69 | {:.0}% progress |
| view/watcher.rs:72 | {goal} · {progress} /   Since {since}, due {} |
| view/watcher.rs:76 | {goal} · {} (began {since}) |
| view/watcher.rs:90 |  · reported by {name} |
| view/watcher.rs:95 | fresh  |
| view/watcher.rs:96 | foul  |
| view/watcher.rs:97 | salt  |
| view/watcher.rs:98 | brackish  |
| view/watcher.rs:102 | calm  |
| view/watcher.rs:103 | rising  |
| view/watcher.rs:104 | in spate  |
| view/watcher.rs:110 | {detail}({}, {}, z{}) · {:.0}% · {}{source} |
| view/watcher.rs:138 | One of them is no longer here. |
| view/watcher.rs:144 | {} pinned. Select someone else to compare memories. |
| view/watcher.rs:184 | {} and {} have no differing sightings on record. |
| view/watcher.rs:189 | {} and {} · {} differences |
| view/watcher.rs:200 | no record |
| view/watcher.rs:203 | {} /   {}  {} /   {}  {} |
| view/watcher.rs:259 |   [color=#e8c78a]First of this kind in 25 records[/color] |
| view/watcher.rs:268 |   [url=inspect:{}]See {name}[/url] |
| view/why.rs:25 | cheerful |
| view/why.rs:26 | content |
| view/why.rs:27 | low |
| view/why.rs:28 | miserable |
| view/why.rs:43 | afraid of {n} |
| view/why.rs:44 | grieving for {n} |
| view/why.rs:45 | angry with {n} |
| view/why.rs:46 | glad of {n} |
| view/why.rs:47 | in awe of {n} |
| view/why.rs:48 | ashamed before {n} |
| work/planner.rs:211 | the hearth is gone |
| work/planner.rs:220 | it is unfinished |
| work/planner.rs:222 | it is ruined |
| work/planner.rs:224 | it is under water |
| work/planner.rs:270 | the workstation here is not usable: {why} |
| work/planner.rs:277 | it is unfinished |
| work/planner.rs:279 | it is ruined |
| work/planner.rs:281 | it is under water |
| work/planner.rs:283 | it stands in water |
| work/planner.rs:423 | the water has gone |
| work/planner.rs:425 | nothing there is ready to cut |
| work/planner.rs:428 | there is no clay or sand to dig here |
| work/planner.rs:431 | the thing to mend is gone |
| work/planner.rs:436 | there is no rock left to cut here |
| work/planner.rs:439 | there is no snow left to clear |
| work/planner.rs:442 | there is nothing to sweep |
| work/planner.rs:505 | no wall holds the roof |
| work/planner.rs:511 | the site is under water |
| work/planner.rs:514 | the site is shut in |
| work/planner.rs:519 | something already stands there |
| world/gen/biome.rs:62 | wet |
| world/gen/biome.rs:64 | dry |
| world/gen/biome.rs:67 | mild |
| world/gen/biome.rs:69 | cold |
| world/gen/biome.rs:72 | stony |
| world/gen/biome.rs:74 | soft-soiled |
| world/gen/biome.rs:77 | a temperate region |
| world/gen/biome.rs:79 | a {} region |
| world/gen/biome.rs:114 | grassland |
| world/gen/biome.rs:115 | meadow |
| world/gen/biome.rs:116 | woodland |
| world/gen/biome.rs:117 | fen |
| world/gen/biome.rs:118 | heath |
| world/gen/biome.rs:119 | stony upland |
| world/gen/biome.rs:120 | fell |
| world/gen/biome.rs:121 | snowfield |
| world/gen/biome.rs:122 | bone forest |
| world/gen/biome.rs:130 | temperate and moderately moist, nothing stronger; its bare patches follow the world's character (gravel if stony, packed earth if dry, wet soil if wet, frozen soil if cold) |
| world/gen/biome.rs:134 | mild and moist ground in the meadow patches |
| world/gen/biome.rs:135 | moist ground under the forest field |
| world/gen/biome.rs:136 | wet lowland: high moisture on low ground |
| world/gen/biome.rs:137 | dry ground: low moisture |
| world/gen/biome.rs:138 | stony uplands: high stoniness, not wet |
| world/gen/biome.rs:139 | cold: low temperature |
| world/gen/biome.rs:140 | cold heights: very low temperature on high ground |
| world/gen/biome.rs:142 | above the underworld's stone: a deep cavern where it shows lies under this ground |
| world/gen/biome.rs:533 | gravel |
| world/gen/biome.rs:533 | scree |
| world/gen/biome.rs:533 | stony |
| world/gen/biome.rs:534 | packed_earth |
| world/gen/biome.rs:534 | sand |
| world/gen/biome.rs:534 | dry |
| world/gen/biome.rs:535 | wet_soil |
| world/gen/biome.rs:535 | mossy |
| world/gen/biome.rs:535 | wet |
| world/gen/biome.rs:536 | frozen_soil |
| world/gen/biome.rs:536 | cold |
| world/gen/biome.rs:723 | deep_water |
| world/gen/biome.rs:725 | water |
| world/gen/biome.rs:784 | character: wetness {:+.2} warmth {:+.2} stoniness {:+.2} ({}){} |
| world/gen/biome.rs:790 | , set by parameter |
| world/gen/biome.rs:792 | , from the seed |
| world/gen/biome.rs:798 | biome mix: {} |
| world/gen/biome.rs:814 |   {:<13} {:>5} columns: {} |
| world/gen/biome.rs:824 |   absent biomes: {} (the climate never reaches them here) |
| world/gen/biome.rs:828 | ground families: |
| world/gen/biome.rs:830 | water |
| world/gen/biome.rs:831 | deep_water |
| world/gen/biome.rs:836 | water |
| world/gen/biome.rs:836 | streams and lakes on low ground |
| world/gen/biome.rs:837 | deep_water |
| world/gen/biome.rs:837 | lake centres two or more tiles from any shore |
| world/gen/biome.rs:838 | chosen in {} |
| world/gen/biome.rs:850 |   {:<13}     0  absent: {}, and there are none |
| world/gen/biome.rs:855 |   {:<13}     0  absent: none of {} in this seed |
| world/gen/biome.rs:859 | grassland |
| world/gen/biome.rs:861 |   {:<13}     0  absent: none of {} here, and grassland takes it only when the region leans most to {}; this is {} |
| world/gen/biome.rs:865 | grassland |
| world/gen/biome.rs:874 |   {:<13}     0  absent: {} are here but the patch noise never picked it |
| world/gen/biome.rs:892 | flora draw: {} of {} wild kinds: {} |
| world/gen/biome.rs:897 | flora not drawn: {} |
| world/gen/biome.rs:899 | flora draw: not recorded in this world (legacy save) |
| world/gen/biome.rs:901 | plants: |
| world/gen/biome.rs:908 |   {:<17}     0  not drawn for this world |
| world/gen/biome.rs:919 | the forest field, scaled by biome |
| world/gen/biome.rs:920 | near water, most in fen |
| world/gen/biome.rs:921 | cave floors |
| world/gen/biome.rs:922 | sown by settlers |
| world/gen/biome.rs:923 | left where a tree is felled |
| world/gen/biome.rs:924 | in caverns, under the surface |
| world/gen/biome.rs:925 | the foot of rises, and {} |
| world/gen/biome.rs:932 | trees of {} |
| world/gen/biome.rs:936 | placed outside the surface biomes |
| world/gen/biome.rs:937 | in {} |
| world/gen/caverns.rs:65 | Glimmering |
| world/gen/caverns.rs:66 | Pale |
| world/gen/caverns.rs:67 | Echoing |
| world/gen/caverns.rs:68 | Drowned |
| world/gen/caverns.rs:69 | Sunken |
| world/gen/caverns.rs:70 | Dripping |
| world/gen/caverns.rs:71 | Whispering |
| world/gen/caverns.rs:72 | Long |
| world/gen/caverns.rs:73 | Lantern |
| world/gen/caverns.rs:74 | Old |
| world/gen/caverns.rs:75 | Silent |
| world/gen/caverns.rs:76 | Mothwing |
| world/gen/caverns.rs:78 | Hollow |
| world/gen/caverns.rs:78 | Vault |
| world/gen/caverns.rs:78 | Deep |
| world/gen/caverns.rs:78 | Hall |
| world/gen/caverns.rs:78 | Grotto |
| world/gen/caverns.rs:78 | Undercroft |
| world/gen/caverns.rs:80 | the {} {} |
| world/gen/mod.rs:67 | a valley |
| world/gen/mod.rs:68 | a plain |
| world/gen/mod.rs:69 | a plateau |
| world/gen/mod.rs:70 | a ridge |
| world/gen/mod.rs:71 | a coast |
| world/gen/mod.rs:72 | a marsh |
| world/gen/mouths.rs:210 | mouths: want {want}, {} cave cells near, {} faces |
| world/gen/mouths.rs:238 | mouths: {found} routes found, {failed} failed the walk, {apart} too near another, {} cut |

</details>

<!-- END GENERATED: strings-sim -->

### Strings in the client

Generated from `godot/scripts/` by the same script.

<!-- BEGIN GENERATED: strings-client -->
<!-- Written by tools/docs/readme_tables.py; edit the code, then rerun it. -->

#### On screen

HUD, feed, inspect panel, History, away summary, settings and the arrival screen. `%s`, `%d` and `%.2f` are filled at run time; `[b]` and `[color=...]` are BBCode.

<details><summary>508 strings (click to open)</summary>

| file:line | function | string |
|---|---|---|
| godot/scripts/main.gd:14 |  | [b]Mouse & Keys[/b] /  / [b]Mouse[/b] / Click any person or animal to inspect them (Follow, ★ Favourite, Go to) / Click any ground, water, or rock tile to inspect what it holds / Drag with any mouse button to pan (dragging stops following) / Mouse wheel zooms toward the pointer / Choose Hide UI to watch. Click or press Esc to return. / Click any feed line or top announcement to look where it happened /  / [b]Keys[/b] / [Space] pause   [1 2 3] speed   [Home] settlement   [Q] colonies / [, .] or PgUp/PgDn   level up and down / [C] camera director   [F] follow inspected   [J] ★ favourites / [P] people   [M] accounts   [H] history   [T] timelapse   [L] legends / [V] what the community has seen   [G] feed rate   [K] waiting work / [N] alerts   [Shift+N] pause on major   [B] details   [I] hide interface / [F10] perception lines   [F11] next sense / [F5] save   [F9] load   [O] settings   [?] help   [U] catch up   [E] feed log / [Ctrl+F1–8] set bookmark, [F1–8] go to it |
| godot/scripts/main.gd:369 | _start_debug_log | OSTROG_FLIGHT_RECORDER |
| godot/scripts/main.gd:375 | _start_debug_log | Flight Recorder could not start:  |
| godot/scripts/main.gd:377 | _start_debug_log | OSTROG_DEBUG_LOG |
| godot/scripts/main.gd:388 | _debug_log_on | command=client seed=%d ticks=%d stage=%s opening=%s load=%s |
| godot/scripts/main.gd:403 | _on_debug_log_toggled | Decision log:  |
| godot/scripts/main.gd:468 | _ready | None of your autosaves could be read. Existing files are untouched and automatic saving is off. |
| godot/scripts/main.gd:471 | _ready | A new region. Watch, or press H for history and O for settings. |
| godot/scripts/main.gd:499 | _show_setup | None of your autosaves could be read. Closing keeps the existing files untouched.  |
| godot/scripts/main.gd:500 | _show_setup | If you begin a new region, it gets its own autosaves. |
| godot/scripts/main.gd:580 | _prepare_new_autosaves | A new autosave ring could not be created. Existing files are untouched. F5 saves manually. |
| godot/scripts/main.gd:581 | _prepare_new_autosaves | AUTOSAVE_RECOVERY could not reserve a separate ring; original rings untouched |
| godot/scripts/main.gd:814 | _save_and_quit | no time left for the final checkpoint |
| godot/scripts/main.gd:841 | _show_close_status | Saving is taking longer than expected. Ostrog will stay open until the write finishes. |
| godot/scripts/main.gd:841 | _show_close_status | Saving before exit… |
| godot/scripts/main.gd:902 | _poll_save_result | saved (%.0f ms capture) |
| godot/scripts/main.gd:912 | _queue_manual_save | saving… |
| godot/scripts/main.gd:1026 | _build_ui | Follow [F] |
| godot/scripts/main.gd:1026 | _build_ui | Keep the camera on this person [F] |
| godot/scripts/main.gd:1033 | _build_ui | ☆ Favourite |
| godot/scripts/main.gd:1033 | _build_ui | Mark or unmark this person as a favourite to watch |
| godot/scripts/main.gd:1042 | _build_ui | Why? |
| godot/scripts/main.gd:1042 | _build_ui | Show why this person is doing what they do: the options they weighed and what they put off |
| godot/scripts/main.gd:1050 | _build_ui | Pin memory |
| godot/scripts/main.gd:1050 | _build_ui | Pin this person, then inspect a second person to compare their remembered places |
| godot/scripts/main.gd:1057 | _build_ui | Moments |
| godot/scripts/main.gd:1057 | _build_ui | Read recent records and open links to their recorded causes. Close and reopen to refresh. |
| godot/scripts/main.gd:1070 | _build_ui | Go to |
| godot/scripts/main.gd:1070 | _build_ui | Centre the camera on this person now |
| godot/scripts/main.gd:1081 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1081 | _build_ui | Close the inspect panel [Esc] |
| godot/scripts/main.gd:1087 | _build_ui | Character sheet |
| godot/scripts/main.gd:1087 | _build_ui | Skills, history, relationships, body and knowledge |
| godot/scripts/main.gd:1097 | _build_ui | 10212bfa |
| godot/scripts/main.gd:1135 | _build_ui | Block inspection |
| godot/scripts/main.gd:1139 | _build_ui | Go to |
| godot/scripts/main.gd:1139 | _build_ui | Centre the camera on this block |
| godot/scripts/main.gd:1148 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1148 | _build_ui | Close block inspection [Esc] |
| godot/scripts/main.gd:1174 | _build_ui | ★ Favourites   (click a person to inspect & star them) |
| godot/scripts/main.gd:1178 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1178 | _build_ui | Close favourites [J or Esc] |
| godot/scripts/main.gd:1190 | _build_ui | No favourites yet. Click anyone in the region and press '☆ Favourite' on their panel to keep track of them here. |
| godot/scripts/main.gd:1209 | _build_ui | People |
| godot/scripts/main.gd:1213 | _build_ui | Trades |
| godot/scripts/main.gd:1213 | _build_ui | Current trade and strongest skill, ten people at a time |
| godot/scripts/main.gd:1215 | _build_ui | Previous |
| godot/scripts/main.gd:1215 | _build_ui | Previous ten people |
| godot/scripts/main.gd:1216 | _build_ui | Next |
| godot/scripts/main.gd:1216 | _build_ui | Next ten people |
| godot/scripts/main.gd:1219 | _build_ui | Waiting work [K] |
| godot/scripts/main.gd:1219 | _build_ui | Orders unclaimed for an hour or longer |
| godot/scripts/main.gd:1220 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1220 | _build_ui | Close people [P or Esc] |
| godot/scripts/main.gd:1232 | _build_ui | Nobody lives in the region. |
| godot/scripts/main.gd:1249 | _build_ui | Waiting work: what nobody has taken, and why |
| godot/scripts/main.gd:1253 | _build_ui | Trades |
| godot/scripts/main.gd:1253 | _build_ui | See community trades and skills |
| godot/scripts/main.gd:1254 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1254 | _build_ui | Close waiting work [K or Esc] |
| godot/scripts/main.gd:1279 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1279 | _build_ui | Close help [? or Esc] |
| godot/scripts/main.gd:1310 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1310 | _build_ui | Close history / summary [H or Esc] |
| godot/scripts/main.gd:1334 | _build_ui | While you were away |
| godot/scripts/main.gd:1340 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1340 | _build_ui | Close Catch Up [Esc] |
| godot/scripts/main.gd:1353 | _build_ui | Catch Up:  |
| godot/scripts/main.gd:1370 | _build_ui | Feed log |
| godot/scripts/main.gd:1376 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1376 | _build_ui | Close feed log [E or Esc] |
| godot/scripts/main.gd:1384 | _build_ui | Feed log: show  |
| godot/scripts/main.gd:1388 | _build_ui | Name… |
| godot/scripts/main.gd:1389 | _build_ui | Keep only the lines naming this person |
| godot/scripts/main.gd:1412 | _build_ui | ← Back [Backspace] |
| godot/scripts/main.gd:1412 | _build_ui | Return to the previous Legends page [Backspace] |
| godot/scripts/main.gd:1419 | _build_ui | World overview |
| godot/scripts/main.gd:1419 | _build_ui | Open the top-level world page |
| godot/scripts/main.gd:1420 | _build_ui | world:0 |
| godot/scripts/main.gd:1421 | _build_ui | world:0 |
| godot/scripts/main.gd:1422 | _build_ui | world:0 |
| godot/scripts/main.gd:1428 | _build_ui | Close [Esc] |
| godot/scripts/main.gd:1428 | _build_ui | Close Legends [L or Esc] |
| godot/scripts/main.gd:1544 | _fill_waiting | Nothing is waiting: every order has been taken, or was posted within the hour. |
| godot/scripts/main.gd:1560 | _fill_waiting | Go to |
| godot/scripts/main.gd:1560 | _fill_waiting | Look where it waits |
| godot/scripts/main.gd:1595 | _build_watch_strip | c9dcdf |
| godot/scripts/main.gd:1599 | _build_watch_strip | Pause |
| godot/scripts/main.gd:1599 | _build_watch_strip | Pause or resume  [Space] |
| godot/scripts/main.gd:1600 | _build_watch_strip | Normal speed  [1] |
| godot/scripts/main.gd:1600 | _build_watch_strip | Triple speed  [2] |
| godot/scripts/main.gd:1601 | _build_watch_strip | Fast forward  [3] |
| godot/scripts/main.gd:1601 | _build_watch_strip | People |
| godot/scripts/main.gd:1601 | _build_watch_strip | People and trades  [P] |
| godot/scripts/main.gd:1602 | _build_watch_strip | Colonies |
| godot/scripts/main.gd:1602 | _build_watch_strip | Watch the settlements in this region  [Q] |
| godot/scripts/main.gd:1603 | _build_watch_strip | Events |
| godot/scripts/main.gd:1603 | _build_watch_strip | Read recent events  [E] |
| godot/scripts/main.gd:1604 | _build_watch_strip | Arrivals |
| godot/scripts/main.gd:1604 | _build_watch_strip | Show or hide the travellers at the crossing |
| godot/scripts/main.gd:1605 | _build_watch_strip | Details  ▴ |
| godot/scripts/main.gd:1605 | _build_watch_strip | Show the full interface  [B] |
| godot/scripts/main.gd:1606 | _build_watch_strip | Hide UI |
| godot/scripts/main.gd:1606 | _build_watch_strip | Watch the world alone  [I]    ·    Click or press Esc to return |
| godot/scripts/main.gd:1615 | _build_watch_strip | e5edef |
| godot/scripts/main.gd:1632 | _watch_action | Hide |
| godot/scripts/main.gd:1671 | _update_watch_strip | Play |
| godot/scripts/main.gd:1671 | _update_watch_strip | Pause |
| godot/scripts/main.gd:1673 | _update_watch_strip | spd1 |
| godot/scripts/main.gd:1673 | _update_watch_strip | spd2 |
| godot/scripts/main.gd:1673 | _update_watch_strip | spd3 |
| godot/scripts/main.gd:1674 | _update_watch_strip | ffce7e |
| godot/scripts/main.gd:1675 | _update_watch_strip | People   %d |
| godot/scripts/main.gd:1677 | _update_watch_strip | Close |
| godot/scripts/main.gd:1677 | _update_watch_strip | Arrivals |
| godot/scripts/main.gd:1681 | _set_more | Less  ▾ |
| godot/scripts/main.gd:1681 | _set_more | More  ▴ |
| godot/scripts/main.gd:1709 | _build_bottom_bar | Colonies |
| godot/scripts/main.gd:1709 | _build_bottom_bar | Watch local settlements  [Q] |
| godot/scripts/main.gd:1726 | _build_bottom_bar | ffda97 |
| godot/scripts/main.gd:1729 | _build_bottom_bar | More |
| godot/scripts/main.gd:1729 | _build_bottom_bar | Levels, timelapse, knowledge, feed, alerts and camera marks |
| godot/scripts/main.gd:1736 | _build_bottom_bar | ▼ Quiet |
| godot/scripts/main.gd:1736 | _build_bottom_bar | Return to the compact viewing strip  [B] |
| godot/scripts/main.gd:1769 | _build_bottom_bar | Keep playing [Esc] |
| godot/scripts/main.gd:1769 | _build_bottom_bar | Keep the region as it is |
| godot/scripts/main.gd:1773 | _build_bottom_bar | Load |
| godot/scripts/main.gd:1773 | _build_bottom_bar | Load the saved region |
| godot/scripts/main.gd:1798 | _build_bottom_bar | Return / recover [Esc] |
| godot/scripts/main.gd:1798 | _build_bottom_bar | Return to retry with F5 or recover a save with F9 |
| godot/scripts/main.gd:1799 | _build_bottom_bar | Exit without saving |
| godot/scripts/main.gd:1799 | _build_bottom_bar | Discard changes since the last save and exit |
| godot/scripts/main.gd:1816 | _build_bottom_bar | Camera bookmarks (F1–F8) |
| godot/scripts/main.gd:1820 | _build_bottom_bar | Close |
| godot/scripts/main.gd:1820 | _build_bottom_bar | Close bookmarks |
| godot/scripts/main.gd:1833 | _build_bottom_bar | Go F%d |
| godot/scripts/main.gd:1833 | _build_bottom_bar | Jump to bookmark F%d [F%d] |
| godot/scripts/main.gd:1841 | _build_bottom_bar | bookmark %d not set yet (click Set) |
| godot/scripts/main.gd:1843 | _build_bottom_bar | Set |
| godot/scripts/main.gd:1843 | _build_bottom_bar | Save current camera to bookmark F%d [Ctrl+F%d] |
| godot/scripts/main.gd:1845 | _build_bottom_bar | bookmark %d set |
| godot/scripts/main.gd:1859 | _set_bar_visible | ▼ Quiet |
| godot/scripts/main.gd:1859 | _set_bar_visible | ▲ Bar |
| godot/scripts/main.gd:1877 | _set_feed_rate | Feed rate:  |
| godot/scripts/main.gd:1900 | _cycle_name_tags | Name tags:  |
| godot/scripts/main.gd:1901 | _cycle_name_tags | name tags:  |
| godot/scripts/main.gd:1906 | _cycle_feed_rate | feed rate:  |
| godot/scripts/main.gd:1920 | _on_bar_pressed | spd1 |
| godot/scripts/main.gd:1922 | _on_bar_pressed | spd2 |
| godot/scripts/main.gd:1924 | _on_bar_pressed | spd3 |
| godot/scripts/main.gd:1969 | _on_bar_pressed | world:0 |
| godot/scripts/main.gd:1970 | _on_bar_pressed | world:0 |
| godot/scripts/main.gd:1974 | _on_bar_pressed | view: %s |
| godot/scripts/main.gd:1974 | _on_bar_pressed | what the community has seen |
| godot/scripts/main.gd:1980 | _on_bar_pressed | announce:  |
| godot/scripts/main.gd:1984 | _on_bar_pressed | pause on major events:  |
| godot/scripts/main.gd:2049 | _update_bar_buttons | ▶ Play |
| godot/scripts/main.gd:2049 | _update_bar_buttons | ⏸ Pause |
| godot/scripts/main.gd:2053 | _update_bar_buttons | Director: on |
| godot/scripts/main.gd:2053 | _update_bar_buttons | Director: off |
| godot/scripts/main.gd:2054 | _update_bar_buttons | Known: on |
| godot/scripts/main.gd:2054 | _update_bar_buttons | Known: all |
| godot/scripts/main.gd:2056 | _update_bar_buttons | Feed:  |
| godot/scripts/main.gd:2057 | _update_bar_buttons | Alerts:  |
| godot/scripts/main.gd:2058 | _update_bar_buttons | Pause!: on |
| godot/scripts/main.gd:2058 | _update_bar_buttons | Pause!: off |
| godot/scripts/main.gd:2060 | _update_bar_buttons | ★ Favs (%d) |
| godot/scripts/main.gd:2060 | _update_bar_buttons | ★ Favs |
| godot/scripts/main.gd:2066 | _update_inspect_buttons | Following [F] |
| godot/scripts/main.gd:2066 | _update_inspect_buttons | Follow [F] |
| godot/scripts/main.gd:2068 | _update_inspect_buttons | Why? (on) |
| godot/scripts/main.gd:2068 | _update_inspect_buttons | Why? |
| godot/scripts/main.gd:2070 | _update_inspect_buttons | ★ Favourited |
| godot/scripts/main.gd:2070 | _update_inspect_buttons | ☆ Favourite |
| godot/scripts/main.gd:2098 | _toggle_accounts | crossing:0 |
| godot/scripts/main.gd:2099 | _toggle_accounts | crossing:0 |
| godot/scripts/main.gd:2149 | _toggle_arrival_cards | Hide |
| godot/scripts/main.gd:2149 | _toggle_arrival_cards | Show |
| godot/scripts/main.gd:2170 | _build_arrival | THE ARRIVALS |
| godot/scripts/main.gd:2171 | _build_arrival | eed198 |
| godot/scripts/main.gd:2177 | _build_arrival | Hide |
| godot/scripts/main.gd:2177 | _build_arrival | Collapse or reopen the arrival cards |
| godot/scripts/main.gd:2195 | _build_arrival | Follow   ·    |
| godot/scripts/main.gd:2195 | _build_arrival | Follow %s and inspect their choices |
| godot/scripts/main.gd:2197 | _build_arrival | ffdda5 |
| godot/scripts/main.gd:2212 | _build_arrival | At the crossing   ·    |
| godot/scripts/main.gd:2214 | _build_arrival | 9bd6cb |
| godot/scripts/main.gd:2231 | _build_arrival | Accounts [M] |
| godot/scripts/main.gd:2231 | _build_arrival | Read each founder’s account of the missing |
| godot/scripts/main.gd:2232 | _build_arrival | People [P] |
| godot/scripts/main.gd:2232 | _build_arrival | See the full community |
| godot/scripts/main.gd:2233 | _build_arrival | Waiting work [K] |
| godot/scripts/main.gd:2233 | _build_arrival | Which orders are waiting, and why? |
| godot/scripts/main.gd:2293 | _show_character | This person is no longer here. |
| godot/scripts/main.gd:2312 | _show_character | CHARACTER SHEET     /      |
| godot/scripts/main.gd:2315 | _show_character | 9fd8d2 |
| godot/scripts/main.gd:2317 | _show_character | Refresh |
| godot/scripts/main.gd:2317 | _show_character | Update this snapshot without changing the page |
| godot/scripts/main.gd:2318 | _show_character | People |
| godot/scripts/main.gd:2318 | _show_character | Open the community list |
| godot/scripts/main.gd:2319 | _show_character | Close [Esc] |
| godot/scripts/main.gd:2319 | _show_character | Return to watching |
| godot/scripts/main.gd:2342 | _refresh_people | All activity |
| godot/scripts/main.gd:2342 | _refresh_people | Trades |
| godot/scripts/main.gd:2354 | _refresh_people | Trades   ·   %d–%d of %d |
| godot/scripts/main.gd:2406 | _fill_people | Sheet |
| godot/scripts/main.gd:2406 | _fill_people | Read %s’s character sheet |
| godot/scripts/main.gd:2407 | _fill_people | Inspect |
| godot/scripts/main.gd:2407 | _fill_people | Open %s's inspect panel |
| godot/scripts/main.gd:2424 | _fill_people | Following |
| godot/scripts/main.gd:2424 | _fill_people | Follow |
| godot/scripts/main.gd:2424 | _fill_people | Keep the camera on %s (dragging stops follow) |
| godot/scripts/main.gd:2439 | _fill_people | Remove %s from favourites |
| godot/scripts/main.gd:2467 | _update_hud | director: %s |
| godot/scripts/main.gd:2467 | _update_hud | on, watching %s |
| godot/scripts/main.gd:2469 | _update_hud | pop %d |
| godot/scripts/main.gd:2473 | _update_hud |   ·  [M] Accounts |
| godot/scripts/main.gd:2476 | _update_hud |  / Perception hidden in discovery view · V to show the map |
| godot/scripts/main.gd:2478 | _update_hud | all channels |
| godot/scripts/main.gd:2479 | _update_hud |  / F10  Perception   ·   F11  %s   ·   %s |
| godot/scripts/main.gd:2479 | _update_hud | select a creature to isolate |
| godot/scripts/main.gd:2479 | _update_hud | selected creature |
| godot/scripts/main.gd:2480 | _update_hud |  / Blue sight   ·   Green smell   ·   Amber sound   ·   Pink touch   ·   Mint taste   ·   Orange wildlife   ·   Violet recall   ·   White route |
| godot/scripts/main.gd:2591 | _push_feed | paused:  |
| godot/scripts/main.gd:2737 | _on_moment_link | That person is no longer here. |
| godot/scripts/main.gd:2783 | _update_inspect | [url=decision_details]Back to the short version[/url] /  |
| godot/scripts/main.gd:2793 | _update_inspect | Unpin memory |
| godot/scripts/main.gd:2793 | _update_inspect | Pin memory |
| godot/scripts/main.gd:2794 | _update_inspect | Hide moments |
| godot/scripts/main.gd:2794 | _update_inspect | Moments |
| godot/scripts/main.gd:2796 | _update_inspect | Remembered places |
| godot/scripts/main.gd:2798 | _update_inspect | Moments · through tick %d |
| godot/scripts/main.gd:2800 | _update_inspect |  / No recent personal records. /  |
| godot/scripts/main.gd:2808 | _update_inspect | [color=#8fa6c8]a people who %s[/color] /  |
| godot/scripts/main.gd:2808 | _update_inspect | ; who  |
| godot/scripts/main.gd:2817 | _update_inspect |  / surface: %s /  |
| godot/scripts/main.gd:2825 | _update_inspect | skills: %s /  |
| godot/scripts/main.gd:2826 | _update_inspect | carries [color=#e0c890]%s[/color] /  |
| godot/scripts/main.gd:2827 | _update_inspect | armed with [color=#e0b0a0]%s[/color] /  |
| godot/scripts/main.gd:2829 | _update_inspect |  / equipped / wearing: /  |
| godot/scripts/main.gd:2833 | _update_inspect | inventory: /  |
| godot/scripts/main.gd:2837 | _update_inspect | knows how: /  |
| godot/scripts/main.gd:2842 | _update_inspect | has heard: /  |
| godot/scripts/main.gd:2845 | _update_inspect | partner: %s /  |
| godot/scripts/main.gd:2846 | _update_inspect | parents: %s /  |
| godot/scripts/main.gd:2847 | _update_inspect | children: %s /  |
| godot/scripts/main.gd:2849 | _update_inspect | customs: /  |
| godot/scripts/main.gd:2852 | _update_inspect | mood: %s |
| godot/scripts/main.gd:2854 | _update_inspect | , because: %s |
| godot/scripts/main.gd:2856 | _update_inspect | feels: %s /  |
| godot/scripts/main.gd:2860 | _update_inspect | people: %s /  |
| godot/scripts/main.gd:2862 | _update_inspect | believes: /  |
| godot/scripts/main.gd:2866 | _update_inspect | before the portal, in %s: /  |
| godot/scripts/main.gd:2866 | _update_inspect | the old village |
| godot/scripts/main.gd:2870 | _update_inspect | remembers: /  |
| godot/scripts/main.gd:2875 | _update_inspect | knows %d things · latest sightings /  |
| godot/scripts/main.gd:2918 | _show_catch_up | Catch Up |
| godot/scripts/main.gd:2919 | _show_catch_up | [color=#9a9a9a]Nothing to show yet for this span.[/color] |
| godot/scripts/main.gd:2931 | _open_catch_up | While you were away  (%.1f game-hours) |
| godot/scripts/main.gd:2934 | _open_catch_up | [color=#9a9a9a]Nothing to tell.[/color] /  |
| godot/scripts/main.gd:2935 | _open_catch_up |  / [color=#9a9a9a]Esc to close[/color] |
| godot/scripts/main.gd:2973 | _refresh_letter_box | Read the dawn letter about this day |
| godot/scripts/main.gd:2985 | _open_dawn_letter | Dawn letter:  |
| godot/scripts/main.gd:2986 | _open_dawn_letter |  / [color=#9a9a9a]Esc to close[/color] |
| godot/scripts/main.gd:3024 | _show_legends | world:0 |
| godot/scripts/main.gd:3028 | _show_legends |  /  / [color=#9a9a9a]L or Esc to close   Backspace: back   the slider shows the world in any year[/color] |
| godot/scripts/main.gd:3046 | _on_legends_link | world:0 |
| godot/scripts/main.gd:3053 | _survey_legends | Hover to survey   ·   Scroll to zoom   ·   Right-drag to pan |
| godot/scripts/main.gd:3068 | _on_legends_year | This world has no map beyond the region. |
| godot/scripts/main.gd:3080 | _on_legends_year | the year before the portal |
| godot/scripts/main.gd:3080 | _on_legends_year | %d years before the portal |
| godot/scripts/main.gd:3083 | _on_legends_year | The world %s (arrival in gold, ruins dark%s) |
| godot/scripts/main.gd:3083 | _on_legends_year | , ringed: where those away are |
| godot/scripts/main.gd:3159 | _set_timelapse_recording | timelapse needs a renderer; no snapshots were started |
| godot/scripts/main.gd:3267 | _capture_timelapse | timelapse: this world went differently from the stored samples; samples from here on were removed |
| godot/scripts/main.gd:3307 | _capture_timelapse | png_sha256 |
| godot/scripts/main.gd:3340 | _capture_timelapse | timelapse snapshot failed (error %d) |
| godot/scripts/main.gd:3341 | _capture_timelapse | TIMELAPSE_FAILED tick %d error %d |
| godot/scripts/main.gd:3412 | _process | [b]The region's story has ended.[/b] /  / %s /  / The region goes on without them. [Esc] to close. |
| godot/scripts/main.gd:3453 | _check_sim_failure | [b]The simulation has stopped.[/b] /  / What happened: %s. Nothing more will happen in this region, and it cannot be saved. Press F9 to load your manual save, or quit and reopen to return to your last autosave. [Esc] to close. |
| godot/scripts/main.gd:3455 | _check_sim_failure | SIM_STOPPED %s |
| godot/scripts/main.gd:3554 | _do_load_manual | load failed:  |
| godot/scripts/main.gd:3561 | _do_load_manual | Loaded manual save. Automatic saving is unavailable. Use F5 to save manually. |
| godot/scripts/main.gd:3563 | _do_load_manual | loaded manual save |
| godot/scripts/main.gd:3616 | _unhandled_input | pause on major events:  |
| godot/scripts/main.gd:3619 | _unhandled_input | announce:  |
| godot/scripts/main.gd:3630 | _unhandled_input | relationship lines:  |
| godot/scripts/main.gd:3667 | _unhandled_input | world:0 |
| godot/scripts/main.gd:3668 | _unhandled_input | world:0 |
| godot/scripts/main.gd:3678 | _unhandled_input | view: %s |
| godot/scripts/main.gd:3678 | _unhandled_input | what the community has seen |
| godot/scripts/main.gd:3703 | _unhandled_input | bookmark %d set |
| godot/scripts/main.gd:3798 | _write_automation_json | AUTOMATION_JSON_FAILED %s |
| godot/scripts/main.gd:3857 | _do_shot | SHOT_FAILED %s (error %d) |
| godot/scripts/main.gd:3934 | _add_release_check | Check for updates |
| godot/scripts/main.gd:3934 | _add_release_check | Check the configured release feed without downloading or installing anything |
| godot/scripts/main.gd:3938 | _add_release_check | Checks do not pause the region or install updates. |
| godot/scripts/main.gd:3952 | _start_release_check | The check could not start. |
| godot/scripts/main.gd:3958 | _start_release_check | Checking the release feed… |
| godot/scripts/main.gd:3972 | _poll_release_check | Ostrog %s is available. Save and exit before installing an update. |
| godot/scripts/main.gd:3975 | _poll_release_check | Ostrog %s is available. See Settings. |
| godot/scripts/main.gd:3977 | _poll_release_check | This release is up to date. |
| godot/scripts/main.gd:3979 | _poll_release_check | Update checks are deferred in the launcher settings. |
| godot/scripts/main.gd:3981 | _poll_release_check | The release feed could not be verified. |
| godot/scripts/main.gd:3983 | _poll_release_check | The release feed is unavailable. Try again later. |
| godot/scripts/main.gd:3997 | _build_settings | Settings |
| godot/scripts/main.gd:3998 | _build_settings | Close [Esc] |
| godot/scripts/main.gd:3998 | _build_settings | Close settings [O or Esc] |
| godot/scripts/main.gd:4002 | _build_settings | Master volume |
| godot/scripts/main.gd:4003 | _build_settings | Ambient volume |
| godot/scripts/main.gd:4004 | _build_settings | Effects volume |
| godot/scripts/main.gd:4005 | _build_settings | Music volume |
| godot/scripts/main.gd:4006 | _build_settings | Autosave |
| godot/scripts/main.gd:4007 | _build_settings | Feed rate:  |
| godot/scripts/main.gd:4007 | _build_settings | Cycle feed rate: calm (notable only), normal, or full [G] |
| godot/scripts/main.gd:4011 | _build_settings | Name tags:  |
| godot/scripts/main.gd:4011 | _build_settings | Cycle the names over people: off, favourites and the followed person, or everyone when zoomed in |
| godot/scripts/main.gd:4019 | _build_settings | Mood cues |
| godot/scripts/main.gd:4020 | _build_settings | Underfoot marks brighten from miserable to cheerful. A pulsing mark means near breaking. |
| godot/scripts/main.gd:4029 | _build_settings | Camera director |
| godot/scripts/main.gd:4034 | _build_settings | Perception lines (F10)    Cycle channels (F11) |
| godot/scripts/main.gd:4038 | _build_settings | Debug decision log (writes every decision to a file) |
| godot/scripts/main.gd:4042 | _build_settings | Decision log:  |
| godot/scripts/main.gd:4044 | _build_settings | Saves:  |
| godot/scripts/main.gd:4048 | _build_settings | Your files and data |
| godot/scripts/main.gd:4048 | _build_settings | Every file Ostrog keeps on this computer, its size, and whether it is ever sent |
| godot/scripts/main.gd:4097 | _inspection_heading | [b]%s[/b]  %s, %d years / %s /  |
| godot/scripts/main.gd:4100 | _inspection_heading | Sleeping place ·  |
| godot/scripts/main.gd:4107 | _report_automatic_load | Recovered %s at %s because the primary save could not be read. |
| godot/scripts/history_panel.gd:6 |  | Nothing notable is recorded for this year. |
| godot/scripts/history_panel.gd:7 |  | Nothing notable is recorded in this group for this year. |
| godot/scripts/history_panel.gd:8 |  | All |
| godot/scripts/history_panel.gd:8 |  | Lives |
| godot/scripts/history_panel.gd:8 |  | Troubles |
| godot/scripts/history_panel.gd:8 |  | Customs |
| godot/scripts/history_panel.gd:9 |  | Building |
| godot/scripts/history_panel.gd:9 |  | World |
| godot/scripts/history_panel.gd:57 | text | [b]History[/b] /  /  |
| godot/scripts/history_panel.gd:59 | text | [color=#9a9a9a]Select a year to open or close its record[/color] /  |
| godot/scripts/history_panel.gd:67 | text |  / [b]The record[/b] /  |
| godot/scripts/history_panel.gd:71 | text |  / [b]Why they do what they do[/b] /  |
| godot/scripts/history_panel.gd:75 | text |  / [b]The region before the portal[/b] /  |
| godot/scripts/history_panel.gd:79 | text |  / [b]The wider world[/b]  [color=#9a9a9a][L] Legends has every year[/color] /  |
| godot/scripts/history_panel.gd:84 | text |  / [color=#9a9a9a]H or Esc to close   [V] toggles the view to what the community has seen[/color] |
| godot/scripts/history_panel.gd:95 | _year_text |     [color=#9a9a9a]Show[/color]  %s /  |
| godot/scripts/history_panel.gd:96 | _year_text | [url=year:%d]close year[/url] |
| godot/scripts/history_panel.gd:105 | _year_text |     [color=#9a9a9a]%s record, oldest first: page %d of %d (%d %s)[/color] /  |
| godot/scripts/history_panel.gd:108 | _year_text | [url=year:%d:%d]< earlier[/url] |
| godot/scripts/history_panel.gd:110 | _year_text | [url=year:%d:%d]later >[/url] |
| godot/scripts/setup.gd:17 |  | Arrival region |
| godot/scripts/setup.gd:17 |  | Peoples |
| godot/scripts/setup.gd:17 |  | Travellers |
| godot/scripts/setup.gd:17 |  | Beliefs |
| godot/scripts/setup.gd:17 |  | Review |
| godot/scripts/setup.gd:102 | _ready | Button |
| godot/scripts/setup.gd:103 | _ready | Button |
| godot/scripts/setup.gd:116 | _ready | Button |
| godot/scripts/setup.gd:118 | _ready | ddbf80 |
| godot/scripts/setup.gd:141 | _ready | f6e3bd |
| godot/scripts/setup.gd:145 | _ready | a5c8ca |
| godot/scripts/setup.gd:172 | _ready | Back |
| godot/scripts/setup.gd:187 | _ready | Review current choices |
| godot/scripts/setup.gd:188 | _ready | Skip the remaining steps. You can still change anything before the crossing. |
| godot/scripts/setup.gd:196 | _primary | efd099 |
| godot/scripts/setup.gd:196 | _primary | ffe4ac |
| godot/scripts/setup.gd:255 | goto | WORLD SETUP     /     %d OF %d |
| godot/scripts/setup.gd:259 | goto | ffdda2 |
| godot/scripts/setup.gd:262 | goto | Begin the crossing |
| godot/scripts/setup.gd:262 | goto | Next    ·     |
| godot/scripts/setup.gd:285 | _validate | %d of 3 selected   ·   Choose a traveller to replace one of the three. |
| godot/scripts/setup.gd:285 | _validate | %d of 3 selected   ·   Choose %d more. |
| godot/scripts/setup.gd:288 | _validate | Choose a highlighted traveller to replace, or cancel the swap. |
| godot/scripts/setup.gd:291 | _validate | Keep the defaults and review, or choose where the three arrive. |
| godot/scripts/setup.gd:294 | _validate | Select three people on the Travellers page before beginning. |
| godot/scripts/setup.gd:297 | _validate | Open Peoples and include at least one kind that lives above ground. |
| godot/scripts/setup.gd:327 | _deity_page | The Missing Seven |
| godot/scripts/setup.gd:328 | _deity_page | Classic arrival |
| godot/scripts/setup.gd:330 | _deity_page | Opening scenario |
| godot/scripts/setup.gd:332 | _deity_page | Change opening scenario |
| godot/scripts/setup.gd:343 | _deity_page | OPENING SCENARIO       /       CHANGE  ▾ |
| godot/scripts/setup.gd:343 | _deity_page | a7dedd |
| godot/scripts/setup.gd:344 | _deity_page | ffe7b6 |
| godot/scripts/setup.gd:345 | _deity_page | ebf1ee |
| godot/scripts/setup.gd:346 | _deity_page | Follow their choices, hear their stories and see what they build. |
| godot/scripts/setup.gd:346 | _deity_page | acd3d2 |
| godot/scripts/setup.gd:354 | _deity_page | Ten stepped through the portal. Three reached the stone together. What happened to the other seven? Each survivor decides when to search and whom to believe. |
| godot/scripts/setup.gd:354 | _deity_page | Three travellers reach the stone together. The others are scattered across the region. A chance meeting or a rumour may bring them back together. |
| godot/scripts/setup.gd:357 | _deity_page | ffdc94 |
| godot/scripts/setup.gd:358 | _deity_page | a7dedd |
| godot/scripts/setup.gd:359 | _deity_page | Who watches this world? |
| godot/scripts/setup.gd:359 | _deity_page | ffe3ad |
| godot/scripts/setup.gd:360 | _deity_page | The watcher shapes the region's history and weather. The people make their own decisions. |
| godot/scripts/setup.gd:360 | _deity_page | b6cfd1 |
| godot/scripts/setup.gd:375 | _deity_page | Valleys under |
| godot/scripts/setup.gd:375 | _deity_page | Regions under |
| godot/scripts/setup.gd:375 | _deity_page | c2d4da |
| godot/scripts/setup.gd:380 | _deity_page | ✓  Selected |
| godot/scripts/setup.gd:380 | _deity_page | Choose  |
| godot/scripts/setup.gd:400 | _valley_page | World seed |
| godot/scripts/setup.gd:409 | _valley_page | Another world |
| godot/scripts/setup.gd:414 | _valley_page | Shape the region myself |
| godot/scripts/setup.gd:418 | _valley_page | Wet |
| godot/scripts/setup.gd:418 | _valley_page | Mild |
| godot/scripts/setup.gd:418 | _valley_page | Stony |
| godot/scripts/setup.gd:448 | _valley_page | How deep the region's past runs |
| godot/scripts/setup.gd:454 | _valley_page | %d years |
| godot/scripts/setup.gd:461 | _valley_page | No recent hamlets or graves. Earlier works may still survive. |
| godot/scripts/setup.gd:462 | _valley_page | A generation or two of hamlets; their ruins are still standing. |
| godot/scripts/setup.gd:463 | _valley_page | Several lifetimes: hamlets founded, burned, emptied and settled again. |
| godot/scripts/setup.gd:464 | _valley_page | Centuries: old foundations under newer ones, stone ruins, long-dead names. |
| godot/scripts/setup.gd:468 | _valley_page | Annual world chronicles |
| godot/scripts/setup.gd:474 | _valley_page | %d years |
| godot/scripts/setup.gd:480 | _valley_page | Earlier ages before the annual chronicles |
| godot/scripts/setup.gd:480 | _valley_page | efce8a |
| godot/scripts/setup.gd:484 | _valley_page | None |
| godot/scripts/setup.gd:484 | _valley_page | %d years |
| godot/scripts/setup.gd:496 | _valley_page | TERRAIN |
| godot/scripts/setup.gd:496 | _valley_page | efce8a |
| godot/scripts/setup.gd:506 | _valley_page | cedeD9 |
| godot/scripts/setup.gd:516 | _valley_page | f3ce8b |
| godot/scripts/setup.gd:517 | _valley_page | WORLD ATLAS |
| godot/scripts/setup.gd:521 | _valley_page | Show habitable land |
| godot/scripts/setup.gd:525 | _valley_page | Fit world |
| godot/scripts/setup.gd:532 | _valley_page | Click to settle     ·     Scroll to zoom     ·     Right-drag to pan |
| godot/scripts/setup.gd:532 | _valley_page | acc7c6 |
| godot/scripts/setup.gd:533 | _valley_page | efdab7 |
| godot/scripts/setup.gd:540 | _valley_page | ARRIVAL REGION |
| godot/scripts/setup.gd:541 | _valley_page | c5dcda |
| godot/scripts/setup.gd:614 | choose_region | People cannot settle here. The gold pin still marks your region. |
| godot/scripts/setup.gd:669 | _refresh_preview | Drawing the region... |
| godot/scripts/setup.gd:689 | _collect_preview |  / The red mark is where the portal opens. |
| godot/scripts/setup.gd:707 | _party_page | Select a name to compare the ten. Three will reach the stone together. |
| godot/scripts/setup.gd:707 | _party_page | b7cfd4 |
| godot/scripts/setup.gd:711 | _party_page | Reroll all ten |
| godot/scripts/setup.gd:748 | _party_page | ffda94 |
| godot/scripts/setup.gd:754 | _party_page | Remove |
| godot/scripts/setup.gd:754 | _party_page | Swap in |
| godot/scripts/setup.gd:754 | _party_page | Choose |
| godot/scripts/setup.gd:756 | _party_page | Replace |
| godot/scripts/setup.gd:756 | _party_page | Cancel |
| godot/scripts/setup.gd:756 | _party_page | Swap in |
| godot/scripts/setup.gd:774 | _party_page | One of the three arrivals |
| godot/scripts/setup.gd:774 | _party_page | Travelling separately |
| godot/scripts/setup.gd:774 | _party_page | a4d4cc |
| godot/scripts/setup.gd:778 | _party_page | Reroll  |
| godot/scripts/setup.gd:802 | _held_page | Each of them arrives with beliefs their own life taught them. If the  |
| godot/scripts/setup.gd:803 | _held_page | three hold something in common, it joins what each one already believes; it does not  |
| godot/scripts/setup.gd:804 | _held_page | replace it, and hard experience can still turn them. Leave a row at "each their own"  |
| godot/scripts/setup.gd:805 | _held_page | to let their lives decide. |
| godot/scripts/setup.gd:818 | _held_page | each their own |
| godot/scripts/setup.gd:831 | _peoples_page | The world beyond the region is lived in by peoples of several kinds.  |
| godot/scripts/setup.gd:832 | _peoples_page | Choose which kinds there can be and how rare each is. Rarity sets how a kind starts, not  |
| godot/scripts/setup.gd:833 | _peoples_page | how it ends: a rare people has no land of its own and lives as households among others;  |
| godot/scripts/setup.gd:834 | _peoples_page | a legendary one's land fails it over the centuries. The world's history decides the rest. |
| godot/scripts/setup.gd:836 | _peoples_page | Peoples in the world: |
| godot/scripts/setup.gd:850 | _peoples_page | kinds of its own: %s |
| godot/scripts/setup.gd:857 | _peoples_page | What this seed would draw: |
| godot/scripts/setup.gd:860 | _peoples_page | The kinds there can be: |
| godot/scripts/setup.gd:906 | _peoples_changed | Nobody could live in that world: leave in at least one kind that lives above ground. |
| godot/scripts/setup.gd:909 | _peoples_changed |  (no land of its own) |
| godot/scripts/setup.gd:909 | _peoples_changed |  (its land failing) |
| godot/scripts/setup.gd:910 | _peoples_changed | The %s, %s %s%s |
| godot/scripts/setup.gd:926 | _summary_page | The Missing Seven |
| godot/scripts/setup.gd:926 | _summary_page | Classic arrival |
| godot/scripts/setup.gd:926 | _summary_page | ffe4b0 |
| godot/scripts/setup.gd:928 | _summary_page | World seed %d    /    Region %d    /    %s    /    Watched by %s |
| godot/scripts/setup.gd:928 | _summary_page | c2d8dd |
| godot/scripts/setup.gd:929 | _summary_page | ARRIVING TOGETHER |
| godot/scripts/setup.gd:929 | _summary_page | a5dad4 |
| godot/scripts/setup.gd:951 | _summary_page | %s   ·   %d years |
| godot/scripts/setup.gd:951 | _summary_page | ffe3ad |
| godot/scripts/setup.gd:952 | _summary_page | bacdd4 |
| godot/scripts/setup.gd:953 | _summary_page | abdbd5 |
| godot/scripts/setup.gd:957 | _summary_page | Shared beliefs    /     |
| godot/scripts/setup.gd:957 | _summary_page | Each brings their own |
| godot/scripts/setup.gd:957 | _summary_page | c2d8dd |
| godot/scripts/setup.gd:958 | _summary_page | LIFE IN THE REGION |
| godot/scripts/setup.gd:958 | _summary_page | a5dad4 |
| godot/scripts/setup.gd:960 | _summary_page | Enhanced decisions (experimental) |
| godot/scripts/setup.gd:964 | _summary_page | People can initiate projects, weigh personal and shared needs, and ask each other for help. Open Why? to see what shaped a choice. |
| godot/scripts/setup.gd:964 | _summary_page | b7cbd1 |
| godot/scripts/setup.gd:966 | _summary_page | Life paths |
| godot/scripts/setup.gd:969 | _summary_page | b7cbd1 |
| godot/scripts/setup.gd:973 | _summary_page | Track careers, rare classes, pregnancy and childhood. |
| godot/scripts/setup.gd:973 | _summary_page | Life paths and earlier ages are off. Local history and annual chronicles still run. |
| godot/scripts/setup.gd:975 | _summary_page |  Earlier ages cover %d years. People may find and study surviving records. |
| godot/scripts/setup.gd:978 | _summary_page | The world will recount %d years of annual chronicles and %d years of local history before the crossing. |
| godot/scripts/setup.gd:978 | _summary_page | a5dad4 |
| godot/scripts/setup.gd:979 | _summary_page | Use the tabs to edit any choice before you begin. |
| godot/scripts/setup.gd:1016 | refused | Could not begin: %s. |
| godot/scripts/world_view.gd:197 | setup | ostrog/render/world_renderer |
| godot/scripts/persist.gd:7 |  | auto-region- |
| godot/scripts/persist.gd:78 | start_separate_ring | .reserved |
| godot/scripts/persist.gd:83 | start_separate_ring | .reserved |
| godot/scripts/audio/sound.gd:101 | _buses | Master |
| godot/scripts/audio/sound.gd:178 | ui | %.2f %s ui ui |
| godot/scripts/render/entity_layer.gd:102 | _person_offset | 65c9cc |
| godot/scripts/render/entity_layer.gd:102 | _person_offset | fff28a |
| godot/scripts/render/entity_layer.gd:516 | _cold_hearth | a8acb7 |
| godot/scripts/render/entity_layer.gd:630 | _figure | dac7bb |
| godot/scripts/render/overlay_layer.gd:82 | _mark | 74d7ff |
| godot/scripts/render/overlay_layer.gd:82 | _mark | 8df39a |
| godot/scripts/render/overlay_layer.gd:82 | _mark | ffcf63 |
| godot/scripts/render/overlay_layer.gd:82 | _mark | ff8ab7 |
| godot/scripts/render/overlay_layer.gd:82 | _mark | ff985f |
| godot/scripts/render/overlay_layer.gd:82 | _mark | cc9aff |
| godot/scripts/render/overlay_layer.gd:82 | _mark | 6ff4d7 |
| godot/scripts/render/overlay_layer.gd:121 | _draw_contacts |   %dm ago |

</details>

#### Console (stdout)

What the client prints; scripts and testers grep for these (SHOT_SAVED, SHOT_FAILED, UNKNOWN_FLAG, SAVE, LOAD, IGNITE, FOOTAGE_FRAME, FOOTAGE_DONE, WIZARD_SHOT).

| file:line | function | string |
|---|---|---|
| godot/scripts/main.gd:364 | _parse_args | UNKNOWN_FLAG %s (ignored) |
| godot/scripts/main.gd:391 | _debug_log_on | DEBUG_LOG on: %s |
| godot/scripts/main.gd:442 | _ready | opening %s -> %s |
| godot/scripts/main.gd:446 | _ready | LOAD %s -> %s |
| godot/scripts/main.gd:469 | _ready | AUTOSAVE_RECOVERY unresolved; original rings untouched |
| godot/scripts/main.gd:475 | _ready | HUNGRY %s |
| godot/scripts/main.gd:489 | _fresh_world | opening failed (%s), falling back to a generated world |
| godot/scripts/main.gd:501 | _show_setup | AUTOSAVE_RECOVERY unresolved; original rings untouched |
| godot/scripts/main.gd:545 | _save_viewport | WIZARD_SHOT %s FAILED (no viewport image) |
| godot/scripts/main.gd:548 | _save_viewport | WIZARD_SHOT %s err %d size %s |
| godot/scripts/main.gd:558 | _on_setup_chosen | BEGIN REFUSED (%s) |
| godot/scripts/main.gd:578 | _prepare_new_autosaves | AUTOSAVE_RECOVERY using separate ring %s |
| godot/scripts/main.gd:598 | _after_begin | HUNGRY %s |
| godot/scripts/main.gd:611 | _world_ready | IGNITE %s -> %s |
| godot/scripts/main.gd:627 | _world_ready | BANDS %s |
| godot/scripts/main.gd:667 | _world_ready | world %s view_z %d centre %s founding %s missing_assets %s |
| godot/scripts/main.gd:867 | _exit_without_saving | EXIT WITHOUT SAVING AFTER FAILED CLOSE |
| godot/scripts/main.gd:2963 | _observe_dawn_letters | DAWN_LETTER not rendered for %d dawn(s) at tick %d |
| godot/scripts/main.gd:3320 | _capture_timelapse | TIMELAPSE_FRAME tick %d seed %d bytes %d retained %d replay %s |
| godot/scripts/main.gd:3802 | _write_automation_json | AUTOMATION_JSON %s |
| godot/scripts/main.gd:3829 | _save_at_end | SAVE %s -> %s (%s, capture %.1f ms) |
| godot/scripts/main.gd:3848 | _do_shot | SHOT_FAILED %s: --headless draws nothing, so there is no picture to save. Run without --headless (on Linux, under Xvfb as tools/shots/shot.sh does). |
| godot/scripts/main.gd:3860 | _do_shot | SHOT_SAVED %s |
| godot/scripts/main.gd:3888 | _do_footage | FOOTAGE_FRAME %d %s |
| godot/scripts/main.gd:3890 | _do_footage | FOOTAGE_DONE |
| godot/scripts/main.gd:4104 | _report_automatic_load | loaded %s |
| godot/scripts/world_view.gd:198 | setup | Using layered world art; experimental batches are available in the frame-prep benchmark. |

<!-- END GENERATED: strings-client -->

### Regenerating the tables

    python3 tools/docs/readme_tables.py           # rewrite every generated block in this README
    python3 tools/docs/readme_tables.py --check   # exit 1 if a block is out of date
    python3 tools/docs/readme_images.py           # the thumbnail and contact sheets in docs/readme/

`readme_tables.py` is stdlib only and rewrites only the text between each pair of
BEGIN GENERATED and END GENERATED comment markers; everything else is hand-written. It also warns (and `--check` fails) when a
client name array is out of order with its Rust enum, when `agents()` gains a field nobody
documented, or when an asset has no provenance row. The HUD image `docs/readme/hud_seed1.png`
is a shot: `tools/shots/shot.sh OUT.png --opening=steady --ticks=2400 --inspect=1`, resized
to 1200x675.

## 4. Asset definitions

### Rules every sheet follows

From docs/ART_BIBLE.md and docs/ART_SPEC.md:

- 32 px tiles. People in 48x48 cells (style bible v2: adults about 40 px tall), body plans
  other than the biped in their own cells (`swaps.json` `plan_cells`). Animals in cells of
  their own size (the sheet's width over 9 frames, height over 4 rows: the wolf 32x32, the
  deer 32x48, the bear 48x48). Item icons are 32 px (`items32/`), drawn at half size when
  carried; the 16 px `items/` set is the fallback for a kind with no 32 px icon.
- One palette: `godot/assets/palette/ostrog.json`, 92 colours (11 ramps of 8 steps: earth,
  stone, foliage, water, warm, cool, skin, gold, copper, olive, gem; 4 neutrals). `palette_check.py` fails on any opaque
  pixel off it. Exempt: `light/soft.png`, `overlays/edge_blend.png`,
  `overlays/cliff_shadow.png`, `palette/ostrog.png`.
- Light from the upper left; 1 px darkest-neutral outline on figures, furniture and trees.
- Facing rows are always S, W, E, N (the `facing` field 0..3). W is drawn as the mirror of E.
- Every file has a provenance row; all are generated in this repository (`project-original`),
  none sourced, none hand-pixelled.
- Light and colour grading are a full-screen shader (`godot/shaders/grade.gdshader`); the
  grade may leave the palette, sprite sheets may not.

### Terrain

[Optional image omitted from this source snapshot.]

`godot/assets/terrain/<family>.png`, written by `tools/art/terrain.py`. Each is 8 variants of
32x32 in a row (256x32); the client picks a variant per tile from its position. `water.png`
and `deep_water.png` are 4 animation frames by 2 variant rows (128x64).

The family drawn for a tile comes from its material (`FAMILY` in world_view.gd, from the
material table in section 3), then client-side variety that the simulation does not store:

| Shown as | When |
|---|---|
| wildflower | grass in spring or summer, in noise patches |
| frozen_soil | soil or clay below -1 C |
| wet_soil | soil or clay while it rains |
| mossy | soil or clay within 2 tiles of water, in patches |
| scree | gravel, soil or grass at the foot of a rise |
| ash | living ground that burned in the last ten days |
| cave_floor | soil, grass or clay under the ground surface |
| snow overlay | living ground while it snows in winter (drawn over the family at 82%) |

Living ground (grass, peat, soil, mud, clay, wildflower, mossy, wet soil) is tinted by season.
`deep_water.png` and `packed_earth.png` exist but no client code draws them yet.

### Overlays

`godot/assets/overlays/`, `tools/art/overlays.py`: `cliff_face.png` (3 variants of 32x16:
earth, stone, gravel/ore, drawn under a raised mass), `wall_face_{wood,stone_block,thatch}.png`
(32x8 south faces under built walls), `cliff_shadow.png` and `edge_blend.png` (8 alpha masks
each: N, E, S, W edges then NW, NE, SE, SW corners). The two masks are not drawn by master's
client yet; ground edge blending is in progress on a branch (section 6).

### Structures

[Optional image omitted from this source snapshot.]

`godot/assets/structures/`, `tools/art/structures.py`. File names are `STRUCT_NAME` in
world_view.gd (the `StructureKind` order). Frames run left to right in 32 px columns:

| File | Frames | Notes |
|---|---|---|
| `wall_{wood,stone_block,thatch}.png` | 16 pieces (512x32) | index is the 4-bit neighbour mask N=1 E=2 S=4 W=8; material 14 wood, 15 stone block, 16 thatch |
| `hearth.png` | 3 | cycled at 6 per second while lit |
| `cooking_pot.png` | 2 | cycled while active |
| `furnace.png`, `kiln.png`, `smelter.png` | 2 | states, not animation: frame 0 cold, frame 1 lit, shown while active (only the smelter is ever active today) |
| `lamp.png` | 2 | states, not animation: frame 0 unlit, frame 1 lit, shown while active (a built lamp is always active) |
| `fire.png` | 4 | drawn on every burning tile (tile flag 64), 8 frames per second |
| `door_closed.png`, `door_open.png` | 1 each | open while someone stands in the doorway |
| `stairs_{up,down,both}.png` | 1 each | shapes 5, 6 and 7 (ladders, shape 8, use stairs_both) |
| everything else | 1 | bed, table, chair, stool, chest, shelf, workbench, loom, anvil, barrel, crate, well, fence_post, stockpile, carpenter_bench; `ladder.png` and `window.png` are not drawn yet |

Designation ghosts reuse these sheets at low alpha with a progress bar.

### Plants, with season variants

[Optional image omitted from this source snapshot.]

`godot/assets/plants/`, `tools/art/plants.py`. `PLANT_KIND` in world_view.gd maps
`PlantKind` to a file stem: tree, shrub, berry_bush, reeds, grain, root, mushrooms, herbs, fern,
vine, root_crops, flowering_plant, wildflowers, stump, fallen_log.

| Kind | Files | How the client picks |
|---|---|---|
| Tree | `{oak,birch,pine}_{0,1,2}.png`, plus `_autumn` and `_winter` | species = variant % 3 (oak, birch, pine); stage 0 sapling 32x32 below growth 0.35, 1 young 32x48 below 0.8, 2 mature 64x64. Oak and birch use `_autumn` in autumn and `_winter` (bare, snowy crowns) in winter; pine uses `_winter` (snow-laden) only while it is snowing. Falls back to the plain sheet if a season file is missing. |
| BerryBush | `berry_bush_bare.png`, `berry_bush_fruit.png`, plus `_autumn` and `_winter` | fruit above growth 0.6 |
| Grain, Root | `grain_{0..3}.png`, `root_{0..3}.png` | stage = growth x 4 |
| Shrub | `shrub.png`, plus `_autumn` and `_winter` | 3 variants in a row |
| Reed | `reed_{0,1,2}.png`, `reeds.png`, plus `_winter` | young stands by stage; a grown stand is `reed_2` or one of the three `reeds.png` clumps by variant |
| Fern | `fern_{0,1,2}.png`, plus `_autumn` and `_winter` | stage by growth (below 0.35, below 0.8, grown) |
| Herbs, Vine, RootCrops, FloweringPlant | `{herbs,vine,root_crops,flowering_plant}_{0,1,2}.png`, plus `_winter` (all four) and `_autumn` (not herbs) | stage by growth; winter sheets are the dormant plant (dry stems, seed heads, leaf stubs, snow on top) |
| Wildflowers | `wildflowers.png` | 3 variants; not drawn in winter |
| Stump, FallenLog | `stump.png`, `log.png` | single image |
| Mushroom | `mushrooms.png` | cave floors only |

Season sheets are optional: the client falls back to the plain sheet when one is missing.

### Items

[Optional image omitted from this source snapshot.]

`godot/assets/items32/<name>.png` (about 32x32, with material variants such as `log_birch`,
`block_marble`), derived from the reference sheets; `godot/assets/items/<name>.png`, 16x16,
`tools/art/items.py`, the older set and the fallback. Names are `ITEM_NAME` in world_view.gd,
in `ItemKind` order. Drawn on the ground with a soft shadow, and in a person's arms at half size
when carried.

### People

[Optional image omitted from this source snapshot.]

`godot/assets/people/`, `tools/art/people.py`. Each standard sheet is 48 columns by 4 rows of
48x48 (2304x192; larger plans use their documented cell). Rows are facing S, W, E, N. Columns
(`swaps.json` `layout`), as `entity_layer.gd` plays them for the bridge's poses:

| Columns | Pose | Played |
|---|---|---|
| 0, 1, 2 | idle, breathing | pose 0, cycled slowly |
| 3 | glance | now and then while idle |
| 4 to 9 | walk | pose 1, 10 frames per second |
| 10 to 12 | swing (chop, mine) | pose 2 |
| 13 to 15 | stoop (field, forage, beat out, douse) | pose 2 |
| 16 to 18 | tap (build, craft, cook) | pose 2 |
| 19 | hold | pose 3 standing |
| 20 to 25 | carry | pose 3 walking |
| 26 | sleep (at rest) | pose 4, with 40 and 41 |
| 27 | sit | pose 5 |
| 28 to 30 | strike | pose 6 (fighting) |
| 31 | hit | pose 7 (struck) |
| 32 | fall | pose 8 (just died) |
| 33 | lying | pose 9 (dead) |
| 34 to 36 | talk | pose 10 (a person talking) |
| 37 to 39 | eat | pose 11 (a person eating) |
| 40, 41 | sleep: breathing in, stirring | pose 4, a breath every 3.2 s, a stir now and then, staggered per sleeper |
| 42 to 44 | tend (kneel, dress, check) | pose 2 with work code 8 (a Tend order) |
| 45 to 47 | drink (scoop, lift, drink) | pose 12 (a person drinking) |

Layers, drawn bottom to top: `body_{slim,average,broad}_{adult,child}.png` (skin colours),
`clothing_{tunic,dress,apron,cloak,coat,workshirt,robe,vest}.png` (cloth colours),
`hair_{01..10}.png` (styles crop, bowl, long, ponytail, bun, balding, braids, crest, curly,
fringe), `overlay_bandage_{build}_{age}.png` when injured, `equipment_{pickaxe,axe,basket,hoe,bundle,bucket,sack}.png`
for the work in hand (hidden while carrying an item, which is drawn instead).

Palette swaps (`people/swaps.json`): each layer is painted in source colours and the client
replaces source[i] with target[i] of the chosen set.

| Group | Source steps | Targets |
|---|---|---|
| skin | 4 (shadow, mid, light, highlight) | 6: deep, dark, tan, olive, fair, pale |
| hair | 4 | 8: black, brown, chestnut, red, blonde, grey, white, auburn (elders get grey, over 60 white) |
| cloth | 8 (primary and trim) | 12: undyed, brown, rust, madder, ochre, moss, leaf, teal, sky, indigo, violet, slate |

What a person wears (`view/look.rs`): a coat in winter or below 2 C; a cloak on a journey;
otherwise by role (cook and healer apron, builder and miner workshirt, farmer index 6,
forager and hauler tunic or a cloak in autumn); children wear a tunic or dress.

### Animals

[Optional image omitted from this source snapshot.]

`godot/assets/animals/`, `tools/art/animals.py`. 9 columns by 4 rows (S, W, E, N): columns 0
and 1 idle, 2 to 7 walk, 8 asleep. The cell is the sheet's width over 9 and height over 4 (the
wolf 32x32, the deer 32x48, the bear 48x48). `ANIMAL_NAME` maps `Species` in order: person (not
an animal sheet), deer, boar, wolf, hare, fox, crow, bear, duck, goat, hart, bat, crawler,
burrower. `chicken.png` exists with no `Species`. There are no fighting, eating or struck
frames: a fight lunges on the walk cycle and a blow shows the second idle frame (#187); frames
of their own are wanted (#195).

### Light

`godot/assets/light/soft.png`, 128x128 white with a smooth radial alpha falloff
(`tools/art/light.py`). See the [client map](../godot/README.md) for the current rendering path.

### Audio

All sound is synthesised by `tools/audio/sfx.py` (with `tools/audio/synth.py`), seeded by
each sound's name, and written as OGG Vorbis with a manifest, `sounds.json`, that lists each
sound's variants, bus and whether it loops. The client builds the buses at start: Master,
Music, Ambience (low-pass when the view is underground), SFX (cave reverb underground), UI. The
generated table below lists every sound.

Sound effects (`godot/scripts/audio/sound.gd`): day and night ambience by hour,
wind, three rain levels, cave ambience below ground, gusts and distant thunder in rain, a fire
loop near burning tiles and lit hearths, water near lakes, work sounds positioned where someone
is working (chop, mine, hammer, hoe, saw, cook, and douse for carrying water to a fire, from the
`sound` field of `agents()`), `flare` where a fire starts and `douse` where one is put out (from
`drain_sounds()`), `door` when someone steps into a doorway in view, animal calls for animals in
view, `ui_chime` on manual save and load, `ui_click` when a panel, the director or the view
toggles or a person is picked, and `ui_page` when the History or away summary opens. The [music director](../godot/scripts/audio/music_director.gd) blends seasonal layers.
The Music slider controls the music bus.

### Generators and provenance

| Family | Generator | Provenance table |
|---|---|---|
| palette | tools/art/palette.py | tools/art/provenance.toml |
| terrain | tools/art/terrain.py | tools/art/provenance.toml |
| overlays | tools/art/overlays.py | tools/art/provenance.toml |
| structures | tools/art/structures.py | tools/art/provenance.toml |
| plants | tools/art/plants.py | tools/art/provenance.toml |
| items | tools/art/items.py | tools/art/provenance.toml |
| light | tools/art/light.py | tools/art/provenance.toml |
| people | tools/art/people.py | tools/art/provenance.toml and tools/art/provenance_people.toml |
| animals | tools/art/animals.py | tools/art/provenance.toml and tools/art/provenance_people.toml |
| audio | tools/audio/sfx.py | tools/audio/provenance_audio.toml |

Rows have `path`, `kind` or `command`, `source` (generated or procedural), `generator` and
`licence`. `provenance_check.py` (run by CI) fails on any file under `godot/assets` without a
row. Policy and counts: ASSETS.md.

### Every asset file, the sound manifest and the name arrays

<!-- BEGIN GENERATED: assets -->
<!-- Written by tools/docs/readme_tables.py; edit the code, then rerun it. -->

#### godot/assets/terrain/

<details><summary>38 files (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| ash.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| black_stone.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| bone_moss.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| cave_floor.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| clay.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| dark_stone.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| deep_water.png | 128x64 | 4 frames x 2 rows (animated; frame = time, row = variant) | tools/art/terrain.py |
| edges | 24 files | folder | (no provenance row) |
| frozen_soil.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| grass.png | 768x32 | 24 variants in a row (picked per tile by position) | tools/art/terrain.py |
| grass_autumn.png | 768x32 | 24 variants in a row (picked per tile by position) | tools/art/terrain.py |
| gravel.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| grey_stone.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| marble.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| milkstone.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| mossy.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| mud.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| ore_coal.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| ore_copper.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| ore_gem.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| ore_gold.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| ore_iron.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| ore_silver.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| ore_tin.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| packed_earth.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| pale_stone.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| peat.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| sand.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| scree.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| snow.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| soil.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| stone_floor.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| thatch.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| warm_stone.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| water.png | 128x64 | 4 frames x 2 rows (animated; frame = time, row = variant) | tools/art/terrain.py |
| wet_soil.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| wildflower.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |
| wood_floor.png | 256x32 | 8 variants in a row (picked per tile by position) | tools/art/terrain.py |

</details>

#### godot/assets/overlays/

<details><summary>29 files (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| cave_seepage.png | 256x32 | 8 pieces of 32x32 | tools/art/underground.py |
| cliff_face.png | 96x16 | 3 pieces of 32x16 | tools/art/overlays.py |
| cliff_shadow.png | 256x32 | 8 pieces of 32x32 | tools/art/overlays.py |
| edge_blend.png | 256x32 | 8 pieces of 32x32 | tools/art/overlays.py |
| rubble.png | 128x32 | 4 pieces of 32x32 | tools/art/overlays.py |
| ruin.png | 128x32 | 4 pieces of 32x32 | tools/art/overlays.py |
| strata_face.png | 256x16 | 8 pieces of 32x16 | tools/art/underground.py |
| wall_face_alder.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_applewood.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_ash.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_basalt.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_birch.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_bonewood.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_fungus_wood.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_gabbro.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_gneiss.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_granite.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_limestone.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_marble.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_milkstone.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_oak.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_pine.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_sandstone.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_slate.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_stone_block.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_thatch.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_willow.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_wood.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |
| wall_face_yew.png | 32x8 | south face strip 32x8 | tools/art/overlays.py |

</details>

#### godot/assets/structures/

<details><summary>67 files (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| anvil.png | 32x32 | single image | tools/art/structures.py |
| barrel.png | 32x32 | single image | tools/art/structures.py |
| bed.png | 32x32 | single image | tools/art/structures.py |
| bedroll.png | 32x32 | single image | tools/art/structures.py |
| campfire.png | 96x32 | 3 frames, cycled while the structure is active | tools/art/structures.py |
| carpenter_bench.png | 32x32 | single image | tools/art/structures.py |
| chair.png | 32x32 | single image | tools/art/structures.py |
| chest.png | 32x32 | single image | tools/art/structures.py |
| cooking_pot.png | 64x32 | 2 frames, cycled while the structure is active | tools/art/structures.py |
| crate.png | 32x32 | single image | tools/art/structures.py |
| door_closed.png | 32x32 | single image | tools/art/structures.py |
| door_open.png | 32x32 | single image | tools/art/structures.py |
| fence_post.png | 32x32 | single image | tools/art/structures.py |
| fire.png | 128x32 | 4 frames, cycled on every burning tile | tools/art/structures.py |
| furnace.png | 64x32 | 2 frames: cold, lit (the lit frame shows while the structure is active) | tools/art/structures.py |
| grave.png | 32x32 | single image | tools/art/structures.py |
| hearth.png | 96x32 | 3 frames, cycled while the structure is active | tools/art/structures.py |
| kiln.png | 64x32 | 2 frames: cold, lit (the lit frame shows while the structure is active) | tools/art/structures.py |
| ladder.png | 32x32 | single image | tools/art/structures.py |
| lamp.png | 64x32 | 2 frames: unlit, lit (the lit frame shows while the lamp is active) | tools/art/structures.py |
| lean_to.png | 48x40 | 1 frames, cycled while the structure is active | tools/art/structures.py |
| loom.png | 32x32 | single image | tools/art/structures.py |
| nest.png | 32x32 | single image | tools/art/structures.py |
| portal_stone.png | 64x48 | 2 frames, cycled while the structure is active | tools/art/structures.py |
| roof_frame.png | 32x32 | single image | tools/art/structures.py |
| roof_shingle.png | 512x32 | 16 frames, cycled while the structure is active | tools/art/structures.py |
| roof_snow.png | 32x32 | single image | tools/art/structures.py |
| roof_thatch.png | 512x32 | 16 frames, cycled while the structure is active | tools/art/structures.py |
| shelf.png | 32x32 | single image | tools/art/structures.py |
| shrine.png | 32x32 | single image | tools/art/structures.py |
| smelter.png | 64x32 | 2 frames: cold, lit (the lit frame shows while the structure is active) | tools/art/structures.py |
| stairs_both.png | 32x32 | single image | tools/art/structures.py |
| stairs_down.png | 32x32 | single image | tools/art/structures.py |
| stairs_up.png | 32x32 | single image | tools/art/structures.py |
| stockpile.png | 32x32 | single image | tools/art/structures.py |
| stool.png | 32x32 | single image | tools/art/structures.py |
| support.png | 32x32 | single image | tools/art/structures.py |
| table.png | 32x32 | single image | tools/art/structures.py |
| tent.png | 32x32 | single image | tools/art/structures.py |
| wall_alder.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_applewood.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_ash.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_basalt.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_birch.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_bonewood.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_build_stone_block.png | 96x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_build_wood.png | 96x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_fungus_wood.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_gabbro.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_gneiss.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_granite.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_limestone.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_marble.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_milkstone.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_oak.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_pine.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_sandstone.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_slate.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_stone_block.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_thatch.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_willow.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_wood.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| wall_yew.png | 512x32 | 16 wall-top pieces, index = neighbours N=1 E=2 S=4 W=8 | tools/art/structures.py |
| ward_stone.png | 32x32 | single image | tools/art/structures.py |
| well.png | 32x32 | single image | tools/art/structures.py |
| window.png | 32x32 | single image | tools/art/structures.py |
| workbench.png | 32x32 | single image | tools/art/structures.py |

</details>

#### godot/assets/plants/

<details><summary>294 files (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| alder_0.png | 32x32 | single image | tools/art/plants.py |
| alder_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| alder_0_winter.png | 32x32 | single image | tools/art/plants.py |
| alder_1.png | 32x48 | single image | tools/art/plants.py |
| alder_1_autumn.png | 32x48 | single image | tools/art/plants.py |
| alder_1_winter.png | 32x48 | single image | tools/art/plants.py |
| alder_2.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| alder_2_autumn.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| alder_2_winter.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| alien_bloom.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| alien_bloom_autumn.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| alien_bloom_winter.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| ash_0.png | 32x32 | single image | tools/art/plants.py |
| ash_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| ash_0_winter.png | 32x32 | single image | tools/art/plants.py |
| ash_1.png | 32x48 | single image | tools/art/plants.py |
| ash_1_autumn.png | 32x48 | single image | tools/art/plants.py |
| ash_1_winter.png | 32x48 | single image | tools/art/plants.py |
| ash_2.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| ash_2_autumn.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| ash_2_winter.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| barley_0.png | 32x32 | single image | tools/art/plants.py |
| barley_1.png | 32x32 | single image | tools/art/plants.py |
| barley_2.png | 32x32 | single image | tools/art/plants.py |
| barley_3.png | 32x32 | single image | tools/art/plants.py |
| berry_bush_bare.png | 32x32 | single image | tools/art/plants.py |
| berry_bush_bare_autumn.png | 32x32 | single image | tools/art/plants.py |
| berry_bush_bare_winter.png | 32x32 | single image | tools/art/plants.py |
| berry_bush_fruit.png | 32x32 | single image | tools/art/plants.py |
| berry_bush_fruit_autumn.png | 32x32 | single image | tools/art/plants.py |
| berry_bush_fruit_winter.png | 32x32 | single image | tools/art/plants.py |
| bilberry_0.png | 32x32 | single image | tools/art/plants.py |
| bilberry_0_winter.png | 32x32 | single image | tools/art/plants.py |
| bilberry_1.png | 32x32 | single image | tools/art/plants.py |
| bilberry_1_winter.png | 32x32 | single image | tools/art/plants.py |
| bilberry_2.png | 32x32 | single image | tools/art/plants.py |
| bilberry_2_winter.png | 32x32 | single image | tools/art/plants.py |
| birch_0.png | 32x32 | tree stage 0 (sapling), spring/summer | tools/art/plants.py |
| birch_0_autumn.png | 32x32 | tree stage 0 (sapling), autumn | tools/art/plants.py |
| birch_0_winter.png | 32x32 | tree stage 0 (sapling), winter | tools/art/plants.py |
| birch_1.png | 32x48 | tree stage 1 (young), spring/summer | tools/art/plants.py |
| birch_1_autumn.png | 32x48 | tree stage 1 (young), autumn | tools/art/plants.py |
| birch_1_winter.png | 32x48 | tree stage 1 (young), winter | tools/art/plants.py |
| birch_2.png | 64x64 | tree stage 2 (mature), spring/summer | tools/art/plants.py |
| birch_2_autumn.png | 64x64 | tree stage 2 (mature), autumn | tools/art/plants.py |
| birch_2_winter.png | 64x64 | tree stage 2 (mature), winter | tools/art/plants.py |
| bone_tree.png | 96x48 | 3 variants in a row | tools/art/plants.py |
| bramble_0.png | 32x32 | single image | tools/art/plants.py |
| bramble_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| bramble_0_winter.png | 32x32 | single image | tools/art/plants.py |
| bramble_1.png | 32x32 | single image | tools/art/plants.py |
| bramble_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| bramble_1_winter.png | 32x32 | single image | tools/art/plants.py |
| bramble_2.png | 32x32 | single image | tools/art/plants.py |
| bramble_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| bramble_2_winter.png | 32x32 | single image | tools/art/plants.py |
| cattail_0.png | 32x32 | single image | tools/art/plants.py |
| cattail_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| cattail_0_winter.png | 32x32 | single image | tools/art/plants.py |
| cattail_1.png | 32x32 | single image | tools/art/plants.py |
| cattail_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| cattail_1_winter.png | 32x32 | single image | tools/art/plants.py |
| cattail_2.png | 32x32 | single image | tools/art/plants.py |
| cattail_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| cattail_2_winter.png | 32x32 | single image | tools/art/plants.py |
| chanterelle_0.png | 32x32 | single image | tools/art/plants.py |
| chanterelle_0_winter.png | 32x32 | single image | tools/art/plants.py |
| chanterelle_1.png | 32x32 | single image | tools/art/plants.py |
| chanterelle_1_winter.png | 32x32 | single image | tools/art/plants.py |
| chanterelle_2.png | 32x32 | single image | tools/art/plants.py |
| chanterelle_2_winter.png | 32x32 | single image | tools/art/plants.py |
| comfrey_0.png | 32x32 | single image | tools/art/plants.py |
| comfrey_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| comfrey_0_winter.png | 32x32 | single image | tools/art/plants.py |
| comfrey_1.png | 32x32 | single image | tools/art/plants.py |
| comfrey_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| comfrey_1_winter.png | 32x32 | single image | tools/art/plants.py |
| comfrey_2.png | 32x32 | single image | tools/art/plants.py |
| comfrey_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| comfrey_2_winter.png | 32x32 | single image | tools/art/plants.py |
| crab_apple_0.png | 32x32 | single image | tools/art/plants.py |
| crab_apple_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| crab_apple_0_winter.png | 32x32 | single image | tools/art/plants.py |
| crab_apple_1.png | 32x48 | single image | tools/art/plants.py |
| crab_apple_1_autumn.png | 32x48 | single image | tools/art/plants.py |
| crab_apple_1_winter.png | 32x48 | single image | tools/art/plants.py |
| crab_apple_2.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| crab_apple_2_autumn.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| crab_apple_2_winter.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| death_cap_0.png | 32x32 | single image | tools/art/plants.py |
| death_cap_0_winter.png | 32x32 | single image | tools/art/plants.py |
| death_cap_1.png | 32x32 | single image | tools/art/plants.py |
| death_cap_1_winter.png | 32x32 | single image | tools/art/plants.py |
| death_cap_2.png | 32x32 | single image | tools/art/plants.py |
| death_cap_2_winter.png | 32x32 | single image | tools/art/plants.py |
| fern_0.png | 32x32 | single image | tools/art/plants.py |
| fern_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| fern_0_winter.png | 32x32 | single image | tools/art/plants.py |
| fern_1.png | 32x32 | single image | tools/art/plants.py |
| fern_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| fern_1_winter.png | 32x32 | single image | tools/art/plants.py |
| fern_2.png | 32x32 | single image | tools/art/plants.py |
| fern_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| fern_2_winter.png | 32x32 | single image | tools/art/plants.py |
| flax_0.png | 32x32 | single image | tools/art/plants.py |
| flax_1.png | 32x32 | single image | tools/art/plants.py |
| flax_2.png | 32x32 | single image | tools/art/plants.py |
| flax_3.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_0.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_0_winter.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_1.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_1_winter.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_2.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| flowering_plant_2_winter.png | 32x32 | single image | tools/art/plants.py |
| fungus_tree.png | 96x48 | 3 variants in a row | tools/art/plants.py |
| grain_0.png | 32x32 | growth stage 0 of 0..3 | tools/art/plants.py |
| grain_1.png | 32x32 | growth stage 1 of 0..3 | tools/art/plants.py |
| grain_2.png | 32x32 | growth stage 2 of 0..3 | tools/art/plants.py |
| grain_3.png | 32x32 | growth stage 3 of 0..3 | tools/art/plants.py |
| hazel_0.png | 32x32 | single image | tools/art/plants.py |
| hazel_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| hazel_0_winter.png | 32x32 | single image | tools/art/plants.py |
| hazel_1.png | 32x32 | single image | tools/art/plants.py |
| hazel_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| hazel_1_winter.png | 32x32 | single image | tools/art/plants.py |
| hazel_2.png | 32x32 | single image | tools/art/plants.py |
| hazel_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| hazel_2_winter.png | 32x32 | single image | tools/art/plants.py |
| hemlock_0.png | 32x32 | single image | tools/art/plants.py |
| hemlock_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| hemlock_0_winter.png | 32x32 | single image | tools/art/plants.py |
| hemlock_1.png | 32x32 | single image | tools/art/plants.py |
| hemlock_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| hemlock_1_winter.png | 32x32 | single image | tools/art/plants.py |
| hemlock_2.png | 32x32 | single image | tools/art/plants.py |
| hemlock_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| hemlock_2_winter.png | 32x32 | single image | tools/art/plants.py |
| herbs_0.png | 32x32 | single image | tools/art/plants.py |
| herbs_0_winter.png | 32x32 | single image | tools/art/plants.py |
| herbs_1.png | 32x32 | single image | tools/art/plants.py |
| herbs_1_winter.png | 32x32 | single image | tools/art/plants.py |
| herbs_2.png | 32x32 | single image | tools/art/plants.py |
| herbs_2_winter.png | 32x32 | single image | tools/art/plants.py |
| lily_of_the_valley_0.png | 32x32 | single image | tools/art/plants.py |
| lily_of_the_valley_0_winter.png | 32x32 | single image | tools/art/plants.py |
| lily_of_the_valley_1.png | 32x32 | single image | tools/art/plants.py |
| lily_of_the_valley_1_winter.png | 32x32 | single image | tools/art/plants.py |
| lily_of_the_valley_2.png | 32x32 | single image | tools/art/plants.py |
| lily_of_the_valley_2_winter.png | 32x32 | single image | tools/art/plants.py |
| log.png | 32x32 | single image | tools/art/plants.py |
| madder_0.png | 32x32 | single image | tools/art/plants.py |
| madder_0_winter.png | 32x32 | single image | tools/art/plants.py |
| madder_1.png | 32x32 | single image | tools/art/plants.py |
| madder_1_winter.png | 32x32 | single image | tools/art/plants.py |
| madder_2.png | 32x32 | single image | tools/art/plants.py |
| madder_2_winter.png | 32x32 | single image | tools/art/plants.py |
| mushrooms.png | 32x32 | single image | tools/art/plants.py |
| nettle_0.png | 32x32 | single image | tools/art/plants.py |
| nettle_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| nettle_0_winter.png | 32x32 | single image | tools/art/plants.py |
| nettle_1.png | 32x32 | single image | tools/art/plants.py |
| nettle_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| nettle_1_winter.png | 32x32 | single image | tools/art/plants.py |
| nettle_2.png | 32x32 | single image | tools/art/plants.py |
| nettle_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| nettle_2_winter.png | 32x32 | single image | tools/art/plants.py |
| nightshade_0.png | 32x32 | single image | tools/art/plants.py |
| nightshade_0_winter.png | 32x32 | single image | tools/art/plants.py |
| nightshade_1.png | 32x32 | single image | tools/art/plants.py |
| nightshade_1_winter.png | 32x32 | single image | tools/art/plants.py |
| nightshade_2.png | 32x32 | single image | tools/art/plants.py |
| nightshade_2_winter.png | 32x32 | single image | tools/art/plants.py |
| oak_0.png | 32x32 | tree stage 0 (sapling), spring/summer | tools/art/plants.py |
| oak_0_autumn.png | 32x32 | tree stage 0 (sapling), autumn | tools/art/plants.py |
| oak_0_winter.png | 32x32 | tree stage 0 (sapling), winter | tools/art/plants.py |
| oak_1.png | 32x48 | tree stage 1 (young), spring/summer | tools/art/plants.py |
| oak_1_autumn.png | 32x48 | tree stage 1 (young), autumn | tools/art/plants.py |
| oak_1_winter.png | 32x48 | tree stage 1 (young), winter | tools/art/plants.py |
| oak_2.png | 64x64 | tree stage 2 (mature), spring/summer | tools/art/plants.py |
| oak_2_autumn.png | 64x64 | tree stage 2 (mature), autumn | tools/art/plants.py |
| oak_2_winter.png | 64x64 | tree stage 2 (mature), winter | tools/art/plants.py |
| oats_0.png | 32x32 | single image | tools/art/plants.py |
| oats_1.png | 32x32 | single image | tools/art/plants.py |
| oats_2.png | 32x32 | single image | tools/art/plants.py |
| oats_3.png | 32x32 | single image | tools/art/plants.py |
| peas_0.png | 32x32 | single image | tools/art/plants.py |
| peas_1.png | 32x32 | single image | tools/art/plants.py |
| peas_2.png | 32x32 | single image | tools/art/plants.py |
| peas_3.png | 32x32 | single image | tools/art/plants.py |
| pine_0.png | 32x32 | tree stage 0 (sapling), spring/summer | tools/art/plants.py |
| pine_0_winter.png | 32x32 | tree stage 0 (sapling), winter | tools/art/plants.py |
| pine_1.png | 32x48 | tree stage 1 (young), spring/summer | tools/art/plants.py |
| pine_1_winter.png | 32x48 | tree stage 1 (young), winter | tools/art/plants.py |
| pine_2.png | 64x64 | tree stage 2 (mature), spring/summer | tools/art/plants.py |
| pine_2_winter.png | 64x64 | tree stage 2 (mature), winter | tools/art/plants.py |
| reed_0.png | 32x32 | single image | tools/art/plants.py |
| reed_0_winter.png | 32x32 | single image | tools/art/plants.py |
| reed_1.png | 32x32 | single image | tools/art/plants.py |
| reed_1_winter.png | 32x32 | single image | tools/art/plants.py |
| reed_2.png | 32x32 | single image | tools/art/plants.py |
| reed_2_winter.png | 32x32 | single image | tools/art/plants.py |
| reeds.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| reeds_winter.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| root_0.png | 32x32 | growth stage 0 of 0..3 | tools/art/plants.py |
| root_1.png | 32x32 | growth stage 1 of 0..3 | tools/art/plants.py |
| root_2.png | 32x32 | growth stage 2 of 0..3 | tools/art/plants.py |
| root_3.png | 32x32 | growth stage 3 of 0..3 | tools/art/plants.py |
| root_crops_0.png | 32x32 | single image | tools/art/plants.py |
| root_crops_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| root_crops_0_winter.png | 32x32 | single image | tools/art/plants.py |
| root_crops_1.png | 32x32 | single image | tools/art/plants.py |
| root_crops_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| root_crops_1_winter.png | 32x32 | single image | tools/art/plants.py |
| root_crops_2.png | 32x32 | single image | tools/art/plants.py |
| root_crops_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| root_crops_2_winter.png | 32x32 | single image | tools/art/plants.py |
| rye_0.png | 32x32 | single image | tools/art/plants.py |
| rye_1.png | 32x32 | single image | tools/art/plants.py |
| rye_2.png | 32x32 | single image | tools/art/plants.py |
| rye_3.png | 32x32 | single image | tools/art/plants.py |
| shrub.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| shrub_autumn.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| shrub_winter.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| stump.png | 32x32 | single image | tools/art/plants.py |
| thistle_0.png | 32x32 | single image | tools/art/plants.py |
| thistle_0_winter.png | 32x32 | single image | tools/art/plants.py |
| thistle_1.png | 32x32 | single image | tools/art/plants.py |
| thistle_1_winter.png | 32x32 | single image | tools/art/plants.py |
| thistle_2.png | 32x32 | single image | tools/art/plants.py |
| thistle_2_winter.png | 32x32 | single image | tools/art/plants.py |
| vine_0.png | 32x32 | single image | tools/art/plants.py |
| vine_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| vine_0_winter.png | 32x32 | single image | tools/art/plants.py |
| vine_1.png | 32x32 | single image | tools/art/plants.py |
| vine_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| vine_1_winter.png | 32x32 | single image | tools/art/plants.py |
| vine_2.png | 32x32 | single image | tools/art/plants.py |
| vine_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| vine_2_winter.png | 32x32 | single image | tools/art/plants.py |
| weld_0.png | 32x32 | single image | tools/art/plants.py |
| weld_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| weld_0_winter.png | 32x32 | single image | tools/art/plants.py |
| weld_1.png | 32x32 | single image | tools/art/plants.py |
| weld_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| weld_1_winter.png | 32x32 | single image | tools/art/plants.py |
| weld_2.png | 32x32 | single image | tools/art/plants.py |
| weld_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| weld_2_winter.png | 32x32 | single image | tools/art/plants.py |
| wild_garlic_0.png | 32x32 | single image | tools/art/plants.py |
| wild_garlic_0_winter.png | 32x32 | single image | tools/art/plants.py |
| wild_garlic_1.png | 32x32 | single image | tools/art/plants.py |
| wild_garlic_1_winter.png | 32x32 | single image | tools/art/plants.py |
| wild_garlic_2.png | 32x32 | single image | tools/art/plants.py |
| wild_garlic_2_winter.png | 32x32 | single image | tools/art/plants.py |
| wild_strawberry_0.png | 32x32 | single image | tools/art/plants.py |
| wild_strawberry_0_winter.png | 32x32 | single image | tools/art/plants.py |
| wild_strawberry_1.png | 32x32 | single image | tools/art/plants.py |
| wild_strawberry_1_winter.png | 32x32 | single image | tools/art/plants.py |
| wild_strawberry_2.png | 32x32 | single image | tools/art/plants.py |
| wild_strawberry_2_winter.png | 32x32 | single image | tools/art/plants.py |
| wildflowers.png | 96x32 | 3 variants in a row | tools/art/plants.py |
| willow_0.png | 32x32 | single image | tools/art/plants.py |
| willow_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| willow_0_winter.png | 32x32 | single image | tools/art/plants.py |
| willow_1.png | 32x48 | single image | tools/art/plants.py |
| willow_1_autumn.png | 32x48 | single image | tools/art/plants.py |
| willow_1_winter.png | 32x48 | single image | tools/art/plants.py |
| willow_2.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| willow_2_autumn.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| willow_2_winter.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| woad_0.png | 32x32 | single image | tools/art/plants.py |
| woad_0_autumn.png | 32x32 | single image | tools/art/plants.py |
| woad_0_winter.png | 32x32 | single image | tools/art/plants.py |
| woad_1.png | 32x32 | single image | tools/art/plants.py |
| woad_1_autumn.png | 32x32 | single image | tools/art/plants.py |
| woad_1_winter.png | 32x32 | single image | tools/art/plants.py |
| woad_2.png | 32x32 | single image | tools/art/plants.py |
| woad_2_autumn.png | 32x32 | single image | tools/art/plants.py |
| woad_2_winter.png | 32x32 | single image | tools/art/plants.py |
| yarrow_0.png | 32x32 | single image | tools/art/plants.py |
| yarrow_0_winter.png | 32x32 | single image | tools/art/plants.py |
| yarrow_1.png | 32x32 | single image | tools/art/plants.py |
| yarrow_1_winter.png | 32x32 | single image | tools/art/plants.py |
| yarrow_2.png | 32x32 | single image | tools/art/plants.py |
| yarrow_2_winter.png | 32x32 | single image | tools/art/plants.py |
| yew_0.png | 32x32 | single image | tools/art/plants.py |
| yew_0_winter.png | 32x32 | single image | tools/art/plants.py |
| yew_1.png | 32x48 | single image | tools/art/plants.py |
| yew_1_winter.png | 32x48 | single image | tools/art/plants.py |
| yew_2.png | 64x64 | 2 variants in a row | tools/art/plants.py |
| yew_2_winter.png | 64x64 | 2 variants in a row | tools/art/plants.py |

</details>

#### godot/assets/items/

<details><summary>49 files (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| ale.png | 16x16 | 16x16 icon | tools/art/fallback/generate.py |
| armour.png | 16x16 | 16x16 icon | tools/art/items.py |
| bar.png | 16x16 | 16x16 icon | tools/art/items.py |
| bed_frame.png | 16x16 | 16x16 icon | tools/art/items.py |
| berries.png | 16x16 | 16x16 icon | tools/art/items.py |
| bucket.png | 16x16 | 16x16 icon | tools/art/items.py |
| chest.png | 16x16 | 16x16 icon | tools/art/items.py |
| chisel.png | 16x16 | 16x16 icon | tools/art/items.py |
| clay.png | 16x16 | 16x16 icon | tools/art/fallback/generate.py |
| cloth.png | 16x16 | 16x16 icon | tools/art/items.py |
| clothes.png | 16x16 | 16x16 icon | tools/art/items.py |
| coal.png | 16x16 | 16x16 icon | tools/art/items.py |
| copper_bar.png | 16x16 | 16x16 icon | tools/art/items.py |
| copper_ore.png | 16x16 | 16x16 icon | tools/art/items.py |
| door.png | 16x16 | 16x16 icon | tools/art/items.py |
| dye.png | 16x16 | 16x16 icon | tools/art/items.py |
| fibre.png | 16x16 | 16x16 icon | tools/art/items.py |
| figurine.png | 16x16 | 16x16 icon | tools/art/fallback/generate.py |
| firewood.png | 16x16 | 16x16 icon | tools/art/items.py |
| gem.png | 16x16 | 16x16 icon | tools/art/items.py |
| grain_sheaf.png | 16x16 | 16x16 icon | tools/art/items.py |
| hammer.png | 16x16 | 16x16 icon | tools/art/items.py |
| hide.png | 16x16 | 16x16 icon | tools/art/items.py |
| iron_bar.png | 16x16 | 16x16 icon | tools/art/items.py |
| iron_ore.png | 16x16 | 16x16 icon | tools/art/items.py |
| jewel.png | 16x16 | 16x16 icon | tools/art/fallback/generate.py |
| leather.png | 16x16 | 16x16 icon | tools/art/fallback/generate.py |
| log.png | 16x16 | 16x16 icon | tools/art/items.py |
| meal.png | 16x16 | 16x16 icon | tools/art/items.py |
| needle.png | 16x16 | 16x16 icon | tools/art/items.py |
| ore.png | 16x16 | 16x16 icon | tools/art/items.py |
| plank.png | 16x16 | 16x16 icon | tools/art/items.py |
| poultice.png | 16x16 | 16x16 icon | tools/art/items.py |
| raw_meat.png | 16x16 | 16x16 icon | tools/art/items.py |
| record.png | 16x16 | 16x16 icon | tools/art/items.py |
| root.png | 16x16 | 16x16 icon | tools/art/items.py |
| rough_stone.png | 16x16 | 16x16 icon | tools/art/items.py |
| sand.png | 16x16 | 16x16 icon | tools/art/fallback/generate.py |
| saw.png | 16x16 | 16x16 icon | tools/art/items.py |
| sledge_hammer.png | 16x16 | 16x16 icon | tools/art/items.py |
| stone_block.png | 16x16 | 16x16 icon | tools/art/items.py |
| stool.png | 16x16 | 16x16 icon | tools/art/items.py |
| table.png | 16x16 | 16x16 icon | tools/art/items.py |
| thatch.png | 16x16 | 16x16 icon | tools/art/items.py |
| tool.png | 16x16 | 16x16 icon | tools/art/items.py |
| torch.png | 16x16 | 16x16 icon | tools/art/items.py |
| vessel.png | 16x16 | 16x16 icon | tools/art/fallback/generate.py |
| weapon.png | 16x16 | 16x16 icon | tools/art/items.py |
| wine.png | 16x16 | 16x16 icon | tools/art/fallback/generate.py |

</details>

#### godot/assets/people/

<details><summary>2143 files (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| body_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_below_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_below_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_below_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_below_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_below_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_below_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_grisk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_grisk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_grisk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_grisk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_grisk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_grisk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_holm_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_holm_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_holm_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_holm_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_holm_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_holm_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_screeling_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_screeling_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_screeling_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_screeling_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_screeling_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_screeling_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| body_skarri_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_skarri_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_skarri_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_skarri_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_skarri_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_skarri_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| body_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| body_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| body_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| body_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| body_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| body_tharn_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_tharn_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_tharn_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_tharn_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_tharn_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_tharn_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| body_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_apron_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_cloak_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_coat_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_dress_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_robe_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_tunic_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_vest_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| clothing_workshirt_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_axe_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_basket_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bucket_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_bundle_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_hoe_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_pickaxe_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_sack_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| equipment_spear_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_01_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_02_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_03_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_04_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_05_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_06_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_07_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_08_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_09_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| hair_10_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_1_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_1_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_1_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_1_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_1_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_1_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_2_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_2_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_2_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_2_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_2_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_2_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_3_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_3_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_3_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_3_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_3_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_amphibious_3_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_1_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_1_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_1_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_1_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_1_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_1_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_2_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_2_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_2_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_2_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_2_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_2_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_3_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_3_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_3_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_3_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_3_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_below_3_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_1_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_1_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_1_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_1_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_1_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_1_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_2_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_2_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_2_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_2_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_2_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_2_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_3_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_3_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_3_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_3_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_3_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_murrow_3_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_1_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_1_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_1_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_1_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_1_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_1_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_2_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_2_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_2_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_2_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_2_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_2_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_3_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_3_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_3_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_3_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_3_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_screeling_3_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_1_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_1_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_1_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_1_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_1_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_1_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_2_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_2_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_2_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_2_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_2_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_2_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_3_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_3_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_3_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_3_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_3_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| marks_skarri_3_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_amphibious_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_amphibious_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_amphibious_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_amphibious_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_amphibious_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_amphibious_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_digitigrade_tail_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_digitigrade_tail_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_digitigrade_tail_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_digitigrade_tail_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_digitigrade_tail_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_digitigrade_tail_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_four_armed_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_four_armed_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_four_armed_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_four_armed_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_four_armed_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_four_armed_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_hollin_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_hollin_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_hollin_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_hollin_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_hollin_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_hollin_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_huge_biped_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_huge_biped_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_huge_biped_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_huge_biped_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_huge_biped_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_huge_biped_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_murrow_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_murrow_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_murrow_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_murrow_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_murrow_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_murrow_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_seamfolk_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_seamfolk_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_seamfolk_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_seamfolk_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_seamfolk_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_seamfolk_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_serpentine_average_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_serpentine_average_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_serpentine_broad_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_serpentine_broad_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_serpentine_slim_adult.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_serpentine_slim_child.png | 4608x384 | 144 columns x 12 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_small_biped_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_small_biped_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_small_biped_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_small_biped_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_small_biped_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_small_biped_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_taur_average_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_taur_average_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_taur_broad_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_taur_broad_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_taur_slim_adult.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_taur_slim_child.png | 3072x256 | 96 columns x 8 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_winged_average_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_winged_average_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_winged_broad_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_winged_broad_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_winged_slim_adult.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| overlay_bandage_winged_slim_child.png | 2304x192 | 72 columns x 6 rows (rows S, W, E, N) | tools/art/people.py |
| swaps.json | 6858 bytes | data | tools/art/people.py |

</details>

#### godot/assets/animals/

<details><summary>19 files (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| bat.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| bear.png | 432x192 | 13 columns x 4 rows of 32x48 (rows S, W, E, N) | tools/art/animals.py |
| blind_cave_bear.png | 432x192 | 13 columns x 4 rows of 32x48 (rows S, W, E, N) | tools/art/animals.py |
| boar.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| burrower.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| cave_croc.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| centipede.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| chicken.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| crawler.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| crow.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| deer.png | 288x192 | 9 columns x 4 rows of 32x48 (rows S, W, E, N) | tools/art/animals.py |
| duck.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| fox.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| goat.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| hare.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| hart.png | 288x192 | 9 columns x 4 rows of 32x48 (rows S, W, E, N) | tools/art/animals.py |
| rats.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| slime.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |
| wolf.png | 288x128 | 9 columns x 4 rows of 32x32 (rows S, W, E, N) | tools/art/animals.py |

</details>

#### godot/assets/light/

<details><summary>1 file (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| soft.png | 128x128 |  | tools/art/light.py |

</details>

#### godot/assets/palette/

<details><summary>2 files (click to open)</summary>

| file | pixels | layout | generator |
|---|---|---|---|
| ostrog.json | 7223 bytes | data | tools/art/palette.py (data file, no provenance row) |
| ostrog.png | 282x288 |  | tools/art/palette.py |

</details>

#### godot/assets/audio/sounds.json (31 sounds, 64 files, all from `tools/audio/sfx.py`)

| sound | bus | loops | variants | files |
|---|---|---|---|---|
| bear | SFX | no | 2 | bear_0.ogg, bear_1.ogg |
| boar | SFX | no | 2 | boar_0.ogg, boar_1.ogg |
| cave_loop | Ambience | yes | 1 | cave_loop.ogg |
| chop | SFX | no | 4 | chop_0.ogg, chop_1.ogg, chop_2.ogg, chop_3.ogg |
| cook | SFX | no | 3 | cook_0.ogg, cook_1.ogg, cook_2.ogg |
| crow | SFX | no | 3 | crow_0.ogg, crow_1.ogg, crow_2.ogg |
| day_loop | Ambience | yes | 1 | day_loop.ogg |
| deer | SFX | no | 2 | deer_0.ogg, deer_1.ogg |
| door | SFX | no | 2 | door_0.ogg, door_1.ogg |
| douse | SFX | no | 2 | douse_0.ogg, douse_1.ogg |
| duck | SFX | no | 2 | duck_0.ogg, duck_1.ogg |
| fire_loop | SFX | yes | 1 | fire_loop.ogg |
| flare | SFX | no | 2 | flare_0.ogg, flare_1.ogg |
| fox | SFX | no | 2 | fox_0.ogg, fox_1.ogg |
| gust | Ambience | no | 3 | gust_0.ogg, gust_1.ogg, gust_2.ogg |
| hammer | SFX | no | 4 | hammer_0.ogg, hammer_1.ogg, hammer_2.ogg, hammer_3.ogg |
| hare | SFX | no | 2 | hare_0.ogg, hare_1.ogg |
| hoe | SFX | no | 4 | hoe_0.ogg, hoe_1.ogg, hoe_2.ogg, hoe_3.ogg |
| mine | SFX | no | 4 | mine_0.ogg, mine_1.ogg, mine_2.ogg, mine_3.ogg |
| night_loop | Ambience | yes | 1 | night_loop.ogg |
| rain_heavy | Ambience | yes | 1 | rain_heavy.ogg |
| rain_light | Ambience | yes | 1 | rain_light.ogg |
| rain_mid | Ambience | yes | 1 | rain_mid.ogg |
| saw | SFX | no | 3 | saw_0.ogg, saw_1.ogg, saw_2.ogg |
| thunder | Ambience | no | 4 | thunder_0.ogg, thunder_1.ogg, thunder_2.ogg, thunder_3.ogg |
| ui_chime | UI | no | 1 | ui_chime.ogg |
| ui_click | UI | no | 1 | ui_click.ogg |
| ui_page | UI | no | 1 | ui_page.ogg |
| water_loop | Ambience | yes | 1 | water_loop.ogg |
| wind_loop | Ambience | yes | 1 | wind_loop.ogg |
| wolf | SFX | no | 2 | wolf_0.ogg, wolf_1.ogg |

#### Simulation enum to sprite name arrays (`godot/scripts/world_view.gd`)

The bridge sends enum values as integers and the client looks the name up by index, so each array must list names in the same order as its Rust enum. New variants are appended to both. This table is checked when it is generated.

| array | index | Rust variant | client name | check |
|---|---|---|---|---|
| ITEM_NAME | 0 | Log | log | ok |
| ITEM_NAME | 1 | StoneBlock | stone_block | ok |
| ITEM_NAME | 2 | IronOre | iron_ore | ok |
| ITEM_NAME | 3 | CopperOre | copper_ore | ok |
| ITEM_NAME | 4 | Coal | coal | ok |
| ITEM_NAME | 5 | Berries | berries | ok |
| ITEM_NAME | 6 | GrainSheaf | grain_sheaf | ok |
| ITEM_NAME | 7 | Root | root | ok |
| ITEM_NAME | 8 | RawMeat | raw_meat | ok |
| ITEM_NAME | 9 | Meal | meal | ok |
| ITEM_NAME | 10 | Tool | tool | ok |
| ITEM_NAME | 11 | Cloth | cloth | ok |
| ITEM_NAME | 12 | Hide | hide | ok |
| ITEM_NAME | 13 | Firewood | firewood | ok |
| ITEM_NAME | 14 | Plank | plank | ok |
| ITEM_NAME | 15 | CopperBar | copper_bar | ok |
| ITEM_NAME | 16 | IronBar | iron_bar | ok |
| ITEM_NAME | 17 | Fibre | fibre | ok |
| ITEM_NAME | 18 | Clothes | clothes | ok |
| ITEM_NAME | 19 | Poultice | poultice | ok |
| ITEM_NAME | 20 | Saw | saw | ok |
| ITEM_NAME | 21 | Hammer | hammer | ok |
| ITEM_NAME | 22 | SledgeHammer | sledge_hammer | ok |
| ITEM_NAME | 23 | Chisel | chisel | ok |
| ITEM_NAME | 24 | Needle | needle | ok |
| ITEM_NAME | 25 | Bucket | bucket | ok |
| ITEM_NAME | 26 | Torch | torch | ok |
| ITEM_NAME | 27 | Record | record | ok |
| ITEM_NAME | 28 | Gem | gem | ok |
| ITEM_NAME | 29 | Ore | ore | ok |
| ITEM_NAME | 30 | Bar | bar | ok |
| ITEM_NAME | 31 | Weapon | weapon | ok |
| ITEM_NAME | 32 | Armour | armour | ok |
| ITEM_NAME | 33 | Clay | clay | ok |
| ITEM_NAME | 34 | Sand | sand | ok |
| ITEM_NAME | 35 | Vessel | vessel | ok |
| ITEM_NAME | 36 | Leather | leather | ok |
| ITEM_NAME | 37 | Ale | ale | ok |
| ITEM_NAME | 38 | Wine | wine | ok |
| ITEM_NAME | 39 | Jewel | jewel | ok |
| ITEM_NAME | 40 | Figurine | figurine | ok |
| ITEM_NAME | 41 | RoughStone | rough_stone | ok |
| ITEM_NAME | 42 | Door | door | ok |
| ITEM_NAME | 43 | BedFrame | bed_frame | ok |
| ITEM_NAME | 44 | Table | table | ok |
| ITEM_NAME | 45 | Stool | stool | ok |
| ITEM_NAME | 46 | Chest | chest | ok |
| ITEM_NAME | 47 | Thatch | thatch | ok |
| ITEM_NAME | 48 | Dye | dye | ok |
| STRUCT_NAME | 0 | Bed | bed | ok |
| STRUCT_NAME | 1 | Table | table | ok |
| STRUCT_NAME | 2 | Chair | chair | ok |
| STRUCT_NAME | 3 | Stool | stool | ok |
| STRUCT_NAME | 4 | Chest | chest | ok |
| STRUCT_NAME | 5 | Shelf | shelf | ok |
| STRUCT_NAME | 6 | Hearth | hearth | ok |
| STRUCT_NAME | 7 | Workbench | workbench | ok |
| STRUCT_NAME | 8 | Loom | loom | ok |
| STRUCT_NAME | 9 | Anvil | anvil | ok |
| STRUCT_NAME | 10 | CookingPot | cooking_pot | ok |
| STRUCT_NAME | 11 | Barrel | barrel | ok |
| STRUCT_NAME | 12 | Crate | crate | ok |
| STRUCT_NAME | 13 | Well | well | ok |
| STRUCT_NAME | 14 | FencePost | fence_post | ok |
| STRUCT_NAME | 15 | Lamp | lamp | ok |
| STRUCT_NAME | 16 | Stockpile | stockpile | ok |
| STRUCT_NAME | 17 | CarpenterBench | carpenter_bench | ok |
| STRUCT_NAME | 18 | Smelter | smelter | ok |
| STRUCT_NAME | 19 | Furnace | furnace | ok |
| STRUCT_NAME | 20 | Kiln | kiln | ok |
| STRUCT_NAME | 21 | Grave | grave | ok |
| STRUCT_NAME | 22 | Support | support | ok |
| STRUCT_NAME | 23 | PortalStone | portal_stone | ok |
| STRUCT_NAME | 24 | WardStone | ward_stone | ok |
| STRUCT_NAME | 25 | Tent | tent | ok |
| STRUCT_NAME | 26 | Nest | nest | ok |
| STRUCT_NAME | 27 | Shrine | shrine | ok |
| STRUCT_NAME | 28 | LeanTo | lean_to | ok |
| STRUCT_NAME | 29 | BarkShelter | bark_shelter | ok |
| PLANT_KIND | 0 | Tree | tree | ok |
| PLANT_KIND | 1 | Shrub | shrub | ok |
| PLANT_KIND | 2 | BerryBush | berry_bush | ok |
| PLANT_KIND | 3 | Reed | reeds | ok |
| PLANT_KIND | 4 | Grain | grain | ok |
| PLANT_KIND | 5 | Root | root | ok |
| PLANT_KIND | 6 | Mushroom | mushrooms | ok |
| PLANT_KIND | 7 | Herbs | herbs | ok |
| PLANT_KIND | 8 | Fern | fern | ok |
| PLANT_KIND | 9 | Vine | vine | ok |
| PLANT_KIND | 10 | RootCrops | root_crops | ok |
| PLANT_KIND | 11 | FloweringPlant | flowering_plant | ok |
| PLANT_KIND | 12 | Wildflowers | wildflowers | ok |
| PLANT_KIND | 13 | Stump | stump | ok |
| PLANT_KIND | 14 | FallenLog | fallen_log | ok |
| PLANT_KIND | 15 | FungusTree | fungus_tree | ok |
| PLANT_KIND | 16 | BoneTree | bone_tree | ok |
| PLANT_KIND | 17 | Alder | alder | ok |
| PLANT_KIND | 18 | Ash | ash | ok |
| PLANT_KIND | 19 | Yew | yew | ok |
| PLANT_KIND | 20 | Willow | willow | ok |
| PLANT_KIND | 21 | CrabApple | crab_apple | ok |
| PLANT_KIND | 22 | Hazel | hazel | ok |
| PLANT_KIND | 23 | Bilberry | bilberry | ok |
| PLANT_KIND | 24 | WildStrawberry | wild_strawberry | ok |
| PLANT_KIND | 25 | Bramble | bramble | ok |
| PLANT_KIND | 26 | WildGarlic | wild_garlic | ok |
| PLANT_KIND | 27 | Chanterelle | chanterelle | ok |
| PLANT_KIND | 28 | Cattail | cattail | ok |
| PLANT_KIND | 29 | DeathCap | death_cap | ok |
| PLANT_KIND | 30 | Hemlock | hemlock | ok |
| PLANT_KIND | 31 | Nightshade | nightshade | ok |
| PLANT_KIND | 32 | LilyOfTheValley | lily_of_the_valley | ok |
| PLANT_KIND | 33 | Nettle | nettle | ok |
| PLANT_KIND | 34 | Woad | woad | ok |
| PLANT_KIND | 35 | Madder | madder | ok |
| PLANT_KIND | 36 | Weld | weld | ok |
| PLANT_KIND | 37 | Yarrow | yarrow | ok |
| PLANT_KIND | 38 | Comfrey | comfrey | ok |
| PLANT_KIND | 39 | Barley | barley | ok |
| PLANT_KIND | 40 | Oats | oats | ok |
| PLANT_KIND | 41 | Rye | rye | ok |
| PLANT_KIND | 42 | Peas | peas | ok |
| PLANT_KIND | 43 | Flax | flax | ok |
| PLANT_KIND | 44 | Thistle | thistle | ok |
| ANIMAL_NAME | 0 | Person | person | ok |
| ANIMAL_NAME | 1 | Deer | deer | ok |
| ANIMAL_NAME | 2 | Boar | boar | ok |
| ANIMAL_NAME | 3 | Wolf | wolf | ok |
| ANIMAL_NAME | 4 | Hare | hare | ok |
| ANIMAL_NAME | 5 | Fox | fox | ok |
| ANIMAL_NAME | 6 | Crow | crow | ok |
| ANIMAL_NAME | 7 | Bear | bear | ok |
| ANIMAL_NAME | 8 | Duck | duck | ok |
| ANIMAL_NAME | 9 | Goat | goat | ok |
| ANIMAL_NAME | 10 | Hart | hart | ok |
| ANIMAL_NAME | 11 | Bat | bat | ok |
| ANIMAL_NAME | 12 | Crawler | crawler | ok |
| ANIMAL_NAME | 13 | Burrower | burrower | ok |
| ANIMAL_NAME | 14 | Slime | slime | ok |
| ANIMAL_NAME | 15 | Rats | rats | ok |
| ANIMAL_NAME | 16 | Centipede | centipede | ok |
| ANIMAL_NAME | 17 | BlindCaveBear | blind_cave_bear | ok |
| ANIMAL_NAME | 18 | CaveCroc | cave_croc | ok |
| OUTFIT |  |  | tunic dress apron cloak coat workshirt robe vest | client only |
| BUILD |  |  | slim average broad | client only |
| EQUIPMENT |  |  | pickaxe axe basket hoe bundle bucket sack spear | client only |
| SNOWABLE |  |  | grass soil peat clay sand gravel mud wildflower frozen_soil mossy scree wet_soil packed_earth bone_moss | client only |

<!-- END GENERATED: assets -->

## 5. Simulation details for testers

### Time

The tick is the only simulation unit (docs/TIME.md, decision D6). Nothing reads the wall
clock.

| Unit | Ticks | At 1x |
|---|---|---|
| 1 tick | 3 game-seconds | 50 ms (20 ticks per real second) |
| game-minute | 20 | 1 s |
| game-hour | 1,200 | 1 min |
| game-day | 28,800 | 24 min |
| season | 5 days, 144,000 | 2 h |
| year | 4 seasons, 20 days, 576,000 | 8 h |

Seasons in order: Spring, Summer, Autumn, Winter. Speeds in the client: paused, 1x (20 ticks
per second), 3x (60), 10x (200); at most 400 ticks are stepped per frame. The "fast" uncapped
speed in TIME.md is not in the client. Night is 22:00 to 06:00 for the simulation
(`Calendar::is_night`); full daylight on screen is 08:00 to 18:00 with two-hour ramps.
Movement: 4 ticks per tile walking, 6 carrying heavy, 3 running, 8 per level change. Ages and
the calendar use whole game-years of 576,000 ticks; a lifespan is about 60 years.

### The arrival epoch (D18)

`WorldMeta.epoch` is the tick the portal opens: (age of the oldest of the ten + 2) whole
years after the world's tick 0. For seed 1 with no rerolls that is 44 years, so a save made
at 07:10 on day 1 has `tick 25352600` in its manifest (44 x 576,000 + 7 h + 200 ticks). The
three step out at 07:00 on day 1 of spring.

- The calendar people see (HUD, History, away summary, season-change lines) counts from the
  epoch: `World::since_arrival()`, `World::calendar()`. Seasons and days are the same on both
  clocks; only the year differs.
- Pasts are chronicle rows at ticks below the epoch. They are shown in the inspect panel and
  on the cards, never in the feed or to the director.
- Worlds without an arrival (`--fresh`, `--seed`, the CLI) have epoch 0 and are unchanged.

### Map and tiles

The default valley is 128 x 128 tiles with levels z = -16 to 8 (`GenParams::default`);
`--small` is 64 x 64, z = -8 to 6. A tile packs into 32 bits as `material | shape << 16 |
flags << 24` (`SimHost.level_tiles(z)`).

| Shape | Value | | Flag | Bit |
|---|---|---|---|---|
| Open | 0 | | water (shallow) | 1 |
| Floor | 1 | | deep water | 2 |
| Wall (solid) | 2 | | open to the sky | 4 |
| RampUp | 3 | | door | 8 |
| RampTop | 4 | | designated | 16 |
| StairsUp | 5 | | snow | 32 |
| StairsDown | 6 | | burning | 64 |
| StairsBoth | 7 | | | |
| Ladder | 8 | | | |

### What the bridge sends per agent

<!-- BEGIN GENERATED: bridge -->
<!-- Written by tools/docs/readme_tables.py; edit the code, then rerun it. -->

`SimHost.agents()` sends 27 ints per living agent (humans and animals); `AGENT_STRIDE` in world_view.gd is 27.

| index | expression in lib.rs | meaning |
|---|---|---|
| 0 | `a.id.0 as i32` | agent id (the number `--inspect=ID` takes) |
| 1 | `a.pos.x` | tile x now |
| 2 | `a.pos.y` | tile y now |
| 3 | `a.pos.z` | level z now |
| 4 | `rendered_shape(w, a) as i32` | Species index as drawn (0 a person, then animals; ANIMAL_NAME order); a person in the Beast-hunger's shape is sent as a wolf until dawn (C75); pose selection uses this same shape (#485) |
| 5 | `row_facing(w, a) as i32` | facing 0 S, 1 W, 2 E, 3 N (the sheet row); someone staying at the hearth or warming faces the nearest hearth (OST-815) |
| 6 | `lk.body as i32` | build 0 slim, 1 average, 2 broad (BUILD) |
| 7 | `lk.skin as i32` | skin swap target (species.rs SKIN_NAMES: six human tones, then the species' own) |
| 8 | `lk.hair as i32` | hair style 0..9 (file hair_01..hair_10) |
| 9 | `lk.hair_colour as i32` | hair swap target 0..7 (5 grey and 6 white are used for elders) |
| 10 | `lk.clothing as i32` | outfit 0..7 (OUTFIT order) |
| 11 | `lk.clothing_colour as i32` | cloth swap target 0..11 |
| 12 | `from.x` | tile x moving from (a body: where it lies) |
| 13 | `from.y` | tile y moving from (a body: where it lies) |
| 14 | `step` | progress of the current step, 0..1000 (the client interpolates from -> now; 1000 for a body) |
| 15 | `pose` | pose 0 idle, 1 walking, 2 working, 3 carrying, 4 sleeping, 5 sitting (animal eating), 6 fighting, 7 struck, 8 falling dead, 9 lying dead (view::bodies, #185), 10 talking people, 11 eating people (#485) |
| 16 | `if w.meta.lives.is_some() && lk.child && !a.past_infancy(w.meta.tick) { 2 } else { lk.child as i32 }` | 0 for adults, 1 for children, 2 for infants when Life paths is on |
| 17 | `lk.injured as i32` | 1 if injured (bandage overlay) |
| 18 | `lk.elder as i32` | 1 if an elder (sent; the client does not read it, hair colour already shows age) |
| 19 | `lk.equipment as i32` | equipment -1 none, else EQUIPMENT index (hidden while carrying an item) |
| 20 | `sound` | work sound 0 none, 1 chop, 2 mine, 3 hammer, 4 hoe, 5 saw, 6 cook, 7 water (dousing); sound.gd plays each as its sound, 7 as douse |
| 21 | `band` | one of a band of strangers (threat.rs): 0 no, 1 yes, 2 out after food; entity_layer.gd draws them dust-tinted |
| 22 | `a.people.0 as i32` | the person's species in the library (species.rs; SimHost.species_art says how each is drawn) |
| 23 | `from.z` | The level the step began on (#324): a change of level is drawn as a climb or a drop |
| 24 | `emote` | activity emote (#192, WP-08 8.4): 0 none, else an item kind + 1 (the work's own tool icon over the head, entity_layer.gd, at 1.75x zoom or closer) |
| 25 | `mood_cue` | 0 none (animals and the dead), 1 miserable, 2 low, 3 content, 4 cheerful, 5 within 0.1 of the breaking threshold or above it |
| 26 | `thought_cue` | strongest thought kind + 1, first among ties by absolute weight. 0 for no weight of at least 0.25, animals and the dead |

<!-- END GENERATED: bridge -->

Other read models in `crates/hf-godot/src/lib.rs`, all flat `PackedInt32Array`s: `plants()`
6 per plant (x, y, z, kind, growth x 100, variant), `structures()` 8 (id, x, y, z, kind,
material, active, progress x 100), `items()` 6 (id, x, y, z, kind, count), `designations()` 7
(id, x, y, z, code, progress, materials complete; codes 0 wall, 1 door, 2 floor, 3 + kind x 100
structure, 4 chop, 5 mine, 6 sow, 7 harvest, 8 haul, 9 cook, 10 dig stairs, 11 hunt, 12 craft,
13 tend, 14 douse, 15 beat out), `carried()` pairs (agent id, item kind), `lights()` 4 (x, y, z,
structure kind), `scorched(z, days)` 3 (x, y, hours since it burned), `explored(cid, z)` pairs of
8x8 cells. Scalars: `sky()` 0 clear, 1 overcast, 2 rain, 3 snow; `season()` 0..3; `hour()`;
`temperature()` in C; `calendar()`; `population()` (living humans). `drain_sounds()` returns the
event sounds since the last call as `[name, x, y, z]` rows (`flare` for a fire started, `douse`
for one put out), the latest 64 at most.

### Saves

A save is a directory ending `.hfsave` (decision D8, format D14):

| File | Contents |
|---|---|
| `world.bin` | the world, named-field MessagePack, format 2 |
| `chronicle.sqlite` | the chronicle, flushed at the same tick |
| `manifest.json` | `magic` "OSTROG-SAVE", `format_version`, `game_version`, `seed`, `tick`, SHA-256 of both files |

It is written to `NAME.tmp` and renamed over the slot, so an interrupted save leaves the
previous one. A manifest that does not match is rejected; a newer format is refused with "save
format N is newer than this game understands (2); update the game"; format 1 is refused.

Where the client keeps them (Godot's user folder for the project "Ostrog"):

| | Linux | Windows |
|---|---|---|
| saves | `~/.local/share/godot/app_userdata/Ostrog/saves/` | `%APPDATA%\Godot\app_userdata\Ostrog\saves\` |
| files | `auto.0.hfsave`, `auto.1.hfsave`, `auto.2.hfsave` (the autosave ring), `manual.hfsave` (F5) | same |
| settings | `.../app_userdata/Ostrog/settings.cfg` | same folder |

Autosave runs every N game-days (settings, default 1) into the next slot of the current ring.
A normal launch resumes the newest readable slot in the latest available ring. It can fall back
to an older checkpoint if the latest one is unreadable. If nothing can be read but earlier files
exist, the arrival screen tells you why the valley did not resume. Closing from there leaves those
files alone. Beginning a new valley gives it a separate `auto-region-N` ring in the same saves
folder. The original files stay where they were and a normal restart resumes the new valley once
it has saved. In a profile with existing autosaves, an explicit `--seed`, `--fresh`, `--opening`,
or successful `--load` also writes periodic and close saves to separate slots when enabled.
An automated `--ring` launch with unreadable saves and no explicit new valley can run, but does
not write an autosave or a close save into those slots. A `--save-at-end` review only writes its
specified output. F5 writes `manual.hfsave`. A successful F9 or Load reads it and starts
a separate autosave ring, even in the same region. This protects the previous timeline when
you rewind. When automatic saving is enabled, closing immediately also saves the loaded
timeline. A cancelled or failed load keeps the current ring. If Ostrog cannot reserve new
slots, it warns you and leaves automatic saving off. F5 remains available.
Check a save with `ostrog verify PATH`.

### The tick pipeline

Each tick runs these systems in this fixed order (`PIPELINE` in
`crates/hf-sim/src/systems/mod.rs`, decision D7):

<!-- BEGIN GENERATED: pipeline -->
<!-- Written by tools/docs/readme_tables.py; edit the code, then rerun it. -->

| # | stage | function | what it does |
|---|---|---|---|
| 1 | fuel | `fuel::step` |  |
| 2 | deity | `crate::deity::step` | what the deity notices, and how it leans (never an event of its own) |
| 3 | storyteller | `crate::storyteller::step` | the colony's wealth, grown people and tension, read daily (OST-111, OST-112) |
| 4 | spells | `crate::spells::step` | a heat wave, a drought, an ill wind... (#278) |
| 5 | weather | `weather::step` | seasonal temperature and sky |
| 6 | plants | `plants::step` | growth by season |
| 7 | thermal | `crate::thermal::step` | frost in the fields, hardening to the cold (#346) |
| 8 | cave_life | `crate::cave_life::step` | mushrooms spread over dark cave floors (#271) |
| 9 | hazards | `hazards::step` | fire, flood, cold |
| 10 | water_flow | `crate::aquifer::flow` | water let in from the rock moves (#323) |
| 11 | water_quality | `water_quality::step` | rot and the dead foul the water; flow and time clear it (#453 part 2) |
| 12 | water_store | `crate::water::keep_store` | a household's stored water goes with its last barrel (#1966) |
| 13 | building | `crate::building::step` | snow on roofs, and roofs that lose their wall |
| 14 | nav | `nav::step` | keep navigation regions current with the grid |
| 15 | projects | `projects::step` | what people want done, proposed with why |
| 16 | aims | `crate::aims::step` | what each is reaching for (OST-324) |
| 17 | settlement | `settlement::step` | the community planner posts designations (hourly) |
| 18 | rescue | `rescue::step` | a way dug down to someone cut off below (#439) |
| 19 | society | `society::step` | roles, newcomers, cohesion, splits, trade (hourly) |
| 20 | exile_return | `society::exiles_return` | an exile may come back, rarely, distrusted (OST-574) |
| 21 | returned_meet | `society::returned_meet` | a returned exile is judged at first meeting (W601) |
| 22 | societies | `crate::societies::step` | secret societies, and betrayal (#322) |
| 23 | social | `crate::social::step` | good turns repaid (#295) |
| 24 | crafts | `crafts::step` | crafts as personal knowledge: loss, lessons (C70) |
| 25 | fostering | `crate::fostering::step` | orphans taken in (#341) |
| 26 | ties | `crate::ties::step` | visits across a divided loyalty (#348) |
| 27 | expedition | `expedition::step` | caravans form, leave, travel in day-steps, return (hourly) |
| 28 | journeys | `crate::journeys::step` | away on their own and back, still one of them (#347) |
| 29 | tribute | `crate::tribute::step` | envoys with a demand, and the answer carried home |
| 30 | threats | `crate::threat::step` | hungry places beyond the valley, and the bands they send |
| 31 | homecoming | `strain::come_home` | those back on the map grieve kin who died meanwhile (OST-227) |
| 32 | work_sweep | `work::sweep` | execute work plans; lease sweep; designation effects |
| 33 | perceive | `perceive::step` | local perception into knowledge (striped) |
| 34 | needs | `needs::step` | needs decay by activity |
| 35 | initiative | `crate::initiative::step` |  |
| 36 | cooperation | `crate::cooperation::step` |  |
| 37 | decide | `decide::step` | idle agents score goals from needs × traits × knowledge and commit |
| 38 | act | `act::step` | carry out the committed activity (eat, sleep, forage, talk, loiter) |
| 39 | animals | `animals::step` | wildlife: graze, flee, hunt, breed |
| 40 | livestock | `crate::livestock::step` | the herd grows (#285) |
| 41 | traps | `crate::traps::step` | snares take game, or a stranger by the leg (#316) |
| 42 | movement | `movement::step` | agents follow their paths, one tile per step cost |
| 43 | paths | `crate::paths::step` | ground walked often wears to a path (#84) |
| 44 | searches | `crate::opening::resolve_pending_searches` | whoever went looking has arrived, or given up |
| 45 | reunions | `crate::opening::reunite` | the lost and the party meeting by sight |
| 46 | life | `life::step` | pairing, births, aging, death |
| 47 | rites | `rites::step` | the dead laid to rest once someone has come to them (C68) |
| 48 | health | `health::step` | wounds, bleeding, infection, illness, ailments (hourly/daily) |
| 49 | feel | `feel::step` | feelings fade; the strong carried as thoughts |
| 50 | conscience | `conscience::step` | a quarrel judged once the other is seen hurt (#568) |
| 51 | childhood | `childhood::step` | watching, playing, coming of age (#296) |
| 52 | fears_children | `crate::fears::children` | a parent's fear taken up by a child (OST-352) |
| 53 | strain | `strain::step` | thoughts, stress, breaks (hourly; observe after flush) |
| 54 | justice | `crate::justice::step` | who is followed, and the evening's judgements (C77) |
| 55 | keepers | `crate::keepers::step` | the keeper of the observances named, and challenged (#297) |
| 56 | heresy | `crate::heresy::step` | those holding the signs apart, brought back or split off (#297) |
| 57 | observances | `crate::observances::step` | the season's observance, kept or let lapse (#297) |
| 58 | shrines | `crate::shrines::step` | a shrine taken as a community's, wearing, lost (#297) |
| 59 | culture | `culture::step` | customs form, spread, are observed, fade |
| 60 | legend | `crate::legend::step` |  |
| 61 | relics | `crate::relics::step` | the revered dead's things kept as relics, and lost (#297) |
| 62 | pilgrimage | `crate::pilgrimage::step` | to the shrine or a relic in hard times (#297) |
| 63 | arms | `arms::step` | spears and armour taken up when strangers threaten |
| 64 | moods | `moods::step` | fey moods taken and passed |
| 65 | creatures | `crate::creatures::step` | dens, migrations, carrion, the Hart |
| 66 | ecology | `crate::ecology::step` | stumps green over, kinds come back over the hills (#486) |
| 67 | underground | `crate::underground::step` | light below, the dark, the burrower |
| 68 | conditions | `crate::conditions::step` | the restless dead, curses (P11) |
| 69 | thin | `crate::thin::step` | the thin place at the portal stone |
| 70 | lore | `crate::lore::step` |  |
| 71 | accounts | `crate::accounts::step` | graves of the colony's dead read by those who came after (#452) |
| 72 | left_sites | `crate::left_sites::step` | the camps left behind weather; who comes on them wonders (C72) |
| 73 | spoil | `spoil::step` | food left lying goes off |
| 74 | cascade | `crate::cascade::step` | flood -> rot -> vermin -> bite -> fester (#319) |
| 75 | realm | `crate::realm::live::step` | the world goes on beyond the valley, once a year |
| 76 | resettle | `crate::resettle::step` | an emptied valley starts its fallow clock (OST-129) |
| 77 | fate | `crate::fate::step` | how each community is faring (#353) |
| 78 | arcs | `crate::arcs::step` | the troubles going on at once, told as one story |
| 79 | flush | `flush::step` | drain events into last_events (chronicle writer pulls from there) |
| 80 | hear_observe | `perceive::hear` | the tick's screams heard through walls by all with ears (OST-462) |
| 81 | culture_observe | `culture::observe` | customs form, spread, are observed, fade |
| 82 | strain_observe | `strain::observe` | thoughts, stress, breaks (hourly; observe after flush) |
| 83 | justice_observe | `crate::justice::observe` | deeds seen, deference given (C77) |
| 84 | feuds_observe | `crate::feuds::observe` | feuds passed on, kept alive, ended (#404) |
| 85 | feel_observe | `feel::observe` | events felt by those they touch |
| 86 | fears_observe | `crate::fears::observe` | a fear of the ice in who saw or survived a fall (OST-350) |
| 87 | beliefs_observe | `beliefs::observe` | talk spreads beliefs, outcomes confirm or shake them |
| 88 | learn_observe | `learn::observe` | watching a technique work teaches it |
| 89 | hardship_observe | `moving::observe` | moving camp, and the end of a community (C60) |
| 90 | storyteller_observe | `crate::storyteller::observe` | untimely deaths feed the next day's tension (OST-112) |
| 91 | tiers_observe | `crate::tiers::observe` | a harder stone first cut (#274) |
| 92 | omens_observe | `crate::omens::observe` | great events read as signs (#297) |
| 93 | faith_observe | `crate::faith::observe` | the deity read aloud, heeded or scoffed at (#297) |
| 94 | fate_observe | `crate::fate::observe` | the dead tallied by cause (#353) |
| 95 | social_observe | `crate::social::observe` | gossip, favours, making up (#295) |
| 96 | nemesis_observe | `crate::nemesis::observe` | a rival who fell (nemesis.rs) |
| 97 | aquifer_observe | `crate::aquifer::observe` | a cut into wet rock lets the water in (#272) |
| 98 | known_observe | `crate::known::observe` | the peoples beyond, as the valley has seen them (#349) |
| 99 | ties_observe | `crate::ties::observe` | a split leaves some torn (#348) |
| 100 | delving_observe | `crate::delving::observe` | the deep reached, a cavern looked into, a breach answered (#405) |

<!-- END GENERATED: pipeline -->

Determinism (D7): purpose-tagged ChaCha8 random streams, no HashMap iteration in the
simulation (clippy `disallowed_types`), fixed system order, no wall clock. Same seed, same
choices, same ticks give the same digest on every machine.

### Bug, or losing is fun

From docs/history/TEST-SETS.md and docs/design-organic.md. Ostrog is allowed to go badly.

Not bugs (do not file):

- people dying of hunger, cold, fire, infection, fever, a fall, a wolf or old age;
- a settlement shrinking or collapsing;
- nobody fighting a fire because nobody there knows how, or everyone asleep when it starts;
- nobody tending the hurt when nobody knows a poultice or there are none;
- a caravan that never comes back; a missing survivor found dead, or never found;
- strangers turned away under a closed welcome or a thin larder.

Bugs (file them):

- a death or collapse whose cause you cannot see in History or the inspect panel;
- everyone in range rushing a fire regardless of what they know (an order nobody chose);
- a crash, a hang, or a frame that stops updating;
- a person stuck in one activity for hours (`STUCK` lines in `ostrog run`), or a stall in `ostrog soak`;
- ledger drift (`ledger drift [...]` not empty), a digest that differs between two identical runs;
- a save that fails `ostrog verify`, or loads with different people, pasts or beliefs;
- a feed or History line showing `#123` or `community 3` instead of a name, or a line that no
  table in section 3 accounts for;
- `missing_assets [...]` not empty in the client log, `UNKNOWN_FLAG` for a flag this README
  documents, `MISMATCH` in the name-array table;
- anything drawn on the wrong layer (people under trees they stand in front of, shadows over
  people, the HUD under the colour grade);
- clicks, pops at loop seams, or anything painfully loud.

How to report: docs/history/TEST-SETS.md (one GitHub issue per finding, label `test-agent-test`,
commit and tag, machine, exact command, expected, actual, screenshot or log).

## 6. Roadmap

Consult the [current backlog](BACKLOG.md), [quality goals](NORTH-STAR.md) and
[release criteria](DEFINITION_OF_DONE.md). The [older roadmap](history/ROADMAP.md)
records earlier milestones. Use a commit hash and the actual configuration when
reporting a result on `main`.

## 7. Deeper documents

- [Complete documentation index](README.md)
- [Decision record](DECISIONS.md) and [design principles](design-rules.md)
- [Fix history](history/FIXLOG.md) and [iteration log](history/ITERATION_LOG.md)
- [Assets and provenance](ASSETS.md)
- [Simulation map](../crates/hf-sim/README.md) and [client map](../godot/README.md)
