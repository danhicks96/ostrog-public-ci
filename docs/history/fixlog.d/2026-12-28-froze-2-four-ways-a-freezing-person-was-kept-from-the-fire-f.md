## 2026-12-28 — Four ways a freezing person was kept from the fire (FROZE-2)

- Symptom: Tracing a person at warmth nothing on seed 5 (whimsical) found four causes.
- Cause: (1) Beside a lit fire the air no longer takes warmth, so the cold goal never opened and a body at the edge of frostbite walked off hauling; it now stays open below warmth 0.25.
- Fix: (2) Cold sleepers kept the bed's pull; the wish to sleep now fades to nothing as warmth falls from 0.25 to 0 (scaffold FROZE-WAKE-01). (3) A roof they had just found no way to was offered again and the next roof or the camp never was; a target in that cool-down is now skipped. (4) The one side of the lit hearth they would stand at had water on it and the walk was thrown out "under water" while it scored 5; a wet side is skipped and the next side used.
- Guard: `tests/a_frozen_person_by_a_lit_fire_does_not_walk_off_from_it.rs` (fails before, both the fire and the water-side tests) and `tests/a_person_freezing_in_bed_gets_up.rs`. Not finished: a freezing person 40 tiles out still got no walk back offered in the trace. `examples/cold_trace.rs` follows the first person frozen four hours and prints what they weighed.
