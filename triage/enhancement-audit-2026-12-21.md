# Enhancement audit, 2026-12-21

## Summary

- Progress: pri:high 51 of 72, pri:med 0 of 200. Checked against main `3cd915e` by reading code and docs; nothing was run.
- Report only: no labels, comments or closing.
- Looks done on main (2): #298 [high], #388 [high].
- Duplicates (0): none so far.
- Restated by an epic (0): none so far.
- Made obsolete by a decision (0): none so far.
- Partly done (18): #207 [high], #251 [high], #260 [high], #265 [high], #297 [medium], #311 [high], #334 [high], #350 [high], #365 [high], #384 [high], #402 [high], #407 [medium], #440 [high], #448 [medium], #487 [high], #492 [medium], #496 [high], #872 [high].
- Still open: 31. Confidence is shown in brackets; treat anything below high as needing a second look before closing.

## pri:high: findings other than plain open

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

