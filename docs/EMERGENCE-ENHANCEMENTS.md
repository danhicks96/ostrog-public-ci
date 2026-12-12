# Ostrog enhancement proposals for an autonomous colony

**Planning snapshot · 12 December 2026 · [main at ff5e3fd](https://github.com/danhicks96/ostrog-public-ci/tree/ff5e3fd90225de0ecbd4443341b45eb9c1befa0b)**

The people make the decisions. The viewer can watch a worker choose between a neighbor's promise, the household roof and a winter food store, then discover why another person interpreted that choice differently. No order, building designation or intervention from the viewer is necessary. This proposal treats observation as the entire role for this mode. The broader vision still mentions an optional caretaker.

**Start with E01 and the read-only part of E05.** Verify that feasible work really is feasible. Observe who could propose a project before changing who has authority. Preserve the checkpoint for E12 now so the first repair can be tested across the opening boundary.

## How to use this list

- [#733](https://github.com/danhicks96/ostrog-public-ci/issues/733) already covers the lived-in colony. Use [#737](https://github.com/danhicks96/ostrog-public-ci/issues/737) for observed failures and [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738) for experiments that could disprove a hypothesis. [#424](https://github.com/danhicks96/ostrog-public-ci/issues/424) and D93 guide the size of implementation work. Keep the existing schedule, including [#835](https://github.com/danhicks96/ostrog-public-ci/issues/835) before [#1037](https://github.com/danhicks96/ostrog-public-ci/issues/1037).
- **Extend** adds a test or missing link to an existing discussion. **New** means the specific experiment appears uncovered in the reviewed open work. Recheck before filing it. **Verify** needs reproduction on the intended build. E01–E13 are local references only. No claims, assignments, issue edits or new decisions are implied.
- Sizes estimate scope. S is one isolated check or correction, M spans collaborating systems and L needs several independently reviewed changes. Promote only the smallest useful step under D93. Name one test, the change from perception to choice or consequence, and a relevant North Star measure. The measures below are suggested checks, never scores for an individual to maximize.

## Reading order

| Draft | Route | Scope | First comparison | Main discussion |
|---|---|---|---|---|
| [E01 Separate a bad route from a bad decision](#e01-separate-a-bad-route-from-a-bad-decision) | Verify | S | Blocked versus reachable mining order | [#737](https://github.com/danhicks96/ostrog-public-ci/issues/737), [#997](https://github.com/danhicks96/ostrog-public-ci/issues/997) |
| [E02 Let the same cry mean different things](#e02-let-the-same-cry-mean-different-things) | Extend | M | Same cry, different memory | [#835](https://github.com/danhicks96/ostrog-public-ci/issues/835), [#1037](https://github.com/danhicks96/ostrog-public-ci/issues/1037), [#840](https://github.com/danhicks96/ostrog-public-ci/issues/840) |
| [E03 Show what reached each inhabitant and what mattered](#e03-show-what-reached-each-inhabitant-and-what-mattered) | Extend | M | Open versus closed doorway | [#437](https://github.com/danhicks96/ostrog-public-ci/issues/437), [#450](https://github.com/danhicks96/ostrog-public-ci/issues/450) |
| [E04 Carry a personal intention through interruption](#e04-carry-a-personal-intention-through-interruption) | Extend | M | Rest versus repair after exhaustion | [#831](https://github.com/danhicks96/ostrog-public-ci/issues/831), [#997](https://github.com/danhicks96/ostrog-public-ci/issues/997) |
| [E05 Give a project a real proposer and willing workers](#e05-give-a-project-a-real-proposer-and-willing-workers) | Extend | L | Proposal observed versus observation off | [#128](https://github.com/danhicks96/ostrog-public-ci/issues/128), [#292](https://github.com/danhicks96/ostrog-public-ci/issues/292) |
| [E06 Make helping costly and reputations local](#e06-make-helping-costly-and-reputations-local) | Extend | M | Private refusal versus witnessed refusal | [#126](https://github.com/danhicks96/ostrog-public-ci/issues/126), [#260](https://github.com/danhicks96/ostrog-public-ci/issues/260) |
| [E07 Discover uses from an object’s properties](#e07-discover-uses-from-an-objects-properties) | New | L | Familiar use versus unfamiliar vessel | [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738), [#146](https://github.com/danhicks96/ostrog-public-ci/issues/146) |
| [E08 Learn from an imperfect attempt or a bad teacher](#e08-learn-from-an-imperfect-attempt-or-a-bad-teacher) | New | L | Same failed joint, different feedback | [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738), [#832](https://github.com/danhicks96/ostrog-public-ci/issues/832) |
| [E09 Build one wall in stages as supplies and helpers change](#e09-build-one-wall-in-stages-as-supplies-and-helpers-change) | New | L | Seven free blocks for eight tiles | [#733](https://github.com/danhicks96/ostrog-public-ci/issues/733), [#133](https://github.com/danhicks96/ostrog-public-ci/issues/133) |
| [E10 Let a winter reveal a hidden weakness](#e10-let-a-winter-reveal-a-hidden-weakness) | Extend | L | Same snow, different support | [#737](https://github.com/danhicks96/ostrog-public-ci/issues/737), [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738) |
| [E11 Let repeated work turn a room into an institution](#e11-let-repeated-work-turn-a-room-into-an-institution) | Extend | L | Beds alone versus repeated care | [#733](https://github.com/danhicks96/ostrog-public-ci/issues/733), [#151](https://github.com/danhicks96/ostrog-public-ci/issues/151) |
| [E12 Continue a lived valley through the opening of the game](#e12-continue-a-lived-valley-through-the-opening-of-the-game) | New | L | Continuous run versus restored opening | [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738), [#58](https://github.com/danhicks96/ostrog-public-ci/issues/58) |
| [E13 Scale living history without inventing detail](#e13-scale-living-history-without-inventing-detail) | New | L | Detailed winter versus accelerated winter | [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738), [#914](https://github.com/danhicks96/ostrog-public-ci/issues/914) |

## The first integrated experiment

A store needs eight wall tiles before winter. Twelve blocks exist, four are promised elsewhere, and one of the other eight is damaged. **Seven are free.** The person proposing work may have out-of-date information. The physical inventory and each person's estimate must remain distinct.

1. Start at a checkpoint with competing needs. Branch once on whether a promised delivery arrives in time. Record who encounters it and when. Compare waiting, bargaining, using planks, changing plans and doing something else. Nobody has to build the store.
2. From a separate checkpoint, vary one support under the same winter load. Trace which materials stand, fail or become salvage. Then vary one witness with the structure unchanged. A collapsed roof can be real while a story blaming timber is wrong.
3. Follow a pupil into the next winter. Remove one teaching opportunity and keep unrelated inputs fixed. Check for an alternative source, a changed precaution, continued disagreement or lost knowledge. Cross the opening boundary with an unfinished repair and compare the next decisions.

**What would disprove the design?** A worker reacts to an unseen delivery without a message, a bystander knows the engineering diagnosis, a broken block is spent twice, a pupil knows what no one taught or discovered, or a project disappears at arrival. Identical choices can be justified. Different choices alone prove little.

## What the repository already tells us

The GitHub snapshot contains **442 open issues and 10 open pull requests**. The drafts cite 101 issues and all 10 PRs for scope, dependencies or regression checks. All 416 issues with bracketed OST IDs match entries in [BACKLOG.md](https://github.com/danhicks96/ostrog-public-ci/blob/ff5e3fd90225de0ecbd4443341b45eb9c1befa0b/docs/BACKLOG.md). Of those, 205 were waiting on dependencies, 102 ready, 98 claimed, nine in review and two landed. The other 26 have no bracketed primary ID. Two of those mention an OST item in a follow-up title.

- **Check current ownership before coding.** 415 matched issue bodies still say they have yet to enter the backlog. [#491](https://github.com/danhicks96/ostrog-public-ci/issues/491) and [#562](https://github.com/danhicks96/ostrog-public-ci/issues/562) remain open despite Landed entries. Landed does not establish release. Check the current backlog, handoff notes and PRs together. A Ready label by itself is insufficient.
- **Resolve planner authority explicitly.** The title of [#292](https://github.com/danhicks96/ostrog-public-ci/issues/292) says “Decided” but its acceptance calls for a maintainer decision. At this revision D29 retains layout and pacing with the planner. OST-824 is Ready for that decision. OST-353, OST-825, OST-826 and OST-105 are waiting on dependencies. OST-354 and OST-355 are claimed. The proposed six-hour fallback is still a proposal.
- **Reuse ongoing work.** OST-457 and OST-379 are claimed with open PRs [#1074](https://github.com/danhicks96/ostrog-public-ci/pull/1074) and [#1060](https://github.com/danhicks96/ostrog-public-ci/pull/1060). [#450](https://github.com/danhicks96/ostrog-public-ci/issues/450) is Ready while [#451](https://github.com/danhicks96/ostrog-public-ci/issues/451) and [#452](https://github.com/danhicks96/ostrog-public-ci/issues/452) are waiting. Check existing work for each before adapting the local prototype. Deferred ML references below point into [MAVERICK-BACKLOG.md](https://github.com/danhicks96/ostrog-public-ci/blob/ff5e3fd90225de0ecbd4443341b45eb9c1befa0b/docs/MAVERICK-BACKLOG.md). They describe overlapping experiments and confer no scheduling priority.

## What the local prototype establishes

These are previous experimental observations from the working copy, separate from the pinned public revision. They motivate tests. They do not establish readiness for main.

| Comparison | Evidence | What remains open |
|---|---|---|
| Remove only personal hearth memories for one decision | 32 of 265 comparable decisions switched across seeds 7, 11 and 19. Seed 7 had zero switches. At tick 51,123 in seed 11, Eirvane chose conversation instead of the fire without those memories. | Choices repeat within individuals. Check whether one changed choice alters later behavior. |
| Thirty annual worlds per policy, v4 to v5 | Worlds sharing the most frequent surviving hearth formation tick fell from 27 to 11. Both policies ended with 14 distinct sets of custom labels. Deaths rose from 7 to 13 and births fell from 19 to 15. | Timing varied more. Cultural breadth and welfare remain unresolved. Trace deaths individually before attributing cause. |
| Five days of seed 7 | Planning failures went from 13 to 245. An isolated mining guard trial recorded zero and passed 11 route and intention tests. | The separate trial needs wider validation. Do not merge it into the comparison baseline. |

## Evidence required for every proposal

1. **Record the decision when made.** Keep rule version, seed, tick, actor, intended beneficiary, place, objective event reference, perceived evidence with source and age, confidence, relevant mood and traits, considered options, rejection reasons, chosen action and any actual random draw. Link preparation, travel, execution, outcome and later revision with stable IDs. Never reconstruct what someone knew using today's world.
2. **Bound the record.** Keep the state required for future decisions in the save. Put optional detailed comparisons in the recorder. Retain decisive references, compress routine repetition, and distinguish never observed, forgotten, rotated out and unknown. Keep debug truth out of inhabitant knowledge and ordinary inspection.
3. **Compare cause and control.** Reproduce one case with only one input changed. Report eligible opportunities, unchanged choices, reversals and downstream costs. Require deterministic replay for the same seed, rules and inputs, including supported worker counts, save/load and instrumentation on or off. Exercise legacy saves, stale targets, full memory, missing teachers and simultaneous claims.
4. **Watch an unattended run.** Label staged and spontaneous cases separately. Compare multiple seeds, including quiet and failed settlements. Track hunger, deaths, stalled orders, diversity of work and traditions, time per tick, save size and memory. Check [#914](https://github.com/danhicks96/ostrog-public-ci/issues/914) separately for performance. Never tune toward a quota of disasters, refusals or unique worlds.

## Drafts and acceptance checks

### E01 Separate a bad route from a bad decision

**Verify · S**

**Requires** A pinned baseline and local experimental build

**North Star check** `repeat7`

**Where it belongs** — Take a reproduction to [#737](https://github.com/danhicks96/ostrog-public-ci/issues/737) and apply the North Star checks in [#424](https://github.com/danhicks96/ostrog-public-ci/issues/424). Compare [#997](https://github.com/danhicks96/ostrog-public-ci/issues/997) (loiter beats work), [#998](https://github.com/danhicks96/ostrog-public-ci/issues/998) and PR [#1001](https://github.com/danhicks96/ostrog-public-ci/pull/1001) (a vanished haul stack), and [#100](https://github.com/danhicks96/ostrog-public-ci/issues/100) (unseen resources). Each needs a distinct explanation. Check [#96](https://github.com/danhicks96/ostrog-public-ci/issues/96), [#216](https://github.com/danhicks96/ostrog-public-ci/issues/216), [#222](https://github.com/danhicks96/ostrog-public-ci/issues/222) and [#227](https://github.com/danhicks96/ostrog-public-ci/issues/227) for existing controls.

**Missing evidence** — In a five-day local seed 7 comparison, v4 logged 13 planning failures and v5 logged 245, all 245 on mining orders 349 and 350. A candidate can score well even when there's nowhere safe to stand. Count failures by actor, order, stage and unique cause before tuning willingness to work.

- [ ] **First test** `mine_requires_a_reachable_stance`. With the same known deposit, close the last safe stance. Distinguish a known obstruction from a hidden obstruction discovered on arrival. The latter may cause a failed attempt. Neither may cause an endless retry.
- [ ] Reopen access, verify reconsideration and release abandoned reservations. Preserve legitimate waiting, rest and retries when evidence changes. Compare a reachable alternative and a genuinely inaccessible one.
- [ ] Reproduce on the pinned build, then compare the isolated fix across seeds 7, 11 and 19 for 144,000 ticks. Report missed valid work, failures per opportunity, hunger, exhaustion and deaths. If main cannot reproduce it, keep the defect with the experiment.

### E02 Let the same cry mean different things

**Extend · M**

**Requires** The [#835](https://github.com/danhicks96/ostrog-public-ci/issues/835) foundation before follow-on work in [#1037](https://github.com/danhicks96/ostrog-public-ci/issues/1037)

**North Star check** `traits_shown`

**Where it belongs** — [#835](https://github.com/danhicks96/ostrog-public-ci/issues/835) owns hearing and smell, [#1037](https://github.com/danhicks96/ostrog-public-ci/issues/1037) owns the five senses and bodily effects, [#840](https://github.com/danhicks96/ostrog-public-ci/issues/840) and [#127](https://github.com/danhicks96/ostrog-public-ci/issues/127) guard knowledge. Use [#830](https://github.com/danhicks96/ostrog-public-ci/issues/830), [#371](https://github.com/danhicks96/ostrog-public-ci/issues/371), [#175](https://github.com/danhicks96/ostrog-public-ci/issues/175) and [#442](https://github.com/danhicks96/ostrog-public-ci/issues/442) for feeling and attention. Wait for the outcomes of [#180](https://github.com/danhicks96/ostrog-public-ci/issues/180), [#181](https://github.com/danhicks96/ostrog-public-ci/issues/181) and [#182](https://github.com/danhicks96/ostrog-public-ci/issues/182) with PRs [#1048](https://github.com/danhicks96/ostrog-public-ci/pull/1048) and [#1049](https://github.com/danhicks96/ostrog-public-ci/pull/1049), and [#258](https://github.com/danhicks96/ostrog-public-ci/issues/258) with PR [#1044](https://github.com/danhicks96/ostrog-public-ci/pull/1044).

**Missing link** — Separate detection, attention, identification, appraisal and response. A tired stranger may hear direction alone. A familiar voice, fear from a past rescue, low concern for others, curiosity, duty or immediate danger can change whether someone investigates, watches, helps, flees or continues. No personality label dictates an action.

- [ ] **First test** `cry_changes_appraisal_without_revealing_identity`. Hold the heard cue fixed and change only one relevant memory. Show what changed in the considered options even if the winner stayed the same. Occlude identity and exclude an unwitnessed injury from the listener's beliefs.
- [ ] Test noise masking, sleep, repeated cues, species-specific sensing, an animal reacting to a herd mate and an isolated animal. The second animal need not learn the source location. Compare [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738)'s existing animal experiment.
- [ ] Follow [#1037](https://github.com/danhicks96/ostrog-public-ci/issues/1037)'s wet-boot sequence first for bodily effects. Vary actual contact, clothing, exposure time and recovery. Require tasting before a surprising flavor can contradict a smell. A persistent stimulus cannot generate a new memory each tick.

### E03 Show what reached each inhabitant and what mattered

**Extend · M**

**Requires** Recorded sensory evidence, beginning with E02 or existing sight events

**North Star check** `glance_readable`

**Where it belongs** — Extend [#437](https://github.com/danhicks96/ostrog-public-ci/issues/437), especially [#450](https://github.com/danhicks96/ostrog-public-ci/issues/450), [#451](https://github.com/danhicks96/ostrog-public-ci/issues/451), [#452](https://github.com/danhicks96/ostrog-public-ci/issues/452) and [#176](https://github.com/danhicks96/ostrog-public-ci/issues/176). Coordinate with [#834](https://github.com/danhicks96/ostrog-public-ci/issues/834) and [#839](https://github.com/danhicks96/ostrog-public-ci/issues/839). Reuse recorded cause traversal from OST-1003 and compare the experimental F10/F11 view. Keep normal inspection separate from diagnostic access.

**Missing link** — Offer a default-off map layer for one subject or every visible living entity with supported senses. Show direction, strength, contact or barrier, detection and attention. Draw only samples the simulation evaluated. A sound can be a sector, smell a trail, touch a contact and taste an ingestion event. Do not draw a precise ray to an unknown source.

- [ ] **First test** `closed_door_explains_missed_sight`. Compare an open and closed door at the same tick. Label the blocking surface for sight. Hearing obeys its own rules. Distinguish an ignored cue from one never sensed or never recorded.
- [ ] Follow a selected decision from current purpose to evidence, remembered event, runner-up and commitment. Distinguish predicted impact from a measured change in a paired run. Offer text and line patterns as well as color.
- [ ] Toggle all subjects, filter by sense, pan, reload and run headless. Require identical state and ordered events. Bound drawing and retention cost at 500 residents against [#914](https://github.com/danhicks96/ostrog-public-ci/issues/914). Mark culling or missing data. Reuse ML-02, ML-03 and ML-B038 from the deferred research list.

### E04 Carry a personal intention through interruption

**Extend · M**

**Requires** E01 for reliable failure classification

**North Star check** `work_share`

**Where it belongs** — [#831](https://github.com/danhicks96/ostrog-public-ci/issues/831), [#500](https://github.com/danhicks96/ostrog-public-ci/issues/500), [#512](https://github.com/danhicks96/ostrog-public-ci/issues/512) and [#522](https://github.com/danhicks96/ostrog-public-ci/issues/522) cover wants and outcomes. Connect [#456](https://github.com/danhicks96/ostrog-public-ci/issues/456), [#402](https://github.com/danhicks96/ostrog-public-ci/issues/402), [#404](https://github.com/danhicks96/ostrog-public-ci/issues/404) and [#997](https://github.com/danhicks96/ostrog-public-ci/issues/997). Use [#188](https://github.com/danhicks96/ostrog-public-ci/issues/188) and the regression in [#985](https://github.com/danhicks96/ostrog-public-ci/issues/985) for stale knowledge and [#486](https://github.com/danhicks96/ostrog-public-ci/issues/486) for voluntary chores. Compare ML-B013 and ML-B030.

**Missing link** — Keep the purpose and beneficiary through selection, travel and execution. Separate impossible, unknown, unattractive and vetoed options. Compare consequences within what this person can anticipate. Record the cost of abandoning a promise, resting or missing a meal. Vary strategy through disposition and experience.

- [ ] **First test** `repair_competes_with_rest`. Offer known, reachable work and rest. Compare fresh and exhausted workers. Record which alternatives were generated and the effect of changing one preference. No score can rescue an absent candidate.
- [ ] Offer two patients and trace why each was eligible. A patient or tool changing mid-route requires revalidation. Reuse the same skill definition in selection and execution. A changed target needs a recorded reason.
- [ ] Check an interrupted multi-day aim across sleep and reload. Resume, seek help, gather evidence, change means or give up as conditions warrant. Compare a fresh and stale food report. Bound repeated attempts and test that an urgent need can interrupt a favorite activity.

### E05 Give a project a real proposer and willing workers

**Extend · L**

**Requires** Review D25 and D29 under [#292](https://github.com/danhicks96/ostrog-public-ci/issues/292) before changing authority

**North Star check** `work_share`

**Where it belongs** — [#128](https://github.com/danhicks96/ostrog-public-ci/issues/128) is the planner umbrella. Use [#295](https://github.com/danhicks96/ostrog-public-ci/issues/295) for observation, [#298](https://github.com/danhicks96/ostrog-public-ci/issues/298) for the proposed survival fallback and [#22](https://github.com/danhicks96/ostrog-public-ci/issues/22) for remaining planner responsibilities. Respect existing household and furniture work in [#133](https://github.com/danhicks96/ostrog-public-ci/issues/133) and [#130](https://github.com/danhicks96/ostrog-public-ci/issues/130). Use [#21](https://github.com/danhicks96/ostrog-public-ci/issues/21), [#23](https://github.com/danhicks96/ostrog-public-ci/issues/23), [#137](https://github.com/danhicks96/ostrog-public-ci/issues/137), [#144](https://github.com/danhicks96/ostrog-public-ci/issues/144), [#147](https://github.com/danhicks96/ostrog-public-ci/issues/147) and [#242](https://github.com/danhicks96/ostrog-public-ci/issues/242) for uptake, alternatives and attribution.

**Missing link** — Make a need, a proposed solution, an adopter and the people doing the work separately identifiable. A household can seek shelter, share space or propose repairs. Another inhabitant can help, negotiate, delay or decline. Plans may lapse. No viewer assigns work or overrides a refusal.

- [ ] **First test** `shadow_proposal_changes_no_orders`. Observe a shelter opportunity and record whose evidence supports it. With observation disabled, orders, state and random draws match. Start with evidence even while the decision is open.
- [ ] In an approved behavior slice, compare personal shelter, family obligations and communal storage with a shared scarce input. Check concurrent claims, proposer death, loss of a worker, cancellation and re-adoption. Keep labor and ownership distinct.
- [ ] If nobody accepts, surface real consequences. Measure survival with and without any proposed emergency rule in controlled trials. A six-hour automatic posting rule requires an explicit decision and visible attribution. Never silently credit a person for a system order.

### E06 Make helping costly and reputations local

**Extend · M**

**Requires** E04 plus witnessed acts, then E05 for construction promises

**North Star check** `ties_saturated`

**Where it belongs** — Use [#260](https://github.com/danhicks96/ostrog-public-ci/issues/260), [#265](https://github.com/danhicks96/ostrog-public-ci/issues/265) and PR [#1060](https://github.com/danhicks96/ostrog-public-ci/pull/1060) for giving. Reuse [#268](https://github.com/danhicks96/ostrog-public-ci/issues/268), [#270](https://github.com/danhicks96/ostrog-public-ci/issues/270), [#579](https://github.com/danhicks96/ostrog-public-ci/issues/579), [#582](https://github.com/danhicks96/ostrog-public-ci/issues/582) and [#362](https://github.com/danhicks96/ostrog-public-ci/issues/362) for hoarding, need and asking. Observe acts via [#173](https://github.com/danhicks96/ostrog-public-ci/issues/173) and PR [#1074](https://github.com/danhicks96/ostrog-public-ci/pull/1074) before extending [#174](https://github.com/danhicks96/ostrog-public-ci/issues/174), [#126](https://github.com/danhicks96/ostrog-public-ci/issues/126), [#118](https://github.com/danhicks96/ostrog-public-ci/issues/118), [#122](https://github.com/danhicks96/ostrog-public-ci/issues/122) and [#299](https://github.com/danhicks96/ostrog-public-ci/issues/299). Compare [#359](https://github.com/danhicks96/ostrog-public-ci/issues/359) and [#217](https://github.com/danhicks96/ostrog-public-ci/issues/217) for repair of trust.

**Missing link** — A worker promised stone to a neighbor. Their household needs a roof and the public store may spoil. Track who promised what to whom, the opportunity cost, each participant's consent, and what observers actually knew. Motives can include compassion, reciprocity, self-interest, loyalty, fear, shame or indifference. An action can be defensible to one person and selfish to another.

- [ ] **First test** `unseen_refusal_does_not_change_public_regard`. Remove a witness while keeping the private obligation fixed. No public update without later evidence. A person seeing only the refusal cannot know the other household's need.
- [ ] Contrast a kept, broken and renegotiated promise. Transfer real stock once. A request cannot seize a recipient's next action. Check stale requests, duplicate stories, partial repayment, migration and death.
- [ ] Trace later willingness to help, avoidance, regret, justification or amends. Distinguish private judgment from reputation and testimony. Compare ML-B022 and ML-B025. Do not require guilt or impose a universal morality score.

### E07 Discover uses from an object’s properties

**New · L**

**Requires** E02 and a small set of observable properties

**North Star check** `traits_shown`

**Where it belongs** — Propose a narrow experiment under [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738). Connect the object catalog and [#146](https://github.com/danhicks96/ostrog-public-ci/issues/146) to [#733](https://github.com/danhicks96/ostrog-public-ci/issues/733), [#188](https://github.com/danhicks96/ostrog-public-ci/issues/188) and [#840](https://github.com/danhicks96/ostrog-public-ci/issues/840). OST-1204 already lets tools at an abandoned camp teach a craft. Check that path before adding any second route to learning.

**Missing link** — An object has physical properties and a history. Each observer has guesses about possible uses, confidence, a source and experience. Separate these from intended use and practical skill. Give common knowledge a plausible origin in upbringing. Use composable properties such as capacity, stability, edge, brittleness, material and condition so adding another shape need not add another decision rule.

- [ ] **First test** `unknown_vessel_can_hold_water`. A novice can try an unfamiliar flask as a cup without knowing its workshop use. Compare an intact and a visibly cracked vessel. Hide the catalog name from the chooser. A successful sip provides no evidence of expertise.
- [ ] A knowledgeable observer can be amused, correct, demonstrate, ignore or learn an improvised use. Require actual contact or testimony before the novice updates. A bystander behind a wall gets no automatic lesson.
- [ ] Transfer the rule to a chipped obsidian edge used to cut fiber. Compare a rounded fragment, misleading appearance and a worn edge. Track attempts, breakage and revised beliefs. A new object with equivalent properties should work without a special-case script.

### E08 Learn from an imperfect attempt or a bad teacher

**New · L**

**Requires** E07 for inferred uses, existing craft knowledge for the first test

**North Star check** `routine_memory`

**Where it belongs** — Bring the craft experiment to [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738). [#832](https://github.com/danhicks96/ostrog-public-ci/issues/832), [#232](https://github.com/danhicks96/ostrog-public-ci/issues/232), [#169](https://github.com/danhicks96/ostrog-public-ci/issues/169) and [#170](https://github.com/danhicks96/ostrog-public-ci/issues/170) cover lessons and testimony. Compare the ice decision in [#120](https://github.com/danhicks96/ostrog-public-ci/issues/120) and PR [#1032](https://github.com/danhicks96/ostrog-public-ci/pull/1032). PR [#1047](https://github.com/danhicks96/ostrog-public-ci/pull/1047) tracks the backlog update for fear transmission, not a second implementation. [#481](https://github.com/danhicks96/ostrog-public-ci/issues/481), [#135](https://github.com/danhicks96/ostrog-public-ci/issues/135) and [#151](https://github.com/danhicks96/ostrog-public-ci/issues/151) cover childhood and transmission. Reuse the last craft holder's carving in OST-905 and the tool evidence in OST-1204. Compare ML-B006, ML-B019, ML-B021 and ML-B028.

**Missing link** — Distinguish familiarity, confidence, technique, actual skill and quality of the result. Evidence from practice, observation, a willing mentor, a rival's rumor or an artifact can disagree. An overconfident helper may damage material. The world records the failure while the helper can blame the wrong cause.

- [ ] **First test** `failed_joint_spends_stock_once`. Reproduce one failed workshop joint from known input, skill, method and condition. Account for the defective part, recoverable offcuts and waste. Interrupt and reload before completion. No duplicated input, reward or lesson.
- [ ] Compare the next attempt with only feedback changed. Require an attributable difference in belief, confidence or chosen method in a controlled case. A lucky success need not teach the right explanation. Repeating an account from one source is not independent corroboration.
- [ ] Remove the last teacher before a demonstration. Trace loss, partial copying, a surviving inscription, migration or independent rediscovery through distinct evidence. A learner may decline or misunderstand. Birth and occupation confer no global recipe list.

### E09 Build one wall in stages as supplies and helpers change

**New · L**

**Requires** E05 for adoption, E06 for commitments, E08 for workmanship

**North Star check** `work_share`

**Where it belongs** — Build on [#733](https://github.com/danhicks96/ostrog-public-ci/issues/733)'s [construction review](https://github.com/danhicks96/ostrog-public-ci/issues/733#issuecomment-7195517540), [#133](https://github.com/danhicks96/ostrog-public-ci/issues/133) and [#146](https://github.com/danhicks96/ostrog-public-ci/issues/146). Respect [#1006](https://github.com/danhicks96/ostrog-public-ci/issues/1006) and PR [#1013](https://github.com/danhicks96/ostrog-public-ci/pull/1013) for access, [#998](https://github.com/danhicks96/ostrog-public-ci/issues/998) and PR [#1001](https://github.com/danhicks96/ostrog-public-ci/pull/1001) for stale hauling, and [#573](https://github.com/danhicks96/ostrog-public-ci/issues/573) for fear of heights. Check existing reservations, deliveries, stairs and support before adding state.

**Missing link** — In `systems/settlement.rs`, a wall order currently compares block stock with the entire need. Extend the per-tile material record in `systems/work.rs`. A worker can finish a section, run out, wait for delivery, ask to release a promise or change method. Retain who placed each section, inputs, time, method, quality and later repairs.

- [ ] **First test** `seven_free_blocks_cannot_build_eight_stone_tiles`. Of 12 blocks, four are committed elsewhere and one other block is unusable. A builder who actually knows this can allocate at most seven without a new delivery or renegotiation. A mistaken estimate cannot create stock. Vary delivery time alone and check who noticed it.
- [ ] Start with blocks and planks. Preserve completed tiles when switching materials. Test two crews racing for the last unit, an interrupted haul and a missing specialist. Reconcile stock, in-transit goods, installed material, salvage and losses after reload. Reservations are claims on stock, never extra inventory.
- [ ] Then model access to one upper section. An inhabitant may prepare a platform, another shape material and another assemble. Verify safe reach, loss of access halfway, dismantling and reuse. Add brick preparation, mortar and curing only once real inputs and time exist. No required cast of workers or decorative construction stages.

### E10 Let a winter reveal a hidden weakness

**Extend · L**

**Requires** Existing roof and snow rules first, E09 for mixed construction

**North Star check** `repeat7`

**Where it belongs** — Use the flood and prevention questions in [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738) and the damage review in [#737](https://github.com/danhicks96/ostrog-public-ci/issues/737). [#449](https://github.com/danhicks96/ostrog-public-ci/issues/449) covers the weather regime, [#185](https://github.com/danhicks96/ostrog-public-ci/issues/185), [#187](https://github.com/danhicks96/ostrog-public-ci/issues/187) and [#431](https://github.com/danhicks96/ostrog-public-ci/issues/431) cover personal exposure. [#832](https://github.com/danhicks96/ostrog-public-ci/issues/832), [#571](https://github.com/danhicks96/ostrog-public-ci/issues/571), [#572](https://github.com/danhicks96/ostrog-public-ci/issues/572), [#573](https://github.com/danhicks96/ostrog-public-ci/issues/573) and [#574](https://github.com/danhicks96/ostrog-public-ci/issues/574) cover fear and recovery. Coordinate with [#484](https://github.com/danhicks96/ostrog-public-ci/issues/484) and [#486](https://github.com/danhicks96/ostrog-public-ci/issues/486) on maintenance. Reuse OST-903 wetness and inspect OST-1302 for salvage precedent.

**Missing link** — `building.rs` already models unsupported structures and snow. The clearing rule in `systems/settlement.rs` reads actual snow versus bearing capacity. Keep that truth for physics. Test whether a worker has evidence such as sagging, visible buildup, inspection, past experience or a credible warning. Weather proceeds independently of project progress.

- [ ] **First test** `same_snow_different_support`. Hold weather and materials fixed, change one support and compare load, damage and intact outcomes. Then hold structure fixed and change only the witness. Perception alone must not change physical damage before an action.
- [ ] Interrupt construction with a real storm. Trace the affected section, blocked access, recovery, lost supplies, injuries if any and delayed repair. Reconcile debris and salvage. Compare a supported roof, an overloaded roof and a false alarm.
- [ ] Let one witness blame timber while an inspector suspects a missing support. Follow one explanation into later design or preventive maintenance. A careful community might avoid collapse and leave descendants doubting the cost. Report prevention opportunities and uneventful winters too.

### E11 Let repeated work turn a room into an institution

**Extend · L**

**Requires** E04, E06 and E08, plus a usable place

**North Star check** `traits_shown`

**Where it belongs** — Extend [#733](https://github.com/danhicks96/ostrog-public-ci/issues/733)'s [locally developed occupations](https://github.com/danhicks96/ostrog-public-ci/issues/733#issuecomment-7196327213) and [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738). Connect [#114](https://github.com/danhicks96/ostrog-public-ci/issues/114), [#130](https://github.com/danhicks96/ostrog-public-ci/issues/130), [#285](https://github.com/danhicks96/ostrog-public-ci/issues/285) and [#829](https://github.com/danhicks96/ostrog-public-ci/issues/829) to room use, [#151](https://github.com/danhicks96/ostrog-public-ci/issues/151) and [#578](https://github.com/danhicks96/ostrog-public-ci/issues/578) to succession, and [#221](https://github.com/danhicks96/ostrog-public-ci/issues/221) and [#235](https://github.com/danhicks96/ostrog-public-ci/issues/235) to customs. Compare ML-B032 and ML-B033. Reuse OST-315 ([#491](https://github.com/danhicks96/ostrog-public-ci/issues/491)) for household furniture and OST-553 ([#562](https://github.com/danhicks96/ostrog-public-ci/issues/562)) for work-hour measurements.

**Missing link** — Several people may carry supplies to the same sheltered place, tend others and teach there. Track repeated function, access, recognizable equipment and who actually relies on it. Someone can start seeking care there before a local name for the infirmary exists. An outsider can misunderstand the room. Distinguish personal habits, occupations, transferable practices and institutions.

- [ ] **First test** `unused_beds_do_not_create_an_infirmary`. Compare equal equipment with and without witnessed care. Show a later changed destination based on prior care. A label alone must have no mechanical effect.
- [ ] Let the original practitioner leave. Compare a trained successor, an absent successor and a visiting practitioner who brings another method. Test disagreement, mixed uses, relocation, lapse and revival. Roles follow competence and consent.
- [ ] Compare life histories and actual behavior across seeds, including quiet households. Record divergent uses of similar rooms and similar uses in different rooms. Reuse the local hearth experiment's participation evidence where possible. A new name for identical behavior does not demonstrate diversity.

### E12 Continue a lived valley through the opening of the game

**New · L**

**Requires** A versioned setup decision and E01, then add E05–E11 incrementally

**North Star check** `births_per_joiner`

**Where it belongs** — Research under [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738) with [#151](https://github.com/danhicks96/ostrog-public-ci/issues/151) for family continuity. [#56](https://github.com/danhicks96/ostrog-public-ci/issues/56), [#58](https://github.com/danhicks96/ostrog-public-ci/issues/58), [#62](https://github.com/danhicks96/ostrog-public-ci/issues/62), [#63](https://github.com/danhicks96/ostrog-public-ci/issues/63) and [#839](https://github.com/danhicks96/ostrog-public-ci/issues/839) concern reading history. Keep their display work separate from generating the events. Preserve D18's epoch, D69's geography and D71's read-only opening reel. Review changes to the empty-valley premise explicitly.

**Missing link** — `deep.rs` already models communities, loss and ruins, but its house generator uses one material draw for a group and its final pass ends surviving hamlets. Choose generation and decision rules before setup, including the experimental Godot path that currently assigns policy after `World::from_setup`. Retain the original mode for existing worlds. Record founding conditions, initial knowledge and rule versions.

- [ ] **First test** `arrival_boundary_preserves_a_pending_repair`. In a small reference valley, suppress the portal in both branches. Compare uninterrupted ticks with generation, save, restore and continuation across the same time. Require equal named inhabitants, relationships, commitments, inventories, work in progress, knowledge, weather, events and next decisions.
- [ ] Then admit newcomers. Generate their upbringing in their own origin. No automatic knowledge of an old local failure. Check a living resident, an abandoned repair, a disputed site and a valley never occupied. Preserve references to the dead. No resetting ownership or forcing an evacuation.
- [ ] Run one productive activity through one winter and two generations. Remove a witness or teaching link. Follow a surviving scar, family story, wrong explanation or lost technique to later behavior. Watching, skipping or replaying the reel cannot affect the result. Do not invent a ruin to make a story interesting.

### E13 Scale living history without inventing detail

**New · L**

**Requires** E12 as an uninterrupted reference run

**North Star check** `repeat7`

**Where it belongs** — Propose a separate scale experiment under [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738). Compare [#914](https://github.com/danhicks96/ostrog-public-ci/issues/914) for live performance, [#893](https://github.com/danhicks96/ostrog-public-ci/issues/893) and PR [#889](https://github.com/danhicks96/ostrog-public-ci/pull/889) for save reliability, and [#839](https://github.com/danhicks96/ostrog-public-ci/issues/839) for returning viewers. These do not define a world-generation budget. Reuse ML-08, ML-B105, ML-B110 and ML-B125.

**Missing link** — `setup.rs` defaults to 500 regional and 150 valley years. Use detailed simulation as the reference, then test quiet intervals and distant communities separately. Reconcile `realm/sites.rs`, `realm/live.rs`, `deep.rs` and `past.rs` so a person or stockpile cannot exist in two places at once.

- [ ] **First test** `storm_interrupts_a_quiet_interval`. Advance only to the earliest relevant change, including a storm mid-build, exhaustion of supplies, a birth, departure or a promised delivery. Account for time, consumption, travel, aging, work and decay. A skipped event that changes available choices fails the test.
- [ ] Promote and demote a remote community while a worker migrates with tools and a debt. Preserve identities, balances, commitments and sources. If the summary only recorded a loss, leave witness and cause unknown. Inspecting a remote site cannot change its future.
- [ ] At matched seeds compare survival, settlement dates, repairs, migration, loss of skills, injuries, runtime, peak memory, startup latency and save bytes. Include zero valley years and default depths. Set tolerances from the reference before accepting acceleration. Require exact replay within a mode. Report approximation error across modes separately.

## Source guide for the next session

- Planning and authority live in `docs/VISION.md`, `docs/NORTH-STAR.md`, `docs/DECISIONS.md`, `docs/BACKLOG.md`, `docs/MAVERICK-BACKLOG.md` and `docs/OBJECT_CATALOG.md`.
- In `crates/hf-sim/src/`, start with `mind/perception.rs`, `mind/knowledge.rs`, `systems/decide.rs`, `systems/projects.rs`, `systems/conscience.rs`, `systems/settlement.rs`, `systems/work.rs` and `building.rs`. For history use `setup.rs`, `deep.rs`, `past.rs`, `realm/sites.rs` and `realm/live.rs`. Check the creation path in `crates/hf-godot/src/lib.rs`.
- Local research notes, if available, are `docs/AUTONOMY.md`, `docs/EMERGENCE.md`, `docs/FIELDWORK.md`, `docs/GENERATIONS.md` and `docs/TRADITIONS.md`. Recheck the branch and experimental policy before quoting a run.
