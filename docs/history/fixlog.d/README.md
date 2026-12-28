# Pending fix-log entries

Each behavior-fix PR adds one uniquely named dated fragment here instead of
editing the shared [fix log](../FIXLOG.md). Use
`YYYY-MM-DD-issue-123-short-description.md` (or another unique work identifier).
Do not reuse an entry name. Include exactly one heading and the following sections:

    ## 2026-12-27 — Short description

    - Symptom: what failed.
    - Cause: why.
    - Fix: what changed.
    - Guard: which test fails before and passes after.

Keep each entire entry in UTF-8 with LF line endings. Ordinary PRs validate
pending fragments with `python3 tools/docs/fixlog.py`, without changing history.
For a behavior-fix review, `python3 tools/docs/fixlog.py --require-entry BASE`
checks the committed changes relative to their merge base; legacy PRs with a
new dated heading in the shared log still qualify. The reviewer determines
whether a change is a behavior fix, and still checks the guard evidence.

Only the drain folds after joining a train:
`python3 tools/docs/fixlog.py --fold`, then
`python3 tools/docs/fixlog.py --require-folded`.
Commit the updated history and the removal of its folded fragments together.
The fold preserves old history bytes and records each fragment's identity and
digest, so an interrupted retry cannot duplicate an entry.
