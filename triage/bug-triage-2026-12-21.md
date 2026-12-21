# Bug triage, 2026-12-21

## Summary for the drain

- Checked 111 of 131 candidates against main `3cd915e`: 107 bugs, 4 not bugs. **20 were not checked** (list at the end).
- **No labels were applied**, nothing was commented on or closed. Proposed priorities: 2 high, 87 med, 18 low.
- Everything here comes from reading the source. No tests or repros were run. The three close candidates' commits were confirmed to be on main; the other verdicts were not independently re-checked.
- Close candidates (fixed on main, audit first): #1750, #1755, #1756.
- Partly fixed: #1666, #1697.
- Duplicates: none found among the issues checked.
- Proposed high: #1627, #1660.
- #1706: fix pushed on `fix/a-moved-midden-keeps-its-old-rubbish-out-of-the-haul` (`86864260`), no pull request when checked.
- Two open pull requests for one issue, pick one: #1795 (#1826, #1810), #1819 (#1854, #1847), #1820 (#1855, #1848).
- Pull request states are a snapshot from about 23:00 UTC.

## Already has an open pull request

| Issue | Pull requests |
|---|---|
| #1671 | #1738 |
| #1698 | #1828 |
| #1705 | #1840 |
| #1713 | #1843 |
| #1714 | #1841 |
| #1715 | #1849, #1842 |
| #1734 | #1851 |
| #1736 | #1831 |
| #1741 | #1852, #1824 |
| #1787 | #1799 |
| #1795 | #1826, #1810 |
| #1817 | #1839, #1849 |
| #1818 | #1853 |
| #1819 | #1854, #1847 |
| #1820 | #1855, #1848 |
| #1832 | #1850 |

## Not bugs

- #1697 [OST-1665] Default CLI opening soaks and the client use different birth models: Client-matched opening exists: crates/hf-cli/src/opening_pace.rs:20 (lifepaths=true, soak --wizard-opening; predates the report's scope comment). Legacy --opening keeps the crates/hf-sim/src/setup.rs:136 default false (crates/hf-cli/src/main.rs:1786-1792). Only recording the effective setup in soak output remains, per the issue comment.
- #1821 Why? slice 1: gate developer details and clean the player summary: Presentation slice 1 of #1811 (developer/player split); feature work, not a separate defect report. No open PR found; player UI not audited line by line.
- #1822 Why? slice 2: keep unnoticed percepts out of the player view: Slice 2 of #1811 (hide unnoticed percepts in player view); tracked as feature slice. Borderline: it does describe a player-visible knowledge leak. Status taken from issue; client display code not audited.
- #1823 Why? slice 3: record what each option was based on when it was considered: Slice 3 of #1811: new provenance recording; feature work. No open PR found; not audited in code.

## Bugs by priority

### High

#### #1627 [OST-1603] A cold settler can ignore usable hearths when the nearest hearth is blocked or unlit

- Area: decide/warming. Status: present. Open PR: none. Related: #353, #1680, #1682.
- Duplicate check: #1680/#1682 are other unusable-hearth consumers (heat, crafting), separate code.
- Evidence: crates/hf-sim/src/systems/decide.rs:3323-3337 picks nearest known reachable hearth, then only its south tile (offset 0,1,0), discarding all others if unwalkable; no lit/status check.
- Repro: From source reading, not run. Seed 2851: cold settler, two known lit hearths, wall on the near hearth's south tile -> wanders, ignores the open sides and the far hearth (decide.rs:3326-3337).

#### #1660 [OST-1630] Someone still bleeding inside stops counting as needing tending before the bleeding stops, and dies

- Area: health/tending. Status: present. Open PR: none. Related: #198, #148.
- Duplicate check: #198 / open PR #1506 widen tending only for Activity::Down, which nothing sets; they do not fix this.
- Evidence: body.rs:484 needs_care ignores bleeding and blood; decide.rs:3480 filters patients on it, act.rs:1143 also checks it; health.rs:499 organ wounds don't clot unless stitched; health.rs:625 bled out below 0.3.
- Repro: From source reading; not run. Seed 29, untreated severity 0.60 organ cut: patient drops below 0.35 while still bleeding (expected: stays tendable), dies hours later. body.rs:484, decide.rs:3480, health.rs:499.

### Medium

#### #1604 [OST-1582] Kept goats breed through sealed walls and spawn all kids on the first goat

- Area: livestock breeding. Status: present. Open PR: none. Related: #1605, #1750.
- Duplicate check: #1605 is the wildlife-pass leak; separate fix.
- Evidence: crates/hf-sim/src/livestock.rs:124-165: only herd size and a 5% daily roll; kid spawned at w.agents[h[0]].pos, with no pair/reach check.
- Repro: Two kept goats 35 tiles apart, one walled in; run livestock::step daily -> expect no births; observed (per code) kids on the first goat's tile. crates/hf-sim/src/livestock.rs:124. (From source reading; not run.)

#### #1605 [OST-1583] Kept goats also breed as wild animals, producing unkept kids and filling the wild breeding limit

- Area: animal breeding. Status: present. Open PR: none. Related: #1604, #1750.
- Evidence: crates/hf-sim/src/systems/animals.rs:1242+: counts() and the birth loop include every live agent of the species, kept or not; fit_to_bear (ecology.rs:81) passes any kept beast; births are spawned unkept.
- Repro: Kept-only fed goats, no wild; run daily animal pass ~60 days -> unkept kids appear and kept adults count against the cap of 8. crates/hf-sim/src/systems/animals.rs:1242. (From source reading; not run.)

#### #1606 [OST-1584] Lighting a fire throws people, bodies and goods through a sealed wall to open ground outside

- Area: fire / displacement. Status: present. Open PR: none. Related: #1607.
- Duplicate check: #1805 (fire flight distance) does not cover this.
- Evidence: crates/hf-sim/src/systems/hazards.rs:274 and :569 call work::displace_from; with no open neighbour it falls back to nearest_open (systems/work.rs:2868, :2907), which needs no path; items move too (:2898).
- Repro: Flammable bench in a sealed one-tile cell with person, body and planks; ignite -> all jump outside the wall. crates/hf-sim/src/systems/work.rs:2845. (From source reading; not run.)

#### #1607 [OST-1585] Livestock and wildlife take no fire damage while standing on burning tiles

- Area: fire damage. Status: present. Open PR: none. Related: #1606, #1608, #1609.
- Evidence: crates/hf-sim/src/systems/hazards.rs:553 skips every non-Person agent in the burning-tile loop.
- Repro: Person and goat on a burning tile in a sealed pocket -> person gets burns, goat none. crates/hf-sim/src/systems/hazards.rs:549-570. (From source reading; not run.)

#### #1610 [OST-1588] Off-map barter hands over a unit of goods for next to nothing, but only when the settlements are paired one way round

- Area: off-map trade. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/trade.rs:363-368: back caps the buyer's payment, then give is clamp(1, na), so one unit goes even if it pays for none; roles a/b follow site list order (:331).
- Repro: trade::between_sites where A's want is 2 cheap sheaves and A's spare is leather worth 12 -> 1 leather for 0.2 value; reverse site order -> no trade. crates/hf-sim/src/trade.rs:368. (From source reading; not run.)

#### #1611 [OST-1589] Finishing a sow order turns sand, peat, stone, or ore into ordinary soil

- Area: farming / terrain. Status: present. Open PR: none. Related: #433.
- Duplicate check: #433 (seedless sowing) is a different concern.
- Evidence: crates/hf-sim/src/systems/work.rs:2070-2074: Sow sets the material of any solid tile below to SOIL before crop_for.
- Repro: Complete a Sow order over sand, peat, granite or iron ore -> tile becomes Soil. crates/hf-sim/src/systems/work.rs:2061. (From source reading; not run.)

#### #1613 [OST-1591] Siege rout credits defenders for losses caused by thirst

- Area: siege / rout records. Status: present. Open PR: none. Related: #1599, #1603, #1116.
- Evidence: crates/hf-sim/src/threat.rs:900-903 counts any vanished member as lost; rout (:1532-1556) and DrivenOff (:973) credit beaten()/grudge without cause; view/narrate.rs:1274 says they were hurt.
- Repro: Kill half a camped host by thirst only -> Routed, beaten entry, grudge +1, Chronicle says hurt. crates/hf-sim/src/threat.rs:1532. Comment adds a fever variant for non-host bands. (From source reading; not run.)

#### #1614 [OST-1592] Water from an aquifer strike stops after a few tiles and never reaches the rest of a connected dry tunnel

- Area: aquifer seep. Status: present. Open PR: none. Related: #1615.
- Evidence: crates/hf-sim/src/aquifer.rs:141-160 floods the box then pushes the seep at the cut; flow (:357-395) only moves into a dry neighbour and drops seeps that cannot move.
- Repro: Mine beside wet rock at the head of a 12-tile tunnel; step flow hourly -> only the box floods, the 24-volume seep vanishes. crates/hf-sim/src/aquifer.rs:357. (From source reading; not run.)

#### #1615 [OST-1593] The initial aquifer strike floods sealed chambers through solid rock

- Area: aquifer strike. Status: present. Open PR: none. Related: #1614, #1724.
- Evidence: crates/hf-sim/src/aquifer.rs:141-156 floods every non-solid underground tile in a 7x7x2 box with no connectivity test.
- Repro: Sealed one-tile chamber with two rock tiles between it and the cut; mine into wet rock -> chamber floods. crates/hf-sim/src/aquifer.rs:141. (From source reading; not run.)

#### #1616 [OST-1594] Fishing in a cave pool depletes an isolated surface lake above it

- Area: fish stock. Status: present. Open PR: none. Related: #1612, #1618.
- Evidence: crates/hf-sim/src/fish.rs:18-20 key() is (x/16, y/16); stock/take (:23-43) use it for cave and surface water alike.
- Repro: Fish a cave pool repeatedly -> a surface lake in the same 16x16 column drops too. crates/hf-sim/src/fish.rs:18. Comment: z in the key alone would not fix same-level disconnected ponds. (From source reading; not run.)

#### #1617 [OST-1595] A distant settlement’s palisade makes an unwalled settlement’s siege end with “the wall held”

- Area: siege endings. Status: present. Open PR: none. Related: #1642, #1603, #1613.
- Evidence: crates/hf-sim/src/siege.rs:357-365: lifts() accepts any non-dissolved community with a closed palisade, unrelated to the camp or target.
- Repro: Host camped 3 days by an unwalled settlement, another settlement walled far away -> SiegeLifted 'the wall held'. crates/hf-sim/src/siege.rs:357. (From source reading; not run.)

#### #1618 [OST-1596] An unreachable cliff pond prevents the settlement from ordering fishing at a reachable pond

- Area: fishing orders. Status: present. Open PR: none. Related: #1612, #1616, #1787.
- Evidence: crates/hf-sim/src/fish.rs:104-135 surface_spot_where checks a walkable bank but not nav reach (cave_spot does); systems/settlement.rs:1511 posts no second order while one is open.
- Repro: Near pond on an unramped plateau, far pond reachable -> the one Fish order sits at the cliff pond and is never planned. crates/hf-sim/src/fish.rs:104. (From source reading; not run.)

#### #1619 [OST-1597] The Chronicle blames a fever on hunger in another settlement, and a fall on a fire far away

- Area: Chronicle / arcs. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/arcs.rs:169-208 troubles() pools all communities and any fire; cause() (:212-227) links by trouble kind only, ignoring place and wound cause.
- Repro: Starving people in settlement A, fed person falls sick in B -> 'weak from hunger'; distant fire plus falls -> 'the fire caught people'. crates/hf-sim/src/arcs.rs:212. (From source reading; not run.)

#### #1620 [OST-1598] A neighboring settlement’s carvings can block a village that has never carved anything

- Area: projects/engraving. Status: present. Open PR: none. Related: #1774, #1845.
- Duplicate check: #1774 is the other side of missing attribution (carving on a neighbour's wall); separate fix.
- Evidence: crates/hf-sim/src/systems/projects.rs:255-275 carve() filters engravings only by dist(home)<=45; quota and cooldown ignore community.
- Repro: From source reading, not run. Seed 61218: one own stone house, eligible carver, bare wall, 3 neighbour engravings within 45 -> no Carve project; expected own carvings only to count (projects.rs:262-275).

#### #1622 [OST-1599] An irrigation ditch keeps watering crops after its source stream dries

- Area: water/irrigation. Status: present. Open PR: none. Related: #1676.
- Duplicate check: #1676 (saltwater irrigates) touches watered() but is a different condition.
- Evidence: crates/hf-sim/src/channels.rs:66-72 waters() reads only reached cut tiles; systems/plants.rs:265-270 watered() returns true without checking the source.
- Repro: From source reading, not run. Seed 3252: cut 20-tile ditch from a shallow stream, dry the stream by drought -> field stays watered; expected no irrigation (channels.rs:66).

#### #1623 [OST-1600] A nearby saltwater shore suppresses the freshwater well proposal

- Area: wells. Status: present. Open PR: none. Related: #1676.
- Duplicate check: #1676 is salinity ignored by irrigation, different code.
- Evidence: crates/hf-sim/src/wells.rs:55-86 reachable_water_within() counts any surveyed water, no salinity check; systems/projects.rs:1177-1178 returns early. #1708 (e436be3) added reachability only.
- Repro: From source reading, not run. Seed 4334 dry basin, one reachable Salt body 6 away -> no well proposed for 20 mornings; expected a well (wells.rs:55, projects.rs:1177). Filter in the well planner only; moving/barrel callers use the helpers too.

#### #1625 [OST-1602] Snow accumulates on a roof beneath a finished upper floor and collapses it indoors

- Area: building/roofs. Status: present. Open PR: none. Related: #1635.
- Evidence: crates/hf-sim/src/building.rs:233-258 step_roofs() adds snow to every roof record; roofed() at 136 does not treat a finished floor as cover.
- Repro: From source reading, not run. Seed 48302: low roof (cap 22) under a supported upper floor, snow at -5C -> lower roof collapses ~hour 23 and wounds occupant; expected no snow load (building.rs:247).

#### #1628 [OST-1604] A fully rewarmed settler dies at the first zero-warmth check after going back out with an old frostbite wound

- Area: hazards/cold. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/systems/hazards.rs:1350-1363 kills at warmth<=0 when the oldest Frostbite wound is >=8 h old; no time-frozen clock.
- Repro: From source reading, not run. Seed 3461: get frostbite, rewarm 6 h to 1.0, go back to -13.5C -> dies on the first zero-warmth check; expected a new exposure window (hazards.rs:1359).

#### #1630 [OST-1605] Rain after a roof loss bypasses containers’ food protection

- Area: spoilage/cascade. Status: present. Open PR: none. Related: #1631, #1679.
- Duplicate check: #1631 is ordinary spoilage exposure; #1679 is ruined barrels still preserving.
- Evidence: crates/hf-sim/src/cascade.rs:307-340 rain() adds 1/RAIN_HOURS to all ground perishables on unroofed tiles, no Barrel/Crate/Chest/Vessel check; storage factor only in systems/spoil.rs:66.
- Repro: From source reading, not run. 15C rain, 40 grain in barrel on a tile whose roof was lost -> 30 left at 6 h, same as open food (cascade.rs:335).

#### #1631 [OST-1606] Surface rain speeds food spoilage inside a sheltered cavern and while carried underground

- Area: spoilage. Status: present. Open PR: none. Related: #1630, #1635, #1734.
- Duplicate check: PR #1851 (#1734 heat ramp) edits spoil.rs but does not address rain exposure; possible merge conflict.
- Evidence: crates/hf-sim/src/systems/spoil.rs:23 global rain flag; :57 carried food has no position; :66-71 rain x1.5 unless roofed() (only the tile directly above).
- Repro: From source reading, not run. Seed 3162: meals under a two-level cavern ceiling, or carried underground, in surface rain -> rot 0.600 vs 0.400 dry; expected equal (spoil.rs:70).

#### #1632 [OST-1607] A weathered ruin is recorded as burned and teaches nearby settlers a false fire lesson

- Area: left sites/beliefs/chronicle. Status: present. Open PR: none. Related: #1681.
- Evidence: crates/hf-sim/src/left_sites.rs:230-237 emits EventKind::Burned for weather fall; systems/beliefs.rs:235 teaches fire to witnesses (#1754 narrowed who, not why); view/narrate.rs:1244 says 'burned'.
- Repro: From source reading, not run. Seed 7312: abandoned timber wall decays with no fire -> Chronicle 'burned' and nearby awake fire lean rises (left_sites.rs:230).

#### #1634 [OST-1608] A defensive wolf kill draws divine punishment, but a person killed by a known attacker who bled out does not

- Area: deity. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/deity.rs:209 gates Killing on cause text containing fight/killed/stranger before looking at wound attacker.
- Repro: From source reading, not run. Seed 7312: defensive wolf kill ('killed by') triggers Killing; attacker strike ending 'bled out' does not (deity.rs:208-219).

#### #1635 [OST-1609] Surface rain speeds burnout and stops fire spread in a sealed underground room

- Area: hazards/fire. Status: present. Open PR: none. Related: #1625, #1631, #1606.
- Evidence: crates/hf-sim/src/systems/hazards.rs:453 global raining; :516 sets spread chance 0 and :539 adds 200 burn per step for every fire. cover.rs snow_lies() also has no underground check (issue comment).
- Repro: From source reading, not run. Seed 7: wood wall fire 6 levels down with surface rain -> burns out in 200 ticks and never spreads; dry: 1000 ticks and spreads (hazards.rs:516,539).

#### #1638 [OST-1610] Depth alone doubles miner thirst in mild weather while the heat model treats them as sheltered

- Area: needs/thermal. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/systems/needs.rs:57-61 thirst multiplier uses lapse_c(a.pos.z) with no below-ground exemption; thermal.rs:21 is linear; heat discomfort in hazards.rs excludes below.
- Repro: From source reading, not run. Seed 4242: idle settler 6 levels below datum at valley 22C -> thirst loss 1.00 vs 0.50 at surface (needs.rs:57).

#### #1640 [OST-1611] Burial treats a body reachable by stairs as absent if mourners start on another level

- Area: rites. Status: present. Open PR: none. Related: #1819.
- Duplicate check: Open PRs #1856 and #1810 edit rites.rs but keep the z gate (checked diffs); expect conflicts.
- Evidence: crates/hf-sim/src/systems/rites.rs:96 can_reach requires from.z == body.z as well as nav.reach, so stair-reachable bodies are mourned in absence.
- Repro: From source reading, not run. Seed 4207: body one level down a staircase (15-tile path), mourners above -> no doer, in-absence rite at 6 h, no grave (rites.rs:94-97).

#### #1642 [OST-1612] A palisade counts as closed even where a walkable shallow-water ford lets people in

- Area: settlement/palisade. Status: present. Open PR: none. Related: #1603, #1617.
- Evidence: crates/hf-sim/src/systems/settlement.rs:3159-3178 sealed accepts any surface tile with is_water(), walkable or not; closed = whole && sealed.
- Repro: From source reading, not run. Seed 81001: staged pine ring with a shallow ford on the outline -> palisade can report closed though the ford is walkable (settlement.rs:3174). Issue notes no naturally closed ring was run.

#### #1643 [OST-1613] A denned bear can be picked for a store raid and take food without emerging

- Area: creatures/bears. Status: present. Open PR: none. Related: #1655.
- Evidence: crates/hf-sim/src/creatures.rs:236 dens from autumn day 4; :577 store-raid selection excludes bears only in Winter; incursions() at :424 never checks denned.
- Repro: From source reading, not run. Seed 16: bear by 200 meals dens autumn day 4, selected day 5 -> takes 6 food while still denned (creatures.rs:577).

#### #1644 [OST-1614] A settler walled in behind stone 'sights' the White Hart, and real sightings then stop for ten days

- Area: creature perception. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/creatures.rs:166-188 filters seers by awake, level and distance<=12 only; no sight check before memory and 10-day cooldown.
- Repro: From source reading, not run. Seal the only awake settler in granite 10 tiles from the White Hart (seed 2985), run to the hourly check -> HartSighted, exact-tile memory and cooldown; expected none. crates/hf-sim/src/creatures.rs:166

#### #1645 [OST-1615] A leatherworker finishes the piece after the workbench has burned down

- Area: craft execution. Status: present. Open PR: none. Related: #1668.
- Evidence: crates/hf-sim/src/systems/work.rs re-checks the station only for mending, splitting, cooking and smelting (:680-735, :857-866); no existence check for other Craft orders.
- Repro: From source reading, not run. Active leather order with hide delivered (seed 2851); remove or burn the bench mid-work -> leather is still produced; expected abort. crates/hf-sim/src/systems/work.rs:857

#### #1646 [OST-1616] An artisan in a fey mood picks a walled-off bench over a usable one, and the mood runs out unused

- Area: fey moods / workshop choice. Status: present. Open PR: none. Related: #1835.
- Evidence: crates/hf-sim/src/systems/moods.rs:120-125 takes the first finished station within 45 of home; no reach check, while the planner requires reach (work/planner.rs ~871).
- Repro: From source reading, not run. Sealed bench listed before an open one, artisan takes a fey mood (seed 2984) -> order sits at the sealed bench and FeyLost fires after the mood window; expected the open bench. crates/hf-sim/src/systems/moods.rs:120

#### #1647 [OST-1617] A band's one return to its ancestral graves is recorded while its member sleeps walled in nearby

- Area: chronicle / returning bands. Status: present. Open PR: none. Related: #1713.
- Evidence: crates/hf-sim/src/lore.rs:541-548 needs only a living member on the same level within 10, then spends `remembered`; no sleep, sight or graves check (text at view/narrate.rs ~404).
- Repro: From source reading, not run. Band with ancestral ruin, one member asleep or walled in within 10 tiles, run lore step -> BandRemembered with graves wording, one-shot spent. crates/hf-sim/src/lore.rs:541

#### #1648 [OST-1618] A follower walled in behind stone is counted as present at a faction's observance and gets the experience

- Area: faction observance. Status: present. Open PR: none. Related: #1705.
- Evidence: crates/hf-sim/src/heresy.rs:280-305 counts attendees by level, distance and wakefulness only.
- Repro: From source reading, not run. Faction of three, one follower out of range, the other sealed in granite 8 tiles from the leader at observance noon (seed 2977) -> counted, gets experience, kept+1. crates/hf-sim/src/heresy.rs:280

#### #1649 [OST-1619] An upstairs bedroom gives its sleeper nothing, while a roofless ground room still counts as a fine bedroom

- Area: rooms / bed choice. Status: present. Open PR: none. Related: #492, #152.
- Duplicate check: #492 is the feature umbrella, not a duplicate.
- Evidence: crates/hf-sim/src/houses.rs:1150-1166 room_at matches ground house plan floors only; systems/decide.rs:439-470 room_factor likewise; room_stats has no enclosure check. Upper floors and dug homes get nothing.
- Repro: From source reading, not run. Same furnished 5x4 room upstairs vs ground (seed 61219) -> no room thought upstairs; strip walls and roof on ground -> still a fine bedroom. crates/hf-sim/src/houses.rs:1150

#### #1650 [OST-1620] A sleeper keeps the benefits of a bed after the bed has burned away

- Area: sleep / structure loss. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/systems/act.rs:486-520 only checks that the bed id is not shared; systems/health.rs:466 in_bed trusts Some(bed); needs.rs:87 likewise. No existence check found.
- Repro: From source reading, not run. Injured settler asleep in a bed (seed 2851), ignite it -> bed removed, comfort and healing bonuses continue and Slept(in_bed=true). crates/hf-sim/src/systems/act.rs:486

#### #1651 [OST-1621] A challenger wins the keeping, or uses up the challenge, while fast asleep

- Area: keeper succession. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/keepers.rs:131-143 picks the rival by membership, lean and claim; neither it nor challenge() (:182) checks sleep.
- Repro: From source reading, not run. Seven adults, eligible challenger asleep, run keepers::step at 17:30 day 11 (seed 2981) -> keeper changes or cooldown is spent. crates/hf-sim/src/keepers.rs:131

#### #1652 [OST-1622] Vermin bite a sleeper sealed behind stone and pass over one they could reach

- Area: vermin / night bites. Status: present. Open PR: none. Related: #1755.
- Evidence: crates/hf-sim/src/cascade.rs:443-462 and conditions.rs:691-710 pick the nearest sleeper by level and distance with no path or barrier check.
- Repro: From source reading, not run. Outbreak with a sleeper sealed in stone 3 tiles off and an open one 6 off (seed 3411), run nightly check -> sealed one is bitten. crates/hf-sim/src/cascade.rs:443; Thirst/Beast bites crates/hf-sim/src/conditions.rs:691 (issue comment)

#### #1654 [OST-1624] A lamp sealed behind solid granite lights the gallery on the other side

- Area: underground light. Status: present. Open PR: none. Related: #1666.
- Duplicate check: #1666 is lamp cache staleness, a separate fix.
- Evidence: crates/hf-sim/src/underground.rs:345-356 takes the max over same-level lights by distance only; rebuild_lights (:306) ignores obstruction. PR #1824 changes only the night/moon branch in sight_radius.
- Repro: From source reading, not run. Lit lamp 3 tiles away behind 2 solid granite (seed 2851) -> light 0.333, sight 4, no Dark thought; expected 0 / 3 / Dark. crates/hf-sim/src/underground.rs:345

#### #1655 [OST-1625] A beast eats food stored behind intact granite while an open store stands untouched

- Area: wildlife store raids. Status: present. Open PR: none. Related: #1643, #1755.
- Evidence: crates/hf-sim/src/creatures.rs:455-472 consumes food within 2 of target with no barrier check; :545-590 picks the largest stack as target regardless of reach and skips new draws while one is active.
- Repro: From source reading, not run. Bear at an open 150-meal stack, a sealed 100-meal stack 2 tiles away listed first (seed 16) -> 6 sealed meals eaten; a sealed-only largest store holds the incursion slot. crates/hf-sim/src/creatures.rs:455

#### #1656 [OST-1626] A settler takes it on themselves to finish a job behind rock that they have never seen or been told of

- Area: aims / local knowledge. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/aims.rs:591-608 scans community designations by distance<10 and age; no knowledge or perception gate.
- Repro: From source reading, not run. Industrious settler, partly worked day-old order one level down in sealed rock, sight removed (seed 2851), daily aim step -> takes Finish aim. crates/hf-sim/src/aims.rs:591

#### #1657 [OST-1627] A cave predator prowls the wrong cavern when two caverns lie at the same depth

- Area: cave wildlife. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/systems/animals.rs:88 and :107 use find(\|c\| c.centre.z == me.z), so the first cavern at that depth wins (issue: common in default worlds).
- Repro: From source reading, not run. Default seed 1 with two deep caverns at equal depth, sample rove decisions -> one of crawler/bear never roves; reversing the cavern list swaps which. crates/hf-sim/src/systems/animals.rs:88

#### #1658 [OST-1628] Materials dropped at a building site survive a flood that sweeps away the same materials lying loose

- Area: floods / build sites. Status: present. Open PR: none. Related: #1668.
- Duplicate check: #1668 is the fire counterpart; separate code path.
- Evidence: crates/hf-sim/src/floods.rs:674-686 spate sweep takes only ground item stacks; delivered units are consumed into the designation (systems/work.rs:488-530).
- Repro: From source reading, not run. Unfinished wall with 2 delivered planks plus 2 loose on the tile, spate over head height (seed 3934) -> loose swept, delivered kept and refundable. crates/hf-sim/src/floods.rs:674

#### #1659 [OST-1629] A settler who cannot hear, or is sealed behind stone, takes on belief and fear from a spoken faith reading

- Area: faith / hearing. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/faith.rs:354-385 hearers chosen by community, level, distance and wakefulness; no hearing or wall attenuation.
- Repro: From source reading, not run. Listener at zero hearing or sealed in granite near the reader, feed a DeityRead/Omen event to the faith observer (seed 2851) -> same belief and fear change, doubter still scoffs. crates/hf-sim/src/faith.rs:354

#### #1661 [OST-1631] A parent is relieved that their child recovered before anyone has told them

- Area: aims/knowledge. Status: present. Open PR: none. Related: #127.
- Evidence: aims.rs:232-236 completes CareFor from the child's true body state; formation (aims.rs:516-526) requires a sighting, completion does not.
- Repro: From source reading; not run. Seed 3411, CareFor aim, move recovered child away with no sighting or report: aim still completes on the daily check (expected: stays open). aims.rs:232.

#### #1662 [OST-1632] A raider takes a figure from a keeper three tiles away on the far side of a wall

- Area: threat/raids. Status: present. Open PR: none. Related: #1626, #281.
- Evidence: threat.rs:132-138 held_at allows keeper within HELD_NEAR=2 of the told tile; threat.rs:1243 checks only raider-to-told distance <=1; no keeper reach or line check.
- Repro: From source reading; not run. Told tile in middle, keeper 2 tiles one side, raider 1 the other, wall between: figure is taken (expected: stays held). threat.rs:132, threat.rs:1243.

#### #1663 [OST-1633] An envoy welcomes an empty camp and comes away familiar with people who were not there

- Area: threat/envoys. Status: present. Open PR: none. Related: #37.
- Evidence: threat.rs:1599-1612 envoy within 4 of camp calls welcome and then relate()/on_talk for every listed member, with no distance, level or awake check.
- Repro: From source reading; not run. Seed 5923, listed envoy, all six members 32+ tiles from camp: Welcomed recorded and all gain opinion/familiarity (expected: none). threat.rs:1593-1612.

#### #1664 [OST-1634] A haunting can no longer be laid by an engraving once enough unrelated events have been recorded

- Area: engraving/haunting. Status: present. Open PR: none. Related: #1671, #1845, #1738.
- Duplicate check: #1671 is a different defect in the same chooser; PR #1738 does not fix this one.
- Evidence: engrave.rs:104-119 builds the haunting set but only scans w.culture_log, capped at 200 (culture.rs:28-31); conditions.rs restless() resolves only via a carving of the cause event. Open PR #1738 keeps the log-only scan.
- Repro: From source reading; not run. Seed 7419, restless death, add 200 newer Major records: chooser never offers the death again, haunting cannot be laid by engraving. engrave.rs:119, systems/culture.rs:28.

#### #1667 [OST-1637] A settler takes offence at a funeral rite they neither saw nor heard about

- Area: funeral/knowledge. Status: present. Open PR: none. Related: #1795, #1725.
- Evidence: systems/rites.rs:283-291 gives RiteBroken to every living member with another rite, Burial lean >=0.3 and a tie to the dead; no witness or account check. Open rite PRs #1810/#1826/#1856 do not change this.
- Repro: From source reading; not run. Seed 2971, pending rite; a member asleep 70 tiles away in sealed granite gets RiteBroken on the same tick (expected: only once witnessed or told). systems/rites.rs:283.

#### #1668 [OST-1638] Fire passes over wood already delivered to an unfinished building site

- Area: fire/construction. Status: present. Open PR: none. Related: #1606, #1645, #1658, #1672.
- Evidence: work.rs:~510-528 consumes delivered lots into the requirement; hazards.rs burn_out (357-440) removes only structures and ground stacks, never touches designation requirements.
- Repro: From source reading; not run. Seed 2851, deliver 2 planks to an unfinished timber wall and ignite: order keeps both and completes; cancel refunds them. systems/work.rs:520, systems/hazards.rs:418.

#### #1671 [OST-1641] A carver engraves the exact cause of a death that nobody witnessed or was told about

- Area: engraving/knowledge. Status: present. Open PR: #1738. Related: #1664, #1845, #1774.
- Evidence: engrave.rs:123-141 admits any culture_log event that is about_us, with no memory or account needed. Open PR #1738 drops about_us and requires memory, account or unrest.
- Repro: From source reading; not run. Seed 61220, member's death nobody remembers, carver born later: it is chosen and the carving states the cause. engrave.rs:123-141. Fix in PR #1738.

#### #1674 [OST-1644] A distant or wrecked loom makes another settlement plant flax

- Area: farming/crops. Status: present. Open PR: none. Related: #1583.
- Evidence: systems/plants.rs:285-296 crop_for accepts any Loom within 45 (no community/condition/progress check) and any alive wild fibre plant within 50 regardless of growth.
- Repro: From source reading; not run. Seed 61221, 36 plots: a neighbour's or condition-0 loom still yields 6 flax; one 1%-grown reed yields 0 flax. systems/plants.rs:285.

#### #1675 [OST-1645] Ground relics teleport home even when the settlement hasn’t moved

- Area: relics. Status: present. Open PR: none. Related: #1503.
- Evidence: relics.rs:214-224 hourly (tick%hour==43) moves any ground relic for which Here::holds is false to keeping_place, without checking the home moved; holds = within 45 and no nearer home (settlement.rs:3702-3705). No event.
- Repro: From source reading; not run. Seed 29731, unchanged home: ground relic 50 tiles off, or nearer a neighbour, jumps home at the next hourly check (expected: stays). relics.rs:216.

#### #1676 [OST-1646] Saltwater irrigates crops like freshwater and cancels drought penalties

- Area: crops/water. Status: present. Open PR: none. Related: #1622, #1623.
- Evidence: crates/hf-sim/src/systems/plants.rs:273-278 watered() is channels::waters or grid.water_near with no quality check; crates/hf-sim/src/channels.rs:66-72 same.
- Repro: Crop beside a salt shore or salt-fed ditch -> gets the watered bonus (x1.3) and drought relief (crates/hf-sim/src/systems/plants.rs:209-213), same as fresh water. (From source reading; not run.)

#### #1679 [OST-1649] A ruined barrel still preserves food as well as a sound barrel

- Area: spoilage/storage. Status: present. Open PR: none. Related: #1630, #1631, #1734.
- Duplicate check: #1734 has open PR #1851 touching spoil.rs; possible merge overlap.
- Evidence: crates/hf-sim/src/systems/spoil.rs:28-38 kept set filters only progress>=1.0 and kind, not condition; 0.15 rate at :67-68.
- Repro: Raw meat beside a finished barrel at condition 0 -> spoils as slowly as beside a sound one; expected open-air rate. crates/hf-sim/src/systems/spoil.rs:28. (From source reading; not run.)

#### #1680 [OST-1650] A submerged hearth still heats its room after the game marks it unusable

- Area: hearth/temperature. Status: present. Open PR: none. Related: #1682.
- Evidence: crates/hf-sim/src/systems/hazards/rooms.rs:52-57 takes hearths by s.active and progress only; crates/hf-sim/src/structures.rs:182-193 hearth_status rejects over_head.
- Repro: Enclosed roofed room, lit hearth, water over the hearth tile -> room still 'heated' by it; expected no heat. crates/hf-sim/src/systems/hazards/rooms.rs:52. (From source reading; not run.)

#### #1681 [OST-1651] Fire scorch stays on the ground for years instead of fading after ten days

- Area: fire/scorch. Status: present. Open PR: none. Related: #1632.
- Evidence: crates/hf-sim/src/systems/hazards.rs:359-363 prunes old scorch only when len>4000; crates/hf-sim/src/view/block.rs:264, crates/hf-sim/src/shrines.rs:185 and crates/hf-sim/src/left_sites.rs:279-283 test presence, not age.
- Repro: Burn a shrub, wait a year -> tile still 'scorched by fire'; a shrine broken over old char is recorded 'it burned'. crates/hf-sim/src/systems/hazards.rs:361. (From source reading; not run.)

#### #1682 [OST-1652] Crafters use a hearth that is already ruined or underwater, though cooks refuse the same hearth

- Area: crafting. Status: present. Open PR: none. Related: #1680, #1645.
- Evidence: crates/hf-sim/src/work/planner.rs:187-200 workshop() checks pos, kind and progress only; cooking_hearth at :177-184 uses hearth_status.
- Repro: Craft order (poultice/ale) at a ruined or submerged hearth -> completes; Cook refuses the same hearth. crates/hf-sim/src/work/planner.rs:196. (From source reading; not run.)

#### #1691 [OST-1659] Hunter harvest and scavenger carrion have no shared accounting

- Area: ecology/carrion. Status: present. Open PR: none. Related: #1686, #1692, #1694.
- Duplicate check: Listed as a first slice of epic #1686; not a duplicate of it.
- Evidence: crates/hf-sim/src/systems/work.rs:2643-2678 drops full meat/hide and emits Hunted; crates/hf-sim/src/creatures.rs:96-106 pushes a quantity-less carrion entry from any Died/Hunted event.
- Repro: Hunt a deer, harvest all meat -> a full day of carrion still appears at the spot. crates/hf-sim/src/creatures.rs:100. (From source reading; not run.)

#### #1692 [OST-1660] One deer kill feeds wolves that are nowhere near it

- Area: ecology/predators. Status: present. Open PR: none. Related: #1686, #1755.
- Evidence: crates/hf-sim/src/systems/animals.rs:341-349 inserts FED_KEY and calls ecology::fed for every living wolf on the map.
- Repro: Two wolves kill a deer, third wolf 60 tiles away -> the distant wolf is also fed and rests two days. crates/hf-sim/src/systems/animals.rs:342. (From source reading; not run.)

#### #1695 [OST-1663] Surface grazers ignore approaching animal predators in the flee check

- Area: ecology/animal behaviour. Status: present. Open PR: none. Related: #1690, #1692.
- Evidence: crates/hf-sim/src/systems/animals.rs:134-141 threat filter admits only Species::Person.
- Repro: Deer with a wolf approaching, no people near -> no flee goal; expected a chance to move away. crates/hf-sim/src/systems/animals.rs:137. (From source reading; not run.)

#### #1698 [OST-1666] An underground search party and returning child pass through a sealed breach

- Area: underground/taken. Status: present. Open PR: #1828. Related: #98, #441.
- Evidence: crates/hf-sim/src/taken.rs gather (:212), settle (:322), come_up (:553) and seeking have no sealed-breach check on main. Fix in open PR #1828 (branch hairline/1698-sealed-breach) adds breach_sealed() on all four.
- Repro: Seed 52 deep-gate scenario, wall and seal the breach before the party leaves or while below -> they still cross. crates/hf-sim/src/taken.rs:212. (From source reading; not run.)

#### #1705 [OST-1672] A seasonal observance fully restores a sealed shrine nobody reached

- Area: faith/observances. Status: present. Open PR: #1840. Related: #1648.
- Evidence: crates/hf-sim/src/observances.rs:262-277 sets at_shrine=shrine.is_some() and calls shrines::tended without any attendance check; crates/hf-sim/src/shrines.rs:279-287 sets condition 1.0. Open PR #1840 gates on sight or nav reach of an attendee.
- Repro: Seed 2853, shrine ringed in granite, group 20 tiles off, summer observance -> at_shrine=true, condition 1.0. crates/hf-sim/src/observances.rs:274. (From source reading; not run.)

#### #1706 [OST-1673] Moving a midden makes its old spoiled food eligible for stockpile hauling

- Area: chores/hauling. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/systems/midden.rs:13-15 discarded() matches only the current c.midden; :193 replaces it. A fix is pushed on branch fix/a-moved-midden-keeps-its-old-rubbish-out-of-the-haul (commit 86864260, adds Community.old_middens + test) with no open PR in the snapshot and not on main.
- Repro: Discard spoiled food, then a second discard at a new midden site -> first lot is planned for Haul again. crates/hf-sim/src/systems/midden.rs:14. (From source reading; not run.)

#### #1714 [OST-1679] Community fate counts temporary journeys as population losses

- Area: fate/chronicle. Status: present. Open PR: #1841. Related: none.
- Evidence: crates/hf-sim/src/fate.rs:83-99 counts only living local agents against peak; travellers excluded. Open PR #1841 adds overworld.on_the_road(cid).
- Repro: Seed 3531, 8 members, 5 on a journey, evening fate step -> Major '3 left of 8' failing event. crates/hf-sim/src/fate.rs:88. (From source reading; not run.)

#### #1715 [OST-1680] Regret after a quarrel misreports new wounds or sickness as pre-existing

- Area: conscience. Status: present. Open PR: #1849, #1842. Related: #359.
- Evidence: conscience.rs:53,69 reads only the current condition and writes "all along"; quarrel tick j.at is never compared. Fix 6973eaa is on chore/train-20 (#1849), not on main.
- Repro: From source reading, not run: quarrel, then wound or sicken the other after it, step an in-sight hour -> regret says they were hurt/sick "all along" (crates/hf-sim/src/systems/conscience.rs:13-22,69).

#### #1720 The ledge rescue records a self-climb by sleeping or incapacitated settlers

- Area: rescue. Status: present. Open PR: none. Related: none.
- Evidence: rescue.rs:36-60 selection checks alive/species/leaving/band/held only; climb_down (86-131) moves the agent, sets Idle and records "climbed down"; no sleep, age or limb check.
- Repro: From source reading, not run: sleeping, newborn or limbless person on a one-storey ledge, rescue hour (tick % hour == 900) -> moved down and credited with climbing (crates/hf-sim/src/systems/rescue.rs:62,86).

#### #1724 Water fouling crosses sealed stone floors and misses pools below ground

- Area: water quality. Status: present. Open PR: none. Related: #231, #1676.
- Evidence: water_quality.rs:61-74 fouls every neighbouring column with only a \|dz\|<=1 test, no barrier check; floods.rs:225-228 top_water looks only at the surface tile.
- Repro: From source reading, not run: rotten food sealed in rock one level under a pond -> pond fouls anyway; rotten food beside an underground pool -> no fouling (crates/hf-sim/src/systems/water_quality.rs:61, floods.rs:225).

#### #1731 Executed movement uses the walking pace for small animals, running and heavy loads

- Area: movement. Status: present. Open PR: none. Related: none.
- Evidence: movement.rs:225-233 cost is step_cost or LEVEL_CHANGE_TICKS, doubled if injured; no species, running or load pace. docs/TIME.md:27-36 specifies 3/4/6.
- Repro: From source reading, not run: walk an adult, a hare and a heavy hauler over the same flat 20 tiles -> identical ticks (crates/hf-sim/src/systems/movement.rs:225).

#### #1732 Old animal wounds count as fresh damage indefinitely

- Area: health/combat (animals). Status: present. Open PR: none. Related: #1689, #1818.
- Evidence: health.rs:476 skips non-persons, so animal wounds never heal; combat.rs:14-24 sums all wounds and 148-158 adds half the open severity on the part to later blows.
- Repro: From source reading, not run: wound a deer, run health for a long time -> severity and bleeding unchanged and still counted in the next fight (crates/hf-sim/src/systems/health.rs:476, combat.rs:148).

#### #1734 Summer heat waves do not accelerate food spoilage

- Area: food spoilage. Status: present. Open PR: #1851. Related: #1631, #1630.
- Duplicate check: PR #1851 is a draft for the drain.
- Evidence: spoil.rs:75-78 applies only temp<2.0 -> 0.3x; no multiplier above that.
- Repro: From source reading, not run: same raw meat at 12C and 36C for 48h -> same rot (crates/hf-sim/src/systems/spoil.rs:76).

#### #1736 Automatic gear selection ignores material and condition

- Area: arms. Status: present. Open PR: #1831. Related: #273.
- Duplicate check: PR #1831 is a draft for the drain.
- Evidence: arms.rs:120 ranks candidates by quality then lowest id only; material and wear ignored.
- Repro: From source reading, not run: fine oak spear and iron spear on one tile, raise the threat -> oak taken (crates/hf-sim/src/systems/arms.rs:107-121).

#### #1741 Surface sight range ignores fog and daylight until the night clock flips

- Area: perception. Status: present. Open PR: #1852, #1824. Related: none.
- Duplicate check: Draft #1852 covers weather/dusk; draft #1824 covers only the underground-lamp slice.
- Evidence: perceive.rs:399-409 uses light_at (1.0 on open surface) plus Calendar::is_night; weather.daylight/sky is never read.
- Repro: From source reading, not run: compare sight_radius at noon in fog vs clear, and at 21:59 vs 22:00 -> no weather effect, abrupt halving at 22:00 (crates/hf-sim/src/systems/perceive.rs:399).

#### #1750 Unfed goats keep the livestock starvation exemption after their settlement dissolves

- Area: livestock. Status: fixed. Open PR: none. Related: #1604, #1605, #1608.
- Evidence: Commit 4befea9 (train 14, d6b55b7, D224): livestock.rs:19-31 releases the goat (kept=None, fed=now) when its community is missing or dissolved, so ecology.rs:86-89 starvation applies again.
- Repro: From source reading, not run: kept goat, dissolve its community, no browse -> on its next graze turn it goes wild and can starve (crates/hf-sim/src/livestock.rs:19). Close candidate; issue comment reconfirming on d0360a9f (Train 12) predates the fix.

#### #1755 Predators return to the map for prey they cannot reach

- Area: ecology. Status: fixed. Open PR: none. Related: none.
- Evidence: Commit b50b177 (train 14, d6b55b7, D226): ecology.rs:319-325 gates wolf/fox arrival on reachable_game() (ecology.rs:174-185), which counts only deer etc. in walkable components touching the edge.
- Repro: From source reading, not run: 12 deer sealed behind granite, run daily ecology -> no wolves or foxes arrive (crates/hf-sim/src/ecology.rs:174,324). Close candidate. Residual by reading: the arrival tile is not matched to the same edge component as the prey.

#### #1756 Foster assignment prefers unreachable or incapacitated kin over an available carer

- Area: fostering. Status: fixed. Open PR: none. Related: none.
- Evidence: Commit 7845a1a (train 14, d6b55b7, D225): fostering.rs:68-77 filters carers to !needs_care() and nav.reach(child, carer) before ranking kin.
- Repro: From source reading, not run: orphan with a sealed or bedridden grandparent and a healthy neighbour -> neighbour chosen (crates/hf-sim/src/fostering.rs:68). Close candidate. An already-recorded living foster is not reassigned (fostering.rs:30-40).

#### #1774 A settlement can carve its own history into another living settlement’s house

- Area: engraving. Status: present. Open PR: none. Related: #1620, #1671.
- Duplicate check: #1620 is the quota side; fixing it would not fix wall choice.
- Evidence: engrave.rs:192-224 wall_to_carve flattens house_sites of all communities and takes the nearest; no owner filter. Callers settlement.rs:1647 and projects.rs:272 pass only home.
- Repro: From source reading, not run: two settlements within 40 tiles, proposer has no eligible wall or neighbour wall is nearer -> engraving posted on the neighbour house (crates/hf-sim/src/engrave.rs:192).

#### #1783 A completed first house starts cellar digging without a storage need

- Area: settlement planner. Status: present. Open PR: none. Related: none.
- Evidence: settlement.rs:1218 starts cellar stairs on house_complete && people>=6; food count only sizes the room after opening (1239-1248).
- Repro: From source reading, not run: complete house, 6 people, no food, ample stockpiles, one planner pass -> DigStairs posted (crates/hf-sim/src/systems/settlement.rs:1218).

#### #1787 Goat taming selects unreachable targets and blocks other settlements from taming

- Area: livestock. Status: present. Open PR: #1799. Related: #1605.
- Duplicate check: PR #1799 is open but was left out of trains 19 (per 28022f8).
- Evidence: livestock.rs:63-72 gates on any open Tame order from any settlement and picks the nearest wild goat by distance/id with no nav reach check.
- Repro: From source reading, not run: nearest goat sealed in granite, farther one reachable -> the only order targets the sealed goat; two settlements -> only one gets an order (crates/hf-sim/src/livestock.rs:63).

#### #1795 Funeral weather ignores storms, roof cover, and the kind of rite

- Area: funeral rites / weather. Status: present. Open PR: #1826, #1810. Related: #1140.
- Duplicate check: PR 1826 (open) and 1810 (draft) carry the same commit 53d3b9c; only one is needed.
- Evidence: crates/hf-sim/src/systems/rites.rs outcome(): wet = Rain\|Snow only (~l.323), no rite kind or cover input; marred reason is always 'the rain put out the fire' when wet.
- Repro: Source reading, not run. Die with mourner awake, sky Storm vs Rain, or roofed Bury in Snow, at a tick with roll in 0.06..0.12 -> storm pyre unpenalized; roofed/Bury rites marred as 'rain put out the fire' (systems/rites.rs outcome, ~l.302-350). Existing suite: tests/rite_outcomes.rs.

#### #1817 A settler can confront a raider only someone else has seen

- Area: decide / threat knowledge. Status: present. Open PR: #1839, #1849. Related: #1811, #1719, #1757, #1823.
- Duplicate check: Fix 1839 is included in Train 20 (#1849).
- Evidence: crates/hf-sim/src/systems/decide.rs:1805-1815 consider_bands picks any live raider within 14 tiles on the level and offers Confront at its true x.pos, with no sight or belief test.
- Repro: Source reading, not run. Sighted camped band, raider within 14 tiles behind a wall, resident without sight/belief of it -> Confront offered at exact tile (systems/decide.rs:1807-1815).

#### #1818 Settlers can hunt a dangerous beast using an unseen wound record and its live location

- Area: decide / animal knowledge. Status: present. Open PR: #1853. Related: #1811, #1732, #1823.
- Evidence: crates/hf-sim/src/systems/decide.rs ~l.3999-4029 iterates w.creatures.wounds_by and offers Avenge at the beast's live b.pos; only distance, level and nav.reach are checked.
- Repro: Source reading, not run. Beast with 2 recorded wounds within 50 tiles behind a wall, willing adult who never saw or heard of it -> Avenge offered at its live tile (decide.rs ~l.3999).

#### #1819 Mourners can choose the exact grave site before learning where it is

- Area: decide / grave knowledge. Status: present. Open PR: #1854, #1847. Related: #1811, #1667, #559, #1823.
- Duplicate check: Two competing open PRs for this one issue: 1854 and draft 1847 (drain train).
- Evidence: crates/hf-sim/src/systems/decide.rs:3888-3903 joins a.bereaved to global w.graves and offers VisitGrave(g.pos) without any knowledge of the site.
- Repro: Source reading, not run. Bereaved adult who knows of the death only; put the grave out of sight -> VisitGrave offered at exact tile (systems/decide.rs:3897).

#### #1820 Settlers can set out to sweep new dirt in rooms they have not seen

- Area: decide / chores. Status: present. Open PR: #1855, #1848. Related: #279, #1811.
- Duplicate check: Two competing open PRs: 1855 and draft 1848 (drain train).
- Evidence: crates/hf-sim/src/systems/decide.rs:4196-4216 sums w.floor_dirt over each house plan within 30 tiles of the heart, with no sight test.
- Repro: Source reading, not run. Orderly adult, own-community house within 30 tiles but behind a wall; raise floor dirt over SWEEP_ABOVE -> Sweep chore offered (systems/decide.rs:4196-4216).

#### #1832 Thin-place death echoes credit blind or walled-off settlers as eyewitnesses

- Area: thin place / perception. Status: present. Open PR: #1850. Related: #1834, #1722.
- Evidence: crates/hf-sim/src/thin.rs:550-568 echo() filters awake, same level, <=12 tiles and recent credit, then takes the first; no can_see or sight capacity check.
- Repro: Source reading, not run. Unwitnessed valley death, awake settler sealed in rock within 12 tiles of the stone, force the echo -> they get EchoSeen/SawDeath and the echo is spent (thin.rs:550-568).

#### #1834 Classic arrival discovers lost companions or bodies through solid walls

- Area: arrival discovery / perception. Status: present. Open PR: none. Related: #1832.
- Evidence: crates/hf-sim/src/opening.rs:227-235 reunite(): when meta.crossing is None (Classic) the finder test is dist <= reach only; can_see is applied only for Missing Seven.
- Repro: Source reading, not run. Classic setup, lost companion 4 tiles from a founder inside a granite box, run to tick%20==1 -> Discovered and joined (opening.rs:219-240).

#### #1835 Memorial crafting moods know unwitnessed deaths but omit witnessed spouse deaths

- Area: moods / knowledge. Status: present. Open PR: none. Related: #1646, #1671.
- Evidence: crates/hf-sim/src/systems/moods.rs l.84-112 builds kin from a.children/partner/mother/father (not a.former) and reads Died rows from the global culture_log; world_state.rs:684 unpair() clears partner.
- Repro: Source reading, not run. (a) Spouse dies witnessed, call the mood cause choice -> no memorial cause. (b) Child dies unseen -> exact cause used (systems/moods.rs l.84-112).

#### #1837 A killing whose only kin are travelling starts no feud ever, and the dead accuse their own killer

- Area: feuds / justice. Status: present. Open PR: none. Related: #1767, #404.
- Duplicate check: PR 1841 is about journeys in fate weighing, not feuds.
- Evidence: crates/hf-sim/src/justice.rs:500-507 kin_left looks only in w.agents (not overworld.away) and the accuser falls back to victim; feuds.rs:359-365 eldest filter_maps through living(), so no travelling heir.
- Repro: Source reading, not run. Victim's only kin away on a journey, killed in anger -> no feud, victim accuses own killer (justice.rs:500-530). Head dies with side away -> dead head until return (feuds.rs:347-368).

#### #1845 Most carvable events carry no memory of themselves, and four weighted kinds never reach the culture log (#1738 follow-up)

- Area: engraving / culture log. Status: present. Open PR: none. Related: #1671, #1664, #1774, #1620.
- Duplicate check: Follow-up to open PR 1738 (not a fix for this issue).
- Evidence: crates/hf-sim/src/engrave.rs:38-53 weights the kinds; choose() (l.110-145) reads only culture_log; systems/culture.rs:13-26 logs Major only; about_us (l.127,140) still admits participants on main, so participant-less Burned/Flooded/treasure Raided and Notable kinds are uncarvable now; the rest become so if PR 1738 merges.
- Repro: Source reading, not run. Log a Major Flooded with members and a builder -> engrave::choose returns None; Arrived/GaveRing/TookUpArms/HearthTale never enter culture_log (systems/culture.rs:13-26).

### Low

#### #1608 [OST-1586] Kept animals ignore extreme cold, so shelter provides no thermal protection

- Area: cold exposure. Status: present. Open PR: none. Related: #1607, #1609, #353.
- Evidence: crates/hf-sim/src/systems/hazards.rs:1229 and :1243: cold_step processes Species::Person only.
- Repro: Kept goat outdoors at -40 C through hourly cold_step -> warmth stays 1.0, no wounds. crates/hf-sim/src/systems/hazards.rs:1223. (From source reading; not run.)

#### #1609 [OST-1587] Kept animals and wildlife get no early escape from rising floods

- Area: flood escape. Status: present. Open PR: none. Related: #1607, #1608.
- Evidence: crates/hf-sim/src/systems/hazards.rs:1087: flee_step skips non-Person agents; drown_step (:984) reacts only once submerged.
- Repro: Person and goat two tiles from a rising flood -> person flees, goat stays until under water. crates/hf-sim/src/systems/hazards.rs:1081. (From source reading; not run.)

#### #1612 [OST-1590] A queued fishing order can produce a catch after its water disappears

- Area: fishing. Status: present. Open PR: none. Related: #1616, #1618.
- Evidence: crates/hf-sim/src/systems/settlement.rs:66-106 stale sweep has no Fish water check; work/planner.rs:685 checks only the bank; fish::caught (fish.rs:141) never checks water before ice roll or catch.
- Repro: Post a Fish order on flood water, drain it, run the order -> RawMeat from dry ground. crates/hf-sim/src/fish.rs:141. (From source reading; not run.)

#### #1624 [OST-1601] Immature hazel retains harvestable nuts out of season while mature hazel sheds them

- Area: plants. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/plants.rs:725-753: new() sets fruit=growth; gain and fall both gated on growth>=0.6. systems/act.rs:355 harvest checks fruit>0.3 only.
- Repro: From source reading, not run. Autumn-only hazel at growth 0.4-0.5, step winter days -> fruit stays; expected it falls (plants.rs:748).

#### #1653 [OST-1623] A settler who cannot see is credited with spotting the crows, and the band's one warning is used up

- Area: omen perception. Status: present. Open PR: none. Related: none.
- Evidence: crates/hf-sim/src/omens.rs:57-70 seer filter has no sight check, then pushes to faith.foretold.
- Repro: From source reading, not run. Approaching band, first eligible devout watcher has both eyes lost (seed 2983), daytime omen check -> they are credited and the one warning is spent. crates/hf-sim/src/omens.rs:57

#### #1665 [OST-1635] A cave slime that has just fled a light keeps going back into it

- Area: wildlife/movement. Status: present. Open PR: none. Related: #1654, #1670.
- Evidence: systems/animals.rs slime(): flees only when fire_near(current tile) (~1509); forage_near, shore and nest destinations (~1516-1555) are not checked for firelight.
- Repro: From source reading; not run. Central hearth in slime cavern, 7-day run seeds 3-10: slime flees, then returns into the light repeatedly (expected: picks dark destinations). systems/animals.rs:1507.

#### #1666 [OST-1636] An underground lamp goes on lighting, or stays dark, for nearly an hour after it is removed or placed

- Area: underground/light. Status: partly. Open PR: none. Related: #1654.
- Duplicate check: Audit: the placement half in normal play is covered by fuel.rs light_loaded/feed.
- Evidence: fuel.rs now calls rebuild_lights on lamp/hearth/smelter lighting and fuel expiry (fuel.rs:33,157,199,237,257), so normal lighting/burn-out is immediate. Removal by tantrum (strain.rs:1166), fire (hazards.rs:413), collapse (underground.rs:164) and deconstruction (building.rs:452) does not rebuild; stale until the hour (underground.rs:366). The issue's staged direct placement still lags.
- Repro: From source reading; not run. Destroy a lit underground lamp one tick after the hour (e.g. burn or smash it): w.lights keeps it until the next hour. underground.rs:366, systems/strain.rs:1166.

#### #1669 [OST-1639] Legends describes a colony's living neighbours from the nearest ruin

- Area: legends/realm. Status: present. Open PR: none. Related: none.
- Evidence: realm/sites.rs:820-833 nearest_people ignores alive(); view/legends.rs:640-644 uses it for 'The region lies among the ...'. deep.rs:243 also calls it.
- Repro: From source reading; not run. Default region, seed 1, 1000 realm years: Legends names the Moohoox (nearest site, a ruin) though only Stei live nearby. view/legends.rs:641, realm/sites.rs:820.

#### #1670 [OST-1640] A cave crawler walks straight across hearth light on its way between two dark places

- Area: wildlife/pathing. Status: present. Open PR: none. Related: #1665, #1654.
- Evidence: systems/animals.rs:92-126 checks firelight only at the destination; world_state.rs path_agent_to plans with no light cost. Same code for BlindCaveBear.
- Repro: From source reading; not run. Two dark endpoints with a central hearth between: crawler walks across the lit tiles (expected: dark detour). systems/animals.rs:104, world_state.rs:508.

#### #1672 [OST-1642] Flammable cargo stays pristine on a settler trapped on a burning tile

- Area: fire/cargo. Status: present. Open PR: none. Related: #1606, #1668, #1607.
- Evidence: systems/hazards.rs:418-422 burns only ItemPlace::Ground stacks; the person-in-fire block (~552-570) wounds and displaces without touching carried items.
- Repro: From source reading; not run. Seed 2851, settler holding logs/hide/cloth trapped on a burning tile: ground planks burn, carried stacks stay pristine. systems/hazards.rs:418, :556.

#### #1673 [OST-1643] Sealed cave chambers suppress each other’s mushroom regrowth

- Area: cave ecology. Status: present. Open PR: none. Related: none.
- Evidence: cave_life.rs:31-39 crowding counts patches on the same z within 6 by distance, ignoring rock between.
- Repro: From source reading; not run. Seed 27120, two chambers split by granite, 7 patches across the wall within 6: lone patch never spreads over 200 days. cave_life.rs:33.

#### #1694 [OST-1662] Natural wildlife deaths skip carrion creation

- Area: ecology/carrion. Status: present. Open PR: none. Related: #1686, #1691.
- Evidence: crates/hf-sim/src/systems/animals.rs:1298-1311 skips the Died event for 'old age'; crates/hf-sim/src/creatures.rs:96-106 makes carrion only from events.
- Repro: Animal dies of old age -> no carrion; a starved one leaves carrion. crates/hf-sim/src/systems/animals.rs:1300. (From source reading; not run.)

#### #1696 [OST-1664] Several wildlife births can exceed the species cap in one update

- Area: ecology/breeding. Status: present. Open PR: none. Related: #1605, #1687.
- Evidence: crates/hf-sim/src/systems/animals.rs:1271 n counted once per species; :1285 'n < cap' ignores births already queued.
- Repro: Cap = count+1 with several eligible parents and favourable rolls -> more than one birth in a pass. crates/hf-sim/src/systems/animals.rs:1285. (From source reading; not run.)

#### #1713 [OST-1678] The first eligible rival from a site can monopolize every returning band

- Area: nemesis/rivals. Status: present. Open PR: #1843. Related: #1715.
- Evidence: crates/hf-sim/src/nemesis.rs:136-143 uses position(), first eligible in storage order. Open PR #1843 rotates by return_turn.
- Repro: Seed 4407, two eligible rivals of one site, repeated band returns -> only the first stored ever returns. crates/hf-sim/src/nemesis.rs:136. (From source reading; not run.)

#### #1726 Damaged chairs and stools give identical comfort to sound furniture

- Area: furniture/comfort. Status: present. Open PR: none. Related: #1679, #282.
- Evidence: needs.rs:14-42 seat_hours filters on progress>=1.0 and kind only; houses.rs:1241-1268 free_seats likewise; condition is never read.
- Repro: From source reading, not run: sit on a chair with condition 0.2 and on one with 1.0 -> same comfort gain and seat ranking (crates/hf-sim/src/systems/needs.rs:14, houses.rs:1241).

#### #1786 Grain growth ignores shade that already affects nearby wild plants

- Area: farming. Status: present. Open PR: none. Related: #1622, #1676.
- Evidence: plants.rs:45-72 crop_fit uses ground, material, water, weeds, season; the shade pass at plants.rs:87 excludes crops (!is_crop). No roof or cover input.
- Repro: From source reading, not run: grain in the open vs beside a mature tree (or under a roof) for 2 days -> same growth (crates/hf-sim/src/systems/plants.rs:45,87).

#### #1836 Firewood only a walled-in settler knows of still counts as the reserve, so no split and no fuel plan

- Area: fuel / settlement planning. Status: present. Open PR: none. Related: #1794.
- Evidence: crates/hf-sim/src/systems/fuel.rs firewood_to_hand: reachable_from(home or any member; settlement.rs:227) and 'any member knows it' are tested independently; work/planner.rs find_known_item needs both in one agent.
- Repro: Source reading, not run. Two members, dark lamp, logs; one stick known only to a walled-in member, reachable by the other -> no split and no fuel plan (systems/fuel.rs firewood_to_hand).

#### #1844 A blocked walk-out can retry for nearly two days before recording that no exit is reachable

- Area: departure / walk-out. Status: present. Open PR: none. Related: #1112, #1799, #87.
- Duplicate check: The seed-7 trace was on PR 1799's branch, not main.
- Evidence: crates/hf-sim/src/systems/society.rs:330-360 only increments stuck_leaving on failed retries when idle and not tending a need; no record until STUCK_LEAVER_CHECKS (l.204, TICKS_PER_DAY/200).
- Repro: Source reading, not run. cargo test --locked -p hf-sim --test qa_1026 the_arrival_is_a_shock_that_fades_and_the_calm_shake_it_faster (seed 7, was seen on PR 1799 head): leaver with no reachable edge stays off the roll, silent, ~1.96 days (society.rs:330-360).

## Not checked

The check on these was stopped before it produced results.

- #49 [OST-132] Six of Fenaethi's party died of thirst on one tile 38 hours after setting out; their small children walked off
- #87 [OST-172] Ulounor was out of every community for about 90 days on seed 5 with no walk-out, exile or split line
- #96 [OST-501] Late runs repeat the same prayer, grave visit and hearth tale by the hundred, and camps collapse at one hour
- #103 [OST-434] The partner left behind by an exile pairs again the very next morning
- #112 [OST-508] Seed 5's camp collapses from exhaustion by the half-dozen at 18:00-21:00 on days of fighting, with no flood
- #161 [OST-449] Someone who watched the ice take a neighbour still fishes that same ice the next morning
- #168 [OST-607] Midwinter ice a whole season thick drowns fishers as readily as ice one night old
- #171 [OST-455] A death told truly as "drowned" warns nobody, while the same death retold as "taken" makes the place feared
- #179 [OST-200] Two thirds of colonists sit at top mood, so nobody looks unhappy, even after a death or in hunger
- #261 [OST-211] Grief for a friend weighs the same as a good meal and is gone from mood in a day and a quarter
- #308 [OST-829] An exiled partner is still loved in full three hundred days on, and gossip about them counts as having met them
- #313 [OST-227] People grieve a death the instant it happens anywhere, sleepers see deaths through walls, the away never do
- #355 [OST-240] Six people died of thirst in one night while their colony's mood read 0.98: thirst and cold never reach mood
- #362 [OST-416] Nobody hungry ever asks a friend for food, even one who owes them a good turn
- #932 [OST-1564] The first view of a 500-person crowd freezes for 18 to 41 seconds while its colour variants are made
- #1445 [OST-1574] A settler switches a community wall order to a stone stock that nobody has ever seen
- #1446 [OST-1575] When a build order's material is switched, the work already done, its cooldowns and its failure record are lost
- #1599 [OST-1579] Winter siege hosts from fed towns arrive without rations and stay while starving
- #1602 [OST-1580] Cave crocodiles ignore their attack cooldown and can strike through solid rock
- #1603 [OST-1581] An unwelcome siege host can drain defenders’ stored water as an ordinary drink
