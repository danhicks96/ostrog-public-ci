# Open bug triage

Covered 52 of 142 issues in scope. Status was checked by reading code on origin/main; nothing was built or run. No comments posted and nothing closed.

## Duplicates (0)


## Already fixed on main (audit and close) (4)

- #1756 (med) Foster assignment prefers unreachable or incapacitated kin over an available carer: FIXED on main by 7845a1a (train 14): carer must be reachable and not need care
- #1755 (low) Predators return to the map for prey they cannot reach: FIXED on main by b50b177 (train 14): wolf/fox gate counts only edge-reachable game
- #397 (low) [OST-859] On a second monitor the game is never focused while you watch, so "away" is measured from your last click: Idle-input catch-up trigger on main and tested; only physical second-monitor check left
- #355 (high) [OST-240] Six people died of thirst in one night while their colony's mood read 0.98: thirst and cold never reach mood: All four slices landed; seeds 1-4 mood census still unmeasured

## Partly fixed (6)

- #491 (low) [OST-315] A house of six gets one table and two stools, whoever lives there: Seats code landed (#1002); census 35% vs 80% acceptance, needs maintainer rule call
- #313 (med) [OST-227] People grieve a death the instant it happens anywhere, sleepers see deaths through walls, the away never do: SawDeath still hits sleepers/through walls; grief still global and instant
- #309 (low) [OST-226] A tantrum breaks whatever is nearest, never the things of the one resented: Aimed tantrum landed; <=25% no-break target unmet (45/97)
- #308 (high) [OST-829] An exiled partner is still loved in full three hundred days on, and gossip about them counts as having met them: Fade for exiles landed (#1515); familiarity fade, hearsay-only ties, day-600 census remain
- #261 (med) [OST-211] Grief for a friend weighs the same as a good meal and is gone from mood in a day and a quarter: Heavier grief landed (#818); 0.25 carry and break-rate guard outstanding
- #179 (high) [OST-200] Two thirds of colonists sit at top mood, so nobody looks unhappy, even after a death or in hunger: Mood formula slices landed; tuning (#248) and census remain

## Fix in an open PR (7)

- #1832 (low) Thin-place death echoes credit blind or walled-off settlers as eyewitnesses: Thin-place echo witness chosen without sight check (PR #1850)
- #1820 (low) Settlers can set out to sweep new dirt in rooms they have not seen: Personal sweep uses live dirt on unseen tiles (PR #1848)
- #1819 (low) Mourners can choose the exact grave site before learning where it is: VisitGrave reads global graves without knowing the location (two open PRs: #1854 and #1847)
- #1818 (med) Settlers can hunt a dangerous beast using an unseen wound record and its live location: Avenge offered from global wounds_by and live beast position (PR #1853)
- #1817 (med) A settler can confront a raider only someone else has seen: Confront targets nearby unseen raider's live tile (PR #1839)
- #1795 (med) Funeral weather ignores storms, roof cover, and the kind of rite: Funeral weather check ignores storm, cover and rite kind (PR #1810; #1826 duplicate PR)
- #1787 (med) Goat taming selects unreachable targets and blocks other settlements from taming: Tame order picks unreachable goat and one order anywhere blocks all settlements (PR #1799)

## Could not verify (1)

- #265 (high) [OST-379] Food gifts now happen, but nobody has checked they reach someone who is starving: GiveFood on main; matched opportunity/transfer census still missing

## Not a bug report (no bug label added by this triage) (7)

- #1823 (low) Why? slice 3: record what each option was based on when it was considered: Planned work slice: record provenance per Why? option (feature, not a defect claim)
- #1822 (med) Why? slice 2: keep unnoticed percepts out of the player view: Planned work slice: hide unnoticed percepts from player Why? view
- #1821 (med) Why? slice 1: gate developer details and clean the player summary: Planned work slice: developer switch for Why? details
- #491 (low) [OST-315] A house of six gets one table and two stools, whoever lives there: Seats code landed (#1002); census 35% vs 80% acceptance, needs maintainer rule call
- #397 (low) [OST-859] On a second monitor the game is never focused while you watch, so "away" is measured from your last click: Idle-input catch-up trigger on main and tested; only physical second-monitor check left
- #309 (low) [OST-226] A tantrum breaks whatever is nearest, never the things of the one resented: Aimed tantrum landed; <=25% no-break target unmet (45/97)
- #265 (high) [OST-379] Food gifts now happen, but nobody has checked they reach someone who is starving: GiveFood on main; matched opportunity/transfer census still missing

## Still open, by priority

### pri:high (1)

#362

### pri:med (9)

#1834 #1783 #1657 #1655 #1649 #1643 #1642 #1640 #1638

### pri:low (21)

#1845 #1844 #1837 #1836 #1835 #1786 #1774 #1659 #1658 #1656 #1654 #1653 #1652 #1651 #1650 #1648 #1647 #1646 #1645 #1644 #1635

## Not yet triaged

#1750 #1741 #1736 #1734 #1732 #1731 #1726 #1724 #1720 #1715 #1714 #1713 #1706 #1705 #1698 #1697 #1696 #1695 #1694 #1692 #1691 #1682 #1681 #1680 #1679 #1676 #1675 #1674 #1673 #1672 #1671 #1670 #1669 #1668 #1667 #1666 #1665 #1664 #1663 #1662 #1661 #1660 #1634 #1632 #1631 #1630 #1628 #1627 #1625 #1624 #1623 #1622 #1620 #1619 #1618 #1617 #1616 #1615 #1614 #1613 #1612 #1611 #1610 #1609 #1608 #1607 #1606 #1605 #1604 #1603 #1602 #1599 #1452 #1451 #1446 #1445 #1091 #985 #984 #932 #737 #563 #523 #504 #171 #168 #161 #159 #154 #149

## Repro notes

### #1845 Most carvable events carry no memory of themselves, and four weighted kinds never reach the culture log (#1738 follow-up)
pri:low | status: open | dup: none | related: #1738, #1774, #1620, #1664, #1671

Setup: Born/fight/flood/fire lived by members -> culture observe -> engrave::choose never counts them as remembered; Arrived/GaveRing/TookUpArms/HearthTale never enter the log.
Fault: engrave.rs:38-53, 127-141; systems/culture.rs:13-27 (Major only). On main the participant kinds are still carvable via about_us (engrave.rs:127); open PR #1738 removes that and covers only Paired/Discovered. Verified gate/weights/log filter; did not re-trace every raise site in the table.
Test: staged arm per kind, choose() is Some.

### #1844 A blocked walk-out can retry for nearly two days before recording that no exit is reachable
pri:low | status: open | dup: none | related: #1112, #1799

Setup: walk-out break with no route to any edge -> watch events. Observed: off the roll, no Left/blocked record for ~2 days (stuck_leaving only counts idle, failed-path checks).
Fault: systems/strain.rs:895-899; systems/society.rs:331-357 (STUCK_LEAVER_CHECKS at :204).
Note: this is the qa_1026 failure that keeps PR #1799 out of the trains.

### #1837 A killing whose only kin are travelling starts no feud ever, and the dead accuse their own killer
pri:low | status: open | dup: none | related: #1767

Setup: victim's only kin moved to overworld.away, victim killed in anger. Observed: feuds=0, accused=(victim,killer); expected: feud held by the travelling child, no corpse accuser.
Fault: justice.rs:500-506 (kin_left checks w.agents only), accuser pick :515ff; second half feuds.rs:359-364 (eldest uses living()).

### #1836 Firewood only a walled-in settler knows of still counts as the reserve, so no split and no fuel plan
pri:low | status: open | dup: none | related: #1794, #433

Setup: dark lamp; only stick known solely to a walled-in member -> settlement::step. Observed: 0 splits, no fuel plan; expected: one split.
Fault: systems/fuel.rs:55-76 firewood_to_hand vs work/planner.rs find_known_item. Fix: one per-member know+reach test.

### #1835 Memorial crafting moods know unwitnessed deaths but omit witnessed spouse deaths
pri:low | status: open | dup: none | related: none

Setup: artisan's partner dies in sight (unpair clears partner) -> mood choice. Observed: no remembrance; an unseen child's death does give exact cause.
Fault: systems/moods.rs:84-111 (kin chain uses a.partner, causes read from culture_log); world_state.rs unpair (~684-706) moves them to `former`.

### #1834 Classic arrival discovers lost companions or bodies through solid walls
pri:med | status: open | dup: none | related: #1832

Setup: Classic start, lost companion sealed in granite 4 tiles off -> reunite. Observed: discovered and joined; expected: needs sight.
Fault: opening.rs:219-239 (can_see only in the Some(crossing) arm; None arm is distance only; .next() takes first in storage order).
Test: wall / doorway / clear arms.

### #1832 Thin-place death echoes credit blind or walled-off settlers as eyewitnesses
pri:low | status: in-flight | dup: none | related: #1834, #1722

Setup: seer within 12 of the stone but sealed or zero sight -> thin::echo. Observed: credited, cooldown spent, nearer sighted person loses it.
Fault (still on main): thin.rs:550-571. Open PR #1850.

### #1823 Why? slice 3: record what each option was based on when it was considered
pri:low | status: open | dup: none | related: #1811, #1821, #1822, #437

Slice 3 of #1811. No provenance field found in why.rs on main. Depends on the player/developer split (#1821).

is_bug: no (planned work slice of #1811, no separate defect claim).

### #1822 Why? slice 2: keep unnoticed percepts out of the player view
pri:med | status: open | dup: none | related: #1811, #1821, #176

Slice 2 of #1811, depends on #1821. Gap is real on main: godot/scripts/rules.gd format_why prints 'there, not noticed' percepts with salience to everyone.

is_bug: no (planned work slice of #1811, no separate defect claim).

### #1821 Why? slice 1: gate developer details and clean the player summary
pri:med | status: open | dup: none | related: #1811, #437, #451, #452

Slice 1 of #1811. On main godot/scripts/rules.gd:582ff format_why always prints scores, terms and tick numbers; no developer switch found.

is_bug: no (planned work slice of #1811, no separate defect claim).

### #1820 Settlers can set out to sweep new dirt in rooms they have not seen
pri:low | status: in-flight | dup: none | related: #1811, #279

Setup: room in range but hidden, raise only its dirt -> deliberate. Observed: Sweep offered.
Fault (still on main): systems/decide.rs:4196-4217. Open PR #1848 (Part of #1820).

### #1819 Mourners can choose the exact grave site before learning where it is
pri:low | status: in-flight | dup: none | related: #1667, #559, #1811

Setup: bereaved, grave dug out of sight and never reported -> deliberate. Observed: VisitGrave at exact tile.
Fault (still on main): systems/decide.rs:3890-3902. Two competing open PRs, #1854 and #1847: pick one.

### #1818 Settlers can hunt a dangerous beast using an unseen wound record and its live location
pri:med | status: in-flight | dup: none | related: #1817, #1732, #1811

Setup: beast with 2 wounds on others, never seen by the adult, within 50 -> deliberate. Observed: Goal::Avenge at live tile.
Fault (still on main): systems/decide.rs:4001-4028. Open PR #1853.

### #1817 A settler can confront a raider only someone else has seen
pri:med | status: in-flight | dup: none | related: #1818, #1719, #1757, #1811

Setup: camped sighted band, raider within 14 behind a wall, resident never saw it -> deliberate. Observed: Confront at true position.
Fault (still on main): systems/decide.rs:1806-1815 (known_band_member at :1840 is the pattern). Open PR #1839.

### #1795 Funeral weather ignores storms, roof cover, and the kind of rite
pri:med | status: in-flight | dup: none | related: #1140, #1667

Setup: same death/tick: Burn in Storm vs Rain; Bury under roof in Snow. Observed: storm not penalised; sheltered rites marred 'rain put out the fire'.
Fault (still on main): systems/rites.rs:302-346. Open PR #1810 (#1826 overlaps); trains held both for the maintainer.

### #1787 Goat taming selects unreachable targets and blocks other settlements from taming
pri:med | status: in-flight | dup: none | related: #1678, #1409, #1844

Setup: nearer goat sealed, farther reachable; or two settlements each with a goat -> livestock::plan. Observed: stuck order on sealed goat; only first settlement gets one.
Fault (still on main): livestock.rs:60-76. PR #1799 is open but held out of trains: fails qa_1026 (see #1844), waiting on maintainer.

### #1786 Grain growth ignores shade that already affects nearby wild plants
pri:low | status: open | dup: none | related: #1676

Setup: grain beside mature tree vs open, 2 days -> equal growth (wild shrub ~60%).
Fault: systems/plants.rs:51-72 crop_fit has no shade/cover term; shade pass at :87 excludes crops. Needs a tuning choice for the factor.

### #1783 A completed first house starts cellar digging without a storage need
pri:med | status: open | dup: none | related: #133

Setup: complete first house, >=6 people, no food -> settlement planner. Observed: DigStairs ordered; expected: only with a storage/shelter need.
Fault: systems/settlement.rs:1217-1238 (gate is house_complete && people >= 6; food only sizes the room at :1241-1246).

### #1774 A settlement can carve its own history into another living settlement’s house
pri:low | status: open | dup: none | related: #1620, #1845

Setup: own settlement lacks a roofed wall (or neighbour's is nearer) -> propose engraving. Observed: project on neighbour's house.
Fault: engrave.rs:192-226 (flat_map over all communities, no owner filter). Test: both arms; keep abandoned-ruin behaviour separate.

### #1756 Foster assignment prefers unreachable or incapacitated kin over an available carer
pri:med | status: fixed | dup: none | related: none

Original: orphan placed with sealed or bedridden grandmother.
Fixed: fostering.rs:63-77 filters !needs_care() and nav.reach (commit 7845a1a, tests in tests/fostering.rs). Candidate to close.

### #1755 Predators return to the map for prey they cannot reach
pri:low | status: fixed | dup: none | related: #1712

Original: predators arrive for sealed-off deer.
Fixed: ecology.rs:314-325 uses reachable_game() (:174-185) for Wolf/Fox (commit b50b177, tests in tests/ecology.rs). Candidate to close.

### #1659 A settler who cannot hear takes on belief and fear from a spoken faith reading
pri:low | status: open | dup: none | related: none
Awake community member within HEARD_WITHIN (15) of a reader, deaf or sealed in granite -> gets the same belief and Joy/Fear as a listener, and can be the scoffer. Expected: none.
`faith.rs:354 hear_signs`: hearer filter is level/distance/awake only. Test: deaf and sealed arms beside an open control; keep omens out of scope.

### #1658 Delivered materials at a building site survive a flood that takes loose ones
pri:low | status: open | dup: none | related: none
Unfinished wall with 2 delivered planks plus 2 loose planks on one tile; over-head spate -> loose are carried off, delivered count and quality stay.
`floods.rs:649 spate` sweeps only `ItemPlace::Ground` stacks; delivery moved the items into designation accounting. Test: paired stacks, then cancel and check refund.

### #1657 A cave predator prowls the wrong cavern when two caverns share a depth
pri:med | status: open | dup: none | related: none
Default world with two deep caverns at one z -> only the species in the first-listed cavern ever roves; the other picks targets in the first and gets no path. Report: both at same depth in 21 of 21 two-cavern worlds.
`systems/animals.rs:85,104`: `caverns.iter().find(c.centre.z == me.z)`. Fix by the cavern containing/nearest the beast; test both list orders.

### #1656 A settler takes on to finish a job they never saw or heard of
pri:low | status: open | dup: none | related: none
Industrious settler, day-old part-worked order one level down in sealed granite within 10 tiles -> takes `Finish` aim and the text says "unfinished work nearby".
`aims.rs:599`: filters community, unowned, age, distance; no sight or knowledge gate (`available` only checks held/done aims). Test: hidden vs visible order.

### #1655 A beast eats food behind intact granite while an open store stands
pri:med | status: open | dup: none | related: #1643
(a) Bear at open stack, second stack 2 tiles away behind granite and first in item order -> eats sealed food. (b) Largest store sealed -> drawn beast never arrives, holds the only incursion slot until `until` (2 days).
`creatures.rs:424 incursions`: `near` filters `p.dist(at) <= 2` only; `stores.max_by_key` has no path check. Test both item orders.

### #1654 A sealed lamp lights the gallery across solid granite
pri:low | status: open | dup: none | related: #1666
Lit lamp 3 tiles off, behind 2 granite tiles -> same light 0.333, sight 4, no Dark thought as with an open gallery.
`underground.rs:345 lit`: same z and distance only, no obstruction. Test: sealed vs open vs unlit.

### #1653 A sightless settler is credited with the crows and uses up the warning
pri:low | status: open | dup: none | related: none
Zero-sight devout person first in agent order, sighted one also eligible -> the sightless one is reader, band marked `foretold`, no second chance.
`omens.rs:57` seer filter: awake, outdoors, 13..BIRDS_SEEN, devotion; no sight check.

### #1652 Vermin bite a sealed sleeper and pass over a reachable one
pri:low | status: open | dup: none | related: none
Sealed sleeper 3 tiles from outbreak, open sleeper 6 -> the sealed one takes the only nightly bite.
`cascade.rs:443 bite` ranks by distance, no access check. Issue comment adds the same fault in `conditions.rs:691 bite` (Thirst/Beast hunger): fix and test both, keeping the roof rule.

### #1651 A challenger wins or spends the keeping challenge while asleep
pri:low | status: open | dup: none | related: none
7 adults, challenger asleep at 17:30 day 11 -> wins 3-2 or loses and starts cooldown; event placed at the sleeper.
`keepers.rs:132` rival filter has no `is_asleep` check; `challenge` (182) acts at once. Test: asleep challenger -> no record, no cooldown.

### #1650 A sleeper keeps bed benefits after the bed burns
pri:low | status: open | dup: none | related: none
Bed burns mid-sleep (or is gone before arrival) -> sleeper keeps comfort, faster healing and `Slept(in_bed=true)`.
`systems/act.rs:486` checks only double occupancy; `rise` (876) and `systems/health.rs:466 in_bed` trust `bed: Some(id)`. Test: burn at +720 ticks.

### #1649 An upstairs or dug bedroom gives nothing; a roofless ground footprint still counts
pri:med | status: open | dup: none | related: #492
Same furnished room upstairs or in a dugout -> no room/cramped thought, no bed-rank bonus; strip walls and roof at ground level -> fine-room thought stays.
`houses.rs:1150 room_at` and `systems/decide.rs:439 room_factor` look only at house plan floors. Comment adds dug homes. Broadest of this group.

### #1648 A walled-in follower counts as present at a faction observance
pri:low | status: open | dup: none | related: none
Follower sealed in granite within GATHERED_WITHIN, awake -> gets thought, belief experience, `kept += 1` (a split prerequisite).
`heresy.rs:280 keep_apart`: level, distance, awake only.

### #1647 A band's one return to ancestral graves is logged for a sleeping walled-in member
pri:low | status: open | dup: none | related: none
Member within 10 tiles of the ended site, asleep or sealed -> `BandRemembered` fires, `remembered` spent; text says "graves" even with none.
`lore.rs:527` checks alive, z, distance only; text at `view/narrate.rs` BandRemembered. Test: asleep, sealed, zero-grave arms.

### #1646 A fey artisan picks a walled-off bench and the mood runs out
pri:low | status: open | dup: none | related: #1682
Sealed bench earlier in the structure list than an open one -> Craft order posted at sealed bench, never planned, `FeyLost` after 11 days.
`systems/moods.rs:120` `station` = first finished match within 45 of home, no reach check. Test both insertion orders.

### #1645 Leather work finishes after the workbench burns
pri:low | status: open | dup: none | related: #1682
Active leather order, hide delivered; bench removed mid-work -> same output at same tick, Craft event logged.
`systems/work.rs` Step::Work rechecks only MendTool, firewood split, Cook (~680-735) and Smelter (~857); other Craft outputs at 2379 with no station check.

### #1644 A walled-in settler "sights" the White Hart
pri:low | status: open | dup: none | related: none
Only awake settler 10 tiles off inside granite ring or with no sight -> `HartSighted`, exact-tile memory, 10-day cooldown.
`creatures.rs:166 hart_sightings`: seers filtered by awake, z, dist <= 12 only. Test: sealed arm, then open the ring.

### #1643 A denned bear can be picked for a store raid
pri:med | status: open | dup: none | related: #1655
Bear dens from autumn day 4; on day 5 it is drawn and eats 6 meals while still `denned`. Happens any late autumn with a bear near stores.
`creatures.rs:455+ incursions` excludes bears only in Winter; drawn-processing (from 424) never checks `denned`. Fix: filter `!a.denned` in both.

### #1642 A palisade counts as closed despite a walkable shallow ford
pri:med | status: open | dup: none | related: #1603
Ring outline crossing walkable shallow water -> `closed = true` although raiders can walk in.
`systems/settlement.rs:3159 sealed`: `is_water()` holds the line regardless of `walkable()`. Report did not show a natural closed ring raided. Keep deep-water control.

### #1640 Burial treats a body down stairs as absent if mourners start on another level
pri:med | status: open | dup: none | related: #1856
Body reachable by stairs, all mourners on another z (ordinary on hills) -> no doer, mourned in absence after MOURN_AFTER, no grave.
`systems/rites.rs:94 can_reach` requires `from.z == body.z` before `nav.reach`. PR #1856 (burial fallback) is nearby but its description does not mention levels.

### #1638 Depth alone doubles miner thirst in mild weather
pri:med | status: open | dup: none | related: none
Valley 22 C, settler 6+ levels below founding datum -> lapse gives 31 C, thirst x2, while heat discomfort exempts underground.
`systems/needs.rs:57` uses `thermal::lapse_c` with no below-ground term. Test: surface/shallow/deep in mild weather.

### #1635 Surface rain speeds burnout and stops spread in a sealed underground room
pri:low | status: open | dup: none | related: #1631 #1606
Wooden wall fire 6 levels down: dry lasts 1000 ticks and spreads; surface rain -> 200 ticks, no spread.
`systems/hazards.rs:453` global `raining` used for spread (~516) and fuel drain (~539) with no exposure test. Comment adds `cover.rs snow_lies` treating an unroofed cavern as snowy (ground fuel 0): still present, only `roofed` is checked.

### #491 [OST-315] A house of six gets one table and two stools, whoever lives there
pri:low | status: partial | dup: none | related: #487 (nobody sits at tables), #130
Main code is fixed (#1002, `Refs` not `Fixes`): `houses.rs` `seats_wanted`/`fittings_to_post` post one stool per sleeper (max 6) beside a table, posted from `systems/settlement.rs` ~1085; test `tests/grown_houses.rs::a_household_of_four_gets_four_seats`. The issue body's citations are stale.
Remaining: acceptance wants 80% of houses seated at day 200; 2026-12-07 census got 35% (47% of houses with <=6 sleepers). Needs a maintainer call on the cap of 6 / regrowing small houses. Enhancement, not a defect report.

### #397 [OST-859] On a second monitor the game is never focused while you watch
pri:low | status: fixed (candidate; physical check outstanding) | dup: none | related: none
Code on main: `godot/scripts/rules.gd` `CATCH_UP_IDLE_S`/`catch_up_due`, `godot/scripts/main.gd` `_input` idle trigger (~2995), test `tools/gd_test.gd::test_catch_up_opens_on_return_after_idle_with_news`. Xvfb two-screen rehearsals passed (comments of 12-07, 12-18).
Only missing evidence: a physical second-monitor run of the RC package (leave 5 min with news, move mouse back, card opens). Cannot be closed by code work; needs the maintainer's hardware.

### #362 [OST-416] Nobody hungry ever asks a friend for food
pri:high (existing) | status: open | dup: none | related: #582 (who to ask, depends on this), #349 (verbs incl. asking for help), #270
Set a hungry adult (hunger <0.3, no food in reach) beside a fed friend carrying food -> no ask ever happens. On main there is no `AskForHelp` interaction; the only `AskForHelp` is a `ReactionKind` label (`mind/problems.rs:81`). Debt repayment now moves a real carried item, only to someone adjacent, once a day (`social.rs` `step`, ~418-470), so that half of the body is stale.
Fix: new Interaction + resolver (see review notes). `docs/BACKLOG.md` marks OST-416 Claimed (comment 12-17).

### #355 [OST-240] Six thirst deaths while colony mood read 0.98
pri:high (existing) | status: fixed (candidate) | dup: none | related: #179, #248, #251
All four slices appear landed: thirst/warmth are in the needs term (`systems/needs.rs` `mood_terms`, ~210-225) plus a `Thirsty` thought (`systems/strain.rs` ~546); break cost is a lasting `Broke` thought (OST-241, `tests/breaks.rs` ~517); memory fades by the day (38661ac, #1487); short nights give `SleptBadly` (OST-242, `tests/slept.rs` ~144).
Missing evidence: the seeds 1-4 census (nobody with thirst/warmth <0.15 shows mood >=0.3). Code alone does not guarantee it, since positive recent/long/thought terms can offset the -0.6 floor. Run that before closing. Tracking issue.

### #313 [OST-227] People grieve a death the instant it happens anywhere
pri:med | status: partial | dup: none | related: #336 (grief reach/strength by tie, overlaps the `feel::observe` Died arm), #1832, #1835, #180
Fixed: SawBreak and fear need sight/awake (`strain.rs` Broke arm, `feel.rs` `seen_near`); deference needs sight (`justice.rs:165`); away kin grieve on return (`strain.rs` `come_home`, `tests/away_grief.rs`).
Still open: (1) `systems/strain.rs` Died arm (~180-195) gives `SawDeath` to anyone within 10 on the level, asleep or walled off (should use `mind::perception::witnesses`); (2) `systems/feel.rs` Died arm gives `Grief` to every living person with opinion >0.3, anywhere; (3) on-map kin `mourn` at the instant of death regardless of distance.
Test: sleeper and walled-off person near a death get no SawDeath; distant friend gets no grief until told.

### #309 [OST-226] A tantrum breaks whatever is nearest
pri:low | status: partial | dup: none | related: #568/#577 (owned beds), #313
The aimed tantrum is on main (FIXLOG 2026-12-08; `Activity::Smashing`, `Agent::last_bed`, `tests/breaks.rs::a_tantrum_over_someone_is_aimed_at_their_things`). Body citations are stale.
Missing: the "<=25% of tantrums break nothing on seeds 1-4" target. FIXLOG records 45/97 and says only 9/97 were anger-at-a-person, so the slice alone cannot meet it. Maintainer call: drop the target or file a follow-up. Not a defect report.

### #308 [OST-829] An exiled partner is still loved in full three hundred days on
pri:high (existing) | status: partial | dup: none | related: #302 (OST-393 uncapped chat liking), #296, #294 (OST-390), #312
Headline fixed: `social.rs` `fade_ties` (~517-560) fades ties to exiles/leavers and away people, keyed on `Relation::met` so gossip no longer refreshes (#1131, #1515 via train #1546).
Remaining: no familiarity fade (OST-389, no code lowers `familiarity`); never-met hearsay ties (`met == 0`) never cool (comment 12-19); the top-5 ties at +1.00 <40% day-600 census is unrun and depends on #302.
Test: hearsay-only opinion -1.0 after 200 quiet days is unchanged today.

### #265 [OST-379] Nobody has checked food gifts reach someone who is starving
pri:high (existing) | status: unverified (feature on main, last criterion unmeasured) | dup: none | related: #362, #582
`systems/decide.rs` `give_food` (~2421-2530) offers `Goal::GiveFood`; it skips targets already eating (the #1133 case).
Missing evidence: matched count of eligible opportunities vs gifts that reached a starving member standing beside carried food (>=1 per 100 adult-days), per seed 5 and 6; `examples/sharing_census.rs` counts both but does not match them.
Note: `give_food` excludes hungry people who already hold food, so "starving beside carried food" must not count their own.

### #261 [OST-211] Grief for a friend weighs the same as a good meal
pri:med | status: partial | dup: none | related: #264 (OST-212, tracks the tuning), #251 (general carry), #179
Fixed (#818): grief at strength >=0.5 is weighted -(0.1+0.4*s) and names its subject (`systems/feel.rs` ~489-520); both named tests are in `tests/feelings.rs`.
Remaining: feelings are still carried only at >=0.5 (other kinds at flat weights), not >=0.25 as proposed; breaks/head-year guard missed (+37%, seed 3; comment 12-07). Needs owner call: accept narrower scope or fold into #251/#264. The 12-18 comment leaves it open until #264 lands.

### #179 [OST-200] Two thirds of colonists sit at top mood
pri:high (existing) | status: partial (formula fixed, targets unmeasured) | dup: none | related: #248 (OST-207 tuning), #264, #251, #424
Umbrella. Fixed on main: bounded fading long term, mean recent term, "fine"-centred needs with worst-need bite, cheerfulness baseline (`systems/needs.rs` `mood_terms` ~210-247); routine thoughts wear off (c9f9d747). The body's formula citation is stale.
Remaining: OST-207 tuning and OST-212 are "Waiting on dependencies" in `docs/BACKLOG.md`; no seeds 1-8 census shows median mood +0.2..+0.4. Run the alive report on current main before doing anything else.
