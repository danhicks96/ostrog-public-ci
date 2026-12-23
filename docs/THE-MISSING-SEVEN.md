# The Missing Seven

Ten people step through a portal. Three reach the stone together. What happened to the other seven?

**The three are the protagonists.** They decide when they can afford to leave camp, when to believe a report, and when they have to turn back. The observer can follow any of them. There is no rescue order, quest waypoint, guaranteed reunion or required ending.

## What to watch

Start a new game and choose **The Missing Seven** on the first page. Keep the usual world and party settings or choose another seed. Enhanced decisions are optional. **Classic arrival** keeps the earlier rules for the same party, including chance reunions and searches following rumors.

In Details (**B**), the mission line counts distinct companions for whom at least one founder has an account. Press **M** to open or close a snapshot of the three accounts. Read the person, day of observation and source together. If someone heard the news later, the day of the conversation can differ from the day of the encounter. Open the record again to see newer news. Inspect a person and open **Why?** to follow decisions. The observer cannot send anyone to a presumed location.

Someone seen alive on the first day might be dead by the third. The account records what the founder learned about the crossing. It makes no promise of safety. A search walk counts a chosen stretch of travel and may be interrupted. A rumor can prompt a search but cannot answer the question by itself. Seven answers spread across three people can precede the day anyone knows all seven.

## What makes the opening work

A compelling first scene could be one person leaving camp with a lead, another keeping food coming, and the third finding a companion while gathering wood. The searcher might lose half a day following old information before someone can tell them what happened. This is a possibility to look for in ordinary play. No one has been assigned those roles.

- **Identity survives the opening.** The party is made by the existing world generator. The chosen three and the seven are linked by stable IDs, including after rerolls and reunions. Nothing in this mode rolls a fate or moves a person to improve the story.
- **A shared concern produces separate decisions.** Each founder weighs the ordinary options. The search can offer nearby visible, reachable ground without a rumor. It favors less explored directions. Earlier attempts, place memories, household ties before the crossing, present needs, curiosity, warmth, caution and a lead's age and source affect the offer. Repeated trips compete less strongly as the day goes on.
- **The seven continue to live.** Ordinary encounters, searching in sight of someone and the existing portal echo can produce evidence. An answer can pass in conversation. A founder outside that chain can go on searching. Closing the last gap in a person's account stops new search offers for that person. The territory continues.
- **Save and replay.** The premise belongs to world setup. Old setups, command paths that omit the premise and existing saves retain classic behavior. The personal records and recent search attempts are saved. The journal is a read-only view. The simulation has a fuller record than any one person.

## Limits of this build

This is the first scenario built around a shared personal goal. The other selectable opening preserves the original game. A second authored story would need a different question and evidence.

The current answer is a witnessed encounter alive or evidence of death. It does not reconstruct an entire journey, explain why the portal separated them or make every death's cause knowable. The first account is retained. Newer or contradictory testimony, deliberate lies, letters, physical clues, and inherited searches are future work. The search direction uses a small set of visible bearings and a daily effort limit. These are initial design choices to test, especially in steep terrain. Only the three initiate these special searches. Others can still discover people and share news. The record currently uses the Legends browser and refreshes when opened.

## The next tests for a finished game

| Question | Smallest experiment | Failure to watch for |
|---|---|---|
| Can a viewer recognize a relationship without opening a panel? | Follow a found sibling and an unfamiliar companion from first contact to the next shared meal. Compare body language, feed and later behavior. | Identical generic reunion text is the only consequence. |
| Can the same clue support two reasonable decisions? | Let two people see a dropped personal object. Vary only prior familiarity with the owner. Trace recognition, mistaken ownership and who hears about it. | An item reveals its owner's current position or fate. |
| Does preparing for winter change the search? | Combine the eight-tile store experiment in [the enhancement roadmap](EMERGENCE-ENHANCEMENTS.md) with a credible sighting. Compare someone with a promise to finish the roof and someone without it. | A quest silently cancels a promise or waiting always wins. |
| Can the experience outlive a founder? | A founder dies with the last account. Compare a conversation before death with an unwitnessed departure. Let another inhabitant decide whether to continue. | Everyone inherits private knowledge or the mystery resets. |
| Can a second scenario use the same systems? | Start from an occupied, weather-damaged settlement with conflicting accounts of an old failure. Trace one resident's choice to repair, relocate or do nothing. | The scenario prescribes a winner or invents an event after the fact. |

The second scenario above is a design experiment only. Keep the common simulation responsible for history, relationships, senses, work, navigation and consequences. A scenario should supply starting conditions and reasons to care. Record unusual outcomes alongside ordinary, uneventful and unsuccessful worlds. The aim is that a returning observer can recognize someone, understand one consequential choice and still have an honest question about what happens next.

## Reproduce the checks

Run from the repository root with the Rust toolchain and Godot 4.6.3 bridge installed.

```sh
cargo test -p hf-sim --test missing_seven --test missing --test setup
cargo run -p hf-sim --example missing_seven -- 2
tools/godot --headless --path godot -s "$PWD/tools/tests/missing_seven.gd" -- --stage=demo --seed=7 --steps=0
```

The comparison runs seeds 7, 11 and 19 with classic and scenario openings under baseline and experimental policies. It uses zero history years to isolate the opening. Each slash-separated column follows the three founders in arrival order. The discovery total is a diagnostic count across the whole world and can differ from what the founders know. A higher count alone is not an improvement.
