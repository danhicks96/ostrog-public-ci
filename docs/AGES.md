# Earlier ages and a lifetime of practice

In **New game**, open **Arrival region**. The three clocks describe different parts of history. Local history leaves old sites and graves. The annual chronicles track settlements and peoples. **Earlier ages** covers the period before both. Choose zero to skip it or up to 100,000 years. **Life paths** on the final page enables earlier ages and personal advancement. The wizard starts with 5,000 earlier years. Older setups default to zero.

## Follow a discovery

Press **L** and follow **Earlier ages and surviving works**. Choose a local work. Read its author's results, how complete the account is, and any cited predecessor. Earlier societies can fail from shortages, earthquakes or a failed crossing. A record can outlast a society. An older text can be known only through its successors.

The observer can read the history without telling anyone. Only a surviving physical copy provides a study opportunity. People must notice it, choose to investigate and reach it. Prior skill, curiosity, wear, clarity and the medium affect comprehension. An unsuccessful attempt leaves progress with that reader. They wait six hours before trying the same item again. Another reader starts separately. Success teaches one technique and records its source. It takes practice to become an expert.

A failed crossing can leave a warning seal on a memory crystal. A reader unfamiliar with crossings pauses. A cautious reader can leave it alone. Someone with the relevant lore can read safely. Finishing without that knowledge can release a single named Echo on a nearby unoccupied tile. The Echo uses the existing crawler behavior. This first version has no separate ancient creature roster.

After arrival, an adult with six successes, at least half mastery and a reason to share can inscribe a tablet at the afternoon check. Reasons include curiosity, sociability and raising children. Fifteen successes also qualify. It costs one nearby available clay and some rest. An author writes at most once per technique. A reader who later masters the craft can cite the earlier work. This is a daily opportunity. Travel to obtain writing materials and a separate writing project are future work.

## What the older history models

Earlier ages sample one research effort every 25 years in the arrival region and up to eight other homelands. A local tradition can learn from an older text within its useful lifetime. Successful trials can advance science or arcana. Failures can erode earlier gains. Science increases the cost of maintaining infrastructure. Advanced traditions can leave machine archives or memory crystals. Books and tablets use simpler means. Survival depends on age and medium. Up to eight local finds are placed near old sites or around the arrival area, with at most one sealed crystal. A short history may leave nothing.

This is a model of traditions across generations. The early authors have trial histories. They do not have full simulated households, construction sites or individual biographies. The annual and local history generators have their own populations. Surviving records are the connection to the live colony.

## Personal advancement

Inspect an adult after successful work. The life level rises one tenth for each skill point earned. The first point costs 20 experience. Each full level adds five to the cost of each new point. Work difficulty and novelty matter. Repetition pays less. Six deliveries count as one contribution. A conversation counts at most once per day. A failed reading awards no study credit.

People spend points themselves. A skill purchase adds half a level before rust. Broader conditioning adds a quarter level across related work. A curious generalist with experience in several skills, or someone who has already invested heavily in one, may save up for it. Costs rise with training and vary with aptitude.

| Conditioning | Skills that use it |
|---|---|
| Strength | Construction, mining, hauling |
| Dexterity | Crafting, farming, foraging |
| Reasoning | Cooking, social work, animal care |

Daily disuse reduces effective readiness after a grace period measured in personal time. Skill readiness retains at least 45 percent and purchased conditioning retains at least 35 percent. Practice recovers readiness. Recovery itself earns no additional points. A specialist below focus level three keeps the title while the bonus goes dormant. Neither training nor disuse changes inherited genes.

These rates are initial tuning. Compare several worlds before drawing balance conclusions. See [Life paths](LIFE-PATHS.md) for the career, class and family rules.

## Checks

Run from the repository root with the native extension installed for the client check.

```sh
cargo test -p hf-sim --test earlier_ages --test vocations --test study --test setup
XDG_DATA_HOME="$(mktemp -d)" tools/godot --headless --path godot -s "$PWD/tools/tests/lifepaths.gd" -- --stage=demo --seed=7 --steps=0
```

## Unattended openings

Run `cargo run -p hf-sim --example archive_observations -- 3` to follow three seeds for three days each. This uses The Missing Seven, Enhanced decisions and 5,000 earlier years. The report reads aggregate state once a day. It never places a reader by a record, changes a need or selects an action.

| Seed | Readers | Attempts | Techniques learned from recorded works | Seals opened | Points earned | Points spent |
|---|---:|---:|---:|---:|---:|---:|
| 7 | 5 | 12 | 1 | 0 | 125 | 107 |
| 11 | 1 | 2 | 1 | 0 | 110 | 101 |
| 19 | 4 | 8 | 0 | 0 | 100 | 89 |

Each region reached the limit of eight physical finds. The number of readers and outcomes varied. A count of one means one reader learned one technique, even if others already knew it. Points cover all credited work. These short runs cannot establish balance, the rarity of an Echo or long-term preservation. The seal test starts from a controlled discovery and compares the same reader with and without crossing lore.
