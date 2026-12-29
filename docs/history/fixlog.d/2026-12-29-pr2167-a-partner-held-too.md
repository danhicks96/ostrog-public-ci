## 2026-12-29 — A husband or wife held in the same camp holds somebody back from marrying in (#2167)

- Symptom: a captive whose husband or wife was carried off with them married into the camp as readily as somebody single: 109 of 3,000 mornings each, against 18 with the partner at home.
- Cause: `married_in_daily` counted a partner only when they were not on any held roll.
- Fix: a partner counts wherever they are.
- Guard: `tests/captive_rescue.rs` a_captive_whose_partner_is_held_beside_them_marries_in_no_more_than_one_whose_partner_is_home.
