# People and the tick pipeline

[Root map](../../../../README.md#architecture-map) · [Simulation](../../README.md) · [History](../chronicle/README.md)

[The pipeline](mod.rs) is the authoritative ordering. Follow one decision:

1. [Perception](perceive.rs) updates the agent's local [knowledge](../mind/knowledge.rs) (see the [mind map](../mind/README.md)). A person is not omniscient.
2. [Needs](needs.rs) changes pressures; [decision scoring](decide.rs) considers eligibility, known targets and goal weights.
3. [Action](act.rs), [work](work.rs) and [movement](movement.rs) attempt the choice. A plan and its actual outcome are different.
4. [Flush](flush.rs) exposes recorded events to observers for effects such as [feelings](feel.rs), [beliefs](beliefs.rs) and [learning](learn.rs).
   Those updates affect later choices and can change what the person knows and does.
5. The [bridge](../../../hf-godot/README.md) reads current state for the client; the [chronicle](../chronicle/README.md) stores eligible events.

The selected-person [Why lens](../why.rs) is short-lived and not saved. The separate
[debug decision logger](../debuglog.rs) is opt-in and does not reconstruct a complete action history.
Use [decision lens tests](../../tests/why_lens.rs), [plan failure tests](../../tests/failed_plans.rs)
and the [CLI profiler](../../../hf-cli/README.md#measure-before-optimizing) before changing these paths.

## Taking picked food to a store

[Bring](bring.rs) lists possible stores remembered within 45 of home. Tag zero
can mean a bed or an old untyped structure. It is considered uncertain until
the host checks the exact marker and tile. The live map never decides which
of those memories enters [store preference](../../../hf-preference/src/lib.rs).
A saved memory beyond the normal capacity yields no offer. Nothing is
trimmed or rewritten by this check.

Distance, remembered matching food and cooler storage determine the order.
The marker ID breaks a tie. The host checks each in turn for a real finished
store, space, access, recent route failure, flood danger and contention.
The first usable place competes with other goals. The offer takes no lease.

A personal trip holds the order, tile and station. The appended reservation
key `Delivery` binds the order to the original marker and lot, so a second
station lease for the same worker cannot take its place. The worker must
reach the actual walkable tile. A refused handoff leaves the food in hand,
including when a trip from an older save has no delivery key. The person can
propose another trip. Success and failure both end the personal order.
General community hauls keep their existing completion rules.

Older saves load with the original reservation keys. Keep a pre-upgrade
save if a return to an older game build is necessary. That build cannot
read a new delivery key.

Run `cargo test --locked -p hf-sim --test bring_home --test stockpile_arrival`
and `cargo test --locked -p hf-sim --lib systems::bring::tests::`.

## Personal food advice

A remembered bad meal and later hunger can prompt a suggestion. They do
not establish a diagnosis. At the hearth the original speaker needs both
memories and an opportunity to speak. A listener must be awake, old enough,
able to hear, and present. A trusted suggestion can be outweighed by the
listener's own strong positive experience of that food. A declined suggestion
does not change what they eat. The ordinary one-year hearing interval
applies before a fresh telling.

A food memory keeps a sample of source IDs. Its latest contributing event
and time are tracked separately, even after the sample fills. Check the
whole memory at proposal and at the first hearing. An earlier meal can
be consolidated later. A later meal in the same tick as the hardship
cannot be attributed to that hardship. Cite the actual last contribution
even when it falls outside the sample. Older saves retain remembered
tastes. If the contributing events are unknown, a later meal cannot
authenticate that memory for a new suggestion.

The [request](../../../hf-preference/src/advice.rs) contains one person's
facts and the dated claim. A malformed request records no answer. The
[hearth](culture/advice.rs) records a real acceptance or refusal. The
custom roster alone determines the effect on meals. A warning can reduce
the appeal of both carried and remembered food, but it never bans an
otherwise usable meal. A new telling requires evidence back to the original
speaker. Older saved rosters remain readable without inventing that history.

The initial holder count includes the speaker. The people as a whole are
described as avoiding a food only when all living members of listening
age have taken up the new suggestion. Individual records distinguish a
refusal from a missing hearing. These readings never issue a new reply.

## Personal projects

Under the enhanced decision policy, [initiative](../initiative.rs) runs before ordinary
decisions every two daylight hours. A person with the OwnBed ambition can propose a
sleeping place from known supplies, request its missing fittings or put up a carpenter's
bench. A builder who has noticed a shortage can suggest the missing craft at a known
workshop. A craftsperson can pursue MakeFine by making a useful garment. Someone who
sees food spoiling nearby can propose a chest at that spot.

The proposal records its cause in a Chose event. A shared workshop request is open to
volunteers. A personal designation names its owner and waits for the person's next work
decision. The [planner](../work/planner.rs) leases real inputs only when someone starts
work. With learning enabled, the worker visits the stack's last known position and
checks it on arrival. A delivery advances the same order. A finished personal sleeping
place keeps the owner's ID.

The [cleanup pass](hazards.rs) keeps a paused project for up to a day and returns
delivered materials when it expires. The [executor](work.rs) checks the site again at
completion. Shared construction still goes through the [settlement planner](settlement.rs).

Run [the project tests](../../tests/autonomy_projects.rs) from the workspace root with
`cargo test --locked -p hf-sim --test autonomy_projects`.

## Requests, promises and teaching

With `cooperation` enabled, [conversation](act.rs) checks the listener's willingness
on arrival. Hunger, fatigue, thirst, cold, a conflicting promise and an occupied
listener can all prevent a meeting. A refusal discourages another approach for two
hours. The [social decision code](../cooperation.rs) retains eight recent outcomes
per person. `willingness` combines expressed warmth, opinion, urgency, debt and
benefit, subtracts personal cost and competing commitments, then applies conscience.

A successful conversation can transfer an unleased portion of carried food. If
someone hungry asks a willing neighbour who remembers a nearby food plant, the
pair can agree to bring food within two hours. Gathering competes with other work.
At harvest the helper carries one portion and leaves the rest for haulers. Delivery
requires another meeting. Either person can still attend to their own needs.

[Scarce crafts](crafts.rs) and conversations can lead to a one-day teaching promise.
The pair must meet again or the apprentice must [see the work](learn.rs) to learn
the technique. Teaching someone else soon afterwards can establish an apprenticeship
custom when `culture` is enabled. Participants and sympathetic witnesses adopt it.
It spreads at the [hearth](culture.rs), encourages further lessons and fades without
renewal. Actual work still determines [duties](../duties.rs).

Each person can hold one matching promise. A once-per-minute check clears broken
pairs, including departures and community changes. The pair make no advance
reservation. Their destination comes from memory and the meeting is checked again
in person. Inspect the records with `cooperation::explain`. Run the [social
fixtures](../../tests/autonomy_social.rs) with
`cargo test --locked -p hf-sim --test autonomy_social`.

During a later friendly meeting someone who [regretted a quarrel](conscience.rs)
may offer an apology. The listener can decline. An accepted apology can lead
to restitution with a physical portion or a promise to gather food. Each
retained judgement can prompt at most one apology, even if the short history
has rotated. A real refusal, a missed encounter and an interruption have
separate action outcomes.

A recent apprentice who remembers a teacher nearby can introduce another
learner. The teacher must still be present, able and willing to meet, and
in sight of both people. The learner independently weighs the introduction.
Both record contact and each other's location. A lesson needs a separate
agreement. The personal histories record who introduced whom and the craft.

Someone carrying an unreserved record can lend it to a willing visitor who
wants to understand it. The borrower tries the ordinary study rule and hands
the same copy back during that meeting. This keeps ownership unambiguous even
when study fails. Records claimed for a work plan stay with that plan.
