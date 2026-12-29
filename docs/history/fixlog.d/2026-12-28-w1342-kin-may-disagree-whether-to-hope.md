## 2026-12-28 — Kin of somebody carried off may disagree whether to hope, and talk of it (W1342, on W715, W765 and W1029)

- Symptom: Everybody who cared for somebody carried off held the same hope for them, and it never came up between them.
- Cause: Nobody's hope was weighed from what they themselves had seen or been told.
- Fix: `accounts::hope_of` gives each person's hope that the one taken lives, from their own account: it fades with the days without word, a little less for one who saw it than for one who was told, more for the cheerful and for love, less for the worn. `accounts::disagree_on_hope` runs when two talk (act.rs, beside `on_talk`): if both care for the same captive and their hopes lie a quarter apart or more, how the talk ends is weighed by fondness and warmth against stubbornness and tiredness. Closer: each thinks better of the other and the less hopeful is eased. Otherwise a sore place. Once a day for each about the same person, with a Minor Chronicle line. Hand-set, `scaffold`.
- Guard: `tests/hope_disagree.rs` (two who agree, a stranger, and a captive back home are untouched). Not done: the rite without a body, and the hoper staying away from it.
