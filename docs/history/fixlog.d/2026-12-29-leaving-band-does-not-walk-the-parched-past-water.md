## 2026-12-29 — A leaving band does not walk its parched members past water

- Symptom: strangers of a visiting band died of thirst far from where they were first seen, already leaving, in a region where the same visit on main ended with the band going home alive (W1455 seed 2).
- Cause: each band step re-sent every member of a leaving band to the map edge unless they were already walking to the edge, so a member who had chosen to drink and was walking to water (or drinking) was overridden every fifty ticks and never reached it.
- Fix: a leaving member who is drinking, eating, or walking to do either goes on with it; the walk to the edge is for those with nothing they need to do first. No new constant.
- Guard: tests/thirsty_camp_scenes.rs, a parched member of a leaving band still reaches water on the way (water 20 tiles off; before, they walked off the map at the next band step).
