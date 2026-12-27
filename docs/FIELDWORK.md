# What changed a decision?

Start a world with **Enhanced decisions (experimental)** on the Review screen. This now selects [version 5](TRADITIONS.md). The measurements below describe version 4. The standard policy remains the default. A loaded world keeps its own version. The map trace can also be enabled for older worlds. Some associations and choices only exist under newer policies.

## Read the lines

1. Press **F10** or open **Settings → Perception lines**. Let time advance a few seconds. Trace collection starts at this point. Discovery view hides the overlay. Press **V** to switch views.
2. Click a creature to isolate its sampled contacts, or clear the selection to see the current level. Press **F11** to move between channels. Pause with **Space** to examine a crowded scene.
3. Select a person and wait for their next decision. Open **Why?** for the offers, rejections, competing scores, and reasons. A cue can weigh against a choice that still wins. Inspect both sides of a close choice.
4. Press **F10** again to discard the overlay history. Loading a world starts an empty contact history. These samples never enter the save, decision inputs or world digest.

| Colour | What a line or ring marks |
| --- | --- |
| Blue | A sighting along a clear sight line, at the light level of that look |
| Green | Food, a meal, fruit, another creature or a strong smell within reach |
| Amber | Nearby activity or a heard event at its original location. Walls reduce how far workshop sounds and cries carry |
| Pink | Water underfoot, or the experience of sleeping on a bed or hard ground |
| Orange | A nearby person or predator, or carrion, considered by an animal's own rules |
| Violet | The location of the leading personal cue for a selected option, where that location is known |
| White | The destination of the current path on this level |
| Mint | Food tasted at the moment of eating |

A contact connects two sampled points. Light, sound and smell have different propagation rules. The drawing does not simulate wind, echoes or an exact path through space. A ring can indicate contact on the observer's tile. The same object can be both seen and smelled. An empty direction may have no recorded contact. The map does not fill empty space with hypothetical rays.

The view retains the nearest contact per sense and direction from a look for at most two game minutes. It retains up to six recent sounds and bodily contacts for five minutes. A recall line connects the selected person to an older association. Shared stockpile information is excluded from the local sight sample. Animals have species-specific behaviour and routes. Only the contacts those rules expose are labelled. Vegetation can be sensed. Plants have no decision record. Unfound survivors and denning animals are excluded as observers.

The displayed recall delta is the net change to the experience term after limits. The cue name identifies the strongest contribution in the same direction as that net change. The inspector only reports a ranking reversal if subtracting the deltas puts the visible runner-up strictly ahead of the winner. This calculation holds all other scores fixed. It cannot establish how the world would evolve after that decision.

## Hearing the same cry

A cry supplies location, timing and intensity. It cannot identify a patient. Interest comes from current warmth and curiosity, moderated by caution and fear. Distress can change these dispositions. Concern can draw a listener to check on someone. A listener whose interest comes mainly from curiosity can instead approach to observe. Someone with little interest gives the cry no investigation offer. Safety, duties and ordinary competition between goals still apply.

On arrival, a curious witness can linger for up to three game minutes only while an unrelated distressed person is visible within two tiles. The witness reconsiders when that person leaves, when their own reaction changes, or when family, a close relationship or a healer duty calls for a fresh choice. There is no guaranteed rescue or pleasure in suffering. No clinical label selects a behaviour. Ordinary tending still needs an eligible patient and caregiver.

### What is hand-tuned

The [appraisal function](../crates/hf-sim/src/experience.rs) uses the following coefficients. The simulation does not fit them to outcomes.

```text
concern    = 0.63 × warmth
curiosity  = 0.55 × expressed curiosity × (1 − warmth)
interest   = concern + curiosity − 0.22 × caution − 0.30 × fear
```

Warmth here means social warmth. Stress, fatigue, mood and pain can alter [expressed dispositions](../crates/hf-sim/src/mind/dispositions.rs). Interest at or below 0.08 produces no investigation offer from the cry. Above that point, curiosity outweighing concern makes the approach observational. Audibility and elapsed time scale the offer. A sound can still influence other actions even if the listener chooses to leave it alone.

A person's history can operate at several stages. A current sound competes with familiar ground, previous setbacks, commitments and other needs. Personal associations can tip the ranking. Seeing the actual person can then change whether a witness stays. The code has no learned model of what a particular voice means, and hearing a cry gives no identification of its source.

### Controlled observations

The hearing experiment generates 12 adult listeners on each of 30 seeds. It isolates them one at a time on a flat meadow at the same clock time, with physical needs satisfied. It clones each listener for every trial. In the familiar setting, the perception system first samples 49 positions around the listener. Only the resulting trail is transferred. The probe checks that no other experience field changed. The strong fear condition adds a feeling of strength 0.9. There is no named patient or imposed action. Each column below counts the first chosen purpose.

| Setting | Check for need | Observe | Wander | Rest |
| --- | ---: | ---: | ---: | ---: |
| Unfamiliar, quiet | 0 | 0 | 335 | 25 |
| Unfamiliar, cry four tiles away | 75 | 0 | 269 | 16 |
| Unfamiliar, cry twelve tiles away | 0 | 0 | 335 | 25 |
| Familiar, quiet | 0 | 0 | 263 | 97 |
| Familiar, cry four tiles away | 172 | 23 | 106 | 59 |
| Familiar, same cry with fear | 22 | 0 | 143 | 195 |

Relative to a nearby cry on familiar ground, changing only the trail changed 163 of 360 choices. Adding 0.20 to interpersonal warmth changed 73 choices, adding 0.20 to curiosity changed 50 and adding 0.20 to caution changed 40. Each trait was capped at 1.0. These comparisons use the same individuals, so the counts can overlap.

On seed 1, listener 5 chose to wander in silence and on hearing a nearby cry on unfamiliar ground. With the same cry on familiar ground the listener chose to observe. Adding fear changed the choice to rest. Raising warmth alone changed the choice to checking whether help was needed. Raising caution alone led to wandering. The sample measures choices to approach. The arrival tests separately exercise real walking, a missing person, a distressed stranger, a moving subject, kin, duty and the time limit. No detached observation was recorded in the three ordinary five-day settlements below. Its natural frequency remains uncertain.

## What the three settlements showed

Each comparison starts both policies from the same small map and 12 founders. Each runs 144,000 ticks. Journal counts cover all recorded attempts. Completed work attempts can include a supply trip. They are not counts of finished buildings.

| Outcome over seeds 7, 11 and 19 | v3 | v4 |
| --- | ---: | ---: |
| Busy work target | 2,207 | 0 |
| Failed work plan | 371 | 23 |
| Missing work target | 19 | 38 |
| Completed work attempt | 2,331 | 2,179 |
| Missed conversation | 258 | 195 |
| Completed conversation attempt | 166 | 172 |
| Quick return to the first destination in three consecutive walks | 3 | 1 |

The new policy checks station leases, materials and hauling options before committing. A leased first stack no longer hides a second stack. A moving animal can disappear from view. A remembered location expires and cannot substitute for contact with an animal. The change removes the 312 planning failures on one taming order on seed 11. More missing work targets and fewer completions warrant further inspection. No personal death was recorded in the six five-day runs. In version 4 all three settlements sent a caravan away, so fewer people were present locally at the end on two maps. One miner on seed 7 failed four times on order 688. The remaining quick return on seed 19 was person 9 walking from (8,34) to (4,37) and back on level 2 between ticks 47,342 and 47,461. Returning to a place can be reasonable. Repeated returns without fresh evidence deserve scrutiny.

Ordinary scouting scores stable candidate locations using recent visits and available energy. A person's trail holds up to 48 patches, with six hours of influence. A new clock tick alone cannot reroll the candidate set. Discretionary choices within 15% of the best score can shift after repeated successful activity of the same kind nearby. The temperature setting bounds that preference. The adjustment cannot override critical needs, urgent work or an active preference to resume. Conversations can start in passing only after the ordinary checks for visibility, availability and consent.

### One change in one decision

On seed 7, from the identical state at tick 76,840, the second run suppressed the preference for variety for one tick. Only Halila's active target changed. She chose thatch in the original and planks in the alternate. Both branches immediately resumed the same rules. By tick 115,200 all nine founders present in both branches differed in location or activity. Both settlements formed the same building custom at different times. One recorded a stoneworking lesson between agents 3 and 2. The other recorded carpentry between 5 and 4. This demonstrates a consequential choice and some convergence. It does not demonstrate that every later difference was a direct social consequence.

## What still looks scripted

Thirty unassisted settlements ran for one game year each, using small maps, 12 founders, ordinary life speed and seeds 1 through 30. That covers 17,280,000 world steps. The final local populations ranged from 11 to 20. These counts include arrivals and departures. Across all runs the observer recorded 19 births, seven deaths, 9 to 52 lessons per settlement and 6 to 64 quarrels. No daily cohesion reading fell below 0.4, so these runs give little evidence about splitting or recovery under severe strain.

The settlements ended with 14 distinct combinations of active customs. In 29 of 30 there was a custom of gathering at dusk. In 27 the surviving custom began at tick 22,200. Seed 26 had no such custom at the end. Apprenticeship also persisted in 29 worlds.

The [hearth routine](../crates/hf-sim/src/systems/culture.rs) can create the custom on the first qualifying tale and renew it thereafter. Timing is strongly synchronized even when different people and stories are involved. Version 4 retains this rule for replay. The comparison report counts the number of worlds sharing an outcome and the most frequent formation tick, with one vote per world. See the [follow-up on returning participants](TRADITIONS.md).

These runs cannot show whether detachment, concern or culture would be believable to a player. Treat version 4 as an opt-in experiment.

## Reproduce

Run from the repository root with the [build environment](AUTONOMY.md#validation-and-handoff).

```sh
cargo build --locked -p hf-sim --example autonomy --example autonomy_hearing --example autonomy_journal --example autonomy_generations --example autonomy_fork
bin=target/debug/examples
export HF_SIM_THREADS=1
out=$(mktemp -d)
"$bin/autonomy_hearing" > "$out/hearing.csv"
python3 tools/autonomy.py --bin "$bin/autonomy" --control v3 --policy v4 --seeds 7,11,19 --ticks 144000 > "$out/pairs.jsonl"
for seed in 7 11 19; do
    "$bin/autonomy_journal" "$seed" 144000 9 "$out/old-$seed.sqlite" v3
    "$bin/autonomy_journal" "$seed" 144000 9 "$out/new-$seed.sqlite" v4
done
python3 tools/colony_audit.py "$out"/*.sqlite > "$out/audit.jsonl"
"$bin/autonomy_fork" 7 144000 v4 > "$out/one-choice.txt"
"$bin/autonomy_generations" natural 20 "$(seq -s, 1 30)" v4 > "$out/year.jsonl"
cargo test --locked -p hf-sim --test autonomy_choices --test autonomy_routes --test autonomy_social --test autonomy_intent --test autonomy_replay
XDG_DATA_HOME=$(mktemp -d) tools/godot --headless --path godot -s "$PWD/tools/tests/perception_lines.gd" -- --stage=demo --seed=7 --steps=0
```

The audit groups failures by person, exact target, tile and reason. It marks an A → B → A sequence only when all three consecutive attempts have the same travel purpose and occur within one game hour. It also checks journal integrity and reports strict ranking reversals for the traced person among the options retained in the journal.
