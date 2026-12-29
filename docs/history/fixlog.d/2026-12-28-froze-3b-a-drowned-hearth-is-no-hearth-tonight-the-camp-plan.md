## 2026-12-28 — A drowned hearth is no hearth tonight: the camp plans another on dry ground (FROZE-3b)

- Symptom: On seed 5 the camp's one hearth lay under a flood, no second fire was planned, and people froze on dry ground beside a camp with no fire.
- Cause: A hearth under water, or in a flood's way, still counted as the camp's hearth.
- Fix: It no longer counts until the water is gone. Meanwhile the planner orders another at the first spot clear of a flood's way: three tiles off the home, then eight and sixteen tiles out (scaffold FROZE-SECOND-01). A camp with a hearth by the flood and no dry spot for another waits for the water to go; before, it ordered one by the water every hour, 12 in 12 hours, until its stone ran out.
- Guard: `tests/a_drowned_hearth_is_not_the_camps_hearth.rs` (fails before; a_camp_with_no_dry_ground_does_not_order_hearth_after_hearth for the wait). Seed 5 (whimsical) to day 113: no one froze, against six before (one seed; run noise cannot be ruled out). Not done: those caught out far from camp huddling, or a windbreak.
