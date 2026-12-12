# Ostrog development status

**12 December 2026 · 0.2.0 · [simulation build c5d0e8c](https://github.com/danhicks96/ostrog-public-ci/tree/c5d0e8c)**

The game runs locally. This is a development build with experimental art. For a published
version, check [release history](RELEASE-HISTORY.md). See [work queues](WORK-QUEUES.md)
for open checks and [the backlog](BACKLOG.md) for implementation ownership.

## What to try

| Goal | How to see it | Limit of the evidence |
|---|---|---|
| Follow the search | In [The Missing Seven](THE-MISSING-SEVEN.md), press **M** and compare the founders’ reports. | Hearing a rumor and seeing someone alive give different evidence. A reunion is never guaranteed. |
| Watch a person change course | Turn on **Enhanced decisions** on Review. Inspect **Why?** after a new choice and use [F10 and F11](FIELDWORK.md) for sensory contacts. | Baseline decisions are the default. A contact may affect a score without changing the winner. |
| Follow a craft through a family | Leave [Life paths](LIFE-PATHS.md) on and compare aptitude, practice and learned techniques. | There are 55 underlying trades. A pair of trades shares work with those two trades. |
| Find traces of earlier societies | In [Legends](AGES.md), compare a surviving work with what an actual reader has learned. | Earlier ages sample research efforts. They do not continuously simulate each household. |
| Visit another community | Use **Q** in [First watch](FIRST-WATCH.md) and select a marker. | The camera can follow communities on the active regional map. Separate locations alone cannot explain why anyone left. |

## Evidence and remaining questions

- [Work-family measurement](https://github.com/danhicks96/ostrog-public-ci/issues/562#issuecomment-7621185832)
  recorded a median top-family share of 0.418 across eight 600-day runs at `9056d7e`.
  This is a historical comparison for work preference changes. The newer build has
  separate career and decision settings.
- [Seating](https://github.com/danhicks96/ostrog-public-ci/issues/491#issuecomment-7495980300)
  still needs a new census on the current layouts. The four-person example passed.
  Eight of 23 occupied homes met the earlier seating check, below the 80% target.
- [Weather response](https://github.com/danhicks96/ostrog-public-ci/issues/185)
  needs separate measurements for awake adults with different preferences and for
  sleepers seeking shelter. Count accessible alternatives at the time of each decision.
- [Release qualification](DEFINITION_OF_DONE.md#current-release-rehearsal-evidence)
  covers save recovery, production artwork, platform checks and performance.
  The [500-person timing issue](https://github.com/danhicks96/ostrog-public-ci/issues/914)
  remains open. No performance targets changed in this review.

## Reading older documents

Dates and checkpoint names in design notes identify the source of an idea. Words like
“today” refer to that checkpoint. Historical issue numbers can refer to an earlier
tracker. Follow explicit links for current work. See [the design rules](design-rules.md),
[decisions](DECISIONS.md) and [implementation map](../README.md#architecture-map)
when checking an individual feature.

When adding a measurement, record the commit, platform, setup flags, seed, duration,
population and the metric's denominator. Link the evidence and record any missing runs.
Keep changes to acceptance targets explicit and separate from the result being evaluated.
