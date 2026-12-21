# Enhancement audit, 2026-12-21

## Summary

- Progress: pri:high 72 of 72, pri:med 200 of 200. Checked against main `3cd915e` by reading code and docs; nothing was run.
- Report only: no labels, comments or closing.
- For all 15 `done` calls, the cited files, test names and commits were confirmed to exist on main; the fix code for #298 and #388 was also read a second time. No tests were run.
- No duplicates, epic restatements or obsolete issues were found. The check covered open issues only.
- Check before closing: #441 is done as a decision only (D188; the build is #143). #448 and #449 rest on decisions still marked proposed. #492 and #407 lack only a recorded measurement. #568's effect rests on a planted test.
- Outside this audit's scope but seen in passing: #309 also looks implemented on main; check it separately.
- Looks done on main (15): #62 [medium], #70 [high], #196 [high], #210 [high], #213 [high], #246 [high], #258 [high], #298 [high], #388 [high], #398 [high], #412 [high], #422 [high], #441 [high], #490 [high], #568 [high].
- Duplicates (0): none so far.
- Restated by an epic (0): none so far.
- Made obsolete by a decision (0): none so far.
- Partly done (61): #19 [medium], #27 [high], #39 [high], #40 [high], #48 [medium], #52 [high], #58 [high], #69 [medium], #72 [high], #74 [medium], #76 [medium], #77 [medium], #79 [high], #80 [high], #86 [high], #98 [high], #100 [high], #102 [high], #114 [high], #147 [high], #149 [high], #154 [high], #159 [high], #160 [high], #187 [medium], #207 [high], #225 [high], #240 [medium], #251 [high], #260 [high], #265 [high], #273 [medium], #290 [medium], #293 [high], #297 [medium], #311 [high], #320 [medium], #334 [high], #350 [high], #365 [high], #384 [high], #396 [high], #402 [high], #407 [medium], #414 [high], #416 [high], #425 [high], #428 [medium], #429 [high], #440 [high], #448 [medium], #449 [medium], #487 [high], #492 [medium], #496 [high], #512 [medium], #513 [medium], #514 [medium], #567 [medium], #872 [high], #1090 [medium].
- Still open: 196. Confidence is shown in brackets; treat anything below high as needing a second look before closing.

## pri:high: findings other than plain open

### #27 [OST-110] Threats ignore how big, rich or battered the colony is: seed 5 tripled and still met a band of five a month

- **partly** [high]. Epic: #833. Related: #31, #32, #33, #35, #38, #39. Open PR: none.
- Evidence: crates/hf-sim/src/storyteller.rs: daily read (OST-111), tension (OST-112), points accrual by deity (OST-113, lean/accrual, D205); module doc and code say nothing spends them; no threat.rs reader. Census crates/hf-sim/examples/threat_census.rs exists.
- Remaining: Gate threat::sites_daily on points behind WorldMeta.storyteller (#31), StorytellerHeld record (#32), tune and switch on (#33), Hask lets the broken be, size from points; acceptance tests and soak targets.

### #39 [OST-122] After a crisis the next one comes as soon as the dice allow: no quiet to bury the dead, no season of relief

- **partly** [high]. Epic: #833. Related: #40, #41, #42, #43, #44, #45. Open PR: none.
- Evidence: Only the anchor landed: storyteller::observe sets last_crisis_end on siege end or a band leaving with losses (crates/hf-sim/src/storyteller.rs observe; 9ebc40bc/217a612f, FIXLOG OST-123). last_crisis_end and quiet_until are never read; no death-cluster marking.
- Remaining: Recovery window (#41), LongQuiet suppression (#42), Recovery trigger and relief (#43), Aun arrivals lift (#44), tuning (#45); death-cluster marking from the proposal. #40 (OST-123) looks landed yet is still open.

### #48 [OST-131] After a new party settles an emptied valley, nothing checks that newcomers, bands, refugees and the deity wake again

- **partly** [medium]. Epic: #833. Related: #46, #1688. Open PR: none.
- Evidence: crates/hf-sim/tests/resettle.rs:111 the_world_turns_back_to_the_valley (8d3d8d11, #1464) checks arrival, band after grace and a valley DeityAnswered; deity.rs:280 counts long quiet from meta.arrived. But crates/hf-sim/src/resettle.rs:32 still returns while w.fallow is Some and nothing else clears it; the test sets w.fallow=None by hand (stale flag flagged in the issue comments).
- Remaining: Clear fallow when a community is founded again, with a second-emptying test (new since/due, one new ValleyFallow). Nothing consumes fallow.due (no automatic second landing; see #1688). BACKLOG still says Claimed.

### #58 [OST-141] History keeps only the newest 14 lines, and Legends has pages for distant kings but none for the colonists

- **partly** [high]. Epic: #834. Related: #59, #63, #62, #52. Open PR: none.
- Evidence: Year record with pages and group filters: view/history.rs:414-440, crates/hf-godot/src/lib.rs:1950-2000, godot/scripts/history_panel.gd; community pages and world-page links view/legends.rs:369-445; person pages view/legends.rs:473. History lines carry only why: links (view/history.rs:455), no person links.
- Remaining: OST-146 (#63) names in History link to Legends; then the three-click review on a seed 5 day-600 save.

### #62 [OST-145] A colonist who lived thirty years in the valley has no page in Legends

- **done** [medium]. Epic: #834, #58. Related: #63. Open PR: none.
- Evidence: view/legends.rs:119 'person:' arm and person_page at :473 (community link, kin incl. former partners, OST-138 chapters, 'Still living'); tests/legends.rs:128 person_page_renders_life_and_kin and :363 a_survivor_still_links_the_partner_who_died (answers the comment). Ulounor seed-5 check not run here.

### #69 [OST-152] The feed repeats the same line dozens of times a night, then forgets everything after 45 seconds

- **partly** [medium]. Epic: #834, #52. Related: #70. Open PR: none.
- Evidence: view/fold.rs key/fold, used by view/history.rs:142, summary.rs:124, biography.rs:111; bridge key lib.rs:962; client fold, game-time hold, feed log and 'again' toasts main.gd:2535-2605, rules.gd:97-105,780-830; census keys view/alive.rs:806. BACKLOG says the seeds 1-8 x 3 deities matrix is unrun.
- Remaining: Run the acceptance measurement: no fold key over 2 feed lines per game-day after folding, and seed 5 notable lines down at least half; record it (BACKLOG/epic text is stale: the build slices are on main).

### #79 [OST-163] The camera stays on people hauling while someone dies a few cells away

- **partly** [high]. Epic: none. Related: #77, #443. Open PR: none.
- Evidence: view/director.rs: repeats of Minor kinds discounted 1/n and Major person events get full presence (#1606); glance_missed_major exists (view/alive.rs, camera_miss.rs). suggest() still returns the current shot until dwell ends with no Major override; people() is busy/idle only; events with no place are dropped in observe().
- Remaining: Major event ends the hold early; death on the road draws the camera (#443); feelings and quarrels pull the camera; glance_missed_major under 20% and glance_eventful/readable reported.

### #80 [OST-164] The deity takes no notice of the valley's faith, and believers learn its true motive the moment it acts

- **partly** [high]. Epic: none. Related: #84, #85. Open PR: #1520.
- Evidence: Only the rubble slice is in: crates/hf-sim/src/shrines.rs:241-274 leaves stone/timber (OST-1302). shrines.rs tended() still sets condition 1.0 with no Mend; observances.rs:36-55 still calendar-only; faith.rs:300-330 still reads DeityAnswered and Answer.trigger; no offering or faith trigger in deity.rs.
- Remaining: Offerings, occasion-based observances, faith triggers (#84, #85), fallible reader, mend by labour, prefer old shrine tile; acceptance probe. Domains: Aun decided in D189.

### #86 [OST-171] Oakfolk took up a rest day for Aeleiric, who died unseen off the map, because a rule turns any death into one

- **partly** [high]. Epic: none. Related: none. Open PR: none.
- Evidence: Rest-day half landed: crates/hf-sim/src/systems/culture.rs:585-660 hearth proposals with proposer, CustomFormed records proposer/agreed; tests/culture.rs:1155 a_custom_starts_with_the_one_who_saw_it and :1274 a_death_nobody_saw_makes_no_custom; D164; 05196998. FIXLOG 2026-12-18: StoreFood, FoodTaboo, Welcome and building ways still form without a proposer.
- Remaining: Proposer for the other custom kinds (the acceptance says all custom_formed rows name a proposer); seeds 1-5 x 700-day before/after measurement.

### #98 [OST-502] Eiskoo was carried off and their partner's mood stayed near +1.00 for ten days; nobody went after the taken

- **partly** [high]. Epic: none. Related: #134, #138, #143, #149, #154, #159, #165. Open PR: #1508.
- Evidence: crisis_census landed (examples/crisis_census.rs, OST-513); UnderSiege/FledTheWater/Relieved in mind/thoughts.rs:207-209, siege.rs:341, hazards.rs:800-830, feel.rs:285-320. No ThoughtKind::Taken on main; D188 decides the rescue journey but it is not built.
- Remaining: Kin struck by a capture (#134, PR #1508), word of capture (#138), rescue/ransom journey (#143), reunion (#165), leftovers of #149/#154/#159, and the census targets.

### #149 [OST-517] A valley under siege for days shows no strain, and afterwards nobody remembers the place the host camped

- **partly** [high]. Epic: #838, #98. Related: #159. Open PR: none.
- Evidence: crates/hf-sim/src/siege.rs:322-353 UnderSiege refreshed at noon; feel.rs:285-303 Hardship memory of camp and Relieved; test tests/sieges.rs:488 a_siege_weighs_on_the_valley_and_its_end_is_a_relief. FIXLOG 2026-11-29 says stress rise and child half weight not done and census not run.
- Remaining: Daily stress rise; children at half weight (besieged() excludes small children); memory valence -0.4-0.1*(captives+struck) and 0.9 for the struck (code uses 0.05*captives, 0.7); mood-twin test (-0.25); crisis_census on seeds 1-5.

### #154 [OST-518] People flee a rising flood at night and none seems shaken by it or remembers the place afterwards

- **partly** [high]. Epic: #838, #98. Related: #159. Open PR: none.
- Evidence: crates/hf-sim/src/systems/hazards.rs:800-830 FledTheWater (-0.3/-0.45) and Hardship memory of the place (0.7/0.9), once per flood; tests/floods.rs:659 and :713 (mood twin). No Fear feeling is raised in hazards.rs.
- Remaining: Fear 0.5 about the place; crisis_census before/after on seeds 1-5 (FIXLOG: not run).

### #159 [OST-519] A siege lifts or the water draws back and nobody is relieved

- **partly** [high]. Epic: #838, #98. Related: #149, #154. Open PR: none.
- Evidence: feel.rs:285-316: siege end swaps UnderSiege for Relieved, Receded swaps FledTheWater for Relieved (receding fix is on main); tests sieges.rs:488, feelings.rs:464; variants in mind/thoughts.rs:113-118. FIXLOG: census measurement not run.
- Remaining: Only the crisis_census measurement (mood 5 days after a siege/flood end vs its last day, mood_hi) on seeds 1-5.

### #207 [OST-484] Nobody on the map looks happy or unhappy: sprites carry no mood, and stress and thoughts are never drawn

- **partly** [high]. Epic: #424. Related: #210, #213, #214. Open PR: none.
- Evidence: Done: view::why::mood_word/mood_band and crates/hf-godot/src/lib.rs:327-377 (mood_cue, thought_cue row fields); entity_layer.gd:99,230-245 mood pip; main.gd:4021 toggle; main.gd:2814-2858 stress bar and moodlets; illustrated_person.gd:65-69 slump (b0479b12, PR #1502). No file in godot/scripts reads thought_cue.
- Remaining: OST-487 thought icon sheet, OST-489 thought bubble (#214), and the crisis/calm shots plus 500-person frame-cost review.

### #251 [OST-208] Thoughts do not drive mood: good meals never wear off, grief weighs what a meal does, quarrels stack in full

- **partly** [high]. Epic: #424, #830. Related: #258, #261, #264. Open PR: none.
- Evidence: Landed slices: subject on Thought (crates/hf-sim/src/mind/thoughts.rs about field), stacking limit/falloff (thoughts.rs stacking(), falloff_after), routine wear-off (Thought::habituation; 99bd5f9d), strength-weighted feeling thoughts with subject (systems/feel.rs:492-510), Why panel names the person (view/why.rs:76 label_about). Not done: table retune; THOUGHTS_IN_MOOD still 0.8 (systems/needs.rs:250).
- Remaining: OST-212 retune (#264) and the umbrella census/soak acceptance (thoughts term largest in >=60% of moving person-days; breaks and quarrels within 30%). Open issues #258 and #261 look implemented and need their own check.

### #260 [OST-377] Colonists never give, share, hoard or steal: in a famine 31 starve and nobody hands anyone a meal

- **partly** [high]. Epic: #424. Related: #265, #268, #270, #579. Open PR: none.
- Evidence: Slices done: census (crates/hf-sim/examples/sharing_census.rs), keeper (items kept_by; systems/work.rs:547), food gifts (Goal::GiveFood decide.rs:113,2529; EventKind::GaveFood; social.rs:118; D124). No set-aside goal, no hoard observer, no taking verb or Stole event.
- Remaining: Set aside (OST-380 #268), hoard souring (#270), theft with accusation (OST-570 #579 covers it), and the 600-day probe.

### #265 [OST-379] Food gifts now happen, but nobody has checked they reach someone who is starving

- **partly** [high]. Epic: #260. Related: #260. Open PR: none.
- Evidence: Goal::GiveFood (decide.rs:113,2529), act.rs:1004-1120, tests sharing.rs:564 a_fed_parent_carries_a_meal_to_a_starving_child and :667 nobody_gives_food_across_a_feud_unless_kin. examples/sharing_census.rs counts gifts per adult-days over all adults and starving-beside-food separately; no matched opportunity/transfer count.
- Remaining: Census criterion: >=1 gift per 100 adult-days where a starving member stands beside carried food, matched opportunity by transfer, per seed (the issue says keep open).

### #297 [OST-222] Breakdowns hit nothing in particular: Ulounor quarrels with Huflio seven times, then smashes a lamp

- **partly** [medium]. Epic: #424. Related: #290, #300, #303, #306, #309. Open PR: none.
- Evidence: Landed: break cause finder and recorded explanation (crates/hf-sim/src/systems/strain.rs:453-505, 743-759; events.rs Broke.explanation), cause leans the kind (strain.rs:605-715), aimed tantrum with victim (strain.rs:1115-1200; FIXLOG 2026-12-08 OST-226). Not landed: threshold ignores mood (strain.rs threshold() = 0.55+0.35*calm); no sulk aimed at a person; no flight-from-feared-place kind in enum Break.
- Remaining: OST-223 measurement (#300), OST-224 mood threshold (#303), OST-225 sulk at someone (#306), fear flight, tuning and the 8x3 soak acceptance. #309 (OST-226) looks implemented.

### #298 [OST-826] Nothing guarantees the first field or shelter gets built if no one volunteers for it

- **done** [high]. Epic: none. Related: none. Open PR: none.
- Evidence: crates/hf-sim/src/systems/settlement.rs:3934-3960 fallback (6 h wait; Food needs secured().short, shelter/sleep need roofless), post_for posts with owner None and records one Chose a day; tests/suggestions.rs:274 a_short_store_gets_its_field_within_six_hours and :340 the_first_shelter_is_built_before_the_first_night_even_unadopted; merged 335c23ac (PR #1550); FIXLOG 2026-12-19. Tests read, not run. The BACKLOG 'Claimed' comment is stale.

### #311 [OST-830] A partner sent into exile or away for weeks on a caravan is never missed by anyone who stayed

- **partly** [high]. Epic: #424. Related: #320, #323, #308. Open PR: none.
- Evidence: Daily Longing thought for absent partner/kin/close friend: crates/hf-sim/src/social.rs:561-622, named in thoughts.rs:339; exile felt (strain.rs:138, LovedOneExiled). No Reunited thought or event; journeys.rs:16-20 reasons never name a person to see.
- Remaining: Reunion greeting (OST-400 #320), longing-driven journeys (OST-401 #323), and the 8x3 probe.

### #334 [OST-837] People cannot hear: a scream, a fight or a roof falling in next door goes unheard by everyone

- **partly** [high]. Epic: #835, #424. Related: #180, #340. Open PR: none.
- Evidence: Ordinary hearing, the pass, waking, answering a cry and feelings are on main: D110/D111/D117/D118; crates/hf-sim/src/systems/perceive.rs:1331 hear(); FIXLOG 2026-12-08 (OST-462..465). Child-wounded-at-night measure met by scenario (tests/night_sleep.rs::a_parent_wakes_and_goes_to_a_child_hurt_at_night, 14/16 per FIXLOG). SoundKind (mind/learning.rs:83) is only Scream, Workshop, Singing; tests/perceive_cost.rs::hearing_pass_is_bounded counts checks, not time.
- Remaining: No seeds 1-8 soak showing >=80% of people within 12 tiles hear a violent death; no timing of the <0.1 ms at 500 people; fights and crashes are heard only through a wound scream; #180 still holds the rest-break re-measure.

### #350 [OST-842] Nothing hurts: the badly wounded carry on as if well, and pain never sends anyone to bed or puts them down

- **partly** [high]. Epic: #424. Related: #197, #198. Open PR: #1590, #1506.
- Evidence: Done: Body::pain (crates/hf-sim/src/body.rs:421), dispositions read it (mind/dispositions.rs felt_pain, D177), combat nerve reads it (systems/combat.rs:83). Not done: Hurt thought is still worst_wound()>=0.3 (systems/strain.rs:552); day rest still ill()>=0.4 only (systems/decide.rs:3543); no Activity::Down (systems/work.rs:96 says it has not landed).
- Remaining: Pain thoughts in bands, lying down by day for pain, Down from shock/blood loss, tending the downed, consciousness capacity, the soak acceptance.

### #365 [OST-243] A miserable colony works, talks and loiters exactly like a happy one: mood never enters the decision

- **partly** [high]. Epic: #830, #424. Related: #179, #368, #374, #378, #381. Open PR: none.
- Evidence: Only the plumbing slice: crates/hf-sim/src/systems/decide.rs:2856 `spirits = \|_g\| 1.0` and why.rs:65. choose() still ignores mood; no Goal::Withdraw; no mood-fifth table in view/alive.rs.
- Remaining: Census (#368), low and high mood factors, Withdraw (#374), temperament slope (#378), tuning (#381); gated on honest mood (#179).

### #384 [OST-249] Naludel's partner bled out at 23:30 and at dawn Naludel went for berries: grief and anger never pick a who

- **partly** [high]. Epic: #424. Related: #386, #388, #392, #394, #396. Open PR: none.
- Evidence: Done pieces: grave visits (Goal::VisitGrave, crates/hf-sim/src/systems/decide.rs:3888-3900), grief seeks fellow mourners (decide.rs:2771-2810, D172/D175/D181), anger keeps its subject away (decide.rs:2800-2812, D127). No Goal::HaveItOut, no about_people helper, no griever_visits_the_grave or angry_one_avoids_or_confronts tests.
- Remaining: #386 measure, #392 HaveItOut, #394 tuning and band decision, the feelings-subject helper/Why naming, the two umbrella scenarios and probe.

### #388 [OST-251] Grief makes people talk less to everyone alike, instead of seeking those who share the loss

- **done** [high]. Epic: #384. Related: #394. Open PR: none.
- Evidence: crates/hf-sim/src/systems/decide.rs:2771-2810 raises Talk to 1+0.6*grief (cap 1.6) for a known fellow mourner or opinion > 0.6; accounts.rs:307 knows_fellow_mourner; tests/feelings.rs:1051 griever_seeks_one_who_also_grieves plus negative controls (answers the comment's paired control, D181). afeae2cc, #1591/#1621. BACKLOG: Landed, issue open for review (test not re-run: no cargo).

### #402 [OST-258] Industrious and lazy people work the same hours: personality explains 8% of who works and 4% of who sleeps

- **partly** [high]. Epic: #424, #830. Related: #404, #485. Open PR: none.
- Evidence: Done: Loiter floor, work_weight 0.4-1.9, cheer/stock/independence/order weights in the temperament factor (crates/hf-sim/src/systems/decide.rs:2857-2900; mind/dispositions.rs:240-290). Not done: SECURE_DAYS still universal 2.0 (decide.rs:48,2249), warm_gate has no disposition term (decide.rs:2323), eat and work-window thresholds universal (decide.rs:3042, 4226); no two_people_same_evening_differ test.
- Remaining: Personal work window, SECURE_DAYS, eat and cold thresholds, day-sleep threshold, the scenarios and the #404 guard/tuning census.

### #407 [OST-526] A healer anywhere in the valley takes a limb in the same tick, with nobody at the patient's side

- **partly** [medium]. Epic: none. Related: #413, #198. Open PR: none.
- Evidence: Behaviour and test are on main: crates/hf-sim/src/systems/health.rs:736-800 posts TakeLimb; systems/work.rs:207,609; tests/limbs.rs:603 the_healer_walks_to_the_patient_before_the_cut; ca129e73, FIXLOG 2026-12-18, D161. The measured point is unrecorded: no far_hands metric exists on main and the issue comment says the 700-day soak was not run.
- Remaining: far_hands['limb_taken']=0 on seeds 1-5 at 700 days and the before/after count (or drop that point, then it is done).

### #440 [OST-272] A lightning fire burned four and a half hours while the camp slept, and they rose at 06:00 to fight it

- **partly** [high]. Epic: #424. Related: #442, #444. Open PR: none.
- Evidence: Only arrival greeting (OST-275, crates/hf-sim/src/systems/decide.rs:517,630 back_in_sight) and answering a heard cry (OST-464, decide.rs:2035) interrupt. No Interrupt enum, no fire-in-sight or fight trigger in may_rethink (decide.rs:630), no hysteresis, no missed-moments census.
- Remaining: #442 census, interrupt plumbing with hysteresis, fire trigger, #444 fight/raider, long-leisure re-weigh, probe metric.

### #448 [OST-881] Newcomers arrive on one valley-wide roll at 07:00, from nowhere and for no reason

- **partly** [medium]. Epic: none. Related: none. Open PR: none.
- Evidence: docs/DECISIONS.md:185 D191 (commit 45a8d450) records option B with the 25% rate band, but its author is 'issue review' and its status is 'proposed', not the maintainer's answer. No D191/OST-881 entry in docs/history. systems/society.rs newcomers() is still the valley-wide roll (building it is the sibling item, not this issue).
- Remaining: Maintainer confirms D191 (accepted) and the change-log entry noting it.

### #487 [OST-311] Tables and stools are built and nobody sits at them: people eat standing where the food lies

- **partly** [high]. Epic: #829. Related: #256, #490, #491. Open PR: none.
- Evidence: Landed: houses::free_seat (houses.rs:1229), take meal to table (systems/act.rs:1183-1300), AteAtTable/AteWithoutTable (systems/strain.rs:36-53), seat comfort (systems/needs.rs:12-40, d04b5a8d), seats sized to household (systems/settlement.rs ~1084, FIXLOG 2026-12-07 OST-315). Not landed: a seated person is not drawn sitting (hf-godot/src/lib.rs:159-168 gives pose 5 only to eating animals/beast shapes). FIXLOG OST-1304 says the seeds 5/8 table cause 'is not measured here'; found no meals-at-table census result.
- Remaining: Seated drawing (#256); written answer for seeds 5/8; census on seeds 1-8 x 3 deities (>=50% meals at table, seat per sleeper in 80% of houses, starvation not higher).

### #492 [OST-316] A cramped, bare, cluttered hut and a roomy furnished house feel the same to sleep in

- **partly** [medium]. Epic: #829. Related: #493, #1649. Open PR: none.
- Evidence: All seven slices have code: Structure.quality (structures.rs:165-168), room_stats/impressiveness (houses.rs:1032,1053), graded sleep thoughts (systems/strain.rs:70-86), floor dirt (systems/movement.rs:61) and sweeping, better-room bed choice (systems/decide.rs:436-468), inspect room phrase (hf-godot/src/lib.rs:14-65,2255). FIXLOG OST-317: room thought on 79.9%/78.9% of bed nights (target 60%), mood within -0.1..+0.15. Found no recorded standard deviation of impressiveness.
- Remaining: Record the impressiveness spread (std dev >= 0.15) on seeds 1-8 at 600 days; then closeable. Dirt from meals inside (proposal text) is not in the landed OST-318 rule (mud only).

### #496 [OST-320] Leisure is gated and counted by hand-kept lists, so a new pastime would slip past the safety-first rule

- **partly** [high]. Epic: #836. Related: #497, #498. Open PR: #1559.
- Evidence: Slice 1 done: exhaustive Goal::is_leisure (systems/decide.rs:125, used at :2815; test :4746), BACKLOG.md:343-347, #1480. Not done: no Activity::leisure_class anywhere; examples/normal_person.rs still classes by variant; no all-variants guard test (no_pastime_or_chore_while_unsecured).
- Remaining: OST-321 classifier (#497), OST-322 guard test (#498), normal_person census after the cluster.

### #872 [OST-1561] Release epic, Windows workstream: production artwork, native checks and the Windows package

- **partly** [high]. Epic: #142. Related: #916. Open PR: none.
- Evidence: Issue body: shared fixes merged (#889, #1088, #886, #895, #896, #898, #1124) are ticked; every Windows queue box and native launcher/#1144 box is unticked. 2026-12-18 comment: remaining gates need a native Windows x64 host, GPU, cleared art and signed channel. Nothing in the repo records a Windows verdict.
- Remaining: Production art, package proof, clean-profile install, save/close/recovery, launcher/updater, native launcher checks, GPU benchmark, release verdict linked from #142.

## pri:high: still open

| Issue | Confidence | Epic | Note |
|---|---|---|---|
| #43 | high | #833, #39 | crates/hf-sim/src/deity.rs:35-48 Trigger has only Plenty/Hardship/Killing/LongQuiet/SiteHunger/SiteFat; no Recovery; crates/hf-sim/tests/pacing.rs has no aun_answers_a_recovery_with_relief. |
| #44 | high | #833, #39 | crates/hf-sim/src/engine.rs:126-154 rates() has no recovering parameter; crates/hf-sim/src/systems/society.rs:89 still clamps food factor at 0.15; quiet_until is never set or read; test newcomers_come_after_a_crisis_under_aun absent. |
| #53 | high | #834, #52 | godot/scripts/main.gd:2328-2357 People panel fills only from sim.people(); no Remembered tab, no the_dead bridge function in crates/hf-godot/src; test_people_panel_remembered_tab absent from tools/gd_test.gd. No open PR despite BACKLOG 'Claimed'. |
| #56 | high | #834, #52 | No biography bridge function in crates/hf-godot/src (grep view::biography/life_chapters: none); inspect shows only 'before the portal' (lib.rs:2061-2110, main.gd:2866). OST-138 landed (bd01c6c4), used only by Legends person pages (view/legends.rs:551). |
| #64 | high | #834 | Only the older card: godot/scripts/main.gd:3404-3413 shows sim.ending() once; crates/hf-sim/src/systems/moving.rs:659-672 ending() is one line per community. No view::epilogue, no ending screen, no 'new valley' control. |
| #84 | high | #80 | crates/hf-sim/src/deity.rs:35-48 has no Devotion or Neglect and notice() reads no faith data; tests aun_notices_a_lapsed_observance / a_deity_outside_its_domain_does_not_answer absent from tests/pacing.rs. |
| #163 | high | #157 | No VisitedGrave or Remembered event kinds in crates/hf-sim/src/events.rs; view/why.rs, narrate.rs and hf-godot have no 'mourning' line (only the activity label, colonies.rs:68); inspect_names_who_they_mourn absent. |
| #169 | high | #832 | crates/hf-sim/src/mind/telling.rs:34-37 What has only Technique and LookAlike; social.rs:96-110 has no tell_lesson; test a_lesson_is_told_and_kept_with_its_teller not found. No open PR despite BACKLOG 'Claimed'. |
| #198 | high | none | crates/hf-sim/src/systems/decide.rs ~3470-3525: tend patients still require p.body.needs_care() && p.tended_until < now; no Activity::Down anywhere in src; no bodies::kin_come_to_one_who_is_down on main. PR #1506 is open and unmerged. |
| #201 | high | #319 | No core_shifts/CoreShift/EventKind::Changed in crates/hf-sim/src; docs/design-dispositions.md:43 'Long-term change to a core value is not implemented'. |
| #204 | high | #838 | crates/hf-sim/src/justice.rs:573-575 still calls judge_all at 18:15; no EventKind::Hearing / judge_ready. D140 (accepted) amends D48 along the same lines. PR #1386 is open. |
| #231 | high | #832 | No flux_foul / flux_foul_repeat metric in crates (only ice_* keys in crates/hf-sim/src/view/alive.rs:502,1623); no DECISIONS row or table for the lesson factors. |
| #264 | high | #251, #830 | crates/hf-sim/src/mind/thoughts.rs:147-192 still LostSomeone -0.6/7d, SawDeath -0.2/2d, Masterwork 0.5/15d, BroughtBack -0.3/30d, AteWell 0.15, SleptInBed 0.1, Hungry flat -0.25 (strain.rs:540); needs.rs:250 THOUGHTS_IN_MOOD = 0.8; no partner_loss_outweighs_a_week_of_good_meals test. |
| #270 | high | #260 | No SetAside event or goal and no hoard observer in crates/hf-sim/src/social.rs (only the unrelated GrudgeSetAside); no test a_hungry_neighbour_who_sees_food_set_aside_thinks_worse_of_them. |
| #271 | high | #830 | crates/hf-sim/src/view/alive.rs has only grief_drop_2d/10d/days; no repair_gap_days, grave_visits_40d or close-friend curve; no alive_scenarios::mourning_keys_on_partner_dies. |
| #317 | high | none | No mind/interactions.rs, EventKind::Interacted or because field on main. PR #1514 is open and unmerged; the issue comment describes the branch, not main. |
| #319 | high | #424 | No core_born / CoreShift / Changed in crates/hf-sim/src/; docs/design-dispositions.md:43 says long-term core change is not implemented. |
| #332 | high | #319 | No core shift function or Changed event in crates/hf-sim/src/; systems/strain.rs observe applies no disposition change; no dispositions::the_night_the_wolf_came_leaves_them_warier. |
| #336 | high | #325 | crates/hf-sim/src/systems/feel.rs:129-135 grieve() still gives 0.3+0.5*opinion to anyone with opinion > 0.3, with no tie-kind branch; no tests/feelings.rs::a_friend_grieves_more_than_an_acquaintance. BACKLOG says Claimed (OX), PR pending; no open PR. |
| #351 | high | #349 | No Comfort interaction, Consoled bond or resolve_comfort anywhere in crates/hf-sim/src/ (no mind/interactions.rs; grep of social.rs, act.rs, thoughts.rs); no tests/social.rs::a_friend_comforts_the_grieving. |
| #357 | high | #349 | No Interaction::Joke, resolve_joke or Laughed bond in crates/hf-sim/src/; no a_joke_lands test. Cheerfulness only weights how readily a Talk is chosen (decide.rs temperament, cheer_weight, #1760), not what happens in it. |
| #360 | high | none | docs/reviews/ does not exist, so no mood-cue shots or numbers. The cue itself is drawn (godot/scripts/render/illustrated_person.gd mood_band). docs/BACKLOG.md OST-845: Ready, released 19 Dec, needs a screen and real hardware. |
| #381 | high | #365, #830 | Nothing to tune: spirits is fixed at 1.0 (crates/hf-sim/src/systems/decide.rs:2856); no mood-fifth table, FIXLOG entry or DECISIONS row. |
| #386 | high | #384 | No mourner_talk_h, mourner_work_h, mourner_alone_h, quarrel_rejoin_share or grave_visits_40d anywhere in crates/hf-sim src, tests or examples; view/alive.rs has only the grief_drop/grief_days keys (:1369); no grief_section_counts_a_mourner test. |
| #404 | high | #402, #830 | No temperament_never_starves_anyone test in crates/hf-sim/tests; no seeds 1-8 R2/quartile table or tuning FIXLOG entry against these targets. Its threshold slices are not on main (see #402). BACKLOG says Ready. |
| #410 | high | none | crates/hf-sim/src/systems/life.rs:483-510 give_ring still takes a Jewel within 45 tiles of home and sets it Held(receiver) at once; no ring_for field or a_ring_is_given_hand_to_hand test. PR #1525 is only a claim. |
| #413 | high | none | crates/hf-sim/src/conditions.rs:850-890 unbinding() removes the condition directly with no awake, distance or path check; no DesignationKind::Unbind. Its dependency OST-526 is now on main, so it is unblocked. |
| #443 | high | #79 | crates/hf-sim/src/view/director.rs:149-156: observe() still keeps an event only 'if let Some(p) = e.at' and takes no home_of argument; systems/life.rs:699-700 die_away still has no place; no word_of_a_death_on_the_road test or 'word came' camera reason anywhere. The OST-161 dependency has code on main (view/camera_miss.rs, 43e90d14), so BACKLOG's 'waiting' may be stale. |
| #467 | high | #836 | crates/hf-sim/src/mind/leisure.rs:10-15: Pastime has only Stroll and data/peoples/leisure.toml has one row, so the tuning and census targets cannot be met; tolerance_moves_people_between_kinds and two_people_same_place_different_days do not exist in crates/. |
| #469 | high | #836 | crates/hf-sim/src/mind/leisure.rs:10-15: no FishForPleasure variant; no crates/hf-sim/tests/leisure_solo.rs. |
| #481 | high | #836 | No PlayAtWork pastime (mind/leisure.rs:10-15) and no Agent.watched work-kind field; systems/childhood.rs:44-100 watches and practises but keeps nothing for later. ef3acff4 released the claim until the pastime activity exists (abcf64c4). |
| #482 | high | #836 | Only Stroll exists (mind/leisure.rs:10-15); data/peoples/leisure.toml has no Play rows to tune; depends on #481, which is open. |
| #518 | high | #831 | crates/hf-sim/src/aims.rs:76-100: AimState is Active/Met/Expired only; no Thwarted, no AimThwarted event, no aims_observe stage (systems/mod.rs:62 has only the daily 'aims' step); no tests/aims_outcomes.rs. |
| #524 | high | #832 | crates/hf-sim/src/fish.rs:142-160: ice roll is still 0.01 and always pushes WentThroughIce{survived:false} then life::die. fears.rs and learn.rs already handle survived=true, but nothing emits it. No survival tests in tests/fishing.rs. |
| #528 | high | none | No CustomKind::Commemoration or Commemorated event anywhere; systems/culture.rs:941-970 still forms RestDay from a death, observe_rest_days :1063 and rest_day_for :1134 unchanged. The OST-536 telling it depends on is on main (D126). |
| #572 | high | #832 | FearOf::Fire is defined (mind/fears.rs:19) but nothing forms it: fears.rs observe() reads only WentThroughIce (fears.rs:28-33), and lean_for_order (fears.rs:135-146) affects only Fish orders; no Respond factor. No burn test in tests/fears.rs. |
| #578 | high | none | No house_owners field and no claims.rs anywhere in crates/hf-sim; Inherited is used for items only (legend.rs). The prerequisite ownership list is not on main. |
| #984 | high | none | docs/BACKLOG.md:3929-3933 (OST-544) still says 'Unchanged or lower on seeds 1-4' is not met and tracks it here; no newer per-seed measurement or restated criterion in BACKLOG, DECISIONS or docs/history; issue has no comments. |
| #985 | high | none | docs/BACKLOG.md:3951-3957 (OST-547) still says 'neither worse' is not established and tracks it here; no newer measurement or owner restatement in BACKLOG, DECISIONS (D103 is the mechanism only) or docs/history; issue has no comments. |

## pri:med: findings other than plain open

### #19 [OST-102] Wants met and lost would read as machinery if every one hits the feed: narrate them and compress repeats

- **partly** [medium]. Epic: none. Related: none. Open PR: none.
- Evidence: AimTaken narrated (crates/hf-sim/src/view/narrate.rs:999; aims.rs:390-405). No AimMet/AimThwarted/AimGivenUp/LetItGo events; only a deadline+1 day repeat guard under policy.ambitions; neither named test exists.
- Remaining: Met/thwarted/given-up/let-go events and lines, 10-day repeat suppression, two tests, <=5% Notable measure

### #40 [OST-123] The sim never notes when a crisis is over, so nothing can give the valley a breather after one

- **partly** [high]. Epic: #833. Related: #39. Open PR: none.
- Evidence: crates/hf-sim/src/storyteller.rs:196-233 sets last_crisis_end on a costly hostile BandLeft and SiegeLifted/HostSated; test crates/hf-sim/tests/storyteller.rs:326 a_crisis_end_is_recorded covers the acceptance. D184 sets the loss threshold.
- Remaining: Only the proposal trigger "third non-old-age death within 3 days" is absent (deaths feed tension only); Routed has no arm of its own. Add it or narrow the issue, then close

### #52 [OST-135] The dead vanish from every list, and no one's life story is ever shown

- **partly** [high]. Epic: #834. Related: #53, #56, #57. Open PR: none.
- Evidence: crates/hf-sim/src/view/biography.rs:58 biography() with fold (line 111) and chapters (bd01c6c4); crates/hf-sim/examples/biography_census.rs exists. No the_dead() or biography bridge/Life section in crates/hf-godot or godot/scripts.
- Remaining: the_dead() read and Remembered tab (#53), Life section (#56), grave link (#57), seeds 1-8 census result

### #70 [OST-153] A long-run check prints PASS with no word about whether the people are alive

- **done** [high]. Epic: none. Related: #1185, #14. Open PR: none.
- Evidence: --alive on soak (crates/hf-cli/src/main.rs:111-114), alive_observe (main.rs:1806), ALIVE lines with target ok/below (hf-cli/src/alive_output.rs:27-42), ALIVE_TARGETS (view/alive.rs:735), test soak_alive_prints_every_key (main.rs:2306), README.md:65 and docs/REFERENCE.md:204.

### #72 [OST-156] The tool that found the mood pin is never built by CI so it will rot, and long runs cannot pick a deity

- **partly** [high]. Epic: none. Related: #14. Open PR: none.
- Evidence: soak --engine done (hf-cli/src/main.rs:108-109); run4.sh takes SEEDS and writes alive.txt (tools/soak/run4.sh). No examples/alive_probe.rs and no tools/soak/life.sh.
- Remaining: alive_probe.rs with its CSVs, life.sh, the 5 600 size/equality check

### #74 [OST-158] A change that pins everyone at +1.00 again or brings back standing about would pass CI

- **partly** [medium]. Epic: none. Related: #76. Open PR: none.
- Evidence: crates/hf-sim/tests/alive_lint.rs: three 30-day runs with ALIVE_GATES on standing/unreadable/work (lines 43-64, test at 105) and thread-independence test (151). No repeat7/quiet_max/routine_memory or traits_shown gates.
- Remaining: Those extra gates, the ratchet rule (#76), the deliberate-regression check

### #76 [OST-160] Nothing says when an alive gate must tighten, so each gate keeps guarding only today's bad numbers

- **partly** [medium]. Epic: none. Related: #74, #71. Open PR: none.
- Evidence: crates/hf-sim/tests/alive_lint.rs:3-7 header says an improving change should lower the table. No rubric file, no loosening/dating/review rule, no project-rules line (no hit for ALIVE_GATES outside the test).
- Remaining: Full three-part rule written in rubric/test header/project rules

### #77 [OST-161] Nobody can tell how often the camera is looking where something notable just happened

- **partly** [medium]. Epic: none. Related: none. Open PR: none.
- Evidence: glance_eventful and test glance_sees_a_fresh_event on main (crates/hf-sim/src/view/alive.rs:1295-1310; crates/hf-sim/tests/alive_report.rs:2816; 43e90d14, #1485). The named acceptance test exists, but the denominator counts every sample (alive.rs:1309; hf-cli/src/main.rs:1828-1832), not samples with someone awake in frame.
- Remaining: Count only samples with an awake person in frame, with a paired test; or narrow the issue and close

### #100 [OST-503] Hunters chase deer nobody has seen, miners dig for veins nobody found, and people leave alone for no reason

- **partly** [high]. Epic: none. Related: #236. Open PR: none.
- Evidence: examples/planner_census.rs exists; "be alone" now comes from what weighs on the person (crates/hf-sim/src/journeys.rs:20-28,80-93). Hunts still take any animal within 60 tiles (crates/hf-sim/src/systems/settlement.rs:1477-1500); nearest_face_of (2227) ignores explored; WHY still holds "to ask after the ones still missing" and the 1/120 roll (journeys.rs:21,94-108).
- Remaining: Seen-only hunts and mining, companion-loss-only asking, trade with a load, retire the roll (#236), done-when census

### #102 [OST-504] Nobody feels the ground underfoot or improves it: a ford waded daily is never bridged, and a wader is drawn dry

- **partly** [high]. Epic: none. Related: #428, #431. Open PR: none.
- Evidence: Crossing census (examples/crossing_census.rs) and wading thoughts WadedCold/SplashedThrough (crates/hf-sim/src/mind/thoughts.rs:138-139; systems/movement.rs:117-124) on main. No snow/mud feeling, no mud churn, no crossing structure, no water depth on the drawn person (only inspector, crates/hf-godot/src/lib.rs:2949).
- Remaining: Mud/snow feelings, churn, crossing build and planner, plank way, sunk wader, flood washout, 300-day check

### #114 [OST-600] Chairs, shelves, crates, cooking pots, fence posts and furnaces are never built, while food rots on the ground

- **partly** [high]. Epic: none. Related: #733. Open PR: none.
- Evidence: CookingPot is now posted (crates/hf-sim/src/systems/settlement.rs:~1596-1635); spoil.rs:31 reads Crate. No rule posts Crate, Shelf or Chair; FITTINGS still maps Chair to Stool (items.rs:92); FencePost/Furnace not retired. D193 (proposed) keeps four and retires two.
- Remaining: Crate, shelf and chair rules, pot meal quality, retire fence post/furnace, census

### #147 [OST-359] A lean-to someone built for themselves would go to whoever reaches it first that night: make it theirs

- **partly** [high]. Epic: none. Related: #160. Open PR: none.
- Evidence: crates/hf-sim/src/systems/work.rs:1653-1668 gives a finished sleeping place its order owner; decide.rs:~3590 weights own bed 1.3. Nothing lowers the score of another's bed; test a_lean_to_is_its_builders_bed_and_others_do_not_take_it absent.
- Remaining: Others avoiding the owned bed (#160), named test

### #160 [OST-362] People pass their own bed for a nearer free one, and lie in others' beds

- **partly** [high]. Epic: none. Related: #147, #156, #152. Open PR: none.
- Evidence: crates/hf-sim/src/systems/decide.rs:3570-3595: own bed x1.3 and kept in the shortlist; no 0.25 for another living owner's bed; named tests absent. D199 (proposed) sets 1.5 / 0.25.
- Remaining: 1.5 weight, 0.25 last-resort for others, two tests, census

### #187 [OST-469] People stand about in the rain until they are cold enough to need a fire

- **partly** [medium]. Epic: #185. Related: none. Open PR: none.
- Evidence: Generic cover-seeking exists: crates/hf-sim/src/systems/decide.rs:3238-3255 sends a wet, exposed person to nearby_cover (decide.rs:2201) as Goal::Warm, under policy-v5 worlds (houses.rs:584). No rain_liking anywhere, so no personality split.
- Remaining: Rain block weighted by rain_liking (OST-468), named test weather_events.rs::those_who_mind_the_rain_go_under_a_roof, census check. Maintainer may want to retitle: the headline complaint is partly answered.

### #196 [OST-476] Someone covered in small wounds is no shorter-tempered than someone with a single scratch

- **done** [high]. Epic: none. Related: none. Open PR: none.
- Evidence: crates/hf-sim/src/mind/dispositions.rs:157-182 felt_pain reads Body::pain_tended in expressed and surface_traits; crates/hf-sim/src/body.rs:421-435; tests/dispositions.rs:106 many_small_wounds_irritate_like_one_big_one; 9d6c7835; D177; FIXLOG 2026-12-20. The comment's ask to count departures/deaths is in qa_1026.rs (229d919c).
- Remaining: Only the comment's optional multi-seed first-week retention comparison was not found recorded.

### #210 [OST-486] A person's strongest thought is never shown: not over their head and not in the inspect panel

- **done** [high]. Epic: #207. Related: #214. Open PR: none.
- Evidence: crates/hf-godot/src/lib.rs agent_row appends thought_cue (field 26, \|weight\|>=0.25, doc at :3886); test agent_row_carries_strongest_thought :4958; godot/scripts/world_view.gd:9 AGENT_STRIDE 27; main.gd:2858 shows thoughts in inspect; 6742d0e9 (PR #1438).

### #213 [OST-488] From any distance the colony is a crowd of identical figures: nothing under them shows how they feel

- **done** [high]. Epic: #207. Related: none. Open PR: none.
- Evidence: godot/scripts/render/entity_layer.gd:225-241 mood mark with 4 colours and band-5 pulse; persist.gd:18 mood_cues; main.gd:4021-4024 checkbox; tools/gd_test.gd:363 test_mood_pip_colour_by_band (covers hide); ca270495 (PR #1441); FIXLOG 2026-12-15. The 1x shot was not checked.

### #225 [OST-496] Curious people wander and sociable people talk, but six of eight dispositions change nothing a watcher sees

- **partly** [high]. Epic: none. Related: #224, #14. Open PR: none.
- Evidence: OST-497 answered (docs/history/FIXLOG.md 2026-12-07, examples/work_supply.rs: cause is decision, not supply); read map in docs/design-dispositions.md:74-165. But no traits_shown or mood_behaviour_gap anywhere in crates/, although that slice is ticked.
- Remaining: traits_shown and mood_behaviour_gap keys, baseline reporting them per seed/deity (#14); tick the OST-497 slice.

### #240 [OST-525] Six people put on new clothes at 05:00 at six places, one of them two levels down: walk to the set and put it on where it lies

- **partly** [medium]. Epic: none. Related: none. Open PR: none.
- Evidence: Behaviour is on main: crates/hf-sim/src/systems/life.rs:39-200 posts TakeUp and dresses at the set; tests/legend.rs:1132 new_clothes_are_put_on_where_the_set_lies; 793285ce; FIXLOG 2026-12-15. No far_hands metric exists in the code.
- Remaining: Only the measured point far_hands['clothes']=0 on seeds 1-3 (unrecorded). Drop it and this is done.

### #246 [OST-810] People in an observance ring, at a shrine, at a meeting or on high ground in a flood read 'resting a moment'

- **done** [high]. Epic: #837. Related: none. Open PR: none.
- Evidence: Stay reasons set at observances.rs:170, pilgrimage.rs:234, heresy.rs:244/268, societies.rs:117, systems/hazards.rs:953, opening.rs:327, threat.rs:869, siege.rs:29, nemesis.rs:208; Activity::Loitering is built only at decide.rs:1275; tests/activity_reasons.rs:243 an_observance_ring_reads_at_observance; 65f9bcd3 (PR #1318).

### #258 [OST-210] A good meal every day feels as good on the hundredth day as on the first

- **done** [high]. Epic: #179. Related: #248. Open PR: none.
- Evidence: crates/hf-sim/src/mind/thoughts.rs routine() :221, held_since :357, habituation :394-410; tests/mood.rs:605 a_good_meal_every_day_wears_off and :640 the_first_bed_after_rough_nights_feels_good; c9f9d747; FIXLOG 2026-12-08 records before/after thoughts term (-0.001 to -0.124, seeds 1-8).
- Remaining: Balance follow-up is #248.

### #273 [OST-382] Treasured things barely matter: an heirloom from a dead partner is loved no more than a store tool

- **partly** [medium]. Epic: #424. Related: #364. Open PR: none.
- Evidence: Slices are in the code and their issues are no longer open: legend.rs:264-308 (heir's keepsake stays cherished, own fine work cherished), life.rs:506-516 (gift ring cherished), OST-383 coat (tests/legend.rs:774-1062), legend.rs:443-470 lost_treasure weighting, moods.rs:358-374 (maker keeps figure), decide.rs:300-320 fetch_treasure (D163, D169), view/items.rs:10 'treasured' label, examples/possessions_census.rs.
- Remaining: Acceptance probe not found recorded: seeds 1-8, 600 days, >=60% of heirlooms still with an heir after 50 days and >=1 heirloom LostTreasure per seed (FIXLOG 'nothing counted what becomes of heirlooms' adds the census, gives no result). Inspect says it is treasured/heirloom but only partly says why.

### #290 [OST-220] A feeling can only be about a person, and choices ignore whom it is about

- **partly** [medium]. Epic: #424. Related: #293, #297. Open PR: none.
- Evidence: crates/hf-sim/src/mind/feelings.rs:51-61 still `about: Option<AgentId>`, cap 8; mind/memory.rs Subject has only Person/Place/Food/None. One piece exists: decide.rs lean reduces Talk by anger toward that person (OST-252, D127), and OST-251 shared-grief Talk arm.
- Remaining: Item/Community subjects, object field, producers filling it, contagion passing it, fear of a place; 80% object-carrying measure on seeds 1-8.

### #293 [OST-221] Anger at one neighbour makes a person less willing to talk to everyone

- **partly** [high]. Epic: #290. Related: none. Open PR: none.
- Evidence: Anger-at-that-person on Talk is done: decide.rs lean, `Goal::Talk(o,_)` uses feelings.toward(Anger,o) (D127); general anger does not touch Talk. But decide.rs:2781 Confront/Avenge still use anger/fear of any object, Wander uses general fear, Talk has no fear_of(with).
- Remaining: Confront/Avenge keyed on target, fear_of partner, place fear on destinations, the two named tests, 15% talk/quarrel measure.

### #320 [OST-400] When someone comes home after weeks away, nobody who missed them is glad

- **partly** [medium]. Epic: #311, #424. Related: none. Open PR: none.
- Evidence: The headline is partly answered by OST-275: decide.rs:3721-3735 and ~841-865 send those who hold them dear to greet a returner ('went to greet X, back from the road'). No ThoughtKind/EventKind Reunited; strain.rs:126-136 PartyHome still for community members; Longing (social.rs longing()) is not removed on return, only expires.
- Remaining: Reunited thought and event, removal of Longing, met stamp, test a_return_is_greeted_by_those_who_missed_them.

### #396 [OST-255] On raid days people wander off almost as much as on calm days: fear and awe never pull them anywhere

- **partly** [high]. Epic: none. Related: #398, #400, #290. Open PR: none.
- Evidence: Only the census slice landed (examples/fear_census.rs, table on 8 seeds in comment). feelings.rs:56 about is still Option<AgentId> (no place subject); crates/hf-sim/src/systems/decide.rs lean only Wander 1-0.3fear, Study +0.4awe; Goal::Revisit is the old-camp aim, not awe.
- Remaining: Place subjects (OST-220), fear pull home/company/shelter, place_multiplier, awe revisit, OST-257, two scenario tests, raid-day metric.

### #398 [OST-256] No census measures how far people stray from home on raid days

- **done** [high]. Epic: #396. Related: none. Open PR: none.
- Evidence: crates/hf-sim/examples/fear_census.rs:1-90 (threat vs other days, distance, wandering, alone); tests/pipeline.rs:93 fear_census_runs; 5a3c1aff; 8 seeds x 300 days table posted as a comment on OST-255 (#396).

### #412 [OST-262] An early riser cannot get up before 06:00: the wake rule uses one clock for all

- **done** [high]. Epic: #406. Related: #416, #425. Open PR: none.
- Evidence: time.rs:105 rest_time_for; agents.rs:531 rest_time_at used by act.rs ~:518 wake rule; tests/night_sleep.rs:429 early_riser_is_up_before_the_rest; train 7 (#1641, 217a612f); D174 accepted by D190. The successor row is D174.

### #414 [OST-866] Nobody can tell without watching footage how many people in a glance are visibly busy

- **partly** [high]. Epic: none. Related: #14, #77. Open PR: none.
- Evidence: Done: READABLE (view/alive.rs:221, OST-867), soak director (OST-868, hf-cli main.rs ~:1831), observe_glance with glance_eventful (alive.rs:1295, OST-161). No glance_readable/glance_standing keys (FIXLOG 2026-11-24 says they come later).
- Remaining: Classify people in the director's frame: glance_readable, glance_standing, and include in OST-154 baseline.

### #416 [OST-263] A late sitter still leaves the hearth at 21:00 and lies down with everyone else

- **partly** [high]. Epic: #406. Related: #412. Open PR: none.
- Evidence: choose and secured use the sleeper's own night (crates/hf-sim/src/systems/decide.rs:2247-2251; 7d85b960). Hearth still gated by HEARTH_HOURS 18..21 (crates/hf-sim/src/systems/decide.rs:3850; culture.rs:52); no late_sitter_stays_at_the_hearth test.
- Remaining: Extend the hearth hours by a positive offset and add the test.

### #422 [OST-265] Nobody is ever described as an early riser or one who keeps late

- **done** [high]. Epic: #406. Related: none. Open PR: none.
- Evidence: mind/dispositions.rs:132-143 adds 'early riser'/'keeps late' at \|offset\|>=1 with salience \|offset\|/2, sorted and truncated to 5; tests/dispositions.rs:242 rhythm_shows_as_a_surface_trait; bdb9ed44.

### #425 [OST-266] The written rules still say everyone rests at one rate and sleeps until 06:00, though people now have their own rhythms

- **partly** [high]. Epic: #406. Related: #416, #419. Open PR: none.
- Evidence: docs/TIME.md Rest row already states the personal -2..+1.5 h window; D174 (accepted via D190) supersedes D73's 06:00. No tuning table, per-person need still unused (#419).
- Remaining: night_awake run on seeds 1-8, tune offset/need ranges, TIME.md 6.5-9 h, FIXLOG; waits on #416, #419.

### #428 [OST-534] Wading a cold ford is nothing to anyone, child or grown

- **partly** [medium]. Epic: none. Related: #431. Open PR: none.
- Evidence: underfoot_liking (mind/dispositions.rs:47), WadedCold/SplashedThrough (mind/thoughts.rs), systems/movement.rs:116-124, tests/feelings.rs:832, FIXLOG 2026-12-15, #1428. No traits_shown before/after or share-of-waders figures found; examples/crossing_census.rs counts no thoughts; BACKLOG still 'In review'.
- Remaining: Only the measurement: traits_shown before/after and share of waders holding each thought.

### #429 [OST-267] People spend 1% of their hours working and 1% talking, and nobody knows which of four causes it is

- **partly** [high]. Epic: none. Related: #434, #402. Open PR: #1793.
- Evidence: Slices done: OST-268 (view/day_shape, examples/day_shape/orders.rs), OST-270 and OST-271 (FIXLOG; examples/day_shape/talks.rs); day_shape #926. OST-269 census absent; talk length still fixed 6 min (crates/hf-sim/src/systems/decide.rs:1047). Dominant cause not named.
- Remaining: OST-269 gate/winner table (#434), talk-length slice, name the dominant cause and file follow-ups.

### #441 [OST-876] Nobody goes after someone carried off; kin can only wait for the captor to let them go

- **done** [high]. Epic: none. Related: #143. Open PR: none.
- Evidence: docs/DECISIONS.md:182 D188 (maintainer, accepted, 2026-12-21) records option 1 amending D47 for #441; this slice has no code. Build is tracked as OST-516 (#143).

### #449 [OST-882] The weather has no memory: a dry week makes the next day no likelier to be dry

- **partly** [medium]. Epic: none. Related: none. Open PR: none.
- Evidence: docs/DECISIONS.md:186 D192 picks option A (weather is saved state) but is 'proposed' by 'issue review', not the maintainer's answer; D190 does not accept it.
- Remaining: Maintainer acceptance of D192 and the change log entry.

### #490 [OST-314] Sitting down rests no one: comfort only comes from a bed and a good meal

- **done** [high]. Epic: #829. Related: none. Open PR: none.
- Evidence: systems/needs.rs:15-45 seat_hours (Stool 12h, Chair 8h; Eating, AtHearth, Warming) replaces awake decay; tests/furniture.rs:340 sitting_on_a_stool_restores_comfort; commit d04b5a8d; FIXLOG 2026-12-15 (OST-314, #490). Leisure arm deferred by the issue's own review note

### #512 [OST-336] The Why? view of a choice never shows what the person themselves wants

- **partly** [medium]. Epic: #831. Related: #513, #514, #567. Open PR: none.
- Evidence: Opt-in enhanced policy already adds a bounded per-option aim term (systems/decide/deliberation.rs evaluate, terms[0]) shown in Why? (decide.rs ~763, rules.gd:619). Baseline default has none
- Remaining: No aims::lean stub or why_lens aim column; tests absent. Rescope against the deliberation term

### #513 [OST-337] Someone who wants a bed of their own spends their spare hours like everyone else

- **partly** [medium]. Epic: #831. Related: #512, #507. Open PR: none.
- Evidence: deliberation.rs relevance(): (OwnBed, Work) lifts sleeping-place builds, bed frame, planks, chop/haul; Household lifts any roof/wall. Only with policy.ambitions (opt-in, D128)
- Remaining: Household-house walls only, the named tests, lifted-goal hours in alive report; nothing under default policy

### #514 [OST-338] Nobody seeks out the one they are sweet on

- **partly** [medium]. Epic: #831. Related: #512. Open PR: none.
- Evidence: deliberation.rs: (Win(x), Talk\|Tend x) +0.7; decide.rs ~3761 lets Win holders seek x. Only with policy.ambitions (D128)
- Remaining: Gather x1.3 near x, named tests, seeds 1-4 Talked ratio

### #567 [OST-558] A grudge holder tends and chats with the one they mean to get even with

- **partly** [medium]. Epic: #831. Related: #568. Open PR: none.
- Evidence: deliberation.rs: (GetEven(x), Talk x) is -0.85 when opinion<0, only under policy.ambitions (D128); no term for Goal::Tend
- Remaining: Damp Tend, apply under default policy or decide not to, named test

### #568 [OST-559] Two who bear a grudge against each other talk as amiably as anyone and quarrel no more often

- **done** [high]. Epic: #831. Related: none. Open PR: none.
- Evidence: systems/act.rs ~604-618 adds 0.3 per side holding GetEven before quarrel_chance (cap 0.8, same stream); tests/aims_pursuit.rs:181; FIXLOG 2026-12-18 records seeds 1-4 census (examples/get_even_census.rs): no GetEven wants formed

### #1090 [OST-1569] A hurt arm, a bandage or a scorched coat is not shown as the same event on the map and in the portrait

- **partly** [medium]. Epic: #733. Related: #197, #837. Open PR: none.
- Evidence: crates/hf-godot/src/character.rs:200-220 projects part-keyed wounded/treated/lost/replaced/scarred; godot illustrated_person.gd state()/_mark/_arm draw side-aware wrap and absent arm; same figure for map (entity_layer.gd:635) and portrait (portrait.gd:74)
- Remaining: Garment/item damage (tear vs wear, scorch) stored per item and surviving transfer; incident/history link; internal-injury view; acceptance fixtures and captures

## pri:med: still open

| Issue | Confidence | Epic | Note |
|---|---|---|---|
| #14 | high | none | No docs/soak/ directory on main; no alive-<date> table anywhere. tools/soak/run4.sh now takes SEEDS and collects ALIVE lines, so the tooling prerequisites exist. |
| #18 | medium | none | No a_hard_life_does_not_flatten_a_person in crates/hf-sim/tests/dispositions.rs; no recorded tuning table or D-row for disposition shift caps found. |
| #21 | high | none | No TookUp event in crates/hf-sim/src/events.rs; adopting a suggestion pushes no line (only SurvivalOrder on fallback, systems/settlement.rs:3960-3990; projects give a "Proposed" line, narrate.rs:1141). Named test absent. |
| #22 | medium | none | Planner sections still post without a proposer (e.g. hunts crates/hf-sim/src/systems/settlement.rs:1455-1505). D137 covers building suggestions only (suggest_building, settlement.rs:136). No per-section follow-up slices found among open issues. |
| #24 | high | none | No TieFormed/TieEnded in crates/hf-sim/src/events.rs; test a_close_friendship_is_told_once absent. |
| #25 | high | none | No romance value, Courting or CourtshipEnded anywhere in hf-sim/src (grep); test absent. |
| #26 | high | none | crates/hf-sim/src/justice.rs:702 still liked = judge.opinion_of(acc.of) >= 0.0; no standing(); social.rs:22 reputation() is used only for quartiles (social.rs:91). Test absent. |
| #37 | high | #833 | No TributeDemanded/Paid/Refused or Band demand field in hf-sim/src; test a_tribute_envoy_asks_and_is_answered absent. |
| #57 | high | #834 | No grave_of in crates/hf-godot/src or "Read their life" in godot/scripts; neither named test exists. |
| #68 | high | #834 | godot/scripts/main.gd:3406-3414 only sets ending_shown; it is reset only on world reset (main.gd:762). No branch for ending() returning "" and no test_ending_resets_when_people_return. |
| #71 | medium | none | No docs/reviews/ directory and no rubric_lists_every_key_with_the_same_target in crates/hf-sim/tests/alive_report.rs; nothing include_str!s a doc to compare with ALIVE_TARGETS. The targets document is now docs/NORTH-STAR.md (view/alive.rs:728), so the test should point there. |
| #81 | medium | none | crates/hf-sim/src/expedition.rs:386-390 still has the inline 0.25/0.12/0.06 danger; no road_roughness_is_one_table test and no DECISIONS/FIXLOG entry on roughness found. |
| #85 | high | none | accounts::Grave (crates/hf-sim/src/accounts.rs:172-184) has no tended field; no UntendedGrave trigger in deity.rs; neither test exists. D189 (accepted) confirms Aun should notice the untended dead. |
| #90 | high | none | No romance value in hf-sim/src (grep); tests/romance.rs absent. |
| #92 | high | none | Parted::Separated exists (crates/hf-sim/src/agents.rs:61-66) but nothing produces it (only view/legends.rs:466 reads it); no partings step, no Parted event; test absent. |
| #93 | high | none | No affair/secret courting or Jealousy/Betrayed thought (events.rs:1131 Betrayed is the secret-society one); test absent. |
| #94 | high | none | No partings/jealousy/affair keys in crates/hf-sim/src/view/alive.rs; the systems it measures do not exist. |
| #99 | high | none | crates/hf-sim/src/justice.rs:~747-775: only a wrong verdict turns people on the judge; a non-pardon cools kin toward the accuser only (#1807). No Torn thought; test absent. |
| #101 | high | none | No WentIntoExileWith/StayedBehind events; justice::exile moves only the sentenced; test a_partner_may_follow_into_exile absent. |
| #105 | high | none | No exile-reaction keys (re-pair delay, followers, grudge vs judge) in crates/hf-sim/src/view/alive.rs; depends on unbuilt #99/#101. |
| #113 | high | none | No "child of our own" AimKind (crates/hf-sim/src/aims.rs:27-50); no Childless thought; test absent. wants_children exists (systems/life.rs:558). |
| #118 | high | none | No mind/regard.rs, Deed or Regard in hf-sim/src; test absent. |
| #122 | high | none | No tell_regard in crates/hf-sim/src/social.rs; no regard store (see #118); test absent. |
| #126 | high | none | No regard store or deed_of mapping; test seen_idling_while_others_work_becomes_regard absent. |
| #133 | high | none | crates/hf-sim/src/systems/projects.rs:783-786 still allows one open home per community, proposer = best builder among rough sleepers (~843-862); no house_owners; tests absent. D137 (accepted) asks one per household; D196 (proposed) caps at two. |
| #135 | high | none | No BondKind::Inherited; crates/hf-sim/src/systems/childhood.rs has no relate_as at coming of age; test absent. |
| #138 | high | none | accounts::Said (crates/hf-sim/src/accounts.rs:35-59) has no CarriedOff; capture writes no witness account; test a_mother_far_off_hears_her_child_was_taken absent. |
| #143 | high | #838 | expedition::Purpose (crates/hf-sim/src/expedition.rs:89-104) has no Ransom; siege.rs Ransomed is the other direction (own people ransoming a prisoner); tests absent. D188 (accepted) approves the journey, kin or close friend, party of 2-4. |
| #162 | high | #840 | crates/hf-sim/src/systems/decide.rs:3971-3987 still tests survivor_pool truth (found: false) and any community's search; opening::Rumour has no agent field; test absent. |
| #164 | high | none | No house_owners in hf-sim/src; projects.rs home() proposer gets no claim on the house; test the_proposers_household_owns_the_house_and_sleeps_in_it absent. |
| #165 | high | #838 | No ThoughtKind::Reunited or EventKind::Reunited in hf-sim/src; test the_taken_come_home_to_their_own absent. |
| #173 | high | none | act_of exists (crates/hf-sim/src/mind/acts.rs:45) but nothing calls it; no seen_acts/SeenAct/LookOut.acts (perceive.rs:419); tests absent. Draft PR #1074 covers it. |
| #174 | high | none | No opinion_delta in crates/hf-sim/src/mind/acts.rs and no seen-act ring to drive it; test absent. |
| #175 | high | none | No SawFriendSuffer anywhere in crates/hf-sim/src; crates/hf-sim/src/mind/acts.rs says nothing calls act_of yet, so perceive::apply sees no acts. |
| #176 | high | none | crates/hf-sim/src/mind/acts.rs: act_of has no caller; perceive.rs:383 pushes only expert-cue percepts. |
| #177 | high | none | Seen acts are not wired (crates/hf-sim/src/mind/acts.rs header), so there is nothing to measure; no ACTS_PER_LOOK in crates/hf-sim/src. |
| #197 | high | none | No InPain/Agony in crates/hf-sim/src/mind/thoughts.rs; crates/hf-sim/src/systems/strain.rs:552 still adds Hurt on worst_wound() >= 0.3. PR #1590 not merged (FIXLOG: waits on a maintainer question about a pain). |
| #200 | high | none | No ThoughtKind::Maimed; crates/hf-sim/src/systems/health.rs pushes LimbTaken (:709) and LimbMade (:861) with no such thought. |
| #202 | high | none | No scarred_for_others in crates/hf-sim/src/justice.rs or anywhere. |
| #205 | high | none | No visitors.rs, VisitorCame or Agent.visit in crates/hf-sim/src; journeys.rs only returns overworld.away members. |
| #206 | high | none | No MarriedIn or visitor pairing; crates/hf-sim/src/systems/life.rs:374 pairing, and there are no visitors (#205). |
| #208 | high | #167 | No HomeProud/HomePoor/home_worth; crates/hf-sim/src/systems/strain.rs:63-71 still adds FineHouse and notes it is left to OST-366. Related: SleptCramped/SleptInAFineRoom (OST-317) give some room mood. |
| #214 | high | #207 | No THOUGHT_ICON, Rules.over_head or test_thought_bubble_priority_and_zoom under godot/ or tools/gd_test.gd. Field 26 (#210) is ready. |
| #217 | high | none | No Amends/MakeAmends/AmendsMade in crates/hf-sim/src; justice.rs verdict still applies relate() only. |
| #218 | medium | none | docs/reviews/ does not exist on main and no alive-rubric.md is tracked; only docs/BACKLOG.md:1925 names it. The issue's ticked slices are therefore not in this tree. |
| #222 | high | #74 | crates/hf-sim/tests/alive_lint.rs has only the standing-about and thread-independence tests; no no_loops_no_long_silences_no_meal_only_memory. |
| #223 | high | #167 | No Envious/envies in crates/hf-sim/src; no claims.rs. |
| #224 | high | #225 | No personality_still_shows in crates/hf-sim/tests/alive_lint.rs; no traits_shown key in crates/hf-sim/src/view/alive.rs. |
| #233 | high | #167 | crates/hf-sim/src/aims.rs has OwnBed and MakeFine kinds but no envy input; there is no envy state at all. |
| #234 | high | none | No small_hours or is_night condition on Wander/Talk in crates/hf-sim/src/systems/decide.rs; no nobody_loiters_in_the_small_hours in tests/night_sleep.rs. |
| #235 | high | none | No PlaceTaboo or place_factor in crates/hf-sim/src. |
| #236 | high | #831 | crates/hf-sim/src/journeys.rs keeps the WHY list and the gen_bool(1.0/120.0) roll; only the alone-after-hurt branch (OST-523) is cause-led. |
| #238 | high | #167 | No HadRound event or house-table Gather target in crates/hf-sim/src; decide.rs Gather is the hearth. |
| #239 | high | none | No 'work they love' line or 'loves <family>' label in crates/hf-sim/src; surface labels in mind/dispositions.rs have no likes. |
| #248 | high | #179, #1185 | No a_settled_person_is_mildly_content in tests/mood.rs; no OST-207 census or DECISIONS row for mood constants. FIXLOG OST-210 entry records median mood +0.061 and 18.9% below -0.3, unretuned. |
| #249 | high | none | crates/hf-godot/src/lib.rs:138-190 person_pose has no Staying arm and no poses 13-16; rules.gd music_activity counts 10/11 only. Sim-side Stay reasons exist (mind/activity.rs:92). |
| #250 | high | #242 | No rough.rs or rough::answer in crates/hf-sim/src. |
| #252 | high | #242 | No AskedToShare or guest_of in crates/hf-sim/src. |
| #255 | high | #242 | No TookBed or TakeBed branch in crates/hf-sim/src. |
| #257 | high | #242 | No WalkedOut in crates/hf-sim/src; D198 (proposed) records this individual walk-out beside D30, so it is wanted. |
| #259 | high | #249 | godot/scripts/rules.gd music_activity counts only pose 10 or 11 as together; no test_a_seated_hearth_circle_is_a_gathering. |
| #262 | high | #249 | crates/hf-godot/src/lib.rs agent_row emits a.facing unchanged; no hearth_sitters_face_the_hearth test. |
| #268 | high | #260 | No SetAside goal or event in crates/hf-sim/src. |
| #272 | high | none | crates/hf-sim/src/mind/leisure.rs:10-15 Pastime has only Stroll (PastimeKind::Play exists but unused); no children_play_together_near_camp in tests/childhood.rs. |
| #275 | high | #424 | No toy or child-takes-figurine path: ItemKind::Figurine appears only in items.rs and systems/moods.rs:358; no Play goal in systems/decide.rs; no test a_whittled_figure_becomes_a_childs_toy. |
| #291 | high | #308, #424 | crates/hf-sim/src/agents.rs relate(): familiarity only added (min 1.0); social.rs fade_ties (~517-560) fades opinion only; no known_well field, no familiarity_fades test. |
| #294 | high | #308, #424 | crates/hf-sim/src/social.rs:~503-509 constants still 'a guess until OST-390 measures it' (FADE_PER_DAY 0.985, KIN_BASE 0.3). Tie census exists (view/alive.rs observe_ties) but no tuning run or D-row. |
| #299 | high | #296 | crates/hf-sim/src/agents.rs relate() adds delta straight into opinion; mind/memory.rs Relation = opinion, familiarity, last_contact, met. No BondKind/relate_as anywhere. |
| #300 | high | #297 | crates/hf-sim/src/systems/strain.rs:464 break_cause and the Broke event's explanation exist, but view/alive.rs has no breaks section and no example reports mood/stress at break. |
| #302 | high | #296 | crates/hf-sim/src/systems/act.rs:723-724 relate(v*0.12) per talk, never expiring; no BondKind, no daily recompute. |
| #303 | high | #297 | crates/hf-sim/src/systems/strain.rs:1245-1247 threshold = 0.55 + calm*0.35, no mood term; build has no low-mood addition (mood only scales ease). No test the_content_hold_on_longer. |
| #304 | high | #296 | crates/hf-sim/src/systems/culture.rs:196, 382-384, 1226 still plain relate(+0.03/+0.02); no SharedHearth bond or cap. |
| #306 | high | #297 | crates/hf-sim/src/agents.rs has no sulking_at; strain.rs Stay::Sulking is only the post-break standing state with nobody in mind; decide.rs has no avoidance term for it. OST-226 tantrum aim is a different thing. |
| #307 | high | #296 | Plain one-off relate at act.rs:627 (-0.15), strain.rs:1034 (-0.3), feuds.rs:182 (-0.15), justice.rs:753; no timed bonds; none of the two named tests. |
| #310 | high | #296 | crates/hf-sim/src/social.rs observe: Tended/Taught only call owe(); repay +0.2 (~458), make_up +0.45 (~404), threat.rs:1607-1608 welcome; all into the one opinion sum. |
| #312 | high | #296 | No Relation::recompute; Memories::attitude is not added to opinion (social.rs fade_ties uses only the kin base). |
| #315 | high | #296 | No BondKind::shape table exists to tune (no bonds in mind/memory.rs). |
| #321 | high | #370 | No mind/interactions.rs, no Court interaction, no Courted/Rebuffed, no romance field use or tests/romance.rs. |
| #322 | high | #319 | crates/hf-sim/src/view/alive.rs has disposition quartiles (disposition_values ~157) but no character/shift section; no core_born anywhere. |
| #323 | high | #311, #424 | crates/hf-sim/src/journeys.rs step(): reasons are the WHY list, or (OST-523) solitary 'to be alone'; nothing reads Longing. justice.rs:790-815 exile puts the site name only in the event; no went_to. |
| #326 | high | #319 | No dispositions::shift, CoreShift, core_born or EventKind::Changed in crates/hf-sim/src/; nothing writes Agent::dispositions after creation. |
| #328 | high | #325 | No TieKind, kinds/kind_since fields or label_ties in crates/hf-sim/src/mind/memory.rs or social.rs. |
| #329 | high | #319 | No shift() exists (#326); mind/bereavement.rs writes no disposition. |
| #330 | high | #327 | The data now exists (OST-835: agents.rs:393-396 repute; justice.rs:111-150), but no known_for helper, no inspect key in crates/hf-godot/src/lib.rs, no BecameKnownFor event. |
| #333 | high | #325 | crates/hf-sim/src/systems/decide.rs:~3817-3821 fondness = opinion, attitude, familiarity only; no tie-kind multipliers or rival skip. |
| #335 | high | #319 | No shift() (#326); no disposition change on masterwork, kill or move in strain observe. |
| #339 | high | none | No mind/episodes.rs, Episode, Recalled or EpisodeTold. One input fix from the proposal is in: systems/health.rs:175-196 wound memory carries the event and the striker. |
| #341 | high | #338 | No mind/interactions.rs or weights(); talk end is still only the chat/quarrel roll in systems/act.rs; neither named test exists. |
| #342 | high | #339 | No mind/episodes.rs or Agent.episodes; mind/memory.rs consolidate only protects vivid groups (salience>=0.9) from being outvoted and still merges them. |
| #343 | high | #185 | crates/hf-godot/src/lib.rs inspect (from :2060) sets no 'wet'; no 'damp'/'soaked to the skin' words in view/ or godot/. Dependency a.wet exists. |
| #344 | high | #338 | No interactions::received, Rebuffed bond or EventKind::Interacted. |
| #345 | high | #339 | view/alive.rs has no episodes section; episodes do not exist. |
| #346 | high | #338 | crates/hf-sim/src/systems/decide.rs has no Goal::Approach and Activity::Talking no intent; only special-case visits (birth visit, greeting, Tell, Tend). |
| #348 | high | #339 | No recall(), ThoughtKind::Recalled or EventKind::Recalled. |
| #352 | high | #339 | No episodes::on_talk or EventKind::EpisodeTold. |
| #354 | high | #349 | No Insult interaction or resolver; anger only leans against talking (decide.rs, D127) and steers breaks. |
| #359 | high | #349 | No Apologise interaction; regret only multiplies Tend/Talk weight (decide.rs `learned`, conscience.help_toward); social.rs make_up is still the 1-in-5 chance. |
| #364 | high | #349 | Only gifts are life.rs:470 give_ring (now cherished, :516) and food (GaveFood); no Gift interaction, resolver or Gifted bond. |
| #367 | high | #349 | No Interaction enum, mind/interactions.rs or verb_tally anywhere in crates/*/src (grep). |
| #368 | high | #365 | No mood_fifth or mood_behaviour_gap keys; view/alive.rs activity_table groups children/adults/disposition quartiles only, not mood; no mood example. |
| #371 | high | #365 | crates/hf-sim/src/systems/decide.rs lean: Talk is 1+0.3joy-0.3grief-0.3shame; no term on a.mood high; spirits closure returns 1.0 (~:2856). |
| #374 | high | #365 | Goal enum (crates/hf-sim/src/systems/decide.rs:59-104) has no Withdraw; Stay::Withdrawn is produced only by the breakdown in systems/strain.rs:920-945. |
| #375 | high | #370 | No romance/attraction/romantic field or mind/attraction.rs, no tests/romance.rs (grep). |
| #377 | high | #370 | No Interaction::Propose or Rebuffed; the daily matcher in systems/life.rs (~:407) still pairs. |
| #378 | high | #365 | crates/hf-sim/src/systems/decide.rs lean/talk weighting reads neither cheerfulness nor warmth-scaled low mood; no warm_low_turns_to_a_friend test. (underfoot_liking reads cheerfulness for fords only.) |
| #379 | high | none | No view/intent.rs, no cue_share; agent_row still 27 ints with work emote only (crates/hf-godot/src/lib.rs:259,3880-3890). The Stay split exists (mind/activity.rs:91-113) but adds no icon. |
| #380 | high | #370 | No courtship: no romance or Propose code; daily matcher still in systems/life.rs; no tuning D row. |
| #382 | high | #379 | view/alive.rs has standing_share/unreadable_share (~:1588) but no cue_share key. |
| #385 | high | #379 | No crates/hf-sim/src/view/intent.rs (src/intent.rs is the unrelated tactic store); no intent_names_where_a_walk_is_going test. |
| #387 | high | #379 | hf-godot/src/lib.rs:259 agent_row -> [i32;27]; last fields emote, mood cue, thought; no intent; no agent_row_carries_intent. |
| #392 | high | #384 | No Goal::HaveItOut; Activity::Talking has no heated field (mind/activity.rs:32-35); systems/act.rs ~:618 quarrel_chance has no heated term. |
| #394 | high | #384 | No OST-254 FIXLOG entry or D row for leans beyond the band; D127/D172 cite a table still to be made under OST-254. design-feelings.md §5 already records the two below/above-band arms (D127, OST-251). |
| #395 | high | #379 | No view/intent.rs; no each_leisure_activity_has_its_own_intent test. Stay reasons exist (mind/activity.rs:91-113) so that prerequisite has landed. |
| #400 | high | #396 | systems/feel.rs writes no MemKind::Discovery place memory (writers are crafts/expedition/learn/society/work); no a_favourite_place_outlasts_the_feeling test; feelings cannot be about a place. |
| #419 | high | #406 | mind/needs.rs:53-54,113-116 fixed REST_HOURS_AWAKE/REST_HOURS_TO_RECOVER; need_h exists only in genetics.rs:23,282 and is never read; wake deadlines still a.traits.sleep_hours() (crates/hf-sim/src/systems/decide.rs ~:1028). |
| #434 | high | #429 | examples/day_shape has only orders.rs and talks.rs; no gate/winner breakdown; no decision_log_carries_every_work_option test in tests/debuglog.rs. |
| #437 | high | none | why.rs:109-116 Percept has no position, WhyTrace no path/target; hf-godot sends text only (lib.rs:2644-2665); no roll helper in rng.rs. |
| #442 | high | #440 | No examples/missed_moments.rs; no missed_moments_census_runs in tests/pipeline.rs. |
| #444 | high | #440 | decide.rs has no re-decision trigger on Fought (only critical need/cold interrupts ~:560-580); Fought is read only by feel.rs and strain.rs. Goal::Watch is the night watch (OST-539), not watching a fight. |
| #452 | high | #437 | No why_sources in hf-godot or gd_test; overlay_layer.gd draws no traced-person lines. |
| #453 | high | #437 | rng.rs has no pick/frac/roll helper; debuglog.rs writes no roll line or bare_rolls; no tools/rolls.py. |
| #456 | high | #836 | No mind/likes.rs or Likes struct; MadeSomething only from engrave.rs:269 and strain.rs; no reconsider function or tests. |
| #457 | high | none | person_pose still in crates/hf-godot/src/lib.rs:138; no pose_of in hf-sim view and no pose-0 key in view/alive.rs. |
| #460 | high | #466, #836 | Activity (mind/activity.rs:9-70) has no Leisure variant; mind/leisure.rs has only Pastime::Stroll definition and tolerance. BACKLOG commit abcf64c4 claims it. |
| #461 | high | #466, #836 | No Goal::Pastime in crates/hf-sim/src/systems/decide.rs:59-104, no purpose::LEISURE use; no stroll tests. |
| #462 | high | #466, #836 | mind/thoughts.rs has no Restless or WellOccupied ThoughtKind (EventKind::Restless is unrelated); no test. |
| #464 | high | #836 | No EventKind::Pastime anywhere in crates/hf-sim/src; only Pastime::Stroll exists (crates/hf-sim/src/mind/leisure.rs, data/peoples/leisure.toml); no Activity::Leisure in mind/activity.rs |
| #468 | high | #836 | No Pastime::Explore; only Pastime::Stroll exists (crates/hf-sim/src/mind/leisure.rs, data/peoples/leisure.toml); no Activity::Leisure in mind/activity.rs; experience::investigation (experience.rs:669) only follows noises and observations |
| #470 | high | #836 | No WatchTheSky; only Pastime::Stroll exists (crates/hf-sim/src/mind/leisure.rs, data/peoples/leisure.toml); no Activity::Leisure in mind/activity.rs |
| #473 | high | #836 | No invite() in src; no WalkTogether; only Pastime::Stroll exists (crates/hf-sim/src/mind/leisure.rs, data/peoples/leisure.toml); no Activity::Leisure in mind/activity.rs |
| #474 | high | #836 | hearth_evening (systems/culture.rs) sets no teller activity; no TellTale pastime |
| #475 | high | #836 | No Song pastime or singing branch in systems/culture.rs hearth_evening |
| #476 | high | #836 | No Game pastime; only Pastime::Stroll exists (crates/hf-sim/src/mind/leisure.rs, data/peoples/leisure.toml); no Activity::Leisure in mind/activity.rs; no shared quarrel_chance fn (inline in systems/act.rs ~618) |
| #477 | high | none | No Goal::Visit or Pastime::Visit (only Goal::VisitGrave and the newborn visit) |
| #478 | high | none | Social pastimes it would tune do not exist (leisure.toml has only Stroll) |
| #480 | high | #836 | systems/childhood.rs 'Playing with another child near': any awake child within 4 tiles gets +0.02, no activity or sight check; both loops credit the pair |
| #485 | medium | #733 | No before/after chore table in docs; BACKLOG OST-310 'Waiting on dependencies'; docs/BACKLOG.md OST-1530 (#997) keeps the wider measurement here |
| #497 | high | none | No LeisureClass/leisure_class in src; examples/normal_person.rs:81-87 still matches variants |
| #498 | high | none | No no_pastime_or_chore_while_unsecured test in tests/normal_person.rs |
| #506 | high | #831 | journeys.rs:95-110 still 1-in-120 roll, random known site and random WHY; no SeePlace or heard_of. OST-523 gave only solitary 'alone' trips a cause (journeys.rs:75-92) |
| #507 | medium | #831 | No home_for_household or keep_safe rule in aims.rs; opt-in CareFor fires only when the child needs_care, Household only for independent bed-wanters (aims.rs additional()) |
| #517 | high | #831 | No WantMet/WantThwarted/GaveUpOnIt/AspirationStep in src; aims.rs step ends wants with no thought |
| #519 | high | #831 | aims::slip_chance (aims.rs:763) is called only by its unit tests; AimState has no Forgot |
| #520 | high | #831 | social.rs make_up touches no want; no LetItGo event. Under ambitions, aims::progress may close GetEven as Met after a non-negative meeting, which is not this |
| #521 | high | #831 | No ThoughtKind::Jealous; aims.rs has no ripple on end; tests/aims_outcomes.rs absent |
| #522 | high | #831 | aims.rs has no remember() call on a want's end; no Win/MakeFine chance changes |
| #529 | high | none | No drift_h or up_late anywhere in crates/hf-sim/src; genetics::Rhythm is fixed (genetics.rs:20); only rest_time_for offset (time.rs:105) |
| #564 | high | none | view/alive.rs:192 folds Staying into LOITERING; no Stay-reason or pastime shares; no day_section_shares_sum_to_one test |
| #570 | high | #831 | No KeepSafe AimKind (aims.rs:27-50); consider_bed (decide.rs ~3560-3590) has no nearness to child or partner |
| #571 | high | #832 | fears.rs has no RoofFell or Dark handling; fears::lean_for_order acts only on ice Fish orders |
| #573 | high | #832 | systems/movement.rs forms no Heights fear; FearOf::Heights exists only as an enum value (mind/fears.rs) |
| #575 | high | none | No partner bed logic: no claims step; consider_bed only weights own bed 1.3; act.rs ~510 'the bed was taken' has no partner exception |
| #576 | high | none | consider_bed (decide.rs) has no parent preference and no code claims beds (structures.rs:162 'no claiming yet') |
| #577 | high | none | No code ever releases Structure.owner; no claims step. D199 only makes an away/dead owner's bed count as free when choosing |
| #582 | high | none | AskForHelp is only a problem intervention (mind/problems.rs:81); no resolve_ask_for_help, interactions.rs or regard store |
| #583 | high | none | systems/society.rs judge_newcomers (:400) reads no standing or regard; no exile-return path found |
| #1811 | high | none | rules.gd:580 'Show the full decision' is ungated; rules.gd:586-650 prints scores and unnoticed percepts; choice_summary prints exact food days; no developer switch or provenance. No open PR |

