# A person's mind

[Simulation](../../README.md) · [Decision loop](../systems/README.md) · [Root map](../../../../README.md#architecture-map)

Start at [mind](mod.rs), [knowledge](knowledge.rs) and [agent state](../agents.rs). The mind represents
what this individual knows and experiences, not everything that exists in the world.
[Perception](../systems/perceive.rs) updates known observations; [decision scoring](../systems/decide.rs)
uses those observations along with needs and traits. [Belief](../systems/beliefs.rs) and [learning](../systems/learn.rs)
consume simulation outcomes. Their future effects flow back through the tick loop.
Lasting [fears](fears.rs) (saved on the agent as `fears`, empty in an old save) are formed only from
recorded events by the [fears stage](../fears.rs), after the tick's events are flushed.

[Save-memory tests](../../tests/save_memory.rs) cover continuity at the persistence boundary. The
[selected-person Why lens](../why.rs) is diagnostic state, not a substitute for the person's knowledge
or the [durable chronicle](../chronicle/README.md).

## Personal knowledge and recovery

The enhanced policy's `learning` switch enables [experience](../experience.rs).
[Perception](../systems/perceive.rs) corrects reports in sight, and
[execution](../systems/act.rs) verifies the selected object or source on arrival.
A failed forage records a [reaction attempt](problems.rs) and a revisable
[lesson](learning.rs). Later gathering at the same site records the new outcome.
No food or water is granted by a remembered location.

- Confidence uses the age of the original sighting. The half-confidence ages for
  people, items, plants, water and structures are eight minutes, 45 minutes,
  three hours, three days and five days. Aging leaves at least 15% of the stored
  confidence. Tune `lifetime` in `experience.rs`.
- A personal question after a failed search can draw practical advice during
  conversation, at most once per game hour. A retelling never increases the
  original confidence. Useful food and water tips earn separate credit with the
  listener, fading over three days. Time passing does not establish dishonesty.
- Each person remembers up to 16 recent place outcomes, 12 reports, eight
  adviser and topic pairs, and 12 checked locations. Three consecutive
  outcomes cap the location bias. A changed result replaces the streak and
  a day without trying that place removes its influence.
- A noise, observed material shortage or food report may motivate a visit.
  The visit relies on normal local perception. A new cue at the same location
  can prompt a return. The [watcher](../view/watcher.rs) reads the same
  agent records without modifying them.

Run `cargo test --locked -p hf-sim --test autonomy_learning --test knowledge`
to exercise the enhanced behavior and baseline information sharing.
