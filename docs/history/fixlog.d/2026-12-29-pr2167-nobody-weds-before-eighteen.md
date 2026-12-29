## 2026-12-29 — Nobody under eighteen marries into a camp, on either side (#2167)

- Symptom: a captive of fifteen could be married into the camp that held them, and to a member of sixteen.
- Cause: `married_in_daily` left out only children (grown is fifteen) and took members from sixteen.
- Fix: eighteen on both sides (`WED_FROM`), a floor that is meant to stay.
- Guard: `tests/captive_rescue.rs` nobody_under_eighteen_marries_in_and_no_member_under_eighteen_is_married.
