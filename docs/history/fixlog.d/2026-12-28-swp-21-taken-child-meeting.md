## 2026-12-28 — A taken child knows and follows a parent by what they remember and have (SWP-21)

- Symptom: a grown child met by a parent was known by a flat chance and went back by a flat chance, whatever age they were taken and whatever life they had now.
- Cause: `taken::meeting` used fixed numbers.
- Fix: `taken::meeting_chances` scales them by how much they remember (age taken) and halves going back for a child of their own below. Tagged scaffold `SWP-21-01`.
- Guard: `deep_gate.rs::a_grown_child_knows_and_follows_by_what_they_remember_and_have`.
