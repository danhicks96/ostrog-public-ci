## 2026-12-28 — A cold person with firewood and know-how lights a fire where they stand (FROZE-3c, slice 2)

- Symptom: A person at warmth under a quarter with no lit hearth or roof they know of, carrying firewood on open ground, now weighs lighting a small fire where they stand (`Goal::LightFire`) against the walk back to camp.
- Cause: The pull is 1.8 times their know-how (a novice a fifth, a tenth more per cooking level), times the fuel (a third per piece), times how far camp is (nearer favours the walk, farther the fire); the pieces they lay (at most four) are used up and burn as long as they last.
- Fix: Scaffolds LIGHTFIRE-PULL-01 and LIGHTFIRE-PIECES-01. No firewood, no fire.
- Guard: `tests/a_cold_person_with_firewood_lights_a_fire_where_they_stand.rs`. Not yet: wind shelter (row 2154) and a way to light as an item; know-how stands for the old skill of making a spark.
