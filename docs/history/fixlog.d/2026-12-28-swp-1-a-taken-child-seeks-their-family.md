## 2026-12-28 — A taken child seeks their family by memory, kin, a life of their own and the years (SWP-1)

- Symptom: Every grown child taken below came up to seek their family on a flat one day in sixty, whoever they were, and a seeker turned back after exactly two days.
- Cause: The chance and the two days were fixed, and read nothing about the seeker.
- Fix: `taken::seek_chance` weighs the base chance by memory (taken at six or older remembers), living kin (none cuts it to a tenth), a child of their own (halves it) and the years (wears it to a third). A seeker with kin in sight (fifteen tiles) is given a day more. Numbers scaffold (`SWP-1-01`).
- Guard: `tests/deep_gate.rs` a_grown_child_seeks_by_what_they_remember_and_whom_they_have and a_seeker_with_kin_in_sight_keeps_looking_past_two_days. Not done: treatment where they are, a trigger (a loss, a rumour), hunger and weariness ending the search, the flat chances of the meeting (`taken.meeting`: 0.9 less 0.02 a year, 0.4, 0.7).
