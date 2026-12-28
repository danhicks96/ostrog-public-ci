## 2026-12-28 — Someone lying hurt is no longer made to walk out

- Symptom: a person on their way out of the region who was lying hurt got up at the next look for a way out and walked on, before they were able to (#198).
- Cause: that look leaves alone somebody who is eating, foraging, drinking or asleep (`society::leaver_tending_need`), but lying hurt (`Activity::Down`) was not on the list.
- Fix: it is now.
- Guard: `active_food_water_and_rest_actions_are_not_replaced_by_an_exit_route` in `leavers.rs`.
