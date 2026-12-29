## 2026-12-29 — Word that a captive married or died reaches those who ask (#2167)

- Symptom: a place that knew the captive had married or died never said so (0 of 60 askers told), and a place that had heard of the taking never heard what became of them (0 of 200).
- Cause: `ask_at` passed over anybody no longer on a held roll, which is where the married and the dead are; `pass_word` passed on nothing about a taking already heard of.
- Fix: people ask as long as the one taken has not come home; later news of a taking, or a later taking, is passed on and nothing is taken back by older word.
- Guard: `tests/captive_rescue.rs` a_traveller_is_told_that_the_captive_married_there_once_they_are_off_the_held_roll, a_traveller_is_told_that_the_captive_died_there and a_place_that_heard_of_the_taking_hears_later_that_they_married_or_died.
