# Life paths in Ostrog

Start a new world and keep **Life paths** checked on the last page. The setting applies to both opening scenarios. **Enhanced decisions** is independent. Turn it on to see personal projects and cooperative initiatives alongside the new progression rules. Select a person to inspect their trade, training, exceptional potential and family status. The watcher has no power to assign a job or class.

## Work first

A worked example is a mason who starts growing food when the settlement is short. Successful masonry earns experience. If that person sows at least three times and sowing becomes a leading activity, they can take up Mason / Sower. Their earlier masonry experience remains in the save. Should they go back to masonry alone, they resume that path's level.

Each of the 55 trades corresponds to actions, recipes or structures in the simulation. The catalog includes 55 single trades and 1,485 unordered pairs. Every job has a persistent key, matching activities, a difficulty derived from its trades, and its own experience. A new level costs twice the previous one. The pairs share the underlying work and resources. This count measures possible career combinations. It does not measure unique activities, handcrafted quest lines or jobs guaranteed to occur in a colony.

- The recipe determines the skill used for production, practice and quality. A brewer, vintner or apothecary practises Cooking. A stonecutter or thatch maker practises Construction. These trades keep their existing keys and XP. Their recorded work now counts toward the corrected skill for future specialization checks.
- A person adopts their top one or two trades with at least three completions in their last 32 credits. Skill breaks frequency ties, followed by stable trade order. Only a successful work outcome or contribution earns credit. A successful conversation counts at most once per day. Six short deliveries equal one credit, based on their combined practice time. Personal foraging builds skill. Only supplies for another person or the store count toward a gathering career.
- People keep lifetime practice by trade. A job gives a bounded preference and productivity advantage in its own work. Fractional work carries over. Collecting, socializing and transporting also contribute to progression where no timed production step exists.
- The save stores only the paths each person has worked. Class and branch indexes and trade IDs are append-only. Old saves and simulation setups that omit the flag retain their existing rules. The new game wizard defaults the flag on.

## Exceptional classes

The two inherited traits must reach 244 and 224 respectively on a 0–255 scale. The first threshold is an aptitude. People must also reach skill level 4 and finish eight contributions in the focus. Of 10,000 random genomes in the reproducible test, 437 qualified on attributes alone. That is an estimate of **potential**. A small colony can go generations without anyone taking a class.

| Class | Aptitude and second trait | Focus | First branch | Second branch |
|---|---|---|---|---|
| Runewright | Craft, drive | Construction | Glyph architect through crafting | Deep warder through mining |
| Geomancer | Craft, hardiness | Mining | Stone shaper through construction | Vein reader through foraging |
| Artificer | Craft, curiosity | Crafting | Automatist through construction | Alchemist through cooking |
| Lifebinder | Hearth, calm | Cooking | Green healer through foraging | Biochemist through crafting |
| Verdant sage | Field, drive | Farming | Grove keeper through animals | Seed engineer through crafting |
| Beast whisperer | Field, calm | Animals | Pack envoy through social work | Beast tender through farming |
| Wayfinder | Field, curiosity | Foraging | Surveyor through mining | Trail warden through animals |
| Flux runner | Hearth, hardiness | Hauling | Rig engineer through construction | Relay officer through social work |
| Psion | Social, sociability | Social | Empath through cooking | Mindweaver through crafting |

The inhabitant takes one class and can learn one branch after six class credits, five completed contributions in the second discipline and level 3 in that skill. Practice before specialization counts. The most practised eligible discipline wins. Job, class and branch ranks are independent. These paths affect choice, work speed and how much a nearby child can learn by watching. Distinct supernatural actions, new technologies and separate story lines for each branch remain future design work.

## Families

Existing relationships, food, desire for children, fertility windows, compatibility, birth spacing and local crowding still govern conception. A pair can have one pending pregnancy at a time. With no existing sex attribute, either partner can carry. The better-rested partner is chosen, with a stable ID tie break. The world records the parents, due date, litter size and incubation state.

| Population | Development |
|---|---|
| Humans | Base gestation of three quarters of a game year, 15 days at normal speed |
| Grisk | Earlier maturity and litters of one to three |
| Screelings | Two to four eggs. Incubation begins one third of the way to hatching. The other parent can take over a laid clutch if the carrier dies. |
| Other authored and generated peoples | Duration scales with the carrier's maturity, from 40% to twice the human baseline. Litter range, compatibility and childhood thresholds follow species data. |

The timing multiplier and choice of carrier are provisional design assumptions. The carrier tires more as pregnancy progresses. Delivery is checked hourly and waits if the carrier is away. Losing a pregnancy carrier before delivery ends the pregnancy unless a laid clutch survives. A surviving carrier can deliver after losing a partner. Babies inherit through the existing genealogy and culture systems.

Awake parents and foster parents in reach can trade a little rest for infant comfort and relationship growth. Bands and clans can share care with nearby community members. Tired adults stop. After infancy, a child can pick up skills by seeing someone at work. [First watch](FIRST-WATCH.md) explains inherited variation, how a child chooses whom to watch and where the sheet records lessons. Children have no career, class or job XP. The model still shares much of the existing movement and needs logic across ages. Full dependency, nursing, nest objects, medical complications and individually authored birth rituals remain open.

## Atlas and graphics

The atlas uses the realm's real grid of regions. Scroll to zoom around the pointer, drag with the right or middle button to pan, and click a habitable region to move the gold pin. Hover to inspect climate and nearby water. **Fit world** restores the full extent. The overlay and the actual settlement validator use the same habitability function. Square survey cells at high zoom preserve the region boundaries used in generation. The local preview draws the generated ground, tree crowns and portal location.

The regular client draws original jointed figures with inherited palettes, a swaddled infant pose and different silhouettes for the body plans. A transition in the carried item kind or material triggers a 0.42 second lift. A person already loaded when the camera arrives keeps their cargo at chest height. Work poses use the activity's icon where one exists. Eating and drinking use representative props. A transfer between identical stacks can be visually indistinguishable. Time compression can skip a short pickup.

The art pass includes grass, trees, standard timber and masonry walls, a well, crates and several common items. Animals, many structures, specialty material icons and other scenery still use existing sheets. The optional experimental batch renderer is separate. High population rendering performance and long-run balance still need profiling.

## Early colony sample

Two days of autonomous work in each of three openings (seeds 7, 42 and 105) produced only five distinct jobs under the initial scoring. Fourteen of the 30 original people became Porter / Gatherers. After grouping deliveries and separating eating from supplying others, 21 people took up 12 distinct jobs. Six were still exploring trades and three had no career record. Two became Porter / Gatherers. Gathering still featured in 17 of the 21 jobs held. These are early survival conditions in three small worlds, with both history settings at zero and enhanced decisions enabled. Longer campaigns are needed to measure whether the most common jobs persist and whether advanced production actually supports a broad range of careers.

## Reproduce the checks

Run from the repository root with the Rust toolchain, generated assets and the matching Godot extension installed. Use a temporary user data directory for client checks.

```sh
cargo test -p hf-sim --test vocations --test setup --test missing_seven --test autonomy_replay --test autonomy_routes --test autonomy_traditions
cargo run -p hf-sim --example job_catalog > jobs.csv
cargo run -p hf-sim --example job_observations
cargo run --release -p hf-sim --example career_census -- 7 30 ordinary
cargo test -p hf-sim --example career_census
export XDG_DATA_HOME="$(mktemp -d)"
tools/godot --headless --path godot -s "$PWD/tools/gd_test.gd"
tools/godot --headless --path godot -s "$PWD/tools/tests/lifepaths.gd" -- --stage=demo --seed=7 --steps=0
```

The catalog test feeds each activity sequence directly into the career model. The family tests advance the clock to check due dates, death, caregiver exhaustion and clutches. The client checks cover the native interface, projection, rejected sites, character pooling and read-only rendering. None of these establish how often a particular career will emerge during an unassisted campaign.

### Following a change of trade

The census emits one setup row, one row per known person each day and a final digest. Compare the same stable ID across days. Changes give the tick and job code, including the first job. Subtract successive cumulative trade credits to see what they did. XP is indexed separately by job code. A missing career has no recorded credits. Away, dead, absent and child rows keep cohort exits visible.

Hourly samples count adult hours with at least one open order for a trade after community, owner, reservation, failure and cooldown checks. An omitted trade in a sampled map had no such posting. A null map means no sample. Personal gathering, sight, travel, supplies and willingness are outside this measure. Hours without a credit require consecutive local adult samples and can include unfinished work.

Replace `ordinary` with `silent` for a digest control. Append a day number to round-trip the save after that day. Compare `control` with `shortage` separately. Both receive 24 meals at the start of day three and only the latter loses loose founding meals.
