## 2026-12-28 — A campfire: a small fire from fuel to hand, burning only as long as the fuel (FROZE-3c, slice 1)

- Symptom: People caught out in the cold far from a hearth had no way to make warmth for themselves.
- Cause: A fire in this game was only a built stone hearth, ordered by the camp.
- Fix: A new structure kind, the campfire, is laid on bare ground from firewood to hand (`fuel::light_campfire`): no fuel, no fire. It burns one hour per piece of firewood (a hearth burns three; scaffold CAMPFIRE-01) and warms those within three tiles in line of sight, like any open fire. When its fuel is gone or water stands over it, nothing is left of it and the ground is free again. `Structure::gives_heat` is the one check, for a hearth or a campfire, that it warms now. The tile inspector goes by it too.
- Guard: `tests/a_campfire_warms_while_its_fuel_lasts_and_not_after.rs` (the warming test fails with the campfire not counted as a heat source); `tests/a_campfire_is_shared_kept_to_one_and_gone_when_out.rs` (a dead or drowned campfire stood for good before).
