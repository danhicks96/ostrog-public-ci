## 2026-12-28 — Somebody freezing feeds a dead hearth sooner (FROZE-1, partly)

- Symptom: On seed 5 (whimsical, 90 days) three young people froze, each at warmth nothing for nine hours, doing the day's chores; the camp's one hearth was unlit at the first deaths.
- Cause: On seed 5 (whimsical, 90 days) three young people froze, each at warmth nothing for nine hours, doing the day's chores; the camp's one hearth was unlit at the first deaths.
- Fix: On seed 5 (whimsical, 90 days) three young people froze, each at warmth nothing for nine hours, doing the day's chores; the camp's one hearth was unlit at the first deaths. The order to feed a hearth was weighed the same by everyone; a cold person now weighs it the more, the colder they are (nothing above warmth 0.5, rising to four times at none; scaffold FROZE-HEARTH-01).
- Guard: `tests/a_cold_person_takes_the_order_to_feed_a_dead_hearth_sooner.rs` (fails before). Not finished: later runs still lose people to the cold with a lit hearth known and reachable, so a second cause remains (see the row's report). `deaths_probe` prints each frozen person's needs, nearest hearths and whether they know and can reach them.
