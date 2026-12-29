## 2026-12-29 — Travellers ask the people they come to (#2167)

- Symptom: in a game nobody on the road was ever told anything of somebody carried off: 0 of 60 traders at a friendly place that knew.
- Cause: `ask_at` looked for the asker among the people on the map, and whoever is with a caravan is in `overworld.away`. Its tests stood the asker at home.
- Fix: the asker is found on the road. As the gift now leaves the party's bags, it no longer reaches into the meals the walk home takes.
- Guard: `tests/captive_rescue.rs` somebody_on_the_road_asks_the_people_they_come_to_and_is_told and a_traveller_gives_only_what_the_road_home_can_spare, both through the day's own step.
