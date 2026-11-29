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

### OST-384 · A thing someone was given or made finely themselves is no dearer than a store tool until used 70 times

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Meaning, not wear, makes a thing dear. Tracking issue: [#278](https://github.com/danhicks96/ostrog-public-ci/issues/278).

**Acceptance:** Test `crates/hf-sim/tests/legend.rs::a_ring_given_at_a_pairing_is_cherished_at_once`. Test `legend.rs::ones_own_fine_work_is_cherished_when_taken_up`. Done when: both pass.

### OST-385 · A figure carved in a fey mood of a lost child goes into the store like any stock: the maker keeps it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The maker of a figure of their dead child keeping it by them is the most legible grief a watcher can see. Tracking issue: [#281](https://github.com/danhicks96/ostrog-public-ci/issues/281).

**Depends on:** OST-384

**Acceptance:** Test `crates/hf-sim/tests/masterworks.rs::a_fey_figure_of_a_lost_child_stays_with_its_maker`. Done when: it passes.

### OST-386 · Losing a dead partner's blade hurts exactly as much as losing any well-used tool

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Grief is renewed when the last thing of the dead is lost, and the watcher should see it. Tracking issue: [#283](https://github.com/danhicks96/ostrog-public-ci/issues/283).

**Acceptance:** Test `crates/hf-sim/tests/legend.rs::an_heirloom_breaking_weighs_more_and_renews_grief`. Done when: it passes.

### OST-387 · A treasured thing dropped or left lying is never fetched back by its keeper

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Going back for something dear is a small act that says the thing is theirs. Tracking issue: [#286](https://github.com/danhicks96/ostrog-public-ci/issues/286).

**Acceptance:** Test `crates/hf-sim/tests/legend.rs::a_cherished_tool_set_down_is_fetched_back_by_its_keeper`. Test `legend.rs::haulers_leave_a_living_keepers_treasure_alone`. Done when: both pass.

### OST-430 · When a partner is exiled, the one left takes up their feud next morning and pairs again within days, unmoved

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and story. An exile should split a household: heartbreak, anger at whoever passed the sentence, a choice between following and staying, and longing afterwards. In RimWorld banishing a colonist gives their lover and family strong negative thoughts toward the colony; here the watcher sees a partner shrug. Tracking issue: [#95](https://github.com/danhicks96/ostrog-public-ci/issues/95).

**Acceptance:** All slices merged; on seeds 1-8 and all three deities: no partner left behind by an exile pairs again within 20 days; at least half of exiled people's partners and parents hold a grudge (opinion < 0 from a `Judged` bond) against the judge for 30+ days; at least one "followed into exile" per 10 exiles of a partnered person. Normal-person check: if your partner were sent away, you would be heartbroken and angry with whoever did it, and you might go too.

### OST-436 · Children come from a daily dice roll per couple: births trail joiners and few lines reach three generations

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and living world. The Sims makes having a baby a want a sim acts on; in RimWorld and DF, family lines run through generations, and the dead are mourned by grandchildren. With few births, legacy, inheritance, feuds across generations (OST-443) and the "three generations" story have nowhere to live. Tracking issue: [#108](https://github.com/danhicks96/ostrog-public-ci/issues/108).

**Acceptance:** All slices merged; on seeds 1-8 and all three deities, 600 days: births at least equal to joiners per seed; at least 10 third-generation births per surviving seed; at least 60% of couples who stay paired 5+ years within fertile years have a child; population stays within the soak's memory budget. Normal-person check: a settled couple who want children have them, and you can see them make room for a child.

### OST-439 · Reputation is computed by a function nothing calls, and nobody measures what the valley thinks of anyone

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

A baseline is needed before standing is wired into choices, and dead code should not look like a feature (audit "dead code worth deleting or wiring"). Tracking issue: [#116](https://github.com/danhicks96/ostrog-public-ci/issues/116).

**Acceptance:** Test: the existing `crates/hf-sim/tests/social.rs::a_bad_name_travels_by_talk` still passes; add `reputation_census_reads_a_built_case` (three observers at +1, +1, -1 give +1/3). Done when the census prints the table for seeds 5-8 and it is pasted into a related item.

### OST-440 · Seeing someone tend the sick or start a fight leaves deference or an accusation, not a memory of who they are

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A reputation is what people remember someone doing, good and bad. Tracking issue: [#118](https://github.com/danhicks96/ostrog-public-ci/issues/118).

**Depends on:** OST-439

**Acceptance:** Test `crates/hf-sim/tests/justice.rs::a_tending_seen_is_remembered_as_regard`: B sees A tend C; B holds `Regard { of: A, deed: Tended }`; after 40 days its weight is half. Done when the test passes and the digest changes only by the stored records.

### OST-441 · Talk passes on how much someone is liked, but never what they did

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

A name travels because of a story: "Halgar nursed my child through the fever". Tracking issue: [#122](https://github.com/danhicks96/ostrog-public-ci/issues/122).

**Depends on:** OST-440

**Acceptance:** Test `crates/hf-sim/tests/social.rs::a_good_deed_travels_by_talk`: B saw A tend C; B talks with D; D holds a heard `Tended` regard of A at most B's weight × trust. Done when the test passes.

### OST-442 · Ordinary decency and selfishness (sharing, idling while others work) never reach anyone's view of a person

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Reputation built only from fights and rites misses most of what a neighbour is like. Tracking issue: [#126](https://github.com/danhicks96/ostrog-public-ci/issues/126).

**Depends on:** OST-440, OST-457

**Acceptance:** Test `crates/hf-sim/tests/perceive.rs::seen_idling_while_others_work_becomes_regard` (name to match OST-457's test file): B sees A idle for 4 hours while the stores are short; B holds an `Idled` regard of A. Done when the test passes.

### OST-443 · Families pass down feuds and nothing else: no family friends, no grandparents, and kin never take sides

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Living world and story. Dwarf Fortress families keep grudges, friendships and loyalties across generations, and grandchildren mourn grandparents; RimWorld pawns hold opinions of a colonist who harmed their kin. A family that sides with its own and passes on its friends is what makes a lineage feel like a house rather than a list. Tracking issue: [#131](https://github.com/danhicks96/ostrog-public-ci/issues/131).

**Acceptance:** All slices merged; on seeds 1-8 and all three deities, 600 days: no feud ends "nobody left" while a holder is alive and away; at least half of those who come of age hold an inherited tie (positive or negative) to someone their parents felt strongly about; kin take sides in at least a third of quarrels between families. Normal-person check: you know your grandmother, you are wary of the family your father fought with, and you stand by your brother.

### OST-448 · Nobody who sees a neighbour go through the ice learns anything about that ice

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Seeing someone go through the ice is the oldest lesson there is. It is the first step from a death to a changed choice (OST-449). Tracking issue: [#155](https://github.com/danhicks96/ostrog-public-ci/issues/155).

**Acceptance:** Test: `crates/hf-sim/tests/fishing.rs::those_who_saw_the_ice_give_way_learn_it`. Three people stand beside a pond: one fishing, one watching in sight, one behind a wall within 8 tiles. After a forced fall through the ice, only the watcher holds a `Cold`/`Death` lesson at the water tile. Done when the test passes.

### OST-449 · A person who saw the ice take someone still takes the next fishing order on that ice

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

This is where a lesson finally changes a choice that a watcher can see. Tracking issue: [#161](https://github.com/danhicks96/ostrog-public-ci/issues/161).

**Depends on:** OST-448

**Acceptance:** Test: `crates/hf-sim/tests/fishing.rs::a_witness_will_not_fish_the_ice_that_took_someone`. Two people, the same open `Fish` order on ice. One holds a `Cold`/`Death` lesson at 0.6 confidence. Their `learned` factor is at most 0.5, and the control's is 1.0. A cautious (0.9) and a bold (0.1) witness get different factors. Done when the test passes and, in the seed 1-8 soak, no community has a second ice death within 10 days of the first.

### OST-450 · A lesson keeps its confidence for ever unless the same thing happens again

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

People soften old frights unless the danger shows itself again. That also lets a community drift back to a pond that has cleared, which is a story in itself. Tracking issue: [#166](https://github.com/danhicks96/ostrog-public-ci/issues/166).

**Acceptance:** Test: `crates/hf-sim/tests/e16_phase1.rs::an_untested_lesson_fades`. A lesson at 0.6, untested for 20 days, is under 0.45. A lesson confirmed on day 10 is above that. Done when the test passes.

### OST-451 · Measure the lessons' effect on eight seeds and all three deities, and tune it

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

- Too weak, and nothing changes. - Too strong, and communities stop fishing or drinking at all and starve or go thirsty. That would break rule 7 in the other direction. Tracking issue: [#231](https://github.com/danhicks96/ostrog-public-ci/issues/231).

**Depends on:** OST-449, OST-450

**Acceptance:** No new test. The numbers: `flux_foul_repeat / flux_foul` at most 20%; no second ice death within 10 days in the same community; thirst and starvation deaths within 10% of main. Done when the table and the decision log row are in the PR.

### OST-452 · A lesson dies with the one who learned it: nobody warns a neighbour about the ice or the foul pond

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

- Inner life and the living world. In Dwarf Fortress, knowledge and rumour move person to person and place to place, so what one person lived through reaches others changed. - Ostrog already does this for techniques, plants and deaths. It skips the one kind of knowledge that keeps people alive. - What a watcher should see: a survivor tells friends "don't go on the north pond", a rival tells it wrong, and someone heeds it or does not. Tracking issue: [#232](https://github.com/danhicks96/ostrog-public-ci/issues/232).

**Acceptance:** Soak, seeds 1-8 and all three deities: at least 50% of people in a community that had an ice death hold a lesson about that ice 10 days later (lived or told). The repeat-flux share (OST-451) is no worse. Talk counts stay within 5% of main (no extra talk is generated).

### OST-453 · Talk can pass on a technique or a bad plant, but never a lesson like "the ice on that pond kills"

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

This is the first channel by which one person's lesson reaches another. Tracking issue: [#169](https://github.com/danhicks96/ostrog-public-ci/issues/169).

**Depends on:** OST-448

**Acceptance:** Test: `crates/hf-sim/tests/social_learning.rs::a_lesson_is_told_and_kept_with_its_teller`. A holds a `Cold`/`Death` lesson at 0.7. B trusts A. After A and B talk (forced rng), B holds the lesson at most at 0.42, and B's `told` names A. A feuding pair passes nothing. Done when the test passes and `tools/enum_order.py` is green.

### OST-454 · A rival tells a lesson as truly as a friend does

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Rule 9 asks for this explicitly: "another person may share, withhold, distort or want someone else to fail". A misled person on the wrong pond is a story. Tracking issue: [#170](https://github.com/danhicks96/ostrog-public-ci/issues/170).

**Depends on:** OST-453

**Acceptance:** Test: `crates/hf-sim/tests/social_learning.rs::a_rival_tells_the_ice_lesson_wrong`. A teller at opinion −0.8 gives a lesson whose `at` is not the true tile. One at −0.4 gives nothing. A friend gives the true tile. Done when the test passes.

### OST-455 · A death told truly as "drowned" warns nobody, while the same death retold as "taken" makes the place feared

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The truth should warn at least as well as the rumour. A drowning heard of is how most people in a village learn about the ice. Tracking issue: [#171](https://github.com/danhicks96/ostrog-public-ci/issues/171).

**Depends on:** OST-448

**Acceptance:** Test: `crates/hf-sim/tests/accounts.rs::a_told_drowning_teaches_the_ice`. B hears from A a true account of an ice death: B holds a `Cold`/`Death` lesson at the account's place, confidence 0.3 or less. A drifted "taken" account still gives the Hardship memory and no lesson. Done when the test passes.

### OST-456 · Nobody notices what anyone else does all day: idling, sleeping rough or carrying for others changes no opinion

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

- Inner life and the living world. - In RimWorld, many thoughts are about what a pawn witnessed, and opinions move with each interaction. In The Sims, people react to what others are visibly doing nearby. In Dwarf Fortress, what a person sees others do shapes their relationships and values. - Here, a neighbour who carries water for the store all winter and one who stands about through a hunger are liked the same. Kindness and idleness are invisible, so they can never become reputation, gratitude or resentment. Tracking issue: [#172](https://github.com/danhicks96/ostrog-public-ci/issues/172).

**Acceptance:** Soak, seeds 1-8 and all three deities: perceive's mean cost at 500 people rises by at most 5%; the worst tick stays under the 16 ms gate (DEC-2); per person-day, at least 3 seen acts are noted on average; the standard deviation of `social::reputation` across a community's adults is at least 0.15 (measure main first). Normal person: you think better of the neighbour who hauled water all winter, and you notice who sat out the hunger.

### OST-457 · The look sees where people are but never what they are doing

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

This is the channel itself. Everything else in OST-456 reads it. Tracking issue: [#173](https://github.com/danhicks96/ostrog-public-ci/issues/173).

**Acceptance:** Test: `crates/hf-sim/tests/look.rs::a_look_notes_someone_sleeping_rough`. A sees B asleep on the ground in daylight in sight: A's ring holds `(B, SleepingRough)` once after two looks the same day. C behind a wall does not. Test: `crates/hf-sim/tests/perceive_cost.rs::seen_acts_add_no_sight_lines`. `perception::sight_lines()` for one look is the same with and without a sleeper in view. Done when both pass, and `ostrog profile --agents 500 --provision --days 20` shows perceive's mean within +5% of main.

### OST-458 · Seeing a neighbour haul for the store all winter, or idle through a hunger, leaves opinion where it was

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

### OST-461 · Measure what seen acts cost and how much they spread opinion, on eight seeds and all three deities

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The channel must pay for itself in watched behaviour and must not cost the tick budget back. Tracking issue: [#177](https://github.com/danhicks96/ostrog-public-ci/issues/177).

**Depends on:** OST-458, OST-441

**Acceptance:** Mean perceive cost within +5%, and the worst tick under 16 ms. Reputation standard deviation at least 0.15 (record main's value first). Done when the tables and the decision log row are in the PR.

### OST-462 · A scream next door enters nobody's mind: there is no pass that hears sounds

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

This is the pass itself. Waking, going towards a cry and feelings (OST-463-OST-465) read what it writes. Tracking issue: [#178](https://github.com/danhicks96/ostrog-public-ci/issues/178).

**Acceptance:** Test: `crates/hf-sim/tests/senses.rs::a_scream_is_heard_through_one_wall_not_three`. With a scream at T: a human 8 tiles away behind one wall holds a `Noise` observation; one behind three walls does not; a Murrow (hearing 3) behind three walls does. Test: `crates/hf-sim/tests/perceive_cost.rs::hearing_pass_is_bounded`. For 20 sounds and 500 people, at most 20 × 500 distance checks and only the in-range ones trace walls. Done when both pass and digests at 1 and 8 threads match.

### OST-463 · A scream or a falling roof in the night wakes no one

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Rule 7: a scream in the night wakes the house. A watcher sees lights and figures stir: an unmissable beat. Tracking issue: [#180](https://github.com/danhicks96/ostrog-public-ci/issues/180).

**Depends on:** OST-462

**Acceptance:** Test: `crates/hf-sim/tests/night_sleep.rs::a_scream_wakes_the_light_sleeper_first`. With a scream 9 tiles away through one wall: a light sleeper wakes, a sound sleeper does not. At 4 tiles both wake. Done when the test passes and the seed 1-4 soak's rest-related breaks are within 10% of main.

### OST-464 · A parent who hears their child cry out does not go to them

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

This is the most recognisable human reaction there is. Who goes toward a scream and who stays put shows personality and ties at a glance. Tracking issue: [#181](https://github.com/danhicks96/ostrog-public-ci/issues/181).

**Depends on:** OST-462

**Acceptance:** Test: `crates/hf-sim/tests/senses.rs::a_parent_goes_toward_a_childs_cry`. A child is wounded behind a wall 9 tiles from an awake parent. Within 100 ticks the parent's activity is `Going` toward the child's tile. An unrelated, low-warmth adult at the same distance does not go. Done when the test passes.

### OST-465 · A scream through the wall frightens nobody and singing at the hearth cheers nobody out of sight

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The Sims' environment-driven emotion: what you hear colours your mood. It also gives the feelings model (OST-459) a second input besides sight. Tracking issue: [#182](https://github.com/danhicks96/ostrog-public-ci/issues/182).

**Depends on:** OST-462

**Acceptance:** Test: `crates/hf-sim/tests/feelings.rs::singing_heard_lifts_the_listener`. A listener behind a wall 6 tiles from a `HearthTale` gains Joy; one 15 tiles away does not. Done when the test passes.

### OST-466 · A body left lying for a day sickens the people nearby, and none of them notices the smell

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

In RimWorld, a rotting corpse nearby is a strong negative thought and a reason to haul it away. Here the danger is real but has no sign. Burying the dead sooner is also what a normal person does. Tracking issue: [#183](https://github.com/danhicks96/ostrog-public-ci/issues/183).

**Acceptance:** Test: `crates/hf-sim/tests/senses.rs::the_unburied_dead_are_smelled_and_found`. A body lies 4 tiles from a closed house holding one adult. Within one game-day (28,800 ticks) the adult has the `Stench` thought and the body's rite has begun. Done when the test passes and `tools/enum_order.py` is green.

### OST-467 · A hungry person beside a wall cannot smell the meal cooking on the other side

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

A small, legible behaviour: the hungry drift toward the smell of supper. Tracking issue: [#184](https://github.com/danhicks96/ostrog-public-ci/issues/184).

**Acceptance:** Test: `crates/hf-sim/tests/senses.rs::a_hungry_person_smells_the_cooking`. A meal lies 3 tiles away behind a wall. A hungry human knows it after one look; a fed human does not. Done when the test passes and `tests/perceive_cost.rs` still passes.

### OST-468 · Rain does not exist for a person: nobody gets wet, minds a storm, enjoys a shower or shelters from it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

- Inner life and the living world. - In The Sims, the environment drives emotions: a downpour makes most people uncomfortable, while a few love it. In Dwarf Fortress, rain and weather are things a creature experiences, and some dwarves are noted as liking rain. - A watcher who sees rain should see people react: some run for a roof, some turn their faces up, and the soaked shiver by the fire afterwards. Today the rain falls on a colony that does not notice it. Tracking issue: [#185](https://github.com/danhicks96/ostrog-public-ci/issues/185).

**Acceptance:** Soak, seeds 1-8 and all three deities: in a rain hour, at least 30% of awake adults outdoors who mind the rain are under a roof within 1 game-hour, and those who like it are not; frostbite and freezing deaths within +20% of main after a related item; the thirst and leisure gates (an earlier design decision) are untouched. What a normal person does: gets in out of a cold rain, dries by the fire, grumbles about a soaking.

### OST-469 · People stand about in the rain until they are cold enough to need a fire

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

It is the visible half of OST-468: rain sends some people indoors and leaves others out. Personality shows in a single shower. Tracking issue: [#187](https://github.com/danhicks96/ostrog-public-ci/issues/187).

**Acceptance:** Test: `crates/hf-sim/tests/weather_events.rs::those_who_mind_the_rain_go_under_a_roof`. With steady rain, a house 10 tiles off and two idle adults: the rain-minder's activity is `Going` to the house within 300 ticks; the rain-lover stays out. Done when the test passes and the seed 1-4 soak's "normal person" census (`examples/normal_person.rs`) is unchanged.

### OST-470 · Nothing anyone knows ever grows stale: a berry bush seen last summer is trusted like one seen this morning

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

- Living world and rule 8 ("each with source, confidence and age"). - In Dwarf Fortress, information about the world arrives, ages and can be out of date. Old rumours are treated as old. - A person here walks across the valley to a bush they saw in spring, finds nothing, and does it again tomorrow. A watcher reads that as a machine. Tracking issue: [#188](https://github.com/danhicks96/ostrog-public-ci/issues/188).

**Acceptance:** Soak, seeds 1-8 and all three deities: "nothing to gather" give-ups per person-day fall by at least 30% against main, with starvation deaths no higher. Old saves load.

### OST-472 · Being out in dangerous heat gives a "hot" thought but leaves no observation a lesson could grow from

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

`docs/design-minds-observation.md` section 7 lists "desert heat produces different shade, water, work and shelter responses" as an acceptance scenario. An observation is the first link in that chain. Tracking issue: [#190](https://github.com/danhicks96/ostrog-public-ci/issues/190).

**Acceptance:** Test: `crates/hf-sim/tests/hazards.rs::heat_is_noticed_as_heat`. A human outdoors at 38 °C holds a `Heat` observation after one game-hour. One indoors does not. Done when the test passes.

### OST-473 · Seeing a fire nearby is only a passing "saw fire" thought, never a problem the person is dealing with

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Fire is the second most common hazard after water. Making it a personal problem lets rule 9's chain (problem → reaction → outcome → lesson) run for a second hazard, and lets warnings about it travel through `beliefs.rs:25-63` and a related item. Tracking issue: [#191](https://github.com/danhicks96/ostrog-public-ci/issues/191).

**Acceptance:** Test: `crates/hf-sim/tests/hazards.rs::a_fire_nearby_is_a_personal_problem`. A person 4 tiles from a lit fire holds an open `Fire` problem and a `Fire` observation. One 10 tiles away does not. Done when the test passes.

### OST-474 · Escaping a fire or being burned by it teaches nothing, while escaping water does

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

This closes the second hazard loop. Someone who fled a fire, or was burned beating it out, carries a lesson that later choices (OST-449's pattern) and tellings (OST-453) can use. Tracking issue: [#192](https://github.com/danhicks96/ostrog-public-ci/issues/192).

**Depends on:** OST-473

**Acceptance:** Test: `crates/hf-sim/tests/hazards.rs::getting_clear_of_a_fire_teaches_safety`. A person who flees a fire 3 tiles off holds a `Fire`/`Safety` lesson once 4 tiles clear. A person burned while beating flames holds `Fire`/`Harm`. Done when the test passes (and `tools/enum_order.py` is green if a variant was appended).

### OST-475 · A person who can barely walk still sets off on the long forage: let the lame choose work near home

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

What would a normal person do here? Someone on a broken leg does not walk a long way for berries; they take the work that comes to them, or rest. Without this, a related item only makes the lame slow at the same choices. Tracking issue: [#195](https://github.com/danhicks96/ostrog-public-ci/issues/195).

**Acceptance:** New test `crates/hf-sim/tests/bodies.rs::a_lame_forager_takes_bench_work_instead`: a scenario community with a bench order at home and a ripe bush 30 tiles off; a person with moving 0.5 and hunger 0.7 takes the bench order, a whole person with the same needs takes the bush. Control: at hunger 0.3 (unsecured) the lame person still goes for food. Done when the test passes.

### OST-476 · A body covered in wounds is no more irritable than one with a single cut: read `pain()` in dispositions

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

The "irritable" surface trait (`dispositions.rs:92-99`) is one of the few ways pain shows today; it should follow real pain. Tracking issue: [#196](https://github.com/danhicks96/ostrog-public-ci/issues/196).

**Acceptance:** New test `crates/hf-sim/tests/dispositions.rs::many_small_wounds_irritate_like_one_big_one`: a person with four 0.2 muscle cuts and a person with one 0.6 bone break both surface "irritable" at rest 1.0 and stress 0; a person with one 0.2 skin cut does not. Done when the test passes.

### OST-477 · A shattered leg and a 0.3 cut give the same half-day thought: make pain thoughts come in bands

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

RimWorld's pain thought comes in bands (minor, serious, intense, mind-shattering) so that a bad injury visibly drags a pawn down; here a terrible wound weighs like a bruise, and the mood work of other clusters (a related item) gets no signal from the body. Tracking issue: [#197](https://github.com/danhicks96/ostrog-public-ci/issues/197).

**Acceptance:** New test `crates/hf-sim/tests/strain.rs::agony_weighs_more_than_a_graze`: a scenario person with a 0.8 bone break carries `Agony` after one strain pass, one with a 0.3 muscle cut carries `Hurt`, one with a treated and tended 0.3 cut carries none; the agony thought's weight is below -0.7. Done when the test passes and `tools/enum_order.py` passes.

### OST-478 · Someone lying hurt in the open is tended only if they "need care": send kin and healers to whoever is down

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

The point of a down state (a related item) is the response to it: a partner running to someone lying in the field. Without this the down simply wait. Tracking issue: [#198](https://github.com/danhicks96/ostrog-public-ci/issues/198).

**Acceptance:** New test `crates/hf-sim/tests/bodies.rs::kin_come_to_one_who_is_down`: a scenario person is `Down` 15 tiles from home; their partner, otherwise about to haul, chooses `Goal::Tend` for them within one decision; a stranger of another community does not. Done when the test passes.

### OST-479 · In 2,400 run-days no limb was lost, and a crooked or wooden leg changes nothing about how anyone is treated

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Living world and inner life. Dwarf Fortress keeps every lasting injury (a missing eye, nerve damage, a crutch) in the creature's description and in what it can do for the rest of its life; RimWorld adds a mood penalty for disfigurement and lost limbs and lets prosthetics matter. The audit's "injury is a timer, not a life change" is true in practice because lasting harm is almost absent and, when it comes, nobody responds to it. Tracking issue: [#199](https://github.com/danhicks96/ostrog-public-ci/issues/199).

**Acceptance:** All slices merged with their guards. In the 600-day soaks of seeds 1-8 (all deities): at least one lasting harm (lost limb, lost eye, scarred limb) per 150 wounds of 0.5 or worse; every person who carries one at day 600 has at least one recorded response (a thought, a lesson given, a meal brought, or deference). What would a normal person do here? A family looks after its maimed; the maimed person mourns what they lost and finds what they can still do.

### OST-480 · Losing a leg weighs on nobody's mind: give the maimed a grief of their own

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

RimWorld gives a lasting mood penalty for a lost limb or disfigurement, eased by time. A person who has just lost a leg and is cheerful the next morning reads as a machine. Tracking issue: [#200](https://github.com/danhicks96/ostrog-public-ci/issues/200).

**Acceptance:** New test `crates/hf-sim/tests/limbs.rs::a_lost_limb_is_mourned_and_a_made_one_is_welcome`: a scenario person whose rotten leg is taken carries `Maimed` for ten days and a Hardship memory naming the leg; when a carpenter makes them a leg they gain `Tended`. Done when the test passes and `tools/enum_order.py` passes.

### OST-481 · An eye lost to a raider defending the stores counts for nothing: let harm taken for others earn standing

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Status from scars is one of the oldest stories there is; it is how a watcher learns that the one-eyed hunter is respected and why. It also lets the same injury mean different things by its cause. Tracking issue: [#202](https://github.com/danhicks96/ostrog-public-ci/issues/202).

**Acceptance:** New test `crates/hf-sim/tests/justice.rs::an_eye_lost_to_a_raider_earns_deference`: in a scenario, one person loses an eye to a stranger's blow seen by three neighbours, another loses one in a valley brawl; the first gains deference from the three, the second none. Done when the test passes.

### OST-484 · Nobody on the map looks happy or unhappy: sprites carry no mood, and stress and thoughts are never drawn

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Pillar: watcher (and inner life made visible). The Sims puts a plumbob over every Sim whose colour is the mood at a glance, and a thought bubble shows what is on their mind right now; RimWorld shows a mood bar in the colonist bar and a breakdown-risk colour, and a colonist about to snap is visibly different. Tracking issue: [#207](https://github.com/danhicks96/ostrog-public-ci/issues/207).

**Acceptance:** Each slice's named test passes (a related item-OST-489); a related item records the review. Overall, after a related item: shots at normal play zoom on seeds 5-8 during a crisis (seed 5 near run-day 200, the thin-place curse; seed 6 near run-day 100, the thirst night) show at least a quarter of people with low or miserable pips, and a calm-day shot shows mostly content pips; a viewer who has not clicked anyone can name who is grieving. Added frame cost under 0.3 ms at 500 people (a related item's method).

### OST-485 · The per-person row the client draws carries no mood at all

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Part of OST-484: every glance cue needs the mood in the row the renderer already reads each refresh. Tracking issue: [#209](https://github.com/danhicks96/ostrog-public-ci/issues/209).

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::agent_row_carries_mood_band` (built world: one person at mood -0.5, one content, one at stress = threshold - 0.05; assert field 25 = 1, 3, 5). Done when the GDScript suite in `tools/gd_test.gd` passes with the longer row.

### OST-486 · The strongest thing on a person's mind is sent only to the inspect panel, and is not drawn there either

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Part of OST-484: a thought bubble needs the strongest thought's kind in the row, not a label string in a click-only dictionary. Tracking issue: [#210](https://github.com/danhicks96/ostrog-public-ci/issues/210).

**Depends on:** OST-485

**Acceptance:** Test `crates/hf-godot/src/lib.rs::tests::agent_row_carries_strongest_thought` (a person with GoodTalk +0.15 only gives 0; with LostSomeone -0.6 and GoodTalk gives LostSomeone + 1). Done when the field is documented beside `agents()` and the GD suite passes.

### OST-488 · From any distance the colony is a crowd of identical figures: nothing under them shows how they feel

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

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

### OST-492 · Two audits on the same day scored the pillars 3/3/4/3 and 3/4/5/3 because nothing says what a 10 is

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

All four pillars. The goal is "toward 10/10" against The Sims, RimWorld and Dwarf Fortress; without a written 10 every fix is judged by whoever reviews it, and a later audit cannot say whether the game moved. RimWorld's own design is tuned against explicit numbers (mood thresholds, storyteller curves); this rubric does the same for Ostrog's pillars. Tracking issue: [#218](https://github.com/danhicks96/ostrog-public-ci/issues/218).

**Depends on:** OST-491

**Acceptance:** All slices merged; the 2026-11-13 audit rescored with the rubric from the OST-154 baseline gives 3/4/5/3 or says per criterion why not. Done when a second person scoring the same baseline table gets the same pillar scores (the rubric leaves no criterion to taste).

### OST-493 · Add `tests/alive_lint.rs`: three 30-day openings, every key printed, first gates on time spent standing about

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and watcher: the standing-about share is the number a related item will move; it needs a floor under it the day it improves. Tracking issue: [#220](https://github.com/danhicks96/ostrog-public-ci/issues/220).

**Acceptance:** `crates/hf-sim/tests/alive_lint.rs::the_colony_is_not_mostly_standing_about` passes on main; with `Loiter`'s score tripled locally in `systems/decide.rs` (not committed) it fails naming `standing_share`. Done when both hold and each run's printed CPU time is under 4 minutes on the reference machine.

### OST-494 · Gate CI on repeats, quiet stretches and routine memories at today's worst, so a loop cannot creep back

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

These are the keys the loop fixes and a related item's mood formula will move; once moved they need a floor. Tracking issue: [#222](https://github.com/danhicks96/ostrog-public-ci/issues/222).

**Depends on:** OST-493

**Acceptance:** `crates/hf-sim/tests/alive_lint.rs::no_loops_no_long_silences_no_meal_only_memory` passes on main; making `Suspected` fire every night for every pair locally (not committed) fails it on `repeat7`. Done when both hold.

### OST-495 · Keep what personality already shows: gate curious people wandering and sociable people talking more

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

The behaviour fixes (a related item) will reshape decision scores; the two places personality already shows must not be lost on the way. Tracking issue: [#224](https://github.com/danhicks96/ostrog-public-ci/issues/224).

**Depends on:** OST-493

**Acceptance:** `crates/hf-sim/tests/alive_lint.rs::personality_still_shows` passes on main; setting `wander_weight` to a constant 1.0 locally (not committed) fails it. Done when both hold.

### OST-496 · Curious people wander and sociable people talk, but six of eight dispositions change nothing a watcher sees

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Inner life. Dwarf Fortress's personality facets and The Sims' traits each visibly change what a person spends time on; here the eight dispositions are drawn, inherited and named on the inspect panel, and only two of them change a day. The metric lets a related item show they made all eight matter. Tracking issue: [#225](https://github.com/danhicks96/ostrog-public-ci/issues/225).

**Depends on:** OST-491

**Acceptance:** All slices merged; the OST-154 baseline reports `traits_shown` for every seed and deity (today expected 2 of 8).

### OST-497 · Find out why the industrious work no more than the idle (r +0.12): too few orders, or a weight that cannot win

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life and the "people are the players" rule. If the cause is supply (the planner posts too little), no weight change will make industry show; if it is the score, a weight change will. The two lead to different issues. Tracking issue: [#226](https://github.com/danhicks96/ostrog-public-ci/issues/226).

**Acceptance:** Measured: the two shares for seeds 5 and 8, and the follow-up issue filed. Done when the development history entry exists.

### OST-498 · Every alive fix needs a "partner dies" or "two temperaments in the rain" test and would build its own

**Milestone:** Make the valley feel alive · **State:** Waiting on dependencies · **Developer:** None · **Public PR:** None

Measurement. If each inner-life fix writes its own bereavement scene, the scenes differ and the numbers do not compare. A shared builder plus OST-491's tally lets a related item state acceptance as "on `support::alive::bereaved`, `grief_drop_10d` >= 0.2". Tracking issue: [#227](https://github.com/danhicks96/ostrog-public-ci/issues/227).

**Depends on:** OST-491

**Acceptance:** All slices merged and used by at least one other cluster's slice.

### OST-499 · Add the shared "partner dies" scene and print today's grief curve on it

**Milestone:** Make the valley feel alive · **State:** Ready · **Developer:** None · **Public PR:** None

Inner life: a related item will claim "grief lasts"; they need the same scene and a printed before. Tracking issue: [#228](https://github.com/danhicks96/ostrog-public-ci/issues/228).

**Acceptance:** `crates/hf-sim/tests/alive_scenarios.rs::a_bereaved_partner_is_measured`: `bereaved(5101)`, `run_hours(.., 20 * 24, ..)`; asserts `grief_n == 1` and that `grief_drop_2d`, `grief_drop_10d`, `grief_days` are finite; prints them (with `--no-capture`) so the first grief fix records its baseline in its PR. Done when the test passes.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.

## Gated by a published release

No entries yet. Use this section only when work must wait for a named capability to ship. Record the capability and verification criteria; move the item out of this section only after linking the qualifying published release. Code availability, merge and CI prerequisites belong under ordinary dependencies.

## Stretch goals

No entries yet. Stretch ideas are not available to claim until promoted to `Ready` with concrete acceptance criteria.

### OST-450 · A lesson fades when it is not tested again

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

See the FIXLOG entry dated 2026-11-29 for the change.

**Acceptance:** The guard test named in that FIXLOG entry passes and fails without the change.

### OST-431 · An exile is felt by those who loved them

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

See the FIXLOG entry dated 2026-11-29 for the change.

**Acceptance:** The guard test named in that FIXLOG entry passes and fails without the change.

### OST-384 · A given ring or one's own fine work is cherished at once

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

See the FIXLOG entry dated 2026-11-29 for the change.

**Acceptance:** The guard test named in that FIXLOG entry passes and fails without the change.

### OST-386 · Losing an heirloom weighs more and renews grief

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

See the FIXLOG entry dated 2026-11-29 for the change.

**Acceptance:** The guard test named in that FIXLOG entry passes and fails without the change.

### OST-425 · A pairing that ended is remembered as former

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

See the FIXLOG entry dated 2026-11-29 for the change.

**Acceptance:** The guard test named in that FIXLOG entry passes and fails without the change.

### OST-372 · Turned out of a bed, a person minds who was in it

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

See the FIXLOG entry dated 2026-11-29 for the change.

**Acceptance:** The guard test named in that FIXLOG entry passes and fails without the change.

### OST-420 · Pairing speed is measured from the event log

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

See the FIXLOG entry dated 2026-11-29 for the change.

**Acceptance:** The guard test named in that FIXLOG entry passes and fails without the change.

### OST-439 · The valley's opinion of its adults is measured

**Milestone:** Make the valley feel alive · **State:** In review · **Developer:** Ostrog CI Social (SF) · **Public PR:** [#802](https://github.com/danhicks96/ostrog-public-ci/pull/802)

See the FIXLOG entry dated 2026-11-29 for the change.

**Acceptance:** The guard test named in that FIXLOG entry passes and fails without the change.
