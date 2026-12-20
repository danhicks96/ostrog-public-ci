# Iteration log

## 2026-12-19 — Resting out of the heat (OST-540, #531)

Someone who has felt hot can choose shade when the air is more than
4°C above their upper comfort limit. They use their community's roofed
house sites and mature trees they can see within 12 tiles. They must be
able to reach the resting place. They finish an ordinary eight-minute
harvest and reconsider at the next choice. Other needs can win.

The walk ends in a named CoolingOff pause. The existing standing measure
counts this alongside loitering. Keeping the reason on the activity lets
the person leave early when the air falls below their upper comfort limit,
even on a policy that keeps no active intention. Otherwise it lasts up
to 90 minutes. CoolingOff follows TakingCover in Stay. All earlier IDs
are retained. No Purpose variant or new save field is needed.

Starting with World::opening_world on 82438f00 and the change at
34b39227, step one simulated year (480 hours) per seed, calling
AliveTally::observe_hour after each hour. Read work_share and
standing_share from the final report as percentages of waking hours.

|Seed|Work before|Work after|Standing before|Standing after|
|---|---:|---:|---:|---:|
|1|14.658%|14.533%|41.928%|45.733%|
|2|13.591%|13.159%|41.002%|41.294%|
|3|16.667%|16.667%|37.456%|37.456%|
|4|12.548%|12.548%|42.092%|42.092%|

The largest work loss was 0.433 percentage points. Standing rose 3.805
points on seed 1. The whole year's difference includes later decisions,
so it cannot all be assigned to time spent cooling. Seeds 3 and 4 had
identical final digests, with no sampled residents both holding Hot and
over the threshold. Seeds 1 and 2 diverged. No goldens changed.

## 2026-12-15 — Timed stops after a walk (#465, #459)

The goal still selects the same tile and duration. New walks carry a
reason in the arrival activity, which changes the digest as soon as the
walk starts. Earlier saves can still carry a walk ending in ordinary rest.
Those keep their saved meaning and can finish normally. The two further
reasons for keeping watch and taking cover follow all 18 existing reasons.
No new random choices or golden updates.

A blocked walk uses a different reason in #243. On seed 243 it spends
40 ticks waiting, then returns to idle. The original and changed
digests matched at eight checkpoints when the test copy represented that
wait as the old resting activity. The comparison did not alter the live
world.

## 2026-10-30 — Underground production art slice (#414)
The first underground art pass was reviewed against the previous sheets before changing the
assets. Cave floor now reads as damp earth rather than a second black-rock tile; dark and black
rock carry broad, broken strata; ore families retain their material-specific veins; gem-bearing
rock adds restrained gem-ramp facets without claiming a specific species; and the existing water
palette is used for sparse seepage only where a real neighbouring water tile exists. A transparent
strata-face overlay is used only on exposed natural rock below the surface. No production simulation
behaviour, water classifications, plants, animals or effects were changed; the art-only demo gains
one real gallery water tile for integrated evidence. Evidence:
`docs/reviews/c414-underground-assets-2026-10-30/before.png`, `after.png`, and the integrated
`integrated_after.png` gallery frame. The #519 follow-up guards exposed/buried faces, six-level
peels, water/no-water adjacency and deterministic gallery water in `tools/gd_test.gd`.
Guards: `python tools/art/underground_check.py` (now mandatory in `tools/ci.sh`),
palette/provenance/README checks, Godot 4.6.3 `GD_CHECK 18 scripts, 0 failed` and
`GD_TEST 20 passed, 0 failed`.

Entries for golden changes, re-baselines, and reviews. Newest at the bottom.

## 2026-10-13 — Phase 1 representative scene
Staged scene rendered and reviewed (docs/reviews/2026-10-13-phase1-representative-scene.md).
Art bible written from it. Images kept under docs/reviews/.

## 2026-10-13 — Phase 3 glance review
Integrated-sim footage on seeds 1–3 (docs/reviews/2026-10-13-phase3-glance-review.md).
Findings led to: natural ramps in worldgen (the surface was 10 % reachable before), arrival
provisions and food-aware founding site, hunger-driven searching, sleeping through the night,
hunger slowed during sleep, director weighting toward present busy people, softer night.
Verdict: autonomy gates pass; ambient experience not yet acceptable (empty world) → Phase 4.

## 2026-10-13 — Phase 4 glance review
Work and settlement in: community planner, designations, leases, plans, haul/build/mine/
dig-stairs/sow/harvest/cook, stockpile expansion, conservation ledger. Fixed on the way: a
work order chosen every 40 ticks with no cooldown (thrash), sites placed where nobody could
reach, walls built over standing people, work steps rejecting a worker one level up, plans
ending a tick after their order completed. Review: docs/reviews/2026-10-13-phase4-glance-review.md.

## 2026-10-14 — Phase 5 memory and social
Memories, consolidation, bias, relationships, mood; settlement keeps building after the
house (floors, furniture, workbench, lamps). Review: docs/reviews/2026-10-14-phase5-memory-review.md.

## 2026-10-14 — Phase 6 persistence and viewer
Save prepare/commit split (0.9 ms on the sim thread), immutable loads, ring + autosave,
startup load, bookmarks, settings, procedural sound. Found and fixed: loading opened the
save's chronicle and corrupted it; the first version wrote a temp file on the sim thread
(1 s hitch on the spinning disk). Review: docs/reviews/2026-10-14-phase6-persistence-review.md.

## 2026-10-14 — Phase 7 communities and economy
Community records, per-community planning, roles, arrivals judged by a norm, cohesion and
splits with cause, trade between communities, "Chose" events that show memory-driven
choices in the feed; turned-away wanderers now leave the valley. Review:
docs/reviews/2026-10-14-phase7-society-review.md.

## 2026-10-14 — Phase 8a generations
Genome, inheritance, development, pairing, births, children, aging, death, lineage. A
compressed-lifetime test showed population outrunning food; fields now scale with
population and the gate runs at normal life speed. Review:
docs/reviews/2026-10-14-phase8-generations-review.md.

## 2026-10-14 — Phase 8b culture
Customs with recorded origins, narratives, holders, fading, and hooks; taught-history rows
in the chronicle joined to the real event. Review: docs/reviews/2026-10-14-phase8b-culture-review.md.

## 2026-10-14 — Phase 9a wildlife, hunting, quarrels
Animals with their own rules, hunts that chase a moving target, quarrels. Review:
docs/reviews/2026-10-14-phase9a-wildlife-review.md.

## 2026-10-14 — Phase 9b depth and discovery
Cellar under the house, mine lamps, mushrooms, cave and ore discoveries as community
knowledge, cave-ins with injury, shared knowledge of the community store. Review:
docs/reviews/2026-10-14-phase9b-depth-review.md.

## 2026-10-14 — Phase 10 expeditions
Overworld sites, caravans for trade or scouting, day-step travel with encounters, return or
loss with persistent outcomes; people away are moved whole off the map and come back as
themselves. The wildlife gate fell to 10 survivors when a party of three left an
eight-person founding, so a community now needs ten able adults and keeps seven; the client
founds with twelve. Review: docs/reviews/2026-10-14-phase10-expeditions-review.md.

## 2026-10-14 — Phase 11 history and director
Never-invents audit, history view (eras, record with detail, custom origins), discovery
view, director presence weighting. The footage loop had been easing the camera back to the
opening focus between frames since Phase 3; fixed, and the director re-measured with a new
CLI diagnostic (0/30 empty frames on two seeds). Review:
docs/reviews/2026-10-14-phase11-history-director-review.md.

## 2026-10-14 — Phase 12 hardening (in progress)
Soak, profile and director commands. The first 600-day soaks starved whole settlements at
year ends and spent 20 ms every game-hour in the planner; four economy passes (fields,
hunting, cooking, winter larder, farmland placement, staggered starvation, newcomer rate),
an occupancy set in the planner and an array union-find in navigation (both digest-
identical), item stack merging and a growing store. Packages for Linux and Windows,
README, recovery demonstration, issue 17 fixed. Details: docs/soak/README.md and
docs/reviews/2026-10-14-phase12-hardening-review.md.

## 2026-10-14 — Phase 12: the cellar nobody could enter
Soak v5 and v6 kept piling grain on the fields. The reach trace found every failed haul
was a walk down to the cellar store: the dig left an Up stair over an Up stair, which the
step rule climbed but would not descend, while navigation regions union links undirected,
so `reach()` said yes and A* said no, forever. Vertical links are now symmetric (either
tile asserts the link, both directions), with a gate test. Also: field tiles are no longer
construction sites for hauling, open hauls scale with people, stacks merge on a tile, the
store grows with people, A* budget 4,000 → 12,000.

## 2026-10-15 — Phase 13 life on screen
Look resolver (season, job, journey, age, injury, tool), overlays and second idle frames in
the generators, wall tops redrawn, weather particles, snow cover, seasonal tint, tree sway,
occupied doors. First pass found rain falling in the cellar (fixed: weather only where the
sky is overhead) and green broadleaf trees in snow (tinted; bare canopies still owed).
Review: docs/reviews/2026-10-15-phase13-life-on-screen-review.md.

## 2026-10-15 — Phase 14 materials and workshops
Recipes as data, craft orders through the existing material-delivery path, four workshops
the planner builds and feeds from need, shared tools with quality and wear, clothes that
wear out. Unscripted seed 1 had all four workshops and three tools in store by day 30.
Review: docs/reviews/2026-10-15-phase14-materials-review.md.

## 2026-10-15 — Phase 15 bodies and health
Body model, health system, harm from work and hunts and cave-ins, winter fever, a healer
with poultices and tending orders. The tending gate first failed because the test had put
the poultices inside a house wall; the tracing added for it (`HF_TRACE_TEND`) stays.
Review: docs/reviews/2026-10-15-phase15-health-review.md.

## 2026-10-15 — Phase 16 minds under strain
Thoughts, stress and breaks. First calibration (stress from low mood) gave zero breaks in
forty fed days; stress now builds from hardship directly and eases with calm and good mood,
giving about one break per day and a half among forty people. Grief blocks re-pairing.
Review: docs/reviews/2026-10-15-phase16-strain-review.md.

## 2026-10-17 — Terrain and plant families reachable by the generator (issues #44 #52 #58 #41)
World generation changes for every seed, so digests and every seeded frame change. The
generator now has climate fields, a per-world character drawn from the seed, and eight biomes
that choose the surface ground and plants; lakes fill the valley's lowest ground and deep water
lies only in lake centres. Eight plant kinds, six materials and the goat are appended. Before
and after frames on seeds 1, 7, 10 and 16 in three seasons:
docs/reviews/terrain-reachable-2026-10-17/.

## 2026-10-22 — The day's temperature curve the right way up (#256, C71)
Every digest changes: `systems/weather.rs` had the diurnal term's sign reversed, so the warmest
hour was 02:24 and the coldest 14:24, and in winter people took frostbite at work in the
afternoon while nights on the ground were the mildest hours. Now the afternoon is the warmest
and the hour before dawn the coldest. Soak tables and goldens from before this are of the old
curve; `ostrog weather --seed 7 --days 1` shows the new one.


## 2026-10-22 — Portable float maths: one digest on Linux and Windows (#234, fix/234)
Every digest after tick 0 changes, on both platforms: the sim's `exp`, `ln`, `powf`, `sin`,
`cos` and `atan2` now come from the `libm` crate (`fmath::Det`) instead of the platform's C
library, whose last bits differ between glibc and MSVC. Digests, goldens and soak tables quoted
before this are of the platform maths (and the Linux and Windows values of them differ); from
this commit the two platforms agree (`run --opening --seed 3 --days 3`: `c6e78cbb...`).

## 2026-10-30 — Production shoreline asset pass

The water generator now has broad broken current bands, moving surface glints, and a lower-
contrast deep-water treatment. The simulation contract is unchanged: shallow/deep selection
still comes from the tile state, and the art does not imply unsupported water-quality facts.
Review: `docs/reviews/production-shoreline-2026-10-30/`.

## 2026-10-31 — Limited wild-flora communities (#486, first slice)

Every seed's world generation, initial digest and subsequent simulation can change: each world
now records eight distinct kinds drawn from the 22 wild additions of #286, rather than allowing
the whole catalogue. Core, crop and cave flora are not bag-drawn. Existing habitat filters and
plant assets are unchanged; climate-eligible low-flora density is redistributed among drawn
kinds, with exact full-catalogue site controls over eight seeds. Placement, kind selection and
cosmetic variation use independent streams so the draw cannot shift site occupancy.
`ostrog describe` and the setup preview name both drawn and undrawn kinds from the actual
record; legacy worlds report an unrecorded draw rather than a seed-derived invention. Focused
flora/biome guards pass; full Rust/Godot validation and viewer review are left to box-ci and a
subsequent running-viewer pass; no visual golden review is claimed here.
## 2026-10-30 — Rare hillside cave mouths (#482, PR #501)

World-generation digests and downstream seeded frames change where a hillside mouth is cut. The
review hardening narrows eligible destinations to orthogonally connected cave rooms of at least
eight floors, preserves natural-ramp approaches, and keeps the actual stratum's material in cut
ramps and sills; these corrections can change which mouths survive and their tiles. The 2026-10-31
follow-up keeps the hillside face as a virtual search node but starts the cut on a downward ramp
one level below it, so the existing surface rock remains as the brow instead of adding a new
hilltop. Preserving the original search also retains valid shallow-cave routes. Mouth tiles and
downstream digests change again while surface relief and biome ground stay unchanged. The original
screenshots under `docs/reviews/482-cave-mouths/` were captured at a28d5e31 before this review
hardening. Matched pre-fix d5e7f616 / fixed 0052a2c9 noon frames, two corrected mouths and their
real cave destinations are reviewed in `docs/reviews/482-cave-mouths/post-hardening-0052a2c9/`.
## 2026-10-30 — Production terrain-edge flora and wildlife slice (#414)
The first production art slice after the renderer review: authored procedural plants now have
stronger canopy depth, shrub identity, layered reeds, living alien fungus/bone details, and a
reserved seasonal alien-bloom asset family (not currently spawned or reachable in play).
Familiar animals gain readable species markings while preserving their existing animation-sheet
contract. Before/after contact sheets and the focused asset guard are in
`docs/reviews/c414-terrain-vegetation-2026-10-30/`.

## 2026-10-31 — Dimensional core dispositions and bounded surface traits (#488)

New-game social, work, wandering and hauling weights now use continuous core dispositions and
relevant acute state, so post-arrival digests and downstream presentation are expected to change.
No new random-stream draws or enum variants were added. Old saves without profiles retain their
legacy binary-trait weights. The deterministic scenario guards are in `tests/dispositions.rs`;
box-ci and integrated review must establish the new behavior and performance evidence.

## 2026-10-30 — Habitat-backed cave fauna (#493, PR #495)

Opening-world generation and subsequent digests change: cavern bat roosts now scale with pools
and deep habitat, the crawler selects the deepest eligible deep cavern, and the burrower prefers
an underworld cavern. Dry cavern floors are enumerated before seeded selection rather than found
by 40 random samples, guaranteeing the requested cavern population whenever eligible floor exists;
a flooded cavern has no bats or crawler and the burrower uses its rock fallback.

## 2026-11-01 — Arrival survival relief no longer erases the shock (#501)

Opening and downstream simulation digests change: the base arrival-thought weight moves from -0.35
to -0.55 so the intended 1.5x survival urgency can improve health without making the first day's
mood net positive. Temperament shaping, shock duration and survival urgency are unchanged; the
`qa_1026` arrival guard's expectations were not changed.

## 2026-11-10 — Middle-strata sub-bands (#267, WP-05 5.6)

World generation and every downstream digest change: the middle stratum generates one or two
interior breaks per valley (a valley-wide count) and splits into sub-bands alternating the
column's two hard rocks, shallow band unchanged (marble patch included). The rock below the
first break is no longer one material to the deep, so tin and silver vein acceptance (keyed on
granite/slate tiles) shifts with the banding. Old saves load unchanged (`bands` is
serde-default empty and reads as one middle rock). No materials or enums were added; the
aquifer and well rules key on the stratum breaks, which keep their meanings.

## 2026-11-10 — One temperature, lapsed by height (#268, WP-05 5.6)

Simulation digests change: temperature reads are per-position now — the valley reading
minus 1.5 °C per level above the founding site's ground, warmer per level dug below it.
A field on a height frosts on a night the valley floor survives; a high tarn freezes
earlier; a dug cellar reads warmer than the winter surface. The block facts' flat 10 °C
underground display is replaced by the same rule (the rain/snow sky call, snowmelt,
evaporation, spell leans and narration stay valley-wide).

## 2026-11-10 — Loose rock on steep bare ground (#289, WP-05 5.5)

World generation and every downstream digest change: columns whose steepest step to
a neighbour is two levels or more, with a bare cover (soil, grass, sand), lie as
gravel or scree by a seeded patch noise — scree on the steepest faces. No new
materials, enums or saved state; flora placement and the founding site selection run
after the pass and can shift with it. The weather ground overlay (mud and lying
snow, doc items 2+3) is the next #289 PR.

## 2026-11-10 — The weather ground overlay, sim-side (#289, WP-05 5.5)

Simulation digests change: `cover.rs` derives the ground's weather wear from the
saved weather alone, mirroring the client's long-standing looks — frozen soil
below -1 °C, wet soil in rain, snow lying on exposed covers in a cold winter.
Fire spreads no more across ground the watcher sees under snow, and block facts
name the snow, the frost and the wet where the look exists. No rendering change
(the client drew these looks already), no new materials or saved fields.
Movement costs for snow and mud are deliberately not in this slice (the maintainer's open
question in docs/design-grounds.md).

## 2026-11-16 — Industry weighs on standing about (#906, #907, alive audit draft B4b/B4c)

Simulation digests change: `systems::decide::choose` gained a `temperament(&Goal)` term
(#906), multiplied into every option's score and named by the Why? lens exactly like
`spirits`; it returns 1.0 for every goal except `Goal::Loiter` (#907), where it now
returns `Agent::loiter_weight()` — `0.5 + 1.0*(1 - industry)` from the core disposition
profile, or a legacy `0.6`/`1.2`/`1.0` from `Trait::Industrious`/`Easygoing`/neither. A
person at the core profile's default industry (0.5) or with no relevant legacy trait is
unaffected (the factor is 1.0); anyone with industry away from 0.5 now loiters more or
less. No new saved state.

## 2026-11-16 — Industry weighs on taking up work (#906, #908, alive audit draft B4b/B4d)

Simulation digests change: `systems::decide::choose` gained a `temperament(&Goal)` term
(#906), multiplied into every option's score and named by the Why? lens exactly like
`spirits`; it returns 1.0 for every goal except `Goal::Work`, where it now returns
`Agent::work_weight()`. That weight itself widened from `0.7 + 0.6*industry` (0.7-1.3) to
`0.4 + 1.5*industry` (0.4-1.9) from the core disposition profile, with the legacy
`Trait::Industrious`/`Easygoing` fallback widened from 1.3/0.8 to 1.6/0.6 to match (#908).
A person at the core profile's default industry (0.5) is unaffected (0.4+1.5*0.5=1.15 vs
the old 0.7+0.6*0.5=1.0 — see below); anyone away from 0.5, or with the legacy trait, now
takes up or avoids open work more than before. No new saved state.

Note: 0.5 industry is no longer exactly weight 1.0 under the new formula (it is 1.15); this
was accepted as part of widening the range rather than held fixed, since the issue's own
proposed constants (`0.4 + 1.5*industry`) do not pass through 1.0 at the profile's default.

## 2026-11-16 — Order weighs a haul or a cook order (#906, #1761, alive audit draft B4b/B4e)

Simulation digests change: `systems/decide::choose`'s `temperament` closure (#906) now reads
`Agent::order_weight()` (`0.8 + 0.4 × order`, 1.0 for a legacy person) for `Goal::Work(did)`
when the designation is a haul or a cook order, instead of always 1.0. Every other designation
kind, and every other goal, is unaffected. `haul_fit`'s own `0.3 × order` term (added directly
to the haul score, unrelated to `temperament`) is untouched, so a very orderly person's pull
toward hauling is now stronger than before (the two terms stack); a cook order now carries any
pull from order at all, where before it carried none.

## 2026-11-16 — Cheerfulness weighs talk (#906, #1760, alive audit draft B4b/B4c)

Simulation digests change: `systems/decide::choose`'s `temperament` closure (#906) now reads
`Agent::cheer_weight()` (`0.85 + 0.3 × cheerfulness`, 1.0 for a legacy person) for
`Goal::Talk(..)`, instead of always 1.0. Every other goal is unaffected. A
cheerful person is somewhat more likely to be the one who stops for a word; a glum one
somewhat less.

## 2026-11-16 — Independence weighs hearth-sitting and wandering (#906, #1759, alive audit draft B4b)

Simulation digests change: `systems/decide::choose`'s `temperament` closure (#906) now reads
`Agent::independence()` (current, mood-shifted `independence`, or 0.5 for a legacy person) for
two leisure goals: `Goal::Gather(_)` (sitting at the hearth) gets `1.2 − 0.4 × independence()`,
`Goal::Wander(_)` gets `0.8 + 0.4 × independence()`. Every other goal, including every
survival goal, is unaffected. A self-reliant person is somewhat less likely to sit at the
hearth and somewhat more likely to wander off alone; a communal one the reverse.

## 2026-11-16 — Industry weighs stocking the store (#906, #1758, alive audit draft B4b)

Simulation digests change: `systems::decide::choose`'s `temperament` closure now reads
`Agent::stock_weight()` (`0.6 + 0.8 * industry`, 1.0 for a legacy person) for
`Goal::Stock(_)`, instead of always 1.0. An industrious person is now somewhat more
likely to go gather for the store, and an idle person somewhat less, when the store
runs short; every other goal is unaffected.

## 2026-11-16 — The retired `place_affect` key no longer appears in a save (#1268)

Every world's digest moves once: `Knowledge::place_affect` is now
`#[serde(default, skip_serializing)]`, so the encoded snapshot no longer carries
this key (it was already written and read by nothing; place feeling has lived
in `memory::place_multiplier` for some time). An old save with a non-empty
`place_affect` still loads; re-saving it drops the key. No other behaviour
changes.

## 2026-11-15 — A wild creature's death is Major only when a person saw it (#809, D98)

Simulation digest changes: `systems/life.rs::die_at` no longer pushes every `Died`
event at `Severity::Major`. A person's or a kept (herd) animal's death stays Major;
an unowned wild creature's is Minor when a person saw it (the same sight rule
`accounts::witnessed` uses: awake, grown, same level, within `WITNESS_WITHIN`
tiles, in line of sight) and Trace otherwise. Because `deity.rs::step` resets
`deity_watch.last_major` from any Major event, a valley whose wildlife dies
unseen (a cave of bats, for instance) now reads as quiet to the deity sooner
than before, and may act on a quiet valley earlier than it would have.
Chronicle, feed and toast content for wild deaths is unchanged in kind, only in
how often they reach Major severity. No new fields, materials or saved state.

## 2026-11-15 — A new person's name never matches one already in the valley (#862, D99)

Simulation digest changes: `names::person_name`'s draws for a birth, an arrival or a
joiner (`World::spawn_agent`, `World::give_birth`) are now rerolled, deterministically
from the same seed and id, when the plain roll matches a name already held by anyone
in `w.agents`, living or dead — up to 64 tries, keeping the last roll if it never
clears. Every person born or arriving after the first collision in a valley's history
can get a different name than before this change. A name a departed band took with it
is not checked against (the agent record is removed outright, so nothing of it
remains to collide with).

## 2026-11-15 — Cold lifts roofing's priority, not only a homeless dusk (#859)

Simulation digest changes: `decide.rs`'s designation-scoring loop now gives
`BuildRoof` its own 1.6x lift, triggered by `roofless` (as before) **or** by
`a.needs.warmth < 0.5` — the same threshold `freezing` already checks. Before
this, a hard cold did nothing to a roof order's score once everyone already
knew of a bed, so roofs could sit untaken for hundreds of days while other
work won out; now a cold worker weighs an open roof order well above equally
fit, equally distant work. Every other build kind's weighting (`roofless`
only) is unchanged.

## 2026-11-15 — A valley hamlet founds on arrival, not on departure (#1322)

Simulation digests change for any save where a community leaves the valley: the realm site a
departure founds is no longer created at the moment of the choice, with the full headcount
that set out, but on the first leaver who actually steps off the map, starting at population 1
and growing by 1 with each later arrival. A departure nobody survives founds nothing at all
(previously it founded a hamlet at population 0, which the realm's own yearly step would then
end as starved). The region and name are still drawn at the choice (so the departure line can
say where), carried on the new `Agent.bound_for` field and each leaver, and reused unchanged
when the site is actually founded. A people's later valley hamlet is narrated as a plain
founding, not "made their first home" (that wording is now kept for a people's actual first
site).

## 2026-11-16 #1020: set fittings keep their quality

`Structure` gains `quality` (0.5 for raw-built kinds and old saves). Nothing reads it yet, so
behaviour is unchanged, but the new encoded key moves every digest once.


## 2026-12-04 — Wants a person holds (OST-324, 326, 327, 328)

Simulation digests change: `Agent` gains a saved `aims` field (new encoded key, so every digest
moves once), and a daily `aims` stage after `projects` now records `AimTaken` events (a want for a
bed after two nights on the ground, and the RNG-gated `GetEven`, `Win` and `MakeFine` wants drawn
from their own `AIMS` stream). No other system reads wants yet, so nothing else people do changes.

## 2026-12-07 — Muddy feet dirty the floor (OST-318, #494)

Simulation digests change once someone steps on mud: `Agent` gains a saved `mud_on_feet` and the
world a saved `floor_dirt` (both left out of the save while empty or zero, so a world nobody has
walked mud through encodes as before). Dirt is laid only on the ground floor of a built, roofed
house. It lowers that house's impressiveness, which the choice between equally near beds reads
(OST-319), so once floors are dirty, bed choice can change. `tools/ci_digests.py` before (main at
`c5ea682`, with OST-312 and OST-315) and after (this branch merged with that main):

| run | before | after |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `e1727e0a57a68f63ca90dae70d238d8f3d7c72119790dec017df5cfbd9285e5b` | `41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb` |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `cce2b2bf64c10e896ffac6683ef8e307d2cd91dff40515a7e9eac72dd1b1bd8b` | `f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89` |

By day 3 no house on either seed is roofed, so no floor is dirty; two people on seed 3 and one on
seed 7 have mud on their feet. Clearing every `mud_on_feet` at day 3 gives back the "before"
digest on both seeds, so by day 3 the new key is the whole difference and what people do is
unchanged.

## 2026-12-07 — Where the ice gave way (OST-606, #158)

A drowning through the ice now pushes the appended `EventKind::WentThroughIce` (at the water tile)
before the `Died` row. Nothing reads it yet, but it takes an event id, so after the first drowning
through the ice every later event id is one higher than before, and the rolls seeded by an event
id (learning by watching, `systems/learn.rs`) come out differently: a long run diverges from the
old one from that first drowning on. `tools/ci_digests.py`
gives the same four digests on main and on this branch: at `c5ea682` seed 3 day 3
`e1727e0a57a68f63ca90dae70d238d8f3d7c72119790dec017df5cfbd9285e5b` and seed 7 day 3
`cce2b2bf64c10e896ffac6683ef8e307d2cd91dff40515a7e9eac72dd1b1bd8b`, and with OST-318 merged
(`efdadbf`) seed 3 day 3 `41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb` and
seed 7 day 3 `f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89`; tick-0 as before:
nobody goes through the ice in the first three days, so the new row does not appear.

## 2026-12-07 — A meal at the table is felt (OST-313, #489)

`Ate` now says whether the meal was at a table and whether the eater was starving, and
`strain::observe` gives `AteAtTable` or `AteWithoutTable` where the community has a table. The
watch-rotation test now counts only nights with a choice of watcher (FIXLOG). `tools/ci_digests.py`
on this branch, merged with main at `db7e233`, gives main's digests: seed 3 day 3
`41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb`, seed 7 day 3
`f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89`, tick 0 unchanged. No
community finishes a table in the first three days.

## 2026-12-07 — A fear of the ice from a drowning seen (OST-350, #104)

`Agent` gains a saved `fears` field, not written while empty, and a `fears_observe` stage after
`feel_observe` reads `WentThroughIce`. `tools/ci_digests.py` on this branch gives the same day-3
digests as main: at `c5ea682` seed 3 `e1727e0a57a68f63ca90dae70d238d8f3d7c72119790dec017df5cfbd9285e5b`, seed 7
`cce2b2bf64c10e896ffac6683ef8e307d2cd91dff40515a7e9eac72dd1b1bd8b`, and with OST-318 and OST-606 merged seed 3
`41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb`, seed 7
`f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89`: nobody goes through the ice
in three days, and an empty `fears` adds no key. Tick 0 here is seed 3 `eb46de5b…f183`, seed 7
`81374043…cee5`; main's were not rebuilt, but day 3 matching means the agents encode as before. After the first fall seen, each first fear records a `CameToFear` row, which takes an event
id, so later ids (and rolls seeded by them) shift. Nothing reads a fear yet (OST-351).

## 2026-12-07 — Clothes left to a partner or child (OST-383)

Simulation digests change from the first death where a partner or child inherits storied clothes:
the set is saved with `keepsake_of`, and the heir swaps into it when beside it at the daily clothes
step. In rags the heir takes another set first, and that one from a distance only when there is no
other. Others may take it as before. No new saved field and no new random draw.

## 2026-12-07 — Those who saw the ice give way learn it (OST-448, #155)

`systems/learn.rs::observe` now reads `WentThroughIce`: the grown, awake people in sight within
8 tiles of the one who fell (the same `mind::perception::witnesses` rule as a death's witnesses)
each get a `Cold` observation and a `Cold`/`Death` lesson at the water tile, tied to the event.
Nobody goes through the ice in the first three days, so `tools/ci_digests.py` gives main's four
digests at `db7e233`: seed 3 tick 0 `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183`,
seed 3 day 3 `41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb`, seed 7 tick 0
`8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5`, seed 7 day 3
`f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89`. A longer run moves only after
someone has watched a drowning through the ice, since lessons are saved personal state. Nothing
reads the lesson yet (OST-449 will), so what people do is unchanged.

## 2026-12-07 — A night's room is felt (OST-317, #493)

After a night in a bed in a house, a cramped room gives `SleptCramped` and a fine one
`SleptInAFineRoom` (cut-offs in D105, from `examples/sleep_room_census.rs`). These thoughts move
mood, so a long run diverges from main once people sleep in houses. `tools/ci_digests.py` on main
at `c5ea682` and on this branch gives the same four digests (seed 3 day 3
`e1727e0a57a68f63ca90dae70d238d8f3d7c72119790dec017df5cfbd9285e5b`, seed 7 day 3
`cce2b2bf64c10e896ffac6683ef8e307d2cd91dff40515a7e9eac72dd1b1bd8b`): nobody sleeps in a finished
house in the first three days. With OST-318 merged (`efdadbf`) they are main's (seed 3 day 3
`41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb`, seed 7 day 3
`f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89`) for the same reason.

The fine-room cut-off is now 0.2 (D105, from the 600-day census with floor dirt). Merged with
main at `459afef` the digests are still main's: seed 3 tick 0 `eb46de5b…f183`, day 3
`41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb`; seed 7 tick 0 `81374043…cee5`,
day 3 `f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89`.

## 2026-12-08 — A scream next door is heard (OST-462, #178)

A hearing pass, `perceive::hear` at the new stage `hear_observe` right after `flush`, hears the
tick's loud sounds for every living person, awake or asleep, humans included (D110). The first
sound is the scream: a person's `Wounded` event (not frostbite) or a sudden `Died`. A scream
carries 16 tiles in the open; each solid tile on the line to the ear costs 6, and keen hearing
adds its radius (D111). What is heard is a `Noise` observation at the source tile with the
event's id, the first input OST-463 to OST-465 read. The per-tick `World::sounds` buffer is empty
between ticks and not saved. `tools/ci_digests.py`: tick 0 is main's (seed 3
`eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183`, seed 7
`8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5`); day 3 moves, seed 3
`0b3fea029c98500d2ba385e914372ffd6848f7d79b4ffc08885fc2a9266870c7`, seed 7
`82e49bc34faf4021c29992157e3b1b3ebd17d39c6c7c381de1423fc72c4c8633` (main: `41e097a6…`,
`f1c9a018…`). The same at `--threads 1` and `--threads 8`. The move is the new observations alone:
run with and without the stage, the worlds' digests with every observation cleared are equal and
the event counts match (seed 3: one `Noise` in one person; seed 7: 20 in 9 people). Nothing reads
`Noise` yet, so what people do is unchanged until OST-463 to OST-465.

## 2026-12-07 — Same-kind thoughts stack with limits (OST-209)

Simulation digests change for any world where thoughts repeat: quarrels, grief and seen deaths
now hold a limited number of copies and weigh the further ones less (quarrels person by person
and then across people), ghost sightings and seen breakdowns now stack, and a quarrel thought
saves who it was with (the existing `about` field).
Save format is unchanged. An older save holding more copies reads them with the same falloff and
trims them at the next add of that kind. `tools/ci_digests.py` before (main at `8d202e2`) and after (this branch merged with that main):

| run | before | after |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb` | `a4e4a66dc9623311f9a9773fc45c6b5f76aa021c9f1275694b5950e26b035a51` |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89` | `3f888958d9f4fb547aa5a0535399c30eabd9087614341327d45dd7f800951833` |

## 2026-12-08 — A scream wakes the house, and a parent goes to a child's cry (OST-463, #180; OST-464, #181)

The hearing pass (OST-462) now has a reaction step, `perceive::react`, run on the tick's heard
screams. A sleeper wakes when the scream comes to them at a heard strength of at least their sleep
depth: any scream they hear for one with the existing light-sleeper trait (0.05), 0.25 for anyone
else (12 tiles in the open, 6 behind one wall). They get up as from any sleep (`act::rise`, the old
end-of-sleep block made a function) and choose again; at night most lie down again. One awake, or
woken by it, who hears someone of their own cry out (their child, partner, parent, brother or
sister, or anyone liked above 0.6) keeps the cry ten minutes with a pull of bond x warmth x
loudness; `decide` breaks off what they are at (not sleep or urgent work) and weighs the new
`Goal::Answer` at 4 x pull: a walk to where the cry came from. D117 (proposed). By scenario
(OST-837's measure), 14 of 16 parents asleep 3 to 9 tiles from a child wounded at night wake and go
toward the child (0 of 16 before); the two who do not are nights 7 and 9 tiles off behind a wall,
where the scream comes at 0.24 and 0.06, under the 0.25 that wakes all but light sleepers.
Merged with main `ec2837f`, `tools/ci_digests.py` gives main's digests at `--threads 1` and
`--threads 8` alike (seed 3 tick 0 `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183`,
day 3 `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8`; seed 7 tick 0
`8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5`, day 3
`b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0`): in the first three days of
seeds 3 and 7 no scream wakes anyone and no one hears one of their own cry out, and an empty
`heard_cry` is not written, so nothing in the snapshot moves. Soak, seeds 1-4, 200 days,
`--opening`, against main `0080efc`: rest-related breaks (`broke_rest`) 23/84/22/5 against
29/120/4/78, 134 against 231 in all; all breaks 1111 against 1420. A woken sleeper is not a
witness to what woke them in the same tick (`perception::witnesses`).

## 2026-12-08 — A body left lying is smelled; the hungry smell supper (OST-466, OST-467)

Ordinary smell (D110) on each person's striped look, as D116 sets it: a body waiting for its
rite smells once it has lain half an hour (before the rite calls anyone) and reaches 8 tiles, a meal on the ground reaches 4, each
solid tile on the line costs 1, keen smell adds, same level only. Whoever smells a body has the
appended `Stench` thought (-0.1, a quarter day) from that death, refreshed while it lasts, never
stacked and with no observation written. A hungry looker (fullness below 0.5) notes a meal its
smell reaches, as if seen. The rite pass is unchanged. `tools/ci_digests.py` digests are main's at
`0080efc` (the hearing pass): day 3 seed 3
`0b3fea029c98500d2ba385e914372ffd6848f7d79b4ffc08885fc2a9266870c7`, seed 7
`82e49bc34faf4021c29992157e3b1b3ebd17d39c6c7c381de1423fc72c4c8633`, the same at `--threads 1` and
`--threads 8`. Tick 0 is world generation, which this does not touch. In the first three days no
smell changes what anyone thinks or knows: no body lies half an hour within reach of a looker, and no
hungry looker smells a meal it does not also see. A longer run moves once one does, since
thoughts and beliefs are saved. After the review moved the smell's start to half an hour, the
day-3 digests for seeds 3 and 7 are unchanged.

## 2026-12-08 — Who goes back onto the ice after seeing someone drown (OST-348, #523)

The alive report gains the ice keys (`ice_deaths`, `ice_witnesses`, `ice_witness_return`,
`ice_witness_before`, `ice_fish`), and `soak --alive` now feeds every event of the tick to the
tally. Both only read the world, so `tools/ci_digests.py` on this branch, merged with main at
`459afef`, gives main's four digests: seed 3 tick 0
`eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183`, day 3
`41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb`; seed 7 tick 0
`8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5`, day 3
`f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89`.

## 2026-12-08 — Fear of the ice holds back ice fishing, unless starving (OST-351, #120)

`choose` gains a named `fear` term (`fears::lean`, D107): an ice-fishing order weighs
`1 - 0.7 * fear of the ice`, never under 0.3, and 1 for the starving with stores under a day,
who may now weigh a Fish order past the work gate. `fish::is_ice` is the one ice test.
`tools/ci_digests.py` on this branch (based on OST-350 at `28340a3`) gives main's digests:
seed 3 day 3 `41e097a6f746b54e2824ce0700705fdc88058c7b210266d45681b0791d8bf9cb`, seed 7 day 3
`f1c9a0184d6f2282a50b146ab2bab186cbc3046f01f2f9cc7405a8e6d56f4f89`; tick 0 seed 3
`eb46de5b…f183`, seed 7 `81374043…cee5`, as on OST-350. Nobody fears the ice in the first three
days, and nobody is starving with stores under a day, so no choice changes.
Checked again against main at `e2ed728` (after merging OST-466/467 smell), with
`tools/ci_digests.py` through `simq/run.sh`: the branch and main both give seed 3 day 3
`72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8`, seed 7 day 3
`b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0`; tick 0 seed 3
`eb46de5b…f183`, seed 7 `81374043…cee5`. The 2026-12-09 rework of the share test's scene (FIXLOG)
changes only the test.

## 2026-12-08 — A fear is told to the trusted and taken up by a child (OST-352, #123)

Fears now pass person to person (D120). In talk, a person tells the strongest thing they fear at
0.5 or more to a listener who trusts them to 0.65 (`telling::trust`), and it is taken up at 0.45
x their strength x trust. A stranger, one at feud, or one the teller thinks ill of is not told.
Each evening a child past infancy within 8 tiles of a parent comes to fear what the parent fears,
0.05 an evening up to 0.6 x the parent's. A passed fear names its passer in the appended,
serde-defaulted `Fear::from` and points at the harm the passer feared. The new stage is
`fears_children`, after `childhood`.

The rule change does not move the digests. `tools/ci_digests.py` on this branch merged with main
at `0a259ef` gives main's four digests, and `--threads 1` gives the same day-3 digests:

| run | main `0a259ef` | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8` | unchanged |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | unchanged |

Before the merge, on main at `f61c2f9`, day 3 was seed 3
`0b3fea029c98500d2ba385e914372ffd6848f7d79b4ffc08885fc2a9266870c7` and seed 7
`82e49bc34faf4021c29992157e3b1b3ebd17d39c6c7c381de1423fc72c4c8633` on both. The digests are the
same because no fear is passed in the first three days, and an empty `from` is not saved. Tick 0
is world generation, which this does not touch. A longer run moves once someone fears the ice and
talks with a friend or spends an evening with their child.

## 2026-12-10 — A town beaten three times in a year sets its grudge aside (OST-119, #36)

A place beyond the valley whose hosts the valley routed or drove off three times within a year
(20 days) now sets its grudge aside (D121). Its grudge goes to 0, and for 40 days it neither
rises nor sends a host. The record says so once, as the Major `GrudgeSetAside`: "Nis has had
enough of the valley's spears, for now." Hungry bands still come. Before this, seed 8's Nis sent
26 hosts in 290 days, all but one routed, because each defeat refilled the grudge for the next.

The rule change does not move the digests. `tools/ci_digests.py` gives the same four on main at
`8c5ca51` and on this branch:

| run | main `8c5ca51` | this branch |
## 2026-12-10 — A dirty floor is swept (OST-820, #279)

People now sweep. When a house of their community has floor dirt above 0.4 (OST-318: mud walked
in), someone with time to spare may take it upon themselves to sweep it, the orderly most
readily. Sweeping is half an hour at the house's heart and takes 0.5 off the floor's dirt.

The digests do not move. `tools/ci_digests.py` on main at `8c82f42` and on this branch gives the
same four digests:

| run | main `8c82f42` | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8` | unchanged |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | unchanged |

No host is sent in the first three days, and the new `Site` fields are not saved while empty
or 0. Tick 0 is world generation, which this does not touch. A longer run's saved state moves
once a host is routed or driven off (its tick is kept in `beaten`), and what happens moves once
a place has had three hosts beaten in a year.

## 2026-12-10 — Dangerous heat is noticed as heat (OST-472, #190)

A person out in heat above their people's comfort (outdoors, above ground, awake: the same terms
as the comfort and rest loss and the `Hot` thought) now also records a direct `Heat` observation
at their tile, at strength (degrees over comfort, halved under a tree's shade) / 10, at most 1.
`Learning::observe` refreshes the entry while the reading holds and adds a delta only when it
changes by 0.05 or more. No decision reads the cue yet (a person's experience view lists it as
"heat"); it is the first link toward the desert-heat scenario in
`docs/design-minds-observation.md` section 7.

The digests do not move. `tools/ci_digests.py` gives the same four on main `8c5ca51` and on this
branch:
## 2026-12-10 — A solitary person goes off alone when something weighs on them (OST-523, #230)

"To be alone a while" is no longer one of the reasons the plain 1-in-120 roll draws for a lone
trip. A grown `Solitary` person now has a daily weight, their stress plus 0.3 for a quarrel held,
0.4 for a loss held and 0.3 for a breakdown in the last five days. Above 0.4 they go with chance
0.04 x (weight - 0.4) a day, from a sub-stream of the roll's own, so the roll's draws for everyone
else are where they were. They go to the nearest peopled place they know of (`Site.days`, ties by
id) for 4 + 4 x weight days, and the departure says why: "to be alone a while, after Halowick
died", "..., after quarrelling with Torwen", "..., after breaking down" or "..., worn down".
Someone at ease never goes this way. In a seed 1 opening, someone "set out alone for
Sliabria, to be alone a while, after quarrelling with Ulnor".

The digests do not move: nothing here runs before 15 days after the arrival. `tools/ci_digests.py`
gives the same four on main `8c5ca51` and on this branch:
## 2026-12-11 — Temperament sets where mood rests (OST-206, #245)

Mood gains a fifth term, `0.3 x (core cheerfulness - 0.5)`, so a cheerful person rests up to 0.15
above a neutral one and a downcast person up to 0.15 below. It reads the core profile only, and
is 0 for a person with no profile (legacy saves). The alive report gains `mood_term_temperament`.

Mood is saved, so the day-3 digests move; tick 0 is world generation, which this does not touch.
`tools/ci_digests.py` on main at `8c5ca51` and on this branch merged with it:
## 2026-12-11 — How far along a want is (OST-335, #511)

`aims::progress` reads world state per want kind and takes the want (`&Aim`). Its only reader is
the daily `aims` stage, which closes a want as met at 1. The change is when a want for making
something fine in crafting ends: it is now met by a storied piece made since the want was taken
up at quality 0.85 or more, not by the skill level reaching 12, so most now run out instead. A
bed is met as before (or by an owned, finished sleeping place, which nothing sets yet), and the
other readings stay below 1 until the want's end. Nothing else reads wants, so only `AimTaken`
lines and the wants' end states change.

`tools/ci_digests.py` gives main's four digests (main `8c5ca51`, this branch merged with it):
## 2026-12-10 — A custom passes to those who hear it told at the hearth (OST-536, #527)

Customs no longer pass to every member who knows two people. After the tales each evening, a
holder sitting at the hearth tells the custom the fewest of those sitting hold, and each listener 8
or older who thinks well enough of the teller (opinion 0.2 or more) takes it up; the others are
recorded as having heard it and are not told it again for a year (D126). A newcomer who never sits
at the hearth with someone they trust takes up nothing. A new custom still goes to every member
when it forms until OST-171.

The change moves one of the four digests. `tools/ci_digests.py` on main at `8c5ca51` and on this
branch:

| run | main `8c5ca51` | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8` | unchanged |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | unchanged |

The digest covers every person's observations, so this means nobody in the opening three days
stands out in heat over their comfort. A run into summer moves once someone does.
## 2026-12-10 — A lean-to is struck once its owner has had a bed three days (OST-601, #119)

Once a day at 07:41 `building::step` looks over finished lean-tos. One whose owner owns a finished
bed is struck three days after that was first seen, and a log and a hide are left on its tile; one
within 12 tiles of a camp its community left stands with the camp (D41). No structure is given an
owner in play yet (OST-359 will carry a builder's ownership onto their lean-to), so no run changes
until then, and `World::spare_lean_tos` is not saved while it is empty. `tools/ci_digests.py` on
this branch gives main's four digests at `8c5ca51`: seed 3 tick 0
`eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183`, day 3
`72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8`; seed 7 tick 0
`8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5`, day 3
`b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0`.
| seed 3 day 3 | `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8` | `e63226002b5caf514569b534a6b9949069bb13baa258dc4ccdd44b0ef4a899cf` |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | `64dfb270c84959ede56917f2dad95bf2ba807786c0911d19aee2103a4265e45b` |
## 2026-12-10 — A fed parent carries a meal to a starving child (OST-379, #265)

An adult who has eaten (hunger 0.6 or more) now takes food to kin, or to a friend not across a
feud, who is going hungry (under 0.3) and awake within 30 tiles: the most nourishing food they carry,
else the nearest food ready to eat they know of on the ground within 20 tiles, the stores
included (D124). One is handed over; the one fed
thinks 0.15 better of the giver and owes them. `GaveFood` is Notable once a pair a day. The
sharing census counts the gifts: over 120 days, 22 on seed 5 (Steady) and 54 on seed 6 (Relentless).
Starving person-hours do not fall (seed 5: 94 on main, 98 here; seed 6: 90 and 99), because on
both builds about 9 in 10 of them are spent with food already in hand.

Seed 7's day-3 digest moves and seed 3's does not: in the first three days (Steady) the sharing
census counts 2 gifts on seed 7 and none on seed 3, and weighing a gift that is not made changes
nothing (no rng is drawn). Tick 0 is world generation, which this does not touch.
`tools/ci_digests.py` on main `8c5ca51` and on this branch:

| run | main `8c5ca51` | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8` | unchanged |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | `accff0261a7f7ae2f27f2341c5b1774b82d97920f954463aadd94d0b1e109966` |

On top of merge train A (#1077), whose seed 3 day 3 is `c6e94ad34197c69b85eef0baf3a95f3abda97c9dd543a451071b94ec45350179`
and seed 7 day 3 `bf980ab9eae562f14a2200d39b80afb37c6c3a1b15e805fb289e8d8f0af2fdb4` (tick 0 as above),
this branch leaves seed 3 as it is and moves seed 7 day 3 to
`6b5e459a01663e39008fb90381d4ce3f192e5c7534ee5d8cf9d0cc44820e8f3e`.

## 2026-12-10 — After a quarrel the two keep apart for most of a day (OST-252, #390)

Anger at a person now leans against talking with them (D127): a Talk with someone is multiplied
by 1 - 2.5 x the anger felt at them, floored at 0.3. A quarrel's anger starts at or near the
floor and fades a tenth an hour, so the two keep apart for most of a day and then come round.

A scripted probe stands in for OST-250's census, which is not built yet. In seeds 5 to 10, each
pair of the three founders is made friends at 0.6 and set to quarrel, and is followed for 2 days:

| pairs (of 18) that talk again | main | this branch |
|---|---|---|
| within 8 hours | 17 (all within 20 minutes) | 0 |
| within a day | 17 | 4 |
| within 2 days | 17 | 16 |

Talks with the quarrel partner within a day fall from 17 to 4 (76% fewer). The first talk back
comes after 8.1 to 36 hours (median about 30). At the issue's 1 - 0.6 x anger, 9 of the first 12
pairs were still back within 8 hours.

Over 60 days of the opening valleys of seeds 1 to 8, 17 people die on main and 17 on this branch.
On seed 3 the community leaves the valley on day 37 after two drownings through the ice and a
death on the road. On main it stays (26 alive on day 60).

The day-3 digests move, because quarrels in the first three days now change who talks with whom.
Tick 0 is world generation, which this does not touch. `tools/ci_digests.py`, main `9056d7e`
against this branch:

| run | main `9056d7e` | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8` | `73251f82a5355b0cb51b1c67935b1bde5dc90fb5cbf6c87243c3d1e42c104965` |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | `345d38c377cff141652986b50e08066e6abeefeaccdb072ebc063f3bcf7a4cab` |
`aims_census` over 90 days: seed 2 is the same line for line (only bed wants form). Seed 1 is the
same through day 73, when main closes a want to make something fine on skill and this branch
keeps it. At day 90, wants formed are 10 make-fine and 8 bed on main against 9 and 8 here, and the
wants ended are 8 met and 4 expired against 5 met and 5 expired. Grown people are the same count on
every day of both seeds.
A floor needs a hundred muddy entries (0.004 each) to pass 0.4, which no house reaches in the
first three days, and the check costs no rng. Tick 0 is world generation, which this does not
touch. A longer run moves once a house's floor passes 0.4.
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | `d511c233db2b608bf7cd03081279bffd8039201b32bba1a6ee2fb27e38030460` |

On seed 7 one custom forms in the first three days, and on main one person takes it up by the old
familiarity rule (`custom_census 3 7`: formed 1, adopted 1). On this branch they have not heard it
told by someone they think well of by day 3 (formed 1, adopted 0). Seed 3 has no adoption either
way. Tick 0 is world generation, which this does not touch.
## 2026-12-11 — The storyteller keeps a daily read of the colony's wealth and grown people (OST-111, #28)

A new stage reads the colony at 04:30 each day into `World::storyteller`: how much food and
other wealth lies near the live communities' homes, how many grown people they have, and the
days since the latest party. Nothing reads these yet.
The read draws no rng, and the snapshot writes the field only after the first read.

The read is serialized once it has run, so the saved state and the digest move from day 1. The
tick-0 digests are unchanged, since world generation does not run the stage. `tools/ci_digests.py`
gives these on main at `7fe9dde` and on this branch:

| run | main `7fe9dde` | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8` | `2a7549c9197103a98530f28d5c3ee083a2fbafb56f37a891872af62557f9e9b9` |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | `061ad2e8ac7e5ab99631c20d4ef8a51c1f56a489ec96ad89d0628000399bcef8` |

The new serialized field is the only cause: no behaviour reads it yet. The guard is
`tests/storyteller.rs::storyteller_reads_wealth_and_population`. `foundations.rs::digest_deterministic`
and the save tests pass unchanged.

## 2026-12-11 — A widowed partner is told by whoever saw the death (OST-228, #316)

Someone who saw a death within the last 10 days now goes to find its kin in their own community
who have not heard (partner, parent, child, brother or sister) and tells them (D123). The kin
holds the account as it was seen, from the teller, and the record says it once as the Notable
`BrokeTheNews`: "X found Y and told them Z was dead." The walk gives way to food and shelter not
secured, and while someone has news to bring they seek no other talk. Before this a partner away
from the death heard of it in whatever talk came next, on seed 8 five days on, after 24 others.

`tools/ci_digests.py` gives the same four digests on main and on this branch:

| run | main `41d9772` | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `72819d1f0c31a28bc99a9ff1f5d09de06c04d2d5d19f7415e85fe77d6d0c35b8` | unchanged |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | unchanged |

No death happens in the first three days, so nothing here is reached; tick 0 is world
generation, which this does not touch. Built and run on both main and this branch: identical.
A longer run's saved state and its events move from the first death someone sees or someone lays
to rest, because the witness (or the one who laid the dead to rest) now walks to the kin and a
line is added.

The one who lays the dead to rest also holds an account of it now (`accounts::laid`), and
carries it to kin as a witness does: most deaths with a partner on the map had no witness at all.
`news_census` over 150 days on seeds 1-4, a partner who never heard counting as never. Main: 9
deaths, 2 heard (5.75 h, 94.5 h), 7 never; median never. This branch: 11 deaths, all heard,
median 6.0 h; delays in hours 0.85, 1.7, 1.8, 1.8, 2.8, 6.0, 7.0, 7.0, 105, 243, 466 (the last
three are three deaths on one day, seed 2).

## 2026-12-15 — Record a starting sleep rhythm (OST-1531, #406)

Each new person adds three saved values derived from their own genome.
Two stable keys yield the offset and duration. The lightness estimate gives
equal weight to low hardiness and caution. The first follows the existing
light sleeper trait. No timing or trait rule reads these estimates yet.
Residents saved without the field keep it absent.

On the simulation at `e0f3db0`, a small world with 24 founders on seed 7
had a tick-zero digest starting `e7ef3389c981`. Including their rhythms
changed that prefix to `c340df142408`. With just the optional field omitted
from a copy, the entire snapshot digest matched the old run at ticks 0,
600, 1200, 1800 and 2400 on both seeds 7 and 42. The complete new digests
matched at one, two and six threads. The version 2 migration and archived
portal both passed. No golden update.

## 2026-12-17 — Memories fade by the day, not by the wake (OST-240, #355)

Every wake multiplied each long memory's strength by 0.97, so a person who slept in four
pieces faded four times as fast as one who slept once. `Memories::consolidate` now multiplies
by `0.97^days`, days being the time since the last decay and never more than one (D143). A wake
a day or more after the last takes `0.97` exactly as before (`powf(x, 1.0)` is `x` in libm), so
a long journey or captivity costs one night, not one for each day missed. A first wake, or the
first after a save without the new tick `decayed`, takes one night's decay. The tick is left out
of a save until it is set, so a world no one has slept in keeps its digest.

`tools/ci_digests.py` on main `0262213` and on that commit with this change on top:

| run | main | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `fb0dd0ab1a00f064f265a87e28d188ab11646debf54cf69b98b4eb5eb3f4d822` | `608a0b77fa9c07a2669c7896f06314bff1f7504d24a87716633cec233401e545` |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `eafd74ad8a5ccc6bee2544aaa38b21b414b63c6834aeb58927a2677b462c29e8` | `edf630442b6041b839ba1c1fe243a9e3bc27bdf9126ab8623fd963fe84535fe0` |

Tick 0 is world generation, which this does not touch. Day 3 moves, and not only because the
tick is saved: with the tick left out of the saved bytes the day-3 digests are still not main's
(seed 3 `193d78e490b7...`, seed 7 `453e5fc4c969...`), because a wake less than a day after the
last now takes only its share of a night. On main, seeds 1-4 over 40 days, a person wakes 1.07
to 1.10 times a day, the median gap between wakes is 24.0 hours and the tenth percentile 12.0 to
15.9 hours.

Over 40 days of `ostrog run --opening` on seeds 1-12, main against this branch, summed over
the twelve from the run's own `alive` line and event counts: alive 966 and 925, `died` 665 and
647, `slept` 6761 and 6729. The runs part company within days (a decay that differs in the last
bits is enough), so per seed the numbers differ either way (seed 12: 105 and 77 alive, seed 1:
75 and 76); six seeds end with more alive here and six with fewer.

What a nap still changes, left alone here: the same four equal views of one person, met in
four naps rather than one sleep, make a memory of strength 0.34 (reinforced 3 times) rather than
0.42; four views each too faint for the 0.05 floor are kept by one sleep (0.067) and dropped by
four naps; an old valence of -0.8 met by four views of +0.5 ends at +0.19 after four naps and
-0.41 after one sleep; and twelve distinct subjects leave 6 memories after one sleep (the cap
is per wake) and 12 after four naps. All measured with the decay fixed, so the two sides fade
alike.

## 2026-12-08 — Routine good thoughts wear off (OST-210)

Simulation digests change: eating well, a night in a bed, good company, a shared drink and a night
under fine stone count less the longer they are held; a thought that has run out no longer counts
in the time before the hourly prune; and stress eases by mood with nothing worn. Every thought
saves when its run began (`held_since`), and a mind saves the runs that ran out lately (`lapsed`,
not written while empty). A save from before loads with both absent. `tools/ci_digests.py` before
(the OST-209 branch at `68ae31b`) and after (this change on it):

| run | before | after |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `06b3a9df348ca2092f63f2c9229692410de3451f62c1ac41c254eac4be78dd26` | `5c890cfaa92970dc77249faed97a8bd406b026ce039f66d4eaf92aa097ed304b` |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `b2d2eb1aa153648ed760fc8916ef3057f1d7baac792dddc2b61bb5b51c04b4f0` | `d14d31dc25d16989f2307511267a528e22a4206c24632c277ba44499e8210332` |

## 2026-12-18 — Storyteller tension remembers untimely losses (OST-112, #29)

`Storyteller.tension` now updates at the 04:30 read from the last day's new
hardships, untimely deaths of community people and worst fate stage, and
`Storyteller.deaths_today` keeps deaths that happen between a read and a save
(`#[serde(default)]`, not written while zero). Nothing reads `tension` yet, so
no decision changes and no random draws are added.

A world with no untimely deaths, no new hardships and thriving communities
encodes as before: `tools/ci_digests.py` on `main` (`3bc967b5`) and on this
branch match at every checkpoint, because seeds 3 and 7 have no losses or
hardships in their first three days. Once a community suffers untimely deaths,
`tension` rises above zero (0.69 at the next read after three deaths) and is
saved from then on; `tests/storyteller.rs::pending_losses_survive_a_reload_and_old_saves_default`
covers a save taken between a death and the next read.

| run | main `3bc967b5` | this branch |
|---|---|---|
| seed 3 tick 0 | `eb46de5bf43a663b01f7cc242fe2b6e5a4dd317597c29b10cbfe87c3540ef183` | unchanged |
| seed 3 day 3 | `92609f60d28f16b060ea75c29fe3cd96b718ab4c87922c89ed38d74544f9bd8b` | unchanged |
| seed 7 tick 0 | `8137404386cc0f3f99d55e1bf8edaadfd4a34dbb3d1105e30ae043346737cee5` | unchanged |
| seed 7 day 3 | `0661baee630bc3a8ff6ff979073f74a4d83bdafb2160de12d41492e2ec1c8580` | unchanged |
