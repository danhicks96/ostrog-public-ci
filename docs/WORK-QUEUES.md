# Work queues for Ostrog

Use the links below to find open work. A label groups issues by the question they
answer. A single issue can appear in multiple views. The [backlog](BACKLOG.md)
owns the stable OST identifiers, claims and acceptance checks. Check a linked issue
for further measurements before marking a change complete.

| View | Question | Live list |
|---|---|---|
| Release checks | Can someone close, reopen and update a populated world safely on the target hardware? | [Open issues](https://github.com/danhicks96/ostrog-public-ci/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22plan%3A%20release%20checks%22) |
| Work and shelter | Can a person find real work, reach it and sleep somewhere dry after a setback? | [Open issues](https://github.com/danhicks96/ostrog-public-ci/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22plan%3A%20work%20and%20shelter%22) |
| Verification | Does a merged change meet every remaining acceptance check? | [Open issues](https://github.com/danhicks96/ostrog-public-ci/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22plan%3A%20verify%22) |
| Design review | Does a proposal preserve personal choice and a quiet view? | [Open issues](https://github.com/danhicks96/ostrog-public-ci/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22plan%3A%20design%20review%22) |
| Epics | Which larger outcome owns this work? | [Open issues](https://github.com/danhicks96/ostrog-public-ci/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22plan%3A%20epic%22) |

[All open issues](https://github.com/danhicks96/ostrog-public-ci/issues) · [Pull requests](https://github.com/danhicks96/ostrog-public-ci/pulls) · [Deferred proposals](MAVERICK-BACKLOG.md)

## Protect the save and qualify the build

Start with [#893](https://github.com/danhicks96/ostrog-public-ci/issues/893). A completed save that returns an error and a save worker still
holding the slot at the close deadline are distinct cases. Check both, including
recovery on the next launch. [#889](https://github.com/danhicks96/ostrog-public-ci/pull/889) concerns the first failure.

Keep platform checks under [#142](https://github.com/danhicks96/ostrog-public-ci/issues/142). Record native Windows install, update, artwork and
recovery on [#872](https://github.com/danhicks96/ostrog-public-ci/issues/872), Linux library compatibility on [#916](https://github.com/danhicks96/ostrog-public-ci/issues/916), timing at 500 residents on
[#914](https://github.com/danhicks96/ostrog-public-ci/issues/914) and the first crowd recolor on [#932](https://github.com/danhicks96/ostrog-public-ci/issues/932). Keep the build, hardware, number of workers
and enabled decision policy with the result. A small opening cannot establish performance
at the target population.

## First gameplay pass

Follow a single interrupted task through a wet night. Use the same seed and settings
for the comparison. Record the person, tick, known alternatives and actual outcome.
Then repeat across worlds to see how often that explanation holds.

| Question | Work to check | Evidence to collect |
|---|---|---|
| Is the job real? | [#998](https://github.com/danhicks96/ostrog-public-ci/issues/998) and [#1001](https://github.com/danhicks96/ostrog-public-ci/pull/1001) | Distinguish a vanished stack, a full destination and a worker who freely chose to rest. |
| Is the room reachable? | [#1006](https://github.com/danhicks96/ostrog-public-ci/issues/1006) and [#1013](https://github.com/danhicks96/ostrog-public-ci/pull/1013) | Walk from the stair to both upper rooms before and after an annex and reload. |
| Why did they stay put? | [#997](https://github.com/danhicks96/ostrog-public-ci/issues/997) | Compare rest with work only where a reachable job, inputs and time were available. |
| What made them act? | [#137](https://github.com/danhicks96/ostrog-public-ci/issues/137), [#144](https://github.com/danhicks96/ostrog-public-ci/issues/144), [#242](https://github.com/danhicks96/ostrog-public-ci/issues/242), [#250](https://github.com/danhicks96/ostrog-public-ci/issues/250) | Record the rough night, local materials, proposals and competing needs. Compare two people with the same options. |
| Who benefited? | [#147](https://github.com/danhicks96/ostrog-public-ci/issues/147), [#160](https://github.com/danhicks96/ostrog-public-ci/issues/160), [#491](https://github.com/danhicks96/ostrog-public-ci/issues/491) | Count usable beds and seats, displacement and who actually slept under cover. |
| What did rain change? | [#185](https://github.com/danhicks96/ostrog-public-ci/issues/185), [#187](https://github.com/danhicks96/ostrog-public-ci/issues/187) | Track awake adults by rain preference separately from sleeping people. Check cold injuries too. |
| What happens tomorrow? | [#509](https://github.com/danhicks96/ostrog-public-ci/issues/509), [#515](https://github.com/danhicks96/ostrog-public-ci/issues/515), [#516](https://github.com/danhicks96/ostrog-public-ci/issues/516), [#518](https://github.com/danhicks96/ostrog-public-ci/issues/518), [#522](https://github.com/danhicks96/ostrog-public-ci/issues/522) | Follow a goal through success, refusal or failure and look for a different future choice. |

## Find the right parent

These existing epics group related issues. Keep the individual tests and dependencies
on the child issues. A parent stays useful even after one of its examples works.

| Outcome | Parent issues |
|---|---|
| Home, meals and daily life | [#829](https://github.com/danhicks96/ostrog-public-ci/issues/829) dining · [#836](https://github.com/danhicks96/ostrog-public-ci/issues/836) pastimes and childhood · [#837](https://github.com/danhicks96/ostrog-public-ci/issues/837) visible activity |
| Personal decisions | [#830](https://github.com/danhicks96/ostrog-public-ci/issues/830) mood · [#831](https://github.com/danhicks96/ostrog-public-ci/issues/831) wants · [#832](https://github.com/danhicks96/ostrog-public-ci/issues/832) fear and learning |
| Who knows what | [#835](https://github.com/danhicks96/ostrog-public-ci/issues/835) hearing and smell · [#1037](https://github.com/danhicks96/ostrog-public-ci/issues/1037) sensory consequences · [#840](https://github.com/danhicks96/ostrog-public-ci/issues/840) information boundaries |
| Threats and recovery | [#833](https://github.com/danhicks96/ostrog-public-ci/issues/833) pressure · [#838](https://github.com/danhicks96/ostrog-public-ci/issues/838) capture and reunion |
| Following a story | [#834](https://github.com/danhicks96/ostrog-public-ci/issues/834) biographies · [#839](https://github.com/danhicks96/ostrog-public-ci/issues/839) catching up · [#733](https://github.com/danhicks96/ostrog-public-ci/issues/733) lived-in places |
| Quality and scope | [#424](https://github.com/danhicks96/ostrog-public-ci/issues/424) behavior goals · [#146](https://github.com/danhicks96/ostrog-public-ci/issues/146) breadth · [#142](https://github.com/danhicks96/ostrog-public-ci/issues/142) release qualification |

Record surprising behavior on [#737](https://github.com/danhicks96/ostrog-public-ci/issues/737) and open research questions on [#738](https://github.com/danhicks96/ostrog-public-ci/issues/738).
For new experiments, check the [proposals](EMERGENCE-ENHANCEMENTS.md) for overlapping work.

## Design questions to resolve together

- [#128](https://github.com/danhicks96/ostrog-public-ci/issues/128), [#292](https://github.com/danhicks96/ostrog-public-ci/issues/292) concern who can propose or commit the colony to work. Preserve the distinction
  between an individual accepting a task and a planner forcing a result.
- [#213](https://github.com/danhicks96/ostrog-public-ci/issues/213), [#214](https://github.com/danhicks96/ostrog-public-ci/issues/214) cover mood and recognition.
  Check both Quiet and Details at normal zoom. The permanent portrait strip
  and its dependent tasks were retired in #369, #373, #215 and #376.
- Compare the task behind each request before combining two issues. If the tests differ,
  keep both tests. When one issue entirely covers another, link the surviving issue and
  transfer any unique evidence before retiring the duplicate.

## Acceptance review

Check the merged implementation, the named test and any required population measurement.
Record the build and exceptions. Keep the original thresholds visible when an experiment
misses them. Review the measure separately if the old baseline described different behavior.

| Example | What is still material |
|---|---|
| [#34](https://github.com/danhicks96/ostrog-public-ci/issues/34) | [Per-site count](https://github.com/danhicks96/ostrog-public-ci/issues/34#issuecomment-7465329410) found 20 departures from Nis against the requested 26. |
| [#248](https://github.com/danhicks96/ostrog-public-ci/issues/248) | [Earlier versus current mood](https://github.com/danhicks96/ostrog-public-ci/issues/193#issuecomment-7490656911) compares two balance settings. The original reporting check in #193 is complete. |
| [#261](https://github.com/danhicks96/ostrog-public-ci/issues/261) | [Grief and break rates](https://github.com/danhicks96/ostrog-public-ci/issues/261#issuecomment-7480590019) still differ from the allowed range. |
| [#309](https://github.com/danhicks96/ostrog-public-ci/issues/309) | [#1041](https://github.com/danhicks96/ostrog-public-ci/pull/1041) reports 45 of 97 tantrums broke nothing. The ceiling is 25%. |
| [#397](https://github.com/danhicks96/ostrog-public-ci/issues/397) | The physical second-screen return check is distinct from the scripted idle timer. |
| [#491](https://github.com/danhicks96/ostrog-public-ci/issues/491) | [The earlier census](https://github.com/danhicks96/ostrog-public-ci/issues/491#issuecomment-7495980300) counted 8 of 23 occupied homes with enough seats. Retest the 80% target with current layouts. |
| [#523](https://github.com/danhicks96/ostrog-public-ci/issues/523) | [#1028](https://github.com/danhicks96/ostrog-public-ci/pull/1028) counted events accurately in a controlled run. Reproducing old drowning rates is a separate check. |
| [#984](https://github.com/danhicks96/ostrog-public-ci/issues/984), [#985](https://github.com/danhicks96/ostrog-public-ci/issues/985) | Follow-ups preserve the missed mood and gathering checks from closed issues [#535](https://github.com/danhicks96/ostrog-public-ci/issues/535), [#556](https://github.com/danhicks96/ostrog-public-ci/issues/556). |

[Claim and closure rules](BACKLOG.md#claiming-and-closing-work) · [Release criteria](DEFINITION_OF_DONE.md)

### Merged work still needing evidence

This is the 12 December 2026 review of `c5d0e8c`. Use the current backlog for
ownership and the linked issues for their full measurements. A closed issue may
still have a more demanding measurement than its matching entry.

| Area | OST entries | Check before accepting |
|---|---|---|
| Grief and memory | 215–218, 550 | Check mood before and after loss, early pairing, grave visits, repeated reminders and dazes at the grave. The focused tests cover individual examples. |
| Mood and breaks | 202–205, 242, 323, 549 | Reconcile the vivid-loss threshold in [#726](https://github.com/danhicks96/ostrog-public-ci/pull/726). Keep per-person rates, duration, clamp and census checks separate from the small fixtures. |
| Witnesses and warnings | 173, 471, 1100 | Verify the 600-day suspicion counts, the complete reserved-cue guard and the three visibility controls. Identifying an action is separate from knowing who saw it. |
| Stories and reputation | 507, 542, 543, 546, 835 | Check repeated telling, darkness, joy per birth, stories about the dead and the broader reputation outcome against the original populations. |
| Watch and crises | 517–519, 539 | Run the crisis and watch measurements. A passing staged alarm does not establish its frequency on ordinary nights. |
| Aims and lessons | 326, 328, 348, 352 | Locate the pre-rule baseline, verify both social aims across seeds, reconcile ice counts and follow the existing [status PR](https://github.com/danhicks96/ostrog-public-ci/pull/1047) for 352. |
| Travel and activity | 134, 554 | Check the posted failure table and the child and adult census against the original criteria. |
| Catch Up and observation | 012, 862, 868 | Verify a physical second screen and the three-line folding cap. In the seed 1 two-day comparison the saved worlds matched. The CLI reported missed events but omitted the three glance fields requested by [#420](https://github.com/danhicks96/ostrog-public-ci/issues/420). |
| Release | 800 | Require the platform and recovery checks above. |

## Review acceptance without changing tickets

Run `python3 -I tools/docs/acceptance_review.py snapshot.json` on a local, sanitized
snapshot. Supply both arrays, including closed issues and merged PRs. Use the field
names and uppercase states exported by the tracker. The minimal format is

```json
{
  "issues": [{"number": 10, "title": "[OST-123] Example", "state": "OPEN"}],
  "pulls": [{"number": 21, "state": "MERGED"}]
}
```

The JSON output lists original acceptance text, stable keys, issue and PR numbers
and reasons to check each entry. A short snapshot will flag unavailable links.
Check the actual recording or test, the linked discussion and any exceptions
before resolving a ticket. A merged PR may cover only one slice. The cutoff
heuristic looks for interrupted code spans and incomplete sentences near the
old import limit. It can miss a paraphrase or flag a legitimate summary.

If the command reports unavailable inputs, check the path and snapshot format
before trying again. Keep the snapshot local. Record its date and source revision
with the review. No credentials, network, issue writes or test runs are involved.
Run `python3 -I tools/tests/acceptance_review_test.py` for the offline fixtures.
