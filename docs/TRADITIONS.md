# Shared traditions

Choose **Enhanced decisions (experimental)** when starting a game to try version 5. The default remains baseline. A save keeps its policy. Use `--policy v4` to replay [the previous version](FIELDWORK.md).

## What to watch

Select a person and open **Why?**. The experience list shows their recent participation, their most recent partner and event, how that encounter felt and the current pull of the practice. The next line breaks down the signed contributions at the time. A holder has adopted the custom. Someone who only took part can still be drawn back, or discouraged. The pull is one input to a choice. A person may still have a better offer.

This experiment covers two customs that used to be nearly universal across [thirty settlements](FIELDWORK.md#what-still-looks-scripted). Memorials, food taboos, building practices and other responses to particular events keep their existing rules. The simulation has a fixed vocabulary of customs. People can acquire, spread and abandon these practices. They cannot invent a new type of ceremony.

## How people take part

- **A hearth story** requires a real telling, including inherited stories of the realm. The storyteller must be idle or settled. Listeners must be at least eight, awake, settled within the existing hearth circle and have a clear sight line to the teller. Talking counts. A person standing about with an active intention must have chosen to gather. Someone standing there without an active intention can also count. This is a proxy for engagement. It cannot establish what brought everyone there. Hearing a custom described grants no membership.
- **Returning** takes a positively remembered encounter on an earlier evening and one on the current evening, with a positive recent balance. Count the first qualifying encounter per person per evening. At least two returning participants must be together. A new participant must return to join. The storyteller remembers the listener they think most highly of. Each listener remembers the teller.
- **Teaching** requires a fulfilled lesson. A mentor can teach the same technique to different people on different days. A pupil can pass the same technique to a third person even on the same day. A grown child who learned by repeated observation can pass the skill on years later. The earlier teacher can be dead. An existing holder can bring someone else in through a successful lesson. The general teaching custom then applies across crafts. An unrelated witness earns no membership. Both parties must have a positive recent balance.
- **Loss of support** is checked at dawn. Death, departure, changed community, a nonpositive balance or ten days without a qualifying recent experience removes support. The custom lapses below two holders or below 0.1 intensity. The original event remains in history. A person can still remember an experience after a custom lapses.

## What is hand tuned

Each person keeps at most 24 encounters across the two practices. They are stored with the world, in chronological order. Only local evidence less than ten days old contributes. The signed contributions are saved at the encounter, after the existing immediate social response. The disposition is current sociability at the hearth, warmth when teaching and curiosity when learning. Switching off personality substitutes the neutral disposition. Both learning and culture must be enabled for the new behavior.

```text
value = clamp(0.40 × disposition + 0.25 × lowest survival need
              + 0.40 × opinion + 0.25 × remembered attitude toward the partner
              + 0.20 × mood − 0.40 × stress − 0.15, −1, 1)
balance = mean of the last four values for this practice, each scaled by
          its remaining fraction of the ten-day window
pull = clamp(balance × (0.55 + 0.75 × held intensity), −0.60, 1)
```

Survival needs use the lowest of food, rest, water and warmth, with higher values meaning better satisfied. Only holders get the intensity term. Intensity starts at 0.25 plus mean support, grows by 0.20 times mean support on renewal, caps at 1 and decays by 4% each dawn. The hearth offer uses `0.35 + 0.5 × pull` before social, belief, distance and other existing modifiers. Lessons add `0.08 × pull` to willingness. Needs, trust, eligibility and other commitments can still rule out an offer. The tradition code makes no random draw.

## Reproduce

```sh
cargo test --locked -p hf-sim --test autonomy_traditions --test autonomy_social --test autonomy_succession --test autonomy_replay
cargo build --locked -p hf-sim --example autonomy_generations --example autonomy --example autonomy_return
export HF_SIM_THREADS=1
out=$(mktemp -d)
bin=target/debug/examples
"$bin/autonomy_generations" natural 20 "$(seq -s, 1 30)" v4,enhanced > "$out/annual.jsonl"
for seed in 7 11 19; do
    "$bin/autonomy_return" "$seed" 5
done > "$out/returns.jsonl"
python3 tools/traditions_report.py "$out/annual.jsonl" --choices "$out/returns.jsonl" > "$out/traditions.html"
python3 tools/autonomy.py --bin "$bin/autonomy" --control v4 --policy enhanced --seeds 7,11,19 --ticks 144000 > "$out/pairs.jsonl"
python3 tools/autonomy_report.py "$out/pairs.jsonl" --families "$out/annual.jsonl" > "$out/comparison.html"
```

The annual observer takes snapshots when social customs form, gain a holder or lapse. Event IDs refer to the originating world. A snapshot records the holder list at the end of that step, so two changes on the same tick can share a list. The final hearth and lesson samples contain recent evidence only. Compare initial digests before drawing conclusions. A different final digest by itself is expected when a stored policy changes.

## Test the effect on choices

The five-day replay above checks idle evening decisions with local hearth memories and a scored hearth option in both branches. The observer forks the world just before a step. It deletes only that person's local hearth encounters from one copy, leaving the person's other experiences, the custom and everyone else in place. Both copies take one step. The main world continues untouched. This tests the combined effect of personal recall and the reinforcement a holder receives through that recall. It does not estimate the effect of a particular trait in isolation.

| Seed | Comparable choices | Hearth score changed | Choice switched to or from the hearth |
| --- | ---: | ---: | ---: |
| 7 | 43 | 43 | 0 |
| 11 | 85 | 85 | 11 |
| 19 | 137 | 137 | 21 |

All three unedited final digests matched the ordinary five-day driver. At tick 51,123 of seed 11, Eirvane chose to sit at the fire with a score of 0.543. Removing the remembered evenings dropped the offer to 0.460 and Eirvane chose to talk with Daelousa at 0.506. Repeated decisions by the same person are included in the table.

## Review limits

These settlements share the same set of possible customs and the same scheduled opportunities for stories. Timing and membership can diverge even when the final labels coincide. The coefficients are design choices. The experiments do not establish what players will find believable.

A five-day seed 7 comparison uncovered repeated planning failures at two mining orders. The v4 journal recorded 13 planning failures across the colony. The v5 journal recorded 245, all at orders 349 and 350. The work scorer can offer mining when the planner cannot find a safe reachable place to stand. The measured version keeps the planner unchanged so the paired experiment isolates the social changes.

## One year across 30 matched starting worlds

Small maps, 12 founders each, ordinary life speed, seeds 1 through 30, 576,000 steps per world. The v4 observations are from the earlier fieldwork. Replaying seed 7 with the new binary reproduced its archived v4 record. The initial digests matched for every pair.

| Measure | v4 | v5 |
| --- | ---: | ---: |
| Worlds with an active hearth custom at year end | 29 | 28 |
| Distinct formation ticks of surviving hearth customs | 3 | 13 |
| Worlds sharing the most frequent formation tick | 27 | 11 |
| Median hearth holders among surviving customs | 10 | 9 |
| Worlds with an active teaching custom at year end | 29 | 29 |
| Median teaching holders among surviving customs | 13 | 8 |
| Distinct sets of all active custom labels | 14 | 14 |
| Communities that split | 0 | 2 |
| Births | 19 | 15 |
| Deaths | 7 | 13 |
| Completed lessons | 773 | 723 |
| Quarrels | 800 | 863 |

In v5 there were 35 hearth formations and seven lapses, and 31 teaching formations and two lapses. The same community can lose and regain a custom. The most common surviving hearth start moved from day 1 at 18:30 to day 2 at 18:30. The results show greater variation in timing and membership. The two social customs still became widespread. The colony vocabulary remains narrow. Seeds 1 and 3 split under the existing society rules. The counts alone cannot explain the additional deaths or establish that the changes improve colony welfare.
