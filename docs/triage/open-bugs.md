# Open bug triage

Covered 150 of 150 issues in scope. Status was checked by reading code on origin/main; nothing was built or run. No comments posted and nothing closed.

## Duplicates (0)


## Already fixed on main (audit and close) (9)

- #1756 (med) Foster assignment prefers unreachable or incapacitated kin over an available carer: FIXED on main by 7845a1a (train 14): carer must be reachable and not need care
- #1755 (low) Predators return to the map for prey they cannot reach: FIXED on main by b50b177 (train 14): wolf/fox gate counts only edge-reachable game
- #1750 (low) Unfed goats keep the livestock starvation exemption after their settlement dissolves: Fixed on main by 4befea9: graze releases goats of dissolved settlements
- #397 (low) [OST-859] On a second monitor the game is never focused while you watch, so "away" is measured from your last click: Idle-input catch-up trigger on main and tested; only physical second-monitor check left
- #355 (high) [OST-240] Six people died of thirst in one night while their colony's mood read 0.98: thirst and cold never reach mood: All four slices landed; seeds 1-4 mood census still unmeasured
- #161 (high) [OST-449] Someone who watched the ice take a neighbour still fishes that same ice the next morning: Ice fear (OST-350/351) lowers witness ice fishing; soak unmeasured
- #159 (high) [OST-519] A siege lifts or the water draws back and nobody is relieved: Relief code incl #1519 merged; crisis_census outstanding
- #154 (high) [OST-518] People flee a rising flood at night and none seems shaken by it or remembers the place afterwards: FledTheWater thought+memory on main; crisis_census outstanding
- #149 (high) [OST-517] A valley under siege for days shows no strain, and afterwards nobody remembers the place the host camped: UnderSiege and camp memory on main; crisis_census outstanding

## Partly fixed (16)

- #1666 (low) [OST-1636] An underground lamp goes on lighting, or stays dark, for nearly an hour after it is removed or placed: Light cache stale only after lamp/hearth removal; lighting and burnout already rebuild
- #1451 (low) [OST-1577] Caravan rations are never eaten on a normal journey and come home whole; traveller hunger is flat whatever the trip length: rations now eaten (1db932b); only flat homecoming hunger remains [existing pri]
- #932 (high) [OST-1564] The first view of a 500-person crowd freezes for 18 to 41 seconds while its colour variants are made: native recolor landed (#933/#934); real-GPU release gate left [existing pri]
- #563 (low) [OST-554] Children spend their hours just like adults, and no report shows children or trait quartiles apart: report landed; owner to accept new baselines
- #523 (low) [OST-348] Nothing counts whether people go back to the ice where they saw someone drown: code landed; seeds 5-8 soak evidence missing
- #504 (low) [OST-328] Nobody sets their heart on someone or on getting even with them: rules landed; GetEven never fires in natural census
- #491 (low) [OST-315] A house of six gets one table and two stools, whoever lives there: Seats code landed (#1002); census 35% vs 80% acceptance, needs maintainer rule call
- #313 (med) [OST-227] People grieve a death the instant it happens anywhere, sleepers see deaths through walls, the away never do: SawDeath still hits sleepers/through walls; grief still global and instant
- #309 (low) [OST-226] A tantrum breaks whatever is nearest, never the things of the one resented: Aimed tantrum landed; <=25% no-break target unmet (45/97)
- #308 (high) [OST-829] An exiled partner is still loved in full three hundred days on, and gossip about them counts as having met them: Fade for exiles landed (#1515); familiarity fade, hearsay-only ties, day-600 census remain
- #261 (med) [OST-211] Grief for a friend weighs the same as a good meal and is gone from mood in a day and a quarter: Heavier grief landed (#818); 0.25 carry and break-rate guard outstanding
- #179 (high) [OST-200] Two thirds of colonists sit at top mood, so nobody looks unhappy, even after a death or in hunger: Mood formula slices landed; tuning (#248) and census remain
- #112 (high) [OST-508] Seed 5's camp collapses from exhaustion by the half-dozen at 18:00-21:00 on days of fighting, with no flood: #868 fix on main; original 11-person cohort never verified
- #96 (high) [OST-501] Late runs repeat the same prayer, grave visit and hearth tale by the hundred, and camps collapse at one hour: Tracker; slices landed, #112 and re-measurement remain
- #49 (med) [OST-132] Six of Fenaethi's party died of thirst on one tile 38 hours after setting out; their small children walked off: Leaver need/turn-back fixes on main; 24-case measurement and historical cause open
- #34 (low) [OST-117] Seed 8's Nis sent a host every few days and nothing reports hosts per town, their sizes or endings: Not a bug; census landed, 26-host acceptance missed

## Fix in an open PR (16)

- #1832 (low) Thin-place death echoes credit blind or walled-off settlers as eyewitnesses: Thin-place echo witness chosen without sight check (PR #1850)
- #1820 (low) Settlers can set out to sweep new dirt in rooms they have not seen: Personal sweep uses live dirt on unseen tiles (PR #1848)
- #1819 (low) Mourners can choose the exact grave site before learning where it is: VisitGrave reads global graves without knowing the location (two open PRs: #1854 and #1847)
- #1818 (med) Settlers can hunt a dangerous beast using an unseen wound record and its live location: Avenge offered from global wounds_by and live beast position (PR #1853)
- #1817 (med) A settler can confront a raider only someone else has seen: Confront targets nearby unseen raider's live tile (PR #1839)
- #1795 (med) Funeral weather ignores storms, roof cover, and the kind of rite: Funeral weather check ignores storm, cover and rite kind (PR #1810; #1826 duplicate PR)
- #1787 (med) Goat taming selects unreachable targets and blocks other settlements from taming: Tame order picks unreachable goat and one order anywhere blocks all settlements (PR #1799)
- #1741 (med) Surface sight range ignores fog and daylight until the night clock flips: Sight ignores weather/daylight; open PRs #1852 and #1824
- #1736 (med) Automatic gear selection ignores material and condition: take_up ranks by quality only; PR #1831 open
- #1734 (med) Summer heat waves do not accelerate food spoilage: No hot-weather spoilage factor; PR #1851 open
- #1715 (med) [OST-1680] Regret after a quarrel misreports new wounds or sickness as pre-existing: Regret text misdates new harm; PR #1842 open
- #1714 (med) [OST-1679] Community fate counts temporary journeys as population losses: Fate counts travellers as losses; PR #1841 open
- #1713 (low) [OST-1678] The first eligible rival from a site can monopolize every returning band: First stored rival monopolizes returns; PR #1843 open
- #1705 (low) [OST-1672] A seasonal observance fully restores a sealed shrine nobody reached: Unreached shrine restored by observance; PR #1840 open
- #1698 (low) [OST-1666] An underground search party and returning child pass through a sealed breach: Taken crossings ignore sealed breach; PR #1828 open
- #1671 (med) [OST-1641] A carver engraves the exact cause of a death that nobody witnessed or was told about: Carver engraves an unlearned death from the raw culture log; PR #1738 fixes it

## Could not verify (7)

- #1445 (low) [OST-1574] A settler switches a community wall order to a stone stock that nobody has ever seen: never a defect: known-stock gate precedes world sums; close candidate
- #1091 (low) [OST-1570] Verify liquid spatters stay with the right surface and never imply an injury: verification; 1x overlap readability signoff and garment stains left
- #985 (high) [OST-1566] After forage talk landed, "nothing to gather" came up more often per person-day on two of four seeds: measurement or owner decision still missing for OST-547 [existing pri]
- #984 (high) [OST-1565] After relief landed, the share of very happy people rose on two of four seeds: measurement or owner decision still missing for OST-544 [existing pri]
- #737 (low) Believability review: the first four investigations are traced and the water and ice lessons are measured: umbrella research ledger, not a bug
- #265 (high) [OST-379] Food gifts now happen, but nobody has checked they reach someone who is starving: GiveFood on main; matched opportunity/transfer census still missing
- #87 (high) [OST-172] Ulounor was out of every community for about 90 days on seed 5 with no walk-out, exile or split line: Community cleared silently; did not reproduce, citations stale

## Not a bug report (no bug label added by this triage) (20)

- #1823 (low) Why? slice 3: record what each option was based on when it was considered: Planned work slice: record provenance per Why? option (feature, not a defect claim)
- #1822 (med) Why? slice 2: keep unnoticed percepts out of the player view: Planned work slice: hide unnoticed percepts from player Why? view
- #1821 (med) Why? slice 1: gate developer details and clean the player summary: Planned work slice: developer switch for Why? details
- #1446 (low) [OST-1575] When a build order's material is switched, the work already done, its cooldowns and its failure record are lost: id swap present but described harm unreachable; design question only
- #1445 (low) [OST-1574] A settler switches a community wall order to a stone stock that nobody has ever seen: never a defect: known-stock gate precedes world sums; close candidate
- #1091 (low) [OST-1570] Verify liquid spatters stay with the right surface and never imply an injury: verification; 1x overlap readability signoff and garment stains left
- #985 (high) [OST-1566] After forage talk landed, "nothing to gather" came up more often per person-day on two of four seeds: measurement or owner decision still missing for OST-547 [existing pri]
- #984 (high) [OST-1565] After relief landed, the share of very happy people rose on two of four seeds: measurement or owner decision still missing for OST-544 [existing pri]
- #737 (low) Believability review: the first four investigations are traced and the water and ice lessons are measured: umbrella research ledger, not a bug
- #563 (low) [OST-554] Children spend their hours just like adults, and no report shows children or trait quartiles apart: report landed; owner to accept new baselines
- #523 (low) [OST-348] Nothing counts whether people go back to the ice where they saw someone drown: code landed; seeds 5-8 soak evidence missing
- #504 (low) [OST-328] Nobody sets their heart on someone or on getting even with them: rules landed; GetEven never fires in natural census
- #491 (low) [OST-315] A house of six gets one table and two stools, whoever lives there: Seats code landed (#1002); census 35% vs 80% acceptance, needs maintainer rule call
- #397 (low) [OST-859] On a second monitor the game is never focused while you watch, so "away" is measured from your last click: Idle-input catch-up trigger on main and tested; only physical second-monitor check left
- #309 (low) [OST-226] A tantrum breaks whatever is nearest, never the things of the one resented: Aimed tantrum landed; <=25% no-break target unmet (45/97)
- #265 (high) [OST-379] Food gifts now happen, but nobody has checked they reach someone who is starving: GiveFood on main; matched opportunity/transfer census still missing
- #159 (high) [OST-519] A siege lifts or the water draws back and nobody is relieved: Relief code incl #1519 merged; crisis_census outstanding
- #154 (high) [OST-518] People flee a rising flood at night and none seems shaken by it or remembers the place afterwards: FledTheWater thought+memory on main; crisis_census outstanding
- #149 (high) [OST-517] A valley under siege for days shows no strain, and afterwards nobody remembers the place the host camped: UnderSiege and camp memory on main; crisis_census outstanding
- #34 (low) [OST-117] Seed 8's Nis sent a host every few days and nothing reports hosts per town, their sizes or endings: Not a bug; census landed, 26-host acceptance missed

## Still open, by priority

### pri:high (8)

#1660 #1628 #1627 #1599 #362 #171 #168 #103

### pri:med (36)

#1857 #1834 #1783 #1732 #1731 #1695 #1682 #1681 #1676 #1675 #1667 #1657 #1655 #1649 #1643 #1642 #1640 #1638 #1634 #1632 #1630 #1623 #1622 #1619 #1618 #1617 #1613 #1612 #1611 #1607 #1606 #1605 #1604 #1603 #1602 #1452

### pri:low (54)

#1858 #1845 #1844 #1837 #1836 #1835 #1786 #1774 #1726 #1724 #1720 #1706 #1697 #1696 #1694 #1692 #1691 #1680 #1679 #1674 #1673 #1672 #1670 #1669 #1668 #1665 #1664 #1663 #1662 #1661 #1659 #1658 #1656 #1654 #1653 #1652 #1651 #1650 #1648 #1647 #1646 #1645 #1644 #1635 #1631 #1625 #1624 #1620 #1616 #1615 #1614 #1610 #1609 #1608

## Repro notes

### #1858 The soak CLI returns exit 0 after reporting SOAK FAIL
pri:low | status: open | dup: none | related: none
Repro: run a soak that trips a threshold (e.g. overall stall >= 1%): it prints `SOAK FAIL` and exits 0, so `tools/soak/run4.sh` cannot see the failure.
Fault: `soak()` in crates/hf-cli/src/main.rs computes `ok`, prints the verdict, then returns `Ok(())` on both branches (read on origin/main 3cd915e). Fix: return an error / nonzero exit when `!ok`, after the diagnostics.
The report says implementation waits for the maintainer's approval (changes how the gate signals failure).

### #1857 A blocked settlement marker hides reachable timber, canals, livestock and building sites
pri:med | status: open | dup: none | related: #1836, #1787 (PR #1799), #1678
Setup: make only community.home solid, a member stays on adjacent open ground, rebuild nav -> no canal route, chop candidate, cull order or house/flat site, although the member can reach them. Expected: same results as with a walkable marker.
Verified on main: channels.rs:157,188, settlement.rs:4208,4230 (chop_candidates) and livestock.rs:87 use nav.reach(home,..); houses.rs:725 and settlement.rs:4099 use nav.reach(founding_site,..) (4173, find_flat_area_with_trees, does too, not cited in report). Fix model: settlement.rs:227 reachable_from. Test: the four arms plus a sealed-target negative.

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

### #1750 Unfed goats keep the livestock starvation exemption after their settlement dissolves
pri:low | status: fixed | dup: none | related: #1605
Fixed on origin/main by 4befea9 (D224, 2026-12-21): livestock::graze (livestock.rs:19-33) releases a goat whose community is missing OR dissolved and restarts its fed clock.
Original setup: unfed kept goat of a dissolved settlement survived 100 days. ecology::starving (ecology.rs:86) still exempts kept beasts, by design. Release happens on the goat's next idle turn (animals.rs:~57). The dead-owners-but-community-not-dissolved arm is unchanged. Audit: tests/livestock.rs ~l.352.

### #1741 Surface sight range ignores fog and daylight until the night clock flips
pri:med | status: in-flight | dup: none | related: none
Surface adult; compare clear noon vs fog/storm/dim sky, and 21:59 vs 22:00 -> 12 tiles in all, then 6 at 22:00; expected weather/daylight to shorten it smoothly.
Still on main: perceive::sight_radius (systems/perceive.rs:399) uses only light_at + Calendar::is_night. PR #1852 (weather/dusk) and #1824 (lamp-below slice) both open and both edit this function.

### #1736 Automatic gear selection ignores material and condition
pri:med | status: in-flight | dup: none | related: none
Fine oak spear and iron spear on one tile, or nearly broken and sound iron -> settler takes by quality alone, can pick the weaker or breaking one.
Still on main: systems/arms.rs:107 take_up, max_by(quality, id). PR #1831 open.

### #1734 Summer heat waves do not accelerate food spoilage
pri:med | status: in-flight | dup: none | related: #1631
Same raw meat outdoors at 2.1C vs 36C for 48h -> identical rot; hot should spoil faster.
Still on main: systems/spoil.rs:76 only applies `temp < 2.0` (x0.3). PR #1851 open.

### #1732 Old animal wounds count as fresh damage indefinitely
pri:med | status: open | dup: none | related: #1689
Give a deer/bear a game wound, run two years -> severity unchanged and still counted as open damage.
systems/health.rs:476 skips non-persons; combat.rs:17 battered sums all wound severity, and the strike path (combat.rs ~150-163) adds half the old same-part wounds to a new blow. Test: fresh vs long-old wound give different battered(). Recovery design is tied to #1689.

### #1731 Executed movement uses the walking pace for small animals, running and heavy loads
pri:med | status: open | dup: none | related: none
Run adult, hare, wolf, etc. over the same 20 flat tiles -> all 80 ticks; docs/TIME.md Movement says running/small 3, walk 4, heavy 6.
systems/movement.rs:~225-235: cost = step_cost(grid,..) (nav/step.rs:15), doubled if injured; no species, running or load term. Test: fixed-route tick counts per mover.

### #1726 Damaged chairs and stools give identical comfort to sound furniture
pri:low | status: open | dup: none | related: none
Sit at hearth on chair condition 0.2 vs 1.0 -> identical comfort; the near damaged chair is preferred as if sound.
systems/needs.rs:14 seat_hours and houses.rs:1241 free_seats test progress>=1.0 only, never condition.

### #1724 Water fouling crosses sealed stone floors and misses pools below ground
pri:low | status: open | dup: none | related: #1603
Rotten food sealed in granite one level under a pond fouls the same 3 water tiles as on the shore; food beside a cave pool fouls nothing.
systems/water_quality.rs:61 foul() checks only |dz|<=1, no barrier; floods.rs:225 top_water looks only at the column's surface.

### #1720 The ledge rescue records a self-climb by sleeping or incapacitated settlers
pri:low | status: open | dup: none | related: none
Cut-off settler on a one-storey ledge who is asleep, a newborn, or limbless -> moved down with a "climbed down" choice event; expected wait/other outcome.
systems/rescue.rs:~35-58 selection skips only held/leaving/band; climb_down (rescue.rs:86) checks geometry only. Keep a rescue route when adding the capacity check.

### #1715 [OST-1680] Regret after a quarrel misreports new wounds or sickness as pre-existing
pri:med | status: in-flight | dup: none | related: #359
Quarrel, then other is wounded/falls ill afterwards -> judge says they "were hurt/sick all along".
Still on main: systems/conscience.rs:17 found() reads current state only; line 69 words "all along". PR #1842 open ("Date the harm ... against the quarrel").

### #1714 [OST-1679] Community fate counts temporary journeys as population losses
pri:med | status: in-flight | dup: none | related: none
8 members, 200 meals, 5 on a journey, run evening fate step -> Major "3 left of 8"/failing though nobody died.
Still on main: fate.rs:80-90 counts only alive members present in w.agents. PR #1841 open.

### #1713 [OST-1678] The first eligible rival from a site can monopolize every returning band
pri:low | status: in-flight | dup: none | related: none
Two eligible rivals from one site -> the first in storage order returns every time; the second is starved.
Still on main: nemesis.rs:134 joins_band uses w.rivals.iter().position(..). PR #1843 open.

### #1706 [OST-1673] Moving a midden makes its old spoiled food eligible for stockpile hauling
pri:low | status: open | dup: none | related: #532
Discard spoiled food on a midden, then a hearth forces the next discard elsewhere -> the old lot is loose stock again and gets a Haul order.
systems/midden.rs:13 discarded() requires the lot to sit on a community's CURRENT midden tile; deliver() overwrites c.midden; planner.rs:468 relies on it.

### #1705 [OST-1672] A seasonal observance fully restores a sealed shrine nobody reached
pri:low | status: in-flight | dup: none | related: #1648
Shrine at 0.05 sealed in granite, 4 settlers 20 tiles off, run noon seasonal observance -> event at_shrine=true and condition 1.0.
Still on main: observances.rs:262-266 at_shrine=shrine.is_some() then shrines::tended. PR #1840 open and edits observances.rs keep().

### #1698 [OST-1666] An underground search party and returning child pass through a sealed breach
pri:low | status: in-flight | dup: none | related: none
Wall up and reseal the cavern breach before a search party leaves / while below / before the grown seeker returns -> they still cross.
Still on main: taken.rs gather (l.212), up (l.306) and the seek-kin path (l.523-700) never read cavern sealed/breach. PR #1828 open.

### #1697 [OST-1665] Default CLI opening soaks and the client use different birth models
pri:low | status: open | dup: none | related: #108 #132 #141
Already labelled bug (no pri). Reporting only: default soak runs with lifepaths=false (setup.rs:136) while the client defaults true (godot/scripts/setup.gd:31). Per the issue's own correction, `soak --wizard-opening` already matches the client (opening_pace.rs:20). Remaining: record the effective setup/lifepaths in soak output (hf-cli/src/main.rs has no lifepaths field); do not flip defaults.

### #1696 [OST-1664] Several wildlife births can exceed the species cap in one update
pri:low | status: open | dup: none | related: #1605
Species one below cap, several eligible parents in one daily pass -> more births than slots.
systems/animals.rs:1271 `let n = counts(w, species)` is never advanced as births are queued (`n < cap`). Fix: n + births of this species < cap.

### #1695 [OST-1663] Surface grazers ignore approaching animal predators in the flee check
pri:med | status: open | dup: none | related: none
Wolf approaches a deer within 6 tiles -> no flee; only people trigger it.
systems/animals.rs:134 threat filter is o.species == Species::Person. Test: visible wolf vs unperceived wolf vs person control.

### #1694 [OST-1662] Natural wildlife deaths skip carrion creation
pri:low | status: open | dup: none | related: #961 #1691
Animal dies of old age -> no carrion; a starvation death leaves some.
systems/animals.rs:1300 pushes Died only when cause != "old age"; creatures::step (creatures.rs:96-106) makes carrion from events only. Push carrion directly to avoid feed noise.

### #1692 [OST-1660] One deer kill feeds wolves that are nowhere near it
pri:low | status: open | dup: none | related: none
Pack kills a deer while another wolf is 60 tiles away -> that wolf is also marked fed with a 2-day cooldown.
systems/animals.rs:341-348 loops over every living wolf. Restrict to wolves at the kill.

### #1691 [OST-1659] Hunter harvest and scavenger carrion have no shared accounting
pri:low | status: open | dup: none | related: #1694
Hunter harvests meat/hide -> the Hunted event still adds a full carrion entry at that spot.
creatures.rs:96-106 makes (pos, expiry, flag) from Died|Hunted with no quantity or source; Hunted raised at systems/work.rs:2670 (issue's line cite is stale). Partly a design question (what scraps a harvest leaves).

### #1682 [OST-1652] Crafters use a hearth that is already ruined or underwater, though cooks refuse the same hearth
`pri:med | status: open | dup: none | related: #1627, #1645, #1680`

Setup: hearth at condition 0, or under overhead water, with a Herb Lore/Brewing order and materials delivered. Observed: poultice/ale completes as at a sound hearth; expected refusal.
Fault: `work/planner.rs` `workshop()` (~L186-199) checks only pos, kind and progress; `splitting_bench` already checks condition and water, and `cooking_hearth` uses `hearth_status`. No craft-side check found in `systems/work.rs`.
Test: ruined and submerged arms produce nothing; sound arm unchanged. Do not require a lit hearth for all crafts.

### #1681 [OST-1651] Fire scorch stays on the ground for years instead of fading after ten days
`pri:med | status: open | dup: none | related: #1632`

Burn a shrub, advance a year: tile still says 'scorched by fire' (expected to fade after 10 days).
Fault: `systems/hazards.rs` `burn_out` (~L359-364) prunes only when `scorched.len() > 4000`; nothing else removes entries. Presence-only readers: `view/block.rs` `append_surface_marks`, `shrines.rs` `losses` (~L185, 'it burned'; reproduced in the issue comment), `left_sites.rs` `read_site`, `lore.rs` `scorched_near`.
Test: daily expiry, or age checks at readers; a shrine removed long after an old burn says 'broken down'.

### #1680 [OST-1650] A submerged hearth still heats its room after the game marks it unusable
`pri:low | status: open | dup: none | related: #1679, #353`

Lit hearth in a roofed room, put water over the hearth tile: `hearth_status` rejects it but a dry tile still gets the 'hearth' warmth bucket.
Fault: `systems/hazards/rooms.rs` `Rooms::new` (~L54-58) filters on raw `s.active`; use `s.active_on(&w.grid)`.
Test: submerged arm unheated, dry lit control heated; check the radiant arm too.

### #1679 [OST-1649] A ruined barrel still preserves food as well as a sound barrel
`pri:low | status: open | dup: none | related: #1630`

Raw meat beside a finished condition-0 barrel lasts as long as beside a sound one (first loss hour 480 vs 72 in the open).
Fault: `systems/spoil.rs` `step` `kept` set (~L26-37) checks progress and kind, not `condition > 0`.
Test: ruined arm spoils like open; sound arm unchanged. PR #1851 (heat ramp) touches the same file but not this.

### #1676 [OST-1646] Saltwater irrigates crops like freshwater and cancels drought penalties
`pri:med | status: open | dup: none | related: #1622, #1623`

Grain beside salt water, or a salt-fed ditch, grows like beside fresh, including in drought.
Fault: `systems/plants.rs` `watered` (~L269) uses `grid.water_near(p,3)` regardless of quality; `channels.rs` `waters` ignores source quality; `floods.rs` (~L348-376) marks coastal bodies `Salt`.
Test: salt shore and salt ditch match the dry arm; fresh and unsurveyed water unchanged.

### #1675 [OST-1645] Ground relics teleport home even when the settlement hasn’t moved
`pri:med | status: open | dup: none | related: #1662`

Ground relic outside territory (far, or nearer a neighbour), home unchanged: at the hour's tick 43 it jumps to the keeping place with no event; expected to stay.
Fault: `relics.rs` `step` (~L218-228) uses `!Here::of(..).holds(p)` as 'camp moved'; `holds` also fails on nearer-neighbour (`systems/settlement.rs` territory predicate).
Test: unchanged home keeps both displaced relics put; real move relocates with a record.

### #1674 [OST-1644] A distant or wrecked loom makes another settlement plant flax
`pri:low | status: open | dup: none | related: #1583 (merged work)`

Loom owned by the neighbour, or at condition 0, still yields flax plots; one 1%-grown wild reed within 50 suppresses flax.
Fault: `systems/plants.rs` `crop_for` (~L274-296): no community/territory, condition/progress or plant maturity check.
Test: own usable loom gives flax share; neighbour/wrecked gives none; immature reed ignored. Issue's source link has a stray '}'.

### #1673 [OST-1643] Sealed cave chambers suppress each other’s mushroom regrowth
`pri:low | status: open | dup: none | related: #1615`

Seven patches within 6 tiles across a solid wall stop a lone patch spreading forever.
Fault: `cave_life.rs` daily step (~L34-44): `near` counts same z and dist<=6 with no connectivity.
Test: sealed-near behaves like empty; connected cluster still caps at 8.

### #1672 [OST-1642] Flammable cargo stays pristine on a settler trapped on a burning tile
`pri:low | status: open | dup: none | related: #1607, #1668`

Settler trapped on a burning tile with logs/cloth takes repeated burns; carried stacks unchanged while ground stacks burn.
Fault: `systems/hazards.rs` `burn_out` selects only `ItemPlace::Ground(p)` items; the people-in-fire loop in `fire_step` (~L550-570) never touches cargo.
Test: trapped carrier loses flammables (named items recorded); escaping carrier keeps them.

### #1671 [OST-1641] A carver engraves the exact cause of a death that nobody witnessed or was told about
`pri:med | status: in-flight | dup: none | related: #1664`

Unwitnessed community death with no memories is chosen and its cause carved verbatim.
Main still has it: `engrave.rs` `choose` (~L139) admits on `about_us` alone (`view::known::told` is only a viewer filter).
Open PR #1738 (fix/engraving-needs-a-known-event) requires a memory, an account or haunting and adds tests citing #1671. No new fix needed; close when #1738 lands.

### #1670 [OST-1640] A cave crawler walks straight across hearth light on its way between two dark places
`pri:low | status: open | dup: none | related: #1665`

Dark-to-dark roam with a central hearth: path crosses lit tiles though a dark detour exists.
Fault: `systems/animals.rs` crawler and BlindCaveBear roving (~L87-122) test `firelight_at(to)` only; `world_state.rs` `path_agent_to` is light-blind. Bear case is source-only.
Test: lit shortcut vs dark detour; keep movement when no dark route exists.

### #1669 [OST-1639] Legends describes a colony's living neighbours from the nearest ruin
`pri:low | status: open | dup: none | related: #1632`

Seed 1, 1000 realm years: Legends says 'lies among the Moohoox' from a burned ruin; nearest living settlement is another people.
Fault: `realm/sites.rs` `nearest_people` (~L820) filters `!deep` only, not `alive()`; used by `view/legends.rs` (~L641) and also `deep.rs:243` (history caller, leave its semantics).
Test: nearer ruin does not override living neighbour; define no-living fallback.

### #1668 [OST-1638] Fire passes over wood already delivered to an unfinished building site
`pri:low | status: open | dup: none | related: #1658, #1672, #1606`

Deliver planks to an unfinished wall, ignite: tile scorches, order keeps the planks and progress; cancel refunds pristine wood.
Fault: delivery consumes the lot into `requirements` (`systems/work.rs` ~L495-528); `hazards.rs` `burn_out` never touches designations.
Test: burnout reduces delivered flammables and refund; dry control unchanged. Flood analogue is #1658; one helper may serve both.

### #1667 [OST-1637] A settler takes offence at a funeral rite they neither saw nor heard about
`pri:med | status: open | dup: none | related: #1795`

Sleeping member sealed 70 tiles away or a level down gets the thought on the ceremony tick.
Fault: `systems/rites.rs` `lay_to_rest` (~L283-295) loops all `living` by rite/belief/relationship, no perception or account check.
Test: only witnesses react at the tick; a later report can still raise it. PR #1810 edits the same file (weather) but not this.

### #1666 [OST-1636] An underground lamp goes on lighting, or stays dark, for nearly an hour after it is removed or placed
`pri:low | status: partial | dup: none | related: #1654`

Report staged direct add/remove. On main `systems/fuel.rs` already calls `rebuild_lights` on light, feed, smelt and expiry, so the 'newly lit lamp stays dark' arm does not occur via normal play.
Remaining: paths that delete a structure (`hazards.rs` `burn_out`, `strain.rs` `smash`, `building.rs` collapse, `underground.rs` dig/flood retain) do not rebuild, so light lingers until the hour (`underground.rs` `step` ~L366).
Test: remove a lit lamp via smash/burn mid-hour; `firelight_at` must drop at once.

### #1665 [OST-1635] A cave slime that has just fled a light keeps going back into it
`pri:low | status: open | dup: none | related: #1670, #1654`

Central hearth in slime cavern: 1000+ returns to light per 7 days.
Fault: `systems/animals.rs` `slime` (~L1508-1555): `fire_near(me)` triggers flight only; `forage_near`, shore and `nest_of` targets are not light-checked.
Test: with safe alternatives, targets avoid lit tiles; no-light control unchanged.

### #1664 [OST-1634] A haunting can no longer be laid by an engraving once enough unrelated events have been recorded
`pri:low | status: open | dup: none | related: #1671`

Unrested death, then 200 newer Major events: chooser no longer offers it, haunting never resolves by carving.
Fault: `engrave.rs` `choose` scans only `w.culture_log`; `haunting` only adds score; `systems/culture.rs` `observe` drains to 200; `conditions.rs` `restless` still needs a carving matching `cause`.
PR #1738 edits `choose` but does not fix this; coordinate to avoid a conflict.

### #1663 [OST-1633] An envoy welcomes an empty camp and comes away familiar with people who were not there
`pri:low | status: open | dup: none | related: none`

All band members 32+ tiles away, or envoy asleep / one level down: Welcomed still records and all six gain opinion/familiarity.
Fault: `threat.rs` `envoys` (~L1585-1610): only `pos.dist(camp) <= 4`, then relates and `lore::on_talk` with every listed member.
Test: no credit without an awake recipient nearby; absent members get none.

### #1662 [OST-1632] A raider takes a figure from a keeper three tiles away on the far side of a wall
`pri:low | status: open | dup: none | related: #1675`

Keeper 2 tiles one side of the told tile, raider 1 tile the other, wall between: take succeeds. Source-derived, not run.
Fault: `threat.rs` `held_at` (~L137, HELD_NEAR=2) plus the take at ~L1240-1250 measuring raider distance to `told`, not to the keeper; no line-of-sight/reach check.
Test: walled arm keeps figure; adjacent open arm takes it.

### #1661 [OST-1631] A parent is relieved that their child recovered before anyone has told them
`pri:low | status: open | dup: none | related: #1660`

Child recovers out of sight or out of the community: the parent's aim completes next day.
Fault: `aims.rs` progress `AimKind::CareFor` (~L229-234) reads `!p.body.needs_care()`; formation (~L515-526) requires a fresh observation.
Test: no completion without a sighting/account; completes once told.

### #1660 [OST-1630] Someone still bleeding inside stops counting as needing tending before the bleeding stops, and dies
`pri:high | status: open | dup: none | related: #1661`

Severity 0.60 organ cut: below care threshold at hour 53 (0.35), still bleeding, dies hour 88.
Fault: `body.rs` `needs_care` (~L484) ignores `bleeding`/`blood`; unstitched organ wounds never clot (`systems/health.rs` ~L499); death at blood<0.3. Used by the tend filter `systems/decide.rs` ~L3480 and also the abort check `systems/act.rs` ~L1143.
Test: patient stays eligible while bleeding; stitched/clotted controls drop out. `needs_care` has ~30 callers, so check the blast radius.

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

### #1634 A defensive wolf kill draws divine punishment, but a person killed by a known attacker who bled out does not
pri:med | status: open | dup: none | related: none
Setup: defensive wolf kill vs a person who bleeds out from a known attacker. Observed: only the first counts as a killing for the deity; expected eligibility from participants, not wording.
Fault: `deity.rs:209` matches `cause.contains("fight"/"killed"/"stranger")`; `health.rs:626` writes "bled out", `combat.rs:216-217` writes "killed by X" (form-specific endings use other words).
Test: same death and attacker with different cause strings must give the same `last_killing`.

### #1632 A weathered ruin is recorded as burned and teaches nearby settlers a false fire lesson
pri:med | status: open | dup: none | related: none
Setup: abandoned timber wall decays with no fire. Observed: `Burned` event, Chronicle says it burned, witnesses learn fire; expected a decay record only.
Fault: `left_sites.rs:229-237` emits `EventKind::Burned`; `systems/beliefs.rs:235-242` teaches fire; `view/narrate.rs:1244` prints "The {what} burned." (here it reads "The a wall of the old camp, ... burned.").
Test: force a decay fall; assert no `Burned`, fire lean unchanged.

### #1631 Surface rain speeds food spoilage inside a sheltered cavern and while carried underground
pri:low | status: open | dup: none | related: #1630, #1635
Setup: food under a rock ceiling two levels up, or carried underground, during surface rain. Observed: 1.5x rot; expected no rain penalty.
Fault: `systems/spoil.rs:55-71` (carried food has `p=None`, so always gets global rain); `building.rs:136-138` `roofed` looks only one level up.
Test: fixed temperature, clear vs rain, tall-cavern and carried-underground arms.

### #1630 Rain after a roof loss bypasses containers' food protection
pri:med | status: open | dup: none | related: #1631, #1679
Setup: grain in barrel/chest/crate/pots, roof lost, rain. Observed: spoils as fast as open meat; expected container protection to remain.
Fault: `cascade.rs:318-340` adds flat `1/RAIN_HOURS` with no storage or food-kind check (the `kept` set exists only in `spoil.rs:24-41`), on top of ordinary spoilage.
Test: unroofed tile with and without a barrel, 24 wet hours.

### #1628 A fully rewarmed settler dies at the first zero-warmth check after going back out with an old frostbite wound
pri:high | status: open | dup: none | related: #199
Setup: get frostbite, rewarm fully at a hearth, go out again while the wound remains. Observed: dies at the first zero-warmth check; expected a fresh exposure window.
Fault: `systems/hazards.rs:1351-1362` uses the age of the oldest Frostbite wound (>= 8 h) as time spent frozen.
Test: wound aged 10 h, warmth 1.0 then 0.0 once; assert alive. Sustained cold must still kill.

### #1627 A cold settler can ignore usable hearths when the nearest hearth is blocked or unlit
pri:high | status: open | dup: none | related: #1680, #1682, #353
Setup: cold settler knows two hearths; the nearest has its south tile walled, or is unlit. Observed: wanders or picks a dead fire; expected the nearest usable warm spot.
Fault: `systems/decide.rs:3324-3336` takes the nearest hearth first, then checks only its south tile; no lit/condition/flood filter.
Test: wall the near hearth's south tile; a farther clear lit hearth must be chosen.

### #1625 Snow accumulates on a roof beneath a finished upper floor and collapses it indoors
pri:low | status: open | dup: none | related: none
Setup: low roof under a finished upper floor, snowfall. Observed: buried roof accrues snow, collapses, hurts the occupant, space reads unroofed; expected no load.
Fault: `building.rs:241-262` `step_roofs` loads every roof record; `building.rs:136-138` `roofed` ignores a finished floor above.
Test: stacked roof/floor/roof, 24 snow hours; lower roof stays.

### #1624 Immature hazel retains harvestable nuts out of season while mature hazel sheds them
pri:low | status: open | dup: none | related: none
Setup: hazel with growth 0.4-0.59 in winter. Observed: keeps nuts above the harvest threshold indefinitely; expected them to fall.
Fault: `plants.rs:733` sets fruit = growth at construction; `plants.rs:748` gates both gain and fall on growth >= 0.6; `systems/act.rs:355` checks only fruit > 0.3; `world/gen/flora.rs:176` spawns growth from 0.4.
Test: `grow` a 0.5 hazel through 5 winter days; fruit should reach 0.

### #1623 A nearby saltwater shore suppresses the freshwater well proposal
pri:med | status: open | dup: none | related: #1676, #1622
Setup: salt body within 12 tiles, no fresh water. Observed: no well proposed; expected a well.
Fault: `wells.rs:55-85` `reachable_water_within` has no quality filter; used at `systems/projects.rs:1177`. The issue's and comment's citations are stale: the planner now has its own helper (its only caller), so filtering there leaves `moving.rs:162,264` and `water.rs:510` (`water_within`) unchanged.
Test: salt at 6 plus fresh at 20 must still propose a well.

### #1622 An irrigation ditch keeps watering crops after its source stream dries
pri:med | status: open | dup: none | related: #1676 (same function; consider fixing together), #1136
Setup: ditch from a shallow stream, then drought dries the stream. Observed: field stays watered and gets drought relief; expected none until the source returns.
Fault: `channels.rs:66-72` `waters` reads only cut tiles; `systems/plants.rs:265-269` accepts it.
Test: dry the source tiles; `watered` false, then true again on refill.

### #1620 A neighboring settlement's carvings can block a village that has never carved anything
pri:low | status: open | dup: none | related: #1774
Setup: one own stone house, three neighbour engravings about 22 tiles away. Observed: never carves; a recent neighbour carving also starts the 5-day cooldown.
Fault: `systems/projects.rs:263-271` counts every engraving within 45 of home; `Engraving` (`engrave.rs:17-34`) stores no community.
Test: neighbour engravings must not change the own quota (attribution needs save compatibility).

### #1619 The Chronicle blames a fever on hunger in another settlement, and a fall on a fire far away
pri:med | status: open | dup: none | related: none
Setup: hunger in settlement A, fever in fed settlement B; or a distant fire plus fall wounds. Observed: Chronicle says hunger caused the fever / fire caught people; expected no false cause.
Fault: `arcs.rs:169-208` pools all communities and any fire; `arcs.rs:212-226` picks a cause from co-occurring trouble kinds only.
Test: two-community fixture; `because` must be None.

### #1618 An unreachable cliff pond prevents the settlement from ordering fishing at a reachable pond
pri:med | status: open | dup: none | related: #1612, #1616
Setup: near pond on an unreachable plateau, farther reachable pond. Observed: the single Fish order sits at the cliff pond; expected it at the reachable bank.
Fault: `fish.rs:104-130` `surface_spot_where` checks the bank is walkable but not `nav.reach` (`cave_spot` does, `fish.rs:70-73`); `systems/settlement.rs:1511-1530` allows one open order. The order now goes through `open_spot` (same helper), so the cave fallback is shadowed too.
Test: both ponds; order lands on the reachable one.

### #1617 A distant settlement's palisade makes an unwalled settlement's siege end with "the wall held"
pri:med | status: open | dup: none | related: #1603, #1613
Setup: unwalled town besieged 3 days; a distant community has a closed palisade. Observed: siege lifts with "the wall held"; expected the host to stay.
Fault: `siege.rs:357-364` `lifts` asks whether any live community has a closed palisade. Per the issue comment, use the attacked community (`threat.rs:511` `home()`), not nearest-to-camp (`siege.rs:320`); `siege.rs:199-211` battering also crosses owners.
Test: three communities, only an unrelated one walled.

### #1616 Fishing in a cave pool depletes an isolated surface lake above it
pri:low | status: open | dup: none | related: #1612, #1618
Setup: cave pool and surface lake in one 16x16 square. Observed: fishing one depletes the other; a connected pond across x=32 has two stocks.
Fault: `fish.rs:18-20` key is (x/16, y/16). Adding z is not enough (see issue comment): needs connected-water identity plus save migration for `w.fish`.
Test: two disconnected same-level ponds in one square.

### #1615 The initial aquifer strike floods sealed chambers through solid rock
pri:low | status: open | dup: none | related: #1614, #1724
Setup: mine into wet rock near a sealed pocket behind 2 solid tiles. Observed: pocket floods; expected only connected space.
Fault: `aquifer.rs:140-157` fills every open below-ground tile in a 7x7x2 box, with no connectivity check.
Test: connected tunnel, sealed chamber, distant control.

### #1614 Water from an aquifer strike stops after a few tiles and never reaches the rest of a connected dry tunnel
pri:low | status: open | dup: none | related: #1615 (same function; fix together)
Setup: 12-tile dry tunnel off a wet-rock cut; strike then hourly flow. Observed: only the box floods and the seep (24) is dropped on the first step; expected water to advance.
Fault: `aquifer.rs:160` queues the seep at the cut, whose neighbours are already wet; `aquifer.rs:368-388` drops any seep with no dry neighbour despite the "it stands" comment.
Test: mined event then 48 flow steps; far tiles wet.

### #1613 Siege rout credits defenders for losses caused by thirst
pri:med | status: open | dup: none | related: #1599, #1603, #1116
Setup: band loses half to thirst or fever. Observed: "lost their nerve after N were hurt", grudge +1 (can trigger a later host), host site gets a beaten entry; expected no combat credit.
Fault: `threat.rs:900-904` counts any missing member as lost; `threat.rs:1532-1554` `rout` aggrieves and credits on that count; `threat.rs:972-975` DrivenOff likewise; text at `view/narrate.rs:1273`. The comment's non-host fever case follows from the same code.
Test: kill members by fever only; grudge and `beaten` unchanged.

### #1612 A queued fishing order can produce a catch after its water disappears
pri:med | status: open | dup: none | related: #1618, #1616
Setup: Fish order posted on water that then drains. Observed: still planned and completes on dry ground; on a cold tile can roll a drowning. Expected cancel.
Fault: stale sweep `systems/settlement.rs:66-102` has no Fish case; `work/planner.rs:685-700` checks bank reach only; `systems/work.rs:2578` -> `fish.rs:141` `caught` has no water check.
Test: drain before admission, and between admission and catch.

### #1611 Finishing a sow order turns sand, peat, stone, or ore into ordinary soil
pri:med | status: open | dup: none | related: #433, #1674
Setup: complete a Sow order over sand/peat/granite/ore. Observed: the tile below becomes SOIL; expected material kept, rock refused.
Fault: `systems/work.rs:2070-2075` sets `Material::SOIL` on any solid tile below (a seed is now required and consumed first).
Test: sow over sand and iron ore with a carried seed; material unchanged or order rejected.

### #1610 Off-map barter hands over a unit of goods for next to nothing, but only when the settlements are paired one way round
pri:low | status: open | dup: none | related: none
Setup: `trade::between_sites`, 1 leather (worth 12) vs grain at 0.1 with only 2 wanted. Observed: the whole unit goes for 2 sheaves in one list order, no trade when reversed.
Fault: `trade.rs:363-368`: `round(back*pb/pa)` can be 0 but `.clamp(1, na)` forces 1; roles follow list order (`trade.rs:334-336`).
Test: same pair in both orders; no exchange when payment is below one unit.

### #1609 [OST-1587] Kept animals and wildlife get no early escape from rising floods
pri:low | status: open | dup: none | related: #1607, #1608, #154
Setup: flood line 2 tiles from a person and kept goat/deer/bear/duck/crow/hare, high ground reachable. Action: the flee tick. Observed: only the person moves; animals wait until submerged (and can drown). Expected: susceptible animals flee early.
Fault: `crates/hf-sim/src/systems/hazards.rs:1087` `flee_step` skips `species != Person`. Test idea: goat + person at the same approaching flood, assert the goat gets a path; keep shallow and blocked controls; decide swimmers/fliers separately.

### #1608 [OST-1586] Kept animals ignore extreme cold, so shelter provides no thermal protection
pri:low | status: open | dup: none | related: #1607, #1609
Setup: kept goat outdoors at -41 C for 14 days beside a person. Observed: goat stays warmth 1.0, no wounds, a roof makes no difference; the person freezes. Expected: species-scaled cold exposure, reduced by shelter.
Fault: `systems/hazards.rs:1243` `cold_step` skips `species != Person`. Needs species thresholds (a design choice); test exposed/sheltered/mild goat.

### #1607 [OST-1585] Livestock and wildlife take no fire damage while standing on burning tiles
pri:med | status: open | dup: none | related: #1606, #1608, #1609
Setup: goat/deer/hare and a person on a burning tile in a sealed pocket. Observed: person takes burn wounds, animals none. Expected: animals burn too.
Fault: `systems/hazards.rs:553` burning-agent loop skips `species != Person`. Test idea: same pocket, assert goat wounded, unlit control unharmed, no double harm. Same block calls the displacement, so fix alongside #1606.

### #1606 [OST-1584] Lighting a fire throws people, bodies and goods through a sealed wall to open ground outside
pri:med | status: open | dup: none | related: #1607
Setup: flammable bench in a sealed one-tile stone cell with person, goat, body, loose planks; ignite. Observed: all appear outside the wall (up to 3 tiles away). Comment: on open ground, loose stacks also hop off each burning tile and never burn.
Fault: `systems/hazards.rs:274` (`ignite`) and `:569` call `systems/work.rs:2845 displace_from`, whose `nearest_open` fallback (work.rs:2907) needs no path and which moves all ground items. Test idea: sealed cell + open-exit control + stockpile spread; keep construction rescue unchanged.

### #1605 [OST-1583] Kept goats also breed as wild animals, producing unkept kids and filling the wild breeding limit
pri:med | status: open | dup: none | related: #1604, #1750 (D224 on main notes this leak is not done)
Setup: three fed kept goats, no wild; daily animal + livestock passes for 60 days. Observed: wildlife pass produces unkept kids; kept adults also fill the wild goat cap. Expected: wildlife breeding ignores kept animals.
Fault: `systems/animals.rs` `breed_and_age` (:1242): `counts` (:1247) and the birth branch (:1286-1290) have no `kept.is_none()` filter. Keep kept animals in the ageing/death pass.

### #1604 [OST-1582] Kept goats breed through sealed walls and spawn all kids on the first goat
pri:med | status: open | dup: none | related: #1605
Setup: two kept goats 35 tiles apart, one sealed in a one-tile cell; run `livestock::step` 200 days. Observed: kids born anyway, all on the first goat's tile, aged 1-4 years. Expected: needs a reachable pair; newborn beside the pair with born = now.
Fault: `crates/hf-sim/src/livestock.rs:124-160` `step` only checks herd length, spawns at `h[0]` (:152) and never sets `born`.

### #1603 [OST-1581] An unwelcome siege host can drain defenders’ stored water as an ordinary drink
pri:med | status: open | dup: none | related: #1599, #1613, #186; D197 (proposed on main, not implemented)
Setup: seed 81001, winter siege host at day ~36 by a community with a water barrel. Observed: the hostile band drinks the defenders' barrel silently (walking through the closed gate to do so, then seeing the stores). Expected per D197: allowed only as a recorded, counted taking.
Fault: `water.rs:421-428` `drink_from` decrements `communities[k].water` with no relationship check; source choice (`spots` :172) has none either. Comments: don't block outright; in a sustained freeze that killed 6 of 10 by thirst.

### #1602 [OST-1580] Cave crocodiles ignore their attack cooldown and can strike through solid rock
pri:med | status: open | dup: none | related: -
Setup: cave crocodile within 2 tiles of a person beside water, rock wall between; step `animals::step`. Observed: attacks every decision stripe (6 hits in 12 game minutes), through granite, ignoring the cooldown. Expected: one hit per cooldown, only with line of sight.
Fault: `systems/animals.rs:1635` `croc` (called at :127, bypassing the predator cooldown gate near :840) checks neither cooldown nor `can_see`; `strike` writes the cooldown (:1098). Consider high if settlements commonly work deep pools.

### #1599 [OST-1579] Winter siege hosts from fed towns arrive without rations and stay while starving
pri:high | status: open | dup: none | related: #1603, #1613
Setup: wizard defaults, seed 81001, run to day 42. Observed: fed town sends 10 in winter with no rations; known forage gone in a day, all starving within 15 h, 3 die, host leaves only at the loss threshold. Expected: rations paid from origin stores and/or a hunger retreat.
Fault: `threat.rs:686` spawn hunger with no provisioning; departure test (~:958-965, `fed || broken || tired || lifted`) has no hunger term; forage limited to 25 tiles of camp (`systems/decide.rs:1728`).

### #1452 [OST-1578] Trade goods arrive at the destination the tick the carrier sets out; the carrier's walk moves nothing
pri:med (existing) | status: open | dup: none | related: #1127 (different counter)
Setup: two communities with surplus/lack; run `society::step` at trade hour. Observed: goods are at the destination the same tick; the carrier's walk moves nothing. Expected: they arrive with the carrier.
Fault: `systems/society.rs:857-872` `trade` takes and creates stacks immediately; carrier is only set Wandering (~:889).

### #1451 [OST-1577] Caravan rations are never eaten on a normal journey and come home whole; traveller hunger is flat whatever the trip length
pri:low (existing) | status: partial | dup: none | related: -
Ration part FIXED on main by commit 1db932b: `systems/expedition.rs:446` eats a meal a head per road day, packing scaled at :172-180 (FIXLOG 2026-12-16; tests/expedition.rs:195,229). Remaining from the title: homecoming hunger is still a flat -0.25 (`expedition.rs:730`). Close candidate if the drain accepts the ration fix as the whole defect.

### #1446 [OST-1575] When a build order's material is switched, the work already done, its cooldowns and its failure record are lost
pri:low | status: open | dup: none | related: - | is_bug: no
Not a reachable bug: the id swap is still there (`initiative.rs:780 *old = d`), but per the author's comment substitution only touches unstarted, undelivered, unclaimed orders, so no aim or progress is lost. What is left is a design question (should a substituted order keep `created`?). Close candidate / owner call.

### #1445 [OST-1574] A settler switches a community wall order to a stone stock that nobody has ever seen
pri:low | status: unverified | dup: none | related: - | is_bug: no
Close candidate, not a defect: `initiative.rs:458-460` already skips a substitute unless `Supplies::known` has it (`s.enough`); the world-truth `Board::ground` sums (:466-478) only veto. The author could not reproduce with four knowledge variants. No later commit fixed it; the claim was wrong.

### #1091 [OST-1570] Verify liquid spatters stay with the right surface and never imply an injury
pri:low | status: unverified | dup: none | related: #1090, #1092 | is_bug: no
Verification ticket, no defect claim. Comments: sim cases, levels, reload and expiry pass. Missing: visual signoff on a real display of same-tile blood+water at 1x (water draws over blood, `godot/scripts/render/ground_marks.gd`); garment-bound stains unsupported (#1090).

### #985 [OST-1566] After forage talk landed, "nothing to gather" came up more often per person-day on two of four seeds
pri:high (existing) | status: unverified | dup: none | related: #556, #984 | is_bug: no
Acceptance measurement, no code defect claimed. 'Nothing to gather' rose on seeds 2 and 4 (pooled improved). Missing: a per-seed measurement showing neither worse, or an owner restatement; BACKLOG OST-547 (~line 3957) still says not verified.

### #984 [OST-1565] After relief landed, the share of very happy people rose on two of four seeds
pri:high (existing) | status: unverified | dup: none | related: #535, #985 | is_bug: no
Acceptance measurement, no code defect claimed. `mood_hi` rose on seeds 3 and 4 (pooled fell). Missing: per-seed unchanged-or-lower measurement or an owner restatement; BACKLOG OST-544 (~line 3933) still says not verified.

### #932 [OST-1564] The first view of a 500-person crowd freezes for 18 to 41 seconds while its colour variants are made
pri:high (existing) | status: partial | dup: none | related: #142, #914, #931
Setup: three-view 500-person crowd at 1920x1080, cold cache. Was: 18-41 s stall from per-pixel GDScript recolor. Fixed on main by #933/#934: `godot/scripts/world_view.gd:1274` calls native `PaletteSwap.recolor` (`crates/hf-godot/src/palette_swap.rs:14`), about 12x faster. Remaining: first-use renderer gate on a real GPU with the release candidate (stalls of a few seconds were still measured in software).

### #737 Believability review: the first four investigations are traced and the water and ice lessons are measured
pri:low | status: unverified | dup: none | related: #733, #738, #185, #187, #340, #183, #184, #436, #461 | is_bug: no
Umbrella believability review / living field ledger, not a single bug. Acceptance boxes are unticked, including a standing remit that does not end; the #139 seeds 1-8 600-day evaluation is not reported as met. Not drain work; concrete findings should be their own issues.

### #563 [OST-554] Children spend their hours just like adults, and no report shows children or trait quartiles apart
pri:low | status: partial | dup: none | related: #988 | is_bug: no
Measurement work, landed (#988): children/adult and quartile rows in `view/alive.rs`; test `tests/alive_report.rs:2499 children_are_counted_apart`. Not met: seeds 5/7/8 do not reproduce the old-build figures within ±1. Needs only an owner decision to accept the new baselines; close candidate. BACKLOG still says 'In review'.

### #523 [OST-348] Nothing counts whether people go back to the ice where they saw someone drown
pri:low | status: partial | dup: none | related: #524 | is_bug: no
Enhancement, code landed: `view/alive.rs:1624-1626` prints ice_witnesses / return / before; test `tests/alive_scenarios.rs:155 a_witness_returning_to_the_ice_is_counted`. Missing: a seeds 5-8 soak printing the four keys with drowning counts within ±1 of 5/3/9/10 (comments cover only staged tallies). #524 (OST-349) waits on this.

### #504 [OST-328] Nobody sets their heart on someone or on getting even with them
pri:low | status: partial | dup: none | related: #1185, #827 | is_bug: no
Feature (two want rules), landed (#827): tests `tests/aims.rs:94,127,252`. Not met: the done-when census. At ea88106f, 60 days, seeds 1-4: Win formed on seeds 1 and 3 only, GetEven never (every qualifying hardship named a dead person, none a living one). Next: trace one wrong by a surviving actor through to an aim; possible real gap, not yet shown. Census not rerun on current main. BACKLOG says 'In review'.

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

### #171 [OST-455] A death told truly as "drowned" warns nobody
pri:high (existing) | status: open | dup: none | related: #161, #168; fear-telling OST-352
B is told "X drowned through the ice" -> no lesson, fear or place memory; the drifted "taken" version does. `accounts.rs` `keep` (~224-236) acts only on `said.dark()` (Cursed/Taken, ~107). Witnesses already learn Cold/Death from `WentThroughIce` (`systems/learn.rs` ~171-210); hearers get nothing.
Test: `accounts.rs::a_told_drowning_teaches_the_ice`. BACKLOG: Claimed by Ostrog CI Rooms (OR).

### #168 [OST-607] Thick midwinter ice drowns fishers as readily as new ice
pri:high (existing) | status: open | dup: none | related: #186 (OST-608), #161
`fish.rs:150` still `ice && r.gen_bool(0.01)`; `is_ice` (`fish.rs:136`) is just temp < -2 C. No ice thickness exists in `crates/hf-sim/src`, so the stated dependency is missing and the XS estimate assumes it.
Test: `fishing.rs::thin_ice_gives_way_thick_ice_holds`. BACKLOG: Claimed by OR.

### #161 [OST-449] A witness of an ice death still fishes that ice next morning
pri:high (existing) | status: fixed (candidate) | dup: none | related: #171, #168, OST-350/351
Fixed by a different design: `fears.rs` `observe` gives sighted witnesses (12 tiles) a lasting fear of ice; `lean_for_order` (~135-146) cuts an ice-fishing order to as low as 0.3x unless starving (applied `systems/decide.rs` ~2910). Test `tests/fears.rs::seeing_a_neighbour_drown_through_the_ice_makes_ice_fishing_rarer`.
Differences: fear covers all ice, not 8 tiles; it lowers weight, does not forbid. Unmeasured: "no second ice death within 10 days" soak. BACKLOG still says Claimed (OR).

### #159 [OST-519] No relief when a siege lifts or water recedes
pri:high (existing) | status: fixed (candidate; census outstanding) | dup: none | related: #149, #154
`systems/feel.rs` ~283-316 drops UnderSiege/FledTheWater and adds Relieved; flood cancel-out fixed by 10d2d229 (#1519, merged). Tests: `sieges.rs::a_siege_weighs_on_the_valley_and_its_end_is_a_relief`, `feelings.rs::receding_water_replaces_fled_the_water_with_relief`.
Missing: `crisis_census` seeds 1-5, 700 days (mood 5 days after vs last day, `mood_hi`). Verification only.

### #154 [OST-518] People fleeing a flood are not shaken and do not remember the place
pri:high (existing) | status: fixed (candidate; census outstanding) | dup: none | related: #159, #149
`systems/hazards.rs` ~800-825 adds `FledTheWater` and a Hardship place memory (-0.45 if trapped). Tests: `floods.rs::getting_out_of_the_water_is_felt_remembered_and_relieved`, `::fleeing_the_water_leaves_mood_below_a_dry_ground_twin` (5499766c).
The proposed 0.5 Fear feeling is not in that block. Missing: `crisis_census` seeds 1-5 before/after. Verification only.

### #149 [OST-517] A besieged valley shows no strain and forgets the camp
pri:high (existing) | status: fixed (candidate; census outstanding) | dup: none | related: #159, #154
`siege.rs:341` `endure` (daily noon `UnderSiege`, called from `threat.rs:956`); camp Hardship memory at siege end (`systems/feel.rs` ~283-302). Test: `sieges.rs` ~488.
Not as proposed: no extra per-day stress and no heavier memory for the struck. Missing: `crisis_census` seeds 1-5, 700 days (median mood, `mood_hi`, `mood_clamped`). Verification only.

### #112 [OST-508] Seed 5's camp collapses from exhaustion at 18:00-21:00 on days of fighting
pri:high (existing) | status: partial | dup: none | related: #96, #868
Seed 5 Whimsical, hour 19 of day 358 -> 11 collapses with no flood. #868 fix is on main (decide.rs:1733-1745, camp search stops when rest < 0.3; FIXLOG 2026-12-05: that hour fell 6 -> 0 in a replay).
Remaining: the original 11-person cohort was never reproduced or attributed (only 6 band members on the current trace). Needs verification or an acceptance change, not a known code defect. BACKLOG.md:3675 still "Waiting on dependencies".

### #103 [OST-434] The partner left behind by an exile pairs again the very next morning
pri:high (existing) | status: open | dup: none | related: #95 (parent tracker, lists this slice), #105, #308
Exile a partnered adult; give the one left a willing candidate -> may pair at the next daily pairing. Expected: no pairing for 20 days.
systems/life.rs:385-387 (pairing) gates only on LostSomeone and bereavement::forbids_pairing (partner deaths). Now available for the gate: ThoughtKind::LovedOneExiled (strain.rs:139-143, any loved one, so filter by subject) and former entries with Parted::Exiled (society.rs:378-383). No justice.rs::no_new_partner_the_week_after_an_exile test. BACKLOG.md:761 says "Claimed, PR pending" (I saw no open PR for it).

### #96 [OST-501] Late runs repeat the same prayer, grave visit and hearth tale; camps collapse at one hour
pri:high (existing) | status: partial | dup: none | related: #112, #868, #830
Tracker. Per its 12-17 comment, the prayer, grave, tale and flood-bed slices landed (#668, #669, #739, #613, #1503; #1503 merged via train-1). I did not re-read those code paths.
Remaining: OST-508 (#112) and the 700-day seeds 1-4 / repeat7 re-measurement.

### #87 [OST-172] Ulounor was out of every community for about 90 days on seed 5
pri:high (existing) | status: unverified | dup: none | related: #103, #308
Seed 5, days 210-300: community None with no walk-out/exile/split line. BACKLOG.md:3627: did not reproduce by day 220 at 2e1bbde (Steady).
Citations are stale: writers are now scenario.rs:673 leave_community (called from justice.rs:794, moving.rs:546, strain.rs:898, scenario.rs:691) and taken.rs:565. I saw no debug-log row at leave_community. Needs the original build/save or a new example; no fault located.

### #49 [OST-132] Six of Fenaethi's party died of thirst on one tile; their small children walked off
pri:med | status: partial | dup: none | related: #940, #355
Seed 6 Relentless day 100: leavers with no community were skipped by decide and stood 38 h until dead.
Fixed on main: critical needs while leaving (decide.rs:545-553), ongoing need actions not interrupted and turn-back after failed paths (society.rs:331-355), starving leavers forage past camp limit (decide.rs:1722-1728); child escort and arrival counting per BACKLOG.md:1837. Route cause not reproduced (FIXLOG 2026-11-29, OST-133).
Remaining: the 8 seeds x 3 deities x 600 days check. The issue records misses on the older tree and no final result for the rerun.

### #34 [OST-117] Nothing reports hosts per town, their sizes or endings
pri:low | status: partial | dup: none | related: #35, #833
Not a bug (enhancement/measurement). Reporter landed (examples/town_host_census.rs, #897; comment fix #825).
Remaining: acceptance measurement missed (Nis 20-21 hosts of size 10, target >= 26). Needs a maintainer call to accept or re-baseline.
