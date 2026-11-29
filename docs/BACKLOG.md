# Ostrog development backlog

This is the public backlog for developers working on Ostrog. `OST-` IDs are stable: use them in public claims and PRs, and keep them if an entry moves sections or changes state. Only link public PRs and published release pages here. Maintain any crosswalk to previous trackers separately; it does not belong in this file or in public PR metadata.

## Claiming and closing work

1. Pick a `Ready` item. Open a small public PR against `main` changing only that entry to `Claimed` and adding your public name or initials. A claim wins **only when its PR lands**. A draft, open PR, or mention is not a reservation. If someone else already has a claim PR open, pick another item rather than starting a duplicate.
2. Once the claim lands, the listed developer is responsible for the implementation. Put the backlog ID in the implementation PR and add a public PR reference to the entry when it goes into review. Do not start or continue a second implementation of claimed work. Transfer or release a claim with a landed backlog update before another developer starts.
3. Keep unrelated work separate. Check existing claims and public PRs for overlapping modules or files before starting. Share implementation results and unresolved checks in the public PR, without private references or data.
4. A verified public implementation PR already in progress when an item is added may be listed directly as `In review`, with its developer and public PR link. This does not bypass claims for new work. Do not duplicate an implementation marked `Claim pending` while its handoff is being reviewed.
5. Move to `Landed` only after the implementation PR merges and its stated acceptance checks are met. Mark `Released` only after verifying the change is included in an actual published release, and link that release. A branch, green CI run, merge or unreleased tag is not a published release.

**States:** `Ready` (available to claim), `Claim pending` (a claim or port is in progress; not a landed claim, but do not duplicate it), `Claimed` (claim landed), `In review` (claimed work has an implementation PR), `Waiting on dependencies` (required code or measurement is not yet available), `Landed` (accepted and merged), `Released` (verified in a published release), `Release-gated` (a named capability must ship before work starts), `Stretch` (not ready for a claim). Record an owner and a public PR link when verified. `None` means no owner or PR; `Pending` means the public record is not yet available.

## Milestones and parallel work

The milestone labels group related work; they do not promise a release date. Each entry names its own acceptance checks. Pending ports and dependent entries are not open for duplicate work.

### OST-218 · The dead are brought to mind by their grave, their things and their child

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#768](https://github.com/danhicks96/ostrog-public-ci/pull/768)

A widow carried the dead partner's blade and nothing linked it to them. Each hour a bereaved person is now reminded of the dead by their grave in sight, an item whose story names them, or their child nearby, once a day.

**Acceptance:** A widow carrying an item whose story names the dead gets a Reminded thought within the hour and not again within the day; a FIXLOG entry is in the PR.

### OST-550 · A grief daze is spent at the grave

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#764](https://github.com/danhicks96/ostrog-public-ci/pull/764)

A daze of grief for someone lost stood the mourner in place. It now walks them to the grave and stands them there for the daze, when they know of one.

**Acceptance:** A grief daze with a grave twelve tiles off ends with them at the grave in `Activity::Mourning` within two hours; with no grave it is spent in place.

### OST-217 · Mourners visit the grave

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#763](https://github.com/danhicks96/ostrog-public-ci/pull/763)

Graves were read only by strangers. A bereaved person now walks to the grave of someone they lost, once a day when secure, and stands there an hour; each visit eases the loss a little.

**Acceptance:** A fed, sheltered widow stands at the partner's grave in `Activity::Mourning` within five days; the guard tests and a FIXLOG entry are in the PR.

### OST-216 · A widow does not take a new partner for weeks

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#762](https://github.com/danhicks96/ostrog-public-ci/pull/762)

The only bar to a new pairing was a seven-day thought, so the widowed re-paired on day 8. Pairing is now barred while a close partner's death is under about twenty days old (fourteen to twenty by independence).

**Acceptance:** A widow is barred at days 8 and 11 and free by day 25; the guard test and a FIXLOG entry are in the PR.

### OST-215 · Mourning: a loss that stays and eases over weeks

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#749](https://github.com/danhicks96/ostrog-public-ci/pull/749)

A death left a seven-day thought. Each bereaved partner, child or parent now carries a record that weighs on mood as a Mourning thought and eases by half every third of forty (or twenty) days.

**Acceptance:** A widow at bond 0.9 carries at most -0.1 at day 20 and nothing at day 60; the guard test and a FIXLOG entry are in the PR.

### OST-323 · A break daze lasts hours, not a day

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#748](https://github.com/danhicks96/ostrog-public-ci/pull/748)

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

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Opinion never changes with time apart. After three days without in-person contact, fade living ties once a day toward zero, or a +0.3 partner/kin baseline, using the proposed warmth-dependent rate. Leave opinions of the dead unchanged and use stable agent and relationship order without random draws. Tracking issue: [#289](https://github.com/danhicks96/ostrog-public-ci/issues/289).

**Acceptance:** Tests in `crates/hf-sim/tests/social.rs`: `ties_fade_without_meeting` (two at +1.0 kept 40 days apart end below +0.6); `kin_fade_to_a_floor_not_to_nothing` (a parent kept 200 days apart stays at or above +0.3); `a_grudge_cools_untended` (-0.8 kept 60 days apart ends above -0.4); `the_dead_are_not_faded`. Done when the tests pass and the required ties census on seed 5 shows top-5 saturation at day 600 below 60% (from 91%).

### OST-389 · Familiarity never falls, so someone met once years ago is as well known as a sister

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Familiarity only rises. After the same grace as opinion fading, multiply familiarity by 0.997 daily, remembering when it has reached 0.8 so a well-known living person retains a 0.3 floor. Familiarity with the dead can fade to 0.1; weaker acquaintances can fall below 0.3. Preserve old saves with a defaulted field. Tracking issue: [#291](https://github.com/danhicks96/ostrog-public-ci/issues/291).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::familiarity_fades_but_names_are_not_forgotten`: familiarity 1.0 kept 400 days apart ends between 0.3 and 0.4; one that never passed 0.8 can fall below 0.3. Done when the test passes and the required ties census reports a median of at least 12 of 32 ties below familiarity 1.0 at day 600.

### OST-390 · Fade rates are guesses until measured: tune them on seeds 1-8 and record the decision

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Fade rates and familiarity floors are provisional. Measure the existing ties census on seeds 1-8, all three deities, for 600 days, tune the constants against the acceptance targets, and record the proposed rates, kin baseline, familiarity floor, before/after measurements and digest change in the decision and iteration records. Tracking issue: [#294](https://github.com/danhicks96/ostrog-public-ci/issues/294).

**Acceptance:** Test: the OST-388 to a sibling item tests still pass with the tuned constants. Done when the census shows, on seeds 1-8 and all three deities at day 600: top-5 ties at >= 0.995 under 40%; median opinion toward people gone more than 100 days under +0.4; median opinion of living kin above +0.3.

### OST-392 · Opinion is one number with no memory of why: keep a list of the reasons behind it

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Opinion is a clamped running sum with no record of its causes. Add an append-only bond-kind enum, a bounded per-relation bond list, a relate_as wrapper and a recompute helper while reproducing existing opinion updates bit for bit. Old nonzero opinions load as one Other bond; expiry and behavior changes belong to later slices. Tracking issue: [#299](https://github.com/danhicks96/ostrog-public-ci/issues/299).

**Acceptance:** Tests in `crates/hf-sim/tests/social.rs`: `bonds_reproduce_old_opinion_exactly` (a scripted run of 200 mixed `relate` calls gives the same `opinion` as before, bit for bit); `old_saves_load_with_opinion_as_one_bond`. Done when both pass and the world digest test is unchanged.

### OST-393 · A thousand ordinary chats outweigh a rescue: cap how much routine talk can add, and let it expire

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

### OST-397 · Once bonds expire, thirty years side by side would count for nothing: add a slow "years together" term

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Expiring recent bonds would otherwise discard years together. Include 0.3 times the existing remembered attitude and the +0.3 kin/partner baseline when recomputing opinion, replacing the earlier opinion-fade mechanism while retaining contact and familiarity behavior. Tracking issue: [#312](https://github.com/danhicks96/ostrog-public-ci/issues/312).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::long_years_together_outlast_the_bonds`: two with 200 days of good company memories, then 30 days apart, keep opinion above +0.2; two strangers with one recent chat do not. Done when the test passes.

### OST-398 · Bond values and stack caps are guesses until measured: tune them on seeds 1-8 and record the decision

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Bond values and stack caps are provisional. Measure seeds 1-8 under all three deities for 600 days, tune the bond shape table and check the existing friendship/dislike bands. Record the proposed table, measured comparisons and digest change. Tracking issue: [#315](https://github.com/danhicks96/ostrog-public-ci/issues/315).

**Acceptance:** Test: the OST-392 to OST-397 tests pass with the tuned table. Done when the census shows, on seeds 1-8 and all three deities: top-5 ties at >= 0.995 under 15%; median living colonist with 1 to 5 ties above +0.4 ("friend" band) and at least one below -0.3 in two of three; `made_up` at least 20 per seed.

### OST-399 · A partner away for weeks or sent into exile is never missed by the one left behind

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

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

**Milestone:** Make the inner life visible and trustworthy · **State:** In review · **Developer:** Tamsin (TS) · **Public PR:** [#727](https://github.com/danhicks96/ostrog-public-ci/pull/727)

Add a `Lonely` thought, appended to the thought list, that appears while an awake person's social need is low and fades when it recovers. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

**Acceptance:** An awake person with a low social need gets the thought and it clears after recovery; a sleeper does not. The thought enum gains the new variant at the end, old saves load unchanged, and the Catch Up and breakdown-explanation ranking still pass.

### OST-1102 · Draw Gourmet and Tidy traits from the genome

**Milestone:** Make the inner life visible and trustworthy · **State:** In review · **Developer:** Tamsin (TS) · **Public PR:** [#743](https://github.com/danhicks96/ostrog-public-ci/pull/743)

Draw the Gourmet and Tidy traits from the genome so that people can have them. Check current owners and overlapping public work before starting; do not touch unrelated behaviour.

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

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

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

### OST-429 · Partings, jealousy and straying are untuned: count them on seeds 1-8 and set their rates

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Partings, jealousy and straying have no measured rates. Extend the ties census after those behaviors land, run seeds 1-8 with all three deities for 600 days, tune the constants and record proposed rates, measured comparisons and digest changes. Tracking issue: [#94](https://github.com/danhicks96/ostrog-public-ci/issues/94).

**Acceptance:** Test: the OST-425 to OST-428 tests pass with tuned constants. Done when, across seeds 1-8: partings are 5-20% of pairings; at least one jealousy episode per 200 days per seed; discovered affairs at most a third of partings; births per run within 10% of the pre-change census.

### OST-431 · An exile is felt by nobody: no system reads the "exiled" event

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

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

### OST-435 · How the valley reacts to exiles is not counted: add it to the census and tune it

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Exile reactions have no census. Measure re-pairing delay, following, grudges against the judge after thirty days and returns. Run seeds 1-16 under all three deities for 600 days, tune the reaction constants and record a proposed decision and measured history entry. Tracking issue: [#105](https://github.com/danhicks96/ostrog-public-ci/issues/105).

**Acceptance:** Test: the OST-431 to a related item tests pass with tuned constants. Done when, over the seeds with exiles: no partner re-pairs within 20 days; half or more of the exiled's kin hold a grudge against the judge at +30 days; at least one follow per 10 partnered exiles.

### OST-437 · Every couple is equally likely to have a child: nobody wants children more or less than anyone else

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Every eligible couple has the same chance of a child. Give each person a saved desire for children drawn from dispositions and a seeded term, modified by family events, existing children and food security. Combine the two desires while retaining the current mean chance before tuning. Tracking issue: [#111](https://github.com/danhicks96/ostrog-public-ci/issues/111).

**Acceptance:** Test `crates/hf-sim/tests/generations.rs::couples_who_want_children_have_more`: over 400 built couple-years, the top desire quartile has at least twice the births of the bottom. Done when the test passes and seed 5's births are within 15% of before (mean unchanged; a related item tunes the level).

### OST-438 · A couple who want a child never do anything about it: no home made ready, no staying near

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Wanting a child causes no preparation. Once aims exist, let a secure couple who both want children hold a shared time-limited aim, prepare beds and stay near camp, with a birth-chance lift and recorded fulfillment or disappointment. Tracking issue: [#113](https://github.com/danhicks96/ostrog-public-ci/issues/113).

**Acceptance:** Test `crates/hf-sim/tests/generations.rs::a_couple_wanting_a_child_holds_the_aim`: two partners at desire 0.8 and secure food get the aim within a day; it ends on a birth with a fulfilment thought. Done when the test passes.

### OST-444 · Children grow up with none of their family's friends or enemies, except through a formal feud

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Children acquire none of their parents' ordinary friends and enemies. At coming of age, inherit faint bounded contributions from the strongest parental and foster ties to living community adults. Let those contributions fade unless personal experience confirms them, and record the strongest in the coming-of-age event. Tracking issue: [#135](https://github.com/danhicks96/ostrog-public-ci/issues/135).

**Acceptance:** Test `crates/hf-sim/tests/childhood.rs::a_child_comes_of_age_with_the_family_friends`: a mother at +0.9 to A and -0.8 to B; at coming of age the child holds a positive `Inherited` bond to A and a negative one to B, both gone 130 days later if untended. Done when the test passes and the a related item census reports the share of comers-of-age holding an inherited tie.

### OST-482 · An exiled partner never once comes back to see the one they left: let former members visit their kin

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Former members never visit their surviving kin. Once the off-map records exist, schedule seeded short visits by living former members, retaining their identity while they travel and visit. Record arrival and departure; visitors use ordinary needs and social behavior without becoming community workers or members. Tracking issue: [#205](https://github.com/danhicks96/ostrog-public-ci/issues/205).

**Acceptance:** New test `crates/hf-sim/tests/visitors.rs::an_exiled_partner_comes_back_to_see_their_kin`: a scenario exile whose partner stays in the valley comes back within 60 days, reaches the partner's home, talks to them, and leaves again; one with no kin left never comes. Done when the test passes and `tools/enum_order.py` passes.

### OST-483 · Nobody ever marries in from outside: let a courted visitor stay, or take their partner home

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Visitors cannot become partners who join or take someone home. Permit eligible adult visitors to pair after their stay under the proposed mutual-opinion rule, then choose once whether the visitor joins or the valley partner leaves with them. Keep the destination, realm relationship and direction in recorded history. Tracking issue: [#206](https://github.com/danhicks96/ostrog-public-ci/issues/206).

**Acceptance:** New test `crates/hf-sim/tests/visitors.rs::a_visitor_who_is_courted_marries_in`: a scenario visitor and an unpartnered valley adult at opinion 0.8 each pair during the visit, and either the visitor is a member of the community afterwards or the valley adult is in `overworld.gone` bound for the visitor's site; the figure's `partner` is set. Done when the test passes and `tools/enum_order.py` passes.

### OST-603 · Find out why couples have about a third of the children the birth dice allow

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Observed births are below those predicted by the nominal dice, but the blocking gate is unknown. Extract a shared read-only birth-gate helper used by births and a new census so the checks cannot drift. Count couple-days by gate and actual births on seeds 1-8 under all three deities for 600 days; report the measured cause without changing behavior. Tracking issue: [#132](https://github.com/danhicks96/ostrog-public-ci/issues/132).

**Acceptance:** Test `crates/hf-sim/tests/generations.rs::births_census_counts_a_built_couple`: a built couple, one partner aged 50, gives all days stopped at the age gate (the counting is a pub fn in `crates/hf-sim/src/systems/life.rs`, e.g. `birth_gate(w, a, b) -> Gate`, which `births` itself then calls so the two cannot drift). Done when the census table for seeds 1-8 is in the issue and fix log.

### OST-604 · Birth rates are set by a guessed constant and a population cap: tune them so families reach a third generation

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

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Story (OT) · **Public PR:** Pending

A warning sign stays open five days and the devout set out to pray over it every few hours, so one warning sends the same person to the shrine again and again. Remember the signs each person has prayed over (bounded to 8) and do not send them for the same sign twice. Grief and loss are unchanged.

**Acceptance:** One open bad sign sends each devout member to pray once over five days; a second bad sign sends each a second time. A FIXLOG entry is added.

### OST-506 · Tell a realm story only when most sitters lack it

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Story (OT) · **Public PR:** Pending

One newcomer in the circle is enough for the whole hearth to hear the same battle again. Count a realm story as fresh only when at least half of the other sitters lack it, and pick the story the most sitters lack.

**Acceptance:** Eight sitters, seven holding a story: it is not told that evening. With four lacking it, it is told and all four hold it. The existing stranger-tells-their-peoples-story test still passes. A FIXLOG entry is added.

### OST-165 · Read a grave once, even after the account of it is forgotten

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Story (OT) · **Public PR:** Pending

A person keeps at most 24 accounts, and a grave reading is the first kept account to go, so the same person reads the same grave again within weeks. Give each person a bounded list (64, oldest out) of the deaths whose graves they have read, and skip those graves in the reading step. The account limit is unchanged.

**Acceptance:** A newcomer beside a grave reads it once; after 30 told accounts push the reading out, ten more hours there give no second reading. The existing "read by one who came after, and the reading can be wrong" test still passes. A FIXLOG entry is added.

### OST-136 · Show the dead in the People panel

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Story (OT) · **Public PR:** Pending

The People panel lists only the living, so someone followed for years disappears on death. Add a "Remembered" tab beside "Living", filled from the simulation's list of the dead, with Inspect only and a filter (this season, this year, all).

**Acceptance:** A built list of three dead rows fills the tab with three Inspect buttons and no Follow, and the "this season" filter keeps one. A FIXLOG entry is added if behaviour changes.

### OST-130 · Count the first-days grace from the latest party

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Story (OT) · **Public PR:** Pending

Every "first days" grace (newcomer grace, bands not yet knowing of the valley, the deity's first day, fate's settled days) counts from the first portal, so a party arriving years later would get none. Add the tick of the latest party's arrival (zero on old saves, meaning the first portal) and count those four graces from it. Calendar years keep counting from the first portal. Nothing sets the new tick yet.

**Acceptance:** With the latest arrival set to today in a world opened 400 days ago, no band sets out within four days and the calendar year is unchanged. The world digest is unchanged. A FIXLOG entry is added.

### OST-357 · Count consecutive nights on the ground

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Story (OT) · **Public PR:** Pending

A week sleeping on the ground weighs the same as one night, because the thought is refreshed rather than stacked and nothing remembers how many nights in a row a person has slept rough. Give each person a count of consecutive rough nights (reset by a night in a bed) and make the slept-on-the-ground thought weigh a little more for each night in a row, up to a cap.

**Acceptance:** Seven rough nights in a row weigh more than one; a night in a bed resets the count. A FIXLOG entry is added and any simulation digest change is explained in the PR.

### OST-354 · Every house gets a table, two stools and a chest unasked: build furniture only when someone takes it up

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The planner posts tables, stools and chests automatically. Instead leave furnishing suggestions that a person with order at least 0.6 adopts. Record a Furnish project with its adopter and retain the real production and placement chain. Tracking issue: [#130](https://github.com/danhicks96/ostrog-public-ci/issues/130). Intake review: Initially adopt for order at least 0.6 alone. The MakeFine and AteWithoutTable alternatives are added only with their defining slices; household ownership retains the stated fallback.

**Acceptance:** Test `crates/hf-sim/tests/suggestions.rs::a_table_is_built_only_when_someone_takes_it_up`. Test `suggestions.rs::an_orderly_householder_takes_up_the_table`. Done when: both pass, and `builders_census` shows furniture ≥ 90% decided by a person.

### OST-355 · A house is the colony's, raised for a figurehead: let a household take up its own, one each at a time

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Home proposals use a community figurehead and one community-wide construction slot. Let a household member with a relevant want propose its own home, size it for the household and record its owners. Allow one active home per household and at most two per community. Tracking issue: [#133](https://github.com/danhicks96/ostrog-public-ci/issues/133).

**Acceptance:** Test `crates/hf-sim/tests/suggestions.rs::the_one_who_took_up_the_house_sleeps_in_it`. Test `suggestions.rs::two_households_may_build_at_once_but_not_three`. Done when: both pass, and seeds 1-4 at 300 days show no rise in rough nights against today's `sleep_rough` census.

### OST-358 · After nights on the ground with no bed to be had, nobody puts up a shelter for themselves: let them

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Someone repeatedly sleeping rough cannot put up a shelter. Offer RaiseShelter after at least two rough nights when no free reachable bed is known, food is secure and no owned sleeping-place order is unfinished. Reuse the existing lean-to site search and post an owned material-backed construction order. Tracking issue: [#144](https://github.com/danhicks96/ostrog-public-ci/issues/144).

**Acceptance:** Test `crates/hf-sim/tests/lean_to.rs::three_nights_on_the_ground_with_logs_and_hides_at_hand_raise_a_lean_to`. Test `lean_to.rs::nobody_raises_a_lean_to_beside_a_free_bed_they_know`. Test `lean_to.rs::a_hungry_camp_gathers_food_before_poles`. Done when: all three pass, and the `sleep_rough` census on seeds 1-4 at 300 days shows rough nights at least halved.

### OST-359 · A lean-to someone built for themselves would go to whoever reaches it first that night: make it theirs

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A personally built lean-to could be used by whoever arrives first. Carry the owner of a completed sleeping-place construction order onto its structure so the own-bed and other-owner preference rules apply. Tracking issue: [#147](https://github.com/danhicks96/ostrog-public-ci/issues/147).

**Acceptance:** Test `crates/hf-sim/tests/lean_to.rs::a_lean_to_is_its_builders_bed_and_others_do_not_take_it`. Done when: it passes.

### OST-361 · Nothing measures whether people sleep in the same bed from night to night: extend the sleep_rough census

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The rough-sleep census does not measure habitual beds or contention. Record each sleeper and bed per night, report the share of bed-nights in each sleeper's most-used bed, distinct beds per person per ten nights, and failures caused by a taken bed. Tracking issue: [#156](https://github.com/danhicks96/ostrog-public-ci/issues/156).

**Acceptance:** Test `crates/hf-sim/tests/sleep_bed.rs::sleep_census_counts_bed_changes`, through a helper on a scripted two-night case. Done when: the census prints the baseline for seeds 1-4 at 120 days.

### OST-362 · People pass their own bed for a nearer free one, and lie in others' beds: prefer one's own and avoid another's

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Sleep choice favors the nearest available bed without respecting ownership. Include the person's own bed among candidates, prefer it by a factor of 1.5, reduce another present living owner's bed to 0.25, and retain normal weight for absent or dead owners. Compose this with room quality and propose the D72 amendment. Tracking issue: [#160](https://github.com/danhicks96/ostrog-public-ci/issues/160).

**Acceptance:** Test `crates/hf-sim/tests/sleep_bed.rs::ones_own_bed_is_chosen_over_a_nearer_free_one`. Test `sleep_bed.rs::anothers_bed_is_taken_only_when_no_other_is_free`. Done when: both pass, and the OST-361 census shows ≥ 85% of bed-nights in one's own bed and "bed was taken" ≤ 1 per 100 bed-nights on seeds 1-4.

### OST-363 · The one whose name is on a house proposal gets no more of the house than anyone: make it their household's

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The proposer of a house has no household priority in it. Record the proposer, partner, children below coming of age and fosterling as the household at marking out, then let them claim the finished house's beds before others through the claims system. Tracking issue: [#164](https://github.com/danhicks96/ostrog-public-ci/issues/164).

**Acceptance:** Test `crates/hf-sim/tests/ownership.rs::the_proposers_household_owns_the_house_and_sleeps_in_it`. Done when: it passes.

### OST-365 · Nothing says how good anyone's home is: add a pure home-worth reading and a census of it

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Fine stone is the only home-quality input. Add a pure bounded personal home_worth reading for an owned sleeping place and roof, using the existing room statistics for space, furnishings, walls, light and carvings. Add a census of per-person values every fifty days without duplicating the room-score implementation. Tracking issue: [#194](https://github.com/danhicks96/ostrog-public-ci/issues/194).

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::a_roofed_house_with_table_and_lamps_is_worth_more_than_a_lean_to`. Test `home_worth.rs::home_worth_is_pure`. Done when: both pass and the census prints for seeds 1-4.

### OST-366 · A family in a good stone house and one on bare grass feel the same: add pride and shame of home

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A fine house and bare ground feel alike. Refresh HomeProud for worth at least 0.7, and HomePoor for worth at most 0.25 after ten days since arrival. Replace the FineHouse producer with the personal home-worth reading while retaining its saved enum variant. Tracking issue: [#208](https://github.com/danhicks96/ostrog-public-ci/issues/208).

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::a_fine_house_gives_pride_and_a_lean_to_after_ten_days_gives_shame`. Done when: it passes, and on seeds 1-4 after day 100 ≥ 10% hold each.

### OST-367 · Nobody envies a neighbour's better house: add envy, with a slow and bounded souring toward the envied

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

A familiar neighbor's better home never causes envy. Add bounded, saved envy toward at most two familiar people when the worth gap reaches 0.35, with disposition-weighted daily onset, a thought and at most -0.4 opinion souring. End it when the gap closes or other causes improve opinion enough. Tracking issue: [#223](https://github.com/danhicks96/ostrog-public-ci/issues/223). Intake review: Use the reserved AIMS purpose value 63, reusing it if already defined and appending exactly that value here otherwise.

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::a_poor_sleeper_beside_a_fine_house_comes_to_envy_its_owner`. Test `home_worth.rs::envy_stops_when_the_gap_closes_and_its_souring_is_bounded`. Done when: both pass, and envy affects 2-15% of adults on seeds 1-4 after day 100.

### OST-368 · Envy would only sour people, never move them: let it turn into a want to keep up

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Envy would otherwise only sour people. Let it form OwnBed or HomeForHousehold for someone without a house, or MakeFine(carpentry) for a householder who knows the craft. The recorded cause names the envied home. Tracking issue: [#233](https://github.com/danhicks96/ostrog-public-ci/issues/233).

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::envy_of_a_better_house_becomes_a_want_to_keep_up`. Done when: it passes.

### OST-369 · Evenings are spent only at the community hearth: let a proud householder have a friend round

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Evening company gathers only at the community hearth. Offer a proud householder's table as an evening gathering place and let a nearby known friend join. After an hour together, record ordinary talk and at most one HadRound event per host per day, under the existing leisure-security gate. Tracking issue: [#238](https://github.com/danhicks96/ostrog-public-ci/issues/238).

**Acceptance:** Test `crates/hf-sim/tests/home_worth.rs::a_proud_householder_has_a_friend_round_of_an_evening`. Done when: it passes.

### OST-371 · Nothing counts how long people sleep rough or what they do about it: add streaks and answers to the census

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The sleep census lacks consecutive rough-night streaks. Track the per-person streak distribution in bands 1, 2-3, 4-7 and 8+, and the longest streak with its person. Add answer counts once the logged rough-answer chooser is available; this measurement changes no simulation state. Tracking issue: [#244](https://github.com/danhicks96/ostrog-public-ci/issues/244).

**Acceptance:** Test `crates/hf-sim/tests/sleep_bed.rs::sleep_census_counts_rough_streaks`, through the helper on a planted case. Done when: the baseline prints for seeds 1-8 at 300 days.

### OST-372 · Turned out of a bed someone else reached first, a person just gets up: remember who, and mind it a little

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Someone turned out of a taken bed remembers neither the occupant nor the slight. Identify the earlier sleeper, lower opinion of them a little, more when the bed belongs to the rejected sleeper, and name them in the reason without adding to failure counters. Tracking issue: [#247](https://github.com/danhicks96/ostrog-public-ci/issues/247).

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::turned_out_of_a_bed_one_thinks_a_little_less_of_who_was_in_it`. Done when: it passes.

### OST-373 · There is no choice of how to answer a night on the ground: add a pure chooser, logged only

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

There is no personal choice of how to answer repeated rough nights. Add a pure deterministic Answer chooser for enduring, building, asking to share, taking a bed, sulking or leaving, using dispositions and known circumstances. Initially record only the selected answer in the Why trace; enactment belongs to later slices. Tracking issue: [#250](https://github.com/danhicks96/ostrog-public-ci/issues/250).

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::opposite_temperaments_answer_a_rough_night_differently`. Test `rough.rs::the_answer_is_the_same_at_1_and_6_threads`. Digests are unchanged. Done when: all pass.

### OST-374 · Nobody ever asks a friend with a spare bed to put them up: add asking to share, with gratitude and a debt

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Nobody asks a friend for a spare bed. Enact AskToShare by walking to a host; on acceptance grant up to five nights of hospitality, gratitude and a debt, and on refusal remember it and lower opinion. Save the guest relationship and record the outcome as AskedToShare. Tracking issue: [#252](https://github.com/danhicks96/ostrog-public-ci/issues/252).

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::a_liked_householder_with_a_free_bed_takes_in_a_friend`. Test `rough.rs::a_refusal_is_remembered`. Done when: both pass.

### OST-375 · Nobody ever sleeps in an empty bed that is someone else's: allow it, with a grievance and an accusation

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Nobody takes another person's empty bed. Enact TakeBed while keeping ordinary ownership preferences elsewhere. When the owner finds out, record the grievance and hardship memory, and make an accusation when the owner's theft belief treats it as wrong. Record the taking event. Tracking issue: [#255](https://github.com/danhicks96/ostrog-public-ci/issues/255). Intake review: An owner reacts only after seeing the taker asleep in their bed while awake, on the same level, within eight tiles and in line of sight, or being told by a real witness at half strength. An empty bed on return supplies no identity or accusation.

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::a_cold_independent_one_sleeps_in_an_away_neighbours_bed_and_is_resented`. Test `rough.rs::an_owner_who_holds_taking_wrong_accuses`. Done when: both pass. Intake-review acceptance: Also test `rough.rs::an_owner_who_never_sees_the_taker_holds_nothing`: a taker gone before the owner returns causes no opinion change or offence.

### OST-376 · However long the nights on the ground, no member ever walks out: allow leaving, with a reason

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Community members never walk out over prolonged rough sleeping. Enact Leave only after eight rough nights, resentment toward at least two householders, no partner or child in the community and no held role. Reuse the existing leaving path, record why, and let close ties miss the departed. Tracking issue: [#257](https://github.com/danhicks96/ostrog-public-ci/issues/257).

**Acceptance:** Test `crates/hf-sim/tests/rough.rs::a_bitter_one_with_no_ties_walks_out_after_a_month_on_the_ground`. Test `rough.rs::a_parent_never_walks_out_over_a_bed`. Done when: both pass, and walk-outs over beds are ≤ 1 per seed per 100 days.

### OST-566 · Partners own beds in different houses and sleep apart wherever a bed is free: move a partner's claim into the other's house and let partners share one bed

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Partners can own beds in different houses and cannot share one. Move a partner's claim to a free bed in the other's house, releasing the previous claim; with no free bed keep existing claims. Prefer a partner's bed and allow exactly the owning couple to share an ordinary Bed. Tracking issue: [#575](https://github.com/danhicks96/ostrog-public-ci/issues/575).

**Acceptance:** Test `crates/hf-sim/tests/ownership.rs::partners_share_a_house_and_its_beds`: partners A and B own beds in two different houses, A's house has a free bed; after the 06:30 claim step both own beds in A's house plan. A second case: A and B both choose A's one `Bed` the same night; neither gets a `PlanFailed` "the bed was taken", and both push `Slept { in_bed: true }`. Measured: not a sim change beyond sleeping places; the sibling item's census shows partners' bed-nights in one house plan. development-history entry.

### OST-567 · Children sleep in whatever free bed is nearest: a child with no bed claims a free bed in a house where a parent owns one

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

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#747](https://github.com/danhicks96/ostrog-public-ci/pull/747)

A sleep under six hours gave no thought, so a night cut short by cold, hunger or a raid was not felt. It now leaves a small "a broken night" thought, unless it is a nap soon after a full night.

**Acceptance:** A three-hour sleep after a day awake leaves the thought and a nap soon after a night leaves none; a FIXLOG entry records the break counts on seeds 1-4.

### OST-241 · Make a break's cost last

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** Pending

A breakdown and a quarrel each knock a fixed amount off mood, and the next needs pass rebuilds mood from its terms a game-minute later, so both costs vanish at once. Replace the two direct writes with a thought that decays over days, so the cost of a break is felt the next morning.

**Acceptance:** An hour after a break the person is at least 0.15 lower in mood than the same person without it. A FIXLOG entry is added and any simulation digest change is explained in the PR.

### OST-173 · Do not repeat a suspicion without new evidence

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#700](https://github.com/danhicks96/ostrog-public-ci/pull/700)

`conditions::suspect` writes "has come to suspect" every few nights for the same two people. When someone already holds a suspicion of the same person from the same kind of evidence within the last 20 days, reinforce that memory instead of writing a new event; a new kind of evidence still counts as new.

**Acceptance:** A marked sleeper and one neighbour over 15 nights give exactly one suspected event; a bite on night 16 gives a second. A FIXLOG entry is added.

### OST-1500 · Record and query unattended simulation diagnostics

**Priority:** High · **Milestone:** Verify long-running simulations · **State:** Claimed · **Developer:** Ostrog CI (OC) · **Public PR:** Pending

Extend the opt-in decision logger with a Flight Recorder for machine soaks and desktop debugging. Survey provides world summaries and points to anomalies; focused Trace explains actual choices, attempts, failures and outcomes with stable tick and entity references; verified Replay is a follow-up that refuses to claim equivalence on divergence or missing inputs. Local read-only queries should recover useful evidence without opening the game or loading an entire recording. Keep diagnostics separate from narrative history, the Why lens, and the camera director. Any future in-game consumer reads simulation signals independently of the recorder.

**First implementation acceptance:** From an unattended run with no person selected, reopen the output in a fresh process and recover a real decision, attempt, failure and later retry; distinguish missing evidence from a recorded absence. Report capture coverage, dropped output and retention limits. Preserve the build, seed and tick range, bound resource use, leave normal runs without a trace file, and prove equal simulation digests with diagnostics on and off. No new player-facing or gameplay behavior in the first slice.

### OST-016 · Let keepers retrieve treasured tools

**Milestone:** Make people's possessions matter · **State:** Ready · **Developer:** None · **Public PR:** None

A living keeper who knows about a reachable treasured tool on the ground can walk back and pick up that exact tool without losing its story. This first slice covers tools only. Leave an equipped tool in place and defer retrieval rather than silently replacing it. Keep this separate from changes to how workers fetch ordinary tools and from inheritance or save-format changes.

**Acceptance:** In a running simulation, a keeper with an empty tool slot walks to and recovers the exact known tool, retaining its keepsake and history. An unknown, unreachable, moved, or no-longer-owned item is not taken from the old target. When a treasured tool and an ordinary stack share a tile, a non-keeper hauling the stack takes only the ordinary goods and can still complete the work. Check an already-planned haul and ordinary tool selection so neither can take a living keeper's treasure. Use focused fixtures for these cases and standard CI.

### OST-203 · Use the bounded long-memory term in mood

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#742](https://github.com/danhicks96/ostrog-public-ci/pull/742)

Mood still added every long memory together. It now reads the bounded, fading, habituating term from OST-202.

**Acceptance:** A person with 48 routine meals renewed 200 times has a long term at most 0.2 above the same person with none; the stress and break tests still pass; a FIXLOG entry records the break counts on seeds 1-4.

### OST-204 · Average the recent-memory term in mood

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#746](https://github.com/danhicks96/ostrog-public-ci/pull/746)

The recent-memory part of mood summed ten records and could add up to +2.5. It is now a salience-weighted mean scaled to +-0.3.

**Acceptance:** Ten good meals move mood by at most +0.3, one vivid hardship among nine neutral records still moves it by at least -0.05, and a FIXLOG entry records the break counts on seeds 1-4.

### OST-205 · Let the worst need bite in mood

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#708](https://github.com/danhicks96/ostrog-public-ci/pull/708)

The needs term of mood was a plain mean of the six needs centred on half-full, so one need at zero with the rest full still read as mildly pleased. It is now centred on "fine" and the neediest need bites on its own.

**Acceptance:** A person with hunger at zero and every other need full, no memories or thoughts, has mood at most -0.3; with every need at 0.85 the needs term is mildly positive. A FIXLOG entry is added and any simulation digest change is explained in the PR.

### OST-202 · A bounded long-memory term for mood

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Inner Life (OT) · **Public PR:** [#726](https://github.com/danhicks96/ostrog-public-ci/pull/726)

Mood adds every long memory together with no bound, no fading and no habituation, so a routine meal eaten for years counts as much as a loss. This adds the pure function the new mood formula will call: a bounded term that weighs recent and vivid memories and tires of routine ones. Nothing calls it yet.

**Acceptance:** The term is bounded by 0.35 whatever the store size, a routine memory reinforced 200 times adds at most a twentieth of a fresh one, a vivid loss shows among many meals, and an old memory fades. Simulation digests are unchanged.

### OST-174 · Say once that someone is whispered about

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#730](https://github.com/danhicks96/ostrog-public-ci/pull/730)

A suspicion held by three neighbours reads like one held by one. When three different community members come to hold a suspicion of the same person, say it once per person per twenty days with an appended Notable `WidelySuspected` event, and not again for a fourth.

**Acceptance:** Three neighbours who suspect a marked sleeper on different nights give exactly one `WidelySuspected` with a count of three, on the night of the third, and none after a fourth. The enum-order check passes and a FIXLOG entry is added.

### OST-507 · Tell a lived belief only to those who have not heard it from this teller this year

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#739](https://github.com/danhicks96/ostrog-public-ci/pull/739)

When no tale is fresh, the hearth teller tells "how they came to hold that ..." nightly to the same circle, and every retelling raises each listener's confidence in the belief. Record, per listener, which lived-belief telling they have heard from which teller and when; tell a lived belief (or the line about the other side of the portal) only when at least one other sitter has not heard it from this teller within a year, and pass the belief on only to those who had not.

**Acceptance:** Four sitters at a hearth with one event-sourced belief and no realm stories or tales: over ten evenings there is one telling of it; a newcomer who sits down on the sixth evening hears it once more; after a year it can be told again. A FIXLOG entry is added.

### OST-551 · Pin that mood's needs term reads thirst and warmth

**Milestone:** Make the valley feel alive · **State:** Landed · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#735](https://github.com/danhicks96/ostrog-public-ci/pull/735)

Mood's needs term already averages all six needs and takes the lowest (it landed with the thirst and warmth fix), but no test states the issue's own acceptance. Add a guard that one empty thirst, or one empty warmth, with every other need full, puts the needs term at or below -0.3 with no memories or thoughts.

**Acceptance:** The guard passes on the current code and fails if the term goes back to four needs. A FIXLOG entry records that the behaviour was already in place.

### OST-511 · Let small children listen at the hearth and not tell

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Story (OT) · **Public PR:** Pending

Everyone awake near the hearth sits, and any sitter can be the teller, so a four-month-old tells a realm battle. Keep children in the circle as listeners, but let only someone old enough tell: a realm story or an old-valley tale needs the older childhood stage, and a lived belief needs someone of age.

**Acceptance:** A hearth with a three-year-old who alone holds a realm story and two adults who lack it: the child tells nothing over five evenings and is among the listeners of the adults' tellings. A ten-year-old in the same place tells it. A FIXLOG entry is added.

### OST-549 · A grieving person and an angry one break differently

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#745](https://github.com/danhicks96/ostrog-public-ci/pull/745)

The kind of a breakdown ignores what the person feels. Read the cause first and weight the kind by it: anger at someone near brings a fight (else a tantrum), grief a daze, shame withdrawal or walking out, hunger a binge; with no cause the bag is untouched.

**Acceptance:** Over 20 seeds a person over the threshold with grief about a dead friend breaks into a daze at least half the time; with no cause the kind is as before. A FIXLOG entry is added.

### OST-543 · A birth gladdens the wider family

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#752](https://github.com/danhicks96/ostrog-public-ci/pull/752)

A birth gives the new thought to the parents only. Let the grandparents, the child's brothers and sisters and the parents' close friends be glad too: strongly for kin, a little for friends.

**Acceptance:** A staged birth with a living grandmother, an older brother, a friend of the mother at opinion 0.8 and a stranger: the grandmother and brother feel Joy about the child, the friend some, the stranger none. A FIXLOG entry is added.

### OST-542 · Give the awake out in the night dark a mild thought

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#756](https://github.com/danhicks96/ostrog-public-ci/pull/756)

Only below ground does the dark weigh on anyone; out of doors at night only sight shrinks. Give awake people out of doors at night, with no fire or lit light-giving structure within six tiles, a mild thought of the dark, and a little fear to one who fears it.

**Acceptance:** At 01:00 an awake person 20 tiles from the hearth holds the new thought within ten minutes; one beside a lit hearth does not; at 13:00 neither does. A FIXLOG entry is added and the enum variant is appended.

### OST-103 · Count who decided what got built

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#771](https://github.com/danhicks96/ostrog-public-ci/pull/771)

Add `crates/hf-sim/examples/builders_census.rs`. It steps an opening world and, for each structure finished (the `Built` and `HouseStage` events), records the project that caused it if any (`w.projects` with `work == Some(d)` or `site`), its proposer, and the hands who did the work. It prints the shares by kind: decided by a person, decided by nobody (the planner), and decider also built. Tracking issue: [#20](https://github.com/danhicks96/ostrog-public-ci/issues/20). Reads only; no simulation change.

**Acceptance:** `crates/hf-sim/tests/projects.rs::builders_census_sees_a_planner_table_as_undecided` passes through the census helper on a planted house, and the census prints today's baseline on seeds 1-4.

### OST-908 · Combat nerve reads pain, not raw wound severity

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Systems (OS) · **Public PR:** [#775](https://github.com/danhicks96/ostrog-public-ci/pull/775)

`Body::pain(now, tended_until)` is the one agreed number for how much hurts: each wound weighed by its kind and depth, eased by treatment and tending, plus illness and lasting harm. Combat's `nerve` still sums raw wound severities, so a splinted or tended person loses as much nerve as one left bleeding. Make `nerve` (for people) read `pain` instead of `battered`, keeping `battered` for the felling rule and for creatures.

**Acceptance:** `crates/hf-sim/tests/combat.rs::treatment_steadies_the_nerve` shows two people with the same open wound where the treated one has more nerve, and an unwounded person's nerve is unchanged. `docs/history/FIXLOG.md` has an entry.

### OST-134 · Tally "nothing to gather" failures by goal and how old the forager's knowledge was

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#779](https://github.com/danhicks96/ostrog-public-ci/pull/779)

Two foragers racing for one bush explained about a third of the bare-bush failures in an earlier fix; the rest were left undiagnosed. Extend `crates/hf-sim/examples/plan_failed.rs` so that at each foraging start it records the forager's knowledge of that plant (the goal that sent them, how old the entry is, whether the plant was already bare when chosen, whether it went bare on the way, whether someone else picked it since they last saw it, and the season seen against the season now) and prints failures by goal and age bucket. Reads only; no simulation change. Tracking issue: [#51](https://github.com/danhicks96/ostrog-public-ci/issues/51).

**Acceptance:** The example prints the table on seeds 3 and 8 for 200 days, and the table is pasted into the tracking issue and a `docs/history/FIXLOG.md` entry.

### OST-133 · Find out why six leavers stood on one tile for 38 hours and died of thirst

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#783](https://github.com/danhicks96/ostrog-public-ci/pull/783)

Tracking issue: #49 (OST-132, slice OST-133). In seed 6 (Relentless) on day 100, six people who had set out to leave the valley stood at one tile for 38 hours and died of thirst, while six others reached the east edge. Reproduce it with a probe example, then record which of three causes held: (a) the straight-line edge target is unreachable and the failed path is remembered, (b) every path crossed water over the head during the flood, or (c) the higher ground they fled to is a ledge whose way down was cut. Reads only; no simulation change.

**Acceptance:** A probe example prints, for each leaver at day 100 to 102, their tile, path state and whether `path_agent_to` fails and why. A `docs/history/FIXLOG.md` entry names the cause. The fixes stay as the later slices of #49.

### OST-1313 · Someone leaving the valley still drinks, eats and sleeps when a need turns critical

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#785](https://github.com/danhicks96/ostrog-public-ci/pull/785)

Tracking issue: #49 (the second slice). `society::leavers` walks someone leaving with no community, and `decide::step` skips them entirely (`crates/hf-sim/src/systems/decide.rs`, the `a.leaving && a.community.is_none()` check), so they never choose to drink, eat or sleep whatever their needs. In the report behind #49, six people leaving on seed 6 died of thirst on one tile. Let a leaver with a critical need (thirst, hunger, exhaustion) decide for that need and then go on walking, without bringing back the old problem of a hurt raider wandering inland from the edge. Note: an earlier draft of this fix was held because its drinking guard did not establish a successful departure, so the departure itself must be checked as well as the drinking.

**Acceptance:** A test in `crates/hf-sim/tests/` stages a leaver with critical thirst and water in reach, and shows that they drink and then still leave the valley; a hurt leaver with no critical need still does not wander inland. `docs/history/FIXLOG.md` has an entry.

### OST-1314 · The night watch can be kept by the same two people while strangers camp

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** Pending

Tracking issue: #788. On seed 7, after OST-1313, six nights of the hungry-neighbour scenario (`nights_with_strangers` in `crates/hf-sim/tests/threats.rs`) were watched by only two different people and no alarm was raised; on main the same seed gave four watchers and three alarms. Find out from a run of seed 7 who was named each night and why the others were not, decide whether the pass-round rule or the test is at fault, fix that one, and sweep seeds 1-10 in the tests rather than three chosen ones.

**Acceptance:** The pass-round test sweeps seeds 1-10 and passes, with the alarm assertion held across the sweep rather than per seed. `docs/history/FIXLOG.md` has an entry.

### OST-1315 · Someone leaving the valley heads for an edge tile they can reach

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** Pending

Tracking issue: #49 (a slice). `society::leavers` aims each person leaving the valley at the nearest of four straight-line edge points on the surface (`crates/hf-sim/src/systems/society.rs`, the `target` in `leavers`). If that tile is water, a ledge or otherwise not joined to where they stand, the walk fails, the failure is remembered, and the same target is tried again 200 ticks later, so they stand still. Aim them instead at the nearest edge tile they can reach, using `expedition::edge_tile` for each of the four sides from where they stand, and keep the straight-line target only when no side has one.

**Acceptance:** A test in `crates/hf-sim/tests/society.rs` stages a leaver whose straight-line edge tile is unreachable (water across the nearest side) and shows they reach a different edge and leave the valley; a leaver whose nearest edge is open still takes that edge. `docs/history/FIXLOG.md` has an entry.

### OST-539 · A community sets a night watch while strangers or beasts are about

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#778](https://github.com/danhicks96/ostrog-public-ci/pull/778)

**Tracking issue:** #530

Raiders take from the stores at night while everyone sleeps, and nobody is ever awake on purpose. When a camped band is sighted near home, or the stores were raided in the last two days, the community names a watcher from the grown, rested members (the one who has watched least), who sits up beside the stockpile until 02:00, and a second one takes it to 06:00. A watcher who sees a raider or a drawn beast near the stores raises an alarm: the sleepers nearby wake and that raid fails. Colonists decide; the player gives no orders.

**Acceptance:** With a sighted camped band one named member is awake beside the stockpile at 23:00; a raider sent at 00:30 triggers one alarm, nearby sleepers wake and no raid follows that hour; with no band about nobody watches; over six nights at least four different members watch. A FIXLOG entry is added and any enum variant is appended.

### OST-835 · Keep a fading record of what each person is known for (first slice of the reputation umbrella)

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#781](https://github.com/danhicks96/ostrog-public-ci/pull/781)

**Tracking issue:** #327

Nobody has a reputation: the only function that would compute one is never called. This slice keeps, for each person, a short record of what they have seen or heard others do ("known for"), fed from deeds already evented, and fading with time. It is held per observer, never as world truth, and no decision reads it yet. Talk, the judge, the inspect panel and the hearth tales (OST-546) build on it as later slices.

**Acceptance:** A person who sees a deed of another in their community holds a "known for" entry about them with a strength and the tick it was last reinforced; entries fade over days and are dropped when faint; the record is small and bounded; old saves load with none; a guard test shows a witnessed deed is held by the witness and not by someone far away, and that it fades. A FIXLOG entry is added.

### OST-546 · A teller at the hearth tells what a dead member of the valley was known for

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Story (OT) · **Public PR:** [#787](https://github.com/danhicks96/ostrog-public-ci/pull/787)

**Tracking issue:** #539

Thirty years of hearth tales and not one is about the valley's own dead. With the fading record of what people are known for now kept (OST-835), a hearth evening gains a third source: a teller who holds something about a member of their community who has died, told to a listener who does not hold it, scored between a fresh tale and a lived belief. Telling it gives the listener the entry and records a plain hearth tale ("how <name> ..."); the same teller does not tell the same person's tale twice within twenty days. No new event kind. The player gives no orders.

**Acceptance:** In a staged community where one person holds a deed about a dead member and two listeners do not, at the next hearth evening the teller tells it, both listeners hold the entry, and the tale names the dead person; the same teller does not repeat it within twenty days. A FIXLOG entry is added.

## Waiting on code or measurement

### OST-104 · Tell who took up building something, and why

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

**State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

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

**Milestone:** Make important events easier to follow · **State:** Ready · **Developer:** None · **Public PR:** None

**Dependencies:** Met. The folded details landed in OST-014 ([#7](https://github.com/danhicks96/ostrog-public-ci/pull/7)) and the card that shows them in OST-011 ([#650](https://github.com/danhicks96/ostrog-public-ci/pull/650)); the census uses that same card. Fixture design may inform the eventual implementation, but it is not a separate claim: the acceptance fixture must exercise the same folded summary used by the census.

**Acceptance:** Compare each eight-hour window against the chronicle in a matched census of eight seeds, three deities and 120 game-days per run. Compare only qualifying deaths, births, pairings, arrivals and departures the viewer is allowed to know. A qualifying departure is a `left` event, not a caravan setting out. Each qualifying event is represented by name. The census checks whether any event kind takes more than three lines in the folded notable details; report violations rather than adding a second cap to OST-014. Never hide a named change to satisfy this check. Report missing events, violating kinds and affected windows, not just an aggregate percentage.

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

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#714](https://github.com/danhicks96/ostrog-public-ci/pull/714)

Extend the alive report with, per game-day, the number of lines that reach the feed at notable or above, the number after folding, and the top fold keys. Tracking issue: [#408](https://github.com/danhicks96/ostrog-public-ci/issues/408). Uses the existing `view::known::told` and `view::fold::fold`.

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

**Milestone:** Make important events easier to follow · **State:** In review · **Developer:** Ostrog CI Watcher (OW) · **Public PR:** [#760](https://github.com/danhicks96/ostrog-public-ci/pull/760)

Add `crates/hf-sim/tests/support/alive.rs` with `party(n, seed)` (the `feelings.rs` builder, with a community founded and everyone joined so the hourly sample sees them) and `run_hours(w, hours, tally)`, which steps an hour at a time and feeds `AliveTally`. Tracking issue: [#78](https://github.com/danhicks96/ostrog-public-ci/issues/78).

**Acceptance:** `crates/hf-sim/tests/alive_scenarios.rs::a_party_is_sampled_every_hour` builds `party(6, 5101)`, runs 24 hours, and asserts the tally saw 6 x 24 mood samples. Simulation state is unchanged.

## Repository usability and diagnostics

### OST-1501 · Map where game data lives and how to change it

**Priority:** High · **Milestone:** Make the repo easier to navigate and profile · **State:** Claimed · **Developer:** Ostrog CI (OC) · **Public PR:** Pending

Give contributors a linked, text-first architecture map from the README. Start with world generation and the tick loop, person decisions and feedback, and the boundaries for Godot, the chronicle, saves and debug output. Add a registry of the remaining domains so missing maps are visible. For each map, document the source of truth, writers, readers, cadence, cross-thread and save boundaries, what is retained or rebuilt, and where to test and measure expensive copies, updates or writes.

**First implementation acceptance:** A contributor can trace a person decision and world change from source to screen and save without knowing the directory layout. The same PR updates maps when ownership, timing, shape, storage or consumers change. Verify links and machine-checkable anchors, reuse existing generated reference tooling where practical, and test that one fixture change to a mapped contract detects stale docs without requiring edits for unrelated refactors. Keep the docs source-only and distinguish measured costs from investigation leads.

### OST-403 · Friendship and enmity are not things a person has, only a number read off at a glance

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Relationships have only a number and an inferred label. Store append-only tie kinds with defaulted state and derive friendship, close friendship, rivalry and enmity daily with the proposed hysteresis and persistence. Add no behavior reader in this slice. Tracking issue: [#328](https://github.com/danhicks96/ostrog-public-ci/issues/328).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::friend_label_needs_time_and_holds_through_a_bad_day`: opinion held at 0.5 gives Friend on day 5, not day 4; one day at 0.3 does not clear it; a week at 0.2 does. Done when the test passes and the digest is unchanged apart from the stored labels (no behaviour reads them).

### OST-405 · Choosing whom to talk to ignores friendship and rivalry, so best friends and rivals look the same on screen

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Choosing company ignores friendship and rivalry. Apply the proposed close-friend, friend and mentoring factors to talk choice, and avoid rivals or enemies unless anger supplies a reason to approach. Tracking issue: [#333](https://github.com/danhicks96/ostrog-public-ci/issues/333).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::friends_seek_each_other_and_rivals_keep_apart`: with a CloseFriend, a stranger and a Rival equally near, over 20 decisions the friend is chosen most and the rival never. Done when the test passes and the census's talk partners per person show a top partner share above 25% (measured, not tuned here).

### OST-406 · Grief reaches anyone with opinion above 0.3 anywhere in the valley, friend or not, seen or not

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

### OST-418 · The new social verbs are untuned: count them on seeds 1-8 and set their weights

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The new social verbs have no measured rates. Count each interaction and acceptance outcome with disposition splits on seeds 1-8 under all three deities for 600 days. Tune the weights against the issue targets and record proposed values and measured comparisons. Tracking issue: [#367](https://github.com/danhicks96/ostrog-public-ci/issues/367). Intake review: Require the shared ties report and expose a pure verb tally over recorded events, including the initiator's disposition half.

**Acceptance:** Test: the OST-412 to OST-417 tests pass with the tuned weights. Done when each verb fires 100+ times per seed and under a fifth of Chat's count; warm initiators comfort at least twice as often as cold ones; insults are under a third of all non-chat verbs; breaks per run do not rise by more than 10%. Intake-review acceptance: `social.rs::verb_tally_counts_a_built_log` counts three accepted warm comforts, one refused cold comfort and two chats as 3, 1 and 2 in their respective buckets.

### OST-420 · How fast people pair is not measured anywhere in the repo: add it to the ties section of the alive report

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The repository does not measure the path from first talk to pairing. Track each unordered pair's first talk and talk count until Paired, then report days and talks as medians and quartiles and pairings within ten days after arrival. This is read-only measurement. Tracking issue: [#372](https://github.com/danhicks96/ostrog-public-ci/issues/372).

**Acceptance:** Test `crates/hf-sim/tests/social.rs::courtship_stats_from_a_built_log`: a built list of 4 talks then a pairing 9 days after the first gives median 9 days, 4 talks (the counting is a pub fn the example calls, e.g. `hf_sim::social::courtship_stats`). Done when the census run on seed 5 reproduces the probe's median (16 days) within 1 day.

### OST-421 · Liking and love are the same number, so a best friend and a sweetheart cannot be told apart

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Friendship and romantic attraction use the same value. Add defaulted romance and per-person romantic inclination, plus stable pair attraction based on disposition fit and a seeded term. Exclude close kin, children and incompatible kinds; add no behavior consumer yet. Tracking issue: [#375](https://github.com/danhicks96/ostrog-public-ci/issues/375).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::attraction_is_stable_and_not_universal` (new file): attraction(a, b) == attraction(b, a), unchanged after a save and load; among 30 built adults, fewer than half of pairs exceed 0.6. Done when the test passes and the digest changes only by the new stored fields.

### OST-422 · Two people become partners the morning their opinions cross +0.15, and neither is asked

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

The daily matcher pairs people without a proposal or refusal. Move the existing pairing effects to a shared pair helper and replace matching with a Propose interaction after established courtship. Acceptance uses mutual romance and mourning gates; refusal leaves a bounded rebuff and lowers romance. Tracking issue: [#377](https://github.com/danhicks96/ostrog-public-ci/issues/377). Intake review: Explicitly exclude household siblings arriving together even when their parent identifiers are absent; strong opening ties alone must not bypass kin exclusion.

**Acceptance:** Tests in `crates/hf-sim/tests/romance.rs`: `nobody_pairs_without_courting` (two at +1.0 opinion, familiarity 1.0, no courting, 60 days: not paired); `a_proposal_can_be_refused` (proposer's romance 0.8, receiver's 0.3: refused, `Rebuffed` held). The existing pairing guards in `crates/hf-sim/tests/qa_1020_medium.rs` (widow re-pairing, leaving ends a pairing) are rewritten to court first. Done when the tests pass and the OST-420 census shows median first talk to pairing above 25 days on seed 5.

### OST-423 · Courtship rates are untuned: set them so pairings take weeks to months without emptying the nursery

**Milestone:** Make the valley feel alive · **State:** Claimed · **Developer:** Ostrog CI (OX) · **Public PR:** Pending

Courtship duration is untuned. After the pairing census and courtship rules land, run seeds 1-8 under all three deities for 600 days, tune interaction and romance thresholds against the stated duration and population targets, and record the proposed decision and measurements. Tracking issue: [#380](https://github.com/danhicks96/ostrog-public-ci/issues/380).

**Acceptance:** Test: OST-421 to OST-422 tests pass with tuned constants. Done when, across seeds 1-8: median first talk to pairing 30-90 days; at least 1 refused proposal per 100 days per seed; share of adults paired at day 300 within 15 points of the pre-change census; births per run not lower than before.

### OST-800 · Epic M8: ship

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Epic M8: ship Tracking issue: [#142](https://github.com/danhicks96/ostrog-public-ci/issues/142).

**Acceptance:** See the tracking issue.

### OST-801 · Epic M9: breadth (content lists)

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Epic M9: breadth (content lists) Tracking issue: [#146](https://github.com/danhicks96/ostrog-public-ci/issues/146).

**Acceptance:** See the tracking issue.

### OST-802 · rng: two purpose tags share the value 56 (WORLDGEN_SCREE and CASCADE)

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

rng: two purpose tags share the value 56 (WORLDGEN_SCREE and CASCADE) Tracking issue: [#153](https://github.com/danhicks96/ostrog-public-ci/issues/153).

**Acceptance:** See the tracking issue.

### OST-803 · Grief is over in a week: the widowed re-pair on day 8, nobody visits a grave, and nothing lasting changes

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and story. The Sims plays out mourning at the urn or grave over days and lets a ghost or a keepsake bring it back; RimWorld keeps a dead spouse's or child's thought for many days with its own stacking, and a funeral gives a closing thought; Dwarf Fortress lets a death resurface years later as a long-term memory. In ostrog the loss is noticed for a week and then the person is the same as before, with a new Tracking issue: [#157](https://github.com/danhicks96/ostrog-public-ci/issues/157).

**Depends on:** OST-801, OST-830

**Acceptance:** Done when every slice is closed and, on seeds 1-8 × three deities: share of widowed people who re-pair within 10 days ≤ 10% (now 17 of 29), median gap ≥ 20 days (one year); for each death of a partner or child with a surviving mourner, the mourner's 30-day mean mood afterwards is at least 0.2 below the 30 days before (needs a sibling item); at least one grave visit by a mourner for 80% of such deaths whose grave exists; Remembered events ≤ 1 per mourner per 5 days (no spam). What would a normal person do here? Mourn for weeks, go to the grave, wear the dead one's blade and think of them, not c

### OST-804 · Mourning, grave visits and remembering need words in the feed and a line in the inspect panel

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A visit to a grave nobody can read about is invisible to a second-monitor Tracking issue: [#163](https://github.com/danhicks96/ostrog-public-ci/issues/163).

**Depends on:** OST-803

**Acceptance:** Test: `tests/why.rs::inspect_names_who_they_mourn` (a built bereavement shows the line); narration covered by a `narrate` unit test for each new event. Done when both pass and a screenshot of the inspect panel is attached.

### OST-805 · Show how someone has changed: "grew wary after Oldtooth", in the inspect panel and the feed

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Change you cannot see does not exist for a Tracking issue: [#201](https://github.com/danhicks96/ostrog-public-ci/issues/201).

**Depends on:** OST-804

**Acceptance:** Test: `tests/why.rs::inspect_says_how_they_have_changed` (a built shift shows one line naming its cause). Done when the test passes and an inspect screenshot is attached.

### OST-806 · The inspect panel lists memories as "Hardship/Place" rows: show a person's episodes in words

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Clicking a person should answer "what has happened to them": the three things they would tell you Tracking issue: [#219](https://github.com/danhicks96/ostrog-public-ci/issues/219).

**Depends on:** OST-805, OST-804

**Acceptance:** Test: `tests/why.rs::inspect_lists_their_episodes` (a built person with two episodes: both lines appear, most vivid first). Done when the test passes and an inspect screenshot is attached.

### OST-807 · An early riser up at 04:30 has only leisure to choose: the small hours must stay quiet

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and rule 7. An early riser should do the quiet first jobs (water, the fire, cooking), not wander in the Tracking issue: [#234](https://github.com/danhicks96/ostrog-public-ci/issues/234).

**Acceptance:** Test: `tests/night_sleep.rs::nobody_loiters_in_the_small_hours`. An early riser (offset -2) on day 3 between 04:00 and 06:00, with a cook order open: they work, and their wander ticks are 0. Done when it passes and `examples/night_awake.rs` shows awake-and-loitering at 02:00 no higher than today.

### OST-808 · Likes are invisible: no line says someone went to the work they love or their favourite spot

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Watcher. The click-through and the feed are where a watcher learns that this is the one who loves the Tracking issue: [#239](https://github.com/danhicks96/ostrog-public-ci/issues/239).

**Acceptance:** Test: `tests/why_lens.rs::liked_work_is_named`. A liked-work choice yields one `Chose` row a day, and the inspect list carries "loves <family>". Done when it passes.

### OST-809 · A walk with no way through leaves someone 'resting a moment' with no sign they are stuck

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

A watcher cannot tell a stuck person from one resting, so a stranded person who later starves looks idle, not Tracking issue: [#243](https://github.com/danhicks96/ostrog-public-ci/issues/243).

**Acceptance:** `crates/hf-sim/tests/activity_reasons.rs::a_walk_with_no_way_reads_waiting_for_a_way`: a person walled in, with a goal outside the walls, is `Staying { why: NoWayThrough }`, and `describe()` says "waiting for a way through". Done when no path failure produces `Loitering`.

### OST-810 · People in an observance ring, at a shrine, at a meeting or on high ground in a flood read 'resting a moment'

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

These are some of the most story-bearing moments (a rite, a pilgrimage in hard times, a flood), and they look like Tracking issue: [#246](https://github.com/danhicks96/ostrog-public-ci/issues/246).

**Acceptance:** `crates/hf-sim/tests/activity_reasons.rs::an_observance_ring_reads_at_observance`: a community at its observance; each attendee in the ring is `Staying { why: AtObservance }`. Existing observance, heresy, pilgrimage and flood tests pass. Done when `Activity::Loitering {` is set only by `decide.rs` for `Goal::Loiter` and no goal, and in tests.

### OST-811 · People at the hearth, warming at a fire, searching or dazed all stand in the same idle loop on screen

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher. The Sims and RimWorld both make a glance enough: a seated circle round a fire reads as an evening's company, and a hunched, still figure reads as someone in a bad way. Here, the most common sight on screen, half of everyone's waking hours, is one idle loop. The audit's watcher score (3/10) names "a third of them standing still" as the first thing a glance Tracking issue: [#249](https://github.com/danhicks96/ostrog-public-ci/issues/249).

**Depends on:** OST-812, OST-813, OST-814, OST-815, OST-854, OST-816

**Acceptance:** Each slice's named test (`crates/hf-godot/src/lib.rs`: `staying_reasons_have_their_poses_without_changing_priority`, `hearth_sitters_face_the_hearth`, `agent_row_carries_doing`; `tools/gd_test.gd`: `test_staying_poses_use_sit_glance_and_still_frames`, `test_a_seated_hearth_circle_is_a_gathering`, `test_agent_stride_matches_the_bridge`). `tools/shots/shot.sh` at 19:00 on seed 1 day 10 shows the hearth circle seated. A before-and-after pair goes in the PR. Probe (a sibling item) on seeds 1-8: the share of awake person-hours drawn as pose 0 falls from about 50% to under 20%.

### OST-812 · The bridge draws every standing reason with the same idle pose

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: the first step that lets a glance tell a hearth evening from a daze Tracking issue: [#253](https://github.com/danhicks96/ostrog-public-ci/issues/253).

**Depends on:** OST-811

**Acceptance:** `crates/hf-godot/src/lib.rs` tests: `staying_reasons_have_their_poses_without_changing_priority`, beside `talking_and_eating_have_dedicated_poses_without_changing_priority` (`:3931`). It sets each `Stay` on one person and asserts the pose, then asserts that a path step still gives 1 and a fresh fight still gives 6. Done when the test passes and `cargo test -p hf-godot` is green.

### OST-813 · Nobody is ever drawn sitting, though the people sheet has a seated frame

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a seated circle round a fire is the cheapest picture of an evening's company that the art already Tracking issue: [#256](https://github.com/danhicks96/ostrog-public-ci/issues/256).

**Depends on:** OST-812, OST-811

**Acceptance:** `tools/gd_test.gd::test_staying_poses_use_sit_glance_and_still_frames`: asserts `Rules.stay_frame` for 13-16 and −1 for 0. One `tools/shots/shot.sh` image of seed 1 at 19:00 on day 10 with the hearth circle seated, attached to the PR. Done when the shot shows people sitting at the hearth.

### OST-814 · A full hearth evening does not count as a gathering for the music

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: the evening is the day's social peak and the score should know Tracking issue: [#259](https://github.com/danhicks96/ostrog-public-ci/issues/259).

**Depends on:** OST-812, OST-811

**Acceptance:** `tools/gd_test.gd::test_a_seated_hearth_circle_is_a_gathering`: a row set of three pose-13 people gives `gathering == true`; three pose-0 people give false. Done when the test passes.

### OST-815 · People sitting at the hearth face any which way, often away from the fire

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a circle facing inward reads as company; a scatter facing outward reads as Tracking issue: [#262](https://github.com/danhicks96/ostrog-public-ci/issues/262).

**Depends on:** OST-812, OST-811

**Acceptance:** `crates/hf-godot/src/lib.rs` tests: `hearth_sitters_face_the_hearth`, which puts a hearth at (10,10) and a sitter at (11,11) and asserts the facing emitted points toward (10,10). Done when the test passes.

### OST-816 · There is no frame for warming hands at a fire or for a hunched, dazed figure

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a hands-to-the-fire pose and a slumped figure are the two most legible states this area Tracking issue: [#266](https://github.com/danhicks96/ostrog-public-ci/issues/266).

**Depends on:** OST-813, OST-811

**Acceptance:** `tools/gd_test.gd::test_warm_and_slump_frames_exist_on_the_people_sheet`: the sheet width covers the new columns. A contact sheet and an in-game shot, reviewed before acceptance. Done when both frames show in game.

### OST-817 · Pastimes have no data: what each is, how long, where, and who leans to it

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Pastimes vary by people and will grow (a sibling item-a sibling item). Keeping them as data lets content grow without code (a sibling Tracking issue: [#269](https://github.com/danhicks96/ostrog-public-ci/issues/269).

**Acceptance:** `crates/hf-sim/tests/leisure.rs::every_pastime_has_a_row`: every `Pastime` variant has a `PastimeDef`, and a missing row fails with its name. Done when the test passes.

### OST-818 · Children have no play: they wander, talk or stand about like adults

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

The first visible sign of childhood (a sibling Tracking issue: [#272](https://github.com/danhicks96/ostrog-public-ci/issues/272).

**Acceptance:** `crates/hf-sim/tests/childhood.rs::children_play_together_near_camp`: three children aged 6-10 in a secure camp at 10:00. Within 2 game-hours at least two are in `Leisure { Play }`, and none is more than 10 tiles from camp. `crates/hf-sim/tests/childhood.rs::a_hungry_child_does_not_play`. Done when both pass.

### OST-819 · There are no toys: a carved figure is a treasure or a store item, never a child's

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A toy gives a child a possession, a memory and a link to whoever made it. That is the small, personal history D57 wants objects to Tracking issue: [#275](https://github.com/danhicks96/ostrog-public-ci/issues/275).

**Depends on:** OST-818

**Acceptance:** `crates/hf-sim/tests/childhood.rs::a_whittled_figure_becomes_a_childs_toy`: a plain figurine in the store and a child at play. The child carries it, its history has the toy entry, and a named masterwork beside it is left alone. Done when the test passes.

### OST-820 · Nobody sweeps: floors never get dirty and never get cleaned

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

RimWorld's cleaning is the most common small chore, and it gives room quality a lever people Tracking issue: [#279](https://github.com/danhicks96/ostrog-public-ci/issues/279).

**Acceptance:** `crates/hf-sim/tests/chores.rs::a_dirty_floor_is_swept`: a house at dirt 0.7 and an orderly secure resident; dirt falls below 0.3 within a day. Done when the test passes.

### OST-821 · Someone sitting on a stool is drawn standing on it

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher: a meal at a table should look like Tracking issue: [#282](https://github.com/danhicks96/ostrog-public-ci/issues/282).

**Depends on:** OST-812, OST-811

**Acceptance:** `crates/hf-godot/src/lib.rs` tests: `a_person_on_a_stool_is_drawn_sitting`. Done when the test passes and a shot of a table meal is attached.

### OST-822 · The inspect panel never says what someone's room is like

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Watcher: "sleeps in a cramped, dirty room" is a line that makes a house worth Tracking issue: [#285](https://github.com/danhicks96/ostrog-public-ci/issues/285).

**Acceptance:** `tools/gd_test.gd::test_person_inspection_shows_their_room`. `crates/hf-godot/src/lib.rs` tests: `room_phrase_reads_the_room`. Done when both pass.

### OST-824 · Decided: the colony planner posts suggestions that people take up, with a 6-hour survival fallback (amends D29 and D25)

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Every later slice of a sibling item changes who decides. That is the maintainer's call, because it touches an accepted Tracking issue: [#292](https://github.com/danhicks96/ostrog-public-ci/issues/292).

**Acceptance:** Done when: a DECISIONS row with Who `the maintainer` and Status `accepted` exists for this, and a sibling item is updated to the chosen option (option 3 closes OST-825-OST-105). No test: this slice is a decision.

### OST-825 · The planner's intentions are invisible until they are orders: write them as suggestions too, in shadow

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A shadow list lets each later slice switch one kind from posting to adoption, with nothing else Tracking issue: [#295](https://github.com/danhicks96/ostrog-public-ci/issues/295).

**Depends on:** OST-824

**Acceptance:** Test `crates/hf-sim/tests/suggestions.rs::the_planner_writes_a_suggestion_for_each_furniture_post`. Digests are unchanged apart from the saved field (logged). Done when: it passes.

### OST-826 · If nobody takes up the field or first shelter, people could starve or freeze: add a survival fallback

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Before any survival kind moves to adoption (a sibling item, OST-105), rule 7 must hold even if nobody wants the Tracking issue: [#298](https://github.com/danhicks96/ostrog-public-ci/issues/298).

**Depends on:** OST-825

**Acceptance:** Test `crates/hf-sim/tests/suggestions.rs::the_first_shelter_is_built_before_the_first_night_even_unadopted`. Test `suggestions.rs::a_short_store_gets_its_field_within_six_hours`. Done when: both pass.

### OST-827 · A watcher cannot see whose house or bed anything is: show owners on the person and structure panels

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

"Whose house is that?" should be one Tracking issue: [#301](https://github.com/danhicks96/ostrog-public-ci/issues/301).

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::the_person_panel_names_where_they_sleep` (read-model helper in `hf-sim` `view/`). A GDScript check pass and a `tools/shots/shot.sh` screenshot on the PR. Done when: both panels show it.

### OST-828 · The inspect panel lists a person's things but not which they treasure or why

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

"Gooskge's blade, treasured" at a click tells a Tracking issue: [#305](https://github.com/danhicks96/ostrog-public-ci/issues/305).

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::an_heirloom_line_names_whose_it_was_and_that_it_is_treasured` (the line builder moved, or mirrored, in `hf-sim` `view/` so it is testable without Godot). A GDScript check pass. Done when: it passes.

### OST-829 · Ties never fade: an exiled partner is still loved at +1.00 three hundred days on, and gossip counts as contact

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. In The Sims a friendship you stop tending drifts down toward acquaintance; in Dwarf Fortress friends who stop meeting slowly become mere acquaintances. Without fading there is no drifting apart, no reunion that matters, no "they used to be close". A watcher sees a valley where everyone loves everyone they ever met, the dead and the exiled included, for Tracking issue: [#308](https://github.com/danhicks96/ostrog-public-ci/issues/308).

**Acceptance:** All slices merged; on the a sibling item census, seeds 5-8 to day 600, all three deities: share of living colonists' top-5 ties at exactly +1.00 under 40% (now 91-94% at day 600); median opinion toward people exiled or departed more than 100 days under +0.4. Normal-person check: someone who has not seen a friend for a season still likes them, but less keenly; nobody forgets a parent.

### OST-830 · Nobody misses anyone: a partner away on a caravan or in exile is not longed for, and a return is not greeted

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life and story. The Sims shows a sim missing an absent loved one and a burst of joy at reunion; RimWorld gives a "lost my lover" style thought that names who. Longing is what makes an absence visible to a watcher, and it is the motive behind visits, waiting at the edge of the valley, and reunions worth Tracking issue: [#311](https://github.com/danhicks96/ostrog-public-ci/issues/311).

**Depends on:** OST-829, OST-803

**Acceptance:** All slices merged. Probe, seeds 1-8, all three deities: every partner or parent left behind by a caravan of 5+ days, an exile or a departure has a `Longing` thought within a day; at least one `reunited` line per seed per 100 days; at least 3 journeys per seed made "to see" a named person. Normal-person check: when your partner is gone for weeks, you think of them, and you are glad when they come back.

### OST-831 · The inspect panel calls everyone above +0.4 a "friend" and cannot say rival, mentor or enemy

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

A watcher clicking someone should see the people that matter to them, named as what they Tracking issue: [#314](https://github.com/danhicks96/ostrog-public-ci/issues/314).

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::inspect_names_a_rival_as_a_rival` (or the godot crate's own test module if the view test cannot reach it): a Rival at -0.5 reads "rival", not "dislikes". Done when the test passes and a screenshot of the panel is attached to the PR.

### OST-832 · A watcher cannot ask why someone chose to needle or console another, and new verbs would flood the feed

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

A choice that cannot be explained looks random; a feed full of chatter hides the Tracking issue: [#317](https://github.com/danhicks96/ostrog-public-ci/issues/317).

**Acceptance:** Test `crates/hf-sim/tests/why.rs::a_chosen_interaction_has_a_reason`: a forced comfort gives an `Interacted` event whose `because` names the grief. Done when the test passes.

### OST-833 · Nobody flirts or courts: the only way toward a partner is ordinary chat

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Courting is the visible half of romance: seeking someone out, a warm word, a Tracking issue: [#321](https://github.com/danhicks96/ostrog-public-ci/issues/321).

**Acceptance:** Test `crates/hf-sim/tests/romance.rs::courting_builds_romance_only_when_welcome`: with high mutual attraction, 10 court interactions raise romance above 0.5 both ways; with the receiver's attraction at 0.1, romance stays near 0 and the initiator holds `Rebuffed`. Done when the test passes.

### OST-834 · Clicking someone does not say whom they are courting or who is courting them

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A watcher following a courtship needs to see it on the Tracking issue: [#324](https://github.com/danhicks96/ostrog-public-ci/issues/324).

**Depends on:** OST-108, OST-831

**Acceptance:** Test in the godot crate's test module (or `crates/hf-sim/tests/client_view.rs` if the panel's text builder is reachable there): `inspect_shows_courting`. Done when the test passes and a screenshot is attached to the PR.

### OST-836 · A watcher cannot see what anyone is known for, in the inspect panel or the feed

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Standing that cannot be seen cannot be Tracking issue: [#330](https://github.com/danhicks96/ostrog-public-ci/issues/330).

**Depends on:** OST-109, OST-835

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_reputation_forms_once_and_is_told`: five community members hold `Tended` regards of A; one `BecameKnownFor` event is pushed, and not again the next day. Done when the test passes and a screenshot of the panel is in the PR.

### OST-837 · People cannot hear: a scream, a fight or a roof falling in next door goes unheard by everyone

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

- Inner life and the living world. - In Dwarf Fortress, noise and screams carry. In RimWorld, sleep is disturbed by noise. In The Sims, a crash or a crying baby next door draws people. - A watcher should see a house wake at a scream, a parent run towards a cry, and people drift to the hearth where singing is. - Humans being deaf is not a design statement. It is an unbuilt one: the design doc's own reason for hearing Tracking issue: [#334](https://github.com/danhicks96/ostrog-public-ci/issues/334).

**Acceptance:** Soak, seeds 1-8 and all three deities: at least 80% of people within 12 tiles of a death by violence hear it. When a child is wounded at night, a parent within hearing wakes and goes toward the child in at least 70% of cases (scenario-measured). The hearing pass costs under 0.1 ms mean at 500 people, as `docs/design-peoples.md:1282-1283` estimates.

### OST-838 · Decided: every kind with ears hears loud sounds and every kind with a nose smells strong smells; keen senses add range

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

OST-837 and OST-839 need a ruling. Either the stat changes for humans, which reshapes every human's look and the P4 tests, or a second notion, ordinary senses for loud sounds and strong smells, sits beside Tracking issue: [#337](https://github.com/danhicks96/ostrog-public-ci/issues/337).

**Acceptance:** Done when the DECISIONS row and the design-doc change are merged. No code; no test.

### OST-839 · People cannot smell: smoke from a fire over the hill, a body left lying, or supper cooking reaches no one

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

- Living world and rule 8. - In Dwarf Fortress, miasma from rotting matter upsets dwarves nearby. In RimWorld, a corpse in view or nearby brings bad thoughts and people stay away from it. - A watcher should see someone stop, sniff the air, and turn toward smoke. A camp should grumble about a body left lying until someone buries Tracking issue: [#340](https://github.com/danhicks96/ostrog-public-ci/issues/340).

**Depends on:** OST-838, OST-837

**Acceptance:** Soak, seeds 1-8 and all three deities: fire deaths and fire size (`FireOut.burned`) within 10% of master after a sibling item; time from death to burial falls by at least 20% in communities with unburied dead; perceive's mean cost within +3% at 500 people.

### OST-840 · The inspect panel cannot tell a watcher that someone is soaked to the skin

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Rule 10: a visual clue must have a physical cause. Once `wet` exists (a sibling item), the panel and later a sprite tint can show it Tracking issue: [#343](https://github.com/danhicks96/ostrog-public-ci/issues/343).

**Acceptance:** Test: `crates/hf-sim/tests/client_view.rs::the_view_says_who_is_soaked`. The view words for an agent with `wet` 0.9 include "soaked to the skin", and for 0.0 include neither phrase. Done when the test passes and the GDScript check passes.

### OST-841 · Decided: an emptied valley stays empty until a pressed neighbour that knows it is empty sends a party to settle

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Story engine. a sibling item changes an accepted decision. It must be the maintainer's call, not an Tracking issue: [#347](https://github.com/danhicks96/ostrog-public-ci/issues/347).

**Acceptance:** Done when the maintainer has accepted, changed or rejected the row. OST-129 onward wait on it. No code changes in this slice.

### OST-842 · Nothing hurts: a festering break is one -0.3 thought, and pain never sends anyone to bed or puts them down

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Living world and inner life. RimWorld sums pain from every injury (scaled by part and treatment), shows it as a mood penalty in bands (minor, serious, intense, mind-shattering), lowers consciousness with it, and drops a pawn when pain passes the shock threshold; that is why a battle leaves people lying in the snow and a doctor's medicine matters. Dwarf Fortress has pain, and creatures that "pass out from pain". Here Tracking issue: [#350](https://github.com/danhicks96/ostrog-public-ci/issues/350).

**Acceptance:** All slices merged with their guards. In the 600-day soaks of seeds 1-8 on all three deities: at least one `Down` per 100 wounds of 0.5 or worse; people with pain ≥ 0.35 spend at least three times the daytime hours in bed of people with none; no `Down` lasts past the end of the pain that caused it. What would a normal person do here? Someone in agony lies down and is looked after; they do not go and haul logs.

### OST-843 · Warmth ignores walls: make the cold read the room someone stands in

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

This is the slice a watcher sees: people in a half-built house shiver, and the fire's room is where the family Tracking issue: [#353](https://github.com/danhicks96/ostrog-public-ci/issues/353).

**Acceptance:** New tests in `crates/hf-sim/tests/thermal.rs`: `a_hearth_does_not_warm_through_a_stone_wall` (a person outside a stone house with a lit hearth inside, 2 tiles from it, loses warmth at -8 °C; one inside does not) and `a_roof_without_walls_is_no_warmer_than_the_open` (a person under a lone roof loses warmth at -8 °C, at no less than half the rate of one in the open). Done when both pass and `tests/winter_forage.rs` and `tests/shelter.rs` stay green.

### OST-844 · Decided: mud after rain and lying snow slow walkers (+2 mud, +1 or +3 snow, worn paths halve snow); path planning unchanged

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

a sibling item cannot be built without this call, and it changes every path in winter; it should not be decided by the back door (D90's own Tracking issue: [#356](https://github.com/danhicks96/ostrog-public-ci/issues/356).

**Acceptance:** Done when the maintainer's answer is recorded in DECISIONS.md and quoted in a sibling item.

### OST-845 · Check that the mood cues read on screen once mood is honest, and what they cost a frame

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Part of a sibling item: the cue is only worth having if a viewer can name who is unhappy without a Tracking issue: [#360](https://github.com/danhicks96/ostrog-public-ci/issues/360).

**Acceptance:** Measured: at the crisis hours at least a quarter of people on screen show low or miserable pips; on calm days most show content; added frame cost under 0.3 ms. Done when the review README records both numbers.

### OST-846 · You cannot tell who is who without clicking: sprites are unnamed and no bar of the colonists stays on screen

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Pillar: watcher. RimWorld's colonist bar keeps every colonist's portrait, name and mood state along the top of the screen, shrinking and grouping as the colony grows; a click jumps to them, and a mental break or a downed colonist is flagged right there. The Sims lets you see the household's faces and moods at all times. Here the glance question "what makes them care?" needs names: a viewer cannot follow "Rossa" Tracking issue: [#363](https://github.com/danhicks96/ostrog-public-ci/issues/363).

**Acceptance:** Each slice's named test passes (a sibling item-a sibling item); OST-850 records the frame cost (under 0.5 ms added at 500 people). Overall: at normal zoom on seeds 5 and 7 at day 300, every person on screen can be named without a click with tags set to "everyone"; with the default setting the bar shows the favourites and the flagged; the click-only session (a sibling item method) can follow anyone from the bar. What would a normal person do here: a watcher who looks away for a minute finds Rossa again in under five seconds.

### OST-847 · Nothing decides who a glance should see first when sixty people share the valley

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-846. RimWorld's bar puts the drafted and downed where the eye goes; here favourites and anyone in trouble should come Tracking issue: [#366](https://github.com/danhicks96/ostrog-public-ci/issues/366).

**Depends on:** OST-846

**Acceptance:** Test `tools/gd_test.gd::test_colonist_bar_orders_favourites_then_flagged` (a built row array of six people gives the expected order). Done when the rule is documented in the function comment.

### OST-848 · There is no always-on strip of the colonists: to see who is who you open a panel or hover each sprite

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-846. RimWorld's colonist bar keeps every face and name on screen; a click jumps to Tracking issue: [#369](https://github.com/danhicks96/ostrog-public-ci/issues/369).

**Depends on:** OST-847, OST-846

**Acceptance:** Test `tools/gd_test.gd::test_colonist_bar_click_selects_and_centres` (a built bar of three rows; a simulated click sets `selected_id` and the camera target). Done when a shot at 1x shows the strip with names, and the scripted click-only session (a sibling item method) can follow someone from it.

### OST-849 · A colonist strip would overflow the screen once a valley holds seventy people

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-846. RimWorld's bar shrinks its portraits as the colony grows and groups by map; the strip must stay one Tracking issue: [#373](https://github.com/danhicks96/ostrog-public-ci/issues/373).

**Depends on:** OST-848, OST-846

**Acceptance:** Test `tools/gd_test.gd::test_colonist_bar_shrinks_then_pages` (10 people at 1280 px gives 48 px cells and no "+N"; 80 people gives 24 px cells and a "+N" with the right count). Done when a shot of seed 7 at day 300 shows one line.

### OST-850 · Measure what the colonist strip and name tags cost a frame with 500 people

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-846: a glance aid must not cost the frame Tracking issue: [#376](https://github.com/danhicks96/ostrog-public-ci/issues/376).

**Depends on:** OST-848, OST-846

**Acceptance:** Measured: the strip and "everyone" tags add under 0.5 ms a frame together. Done when the numbers are in the review README.

### OST-851 · Half of what people do awake shows as someone standing still, and only actual work gets an icon over the head

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Pillar: watcher. VISION.md's first line is "glance over from work and see people doing recognisable things for recognisable reasons". The Sims shows an interaction icon and a thought bubble for what a Sim is about to do; RimWorld's colonist tooltip and the job line over a selected pawn answer "what are they doing?" in a word. Here a person warming at the hearth, one keeping watch, one searching for food and one with Tracking issue: [#379](https://github.com/danhicks96/ostrog-public-ci/issues/379).

**Acceptance:** Each slice's named test passes (OST-853-OST-858). Overall: the glance census (OST-852, OST-858) shows awake person-hours with no intent cue (standing about or none) under 15% on seeds 1-8 after a sibling item, against about 52% today; on an evening shot at 1x and 2x on seeds 5 and 8 a reviewer can say what at least 8 of 10 people on screen are doing without a click.

### OST-852 · Nobody measures how much of what people do on screen reads as standing still

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: the intent icons and a sibling item need a number in the repo to aim Tracking issue: [#382](https://github.com/danhicks96/ostrog-public-ci/issues/382).

**Depends on:** OST-851

**Acceptance:** Measured: the census reproduces the probe within 2 points on seeds 5-8 (about 52% loitering + idle, about 1-3% with a cue). Done when `ostrog soak --alive` prints `cue_share` and the baseline table is in OST-851.

### OST-853 · Nothing says what a person is about to do: a walk to bed and a walk to nowhere look the same

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851. The Sims' interaction queue icon says what a Sim is on the way to do; a glance should read "on the way to Tracking issue: [#385](https://github.com/danhicks96/ostrog-public-ci/issues/385).

**Depends on:** OST-852, OST-851

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::intent_names_where_a_walk_is_going` (built agents going to a bed, to water and to a talk, and one idle, give ToSleep, ToDrink, ToTalk, StandingAbout). Done when `view::intent` is listed in `view/mod.rs` and documented.

### OST-854 · The per-person row the client draws does not say what a person means to do

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: the renderer needs the intent in the row it already Tracking issue: [#387](https://github.com/danhicks96/ostrog-public-ci/issues/387).

**Depends on:** OST-853, OST-851, OST-811

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::agent_row_carries_intent` (a person going to a bed gives ToSleep in the new field). Done when the GD suite passes with the new stride.

### OST-855 · Hover and People rows call a walk to the hearth "heading off to loitering"

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: the panel's words and the icon must say the same Tracking issue: [#389](https://github.com/danhicks96/ostrog-public-ci/issues/389).

**Depends on:** OST-853, OST-851, OST-846

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::person_row_activity_uses_intent_words` (a person going to a bed reads "on the way to bed"). Done when a People panel shot shows the new words.

### OST-856 · There is no picture for "on the way to bed", "warming at the fire" or "keeping watch"

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: intent icons need art with provenance before the client can draw Tracking issue: [#391](https://github.com/danhicks96/ostrog-public-ci/issues/391).

**Depends on:** OST-853, OST-851

**Acceptance:** Test `tools/gd_test.gd::test_intent_icon_art_exists` (every name in `INTENT_ICON` loads). Done when a contact sheet is in `docs/reviews/` and the provenance check passes.

### OST-857 · Only actual work ever gets an icon over the head; everything else a person does is unmarked

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851. VISION.md: "see people doing recognisable things for recognisable Tracking issue: [#393](https://github.com/danhicks96/ostrog-public-ci/issues/393).

**Depends on:** OST-854, OST-856, OST-851

**Acceptance:** Test `tools/gd_test.gd::test_intent_icon_priority_and_zoom_gate` (fleeing beats a work tool at 1x; to-bed hides at 1x and shows at 2x; work tool beats to-bed). Done when a `--shot` at 2x of an evening on seed 5 shows intent icons on most standing or walking people.

### OST-858 · When standing about is split into real activities, each must get its own intent and the census must move

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-851: the icons are only as distinct as the activities behind Tracking issue: [#395](https://github.com/danhicks96/ostrog-public-ci/issues/395).

**Depends on:** OST-857, OST-851

**Acceptance:** Test `crates/hf-sim/tests/client_view.rs::each_leisure_activity_has_its_own_intent` (one built agent per a sibling item activity; no two share an intent and none is StandingAbout). Measured: awake person-hours with intent StandingAbout or None under 15% on seeds 1-8 (about 52% today). Done when both hold.

### OST-859 · On a second monitor the game is never focused while you watch, so "away" is measured from your last click

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Part of a sibling item: presence is when the viewer last touched or looked at the game, which input over the window measures far better than OS Tracking issue: [#397](https://github.com/danhicks96/ostrog-public-ci/issues/397).

**Acceptance:** Test `tools/gd_test.gd::test_catch_up_opens_on_return_after_idle_with_news` (idle 400 s with news: due; idle 400 s with no news: not due; idle 30 s with news: not due). Done when a real-monitor check (a sibling item method) with the game on a second screen shows the card on returning the mouse after 5 minutes.

### OST-860 · There is no way to ask "what happened since I last looked?" except by unfocusing and refocusing the window

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Part of a sibling item. RimWorld's letters stay until read; DF's announcements can be reopened. The catch-up should be one click Tracking issue: [#399](https://github.com/danhicks96/ostrog-public-ci/issues/399).

**Acceptance:** Test `tools/gd_test.gd::test_since_you_looked_button_opens_spans` (pressing the item opens `&"catch_up"`; the "yesterday" span asks for the previous day's tick range). Done when the click-only session can open it.

### OST-861 · A viewer who only ever glances never gets a summary of the day, because nothing opens one by itself

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Part of a sibling item. RimWorld's letters arrive on their own and wait at the screen edge; a pure watcher should get the day's life changes the same way, never as a Tracking issue: [#401](https://github.com/danhicks96/ostrog-public-ci/issues/401).

**Acceptance:** Test `tools/gd_test.gd::test_dawn_letter_stacks_and_never_pauses` (three dawns with news give three letters, `speed_idx` unchanged; a dawn without news adds none). Done when a 3-day run at 10x leaves three letters.

### OST-865 · A feed line you missed is gone for good: there is no log to scroll back through

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Part of OST-152. RimWorld's message log and DF's announcements list let you read what you Tracking issue: [#411](https://github.com/danhicks96/ostrog-public-ci/issues/411).

**Acceptance:** Test `tools/gd_test.gd::test_feed_log_scrolls_and_filters` (450 pushed rows keep 400; the "lives and deaths" filter keeps the `died` and `born` rows; a name search keeps rows naming that person). Done when the click-only session can open it and jump to a line's place.

### OST-866 · Nobody can say headlessly what a glance shows: sample the director's frame and count who is visibly busy

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher. The game is a second-monitor aquarium: what matters is the frame the camera is on when someone looks over. RimWorld and The Sims are legible at a glance because nearly everyone on screen has a pose for a purpose. A headless glance number lets a sibling item (activities) and a sibling item/OST-846 (mood and names on sprites) show progress without a footage session, and lets OST-158 catch a Tracking issue: [#414](https://github.com/danhicks96/ostrog-public-ci/issues/414).

**Depends on:** OST-846

**Acceptance:** All slices merged; the OST-154 baseline reports `glance_readable` and `glance_eventful` per seed and deity; a sibling item's WE1 and WE4 are scored from them.

### OST-869 · Epic: the North Star — people who feel alive (3/4/5/3 toward 10/10)

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Epic: the North Star — people who feel alive (3/4/5/3 toward 10/10) Tracking issue: [#424](https://github.com/danhicks96/ostrog-public-ci/issues/424).

**Acceptance:** See the tracking issue.

### OST-870 · Childhood is not a stage: an hour-old baby is told of a death, a baby studies the portal stone and quarrels with her mother, a nine-year-old leads the winter observance

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and living world. In The Sims and RimWorld a baby, a toddler and a child each look and act their age; here a newborn takes part in every adult act from its first hour, so a watcher cannot tell a family from a work crew, and a child's growing up has no beats to show. a sibling item and OST-818 give children their own play; these slices take away what children should not yet do. ### Slices, in order - [ ] Tracking issue: [#427](https://github.com/danhicks96/ostrog-public-ci/issues/427).

**Acceptance:** See the tracking issue.

### OST-871 · Verdicts come at 18:15 by formula, amends are an opinion bump, a siege wall falls by the calendar and a ransom appears at the houses: let people judge, make good, batter and carry

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Story engine and the labour rule (things are carried, made and done by someone). A hearing at the fire with the accused and witnesses there, amends paid in work the watcher can see, a host hacking at the gate while the valley's spears drive them off, and two strangers walking in with sacks to take their kinsman home: each turns a number into a scene. Today all four are invisible because nobody does Tracking issue: [#430](https://github.com/danhicks96/ostrog-public-ci/issues/430).

**Acceptance:** See the tracking issue.

### OST-872 · Things come from nothing: lamps burn on no fuel, firewood is never made or burned, fields are sown with no seed, and snares make meat from game three tiles away

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Living world, and the maintainer's rule that labour is real (docs/design-rules.md rule 2, D36). Dwarf Fortress and RimWorld both make fuel, seed and bait things that have to exist and be carried; that is where a winter's woodpile, a hungry spring that eats the seed corn, and a trapline come from. Here a watcher sees lamps glowing in an empty camp at noon, fields that never needed a harvest kept back, and meat Tracking issue: [#433](https://github.com/danhicks96/ostrog-public-ci/issues/433).

**Acceptance:** See the tracking issue.

### OST-874 · The Why? lens is text only and no random draw is ever logged: show the traced person's target, path, sight and the sources of their feelings on the map, and keep a ledger of every roll

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Watcher and measurement. the maintainer asked for both. Watching one person, a developer needs to see where they are going, what they could see, which cue they missed and where a fear came from, on the map where the bug is. And the organic rule ("never bare rolls") cannot be enforced without a count of how many outcomes each day were set by a probability tied to no fact of the world. Several umbrellas (a sibling Tracking issue: [#437](https://github.com/danhicks96/ostrog-public-ci/issues/437).

**Acceptance:** See the tracking issue.

### OST-875 · Decided: childhood has three stages below grown (infant under 2, small child under 7, older child under 15), and what a child may do at each

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life. The gates in a sibling item to a sibling item need ages, and they are a design choice that changes how the game looks: when a child may first quarrel, hear of a death, or speak at the hearth. D93 says a slice that changes how the game works starts as a decision for the Tracking issue: [#439](https://github.com/danhicks96/ostrog-public-ci/issues/439).

**Acceptance:** the maintainer's choice recorded as a DECISIONS.md row (proposed: "Childhood has three stages below grown: infant under 2, small child under 7, older child under 15, in years of the 20-day year, scaled to each kind's maturity; what each may do is set by stage"). Test: none (a decision); a sibling item carries the test. Measured: not a sim change. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-877 · A death on the road has no place, so the camera can never show it: let a Major event with no place draw the camera to where the word arrives

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher. When word comes that someone died on the road, the story is at home: the partner told at the hearth, the rite given without a body. A camera that cannot see the news at all hides the loss from the watcher Tracking issue: [#443](https://github.com/danhicks96/ostrog-public-ci/issues/443).

**Depends on:** OST-161

**Acceptance:** Test `crates/hf-sim/tests/director.rs::word_of_a_death_on_the_road_draws_the_camera_home`: a director observes a `Died` with `at: None` whose agent belongs to a community with home H, while the current view is 40 tiles away and its dwell is over; `suggest` returns a target within 12 tiles of H. Measured: `glance_missed_major` (a sibling item) for events with no place, before (100%) and after. the change log entry. Not a sim change. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-880 · Decided: fires and lamps burn firewood split from logs at the workbench, with a whole log as the fallback

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Living world. One fuel for every fire keeps the woodpile a single thing a watcher can read, and the choice decides whether splitting wood becomes daily work (a visible chore, the "work_share" key) or Tracking issue: [#447](https://github.com/danhicks96/ostrog-public-ci/issues/447).

**Acceptance:** DECISIONS.md row added with the option chosen and the numbers (fuel hours per item, split ratio). a sibling item carries a comment naming the chosen fuel. Measured: not a sim change. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-883 · Nothing on the map shows what the traced person is doing: draw their target, path, sight radius and noticed and missed cues, behind a toggle that is off by default

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

Watcher (debugging). the maintainer asked to see, for one person, "where they are going, what they can see, and what they noticed and missed", on the map. Today that means reading tile numbers off the panel and finding them by Tracking issue: [#450](https://github.com/danhicks96/ostrog-public-ci/issues/450).

**Acceptance:** Test `tools/gd_test.gd::test_why_overlay_off_by_default`: a fresh client with a traced person draws no overlay lines; with the toggle on, the overlay's draw list holds one polyline and one circle. Shot: `tools/shots` run with `--inspect=<id> --why --why-overlay` on seed 1 day 3, attached to the PR. Measured: not a sim change. the change log entry. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-884 · When the traced person fails to see something a few tiles away, nothing says a wall was in the way: keep their blocked sight lines and draw them

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher (debugging). "Why did she not see the fire?" is answered at a glance by a red line ending at a Tracking issue: [#451](https://github.com/danhicks96/ostrog-public-ci/issues/451).

**Depends on:** OST-883

**Acceptance:** Test `crates/hf-sim/tests/why_lens.rs::a_wall_between_is_kept_as_a_blocked_line`: a traced person and a deer 6 tiles apart with a wall between: one `blocked` entry with the deer's tile; with the wall removed, none, and the deer is perceived. Test `crates/hf-sim/tests/why_lens.rs::tracing_does_not_change_the_simulation` (existing) still passes. the change log entry. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-885 · The inspect panel says the traced person is afraid of Greyjaw but not where that came from: draw a line from each strong feeling and belief to the event it came from

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher (debugging). A fear whose line ends at the ford where a wolf was seen is a working fear; a fear whose line ends at the valley's far side, at an event this person never saw, is a bug to chase (rule: no omniscient Tracking issue: [#452](https://github.com/danhicks96/ostrog-public-ci/issues/452).

**Depends on:** OST-883

**Acceptance:** Test `tools/gd_test.gd::test_why_sources_draw_one_line_each`: a stub inspect dictionary with two sources draws two lines. Test `crates/hf-godot/src/lib.rs` (its `#[cfg(test)]` module) `why_sources_give_the_source_event_tile`: a traced person with a fear whose source event is at (10, 12, 3) gives one row with those coordinates. Measured: not a sim change. the change log one-line entry. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-886 · The ledger counts nothing until call sites use it: route the spell, omen, deity, thin-place and newcomer rolls through it and table bare rolls per day for seeds 1-5

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Measurement. These are the rolls a sibling item and the newcomer work (a sibling item) replace; the count before and after is the evidence that they went, and the daily `bare_rolls` is what an alive lint (OST-158) can later Tracking issue: [#453](https://github.com/danhicks96/ostrog-public-ci/issues/453).

**Depends on:** OST-160

**Acceptance:** Test `crates/hf-sim/tests/debuglog.rs::converted_rolls_keep_the_digest`: seeds 1 and 2 at 30 days have the same digest as on master, with the log off and on. Test `crates/hf-sim/tests/debuglog.rs::a_spell_roll_is_logged_as_bare`: a 12-day run with the log on has at least one `roll` line with purpose `spell_begins` and empty facts, counted in `bare_rolls`. Measured: seeds 1-5 at 700 days with `--debug-log`, `tools/rolls.py` table of bare rolls per day by purpose pasted into OST-874 as the baseline. the change log entry. Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-887 · Nobody can say how much of the day the client draws as the plain idle pose: move the activity-to-pose map into the sim and count pose 0

**Milestone:** Make the inner life visible and trustworthy · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Watcher. The share of the screen drawn as pose 0 is the number OST-811 exists to lower. A copy of the map in the sim would drift from the Tracking issue: [#457](https://github.com/danhicks96/ostrog-public-ci/issues/457).

**Depends on:** OST-812

**Acceptance:** `cargo test -p hf-godot`: the existing pose tests, including `talking_and_eating_have_dedicated_poses_without_changing_priority` and OST-812's, pass unchanged. Test `crates/hf-sim/tests/alive_report.rs::pose_zero_share_counts_idle_hours`: three people held `Loitering` and one `Talking` for 24 sampled hours: pose-0 share 0.75. Measured: the pose-0 share on seeds 5, 7 and 8 at 600 days, in OST-811. Not a sim behaviour change (no change log entry). Source: review of the pre-release backlog (seeds 1-8, 600-day runs).

### OST-888 · A bereaved partner is never counted as kin of the dead when a camp decides to move: moving.rs's partner checks can never be true (die unpairs first)

**Milestone:** Make the inner life visible and trustworthy · **State:** Ready · **Developer:** None · **Public PR:** None

A bereaved partner is never counted as kin of the dead when a camp decides to move: moving.rs's partner checks can never be true (die unpairs first) Tracking issue: [#463](https://github.com/danhicks96/ostrog-public-ci/issues/463).

**Acceptance:** See the tracking issue.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.
