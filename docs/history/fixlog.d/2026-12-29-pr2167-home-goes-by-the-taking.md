## 2026-12-29 — Home does not stop searching or grieving because of a marriage nobody has told them of (#2167)

- Symptom: the morning a captive married into the camp or was taken in, their partner at home stopped going after them (171 of 300 mornings before, none after), stopped hoping and dreading, and lost the thought that they were taken, with no word come.
- Cause: `captive_rescue::daily`, `accounts::unsettled` and `strain::step` went by the camp's held roll, which was the same as "not home yet" until a captive could leave it for a life there.
- Fix: `captive_rescue::taken_since` says who was carried off and has not come home since, from the roll or the captors' own word, and all of them read it. Talk of hope and letting go of it read it too, so somebody home again and off on a journey is not spoken of as held.
- Guard: `tests/captive_rescue.rs` nobody_at_home_stops_searching_because_of_a_marriage_they_have_not_heard_of, what_the_partner_feels_does_not_change_because_of_a_marriage_they_have_not_heard_of and nobody_goes_after_somebody_who_has_been_home_since_and_is_off_on_a_journey; `tests/hope_disagree.rs` nobody_argues_over_somebody_who_came_home_and_is_off_on_a_journey.
