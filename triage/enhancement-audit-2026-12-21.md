# Enhancement audit, 2026-12-21

## Summary

- Progress: pri:high 34 of 72, pri:med 0 of 200. Checked against main `3cd915e` by reading code and docs; nothing was run.
- Report only: no labels, comments or closing.
- Looks done on main (1): #388 [high].
- Duplicates (0): none so far.
- Restated by an epic (0): none so far.
- Made obsolete by a decision (0): none so far.
- Partly done (12): #334 [high], #350 [high], #365 [high], #384 [high], #402 [high], #407 [medium], #440 [high], #448 [medium], #487 [high], #492 [medium], #496 [high], #872 [high].
- Still open: 21. Confidence is shown in brackets; treat anything below high as needing a second look before closing.

## pri:high: findings other than plain open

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

