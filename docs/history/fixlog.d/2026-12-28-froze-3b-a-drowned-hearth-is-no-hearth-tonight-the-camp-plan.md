## 2026-12-28 — A drowned hearth is no hearth tonight: the camp plans another on dry ground (FROZE-3b)

- Symptom: On seed 5 the camp's one hearth lay under a flood yet still counted as the camp's hearth, so no second fire was planned and people froze on dry ground beside a camp with no fire.
- Cause: A hearth the flood has drowned or stands in the way of no longer counts; the planner orders another at the first spot, three tiles off the home and then eight and sixteen tiles out, that is clear of a flood's way (scaffold FROZE-SECOND-01).
- Fix: The old hearth counts again once the water is gone.
- Guard: `tests/a_drowned_hearth_is_not_the_camps_hearth.rs` (fails before). Seed 5 (whimsical) to day 113: no one froze, against six before (one seed; run noise cannot be ruled out). Not done: those caught out far from camp huddling, a windbreak, or a fire lit where one stands.
