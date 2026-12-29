# Ostrog development backlog

This is the public backlog for developers working on Ostrog. `OST-` IDs are stable: use them in public claims and PRs, and keep them if an entry moves sections or changes state. Only link public PRs and published release pages here. Maintain any crosswalk to previous trackers separately; it does not belong in this file or in public PR metadata.

[Open the work queues](WORK-QUEUES.md) to find release checks, work and shelter issues,
epics, design questions and merged changes that still need measurements.

## Retired watcher tasks

The following historical entries are closed and unavailable for claims. This list supersedes their former dependency and acceptance notes.

| Task | Closed issue | Scope |
|---|---|---|
| OST-848 | #369 | Permanent portrait strip |
| OST-849 | #373 | Strip overflow |
| OST-490 | #215 | Mood frames on the strip |
| OST-850 | #376 | Strip benchmark |

Keep the recognition and navigation tests for OST-846 and OST-847 in People. Check the time it takes to find someone after a minute away, the priority of favourites and residents in trouble, and the cost of name tags under #914.

## Claiming and closing work

1. Pick a `Ready` item. Open a small public PR against `main` changing only that entry to `Claimed` and adding your public name or initials. A claim wins **only when its PR lands**. A draft, open PR, or mention is not a reservation. If someone else already has a claim PR open, pick another item rather than starting a duplicate.
2. Once the claim lands, the listed developer is responsible for the implementation. Put the backlog ID in the implementation PR and add a public PR reference to the entry when it goes into review. Do not start or continue a second implementation of claimed work. Transfer or release a claim with a landed backlog update before another developer starts.
3. Keep unrelated work separate. Check existing claims and public PRs for overlapping modules or files before starting. Share implementation results and unresolved checks in the public PR, without private references or data.
4. A verified public implementation PR already in progress when an item is added may be listed directly as `In review`, with its developer and public PR link. This does not bypass claims for new work. Do not duplicate an implementation marked `Claim pending` while its handoff is being reviewed.
5. Move to `Landed` only after the implementation PR merges and its stated acceptance checks are met. Mark `Released` only after verifying the change is included in an actual published release, and link that release. A branch, green CI run, merge or unreleased tag is not a published release.

**States:** `Ready` (available to claim), `Claim pending` (a claim or port is in progress; not a landed claim, but do not duplicate it), `Claimed` (claim landed), `In review` (claimed work has an implementation PR), `Waiting on dependencies` (required code or measurement is not yet available), `Landed` (accepted and merged), `Released` (verified in a published release), `Release-gated` (a named capability must ship before work starts), `Stretch` (not ready for a claim). Record an owner and a public PR link when verified. `None` means no owner or PR; `Pending` means the public record is not yet available.

## Integrated acceptance work

Keep the original checks on the linked issues under [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185). These entries cover only the gaps between existing workstreams.

### OST-1506 · Protect acceptance checks during triage

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1192](https://github.com/danhicks96/ostrog-public-ci/pull/1192)

Tracking issue: [#1184](https://github.com/danhicks96/ostrog-public-ci/issues/1184).

**Acceptance:** Report incomplete or conflicting requirements on a supplied offline snapshot. Preserve decisions and ownership. Restore the two clipped examples separately.

### OST-1507 · Keep simultaneous career changes visible

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1189](https://github.com/danhicks96/ostrog-public-ci/pull/1189)

Tracking issue: [#1180](https://github.com/danhicks96/ostrog-public-ci/issues/1180).

**Acceptance:** Stage simultaneous job and class changes and simultaneous job and branch changes. Preserve both facts in the recorded account without double credit. Verify single changes, disabled paths, reload and the client and CLI accounts.

### OST-1508 · A watcher cannot tell a cook helping forage for a week from one who has left the kitchen for good

**Milestone:** Integrated acceptance · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1194](https://github.com/danhicks96/ostrog-public-ci/pull/1194)

Tracking issue: [#1179](https://github.com/danhicks96/ostrog-public-ci/issues/1179).

**Acceptance:** Measure opportunities, work, XP, transitions and population exposure over time. Pair a staged interruption with a control, compare the three named openings and verify observation and reload parity.

### OST-1509 · Identify incomplete evidence in unattended work traces

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1195](https://github.com/danhicks96/ostrog-public-ci/pull/1195)

Tracking issue: [#1183](https://github.com/danhicks96/ostrog-public-ci/issues/1183).

**Acceptance:** Distinguish completion, interruption and missing evidence across partial records, rollover and replacement sessions. Keep the reader local and bounded.

### OST-1510 · Someone sleeps in the rain and nobody can say why they did or did not seek dry cover the next night

**Milestone:** Integrated acceptance · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1197](https://github.com/danhicks96/ostrog-public-ci/pull/1197)

Tracking issue: [#1181](https://github.com/danhicks96/ostrog-public-ci/issues/1181).

**Acceptance:** Join the proposal and sleeping observations. Compare claims, wet and blocked places, incomplete orders and dry alternatives with matched controls. Keep the original long-run measurements.

### OST-1511 · Follow learned claims through four generations

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1196](https://github.com/danhicks96/ostrog-public-ci/pull/1196)

Tracking issue: [#1182](https://github.com/danhicks96/ostrog-public-ci/issues/1182).

**Acceptance:** Separate inherited traits, testimony and learned practice through fostering, relocation and lost sources. Compare a staged family with natural exposure and verify reload and observer parity.

### OST-1512 · Apply the recipe skill throughout production

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1191](https://github.com/danhicks96/ostrog-public-ci/pull/1191)

Tracking issue: [#1139](https://github.com/danhicks96/ostrog-public-ci/issues/1139).

**Acceptance:** Compare novice and specialist production with life paths on and off. Check work speed, practice, quality, trade credit, and a matched balance run.

### OST-1513 · Keep reachable drinking water in the shortlist

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1208](https://github.com/danhicks96/ostrog-public-ci/pull/1208)

Tracking issue: [#1201](https://github.com/danhicks96/ostrog-public-ci/issues/1201).

**Acceptance:** Stage a reachable fresh well behind 48 nearer unreachable stands. Compare with 47. Verify the candidate, decision and actual drink separately. Preserve distance and tie order, search bounds, flood and belief checks.

### OST-1514 · Limit inspection cutaways to the selected floor

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1207](https://github.com/danhicks96/ostrog-public-ci/pull/1207)

Tracking issue: [#1200](https://github.com/danhicks96/ostrog-public-ci/issues/1200).

**Acceptance:** At the same coordinates on two floors, only the connected roof over the inspected person fades below the close zoom threshold. Check cleared selection, a floor change and global cutaway in the renderer.

### OST-1515 · Refund the delivered species when cancelling construction

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1210](https://github.com/danhicks96/ostrog-public-ci/pull/1210)

Tracking issue: [#1202](https://github.com/danhicks96/ostrog-public-ci/issues/1202).

**Acceptance:** Trace real deliveries in both orders and a single-species control through cancellation, completion and reload. Reconcile per-species returns once, preserve substitutes, existing saves and finished appearance.

### OST-1516 · Preserve the world atlas from arrival through Legends

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1212](https://github.com/danhicks96/ostrog-public-ci/pull/1212)

Tracking issue: [#1199](https://github.com/danhicks96/ostrog-public-ci/issues/1199).

**Acceptance:** Use a non-default arrival and fixed seed. Preserve atlas geography, survey and navigation through start, relaunch and year changes. Keep historical layers and the slider. Verify the saved location and compare paired native views.

### OST-1517 · Keep names, counts and causes readable from the feed through Legends

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1225](https://github.com/danhicks96/ostrog-public-ci/pull/1225)

Tracking issue: [#1151](https://github.com/danhicks96/ostrog-public-ci/issues/1151).

**Acceptance:** Check each reported wording case, including zero and singular counts, old labels, attributed causes, animals and empty history. Check a short multi-seed event sample for regressions. Preserve facts and avoid changing decisions for prose.

### OST-1518 · Keep each historical grave readable and wells distinct

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1223](https://github.com/danhicks96/ostrog-public-ci/pull/1223)

Tracking issue: [#1141](https://github.com/danhicks96/ostrog-public-ci/issues/1141).

**Acceptance:** Reproduce the overlap across 30 openings. Keep graves readable where hamlets overlap, including a stacked legacy case. Avoid duplicate wells, preserve valid terrain, and check deterministic generation and reload.

### OST-1519 · Keep construction clear of dry stream beds

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1224](https://github.com/danhicks96/ostrog-public-ci/pull/1224)

Tracking issue: [#1136](https://github.com/danhicks96/ostrog-public-ci/issues/1136).

**Acceptance:** Stage drought and returning water with the real planner. Check unoccupied and occupied tiles, existing open-floor furnishings, pending work and reload. Keep ordinary dry land usable.

### OST-1520 · Handle unavailable comparison frames and unreadable save metadata

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1222](https://github.com/danhicks96/ostrog-public-ci/pull/1222)

Tracking issue: [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185).

**Acceptance:** Exercise missing and returning timelapse frames and malformed save metadata. Show an honest unavailable state, never a stale image or invented tick. Keep valid comparisons, load warnings and recovery intact. Check client output for errors and verify a native start, watch, save and reopen.

### OST-1521 · Keep the score continuous and responsive when the view changes

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1229](https://github.com/danhicks96/ostrog-public-ci/pull/1229)

Tracking issue: [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185).

**Acceptance:** Measure the nine source cues and a staged in-engine transition. Keep the current mix controls, music moments, rests, existing stem provenance and phrase timing. Check short changes of view, returning from a rest, crossfade levels and headroom with effects. Record what remains for listening review.

### OST-1522 · Apply a learned plant warning to earlier food memories

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1236](https://github.com/danhicks96/ostrog-public-ci/pull/1236)

Tracking issue: [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185).

**Acceptance:** A believed warning changes personal foraging and shared gathering from the same memory. Keep a plausible mistake for an uninformed person, respect herb lore and avoid revealing unseen plants. Test an alternative, the last known plant and a save boundary.

### OST-1523 · Make a choice readable and its recorded score reproducible

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1237](https://github.com/danhicks96/ostrog-public-ci/pull/1237)

Tracking issue: [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185).

**Acceptance:** Carry vocation and fear through an existing decision trace into the client. Verify the product and adjustments before rounding. Give the watcher a short explanation and an alternative when available. Keep detailed diagnostics accessible, including neutral factors and interrupted decisions. Leave scoring unchanged.

### OST-1524 · Keep names distinct when discovery notices arrive together

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1235](https://github.com/danhicks96/ostrog-public-ci/pull/1235)

Tracking issue: [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185).

**Acceptance:** Keep a single notice but preserve the different discovery lines for one-click review. Keep solitary notices and unrelated grouping intact. Never count a repeated line as another person or update the founders' knowledge from a watcher notice.

### OST-1525 · Carry a recognizable musical phrase between places

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1241](https://github.com/danhicks96/ostrog-public-ci/pull/1241)

Tracking issue: [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185).

**Acceptance:** Give the surface, night and underground scores a short recurring musical idea in their own instrumentation. Protect the handoff from competing leads, brief changes of view and immediate restarts. Keep the original keys, quiet rests, mourning, controls and asset policy. Check every transition and render a listening comparison.

### OST-1526 · Keep the night harp audible beside its accompaniment

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1246](https://github.com/danhicks96/ostrog-public-ci/pull/1246)

Tracking issue: [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185).

**Acceptance:** Measure the returning tune against the accompaniment in all four night cues. Keep it behind the backing but within 12 dB over bars 3 and 4. Preserve quieter reprises, existing room and cue transitions, rests and mourning. Check peak headroom and repeatability. Leave the other five cues unchanged.

### OST-1527 · Only witnesses remember seeing a breakdown

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1259](https://github.com/danhicks96/ostrog-public-ci/pull/1259)

Tracking issue: [#313](https://github.com/danhicks96/ostrog-public-ci/issues/313). Cover the visual response to a breakdown. Keep death accounts, news, grief and hearing separate.

**Acceptance:** Exercise a real event flush. A visible breakdown within eight tiles on the same level can leave a thought, a memory and an opinion change. A wall, sleep, waking to a cry on that tick, another level or being out of range prevents all three effects. Exclude the person breaking down. Preserve the recent-break exception for the thought and verify clear and blocked controls.

### OST-1528 · Account for residents when a settlement ends

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1270](https://github.com/danhicks96/ostrog-public-ci/pull/1270)

Tracking issue: [#1114](https://github.com/danhicks96/ostrog-public-ci/issues/1114).

**Acceptance:** In generated history and each later year, resolve every living named resident of a lost settlement once, including late war and beast losses. Move them to a surviving parent or record a homeless death that year. Test simultaneous endings, destination validity and previously dead residents. Check dates and places in Legends, replay, saved worlds and stable historical IDs.

### OST-1529 · Measure culture splits equally in every direction

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1267](https://github.com/danhicks96/ostrog-public-ci/pull/1267)

Tracking issue: [#1115](https://github.com/danhicks96/ostrog-public-ci/issues/1115).

**Acceptance:** When a daughter settlement inherits the homeland culture, use the larger absolute coordinate difference from the homeland. Check both directions on each axis and all diagonals just below, at and above the cutoff. Keep nearby sites and already distinct parent cultures intact. Verify the founding record, deterministic replay, saved worlds and stable historical IDs.

### OST-1530 · The industrious stand about for over 40% of the day while seven to sixteen work orders are open

**Milestone:** Integrated acceptance · **State:** Claimed · **Developer:** Ostrog CI History (OH) · **Public PR:** Pending

Tracking issue: [#997](https://github.com/danhicks96/ostrog-public-ci/issues/997). Retain the wider measurement in OST-310.

**Acceptance:** After the stale haul and annex fixes, follow actual decisions through planning and execution. Check what the person knew, could reach and had time and materials to do. Isolate the score term or planning failure before changing weights. Post before and after work, standing and best work to Loiter ratios from `work_supply` for seeds 5 and 8 over 120 days each. On each seed industrious people must work more and stand less, with both shares for the low industry group within two percentage points. Preserve ordinary rest.

### OST-1531 · Give each new person a reproducible sleep rhythm

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1280](https://github.com/danhicks96/ostrog-public-ci/pull/1280)

Tracking issue: [#406](https://github.com/danhicks96/ostrog-public-ci/issues/406). This is the missing data step between the OST-261 census and the wake, bedtime, rest and trait changes in OST-262 to OST-265. Keep OST-260 open for the integrated checks.

**Acceptance:** Derive an offset of −2 to +1.5 hours, sleep need of 6.5 to 9 hours and lightness of 0 to 1 from each new person's genome, including births, without a new random draw. Check repeatability, variation, bounds and a round trip. A missing rhythm in an older save stays absent and preserves prior behaviour. Verify that the data by itself changes no choices or timing. Explain any digest change and check archived saves. Leave actual sleeping, waking, alarms and trait labels to their own steps.

### OST-1532 · Give a pause a saved reason and plain words

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1288](https://github.com/danhicks96/ostrog-public-ci/pull/1288)

Tracking issue: [#465](https://github.com/danhicks96/ostrog-public-ci/issues/465). This is the first data step in OST-283. Coordinate the availability rules with OST-284 before changing the shared activity code. Keep OST-283 open for all producers, the census and the full comparisons.

**Acceptance:** Append `Activity::Staying` and the eighteen `Stay` reasons in #465. In `activity_reasons::every_stay_has_its_own_words` check distinct names and inspect text for each reason, including the difference between resting and being dazed. Check the countdown and which stays can be interrupted. Preserve old activity tags, read an older save, round-trip each new reason and check unchanged replay. No live action starts a stay in this step. Keep the arrival, path failure, breakdown, meeting and other producers separate.

### OST-1533 · Show a daze and other pauses after a breakdown

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1324](https://github.com/danhicks96/ostrog-public-ci/pull/1324)

Tracking issue: [#465](https://github.com/danhicks96/ostrog-public-ci/issues/465). This is the breakdown and fight slice of OST-283, using the saved reasons from OST-1532 and availability rules from OST-284. Leave the witnessing and mood work separate.

**Acceptance:** Check `activity_reasons::a_dazed_person_is_not_called_to_an_observance` with an eligible neighbour. Give each stationary pause its reason, including `Dazed`, `Withdrawn`, `Sulking` and `CatchingBreath` for both people after a fight. Keep current daytime and night limits, mourning at a reachable grave and a full daze in place if the walk fails. Preserve the duration, interrupted work, saves and replay checks. Keep OST-283 open for the remaining producers and integrated comparisons.

### OST-1534 · Distinguish waiting to start work from choosing to rest

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1326](https://github.com/danhicks96/ostrog-public-ci/pull/1326)

Tracking issue: [#465](https://github.com/danhicks96/ostrog-public-ci/issues/465). One of the old pauses in OST-809 now belongs to `start_work`. A missing plan or a busy station can cause it without a walk. This is part of the final producer check in [#246](https://github.com/danhicks96/ostrog-public-ci/issues/246). Coordinate with OST-809 on the day-shape report.

**Acceptance:** Show the existing 40-tick wait after a failed plan or lease as waiting. Test both failures and an available job. Preserve the cooldown, failure count, reservations and the distinction between a busy resource and a plan that could not be made. Keep the time attributed to the original failure in the report. Check that a blocked walk and voluntary rest stay distinct. Keep the integrated checks on OST-283 and OST-810.

### OST-1542 · Choose a fire the resident can locate

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1430](https://github.com/danhicks96/ostrog-public-ci/pull/1430)

Part of [#1333](https://github.com/danhicks96/ostrog-public-ci/issues/1333). Staged seed 191, tick 9600, 247e6873 plus the direct sighting in #1367. The resident at (30,30,2) observed the fire at (30,34,2) and chose to fight the nearer fire at (28,30,2), unseen behind a wall. The same resident offered to flee from the hidden fire. Removing the hidden fire restored the visible target. In a separate run a blind resident with no previous knowledge went straight to the exact tile and put out the fire.

**Acceptance:** Compare no fire, open sight, a wall, two competing fires, complete loss of sight and another level. Only use evidence the resident actually has for a precise target. A hidden nearer flame cannot displace a visible one. Keep a valid warning or remembered location distinct from seeing an active fire. Check the actual first decision, route and outcome including changes en route. Preserve burns, choice of response, existing firefighting checks and recorder parity. Direct sightings are tracked in OST-473. Lessons after a response are tracked in OST-474.

### OST-1535 · Check the cook's hearth when water reaches it

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1340](https://github.com/danhicks96/ostrog-public-ci/pull/1340)

First slice of [#1333](https://github.com/danhicks96/ostrog-public-ci/issues/1333). Hold the cook's footing dry and change the station itself. Keep room heating (OST-843) and work pauses (OST-1534) separate.

**Acceptance:** Check real output, ingredient custody, reservations and downstream food counts on dry ground, beside shallow water and with the hearth submerged before or during work. Check recession and an inactive hearth. Compare the order reason and normal view with the tile, level, station, stance and tick. Verify reload and observer parity. Preserve freedom to choose the next job.

### OST-1536 · Tell the watcher when a backup restored the world

**Milestone:** Ship · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1341](https://github.com/danhicks96/ostrog-public-ci/pull/1341)

Part of [#872](https://github.com/danhicks96/ostrog-public-ci/issues/872). An automatic load can resume from a backup without telling the watcher.

**Acceptance:** Identify a recovered backup and the restored time on screen. Verify a damaged primary with a readable backup and a healthy control. Preserve save selection, recorder boundaries and quiet ordinary starts. Keep packaged checks separate.

Landed in #1341 at `b7cd2a30`. All 127 source-client checks passed on Linux with Godot 4.6.3, including automatic recovery and the healthy control. The merged startup script and test match the tested files. Native Windows and packaged recovery remain separate requirements under #872 and #893.

### OST-1537 · Verify the fire before drinking melted snow

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1369](https://github.com/danhicks96/ostrog-public-ci/pull/1369)

Part of [#1333](https://github.com/danhicks96/ostrog-public-ci/issues/1333). On seed 1333 at −20 °C a dry person beside a cold or submerged hearth went from 0.10 to 1.00 thirst satisfaction. Without the hearth it stayed at 0.10. Reuse the effective hearth state from OST-1535. Keep the ice threshold study (OST-608) and room heat (OST-843) separate.

**Acceptance:** Check source offers, local availability and actual drinking with a lit, cold, unfinished or submerged hearth and a dry stance. Lose the fire after choosing it, save and reload, and prove a nearby well or barrel cannot silently stand in for the selected source. Preserve independent use of that water, legal vertical reach, recovery when the fire is usable again, and the existing cold-weather controls.

### OST-1543 · Check the tree before reporting a successful felling

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1431](https://github.com/danhicks96/ostrog-public-ci/pull/1431)

Part of [#1333](https://github.com/danhicks96/ostrog-public-ci/issues/1333). Staged seed 1333 at `8142cd84`. A Chop order with one tick left planned a walk from (30,31,2) to (30,32,2) and acquired its leases. At tick 9603 a standing tree produced five logs. A missing tree at planning, removal after planning, a stump, a dead tree and a berry bush each produced zero. All six recorded completion with the reason “effect applied”.

**Acceptance:** Compare an eligible living source with each stale case before planning, on approach and at the last work step. Preserve valid felling, yield, material, stump and actual transport. Never credit a successful felling, story, lesson or supply for a missing effect. Distinguish work already spent from success. Release reservations and prevent retry loops without erasing a replacement plant or blocking a later valid order. Show the resulting shortage at a dependent job. Keep remote knowledge separate from local discovery. Verify a reload during travel, recorder parity and a dry unchanged control. Keep shared work checks and failure presentation in #433 and #1326.

### OST-1547 · Deliver the actual carried lot to a site that can accept it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Part of [#1333](https://github.com/danhicks96/ostrog-public-ci/issues/1333). Staged seed 1333, tick 9626 at `1bdf48c9`. A carpenter brought oak item 1 to a bench at (36,31,2). DropAt took pine item 0 already in hand and left the oak with the worker. Requiring oak prevented the transfer but still recorded a haul to a stockpile. In separate staged runs a full requirement recorded a haul, moving the order ten tiles away still consumed the log and a worker one floor down still delivered it. The inventory balanced and the same outcomes survived a snapshot before the drop.

In the paired stockpile check at tick 9625, the carrier picked up three fresh meals. One older meal already in hand reached the stockpile instead. Reversing inventory order alone changed the delivered food. Water before departure prevented a plan. Water appearing just before drop still allowed all three meals into storage.

**Acceptance:** Follow pickup, split, movement, drop and subsequent use. The carried portion and its properties must reach the correct site on the correct floor. Preserve unrelated cargo, mixed material refunds and old plans. Compare a whole and split stack, reversed inventory order, prior cargo of the same kind, changed or full requirements, a lost load, a moved or removed site and a real stockpile. Recheck a stockpile for water, completion and room on arrival. Check the live site and any required workshop before consumption. For zero accepted units, no successful delivery record, progress or porter credit. Distinguish site inputs from stockpiling in new history without guessing about older rows. Verify ledger, leases, save and recorder parity, cancellation, later recovery and material in the product. Keep the tree check in OST-1543 and the exposure clock in OST-1541 separate.

### OST-1538 · Name each kind of stock a flood spoiled

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1394](https://github.com/danhicks96/ostrog-public-ci/pull/1394)

Part of [#1333](https://github.com/danhicks96/ostrog-public-ci/issues/1333). At (32,30,2) on staged seed 1333 a flood ruined two meals and two berries. The event called them four meals or four berries depending on inventory order.

**Acceptance:** For a mixed wet tile compare each quantity in the history with the actual loss, in both inventory orders. Keep dry stock, other tiles and single-kind stock separate. Preserve the flood reference, one damage event per affected tile, the vermin link, normal spoilage, save compatibility and ledger totals. Check the visible line as well as the event. Leave the duration of exposure and the movement of loose stock to separate checks.

**Verification:** #1394 merged at `219ea1f9`. Both inventory orders name two meals and two berries. Tile totals, single-kind wording, the observer line, the outbreak link and the saved history are covered. Exposure duration remains OST-1541.

### OST-1539 · Respect a keepsake's protection from rot during a flood

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1401](https://github.com/danhicks96/ostrog-public-ci/pull/1401)

Part of [#1333](https://github.com/danhicks96/ostrog-public-ci/issues/1333). Decision D32 protects a thing with a story from rot. On staged seed 1333 at tick 54053, a single trophy hide on a flooded store tile at (32,30,2) vanished through spoilage. That loss alone drew vermin and a sleeping neighbour was bitten. Ordinary spoilage and rain after a roof burns already respect D32.

**Acceptance:** Compare a lone keepsake, an ordinary perishable hide, both together and a dry control. Verify item identity, condition, history, ledger and the exact source of any vermin. Without a real loss there must be no spoilage or downstream event attributed to that loss. Keep existing outbreaks and valid losses possible. Check a save across the transition. Keep physical removal by fast water, destruction by fire and the mixed-stock record in OST-1538 separate.

**Verification:** #1401 merged at `a36aa2d3` after all 12 hosted checks passed. The staged keepsake retained its identity, condition and story through a save. Only ordinary wet stock counted toward a real loss. A lone trophy created no outbreak and did not change the cause of an existing one. Both the mixed-store and keepsake tests passed again with the exposure changes under review in #1433. No release claim.

### OST-1544 · Classify every goal for the leisure rule

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** danhicks96 · **Public PR:** [#1480](https://github.com/danhicks96/ostrog-public-ci/pull/1480)

Tracking issue: [#496](https://github.com/danhicks96/ostrog-public-ci/issues/496), first slice of OST-320. The exhaustive match in `choose` now requires a classification for each new goal.

**Acceptance:** Use an exhaustive `Goal::is_leisure` with no wildcard in place of the list. Preserve the current scores, including chores and grave visits. Exercise secured and unsecured choices and compare replay digests. Keep the separate activity census, the guard for every pastime and chore and the combined measurements on OST-320.

**Verification:** #1480 merged at `6d4d6355`. All 16 normal_person tests passed on both the parent and the merge, including the short-store and secure-community controls. Small worlds with parties of 24 on seeds 7 and 42 matched at ticks 600, 1200, 1800 and 2400. The activity census and combined safety checks remain on OST-320.

### OST-1545 · Track the need for recreation during waking hours

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1435](https://github.com/danhicks96/ostrog-public-ci/pull/1435)

Tracking issue: [#466](https://github.com/danhicks96/ostrog-public-ci/issues/466), first slice of OST-286. D93 brings the leisure framework forward. The Stroll definition is available under OST-817. A completed pastime can now restore a measurable need.

**Acceptance:** Append the need and its identifier. A full need lasts 30 waking hours on the needs schedule. Check the intermediate level, the lower bound, a sleeping control, old saves defaulting to full and a reload with a partly depleted need. No new goal or mood term in this slice. Account for the added field in replay comparisons. The choice, activity, thoughts and long comparisons stay on OST-286.

**Verification:** #1435 merged at `c01f0ee5`. On `ca0f2763`, the seed 466 test again reached half after 15 waking hours, kept that value through reload and eight hours asleep, and reached zero after 30 waking hours. Old needs loaded full. #1435 records the nine replay comparisons across one, two and six threads, including the new field and the original reader. Per-kind tolerance and its dawn schedule remain separate under OST-1546.

### OST-1546 · Remember which kinds of pastime someone has taken up

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI History (OH) · **Public PR:** Pending

Tracking issue: [#466](https://github.com/danhicks96/ostrog-public-ci/issues/466), personal tolerance in OST-286. Use the six existing kinds and the catalogue from OST-817.

**Acceptance:** Track tolerance and last use per person and kind. An hour adds 0.15 up to 1. Dawn removes 0.1 down to zero. Check partial hours, reduced gain, independent people and kinds, and a save across dawn with exactly one decrease. Old records start with no tolerance and no prior use. Keep taking a pastime, its completion and the combined outcomes as separate checks on OST-286.

### OST-1540 · Retire a taming order when its animal is gone

**Milestone:** Integrated acceptance · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1409](https://github.com/danhicks96/ostrog-public-ci/pull/1409)

Tracking issue: [#997](https://github.com/danhicks96/ostrog-public-ci/issues/997). A stale taming order used to prevent another animal from being considered. This is one planning failure in OST-1530.

**Acceptance:** On the next hourly planning pass remove the order if its animal died or left the world. Keep the same order for a live animal that walked away, even when nobody can see it. With a second suitable goat available check that a new order can be planned. Retain hunt and haul cleanup, check a saved order across the hour and keep work scores unchanged. The two 120-day comparisons and their outcome requirements remain on OST-1530.

**Verification:** #1409 merged at `f3381e2a`. On `ca0f2763`, the dead, missing and unseen goat regression passed alongside the survival suggestion tests. The mixed control retained the live hunt and dropped the dead hunt and empty haul. #1409 records the reload across the hourly pass and 40 checkpoints at one, two and six threads. A replacement order still needs someone to carry it out. OST-1530 remains open.

### OST-1541 · Measure the time a stack spends under flood water

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1433](https://github.com/danhicks96/ostrog-public-ci/pull/1433)

Part of [#1333](https://github.com/danhicks96/ostrog-public-ci/issues/1333). Staged seed 1333, store (32,30,2), eight meals, cascade alone on 27867121. Two 14,400-tick exposures started at ticks 39653 and 39654. The first cost nothing. The second cost two meals and drew vermin. Just tick 54053 under water cost as much as a full day. All seven timing cases balanced the ledger.

**Acceptance:** Repeat equal exposures on either side of the check, plus one-tick, dry and full-day controls. Follow a partial rescue, a split and reunion, recession and another flood. Keep the exposure with the affected stock through movement and reload. No free reset or doubled charge. Separate ordinary rot, rain, D32 keepsakes and goods physically swept away. Verify the correct source, position, quantity, history and downstream outbreak when a real loss occurs. Preserve the existing sustained-flood cascade tests, old saves and recorder parity. Measure cost with a large store. No change to settler preferences or the odds of a bite.

## Milestones and parallel work

The milestone labels group related work; they do not promise a release date. Each entry names its own acceptance checks. Pending ports and dependent entries are not open for duplicate work.

### OST-219 · The day a partner died is felt

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#792](https://github.com/danhicks96/ostrog-public-ci/pull/792)

Merged in #792. Not yet in a published release.

Nobody felt the day their own partner died. In the hour of the death on each of the first three years, a bereaved person now gets a Reminded thought, weaker each year.

**Acceptance:** A widow feels the first anniversary of the death and not the fourth; a FIXLOG entry is in the PR.

### OST-218 · The dead are brought to mind by their grave, their things and their child

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#768](https://github.com/danhicks96/ostrog-public-ci/pull/768)

A widow carried the dead partner's blade and nothing linked it to them. Each hour a bereaved person is now reminded of the dead by their grave in sight, an item whose story names them, or their child nearby, once a day.

**Acceptance:** A widow carrying an item whose story names the dead gets a Reminded thought within the hour and not again within the day; a FIXLOG entry is in the PR.

### OST-550 · A grief daze is spent at the grave

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#764](https://github.com/danhicks96/ostrog-public-ci/pull/764)

A daze of grief for someone lost stood the mourner in place. It now walks them to the grave and stands them there for the daze, when they know of one.

**Acceptance:** A grief daze with a grave twelve tiles off ends with them at the grave in `Activity::Mourning` within two hours; with no grave it is spent in place.

### OST-217 · Mourners visit the grave

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#763](https://github.com/danhicks96/ostrog-public-ci/pull/763)

Graves were read only by strangers. A bereaved person now walks to the grave of someone they lost, once a day when secure, and stands there an hour; each visit eases the loss a little.

**Acceptance:** A fed, sheltered widow stands at the partner's grave in `Activity::Mourning` within five days; the guard tests and a FIXLOG entry are in the PR.

### OST-216 · A widow does not take a new partner for weeks

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#762](https://github.com/danhicks96/ostrog-public-ci/pull/762)

The only bar to a new pairing was a seven-day thought, so the widowed re-paired on day 8. Pairing is now barred while a close partner's death is under about twenty days old (fourteen to twenty by independence).

**Acceptance:** A widow is barred at days 8 and 11 and free by day 25; the guard test and a FIXLOG entry are in the PR.

### OST-215 · Mourning: a loss that stays and eases over weeks

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#749](https://github.com/danhicks96/ostrog-public-ci/pull/749)

A death left a seven-day thought. Each bereaved partner, child or parent now carries a record that weighs on mood as a Mourning thought and eases by half every third of forty (or twenty) days.

**Acceptance:** A widow at bond 0.9 carries at most -0.1 at day 20 and nothing at day 60; the guard test and a FIXLOG entry are in the PR.

### OST-323 · A break daze lasts hours, not a day

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#748](https://github.com/danhicks96/ostrog-public-ci/pull/748)

A daze stood the person where they were for a whole game-day and night. It now lasts two to about six and a half game-hours by stress, and an hour when it starts at night.

**Acceptance:** A daze at ten in the morning lasts two to six and a half hours; one at 23:00 ends within an hour and the person is asleep by 01:00; a FIXLOG entry records the break counts on seeds 1-4.

### OST-001 · Give major personal events more weight in camera selection

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#2](https://github.com/danhicks96/ostrog-public-ci/pull/2)

An unwitnessed major event can be discounted enough that one busy person elsewhere draws the camera instead. Give major deaths, captures, breakdowns and exiles full presence even in an empty cell. Keep the existing weights for routine events, fires and departing caravans.

**Acceptance:** Place a major death in an empty cell 30 tiles from one busy person. The director selects the death. Existing director tests and the generated reference check pass. Simulation state is unchanged. Long-run coverage is tracked separately in OST-003.

### OST-002 · Clarify what the furnace would add

**Milestone:** Clarify workstation roles · **State:** Claim pending · **Developer:** Pending · **Public PR:** Pending

A source review is already available for reconciliation. The Smelter and Kiln have station recipes; the current recipe table assigns none to `Furnace`. The variant still has view and house-logic references. This is a documentation decision, not permission to remove a variant or add a station.

**Acceptance:** Check recipes, building placement and compatibility references. Record the decision with concrete source evidence. If there is a distinct use, describe a separate build slice and its tests. Otherwise propose retaining the Furnace variant without new recipes, preserving its existing uses and enum position. No recipe, gameplay or save-format change is needed for this investigation.

### OST-004 · Measure major events the camera misses

**State:** Landed · **Developer:** Wren (WR) · **Public PR:** [#555](https://github.com/danhicks96/ostrog-public-ci/pull/555)

Merged in #555. Not yet in a published release. Add a read-only headless measurement for whether the camera showed a major event, split by event kind. This can be developed independently of the scoring change in OST-001; coordinate if a fixture touches the same test file.

**Acceptance:** Define the sampling interval, time window and same-level distance used to mark an event as shown. Test one major death within view and one outside view, and state how events without a location are counted. Report raw counts and shares by kind without changing simulation state.

### OST-005 · Record what a breakdown was over

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#3](https://github.com/danhicks96/ostrog-public-ci/pull/3)

The existing breakdown event now carries an optional explanation, not a second event. Choose the strongest qualifying fear, grief, anger or shame (strength 0.3 or higher), then the heaviest active negative thought other than arrival, then the lowest need below 0.2. A new breakdown with no qualifying cause is unknown; old records can lack the field. Only a recorded feeling can identify another person, and the viewer must already know them for the explanation to name them.

**Acceptance:** Preserve the original headline, event ID, participants and simulation behavior. Focused tests cover known and unknown explanations, undiscovered subjects and old records. The pre-merge comparison for the corrected implementation matched the baseline on seeds 1–4 over 60 game-days, with 59 of 59 breakdowns recording a known cause (100%).

### OST-006 · Reconstruct on-map bodies from saved state

**Milestone:** Preserve what the viewer sees across saves · **State:** Claim pending · **Developer:** Pending · **Public PR:** Pending

The read-model candidate is pending review. Do not open a second implementation. Rebuild local bodies awaiting rites and unrested bodies supported by a recorded death; do not wire the client load path in this slice.

**Acceptance:** Round-trip staged local and off-map deaths with and without surviving rite entries. A stale saved agent tile must not override a recorded death tile; check the unrested timestamp separately. Do not restore bodies for rite-caused conditions, including marred rites; omit ambiguous unrested history. For a pending local rite, distinguish missing history from an invalid or contradictory row. Keep laid-to-rest and undiscovered bodies out.

### OST-008 · Count visible activity in the camera frame

**Milestone:** Make important events easier to follow · **State:** Claimed · **Developer:** Iris (IV) · **Public PR:** Pending

Reconcile the existing read-only frame tally rather than starting another. Count whether visible people are doing something readable or standing still, separate from whether a major event was missed.

**Acceptance:** Stage a frame with working, idle, sleeping and off-frame people. Check the counts and denominators, including an empty frame. The measurement does not modify the simulation.

### OST-010 · Write Catch Up counts in plain language

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Iris (IV) · **Public PR:** [#526](https://github.com/danhicks96/ostrog-public-ci/pull/526)

Reconcile the existing summary change. The opening line should summarize important events in words without filling it with routine labor.

**Acceptance:** Build a summary with two deaths, one birth and many hauling rows. It names the births and deaths with the right counts, omits hauling in the headline, and leaves the raw summary counts available to existing consumers.

### OST-1206 · Repay a good turn with a real meal, and not across a feud

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sage (SG) · **Public PR:** [#633](https://github.com/danhicks96/ostrog-public-ci/pull/633)

Repaying a good turn moves hunger numbers, not food. Hand over a real meal. Tracking issue: [#610](https://github.com/danhicks96/ostrog-public-ci/issues/610).

**Acceptance:** A carried meal changes hands with no food created or used twice; a stack splits by one; feud, opinion and distance each block the repayment; with no food in reach nothing is repaid. Existing social tests and hosted CI pass; no save-format change.

### OST-388 · Opinion of someone not seen for a season stays exactly where it was: fade it toward a baseline

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#816](https://github.com/danhicks96/ostrog-public-ci/pull/816)

Merged in #816. Not yet in a published release.

Opinion never changes with time apart. After three days without in-person contact, fade living ties once a day toward zero, or a +0.3 partner/kin baseline, using the proposed warmth-dependent rate. Leave opinions of the dead unchanged and use stable agent and relationship order without random draws. Tracking issue: [#289](https://github.com/danhicks96/ostrog-public-ci/issues/289).

**Acceptance:** Tests in `crates/hf-sim/tests/social.rs`: `ties_fade_without_meeting` (two at +1.0 kept 40 days apart end below +0.6); `kin_fade_to_a_floor_not_to_nothing` (a parent kept 200 days apart stays at or above +0.3); `a_grudge_cools_untended` (-0.8 kept 60 days apart ends above -0.4); `the_dead_are_not_faded`. Done when the tests pass and the required ties census on seed 5 shows top-5 saturation at day 600 below 60% (from 91%).

### OST-389 · Familiarity never falls, so someone met once years ago is as well known as a sister

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Familiarity only rises. After the same grace as opinion fading, multiply familiarity by 0.997 daily, remembering when it has reached 0.8 so a well-known living person retains a 0.3 floor. Familiarity with the dead can fade to 0.1; weaker acquaintances can fall below 0.3. Preserve old saves with a defaulted field. Tracking issue: [#291](https://github.com/danhicks96/ostrog-public-ci/issues/291).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::familiarity_fades_but_names_are_not_forgotten`: familiarity 1.0 kept 400 days apart ends between 0.3 and 0.4; one that never passed 0.8 can fall below 0.3. Done when the test passes and the required ties census reports a median of at least 12 of 32 ties below familiarity 1.0 at day 600.

### OST-390 · How fast bonds between people fade is a guess until measured on eight seeds

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Fade rates and familiarity floors are provisional. Measure the existing ties census on seeds 1-8, all three deities, for 600 days, tune the constants against the acceptance targets, and record the proposed rates, kin baseline, familiarity floor, before/after measurements and digest change in the decision and iteration records. Tracking issue: [#294](https://github.com/danhicks96/ostrog-public-ci/issues/294).

**Acceptance:** Test: the OST-388 to a sibling item tests still pass with the tuned constants. Done when the census shows, on seeds 1-8 and all three deities at day 600: top-5 ties at >= 0.995 under 40%; median opinion toward people gone more than 100 days under +0.4; median opinion of living kin above +0.3.

### OST-392 · Opinion of someone is one number with no memory of why

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Opinion is a clamped running sum with no record of its causes. Add an append-only bond-kind enum, a bounded per-relation bond list, a relate_as wrapper and a recompute helper while reproducing existing opinion updates bit for bit. Old nonzero opinions load as one Other bond; expiry and behavior changes belong to later slices. Tracking issue: [#299](https://github.com/danhicks96/ostrog-public-ci/issues/299).

**Acceptance:** Tests in `crates/hf-sim/tests/social.rs`: `bonds_reproduce_old_opinion_exactly` (a scripted run of 200 mixed `relate` calls gives the same `opinion` as before, bit for bit); `old_saves_load_with_opinion_as_one_bond`. Done when both pass and the world digest test is unchanged.

### OST-393 · Every ordinary chat adds liking that never fades, which pins most close friendships at the maximum

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Ordinary chats accumulate without limit or expiry. Record them as Chatted bonds lasting ten days, with a stack cap of ten and diminishing contributions; expire and recompute bonds daily in stable order. Keep the legacy Other remainder while later slices migrate other causes. Tracking issue: [#302](https://github.com/danhicks96/ostrog-public-ci/issues/302).

**Acceptance:** Tests in `crates/hf-sim/tests/social.rs`: `a_thousand_chats_are_not_a_rescue` (1,000 talks give opinion under +0.4 from talk alone); `chatter_fades_when_talk_stops` (opinion from talk falls below +0.1 twenty days after the last talk). Done when both pass and the required ties census on seed 5 shows top-5 saturation at day 600 under 50%.

### OST-394 · Every evening at the hearth adds to every listener's opinion of the teller for ever

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Hearth tales and shared drinks increase opinion forever. Record them as SharedHearth bonds of +0.03, lasting five days with at most six stacked contributions, so evenings together remain a bounded reason for liking someone. Tracking issue: [#304](https://github.com/danhicks96/ostrog-public-ci/issues/304).

**Acceptance:** Test `crates/hf-sim/tests/culture.rs::a_season_of_hearth_evenings_is_bounded`: 60 evenings of tales give a listener under +0.15 opinion of the teller from the hearth alone. Done when the test passes.

### OST-395 · A quarrel or a fight between friends leaves no lasting mark once the next chats wash it out

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Routine talk washes away quarrels, fights, verdicts and feuds. Move those causes to explicit negative bond kinds with their proposed durations and stack caps. A feud bond persists while the feud does and is removed when it ends. Tracking issue: [#307](https://github.com/danhicks96/ostrog-public-ci/issues/307).

**Acceptance:** Tests: `crates/hf-sim/tests/social.rs::an_insult_shows_through_friendship` (two at +0.8 quarrel; for at least 2 days opinion is at least 0.15 lower, despite talking); `crates/hf-sim/tests/feuds.rs::a_feud_holds_opinion_down_while_it_lasts` (sides stay at or below their pre-feud opinion minus 0.25 for 30 days of talk, and recover after `end`). Done when both pass.

### OST-396 · Being nursed through a fever counts no more than a chat once talk has filled the scale

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Costly kindness disappears into an opinion already saturated by chatter. Give tending, teaching, rescue and making up distinct bond kinds with their proposed values, durations and caps, including a direct tending contribution as well as the existing debt. Tracking issue: [#310](https://github.com/danhicks96/ostrog-public-ci/issues/310).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::the_one_who_nursed_you_is_liked_above_the_chatterer`: patient tended 3 times by A and chatting 50 times with B ends liking A more. Done when the test passes.

### OST-397 · Opinion keeps no lasting lean from years of shared history once the recent reasons fade

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Expiring recent bonds would otherwise discard years together. Include 0.3 times the existing remembered attitude and the +0.3 kin/partner baseline when recomputing opinion, replacing the earlier opinion-fade mechanism while retaining contact and familiarity behavior. Tracking issue: [#312](https://github.com/danhicks96/ostrog-public-ci/issues/312).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::long_years_together_outlast_the_bonds`: two with 200 days of good company memories, then 30 days apart, keep opinion above +0.2; two strangers with one recent chat do not. Done when the test passes.

### OST-398 · What each kind of bond is worth between two people is a guess until measured on eight seeds

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Bond values and stack caps are provisional. Measure seeds 1-8 under all three deities for 600 days, tune the bond shape table and check the existing friendship/dislike bands. Record the proposed table, measured comparisons and digest change. Tracking issue: [#315](https://github.com/danhicks96/ostrog-public-ci/issues/315).

**Acceptance:** Test: the OST-392 to OST-397 tests pass with the tuned table. Done when the census shows, on seeds 1-8 and all three deities: top-5 ties at >= 0.995 under 15%; median living colonist with 1 to 5 ties above +0.4 ("friend" band) and at least one below -0.3 in two of three; `made_up` at least 20 per seed.

### OST-399 · A partner away for weeks or sent into exile is never missed by the one left behind

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#815](https://github.com/danhicks96/ostrog-public-ci/pull/815)

Merged in #815. Not yet in a published release.

Loved people who travel or depart are never missed. Add a Longing thought about an absent living partner, parent, child or close tie after three days; weight it by opinion and time apart, with a lower bound for partners and children. Refresh it daily in stable order without random draws. Tracking issue: [#318](https://github.com/danhicks96/ostrog-public-ci/issues/318). Intake review: Captives held away for at least three days are included; immediate reactions and rescue or ransom are separate slices.

**Acceptance:** Tests in `crates/hf-sim/tests/social.rs`: `a_partner_away_is_missed` (partner sent away 6 days: the one at home has `Longing` about them from day 4); `an_exiled_partner_is_missed_and_the_ache_lessens` (weight after 60 days less than half of day 1, never zero). Done when both pass.

### OST-400 · When someone comes home after weeks away, nobody who missed them is glad

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A return gives no joy to those who missed the traveller. On caravan and lone-journey returns, replace relevant Longing thoughts with Reunited thoughts and record at most three reunion events per return, one per pair, with real-contact stamps. Tracking issue: [#320](https://github.com/danhicks96/ostrog-public-ci/issues/320).

**Acceptance:** Test `crates/hf-sim/tests/journeys.rs::a_return_is_greeted_by_those_who_missed_them`: partner away 8 days returns; the one at home loses `Longing`, gains `Reunited`, and one `reunited` event is pushed. Done when the test passes.

### OST-401 · Journeys out of the valley are made for a dice-picked reason, never to see someone loved who went away

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Journeys have randomly selected reasons rather than following a loved person. Remember a known destination for an exile or departure, allow longing to motivate a journey to that site regardless of trait, and record the reason and the news brought home. Keep the existing travel model and provide the later aims integration point. Tracking issue: [#323](https://github.com/danhicks96/ostrog-public-ci/issues/323).

**Acceptance:** Test `crates/hf-sim/tests/journeys.rs::longing_sends_someone_to_where_the_exile_went`: a partner exiled to a known site; within 150 days of forced daily rolls the one left behind sets out "to see" them at least once. Done when the test passes and seeds 5 shows at least one such journey in 600 days.

### OST-014 · Fold repeated Catch Up details before limiting the list

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Mara (MR) · **Public PR:** [#7](https://github.com/danhicks96/ostrog-public-ci/pull/7)

The Catch Up read model folds viewer-visible events of Notable severity or higher by existing repeat keys before applying the detail cap. Named changes, raw counts and timelapse markers stay separate and unchanged. This does not wire the panel (OST-011) or complete the census (OST-013). Measure latency on a large chronicle before wiring the panel.

**Acceptance:** In a summary with many repeated suspicions and several distinct raids, the suspicions group without crowding the raids out before folding. Each folded line keeps the newest history ID as its navigation anchor, and stores its earliest and latest event ticks separately. Verify those ticks with out-of-order input, preserve distinct named changes, and check that the timelapse still receives the same raw markers.

### OST-1100 · Read what a person is seen doing without changing anything

**Milestone:** Make the inner life visible and trustworthy · **State:** In review · **Developer:** Tamsin (TS) · **Public PR:** [#690](https://github.com/danhicks96/ostrog-public-ci/pull/690)

Add a pure `ActKind` / `act_of` helper in `mind` that classifies a person's current activity as an observer could see it, with no caller wired yet. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

**Acceptance:** Three focused tests cover an observer who can see the person, one who cannot, and a sleeper; the helper changes no simulation or saved state. It must not duplicate or replace the camera tally in OST-008.

### OST-1101 · Add a Lonely thought when the social need runs low

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Tamsin (TS) · **Public PR:** [#727](https://github.com/danhicks96/ostrog-public-ci/pull/727)

Add a `Lonely` thought, appended to the thought list, that appears while an awake person's social need is low and fades when it recovers. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

**Verification.** The awake and sleeping controls, fixture migration, Catch Up ordering, breakdown ranking and enum prefix checks passed.

**Acceptance:** An awake person with a low social need gets the thought and it clears after recovery; a sleeper does not. The thought enum gains the new variant at the end, old saves load unchanged, and the Catch Up and breakdown-explanation ranking still pass.

### OST-1102 · Draw Gourmet and Tidy traits from the genome

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Tamsin (TS) · **Public PR:** [#743](https://github.com/danhicks96/ostrog-public-ci/pull/743)

Draw the Gourmet and Tidy traits from the genome so that people can have them. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

**Verification.** The 500-genome cap and determinism check, matched hauling choice and enum prefix comparison passed.

**Acceptance:** Over 500 genomes each trait appears on at least 10 people and no person carries more than the existing trait cap. Existing trait discriminants and determinism hold, and hauling responds to a matched disposition.

### OST-1103 · Mark skill milestones with a line and a thought

**Milestone:** Make the inner life visible and trustworthy · **State:** Claimed · **Developer:** Tamsin (TS) · **Public PR:** Pending

Add a daily skill-tier check that writes one history line and one positive thought per tier, backed by a saved high-water mark. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

**Acceptance:** A person crossing a tier gets exactly one line and thought; reloading a save never repeats it, and a loaded old save initialises silently.

### OST-1104 · Let a memory be about an item or a community

**Milestone:** Make the inner life visible and trustworthy · **State:** Claimed · **Developer:** Tamsin (TS) · **Public PR:** Pending

Append `Item` and `Community` subjects to memory without changing the existing ones. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

**Acceptance:** Existing subjects keep their saved positions, old saves load with the same digest, and a new subject round-trips through save and load. No feeling or gameplay consumer is added here.

### OST-1105 · Parents and grandparents are proud when a child comes of age

**Milestone:** Make the inner life visible and trustworthy · **State:** Claimed · **Developer:** Tamsin (TS) · **Public PR:** Pending

Add a pride thought, appended to the thought list, for living parents and grandparents when a child comes of age. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

**Acceptance:** A living parent and a living grandparent each get one thought, a person related by two paths gets one, and deceased or unknown kin get none. The enum order and old saves hold.

### OST-1106 · Make a witnessed death require a view of it

**Milestone:** Make the inner life visible and trustworthy · **State:** Claimed · **Developer:** Tamsin (TS) · **Public PR:** Pending

Require a SawDeath witness to be awake with a clear line of sight, not merely within ten tiles. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

**Acceptance:** A sleeper and a person behind a wall do not witness; a person with a clear view does; the victim is excluded. Keep the existing awake/line-of-sight helper and its API, and keep grief news separate (see public #313).

### OST-471 · Mark unused observation and problem kinds as reserved

**Milestone:** Make the inner life visible and trustworthy · **State:** In review · **Developer:** Tamsin (TS) · **Public PR:** [#644](https://github.com/danhicks96/ostrog-public-ci/pull/644)

This is the reserved-marking slice of the tracking issue on unused problem and observation kinds (public #189). Add a `RESERVED` list and a doc comment on each variant that nothing writes yet, naming what would wire it, plus a live/reserved table in the minds design note. Do not wire any kind, delete or reorder a variant, or change a label, save or simulation behaviour. Verify each listed variant against every current producer and consumer before listing it.

**Acceptance:** A test fails if a kind listed as reserved is also written by perception or learning. Existing tests, the enum-order check and the generated reference check pass. Saved state is unchanged.

### OST-425 · When a pairing ends, nothing remembers it: a dead or exiled former partner is just another name

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

Ending a pairing discards its personal history. Keep a bounded saved list of former partners and whether the parting came from death, leaving, exile or separation; update both partners when unpairing and use that history in later re-pairing rules. Tracking issue: [#89](https://github.com/danhicks96/ostrog-public-ci/issues/89).

**Acceptance:** Test `crates/hf-sim/tests/qa_1020_medium.rs::an_exiled_partner_is_remembered_as_former` (beside the existing `leaving_the_valley_ends_a_pairing`): after the exile path, the one left has `former` = [(exiled, tick, Exiled)] and an `Ex` tie. Done when the test and a related item's guards pass.

### OST-426 · Once paired, a couple's feeling for each other never changes, whatever passes between them

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Partners' romantic feelings do not change with their shared life. Add slow fading after five days apart, daily gains for time together or sleeping under one roof, and losses for quarrels or insults. Preserve old saves by initializing existing partners at the proposed romance baseline. Tracking issue: [#90](https://github.com/danhicks96/ostrog-public-ci/issues/90).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::partners_romance_follows_how_they_live`: a pair kept together 30 days ends higher than one kept apart 30 days; ten quarrels lower it by at least 0.4. Done when the test passes.

### OST-427 · A couple that no longer love or like each other stays paired for life

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

An unhappy couple remains paired indefinitely. After ten days of low romance and opinion, offer a disposition-weighted parting, moderated by young children. Record the separation and the different feelings of the person leaving and the person left, retaining both parents and current homes. Tracking issue: [#92](https://github.com/danhicks96/ostrog-public-ci/issues/92).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::partners_who_have_fallen_out_part`: a couple held at romance 0.1 and opinion -0.2 for 30 days parts, with `Parted` pushed, `Ex` set both ways and `Heartbroken` on the one left; a couple at romance 0.6 never parts in 200 days. Done when the test passes.

### OST-428 · Nobody strays from a cold pairing, so an unhappy couple has no story but staying together

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

An unhappy pairing offers no possibility of straying. Allow courtship outside a sufficiently cold relationship under the proposed attraction and disposition gates, excluding parents of a child under two. Keep secrecy until witnessed or told; discovery creates betrayal and accelerates the wronged partner's parting check. Tracking issue: [#93](https://github.com/danhicks96/ostrog-public-ci/issues/93).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::a_discovered_affair_strains_the_pairing`: A (partnered to B at romance 0.2) courts C; B sees it; B holds `Betrayed` about A and the couple parts within 20 days in the built case. Done when the test passes and no partnered person with romance above 0.5 toward their partner ever courts in the census.

### OST-429 · Nobody knows how often couples should part or grow jealous or stray, and none of it is counted

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Partings, jealousy and straying have no measured rates. Extend the ties census after those behaviors land, run seeds 1-8 with all three deities for 600 days, tune the constants and record proposed rates, measured comparisons and digest changes. Tracking issue: [#94](https://github.com/danhicks96/ostrog-public-ci/issues/94).

**Acceptance:** Test: the OST-425 to OST-428 tests pass with tuned constants. Done when, across seeds 1-8: partings are 5-20% of pairings; at least one jealousy episode per 200 days per seed; discovered affairs at most a third of partings; births per run within 10% of the pre-change census.

### OST-431 · An exile is felt by nobody: no system reads the "exiled" event

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#826](https://github.com/danhicks96/ostrog-public-ci/pull/826)

Merged in #826. Not yet in a published release.

Nobody reacts to an exile. Give the exiled person's kin and close ties a thought and hardship memory about the person sent away, plus grief appraised from the recorded exile event, scaling non-kin reactions by opinion. Tracking issue: [#97](https://github.com/danhicks96/ostrog-public-ci/issues/97).

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::exile_hurts_those_who_loved_them`: a built third-fight exile; the partner and a close friend hold `LovedOneExiled` and grief about the exiled; a stranger holds nothing. Done when the test passes.

### OST-432 · Those who loved an exile bear no grudge against the judge who sent them away, unless the verdict was wrong

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A correct exile leaves loved ones with no grudge against the judge or accuser. Add bounded judgement contributions proportional to love, at half strength for the accuser, reduce social deference to the judge and register torn loyalties where authority conflicts with affection. Preserve the stronger effects of wrongful verdicts. Tracking issue: [#99](https://github.com/danhicks96/ostrog-public-ci/issues/99).

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::the_partner_holds_it_against_the_judge`: after a correct exile, the partner's opinion of the judge drops by at least 0.4 and their social deference to the judge falls; a stranger's does not change. Done when the test passes.

### OST-433 · Nobody follows a partner into exile; the household simply loses one member

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A partner never chooses whether to follow an exile. Make a single seeded choice between affection and roots in children, roles and close friends. Record following or staying and the strongest reason; young children accompany the following partner. Tracking issue: [#101](https://github.com/danhicks96/ostrog-public-ci/issues/101).

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::a_partner_may_follow_into_exile`: with forced rolls, a partner with no children or roles follows (both leave, pairing kept until the edge, both `former` entries absent); a partner with two children stays and the reason names them. Done when the test passes.

### OST-434 · The partner left behind by an exile pairs again the very next morning

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A partner left behind by exile can pair again immediately. Extend the re-pairing gate to the fresh exile thought and, once former-partner history exists, the proposed twenty-day mourning interval shared with widowhood. Tracking issue: [#103](https://github.com/danhicks96/ostrog-public-ci/issues/103).

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::no_new_partner_the_week_after_an_exile`: a built exile; the partner, with a willing candidate at +1.0, does not pair for 20 days. Done when the test passes.

### OST-435 · An exile's partner pairs again within days, and nobody counts how the valley reacts

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Exile reactions have no census. Measure re-pairing delay, following, grudges against the judge after thirty days and returns. Run seeds 1-16 under all three deities for 600 days, tune the reaction constants and record a proposed decision and measured history entry. Tracking issue: [#105](https://github.com/danhicks96/ostrog-public-ci/issues/105).

**Acceptance:** Test: the OST-431 to a related item tests pass with tuned constants. Done when, over the seeds with exiles: no partner re-pairs within 20 days; half or more of the exiled's kin hold a grudge against the judge at +30 days; at least one follow per 10 partnered exiles.

### OST-437 · Every couple is equally likely to have a child: nobody wants children more or less than anyone else

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#817](https://github.com/danhicks96/ostrog-public-ci/pull/817)

Merged in #817 with its guard tests; the measured part of the acceptance is not yet recorded, so the entry stays in review.

Every eligible couple has the same chance of a child. Give each person a saved desire for children drawn from dispositions and a seeded term, modified by family events, existing children and food security. Combine the two desires while retaining the current mean chance before tuning. Tracking issue: [#111](https://github.com/danhicks96/ostrog-public-ci/issues/111).

**Acceptance:** Test `crates/hf-sim/tests/generations.rs::couples_who_want_children_have_more`: over 400 built couple-years, the top desire quartile has at least twice the births of the bottom. Done when the test passes and seed 5's births are within 15% of before (mean unchanged; a related item tunes the level).

The seed-5 comparison finished at day 600 with 19 births before the change and 20 after it (+5.26%, inside the ±15% band). The named guard also passed. [Measured acceptance](https://github.com/danhicks96/ostrog-public-ci/issues/111#issuecomment-7465327835).

### OST-438 · A couple who want a child never do anything about it: no home made ready, no staying near

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Wanting a child causes no preparation. Once aims exist, let a secure couple who both want children hold a shared time-limited aim, prepare beds and stay near camp, with a birth-chance lift and recorded fulfillment or disappointment. Tracking issue: [#113](https://github.com/danhicks96/ostrog-public-ci/issues/113).

**Acceptance:** Test `crates/hf-sim/tests/generations.rs::a_couple_wanting_a_child_holds_the_aim`: two partners at desire 0.8 and secure food get the aim within a day; it ends on a birth with a fulfilment thought. Done when the test passes.

### OST-444 · Children grow up with none of their family's friends or enemies, except through a formal feud

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Children acquire none of their parents' ordinary friends and enemies. At coming of age, inherit faint bounded contributions from the strongest parental and foster ties to living community adults. Let those contributions fade unless personal experience confirms them, and record the strongest in the coming-of-age event. Tracking issue: [#135](https://github.com/danhicks96/ostrog-public-ci/issues/135).

**Acceptance:** Test `crates/hf-sim/tests/childhood.rs::a_child_comes_of_age_with_the_family_friends`: a mother at +0.9 to A and -0.8 to B; at coming of age the child holds a positive `Inherited` bond to A and a negative one to B, both gone 130 days later if untended. Done when the test passes and the a related item census reports the share of comers-of-age holding an inherited tie.

### OST-482 · An exiled partner never once comes back to see the one they left

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Former members never visit their surviving kin. Once the off-map records exist, schedule seeded short visits by living former members, retaining their identity while they travel and visit. Record arrival and departure; visitors use ordinary needs and social behavior without becoming community workers or members. Tracking issue: [#205](https://github.com/danhicks96/ostrog-public-ci/issues/205).

**Acceptance:** New test `crates/hf-sim/tests/visitors.rs::an_exiled_partner_comes_back_to_see_their_kin`: a scenario exile whose partner stays in the valley comes back within 60 days, reaches the partner's home, talks to them, and leaves again; one with no kin left never comes. Done when the test passes and `tools/enum_order.py` passes.

### OST-483 · Nobody ever marries in from outside

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Visitors cannot become partners who join or take someone home. Permit eligible adult visitors to pair after their stay under the proposed mutual-opinion rule, then choose once whether the visitor joins or the valley partner leaves with them. Keep the destination, realm relationship and direction in recorded history. Tracking issue: [#206](https://github.com/danhicks96/ostrog-public-ci/issues/206).

**Acceptance:** New test `crates/hf-sim/tests/visitors.rs::a_visitor_who_is_courted_marries_in`: a scenario visitor and an unpartnered valley adult at opinion 0.8 each pair during the visit, and either the visitor is a member of the community afterwards or the valley adult is in `overworld.gone` bound for the visitor's site; the figure's `partner` is set. Done when the test passes and `tools/enum_order.py` passes.

### OST-603 · Couples have a third of the children the birth chances allow, and nobody can see what stops them

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Observed births are below those predicted by the nominal dice, but the blocking gate is unknown. Extract a shared read-only birth-gate helper used by births and a new census so the checks cannot drift. Count couple-days by gate and actual births on seeds 1-8 under all three deities for 600 days; report the measured cause without changing behavior. Tracking issue: [#132](https://github.com/danhicks96/ostrog-public-ci/issues/132).

**Acceptance:** Test `crates/hf-sim/tests/generations.rs::births_census_counts_a_built_couple`: a built couple, one partner aged 50, gives all days stopped at the age gate (the counting is a pub fn in `crates/hf-sim/src/systems/life.rs`, e.g. `birth_gate(w, a, b) -> Gate`, which `births` itself then calls so the two cannot drift). Done when the census table for seeds 1-8 is in the issue and fix log.

### OST-604 · Few families reach a third generation: births fall short of the people who join, on all three seeds checked

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Birth rates and crowd limits are guessed. After the shared birth census and prerequisite pairing changes, tune the base rate, crowd threshold and desire scaling on seeds 1-8 under all three deities for 600 days. Record proposed parameters, measurements and the simulation digest change. Tracking issue: [#141](https://github.com/danhicks96/ostrog-public-ci/issues/141).

**Acceptance:** Test: a sibling item to a sibling item tests pass with tuned constants. Done when, across seeds 1-8: births >= joiners per seed; >= 10 third-generation births per surviving seed; the soak's memory check still passes (`ostrog soak --opening`, seeds 1-4).

### OST-605 · Nobody measures how many families reach three generations or what passes down them

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Lineages and inherited ties are measured only outside the repository. Add a pure lineage_stats helper and ties-census counts for living people with a living grandparent, births to valley-born parents and inherited feuds, adding inherited ties once that behavior exists. Check a built three-generation family and compare measured runs with the earlier reported figures. Tracking issue: [#151](https://github.com/danhicks96/ostrog-public-ci/issues/151).

**Acceptance:** Test `crates/hf-sim/tests/generations.rs::lineage_stats_count_a_built_family`: a built grandmother, mother and child give one three-generation line. Done when the census prints the table for seeds 5-8 and seed 5's third-generation births equal the probe's 8.

### OST-901 · Count births per community, not per valley

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sol (SL) · **Public PR:** [#634](https://github.com/danhicks96/ostrog-public-ci/pull/634)

Raiders and strangers count toward the crowd rule that halves births. Count per community instead. Tracking issue: [#587](https://github.com/danhicks96/ostrog-public-ci/issues/587).

**Acceptance:** Staged community of 30 with a band of 15 near camp: births use the uncrowded chance. Focused tests and hosted CI pass.

### OST-902 · Retire the unreachable cave-in event

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sol (SL) · **Public PR:** [#635](https://github.com/danhicks96/ostrog-public-ci/pull/635)

`CaveIn` is never pushed; collapses are `Collapse`. Remove its dead arms and keep the variant for save order. Tracking issue: [#588](https://github.com/danhicks96/ostrog-public-ci/issues/588).

**Acceptance:** Existing tests build `Collapse` rows; only the definition, narration and two tables mention `CaveIn`; no digest change. Focused tests and hosted CI pass.

### OST-903 · Rain wets people outdoors; a roof or hearth dries them

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sol (SL) · **Public PR:** [#636](https://github.com/danhicks96/ostrog-public-ci/pull/636)

Add a saved wetness state per person. Nothing reads it yet. Tracking issue: [#589](https://github.com/danhicks96/ostrog-public-ci/issues/589).

**Acceptance:** After two game-hours of steady rain an outdoor person is at least 0.6 wet, an indoor one 0, and a soaked one beside a lit hearth returns to 0 within two hours. Save round-trip covers it. Focused tests and hosted CI pass.

### OST-904 · Add mood-term keys to the alive report

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sol (SL) · **Public PR:** [#638](https://github.com/danhicks96/ostrog-public-ci/pull/638)

Report what mood is made of across a colony. Report only; simulation digest unchanged. Related tracker: [#179](https://github.com/danhicks96/ostrog-public-ci/issues/179). Tracking issue: [#590](https://github.com/danhicks96/ostrog-public-ci/issues/590).

**Acceptance:** A built person's four mood terms clamp to the stored mood after one needs pass; the report prints the new keys. Focused tests and hosted CI pass.

### OST-905 · Let the last knower of a craft carve it

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sol (SL) · **Public PR:** [#639](https://github.com/danhicks96/ostrog-public-ci/pull/639)

An old or ailing sole knower of a craft their community uses carves the way of the craft before it is lost. Tracking issue: [#591](https://github.com/danhicks96/ostrog-public-ci/issues/591).

**Acceptance:** A staged community with one old smelter carves a smelting engraving within five days; with two smelters, none; old saves load with no craft. Focused tests and hosted CI pass.

### OST-906 · Gate fire sightings on line of sight

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sol (SL) · **Public PR:** [#640](https://github.com/danhicks96/ostrog-public-ci/pull/640)

A fire behind a hill is known only by sight or by smoke already observed. Tracking issue: [#592](https://github.com/danhicks96/ostrog-public-ci/issues/592).

**Acceptance:** A fire behind a wall 10 tiles off is responded to by someone with a fresh smoke observation and by no one else. This slice is gated on the smell/smoke observation being available on main. Focused tests and hosted CI pass.

### OST-907 · Do not re-form a custom from the same cause

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sol (SL) · **Public PR:** [#641](https://github.com/danhicks96/ostrog-public-ci/pull/641)

A custom for a dissolved community is formed and lapsed again every dawn. Skip dissolved communities and never re-form from an origin event that already produced one. Tracking issue: [#593](https://github.com/danhicks96/ostrog-public-ci/issues/593).

**Acceptance:** A staged split forms one custom; after everyone leaves there is exactly one formed and one lapsed row over 30 days; a new death can still found a new rest day. Focused tests and hosted CI pass.


### OST-1300 · Hold duties only once grown

**Milestone:** Keep daily life believable · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#625](https://github.com/danhicks96/ostrog-public-ci/pull/625)

`duties::daily` names a role for anyone with enough recorded minutes, so a child who forages can be listed as a forager. Hold no duty for a member who is not of age; keep counting and fading their minutes so the role arrives on their first morning of age. Observance leadership is a separate entry (OST-1301).

**Acceptance:** A six-year-old with forager minutes holds no role, no held duty and no role-taken record. The same person aged sixteen takes the role the next morning. Adults' behaviour and the existing duty tests are unchanged.

### OST-1301 · Let only someone of age lead an observance

**Milestone:** Keep daily life believable · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#626](https://github.com/danhicks96/ostrog-public-ci/pull/626)

An observance leader can currently be a child, whether chosen as the followed leader or as the devout fallback. Require the leader to be of age in both paths. Do not combine with duty gating (OST-1300) or with the burial-observance entry.

**Acceptance:** The youngest eligible age leads; a child-only community's observance lapses; an awake adult leads when present. Existing observance tests pass.

### OST-1302 · Leave a fallen shrine's material on its tile

**Milestone:** Keep daily life believable · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#627](https://github.com/danhicks96/ostrog-public-ci/pull/627)

When a worn shrine is removed the loss is recorded but no material item remains. Leave the stone or timber of the shrine on its tile. Keep the change inside the wear step.

**Acceptance:** Stone and timber shrines each leave matching material and exactly one loss record. A burned shrine leaves none, and repeated steps add no duplicate items. The simulation digest change is explained in the PR.

### OST-1303 · Do not foster a child whose parent is away with a caravan

**Milestone:** Keep daily life believable · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#628](https://github.com/danhicks96/ostrog-public-ci/pull/628)

The fostering check recognises only a parent living on the map, so a parent away with a caravan or journey is treated as gone. Count a living parent or foster who is away on a trip as present. Keep this separate from childhood age gates and from kin-first fostering.

**Acceptance:** A child whose parent is away on a staged caravan is not fostered; a dead or permanently departed parent still is. Existing fostering tests pass. Frequency of wrong fostering is reported separately, not claimed here.

### OST-1304 · Count why a house is waiting for a table

**Milestone:** Measure the simulation · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#629](https://github.com/danhicks96/ostrog-public-ci/pull/629)

Add a read-only example that reports, for each house waiting for a table, the first settlement decision that blocks it (open walls, floor-order pressure, no planks). The probe must mirror the live posting branch and change no simulation state.

**Acceptance:** Test open walls, floor-order pressure and no planks. Each house is counted once per sample, and the probe agrees with the posting branch. A short smoke run is reported before any longer run.

### OST-1305 · Census of wading steps at crossings

**Milestone:** Measure the simulation · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#630](https://github.com/danhicks96/ostrog-public-ci/pull/630)

Add a read-only census of steps taken through water, per tile and per person, using the live stepping rule and an eligible person-day denominator. It informs the crossing decision (tracked separately) and changes no movement.

**Acceptance:** A fixture with one person crossing one tile counts one step. Water-to-water steps are distinguished from entry and exit. Output states its denominator and time window. Simulation state is unchanged.

### OST-1306 · Foster an orphan to kin before whoever likes them best

**Milestone:** Keep daily life believable · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#652](https://github.com/danhicks96/ostrog-public-ci/pull/652)

Fostering picks the adult the orphan likes best. Prefer kin of the same community first: a living grandparent, then a parent's sibling, then an adult sibling. Ties go to opinion, then the lower id. Non-kin keeps the old rule. Deterministic, no new randomness. Keep this separate from the caravan-away check (OST-1303).

**Acceptance:** Each kin tier beats a better-liked non-kin adult, tiers rank in the order above, and with no kin the old choice is unchanged. The simulation digest change, if any, is explained in the PR.

### OST-1307 · Find a free seat

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#651](https://github.com/danhicks96/ostrog-public-ci/pull/651)

Stools and chairs are built, but nothing can look for a free one. Add a pure `houses::free_seat` returning the nearest finished stool or chair on the level that nobody else holds or stands on, optionally beside a table, and reachable. It reserves nothing and has no caller yet; using it is tracked separately.

**Acceptance:** Tests cover nearest-first, beside-table, a reserved seat, an occupied seat, and an unreachable seat. No simulation state changes.

### OST-1308 · Census of postings aimed at unseen targets

**Milestone:** Measure the simulation · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#666](https://github.com/danhicks96/ostrog-public-ci/pull/666)

Add a read-only example that watches each hourly planning pass and reports how many hunt and mine postings point at something nobody in the community has seen: a hunted animal not seen by any living member within two days, or a mine cell outside the explored set. It also reports the deepest level mined below home and food per head and ore in store at fixed days. It informs a later planner decision and changes no behaviour.

**Acceptance:** A test flags a hunt for an unseen animal and not for one that was seen. The probe reuses the live planner state and changes nothing. A short smoke run is reported before any long run.

### OST-1309 · Census of each house as a room

**Milestone:** Measure the simulation · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#667](https://github.com/danhicks96/ostrog-public-ci/pull/667)

Add a read-only example that reports, per house at fixed days, floor tiles, beds and sleepers, seats, tables, chests, lamps, hearths, main wall material and loose stacks on the floor, with the median and spread of floor per sleeper and fittings per sleeper. It prints the numbers a later room score will be compared against and does not depend on the room-score work in OST-1402.

**Acceptance:** A test counts a staged house exactly. The example only looks at the world and changes no state.

### OST-1310 · Read a body's moving, manipulation and sight

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#672](https://github.com/danhicks96/ostrog-public-ci/pull/672)

Add a pure `Body::capacities` that folds a body's parts and wounds into three numbers: moving, manipulation and sight. It reads the body only and changes nothing. Like the free-seat finder (OST-1307) it has no caller yet; each consumer is tracked as its own slice.

**Acceptance:** Tests cover a whole body, a damaged leg or arm and an injured eye, each lowering only its own number, and values stay in range. Simulation state and digests are unchanged.

### OST-1311 · A party that comes up hurt from the deep carries a real wound

**Milestone:** Keep daily life believable · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#673](https://github.com/danhicks96/ostrog-public-ci/pull/673)

A party that comes back up hurt from below is only marked injured for two days, with nothing to heal, scar or tend. Give each hurt member one deterministic wound (part, kind and severity drawn from a stream keyed by the seed, the taken child and the person), recorded with the cause. Do not change who is hurt or how often.

**Acceptance:** A hurt party member comes up with exactly one wound and a cause naming the child. The same seed always gives the same wounds. Saves written before this change still load. The simulation digest change is explained in the PR.

### OST-1312 · Read crow omens only when someone outdoors sees them rise

**Milestone:** Keep daily life believable · **State:** Landed · **Developer:** Ostrog CI Sim (OS) · **Public PR:** [#674](https://github.com/danhicks96/ostrog-public-ci/pull/674)

A crow omen is read wherever the crows are, whether or not anyone could see them. Read it only when someone outdoors sees the crows rise. Keep this to the crow reading and change no other omen. A behaviour measurement is reported before this merges.

**Acceptance:** Tests show an omen read with a witness outdoors, none with only indoor witnesses or nobody, and unchanged behaviour for other omens. The measurement and any digest change are stated in the PR.

### OST-900 · Count a grown tree's shade in the heat

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sol (SL) · **Public PR:** [#609](https://github.com/danhicks96/ostrog-public-ci/pull/609)

Heat wears people down the same whether they stand under a grown tree or on bare ground. Halve the excess heat for someone shaded by a mature tree. Tracking issue: [#541](https://github.com/danhicks96/ostrog-public-ci/issues/541).

**Acceptance:** Two awake people outdoors at 38 °C, one beside a mature tree and one on open ground: the shaded one's comfort is at least 0.1 higher and only the other holds `Hot`. Focused hazard tests and hosted CI pass; no save-format change.

### OST-505 · Pray over a warning once

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#668](https://github.com/danhicks96/ostrog-public-ci/pull/668)

A warning sign stays open five days and the devout set out to pray over it every few hours, so one warning sends the same person to the shrine again and again. Remember the signs each person has prayed over (bounded to 8) and do not send them for the same sign twice. Grief and loss are unchanged.

**Acceptance:** One open bad sign sends each devout member to pray once over five days; a second bad sign sends each a second time. A FIXLOG entry is added.

### OST-506 · Tell a realm story only when most sitters lack it

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#669](https://github.com/danhicks96/ostrog-public-ci/pull/669)

One newcomer in the circle is enough for the whole hearth to hear the same battle again. Count a realm story as fresh only when at least half of the other sitters lack it, and pick the story the most sitters lack.

**Acceptance:** Eight sitters, seven holding a story: it is not told that evening. With four lacking it, it is told and all four hold it. The existing stranger-tells-their-peoples-story test still passes. A FIXLOG entry is added.

### OST-165 · Read a grave once, even after the account of it is forgotten

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#660](https://github.com/danhicks96/ostrog-public-ci/pull/660)

A person keeps at most 24 accounts, and a grave reading is the first kept account to go, so the same person reads the same grave again within weeks. Give each person a bounded list (64, oldest out) of the deaths whose graves they have read, and skip those graves in the reading step. The account limit is unchanged.

**Acceptance:** A newcomer beside a grave reads it once; after 30 told accounts push the reading out, ten more hours there give no second reading. The existing "read by one who came after, and the reading can be wrong" test still passes. A FIXLOG entry is added.

### OST-136 · Show the dead in the People panel

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Story (OT) · **Public PR:** Pending

Tracking issue: [#53](https://github.com/danhicks96/ostrog-public-ci/issues/53).

The People panel lists only the living, so someone followed for years disappears on death. Add a "Remembered" tab beside "Living", filled from the simulation's list of the dead, with Inspect only and a filter (this season, this year, all).

**Acceptance:** A built list of three dead rows fills the tab with three Inspect buttons and no Follow, and the "this season" filter keeps one. A FIXLOG entry is added if behaviour changes.

### OST-130 · Count the first-days grace from the latest party

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#686](https://github.com/danhicks96/ostrog-public-ci/pull/686)

Every "first days" grace (newcomer grace, bands not yet knowing of the valley, the deity's first day, fate's settled days) counts from the first portal, so a party arriving years later would get none. Add the tick of the latest party's arrival (zero on old saves, meaning the first portal) and count those four graces from it. Calendar years keep counting from the first portal. Nothing sets the new tick yet.

**Acceptance:** With the latest arrival set to today in a world opened 400 days ago, no band sets out within four days and the calendar year is unchanged. The world digest is unchanged. A FIXLOG entry is added.

### OST-357 · Count consecutive nights on the ground

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#677](https://github.com/danhicks96/ostrog-public-ci/pull/677)

A week sleeping on the ground weighs the same as one night, because the thought is refreshed rather than stacked and nothing remembers how many nights in a row a person has slept rough. Give each person a count of consecutive rough nights (reset by a night in a bed) and make the slept-on-the-ground thought weigh a little more for each night in a row, up to a cap.

**Acceptance:** Seven rough nights in a row weigh more than one; a night in a bed resets the count. A FIXLOG entry is added and any simulation digest change is explained in the PR.

### OST-354 · Every house gets a table, two stools and a chest unasked

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The planner posts tables, stools and chests automatically. Instead leave furnishing suggestions that a person with order at least 0.6 adopts. Record a Furnish project with its adopter and retain the real production and placement chain. Tracking issue: [#130](https://github.com/danhicks96/ostrog-public-ci/issues/130). Intake review: Initially adopt for order at least 0.6 alone. The MakeFine and AteWithoutTable alternatives are added only with their defining slices; household ownership retains the stated fallback.

**Acceptance:** Test `crates/hf-sim/tests/suggestions.rs::a_table_is_built_only_when_someone_takes_it_up`. Test `suggestions.rs::an_orderly_householder_takes_up_the_table`. Done when: both pass, and `builders_census` shows furniture ≥ 90% decided by a person.

### OST-355 · Only one house is raised per colony, proposed by the best builder, not by the household that wants it

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Home proposals use a community figurehead and one community-wide construction slot. Let a household member with a relevant want propose its own home, size it for the household and record its owners. Allow one active home per household and at most two per community. Tracking issue: [#133](https://github.com/danhicks96/ostrog-public-ci/issues/133).

**Acceptance:** Test `crates/hf-sim/tests/suggestions.rs::the_one_who_took_up_the_house_sleeps_in_it`. Test `suggestions.rs::two_households_may_build_at_once_but_not_three`. Done when: both pass, and seeds 1-4 at 300 days show no rise in rough nights against today's `sleep_rough` census.

### OST-358 · After nights on the ground with no bed to be had, nobody sets about building a shelter for themselves

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Someone repeatedly sleeping rough cannot put up a shelter. Offer RaiseShelter after at least two rough nights when no free reachable bed is known, food is secure and no owned sleeping-place order is unfinished. Reuse the existing lean-to site search and post an owned material-backed construction order. Tracking issue: [#144](https://github.com/danhicks96/ostrog-public-ci/issues/144).

**Acceptance:** Test `crates/hf-sim/tests/lean_to.rs::three_nights_on_the_ground_with_logs_and_hides_at_hand_raise_a_lean_to`. Test `lean_to.rs::nobody_raises_a_lean_to_beside_a_free_bed_they_know`. Test `lean_to.rs::a_hungry_camp_gathers_food_before_poles`. Done when: all three pass, and the `sleep_rough` census on seeds 1-4 at 300 days shows rough nights at least halved.

### OST-359 · A lean-to someone built for themselves would go to whoever reaches it first that night: make it theirs

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A personally built lean-to could be used by whoever arrives first. Carry the owner of a completed sleeping-place construction order onto its structure so the own-bed and other-owner preference rules apply. Tracking issue: [#147](https://github.com/danhicks96/ostrog-public-ci/issues/147).

**Acceptance:** Test `crates/hf-sim/tests/lean_to.rs::a_lean_to_is_its_builders_bed_and_others_do_not_take_it`. Done when: it passes.

### OST-361 · Nothing shows whether people sleep in the same bed night after night, or how often a bed is taken

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The rough-sleep census does not measure habitual beds or contention. Record each sleeper and bed per night, report the share of bed-nights in each sleeper's most-used bed, distinct beds per person per ten nights, and failures caused by a taken bed. Tracking issue: [#156](https://github.com/danhicks96/ostrog-public-ci/issues/156).

**Acceptance:** Test `crates/hf-sim/tests/sleep_bed.rs::sleep_census_counts_bed_changes`, through a helper on a scripted two-night case. Done when: the census prints the baseline for seeds 1-4 at 120 days.

### OST-362 · People pass their own bed for a nearer free one, and lie in others' beds

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Sleep choice favors the nearest available bed without respecting ownership. Include the person's own bed among candidates, prefer it by a factor of 1.5, reduce another present living owner's bed to 0.25, and retain normal weight for absent or dead owners. Compose this with room quality and propose the D72 amendment. Tracking issue: [#160](https://github.com/danhicks96/ostrog-public-ci/issues/160).

**Acceptance:** Test `crates/hf-sim/tests/sleep_bed.rs::ones_own_bed_is_chosen_over_a_nearer_free_one`. Test `sleep_bed.rs::anothers_bed_is_taken_only_when_no_other_is_free`. Done when: both pass, and the OST-361 census shows ≥ 85% of bed-nights in one's own bed and "bed was taken" ≤ 1 per 100 bed-nights on seeds 1-4.

### OST-363 · The one whose name is on a house proposal gets no more of the house than anyone

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The proposer of a house has no household priority in it. Record the proposer, partner, children below coming of age and fosterling as the household at marking out, then let them claim the finished house's beds before others through the claims system. Tracking issue: [#164](https://github.com/danhicks96/ostrog-public-ci/issues/164).

**Acceptance:** Test `crates/hf-sim/tests/ownership.rs::the_proposers_household_owns_the_house_and_sleeps_in_it`. Done when: it passes.

### OST-365 · Nothing says how good anyone's home is, so pride, shame and envy have no number to compare

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Fine stone is the only home-quality input. Add a pure bounded personal home_worth reading for an owned sleeping place and roof, using the existing room statistics for space, furnishings, walls, light and carvings. Add a census of per-person values every fifty days without duplicating the room-score implementation. Tracking issue: [#194](https://github.com/danhicks96/ostrog-public-ci/issues/194).

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::a_roofed_house_with_table_and_lamps_is_worth_more_than_a_lean_to`. Test `home_worth.rs::home_worth_is_pure`. Done when: both pass and the census prints for seeds 1-4.

### OST-366 · Nobody is proud of living in a good house or ashamed of sleeping in a poor one

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A fine house and bare ground feel alike. Refresh HomeProud for worth at least 0.7, and HomePoor for worth at most 0.25 after ten days since arrival. Replace the FineHouse producer with the personal home-worth reading while retaining its saved enum variant. Tracking issue: [#208](https://github.com/danhicks96/ostrog-public-ci/issues/208).

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::a_fine_house_gives_pride_and_a_lean_to_after_ten_days_gives_shame`. Done when: it passes, and on seeds 1-4 after day 100 ≥ 10% hold each.

### OST-367 · Nobody envies a neighbour's better house

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A familiar neighbor's better home never causes envy. Add bounded, saved envy toward at most two familiar people when the worth gap reaches 0.35, with disposition-weighted daily onset, a thought and at most -0.4 opinion souring. End it when the gap closes or other causes improve opinion enough. Tracking issue: [#223](https://github.com/danhicks96/ostrog-public-ci/issues/223). Intake review: Use the reserved AIMS purpose value 63, reusing it if already defined and appending exactly that value here otherwise.

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::a_poor_sleeper_beside_a_fine_house_comes_to_envy_its_owner`. Test `home_worth.rs::envy_stops_when_the_gap_closes_and_its_souring_is_bounded`. Done when: both pass, and envy affects 2-15% of adults on seeds 1-4 after day 100.

### OST-368 · Nothing turns envy of a neighbour's house into action, such as building their own or something finer

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Envy would otherwise only sour people. Let it form OwnBed or HomeForHousehold for someone without a house, or MakeFine(carpentry) for a householder who knows the craft. The recorded cause names the envied home. Tracking issue: [#233](https://github.com/danhicks96/ostrog-public-ci/issues/233).

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::envy_of_a_better_house_becomes_a_want_to_keep_up`. Done when: it passes.

### OST-369 · Evenings are spent only at the community hearth

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Evening company gathers only at the community hearth. Offer a proud householder's table as an evening gathering place and let a nearby known friend join. After an hour together, record ordinary talk and at most one HadRound event per host per day, under the existing leisure-security gate. Tracking issue: [#238](https://github.com/danhicks96/ostrog-public-ci/issues/238).

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::a_proud_householder_has_a_friend_round_of_an_evening`. Done when: it passes.

### OST-371 · Nothing counts how long people sleep rough or what they do about it

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The sleep census lacks consecutive rough-night streaks. Track the per-person streak distribution in bands 1, 2-3, 4-7 and 8+, and the longest streak with its person. Add answer counts once the logged rough-answer chooser is available; this measurement changes no simulation state. Tracking issue: [#244](https://github.com/danhicks96/ostrog-public-ci/issues/244).

**Acceptance:** Test `crates/hf-sim/tests/sleep_bed.rs::sleep_census_counts_rough_streaks`, through the helper on a planted case. Done when: the baseline prints for seeds 1-8 at 300 days.

### OST-372 · Turned out of a bed someone else reached first, a person just gets up: remember who, and mind it a little

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

Someone turned out of a taken bed remembers neither the occupant nor the slight. Identify the earlier sleeper, lower opinion of them a little, more when the bed belongs to the rejected sleeper, and name them in the reason without adding to failure counters. Tracking issue: [#247](https://github.com/danhicks96/ostrog-public-ci/issues/247).

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::turned_out_of_a_bed_one_thinks_a_little_less_of_who_was_in_it`. Done when: it passes.

### OST-373 · There is no choice of how to answer a night on the ground

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

There is no personal choice of how to answer repeated rough nights. Add a pure deterministic Answer chooser for enduring, building, asking to share, taking a bed, sulking or leaving, using dispositions and known circumstances. Initially record only the selected answer in the Why trace; enactment belongs to later slices. Tracking issue: [#250](https://github.com/danhicks96/ostrog-public-ci/issues/250).

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::opposite_temperaments_answer_a_rough_night_differently`. Test `rough.rs::the_answer_is_the_same_at_1_and_6_threads`. Digests are unchanged. Done when: all pass.

### OST-374 · Nobody ever asks a friend with a spare bed to put them up

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Nobody asks a friend for a spare bed. Enact AskToShare by walking to a host; on acceptance grant up to five nights of hospitality, gratitude and a debt, and on refusal remember it and lower opinion. Save the guest relationship and record the outcome as AskedToShare. Tracking issue: [#252](https://github.com/danhicks96/ostrog-public-ci/issues/252).

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::a_liked_householder_with_a_free_bed_takes_in_a_friend`. Test `rough.rs::a_refusal_is_remembered`. Done when: both pass.

### OST-375 · Nobody ever sleeps in an empty bed that is someone else's

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Nobody takes another person's empty bed. Enact TakeBed while keeping ordinary ownership preferences elsewhere. When the owner finds out, record the grievance and hardship memory, and make an accusation when the owner's theft belief treats it as wrong. Record the taking event. Tracking issue: [#255](https://github.com/danhicks96/ostrog-public-ci/issues/255). Intake review: An owner reacts only after seeing the taker asleep in their bed while awake, on the same level, within eight tiles and in line of sight, or being told by a real witness at half strength. An empty bed on return supplies no identity or accusation.

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::a_cold_independent_one_sleeps_in_an_away_neighbours_bed_and_is_resented`. Test `rough.rs::an_owner_who_holds_taking_wrong_accuses`. Done when: both pass. Intake-review acceptance: Also test `rough.rs::an_owner_who_never_sees_the_taker_holds_nothing`: a taker gone before the owner returns causes no opinion change or offence.

### OST-376 · However long the nights on the ground, no member ever walks out

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Community members never walk out over prolonged rough sleeping. Enact Leave only after eight rough nights, resentment toward at least two householders, no partner or child in the community and no held role. Reuse the existing leaving path, record why, and let close ties miss the departed. Tracking issue: [#257](https://github.com/danhicks96/ostrog-public-ci/issues/257).

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::a_bitter_one_with_no_ties_walks_out_after_a_month_on_the_ground`. Test `rough.rs::a_parent_never_walks_out_over_a_bed`. Done when: both pass, and walk-outs over beds are ≤ 1 per seed per 100 days.

### OST-566 · Partners own beds in different houses and sleep apart wherever a bed is free

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Partners can own beds in different houses and cannot share one. Move a partner's claim to a free bed in the other's house, releasing the previous claim; with no free bed keep existing claims. Prefer a partner's bed and allow exactly the owning couple to share an ordinary Bed. Tracking issue: [#575](https://github.com/danhicks96/ostrog-public-ci/issues/575).

**Acceptance:** Test `crates/hf-sim/tests/ownership.rs::partners_share_a_house_and_its_beds`: partners A and B own beds in two different houses, A's house has a free bed; after the 06:30 claim step both own beds in A's house plan. A second case: A and B both choose A's one `Bed` the same night; neither gets a `PlanFailed` "the bed was taken", and both push `Slept { in_bed: true }`. Measured: not a sim change beyond sleeping places; the sibling item's census shows partners' bed-nights in one house plan. development-history entry.

### OST-567 · Children sleep in whatever free bed is nearest, even in a stranger's house while a parent's house has room

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Children claim whichever free bed is near. Give a child without an owned bed first choice of a free bed in a parent's house, using the lowest structure identifier for ties and stable agent order. Fall back to the existing habit rule when no parent owns a suitable bed. Tracking issue: [#576](https://github.com/danhicks96/ostrog-public-ci/issues/576).

**Acceptance:** Test `crates/hf-sim/tests/ownership.rs::a_child_sleeps_in_a_parents_house`: a child with no bed, the mother owning a bed in house A that has one more free bed, and a nearer free bed outside A; after the 06:30 claim step the child owns house A's free bed and not the nearer one. Measured: not a sim change beyond bed claims. development-history entry.

### OST-568 · An owned bed would stay with the dead, the departed and the long gone: release it on death, leaving, exile, a camp move or ten nights unused

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Bed claims would remain with dead, departed or long-absent owners. Release claims after death, leaving, exile or a camp move, and after ten nights unused while the owner remains in the valley. Time travelling does not count; clear the person's bed cache together with ownership and emit no event. Tracking issue: [#577](https://github.com/danhicks96/ostrog-public-ci/issues/577).

**Acceptance:** Test `crates/hf-sim/tests/ownership.rs::a_bed_left_ten_days_is_let_go_but_not_by_a_traveller`: an owner who sleeps elsewhere in the valley for 10 days has `owner == None` after the next claim step; an owner in `overworld.away` for 20 days still owns it; a dead owner's bed is unowned after the next claim step. Measured: the sibling item's census's "bed was taken" count does not rise against its baseline on seeds 1-4. development-history entry.

### OST-569 · A householder's house would go nowhere when they die: pass it to the partner, else the eldest child of age, with an Inherited line

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A house has no succession when its householder dies or leaves. Pass it to a living partner, including one temporarily away, else the eldest child of age in the valley. With no heir clear ownership; otherwise put the heir first and emit one existing Inherited event naming the house. Tracking issue: [#578](https://github.com/danhicks96/ostrog-public-ci/issues/578).

**Acceptance:** Test `crates/hf-sim/tests/ownership.rs::a_dead_householders_house_passes_to_the_partner`: the householder dies with a living partner: after the claim step `house_owners[ix][0]` is the partner and exactly one `Inherited` with `what == "the house"` is pushed. With no partner and a child of age, the child heads it; with neither, the entry is empty and no event is pushed. Measured: count of `inherited` rows whose `what` is "the house" on seeds 1-4 at 300 days, printed in the PR. development-history entry.

### OST-242 · Give a broken or short night its own thought

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#747](https://github.com/danhicks96/ostrog-public-ci/pull/747)

A sleep under six hours gave no thought, so a night cut short by cold, hunger or a raid was not felt. It now leaves a small "a broken night" thought, unless it is a nap soon after a full night.

**Acceptance:** A three-hour sleep after a day awake leaves the thought and a nap soon after a night leaves none; a FIXLOG entry records the break counts on seeds 1-4.

### OST-241 · Make a break's cost last

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#687](https://github.com/danhicks96/ostrog-public-ci/pull/687)

A breakdown and a quarrel each knock a fixed amount off mood, and the next needs pass rebuilds mood from its terms a game-minute later, so both costs vanish at once. Replace the two direct writes with a thought that decays over days, so the cost of a break is felt the next morning.

**Acceptance:** An hour after a break the person is at least 0.15 lower in mood than the same person without it. A FIXLOG entry is added and any simulation digest change is explained in the PR.

### OST-173 · Do not repeat a suspicion without new evidence

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#700](https://github.com/danhicks96/ostrog-public-ci/pull/700)

`conditions::suspect` writes "has come to suspect" every few nights for the same two people. When someone already holds a suspicion of the same person from the same kind of evidence within the last 20 days, reinforce that memory instead of writing a new event; a new kind of evidence still counts as new.

**Acceptance:** A marked sleeper and one neighbour over 15 nights give exactly one suspected event; a bite on night 16 gives a second. A FIXLOG entry is added.

### OST-1500 · Record and query unattended simulation diagnostics

**Priority:** High · **Milestone:** Verify long-running simulations · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#704](https://github.com/danhicks96/ostrog-public-ci/pull/704)

Extend the opt-in decision logger with a Flight Recorder for machine soaks and desktop debugging. Survey provides world summaries and points to anomalies; focused Trace explains actual choices, attempts, failures and outcomes with stable tick and entity references; verified Replay is a follow-up that refuses to claim equivalence on divergence or missing inputs. Local read-only queries should recover useful evidence without opening the game or loading an entire recording. Keep diagnostics separate from narrative history, the Why lens, and the camera director. Any future in-game consumer reads simulation signals independently of the recorder.

**First implementation acceptance:** From an unattended run with no person selected, reopen the output in a fresh process and recover a real decision, attempt, failure and later retry; distinguish missing evidence from a recorded absence. Report capture coverage, dropped output and retention limits. Preserve the build, seed and tick range, bound resource use, leave normal runs without a trace file, and prove equal simulation digests with diagnostics on and off. No new player-facing or gameplay behavior in the first slice.

First implementation landed. The exact-head guard recovered a decision, route attempt, failure, and retry and verified equal world and chronicle output with recording enabled and disabled. A fresh reader recovered the closed seed-77 CLI capture. Verified replay remains a follow-up.


### OST-016 · Let keepers retrieve treasured tools

**Milestone:** Make people's possessions matter · **State:** Ready · **Developer:** None · **Public PR:** None

A living keeper who knows about a reachable treasured tool on the ground can walk back and pick up that exact tool without losing its story. This first slice covers tools only. Leave an equipped tool in place and defer retrieval rather than silently replacing it. Keep this separate from changes to how workers fetch ordinary tools and from inheritance or save-format changes.

**Acceptance:** In a running simulation, a keeper with an empty tool slot walks to and recovers the exact known tool, retaining its keepsake and history. An unknown, unreachable, moved, or no-longer-owned item is not taken from the old target. When a treasured tool and an ordinary stack share a tile, a non-keeper hauling the stack takes only the ordinary goods and can still complete the work. Check an already-planned haul and ordinary tool selection so neither can take a living keeper's treasure. Use focused fixtures for these cases and standard CI.

### OST-203 · Use the bounded long-memory term in mood

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#742](https://github.com/danhicks96/ostrog-public-ci/pull/742)

Mood still added every long memory together. It now reads the bounded, fading, habituating term from OST-202.

**Acceptance:** A person with 48 routine meals renewed 200 times has a long term at most 0.2 above the same person with none; the stress and break tests still pass; a FIXLOG entry records the break counts on seeds 1-4.

### OST-204 · Average the recent-memory term in mood

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#746](https://github.com/danhicks96/ostrog-public-ci/pull/746)

The recent-memory part of mood summed ten records and could add up to +2.5. It is now a salience-weighted mean scaled to +-0.3.

**Acceptance:** Ten good meals move mood by at most +0.3, one vivid hardship among nine neutral records still moves it by at least -0.05, and a FIXLOG entry records the break counts on seeds 1-4.

### OST-205 · Let the worst need bite in mood

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#708](https://github.com/danhicks96/ostrog-public-ci/pull/708)

The needs term of mood was a plain mean of the six needs centred on half-full, so one need at zero with the rest full still read as mildly pleased. It is now centred on "fine" and the neediest need bites on its own.

**Acceptance:** A person with hunger at zero and every other need full, no memories or thoughts, has mood at most -0.3; with every need at 0.85 the needs term is mildly positive. A FIXLOG entry is added and any simulation digest change is explained in the PR.

### OST-202 · A bounded long-memory term for mood

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#726](https://github.com/danhicks96/ostrog-public-ci/pull/726)

Mood adds every long memory together with no bound, no fading and no habituation, so a routine meal eaten for years counts as much as a loss. This adds the pure function the new mood formula will call: a bounded term that weighs recent and vivid memories and tires of routine ones. Nothing calls it yet.

**Acceptance:** The term is bounded by 0.35 whatever the store size, a routine memory reinforced 200 times adds at most a twentieth of a fresh one, a vivid loss shows among many meals, and an old memory fades. Simulation digests are unchanged.

### OST-174 · Say once that someone is whispered about

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#730](https://github.com/danhicks96/ostrog-public-ci/pull/730)

A suspicion held by three neighbours reads like one held by one. When three different community members come to hold a suspicion of the same person, say it once per person per twenty days with an appended Notable `WidelySuspected` event, and not again for a fourth.

Merged in #730. The separate [600-day frequency measurement](https://github.com/danhicks96/ostrog-public-ci/issues/731#issuecomment-7465328664) recorded 701 whispers about 96 people, with no repeat gap shorter than 20 days.

**Acceptance:** Three neighbours who suspect a marked sleeper on different nights give exactly one `WidelySuspected` with a count of three, on the night of the third, and none after a fourth. The enum-order check passes and a FIXLOG entry is added.

### OST-507 · Tell a lived belief only to those who have not heard it from this teller this year

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#739](https://github.com/danhicks96/ostrog-public-ci/pull/739)

When no tale is fresh, the hearth teller tells "how they came to hold that ..." nightly to the same circle, and every retelling raises each listener's confidence in the belief. Record, per listener, which lived-belief telling they have heard from which teller and when; tell a lived belief (or the line about the other side of the portal) only when at least one other sitter has not heard it from this teller within a year, and pass the belief on only to those who had not.

**Acceptance:** Four sitters at a hearth with one event-sourced belief and no realm stories or tales: over ten evenings there is one telling of it; a newcomer who sits down on the sixth evening hears it once more; after a year it can be told again. A FIXLOG entry is added.

### OST-551 · Pin that mood's needs term reads thirst and warmth

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#735](https://github.com/danhicks96/ostrog-public-ci/pull/735)

Mood's needs term already averages all six needs and takes the lowest (it landed with the thirst and warmth fix), but no test states the issue's own acceptance. Add a guard that one empty thirst, or one empty warmth, with every other need full, puts the needs term at or below -0.3 with no memories or thoughts.

**Acceptance:** The guard passes on the current code and fails if the term goes back to four needs. A FIXLOG entry records that the behaviour was already in place.

### OST-511 · Let small children listen at the hearth and not tell

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#741](https://github.com/danhicks96/ostrog-public-ci/pull/741)

Everyone awake near the hearth sits, and any sitter can be the teller, so a four-month-old tells a realm battle. Keep children in the circle as listeners, but let only someone old enough tell: a realm story or an old-valley tale needs the older childhood stage, and a lived belief needs someone of age.

**Acceptance:** A hearth with a three-year-old who alone holds a realm story and two adults who lack it: the child tells nothing over five evenings and is among the listeners of the adults' tellings. A ten-year-old in the same place tells it. A FIXLOG entry is added.

### OST-549 · A grieving person and an angry one break differently

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#745](https://github.com/danhicks96/ostrog-public-ci/pull/745)

The kind of a breakdown ignores what the person feels. Read the cause first and weight the kind by it: anger at someone near brings a fight (else a tantrum), grief a daze, shame withdrawal or walking out, hunger a binge; with no cause the bag is untouched.

**Acceptance:** Over 20 seeds a person over the threshold with grief about a dead friend breaks into a daze at least half the time; with no cause the kind is as before. A FIXLOG entry is added.

### OST-543 · A birth gladdens the wider family

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#752](https://github.com/danhicks96/ostrog-public-ci/pull/752)

A birth gives the new thought to the parents only. Let the grandparents, the child's brothers and sisters and the parents' close friends be glad too: strongly for kin, a little for friends.

**Acceptance:** A staged birth with a living grandmother, an older brother, a friend of the mother at opinion 0.8 and a stranger: the grandmother and brother feel Joy about the child, the friend some, the stranger none. A FIXLOG entry is added.

### OST-542 · Give the awake out in the night dark a mild thought

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#756](https://github.com/danhicks96/ostrog-public-ci/pull/756)

Only below ground does the dark weigh on anyone; out of doors at night only sight shrinks. Give awake people out of doors at night, with no fire or lit light-giving structure within six tiles, a mild thought of the dark, and a little fear to one who fears it.

**Acceptance:** At 01:00 an awake person 20 tiles from the hearth holds the new thought within ten minutes; one beside a lit hearth does not; at 13:00 neither does. A FIXLOG entry is added and the enum variant is appended.

### OST-103 · Count who decided what got built

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#771](https://github.com/danhicks96/ostrog-public-ci/pull/771)

Add `crates/hf-sim/examples/builders_census.rs`. It steps an opening world and, for each structure finished (the `Built` and `HouseStage` events), records the project that caused it if any (`w.projects` with `work == Some(d)` or `site`), its proposer, and the hands who did the work. It prints the shares by kind: decided by a person, decided by nobody (the planner), and decider also built. Tracking issue: [#20](https://github.com/danhicks96/ostrog-public-ci/issues/20). Reads only; no simulation change.

**Verification.** The planted table test passed. The merged PR records the 60-day baseline for seeds 1–4.

**Acceptance:** `crates/hf-sim/tests/projects.rs::builders_census_sees_a_planner_table_as_undecided` passes through the census helper on a planted house, and the census prints today's baseline on seeds 1-4.

### OST-908 · Combat nerve reads pain, not raw wound severity

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Systems (OS) · **Public PR:** [#775](https://github.com/danhicks96/ostrog-public-ci/pull/775)

`Body::pain(now, tended_until)` is the one agreed number for how much hurts: each wound weighed by its kind and depth, eased by treatment and tending, plus illness and lasting harm. Combat's `nerve` still sums raw wound severities, so a splinted or tended person loses as much nerve as one left bleeding. Make `nerve` (for people) read `pain` instead of `battered`, keeping `battered` for the felling rule and for creatures.

**Verification.** The treatment test passed. The [fix log](history/FIXLOG.md) records the change in how treatment affects nerve.

**Acceptance:** `crates/hf-sim/tests/combat.rs::treatment_steadies_the_nerve` shows two people with the same open wound where the treated one has more nerve, and an unwounded person's nerve is unchanged. `docs/history/FIXLOG.md` has an entry.

### OST-134 · Tally "nothing to gather" failures by goal and how old the forager's knowledge was

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#779](https://github.com/danhicks96/ostrog-public-ci/pull/779)

Two foragers racing for one bush explained about a third of the bare-bush failures in an earlier fix; the rest were left undiagnosed. Extend `crates/hf-sim/examples/plan_failed.rs` so that at each foraging start it records the forager's knowledge of that plant (the goal that sent them, how old the entry is, whether the plant was already bare when chosen, whether it went bare on the way, whether someone else picked it since they last saw it, and the season seen against the season now) and prints failures by goal and age bucket. Reads only; no simulation change. Tracking issue: [#51](https://github.com/danhicks96/ostrog-public-ci/issues/51).

**Acceptance:** The example prints the table on seeds 3 and 8 for 200 days, and the table is pasted into the tracking issue and a `docs/history/FIXLOG.md` entry.

### OST-133 · Find out why six leavers stood on one tile for 38 hours and died of thirst

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#783](https://github.com/danhicks96/ostrog-public-ci/pull/783)

The read-only probe and FIXLOG entry merged in #783. Its two transient waits were at z 2, with a walkable and reachable target and no remembered path failure. The reported six-person z-3 stall did not reproduce. The cause of the original event still needs its matching checkpoint or revision.

Tracking issue: #49 (OST-132, slice OST-133). In seed 6 (Relentless) on day 100, six people who had set out to leave the valley stood at one tile for 38 hours and died of thirst, while six others reached the east edge. Reproduce it with a probe example, then record which of three causes held: (a) the straight-line edge target is unreachable and the failed path is remembered, (b) every path crossed water over the head during the flood, or (c) the higher ground they fled to is a ledge whose way down was cut. Reads only; no simulation change.

**Acceptance:** A probe example prints, for each leaver at day 100 to 102, their tile, path state and whether `path_agent_to` fails and why. A `docs/history/FIXLOG.md` entry names the cause. The fixes stay as the later slices of #49.

### OST-1313 · Someone leaving the valley still drinks, eats and sleeps when a need turns critical

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#785](https://github.com/danhicks96/ostrog-public-ci/pull/785)

The focused need-and-departure guard landed in #785. The newer interruption and edge-poll cases are tracked separately in #960 and #966. The umbrella measurement remains open.

Tracking issue: #49 (the second slice). `society::leavers` walks someone leaving with no community, and `decide::step` skips them entirely (`crates/hf-sim/src/systems/decide.rs`, the `a.leaving && a.community.is_none()` check), so they never choose to drink, eat or sleep whatever their needs. In the report behind #49, six people leaving on seed 6 died of thirst on one tile. Let a leaver with a critical need (thirst, hunger, exhaustion) decide for that need and then go on walking, without bringing back the old problem of a hurt raider wandering inland from the edge. Note: an earlier draft of this fix was held because its drinking guard did not establish a successful departure, so the departure itself must be checked as well as the drinking.

**Acceptance:** A test in `crates/hf-sim/tests/` stages a leaver with critical thirst and water in reach, and shows that they drink and then still leave the valley; a hurt leaver with no critical need still does not wander inland. `docs/history/FIXLOG.md` has an entry.

### OST-1314 · The night watch can be kept by the same two people while strangers camp

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#790](https://github.com/danhicks96/ostrog-public-ci/pull/790)

Tracking issue: #788. On seed 7, after OST-1313, six nights of the hungry-neighbour scenario (`nights_with_strangers` in `crates/hf-sim/tests/threats.rs`) were watched by only two different people and no alarm was raised; on main the same seed gave four watchers and three alarms. Find out from a run of seed 7 who was named each night and why the others were not, decide whether the pass-round rule or the test is at fault, fix that one, and sweep seeds 1-10 in the tests rather than three chosen ones.

**Acceptance:** The pass-round test sweeps seeds 1-10 and passes, with the alarm assertion held across the sweep rather than per seed. `docs/history/FIXLOG.md` has an entry.

### OST-1315 · Someone leaving the valley heads for an edge tile they can reach

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#803](https://github.com/danhicks96/ostrog-public-ci/pull/803)

The guarded reachable-edge change merged in #803. Both the blocked-nearest and open-nearest cases are in `crates/hf-sim/tests/leavers.rs`.

Tracking issue: #49 (a slice). `society::leavers` aims each person leaving the valley at the nearest of four straight-line edge points on the surface (`crates/hf-sim/src/systems/society.rs`, the `target` in `leavers`). If that tile is water, a ledge or otherwise not joined to where they stand, the walk fails, the failure is remembered, and the same target is tried again 200 ticks later, so they stand still. Aim them instead at the nearest edge tile they can reach, using `expedition::edge_tile` for each of the four sides from where they stand, and keep the straight-line target only when no side has one.

**Acceptance:** A test in `crates/hf-sim/tests/society.rs` stages a leaver whose straight-line edge tile is unreachable (water across the nearest side) and shows they reach a different edge and leave the valley; a leaver whose nearest edge is open still takes that edge. `docs/history/FIXLOG.md` has an entry.

### OST-1316 · Someone leaving the valley with no way out turns back after a day

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#803](https://github.com/danhicks96/ostrog-public-ci/pull/803)

The guarded one-day turnback merged in #803.

Tracking issue: #49 (a slice). A leaver whose every route to an edge fails stood where they were for ever. After a day of failed checks they now stop leaving and settle down, with a line on record.

**Acceptance:** `crates/hf-sim/tests/leavers.rs::a_leaver_with_no_way_out_turns_back_and_stays` rings a leaver in deep water and shows they stop leaving within a day and a half. `docs/history/FIXLOG.md` has an entry.

### OST-1317 · A small child does not walk off the map alone

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#911](https://github.com/danhicks96/ostrog-public-ci/pull/911)

The original guard landed in #803. The stricter same-level, nearby-parent escort rule and its tests landed in #911.

Tracking issue: #49 (a slice). A child with no community stood at the edge of the map and left, even when no parent was leaving with them. A child at the edge with no leaving parent now stays.

**Acceptance:** `crates/hf-sim/tests/leavers.rs::a_small_child_does_not_walk_off_alone` shows a child beside a leaving parent goes and one without stays. `docs/history/FIXLOG.md` has an entry.

### OST-539 · Iruthi saw strangers camped at dawn and that night they took from the stores while all slept

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#778](https://github.com/danhicks96/ostrog-public-ci/pull/778)

**Tracking issue:** [#530](https://github.com/danhicks96/ostrog-public-ci/issues/530)

**Verification.** The [full-hour check](https://github.com/danhicks96/ostrog-public-ci/issues/530#issuecomment-7685575236) still recorded a theft after the alarm when the raider started on the stockpile. Keep the existing acceptance below.

Raiders take from the stores at night while everyone sleeps, and nobody is ever awake on purpose. When a camped band is sighted near home, or the stores were raided in the last two days, the community names a watcher from the grown, rested members (the one who has watched least), who sits up beside the stockpile until 02:00, and a second one takes it to 06:00. A watcher who sees a raider or a drawn beast near the stores raises an alarm: the sleepers nearby wake and that raid fails. Colonists decide; the player gives no orders.

**Acceptance:** With a sighted camped band one named member is awake beside the stockpile at 23:00; a raider sent at 00:30 triggers one alarm, nearby sleepers wake and no raid follows that hour; with no band about nobody watches; over six nights at least four different members watch. A FIXLOG entry is added and any enum variant is appended.

### OST-835 · Nobody has a reputation: no one is known for anything, whatever they have done in the valley

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#781](https://github.com/danhicks96/ostrog-public-ci/pull/781)

**Tracking issue:** [#327](https://github.com/danhicks96/ostrog-public-ci/issues/327)

**Verification.** The [storage check](https://github.com/danhicks96/ostrog-public-ci/issues/327#issuecomment-7685592753) covers witness memory, fading, bounded records and an absent save field. The wider issue remains open for decisions and long-run measurements.

Nobody has a reputation: the only function that would compute one is never called. This slice keeps, for each person, a short record of what they have seen or heard others do ("known for"), fed from deeds already evented, and fading with time. It is held per observer, never as world truth, and no decision reads it yet. Talk, the judge, the inspect panel and the hearth tales (OST-546) build on it as later slices.

**Acceptance:** A person who sees a deed of another in their community holds a "known for" entry about them with a strength and the tick it was last reinforced; entries fade over days and are dropped when faint; the record is small and bounded; old saves load with none; a guard test shows a witnessed deed is held by the witness and not by someone far away, and that it fades. A FIXLOG entry is added.

### OST-546 · A teller at the hearth tells what a dead member of the valley was known for

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#787](https://github.com/danhicks96/ostrog-public-ci/pull/787)

**Tracking issue:** #539

Thirty years of hearth tales and not one is about the valley's own dead. With the fading record of what people are known for now kept (OST-835), a hearth evening gains a third source: a teller who holds something about a member of their community who has died, told to a listener who does not hold it, scored between a fresh tale and a lived belief. Telling it gives the listener the entry and records a plain hearth tale ("how <name> ..."); the same teller does not tell the same person's tale twice within twenty days. No new event kind. The player gives no orders.

**Acceptance:** In a staged community where one person holds a deed about a dead member and two listeners do not, at the next hearth evening the teller tells it, both listeners hold the entry, and the tale names the dead person; the same teller does not repeat it within twenty days. A FIXLOG entry is added.

### OST-548 · A brawl between neighbours is felt by those who saw it

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#793](https://github.com/danhicks96/ostrog-public-ci/pull/793)

**Tracking issue:** #557

Merged in #793. Not yet in a published release.

Onlookers of a fight between two people of the valley feel nothing today: the timid and the young are afraid, a friend of the one struck is angry at the one who struck, and everyone else, or out of sight, feels nothing.

**Acceptance:** A staged brawl leaves the cautious onlooker afraid and the victim's friend angry; the striker's friend and an onlooker out of sight feel nothing.

### OST-572 · A known healer is believed sooner

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#793](https://github.com/danhicks96/ostrog-public-ci/pull/793)

**Tracking issue:** #581

Merged in #793. Not yet in a published release.

Trust in a teller's word gains a term from what the listener has themselves seen or heard of the teller (the known-for record), so someone watched healing is believed a little sooner.

**Acceptance:** Two listeners alike in opinion and familiarity, base trust under the belief bar: the one holding a known-for record of the teller trusts them over the bar and the other does not.

### OST-878 · Decided: a verdict is given at a hearing at the hearth, and amends are work owed (amends D48)

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1370](https://github.com/danhicks96/ostrog-public-ci/pull/1370)

**Tracking issue:** #445

Under D48 a verdict is one call at 18:15 with nobody gathered, and amends are only an opinion change: all 325 verdicts in five 700-day runs came at 18:15, and none of the 164 "to make amends" was followed by anything done. Recommended for the maintainer, as one DECISIONS row amending D48: the verdict is given at an evening hearing at the hearth once the judge and the accused are there, with the accuser and witnesses called, and amends are work owed (three loads carried for the wronged, or one thing of one's own given, within three days) before the grudge eases. Part of OST-871.

**Acceptance:** The maintainer's answers recorded as a DECISIONS.md row and in the tracking issue. No code in this slice; not a sim change.

### OST-879 · Count siege days with two host members at the wall and record automatic ransom delivery (amends D47)

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1373](https://github.com/danhicks96/ostrog-public-ci/pull/1373)

**Tracking issue:** #446

Under D47 a siege wall is knocked down by the calendar at noon once the host has camped `batter_days`, and a ransom appears as meals at the community's home: seed 5 had 62 sieges, the five 700-day runs had no `wall_broken` row, and 88 ransoms all came at 05:00 with nobody carrying the food. The maintainer chose options 1b and 2b in #446. Count a day only when at least two host members are at the wall. Keep automatic ransom payment and record a delivery event when the meals arrive. Part of OST-871.

**Acceptance:** The maintainer's answers recorded as a DECISIONS.md row and in the tracking issue. No code in this slice; not a sim change.

## Waiting on code or measurement

### OST-104 · The feed never says who decided to build something

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** None

The feed says a house was marked out and its walls went up, but never who decided to build it. Append `EventKind::TookUp { agent, what, because }` where a suggestion is adopted (`systems/projects.rs`), Notable for homes and Minor otherwise, with a line in `view/narrate.rs` such as "Rossa took up building a table for the house: tired of eating on the ground." Tracking issue: [#21](https://github.com/danhicks96/ostrog-public-ci/issues/21).

**Dependencies:** planner suggestions that a person can adopt. The existing `Proposed` event already narrates every project at Notable ("X wants <what>: <because>"), so `TookUp` would duplicate it or have nowhere to fire until suggestions with adopters exist.

**Acceptance:** `crates/hf-sim/tests/narrate_aims.rs::taking_up_a_suggestion_is_told_with_its_reason` passes. `tools/enum_order.py` passes (the variant is appended).

### OST-1200 · Count a drought as blocking storms as well as rain

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sage (SG) · **Public PR:** [#632](https://github.com/danhicks96/ostrog-public-ci/pull/632)

A drought clears rain but lets storms through. Make it clear storms too. Tracking issue: [#545](https://github.com/danhicks96/ostrog-public-ci/issues/545).

**Acceptance:** With a drought spell active on an hour the unforced weather would make a storm, the weather reads `Clear` and rainfall is 0. Focused spell tests and hosted CI pass; no save-format change.

### OST-1000 · List what happened in one colony year

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Wren (WN) · **Public PR:** [#585](https://github.com/danhicks96/ostrog-public-ci/pull/585)

Add a read-only history query that returns the notable-or-worse events of one colony year, in the order they happened, that the viewer is allowed to know about. Repeated events are folded the same way the history and Catch Up read models fold them. This is a Rust read model only: no bridge, client panel or media change, and no simulation change. It is separate from the Catch Up folding in OST-014 and the panel in OST-011.

**Acceptance:** Stage deaths across several years plus many repeated suspicions in one year. The year query returns only that year's events, oldest first, with the repeats folded to one line, and pages deterministically. Check the first and last tick of the year, a negative year (empty), and a page past the end. Say in the result whether the total counts folded lines or raw rows, and keep rows about undiscovered people out.

### OST-1001 · Show a cohesion word on the community line

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Wren (WN) · **Public PR:** [#622](https://github.com/danhicks96/ostrog-public-ci/pull/622)

Show a short word for how united a community is on the HUD community line, using the community's existing cohesion number. Keep the raw number available. This is a display of the current state, not a forecast, unless a reading before a split can be shown.

**Acceptance:** Check the exact boundary values between words, and that the HUD still shows the raw state. A client or bridge test shows the word for a stable and a divided community. Do not claim advance warning of a split unless the word is shown to change before it.

### OST-1002 · Take the mood word from the simulation

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Wren (WN) · **Public PR:** [#623](https://github.com/danhicks96/ostrog-public-ci/pull/623)

The inspect panel works out its mood word in client script. Have the simulation supply the existing mood label and the shared strain threshold, and let the client show what it is sent. Keep the simulation's behavior unchanged.

**Acceptance:** Check every threshold edge, the client fallback when no word is sent, and that a run's digest is unchanged. Compare against the landed breakdown explanation (OST-005) before touching the shared strain code.

### OST-1003 · Follow a record line's chain of recorded causes

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Wren (WN) · **Public PR:** [#624](https://github.com/danhicks96/ostrog-public-ci/pull/624)

Add a viewer page that follows a history line back through its recorded causes, one step at a time, beyond the single-step explanation that exists today. Do not duplicate or replace the one-step explanation (OST-005).

**Acceptance:** The walk is bounded, shows only causes the viewer may know, and says plainly when a cause is missing rather than claiming there is none. Staged fixtures cover a long chain, a missing record and a hidden person. Keep screenshots and planning notes out of the source change.

**Known gap:** the History "why?" link and the Legends page have not been run in the Godot client; that check is waived for this change and left as a follow-up.

### OST-003 · Compare long-run camera coverage

**State:** Ready · **Developer:** None · **Public PR:** None

**Dependencies:** A candidate ref with the major-event scoring change (OST-001), and working camera-coverage instrumentation (OST-004) available on both baseline and candidate refs. This comparison can run before merge or release once those refs are available.

**Acceptance:** On matched seeds 1–5 over 700 game-days, report total and missed major deaths before and after the scoring change, with the same camera sampling and missed-event definition. Report both per-seed counts and the pooled share. A run with no qualifying deaths has no share; do not count it as zero misses. Record the compared refs.

### OST-1201 · Keep a feud alive while its only holder is on a journey

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sage (SG) · **Public PR:** [#621](https://github.com/danhicks96/ostrog-public-ci/pull/621)

Feuds end while their only holder is on a journey. Count people away as still holding it. Tracking issue: [#547](https://github.com/danhicks96/ostrog-public-ci/issues/547).

**Acceptance:** The only holder of one side leaves on a six-day journey: the feud is still running on their return and neither an inheritance nor an end event was recorded. Controls for a dead or disowned holder still end the feud. Focused feud tests and hosted CI pass.

### OST-007 · Keep local bodies visible after reload

**Milestone:** Preserve what the viewer sees across saves · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Dependencies:** The reviewed read model in OST-006 must be available to the client integration. Use one implementation lane for reload and lifetime handling.

**Acceptance:** Load a seeded scene containing a local unburied body through the running client and verify it remains at the recorded tile. Verify a local unrested body is still visible after ten game-days and disappears when its condition is removed. Off-map and already buried deaths do not reappear; a new world does not inherit bodies.

### OST-1202 · Do not offer a bed in a flood's way to a tired sleeper

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sage (SG) · **Public PR:** [#613](https://github.com/danhicks96/ostrog-public-ci/pull/613)

Tired people are offered beds in a flood's way and collapse instead. Skip those beds. Tracking issue: [#549](https://github.com/danhicks96/ostrog-public-ci/issues/549).

**Acceptance:** A staged camp of six whose beds lie by a pond in spate, awake since morning and tired in the evening: all six are asleep away from flood water without an exhaustion event. A safe bed is still preferred over the ground. Existing flood tests and hosted CI pass; no save-format change.

### OST-009 · Sample camera coverage during headless runs

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Dependencies:** The frame tally in OST-008 and headless tally/report output must be available. Integrate the missed-event metric in OST-004 without starting a duplicate implementation. Tracking how often a frame contains a notable event is a separate measure from how many major events were missed.

**Acceptance:** At a fixed stride of 600 ticks, a two-day run records 96 camera samples. A staged notable event counts while current and in frame, but not after expiry or outside the frame. Report each metric with its own denominator. Matching runs with and without observation have the same simulation digest.

### OST-1203 · Keep a role until a challenger has led for several mornings

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sage (SG) · **Public PR:** [#614](https://github.com/danhicks96/ostrog-public-ci/pull/614)

Roles flip daily when two duties are close. Add a margin and a three-morning hold. Tracking issue: [#551](https://github.com/danhicks96/ostrog-public-ci/issues/551).

**Acceptance:** A person with 300 forage minutes and 280 haul minutes who hauls one extra day keeps the forager role. After three days of hauling that put haul minutes 30% ahead, they become a hauler with one role event. Existing duty tests and hosted CI pass; old saves load.

### OST-011 · Give Catch Up its own panel

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Iris (IV) · **Public PR:** [#650](https://github.com/danhicks96/ostrog-public-ci/pull/650)

**Dependencies:** Met. Readable counts landed in OST-010 ([#526](https://github.com/danhicks96/ostrog-public-ci/pull/526)) and folded details in OST-014 ([#7](https://github.com/danhicks96/ostrog-public-ci/pull/7)). Use the named-change read model already available. Keep the raw `counts` unchanged.

**Acceptance:** With two named changes and three folded lines, Catch Up renders the headline and named changes before the folded details. Opening History does not close or replace Catch Up. Check the result after an away period in the running client.

**Follow-up (open):** the headless client tests and the Rust card test cover ordering, placement and History opening beside Catch Up. The check in a running desktop client after a real away period has not been done and stays open until someone does it on a desktop client.

### OST-1204 · Let tools left at an abandoned camp teach their craft

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sage (SG) · **Public PR:** [#612](https://github.com/danhicks96/ostrog-public-ci/pull/612)

Left-behind tools keep their maker but not their craft. Make them teach it. Tracking issue: [#553](https://github.com/danhicks96/ostrog-public-ci/issues/553).

**Acceptance:** A community with a smith-made iron tool on its floor moves camp: the tool teaches smithing, a curious member of another community can study it and learn smithing, and food left behind teaches nothing. Existing left-site tests and hosted CI pass; no save-format change.

### OST-012 · Open Catch Up without relying on window focus

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Iris (IV) · **Public PR:** [#657](https://github.com/danhicks96/ostrog-public-ci/pull/657)

**Dependencies:** Met. The independent panel landed in OST-011 ([#650](https://github.com/danhicks96/ostrog-public-ci/pull/650)). Keep idle-return behavior and the manual control in one client lane to avoid conflicting controller edits.

**Acceptance:** With the proposed 300-second default, test 299, 300 and 301 seconds: the return opens Catch Up only after more than 300 seconds and only with news, meaning a viewer-visible named change or notable line. Retain the focus trigger. A click opens the panel and selects a time span. Place qualifying rows just before, at and after midnight and a five-day season boundary, then assert which rows each span returns. Previous-day ranges exclude the new day; the current day and season include their boundary row. At tick zero, a qualifying row at tick zero is included in the current day and season, with no underflow or invented previous day. Confirm on a second-screen client without pausing play.

### OST-1205 · Post a cooking pot beside a hearth that is cooked at

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Sage (SG) · **Public PR:** [#637](https://github.com/danhicks96/ostrog-public-ci/pull/637)

Hearths are cooked at but never get a pot. Post one from a stored vessel. Tracking issue: [#596](https://github.com/danhicks96/ostrog-public-ci/issues/596).

**Acceptance:** A hearth with a cook order and a vessel in store gets one pot order, once; with no vessel, none; a finished or open pot order within a tile prevents another. Focused tests and hosted CI pass; no save-format change.

### OST-013 · Check that Catch Up preserves important events

**Milestone:** Make important events easier to follow · **State:** Claimed · **Developer:** Ostrog CI (OC) · **Public PR:** None

**Dependencies:** Met. The folded details landed in OST-014 ([#7](https://github.com/danhicks96/ostrog-public-ci/pull/7)) and the card that shows them in OST-011 ([#650](https://github.com/danhicks96/ostrog-public-ci/pull/650)); the census uses that same card. Fixture design may inform the eventual implementation, but it is not a separate claim: the acceptance fixture must exercise the same folded summary used by the census.

**Acceptance:** Compare each eight-hour window against the chronicle in a matched census of eight seeds, three deities and 120 game-days per run. Compare only qualifying deaths, births, pairings, arrivals and departures the viewer is allowed to know. A qualifying departure is a `left` event, not a caravan setting out. Each qualifying event is represented by name. The census checks whether any event kind takes more than three lines in the folded notable details; report violations rather than adding a second cap to OST-014. Never hide a named change to satisfy this check. Report missing events, violating kinds and affected windows, not just an aggregate percentage.

Follow-up [#722](https://github.com/danhicks96/ostrog-public-ci/issues/722): cap the player card at three detail lines per kind, including the rollup. Compare the displayed counts before and after without changing the census's uncapped fold or the named-change list. Its four-seed, 30-day comparison is separate from the full OST-013 census above.

**Census result (19 December, `catch_up_census` built from `main` `82438f00`).** Eight seeds, three deities (Aun, Hask, Mirre), 120 game-days, 8-hour windows, detail limit 12: 24 runs, 8,640 windows. **Missing events: none.** All 1,394 qualifying rows (Aun 380, Hask 524, Mirre 490: deaths, births, pairings, arrivals and `left` departures the viewer may know) are represented by name; none is unnamed. **Displayed windows with more than three lines of one kind: none** (the 12-line cap holds). **Before the cap**, 1,544 windows would have crowded one kind past three lines (Aun 343, Hask 615, Mirre 586; 2,152 window/kind rows). Violating kinds, by windows (worst lines in one window): `chose` 487 (31), `quarrelled` 391 (14), `mined` 194 (8), `wounded` 160 (53), `high_water` 148 (9), `house_stage` 128 (4), `suspected` 103 (8), `starving` 78 (15), `raised_alarm` 75 (112), `fought` 66 (49), `parched` 63 (27), `hunted` 56 (8), `tended` 36 (25), `hearth_tale` 28 (6), `exhausted` 26 (12); another thirty-three kinds each in under a dozen windows (forty-eight kinds in all). The heaviest window is `raised_alarm`, 112 lines in one window (Mirre seed 6, the window ending at tick 292040400). Per run, qualifying rows by seed 1 to 8: Aun 42, 54, 44, 44, 46, 49, 46, 55; Hask 38, 49, 74, 49, 64, 103, 94, 53; Mirre 46, 56, 75, 59, 66, 49, 49, 90. The entry stays Claimed until the maintainer says where the full per-window listing goes.

### OST-1400 · Name three stages of childhood

**Milestone:** Fill in the living world · **State:** Landed · **Developer:** Marlow (ML) · **Public PR:** [#616](https://github.com/danhicks96/ostrog-public-ci/pull/616)

Add an infant, small-child and older-child answer to how far along a child is, with two helpers for later behaviour gates. Decision D101 already records the ages: infant under 2, small under 7, grown at 15 (human years), scaled by each kind's maturity. This is a read-only helper: no caller, no saved field, no behaviour change. The age of authority (16) stays a separate rule.

**Acceptance:** Pin the boundaries exactly for a human (1.99, 2.0, 6.99, 7.0 years) and for a kind that matures at 30, and show that a grown person returns no stage. Check both helpers on each stage. The generated reference and simulation digests are unchanged.

### OST-1401 · Add a threat pacing census example

**Milestone:** Fill in the living world · **State:** Landed · **Developer:** Marlow (ML) · **Public PR:** [#617](https://github.com/danhicks96/ostrog-public-ci/pull/617)

Add a read-only example that prints one CSV row per 100 game-days of band set-outs, hosts besieging, portions raided, endings by kind, deaths not of old age and the longest gap from an ending to the next arrival, so storyteller changes can be measured before and after. No simulation change and no threat tuning.

**Acceptance:** A unit test covers block boundaries, a gap that crosses a block, band set-out versus host besieging labelled apart, and a person who died while away or removed. The first slice does not run the seeds 1-8, three-engine, 600-day baseline; that needs its own authorisation.

### OST-1402 · Score a house as a room

**Milestone:** Fill in the living world · **State:** Landed · **Developer:** Marlow (ML) · **Public PR:** [#618](https://github.com/danhicks96/ostrog-public-ci/pull/618)

Add a pure room statistic for a house plan: space per sleeper, furnishing, light, beauty and clutter, folded into one bounded impressiveness number. Nothing calls it, and dirt stays zero until a dirt source exists. Do not wire a consumer, home valuation or the body provenance work in OST-006.

**Acceptance:** A bare hut scores below a furnished house. Cover laid ground floors and upper floors, an inactive lamp that gives no light, loose clutter and bodies awaiting rites, and a figurine or carving. The generated reference check passes and simulation state is unchanged.

### OST-1403 · Find one tile for a lean-to

**Milestone:** Fill in the living world · **State:** Landed · **Developer:** Marlow (ML) · **Public PR:** [#619](https://github.com/danhicks96/ostrog-public-ci/pull/619)

Add a pure search for the nearest suitable single tile within 12 tiles of home where one person could put up a lean-to. The tile must be flat, walkable, dry, unbuilt, not ordered, outside house plans and the palisade, and not a place the person fears. Nothing calls it. This shares `houses.rs` with OST-1402, so the two land one after the other.

**Acceptance:** Cover each exclusion, the tie order (the same world always gives the same tile), a remembered hurt that moves the site, and no candidate at all. Keep the caller for a later slice. Simulation digests are unchanged.

### OST-1404 · Let wild plants read their ground

**Milestone:** Fill in the living world · **State:** Landed · **Developer:** Marlow (ML) · **Public PR:** [#620](https://github.com/danhicks96/ostrog-public-ci/pull/620)

Wild, non-crop plants currently grow at the weather's rate alone. Make them read ground, nearby water, shade from a mature tree, and crowding the way crops already read ground, reusing the existing crop ground table. This changes plant growth, so it is a gameplay change, not a refactor.

**Acceptance:** A bush on poor ground in shade grows slower than one on wet meadow; trees read ground and crowding only; dead wood does not count as a crowd. State the decision row. The browse and grazer comparison (seeds 1-5, 700 days) is not part of the first slice and is reported as not run unless authorised.

### OST-867 · Find which activities the client draws distinguishably

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#684](https://github.com/danhicks96/ostrog-public-ci/pull/684)

Read the client's pose and emote choice for people and list, per `Activity` name and per work plan kind, what is drawn. Write the result as a `READABLE` table in `crates/hf-sim/src/view/alive.rs`, with a comment naming the client file. Anything the client draws as plain standing counts as standing whatever the sim calls it. Tracking issue: [#417](https://github.com/danhicks96/ostrog-public-ci/issues/417).

**Acceptance:** The table lists every `Activity::name()` value and every work plan kind with the client's pose. The existing glance tests still pass. Simulation state is unchanged.

### OST-868 · Run the camera director headlessly in the alive soak

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#691](https://github.com/danhicks96/ostrog-public-ci/pull/691)

Add `soak --alive`: feed the director the same events and suggestions the bridge does, sample the glance at a fixed stride of 600 ticks (no rng), and print the alive report's keys as `ALIVE key value` lines. The per-person glance keys (`glance_readable`, `glance_standing`, `glance_eventful`) do not exist yet and are not part of this entry; they come later and read the table in OST-867. Tracking issue: [#420](https://github.com/danhicks96/ostrog-public-ci/issues/420). Builds on the existing glance tally in OST-008; do not duplicate it.

**Acceptance:** A watched run samples the camera once per 600 ticks. A world stepped with the observation has the same digest as one without. `ostrog soak --alive` prints the existing alive keys, including the `glance_missed_major` ones.

### OST-864 · Count how many feed lines a day are the same news again

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#714](https://github.com/danhicks96/ostrog-public-ci/pull/714)

Extend the alive report with, per game-day, the number of lines that reach the feed at notable or above, the number after folding, and the top fold keys. Tracking issue: [#408](https://github.com/danhicks96/ostrog-public-ci/issues/408). Uses the existing `view::known::told` and `view::fold::fold`.

**Verification.** The two-day seed 1 check printed both daily feed keys. The original PR explicitly lists the full 300-day matrix as outstanding.

**Acceptance:** `ostrog soak --alive` prints `feed_lines_day` and `feed_folded_day`. Baseline and folded counts per day are reported for seeds 1-8 and all three deities over 300 days, or the report says which were not run.

### OST-862 · Check that a returning viewer is told every death, birth and pairing

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#721](https://github.com/danhicks96/ostrog-public-ci/pull/721)

Add `crates/hf-sim/examples/catch_up_census.rs`: for each 8-game-hour window on opening worlds, compare `summary::changes` and the folded lines against the chronicle's rows of the kinds that name who changed. Tracking issue: [#403](https://github.com/danhicks96/ostrog-public-ci/issues/403).

**Acceptance:** Every death, birth, pairing, arrival and departure in a window appears by name, and no kind fills more than 3 of the folded lines. Report seeds and days actually run.

### OST-863 · Check that a biography fits on a page and keeps every life event

**Milestone:** Make important events easier to follow · **State:** Claimed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** None

Add `crates/hf-sim/examples/biography_census.rs`: for each colonist who lived at least 100 game-days, count `view::biography` lines and check that every child's birth, pairing, partner's death and their own death is present. Tracking issue: [#405](https://github.com/danhicks96/ostrog-public-ci/issues/405).

**Acceptance:** 95% of such lives fit in 60 lines and 100% keep the listed events, or the shortfall is reported with examples. Simulation state is unchanged.

### OST-157 · Let the soak table script take seeds and keep the alive lines

**Milestone:** Make important events easier to follow · **State:** Claimed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** None

`tools/soak/run4.sh` runs seeds 1 to 4 only and keeps only the `SOAK` lines. Take the seeds from `SEEDS` (default `1 2 3 4`), keep every seed's `ALIVE` lines in `alive.txt`, and print each key's values side by side. Extra arguments such as `--alive` already pass through to the soak. Tracking issue: [#73](https://github.com/danhicks96/ostrog-public-ci/issues/73).

**Acceptance:** `SEEDS="1 2" tools/soak/run4.sh <wt> 2 <out> --alive` prints two `SOAK` lines and an `alive.txt` with two lines per key; without `SEEDS` it behaves as before (four seeds). Simulation state is unchanged.

### OST-162 · Share one scenario party builder and hour-stepping helper that feeds the alive tally

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#760](https://github.com/danhicks96/ostrog-public-ci/pull/760)

Add `crates/hf-sim/tests/support/alive.rs` with `party(n, seed)` (the `feelings.rs` builder, with a community founded and everyone joined so the hourly sample sees them) and `run_hours(w, hours, tally)`, which steps an hour at a time and feeds `AliveTally`. Tracking issue: [#78](https://github.com/danhicks96/ostrog-public-ci/issues/78).

**Acceptance:** `crates/hf-sim/tests/alive_scenarios.rs::a_party_is_sampled_every_hour` builds `party(6, 5101)`, runs 24 hours, and asserts the tally saw 6 x 24 mood samples. Simulation state is unchanged.

### OST-105 · The rest of the planner still decides for everyone

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#22](https://github.com/danhicks96/ostrog-public-ci/issues/22)

Once furniture and houses move to adoption, the planner still posts with no proposer for the stockpile, logs and quarry, hearth, floor and lamps, cellar, field, hunting, fishing, snares and the herd, cooking, workshop recipes, the mine and upper storeys. File one slice per section in the same shape (suggest instead of post, name the adopting disposition or want, say whether the survival fallback applies, give one named test), ordered by risk with lamps and cellar first and hearth, field and food last, and bring the upper-storey rows D79/D81 to the maintainer with them. Part of OST-353.

**Depends on:** OST-354 and OST-355 (furniture and houses by adoption), with the survival fallback of OST-826.

**Acceptance:** Done when the follow-up slices are filed and linked from the planner umbrella, each with a named test. No code.

### OST-110 · Threats ignore how big, rich or battered the colony is: seed 5 tripled and still met a band of five a month

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#27](https://github.com/danhicks96/ostrog-public-ci/issues/27)

Bands and hosts set out on per-site rolls with only an 8-day spacing per site and are sized by the sender's population alone, so seed 5 tripled and kept meeting bands of five while seed 8 had a siege every 9-16 days and a collapsed Relentless colony was still raided. Add a storyteller tension and threat-point budget that gates and sizes the existing generators without inventing a cause, with Aun, Hask and Mirre as three accrual personalities and a withheld band on record for History and *Why?*. A related implementation is being reconciled for a separate public draft; do not start a second implementation.

**Depends on:** its slices OST-111 to OST-116, and a Hask "lets the broken be" slice not yet opened publicly. The threat pacing census (OST-1401) has landed.

**Acceptance:** Scenario test `storyteller_scales_with_the_colony`: two worlds identical but for 10 vs 40 grown people and 5x the stores; over 100 days the larger one is spent at least 2x the threat points. Scenario test `hask_lets_the_broken_be`: a community at fate 2 or 3 (failing or collapsed) under Hask receives no new band for as long as it stays there. Soak, seeds 1-8 × Aun/Hask/Mirre, 600 days: the Spearman correlation between threat points spent per 100-day block and mean grown population is at least 0.5 for Aun and Hask; no 100-day block in any seed has more than 12 bands or hosts (today: 54 in seed 7); seed 5's last 200 days see raids whose mean size is at least 1.5x its first 100 days.

### OST-122 · After a crisis the next one comes as soon as the dice allow: no quiet to bury the dead, no season of relief

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#39](https://github.com/danhicks96/ostrog-public-ci/issues/39)

The only spacing between threats is per site, and the deity treats a long quiet as something to end, so a valley that has just buried its dead can be raided again at once. Mark the end of a crisis and open a recovery window (Aun 10 days, Hask 5 and none while failing, Mirre drawn from 0 to 15) in which no band or host comes from any site, Mirre's long quiet is not counted, and the deity answers with relief such as herds, a trader or newcomers, all on record.

**Depends on:** its slices OST-123 to OST-128, built on the storyteller of OST-110.

**Acceptance:** Measured across seeds 1-8 × 3 deities with `examples/threat_census.rs`: median days from a crisis end to the next band is ≥ 8 (Aun), ≥ 4 (Hask) and > 0 with wide spread (Mirre); in no seed does a band arrive within 3 days of a siege ending under Aun; every run has at least one relief answer per 100 days of crisis.

### OST-128 · Nobody knows how long a valley's breather after a crisis should last

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#45](https://github.com/danhicks96/ostrog-public-ci/issues/45)

Run `examples/threat_census.rs` for seeds 1-8 × 3 deities at 600 days with `WorldMeta.storyteller` on, adjust the recovery window lengths (OST-124), the relief strengths (OST-126) and the peddler roll, and record the final numbers in OST-122 and an ITERATION_LOG entry.

**Depends on:** OST-124, OST-125, OST-126, OST-127 and OST-116, and the peddler slice, not yet opened publicly.

**Acceptance:** Measured: median days from crisis end to the next band ≥ 8 (Aun), ≥ 4 (Hask); none within 3 days of a siege ending under Aun; at least one relief answer or peddler visit per 100 days that contained a crisis; `SOAK PASS` on opening seeds 1-4. Done when those numbers are pasted into OST-122.

### OST-132 · Six of Fenaethi's party died of thirst on one tile 38 hours after setting out; their small children walked off

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** Ostrog CI (OC) · **Public PR:** [#960](https://github.com/danhicks96/ostrog-public-ci/pull/960), [#966](https://github.com/danhicks96/ostrog-public-ci/pull/966)

**Tracking issue:** [#49](https://github.com/danhicks96/ostrog-public-ci/issues/49)

The reach, turnback and parent-escort implementation is on main. Realm hamlets count actual arrivals at the exit, with `a_valley_hamlet_counts_who_arrived` guarding that distinction. Historical route attribution and the full candidate matrix remain open.

In seed 6 (Relentless) on day 100, after a flood, six of those who set out to leave the valley reached the edge while six others stood on one tile until they died of thirst, and their small children walked off alone. Find which cause held, then let leavers drink, eat and sleep when a need turns critical, aim at a reachable edge, turn back if they cannot get out within a day, keep small children beside a parent, and count only those who arrive in the realm hamlet.

**Depends on:** its slices OST-133 and five not yet opened publicly.

**Acceptance:** Measured: a probe run of seed 6 Relentless to day 110 has zero thirst deaths among those with `leaving: true`. Across seeds 1-8 × 3 deities, at 600 days, no agent dies with `leaving: true` of thirst, hunger or exhaustion.

### OST-135 · The dead vanish from every list, and no one's life story is ever shown

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#52](https://github.com/danhicks96/ostrog-public-ci/issues/52)

Once someone dies they leave every list except Favourites, though the simulation keeps the dead and can already query a person's story. Add a read-model biography (the rows that make a life, repeats folded, chapters in life order), a "Remembered" tab in the People panel, a paged "Life" section in the inspect panel and graves that link to the life of who lies there, with no sim state or save change. A related implementation is being reconciled for a separate public draft; do not start a second implementation.

**Depends on:** its slices OST-136 to OST-140, and the bridge read of the dead and a biography census, not yet opened publicly.

**Acceptance:** Each slice's named test passes. By the biography census on seeds 1-8: 95% of colonists who lived at least 5 game-years (100 days, 2,880,000 ticks) have a biography of 60 lines or fewer, and 100% keep every birth of a child, pairing, partner's death and their own death. Review: the three lives from an earlier run (seed 5 Ulounor, seed 7 Naludel, seed 8 Mordric and Coraelin) read from the game's own Life section match that run's account in substance.

### OST-141 · History keeps only the newest 14 lines, and Legends has pages for distant kings but none for the colonists

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#58](https://github.com/danhicks96/ostrog-public-ci/issues/58)

The History panel shows the 14 newest notable rows of the whole game with no paging or filter, each colony year is only a row of counts, and Legends has no page for a valley community or a colonist. Let each colony year expand to its own folded, paged and filterable record, and add Legends pages for each valley community and each colonist, linked from the record; view and client only. A related implementation is being reconciled for a separate public draft; do not start a second implementation.

**Depends on:** its slices OST-142 to OST-146, and the year-record read and a Legends page per valley community, not yet opened publicly.

**Acceptance:** Review: on a seed 5 save at day 600, the siege, the curse and Galn's exile (run-days 100-200) can be found from History in three clicks, and Ulounor's page in Legends links to Galn, Naln and Daelenor.

### OST-147 · When the valley's last community is gone, one paragraph shows, then the empty valley reopens at every launch

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#64](https://github.com/danhicks96/ostrog-public-ci/issues/64)

When every community has ended a one-paragraph card shows, and at launch the client loads the newest autosave whatever its state, so an ended valley reopens at every start. Add an epilogue read model per community and an ending screen of its own (the epilogue, the roll of the dead, links, and the choices keep watching, begin a new valley with the old saves kept, or wait for the next people), and open an ended save on that screen, paused; client and view only. A related implementation is being reconciled for a separate public draft; do not start a second implementation.

**Depends on:** its slices OST-148 to OST-151, and the epilogue read and the ending screen, not yet opened publicly.

**Acceptance:** Review: a seed 6 save at run-day 200 opens on the ending screen, which tells Stonewick's and Mereford's stories in under a screen and offers the three choices; "Begin a new valley" reaches the wizard without touching the old saves' files (moved, not deleted).

### OST-152 · The feed repeats the same line dozens of times a night, then forgets everything after 45 seconds

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#69](https://github.com/danhicks96/ostrog-public-ci/issues/69)

Notable and major feed lines are never folded, every shown line is dropped 45 real seconds after it arrives whatever the game speed, and nothing keeps the lines to scroll back. Add one fold rule per event kind in `view/fold.rs`, shared by the feed, the catch-up card, biographies and History; send the fold key with each feed row so the client folds repeats; keep lines for a span of game time by severity; and add a feed log panel of the last 400 folded lines. View and client only.

**Depends on:** its slices, including OST-153, and the feed census, fold keys on feed rows, client folding, game-time lifetimes, the feed log panel and "again" toasts, not yet opened publicly.

**Feed measurement.** OST-864 reports raw and folded lines per day. Both keys printed in the two-day seed 1 check. [The original report](https://github.com/danhicks96/ostrog-public-ci/pull/714) lists the unrun 300-day matrix for all eight seeds and three deities. Keep that comparison separate from the instrumentation.

**Acceptance:** With the feed keys in the alive report on seeds 1-8 and all three deities, after folding no fold key yields more than 2 feed lines in one game-day, and the number of notable-or-worse feed lines per day falls by at least half on seed 5 against today.

### OST-156 · The tool that found the mood pin is never built by CI so it will rot, and long runs cannot pick a deity

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#72](https://github.com/danhicks96/ostrog-public-ci/issues/72)

The probe that found the mood pin is a separate crate that CI never builds, writes each person's whole state as a Debug dump (229 MB for seed 7), logs events without severity, and the soak cannot choose a deity. Upstream it as `crates/hf-sim/examples/alive_probe.rs`, using `view::alive` for its summary and writing compact CSVs, add `--engine` to the soak, and let `run4.sh` take seeds and print the `ALIVE` lines; the probe stays read-only. A related implementation is being reconciled for a separate public draft; do not start a second implementation.

**Depends on:** its slices, including OST-157, and others not yet opened publicly.

**Acceptance:** All slices merged; `cargo run --release -p hf-sim --example alive_probe -- 5 600 out steady` writes under 60 MB in total for seed 5 and its summary equals `ostrog soak --opening --seed 5 --days 600 --alive`'s `ALIVE` lines (same tally, same world).

### OST-158 · A change that pins everyone at +1.00 again or brings back standing about would pass CI

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#74](https://github.com/danhicks96/ostrog-public-ci/issues/74)

No test reads mood distribution, activity mix, ties or repetition over a run. Add `crates/hf-sim/tests/alive_lint.rs`, which steps three 30-day openings in parallel threads (seed 1 Steady, seed 2 Relentless, seed 3 Whimsical), feeds a `view::alive::AliveTally` and asserts a ratchet table of bounds set at today's worst plus a margin; it prints CPU time but asserts none.

**Depends on:** its slices OST-159 and OST-160, and others not yet opened publicly.

**Acceptance:** All slices merged; `tools/ci.sh` green on master with the lint; a deliberate regression (multiplying `Loiter`'s score by 3 in `systems/decide.rs`, not committed) makes `alive_lint` fail on `standing_share`.

### OST-160 · Nothing says when an alive gate must tighten, so each gate keeps guarding only today's bad numbers

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#76](https://github.com/danhicks96/ostrog-public-ci/issues/76)

The project's rules say when a target may be relaxed but never when a gate gets tighter. Write the rule in `docs/reviews/alive-rubric.md`, the header of `crates/hf-sim/tests/alive_lint.rs` and the project rules: a PR that moves a gated key past its bound by more than the margin sets the new bound with the date and PR; a loosening is argued in the PR and FIXLOG with the three runs' numbers before and after; and changes to `ALIVE_GATES` are reviewed like digest changes. Part of OST-158.

**Depends on:** the alive lint test and the alive rubric from OST-158's earlier slices, not yet opened publicly.

**Acceptance:** Done when the rule is merged in the rubric, the test header and the project rules, and the first inner-life fix's PR follows it.

### OST-163 · The camera stays on people hauling while someone dies a few cells away

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#79](https://github.com/danhicks96/ostrog-public-ci/issues/79)

The director holds its shot until the dwell is over whatever happens, every Minor event in a cell adds its full weight so busywork outscores a death, a death with nobody beside it scores low, an event with no place is never shown, and feelings never draw the camera. Measure the Major events the camera never showed (`glance_missed_major`), then let a Major event end the dwell early, let repeats in a cell count for less, let deaths draw the camera alone, show placeless news where it lands, and let strong feelings and quarrels pull the camera; all in `view/director.rs`, which stays a read model. A related implementation is being reconciled for a separate public draft; do not start a second implementation.

**Depends on:** its slices, including OST-877, and others not yet opened publicly; uses `glance_eventful` from OST-161.

**Acceptance:** `glance_missed_major` on seeds 1-5 at 700 days is under 20% (the share of Major person events the camera did not show within one game hour). `glance_eventful` (OST-161) does not fall, and `glance_readable` is stated before and after. A replay finds no death outscored by Minor events alone.

### OST-164 · The deity takes no notice of the valley's faith, and believers learn its true motive the moment it acts

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#80](https://github.com/danhicks96/ostrog-public-ci/issues/80)

The deity notices only six things and nothing of faith (no shrine, observance, offering, reader or grave), and the reader announces its true motive in the same tick it answers. First decide what each deity notices and leans, then let a devout person carry real goods to the shrine, make kept and lapsed observances, offerings and untended graves things the deity notices, let the reader guess from what people saw and be wrong, let a community call its observances when it has reason, and let shrines be mended by labour and fall to rubble. A related implementation is being reconciled for a separate public draft; do not start a second implementation.

**Depends on:** its slices OST-169 and OST-170, and others not yet opened publicly, starting with the decision on deity domains.

**Acceptance:** Probe seeds 1-5 at 700 days: at least one `DeityAnswered` per seed with a faith trigger (devotion, neglect or an untended grave); at least 20% of readings name a cause other than the true trigger; no observance is held on a day chosen only by the calendar (each `Observance` row names its occasion); no shrine's condition rises without a `Mend` worked; every lost shrine leaves rubble. `faith.rs` reads no `DeityAnswered` row and no `Answer.trigger`.

### OST-166 · Every road death is "lost on the road", and how rough each road is was set for causes that are now separate

**Milestone:** Measure the simulation · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#81](https://github.com/danhicks96/ostrog-public-ci/issues/81)

Once the earlier road slices land, `site.danger` means only the roughness of the road, but its values were chosen when it also stood for robbers, fog and losses (baseline: 28 road deaths across seeds 1-5 at 700 days, all "lost on the road"). Rerun `road_census` on seeds 1-5 at 700 days and seeds 6-8 × three deities at 600 days, compare road deaths by cause, robberies, falls, turn-backs, captives and stranded parties against the baseline, and if road deaths across seeds 1-5 are above 14 or below 5, tune `site.danger` per kind in one constant table and record the values in a proposed DECISIONS.md row.

**Depends on:** the road slices before it in its umbrella, not yet opened publicly.

**Acceptance:** Test `crates/hf-sim/tests/expedition.rs::road_roughness_is_one_table`: `Site::new` for each `SiteKind` gives the danger the table names. Measured: the census tables before and after, in the PR. A docs/history/FIXLOG.md entry and a DECISIONS.md row (proposed) for the tuned roughness.

### OST-200 · Two thirds of colonists sit at top mood, so nobody looks unhappy, even after a death or in hunger

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#179](https://github.com/danhicks96/ostrog-public-ci/issues/179)

Mood adds a plain sum of up to 48 long memories and 10 recent records, and routine memories never fade while the routine goes on, so 59-72% of colonist snapshots sit at the clamp. Make the long-memory term bounded and weighted by recency and habituation (with a `last` field on `Memory`), changing only the mood block in `systems/needs.rs`, and retune against mood's consumers with an eight-seed census.

**Depends on:** its slices OST-201 to OST-207 and one not yet opened publicly.

**Acceptance:** By the OST-201 census, seeds 1-8, all three deities, colonist snapshots days 60-600: median mood between +0.2 and +0.4 (now +1.00 on every seed); share at the clamp (≥ 0.995) ≤ 2% (now 59-72%); share ≥ 0.9 ≤ 10% (now 64-85%); share below 0 between 10% and 25%, and below −0.3 between 3% and 10% (now 0-7.4% and 0-3.7%); in any 10-day window in which a community loses two or more members, or a quarter of it has hunger below 0.2, that community's 10th-percentile mood is ≤ −0.2; median mood of cheerfulness > 0.75 minus cheerfulness < 0.25 ≥ +0.15 (now 0.00); no snapshot with hunger or thirst below 0.1 shows mood ≥ 0.5. Guard rails: breaks and quarrels per head-year within ±30% of the current soak unless OST-222 has landed, and no seed's population at day 600 drops by more than 15%. Scenario tests, one per slice, in `crates/hf-sim/tests/mood.rs`; digest changes get an ITERATION_LOG entry, and a FIXLOG entry records the before and after numbers.

### OST-208 · Thoughts do not drive mood: good meals never wear off, grief weighs what a meal does, quarrels stack in full

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#251](https://github.com/danhicks96/ostrog-public-ci/issues/251)

A repeat of a non-stacking thought refreshes it to full weight, so a settled person holds the routine good thoughts at full weight all the time, and nothing tells two thoughts of one kind about different people apart. Give a thought an optional subject, add a per-kind stacking rule with falloff, habituation for routine positives, feeling thoughts weighted by the feeling's strength, one retune with mood's thought coefficient raised to 1.0, and show in the Why panel whom a thought is about.

**Depends on:** OST-200, and its slices OST-209 to OST-213 and one not yet opened publicly.

**Acceptance:** On seeds 1-8 × three deities, the thoughts term is the largest of the four mood terms in day-to-day change: in at least 60% of person-days where mood moves by more than 0.2, the thoughts term moved most (OST-201 census). Breaks and quarrels per head-year within ±30% of the pre-change soak.

### OST-220 · A feeling can only be about a person, and choices ignore whom it is about

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#290](https://github.com/danhicks96/ostrog-public-ci/issues/290)

A feeling can name only a person or creature, many producers leave it empty, and choices read the strongest feeling of each kind whoever it is about. Reuse the memory module's `Subject` (appending Item and Community) as a feeling's object, fill it in the producers, pass it through contagion, and let `decide` lean by object, so anger at one person changes choices about that person only and fear of a place keeps people from that place.

**Depends on:** its slices, including OST-221, and others not yet opened publicly.

**Acceptance:** On seeds 1-8 × three deities, at least 80% of feelings with strength ≥ 0.3 carry an object (sampled daily by the OST-201 census), with feelings and breaks per head-year within 10% and 30% of before.

### OST-222 · Breakdowns hit nothing in particular: Ulounor quarrels with Huflio seven times, then smashes a lamp

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#297](https://github.com/danhicks96/ostrog-public-ci/issues/297)

A break fires on stress alone, its threshold never reads mood, and its kind comes from a trait bag rather than from what the person feels or whom they resent. Log each breaker's mood and strongest feeling, find the cause (the strongest negative feeling with an object, else a thought with a subject, else the lowest need), let the threshold follow mood, and let the cause pick and aim the break: a fight, a sulk or an aimed tantrum at the one resented, flight from a feared place, a daze at a grave, withdrawal, or a binge.

**Depends on:** OST-200 and OST-220, and its slices OST-223 to OST-226 and others not yet opened publicly.

**Acceptance:** On seeds 1-8 × three deities: at least 60% of breaks name a cause and at least 30% name a person or place; at most 15% of breaks are by people whose own mood is ≥ 0.5; tantrums that break nothing ≤ 25% (now about half); breaks per head-year within ±30% of before.

### OST-227 · People grieve a death the instant it happens anywhere, sleepers see deaths through walls, the away never do

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#313](https://github.com/danhicks96/ostrog-public-ci/issues/313)

A death is "seen" by everyone within 10 tiles on the same level, asleep or awake, with no line of sight, and feelings from events skip line of sight too, while kin away from the valley never grieve. Add one witnesses helper (alive, awake, same level, in range and in line of sight) for deaths, breaks and sight-based feelings, and give grief on knowing: witnesses and those in the same building at once, everyone else when told or on their return, kin first.

**Depends on:** its slices, including OST-228, and others not yet opened publicly.

**Acceptance:** On seeds 1-4: no SawDeath or SawBreak thought on a sleeper or behind a wall; every partner or child of the dead who survives 10 days holds a LostSomeone or bereavement, including those who were away; the median delay from a death to a distant friend's grief is above zero.

### OST-229 · Thirty years of captivity, grief and masterworks leave every colonist's personality as it was on arrival

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#319](https://github.com/danhicks96/ostrog-public-ci/issues/319)

The eight core dispositions and calm are set at creation and never written again. Keep the born core and a list of recorded shifts, each bounded per event (≤ 0.08), per year (≤ 0.1 per axis) and for life (±0.25 from birth), always with a cause and a Notable `Changed` event, triggered by loss, trauma and triumph and shown on inspect.

**Depends on:** OST-200, and its slices OST-230 to OST-234 and others not yet opened publicly.

**Acceptance:** On seeds 1-8 × three deities, at 10 game-years (200 days) 20-50% of surviving colonists have at least one axis moved by ≥ 0.1, every shift has a cause event, and no axis has moved more than 0.25 from birth.

### OST-235 · 'The night the wolf bit me' is kept by nobody: hardships blur together and nobody retells their own past

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#339](https://github.com/danhicks96/ostrog-public-ci/issues/339)

Long memories merge into one running average per kind and subject, every break and a child taken are one hardship memory, and a wound records no event or attacker. Fix those inputs and keep up to 8 episodes per person, formed from vivid records with an event id, fading slowly, recalled in sight of the place, the person or the kind of beast or on the anniversary, and retold in talk.

**Depends on:** OST-200, and its slices OST-236 to OST-239 and others not yet opened publicly.

**Acceptance:** On seeds 1-8 × three deities: at least 60% of colonists alive at day 300 hold one or more episodes; at least 30% of episodes have been recalled in the last 20 days; episodes told in talk ≥ 1 per 10 people per day.

### OST-240 · Six people died of thirst in one night while their colony's mood read 0.98: thirst and cold never reach mood

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#355](https://github.com/danhicks96/ostrog-public-ci/issues/355)

Mood's needs term leaves out thirst and warmth, there is no thought for thirst, and cold reaches mood only as a half-day thought; in seed 6 six people died of thirst in one night while their community's mood read 0.98. Four independent slices: let thirst and cold weigh on mood and stress, keep the mood cost of a break or quarrel, decay memories by time rather than by the number of naps, and give a broken or short night its own thought.

**Depends on:** its slices OST-241 and OST-242, and two not yet opened publicly.

**Acceptance:** On seeds 1-4, no person with thirst or warmth below 0.15 shows mood ≥ 0.3 (OST-201 census), a break or quarrel's mood cost is still visible an hour later, and memory decay per game-day is the same for one 8-hour sleep and four 2-hour sleeps.

### OST-243 · A miserable colony works, talks and loiters exactly like a happy one: mood never enters the decision

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#365](https://github.com/danhicks96/ostrog-public-ci/issues/365)

`choose` never reads mood, and the one indirect path (mood folded into cheerfulness) reaches no weight it uses. Once OST-200 makes mood honest, add a bounded `spirits` factor (0.6-1.5) in `consider`, traced in the *Why?* lens, so low mood works, talks and gathers less and may withdraw, while survival goals are never touched.

**Depends on:** OST-200, and its slices OST-244 to OST-248 and one not yet opened publicly.

**Acceptance:** Scenario test `low_mood_works_less_and_withdraws`: two identical adults with the same open order and full needs, one with mood forced to −0.8 and one to +0.8 for a day; the low one's work hours are ≤ 0.7× the high one's and it chooses `Withdraw` at least once; a third, low-mood but warm, with a friend near, talks with the friend more than the neutral control does. Scenario test `low_mood_still_eats_and_sleeps`: at mood −1, hungry and with night falling, they eat and go to a bed exactly as at mood 0. Probe, seeds 1-8 over 600 days, all three deities, after OST-200: between the lowest and highest fifths of colony mean mood, the working share differs by ≥ 25% (relative) and talking by ≥ 15%, in the expected direction; deaths from hunger, thirst and cold stay within 10% of the OST-200-only baseline.

### OST-249 · Naludel's partner bled out at 23:30 and at dawn Naludel went for berries: grief and anger never pick a who

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#384](https://github.com/danhicks96/ostrog-public-ci/issues/384)

Every feeling records who it is about, but `choose` reads only the strongest feeling of each kind and leans whole goal families. Add subject-directed options whose weight fades with the feeling: a griever seeks out others who grieve the same person or a close friend and visits the grave (OST-217), and an angry person keeps away from, or has it out with, the one they are angry at.

**Depends on:** OST-220, and its slices OST-250 to OST-254.

**Acceptance:** Scenario test `griever_visits_the_grave`: a pair with opinion 0.9, one killed and buried (`Rite::Bury`), the survivor at full needs; within 2 days (57,600 ticks) the survivor walks to the grave at least once, with a `Chose` row "went to <name>'s grave, grieving"; a control with opinion 0.1 does not. Scenario test `angry_one_avoids_or_confronts`: after a forced quarrel, a cautious person (caution 0.8) does not choose Talk with the other for a day, and a bold one (caution 0.1, Violence lean 0.3) chooses `HaveItOut` at least once. Probe, seeds 1-8, 600 days, all three deities: of colonists who lose someone with opinion > 0.5, ≥ 60% visit the grave within 5 days; the share of talks with someone the talker is angry at falls by ≥ 50% from baseline; quarrels and feuds stay within a fifth of baseline.

### OST-255 · On raid days people wander off almost as much as on calm days: fear and awe never pull them anywhere

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#396](https://github.com/danhicks96/ostrog-public-ci/issues/396)

Fear and awe mostly carry no subject, and fear only trims wandering a little. Once OST-220 lets a feeling hold a place, pass the event's place as its subject, keep the afraid away from the feared place and near home and company, and let awe about a place draw the curious back through a leisure-gated Revisit goal.

**Depends on:** OST-220, and its slices OST-256, OST-257 and others not yet opened publicly.

**Acceptance:** Scenario test `fear_keeps_them_near_home`: a raid 20 tiles from home, a cautious (0.9) and a bold (0.1) adult with full needs; over the next 12 hours the cautious one's wander targets never fall within 12 tiles of the raid place and their mean distance from home is under half the control's; the bold one visits the place at least once. Scenario test `awe_draws_them_back`: after a `cavern_found` event, a finder with curiosity > 0.6 returns there within 3 days and one with curiosity < 0.2 does not. Probe, seeds 1-8, 600 days, all three deities: on raid or siege days the wandering share falls to ≤ 60% of its calm-day value (today 88%, seeds 7 and 8), the mean distance of awake colonists from home falls by ≥ 20%, and deaths of people out alone on raid days fall.

### OST-258 · Industrious and lazy people work the same hours: personality explains 8% of who works and 4% of who sleeps

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#402](https://github.com/danhicks96/ostrog-public-ci/issues/402)

Personality enters only a few options in `choose`, and eating, drinking, warming, stocking, sleeping and loitering have no disposition term at all. Give it real reach within rule 7: personal thresholds for when to eat, how many days of stores feel secure, when to come in from the cold and when to sleep by day, and wider disposition multipliers on discretionary goals, retuned over eight seeds.

**Depends on:** its slices, including OST-259, and eight not yet opened publicly.

**Acceptance:** Scenario test `two_people_same_evening_differ`: one fixed dusk scene, two adults differing only in industry and order (0.9 vs 0.1); over 4 hours the first takes the stock and haul work and the second goes to the hearth; with both at 0.5 their choices match the control. Scenario test `temperament_never_starves_anyone`: the same two at hunger 0.07 and thirst 0.1 both drink and eat first, identically. Probe, seeds 1-8, 600 days, all three deities, people with ≥ 2,400 sampled hours: R² of the working share on the eight dispositions ≥ 0.35 (today 0.08), of talking ≥ 0.3 (0.08), of eating ≥ 0.15 (0.04); top-vs-bottom industry quartile working-share ratio ≥ 2.0 (today 1.4); hunger, thirst and cold deaths within 10% of baseline; the `examples/normal_person.rs` census of leisure while unsecured does not rise.

### OST-260 · Six in ten of seed 5's wakings fall between 06:00 and 06:04: no early risers, night owls or light sleepers

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#406](https://github.com/danhicks96/ostrog-public-ci/issues/406)

Everyone has the same rest rates and the same 22:00-06:00 night, and the wake rule keeps a rested sleeper abed until 06:00. Add a personal rhythm derived from the genome (an offset of −2 to +1.5 hours, a sleep need of 6.5-9 hours, and how lightly they sleep), threaded through the rest window and the wake rule, with a new proposed DECISIONS row superseding D73's 06:00 for people with a rhythm.

**Depends on:** its slices OST-261 to OST-266 and others not yet opened publicly.

**Acceptance:** Scenario test `early_riser_is_up_before_the_rest`: two adults with offsets −2 and 0, same beds and full stores; on day 3 the early one is awake and doing a chore at 04:30 while the other sleeps, and neither is loitering or wandering between 01:00 and 04:00. Scenario test `light_sleeper_wakes_for_a_raider`: a raider passes 3 tiles from sleepers with light 0.9 and 0.1; over 200 seeded trials the light sleeper wakes ≥ 3× as often. Probe, seeds 1-8, 600 days, all three deities: the share of wakings within any single 5-minute window is ≤ 15% (today 42-60%); the standard deviation of colonists' sleeping share is ≥ 3 points (today 1.4); awake at 02:00 on a quiet night stays ≤ 5% of colonists, and nobody awake 01:00-04:00 is loitering or wandering.

### OST-267 · People spend 1% of their hours working and 1% talking, and nobody knows which of four causes it is

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#429](https://github.com/danhicks96/ostrog-public-ci/issues/429)

Over 263 colonists on seeds 5-8, working is 0.9% of sampled hours and talking 1.0%, while loitering is 23.8%. Investigate one cause at a time (is there work to take, which gate or goal beats it, how much daylight goes to failed starts and walks, why talks end early), write each answer in the tracking issue and docs/FIXLOG.md, then file the fixes; the one behaviour slice lets talks last as long as the two people make them.

**Depends on:** its slices OST-268 to OST-271 and others not yet opened publicly.

**Acceptance:** Each investigation slice ends with a table on seeds 1-4 over 200 days and a one-paragraph answer in the tracking issue. Done when the dominant cause of the 1% work share is named with numbers, and follow-up issues exist for it.

### OST-272 · A lightning fire burned four and a half hours while the camp slept, and they rose at 06:00 to fight it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#440](https://github.com/danhicks96/ostrog-public-ci/issues/440)

Only an idle person decides freely, and a busy one re-decides only for a critical need, so nothing outside needs interrupts a choice. Add opportunity interrupts (a fire, a fight, a threat, a loved one's return, a better option) computed from what the person can perceive, with hysteresis and at most one per person per hour.

**Depends on:** its slices OST-273, OST-274 and others not yet opened publicly.

**Slice 2 (plumbing):** `decide::Interrupt`, `opportunity` and the 1.5x `keeps_goal` hysteresis, no new trigger; branch `fix/opportunity-interrupts-foundation`. Fire trigger (slice 3): branch `fix/a-fire-in-sight-stops-the-hauler`. Fight, raider and leisure re-weigh follow, each its own slice.

**Acceptance:** Scenario tests, one per slice. Probe on seeds 1-8, all three deities: a fire within 18 tiles of an awake adult in sight is responded to (Respond, Flee or confront) within 10 minutes in at least 80% of cases; activity switches per person per day rise by at most 20% (`Agent.switches`).

### OST-353 · Buildings go up by nobody's decision, with a figurehead's name on them; no one builds for themselves

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#128](https://github.com/danhicks96/ostrog-public-ci/issues/128)

The hourly planner posts every stockpile, hearth, field, house and piece of furniture as orders with no owner, and the record puts a figurehead's name on them. This is a decision for the maintainer, because it touches D29's pacing clause, D25, D55 and D79/D81: the recommended option has the planner post suggestions that a person adopts when one serves their aims or a strong disposition, with a survival fallback, so the adopter is named as builder and owner.

**Depends on:** the maintainer's decision (OST-824), then OST-103, OST-825, OST-354, OST-826, OST-355, OST-104 and OST-105.

**Acceptance:** A written answer from the maintainer on options 1-3, recorded as a DECISIONS row that amends D29's pacing clause if option 1 or 2 is taken. For option 1, scenario tests in `crates/hf-sim/tests/suggestions.rs`: `a_table_is_built_only_when_someone_takes_it_up`; `the_first_shelter_is_built_before_the_first_night_even_unadopted`, which pins rule 7; `the_one_who_took_up_the_house_sleeps_in_it`. Probe over seeds 1-8 × three deities, 300 days: ≥ 70% of finished structures have a named adopter; survival orders posted by the fallback are ≤ 20% of food and shelter orders; deaths by cold, thirst and starvation are no higher than today's soak baselines.

### OST-356 · Someone sleeping on the ground for a week never puts up a shelter of their own, though tents already exist

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#137](https://github.com/danhicks96/ostrog-public-ci/issues/137)

Every sleeping place is posted by the community planner, and the one-person tent exists only for other kinds. Add a human `LeanTo` (2 logs and either 2 hides or 2 thatch bundles), raised at dusk or after a second rough night by a person with no bed of their own and no free bed known who is secured for food, and kept as that person's bed.

**Depends on:** OST-360, and its slices OST-357, OST-358, OST-359, OST-106 and others not yet opened publicly.

**Acceptance:** Scenario tests in `crates/hf-sim/tests/lean_to.rs`: `three_nights_on_the_ground_with_logs_and_hides_at_hand_raise_a_lean_to`; `nobody_raises_a_lean_to_beside_a_free_bed_they_know`, which pins D72; `a_hungry_camp_gathers_food_before_poles`, which pins D56; `a_lean_to_is_its_builders_bed_and_others_do_not_take_it`. Probe over seeds 1-8 × three deities, 300 days: the share of person-nights slept rough falls by ≥ 50% against today; seed 8's day-600 "slept on the ground" count falls from 29/60 to ≤ 10/60; logs and hides used on lean-tos are ≤ 10% of the run's logs.

### OST-360 · No one has a bed or a house of their own: everyone sleeps in whichever free bed is nearest that night

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#152](https://github.com/danhicks96/ostrog-public-ci/issues/152)

A structure has no owner, a house is only the community's, and each night a person takes the best free bed, first come first served. Add an owner to structures, a household per house and a cached bed per person, a daily claim step at dawn (a bed slept in two nights of three, partners sharing, children in the parents' house, builders owning what they build), a preference for one's own bed in the sleep choice, and release and inheritance rules.

**Depends on:** its slices OST-361, OST-362, OST-363 and others not yet opened publicly.

**Acceptance:** Scenario tests in `crates/hf-sim/tests/ownership.rs`: `a_bed_slept_in_two_nights_of_three_becomes_theirs`, `partners_share_a_house_and_its_beds`, `ones_own_bed_is_chosen_over_a_nearer_free_one`, `a_dead_householders_house_passes_to_the_partner`, `a_bed_left_ten_days_is_let_go`, `ownership_is_the_same_at_1_and_6_threads`. Probe over seeds 1-8 × three deities, 300 days: ≥ 85% of nights in a bed are in the sleeper's own bed; "the bed was taken" failures fall to ≤ 1 per 100 bed-nights; rough nights beside a free bed one knows stay 0.

### OST-364 · A family in a marble house and a lone sleeper on bare grass feel the same: no pride, no envy

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#167](https://github.com/danhicks96/ostrog-public-ci/issues/167)

The only input to mood from the quality of a home is a one-day FineHouse thought, and the tables and stools the planner builds are never read. Add a pure `houses::home_worth` and appended thoughts for a proud or a poor home and for eating on the ground beside one's own empty table, a daily envy pass toward a neighbour's better home, and a pull to eat at the table.

**Depends on:** OST-360, and its slices OST-365 to OST-369.

**Acceptance:** Scenario tests in `crates/hf-sim/tests/home_worth.rs`: `a_roofed_house_with_table_and_lamps_is_worth_more_than_a_lean_to`, `eating_on_the_ground_beside_ones_own_empty_table_is_felt`, `a_poor_sleeper_beside_a_fine_house_comes_to_envy_its_owner_and_wants_better`, `envy_stops_when_the_gap_closes`. Probe over seeds 1-8 × three deities, 600 days: ≥ 10% of adults hold HomeProud and ≥ 10% HomePoor on a typical day after day 100; envy affects 2-15% of adults at any time; opinion pairs falling below −0.3 with envy as a recorded contributing cause ≥ 1 per seed; ≥ 50% of meals eaten at home are at a table when one stands.

### OST-370 · Sleeping rough has one answer, a colony house: nobody asks to share, takes a bed, sulks, resents or leaves

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#242](https://github.com/danhicks96/ostrog-public-ci/issues/242)

A rough night is a −0.2 thought that does not stack, the one scripted answer is a community home, and a second sleeper is simply turned out of a taken bed. Add a chooser `rough::answer`, called once a night after two rough nights, that picks by disposition and circumstance between Build, AskToShare, TakeBed, Sulk, Leave and Endure, each with its ripple: gratitude toward a host, a grievance for a taken bed, resentment of those with beds, or a recorded reason for leaving.

**Depends on:** OST-356 and OST-360, and its slices OST-371 to OST-376 and one not yet opened publicly.

**Acceptance:** Scenario tests in `crates/hf-sim/tests/rough.rs`, one per branch. Probe over seeds 1-8 × three deities, 300 days: the person-nights slept rough at least halve; each non-Endure answer occurs ≥ 1× per seed; two people of opposite dispositions in the same scenario choose differently ≥ 70% of the time.

### OST-377 · Colonists never give, share, hoard or steal: in a famine 31 starve and nobody hands anyone a meal

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#260](https://github.com/danhicks96/ostrog-public-ci/issues/260)

No food is anyone's, and the only food passing between colonists is a repayment that moves hunger numbers, not food. Give food and things an optional keeper (a person or a household) and add three verbs, give, set aside and take what is another's, each with its ripple: gratitude and a debt for a gift, souring in those who see a hoard while the store is short, and a grievance and an accusation under D48's justice for a theft.

**Depends on:** an item not yet opened publicly, and its slices OST-378 to OST-381 and one more.

**Acceptance:** Scenario tests in `crates/hf-sim/tests/sharing.rs`, one per slice. Probe over seeds 1-8 × three deities, 600 days: ≥ 1 food gift per 100 adult-days in a community with a starving member and food carried by others; thefts ≥ 1 per seed in famine seeds (6, 7) and ≤ 1 per 100 days in fed ones; starvation deaths not higher than today.

### OST-382 · Treasured things barely matter: an heirloom from a dead partner is loved no more than a store tool

**Milestone:** Make people's possessions matter · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#273](https://github.com/danhicks96/ostrog-public-ci/issues/273)

Tools and other things carry a story, and losing a cherished one is felt, but attachment comes only from use. Let attachment come from meaning (an heirloom, a gift, one's own masterwork), let an heir keep and wear what they inherit and a maker keep the figure of one they lost, weigh a loss by what it meant, fetch a treasured thing left behind, and mark in inspect what is treasured and why.

**Depends on:** its slices OST-383 to OST-387 and others not yet opened publicly.

**Acceptance:** Scenario tests in `crates/hf-sim/tests/legend.rs`, one per slice. Probe over seeds 1-8, 600 days: ≥ 60% of heirlooms are still held by an heir 50 days after the death, and LostTreasure from heirlooms ≥ 1 per seed.

### OST-391 · After a few hundred days nearly every close tie is at the maximum, so nobody has a best friend you can pick out

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#296](https://github.com/danhicks96/ostrog-public-ci/issues/296)

Every talk that does not sour raises both sides' opinion, opinion is a running sum clamped at ±1, and whom to talk to is weighted by opinion, so it feeds itself. Make opinion the cached result of a few bounded, decaying bonds per relation (each kind with a value, a duration and a stack cap with diminishing returns), keeping `Relation::opinion` as the cache so its readers do not change.

**Depends on:** an item not yet opened publicly, and its slices OST-392 to OST-398.

**Acceptance:** On the tie census, seeds 1-8 to day 600, all three deities: share of top-5 ties at >= 0.995 under 15% (now 77-88%); median living colonist holds at most 3 ties above +0.8; `made_up` fires at least 20 times per seed (now 0-4).

### OST-402 · Nobody is anyone’s friend, rival, mentor or enemy, and nearly everyone a person knows well reads as “friend”

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#325](https://github.com/danhicks96/ostrog-public-ci/issues/325)

A relation is an opinion, a familiarity and a last contact, and the words a watcher sees are picked from opinion at view time. Store tie kinds on the relation (Friend, CloseFriend, Rival, Enemy, Mentor, Apprentice, Lover, Ex), derived daily from the de-saturated opinion and from history with hysteresis, announced when they form or end, and read by a few decisions.

**Depends on:** OST-391, and its slices OST-403, OST-107, OST-404, OST-405, OST-406 and one not yet opened publicly.

**Acceptance:** Probe on seeds 1-8, all three deities, at day 600: median living adult with 1 to 4 Friends, at most 2 CloseFriends; at least 1 Rival or Enemy in a third of adults; no tie label flips more than twice in 20 days.

### OST-407 · People have one thing to do with each other, talk, and the only twist is that a talk may turn into a quarrel

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#338](https://github.com/danhicks96/ostrog-public-ci/issues/338)

The one chosen social act is a talk, and a single roll at its end decides quarrel or chat. Move the end of a talk into an `Interaction` resolver in `mind/interactions.rs`: the initiator chooses from personality, the tie, feelings about the other and need, the other accepts or rebuffs, and each interaction leaves a bond, a thought, a memory and an event.

**Depends on:** OST-391, and its slices OST-408, OST-409, OST-410 and two not yet opened publicly.

**Acceptance:** With OST-411 merged, on seeds 1-8 and all three deities, at least 6 interaction kinds each fire 100+ times per 600 days, and two people of opposite temperament (cheerful/warm vs cold/irritable) show measurably different mixes (census of `Interacted` by initiator disposition).

### OST-411 · Nobody comforts the grieving, insults a rival, jokes, apologises, gives a gift or asks a friend for help

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#349](https://github.com/danhicks96/ostrog-public-ci/issues/349)

The social acts are talk, tend, teach at the bench and repay a debt, and repaying "with food" moves hunger points with no food. Add six verbs as variants of OST-407's `Interaction`, each with a reason, an acceptance rule, a bond and a thought: comfort, insult, joke, apologise, ask for help (real food changes hands) and gift.

**Depends on:** OST-407, and its slices OST-412 to OST-418.

**Acceptance:** On seeds 1-8 and all three deities, each of the six verbs fires at least 100 times per 600 days and none more than a fifth as often as Chat; `made_up` plus accepted apologies at least 30 per seed.

### OST-419 · Two people are partners one morning, and there was no courtship for anyone to watch

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#370](https://github.com/danhicks96/ostrog-public-ci/issues/370)

Once a day each single adult is paired on the spot with the best mutual match, a median of 12-24.5 days after the two first talked; nobody chooses, proposes or refuses. Add a separate romance track built by courting, with stages (interested, courting, partners) and hysteresis and a stable attraction per pair, and make pairing a proposal the other may accept or refuse, replacing the daily matcher.

**Depends on:** OST-391 and OST-407, and its slices OST-420, OST-421, OST-108, OST-422, OST-423 and two not yet opened publicly.

**Acceptance:** On seeds 1-8 and all three deities: median days from first talk to pairing between 30 and 90 (now 12-24.5); at least one refused proposal per seed per 100 days; share of adults paired at day 300 within 15 points of today's.

### OST-424 · However bad it gets between two partners, only death or leaving the valley ever ends it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#383](https://github.com/danhicks96/ostrog-public-ci/issues/383)

A partner is cleared only by a death or leaving the valley, and nothing remembers a former partner. Let partners' romance need tending, let either side end a pairing with heartbreak for the one left, remember former partners, make a partner jealous when someone courts the one they are with, and let a partnered person stray and be found out, shown only as social events.

**Depends on:** OST-419, and six slices not yet opened publicly.

**Acceptance:** On seeds 1-8 and all three deities: partings are 5-20% of pairings per seed; at least one jealousy episode per seed per 200 days; every parting leaves both with an `Ex` tie and the one left with a heartbreak thought.

### OST-876 · Nobody goes after someone carried off; kin can only wait for the captor to let them go

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#441](https://github.com/danhicks96/ostrog-public-ci/issues/441)

Under D47 someone carried off can only hope to be let go after eight days, and the valley has no way to ransom its own. Recommended for the maintainer, as a DECISIONS row amending D47: the captive's kin or a close friend carry food from the stores to the place that holds them, which frees the captive if that place is hungry or holds a grudge of one or less, and otherwise keeps the food with its grudge eased; the let-go rule stays as the fallback.

**Depends on:** an item not yet opened publicly.

**Acceptance:** The maintainer's answer recorded as a DECISIONS.md row (accepted, or the option they pick) and in the tracking issue. No test in this slice (no code); a later slice carries the test. Not a sim change.

### OST-881 · Newcomers arrive on one valley-wide roll at 07:00, from nowhere and for no reason

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#448](https://github.com/danhicks96/ostrog-public-ci/issues/448)

Newcomers come from one valley-wide daily roll at 07:00 (436 of 442 arrivals from day 3 on across seeds 1-5), and a settlement is picked afterwards only to give them a species and culture. Recommended for the maintainer: each linked neighbour sends people for its own reasons, such as hunger, crowding, war or plague, tuned so that across seeds 1-8 the mean arrivals per 100 days stay within 25% of today's.

**Depends on:** an item not yet opened publicly.

**Acceptance:** The maintainer's answer recorded as a DECISIONS.md row (next free D-number), naming the option and the rate band, and a change log entry noting the decision.

### OST-882 · The weather has no memory: a dry week makes the next day no likelier to be dry

**Milestone:** Fill in the living world · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

**Tracking issue:** [#449](https://github.com/danhicks96/ostrog-public-ci/issues/449)

The weather is a pure function of seed and tick, which loads, the forecast command and several tests rely on, while spells are already saved state. Recommended for the maintainer: `World` keeps a small `WeatherState` (a regime such as settled, unsettled, a wet, dry, cold or warm spell, when it began, and a temperature anomaly) that may change each 6-hour period by season-dependent odds on a seeded stream, saved with serde defaults, with `Weather::at` kept for tests.

**Depends on:** an item not yet opened publicly.

**Acceptance:** The maintainer's answer recorded as a DECISIONS.md row, naming the option and that weather is saved state (or not), and a change log entry noting the decision.

## Repository usability and diagnostics

### OST-1501 · Map where game data lives and how to change it

**Priority:** High · **Milestone:** Make the repo easier to navigate and profile · **State:** Claimed · **Developer:** Ostrog CI (OC) · **Public PR:** Pending

Give contributors a linked, text-first architecture map from the README. Start with world generation and the tick loop, person decisions and feedback, and the boundaries for Godot, the chronicle, saves and debug output. Add a registry of the remaining domains so missing maps are visible. For each map, document the source of truth, writers, readers, cadence, cross-thread and save boundaries, what is retained or rebuilt, and where to test and measure expensive copies, updates or writes.

**First implementation acceptance:** A contributor can trace a person decision and world change from source to screen and save without knowing the directory layout. The same PR updates maps when ownership, timing, shape, storage or consumers change. Verify links and machine-checkable anchors, reuse existing generated reference tooling where practical, and test that one fixture change to a mapped contract detects stale docs without requiring edits for unrelated refactors. Keep the docs source-only and distinguish measured costs from investigation leads.

### OST-1505 · Make the soak table script fail when a worker or replay check fails

**Priority:** High · **Milestone:** Make the repo easier to navigate and profile · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1531](https://github.com/danhicks96/ostrog-public-ci/pull/1531)

`tools/soak/run4.sh` starts each seed's soak, and each resume comparison, in the background and waits without collecting exit statuses, so a crashed worker or a failed resume check is reported as success. A seed with fewer than two ring saves prints "skipped" and still exits 0, so a soak that produced no saves passes. An output directory reused with a different `SEEDS` list keeps stale per-seed files from the earlier run, and those enter the summary as if current. Verified on main: a failing background job followed by `wait` leaves the script's exit status 0, and a missing ring save reaches the "skipped" branch with overall exit 0.

**Acceptance:** `tools/soak/run4.sh` exits non-zero when any seed's soak or any resume comparison fails, and when a seed ends with fewer than two ring saves; a reused output directory cannot mix stale per-seed files into the summary (clean them or refuse the directory); the existing four-seed happy path still prints the same `SOAK` and `RESUME` lines. Simulation state is unchanged.

### OST-403 · Nobody has a friend or an enemy that lasts: \"friend\" is whoever they like enough at the moment you look

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Relationships have only a number and an inferred label. Store append-only tie kinds with defaulted state and derive friendship, close friendship, rivalry and enmity daily with the proposed hysteresis and persistence. Add no behavior reader in this slice. Tracking issue: [#328](https://github.com/danhicks96/ostrog-public-ci/issues/328).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::friend_label_needs_time_and_holds_through_a_bad_day`: opinion held at 0.5 gives Friend on day 5, not day 4; one day at 0.3 does not clear it; a week at 0.2 does. Done when the test passes and the digest is unchanged apart from the stored labels (no behaviour reads them).

### OST-405 · Whom someone chooses to talk to takes no account of close friends versus rivals, so they look the same on screen

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Choosing company ignores friendship and rivalry. Apply the proposed close-friend, friend and mentoring factors to talk choice, and avoid rivals or enemies unless anger supplies a reason to approach. Tracking issue: [#333](https://github.com/danhicks96/ostrog-public-ci/issues/333).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::friends_seek_each_other_and_rivals_keep_apart`: with a CloseFriend, a stranger and a Rival equally near, over 20 decisions the friend is chosen most and the rival never. Done when the test passes and the census's talk partners per person show a top partner share above 25% (measured, not tuned here).

### OST-406 · Grief reaches anyone who merely likes the dead person, anywhere in the valley, friend or not, seen or not

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Grief strength uses opinion alone. Read established tie kinds for close friends, friends and mentoring; reserve weaker opinion-based grief for sufficiently liked people and none for rivals or enemies. Preserve the existing radius and leave news delivery to its own slice. Tracking issue: [#336](https://github.com/danhicks96/ostrog-public-ci/issues/336).

**Acceptance:** Test `crates/hf-sim/tests/feelings.rs::a_friend_grieves_more_than_an_acquaintance`: a CloseFriend and a liked acquaintance (+0.5) of the dead: grief strength 0.7 vs at most 0.15. Done when the test passes.

### OST-408 · What happens in a talk depends only on ill will and foul mood, never on who the person is

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Talk outcomes do not reflect the initiator's personality or feelings about the other. Add deterministic interaction weights from dispositions, ties, feelings and mood, retaining the existing Chat/Quarrel probability while those are the only interactions. Tracking issue: [#341](https://github.com/danhicks96/ostrog-public-ci/issues/341). Intake review: Preserve the existing cap: quarrel probability is min(0.02 + 0.35 times ill will + 0.2 times foul mood, 0.8).

**Acceptance:** Tests in `crates/hf-sim/tests/social.rs`: `weights_reproduce_the_old_quarrel_chance` (for 20 sampled states, P(Quarrel) within 1e-6 of `0.02 + 0.35·ill + 0.2·foul`); `the_angry_choose_harsher_words` (anger about the other raises Quarrel's share). Done when both pass and the digest is unchanged. Intake-review acceptance: `weights_reproduce_the_old_quarrel_chance` includes a sampled state above the 0.8 cap.

### OST-409 · Nobody can turn down a friendly word or a rough one: every talk lands as it was meant

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

An interaction cannot be rebuffed. Add a receiver-side acceptance rule and bounded Rebuffed contribution, and record non-chat interaction outcomes. Existing Chat and Quarrel remain received and keep their current events. Tracking issue: [#344](https://github.com/danhicks96/ostrog-public-ci/issues/344).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_rebuff_stings`: with a test-only variant forced to be refused, the initiator gains a `Rebuffed` bond and one `Interacted { took: false }` event is pushed. Done when the test passes and the digest is unchanged (no live variant can be refused yet).

### OST-410 · Nobody goes over to someone for a reason: company is chosen by fondness and nearness alone

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

People approach others without an intended interaction. Add an optional saved talking intent and an Approach goal using explicit reasons, preserving the leisure gate except for urgent comfort of close kin. Resolve the selected intent at the end of the talk. Tracking issue: [#346](https://github.com/danhicks96/ostrog-public-ci/issues/346).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::someone_walks_over_with_a_purpose`: a test-only reason makes A walk 10 tiles to B and the talk end resolves A's chosen interaction. Done when the test passes and the digest is unchanged (no live reasons yet).

### OST-412 · When someone's partner dies, no friend comes to sit with them

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Friends and kin never come to comfort the grieving. Add a Comfort reason and resolver, reducing grief and creating a bounded consoling contribution and thought when accepted. Respect withdrawal or dislike and record the interaction outcome. Tracking issue: [#351](https://github.com/danhicks96/ostrog-public-ci/issues/351). Intake review: The initiator needs an account of the loss or must have witnessed the death or burial with the bereaved; read the receiver's grief only at resolution.

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_friend_comforts_the_grieving`: A's partner dies; within 2 days B (A's close friend, idle, 12 tiles away) walks to A and comforts; A's grief falls and A's opinion of B gains a `Consoled` bond. Done when the test passes. Intake-review acceptance: `social.rs::a_friend_who_has_not_heard_does_not_come` confirms a friend with no account chooses no Comfort approach within two days.

### OST-413 · Anger at someone never comes out as words: rivals only quarrel by chance at the end of a chat

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Anger at someone cannot become an intentional insult. Add an Insult weight and approach reason, a bounded negative contribution and reaction, with the existing quarrel/fight escalation when the receiver is also angry or a rival. Tracking issue: [#354](https://github.com/danhicks96/ostrog-public-ci/issues/354).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::anger_at_someone_comes_out_as_an_insult`: A angry at B (0.7) and near B insults B within a day; B holds an `Insulted` bond. Done when the test passes.

### OST-414 · The cheerful and the dour talk exactly alike: nobody jokes, and nobody's joke falls flat

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Cheerful and dour people talk alike. Add a cheerfulness-weighted Joke interaction: a receptive person shares laughter and gladness, while a grieving or cold receiver can rebuff it and the joke falls flat. Tracking issue: [#357](https://github.com/danhicks96/ostrog-public-ci/issues/357).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_joke_lands_with_a_friend_and_falls_flat_with_the_grieving`. Done when the test passes.

### OST-415 · Someone who regrets a quarrel can only make amends by tending the other if they happen to be hurt

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Regret can lead only to tending someone hurt. Add an Apologise reason and acceptance rule; acceptance clears the matching quarrel contributions and regret and uses the existing MadeUp event. Refusal leaves regret and allows a delayed retry. Tracking issue: [#359](https://github.com/danhicks96/ostrog-public-ci/issues/359).

**Acceptance:** Test `crates/hf-sim/tests/conscience.rs::regret_leads_to_an_apology`: after a quarrel A regrets, A walks to B within 2 days and apologises; with B's opinion of A at -0.2 it is accepted and both `Quarrelled` bonds are gone; with B at -0.8 it is refused. Done when the test passes and `made_up` fires at least 20 times on seed 5 over 600 days.

### OST-416 · Nobody hungry ever asks a friend for food, even one who owes them a good turn

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A hungry person cannot ask a friend for food. Add an AskForHelp reason and resolver that checks food, affection or debt and feud constraints, transfers one real carried food portion, and records repayment, help or refusal without creating food. Tracking issue: [#362](https://github.com/danhicks96/ostrog-public-ci/issues/362). Intake review: At the talk only carried food can change hands, and the asker must have seen it carried. An accepted request without carried food requires the walking fetch-and-deliver GiveFood of OST-379 as a dependency. The existing hunger-transfer fix is not repeated here.

**Acceptance:** Tests in `crates/hf-sim/tests/social.rs`: `asking_for_food_moves_a_real_item` (helper's carried food count falls by one, asker's hunger rises by eating it); `a_feud_refuses_help` (the existing `a_good_turn_is_repaid_when_the_one_owed_goes_hungry` is rewritten to go through the verb). Done when both pass and the ledger drift check in the soak stays 0 days. Intake-review acceptance: Test `asking_for_food_moves_a_real_item` with a carried stack at one tile, and `a_feud_refuses_help`.

### OST-417 · Nobody ever gives anyone anything except a ring from the store on the morning they pair

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

People give no gifts beyond pairing rings. Add disposition- and relationship-based gift reasons and acceptance, preserving item identity, reservations and custody history. Record a bounded contribution and thought, with the proposed special occasions and per-giver cooldown. Tracking issue: [#364](https://github.com/danhicks96/ostrog-public-ci/issues/364). Intake review: Give only a held or carried crafted item at the talk; fetch a stored piece first and exclude food gifts. An accepted gift becomes cherished and records Cherished.

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_carving_given_to_a_friend_carries_the_deed`: A holds a carving and has a close friend B nearby; within 5 days the carving is `Held(B)` and its story names the gift. Done when the test passes and the ledger drift check stays 0. Intake-review acceptance: Also test `a_stored_carving_is_fetched_before_it_is_given`: a carving stored twenty tiles away becomes Carried(giver) before Held(receiver), never moving directly from store to receiver.

### OST-418 · How often people comfort, insult and the rest is a guess until measured

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The new social verbs have no measured rates. Count each interaction and acceptance outcome with disposition splits on seeds 1-8 under all three deities for 600 days. Tune the weights against the issue targets and record proposed values and measured comparisons. Tracking issue: [#367](https://github.com/danhicks96/ostrog-public-ci/issues/367). Intake review: Require the shared ties report and expose a pure verb tally over recorded events, including the initiator's disposition half.

**Acceptance:** Test: the OST-412 to OST-417 tests pass with the tuned weights. Done when each verb fires 100+ times per seed and under a fifth of Chat's count; warm initiators comfort at least twice as often as cold ones; insults are under a third of all non-chat verbs; breaks per run do not rise by more than 10%. Intake-review acceptance: `social.rs::verb_tally_counts_a_built_log` counts three accepted warm comforts, one refused cold comfort and two chats as 3, 1 and 2 in their respective buckets.

### OST-420 · How fast people pair is not measured anywhere in the repo: add it to the ties section of the alive report

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

The repository does not measure the path from first talk to pairing. Track each unordered pair's first talk and talk count until Paired, then report days and talks as medians and quartiles and pairings within ten days after arrival. This is read-only measurement. Tracking issue: [#372](https://github.com/danhicks96/ostrog-public-ci/issues/372).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::courtship_stats_from_a_built_log`: a built list of 4 talks then a pairing 9 days after the first gives median 9 days, 4 talks (the counting is a pub fn the example calls, e.g. `hf_sim::social::courtship_stats`). Done when the census run on seed 5 reproduces the probe's median (16 days) within 1 day.

### OST-421 · Liking and love are the same number, so a best friend and a sweetheart cannot be told apart

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Friendship and romantic attraction use the same value. Add defaulted romance and per-person romantic inclination, plus stable pair attraction based on disposition fit and a seeded term. Exclude close kin, children and incompatible kinds; add no behavior consumer yet. Tracking issue: [#375](https://github.com/danhicks96/ostrog-public-ci/issues/375).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::attraction_is_stable_and_not_universal` (new file): attraction(a, b) == attraction(b, a), unchanged after a save and load; among 30 built adults, fewer than half of pairs exceed 0.6. Done when the test passes and the digest changes only by the new stored fields.

### OST-422 · Nobody asks anyone to be their partner, so nobody is ever told no

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The daily matcher pairs people without a proposal or refusal. Move the existing pairing effects to a shared pair helper and replace matching with a Propose interaction after established courtship. Acceptance uses mutual romance and mourning gates; refusal leaves a bounded rebuff and lowers romance. Tracking issue: [#377](https://github.com/danhicks96/ostrog-public-ci/issues/377). Intake review: Explicitly exclude household siblings arriving together even when their parent identifiers are absent; strong opening ties alone must not bypass kin exclusion.

**Acceptance:** Tests in `crates/hf-sim/tests/romance.rs`: `nobody_pairs_without_courting` (two at +1.0 opinion, familiarity 1.0, no courting, 60 days: not paired); `a_proposal_can_be_refused` (proposer's romance 0.8, receiver's 0.3: refused, `Rebuffed` held). The existing pairing guards in `crates/hf-sim/tests/qa_1020_medium.rs` (widow re-pairing, leaving ends a pairing) are rewritten to court first. Done when the tests pass and the OST-420 census shows median first talk to pairing above 25 days on seed 5.

### OST-423 · Couples pair a median 12 to 25 days after first talking, and the pace was never set against births

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Courtship duration is untuned. After the pairing census and courtship rules land, run seeds 1-8 under all three deities for 600 days, tune interaction and romance thresholds against the stated duration and population targets, and record the proposed decision and measurements. Tracking issue: [#380](https://github.com/danhicks96/ostrog-public-ci/issues/380).

**Acceptance:** Test: OST-421 to OST-422 tests pass with tuned constants. Done when, across seeds 1-8: median first talk to pairing 30-90 days; at least 1 refused proposal per 100 days per seed; share of adults paired at day 300 within 15 points of the pre-change census; births per run not lower than before.

### OST-800 · M8 ship: done when the final packages are shipped and every release check is ticked

**Milestone:** Make the inner life visible and trustworthy · **State:** In review · **Developer:** Ostrog CI Windows (OW) · **Public PR:** [#886](https://github.com/danhicks96/ostrog-public-ci/pull/886)

Epic M8: ship. Tracking issue: [#142](https://github.com/danhicks96/ostrog-public-ci/issues/142).

**Acceptance:** See the tracking issue.

### OST-801 · M9 breadth: done when each of the 33 content lists has shipped its checkpoint

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Epic M9: breadth (content lists). Tracking issue: [#146](https://github.com/danhicks96/ostrog-public-ci/issues/146).

**Acceptance:** See the tracking issue.

### OST-802 · rng: two purpose tags share the value 56 (WORLDGEN_SCREE and CASCADE)

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** None · **Public PR:** None

rng: two purpose tags share the value 56 (WORLDGEN_SCREE and CASCADE). Tracking issue: [#153](https://github.com/danhicks96/ostrog-public-ci/issues/153). Already implemented on main before the public history (first source-only snapshot): `WORLDGEN_SCREE` is 61, and `rng::tests::purpose_tags_are_unique` guards it.

**Acceptance:** See the tracking issue.

### OST-803 · Grief is over in a week: the widowed re-pair on day 8, nobody visits a grave, and nothing lasting changes

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and story. The Sims plays out mourning at the urn or grave over days and lets a ghost or a keepsake bring it back; RimWorld keeps a dead spouse's or child's thought for many days with its own stacking, and a funeral gives a closing thought; Dwarf Fortress lets a death resurface years later as a long-term memory. In ostrog the loss is noticed for a week and then the person is the same as before, with a new partner. A watcher sees no mourning, no grave visit, no anniversary: the death is a line in the feed. Tracking issue: [#157](https://github.com/danhicks96/ostrog-public-ci/issues/157).

**Depends on:** OST-801, OST-830

**Acceptance:** Done when every slice is closed and, on seeds 1-8 × three deities: share of widowed people who re-pair within 10 days ≤ 10% (now 17 of 29), median gap ≥ 20 days (one year); for each death of a partner or child with a surviving mourner, the mourner's 30-day mean mood afterwards is at least 0.2 below the 30 days before (needs a related item); at least one grave visit by a mourner for 80% of such deaths whose grave exists; Remembered events ≤ 1 per mourner per 5 days (no spam). What would a normal person do here? Mourn for weeks, go to the grave, wear the dead one's blade and think of them, and avoid courting someone new on day 8.

### OST-804 · Nothing in the feed or the inspect panel says who is mourning, who sat at a grave or who remembered

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A visit to a grave nobody can read about is invisible to a second-monitor watcher. Tracking issue: [#163](https://github.com/danhicks96/ostrog-public-ci/issues/163).

**Depends on:** OST-803

**Acceptance:** Test: `tests/why.rs::inspect_names_who_they_mourn` (a built bereavement shows the line); narration covered by a `narrate` unit test for each new event. Done when both pass and a screenshot of the inspect panel is attached.

### OST-805 · Nothing shows that someone has changed, such as growing wary after an attack or quiet after a death

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Change you cannot see does not exist for a watcher. Tracking issue: [#201](https://github.com/danhicks96/ostrog-public-ci/issues/201).

**Depends on:** OST-804

**Foundation landed:** the `core_shifts` record, the `Changed` event, its narration and a first cause (a loss) are in `mind::core_shift`. What remains is the inspect section.

**Acceptance:** Test: `tests/why.rs::inspect_says_how_they_have_changed` (a built shift shows one line naming its cause). Done when the test passes and an inspect screenshot is attached.

### OST-806 · The inspect panel gives no readable account of what has happened to a person

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Clicking a person should answer "what has happened to them": the three things they would tell you first. Tracking issue: [#219](https://github.com/danhicks96/ostrog-public-ci/issues/219).

**Depends on:** OST-805, OST-804

**Acceptance:** Test: `tests/why.rs::inspect_lists_their_episodes` (a built person with two episodes: both lines appear, most vivid first). Done when the test passes and an inspect screenshot is attached.

### OST-807 · Someone awake in the small hours loiters, talks and eats in the dark instead of doing the quiet first jobs

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and rule 7. An early riser should do the quiet first jobs (water, the fire, cooking), not wander in the dark. Tracking issue: [#234](https://github.com/danhicks96/ostrog-public-ci/issues/234).

**Acceptance:** Test: `tests/night_sleep.rs::nobody_loiters_in_the_small_hours`. An early riser (offset -2) on day 3 between 04:00 and 06:00, with a cook order open: they work, and their wander ticks are 0. Done when it passes and `examples/night_awake.rs` shows awake-and-loitering at 02:00 no higher than today.

### OST-808 · Likes are invisible: no line says someone went to the work they love or their favourite spot

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Watcher. The click-through and the feed are where a watcher learns that this is the one who loves the forge. Tracking issue: [#239](https://github.com/danhicks96/ostrog-public-ci/issues/239).

**Acceptance:** Test: `tests/why_lens.rs::liked_work_is_named`. A liked-work choice yields one `Chose` row a day, and the inspect list carries "loves <family>". Done when it passes.

### OST-809 · A walk with no way through leaves someone 'resting a moment' with no sign they are stuck

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1307](https://github.com/danhicks96/ostrog-public-ci/pull/1307)

A watcher cannot tell a stuck person from one resting, so a stranded person who later starves looks idle, not trapped. Tracking issue: [#243](https://github.com/danhicks96/ostrog-public-ci/issues/243).

**Acceptance:** `crates/hf-sim/tests/activity_reasons.rs::a_walk_with_no_way_reads_waiting_for_a_way`: a person walled in, with a goal outside the walls, is `Staying { why: NoWayThrough }`, and `describe()` says "waiting for a way through". Done when no path failure produces `Loitering`.

### OST-810 · People in an observance ring, at a shrine, at a meeting or on high ground in a flood read 'resting a moment'

**Milestone:** Make the inner life visible and trustworthy · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1318](https://github.com/danhicks96/ostrog-public-ci/pull/1318)

These are some of the most story-bearing moments (a rite, a pilgrimage in hard times, a flood), and they look like idling. Tracking issue: [#246](https://github.com/danhicks96/ostrog-public-ci/issues/246).

**Acceptance:** `crates/hf-sim/tests/activity_reasons.rs::an_observance_ring_reads_at_observance`: a community at its observance; each attendee in the ring is `Staying { why: AtObservance }`. Existing observance, heresy, pilgrimage and flood tests pass. Done when `Activity::Loitering {` is set only by `decide.rs` for `Goal::Loiter` and no goal, and in tests.

### OST-811 · People at the hearth, warming at a fire, searching or dazed all stand in the same idle loop on screen

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher. The Sims and RimWorld both make a glance enough: a seated circle round a fire reads as an evening's company, and a hunched, still figure reads as someone in a bad way. Here, the most common sight on screen, half of everyone's waking hours, is one idle loop. The audit's watcher score (3/10) names "a third of them standing still" as the first thing a glance sees. Tracking issue: [#249](https://github.com/danhicks96/ostrog-public-ci/issues/249).

**Depends on:** OST-812, OST-813, OST-814, OST-815, OST-854, OST-816

**Acceptance:** Each slice's named test (`crates/hf-godot/src/lib.rs`: `staying_reasons_have_their_poses_without_changing_priority`, `hearth_sitters_face_the_hearth`, `agent_row_carries_doing`; `tools/gd_test.gd`: `test_staying_poses_use_sit_glance_and_still_frames`, `test_a_seated_hearth_circle_is_a_gathering`, `test_agent_stride_matches_the_bridge`). `tools/shots/shot.sh` at 19:00 on seed 1 day 10 shows the hearth circle seated. A before-and-after pair goes in the PR. Probe on seeds 1-8: the share of awake person-hours drawn as pose 0 falls from about 50% to under 20%.

### OST-812 · The game hands the screen one pose for every reason a person stands still

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: the first step that lets a glance tell a hearth evening from a daze (OST-811). Tracking issue: [#253](https://github.com/danhicks96/ostrog-public-ci/issues/253).

**Depends on:** OST-811

**Acceptance:** `crates/hf-godot/src/lib.rs` tests: `staying_reasons_have_their_poses_without_changing_priority`, beside `talking_and_eating_have_dedicated_poses_without_changing_priority` (`:3931`). It sets each `Stay` on one person and asserts the pose, then asserts that a path step still gives 1 and a fresh fight still gives 6. Done when the test passes and `cargo test -p hf-godot` is green.

### OST-813 · Nobody is ever drawn sitting, though the people sheet has a seated frame

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a seated circle round a fire is the cheapest picture of an evening's company that the art already allows. Tracking issue: [#256](https://github.com/danhicks96/ostrog-public-ci/issues/256).

**Depends on:** OST-812, OST-811

**Acceptance:** `tools/gd_test.gd::test_staying_poses_use_sit_glance_and_still_frames`: asserts `Rules.stay_frame` for 13-16 and −1 for 0. One `tools/shots/shot.sh` image of seed 1 at 19:00 on day 10 with the hearth circle seated, attached to the PR. Done when the shot shows people sitting at the hearth.

### OST-814 · A full hearth evening does not count as a gathering for the music

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: the evening is the day's social peak and the score should know it. Tracking issue: [#259](https://github.com/danhicks96/ostrog-public-ci/issues/259).

**Depends on:** OST-812, OST-811

**Acceptance:** `tools/gd_test.gd::test_a_seated_hearth_circle_is_a_gathering`: a row set of three pose-13 people gives `gathering == true`; three pose-0 people give false. Done when the test passes.

### OST-815 · People sitting at the hearth face any which way, often away from the fire

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a circle facing inward reads as company; a scatter facing outward reads as strangers. Tracking issue: [#262](https://github.com/danhicks96/ostrog-public-ci/issues/262).

**Depends on:** OST-812, OST-811

**Acceptance:** `crates/hf-godot/src/lib.rs` tests: `hearth_sitters_face_the_hearth`, which puts a hearth at (10,10) and a sitter at (11,11) and asserts the facing emitted points toward (10,10). Done when the test passes.

### OST-816 · There is no frame for warming hands at a fire or for a hunched, dazed figure

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a hands-to-the-fire pose and a slumped figure are the two most legible states this area adds. Tracking issue: [#266](https://github.com/danhicks96/ostrog-public-ci/issues/266).

**Depends on:** OST-813, OST-811

**Acceptance:** `tools/gd_test.gd::test_warm_and_slump_frames_exist_on_the_people_sheet`: the sheet width covers the new columns. A contact sheet and an in-game shot, reviewed before acceptance. Done when both frames show in game.

### OST-817 · Pastimes have no data: what each is, how long, where, and who leans to it

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1316](https://github.com/danhicks96/ostrog-public-ci/pull/1316)

Pastimes vary by people and will grow (a related item-a related item). Keeping them as data lets content grow without code. Tracking issue: [#269](https://github.com/danhicks96/ostrog-public-ci/issues/269).

**Acceptance:** `crates/hf-sim/tests/leisure.rs::every_pastime_has_a_row`: every `Pastime` variant has a `PastimeDef`, and a missing row fails with its name. Done when the test passes.

### OST-818 · Children never run about playing together near camp

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

The first visible sign of childhood. Tracking issue: [#272](https://github.com/danhicks96/ostrog-public-ci/issues/272).

**Acceptance:** `crates/hf-sim/tests/childhood.rs::children_play_together_near_camp`: three children aged 6-10 in a secure camp at 10:00. Within 2 game-hours at least two are in `Leisure { Play }`, and none is more than 10 tiles from camp. `crates/hf-sim/tests/childhood.rs::a_hungry_child_does_not_play`. Done when both pass.

### OST-819 · There are no toys: a carved figure is a treasure or a store item, never a child's

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A toy gives a child a possession, a memory and a link to whoever made it. That is the small, personal history D57 wants objects to carry. Tracking issue: [#275](https://github.com/danhicks96/ostrog-public-ci/issues/275).

**Depends on:** OST-818

**Acceptance:** `crates/hf-sim/tests/childhood.rs::a_whittled_figure_becomes_a_childs_toy`: a plain figurine in the store and a child at play. The child carries it, its history has the toy entry, and a named masterwork beside it is left alone. Done when the test passes.

### OST-820 · Nobody sweeps: floors never get dirty and never get cleaned

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1067](https://github.com/danhicks96/ostrog-public-ci/pull/1067)

RimWorld's cleaning is the most common small chore, and it gives room quality a lever people pull. Tracking issue: [#279](https://github.com/danhicks96/ostrog-public-ci/issues/279).

**Acceptance:** `crates/hf-sim/tests/chores.rs::a_dirty_floor_is_swept`: a house at dirt 0.7 and an orderly secure resident; dirt falls below 0.3 within a day. Done when the test passes.

### OST-821 · Someone sitting on a stool is drawn standing on it

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a meal at a table should look like one. Tracking issue: [#282](https://github.com/danhicks96/ostrog-public-ci/issues/282).

**Depends on:** OST-812, OST-811

**Acceptance:** `crates/hf-godot/src/lib.rs` tests: `a_person_on_a_stool_is_drawn_sitting`. Done when the test passes and a shot of a table meal is attached.

### OST-822 · The inspect panel never says what someone's room is like

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1291](https://github.com/danhicks96/ostrog-public-ci/pull/1291)

Watcher: "sleeps in a cramped, dirty room" is a line that makes a house worth clicking. Tracking issue: [#285](https://github.com/danhicks96/ostrog-public-ci/issues/285).

**Acceptance:** `tools/gd_test.gd::test_person_inspection_shows_their_room`. `crates/hf-godot/src/lib.rs` tests: `room_phrase_reads_the_room`. Done when both pass.

### OST-824 · Decided: the colony planner posts suggestions that people take up, with a 6-hour survival fallback (amends D29 and D25)

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1352](https://github.com/danhicks96/ostrog-public-ci/pull/1352)

Every later slice of a related item changes who decides. That is the maintainer's call, because it touches an accepted row. Tracking issue: [#292](https://github.com/danhicks96/ostrog-public-ci/issues/292).

**Acceptance:** Done when: a DECISIONS row with Who `the maintainer` and Status `accepted` exists for this, and a related item is updated to the chosen option (option 3 closes OST-825-OST-105). No test: this slice is a decision.

### OST-825 · The planner's intentions are invisible until they are orders: write them as suggestions too, in shadow

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1382](https://github.com/danhicks96/ostrog-public-ci/pull/1382)

A shadow list lets each later slice switch one kind from posting to adoption, with nothing else changing. Tracking issue: [#295](https://github.com/danhicks96/ostrog-public-ci/issues/295).

**Depends on:** OST-824 (landed in #1352). D137 allows people to take up suggestions for their own reasons. Keep orders and decisions unchanged while recording the suggestions here.

**Acceptance:** Test `crates/hf-sim/tests/suggestions.rs::the_planner_writes_a_suggestion_for_each_furniture_post`. Digests are unchanged apart from the saved field (logged). Done when: it passes.

### OST-826 · Nothing guarantees the first field or shelter gets built if no one volunteers for it

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1550](https://github.com/danhicks96/ostrog-public-ci/pull/1550)

Before any survival kind moves to adoption (a related item, OST-105), rule 7 must hold even if nobody wants the work. Tracking issue: [#298](https://github.com/danhicks96/ostrog-public-ci/issues/298).

**Depends on:** OST-825

**Acceptance:** Test `crates/hf-sim/tests/suggestions.rs::the_first_shelter_is_built_before_the_first_night_even_unadopted`. Test `suggestions.rs::a_short_store_gets_its_field_within_six_hours`. Done when: both pass.

**Verification:** #1550 merged at `335c23ac`. All ten suggestion tests passed again on the identical source tree. With a pending offer the short store received 22 unowned sowing orders at six hours and the first shelter was completed before night when the resident knew of a reachable plank. Without the plank the roof stayed unfinished. Repeated passes, reload and the next date preserved order identity and the daily notice limit. The ordinary planner still posts directly until adoption is enabled.

### OST-827 · A watcher cannot see whose house or bed anything is

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

"Whose house is that?" should be one click. Tracking issue: [#301](https://github.com/danhicks96/ostrog-public-ci/issues/301).

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::the_person_panel_names_where_they_sleep` (read-model helper in `hf-sim` `view/`). A GDScript check pass and a `tools/shots/shot.sh` screenshot on the PR. Done when: both panels show it.

### OST-828 · The inspect panel lists a person's things but not which they treasure or why

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1300](https://github.com/danhicks96/ostrog-public-ci/pull/1300)

"Gooskge's blade, treasured" at a click tells a life. Tracking issue: [#305](https://github.com/danhicks96/ostrog-public-ci/issues/305).

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::an_heirloom_line_names_whose_it_was_and_that_it_is_treasured` (the line builder moved, or mirrored, in `hf-sim` `view/` so it is testable without Godot). A GDScript check pass. Done when: it passes.

### OST-829 · An exiled partner is still loved in full three hundred days on, and gossip about them counts as having met them

**Milestone:** Make the inner life visible and trustworthy · **State:** Claimed · **Developer:** Ostrog CI · **Public PR:** Pending

Inner life. In The Sims a friendship you stop tending drifts down toward acquaintance; in Dwarf Fortress friends who stop meeting slowly become mere acquaintances. Without fading there is no drifting apart, no reunion that matters, no "they used to be close". A watcher sees a valley where everyone loves everyone they ever met, the dead and the exiled included, for ever. Tracking issue: [#308](https://github.com/danhicks96/ostrog-public-ci/issues/308).

**Acceptance:** All slices merged; on the a related item census, seeds 5-8 to day 600, all three deities: share of living colonists' top-5 ties at exactly +1.00 under 40% (now 91-94% at day 600); median opinion toward people exiled or departed more than 100 days under +0.4. Normal-person check: someone who has not seen a friend for a season still likes them, but less keenly; nobody forgets a parent.

### OST-830 · A partner sent into exile or away for weeks on a caravan is never missed by anyone who stayed

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and story. The Sims shows a sim missing an absent loved one and a burst of joy at reunion; RimWorld gives a "lost my lover" style thought that names who. Longing is what makes an absence visible to a watcher, and it is the motive behind visits, waiting at the edge of the valley, and reunions worth narrating. Tracking issue: [#311](https://github.com/danhicks96/ostrog-public-ci/issues/311).

**Depends on:** OST-829, OST-803

**Acceptance:** All slices merged. Probe, seeds 1-8, all three deities: every partner or parent left behind by a caravan of 5+ days, an exile or a departure has a `Longing` thought within a day; at least one `reunited` line per seed per 100 days; at least 3 journeys per seed made "to see" a named person. Normal-person check: when your partner is gone for weeks, you think of them, and you are glad when they come back.

### OST-831 · The inspect panel calls every well-liked person a "friend" and cannot say rival, mentor or enemy

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A watcher clicking someone should see the people that matter to them, named as what they are. Tracking issue: [#314](https://github.com/danhicks96/ostrog-public-ci/issues/314).

**Depends on:** OST-403 (tie kinds on a relation); mentor and apprentice also need the OST-402 slice that adds them.

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::inspect_names_a_rival_as_a_rival` (or the godot crate's own test module if the view test cannot reach it): a Rival at -0.5 reads "rival", not "dislikes". Done when the test passes and a screenshot of the panel is attached to the PR.

### OST-832 · A watcher cannot ask why someone chose to needle or console another, and new verbs would flood the feed

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#2160](https://github.com/danhicks96/ostrog-public-ci/pull/2160)

A choice that cannot be explained looks random; a feed full of chatter hides the story. Tracking issue: [#317](https://github.com/danhicks96/ostrog-public-ci/issues/317).

**Acceptance:** Test `crates/hf-sim/tests/why.rs::a_chosen_interaction_has_a_reason`: a forced comfort gives an `Interacted` event whose `because` names the grief. Done when the test passes.

**Verification:** No pull request of its own landed it: its branch pull request (#1514) was folded into train 76 (#2160, `11d8659f`), the pull request named above. `why.rs::a_chosen_interaction_has_a_reason` passed on the train's four required checks and on those of every train since. The issue (#317) is closed.

### OST-833 · Nobody singles anyone out with a warm word, and nobody is ever turned away

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Courting is the visible half of romance: seeking someone out, a warm word, a refusal. Tracking issue: [#321](https://github.com/danhicks96/ostrog-public-ci/issues/321).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::courting_builds_romance_only_when_welcome`: with high mutual attraction, 10 court interactions raise romance above 0.5 both ways; with the receiver's attraction at 0.1, romance stays near 0 and the initiator holds `Rebuffed`. Done when the test passes.

### OST-834 · Clicking someone does not say whom they are courting or who is courting them

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A watcher following a courtship needs to see it on the person. Tracking issue: [#324](https://github.com/danhicks96/ostrog-public-ci/issues/324).

**Depends on:** OST-108, OST-831

**Acceptance:** Test in the godot crate's test module (or `crates/hf-sim/tests/client_view.rs` if the panel's text builder is reachable there): `inspect_shows_courting`. Done when the test passes and a screenshot is attached to the PR.

### OST-836 · A watcher cannot see what anyone is known for, in the inspect panel or the feed

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Standing that cannot be seen cannot be followed. Tracking issue: [#330](https://github.com/danhicks96/ostrog-public-ci/issues/330).

**Depends on:** OST-109, OST-835

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_reputation_forms_once_and_is_told`: five community members hold `Tended` regards of A; one `BecameKnownFor` event is pushed, and not again the next day. Done when the test passes and a screenshot of the panel is in the PR.

### OST-837 · People cannot hear: a scream, a fight or a roof falling in next door goes unheard by everyone

**Milestone:** Make the inner life visible and trustworthy · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

- Inner life and the living world. - In Dwarf Fortress, noise and screams carry. In RimWorld, sleep is disturbed by noise. In The Sims, a crash or a crying baby next door draws people. - A watcher should see a house wake at a scream, a parent run towards a cry, and people drift to the hearth where singing is. - Humans being deaf is not a design statement. It is an unbuilt one: the design doc's own reason for hearing ("hear a fight or a collapse they cannot see") applies to people most of all. Tracking issue: [#334](https://github.com/danhicks96/ostrog-public-ci/issues/334).

**Acceptance:** Soak, seeds 1-8 and all three deities: at least 80% of people within 12 tiles of a death by violence hear it. When a child is wounded at night, a parent within hearing wakes and goes toward the child in at least 70% of cases (scenario-measured). The hearing pass costs under 0.1 ms mean at 500 people, as `docs/design-peoples.md:1282-1283` estimates.

### OST-838 · Decided: every kind with ears hears loud sounds and every kind with a nose smells strong smells; keen senses add range

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1031](https://github.com/danhicks96/ostrog-public-ci/pull/1031)

OST-837 and OST-839 need a ruling. Either the stat changes for humans, which reshapes every human's look and the P4 tests, or a second notion, ordinary senses for loud sounds and strong smells, sits beside it. Tracking issue: [#337](https://github.com/danhicks96/ostrog-public-ci/issues/337).

**Acceptance:** Done when the DECISIONS row and the design-doc change are merged. No code; no test.

### OST-839 · People cannot smell: smoke from a fire over the hill, a body left lying, or supper cooking reaches no one

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

- Living world and rule 8. - In Dwarf Fortress, miasma from rotting matter upsets dwarves nearby. In RimWorld, a corpse in view or nearby brings bad thoughts and people stay away from it. - A watcher should see someone stop, sniff the air, and turn toward smoke. A camp should grumble about a body left lying until someone buries it. Tracking issue: [#340](https://github.com/danhicks96/ostrog-public-ci/issues/340).

**Depends on:** OST-838, OST-837

**Acceptance:** Soak, seeds 1-8 and all three deities: fire deaths and fire size (`FireOut.burned`) within 10% of master after a related item; time from death to burial falls by at least 20% in communities with unburied dead; perceive's mean cost within +3% at 500 people.

### OST-840 · The inspect panel cannot tell a watcher that someone is soaked to the skin

**Milestone:** Make the inner life visible and trustworthy · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

Rule 10: a visual clue must have a physical cause. Once `wet` exists, the panel and later a sprite tint can show it truthfully. Tracking issue: [#343](https://github.com/danhicks96/ostrog-public-ci/issues/343).

**Acceptance:** Test: `crates/hf-sim/tests/client_view.rs::the_view_says_who_is_soaked`. The view words for an agent with `wet` 0.9 include "soaked to the skin", and for 0.0 include neither phrase. Done when the test passes and the GDScript check passes.

### OST-841 · Decided: an emptied valley stays empty until a pressed neighbour that knows it is empty sends a party to settle

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1355](https://github.com/danhicks96/ostrog-public-ci/pull/1355)

Story engine. a related item changes an accepted decision. It must be the maintainer's call, not an agent's. Tracking issue: [#347](https://github.com/danhicks96/ostrog-public-ci/issues/347).

**Acceptance:** Done when the maintainer has accepted, changed or rejected the row. OST-129 onward wait on it. No code changes in this slice.

### OST-842 · Nothing hurts: the badly wounded carry on as if well, and pain never sends anyone to bed or puts them down

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Living world and inner life. RimWorld sums pain from every injury (scaled by part and treatment), shows it as a mood penalty in bands (minor, serious, intense, mind-shattering), lowers consciousness with it, and drops a pawn when pain passes the shock threshold; that is why a battle leaves people lying in the snow and a doctor's medicine matters. Dwarf Fortress has pain, and creatures that "pass out from pain". Here a body takes damage and keeps going, so injury cannot be a story beat on its own. Tracking issue: [#350](https://github.com/danhicks96/ostrog-public-ci/issues/350).

**Acceptance:** All slices merged with their guards. In the 600-day soaks of seeds 1-8 on all three deities: at least one `Down` per 100 wounds of 0.5 or worse; people with pain ≥ 0.35 spend at least three times the daytime hours in bed of people with none; no `Down` lasts past the end of the pain that caused it. What would a normal person do here? Someone in agony lies down and is looked after; they do not go and haul logs.

### OST-843 · A hearth warms people standing outside the wall, and a bare roof counts as a warm room

**Milestone:** Make the inner life visible and trustworthy · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1278](https://github.com/danhicks96/ostrog-public-ci/pull/1278)

This is the slice a watcher sees: people in a half-built house shiver, and the fire's room is where the family gathers. Tracking issue: [#353](https://github.com/danhicks96/ostrog-public-ci/issues/353).

**Acceptance:** New tests in `crates/hf-sim/tests/thermal.rs`: `a_hearth_does_not_warm_through_a_stone_wall` (a person outside a stone house with a lit hearth inside, 2 tiles from it, loses warmth at -8 °C; one inside does not) and `a_roof_without_walls_is_no_warmer_than_the_open` (a person under a lone roof loses warmth at -8 °C, at no less than half the rate of one in the open). Done when both pass and `tests/winter_forage.rs` and `tests/shelter.rs` stay green.

### OST-844 · Decided: mud after rain and lying snow slow walkers (+2 mud, +1 or +3 snow, worn paths halve snow); path planning unchanged

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1363](https://github.com/danhicks96/ostrog-public-ci/pull/1363)

a related item cannot be built without this call, and it changes every path in winter; it should not be decided by the back door (D90's own words). Tracking issue: [#356](https://github.com/danhicks96/ostrog-public-ci/issues/356).

**Acceptance:** Done when the maintainer's answer is recorded in DECISIONS.md and quoted in a related item.

### OST-845 · Mood cues cannot be judged on screen while mood is pinned high, and their frame cost is unknown

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Part of a related item: the cue is only worth having if a viewer can name who is unhappy without a click. Tracking issue: [#360](https://github.com/danhicks96/ostrog-public-ci/issues/360).

**Acceptance:** Measured: at the crisis hours at least a quarter of people on screen show low or miserable pips; on calm days most show content; added frame cost under 0.3 ms. Done when the review README records both numbers.

**Released 19 December.** Needs a screen to read the mood cues on and a frame-time measurement on real hardware.

### OST-846 · You cannot tell who is who without clicking: sprites are unnamed and no bar of the colonists stays on screen

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Pillar: watcher. RimWorld's colonist bar keeps every colonist's portrait, name and mood state along the top of the screen, shrinking and grouping as the colony grows; a click jumps to them, and a mental break or a downed colonist is flagged right there. The Sims lets you see the household's faces and moods at all times. Here the glance question "what makes them care?" needs names: a viewer cannot follow "Rossa" across a season if Rossa is one of sixty identical figures. Tracking issue: [#363](https://github.com/danhicks96/ostrog-public-ci/issues/363).

**Acceptance:** Each slice's named test passes (a related item-a related item); OST-850 records the frame cost (under 0.5 ms added at 500 people). Overall: at normal zoom on seeds 5 and 7 at day 300, every person on screen can be named without a click with tags set to "everyone"; with the default setting the bar shows the favourites and the flagged; the click-only session (a related item method) can follow anyone from the bar. What would a normal person do here: a watcher who looks away for a minute finds Rossa again in under five seconds.

### OST-847 · Nothing decides who a glance should see first when sixty people share the valley

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-846. RimWorld's bar puts the drafted and downed where the eye goes; here favourites and anyone in trouble should come first. Tracking issue: [#366](https://github.com/danhicks96/ostrog-public-ci/issues/366).

**Depends on:** OST-846

**Acceptance:** Test `tools/gd_test.gd::test_colonist_bar_orders_favourites_then_flagged` (a built row array of six people gives the expected order). Done when the rule is documented in the function comment.

### OST-848 · There is no always-on strip of the colonists: to see who is who you open a panel or hover each sprite

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-846. RimWorld's colonist bar keeps every face and name on screen; a click jumps to them. Tracking issue: [#369](https://github.com/danhicks96/ostrog-public-ci/issues/369).

**Depends on:** OST-847, OST-846

**Acceptance:** Test `tools/gd_test.gd::test_colonist_bar_click_selects_and_centres` (a built bar of three rows; a simulated click sets `selected_id` and the camera target). Done when a shot at 1x shows the strip with names, and the scripted click-only session (a related item method) can follow someone from it.

### OST-849 · A colonist strip would overflow the screen once a valley holds seventy people

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-846. RimWorld's bar shrinks its portraits as the colony grows and groups by map; the strip must stay one line. Tracking issue: [#373](https://github.com/danhicks96/ostrog-public-ci/issues/373).

**Depends on:** OST-848, OST-846

**Acceptance:** Test `tools/gd_test.gd::test_colonist_bar_shrinks_then_pages` (10 people at 1280 px gives 48 px cells and no "+N"; 80 people gives 24 px cells and a "+N" with the right count). Done when a shot of seed 7 at day 300 shows one line.

### OST-850 · Measure what the colonist strip and name tags cost a frame with 500 people

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-846: a glance aid must not cost the frame budget. Tracking issue: [#376](https://github.com/danhicks96/ostrog-public-ci/issues/376).

**Depends on:** OST-848, OST-846

**Acceptance:** Measured: the strip and "everyone" tags add under 0.5 ms a frame together. Done when the numbers are in the review README.

### OST-851 · Half the people awake are standing still, with nothing to show what any of them is doing

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Pillar: watcher. VISION.md's first line is "glance over from work and see people doing recognisable things for recognisable reasons". The Sims shows an interaction icon and a thought bubble for what a Sim is about to do; RimWorld's colonist tooltip and the job line over a selected pawn answer "what are they doing?" in a word. Here a person warming at the hearth, one keeping watch, one searching for food and one with nothing to do look identical. Tracking issue: [#379](https://github.com/danhicks96/ostrog-public-ci/issues/379).

**Acceptance:** Each slice's named test passes (OST-853-OST-858). Overall: the glance census (OST-852, OST-858) shows awake person-hours with no intent cue (standing about or none) under 15% on seeds 1-8 after a related item, against about 52% today; on an evening shot at 1x and 2x on seeds 5 and 8 a reviewer can say what at least 8 of 10 people on screen are doing without a click.

### OST-852 · Nobody measures how much of the waking day passes with nothing shown over anyone's head

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: the intent icons and a related item need a number in the repo to aim at. Tracking issue: [#382](https://github.com/danhicks96/ostrog-public-ci/issues/382).

**Depends on:** OST-851

**Acceptance:** Measured: the census reproduces the probe within 2 points on seeds 5-8 (about 52% loitering + idle, about 1-3% with a cue). Done when `ostrog soak --alive` prints `cue_share` and the baseline table is in OST-851.

### OST-853 · Nothing says what a person is about to do: a walk to bed and a walk to nowhere look the same

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851. The Sims' interaction queue icon says what a Sim is on the way to do; a glance should read "on the way to bed". Tracking issue: [#385](https://github.com/danhicks96/ostrog-public-ci/issues/385).

**Depends on:** OST-852, OST-851

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::intent_names_where_a_walk_is_going` (built agents going to a bed, to water and to a talk, and one idle, give ToSleep, ToDrink, ToTalk, StandingAbout). Done when `view::intent` is listed in `view/mod.rs` and documented.

### OST-854 · The per-person row the client draws does not say what a person means to do

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: the renderer needs the intent in the row it already reads. Tracking issue: [#387](https://github.com/danhicks96/ostrog-public-ci/issues/387).

**Depends on:** OST-853, OST-851, OST-811

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::agent_row_carries_intent` (a person going to a bed gives ToSleep in the new field). Done when the GD suite passes with the new stride.

### OST-855 · Hover and People rows call a walk to the hearth "heading off to loitering"

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: the panel's words and the icon must say the same thing. Tracking issue: [#389](https://github.com/danhicks96/ostrog-public-ci/issues/389).

**Depends on:** OST-853, OST-851, OST-846

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::person_row_activity_uses_intent_words` (a person going to a bed reads "on the way to bed"). Done when a People panel shot shows the new words.

### OST-856 · There is no picture for "on the way to bed", "warming at the fire" or "keeping watch"

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: intent icons need art with provenance before the client can draw them. Tracking issue: [#391](https://github.com/danhicks96/ostrog-public-ci/issues/391).

**Depends on:** OST-853, OST-851

**Acceptance:** Test `tools/gd_test.gd::test_intent_icon_art_exists` (every name in `INTENT_ICON` loads). Done when a contact sheet is in `docs/reviews/` and the provenance check passes.

### OST-857 · Someone fleeing, mourning or keeping watch has no icon over their head; only a person at work does

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851. VISION.md: "see people doing recognisable things for recognisable reasons". Tracking issue: [#393](https://github.com/danhicks96/ostrog-public-ci/issues/393).

**Depends on:** OST-854, OST-856, OST-851

**Acceptance:** Test `tools/gd_test.gd::test_intent_icon_priority_and_zoom_gate` (fleeing beats a work tool at 1x; to-bed hides at 1x and shows at 2x; work tool beats to-bed). Done when a `--shot` at 2x of an evening on seed 5 shows intent icons on most standing or walking people.

### OST-858 · When standing about is split into real activities, each must get its own intent and the census must move

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: the icons are only as distinct as the activities behind them. Tracking issue: [#395](https://github.com/danhicks96/ostrog-public-ci/issues/395).

**Depends on:** OST-857, OST-851

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::each_leisure_activity_has_its_own_intent` (one built agent per a related item activity; no two share an intent and none is StandingAbout). Measured: awake person-hours with intent StandingAbout or None under 15% on seeds 1-8 (about 52% today). Done when both hold.

### OST-859 · On a second monitor the game is never focused while you watch, so "away" is measured from your last click

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Part of a related item: presence is when the viewer last touched or looked at the game, which input over the window measures far better than OS focus. Tracking issue: [#397](https://github.com/danhicks96/ostrog-public-ci/issues/397).

**Acceptance:** Test `tools/gd_test.gd::test_catch_up_opens_on_return_after_idle_with_news` (idle 400 s with news: due; idle 400 s with no news: not due; idle 30 s with news: not due). Done when a real-monitor check (a related item method) with the game on a second screen shows the card on returning the mouse after 5 minutes.

### OST-860 · There is no way to ask "what happened since I last looked?" except by unfocusing and refocusing the window

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#884](https://github.com/danhicks96/ostrog-public-ci/pull/884)

Part of a related item. RimWorld's letters stay until read; DF's announcements can be reopened. The catch-up should be one click away. Tracking issue: [#399](https://github.com/danhicks96/ostrog-public-ci/issues/399).

**Acceptance:** Test `tools/gd_test.gd::test_since_you_looked_button_opens_spans`. Clicking the bar opens `&"catchup"`. Clicking Yesterday displays the native card for the exact previous-day tick range. The click-only session opens it without a key or focus change.

**Verification:** #884 opened Catch Up by mouse at 1280 × 720 and checked the native Yesterday interval.

### OST-861 · A viewer who only ever glances never gets a summary of the day, because nothing opens one by itself

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#890](https://github.com/danhicks96/ostrog-public-ci/pull/890)

Part of a related item. RimWorld's letters arrive on their own and wait at the screen edge; a pure watcher should get the day's life changes the same way, never as a pause. Tracking issue: [#401](https://github.com/danhicks96/ostrog-public-ci/issues/401).

**Acceptance:** Test `tools/gd_test.gd::test_dawn_letter_stacks_and_never_pauses` with a quiet native card and three distinct days of native news. Play three days at 10× in the Linux client. Leave three dated letters waiting, with no change in speed and no panel opening by itself. Click the oldest to read its original day, then leave the other two waiting.

**Verification:** #898 observed three letters over three days at 10× with no pause or automatic panel opening.

### OST-865 · A feed line you missed is gone for good: there is no log to scroll back through

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#891](https://github.com/danhicks96/ostrog-public-ci/pull/891)

Part of OST-152. RimWorld's message log and DF's announcements list let you read what you missed. Tracking issue: [#411](https://github.com/danhicks96/ostrog-public-ci/issues/411).

**Acceptance:** Test `tools/gd_test.gd::test_feed_log_scrolls_and_filters` (450 pushed rows keep 400; the "lives and deaths" filter keeps the `died` and `born` rows; a name search keeps rows naming that person). Done when the click-only session can open it and jump to a line's place.

**Verification:** #898 checked the 400-row limit, scrolling and a mouse jump to a logged place at 1280 × 720.

### OST-866 · Nobody can tell without watching footage how many people in a glance are visibly busy

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher. The game is a second-monitor aquarium: what matters is the frame the camera is on when someone looks over. RimWorld and The Sims are legible at a glance because nearly everyone on screen has a pose for a purpose. A headless glance number lets a related item (activities) and a related item/OST-846 (mood and names on sprites) show progress without a footage session, and lets OST-158 catch a regression. Tracking issue: [#414](https://github.com/danhicks96/ostrog-public-ci/issues/414).

**Depends on:** OST-846

**Acceptance:** All slices merged; the OST-154 baseline reports `glance_readable` and `glance_eventful` per seed and deity; a related item's WE1 and WE4 are scored from them.

### OST-869 · The valley does not feel alive: mood is pinned at +1, feelings do not choose and ties never fade

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Epic: the North Star — people who feel alive (3/4/5/3 toward 10/10). Tracking issue: [#424](https://github.com/danhicks96/ostrog-public-ci/issues/424).

**Acceptance:** See the tracking issue.

### OST-870 · Childhood is not a stage: an hour-old baby is told of a death, a baby studies the portal stone and quarrels with her mother, a nine-year-old leads the winter observance

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#859](https://github.com/danhicks96/ostrog-public-ci/pull/859)

Inner life and living world. In The Sims and RimWorld a baby, a toddler and a child each look and act their age; here a newborn takes part in every adult act from its first hour, so a watcher cannot tell a family from a work crew, and a child's growing up has no beats to show. a related item and OST-818 give children their own play; these slices take away what children should not yet do. Tracking issue: [#427](https://github.com/danhicks96/ostrog-public-ci/issues/427).

**Acceptance:** The four-seed 700-day census met the issue criteria. There were no below-stage counts or fosterings of children whose parents were away. See the 2026-12-05 result in FIXLOG.

### OST-871 · Verdicts, amends, a siege wall falling and a ransom paid all happen with nobody there doing them

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Story engine and the labour rule (things are carried, made and done by someone). A hearing at the fire with the accused and witnesses there, amends paid in work the watcher can see, a host hacking at the gate while the valley's spears drive them off, and two strangers walking in with sacks to take their kinsman home: each turns a number into a scene. Today all four are invisible because nobody does them. Tracking issue: [#430](https://github.com/danhicks96/ostrog-public-ci/issues/430).

**Acceptance:** See the tracking issue.

### OST-872 · Things come from nothing: lamps burn on no fuel, firewood is never made or burned, fields are sown with no seed, and snares make meat from game three tiles away

**Milestone:** Make the inner life visible and trustworthy · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1569](https://github.com/danhicks96/ostrog-public-ci/pull/1569), [#1577](https://github.com/danhicks96/ostrog-public-ci/pull/1577), [#1580](https://github.com/danhicks96/ostrog-public-ci/pull/1580), [#1583](https://github.com/danhicks96/ostrog-public-ci/pull/1583), [#1592](https://github.com/danhicks96/ostrog-public-ci/pull/1592)

Living world, and the maintainer's rule that labour is real (docs/design-rules.md rule 2, D36). Dwarf Fortress and RimWorld both make fuel, seed and bait things that have to exist and be carried; that is where a winter's woodpile, a hungry spring that eats the seed corn, and a trapline come from. Here a watcher sees lamps glowing in an empty camp at noon, fields that never needed a harvest kept back, and meat appearing beside a snare no animal touched. Tracking issue: [#433](https://github.com/danhicks96/ostrog-public-ci/issues/433).

**Acceptance:** See the tracking issue.

### OST-874 · The Why? panel is text only, with nothing drawn on the map, and chance rolls leave no record

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Watcher and measurement. the maintainer asked for both. Watching one person, a developer needs to see where they are going, what they could see, which cue they missed and where a fear came from, on the map where the bug is. And the organic rule ("never bare rolls") cannot be enforced without a count of how many outcomes each day were set by a probability tied to no fact of the world. Tracking issue: [#437](https://github.com/danhicks96/ostrog-public-ci/issues/437).

**Acceptance:** See the tracking issue.

### OST-875 · Decided: childhood has three stages below grown (infant under 2, small child under 7, older child under 15), and what a child may do at each

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#859](https://github.com/danhicks96/ostrog-public-ci/pull/859)

Inner life. The gates in a related item to a related item need ages, and they are a design choice that changes how the game looks: when a child may first quarrel, hear of a death, or speak at the hearth. D93 says a slice that changes how the game works starts as a decision for the maintainer. Tracking issue: [#439](https://github.com/danhicks96/ostrog-public-ci/issues/439).

**Acceptance:** the maintainer's choice recorded as a DECISIONS.md row (proposed: "Childhood has three stages below grown: infant under 2, small child under 7, older child under 15, in years of the 20-day year, scaled to each kind's maturity; what each may do is set by stage"). Test: none (a decision); a related item carries the test. Measured: not a sim change. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-877 · A death on the road has no place, so the camera can never show it

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher. When word comes that someone died on the road, the story is at home: the partner told at the hearth, the rite given without a body. A camera that cannot see the news at all hides the loss from the watcher entirely. Tracking issue: [#443](https://github.com/danhicks96/ostrog-public-ci/issues/443).

**Depends on:** OST-161

**Acceptance:** Test `crates/hf-sim/tests/director.rs::word_of_a_death_on_the_road_draws_the_camera_home`: a director observes a `Died` with `at: None` whose agent belongs to a community with home H, while the current view is 40 tiles away and its dwell is over; `suggest` returns a target within 12 tiles of H. Measured: `glance_missed_major` for events with no place, before (100%) and after. the change log entry. Not a sim change. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-880 · Decided: fires and lamps burn firewood split from logs at the workbench, with a whole log as the fallback

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1379](https://github.com/danhicks96/ostrog-public-ci/pull/1379)

Living world. One fuel for every fire keeps the woodpile a single thing a watcher can read, and the choice decides whether splitting wood becomes daily work (a visible chore, the "work_share" key) or not. Tracking issue: [#447](https://github.com/danhicks96/ostrog-public-ci/issues/447).

**Acceptance:** DECISIONS.md row added with the option chosen and the numbers (fuel hours per item, split ratio). a related item carries a comment naming the chosen fuel. Measured: not a sim change. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-883 · Nothing on the map shows what the traced person is doing

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Watcher (debugging). the maintainer asked to see, for one person, "where they are going, what they can see, and what they noticed and missed", on the map. Today that means reading tile numbers off the panel and finding them by hand. Tracking issue: [#450](https://github.com/danhicks96/ostrog-public-ci/issues/450).

**Acceptance:** Test `tools/gd_test.gd::test_why_overlay_off_by_default`: a fresh client with a traced person draws no overlay lines; with the toggle on, the overlay's draw list holds one polyline and one circle. Shot: `tools/shots` run with `--inspect=<id> --why --why-overlay` on seed 1 day 3, attached to the PR. Measured: not a sim change. the change log entry. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-884 · When the traced person fails to see something a few tiles away, nothing says a wall was in the way

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher (debugging). "Why did she not see the fire?" is answered at a glance by a red line ending at a wall. Tracking issue: [#451](https://github.com/danhicks96/ostrog-public-ci/issues/451).

**Depends on:** OST-883

**Acceptance:** Test `crates/hf-sim/tests/why_lens.rs::a_wall_between_is_kept_as_a_blocked_line`: a traced person and a deer 6 tiles apart with a wall between: one `blocked` entry with the deer's tile; with the wall removed, none, and the deer is perceived. Test `crates/hf-sim/tests/why_lens.rs::tracing_does_not_change_the_simulation` (existing) still passes. the change log entry. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-885 · The inspect panel says the traced person is afraid but not where the fear came from

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher (debugging). A fear whose line ends at the ford where a wolf was seen is a working fear; a fear whose line ends at the valley's far side, at an event this person never saw, is a bug to chase (rule: no omniscient agents). Tracking issue: [#452](https://github.com/danhicks96/ostrog-public-ci/issues/452).

**Depends on:** OST-883

**Acceptance:** Test `tools/gd_test.gd::test_why_sources_draw_one_line_each`: a stub inspect dictionary with two sources draws two lines. Test `crates/hf-godot/src/lib.rs` (its `#[cfg(test)]` module) `why_sources_give_the_source_event_tile`: a traced person with a fear whose source event is at (10, 12, 3) gives one row with those coordinates. Measured: not a sim change. the change log one-line entry. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-886 · Measurement: spells, omens, the deity, thin places and newcomers roll dice that nothing counts

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Measurement. These are the rolls a related item and the newcomer work replace; the count before and after is the evidence that they went, and the daily `bare_rolls` is what an alive lint (OST-158) can later bound. Tracking issue: [#453](https://github.com/danhicks96/ostrog-public-ci/issues/453).

**Depends on:** OST-160

**Acceptance:** Test `crates/hf-sim/tests/debuglog.rs::converted_rolls_keep_the_digest`: seeds 1 and 2 at 30 days have the same digest as on master, with the log off and on. Test `crates/hf-sim/tests/debuglog.rs::a_spell_roll_is_logged_as_bare`: a 12-day run with the log on has at least one `roll` line with purpose `spell_begins` and empty facts, counted in `bare_rolls`. Measured: seeds 1-5 at 700 days with `--debug-log`, `tools/rolls.py` table of bare rolls per day by purpose pasted into OST-874 as the baseline. the change log entry. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-887 · Nobody can say how much of the day people are drawn in the plain idle pose

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher. The share of the screen drawn as pose 0 is the number OST-811 exists to lower. A copy of the map in the sim would drift from the bridge. Tracking issue: [#457](https://github.com/danhicks96/ostrog-public-ci/issues/457).

**Depends on:** OST-812

**Acceptance:** `cargo test -p hf-godot`: the existing pose tests, including `talking_and_eating_have_dedicated_poses_without_changing_priority` and OST-812's, pass unchanged. Test `crates/hf-sim/tests/alive_report.rs::pose_zero_share_counts_idle_hours`: three people held `Loitering` and one `Talking` for 24 sampled hours: pose-0 share 0.75. Measured: the pose-0 share on seeds 5, 7 and 8 at 600 days, in OST-811. Not a sim behaviour change (no change log entry). Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-888 · A bereaved partner is never counted as kin of the dead when a camp decides to move: moving.rs's partner checks can never be true (die unpairs first)

**Milestone:** Make the inner life visible and trustworthy · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#923](https://github.com/danhicks96/ostrog-public-ci/pull/923)

A bereaved partner is never counted as kin of the dead when a camp decides to move: moving.rs's partner checks can never be true (die unpairs first). Tracking issue: [#463](https://github.com/danhicks96/ostrog-public-ci/issues/463).

**Acceptance:** See the tracking issue.

### OST-100 · Breakdowns have no settled rate, and nothing checks that most of them have a cause

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Each earlier slice moves break rates a little; this slice sets the constants once against the targets and guards against a related item-style storm. Tracking issue: [#17](https://github.com/danhicks96/ostrog-public-ci/issues/17).

**Acceptance:** Targets: breaks per head-year within ±30% of baseline per seed; ≥ 60% of breaks with a cause, ≥ 30% naming a person or place; ≤ 15% at the breaker's mood ≥ 0.5; tantrums breaking nothing ≤ 25%; no seed's population at day 600 down by more than 15%. Test: `tests/breaks.rs::a_village_at_peace_does_not_break` (ten settled, fed, rested people for 20 days: at most one break). Done when the table meets the targets and is pasted here.

### OST-101 · Nobody knows how much a hard life should change a person's character

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Too little and nothing shows; too much and everyone converges on "wary and quiet" after thirty hard years. Tracking issue: [#18](https://github.com/danhicks96/ostrog-public-ci/issues/18).

**Acceptance:** Targets: at year 10 (day 200) 20-50% of surviving colonists have an axis moved ≥ 0.1; no axis beyond ±0.25 from birth; the population mean of each axis at day 600 within 0.1 of day 0 (no drift of the whole valley one way); every shift has a cause. Test: `tests/dispositions.rs::a_hard_life_does_not_flatten_a_person` (thirty built traumas over ten years move caution by at most 0.25). Done when the table meets the targets and is pasted here.

### OST-102 · Wants met and lost would read as machinery if every one hits the feed: narrate them and compress repeats

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Outcomes must be readable lines, not spam. Tracking issue: [#19](https://github.com/danhicks96/ostrog-public-ci/issues/19).

**Acceptance:** Test `crates/hf-sim/tests/narrate_aims.rs::each_aim_event_has_a_line_naming_its_cause`. Test `narrate_aims.rs::the_same_want_given_up_twice_in_ten_days_is_told_once`. Done when: both pass, and aims lines are ≤ 5% of Notable lines on seeds 1-4 at 300 days.

### OST-106 · A shelter raised by its own sleeper would read as one more "finished" line: tell it with its reason

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1331](https://github.com/danhicks96/ostrog-public-ci/pull/1331)

"Rossa put up a lean-to of pine and hides: four nights on the ground" is a person's choice told. Tracking issue: [#23](https://github.com/danhicks96/ostrog-public-ci/issues/23).

**Acceptance:** Test `crates/hf-sim/tests/narrate_aims.rs::a_raised_shelter_is_told_with_its_nights_on_the_ground`. Done when: it passes.

### OST-107 · The feed never says that two people became close friends or sworn enemies

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A watcher learns who matters to whom from the feed. Tracking issue: [#24](https://github.com/danhicks96/ostrog-public-ci/issues/24).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_close_friendship_is_told_once`: two held at +0.8 for 25 days give exactly one `TieFormed` with kind "close friends". Done when the test passes and seed 5 shows between 5 and 60 such lines in 600 days on the census.

### OST-108 · A watcher is never told that two people are courting, or that it has cooled

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

A stage the feed can name ("Rossa and Halgar are courting") turns a pairing into a story with a beginning. Tracking issue: [#25](https://github.com/danhicks96/ostrog-public-ci/issues/25).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::courting_is_announced_and_lapses_untended`: romance held at 0.5 both ways sets Lover and pushes one `Courting`; 30 days apart clears it and pushes `CourtshipEnded`. Done when the test passes.

### OST-109 · Exile turns on whether the judge happens to like the accused, not on what the valley knows of them

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

A verdict that weighs the accused's standing (a known healer vs a known brawler) is fairer and more legible, and gives reputation consequences. Tracking issue: [#26](https://github.com/danhicks96/ostrog-public-ci/issues/26).

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::a_known_healer_is_judged_more_kindly`: the same third fight, judge's opinion 0.0; accused with five `Tended` regards in the community is given amends; accused with five `Fought` regards is exiled. Done when the test passes and a related item census shows at least 10% of verdicts differing from the judge-only rule on seeds 3 and 4 (the soaks with 59 and 129 judgements).

### OST-111 · The world keeps no daily read of how rich and how many the colony is, so nothing can scale a threat to it

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1075](https://github.com/danhicks96/ostrog-public-ci/pull/1075)

Story engine. A threat budget like RimWorld's needs these inputs first. See OST-110. Tracking issue: [#28](https://github.com/danhicks96/ostrog-public-ci/issues/28).

**Acceptance:** Test `crates/hf-sim/tests/storyteller.rs::storyteller_reads_wealth_and_population`: build a scenario with 10 grown people and 30 meals, step one day, and check `grown == 10` and `wealth >= 30`. Add 20 people and 60 meals, step a day, and check that both rose. Done when the test passes and the world digest test is unchanged except for the new serialized field (an ITERATION_LOG entry if the digest moves).

### OST-112 · The valley has no memory of how hard the last weeks were, so threats cannot ease off after losses

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1518](https://github.com/danhicks96/ostrog-public-ci/pull/1518)

Story engine. RimWorld's storytellers adapt to recent losses. Here, tension is the input that lets OST-114 and OST-122 hold back after a crisis. Tracking issue: [#29](https://github.com/danhicks96/ostrog-public-ci/issues/29).

**Depends on:** OST-111

**Acceptance:** Test `crates/hf-sim/tests/storyteller.rs::tension_rises_with_losses_and_decays`: a scenario kills 3 grown members by a staged fall on one day, and tension is at least 0.4 the next day. After 20 quiet days it is below 0.1. Done when that test passes and no other test changes.

### OST-113 · Aun, Hask and Mirre differ only in what they lean, not in how much trouble they let a valley see

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1716](https://github.com/danhicks96/ostrog-public-ci/pull/1716)

Story engine. In RimWorld the storyteller's personality *is* its threat curve. The three deities should be readable as three curves. Tracking issue: [#30](https://github.com/danhicks96/ostrog-public-ci/issues/30).

**Depends on:** OST-112

**Acceptance:** Test `crates/hf-sim/tests/storyteller.rs::points_accrue_by_deity`: the same 20-person scenario under each deity for 40 days. Hask ends with more points than Aun. Mirre's daily increments vary (standard deviation > 0). All three are within their caps. Done when that test passes.

### OST-114 · A hungry town sends a band whatever the valley can bear

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. This is the step where the budget of OST-110 starts to shape the story. Tracking issue: [#31](https://github.com/danhicks96/ostrog-public-ci/issues/31).

**Depends on:** OST-113

**Acceptance:** Test `crates/hf-sim/tests/storyteller.rs::a_band_waits_for_points`: with the flag on, a scenario site is hungry for 5 days while the valley holds 0 points, and no `BandSetOut` follows; after points are set to 100, a band sets out within 3 days and the points fall by its cost. Done when that test passes with the flag on and every existing test passes with it off.

### OST-115 · When the storyteller holds a band back, nothing in History or Why? can say so

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher and story engine. "Nis wanted to come, but the valley had just buried four" is itself a story beat. The project's rule is that every number the Engine makes can be explained (`engine.rs:3-7`). Tracking issue: [#32](https://github.com/danhicks96/ostrog-public-ci/issues/32).

**Depends on:** OST-114

**Acceptance:** Test `crates/hf-sim/tests/storyteller.rs::a_withheld_band_is_on_record`: the scenario of OST-114 with 0 points leaves exactly one `StorytellerHeld` per day for that site, and its narrated line names the site. Done when that test passes and `tools/enum_order.py` passes.

### OST-116 · Trouble is not paced against the colony's strength: the threat budget is off and has never been tuned

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. The model only matters once it runs by default. Tracking issue: [#33](https://github.com/danhicks96/ostrog-public-ci/issues/33).

**Depends on:** OST-115

**Acceptance:** Measured with `examples/threat_census.rs`: Spearman correlation of points spent per 100-day block against mean grown members ≥ 0.5 for Aun and Hask; no 100-day block anywhere has more than 12 bands and hosts; mean raid size in a seed-5-like colony's last 200 days is ≥ 1.5× its first 100; `SOAK PASS` on `ostrog soak --opening` seeds 1-4. Test: the existing `crates/hf-sim/tests/pacing.rs` suite still passes. Done when the numbers above are pasted into OST-110 and the default is on.

### OST-117 · Seed 8's Nis sent a host every few days and nothing reports hosts per town, their sizes or endings

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#825](https://github.com/danhicks96/ostrog-public-ci/pull/825), [#897](https://github.com/danhicks96/ostrog-public-ci/pull/897)

Story engine. The escalation slices of a related item need a per-town count of hosts, sizes and how each one ended. Tracking issue: [#34](https://github.com/danhicks96/ostrog-public-ci/issues/34).

**Remaining check.** The [site census](https://github.com/danhicks96/ostrog-public-ci/issues/34#issuecomment-7465329410) recorded 20 hosts from Nis against the target of at least 26.

**Acceptance:** Measured: the seed 8 Steady 600-day run reproduces Nis: 26 or more hosts, all of size 10. Paste the table into a related item. Done when the census prints the per-site table and the comment is fixed.

### OST-118 · Nearly every besieging host is exactly ten people, whether the town has fifty or two hundred

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. In Dwarf Fortress, a siege's size reflects the civilisation behind it. A cap of 10 hides every difference between towns. Tracking issue: [#35](https://github.com/danhicks96/ostrog-public-ci/issues/35).

**Depends on:** OST-117

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::host_size_follows_the_town`: sites of 40, 100 and 200 people with grudge 4 send hosts of 8, 20 and 24. Done when that test passes and the existing `tests/sieges.rs` and `tests/threats.rs` pass. Fix any that hard-code 10, and say so in the PR.

### OST-119 · A town routed three times in a year never gives up its grudge: let it set the grudge aside, on record

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1062](https://github.com/danhicks96/ostrog-public-ci/pull/1062)

Story engine. A feud that can end is a story; one that only repeats is noise. a related item gave the valley's own feuds an end; outside towns have none. Tracking issue: [#36](https://github.com/danhicks96/ostrog-public-ci/issues/36).

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::a_beaten_town_sets_its_grudge_aside`: three routed hosts staged in one year produce one `GrudgeSetAside`, and no host from that site for 40 days. Done when that test passes and `tools/enum_order.py` passes.

### OST-120 · A town with a grudge can only besiege; it never sends word asking for a price to end it

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Story engine. A demand that is paid or refused gives the valley a choice and the watcher a turning point. Tracking issue: [#37](https://github.com/danhicks96/ostrog-public-ci/issues/37).

**Depends on:** OST-119

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::a_tribute_envoy_asks_and_is_answered`, in two cases: a peaceable valley with full stores pays (`TributePaid`, portions leave the ledger as "tribute", grudge 0); a valley that holds force refuses (`TributeRefused`, grudge +2). Done when that test passes.

### OST-121 · Band size follows what the town can field, not how rich or weak the valley is

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. In RimWorld, points set the size of a raid, not only its timing. A rich valley should draw bigger hosts, and a poor one smaller bands. Tracking issue: [#38](https://github.com/danhicks96/ostrog-public-ci/issues/38).

**Depends on:** OST-114, OST-118

**Acceptance:** Test `crates/hf-sim/tests/storyteller.rs::host_size_spends_points`: with the flag on and a site that can field 20, points for 8 buy a host of 8. Points for 30 buy 20. Done when that test passes and OST-114's test still passes.

### OST-123 · The sim never notes when a crisis is over, so nothing can give the valley a breather after one

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1595](https://github.com/danhicks96/ostrog-public-ci/pull/1595)

Story engine. This is the anchor for every recovery rule in OST-122. Tracking issue: [#40](https://github.com/danhicks96/ostrog-public-ci/issues/40).

**Depends on:** OST-111

**Acceptance:** Test `crates/hf-sim/tests/storyteller.rs::a_crisis_end_is_recorded`: a staged band leaves having taken 6 portions, and `last_crisis_end` equals that tick. A band that leaves having taken nothing and lost nobody does not move it. Done when that test passes.

**Verification:** #1595 merged in train 6 (#1601, `9ebc40bc`), with its repair #1637 (a siege over counts, guests do not) in train 7 (#1641, `217a612f`). `storyteller.rs::a_crisis_end_is_recorded` passes on main, with `guests_end_no_crisis_but_a_siege_over_does` beside it.

### OST-124 · Nineteen bands came in ninety-five days after the first exodus, with no pause to recover

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. A storyteller's rest after a crisis is what lets the colony rebuild, and what lets the next blow land. Tracking issue: [#41](https://github.com/danhicks96/ostrog-public-ci/issues/41).

**Depends on:** OST-123, OST-114

**Acceptance:** Test `crates/hf-sim/tests/storyteller.rs::no_band_in_the_quiet_after_a_siege`: under Aun with the flag on, a staged siege ends and a second site is hungry. No `BandSetOut` follows for 10 days; one may on day 11. Done when that test passes.

### OST-125 · Mirre treats five days without bad news as boredom and answers with storms, even during a recovery

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. Whimsy should be unpredictable, but it should not undo every rest. Tracking issue: [#42](https://github.com/danhicks96/ostrog-public-ci/issues/42).

**Depends on:** OST-124

**Acceptance:** Test `crates/hf-sim/tests/pacing.rs::mirre_waits_out_recovery`: under Whimsical with `quiet_until` 10 days ahead and no Major events, no `DeityAnswered` with trigger "a long quiet" happens before `quiet_until + 5 days`. Done when that test passes and the existing `pacing.rs` tests pass.

### OST-126 · The deities notice plenty, hardship and quiet, but never a valley picking itself up

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. A good season after a bad one is the positive half of pacing (OST-122). Tracking issue: [#43](https://github.com/danhicks96/ostrog-public-ci/issues/43).

**Depends on:** OST-123

**Acceptance:** Test `crates/hf-sim/tests/pacing.rs::aun_answers_a_recovery_with_relief`: a staged crisis end under Steady leads within 2 days to a `DeityAnswered` with trigger "a recovery", and `lean(Harvest, Site(hungry))` is greater than 1. Done when that test passes and `tools/enum_order.py` passes.

### OST-127 · A colony thinned by a siege draws fewer newcomers, not more

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. In RimWorld, wanderers and refugees after a disaster are a classic positive beat. Aun, "who keeps the balance", should do this. Tracking issue: [#44](https://github.com/danhicks96/ostrog-public-ci/issues/44).

**Depends on:** OST-123

**Acceptance:** Test `crates/hf-sim/tests/engine.rs::newcomers_come_after_a_crisis_under_aun`: two staged Steady worlds with empty stores, one inside a recovery window. Over 20 days, the recovering one draws at least 2× the arrivals (same seed and days). Done when that test passes.

### OST-129 · An emptied valley keeps no clock of how long it has lain empty

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#843](https://github.com/danhicks96/ostrog-public-ci/pull/843)

Merged in #843. Not yet in a published release.

Story engine. Every later slice of a related item keys off this. Tracking issue: [#46](https://github.com/danhicks96/ostrog-public-ci/issues/46).

**Acceptance:** Test `crates/hf-sim/tests/resettle.rs::an_empty_valley_starts_its_fallow_clock`: a staged single community dies out. The next day `w.fallow` is `Some` with `due - since` between 40 and 60 days under Steady, and one `ValleyFallow` is pushed. Done when that test passes.

### OST-131 · After a new party settles an emptied valley, nothing checks that newcomers, bands, refugees and the deity wake again

**Milestone:** Make important events easier to follow · **State:** Claimed · **Developer:** Zilramus (Z) · **Public PR:** None

Story engine. A new chapter that is quiet for ever would be the same dead valley with more people in it. Tracking issue: [#48](https://github.com/danhicks96/ostrog-public-ci/issues/48).

**Acceptance:** Test `crates/hf-sim/tests/resettle.rs::the_world_turns_back_to_the_valley`: run a staged emptied valley through the fallow until a new party arrives, then 60 more days with a hungry neighbour. At least one `joined` or `arrived`, one `BandSetOut` (after the grace of OST-130) and one `DeityAnswered` with a valley scope appear. Done when that test passes.

### OST-137 · The same thing told 445 times would drown a life story: repeats need one line with a count

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#843](https://github.com/danhicks96/ostrog-public-ci/pull/843)

Merged in #843. Not yet in a published release.

Part of OST-135. A storyteller compresses: "suspected by nine neighbours of crying out in sleep, 445 nights in years 1-3". Tracking issue: [#54](https://github.com/danhicks96/ostrog-public-ci/issues/54).

**Acceptance:** Test `crates/hf-sim/tests/biography.rs::biography_folds_repeats_with_count_and_span` (30 `Suspected` rows over two years give one line naming 30 and the span). Done when the folded line keeps the first row's history id.

### OST-138 · A life story with no shape: arrival, pairing, children, troubles and death need chapters

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1516](https://github.com/danhicks96/ostrog-public-ci/pull/1516)

Part of OST-135. DF's figure pages and RimWorld's art tales read as a life; an earlier run had to write Ulounor's by hand. Tracking issue: [#55](https://github.com/danhicks96/ostrog-public-ci/issues/55).

**Depends on:** OST-137

**Acceptance:** Test `crates/hf-sim/tests/biography.rs::biography_chapters_in_life_order` (a built life over four years gives four chapters with the expected titles, and the last ends with the death). Done when the chapters are documented with the title rule.

### OST-139 · Clicking a person shows their life before the portal but nothing of their life in the valley

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Part of OST-135: the life so far, living or dead, one click away. Tracking issue: [#56](https://github.com/danhicks96/ostrog-public-ci/issues/56).

**Depends on:** OST-138

**Acceptance:** Test `tools/gd_test.gd::test_inspect_life_section_pages` (a built two-page biography shows page 1 and "later"; pressing it shows page 2). Done when `--inspect=<id>` shots on seed 5 show Ulounor's years.

### OST-140 · A grave says who lies there but gives no way to read their life

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-135. DF lets you go from a tomb to the figure buried in it. Tracking issue: [#57](https://github.com/danhicks96/ostrog-public-ci/issues/57).

**Depends on:** OST-139

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::inspect_block_names_who_lies_in_a_grave` (a built grave of agent 7 gives `grave_of` = 7) and `tools/gd_test.gd::test_grave_button_opens_the_life`. Done when a click-only session reaches a biography from a grave.

### OST-142 · In History, year 3 is a line of counts with nothing behind it

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#881](https://github.com/danhicks96/ostrog-public-ci/pull/881)

Part of OST-141. DF's legends let you open any year; a watcher should be able to. Tracking issue: [#59](https://github.com/danhicks96/ostrog-public-ci/issues/59).

**Acceptance:** Test `tools/gd_test.gd::test_history_year_expands_and_pages` (a built two-page year shows page 1 and a "later" link; following it shows page 2). Done when a seed 5 day-600 save shows year 1's record.

**Verification:** #898 opened Year 1 from a seed 5, day 600 save on Linux and read 345 lines across 12 pages.

### OST-143 · A year's record mixes deaths with buildings and dreams: there is no way to read only the lives

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#843](https://github.com/danhicks96/ostrog-public-ci/pull/843)

Merged in #843 (which replaced #824). The grouped-record test passes. The client does not yet expose the five links; the OST-142 History year panel still needs to pass the selected group to the record query.

Part of OST-141. DF's legends filter events by type; the commonest question is "who died, who was born". Tracking issue: [#60](https://github.com/danhicks96/ostrog-public-ci/issues/60).

**Verification.** The year filter test passed. The Godot history panel produced links for Lives, Troubles, Customs, Building and World.

**Acceptance:** Test `crates/hf-sim/tests/history.rs::year_record_filters_by_group` (a year with a death, a raid, a custom and a house: `Lives` keeps the death only; `Troubles` the raid only). Done when the five links show in the panel.

### OST-144 · The Legends world page does not mention the valley the game is about

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#843](https://github.com/danhicks96/ostrog-public-ci/pull/843)

Merged in #843 (which replaced #824). The two-community Rust guard passes. A fresh seed-3 client on Godot 4.6.3 opened the valley community from the visible Legends world page and returned through its world link.

Part of OST-141. Tracking issue: [#61](https://github.com/danhicks96/ostrog-public-ci/issues/61).

**Acceptance:** Test `crates/hf-sim/tests/legends.rs::world_page_links_the_valley_communities` (two built communities give two `community:` links above "The world"). Done when the link opens a related item's page in the client.

### OST-145 · A colonist who lived thirty years in the valley has no page in Legends

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Part of OST-141. DF's historical figure page is a life, its kin and its deeds, all linked. Tracking issue: [#62](https://github.com/danhicks96/ostrog-public-ci/issues/62).

**Depends on:** OST-138

**Acceptance:** Test `crates/hf-sim/tests/legends.rs::person_page_renders_life_and_kin` (a built family of four gives a page with three kin links and the chapters). Done when Ulounor's page on a seed 5 save links Galn, Naln and Daelenor.

### OST-146 · Names in History's record are plain text: you cannot go from a line to the person in it

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-141. Tracking issue: [#63](https://github.com/danhicks96/ostrog-public-ci/issues/63).

**Depends on:** OST-145

**Acceptance:** Test `crates/hf-sim/tests/legends.rs::link_names_wraps_each_participant_once` ("Kella has come to suspect Saean" with both ids gives two links). Done when a click on a name in History opens that person's page.

### OST-148 · Starting the game after the valley has ended drops you back into the empty valley, running

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Part of OST-147: an ended save should open on its ending, so the watcher chooses what comes next. Tracking issue: [#65](https://github.com/danhicks96/ostrog-public-ci/issues/65).

**Acceptance:** Test `tools/gd_test.gd::test_ended_save_opens_on_the_ending_screen` (from a save with an ending: true; fresh world or no ending: false). Done when launching on a seed 6 run-day-200 save opens paused on the ending.

### OST-149 · There is no button to begin a new valley: once saves exist, only deleting them or a command flag does it

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Part of OST-147. DF and RimWorld both let you start again from the end screen and the main menu. Tracking issue: [#66](https://github.com/danhicks96/ostrog-public-ci/issues/66).

**Acceptance:** Test `tools/gd_test.gd::test_new_valley_moves_the_old_saves` (with three ring files and a manual save in a temp dir, `archive_saves` leaves the ring empty and the files present under `ended/`). Done when the click-only session can start a new valley from the ending.

### OST-150 · After the ending the valley just runs on, and nothing on screen says the story has ended

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Part of OST-147: watching the empty valley should be a choice, and the screen should say what it is. Tracking issue: [#67](https://github.com/danhicks96/ostrog-public-ci/issues/67).

**Acceptance:** Test `tools/gd_test.gd::test_keep_watching_resumes_with_after_line` (pressing it closes `&"ending"`, restores the speed and the HUD holds the line). Done when shown on a seed 6 save.

### OST-151 · If new people come to an ended valley, the game would still say the story is over

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Part of OST-147: the client half of a related item's "the world continues". Tracking issue: [#68](https://github.com/danhicks96/ostrog-public-ci/issues/68).

**Acceptance:** Test `tools/gd_test.gd::test_ending_resets_when_people_return` (`ending()` goes from text to "": the flag clears and one toast is queued). Done when a related item scenario save shows the toast.

### OST-153 · A long-run check prints PASS with no word about whether the people are alive

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI (OC) · **Public PR:** [#1388](https://github.com/danhicks96/ostrog-public-ci/pull/1388)

Every soak table in `docs/soak/` is made from these lines (OST-156, `tools/soak/run4.sh`); if aliveness is not printed there, it is not reviewed. Tracking issue: [#70](https://github.com/danhicks96/ostrog-public-ci/issues/70).

**Acceptance:** `crates/hf-cli/src/main.rs` test module, `soak_alive_prints_every_key`: runs `soak(1, 2, 12, csv in a temp dir, None, 5, true, None, false)` with `alive = true` and asserts the alive CSV has a header naming every key of `AliveReport` and one row. (Two days of opening: under a minute at opt-level 3, `Cargo.toml` `[profile.test]`.) Done when the test passes and `tools/ci.sh` is green (`readme_flags.py`).

### OST-154 · No one has measured how alive the colony is on all three deities, so no fix can show it helped

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Every other cluster's acceptance will say "metric X from Y to Z". Y must be on record, from the same tool, before the first fix merges, or nobody can tell a fix from a seed's luck. Tracking issue: [#14](https://github.com/danhicks96/ostrog-public-ci/issues/14).

**Depends on:** OST-153

**Acceptance:** Measured number: the table exists with 24 rows and every key filled; seeds 5-8 Steady/Relentless/Whimsical rows agree with a related item's Python column for the same seed and deity within rounding on `standing_share`, `ties_saturated` and `births_per_joiner`. Done when the README table is merged.

### OST-155 · Nothing yet checks that the soak's alive targets and the review rubric's stay the same numbers

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A target raised in code but not in the rubric (or the reverse) makes the soak and an earlier run disagree silently. Tracking issue: [#71](https://github.com/danhicks96/ostrog-public-ci/issues/71).

**Depends on:** OST-153

**Acceptance:** `crates/hf-sim/tests/alive_report.rs::rubric_lists_every_key_with_the_same_target` fails when a key is missing from either side or a target differs, and passes on master. Done when the test passes in `tools/ci.sh`.

### OST-159 · Prove the alive report is the same at one and four sim threads before gating CI on it

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#968](https://github.com/danhicks96/ostrog-public-ci/pull/968)

A gate that flakes under load gets loosened or disabled, as the wall-clock budgets nearly were. Tracking issue: [#75](https://github.com/danhicks96/ostrog-public-ci/issues/75).

**Acceptance:** `crates/hf-sim/tests/alive_lint.rs::the_report_does_not_depend_on_threads` passes. Done when it passes on the build machine three CI runs in a row.

### OST-161 · Nobody can tell how often the camera is looking where something notable just happened

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Watcher. A glance should land on the story; a related item V4 needs a number. Tracking issue: [#77](https://github.com/danhicks96/ostrog-public-ci/issues/77).

**Acceptance:** `crates/hf-sim/tests/alive_report.rs::glance_sees_a_fresh_event`: push a `Notable` event at a tile inside the frame at tick t, glance at t + 600 (eventful) and t + 1,300 (not), and one outside the frame (not); asserts `glance_eventful` 1/3. Done when the test passes.

### OST-167 · Mirre answers plenty by spreading sickness because a five-sided die said so: choose its lever over the valley from what the valley has not felt lately

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1070](https://github.com/danhicks96/ostrog-public-ci/pull/1070)

Story engine. Mirre is "amused": what amuses is what is new. Chosen from the valley's state, its answers become a pattern people can notice (design-organic.md section 8: "Repeated answers are patterns people can notice, which is how belief in the deity can arise"); a die gives nothing to notice. Tracking issue: [#82](https://github.com/danhicks96/ostrog-public-ci/issues/82).

**Acceptance:** Test `crates/hf-sim/tests/pacing.rs::mirre_leans_what_has_not_been_felt_lately`: Whimsical, a long quiet in winter with `Cold` leaned 3 days ago and nobody ill: the answer is not cold or sickness. The same in summer after 3 dry days: dry storms. Test `crates/hf-sim/tests/pacing.rs::mirre_is_the_same_on_two_runs`: the same staged state gives the same answer whatever the day number (no stream read in Mirre's arm). Measured: probe seed 5 at 700 days, Mirre's answers by lever before and after. docs/history/FIXLOG.md entry.

### OST-168 · Mirre answers a starving neighbour on a 3-in-10 roll with a harvest strength drawn from 0.4 to 1.6: let it answer a neighbour it has left alone lately, turning the other way from its last answer there

**Milestone:** Make important events easier to follow · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1589](https://github.com/danhicks96/ostrog-public-ci/pull/1589)

Story engine. A neighbour that Mirre fattens one year and starves the next is a pattern its people, and the valley's traders, can come to notice and talk about (design-organic.md section 8). A die drawn each time leaves nothing to notice. Tracking issue: [#83](https://github.com/danhicks96/ostrog-public-ci/issues/83).

**Depends on:** OST-167

**Acceptance:** Test `crates/hf-sim/tests/pacing.rs::mirre_turns_a_neighbours_luck_in_turn`: Whimsical, a staged hungry site: Mirre leans its harvest up; the same site hungry again 12 days later is leaned down; again 4 days later, no answer. Measured: probe seed 5 at 700 days, Mirre's site answers by direction before and after. docs/history/FIXLOG.md entry.

**Verification:** #1589 merged in train 5 (#1594, `f5ceb286`), with the opposite-trigger test #1636 in train 7 (#1641, `217a612f`). `pacing.rs::mirre_turns_a_neighbours_luck_in_turn` passes on main. **Measured:** seed 5, Whimsical, 700 days, a probe printing every harvest answer to hunger (built outside the tree). Before (main at the time of the probe): 84 answers to hunger at 4 sites, 39 up and 45 down; the next answer at a site turned the other way 42 times and went the same way 38 times. After: 139 answers at 3 sites, 71 up and 68 down; the next answer turned the other way 136 times and the same way 0 times. The FIXLOG entry is in.

### OST-169 · A community can keep every rite or let them all lapse and the deity behaves the same

**Milestone:** Make important events easier to follow · **State:** Claimed · **Developer:** Ostrog CI · **Public PR:** Pending

Story engine. This is the link a related item asked for: what people do for the deity is something the deity can notice. With it, a run of lapses can be followed by a pressure that people may read as displeasure, which is how belief can come from patterns (design-organic.md section 8). Tracking issue: [#84](https://github.com/danhicks96/ostrog-public-ci/issues/84).

**Acceptance:** Test `crates/hf-sim/tests/pacing.rs::aun_notices_a_lapsed_observance`: under Steady, two staged lapses in a row lead within a day to a `DeityAnswered` with trigger "neglect"; two kept ones to "devotion". Test `crates/hf-sim/tests/pacing.rs::a_deity_outside_its_domain_does_not_answer`: the same lapses under a deity whose accepted domain does not include neglect give none. Measured: probe seeds 1-5 at 700 days, `DeityAnswered` rows by trigger. `tools/enum_order.py` passes. docs/history/FIXLOG.md entry, and the DECISIONS row of a related item cited.

### OST-170 · A grave left unvisited for years by the dead's own people means no more to the deity than a tended one

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

Story engine. Care for the dead is the oldest religious act, and a grave going to weeds while the dead's family lives next door is a story a watcher can see. Noticed by a deity whose domain is the dead, it gives that deity a reason that people can learn. Tracking issue: [#85](https://github.com/danhicks96/ostrog-public-ci/issues/85).

**Acceptance:** Test `crates/hf-sim/tests/accounts.rs::a_grave_the_kin_pass_is_tended`: the dead's partner walks within 2 tiles: `tended` is set; a stranger walking past leaves it unchanged. Test `crates/hf-sim/tests/pacing.rs::an_untended_grave_is_noticed_after_a_year`: Steady, a grave of a living community never visited for 20 days: one `DeityAnswered` with trigger "a grave untended"; visited on day 15: none. Measured: probe seeds 1-5 at 700 days, untended-grave answers per seed. `tools/enum_order.py` passes. docs/history/FIXLOG.md entry.

### OST-171 · Oakfolk took up a rest day for Aeleiric, who died unseen off the map, because a rule turns any death into one

**Milestone:** Make important events easier to follow · **State:** Claimed · **Developer:** Ostrog CI · **Public PR:** Pending

Story engine and rule 3 (knowledge belongs to people). A custom begins when someone says "we should": the widow, the one who found the body, the cook who fell ill. Formed by a rule at dawn, nobody owns it and nothing can be argued. Proposed at the hearth, it has a face, a moment the watcher can see, and listeners who can take it up or not. Tracking issue: [#86](https://github.com/danhicks96/ostrog-public-ci/issues/86).

**Acceptance:** Test `crates/hf-sim/tests/culture.rs::a_custom_starts_with_the_one_who_saw_it`: a staged death seen by one member; at the next hearth evening with that member and 3 others sitting, one `CustomFormed` naming them as proposer, adopted by the proposer and those who think well of them. Test `crates/hf-sim/tests/culture.rs::a_death_nobody_saw_makes_no_custom`: a death away from the valley that nobody holds a memory of: no custom in 30 days. Measured: probe seeds 1-5 at 700 days, `custom_formed` per seed before (10, 5, 7, 31, 29) and after, all naming a proposer. `tools/enum_order.py` passes. Record the change in `docs/history/FIXLOG.md`.

### OST-172 · Ulounor was out of every community for about 90 days on seed 5 with no walk-out, exile or split line

**Milestone:** Make important events easier to follow · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A person silently outside every community loses feuds, roles and the welcome rules without any line a watcher could read. If it is not by design it is a separate bug. Tracking issue: [#87](https://github.com/danhicks96/ostrog-public-ci/issues/87). A Steady opening on seed 5 at 2e1bbde did not reproduce the gap by day 220. Ulounor (agent 1) still belonged to community 0 at each daily check from day 200 to 220, and none of the four clearing paths named him. Resume with the original build and settings, a save from before day 210, or a new reproducible example.

**Acceptance:** Test: the existing `crates/hf-sim/tests/debuglog.rs::log_header_off_means_nothing_digest_unchanged_and_the_log_answers_why` still passes (the digest is unchanged with debug logging off). Measured: not a sim change. Done when the writer that cleared Ulounor's community is named on a related item and in FIXLOG.

### OST-500 · Add the shared "two temperaments in the same rain" scene and print how far apart their days are today

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Audit · **Public PR:** [#1020](https://github.com/danhicks96/ostrog-public-ci/pull/1020)

Inner life: the audit's roadmap says "two people in the same rain do different things"; related items need that as a test, not a hope. Tracking issue: [#91](https://github.com/danhicks96/ostrog-public-ci/issues/91).

**Acceptance:** `crates/hf-sim/tests/alive_scenarios.rs::two_temperaments_in_the_same_rain_are_measured`: run 48 hours with `AliveTally::with_min_hours(24)`; asserts both were sampled 48 times and prints their `day_distance` from each other (half-L1 between the two share vectors) as today's baseline. Done when the test passes.

### OST-501 · Late runs repeat the same prayer, grave visit and hearth tale by the hundred, and camps collapse at one hour

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI · **Public PR:** Pending

Story engine and inner life. Each repeat is an act that should happen once and mean something: a prayer over a warning, a stranger reading a grave, an old tale for someone who has not heard it, a hard night after a flood. Tracking issue: [#96](https://github.com/danhicks96/ostrog-public-ci/issues/96).

**Acceptance:** See the tracking issue.

### OST-502 · Eiskoo was carried off and their partner's mood stayed near +1.00 for ten days; nobody went after the taken

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI · **Public PR:** Pending

Inner life and story engine. If you can see misery, they must feel it (D93's North Star). A partner carried off by raiders is the strongest thing that can happen to someone short of a death; today it changes nothing in them and leads nowhere. RimWorld's colonists despair at a kidnapping and the player mounts a rescue; here the people themselves should do the asking, the paying or the going, as the parents of a taken child already do (`crates/hf-sim/src/taken.rs`). Tracking issue: [#98](https://github.com/danhicks96/ostrog-public-ci/issues/98).

**Acceptance:** See the tracking issue.

### OST-503 · Hunters chase deer nobody has seen, miners dig for veins nobody found, and people leave alone for no reason

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and living world. Rule 3 says knowledge belongs to people; D60 says choices use perceived evidence. A planner that sends hunters after a deer nobody has seen, or miners to a vein on a level nobody has been to, is an omniscient player, the opposite of a colony that learns its valley. A lone trip should come from something in the traveller's life, and Kelwen's four trips to ask after a party Kelwen never belonged to show it does not. Tracking issue: [#100](https://github.com/danhicks96/ostrog-public-ci/issues/100).

**Acceptance:** See the tracking issue.

### OST-504 · Nobody feels the ground underfoot or improves it: a ford waded daily is never bridged, and a wader is drawn dry

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Living world and inner life. In RimWorld people complain about wet feet and build bridges over the creek they cross every day; in Dwarf Fortress traffic wears the ground. A valley whose people wade the same ford a hundred times a season without anyone minding or laying a plank looks as if nobody lives there. Tracking issue: [#102](https://github.com/danhicks96/ostrog-public-ci/issues/102).

**Acceptance:** See the tracking issue.

### OST-508 · Seed 5's camp collapses from exhaustion by the half-dozen at 18:00-21:00 on days of fighting, with no flood

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Collapse should be a person pushed past their limit by something a watcher can name. A dozen at once, on a day that reads only as "many fights", is a cause nobody can see. Tracking issue: [#112](https://github.com/danhicks96/ostrog-public-ci/issues/112). The current Whimsical seed-5 trace at f2d96f8 found six band members exhausted in the day-358 19:00 hour, not the original eleven. Their final three decisions contained 17 searches and one drink, with no sleep. The traced band behavior has a fix slice in [#868](https://github.com/danhicks96/ostrog-public-ci/issues/868). Keep the original issue open until its cohort is verified or the acceptance is updated.

**Acceptance:** Done when the development-history entry names the cause for at least 3 of the 11 who collapsed in the 19:00 hour of day 358, and a slice is filed. Test: none until the fix slice, which adds the scene. Measured: not a behaviour change.

### OST-509 · A four-month-old sat by the portal stone "a long while" and began to understand it: only an older child or a grown person goes to study the stone

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#801](https://github.com/danhicks96/ostrog-public-ci/pull/801)

Merged in #801 with its guard tests. The 700-day census on seeds 1–4 reported no below-stage cases.

Inner life. Studying an uncanny stone is one of the strangest things an adult in the valley does; done by a baby it reads as a bug, and the "began to understand it" beat, which unlocks choices (`thin.rs:624`: "Someone who does chooses what to do"), is spent on someone who cannot choose. Tracking issue: [#115](https://github.com/danhicks96/ostrog-public-ci/issues/115).

**Acceptance:** Test `crates/hf-sim/tests/thin.rs::a_small_child_does_not_go_to_study_the_stone`: a woken thin place, a curious, fed and rested 3-year-old and a curious 30-year-old at 10:00; over 6 game-hours only the adult sits by the stone (`w.thin.studying`), and a 10-year-old in the same scene may. Measured: `thin_studied` rows by valley-born children under 7, seed 1 at 700 days (today 8), target 0. development-history entry.

### OST-510 · Kelowen quarrelled with her mother at eight months, and her child Cordel with her at ten months: a talk with an infant or small child never turns into a quarrel

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#801](https://github.com/danhicks96/ostrog-public-ci/pull/801)

Merged in #801 with its guard tests. The 700-day census on seeds 1–4 reported no below-stage cases.

Inner life. A toddler cries and a parent loses patience; neither is a quarrel between equals, with a lasting grudge on both sides. Each such row also lowers a parent's opinion of their baby by 0.15, which then shapes the child's whole life of ties. Tracking issue: [#117](https://github.com/danhicks96/ostrog-public-ci/issues/117).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_small_child_and_a_parent_do_not_quarrel`: a 3-year-old and their mother at opinion −0.8 of each other and mood −0.8, talking 50 times: no `Quarrelled`. The same with a 10-year-old gives at least one. Measured: quarrels with a valley-born child under 7, seeds 1-4 at 700 days (today 153, 214, 224, 169 on the audit's seeds), target 0. development-history entry.

### OST-512 · Cordel was told "something took Lirnor" 68 minutes after birth: deaths are told in talk only to an older child or a grown person

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#801](https://github.com/danhicks96/ostrog-public-ci/pull/801)

Merged in #801 with its guard tests. The 700-day census on seeds 1–4 reported no below-stage cases.

Inner life. A baby does not take in news of a death, and a dark account makes the listener uneasy at the place for good. With a related item (children taking up fears) and a related item (people telling their own lives), what a child is told will shape them; it should start when they can understand it. Tracking issue: [#124](https://github.com/danhicks96/ostrog-public-ci/issues/124).

**Acceptance:** Test `crates/hf-sim/tests/accounts.rs::a_small_child_is_not_told_of_a_death`: an adult holding an account of a death talks 20 times with a 3-year-old and with a 10-year-old; the 3-year-old holds no account and has no `AccountTold` row, the 10-year-old has one. Test `crates/hf-sim/tests/accounts.rs::a_telling_keeps_its_teller_can_drift_and_never_changes_the_record` (existing, `tests/accounts.rs:92`) still passes. Measured: `account_told` to valley-born children under 4, seeds 1-4 at 700 days (today 97, 229, 755, 105 on the audit's seeds), target 0. development-history entry.

### OST-513 · Nothing reports what a siege, a flood or a capture left in people: add a `crisis_census` of mood, stress and thoughts before and after each one

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#887](https://github.com/danhicks96/ostrog-public-ci/pull/887)

Inner life. Each slice after this one claims that a crisis now leaves a mark; this census is how the claim is checked, before and after. Tracking issue: [#129](https://github.com/danhicks96/ostrog-public-ci/issues/129).

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::the_crisis_census_sees_a_capture`: a staged siege that carries off one person with a partner; the census helper (a `pub fn` in the example's shared module or in `crates/hf-sim/src/view/`) reports that partner as kin of the captive. Measured: seeds 1-5 at 700 days, tables pasted into the tracking item as the baseline. Not a sim change.

**Verification:** The five seed tables on #129 cover 700 days each at `30083cb1` with 210, 168, 207, 160 and 206 distinct record numbers. The capture regression passed again on Linux at `71cb1292`.

### OST-514 · A partner who sees someone carried off by a host feels a moment's fear and no lasting thought of it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Seeing your partner dragged off is a wound that should show in everything you do until they are back. This is the immediate reaction; a related item's longing is the slow ache of absence from the third day, and it stays separate. Tracking issue: [#134](https://github.com/danhicks96/ostrog-public-ci/issues/134).

**Depends on:** OST-513

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::a_partner_who_sees_the_capture_is_struck`: a staged host carries off A while A's partner B stands 6 tiles away awake and an unrelated C stands 6 tiles away. B holds `Taken`, a Grief feeling about A of at least 0.5, and B's mood falls by at least 0.3 within 2 hours; C holds no `Taken`. Test `sieges.rs::the_taken_thought_ends_when_they_come_home`: the same, then A is let go: B's `Taken` is gone within the hour of `Returned`. Measured: `crisis_census` on seeds 1-5 at 700 days: captives whose present kin hold a thought about them, before (0) and after (all). Add a development-history entry.

### OST-515 · Kin who were not there never learn that someone was carried off

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and rule 3 (knowledge belongs to people). The mother who comes back from the fields and is told by a neighbour that her son was taken is the scene this slice makes possible. Word passing also gives the watcher the sight of the news moving through the valley. Tracking issue: [#138](https://github.com/danhicks96/ostrog-public-ci/issues/138).

**Depends on:** OST-514

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::a_mother_far_off_hears_her_child_was_taken`: a staged capture of A with A's parent P 60 tiles away and a witness W at 4 tiles. P holds no `Taken` before talking; after a staged talk between W and P, P holds `Taken` about A and an account `CarriedOff`. An unrelated listener gains the account but no `Taken`. Measured: `crisis_census` on seeds 1-5 at 700 days: kin of captives who hold `Taken` within 2 days of the capture, before (0) and after; the share that learned by word. development-history entry.

### OST-516 · Nobody goes after someone carried off: their kin go about their days while they are held

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine and organic rule. The rescue is proposed by the people who feel the loss (OST-514), carried on foot with food someone could have eaten, and its outcome follows what is true at the captor's place (its hunger and grudge). No script, no modal choice. Tracking issue: [#143](https://github.com/danhicks96/ostrog-public-ci/issues/143).

**Depends on:** OST-514

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::kin_carry_a_ransom_and_bring_the_captive_home`: a staged capture of A by a hungry site with grudge 2; A's partner B holds `Taken`. Within 3 days B proposes a `Ransom` journey; the party carries food from the stores (the store count falls by what was loaded); at the site A is freed; A is back in `w.agents` with the party. Test `sieges.rs::a_fed_town_with_a_grudge_keeps_the_food_and_the_captive`: the same with a fed site at grudge 3: A stays in `captives`, the site's food rose, its grudge is 2. Measured: `crisis_census` on seeds 1-5 at 700 days: captures followed by a ransom journey, captives freed by ransom, those let go and those never freed, before (0, 0) and after. Add a development-history entry and reference the related decision.

### OST-517 · A valley under siege for days shows no strain, and afterwards nobody remembers the place the host camped

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#799](https://github.com/danhicks96/ostrog-public-ci/pull/799)

Merged in #799 with its guard tests; the `crisis_census` measurement is not yet run, so the entry stays in review.

Inner life. Days penned in behind a wall with a host outside, stores watched and friends struck down, should weigh on everyone, and be remembered afterwards as a hard time tied to a place. It is also the input a related item's tension and a related item's relief are waiting for. Tracking issue: [#149](https://github.com/danhicks96/ostrog-public-ci/issues/149).

**Depends on:** OST-513

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::a_siege_weighs_on_the_valley_while_it_lasts`: a staged host camped 3 days against a walled community of 6: on each day every grown member holds `UnderSiege` and the community's mean mood is at least 0.25 below a staged twin without the host. Test `sieges.rs::a_siege_is_remembered_at_the_camp`: after it lifts, each member holds a Hardship memory about the camp tile. Measured: `crisis_census` on seeds 1-5 at 700 days: median mood in the 5 days of and after a siege against the 5 days before, before (no change) and after; `mood_hi` and `mood_clamped` stated. Add a development-history entry.

### OST-518 · People flee a rising flood at night and none seems shaken by it or remembers the place afterwards

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#799](https://github.com/danhicks96/ostrog-public-ci/pull/799)

Merged in #799 with its guard tests; the `crisis_census` measurement is not yet run, so the entry stays in review.

Inner life. Wading out of rising water at night with what you can carry is frightening, and people talk about the night the river came up for a long time. The lesson (rule 9) is there; what is missing is what it felt like. Tracking issue: [#154](https://github.com/danhicks96/ostrog-public-ci/issues/154).

**Depends on:** OST-513

**Acceptance:** Test `crates/hf-sim/tests/floods.rs::fleeing_the_water_is_felt_and_remembered`: a staged rising flood over a sleeper's tile; once they reach dry ground they hold `FledTheWater`, a Hardship memory of the flooded tile, and their mood is at least 0.2 below a staged twin on dry ground. Measured: `crisis_census` on seeds 1-5 at 700 days: median mood in the 5 days after a flood against the 5 before, before (no change) and after. development-history entry.

### OST-519 · A siege lifts or the water draws back and nobody is relieved

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#799](https://github.com/danhicks96/ostrog-public-ci/pull/799)

Merged in #799 with its guard tests; the `crisis_census` measurement is not yet run, so the entry stays in review.

Inner life. The release after fear is one of the strongest moments a watcher can see: the gate opened after the host leaves, people walking back down to their houses when the water has gone. Without it, OST-517, OST-518 would only add misery, and mood would have no reason to come back up. A captive's homecoming is OST-520. Tracking issue: [#159](https://github.com/danhicks96/ostrog-public-ci/issues/159).

**Depends on:** OST-517, OST-518

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::the_end_of_a_siege_is_a_relief`: a staged siege that lifts; members lose `UnderSiege` and hold `Relieved`; mean mood is higher on the day after than on the last day of the siege. Measured: `crisis_census` on seeds 1-5 at 700 days: median mood 5 days after a siege's or flood's end against its last day, before and after; `mood_hi` stated. development-history entry. Enum variants appended (`tools/enum_order.py` green).

### OST-520 · Eiskoo walked home from Gloogli and their partner never met them that day

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and story engine. The family meeting the one who walked home is the moment a watcher remembers after a capture. Without it, OST-514's `Taken` only ends; it never turns into gladness. Tracking issue: [#165](https://github.com/danhicks96/ostrog-public-ci/issues/165).

**Depends on:** OST-514

**Acceptance:** Test `crates/hf-sim/tests/sieges.rs::the_taken_come_home_to_their_own`: a staged captive let go; the partner who held `Taken` gains `Reunited` and a `Reunited` event on first sight, not before. Measured: `crisis_census` on seeds 1-5 at 700 days: reunions per return, before (0) and after. development-history entry.

### OST-521 · Every verdict is given at 18:15 wherever the judge and the accused happen to be, asleep or across the valley

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1386](https://github.com/danhicks96/ostrog-public-ci/pull/1386)

Story engine. A hearing is where a community shows what it is: who comes, who speaks, who looks away. A watcher who sees people drift to the fire at dusk and stand round two of their own learns that something happened without reading the feed. Tracking issue: [#204](https://github.com/danhicks96/ostrog-public-ci/issues/204).

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::a_verdict_waits_for_the_accused_to_come_to_the_hearth`: a staged accusation; the accused is held working 30 tiles away until 20:00 (a forced `Working` activity), then released. No `Judged` before the accused is within 4 tiles of the hearth; one after, placed at the hearth, with a `Hearing` listing judge and accused. Test `justice.rs::one_who_never_comes_is_judged_in_their_absence`: the accused kept away for two evenings: a verdict on the second evening reading "(did not come)". Measured: `examples/justice_census.rs` on seeds 1-5 at 700 days: verdicts with the judge and accused present (before 0, after all except absentees), plus the spread of verdict times. Add a development-history entry and reference the related decision.

### OST-522 · "To make amends" changes nothing a watcher can see: Galmar and Corawen share no event afterward

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine and the labour rule. Amends the watcher can see (Galmar carrying three loads from the stores to Corawen the morning after the fight) make justice visible, and make it cost the offender something. An opinion bump at dusk is invisible and free. Tracking issue: [#217](https://github.com/danhicks96/ostrog-public-ci/issues/217).

**Depends on:** OST-521

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::amends_are_carried_to_the_wronged`: a staged verdict "to make amends" with stores at home; within 3 days the offender sets down three loads within 2 tiles of the wronged, the opinions change only then, and `AmendsMade` is on record. Test `justice.rs::amends_not_made_are_another_offence`: the offender held from free time for 3 days: `AmendsRefused` and a new record entry. Measured: `examples/justice_census.rs` on seeds 1-5 at 700 days: amends verdicts, made, lapsed. development-history entry; DECISIONS row from a related item.

### OST-523 · "To be alone a while" is drawn from a list, even for someone at ease: let a solitary person go away alone when something weighs on them (stress, a quarrel, a loss), and say what

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1058](https://github.com/danhicks96/ostrog-public-ci/pull/1058)

Inner life. A solitary person who walks out of the valley for a week after a third quarrel with a brother has a reason the watcher can follow, and the absence is felt. The same departure from someone content is noise. Tracking issue: [#230](https://github.com/danhicks96/ostrog-public-ci/issues/230).

**Acceptance:** Test `crates/hf-sim/tests/journeys.rs::a_solitary_one_weighed_down_goes_away_alone`: a staged `Solitary` adult with stress 0.7 and a `Quarrel` thought, 60 forced days: at least one `WentAway` whose reason begins "to be alone a while, after". Test `journeys.rs::a_contented_solitary_one_stays`: the same with stress 0 and no thoughts: no such departure in 200 days. Measured: seeds 1-5 at 700 days: departures "to be alone a while" (before 65) and the share that name a cause (after: all). development-history entry.

### OST-524 · Some people still walk out of the valley alone with nothing in their life sending them

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and the organic rule. As long as the bare roll stays, a share of departures still has no cause, and the watcher cannot tell which. Retiring it makes every lone trip legible. Tracking issue: [#236](https://github.com/danhicks96/ostrog-public-ci/issues/236).

**Depends on:** OST-523

**Acceptance:** Test `crates/hf-sim/tests/journeys.rs::nobody_sets_out_alone_without_a_cause`: a staged community of curious and solitary adults with no wants, no stress, no losses, no tales and nothing in store, 300 forced days: no `WentAway`. The existing `journeys.rs::a_curious_one_goes_away_alone_and_comes_back_still_theirs` is rewritten to stage a cause (a tale of the site). Measured: seeds 1-5 at 700 days: `went_away` per 100 days by reason, before (355 in all, from the list) and after (each naming a cause). development-history entry.

### OST-525 · Six people put on new clothes at 05:00 at six places, one of them two levels down: walk to the set and put it on where it lies

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1358](https://github.com/danhicks96/ostrog-public-ci/pull/1358)

Inner life and the watcher. Choosing a new coat from the chest is one of the small personal acts a watcher should see; done at a distance it reads as a ledger entry. Tracking issue: [#240](https://github.com/danhicks96/ostrog-public-ci/issues/240).

**Acceptance:** Test `crates/hf-sim/tests/legend.rs::new_clothes_are_put_on_where_the_set_lies`: a staged person in rags 25 tiles from the only set; at 05:00 nothing changes on them; they walk to the set; the `NewClothes` event is at the set's tile and their `clothes_wear` is reset only then. Measured: `far_hands["clothes"]` to 0 on seeds 1-3 at 300 days. development-history entry.

### OST-526 · A healer anywhere in the valley takes a limb in the same tick, with nobody at the patient's side

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI · **Public PR:** Pending

Inner life and living world. Taking a limb is the gravest thing one person does to another in the valley; the healer coming to the bedside, and others seeing it, is the scene. Done from across the valley, it has no place, no witness and no cost in time. Tracking issue: [#407](https://github.com/danhicks96/ostrog-public-ci/issues/407).

**Acceptance:** Test `crates/hf-sim/tests/limbs.rs::the_healer_walks_to_the_patient_before_the_cut`: a staged patient with a rotten leg and a healer 30 tiles off. At 10:30 the leg is still there and a `TakeLimb` order exists. The leg is `Lost` only on a tick when the healer stands within 1 tile of the patient, and the `LimbTaken` event is at the patient's tile. Measured: `far_hands["limb_taken"]` to 0 on seeds 1-5 at 700 days; `limb_taken` count before and after (today 0, 0, 1, 0, 0), reported on a related item. development-history entry; `tools/enum_order.py` passes.

### OST-527 · A pairing ring passes from a store up to 45 tiles off straight into the partner's hand, with no one giving it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. Pressing a ring into a partner's hand is the small personal act a related item asks for. Done in person, the ring is given where both stand and the line can say so. Tracking issue: [#410](https://github.com/danhicks96/ostrog-public-ci/issues/410).

**Acceptance:** Test `crates/hf-sim/tests/relations.rs::a_ring_is_given_hand_to_hand`: a staged new pair 30 tiles apart and a ring in the store; the ring is `Held` by the giver after their walk, and by the receiver only on a tick when the two stand within 2 tiles. Measured: `far_hands["ring"]` to 0 on seeds 1-3 at 300 days. development-history entry.

### OST-528 · A curse is lifted by a healer who is asleep or across the valley

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Lifting a curse is a meeting: the suspected one and the healer face to face, with a place, a witness and a cost in time. Tracking issue: [#413](https://github.com/danhicks96/ostrog-public-ci/issues/413).

**Depends on:** OST-526

**Acceptance:** Test `crates/hf-sim/tests/conditions.rs::a_curse_is_unbound_at_the_cursed_ones_side`: with the healer asleep, nothing is unbound; awake and 20 tiles off, the condition is removed only when they stand beside the cursed one. Measured: `far_hands["unbind"]` to 0 on seeds 1-5 at 700 days. development-history entry; `tools/enum_order.py` passes.

### OST-534 · Wading a cold ford is nothing to anyone, child or grown

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1428](https://github.com/danhicks96/ostrog-public-ci/pull/1428)

Inner life. Two people crossing the same cold ford, one grumbling and one splashing, is the cheapest visible difference of temperament there is, and the reason a community later wants a bridge. Children love it; most grown people do not. Tracking issue: [#428](https://github.com/danhicks96/ostrog-public-ci/issues/428).

**Acceptance:** Test `crates/hf-sim/tests/feelings.rs::one_grumbles_at_the_ford_and_a_child_splashes`: in a staged summer scene, a cautious, orderly adult and a cheerful, curious child walk the same path across a one-tile stream; the adult holds `WadedCold` and the child `SplashedThrough`. In a staged autumn at 4 °C both hold `WadedCold`, the adult's at `-0.2`. Measured: `traits_shown` (docs/NORTH-STAR.md) before and after on the probe seeds, and from a related item's census the share of waders holding each thought. development-history entry.

### OST-535 · Trudging through knee-deep snow or fresh mud is nothing to anyone

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Winter that is hard for most and a delight for a few is a scene the watcher remembers; it also makes the mud on the daily path a reason to lay planks. Tracking issue: [#431](https://github.com/danhicks96/ostrog-public-ci/issues/431).

**Depends on:** OST-534

**Acceptance:** Test `crates/hf-sim/tests/feelings.rs::the_same_snow_is_a_chore_and_a_game`: in a staged winter scene with snow depth 30 on a path, a cautious adult holds `TrudgedSnow` and a cheerful child `PlayedInSnow`; in a staged rain-soaked field (wetness 200 by a related item), the adult holds `Mired`. Measured: `traits_shown` before and after; the share of people holding each thought on a winter day and a wet day in the probe. development-history entry.

### OST-536 · Every member takes up a new custom the moment it forms, and every newcomer does once they know two people: let others adopt it when someone they trust tells it at the hearth

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1065](https://github.com/danhicks96/ostrog-public-ci/pull/1065)

Story engine and inner life. Customs spread person to person, and some people never take one up: the newcomer who does not trust the keeper, the one who thinks the rest day is idleness. A community split over a custom is a living one; one that takes up everything at once is a script. Tracking issue: [#527](https://github.com/danhicks96/ostrog-public-ci/issues/527).

**Acceptance:** Test `crates/hf-sim/tests/culture.rs::a_custom_spreads_through_trusted_tellers`: a staged custom held by one person; at a hearth evening with two listeners who think well of the teller and one who does not, two adopt and one does not. Test `crates/hf-sim/tests/culture.rs::nobody_adopts_without_hearing_it`: a newcomer with many familiar ties who never sits at the hearth holds no custom after 30 days. Measured: probe seeds 1-5 at 700 days, holders per custom at day 100 of its life, as a share of the community (today nearly every member; not measured). development-history entry.

### OST-537 · A death becomes a day of rest four times a year for everyone, for ever

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine and inner life. A commemoration is people who were there going back to the place on the day, once a year: the watcher sees a small group at a grave on a morning, not working, and can find out why. It costs them a morning; it is taught to their children; and it fades when the last who learned it is gone. That is a remembered history; a seasonal holiday by rule is a calendar. Tracking issue: [#528](https://github.com/danhicks96/ostrog-public-ci/issues/528).

**Depends on:** OST-536

**Acceptance:** Test `crates/hf-sim/tests/culture.rs::those_who_knew_keep_the_day_at_the_grave`: a staged death with a grave, a commemoration proposed and adopted by 3: one game year later the 3 are within 2 tiles of the grave between 09:00 and 11:00, did no work that morning, and one `Commemorated` is pushed; the others worked. Test `crates/hf-sim/tests/culture.rs::a_commemoration_ends_with_its_last_keeper`: when every holder has died or left, it lapses at its next day. Measured: probe seeds 1-5 at 700 days, `rest_day` rows per seed before (seed 1: 262) and after, `commemorated` rows, and the number of distinct dead remembered per seed (seed 1 today has 3). Check `tools/enum_order.py`, record development history and propose a DECISIONS row for yearly remembrance at the grave by people who knew of the death, replacing the seasonal rest day.

### OST-538 · A person's night is fixed at birth

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. People's sleep moves with their lives: the one who sat up three nights with a sick child, or stood the night watch for a week (OST-539), keeps later hours for a while; the one worn out by harvest goes to bed early. A rhythm that answers to what happened is one the watcher can explain; a birth constant only says who someone is, not what they have been through. Tracking issue: [#529](https://github.com/danhicks96/ostrog-public-ci/issues/529).

**Acceptance:** Test `crates/hf-sim/tests/night_sleep.rs::a_week_of_late_work_shifts_the_night_later`: a staged adult with `offset_h` 0 kept working until 01:00 for 6 nights: `drift_h` is 1.5 and on night 7 they lie down later than a twin left alone; after 10 quiet nights the drift is back to 0.5 or less. Test `crates/hf-sim/tests/night_sleep.rs::exhaustion_brings_bedtime_earlier`: an adult who falls into bed at rest 0.1 at 19:00 for 4 nights has `drift_h` −1.0. Measured: a related item's census on seeds 1-5 at 700 days: share of wakings in the busiest 5-minute window and the spread of bedtimes, before and after the related changes land. Record the change in the development history and the drift in the `TIME.md` table.

### OST-540 · People forage on through the midday heat until their comfort is gone: let the hot go to a roof or a tree's shade and rest out the worst of it

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1556](https://github.com/danhicks96/ostrog-public-ci/pull/1556)

Inner life and living world. In any hot country work stops at midday and people sit in the shade; a watcher sees the camp empty out from the fields at noon and come back in the cool of the evening. It also makes the heat cost something a person can avoid by choice. Tracking issue: [#531](https://github.com/danhicks96/ostrog-public-ci/issues/531).

**Acceptance:** Test `crates/hf-sim/tests/autonomy.rs::the_hot_go_to_the_shade`: a forager at 40 °C with a roofed house 10 tiles off is indoors or shaded within one game hour; the same forager at 25 °C keeps foraging. Measured: `work_share` and `standing_share` on seeds 1-4 before and after (heat is seasonal; work share must not fall by more than 1 point over a year). development-history entry. Enum variant appended.

### OST-541 · Rotten berries lie where they went off and foul the pond beside them for days: let an orderly person carry rotting food to a midden away from water

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1564](https://github.com/danhicks96/ostrog-public-ci/pull/1564)

Living world and inner life. People notice rotting food by smell and throw it out; a camp that lets its spoiled food foul its own water reads as a machine. The orderly are the natural ones to do it, and the midden becomes a place on the map. Tracking issue: [#532](https://github.com/danhicks96/ostrog-public-ci/issues/532).

**Acceptance:** Test `crates/hf-sim/tests/chores.rs::rotten_food_is_carried_away_from_the_pond`: five berries at rot 0.7 beside a pond and an orderly, fed adult who has seen them; within one game day the berries lie at least 8 tiles from water, and 24 hours later the pond tiles are out of `waters.foul`. Measured: foul water tile-hours per day on seeds 1-4, before and after. development-history entry.

### OST-544 · Scarfang had hurt three people and is brought down at last, and nobody it frightened is relieved: give the same relief at a beast slain and a fire put out

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#799](https://github.com/danhicks96/ostrog-public-ci/pull/799)

Code landed in #799 with its guard test. Acceptance is not verified: the 600-day seed 1–4 measurement ([receipt](https://github.com/danhicks96/ostrog-public-ci/issues/535#issuecomment-7472679430)) lowered pooled `mood_hi` (0.0029 to 0.0027), but seeds 3 (0.0013 to 0.0014) and 4 (0.0005 to 0.0038) rose. "Unchanged or lower on seeds 1-4" is not met. Tracked in [#984](https://github.com/danhicks96/ostrog-public-ci/issues/984).

Inner life. Relief that the beast is dead is the end of a story the watcher has followed; it is also the release that lets mood come back up honestly after a related item. Tracking issue: [#535](https://github.com/danhicks96/ostrog-public-ci/issues/535).

**Depends on:** OST-519

**Acceptance:** Test `crates/hf-sim/tests/feelings.rs::a_beast_slain_and_a_fire_out_bring_relief`: a staged beast that wounded A and frightened B is killed; A and B hold `Relieved` and no Fear about it; C, who never met it, holds nothing. A staged fire put out: those holding `SawFire` hold `Relieved` instead. Measured: `mood_hi` unchanged or lower on seeds 1-4 (relief only follows a real fright). development-history entry.

### OST-545 · A skilled maker content for a week never has a good spell: let five good days in a row bring a day of inspired work

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#843](https://github.com/danhicks96/ostrog-public-ci/pull/843)

Merged in #843 (which replaced #824). Measured ([receipt](https://github.com/danhicks96/ostrog-public-ci/issues/537#issuecomment-7472680264)): the alive report on seeds 1–4 over 600 days is identical before and after #843, so `mood_hi` is unchanged. `examples/inspired_census.rs` (#945) saw 2 transitions in 57,520 person-days on seeds 1–4, 0.0035 per 100. Limit: the census looks hourly. The rule grants `Inspired` at 05:00:13 and the census first looks at 06:00, so a grant lost before then (for example by a death) is not counted. The rate is a lower bound.

Inner life and story. RimWorld's inspirations are what a good mood is for: a watcher sees a contented smith turn out fine work for a day. Here it would come from a cause, a week of good days, and only to someone with the skill to use it. Tracking issue: [#537](https://github.com/danhicks96/ostrog-public-ci/issues/537).

**Acceptance:** Test `crates/hf-sim/tests/moods.rs::a_week_of_good_days_inspires_a_skilled_maker`: a crafter at skill 10 kept at mood 0.8 and stress 0 for five dawns holds `Inspired` on the fifth and builds a staged table in at most 1/1.3 of the ticks; the same person at skill 3 is never inspired; a person whose mood dips under 0.6 on day 4 starts the count again. Measured: `Inspired` rows per 100 person-days on seeds 1-4 after a related item (expect a few, not one per person per week); `mood_hi` unchanged. development-history entry. Enum variants appended.

### OST-547 · Two foragers chat every evening and neither ever learns where the other found berries: let a warm talk pass on a known food plant or water

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#944](https://github.com/danhicks96/ostrog-public-ci/pull/944)

Living world and rule 3 (knowledge belongs to people and moves by telling). "The blackberries by the ford are ripe" is the commonest thing people tell each other, and it makes foragers' paths follow talk, which a watcher can see. Tracking issue: [#556](https://github.com/danhicks96/ostrog-public-ci/issues/556).

Code landed in #944. Acceptance is not verified: over seeds 1–4 together, "nothing to gather" per person-day fell from 2.353 to 1.610 and starvation deaths from 31 to 5 ([receipt](https://github.com/danhicks96/ostrog-public-ci/pull/944)). But "nothing to gather" rose on seed 2 (1.852 to 2.933) and seed 4 (0.972 to 1.297), so "neither worse" is not established on every seed. Tracked in [#985](https://github.com/danhicks96/ostrog-public-ci/issues/985).

**Acceptance:** Test `crates/hf-sim/tests/knowledge.rs::a_friend_tells_where_the_berries_are`: A has seen a fruiting bush 25 tiles away; B has not. After one warm talk B holds `Known::FoodPlant` for it with A's seen tick and confidence 0.6, and B's next forage goes there; a cold talk passes nothing. Measured: "nothing to gather" per person-day (a related item's tally) and starvation deaths on seeds 1-4 before and after; neither worse. development-history entry.

### OST-552 · The idle and the industrious gather for a short store alike: scale the Stock option by industry

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** None · **Public PR:** None

Inner life. When the stores run short, the hard workers should be the first out with a basket. Tracking issue: [#561](https://github.com/danhicks96/ostrog-public-ci/issues/561). Already implemented on main. The exact dispositions guard passes and the change is recorded in FIXLOG.

**Acceptance:** Test `crates/hf-sim/tests/dispositions.rs::industrious_weigh_stocking_more`: stores at 1.5 days, one known fruiting bush 8 tiles off, two traced adults with industry 0.9 and 0.1 (other dispositions 0.5). The `Stock` option's `temperament` in the Why? trace is 1.32 and 0.68 (±0.01). Measured: not a separate measure; a related item's tuning table covers it. development-history entry.

### OST-553 · Nobody can say whether a person sticks to one kind of work: add work hours by family to the alive report

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Audit · **Public PR:** [#1029](https://github.com/danhicks96/ostrog-public-ci/pull/1029) · **Public PR:** None

Inner life. Sibling items need a before number for "the carpenter mostly saws". Tracking issue: [#562](https://github.com/danhicks96/ostrog-public-ci/issues/562).

**Verification.** The six craft hours and two haul hours test passed. The [600-day measurements](https://github.com/danhicks96/ostrog-public-ci/issues/562#issuecomment-7621185832) are summarized under OST-282 before that preference rule lands.

**Acceptance:** Test `crates/hf-sim/tests/alive_report.rs::work_family_hours_count_a_staged_day`: one person `Working` a craft designation for 6 sampled hours and a haul for 2: top-family share 0.75 and craft hours 6. Measured: the baseline top-family share on seeds 1-8 at 600 days, tabled in a related item before a related item lands. Not a sim change (no development-history entry).

### OST-554 · Children spend their hours just like adults, and no report shows children or trait quartiles apart

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI (OX) · **Public PR:** [#988](https://github.com/danhicks96/ostrog-public-ci/pull/988)

Inner life. a related item (childhood) and a related item/a related item (temperament, leisure) need these before-numbers on every seed. Tracking issue: [#563](https://github.com/danhicks96/ostrog-public-ci/issues/563).

**Acceptance:** Test `crates/hf-sim/tests/alive_report.rs::children_are_counted_apart`: two children held `Loitering` and two adults held `Working` for 24 sampled hours: the children's standing share is 1.0 and the adults' work share is 1.0. Measured: seeds 5, 7 and 8 at 600 days reproduce this issue's children and quartile figures within ±1 point, pasted in the PR. Not a sim change (no development-history entry).

### OST-555 · No report breaks down the half of waking hours spent standing or idle by reason or pastime

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and watcher. Every slice in related items has a target in these shares: plain `Loitering` + `Idle` under 12% of waking hours on seeds 1-8, all three deities, at 600 days. Tracking issue: [#564](https://github.com/danhicks96/ostrog-public-ci/issues/564).

**Acceptance:** Test `crates/hf-sim/tests/alive_report.rs::day_section_shares_sum_to_one`: a 2-day run on seed 1: the activity shares, the `Stay` reason shares (of `Staying` hours) and the pastime kind shares (of `Leisure` hours) each sum to 100% ±0.5. Measured: seeds 1-8 at 600 days, Steady, the plain `Loitering` + `Idle` share of waking hours, pasted in related items as the before number. Not a sim change (no development-history entry).

### OST-558 · A grudge holder tends and chats with the one they mean to get even with

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** danhicks96 · **Public PR:** None

A grudge should show as coolness. The violence that may follow is D48's to judge. Tracking issue: [#567](https://github.com/danhicks96/ostrog-public-ci/issues/567).

**Acceptance:** Test `crates/hf-sim/tests/aims_pursuit.rs::getting_even_never_tends_the_other_first_when_another_healer_is_free`. X hurt, two healers at equal distance, one holding `GetEven(X)`: the other healer tends X. With the holder as the only healer, X is still tended within the day. Measured: not a census key; the digest change is noted in the development history. development-history entry.

### OST-559 · Two who bear a grudge against each other talk as amiably as anyone and quarrel no more often

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** danhicks96 · **Public PR:** [#1543](https://github.com/danhicks96/ostrog-public-ci/pull/1543)

A grudge should show as quarrels when the two meet. Tracking issue: [#568](https://github.com/danhicks96/ostrog-public-ci/issues/568).

**Acceptance:** Test `crates/hf-sim/tests/aims_pursuit.rs::getting_even_makes_a_quarrel_likelier_when_they_talk`. 200 seeded talks between the same pair at opinion 0 and mood 0: the `Quarrelled` count when one holds `GetEven` at strength 1.0 is at least twice the count without it. Measured: quarrel rate between GetEven pairs against all pairs, seeds 1-4, 300 days (a related item's 2× target). development-history entry.

### OST-561 · A parent who wants to keep a small child safe sleeps wherever is nearest

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

The parent sleeping beside the child makes the want visible. Tracking issue: [#570](https://github.com/danhicks96/ostrog-public-ci/issues/570).

**Acceptance:** Test `crates/hf-sim/tests/aims_pursuit.rs::a_parent_keeping_a_child_safe_sleeps_near_them`. At dusk, a child asleep in a bed, and two free beds equally far from the parent, one 3 tiles from the child and one 15. The parent holding `KeepSafe(child)` takes the near one; without the want, the choice follows the existing tie rule. Measured: not a census key; the digest change is noted in the development history. development-history entry.

### OST-562 · A miner caught below by a cave-in goes back down an unlit gallery the next day as if nothing happened

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

A miner who will not go down without a lamp gives caution a face. Tracking issue: [#571](https://github.com/danhicks96/ostrog-public-ci/issues/571).

**Acceptance:** Test `crates/hf-sim/tests/fears.rs::a_dark_fear_keeps_one_out_of_an_unlit_gallery_unless_a_lamp_is_there`. A person hurt in a `RoofFell` below ground holds Dark 0.5. At Dark 0.8, `fears::lean` for a Mine order in an unlit gallery is at most 0.45, and 1.0 with a lit Lamp 3 tiles away. A `FearsTheDark` person holds Dark 0.8 after one daily pass. Measured: Mine and DigStairs orders taken by Dark holders in unlit ground, seeds 1-4, 600 days. development-history entry.

### OST-563 · Someone burned standing in a fire runs at the next one as readily as anyone

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

A person who hangs back from a fire they were burned in is legible caution. Tracking issue: [#572](https://github.com/danhicks96/ostrog-public-ci/issues/572).

**Acceptance:** Test `crates/hf-sim/tests/fears.rs::one_burned_hangs_back_from_the_next_fire_when_others_can_fight_it`. A burn "in the fire" gives Fire 0.6. A new fire with two people who know BeatFlames at equal distance, one holding Fire 0.6: the other responds first. Alone, the afraid one still responds within the hour. Measured: not a census key; the digest change is noted in the development history. development-history entry.

### OST-564 · A builder who fell two storeys and broke a bone takes the next upper-floor order as readily as anyone

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

A builder who will not work the upper floor gives caution a face. Upper storeys still get built by others (D79/D81). Tracking issue: [#573](https://github.com/danhicks96/ostrog-public-ci/issues/573).

**Acceptance:** Test `crates/hf-sim/tests/fears.rs::one_who_fell_will_not_work_the_upper_floor`. A forced 2-level fall onto dry ground that leaves a wound gives Heights 0.6. One level gives none. At Heights 0.8, `fears::lean` for a build order one storey up is at most 0.55, and 1.0 for one at ground level. Measured: not a census key; the digest change is noted in the development history. development-history entry.

### OST-565 · A fear once formed is never beaten

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

Without a way out, fears only accumulate. Overcoming gives the watcher an arc: "Bofau fished the ice again, and at last without shaking". Tracking issue: [#574](https://github.com/danhicks96/ostrog-public-ci/issues/574).

**Acceptance:** Test `crates/hf-sim/tests/fears.rs::five_safe_mornings_on_the_ice_halve_the_fear`. A holder of Ice 0.6 makes five unharmed `Fished { ice: true }` trips: strength is 0.3, `faced` is 0 and one `OvercameFear` was pushed. A survived `WentThroughIce` after the third trip resets `faced` to 0 and leaves strength ≥ 0.6. Measured: at least one `OvercameFear` per seed on seeds 1-4 at 600 days. development-history entry.

### OST-570 · Every people holds a stance on theft, yet a starving person never steals and nobody ever accuses a thief

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Theft under hunger, and the accusation that follows, is the darker side of the hunger story the audit says is missing. Tracking issue: [#579](https://github.com/danhicks96/ostrog-public-ci/issues/579).

**Acceptance:** Test `crates/hf-sim/tests/sharing.rs::a_starving_one_of_lax_stance_takes_kept_food_and_a_witness_accuses`: a person at hunger 0.1 with Theft lean +0.3 beside a chest of food kept by another house, a witness awake 5 tiles off: within a day the taker carries one unit, `kept_by` is cleared on it, one `Stole` is pushed and the offence's accuser is the witness. Test `sharing.rs::a_strict_stance_starves_rather_than_steal`: the same with lean -0.7: no `Goal::Take` is chosen over 3 days. Measured: `Stole` per seed, seeds 5-8 at 300 days, in the sibling item's census. Record the change in the development history and verify that `tools/enum_order.py` passes.

### OST-571 · A partner asleep while someone courted their partner never hears of it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Most partners will not be standing there. Being told is how a courtship under someone's nose usually comes out, and a related item's discovery of an affair reads this same path. Tracking issue: [#580](https://github.com/danhicks96/ostrog-public-ci/issues/580).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::a_partner_told_of_a_courtship_is_jealous_at_half`: C courts B while A, B's partner, sleeps and D watches from 5 tiles; A holds nothing. After D and A talk, A holds `Jealous` about C at half a related item's weight and a `Wronged` bond of -0.2 toward C; D's record is gone, so a second talk adds nothing. Measured: jealousy episodes per seed in a related item's census, told and seen. development-history entry.

### OST-573 · A hungry person asks any friend for food, not the one they have watched feed others

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Who people turn to in a hunger shows what the valley knows of each other. Tracking issue: [#582](https://github.com/danhicks96/ostrog-public-ci/issues/582).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::the_hungry_ask_the_one_they_saw_provide`: a hungry asker with two possible helpers, H1 and H2, at equal opinion, distance and food, holding two `Provided` regards of H1 and none of H2: the asker's `AskForHelp` reason names H1. Measured: not tuned here; a related item records the effect. development-history entry.

### OST-574 · A returning exile is taken back or turned away whatever the valley has seen of them

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

The prodigal's return should turn on what they were known for, a healer or a brawler, as well as on who still loves them. Tracking issue: [#583](https://github.com/danhicks96/ostrog-public-ci/issues/583).

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::a_returning_exile_known_for_good_is_taken_back`: the same returning exile, with the same opinions held of them, set so the bar alone sits 0.1 short of a welcome: taken in when the community holds five `Tended` regards of them, turned away when it holds five `Fought` regards. Measured: returns taken in and turned away, in a related item's census. development-history entry.

### OST-600 · Chairs, shelves, crates, cooking pots, fence posts and furnaces are never built, while food rots on the ground

**Milestone:** Fill in the living world · **State:** Ready · **Developer:** None · **Public PR:** None

Living world and watcher. In DF and RimWorld, each piece of furniture exists because someone needs it for something: a crate keeps food, a shelf holds the goods of a workshop, a pen fence keeps the herd. Here these kinds are dead weight in the code and missing from the valley, while food rots on the ground beside a camp that could make a crate. Tracking issue: [#114](https://github.com/danhicks96/ostrog-public-ci/issues/114).

**Acceptance:** Each slice's scenario test. a related item census on seeds 1-8, 600 days: each kept kind is built at least once in at least 6 of 8 seeds, and ground-rot events fall by a third where a crate stands. What would a normal person do here? Make a box for the food that keeps going off; put the pot on the fire.

### OST-601 · Lean-tos would litter the camp once everyone has beds: strike one when its owner has a bed

**Milestone:** Fill in the living world · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1059](https://github.com/danhicks96/ostrog-public-ci/pull/1059)

It keeps the camp's look honest, and the logs and hides go back to the store. Tracking issue: [#119](https://github.com/danhicks96/ostrog-public-ci/issues/119).

**Acceptance:** Test `crates/hf-sim/tests/lean_to.rs::a_lean_to_is_struck_three_days_after_its_owner_has_a_bed`. Done when: it passes.

### OST-602 · An exile is gone for good: nobody sent away ever comes back to ask to be taken in

**Milestone:** Fill in the living world · **State:** Ready · **Developer:** None · **Public PR:** None

The prodigal's return, welcomed or turned away, closes an exile's story; it also tests reputation and loyalty. Tracking issue: [#125](https://github.com/danhicks96/ostrog-public-ci/issues/125).

**Foundation landed:** the daily return (the exile's own weighed attempt: whom they miss, how near they are, the anger they expect; distrusted once met) is in `systems/society.rs::exiles_return` with `tests/exile_return.rs` (D403). What remains is the judging of a returner by their record (OST-574).

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::an_exile_may_return_and_be_judged`: with forced rolls, an exile returns after 2 years and is taken in when their former partner and two friends still hold them above +0.5, and turned away when nobody does. Done when the test passes.

### OST-606 · A fisher who drowns through the ice leaves no record of where the ice gave way

**Milestone:** Fill in the living world · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1012](https://github.com/danhicks96/ostrog-public-ci/pull/1012)

A death needs a place before it can become a warning, a lesson or a taboo. Tracking issue: [#158](https://github.com/danhicks96/ostrog-public-ci/issues/158).

**Acceptance:** Test: `crates/hf-sim/tests/fishing.rs::an_ice_death_is_recorded_at_the_water`. Build a pond in a forced winter at −8 °C. Call `fish::caught` with a seed whose roll hits. The test finds `WentThroughIce` with `at` equal to the water tile, followed by `Died`. Done when that test passes and `tools/enum_order.py` is green.

### OST-607 · Midwinter ice a whole season thick drowns fishers as readily as ice one night old

**Milestone:** Fill in the living world · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

New ice and rotten spring ice kill. Midwinter ice does not. Once ice has a thickness, the danger sits where a person could learn to see it. Tracking issue: [#168](https://github.com/danhicks96/ostrog-public-ci/issues/168).

**Depends on:** OST-606

**Acceptance:** Test: `crates/hf-sim/tests/fishing.rs::thin_ice_gives_way_thick_ice_holds`. 1,000 forced trips on 3 cm ice give 1-6% deaths. 1,000 on 20 cm ice give none. Done when: the test passes; the seed 1-8 soak with all three deities shows at most 2 `ice_deaths` per seed; each of those deaths falls within the first 3 or last 3 days of winter.

### OST-608 · Fishers will stand on ice beside people drinking open water, and no one knows if one ice rule would cause thirst

**Milestone:** Fill in the living world · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

Two rules for the same ice would contradict each other on screen: a fisher on the ice beside someone drinking at open water. But switching drinking over blind could cause a thirst crisis. Tracking issue: [#186](https://github.com/danhicks96/ostrog-public-ci/issues/186).

**Acceptance:** Done when the comparison table (thirst deaths per seed, parched hours) is posted on a related item with the chosen answer. If the answer is to switch, file the change as a follow-up XS slice whose test is `crates/hf-sim/tests/thirst.rs::nobody_goes_thirsty_beside_a_frozen_pond`.

### OST-609 · Find out why the same people take the flux from foul water up to ten times

**Milestone:** Fill in the living world · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#899](https://github.com/danhicks96/ostrog-public-ci/pull/899)

The 300-day Steady seed-7 trace attributed 20 repeat cases. Ten drank from a different tile at the chosen stand, eight chose water they already believed foul under need, and two came to believe their chosen water was foul before drinking it. None used a below-bank source. The run did not establish memory eviction or explain the historical cohorts. See the [fix log](history/FIXLOG.md) for the full tally and digest. Tracking issue [#203](https://github.com/danhicks96/ostrog-public-ci/issues/203) covers the investigation. Correcting the source mismatch is separate work.

**Acceptance:** Record the attribution in the fix log and tracking issue. The armed, unarmed, and unmodified runs match, and the existing `tests/debuglog.rs` digest guard passes.

The selected-source mismatch has its own behavior follow-up in [#900](https://github.com/danhicks96/ostrog-public-ci/issues/900).

### OST-610 · A valley that buries several people from the same ice never makes a rule, a taboo or a mark about it

**Milestone:** Fill in the living world · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

- Living world and story engine. Dwarf Fortress's civilisations carry ethics and values, and its sites carry engraved records of what happened there; the place remembers. - ostrog already has the custom machinery ("we do not eat X, because Y fell ill of it"). The ice and the foul pond are the obvious next customs: "we do not go on the north pond after the first thaw, because Fenemar and Fenalin went through it". - What a watcher sees: a taboo born, kept and later lapsed. A stake at the bank that a stranger heeds. Tracking issue: [#221](https://github.com/danhicks96/ostrog-public-ci/issues/221).

**Acceptance:** Soak, seeds 1-8 and all three deities: every community with two or more ice deaths at one stretch within a year forms a `PlaceTaboo`. No ice death in a community whose taboo covers that stretch, while the taboo stands. People who joined after the deaths (newcomers, children) fish that ice at under half the rate of a control community.

### OST-611 · A place taboo, once formed, changes nothing about where its keepers fish or fetch water

**Milestone:** Fill in the living world · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A taboo nobody keeps is cosplay. It should change what the people who keep it do. Tracking issue: [#235](https://github.com/danhicks96/ostrog-public-ci/issues/235).

**Depends on:** OST-610

**Acceptance:** Test: `crates/hf-sim/tests/culture.rs::a_taboo_keeps_them_off_the_winter_ice`. A keeper's fishing factor on the tabooed pond in winter is 0.1 or less, and 1.0 in summer. A member who has not adopted it gets 1.0. Done when the test passes.

### OST-201 · Mood terms in the colony report

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#638](https://github.com/danhicks96/ostrog-public-ci/pull/638)

OST-904 delivered the report. The original seed 5 run on `c1dc4c3` reproduced the historical 600-day baseline. [#193](https://github.com/danhicks96/ostrog-public-ci/issues/193) is complete. Track subsequent mood balance under [#248](https://github.com/danhicks96/ostrog-public-ci/issues/248).

**Acceptance:** Test: `tests/mood.rs::mood_terms_sum_to_mood` (a built person: the clamp of the four terms equals the stored mood after one needs stripe). Done when `ostrog soak --opening --alive --seed 5 --days 600` reproduces seed 5's figures within 2 points (median +1.00, ≥ 0.9 about 64%) and the output is pasted into this issue.

### OST-206 · Cheerful and downcast people have the same mood: temperament never sets a baseline

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1063](https://github.com/danhicks96/ostrog-public-ci/pull/1063)

In The Sims a cheerful or gloomy temperament shifts the resting emotion; here two people of opposite temperament cannot be told apart by mood. Tracking issue: [#245](https://github.com/danhicks96/ostrog-public-ci/issues/245).

**Acceptance:** Test: `tests/mood.rs::cheerful_and_downcast_differ_on_the_same_day` (cheerfulness 0.9 vs 0.1, all else identical: moods differ by ≥ 0.2, neither clamped). Done when the census shows the top cheerfulness tercile's median mood at least 0.15 above the bottom tercile's on seeds 1-4.

### OST-207 · Mood sits at the top for most people, so a settled colony and a crisis look the same

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The slices before this one change the shape of the formula with first-cut constants. This slice sets the numbers against the targets once, with the census, and records them. Tracking issue: [#248](https://github.com/danhicks96/ostrog-public-ci/issues/248).

**Depends on:** OST-206, OST-212, OST-224

**Acceptance:** Targets, colonist snapshots days 60-600, every seed and deity: median +0.2 to +0.4; share ≥ 0.995 at most 2%; share ≥ 0.9 at most 10%; share < 0 between 10% and 25%; share < −0.3 between 3% and 10%; in every seed with a death group of items (two or more of a community within 10 days) or a famine, that window's community p10 ≤ −0.2; cheerfulness tercile gap ≥ 0.15. Guards: breaks and quarrels per head-year within ±30% of the pre-OST-203 soak unless OST-224 has landed; population at day 600 within 15% on seeds 1-4. Test: `tests/mood.rs::a_settled_person_is_mildly_content` (fed, rested, slept in a bed, a warm talk yesterday, 48 routine memories, mood between +0.15 and +0.5). Post the census table meeting the targets on the issue.

### OST-209 · Ten quarrels in two days weigh −3.0 but four ghost sightings weigh one: stack thoughts with limits

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Audit · **Public PR:** [#1035](https://github.com/danhicks96/ostrog-public-ci/pull/1035) · **Public PR:** None

RimWorld gives each thought def a stack limit and a multiplier for each extra copy, so a run of the same misfortune hurts more than one, but not without bound. Without it a bad day of squabbles reads as a catastrophe and a haunting reads as nothing. Tracking issue: [#254](https://github.com/danhicks96/ostrog-public-ci/issues/254).

**Acceptance:** Tests: `tests/mood.rs::ten_quarrels_in_two_days_weigh_less_than_three` (ten Quarrel thoughts with one person sum to at most 2× one; with three different people at most 3×); `tests/mood.rs::a_haunting_counts_more_than_one_sighting` (three GhostSeen in three days sum to more than 1.5× one). `tests/stress.rs` passes unchanged. Done when both tests pass and the census on seeds 1-4 shows breaks per head-year within ±30% of before.

### OST-210 · A good meal every day feels as good on the hundredth day as on the first

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Audit · **Public PR:** [#1044](https://github.com/danhicks96/ostrog-public-ci/pull/1044)

The Sims and RimWorld both treat the ordinary as ordinary: RimWorld subtracts an expectation as a colony grows comfortable; a Sim's routine needs being met gives no lasting emotion. Habituation makes the absence of the routine (a night on the ground after a season in bed) felt, and its presence quiet. Tracking issue: [#258](https://github.com/danhicks96/ostrog-public-ci/issues/258).

**Acceptance:** Tests: `tests/mood.rs::a_good_meal_every_day_wears_off` (AteWell refreshed daily for 10 days: day-10 contribution ≤ 0.35 of day 1); `tests/mood.rs::the_first_bed_after_rough_nights_feels_good` (SleptRough for 3 nights then SleptInBed: SleptInBed at full weight). Done when both pass and the census on seeds 1-4 is pasted (mean thoughts term before/after).

### OST-211 · Grief for a friend weighs the same as a good meal and is gone from mood in a day and a quarter

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI · **Public PR:** [#818](https://github.com/danhicks96/ostrog-public-ci/pull/818)

Merged in #818 with its guard tests; the measured part of the acceptance is not yet recorded, so the entry stays in review.

A feeling is the most specific thing a person carries; at present it reaches mood as a flat ±0.1-0.15 blip with no object. Tracking issue: [#261](https://github.com/danhicks96/ostrog-public-ci/issues/261).

**Acceptance:** Tests: `tests/feelings.rs::grief_for_a_friend_outweighs_a_good_meal` (a friend at opinion 0.8 dies: for 24 hours the Grieving thought outweighs AteWell); `tests/feelings.rs::a_feeling_thought_names_its_object`. Done when both pass and breaks per head-year on seeds 1-4 are within ±30% of before (if not, lower k for Fear first: fear contagion was the round-7 culprit).

### OST-212 · A death, a fright or starvation moves mood less than a run of good meals

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Once routine positives habituate (OST-210) and stacks are bounded (OST-209), the table itself decides what a life feels like. It should put loss, pain and fear above comfort. Tracking issue: [#264](https://github.com/danhicks96/ostrog-public-ci/issues/264).

**Depends on:** OST-209, OST-210, OST-211, OST-207

**Acceptance:** Test: `tests/mood.rs::partner_loss_outweighs_a_week_of_good_meals` (a person with daily AteWell, SleptInBed and GoodTalk loses a partner: mood stays at least 0.4 below the same person without the loss for 5 days). Guards: `tests/stress.rs`, `tests/breaks.rs`, `tests/qa_1026.rs` arrival scenario pass; breaks per head-year on seeds 1-4 within ±30%. Done when the census shows the thoughts term moving most in at least 60% of person-days with a mood change above 0.2.

### OST-213 · The mood panel says "a quarrel" but not with whom: name the subject of each thought

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1057](https://github.com/danhicks96/ostrog-public-ci/pull/1057)

"Mood: low, because: a quarrel with Huflio, grieving for Gooskge" is a story; "a quarrel, grieving" is a stat. Tracking issue: [#267](https://github.com/danhicks96/ostrog-public-ci/issues/267).

**Acceptance:** Test: `tests/why.rs::because_names_who_a_thought_is_about` (built quarrel between A and B: A's because-string contains B's name). Done when the test passes and an inspect screenshot of a person after a quarrel is attached.

### OST-214 · Nothing measures mourning, such as how soon the widowed re-pair or who visits a grave

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Every a related item slice is judged by these numbers. Tracking issue: [#271](https://github.com/danhicks96/ostrog-public-ci/issues/271).

**Depends on:** OST-201, OST-250

**Acceptance:** Test: `crates/hf-sim/tests/alive_scenarios.rs::mourning_keys_on_partner_dies`, on a related item's shared "partner dies" scene. Done when the section reproduces seeds 5's re-pairing gap (median 8.0 days, 5 of 6 within 10) and the seeds 1-4 table is pasted here as the baseline.

### OST-221 · Anger at one neighbour makes a person less willing to talk to everyone

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

design-feelings.md section 5 asks for "fear on going near its object; anger on Confront and Avenge against its object". With objects this becomes possible: two people in the same mood choose differently because they are angry at different people. Tracking issue: [#293](https://github.com/danhicks96/ostrog-public-ci/issues/293).

**Depends on:** OST-225

**Acceptance:** Test: `tests/feelings.rs::anger_at_one_person_does_not_cool_talk_with_another` (angry at A: Talk-with-B score unchanged within 1%, Talk-with-A down ≥ 25%); `tests/feelings.rs::fear_of_a_place_keeps_them_from_it_not_from_everywhere`. Done when both pass and talks and quarrels per head-year on seeds 1-4 are within 15% of before.

### OST-223 · Nobody knows how a person felt when they broke down

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

OST-224 ties breaks to mood; its effect has to be measured on the breaker, not the colony. Tracking issue: [#300](https://github.com/danhicks96/ostrog-public-ci/issues/300).

**Depends on:** OST-201

**Acceptance:** Test: none beyond building the example. Done when the seeds 1-4 table is pasted here as the baseline (expected: most breaks at mood ≥ 0.5).

### OST-224 · A contented person breaks as easily as a miserable one

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

RimWorld's breaks come at low-mood thresholds; a person's mood should be the visible warning a break is coming. This only makes sense once mood is honest (OST-207). Tracking issue: [#303](https://github.com/danhicks96/ostrog-public-ci/issues/303).

**Depends on:** OST-207, OST-223

**Acceptance:** Test: `tests/breaks.rs::the_content_hold_on_longer` (two people with the same stress 0.7 and calm 0.4, moods +0.6 and −0.6: only the second breaks in the next hour). Done when OST-223's table on seeds 1-4 shows ≤ 15% of breaks at mood ≥ 0.5 and breaks per head-year within ±30% of before.

### OST-225 · Nobody ever sulks at anyone, even after a break over them

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A sulk is the commonest real-life reaction to a grievance and the easiest for a watcher to read: two people who will not sit together at the hearth. Tracking issue: [#306](https://github.com/danhicks96/ostrog-public-ci/issues/306).

**Depends on:** OST-221

**Acceptance:** Test: `tests/breaks.rs::a_sulker_keeps_away_from_the_one_they_resent` (A sulking at B, both at the hearth at dusk: A does not choose the hearth spot beside B and does not talk with B for the day; talks with C as usual). Done when the test passes and sulks appear on seeds 1-4 with breaks per head-year within ±30%.

### OST-226 · A tantrum breaks whatever is nearest, never the things of the one resented

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Audit · **Public PR:** [#1041](https://github.com/danhicks96/ostrog-public-ci/pull/1041)

A tantrum at the bed of the one you resent is a scene with two people in it, and a grievance for the other to carry. Tracking issue: [#309](https://github.com/danhicks96/ostrog-public-ci/issues/309).

**Remaining check.** The merged PR reports 45 of 97 tantrums broke nothing, above the 25% ceiling.

**Acceptance:** Test: `tests/breaks.rs::a_tantrum_over_someone_is_aimed_at_their_things` (A angry at B; B's bed 10 tiles away, a stool beside A: the bed or a piece next to it breaks, not the stool, and the offence's victim is B). Done when the test passes and OST-223's table shows tantrums breaking nothing at ≤ 25% on seeds 1-4.

### OST-228 · A widowed partner hears of the death from whoever happens to talk to them next: tell kin first

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1076](https://github.com/danhicks96/ostrog-public-ci/pull/1076)

What would a normal person do here? Someone who saw the death goes to find the partner and tells them. That walk, and the telling, are the scene. Tracking issue: [#316](https://github.com/danhicks96/ostrog-public-ci/issues/316).

**Acceptance:** Test: `tests/accounts.rs::kin_are_told_first` (a witness, the partner 20 tiles away and three others nearby: the partner holds the account before any of the three). Done when the test passes and, on seeds 1-4, the median delay from a death to the partner's knowing is under a day for partners on the map.

### OST-230 · No one's character changes over a life, and no report would show it if it did

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

OST-229's target (20-50% of colonists with a ≥ 0.1 shift by year 10, none past 0.25) needs a census. Tracking issue: [#322](https://github.com/danhicks96/ostrog-public-ci/issues/322).

**Depends on:** OST-201

**Acceptance:** Test: none beyond building the example. Done when it prints 0% on seeds 1-4 today and the table is pasted here as the baseline.

### OST-231 · Nothing in a life can change a person's core disposition once they are created

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Every trigger (OST-232 to OST-234) goes through one function, so the caps and the record cannot be bypassed. Tracking issue: [#326](https://github.com/danhicks96/ostrog-public-ci/issues/326).

**Depends on:** OST-232, OST-233, OST-234

**Acceptance:** Test: `tests/dispositions.rs::a_shift_is_capped_and_recorded` (five shifts of +0.08 to caution within a year apply only 0.1 in total; a sixth after a year applies; all recorded with their cause; never more than +0.25 from born). Done when the test passes and the digest is unchanged (no caller yet).

### OST-232 · Losing a partner or a child leaves no mark on who someone is

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A widowed partner who is a little quieter for good is the long tail of a loss a watcher can see in the inspect panel and in choices (cheerfulness feeds mood via OST-206; sociability feeds talk and loneliness, `dispositions.rs:142-154`). Tracking issue: [#329](https://github.com/danhicks96/ostrog-public-ci/issues/329).

**Depends on:** OST-231

**Acceptance:** Test: `tests/dispositions.rs::losing_a_partner_leaves_them_quieter` (built death of a partner at bond 0.9: cheerfulness 0.06 lower, a CoreShift naming the death; a friend's death changes nothing). Done when the test passes and OST-230's census lists bereavement as a cause on seeds 1-4.

### OST-233 · Being mauled, taken captive or nearly killed leaves nobody warier

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A person who was bitten by a wolf, and is warier for it ever after, has a history you can see in what they do (caution feeds wander and aversion radius: `dispositions.rs:163-172`, `memory.rs:238-242`). Tracking issue: [#332](https://github.com/danhicks96/ostrog-public-ci/issues/332).

**Depends on:** OST-231

**Acceptance:** Test: `tests/dispositions.rs::the_night_the_wolf_came_leaves_them_warier` (a built beast attack: caution up by 0.05 with the attack as cause; a second attack the same year capped by OST-231). Done when the test passes and the census on seeds 1-4 shows trauma shifts with causes.

### OST-234 · Making a masterwork or bringing down a rival changes nothing about a person

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Arcs need upward turns too, not only scars. Tracking issue: [#335](https://github.com/danhicks96/ostrog-public-ci/issues/335).

**Depends on:** OST-231

**Acceptance:** Test: `tests/dispositions.rs::a_masterwork_leaves_them_surer` (a built masterwork: independence +0.04 with the item's event as cause). Done when the test passes and triumph causes appear in the census on seeds 1-4.

### OST-236 · A night of loss or a beast bite melts into an average, so people keep no vivid memory of it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

This is the store every later slice reads. It changes no behaviour on its own. Tracking issue: [#342](https://github.com/danhicks96/ostrog-public-ci/issues/342).

**Depends on:** OST-238, OST-239

**Acceptance:** Test: `tests/episodes.rs::a_vivid_night_is_kept_as_its_own_episode` (a built beast bite and a death in one day, then sleep: two episodes with their own event ids; forty routine meals form none); `tests/episodes.rs::the_store_keeps_the_most_vivid_eight`. Done when both pass, the digest is unchanged apart from saved fields, and RSS on a 600-day soak rises by less than 2% (D16).

### OST-237 · Nothing counts how many vivid memories people hold, recall or retell

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

OST-235's targets (60% of colonists hold an episode by day 300; 30% recalled in 20 days; ≥ 1 told per 10 people a day) need numbers. Tracking issue: [#345](https://github.com/danhicks96/ostrog-public-ci/issues/345).

**Depends on:** OST-236, OST-201

**Acceptance:** Test: none beyond building the example. Done when the seeds 1-4 baseline (with formation only) is pasted here.

### OST-238 · Seeing the ford, the stranger or the wolf's kind again brings nothing back

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Recall is how a past shapes the present: a pang at the ford is a moment a watcher can read ("Perdric remembered the night Oldtooth came"), and it is how episodes colour mood without an unbounded sum. Tracking issue: [#348](https://github.com/danhicks96/ostrog-public-ci/issues/348).

**Depends on:** OST-236, OST-209

**Acceptance:** Test: `tests/episodes.rs::seeing_the_place_brings_it_back` (a person with a bite episode at P walks within sight of P: a Recalled thought and one Recalled event; again an hour later: nothing). Done when the test passes and OST-237 shows ≥ 30% of episodes recalled within 20 days on seeds 1-4.

### OST-239 · People tell of other people's deaths and old-world tales, but never of what happened to them

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

"By the hearth, Perdric told of the night Oldtooth went for them" is the story engine running on a person's own life, and it spreads fear of a place or regard for a person the way gossip does. Tracking issue: [#352](https://github.com/danhicks96/ostrog-public-ci/issues/352).

**Depends on:** OST-236

**Acceptance:** Test: `tests/episodes.rs::a_story_told_keeps_it_vivid_and_warns_the_listener` (teller with a bite episode at P talks warmly with B: B gains a Hardship/Place memory near P; the episode's `retold` is 1). Done when the test passes and OST-237 shows ≥ 1 episode told per 10 people per day on seeds 1-4, with total talk events within 10% of before.

### OST-244 · No report shows whether people act differently when the colony is miserable

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. Every later OST-243 slice must show that it moved this number, and OST-200 needs it as a before-and-after too. Tracking issue: [#368](https://github.com/danhicks96/ostrog-public-ci/issues/368).

**Acceptance:** Test: `tests/alive_report.rs::mood_fifth_table_has_a_row_per_fifth`, which runs the report for 2 days on seed 1 and checks that every non-empty mood fifth has a row. Done when the table for seeds 1-4 over 200 days is pasted into OST-243 as the baseline.

### OST-245 · Contentment changes nothing anyone does: the content seek company, help and wander no more than the strained

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. In The Sims, a happy person is more sociable and more giving. A content camp should look warmer than a strained one, with more visiting and more help offered. Tracking issue: [#371](https://github.com/danhicks96/ostrog-public-ci/issues/371).

**Acceptance:** Test: `tests/autonomy.rs::high_mood_seeks_company_and_helps`. At mood +0.9 against 0, with a hurt kinsman and a friend 6 tiles away, the content one chooses Tend or Talk at least 1.2x as often over 12 hours. Done when it passes and OST-244 shows talking higher in the top mood fifth than in the middle.

### OST-246 · A miserable person has nowhere to go but the crowd

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. The Sims and RimWorld both show low mood as a person keeping apart before anything breaks. A watcher should see the sad one at the edge of camp, not standing among the others. Tracking issue: [#374](https://github.com/danhicks96/ostrog-public-ci/issues/374).

**Acceptance:** Test: `tests/autonomy.rs::low_mood_withdraws_from_the_crowd`. Mood -0.8, secured, five others at the hearth: within 6 hours the person chooses `Withdraw`, and the tile is at least 6 from everyone. At mood +0.5 they never choose it. At hunger 0.3 (unsecured) they never choose it. Done when it passes.

### OST-247 · Low spirits hit every temperament the same: the cheerful carry on no better and the warm do not turn to friends

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. The same bad week should look different on different people, as Dwarf Fortress facets set how a dwarf copes. Without this, mood is one more uniform dial. Tracking issue: [#378](https://github.com/danhicks96/ostrog-public-ci/issues/378).

**Depends on:** OST-246

**Acceptance:** Test: `tests/dispositions.rs::warm_low_turns_to_a_friend`. Two people at mood -0.8, warmth 0.9 and 0.1, each with a friend near. Over 12 hours the warm one talks with the friend at least 1.5x as often, and the cold one withdraws more. Done when it passes.

### OST-248 · People work and talk as much on miserable days as on happy ones, and mood's pull on choices is untuned

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. The effect must be visible, but must not starve a colony or flood it with breakdowns. Tracking issue: [#381](https://github.com/danhicks96/ostrog-public-ci/issues/381).

**Depends on:** OST-245, OST-246, OST-247

**Acceptance:** Measured, between the lowest and highest colony-mood fifths: the working share differs by at least 25% (relative); the talking share differs by at least 15%; hunger, thirst and cold deaths stay within 10% of the OST-200-only baseline; breakdowns stay within a fifth. Test: `tests/normal_person.rs` unchanged and green. Done when the table is in OST-243 and the FIXLOG and DECISIONS entries are written.

### OST-250 · Nobody counts how the bereaved spend their days, or whether the angry avoid whom they are angry at

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. OST-217 to OST-253 need a before number. Tracking issue: [#386](https://github.com/danhicks96/ostrog-public-ci/issues/386).

**Depends on:** OST-214, OST-214

**Acceptance:** Test: `tests/alive_scenarios.rs::grief_section_counts_a_mourner`, which runs the report for 3 days on a related item's "partner dies" scene and checks that one mourner is counted. Done when seeds 1-4 over 300 days are tabled in OST-249.

### OST-251 · Grief makes people talk less to everyone alike, instead of seeking those who share the loss

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1591](https://github.com/danhicks96/ostrog-public-ci/pull/1591)

Inner life. Grief is shared: people sit with whoever else loved the dead. Today grief only makes everyone a little quieter. Tracking issue: [#388](https://github.com/danhicks96/ostrog-public-ci/issues/388).

**Acceptance:** Test: `tests/feelings.rs::griever_seeks_one_who_also_grieves`. A mourner with two equally liked neighbours, one of whom also grieves the dead: over 12 hours the mourner talks with that one at least 2x as often. Done when it passes.

**Verification:** #1591 merged in train 5 (#1594, `f5ceb286`), its follow-up #1621 in train 7 (#1641, `217a612f`; D175 amends D172). `feelings.rs::griever_seeks_one_who_also_grieves` passes on main. The issue (#388) stays open for review.

### OST-252 · After a quarrel, anger does not keep the two apart; only the general aversion filter does

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1071](https://github.com/danhicks96/ostrog-public-ci/pull/1071)

Inner life. A watcher should see two people who just fell out keep apart for a while, then come round. Tracking issue: [#390](https://github.com/danhicks96/ostrog-public-ci/issues/390).

**Acceptance:** Test: `tests/feelings.rs::angry_one_keeps_away`. Force a quarrel between two friends (opinion 0.6); over the next 8 hours neither chooses Talk with the other. They talk with each other again within 2 days. Done when it passes and the OST-250 census shows talks with the quarrel partner within a day down by at least 50%.

### OST-253 · The bold never go and have it out with someone who wronged them

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Story engine. In RimWorld and The Sims, insults and fights between colonists come from who resents whom. Here quarrels come from chance in ordinary talk. A watcher should see someone cross the camp to have it out. Tracking issue: [#392](https://github.com/danhicks96/ostrog-public-ci/issues/392).

**Depends on:** OST-252

**Acceptance:** Test: `tests/feelings.rs::bold_angry_one_has_it_out`. After a forced quarrel, someone with caution 0.1 and Violence lean 0.3 chooses `HaveItOut` within a day, and a second quarrel follows at least 30% of the time over 50 scenario seeds. Someone with caution 0.8 never chooses it. Test: `tests/resume.rs` (old saves) still loads `Talking` without `heated`. Done when both pass.

### OST-254 · Grief and anger will pull choices past the written limit on feelings, with no recorded decision

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Without a recorded call, a future agent will "fix" the band back. Tracking issue: [#394](https://github.com/danhicks96/ostrog-public-ci/issues/394).

**Depends on:** OST-251, OST-252, OST-253

**Acceptance:** Measured on seeds 1-8: at least 60% of those who lose someone they rated above 0.5 visit the grave within 5 days; talks with the person one is angry at fall by at least 50%; quarrels, fights and feuds stay within a fifth of baseline. Done when the table, the row and the FIXLOG entry are in.

### OST-256 · No census measures how far people stray from home on raid days

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1553](https://github.com/danhicks96/ostrog-public-ci/pull/1553)

Inner life. Sibling items need a baseline and a target. Tracking issue: [#398](https://github.com/danhicks96/ostrog-public-ci/issues/398).

**Acceptance:** Test: `tests/pipeline.rs::fear_census_runs`, which runs the census core for 2 days on seed 1. Done when seeds 1-8 over 300 days are tabled in OST-255.

### OST-257 · Once the awe fades the place is forgotten: nobody makes a wondered-at place their own spot

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. Dwarf Fortress preferences last. A watcher who sees someone keep going back to the same cave mouth for years sees a person. Tracking issue: [#400](https://github.com/danhicks96/ostrog-public-ci/issues/400).

**Acceptance:** Test: `tests/memory.rs::a_favourite_place_outlasts_the_feeling`. Ten days after a strong awe at a cavern, with the feeling gone, a curious finder still revisits it at least once in 5 days. Done when it passes.

### OST-259 · A strong temperament could override hunger and thirst, and its pull on choices is untuned across seeds

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life without breaking rule 7: temperament must never kill anyone. Tracking issue: [#404](https://github.com/danhicks96/ostrog-public-ci/issues/404).

**Acceptance:** Measured on seeds 1-8: R² of working on dispositions is at least 0.35 (today 0.08), talking at least 0.3 (0.08), eating at least 0.15 (0.04); the industry quartile ratio for working is at least 2.0 (today 1.4); hunger, thirst and cold deaths stay within 10%; `examples/normal_person.rs` leisure-while-unsecured hours do not rise. Done when the test passes and the table is in OST-258.

### OST-261 · No census reports how bunched waking and bedtimes are, or the spread of sleep between people

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#951](https://github.com/danhicks96/ostrog-public-ci/pull/951)

Inner life and the watcher. OST-262 to a related item need these as the before numbers. Tracking issue: [#409](https://github.com/danhicks96/ostrog-public-ci/issues/409).

**Acceptance:** Test: `tests/night_sleep.rs::wake_bunching_census_runs`, a 3-day run on seed 1 that checks the busiest-window share is between 0 and 1. Done when seeds 1-8 over 300 days are tabled in OST-260.

### OST-262 · An early riser cannot get up before 06:00: the wake rule uses one clock for all

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1295](https://github.com/danhicks96/ostrog-public-ci/pull/1295)

Inner life and the watcher. A few people up at 04:30 lighting the fire is the first sign of a personality in the morning. Tracking issue: [#412](https://github.com/danhicks96/ostrog-public-ci/issues/412).

**Acceptance:** Test: `tests/night_sleep.rs::early_riser_is_up_before_the_rest`. Two adults in beds, offsets -2 and 0, fed. On day 3 the early one's `Slept` row is between 04:00 and 04:30 and the other's at 06:00. Test: `tests/night_sleep.rs` (a related item's guards) stays green. Done when both pass.

**Verification:** #1295 merged in train 7 (#1641, `217a612f`). `night_sleep.rs::early_riser_is_up_before_the_rest` and the rest of that file passed on the train's four required checks.

### OST-263 · A late sitter still leaves the hearth at 21:00 and lies down with everyone else

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Someone who keeps late is the last at the fire. That is a picture a watcher remembers. Tracking issue: [#416](https://github.com/danhicks96/ostrog-public-ci/issues/416).

**Depends on:** OST-262

**Acceptance:** Test: `tests/culture.rs::late_sitter_stays_at_the_hearth`. Offsets +1.5 and 0: at 21:30 the late one is at the hearth and the other is abed or going to bed. Done when it passes and `tests/normal_person.rs` stays green.

### OST-264 · Everyone needs exactly eight hours' sleep and tires at exactly the same rate

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Some people need nine hours and some get by on six and a half. Tracking issue: [#419](https://github.com/danhicks96/ostrog-public-ci/issues/419).

**Depends on:** a per-person sleep rhythm on the agent, derived from the genome and saved with a default (the first slice of OST-260; no public entry yet).

**Acceptance:** Test: `tests/night_sleep.rs::long_sleeper_sleeps_longer`. Two people with need_h 9.0 and 6.5, no night clamp (nocturnal off, daytime nap): from rest 0 to 0.99, the first sleeps at least 2 h longer. Done when it passes and OST-261 shows the sleep-share sd at 2.5 or above.

### OST-265 · Nobody is ever described as an early riser or one who keeps late

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1298](https://github.com/danhicks96/ostrog-public-ci/pull/1298)

Watcher. The inspect panel should name what the watcher can now see in the mornings. Tracking issue: [#422](https://github.com/danhicks96/ostrog-public-ci/issues/422).

**Acceptance:** Test: `tests/dispositions.rs::rhythm_shows_as_a_surface_trait`. Offset -2 gives "early riser" in the list, offset 0 gives neither, and the list never exceeds 5. Done when it passes.

### OST-266 · The written rules still say everyone rests at one rate and sleeps until 06:00, though people now have their own rhythms

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A future agent must not undo the rhythms as a regression of a related item. Tracking issue: [#425](https://github.com/danhicks96/ostrog-public-ci/issues/425).

**Depends on:** OST-262, OST-263, OST-264

**Acceptance:** Measured on seeds 1-8: the busiest 5-minute window holds 15% of wakings or fewer (today 42-60%); the sleep-share sd is at least 3 points (today 1.4); a related item's measure holds, with awake at 02:00 at 5% or less and nobody awake 01:00-04:00 loitering or wandering; exhaustion deaths are unchanged. Done when the table, TIME.md, the row and the FIXLOG entry are in.

### OST-268 · Find out whether there is any work to take: open and takeable orders per idle adult per daylight hour

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1555](https://github.com/danhicks96/ostrog-public-ci/pull/1555)

Inner life. If there is no work to take, the fix is in the planner and in people wanting their own projects (a related group of items). If there is work going untaken, the fix is in `decide.rs`. Tracking issue: [#432](https://github.com/danhicks96/ostrog-public-ci/issues/432).

**Acceptance:** Test: `tests/work.rs::takeable_matches_the_work_loop`. In a scenario with five orders, one reserved, one of another community and one on cooldown, `takeable` returns exactly the other two, and the decision only ever picks from them. Done when the answer is written in OST-267 and docs/FIXLOG.md: "takeable orders per idle adult per daylight hour: X; the kinds that wait longest: ...".

**Verification:** #1555 merged at `69c5de89`. The [daylight census](https://github.com/danhicks96/ostrog-public-ci/issues/429#issuecomment-7865794002) and the OST-268 entry in `docs/history/FIXLOG.md` record 27,222 startable observations in 5,512 idle adult daylight hours over 60 days on seeds 5–8. The work-loop parity and busy cooking controls passed again on `8f8b53b0`. OST-269 still needs to separate admission from scoring.

### OST-269 · When a work order is ready to take, nobody can see which gate shuts it or which goal beats it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. This tells whether a related item (a personal work window) or a score change is the right fix. Tracking issue: [#434](https://github.com/danhicks96/ostrog-public-ci/issues/434).

**Depends on:** OST-268

**Acceptance:** Test: `tests/debuglog.rs::decision_log_carries_every_work_option`. In a scenario with two takeable orders, both appear in the logged options with their scores. Done when the answer is in OST-267 and FIXLOG: "work blocked by tiredness X%, hunger Y%, night Z%; beaten by Talk A%, Gather B%, ...".

### OST-270 · Find out how much of the day goes to failed starts, failed walks and the loiter after each

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1072](https://github.com/danhicks96/ostrog-public-ci/pull/1072)

Inner life and the watcher. A failure costs not only the act but also the loiter that follows it, which shows on screen as standing about. Tracking issue: [#436](https://github.com/danhicks96/ostrog-public-ci/issues/436).

**Acceptance:** Test: `tests/failed_plans.rs::failure_loiter_is_attributed`. A scenario with an unreachable forage target: the census attributes the next 40 ticks to "no path". Done when the answer is in OST-267 and FIXLOG: "failures cost X person-hours a day, Y% of loitering".

### OST-271 · Find out why a quarter of talks end "they left", and why the sociable talk no more than the solitary

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1554](https://github.com/danhicks96/ostrog-public-ci/pull/1554)

Inner life. Sociability should show as who seeks company, and the failures are standing about. Tracking issue: [#438](https://github.com/danhicks96/ostrog-public-ci/issues/438).

**Acceptance:** Test: `tests/social.rs::talk_census_counts_starter_and_joiner` (2 scripted talks). Done when the answer is in OST-267 and FIXLOG: "failed talks: partner began work X%, went to sleep Y%, walked off Z%; the sociable start N times as many talks but spend M times the time".

### OST-273 · Nobody counts the fires, fights and homecomings people sail past because they are busy

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. Sibling items need a measure of what is missed. Tracking issue: [#442](https://github.com/danhicks96/ostrog-public-ci/issues/442).

**Acceptance:** Test: `tests/pipeline.rs::missed_moments_census_runs` (2 days, seed 1). Done when seeds 1-8 over 300 days are tabled in OST-272.

### OST-274 · Two people come to blows ten tiles away and nobody looks up

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Story engine. A crowd gathering, or scattering, at a fight is what makes a fight an event a watcher sees. Tracking issue: [#444](https://github.com/danhicks96/ostrog-public-ci/issues/444).

**Depends on:** OST-253

**Acceptance:** Test: `tests/autonomy.rs::a_fight_nearby_draws_eyes`. Force a fight between two people; of four bystanders mid-haul within 10 tiles, those with curiosity 0.8 and caution 0.2 move toward it within 2 minutes, and those with caution 0.9 move away or carry on. Done when it passes.

### OST-275 · A partner walks in after a ten-day trading trip and the other goes on sitting at the hearth

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#913](https://github.com/danhicks96/ostrog-public-ci/pull/913)

Inner life. In The Sims, Sims greet each other when one comes home. It is the simplest way to show that a bond exists. Tracking issue: [#107](https://github.com/danhicks96/ostrog-public-ci/issues/107).

**Acceptance:** Test: `tests/journeys.rs::partner_home_from_the_road_is_greeted`. A partner returns while the other sits at the hearth 15 tiles off; within 5 minutes the other chooses Talk with them. Done when it passes.

### OST-276 · People act on things they never saw or heard: who is hurt across camp, where a friend really is, that the lost were found

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** None

Inner life and the living world. The maintainer's rule 8 says "observation is evidence, not omniscience", and D60 sets the knowledge model. Dwarf Fortress and RimWorld both let people act on what they can see, which produces the small human errors (two people at one bush, a talk partner who has walked off) that make a village look real, and lets kindness and neglect be noticed and remembered. When knowledge comes from sight and talk, a hurt person alone in the woods goes untended until someone finds them. Tracking issue: [#127](https://github.com/danhicks96/ostrog-public-ci/issues/127).

**Acceptance:** Scenario tests, one per slice below. Probe metric on seeds 1-8: the share of Talk, Tend and pick-claim choices whose target the chooser could not see or had not been told of falls from its a related item baseline to under 5%. "Nothing to gather" and "they left" failures rise by no more than 15%: some human error is the point, a flood of it is not.

### OST-277 · A forager knows which bush a neighbour across the valley is walking to

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** None

Inner life and rule 8. Saying where one is off to is a social act worth modelling, and it is cheap: those who talked or sat at the hearth together this hour know each other's plans. Tracking issue: [#136](https://github.com/danhicks96/ostrog-public-ci/issues/136).

**Acceptance:** Test: `tests/known.rs::a_picker_out_of_sight_is_not_known`. Two foragers of one community 40 tiles apart, out of sight, pick the same remembered bush: the second walks there and fails "nothing to gather". If they talked first, the second picks another bush. Done when it passes and a related item shows "nothing to gather" up by no more than 15%.

### OST-278 · A healer knows who is hurt anywhere within 25 tiles without seeing or being told

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** None

Story engine. Someone hurt and alone, found late, and the guilt of the one who did not look, is a story a watcher remembers. Omniscient tending removes it. Tracking issue: [#148](https://github.com/danhicks96/ostrog-public-ci/issues/148).

**Acceptance:** Test: `tests/health.rs::nobody_tends_a_hurt_they_never_saw_or_heard_of`. A wounded person 20 tiles away behind walls; a healer with a poultice tends them only after walking into sight or after the wounded one's kin talks with the healer. Done when it passes and a related item's fever guard tests stay green.

### OST-279 · Searchers stop looking for the lost the moment the lost one is found anywhere, before anyone could know

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** None

Inner life. Searching on after the lost one is safe, until word comes, is human and a small story of its own. Tracking issue: [#162](https://github.com/danhicks96/ostrog-public-ci/issues/162).

**Acceptance:** Test: `tests/search_loop.rs::searcher_learns_of_the_find_by_word`. One of the lost is found by A on the far side; B, searching, keeps searching until B talks with A or sees the found one. Done when it passes.

### OST-282 · Liking a kind of work never changes, whatever happens at it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and story. In Dwarf Fortress, a dwarf's preferences come from what they have lived. A smith who lost a hand at the forge and came to hate it is a story. Tracking issue: [#456](https://github.com/danhicks96/ostrog-public-ci/issues/456).

**Before changes to work preferences.** OST-553 recorded the [eight-seed baseline](https://github.com/danhicks96/ostrog-public-ci/issues/562#issuecomment-7621185832)
on `9056d7e` with `ostrog soak --opening --seed N --days 600 --alive`. Each value is the median
fraction of a qualifying person's work hours spent in their most frequent work family.
Compare like-for-like populations when testing a change to preferences.

| Seed | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Top family | 0.420 | 0.379 | 0.415 | 0.393 | 0.424 | 0.395 | 0.454 | 0.452 |

**Acceptance:** Test: `tests/dispositions.rs::a_masterwork_makes_a_liking`. A person who does not like craft makes a masterwork at a bench; within a day craft is liked, with a `Chose` row. Done when it passes.

### OST-283 · Twenty different situations, from a hearth evening to a day-long daze, all read "resting a moment"

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and watcher. In The Sims, every interaction has its own name and animation, so a glance tells you what someone is doing and why. In RimWorld the colonist bar and inspect line name the job ("warming up", "sitting at the campfire", "in a daze"). Here, a quarter of every life reads as one undifferentiated pause, so personality and circumstance cannot show. A watcher who clicks someone sitting out a breakdown, someone keeping warm and someone hearing a tale gets the same three words. Tracking issue: [#465](https://github.com/danhicks96/ostrog-public-ci/issues/465).

**Acceptance:** Each slice's named test (`tests/activity_reasons.rs`: `every_stay_has_its_own_words`, `free_lists_match_the_old_hand_lists`, `goal_arrivals_name_their_reason`, `a_walk_with_no_way_reads_waiting_for_a_way`, `a_dazed_person_is_not_called_to_an_observance`, `an_observance_ring_reads_at_observance`). Probe on seeds 1-8, all three deities, 600 days: the share of colony hours in plain `Loitering` falls from 23-25% to under 10%, and every hour is attributed to a named activity. Total hours do not change materially (this is a relabelling): sleeping, eating and talking stay within ±1 p

### OST-284 · Twelve systems decide who is free with their own hand-written lists of activities

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1273](https://github.com/danhicks96/ostrog-public-ci/pull/1273)

Every later slice that adds an activity (OST-285-a related item, the OST-286 leisure) would otherwise have to find and edit these lists by hand. A missed one changes who comes to an observance without anyone noticing. Tracking issue: [#458](https://github.com/danhicks96/ostrog-public-ci/issues/458).

**Acceptance:** `crates/hf-sim/tests/activity_reasons.rs::free_lists_match_the_old_hand_lists`: for every pre-existing variant, each helper gives what the replaced `matches!` gave. The world digest test is unchanged. Done when no hand-written "free" list of activities remains outside `mind/activity.rs`.

### OST-285 · Sitting at the hearth, warming by a fire and looking for someone all read 'resting a moment'

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1311](https://github.com/danhicks96/ostrog-public-ci/pull/1311)

This is the audit's "eight intentions collapse into Loitering", and the largest share of the screen's still figures. Tracking issue: [#459](https://github.com/danhicks96/ostrog-public-ci/issues/459).

**Depends on:** OST-284

**Acceptance:** `crates/hf-sim/tests/activity_reasons.rs::goal_arrivals_name_their_reason`. It builds three cases: a hearth at 19:00 with two secure people, a cold night beside a lit hearth, and a fire to flee. After arrival each person is `Staying` with `AtHearth`, `Warming` and `Sheltering` respectively. Existing `tests/culture.rs` and `tests/normal_person.rs` pass. Done when no goal arrival in `decide.rs` produces `Loitering`.

### OST-286 · A secure, rested person has nothing to do but "rest a moment" for a few minutes at a time, all day

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life (The Sims bar) and watcher. - In RimWorld, recreation is a need that falls through the day. Each joy activity has a *joy kind* (social, solitary, meditative, cerebral, gaming and so on). Doing one kind builds a per-kind *tolerance* that cuts its gain and fades over days, so a colonist drifts between kinds and a too-narrow life shows up as "recreation variety" in mood. - The Sims picks free-time interactions by personality, so a neat sim tidies and an outgoing one phones a friend. Tracking issue: [#466](https://github.com/danhicks96/ostrog-public-ci/issues/466).

**Depends on:** OST-284, OST-292, OST-296, OST-303, OST-307, OST-287, OST-288, OST-289, OST-290, OST-291

**Acceptance:** Each slice's named test. The end-to-end ones: `crates/hf-sim/tests/leisure.rs::a_secure_rested_person_takes_a_stroll` (OST-288); `tolerance_moves_people_between_kinds` and `two_people_same_place_different_days` (OST-291); `crates/hf-sim/tests/normal_person.rs::no_pastime_or_chore_while_unsecured` (OST-322). a related item census, seeds 1-8, all three deities, 600 days: Waking hours in plain `Loitering` + `Idle` under 20% (from 50-55%). Activity switches under 90 a day (from about 170). At least 3 pastime kinds per adult per season. Disposition quartile differences of at least 5 points for sociability and industry. Thirst, hunger and cold deaths must not increase on the same seeds. With work finished and food in store, look for whittling, visiting a friend or walking the river. Check for repeated stretches of standing still fifty times a day.

### OST-287 · Nothing a person does for its own sake lasts longer than a few minutes

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI History (OH) · **Public PR:** Pending

A pastime of 1-2 game-hours is the unit the watcher sees. It is also what slows the flicker (OST-286). Tracking issue: [#460](https://github.com/danhicks96/ostrog-public-ci/issues/460).

**Depends on:** OST-284

**Acceptance:** `crates/hf-sim/tests/leisure.rs::a_pastime_restores_recreation`: a person set to `Leisure { Stroll, ticks_left: 1200 }` with recreation 0.3 ends with recreation 0.3 + gain ±0.01, and tolerance for Outdoors rises by 0.15. Done when the test passes.

### OST-288 · A fed, rested person with a free morning never takes a stroll along the path by camp

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

This is the decision that turns the framework into visible behaviour (OST-286). Tracking issue: [#461](https://github.com/danhicks96/ostrog-public-ci/issues/461).

**Depends on:** OST-287

**Acceptance:** `crates/hf-sim/tests/leisure.rs::a_secure_rested_person_takes_a_stroll`: a fed camp with a worn path at 10:00, recreation 0.2. Within 2 game-hours the person is in `Leisure { Stroll }`. `crates/hf-sim/tests/leisure.rs::nobody_strolls_hungry`: the same camp with hunger 0.3; no Stroll in 12 hours. Done when both pass.

### OST-289 · A life with no pastime for days does not weigh on anyone, and a varied one does not lift them

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

RimWorld turns joy deprivation and recreation variety into mood. Here a thought is the bounded, curated route, and it leaves the mood formula to the mood cluster (OST-286). Tracking issue: [#462](https://github.com/danhicks96/ostrog-public-ci/issues/462).

**Depends on:** OST-287

**Acceptance:** `crates/hf-sim/tests/leisure.rs::restless_after_a_day_without_pastime`: recreation 0.1 at dawn gives `Restless`; three kinds in five days give `WellOccupied`. Done when the test passes.

### OST-290 · Pastimes would leave no trace in the record, or would flood it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a person taking up whittling for the first time is news; the fiftieth stroll is not. Tracking issue: [#464](https://github.com/danhicks96/ostrog-public-ci/issues/464).

**Depends on:** OST-287

**Acceptance:** `crates/hf-sim/tests/leisure.rs::first_pastime_of_a_kind_is_told_once_a_season`: three strolls in two days give one Minor and three Trace events. Done when the test passes.

### OST-291 · Half of waking hours are spent standing still, and leisure is untuned on every seed and deity

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The framework's numbers (gain, tolerance step, fit weights) decide whether personality shows (OST-286). Tracking issue: [#467](https://github.com/danhicks96/ostrog-public-ci/issues/467).

**Depends on:** OST-288, OST-289, OST-293, OST-294, OST-295

**Acceptance:** Measured with the day section of the alive report, seeds 1-8, all three deities, 600 days: Waking hours in plain `Loitering` + `Idle` under 20%. Fewer than 90 activity changes a day. At least 3 pastime kinds per adult per season. Quartile difference of at least 5 points for sociability (Social) and industry (Making). Deaths by thirst, hunger and cold not higher than before on any seed. Two end-to-end scenario tests that hold the tuning in place: `crates/hf-sim/tests/leisure.rs::tolerance_moves_people_between_kinds` (a person offered only a Solitary and a Social pastime does ne

### OST-292 · Left to themselves, people only walk to a random spot; nobody has a pastime of their own

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and watcher. In RimWorld, solitary joy (cloud-watching, meditating, a walk) is how an introvert recovers, and the activity you see tells you who someone is. The Sims' autonomous free-time pick is mostly personality. Here the curious and the incurious differ only in how often they walk to a random tile. Tracking issue: [#471](https://github.com/danhicks96/ostrog-public-ci/issues/471).

**Depends on:** OST-288, OST-286, OST-296, OST-307, OST-320, OST-293, OST-294, OST-295

**Acceptance:** Scenario test `the_curious_explore_and_find` (tests/leisure_solo.rs). A secure camp with an unseen berry bush 18 tiles out: within 3 days a curiosity 0.9 person has walked there and holds `Known::FoodPlant` for it; a curiosity 0.1 person has not. Scenario test `whittling_leaves_a_figure_with_a_maker`. One person, a chisel and planks, 5 days: at least one `Figurine` whose history names them. Scenario test `nobody_fishes_for_pleasure_on_ice`: a frozen lake at −8 °C, 10 days, zero `FishForPleasure`. Scenario test `sky_watching_only_in_clear_dusk`. a related item census, seeds 1-8, all three deities, 600 days. Each of the four pastimes reaches at least 20% of adults. The top industry quartile spends at least 3 percentage points more of its hours on Making than the bottom quartile. No increase in drowning through ice on any seed, or in starvation or thirst deaths.

### OST-293 · The curious walk to random tiles and come back with nothing; nobody goes to see what is over the hill

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

In RimWorld and The Sims, curiosity shows as going somewhere and coming back knowing something. Here it shows only as more random walking (OST-292). Tracking issue: [#468](https://github.com/danhicks96/ostrog-public-ci/issues/468).

**Depends on:** OST-288

**Acceptance:** `crates/hf-sim/tests/leisure_solo.rs::the_curious_explore_and_find`: a secure camp with an unseen berry bush 18 tiles out. Within 3 days a curiosity-0.9 person knows it and holds a Discovery memory; a curiosity-0.1 person does not. Done when the test passes and `tests/normal_person.rs` still passes.

### OST-294 · Nobody sits at the water's edge with a line for the pleasure of it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A quiet hour at the river is the classic solitary pastime. It must never become another way onto the ice. Tracking issue: [#469](https://github.com/danhicks96/ostrog-public-ci/issues/469).

**Depends on:** OST-288

**Acceptance:** `crates/hf-sim/tests/leisure_solo.rs::nobody_fishes_for_pleasure_on_ice`: a frozen lake at −8 °C beside a secure camp for 10 days gives zero `FishForPleasure`. `crates/hf-sim/tests/leisure_solo.rs::a_quiet_hour_at_the_bank`: the same lake at 12 °C gives at least one. Done when both pass.

### OST-295 · Nobody ever stops to watch the sky, though the valley has a sky to watch

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

RimWorld's cloud-watching is the cheapest contemplative pastime, and it puts a person still and seated outdoors for a reason. Tracking issue: [#470](https://github.com/danhicks96/ostrog-public-ci/issues/470).

**Depends on:** OST-288

**Acceptance:** `crates/hf-sim/tests/leisure_solo.rs::sky_watching_only_in_clear_dusk`: over 3 days with the sky forced Clear at 17:00, a curious secure person watches at least once; with the sky forced Overcast, never. Done when the test passes.

### OST-296 · Evenings at the hearth are a log line, not a scene: nobody is seen telling, singing, playing or visiting

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life (The Sims bar) and watcher. - The Sims' group interactions (a joke told to a room, a game at a table, dropping by a friend's house) are where relationships visibly form. - RimWorld's social joy (chatting at a campfire, games at a table, a party gathering) makes social leisure a place people go together. - DF's taverns and performances make the evening the settlement's stage. Here the evening has real content (tales that drift, a shared drink) that nobody can see happening. Tracking issue: [#472](https://github.com/danhicks96/ostrog-public-ci/issues/472).

**Depends on:** OST-287, OST-288, OST-286, OST-311, OST-320

**Acceptance:** Each slice's scenario test. a related item census, seeds 1-8, all three deities, 600 days: Social pastimes (walk together, visit, song, game, telling) at least 4% of waking hours. The most sociable quarter spends at least 4 points more of its hours on social pastimes than the least sociable. Hearth-evening feed lines no more than one per community per evening, so a related item's listener flood does not return. What would a normal person do here? After a fed, safe day, sit with others round the fire, hear a tale or a song, play a game, go and see a friend.

### OST-297 · Nobody ever does anything together except talk for six minutes

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Every social pastime in OST-296 needs one tested way to bring a companion along without a second decision system. Tracking issue: [#473](https://github.com/danhicks96/ostrog-public-ci/issues/473).

**Depends on:** OST-288, OST-284

**Acceptance:** `crates/hf-sim/tests/leisure_social.rs::a_friend_joins_a_walk_only_when_free_and_secured`. Two friends in a secure camp: the invitee joins, both `Leisure { WalkTogether, with: Some(other) }`. The same with the invitee at work, or hungry: no join. Done when the test passes.

### OST-298 · The one telling a tale at the hearth looks exactly like everyone listening

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: the teller is the centre of the day's one shared scene. Tracking issue: [#474](https://github.com/danhicks96/ostrog-public-ci/issues/474).

**Depends on:** OST-297, OST-285

**Acceptance:** `crates/hf-sim/tests/culture.rs::the_teller_is_seen_telling`: three people at a hearth at 19:30, one with a fresh tale. After the tick, the teller is `Leisure { TellTale }` and each listener's recreation rose. Done when the test passes and the existing culture tests are unchanged.

### OST-299 · On a hearth evening with nothing new to tell, the same old tales are told again and nobody ever sings

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

DF's performances and RimWorld's gatherings make the evening the social peak, and a song is the cheapest shared act that needs no new content. Tracking issue: [#475](https://github.com/danhicks96/ostrog-public-ci/issues/475).

**Depends on:** OST-290, OST-298

**Acceptance:** `crates/hf-sim/tests/culture.rs::a_song_on_an_evening_with_no_new_tale`: three secure sitters with no fresh tales; one Song event and all three in `Leisure { Song }`. The same with one hungry sitter: no song. Done when the test passes.

### OST-300 · Nobody ever plays a game, at a table or anywhere else

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

RimWorld's table games and The Sims' chess and cards are the standard picture of friends at ease, and a reason for a table to exist. Tracking issue: [#476](https://github.com/danhicks96/ostrog-public-ci/issues/476).

**Depends on:** OST-297

**Acceptance:** `crates/hf-sim/tests/leisure_social.rs::two_friends_play_a_game_at_the_table`: a secure house with a table and two friends at 15:00. Both end in `Leisure { Game }` within 3 game-hours, and their opinions rise. Done when the test passes.

### OST-301 · Nobody ever goes to see a friend: company is six minutes with whoever is near

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The Sims' "visit a friend" is the main way an outgoing person's life looks different from a solitary one. Tracking issue: [#477](https://github.com/danhicks96/ostrog-public-ci/issues/477).

**Depends on:** OST-297

**Acceptance:** `crates/hf-sim/tests/leisure_social.rs::a_sociable_person_visits_a_friend`: a sociable (0.9) person whose friend sits 20 tiles off goes to them, and both are in `Leisure { Visit }` for at least 1,200 ticks. A solitary (0.1) person in the same place does not. Done when the test passes.

### OST-302 · Sociable people and others talk the same share of the day, so sociability does not show

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The social pastimes only matter if a sociable life looks different. Tracking issue: [#478](https://github.com/danhicks96/ostrog-public-ci/issues/478).

**Depends on:** OST-298, OST-299, OST-300, OST-301

**Acceptance:** Measured: Social pastimes at least 4% of waking hours. The sociability quartile gap at least 4 points. Hearth Pastime feed lines at most one per community per evening. No rise in rule-7 leisure-while-unsecured (OST-321). Done when the table is in the PR.

### OST-303 · Children spend their days exactly like adults: a quarter of their hours standing about, and nobody plays

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and watcher. The Sims' children have their own needs and their own play interactions. RimWorld's children play (with toys, with each other, at "play-acting" work) to grow, and DF's children run about the fortress. A village whose children stand still a quarter of the day reads as a work camp, not a family's home. Children are also where legacy lives (audit section 4: births are rare), so their days should look like childhood. Tracking issue: [#479](https://github.com/danhicks96/ostrog-public-ci/issues/479).

**Depends on:** OST-287, OST-288, OST-297, OST-286, OST-292, OST-296

**Acceptance:** Each slice's scenario test. a related item census, seeds 1-8, all three deities, 600 days: Children's plain loitering + idle under 12% of waking hours. Play at least 15% of their waking hours. No child more than 10 tiles from camp or a parent while playing (asserted in the census). What would a normal child do here? Run about with the others near home, play at what the grown-ups do, and come in when called.

### OST-304 · Children become friends by standing four tiles apart, whatever they are doing

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Friendship from play should come from playing (OST-303). Tracking issue: [#480](https://github.com/danhicks96/ostrog-public-ci/issues/480).

**Depends on:** OST-287 (the Leisure activity) and OST-818 (children's play), so a child can be seen at play.

**Acceptance:** `crates/hf-sim/tests/childhood.rs::only_children_who_play_together_bond`: two awake children 3 tiles apart, both loitering: no gain. Both in `Play` together: +0.04 each. Done when the test passes.

### OST-305 · Children watch the grown-ups work but never play at it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

RimWorld's children play at work; DF's learn by imitation. Playing at building is a picture a watcher reads at once. Tracking issue: [#481](https://github.com/danhicks96/ostrog-public-ci/issues/481).

**Acceptance:** `crates/hf-sim/tests/childhood.rs::a_child_plays_at_the_work_they_watched`: a child who watched a build for 2 hours later takes up `PlayAtWork`, `describe()` contains "building", and Construction rises. Done when the test passes.

**Released 19 December.** Not startable as written: `mind/leisure.rs` has only `Stroll`, and the activity by which a child takes up a pastime belongs to OST-286. Start it once that activity exists.

### OST-306 · Children's days do not look like childhood: a quarter or more of their hours are spent loitering

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Done is a number, not a feature (OST-303). Tracking issue: [#482](https://github.com/danhicks96/ostrog-public-ci/issues/482).

**Depends on:** OST-305

**Acceptance:** Measured: Children's plain loiter + idle under 12% of waking hours. Play at least 15%. Zero samples of a playing child more than 10 tiles from camp or a parent. Child deaths by drowning, cold and beasts not higher than before. Done when the table is in the PR.

### OST-307 · Industrious and orderly people never mend, tidy or keep their things: all work waits on the colony's orders

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and watcher. In The Sims, neat sims clean up unasked and lazy ones leave the dishes. That one difference is how a watcher learns who is who. RimWorld's colonists clean, repair and haul as personal work types weighted by the person. Here an industrious person with no posted order stands about as long as a lazy one. The audit's roadmap item 3 names "industrious → small chores, ordered → tidy". Tracking issue: [#486](https://github.com/danhicks96/ostrog-public-ci/issues/486).

**Depends on:** OST-286, OST-316

**Acceptance:** Each slice's scenario test. a related item census, seeds 1-8, all three deities, 600 days: The industry quartile gap on work + chores at least 3 points. The order quartile gap on tidying at least 2 points. Tools broken per 100 people per year down by half against the same seeds before. What would a normal person do here? Mend the gate a bear broke, fix the handle before it snaps, put things away; not before the day's food is in.

### OST-308 · An industrious person with no posted order stands about beside a broken stockpile

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#1007](https://github.com/danhicks96/ostrog-public-ci/pull/1007)

This is the first self-chosen chore: the clearest way industry can show (OST-307). Tracking issue: [#483](https://github.com/danhicks96/ostrog-public-ci/issues/483).

**Verification.** Both guards passed. An industrious person mended the stockpile and hunger took precedence.

**Acceptance:** `crates/hf-sim/tests/chores.rs::an_industrious_person_mends_the_broken_stockpile`: a secure camp, a stockpile at 0.4, planks in store, no planner orders. An industry-0.9 person mends it within a day; an industry-0.1 person given the same day does not take it up first. `crates/hf-sim/tests/chores.rs::nobody_mends_while_hungry`. Done when both pass.

### OST-309 · Tools wear down and snap in someone's hand; nobody ever mends one

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1566](https://github.com/danhicks96/ostrog-public-ci/pull/1566)

A worn tool mended before it snaps is a small act of care that leaves history (D57). In DF and RimWorld, worn gear is something someone sees to. Tracking issue: [#484](https://github.com/danhicks96/ostrog-public-ci/issues/484).

**Depends on:** OST-308

**Acceptance:** `crates/hf-sim/tests/chores.rs::a_worn_tool_is_mended_before_it_breaks`: an industrious person with tool wear 0.3 and a workbench mends it, wear rises to 0.7, and the story records the repair. Done when the test passes.

### OST-310 · Industrious and orderly people spend their days like everyone else, so neither trait shows

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Chores matter only if they make people different (OST-307). Tracking issue: [#485](https://github.com/danhicks96/ostrog-public-ci/issues/485).

**Depends on:** OST-308, OST-309

**Acceptance:** Measured: The industry quartile gap on work + chores at least 3 points. The order quartile gap on tidying at least 2 points. Tools broken per 100 people-years halved. Planner orders' waiting time not longer than before (the a related item measure). Done when the table is in the PR.

### OST-311 · Tables and stools are built and nobody sits at them: people eat standing where the food lies

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

Inner life, living world and watcher. - In RimWorld, eating without a table is a small mood penalty, and chairs and tables are why a dining room exists. The Sims makes every chair and table an object people use. - DF dwarves seek a table and chair in a dining hall and grumble without one. Here, furniture is set dressing that costs the colony planks and gives nobody anything. A watcher sees a furnished house next to people eating berries off the ground beside it. Tracking issue: [#487](https://github.com/danhicks96/ostrog-public-ci/issues/487).

**Acceptance:** Each slice's scenario test. a related item census on seeds 1-8, all three deities, 600 days: In communities with a table, at least 50% of meals eaten at a table. At least one seat per sleeper in 80% of houses by day 200. Starvation deaths not higher than before. What would a normal person do here? Take the bowl to the table and sit down, unless they are too hungry to wait.

### OST-312 · People eat standing where the food lies even with a table and stools beside them

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1003](https://github.com/danhicks96/ostrog-public-ci/pull/1003)

The most frequent act of the day (eating is 7.7-12.3% of hours on seeds 5-8) becomes the place furniture shows (OST-311). Tracking issue: [#488](https://github.com/danhicks96/ostrog-public-ci/issues/488).

**Acceptance:** `crates/hf-sim/tests/furniture.rs::hungry_but_not_starving_eats_at_the_table`: food in a store 5 tiles from a table with a free stool, hunger 0.4. The meal ends with the person on the stool. `crates/hf-sim/tests/furniture.rs::a_starving_person_eats_where_they_stand`: hunger 0.05; no walk. Done when both pass and `tests/normal_person.rs` passes.

### OST-313 · Eating off the ground in a house with a table costs nothing, and a meal at table gives nothing

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1009](https://github.com/danhicks96/ostrog-public-ci/pull/1009)

RimWorld's small "ate without table" thought is the bar: small, frequent, and the reason a table matters. Tracking issue: [#489](https://github.com/danhicks96/ostrog-public-ci/issues/489).

**Depends on:** OST-312

**Acceptance:** `crates/hf-sim/tests/furniture.rs::ate_without_table_stings_only_where_tables_exist`: two camps, one with a table. A ground meal gives `AteWithoutTable` only in the camp with a table; a table meal gives `AteAtTable`. Done when the test passes.

### OST-314 · Sitting down rests no one: comfort only comes from a bed and a good meal

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1424](https://github.com/danhicks96/ostrog-public-ci/pull/1424)

A chair should be worth having. In The Sims, comfort comes from what you sit on. Tracking issue: [#490](https://github.com/danhicks96/ostrog-public-ci/issues/490).

**Depends on:** OST-285

**Acceptance:** `crates/hf-sim/tests/furniture.rs::sitting_on_a_stool_restores_comfort`: a person at the hearth on a stool for 2 hours gains comfort; the same on bare ground loses it. Done when the test passes.

### OST-315 · A house of six gets one table and two stools, whoever lives there

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1002](https://github.com/danhicks96/ostrog-public-ci/pull/1002)

Rule 1 says built things are sized by who needs them. A seat per sleeper is what makes "eat at the table" (OST-312) possible for a whole household. Tracking issue: [#491](https://github.com/danhicks96/ostrog-public-ci/issues/491).

**Remaining check.** The four-person example passes. The [day-200 census](https://github.com/danhicks96/ostrog-public-ci/issues/491#issuecomment-7495980300) found enough seats in 8 of 23 occupied houses. Repeat on the current layouts before accepting the 80% target.

**Acceptance:** `crates/hf-sim/tests/grown_houses.rs::a_household_of_four_gets_four_seats`: a house with four beds and planks in store has four stools and a table within 3 game-days. a related item census: at least one seat per sleeper in 80% of houses by day 200, seeds 1-8. Done when both hold.

### OST-316 · A cramped, bare, cluttered hut and a roomy furnished house feel the same to sleep in

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

Inner life and living world. - RimWorld's room stats (space, wealth, beauty, cleanliness, then impressiveness) feed a thought in every bedroom and dining room. That is why players build, and why colonists envy a fine bedroom. - DF's room value does the same for nobles. Here a person's surroundings never touch their feelings, except a one-day bonus for fine stone. So building better has no felt result, and a watcher has no reason to look inside a house. Tracking issue: [#492](https://github.com/danhicks96/ostrog-public-ci/issues/492).

**Acceptance:** Each slice's scenario test. related items census on seeds 1-8, 600 days: The spread of room impressiveness across houses has a standard deviation of at least 0.15. The share of nights with a room thought, positive or negative, is at least 60% of bed nights. Mood effects from rooms between −0.15 and +0.25 per day, so the mood pin is not worsened. What would a normal person do here? Prefer the warmer, roomier, tidier bed, and feel the cramped, dirty one.

### OST-317 · Sleeping in a cramped, bare hut and in a fine roomy house give the same night's feeling

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1014](https://github.com/danhicks96/ostrog-public-ci/pull/1014)

This is the felt result of building well, and the RimWorld bedroom-impressiveness thought (OST-316). Tracking issue: [#493](https://github.com/danhicks96/ostrog-public-ci/issues/493).

**Acceptance:** `crates/hf-sim/tests/rooms.rs::a_cramped_night_and_a_fine_night_feel_different`: two sleepers, one in a 4-tile room for 3 and one in a furnished 16-tile room for 2. The first gets `SleptCramped`, the second `SleptInAFineRoom`. Done when the test passes and the a related item census shows room thoughts on 60% or more of bed nights.

### OST-318 · Floors never get dirty, so a room's care can never show

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1005](https://github.com/danhicks96/ostrog-public-ci/pull/1005)

RimWorld's cleanliness is the most visible room stat, and the one people can fix themselves. Tracking issue: [#494](https://github.com/danhicks96/ostrog-public-ci/issues/494).

**Acceptance:** `crates/hf-sim/tests/rooms.rs::muddy_feet_dirty_the_floor`: 50 entries from mud raise the house's dirt by 0.2 ±0.01; entries from dry grass raise nothing. Done when the test passes and digests are logged in ITERATION_LOG.

### OST-319 · With two free beds at the same distance, people pick by id, not by which room is better

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#1000](https://github.com/danhicks96/ostrog-public-ci/pull/1000)

A normal person takes the better bed when it costs nothing. Envy and ownership come later (the audit's wants and possessions item). Tracking issue: [#495](https://github.com/danhicks96/ostrog-public-ci/issues/495).

**Acceptance:** `crates/hf-sim/tests/rooms.rs::the_better_room_wins_at_equal_distance`: two free beds 6 tiles away, one in a furnished room. The sleeper takes it. Done when the test passes and `tests/normal_person.rs` (dusk shelter) passes.

### OST-320 · Leisure is gated and counted by hand-kept lists, so a new pastime would slip past the safety-first rule

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Rule 7 is the maintainer's standing rule ("Leisure is what people do once safe, not instead of getting safe"). This cluster adds a dozen leisure behaviours. If any one of them is missed by a hand list, it silently brings back the earlier failure (people at leisure while starving), and the census that would catch it cannot see it. Tracking issue: [#496](https://github.com/danhicks96/ostrog-public-ci/issues/496).

**Acceptance:** The slices' tests. The `normal_person` census (seeds 1-4, 60 days, plus the moved-camp and hungry-party cases) after the whole cluster: "hungry or short, at leisure" not above the post-fix figure of 35% (FIXLOG), with pastime hours while unsecured under 1% of unsecured hours. What would a normal person do here? Nothing new while food, water or shelter is not secured.

### OST-321 · Tooling: the leisure census counts warming and blocked waits as leisure, and would miss new pastimes

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#2160](https://github.com/danhicks96/ostrog-public-ci/pull/2160)

The rule-7 census must see new leisure (OST-286-OST-307) and stop counting the needs-driven pauses (OST-285) as leisure (OST-320). Tracking issue: [#497](https://github.com/danhicks96/ostrog-public-ci/issues/497).

**Acceptance:** Run `cargo run --release -p hf-sim --example normal_person 60 opening` before and after OST-285. Both tables go in the PR, showing the warming and Seek-pause hours leaving "leisure". `crates/hf-sim/tests/activity_reasons.rs::leisure_class_matches_the_old_census_for_old_variants`. Done when the census prints the new columns and the test passes.

**Verification:** No pull request of its own landed it: its branch pull request (#1559) was folded into train 76 (#2160, `11d8659f`), the pull request named above. `activity_reasons.rs::leisure_class_matches_the_old_census_for_old_variants` passed on the train's four required checks and on those of every train since. The before and after census tables the acceptance asks for are in the description of #1559, which was closed when its work was folded into the train. The issue (#497) is closed.

### OST-322 · No test proves that a new pastime or chore is never taken by someone hungry or homeless at dusk

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

One test that walks every variant catches the next pastime someone adds (OST-320). Tracking issue: [#498](https://github.com/danhicks96/ostrog-public-ci/issues/498).

**Depends on:** OST-288

**Acceptance:** `crates/hf-sim/tests/normal_person.rs::no_pastime_or_chore_while_unsecured`. Done when it passes for every variant present at merge time.

### OST-324 · Nobody carries an aim of their own for more than a morning: wants are one-day proposals and a dice-picked trip

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** [#827](https://github.com/danhicks96/ostrog-public-ci/pull/827)

- Pillar: inner life (audit gap #4; roadmap item 4). - In The Sims, each person always holds a few short-term wants and fears, drawn from traits, mood and life stage, under one lifetime aspiration. Meeting a want gives a good feeling and progress, and the watcher reads a person's personality from what they are reaching for. - DF's dwarves carry preferences and goals ("dreams") across their lives and react when those are thwarted. - In Ostrog a watcher cannot see anyone wanting anything across days. Tracking issue: [#500](https://github.com/danhicks96/ostrog-public-ci/issues/500).

**Acceptance:** Scenario tests, in `crates/hf-sim/tests/aims.rs`: `a_night_on_the_ground_twice_forms_a_want_for_a_bed`: two SleptRough nights → `OwnBed` with a cause event. `a_wrong_remembered_forms_get_even_with_its_doer`. `a_curious_one_with_a_tale_of_a_place_wants_to_see_it`. `aims_are_capped_at_three_and_eight_ended`. `the_same_world_forms_the_same_aims_at_1_and_6_threads`. Probe over seeds 1-8 × Steady/Relentless/Whimsical, 200 days: ≥ 80% of living adults hold at least one want on any day. Median want lasts ≥ 3 days (86,400 ticks). Every `AimTaken` names a cause. No single `AimKind` is over 40% of all aims. Check that a person sleeping rough for a week wants a bed and that someone wronged and unforgiving wants to get even.

### OST-325 · mind/intentions.rs is 522 dead lines and an earlier item was closed on it: fold its useful parts into aims

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1055](https://github.com/danhicks96/ostrog-public-ci/pull/1055)

Two goal systems, one dead, mislead the next developer. Two parts are worth keeping: - the bounded `slip_chance` (`intentions.rs:338-368`); - the reason codes of `SlipReason` (`:50-84`). Tracking issue: [#501](https://github.com/danhicks96/ostrog-public-ci/issues/501).

**Acceptance:** Tests `mind::aims::tests::slip_chance_is_bounded` and `mind::aims::tests::remind_chance_is_bounded` (moved from `intentions.rs:453-480`). `cargo build` and `tools/ci.sh` are green, and digests are unchanged. Done when: no `intentions` module remains in `src/` and the two chance functions live in `aims.rs`.

### OST-326 · There is no count of what people want: add an aims census before any want rule lands

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI (OX) · **Public PR:** [#827](https://github.com/danhicks96/ostrog-public-ci/pull/827)

Each later rule needs a number to tune against (the targets in OST-324, OST-339). Measurement goes first. Tracking issue: [#502](https://github.com/danhicks96/ostrog-public-ci/issues/502).

**Acceptance:** The example builds in CI (`cargo build --examples`) and prints zeros on seed 1 for 20 days today. Test `crates/hf-sim/tests/aims.rs::aims_census_counts_a_planted_want`: it plants one aim and the census helper counts it. Done when: the census runs and its helper is tested.

### OST-327 · Two nights on the ground and nobody wants a bed of their own: add the daily aims stage and first rule

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#827](https://github.com/danhicks96/ostrog-public-ci/pull/827)

This is the first visible want, and the cause is a plain one. It opens the stage every later rule plugs into. Tracking issue: [#503](https://github.com/danhicks96/ostrog-public-ci/issues/503).

**Depends on:** OST-326

**Verification.** Both rough-sleep tests passed. The merged PR recorded bed wants and a stated cause for all 15 events on seed 1 over 60 days. See the [digest note](history/ITERATION_LOG.md#2026-12-04--wants-a-person-holds-ost-324-326-327-328).

**Acceptance:** Test `crates/hf-sim/tests/aims.rs::a_night_on_the_ground_twice_forms_a_want_for_a_bed`: a scenario with no beds, two nights, then `OwnBed` active with a cause event. Test `aims.rs::a_night_in_a_bed_does_not_form_the_want`. `aims_census` on seed 1, 60 days, shows OwnBed wants. Digest change logged in ITERATION_LOG. Done when: rough sleepers form the want and the feed says why.

### OST-328 · Nobody sets their heart on someone or on getting even with them

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI (OX) · **Public PR:** [#827](https://github.com/danhicks96/ostrog-public-ci/pull/827)

Love and grudges are the wants a watcher reads most easily ("Mordric means to get even with Rossin"). Tracking issue: [#504](https://github.com/danhicks96/ostrog-public-ci/issues/504).

**Depends on:** OST-327

**Acceptance:** Test `crates/hf-sim/tests/aims.rs::a_wrong_remembered_forms_get_even_with_its_doer`. Test `aims.rs::a_warm_person_lets_a_wrong_go_more_often_than_a_cold_one`: over 100 seeded days, the GetEven count for warmth 0.9 is below the count for 0.1. Test `aims.rs::a_liked_unpaired_neighbour_forms_win`. Done when: both rules fire in the census on seeds 1-4 at 60 days.

### OST-330 · A curious person sets out alone for a randomly picked known place, with nothing they heard behind it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

A watcher can't connect a departure to anything the person heard or lived. Tracking issue: [#506](https://github.com/danhicks96/ostrog-public-ci/issues/506).

**Depends on:** OST-327

**Acceptance:** Test `crates/hf-sim/tests/journeys.rs::a_curious_one_with_a_tale_of_a_place_wants_to_see_it_and_goes_there`. Test `journeys.rs::a_lone_trip_names_the_tale_behind_it`. Done when: in the seed 7 census, ≥ half of `went_away` follow a `SeePlace` want.

### OST-331 · New parents never want a home of their own or to keep their child safe

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

"A house for my family" is the most ordinary want there is, and it gives the household a story. Tracking issue: [#507](https://github.com/danhicks96/ostrog-public-ci/issues/507).

**Depends on:** OST-327

**Acceptance:** Test `crates/hf-sim/tests/aims.rs::a_new_parent_without_a_house_wants_one_for_the_household`. Test `aims.rs::a_warm_parent_keeps_a_small_child_safe_and_the_want_ends_when_they_grow`. Done when: both fire on seeds 1-4 by day 200 in the census.

### OST-333 · A person who wants something never spends their free hours going after it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

- Pillar: inner life. - In The Sims, a free person drifts toward actions that answer their current wants. That is most of what makes two people in the same room behave differently. - RimWorld has no wants, but its joy-kind tolerance makes people vary their recreation. - Without pursuit, the aims of OST-324 would be labels on an inspect panel, and the watcher would see nobody act on them. Tracking issue: [#509](https://github.com/danhicks96/ostrog-public-ci/issues/509).

**Depends on:** OST-324, OST-324, OST-339

**Acceptance:** Scenario tests, in `crates/hf-sim/tests/aims_pursuit.rs`: `one_who_wants_a_bed_takes_the_bed_order_over_a_field_order`. `a_maker_who_wants_fine_work_takes_their_crafts_order_first`. `wanting_someone_seeks_their_company_but_not_while_hungry`, which pins D56. `getting_even_never_tends_the_other_first_when_another_healer_is_free`. `pursuit_is_the_same_at_1_and_6_threads`. Probe over seeds 1-8 × three deities, 200 days: The spread in loitering share across long-lived colonists rises from 6.7 points to ≥ 15. Among people with a want, ≥ 25% of their non-sleep, non-eat hours go to goals the want lifts. The `normal_person` census shows no rise in leisure hours while unsecured. Someone wanting a bed spends spare hours on it. Nobody courts while starving.

### OST-334 · Everyone's day looks the same and nothing measures it per person: add day-spread keys to the alive report

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1066](https://github.com/danhicks96/ostrog-public-ci/pull/1066)

OST-333's target (a spread ≥ 15 points) needs an in-tree, repeatable number. Tracking issue: [#510](https://github.com/danhicks96/ostrog-public-ci/issues/510).

**Acceptance:** Test `crates/hf-sim/tests/aims_pursuit.rs::day_spread_counts_hours_by_activity`: a helper counts a scripted two-person day correctly. `ostrog soak --opening --alive --seed 5 --days 600` reproduces a loitering spread within ±2 points of the audit's 6.7 on seed 5. Done when: the keys print in the alive report and agree with the audit.

### OST-335 · How far along a want is cannot be read: add a pure progress function per want kind

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1068](https://github.com/danhicks96/ostrog-public-ci/pull/1068)

Both pursuit (OST-333) and outcomes (OST-339) need one honest, testable reading of "how close am I", taken from world state rather than stored guesses. Tracking issue: [#511](https://github.com/danhicks96/ostrog-public-ci/issues/511).

**Acceptance:** Unit tests in `crates/hf-sim/src/aims.rs`: `progress_of_own_bed_is_one_when_owned`; `progress_of_make_fine_tracks_best_quality`; `progress_of_win_is_one_when_paired`; `progress_is_pure_and_does_not_touch_rng`. Done when: every `AimKind` has a progress rule and a unit test.

### OST-336 · The Why? view of a choice never shows what the person themselves wants

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Landing the plumbing alone, at 1.0 for everyone, proves no digest moves. Each later slice (OST-337-a related item) then changes one arm. Tracking issue: [#512](https://github.com/danhicks96/ostrog-public-ci/issues/512).

**Acceptance:** Test `crates/hf-sim/tests/aims_pursuit.rs::aim_term_is_one_without_aims`. `crates/hf-sim/tests/why_lens.rs` shows an `aim` column. `tests/pipeline.rs` digests and `tests/threads.rs` are unchanged. Done when: the factor exists, shows in Why?, and nothing else changes.

### OST-337 · Someone who wants a bed of their own spends their spare hours like everyone else

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A want that changes nothing a person does is a label, not a want (OST-333). Tracking issue: [#513](https://github.com/danhicks96/ostrog-public-ci/issues/513).

**Depends on:** OST-336, OST-327

**Acceptance:** Test `crates/hf-sim/tests/aims_pursuit.rs::one_who_wants_a_bed_takes_the_bed_order_over_a_field_order`. Test `aims_pursuit.rs::a_hungry_bed_wanter_still_eats_first`. The alive report's day-spread keys (OST-334) show lifted-goal hours > 0. Done when: both tests pass and the digest change is logged.

### OST-338 · Nobody seeks out the one they are sweet on

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A watcher sees one person drift to another's side evening after evening, which is a story before any event fires. Tracking issue: [#514](https://github.com/danhicks96/ostrog-public-ci/issues/514).

**Depends on:** OST-336, OST-328

**Acceptance:** Test `crates/hf-sim/tests/aims_pursuit.rs::wanting_someone_seeks_their_company_but_not_while_hungry`. Test `aims_pursuit.rs::wanting_someone_sits_at_the_hearth_they_sit_at`. Done when: both pass, and `Talked` events between Win pairs rise ≥ 2× against matched non-Win pairs on seeds 1-4.

### OST-339 · Someone who gets what they wanted, or loses it, shows no feeling, and the feed never tells it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

- Pillars: inner life and story. - In The Sims, a fulfilled want gives a positive moodlet and aspiration progress. A realised fear gives a negative one. A lifetime aspiration completed is a marked moment. - RimWorld's story beats come from expectations dashed or met (a lover taken, a room finally impressive). - Here, aims from OST-324 pursued by OST-333 need an ending the watcher can read in the feed and the person's inspect panel: "Rossa finally has a bed of their own", "Mordric gave up on winning Coraelin". Tracking issue: [#515](https://github.com/danhicks96/ostrog-public-ci/issues/515).

**Depends on:** OST-324, OST-333, OST-324, OST-333, OST-347

**Acceptance:** Scenario tests, in `crates/hf-sim/tests/aims_outcomes.rs`: `a_bed_of_ones_own_built_ends_the_want_as_met_with_a_thought`. `the_one_wanted_pairing_with_another_thwarts_win_and_breeds_jealousy`. `making_up_lets_getting_even_go`. `a_want_with_no_progress_for_five_days_is_given_up`. `a_tired_stressed_person_forgets_more_wants_than_a_rested_one`, the earlier acceptance. Probe over seeds 1-8 × three deities, 600 days: Per 100 adult-days: Met 5-15, Thwarted + GivenUp 3-12, Forgot ≤ 3. ≥ 1 AspirationReached per seed. Feed lines from aims ≤ 5% of Notable lines, so they do not drown the feed. Check that someone feels the fulfillment or loss of what they worked for.

### OST-340 · A want never ends: the feed never says someone got what they wanted or gave up on it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

An ending is the story beat (OST-339). Tracking issue: [#516](https://github.com/danhicks96/ostrog-public-ci/issues/516).

**Depends on:** OST-327, OST-335

**Acceptance:** Test `crates/hf-sim/tests/aims_outcomes.rs::a_bed_of_ones_own_ends_the_want_as_met`. Test `aims_outcomes.rs::a_want_with_no_progress_for_five_days_is_given_up`. Done when: both pass, and `aims_census` reports outcomes.

### OST-341 · Someone who gets what they wanted, or has to give it up, feels nothing about it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Mood should move for reasons the watcher can name. Tracking issue: [#517](https://github.com/danhicks96/ostrog-public-ci/issues/517).

**Depends on:** OST-340

**Acceptance:** Test `crates/hf-sim/tests/aims_outcomes.rs::a_met_want_leaves_a_glad_thought_scaled_by_strength`. Test `aims_outcomes.rs::a_given_up_want_leaves_a_small_sour_one`. Done when: both pass.

### OST-342 · When what you wanted becomes impossible, nobody notices

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Thwarting is the sharpest story beat: "Coraelin paired with Rossin, whom Mordric had hoped to win". Tracking issue: [#518](https://github.com/danhicks96/ostrog-public-ci/issues/518).

**Depends on:** OST-340

**Acceptance:** Test `crates/hf-sim/tests/aims_outcomes.rs::the_one_wanted_pairing_with_another_thwarts_win`. Test `aims_outcomes.rs::a_kept_child_dying_thwarts_keep_safe`. Done when: both pass.

### OST-343 · An earlier item was closed, yet nobody ever forgets anything they meant to do

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Forgetting is a believable failure, and it is what the maintainer approved in that earlier item. Tracking issue: [#519](https://github.com/danhicks96/ostrog-public-ci/issues/519).

**Depends on:** OST-340, OST-325

**Acceptance:** Test `crates/hf-sim/tests/aims_outcomes.rs::a_tired_stressed_person_forgets_more_wants_than_a_rested_one`: two scenario people, 100 days, the tired one's forget count is greater. Done when: it passes, and the earlier item can be closed against this slice.

### OST-344 · Two who have made up are still set on getting even with each other

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Letting a grudge go is the counter-beat to getting even, and it ends the arc on record. Tracking issue: [#520](https://github.com/danhicks96/ostrog-public-ci/issues/520).

**Depends on:** OST-340, OST-328

**Acceptance:** Test `crates/hf-sim/tests/aims_outcomes.rs::making_up_lets_getting_even_go`. Done when: it passes.

### OST-345 · A family gets a house and only one of them is glad; a rival pairs off and nobody is jealous

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Ripples are what make an outcome a social event. Tracking issue: [#521](https://github.com/danhicks96/ostrog-public-ci/issues/521).

**Depends on:** OST-341, OST-342

**Acceptance:** Test `crates/hf-sim/tests/aims_outcomes.rs::the_one_wanted_pairing_with_another_breeds_jealousy_of_the_rival`. Test `aims_outcomes.rs::a_household_shares_the_gladness_of_a_house_built`. Test `aims_outcomes.rs::getting_even_leaves_the_other_a_grudge`. Done when: all three pass.

### OST-346 · Wants that came true or were dashed leave no memory, so the next want ignores them

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A rebuffed suitor should be less likely to try the same person again. A proud maker should try again sooner. Tracking issue: [#522](https://github.com/danhicks96/ostrog-public-ci/issues/522).

**Depends on:** OST-340, OST-342

**Acceptance:** Test `crates/hf-sim/tests/aims_outcomes.rs::a_rebuffed_suitor_tries_the_same_person_less`. Done when: it passes.

### OST-347 · Nobody comes to fear anything: people fish through the ice where neighbours drowned, a thousand times more

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

- Pillars: inner life and story. - In The Sims, fears are the counterpart to wants: a person may come to fear failing at work, dying, or being alone. A realised fear lowers mood, and the fear can later be overcome. - DF dwarves acquire lasting dislikes and are shaken by what they have seen. - RimWorld's traumas from witnessed deaths are thoughts with long durations. - A person who saw a neighbour go under the ice and keeps fishing there reads as a machine. Tracking issue: [#525](https://github.com/danhicks96/ostrog-public-ci/issues/525).

**Acceptance:** Scenario tests, in `crates/hf-sim/tests/fears.rs`: `seeing_a_neighbour_drown_through_the_ice_makes_ice_fishing_rarer`: the witness's share of ice-fishing orders taken falls ≥ 60% for 20 days. `a_fall_through_the_ice_that_is_survived_leaves_a_fear_of_ice`. `the_starving_still_fish_the_ice_and_say_they_were_afraid`, which pins rule 7. `five_safe_mornings_on_the_ice_halve_the_fear`. `a_dark_fear_keeps_one_out_of_an_unlit_gallery_unless_a_lamp_is_there`. Probe over seeds 1-8 × three deities, 600 days: Ice drownings per seed fall to ≤ half of today's (5/3/9/10 on seeds 5-8). The fishing food share falls by no more than 25%. At least 30% of adults alive at day 300 hold a fear. At least one OvercameFear per seed. Check that a witness avoids the ice where a neighbour fell through last night unless hunger leaves no choice.

### OST-348 · Nothing counts whether people go back to the ice where they saw someone drown

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1028](https://github.com/danhicks96/ostrog-public-ci/pull/1028)

OST-347's target (halve ice drownings without losing more than 25% of the fish) and a related item's (no second ice death within 10 days) need a repeatable number. It belongs in the alive report that every soak prints, not in a separate example. Tracking issue: [#523](https://github.com/danhicks96/ostrog-public-ci/issues/523).

**Acceptance:** Test `crates/hf-sim/tests/alive_scenarios.rs::a_witness_returning_to_the_ice_is_counted`, on a related item's shared `thin_ice` scene. Done when: the soak's alive lines on seeds 5-8 reproduce the drowning counts above ±1 and print the four keys.

### OST-349 · Nobody who goes through the ice ever climbs out: every fall is a drowning

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A near miss is the most natural source of fear, and a story beat in its own right ("Fou went through the ice and crawled out"). Tracking issue: [#524](https://github.com/danhicks96/ostrog-public-ci/issues/524).

**Depends on:** OST-348

**Acceptance:** Test `crates/hf-sim/tests/fishing.rs::a_fall_through_the_ice_can_be_survived_and_is_recorded`. Test `fishing.rs::ice_deaths_per_morning_stay_near_one_in_a_hundred` (10,000 seeded mornings, 0.7-1.3%). Done when: both pass and the digest change is logged.

### OST-350 · Watching a neighbour drown through the ice leaves no fear: form fear of ice from what was seen or survived

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1015](https://github.com/danhicks96/ostrog-public-ci/pull/1015)

This is the source the watcher can follow: someone saw it happen, and now won't go there. Tracking issue: [#104](https://github.com/danhicks96/ostrog-public-ci/issues/104).

**Acceptance:** Test `crates/hf-sim/tests/fears.rs::seeing_a_neighbour_drown_through_the_ice_leaves_a_fear_of_ice`. Test `fears.rs::a_sleeper_in_the_house_does_not_see_it`. Done when: both pass.

### OST-351 · People who are afraid of the ice still take every ice-fishing order

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1032](https://github.com/danhicks96/ostrog-public-ci/pull/1032)

This is where the watcher sees the fear: the ice gets left to those who did not see. Tracking issue: [#120](https://github.com/danhicks96/ostrog-public-ci/issues/120).

**Depends on:** OST-350

**Acceptance:** Test `crates/hf-sim/tests/fears.rs::seeing_a_neighbour_drown_through_the_ice_makes_ice_fishing_rarer`: the witness's share of ice orders falls ≥ 60% over 20 days. Test `fears.rs::the_starving_still_fish_the_ice_and_say_they_were_afraid`. Done when: both pass, and the alive report's `ice_witness_return` on seeds 5-8 shows the witnesses' ice mornings at least halved.

### OST-352 · Warnings pass between people but fears do not: fears told by the trusted, and taken up by children

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1046](https://github.com/danhicks96/ostrog-public-ci/pull/1046)

A parent's dread of the river shaping a child is how fears become family and culture. Tracking issue: [#123](https://github.com/danhicks96/ostrog-public-ci/issues/123).

**Depends on:** OST-350

**Acceptance:** Test `crates/hf-sim/tests/fears.rs::a_trusted_teller_passes_a_fear_and_a_stranger_does_not`. Test `fears.rs::a_child_takes_up_a_parents_fear_of_the_ice`. Done when: both pass.

### OST-378 · No food or thing on the ground is anyone's: add a keeper to items, set when stowed in a household's chest

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1061](https://github.com/danhicks96/ostrog-public-ci/pull/1061)

Hoarding and theft (OST-380, a related item) need "this is theirs" for a stack that is not in hand. Tracking issue: [#263](https://github.com/danhicks96/ostrog-public-ci/issues/263).

**Acceptance:** Test `crates/hf-sim/tests/sharing.rs::food_stowed_by_a_house_chest_is_kept_by_that_house`. Test `sharing.rs::kept_stacks_do_not_merge_with_the_store`. Done when: both pass.

### OST-379 · Food gifts now happen, but nobody has checked they reach someone who is starving

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1060](https://github.com/danhicks96/ostrog-public-ci/pull/1060)

It is the most ordinary kindness there is, and the one a watcher understands at a glance. Tracking issue: [#265](https://github.com/danhicks96/ostrog-public-ci/issues/265).

**Acceptance:** Test `crates/hf-sim/tests/sharing.rs::a_fed_parent_carries_a_meal_to_a_starving_child`. Test `sharing.rs::nobody_gives_food_across_a_feud_unless_kin`. Done when: both pass, and the a related item census shows ≥ 1 gift per 100 adult-days where a starving member stands beside carried food.

### OST-380 · When the store runs short, nobody puts a little by

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Hoarding is a believable private response to a short store, and it sets up OST-381 and a related item. Tracking issue: [#268](https://github.com/danhicks96/ostrog-public-ci/issues/268).

**Depends on:** OST-378

**Acceptance:** Test `crates/hf-sim/tests/sharing.rs::a_careful_householder_sets_food_aside_when_the_store_is_short`. Test `sharing.rs::a_warm_one_does_not`. Done when: both pass.

### OST-381 · Nobody notices food set aside at home while others go hungry, so a hoard sours no one's opinion

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A hoard is a story only when someone notices it. Tracking issue: [#270](https://github.com/danhicks96/ostrog-public-ci/issues/270).

**Depends on:** OST-380

**Acceptance:** Test `crates/hf-sim/tests/sharing.rs::a_hungry_neighbour_who_sees_food_set_aside_thinks_worse_of_them`. Done when: it passes.

### OST-383 · The dead's named clothes are set on the ground beside the heir, who then puts on someone else's

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Audit · **Public PR:** [#1023](https://github.com/danhicks96/ostrog-public-ci/pull/1023)

Wearing a dead partner's coat is a quiet, visible act of grief. Tracking issue: [#276](https://github.com/danhicks96/ostrog-public-ci/issues/276).

**Acceptance:** Test `crates/hf-sim/tests/legend.rs::a_partner_wears_the_dead_partners_named_clothes`. Done when: it passes.

### OST-384 · A thing someone was given or made finely themselves is no dearer than a store tool until used 70 times

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

Meaning, not wear, makes a thing dear. Tracking issue: [#278](https://github.com/danhicks96/ostrog-public-ci/issues/278).

**Acceptance:** Test `crates/hf-sim/tests/legend.rs::a_ring_given_at_a_pairing_is_cherished_at_once`. Test `legend.rs::ones_own_fine_work_is_cherished_when_taken_up`. Done when: both pass.

### OST-385 · A figure carved in a fey mood of a lost child goes into the store like any stock: the maker keeps it

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** danhicks96 · **Public PR:** [#1533](https://github.com/danhicks96/ostrog-public-ci/pull/1533)

The maker of a figure of their dead child keeping it by them is the most legible grief a watcher can see. Tracking issue: [#281](https://github.com/danhicks96/ostrog-public-ci/issues/281).

**Depends on:** OST-384

**Acceptance:** Test `crates/hf-sim/tests/masterworks.rs::a_fey_figure_of_a_lost_child_stays_with_its_maker`. Done when: it passes.

### OST-386 · Losing a dead partner's blade hurts exactly as much as losing any well-used tool

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

Grief is renewed when the last thing of the dead is lost, and the watcher should see it. Tracking issue: [#283](https://github.com/danhicks96/ostrog-public-ci/issues/283).

**Acceptance:** Test `crates/hf-sim/tests/legend.rs::an_heirloom_breaking_weighs_more_and_renews_grief`. Done when: it passes.

### OST-387 · A treasured thing dropped or left lying is never fetched back by its keeper

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1541](https://github.com/danhicks96/ostrog-public-ci/pull/1541)

Going back for something dear is a small act that says the thing is theirs. Tracking issue: [#286](https://github.com/danhicks96/ostrog-public-ci/issues/286).

**Acceptance:** Test `crates/hf-sim/tests/legend.rs::a_cherished_tool_set_down_is_fetched_back_by_its_keeper`. Test `legend.rs::haulers_leave_a_living_keepers_treasure_alone`. Done when: both pass.

### OST-430 · When a partner is exiled, the one left takes up their feud next morning and pairs again within days, unmoved

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and story. An exile should split a household: heartbreak, anger at whoever passed the sentence, a choice between following and staying, and longing afterwards. In RimWorld banishing a colonist gives their lover and family strong negative thoughts toward the colony; here the watcher sees a partner shrug. Tracking issue: [#95](https://github.com/danhicks96/ostrog-public-ci/issues/95).

**Acceptance:** All slices merged; on seeds 1-8 and all three deities: no partner left behind by an exile pairs again within 20 days; at least half of exiled people's partners and parents hold a grudge (opinion < 0 from a `Judged` bond) against the judge for 30+ days; at least one "followed into exile" per 10 exiles of a partnered person. Normal-person check: if your partner were sent away, you would be heartbroken and angry with whoever did it, and you might go too.

### OST-436 · Births trail joiners and few families reach three generations

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and living world. The Sims makes having a baby a want a sim acts on; in RimWorld and DF, family lines run through generations, and the dead are mourned by grandchildren. With few births, legacy, inheritance, feuds across generations (OST-443) and the "three generations" story have nowhere to live. Tracking issue: [#108](https://github.com/danhicks96/ostrog-public-ci/issues/108).

**Acceptance:** All slices merged; on seeds 1-8 and all three deities, 600 days: births at least equal to joiners per seed; at least 10 third-generation births per surviving seed; at least 60% of couples who stay paired 5+ years within fertile years have a child; population stays within the soak's memory budget. Normal-person check: a settled couple who want children have them, and you can see them make room for a child.

### OST-439 · Reputation is computed by a function nothing calls, and nobody measures what the valley thinks of anyone

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

A baseline is needed before standing is wired into choices, and dead code should not look like a feature (audit "dead code worth deleting or wiring"). Tracking issue: [#116](https://github.com/danhicks96/ostrog-public-ci/issues/116).

**Acceptance:** Test: the existing `crates/hf-sim/tests/social.rs::a_bad_name_travels_by_talk` still passes; add `reputation_census_reads_a_built_case` (three observers at +1, +1, -1 give +1/3). Done when the census prints the table for seeds 5-8 and it is pasted into a related item.

### OST-440 · Seeing someone tend the sick or start a fight leaves deference or an accusation, not a memory of who they are

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

A reputation is what people remember someone doing, good and bad. Tracking issue: [#118](https://github.com/danhicks96/ostrog-public-ci/issues/118).

**Depends on:** OST-439

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::a_tending_seen_is_remembered_as_regard`: B sees A tend C; B holds `Regard { of: A, deed: Tended }`; after 40 days its weight is half. Done when the test passes and the digest changes only by the stored records.

### OST-441 · Talk passes on how much someone is liked, but never what they did

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A name travels because of a story: "Halgar nursed my child through the fever". Tracking issue: [#122](https://github.com/danhicks96/ostrog-public-ci/issues/122).

**Depends on:** OST-440

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_good_deed_travels_by_talk`: B saw A tend C; B talks with D; D holds a heard `Tended` regard of A at most B's weight × trust. Done when the test passes.

### OST-442 · Nobody becomes known as generous or as a shirker, because sharing and idling are never noticed

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Reputation built only from fights and rites misses most of what a neighbour is like. Tracking issue: [#126](https://github.com/danhicks96/ostrog-public-ci/issues/126).

**Depends on:** OST-440, OST-457

**Acceptance:** Test `crates/hf-sim/tests/perceive.rs::seen_idling_while_others_work_becomes_regard` (name to match OST-457's test file): B sees A idle for 4 hours while the stores are short; B holds an `Idled` regard of A. Done when the test passes.

### OST-443 · Families pass down feuds and nothing else: no family friends, no grandparents, and kin never take sides

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Living world and story. Dwarf Fortress families keep grudges, friendships and loyalties across generations, and grandchildren mourn grandparents; RimWorld pawns hold opinions of a colonist who harmed their kin. A family that sides with its own and passes on its friends is what makes a lineage feel like a house rather than a list. Tracking issue: [#131](https://github.com/danhicks96/ostrog-public-ci/issues/131).

**Acceptance:** All slices merged; on seeds 1-8 and all three deities, 600 days: no feud ends "nobody left" while a holder is alive and away; at least half of those who come of age hold an inherited tie (positive or negative) to someone their parents felt strongly about; kin take sides in at least a third of quarrels between families. Normal-person check: you know your grandmother, you are wary of the family your father fought with, and you stand by your brother.

### OST-448 · Nobody who sees a neighbour go through the ice learns anything about that ice

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1019](https://github.com/danhicks96/ostrog-public-ci/pull/1019)

Seeing someone go through the ice is the oldest lesson there is. It is the first step from a death to a changed choice (OST-449). Tracking issue: [#155](https://github.com/danhicks96/ostrog-public-ci/issues/155).

**Acceptance:** Test: `crates/hf-sim/tests/fishing.rs::those_who_saw_the_ice_give_way_learn_it`. Three people stand beside a pond: one fishing, one watching in sight, one behind a wall within 8 tiles. After a forced fall through the ice, only the watcher holds a `Cold`/`Death` lesson at the water tile. Done when the test passes.

### OST-449 · Someone who watched the ice take a neighbour still fishes that same ice the next morning

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

This is where a lesson finally changes a choice that a watcher can see. Tracking issue: [#161](https://github.com/danhicks96/ostrog-public-ci/issues/161).

**Depends on:** OST-448

**Acceptance:** Test: `crates/hf-sim/tests/fishing.rs::a_witness_will_not_fish_the_ice_that_took_someone`. Two people, the same open `Fish` order on ice. One holds a `Cold`/`Death` lesson at 0.6 confidence. Their `learned` factor is at most 0.5, and the control's is 1.0. A cautious (0.9) and a bold (0.1) witness get different factors. Done when the test passes and, in the seed 1-8 soak, no community has a second ice death within 10 days of the first.

### OST-450 · A lesson keeps its confidence for ever unless the same thing happens again

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

People soften old frights unless the danger shows itself again. That also lets a community drift back to a pond that has cleared, which is a story in itself. Tracking issue: [#166](https://github.com/danhicks96/ostrog-public-ci/issues/166).

**Acceptance:** Test: `crates/hf-sim/tests/e16_phase1.rs::an_untested_lesson_fades`. A lesson at 0.6, untested for 20 days, is under 0.45. A lesson confirmed on day 10 is above that. Done when the test passes.

### OST-451 · Nobody has measured whether lessons stop repeat illness from foul water and deaths on the ice

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

- Too weak, and nothing changes. - Too strong, and communities stop fishing or drinking at all and starve or go thirsty. That would break rule 7 in the other direction. Tracking issue: [#231](https://github.com/danhicks96/ostrog-public-ci/issues/231).

**Depends on:** OST-449, OST-450

**Acceptance:** No new test. The numbers: `flux_foul_repeat / flux_foul` at most 20%; no second ice death within 10 days in the same community; thirst and starvation deaths within 10% of main. Done when the table and the decision log row are in the PR.

### OST-452 · A lesson dies with the one who learned it: nobody warns a neighbour about the ice or the foul pond

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

- Inner life and the living world. In Dwarf Fortress, knowledge and rumour move person to person and place to place, so what one person lived through reaches others changed. - Ostrog already does this for techniques, plants and deaths. It skips the one kind of knowledge that keeps people alive. - What a watcher should see: a survivor tells friends "don't go on the north pond", a rival tells it wrong, and someone heeds it or does not. Tracking issue: [#232](https://github.com/danhicks96/ostrog-public-ci/issues/232).

**Acceptance:** Soak, seeds 1-8 and all three deities: at least 50% of people in a community that had an ice death hold a lesson about that ice 10 days later (lived or told). The repeat-flux share (OST-451) is no worse. Talk counts stay within 5% of main (no extra talk is generated).

### OST-453 · Talk can pass on a technique or a bad plant, but never a lesson like "the ice on that pond kills"

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

This is the first channel by which one person's lesson reaches another. Tracking issue: [#169](https://github.com/danhicks96/ostrog-public-ci/issues/169).

**Depends on:** OST-448

**Acceptance:** Test: `crates/hf-sim/tests/social_learning.rs::a_lesson_is_told_and_kept_with_its_teller`. A holds a `Cold`/`Death` lesson at 0.7. B trusts A. After A and B talk (forced rng), B holds the lesson at most at 0.42, and B's `told` names A. A feuding pair passes nothing. Done when the test passes and `tools/enum_order.py` is green.

### OST-454 · A rival tells a lesson as truly as a friend does

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Rule 9 asks for this explicitly: "another person may share, withhold, distort or want someone else to fail". A misled person on the wrong pond is a story. Tracking issue: [#170](https://github.com/danhicks96/ostrog-public-ci/issues/170).

**Depends on:** OST-453

**Acceptance:** Test: `crates/hf-sim/tests/social_learning.rs::a_rival_tells_the_ice_lesson_wrong`. A teller at opinion −0.8 gives a lesson whose `at` is not the true tile. One at −0.4 gives nothing. A friend gives the true tile. Done when the test passes.

### OST-455 · A death told truly as "drowned" warns nobody, while the same death retold as "taken" makes the place feared

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

The truth should warn at least as well as the rumour. A drowning heard of is how most people in a village learn about the ice. Tracking issue: [#171](https://github.com/danhicks96/ostrog-public-ci/issues/171).

**Depends on:** OST-448

**Acceptance:** Test: `crates/hf-sim/tests/accounts.rs::a_told_drowning_teaches_the_ice`. B hears from A a true account of an ice death: B holds a `Cold`/`Death` lesson at the account's place, confidence 0.3 or less. A drifted "taken" account still gives the Hardship memory and no lesson. Done when the test passes.

### OST-456 · A neighbour who hauls for the store all winter and one who stands idle through a hunger are liked the same

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

- Inner life and the living world. - In RimWorld, many thoughts are about what a pawn witnessed, and opinions move with each interaction. In The Sims, people react to what others are visibly doing nearby. In Dwarf Fortress, what a person sees others do shapes their relationships and values. - Here, a neighbour who carries water for the store all winter and one who stands about through a hunger are liked the same. Kindness and idleness are invisible, so they can never become reputation, gratitude or resentment. Tracking issue: [#172](https://github.com/danhicks96/ostrog-public-ci/issues/172).

**Acceptance:** Soak, seeds 1-8 and all three deities: perceive's mean cost at 500 people rises by at most 5%; the worst tick stays under the 16 ms gate (DEC-2); per person-day, at least 3 seen acts are noted on average; the standard deviation of `social::reputation` across a community's adults is at least 0.15 (measure main first). Normal person: you think better of the neighbour who hauled water all winter, and you notice who sat out the hunger.

### OST-457 · People see where others are but never what they are doing

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** None

This is the channel itself. Everything else in OST-456 reads it. Tracking issue: [#173](https://github.com/danhicks96/ostrog-public-ci/issues/173).

**Acceptance:** Test: `crates/hf-sim/tests/look.rs::a_look_notes_someone_sleeping_rough`. A sees B asleep on the ground in daylight in sight: A's ring holds `(B, SleepingRough)` once after two looks the same day. C behind a wall does not. Test: `crates/hf-sim/tests/perceive_cost.rs::seen_acts_add_no_sight_lines`. `perception::sight_lines()` for one look is the same with and without a sleeper in view. Done when both pass, and `ostrog profile --agents 500 --provision --days 20` shows perceive's mean within +5% of main.

### OST-458 · Watching a neighbour idle through a hunger does not lower anyone's opinion of them, however hard the watcher works

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

This turns what is seen into how people regard each other: the start of gratitude, resentment and reputation. Tracking issue: [#174](https://github.com/danhicks96/ostrog-public-ci/issues/174).

**Depends on:** OST-457

**Acceptance:** Test: `crates/hf-sim/tests/relations.rs::the_industrious_think_less_of_someone_idle_through_a_hunger`. With the community unsecured, an industrious observer (0.9) who sees B idle loses more opinion of B than an easygoing one (0.1), who loses almost none. Seeing B haul for the store raises both. Done when the test passes.

### OST-459 · Watching a friend sleep on the ground or weep beside them stirs nothing in the onlooker

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

In RimWorld and The Sims, seeing someone you care for suffer is a felt moment. It is also what later moves a person to share a bed or food. That verb belongs to the inner-life cluster; this slice supplies the feeling it needs. Tracking issue: [#175](https://github.com/danhicks96/ostrog-public-ci/issues/175).

**Depends on:** OST-457

**Acceptance:** Test: `crates/hf-sim/tests/look.rs::seeing_a_friend_sleep_rough_weighs_on_them`. A friend (0.6) who sees B sleeping rough holds `SawFriendSuffer` about B. A stranger (0.0) does not. Done when the test passes and `tools/enum_order.py` is green.

### OST-460 · The Why? lens cannot show what a person saw others doing

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A watcher who clicks "Why does Odo dislike Rossin?" should be able to see "saw Rossin idle in the hunger, day 212". Tracking issue: [#176](https://github.com/danhicks96/ostrog-public-ci/issues/176).

**Depends on:** OST-457

**Acceptance:** Test: `crates/hf-sim/tests/why_lens.rs::the_lens_shows_what_they_saw_others_do`. The traced A sees B sleep rough, and the lens holds a "people" percept naming B. Done when the test passes and digests are equal with tracing on and off (the a related item rule).

### OST-461 · Nobody has measured what seen acts cost the game or how far they spread opinion between people

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The channel must pay for itself in watched behaviour and must not cost the tick budget back. Tracking issue: [#177](https://github.com/danhicks96/ostrog-public-ci/issues/177).

**Depends on:** OST-458, OST-441

**Acceptance:** Mean perceive cost within +5%, and the worst tick under 16 ms. Reputation standard deviation at least 0.15 (record main's value first). Done when the tables and the decision log row are in the PR.

### OST-462 · A scream next door enters nobody's mind: there is no pass that hears sounds

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1036](https://github.com/danhicks96/ostrog-public-ci/pull/1036)

This is the pass itself. Waking, going towards a cry and feelings (OST-463-OST-465) read what it writes. Tracking issue: [#178](https://github.com/danhicks96/ostrog-public-ci/issues/178).

**Acceptance:** Test: `crates/hf-sim/tests/senses.rs::a_scream_is_heard_through_one_wall_not_three`. With a scream at T: a human 8 tiles away behind one wall holds a `Noise` observation; one behind three walls does not; a Murrow (hearing 3) behind three walls does. Test: `crates/hf-sim/tests/perceive_cost.rs::hearing_pass_is_bounded`. For 20 sounds and 500 people, at most 20 × 500 distance checks and only the in-range ones trace walls. Done when both pass and digests at 1 and 8 threads match.

### OST-463 · After screams began waking sleepers, rest-related breaks moved by 42% and nobody has re-measured

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1048](https://github.com/danhicks96/ostrog-public-ci/pull/1048)

Rule 7: a scream in the night wakes the house. A watcher sees lights and figures stir: an unmissable beat. Tracking issue: [#180](https://github.com/danhicks96/ostrog-public-ci/issues/180).

**Depends on:** OST-462

**Acceptance:** Test: `crates/hf-sim/tests/night_sleep.rs::a_scream_wakes_the_light_sleeper_first`. With a scream 9 tiles away through one wall: a light sleeper wakes, a sound sleeper does not. At 4 tiles both wake. Done when the test passes and the seed 1-4 soak's rest-related breaks are within 10% of main.

### OST-464 · A parent who hears their child cry out does not go to them

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1048](https://github.com/danhicks96/ostrog-public-ci/pull/1048)

This is the most recognisable human reaction there is. Who goes toward a scream and who stays put shows personality and ties at a glance. Tracking issue: [#181](https://github.com/danhicks96/ostrog-public-ci/issues/181).

**Depends on:** OST-462

**Acceptance:** Test: `crates/hf-sim/tests/senses.rs::a_parent_goes_toward_a_childs_cry`. A child is wounded behind a wall 9 tiles from an awake parent. Within 100 ticks the parent's activity is `Going` toward the child's tile. An unrelated, low-warmth adult at the same distance does not go. Done when the test passes.

### OST-465 · A scream through the wall frightens nobody and singing at the hearth cheers nobody out of sight

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1049](https://github.com/danhicks96/ostrog-public-ci/pull/1049)

The Sims' environment-driven emotion: what you hear colours your mood. It also gives the feelings model (OST-459) a second input besides sight. Tracking issue: [#182](https://github.com/danhicks96/ostrog-public-ci/issues/182).

**Depends on:** OST-462

**Acceptance:** Test: `crates/hf-sim/tests/feelings.rs::singing_heard_lifts_the_listener`. A listener behind a wall 6 tiles from a `HearthTale` gains Joy; one 15 tiles away does not. Done when the test passes.

### OST-466 · A body left lying for a day sickens the people nearby, and none of them notices the smell

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1039](https://github.com/danhicks96/ostrog-public-ci/pull/1039)

In RimWorld, a rotting corpse nearby is a strong negative thought and a reason to haul it away. Here the danger is real but has no sign. Burying the dead sooner is also what a normal person does. Tracking issue: [#183](https://github.com/danhicks96/ostrog-public-ci/issues/183).

**Acceptance:** Test: `crates/hf-sim/tests/senses.rs::the_unburied_dead_are_smelled_and_found`. A body lies 4 tiles from a closed house holding one adult. Within one game-day (28,800 ticks) the adult has the `Stench` thought and the body's rite has begun. Done when the test passes and `tools/enum_order.py` is green.

### OST-467 · A hungry person beside a wall cannot smell the meal cooking on the other side

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** [#1039](https://github.com/danhicks96/ostrog-public-ci/pull/1039)

A small, legible behaviour: the hungry drift toward the smell of supper. Tracking issue: [#184](https://github.com/danhicks96/ostrog-public-ci/issues/184).

**Acceptance:** Test: `crates/hf-sim/tests/senses.rs::a_hungry_person_smells_the_cooking`. A meal lies 3 tiles away behind a wall. A hungry human knows it after one look; a fed human does not. Done when the test passes and `tests/perceive_cost.rs` still passes.

### OST-468 · Rain does not exist for a person: nobody gets wet, minds a storm, enjoys a shower or shelters from it

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

- Inner life and the living world. - In The Sims, the environment drives emotions: a downpour makes most people uncomfortable, while a few love it. In Dwarf Fortress, rain and weather are things a creature experiences, and some dwarves are noted as liking rain. - A watcher who sees rain should see people react: some run for a roof, some turn their faces up, and the soaked shiver by the fire afterwards. Today the rain falls on a colony that does not notice it. Tracking issue: [#185](https://github.com/danhicks96/ostrog-public-ci/issues/185).

**Acceptance:** Soak, seeds 1-8 and all three deities: in a rain hour, at least 30% of awake adults outdoors who mind the rain are under a roof within 1 game-hour, and those who like it are not; frostbite and freezing deaths within +20% of main after a related item; the thirst and leisure gates (an earlier design decision) are untouched. What a normal person does: gets in out of a cold rain, dries by the fire, grumbles about a soaking.

### OST-469 · People stand about in the rain until they are cold enough to need a fire

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

It is the visible half of OST-468: rain sends some people indoors and leaves others out. Personality shows in a single shower. Tracking issue: [#187](https://github.com/danhicks96/ostrog-public-ci/issues/187).

**Acceptance:** Test: `crates/hf-sim/tests/weather_events.rs::those_who_mind_the_rain_go_under_a_roof`. With steady rain, a house 10 tiles off and two idle adults: the rain-minder's activity is `Going` to the house within 300 ticks; the rain-lover stays out. Done when the test passes and the seed 1-4 soak's "normal person" census (`examples/normal_person.rs`) is unchanged.

### OST-470 · Nothing anyone knows ever grows stale: a berry bush seen last summer is trusted like one seen this morning

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Rooms (OR) · **Public PR:** None

- Living world and rule 8 ("each with source, confidence and age"). - In Dwarf Fortress, information about the world arrives, ages and can be out of date. Old rumours are treated as old. - A person here walks across the valley to a bush they saw in spring, finds nothing, and does it again tomorrow. A watcher reads that as a machine. Tracking issue: [#188](https://github.com/danhicks96/ostrog-public-ci/issues/188).

**Acceptance:** Soak, seeds 1-8 and all three deities: "nothing to gather" give-ups per person-day fall by at least 30% against main, with starvation deaths no higher. Old saves load.

### OST-472 · Being out in dangerous heat gives a "hot" thought but leaves no observation a lesson could grow from

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Drain (OD) · **Public PR:** [#1056](https://github.com/danhicks96/ostrog-public-ci/pull/1056)

`docs/design-minds-observation.md` section 7 lists "desert heat produces different shade, water, work and shelter responses" as an acceptance scenario. An observation is the first link in that chain. Tracking issue: [#190](https://github.com/danhicks96/ostrog-public-ci/issues/190).

**Acceptance:** Test: `crates/hf-sim/tests/hazards.rs::heat_is_noticed_as_heat`. A human outdoors at 38 °C holds a `Heat` observation after one game-hour. One indoors does not. Done when the test passes.

### OST-473 · Seeing a fire nearby is only a passing "saw fire" thought, never a problem the person is dealing with

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1367](https://github.com/danhicks96/ostrog-public-ci/pull/1367)

Fire is the second most common hazard after water. Making it a personal problem lets rule 9's chain (problem → reaction → outcome → lesson) run for a second hazard, and lets warnings about it travel through `beliefs.rs:25-63` and a related item. Tracking issue: [#191](https://github.com/danhicks96/ostrog-public-ci/issues/191).

**Acceptance:** Test: `crates/hf-sim/tests/hazards.rs::a_fire_nearby_is_a_personal_problem`. A person 4 tiles from a lit fire holds an open `Fire` problem and a `Fire` observation. One 10 tiles away does not. Done when the test passes.

**Verification:** Direct sightings landed at `aca5443a`. Sleep, blindness, walls, levels and multiple fires are covered. Learning remains OST-474 and selection of a response target is separate.

### OST-474 · Escaping a fire or being burned by it teaches nothing, while escaping water does

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** danhicks96 · **Public PR:** [#1536](https://github.com/danhicks96/ostrog-public-ci/pull/1536)

This closes the second hazard loop. Someone who fled a fire, or was burned beating it out, carries a lesson that later choices (OST-449's pattern) and tellings (OST-453) can use. Tracking issue: [#192](https://github.com/danhicks96/ostrog-public-ci/issues/192).

**Depends on:** OST-473

**Acceptance:** Test: `crates/hf-sim/tests/hazards.rs::getting_clear_of_a_fire_teaches_safety`. A person who flees a fire 3 tiles off holds a `Fire`/`Safety` lesson once 4 tiles clear. A person burned while beating flames holds `Fire`/`Harm`. Done when the test passes (and `tools/enum_order.py` is green if a variant was appended).

### OST-475 · A person who can barely walk still sets off on the long forage: let the lame choose work near home

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1415](https://github.com/danhicks96/ostrog-public-ci/pull/1415)

What would a normal person do here? Someone on a broken leg does not walk a long way for berries; they take the work that comes to them, or rest. Without this, a related item only makes the lame slow at the same choices. Tracking issue: [#195](https://github.com/danhicks96/ostrog-public-ci/issues/195).

**Acceptance:** New test `crates/hf-sim/tests/bodies.rs::a_lame_forager_takes_bench_work_instead`: a scenario community with a bench order at home and a ripe bush 30 tiles off; a person with moving 0.5 and hunger 0.7 takes the bench order, a whole person with the same needs takes the bush. Control: at hunger 0.3 (unsecured) the lame person still goes for food. Done when the test passes.

### OST-476 · Someone covered in small wounds is no shorter-tempered than someone with a single scratch

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#1633](https://github.com/danhicks96/ostrog-public-ci/pull/1633)

The "irritable" surface trait (`dispositions.rs:92-99`) is one of the few ways pain shows today; it should follow real pain. Tracking issue: [#196](https://github.com/danhicks96/ostrog-public-ci/issues/196).

**Acceptance:** New test `crates/hf-sim/tests/dispositions.rs::many_small_wounds_irritate_like_one_big_one`: a person with four 0.2 muscle cuts and a person with one 0.6 bone break both surface "irritable" at rest 1.0 and stress 0; a person with one 0.2 skin cut does not. Done when the test passes.

**Verification:** #1633 merged in train 7 (#1641, `217a612f`; D177). `dispositions.rs::many_small_wounds_irritate_like_one_big_one` passes on main.

### OST-477 · A shattered leg weighs on a person no more than a shallow cut, and for the same half a day

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OC) · **Public PR:** [#2160](https://github.com/danhicks96/ostrog-public-ci/pull/2160)

RimWorld's pain thought comes in bands (minor, serious, intense, mind-shattering) so that a bad injury visibly drags a pawn down; here a terrible wound weighs like a bruise, and the mood work of other clusters (a related item) gets no signal from the body. Tracking issue: [#197](https://github.com/danhicks96/ostrog-public-ci/issues/197).

**Acceptance:** New test `crates/hf-sim/tests/strain.rs::agony_weighs_more_than_a_graze`: a scenario person with a 0.8 bone break carries `Agony` after one strain pass, one with a 0.3 muscle cut carries `Hurt`, one with a treated and tended 0.3 cut carries none; the agony thought's weight is below -0.7. Done when the test passes and `tools/enum_order.py` passes.

**Verification:** No pull request of its own landed it: its branch pull request (#1590) was folded into train 76 (#2160, `11d8659f`), the pull request named above. `strain.rs::agony_weighs_more_than_a_graze` passed on the train's four required checks and on those of every train since, and `tools/enum_order.py` passed on the train before it was pushed. The issue (#197) is closed.

### OST-478 · Nobody comes to someone lying hurt in the field, even a partner, and one visit rules out another for a day

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#2161](https://github.com/danhicks96/ostrog-public-ci/pull/2161)

The point of a down state (a related item) is the response to it: a partner running to someone lying in the field. Without this the down simply wait. Tracking issue: [#198](https://github.com/danhicks96/ostrog-public-ci/issues/198).

**Acceptance:** New test `crates/hf-sim/tests/bodies.rs::kin_come_to_one_who_is_down`: a scenario person is `Down` 15 tiles from home; their partner, otherwise about to haul, chooses `Goal::Tend` for them within one decision; a stranger of another community does not. Done when the test passes.

**Verification:** No pull request of its own landed it: merged from its own branch in train 77 (#2161, `94f7e79c`), which is the pull request named above. `bodies.rs::kin_come_to_one_who_is_down` passed on the train's four required checks and on those of every train since. Nothing in play sets `Activity::Down` yet (that is #350, still open), so the response is reached only in staged scenes until then. The issue (#198) is closed.

### OST-479 · No limb is ever lost in a run, and a crooked or wooden leg changes nothing about how anyone is treated

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Living world and inner life. Dwarf Fortress keeps every lasting injury (a missing eye, nerve damage, a crutch) in the creature's description and in what it can do for the rest of its life; RimWorld adds a mood penalty for disfigurement and lost limbs and lets prosthetics matter. The audit's "injury is a timer, not a life change" is true in practice because lasting harm is almost absent and, when it comes, nobody responds to it. Tracking issue: [#199](https://github.com/danhicks96/ostrog-public-ci/issues/199).

**Acceptance:** All slices merged with their guards. In the 600-day soaks of seeds 1-8 (all deities): at least one lasting harm (lost limb, lost eye, scarred limb) per 150 wounds of 0.5 or worse; every person who carries one at day 600 has at least one recorded response (a thought, a lesson given, a meal brought, or deference). What would a normal person do here? A family looks after its maimed; the maimed person mourns what they lost and finds what they can still do.

### OST-480 · Losing a leg weighs on nobody's mind

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

RimWorld gives a lasting mood penalty for a lost limb or disfigurement, eased by time. A person who has just lost a leg and is cheerful the next morning reads as a machine. Tracking issue: [#200](https://github.com/danhicks96/ostrog-public-ci/issues/200).

**Acceptance:** New test `crates/hf-sim/tests/limbs.rs::a_lost_limb_is_mourned_and_a_made_one_is_welcome`: a scenario person whose rotten leg is taken carries `Maimed` for ten days and a Hardship memory naming the leg; when a carpenter makes them a leg they gain `Tended`. Done when the test passes and `tools/enum_order.py` passes.

### OST-481 · An eye lost to a raider defending the stores counts for nothing

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Status from scars is one of the oldest stories there is; it is how a watcher learns that the one-eyed hunter is respected and why. It also lets the same injury mean different things by its cause. Tracking issue: [#202](https://github.com/danhicks96/ostrog-public-ci/issues/202).

**Acceptance:** New test `crates/hf-sim/tests/justice.rs::an_eye_lost_to_a_raider_earns_deference`: in a scenario, one person loses an eye to a stranger's blow seen by three neighbours, another loses one in a valley brawl; the first gains deference from the three, the second none. Done when the test passes.

### OST-484 · Nobody on the map looks happy or unhappy: sprites carry no mood, and stress and thoughts are never drawn

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI · **Public PR:** Pending

Pillar: watcher (and inner life made visible). The Sims puts a plumbob over every Sim whose colour is the mood at a glance, and a thought bubble shows what is on their mind right now; RimWorld shows a mood bar in the colonist bar and a breakdown-risk colour, and a colonist about to snap is visibly different. Tracking issue: [#207](https://github.com/danhicks96/ostrog-public-ci/issues/207).

**Acceptance:** Each slice's named test passes (a related item-OST-489); a related item records the review. Overall, after a related item: shots at normal play zoom on seeds 5-8 during a crisis (seed 5 near run-day 200, the thin-place curse; seed 6 near run-day 100, the thirst night) show at least a quarter of people with low or miserable pips, and a calm-day shot shows mostly content pips; a viewer who has not clicked anyone can name who is grieving. Added frame cost under 0.3 ms at 500 people (a related item's method).

### OST-485 · The per-person row the client draws carries no mood at all

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1334](https://github.com/danhicks96/ostrog-public-ci/pull/1334)

Part of OST-484: every glance cue needs the mood in the row the renderer already reads each refresh. Tracking issue: [#209](https://github.com/danhicks96/ostrog-public-ci/issues/209).

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::agent_row_carries_mood_band` (built world: one person at mood -0.5, one content, one at stress = threshold - 0.05; assert field 25 = 1, 3, 5). Done when the GDScript suite in `tools/gd_test.gd` passes with the longer row.

### OST-486 · A person's strongest thought is never shown: not over their head and not in the inspect panel

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1438](https://github.com/danhicks96/ostrog-public-ci/pull/1438)

Part of OST-484: a thought bubble needs the strongest thought's kind in the row, not a label string in a click-only dictionary. Tracking issue: [#210](https://github.com/danhicks96/ostrog-public-ci/issues/210).

**Depends on:** OST-485

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::agent_row_carries_strongest_thought` (a person with GoodTalk +0.15 only gives 0; with LostSomeone -0.6 and GoodTalk gives LostSomeone + 1). Done when the field is documented beside `agents()` and the GD suite passes.

### OST-488 · From any distance the colony is a crowd of identical figures: nothing under them shows how they feel

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI History (OH) · **Public PR:** [#1441](https://github.com/danhicks96/ostrog-public-ci/pull/1441)

Part of OST-484. The Sims' plumbob reads at any zoom; a field of coloured marks answers "is anyone unhappy?" in one look. Tracking issue: [#213](https://github.com/danhicks96/ostrog-public-ci/issues/213).

**Depends on:** OST-485

**Acceptance:** Test `tools/gd_test.gd::test_mood_pip_colour_by_band` (rows with bands 0-5 give hidden, four colours and the pulse). Done when a shot at 1x shows the pips and the setting hides them.

### OST-489 · Nobody shows what is on their mind: no thought bubble ever appears over a head

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-484. The Sims' thought bubble says why a mood is what it is: a glance reads "Rossa is grieving", not just "Rossa is unhappy". Tracking issue: [#214](https://github.com/danhicks96/ostrog-public-ci/issues/214).

**Depends on:** OST-486

**Acceptance:** Test `tools/gd_test.gd::test_thought_bubble_priority_and_zoom` (no work + thought shows the bubble; work + thought shows the tool; below 1.75x shows nothing). Done when a `--shot` at 2x on a seeded scene with a grieving person shows the grief bubble.

### OST-490 · The colonist strip cannot show who is unhappy until its portraits take the mood colour

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of a related item. RimWorld's colonist bar tints and flags a colonist at risk of a break; The Sims' faces carry the mood. Tracking issue: [#215](https://github.com/danhicks96/ostrog-public-ci/issues/215).

**Depends on:** OST-485

**Acceptance:** Test `tools/gd_test.gd::test_colonist_bar_frame_takes_mood_band` (bands 1 and 4 give the two colours; flag bit 0 shows the break icon). Done when a shot after a related item at a crisis hour shows red frames.

### OST-491 · A soak passes with everyone at mood +1.00 and standing about half the waking day: nothing measures aliveness

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

All four pillars. RimWorld is tuned against a visible mood band (colonists sit between break thresholds and "content", rarely at the top), The Sims against a needs-and-emotion readout that changes several times a day, and Dwarf Fortress against personalities that visibly diverge. Ostrog has gates for every mechanism and none for whether the result reads as a life, so the audit's three cuts (pinned mood, interchangeable days, ties that never fade) went unseen through dozens of PASSing soaks. Tracking issue: [#216](https://github.com/danhicks96/ostrog-public-ci/issues/216).

**Acceptance:** Every slice below is merged; `ostrog soak --opening --seed 5 --days 600 --alive` prints all the keys in the table, and reproduces this table's seed 5 column within rounding where the probe was exact (M4, M5a, M7, M9). `docs/soak/` holds an alive table for seeds 1-8 on all three deities (OST-154), and other clusters' acceptance criteria cite the keys above. Cost: the soak with `--alive` stays within 3% of the soak without it in ms/tick mean.

### OST-492 · Two audits of the same build scored it differently because nothing written says what a top score means

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

All four pillars. The goal is "toward 10/10" against The Sims, RimWorld and Dwarf Fortress; without a written 10 every fix is judged by whoever reviews it, and a later audit cannot say whether the game moved. RimWorld's own design is tuned against explicit numbers (mood thresholds, storyteller curves); this rubric does the same for Ostrog's pillars. Tracking issue: [#218](https://github.com/danhicks96/ostrog-public-ci/issues/218).

**Depends on:** OST-491

**Acceptance:** All slices merged; the 2026-11-13 audit rescored with the rubric from the OST-154 baseline gives 3/4/5/3 or says per criterion why not. Done when a second person scoring the same baseline table gets the same pillar scores (the rubric leaves no criterion to taste).

### OST-493 · Add `tests/alive_lint.rs`: three 30-day openings, every key printed, first gates on time spent standing about

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#950](https://github.com/danhicks96/ostrog-public-ci/pull/950)

Inner life and watcher: the standing-about share is the number a related item will move; it needs a floor under it the day it improves. Tracking issue: [#220](https://github.com/danhicks96/ostrog-public-ci/issues/220).

**Verification.** The merged PR documents the negative control. [Post-merge verification](https://github.com/danhicks96/ostrog-public-ci/issues/220#issuecomment-7475073215) recorded 211.3, 218.0 and 210.3 CPU seconds for the three runs.

**Acceptance:** `crates/hf-sim/tests/alive_lint.rs::the_colony_is_not_mostly_standing_about` passes on main; with `Loiter`'s score tripled locally in `systems/decide.rs` (not committed) it fails naming `standing_share`. Done when both hold and each run's printed CPU time is under 4 minutes on the reference machine.

### OST-494 · Nothing stops repeated events, long quiet stretches and meal-only memories from creeping back after a fix

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

These are the keys the loop fixes and a related item's mood formula will move; once moved they need a floor. Tracking issue: [#222](https://github.com/danhicks96/ostrog-public-ci/issues/222).

**Depends on:** OST-493

**Acceptance:** `crates/hf-sim/tests/alive_lint.rs::no_loops_no_long_silences_no_meal_only_memory` passes on main; making `Suspected` fire every night for every pair locally (not committed) fails it on `repeat7`. Done when both hold.

### OST-495 · Only curiosity and sociability show in behaviour today, and nothing guards those two from being lost

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

The behaviour fixes (a related item) will reshape decision scores; the two places personality already shows must not be lost on the way. Tracking issue: [#224](https://github.com/danhicks96/ostrog-public-ci/issues/224).

**Depends on:** OST-493

**Acceptance:** `crates/hf-sim/tests/alive_lint.rs::personality_still_shows` passes on main; setting `wander_weight` to a constant 1.0 locally (not committed) fails it. Done when both hold.

### OST-496 · Curious people wander and sociable people talk, but six of eight dispositions change nothing a watcher sees

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Dwarf Fortress's personality facets and The Sims' traits each visibly change what a person spends time on; here the eight dispositions are drawn, inherited and named on the inspect panel, and only two of them change a day. The metric lets a related item show they made all eight matter. Tracking issue: [#225](https://github.com/danhicks96/ostrog-public-ci/issues/225).

**Depends on:** OST-491

**Acceptance:** All slices merged; the OST-154 baseline reports `traits_shown` for every seed and deity (today expected 2 of 8).

### OST-497 · Find out why the industrious work no more than the idle (r +0.12): too few orders, or a weight that cannot win

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI (OX) · **Public PR:** [#975](https://github.com/danhicks96/ostrog-public-ci/pull/975)

Inner life and the "people are the players" rule. If the cause is supply (the planner posts too little), no weight change will make industry show; if it is the score, a weight change will. The two lead to different issues. Tracking issue: [#226](https://github.com/danhicks96/ostrog-public-ci/issues/226).

**Acceptance:** Measured: the two shares for seeds 5 and 8, and the follow-up issue filed. Done when the development history entry exists.

### OST-498 · Each fix for lifeless behaviour would build its own bereavement or rain test scene, so nothing compares

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Measurement. If each inner-life fix writes its own bereavement scene, the scenes differ and the numbers do not compare. A shared builder plus OST-491's tally lets a related item state acceptance as "on `support::alive::bereaved`, `grief_drop_10d` >= 0.2". Tracking issue: [#227](https://github.com/danhicks96/ostrog-public-ci/issues/227).

**Depends on:** OST-491

**Acceptance:** All slices merged and used by at least one other cluster's slice.

### OST-499 · Add the shared "partner dies" scene and print today's grief curve on it

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Audit · **Public PR:** [#1016](https://github.com/danhicks96/ostrog-public-ci/pull/1016)

Inner life: a related item will claim "grief lasts"; they need the same scene and a printed before. Tracking issue: [#228](https://github.com/danhicks96/ostrog-public-ci/issues/228).

**Acceptance:** `crates/hf-sim/tests/alive_scenarios.rs::a_bereaved_partner_is_measured`: `bereaved(5101)`, `run_hours(.., 20 * 24, ..)`; asserts `grief_n == 1` and that `grief_drop_2d`, `grief_drop_10d`, `grief_days` are finite; prints them (with `--no-capture`) so the first grief fix records its baseline in its PR. Done when the test passes.

## Performance release

### OST-1502 · Let players choose the simulation worker count

**Priority:** High · **Milestone:** Performance release · **State:** Ready · **Developer:** None · **Public PR:** None

Add a machine-local Performance setting for simulation workers. Keep Auto at the existing policy until repeatable results support a change. Offer a validated manual override, show the active count and any change pending a full game restart, and keep this setting out of world saves.

**Acceptance:** Verify the setting in a real client across restart, including invalid and older preferences, and preserve the existing headless workflow. Compare fixed-tick runs across worker counts on small and busy colonies; equal ticks must produce equal world digests. Report single-world speed, separately from throughput across independent worlds.

**Released 19 December.** Needs a real game client on a machine with several cores to check the setting across restarts and with older preferences. The headless half (fixed-tick runs at several worker counts with equal world digests, and single-world speed reported apart from throughput across independent worlds) needs no client and can be taken as its own slice.

### OST-1503 · Keep the colony watchable when the window loses focus

**Priority:** High · **Milestone:** Performance release · **State:** Ready · **Developer:** None · **Public PR:** None

Balanced keeps the selected simulation rate as its target and reduces presentation work when visible but unfocused, then reduces it further when minimized. Full speed is an explicit opt-out from focus-based throttles. Reconcile the view against real current state on return without advancing overdue simulation ticks or moving the camera unexpectedly. Keep Catch Up backed by actual history; coordinate any new personal recap work with its current owner.

**Acceptance:** Test a foreground workload with the game live on a second screen, rapid refocus, and an external display input switch while the game stays on a laptop panel. Measure foreground responsiveness, graphics costs, and ticks per real second. At equal ticks the world digest must match, with autosaves and Catch Up intact. A followed person must remain recognizable through task, travel, and rest transitions without relying on labels.

**Released 19 December.** Needs a real game client with a second screen, an external display input switch while the game stays on a laptop panel, and a foreground workload on the same machine to measure.

### OST-1504 · Release excess scratch and cache memory after heavy work

**Priority:** High · **Milestone:** Performance release · **State:** Ready · **Developer:** None · **Public PR:** None

Bound and measure optional memory separately from the live world and retained history. Reuse modest allocations, release excessive scratch and evictable cache data after a burst or world replacement, and make optional memory the first candidate to trim under pressure. Do not discard save data or introduce repeated rebuild stalls.

**Acceptance:** Repeat comparable workloads, let them settle, and compare live or private memory against a measured bound. Test replacement of a busy world with a small world, and safe bounded pressure with no paging storm, dropped ticks or world digest differences. Record the measured baseline and name any retained memory that remains intentional.

## Future epic and planned ideas

The [deferred Ostrog epic and idea backlog](MAVERICK-BACKLOG.md) holds the next epic after the currently queued commitments, plus the parked candidate pool. None of those items are Ready to claim. Promote each scope deliberately after checking current code and claims; do not preempt queued work or duplicate an existing implementation.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.

**Released 19 December.** Needs a real game client on a machine where memory pressure can be applied and measured (live and private memory, paging) over comparable workloads.

## Issue intake and planning

These entries assign stable IDs and preserve issue acceptance. Adding an entry here is not a claim, a change in priority, or approval to start work. Check current ownership, prerequisites and open pull requests before moving an entry to Ready.

### OST-1548 · At ordinary zoom a settler, a much-used room and a woodland edge look generic, and nobody reacts to what happened there

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#733](https://github.com/danhicks96/ostrog-public-ci/issues/733). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/733) for its acceptance checks and prerequisites.

### OST-1549 · Sit down to eat: done when eating at a table is a real activity and room quality is readable

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#829](https://github.com/danhicks96/ostrog-public-ci/issues/829). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** sitting to eat at a table is a real activity with a rest/comfort effect, and room quality is readable.

### OST-1550 · Mood, honestly: done when a settled colony sits near +0.3 with a real unhappy tail in a crisis, on seeds 1–8

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#830](https://github.com/danhicks96/ostrog-public-ci/issues/830). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** the mood-term rework plus tuning so a settled colony sits near +0.3 with a real unhappy tail in a crisis, measured on seeds 1–8.

### OST-1551 · Wants that drive a day: done when wants are taken, pursued and closed, and the lone-trip dice roll is gone

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#831](https://github.com/danhicks96/ostrog-public-ci/issues/831). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** a single build order the backlog already encodes through dependencies — aims census (OST-326) → daily aims stage and first rule (OST-327) → want rules (OST-328, 331) → wiring wants into choice and the Why? lens (OST-333, 336) → closing wants as met/given up, with thoughts (OST-339–342) → retiring the lone-trip dice roll (OST-524).

### OST-1552 · Fear, lessons and the ice: done when witnessed danger teaches, fears can be faced, and the ice is no flat roll

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#832](https://github.com/danhicks96/ostrog-public-ci/issues/832). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** one spine — lessons form from witnessed events, fears form from lessons and hold people back, fears can be faced down, and the ice itself stops being a flat 1% roll.

### OST-1553 · Threats that fit the valley: done when each setting is tuned on seeds 1–8 and three deities and recorded

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#833](https://github.com/danhicks96/ostrog-public-ci/issues/833). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** uniform across the cluster — tune over seeds 1–8 and three deities and record the decision.

### OST-1554 · A life you can read: done when lives have chapters and pages, names link, and an ended valley stays ended

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#834](https://github.com/danhicks96/ostrog-public-ci/issues/834). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** one readable life — chapters, a page per colonist, names that link to people, and an ending that stays ended.

### OST-1555 · Hearing and smell: done when all with ears hear loud sounds and all with noses smell strong smells

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#835](https://github.com/danhicks96/ostrog-public-ci/issues/835). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** OST-838 is already Decided ("every kind with ears hears loud sounds and every kind with a nose smells strong smells; keen senses add range") and is the spine — implement that decision, then the ten sense items that hang off it.

### OST-1556 · Pastimes that fill a day: done when 'resting a moment' is split and children's days look like childhood

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#836](https://github.com/danhicks96/ostrog-public-ci/issues/836). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** the pastimes story's spine is the "resting a moment" split (OST-283, 285) plus the leisure gating rule (OST-320–322, no open issues on those two — check before starting); 16 of 19 are Waiting on dependencies, so this epic is ordered, not parallel. Children at play is a separate small story inside this epic, with its own acceptance: its census (OST-306 — measure whether children's days now look like childhood).

### OST-1557 · Idle, honestly drawn: done when every split activity has its own pose and intent and the census moves with it

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#837](https://github.com/danhicks96/ostrog-public-ci/issues/837). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** one client-side pass — the activity-to-pose map moves into the sim and gets counted (OST-887), each split activity gets its own intent, and the census moves with it (OST-858).

### OST-1558 · Captures and coming home: done when kin go after the taken, relief is felt and a returning captive is met

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#838](https://github.com/danhicks96/ostrog-public-ci/issues/838). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** the crisis census (OST-513 is the measurement spine, no open issue on it — check before starting) plus the rescue journey, the relief thought, and the reunion.

### OST-1559 · What happened since I looked: done when a watcher has a scroll-back log, a catch-up and a day summary

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#839](https://github.com/danhicks96/ostrog-public-ci/issues/839). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** a log to scroll back through, a way to ask what happened since last look, a day summary, and a headless measure of what a glance shows.

### OST-1560 · Nobody should know that: done when nobody acts on what they could not have seen or been told

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#840](https://github.com/danhicks96/ostrog-public-ci/issues/840). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** one system (sight and knowledge gating) and one rule — each of these is fixed when the actor could not have seen or been told.

### OST-1561 · Release epic, Windows workstream: production artwork, native checks and the Windows package

**Milestone:** Ship · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#872](https://github.com/danhicks96/ostrog-public-ci/issues/872). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/872) for its acceptance checks and prerequisites.

### OST-1562 · A 500-person colony misses its tick-time targets: about 6 ms mean against 2, and 11 to 13 ms at p99 against 10

**Milestone:** Ship · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#914](https://github.com/danhicks96/ostrog-public-ci/issues/914). Keep existing ownership and evidence on the tracking issue.

**Acceptance:**

- Keep the 500-person and 100-animal setup reproducible. Report actual active populations throughout, world size, executable/source pins, timing method, reference hardware, CPU placement and observed contention.
- Separate simulation phases and chronicle/system overhead enough to identify a measurable change if the reference run misses. Preserve determinism and behavior, and use matching before/after runs for any claimed improvement.
- Publish mean and p99 for the final candidate and compare with the written targets. Keep the 600-day RSS evidence and rendering target separate. Do not waive the timing target on the basis of these shared-host results.

### OST-1563 · The Linux portable launcher will not start on Ubuntu 22.04 because it needs a newer glibc than that release has

**Milestone:** Ship · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#916](https://github.com/danhicks96/ostrog-public-ci/issues/916). Keep existing ownership and evidence on the tracking issue.

**Acceptance:**

- Establish and document a Linux x86-64 userspace baseline for the final app and portable packages.
- Prefer building the launcher and native bridge against a reproducible older userspace so the portable path can run wherever that baseline is supported. A controlled Ubuntu 22.04 rebuild is being tried. Do not copy host glibc into the package or bypass ELF loader checks.
- Verify both package layouts in a clean baseline userspace, including portable start, save, reload, and required-library version checks. If choosing a newer baseline, state it explicitly in the download and install notes.

### OST-1564 · The first view of a 500-person crowd freezes for 18 to 41 seconds while its colour variants are made

**Milestone:** Ship · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#932](https://github.com/danhicks96/ostrog-public-ci/issues/932). Keep existing ownership and evidence on the tracking issue.

**Acceptance:**

- Remove the per-pixel GDScript work on cold sprite variants without changing the sheet, palette, transparency, mipmaps or cache behavior.
- Compare exact bytes with the original transformation on synthetic pixels and actual body, clothing and hair sheets.
- Re-run the same camera, save and cold-cache workload and report the before/after time and cache counts. Keep real-GPU D53 and exact release-package checks separate.

### OST-1565 · After relief landed, the share of very happy people rose on two of four seeds

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#984](https://github.com/danhicks96/ostrog-public-ci/issues/984). Keep existing ownership and evidence on the tracking issue.

**Acceptance:**

- a measurement that shows `mood_hi` unchanged or lower on each of seeds 1–4 (state the method, and why it pairs better if it differs from the original), or
- the owner's decision to restate the criterion (for example as a pooled or tolerance-based measure), recorded in BACKLOG under OST-544.

### OST-1566 · After forage talk landed, "nothing to gather" came up more often per person-day on two of four seeds

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#985](https://github.com/danhicks96/ostrog-public-ci/issues/985). Keep existing ownership and evidence on the tracking issue.

**Acceptance:**

- a measurement showing neither measure worse on each of seeds 1–4 (state the method), or
- the owner's decision to restate the criterion, recorded in BACKLOG under OST-547.

### OST-1568 · Epic: Five senses, embodied reactions, and clues the watcher can read

**Milestone:** Ship · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1037](https://github.com/danhicks96/ostrog-public-ci/issues/1037). Keep existing ownership and evidence on the tracking issue.

**Acceptance:**

- Same-seed fixtures distinguish brief from persistent exposure and drying from no drying, and demonstrate that physical consequences can lag behind the original event.
- Contrast observers with and without line of sight or other relevant sensory access. Neither a settler nor normal inspection learns a hidden source simply because the simulation knows it.
- Run recorded and unrecorded controls; camera position and recording do not change outcomes. Bound processing and retained history. Validate the first cue in a real Godot run at normal viewing zoom, not only in headless tests.

### OST-1569 · A hurt arm, a bandage or a scorched coat is not shown as the same event on the map and in the portrait

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1090](https://github.com/danhicks96/ostrog-public-ci/issues/1090). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1090) for its acceptance checks and prerequisites.

### OST-1570 · Verify liquid spatters stay with the right surface and never imply an injury

**Milestone:** Ship · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1091](https://github.com/danhicks96/ostrog-public-ci/issues/1091). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1091) for its acceptance checks and prerequisites.

### OST-1573 · Integration plan: can a watcher follow one worker's life, and can the build be trusted

**Milestone:** Integrated acceptance · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1185](https://github.com/danhicks96/ostrog-public-ci/issues/1185). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1185) for its acceptance checks and prerequisites.

### OST-1574 · A settler switches a community wall order to a stone stock that nobody has ever seen

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1445](https://github.com/danhicks96/ostrog-public-ci/issues/1445). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1445) for its acceptance checks and prerequisites.

### OST-1575 · When a build order's material is switched, the work already done, its cooldowns and its failure record are lost

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1446](https://github.com/danhicks96/ostrog-public-ci/issues/1446). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1446) for its acceptance checks and prerequisites.

### OST-1576 · When an egg-layer's partner takes over the clutch, the records name the partner as the child's mother

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1448](https://github.com/danhicks96/ostrog-public-ci/issues/1448). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1448) for its acceptance checks and prerequisites.

### OST-1577 · Caravan rations are never eaten on a normal journey and come home whole; traveller hunger is flat whatever the trip length

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1451](https://github.com/danhicks96/ostrog-public-ci/issues/1451). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1451) for its acceptance checks and prerequisites.

### OST-1578 · Trade goods arrive at the destination the tick the carrier sets out; the carrier's walk moves nothing

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1452](https://github.com/danhicks96/ostrog-public-ci/issues/1452). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1452) for its acceptance checks and prerequisites.

### OST-1579 · Winter siege hosts from fed towns arrive without rations and stay while starving

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1599](https://github.com/danhicks96/ostrog-public-ci/issues/1599). Keep existing ownership and evidence on the tracking issue.

**Acceptance:**

- Add a staged fed-town winter host and a famine-origin control. A fed origin can supply the expedition at an accounted cost; a famine origin cannot create food it does not have.
- A host that exhausts reachable food can withdraw for a recorded hunger reason without waiting for starvation deaths. Keep the summer forage control working and rerun the normal-start seed on current main.
- Keep loot-unit and home-site credit accounting outside this issue. This does not prescribe a ration size or a retreat threshold.

### OST-1580 · Cave crocodiles ignore their attack cooldown and can strike through solid rock

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1919](https://github.com/danhicks96/ostrog-public-ci/pull/1919)

Tracking issue: [#1602](https://github.com/danhicks96/ostrog-public-ci/issues/1602). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A reachable person beside water can be struck once on the first eligible visit, not again inside the cooldown. A preset cooldown suppresses the first hit. A sealed granite wall blocks the attack while the open control still fires. Keep existing range, level, target and water controls intact. Do not change other predator behavior as part of this fix.

**Verification:** No pull request of its own: merged from its own branch in train 33 (#1919, `cf20bce5`), which is the pull request named above. `cave_croc_rest.rs::it_does_not_strike_again_within_its_rest`, `cave_croc_rest.rs::it_strikes_again_once_its_rest_is_over` passed on the train's four required checks and on those of every train since. The issue (#1602) is closed.

### OST-1581 · An unwelcome siege host can drain defenders’ stored water as an ordinary drink

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1603](https://github.com/danhicks96/ostrog-public-ci/issues/1603). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1603) for its acceptance checks and prerequisites.

### OST-1582 · Kept goats breed through sealed walls and spawn all kids on the first goat

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1919](https://github.com/danhicks96/ostrog-public-ci/pull/1919)

Tracking issue: [#1604](https://github.com/danhicks96/ostrog-public-ci/issues/1604). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1604) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 33 (#1919, `cf20bce5`), which is the pull request named above. `kept_kid_needs_a_pair.rs::two_goats_with_no_way_between_them_have_no_kid`, `kept_kid_needs_a_pair.rs::two_goats_that_can_meet_still_have_kids` passed on the train's four required checks and on those of every train since. The issue (#1604) is closed.

### OST-1583 · Kept goats also breed as wild animals, producing unkept kids and filling the wild breeding limit

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1605](https://github.com/danhicks96/ostrog-public-ci/issues/1605). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1605) for its acceptance checks and prerequisites.

### OST-1584 · Lighting a fire throws people, bodies and goods through a sealed wall to open ground outside

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1919](https://github.com/danhicks96/ostrog-public-ci/pull/1919)

Tracking issue: [#1606](https://github.com/danhicks96/ostrog-public-ci/issues/1606). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1606) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 33 (#1919, `cf20bce5`), which is the pull request named above. `fire_in_a_sealed_cell.rs::a_sealed_cell_keeps_everyone_and_everything_in_it_when_the_fire_starts`, `fire_in_a_sealed_cell.rs::a_cell_with_a_door_still_steps_them_out_of_it` passed on the train's four required checks and on those of every train since. The issue (#1606) is closed.

### OST-1585 · Livestock and wildlife take no fire damage while standing on burning tiles

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1913](https://github.com/danhicks96/ostrog-public-ci/pull/1913)

Tracking issue: [#1607](https://github.com/danhicks96/ostrog-public-ci/issues/1607). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1607) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 29 (#1913, `a5918e8a`), which is the pull request named above. `animals_burn.rs::beasts_standing_in_fire_are_burned`, `animals_burn.rs::the_same_beasts_on_a_tile_with_no_fire_take_nothing` passed on the train's four required checks and on those of every train since. The issue (#1607) is closed.

### OST-1586 · Kept animals ignore extreme cold, so shelter provides no thermal protection

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1608](https://github.com/danhicks96/ostrog-public-ci/issues/1608). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1608) for its acceptance checks and prerequisites.

### OST-1587 · Kept animals and wildlife get no early escape from rising floods

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1609](https://github.com/danhicks96/ostrog-public-ci/issues/1609). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1609) for its acceptance checks and prerequisites.

### OST-1588 · Off-map barter hands over a unit of goods for next to nothing, but only when the settlements are paired one way round

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1610](https://github.com/danhicks96/ostrog-public-ci/issues/1610). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1610) for its acceptance checks and prerequisites.

### OST-1589 · Finishing a sow order turns sand, peat, stone, or ore into ordinary soil

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1900](https://github.com/danhicks96/ostrog-public-ci/pull/1900)

Tracking issue: [#1611](https://github.com/danhicks96/ostrog-public-ci/issues/1611). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1611) for its acceptance checks and prerequisites.

**Verification:** #1900 merged in train 29 (#1913, `a5918e8a`). `sow_ground.rs::workable_ground_keeps_what_it_is_when_it_is_sown`, `sow_ground.rs::bare_rock_and_ore_are_not_sown_and_stay_as_they_are` passed on the train's four required checks and on those of every train since. The issue (#1611) is closed.

### OST-1590 · A queued fishing order can produce a catch after its water disappears

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1612](https://github.com/danhicks96/ostrog-public-ci/issues/1612). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1612) for its acceptance checks and prerequisites.

### OST-1591 · Siege rout credits defenders for losses caused by thirst

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1913](https://github.com/danhicks96/ostrog-public-ci/pull/1913)

Tracking issue: [#1613](https://github.com/danhicks96/ostrog-public-ci/issues/1613). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A staged host losing half its members exclusively to thirst can retreat without claiming the defenders fought it off or incrementing combat-victory credit. A genuine combat rout still records that cause and keeps its credit. Add a mixed/unknown-loss control with wording that does not invent a cause; report the recorded cause separately from the count. Preventing thirst deaths is desirable but does not substitute for fixing the ending and credit when noncombat losses occur.

**Verification:** No pull request of its own: merged from its own branch in train 29 (#1913, `a5918e8a`), which is the pull request named above. `band_losses.rs::a_host_that_dies_of_thirst_retreats_and_the_valley_is_not_credited`, `band_losses.rs::a_host_that_is_cut_down_by_the_valley_is_still_a_rout_with_its_credit` passed on the train's four required checks and on those of every train since. The issue (#1613) is closed.

### OST-1592 · Water from an aquifer strike stops after a few tiles and never reaches the rest of a connected dry tunnel

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1614](https://github.com/danhicks96/ostrog-public-ci/issues/1614). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1614) for its acceptance checks and prerequisites.

### OST-1593 · The initial aquifer strike floods sealed chambers through solid rock

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1615](https://github.com/danhicks96/ostrog-public-ci/issues/1615). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1615) for its acceptance checks and prerequisites.

### OST-1594 · Fishing in a cave pool depletes an isolated surface lake above it

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1616](https://github.com/danhicks96/ostrog-public-ci/issues/1616). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1616) for its acceptance checks and prerequisites.

### OST-1595 · A distant settlement’s palisade makes an unwalled settlement’s siege end with “the wall held”

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1919](https://github.com/danhicks96/ostrog-public-ci/pull/1919)

Tracking issue: [#1617](https://github.com/danhicks96/ostrog-public-ci/issues/1617). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1617) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 33 (#1919, `cf20bce5`), which is the pull request named above. `siege_ends_on_own_wall.rs::a_distant_neighbours_wall_is_no_wall_for_the_settlement_besieged`, `siege_ends_on_own_wall.rs::the_settlements_own_wall_still_lifts_the_siege` passed on the train's four required checks and on those of every train since. The issue (#1617) is closed.

### OST-1596 · An unreachable cliff pond prevents the settlement from ordering fishing at a reachable pond

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1618](https://github.com/danhicks96/ostrog-public-ci/issues/1618). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1618) for its acceptance checks and prerequisites.

### OST-1597 · The Chronicle blames a fever on hunger in another settlement, and a fall on a fire far away

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1919](https://github.com/danhicks96/ostrog-public-ci/pull/1919)

Tracking issue: [#1619](https://github.com/danhicks96/ostrog-public-ci/issues/1619). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1619) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 33 (#1919, `cf20bce5`), which is the pull request named above. `arc_cause_places.rs::hunger_in_one_settlement_does_not_explain_a_fever_in_another`, `arc_cause_places.rs::hunger_and_fever_in_one_settlement_still_name_the_cause` passed on the train's four required checks and on those of every train since. The issue (#1619) is closed.

### OST-1598 · A neighboring settlement’s carvings can block a village that has never carved anything

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1919](https://github.com/danhicks96/ostrog-public-ci/pull/1919)

Tracking issue: [#1620](https://github.com/danhicks96/ostrog-public-ci/issues/1620). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1620) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 33 (#1919, `cf20bce5`), which is the pull request named above. `carve_quota_own.rs::three_old_carvings_of_a_neighbour_do_not_use_up_the_quota`, `carve_quota_own.rs::three_old_carvings_of_their_own_still_use_up_the_quota` passed on the train's four required checks and on those of every train since. The issue (#1620) is closed.

### OST-1599 · An irrigation ditch keeps watering crops after its source stream dries

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1915](https://github.com/danhicks96/ostrog-public-ci/pull/1915)

Tracking issue: [#1622](https://github.com/danhicks96/ostrog-public-ci/issues/1622). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1622) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 31 (#1915, `f899cdae`), which is the pull request named above. `ditch_source_dry.rs::a_ditch_waters_nothing_once_its_stream_has_run_dry`, `ditch_source_dry.rs::a_ditch_waters_again_when_its_stream_runs_again_without_a_new_cut` passed on the train's four required checks and on those of every train since. The issue (#1622) is closed.

### OST-1600 · A nearby saltwater shore suppresses the freshwater well proposal

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1913](https://github.com/danhicks96/ostrog-public-ci/pull/1913)

Tracking issue: [#1623](https://github.com/danhicks96/ostrog-public-ci/issues/1623). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1623) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 29 (#1913, `a5918e8a`), which is the pull request named above. `well_salt_shore.rs::salt_water_a_short_walk_off_does_not`, `well_salt_shore.rs::fresh_water_a_short_walk_off_suppresses_it` passed on the train's four required checks and on those of every train since. The issue (#1623) is closed.

### OST-1601 · Immature hazel retains harvestable nuts out of season while mature hazel sheds them

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1624](https://github.com/danhicks96/ostrog-public-ci/issues/1624). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1624) for its acceptance checks and prerequisites.

### OST-1602 · Snow accumulates on a roof beneath a finished upper floor and collapses it indoors

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1945](https://github.com/danhicks96/ostrog-public-ci/pull/1945)

Tracking issue: [#1625](https://github.com/danhicks96/ostrog-public-ci/issues/1625). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1625) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 34 (#1945, `f4e414a5`), which is the pull request named above. `roof_under_a_floor.rs::a_roof_under_a_finished_floor_takes_no_snow_and_does_not_fall`, `roof_under_a_floor.rs::a_roof_with_nothing_over_it_still_gives_way_under_the_same_snow` passed on the train's four required checks and on those of every train since. The issue (#1625) is closed.

### OST-1603 · A cold settler can ignore usable hearths when the nearest hearth is blocked or unlit

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1890](https://github.com/danhicks96/ostrog-public-ci/pull/1890)

Tracking issue: [#1627](https://github.com/danhicks96/ostrog-public-ci/issues/1627). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1627) for its acceptance checks and prerequisites.

**Verification:** #1890 merged in train 26 (#1891, `1b1f8664`). `warm_choice.rs::an_unlit_near_hearth_gives_way_to_a_farther_lit_one`, `warm_choice.rs::a_hearth_walled_in_on_every_side_gives_way_to_a_farther_clear_one` passed on the train's four required checks and on those of every train since. The issue (#1627) is closed.

### OST-1604 · A fully rewarmed settler dies at the first zero-warmth check after going back out with an old frostbite wound

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1892](https://github.com/danhicks96/ostrog-public-ci/pull/1892)

Tracking issue: [#1628](https://github.com/danhicks96/ostrog-public-ci/issues/1628). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1628) for its acceptance checks and prerequisites.

**Verification:** #1892 merged in train 27 (#1895, `ab824a18`). `freezing_clock.rs::a_person_who_warmed_through_is_not_killed_by_the_old_wound_the_moment_they_are_cold` passed on the train's four required checks and on those of every train since. The issue (#1628) is closed.

### OST-1605 · Rain after a roof loss bypasses containers’ food protection

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1630](https://github.com/danhicks96/ostrog-public-ci/issues/1630). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1630) for its acceptance checks and prerequisites.

### OST-1606 · Surface rain speeds food spoilage inside a sheltered cavern and while carried underground

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1945](https://github.com/danhicks96/ostrog-public-ci/pull/1945)

Tracking issue: [#1631](https://github.com/danhicks96/ostrog-public-ci/issues/1631). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1631) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 34 (#1945, `f4e414a5`), which is the pull request named above. `rain_under_rock.rs::food_under_a_tall_cavern_ceiling_rots_the_same_in_rain_as_dry`, `rain_under_rock.rs::food_carried_on_the_surface_still_takes_the_rain` passed on the train's four required checks and on those of every train since. The issue (#1631) is closed.

### OST-1607 · A weathered ruin is recorded as burned and teaches nearby settlers a false fire lesson

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1995](https://github.com/danhicks96/ostrog-public-ci/pull/1995)

Tracking issue: [#1632](https://github.com/danhicks96/ostrog-public-ci/issues/1632). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1632) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 43 (#1995, `e0ca0dfa`), which is the pull request named above. `weathering_is_not_fire.rs::a_wall_that_falls_with_the_weather_is_recorded_as_weathering_not_a_fire`, `weathering_is_not_fire.rs::watching_a_wall_weather_away_teaches_no_fear_of_fire`, `weathering_is_not_fire.rs::a_real_burning_is_still_told_as_one` passed on the train's four required checks and on those of every train since. The issue (#1632) is closed.

### OST-1608 · A defensive wolf kill draws divine punishment, but a person killed by a known attacker who bled out does not

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1634](https://github.com/danhicks96/ostrog-public-ci/issues/1634). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1634) for its acceptance checks and prerequisites.

### OST-1609 · Surface rain speeds burnout and stops fire spread in a sealed underground room

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1635](https://github.com/danhicks96/ostrog-public-ci/issues/1635). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1635) for its acceptance checks and prerequisites.

### OST-1610 · Depth alone doubles miner thirst in mild weather while the heat model treats them as sheltered

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1638](https://github.com/danhicks96/ostrog-public-ci/issues/1638). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1638) for its acceptance checks and prerequisites.

### OST-1611 · Burial treats a body reachable by stairs as absent if mourners start on another level

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1971](https://github.com/danhicks96/ostrog-public-ci/pull/1971)

Tracking issue: [#1640](https://github.com/danhicks96/ostrog-public-ci/issues/1640). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1640) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 37 (#1971, `b0394b93`), which is the pull request named above. `rite_across_levels.rs::a_body_down_a_flight_is_gone_to_and_laid_to_rest_in_presence`, `rite_across_levels.rs::nobody_gives_the_rite_before_they_have_come_down_to_the_body` passed on the train's four required checks and on those of every train since. The issue (#1640) is closed.

### OST-1612 · A palisade counts as closed even where a walkable shallow-water ford lets people in

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1642](https://github.com/danhicks96/ostrog-public-ci/issues/1642). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1642) for its acceptance checks and prerequisites.

### OST-1613 · A denned bear can be picked for a store raid and take food without emerging

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1915](https://github.com/danhicks96/ostrog-public-ci/pull/1915)

Tracking issue: [#1643](https://github.com/danhicks96/ostrog-public-ci/issues/1643). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1643) for its acceptance checks and prerequisites.

**Verification:** No pull request of its own: merged from its own branch in train 31 (#1915, `f899cdae`), which is the pull request named above. `denned_bear.rs::a_denned_bear_is_never_drawn_to_the_stores`, `denned_bear.rs::an_awake_bear_is_drawn_and_eats_as_before` passed on the train's four required checks and on those of every train since. The issue (#1643) is closed.

### OST-1614 · A settler walled in behind stone 'sights' the White Hart, and real sightings then stop for ten days

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1644](https://github.com/danhicks96/ostrog-public-ci/issues/1644). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A settler who cannot see the White Hart should not receive a visual discovery, its exact position, or the cooldown for a real sighting.

### OST-1615 · A leatherworker finishes the piece after the workbench has burned down

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1918](https://github.com/danhicks96/ostrog-public-ci/pull/1918)

Tracking issue: [#1645](https://github.com/danhicks96/ostrog-public-ci/issues/1645). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Station-dependent work should stop when the required bench is destroyed. A missing bench cannot produce a finished item or credit the work as complete.

**Verification:** No pull request of its own: merged from its own branch in train 32 (#1918, `c05ed404`), which is the pull request named above. `station_gone_mid_craft.rs::a_station_burned_on_the_last_tick_finishes_nothing`, `station_gone_mid_craft.rs::a_standing_station_finishes_the_poultice` passed on the train's four required checks and on those of every train since. The issue (#1645) is closed.

### OST-1616 · An artisan in a fey mood picks a walled-off bench over a usable one, and the mood runs out unused

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1646](https://github.com/danhicks96/ostrog-public-ci/issues/1646). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A sealed-off workshop should not take precedence over a usable one for the same work. The work planner and the decision to commit a fey mood should agree that the artisan can reach the station.

### OST-1617 · A band's one return to its ancestral graves is recorded while its member sleeps walled in nearby

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1647](https://github.com/danhicks96/ostrog-public-ci/issues/1647). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** The one-time return-to-ancestral-site event should reflect an actual visit. A sleeping or sealed-away band member nearby does not constitute a visit, and the entry should not describe graves where none exist.

### OST-1618 · A follower walled in behind stone is counted as present at a faction's observance and gets the experience

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1648](https://github.com/danhicks96/ostrog-public-ci/issues/1648). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A follower sealed away from a faction’s observance should not count as having gathered there, receive the experience, or make the faction eligible to pass its observance prerequisite for splitting off.

### OST-1619 · An upstairs bedroom gives its sleeper nothing, while a roofless ground room still counts as a fine bedroom

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1649](https://github.com/danhicks96/ostrog-public-ci/issues/1649). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A completed upstairs bedroom should contribute the same room-quality signals as an equivalent ground bedroom; surviving furniture on an exposed footprint should not by itself count as a fine bedroom.

### OST-1620 · A sleeper keeps the benefits of a bed after the bed has burned away

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1650](https://github.com/danhicks96/ostrog-public-ci/issues/1650). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A destroyed bed cannot provide continuing bed-rest benefits. If the bed disappears before arrival, the agent cannot start sleeping in that bed; if it burns during sleep, the subsequent interval must not be counted as time in the bed.

### OST-1621 · A challenger wins the keeping, or uses up the challenge, while fast asleep

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1948](https://github.com/danhicks96/ostrog-public-ci/pull/1948)

Tracking issue: [#1651](https://github.com/danhicks96/ostrog-public-ci/issues/1651). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A challenger who is asleep should not personally initiate a contest that immediately changes leadership or spends the challenge cooldown. This does not require treating every supporter as physically present; community sentiment can remain distinct from the challenger’s action.

**Verification:** No pull request of its own: merged from its own branch in train 35 (#1948, `f2d335fe`), which is the pull request named above. `keeper_challenger_awake.rs::a_rival_fast_asleep_does_not_take_the_keeping_and_loses_no_day_of_the_challenge`, `keeper_challenger_awake.rs::an_awake_rival_who_would_win_takes_the_keeping` passed on the train's four required checks and on those of every train since. The issue (#1651) is closed.

### OST-1622 · Vermin bite a sleeper sealed behind stone and pass over one they could reach

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1652](https://github.com/danhicks96/ostrog-public-ci/issues/1652). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A sleeper with no route from the outbreak site should not be bitten or take the nightly bite that could have gone to a reachable sleeper. This does not decide what vermin can get through in an ordinary house.

### OST-1623 · A settler who cannot see is credited with spotting the crows, and the band's one warning is used up

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1948](https://github.com/danhicks96/ostrog-public-ci/pull/1948)

Tracking issue: [#1653](https://github.com/danhicks96/ostrog-public-ci/issues/1653). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A person with zero sight cannot be credited with seeing the crows or consume the warning for someone who can see them.

**Verification:** No pull request of its own: merged from its own branch in train 35 (#1948, `f2d335fe`), which is the pull request named above. `crows_need_sight.rs::a_person_who_cannot_see_does_not_spend_the_warning_for_one_who_can`, `crows_need_sight.rs::with_sight_the_first_listed_reads_the_crows` passed on the train's four required checks and on those of every train since. The issue (#1653) is closed.

### OST-1624 · A lamp sealed behind solid granite lights the gallery on the other side

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1996](https://github.com/danhicks96/ostrog-public-ci/pull/1996)

Tracking issue: [#1654](https://github.com/danhicks96/ostrog-public-ci/issues/1654). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A lamp fully sealed behind solid granite should not light the next gallery. Preserve open-gallery falloff and the existing level and fuel controls.

**Verification:** No pull request of its own: merged from its own branch in train 44 (#1996, `8f92d691`), which is the pull request named above. `sealed_lamp.rs::the_same_lamp_sealed_behind_granite_lights_nothing`, `sealed_lamp.rs::light_still_falls_off_with_distance_in_the_open_gallery`, `sealed_lamp.rs::an_unlit_lamp_lights_nothing_open_or_sealed` passed on the train's four required checks and on those of every train since. The issue (#1654) is closed.

### OST-1625 · A beast eats food stored behind intact granite while an open store stands untouched

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1898](https://github.com/danhicks96/ostrog-public-ci/pull/1898)

Tracking issue: [#1655](https://github.com/danhicks96/ostrog-public-ci/issues/1655). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A beast cannot eat food across an intact granite barrier. A fully unreachable store should not monopolize the incursion while a valid target stands open.

**Verification:** #1898 merged in train 28 (#1899, `1786f1bc`); its evidence tests merged in train 29 (#1913, `a5918e8a`). `store_access.rs::a_bear_at_the_open_stack_eats_it_and_leaves_what_is_behind_granite`, `store_access.rs::rats_at_the_open_stack_eat_it_and_leave_what_is_behind_granite` passed on the four required checks of train 29 and on those of every train since. The issue (#1655) is closed.

### OST-1626 · A settler takes it on themselves to finish a job behind rock that they have never seen or been told of

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1656](https://github.com/danhicks96/ostrog-public-ci/issues/1656). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A settler should not take a personal aim to finish a specific unseen job when no observation, communication or other knowledge source puts it in their awareness. A job can remain unreachable after being learned; route feasibility and knowing it exists are different.

### OST-1627 · A cave predator prowls the wrong cavern when two caverns lie at the same depth

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1894](https://github.com/danhicks96/ostrog-public-ci/pull/1894)

Tracking issue: [#1657](https://github.com/danhicks96/ostrog-public-ci/issues/1657). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** The pale crawler and blind cave bear should choose roving targets in their own cavern. Reordering the cavern list should not switch which animal can rove.

**Verification:** #1894 merged in train 27 (#1895, `ab824a18`). `cave_roving.rs::both_rove_in_their_own_cavern_in_list_order` passed on the train's four required checks and on those of every train since. The issue (#1657) is closed.

### OST-1628 · Materials dropped at a building site survive a flood that sweeps away the same materials lying loose

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1658](https://github.com/danhicks96/ostrog-public-ci/issues/1658). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Dropping exposed materials at an unworked construction site should not grant immunity to an over-head flood when the identical loose materials on the same tile are swept away. This is about delivered but unbuilt materials, not damage to finished walls.

### OST-1629 · A settler who cannot hear, or is sealed behind stone, takes on belief and fear from a spoken faith reading

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1659](https://github.com/danhicks96/ostrog-public-ci/issues/1659). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A settler who cannot hear a spoken reading should not receive the same belief and fear as a listener, or be credited with responding directly to the reader.

### OST-1630 · Someone still bleeding inside stops counting as needing tending before the bleeding stops, and dies

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1893](https://github.com/danhicks96/ostrog-public-ci/pull/1893)

Tracking issue: [#1660](https://github.com/danhicks96/ostrog-public-ci/issues/1660). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** An unstitched wound still causing substantial blood loss should not become ineligible for tending merely because its severity has started to fall.

**Verification:** #1893 merged in train 27 (#1895, `ab824a18`). `bleeding_tending.rs::an_unstitched_organ_wound_bleeds_on_below_the_care_line`, `bleeding_tending.rs::a_healer_still_comes_to_a_bleeder_the_wound_has_eased_on` passed on the train's four required checks and on those of every train since. The issue (#1660) is closed.

### OST-1631 · A parent is relieved that their child recovered before anyone has told them

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1995](https://github.com/danhicks96/ostrog-public-ci/pull/1995)

Tracking issue: [#1661](https://github.com/danhicks96/ostrog-public-ci/issues/1661). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A parent can be relieved by somebody else treating their child, but the aim should not record success before the parent has reasonably learned the outcome.

**Verification:** No pull request of its own: merged from its own branch in train 43 (#1995, `e0ca0dfa`), which is the pull request named above. `care_needs_news.rs::a_child_who_is_well_where_nobody_has_looked_leaves_the_want_open`, `care_needs_news.rs::word_from_someone_who_saw_the_child_well_relieves_them_too`, `care_needs_news.rs::a_parent_who_has_seen_the_child_well_is_relieved` passed on the train's four required checks and on those of every train since. The issue (#1661) is closed.

### OST-1632 · A raider takes a figure from a keeper three tiles away on the far side of a wall

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1948](https://github.com/danhicks96/ostrog-public-ci/pull/1948)

Tracking issue: [#1662](https://github.com/danhicks96/ostrog-public-ci/issues/1662). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** The reported location can guide a raider’s search, but it should not let them take a figure from a keeper they cannot reach.

**Verification:** No pull request of its own: merged from its own branch in train 35 (#1948, `f2d335fe`), which is the pull request named above. `raider_held_figure_reach.rs::a_keeper_two_tiles_off_behind_stone_is_not_robbed`, `raider_held_figure_reach.rs::a_keeper_in_plain_view_a_step_off_is_still_robbed` passed on the train's four required checks and on those of every train since. The issue (#1662) is closed.

### OST-1633 · An envoy welcomes an empty camp and comes away familiar with people who were not there

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1663](https://github.com/danhicks96/ostrog-public-ci/issues/1663). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Arriving at an empty campsite should not record a spoken welcome. A genuine welcome should not give absent members the mutual familiarity of an in-person encounter.

### OST-1634 · A haunting can no longer be laid by an engraving once enough unrelated events have been recorded

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1664](https://github.com/danhicks96/ostrog-public-ci/issues/1664). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A restless death should remain eligible for its existing engraving resolution while the haunting remains active. Unrelated events aging out of a rolling log should not silently disable that resolution.

### OST-1635 · A cave slime that has just fled a light keeps going back into it

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1665](https://github.com/danhicks96/ostrog-public-ci/issues/1665). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** With a reachable dark alternative, a cave slime that has fled a light source should not repeatedly choose ordinary destinations in the same light.

### OST-1636 · An underground lamp goes on lighting, or stays dark, for nearly an hour after it is removed or placed

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1666](https://github.com/danhicks96/ostrog-public-ci/issues/1666). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Lighting or removing a lamp changes underground firelight before its next gameplay use, not at the next hourly rebuild. Visual and creature behavior should not disagree about whether the lamp exists.

### OST-1637 · A settler takes offence at a funeral rite they neither saw nor heard about

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1667](https://github.com/danhicks96/ostrog-public-ci/issues/1667). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A settler can object to another funeral custom, but should not get a direct broken-rite thought before witnessing the rite or hearing credible news about it. Preserve cultural disagreement when the settler knows what happened.

### OST-1638 · Fire passes over wood already delivered to an unfinished building site

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1668](https://github.com/danhicks96/ostrog-public-ci/issues/1668). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Flammable supplies already delivered but not built into a structure should remain exposed to fire at the work site. Cancellation after a fire should refund only what actually survived.

### OST-1639 · Legends describes a colony's living neighbours from the nearest ruin

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1669](https://github.com/danhicks96/ostrog-public-ci/issues/1669). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A present-tense description of the people living around the colony region should not select a long-dead site as if it were home to living neighbors. Ruins should stay findable as historical places.

### OST-1640 · A cave crawler walks straight across hearth light on its way between two dark places

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1670](https://github.com/danhicks96/ostrog-public-ci/issues/1670). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** An ordinary roam between dark tiles should prefer an available dark route. The darkness check at the endpoint should not make a route straight across a brightly lit hearth equivalent to an unlit route.

### OST-1641 · A carver engraves the exact cause of a death that nobody witnessed or was told about

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1671](https://github.com/danhicks96/ostrog-public-ci/issues/1671). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A carver may preserve an older event through a real memory, testimony or accessible record. A raw simulation entry alone should not supply a precise cause that nobody learned, or be narrated as a firsthand memory.

### OST-1642 · Flammable cargo stays pristine on a settler trapped on a burning tile

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1672](https://github.com/danhicks96/ostrog-public-ci/issues/1672). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Compare a trapped carrier, an immediately escaping carrier, and a nearby unexposed carrier. Sustained direct exposure has a material-appropriate consequence for flammable cargo, while nonflammable cargo is not consumed by the fire. If a named item burns, record its loss by name per [D32](https://github.com/danhicks96/ostrog-public-ci/blob/217a612fd5993c6ec5e450874c4d68d543af50af/docs/DECISIONS.md#L45). Leave injury/lethality tuning separate.

### OST-1643 · Sealed cave chambers suppress each other’s mushroom regrowth

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1673](https://github.com/danhicks96/ostrog-public-ci/issues/1673). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** The sealed-near arm behaves like the empty and far controls; the connected crowded arm stays capped. Preserve existing local seeding and dampness rules.

### OST-1644 · A distant or wrecked loom makes another settlement plant flax

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1674](https://github.com/danhicks96/ostrog-public-ci/issues/1674). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Own usable loom and no viable local wild fibre retain the existing flax share. An inaccessible neighbour’s loom or wrecked loom does not trigger flax, and an immature or unusable wild plant is not counted as a usable substitute. Keep biome selection and the flax share unchanged; cover a viable wild-fibre control.

### OST-1645 · Ground relics teleport home even when the settlement hasn’t moved

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1897](https://github.com/danhicks96/ostrog-public-ci/pull/1897)

Tracking issue: [#1675](https://github.com/danhicks96/ostrog-public-ci/issues/1675). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** With home unchanged, both displaced ground relics stay where they are. Test a genuine relocation separately: if the relic is taken along, show what moved it and where it went. Preserve nearby and carried controls.

**Verification:** #1897 merged in train 28 (#1899, `1786f1bc`). `relic_ground.rs::a_relic_fifty_tiles_from_an_unmoved_home_stays_where_it_lies`, `relic_ground.rs::a_community_that_moves_camp_takes_the_relic_it_left_behind_along` passed on the train's four required checks and on those of every train since. The issue (#1675) is closed.

### OST-1646 · Saltwater irrigates crops like freshwater and cancels drought penalties

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1896](https://github.com/danhicks96/ostrog-public-ci/pull/1896)

Tracking issue: [#1676](https://github.com/danhicks96/ostrog-public-ci/issues/1676). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Direct saltshore and salt-fed ditch do not grant freshwater growth or drought relief. Freshwater and dry controls stay intact; do not simply disable unsurveyed freshwater. Leave brackish tuning, salt damage and what settlers know separate.

**Verification:** #1896 merged in train 28 (#1899, `1786f1bc`); its evidence tests merged in train 29 (#1913, `a5918e8a`). `salt_irrigation.rs::a_crop_by_the_sea_is_not_watered`, `salt_irrigation.rs::a_crop_by_a_ditch_from_the_sea_grows_as_a_dry_one_does_and_one_by_a_fresh_ditch_outgrows_both` passed on the four required checks of train 29 and on those of every train since. The issue (#1676) is closed.

### OST-1647 · Unwitnessed starvation deaths instantly change every settler’s hunger beliefs

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1730](https://github.com/danhicks96/ostrog-public-ci/pull/1730)

Tracking issue: [#1677](https://github.com/danhicks96/ostrog-public-ci/issues/1677). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A valid witness can learn something from the death; an unwitnessed death does not immediately change the personal beliefs of remote or unaware members. If the lesson spreads later, show a valid knowledge path. Preserve fever/nonmember controls and the distinction between personal belief and a community custom.

**Verification:** #1730 merged in train 10 (#1733, `0ef134e9`). `beliefs.rs::only_those_who_saw_a_starvation_learn_hunger_from_it` passed on the train's four required checks and on those of every train since. The issue (#1677) is closed.

### OST-1648 · Livestock cull orders choose unreachable goats and block other settlements’ culls

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1739](https://github.com/danhicks96/ostrog-public-ci/pull/1739)

Tracking issue: [#1678](https://github.com/danhicks96/ostrog-public-ci/issues/1678). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A reachable goat can be selected when a different herd member is sealed off; when none is reachable, do not post an unreachable hunt. Both hungry communities can request a cull independent of planning order. Preserve the no-shortage and reachable-herd controls; age and breeding-value preferences are separate tuning.

**Verification:** #1739 merged in train 11 (#1749, `0dad7833`). `livestock.rs::the_cull_skips_a_goat_sealed_off_and_takes_one_that_can_be_reached` passed on the train's four required checks and on those of every train since. The issue (#1678) is closed.

### OST-1649 · A ruined barrel still preserves food as well as a sound barrel

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1945](https://github.com/danhicks96/ostrog-public-ci/pull/1945)

Tracking issue: [#1679](https://github.com/danhicks96/ostrog-public-ci/issues/1679). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A ruined container alone supplies no spoilage reduction. An intact finished container still grants the intended reduction; open and unfinished controls are unchanged. Leave capacity and spoilage-rate tuning out of this fix.

**Verification:** No pull request of its own: merged from its own branch in train 34 (#1945, `f4e414a5`), which is the pull request named above. `ruined_container_keeps_no_food.rs::a_ruined_container_keeps_nothing`, `ruined_container_keeps_no_food.rs::a_sound_container_keeps_food_far_longer_than_the_open` passed on the train's four required checks and on those of every train since. The issue (#1679) is closed.

### OST-1650 · A submerged hearth still heats its room after the game marks it unusable

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1888](https://github.com/danhicks96/ostrog-public-ci/pull/1888)

Tracking issue: [#1680](https://github.com/danhicks96/ostrog-public-ci/issues/1680). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A roofed room with only a submerged hearth gets no hearth heat while submerged. A dry lit control still warms it; unlit and expired controls stay unheated. Check the exposed radiant-heat arm as well, and leave cooking, light and fuel accounting unchanged unless intentionally covered by another fix.

**Verification:** #1888 merged in train 26 (#1891, `1b1f8664`). `hearth_heat.rs::a_hearth_under_water_warms_no_room`, `hearth_heat.rs::a_lit_dry_hearth_warms_the_roofed_room` passed on the train's four required checks and on those of every train since. The issue (#1680) is closed.

### OST-1651 · Fire scorch stays on the ground for years instead of fading after ten days

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1681](https://github.com/danhicks96/ostrog-public-ci/issues/1681). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Fresh scorch ages independently of unrelated later fires or total entry count. If old char is retained for archaeology, keep it distinguishable from fresh ash and avoid treating its presence alone as evidence of a new fire. Preserve fresh-burn and untouched-tile controls.

### OST-1652 · Crafters use a hearth that is already ruined or underwater, though cooks refuse the same hearth

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1889](https://github.com/danhicks96/ostrog-public-ci/pull/1889)

Tracking issue: [#1682](https://github.com/danhicks96/ostrog-public-ci/issues/1682). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Already-ruined and already-submerged stations cannot start or complete the tested Craft orders. Preserve sound-station and unfinished controls. Whether each recipe needs a dry, otherwise sound hearth to be lit is a separate design decision; do not require heat for all generic crafting.

**Verification:** #1889 merged in train 26 (#1891, `1b1f8664`). `craft_station.rs::a_submerged_station_is_not_taken_up_and_the_order_says_why`, `craft_station.rs::a_ruined_station_is_not_taken_up_and_the_order_says_why` passed on the train's four required checks and on those of every train since. The issue (#1682) is closed.

### OST-1653 · Ecology epic: renew forests and leave readable traces of succession

**Milestone:** Living world · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1685](https://github.com/danhicks96/ostrog-public-ci/issues/1685). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Track a harvested patch and an abandoned field for several years: loss precedes recovery, regrowth needs a viable seed source and conditions, and a new landing can see dated evidence of earlier use. Preserve the value of seeking timber elsewhere.

### OST-1654 · Ecology epic: account for carcasses and return matter to the land

**Milestone:** Living world · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1686](https://github.com/danhicks96/ostrog-public-ci/issues/1686). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1686) for its acceptance checks and prerequisites.

### OST-1655 · Ecology epic: declare units and add a repeatable valley census

**Milestone:** Living world · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1687](https://github.com/danhicks96/ostrog-public-ci/issues/1687). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1687) for its acceptance checks and prerequisites.

### OST-1656 · Ecology epic: carry land and water state into later landings

**Milestone:** Living world · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1688](https://github.com/danhicks96/ostrog-public-ci/issues/1688). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1688) for its acceptance checks and prerequisites.

### OST-1657 · Ecology epic: make animal condition, shelter and populations agree

**Milestone:** Living world · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1689](https://github.com/danhicks96/ostrog-public-ci/issues/1689). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1689) for its acceptance checks and prerequisites.

### OST-1658 · Ecology epic: make field edges, grazing and animal avoidance matter

**Milestone:** Living world · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1690](https://github.com/danhicks96/ostrog-public-ci/issues/1690). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** See the [tracking issue](https://github.com/danhicks96/ostrog-public-ci/issues/1690) for its acceptance checks and prerequisites.

### OST-1659 · Hunter harvest and scavenger carrion have no shared accounting

**Milestone:** Living world · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#2155](https://github.com/danhicks96/ostrog-public-ci/pull/2155)

Tracking issue: [#1691](https://github.com/danhicks96/ostrog-public-ci/issues/1691). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A staged kill gives the hunter and scavengers non-overlapping amounts from one source. A fully harvested kill leaves no additional edible stock; deliberate scraps can still be found and later return matter to the ground. Do not suppress meaningful hunt events.

**Verification:** No pull request of its own landed it: its pull request (#2086) was folded into train 75 (#2155, `0d8ee8c0`), the pull request named above. `a_kill_is_counted_once_between_hunter_and_crows.rs::a_harvested_kill_leaves_the_crows_nothing`, `a_kill_is_counted_once_between_hunter_and_crows.rs::a_beast_that_died_on_its_own_leaves_its_whole`, `a_kill_is_counted_once_between_hunter_and_crows.rs::a_snare_takes_its_two_and_leaves_the_rest`, `a_kill_is_counted_once_between_hunter_and_crows.rs::two_carcasses_on_one_tile_keep_each_its_own_stock` and `ecology.rs::a_spent_carcass_greens_the_ground_about_it` passed on the train's four required checks and on those of every train since; no hunt event emission changed. The issue (#1691) is closed.

### OST-1660 · One deer kill feeds wolves that are nowhere near it

**Milestone:** Living world · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1692](https://github.com/danhicks96/ostrog-public-ci/issues/1692). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Stage a local successful kill and an unrelated wolf 60 tiles away. Only wolves actually taking part or feeding at the accessible carcass receive food and the cooldown. Preserve local pack behavior and test a separated or off-level wolf.

### OST-1661 · A single unburied body can provide unlimited emergency meals

**Milestone:** Living world · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1746](https://github.com/danhicks96/ostrog-public-ci/pull/1746)

Tracking issue: [#1693](https://github.com/danhicks96/ostrog-public-ci/issues/1693). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Track a finite amount per body. A fixture sized for one serving permits the first meal and refuses the next. Keep the existing reluctance and distance controls. Do not broaden this to a morality or burial redesign.

**Verification:** #1746 merged in train 12 (#1760, `d0360a9f`). `conditions.rs::one_body_does_not_feed_a_famine_for_ever` passed on the train's four required checks and on those of every train since. The issue (#1693) is closed.

### OST-1662 · Natural wildlife deaths skip carrion creation

**Milestone:** Living world · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#2087](https://github.com/danhicks96/ostrog-public-ci/pull/2087)

Tracking issue: [#1694](https://github.com/danhicks96/ostrog-public-ci/issues/1694). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Compare a staged natural death and a death that currently creates carrion. Both create at most one set of remains, while unnamed old-age deaths need not add watcher feed noise. Keep scavenger and decay controls.

**Verification:** #2087 merged in train 62 (#2113, `0e33e499`), and the staged comparison the acceptance asks for was added in train 63 (#2127, `b28545bb`). `a_quiet_old_age_death_leaves_one_carrion_and_no_public_death_event.rs::a_quiet_old_age_death_leaves_one_carrion_and_no_public_death_event`, `a_quiet_death_and_a_snared_death_each_leave_one_set_of_remains.rs::a_quiet_death_and_a_snared_death_each_leave_one_set_of_remains`, with `both_carcasses_decay_the_same_way` and `a_crow_is_drawn_to_the_quiet_death_while_it_lies_and_not_after` in the same file as the decay and scavenger controls, passed on those trains' four required checks. The issue (#1694) is closed.

### OST-1663 · Surface grazers ignore approaching animal predators in the flee check

**Milestone:** Living world · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#2081](https://github.com/danhicks96/ostrog-public-ci/pull/2081)

Tracking issue: [#1695](https://github.com/danhicks96/ostrog-public-ci/issues/1695). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A deer that perceives an approaching wolf has a chance to move away through the normal reachable movement logic. Compare a visible predator, an inaccessible or unperceived one, and the existing human-threat control. Select species pairs deliberately rather than treating every animal as a threat.

**Verification:** #2081 merged in train 62 (#2113, `0e33e499`). `a_deer_runs_from_a_wolf_that_can_reach_it.rs::a_deer_runs_from_a_wolf_that_can_reach_it`, `a_deer_runs_from_a_wolf_that_can_reach_it.rs::a_deer_stands_when_the_wolf_is_out_of_sight`, `a_deer_runs_from_a_wolf_that_can_reach_it.rs::a_deer_still_runs_from_a_person`, `a_deer_runs_from_a_wolf_that_can_reach_it.rs::a_fox_does_not_send_a_deer_running` passed on the train's four required checks. The issue (#1695) is closed.

### OST-1664 · Several wildlife births can exceed the species cap in one update

**Milestone:** Living world · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#2082](https://github.com/danhicks96/ostrog-public-ci/pull/2082)

Tracking issue: [#1696](https://github.com/danhicks96/ostrog-public-ci/issues/1696). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** With the configured cap one above the starting count, stage multiple otherwise-eligible births in the same pass. Permit no more births than remaining slots and preserve deterministic iteration. This does not decide long-term population policy.

**Verification:** #2082 merged in train 62 (#2113, `0e33e499`). `several_births_in_one_pass_stop_at_the_species_cap.rs::several_births_in_one_pass_stop_at_the_species_cap` passed on the train's four required checks. The issue (#1696) is closed.

### OST-1665 · Default CLI opening soaks and the client use different birth models

**Milestone:** Living world · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1697](https://github.com/danhicks96/ostrog-public-ci/issues/1697). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Record the effective lifepaths flag in reproducible soak output; provide a client-matched opening configuration and verify conception-versus-birth controls. Keep intentional headless baselines identifiable. Related: #108, #132, #141.

### OST-1666 · An underground search party and returning child pass through a sealed breach

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#2025](https://github.com/danhicks96/ostrog-public-ci/pull/2025)

Tracking issue: [#1698](https://github.com/danhicks96/ostrog-public-ci/issues/1698). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Cover sealing before departure, while the party is below, and before a grown seeker returns. No crossing through a breach that remains solid and sealed. Pausing, a real recorded reopening, or a named alternate route can all satisfy this. Preserve the open rescue and barred-beast controls.

**Verification:** No pull request of its own: merged from its own branch in train 53 (#2025, `6558705c`), which is the pull request named above. `deep_gate.rs::sealed_before_departure_stops_the_search_party`, `deep_gate.rs::a_sealed_breach_bars_the_grown_seeker` passed on the train's four required checks and on those of every train since. The issue (#1698) is closed.

### OST-1667 · Evening hearth credits people behind solid walls as drinking companions and listeners

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1729](https://github.com/danhicks96/ostrog-public-ci/pull/1729)

Tracking issue: [#1700](https://github.com/danhicks96/ostrog-public-ci/issues/1700). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Physical drink and contact credit require someone able to join; spoken lore credits someone able to hear. Preserve the open, asleep and distant controls and allow a deaf participant to share a real drink without acquiring a spoken story. Do not force all valid nearby listeners to sit just to hear.

**Verification:** #1729 merged in train 10 (#1733, `0ef134e9`). `culture.rs::a_wall_between_a_person_and_the_hearth_keeps_them_out_of_its_circle` passed on the train's four required checks and on those of every train since. The issue (#1700) is closed.

### OST-1668 · Distant roofs collapsing in one hour share the wrong cause and injury record

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1747](https://github.com/danhicks96/ostrog-public-ci/pull/1747)

Tracking issue: [#1701](https://github.com/danhicks96/ostrog-public-ci/issues/1701). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Disconnected or distinct-cause collapses retain their own locations, causes, tile counts, injuries and follow-on provenance. A contiguous same-cause fall may remain one event. Preserve physical damage, intact-roof and isolated-collapse controls.

**Verification:** #1747 merged in train 12 (#1760, `d0360a9f`). `building.rs::two_roofs_far_apart_that_fall_together_are_two_events_with_their_own_hurt` passed on the train's four required checks and on those of every train since. The issue (#1701) is closed.

### OST-1669 · A raid on another village makes this settlement target unrelated guests with a snare

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1740](https://github.com/danhicks96/ostrog-public-ci/pull/1740)

Tracking issue: [#1702](https://github.com/danhicks96/ostrog-public-ci/issues/1702). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** An unrelated settlement’s raid cannot trigger the local order. A local response can use only a valid known hostile approach; unknown and peacefully departing bands are not substitutes. Swapping unrelated band order does not change the result. Keep hunting, lure and capture behavior separate.

**Verification:** #1740 merged in train 11 (#1749, `0dad7833`). `traps.rs::a_snare_order_toward_the_raiders_needs_this_settlements_own_raid` passed on the train's four required checks and on those of every train since. The issue (#1702) is closed.

### OST-1670 · Ruin readers ignore surviving paths but mistake recent traffic for a path

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1748](https://github.com/danhicks96/ostrog-public-ci/pull/1748)

Tracking issue: [#1703](https://github.com/danhicks96/ostrog-public-ci/issues/1703). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A formed discoverable path remains evidence while it physically survives, and an unformed or grown-back path does not get described as a visible trail. Keep any direction claim limited to the evidence, and preserve existing reach and perception gates.

**Verification:** #1748 merged in train 12 (#1760, `d0360a9f`). `left_sites.rs::a_formed_path_is_read_while_it_lasts_and_footfall_alone_is_not` passed on the train's four required checks and on those of every train since. The issue (#1703) is closed.

### OST-1671 · Settlers cite burned timbers at bare ruins by reading the hidden cause of abandonment

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1737](https://github.com/danhicks96/ostrog-public-ci/pull/1737)

Tracking issue: [#1704](https://github.com/danhicks96/ostrog-public-ci/issues/1704). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** With locally perceivable evidence held fixed, changing hidden history cannot change a first-hand guess or its cited evidence. A bare site cannot establish burned timbers. If the reader uses discernible fire traces, report what was actually seen and allow the inference to be wrong; scorch alone does not establish why the site ended. Preserve out-of-range and grave controls and legitimate learned history. Whether history generation should leave more durable burn traces is separate.

**Verification:** #1737 merged in train 11 (#1749, `0dad7833`). `lore.rs::a_bare_ruin_is_not_read_as_burned_from_how_it_ended` passed on the train's four required checks and on those of every train since. The issue (#1704) is closed.

### OST-1672 · A seasonal observance fully restores a sealed shrine nobody reached

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1705](https://github.com/danhicks96/ostrog-public-ci/issues/1705). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** A physically unattended shrine does not receive tending, and any event must not report that the rite was kept there. Preserve the legitimate at-shrine control and the no-event controls. Whether an away-from-shrine rite can still be kept, and the amount of legitimate restoration, are separate design choices.

### OST-1673 · Moving a midden makes its old spoiled food eligible for stockpile hauling

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1881](https://github.com/danhicks96/ostrog-public-ci/pull/1881)

Tracking issue: [#1706](https://github.com/danhicks96/ostrog-public-ci/issues/1706). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Moving a midden does not return already discarded spoiled lots to the ordinary loose-food haul pool. Assert no order or Haul plan for the old lot after a successful delivery at the new site. Preserve midden relocation and normal hauling of a fresh lot.

**Verification:** #1881 merged in train 25 (#1887, `b73baa21`). `chores.rs::a_midden_that_moves_leaves_the_old_rubbish_out_of_the_haul_pool` passed on the train's four required checks and on those of every train since. The issue (#1706) is closed.

### OST-1674 · An unreachable freshwater pond suppresses the settlement’s well project

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1827](https://github.com/danhicks96/ostrog-public-ci/pull/1827)

Tracking issue: [#1708](https://github.com/danhicks96/ostrog-public-ci/issues/1708). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** With other prerequisites fixed, nearby unreachable fresh water cannot suppress the project or mask the farther reachable source. Nearby reachable freshwater still suppresses it. Keep source quality as a separate regression and leave route-length tuning, relocation, and barrel provisioning out of this test.

**Verification:** #1827 merged in train 19 (#1838, `3cd915eb`). `wells.rs::a_pond_six_tiles_off_inside_a_granite_ring_wants_a_well_all_the_same`, `wells.rs::the_same_pond_with_its_bank_open_wants_no_well` passed on the train's four required checks and on those of every train since. The issue (#1708) is closed.

### OST-1675 · Shrubs sprout from stumps on bare rock, stone floor and ground covered with logs

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1830](https://github.com/danhicks96/ostrog-public-ci/pull/1830)

Tracking issue: [#1710](https://github.com/danhicks96/ostrog-public-ci/issues/1710). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** The same staged clearing respects item occupancy and explicit viable substrate rules. Bare intact granite and built stone must not silently count as clear fertile soil. If rock colonization is intended, make it an explicit condition with its own growth rate rather than the grass default. Preserve the grass, structure and plant controls. This is existing clearing correctness, not implementation of the forest succession epic #1685.

**Verification:** #1830 merged in train 19 (#1838, `3cd915eb`). `shrub_ground.rs::no_shrub_sprouts_on_bare_granite`, `shrub_ground.rs::shrubs_sprout_on_grass_beside_a_stump` passed on the train's four required checks and on those of every train since. The issue (#1710) is closed.

### OST-1676 · Settlement siting treats an unwitnessed earlier flood as known history

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1721](https://github.com/danhicks96/ostrog-public-ci/pull/1721)

Tracking issue: [#1711](https://github.com/danhicks96/ostrog-public-ci/issues/1711). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Distinguish otherwise matched unwitnessed/undiscovered history from witnessed or credibly learned hazard, or from physical clues the party can actually inspect. If an objective site constraint is intended, represent and explain it as such rather than as a settler’s memory. Preserve current-water and dry-channel safety exclusions. Do not use this ticket to choose universal aging, trace generation or floodplain-building policy (#1688), or to change crisis thoughts (#154).

**Verification:** #1721 merged in train 10 (#1733, `0ef134e9`). `floods.rs::a_flood_nobody_saw_leaves_nothing_on_the_high_water_line` passed on the train's four required checks and on those of every train since. The issue (#1711) is closed.

### OST-1677 · Sealed and underground shrubs count as surface food for incoming grazers

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#1723](https://github.com/danhicks96/ostrog-public-ci/pull/1723)

Tracking issue: [#1712](https://github.com/danhicks96/ostrog-public-ci/issues/1712). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Surface browse that a new grazer can reach still qualifies; shrubs underground or sealed away from the edge cannot alone satisfy the forage gate. Preserve no-food controls, deterministic arrival timing in the open fixture and unrelated species rules. Use bounded aggregate reach checks, not a path search per plant. Whether and how local extinction should trigger immigration remains a separate design decision in #1689.

**Verification:** #1723 merged in train 10 (#1733, `0ef134e9`). `ecology.rs::grazers_do_not_come_to_browse_they_could_not_reach` passed on the train's four required checks and on those of every train since. The issue (#1712) is closed.

### OST-1678 · The first eligible rival from a site can monopolize every returning band

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI · **Public PR:** [#2025](https://github.com/danhicks96/ostrog-public-ci/pull/2025)

Tracking issue: [#1713](https://github.com/danhicks96/ostrog-public-ci/issues/1713). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Run sequential departures and returns with two continuously eligible rivals. Repeated selection must not permanently starve one rival solely because they came later in storage. Preserve deterministic replay and single-rival, ineligible-foe and other-site controls. Keep fight credit and encounter behavior separate.

**Verification:** No pull request of its own: merged from its own branch in train 53 (#2025, `6558705c`), which is the pull request named above. `nemesis.rs::the_return_slot_passes_round_the_eligible_rivals_of_a_place` passed on the train's four required checks and on those of every train since. The issue (#1713) is closed.

### OST-1679 · Community fate counts temporary journeys as population losses

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1714](https://github.com/danhicks96/ostrog-public-ci/issues/1714). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Temporary travel does not produce the population-loss classification or imply those members are gone. Actual losses still do; return and all-present controls stay correct. Preserve genuinely low local staffing and local food calculations as separate signals, and do not assume all off-map people will return.

### OST-1680 · Regret after a quarrel misreports new wounds or sickness as pre-existing

**Milestone:** Make the valley feel alive · **State:** Stretch · **Developer:** None · **Public PR:** None

Tracking issue: [#1715](https://github.com/danhicks96/ostrog-public-ci/issues/1715). Keep existing ownership and evidence on the tracking issue.

**Acceptance:** Evidence supporting an existing condition and harm beginning at or after the quarrel are distinguishable, including the actor’s own wound attribution. The latter cannot generate a pre-existing-condition claim. Preserve genuinely pre-existing and healthy controls. Whether new harm has its own regret reaction is a design choice; this does not change how people make amends (#359).
