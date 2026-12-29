## 2026-12-28 — A freezing person goes to dry ground round a flooded camp (FROZE-3, partly)

- Symptom: On seed 5 about day 60 the camp lay in a flood's way and its one hearth was out. A person out on dry ground at warmth nothing loitered there until they froze.
- Cause: They weighed the walk back to the camp edge at 1.8, but it was thrown out "in the flood's way", and nothing else was on offer.
- Fix: When the edge is wet, they weigh the nearest dry ground they can reach round the camp (rings 2 to 16 tiles out, scaffold FROZE-DRY-01), and a spot they just found no way to is skipped.
- Guard: `tests/a_freezing_person_goes_to_dry_ground_when_the_camp_is_flooded.rs` (fails before). What it left open, a camp whose only hearth is drowned and nobody lighting a fire where they stand, is mended by FROZE-3b and FROZE-3c.
