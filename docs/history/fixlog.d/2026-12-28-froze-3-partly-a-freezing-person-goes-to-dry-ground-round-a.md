## 2026-12-28 — A freezing person goes to dry ground round a flooded camp (FROZE-3, partly)

- Symptom: On seed 5 about day 60 the camp lay in a flood's way and its one hearth was out.
- Cause: A person out on dry ground at warmth nothing weighed the walk back to the camp edge at 1.8, but it was thrown out "in the flood's way" and they loitered until they froze.
- Fix: Now, when the edge is wet, they weigh the nearest dry ground they can reach round the camp (rings 2 to 16 tiles out, scaffold FROZE-DRY-01), and a spot they just found no way to is skipped.
- Guard: `tests/a_freezing_person_goes_to_dry_ground_when_the_camp_is_flooded.rs` (fails before). Not finished: on dry ground at the camp they still freeze, because the camp's flooded hearth still counts as standing, so nobody plans a second fire on dry ground and nobody lights one where they stand (a fire or lean-to from fuel at hand, weighed by cold, is the next build).
