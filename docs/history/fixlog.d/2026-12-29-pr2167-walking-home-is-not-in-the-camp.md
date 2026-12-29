## 2026-12-29 — Somebody who slipped away is on the road, not in the camp (#2167)

- Symptom: a captive walking home could still sicken and die in the camp, be taken in, marry there or be let go, and a party that came for them found them there. With no way in to a home on the day they arrived, they were back in the camp.
- Cause: runners stay on the site's held roll until they are home, and everything else read that roll.
- Fix: `Site::kept` leaves out whoever is on the road, and the camp's days, the captors' letting go and a party's arrival read it. A runner who finds no way in waits on the road.
- Guard: `tests/captive_rescue.rs` nothing_at_the_camp_happens_to_somebody_who_is_walking_home, a_party_does_not_find_somebody_at_the_camp_who_is_walking_home and a_runner_who_finds_no_way_in_waits_on_the_road.
