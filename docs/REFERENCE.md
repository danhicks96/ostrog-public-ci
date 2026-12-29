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
| BecameTheirOwn | became_their_own | Major | {agent} was held at {site} so long that they became one of its own. |
| MarriedIn | married_in | Major | {agent} was held at {site} so long that they married one of its people. |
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
| StructureKind (structures.rs) | Bed, Table, Chair, Stool, Chest, Shelf, Hearth, Workbench, Loom, Anvil, CookingPot, Barrel, Crate, Well, FencePost, Lamp, Stockpile, CarpenterBench, Smelter, Furnace, Kiln, Grave, Support, PortalStone, WardStone, Tent, Nest, Shrine, LeanTo, BarkShelter, Campfire |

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

<details><summary>4868 strings (click to open)</summary>

| file | string |
|---|---|
| accounts.rs | old age |
| accounts.rs | starv |
| accounts.rs | thirst |
| accounts.rs | froze |
| accounts.rs | cold |
| accounts.rs | poison |
| accounts.rs | fever |
| accounts.rs | sick |
| accounts.rs | fester |
| accounts.rs | bled |
| accounts.rs | wound |
| accounts.rs | killed by |
| accounts.rs | torn |
| accounts.rs | beast |
| accounts.rs | drown |
| accounts.rs | fallen rock |
| accounts.rs | fell |
| accounts.rs | lost |
| accounts.rs | {who} died of a sickness |
| accounts.rs | {who} died of something they ate |
| accounts.rs | {who} starved |
| accounts.rs | {who} died of thirst |
| accounts.rs | {who} froze |
| accounts.rs | {who} died of their wounds |
| accounts.rs | a beast killed {who} |
| accounts.rs | {who} fell to their death |
| accounts.rs | {who} drowned |
| accounts.rs | the rock came down on {who} |
| accounts.rs | {who} was lost |
| accounts.rs | {who} died old |
| accounts.rs | {who} died: {c} |
| accounts.rs | {who} was cursed |
| accounts.rs | someone killed {who} |
| accounts.rs | something took {who} |
| accounts.rs | {who} was put in the ground here, nobody can say how |
| accounts.rs | who gathered the region's food |
| accounts.rs | who tended the fields |
| accounts.rs | who fed the table |
| accounts.rs | who raised the walls |
| accounts.rs | who dug the stone |
| accounts.rs | who made things last |
| accounts.rs | who kept the people together |
| accounts.rs | who carried the load |
| accounts.rs | who minded the animals |
| accounts.rs | someone |
| accounts.rs | accounts.on_talk |
| accounts.rs | accounts.on_talk.2 |
| accounts.rs | {}, {phrase} |
| accounts.rs | accounts.unsettled |
| accounts.rs | spoke with {} of whether {name} lives |
| accounts.rs | one still hopes and one has given up, and it drew them closer |
| accounts.rs | one still hopes and one has given up, and it left a sore place |
| accounts.rs | someone |
| accounts.rs | someone |
| accounts.rs | saw it |
| accounts.rs | told by {} |
| accounts.rs | told |
| accounts.rs | read from a grave |
| accounts.rs | {} ({how}) |
| accounts.rs | dug the grave |
| accounts.rs | saw the burial |
| accounts.rs | read the marker |
| accounts.rs | told by {}; first known by one who {first} |
| accounts.rs | {} lies at {} ({how}) |
| accounts.rs | The grave of {who}, day {}. The record: {cause}. |
| accounts.rs | someone |
| accounts.rs | {} and {} more |
| accounts.rs |  Said: {words} ({by}). |
| agents.rs | crate::mind::leisure::Leisure::is_default |
| agents.rs | crate::experience::Experience::is_empty |
| agents.rs | crate::cooperation::Cooperation::is_empty |
| agents.rs | crate::mind::night_drift::NightDrift::is_default |
| agents.rs | fur |
| agents.rs | feathers |
| agents.rs | scales |
| aims.rs | own_bed |
| aims.rs | win |
| aims.rs | get_even |
| aims.rs | make_fine |
| aims.rs | secure_food |
| aims.rs | belong |
| aims.rs | care_for |
| aims.rs | reconcile |
| aims.rs | train |
| aims.rs | master |
| aims.rs | finish |
| aims.rs | understand |
| aims.rs | near_family |
| aims.rs | household |
| aims.rs | gathering_place |
| aims.rs | revisit |
| aims.rs | carve |
| aims.rs | earn_role |
| aims.rs | active |
| aims.rs | met |
| aims.rs | expired |
| aims.rs | {} nights on the ground |
| aims.rs | aims.form |
| aims.rs | a wrong they have not forgiven |
| aims.rs | aims.form.2 |
| aims.rs | they think the world of them |
| aims.rs | aims.form.3 |
| aims.rs | they are good at it |
| aims.rs | they saw that their child needed care |
| aims.rs | they agreed to teach a lesson |
| aims.rs | less than a day of food in store |
| aims.rs | they had fallen out with someone familiar |
| aims.rs | they were lonely |
| aims.rs | they had seen a piece of unfamiliar craft |
| aims.rs | unfinished work nearby had stood for a day |
| aims.rs | practice had given them a grounding in the work |
| aims.rs | they wanted to sleep near their partner |
| aims.rs | they wanted their own place under a roof |
| aims.rs | there was no hearth at home to gather round |
| aims.rs | a wall was waiting to be carved |
| aims.rs | they had begun to contribute regularly |
| aims.rs | they remembered the camp they left |
| aims.rs | someone |
| aims.rs | a bed of their own |
| aims.rs | to win {} |
| aims.rs | to get even with {} |
| aims.rs | to make something fine ({s:?}) |
| aims.rs | two days of food in store |
| aims.rs | to make a friend |
| aims.rs | to look after {} |
| aims.rs | to make peace with {} |
| aims.rs | to pass on a craft |
| aims.rs | to become proficient in {s:?} |
| aims.rs | to finish work #{} |
| aims.rs | studying the {} |
| aims.rs | studying an unfamiliar object |
| aims.rs | a sleeping place near family at {at} |
| aims.rs | a place of their own under a roof |
| aims.rs | a hearth where people can gather |
| aims.rs | to revisit their former camp at {at} |
| aims.rs | to carve something beautiful |
| aims.rs | to earn a role in the community |
| aquifer.rs | left a cut alone |
| aquifer.rs | the stone was damp, with water close behind it |
| archives.rs | bound book |
| archives.rs | clay tablet |
| archives.rs | memory crystal |
| archives.rs | machine archive |
| archives.rs | {} on {} · {} |
| archives.rs | {} successful trials in {} attempts. {} |
| archives.rs | Several steps are missing. |
| archives.rs | The notes assume prior training. |
| archives.rs | The steps are carefully illustrated. |
| archives.rs | archive |
| archives.rs | {origin}. {} |
| archives.rs | a failed crossing |
| archives.rs | infrastructure exhausted its resources |
| archives.rs | a succession of failed harvests |
| archives.rs | earthquake |
| archives.rs | From the archives of {} |
| archives.rs | the settlement |
| archives.rs | {} of {site} |
| archives.rs | paused at a warning seal |
| archives.rs | the crystal answered from within |
| archives.rs | The Echo of {} |
| archives.rs | released {name} |
| archives.rs | finished deciphering a sealed crystal without understanding the crossing |
| archives.rs | tablet |
| archives.rs | Recorded from personal practice |
| archives.rs | inscribed {} |
| archives.rs | wanted to preserve {} successful trials |
| archives.rs | [b]Earlier ages[/b]   ·   {} years   ·   {} recorded works /  /  |
| archives.rs | work: |
| archives.rs | [b]{}[/b] / {} / {} |
| archives.rs | {} · {} years before arrival |
| archives.rs | Written since arrival |
| archives.rs | Based on [url=work:{k}]{}[/url] |
| archives.rs | The seal is open. |
| archives.rs | The author left a warning seal. |
| archives.rs | The observer can read this history. Inhabitants must find and study each surviving copy. /  / [b]Local collection[/b] /  |
| archives.rs | survives |
| archives.rs | lost |
| archives.rs | [url=work:{k}]{}[/url] · {state} |
| archives.rs |  / [b]Earlier societies[/b]   ·   years before arrival /  |
| archives.rs | archives: |
| archives.rs | {year} · {cause} |
| archives.rs | survived into the annual record |
| archives.rs | [b]{}[/b] · region {} · {} to {end} / Science {} · Arcana {} · {} setbacks |
| archives.rs | [url=archives:{}]More societies[/url] |
| arcs.rs | strangers camped near |
| arcs.rs | fever in the houses |
| arcs.rs | a hard cold |
| arcs.rs | hunger |
| arcs.rs | fire |
| arcs.rs | people hurt |
| arcs.rs | strangers |
| arcs.rs | fever |
| arcs.rs | cold |
| arcs.rs | hunger |
| arcs.rs | fire |
| arcs.rs | wounds |
| arcs.rs | the strangers took from the stores |
| arcs.rs | the sick cannot work |
| arcs.rs | nothing grows in the cold |
| arcs.rs | people are weak from hunger |
| arcs.rs | the cold gets into everyone |
| arcs.rs | wounds went bad |
| arcs.rs | there has been fighting |
| arcs.rs | the fire caught people |
| arcs.rs | Hard times, day {days}: {}. |
| body.rs | skin |
| body.rs | to the muscle |
| body.rs | to the bone |
| body.rs | deep inside |
| body.rs | dressed |
| body.rs | stitched |
| body.rs | splinted |
| body.rs | salved |
| body.rs | a wound gone bad |
| body.rs | the winter cough |
| body.rs | a fever |
| body.rs | the flux |
| body.rs | the wasting |
| body.rs | beast fever |
| body.rs | a poisoning |
| body.rs | scattered |
| body.rs | broken up |
| body.rs | cut to pieces |
| body.rs | {} of its {} left |
| body.rs | {}% of its mass |
| body.rs | {} of {} segments |
| body.rs | , infected |
| body.rs | blood {}% |
| body.rs | {} set crooked |
| body.rs | {} lost |
| body.rs | {} replaced by {what} |
| body.rs | {} scar{} |
| body.rs | s |
| body.rs | sound |
| building.rs | lean-to struck |
| building.rs | with nothing left to hold it |
| building.rs | under the weight of the snow |
| building.rs | building.step_roofs |
| building.rs | when the roof came down |
| building.rs | roof fell |
| building.rs | upper floor fell |
| building.rs | when the upper room came down |
| building.rs | when its lower support gave way |
| building.rs | stone |
| building.rs | timber |
| building.rs | An |
| building.rs | {a} {built} house |
| building.rs | {a} {built} house with thatch |
| building.rs | {a} {built} house with shingles |
| building.rs | {kind} going up: walls {walls} of {edges}. |
| building.rs | {kind}: walls up, roof {} of {}. |
| building.rs | {kind}, roofed. Snow on it {:.0} hours; its weakest part bears about {:.0}. |
| building.rs | {kind}, roofed. |
| cascade.rs | {n} {} |
| cascade.rs |  and  |
| cascade.rs | drenched |
| cascade.rs | roof |
| cascade.rs | spoiled by the rain |
| cascade.rs | cascade.bite |
| cascade.rs | bitten by vermin |
| channels.rs | the water runs {n} paces to the field |
| channels.rs | the way was built over before the ditch was cut |
| channels.rs | finished the channel |
| channels.rs | gave up on the channel |
| check.rs | points |
| check.rs | f32 |
| check.rs | f64 |
| check.rs | gen_bool |
| check.rs | t |
| check.rs | check |
| check.rs | tick |
| check.rs | site |
| check.rs | agent |
| check.rs | mode |
| check.rs | difficulty |
| check.rs | modifiers |
| check.rs | roll |
| check.rs | raw_u64 |
| check.rs | passed |
| check.rs | margin |
| conditions.rs | unrested |
| conditions.rs | the Beast-hunger |
| conditions.rs | the Thirst |
| conditions.rs | the Stone-sleep |
| conditions.rs | the true-dream |
| conditions.rs | their death is carved, and remembered |
| conditions.rs | {} gave them their rite |
| conditions.rs | stone-sleep |
| conditions.rs | the stone that was {name} |
| conditions.rs | {name}, who touched the underworld's rock in {} |
| conditions.rs | turned to stone, since they touched the underworld's rock in {} |
| conditions.rs | for eating of their own dead, which their people hold abhorrent, by {d}'s will |
| conditions.rs | burned by the sun |
| conditions.rs | torn apart in the night |
| conditions.rs | they were gone on the night of the full moon |
| conditions.rs | a sleeper woke weak, with two small wounds |
| conditions.rs | conditions.marked |
| conditions.rs | for sleeping within the thin place's reach |
| conditions.rs | {} walking, unrested |
| conditions.rs | the stone that should not be |
| conditions.rs | they cry out in their sleep of things no one told them |
| conditions.rs | bitten in the night |
| conditions.rs | conditions.bite |
| cooperation.rs | occupied elsewhere |
| cooperation.rs | more pressing needs |
| cooperation.rs | another promise to keep |
| cooperation.rs | the cost outweighed the benefit |
| cooperation.rs | did not trust the other person |
| cooperation.rs | unwilling to study together |
| cooperation.rs | conversation unavailable |
| cooperation.rs | conversation interrupted |
| cooperation.rs | conversation declined |
| cooperation.rs | promised to teach {} to {name} |
| cooperation.rs | the only local practitioner of a craft in use |
| cooperation.rs | agreed to a lesson together |
| cooperation.rs | taught by {} |
| cooperation.rs | watching it as a child |
| cooperation.rs | an earlier lesson |
| cooperation.rs | {} passed {} on to {} after {source}. |
| cooperation.rs | apologised to {} |
| cooperation.rs | regretted quarrelling after seeing {} was {} |
| cooperation.rs | introduced {} to {} |
| cooperation.rs | learned {} from {} |
| cooperation.rs | promised to bring food to {} |
| cooperation.rs | asked for help and remembered a place to gather |
| cooperation.rs | someone |
| cooperation.rs | Promised {other} a lesson in {} |
| cooperation.rs | {other} promised a lesson in {} |
| cooperation.rs | Promised to bring food to {other} |
| cooperation.rs | {other} promised to bring food |
| cooperation.rs | {action} · due day {} |
| cooperation.rs | missed encounter |
| cooperation.rs | Waiting {delay} min before approaching {} again ({reason}) |
| cooperation.rs | a lesson in {} |
| cooperation.rs | food |
| cooperation.rs | Remembers {} for {help} on day {} · inclined to help in return |
| cooperation.rs | Declined {other}’s request ({}) |
| cooperation.rs | {other} declined ({}) |
| cooperation.rs | Taught {} to {other} |
| cooperation.rs | Learned {} from {other} |
| cooperation.rs | Lesson with {other} in {} lapsed |
| cooperation.rs | Food arrangement with {other} ended |
| cooperation.rs | Lesson with {other} in {} no longer needed |
| cooperation.rs | Food arrangement with {other} no longer needed |
| cooperation.rs | {other} accepted an apology |
| cooperation.rs | {other} declined an apology |
| cooperation.rs | Accepted an apology from {other} |
| cooperation.rs | Declined an apology from {other} |
| cooperation.rs | Introduced {other} to {} for {} |
| cooperation.rs | Met {other} through {} for {} |
| cooperation.rs | Lent record {} to {other} and got it back |
| cooperation.rs | Studied and returned record {} to {other} |
| cooperation.rs | Shared food with {other} |
| cooperation.rs | Received food from {other} |
| cooperation.rs | Day {} · {what} |
| creatures.rs | snared |
| creatures.rs | the White Hart |
| creatures.rs | trophy |
| creatures.rs | the White Hart's hide |
| creatures.rs | {name}'s pelt |
| creatures.rs | taken from the White Hart, brought down by {hname} |
| creatures.rs | taken from {name}, who had hurt {hurt} {}, by {hname} |
| creatures.rs | person |
| creatures.rs | people |
| creatures.rs | taken from {name} by {hname} |
| creatures.rs | eaten by a beast in the stores |
| crossing.rs | followed a lead about the missing |
| crossing.rs | someone had been seen that way |
| crossing.rs | went looking for the others |
| crossing.rs | there was still no answer for {left} of the missing |
| crossing.rs | The Missing Seven  ·  {answered} of {} accounted for |
| crossing.rs |   ·  {} is searching |
| crossing.rs |  / [b]{}[/b] / Ten stepped through together. Only three arrived at the stone. /  |
| crossing.rs | All three learned what became of the seven. Their lives in the region continue. /  |
| crossing.rs | a companion |
| crossing.rs | died |
| crossing.rs | away |
| crossing.rs | knows all seven accounts |
| crossing.rs | searching |
| crossing.rs | still seeking answers |
| crossing.rs |  / [b]{}[/b]  ·  {state}  ·  {} accounts |
| crossing.rs | Search walks begun  ·  {} |
| crossing.rs | was seen alive |
| crossing.rs | had died |
| crossing.rs | firsthand |
| crossing.rs | from {} on day {learned} |
| crossing.rs | from {} on day {learned}, first seen by {} |
| crossing.rs | {} {fate}  ·  day {day}  ·  {source} |
| crossing.rs | Unverified leads  ·  {leads} |
| culture.rs | oak |
| culture.rs | birch |
| culture.rs | pine |
| culture.rs | fungus wood |
| culture.rs | timber |
| debuglog.rs | t |
| debuglog.rs | header |
| debuglog.rs | format |
| debuglog.rs | seed |
| debuglog.rs | commit |
| debuglog.rs | game_version |
| debuglog.rs | world |
| debuglog.rs | region |
| debuglog.rs | history_years |
| debuglog.rs | realm_years |
| debuglog.rs | start_tick |
| debuglog.rs | decision_policy |
| debuglog.rs | settings |
| debuglog.rs | command_line |
| debuglog.rs | capture |
| debuglog.rs | decision |
| debuglog.rs | path |
| debuglog.rs | plan_failure |
| debuglog.rs | abandonment |
| debuglog.rs | work |
| debuglog.rs | check |
| debuglog.rs | day |
| debuglog.rs | replay_verified |
| debuglog.rs |  /  |
| debuglog.rs | no eligible choice |
| debuglog.rs | selected a close alternative |
| debuglog.rs | highest score among the available options |
| debuglog.rs | goal |
| debuglog.rs | score |
| debuglog.rs | available |
| debuglog.rs | evidence |
| debuglog.rs | t |
| debuglog.rs | decide |
| debuglog.rs | tick |
| debuglog.rs | agent |
| debuglog.rs | chose |
| debuglog.rs | why |
| debuglog.rs | margin |
| debuglog.rs | options |
| debuglog.rs | t |
| debuglog.rs | work |
| debuglog.rs | tick |
| debuglog.rs | agent |
| debuglog.rs | order |
| debuglog.rs | state |
| debuglog.rs | reason |
| debuglog.rs | t |
| debuglog.rs | path_attempt |
| debuglog.rs | tick |
| debuglog.rs | agent |
| debuglog.rs | from |
| debuglog.rs | to |
| debuglog.rs | outcome |
| debuglog.rs | t |
| debuglog.rs | abandoned |
| debuglog.rs | tick |
| debuglog.rs | agent |
| debuglog.rs | activity |
| debuglog.rs | reason |
| debuglog.rs | {goal}/{reason} |
| debuglog.rs | t |
| debuglog.rs | plan_failed |
| debuglog.rs | tick |
| debuglog.rs | agent |
| debuglog.rs | goal |
| debuglog.rs | reason |
| debuglog.rs | t |
| debuglog.rs | day |
| debuglog.rs | day |
| debuglog.rs | tick |
| debuglog.rs | people |
| debuglog.rs | plans_made |
| debuglog.rs | plans_failed |
| debuglog.rs | plans_abandoned |
| debuglog.rs | need_crossings |
| debuglog.rs | starving |
| debuglog.rs | parched |
| debuglog.rs | exhausted |
| debuglog.rs | failed_by_reason |
| debuglog.rs | abandoned_by_reason |
| deep.rs | the year the portal opened |
| deep.rs | the year before the portal |
| deep.rs | {n} years before the portal |
| deep.rs | Ash |
| deep.rs | Old |
| deep.rs | Low |
| deep.rs | High |
| deep.rs | Wether |
| deep.rs | Barrow |
| deep.rs | Mill |
| deep.rs | Cold |
| deep.rs | Whin |
| deep.rs | Hob |
| deep.rs | Bram |
| deep.rs | Sedge |
| deep.rs | ton |
| deep.rs | ley |
| deep.rs | by |
| deep.rs | thorpe |
| deep.rs | stow |
| deep.rs | worth |
| deep.rs | hythe |
| deep.rs | combe |
| deep.rs | wick |
| deep.rs | field |
| deep.rs | smith |
| deep.rs | carpenter |
| deep.rs | weaver |
| deep.rs | herb-wife |
| deep.rs | potter |
| deep.rs | valley person |
| deep.rs | valley hamlet |
| deep.rs | smith |
| deep.rs | carpenter |
| deep.rs | potter |
| deep.rs | weaver |
| deep.rs | {an} and {bn} |
| deep.rs | famine |
| deep.rs | A famine winter at {name}. |
| deep.rs | fever |
| deep.rs | Fever went through {name}. |
| deep.rs | fire |
| deep.rs | {name} burned. |
| deep.rs | raid |
| deep.rs | Hungry people from {n} raided {name}. |
| deep.rs | famine |
| deep.rs | fever |
| deep.rs | fire |
| deep.rs | famine |
| deep.rs | fire |
| deep.rs | fever |
| deep.rs | old age |
| deep.rs | famine |
| deep.rs | fever |
| deep.rs | fire |
| deep.rs | famine |
| deep.rs | hunger |
| deep.rs | fever |
| deep.rs | fever |
| deep.rs | fire |
| deep.rs | the fire |
| deep.rs | the raid |
| deep.rs | smith |
| deep.rs | carpenter |
| deep.rs | potter |
| deep.rs | weaver |
| deep.rs | herb-wife |
| deep.rs | fire |
| deep.rs | the last of them went to {n} |
| deep.rs | it was not rebuilt after the fire |
| deep.rs | famine |
| deep.rs | it emptied in the famine |
| deep.rs | fever |
| deep.rs | the fever left too few to keep it |
| deep.rs | the young left and the old died |
| deep.rs | the last of them went to {n} |
| deep.rs | the young left and the old died |
| deep.rs | the raid |
| deep.rs | smith |
| deep.rs | carpenter |
| deep.rs | weaver |
| deep.rs | history |
| deep.rs | {}, the {} of {} |
| deep.rs | someone of {} |
| deep.rs | left at {} when {} ({}) |
| deep.rs | history |
| deep.rs | {}, the {} of {} |
| deep.rs | left at {} when {} ({}) |
| deep.rs | {}, the {c} of {} |
| deep.rs | {} of {} |
| deep.rs | old age |
| deep.rs | who died old |
| deep.rs | who died of {c} |
| deep.rs | The grave of {who}, {how}, {}. |
| deep.rs | The well the people of {} dug, {}. |
| deep.rs |  They built on the older ruins of {}. |
| deep.rs | The ruins of {}: founded {}; {} {}.{before} |
| deity.rs | plenty |
| deity.rs | a hard stretch |
| deity.rs | a killing |
| deity.rs | a long quiet |
| deity.rs | hunger |
| deity.rs | full stores |
| deity.rs | the harvest |
| deity.rs | the cold |
| deity.rs | dry storms |
| deity.rs | sickness |
| deity.rs | the herds |
| deity.rs | the wolves |
| deity.rs | Aun |
| deity.rs | who keeps the balance |
| deity.rs | Hask |
| deity.rs | who tests the strong |
| deity.rs | Mirre |
| deity.rs | who is amused |
| deity.rs | Notices a place grown fat, or one stuck in a long hard stretch, and leans its harvest the other way. Valleys under Aun even out over the years. |
| deity.rs | Notices whoever is doing well, a place well peopled or long untroubled, and answers with dry storms and fever. The strong are tested; the broken are let be. |
| deity.rs | Notices a place where nothing has happened for too long, and leans on whatever would be interesting, kind or cruel. |
| deity.rs | old age |
| deity.rs | starvation |
| deity.rs | thirst |
| deity.rs | poisoning |
| deity.rs | froze |
| deity.rs | fever |
| deity.rs | drowned |
| deity.rs | for the killing of {dead}, by {}'s will |
| deity.rs | the region |
| deity.rs | a far place |
| delving.rs | iron and copper for the smelter |
| delving.rs | tin to make bronze |
| delving.rs | silver or gold to set a gem in |
| delving.rs | harder stone for their walls |
| delving.rs | the gems and gold of the deep |
| delving.rs | water |
| development.rs | Strength |
| development.rs | Dexterity |
| development.rs | Reasoning |
| development.rs | {name} after {s:?} practice ({price} SP) |
| development.rs | Life level {}.{} · {}/{} XP to next point · {} SP saved |
| development.rs |  / Last investment · {} |
| development.rs |  / {name} +{:.2} · {:.0}% conditioning |
| development.rs |  / {s:?} +{:.1} · {:.0}% readiness |
| duties.rs | {} ({} hours lately) |
| duties.rs | building |
| duties.rs | farming |
| duties.rs | cooking |
| duties.rs | mining |
| duties.rs | hauling |
| duties.rs | tending the hurt |
| duties.rs | foraging |
| ecology.rs | starved, the grazing gone |
| ecology.rs | starved, the game gone |
| ecology.rs | ecology.starves |
| ecology.rs | ecology.clearing |
| ecology.rs | ecology.predator_arrives |
| economy.rs | +{cause} |
| economy.rs | -{cause} |
| engine.rs | steady |
| engine.rs | aun |
| engine.rs | relentless |
| engine.rs | hask |
| engine.rs | whimsical |
| engine.rs | mirre |
| engine.rs | no deity {other:?}: choose Aun (steady), Hask (relentless) or Mirre (whimsical) |
| engrave.rs | the way of {}, as {} did it |
| engrave.rs | Carved by {} in {when}: {} |
| expedition.rs | Greywater |
| expedition.rs | Tollmoor |
| expedition.rs | Hollin's Rest |
| expedition.rs | Brackenford |
| expedition.rs | Saltmere |
| expedition.rs | Oldstone |
| expedition.rs | Fennwick |
| expedition.rs | Thornhallow |
| expedition.rs | Redcroft |
| expedition.rs | Mirewell |
| expedition.rs | forest |
| expedition.rs | the forest |
| expedition.rs | lake |
| expedition.rs | the lake |
| expedition.rs | robbed on the road |
| expedition.rs | waylaid |
| expedition.rs | a fall on bad ground |
| expedition.rs | lost the way in fog |
| expedition.rs | was lost on the road |
| expedition.rs | found wild berries |
| expedition.rs | gathered |
| expedition.rs | found the road again |
| expedition.rs | nothing more was heard |
| experience.rs | could not reach |
| experience.rs | found no food at |
| experience.rs | could not drink at |
| experience.rs | gathered food at |
| experience.rs | drank at |
| experience.rs | finished work at |
| experience.rs | mistook a plant for food at |
| experience.rs | Day {} · {} {} ({} consecutive) |
| experience.rs | Day {} · {:?} near {} on {} separate days{} |
| experience.rs |  or more |
| experience.rs | water |
| experience.rs | food |
| experience.rs | someone |
| experience.rs | Day {} · used {by}’s advice about {what} |
| experience.rs | leave the cry alone |
| experience.rs | check the report |
| experience.rs | look toward the cry out of curiosity |
| experience.rs | check whether someone needs help |
| faith.rs | has seen our hard days and is easing them |
| faith.rs | thinks we have more than our share |
| faith.rs | has turned cold to us for the killing |
| faith.rs | has seen how well we do and means to test us |
| faith.rs | has let us be, now that we are low |
| faith.rs | has cursed the killing and those who allow it |
| faith.rs | is playing with us, and kindly this time |
| faith.rs | is bored with us and means to stir things |
| faith.rs | is pleased with us |
| faith.rs | is displeased with us |
| faith.rs | {name} {s} |
| families.rs | screeling |
| families.rs | clan |
| families.rs | band |
| families.rs | Infant · dependent on care |
| families.rs | Child · learns by watching |
| families.rs | Older child · learning through practice |
| families.rs | Incubating a clutch |
| families.rs | Pregnant |
| families.rs | Expecting family |
| families.rs |  / {state} · due in {} days |
| families.rs |  / {} |
| fate.rs | thriving |
| fate.rs | struggling |
| fate.rs | failing |
| fate.rs | collapsed |
| fate.rs | ed |
| fate.rs | froze |
| fate.rs | fell |
| fate.rs | slipped |
| fate.rs | {n} {c} |
| fate.rs | {n} of {c} |
| fate.rs | {n} left of {} |
| fate.rs | {n} left of {} |
| fate.rs | almost nothing left to eat |
| fate.rs | little in store |
| fate.rs | fed and holding |
| fate.rs | #last |
| fate.rs | #last |
| feuds.rs | to make amends |
| feuds.rs | a reckoning: each side has made amends to the other |
| feuds.rs | feuds.judged |
| feuds.rs | settled by the judgement of |
| feuds.rs | a marriage between the two families |
| feuds.rs | nobody of one side is left in the region |
| feuds.rs | five years without a new grievance, and let go |
| fish.rs | drowned through the ice |
| fish.rs | fish |
| flight_recorder.rs | survey.jsonl |
| flight_recorder.rs | {v} /  |
| flight_recorder.rs | summary budget exhausted |
| flight_recorder.rs | t |
| flight_recorder.rs | evicted |
| flight_recorder.rs | from_tick |
| flight_recorder.rs | through_tick |
| flight_recorder.rs | trace-{:010}.jsonl |
| flight_recorder.rs | t |
| flight_recorder.rs | trace_incomplete |
| flight_recorder.rs | from_tick |
| flight_recorder.rs | t |
| flight_recorder.rs | header |
| flight_recorder.rs | day |
| flight_recorder.rs | seq |
| flight_recorder.rs | {value} /  |
| flight_recorder.rs | trace record exceeds segment budget |
| flight_recorder.rs | t |
| flight_recorder.rs | closed |
| flight_recorder.rs | last_observed_tick |
| flight_recorder.rs | raw_incomplete_from |
| flight_recorder.rs | raw_retained_first_seq |
| flight_recorder.rs | raw_next_seq |
| floods.rs | the stream |
| floods.rs | the lake |
| floods.rs | the pond |
| floods.rs | fresh |
| floods.rs | salt |
| floods.rs | brackish |
| floods.rs | carried off by the flood |
| heresy.rs | lost the one who led them |
| heresy.rs | took the keeping |
| heresy.rs | came back to the keeper |
| heresy.rs | they held the signs apart from the keeper |
| initiative.rs | short of planks, with a dressed block to hand |
| initiative.rs | short of blocks, with timber to hand |
| initiative.rs | short of floorboards, with stone to hand |
| initiative.rs | short of paving blocks, with a plank to hand |
| initiative.rs | no thatch to finish the roof, but enough planks for shingles |
| initiative.rs | after repeated setbacks left the project waiting for supplies |
| initiative.rs | because carpentry was needed and no free bench was known |
| initiative.rs | still damp after sleeping rough, to have cover ready for another night |
| initiative.rs | to strip bark from spare poles for a roof with no hides to hand |
| initiative.rs | to get out of the rain with no dry place in sight |
| initiative.rs | after wanting a sleeping place of their own |
| initiative.rs | after sleeping rough with only enough hides for a tent |
| initiative.rs | after seeing what the building site still lacked |
| initiative.rs | to practice making a fine piece |
| initiative.rs | to give the community a place to gather |
| initiative.rs | after noticing food going off here |
| initiative.rs | changed the materials for the {} |
| initiative.rs | proposed work on {} |
| intent.rs |  · {name} |
| intent.rs |  #{id} |
| intent.rs | {text} at {} |
| intent.rs | {} · estimated {} min · risk {:.0}% |
| intent.rs | Pursuing {} |
| intent.rs | Put aside · {} · {} setbacks |
| intent.rs | Day {} {:02}:{:02} · {:?} · {} |
| items.rs | log |
| items.rs | berry |
| items.rs | root |
| items.rs | meal |
| items.rs | tool |
| items.rs | hide |
| items.rs | plank |
| items.rs | copper bar |
| items.rs | iron bar |
| items.rs | poultice |
| items.rs | saw |
| items.rs | hammer |
| items.rs | sledgehammer |
| items.rs | chisel |
| items.rs | needle |
| items.rs | bucket |
| items.rs | torch |
| items.rs | record |
| items.rs | rough gem |
| items.rs | bar |
| items.rs | weapon |
| items.rs | pot |
| items.rs | ring |
| items.rs | figure |
| items.rs | door |
| items.rs | bed frame |
| items.rs | table |
| items.rs | stool |
| items.rs | chest |
| items.rs | {mat}s |
| items.rs | {mat} blocks |
| items.rs | {mat}s |
| items.rs | {mat} spears |
| items.rs | {mat} armour |
| items.rs | glass bottles |
| items.rs | {mat} pots |
| items.rs | {mat} rings |
| items.rs | {mat} figures |
| items.rs | {mat} leather |
| items.rs | meals of stew |
| items.rs | meals of mashed roots |
| items.rs | meals of porridge |
| items.rs | meals of berry cake |
| items.rs | {mat} {} |
| items.rs | Lying here: {} |
| journeys.rs | to see it for themselves |
| journeys.rs | to trade a little |
| journeys.rs | to ask after the ones still missing |
| journeys.rs | journeys.step |
| journeys.rs | to be alone a while, {} |
| journeys.rs | journeys.step.2 |
| journeys.rs | after {n} died |
| journeys.rs | after a death |
| journeys.rs | after quarrelling with {n} |
| journeys.rs | after a quarrel |
| journeys.rs | after breaking down |
| journeys.rs | worn down |
| justice.rs | in feeding and housing them |
| justice.rs | in keeping them safe |
| justice.rs | in the rites and the unseen |
| justice.rs | in settling what is between people |
| justice.rs | fight |
| justice.rs | justice.offence |
| justice.rs | justice.offence.2 |
| justice.rs | missing food |
| justice.rs | let the deep's people up |
| justice.rs | setting a fire |
| justice.rs | a killing |
| justice.rs | maiming |
| justice.rs | fight |
| justice.rs | exiled |
| justice.rs | pardoned |
| justice.rs | to make amends |
| justice.rs | {verdict} (did not come) |
| justice.rs | to make amends |
| justice.rs | exiled |
| justice.rs | pardoned |
| justice.rs | exiled |
| justice.rs | the wilds |
| left_sites.rs | left at {site_name} |
| left_sites.rs | wall of the old camp |
| left_sites.rs | their own fear |
| left_sites.rs | the graves there |
| left_sites.rs | the burned timbers |
| left_sites.rs | the {dir} |
| left_sites.rs | a worn path leading out |
| left_sites.rs | nothing left to read |
| left_sites.rs | food |
| left_sites.rs | took {take} {label} for the road |
| left_sites.rs | the stores were theirs to carry |
| legend.rs | {:?} of year {} |
| legend.rs | iron tool |
| legend.rs | copper tool |
| legend.rs | bronze tool |
| legend.rs | stone tool |
| legend.rs | tool |
| legend.rs | sledgehammer |
| legend.rs | {} spear |
| legend.rs | {} ring |
| legend.rs | carved figure |
| legend.rs | {name} figure |
| legend.rs | bronze scale coat |
| legend.rs | coat of {} mail |
| legend.rs | clothes |
| legend.rs | iron |
| legend.rs | copper |
| legend.rs | bronze |
| legend.rs | tin |
| legend.rs | silver |
| legend.rs | gold |
| legend.rs | metal |
| legend.rs | Stone |
| legend.rs | Oak |
| legend.rs | Iron |
| legend.rs | Long |
| legend.rs | True |
| legend.rs | Old |
| legend.rs | Bright |
| legend.rs | Grey |
| legend.rs | Red |
| legend.rs | Black |
| legend.rs | biter |
| legend.rs | song |
| legend.rs | fist |
| legend.rs | heart |
| legend.rs | knock |
| legend.rs | tooth |
| legend.rs | edge |
| legend.rs | bite |
| legend.rs | line |
| legend.rs | grain |
| legend.rs | thread |
| legend.rs | eye |
| legend.rs | stitch |
| legend.rs | point |
| legend.rs | cloak |
| legend.rs | weave |
| legend.rs | warden |
| legend.rs | mantle |
| legend.rs | thorn |
| legend.rs | sting |
| legend.rs | reach |
| legend.rs | fang |
| legend.rs | warden |
| legend.rs | shell |
| legend.rs | ward |
| legend.rs | hide |
| legend.rs | wall |
| legend.rs | keeper |
| legend.rs | star |
| legend.rs | promise |
| legend.rs | ember |
| legend.rs | tear |
| legend.rs | vow |
| legend.rs | watcher |
| legend.rs | sleeper |
| legend.rs | keeper |
| legend.rs | mourner |
| legend.rs | dreamer |
| legend.rs | biter |
| legend.rs | edge |
| legend.rs | hand |
| legend.rs | heart |
| legend.rs | tooth |
| legend.rs | wright |
| legend.rs | {name} the younger |
| legend.rs | made |
| legend.rs | of unknown make |
| legend.rs | was given |
| legend.rs | raised the walls of a house |
| legend.rs | raised the walls of three houses |
| legend.rs | raised half the walls in the region |
| legend.rs | roofed a house |
| legend.rs | roofed three houses |
| legend.rs | roofed most of the region |
| legend.rs | felled the timber for a house |
| legend.rs | felled a stand of trees |
| legend.rs | felled a forest's worth |
| legend.rs | way down |
| legend.rs | dug the way down |
| legend.rs | cut a cellar |
| legend.rs | cut halls in the rock |
| legend.rs | cut deep into the hill |
| legend.rs | made a store of goods |
| legend.rs | made the region's tools |
| legend.rs | made more than anyone remembers |
| legend.rs | has done much |
| legend.rs | of unknown make |
| legend.rs | worn out |
| legend.rs | {} made it in {} |
| legend.rs | was mended by {name} in {} |
| legend.rs | it {} |
| legend.rs | it {} and {} |
| legend.rs | : {made} |
| legend.rs | : {did} |
| legend.rs | : {made}, and {did} |
| legend.rs | clothes |
| legend.rs | made by {}, {} |
| legend.rs | : {from}; {rest} |
| legend.rs | : {from} |
| legend.rs | cherished |
| legend.rs | {n}, {} |
| legend.rs |  {} made in {} |
| legend.rs |  made by {}, {} |
| legend.rs | nearly new |
| legend.rs | well used |
| legend.rs | worn |
| legend.rs | nearly worn through |
| legend.rs | {head}{maker}; {worn} |
| legend.rs | ; an heirloom, {}'s |
| legend.rs | ; an heirloom, once {}'s |
| legend.rs | ; it {} |
| legend.rs | Lying here: {d} |
| lineage.rs | hollin |
| livestock.rs | livestock.kid_born |
| lore.rs | {site} emptied in a famine |
| lore.rs | fever emptied {site} |
| lore.rs | {site} burned and was not rebuilt |
| lore.rs | the last of {site} went to {n} |
| lore.rs | the young left {site} and the old died |
| lore.rs | {site} was cursed and its crops failed |
| lore.rs | a plague was sent on {site} |
| lore.rs | lightning was sent on {site} for some wrong |
| lore.rs | the people of {n} drove {site} out |
| lore.rs | whenever a hamlet grew fat, as {site} did, its next harvest failed |
| lore.rs | when {site} was at its lowest a kind year came, as one always did |
| lore.rs | whenever a hamlet did well, as {site} did, dry storms came and fired its roofs |
| lore.rs | whenever a hamlet did well, as {site} did, fever followed |
| lore.rs | {site} was quiet a long while, then had a year of plenty for no reason |
| lore.rs | {site} was quiet too long, and then its harvest failed |
| lore.rs | {site} was quiet too long, and then dry storms came |
| lore.rs | {site} was quiet too long, and then fever came |
| lore.rs | something kept leaning on {site} |
| lore.rs | something that watches the region took notice of {site} |
| lore.rs | {site}'s people left; nobody can say where |
| lore.rs | the last of them went to  |
| lore.rs | famine |
| lore.rs | fever |
| lore.rs | fire |
| lore.rs | a place |
| lore.rs | the last of them went to {from} |
| lore.rs | their family's memory in {from} |
| lore.rs | lore.newcomers |
| lore.rs | what is said in {from} |
| lore.rs | lore.newcomers.2 |
| lore.rs | what the old people in {from} say |
| lore.rs | lore.on_talk |
| lore.rs | told by {tname} |
| lore.rs | lore.tell |
| lore.rs | their own guess |
| lore.rs | the graves there |
| lore.rs | the scorched ground there |
| lore.rs | their own guess |
| lore.rs | the last of them went to {from} |
| nemesis.rs | Bane of {} |
| nemesis.rs | the Twice-Scarred |
| nemesis.rs | the Scarred |
| nemesis.rs | who keeps coming back |
| nemesis.rs | who came back |
| nemesis.rs | by an old enemy |
| nemesis.rs | fighting an old enemy |
| observances.rs | spring |
| observances.rs | summer |
| observances.rs | autumn |
| observances.rs | winter |
| observances.rs | nobody led it |
| observances.rs | nobody came |
| omens.rs | crows coming in over the horizon |
| omens.rs | a kind season |
| omens.rs | the host from {site} |
| omens.rs | the beast come up from the deep |
| omens.rs | a neighbour gone out in a beast's shape |
| omens.rs | the way into {cavern} |
| omens.rs | {name} come back |
| opening.rs | froze |
| opening.rs | of the cold |
| opening.rs | starvation |
| opening.rs | of hunger |
| opening.rs | old age |
| opening.rs | of old age |
| opening.rs | lost  |
| opening.rs | bitten |
| opening.rs | mauled |
| opening.rs | brought |
| opening.rs | taken |
| opening.rs | killed |
| opening.rs | under  |
| opening.rs | drowned |
| opening.rs | bled |
| opening.rs | engulfed |
| opening.rs | scattered |
| opening.rs | torn |
| opening.rs | froze  |
| opening.rs | of {c} |
| opening.rs | {name}, who had come through the portal alone and lived |
| opening.rs | something |
| opening.rs | where {name} had died, alone, {} |
| opening.rs | {name} is already back with the others |
| opening.rs | what became of {name} is already known |
| opening.rs | no sign of {who} here |
| opening.rs | {who} was alive, and is coming back |
| opening.rs | something |
| opening.rs | {who} had died there, of {cause} |
| opening.rs | coming through the portal |
| opening.rs | the herb-woman |
| opening.rs | apprenticed to {master} |
| opening.rs | the carpenter |
| opening.rs | apprenticed to {master} |
| opening.rs | the smith |
| opening.rs | apprenticed to {master} |
| opening.rs | the quarry |
| opening.rs | apprenticed to {master} |
| opening.rs | the baker |
| opening.rs | apprenticed to {master} |
| opening.rs | brought through the portal |
| par.rs | hf-sim-{i} |
| partlog.rs | left  |
| partlog.rs | right  |
| partlog.rs | hand |
| partlog.rs | palm |
| partlog.rs | back of the hand |
| partlog.rs | thumb |
| partlog.rs | index finger |
| partlog.rs | middle finger |
| partlog.rs | ring finger |
| partlog.rs | little finger |
| partlog.rs | , base |
| partlog.rs | , middle |
| partlog.rs | , tip |
| partlog.rs | , last knuckle |
| partlog.rs | , pad |
| partlog.rs | , nail |
| partlog.rs | , nail bed |
| partlog.rs | {side}{region}{spot} |
| past.rs | drink |
| past.rs | violence |
| past.rs | fire |
| past.rs | hunger |
| past.rs | strangers |
| past.rs | death |
| past.rs | trust |
| past.rs | kill |
| past.rs | eat_dead |
| past.rs | theft |
| past.rs | cut_living_tree |
| past.rs | burial |
| past.rs | other_races |
| past.rs | deity_signs |
| past.rs | deep_digging |
| past.rs | keeping_beasts |
| past.rs | tradition |
| past.rs | family |
| past.rs | craftsmanship |
| past.rs | knowledge |
| past.rs | commerce |
| past.rs | nature |
| past.rs | peace |
| past.rs | martial_prowess |
| past.rs | merriment |
| past.rs | tranquility |
| past.rs | hospitality |
| past.rs | a winter fever |
| past.rs | a fall |
| past.rs | the cough |
| past.rs | a bad birth |
| past.rs | the river |
| past.rs | a fever |
| past.rs | the cold |
| past.rs | the river |
| past.rs | the carpenter |
| past.rs | the smith |
| past.rs | the baker |
| past.rs | a farmer |
| past.rs | the huntsman |
| past.rs | the herb-woman |
| past.rs | the quarry |
| past.rs | the hungry winter |
| past.rs | the raiders |
| past.rs | the fire |
| pilgrimage.rs | in grief |
| pilgrimage.rs | afraid of the warning read to them |
| pilgrimage.rs | troubled by what was lost |
| pilgrimage.rs | the shrine |
| plan.rs | body |
| plan.rs | a part id or an old part name |
| plan.rs | part id out of range |
| plan.rs | Head |
| plan.rs | Torso |
| plan.rs | LeftArm |
| plan.rs | RightArm |
| plan.rs | LeftLeg |
| plan.rs | RightLeg |
| plan.rs | unknown part name |
| plan.rs | skeletal |
| plan.rs | soft |
| plan.rs | swarm |
| plan.rs | segmented |
| plan.rs | soft |
| plan.rs | swarm |
| plan.rs | segmented |
| plan.rs | soft |
| plan.rs | swarm |
| plan.rs | segmented |
| plan.rs | biped |
| plan.rs | ../../../data/peoples/plans/biped.toml |
| plan.rs | small_biped |
| plan.rs | ../../../data/peoples/plans/small_biped.toml |
| plan.rs | huge_biped |
| plan.rs | ../../../data/peoples/plans/huge_biped.toml |
| plan.rs | digitigrade_tail |
| plan.rs | ../../../data/peoples/plans/digitigrade_tail.toml |
| plan.rs | winged |
| plan.rs | ../../../data/peoples/plans/winged.toml |
| plan.rs | four_armed |
| plan.rs | ../../../data/peoples/plans/four_armed.toml |
| plan.rs | taur |
| plan.rs | ../../../data/peoples/plans/taur.toml |
| plan.rs | amphibious |
| plan.rs | ../../../data/peoples/plans/amphibious.toml |
| plan.rs | serpentine |
| plan.rs | ../../../data/peoples/plans/serpentine.toml |
| plan.rs | soft |
| plan.rs | ../../../data/peoples/plans/soft.toml |
| plan.rs | swarm |
| plan.rs | ../../../data/peoples/plans/swarm.toml |
| plan.rs | segmented |
| plan.rs | ../../../data/peoples/plans/segmented.toml |
| plan.rs | {name}: {e} |
| plan.rs | {name}: id is {} |
| plan.rs | {name}: unknown kind {k} |
| plan.rs | {name}: unknown part {} |
| plan.rs | {name}: part {} twice |
| plan.rs | {name}: part {} can never be hurt |
| plan.rs | {name}: a {kind:?} body needs a count |
| plan.rs | {name}: only a swarm or a chain is counted |
| plan.rs | {name}: nothing to move on |
| plan.rs | {name}: cell {} or footprint {} |
| plan.rs | {name}: a skeleton has no mass, members or segments |
| plan.rs | {name}: a body needs a head and a torso |
| plan.rs | {name}: a people needs a pair of hands |
| plan.rs | {name}: a skeleton's limbs do what limbs do |
| plan.rs | {name}: a soft body is one living mass and nothing else |
| plan.rs | {name}: a swarm is its living members and nothing else |
| plan.rs | {name}: a chain is a living head and its segments |
| plan.rs | {name}: only a soft body splits or engulfs |
| plan.rs | {name}: only what it is counted in grows back |
| plan.rs | {name}: a beast is one tile (#421) |
| plan.rs | {name}: count {lo} to {hi} |
| plants.rs | trees |
| plants.rs | Oak, birch or pine, as the ground suits. |
| plants.rs | shrubs |
| plants.rs | Scrub, browsed by deer and goats. |
| plants.rs | berry bushes |
| plants.rs | Red berries in clusters. |
| plants.rs | reeds |
| plants.rs | Cut for the loom and bundled for thatch. |
| plants.rs | grain |
| plants.rs | Wheat: the best of the field crops on good ground. |
| plants.rs | wild carrots |
| plants.rs | A pale root under feathery leaves. |
| plants.rs | mushrooms |
| plants.rs | Pale caps on the cave floor. |
| plants.rs | herbs |
| plants.rs | Thyme and sage; the hearth makes poultices of them. |
| plants.rs | ferns |
| plants.rs | Bracken in the damp shade. |
| plants.rs | vines |
| plants.rs | Climbs the foot of the rock. |
| plants.rs | wild turnips |
| plants.rs | Purple-topped roots, good keeping. |
| plants.rs | flowering plants |
| plants.rs | Tall purple flowers. |
| plants.rs | wildflowers |
| plants.rs | Gone under the winter; back each spring. |
| plants.rs | stumps |
| plants.rs | What a felled tree leaves. |
| plants.rs | fallen logs |
| plants.rs | A fallen trunk. |
| plants.rs | fungus trees |
| plants.rs | A pale fungus as tall as a sapling; its stalks are cave timber. |
| plants.rs | bone trees |
| plants.rs | White-barked, over the underworld's stone. |
| plants.rs | alders |
| plants.rs | Wet-footed by streams and in the fen; its wood lasts in water. |
| plants.rs | ash trees |
| plants.rs | Tall and open-crowned on good ground; tough wood for hafts. |
| plants.rs | yews |
| plants.rs | Dark and slow on the stony ground; close wood, dear to carvers. |
| plants.rs | willows |
| plants.rs | Leaning over the water; quick to grow, light and soft. |
| plants.rs | crab apples |
| plants.rs | Small sour apples in autumn on a crooked tree. |
| plants.rs | hazels |
| plants.rs | Many-stemmed; its nuts ripen in autumn and keep. |
| plants.rs | bilberries |
| plants.rs | Low and wiry on cold ground; dark blue berries in summer. |
| plants.rs | wild strawberries |
| plants.rs | Runners in the grass; small sweet berries from late spring. |
| plants.rs | brambles |
| plants.rs | Thorned canes; blackberries from late summer. |
| plants.rs | wild garlic |
| plants.rs | Broad leaves and white stars in damp shade; the first greens of spring. |
| plants.rs | chanterelles |
| plants.rs | Egg-yellow funnels under the trees after rain. |
| plants.rs | bulrushes |
| plants.rs | Brown heads on tall stalks at the water's edge; the roots are starchy. |
| plants.rs | death caps |
| plants.rs | A pale green-white cap with a skirt, under oak and birch; it kills. |
| plants.rs | hemlock |
| plants.rs | Like a wild carrot gone tall, with purple-blotched stems. |
| plants.rs | nightshade |
| plants.rs | Shining black berries, one to a stalk. |
| plants.rs | lily of the valley |
| plants.rs | Leaves like wild garlic's and white bells; no garlic smell. |
| plants.rs | nettles |
| plants.rs | Stinging stands on rich damp ground; retted, the stems spin to cloth. |
| plants.rs | woad |
| plants.rs | Yellow-flowered; its leaves dye cloth blue. |
| plants.rs | madder |
| plants.rs | A sprawling plant of warm ground; its root dyes cloth red. |
| plants.rs | weld |
| plants.rs | Tall pale-yellow spikes on poor stony ground; it dyes cloth yellow. |
| plants.rs | yarrow |
| plants.rs | Flat white flower heads and feathered leaves; it stanches a wound. |
| plants.rs | comfrey |
| plants.rs | Broad rough leaves and purple bells by wet ground; knitbone. |
| plants.rs | barley |
| plants.rs | Quick and hardy; it takes dry and stony ground wheat will not. |
| plants.rs | oats |
| plants.rs | Loose heads; it thrives in wet and cool ground. |
| plants.rs | rye |
| plants.rs | Tall and blue-green; it stands a frost and grows on into autumn. |
| plants.rs | peas |
| plants.rs | Climbing pods in mild meadow ground; thirsty. |
| plants.rs | flax |
| plants.rs | Slender stems with blue flowers, sown for linen; thirsty. |
| plants.rs | thistles |
| plants.rs | A spiny weed of worked ground; crowds the crops beside it until pulled. |
| policy.rs | unknown decision policy version |
| policy.rs | distance_scale outside 1..512 |
| policy.rs | confidence, leisure and temperature must be fractions |
| policy.rs | decision weights must be finite and in 0..3 |
| project.rs | hollows |
| project.rs | tents |
| project.rs | nests |
| project.rs | a house |
| project.rs | a hollow in the rock |
| project.rs | tents |
| project.rs | nests |
| project.rs | {who}'s wish: {} |
| relics.rs | whose death bore out a warning |
| relics.rs | keeper of the observances |
| relics.rs | whose readings were borne out |
| relics.rs | it was carried out of the region |
| relics.rs | it is gone |
| relics.rs | it was taken by those who split away |
| residue.rs | blood |
| residue.rs | muddy tracks |
| residue.rs | cave slime |
| residue.rs | animal droppings |
| residue.rs | water splash |
| scenario.rs | scenario |
| scenario.rs | brought by the founders |
| scenario.rs | scenario |
| scenario.rs | scenario |
| scenario.rs | scenario |
| scenario.rs | scenario |
| scenario.rs | scenario |
| scenario.rs | scenario |
| setup.rs | {}, about {:.0} C through the year, wetter than {:.0}% of the land |
| setup.rs | A river runs by. |
| setup.rs | Nobody could live here. |
| setup.rs | {} and that {last} |
| setup.rs | , that  |
| setup.rs | {ch}, on {} |
| setup.rs | drink ruins people |
| setup.rs | a drink eases a hard life |
| setup.rs | no hand is raised in anger |
| setup.rs | force answers force |
| setup.rs | a fire is fought |
| setup.rs | you run from a fire |
| setup.rs | in hunger, food is shared |
| setup.rs | in hunger, each keeps their own |
| setup.rs | strangers are welcome |
| setup.rs | strangers are a danger |
| setup.rs | the dead are let go |
| setup.rs | the living are held close |
| setup.rs | wrongs are forgiven |
| setup.rs | trust is earned slowly |
| setup.rs | character |
| setup.rs | biome mix |
| setup.rs | flora draw: |
| setup.rs | flora not drawn: |
| shrines.rs | gave up on the shrine |
| shrines.rs | found no place for it on their own ground |
| shrines.rs | it burned |
| shrines.rs | it was broken down |
| shrines.rs | it burned |
| shrines.rs | it was broken down |
| shrines.rs | it was left behind at the old camp |
| shrines.rs | shrine rubble |
| shrines.rs | from the shrine of {from} |
| shrines.rs | it fell to ruin, untended |
| siege.rs | siege.rouses_on_roof |
| siege.rs | siege.carries_off_the_down |
| siege.rs | by the besiegers |
| siege.rs | fighting the besiegers |
| siege.rs | siege.carries_off_one |
| siege.rs | battered |
| siege.rs | the wall held |
| siege.rs | driven off |
| siege.rs | lost half its number |
| siege.rs | out of food |
| siege.rs | tired of waiting |
| siege.rs | a ransom |
| siege.rs | siege.captive_comes_home |
| social.rs | social.tell_how |
| social.rs | {name}'s family is at feud with theirs |
| social.rs | they think ill of {name} |
| social.rs | kept {} to themselves |
| social.rs | social.tell |
| social.rs | social.make_up |
| societies.rs | societies.step |
| societies.rs | societies.bargain |
| society.rs | a cramped site |
| society.rs | a grown household |
| society.rs | their cultural preference |
| society.rs | close |
| society.rs | divided |
| society.rs | uneasy |
| species.rs | diurnal |
| species.rs | deep |
| species.rs | dark |
| species.rs | tan |
| species.rs | olive |
| species.rs | fair |
| species.rs | pale |
| species.rs | ash |
| species.rs | bark |
| species.rs | lichen |
| species.rs | moss_skin |
| species.rs | slate_skin |
| species.rs | scale_rust |
| species.rs | scale_green |
| species.rs | scale_dun |
| species.rs | feather_brown |
| species.rs | feather_grey |
| species.rs | feather_white |
| species.rs | copper_skin |
| species.rs | umber |
| species.rs | dust |
| species.rs | chalk |
| species.rs | pale_lilac |
| species.rs | stone_grey |
| species.rs | basalt |
| species.rs | ember |
| species.rs | abyss |
| species.rs | bare |
| species.rs | fur |
| species.rs | feathers |
| species.rs | scales |
| species.rs | herbivore |
| species.rs | omnivore |
| species.rs | carnivore |
| species.rs | fungivore |
| species.rs | surface |
| species.rs | upper_caves |
| species.rs | caverns |
| species.rs | deep_caverns |
| species.rs | underworld |
| species.rs | common |
| species.rs | uncommon |
| species.rs | rare |
| species.rs | legendary |
| species.rs | {name}: {e} |
| species.rs | {name}: id is {} |
| species.rs | {name}: {what} |
| species.rs | no body plan {} |
| species.rs | a {} body is a beast's, not a people's |
| species.rs | a size or lifespan range out of order |
| species.rs | grown before it is born, or litters of none |
| species.rs | comfort range out of order |
| species.rs | unknown coat or diet |
| species.rs | diurnal |
| species.rs | nocturnal |
| species.rs | unknown cycle |
| species.rs | unknown rarity |
| species.rs | habitat layers |
| species.rs | a sense above 3 |
| species.rs | temperament |
| species.rs | art |
| species.rs | human |
| species.rs | ../../../data/peoples/species/human.toml |
| species.rs | hollin |
| species.rs | ../../../data/peoples/species/hollin.toml |
| species.rs | grisk |
| species.rs | ../../../data/peoples/species/grisk.toml |
| species.rs | screeling |
| species.rs | ../../../data/peoples/species/screeling.toml |
| species.rs | skarri |
| species.rs | ../../../data/peoples/species/skarri.toml |
| species.rs | tharn |
| species.rs | ../../../data/peoples/species/tharn.toml |
| species.rs | murrow |
| species.rs | ../../../data/peoples/species/murrow.toml |
| species.rs | holm |
| species.rs | ../../../data/peoples/species/holm.toml |
| species.rs | below |
| species.rs | ../../../data/peoples/species/below.toml |
| species.rs | meer |
| species.rs | ../../../data/peoples/species/meer.toml |
| species.rs | gnarrow |
| species.rs | ../../../data/peoples/species/gnarrow.toml |
| species.rs | seamfolk |
| species.rs | ../../../data/peoples/species/seamfolk.toml |
| species.rs | the  |
| species.rs | The  |
| species.rs | nocturnal |
| species.rs | carnivore |
| species.rs | carnivore |
| species.rs | carnivore |
| species.rs | herbivore |
| species.rs | herbivore |
| species.rs | herbivore |
| species.rs | fungivore |
| species.rs | fungivore |
| species.rs | fungivore |
| species.rs | blind |
| species.rs | see in the dark |
| species.rs | hear through rock |
| species.rs | hunt by smell |
| species.rs | eat as {}s |
| species.rs | live {:.0} to {:.0} years |
| species.rs | person |
| species.rs | hollin |
| species.rs | their people's healers |
| species.rs | some |
| species.rs | the {} left out |
| species.rs | no {p} peoples |
| species.rs | the {} {r} |
| species.rs | {} to {} peoples |
| species.rs | {} kinds of its own |
| species.rs | peoples: between 1 and 16, the least first |
| species.rs | peoples: no kind called {k:?} to make {r} |
| species.rs | peoples: {k} cannot be {r:?}: common, uncommon, rare or legendary |
| species.rs | off |
| species.rs | some |
| species.rs | many |
| species.rs | peoples: generated kinds {} |
| species.rs | peoples: no kind called {k:?} to leave out |
| species.rs | surface |
| species.rs | peoples: nobody left to live in the world: leave in at least one kind that lives above ground |
| species.rs | off |
| species.rs | many |
| species.rs | biped |
| species.rs | human |
| species.rs | hollin |
| species.rs | small_biped |
| species.rs | grisk |
| species.rs | digitigrade_tail |
| species.rs | screeling |
| species.rs | digitigrade_tail |
| species.rs | winged |
| species.rs | skarri |
| species.rs | four_armed |
| species.rs | tharn |
| species.rs | small_biped |
| species.rs | winged |
| species.rs | four_armed |
| species.rs | digitigrade_tail |
| species.rs | omnivore |
| species.rs | carnivore |
| species.rs | herbivore |
| species.rs | winged |
| species.rs | feathers |
| species.rs | bare |
| species.rs | fur |
| species.rs | scales |
| species.rs | household |
| species.rs | clan |
| species.rs | band |
| species.rs | household |
| species.rs | pair |
| species.rs | pair |
| species.rs | group |
| species.rs | farming |
| species.rs | herding |
| species.rs | hunting |
| species.rs | fishing |
| species.rs | nocturnal |
| species.rs | diurnal |
| species.rs | strangers |
| species.rs | carnivore |
| species.rs | hunting |
| species.rs | violence |
| species.rs | clan |
| species.rs | trust |
| species.rs | people |
| species.rs | small |
| species.rs | big |
| species.rs | lean |
| species.rs | fur |
| species.rs | furred |
| species.rs | scales |
| species.rs | scaled |
| species.rs | feathers |
| species.rs | feathered |
| species.rs | bare-skinned |
| species.rs | warm lands |
| species.rs | cold heights |
| species.rs | open country |
| species.rs | {size_word}, {coat_word} folk of the {where_word}, {} |
| species.rs | carnivore |
| species.rs | nocturnal |
| species.rs | who hunt by night |
| species.rs | carnivore |
| species.rs | who live on meat |
| species.rs | herbivore |
| species.rs | who eat no flesh |
| species.rs | nocturnal |
| species.rs | who wake at dusk |
| species.rs | who eat what they find |
| species.rs | gen_{k} |
| species.rs | common |
| species.rs | uncommon |
| species.rs | uncommon |
| species.rs | rare |
| species.rs | surface |
| species.rs | houses |
| species.rs | hollows |
| species.rs | tents |
| spells.rs | a heat wave |
| spells.rs | a cold snap |
| spells.rs | a drought |
| spells.rs | a darkened sky |
| spells.rs | an ill wind |
| spells.rs | a kind season |
| spells.rs | The air turned hot and stayed so: a heat wave. |
| spells.rs | A hard cold came down over the region. |
| spells.rs | The rain stopped coming; the ground began to crack. |
| spells.rs | A haze closed over the sun and the days went dim. |
| spells.rs | A sour wind came across the region, and people began to cough. |
| spells.rs | Everything that grew seemed to grow faster. |
| storyteller.rs | old age |
| structures.rs | bed |
| structures.rs | table |
| structures.rs | chair |
| structures.rs | stool |
| structures.rs | chest |
| structures.rs | shelf |
| structures.rs | hearth |
| structures.rs | campfire |
| structures.rs | workbench |
| structures.rs | loom |
| structures.rs | anvil |
| structures.rs | cooking pot |
| structures.rs | barrel |
| structures.rs | crate |
| structures.rs | well |
| structures.rs | fence post |
| structures.rs | lamp |
| structures.rs | stockpile |
| structures.rs | carpenter's bench |
| structures.rs | smelter |
| structures.rs | furnace |
| structures.rs | kiln |
| structures.rs | grave |
| structures.rs | support |
| structures.rs | portal stone |
| structures.rs | ward stone |
| structures.rs | tent |
| structures.rs | nest |
| structures.rs | shrine |
| structures.rs | lean-to |
| structures.rs | bark shelter |
| structures.rs | the hearth is under water |
| structures.rs | the hearth is unfinished |
| structures.rs | the hearth is unlit |
| structures.rs | A {words} of {} |
| taken.rs | brought back |
| taken.rs | lost |
| taken.rs | hurt |
| taken.rs | nothing found |
| taken.rs | lost in the deep |
| taken.rs | the child |
| taken.rs | hurt below, going after {child} |
| taken.rs | taken.seek |
| taken.rs | taken back |
| taken.rs | known, and turned back below |
| taken.rs | not known, and turned back below |
| taken.rs | taken.meeting |
| taken.rs | taken.meeting.2 |
| thefts.rs | thefts.finds_food_gone |
| thin.rs | known again by {} |
| thin.rs | the famine winter in {home} |
| thin.rs | {home} burning |
| thin.rs | the raiders coming into {home} |
| thin.rs | the fever in {home} |
| thin.rs | the water rising in {home} |
| thin.rs | {parent}, dead in {home} |
| thin.rs | {sibling}, dead in {home} |
| thin.rs | {child}, who died in {home} |
| thin.rs | {by}, in {home} |
| thin.rs | the road out of {home} |
| thin.rs | the smith |
| thin.rs | the carpenter |
| thin.rs | the quarry |
| thin.rs | the herb-woman |
| thin.rs | the baker |
| thin.rs | {craft} of {} |
| thin.rs | their partner in {} |
| thin.rs | left behind in {} |
| thin.rs | an elder of {} |
| thin.rs | thin place |
| thin.rs | {maker}, {who} |
| thin.rs | from {}, come through the thin place |
| thin.rs | chose to set warding stones about the portal stone |
| thin.rs | because what comes through there is not theirs to let in |
| thin.rs | because the hollow is spreading toward the houses |
| thin.rs | chose to leave the thin place open |
| thin.rs | because whatever is on the other side has something to tell them |
| thin.rs | The stone where the ten came through. |
| thin.rs |  The air about it is still again. |
| thin.rs | a little thin |
| thin.rs | thin |
| thin.rs | very thin |
| thin.rs | worn almost through |
| thin.rs |  For {days} days the air about it has been {how}. |
| threat.rs | threat.word_of_renowned |
| threat.rs | a stranger |
| threat.rs | threat.grudge_sends_host |
| threat.rs | threat.hunger_sends_band |
| threat.rs | rations for the road |
| threat.rs | the last of them went to {} |
| threat.rs | their family's memory in {} |
| threat.rs | bled out |
| threat.rs | fever |
| threat.rs | raided |
| threat.rs | carried off |
| threat.rs | raided |
| threat.rs | threat.raider_wakes_sleeper |
| threat.rs | threat.caught_raider_fights |
| threat.rs | in a fight with a stranger |
| threat.rs | in a fight with a stranger |
| threat.rs | here |
| threat.rs | east |
| threat.rs | north-east |
| threat.rs | north |
| threat.rs | north-west |
| threat.rs | west |
| threat.rs | south-west |
| threat.rs | south |
| threat.rs | south-east |
| threat.rs | near |
| threat.rs | The strangers from {} are leaving. |
| threat.rs | Strangers from {} are camped to the {dir}, {here} of them |
| threat.rs | , told they may eat |
| threat.rs | , and have taken {} from the stores |
| ties.rs | ties.step |
| trade.rs | was lost on the road |
| traditions.rs | On another evening by the fire, {} told a story. {} people had come back for more. |
| traditions.rs | watching it as a child |
| traditions.rs | learning it from another teacher |
| traditions.rs | teaching another pupil on an earlier day |
| traditions.rs | {} passed {} on to {} after {source}. |
| traditions.rs | Hearth |
| traditions.rs | Apprenticeship |
| traditions.rs | someone |
| traditions.rs | holder |
| traditions.rs | participant |
| traditions.rs | told a story to {partner} |
| traditions.rs | listened to {partner} |
| traditions.rs | taught {} to {partner} |
| traditions.rs | learned {} from {partner} |
| traditions.rs | {name} · {status} · {} recent · {role} ({:+.2}, event {}) · pull {:+.2} |
| traditions.rs | Disposition {:+.2}, needs {:+.2}, opinion {:+.2}, memory {:+.2}, mood {:+.2}, stress {:+.2}, effort −0.15 |
| traps.rs | took from the store |
| traps.rs | strangers from  |
| traps.rs |  took from the store |
| traps.rs | caught in a snare |
| traps.rs | snared |
| traps.rs | snare |
| tribute.rs | handed to an envoy |
| tribute.rs | tribute |
| underground.rs | under the fallen rock |
| underground.rs | buried under the fallen rock |
| underground.rs | since they touched the underworld's rock in {} |
| underground.rs | deep_caverns |
| vocation.rs | Mason |
| vocation.rs | Framer |
| vocation.rs | Joiner |
| vocation.rs | Paver |
| vocation.rs | Roofer |
| vocation.rs | Stairwright |
| vocation.rs | Roof clearer |
| vocation.rs | Well builder |
| vocation.rs | Tunnel shorer |
| vocation.rs | Hearth setter |
| vocation.rs | Shelter builder |
| vocation.rs | Workshop builder |
| vocation.rs | Furnisher |
| vocation.rs | Shrine builder |
| vocation.rs | Forester |
| vocation.rs | Miner |
| vocation.rs | Shaft sinker |
| vocation.rs | Earthworker |
| vocation.rs | Canal digger |
| vocation.rs | Sower |
| vocation.rs | Reaper |
| vocation.rs | Crop tender |
| vocation.rs | Porter |
| vocation.rs | Cook |
| vocation.rs | Tracker |
| vocation.rs | Field medic |
| vocation.rs | Fire tender |
| vocation.rs | Water carrier |
| vocation.rs | Engraver |
| vocation.rs | Fisher |
| vocation.rs | Animal keeper |
| vocation.rs | Repairer |
| vocation.rs | Housekeeper |
| vocation.rs | Researcher |
| vocation.rs | Sawyer |
| vocation.rs | Smelter |
| vocation.rs | Smith |
| vocation.rs | Weaver |
| vocation.rs | Tailor |
| vocation.rs | Apothecary |
| vocation.rs | Alloy caster |
| vocation.rs | Potter |
| vocation.rs | Glassworker |
| vocation.rs | Tanner |
| vocation.rs | Leatherworker |
| vocation.rs | Brewer |
| vocation.rs | Vintner |
| vocation.rs | Jeweler |
| vocation.rs | Carver |
| vocation.rs | Stonecutter |
| vocation.rs | Cabinetmaker |
| vocation.rs | Thatch maker |
| vocation.rs | Dyer |
| vocation.rs | Gatherer |
| vocation.rs | Conversationalist |
| vocation.rs | Runewright |
| vocation.rs | Glyph architect |
| vocation.rs | Deep warder |
| vocation.rs | Geomancer |
| vocation.rs | Stone shaper |
| vocation.rs | Vein reader |
| vocation.rs | Artificer |
| vocation.rs | Automatist |
| vocation.rs | Alchemist |
| vocation.rs | Lifebinder |
| vocation.rs | Green healer |
| vocation.rs | Biochemist |
| vocation.rs | Verdant sage |
| vocation.rs | Grove keeper |
| vocation.rs | Seed engineer |
| vocation.rs | Beast whisperer |
| vocation.rs | Pack envoy |
| vocation.rs | Beast tender |
| vocation.rs | Wayfinder |
| vocation.rs | Surveyor |
| vocation.rs | Trail warden |
| vocation.rs | Flux runner |
| vocation.rs | Rig engineer |
| vocation.rs | Relay officer |
| vocation.rs | Psion |
| vocation.rs | Empath |
| vocation.rs | Mindweaver |
| vocation.rs | became a {} |
| vocation.rs | exceptional aptitude and sustained practice in {:?} |
| vocation.rs | specialized as a {name} |
| vocation.rs | combined {:?} with {skill:?} |
| vocation.rs | took up the work of a {} |
| vocation.rs | returned to that work repeatedly |
| vocation.rs | took up {} through repeated work and {what} |
| vocation.rs | {}   ·   Lv {l}   ·   {x}/{b} XP |
| vocation.rs | Exploring trades |
| vocation.rs |  / {}   ·   Lv {}   ·   {} XP |
| vocation.rs |    /   {name}   ·   Lv {} |
| vocation.rs |  · dormant |
| vocation.rs |  / {name} · {skill:?} {:.1}/3 · {} of 5 tasks |
| vocation.rs |  / {} potential · {:?} {:.1}/4 · {} of 8 tasks |
| water.rs | a stand at {stand} does not reach {source} (#608) |
| water.rs | water.receive_drink |
| water.rs | the flux from foul water |
| wells.rs | found no place by home to dig it |
| wells.rs | dug {MAX_DEPTH} levels down and found no water |
| wells.rs | dug {depth} levels down to the hard rock and found it dry |
| wells.rs | gave up on the well |
| why.rs | nothing (rest a moment) |
| why.rs | {by}, so they stopped {was} |
| why.rs | hunger |
| why.rs | hungry ({:.0}% empty) |
| why.rs | thirst |
| why.rs | thirsty ({:.0}% dry) |
| why.rs | tiredness |
| why.rs | worn out |
| why.rs | days of food in store |
| why.rs | the store holds {:.1} days of food, under the two that secure tomorrow |
| why.rs | night near with no bed or roof |
| why.rs | night is near and they know no bed or roof |
| why.rs | arrival urge |
| why.rs | fresh from the arrival: food, warmth and shelter weigh x{:.2} |
| why.rs | leisure weight |
| why.rs | talk, wandering and rest weigh x{:.2} until safe and settled |
| why.rs | {} won at {:.2}: base {:.2} |
| why.rs | , feelings x{:.2} |
| why.rs | , held back x{:.2} |
| why.rs | , learned x{:.2} |
| why.rs | , afraid x{:.2} |
| why.rs | , spirits x{:.2} |
| why.rs | , temperament x{:.2} |
| why.rs | , trade fit x{:.2} |
| why.rs | Personal cues {:+.3} in experience. Strongest cue at tick {} · {} |
| why.rs | over {} at {:.2} |
| why.rs | {}: put off until food and shelter are secure |
| why.rs | {}: put off while the arrival is fresh |
| world_state.rs | returned |
| experience/senses.rs | smelled a meal |
| experience/senses.rs | noticed a stench |
| experience/senses.rs | felt water underfoot |
| experience/senses.rs | remembered the taste |
| experience/senses.rs | remembered a comfortable bed |
| experience/senses.rs | remembered sleeping on the ground |
| experience/senses.rs |  of {} ({}) |
| experience/senses.rs | pleasant |
| experience/senses.rs | unpleasant |
| experience/senses.rs | neutral |
| experience/senses.rs | {} min ago · {}{} at {} |
| experience/senses.rs | heard work nearby |
| experience/senses.rs | heard a cry nearby |
| experience/senses.rs | noticed danger nearby |
| experience/senses.rs | noticed spoilage |
| experience/senses.rs | remembered discomfort |
| experience/senses.rs | noticed unfinished work |
| experience/senses.rs | recalled a recent experience |
| experience/senses.rs | recalled a lasting memory |
| mind/attention.rs | the ground |
| mind/attention.rs | animal sign |
| mind/attention.rs | a stuck building |
| mind/conscience.rs | hurt |
| mind/conscience.rs | sick |
| mind/conscience.rs | grieving |
| mind/core_shift.rs | more sociable |
| mind/core_shift.rs | quieter |
| mind/core_shift.rs | more industrious |
| mind/core_shift.rs | more easygoing |
| mind/core_shift.rs | more curious |
| mind/core_shift.rs | more settled |
| mind/core_shift.rs | warier |
| mind/core_shift.rs | bolder |
| mind/core_shift.rs | warmer |
| mind/core_shift.rs | more reserved |
| mind/core_shift.rs | more cheerful |
| mind/core_shift.rs | more downcast |
| mind/core_shift.rs | more orderly |
| mind/core_shift.rs | more flexible |
| mind/core_shift.rs | more self-reliant |
| mind/core_shift.rs | more dependent on others |
| mind/dispositions.rs | sociable |
| mind/dispositions.rs | solitary |
| mind/dispositions.rs | industrious |
| mind/dispositions.rs | easygoing |
| mind/dispositions.rs | curious |
| mind/dispositions.rs | settled |
| mind/dispositions.rs | cautious |
| mind/dispositions.rs | bold |
| mind/dispositions.rs | warm |
| mind/dispositions.rs | reserved |
| mind/dispositions.rs | cheerful |
| mind/dispositions.rs | downcast |
| mind/dispositions.rs | orderly |
| mind/dispositions.rs | flexible |
| mind/dispositions.rs | self-reliant |
| mind/dispositions.rs | communal |
| mind/dispositions.rs | irritable |
| mind/dispositions.rs | exhausted |
| mind/dispositions.rs | early riser |
| mind/dispositions.rs | keeps late |
| mind/fears.rs | the ice |
| mind/fears.rs | deep water |
| mind/fears.rs | the dark |
| mind/fears.rs | fire |
| mind/fears.rs | beasts |
| mind/fears.rs | strangers |
| mind/fears.rs | heights |
| mind/feelings.rs | afraid |
| mind/feelings.rs | grieving |
| mind/feelings.rs | angry |
| mind/feelings.rs | glad |
| mind/feelings.rs | in awe |
| mind/feelings.rs | ashamed |
| mind/interactions.rs | talk with |
| mind/interactions.rs | needle |
| mind/interactions.rs | comfort |
| mind/interactions.rs | {name} is grieving for {} |
| mind/interactions.rs | a warm heart |
| mind/interactions.rs | they are close friends |
| mind/interactions.rs | they get on well |
| mind/interactions.rs | they lost {} too |
| mind/interactions.rs | holds a grudge against {name} |
| mind/interactions.rs | thinks ill of {name} |
| mind/interactions.rs | angry with {name} |
| mind/interactions.rs | short-tempered |
| mind/interactions.rs | an ordinary word |
| mind/interactions.rs | chose to {} {who}: no recorded reason |
| mind/interactions.rs | chose to {} {who}: {because} |
| mind/interactions.rs | someone |
| mind/learning.rs | a scream |
| mind/learning.rs | tools at work |
| mind/learning.rs | singing |
| mind/leisure.rs | {p:?} is out of order in Pastime::ALL |
| mind/leisure.rs | missing {p:?} |
| mind/leisure.rs | {p:?} needs a positive, ordered range of ticks |
| mind/leisure.rs | {p:?} hours must be in 0..24 |
| mind/leisure.rs | {p:?} needs a finite, nonnegative gain |
| mind/leisure.rs | {p:?} fit weights must sum to about one |
| mind/leisure.rs | {p:?} is missing from Pastime::ALL |
| mind/leisure.rs | ../../../../data/peoples/leisure.toml |
| mind/problems.rs | dangerous water |
| mind/problems.rs | flooding |
| mind/problems.rs | food spoiling |
| mind/problems.rs | food shortage |
| mind/problems.rs | resources depleted |
| mind/problems.rs | dangerous heat |
| mind/problems.rs | fire |
| mind/problems.rs | structural danger |
| mind/problems.rs | a problem |
| mind/problems.rs | move to safety |
| mind/problems.rs | seek shelter |
| mind/problems.rs | move supplies |
| mind/problems.rs | preserve food |
| mind/problems.rs | search for resources |
| mind/problems.rs | warn others |
| mind/problems.rs | investigate |
| mind/problems.rs | ask for help |
| mind/problems.rs | wait |
| mind/problems.rs | ignore it |
| mind/problems.rs | flee |
| mind/problems.rs | try something else |
| mind/telling.rs | a warning about {} |
| mind/thoughts.rs | quarrelled with {name} |
| mind/thoughts.rs | grieving for {name} |
| mind/thoughts.rs | saw {name} die |
| mind/thoughts.rs | saw {name} break down |
| mind/thoughts.rs | afraid of {name} |
| mind/thoughts.rs | angry with {name} |
| mind/thoughts.rs | glad of {name} |
| mind/thoughts.rs | in awe of {name} |
| mind/thoughts.rs | ashamed before {name} |
| mind/thoughts.rs | mourning {name} |
| mind/thoughts.rs | reminded of {name} |
| mind/thoughts.rs | missing {name} |
| mind/thoughts.rs | {name} was carried off |
| mind/traits.rs | industrious |
| mind/traits.rs | easygoing |
| mind/traits.rs | sociable |
| mind/traits.rs | solitary |
| mind/traits.rs | curious |
| mind/traits.rs | cautious |
| mind/traits.rs | hearty |
| mind/traits.rs | gourmet |
| mind/traits.rs | light sleeper |
| mind/traits.rs | tidy |
| mind/traits.rs | fears the dark |
| realm/beasts.rs | serpentine |
| realm/beasts.rs | Wyrm |
| realm/beasts.rs | huge_biped |
| realm/beasts.rs | Colossus |
| realm/beasts.rs | four_armed |
| realm/beasts.rs | Render |
| realm/beasts.rs | taur |
| realm/beasts.rs | Strider |
| realm/beasts.rs | digitigrade_tail |
| realm/beasts.rs | Stalker |
| realm/beasts.rs | basalt |
| realm/beasts.rs | fungus |
| realm/beasts.rs | magma |
| realm/beasts.rs | bone |
| realm/beasts.rs | crystal |
| realm/beasts.rs | beas |
| realm/beasts.rs | slain by {name} |
| realm/beasts.rs | ruined by {name} |
| realm/beasts.rs | magma |
| realm/beasts.rs | underworld |
| realm/beasts.rs | deep_caverns |
| realm/beasts.rs | beast |
| realm/beasts.rs | Unnamed |
| realm/beasts.rs | {word}, the {epithet} {form} |
| realm/chronicle.rs | realm_founded |
| realm/chronicle.rs | realm_became |
| realm/chronicle.rs | realm_famine |
| realm/chronicle.rs | realm_plague |
| realm/chronicle.rs | realm_ended |
| realm/chronicle.rs | realm_born |
| realm/chronicle.rs | realm_died |
| realm/chronicle.rs | realm_led |
| realm/chronicle.rs | realm_moved |
| realm/chronicle.rs | realm_polity_founded |
| realm/chronicle.rs | realm_joined |
| realm/chronicle.rs | realm_succeeded |
| realm/chronicle.rs | realm_polity_ended |
| realm/chronicle.rs | realm_war_began |
| realm/chronicle.rs | realm_battle |
| realm/chronicle.rs | realm_taken |
| realm/chronicle.rs | realm_war_ended |
| realm/chronicle.rs | realm_culture_split |
| realm/chronicle.rs | realm_traded |
| realm/chronicle.rs | realm_married |
| realm/chronicle.rs | realm_allied |
| realm/chronicle.rs | realm_fled |
| realm/chronicle.rs | realm_beast_woke |
| realm/chronicle.rs | realm_beast_attacked |
| realm/chronicle.rs | site |
| realm/chronicle.rs | figure |
| realm/chronicle.rs | polity |
| realm/chronicle.rs | war |
| realm/chronicle.rs | war |
| realm/chronicle.rs | war |
| realm/chronicle.rs | culture |
| realm/chronicle.rs | culture |
| realm/chronicle.rs | culture |
| realm/chronicle.rs | beast |
| realm/chronicle.rs | beast |
| realm/chronicle.rs | a place |
| realm/chronicle.rs | someone |
| realm/chronicle.rs | a realm |
| realm/chronicle.rs | people |
| realm/chronicle.rs | Settlers from {} founded {}. |
| realm/chronicle.rs | The {} made their first home at {}. |
| realm/chronicle.rs | The {} founded {}. |
| realm/chronicle.rs | {} grew into a {}. |
| realm/chronicle.rs | Famine at {}. |
| realm/chronicle.rs | Famine at {}: {lost} died or went away. |
| realm/chronicle.rs | Plague at {} took {lost}. |
| realm/chronicle.rs | {} was left empty: {cause}. |
| realm/chronicle.rs | {} was born at {}, child of {} of the {} and {} of the {}. |
| realm/chronicle.rs | {} was born at {}, child of {} and {}. |
| realm/chronicle.rs | {} was born at {}, child of {}. |
| realm/chronicle.rs | {} was born at {}. |
| realm/chronicle.rs | {} died ({cause}). |
| realm/chronicle.rs | {} led the settlers who founded {}. |
| realm/chronicle.rs | {} went to live at {}. |
| realm/chronicle.rs | {} became the seat of the realm of {}, ruled by {}. |
| realm/chronicle.rs | {} became the seat of the realm of {}. |
| realm/chronicle.rs | {} joined the realm of {}. |
| realm/chronicle.rs | {} came to rule {}. |
| realm/chronicle.rs | The realm of {} came to an end: {cause}. |
| realm/chronicle.rs | War between {} and {}: {cause}. |
| realm/chronicle.rs | A battle at {}, won by {}. |
| realm/chronicle.rs | A battle at {}, won by {}; {} fought as allies. |
| realm/chronicle.rs |  and  |
| realm/chronicle.rs | {} was taken by {}. |
| realm/chronicle.rs | {} and {} |
| realm/chronicle.rs | two realms |
| realm/chronicle.rs | The war between {names} ended: {cause}. |
| realm/chronicle.rs | a people |
| realm/chronicle.rs | Far from their homeland, the people of {} grew ways of their own: {}, from {}. |
| realm/chronicle.rs | a people |
| realm/chronicle.rs | Over ten years {caravans} caravans went between {} and {}, most between {} and {}: {goods}. |
| realm/chronicle.rs | {} married {} and went to live at {}. |
| realm/chronicle.rs | {} and {} made common cause against {}. |
| realm/chronicle.rs | people |
| realm/chronicle.rs | {count} of the {who} fled {} for {} ({cause}). |
| realm/chronicle.rs | {count} of the {who} fled {} and were scattered ({cause}). |
| realm/chronicle.rs | Something woke in the deep: {}, a thing of {} {}. |
| realm/chronicle.rs | a beast |
| realm/chronicle.rs | underworld |
| realm/chronicle.rs | from the underworld |
| realm/chronicle.rs | in the deep caverns |
| realm/chronicle.rs | {} fell on {}: {dead} died. |
| realm/chronicle.rs | a beast |
| realm/culture.rs | put in the ground |
| realm/culture.rs | burned |
| realm/culture.rs | laid out under the sky |
| realm/culture.rs | kept in a hall of the dead |
| realm/culture.rs | bury their dead |
| realm/culture.rs | burn their dead |
| realm/culture.rs | lay their dead out under the sky |
| realm/culture.rs | keep their dead in a hall |
| realm/culture.rs | the {} |
| realm/culture.rs | the {people_name} of {site_name} |
| realm/figures.rs | elder |
| realm/figures.rs | maker |
| realm/figures.rs | healer |
| realm/figures.rs | priest |
| realm/figures.rs | warrior |
| realm/figures.rs | wanderer |
| realm/figures.rs | figu |
| realm/figures.rs | plague |
| realm/figures.rs | famine |
| realm/figures.rs | old age |
| realm/figures.rs | person |
| realm/figures.rs | lost when their home emptied |
| realm/figures.rs | realm |
| realm/figures.rs | its seat emptied |
| realm/figures.rs | its seat emptied |
| realm/figures.rs | its seat was taken in war |
| realm/language.rs | b |
| realm/language.rs | c |
| realm/language.rs | d |
| realm/language.rs | f |
| realm/language.rs | g |
| realm/language.rs | h |
| realm/language.rs | j |
| realm/language.rs | k |
| realm/language.rs | l |
| realm/language.rs | m |
| realm/language.rs | n |
| realm/language.rs | p |
| realm/language.rs | r |
| realm/language.rs | s |
| realm/language.rs | t |
| realm/language.rs | v |
| realm/language.rs | w |
| realm/language.rs | z |
| realm/language.rs | th |
| realm/language.rs | sh |
| realm/language.rs | ch |
| realm/language.rs | br |
| realm/language.rs | dr |
| realm/language.rs | gr |
| realm/language.rs | kr |
| realm/language.rs | tr |
| realm/language.rs | st |
| realm/language.rs | sk |
| realm/language.rs | sl |
| realm/language.rs | fl |
| realm/language.rs | gl |
| realm/language.rs | vr |
| realm/language.rs | kh |
| realm/language.rs | y |
| realm/language.rs | a |
| realm/language.rs | e |
| realm/language.rs | i |
| realm/language.rs | o |
| realm/language.rs | u |
| realm/language.rs | y |
| realm/language.rs | aa |
| realm/language.rs | ae |
| realm/language.rs | ai |
| realm/language.rs | au |
| realm/language.rs | ea |
| realm/language.rs | ei |
| realm/language.rs | ia |
| realm/language.rs | io |
| realm/language.rs | oo |
| realm/language.rs | ou |
| realm/language.rs | n |
| realm/language.rs | r |
| realm/language.rs | s |
| realm/language.rs | l |
| realm/language.rs | m |
| realm/language.rs | th |
| realm/language.rs | sk |
| realm/language.rs | x |
| realm/language.rs | nd |
| realm/language.rs | rn |
| realm/language.rs | st |
| realm/language.rs | k |
| realm/language.rs | t |
| realm/language.rs | d |
| realm/language.rs | g |
| realm/language.rs | ng |
| realm/language.rs | sh |
| realm/language.rs | rd |
| realm/language.rs | lang |
| realm/language.rs | word |
| realm/language.rs | {kind}:{n} |
| realm/live.rs | site |
| realm/map.rs | ocean |
| realm/map.rs | lake |
| realm/map.rs | ice |
| realm/map.rs | tundra |
| realm/map.rs | taiga |
| realm/map.rs | temperate forest |
| realm/map.rs | grassland |
| realm/map.rs | steppe |
| realm/map.rs | desert |
| realm/map.rs | savanna |
| realm/map.rs | rainforest |
| realm/map.rs | swamp |
| realm/map.rs | mountains |
| realm/peoples.rs | farmers |
| realm/peoples.rs | herders |
| realm/peoples.rs | hunters |
| realm/peoples.rs | fisherfolk |
| realm/peoples.rs | common |
| realm/peoples.rs | farming |
| realm/peoples.rs | herding |
| realm/peoples.rs | hunting |
| realm/peoples.rs | fishing |
| realm/peoples.rs | surface |
| realm/peoples.rs | common |
| realm/peoples.rs | uncommon |
| realm/peoples.rs | people |
| realm/peoples.rs | surface |
| realm/peoples.rs | common |
| realm/peoples.rs | uncommon |
| realm/peoples.rs | rare |
| realm/peoples.rs | herding |
| realm/peoples.rs | hunting |
| realm/peoples.rs | fishing |
| realm/peoples.rs | people |
| realm/relations.rs | worked stone and fungus |
| realm/relations.rs | ore |
| realm/relations.rs | tools and cloth |
| realm/relations.rs | hides and wool |
| realm/relations.rs | furs and meat |
| realm/relations.rs | fish |
| realm/relations.rs | grain |
| realm/relations.rs | {} for {} |
| realm/relations.rs | marr |
| realm/relations.rs | the realm of {} fell |
| realm/relations.rs | ally |
| realm/relations.rs | famine |
| realm/relations.rs | plague |
| realm/relations.rs | burned |
| realm/sites.rs | hamlet |
| realm/sites.rs | village |
| realm/sites.rs | town |
| realm/sites.rs | mine |
| realm/sites.rs | site |
| realm/sites.rs | rare |
| realm/sites.rs | burned |
| realm/sites.rs | legendary |
| realm/sites.rs | the seam gave out |
| realm/sites.rs | hunger emptied it |
| realm/sites.rs | they went back to their kin |
| realm/sites.rs | rare |
| realm/sites.rs | suffix |
| realm/stories.rs | battle |
| realm/stories.rs | hunger |
| realm/stories.rs | sickness |
| realm/stories.rs | war |
| realm/stories.rs | war |
| realm/stories.rs | war |
| realm/stories.rs | god:{domain} |
| realm/stories.rs | a place now forgotten |
| realm/stories.rs | their people |
| realm/stories.rs | their enemies |
| realm/stories.rs | At {site} the {us} beat the {foe}, and {h} fell winning it |
| realm/stories.rs | At {site} the {us} beat the {foe} |
| realm/stories.rs | At {site} the gods gave the {us} the day over the {foe} |
| realm/stories.rs | At {site} the {us} were beaten by the {foe} |
| realm/stories.rs | At {site} the {us} were sold to the {foe} by {t} |
| realm/stories.rs | At {site} the {us} were betrayed to the {foe} |
| realm/stories.rs | At {site} one of the {us} was lost to a hard time |
| realm/stories.rs | At {site} {} of the {us} were lost to a hard time |
| realm/stories.rs | {h} fell at {site} so the {us} could keep it |
| realm/stories.rs | At {site} the {us} lost what they had to the {foe} |
| realm/stories.rs | The {us} mourn {site} |
| realm/stories.rs | A curse fell on {site}: {} of the {us} who lived there were lost |
| realm/stories.rs | A curse fell on {site} and the {us} who lived there |
| realm/stories.rs | {h} led the {us} to found {site} |
| realm/stories.rs | The {us} went out and founded {site} |
| realm/stories.rs | The {us} were driven out to {site} |
| realm/war.rs | war |
| realm/war.rs | an old grudge over {place} |
| realm/war.rs | both had outgrown their country |
| realm/war.rs | both held that force answers force |
| realm/war.rs | a quarrel over the border |
| realm/war.rs | the realm of {} fell |
| realm/war.rs | peace was made |
| realm/war.rs | peace was made |
| realm/war.rs | fell at {place} |
| realm/war.rs | fell in battle |
| realm/war.rs | their home was taken by {} |
| realm/war.rs | its seat was taken by {} |
| realm/war.rs | burned in the war between {} and {} |
| save/migrate.rs | format 1 saves come from the pre-release build and cannot be loaded |
| save/migrate.rs | cannot migrate downward from {from} to {to} |
| save/migrate.rs | no migration step from format {v} to {} |
| save/mod.rs | world.bin |
| save/mod.rs | chronicle.sqlite |
| save/mod.rs | manifest.json |
| save/mod.rs | manifest.json |
| save/mod.rs | manifest missing |
| save/mod.rs | not an Ostrog save |
| save/mod.rs | save format {} is newer than this game understands ({}); update the game |
| save/mod.rs | world.bin |
| save/mod.rs | world.bin missing |
| save/mod.rs | chronicle.sqlite |
| save/mod.rs | chronicle missing |
| save/mod.rs | world.bin does not match manifest (corrupt or interrupted write) |
| save/mod.rs | chronicle.sqlite does not match manifest (corrupt or interrupted write) |
| save/mod.rs | chronicle.sqlite |
| save/mod.rs | the save's chronicle could not be read |
| save/mod.rs | chronicle is ahead of the world ({} > {}): the files are from different saves |
| save/mod.rs | world.bin |
| save/mod.rs | the save orders unknown recipe {id}; it was edited or comes from a newer game |
| save/mod.rs | manifest seed {} disagrees with world seed {} |
| save/mod.rs | manifest tick {} disagrees with world tick {} |
| save/mod.rs | chronicle.sqlite |
| save/mod.rs | the save's chronicle could not be read |
| save/mod.rs | chronicle is ahead of the world ({} > {}) |
| save/mod.rs | the chronicle stayed locked for a second |
| save/mod.rs | the save's path is not valid Unicode |
| save/mod.rs | file:// |
| save/mod.rs | %{b:02X} |
| save/mod.rs | ?mode=ro&immutable=1 |
| save/mod.rs | {}.{i}.hfsave |
| save/snapshot.rs | crate::policy::DecisionPolicy::is_baseline |
| save/snapshot.rs | crate::policy::deserialize |
| save/snapshot.rs | crate::storyteller::Storyteller::is_unread |
| systems/act.rs | path blocked |
| systems/act.rs | the shelter was no longer usable |
| systems/act.rs | did not arrive |
| systems/act.rs | selected water is unavailable |
| systems/act.rs | food gone |
| systems/act.rs | food moved |
| systems/act.rs | eat |
| systems/act.rs | nothing to gather |
| systems/act.rs | recognized a poisonous plant |
| systems/act.rs | forage |
| systems/act.rs | forage |
| systems/act.rs | {oname} was in the bed |
| systems/act.rs | the bed was taken |
| systems/act.rs | they left |
| systems/act.rs | a poisoning from {} |
| systems/act.rs | bed |
| systems/act.rs | hard ground |
| systems/act.rs | it was not there |
| systems/act.rs | food gone |
| systems/act.rs | food already claimed |
| systems/act.rs | they were gone |
| systems/act.rs | lost sight of the recipient |
| systems/act.rs | food already claimed |
| systems/act.rs | food moved |
| systems/act.rs | they had gone on |
| systems/act.rs | food gone |
| systems/act.rs | recognized a poisonous plant |
| systems/act.rs | conversation declined |
| systems/act.rs | conversation interrupted |
| systems/animals.rs | animals.wolf_leader_hunts_deer |
| systems/animals.rs | nearby person |
| systems/animals.rs | nearby predator |
| systems/animals.rs | carrion |
| systems/animals.rs | animals.pack_hunts |
| systems/animals.rs | brought down by wolves |
| systems/animals.rs | brought down by wolves |
| systems/animals.rs | taken by a wolf |
| systems/animals.rs | taken by a fox |
| systems/animals.rs | engulfed by {name} |
| systems/animals.rs | squeezed through |
| systems/animals.rs | climbed up |
| systems/animals.rs | climbed down |
| systems/animals.rs | squeezed through |
| systems/animals.rs | animals.hunts_at_night |
| systems/animals.rs | animals.breach_beast_hunts |
| systems/animals.rs | animals.crawler_hunts |
| systems/animals.rs | animals.blind_bear_hunts |
| systems/animals.rs | animals.bear_goes_for_someone |
| systems/animals.rs | animals.target_stands_ground |
| systems/animals.rs | mauled by a bear |
| systems/animals.rs | torn by the beast from below |
| systems/animals.rs | bitten by the pale crawler |
| systems/animals.rs | mauled by the blind bear of the deep |
| systems/animals.rs | seized by the cave crocodile |
| systems/animals.rs | bitten by a wolf |
| systems/animals.rs | animals.bear_breaks_bone |
| systems/animals.rs | after it went for {who} |
| systems/animals.rs | Great |
| systems/animals.rs | Big |
| systems/animals.rs | Broad |
| systems/animals.rs | Tall |
| systems/animals.rs | Huge |
| systems/animals.rs | Old |
| systems/animals.rs | Grey |
| systems/animals.rs | Black |
| systems/animals.rs | Old |
| systems/animals.rs | Torn |
| systems/animals.rs | Red |
| systems/animals.rs | Lame |
| systems/animals.rs | Scar |
| systems/animals.rs | Long |
| systems/animals.rs | White |
| systems/animals.rs | Hollow |
| systems/animals.rs | paw |
| systems/animals.rs | back |
| systems/animals.rs | hide |
| systems/animals.rs | claw |
| systems/animals.rs | maw |
| systems/animals.rs | paw |
| systems/animals.rs | back |
| systems/animals.rs | maw |
| systems/animals.rs | claw |
| systems/animals.rs | maw |
| systems/animals.rs | tail |
| systems/animals.rs | scale |
| systems/animals.rs | jaw |
| systems/animals.rs | jaw |
| systems/animals.rs | fang |
| systems/animals.rs | tooth |
| systems/animals.rs | coat |
| systems/animals.rs | ear |
| systems/animals.rs | flank |
| systems/animals.rs | a {kind} bigger than any {seen_by} had seen |
| systems/animals.rs | animals.old_age |
| systems/animals.rs | old age |
| systems/animals.rs | animals.breeds |
| systems/animals.rs | old age |
| systems/animals.rs | animals.slime_stays |
| systems/animals.rs | taken by a centipede |
| systems/arms.rs | of unknown make |
| systems/arms.rs | brought down game |
| systems/arms.rs | fed its people through a winter of hunts |
| systems/arms.rs | was a hunter's spear twenty times over |
| systems/arms.rs | drew a stranger's blood |
| systems/arms.rs | was raised against strangers five times |
| systems/arms.rs | held off raiders ten times |
| systems/arms.rs | turned a blow meant for its wearer |
| systems/arms.rs | took five blows and held |
| systems/arms.rs | took ten blows and held |
| systems/arms.rs | worn out |
| systems/beliefs.rs | starvation |
| systems/bring.rs | take what they picked to the store |
| systems/captive_rescue.rs | to go after one carried off to {} |
| systems/captive_rescue.rs | set out {label} |
| systems/captive_rescue.rs | at {}: found {} {}, who chose to stay |
| systems/captive_rescue.rs | married there |
| systems/captive_rescue.rs | living there as one of them |
| systems/captive_rescue.rs | at {}: heard that {} had died, and turned for home with word of it |
| systems/captive_rescue.rs | at {}: the one they came for was not there |
| systems/captive_rescue.rs | at {}: watched, counted about {} there, saw {} alive, and turned for home with word of where |
| systems/captive_rescue.rs | spoke for them, with food to offer |
| systems/captive_rescue.rs | crept in |
| systems/captive_rescue.rs | fought their way in |
| systems/captive_rescue.rs | at {}: {} and brought {} out |
| systems/captive_rescue.rs | at {}: {} and could not get {} out |
| systems/captive_rescue.rs | captive_rescue.captive_life |
| systems/captive_rescue.rs | illness among those who held them |
| systems/captive_rescue.rs | captive_rescue.slip_away.try |
| systems/captive_rescue.rs | captive_rescue.slip_away.through |
| systems/captive_rescue.rs | captive_rescue.slip_away.lost |
| systems/captive_rescue.rs | lost on the road |
| systems/captive_rescue.rs | captive_rescue.taken_in |
| systems/captive_rescue.rs | them |
| systems/captive_rescue.rs | captive_rescue.pass_word |
| systems/captive_rescue.rs | captive_rescue.ask_at |
| systems/captive_rescue.rs | captive_rescue.ask_at.rival |
| systems/captive_rescue.rs | captive_rescue.married_in |
| systems/captive_rescue.rs | captive_rescue.let_go |
| systems/childhood.rs | childhood.step |
| systems/combat.rs | on the hunt |
| systems/combat.rs | combat.blow_lands |
| systems/combat.rs | combat.armour_turns_blow |
| systems/combat.rs | combat.unarmed_cuts |
| systems/combat.rs | by a spear {why} |
| systems/combat.rs | fighting off a beast |
| systems/combat.rs | killed |
| systems/combat.rs | {how} by {name} |
| systems/combat.rs | torn by a beast in the night |
| systems/conscience.rs | after the quarrel |
| systems/conscience.rs | by their own blow |
| systems/conscience.rs | regretted quarrelling with {name} |
| systems/conscience.rs | {name} was {} {} |
| systems/conscience.rs | all along |
| systems/conscience.rs | told themselves {name} had it coming |
| systems/conscience.rs | {name} was {}{}, but they would not own the quarrel |
| systems/conscience.rs |  {t} |
| systems/crafts.rs | worked out by trying |
| systems/crafts.rs | does not trust {teacher_name} |
| systems/crafts.rs | remembers {teacher_name} too well |
| systems/crafts.rs | would rather not be tied to a bench |
| systems/crafts.rs | will not work beside {teacher_name} all day |
| systems/crafts.rs | dead |
| systems/crafts.rs | gone to {} |
| systems/crafts.rs | gone from the region |
| systems/crafts.rs | gone |
| systems/crafts.rs | refused to learn {} from {} |
| systems/crafts.rs | taught by {} |
| systems/culture.rs | how their people tell it: {telling} |
| systems/culture.rs | one who is gone |
| systems/culture.rs | how {dname} {said} |
| systems/culture.rs | told by {tname} at the hearth |
| systems/culture.rs | the tale that {} |
| systems/culture.rs | how they came to hold that {} |
| systems/culture.rs | what they remember of the other side of the portal |
| systems/culture.rs | Since the night {tname} told {what} by the hearth, we gather there at dusk. |
| systems/culture.rs | hold that {} |
| systems/culture.rs | first |
| systems/culture.rs | second |
| systems/culture.rs | third |
| systems/culture.rs | fourth |
| systems/culture.rs | fifth |
| systems/culture.rs | {n}th |
| systems/culture.rs | starvation |
| systems/culture.rs | ale |
| systems/culture.rs | berry wine |
| systems/culture.rs | drunk |
| systems/culture.rs | kept the region fed |
| systems/culture.rs | stood against strangers |
| systems/culture.rs | saw the dead laid to rest |
| systems/culture.rs | stood by the hurt and the lonely |
| systems/decide.rs | someone |
| systems/decide.rs | search_for_the_lost |
| systems/decide.rs | look for the missing on less explored ground near {at} |
| systems/decide.rs | search_for_the_lost |
| systems/decide.rs | go looking for one of the lost near {at} |
| systems/decide.rs | food |
| systems/decide.rs | go_for_meals |
| systems/decide.rs | eat the {kind} at {at} |
| systems/decide.rs | go_for_meals |
| systems/decide.rs | gather food at {at} |
| systems/decide.rs | sleep |
| systems/decide.rs | sleep in the bed at {at} |
| systems/decide.rs | sleep |
| systems/decide.rs | sleep under cover at {at} |
| systems/decide.rs | sleep |
| systems/decide.rs | sleep where they are |
| systems/decide.rs | keep_watch |
| systems/decide.rs | keep the night watch at {at} |
| systems/decide.rs | talk |
| systems/decide.rs | talk with {} |
| systems/decide.rs | bring_news |
| systems/decide.rs | find {} and tell them |
| systems/decide.rs | wander |
| systems/decide.rs | wander toward {at} |
| systems/decide.rs | visit_home |
| systems/decide.rs | revisit the old camp at {at} |
| systems/decide.rs | investigate |
| systems/decide.rs | {} at {at} |
| systems/decide.rs | keep_together |
| systems/decide.rs | walk with a purpose to {at} |
| systems/decide.rs | stock_the_store |
| systems/decide.rs | gather a promised portion at {at} |
| systems/decide.rs | stock_the_store |
| systems/decide.rs | gather for the store at {at} |
| systems/decide.rs | rest_a_moment |
| systems/decide.rs | rest a moment |
| systems/decide.rs | work |
| systems/decide.rs | work |
| systems/decide.rs | work: {what} |
| systems/decide.rs | cool_off |
| systems/decide.rs | rest out of the heat at {at} |
| systems/decide.rs | keep_warm |
| systems/decide.rs | get warm or under a roof at {at} |
| systems/decide.rs | keep_warm |
| systems/decide.rs | light a fire at {at} |
| systems/decide.rs | fight_fire |
| systems/decide.rs | fight the fire at {at} by {} |
| systems/decide.rs | flee_fire |
| systems/decide.rs | get away from the fire to {at} |
| systems/decide.rs | tend |
| systems/decide.rs | tend {} |
| systems/decide.rs | confront |
| systems/decide.rs | go after {} |
| systems/decide.rs | welcome |
| systems/decide.rs | go out to the strangers' camp at {at} |
| systems/decide.rs | study |
| systems/decide.rs | study the old thing at {at} |
| systems/decide.rs | thing |
| systems/decide.rs | chore |
| systems/decide.rs | mend the worn {what} at {at} |
| systems/decide.rs | chore |
| systems/decide.rs | carry spoiled food from {at} to the midden at {to} |
| systems/decide.rs | chore |
| systems/decide.rs | take what they picked to the store at {to} |
| systems/decide.rs | chore |
| systems/decide.rs | mend the worn tool at {at} |
| systems/decide.rs | chore |
| systems/decide.rs | sweep the floor of the house at {at} |
| systems/decide.rs | avenge |
| systems/decide.rs | go after {} |
| systems/decide.rs | answer_a_cry |
| systems/decide.rs | go toward {}'s cry |
| systems/decide.rs | hearth |
| systems/decide.rs | sit at the hearth at {at} |
| systems/decide.rs | study_the_stone |
| systems/decide.rs | sit by the portal stone at {at} |
| systems/decide.rs | drink |
| systems/decide.rs | drink at {at} |
| systems/decide.rs | visit_grave |
| systems/decide.rs | stand at {}'s grave at {at} |
| systems/decide.rs | look_at_grave |
| systems/decide.rs | go and see whose grave is at {at} |
| systems/decide.rs | give_food |
| systems/decide.rs | take food to {} |
| systems/decide.rs | fetch_treasure |
| systems/decide.rs | fetch back their treasure at {at} |
| systems/decide.rs | a cry from one of their own |
| systems/decide.rs | interrupted by {by} |
| systems/decide.rs | interrupted by {by} |
| systems/decide.rs | plan or reservation unavailable |
| systems/decide.rs | ambition |
| systems/decide.rs | unfinished intention |
| systems/decide.rs | anticipated cost |
| systems/decide.rs | experience |
| systems/decide.rs | personal strategy |
| systems/decide.rs | {name} {delta:+.3} |
| systems/decide.rs | estimated {} min, risk {:.0}% |
| systems/decide.rs | wanted a change after repeated successes |
| systems/decide.rs | tried a close alternative |
| systems/decide.rs | went for {} |
| systems/decide.rs | remembering good meals of it |
| systems/decide.rs | though not fond of it |
| systems/decide.rs | went to greet {name}, back from the road |
| systems/decide.rs | glad to see them home |
| systems/decide.rs | sought out {name} |
| systems/decide.rs | a good friend |
| systems/decide.rs | went after the strangers |
| systems/decide.rs | campfire fuel |
| systems/decide.rs | lit a small fire |
| systems/decide.rs | cold, with no fire or roof to go to |
| systems/decide.rs | went out to the strangers' camp |
| systems/decide.rs | someone |
| systems/decide.rs | set out to look for {name} |
| systems/decide.rs | word came they were seen that way |
| systems/decide.rs | nobody else was doing anything |
| systems/decide.rs | they knew how, and believe {} |
| systems/decide.rs | they knew how |
| systems/decide.rs | went to fight the fire by {} |
| systems/decide.rs | went after {bname} |
| systems/decide.rs | it has hurt {hurt} people |
| systems/decide.rs | interrupted |
| systems/decide.rs | needs break |
| systems/decide.rs | a fire in sight |
| systems/decide.rs | a fight in sight |
| systems/decide.rs | a raider in sight |
| systems/decide.rs | someone dear home from the road |
| systems/decide.rs | something better to do |
| systems/decide.rs | starving |
| systems/decide.rs | parched |
| systems/decide.rs | exhausted |
| systems/decide.rs | cold in their sleep |
| systems/decide.rs | freezing |
| systems/decide.rs | a pressing need |
| systems/decide.rs | {}h {:02}m from now |
| systems/decide.rs | found no way to ({x},{y},{z}); not trying it again for {when} |
| systems/decide.rs | found no drink standing at ({x},{y},{z}); not going there for water for {when} |
| systems/decide.rs | gave up on {} for now; back to it {when} |
| systems/decide.rs | set out to fish on the ice |
| systems/decide.rs | though afraid of it, with nothing else to eat |
| systems/decide.rs | found |
| systems/decide.rs | wet_route_rejected |
| systems/decide.rs | no_path |
| systems/decide.rs | wet_route_rejected |
| systems/decide.rs | no path |
| systems/decide.rs | the stores are ours |
| systems/decide.rs | decide.choose_band |
| systems/decide.rs | failed |
| systems/decide.rs | no wood source remains |
| systems/decide.rs | work busy |
| systems/decide.rs | work not planned |
| systems/decide.rs | working |
| systems/decide.rs | found |
| systems/decide.rs | no_path |
| systems/decide.rs | no path |
| systems/decide.rs | started |
| systems/decide.rs | ran toward {name}'s cry |
| systems/decide.rs | their child cried out |
| systems/decide.rs | someone dear to them cried out |
| systems/decide.rs | no way there they know of |
| systems/decide.rs | no way there they know of |
| systems/decide.rs | no way there they know of |
| systems/decide.rs | in the flood's way |
| systems/decide.rs | found no way there lately |
| systems/decide.rs | recent failed approach |
| systems/decide.rs | the ground there is under water |
| systems/decide.rs | someone else is already at it |
| systems/decide.rs | off work since they broke down |
| systems/decide.rs | weighs nothing now |
| systems/decide.rs | target |
| systems/decide.rs | aim |
| systems/decide.rs | belief |
| systems/decide.rs | duration_ticks |
| systems/decide.rs | risk |
| systems/decide.rs | rejected |
| systems/decide.rs | base |
| systems/decide.rs | emotion |
| systems/decide.rs | gate |
| systems/decide.rs | learned |
| systems/decide.rs | fear |
| systems/decide.rs | mood |
| systems/decide.rs | temperament |
| systems/decide.rs | vocation |
| systems/decide.rs | terms |
| systems/decide.rs | recall |
| systems/decide.rs | hunger |
| systems/decide.rs | thirst |
| systems/decide.rs | tiredness |
| systems/decide.rs | days of food in store |
| systems/decide.rs | exposed to rain |
| systems/decide.rs | night near with no bed or roof |
| systems/decide.rs | arrival urge |
| systems/decide.rs | leisure weight |
| systems/decide.rs | nothing |
| systems/expedition.rs | to trade {} at {} |
| systems/expedition.rs | to find {} |
| systems/expedition.rs | to fetch {} from {} |
| systems/expedition.rs | to go after one carried off to {} |
| systems/expedition.rs | set out {label} |
| systems/expedition.rs | nobody came to the gathering; the journey was given up |
| systems/expedition.rs | returned |
| systems/expedition.rs | home, day |
| systems/expedition.rs | day |
| systems/expedition.rs | {} {}: robbed on the road, lost {} {} |
| systems/expedition.rs | {} {}: waylaid, but had nothing to take |
| systems/expedition.rs | {} {}: a fall on bad ground hurt {} |
| systems/expedition.rs | {} {}: lost the way in fog |
| systems/expedition.rs | expedition.travel_day |
| systems/expedition.rs | day {}: {} was lost on the road |
| systems/expedition.rs | expedition.travel_day.2 |
| systems/expedition.rs | {} {}: {} gathered {} {} by the way |
| systems/expedition.rs | at {}: nothing left to trade |
| systems/expedition.rs | at {}: traded {} {} for {} |
| systems/expedition.rs | nothing |
| systems/expedition.rs | reached {}, a {}: they have {} |
| systems/expedition.rs | found the road again |
| systems/expedition.rs | expedition.travel_day.3 |
| systems/expedition.rs | no food and no road; nothing more was heard |
| systems/expedition.rs | lost on the road |
| systems/expedition.rs | caravan |
| systems/expedition.rs | lost |
| systems/expedition.rs | robbed |
| systems/expedition.rs | hurt |
| systems/expedition.rs | the road to {site_name} |
| systems/feel.rs | born |
| systems/feel.rs | joined |
| systems/feel.rs | recovered |
| systems/feel.rs | returned |
| systems/feel.rs | came_back |
| systems/feel.rs | paired |
| systems/feel.rs | raided |
| systems/feel.rs | strangers_sighted |
| systems/feel.rs | besieged |
| systems/feel.rs | captured |
| systems/feel.rs | rose |
| systems/feel.rs | breached |
| systems/feel.rs | cavern_found |
| systems/feel.rs | shifted |
| systems/fuel.rs | hearth fuel |
| systems/fuel.rs | lamp fuel |
| systems/hazards.rs | spread |
| systems/hazards.rs | spreading to the houses |
| systems/hazards.rs | roof |
| systems/hazards.rs | the  |
| systems/hazards.rs | burned |
| systems/hazards.rs | the  |
| systems/hazards.rs | burned |
| systems/hazards.rs | hazards.fire_step |
| systems/hazards.rs | from the hearth |
| systems/hazards.rs | hazards.fire_step.2 |
| systems/hazards.rs | hazards.fire_step.3 |
| systems/hazards.rs | by lightning |
| systems/hazards.rs | hazards.fire_step.4 |
| systems/hazards.rs | spread |
| systems/hazards.rs | in the fire |
| systems/hazards.rs | in the fire |
| systems/hazards.rs | made for higher ground |
| systems/hazards.rs | the water was rising |
| systems/hazards.rs | responded to dangerous water by moving to safety |
| systems/hazards.rs | they noticed dangerous water |
| systems/hazards.rs | drowned in the flood |
| systems/hazards.rs | drowned in the flooded workings |
| systems/hazards.rs | from the cold |
| systems/hazards.rs | froze |
| systems/hazards.rs | below ground |
| systems/hazards.rs | hearth |
| systems/hazards.rs | roofed, no hearth |
| systems/hazards.rs | roofed, open side |
| systems/hazards.rs | tent/nest |
| systems/hazards.rs | open |
| systems/health.rs | human |
| systems/health.rs | hollin |
| systems/health.rs | head ({} lost) |
| systems/health.rs | starving |
| systems/health.rs | starving |
| systems/health.rs | starving |
| systems/health.rs | drying out |
| systems/health.rs | {}, {why} |
| systems/health.rs | bled out |
| systems/health.rs | poisoning |
| systems/health.rs | fever |
| systems/health.rs | bled out |
| systems/health.rs | fever |
| systems/health.rs | taken to save them |
| systems/health.rs | a made limb |
| systems/health.rs | a wooden leg |
| systems/health.rs | a wooden hand |
| systems/learn.rs | from watching {dname} |
| systems/learn.rs | from watching {dname} |
| systems/life.rs | worn out |
| systems/life.rs | worn |
| systems/life.rs | starvation |
| systems/life.rs | thirst |
| systems/life.rs | of unknown make |
| systems/life.rs | was given by {} at a pairing |
| systems/life.rs | life.births |
| systems/life.rs | life.aging |
| systems/life.rs | old age |
| systems/life.rs | none of their own people |
| systems/midden.rs | carry spoiled food to the midden |
| systems/moods.rs | as {master}, {craft}, taught them |
| systems/moods.rs | smith |
| systems/moods.rs | remembering {child}, their child |
| systems/moods.rs | remembering {sibling}, who died of {cause} |
| systems/moods.rs | remembering {parent}, who died of {cause} |
| systems/moods.rs | remembering {name}, who died of {cause} |
| systems/moods.rs | remembering {name}, who died here |
| systems/moods.rs | moods.step |
| systems/moods.rs | made in a fey mood, {} |
| systems/moods.rs | a figure of {}, made in a fey mood, {} |
| systems/movement.rs | fell through the floor |
| systems/movement.rs | slipped going down and fell |
| systems/movement.rs | movement.fall |
| systems/movement.rs | fell |
| systems/movement.rs | movement.fall.2 |
| systems/moving.rs | old age |
| systems/moving.rs | strangers from {} took from the store |
| systems/moving.rs | the rock came down |
| systems/moving.rs | the deep broke through |
| systems/moving.rs | of  |
| systems/moving.rs | {name} died {how} |
| systems/moving.rs | {name} was {how} |
| systems/moving.rs | beyond the region |
| systems/moving.rs |  died  |
| systems/moving.rs |  was  |
| systems/moving.rs | no water within a long walk of home, and the well they dug found none |
| systems/moving.rs | {}: {} hard things in two seasons |
| systems/moving.rs | to move camp to a better place in the region |
| systems/moving.rs | to leave the region |
| systems/moving.rs | went with {leader_name} |
| systems/moving.rs | thinks well of {leader_name} |
| systems/moving.rs | has had enough of this place |
| systems/moving.rs | stayed |
| systems/moving.rs | will not leave the graves of their own |
| systems/moving.rs | does not trust {leader_name} |
| systems/moving.rs | this is home |
| systems/moving.rs | saw no reason to go |
| systems/moving.rs | four |
| systems/moving.rs | five |
| systems/moving.rs | six |
| systems/moving.rs | seven |
| systems/moving.rs | eight |
| systems/moving.rs | nine |
| systems/moving.rs | ten |
| systems/moving.rs | left the region for {to} |
| systems/moving.rs | #last |
| systems/moving.rs | died out |
| systems/moving.rs | died out ({d}) |
| systems/moving.rs | {}: they {how}. |
| systems/moving.rs |  /  |
| systems/perceive.rs | item |
| systems/perceive.rs | food |
| systems/perceive.rs | meal |
| systems/perceive.rs | stench |
| systems/perceive.rs | fruit |
| systems/perceive.rs | structure |
| systems/perceive.rs | fruit |
| systems/perceive.rs | creature |
| systems/perceive.rs | creature |
| systems/perceive.rs | activity |
| systems/perceive.rs | water |
| systems/perceive.rs | water |
| systems/perceive.rs | old age |
| systems/perceive.rs | starvation |
| systems/perceive.rs | thirst |
| systems/perceive.rs | fever |
| systems/perceive.rs | poisoning |
| systems/perceive.rs | bled out |
| systems/perceive.rs | froze |
| systems/perceive.rs | turned to stone |
| systems/perceive.rs | cry · low interest |
| systems/perceive.rs | cry · curiosity |
| systems/perceive.rs | cry · concern |
| systems/perceive.rs | cry |
| systems/perceive.rs | cry |
| systems/perceive.rs | singing |
| systems/perceive.rs | workshop |
| systems/plants.rs | plants.step |
| systems/projects.rs | a carpenter's bench |
| systems/projects.rs | a loom |
| systems/projects.rs | a smelter |
| systems/projects.rs | an anvil |
| systems/projects.rs | a kiln |
| systems/projects.rs | a workshop |
| systems/projects.rs | carve |
| systems/projects.rs | brew |
| systems/projects.rs | workshops |
| systems/projects.rs | journey |
| systems/projects.rs | arms |
| systems/projects.rs | home |
| systems/projects.rs | shelter |
| systems/projects.rs | wall |
| systems/projects.rs | shrine |
| systems/projects.rs | well |
| systems/projects.rs | channel |
| systems/projects.rs | move |
| systems/projects.rs | , as {n} taught them |
| systems/projects.rs | the way of {}, as {} did it |
| systems/projects.rs | remembers it: {line} |
| systems/projects.rs | is the last who knows it: {line} |
| systems/projects.rs | to carve it into a wall |
| systems/projects.rs | holds that {}{} |
| systems/projects.rs | to brew from the full store |
| systems/projects.rs | the carpenter |
| systems/projects.rs | the smith |
| systems/projects.rs | the smith |
| systems/projects.rs | learned the craft from {master}, {craft} |
| systems/projects.rs | is a good hand at {} |
| systems/projects.rs | building |
| systems/projects.rs | making things |
| systems/projects.rs | to build {} |
| systems/projects.rs | holds that {}{}, with strangers from {band} taking from the store |
| systems/projects.rs | to make spears |
| systems/projects.rs | {why}; {name} has {} to spare |
| systems/projects.rs | to fetch {} from {name} |
| systems/projects.rs | thinks {name} will pay for their {} |
| systems/projects.rs | projects.journey |
| systems/projects.rs | wants to see what lies at {name} |
| systems/projects.rs | to lead a party out of the region |
| systems/projects.rs | slept on the ground, {everyone} of them and {places} places to sleep |
| systems/projects.rs | caught in the rain, {everyone} of them and {places} places to sleep |
| systems/projects.rs | , little building stock and more practice mining than building |
| systems/projects.rs | to build {} |
| systems/projects.rs | took from the store |
| systems/projects.rs | strangers from  |
| systems/projects.rs |  took from the store |
| systems/projects.rs | holds that {}{}, with strangers from {band} taking from the store |
| systems/projects.rs | is a careful one, with strangers from {band} taking from the store |
| systems/projects.rs | to dig a shelter for the stores |
| systems/projects.rs | took from the store |
| systems/projects.rs | strangers from  |
| systems/projects.rs |  took from the store |
| systems/projects.rs | strangers are a danger |
| systems/projects.rs | beyond the region |
| systems/projects.rs | holds that {}{}, with strangers from {band} taking from the store |
| systems/projects.rs | is a careful one, with strangers from {band} taking from the store |
| systems/projects.rs | to raise a wall round the houses |
| systems/projects.rs | remembers the shrine they had: {why} |
| systems/projects.rs | holds that {}{}, and the observances want a place |
| systems/projects.rs | to raise a shrine |
| systems/projects.rs | the nearest water is {d} paces from home |
| systems/projects.rs | there is no water within a long walk of home |
| systems/projects.rs | to dig a well |
| systems/projects.rs | the field is dry and water lies {} paces off |
| systems/projects.rs | to dig a channel to the field |
| systems/projects.rs | the walls want stone and no rock face is within reach |
| systems/projects.rs | the building wants timber and no tree stands within reach |
| systems/rescue.rs | climbed down |
| systems/rescue.rs | there was no other way home |
| systems/rescue.rs | lifted {name} down |
| systems/rescue.rs | {name} could not climb down alone |
| systems/rites.rs | nobody of their people was left |
| systems/rites.rs | nobody came to them in a day |
| systems/rites.rs | snow spoiled the pyre |
| systems/rites.rs | snow hampered the burial |
| systems/rites.rs | snow marred the rite |
| systems/rites.rs | the rain put out the fire |
| systems/rites.rs | rain hampered the burial |
| systems/rites.rs | rain marred the rite |
| systems/rites.rs | nobody came to stand with them |
| systems/rites.rs | a word was said wrong |
| systems/rites.rs | marred |
| systems/rites.rs | fitting |
| systems/rites.rs | {} stood with them |
| systems/rites.rs | plain |
| systems/rites.rs | plain |
| systems/settlement.rs | , dug down into the ground for want of a rock face |
| systems/settlement.rs | , and no rock face near to dig into nor ground to dig down |
| systems/settlement.rs | added to |
| systems/settlement.rs | marked out |
| systems/settlement.rs | gave up on the {} |
| systems/settlement.rs | found no place for it on their own ground |
| systems/settlement.rs | upper room for {} |
| systems/settlement.rs | walls up |
| systems/settlement.rs | mended |
| systems/settlement.rs | roofed |
| systems/settlement.rs | roofed |
| systems/settlement.rs | upper room roofed; a way of building upward was learned |
| systems/settlement.rs | east |
| systems/settlement.rs | west |
| systems/settlement.rs | south |
| systems/settlement.rs | north |
| systems/settlement.rs | a need for another room |
| systems/settlement.rs | We build upward when another room is needed, as the upper room at {origin} proved for {why}. |
| systems/settlement.rs | We {label}, as our first house was built. |
| systems/society.rs | society.newcomers |
| systems/society.rs | society.newcomers.2 |
| systems/society.rs | stay in the region |
| systems/society.rs | no parent is leaving with them |
| systems/society.rs | stay in the region |
| systems/society.rs | found no way out |
| systems/society.rs | carried off |
| systems/society.rs | they hold that other kinds are best kept apart, and most here are {plural} |
| systems/society.rs | strangers are not taken in |
| systems/society.rs | there is not enough food to share |
| systems/society.rs | hunger and bad blood |
| systems/society.rs | bad blood between the factions |
| systems/society.rs | society.split_off |
| systems/society.rs | {:?} a{} b{} |
| systems/society.rs | trade |
| systems/society.rs | nothing |
| systems/society.rs | trade |
| systems/society.rs | {back} {} |
| systems/society.rs | {moved} {} |
| systems/society.rs | trade |
| systems/spoil.rs | rotted |
| systems/spoil.rs | {n} {k} |
| systems/strain.rs | hunger |
| systems/strain.rs | thirst |
| systems/strain.rs | weariness |
| systems/strain.rs | cold |
| systems/strain.rs | loneliness |
| systems/strain.rs | discomfort |
| systems/strain.rs | hunger |
| systems/strain.rs | from {} |
| systems/strain.rs | because they were {} |
| systems/strain.rs | from {n} |
| systems/strain.rs | eaten in a binge |
| systems/strain.rs | set by {name} in a rage |
| systems/strain.rs | wondered where {who} is |
| systems/strain.rs | the rest of the party is not here |
| systems/strain.rs | starting a fight |
| systems/strain.rs | in a fight |
| systems/strain.rs | in a fight |
| systems/strain.rs | {}'s {} |
| systems/strain.rs | breaking the {label} |
| systems/weather.rs | rain |
| systems/weather.rs | snow |
| systems/weather.rs | a storm |
| systems/weather.rs | fog came down |
| systems/weather.rs | the fog lifted |
| systems/weather.rs | the storm passed |
| systems/weather.rs | the snow stopped |
| systems/weather.rs | the rain stopped |
| systems/work.rs | work order gone |
| systems/work.rs | the lamp cannot be lit |
| systems/work.rs | the prey is gone |
| systems/work.rs | the beast wandered off |
| systems/work.rs | the prey got away |
| systems/work.rs | cannot reach the prey |
| systems/work.rs | the site or need has changed |
| systems/work.rs | the site or need has changed |
| systems/work.rs | path blocked |
| systems/work.rs | path blocked |
| systems/work.rs | found len {} |
| systems/work.rs | unreachable |
| systems/work.rs | budget |
| systems/work.rs | found len {} via {} |
| systems/work.rs | unreachable |
| systems/work.rs | budget |
| systems/work.rs | z{z}:{:?} |
| systems/work.rs |   big-budget A*: {big}; reverse: {back}; column at goal {col:?} |
| systems/work.rs | cannot reach |
| systems/work.rs | item gone |
| systems/work.rs | item moved |
| systems/work.rs | the field needs the remaining seed |
| systems/work.rs | no household to fetch for |
| systems/work.rs | no water to fetch |
| systems/work.rs | cannot use the midden |
| systems/work.rs | not at the drop point |
| systems/work.rs | the picked-up load is gone |
| systems/work.rs | nothing carried |
| systems/work.rs | no carried load will do |
| systems/work.rs | cannot tell which carried load to drop |
| systems/work.rs | site gone |
| systems/work.rs | the fire cannot take this fuel |
| systems/work.rs | no workbench for splitting wood |
| systems/work.rs | the site takes none of this load |
| systems/work.rs | delivered |
| systems/work.rs | the stockpile can no longer take this load |
| systems/work.rs | the site or need has changed |
| systems/work.rs | the site or need has changed |
| systems/work.rs | cannot reach |
| systems/work.rs | the prey is gone |
| systems/work.rs | not at the site |
| systems/work.rs | the tool or workbench is unavailable |
| systems/work.rs | no workbench for splitting wood |
| systems/work.rs | the patch no longer needs clearing |
| systems/work.rs | the patch is no longer available |
| systems/work.rs | the field or seed has changed |
| systems/work.rs | the hearth has changed |
| systems/work.rs | the ingredient is gone |
| systems/work.rs | the workstation is gone |
| systems/work.rs | not at the site |
| systems/work.rs | failed |
| systems/work.rs | the fire is out |
| systems/work.rs | materials missing |
| systems/work.rs | not at the site |
| systems/work.rs | failed |
| systems/work.rs | no wood source remains |
| systems/work.rs | work.run |
| systems/work.rs | from a slipped axe |
| systems/work.rs | from falling stone |
| systems/work.rs | at the building site |
| systems/work.rs | no smelter for this batch |
| systems/work.rs | the site or need has changed |
| systems/work.rs | completed |
| systems/work.rs | effect applied |
| systems/work.rs | failed |
| systems/work.rs | effect rejected |
| systems/work.rs | building |
| systems/work.rs | digging |
| systems/work.rs | the old region |
| systems/work.rs | work.study |
| systems/work.rs | studying the {what} left at {site} |
| systems/work.rs | work.roof_allows_cut |
| systems/work.rs | cannot reach |
| systems/work.rs | cannot reach the prey |
| systems/work.rs | path blocked |
| systems/work.rs | the site or need has changed |
| systems/work.rs | failed |
| systems/work.rs | from a boar's tusk |
| systems/work.rs | from a wolf's bite |
| systems/work.rs | from a bear |
| systems/work.rs | boar |
| systems/work.rs | wolf |
| systems/work.rs | bear |
| systems/work.rs | tend cycle |
| systems/work.rs | poultice |
| systems/work.rs | chop |
| systems/work.rs | mine |
| systems/work.rs | iron ore |
| systems/work.rs | mine |
| systems/work.rs | copper ore |
| systems/work.rs | mine |
| systems/work.rs | mine |
| systems/work.rs | coal |
| systems/work.rs | mine |
| systems/work.rs | mine |
| systems/work.rs | rough gems |
| systems/work.rs | mine |
| systems/work.rs | {f} here |
| systems/work.rs | {}, a cavern grown with pale fungus{} |
| systems/work.rs |  around a still pool |
| systems/work.rs | a cave |
| systems/work.rs | dig |
| systems/work.rs | a way down |
| systems/work.rs | sown |
| systems/work.rs | dig |
| systems/work.rs | harvest |
| systems/work.rs | beating at a fire |
| systems/work.rs | poultice |
| systems/work.rs | {n} {} |
| systems/work.rs |  and  |
| systems/work.rs | craft |
| systems/work.rs | craft |
| systems/work.rs | set with a {gem_name} |
| systems/work.rs | cook |
| systems/work.rs | cook |
| systems/work.rs | work.apply_effect.2 |
| systems/work.rs | hunted |
| systems/work.rs | hunt |
| systems/work.rs | hunt |
| systems/work.rs | set about putting a lamp where they work below |
| systems/work.rs | because it is too dark down there to see the rock |
| systems/decide/deliberation.rs | heard |
| systems/decide/deliberation.rs | at |
| systems/decide/deliberation.rs | pull |
| systems/decide/deliberation.rs | key |
| systems/decide/deliberation.rs | at |
| systems/decide/deliberation.rs | seen |
| systems/decide/deliberation.rs | confidence |
| systems/decide/deliberation.rs | reported_by |
| view/alive.rs | died |
| view/alive.rs | captured |
| view/alive.rs | broke |
| view/alive.rs | exiled |
| view/alive.rs | born |
| view/alive.rs | paired |
| view/alive.rs | returned |
| view/alive.rs | drowned |
| view/alive.rs | thirst |
| view/alive.rs | froze |
| view/alive.rs | through the ice |
| view/alive.rs | sociability |
| view/alive.rs | industry |
| view/alive.rs | curiosity |
| view/alive.rs | caution |
| view/alive.rs | warmth |
| view/alive.rs | cheerfulness |
| view/alive.rs | order |
| view/alive.rs | independence |
| view/alive.rs | rest_hours |
| view/alive.rs | bad_weather |
| view/alive.rs | tired |
| view/alive.rs | no_open_work |
| view/alive.rs | work_out_of_reach |
| view/alive.rs | work_waiting_on_materials |
| view/alive.rs | work_open_unchosen |
| view/alive.rs | night |
| view/alive.rs | morning |
| view/alive.rs | afternoon |
| view/alive.rs | evening |
| view/alive.rs | idle |
| view/alive.rs | stand loop with a glance |
| view/alive.rs | walk |
| view/alive.rs | going |
| view/alive.rs | stand loop with a glance |
| view/alive.rs | walk |
| view/alive.rs | eating |
| view/alive.rs | eating cycle |
| view/alive.rs | walk |
| view/alive.rs | foraging |
| view/alive.rs | stoop cycle |
| view/alive.rs | walk |
| view/alive.rs | sleeping |
| view/alive.rs | sleep, breathing and stirring |
| view/alive.rs | walk |
| view/alive.rs | talking |
| view/alive.rs | talking cycle |
| view/alive.rs | walk |
| view/alive.rs | loitering |
| view/alive.rs | stand loop with a glance |
| view/alive.rs | walk |
| view/alive.rs | wandering |
| view/alive.rs | stand loop with a glance |
| view/alive.rs | walk |
| view/alive.rs | working |
| view/alive.rs | see `work_drawn`; stand loop when not at the work step |
| view/alive.rs | walk, or carry cycle |
| view/alive.rs | drinking |
| view/alive.rs | drinking cycle |
| view/alive.rs | walk |
| view/alive.rs | down |
| view/alive.rs | standing loop until OST-842 adds a lying pose (not standing at ease) |
| view/alive.rs | walk |
| view/alive.rs | swing |
| view/alive.rs | tool |
| view/alive.rs | swing |
| view/alive.rs | sledgehammer |
| view/alive.rs | tap |
| view/alive.rs | hammer |
| view/alive.rs | tap |
| view/alive.rs | saw |
| view/alive.rs | tap |
| view/alive.rs | vessel |
| view/alive.rs | stoop |
| view/alive.rs | tool |
| view/alive.rs | stoop |
| view/alive.rs | bucket |
| view/alive.rs | stoop |
| view/alive.rs | bucket |
| view/alive.rs | tend cycle |
| view/alive.rs | poultice |
| view/alive.rs | stoop |
| view/alive.rs | weapon |
| view/alive.rs | stoop |
| view/alive.rs | record |
| view/alive.rs | stoop |
| view/alive.rs | none |
| view/alive.rs | work_hours_build |
| view/alive.rs | work_hours_farm |
| view/alive.rs | work_hours_cook |
| view/alive.rs | work_hours_craft |
| view/alive.rs | work_hours_haul |
| view/alive.rs | work_hours_hunt_fish |
| view/alive.rs | work_hours_mine |
| view/alive.rs | work_hours_tend |
| view/alive.rs | day_idle_mean |
| view/alive.rs | day_idle_min |
| view/alive.rs | day_idle_max |
| view/alive.rs | day_idle_spread |
| view/alive.rs | day_going_mean |
| view/alive.rs | day_going_min |
| view/alive.rs | day_going_max |
| view/alive.rs | day_going_spread |
| view/alive.rs | day_eating_mean |
| view/alive.rs | day_eating_min |
| view/alive.rs | day_eating_max |
| view/alive.rs | day_eating_spread |
| view/alive.rs | day_foraging_mean |
| view/alive.rs | day_foraging_min |
| view/alive.rs | day_foraging_max |
| view/alive.rs | day_foraging_spread |
| view/alive.rs | day_sleeping_mean |
| view/alive.rs | day_sleeping_min |
| view/alive.rs | day_sleeping_max |
| view/alive.rs | day_sleeping_spread |
| view/alive.rs | day_talking_mean |
| view/alive.rs | day_talking_min |
| view/alive.rs | day_talking_max |
| view/alive.rs | day_talking_spread |
| view/alive.rs | day_loitering_mean |
| view/alive.rs | day_loitering_min |
| view/alive.rs | day_loitering_max |
| view/alive.rs | day_loitering_spread |
| view/alive.rs | day_wandering_mean |
| view/alive.rs | day_wandering_min |
| view/alive.rs | day_wandering_max |
| view/alive.rs | day_wandering_spread |
| view/alive.rs | day_working_mean |
| view/alive.rs | day_working_min |
| view/alive.rs | day_working_max |
| view/alive.rs | day_working_spread |
| view/alive.rs | day_drinking_mean |
| view/alive.rs | day_drinking_min |
| view/alive.rs | day_drinking_max |
| view/alive.rs | day_drinking_spread |
| view/alive.rs | day_down_mean |
| view/alive.rs | day_down_min |
| view/alive.rs | day_down_max |
| view/alive.rs | day_down_spread |
| view/alive.rs | mood_hi |
| view/alive.rs | mood_clamped |
| view/alive.rs | grief_drop_10d |
| view/alive.rs | standing_share |
| view/alive.rs | work_share |
| view/alive.rs | ties_saturated |
| view/alive.rs | ties_frozen |
| view/alive.rs | limb_taken |
| view/alive.rs | mood_hi |
| view/alive.rs | mood_clamped |
| view/alive.rs | work_share |
| view/alive.rs | standing_share |
| view/alive.rs | grief_drop_10d |
| view/alive.rs | ties_saturated |
| view/alive.rs | ties_frozen |
| view/alive.rs | mood_median |
| view/alive.rs | mood_p10 |
| view/alive.rs | mood_hi |
| view/alive.rs | mood_lo |
| view/alive.rs | mood_clamped |
| view/alive.rs | mood_spread |
| view/alive.rs | mood_p25 |
| view/alive.rs | mood_p75 |
| view/alive.rs | mood_below_m03 |
| view/alive.rs | mood_term_needs |
| view/alive.rs | mood_term_recent |
| view/alive.rs | mood_term_long |
| view/alive.rs | mood_term_thoughts |
| view/alive.rs | mood_term_temperament |
| view/alive.rs | standing_share |
| view/alive.rs | pose_zero_share |
| view/alive.rs | idle_hours |
| view/alive.rs | idle_cause_rest_hours |
| view/alive.rs | idle_cause_bad_weather |
| view/alive.rs | idle_cause_tired |
| view/alive.rs | idle_cause_no_open_work |
| view/alive.rs | idle_cause_work_out_of_reach |
| view/alive.rs | idle_cause_work_waiting_on_materials |
| view/alive.rs | idle_cause_work_open_unchosen |
| view/alive.rs | idle_time_night |
| view/alive.rs | idle_time_morning |
| view/alive.rs | idle_time_afternoon |
| view/alive.rs | idle_time_evening |
| view/alive.rs | unreadable_share |
| view/alive.rs | work_share |
| view/alive.rs | talk_share |
| view/alive.rs | child_standing_share |
| view/alive.rs | child_unreadable_share |
| view/alive.rs | child_work_share |
| view/alive.rs | child_talk_share |
| view/alive.rs | adult_standing_share |
| view/alive.rs | adult_unreadable_share |
| view/alive.rs | adult_work_share |
| view/alive.rs | adult_talk_share |
| view/alive.rs | day_distance |
| view/alive.rs | act_entropy_sd |
| view/alive.rs | ties_saturated |
| view/alive.rs | ties_hostile |
| view/alive.rs | ties_frozen |
| view/alive.rs | ties_frozen_max_days |
| view/alive.rs | ties_to_dead_share |
| view/alive.rs | ties_departed_median |
| view/alive.rs | grief_drop_2d |
| view/alive.rs | grief_drop_10d |
| view/alive.rs | grief_days |
| view/alive.rs | grief_n |
| view/alive.rs | cause_repeat |
| view/alive.rs | lesson_ignored |
| view/alive.rs | ice_deaths |
| view/alive.rs | ice_witnesses |
| view/alive.rs | ice_witness_return |
| view/alive.rs | ice_witness_before |
| view/alive.rs | ice_fish |
| view/alive.rs | far_hands_limb_taken |
| view/alive.rs | limb_taken |
| view/alive.rs | far_hands_limb_taken_n |
| view/alive.rs | limb_taken |
| view/alive.rs | glance_major_n |
| view/alive.rs | glance_missed_major |
| view/alive.rs | glance_eventful |
| view/alive.rs | feed_lines_day |
| view/alive.rs | feed_folded_day |
| view/alive.rs | glance_missed_major_died |
| view/alive.rs | glance_missed_major_captured |
| view/alive.rs | glance_missed_major_broke |
| view/alive.rs | glance_missed_major_exiled |
| view/alive.rs | glance_missed_major_born |
| view/alive.rs | glance_missed_major_paired |
| view/alive.rs | glance_missed_major_returned |
| view/alive.rs | work_top_family_share |
| view/alive.rs | work_top_family_n |
| view/alive.rs | day_people |
| view/alive.rs | want_hours |
| view/alive.rs | want_lift_share |
| view/alive.rs | children |
| view/alive.rs | adults |
| view/alive.rs | {name}_bottom |
| view/alive.rs | {name}_top |
| view/away.rs | welcomed |
| view/away.rs | threatened |
| view/away.rs | working |
| view/away.rs | grieving |
| view/away.rs | travelling |
| view/away.rs | among strangers |
| view/away.rs | grieving for {n} |
| view/away.rs | angry with {n} |
| view/away.rs | afraid of {n} |
| view/away.rs | glad of {n} |
| view/away.rs | a place the region does not know |
| view/away.rs | held captive at {there}, carried off {days} days ago |
| view/away.rs | the road |
| view/away.rs | at  |
| view/away.rs | reached  |
| view/away.rs | looking the place over |
| view/away.rs | trading |
| view/away.rs | {doing} at {s_name} |
| view/away.rs | at {s_name}:  |
| view/away.rs | {doing} at {s_name}: {did} |
| view/away.rs | on the road to {s_name}, day {} of {days} |
| view/away.rs | on the way home from {s_name}, day {} of {days} |
| view/away.rs | stranded on the road to {s_name} |
| view/away.rs | with a caravan to {s_name} |
| view/away.rs | at {} {why} |
| view/away.rs | ; they hold a grudge against the region |
| view/away.rs | ; nobody lives there now |
| view/away.rs | ; they trade with the region |
| view/away.rs | trade |
| view/away.rs | ; the place is going hungry |
| view/away.rs | ; back in {back} days |
| view/away.rs | away at {there} |
| view/away.rs | , {f} |
| view/biography.rs | Still living. |
| view/biography.rs |  (+{count} more {} of this kind{}) |
| view/biography.rs | entry |
| view/biography.rs | entries |
| view/biography.rs | {label} · {} |
| view/biography.rs | {} · Died |
| view/biography.rs | {} · Still living |
| view/biography.rs | A trouble |
| view/biography.rs | A role |
| view/biography.rs | A loss |
| view/biography.rs | A child |
| view/biography.rs | Paired |
| view/biography.rs | Died |
| view/biography.rs | Arrived |
| view/biography.rs | Born |
| view/block.rs | Outside the region ({}, {}, z{}) |
| view/block.rs | {} · deposited {minutes} min ago |
| view/block.rs | mud tracked indoors |
| view/block.rs | surface |
| view/block.rs | {} above ground |
| view/block.rs | depth {d} below ground |
| view/block.rs | Water at ({}, {}, z{}) |
| view/block.rs | Water over {floor_name} bed ({rel_z}) |
| view/block.rs | Door of {mname} ({}, {}, z{}) |
| view/block.rs | Built {mname} doorway ({rel_z}) |
| view/block.rs | Built {mname} wall |
| view/block.rs | Solid {mname} seam |
| view/block.rs | Solid {mname} bank |
| view/block.rs | Built {mname} wall |
| view/block.rs | Solid {mname} rock |
| view/block.rs | {what} ({}, {}, z{}) |
| view/block.rs | {what} ({rel_z}) |
| view/block.rs | ; water-bearing seam |
| view/block.rs | ; damp rock (water behind it) |
| view/block.rs | Built {mname} floor ({}, {}, z{}) |
| view/block.rs | Built floor of {mname} ({rel_z}) |
| view/block.rs | Slope of {mname} ({}, {}, z{}) |
| view/block.rs | Walkable slope of {mname} ({rel_z}) |
| view/block.rs | Stairs up |
| view/block.rs | Stairs down |
| view/block.rs | Stairs up and down |
| view/block.rs | {kind_str} in {mname} ({}, {}, z{}) |
| view/block.rs | {kind_str}, cut in {mname} ({rel_z}) |
| view/block.rs | Ladder of {mname} ({}, {}, z{}) |
| view/block.rs | Wooden ladder of {mname} ({rel_z}) |
| view/block.rs | worn path (trodden from {from_name}) |
| view/block.rs | floor of {} |
| view/block.rs | dug gallery floor |
| view/block.rs | natural cave floor |
| view/block.rs | open ground |
| view/block.rs | {cap} ({}, {}, z{}) |
| view/block.rs | {cap} — {where_kind} ({rel_z}) |
| view/block.rs | ; snow lying |
| view/block.rs | ; frozen hard |
| view/block.rs | ; wet with rain |
| view/block.rs | Water at ({}, {}, z{}, {peel} below z{}) |
| view/block.rs | Water over {floor_name} bed at z{bz} ({peel} level{} below view z{}) |
| view/block.rs | s |
| view/block.rs | {cap} ({}, {}, z{}, {drop_levels} below z{}) |
| view/block.rs | {cap}: ground at z{} ({drop_levels} level{} below view z{}) |
| view/block.rs | s |
| view/block.rs | Open air ({}, {}, z{}) |
| view/block.rs | Open air ({rel_z}) |
| view/block.rs | ; scorched by fire |
| view/block.rs | ; seeping underground water |
| view/block.rs | ; unpropped roof above |
| view/block.rs | Fresh water seeping from the rock wall (ankle-deep) |
| view/block.rs | fresh |
| view/block.rs | fresh |
| view/block.rs | Water-bearing rock seam (cuts here will seep) |
| view/block.rs | fresh |
| view/block.rs | fresh |
| view/block.rs | Damp rock (water stands behind an adjacent face) |
| view/block.rs | fresh |
| view/block.rs | fresh |
| view/block.rs | Dry (no standing water) |
| view/block.rs | none |
| view/block.rs | none |
| view/block.rs | foul |
| view/block.rs | foul water |
| view/block.rs | swamp |
| view/block.rs | peaty swamp water |
| view/block.rs | fresh |
| view/block.rs | standing floodwater |
| view/block.rs | fresh |
| view/block.rs | fresh underground cavern water |
| view/block.rs | fresh |
| view/block.rs | clear fresh water |
| view/block.rs | running stream |
| view/block.rs | lake |
| view/block.rs | pond |
| view/block.rs | , in spate |
| view/block.rs | , running high |
| view/block.rs | , low in drought |
| view/block.rs |  ({bkind}{stage}) |
| view/block.rs | chilled in frost, {depth} level(s) deep |
| view/block.rs | deep ({depth} level(s), unfordable) |
| view/block.rs | shallow ({depth} level, fordable) |
| view/block.rs | ; holds fish |
| view/block.rs | ; a few fish |
| view/block.rs | {}{body_note} — {depth_words}{fish_note} |
| view/block.rs | fresh |
| view/block.rs | In this block |
| view/block.rs | Underfoot |
| view/block.rs | {where_tag}: gem-bearing rock (holds rough {gem_name}s) |
| view/block.rs | {where_tag}: {} (smelts to {metal_name}) |
| view/block.rs | {where_tag}: coal seam (fuel for smelter and forge) |
| view/block.rs | {where_tag}: {} |
| view/block.rs | rough {}s |
| view/block.rs | In column at z{z_lo}: {ore_label} |
| view/block.rs | In column z{z_lo}..z{z_hi}: {ore_label} |
| view/block.rs | {upper_name} above z{split_z} |
| view/block.rs | {lower_name} above z{shallow_top} |
| view/block.rs | {name} down to z{deep_z} |
| view/block.rs | {name} above z{} |
| view/block.rs | {lower_name} down to z{deep_z} |
| view/block.rs | {deep_name} in the deep |
| view/block.rs | Strata here: {} |
| view/block.rs | Bedrock here: {upper_name} |
| view/block.rs | lit |
| view/block.rs | dimly lit |
| view/block.rs | dark |
| view/block.rs | underground ({light_str}) |
| view/block.rs | roofed indoors (snow {:.0}h) |
| view/block.rs | roofed indoors |
| view/block.rs | open to the sky |
| view/block.rs | , warmed by a fire |
| view/block.rs | {temp_c:.0} °C — {shelter}{warmth} |
| view/block.rs | {} tree |
| view/block.rs | {} stump |
| view/block.rs | fallen {} log |
| view/block.rs | deadwood |
| view/block.rs | {pct}% grown, ready to harvest |
| view/block.rs | {pct}% grown |
| view/block.rs | {} ({status}) |
| view/block.rs | , going bad |
| view/block.rs | , ageing |
| view/block.rs | {} {name}{qual}{spoil} |
| view/block.rs | building ({:.0}%) |
| view/block.rs | under water |
| view/block.rs | unlit |
| view/block.rs | active |
| view/block.rs | complete |
| view/block.rs |  · belongs to {name} |
| view/block.rs | {} of {mat} ({state}){owner} |
| view/block.rs | Gathering materials to make {label} |
| view/block.rs | Making {label} ({pct}%) |
| view/block.rs | Snare set here |
| view/block.rs | died here |
| view/block.rs | Body of {} ({how}) |
| view/built.rs | Built |
| view/built.rs | Floor laid |
| view/built.rs | Roof built |
| view/built.rs | someone no longer remembered |
| view/built.rs | {action} by {name}, {} |
| view/catch_up_census.rs | died |
| view/catch_up_census.rs | born |
| view/catch_up_census.rs | paired |
| view/catch_up_census.rs | arrived |
| view/catch_up_census.rs | left |
| view/catch_up_census.rs | '{k}' |
| view/catch_up_census.rs | died |
| view/catch_up_census.rs | died: |
| view/catch_up_census.rs | born |
| view/catch_up_census.rs | was born |
| view/catch_up_census.rs | paired |
| view/catch_up_census.rs | became partners |
| view/catch_up_census.rs | arrived |
| view/catch_up_census.rs | arrived. |
| view/catch_up_census.rs | left |
| view/catch_up_census.rs | left the region |
| view/catch_up_census.rs | born |
| view/catch_up_census.rs | was born |
| view/catch_up_census.rs | unresolved_participant |
| view/catch_up_census.rs | unparsed_event |
| view/catch_up_census.rs | missing_from_bbcode |
| view/catch_up_census.rs | missing_name |
| view/catch_up_census.rs | missing_line |
| view/causes.rs | [b]Why it happened[/b] / Nothing is recorded here. |
| view/causes.rs | [b]Why it happened[/b] / {}: {first} /  |
| view/causes.rs |   because, {}: {line} /  |
| view/causes.rs | The record names no cause for it. /  |
| view/causes.rs |   and it goes back further than this page follows. /  |
| view/causes.rs |   and the record of what caused that is missing. /  |
| view/causes.rs |   and before that, nothing the region knows. /  |
| view/day_shape.rs | unknown |
| view/day_shape.rs | {name}:{goal} |
| view/day_shape.rs | work busy |
| view/day_shape.rs | work not planned |
| view/director.rs | settlement |
| view/director.rs | the settlement |
| view/director.rs | people |
| view/director.rs | people about the place |
| view/director.rs | people at work |
| view/director.rs | built |
| view/director.rs | mined |
| view/director.rs | crafted |
| view/director.rs | cooked |
| view/director.rs | harvested |
| view/director.rs | hauled |
| view/director.rs | foraged |
| view/director.rs | tree_felled |
| view/director.rs | engraved |
| view/director.rs | house_stage |
| view/director.rs | propped |
| view/director.rs | people at work |
| view/director.rs | attacked |
| view/director.rs | fought |
| view/director.rs | wounded |
| view/director.rs | raided |
| view/director.rs | beast_slain |
| view/director.rs | hunted |
| view/director.rs | bitten |
| view/director.rs | breached |
| view/director.rs | took_up_arms |
| view/director.rs | a fight |
| view/director.rs | fire_started |
| view/director.rs | burned |
| view/director.rs | beat_out |
| view/director.rs | doused |
| view/director.rs | fire_out |
| view/director.rs | a fire |
| view/director.rs | caravan_formed |
| view/director.rs | caravan_left |
| view/director.rs | caravan_returned |
| view/director.rs | caravan_lost |
| view/director.rs | traded |
| view/director.rs | a caravan |
| view/director.rs | born |
| view/director.rs | a birth |
| view/director.rs | died |
| view/director.rs | laid_to_rest |
| view/director.rs | ate_dead |
| view/director.rs | old_died |
| view/director.rs | a death |
| view/director.rs | roof_fell |
| view/director.rs | collapse |
| view/director.rs | cave_in |
| view/director.rs | flooded |
| view/director.rs | furniture_broken |
| view/director.rs | a collapse |
| view/director.rs | talked |
| view/director.rs | quarrelled |
| view/director.rs | drank_together |
| view/director.rs | hearth_tale |
| view/director.rs | tale_told |
| view/director.rs | tale_brought |
| view/director.rs | shared_dream |
| view/director.rs | news_heard |
| view/director.rs | proposed |
| view/director.rs | gave_ring |
| view/director.rs | paired |
| view/director.rs | people talking |
| view/director.rs | strangers_sighted |
| view/director.rs | band_set_out |
| view/director.rs | welcomed |
| view/director.rs | band_left |
| view/director.rs | arrived |
| view/director.rs | refugees |
| view/director.rs | joined |
| view/director.rs | turned_away |
| view/director.rs | would_not_stay |
| view/director.rs | site_hungry |
| view/director.rs | strangers |
| view/director.rs | identity_formed |
| view/director.rs | identity_lapsed |
| view/director.rs | custom_formed |
| view/director.rs | custom_adopted |
| view/director.rs | custom_lapsed |
| view/director.rs | rest_day |
| view/director.rs | split |
| view/director.rs | moved_camp |
| view/director.rs | community_ended |
| view/director.rs | chose |
| view/director.rs | role |
| view/director.rs | named |
| view/director.rs | item_named |
| view/director.rs | cherished |
| view/director.rs | the community |
| view/director.rs | fell_ill |
| view/director.rs | ailing |
| view/director.rs | tended |
| view/director.rs | healed |
| view/director.rs | recovered |
| view/director.rs | starving |
| view/director.rs | exhausted |
| view/director.rs | someone in need |
| view/director.rs | crows_gathered |
| view/director.rs | hart_sighted |
| view/director.rs | bear_denned |
| view/director.rs | bear_woke |
| view/director.rs | ducks_left |
| view/director.rs | ducks_returned |
| view/director.rs | bats_stirred |
| view/director.rs | beast_stirred |
| view/director.rs | the wild |
| view/director.rs | ghost_seen |
| view/director.rs | echo_seen |
| view/director.rs | thin_stirred |
| view/director.rs | thin_studied |
| view/director.rs | thin_quieted |
| view/director.rs | wrong_weather |
| view/director.rs | possessed |
| view/director.rs | cursed |
| view/director.rs | from_below |
| view/director.rs | restless |
| view/director.rs | something strange |
| view/director.rs | something happening |
| view/director.rs | slept |
| view/director.rs | talked |
| view/director.rs | built |
| view/director.rs | mined |
| view/director.rs | cooked |
| view/director.rs | crafted |
| view/director.rs | foraged |
| view/director.rs | hauled |
| view/director.rs | caravan_left |
| view/director.rs | caravan_returned |
| view/director.rs | caravan_lost |
| view/director.rs | born |
| view/director.rs | died |
| view/director.rs | arrived |
| view/director.rs | split |
| view/director.rs | cave_in |
| view/director.rs | collapse |
| view/director.rs | fire_started |
| view/director.rs | burned |
| view/director.rs | died |
| view/director.rs | captured |
| view/director.rs | broke |
| view/director.rs | exiled |
| view/director.rs | caravan_left |
| view/director.rs | fire_started |
| view/director.rs | burned |
| view/director.rs | people |
| view/director.rs | people at work |
| view/director.rs | settlement |
| view/director.rs | {} ({} events) |
| view/director.rs | caravan_left |
| view/director.rs | caravan_returned |
| view/director.rs | settlement |
| view/director.rs | settlement |
| view/experience.rs | pending |
| view/experience.rs | water depth |
| view/experience.rs | water current |
| view/experience.rs | flooding |
| view/experience.rs | wetness |
| view/experience.rs | saturation |
| view/experience.rs | pressure |
| view/experience.rs | heat |
| view/experience.rs | cold |
| view/experience.rs | fire |
| view/experience.rs | smoke |
| view/experience.rs | spoilage |
| view/experience.rs | food exposure |
| view/experience.rs | resource depletion |
| view/experience.rs | regrowth |
| view/experience.rs | structural weakness |
| view/experience.rs | shelter |
| view/experience.rs | other |
| view/experience.rs | the ground |
| view/experience.rs | animal sign |
| view/experience.rs | a stuck building site |
| view/experience.rs | a noise |
| view/experience.rs | good ground: crops would do well here |
| view/experience.rs | fair ground: crops would grow at {pct}% of the pace |
| view/experience.rs | poor ground: crops would grow at {pct}% of the pace |
| view/experience.rs | a {} passed near |
| view/experience.rs | heard {} |
| view/experience.rs | stuck for want of {count} {} |
| view/experience.rs | harm |
| view/experience.rs | illness |
| view/experience.rs | loss |
| view/experience.rs | displacement |
| view/experience.rs | death |
| view/experience.rs | safety |
| view/experience.rs | benefit |
| view/experience.rs | discovery |
| view/experience.rs | no change |
| view/experience.rs | someone |
| view/experience.rs | directly observed |
| view/experience.rs | inferred |
| view/experience.rs | told by {} |
| view/experience.rs | misled by {} |
| view/experience.rs | remembered event #{} |
| view/experience.rs | open |
| view/experience.rs | attempted |
| view/experience.rs | resolved |
| view/experience.rs | failed |
| view/experience.rs | abandoned |
| view/experience.rs | pending |
| view/experience.rs | succeeded |
| view/experience.rs | failed |
| view/fold.rs | suspected:{} |
| view/fold.rs | true_dream:{what} |
| view/fold.rs | carried_off:{}:{}:{} |
| view/fold.rs | custom_formed:{}:{label} |
| view/fold.rs | custom_lapsed:{}:{label} |
| view/fold.rs | burned:{what} |
| view/fold.rs | fell_to_weather:{what} |
| view/fold.rs | water_spilled:{} |
| view/fold.rs | talked:{x}:{y} |
| view/fold.rs | role_taken:{}:{role} |
| view/fold.rs | {} (x {}{}) |
| view/fold.rs | , over {days} day{} |
| view/fold.rs | s |
| view/fold.rs | , over {hours} hour{} |
| view/fold.rs | s |
| view/history.rs | Y{} day {} {:02}:{:02} |
| view/history.rs | Year {} |
| view/history.rs | All |
| view/history.rs | Lives |
| view/history.rs | Troubles |
| view/history.rs | Customs |
| view/history.rs | Building |
| view/history.rs | World |
| view/history.rs | born |
| view/history.rs | died |
| view/history.rs | arrived |
| view/history.rs | joined |
| view/history.rs | paired |
| view/history.rs | left |
| view/history.rs | cherished |
| view/history.rs | inherited |
| view/history.rs | at_rest |
| view/history.rs | named |
| view/history.rs | left_the_valley |
| view/history.rs | split |
| view/history.rs | captured |
| view/history.rs | held |
| view/history.rs | ransomed |
| view/history.rs | took_in |
| view/history.rs | returned |
| view/history.rs | became_their_own |
| view/history.rs | married_in |
| view/history.rs | divided |
| view/history.rs | exiled |
| view/history.rs | followed |
| view/history.rs | let_in |
| view/history.rs | fostered |
| view/history.rs | came_of_age |
| view/history.rs | first_word |
| view/history.rs | last_one |
| view/history.rs | went_away |
| view/history.rs | came_back |
| view/history.rs | came_over |
| view/history.rs | laid_to_rest |
| view/history.rs | proposed |
| view/history.rs | kin_met |
| view/history.rs | sought_kin |
| view/history.rs | rival_made |
| view/history.rs | rival_met |
| view/history.rs | rival_returned |
| view/history.rs | rival_fell |
| view/history.rs | made_up |
| view/history.rs | repaid |
| view/history.rs | grudge_set_aside |
| view/history.rs | tribute_demanded |
| view/history.rs | tribute_paid |
| view/history.rs | tribute_refused |
| view/history.rs | gave_ring |
| view/history.rs | recognised |
| view/history.rs | recovered |
| view/history.rs | healed |
| view/history.rs | tended |
| view/history.rs | limb_made |
| view/history.rs | new_clothes |
| view/history.rs | role |
| view/history.rs | role_left |
| view/history.rs | chose |
| view/history.rs | aim_taken |
| view/history.rs | exile_returned |
| view/history.rs | changed |
| view/history.rs | raided |
| view/history.rs | attacked |
| view/history.rs | band_set_out |
| view/history.rs | strangers_sighted |
| view/history.rs | starving |
| view/history.rs | parched |
| view/history.rs | cave_in |
| view/history.rs | collapse |
| view/history.rs | roof_fell |
| view/history.rs | upper_floor_fell |
| view/history.rs | refugees |
| view/history.rs | festered |
| view/history.rs | vermin_bite |
| view/history.rs | exhausted |
| view/history.rs | cursed |
| view/history.rs | bitten |
| view/history.rs | raised_alarm |
| view/history.rs | caravan_lost |
| view/history.rs | community_ended |
| view/history.rs | plan_failed |
| view/history.rs | breached |
| view/history.rs | restless |
| view/history.rs | suspected |
| view/history.rs | widely_suspected |
| view/history.rs | turned_away |
| view/history.rs | would_not_stay |
| view/history.rs | through_ice |
| view/history.rs | came_to_fear |
| view/history.rs | besieged |
| view/history.rs | siege_lifted |
| view/history.rs | routed |
| view/history.rs | fought |
| view/history.rs | wounded |
| view/history.rs | killing |
| view/history.rs | broke |
| view/history.rs | fire_started |
| view/history.rs | burned |
| view/history.rs | flooded |
| view/history.rs | fell_ill |
| view/history.rs | stores_failed |
| view/history.rs | taken_below |
| view/history.rs | stores_raided |
| view/history.rs | quarrelled |
| view/history.rs | vermin_drawn |
| view/history.rs | missing |
| view/history.rs | ate_dead |
| view/history.rs | turned_to_stone |
| view/history.rs | ghost_seen |
| view/history.rs | possessed |
| view/history.rs | rotted |
| view/history.rs | tool_broke |
| view/history.rs | ailing |
| view/history.rs | furniture_broken |
| view/history.rs | stood_against |
| view/history.rs | betrayed |
| view/history.rs | water_broke_in |
| view/history.rs | carried_off |
| view/history.rs | ran_dry |
| view/history.rs | high_water |
| view/history.rs | torn |
| view/history.rs | accused |
| view/history.rs | judged |
| view/history.rs | hearing |
| view/history.rs | hearing_lapsed |
| view/history.rs | feud |
| view/history.rs | feud_inherited |
| view/history.rs | feud_ended |
| view/history.rs | maiming |
| view/history.rs | broke_in |
| view/history.rs | relic_lost |
| view/history.rs | shrine_lost |
| view/history.rs | wall_broken |
| view/history.rs | limb_taken |
| view/history.rs | came_back_unsettled |
| view/history.rs | left_unrested |
| view/history.rs | weakened |
| view/history.rs | sickened_weak |
| view/history.rs | rain_spoiled |
| view/history.rs | healer_lost |
| view/history.rs | wound_festered |
| view/history.rs | beat_out |
| view/history.rs | fire_out |
| view/history.rs | doused |
| view/history.rs | receded |
| view/history.rs | site_hungry |
| view/history.rs | took_up_arms |
| view/history.rs | went_down_after |
| view/history.rs | came_up_from_below |
| view/history.rs | custom_formed |
| view/history.rs | custom_adopted |
| view/history.rs | custom_lapsed |
| view/history.rs | identity_formed |
| view/history.rs | identity_lapsed |
| view/history.rs | rest_day |
| view/history.rs | hearth_tale |
| view/history.rs | observance |
| view/history.rs | observance_lapsed |
| view/history.rs | faith_turned |
| view/history.rs | deity_read |
| view/history.rs | scoffed |
| view/history.rs | sign_settled |
| view/history.rs | faction_formed |
| view/history.rs | faction_ended |
| view/history.rs | faction_observance |
| view/history.rs | society_formed |
| view/history.rs | society_exposed |
| view/history.rs | pilgrimage |
| view/history.rs | rite_outcome |
| view/history.rs | tale_told |
| view/history.rs | tale_brought |
| view/history.rs | band_remembered |
| view/history.rs | spoken_of |
| view/history.rs | taught |
| view/history.rs | learned_by_watching |
| view/history.rs | studied |
| view/history.rs | craft_lost |
| view/history.rs | craft_regained |
| view/history.rs | keeper_named |
| view/history.rs | keeper_challenged |
| view/history.rs | relic_made |
| view/history.rs | built |
| view/history.rs | house_stage |
| view/history.rs | survival_order |
| view/history.rs | walled |
| view/history.rs | moved_camp |
| view/history.rs | propped |
| view/history.rs | mine_sunk |
| view/history.rs | sealed |
| view/history.rs | barred |
| view/history.rs | engraved |
| view/history.rs | crafted |
| view/history.rs | item_named |
| view/history.rs | craft_tried |
| view/history.rs | world_created |
| view/history.rs | lived |
| view/history.rs | deity_answered |
| view/history.rs | arc_turn |
| view/history.rs | arc_eased |
| view/history.rs | sapling_trampled |
| view/history.rs | crows_gathered |
| view/history.rs | hart_sighted |
| view/history.rs | bear_denned |
| view/history.rs | bear_woke |
| view/history.rs | ducks_left |
| view/history.rs | ducks_returned |
| view/history.rs | beast_slain |
| view/history.rs | ruin_wondered |
| view/history.rs | old_founded |
| view/history.rs | old_trouble |
| view/history.rs | old_answered |
| view/history.rs | setup_chosen |
| view/history.rs | old_died |
| view/history.rs | old_ended |
| view/history.rs | welcomed |
| view/history.rs | band_left |
| view/history.rs | ate |
| view/history.rs | slept |
| view/history.rs | foraged |
| view/history.rs | harvested |
| view/history.rs | hauled |
| view/history.rs | mined |
| view/history.rs | cooked |
| view/history.rs | talked |
| view/history.rs | discovered |
| view/history.rs | true_dream |
| view/history.rs | drenched |
| view/history.rs | weather |
| view/history.rs | season_changed |
| view/history.rs | dreamt |
| view/history.rs | answered |
| view/history.rs | traded |
| view/history.rs | hunted |
| view/history.rs | bats_stirred |
| view/history.rs | unbound |
| view/history.rs | valley_fallow |
| view/history.rs | gave_food |
| view/history.rs | from_below |
| view/history.rs | beast_stirred |
| view/history.rs | thin_stirred |
| view/history.rs | shared_dream |
| view/history.rs | thing_from_home |
| view/history.rs | echo_seen |
| view/history.rs | wrong_weather |
| view/history.rs | thin_studied |
| view/history.rs | thin_quieted |
| view/history.rs | news_heard |
| view/history.rs | burrowed_in |
| view/history.rs | caravan_formed |
| view/history.rs | caravan_left |
| view/history.rs | caravan_returned |
| view/history.rs | drank_together |
| view/history.rs | tree_felled |
| view/history.rs | broke_the_news |
| view/history.rs | shifted |
| view/history.rs | rose |
| view/history.rs | new_stone |
| view/history.rs | omen |
| view/history.rs | pond_left |
| view/history.rs | ran_again |
| view/history.rs | host_sated |
| view/history.rs | cavern_found |
| view/history.rs | gate_opened |
| view/history.rs | deep_pact |
| view/history.rs | meeting_seen |
| view/history.rs | gate_found_open |
| view/history.rs | grown_below |
| view/history.rs | spell_began |
| view/history.rs | spell_lifted |
| view/history.rs | faring |
| view/history.rs | fished |
| view/history.rs | tamed |
| view/history.rs | snare_set |
| view/history.rs | snared |
| view/history.rs | drawn |
| view/history.rs | frosted |
| view/history.rs | reached_deep |
| view/history.rs | deep_chosen |
| view/history.rs | stir_below |
| view/history.rs | would_not_cut |
| view/history.rs | account_told |
| view/history.rs | grave_read |
| view/history.rs | thinned |
| view/history.rs | crept |
| view/history.rs | struck_water |
| view/history.rs | fell_to_weather |
| view/history.rs | water_spilled |
| view/history.rs | interacted |
| view/history.rs |   [url=why:{id}]why?[/url] |
| view/history.rs | realm_ |
| view/history.rs | Up to 99 years before the portal |
| view/history.rs | {} to {} years before the portal |
| view/history.rs | born |
| view/history.rs | born |
| view/history.rs | died |
| view/history.rs | old_died |
| view/history.rs | died |
| view/history.rs | arrived |
| view/history.rs | arrived |
| view/history.rs | left |
| view/history.rs | left |
| view/history.rs | joined |
| view/history.rs | joined |
| view/history.rs | turned_away |
| view/history.rs | turned away |
| view/history.rs | built |
| view/history.rs | built |
| view/history.rs | split |
| view/history.rs | split |
| view/history.rs | traded |
| view/history.rs | trade |
| view/history.rs | custom_formed |
| view/history.rs | custom formed |
| view/history.rs | caravan_returned |
| view/history.rs | caravan returned |
| view/history.rs | caravan_lost |
| view/history.rs | caravan lost |
| view/history.rs | hunted |
| view/history.rs | hunted |
| view/history.rs | cave_in |
| view/history.rs | cave in |
| view/history.rs | collapse |
| view/history.rs | collapse |
| view/history.rs | paired |
| view/history.rs | paired |
| view/history.rs | old_founded |
| view/history.rs | founded |
| view/history.rs | old_trouble |
| view/history.rs | trouble |
| view/history.rs | old_ended |
| view/history.rs | left empty |
| view/history.rs | old_answered |
| view/history.rs | answered |
| view/history.rs | lived |
| view/history.rs | lives lived |
| view/history.rs | realm_founded |
| view/history.rs | settlements founded |
| view/history.rs | realm_ended |
| view/history.rs | settlements emptied |
| view/history.rs | realm_polity_founded |
| view/history.rs | realms rose |
| view/history.rs | realm_polity_ended |
| view/history.rs | realms fell |
| view/history.rs | realm_succeeded |
| view/history.rs | new rulers |
| view/history.rs | realm_plague |
| view/history.rs | plague |
| view/history.rs | realm_famine |
| view/history.rs | famine |
| view/history.rs | {w} {n} |
| view/items.rs | treasured |
| view/items.rs |  \| custody: {} |
| view/items.rs |  \| with them now |
| view/items.rs |  \| fights: {}, hunts: {} |
| view/knowing.rs | talk |
| view/knowing.rs | tend |
| view/knowing.rs | forage |
| view/knowing.rs | eat_item |
| view/knowing.rs | nothing to gather |
| view/knowing.rs | they left |
| view/knowing.rs | talk {:.2} ({}/{}), tend {:.2} ({}/{}), forage {:.2} ({}/{}), eat_item {:.2} ({}/{}); nothing to gather {}, they left {} |
| view/known.rs |  AND NOT (kind LIKE 'realm\\_%' ESCAPE '\\' AND tick >= {}) |
| view/known.rs | something since moved |
| view/known.rs | a food plant |
| view/known.rs | a {} |
| view/known.rs | a place since gone |
| view/known.rs | a {} |
| view/known.rs | someone |
| view/known.rs | water |
| view/known.rs | how the water looked |
| view/known_world.rs | a village |
| view/known_world.rs | a ruin |
| view/known_world.rs | a mine |
| view/known_world.rs | a forest |
| view/known_world.rs | a lakeshore |
| view/known_world.rs | north |
| view/known_world.rs | east |
| view/known_world.rs | south |
| view/known_world.rs | west |
| view/known_world.rs | a couple |
| view/known_world.rs | a few |
| view/known_world.rs | a dozen or so |
| view/known_world.rs | many |
| view/known_world.rs | [b]What the region knows[/b] / Not the world as it is: what the people of the region have seen, heard and been told. /  / [b]Places beyond the region[/b] /  |
| view/known_world.rs | None. Nobody here has been past the region's edge or met anyone who has. /  |
| view/known_world.rs | {}, {}, {} out to the {}; known in {} /  |
| view/known_world.rs | day |
| view/known_world.rs | days |
| view/known_world.rs |  and  |
| view/known_world.rs | Of anywhere else, nothing is known. /  / [b]Strangers[/b] /  |
| view/known_world.rs | No strangers are about that anyone has seen. /  |
| view/known_world.rs | coming |
| view/known_world.rs | camped near |
| view/known_world.rs | leaving |
| view/known_world.rs | A band from {} |
| view/known_world.rs | A band of strangers |
| view/known_world.rs | {who}, {}, {state} /  |
| view/known_world.rs |  / [b]On the road[/b] /  |
| view/known_world.rs | somewhere not named |
| view/known_world.rs | to trade |
| view/known_world.rs | to look |
| view/known_world.rs | to fetch what is wanted |
| view/known_world.rs | to go after one carried off |
| view/known_world.rs | A caravan of {} gone to {to} {what} /  |
| view/known_world.rs | {} gone to {to}, {why} /  |
| view/known_world.rs | Nobody is away. /  |
| view/known_world.rs |  / [b]The lost[/b] / {lost} of those who came through have not been found. Whether they live, nobody here knows. /  |
| view/legends.rs | the year before the portal |
| view/legends.rs | 1 year after the portal |
| view/legends.rs | {n} years after the portal |
| view/legends.rs | {} years before the portal |
| view/legends.rs | [url={kind}:{id}]{text}[/url] |
| view/legends.rs | site |
| view/legends.rs | a place |
| view/legends.rs | figure |
| view/legends.rs | someone |
| view/legends.rs | species |
| view/legends.rs | people |
| view/legends.rs | a people |
| view/legends.rs | polity |
| view/legends.rs | a realm |
| view/legends.rs | the year of the portal |
| view/legends.rs | [color=#9a9a9a]{}[/color]  {} |
| view/legends.rs | archives: |
| view/legends.rs | work: |
| view/legends.rs | crossing:0 |
| view/legends.rs | why: |
| view/legends.rs | person: |
| view/legends.rs | archives:0 |
| view/legends.rs | [b]Legends[/b] /  / This region's world has no recorded history beyond it. |
| view/legends.rs | people |
| view/legends.rs | site |
| view/legends.rs | figure |
| view/legends.rs | polity |
| view/legends.rs | war |
| view/legends.rs | species |
| view/legends.rs | culture |
| view/legends.rs | beast |
| view/legends.rs | community |
| view/legends.rs | known |
| view/legends.rs | [url=archives:0]Earlier ages and surviving works[/url] /  /  |
| view/legends.rs | [b]{}[/b] / A huge thing of {}, of {} parts ({plan}). It woke {} {}. /  |
| view/legends.rs | underworld |
| view/legends.rs | in the underworld |
| view/legends.rs | in the deep caverns |
| view/legends.rs | It left {} empty. /  |
| view/legends.rs | beast |
| view/legends.rs |  / [b]The record[/b] /  |
| view/legends.rs |  /  |
| view/legends.rs |  /  |
| view/legends.rs |  / [url=world:0]The world[/url] |
| view/legends.rs | [b]{}[/b], a culture of {}. /  |
| view/legends.rs | It grew at {}, far from the homeland, {} (from {}). /  |
| view/legends.rs | culture |
| view/legends.rs | The culture of their homeland. /  |
| view/legends.rs | They {}. /  / [b]What they hold[/b] /  |
| view/legends.rs | Nothing more firmly than their neighbours. /  |
| view/legends.rs | That {}. /  |
| view/legends.rs |  / Held in {} now. /  |
| view/legends.rs | settlement |
| view/legends.rs | settlements |
| view/legends.rs | They name {} for {}. /  |
| view/legends.rs | They hold a grudge against {}. /  |
| view/legends.rs |  / [b]Who they deal with[/b] /  |
| view/legends.rs | , and one marriage |
| view/legends.rs | , and {n} marriages |
| view/legends.rs | {}: {} caravans{married}, the last {}. /  |
| view/legends.rs | culture |
| view/legends.rs |  / [b]What they tell[/b] /  |
| view/legends.rs |  (a later telling) |
| view/legends.rs | {}{later}, {}. /  |
| view/legends.rs | [b]{}[/b] / {}. /  / A body of {} parts ({}), {:.0} to {:.0} cm tall and {:.0} to {:.0} kg; comfortable from {:.0} to {:.0} degrees, {}. They live in {}, build {}, and pair {}. /  |
| view/legends.rs | bare |
| view/legends.rs | bare-skinned |
| view/legends.rs | in {c} |
| view/legends.rs | household |
| view/legends.rs | households |
| view/legends.rs | {o}s |
| view/legends.rs | pair |
| view/legends.rs | for life |
| view/legends.rs | group |
| view/legends.rs | in groups |
| view/legends.rs | rarely |
| view/legends.rs |  / [b]Peoples of this kind[/b] /  |
| view/legends.rs | None in this world. /  |
| view/legends.rs |  /  |
| view/legends.rs | [b]The region[/b] /  |
| view/legends.rs | it {how} |
| view/legends.rs | {} living |
| view/legends.rs | {}, {}: {state} /  |
| view/legends.rs | community |
| view/legends.rs | year |
| view/legends.rs | years |
| view/legends.rs |  /  |
| view/legends.rs | [b]{}[/b] / Founded {} ago, at {}. /  |
| view/legends.rs | year |
| view/legends.rs | years |
| view/legends.rs | It {how}. /  |
| view/legends.rs | {} live in it now. /  |
| view/legends.rs |  / [url=world:0]The world[/url] |
| view/legends.rs | [b]Living[/b] |
| view/legends.rs | [b]Remembered[/b] |
| view/legends.rs |  / {head} /  |
| view/legends.rs | {} /  |
| view/legends.rs | person |
| view/legends.rs | and {} more /  |
| view/legends.rs | person |
| view/legends.rs | died |
| view/legends.rs | left the valley |
| view/legends.rs | sent away |
| view/legends.rs | parted |
| view/legends.rs | [b]{}[/b] /  |
| view/legends.rs | Lives in |
| view/legends.rs | Lived in |
| view/legends.rs | {verb} {}. /  |
| view/legends.rs | community |
| view/legends.rs | Belongs to no community. /  |
| view/legends.rs | Belonged to no community. /  |
| view/legends.rs | {l} ({}) |
| view/legends.rs | Mother |
| view/legends.rs | Father |
| view/legends.rs | Partner |
| view/legends.rs | Former partner |
| view/legends.rs | Former partners |
| view/legends.rs | Children |
| view/legends.rs |  / [b]Kin[/b] /  |
| view/legends.rs | {what}: {} /  |
| view/legends.rs |  / [b]Their years[/b] /  |
| view/legends.rs | Nothing is recorded of them yet. /  |
| view/legends.rs |  / [b]{}[/b] /  |
| view/legends.rs | {} /  |
| view/legends.rs | {closing} /  |
| view/legends.rs |  / [url=world:0]The world[/url] |
| view/legends.rs | {} /  / {}[b]The world[/b] / {} remembered before the portal. {} peoples, {} ({} still lived in), {} named figures, {} realms. /  / [b]Peoples[/b] /  |
| view/legends.rs | known |
| view/legends.rs | What the region knows (not the world as it is) |
| view/legends.rs | year |
| view/legends.rs | years |
| view/legends.rs | settlement |
| view/legends.rs | settlements |
| view/legends.rs | {}, {} {}: {} /  |
| view/legends.rs | settlement |
| view/legends.rs | settlements |
| view/legends.rs |  / [b]Realms[/b] /  |
| view/legends.rs | ended {} ({cause}) |
| view/legends.rs | since {} |
| view/legends.rs | {} of the {}, seat {}: {state} /  |
| view/legends.rs |  / [b]Wars[/b] (the latest) /  |
| view/legends.rs | ended {} ({cause}) |
| view/legends.rs | still fought |
| view/legends.rs | {}: {state} /  |
| view/legends.rs | war |
| view/legends.rs | {} against {} |
| view/legends.rs |  / [b]Beasts of the deep[/b] /  |
| view/legends.rs | {}, woke {} /  |
| view/legends.rs | beast |
| view/legends.rs |  / The region lies among the {}. /  |
| view/legends.rs | They live in the caverns under the land. Their first home was {}. |
| view/legends.rs | Their first home was {}. |
| view/legends.rs | They have no land of their own. |
| view/legends.rs | They have no land of their own; households of them live in {}. |
| view/legends.rs | [b]The {}[/b], {} {}. {home} /  / [b]What they hold[/b] /  |
| view/legends.rs | That {}. /  |
| view/legends.rs | culture |
| view/legends.rs |  / [b]Cultures[/b] {} /  |
| view/legends.rs |  / [b]Settlements[/b] {} founded, {alive} still lived in.{} /  |
| view/legends.rs |  The largest: |
| view/legends.rs | {}, a {} of {:.0} /  |
| view/legends.rs |  / [b]Their realms[/b] /  |
| view/legends.rs | {} /  |
| view/legends.rs |  / [b]Remembered among them[/b] /  |
| view/legends.rs | {}, {} /  |
| view/legends.rs |  / [url=world:0]The world[/url] |
| view/legends.rs | [b]{}[/b], a {} of the {}. / Founded {} |
| view/legends.rs | mine |
| view/legends.rs | ruin |
| view/legends.rs |  by settlers from {} |
| view/legends.rs | . /  |
| view/legends.rs | Left empty {}: {cause}. At its height {:.0} lived there. /  |
| view/legends.rs | {:.0} live there (at most {:.0}). /  |
| view/legends.rs | They hold for trade: {}. /  |
| view/legends.rs | {n} {} |
| view/legends.rs | A caravan from the region traded {} for {} ({}). /  |
| view/legends.rs | nothing |
| view/legends.rs | a neighbour |
| view/legends.rs | Traded {} {} to {with} for {} {} ({}). /  |
| view/legends.rs | the seat of |
| view/legends.rs | part of |
| view/legends.rs | It is {role} the realm of {}. /  |
| view/legends.rs |  / [b]What is told of it[/b] /  |
| view/legends.rs | culture |
| view/legends.rs |  (a later telling) |
| view/legends.rs | {who} say: {}{later}, {}. /  |
| view/legends.rs |  / [b]Born here[/b] ({}) /  |
| view/legends.rs | {}, {} /  |
| view/legends.rs | site |
| view/legends.rs |  / [b]The record[/b] /  |
| view/legends.rs |  /  |
| view/legends.rs |  /  |
| view/legends.rs |  / {}  [url=world:0]The world[/url] |
| view/legends.rs | [b]{}[/b], {} of the {}. / Born {} at {} |
| view/legends.rs | , child of {} |
| view/legends.rs | . /  |
| view/legends.rs | Died {} ({cause}), aged {}. /  |
| view/legends.rs | Last recorded at {}. Present home unknown. /  |
| view/legends.rs | Lives at {}, aged {}. /  |
| view/legends.rs |  / [b]Children[/b] /  |
| view/legends.rs | {} /  |
| view/legends.rs | figure |
| view/legends.rs |  / [b]The record[/b] /  |
| view/legends.rs |  /  |
| view/legends.rs |  /  |
| view/legends.rs |  / {}  [url=world:0]The world[/url] |
| view/legends.rs | [b]The realm of {}[/b], of the {}. / Its seat is {}, since {}. /  |
| view/legends.rs | It came to an end {}: {cause}. /  |
| view/legends.rs | Ruled now by {}. /  |
| view/legends.rs | Nobody rules it now. /  |
| view/legends.rs | {} to it. /  |
| view/legends.rs | settlement belongs |
| view/legends.rs | settlements belong |
| view/legends.rs | , until {} ({why}) |
| view/legends.rs | Allied with {} against {}, {}{ended}. /  |
| view/legends.rs | polity |
| view/legends.rs |  / [b]The record[/b] /  |
| view/legends.rs |  /  |
| view/legends.rs |  /  |
| view/legends.rs |  / {}  [url=world:0]The world[/url] |
| view/legends.rs | [b]The war between {} and {}[/b] / Begun {}: {}. /  |
| view/legends.rs | Ended {}: {cause}. {} battles were fought. /  |
| view/legends.rs | Still fought; {} battles so far. /  |
| view/legends.rs | war |
| view/legends.rs |  / [b]The record[/b] /  |
| view/legends.rs |  /  |
| view/legends.rs |  /  |
| view/legends.rs |  / [url=world:0]The world[/url] |
| view/look.rs | tunic |
| view/look.rs | dress |
| view/look.rs | apron |
| view/look.rs | cloak |
| view/look.rs | coat |
| view/look.rs | workshirt |
| view/look.rs | robe |
| view/look.rs | vest |
| view/look.rs | pickaxe |
| view/look.rs | axe |
| view/look.rs | basket |
| view/look.rs | hoe |
| view/look.rs | bundle |
| view/look.rs | bucket |
| view/look.rs | sack |
| view/look.rs | spear |
| view/look.rs | tunic |
| view/look.rs | apron |
| view/look.rs | cloak |
| view/look.rs | coat |
| view/look.rs | workshirt |
| view/look.rs | vest |
| view/mod.rs | douse |
| view/mod.rs | by lightning |
| view/mod.rs | lightning |
| view/mod.rs | flare |
| view/music.rs | mourn |
| view/music.rs | welcome |
| view/narrate.rs | {} and {} |
| view/narrate.rs | rats |
| view/narrate.rs | swarm of rats |
| view/narrate.rs | {n} {unit} |
| view/narrate.rs |  and  |
| view/narrate.rs |  and  |
| view/narrate.rs | day |
| view/narrate.rs | days |
| view/narrate.rs | year |
| view/narrate.rs | years |
| view/narrate.rs | tile |
| view/narrate.rs | tiles |
| view/narrate.rs | empty-handed |
| view/narrate.rs | with {} of food |
| view/narrate.rs | portion |
| view/narrate.rs | portions |
| view/narrate.rs | community {} |
| view/narrate.rs | It was over {}. |
| view/narrate.rs | because they were  |
| view/narrate.rs | the missing |
| view/narrate.rs | They were worried about the people still missing. |
| view/narrate.rs | The thought weighing most on them was “{thought}”. |
| view/narrate.rs | They broke down {cause}. |
| view/narrate.rs | No one could name the cause. |
| view/narrate.rs | some {} |
| view/narrate.rs | a torch |
| view/narrate.rs | a sheaf of grain |
| view/narrate.rs | a stone block |
| view/narrate.rs | clothes |
| view/narrate.rs | a set of clothes |
| view/narrate.rs | aeiouAEIOU |
| view/narrate.rs | {} {what} |
| view/narrate.rs | an |
| view/narrate.rs | a |
| view/narrate.rs | first |
| view/narrate.rs | second |
| view/narrate.rs | third |
| view/narrate.rs | fourth |
| view/narrate.rs | fifth |
| view/narrate.rs | {n}th |
| view/stories.rs | the tale that  |
| view/stories.rs | Cause and consequence |
| view/stories.rs | A skill passes on |
| view/stories.rs | A tale travels |
| view/stories.rs | Accusation and judgement |
| view/stories.rs | A wound heals |
| view/stories.rs | Illness and care |
| view/stories.rs | Illness and care |
| view/summary.rs | died |
| view/summary.rs | born |
| view/summary.rs | paired |
| view/summary.rs | arrived |
| view/summary.rs | joined |
| view/summary.rs | left |
| view/summary.rs | exiled |
| view/summary.rs | captured |
| view/summary.rs | returned |
| view/summary.rs | broke |
| view/summary.rs | craft_lost |
| view/summary.rs | role |
| view/summary.rs | wild_death:{species:?}:{cause} |
| view/summary.rs | '{k}' |
| view/summary.rs |  more |
| view/summary.rs | {lines}{more} {label} lines |
| view/summary.rs |  ({} events) |
| view/summary.rs |  /  /  |
| view/summary.rs | [b]What changed[/b] /  |
| view/summary.rs | [b]Also noted[/b] /  |
| view/summary.rs | {} (x{}) |
| view/summary.rs | Following |
| view/summary.rs | Favourite |
| view/summary.rs | [lb] |
| view/summary.rs | [color=#efc889][b]{label} · {name}[/b][/color] |
| view/summary.rs |    [color=#bdb5a8]{}[/color] / {} /  /  |
| view/summary.rs | [color=#9fd8d2][b]{}[/b][/color] /  |
| view/summary.rs | [color=#bdb5a8]{}[/color]   {} /  |
| view/summary.rs | [lb] |
| view/summary.rs | previous_day |
| view/summary.rs | current_day |
| view/summary.rs | previous_season |
| view/summary.rs | current_season |
| view/waiting.rs | Planned: {} ({}) |
| view/waiting.rs | {n} has taken it |
| view/waiting.rs | set aside after {} failed tries |
| view/waiting.rs | {n}'s own undertaking, not yet begun |
| view/waiting.rs | the one who took it on is gone |
| view/waiting.rs | nobody of {} is left to do it |
| view/waiting.rs | nobody is left to do it |
| view/waiting.rs | are children |
| view/waiting.rs | will not dig into the deep |
| view/waiting.rs | will not fell a living tree |
| view/waiting.rs | do not know the craft |
| view/waiting.rs | gave up on it lately |
| view/waiting.rs | {n} {what} |
| view/waiting.rs | nobody can: {} |
| view/waiting.rs | it waits for morning |
| view/waiting.rs | 1 could take it; other work weighs more for now |
| view/waiting.rs | {able} could take it; other work weighs more for now |
| view/waiting.rs | waiting for {need} {what}; none lies anywhere in the region |
| view/waiting.rs | are children |
| view/waiting.rs | is a child |
| view/waiting.rs | do not know the craft |
| view/waiting.rs | does not know the craft |
| view/watcher.rs | someone |
| view/watcher.rs | Sleep near family at {at} |
| view/watcher.rs | Have a sheltered place of their own |
| view/watcher.rs | Establish a shared hearth |
| view/watcher.rs | Visit the old camp at {at} |
| view/watcher.rs | Carve something beautiful |
| view/watcher.rs | Earn a role through regular work |
| view/watcher.rs | A bed of their own |
| view/watcher.rs | Grow closer to {} |
| view/watcher.rs | Settle a grievance with {} |
| view/watcher.rs | Keep food in reserve |
| view/watcher.rs | Find a place in the community |
| view/watcher.rs | Look after {} |
| view/watcher.rs | Make peace with {} |
| view/watcher.rs | Train a successor |
| view/watcher.rs | Master {skill:?} |
| view/watcher.rs | Finish {} at {} |
| view/watcher.rs | Finish work on order #{} |
| view/watcher.rs | Study {} (#{}) |
| view/watcher.rs | Make something fine through {} |
| view/watcher.rs | unresolved |
| view/watcher.rs | {} of {n} lessons taught |
| view/watcher.rs | {:.0}% progress |
| view/watcher.rs | {goal} · {progress} /   Since {since}, due {} |
| view/watcher.rs | {goal} · {} (began {since}) |
| view/watcher.rs |  · reported by {name} |
| view/watcher.rs | fresh  |
| view/watcher.rs | foul  |
| view/watcher.rs | salt  |
| view/watcher.rs | brackish  |
| view/watcher.rs | calm  |
| view/watcher.rs | rising  |
| view/watcher.rs | in spate  |
| view/watcher.rs | {detail}({}, {}, z{}) · {:.0}% · {}{source} |
| view/watcher.rs | One of them is no longer here. |
| view/watcher.rs | {} pinned. Select someone else to compare memories. |
| view/watcher.rs | {} and {} have no differing sightings on record. |
| view/watcher.rs | {} and {} · {} differences |
| view/watcher.rs | no record |
| view/watcher.rs | {} /   {}  {} /   {}  {} |
| view/watcher.rs |   [color=#e8c78a]First of this kind in 25 records[/color] |
| view/watcher.rs |   [url=inspect:{}]See {name}[/url] |
| view/why.rs | cheerful |
| view/why.rs | content |
| view/why.rs | low |
| view/why.rs | miserable |
| view/why.rs | afraid of {n} |
| view/why.rs | grieving for {n} |
| view/why.rs | angry with {n} |
| view/why.rs | glad of {n} |
| view/why.rs | in awe of {n} |
| view/why.rs | ashamed before {n} |
| work/planner.rs | the hearth is gone |
| work/planner.rs | it is unfinished |
| work/planner.rs | it is ruined |
| work/planner.rs | it is under water |
| work/planner.rs | the workstation here is not usable: {why} |
| work/planner.rs | it is unfinished |
| work/planner.rs | it is ruined |
| work/planner.rs | it is under water |
| work/planner.rs | it stands in water |
| work/planner.rs | the water has gone |
| work/planner.rs | nothing there is ready to cut |
| work/planner.rs | there is no clay or sand to dig here |
| work/planner.rs | the thing to mend is gone |
| work/planner.rs | there is no rock left to cut here |
| work/planner.rs | there is no snow left to clear |
| work/planner.rs | there is nothing to sweep |
| work/planner.rs | no wall holds the roof |
| work/planner.rs | the site is under water |
| work/planner.rs | the site is shut in |
| work/planner.rs | something already stands there |
| world/gen/biome.rs | wet |
| world/gen/biome.rs | dry |
| world/gen/biome.rs | mild |
| world/gen/biome.rs | cold |
| world/gen/biome.rs | stony |
| world/gen/biome.rs | soft-soiled |
| world/gen/biome.rs | a temperate region |
| world/gen/biome.rs | a {} region |
| world/gen/biome.rs | grassland |
| world/gen/biome.rs | meadow |
| world/gen/biome.rs | woodland |
| world/gen/biome.rs | fen |
| world/gen/biome.rs | heath |
| world/gen/biome.rs | stony upland |
| world/gen/biome.rs | fell |
| world/gen/biome.rs | snowfield |
| world/gen/biome.rs | bone forest |
| world/gen/biome.rs | temperate and moderately moist, nothing stronger; its bare patches follow the world's character (gravel if stony, packed earth if dry, wet soil if wet, frozen soil if cold) |
| world/gen/biome.rs | mild and moist ground in the meadow patches |
| world/gen/biome.rs | moist ground under the forest field |
| world/gen/biome.rs | wet lowland: high moisture on low ground |
| world/gen/biome.rs | dry ground: low moisture |
| world/gen/biome.rs | stony uplands: high stoniness, not wet |
| world/gen/biome.rs | cold: low temperature |
| world/gen/biome.rs | cold heights: very low temperature on high ground |
| world/gen/biome.rs | above the underworld's stone: a deep cavern where it shows lies under this ground |
| world/gen/biome.rs | gravel |
| world/gen/biome.rs | scree |
| world/gen/biome.rs | stony |
| world/gen/biome.rs | packed_earth |
| world/gen/biome.rs | sand |
| world/gen/biome.rs | dry |
| world/gen/biome.rs | wet_soil |
| world/gen/biome.rs | mossy |
| world/gen/biome.rs | wet |
| world/gen/biome.rs | frozen_soil |
| world/gen/biome.rs | cold |
| world/gen/biome.rs | deep_water |
| world/gen/biome.rs | water |
| world/gen/biome.rs | character: wetness {:+.2} warmth {:+.2} stoniness {:+.2} ({}){} |
| world/gen/biome.rs | , set by parameter |
| world/gen/biome.rs | , from the seed |
| world/gen/biome.rs | biome mix: {} |
| world/gen/biome.rs |   {:<13} {:>5} columns: {} |
| world/gen/biome.rs |   absent biomes: {} (the climate never reaches them here) |
| world/gen/biome.rs | ground families: |
| world/gen/biome.rs | water |
| world/gen/biome.rs | deep_water |
| world/gen/biome.rs | water |
| world/gen/biome.rs | streams and lakes on low ground |
| world/gen/biome.rs | deep_water |
| world/gen/biome.rs | lake centres two or more tiles from any shore |
| world/gen/biome.rs | chosen in {} |
| world/gen/biome.rs |   {:<13}     0  absent: {}, and there are none |
| world/gen/biome.rs |   {:<13}     0  absent: none of {} in this seed |
| world/gen/biome.rs | grassland |
| world/gen/biome.rs |   {:<13}     0  absent: none of {} here, and grassland takes it only when the region leans most to {}; this is {} |
| world/gen/biome.rs | grassland |
| world/gen/biome.rs |   {:<13}     0  absent: {} are here but the patch noise never picked it |
| world/gen/biome.rs | flora draw: {} of {} wild kinds: {} |
| world/gen/biome.rs | flora not drawn: {} |
| world/gen/biome.rs | flora draw: not recorded in this world (legacy save) |
| world/gen/biome.rs | plants: |
| world/gen/biome.rs |   {:<17}     0  not drawn for this world |
| world/gen/biome.rs | the forest field, scaled by biome |
| world/gen/biome.rs | near water, most in fen |
| world/gen/biome.rs | cave floors |
| world/gen/biome.rs | sown by settlers |
| world/gen/biome.rs | left where a tree is felled |
| world/gen/biome.rs | in caverns, under the surface |
| world/gen/biome.rs | the foot of rises, and {} |
| world/gen/biome.rs | trees of {} |
| world/gen/biome.rs | placed outside the surface biomes |
| world/gen/biome.rs | in {} |
| world/gen/caverns.rs | Glimmering |
| world/gen/caverns.rs | Pale |
| world/gen/caverns.rs | Echoing |
| world/gen/caverns.rs | Drowned |
| world/gen/caverns.rs | Sunken |
| world/gen/caverns.rs | Dripping |
| world/gen/caverns.rs | Whispering |
| world/gen/caverns.rs | Long |
| world/gen/caverns.rs | Lantern |
| world/gen/caverns.rs | Old |
| world/gen/caverns.rs | Silent |
| world/gen/caverns.rs | Mothwing |
| world/gen/caverns.rs | Hollow |
| world/gen/caverns.rs | Vault |
| world/gen/caverns.rs | Deep |
| world/gen/caverns.rs | Hall |
| world/gen/caverns.rs | Grotto |
| world/gen/caverns.rs | Undercroft |
| world/gen/caverns.rs | the {} {} |
| world/gen/mod.rs | a valley |
| world/gen/mod.rs | a plain |
| world/gen/mod.rs | a plateau |
| world/gen/mod.rs | a ridge |
| world/gen/mod.rs | a coast |
| world/gen/mod.rs | a marsh |
| world/gen/mouths.rs | mouths: want {want}, {} cave cells near, {} faces |
| world/gen/mouths.rs | mouths: {found} routes found, {failed} failed the walk, {apart} too near another, {} cut |

</details>

<!-- END GENERATED: strings-sim -->

### Strings in the client

Generated from `godot/scripts/` by the same script.

<!-- BEGIN GENERATED: strings-client -->
<!-- Written by tools/docs/readme_tables.py; edit the code, then rerun it. -->

#### On screen

HUD, feed, inspect panel, History, away summary, settings and the arrival screen. `%s`, `%d` and `%.2f` are filled at run time; `[b]` and `[color=...]` are BBCode.

<details><summary>508 strings (click to open)</summary>

| file | function | string |
|---|---|---|
| godot/scripts/main.gd |  | [b]Mouse & Keys[/b] /  / [b]Mouse[/b] / Click any person or animal to inspect them (Follow, ★ Favourite, Go to) / Click any ground, water, or rock tile to inspect what it holds / Drag with any mouse button to pan (dragging stops following) / Mouse wheel zooms toward the pointer / Choose Hide UI to watch. Click or press Esc to return. / Click any feed line or top announcement to look where it happened /  / [b]Keys[/b] / [Space] pause   [1 2 3] speed   [Home] settlement   [Q] colonies / [, .] or PgUp/PgDn   level up and down / [C] camera director   [F] follow inspected   [J] ★ favourites / [P] people   [M] accounts   [H] history   [T] timelapse   [L] legends / [V] what the community has seen   [G] feed rate   [K] waiting work / [N] alerts   [Shift+N] pause on major   [B] details   [I] hide interface / [F10] perception lines   [F11] next sense / [F5] save   [F9] load   [O] settings   [?] help   [U] catch up   [E] feed log / [Ctrl+F1–8] set bookmark, [F1–8] go to it |
| godot/scripts/main.gd | _start_debug_log | OSTROG_FLIGHT_RECORDER |
| godot/scripts/main.gd | _start_debug_log | Flight Recorder could not start:  |
| godot/scripts/main.gd | _start_debug_log | OSTROG_DEBUG_LOG |
| godot/scripts/main.gd | _debug_log_on | command=client seed=%d ticks=%d stage=%s opening=%s load=%s |
| godot/scripts/main.gd | _on_debug_log_toggled | Decision log:  |
| godot/scripts/main.gd | _ready | None of your autosaves could be read. Existing files are untouched and automatic saving is off. |
| godot/scripts/main.gd | _ready | A new region. Watch, or press H for history and O for settings. |
| godot/scripts/main.gd | _show_setup | None of your autosaves could be read. Closing keeps the existing files untouched.  |
| godot/scripts/main.gd | _show_setup | If you begin a new region, it gets its own autosaves. |
| godot/scripts/main.gd | _prepare_new_autosaves | A new autosave ring could not be created. Existing files are untouched. F5 saves manually. |
| godot/scripts/main.gd | _prepare_new_autosaves | AUTOSAVE_RECOVERY could not reserve a separate ring; original rings untouched |
| godot/scripts/main.gd | _save_and_quit | no time left for the final checkpoint |
| godot/scripts/main.gd | _show_close_status | Saving is taking longer than expected. Ostrog will stay open until the write finishes. |
| godot/scripts/main.gd | _show_close_status | Saving before exit… |
| godot/scripts/main.gd | _poll_save_result | saved (%.0f ms capture) |
| godot/scripts/main.gd | _queue_manual_save | saving… |
| godot/scripts/main.gd | _build_ui | Follow [F] |
| godot/scripts/main.gd | _build_ui | Keep the camera on this person [F] |
| godot/scripts/main.gd | _build_ui | ☆ Favourite |
| godot/scripts/main.gd | _build_ui | Mark or unmark this person as a favourite to watch |
| godot/scripts/main.gd | _build_ui | Why? |
| godot/scripts/main.gd | _build_ui | Show why this person is doing what they do: the options they weighed and what they put off |
| godot/scripts/main.gd | _build_ui | Pin memory |
| godot/scripts/main.gd | _build_ui | Pin this person, then inspect a second person to compare their remembered places |
| godot/scripts/main.gd | _build_ui | Moments |
| godot/scripts/main.gd | _build_ui | Read recent records and open links to their recorded causes. Close and reopen to refresh. |
| godot/scripts/main.gd | _build_ui | Go to |
| godot/scripts/main.gd | _build_ui | Centre the camera on this person now |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close the inspect panel [Esc] |
| godot/scripts/main.gd | _build_ui | Character sheet |
| godot/scripts/main.gd | _build_ui | Skills, history, relationships, body and knowledge |
| godot/scripts/main.gd | _build_ui | 10212bfa |
| godot/scripts/main.gd | _build_ui | Block inspection |
| godot/scripts/main.gd | _build_ui | Go to |
| godot/scripts/main.gd | _build_ui | Centre the camera on this block |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close block inspection [Esc] |
| godot/scripts/main.gd | _build_ui | ★ Favourites   (click a person to inspect & star them) |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close favourites [J or Esc] |
| godot/scripts/main.gd | _build_ui | No favourites yet. Click anyone in the region and press '☆ Favourite' on their panel to keep track of them here. |
| godot/scripts/main.gd | _build_ui | People |
| godot/scripts/main.gd | _build_ui | Trades |
| godot/scripts/main.gd | _build_ui | Current trade and strongest skill, ten people at a time |
| godot/scripts/main.gd | _build_ui | Previous |
| godot/scripts/main.gd | _build_ui | Previous ten people |
| godot/scripts/main.gd | _build_ui | Next |
| godot/scripts/main.gd | _build_ui | Next ten people |
| godot/scripts/main.gd | _build_ui | Waiting work [K] |
| godot/scripts/main.gd | _build_ui | Orders unclaimed for an hour or longer |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close people [P or Esc] |
| godot/scripts/main.gd | _build_ui | Nobody lives in the region. |
| godot/scripts/main.gd | _build_ui | Waiting work: what nobody has taken, and why |
| godot/scripts/main.gd | _build_ui | Trades |
| godot/scripts/main.gd | _build_ui | See community trades and skills |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close waiting work [K or Esc] |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close help [? or Esc] |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close history / summary [H or Esc] |
| godot/scripts/main.gd | _build_ui | While you were away |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close Catch Up [Esc] |
| godot/scripts/main.gd | _build_ui | Catch Up:  |
| godot/scripts/main.gd | _build_ui | Feed log |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close feed log [E or Esc] |
| godot/scripts/main.gd | _build_ui | Feed log: show  |
| godot/scripts/main.gd | _build_ui | Name… |
| godot/scripts/main.gd | _build_ui | Keep only the lines naming this person |
| godot/scripts/main.gd | _build_ui | ← Back [Backspace] |
| godot/scripts/main.gd | _build_ui | Return to the previous Legends page [Backspace] |
| godot/scripts/main.gd | _build_ui | World overview |
| godot/scripts/main.gd | _build_ui | Open the top-level world page |
| godot/scripts/main.gd | _build_ui | world:0 |
| godot/scripts/main.gd | _build_ui | world:0 |
| godot/scripts/main.gd | _build_ui | world:0 |
| godot/scripts/main.gd | _build_ui | Close [Esc] |
| godot/scripts/main.gd | _build_ui | Close Legends [L or Esc] |
| godot/scripts/main.gd | _fill_waiting | Nothing is waiting: every order has been taken, or was posted within the hour. |
| godot/scripts/main.gd | _fill_waiting | Go to |
| godot/scripts/main.gd | _fill_waiting | Look where it waits |
| godot/scripts/main.gd | _build_watch_strip | c9dcdf |
| godot/scripts/main.gd | _build_watch_strip | Pause |
| godot/scripts/main.gd | _build_watch_strip | Pause or resume  [Space] |
| godot/scripts/main.gd | _build_watch_strip | Normal speed  [1] |
| godot/scripts/main.gd | _build_watch_strip | Triple speed  [2] |
| godot/scripts/main.gd | _build_watch_strip | Fast forward  [3] |
| godot/scripts/main.gd | _build_watch_strip | People |
| godot/scripts/main.gd | _build_watch_strip | People and trades  [P] |
| godot/scripts/main.gd | _build_watch_strip | Colonies |
| godot/scripts/main.gd | _build_watch_strip | Watch the settlements in this region  [Q] |
| godot/scripts/main.gd | _build_watch_strip | Events |
| godot/scripts/main.gd | _build_watch_strip | Read recent events  [E] |
| godot/scripts/main.gd | _build_watch_strip | Arrivals |
| godot/scripts/main.gd | _build_watch_strip | Show or hide the travellers at the crossing |
| godot/scripts/main.gd | _build_watch_strip | Details  ▴ |
| godot/scripts/main.gd | _build_watch_strip | Show the full interface  [B] |
| godot/scripts/main.gd | _build_watch_strip | Hide UI |
| godot/scripts/main.gd | _build_watch_strip | Watch the world alone  [I]    ·    Click or press Esc to return |
| godot/scripts/main.gd | _build_watch_strip | e5edef |
| godot/scripts/main.gd | _watch_action | Hide |
| godot/scripts/main.gd | _update_watch_strip | Play |
| godot/scripts/main.gd | _update_watch_strip | Pause |
| godot/scripts/main.gd | _update_watch_strip | spd1 |
| godot/scripts/main.gd | _update_watch_strip | spd2 |
| godot/scripts/main.gd | _update_watch_strip | spd3 |
| godot/scripts/main.gd | _update_watch_strip | ffce7e |
| godot/scripts/main.gd | _update_watch_strip | People   %d |
| godot/scripts/main.gd | _update_watch_strip | Close |
| godot/scripts/main.gd | _update_watch_strip | Arrivals |
| godot/scripts/main.gd | _set_more | Less  ▾ |
| godot/scripts/main.gd | _set_more | More  ▴ |
| godot/scripts/main.gd | _build_bottom_bar | Colonies |
| godot/scripts/main.gd | _build_bottom_bar | Watch local settlements  [Q] |
| godot/scripts/main.gd | _build_bottom_bar | ffda97 |
| godot/scripts/main.gd | _build_bottom_bar | More |
| godot/scripts/main.gd | _build_bottom_bar | Levels, timelapse, knowledge, feed, alerts and camera marks |
| godot/scripts/main.gd | _build_bottom_bar | ▼ Quiet |
| godot/scripts/main.gd | _build_bottom_bar | Return to the compact viewing strip  [B] |
| godot/scripts/main.gd | _build_bottom_bar | Keep playing [Esc] |
| godot/scripts/main.gd | _build_bottom_bar | Keep the region as it is |
| godot/scripts/main.gd | _build_bottom_bar | Load |
| godot/scripts/main.gd | _build_bottom_bar | Load the saved region |
| godot/scripts/main.gd | _build_bottom_bar | Return / recover [Esc] |
| godot/scripts/main.gd | _build_bottom_bar | Return to retry with F5 or recover a save with F9 |
| godot/scripts/main.gd | _build_bottom_bar | Exit without saving |
| godot/scripts/main.gd | _build_bottom_bar | Discard changes since the last save and exit |
| godot/scripts/main.gd | _build_bottom_bar | Camera bookmarks (F1–F8) |
| godot/scripts/main.gd | _build_bottom_bar | Close |
| godot/scripts/main.gd | _build_bottom_bar | Close bookmarks |
| godot/scripts/main.gd | _build_bottom_bar | Go F%d |
| godot/scripts/main.gd | _build_bottom_bar | Jump to bookmark F%d [F%d] |
| godot/scripts/main.gd | _build_bottom_bar | bookmark %d not set yet (click Set) |
| godot/scripts/main.gd | _build_bottom_bar | Set |
| godot/scripts/main.gd | _build_bottom_bar | Save current camera to bookmark F%d [Ctrl+F%d] |
| godot/scripts/main.gd | _build_bottom_bar | bookmark %d set |
| godot/scripts/main.gd | _set_bar_visible | ▼ Quiet |
| godot/scripts/main.gd | _set_bar_visible | ▲ Bar |
| godot/scripts/main.gd | _set_feed_rate | Feed rate:  |
| godot/scripts/main.gd | _cycle_name_tags | Name tags:  |
| godot/scripts/main.gd | _cycle_name_tags | name tags:  |
| godot/scripts/main.gd | _cycle_feed_rate | feed rate:  |
| godot/scripts/main.gd | _on_bar_pressed | spd1 |
| godot/scripts/main.gd | _on_bar_pressed | spd2 |
| godot/scripts/main.gd | _on_bar_pressed | spd3 |
| godot/scripts/main.gd | _on_bar_pressed | world:0 |
| godot/scripts/main.gd | _on_bar_pressed | world:0 |
| godot/scripts/main.gd | _on_bar_pressed | view: %s |
| godot/scripts/main.gd | _on_bar_pressed | what the community has seen |
| godot/scripts/main.gd | _on_bar_pressed | announce:  |
| godot/scripts/main.gd | _on_bar_pressed | pause on major events:  |
| godot/scripts/main.gd | _update_bar_buttons | ▶ Play |
| godot/scripts/main.gd | _update_bar_buttons | ⏸ Pause |
| godot/scripts/main.gd | _update_bar_buttons | Director: on |
| godot/scripts/main.gd | _update_bar_buttons | Director: off |
| godot/scripts/main.gd | _update_bar_buttons | Known: on |
| godot/scripts/main.gd | _update_bar_buttons | Known: all |
| godot/scripts/main.gd | _update_bar_buttons | Feed:  |
| godot/scripts/main.gd | _update_bar_buttons | Alerts:  |
| godot/scripts/main.gd | _update_bar_buttons | Pause!: on |
| godot/scripts/main.gd | _update_bar_buttons | Pause!: off |
| godot/scripts/main.gd | _update_bar_buttons | ★ Favs (%d) |
| godot/scripts/main.gd | _update_bar_buttons | ★ Favs |
| godot/scripts/main.gd | _update_inspect_buttons | Following [F] |
| godot/scripts/main.gd | _update_inspect_buttons | Follow [F] |
| godot/scripts/main.gd | _update_inspect_buttons | Why? (on) |
| godot/scripts/main.gd | _update_inspect_buttons | Why? |
| godot/scripts/main.gd | _update_inspect_buttons | ★ Favourited |
| godot/scripts/main.gd | _update_inspect_buttons | ☆ Favourite |
| godot/scripts/main.gd | _toggle_accounts | crossing:0 |
| godot/scripts/main.gd | _toggle_accounts | crossing:0 |
| godot/scripts/main.gd | _toggle_arrival_cards | Hide |
| godot/scripts/main.gd | _toggle_arrival_cards | Show |
| godot/scripts/main.gd | _build_arrival | THE ARRIVALS |
| godot/scripts/main.gd | _build_arrival | eed198 |
| godot/scripts/main.gd | _build_arrival | Hide |
| godot/scripts/main.gd | _build_arrival | Collapse or reopen the arrival cards |
| godot/scripts/main.gd | _build_arrival | Follow   ·    |
| godot/scripts/main.gd | _build_arrival | Follow %s and inspect their choices |
| godot/scripts/main.gd | _build_arrival | ffdda5 |
| godot/scripts/main.gd | _build_arrival | At the crossing   ·    |
| godot/scripts/main.gd | _build_arrival | 9bd6cb |
| godot/scripts/main.gd | _build_arrival | Accounts [M] |
| godot/scripts/main.gd | _build_arrival | Read each founder’s account of the missing |
| godot/scripts/main.gd | _build_arrival | People [P] |
| godot/scripts/main.gd | _build_arrival | See the full community |
| godot/scripts/main.gd | _build_arrival | Waiting work [K] |
| godot/scripts/main.gd | _build_arrival | Which orders are waiting, and why? |
| godot/scripts/main.gd | _show_character | This person is no longer here. |
| godot/scripts/main.gd | _show_character | CHARACTER SHEET     /      |
| godot/scripts/main.gd | _show_character | 9fd8d2 |
| godot/scripts/main.gd | _show_character | Refresh |
| godot/scripts/main.gd | _show_character | Update this snapshot without changing the page |
| godot/scripts/main.gd | _show_character | People |
| godot/scripts/main.gd | _show_character | Open the community list |
| godot/scripts/main.gd | _show_character | Close [Esc] |
| godot/scripts/main.gd | _show_character | Return to watching |
| godot/scripts/main.gd | _refresh_people | All activity |
| godot/scripts/main.gd | _refresh_people | Trades |
| godot/scripts/main.gd | _refresh_people | Trades   ·   %d–%d of %d |
| godot/scripts/main.gd | _fill_people | Sheet |
| godot/scripts/main.gd | _fill_people | Read %s’s character sheet |
| godot/scripts/main.gd | _fill_people | Inspect |
| godot/scripts/main.gd | _fill_people | Open %s's inspect panel |
| godot/scripts/main.gd | _fill_people | Following |
| godot/scripts/main.gd | _fill_people | Follow |
| godot/scripts/main.gd | _fill_people | Keep the camera on %s (dragging stops follow) |
| godot/scripts/main.gd | _fill_people | Remove %s from favourites |
| godot/scripts/main.gd | _update_hud | director: %s |
| godot/scripts/main.gd | _update_hud | on, watching %s |
| godot/scripts/main.gd | _update_hud | pop %d |
| godot/scripts/main.gd | _update_hud |   ·  [M] Accounts |
| godot/scripts/main.gd | _update_hud |  / Perception hidden in discovery view · V to show the map |
| godot/scripts/main.gd | _update_hud | all channels |
| godot/scripts/main.gd | _update_hud |  / F10  Perception   ·   F11  %s   ·   %s |
| godot/scripts/main.gd | _update_hud | select a creature to isolate |
| godot/scripts/main.gd | _update_hud | selected creature |
| godot/scripts/main.gd | _update_hud |  / Blue sight   ·   Green smell   ·   Amber sound   ·   Pink touch   ·   Mint taste   ·   Orange wildlife   ·   Violet recall   ·   White route |
| godot/scripts/main.gd | _push_feed | paused:  |
| godot/scripts/main.gd | _on_moment_link | That person is no longer here. |
| godot/scripts/main.gd | _update_inspect | [url=decision_details]Back to the short version[/url] /  |
| godot/scripts/main.gd | _update_inspect | Unpin memory |
| godot/scripts/main.gd | _update_inspect | Pin memory |
| godot/scripts/main.gd | _update_inspect | Hide moments |
| godot/scripts/main.gd | _update_inspect | Moments |
| godot/scripts/main.gd | _update_inspect | Remembered places |
| godot/scripts/main.gd | _update_inspect | Moments · through tick %d |
| godot/scripts/main.gd | _update_inspect |  / No recent personal records. /  |
| godot/scripts/main.gd | _update_inspect | [color=#8fa6c8]a people who %s[/color] /  |
| godot/scripts/main.gd | _update_inspect | ; who  |
| godot/scripts/main.gd | _update_inspect |  / surface: %s /  |
| godot/scripts/main.gd | _update_inspect | skills: %s /  |
| godot/scripts/main.gd | _update_inspect | carries [color=#e0c890]%s[/color] /  |
| godot/scripts/main.gd | _update_inspect | armed with [color=#e0b0a0]%s[/color] /  |
| godot/scripts/main.gd | _update_inspect |  / equipped / wearing: /  |
| godot/scripts/main.gd | _update_inspect | inventory: /  |
| godot/scripts/main.gd | _update_inspect | knows how: /  |
| godot/scripts/main.gd | _update_inspect | has heard: /  |
| godot/scripts/main.gd | _update_inspect | partner: %s /  |
| godot/scripts/main.gd | _update_inspect | parents: %s /  |
| godot/scripts/main.gd | _update_inspect | children: %s /  |
| godot/scripts/main.gd | _update_inspect | customs: /  |
| godot/scripts/main.gd | _update_inspect | mood: %s |
| godot/scripts/main.gd | _update_inspect | , because: %s |
| godot/scripts/main.gd | _update_inspect | feels: %s /  |
| godot/scripts/main.gd | _update_inspect | people: %s /  |
| godot/scripts/main.gd | _update_inspect | believes: /  |
| godot/scripts/main.gd | _update_inspect | before the portal, in %s: /  |
| godot/scripts/main.gd | _update_inspect | the old village |
| godot/scripts/main.gd | _update_inspect | remembers: /  |
| godot/scripts/main.gd | _update_inspect | knows %d things · latest sightings /  |
| godot/scripts/main.gd | _show_catch_up | Catch Up |
| godot/scripts/main.gd | _show_catch_up | [color=#9a9a9a]Nothing to show yet for this span.[/color] |
| godot/scripts/main.gd | _open_catch_up | While you were away  (%.1f game-hours) |
| godot/scripts/main.gd | _open_catch_up | [color=#9a9a9a]Nothing to tell.[/color] /  |
| godot/scripts/main.gd | _open_catch_up |  / [color=#9a9a9a]Esc to close[/color] |
| godot/scripts/main.gd | _refresh_letter_box | Read the dawn letter about this day |
| godot/scripts/main.gd | _open_dawn_letter | Dawn letter:  |
| godot/scripts/main.gd | _open_dawn_letter |  / [color=#9a9a9a]Esc to close[/color] |
| godot/scripts/main.gd | _show_legends | world:0 |
| godot/scripts/main.gd | _show_legends |  /  / [color=#9a9a9a]L or Esc to close   Backspace: back   the slider shows the world in any year[/color] |
| godot/scripts/main.gd | _on_legends_link | world:0 |
| godot/scripts/main.gd | _survey_legends | Hover to survey   ·   Scroll to zoom   ·   Right-drag to pan |
| godot/scripts/main.gd | _on_legends_year | This world has no map beyond the region. |
| godot/scripts/main.gd | _on_legends_year | the year before the portal |
| godot/scripts/main.gd | _on_legends_year | %d years before the portal |
| godot/scripts/main.gd | _on_legends_year | The world %s (arrival in gold, ruins dark%s) |
| godot/scripts/main.gd | _on_legends_year | , ringed: where those away are |
| godot/scripts/main.gd | _set_timelapse_recording | timelapse needs a renderer; no snapshots were started |
| godot/scripts/main.gd | _capture_timelapse | timelapse: this world went differently from the stored samples; samples from here on were removed |
| godot/scripts/main.gd | _capture_timelapse | png_sha256 |
| godot/scripts/main.gd | _capture_timelapse | timelapse snapshot failed (error %d) |
| godot/scripts/main.gd | _capture_timelapse | TIMELAPSE_FAILED tick %d error %d |
| godot/scripts/main.gd | _process | [b]The region's story has ended.[/b] /  / %s /  / The region goes on without them. [Esc] to close. |
| godot/scripts/main.gd | _check_sim_failure | [b]The simulation has stopped.[/b] /  / What happened: %s. Nothing more will happen in this region, and it cannot be saved. Press F9 to load your manual save, or quit and reopen to return to your last autosave. [Esc] to close. |
| godot/scripts/main.gd | _check_sim_failure | SIM_STOPPED %s |
| godot/scripts/main.gd | _do_load_manual | load failed:  |
| godot/scripts/main.gd | _do_load_manual | Loaded manual save. Automatic saving is unavailable. Use F5 to save manually. |
| godot/scripts/main.gd | _do_load_manual | loaded manual save |
| godot/scripts/main.gd | _unhandled_input | pause on major events:  |
| godot/scripts/main.gd | _unhandled_input | announce:  |
| godot/scripts/main.gd | _unhandled_input | relationship lines:  |
| godot/scripts/main.gd | _unhandled_input | world:0 |
| godot/scripts/main.gd | _unhandled_input | world:0 |
| godot/scripts/main.gd | _unhandled_input | view: %s |
| godot/scripts/main.gd | _unhandled_input | what the community has seen |
| godot/scripts/main.gd | _unhandled_input | bookmark %d set |
| godot/scripts/main.gd | _write_automation_json | AUTOMATION_JSON_FAILED %s |
| godot/scripts/main.gd | _do_shot | SHOT_FAILED %s (error %d) |
| godot/scripts/main.gd | _add_release_check | Check for updates |
| godot/scripts/main.gd | _add_release_check | Check the configured release feed without downloading or installing anything |
| godot/scripts/main.gd | _add_release_check | Checks do not pause the region or install updates. |
| godot/scripts/main.gd | _start_release_check | The check could not start. |
| godot/scripts/main.gd | _start_release_check | Checking the release feed… |
| godot/scripts/main.gd | _poll_release_check | Ostrog %s is available. Save and exit before installing an update. |
| godot/scripts/main.gd | _poll_release_check | Ostrog %s is available. See Settings. |
| godot/scripts/main.gd | _poll_release_check | This release is up to date. |
| godot/scripts/main.gd | _poll_release_check | Update checks are deferred in the launcher settings. |
| godot/scripts/main.gd | _poll_release_check | The release feed could not be verified. |
| godot/scripts/main.gd | _poll_release_check | The release feed is unavailable. Try again later. |
| godot/scripts/main.gd | _build_settings | Settings |
| godot/scripts/main.gd | _build_settings | Close [Esc] |
| godot/scripts/main.gd | _build_settings | Close settings [O or Esc] |
| godot/scripts/main.gd | _build_settings | Master volume |
| godot/scripts/main.gd | _build_settings | Ambient volume |
| godot/scripts/main.gd | _build_settings | Effects volume |
| godot/scripts/main.gd | _build_settings | Music volume |
| godot/scripts/main.gd | _build_settings | Autosave |
| godot/scripts/main.gd | _build_settings | Feed rate:  |
| godot/scripts/main.gd | _build_settings | Cycle feed rate: calm (notable only), normal, or full [G] |
| godot/scripts/main.gd | _build_settings | Name tags:  |
| godot/scripts/main.gd | _build_settings | Cycle the names over people: off, favourites and the followed person, or everyone when zoomed in |
| godot/scripts/main.gd | _build_settings | Mood cues |
| godot/scripts/main.gd | _build_settings | Underfoot marks brighten from miserable to cheerful. A pulsing mark means near breaking. |
| godot/scripts/main.gd | _build_settings | Camera director |
| godot/scripts/main.gd | _build_settings | Perception lines (F10)    Cycle channels (F11) |
| godot/scripts/main.gd | _build_settings | Debug decision log (writes every decision to a file) |
| godot/scripts/main.gd | _build_settings | Decision log:  |
| godot/scripts/main.gd | _build_settings | Saves:  |
| godot/scripts/main.gd | _build_settings | Your files and data |
| godot/scripts/main.gd | _build_settings | Every file Ostrog keeps on this computer, its size, and whether it is ever sent |
| godot/scripts/main.gd | _inspection_heading | [b]%s[/b]  %s, %d years / %s /  |
| godot/scripts/main.gd | _inspection_heading | Sleeping place ·  |
| godot/scripts/main.gd | _report_automatic_load | Recovered %s at %s because the primary save could not be read. |
| godot/scripts/history_panel.gd |  | Nothing notable is recorded for this year. |
| godot/scripts/history_panel.gd |  | Nothing notable is recorded in this group for this year. |
| godot/scripts/history_panel.gd |  | All |
| godot/scripts/history_panel.gd |  | Lives |
| godot/scripts/history_panel.gd |  | Troubles |
| godot/scripts/history_panel.gd |  | Customs |
| godot/scripts/history_panel.gd |  | Building |
| godot/scripts/history_panel.gd |  | World |
| godot/scripts/history_panel.gd | text | [b]History[/b] /  /  |
| godot/scripts/history_panel.gd | text | [color=#9a9a9a]Select a year to open or close its record[/color] /  |
| godot/scripts/history_panel.gd | text |  / [b]The record[/b] /  |
| godot/scripts/history_panel.gd | text |  / [b]Why they do what they do[/b] /  |
| godot/scripts/history_panel.gd | text |  / [b]The region before the portal[/b] /  |
| godot/scripts/history_panel.gd | text |  / [b]The wider world[/b]  [color=#9a9a9a][L] Legends has every year[/color] /  |
| godot/scripts/history_panel.gd | text |  / [color=#9a9a9a]H or Esc to close   [V] toggles the view to what the community has seen[/color] |
| godot/scripts/history_panel.gd | _year_text |     [color=#9a9a9a]Show[/color]  %s /  |
| godot/scripts/history_panel.gd | _year_text | [url=year:%d]close year[/url] |
| godot/scripts/history_panel.gd | _year_text |     [color=#9a9a9a]%s record, oldest first: page %d of %d (%d %s)[/color] /  |
| godot/scripts/history_panel.gd | _year_text | [url=year:%d:%d]< earlier[/url] |
| godot/scripts/history_panel.gd | _year_text | [url=year:%d:%d]later >[/url] |
| godot/scripts/setup.gd |  | Arrival region |
| godot/scripts/setup.gd |  | Peoples |
| godot/scripts/setup.gd |  | Travellers |
| godot/scripts/setup.gd |  | Beliefs |
| godot/scripts/setup.gd |  | Review |
| godot/scripts/setup.gd | _ready | Button |
| godot/scripts/setup.gd | _ready | Button |
| godot/scripts/setup.gd | _ready | Button |
| godot/scripts/setup.gd | _ready | ddbf80 |
| godot/scripts/setup.gd | _ready | f6e3bd |
| godot/scripts/setup.gd | _ready | a5c8ca |
| godot/scripts/setup.gd | _ready | Back |
| godot/scripts/setup.gd | _ready | Review current choices |
| godot/scripts/setup.gd | _ready | Skip the remaining steps. You can still change anything before the crossing. |
| godot/scripts/setup.gd | _primary | efd099 |
| godot/scripts/setup.gd | _primary | ffe4ac |
| godot/scripts/setup.gd | goto | WORLD SETUP     /     %d OF %d |
| godot/scripts/setup.gd | goto | ffdda2 |
| godot/scripts/setup.gd | goto | Begin the crossing |
| godot/scripts/setup.gd | goto | Next    ·     |
| godot/scripts/setup.gd | _validate | %d of 3 selected   ·   Choose a traveller to replace one of the three. |
| godot/scripts/setup.gd | _validate | %d of 3 selected   ·   Choose %d more. |
| godot/scripts/setup.gd | _validate | Choose a highlighted traveller to replace, or cancel the swap. |
| godot/scripts/setup.gd | _validate | Keep the defaults and review, or choose where the three arrive. |
| godot/scripts/setup.gd | _validate | Select three people on the Travellers page before beginning. |
| godot/scripts/setup.gd | _validate | Open Peoples and include at least one kind that lives above ground. |
| godot/scripts/setup.gd | _deity_page | The Missing Seven |
| godot/scripts/setup.gd | _deity_page | Classic arrival |
| godot/scripts/setup.gd | _deity_page | Opening scenario |
| godot/scripts/setup.gd | _deity_page | Change opening scenario |
| godot/scripts/setup.gd | _deity_page | OPENING SCENARIO       /       CHANGE  ▾ |
| godot/scripts/setup.gd | _deity_page | a7dedd |
| godot/scripts/setup.gd | _deity_page | ffe7b6 |
| godot/scripts/setup.gd | _deity_page | ebf1ee |
| godot/scripts/setup.gd | _deity_page | Follow their choices, hear their stories and see what they build. |
| godot/scripts/setup.gd | _deity_page | acd3d2 |
| godot/scripts/setup.gd | _deity_page | Ten stepped through the portal. Three reached the stone together. What happened to the other seven? Each survivor decides when to search and whom to believe. |
| godot/scripts/setup.gd | _deity_page | Three travellers reach the stone together. The others are scattered across the region. A chance meeting or a rumour may bring them back together. |
| godot/scripts/setup.gd | _deity_page | ffdc94 |
| godot/scripts/setup.gd | _deity_page | a7dedd |
| godot/scripts/setup.gd | _deity_page | Who watches this world? |
| godot/scripts/setup.gd | _deity_page | ffe3ad |
| godot/scripts/setup.gd | _deity_page | The watcher shapes the region's history and weather. The people make their own decisions. |
| godot/scripts/setup.gd | _deity_page | b6cfd1 |
| godot/scripts/setup.gd | _deity_page | Valleys under |
| godot/scripts/setup.gd | _deity_page | Regions under |
| godot/scripts/setup.gd | _deity_page | c2d4da |
| godot/scripts/setup.gd | _deity_page | ✓  Selected |
| godot/scripts/setup.gd | _deity_page | Choose  |
| godot/scripts/setup.gd | _valley_page | World seed |
| godot/scripts/setup.gd | _valley_page | Another world |
| godot/scripts/setup.gd | _valley_page | Shape the region myself |
| godot/scripts/setup.gd | _valley_page | Wet |
| godot/scripts/setup.gd | _valley_page | Mild |
| godot/scripts/setup.gd | _valley_page | Stony |
| godot/scripts/setup.gd | _valley_page | How deep the region's past runs |
| godot/scripts/setup.gd | _valley_page | %d years |
| godot/scripts/setup.gd | _valley_page | No recent hamlets or graves. Earlier works may still survive. |
| godot/scripts/setup.gd | _valley_page | A generation or two of hamlets; their ruins are still standing. |
| godot/scripts/setup.gd | _valley_page | Several lifetimes: hamlets founded, burned, emptied and settled again. |
| godot/scripts/setup.gd | _valley_page | Centuries: old foundations under newer ones, stone ruins, long-dead names. |
| godot/scripts/setup.gd | _valley_page | Annual world chronicles |
| godot/scripts/setup.gd | _valley_page | %d years |
| godot/scripts/setup.gd | _valley_page | Earlier ages before the annual chronicles |
| godot/scripts/setup.gd | _valley_page | efce8a |
| godot/scripts/setup.gd | _valley_page | None |
| godot/scripts/setup.gd | _valley_page | %d years |
| godot/scripts/setup.gd | _valley_page | TERRAIN |
| godot/scripts/setup.gd | _valley_page | efce8a |
| godot/scripts/setup.gd | _valley_page | cedeD9 |
| godot/scripts/setup.gd | _valley_page | f3ce8b |
| godot/scripts/setup.gd | _valley_page | WORLD ATLAS |
| godot/scripts/setup.gd | _valley_page | Show habitable land |
| godot/scripts/setup.gd | _valley_page | Fit world |
| godot/scripts/setup.gd | _valley_page | Click to settle     ·     Scroll to zoom     ·     Right-drag to pan |
| godot/scripts/setup.gd | _valley_page | acc7c6 |
| godot/scripts/setup.gd | _valley_page | efdab7 |
| godot/scripts/setup.gd | _valley_page | ARRIVAL REGION |
| godot/scripts/setup.gd | _valley_page | c5dcda |
| godot/scripts/setup.gd | choose_region | People cannot settle here. The gold pin still marks your region. |
| godot/scripts/setup.gd | _refresh_preview | Drawing the region... |
| godot/scripts/setup.gd | _collect_preview |  / The red mark is where the portal opens. |
| godot/scripts/setup.gd | _party_page | Select a name to compare the ten. Three will reach the stone together. |
| godot/scripts/setup.gd | _party_page | b7cfd4 |
| godot/scripts/setup.gd | _party_page | Reroll all ten |
| godot/scripts/setup.gd | _party_page | ffda94 |
| godot/scripts/setup.gd | _party_page | Remove |
| godot/scripts/setup.gd | _party_page | Swap in |
| godot/scripts/setup.gd | _party_page | Choose |
| godot/scripts/setup.gd | _party_page | Replace |
| godot/scripts/setup.gd | _party_page | Cancel |
| godot/scripts/setup.gd | _party_page | Swap in |
| godot/scripts/setup.gd | _party_page | One of the three arrivals |
| godot/scripts/setup.gd | _party_page | Travelling separately |
| godot/scripts/setup.gd | _party_page | a4d4cc |
| godot/scripts/setup.gd | _party_page | Reroll  |
| godot/scripts/setup.gd | _held_page | Each of them arrives with beliefs their own life taught them. If the  |
| godot/scripts/setup.gd | _held_page | three hold something in common, it joins what each one already believes; it does not  |
| godot/scripts/setup.gd | _held_page | replace it, and hard experience can still turn them. Leave a row at "each their own"  |
| godot/scripts/setup.gd | _held_page | to let their lives decide. |
| godot/scripts/setup.gd | _held_page | each their own |
| godot/scripts/setup.gd | _peoples_page | The world beyond the region is lived in by peoples of several kinds.  |
| godot/scripts/setup.gd | _peoples_page | Choose which kinds there can be and how rare each is. Rarity sets how a kind starts, not  |
| godot/scripts/setup.gd | _peoples_page | how it ends: a rare people has no land of its own and lives as households among others;  |
| godot/scripts/setup.gd | _peoples_page | a legendary one's land fails it over the centuries. The world's history decides the rest. |
| godot/scripts/setup.gd | _peoples_page | Peoples in the world: |
| godot/scripts/setup.gd | _peoples_page | kinds of its own: %s |
| godot/scripts/setup.gd | _peoples_page | What this seed would draw: |
| godot/scripts/setup.gd | _peoples_page | The kinds there can be: |
| godot/scripts/setup.gd | _peoples_changed | Nobody could live in that world: leave in at least one kind that lives above ground. |
| godot/scripts/setup.gd | _peoples_changed |  (no land of its own) |
| godot/scripts/setup.gd | _peoples_changed |  (its land failing) |
| godot/scripts/setup.gd | _peoples_changed | The %s, %s %s%s |
| godot/scripts/setup.gd | _summary_page | The Missing Seven |
| godot/scripts/setup.gd | _summary_page | Classic arrival |
| godot/scripts/setup.gd | _summary_page | ffe4b0 |
| godot/scripts/setup.gd | _summary_page | World seed %d    /    Region %d    /    %s    /    Watched by %s |
| godot/scripts/setup.gd | _summary_page | c2d8dd |
| godot/scripts/setup.gd | _summary_page | ARRIVING TOGETHER |
| godot/scripts/setup.gd | _summary_page | a5dad4 |
| godot/scripts/setup.gd | _summary_page | %s   ·   %d years |
| godot/scripts/setup.gd | _summary_page | ffe3ad |
| godot/scripts/setup.gd | _summary_page | bacdd4 |
| godot/scripts/setup.gd | _summary_page | abdbd5 |
| godot/scripts/setup.gd | _summary_page | Shared beliefs    /     |
| godot/scripts/setup.gd | _summary_page | Each brings their own |
| godot/scripts/setup.gd | _summary_page | c2d8dd |
| godot/scripts/setup.gd | _summary_page | LIFE IN THE REGION |
| godot/scripts/setup.gd | _summary_page | a5dad4 |
| godot/scripts/setup.gd | _summary_page | Enhanced decisions (experimental) |
| godot/scripts/setup.gd | _summary_page | People can initiate projects, weigh personal and shared needs, and ask each other for help. Open Why? to see what shaped a choice. |
| godot/scripts/setup.gd | _summary_page | b7cbd1 |
| godot/scripts/setup.gd | _summary_page | Life paths |
| godot/scripts/setup.gd | _summary_page | b7cbd1 |
| godot/scripts/setup.gd | _summary_page | Track careers, rare classes, pregnancy and childhood. |
| godot/scripts/setup.gd | _summary_page | Life paths and earlier ages are off. Local history and annual chronicles still run. |
| godot/scripts/setup.gd | _summary_page |  Earlier ages cover %d years. People may find and study surviving records. |
| godot/scripts/setup.gd | _summary_page | The world will recount %d years of annual chronicles and %d years of local history before the crossing. |
| godot/scripts/setup.gd | _summary_page | a5dad4 |
| godot/scripts/setup.gd | _summary_page | Use the tabs to edit any choice before you begin. |
| godot/scripts/setup.gd | refused | Could not begin: %s. |
| godot/scripts/world_view.gd | setup | ostrog/render/world_renderer |
| godot/scripts/persist.gd |  | auto-region- |
| godot/scripts/persist.gd | start_separate_ring | .reserved |
| godot/scripts/persist.gd | start_separate_ring | .reserved |
| godot/scripts/audio/sound.gd | _buses | Master |
| godot/scripts/audio/sound.gd | ui | %.2f %s ui ui |
| godot/scripts/render/entity_layer.gd | _person_offset | 65c9cc |
| godot/scripts/render/entity_layer.gd | _person_offset | fff28a |
| godot/scripts/render/entity_layer.gd | _cold_hearth | a8acb7 |
| godot/scripts/render/entity_layer.gd | _figure | dac7bb |
| godot/scripts/render/overlay_layer.gd | _mark | 74d7ff |
| godot/scripts/render/overlay_layer.gd | _mark | 8df39a |
| godot/scripts/render/overlay_layer.gd | _mark | ffcf63 |
| godot/scripts/render/overlay_layer.gd | _mark | ff8ab7 |
| godot/scripts/render/overlay_layer.gd | _mark | ff985f |
| godot/scripts/render/overlay_layer.gd | _mark | cc9aff |
| godot/scripts/render/overlay_layer.gd | _mark | 6ff4d7 |
| godot/scripts/render/overlay_layer.gd | _draw_contacts |   %dm ago |

</details>

#### Console (stdout)

What the client prints; scripts and testers grep for these (SHOT_SAVED, SHOT_FAILED, UNKNOWN_FLAG, SAVE, LOAD, IGNITE, FOOTAGE_FRAME, FOOTAGE_DONE, WIZARD_SHOT).

| file | function | string |
|---|---|---|
| godot/scripts/main.gd | _parse_args | UNKNOWN_FLAG %s (ignored) |
| godot/scripts/main.gd | _debug_log_on | DEBUG_LOG on: %s |
| godot/scripts/main.gd | _ready | opening %s -> %s |
| godot/scripts/main.gd | _ready | LOAD %s -> %s |
| godot/scripts/main.gd | _ready | AUTOSAVE_RECOVERY unresolved; original rings untouched |
| godot/scripts/main.gd | _ready | HUNGRY %s |
| godot/scripts/main.gd | _fresh_world | opening failed (%s), falling back to a generated world |
| godot/scripts/main.gd | _show_setup | AUTOSAVE_RECOVERY unresolved; original rings untouched |
| godot/scripts/main.gd | _save_viewport | WIZARD_SHOT %s FAILED (no viewport image) |
| godot/scripts/main.gd | _save_viewport | WIZARD_SHOT %s err %d size %s |
| godot/scripts/main.gd | _on_setup_chosen | BEGIN REFUSED (%s) |
| godot/scripts/main.gd | _prepare_new_autosaves | AUTOSAVE_RECOVERY using separate ring %s |
| godot/scripts/main.gd | _after_begin | HUNGRY %s |
| godot/scripts/main.gd | _world_ready | IGNITE %s -> %s |
| godot/scripts/main.gd | _world_ready | BANDS %s |
| godot/scripts/main.gd | _world_ready | world %s view_z %d centre %s founding %s missing_assets %s |
| godot/scripts/main.gd | _exit_without_saving | EXIT WITHOUT SAVING AFTER FAILED CLOSE |
| godot/scripts/main.gd | _observe_dawn_letters | DAWN_LETTER not rendered for %d dawn(s) at tick %d |
| godot/scripts/main.gd | _capture_timelapse | TIMELAPSE_FRAME tick %d seed %d bytes %d retained %d replay %s |
| godot/scripts/main.gd | _write_automation_json | AUTOMATION_JSON %s |
| godot/scripts/main.gd | _save_at_end | SAVE %s -> %s (%s, capture %.1f ms) |
| godot/scripts/main.gd | _do_shot | SHOT_FAILED %s: --headless draws nothing, so there is no picture to save. Run without --headless (on Linux, under Xvfb as tools/shots/shot.sh does). |
| godot/scripts/main.gd | _do_shot | SHOT_SAVED %s |
| godot/scripts/main.gd | _do_footage | FOOTAGE_FRAME %d %s |
| godot/scripts/main.gd | _do_footage | FOOTAGE_DONE |
| godot/scripts/main.gd | _report_automatic_load | loaded %s |
| godot/scripts/world_view.gd | setup | Using layered world art; experimental batches are available in the frame-prep benchmark. |

<!-- END GENERATED: strings-client -->

### Regenerating the tables

    python3 tools/docs/readme_tables.py           # rewrite every generated block in this README
    python3 tools/docs/readme_tables.py --check   # train: exit 1 if a block is out of date
    python3 tools/docs/readme_tables.py --validate-reference  # ordinary PR: validate source contracts
    python3 tools/docs/readme_images.py           # the thumbnail and contact sheets in docs/readme/

`readme_tables.py` is stdlib only and rewrites only the text between each pair of
BEGIN GENERATED and END GENERATED comment markers; everything else is hand-written. Ordinary
PRs leave the generated blocks alone; the drain regenerates them once per train after the last
merge, then checks their exact contents. String tables use source paths and literal text (and
client function names) rather than line numbers so unrelated line movement does not churn them.
Both validation modes fail on contract warnings, including a missing source, client name array
out of order with its Rust enum, undocumented `agents()` field, or an asset without provenance.
The save map remains strict in every mode. The HUD image `docs/readme/hud_seed1.png`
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
| STRUCT_NAME | 30 | Campfire | campfire | ok |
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
| 22 | night_drift | `crate::mind::night_drift::hourly` | a person's own night moves with their life (OST-538) |
| 23 | societies | `crate::societies::step` | secret societies, and betrayal (#322) |
| 24 | social | `crate::social::step` | good turns repaid (#295) |
| 25 | crafts | `crafts::step` | crafts as personal knowledge: loss, lessons (C70) |
| 26 | fostering | `crate::fostering::step` | orphans taken in (#341) |
| 27 | ties | `crate::ties::step` | visits across a divided loyalty (#348) |
| 28 | expedition | `expedition::step` | caravans form, leave, travel in day-steps, return (hourly) |
| 29 | journeys | `crate::journeys::step` | away on their own and back, still one of them (#347) |
| 30 | tribute | `crate::tribute::step` | envoys with a demand, and the answer carried home |
| 31 | threats | `crate::threat::step` | hungry places beyond the valley, and the bands they send |
| 32 | homecoming | `strain::come_home` | those back on the map grieve kin who died meanwhile (OST-227) |
| 33 | work_sweep | `work::sweep` | execute work plans; lease sweep; designation effects |
| 34 | perceive | `perceive::step` | local perception into knowledge (striped) |
| 35 | needs | `needs::step` | needs decay by activity |
| 36 | initiative | `crate::initiative::step` |  |
| 37 | cooperation | `crate::cooperation::step` |  |
| 38 | decide | `decide::step` | idle agents score goals from needs × traits × knowledge and commit |
| 39 | act | `act::step` | carry out the committed activity (eat, sleep, forage, talk, loiter) |
| 40 | animals | `animals::step` | wildlife: graze, flee, hunt, breed |
| 41 | livestock | `crate::livestock::step` | the herd grows (#285) |
| 42 | traps | `crate::traps::step` | snares take game, or a stranger by the leg (#316) |
| 43 | movement | `movement::step` | agents follow their paths, one tile per step cost |
| 44 | paths | `crate::paths::step` | ground walked often wears to a path (#84) |
| 45 | searches | `crate::opening::resolve_pending_searches` | whoever went looking has arrived, or given up |
| 46 | reunions | `crate::opening::reunite` | the lost and the party meeting by sight |
| 47 | life | `life::step` | pairing, births, aging, death |
| 48 | rites | `rites::step` | the dead laid to rest once someone has come to them (C68) |
| 49 | health | `health::step` | wounds, bleeding, infection, illness, ailments (hourly/daily) |
| 50 | feel | `feel::step` | feelings fade; the strong carried as thoughts |
| 51 | conscience | `conscience::step` | a quarrel judged once the other is seen hurt (#568) |
| 52 | childhood | `childhood::step` | watching, playing, coming of age (#296) |
| 53 | fears_children | `crate::fears::children` | a parent's fear taken up by a child (OST-352) |
| 54 | strain | `strain::step` | thoughts, stress, breaks (hourly; observe after flush) |
| 55 | justice | `crate::justice::step` | who is followed, and the evening's judgements (C77) |
| 56 | keepers | `crate::keepers::step` | the keeper of the observances named, and challenged (#297) |
| 57 | heresy | `crate::heresy::step` | those holding the signs apart, brought back or split off (#297) |
| 58 | observances | `crate::observances::step` | the season's observance, kept or let lapse (#297) |
| 59 | shrines | `crate::shrines::step` | a shrine taken as a community's, wearing, lost (#297) |
| 60 | culture | `culture::step` | customs form, spread, are observed, fade |
| 61 | legend | `crate::legend::step` |  |
| 62 | relics | `crate::relics::step` | the revered dead's things kept as relics, and lost (#297) |
| 63 | pilgrimage | `crate::pilgrimage::step` | to the shrine or a relic in hard times (#297) |
| 64 | arms | `arms::step` | spears and armour taken up when strangers threaten |
| 65 | moods | `moods::step` | fey moods taken and passed |
| 66 | creatures | `crate::creatures::step` | dens, migrations, carrion, the Hart |
| 67 | ecology | `crate::ecology::step` | stumps green over, kinds come back over the hills (#486) |
| 68 | underground | `crate::underground::step` | light below, the dark, the burrower |
| 69 | conditions | `crate::conditions::step` | the restless dead, curses (P11) |
| 70 | thin | `crate::thin::step` | the thin place at the portal stone |
| 71 | lore | `crate::lore::step` |  |
| 72 | accounts | `crate::accounts::step` | graves of the colony's dead read by those who came after (#452) |
| 73 | left_sites | `crate::left_sites::step` | the camps left behind weather; who comes on them wonders (C72) |
| 74 | spoil | `spoil::step` | food left lying goes off |
| 75 | cascade | `crate::cascade::step` | flood -> rot -> vermin -> bite -> fester (#319) |
| 76 | realm | `crate::realm::live::step` | the world goes on beyond the valley, once a year |
| 77 | resettle | `crate::resettle::step` | an emptied valley starts its fallow clock (OST-129) |
| 78 | fate | `crate::fate::step` | how each community is faring (#353) |
| 79 | arcs | `crate::arcs::step` | the troubles going on at once, told as one story |
| 80 | flush | `flush::step` | drain events into last_events (chronicle writer pulls from there) |
| 81 | hear_observe | `perceive::hear` | the tick's screams heard through walls by all with ears (OST-462) |
| 82 | culture_observe | `culture::observe` | customs form, spread, are observed, fade |
| 83 | strain_observe | `strain::observe` | thoughts, stress, breaks (hourly; observe after flush) |
| 84 | justice_observe | `crate::justice::observe` | deeds seen, deference given (C77) |
| 85 | feuds_observe | `crate::feuds::observe` | feuds passed on, kept alive, ended (#404) |
| 86 | feel_observe | `feel::observe` | events felt by those they touch |
| 87 | fears_observe | `crate::fears::observe` | a fear of the ice in who saw or survived a fall (OST-350) |
| 88 | beliefs_observe | `beliefs::observe` | talk spreads beliefs, outcomes confirm or shake them |
| 89 | learn_observe | `learn::observe` | watching a technique work teaches it |
| 90 | hardship_observe | `moving::observe` | moving camp, and the end of a community (C60) |
| 91 | storyteller_observe | `crate::storyteller::observe` | untimely deaths feed the next day's tension (OST-112) |
| 92 | tiers_observe | `crate::tiers::observe` | a harder stone first cut (#274) |
| 93 | omens_observe | `crate::omens::observe` | great events read as signs (#297) |
| 94 | faith_observe | `crate::faith::observe` | the deity read aloud, heeded or scoffed at (#297) |
| 95 | fate_observe | `crate::fate::observe` | the dead tallied by cause (#353) |
| 96 | social_observe | `crate::social::observe` | gossip, favours, making up (#295) |
| 97 | nemesis_observe | `crate::nemesis::observe` | a rival who fell (nemesis.rs) |
| 98 | aquifer_observe | `crate::aquifer::observe` | a cut into wet rock lets the water in (#272) |
| 99 | known_observe | `crate::known::observe` | the peoples beyond, as the valley has seen them (#349) |
| 100 | ties_observe | `crate::ties::observe` | a split leaves some torn (#348) |
| 101 | delving_observe | `crate::delving::observe` | the deep reached, a cavern looked into, a breach answered (#405) |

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
