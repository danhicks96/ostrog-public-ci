## 2026-12-29 — What a traveller heard of a captive is passed on at home (#2167)

- Symptom: somebody back from the road who had been told that a captive died, lived or married could not tell the captive's kin, if the kin already knew of the taking. And whoever was told of a taking by somebody who had let go of the hope had let go of it too, at once.
- Cause: an account already held took only a better heading from a new telling (`accounts::keep`), and a told copy carried the teller's own `let_go`.
- Fix: word of what became of them is dated (`news_at`), later word is told in talk and heard as far as the teller is trusted, and letting go stays the teller's own.
- Guard: `tests/captive_rescue.rs` kin_who_knew_of_the_taking_are_told_what_a_traveller_heard and nobody_gives_up_hope_because_the_teller_has.
