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
- The experience lists track up to 16 recent place outcomes, 12 reports for
  checks and advice credit, eight adviser and topic pairs, and 12 checked
  locations. Three consecutive
  outcomes cap the location bias. A changed result replaces the streak and
  a day without trying that place removes its influence.
- A noise, observed material shortage or food report may motivate a visit.
  The visit relies on normal local perception. A new cue at the same location
  can prompt a return. The [watcher](../view/watcher.rs) reads the same
  agent records without modifying them.

Run `cargo test --locked -p hf-sim --test autonomy_learning --test knowledge`
to exercise the enhanced behavior and baseline information sharing.

## Where a tip came from

At a conversation, the [speaker](../experience/conversation.rs) offers food
and water locations from their own retained sightings and reports. The
[listener](../../../hf-preference/src/reports.rs) considers the offered
observation using their own knowledge. A spoken safety objection during a
request can prompt one other food suggestion. A silent refusal ends that offer.

[Knowledge](knowledge.rs) saves the source with each retained report, even
when learning is off or the recent list has turned over. The observation has
its original date. The report adds the witness, immediate teller, when that
teller acquired it, when the listener heard it and the number of handovers.
One independent witness can confirm the same observation without raising
confidence. Forgetting the observation drops its sources. Seeing it in person
supersedes the report, including on the same tick.

A [legacy save](../save/README.md) can lack this source record. The holder
can use the location, but cannot pass it on as an eyewitness. Reading the
note leaves it unchanged. The [conversation tests](../../tests/autonomy_learning.rs)
check turnover, restored and unknown sources, fresh sightings and refusal.

## Speaking about a conviction

In a [two-person exchange](../systems/beliefs.rs), each participant offers
at most one of their own held views. Both offers are chosen before either
listener reacts. The [speech rule](../../../hf-preference/src/expression.rs)
considers the magnitude of a stance times confidence, including exactly
0.2. Opposition keeps its sign. A tie keeps the later canonical topic,
regardless of the saved list order.

Someone whose only remembered source is the listener can choose another
topic instead. The same applies when that listener directly supplied the
current position, even if an older source survives. The game still applies
the listener's trust and openness on hearing the chosen stance. A mixed
history cannot tell us whether every source was independent.

The [conversation cases](../../tests/convictions.rs) check real reciprocal
talk, later contact after loading, and the choice among competing views.

## Telling a personal story at the hearth

A speaker can share a [lesson](../systems/culture/accounts.rs) from
their own life. They need a dated experience that still supports the
side they take. A contrary event may weaken an opinion without explaining
why someone held it. If the person changes sides, forgets the supporting
event or has only an old undated source list, that experience no longer
qualifies.

The [choice](../../../hf-preference/src/account.rs) considers topics
with at least one listener outside the repeat window. It uses the same
strength threshold and tie rule as conversation. If no lesson qualifies,
an adult who remembers the journey can speak of their own past. The
person must have arrived and have an unambiguous link to that life.
Silence is possible. A person lying hurt may hear a story but cannot
take the floor.

Each listener hears the same account. On a first hearing of that topic
from that person in a year, the listener weighs the signed claim using
their own trust. They may disagree. A repeated hearing refreshes the
date without teaching the lesson again. The game keeps 32 recent
speaker and subject pairs per listener, so a forgotten pair can count as
new. Each listener also keeps the latest personal hearing with the event,
speaker, content and response. An older save can lack this detail.

The [witness](../../tests/personal_accounts.rs),
[speaker](../../tests/narrator.rs) and
[arrival](../../tests/remembered_arrival.rs) cases cover personal accounts.
Tales of ruins, local reputations and stories of the wider world follow
separate rules.

## A morning invitation

The [morning pass](../systems/life.rs) can bring together two adults in
the same community who meet the family rules. Each must be available to
the other and stand on the same tile or one legal step away on the same
level. Each needs their own dated record of meeting the other. An old
opinion with no such date cannot establish acquaintance.

The [invitation](../../../hf-preference/src/invitation.rs) belongs to
one person. A partner, an active promise, grief or a recent exile can
delay it. Among familiar people this person likes and would welcome,
they invite the one they like most. Equal opinions favor the lower
person ID. Other people's private answers cannot change this shortlist.
All answers precede any new partnership.

When two people choose each other, the pass rechecks the encounter and
their single status. Only then can it record the shared event, their
memories and any gift. An unanswered invitation has no second choice
that morning.

The [invitation](../../tests/invitations.rs),
[bereavement](../../tests/away_grief.rs) and
[exile](../../tests/justice.rs) cases exercise this rule. A real
conversation supplies the missing introduction in the last two cases.
A secondhand opinion alone and a distant acquaintance both fail.
