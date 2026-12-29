## 2026-12-29 — A party goes home knowing what it saw, and finds somebody who was taken in (#2167)

- Symptom: a party that saw the captive alive, or married and staying, came home with nothing of it in anybody's own account (0 of 49), so nobody could tell it. A party that came for somebody who had been taken in was told they were not there (60 of 60).
- Cause: only the caravan's log said what was seen, and the arrival looked for the held and the married but not for somebody living there as one of the place.
- Fix: `saw_there` puts what they saw into each member's account; somebody taken in is found, and weighs going or staying as somebody married there does (tag W1373O-WED-GO-01, which now covers both).
- Guard: `tests/captive_rescue.rs` a_party_that_finds_them_married_and_staying_goes_home_knowing_it and a_party_finds_somebody_who_was_taken_in_and_lives_there.
